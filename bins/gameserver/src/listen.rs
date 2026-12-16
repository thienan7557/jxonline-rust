use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicI32, AtomicI64, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use jx_data::DataRoot;

use crate::combat::{
    apply_resist, build_dynamic_npc, build_npcs, check_hit_target, damage_roll, receive_poison, revive_role, scene_dist, skill_formula_damage, tick_npcs, tick_npcs_with_deaths, PoisonKill, PlayerDeath,
    NpcInstance, NpcState, NpcTemplateTable,
};
use crate::item::{GroundItem, GroundKind, ItemCatalog, ItemInstance, BAG_CAPACITY, STORAGE_CAPACITY};
use crate::lua_vm::{
    run_script_with_env, ItemGrantEnv, LuaDialog, MissionState, ScriptOutcome, ScriptPlayerView, ScriptWorldEnv,
    TargetOp, TargetView,
};
use crate::objects::{build_objs, ObjInstance, ObjTemplateTable, EXEC_DISTANCE};
use crate::player::{CharacterStats, MoveState, PlayerSkill, PlayerTables, StatKind};
use crate::region::LoadedMap;
use crate::store::{PersistedCharacter, Store};
use crate::system_time_task::{local_clock, LocalClock, SystemTimeSchedule};

const TICK: Duration = Duration::from_millis(1000 / 18);

#[derive(Clone)]
pub(crate) enum ActiveDialog {
    Talk {
        script: String,
        pages: Vec<String>,
        cursor: usize,
        callback: String,
    },
    Select {
        script: String,
        options: Vec<(String, String)>,
    },
}

#[derive(Clone)]
pub(crate) struct Role {
    pub name: String,
    pub world: i32,
    pub x: i32,
    pub y: i32,
    pub stats: CharacterStats,
    pub stat_dirty: bool,
    pub last_combat_tick: u64,
    pub last_trap_id: u32,
    pub dialog: Option<ActiveDialog>,
    pub active_sale: Option<i32>,
    pub active_box: bool,
    pub box_pos: Option<(i32, i32, i32)>,
    pub pending_events: Vec<String>,
    pub pending_msgs: Vec<String>,
    pub pending_warp: Option<(i32, i32, i32)>,
    pub character_id: i64,
    pub account_id: i64,
    pub save_pending: bool,
    pub poison: Option<crate::combat::PlayerPoison>,
}

impl Role {
    pub(crate) fn close_box(&mut self) {
        self.active_box = false;
        self.box_pos = None;
    }
}

pub(crate) struct Account {
    pub account_id: i64,
    pub role: Option<Role>,
    // Disconnected characters must not keep simulating while SQLite is unavailable.
    pub(crate) pending_close: Option<PersistedCharacter>,
}

#[derive(Default)]
struct Session {
    account: Option<String>,
    account_id: Option<i64>,
    selected: Option<i64>,
}

struct World {
    accounts: Mutex<HashMap<String, Account>>,
    store: Arc<dyn Store>,
    spawn_world: i32,
    spawn_x: i32,
    spawn_y: i32,
    frames: AtomicU64,
    sim_minute: AtomicI32,
    sim_day: AtomicI64,
    time_tasks: Mutex<SystemTimeSchedule>,
    root: Mutex<DataRoot>,
    player_tables: PlayerTables,
    loaded_worlds: HashMap<i32, (i32, i32)>,
    /// Strictly lock `accounts` BEFORE `npcs` BEFORE `ground_items`.
    /// Lock order with mission state: `accounts` -> `root` -> `missions` -> `npcs`.
    npcs: Mutex<Vec<NpcInstance>>,
    npc_templates: NpcTemplateTable,
    /// Map objects (`Region_S` section 3), fixed after boot; only `hidden_until` changes.
    objs: Vec<ObjInstance>,
    /// Held for a whole `obj` command, before any other lock, so a prop cannot be taken twice.
    obj_lock: Mutex<()>,
    item_catalog: ItemCatalog,
    ground_items: Mutex<Vec<GroundItem>>,
    next_uid: AtomicU32,
    next_npc_id: AtomicU32,
    /// World-level mission state (MissionV, mission timers, mission player list).
    missions: Mutex<MissionState>,
    /// (world, region x, region y) -> obstacle kinds
    obstacles: HashMap<(i32, i32, i32), jx_data::Obstacles>,
    /// (world, cell gx, cell gy) -> trap script ID
    traps: HashMap<(i32, i32, i32), u32>,
    /// Pak-style filename hash -> virtual Lua script path
    trap_scripts: HashMap<u32, String>,
    /// Towns/sects with gate-bounded non-combat safe zones: world_id -> walkable safe cells (gx, gy)
    safe_zones: HashMap<i32, HashSet<(i32, i32)>>,
    /// Trap IDs whose scripts toggle SetFightState(0 <-> 1)
    toggle_gate_tids: HashSet<u32>,
}

fn index_trap_scripts(root: &DataRoot) -> HashMap<u32, String> {
    let mut map = HashMap::new();
    for rel in root.list_under("/script") {
        if !rel.to_ascii_lowercase().ends_with(".lua") {
            continue;
        }
        let vpath = format!("\\{}", rel.trim_start_matches('/').replace('/', "\\"));
        let gbk = jx_data::encode_gbk(&vpath);
        let id = jx_pak::file_name_to_id(&gbk);
        map.entry(id).or_insert(vpath);
    }
    map
}

fn parse_set_pos_args(code_line: &str) -> Option<(i32, i32)> {
    let idx = code_line.find("SetPos")?;
    let rest = &code_line[idx + "SetPos".len()..];
    let open = rest.find('(')?;
    let close = rest[open + 1..].find(')')?;
    let inner = &rest[open + 1..open + 1 + close];
    let (a, b) = inner.split_once(',')?;
    let x = a.trim().parse::<i32>().ok()?;
    let y = b.trim().parse::<i32>().ok()?;
    Some((x, y))
}

fn build_safe_zones(
    root: &DataRoot,
    maps: &[LoadedMap],
    trap_scripts: &HashMap<u32, String>,
) -> (HashMap<i32, HashSet<(i32, i32)>>, HashSet<u32>) {
    let mut toggle_in_seeds: HashMap<u32, Option<(i32, i32)>> = HashMap::new();
    for (&tid, vpath) in trap_scripts {
        let Ok(txt) = root.read_text(vpath) else {
            continue;
        };
        let mut has_fight_0 = false;
        let mut has_fight_1 = false;
        let mut last_pos: Option<(i32, i32)> = None;
        let mut in_seed: Option<(i32, i32)> = None;
        for raw in txt.lines() {
            let code = raw.split("--").next().unwrap_or("");
            if let Some(pt) = parse_set_pos_args(code) {
                last_pos = Some(pt);
            }
            let compact: String = code.chars().filter(|c| !c.is_whitespace()).collect();
            if compact.contains("SetFightState(0)") {
                has_fight_0 = true;
                if in_seed.is_none() {
                    in_seed = last_pos;
                }
            }
            if compact.contains("SetFightState(1)") {
                has_fight_1 = true;
            }
        }
        if has_fight_0 && has_fight_1 {
            toggle_in_seeds.insert(tid, in_seed);
        }
    }

    let toggle_gate_tids: HashSet<u32> = toggle_in_seeds.keys().copied().collect();
    let mut safe_zones = HashMap::new();

    for map in maps {
        let gate_cells: HashSet<(i32, i32)> = map
            .traps
            .iter()
            .filter(|(_, tid)| toggle_gate_tids.contains(tid))
            .map(|(&cell, _)| cell)
            .collect();
        if gate_cells.is_empty() {
            continue;
        }

        let walk_s = |gx: i32, gy: i32| -> bool {
            let rx = gx.div_euclid(16);
            let ry = gy.div_euclid(32);
            let cx = gx.rem_euclid(16) as usize;
            let cy = gy.rem_euclid(32) as usize;
            map.obstacles
                .get(&(rx, ry))
                .is_some_and(|g| !jx_data::is_blocked(g, cx * 32 + cy))
        };

        let mut barrier = HashSet::with_capacity(gate_cells.len() * 9);
        for &(gx, gy) in &gate_cells {
            for dx in -1..=1 {
                for dy in -1..=1 {
                    barrier.insert((gx + dx, gy + dy));
                }
            }
        }

        let mut seeds = Vec::new();
        let present_tids: HashSet<u32> = map
            .traps
            .values()
            .copied()
            .filter(|tid| toggle_gate_tids.contains(tid))
            .collect();
        for tid in present_tids {
            if let Some(Some(pt)) = toggle_in_seeds.get(&tid) {
                if walk_s(pt.0, pt.1) {
                    if !barrier.contains(pt) {
                        seeds.push(*pt);
                    } else {
                        'ring: for r in 1..=3 {
                            for dx in -r..=r {
                                for dy in -r..=r {
                                    let c = (pt.0 + dx, pt.1 + dy);
                                    if walk_s(c.0, c.1) && !barrier.contains(&c) {
                                        seeds.push(c);
                                        break 'ring;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if seeds.is_empty() {
            let sp = (map.spawn_x.div_euclid(32), map.spawn_y.div_euclid(32));
            if walk_s(sp.0, sp.1) && !barrier.contains(&sp) {
                seeds.push(sp);
            }
        }

        let mut safe: HashSet<(i32, i32)> = seeds.iter().copied().collect();
        let mut q: VecDeque<(i32, i32)> = seeds.into_iter().collect();
        while let Some((ux, uy)) = q.pop_front() {
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let v = (ux + dx, uy + dy);
                if safe.contains(&v) || barrier.contains(&v) || !walk_s(v.0, v.1) {
                    continue;
                }
                safe.insert(v);
                q.push_back(v);
            }
        }

        let halo_in: Vec<(i32, i32)> = barrier
            .difference(&gate_cells)
            .copied()
            .filter(|&(x, y)| {
                walk_s(x, y)
                    && [(-1, 0), (1, 0), (0, -1), (0, 1)]
                        .iter()
                        .any(|&(dx, dy)| safe.contains(&(x + dx, y + dy)))
            })
            .collect();
        safe.extend(halo_in);

        if !safe.is_empty() {
            safe_zones.insert(map.id, safe);
        }
    }

    (safe_zones, toggle_gate_tids)
}

fn sync_zone_fight_state(
    safe_zones: &HashMap<i32, HashSet<(i32, i32)>>,
    role: &mut Role,
) -> Option<&'static str> {
    let safe = safe_zones.get(&role.world)?;
    let cell = (role.x.div_euclid(32), role.y.div_euclid(32));
    let want = if safe.contains(&cell) { 0 } else { 1 };
    if role.stats.fight_state == want {
        return None;
    }
    role.stats.fight_state = want;
    role.stat_dirty = true;
    Some(if want != 0 {
        "Bạn đã rời khu an toàn trong thành (Chiến đấu — chạy sẽ tiêu hao thể lực)."
    } else {
        "Bạn đã vào khu an toàn trong thành (Phi chiến đấu — không thể chiến đấu, chạy không tốn thể lực)."
    })
}

pub fn serve(
    port: u16,
    root: DataRoot,
    maps: &[LoadedMap],
    player_tables: PlayerTables,
    store: Arc<dyn Store>,
) -> std::io::Result<()> {
    if maps.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "no playable maps",
        ));
    }
    let (spawn_world, spawn_x, spawn_y) = spawn_of(maps);
    let templates = NpcTemplateTable::load(&root);
    let item_catalog = ItemCatalog::load(&root);
    let npc_instances = build_npcs(&root, maps, &templates);
    let objs = build_objs(&ObjTemplateTable::load(&root), maps);
    let next_npc_id = npc_instances
        .iter()
        .map(|n| n.id)
        .max()
        .unwrap_or(0)
        .saturating_add(1);
    let loaded_worlds: HashMap<i32, (i32, i32)> = maps
        .iter()
        .map(|m| (m.id, (m.spawn_x, m.spawn_y)))
        .collect();
    let trap_scripts = index_trap_scripts(&root);
    let (safe_zones, toggle_gate_tids) = build_safe_zones(&root, maps, &trap_scripts);
    let traps: HashMap<(i32, i32, i32), u32> = maps
        .iter()
        .flat_map(|m| {
            m.traps
                .iter()
                .map(move |(&(gx, gy), &tid)| ((m.id, gx, gy), tid))
        })
        .collect();
    println!(
        "initialized {} npcs, {} map objects, {} items, {} traps ({} scripts indexed), computed safe zones for {} town maps",
        npc_instances.len(),
        objs.len(),
        item_catalog.templates.len(),
        traps.len(),
        trap_scripts.len(),
        safe_zones.len()
    );
    let mut time_tasks = SystemTimeSchedule::load(&root);
    time_tasks.reset(local_clock());
    let world = Arc::new(World {
        accounts: Mutex::new(HashMap::new()),
        store,
        spawn_world,
        spawn_x,
        spawn_y,
        frames: AtomicU64::new(0),
        sim_minute: AtomicI32::new(-1),
        sim_day: AtomicI64::new(0),
        time_tasks: Mutex::new(time_tasks),
        root: Mutex::new(root),
        player_tables,
        loaded_worlds,
        obstacles: maps
            .iter()
            .flat_map(|m| {
                m.obstacles
                    .iter()
                    .map(move |(k, g)| ((m.id, k.0, k.1), g.clone()))
            })
            .collect(),
        traps,
        trap_scripts,
        safe_zones,
        toggle_gate_tids,
        npcs: Mutex::new(npc_instances),
        npc_templates: templates,
        objs,
        obj_lock: Mutex::new(()),
        item_catalog,
        ground_items: Mutex::new(Vec::new()),
        next_uid: AtomicU32::new(1),
        next_npc_id: AtomicU32::new(next_npc_id),
        missions: Mutex::new(MissionState::default()),
    });
    let listener = TcpListener::bind(("0.0.0.0", port))?;
    listener.set_nonblocking(true)?;
    println!("listening 0.0.0.0:{}", listener.local_addr()?.port());
    println!("login:  login <account> <password>");
    println!("enter:  enter <role name>");
    println!("spawn world {spawn_world} at {spawn_x},{spawn_y}");

    let started = Instant::now();
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                let world = Arc::clone(&world);
                thread::spawn(move || {
                    if let Err(err) = client(stream, world) {
                        eprintln!("client: {err}");
                    }
                });
            }
            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(err) => return Err(err),
        }
        {
            let now = world.frames.fetch_add(1, Ordering::Relaxed) + 1;
            let mut accounts = world.accounts.lock().expect("accounts");
            if now % 18 == 0 {
                for account in accounts.values_mut() {
                    if let Some(snap) = &account.pending_close {
                        match world.store.save_core(snap) {
                            Ok(()) => account.pending_close = None,
                            Err(e) => eprintln!(
                                "pending close save failed for character {}: {e}; retrying",
                                snap.name
                            ),
                        }
                    }
                }
            }
            if now % 10 == 0 {
                for acc in accounts.values_mut() {
                    if let Some(role) = acc.role.as_mut() {
                        role.stats.tick_update();
                        role.stat_dirty = true;
                    }
                }
            }
            if now % 20 == 0 {
                for acc in accounts.values_mut() {
                    if let Some(role) = acc.role.as_mut() {
                        let in_combat = now < role.last_combat_tick.saturating_add(54);
                        if role.stats.tick_regen(in_combat) {
                            role.stat_dirty = true;
                        }
                    }
                }
            }
            tick_system_time_tasks(&world, &mut accounts, now);
            tick_role_timers(&world, &mut accounts, now);
            tick_mission_timers(&world, &mut accounts, now);
            let (poison_kills, player_deaths) = tick_world_npcs_with_deaths(&world, &mut accounts, now);
            settle_player_deaths(&world, &mut accounts, player_deaths, now);
            settle_poison_kills(&world, &mut accounts, poison_kills, now);
            for acc in accounts.values_mut() {
                if let Some(role) = acc.role.as_mut() {
                    if role.save_pending {
                        match world.store.save_core(&snapshot(role, now)) {
                            Ok(()) => role.save_pending = false,
                            Err(e) => eprintln!("save character {}: {e}", role.name),
                        }
                    }
                }
            }
            drop(accounts);
            if now % 90 == 0 {
                let mut ground = world.ground_items.lock().expect("ground_items");
                ground.retain(|g| now.saturating_sub(g.spawned_tick) <= 18 * 180);
            }
            if now % (18 * 30) == 0 {
                println!("tick {}  up {}s", now, started.elapsed().as_secs());
            }
        }
        thread::sleep(TICK);
    }
}

fn world_clock(world: &World) -> LocalClock {
    let simulated = world.sim_minute.load(Ordering::Relaxed);
    if simulated >= 0 {
        LocalClock {
            day: world.sim_day.load(Ordering::Relaxed),
            minute: simulated,
        }
    } else {
        local_clock()
    }
}

fn tick_system_time_tasks(
    world: &World,
    accounts: &mut HashMap<String, Account>,
    now: u64,
) {
    let clock = world_clock(world);
    let scripts = {
        let mut schedule = world.time_tasks.lock().expect("time_tasks");
        if !schedule.is_due(clock) {
            return;
        }
        schedule.take_due(clock)
    };
    for script in scripts {
        let mut pv = ScriptPlayerView {
            name: String::new(),
            world: 0,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&world.player_tables),
            now,
        };
        let result = {
            let root = world.root.lock().expect("root");
            let mut missions = world.missions.lock().expect("missions");
            refresh_target_views(&mut missions, accounts);
            run_script_with_env(
                &root,
                &world.player_tables,
                &world.loaded_worlds,
                &script,
                "main",
                None,
                &mut pv,
                Some(ItemGrantEnv {
                    catalog: &world.item_catalog,
                    next_uid: &world.next_uid,
                }),
                ScriptWorldEnv {
                    missions: &mut missions,
                    mission_id: 1,
                    npc_templates: Some(&world.npc_templates),
                    next_npc_id: Some(&world.next_npc_id),
                },
            )
        };
        let mut outcome = match result {
            Ok(outcome) => outcome,
            Err(e) => {
                eprintln!("system time task {script}: {e}");
                continue;
            }
        };
        apply_target_writes(world, accounts);
        apply_world_effects(world, &mut outcome, now);
        apply_logout_rv_writes(accounts, &outcome.logout_rv_writes);
        deliver_mission_messages(
            world,
            accounts,
            &outcome.mission_messages,
            &outcome.mission_message_targets,
            &outcome.mission_group_messages,
            &outcome.mission_group_targets,
        );
        deliver_global_news(accounts, &outcome.global_news);
    }
}

fn tick_world_npcs_with_deaths(
    world: &World,
    accounts: &mut HashMap<String, Account>,
    now: u64,
) -> (Vec<PoisonKill>, Vec<PlayerDeath>) {
    let mut npcs = world.npcs.lock().expect("npcs");
    let (kills, deaths) = tick_npcs_with_deaths(
        now,
        accounts,
        &mut npcs,
        &world.obstacles,
        &world.loaded_worlds,
        &world.safe_zones,
        &world.player_tables,
    );
    if now % 10 == 0 {
        for acc in accounts.values_mut() {
            if let Some(role) = acc.role.as_mut() {
                role.stats.tick_potion_over_time();
                role.stat_dirty = true;
            }
        }
    }
    (kills, deaths)
}

fn tick_world_npcs(world: &World, accounts: &mut HashMap<String, Account>, now: u64) -> Vec<PoisonKill> {
    let mut npcs = world.npcs.lock().expect("npcs");
    let kills = tick_npcs(
        now,
        accounts,
        &mut npcs,
        &world.obstacles,
        &world.loaded_worlds,
        &world.safe_zones,
        &world.player_tables,
    );
    if now % 10 == 0 {
        for acc in accounts.values_mut() {
            if let Some(role) = acc.role.as_mut() {
                role.stats.tick_potion_over_time();
                role.stat_dirty = true;
            }
        }
    }
    kills
}

/// Runs each dying player's persisted `OnDeath` script while the role is still dead at its
/// death position/state, then performs the normal revive warp. Mirrors `KNpc::OnDeath`
/// (`shared/Core/Src/KNpc.cpp:1026-1085`): `ExecuteScript(deathScript, "OnDeath", launcher)`
/// runs before `DoRevive()`.
fn settle_player_deaths(
    world: &World,
    accounts: &mut HashMap<String, Account>,
    deaths: Vec<PlayerDeath>,
    now: u64,
) {
    for death in deaths {
        let script = accounts
            .get(&death.account)
            .and_then(|a| a.role.as_ref())
            .filter(|r| r.character_id == death.character_id)
            .map(|r| r.stats.death_script.clone())
            .unwrap_or_default();
        let mut script_result = None;
        if !script.trim().is_empty() {
            match run_role_script_locked(
                world,
                accounts,
                &death.account,
                &script,
                "OnDeath",
                Some(death.killer_npc_id as i32),
            ) {
                Ok(result) => script_result = Some(result),
                Err(e) => eprintln!(
                    "OnDeath {} for {} after death (npc {}): {e}",
                    script, death.account, death.killer_npc_id
                ),
            }
        }
        let Some(role) = accounts
            .get_mut(&death.account)
            .and_then(|a| a.role.as_mut())
            .filter(|r| r.character_id == death.character_id)
        else {
            continue;
        };
        if let Some((outcome, snap)) = script_result {
            role.stats = snap.stats;
            role.pending_msgs.extend(outcome.messages);
            if outcome.skills_changed {
                let mut lines = role.stats.skill_lines(&world.player_tables);
                lines.push_str("skills_end");
                role.pending_events.push(lines);
            }
            if outcome.bag_changed {
                role.pending_events
                    .push(role.stats.inv_lines(&world.player_tables.item_names).trim_end().to_string());
            }
            role.stat_dirty = true;
            role.save_pending = true;
        }
        if role.stats.life <= 0 {
            revive_role(role, &world.loaded_worlds, &world.obstacles);
        }
        let _ = now;
    }
}

fn kill_temps(stats: &CharacterStats) -> [i32; 3] {
    [28, 29, 30].map(|tid| stats.task_temps.get(&tid).copied().unwrap_or(0))
}

fn push_training_progress(stats: &CharacterStats, prev_temps: [i32; 3], msgs: &mut Vec<String>) {
    for (idx, (tid, label)) in [(28, "Mộc Cọc"), (29, "Bao Cát"), (30, "Mộc Nhân")]
        .iter()
        .enumerate()
    {
        let cur = stats.task_temps.get(tid).copied().unwrap_or(0);
        if cur > prev_temps[idx] {
            if cur >= 50 {
                let suffix = if *tid == 30 {
                    " để học Khinh Công!"
                } else {
                    "."
                };
                msgs.push(format!("Đã hoàn thành 50/50 {label}! Hãy quay lại gặp Võ Sư{suffix}"));
            } else {
                msgs.push(format!("Luyện công {label}: {cur}/50"));
            }
        }
    }
}

fn spawn_kill_drops(
    world: &World,
    npc_id: u32,
    npc_level: i16,
    npc_world: i32,
    npc_x: i32,
    npc_y: i32,
    now: u64,
) -> String {
    let seed = now ^ ((npc_id as u64) << 16) ^ (npc_x as u64);
    let money_amt = ItemCatalog::roll_money_drop(npc_level, seed);
    let money_id = world.next_uid.fetch_add(1, Ordering::Relaxed);
    let mut drops_to_spawn = vec![GroundItem {
        id: money_id,
        world: npc_world,
        x: npc_x,
        y: npc_y,
        spawned_tick: now,
        kind: GroundKind::Money(money_amt),
    }];
    let mut drop_notice = format!("Rơi {money_amt} lượng bạc");
    let item_uid = world.next_uid.fetch_add(1, Ordering::Relaxed);
    if let Some(item) = world
        .item_catalog
        .roll_equip_drop(npc_level, item_uid, seed ^ 0x9933)
    {
        let ((rx, ry), cell) = jx_data::locate(npc_x + 28, npc_y + 20);
        let offset_ok = world
            .obstacles
            .get(&(npc_world, rx, ry))
            .is_some_and(|g| !jx_data::is_blocked(g, cell));
        let (ix, iy) = if offset_ok {
            (npc_x + 28, npc_y + 20)
        } else {
            (npc_x, npc_y)
        };
        drop_notice.push_str(&format!(" và [{}]", world.player_tables.item_names.display(&item.name)));
        drops_to_spawn.push(GroundItem {
            id: item_uid,
            world: npc_world,
            x: ix,
            y: iy,
            spawned_tick: now,
            kind: GroundKind::Item(item),
        });
    }
    world.ground_items.lock().expect("ground_items").extend(drops_to_spawn);
    drop_notice
}

/// Rewards deaths caused by poison ticks like a direct kill, for the character that last
/// applied the poison. Must be called without holding `npcs`.
fn settle_poison_kills(
    world: &World,
    accounts: &mut HashMap<String, Account>,
    kills: Vec<PoisonKill>,
    now: u64,
) {
    for kill in kills {
        let prev_temps = accounts
            .get(&kill.account)
            .and_then(|a| a.role.as_ref())
            .filter(|r| r.character_id == kill.character_id)
            .map(|r| kill_temps(&r.stats));
        let mut script_result = None;
        if prev_temps.is_some() && !kill.script.is_empty() {
            match run_role_script_locked(world, accounts, &kill.account, &kill.script, "OnDeath", None) {
                Ok(result) => script_result = Some(result),
                Err(e) => eprintln!("OnDeath {} after poison kill of npc {}: {e}", kill.script, kill.npc_id),
            }
        }
        let drop_notice = kill.has_drops.then(|| {
            spawn_kill_drops(world, kill.npc_id, kill.npc_level, kill.npc_world, kill.npc_x, kill.npc_y, now)
        });
        let Some(prev_temps) = prev_temps else {
            continue;
        };
        let Some(role) = accounts
            .get_mut(&kill.account)
            .and_then(|a| a.role.as_mut())
            .filter(|r| r.character_id == kill.character_id)
        else {
            continue;
        };
        let mut death_msgs = Vec::new();
        let (mut skills_changed, mut bag_changed, mut open_box) = (false, false, false);
        if let Some((outcome, snap)) = script_result {
            death_msgs = outcome.messages;
            skills_changed = outcome.skills_changed;
            bag_changed = outcome.bag_changed;
            open_box = outcome.open_box;
            role.stats = snap.stats;
            push_training_progress(&role.stats, prev_temps, &mut death_msgs);
        }
        if open_box {
            let lines = open_box_for_role(role, &world.player_tables.item_names);
            role.pending_events.push(lines.trim_end().to_string());
        }
        let (gained, levels) = role
            .stats
            .add_combat_exp(kill.exp, kill.npc_level as i32, &world.player_tables);
        if !persist(world, role) {
            role.save_pending = true;
        }
        role.pending_events.push(format!("kill {} {gained} {levels}", kill.npc_id));
        if skills_changed {
            let lines = role.stats.skill_lines(&world.player_tables);
            role.pending_events.push(format!("{lines}skills_end"));
        }
        if bag_changed {
            let lines = role.stats.inv_lines(&world.player_tables.item_names);
            role.pending_events.push(lines.trim_end_matches('\n').to_string());
        }
        if gained > 0 {
            let kill_display_name = world.player_tables.npc_names.display(&kill.npc_name);
            role.pending_msgs
                .push(format!("Đánh bại {kill_display_name}, nhận được {gained} điểm kinh nghiệm!"));
        }
        if levels > 0 {
            role.pending_msgs.push(format!("Chúc mừng bạn đã lên cấp {}!", role.stats.level));
        }
        if let Some(notice) = drop_notice {
            role.pending_msgs.push(format!("{notice} — bấm chuột vào vật phẩm để nhặt!"));
        }
        role.pending_msgs.extend(death_msgs);
        role.stat_dirty = true;
    }
}

fn spawn_of(maps: &[LoadedMap]) -> (i32, i32, i32) {
    if let Some(map) = maps.iter().find(|map| map.id == 53) {
        return (map.id, map.spawn_x, map.spawn_y);
    }
    if let Some(map) = maps.first() {
        return (map.id, map.spawn_x, map.spawn_y);
    }
    (0, 0, 0)
}

fn snapshot(role: &Role, now: u64) -> PersistedCharacter {
    PersistedCharacter {
        id: role.character_id,
        account_id: role.account_id,
        name: role.name.clone(),
        series: role.stats.series as i32,
        level: role.stats.level,
        exp: role.stats.exp,
        life: role.stats.life,
        life_max: role
            .stats
            .life_max
            .saturating_sub(role.stats.equip_hp_bonus)
            .max(1),
        mana: role.stats.mana,
        mana_max: role
            .stats
            .mana_max
            .saturating_sub(role.stats.equip_mp_bonus),
        stamina: role.stats.stamina,
        stamina_max: role
            .stats
            .stamina_max
            .saturating_sub(role.stats.equip_sp_bonus),
        strength: role.stats.strength,
        dexterity: role.stats.dexterity,
        vitality: role.stats.vitality,
        energy: role.stats.energy,
        attr_points: role.stats.attr_points,
        skill_points: role.stats.skill_points,
        cash: role.stats.cash,
        world: role.world,
        x: role.x,
        y: role.y,
        created_at: 0,
        updated_at: 0,
        skills: role.stats.skills.clone(),
        bag: role.stats.bag.clone(),
        storage: role.stats.storage.clone(),
        storage_cash: role.stats.storage_cash,
        equipped: role.stats.equipped.iter().cloned().collect(),
        tasks: role.stats.tasks_with_timer(now),
        faction: role.stats.faction.clone(),
        camp: role.stats.camp,
        cur_camp: role.stats.cur_camp,
        rank: role.stats.rank,
        sex: role.stats.sex,
        rev_world: role.stats.rev_pos.0,
        rev_index: role.stats.rev_pos.1,
        return_world: role.stats.return_pos.0,
        return_x: role.stats.return_pos.1,
        return_y: role.stats.return_pos.2,
        lead_exp: role.stats.lead_exp,
        lead_level: role.stats.lead_level,
        repute: role.stats.repute,
        event_items: role.stats.event_items.clone(),
    }
}

const SAVE_FAILED: &str = "fail save_failed\n";

fn persist(world: &World, role: &Role) -> bool {
    if let Err(e) = world
        .store
        .save_core(&snapshot(role, world.frames.load(Ordering::Relaxed)))
    {
        eprintln!("save character {}: {e}", role.name);
        return false;
    }
    true
}

// The accounts lock keeps an uncommitted change invisible to the tick and other clients.
fn commit_change(world: &World, role: &mut Role, before: Role) -> bool {
    if persist(world, role) {
        true
    } else {
        *role = before;
        false
    }
}

fn playable_position(world: &World, id: i32, x: i32, y: i32) -> (i32, i32, i32) {
    let Some(&(sx, sy)) = world.loaded_worlds.get(&id) else {
        return (world.spawn_world, world.spawn_x, world.spawn_y);
    };
    let ((rx, ry), cell) = jx_data::locate(x, y);
    if world
        .obstacles
        .get(&(id, rx, ry))
        .is_some_and(|g| !jx_data::is_blocked(g, cell))
    {
        (id, x, y)
    } else {
        (id, sx, sy)
    }
}

fn load_role(world: &World, row: &PersistedCharacter) -> Role {
    let mut stats = CharacterStats::new_wood(&world.player_tables);
    stats.series = row.series as u8;
    stats.level = row.level;
    stats.exp = row.exp;
    stats.life = row.life;
    stats.life_max = row.life_max;
    stats.mana = row.mana;
    stats.mana_max = row.mana_max;
    stats.stamina = row.stamina;
    stats.stamina_max = row.stamina_max;
    stats.strength = row.strength;
    stats.dexterity = row.dexterity;
    stats.vitality = row.vitality;
    stats.energy = row.energy;
    stats.attr_points = row.attr_points;
    stats.skill_points = row.skill_points;
    stats.cash = row.cash;
    stats.faction = row.faction.clone();
    stats.camp = row.camp;
    stats.cur_camp = row.cur_camp;
    stats.rank = row.rank;
    stats.sex = row.sex;
    stats.rev_pos = (row.rev_world, row.rev_index);
    stats.return_pos = (row.return_world, row.return_x, row.return_y);
    stats.lead_exp = row.lead_exp;
    stats.lead_level = row.lead_level;
    stats.repute = row.repute;
    stats.next_exp = world.player_tables.next_exp(row.level);
    if !row.skills.is_empty() {
        stats.skills = row.skills.clone();
    }
    stats.bag = row.bag.clone();
    stats.storage = row.storage.clone();
    stats.storage_cash = row.storage_cash;
    let mut equipped: [Option<crate::item::ItemInstance>; crate::item::EQUIP_SLOT_COUNT] =
        std::array::from_fn(|_| None);
    for (slot, item) in row
        .equipped
        .iter()
        .take(crate::item::EQUIP_SLOT_COUNT)
        .enumerate()
    {
        equipped[slot] = item.clone();
    }
    stats.equipped = equipped;
    stats.tasks = row.tasks.clone();
    stats.restore_timer(world.frames.load(Ordering::Relaxed));
    stats.event_items = row.event_items.clone();
    stats.recalc_equip_bonuses(&world.player_tables);
    for item in stats
        .bag
        .iter()
        .chain(stats.equipped.iter().flatten())
        .chain(stats.storage.iter())
    {
        world
            .next_uid
            .fetch_max(item.uid.saturating_add(1), Ordering::Relaxed);
    }
    let (world_id, x, y) = playable_position(world, row.world, row.x, row.y);
    let mut role = Role {
        name: row.name.clone(),
        world: world_id,
        x,
        y,
        stats,
        stat_dirty: false,
        last_combat_tick: 0,
        last_trap_id: 0,
        dialog: None,
        active_sale: None,
        active_box: false,
        box_pos: None,
        pending_events: Vec::new(),
        pending_msgs: Vec::new(),
        pending_warp: None,
        character_id: row.id,
        account_id: row.account_id,
        save_pending: false,
        poison: None,
    };
    let _ = sync_zone_fight_state(&world.safe_zones, &mut role);
    role.stat_dirty = false;
    role
}

fn close_session(world: &World, session: &mut Session, disconnected: bool) -> bool {
    if let (Some(name), Some(id)) = (&session.account, session.selected) {
        let mut accounts = world.accounts.lock().expect("accounts");
        if let Some(account) = accounts.get_mut(name) {
            if let Some(role) = account.role.as_ref().filter(|r| r.character_id == id) {
                if !persist(world, role) {
                    if !disconnected {
                        return false;
                    }
                    account.pending_close =
                        Some(snapshot(role, world.frames.load(Ordering::Relaxed)));
                }
                account.role = None;
                world.missions.lock().expect("missions").release_player(name);
            }
        }
    }
    *session = Session::default();
    true
}

#[derive(Debug, Clone, PartialEq)]
struct StateSig {
    world: i32,
    x: i32,
    y: i32,
    cash: i32,
    level: i32,
    exp: i32,
    attr_points: i32,
    skill_points: i32,
    skills: Vec<PlayerSkill>,
    bag: Vec<ItemInstance>,
    equipped: Vec<Option<ItemInstance>>,
    tasks: HashMap<i32, i32>,
    timer: Option<crate::player::RoleTimer>,
    faction: String,
    camp: i32,
    cur_camp: i32,
    rank: i32,
    sex: i32,
    rev_world: i32,
    rev_index: i32,
    return_pos: (i32, i32, i32),
    event_items: HashMap<String, i32>,
}

fn state_sig(role: &Role) -> StateSig {
    StateSig {
        world: role.world,
        x: role.x,
        y: role.y,
        cash: role.stats.cash,
        level: role.stats.level,
        exp: role.stats.exp,
        attr_points: role.stats.attr_points,
        skill_points: role.stats.skill_points,
        skills: role.stats.skills.clone(),
        bag: role.stats.bag.clone(),
        equipped: role.stats.equipped.iter().cloned().collect(),
        tasks: role.stats.tasks.clone(),
        timer: role.stats.timer,
        faction: role.stats.faction.clone(),
        camp: role.stats.camp,
        cur_camp: role.stats.cur_camp,
        rank: role.stats.rank,
        sex: role.stats.sex,
        rev_world: role.stats.rev_pos.0,
        rev_index: role.stats.rev_pos.1,
        return_pos: role.stats.return_pos,
        event_items: role.stats.event_items.clone(),
    }
}

fn client(stream: TcpStream, world: Arc<World>) -> std::io::Result<()> {
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(120)))?;
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);
    let mut session = Session::default();
    let mut io_err: Option<std::io::Error> = None;
    loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(e) => {
                io_err = Some(e);
                break;
            }
        }
        let reply = command(line.trim(), &mut session, &world);
        if reply.is_empty() {
            continue;
        }
        if let Err(e) = writer
            .write_all(reply.as_bytes())
            .and_then(|()| writer.flush())
        {
            io_err = Some(e);
            break;
        }
        if reply == "bye\n" {
            break;
        }
    }
    close_session(&world, &mut session, true);
    match io_err {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

fn clean_line(s: &str) -> String {
    s.replace('\r', "").replace('\n', " ")
}

fn unescape_notes_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn escape_dlg_text(s: &str) -> String {
    s.replace('\r', "").replace('\n', "\\n")
}

fn open_box_for_role(role: &mut Role, item_names: &crate::vi_overlay::ItemNames) -> String {
    role.active_box = true;
    role.box_pos = Some((role.world, role.x, role.y));
    role.stats.box_lines(item_names)
}

fn flush_pending(role: &mut Role, tables: &PlayerTables, out: &mut String) {
    for ev in role.pending_events.drain(..) {
        out.push_str(&format!("{ev}\n"));
    }
    for msg in role.pending_msgs.drain(..) {
        out.push_str(&format!("msg {}\n", clean_line(&msg)));
    }
    if let Some((w, x, y)) = role.pending_warp.take() {
        role.active_sale = None;
        role.close_box();
        out.push_str(&format!("warp {w} {x} {y}\n"));
    }
    if role.stat_dirty {
        role.stat_dirty = false;
        out.push_str(&role.stats.stat_line(tables));
    }
}

fn emit_script_outcome(
    script: String,
    outcome: ScriptOutcome,
    role: &mut Role,
    tables: &PlayerTables,
    catalog: &ItemCatalog,
    out: &mut String,
) {
    for m in &outcome.messages {
        out.push_str(&format!("msg {}\n", clean_line(m)));
    }
    out.push_str(&role.stats.stat_line(tables));
    role.stat_dirty = false;
    if outcome.skills_changed {
        out.push_str(&role.stats.skill_lines(tables));
        out.push_str("skills_end\n");
    }
    if outcome.bag_changed {
        out.push_str(&role.stats.inv_lines(&tables.item_names));
    }
    if let Some((w, x, y)) = outcome.warped {
        out.push_str(&format!("warp {w} {x} {y}\n"));
    }
    if outcome.dialog.is_some() {
        role.active_sale = None;
    }
    role.close_box();
    match outcome.dialog {
        Some(LuaDialog::Talk { pages, callback }) => {
            if let Some(first) = pages.first().cloned() {
                let opt_label = if pages.len() == 1 && callback.is_empty() {
                    "Xác nhận"
                } else {
                    "Tiếp tục đối thoại"
                };
                role.dialog = Some(ActiveDialog::Talk {
                    script,
                    pages,
                    cursor: 0,
                    callback,
                });
                out.push_str(&format!("dlg_text {}\n", escape_dlg_text(&first)));
                out.push_str(&format!("dlg_opt 0 {opt_label}\n"));
                out.push_str("dlg_end\n");
            } else {
                role.dialog = None;
                out.push_str("dlg_close\n");
            }
        }
        Some(LuaDialog::Select { text, options }) => {
            let opts = if options.is_empty() {
                vec![("Xác nhận".to_string(), String::new())]
            } else {
                options
            };
            role.dialog = Some(ActiveDialog::Select {
                script,
                options: opts.clone(),
            });
            out.push_str(&format!("dlg_text {}\n", escape_dlg_text(&text)));
            for (i, (label, _)) in opts.iter().enumerate() {
                out.push_str(&format!("dlg_opt {i} {}\n", clean_line(label)));
            }
            out.push_str("dlg_end\n");
        }
        None => {
            role.dialog = None;
            out.push_str("dlg_close\n");
        }
    }
    if let Some(sale_id) = outcome.sale {
        role.close_box();
        role.active_sale = Some(sale_id);
        out.push_str(&catalog.shop_lines(sale_id, &tables.item_names));
    }
    if outcome.open_box {
        out.push_str(&open_box_for_role(role, &tables.item_names));
    }
}

fn run_role_script(
    world: &World,
    acct_name: &str,
    script: &str,
    func: &str,
    sel: Option<i32>,
) -> Result<(ScriptOutcome, RoleSnapshot), String> {
    let mut pv = {
        let accounts = world.accounts.lock().expect("accounts");
        let role = accounts
            .get(acct_name)
            .and_then(|a| a.role.as_ref())
            .ok_or_else(|| "enter first".to_string())?;
        {
            let mut missions = world.missions.lock().expect("missions");
            missions.bind_player(acct_name, role.character_id, &role.name);
            refresh_target_views(&mut missions, &accounts);
        }
        ScriptPlayerView {
            name: role.name.clone(),
            world: role.world,
            x: role.x,
            y: role.y,
            stats: role.stats.clone(),
            now: world.frames.load(Ordering::Relaxed),
        }
    };
    let result = run_view_script(world, &mut pv, script, func, sel);
    {
        let mut accounts = world.accounts.lock().expect("accounts");
        apply_target_writes(world, &mut accounts);
    }
    let outcome = result?;
    if !outcome.mission_messages.is_empty()
        || !outcome.mission_group_messages.is_empty()
        || !outcome.logout_rv_writes.is_empty()
        || !outcome.global_news.is_empty()
    {
        let mut accounts = world.accounts.lock().expect("accounts");
        apply_logout_rv_writes(&mut accounts, &outcome.logout_rv_writes);
        deliver_mission_messages(
            world,
            &mut accounts,
            &outcome.mission_messages,
            &outcome.mission_message_targets,
            &outcome.mission_group_messages,
            &outcome.mission_group_targets,
        );
        deliver_global_news(&mut accounts, &outcome.global_news);
    }
    Ok((
        outcome,
        RoleSnapshot {
            world: pv.world,
            x: pv.x,
            y: pv.y,
            stats: pv.stats,
        },
    ))
}

fn run_role_script_locked(
    world: &World,
    accounts: &mut HashMap<String, Account>,
    acct_name: &str,
    script: &str,
    func: &str,
    sel: Option<i32>,
) -> Result<(ScriptOutcome, RoleSnapshot), String> {
    let mut pv = {
        let role = accounts
            .get(acct_name)
            .and_then(|a| a.role.as_ref())
            .ok_or_else(|| "enter first".to_string())?;
        {
            let mut missions = world.missions.lock().expect("missions");
            missions.bind_player(acct_name, role.character_id, &role.name);
            refresh_target_views(&mut missions, accounts);
        }
        ScriptPlayerView {
            name: role.name.clone(),
            world: role.world,
            x: role.x,
            y: role.y,
            stats: role.stats.clone(),
            now: world.frames.load(Ordering::Relaxed),
        }
    };
    let result = run_view_script(world, &mut pv, script, func, sel);
    apply_target_writes(world, accounts);
    let outcome = result?;
    if !outcome.mission_messages.is_empty()
        || !outcome.mission_group_messages.is_empty()
        || !outcome.logout_rv_writes.is_empty()
        || !outcome.global_news.is_empty()
    {
        apply_logout_rv_writes(accounts, &outcome.logout_rv_writes);
        deliver_mission_messages(
            world,
            accounts,
            &outcome.mission_messages,
            &outcome.mission_message_targets,
            &outcome.mission_group_messages,
            &outcome.mission_group_targets,
        );
        deliver_global_news(accounts, &outcome.global_news);
    }
    Ok((
        outcome,
        RoleSnapshot {
            world: pv.world,
            x: pv.x,
            y: pv.y,
            stats: pv.stats,
        },
    ))
}

fn apply_world_effects(world: &World, outcome: &mut ScriptOutcome, now: u64) {
    if !outcome.added_npcs.is_empty() {
        let built: Vec<NpcInstance> = {
            let root = world.root.lock().expect("root");
            outcome
                .added_npcs
                .iter()
                .filter_map(|req| {
                    build_dynamic_npc(
                        req.id,
                        req.template,
                        req.level,
                        req.world,
                        req.x,
                        req.y,
                        &root,
                        &world.npc_templates,
                    )
                })
                .collect()
        };
        if !built.is_empty() {
            let mut npcs = world.npcs.lock().expect("npcs");
            for npc in built {
                if !npcs.iter().any(|existing| existing.id == npc.id) {
                    npcs.push(npc);
                }
            }
        }
    }
    for &world_id in &outcome.revive_all_worlds {
        let mut npcs = world.npcs.lock().expect("npcs");
        for npc in npcs.iter_mut() {
            if npc.world == world_id {
                npc.hp = npc.hp_max;
                npc.x = npc.spawn_x;
                npc.y = npc.spawn_y;
                npc.aggro = None;
                npc.patrol_target = None;
                npc.poison = None;
                npc.next_patrol_tick = now.saturating_add(54);
                npc.state = NpcState::Stand;
            }
        }
    }
}

fn refresh_target_views(missions: &mut MissionState, accounts: &HashMap<String, Account>) {
    let views = accounts
        .iter()
        .filter_map(|(name, account)| {
            let role = account.role.as_ref()?;
            let index = missions.directory.index_of_account(name)?;
            (missions.directory.get(index)?.character_id == role.character_id).then_some((
                index,
                TargetView {
                    world: role.world,
                    camp: role.stats.camp,
                    cur_camp: role.stats.cur_camp,
                    sex: role.stats.sex,
                    tasks: role.stats.tasks.clone(),
                },
            ))
        })
        .collect();
    missions.set_target_views(views);
}

fn apply_target_writes(world: &World, accounts: &mut HashMap<String, Account>) {
    let writes = world.missions.lock().expect("missions").take_target_writes();
    let mut to_save: HashSet<String> = HashSet::new();
    let mut to_sync: HashSet<String> = HashSet::new();
    for write in writes {
        let Some(role) = accounts
            .get_mut(&write.account)
            .and_then(|a| a.role.as_mut())
            .filter(|r| r.character_id == write.character_id)
        else {
            continue;
        };
        match write.op {
            TargetOp::CurCamp(value) => {
                role.stats.cur_camp = value;
                to_save.insert(write.account);
            }
            TargetOp::Task(id, value) => {
                role.stats.tasks.insert(id, value);
                to_save.insert(write.account);
            }
            TargetOp::RevPos(rev_world, index) => {
                role.stats.rev_pos = (rev_world, index);
                to_save.insert(write.account);
            }
            TargetOp::Warp(to, x, y) => {
                let pos = playable_position(world, to, x, y);
                (role.world, role.x, role.y) = pos;
                role.pending_warp = Some(pos);
                role.active_sale = None;
                role.close_box();
                role.last_trap_id = 0;
                to_sync.insert(write.account.clone());
                to_save.insert(write.account);
            }
            TargetOp::FightState(value) => {
                role.stats.fight_state = value;
                to_sync.insert(write.account);
            }
            TargetOp::TaskTemp(id, value) => {
                role.stats.task_temps.insert(id, value);
            }
            TargetOp::LogoutRv(value) => role.stats.logout_rv = value,
            TargetOp::Message(text) => role.pending_msgs.push(text),
            TargetOp::EarnCash(amount) => {
                if amount > 0 {
                    role.stats.cash = role.stats.cash.saturating_add(amount);
                }
                to_save.insert(write.account);
            }
            TargetOp::LeadExp(amount) => {
                role.stats.add_lead_exp(amount, &world.player_tables);
                to_save.insert(write.account);
            }
            TargetOp::Repute(amount) => {
                role.stats.repute = role.stats.repute.saturating_add(amount);
                to_save.insert(write.account);
            }
            TargetOp::AddItem(item) => {
                if role.stats.bag.len() < BAG_CAPACITY {
                    role.stats.bag.push(*item);
                    role.pending_events.push(role.stats.inv_lines(&world.player_tables.item_names).trim_end().to_string());
                    to_save.insert(write.account);
                }
            }
            TargetOp::DeathScript(script) => {
                role.stats.death_script = script;
            }
        }
        role.stat_dirty = true;
    }
    for name in &to_sync {
        if let Some(role) = accounts.get_mut(name).and_then(|a| a.role.as_mut()) {
            let _ = sync_zone_fight_state(&world.safe_zones, role);
        }
    }
    for name in &to_save {
        if let Some(role) = accounts.get_mut(name).and_then(|a| a.role.as_mut()) {
            if !persist(world, role) {
                role.save_pending = true;
            }
        }
    }
}

fn apply_logout_rv_writes(accounts: &mut HashMap<String, Account>, writes: &[(String, i64, i32)]) {
    for (account, character_id, value) in writes {
        if let Some(role) = accounts
            .get_mut(account)
            .and_then(|a| a.role.as_mut())
            .filter(|r| r.character_id == *character_id)
        {
            role.stats.logout_rv = *value;
        }
    }
}

fn deliver_mission_indices(
    accounts: &mut HashMap<String, Account>,
    missions: &MissionState,
    mission_world: i32,
    indices: &[u64],
    text: &str,
) {
    for &index in indices {
        let Some(player) = missions.directory.get(index as i64) else {
            continue;
        };
        let Some(role) = accounts
            .get_mut(&player.account)
            .and_then(|a| a.role.as_mut())
            .filter(|r| r.character_id == player.character_id)
        else {
            continue;
        };
        if mission_world == 0 || role.world == mission_world {
            role.pending_msgs.push(text.to_string());
            role.stat_dirty = true;
        }
    }
}

fn deliver_mission_messages(
    world: &World,
    accounts: &mut HashMap<String, Account>,
    msgs: &[(i32, i32, String)],
    targets: &[Vec<u64>],
    group_msgs: &[(i32, i32, i32, String)],
    group_targets: &[Vec<u64>],
) {
    if msgs.is_empty() && group_msgs.is_empty() {
        return;
    }
    let missions = world.missions.lock().expect("missions");
    for (i, (mission_world, mission_id, text)) in msgs.iter().enumerate() {
        let recipients = targets
            .get(i)
            .cloned()
            .unwrap_or_else(|| missions.recipients(*mission_world, *mission_id));
        deliver_mission_indices(accounts, &missions, *mission_world, &recipients, text);
    }
    for (i, (mission_world, mission_id, group, text)) in group_msgs.iter().enumerate() {
        let recipients = group_targets
            .get(i)
            .cloned()
            .unwrap_or_else(|| missions.recipients_group(*mission_world, *mission_id, *group));
        deliver_mission_indices(accounts, &missions, *mission_world, &recipients, text);
    }
}

fn deliver_global_news(accounts: &mut HashMap<String, Account>, news: &[String]) {
    if news.is_empty() {
        return;
    }
    for text in news {
        for acc in accounts.values_mut() {
            if let Some(role) = acc.role.as_mut() {
                role.pending_msgs.push(text.clone());
                role.stat_dirty = true;
            }
        }
    }
}

fn run_view_script(
    world: &World,
    pv: &mut ScriptPlayerView,
    script: &str,
    func: &str,
    sel: Option<i32>,
) -> Result<ScriptOutcome, String> {
    let mut outcome = {
        let root = world.root.lock().expect("root");
        let mut missions = world.missions.lock().expect("missions");
        run_script_with_env(
            &root,
            &world.player_tables,
            &world.loaded_worlds,
            script,
            func,
            sel,
            pv,
            Some(ItemGrantEnv {
                catalog: &world.item_catalog,
                next_uid: &world.next_uid,
            }),
            ScriptWorldEnv {
                missions: &mut missions,
                mission_id: 1,
                npc_templates: Some(&world.npc_templates),
                next_npc_id: Some(&world.next_npc_id),
            },
        )?
    };
    apply_world_effects(world, &mut outcome, pv.now);
    if outcome.warped.is_some() {
        let pos = playable_position(world, pv.world, pv.x, pv.y);
        (pv.world, pv.x, pv.y) = pos;
        outcome.warped = Some(pos);
    }
    Ok(outcome)
}

fn tick_role_timers(world: &World, accounts: &mut HashMap<String, Account>, now: u64) {
    let mut pending_mission_msgs: Vec<(i32, i32, String)> = Vec::new();
    let mut pending_mission_targets: Vec<Vec<u64>> = Vec::new();
    let mut pending_group_msgs: Vec<(i32, i32, i32, String)> = Vec::new();
    let mut pending_group_targets: Vec<Vec<u64>> = Vec::new();
    let mut pending_global_news: Vec<String> = Vec::new();
    let mut pending_logout_rv: Vec<(String, i64, i32)> = Vec::new();
    refresh_target_views(&mut world.missions.lock().expect("missions"), accounts);
    for (acct_name, acc) in accounts.iter_mut() {
        let Some(role) = acc.role.as_mut() else {
            continue;
        };
        let Some(timer) = role.stats.timer.filter(|t| t.deadline <= now) else {
            continue;
        };
        let before = role.clone();
        role.stats.timer = Some(crate::player::RoleTimer {
            deadline: now + u64::from(timer.interval),
            ..timer
        });
        let Some(script) = world.player_tables.timer_scripts.get(&timer.id).cloned() else {
            eprintln!("timer {} of {} has no TimerTask.txt script", timer.id, role.name);
            continue;
        };
        world
            .missions
            .lock()
            .expect("missions")
            .bind_player(acct_name, role.character_id, &role.name);
        let mut pv = ScriptPlayerView {
            name: role.name.clone(),
            world: role.world,
            x: role.x,
            y: role.y,
            stats: role.stats.clone(),
            now,
        };
        let outcome = match run_view_script(world, &mut pv, &script, "OnTimer", None) {
            Ok(outcome) => outcome,
            Err(e) => {
                eprintln!("timer {} script {script} for {}: {e}", timer.id, role.name);
                continue;
            }
        };
        pending_mission_msgs.extend(outcome.mission_messages.iter().cloned());
        pending_mission_targets.extend(outcome.mission_message_targets.iter().cloned());
        pending_group_msgs.extend(outcome.mission_group_messages.iter().cloned());
        pending_group_targets.extend(outcome.mission_group_targets.iter().cloned());
        pending_global_news.extend(outcome.global_news.iter().cloned());
        role.world = pv.world;
        role.x = pv.x;
        role.y = pv.y;
        role.stats = pv.stats;
        let _ = sync_zone_fight_state(&world.safe_zones, role);
        if !commit_change(world, role, before) {
            continue;
        }
        pending_logout_rv.extend(outcome.logout_rv_writes);
        role.pending_msgs.extend(outcome.messages);
        match outcome.dialog {
            Some(LuaDialog::Select { text, .. }) if !text.is_empty() => role.pending_msgs.push(text),
            Some(LuaDialog::Talk { pages, .. }) => role.pending_msgs.extend(pages),
            _ => {}
        }
        if outcome.skills_changed {
            let mut lines = role.stats.skill_lines(&world.player_tables);
            lines.push_str("skills_end");
            role.pending_events.push(lines);
        }
        if outcome.bag_changed {
            role.pending_events.push(role.stats.inv_lines(&world.player_tables.item_names).trim_end().to_string());
        }
        if let Some(pos) = outcome.warped {
            role.active_sale = None;
            role.close_box();
            role.pending_warp = Some(pos);
        }
        if outcome.open_box {
            let lines = open_box_for_role(role, &world.player_tables.item_names);
            role.pending_events.push(lines.trim_end().to_string());
        }
        role.stat_dirty = true;
    }
    apply_target_writes(world, accounts);
    apply_logout_rv_writes(accounts, &pending_logout_rv);
    deliver_mission_messages(
        world,
        accounts,
        &pending_mission_msgs,
        &pending_mission_targets,
        &pending_group_msgs,
        &pending_group_targets,
    );
    deliver_global_news(accounts, &pending_global_news);
}

fn tick_mission_timers(world: &World, accounts: &mut HashMap<String, Account>, now: u64) {
    let due = {
        let mut missions = world.missions.lock().expect("missions");
        missions.due_timers(now)
    };
    for (world_id, mission_id, timer_id) in due {
        let still_armed = {
            let missions = world.missions.lock().expect("missions");
            missions.has_timer(world_id, mission_id, timer_id)
        };
        if !still_armed {
            continue;
        }
        let Some(script) = world.player_tables.timer_scripts.get(&timer_id).cloned() else {
            eprintln!("mission {mission_id} timer {timer_id} has no TimerTask.txt script");
            continue;
        };
        let mut pv = ScriptPlayerView {
            name: String::new(),
            world: world_id,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&world.player_tables),
            now,
        };
        let result = {
            let root = world.root.lock().expect("root");
            let mut missions = world.missions.lock().expect("missions");
            refresh_target_views(&mut missions, accounts);
            run_script_with_env(
                &root,
                &world.player_tables,
                &world.loaded_worlds,
                &script,
                "OnTimer",
                None,
                &mut pv,
                Some(ItemGrantEnv {
                    catalog: &world.item_catalog,
                    next_uid: &world.next_uid,
                }),
                ScriptWorldEnv {
                    missions: &mut missions,
                    mission_id,
                    npc_templates: Some(&world.npc_templates),
                    next_npc_id: Some(&world.next_npc_id),
                },
            )
        };
        apply_target_writes(world, accounts);
        let mut outcome = match result {
            Ok(outcome) => outcome,
            Err(e) => {
                eprintln!("mission {mission_id} timer {timer_id} script {script}: {e}");
                continue;
            }
        };
        apply_world_effects(world, &mut outcome, now);
        apply_logout_rv_writes(accounts, &outcome.logout_rv_writes);
        if outcome.open_box {
            let recipients: Vec<(String, i64)> = {
                let missions = world.missions.lock().expect("missions");
                missions
                    .recipients(world_id, mission_id)
                    .into_iter()
                    .filter_map(|index| {
                        missions
                            .directory
                            .get(i64::try_from(index).ok()?)
                            .map(|player| (player.account.clone(), player.character_id))
                    })
                    .collect()
            };
            for (account, character_id) in recipients {
                if let Some(role) = accounts
                    .get_mut(&account)
                    .and_then(|a| a.role.as_mut())
                    .filter(|r| r.character_id == character_id && (world_id == 0 || r.world == world_id))
                {
                    let lines = open_box_for_role(role, &world.player_tables.item_names);
                    role.pending_events.push(lines.trim_end().to_string());
                    role.stat_dirty = true;
                }
            }
        }
        deliver_mission_messages(
            world,
            accounts,
            &outcome.mission_messages,
            &outcome.mission_message_targets,
            &outcome.mission_group_messages,
            &outcome.mission_group_targets,
        );
        deliver_global_news(accounts, &outcome.global_news);
    }
}

struct RoleSnapshot {
    world: i32,
    x: i32,
    y: i32,
    stats: CharacterStats,
}

fn apply_role_snapshot(role: &mut Role, snap: RoleSnapshot, outcome: &ScriptOutcome) {
    if outcome.warped.is_some() {
        role.world = snap.world;
        role.x = snap.x;
        role.y = snap.y;
        role.pending_warp = None;
    } else if role.pending_warp.is_none() {
        role.world = snap.world;
        role.x = snap.x;
        role.y = snap.y;
    }
    role.stats = snap.stats;
}

fn compute_jump_pos(
    obstacles: &HashMap<(i32, i32, i32), jx_data::Obstacles>,
    traps: &HashMap<(i32, i32, i32), u32>,
    toggle_gate_tids: &HashSet<u32>,
    world_id: i32,
    x0: i32,
    y0: i32,
    tx: i32,
    ty: i32,
) -> Option<(i32, i32)> {
    const MAX_DIST: f64 = 400.0;
    const JUMP_STEP: f64 = 12.0;

    let dx = (tx - x0) as f64;
    let dy = (ty - y0) as f64;
    let raw_dist = (dx * dx + dy * dy).sqrt();
    if raw_dist < 16.0 {
        return None;
    }
    let steps = (raw_dist.min(MAX_DIST) / JUMP_STEP).floor() as i32;
    if steps < 1 {
        return None;
    }
    let ux = dx / raw_dist;
    let uy = dy / raw_dist;
    let mut last_valid = None;

    for i in 1..=steps {
        let sx = x0 + (ux * JUMP_STEP * i as f64).round() as i32;
        let sy = y0 + (uy * JUMP_STEP * i as f64).round() as i32;
        let ((rx, ry), cell) = jx_data::locate(sx, sy);
        let Some(grid) = obstacles.get(&(world_id, rx, ry)) else {
            break;
        };
        if traps
            .get(&(world_id, sx.div_euclid(32), sy.div_euclid(32)))
            .is_some_and(|tid| !toggle_gate_tids.contains(tid))
        {
            break;
        }
        match jx_data::obstacle_kind(grid, cell) {
            jx_data::OBSTACLE_NULL => last_valid = Some((sx, sy)),
            jx_data::OBSTACLE_NORMAL | jx_data::OBSTACLE_FLY => break,
            _ => {} // OBSTACLE_JUMP | OBSTACLE_JUMP_FLY: leap over
        }
    }

    last_valid.filter(|&(lx, ly)| scene_dist(x0, y0, lx, ly) >= 16.0)
}

fn select_role(
    world: &World,
    session: &mut Session,
    name: &str,
    account_id: i64,
    target_id: i64,
) -> String {
    let mut accounts = world.accounts.lock().expect("accounts");
    let Some(record) = accounts.get_mut(name) else {
        return "fail login first\n".to_string();
    };
    if let Some(role) = record.role.as_ref() {
        if session.selected != Some(role.character_id) {
            return "fail already_online\n".into();
        }
        if role.character_id == target_id {
            session.selected = Some(target_id);
            return format!("ok {} {} {} {}\n", role.name, role.world, role.x, role.y);
        }
        if !persist(world, role) {
            return SAVE_FAILED.into();
        }
    }
    if record.pending_close.is_some() {
        return SAVE_FAILED.into();
    }
    let row = match world.store.load_character(target_id) {
        Ok(Some(row)) if row.account_id == account_id => row,
        Ok(_) => return "fail no_character\n".to_string(),
        Err(e) => {
            eprintln!("load character {target_id}: {e}");
            return "fail character_unavailable\n".into();
        }
    };
    let role = load_role(world, &row);
    let reply = format!("ok {} {} {} {}\n", role.name, role.world, role.x, role.y);
    world
        .missions
        .lock()
        .expect("missions")
        .bind_player(name, role.character_id, &role.name);
    record.role = Some(role);
    session.selected = Some(target_id);
    reply
}

fn dev_enabled() -> bool {
    std::env::var("JX_DEV").is_ok_and(|v| v == "1")
}

fn command(line: &str, session: &mut Session, world: &World) -> String {
    command_with_dev(line, session, world, dev_enabled())
}

fn command_with_dev(line: &str, session: &mut Session, world: &World, dev: bool) -> String {
    let mut parts = line.split_whitespace();
    let Some(verb) = parts.next() else {
        return "fail empty\n".to_string();
    };
    // Only the session which acquired the role under the accounts lock may use it.
    if session.selected.is_none()
        && session.account.is_some()
        && !matches!(
            verb,
            "register"
                | "login"
                | "listchars"
                | "createchar"
                | "delchar"
                | "enter"
                | "selectchar"
                | "logout"
                | "quit"
        )
    {
        return "fail enter first\n".into();
    }
    match verb {
        "register" => {
            let Some(name) = parts.next() else {
                return "fail register <account> <password>\n".to_string();
            };
            let Some(password) = parts.next() else {
                return "fail register <account> <password>\n".to_string();
            };
            match world.store.create_account(name, password) {
                Ok(_) => "ok register\n".to_string(),
                Err(crate::store::StoreError::Exists) => "fail exists\n".to_string(),
                Err(e) => format!("fail {e}\n"),
            }
        }
        "login" => {
            let Some(name) = parts.next() else {
                return "fail login <account> <password>\n".to_string();
            };
            let Some(password) = parts.next() else {
                return "fail login <account> <password>\n".to_string();
            };
            match world.store.account_exists(name) {
                Ok(true) => {}
                Ok(false) => return "fail no_account\n".to_string(),
                Err(e) => return format!("fail {e}\n"),
            }
            let account_id = match world.store.authenticate(name, password) {
                Ok(Some(id)) => id,
                Ok(None) => return "fail password\n".to_string(),
                Err(e) => return format!("fail {e}\n"),
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            if session.account.is_some() {
                return "fail already_logged_in\n".into();
            }
            let record = accounts.entry(name.to_string()).or_insert(Account {
                account_id,
                role: None,
                pending_close: None,
            });
            if record.account_id != account_id || record.role.is_some() {
                return "fail already_online\n".into();
            }
            if record.pending_close.is_some() {
                return SAVE_FAILED.into();
            }
            session.account = Some(name.to_string());
            session.account_id = Some(account_id);
            session.selected = None;
            "ok\n".to_string()
        }
        "enter" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(account_id) = session.account_id else {
                return "fail login first\n".to_string();
            };
            let Some(role_name) = parts.next() else {
                return "fail enter <role name>\n".to_string();
            };
            {
                let accounts = world.accounts.lock().expect("accounts");
                let Some(record) = accounts.get(&name) else {
                    return "fail login first\n".to_string();
                };
                if let (Some(selected), Some(role)) = (session.selected, record.role.as_ref()) {
                    if role.character_id == selected {
                        session.selected = Some(selected);
                        return format!("ok {} {} {} {}\n", role.name, role.world, role.x, role.y);
                    }
                }
            }
            let chars = match world.store.list_characters(account_id) {
                Ok(chars) => chars,
                Err(e) => return format!("fail {e}\n"),
            };
            let target_id = if let Some(selected) = session.selected {
                selected
            } else if let Some(found) = chars.iter().find(|c| c.name == role_name) {
                found.id
            } else if chars.len() == 1 {
                chars[0].id
            } else if chars.is_empty() {
                return "fail no_character\n".to_string();
            } else {
                return "fail selectchar_first\n".to_string();
            };
            select_role(world, session, &name, account_id, target_id)
        }
        "listchars" => {
            if session.account.is_none() {
                return "fail login first\n".to_string();
            }
            let Some(account_id) = session.account_id else {
                return "fail login first\n".to_string();
            };
            match world.store.list_characters(account_id) {
                Ok(chars) => {
                    let mut out = String::new();
                    for c in &chars {
                        out.push_str(&format!(
                            "char {} {} {} {} {} {} {} {}\n",
                            c.id, c.name, c.level, c.world, c.x, c.y, c.series, c.sex
                        ));
                    }
                    out.push_str(&format!("ok listchars {}\n", chars.len()));
                    out
                }
                Err(e) => format!("fail {e}\n"),
            }
        }
        "createchar" => {
            if session.account.is_none() {
                return "fail login first\n".to_string();
            }
            let Some(account_id) = session.account_id else {
                return "fail login first\n".to_string();
            };
            let Some(char_name) = parts.next() else {
                return "fail createchar\n".to_string();
            };
            let series: i32 = match parts.next() {
                None => 1,
                Some(tok) => match tok.parse::<i32>() {
                    Ok(v) if (0..=4).contains(&v) => v,
                    _ => return "fail bad_series\n".to_string(),
                },
            };
            let sex: i32 = match parts.next() {
                None => 0,
                Some(tok) => match tok.parse::<i32>() {
                    Ok(v) if (0..=1).contains(&v) => v,
                    _ => return "fail bad_sex\n".to_string(),
                },
            };
            let mut stats = CharacterStats::new_wood(&world.player_tables);
            stats.series = series as u8;
            stats.sex = sex;
            let snap = PersistedCharacter {
                id: 0,
                account_id,
                name: char_name.to_string(),
                series: stats.series as i32,
                level: stats.level,
                exp: stats.exp,
                life: stats.life,
                life_max: stats.life_max,
                mana: stats.mana,
                mana_max: stats.mana_max,
                stamina: stats.stamina,
                stamina_max: stats.stamina_max,
                strength: stats.strength,
                dexterity: stats.dexterity,
                vitality: stats.vitality,
                energy: stats.energy,
                attr_points: stats.attr_points,
                skill_points: stats.skill_points,
                cash: stats.cash,
                world: world.spawn_world,
                x: world.spawn_x,
                y: world.spawn_y,
                created_at: 0,
                updated_at: 0,
                skills: stats.skills.clone(),
                bag: stats.bag.clone(),
                storage: stats.storage.clone(),
                storage_cash: stats.storage_cash,
                equipped: stats.equipped.iter().cloned().collect(),
                tasks: stats.tasks.clone(),
                faction: stats.faction.clone(),
                camp: stats.camp,
                cur_camp: stats.cur_camp,
                rank: stats.rank,
                sex: stats.sex,
                rev_world: stats.rev_pos.0,
                rev_index: stats.rev_pos.1,
                return_world: stats.return_pos.0,
                return_x: stats.return_pos.1,
                return_y: stats.return_pos.2,
                lead_exp: stats.lead_exp,
                lead_level: stats.lead_level,
                repute: stats.repute,
                event_items: stats.event_items.clone(),
            };
            match world.store.create_character(account_id, &snap) {
                Ok(id) => format!(
                    "char {id} {char_name} {} {} {} {} {} {}\nok createchar {id}\n",
                    snap.level, snap.world, snap.x, snap.y, snap.series, snap.sex
                ),
                Err(crate::store::StoreError::NameTaken) => "fail name_taken\n".to_string(),
                Err(e) => format!("fail {e}\n"),
            }
        }
        "delchar" => {
            if session.account.is_none() {
                return "fail login first\n".to_string();
            }
            let Some(account_id) = session.account_id else {
                return "fail login first\n".to_string();
            };
            let Some(target_id) = parts.next().and_then(|v| v.parse::<i64>().ok()) else {
                return "fail delchar <id>\n".to_string();
            };
            {
                let accounts = world.accounts.lock().expect("accounts");
                let online = accounts.values().any(|a| {
                    a.role.as_ref().is_some_and(|r| r.character_id == target_id)
                        || a.pending_close
                            .as_ref()
                            .is_some_and(|p| p.id == target_id)
                });
                if online {
                    return "fail char_online\n".to_string();
                }
            }
            match world.store.delete_character(account_id, target_id) {
                Ok(true) => match world.store.list_characters(account_id) {
                    Ok(chars) => {
                        let mut out = String::new();
                        for c in &chars {
                            out.push_str(&format!(
                                "char {} {} {} {} {} {} {} {}\n",
                                c.id, c.name, c.level, c.world, c.x, c.y, c.series, c.sex
                            ));
                        }
                        out.push_str(&format!("ok delchar {target_id}\n"));
                        out
                    }
                    Err(e) => format!("fail {e}\n"),
                },
                Ok(false) => "fail no_character\n".to_string(),
                Err(e) => format!("fail {e}\n"),
            }
        }
        "selectchar" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(account_id) = session.account_id else {
                return "fail login first\n".to_string();
            };
            let Some(arg) = parts.next() else {
                return "fail selectchar <id-or-name>\n".to_string();
            };
            let chars = match world.store.list_characters(account_id) {
                Ok(chars) => chars,
                Err(e) => return format!("fail {e}\n"),
            };
            let target_id = if let Ok(id) = arg.parse::<i64>() {
                chars.iter().find(|c| c.id == id).map(|c| c.id)
            } else {
                chars.iter().find(|c| c.name == arg).map(|c| c.id)
            };
            let Some(target_id) = target_id else {
                return "fail no_character\n".to_string();
            };
            select_role(world, session, &name, account_id, target_id)
        }
        "logout" => {
            if session.account.is_none() {
                return "fail login first\n".to_string();
            }
            if !close_session(world, session, false) {
                return SAVE_FAILED.into();
            }
            "ok logout\n".to_string()
        }
        // move <x> <y> [stand|walk|run]
        "move" => {
            let (Some(name), Some(x), Some(y)) = (
                session.account.clone(),
                parts.next().and_then(|v| v.parse::<i32>().ok()),
                parts.next().and_then(|v| v.parse::<i32>().ok()),
            ) else {
                return "fail move <x> <y> [stand|walk|run]\n".to_string();
            };
            let req_state = parts
                .next()
                .map(MoveState::parse)
                .unwrap_or(MoveState::Stand);
            let (prev_fight, trap_vpath, pre_trap_tuple): (
                i32,
                Option<String>,
                StateSig,
            ) = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                let prev_fight = role.stats.fight_state;
                role.stats.move_state = if req_state == MoveState::Run
                    && role.stats.fight_state != 0
                    && role.stats.stamina <= 0
                {
                    MoveState::Walk
                } else {
                    req_state
                };
                // A region with no file is empty: treat it as blocked. Inside
                // a loaded region only the cell's obstacle kind matters.
                let ((rx, ry), cell) = jx_data::locate(x, y);
                let free = world
                    .obstacles
                    .get(&(role.world, rx, ry))
                    .is_some_and(|g| !jx_data::is_blocked(g, cell));
                if !free || (x - role.x).abs() > 1200 || (y - role.y).abs() > 2400 {
                    return format!("fail blocked {} {}\n", role.x, role.y);
                }
                let old_x = role.x;
                let old_y = role.y;
                role.x = x;
                role.y = y;

                let has_safe_zone = world.safe_zones.contains_key(&role.world);
                let steps = ((x - old_x).abs().max((y - old_y).abs()) / 16).max(1);
                let mut hit_trap: Option<u32> = None;
                for i in 0..=steps {
                    let sx = old_x + (x - old_x) * i / steps;
                    let sy = old_y + (y - old_y) * i / steps;
                    if let Some(&tid) =
                        world
                            .traps
                            .get(&(role.world, sx.div_euclid(32), sy.div_euclid(32)))
                    {
                        if has_safe_zone && world.toggle_gate_tids.contains(&tid) {
                            continue;
                        }
                        hit_trap = Some(tid);
                        break;
                    }
                }
                let vpath = if let Some(tid) = hit_trap {
                    if tid != role.last_trap_id {
                        role.last_trap_id = tid;
                        world.trap_scripts.get(&tid).cloned()
                    } else {
                        None
                    }
                } else {
                    role.last_trap_id = 0;
                    None
                };
                (prev_fight, vpath, state_sig(role))
            };

            let trap_result = trap_vpath
                .as_ref()
                .and_then(|vp| run_role_script(world, &name, vp, "main", None).ok());

            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let mut out = String::new();
            let before = trap_result.as_ref().map(|_| role.clone());
            let mut trap_warped = false;
            if let Some((outcome, snap)) = trap_result {
                let keep_move = role.stats.move_state;
                if snap.world != role.world || outcome.warped.is_some() {
                    role.active_sale = None;
                    role.close_box();
                }
                apply_role_snapshot(role, snap, &outcome);
                role.stats.move_state = keep_move;
                trap_warped = outcome.warped.is_some();
                if outcome.warped.is_some() {
                    role.last_trap_id = 0;
                }
                for m in outcome.messages {
                    out.push_str(&format!("msg {}\n", clean_line(&m)));
                }
                if outcome.bag_changed {
                    out.push_str(&role.stats.inv_lines(&world.player_tables.item_names));
                }
                if let Some((w, wx, wy)) = outcome.warped {
                    out.push_str(&format!("warp {w} {wx} {wy}\n"));
                }
                if outcome.open_box {
                    out.push_str(&open_box_for_role(role, &world.player_tables.item_names));
                }
            }
            if let Some((bw, bx, by)) = role.box_pos {
                if bw != role.world || scene_dist(bx, by, role.x, role.y) > EXEC_DISTANCE {
                    role.close_box();
                }
            }
            let _ = sync_zone_fight_state(&world.safe_zones, role);
            if let Some(before) =
                before.filter(|_| trap_warped || state_sig(role) != pre_trap_tuple)
            {
                if !commit_change(world, role, before) {
                    return SAVE_FAILED.into();
                }
            }
            if role.stats.fight_state != prev_fight {
                if role.stats.fight_state != 0 {
                    out.push_str("msg Bạn đã rời khu an toàn trong thành (Chiến đấu — chạy sẽ tiêu hao thể lực).\n");
                } else {
                    out.push_str("msg Bạn đã vào khu an toàn trong thành (Phi chiến đấu — không thể chiến đấu, chạy không tốn thể lực).\n");
                }
            }
            let fx = role.x;
            let fy = role.y;
            out.push_str(&role.stats.stat_line(&world.player_tables));
            role.stat_dirty = false;
            flush_pending(role, &world.player_tables, &mut out);
            out.push_str(&format!("ok move {fx} {fy}\n"));
            out
        }
        "stats" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            role.stat_dirty = false;
            format!("{}ok stats\n", role.stats.stat_line(&world.player_tables))
        }
        "skills" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                return "fail enter first\n".to_string();
            };
            format!(
                "{}ok skills\n",
                role.stats.skill_lines(&world.player_tables)
            )
        }
        "addstat" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(kind) = parts.next().and_then(StatKind::parse) else {
                return "fail addstat <str|dex|vit|eng> [amount]\n".to_string();
            };
            let amount = parts
                .next()
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(1);
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let before = role.clone();
            match role.stats.add_stat(kind, amount, &world.player_tables) {
                Ok(()) => {
                    if !commit_change(world, role, before) {
                        return SAVE_FAILED.into();
                    }
                    format!("{}ok addstat\n", role.stats.stat_line(&world.player_tables))
                }
                Err(reason) => format!("fail {reason}\n"),
            }
        }
        "addskill" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(skill_id) = parts.next().and_then(|v| v.parse::<u16>().ok()) else {
                return "fail addskill <id>\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let before = role.clone();
            match role.stats.add_skill(skill_id, &world.player_tables) {
                Ok(_) => {
                    if !commit_change(world, role, before) {
                        return SAVE_FAILED.into();
                    }
                    format!(
                        "{}{}ok addskill {skill_id}\n",
                        role.stats.stat_line(&world.player_tables),
                        role.stats.skill_lines(&world.player_tables)
                    )
                }
                Err(reason) => format!("fail {reason}\n"),
            }
        }
        "addexp" => {
            if !dev {
                return "fail dev_disabled\n".to_string();
            }
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let amount = parts
                .next()
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(100);
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let before = role.clone();
            role.stats.cash = role.stats.cash.saturating_add(50);
            let levels = role.stats.add_exp(amount, &world.player_tables);
            if !commit_change(world, role, before) {
                return SAVE_FAILED.into();
            }
            format!(
                "{}ok addexp {levels}\n",
                role.stats.stat_line(&world.player_tables)
            )
        }
        // jump <tx> <ty>
        "jump" => {
            let (Some(name), Some(tx), Some(ty)) = (
                session.account.clone(),
                parts.next().and_then(|v| v.parse::<i32>().ok()),
                parts.next().and_then(|v| v.parse::<i32>().ok()),
            ) else {
                return "fail jump <tx> <ty>\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            if role.stats.have_magic(210) < 1 {
                return "fail skill_not_learned\n".to_string();
            }
            if role.stats.mana < 1 {
                return "fail no_mana\n".to_string();
            }
            let Some((lx, ly)) = compute_jump_pos(
                &world.obstacles,
                &world.traps,
                &world.toggle_gate_tids,
                role.world,
                role.x,
                role.y,
                tx,
                ty,
            ) else {
                return format!("fail blocked {} {}\n", role.x, role.y);
            };
            let before = role.clone();
            role.stats.mana -= 1;
            if role.stats.move_state == MoveState::Sit {
                role.stats.move_state = MoveState::Stand;
            }
            role.x = lx;
            role.y = ly;
            if let Some((bw, bx, by)) = role.box_pos {
                if bw != role.world || scene_dist(bx, by, role.x, role.y) > EXEC_DISTANCE {
                    role.close_box();
                }
            }
            if !commit_change(world, role, before) {
                return SAVE_FAILED.into();
            }
            let mut out = String::new();
            if let Some(zone_msg) = sync_zone_fight_state(&world.safe_zones, role) {
                out.push_str(&format!("msg {zone_msg}\n"));
            }
            out.push_str(&role.stats.stat_line(&world.player_tables));
            role.stat_dirty = false;
            flush_pending(role, &world.player_tables, &mut out);
            out.push_str(&format!("ok jump {lx} {ly}\n"));
            out
        }
        // talk <npc_id>
        "talk" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(npc_id) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail talk <npc_id>\n".to_string();
            };
            let (script, pre_talk_tuple) = {
                let accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                    return "fail enter first\n".to_string();
                };
                let npcs = world.npcs.lock().expect("npcs");
                let Some(npc) = npcs
                    .iter()
                    .find(|n| n.id == npc_id && n.world == role.world)
                else {
                    return "fail no_npc\n".to_string();
                };
                if npc.kind != 3 {
                    return "fail not_talker\n".to_string();
                }
                if npc.script.is_empty() {
                    return "fail no_script\n".to_string();
                }
                if scene_dist(npc.x, npc.y, role.x, role.y) > 400.0 {
                    return "fail too_far\n".to_string();
                }
                (npc.script.clone(), state_sig(role))
            };
            let (outcome, snap) = match run_role_script(world, &name, &script, "main", None) {
                Ok(r) => r,
                Err(e) => return format!("fail lua {}\n", clean_line(&e)),
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let before = role.clone();
            if snap.world != role.world || outcome.warped.is_some() {
                role.active_sale = None;
                role.close_box();
            }
            apply_role_snapshot(role, snap, &outcome);
            let _ = sync_zone_fight_state(&world.safe_zones, role);
            if outcome.warped.is_some() || state_sig(role) != pre_talk_tuple {
                if !commit_change(world, role, before) {
                    return SAVE_FAILED.into();
                }
            }
            let mut out = String::new();
            emit_script_outcome(script, outcome, role, &world.player_tables, &world.item_catalog, &mut out);
            out.push_str("ok talk\n");
            out
        }
        // obj <obj_id>: click a Box/Prop map object (`KProtocolProcess::ObjMouseClick`).
        "obj" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(obj_id) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail obj <obj_id>\n".to_string();
            };
            let _exec = world.obj_lock.lock().expect("obj_lock");
            let now = world.frames.load(Ordering::Relaxed);
            let (script, hide_after, pre_obj_tuple) = {
                let accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                    return "fail enter first\n".to_string();
                };
                let Some(obj) = world.objs.iter().find(|o| o.id == obj_id && o.world == role.world) else {
                    return "fail no_obj\n".to_string();
                };
                if !obj.interactive() {
                    return "fail not_interactive\n".to_string();
                }
                if !obj.visible_at(now) {
                    return "fail no_obj\n".to_string();
                }
                if scene_dist(obj.x, obj.y, role.x, role.y) > EXEC_DISTANCE {
                    return "fail too_far\n".to_string();
                }
                if obj.kind == crate::objects::ObjKind::Box && obj.box_is_open_at(now) {
                    return "ok obj\n".to_string();
                }
                (obj.script.clone(), obj_id, state_sig(role))
            };
            let (outcome, snap) = match run_role_script(world, &name, &script, "main", None) {
                Ok(r) => r,
                Err(e) => return format!("fail lua {}\n", clean_line(&e)),
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let before = role.clone();
            if snap.world != role.world || outcome.warped.is_some() {
                role.active_sale = None;
                role.close_box();
            }
            apply_role_snapshot(role, snap, &outcome);
            let _ = sync_zone_fight_state(&world.safe_zones, role);
            if outcome.warped.is_some() || state_sig(role) != pre_obj_tuple {
                if !commit_change(world, role, before) {
                    return SAVE_FAILED.into();
                }
            }
            if let Some(hidden) = outcome.prop_hidden {
                if let Some(obj) = world.objs.iter().find(|o| o.id == hide_after) {
                    match obj.kind {
                        crate::objects::ObjKind::Prop => {
                            if hidden {
                                obj.hide_from(now);
                            } else {
                                obj.show();
                            }
                        }
                        crate::objects::ObjKind::Box => {
                            if hidden {
                                obj.open_box_from(now);
                            } else {
                                obj.close_box();
                            }
                        }
                        crate::objects::ObjKind::Other => {}
                    }
                }
            }
            let mut out = String::new();
            emit_script_outcome(script, outcome, role, &world.player_tables, &world.item_catalog, &mut out);
            out.push_str("ok obj\n");
            out
        }
        // choose <idx>
        "choose" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(idx) = parts.next().and_then(|v| v.parse::<usize>().ok()) else {
                return "fail choose <idx>\n".to_string();
            };
            let action = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                // Keep the callback available until its changes have committed.
                let action = match role.dialog.clone() {
                    None => return "dlg_close\nok choose\n".to_string(),
                    Some(ActiveDialog::Talk {
                        script,
                        pages,
                        cursor,
                        callback,
                    }) => {
                        if cursor + 1 < pages.len() {
                            let next_cur = cursor + 1;
                            let text = pages[next_cur].clone();
                            let opt_label = if next_cur + 1 >= pages.len() && callback.is_empty() {
                                "Xác nhận"
                            } else {
                                "Tiếp tục đối thoại"
                            };
                            role.dialog = Some(ActiveDialog::Talk {
                                script,
                                pages,
                                cursor: next_cur,
                                callback,
                            });
                            return format!(
                                "dlg_text {}\ndlg_opt 0 {opt_label}\ndlg_end\nok choose\n",
                                escape_dlg_text(&text)
                            );
                        } else if !callback.is_empty() {
                            Some((script, callback, None))
                        } else {
                            None
                        }
                    }
                    Some(ActiveDialog::Select { script, options }) => {
                        if let Some((_, cb)) = options.get(idx) {
                            if !cb.is_empty() {
                                Some((script, cb.clone(), i32::try_from(idx).ok()))
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    }
                };
                if action.is_none() {
                    role.dialog = None;
                }
                action
            };
            let Some((script, cb, sel)) = action else {
                return "dlg_close\nok choose\n".to_string();
            };
            let pre_choose_tuple = {
                let accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                    return "fail enter first\n".to_string();
                };
                state_sig(role)
            };
            let (outcome, snap) = match run_role_script(world, &name, &script, &cb, sel) {
                Ok(r) => r,
                Err(e) => return format!("fail lua {}\n", clean_line(&e)),
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let before = role.clone();
            if snap.world != role.world || outcome.warped.is_some() {
                role.active_sale = None;
                role.close_box();
            }
            apply_role_snapshot(role, snap, &outcome);
            let _ = sync_zone_fight_state(&world.safe_zones, role);
            if outcome.warped.is_some() || state_sig(role) != pre_choose_tuple {
                if !commit_change(world, role, before) {
                    return SAVE_FAILED.into();
                }
            }
            let mut out = String::new();
            emit_script_outcome(script, outcome, role, &world.player_tables, &world.item_catalog, &mut out);
            out.push_str("ok choose\n");
            out
        }
        // attack <npc_id> [skill_id]
        "attack" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(npc_id) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail attack <npc_id> [skill_id]\n".to_string();
            };
            let skill_id = parts
                .next()
                .and_then(|v| v.parse::<u16>().ok())
                .unwrap_or(53);
            if skill_id == 210 {
                return "fail not_attack_skill\n".to_string();
            }
            let now = world.frames.load(Ordering::Relaxed);

            enum CombatStep {
                Hit {
                    dmg: i32,
                    hp: i32,
                    hp_max: i32,
                },
                Kill {
                    dmg: i32,
                    hp_max: i32,
                    exp: i32,
                    npc_level: i16,
                    npc_name: String,
                    npc_world: i32,
                    npc_x: i32,
                    npc_y: i32,
                    has_drops: bool,
                    script: String,
                    prev_temps: [i32; 3],
                },
                Miss,
            }

            let step = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if role.stats.fight_state == 0 {
                    return "fail safe_zone\n".to_string();
                }
                let prev_temps = kill_temps(&role.stats);
                let skill_lv = if CharacterStats::is_basic_attack(skill_id) {
                    1
                } else {
                    let lv = role.stats.have_magic(skill_id);
                    if lv < 1 {
                        return "fail skill_not_learned\n".to_string();
                    }
                    lv
                };
                if !CharacterStats::is_basic_attack(skill_id)
                    && !role.stats.meets_skill_equip_limit(&world.player_tables, skill_id)
                {
                    return "fail equip_limit\n".to_string();
                }
                let effect = if CharacterStats::is_basic_attack(skill_id) {
                    None
                } else {
                    world.player_tables.skill_effect(skill_id, skill_lv)
                };
                let mana_cost = if CharacterStats::is_basic_attack(skill_id) {
                    0
                } else {
                    effect.map_or(4, |e| e.cost.unwrap_or(0))
                };
                if role.stats.mana < mana_cost {
                    return "fail no_mana\n".to_string();
                }
                let max_range = world.player_tables.skill_range(skill_id) as f64 + 64.0;
                let player_ar = role.stats.attack_rating();
                let seed = now ^ ((npc_id as u64) << 12) ^ (role.x as u64);
                let base_dmg = damage_roll(
                    role.stats.damage_min(),
                    role.stats.damage_max(),
                    seed ^ 0xA55A,
                );

                let mut npcs = world.npcs.lock().expect("npcs");
                let Some(npc) = npcs
                    .iter_mut()
                    .find(|n| n.id == npc_id && n.world == role.world)
                else {
                    return "fail no_npc\n".to_string();
                };
                if npc.kind != 0 {
                    return "fail not_hostile\n".to_string();
                }
                if npc.state.is_dead() {
                    return "fail dead\n".to_string();
                }
                if scene_dist(npc.x, npc.y, role.x, role.y) > max_range {
                    return "fail too_far\n".to_string();
                }

                role.stats.mana -= mana_cost;
                if role.stats.move_state == MoveState::Sit {
                    role.stats.move_state = MoveState::Stand;
                }
                role.last_combat_tick = now;
                let was_unaggroed = npc.aggro.is_none();
                if check_hit_target(player_ar, npc.def, seed) {
                    let dmg = if CharacterStats::is_basic_attack(skill_id) {
                        apply_resist(base_dmg.max(1), npc.resist.physics)
                    } else if let Some(effect) = effect {
                        let total = skill_formula_damage(
                            &effect,
                            role.stats.damage_min(),
                            role.stats.damage_max(),
                            &npc.resist,
                            seed ^ 0x5C11,
                        );
                        total.max(if effect.has_damage_packet() { 0 } else { 1 })
                    } else {
                        apply_resist((base_dmg + skill_lv * 8).max(1), npc.resist.physics)
                    };
                    if let Some(packet) = effect.and_then(|e| e.poison) {
                        npc.poison =
                            receive_poison(npc.poison.as_ref(), packet, now, &name, role.character_id);
                    }
                    npc.hp = (npc.hp - dmg).max(0);
                    if npc.hp <= 0 {
                        npc.state = NpcState::Dead {
                            death_tick: now,
                            revive_at: now + npc.revive_ticks,
                        };
                        npc.aggro = None;
                        npc.poison = None;
                        CombatStep::Kill {
                            dmg,
                            hp_max: npc.hp_max,
                            exp: npc.exp,
                            npc_level: npc.level,
                            npc_name: npc.name.clone(),
                            npc_world: npc.world,
                            npc_x: npc.x,
                            npc_y: npc.y,
                            has_drops: npc.has_drops,
                            script: npc.script.clone(),
                            prev_temps,
                        }
                    } else {
                        if !matches!(npc.state, NpcState::Attack { .. }) {
                            npc.state = NpcState::Hurt { until: now + 4 };
                        }
                        if was_unaggroed {
                            npc.next_attack_tick = now + 8;
                        }
                        npc.aggro = Some(name.clone());
                        CombatStep::Hit {
                            dmg,
                            hp: npc.hp,
                            hp_max: npc.hp_max,
                        }
                    }
                } else {
                    if was_unaggroed {
                        npc.next_attack_tick = now + 8;
                    }
                    npc.aggro = Some(name.clone());
                    CombatStep::Miss
                }
            };

            let mut reward_pending = false;
            let mut death_msgs = Vec::new();
            let mut death_skills_changed = false;
            let mut death_bag_changed = false;
            if let CombatStep::Kill {
                ref script,
                prev_temps,
                ..
            } = step
            {
                if !script.is_empty() {
                    if let Ok((outcome, snap)) = run_role_script(world, &name, script, "OnDeath", None) {
                        death_msgs = outcome.messages;
                        death_skills_changed = outcome.skills_changed;
                        death_bag_changed = outcome.bag_changed;
                        let open_box = outcome.open_box;
                        let mut accounts = world.accounts.lock().expect("accounts");
                        if let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) {
                            role.stats = snap.stats;
                            // Commit the script and kill reward in the same snapshot below.
                            push_training_progress(&role.stats, prev_temps, &mut death_msgs);
                            if open_box {
                                let lines = open_box_for_role(role, &world.player_tables.item_names);
                                role.pending_events.push(lines.trim_end().to_string());
                            }
                        }
                    }
                }
            }

            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let mut out = String::new();
            match step {
                CombatStep::Miss => {
                    out.push_str(&format!("miss {npc_id}\n"));
                }
                CombatStep::Hit { dmg, hp, hp_max } => {
                    let eb = role.stats.compute_equip_bonuses();
                    if eb.steal_life_pct > 0 && role.stats.life > 0 {
                        let leech = (dmg * eb.steal_life_pct / 100).max(1);
                        role.stats.life = (role.stats.life + leech).min(role.stats.life_max);
                    }
                    if eb.steal_mana_pct > 0 {
                        let leech = (dmg * eb.steal_mana_pct / 100).max(1);
                        role.stats.mana = (role.stats.mana + leech).min(role.stats.mana_max);
                    }
                    out.push_str(&format!("hit {npc_id} {dmg} {hp} {hp_max}\n"));
                }
                CombatStep::Kill {
                    dmg,
                    hp_max,
                    exp,
                    npc_level,
                    npc_name,
                    npc_world,
                    npc_x,
                    npc_y,
                    has_drops,
                    ..
                } => {
                    let eb = role.stats.compute_equip_bonuses();
                    if eb.steal_life_pct > 0 && role.stats.life > 0 {
                        let leech = (dmg * eb.steal_life_pct / 100).max(1);
                        role.stats.life = (role.stats.life + leech).min(role.stats.life_max);
                    }
                    if eb.steal_mana_pct > 0 {
                        let leech = (dmg * eb.steal_mana_pct / 100).max(1);
                        role.stats.mana = (role.stats.mana + leech).min(role.stats.mana_max);
                    }
                    out.push_str(&format!("hit {npc_id} {dmg} 0 {hp_max}\n"));
                    let (gained, levels) =
                        role.stats
                            .add_combat_exp(exp, npc_level as i32, &world.player_tables);
                    if !persist(world, role) {
                        // The NPC death is already visible. Retry this reward, never replay the kill.
                        role.save_pending = true;
                        reward_pending = true;
                    }
                    out.push_str(&format!("kill {npc_id} {gained} {levels}\n"));
                    if gained > 0 {
                        let display_name = world.player_tables.npc_names.display(&npc_name);
                        out.push_str(&format!(
                            "msg Đánh bại {display_name}, nhận được {gained} điểm kinh nghiệm!\n"
                        ));
                    }
                    if levels > 0 {
                        out.push_str(&format!(
                            "msg Chúc mừng bạn đã lên cấp {}!\n",
                            role.stats.level
                        ));
                    }
                    if has_drops {
                        let drop_notice =
                            spawn_kill_drops(world, npc_id, npc_level, npc_world, npc_x, npc_y, now);
                        out.push_str(&format!(
                            "msg {drop_notice} — bấm chuột vào vật phẩm để nhặt!\n"
                        ));
                    }
                }
            }
            for m in death_msgs {
                out.push_str(&format!("msg {}\n", clean_line(&m)));
            }
            role.stat_dirty = true;
            flush_pending(role, &world.player_tables, &mut out);
            if death_skills_changed {
                out.push_str(&role.stats.skill_lines(&world.player_tables));
                out.push_str("skills_end\n");
            }
            if death_bag_changed {
                out.push_str(&role.stats.inv_lines(&world.player_tables.item_names));
            }
            if reward_pending {
                out.push_str("fail reward_pending\n");
            } else {
                out.push_str(&format!("ok attack {npc_id}\n"));
            }
            out
        }
        // npcs <x> <y> <rx> [ry]: NPCs in the player's world near (x, y).
        "npcs" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let v: Vec<i32> = parts.filter_map(|p| p.parse().ok()).collect();
            let (cx, cy, rx, ry) = match v[..] {
                [cx, cy, r] => (cx, cy, r.clamp(600, 4000), (r * 2).clamp(1200, 8000)),
                [cx, cy, rx, ry] => (cx, cy, rx.clamp(600, 4000), ry.clamp(1200, 8000)),
                _ => return "fail npcs <x> <y> <rx> [ry]\n".to_string(),
            };
            let now = world.frames.load(Ordering::Relaxed);
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let mut out = String::new();
            flush_pending(role, &world.player_tables, &mut out);
            let role_world = role.world;
            let mut n = 0;
            {
                let npcs = world.npcs.lock().expect("npcs");
                for npc in npcs.iter() {
                    if npc.world == role_world
                        && npc.visible_at(now)
                        && (npc.x - cx).abs() <= rx
                        && (npc.y - cy).abs() <= ry
                    {
                        out.push_str(&format!(
                            "npc {} {} {} {} {} {} {} {} {} {} {}\n",
                            npc.id,
                            npc.x,
                            npc.y,
                            npc.template,
                            npc.cur_frame,
                            npc.kind,
                            npc.level,
                            npc.hp,
                            npc.hp_max,
                            npc.state.protocol_name(),
                            world.player_tables.npc_names.display(&npc.name).replace(' ', "_")
                        ));
                        n += 1;
                    }
                }
            }
            {
                let ground = world.ground_items.lock().expect("ground_items");
                for g in ground.iter() {
                    if g.world == role_world && (g.x - cx).abs() <= rx && (g.y - cy).abs() <= ry {
                        out.push_str(&g.protocol_line(&world.player_tables.item_names));
                    }
                }
            }
            for o in world.objs.iter() {
                if o.world == role_world
                    && o.interactive()
                    && o.visible_at(now)
                    && (o.x - cx).abs() <= rx
                    && (o.y - cy).abs() <= ry
                {
                    let display_name = world
                        .player_tables
                        .obj_names
                        .display_with(&o.name, &world.player_tables.vi);
                    out.push_str(&format!(
                        "obj {} {} {} {} {} {}\n",
                        o.id,
                        o.x,
                        o.y,
                        o.template,
                        o.kind.protocol_name(),
                        display_name.replace(' ', "_")
                    ));
                }
            }
            out.push_str("drops_end\n");
            out.push_str(&format!("ok npcs {n}\n"));
            out
        }
        "inv" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                return "fail enter first\n".to_string();
            };
            format!("{}ok inv\n", role.stats.inv_lines(&world.player_tables.item_names))
        }
        "boxput" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail boxput <uid>\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            if !role.active_box {
                return "fail no_box\n".to_string();
            }
            let Some(idx) = role.stats.bag.iter().position(|i| i.uid == uid) else {
                return "fail no_item\n".to_string();
            };
            if role.stats.storage.len() >= STORAGE_CAPACITY {
                return "fail box_full\n".to_string();
            }
            let before = role.clone();
            let item = role.stats.bag.remove(idx);
            let iname = world.player_tables.item_names.display(&item.name);
            role.stats.storage.push(item);
            if !commit_change(world, role, before) {
                return SAVE_FAILED.into();
            }
            role.stat_dirty = false;
            format!(
                "msg Đã gửi [{iname}] vào rương!\n{}{}ok boxput {uid}\n",
                role.stats.box_lines(&world.player_tables.item_names),
                role.stats.inv_lines(&world.player_tables.item_names)
            )
        }
        "boxget" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail boxget <uid>\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            if !role.active_box {
                return "fail no_box\n".to_string();
            }
            let Some(idx) = role.stats.storage.iter().position(|i| i.uid == uid) else {
                return "fail no_item\n".to_string();
            };
            if role.stats.bag.len() >= BAG_CAPACITY {
                return "fail bag_full\n".to_string();
            }
            let before = role.clone();
            let item = role.stats.storage.remove(idx);
            let iname = world.player_tables.item_names.display(&item.name);
            role.stats.bag.push(item);
            if !commit_change(world, role, before) {
                return SAVE_FAILED.into();
            }
            role.stat_dirty = false;
            format!(
                "msg Đã lấy [{iname}] khỏi rương!\n{}{}ok boxget {uid}\n",
                role.stats.box_lines(&world.player_tables.item_names),
                role.stats.inv_lines(&world.player_tables.item_names)
            )
        }
        "boxcashput" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(amount) = parts.next().and_then(|v| v.parse::<i32>().ok()) else {
                return "fail boxcashput <amount>\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            if !role.active_box {
                return "fail no_box\n".to_string();
            }
            if amount <= 0 {
                return "fail bad_amount\n".to_string();
            }
            if role.stats.cash < amount {
                return "fail not_enough_cash\n".to_string();
            }
            let Some(next_box_cash) = role.stats.storage_cash.checked_add(amount) else {
                return "fail amount_overflow\n".to_string();
            };
            let before = role.clone();
            role.stats.cash -= amount;
            role.stats.storage_cash = next_box_cash;
            if !commit_change(world, role, before) {
                return SAVE_FAILED.into();
            }
            role.stat_dirty = false;
            format!(
                "msg Đã gửi {amount} lượng vào rương!\n{}{}ok boxcashput {amount}\n",
                role.stats.stat_line(&world.player_tables),
                role.stats.box_lines(&world.player_tables.item_names)
            )
        }
        "boxcashget" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(amount) = parts.next().and_then(|v| v.parse::<i32>().ok()) else {
                return "fail boxcashget <amount>\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            if !role.active_box {
                return "fail no_box\n".to_string();
            }
            if amount <= 0 {
                return "fail bad_amount\n".to_string();
            }
            if role.stats.storage_cash < amount {
                return "fail not_enough_cash\n".to_string();
            }
            let Some(next_cash) = role.stats.cash.checked_add(amount) else {
                return "fail amount_overflow\n".to_string();
            };
            let before = role.clone();
            role.stats.storage_cash -= amount;
            role.stats.cash = next_cash;
            if !commit_change(world, role, before) {
                return SAVE_FAILED.into();
            }
            role.stat_dirty = false;
            format!(
                "msg Đã lấy {amount} lượng khỏi rương!\n{}{}ok boxcashget {amount}\n",
                role.stats.stat_line(&world.player_tables),
                role.stats.box_lines(&world.player_tables.item_names)
            )
        }
        "pickup" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(drop_id) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail pickup <drop_id>\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let mut ground = world.ground_items.lock().expect("ground_items");
            let Some(pos) = ground
                .iter()
                .position(|g| g.id == drop_id && g.world == role.world)
            else {
                return "fail no_drop\n".to_string();
            };
            if scene_dist(ground[pos].x, ground[pos].y, role.x, role.y) > 170.0 {
                return "fail too_far\n".to_string();
            }
            if matches!(ground[pos].kind, GroundKind::Item(_))
                && role.stats.bag.len() >= BAG_CAPACITY
            {
                return "fail bag_full\n".to_string();
            }
            let before = role.clone();
            let picked = ground[pos].clone();
            let mut out = String::new();
            match picked.kind {
                GroundKind::Money(amt) => {
                    role.stats.cash = role.stats.cash.saturating_add(amt);
                    if !commit_change(world, role, before) {
                        return SAVE_FAILED.into();
                    }
                    out.push_str(&format!("msg Nhặt được {amt} lượng bạc!\n"));
                    out.push_str(&role.stats.stat_line(&world.player_tables));
                    role.stat_dirty = false;
                }
                GroundKind::Item(item) => {
                    out.push_str(&format!(
                        "msg Nhặt được trang bị [{}]!\n",
                        world.player_tables.item_names.display(&item.name)
                    ));
                    role.stats.bag.push(item);
                    if !commit_change(world, role, before) {
                        return SAVE_FAILED.into();
                    }
                    out.push_str(&role.stats.inv_lines(&world.player_tables.item_names));
                }
            }
            ground.remove(pos);
            out.push_str(&format!("ok pickup {drop_id}\n"));
            out
        }
        "equip" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail equip <uid>\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let before = role.clone();
            match role.stats.equip_from_bag(uid, &world.player_tables, &world.item_catalog) {
                Ok(iname) => {
                    let iname = world.player_tables.item_names.display(&iname);
                    if !commit_change(world, role, before) {
                        return SAVE_FAILED.into();
                    }
                    role.stat_dirty = false;
                    format!(
                        "msg Đã trang bị [{iname}]!\n{}{}ok equip {uid}\n",
                        role.stats.stat_line(&world.player_tables),
                        role.stats.inv_lines(&world.player_tables.item_names)
                    )
                }
                Err(reason) => format!("fail {reason}\n"),
            }
        }
        "unequip" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(slot) = parts.next().and_then(|v| v.parse::<usize>().ok()) else {
                return "fail unequip <slot>\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let before = role.clone();
            match role.stats.unequip_slot(slot, &world.player_tables) {
                Ok(iname) => {
                    let iname = world.player_tables.item_names.display(&iname);
                    if !commit_change(world, role, before) {
                        return SAVE_FAILED.into();
                    }
                    role.stat_dirty = false;
                    format!(
                        "msg Đã tháo [{iname}] về hành trang!\n{}{}ok unequip {slot}\n",
                        role.stats.stat_line(&world.player_tables),
                        role.stats.inv_lines(&world.player_tables.item_names)
                    )
                }
                Err(reason) => format!("fail {reason}\n"),
            }
        }
        "use" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail use <uid>\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let Some(item) = role.stats.bag.iter().find(|i| i.uid == uid) else {
                return "fail no_item\n".to_string();
            };
            let is_portal = world.item_catalog.is_town_portal(item);
            let medicine = world.item_catalog.medicine_attribs(item);
            let iname = world.player_tables.item_names.display(&item.name);
            if medicine.is_some() && !is_portal {
                let before = role.clone();
                for (attr, value, time) in medicine.expect("checked above") {
                    match attr {
                        crate::player::ATTR_LIFE_POTION => {
                            role.stats.life_potion.apply(value, time)
                        }
                        crate::player::ATTR_MANA_POTION => {
                            role.stats.mana_potion.apply(value, time)
                        }
                        crate::player::ATTR_STAMINA => {
                            role.stats.stamina =
                                (role.stats.stamina + value).clamp(0, role.stats.stamina_max);
                        }
                        crate::player::ATTR_POISON_DAMAGE_REDUCE => {
                            let cleared = role.poison.as_mut().is_some_and(|p| {
                                p.state.damage -= value;
                                p.state.damage <= 0
                            });
                            if cleared {
                                role.poison = None;
                            }
                        }
                        _ => {}
                    }
                }
                role.stats.bag.retain(|i| i.uid != uid);
                if role.stats.move_state == MoveState::Sit {
                    role.stats.move_state = MoveState::Stand;
                }
                role.stat_dirty = false;
                if !commit_change(world, role, before) {
                    return SAVE_FAILED.into();
                }
                return format!(
                    "msg Đã dùng [{iname}]!\n{}{}ok use {uid}\n",
                    role.stats.stat_line(&world.player_tables),
                    role.stats.inv_lines(&world.player_tables.item_names)
                );
            }
            if !is_portal {
                return "fail not_usable\n".to_string();
            }
            if role.stats.fight_state == 0 {
                return "msg Không thể dùng Thổ Địa Phù ở đây!\nfail town_portal_peace\n".to_string();
            }
            let Some((dw, dx, dy)) = crate::combat::resolve_revive_target(
                role.stats.rev_pos,
                &world.loaded_worlds,
                &world.obstacles,
            )
            .or_else(|| {
                world
                    .loaded_worlds
                    .contains_key(&world.spawn_world)
                    .then_some((world.spawn_world, world.spawn_x, world.spawn_y))
            }) else {
                return "fail no_revive_point\n".to_string();
            };
            let before = role.clone();
            role.stats.return_pos = (role.world, role.x, role.y);
            role.stats.bag.retain(|i| i.uid != uid);
            role.world = dw;
            role.x = dx;
            role.y = dy;
            role.stats.fight_state = 0;
            if role.stats.move_state == MoveState::Sit {
                role.stats.move_state = MoveState::Stand;
            }
            role.active_sale = None;
            role.close_box();
            role.dialog = None;
            let _ = sync_zone_fight_state(&world.safe_zones, role);
            role.stat_dirty = false;
            if !commit_change(world, role, before) {
                return SAVE_FAILED.into();
            }
            format!(
                "msg Đã ghi lại vị trí hiện tại, trở về thành!\n{}{}warp {dw} {dx} {dy}\nok use {uid}\n",
                role.stats.stat_line(&world.player_tables),
                role.stats.inv_lines(&world.player_tables.item_names)
            )
        }
        "dropitem" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail dropitem <uid>\n".to_string();
            };
            let now = world.frames.load(Ordering::Relaxed);
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let before = role.clone();
            let Some(item) = role.stats.remove_from_bag(uid) else {
                return "fail no_item\n".to_string();
            };
            let iname = world.player_tables.item_names.display(&item.name);
            if !commit_change(world, role, before) {
                return SAVE_FAILED.into();
            }
            let drop_id = world.next_uid.fetch_add(1, Ordering::Relaxed);
            {
                let mut ground = world.ground_items.lock().expect("ground_items");
                ground.push(GroundItem {
                    id: drop_id,
                    world: role.world,
                    x: role.x,
                    y: role.y,
                    spawned_tick: now,
                    kind: GroundKind::Item(item),
                });
            }
            format!(
                "msg Đã vứt bỏ [{iname}]!\n{}ok dropitem {uid}\n",
                role.stats.inv_lines(&world.player_tables.item_names)
            )
        }
        "buy" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(sale_id) = parts.next().and_then(|v| v.parse::<i32>().ok()) else {
                return "fail buy <sale> <tpl>\n".to_string();
            };
            let Some(tpl_idx) = parts.next().and_then(|v| v.parse::<usize>().ok()) else {
                return "fail buy <sale> <tpl>\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            if role.active_sale != Some(sale_id) {
                return "fail no_shop\n".to_string();
            }
            if !world.item_catalog.shop_goods(sale_id).contains(&tpl_idx) {
                return "fail no_goods\n".to_string();
            }
            let before = role.clone();
            let Some(tpl) = world.item_catalog.templates.get(tpl_idx) else {
                return "fail no_goods\n".to_string();
            };
            let price = tpl.price.max(1);
            if role.stats.bag.len() >= BAG_CAPACITY {
                return "fail bag_full\n".to_string();
            }
            if role.stats.cash < price {
                return "fail not_enough_cash\n".to_string();
            }
            let uid = world.next_uid.fetch_add(1, Ordering::Relaxed);
            let series = role.stats.series;
            let Some(item) = world.item_catalog.make_shop_item(tpl_idx, uid, series) else {
                return "fail no_goods\n".to_string();
            };
            let iname = world.player_tables.item_names.display(&item.name);
            role.stats.cash -= price;
            role.stats.bag.push(item);
            if !commit_change(world, role, before) {
                return SAVE_FAILED.into();
            }
            role.stat_dirty = false;
            format!(
                "msg Đã mua [{iname}] với giá {price} lượng!\n{}{}ok buy {tpl_idx}\n",
                role.stats.stat_line(&world.player_tables),
                role.stats.inv_lines(&world.player_tables.item_names)
            )
        }
        "sell" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail sell <uid>\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            if role.active_sale.is_none() {
                return "fail no_shop\n".to_string();
            }
            let before = role.clone();
            let Some(item) = role.stats.remove_from_bag(uid) else {
                return "fail no_item\n".to_string();
            };
            let credit = (item.price / 2).max(1);
            let iname = world.player_tables.item_names.display(&item.name);
            role.stats.cash += credit;
            if !commit_change(world, role, before) {
                return SAVE_FAILED.into();
            }
            role.stat_dirty = false;
            format!(
                "msg Đã bán [{iname}] được {credit} lượng!\n{}{}ok sell {uid}\n",
                role.stats.stat_line(&world.player_tables),
                role.stats.inv_lines(&world.player_tables.item_names)
            )
        }
        "openshop" => {
            if !dev {
                return "fail dev_disabled\n".to_string();
            }
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let sale_id = parts.next().and_then(|v| v.parse::<i32>().ok()).unwrap_or(10);
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            role.close_box();
            role.active_sale = Some(sale_id);
            format!("{}ok openshop {sale_id}\n", world.item_catalog.shop_lines(sale_id, &world.player_tables.item_names))
        }
        "getnotes" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let cid = {
                let accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                    return "fail enter first\n".to_string();
                };
                role.character_id
            };
            match world.store.get_personal_notes(cid) {
                Ok(text) => format!(
                    "notes {}\nok getnotes\n",
                    text.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "")
                ),
                Err(e) => format!("fail {e}\n"),
            }
        }
        "setnotes" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let raw = line.splitn(2, ' ').nth(1).unwrap_or("");
            let text: String = unescape_notes_text(raw)
                .replace('\r', "")
                .chars()
                .take(2000)
                .collect();
            let cid = {
                let accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                    return "fail enter first\n".to_string();
                };
                role.character_id
            };
            match world.store.set_personal_notes(cid, &text) {
                Ok(()) => "ok setnotes\n".to_string(),
                Err(e) => format!("fail {e}\n"),
            }
        }
        "chat" => {
            let Some(name) = session.account.clone() else {
                return "fail login first\n".to_string();
            };
            let raw = line.splitn(2, ' ').nth(1).unwrap_or("");
            let text: String = raw
                .replace('\r', "")
                .replace('\n', " ")
                .trim()
                .chars()
                .take(200)
                .collect();
            if text.is_empty() {
                return "fail empty_chat\n".to_string();
            }
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(sender) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                return "fail enter first\n".to_string();
            };
            let sender_world = sender.world;
            let sender_name = sender.name.clone();
            for (acct, acc) in accounts.iter_mut() {
                if acct == &name {
                    continue;
                }
                if let Some(role) = acc.role.as_mut() {
                    if role.world == sender_world {
                        role.pending_events.push(format!("chat {sender_name} {text}"));
                        let excess = role.pending_events.len().saturating_sub(120);
                        if excess > 0 {
                            role.pending_events.drain(0..excess);
                        }
                    }
                }
            }
            let mut out = String::new();
            if let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) {
                flush_pending(role, &world.player_tables, &mut out);
            }
            out.push_str("ok chat\n");
            out
        }
        "quit" => {
            if !close_session(world, session, false) {
                return SAVE_FAILED.into();
            }
            "bye\n".to_string()
        }
        _ => "fail unknown\n".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn command(line: &str, session: &mut Session, world: &World) -> String {
        command_with_dev(line, session, world, true)
    }

    #[test]
    fn baling_safe_zone_is_watertight_at_all_gates() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else {
            return;
        };
        let slots = crate::world::load_worlds(&root);
        let Some(slot) = slots.iter().find(|s| s.id == 53) else {
            return;
        };
        let Some(map) = crate::region::load_map(&root, slot) else {
            return;
        };
        let (reg, cell) = jx_data::locate(52100, 97700);
        assert_eq!(reg, (101, 95));
        let g = map.obstacles.get(&reg).expect("region (101, 95) obstacles");
        assert!(
            !jx_data::is_blocked(g, cell),
            "(52100, 97700) must be walkable"
        );

        let scripts = index_trap_scripts(&root);
        let (safe_zones, _) = build_safe_zones(&root, &[map], &scripts);
        let safe = safe_zones.get(&53).expect("world 53 safe zone");

        // Spawn + Tangmen guard + all 4 gate IN points are inside safe zone
        assert!(safe.contains(&(50432 / 32, 100864 / 32)));
        assert!(safe.contains(&(51623 / 32, 101582 / 32)));
        for pt in [(1652, 3237), (1542, 3116), (1564, 3251), (1628, 3100)] {
            assert!(safe.contains(&pt), "missing gate IN {pt:?}");
        }

        // Gate OUT points + East Gate edge gap + wild deer + north wilds (521, 977) are outside safe zone
        for pt in [
            (1654, 3242),
            (1539, 3112),
            (1562, 3256),
            (1631, 3096),
            (1657, 3236),
            (54000 / 32, 100651 / 32),
            (48414 / 32, 99947 / 32),
            (52100 / 32, 97700 / 32),
        ] {
            assert!(!safe.contains(&pt), "leak at {pt:?}");
        }
    }

    #[test]
    fn server_jump_raycast_leaps_jumpfly_and_stops_at_normal_wall() {
        let mut obs = HashMap::new();
        let mut g = Box::new([0u8; 16 * 32]);
        // Place low fence (OBSTACLE_JUMP_FLY) at gx=5, and solid wall (OBSTACLE_NORMAL) at gx=9 along gy=5
        g[5 * 32 + 5] = jx_data::OBSTACLE_JUMP_FLY;
        g[9 * 32 + 5] = jx_data::OBSTACLE_NORMAL;
        obs.insert((53, 0, 0), g);
        let traps = HashMap::new();
        let toggle = HashSet::new();

        // Jump east across gx=5 from gx=3 -> lands past gx=5 at gx=7..8, stopped before wall gx=9
        let land = compute_jump_pos(
            &obs,
            &traps,
            &toggle,
            53,
            3 * 32 + 16,
            5 * 32 + 16,
            12 * 32,
            5 * 32 + 16,
        )
        .expect("should jump across OBSTACLE_JUMP_FLY fence");
        let lx_cell = land.0.div_euclid(32);
        assert!(
            lx_cell > 5 && lx_cell < 9,
            "landed at cell {lx_cell}, pos {land:?}"
        );

        // Right next to solid wall at gx=8 aiming into gx=9 -> rejected
        let blocked = compute_jump_pos(
            &obs,
            &traps,
            &toggle,
            53,
            8 * 32 + 24,
            5 * 32 + 16,
            10 * 32,
            5 * 32 + 16,
        );
        assert!(
            blocked.is_none(),
            "expected blocked against normal wall, got {blocked:?}"
        );
    }

    fn test_world() -> Option<World> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let root = DataRoot::open(path).ok()?;
        let player_tables = PlayerTables::load(&root);
        let item_catalog = ItemCatalog::load(&root);
        let npc_templates = NpcTemplateTable::load(&root);
        let mut obstacles = HashMap::new();
        for &(x, y) in &[(50432, 100864), (50464, 100864)] {
            let ((rx, ry), _) = jx_data::locate(x, y);
            obstacles
                .entry((53, rx, ry))
                .or_insert_with(|| Box::new([0u8; 16 * 32]));
        }
        Some(World {
            accounts: Mutex::new(HashMap::new()),
            store: Arc::new(crate::store::InMemoryStore::new()),
            spawn_world: 53,
            spawn_x: 50432,
            spawn_y: 100864,
            frames: AtomicU64::new(0),
            sim_minute: AtomicI32::new(-1),
            sim_day: AtomicI64::new(0),
            time_tasks: Mutex::new(SystemTimeSchedule::load(&root)),
            root: Mutex::new(root),
            player_tables,
            loaded_worlds: HashMap::from([(53, (50432, 100864))]),
            obstacles,
            traps: HashMap::new(),
            trap_scripts: HashMap::new(),
            safe_zones: HashMap::new(),
            toggle_gate_tids: HashSet::new(),
            npcs: Mutex::new(Vec::new()),
            npc_templates,
            objs: Vec::new(),
            obj_lock: Mutex::new(()),
            item_catalog,
            ground_items: Mutex::new(Vec::new()),
            next_uid: AtomicU32::new(1),
            next_npc_id: AtomicU32::new(1),
            missions: Mutex::new(MissionState::default()),
        })
    }

    #[test]
    fn register_login_createchar_selectchar_persists_exp_cash_and_position() {
        let Some(world) = test_world() else { return };
        let mut session = Session::default();
        assert_eq!(
            command("register a p", &mut session, &world),
            "ok register\n"
        );
        assert_eq!(
            command("login a wrong", &mut session, &world),
            "fail password\n"
        );
        assert_eq!(command("login a p", &mut session, &world), "ok\n");
        assert_eq!(
            command("createchar A", &mut session, &world),
            "char 1 A 1 53 50432 100864 1 0\nok createchar 1\n"
        );
        assert_eq!(
            command("createchar B", &mut session, &world),
            "char 2 B 1 53 50432 100864 1 0\nok createchar 2\n"
        );
        assert_eq!(
            command("listchars", &mut session, &world),
            "char 1 A 1 53 50432 100864 1 0\nchar 2 B 1 53 50432 100864 1 0\nok listchars 2\n"
        );
        assert_eq!(
            command("selectchar A", &mut session, &world),
            "ok A 53 50432 100864\n"
        );
        let addexp_out = command("addexp", &mut session, &world);
        assert!(addexp_out.ends_with("ok addexp 1\n"), "{addexp_out}");
        let move_out = command("move 50464 100864", &mut session, &world);
        assert!(move_out.ends_with("ok move 50464 100864\n"), "{move_out}");
        let (cash, level, exp) = {
            let accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get("a")
                .and_then(|a| a.role.as_ref())
                .expect("online role");
            (role.stats.cash, role.stats.level, role.stats.exp)
        };
        assert_eq!(cash, 50);
        assert_eq!(command("quit", &mut session, &world), "bye\n");
        assert!(session.account.is_none());

        let mut session2 = Session::default();
        assert_eq!(command("login a p", &mut session2, &world), "ok\n");
        assert_eq!(
            command("listchars", &mut session2, &world),
            "char 1 A 2 53 50464 100864 1 0\nchar 2 B 1 53 50432 100864 1 0\nok listchars 2\n"
        );
        assert_eq!(
            command("selectchar A", &mut session2, &world),
            "ok A 53 50464 100864\n"
        );
        let accounts = world.accounts.lock().expect("accounts");
        let role = accounts
            .get("a")
            .and_then(|a| a.role.as_ref())
            .expect("online role");
        assert_eq!(
            (role.stats.cash, role.stats.level, role.stats.exp),
            (cash, level, exp)
        );
        assert_eq!((role.world, role.x, role.y), (53, 50464, 100864));
    }

    #[test]
    fn createchar_series_and_sex_persist_and_validate() {
        let Some(world) = test_world() else { return };
        let mut session = Session::default();
        assert_eq!(
            command("register s p", &mut session, &world),
            "ok register\n"
        );
        assert_eq!(command("login s p", &mut session, &world), "ok\n");
        assert_eq!(
            command("createchar W 5", &mut session, &world),
            "fail bad_series\n"
        );
        assert_eq!(
            command("createchar W 2 2", &mut session, &world),
            "fail bad_sex\n"
        );
        assert_eq!(
            command("createchar W abc", &mut session, &world),
            "fail bad_series\n"
        );
        assert_eq!(
            command("createchar W 2 1", &mut session, &world),
            "char 1 W 1 53 50432 100864 2 1\nok createchar 1\n"
        );
        assert_eq!(
            command("selectchar W", &mut session, &world),
            "ok W 53 50432 100864\n"
        );
        let stats = command("stats", &mut session, &world);
        assert!(stats.contains("series=2"), "{stats}");
        assert!(stats.contains("sex=1"), "{stats}");
        assert_eq!(command("quit", &mut session, &world), "bye\n");

        let mut session2 = Session::default();
        assert_eq!(command("login s p", &mut session2, &world), "ok\n");
        assert_eq!(
            command("listchars", &mut session2, &world),
            "char 1 W 1 53 50432 100864 2 1\nok listchars 1\n"
        );
    }

    #[test]
    fn legacy_enter_single_character_and_selectchar_first() {
        let Some(world) = test_world() else { return };
        let mut session = Session::default();
        assert_eq!(
            command("register solo pw", &mut session, &world),
            "ok register\n"
        );
        assert_eq!(command("login solo pw", &mut session, &world), "ok\n");
        assert!(command("createchar Solo", &mut session, &world).ends_with("ok createchar 1\n"));

        let mut fresh = Session::default();
        assert_eq!(command("login solo pw", &mut fresh, &world), "ok\n");
        assert_eq!(
            command("enter Solo", &mut fresh, &world),
            "ok Solo 53 50432 100864\n"
        );

        let mut duo = Session::default();
        assert_eq!(
            command("register duo pw", &mut duo, &world),
            "ok register\n"
        );
        assert_eq!(command("login duo pw", &mut duo, &world), "ok\n");
        assert!(command("createchar One", &mut duo, &world).ends_with("ok createchar 2\n"));
        assert!(command("createchar Two", &mut duo, &world).ends_with("ok createchar 3\n"));

        let mut fresh_duo = Session::default();
        assert_eq!(command("login duo pw", &mut fresh_duo, &world), "ok\n");
        assert_eq!(
            command("enter Nope", &mut fresh_duo, &world),
            "fail selectchar_first\n"
        );
    }

    #[test]
    fn other_account_character_is_not_selectable_and_names_are_global() {
        let Some(world) = test_world() else { return };
        let mut first = Session::default();
        assert_eq!(
            command("register a1 pw", &mut first, &world),
            "ok register\n"
        );
        assert_eq!(command("login a1 pw", &mut first, &world), "ok\n");
        assert!(command("createchar Shared", &mut first, &world).ends_with("ok createchar 1\n"));

        let mut second = Session::default();
        assert_eq!(
            command("register a2 pw", &mut second, &world),
            "ok register\n"
        );
        assert_eq!(command("login a2 pw", &mut second, &world), "ok\n");
        assert_eq!(
            command("selectchar 1", &mut second, &world),
            "fail no_character\n"
        );
        assert_eq!(
            command("createchar Shared", &mut second, &world),
            "fail name_taken\n"
        );
        assert_eq!(
            command("register a1 pw", &mut second, &world),
            "fail exists\n"
        );
    }

    #[test]
    fn addstat_persists_immediately_without_quit() {
        let Some(world) = test_world() else { return };
        let mut session = Session::default();
        assert_eq!(
            command("register sta pw", &mut session, &world),
            "ok register\n"
        );
        assert_eq!(command("login sta pw", &mut session, &world), "ok\n");
        assert!(command("createchar StatChar", &mut session, &world).ends_with("ok createchar 1\n"));
        assert_eq!(
            command("selectchar StatChar", &mut session, &world),
            "ok StatChar 53 50432 100864\n"
        );
        // Level up first so attr_points are available (new_wood starts with 0).
        let addexp_out = command("addexp", &mut session, &world);
        assert!(addexp_out.ends_with("ok addexp 1\n"), "{addexp_out}");
        let out = command("addstat str 2", &mut session, &world);
        assert!(out.ends_with("ok addstat\n"), "{out}");
        let row = world
            .store
            .load_character(1)
            .expect("load")
            .expect("load exists");
        assert_eq!(row.strength, 22);
        assert_eq!(row.attr_points, 3);
    }

    #[test]
    fn jump_persists_mana_and_position_immediately() {
        let Some(world) = test_world() else { return };
        let mut session = Session::default();
        assert_eq!(
            command("register jmp pw", &mut session, &world),
            "ok register\n"
        );
        assert_eq!(command("login jmp pw", &mut session, &world), "ok\n");
        assert!(command("createchar JumpChar", &mut session, &world).ends_with("ok createchar 1\n"));
        assert_eq!(
            command("selectchar JumpChar", &mut session, &world),
            "ok JumpChar 53 50432 100864\n"
        );
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get_mut("jmp")
                .and_then(|a| a.role.as_mut())
                .expect("online role");
            role.stats
                .skills
                .push(crate::player::PlayerSkill { id: 210, level: 1 });
        }
        let out = command("jump 50632 100864", &mut session, &world);
        let last = out.rsplit('\n').nth(1).expect("last line");
        let mut parts = last.split_whitespace();
        assert_eq!(parts.next(), Some("ok"));
        assert_eq!(parts.next(), Some("jump"));
        let lx: i32 = parts.next().expect("lx").parse().expect("lx parse");
        let ly: i32 = parts.next().expect("ly").parse().expect("ly parse");
        let row = world
            .store
            .load_character(1)
            .expect("load")
            .expect("load exists");
        assert_eq!((row.x, row.y), (lx, ly));
        assert_eq!(row.mana, 37);
    }

    #[test]
    fn persists_skills_bag_equipped_across_relog_without_bonus_stacking() {
        fn hpmax_from_stats(reply: &str) -> i32 {
            reply
                .split_whitespace()
                .find_map(|tok| tok.strip_prefix("hpmax="))
                .expect("hpmax token")
                .parse()
                .expect("hpmax parse")
        }

        let Some(world) = test_world() else { return };
        let mut session = Session::default();
        assert_eq!(
            command("register eqacct eqpw", &mut session, &world),
            "ok register\n"
        );
        assert_eq!(command("login eqacct eqpw", &mut session, &world), "ok\n");
        assert!(
            command("createchar EqChar", &mut session, &world).ends_with("ok createchar 1\n")
        );
        assert_eq!(
            command("selectchar EqChar", &mut session, &world),
            "ok EqChar 53 50432 100864\n"
        );
        let base_hpmax = {
            let accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get("eqacct")
                .and_then(|a| a.role.as_ref())
                .expect("online role");
            role.stats.life_max
        };
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get_mut("eqacct")
                .and_then(|a| a.role.as_mut())
                .expect("online role");
            role.stats
                .skills
                .push(crate::player::PlayerSkill { id: 210, level: 1 });
            role.stats.bag.push(crate::item::ItemInstance {
                uid: 777,
                name: "铁匕首".into(),
                detail: 0,
                particular: 0,
                series: 3,
                level: 1,
                req_level: 1,
                req_sex: None,
                quality: 1,
                price: 100,
                icon: "\\spr\\item\\equip\\closeweapon\\obj-sword01.spr".into(),
                obj_idx: 9,
                min_dmg: 4,
                max_dmg: 7,
                defense: 0,
                magic: vec![crate::item::MagicLine {
                    attr_id: 85,
                    val: 15,
                }],
            });
        }
        let out = command("equip 777", &mut session, &world);
        assert!(out.ends_with("ok equip 777\n"), "{out}");
        let row = world
            .store
            .load_character(1)
            .expect("load")
            .expect("load exists");
        assert!(row
            .equipped
            .get(2)
            .and_then(|item| item.as_ref())
            .is_some_and(|item| item.uid == 777));
        assert!(row.skills.iter().any(|s| s.id == 210 && s.level == 1));
        assert_eq!(command("quit", &mut session, &world), "bye\n");

        let mut session2 = Session::default();
        assert_eq!(command("login eqacct eqpw", &mut session2, &world), "ok\n");
        assert_eq!(
            command("selectchar EqChar", &mut session2, &world),
            "ok EqChar 53 50432 100864\n"
        );
        let skills_out = command("skills", &mut session2, &world);
        assert!(skills_out.contains("skill 210 1 "), "{skills_out}");
        let inv_out = command("inv", &mut session2, &world);
        assert!(
            inv_out
                .lines()
                .any(|l| l.starts_with("eq 2 ") && l.split_whitespace().any(|t| t == "777")),
            "{inv_out}"
        );
        let hpmax1 = hpmax_from_stats(&command("stats", &mut session2, &world));
        assert_eq!(hpmax1, base_hpmax + 15);
        assert_eq!(command("quit", &mut session2, &world), "bye\n");

        let mut session3 = Session::default();
        assert_eq!(command("login eqacct eqpw", &mut session3, &world), "ok\n");
        assert_eq!(
            command("selectchar EqChar", &mut session3, &world),
            "ok EqChar 53 50432 100864\n"
        );
        let hpmax2 = hpmax_from_stats(&command("stats", &mut session3, &world));
        assert_eq!(hpmax2, hpmax1);
        let out = command("unequip 2", &mut session3, &world);
        assert!(out.ends_with("ok unequip 2\n"), "{out}");
        let hpmax3 = hpmax_from_stats(&command("stats", &mut session3, &world));
        assert_eq!(hpmax3, base_hpmax);
        let persisted = world
            .store
            .load_character(1)
            .unwrap()
            .expect("character persisted");
        assert!(persisted.equipped[2].is_none());
    }

    #[test]
    fn shop_openshop_buy_sell_persists_cash_and_bag() {
        let Some(world) = test_world() else { return };
        let mut session = Session::default();
        assert_eq!(
            command("register shopacct shoppw", &mut session, &world),
            "ok register\n"
        );
        assert_eq!(command("login shopacct shoppw", &mut session, &world), "ok\n");
        assert!(
            command("createchar ShopChar", &mut session, &world).ends_with("ok createchar 1\n")
        );
        assert_eq!(
            command("selectchar ShopChar", &mut session, &world),
            "ok ShopChar 53 50432 100864\n"
        );

        assert_eq!(command("buy 10 0", &mut session, &world), "fail no_shop\n");
        assert_eq!(command("sell 1", &mut session, &world), "fail no_shop\n");

        let out = command("openshop 10", &mut session, &world);
        assert!(out.contains("shop 10 "), "{out}");
        assert!(out.contains("\ngoods "), "{out}");
        assert!(out.ends_with("ok openshop 10\n"), "{out}");

        let tpl_idx = out
            .lines()
            .find_map(|l| {
                let mut p = l.split_whitespace();
                (p.next() == Some("goods")).then(|| p.next()?.parse::<usize>().ok())?
            })
            .expect("a goods line");

        {
            let mut accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get_mut("shopacct")
                .and_then(|a| a.role.as_mut())
                .expect("online role");
            role.stats.cash = 100_000;
        }
        let cash_before = {
            let accounts = world.accounts.lock().expect("accounts");
            accounts
                .get("shopacct")
                .and_then(|a| a.role.as_ref())
                .expect("online role")
                .stats
                .cash
        };
        let goods10 = world.item_catalog.shop_goods(10);
        let foreign_idx = (0..world.item_catalog.templates.len())
            .find(|i| !goods10.contains(i))
            .expect("a template not sold by shop 10");
        assert_eq!(
            command(&format!("buy 10 {foreign_idx}"), &mut session, &world),
            "fail no_goods\n"
        );
        assert_eq!(
            command(&format!("buy 11 {tpl_idx}"), &mut session, &world),
            "fail no_shop\n"
        );

        let price = world.item_catalog.templates[tpl_idx].price;
        let out = command(&format!("buy 10 {tpl_idx}"), &mut session, &world);
        assert!(out.ends_with(&format!("ok buy {tpl_idx}\n")), "{out}");
        let (cash_after, bag_uid) = {
            let accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get("shopacct")
                .and_then(|a| a.role.as_ref())
                .expect("online role");
            (role.stats.cash, role.stats.bag.last().map(|i| i.uid).expect("bag item"))
        };
        assert_eq!(cash_after, cash_before - price);

        let out = command(&format!("sell {bag_uid}"), &mut session, &world);
        assert!(out.ends_with(&format!("ok sell {bag_uid}\n")), "{out}");
        assert_eq!(
            command(&format!("sell {bag_uid}"), &mut session, &world),
            "fail no_item\n"
        );
        let persisted = world
            .store
            .load_character(1)
            .unwrap()
            .expect("character persisted");
        assert!(persisted.bag.iter().all(|i| i.uid != bag_uid));
        assert_eq!(persisted.cash, cash_after + (price / 2).max(1));
    }

    #[test]
    fn buy_sell_not_gated_by_jx_dev_flag() {
        let Some(world) = test_world() else { return };
        let off = |line: &str, session: &mut Session| command_with_dev(line, session, &world, false);
        let mut session = Session::default();
        assert_eq!(off("register devacct devpw", &mut session), "ok register\n");
        assert_eq!(off("login devacct devpw", &mut session), "ok\n");
        assert!(off("createchar DevChar", &mut session).ends_with("ok createchar 1\n"));
        assert_eq!(
            off("selectchar DevChar", &mut session),
            "ok DevChar 53 50432 100864\n"
        );

        assert_eq!(off("addexp 500", &mut session), "fail dev_disabled\n");
        assert_eq!(off("openshop 10", &mut session), "fail dev_disabled\n");
        {
            let accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get("devacct")
                .and_then(|a| a.role.as_ref())
                .expect("online role");
            assert_eq!(role.stats.cash, 0);
            assert_eq!(role.stats.level, 1);
            assert!(role.active_sale.is_none());
        }
        assert_eq!(off("buy 10 0", &mut session), "fail no_shop\n");

        {
            let mut accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get_mut("devacct")
                .and_then(|a| a.role.as_mut())
                .expect("online role");
            role.active_sale = Some(10);
            role.stats.cash = 100_000;
        }
        let tpl_idx = *world
            .item_catalog
            .shop_goods(10)
            .first()
            .expect("a goods template");
        let out = off(&format!("buy 10 {tpl_idx}"), &mut session);
        assert!(out.ends_with(&format!("ok buy {tpl_idx}\n")), "{out}");
        let uid = {
            let accounts = world.accounts.lock().expect("accounts");
            accounts
                .get("devacct")
                .and_then(|a| a.role.as_ref())
                .and_then(|r| r.stats.bag.last().map(|i| i.uid))
                .expect("bag item")
        };
        let out = off(&format!("sell {uid}"), &mut session);
        assert!(out.ends_with(&format!("ok sell {uid}\n")), "{out}");

        let on = command_with_dev("addexp 500", &mut session, &world, true);
        assert!(on.ends_with("ok addexp 1\n"), "{on}");
        let on = command_with_dev("openshop 10", &mut session, &world, true);
        assert!(on.ends_with("ok openshop 10\n"), "{on}");
    }

    #[test]
    fn warp_clears_active_sale() {
        let Some(mut world) = test_world() else { return };
        let gate = index_trap_scripts(&world.root.lock().expect("root"))
            .into_values()
            .find(|v| v.ends_with("巴陵县东门.lua"))
            .expect("Baling east gate trap script");
        let tid = 7_000_001u32;
        world.trap_scripts.insert(tid, gate);
        world
            .traps
            .insert((53, 50464i32.div_euclid(32), 100864i32.div_euclid(32)), tid);
        let mut session = Session::default();
        assert_eq!(command("register warper pw", &mut session, &world), "ok register\n");
        assert_eq!(command("login warper pw", &mut session, &world), "ok\n");
        assert!(command("createchar Warp", &mut session, &world).ends_with("ok createchar 1\n"));
        assert!(command("selectchar Warp", &mut session, &world).starts_with("ok Warp 53 "));
        let set_sale = |sale: Option<i32>| {
            let mut accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get_mut("warper")
                .and_then(|a| a.role.as_mut())
                .expect("online role");
            role.active_sale = sale;
            role.stats.cash = 100_000;
        };
        let sale = |world: &World| {
            world
                .accounts
                .lock()
                .expect("accounts")
                .get("warper")
                .and_then(|a| a.role.as_ref())
                .and_then(|r| r.active_sale)
        };

        set_sale(Some(10));
        let tpl_idx = *world.item_catalog.shop_goods(10).first().expect("goods");
        let out = command("move 50464 100864", &mut session, &world);
        assert!(out.contains("warp 53 "), "{out}");
        assert_eq!(sale(&world), None);
        assert_eq!(
            command(&format!("buy 10 {tpl_idx}"), &mut session, &world),
            "fail no_shop\n"
        );

        set_sale(Some(10));
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get_mut("warper")
                .and_then(|a| a.role.as_mut())
                .expect("online role");
            role.pending_warp = Some((53, 50432, 100864));
            let mut out = String::new();
            flush_pending(role, &world.player_tables, &mut out);
            assert!(out.contains("warp 53 50432 100864"), "{out}");
            assert!(role.active_sale.is_none());
        }
    }

    #[test]
    fn trap_script_bag_grant_resends_bag_to_client() {
        let Some(mut world) = test_world() else { return };
        let dir = std::env::temp_dir().join(format!("jx_trap_bag_{}", std::process::id()));
        let script_dir = dir.join("script");
        std::fs::create_dir_all(&script_dir).expect("script dir");
        std::fs::write(
            script_dir.join("bag_trap.lua"),
            "function main()\nAddItem(0,5,0,1,0,0)\nend\n",
        )
        .expect("trap script");
        world.root = Mutex::new(DataRoot::open(&dir).expect("temp root"));
        let tid = 7_000_002u32;
        world
            .trap_scripts
            .insert(tid, r"\script\bag_trap.lua".to_string());
        world
            .traps
            .insert((53, 50464i32.div_euclid(32), 100864i32.div_euclid(32)), tid);
        let mut session = Session::default();
        assert_eq!(command("register bagger pw", &mut session, &world), "ok register\n");
        assert_eq!(command("login bagger pw", &mut session, &world), "ok\n");
        assert!(command("createchar Bag", &mut session, &world).ends_with("ok createchar 1\n"));
        assert!(command("selectchar Bag", &mut session, &world).starts_with("ok Bag 53 "));
        let out = command("move 50464 100864", &mut session, &world);
        let bag_at = out.find("bag 0 ").expect(&out);
        let end_at = out.find("inv_end\n").expect(&out);
        assert!(bag_at < end_at, "{out}");
        assert!(out.ends_with("ok move 50464 100864\n"), "{out}");
        let again = command("move 50464 100864", &mut session, &world);
        assert!(!again.contains("inv_end"), "{again}");
        let accounts = world.accounts.lock().expect("accounts");
        let role = accounts
            .get("bagger")
            .and_then(|a| a.role.as_ref())
            .expect("online role");
        assert_eq!(role.stats.bag.len(), 1);
    }

    #[test]
    fn tangmen_to_chengdu_trap_warps_into_loaded_world_11_over_protocol() {
        let Some(mut world) = test_world() else { return };
        let (slot25, slot11) = {
            let root = world.root.lock().expect("root");
            let report = crate::boot::boot(&root);
            let find = |id: i32| report.worlds.iter().find(|s| s.id == id).cloned();
            (find(25).expect("world 25 slot"), find(11).expect("world 11 slot"))
        };
        let (map25, map11) = {
            let root = world.root.lock().expect("root");
            (
                crate::region::load_map(&root, &slot25).expect("world 25 map"),
                crate::region::load_map(&root, &slot11).expect("world 11 map"),
            )
        };
        assert_eq!(map11.cells, 827);
        for map in [&map25, &map11] {
            world.loaded_worlds.insert(map.id, (map.spawn_x, map.spawn_y));
            for (k, g) in &map.obstacles {
                world.obstacles.insert((map.id, k.0, k.1), g.clone());
            }
        }
        let scripts = index_trap_scripts(&world.root.lock().expect("root"));
        let (tid, vpath) = scripts
            .iter()
            .find(|(_, v)| v.ends_with("唐门to成都.lua"))
            .map(|(t, v)| (*t, v.clone()))
            .expect("real 唐门to成都 trap script");
        let mut trap_cells: Vec<(i32, i32)> = map25
            .traps
            .iter()
            .filter(|(_, t)| **t == tid)
            .map(|(&cell, _)| cell)
            .collect();
        trap_cells.sort_unstable();
        let (gx, gy) = trap_cells
            .into_iter()
            .find(|&(gx, gy)| {
                let ((rx, ry), cell) = jx_data::locate(gx * 32 + 16, gy * 32 + 16);
                world
                    .obstacles
                    .get(&(25, rx, ry))
                    .is_some_and(|g| !jx_data::is_blocked(g, cell))
            })
            .expect("walkable real trap cell in world 25");
        world.trap_scripts.insert(tid, vpath);
        for (&(cx, cy), &t) in &map25.traps {
            world.traps.insert((25, cx, cy), t);
        }

        let dest = (3224 * 32, 5433 * 32);
        let ((rx, ry), cell) = jx_data::locate(dest.0, dest.1);
        let grid = world.obstacles.get(&(11, rx, ry)).expect("destination region_s");
        assert!(!jx_data::is_blocked(grid, cell), "destination cell must be walkable");

        let mut session = Session::default();
        assert_eq!(command("register chengdu pw", &mut session, &world), "ok register\n");
        assert_eq!(command("login chengdu pw", &mut session, &world), "ok\n");
        assert!(command("createchar Chengdu", &mut session, &world).ends_with("ok createchar 1\n"));
        assert!(command("selectchar Chengdu", &mut session, &world).starts_with("ok Chengdu 53 "));
        let (tx, ty) = (gx * 32 + 16, gy * 32 + 16);
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get_mut("chengdu")
                .and_then(|a| a.role.as_mut())
                .expect("online role");
            role.world = 25;
            role.x = tx - 32;
            role.y = ty;
            role.last_trap_id = 0;
        }
        let out = command(&format!("move {tx} {ty}"), &mut session, &world);
        assert!(
            out.contains(&format!("warp 11 {} {}\n", dest.0, dest.1)),
            "{out}"
        );
        let accounts = world.accounts.lock().expect("accounts");
        let role = accounts
            .get("chengdu")
            .and_then(|a| a.role.as_ref())
            .expect("online role");
        assert_eq!((role.world, role.x, role.y), (11, dest.0, dest.1));
    }

    fn script_npc(id: u32, script: &str) -> NpcInstance {
        NpcInstance {
            id,
            world: 53,
            template: 0,
            name: format!("npc{id}"),
            script: script.to_string(),
            kind: 3,
            level: 1,
            cur_frame: 0,
            spawn_x: 50432,
            spawn_y: 100864,
            x: 50432,
            y: 100864,
            hp: 1,
            hp_max: 1,
            exp: 0,
            ar: 0,
            def: 0,
            min_dmg: 0,
            max_dmg: 0,
            walk_speed: 0,
            revive_ticks: 0,
            has_drops: false,
            state: NpcState::Stand,
            aggro: None,
            next_attack_tick: 0,
            patrol_target: None,
            next_patrol_tick: 0,
            resist: Default::default(),
            poison: None,
            cast_ai: None,
        }
    }

    #[test]
    fn newbie_task_46_reward_over_protocol_resends_bag_to_client() {
        let Some(world) = test_world() else { return };
        {
            let mut npcs = world.npcs.lock().expect("npcs");
            npcs.push(script_npc(9001, r"\script\两湖区\巴陵县\npc\巴陵县_路人4小渔对话.lua"));
            npcs.push(script_npc(9002, r"\script\两湖区\巴陵县\npc\巴陵县_天王帮众对话.lua"));
        }
        for (acct, sex, particular, name) in [("boota", 0, 0u8, "草鞋"), ("bootb", 1, 2u8, "绣鞋")] {
            let mut session = Session::default();
            assert_eq!(command(&format!("register {acct} pw"), &mut session, &world), "ok register\n");
            assert_eq!(command(&format!("login {acct} pw"), &mut session, &world), "ok\n");
            let created = command(&format!("createchar Boot{acct} 1 {sex}"), &mut session, &world);
            assert!(created.contains("ok createchar"), "{created}");
            let sel = command(&format!("selectchar Boot{acct}"), &mut session, &world);
            assert!(sel.starts_with("ok "), "{sel}");

            let out = command("talk 9001", &mut session, &world);
            assert!(out.ends_with("ok talk\n"), "{out}");
            let out = command("choose 0", &mut session, &world);
            assert!(out.ends_with("ok choose\n"), "{out}");
            let out = command("talk 9002", &mut session, &world);
            assert!(out.ends_with("ok talk\n"), "{out}");
            {
                let accounts = world.accounts.lock().expect("accounts");
                let role = accounts.get(acct).and_then(|a| a.role.as_ref()).expect("role");
                assert_eq!(role.stats.tasks.get(&46), Some(&2), "{out}");
                assert!(role.stats.bag.is_empty());
            }

            let out = command("talk 9001", &mut session, &world);
            assert!(out.ends_with("ok talk\n"), "{out}");
            let (bag_len, uid, detail, part, level) = {
                let accounts = world.accounts.lock().expect("accounts");
                let role = accounts.get(acct).and_then(|a| a.role.as_ref()).expect("role");
                assert_eq!(role.stats.tasks.get(&46), Some(&3), "{out}");
                let it = &role.stats.bag[0];
                assert_eq!(it.name, name);
                (role.stats.bag.len(), it.uid, it.detail, it.particular, it.level)
            };
            assert_eq!((bag_len, detail, part, level), (1, 5, particular, 1));
            assert!(out.contains("Bạn nhận được"), "{out}");
            let bag_line = format!("bag 0 {uid} {detail} {part} ");
            assert!(out.contains(&bag_line), "{out}");
            assert!(out.contains("inv_end\n"), "{out}");
            assert!(out.find(&bag_line).unwrap() < out.find("inv_end\n").unwrap(), "{out}");

            let again = command("talk 9001", &mut session, &world);
            assert!(!again.contains("inv_end"), "{again}");
        }
    }

    #[test]
    fn tangmen_disciple_learns_all_skills_over_protocol_and_can_attack_with_them() {
        let Some(world) = test_world() else { return };
        {
            let mut npcs = world.npcs.lock().expect("npcs");
            npcs.push(script_npc(9100, r"\script\两湖区\巴陵县\npc\巴陵县_唐门弟子对话.lua"));
            let mut dummy = script_npc(9101, "");
            dummy.kind = 0;
            dummy.hp = 1_000_000;
            dummy.hp_max = 1_000_000;
            npcs.push(dummy);
        }
        let mut session = Session::default();
        assert_eq!(command("register tm pw", &mut session, &world), "ok register\n");
        assert_eq!(command("login tm pw", &mut session, &world), "ok\n");
        let created = command("createchar Tm 1 0", &mut session, &world);
        assert!(created.contains("ok createchar"), "{created}");
        let sel = command("selectchar Tm", &mut session, &world);
        assert!(sel.starts_with("ok "), "{sel}");

        let skills = |world: &World| -> Vec<(u16, i32)> {
            let accounts = world.accounts.lock().expect("accounts");
            let role = accounts.get("tm").and_then(|a| a.role.as_ref()).expect("role");
            let mut v: Vec<(u16, i32)> = role.stats.skills.iter().map(|s| (s.id, s.level)).collect();
            v.sort();
            v
        };
        let set_state = |world: &World, level: i32, points: i32| {
            let mut accounts = world.accounts.lock().expect("accounts");
            let role = accounts.get_mut("tm").and_then(|a| a.role.as_mut()).expect("role");
            role.stats.level = level;
            role.stats.skill_points = points;
            role.stats.fight_state = 1;
            role.stats.mana = 100;
            role.stats.mana_max = 100;
        };
        let has = |v: &[(u16, i32)], id: u16| v.iter().any(|s| s.0 == id);

        set_state(&world, 10, 0);
        assert_eq!(command("attack 9101 47", &mut session, &world), "fail skill_not_learned\n");
        for i in 0..5 {
            let out = command(if i == 0 { "talk 9100" } else { "choose 0" }, &mut session, &world);
            assert!(out.contains("ok talk") || out.contains("ok choose"), "{out}");
        }
        let at10 = skills(&world);
        for id in [43u16, 44, 45, 46] {
            assert!(has(&at10, id), "lv10 missing {id}: {at10:?}");
        }
        for id in [47u16, 48, 49] {
            assert!(!has(&at10, id), "lv10 must not have {id}: {at10:?}");
        }
        {
            let accounts = world.accounts.lock().expect("accounts");
            let role = accounts.get("tm").and_then(|a| a.role.as_ref()).expect("role");
            assert_eq!(role.stats.faction, "唐门");
        }

        let out = command("talk 9100", &mut session, &world);
        assert!(out.ends_with("ok talk\n"), "{out}");
        assert_eq!(skills(&world), at10, "repeat talk at lv10 must change nothing");

        set_state(&world, 19, 0);
        command("talk 9100", &mut session, &world);
        assert!(!has(&skills(&world), 47), "lv19 must not learn 47");
        assert!(!has(&skills(&world), 49), "lv19 must not learn 49");

        set_state(&world, 20, 7);
        let out = command("talk 9100", &mut session, &world);
        assert!(out.ends_with("ok talk\n"), "{out}");
        assert!(out.contains("skills_end"), "client must get the skill list: {out}");
        let at20 = skills(&world);
        for id in [43u16, 44, 45, 46, 47, 48, 49] {
            assert_eq!(at20.iter().filter(|s| s.0 == id).count(), 1, "{id}: {at20:?}");
        }
        let again = command("talk 9100", &mut session, &world);
        assert!(again.ends_with("ok talk\n"), "{again}");
        assert_eq!(skills(&world), at20);

        for id in [43u16, 44, 45, 46, 47, 48, 49] {
            let out = command(&format!("addskill {id}"), &mut session, &world);
            assert!(out.contains(&format!("ok addskill {id}")), "{out}");
        }
        for id in [43u16, 44, 45, 46, 47, 48, 49] {
            assert_eq!(skills(&world).iter().find(|s| s.0 == id).map(|s| s.1), Some(1), "{id}");
        }

        for id in [43u16, 44, 45, 46, 47, 48, 49] {
            set_state(&world, 20, 0);
            let out = command(&format!("attack 9101 {id}"), &mut session, &world);
            assert!(!out.contains("skill_not_learned"), "skill {id}: {out}");
            if id == 45 {
                assert!(out.contains("ok attack 9101"), "active skill {id}: {out}");
            }
            if id == 47 {
                assert_eq!(out, "fail equip_limit\n", "47 needs a dart in hand: {out}");
            }
        }
    }

    #[test]
    fn script_formula_damage_and_mana_apply_to_learned_active_skills_over_protocol() {
        let Some(world) = test_world() else { return };
        {
            let mut npcs = world.npcs.lock().expect("npcs");
            let mut dummy = script_npc(9201, "");
            dummy.kind = 0;
            dummy.hp = 1_000_000;
            dummy.hp_max = 1_000_000;
            npcs.push(dummy);
        }
        let mut session = Session::default();
        assert_eq!(command("register fm pw", &mut session, &world), "ok register\n");
        assert_eq!(command("login fm pw", &mut session, &world), "ok\n");
        assert!(command("createchar Fm 1 0", &mut session, &world).contains("ok createchar"));
        assert!(command("selectchar Fm", &mut session, &world).starts_with("ok "));

        let with_role = |world: &World, f: &mut dyn FnMut(&mut crate::player::CharacterStats)| {
            let mut accounts = world.accounts.lock().expect("accounts");
            let role = accounts.get_mut("fm").and_then(|a| a.role.as_mut()).expect("role");
            f(&mut role.stats);
        };
        let (base, role_x) = {
            let accounts = world.accounts.lock().expect("accounts");
            let role = accounts.get("fm").and_then(|a| a.role.as_ref()).expect("role");
            assert!(role.stats.equipped.iter().all(Option::is_none));
            assert_eq!(role.stats.damage_min(), role.stats.damage_max());
            (role.stats.damage_min(), role.x as u64)
        };
        let hp = |world: &World| -> i32 {
            let npcs = world.npcs.lock().expect("npcs");
            npcs.iter().find(|n| n.id == 9201).expect("dummy").hp
        };
        let mana = |world: &World| -> i32 {
            let accounts = world.accounts.lock().expect("accounts");
            accounts.get("fm").and_then(|a| a.role.as_ref()).expect("role").stats.mana
        };
        let parse_hit = |out: &str| -> Option<i32> {
            let line = out.lines().find(|l| l.starts_with("hit 9201 "))?;
            line.split_whitespace().nth(2)?.parse().ok()
        };
        let attack = |session: &mut Session, id: u16| -> (i32, i32, i32, u64, String) {
            for frame in 100u64..400 {
                world.frames.store(frame, Ordering::Relaxed);
                let (hp0, mp0) = (hp(&world), mana(&world));
                let out = command(&format!("attack 9201 {id}"), session, &world);
                assert!(out.contains("ok attack 9201"), "{out}");
                if let Some(dmg) = parse_hit(&out) {
                    return (dmg, hp0 - hp(&world), mp0 - mana(&world), frame, out);
                }
            }
            panic!("no hit in 300 attempts");
        };
        let seed_of = |frame: u64| frame ^ (9201u64 << 12) ^ role_x;

        with_role(&world, &mut |s| {
            s.level = 19;
            s.skill_points = 0;
            s.fight_state = 1;
            s.mana = 500;
            s.mana_max = 500;
            s.learn_magic(45, 0);
            s.learn_magic(46, 0);
            s.learn_magic(47, 0);
        });
        assert_eq!(command("attack 9201 45", &mut session, &world), "fail skill_not_learned\n");
        assert_eq!(mana(&world), 500);

        // 霹雳弹.lua: firedamage_v = (10+lv*10, 0, 48+lv*27), skill_cost_v = 12.
        let hand = [(1, 20, 75), (5, 60, 183), (10, 110, 318)];
        let mut learned = 0;
        for (lv, min, max) in hand {
            while learned < lv {
                with_role(&world, &mut |s| s.skill_points = 1);
                let out = command("addskill 45", &mut session, &world);
                assert!(out.contains("ok addskill 45"), "{out}");
                learned += 1;
            }
            let (dmg, hp_delta, mp_delta, frame, out) = attack(&mut session, 45);
            assert_eq!(hp_delta, dmg, "{out}");
            assert_eq!(mp_delta, 12, "lv {lv}: {out}");
            let flat = crate::combat::damage_roll(min, max, seed_of(frame) ^ 0x5C11);
            assert_eq!(dmg, flat, "lv {lv}: {out}");
            assert!((min..max).contains(&dmg), "lv {lv}: {dmg} must be < {max}");
        }

        // 夺魂箭.lua: physicsenhance_p = 50+25*lv (percent of base damage), skill_cost_v = 16.
        with_role(&world, &mut |s| {
            s.level = 20;
            s.skill_points = 1;
        });
        assert!(command("addskill 47", &mut session, &world).contains("ok addskill 47"));
        assert_eq!(command("attack 9201 47", &mut session, &world), "fail equip_limit\n");

        // 夹子.lua (trap, SkillStyle 4) has no active formula: temporary formula and cost 4 stay.
        with_role(&world, &mut |s| s.skill_points = 1);
        assert!(command("addskill 46", &mut session, &world).contains("ok addskill 46"));
        let (dmg, hp_delta, mp_delta, _, out) = attack(&mut session, 46);
        assert_eq!((dmg, hp_delta, mp_delta), (base + 8, base + 8, 4), "{out}");

        // 金钱镖 (rangeweapon.txt row 2, 4..9 base): range weapon adds dex/5 (35/5=7), not str/5+1.
        let dart = {
            let tpl_idx = world
                .item_catalog
                .templates
                .iter()
                .position(|t| t.name == "金钱镖")
                .expect("金钱镖 in catalog");
            world.item_catalog.make_shop_item(tpl_idx, 900_001, 0).expect("dart")
        };
        assert_eq!((dart.detail, dart.min_dmg, dart.max_dmg), (1, 4, 9));
        with_role(&world, &mut |s| {
            s.equipped[2] = Some(dart.clone());
            s.mana = 500;
            assert_eq!((s.damage_min(), s.damage_max()), (11, 16));
        });
        // 夺魂箭 lv1: enhance 75% -> bounds 11*175/100=19 .. 16*175/100=28, rolled in [19,28),
        // plus the poison packet's nValue[0] = 1+floor(1/2) = 1 dealt on hit (dummy resist 0).
        let (dmg, hp_delta, mp_delta, frame, out) = attack(&mut session, 47);
        assert_eq!((hp_delta, mp_delta), (dmg, 16), "{out}");
        assert_eq!(dmg, crate::combat::damage_roll(19, 28, seed_of(frame) ^ 0x5C11 ^ 0xA55A) + 1, "{out}");
        assert!((20..=28).contains(&dmg), "equipped dart 47 lv1 = [19,28) + 1 poison: {dmg}");
        let mut rolled = std::collections::BTreeSet::new();
        for f in 1000u64..1060 {
            with_role(&world, &mut |s| s.mana = 500);
            world.frames.store(f, Ordering::Relaxed);
            let out = command("attack 9201 47", &mut session, &world);
            if let Some(d) = parse_hit(&out) {
                assert!((20..=28).contains(&d), "{out}");
                assert_eq!(d, crate::combat::damage_roll(19, 28, seed_of(f) ^ 0x5C11 ^ 0xA55A) + 1, "{out}");
                rolled.insert(d);
            }
        }
        assert!(rolled.len() > 1, "range roll must vary: {rolled:?}");
    }

    const COMBAT2_NPC: u32 = 9251;

    fn place_template_monster(world: &World, name: &str) -> crate::combat::ElementResist {
        let template = world.npc_templates.find_by_name(name).expect("template in NpcS.txt");
        let mut npc = {
            let root = world.root.lock().expect("root");
            build_dynamic_npc(COMBAT2_NPC, template, 20, 53, 50432, 100864, &root, &world.npc_templates)
                .expect("template npc")
        };
        assert_eq!(npc.kind, 0, "{name}");
        npc.hp = 1_000_000;
        npc.hp_max = 1_000_000;
        npc.def = 0;
        npc.min_dmg = 0;
        npc.max_dmg = 0;
        npc.walk_speed = 0;
        npc.has_drops = false;
        npc.script = String::new();
        let resist = npc.resist;
        let mut npcs = world.npcs.lock().expect("npcs");
        npcs.retain(|n| n.id != COMBAT2_NPC);
        npcs.push(npc);
        resist
    }

    fn combat2_player(world: &World, acct: &str, skills: &[(u16, i32)], dart: bool) -> Session {
        let mut session = Session::default();
        assert_eq!(command(&format!("register {acct} pw"), &mut session, world), "ok register\n");
        assert_eq!(command(&format!("login {acct} pw"), &mut session, world), "ok\n");
        assert!(command(&format!("createchar C{acct} 1 0"), &mut session, world).contains("ok createchar"));
        assert!(command(&format!("selectchar C{acct}"), &mut session, world).starts_with("ok "));
        let weapon = dart.then(|| {
            let idx = world
                .item_catalog
                .templates
                .iter()
                .position(|t| t.name == "金钱镖")
                .expect("金钱镖 in catalog");
            world.item_catalog.make_shop_item(idx, 900_101, 0).expect("dart")
        });
        let mut accounts = world.accounts.lock().expect("accounts");
        let role = accounts.get_mut(acct).and_then(|a| a.role.as_mut()).expect("role");
        role.stats.level = 20;
        role.stats.fight_state = 1;
        role.stats.mana = 100_000;
        role.stats.mana_max = 100_000;
        role.stats.equipped[2] = weapon;
        for &(id, lv) in skills {
            role.stats.learn_magic(id, lv);
        }
        session
    }

    fn combat2_hits(world: &World, acct: &str, frame: u64) -> bool {
        let accounts = world.accounts.lock().expect("accounts");
        let role = accounts.get(acct).and_then(|a| a.role.as_ref()).expect("role");
        let seed = frame ^ ((COMBAT2_NPC as u64) << 12) ^ (role.x as u64);
        check_hit_target(role.stats.attack_rating(), 0, seed)
    }

    fn combat2_attack(world: &World, session: &mut Session, frame: u64, skill: u16) -> i32 {
        world.frames.store(frame, Ordering::Relaxed);
        let before = combat2_hp(world);
        let out = command(&format!("attack {COMBAT2_NPC} {skill}"), session, world);
        let line = out
            .lines()
            .find(|l| l.starts_with(&format!("hit {COMBAT2_NPC} ")))
            .unwrap_or_else(|| panic!("expected a hit at frame {frame}: {out}"));
        let dmg: i32 = line.split_whitespace().nth(2).unwrap().parse().unwrap();
        assert_eq!(before - combat2_hp(world), dmg, "{out}");
        dmg
    }

    fn combat2_hp(world: &World) -> i32 {
        let npcs = world.npcs.lock().expect("npcs");
        npcs.iter().find(|n| n.id == COMBAT2_NPC).expect("monster").hp
    }

    fn combat2_tick(world: &World, now: u64) -> i32 {
        let before = combat2_hp(world);
        world.frames.store(now, Ordering::Relaxed);
        let mut accounts = world.accounts.lock().expect("accounts");
        let kills = tick_world_npcs(world, &mut accounts, now);
        settle_poison_kills(world, &mut accounts, kills, now);
        drop(accounts);
        before - combat2_hp(world)
    }

    fn combat2_tick_losses(world: &World, after: u64, until: u64) -> Vec<(u64, i32)> {
        (after + 1..=until)
            .filter_map(|now| {
                let lost = combat2_tick(world, now);
                (lost != 0).then_some((now, lost))
            })
            .collect()
    }

    #[test]
    fn fire_packet_of_skill_45_is_reduced_by_real_npc_fire_resistance_over_protocol() {
        let Some(world) = test_world() else { return };
        let mut session = combat2_player(&world, "fr", &[(45, 10)], false);
        let mut frames = (100u64..).filter(|f| combat2_hits(&world, "fr", *f));
        for _ in 0..8 {
            let frame = frames.next().unwrap();
            let raw = crate::combat::damage_roll(110, 318, frame ^ ((COMBAT2_NPC as u64) << 12) ^ 50432 ^ 0x5C11);
            assert!((110..318).contains(&raw));

            assert_eq!(place_template_monster(&world, "东北虎").fire, 0);
            assert_eq!(combat2_attack(&world, &mut session, frame, 45), raw);

            assert_eq!(place_template_monster(&world, "白虎").fire, 19);
            assert_eq!(combat2_attack(&world, &mut session, frame, 45), raw * 81 / 100);
        }
    }

    #[test]
    fn poison_of_skill_47_ticks_until_expiry_over_protocol() {
        let Some(world) = test_world() else { return };
        let mut session = combat2_player(&world, "po", &[(47, 10)], true);
        for (name, physics, poison, per_hit) in [("狐狸", 10, 0, 6), ("金钱豹", 19, 10, 5)] {
            let resist = place_template_monster(&world, name);
            assert_eq!((resist.physics, resist.poison), (physics, poison), "{name}");
            let start = (1000u64..).find(|f| combat2_hits(&world, "po", *f)).unwrap();
            let roll = {
                let accounts = world.accounts.lock().expect("accounts");
                let s = &accounts["po"].role.as_ref().unwrap().stats;
                let scale = |v: i32| v * 400 / 100;
                crate::combat::damage_roll(
                    scale(s.damage_min()),
                    scale(s.damage_max()),
                    start ^ ((COMBAT2_NPC as u64) << 12) ^ 50432 ^ 0x5C11 ^ 0xA55A,
                )
            };
            assert_eq!(
                combat2_attack(&world, &mut session, start, 47),
                roll * (100 - physics) / 100 + per_hit,
                "{name}"
            );
            let expected: Vec<(u64, i32)> = (1..=10).map(|k| (start + 10 * k, per_hit)).collect();
            assert_eq!(combat2_tick_losses(&world, start, start + 300), expected, "{name}");
            let npcs = world.npcs.lock().expect("npcs");
            assert!(npcs.iter().find(|n| n.id == COMBAT2_NPC).unwrap().poison.is_none());
        }
    }

    #[test]
    fn basic_attack_is_reduced_by_real_npc_physics_resistance_over_protocol() {
        let Some(world) = test_world() else { return };
        let mut session = combat2_player(&world, "ph", &[], true);
        let (min, max) = {
            let accounts = world.accounts.lock().expect("accounts");
            let s = &accounts["ph"].role.as_ref().unwrap().stats;
            (s.damage_min(), s.damage_max())
        };
        assert_eq!((min, max), (11, 16));
        let mut frames = (100u64..).filter(|f| combat2_hits(&world, "ph", *f));
        for _ in 0..8 {
            let frame = frames.next().unwrap();
            let raw = crate::combat::damage_roll(min, max, frame ^ ((COMBAT2_NPC as u64) << 12) ^ 50432 ^ 0xA55A);
            assert!((11..16).contains(&raw));

            assert_eq!(place_template_monster(&world, "蜘蛛").physics, 0);
            assert_eq!(combat2_attack(&world, &mut session, frame, 53), raw);

            assert_eq!(place_template_monster(&world, "金钱豹").physics, 19);
            assert_eq!(combat2_attack(&world, &mut session, frame, 53), raw * 81 / 100);
        }
    }

    #[test]
    fn monster_attack_is_reduced_by_player_physics_resistance_over_protocol() {
        let Some(world) = test_world() else { return };
        let mut session = combat2_player(&world, "pr", &[], false);
        place_template_monster(&world, "金钱豹");
        {
            let mut npcs = world.npcs.lock().expect("npcs");
            npcs.retain(|n| n.id == COMBAT2_NPC);
            npcs[0].ar = 100_000;
            npcs[0].min_dmg = 200;
            npcs[0].max_dmg = 400;
        }
        let idx = world
            .item_catalog
            .templates
            .iter()
            .position(|t| t.detail == 6 && t.level == 1 && t.req_sex != Some(1))
            .expect("tier 1 belt");
        let mut belt = world.item_catalog.make_shop_item(idx, 900_201, 3).expect("belt");
        belt.req_level = 1;
        belt.magic = vec![
            crate::item::MagicLine { attr_id: 85, val: 0 },
            crate::item::MagicLine { attr_id: 104, val: 6 },
        ];
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            let role = accounts.get_mut("pr").and_then(|a| a.role.as_mut()).expect("role");
            role.world = 53;
            role.x = 50432;
            role.y = 100864;
            role.stats.bag.push(belt);
        }

        let hit = |session: &mut Session, frame: u64| -> i32 {
            {
                let mut npcs = world.npcs.lock().expect("npcs");
                npcs[0].state = crate::combat::NpcState::Stand;
                npcs[0].aggro = Some("pr".into());
                npcs[0].next_attack_tick = 0;
            }
            world.frames.store(frame, Ordering::Relaxed);
            let lost = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let role = accounts.get_mut("pr").and_then(|a| a.role.as_mut()).expect("role");
                role.stats.life_max = 1_000_000;
                role.stats.life = 500_000;
                role.pending_events.clear();
                tick_world_npcs(&world, &mut accounts, frame);
                500_000 - accounts["pr"].role.as_ref().unwrap().stats.life
            };
            let out = command("npcs 50432 100864 600", session, &world);
            assert!(out.contains(&format!("phit {COMBAT2_NPC} {lost}")), "{out}");
            lost
        };
        let frames: Vec<(u64, i32)> = (100u64..)
            .filter_map(|frame| {
                let seed = frame ^ ((COMBAT2_NPC as u64) << 16);
                check_hit_target(100_000, 1000, seed)
                    .then(|| (frame, damage_roll(200, 400, seed ^ 0x55AA)))
            })
            .take(8)
            .collect();

        for &(frame, raw) in &frames {
            assert_eq!(hit(&mut session, frame), raw * 103 / 100);
        }

        let out = command("equip 900201", &mut session, &world);
        assert!(out.contains("ok equip 900201") && out.contains(" rphy=3 "), "{out}");
        for &(frame, raw) in &frames {
            assert_eq!(hit(&mut session, frame), raw * 97 / 100);
        }

        let out = command("unequip 4", &mut session, &world);
        assert!(out.contains("ok unequip 4") && out.contains(" rphy=-3 "), "{out}");
        for &(frame, raw) in &frames {
            assert_eq!(hit(&mut session, frame), raw * 103 / 100);
        }
    }

    fn place_caster(world: &World, name: &str, template: i32, level: i32) {
        assert_eq!(world.npc_templates.find_by_name(name), Some(template));
        let mut npc = {
            let root = world.root.lock().expect("root");
            build_dynamic_npc(COMBAT2_NPC, template, level, 53, 50432, 100864, &root, &world.npc_templates)
                .expect("template npc")
        };
        assert!(npc.cast_ai.is_some(), "{name}");
        npc.ar = 100_000;
        npc.min_dmg = 200;
        npc.max_dmg = 400;
        npc.walk_speed = 0;
        npc.has_drops = false;
        npc.script = String::new();
        let mut npcs = world.npcs.lock().expect("npcs");
        npcs.clear();
        npcs.push(npc);
    }

    fn combat5_arm(world: &World, acct: &str, dist: i32) {
        let mut npcs = world.npcs.lock().expect("npcs");
        let npc = &mut npcs[0];
        npc.state = crate::combat::NpcState::Stand;
        npc.x = npc.spawn_x;
        npc.y = npc.spawn_y;
        npc.aggro = Some(acct.into());
        npc.next_attack_tick = 0;
        npc.cast_ai.as_mut().expect("caster").next_ai_tick = 0;
        let mut accounts = world.accounts.lock().expect("accounts");
        let role = accounts.get_mut(acct).and_then(|a| a.role.as_mut()).expect("role");
        role.world = 53;
        role.x = 50432 + dist;
        role.y = 100864;
        role.poison = None;
        role.stats.fight_state = 1;
        role.stats.life_max = 1_000_000;
        role.stats.life = 500_000;
        role.pending_events.clear();
    }

    fn combat5_tick(world: &World, acct: &str, frame: u64) -> (i32, Vec<String>) {
        world.frames.store(frame, Ordering::Relaxed);
        let mut accounts = world.accounts.lock().expect("accounts");
        let before = accounts[acct].role.as_ref().unwrap().stats.life;
        tick_world_npcs(world, &mut accounts, frame);
        let role = accounts.get_mut(acct).and_then(|a| a.role.as_mut()).expect("role");
        let events = role
            .pending_events
            .drain(..)
            .filter(|e| e.starts_with("phit ") || e.starts_with("pmiss "))
            .collect();
        (before - role.stats.life, events)
    }

    fn combat5_cast_frames() -> impl Iterator<Item = u64> {
        (100u64..).filter(|f| crate::combat::npc_ai_roll(*f, COMBAT2_NPC) < 60)
    }

    fn combat5_belt(world: &World, acct: &str, uid: u32, attr_id: u16, val: i32) {
        let idx = world
            .item_catalog
            .templates
            .iter()
            .position(|t| t.detail == 6 && t.level == 1 && t.req_sex != Some(1))
            .expect("tier 1 belt");
        let mut belt = world.item_catalog.make_shop_item(idx, uid, 3).expect("belt");
        belt.req_level = 1;
        belt.magic = vec![
            crate::item::MagicLine { attr_id: 85, val: 0 },
            crate::item::MagicLine { attr_id, val },
        ];
        let mut accounts = world.accounts.lock().expect("accounts");
        let role = accounts.get_mut(acct).and_then(|a| a.role.as_mut()).expect("role");
        role.stats.bag.push(belt);
    }

    fn combat5_resists(world: &World, acct: &str) -> (i32, i32, i32, i32, i32) {
        let accounts = world.accounts.lock().expect("accounts");
        accounts[acct].role.as_ref().unwrap().stats.resistances(&world.player_tables)
    }

    #[test]
    fn monster_fire_skill_is_reduced_by_player_fire_resistance_over_protocol() {
        let Some(world) = test_world() else { return };
        let mut session = combat2_player(&world, "mf", &[], false);
        place_caster(&world, "山贼01", 163, 20);
        let frames: Vec<u64> = combat5_cast_frames().take(8).collect();
        let raw = |frame: u64| {
            let raw = damage_roll(41, 86, frame ^ ((COMBAT2_NPC as u64) << 16) ^ 0x55AA);
            assert!((41..86).contains(&raw));
            raw
        };
        assert_eq!(combat5_resists(&world, "mf"), (-3, 0, 5, 0, 0));
        for &frame in &frames {
            combat5_arm(&world, "mf", 200);
            let lost = raw(frame);
            assert_eq!(combat5_tick(&world, "mf", frame), (lost, vec![format!("phit {COMBAT2_NPC} {lost}")]));
        }

        combat5_belt(&world, "mf", 900_301, 102, 20);
        let out = command("equip 900301", &mut session, &world);
        assert!(out.contains("ok equip 900301"), "{out}");
        assert_eq!(combat5_resists(&world, "mf"), (-3, 0, 5, 20, 0));
        for &frame in &frames {
            combat5_arm(&world, "mf", 200);
            assert_eq!(combat5_tick(&world, "mf", frame).0, raw(frame) * 80 / 100);
        }
    }

    #[test]
    fn monster_light_and_mixed_skills_use_each_player_resistance_over_protocol() {
        let Some(world) = test_world() else { return };
        let _session = combat2_player(&world, "ml", &[], false);
        assert_eq!(combat5_resists(&world, "ml"), (-3, 0, 5, 0, 0));

        place_caster(&world, "中原山贼首领", 146, 30);
        for frame in combat5_cast_frames().take(8) {
            combat5_arm(&world, "ml", 350);
            let raw = damage_roll(56, 115, frame ^ ((COMBAT2_NPC as u64) << 16) ^ 0x55AA);
            assert_eq!(combat5_tick(&world, "ml", frame).0, raw * 95 / 100);
        }

        place_caster(&world, "东北山贼2", 158, 40);
        let def = {
            let accounts = world.accounts.lock().expect("accounts");
            accounts["ml"].role.as_ref().unwrap().stats.defense()
        };
        let seed = |frame: u64| frame ^ ((COMBAT2_NPC as u64) << 16);
        let frames: Vec<u64> = combat5_cast_frames()
            .filter(|f| check_hit_target(100_000, def, seed(*f)))
            .take(8)
            .collect();
        for frame in frames {
            combat5_arm(&world, "ml", 60);
            let physical = damage_roll(246, 492, seed(frame) ^ 0x55AA ^ 0xA55A);
            assert_eq!(combat5_tick(&world, "ml", frame).0, physical * 103 / 100 + 33);
        }

        world.npcs.lock().expect("npcs")[0].ar = 0;
        let miss = combat5_cast_frames()
            .find(|f| !check_hit_target(0, def, seed(*f)))
            .unwrap();
        combat5_arm(&world, "ml", 60);
        assert_eq!(combat5_tick(&world, "ml", miss), (0, vec![format!("pmiss {COMBAT2_NPC}")]));
    }

    #[test]
    fn monster_does_not_cast_out_of_range_when_idle_or_on_cooldown_over_protocol() {
        let Some(world) = test_world() else { return };
        let mut session = combat2_player(&world, "mr", &[], false);
        place_caster(&world, "山贼01", 163, 20);
        let roll = |f: u64| crate::combat::npc_ai_roll(f, COMBAT2_NPC);

        let frame = combat5_cast_frames().next().unwrap();
        combat5_arm(&world, "mr", 271);
        assert_eq!(combat5_tick(&world, "mr", frame), (0, vec![]));
        combat5_arm(&world, "mr", 270);
        assert!(combat5_tick(&world, "mr", frame).0 > 0);

        let idle = (100u64..).find(|f| roll(*f) >= 60).unwrap();
        combat5_arm(&world, "mr", 200);
        assert_eq!(combat5_tick(&world, "mr", idle), (0, vec![]));

        let first = combat5_cast_frames().find(|f| roll(f + 25) < 60).unwrap();
        combat5_arm(&world, "mr", 200);
        let (lost, events) = combat5_tick(&world, "mr", first);
        assert_eq!(events, [format!("phit {COMBAT2_NPC} {lost}")]);
        for frame in first + 1..first + 25 {
            assert_eq!(combat5_tick(&world, "mr", frame), (0, vec![]), "cooldown at +{}", frame - first);
        }
        let again = damage_roll(41, 86, (first + 25) ^ ((COMBAT2_NPC as u64) << 16) ^ 0x55AA);
        assert_eq!(combat5_tick(&world, "mr", first + 25).0, again);

        combat5_arm(&world, "mr", 200);
        {
            world.frames.store(frame, Ordering::Relaxed);
            let mut accounts = world.accounts.lock().expect("accounts");
            tick_world_npcs(&world, &mut accounts, frame);
        }
        let lost = 500_000 - world.accounts.lock().expect("accounts")["mr"].role.as_ref().unwrap().stats.life;
        let out = command("npcs 50632 100864 600", &mut session, &world);
        assert!(out.contains(&format!("phit {COMBAT2_NPC} {lost}\n")), "{out}");
    }

    #[test]
    fn monster_poison_ticks_on_player_merges_resists_and_expires_over_protocol() {
        let Some(world) = test_world() else { return };
        let mut session = combat2_player(&world, "mp", &[], false);
        place_caster(&world, "眼镜蟒蛇", 20, 15);
        let caster = world.npcs.lock().expect("npcs")[0].clone();
        let away = || world.npcs.lock().expect("npcs").clear();
        let back = || world.npcs.lock().expect("npcs").push(caster.clone());
        let losses = |after: u64, until: u64| -> Vec<(u64, i32)> {
            (after + 1..=until)
                .filter_map(|now| {
                    let (lost, events) = combat5_tick(&world, "mp", now);
                    if lost != 0 {
                        assert_eq!(events, [format!("phit {COMBAT2_NPC} {lost}")]);
                    }
                    (lost != 0).then_some((now, lost))
                })
                .collect()
        };
        let poisoned = || world.accounts.lock().expect("accounts")["mp"].role.as_ref().unwrap().poison.clone();

        let start = combat5_cast_frames().find(|f| crate::combat::npc_ai_roll(f + 55, COMBAT2_NPC) < 60).unwrap();
        combat5_arm(&world, "mp", 150);
        assert_eq!(combat5_tick(&world, "mp", start), (3, vec![format!("phit {COMBAT2_NPC} 3")]));
        away();
        let expected: Vec<(u64, i32)> = (1..=30).map(|k| (start + 10 * k, 3)).collect();
        assert_eq!(losses(start, start + 400), expected);
        assert!(poisoned().is_none());

        back();
        combat5_arm(&world, "mp", 150);
        assert_eq!(combat5_tick(&world, "mp", start).0, 3);
        away();
        assert_eq!(losses(start, start + 54), (1..=5).map(|k| (start + 10 * k, 3)).collect::<Vec<_>>());
        back();
        {
            let mut npcs = world.npcs.lock().expect("npcs");
            npcs[0].state = crate::combat::NpcState::Stand;
            npcs[0].aggro = Some("mp".into());
            npcs[0].next_attack_tick = 0;
            npcs[0].cast_ai.as_mut().unwrap().next_ai_tick = 0;
        }
        let rehit = start + 55;
        assert_eq!(combat5_tick(&world, "mp", rehit).0, 3);
        let merged = poisoned().expect("merged poison");
        assert_eq!((merged.state.damage, merged.state.interval, merged.state.expires_at - rehit), (6, 10, 272));
        away();
        let expected: Vec<(u64, i32)> = (0..=27).map(|k| (rehit + 2 + 10 * k, 6)).collect();
        assert_eq!(losses(rehit, rehit + 400), expected);
        assert!(poisoned().is_none());

        combat5_belt(&world, "mp", 900_302, 101, 40);
        let out = command("equip 900302", &mut session, &world);
        assert!(out.contains("ok equip 900302"), "{out}");
        assert_eq!(combat5_resists(&world, "mp").4, 40);
        back();
        combat5_arm(&world, "mp", 150);
        assert_eq!(combat5_tick(&world, "mp", start).0, 1);
        away();
        let expected: Vec<(u64, i32)> = (1..=30).map(|k| (start + 10 * k, 1)).collect();
        assert_eq!(losses(start, start + 400), expected);
        assert!(poisoned().is_none());
    }

    #[test]
    fn monster_poison_death_revives_player_like_a_hit_death_over_protocol() {
        let Some(world) = test_world() else { return };
        let mut session = combat2_player(&world, "md", &[], false);
        place_caster(&world, "眼镜蟒蛇", 20, 15);
        let start = combat5_cast_frames().next().unwrap();
        combat5_arm(&world, "md", 150);
        assert_eq!(combat5_tick(&world, "md", start).0, 3);
        world.npcs.lock().expect("npcs").clear();
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            accounts.get_mut("md").and_then(|a| a.role.as_mut()).unwrap().stats.life = 3;
        }
        for frame in start + 1..start + 10 {
            assert_eq!(combat5_tick(&world, "md", frame), (0, vec![]));
        }
        world.frames.store(start + 10, Ordering::Relaxed);
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            tick_world_npcs(&world, &mut accounts, start + 10);
            let role = accounts["md"].role.as_ref().unwrap();
            assert!(role.pending_warp.is_some());
            assert!(role.save_pending);
            assert!(role.poison.is_none());
            assert_eq!(role.stats.fight_state, 0);
            assert_eq!(role.stats.life, role.stats.life_max);
            assert!(role.pending_events.contains(&format!("phit {COMBAT2_NPC} 3")));
        }
        assert!(world.ground_items.lock().expect("ground_items").is_empty());
        let out = command("npcs 50432 100864 600", &mut session, &world);
        assert!(out.contains(&format!("phit {COMBAT2_NPC} 3\n")), "{out}");
        assert!(out.contains("msg Bạn bị trọng thương và đã hồi thành!"), "{out}");
        assert!(out.lines().any(|l| l.starts_with("warp ")), "{out}");
    }

    #[test]
    fn fallback_skill_damage_is_reduced_by_real_npc_physics_resistance_over_protocol() {
        let Some(world) = test_world() else { return };
        let mut session = combat2_player(&world, "fb", &[(46, 1)], false);
        let (min, max) = {
            let accounts = world.accounts.lock().expect("accounts");
            let s = &accounts["fb"].role.as_ref().unwrap().stats;
            (s.damage_min(), s.damage_max())
        };
        let mut frames = (100u64..).filter(|f| combat2_hits(&world, "fb", *f));
        for _ in 0..8 {
            let frame = frames.next().unwrap();
            let raw = crate::combat::damage_roll(
                min,
                max,
                frame ^ ((COMBAT2_NPC as u64) << 12) ^ 50432 ^ 0xA55A,
            );
            let fallback = raw + 8;

            assert_eq!(place_template_monster(&world, "蜘蛛").physics, 0);
            assert_eq!(combat2_attack(&world, &mut session, frame, 46), fallback);

            assert_eq!(place_template_monster(&world, "金钱豹").physics, 19);
            assert_eq!(combat2_attack(&world, &mut session, frame, 46), fallback * 81 / 100);
        }
    }

    #[test]
    fn missing_skill_cost_means_zero_mana_only_for_formula_skills_over_protocol() {
        let Some(world) = test_world() else { return };
        let mut session = combat2_player(&world, "mc", &[(203, 10), (215, 1), (194, 1)], false);
        let t = &world.player_tables;
        let poison_203 = t.skill_effect(203, 10).expect("203 has a formula");
        assert_eq!(poison_203.cost, None);
        assert_eq!(
            poison_203.poison,
            Some(crate::player::PoisonPacket { damage: 3, duration: 20, interval: 25 })
        );
        assert_eq!(t.skill_effect(215, 1).expect("215 has a formula").cost, None);
        assert!(t.skill_effect(194, 1).is_none(), "194 is a fallback skill");
        for id in [74u16, 199, 200] {
            assert!(t.skill_effect(id, 1).expect("formula").cost.is_some(), "skill {id}");
        }
        let set_mana = |mana: i32| {
            let mut accounts = world.accounts.lock().expect("accounts");
            accounts.get_mut("mc").and_then(|a| a.role.as_mut()).expect("role").stats.mana = mana;
        };
        let mana = || world.accounts.lock().expect("accounts")["mc"].role.as_ref().unwrap().stats.mana;
        let frame = (1000u64..).find(|f| combat2_hits(&world, "mc", *f)).unwrap();

        assert_eq!(place_template_monster(&world, "狐狸").poison, 0);
        for start_mana in [0, 100] {
            place_template_monster(&world, "狐狸");
            set_mana(start_mana);
            assert_eq!(combat2_attack(&world, &mut session, frame, 203), 3);
            assert_eq!(mana(), start_mana);
            assert_eq!(combat2_tick_losses(&world, frame, frame + 100), [(frame + 20, 3)]);
        }

        place_template_monster(&world, "狐狸");
        set_mana(100);
        combat2_attack(&world, &mut session, frame, 215);
        assert_eq!(mana(), 100);

        place_template_monster(&world, "狐狸");
        set_mana(100);
        combat2_attack(&world, &mut session, frame, 194);
        assert_eq!(mana(), 96);
        set_mana(3);
        assert_eq!(command(&format!("attack {COMBAT2_NPC} 194"), &mut session, &world), "fail no_mana\n");
        assert_eq!(mana(), 3);
    }

    #[test]
    fn poison_rehit_merges_damage_and_duration_like_receive_damage_over_protocol() {
        let Some(world) = test_world() else { return };
        let mut session = combat2_player(&world, "pm", &[(47, 10)], true);
        place_template_monster(&world, "狐狸");
        let first = (1000u64..)
            .find(|f| combat2_hits(&world, "pm", *f) && combat2_hits(&world, "pm", *f + 45))
            .unwrap();
        combat2_attack(&world, &mut session, first, 47);
        let expected: Vec<(u64, i32)> = (1..=4).map(|k| (first + 10 * k, 6)).collect();
        assert_eq!(combat2_tick_losses(&world, first, first + 45), expected);

        let second = first + 45;
        combat2_attack(&world, &mut session, second, 47);
        {
            let npcs = world.npcs.lock().expect("npcs");
            let p = npcs.iter().find(|n| n.id == COMBAT2_NPC).unwrap().poison.clone().unwrap();
            assert_eq!((p.damage, p.interval, p.expires_at - second), (12, 10, 77));
        }
        let expected: Vec<(u64, i32)> = (0..8).map(|k| (second + 7 + 10 * k, 12)).collect();
        assert_eq!(combat2_tick_losses(&world, second, second + 300), expected);
    }

    #[test]
    fn poison_kill_rewards_the_last_poisoner_like_a_direct_kill_over_protocol() {
        let Some(mut world) = test_world() else { return };
        let dir = std::env::temp_dir().join(format!("jx_poison_kill_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("script")).expect("script dir");
        std::fs::write(
            dir.join("script").join("poisondeath.lua"),
            "function OnDeath()\nSetTaskTemp(28, GetTaskTemp(28) + 1)\nend\n",
        )
        .expect("death script");
        let mut first = combat2_player(&world, "pa", &[(47, 10)], true);
        let mut last = combat2_player(&world, "pb", &[(47, 10)], true);
        place_template_monster(&world, "狐狸");
        let f1 = (1000u64..).find(|f| combat2_hits(&world, "pa", *f)).unwrap();
        combat2_attack(&world, &mut first, f1, 47);
        let f2 = (f1 + 1..).find(|f| combat2_hits(&world, "pb", *f)).unwrap();
        assert!(f2 < f1 + 10, "second poison must land before the first tick");
        combat2_attack(&world, &mut last, f2, 47);

        let (merged, stats_a, stats_b) = {
            let mut npcs = world.npcs.lock().expect("npcs");
            let npc = npcs.iter_mut().find(|n| n.id == COMBAT2_NPC).unwrap();
            npc.hp = 1;
            npc.exp = 37;
            npc.revive_ticks = 100_000;
            npc.script = r"\script\poisondeath.lua".into();
            let accounts = world.accounts.lock().expect("accounts");
            (
                npc.poison.clone().unwrap(),
                accounts["pa"].role.as_ref().unwrap().stats.clone(),
                accounts["pb"].role.as_ref().unwrap().stats.clone(),
            )
        };
        assert_eq!(merged.account, "pb");
        let mut expected_b = stats_b.clone();
        let (gained, levels) = expected_b.add_combat_exp(37, 20, &world.player_tables);
        assert_eq!(gained, 37);

        world.root = Mutex::new(DataRoot::open(&dir).expect("temp root"));
        let losses = combat2_tick_losses(&world, f2, merged.expires_at + 5);
        assert_eq!(losses.len(), 1, "dies on the first due tick and stops: {losses:?}");
        assert_eq!(losses[0].1, 1);
        {
            let npcs = world.npcs.lock().expect("npcs");
            let npc = npcs.iter().find(|n| n.id == COMBAT2_NPC).unwrap();
            assert!(npc.state.is_dead());
            assert!(npc.poison.is_none());
        }
        {
            let accounts = world.accounts.lock().expect("accounts");
            let a = &accounts["pa"].role.as_ref().unwrap().stats;
            assert_eq!((a.level, a.exp), (stats_a.level, stats_a.exp));
            assert_eq!(a.task_temps.get(&28), None);
            let b = &accounts["pb"].role.as_ref().unwrap().stats;
            assert_eq!((b.level, b.exp), (expected_b.level, expected_b.exp));
            assert_eq!(b.task_temps.get(&28), Some(&1));
        }
        let out = command("npcs 50432 100864 600", &mut last, &world);
        assert!(out.contains(&format!("hit {COMBAT2_NPC} {} 0 1000000\n", merged.damage)), "{out}");
        assert!(out.contains(&format!("kill {COMBAT2_NPC} {gained} {levels}\n")), "{out}");
        assert!(out.contains("Luyện công Mộc Cọc: 1/50"), "{out}");
        let out = command("npcs 50432 100864 600", &mut first, &world);
        assert!(!out.contains("kill "), "{out}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn skill_eqt_limit_gates_attack_by_weapon_class_over_protocol() {
        let Some(world) = test_world() else { return };
        {
            let mut npcs = world.npcs.lock().expect("npcs");
            let mut dummy = script_npc(9301, "");
            dummy.kind = 0;
            dummy.hp = 1_000_000;
            dummy.hp_max = 1_000_000;
            npcs.push(dummy);
        }
        let mut session = Session::default();
        assert_eq!(command("register eq pw", &mut session, &world), "ok register\n");
        assert_eq!(command("login eq pw", &mut session, &world), "ok\n");
        assert!(command("createchar Eq 1 0", &mut session, &world).contains("ok createchar"));
        assert!(command("selectchar Eq", &mut session, &world).starts_with("ok "));

        let with_role = |f: &mut dyn FnMut(&mut crate::player::CharacterStats)| {
            let mut accounts = world.accounts.lock().expect("accounts");
            let role = accounts.get_mut("eq").and_then(|a| a.role.as_mut()).expect("role");
            f(&mut role.stats);
        };
        let hp = || world.npcs.lock().expect("npcs").iter().find(|n| n.id == 9301).expect("dummy").hp;
        let mana = || {
            let accounts = world.accounts.lock().expect("accounts");
            accounts.get("eq").and_then(|a| a.role.as_ref()).expect("role").stats.mana
        };
        let refill = || {
            with_role(&mut |s| {
                s.mana = 500;
                s.mana_max = 500;
                s.fight_state = 1;
            })
        };
        with_role(&mut |s| {
            s.level = 60;
            for id in [45u16, 47, 50, 148, 158, 44] {
                s.learn_magic(id, 1);
            }
        });
        let mut next_uid = 910_000u32;
        let mut equip = |session: &mut Session, name: &str| {
            let idx = world
                .item_catalog
                .templates
                .iter()
                .position(|t| t.name == name)
                .unwrap_or_else(|| panic!("{name} missing"));
            next_uid += 1;
            let item = world.item_catalog.make_shop_item(idx, next_uid, 0).expect("item");
            with_role(&mut |s| s.bag.push(item.clone()));
            let out = command(&format!("equip {next_uid}"), session, &world);
            assert!(out.ends_with(&format!("ok equip {next_uid}\n")), "{name}: {out}");
        };
        let unequip = |session: &mut Session| {
            let out = command("unequip 2", session, &world);
            assert!(out.ends_with("ok unequip 2\n"), "{out}");
        };
        let refused = |session: &mut Session, id: u16, why: &str| {
            refill();
            world.frames.store(100, Ordering::Relaxed);
            let (hp0, mp0) = (hp(), mana());
            let out = command(&format!("attack 9301 {id}"), session, &world);
            assert_eq!(out, "fail equip_limit\n", "{why}: skill {id}");
            assert_eq!((hp(), mana()), (hp0, mp0), "{why}: skill {id} must not cost mana or hp");
        };
        let allowed = |session: &mut Session, id: u16, hand_cost: i32, why: &str| {
            let mana_cost = if id == 53 {
                0
            } else {
                world.player_tables.skill_effect(id, 1).map_or(4, |e| e.cost.unwrap_or(0))
            };
            if hand_cost >= 0 {
                assert_eq!(mana_cost, hand_cost, "{why}: hand-checked mana cost of skill {id}");
            }
            for frame in 100u64..400 {
                refill();
                world.frames.store(frame, Ordering::Relaxed);
                let (hp0, mp0) = (hp(), mana());
                let out = command(&format!("attack 9301 {id}"), session, &world);
                assert!(out.contains("ok attack 9301"), "{why}: skill {id}: {out}");
                if out.lines().any(|l| l.starts_with("hit 9301 ")) {
                    assert!(hp() < hp0, "{why}: skill {id}: {out}");
                    assert_eq!(mp0 - mana(), mana_cost, "{why}: skill {id}: {out}");
                    return;
                }
            }
            panic!("{why}: skill {id}: no hit in 300 attempts");
        };

        refused(&mut session, 47, "bare hands, 47 needs 镖 (EqtLimit 100)");
        refused(&mut session, 50, "bare hands, 50 needs 飞刀 (EqtLimit 101)");
        refused(&mut session, 158, "bare hands, 158 needs melee class 0 (EqtLimit 0)");
        allowed(&mut session, 148, -1, "bare hands, 148 EqtLimit -1");
        allowed(&mut session, 45, 12, "bare hands, 45 EqtLimit -2");
        allowed(&mut session, 44, -1, "bare hands, 44 EqtLimit -2 (passive, no requirement in data)");
        allowed(&mut session, 53, 0, "basic attack");

        equip(&mut session, "铁匕首");
        refused(&mut session, 47, "melee sword, 47 needs a range weapon");
        refused(&mut session, 50, "melee sword, 50 needs a range weapon");
        refused(&mut session, 148, "weapon in hand, 148 needs bare hands (EqtLimit -1)");
        allowed(&mut session, 158, -1, "melee class 0 sword, 158");
        allowed(&mut session, 45, 12, "melee sword, 45 has no equipment limit");

        unequip(&mut session);
        equip(&mut session, "腰刀");
        refused(&mut session, 158, "melee class 1 blade, 158 needs class 0");
        refused(&mut session, 47, "melee blade, 47 needs a range weapon");
        allowed(&mut session, 44, -1, "melee blade, 44 has no equipment limit in data");

        unequip(&mut session);
        equip(&mut session, "金钱镖");
        allowed(&mut session, 47, 16, "range class 0 dart, 47");
        refused(&mut session, 50, "dart (100) is not 飞刀 (101)");
        refused(&mut session, 158, "range weapon, 158 needs melee class 0");
        refused(&mut session, 148, "range weapon, 148 needs bare hands");
        allowed(&mut session, 45, 12, "dart, 45 has no equipment limit");

        unequip(&mut session);
        equip(&mut session, "飞刀");
        allowed(&mut session, 50, 20, "range class 1 flying knife, 50");
        refused(&mut session, 47, "flying knife (101) is not 镖 (100)");

        unequip(&mut session);
        refused(&mut session, 47, "dart unequipped again");
        allowed(&mut session, 148, -1, "bare hands again, 148");

        with_role(&mut |s| s.skills.retain(|x| x.id != 47));
        refill();
        assert_eq!(
            command("attack 9301 47", &mut session, &world),
            "fail skill_not_learned\n",
            "unlearned skill keeps its own reason ahead of equip_limit"
        );
        with_role(&mut |s| {
            s.learn_magic(47, 1);
            s.mana = 3;
        });
        equip(&mut session, "金钱镖");
        assert_eq!(command("attack 9301 47", &mut session, &world), "fail no_mana\n");
        assert_eq!(mana(), 3);
    }

    #[test]
    fn skills_txt_eqt_limit_table_matches_original_semantics() {
        let Some(world) = test_world() else { return };
        let t = &world.player_tables;
        for (id, limit) in [
            (47u16, 100),
            (50, 101),
            (58, 102),
            (249, 101),
            (250, 101),
            (148, -1),
            (158, 0),
            (45, -2),
            (44, -2),
            (43, -2),
            (46, -2),
            (48, -2),
            (53, -2),
            (1, -2),
            (2, -2),
            (9999, -2),
        ] {
            assert_eq!(t.skill_eqt_limit(id), limit, "skill {id}");
        }
        assert_eq!(crate::player::weapon_eqt_class(None), -1);
        assert_eq!(crate::player::weapon_eqt_class(Some((0, 0))), 0);
        assert_eq!(crate::player::weapon_eqt_class(Some((0, 5))), 5);
        assert_eq!(crate::player::weapon_eqt_class(Some((1, 0))), 100);
        assert_eq!(crate::player::weapon_eqt_class(Some((1, 2))), 102);
        assert!(crate::player::eqt_limit_satisfied(-2, None));
        assert!(crate::player::eqt_limit_satisfied(-2, Some((1, 2))));
        assert!(crate::player::eqt_limit_satisfied(100, Some((1, 0))));
        assert!(!crate::player::eqt_limit_satisfied(100, Some((0, 0))));
        assert!(!crate::player::eqt_limit_satisfied(100, None));
        assert!(crate::player::eqt_limit_satisfied(-1, None));
        assert!(!crate::player::eqt_limit_satisfied(-1, Some((0, 0))));

        let txt = world
            .root
            .lock()
            .expect("root")
            .read_text(r"\settings\Skills.txt")
            .expect("Skills.txt");
        let tab = jx_data::TabFile::parse(&txt);
        let mut horse_one = 0;
        for row in 2..=tab.height() {
            let horse = tab.get_int(row, "HorseLimit", 0);
            assert!(
                (0..=1).contains(&horse),
                "HorseLimit 2 (must ride) would be unsatisfiable without a riding system: row {row}"
            );
            horse_one += (horse == 1) as i32;
            let eqt = tab.get_int(row, "EqtLimit", -2);
            assert!(
                matches!(eqt, -2 | -1 | 0..=199),
                "EqtLimit outside the original number space: row {row} = {eqt}"
            );
        }
        assert!(horse_one > 0, "HorseLimit 1 (no riding) exists and passes for an unmounted player");
    }

    #[test]
    fn return_from_portal_over_protocol_returns_to_baling_and_survives_relog() {
        let Some(mut world) = test_world() else { return };
        world.loaded_worlds.insert(25, (127424, 167520));
        let ((rx, ry), _) = jx_data::locate(127424, 167520);
        world
            .obstacles
            .insert((25, rx, ry), Box::new([0u8; 16 * 32]));
        let tid = 7_000_003u32;
        world.trap_scripts.insert(
            tid,
            r"\script\西南北区\唐门\唐门\obj\西南北区-唐门-传送门1.lua".to_string(),
        );
        world
            .traps
            .insert((25, 127456i32.div_euclid(32), 167520i32.div_euclid(32)), tid);
        world
            .npcs
            .lock()
            .expect("npcs")
            .push(script_npc(9101, r"\script\两湖区\巴陵县\npc\巴陵县_唐门弟子对话.lua"));

        let mut session = Session::default();
        assert_eq!(command("register portal pw", &mut session, &world), "ok register\n");
        assert_eq!(command("login portal pw", &mut session, &world), "ok\n");
        assert!(command("createchar Portal", &mut session, &world).ends_with("ok createchar 1\n"));
        assert!(command("selectchar Portal", &mut session, &world).starts_with("ok Portal 53 "));
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get_mut("portal")
                .and_then(|a| a.role.as_mut())
                .expect("online role");
            role.stats.level = 10;
            assert_eq!(role.stats.return_pos, (0, 0, 0));
        }

        let mut out = command("talk 9101", &mut session, &world);
        for _ in 0..6 {
            if out.contains("warp 25 ") {
                break;
            }
            out = command("choose 0", &mut session, &world);
        }
        assert!(out.contains("warp 25 127424 167520\n"), "{out}");
        {
            let accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get("portal")
                .and_then(|a| a.role.as_ref())
                .expect("online role");
            assert_eq!((role.world, role.x, role.y), (25, 127424, 167520));
            assert_eq!(role.stats.return_pos, (0, 0, 0));
        }
        let saved = world.store.load_character(1).expect("load").expect("row");
        assert_eq!((saved.world, saved.x, saved.y), (25, 127424, 167520));
        assert_eq!(
            (saved.return_world, saved.return_x, saved.return_y),
            (0, 0, 0)
        );

        let out = command("move 127456 167520", &mut session, &world);
        assert!(!out.contains("warp "), "{out}");
        assert!(out.ends_with("ok move 127456 167520\n"), "{out}");
        {
            let accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get("portal")
                .and_then(|a| a.role.as_ref())
                .expect("online role");
            assert_eq!((role.world, role.x, role.y), (25, 127456, 167520));
            assert_eq!(role.stats.return_pos, (0, 0, 0));
        }

        {
            let mut accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get_mut("portal")
                .and_then(|a| a.role.as_mut())
                .expect("online role");
            role.stats.return_pos = (53, 50432, 100864);
            role.stats.fight_state = 0;
            role.last_trap_id = 0;
        }
        let out = command("move 127456 167520", &mut session, &world);
        assert!(out.contains("warp 53 50432 100864\n"), "{out}");
        assert!(out.ends_with("ok move 50432 100864\n"), "{out}");
        {
            let accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get("portal")
                .and_then(|a| a.role.as_ref())
                .expect("online role");
            assert_eq!((role.world, role.x, role.y), (53, 50432, 100864));
            assert_eq!(role.stats.return_pos, (0, 0, 0));
            assert_eq!(role.stats.fight_state, 1);
        }
        let saved = world.store.load_character(1).expect("load").expect("row");
        assert_eq!((saved.world, saved.x, saved.y), (53, 50432, 100864));
        assert_eq!(
            (saved.return_world, saved.return_x, saved.return_y),
            (0, 0, 0)
        );

        {
            let mut accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get_mut("portal")
                .and_then(|a| a.role.as_mut())
                .expect("online role");
            role.stats.return_pos = (25, 127424, 167520);
        }
        assert_eq!(command("logout", &mut session, &world), "ok logout\n");
        let mut again = Session::default();
        assert_eq!(command("login portal pw", &mut again, &world), "ok\n");
        let sel = command("selectchar Portal", &mut again, &world);
        assert!(sel.starts_with("ok Portal 53 "), "{sel}");
        let accounts = world.accounts.lock().expect("accounts");
        let role = accounts
            .get("portal")
            .and_then(|a| a.role.as_ref())
            .expect("online role");
        assert_eq!(role.stats.return_pos, (25, 127424, 167520));
    }

    const BALING_DRIVER_SCRIPT: &str = r"\script\两湖区\巴陵县\npc\巴陵县_驿站车夫对话.lua";
    const JIANGJIN_DRIVER_SCRIPT: &str = r"\script\西南北区\江津村\职能npc\西南北区--江津村-驿站车夫对话.lua";

    fn load_real_worlds(world: &mut World, ids: &[i32]) {
        let maps: Vec<_> = {
            let root = world.root.lock().expect("root");
            let report = crate::boot::boot(&root);
            ids.iter()
                .map(|&id| {
                    let slot = report.worlds.iter().find(|s| s.id == id).cloned().expect("world slot");
                    crate::region::load_map(&root, &slot).expect("real map")
                })
                .collect()
        };
        for map in &maps {
            world.loaded_worlds.insert(map.id, (map.spawn_x, map.spawn_y));
            for (k, g) in &map.obstacles {
                world.obstacles.insert((map.id, k.0, k.1), g.clone());
            }
        }
    }

    fn enter_game(world: &World, acct: &str, name: &str) -> Session {
        let mut session = Session::default();
        assert_eq!(command(&format!("register {acct} pw"), &mut session, world), "ok register\n");
        assert_eq!(command(&format!("login {acct} pw"), &mut session, world), "ok\n");
        let created = command(&format!("createchar {name}"), &mut session, world);
        assert!(created.contains("ok createchar"), "{created}");
        let sel = command(&format!("selectchar {name}"), &mut session, world);
        assert!(sel.starts_with("ok "), "{sel}");
        session
    }

    fn with_role<R>(world: &World, acct: &str, f: impl FnOnce(&mut Role) -> R) -> R {
        let mut accounts = world.accounts.lock().expect("accounts");
        f(accounts
            .get_mut(acct)
            .and_then(|a| a.role.as_mut())
            .expect("online role"))
    }

    struct FlakySaveStore {
        inner: crate::store::InMemoryStore,
        fail: std::sync::atomic::AtomicBool,
    }

    impl Store for FlakySaveStore {
        fn create_account(&self, name: &str, password: &str) -> Result<i64, crate::store::StoreError> {
            self.inner.create_account(name, password)
        }
        fn authenticate(&self, name: &str, password: &str) -> Result<Option<i64>, crate::store::StoreError> {
            self.inner.authenticate(name, password)
        }
        fn account_exists(&self, name: &str) -> Result<bool, crate::store::StoreError> {
            self.inner.account_exists(name)
        }
        fn list_characters(&self, account_id: i64) -> Result<Vec<crate::store::CharacterSummary>, crate::store::StoreError> {
            self.inner.list_characters(account_id)
        }
        fn create_character(&self, account_id: i64, snap: &PersistedCharacter) -> Result<i64, crate::store::StoreError> {
            self.inner.create_character(account_id, snap)
        }
        fn load_character(&self, character_id: i64) -> Result<Option<PersistedCharacter>, crate::store::StoreError> {
            self.inner.load_character(character_id)
        }
        fn delete_character(&self, account_id: i64, character_id: i64) -> Result<bool, crate::store::StoreError> {
            self.inner.delete_character(account_id, character_id)
        }
        fn get_personal_notes(&self, character_id: i64) -> Result<String, crate::store::StoreError> {
            self.inner.get_personal_notes(character_id)
        }
        fn set_personal_notes(&self, character_id: i64, text: &str) -> Result<(), crate::store::StoreError> {
            self.inner.set_personal_notes(character_id, text)
        }
        fn save_core(&self, snap: &PersistedCharacter) -> Result<(), crate::store::StoreError> {
            if self.fail.load(Ordering::SeqCst) {
                return Err(crate::store::StoreError::Db("injected save failure".into()));
            }
            self.inner.save_core(snap)
        }
    }

    #[test]
    fn baling_driver_trip_over_protocol_pays_once_records_stations_and_rolls_back_on_save_failure() {
        let Some(mut world) = test_world() else { return };
        load_real_worlds(&mut world, &[54]);
        let flaky = Arc::new(FlakySaveStore {
            inner: crate::store::InMemoryStore::new(),
            fail: std::sync::atomic::AtomicBool::new(false),
        });
        world.store = flaky.clone();
        world
            .npcs
            .lock()
            .expect("npcs")
            .push(script_npc(9201, BALING_DRIVER_SCRIPT));
        let mut session = enter_game(&world, "trip", "Trip");
        with_role(&world, "trip", |r| {
            r.stats.level = 10;
            r.stats.cash = 500;
        });

        let out = command("talk 9201", &mut session, &world);
        assert!(out.contains("dlg_opt 1 Thành đã đi qua\n"), "{out}");
        assert!(!out.contains("warp "), "{out}");
        let out = command("choose 1", &mut session, &world);
        assert!(
            out.contains("dlg_opt 0 Nam Nhạc Trấn[100lượng]\ndlg_opt 1 Long Tuyền Thôn[300lượng]\n"),
            "{out}"
        );
        assert!(!out.contains("warp "), "{out}");
        with_role(&world, "trip", |r| {
            assert_eq!(r.stats.cash, 500);
            assert_eq!(
                crate::travel_tables::visited_stations(&r.stats.tasks),
                vec![1, 2, 4, 5, 6, 3, 7, 8, 9, 10, 11, 12, 13, 14, 15]
            );
        });

        flaky.fail.store(true, Ordering::SeqCst);
        let out = command("choose 0", &mut session, &world);
        assert_eq!(out, "fail save_failed\n");
        with_role(&world, "trip", |r| {
            assert_eq!((r.world, r.stats.cash), (53, 500));
        });
        let saved = flaky.load_character(1).expect("load").expect("row");
        assert_eq!(saved.cash, 500);

        flaky.fail.store(false, Ordering::SeqCst);
        let out = command("choose 0", &mut session, &world);
        assert!(out.contains("warp 54 50816 99136\n"), "{out}");
        assert!(out.ends_with("ok choose\n"), "{out}");
        with_role(&world, "trip", |r| {
            assert_eq!((r.world, r.x, r.y, r.stats.cash), (54, 50816, 99136, 400));
            assert_eq!(r.stats.return_pos, (0, 0, 0), "a paid trip must not write the town-portal point");
        });
        let saved = flaky.load_character(1).expect("load").expect("row");
        assert_eq!((saved.world, saved.cash), (54, 400));
        assert_eq!(saved.return_world, 0);
        assert_eq!(saved.tasks.get(&210), Some(&(1 | (2 << 16))));
        let again = command("choose 0", &mut session, &world);
        assert_eq!(again, "dlg_close\nok choose\n", "{again}");
        with_role(&world, "trip", |r| assert_eq!(r.stats.cash, 400));

        assert_eq!(command("logout", &mut session, &world), "ok logout\n");
        let mut relog = Session::default();
        assert_eq!(command("login trip pw", &mut relog, &world), "ok\n");
        let sel = command("selectchar Trip", &mut relog, &world);
        assert!(sel.starts_with("ok Trip 54 "), "{sel}");
        with_role(&world, "trip", |r| {
            assert!(
                crate::travel_tables::visited_stations(&r.stats.tasks).contains(&11),
                "destination station must survive relog"
            );
        });
        let saved = flaky.load_character(1).expect("load").expect("row");
        assert!(crate::travel_tables::visited_stations(&saved.tasks).contains(&11));
    }

    #[test]
    fn tangmen_guard_dialog_is_vietnamese_over_protocol_and_keeps_callbacks() {
        let Some(mut world) = test_world() else { return };
        load_real_worlds(&mut world, &[25]);
        world.npcs.lock().expect("npcs").push(script_npc(
            9203,
            r"\script\两湖区\巴陵县\npc\巴陵县_唐门弟子对话.lua",
        ));
        let mut session = enter_game(&world, "tm", "Tm");

        let out = command("talk 9203", &mut session, &world);
        assert!(
            out.contains("dlg_text Đường Môn thị vệ: Bản môn hùng cứ Tứ Xuyên, nhờ ám khí và hỏa khí"),
            "{out}"
        );
        assert!(!out.contains("唐门侍卫"), "{out}");
        assert!(out.ends_with("ok talk\n"), "{out}");

        let out = command("choose 0", &mut session, &world);
        assert!(out.contains("dlg_text Cái gọi là võ lâm chính đạo"), "{out}");

        let out = command("choose 0", &mut session, &world);
        assert!(out.contains("dlg_text Đường Môn thị vệ: Muốn gia nhập bản môn không?\n"), "{out}");
        assert!(out.contains("dlg_opt 0 Gia nhập\n"), "{out}");
        assert!(out.contains("dlg_opt 1 Không gia nhập\n"), "{out}");
        assert!(!out.contains("yes") && !out.contains("/no"), "callbacks never reach the client: {out}");

        let out = command("choose 0", &mut session, &world);
        assert!(
            out.contains("dlg_text Đường Môn thị vệ: Căn cơ ngươi kém thế"),
            "level 1 is rejected by the real 'yes' callback after the translated option: {out}"
        );
        assert!(out.contains("<color=Red>Thập cấp<color>"), "{out}");
        with_role(&world, "tm", |r| assert_eq!(r.stats.faction, ""));
    }

    #[test]
    fn baling_driver_without_money_or_landing_neither_charges_nor_moves_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_real_worlds(&mut world, &[54]);
        world
            .npcs
            .lock()
            .expect("npcs")
            .push(script_npc(9201, BALING_DRIVER_SCRIPT));

        let mut poor = enter_game(&world, "poor", "Poor");
        with_role(&world, "poor", |r| {
            r.stats.level = 10;
            r.stats.cash = 99;
        });
        command("talk 9201", &mut poor, &world);
        command("choose 1", &mut poor, &world);
        let out = command("choose 0", &mut poor, &world);
        assert!(!out.contains("warp "), "{out}");
        assert!(!out.contains("dlg_text 13969"), "{out}");
        let ids = crate::vi_overlay::StringIds::load_from_path(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/vi/string_ids.tsv"),
        );
        let expected = ids.get(13969).expect("13969 in string_ids.tsv");
        assert!(out.contains(&format!("dlg_text {expected}\n")), "{out}");
        assert!(out.contains("dlg_text Không tiền không thể ngồi xe! \n"), "{out}");
        with_role(&world, "poor", |r| assert_eq!((r.world, r.stats.cash), (53, 99)));
        let saved = world.store.load_character(1).expect("load").expect("row");
        assert_eq!((saved.world, saved.cash), (53, 99));

        let mut rich = enter_game(&world, "rich", "Rich");
        with_role(&world, "rich", |r| {
            r.stats.level = 10;
            r.stats.cash = 500;
        });
        command("talk 9201", &mut rich, &world);
        command("choose 1", &mut rich, &world);
        let out = command("choose 1", &mut rich, &world);
        assert!(!out.contains("warp "), "龙泉村 has no landing point: {out}");
        with_role(&world, "rich", |r| assert_eq!((r.world, r.stats.cash), (53, 500)));
        let saved = world.store.load_character(2).expect("load").expect("row");
        assert_eq!((saved.world, saved.cash), (53, 500));
    }

    #[test]
    fn jiangjin_driver_takes_the_player_to_chengdu_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_real_worlds(&mut world, &[20, 11]);
        let mut npc = script_npc(9202, JIANGJIN_DRIVER_SCRIPT);
        npc.world = 20;
        world.npcs.lock().expect("npcs").push(npc);
        let mut session = enter_game(&world, "jj", "Jiang");
        with_role(&world, "jj", |r| {
            r.world = 20;
            r.stats.level = 10;
            r.stats.cash = 150;
        });

        let out = command("talk 9202", &mut session, &world);
        assert!(out.contains("dlg_opt 1 Thành đã đi qua\n"), "{out}");
        let out = command("choose 1", &mut session, &world);
        assert!(out.contains("dlg_opt 1 Thành Đô Phủ[100lượng]\n"), "{out}");
        let out = command("choose 1", &mut session, &world);
        let warp = out
            .lines()
            .find(|l| l.starts_with("warp "))
            .unwrap_or_else(|| panic!("no warp: {out}"))
            .to_string();
        assert!(
            warp == format!("warp 11 {} {}", 3193 * 32, 5192 * 32)
                || warp == format!("warp 11 {} {}", 3266 * 32, 5004 * 32),
            "{warp}"
        );
        with_role(&world, "jj", |r| {
            assert_eq!((r.world, r.stats.cash), (11, 50));
        });
        let saved = world.store.load_character(1).expect("load").expect("row");
        assert_eq!((saved.world, saved.cash), (11, 50));
        assert!(crate::travel_tables::visited_stations(&saved.tasks).contains(&2));
    }

    #[test]
    fn town_portal_menu_returns_to_the_stored_point_once_and_never_again_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_real_worlds(&mut world, &[11]);
        world
            .npcs
            .lock()
            .expect("npcs")
            .push(script_npc(9201, BALING_DRIVER_SCRIPT));
        let mut session = enter_game(&world, "portal2", "Portal2");
        let dest = (3224 * 32, 5433 * 32);
        with_role(&world, "portal2", |r| {
            r.stats.level = 10;
            r.stats.cash = 40;
            r.stats.return_pos = (11, dest.0, dest.1);
        });

        let out = command("talk 9201", &mut session, &world);
        assert!(out.contains("dlg_opt 3 Nơi trở về\n"), "{out}");
        let out = command("choose 3", &mut session, &world);
        assert!(out.contains(&format!("warp 11 {} {}\n", dest.0, dest.1)), "{out}");
        with_role(&world, "portal2", |r| {
            assert_eq!((r.world, r.x, r.y), (11, dest.0, dest.1));
            assert_eq!((r.stats.return_pos, r.stats.cash), ((0, 0, 0), 40));
        });
        let saved = world.store.load_character(1).expect("load").expect("row");
        assert_eq!((saved.world, saved.return_world, saved.return_x, saved.return_y), (11, 0, 0, 0));

        with_role(&world, "portal2", |r| {
            r.world = 53;
            r.x = 50432;
            r.y = 100864;
        });
        command("talk 9201", &mut session, &world);
        let out = command("choose 3", &mut session, &world);
        assert!(!out.contains("warp "), "{out}");
        with_role(&world, "portal2", |r| {
            assert_eq!((r.world, r.x, r.y, r.stats.cash), (53, 50432, 100864, 40));
        });
    }

    const PORTAL_REVIVE_KEY: (i32, i32) = (53, 9001);

    fn arm_portal_role(world: &World, acct: &str, uid: u32, field: (i32, i32, i32)) {
        crate::combat::register_revive_points(HashMap::from([(PORTAL_REVIVE_KEY, (50432, 100864))]));
        let portal = world.item_catalog.make_town_portal(0, uid).expect("TownPortal.txt row 0");
        with_role(world, acct, |r| {
            r.stats.level = 10;
            r.stats.cash = 40;
            r.stats.fight_state = 1;
            r.stats.rev_pos = PORTAL_REVIVE_KEY;
            r.stats.bag.push(portal);
            r.world = field.0;
            r.x = field.1;
            r.y = field.2;
        });
    }

    #[test]
    fn town_portal_catalog_loads_the_real_row_and_is_empty_without_the_file() {
        let Some(world) = test_world() else { return };
        assert_eq!(world.item_catalog.town_portals.len(), 1);
        let item = world.item_catalog.make_town_portal(0, 7).expect("row 0");
        assert_eq!(item.name, "土地符");
        assert_eq!((item.detail, item.price), (crate::item::TOWN_PORTAL_DETAIL, 500));
        assert!(world.item_catalog.is_town_portal(&item));
        let mut forged = item.clone();
        forged.particular = 9;
        assert!(!world.item_catalog.is_town_portal(&forged));
        assert!(world.item_catalog.make_town_portal(1, 8).is_none());
        let dir = std::env::temp_dir().join(format!("jx-empty-root-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("tmp dir");
        let empty = ItemCatalog::load(&DataRoot::open(dir.clone()).expect("empty root"));
        std::fs::remove_dir_all(&dir).ok();
        assert!(empty.town_portals.is_empty());
        assert!(!empty.is_town_portal(&item));
    }

    #[test]
    fn use_town_portal_records_the_field_point_then_the_driver_menu_returns_once_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_real_worlds(&mut world, &[11]);
        let flaky = Arc::new(FlakySaveStore {
            inner: crate::store::InMemoryStore::new(),
            fail: std::sync::atomic::AtomicBool::new(false),
        });
        world.store = flaky.clone();
        world
            .npcs
            .lock()
            .expect("npcs")
            .push(script_npc(9201, BALING_DRIVER_SCRIPT));
        let mut session = enter_game(&world, "tp", "Tp");
        let field = (11, 3224 * 32, 5433 * 32);
        arm_portal_role(&world, "tp", 500, field);
        with_role(&world, "tp", |r| {
            r.stats.bag.push(world.item_catalog.make_shop_item(0, 501, 0).expect("equip template"));
            r.stats.move_state = MoveState::Sit;
        });

        flaky.fail.store(true, Ordering::SeqCst);
        let out = command("use 500", &mut session, &world);
        assert_eq!(out, SAVE_FAILED, "{out}");
        with_role(&world, "tp", |r| {
            assert_eq!((r.world, r.x, r.y), field);
            assert_eq!(r.stats.return_pos, (0, 0, 0));
            assert!(r.stats.bag.iter().any(|i| i.uid == 500));
            assert_eq!((r.stats.fight_state, r.stats.move_state), (1, MoveState::Sit));
        });
        flaky.fail.store(false, Ordering::SeqCst);

        let out = command("use 500", &mut session, &world);
        assert!(out.contains("warp 53 50432 100864\n"), "{out}");
        assert!(out.ends_with("ok use 500\n"), "{out}");
        assert!(!out.contains("bag 0 500 "), "{out}");
        with_role(&world, "tp", |r| {
            assert_eq!(r.stats.return_pos, field);
            assert_eq!((r.world, r.x, r.y), (53, 50432, 100864));
            assert_eq!((r.stats.fight_state, r.stats.move_state), (0, MoveState::Stand));
            assert!(r.stats.bag.iter().all(|i| i.uid != 500));
            assert_eq!(r.stats.bag.len(), 1);
        });
        let saved = flaky.load_character(1).expect("load").expect("row");
        assert_eq!((saved.return_world, saved.return_x, saved.return_y), field);
        assert_eq!((saved.world, saved.x, saved.y), (53, 50432, 100864));
        assert_eq!(saved.bag.len(), 1);

        let out = command("talk 9201", &mut session, &world);
        assert!(out.contains("dlg_opt 3 Nơi trở về\n"), "{out}");
        let out = command("choose 3", &mut session, &world);
        assert!(out.contains(&format!("warp {} {} {}\n", field.0, field.1, field.2)), "{out}");
        with_role(&world, "tp", |r| {
            assert_eq!((r.world, r.x, r.y), field);
            assert_eq!((r.stats.return_pos, r.stats.cash, r.stats.fight_state), ((0, 0, 0), 40, 1));
        });
        let saved = flaky.load_character(1).expect("load").expect("row");
        assert_eq!((saved.world, saved.return_world), (11, 0));

        with_role(&world, "tp", |r| {
            r.world = 53;
            r.x = 50432;
            r.y = 100864;
        });
        command("talk 9201", &mut session, &world);
        let out = command("choose 3", &mut session, &world);
        assert!(!out.contains("warp "), "{out}");
        with_role(&world, "tp", |r| {
            assert_eq!((r.world, r.x, r.y, r.stats.cash), (53, 50432, 100864, 40));
        });
    }

    #[test]
    fn use_town_portal_overwrites_an_older_point() {
        let Some(mut world) = test_world() else { return };
        load_real_worlds(&mut world, &[11]);
        let mut session = enter_game(&world, "tpo", "Tpo");
        let field = (11, 3200 * 32, 5400 * 32);
        arm_portal_role(&world, "tpo", 510, field);
        with_role(&world, "tpo", |r| r.stats.return_pos = (25, 127424, 167520));
        let out = command("use 510", &mut session, &world);
        assert!(out.ends_with("ok use 510\n"), "{out}");
        with_role(&world, "tpo", |r| assert_eq!(r.stats.return_pos, field));
    }

    #[test]
    fn use_rejects_unusable_missing_and_peaceful_cases_without_changing_anything() {
        let Some(mut world) = test_world() else { return };
        load_real_worlds(&mut world, &[11]);
        let flaky = Arc::new(FlakySaveStore {
            inner: crate::store::InMemoryStore::new(),
            fail: std::sync::atomic::AtomicBool::new(false),
        });
        world.store = flaky.clone();
        let mut session = enter_game(&world, "tpx", "Tpx");
        let field = (11, 3224 * 32, 5433 * 32);
        arm_portal_role(&world, "tpx", 520, field);
        with_role(&world, "tpx", |r| {
            r.stats.bag.push(world.item_catalog.make_shop_item(0, 521, 0).expect("equip template"));
        });
        let snap = |w: &World| {
            with_role(w, "tpx", |r| {
                (r.world, r.x, r.y, r.stats.return_pos, r.stats.fight_state, r.stats.bag.clone(), r.stats.cash)
            })
        };
        let base = snap(&world);
        let saved_before = flaky.load_character(1).expect("load").expect("row");

        assert_eq!(command("use 521", &mut session, &world), "fail not_usable\n");
        assert_eq!(command("use 999", &mut session, &world), "fail no_item\n");
        assert_eq!(command("use abc", &mut session, &world), "fail use <uid>\n");
        assert_eq!(command("use", &mut session, &world), "fail use <uid>\n");
        assert_eq!(snap(&world), base);

        with_role(&world, "tpx", |r| r.stats.fight_state = 0);
        let out = command("use 520", &mut session, &world);
        assert!(out.ends_with("fail town_portal_peace\n") && !out.contains("warp "), "{out}");
        with_role(&world, "tpx", |r| {
            assert_eq!(r.stats.return_pos, (0, 0, 0));
            assert!(r.stats.bag.iter().any(|i| i.uid == 520));
            r.stats.fight_state = 1;
        });
        assert_eq!(snap(&world), base);

        let saved_after = flaky.load_character(1).expect("load").expect("row");
        assert_eq!(saved_after.bag, saved_before.bag);
        assert_eq!(saved_after.return_world, 0);

        let mut other = Session::default();
        assert_eq!(command("use 520", &mut other, &world), "fail login first\n");
        let mut stranger = enter_game(&world, "tpy", "Tpy");
        assert_eq!(command("use 520", &mut stranger, &world), "fail no_item\n");
        assert_eq!(snap(&world), base);
    }

    fn medicine_tpl(world: &World, detail: u8, level: i32) -> usize {
        world
            .item_catalog
            .templates
            .iter()
            .position(|t| t.genre == 1 && t.detail == detail && t.level == level)
            .expect("potion row")
    }

    fn tick_potions(world: &World, acct: &str, n: usize) {
        with_role(world, acct, |r| {
            for _ in 0..n {
                r.stats.tick_update();
                r.stats.tick_potion_over_time();
            }
        });
    }

    #[test]
    fn use_life_medicine_heals_over_time_caps_and_survives_relog() {
        let Some(world) = test_world() else { return };
        let mut session = enter_game(&world, "meda", "Meda");
        let tpl = medicine_tpl(&world, 0, 2);
        let a = world.item_catalog.make_shop_item(tpl, 800, 0).expect("potion");
        let b = world.item_catalog.make_shop_item(tpl, 801, 0).expect("potion");
        with_role(&world, "meda", |r| {
            r.stats.life_max = 1000;
            r.stats.life = 750;
            r.stats.mana_max = 500;
            r.stats.mana = 500;
            r.stats.bag = vec![a, b];
        });
        let out = command("use 800", &mut session, &world);
        assert!(out.ends_with("ok use 800\n"), "{out}");
        with_role(&world, "meda", |r| {
            assert_eq!(r.stats.life, 750);
            assert_eq!((r.stats.life_potion.rate, r.stats.life_potion.remaining), (25, 100));
            assert_eq!(r.stats.bag.len(), 1);
            assert_eq!(r.stats.bag[0].uid, 801);
        });
        tick_potions(&world, "meda", 5);
        with_role(&world, "meda", |r| assert_eq!(r.stats.life, 875));
        tick_potions(&world, "meda", 5);
        with_role(&world, "meda", |r| {
            assert_eq!(r.stats.life, 1000);
            assert_eq!(r.stats.mana, 500);
        });
        let out = command("use 801", &mut session, &world);
        assert!(out.ends_with("ok use 801\n"), "{out}");
        with_role(&world, "meda", |r| {
            assert!(r.stats.bag.is_empty());
            assert_eq!(r.stats.life, 1000);
        });
        assert_eq!(command("logout", &mut session, &world), "ok logout\n");
        let mut relogged = relog(&world, "meda", "Meda");
        let out = command("inv", &mut relogged, &world);
        assert!(out.contains("inv_end\n") && !out.contains("bag "), "{out}");
        with_role(&world, "meda", |r| {
            assert_eq!((r.stats.life, r.stats.life_max, r.stats.mana), (1000, 1000, 500));
            assert!(r.stats.bag.is_empty());
        });
    }

    #[test]
    fn use_dual_stamina_and_antidote_medicines_apply_their_attribs() {
        let Some(world) = test_world() else { return };
        let mut session = enter_game(&world, "medb", "Medb");
        let dual = medicine_tpl(&world, 2, 1);
        let stamina_tpl = medicine_tpl(&world, 3, 1);
        let small_antidote = medicine_tpl(&world, 4, 1);
        let big_antidote = medicine_tpl(&world, 4, 5);
        let cat = &world.item_catalog;
        with_role(&world, "medb", |r| {
            r.stats.life_max = 1000;
            r.stats.life = 800;
            r.stats.mana_max = 500;
            r.stats.mana = 400;
            r.stats.stamina_max = 100;
            r.stats.stamina = 80;
            r.stats.bag = vec![
                cat.make_shop_item(dual, 810, 0).expect("dual potion"),
                cat.make_shop_item(stamina_tpl, 811, 0).expect("stamina potion"),
                cat.make_shop_item(small_antidote, 812, 0).expect("antidote"),
                cat.make_shop_item(big_antidote, 813, 0).expect("antidote"),
            ];
            r.poison = Some(crate::combat::PlayerPoison {
                state: crate::combat::PoisonState {
                    damage: 7,
                    interval: 10,
                    applied_at: 0,
                    expires_at: 100_000,
                    account: "medb".into(),
                    character_id: r.character_id,
                },
                npc_id: 42,
            });
        });
        let out = command("use 811", &mut session, &world);
        assert!(out.ends_with("ok use 811\n"), "{out}");
        with_role(&world, "medb", |r| assert_eq!(r.stats.stamina, 100));

        let out = command("use 812", &mut session, &world);
        assert!(out.ends_with("ok use 812\n"), "{out}");
        with_role(&world, "medb", |r| {
            assert_eq!(r.poison.as_ref().expect("poison still active").state.damage, 5);
        });
        let out = command("use 813", &mut session, &world);
        assert!(out.ends_with("ok use 813\n"), "{out}");
        with_role(&world, "medb", |r| assert!(r.poison.is_none()));

        let out = command("use 810", &mut session, &world);
        assert!(out.ends_with("ok use 810\n"), "{out}");
        tick_potions(&world, "medb", 10);
        with_role(&world, "medb", |r| {
            assert_eq!((r.stats.life, r.stats.mana), (900, 460));
            assert!(r.stats.bag.is_empty());
        });
    }

    #[test]
    fn use_medicine_entries_consumed_one_at_a_time_and_non_medicine_still_rejected() {
        let Some(world) = test_world() else { return };
        let mut session = enter_game(&world, "medc", "Medc");
        let tpl = medicine_tpl(&world, 0, 1);
        let cat = &world.item_catalog;
        let quest_tpl = cat
            .templates
            .iter()
            .position(|t| t.genre == 4)
            .expect("questkey template");
        let mut forged = cat.make_shop_item(tpl, 815, 0).expect("potion");
        forged.name = "假药".into();
        with_role(&world, "medc", |r| {
            r.stats.bag = vec![
                cat.make_shop_item(tpl, 820, 0).expect("potion"),
                cat.make_shop_item(tpl, 821, 0).expect("potion"),
                cat.make_shop_item(tpl, 822, 0).expect("potion"),
                cat.make_shop_item(0, 823, 0).expect("equip template"),
                cat.make_shop_item(quest_tpl, 824, 0).expect("quest template"),
                forged,
            ];
        });
        for (uid, left) in [(820u32, 5usize), (821, 4), (822, 3)] {
            let out = command(&format!("use {uid}"), &mut session, &world);
            assert!(out.ends_with(&format!("ok use {uid}\n")), "{out}");
            with_role(&world, "medc", |r| assert_eq!(r.stats.bag.len(), left));
        }
        for uid in [823u32, 824, 815] {
            assert_eq!(
                command(&format!("use {uid}"), &mut session, &world),
                "fail not_usable\n"
            );
        }
        with_role(&world, "medc", |r| {
            let uids: Vec<u32> = r.stats.bag.iter().map(|i| i.uid).collect();
            assert_eq!(uids, vec![823, 824, 815]);
        });
    }

    #[test]
    fn use_medicine_rolls_back_when_save_fails() {
        let Some(mut world) = test_world() else { return };
        let flaky = Arc::new(FlakySaveStore {
            inner: crate::store::InMemoryStore::new(),
            fail: std::sync::atomic::AtomicBool::new(false),
        });
        world.store = flaky.clone();
        let mut session = enter_game(&world, "medd", "Medd");
        let tpl = medicine_tpl(&world, 0, 2);
        with_role(&world, "medd", |r| {
            r.stats.life_max = 1000;
            r.stats.life = 750;
            r.stats.bag = vec![world.item_catalog.make_shop_item(tpl, 830, 0).expect("potion")];
        });
        flaky.fail.store(true, Ordering::SeqCst);
        assert_eq!(command("use 830", &mut session, &world), SAVE_FAILED);
        with_role(&world, "medd", |r| {
            assert_eq!(r.stats.bag.len(), 1);
            assert_eq!(r.stats.bag[0].uid, 830);
            assert_eq!(r.stats.life, 750);
            assert_eq!(r.stats.life_potion.remaining, 0);
        });
        flaky.fail.store(false, Ordering::SeqCst);
        let out = command("use 830", &mut session, &world);
        assert!(out.ends_with("ok use 830\n"), "{out}");
        with_role(&world, "medd", |r| assert!(r.stats.bag.is_empty()));
    }

    #[test]
    fn use_medicine_on_dead_character_is_consumed_but_never_heals() {
        let Some(world) = test_world() else { return };
        let mut session = enter_game(&world, "mede", "Mede");
        let tpl = medicine_tpl(&world, 0, 2);
        with_role(&world, "mede", |r| {
            r.stats.life_max = 1000;
            r.stats.life = 0;
            r.stats.bag = vec![world.item_catalog.make_shop_item(tpl, 840, 0).expect("potion")];
        });
        let out = command("use 840", &mut session, &world);
        assert!(out.ends_with("ok use 840\n"), "{out}");
        tick_potions(&world, "mede", 3);
        with_role(&world, "mede", |r| {
            assert_eq!(r.stats.life, 0);
            assert!(r.stats.bag.is_empty());
            assert_eq!(r.stats.life_potion.remaining, 0);
        });
    }

    #[test]
    fn poison_resolves_before_potion_chunk_on_coinciding_tick() {
        let Some(world) = test_world() else { return };
        for (acct, name) in [("pkdie", "Pkdie"), ("pkctrl", "Pkctrl"), ("pkcap", "Pkcap")] {
            enter_game(&world, acct, name);
            with_role(&world, acct, |r| {
                r.stats.life_max = 1000;
                r.stats.mana_max = 500;
                r.stats.mana = 500;
                r.stats.life_potion = crate::player::PotionOverTime { rate: 25, remaining: 100 };
                r.poison = Some(crate::combat::PlayerPoison {
                    state: crate::combat::PoisonState {
                        damage: 20,
                        interval: 10,
                        applied_at: 0,
                        expires_at: 1100,
                        account: acct.into(),
                        character_id: r.character_id,
                    },
                    npc_id: 42,
                });
            });
        }
        with_role(&world, "pkdie", |r| r.stats.life = 10);
        with_role(&world, "pkctrl", |r| r.stats.life = 500);
        with_role(&world, "pkcap", |r| r.stats.life = 990);
        let kills = {
            let mut accounts = world.accounts.lock().expect("accounts");
            tick_world_npcs(&world, &mut accounts, 1000)
        };
        assert!(kills.is_empty());
        with_role(&world, "pkdie", |r| {
            assert!(r.pending_warp.is_some(), "lethal poison must kill before the heal chunk lands");
            assert_eq!(r.stats.life, r.stats.life_max);
            assert!(r.poison.is_none());
            assert_eq!(r.stats.life_potion.remaining, 0);
        });
        with_role(&world, "pkctrl", |r| assert_eq!(r.stats.life, 500 - 20 + 25));
        with_role(&world, "pkcap", |r| assert_eq!(r.stats.life, 990 - 20 + 25));
        with_role(&world, "pkctrl", |r| assert_eq!(r.stats.life_potion.remaining, 90));
    }

    #[test]
    fn equip_rejects_real_potions_and_still_wears_genre_zero_gear_over_protocol() {
        let Some(world) = test_world() else { return };
        let mut session = enter_game(&world, "potion", "Potion");
        let cat = &world.item_catalog;
        let potions: Vec<usize> = (0..cat.templates.len())
            .filter(|&i| cat.templates[i].genre == 1)
            .collect();
        assert_eq!(potions.len(), 25);
        for (n, &idx) in potions.iter().enumerate() {
            let uid = 7000 + n as u32;
            let item = cat.make_shop_item(idx, uid, 0).expect("potion template");
            assert!(item.detail <= 4);
            let before = with_role(&world, "potion", |r| {
                r.stats.bag = vec![item];
                (r.stats.bag.clone(), r.stats.equipped.clone())
            });
            assert_eq!(command(&format!("equip {uid}"), &mut session, &world), "fail invalid_slot\n");
            with_role(&world, "potion", |r| {
                assert_eq!((r.stats.bag.clone(), r.stats.equipped.clone()), before);
            });
        }

        let mut weapon = cat.make_shop_item(0, 7100, 0).expect("equip template");
        weapon.req_level = 1;
        weapon.req_sex = None;
        with_role(&world, "potion", |r| r.stats.bag = vec![weapon]);
        let out = command("equip 7100", &mut session, &world);
        assert!(out.ends_with("ok equip 7100\n"), "{out}");
        with_role(&world, "potion", |r| {
            assert!(r.stats.bag.iter().all(|i| i.uid != 7100));
            assert_eq!(r.stats.equipped[2].as_ref().map(|i| i.uid), Some(7100));
        });
    }

    fn is_han(c: char) -> bool {
        ('\u{4e00}'..='\u{9fff}').contains(&c)
    }

    fn run_no_han(world: &World, session: &mut Session, cmd: &str, allow: &dyn Fn(&str) -> bool) -> String {
        let out = command(cmd, session, world);
        for line in out.lines() {
            let shown = line.starts_with("dlg_text ") || line.starts_with("dlg_opt ") || line.starts_with("msg ");
            if shown && !allow(line) {
                assert!(!line.chars().any(is_han), "`{cmd}` leaked Han: {line:?}\n{out}");
            }
        }
        out
    }

    fn enter_with(world: &World, acct: &str, series: u8, sex: u8) -> Session {
        let mut session = Session::default();
        assert_eq!(command(&format!("register {acct} pw"), &mut session, world), "ok register\n");
        assert_eq!(command(&format!("login {acct} pw"), &mut session, world), "ok\n");
        let created = command(&format!("createchar C{acct} {series} {sex}"), &mut session, world);
        assert!(created.contains("ok createchar"), "{created}");
        let sel = command(&format!("selectchar C{acct}"), &mut session, world);
        assert!(sel.starts_with("ok "), "{sel}");
        session
    }

    fn load_baling_npcs_from_map(world: &World) -> usize {
        let npcs = {
            let root = world.root.lock().expect("root");
            let report = crate::boot::boot(&root);
            let slot = report.worlds.iter().find(|s| s.id == 53).cloned().expect("world 53 slot");
            let map = crate::region::load_map(&root, &slot).expect("Baling map");
            build_npcs(&root, &[map], &world.npc_templates)
        };
        let count = npcs.len();
        world.npcs.lock().expect("npcs").extend(npcs);
        count
    }

    fn npc_by_script(world: &World, file: &str) -> (u32, i32, i32) {
        let script = baling_npc_script(file);
        let npcs = world.npcs.lock().expect("npcs");
        let found: Vec<&NpcInstance> = npcs.iter().filter(|n| n.script == script).collect();
        assert_eq!(found.len(), 1, "{script}");
        (found[0].id, found[0].x, found[0].y)
    }

    #[test]
    fn baling_map_recruiters_are_met_and_join_over_protocol_with_real_map_npcs() {
        let Some(world) = test_world() else { return };
        assert_eq!(load_baling_npcs_from_map(&world), 1169);
        assert_eq!(world.npcs.lock().expect("npcs").iter().filter(|n| n.script.contains("巴陵_职能_")).count(), 5);
        let strict: &dyn Fn(&str) -> bool = &|_| false;

        for (row, (acct, file, series, sex, faction, skills, speaker)) in [
            ("msl", "巴陵_职能_少林罗汉.lua", 0u8, 0u8, "少林派", vec![10u16, 14], "Thiếu Lâm La Hán:"),
            ("mwu", "巴陵_职能_五毒散人.lua", 1, 0, "五毒教", vec![63, 65], "Ngũ Độc Tản Nhân:"),
            ("mcy", "巴陵_职能_翠烟花使.lua", 2, 1, "翠烟门", vec![99, 102], "Thúy Yên Hoa Sứ:"),
            ("mkl", "巴陵_职能_昆仑护法.lua", 4, 0, "昆仑派", vec![169, 179], "Côn Lôn Hộ Pháp:"),
            ("mgb", "巴陵_职能_丐帮弟子.lua", 3, 0, "丐帮", vec![119, 122], "Đệ tử 3 túi Cái Bang:"),
        ]
        .into_iter()
        .enumerate()
        {
            let (id, nx, ny) = npc_by_script(&world, file);
            let mut s = enter_with(&world, acct, series, sex);
            with_role(&world, acct, |r| {
                r.stats.level = 10;
                r.world = 53;
                r.x = nx;
                r.y = ny;
            });
            let first = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
            assert!(first.contains(&format!("dlg_text {speaker}")), "{first}");
            let mut all = first;
            for _ in 0..8 {
                if with_role(&world, acct, |r| !r.stats.faction.is_empty()) {
                    break;
                }
                all.push_str(&run_no_han(&world, &mut s, "choose 0", strict));
            }
            assert_eq!(with_role(&world, acct, |r| r.stats.faction.clone()), faction, "{all}");
            assert!(!all.lines().any(|l| l.starts_with("warp ")), "destination world is not loaded: {all}");
            assert!(all.contains("chưa được tải"), "{all}");
            let mut learned = with_role(&world, acct, |r| {
                r.stats
                    .skills
                    .iter()
                    .map(|s| s.id)
                    .filter(|id| !crate::player::CharacterStats::is_basic_attack(*id))
                    .collect::<Vec<u16>>()
            });
            learned.sort_unstable();
            assert_eq!(learned, skills, "{faction}: {all}");
            with_role(&world, acct, |r| assert_eq!((r.world, r.x, r.y), (53, nx, ny), "{faction}"));
            let saved = world.store.load_character(row as i64 + 1).expect("load").expect("row");
            assert_eq!((saved.world, saved.x, saved.y), (53, nx, ny), "{faction}");
        }

        let (id, nx, ny) = npc_by_script(&world, "巴陵_职能_少林罗汉.lua");
        let mut s = enter_with(&world, "mfar", 0, 0);
        with_role(&world, "mfar", |r| {
            r.stats.level = 10;
            r.x = nx + 1000;
            r.y = ny;
        });
        assert_eq!(command(&format!("talk {id}"), &mut s, &world), "fail too_far\n");
        with_role(&world, "mfar", |r| assert!(r.stats.faction.is_empty()));
    }

    #[test]
    fn baling_map_keeps_the_original_npcs_after_recruiters_were_added() {
        let Some(world) = test_world() else { return };
        assert_eq!(load_baling_npcs_from_map(&world), 1169);
        let originals: Vec<(String, i32, i32, i32)> = world
            .npcs
            .lock()
            .expect("npcs")
            .iter()
            .filter(|n| !n.script.contains("巴陵_职能_"))
            .map(|n| (n.script.clone(), n.template, n.x, n.y))
            .collect();
        assert_eq!(originals.len(), 1164);
        let (id, nx, ny) = npc_by_script(&world, "巴陵县_唐门弟子对话.lua");
        let mut s = enter_with(&world, "mold", 1, 0);
        with_role(&world, "mold", |r| {
            r.stats.level = 10;
            r.x = nx;
            r.y = ny;
        });
        let out = command(&format!("talk {id}"), &mut s, &world);
        assert!(out.contains("dlg_text Đường Môn thị vệ:"), "{out}");
        assert!(out.ends_with("ok talk\n"), "{out}");
    }

    fn load_npcs_from_real_maps(world: &mut World, ids: &[i32]) {
        load_real_worlds(world, ids);
        let npcs = {
            let root = world.root.lock().expect("root");
            let report = crate::boot::boot(&root);
            let maps: Vec<_> = ids
                .iter()
                .map(|&id| {
                    let slot = report.worlds.iter().find(|s| s.id == id).cloned().expect("world slot");
                    crate::region::load_map(&root, &slot).expect("real map")
                })
                .collect();
            build_npcs(&root, &maps, &world.npc_templates)
        };
        world.npcs.lock().expect("npcs").extend(npcs);
    }

    fn npc_by_script_in(world: &World, world_id: i32, script: &str) -> (u32, i32, i32) {
        let npcs = world.npcs.lock().expect("npcs");
        let found: Vec<&NpcInstance> = npcs.iter().filter(|n| n.world == world_id && n.script == script).collect();
        assert_eq!(found.len(), 1, "{script} in world {world_id}");
        assert_eq!(found[0].kind, 3, "{script}");
        (found[0].id, found[0].x, found[0].y)
    }

    fn learned_ids(world: &World, acct: &str) -> Vec<u16> {
        let mut ids = with_role(world, acct, |r| {
            r.stats
                .skills
                .iter()
                .map(|s| s.id)
                .filter(|id| !crate::player::CharacterStats::is_basic_attack(*id))
                .collect::<Vec<u16>>()
        });
        ids.sort_unstable();
        ids
    }

    #[test]
    fn faction_home_trainers_teach_by_level_over_protocol_with_real_map_npcs() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[60, 84, 49, 131, 115, 13]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;

        let cases: [(&str, &str, i32, u8, u8, &str, &str, Vec<u16>, Vec<u16>); 6] = [
            ("htw", r"\script\两湖区\天王帮\前殿\npc\twnpc02\twnpc02.lua", 60, 0, 1, "天王帮", "Vương Tá:", vec![23, 24, 26, 29, 30], vec![23, 24, 26, 29, 30, 31, 32, 33]),
            ("hwd", r"\script\中原南区\武当派\紫霄大殿\npc\wdnpc02\wdnpc02.lua", 84, 4, 1, "武当派", "Đạo Nhất Chân Nhân:", vec![151, 152, 153, 154], vec![151, 152, 153, 154, 155, 156, 157]),
            ("htr", r"\script\中原北区\天忍教\天忍教室内3\npc\trnpc02\trnpc02.lua", 49, 3, 1, "天忍教", "Hỏa Đường Đường Chủ:", vec![131, 132, 134, 135, 136, 137], vec![131, 132, 134, 135, 136, 137, 138, 139, 140]),
            ("hkl", r"\script\西北北区\昆仑派\昆仑派\npc\路人_小寒.lua", 131, 4, 0, "昆仑派", "Tiểu Hàn:", vec![167, 168, 169, 170, 171], vec![167, 168, 169, 170, 171, 172, 173, 174, 175]),
            ("hgb", r"\script\中原南区\丐帮\丐帮\npc\路人_何人我.lua", 115, 3, 1, "丐帮", "Hà Nhân Ngã:", vec![115, 116, 117, 118], vec![115, 116, 117, 118, 119, 120, 121]),
            ("hem", r"\script\西南北区\峨嵋派\峨嵋派\npc\emnpc09\emnpc09.lua", 13, 2, 0, "峨嵋派", "Mục Vân Từ:", vec![], vec![82]),
        ];

        for (row, (acct, script, world_id, series, sex, faction, speaker, at10, at20)) in cases.into_iter().enumerate() {
            let (id, nx, ny) = npc_by_script_in(&world, world_id, script);
            let mut s = enter_with(&world, acct, series, sex);
            with_role(&world, acct, |r| {
                r.world = world_id;
                r.x = nx;
                r.y = ny;
                r.stats.faction = faction.to_string();
                r.stats.skill_points = 3;
                r.stats.level = 9;
            });
            let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
            assert!(out.contains(&format!("dlg_text {speaker}")), "{faction}: {out}");
            assert!(!out.contains("Học được kỹ năng"), "{faction}: {out}");
            assert!(learned_ids(&world, acct).is_empty(), "{faction}: below every ReqLevel");

            with_role(&world, acct, |r| r.stats.level = 10);
            let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
            assert_eq!(out.matches("Học được kỹ năng").count(), at10.len(), "{faction}: {out}");
            assert_eq!(learned_ids(&world, acct), at10, "{faction}: lv10");
            if let Some(&first) = at10.first() {
                let out = command(&format!("addskill {first}"), &mut s, &world);
                assert!(out.contains(&format!("ok addskill {first}")), "{faction}: {out}");
            }

            with_role(&world, acct, |r| r.stats.level = 19);
            let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
            assert!(!out.contains("Học được kỹ năng"), "{faction}: lv19 {out}");
            assert_eq!(learned_ids(&world, acct), at10, "{faction}: lv19");

            with_role(&world, acct, |r| r.stats.level = 20);
            let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
            assert_eq!(out.matches("Học được kỹ năng").count(), at20.len() - at10.len(), "{faction}: {out}");
            assert_eq!(learned_ids(&world, acct), at20, "{faction}: lv20");
            let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
            assert!(!out.contains("Học được kỹ năng"), "{faction}: repeat {out}");
            assert_eq!(learned_ids(&world, acct), at20, "{faction}: repeat keeps the set");
            let saved = world.store.load_character(row as i64 * 2 + 1).expect("load").expect("row");
            let mut saved_ids: Vec<u16> = saved.skills.iter().map(|k| k.id).filter(|id| !crate::player::CharacterStats::is_basic_attack(*id)).collect();
            saved_ids.sort_unstable();
            assert_eq!(saved_ids, at20, "{faction}: persisted skills");
            if let Some(&first) = at10.first() {
                assert_eq!(saved.skills.iter().find(|k| k.id == first).map(|k| k.level), Some(1), "{faction}: spent point persisted");
            }

            let out_acct = format!("{acct}o");
            let mut so = enter_with(&world, &out_acct, series, sex);
            with_role(&world, &out_acct, |r| {
                r.world = world_id;
                r.x = nx;
                r.y = ny;
                r.stats.level = 60;
                r.stats.faction = if faction == "少林派" { "唐门".to_string() } else { "少林派".to_string() };
            });
            let out = run_no_han(&world, &mut so, &format!("talk {id}"), strict);
            assert!(out.contains(&format!("dlg_text {speaker}")), "{faction} outsider: {out}");
            assert!(learned_ids(&world, &out_acct).is_empty(), "{faction}: other faction learns nothing");
            with_role(&world, &out_acct, |r| r.stats.faction.clear());
            run_no_han(&world, &mut so, &format!("talk {id}"), strict);
            assert!(learned_ids(&world, &out_acct).is_empty(), "{faction}: no faction learns nothing");

            with_role(&world, acct, |r| r.x = nx + 1000);
            assert_eq!(command(&format!("talk {id}"), &mut s, &world), "fail too_far\n");
        }
    }

    #[test]
    fn city_boatman_of_jiangjin_speaks_vietnamese_through_the_overlay_and_can_be_declined() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[20]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;
        let script = r"\script\西南北区\江津村\职能npc\西南北区--江津村-码头船夫对话.lua";
        let (id, nx, ny) = npc_by_script_in(&world, 20, script);
        let mut s = enter_with(&world, "cityboat", 0, 0);
        with_role(&world, "cityboat", |r| {
            r.stats.level = 10;
            r.stats.cash = 1234;
            r.world = 20;
            r.x = nx;
            r.y = ny;
        });
        let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
        assert!(out.contains("dlg_text Phu thuyền: Muốn đi thuyền đến đâu vậy?\n"), "{out}");
        assert!(out.contains("dlg_opt 0 Đi thuyền\n") && out.contains("dlg_opt 1 Không đi\n"), "{out}");
        assert!(out.ends_with("ok talk\n"), "{out}");
        let out = run_no_han(&world, &mut s, "choose 1", strict);
        assert!(out.contains("dlg_text Phu thuyền: Không có bạc thì chẳng đi đâu được!\n"), "{out}");
        assert!(out.ends_with("ok choose\n") && !out.contains("warp "), "{out}");
        with_role(&world, "cityboat", |r| assert_eq!((r.world, r.x, r.y, r.stats.cash), (20, nx, ny, 1234)));
    }

    #[test]
    fn city_blacksmith_and_coachman_of_bianjing_talk_with_ported_scripts_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[37]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;
        let smith = r"\script\中原北区\汴京\汴京\npc\汴京_铁匠2对话.lua";
        let (id, nx, ny) = npc_by_script_in(&world, 37, smith);
        let mut s = enter_with(&world, "citysmith", 0, 0);
        with_role(&world, "citysmith", |r| {
            r.stats.cash = 4321;
            r.world = 37;
            r.x = nx;
            r.y = ny;
        });
        let before = with_role(&world, "citysmith", |r| (r.world, r.x, r.y, r.stats.cash, r.stats.tasks.clone(), r.stats.bag.len()));
        let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
        assert!(out.contains("dlg_text Đại hạ giá đây vào xem nhanh nào!\n"), "{out}");
        assert!(out.contains("dlg_opt 0 Giao dịch\n") && out.contains("dlg_opt 1 Nhân tiện ghé qua thôi\n"), "{out}");
        assert!(out.ends_with("ok talk\n"), "{out}");
        let out = command("choose 1", &mut s, &world);
        assert!(out.contains("dlg_close\n") && out.ends_with("ok choose\n") && !out.contains("fail"), "{out}");
        with_role(&world, "citysmith", |r| assert_eq!(r.active_sale, None));
        command(&format!("talk {id}"), &mut s, &world);
        let out = command("choose 0", &mut s, &world);
        assert!(out.ends_with("ok choose\n") && !out.contains("fail"), "{out}");
        assert!(out.contains("shop 7 20\n"), "{out}");
        with_role(&world, "citysmith", |r| {
            assert_eq!(r.active_sale, Some(7));
            assert_eq!((r.world, r.x, r.y, r.stats.cash, r.stats.tasks.clone(), r.stats.bag.len()), before);
        });

        let coach = r"\script\中原北区\汴京\汴京\npc\汴京_驿站车夫对话.lua";
        let (cid, cx, cy) = world
            .npcs
            .lock()
            .expect("npcs")
            .iter()
            .find(|n| n.world == 37 && n.kind == 3 && n.script == coach)
            .map(|n| (n.id, n.x, n.y))
            .expect("Bianjing coachman instance");
        with_role(&world, "citysmith", |r| {
            r.x = cx;
            r.y = cy;
        });
        let out = run_no_han(&world, &mut s, &format!("talk {cid}"), strict);
        assert!(out.contains("dlg_text Muốn ngồi xe đi đâu? \n"), "{out}");
        assert!(out.contains("dlg_opt 3 Không cần đâu\n"), "{out}");
        let out = run_no_han(&world, &mut s, "choose 3", strict);
        assert!(out.contains("dlg_text Có tiền thì hãy quay lại nhé! \n"), "{out}");
        assert!(out.ends_with("ok choose\n") && !out.contains("warp "), "{out}");
        with_role(&world, "citysmith", |r| assert_eq!((r.world, r.x, r.y, r.stats.cash), (37, cx, cy, 4321)));
    }

    #[test]
    fn city_xiangyang_boatman_speaks_vietnamese_options_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[78]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;
        let boat = r"\script\中原南区\襄阳\襄阳\npc\襄阳_码头船夫1对话.lua";
        let (id, nx, ny) = npc_by_script_in(&world, 78, boat);
        let mut s = enter_with(&world, "xiangyangboat", 0, 0);
        with_role(&world, "xiangyangboat", |r| {
            r.stats.cash = 0;
            r.world = 78;
            r.x = nx;
            r.y = ny;
        });
        let before = with_role(&world, "xiangyangboat", |r| {
            (r.world, r.x, r.y, r.stats.cash, r.stats.tasks.clone(), r.stats.bag.len())
        });
        let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
        assert!(
            out.contains("dlg_text Thuyền phu: Bọn thuyền công chúng ta bao đời chèo thuyền trên Trường Giang, đừng thấy thuyền ta nhỏ mà coi thường, chở bốn năm người không thành vấn đề!\n"),
            "{out}"
        );
        assert!(out.contains("dlg_opt 0 Đi thuyền\n"), "{out}");
        assert!(out.contains("dlg_opt 1 Không đi\n"), "{out}");
        assert!(out.ends_with("ok talk\n"), "{out}");
        let out = run_no_han(&world, &mut s, "choose 1", strict);
        assert!(
            out.contains("dlg_text Thuyền phu: Không có tiền đi thuyền thì ngươi đi đường bộ vậy!\n"),
            "{out}"
        );
        assert!(out.ends_with("ok choose\n") && !out.contains("warp "), "{out}");
        with_role(&world, "xiangyangboat", |r| {
            assert_eq!(
                (r.world, r.x, r.y, r.stats.cash, r.stats.tasks.clone(), r.stats.bag.len()),
                before
            );
        });
    }

    #[test]
    fn hub_chengdu_blacksmith_talks_with_ported_script_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[11]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;
        let smith = r"\script\西南北区\成都\成都\职能npc\西南北区-成都府--铁匠铺老板对话.lua";
        let (id, nx, ny) = npc_by_script_in(&world, 11, smith);
        let mut s = enter_with(&world, "hubchengdu", 0, 0);
        with_role(&world, "hubchengdu", |r| {
            r.stats.cash = 4321;
            r.world = 11;
            r.x = nx;
            r.y = ny;
        });
        let before = with_role(&world, "hubchengdu", |r| (r.world, r.x, r.y, r.stats.cash, r.stats.tasks.clone(), r.stats.bag.len()));
        let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
        assert!(out.contains("Có hứng thú đến ta làm đồ đệ không? Có chỗ ăn chỗ ở đàng hoàng!"), "{out}");
        assert!(out.contains("dlg_opt 0 Giao dịch\n") && out.contains("dlg_opt 1 Nhân tiện ghé qua thôi\n"), "{out}");
        assert!(out.ends_with("ok talk\n"), "{out}");
        let out = command("choose 1", &mut s, &world);
        assert!(out.contains("dlg_close\n") && out.ends_with("ok choose\n") && !out.contains("fail"), "{out}");
        with_role(&world, "hubchengdu", |r| {
            assert_eq!(r.active_sale, None);
            assert_eq!((r.world, r.x, r.y, r.stats.cash, r.stats.tasks.clone(), r.stats.bag.len()), before);
        });
        command(&format!("talk {id}"), &mut s, &world);
        let out = command("choose 0", &mut s, &world);
        assert!(out.ends_with("ok choose\n") && !out.contains("fail"), "{out}");
        assert!(out.contains("shop 13 "), "{out}");
        with_role(&world, "hubchengdu", |r| {
            assert_eq!(r.active_sale, Some(13));
            assert_eq!((r.world, r.x, r.y, r.stats.cash, r.stats.tasks.clone(), r.stats.bag.len()), before);
        });
    }

    #[test]
    fn hub_tangmen_weapon_seller_talks_with_ported_script_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[25]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;
        let seller = r"\script\西南北区\唐门\唐门\npc\唐门_卖兵器的对话.lua";
        let (id, nx, ny) = npc_by_script_in(&world, 25, seller);
        let mut s = enter_with(&world, "hubtangmen", 0, 0);
        with_role(&world, "hubtangmen", |r| {
            r.stats.cash = 1234;
            r.stats.faction = "唐门".to_string();
            r.world = 25;
            r.x = nx;
            r.y = ny;
        });
        let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
        assert!(out.contains("Những binh khí này đều do 'Phòng ám khí' và 'Phòng hỏa khí' bổn môn ta chế tạo, không ở nơi nào có!"), "{out}");
        assert!(out.contains("dlg_opt 0 Giao dịch\n") && out.contains("dlg_opt 1 Không giao dịch\n"), "{out}");
        assert!(out.ends_with("ok talk\n"), "{out}");
        let out = run_no_han(&world, &mut s, "choose 1", strict);
        assert!(out.ends_with("ok choose\n") && !out.contains("fail") && !out.contains("warp ") && !out.contains("shop "), "{out}");
        with_role(&world, "hubtangmen", |r| {
            assert_eq!(r.active_sale, None);
            assert_eq!((r.world, r.x, r.y, r.stats.cash), (25, nx, ny, 1234));
        });
        command(&format!("talk {id}"), &mut s, &world);
        let out = command("choose 0", &mut s, &world);
        assert!(out.ends_with("ok choose\n") && !out.contains("fail"), "{out}");
        assert!(out.contains("shop 54 "), "{out}");
        with_role(&world, "hubtangmen", |r| {
            assert_eq!(r.active_sale, Some(54));
            assert_eq!((r.world, r.x, r.y, r.stats.cash), (25, nx, ny, 1234));
        });
    }

    #[test]
    fn t2_sects_shaolin_skill_elder_talks_and_declines_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[103]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;
        let elder = r"\script\中原北区\少林派\少林派\npc\路人_玄觉.lua";
        let (id, nx, ny) = npc_by_script_in(&world, 103, elder);
        let mut s = enter_with(&world, "sectsl", 0, 0);
        with_role(&world, "sectsl", |r| {
            r.stats.series = 0;
            r.stats.faction = "少林派".to_string();
            r.stats.level = 30;
            r.stats.tasks.insert(7, 30 * 256);
            r.stats.cash = 4321;
            r.world = 103;
            r.x = nx;
            r.y = ny;
        });
        let before = with_role(&world, "sectsl", |r| {
            (r.world, r.x, r.y, r.stats.cash, r.stats.faction.clone(), r.stats.tasks.clone(), r.stats.bag.len())
        });
        let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
        assert!(out.contains("dlg_text Vừa lúc nãy có vị tăng nhân lại báo cáo, nói rằng phát hiện một số người lạ mặt đang có hành vi bí ẩn trong Thiết Tháp, ngươi đồng ý đến đó xem thử không?\n"), "{out}");
        assert!(out.contains("dlg_opt 0 Đồng ý!\n") && out.contains("dlg_opt 1 Ta còn có việc khác.\n"), "{out}");
        assert!(out.ends_with("ok talk\n"), "{out}");
        let out = run_no_han(&world, &mut s, "choose 1", strict);
        assert!(out.ends_with("ok choose\n") && !out.contains("fail") && !out.contains("warp ") && !out.contains("shop "), "{out}");
        with_role(&world, "sectsl", |r| {
            assert_eq!(
                (r.world, r.x, r.y, r.stats.cash, r.stats.faction.clone(), r.stats.tasks.clone(), r.stats.bag.len()),
                before
            );
        });
    }

    #[test]
    fn t2_sects_cuiyan_medicine_seller_talks_and_opens_shop_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[154]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;
        let seller = r"\script\西南南区\翠烟门\翠烟门\npc\翠烟卖药品.lua";
        let (id, nx, ny) = npc_by_script_in(&world, 154, seller);
        let mut s = enter_with(&world, "sectcy", 2, 1);
        with_role(&world, "sectcy", |r| {
            r.stats.faction = "翠烟门".to_string();
            r.stats.cash = 1234;
            r.world = 154;
            r.x = nx;
            r.y = ny;
        });
        let before = with_role(&world, "sectcy", |r| {
            (r.world, r.x, r.y, r.stats.cash, r.stats.faction.clone(), r.stats.tasks.clone(), r.stats.bag.len())
        });
        let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
        assert!(out.contains("dlg_text Trang bị càng nhiều dược liệu quý thì càng có ích\n"), "{out}");
        assert!(out.contains("dlg_opt 0 Giao dịch\n") && out.contains("dlg_opt 1 Không giao dịch\n"), "{out}");
        assert!(out.ends_with("ok talk\n"), "{out}");
        let out = run_no_han(&world, &mut s, "choose 1", strict);
        assert!(out.ends_with("ok choose\n") && !out.contains("fail") && !out.contains("warp ") && !out.contains("shop "), "{out}");
        with_role(&world, "sectcy", |r| {
            assert_eq!(r.active_sale, None);
            assert_eq!(
                (r.world, r.x, r.y, r.stats.cash, r.stats.faction.clone(), r.stats.tasks.clone(), r.stats.bag.len()),
                before
            );
        });
        command(&format!("talk {id}"), &mut s, &world);
        let out = command("choose 0", &mut s, &world);
        assert!(out.ends_with("ok choose\n") && !out.contains("fail"), "{out}");
        assert!(out.contains("shop 68 "), "{out}");
        assert!(!world.item_catalog.shop_goods(68).is_empty(), "Sale(68) goods from buysell/goods.txt");
        with_role(&world, "sectcy", |r| {
            assert_eq!(r.active_sale, Some(68));
            assert_eq!(
                (r.world, r.x, r.y, r.stats.cash, r.stats.faction.clone(), r.stats.tasks.clone(), r.stats.bag.len()),
                before
            );
        });
    }

    #[test]
    fn t2_rest_tianwang_weapon_seller_talks_and_opens_shop_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[59]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;
        let seller = r"\script\两湖区\天王帮\天王帮\npc\天王帮_卖兵器的对话.lua";
        let (id, nx, ny) = npc_by_script_in(&world, 59, seller);
        let mut s = enter_with(&world, "resttw", 0, 0);
        with_role(&world, "resttw", |r| {
            r.stats.faction = "天王帮".to_string();
            r.stats.cash = 1234;
            r.world = 59;
            r.x = nx;
            r.y = ny;
        });
        let before = with_role(&world, "resttw", |r| {
            (r.world, r.x, r.y, r.stats.cash, r.stats.faction.clone(), r.stats.tasks.clone(), r.stats.bag.len())
        });
        let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
        assert!(out.contains("dlg_text Xem binh khí Thiên Vương bang do chúng ta tự chế tạo đây!\n"), "{out}");
        assert!(out.contains("dlg_opt 0 Giao dịch\n") && out.contains("dlg_opt 1 Không giao dịch\n"), "{out}");
        assert!(out.ends_with("ok talk\n"), "{out}");
        let out = run_no_han(&world, &mut s, "choose 1", strict);
        assert!(out.ends_with("ok choose\n") && !out.contains("fail") && !out.contains("warp ") && !out.contains("shop "), "{out}");
        with_role(&world, "resttw", |r| {
            assert_eq!(r.active_sale, None);
            assert_eq!(
                (r.world, r.x, r.y, r.stats.cash, r.stats.faction.clone(), r.stats.tasks.clone(), r.stats.bag.len()),
                before
            );
        });
        command(&format!("talk {id}"), &mut s, &world);
        let out = command("choose 0", &mut s, &world);
        assert!(out.ends_with("ok choose\n") && !out.contains("fail"), "{out}");
        assert!(out.contains("shop 57 "), "{out}");
        assert!(!world.item_catalog.shop_goods(57).is_empty(), "Sale(57) goods from buysell/goods.txt");
        with_role(&world, "resttw", |r| {
            assert_eq!(r.active_sale, Some(57));
            assert_eq!(
                (r.world, r.x, r.y, r.stats.cash, r.stats.faction.clone(), r.stats.tasks.clone(), r.stats.bag.len()),
                before
            );
        });
    }

    #[test]
    fn t2_rest_wudang_medicine_seller_talks_and_opens_shop_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[81]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;
        let seller = r"\script\中原南区\武当派\武当派\npc\武当派_卖药的对话.lua";
        let (id, nx, ny) = npc_by_script_in(&world, 81, seller);
        let mut s = enter_with(&world, "restwd", 4, 0);
        with_role(&world, "restwd", |r| {
            r.stats.faction = "武当派".to_string();
            r.stats.cash = 4321;
            r.world = 81;
            r.x = nx;
            r.y = ny;
        });
        let before = with_role(&world, "restwd", |r| {
            (r.world, r.x, r.y, r.stats.cash, r.stats.faction.clone(), r.stats.tasks.clone(), r.stats.bag.len())
        });
        let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
        assert!(out.contains("dlg_text Các lọai thuốc này đều dùng thảo dược sinh trưởng trên Võ Đang sơn chế thành, có thể cầm máu chữa thương, lại có thể tăng cường sức khỏe.\n"), "{out}");
        assert!(out.contains("dlg_opt 0 Giao dịch\n") && out.contains("dlg_opt 1 Không giao dịch\n"), "{out}");
        assert!(out.ends_with("ok talk\n"), "{out}");
        let out = run_no_han(&world, &mut s, "choose 1", strict);
        assert!(out.ends_with("ok choose\n") && !out.contains("fail") && !out.contains("warp ") && !out.contains("shop "), "{out}");
        with_role(&world, "restwd", |r| {
            assert_eq!(r.active_sale, None);
            assert_eq!(
                (r.world, r.x, r.y, r.stats.cash, r.stats.faction.clone(), r.stats.tasks.clone(), r.stats.bag.len()),
                before
            );
        });
        command(&format!("talk {id}"), &mut s, &world);
        let out = command("choose 0", &mut s, &world);
        assert!(out.ends_with("ok choose\n") && !out.contains("fail"), "{out}");
        assert!(out.contains("shop 65 "), "{out}");
        assert!(!world.item_catalog.shop_goods(65).is_empty(), "Sale(65) goods from buysell/goods.txt");
        with_role(&world, "restwd", |r| {
            assert_eq!(r.active_sale, Some(65));
            assert_eq!(
                (r.world, r.x, r.y, r.stats.cash, r.stats.faction.clone(), r.stats.tasks.clone(), r.stats.bag.len()),
                before
            );
        });
    }

    #[test]
    fn t2_allworlds_songjin_medic_talks_and_declines_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[44]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;
        let medic = r"\script\missions\宋金战场PK战\宋军军医.lua";
        let (id, nx, ny) = npc_by_script_in(&world, 44, medic);
        let mut s = enter_with(&world, "allwmedic", 0, 0);
        with_role(&world, "allwmedic", |r| {
            r.stats.cur_camp = 1;
            r.stats.cash = 1234;
            r.world = 44;
            r.x = nx;
            r.y = ny;
        });
        let before = with_role(&world, "allwmedic", |r| {
            (r.world, r.x, r.y, r.stats.cash, r.stats.cur_camp, r.stats.tasks.clone(), r.stats.bag.len())
        });
        let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
        assert!(out.contains("dlg_text Tráng sĩ nên mua ít thương dược phòng thân! Chiến trường sinh tử khó lường!\n"), "{out}");
        assert!(out.contains("dlg_opt 0 Mua thuốc\n") && out.contains("dlg_opt 1 Không mua\n"), "{out}");
        assert!(out.ends_with("ok talk\n"), "{out}");
        let out = run_no_han(&world, &mut s, "choose 1", strict);
        assert!(out.ends_with("ok choose\n") && !out.contains("fail") && !out.contains("warp ") && !out.contains("shop "), "{out}");
        with_role(&world, "allwmedic", |r| {
            assert_eq!(r.active_sale, None);
            assert_eq!(
                (r.world, r.x, r.y, r.stats.cash, r.stats.cur_camp, r.stats.tasks.clone(), r.stats.bag.len()),
                before
            );
        });
        command(&format!("talk {id}"), &mut s, &world);
        let out = command("choose 0", &mut s, &world);
        assert!(out.ends_with("ok choose\n") && !out.contains("fail"), "{out}");
        assert!(out.contains("shop 53 "), "{out}");
        assert!(!world.item_catalog.shop_goods(53).is_empty(), "Sale(53) goods from buysell/goods.txt");
        with_role(&world, "allwmedic", |r| {
            assert_eq!(r.active_sale, Some(53));
            assert_eq!(
                (r.world, r.x, r.y, r.stats.cash, r.stats.cur_camp, r.stats.tasks.clone(), r.stats.bag.len()),
                before
            );
        });
    }

    #[test]
    fn baling_recruit_then_cai_bang_home_trainer_teaches_the_rest_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[53, 115]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;
        let (rid, rx, ry) = npc_by_script_in(&world, 53, &baling_npc_script("巴陵_职能_丐帮弟子.lua"));
        let mut s = enter_with(&world, "chain", 3, 0);
        with_role(&world, "chain", |r| {
            r.stats.level = 10;
            r.world = 53;
            r.x = rx;
            r.y = ry;
        });
        let mut all = run_no_han(&world, &mut s, &format!("talk {rid}"), strict);
        for _ in 0..8 {
            if with_role(&world, "chain", |r| !r.stats.faction.is_empty()) {
                break;
            }
            all.push_str(&run_no_han(&world, &mut s, "choose 0", strict));
        }
        assert!(all.lines().any(|l| l == "warp 115 48032 117504"), "{all}");
        assert_eq!(learned_ids(&world, "chain"), vec![119, 122]);

        let (tid, tx, ty) = npc_by_script_in(&world, 115, r"\script\中原南区\丐帮\丐帮\npc\路人_何人我.lua");
        with_role(&world, "chain", |r| {
            assert_eq!(r.world, 115);
            r.x = tx;
            r.y = ty;
        });
        let out = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert_eq!(out.matches("Học được kỹ năng").count(), 4, "{out}");
        assert_eq!(learned_ids(&world, "chain"), vec![115, 116, 117, 118, 119, 122]);
        with_role(&world, "chain", |r| r.stats.level = 20);
        run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert_eq!(learned_ids(&world, "chain"), vec![115, 116, 117, 118, 119, 120, 121, 122]);
        let saved = world.store.load_character(1).expect("load").expect("row");
        assert_eq!((saved.world, saved.faction.as_str()), (115, "丐帮"));
    }

    #[test]
    fn baling_recruit_then_cai_bang_home_trainer_teaches_req_30_skills_at_lv30_and_survives_relog() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[53, 115]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;
        let (rid, rx, ry) = npc_by_script_in(&world, 53, &baling_npc_script("巴陵_职能_丐帮弟子.lua"));
        let mut s = enter_with(&world, "chain", 3, 0);
        with_role(&world, "chain", |r| {
            r.stats.level = 10;
            r.world = 53;
            r.x = rx;
            r.y = ry;
        });
        let mut all = run_no_han(&world, &mut s, &format!("talk {rid}"), strict);
        for _ in 0..8 {
            if with_role(&world, "chain", |r| !r.stats.faction.is_empty()) {
                break;
            }
            all.push_str(&run_no_han(&world, &mut s, "choose 0", strict));
        }
        assert!(all.lines().any(|l| l == "warp 115 48032 117504"), "{all}");
        assert_eq!(learned_ids(&world, "chain"), vec![119, 122]);

        let (tid, tx, ty) = npc_by_script_in(&world, 115, r"\script\中原南区\丐帮\丐帮\npc\路人_何人我.lua");
        with_role(&world, "chain", |r| {
            assert_eq!(r.world, 115);
            r.x = tx;
            r.y = ty;
            r.stats.level = 29;
        });
        let out = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert_eq!(out.matches("Học được kỹ năng Cái Bang: ").count(), 6, "{out}");
        let at29 = vec![115, 116, 117, 118, 119, 120, 121, 122];
        assert_eq!(learned_ids(&world, "chain"), at29);

        with_role(&world, "chain", |r| r.stats.level = 30);
        let out = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert!(out.contains("dlg_text Hà Nhân Ngã:"), "{out}");
        assert_eq!(out.matches("Học được kỹ năng Cái Bang: ").count(), 2, "{out}");
        let at30 = vec![115, 116, 117, 118, 119, 120, 121, 122, 123, 124];
        assert_eq!(learned_ids(&world, "chain"), at30);
        let again = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert!(!again.contains("Học được kỹ năng"), "{again}");
        assert_eq!(learned_ids(&world, "chain"), at30);

        let saved = world.store.load_character(1).expect("load").expect("row");
        assert_eq!((saved.world, saved.faction.as_str()), (115, "丐帮"));
        let mut saved_ids: Vec<u16> = saved.skills.iter().map(|k| k.id).filter(|id| !crate::player::CharacterStats::is_basic_attack(*id)).collect();
        saved_ids.sort_unstable();
        assert_eq!(saved_ids, at30);

        assert_eq!(command("logout", &mut s, &world), "ok logout\n");
        let mut s = relog(&world, "chain", "Cchain");
        assert_eq!(learned_ids(&world, "chain"), at30, "skills persisted across relog");
        with_role(&world, "chain", |r| assert_eq!((r.world, r.stats.level, r.stats.faction.as_str()), (115, 30, "丐帮")));
        let after = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert!(!after.contains("Học được kỹ năng"), "{after}");
        assert_eq!(learned_ids(&world, "chain"), at30, "relog + talk does not duplicate");
    }

    #[test]
    fn baling_recruit_then_cai_bang_home_trainer_teaches_req_40_skills_at_lv40_and_survives_relog() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[53, 115]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;
        let (rid, rx, ry) = npc_by_script_in(&world, 53, &baling_npc_script("巴陵_职能_丐帮弟子.lua"));
        let mut s = enter_with(&world, "chain", 3, 0);
        with_role(&world, "chain", |r| {
            r.stats.level = 10;
            r.world = 53;
            r.x = rx;
            r.y = ry;
        });
        let mut all = run_no_han(&world, &mut s, &format!("talk {rid}"), strict);
        for _ in 0..8 {
            if with_role(&world, "chain", |r| !r.stats.faction.is_empty()) {
                break;
            }
            all.push_str(&run_no_han(&world, &mut s, "choose 0", strict));
        }
        assert!(all.lines().any(|l| l == "warp 115 48032 117504"), "{all}");
        assert_eq!(learned_ids(&world, "chain"), vec![119, 122]);

        let (tid, tx, ty) = npc_by_script_in(&world, 115, r"\script\中原南区\丐帮\丐帮\npc\路人_何人我.lua");
        with_role(&world, "chain", |r| {
            assert_eq!(r.world, 115);
            r.x = tx;
            r.y = ty;
            r.stats.level = 39;
        });
        let out = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert_eq!(out.matches("Học được kỹ năng Cái Bang: ").count(), 8, "{out}");
        let at39: Vec<u16> = (115..=124).collect();
        assert_eq!(learned_ids(&world, "chain"), at39);

        with_role(&world, "chain", |r| r.stats.level = 40);
        let out = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert!(out.contains("dlg_text Hà Nhân Ngã:"), "{out}");
        assert_eq!(out.matches("Học được kỹ năng Cái Bang: ").count(), 3, "{out}");
        let at40: Vec<u16> = (115..=127).collect();
        assert_eq!(learned_ids(&world, "chain"), at40);
        let again = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert!(!again.contains("Học được kỹ năng"), "{again}");
        assert_eq!(learned_ids(&world, "chain"), at40);

        let saved = world.store.load_character(1).expect("load").expect("row");
        assert_eq!((saved.world, saved.faction.as_str()), (115, "丐帮"));
        let mut saved_ids: Vec<u16> = saved.skills.iter().map(|k| k.id).filter(|id| !crate::player::CharacterStats::is_basic_attack(*id)).collect();
        saved_ids.sort_unstable();
        assert_eq!(saved_ids, at40);

        assert_eq!(command("logout", &mut s, &world), "ok logout\n");
        let mut s = relog(&world, "chain", "Cchain");
        assert_eq!(learned_ids(&world, "chain"), at40, "skills persisted across relog");
        with_role(&world, "chain", |r| assert_eq!((r.world, r.stats.level, r.stats.faction.as_str()), (115, 40, "丐帮")));
        let after = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert!(!after.contains("Học được kỹ năng"), "{after}");
        assert_eq!(learned_ids(&world, "chain"), at40, "relog + talk does not duplicate");
    }

    #[test]
    fn baling_recruit_then_cai_bang_home_trainer_teaches_req_50_skills_at_lv50_and_survives_relog() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[53, 115]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;
        let (rid, rx, ry) = npc_by_script_in(&world, 53, &baling_npc_script("巴陵_职能_丐帮弟子.lua"));
        let mut s = enter_with(&world, "chain", 3, 0);
        with_role(&world, "chain", |r| {
            r.stats.level = 10;
            r.world = 53;
            r.x = rx;
            r.y = ry;
        });
        let mut all = run_no_han(&world, &mut s, &format!("talk {rid}"), strict);
        for _ in 0..8 {
            if with_role(&world, "chain", |r| !r.stats.faction.is_empty()) {
                break;
            }
            all.push_str(&run_no_han(&world, &mut s, "choose 0", strict));
        }
        assert!(all.lines().any(|l| l == "warp 115 48032 117504"), "{all}");
        assert_eq!(learned_ids(&world, "chain"), vec![119, 122]);

        let (tid, tx, ty) = npc_by_script_in(&world, 115, r"\script\中原南区\丐帮\丐帮\npc\路人_何人我.lua");
        with_role(&world, "chain", |r| {
            assert_eq!(r.world, 115);
            r.x = tx;
            r.y = ty;
            r.stats.level = 49;
        });
        let out = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert_eq!(out.matches("Học được kỹ năng Cái Bang: ").count(), 11, "{out}");
        let at49: Vec<u16> = (115..=127).collect();
        assert_eq!(learned_ids(&world, "chain"), at49);

        with_role(&world, "chain", |r| r.stats.level = 50);
        let out = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert!(out.contains("dlg_text Hà Nhân Ngã:"), "{out}");
        assert_eq!(out.matches("Học được kỹ năng Cái Bang: ").count(), 2, "{out}");
        assert!(out.contains("Học được kỹ năng Cái Bang: Hóa Hiểm Vi Di"), "{out}");
        assert!(out.contains("Học được kỹ năng Cái Bang: Túy Điệp Cuồng Vũ"), "{out}");
        let at50: Vec<u16> = (115..=127).chain([129, 130]).collect();
        assert_eq!(learned_ids(&world, "chain"), at50);
        let again = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert!(!again.contains("Học được kỹ năng"), "{again}");
        assert_eq!(learned_ids(&world, "chain"), at50);

        let saved = world.store.load_character(1).expect("load").expect("row");
        assert_eq!((saved.world, saved.faction.as_str()), (115, "丐帮"));
        let mut saved_ids: Vec<u16> = saved.skills.iter().map(|k| k.id).filter(|id| !crate::player::CharacterStats::is_basic_attack(*id)).collect();
        saved_ids.sort_unstable();
        assert_eq!(saved_ids, at50);

        assert_eq!(command("logout", &mut s, &world), "ok logout\n");
        let mut s = relog(&world, "chain", "Cchain");
        assert_eq!(learned_ids(&world, "chain"), at50, "skills persisted across relog");
        with_role(&world, "chain", |r| assert_eq!((r.world, r.stats.level, r.stats.faction.as_str()), (115, 50, "丐帮")));
        let after = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert!(!after.contains("Học được kỹ năng"), "{after}");
        assert_eq!(learned_ids(&world, "chain"), at50, "relog + talk does not duplicate");
    }

    #[test]
    fn baling_recruit_then_cai_bang_home_trainer_teaches_req_60_skills_at_lv60_and_survives_relog() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[53, 115]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;
        let (rid, rx, ry) = npc_by_script_in(&world, 53, &baling_npc_script("巴陵_职能_丐帮弟子.lua"));
        let mut s = enter_with(&world, "chain", 3, 0);
        with_role(&world, "chain", |r| {
            r.stats.level = 10;
            r.world = 53;
            r.x = rx;
            r.y = ry;
        });
        let mut all = run_no_han(&world, &mut s, &format!("talk {rid}"), strict);
        for _ in 0..8 {
            if with_role(&world, "chain", |r| !r.stats.faction.is_empty()) {
                break;
            }
            all.push_str(&run_no_han(&world, &mut s, "choose 0", strict));
        }
        assert!(all.lines().any(|l| l == "warp 115 48032 117504"), "{all}");
        assert_eq!(learned_ids(&world, "chain"), vec![119, 122]);

        let (tid, tx, ty) = npc_by_script_in(&world, 115, r"\script\中原南区\丐帮\丐帮\npc\路人_何人我.lua");
        with_role(&world, "chain", |r| {
            assert_eq!(r.world, 115);
            r.x = tx;
            r.y = ty;
            r.stats.level = 59;
        });
        let out = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert_eq!(out.matches("Học được kỹ năng Cái Bang: ").count(), 13, "{out}");
        let at59: Vec<u16> = (115..=127).chain([129, 130]).collect();
        assert_eq!(learned_ids(&world, "chain"), at59);
        assert!(!out.contains("Kháng Long Hữu Hối"), "{out}");

        with_role(&world, "chain", |r| r.stats.level = 60);
        let out = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert!(out.contains("dlg_text Hà Nhân Ngã:"), "{out}");
        assert_eq!(out.matches("Học được kỹ năng Cái Bang: ").count(), 1, "{out}");
        assert!(out.contains("Học được kỹ năng Cái Bang: Kháng Long Hữu Hối"), "{out}");
        let at60: Vec<u16> = (115..=130).collect();
        assert_eq!(learned_ids(&world, "chain"), at60);
        let again = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert!(!again.contains("Học được kỹ năng"), "{again}");
        assert_eq!(learned_ids(&world, "chain"), at60);

        let saved = world.store.load_character(1).expect("load").expect("row");
        assert_eq!((saved.world, saved.faction.as_str()), (115, "丐帮"));
        let mut saved_ids: Vec<u16> = saved.skills.iter().map(|k| k.id).filter(|id| !crate::player::CharacterStats::is_basic_attack(*id)).collect();
        saved_ids.sort_unstable();
        assert_eq!(saved_ids, at60);

        assert_eq!(command("logout", &mut s, &world), "ok logout\n");
        let mut s = relog(&world, "chain", "Cchain");
        assert_eq!(learned_ids(&world, "chain"), at60, "skills persisted across relog");
        with_role(&world, "chain", |r| assert_eq!((r.world, r.stats.level, r.stats.faction.as_str()), (115, 60, "丐帮")));
        let after = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert!(!after.contains("Học được kỹ năng"), "{after}");
        assert_eq!(learned_ids(&world, "chain"), at60, "relog + talk does not duplicate");
    }

    #[test]
    fn tier20_submap_trainers_teach_the_remaining_skills_by_level_over_protocol_with_real_map_npcs() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[109, 186, 16, 161]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;

        let cases: [(&str, &str, i32, u8, u8, &str, &str, Vec<u16>, Vec<u16>); 4] = [
            ("tsl", r"\script\中原北区\少林派\方丈禅室\npc\路人_方丈玄因.lua", 109, 0, 0, "少林派", "Phương Trượng Huyền Nhân:", vec![3, 4, 5, 6, 7, 8, 9], vec![3, 4, 5, 6, 7, 8, 9, 11, 12, 13]),
            ("twu", r"\script\江南区\五毒教\墨蛛寨\npc\路人_桑珠.lua", 186, 1, 0, "五毒教", "Tang Châu:", vec![60, 61, 62, 64], vec![60, 61, 62, 64, 66, 67]),
            ("tem", r"\script\西南北区\峨嵋派\前殿\npc\emnpc07\emnpc07.lua", 16, 2, 0, "峨嵋派", "Diệu Ẩn:", vec![77, 79, 81], vec![77, 79, 81, 83, 84]),
            ("tcy", r"\script\西南南区\翠烟门\主房\npc\路人_尹含烟.lua", 161, 2, 1, "翠烟门", "Doãn Hàm Yên:", vec![95, 96, 97, 100, 101], vec![95, 96, 97, 100, 101, 103, 104]),
        ];

        for (row, (acct, script, world_id, series, sex, faction, speaker, at10, at20)) in cases.into_iter().enumerate() {
            let (id, nx, ny) = npc_by_script_in(&world, world_id, script);
            let mut s = enter_with(&world, acct, series, sex);
            with_role(&world, acct, |r| {
                r.world = world_id;
                r.x = nx;
                r.y = ny;
                r.stats.faction = faction.to_string();
                r.stats.skill_points = 3;
                r.stats.level = 9;
            });
            let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
            assert!(out.contains(&format!("dlg_text {speaker}")), "{faction}: {out}");
            assert!(!out.contains("Học được kỹ năng"), "{faction}: {out}");
            assert!(learned_ids(&world, acct).is_empty(), "{faction}: below every ReqLevel");

            with_role(&world, acct, |r| r.stats.level = 10);
            let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
            assert_eq!(out.matches("Học được kỹ năng").count(), at10.len(), "{faction}: {out}");
            assert_eq!(learned_ids(&world, acct), at10, "{faction}: lv10");
            let out = command(&format!("addskill {}", at10[0]), &mut s, &world);
            assert!(out.contains(&format!("ok addskill {}", at10[0])), "{faction}: {out}");

            with_role(&world, acct, |r| r.stats.level = 19);
            let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
            assert!(!out.contains("Học được kỹ năng"), "{faction}: lv19 {out}");
            assert_eq!(learned_ids(&world, acct), at10, "{faction}: lv19");

            with_role(&world, acct, |r| r.stats.level = 20);
            let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
            assert_eq!(out.matches("Học được kỹ năng").count(), at20.len() - at10.len(), "{faction}: {out}");
            assert_eq!(learned_ids(&world, acct), at20, "{faction}: lv20");
            let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
            assert!(!out.contains("Học được kỹ năng"), "{faction}: repeat {out}");
            assert_eq!(learned_ids(&world, acct), at20, "{faction}: repeat keeps the set");
            let saved = world.store.load_character(row as i64 * 2 + 1).expect("load").expect("row");
            let mut saved_ids: Vec<u16> = saved.skills.iter().map(|k| k.id).filter(|id| !crate::player::CharacterStats::is_basic_attack(*id)).collect();
            saved_ids.sort_unstable();
            assert_eq!(saved_ids, at20, "{faction}: persisted skills");
            assert_eq!(saved.skills.iter().find(|k| k.id == at10[0]).map(|k| k.level), Some(1), "{faction}: spent point persisted");

            let out_acct = format!("{acct}o");
            let mut so = enter_with(&world, &out_acct, series, sex);
            with_role(&world, &out_acct, |r| {
                r.world = world_id;
                r.x = nx;
                r.y = ny;
                r.stats.level = 60;
                r.stats.faction = if faction == "少林派" { "唐门".to_string() } else { "少林派".to_string() };
            });
            let out = run_no_han(&world, &mut so, &format!("talk {id}"), strict);
            assert!(out.contains(&format!("dlg_text {speaker}")), "{faction} outsider: {out}");
            assert!(learned_ids(&world, &out_acct).is_empty(), "{faction}: other faction learns nothing");
            with_role(&world, &out_acct, |r| r.stats.faction.clear());
            run_no_han(&world, &mut so, &format!("talk {id}"), strict);
            assert!(learned_ids(&world, &out_acct).is_empty(), "{faction}: no faction learns nothing");

            with_role(&world, acct, |r| r.x = nx + 1000);
            assert_eq!(command(&format!("talk {id}"), &mut s, &world), "fail too_far\n");
        }
    }

    #[test]
    fn baling_recruit_then_shaolin_abbot_in_world_109_teaches_the_rest_and_survives_relog() {
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[53, 103, 109]);
        let strict: &dyn Fn(&str) -> bool = &|_| false;
        let (rid, rx, ry) = npc_by_script_in(&world, 53, &baling_npc_script("巴陵_职能_少林罗汉.lua"));
        let mut s = enter_with(&world, "chain", 0, 0);
        with_role(&world, "chain", |r| {
            r.stats.level = 20;
            r.world = 53;
            r.x = rx;
            r.y = ry;
        });
        let mut all = run_no_han(&world, &mut s, &format!("talk {rid}"), strict);
        for _ in 0..8 {
            if with_role(&world, "chain", |r| !r.stats.faction.is_empty()) {
                break;
            }
            all.push_str(&run_no_han(&world, &mut s, "choose 0", strict));
        }
        assert!(all.lines().any(|l| l.starts_with("warp 103 ")), "{all}");
        assert_eq!(with_role(&world, "chain", |r| r.stats.faction.clone()), "少林派");
        assert_eq!(learned_ids(&world, "chain"), vec![10, 14]);

        let (tid, tx, ty) = npc_by_script_in(&world, 109, r"\script\中原北区\少林派\方丈禅室\npc\路人_方丈玄因.lua");
        with_role(&world, "chain", |r| {
            assert_eq!(r.world, 103);
            r.world = 109;
            r.x = tx;
            r.y = ty;
        });
        let out = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert!(out.contains("dlg_text Phương Trượng Huyền Nhân:"), "{out}");
        assert_eq!(out.matches("Học được kỹ năng Thiếu Lâm: ").count(), 10, "{out}");
        let all_ids = vec![3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];
        assert_eq!(learned_ids(&world, "chain"), all_ids);
        let again = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert!(!again.contains("Học được kỹ năng"), "{again}");
        assert_eq!(learned_ids(&world, "chain"), all_ids);

        let saved = world.store.load_character(1).expect("load").expect("row");
        assert_eq!((saved.world, saved.faction.as_str()), (109, "少林派"));
        let mut saved_ids: Vec<u16> = saved.skills.iter().map(|k| k.id).filter(|id| !crate::player::CharacterStats::is_basic_attack(*id)).collect();
        saved_ids.sort_unstable();
        assert_eq!(saved_ids, all_ids);

        assert_eq!(command("logout", &mut s, &world), "ok logout\n");
        let mut s = relog(&world, "chain", "Cchain");
        assert_eq!(learned_ids(&world, "chain"), all_ids, "skills persisted across relog");
        with_role(&world, "chain", |r| assert_eq!((r.world, r.stats.faction.as_str()), (109, "少林派")));
        let after = run_no_han(&world, &mut s, &format!("talk {tid}"), strict);
        assert!(!after.contains("Học được kỹ năng"), "{after}");
        assert_eq!(learned_ids(&world, "chain"), all_ids, "relog + talk does not duplicate");
    }

    fn baling_npc_script(file: &str) -> String {
        format!(r"\script\两湖区\巴陵县\npc\{file}")
    }

    #[test]
    fn baling_main_route_dialogs_have_no_han_over_protocol() {
        let Some(world) = test_world() else { return };
        let ids: [(u32, &str); 17] = [
            (9301, "巴陵县武师.lua"),
            (9302, "巴陵县_唐门弟子对话.lua"),
            (9303, "巴陵县_铁匠对话.lua"),
            (9304, "巴陵县_驿站车夫对话.lua"),
            (9305, "巴陵县_路人4小渔对话.lua"),
            (9306, "巴陵县_天王帮众对话.lua"),
            (9307, "巴陵县_药店老板对话.lua"),
            (9308, "巴陵县_路人9阿芳对话.lua"),
            (9309, "巴陵县_路人10商人对话.lua"),
            (9310, "巴陵县_天忍教徒对话.lua"),
            (9311, "巴陵县_峨嵋弟子对话.lua"),
            (9312, "巴陵县_武当弟子对话.lua"),
            (9313, "巴陵_职能_少林罗汉.lua"),
            (9314, "巴陵_职能_五毒散人.lua"),
            (9315, "巴陵_职能_翠烟花使.lua"),
            (9316, "巴陵_职能_昆仑护法.lua"),
            (9317, "巴陵_职能_丐帮弟子.lua"),
        ];
        {
            let mut npcs = world.npcs.lock().expect("npcs");
            for (id, file) in ids {
                npcs.push(script_npc(id, &baling_npc_script(file)));
            }
        }
        let strict: &dyn Fn(&str) -> bool = &|_| false;
        let has = |out: &str, needle: &str| assert!(out.contains(needle), "missing {needle:?} in\n{out}");

        let mut s = enter_with(&world, "wsu", 1, 0);
        let out = run_no_han(&world, &mut s, "talk 9301", strict);
        has(&out, "dlg_text Võ Sư:");
        has(&out, "dlg_opt 0 Học\n");
        let out = run_no_han(&world, &mut s, "choose 0", strict);
        has(&out, "Gom đủ 50 lượng bạc");
        with_role(&world, "wsu", |r| r.stats.cash = 50);
        run_no_han(&world, &mut s, "talk 9301", strict);
        run_no_han(&world, &mut s, "choose 0", strict);
        with_role(&world, "wsu", |r| {
            assert_eq!(r.stats.tasks.get(&33), Some(&2));
            r.stats.task_temps.insert(28, 50);
        });
        run_no_han(&world, &mut s, "talk 9301", strict);
        with_role(&world, "wsu", |r| {
            assert_eq!(r.stats.tasks.get(&33), Some(&4));
            r.stats.task_temps.insert(29, 50);
        });
        run_no_han(&world, &mut s, "talk 9301", strict);
        with_role(&world, "wsu", |r| {
            assert_eq!(r.stats.tasks.get(&33), Some(&6));
            r.stats.task_temps.insert(30, 50);
        });
        let out = run_no_han(&world, &mut s, "talk 9301", strict);
        has(&out, "msg Chúc mừng ngươi đã học thành Khinh Công!\n");
        with_role(&world, "wsu", |r| {
            assert_eq!(r.stats.tasks.get(&33), Some(&10));
            assert_eq!(r.stats.have_magic(210), 1);
        });
        run_no_han(&world, &mut s, "talk 9301", strict);

        let factions = [
            "峨嵋派", "翠烟门", "唐门", "五毒教", "天王帮", "少林派", "武当派", "昆仑派", "天忍教", "丐帮",
        ];
        let mut s = enter_with(&world, "fac", 1, 0);
        for (id, speaker) in [
            (9302, "Đường Môn thị vệ:"),
            (9306, "Thiên Vương tướng lĩnh:"),
            (9310, "Thiên Nhẫn tử sĩ:"),
            (9311, "Nga Mi cẩm y ni:"),
            (9312, "Võ Đang đạo nhân:"),
            (9313, "Thiếu Lâm La Hán:"),
            (9314, "Ngũ Độc Tản Nhân:"),
            (9315, "Thúy Yên Hoa Sứ:"),
            (9316, "Côn Lôn Hộ Pháp:"),
            (9317, "Đệ tử 3 túi Cái Bang:"),
        ] {
            for faction in factions {
                with_role(&world, "fac", |r| r.stats.faction = faction.to_string());
                let out = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
                has(&out, &format!("dlg_text {speaker}"));
            }
        }

        for (acct, id, series, sex, faction, skill_msg, skills) in [
            ("jtm", 9302, 1u8, 0u8, "唐门", Some("msg Học được kỹ năng Đường Môn"), vec![43u16, 44, 45, 46]),
            ("jtr", 9310, 3, 0, "天忍教", None, vec![135]),
            ("jtw", 9306, 0, 0, "天王帮", None, vec![29, 30, 31]),
            ("jem", 9311, 2, 1, "峨嵋派", None, vec![80]),
            ("jwd", 9312, 4, 0, "武当派", None, vec![153]),
            ("jsl", 9313, 0, 0, "少林派", None, vec![10, 14]),
            ("jwu", 9314, 1, 0, "五毒教", None, vec![63, 65]),
            ("jcy", 9315, 2, 1, "翠烟门", None, vec![99, 102]),
            ("jkl", 9316, 4, 0, "昆仑派", None, vec![169, 179]),
            ("jgb", 9317, 3, 0, "丐帮", None, vec![119, 122]),
        ] {
            let mut s = enter_with(&world, acct, series, sex);
            with_role(&world, acct, |r| r.stats.level = 10);
            let mut all = run_no_han(&world, &mut s, &format!("talk {id}"), strict);
            for _ in 0..8 {
                if with_role(&world, acct, |r| !r.stats.faction.is_empty()) {
                    break;
                }
                all.push_str(&run_no_han(&world, &mut s, "choose 0", strict));
            }
            assert_eq!(with_role(&world, acct, |r| r.stats.faction.clone()), faction, "{all}");
            let mut learned = with_role(&world, acct, |r| {
                r.stats
                    .skills
                    .iter()
                    .map(|s| s.id)
                    .filter(|id| !crate::player::CharacterStats::is_basic_attack(*id))
                    .collect::<Vec<u16>>()
            });
            learned.sort_unstable();
            assert_eq!(learned, skills, "{faction}: {all}");
            if let Some(prefix) = skill_msg {
                has(&all, prefix);
                has(&all, "Phích Lịch Đạn");
            }
            if id >= 9313 {
                has(&all, "msg Hoan nghênh bạn");
            }
        }

        let mut s = enter_with(&world, "smith", 1, 0);
        let out = run_no_han(&world, &mut s, "talk 9303", strict);
        has(&out, "dlg_text Thợ rèn: Tiệm ta làm ăn đắt khách lắm");
        has(&out, "dlg_opt 0 Giao dịch\ndlg_opt 1 Không giao dịch\n");
        run_no_han(&world, &mut s, "choose 1", strict);
        run_no_han(&world, &mut s, "talk 9303", strict);
        run_no_han(&world, &mut s, "choose 0", strict);

        let mut s = enter_with(&world, "drv", 1, 0);
        let out = run_no_han(&world, &mut s, "talk 9304", strict);
        has(&out, "dlg_text Xa phu: Xin lỗi, tân thủ chưa đến cấp 10 không được đi xe rời thôn.");
        with_role(&world, "drv", |r| {
            r.stats.level = 10;
            r.stats.cash = 500;
        });
        let out = run_no_han(&world, &mut s, "talk 9304", strict);
        has(
            &out,
            "dlg_opt 0 Nơi đã đi qua\ndlg_opt 1 Thành đã đi qua\ndlg_opt 2 Đến Ngũ Đại Môn Phái\ndlg_opt 3 Nơi trở về\ndlg_opt 4 Không cần\n",
        );
        let out = run_no_han(&world, &mut s, "choose 2", strict);
        has(&out, "dlg_text Ngươi muốn đến môn phái nào?");
        has(
            &out,
            "dlg_opt 0 Võ Đang phái\ndlg_opt 1 Thiên Vương Bang\ndlg_opt 2 Nga Mi phái\ndlg_opt 3 Đường Môn\ndlg_opt 4 Thiên Nhẫn\ndlg_opt 5 Tạm thời chưa đi\n",
        );
        let out = run_no_han(&world, &mut s, "choose 3", strict);
        has(&out, "dlg_text Ngươi đã đến nơi\n");
        run_no_han(&world, &mut s, "talk 9304", strict);
        let out = run_no_han(&world, &mut s, "choose 1", strict);
        has(&out, "dlg_text Xin lựa chọn: ");
        has(
            &out,
            "dlg_opt 0 Nam Nhạc Trấn[100lượng]\ndlg_opt 1 Long Tuyền Thôn[300lượng]\n",
        );
        run_no_han(&world, &mut s, "talk 9304", strict);
        run_no_han(&world, &mut s, "choose 0", strict);
        run_no_han(&world, &mut s, "talk 9304", strict);
        let out = run_no_han(&world, &mut s, "choose 4", strict);
        has(&out, "dlg_text Xa phu: Có tiền rồi hãy quay lại đi xe.");

        let mut st = enter_with(&world, "drvs", 1, 0);
        with_role(&world, "drvs", |r| {
            r.stats.level = 10;
            r.stats.cash = 500;
        });
        run_no_han(&world, &mut st, "talk 9304", strict);
        run_no_han(&world, &mut st, "choose 1", strict);
        let out = run_no_han(&world, &mut st, "choose 0", strict);
        has(
            &out,
            "msg Ngồi vững nhé! Chúng ta lên đường thôi!Nam Nhạc Trấn\n",
        );

        for (idx, sex, expected) in [(0usize, 0u8, "Thảo Ngoa"), (1, 1, "Tú Ngoa")] {
            let acct = format!("xyu{idx}");
            let mut s = enter_with(&world, &acct, 1, sex);
            let out = run_no_han(&world, &mut s, "talk 9305", strict);
            has(&out, "dlg_text Tiểu Ngư: Hu hu… Hôm qua cha ta đi đánh cá");
            has(&out, "dlg_opt 0 Giúp một tay\ndlg_opt 1 Không giúp\n");
            let out = run_no_han(&world, &mut s, "choose 0", strict);
            has(&out, "dlg_text Tiểu Ngư: Ta nhớ trước đây nghe đại phu nói phải có Tỳ Bà Hoàn");
            let out = run_no_han(&world, &mut s, "talk 9305", strict);
            has(&out, "dlg_text Tiểu Ngư: Nhà Ngô thần y ở cạnh cổng nam huyện thành.");
            let out = run_no_han(&world, &mut s, "talk 9307", strict);
            has(&out, "dlg_text Ngô thần y: Ồ? Cha của Tiểu Ngư bệnh rồi sao?");
            let out = run_no_han(&world, &mut s, "talk 9306", strict);
            has(&out, "dlg_text Thiên Vương đệ tử: Tỳ Bà Hoàn à");
            has(&out, "msg Ngươi nhận được một viên Tỳ Bà Hoàn.\n");
            let out = run_no_han(&world, &mut s, "talk 9305", strict);
            has(&out, "dlg_text Tiểu Ngư: A! Đây chính là Tỳ Bà Hoàn sao?");
            has(&out, &format!("msg Bạn nhận được [{expected}].\n"));
            let token = expected.replace(' ', "_");
            assert!(
                out.lines().any(|l| l.starts_with("bag 0 ") && l.contains(&token)),
                "{out}"
            );
            with_role(&world, &acct, |r| assert_eq!(r.stats.tasks.get(&46), Some(&3)));
            run_no_han(&world, &mut s, "talk 9305", strict);
        }

        for (idx, sex, expected) in [(0usize, 0u8, "Bố Cân"), (1, 1, "Đồng Khôi")] {
            let acct = format!("afg{idx}");
            let mut s = enter_with(&world, &acct, 1, sex);
            with_role(&world, &acct, |r| r.stats.cash = 300);
            let out = run_no_han(&world, &mut s, "talk 9308", strict);
            has(&out, "dlg_opt 0 Giúp một tay\ndlg_opt 1 Không giúp\n");
            let out = run_no_han(&world, &mut s, "choose 0", strict);
            has(&out, "dlg_text A Phương: Những thương nhân đó ở trong huyện");
            let out = run_no_han(&world, &mut s, "talk 9309", strict);
            has(&out, "dlg_text Thẩm Cửu: Ngươi muốn sắm của hồi môn");
            has(&out, "dlg_opt 0 Mua\ndlg_opt 1 Không mua\n");
            let out = run_no_han(&world, &mut s, "choose 0", strict);
            has(&out, "dlg_text Thẩm Cửu: Hoa tai đã gói cho ngươi rồi");
            has(&out, "msg Ngươi nhận được một đôi hoa tai\n");
            let out = run_no_han(&world, &mut s, "talk 9308", strict);
            has(&out, "dlg_text A Phương: A! Đôi hoa tai này đẹp quá");
            has(&out, &format!("msg Bạn nhận được [{expected}].\n"));
            let token = expected.replace(' ', "_");
            assert!(
                out.lines().any(|l| l.starts_with("bag 0 ") && l.contains(&token)),
                "{out}"
            );
            with_role(&world, &acct, |r| assert_eq!(r.stats.tasks.get(&48), Some(&0)));
        }

        let filler_tpl = world
            .item_catalog
            .find_template(5, 0, 1)
            .expect("草鞋 catalog template");
        let fillers: Vec<_> = (0..BAG_CAPACITY)
            .map(|i| {
                world
                    .item_catalog
                    .make_shop_item(filler_tpl, 9001 + i as u32, 0)
                    .expect("filler item")
            })
            .collect();
        for (acct, sex, script_id, task, event_item, expected) in [
            ("xyufull", 1u8, 9305u32, 46i32, "枇杷丸", "Tú Ngoa"),
            ("afgfull", 0, 9308, 48, "耳环", "Bố Cân"),
        ] {
            let mut s = enter_with(&world, acct, 1, sex);
            let fill = fillers.clone();
            with_role(&world, acct, move |r| {
                r.stats.tasks.insert(task, 2);
                r.stats.event_items.insert(event_item.to_string(), 1);
                r.stats.bag = fill;
            });
            let out = run_no_han(&world, &mut s, &format!("talk {script_id}"), strict);
            has(
                &out,
                &format!("msg Hành trang đã đầy, không nhận được [{expected}].\n"),
            );
            with_role(&world, acct, |r| {
                assert_eq!(r.stats.bag.len(), BAG_CAPACITY);
            });
        }
        let mut s = enter_with(&world, "afg2", 1, 0);
        let out = run_no_han(&world, &mut s, "talk 9309", strict);
        has(&out, "dlg_text Thẩm Cửu: Ta từ Tứ Xuyên đến");
    }

    #[test]
    fn baling_town_gate_trap_message_is_vietnamese_over_protocol() {
        let Some(mut world) = test_world() else { return };
        let tid = 7_000_004u32;
        world
            .trap_scripts
            .insert(tid, r"\script\两湖区\巴陵县\trap\巴陵县to南岳镇.lua".to_string());
        world
            .traps
            .insert((53, 50464i32.div_euclid(32), 100864i32.div_euclid(32)), tid);
        let mut s = enter_with(&world, "gate", 1, 0);
        let out = run_no_han(&world, &mut s, "move 50464 100864", &|_| false);
        assert!(
            out.contains("msg Xin lỗi, tân thủ chưa đến cấp 10 không được rời thôn.\n"),
            "{out}"
        );
    }

    fn lua_string_literals(src: &str) -> Vec<(String, String)> {
        let chars: Vec<char> = src.chars().collect();
        let mut out: Vec<(String, String)> = Vec::new();
        let mut stack: Vec<String> = Vec::new();
        let mut ident = String::new();
        let mut after_lit = false;
        let mut concat = false;
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if c == '-' && chars.get(i + 1) == Some(&'-') {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            if c.is_whitespace() {
                i += 1;
                continue;
            }
            if c == '"' || c == '\'' {
                let mut lit = String::new();
                i += 1;
                while i < chars.len() && chars[i] != c {
                    if chars[i] == '\\' && i + 1 < chars.len() {
                        lit.push(chars[i]);
                        i += 1;
                    }
                    lit.push(chars[i]);
                    i += 1;
                }
                i += 1;
                if after_lit && concat {
                    out.last_mut().expect("previous literal").1.push_str(&lit);
                } else {
                    out.push((stack.last().cloned().unwrap_or_default(), lit));
                }
                after_lit = true;
                concat = false;
                ident.clear();
                continue;
            }
            if c == '.' && chars.get(i + 1) == Some(&'.') {
                concat = after_lit;
                i += 2;
                continue;
            }
            if c.is_ascii_alphabetic() || c == '_' {
                ident.clear();
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    ident.push(chars[i]);
                    i += 1;
                }
                after_lit = false;
                concat = false;
                continue;
            }
            if c == '(' {
                stack.push(std::mem::take(&mut ident));
            } else if c == ')' {
                stack.pop();
            }
            ident.clear();
            after_lit = false;
            concat = false;
            i += 1;
        }
        out
    }

    #[test]
    fn baling_script_display_literals_all_translate_without_han() {
        let Some(world) = test_world() else { return };
        let vi = &world.player_tables.vi;
        let script_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server/script");
        let mut files = Vec::new();
        for sub in ["npc", "Obj", "trap"] {
            let dir = script_dir.join("两湖区/巴陵县").join(sub);
            for entry in std::fs::read_dir(&dir).expect("script dir") {
                let path = entry.expect("entry").path();
                if path.extension().is_some_and(|e| e == "lua") {
                    files.push(path);
                }
            }
        }
        files.push(script_dir.join("Global/Station.lua"));
        assert!(files.len() > 40, "{}", files.len());

        let identifier_calls = ["if", "HaveItem", "DelItem", "AddEventItem", "SetFaction"];
        let mut checked = 0usize;
        let mut leaks = Vec::new();
        for path in files {
            let bytes = std::fs::read(&path).expect("script bytes");
            let text = jx_data::decode_gbk(&bytes);
            for (ctx, lit) in lua_string_literals(&text) {
                if !lit.chars().any(is_han) || identifier_calls.contains(&ctx.as_str()) {
                    continue;
                }
                checked += 1;
                let shown = match lit.split_once('/') {
                    Some((label, cb))
                        if !cb.is_empty() && cb.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') =>
                    {
                        match vi.get(&lit) {
                            Some(full) if full.split_once('/').map(|(_, c)| c) == Some(cb) => full.to_string(),
                            _ => vi.translate(label),
                        }
                    }
                    _ => vi.translate(&lit),
                };
                if shown.chars().any(is_han) {
                    leaks.push(format!("{} :: {lit}", path.display()));
                }
            }
        }
        assert!(checked > 230, "scanner found only {checked} display literals");
        assert!(leaks.is_empty(), "{} untranslated literals:\n{}", leaks.len(), leaks.join("\n"));
        for item in [
            "草鞋", "绣鞋", "布巾", "铜盔", "枇杷丸", "蓬莱春", "紫烟玉佩", "莲子", "耳环", "字画",
            "灵芝", "玄参", "何首乌",
        ] {
            let shown = vi.translate(item);
            assert!(!shown.chars().any(is_han), "reward item key missing for {item}: {shown}");
        }
    }

    #[test]
    fn dev_enabled_requires_exactly_one() {
        let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let prev = std::env::var_os("JX_DEV");
        std::env::remove_var("JX_DEV");
        assert!(!dev_enabled());
        for bad in ["0", "", "true", "11"] {
            std::env::set_var("JX_DEV", bad);
            assert!(!dev_enabled(), "{bad}");
        }
        std::env::set_var("JX_DEV", "1");
        assert!(dev_enabled());
        match prev {
            Some(v) => std::env::set_var("JX_DEV", v),
            None => std::env::remove_var("JX_DEV"),
        }
    }

    #[test]
    fn chat_broadcasts_to_same_world_peers_and_rejects_empty() {
        let Some(world) = test_world() else { return };
        let enter = |sess: &mut Session, acct: &str, pass: &str, char: &str| {
            assert_eq!(
                command(&format!("register {acct} {pass}"), sess, &world),
                "ok register\n"
            );
            assert_eq!(command(&format!("login {acct} {pass}"), sess, &world), "ok\n");
            let created = command(&format!("createchar {char}"), sess, &world);
            assert!(created.contains("ok createchar"), "{created}");
            let out = command(&format!("selectchar {char}"), sess, &world);
            assert!(out.starts_with("ok "), "{out}");
        };
        let mut sa = Session::default();
        enter(&mut sa, "chata", "pw", "ChatA");
        let mut sb = Session::default();
        enter(&mut sb, "chatb", "pw", "ChatB");

        assert_eq!(command("chat ", &mut sa, &world), "fail empty_chat\n");
        let out = command("chat hello world", &mut sa, &world);
        assert!(out.ends_with("ok chat\n"), "{out}");

        let bpos = {
            let accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get("chatb")
                .and_then(|a| a.role.as_ref())
                .expect("online role");
            (role.x, role.y)
        };
        let out = command(&format!("move {} {} stand", bpos.0, bpos.1), &mut sb, &world);
        assert!(out.contains("chat ChatA hello world\n"), "{out}");

        let mut sc = Session::default();
        enter(&mut sc, "chatc", "pw", "ChatC");
        let out = command("chat second message", &mut sa, &world);
        assert!(out.ends_with("ok chat\n"), "{out}");
        let cpos = {
            let accounts = world.accounts.lock().expect("accounts");
            let role = accounts
                .get("chatc")
                .and_then(|a| a.role.as_ref())
                .expect("online role");
            (role.x, role.y)
        };
        let out = command(&format!("move {} {} stand", cpos.0, cpos.1), &mut sc, &world);
        assert!(!out.contains("chat ChatA hello world"), "late joiner must not receive earlier chat: {out}");
        assert!(out.contains("chat ChatA second message\n"), "{out}");
    }

    #[test]
    fn delchar_validates_ownership_and_online_state() {
        let Some(world) = test_world() else { return };
        let mut sa = Session::default();
        assert_eq!(command("register dela delpw", &mut sa, &world), "ok register\n");
        assert_eq!(command("login dela delpw", &mut sa, &world), "ok\n");
        assert!(command("createchar DelA", &mut sa, &world).contains("ok createchar"));
        assert!(command("createchar DelB", &mut sa, &world).contains("ok createchar"));
        let ids: Vec<i64> = world
            .store
            .list_characters(
                world
                    .store
                    .authenticate("dela", "delpw")
                    .unwrap()
                    .expect("account id"),
            )
            .unwrap()
            .iter()
            .map(|c| c.id)
            .collect();
        assert_eq!(ids.len(), 2);
        let (id_a, id_b) = (ids[0], ids[1]);

        let mut sb = Session::default();
        assert_eq!(command("register delb delpw", &mut sb, &world), "ok register\n");
        assert_eq!(command("login delb delpw", &mut sb, &world), "ok\n");
        assert_eq!(command(&format!("delchar {id_a}"), &mut sb, &world), "fail no_character\n");

        assert_eq!(
            command(&format!("selectchar {id_a}"), &mut sa, &world),
            format!("ok DelA 53 50432 100864\n")
        );
        assert_eq!(command(&format!("delchar {id_a}"), &mut sa, &world), "fail char_online\n");
        assert_eq!(command("quit", &mut sa, &world), "bye\n");

        let mut sa2 = Session::default();
        assert_eq!(command("login dela delpw", &mut sa2, &world), "ok\n");
        let out = command(&format!("delchar {id_a}"), &mut sa2, &world);
        assert!(out.ends_with(&format!("ok delchar {id_a}\n")), "{out}");
        assert!(out.contains("DelB"), "{out}");
        assert!(!out.contains("DelA"), "{out}");
        let remaining = world
            .store
            .list_characters(
                world
                    .store
                    .authenticate("dela", "delpw")
                    .unwrap()
                    .expect("account id"),
            )
            .unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].id, id_b);
        assert_eq!(command(&format!("delchar {id_a}"), &mut sa2, &world), "fail no_character\n");
    }

    #[test]
    fn personal_notes_persist_per_character_over_protocol() {
        let Some(world) = test_world() else { return };
        let mut sa = Session::default();
        assert_eq!(command("register notesa notepw", &mut sa, &world), "ok register\n");
        assert_eq!(command("login notesa notepw", &mut sa, &world), "ok\n");
        assert!(command("createchar NotesA", &mut sa, &world).contains("ok createchar"));
        assert!(command("createchar NotesB", &mut sa, &world).contains("ok createchar"));
        assert_eq!(
            command("selectchar NotesA", &mut sa, &world),
            "ok NotesA 53 50432 100864\n"
        );
        assert_eq!(command("getnotes", &mut sa, &world), "notes \nok getnotes\n");
        assert_eq!(command("setnotes dòng một\\ndòng hai", &mut sa, &world), "ok setnotes\n");
        assert_eq!(
            command("getnotes", &mut sa, &world),
            "notes dòng một\\ndòng hai\nok getnotes\n"
        );
        assert_eq!(command("quit", &mut sa, &world), "bye\n");

        let mut sb = Session::default();
        assert_eq!(command("login notesa notepw", &mut sb, &world), "ok\n");
        assert_eq!(
            command("selectchar NotesB", &mut sb, &world),
            "ok NotesB 53 50432 100864\n"
        );
        assert_eq!(command("getnotes", &mut sb, &world), "notes \nok getnotes\n");
        assert_eq!(command("quit", &mut sb, &world), "bye\n");

        let mut sc = Session::default();
        assert_eq!(command("login notesa notepw", &mut sc, &world), "ok\n");
        assert_eq!(
            command("selectchar NotesA", &mut sc, &world),
            "ok NotesA 53 50432 100864\n"
        );
        assert_eq!(
            command("getnotes", &mut sc, &world),
            "notes dòng một\\ndòng hai\nok getnotes\n"
        );
        assert_eq!(command("setnotes a\\\\nb", &mut sc, &world), "ok setnotes\n");
        assert_eq!(
            command("getnotes", &mut sc, &world),
            "notes a\\\\nb\nok getnotes\n"
        );
    }

    const WINE_KEEPER: &str = r"\script\两湖区\巴陵县\npc\巴陵县_酒店老板对话.lua";

    fn enter_role(world: &World, acct: &str, name: &str) -> Session {
        let mut session = Session::default();
        assert_eq!(command(&format!("register {acct} pw"), &mut session, world), "ok register\n");
        assert_eq!(command(&format!("login {acct} pw"), &mut session, world), "ok\n");
        let created = command(&format!("createchar {name}"), &mut session, world);
        assert!(created.contains("ok createchar"), "{created}");
        let sel = command(&format!("selectchar {name}"), &mut session, world);
        assert!(sel.starts_with("ok "), "{sel}");
        session
    }

    fn relog(world: &World, acct: &str, name: &str) -> Session {
        let mut session = Session::default();
        assert_eq!(command(&format!("login {acct} pw"), &mut session, world), "ok\n");
        let sel = command(&format!("selectchar {name}"), &mut session, world);
        assert!(sel.starts_with("ok "), "{sel}");
        session
    }

    fn fire_due_timers(world: &World, now: u64) {
        world.frames.store(now, Ordering::Relaxed);
        let mut accounts = world.accounts.lock().expect("accounts");
        tick_role_timers(world, &mut accounts, now);
    }

    fn stored_tasks(world: &World, acct: &str) -> HashMap<i32, i32> {
        let id = with_role(world, acct, |r| r.character_id);
        world.store.load_character(id).expect("load").expect("row").tasks
    }

    #[test]
    fn wine_quest_timer_fires_from_tick_survives_relog_and_delivers_message() {
        let Some(world) = test_world() else { return };
        world.npcs.lock().expect("npcs").push(script_npc(9301, WINE_KEEPER));
        let mut session = enter_role(&world, "brewer", "Brewer");
        assert_eq!(
            world.player_tables.timer_scripts.get(&1).map(String::as_str),
            Some(r"\script\两湖区\巴陵县\npc\tw_ontime.lua")
        );

        world.frames.store(1000, Ordering::Relaxed);
        with_role(&world, "brewer", |r| {
            r.stats.tasks.insert(3, 4);
            for item in ["灵芝", "玄参", "何首乌"] {
                r.stats.event_items.insert(item.to_string(), 1);
            }
        });
        let out = command("talk 9301", &mut session, &world);
        assert!(out.ends_with("ok talk\n"), "{out}");
        let timer = with_role(&world, "brewer", |r| {
            assert_eq!(r.stats.tasks.get(&3), Some(&6));
            r.stats.timer.expect("timer armed by SetTimer(14400, 1)")
        });
        assert_eq!((timer.id, timer.interval, timer.deadline), (1, 14400, 1000 + 14400));
        let saved = stored_tasks(&world, "brewer");
        assert_eq!((saved.get(&220), saved.get(&221)), (Some(&1), Some(&14400)));
        assert_eq!(saved.get(&3), Some(&6));

        world.frames.store(1100, Ordering::Relaxed);
        let out = command("talk 9301", &mut session, &world);
        assert!(out.ends_with("ok talk\n"), "{out}");
        assert!(out.contains("14300"), "GetRestTime shows remaining frames: {out}");
        assert_eq!(with_role(&world, "brewer", |r| r.stats.tasks.get(&13).copied()), None);

        world.frames.store(2000, Ordering::Relaxed);
        assert_eq!(command("quit", &mut session, &world), "bye\n");
        world.frames.store(90_000, Ordering::Relaxed);
        let mut session = relog(&world, "brewer", "Brewer");
        let t = with_role(&world, "brewer", |r| r.stats.timer).expect("timer restored after relog");
        assert_eq!((t.id, t.interval, t.deadline), (1, 13_400, 90_000 + 13_400));
        assert!(!with_role(&world, "brewer", |r| r.stats.tasks.contains_key(&220)));

        fire_due_timers(&world, 90_000 + 13_400 - 1);
        assert_eq!(with_role(&world, "brewer", |r| r.stats.tasks.get(&13).copied()), None);
        assert!(with_role(&world, "brewer", |r| r.pending_msgs.is_empty()));

        fire_due_timers(&world, 90_000 + 13_400);
        with_role(&world, "brewer", |r| {
            assert_eq!(r.stats.tasks.get(&13), Some(&1));
            assert!(r.stats.timer.is_none(), "OnTimer calls StopTimer");
            assert_eq!(r.pending_msgs.len(), 1, "{:?}", r.pending_msgs);
        });
        let saved = stored_tasks(&world, "brewer");
        assert_eq!(saved.get(&13), Some(&1));
        assert!(!saved.contains_key(&220) && !saved.contains_key(&221), "{saved:?}");

        let polled = command("npcs 50432 100864 1000", &mut session, &world);
        assert_eq!(polled.lines().filter(|l| l.starts_with("msg ")).count(), 1, "{polled}");
        assert!(with_role(&world, "brewer", |r| r.pending_msgs.is_empty()));

        fire_due_timers(&world, 1_000_000);
        assert!(with_role(&world, "brewer", |r| r.pending_msgs.is_empty()));

        let out = command("talk 9301", &mut session, &world);
        assert!(out.ends_with("ok talk\n"), "{out}");
        with_role(&world, "brewer", |r| {
            assert_eq!(r.stats.tasks.get(&3), Some(&8));
            assert_eq!(r.stats.event_items.get("蓬莱春"), Some(&1));
        });
    }

    #[test]
    fn timer_repeats_by_interval_until_stopped_and_each_role_is_independent() {
        let Some(mut world) = test_world() else { return };
        let dir = std::env::temp_dir().join(format!("jx-timer-listen-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("script")).expect("mkdir");
        std::fs::write(
            dir.join("script/t.lua"),
            "function OnTimer()\nSetTask(60, GetTask(60) + 1)\nMsg2Player('beat')\nend\n",
        )
        .expect("script");
        *world.root.lock().expect("root") = DataRoot::open(&dir).expect("temp root");
        world.player_tables.timer_scripts = Arc::new(HashMap::from([(9, r"\script\t.lua".to_string())]));

        let _a = enter_role(&world, "ta", "TimerA");
        let _b = enter_role(&world, "tb", "TimerB");
        with_role(&world, "ta", |r| {
            r.stats.timer = Some(crate::player::RoleTimer { id: 9, interval: 10, deadline: 110 });
        });
        let beats = |acct: &str| with_role(&world, acct, |r| r.stats.tasks.get(&60).copied());

        fire_due_timers(&world, 109);
        assert_eq!(beats("ta"), None);
        fire_due_timers(&world, 110);
        assert_eq!(beats("ta"), Some(1));
        fire_due_timers(&world, 115);
        assert_eq!(beats("ta"), Some(1));
        fire_due_timers(&world, 120);
        assert_eq!(beats("ta"), Some(2));
        assert_eq!(beats("tb"), None, "other role has no timer and is untouched");
        assert!(with_role(&world, "tb", |r| r.pending_msgs.is_empty()));
        assert_eq!(with_role(&world, "ta", |r| r.pending_msgs.len()), 2);
        assert_eq!(stored_tasks(&world, "ta").get(&60), Some(&2));

        with_role(&world, "ta", |r| r.stats.timer = None);
        fire_due_timers(&world, 500);
        assert_eq!(beats("ta"), Some(2), "stopped timer never fires");

        with_role(&world, "ta", |r| {
            r.stats.timer = Some(crate::player::RoleTimer { id: 77, interval: 5, deadline: 501 });
        });
        fire_due_timers(&world, 501);
        assert_eq!(beats("ta"), Some(2), "unknown TimerTask id fires nothing");
        assert_eq!(with_role(&world, "ta", |r| r.stats.timer.map(|t| t.deadline)), Some(506));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn mission_timer_tick_rearms_to_players_in_same_world_and_stops() {
        let Some(mut world) = test_world() else { return };
        let dir = std::env::temp_dir().join(format!("jx-mission-timer-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("script")).expect("mkdir");
        std::fs::write(
            dir.join("script/mt.lua"),
            "function OnTimer()\n\
SetMissionV(1, GetMissionV(1) + 1)\n\
Msg2MSAll(1, 'beat'..GetMissionV(1)..':'..GetMSRestTime(1, 9))\n\
if GetMissionV(1) >= 2 then StopMissionTimer(1, 9) end\n\
end\n",
        )
        .expect("script");
        *world.root.lock().expect("root") = DataRoot::open(&dir).expect("temp root");
        world.player_tables.timer_scripts = Arc::new(HashMap::from([(9, r"\script\mt.lua".to_string())]));

        let _a = enter_role(&world, "ma", "MissionA");
        let _b = enter_role(&world, "mb", "MissionB");
        let _c = enter_role(&world, "mc", "MissionC");
        let _d = enter_role(&world, "md", "MissionD");
        let (ida, idb, idc, idd) = (
            with_role(&world, "ma", |r| r.character_id) as u64,
            with_role(&world, "mb", |r| r.character_id) as u64,
            with_role(&world, "mc", |r| r.character_id) as u64,
            with_role(&world, "md", |r| r.character_id) as u64,
        );
        with_role(&world, "md", |r| r.world = 25);
        {
            let mut missions = world.missions.lock().expect("missions");
            missions.set_value(53, 1, 1, 0);
            missions.start_timer(53, 1, 9, 10, 100);
            missions.add_player(53, 1, ida, 1);
            missions.add_player(53, 1, idb, 2);
            missions.add_player(53, 1, idd, 1);
        }
        let fire = |now: u64| {
            world.frames.store(now, Ordering::Relaxed);
            let mut accounts = world.accounts.lock().expect("accounts");
            tick_mission_timers(&world, &mut accounts, now);
        };

        fire(109);
        assert_eq!(world.missions.lock().expect("missions").get_value(53, 1, 1), 0);
        assert!(with_role(&world, "ma", |r| r.pending_msgs.is_empty()));

        fire(110);
        {
            let missions = world.missions.lock().expect("missions");
            assert_eq!(missions.get_value(53, 1, 1), 1);
            let timer = missions
                .mission(53, 1)
                .and_then(|m| m.timers.iter().find(|t| t.id == 9))
                .expect("timer rearmed before callback");
            assert_eq!((timer.interval, timer.deadline), (10, 120));
        }
        assert_eq!(with_role(&world, "ma", |r| r.pending_msgs.clone()), vec!["beat1:10"]);
        assert_eq!(with_role(&world, "mb", |r| r.pending_msgs.clone()), vec!["beat1:10"]);
        assert!(with_role(&world, "mc", |r| r.pending_msgs.is_empty()), "role outside mission");
        assert!(with_role(&world, "md", |r| r.pending_msgs.is_empty()), "role in another world");
        assert_eq!(idc, 3);

        fire(115);
        assert_eq!(world.missions.lock().expect("missions").get_value(53, 1, 1), 1);
        fire(120);
        let missions = world.missions.lock().expect("missions");
        assert_eq!(missions.get_value(53, 1, 1), 2);
        assert!(
            !missions.has_timer(53, 1, 9),
            "StopMissionTimer in callback cancels the timer"
        );
        drop(missions);
        assert_eq!(with_role(&world, "ma", |r| r.pending_msgs.len()), 2);
        assert_eq!(with_role(&world, "mb", |r| r.pending_msgs.len()), 2);
        assert!(with_role(&world, "mc", |r| r.pending_msgs.is_empty()));
        assert!(with_role(&world, "md", |r| r.pending_msgs.is_empty()));

        fire(130);
        assert_eq!(world.missions.lock().expect("missions").get_value(53, 1, 1), 2);
        assert_eq!(with_role(&world, "ma", |r| r.pending_msgs.len()), 2);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn songjin_close_mission_resets_and_warps_each_online_player_from_every_script_entry() {
        const SCHEDULE: &str = r"\script\missions\宋金战场pk战\赛程总时间触发器.lua";
        let song = (44, 886 * 32, 4499 * 32);
        let jin = (44, 1585 * 32, 3215 * 32);
        for entry in ["mission_timer", "role_script", "role_timer"] {
            let Some(mut world) = test_world() else { return };
            let slot44 = {
                let root = world.root.lock().expect("root");
                crate::world::load_worlds(&root)
                    .into_iter()
                    .find(|slot| slot.id == 44)
                    .expect("world 44 slot")
            };
            let map44 = {
                let root = world.root.lock().expect("root");
                crate::region::load_map(&root, &slot44).expect("world 44 real map")
            };
            assert_eq!(map44.cells, 1177);
            world.loaded_worlds.insert(map44.id, (map44.spawn_x, map44.spawn_y));
            for (k, g) in &map44.obstacles {
                world.obstacles.insert((map44.id, k.0, k.1), g.clone());
            }
            assert_eq!(
                world.player_tables.timer_scripts.get(&5).map(String::as_str),
                Some(SCHEDULE)
            );
            let _a = enter_role(&world, "sa", "SongA");
            let mut b = enter_role(&world, "jb", "JinB");
            let _c = enter_role(&world, "oc", "OutC");
            for (acct, camp) in [("sa", 3), ("jb", 4), ("oc", 2)] {
                with_role(&world, acct, |r| {
                    r.stats.camp = camp;
                    r.stats.cur_camp = 1;
                    r.stats.fight_state = 1;
                    r.stats.logout_rv = 1;
                    r.stats.task_temps.insert(200, 1);
                });
            }
            let outsider = with_role(&world, "oc", |r| (state_sig(r), r.stats.logout_rv, r.stats.fight_state));
            {
                let mut missions = world.missions.lock().expect("missions");
                missions.set_value(53, 1, 1, 2);
                let a = missions.directory.index_of_account("sa").expect("index a");
                let b = missions.directory.index_of_account("jb").expect("index b");
                missions.add_online_player(53, 1, a, 1);
                missions.add_online_player(53, 1, b, 2);
                if entry == "mission_timer" {
                    missions.start_timer(53, 1, 5, 10, 100);
                }
            }
            match entry {
                "mission_timer" => {
                    let mut accounts = world.accounts.lock().expect("accounts");
                    tick_mission_timers(&world, &mut accounts, 110);
                }
                "role_script" => {
                    let (outcome, snap) =
                        run_role_script(&world, "sa", SCHEDULE, "OnTimer", None).expect("script");
                    assert_eq!(outcome.warped, Some(song));
                    with_role(&world, "sa", |r| {
                        assert_eq!(r.world, 53, "caller is committed by its command handler only");
                        (r.world, r.x, r.y) = (snap.world, snap.x, snap.y);
                        r.stats = snap.stats;
                        assert!(persist(&world, r));
                    });
                }
                _ => {
                    with_role(&world, "sa", |r| {
                        r.stats.timer = Some(crate::player::RoleTimer {
                            id: 5,
                            interval: 1000,
                            deadline: 110,
                        });
                    });
                    fire_due_timers(&world, 110);
                }
            }
            assert!(!world.missions.lock().expect("missions").contains_mission(53, 1), "{entry}");
            assert!(world.missions.lock().expect("missions").take_target_writes().is_empty());

            for (acct, pos, camp, rev) in [("sa", song, 3, (78, 33)), ("jb", jin, 4, (100, 45))] {
                let id = with_role(&world, acct, |r| {
                    assert_eq!((r.world, r.x, r.y), pos, "{entry} {acct}");
                    assert_eq!(r.stats.cur_camp, camp, "{entry} {acct}");
                    assert_eq!(r.stats.rev_pos, rev, "{entry} {acct}");
                    assert_eq!(r.stats.task_temps.get(&200), Some(&0), "{entry} {acct}");
                    assert_eq!((r.stats.logout_rv, r.stats.fight_state), (0, 0), "{entry} {acct}");
                    r.character_id
                });
                let row = world.store.load_character(id).expect("load").expect("row");
                assert_eq!((row.world, row.x, row.y), pos, "{entry} {acct} persisted");
                assert_eq!((row.cur_camp, row.rev_world, row.rev_index), (camp, rev.0, rev.1));
            }
            assert_eq!(
                with_role(&world, "oc", |r| (state_sig(r), r.stats.logout_rv, r.stats.fight_state)),
                outsider,
                "{entry}: a role outside the mission is untouched"
            );
            assert!(with_role(&world, "oc", |r| r.pending_warp.is_none()));
            let reply = command("npcs 50720 102880 600", &mut b, &world);
            let warp = format!("warp {} {} {}\n", jin.0, jin.1, jin.2);
            assert_eq!(reply.matches(&warp).count(), 1, "{entry}: {reply}");
            let again = command("npcs 50720 102880 600", &mut b, &world);
            assert!(!again.contains("warp "), "{entry}: {again}");
        }
    }

    #[test]
    fn songjin_signup_heads_accept_players_over_protocol_and_report_timer_runs() {
        const PK: &str = r"\script\missions\宋金战场pk战\宋金战场pk大战.lua";
        let Some(mut world) = test_world() else { return };
        load_npcs_from_real_maps(&mut world, &[44]);
        let (song_head, sx, sy) =
            npc_by_script_in(&world, 44, r"\script\missions\宋金战场PK战\宋金战场宋方主管Npc.lua");
        let (jin_head, jx, jy) =
            npc_by_script_in(&world, 44, r"\script\missions\宋金战场PK战\宋金战场金方主管Npc.lua");

        let place = |acct: &str, x: i32, y: i32| {
            with_role(&world, acct, |r| {
                r.world = 44;
                r.x = x;
                r.y = y;
                r.stats.level = 40;
                r.stats.cash = 10_000;
            });
        };
        let sa = enter_role(&world, "sa", "SongA");
        place("sa", sx, sy);
        // The original scheduled opener is not ported; InitMission is the hook OpenMission runs.
        run_role_script(&world, "sa", PK, "InitMission", None).expect("InitMission in world 44");
        {
            let missions = world.missions.lock().expect("missions");
            assert_eq!(missions.get_value(44, 1, 1), 1, "signup state in world 44 mission 1");
            assert!(missions.has_timer(44, 1, 4), "report timer armed by InitMission");
        }

        let mut sa = sa;
        let reply = command(&format!("talk {song_head}"), &mut sa, &world);
        assert!(reply.contains("Ta tham gia"), "{reply}");
        let reply = command("choose 0", &mut sa, &world);
        assert!(reply.contains("warp 44 31168 133472\n"), "{reply}");
        with_role(&world, "sa", |r| {
            assert_eq!((r.world, r.x, r.y), (44, 31168, 133472));
            assert_eq!(r.stats.cur_camp, 1);
            assert_eq!(r.stats.rev_pos, (44, 49));
            assert_eq!(r.stats.cash, 7_000);
        });

        let mut sb = enter_role(&world, "jb", "JinB");
        place("jb", jx, jy);
        let reply = command(&format!("talk {jin_head}"), &mut sb, &world);
        assert!(reply.contains("Ta tham gia"), "{reply}");
        let reply = command("choose 0", &mut sb, &world);
        assert!(reply.contains("warp 44 47584 106880\n"), "{reply}");
        with_role(&world, "jb", |r| {
            assert_eq!((r.world, r.x, r.y), (44, 47584, 106880));
            assert_eq!(r.stats.cur_camp, 2);
            assert_eq!(r.stats.rev_pos, (44, 50));
            assert_eq!(r.stats.cash, 7_000);
        });

        {
            let missions = world.missions.lock().expect("missions");
            assert_eq!(missions.player_count(44, 1, 1), 2, "Song head + SJ_JoinS double-add, as shipped");
            assert_eq!(missions.player_count(44, 1, 2), 1);
            assert_eq!(missions.get_value(44, 1, 5), 1);
            assert_eq!(missions.get_value(44, 1, 6), 1);
        }

        let deadline = {
            let missions = world.missions.lock().expect("missions");
            missions
                .mission(44, 1)
                .and_then(|m| m.timers.iter().find(|t| t.id == 4))
                .expect("timer 4 still armed")
                .deadline
        };
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            tick_mission_timers(&world, &mut accounts, deadline);
        }
        assert!(
            with_role(&world, "sa", |r| r.pending_msgs
                .iter()
                .any(|m| m.contains("Tống Kim") && m.contains("3000"))),
            "server1 ReportMemberState AddGlobalCountNews broadcast reached the Song player"
        );
        assert!(world.missions.lock().expect("missions").contains_mission(44, 1));
    }

    #[test]
    fn pending_warp_is_not_overwritten_by_a_stale_role_script_snapshot() {
        let Some(mut world) = test_world() else { return };
        world.loaded_worlds.insert(44, (10, 20));
        let _session = enter_role(&world, "raceb", "RaceB");
        with_role(&world, "raceb", |role| {
            let old = (role.world, role.x, role.y);
            role.active_sale = Some(10);
            role.world = 44;
            role.x = 10;
            role.y = 20;
            role.pending_warp = Some((44, 10, 20));
            let stale = RoleSnapshot {
                world: old.0,
                x: old.1,
                y: old.2,
                stats: role.stats.clone(),
            };
            let before = role.clone();
            apply_role_snapshot(role, stale, &ScriptOutcome::default());
            assert_eq!(
                (role.world, role.x, role.y),
                (44, 10, 20),
                "a pending warp target keeps the role in the target world despite the old snapshot"
            );
            assert_eq!(role.pending_warp, Some((44, 10, 20)));
            assert!(commit_change(&world, role, before));
            let id = role.character_id;
            let row = world.store.load_character(id).expect("load").expect("row");
            assert_eq!((row.world, row.x, row.y), (44, 10, 20));

            let mut out = String::new();
            flush_pending(role, &world.player_tables, &mut out);
            assert!(out.contains("warp 44 10 20"), "{out}");
            assert!(role.pending_warp.is_none());

            role.pending_warp = Some((44, 10, 20));
            let explicit = RoleSnapshot {
                world: 53,
                x: 50432,
                y: 100864,
                stats: role.stats.clone(),
            };
            let warp_outcome = ScriptOutcome {
                warped: Some((53, 50432, 100864)),
                ..Default::default()
            };
            apply_role_snapshot(role, explicit, &warp_outcome);
            assert_eq!(
                (role.world, role.x, role.y),
                (53, 50432, 100864),
                "a script warp result still overwrites position"
            );
            assert!(
                role.pending_warp.is_none(),
                "a script warp clears the stale pending warp target"
            );
            let mut out = String::new();
            flush_pending(role, &world.player_tables, &mut out);
            assert!(!out.contains("warp "), "stale warp must not replay: {out}");
            assert_eq!((role.world, role.x, role.y), (53, 50432, 100864));
        });
    }

    #[test]
    fn mission_players_added_over_protocol_resolve_by_player_index_and_leave_on_logout() {
        let Some(mut world) = test_world() else { return };
        let dir = std::env::temp_dir().join(format!("jx-mission-mgr-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("script")).expect("mkdir");
        std::fs::write(
            dir.join("script/join.lua"),
            "function main()\n\
  SetMissionV(1, 1)\n\
  local me = PlayerIndex\n\
  AddMSPlayer(1, 1)\n\
  for i = 1, 16 do\n\
    PlayerIndex = i\n\
    if GetName() == 'MgrB' then AddMSPlayer(1, i, 2) SetLogoutRV(1) break end\n\
  end\n\
  local s, idx, p = '', 0, 0\n\
  for n = 1, 16 do\n\
    idx, p = GetNextPlayer(1, idx, 0)\n\
    if idx == 0 then break end\n\
    PlayerIndex = p\n\
    s = s..GetName()..'/'..GetMSIdxGroup(1, idx)..' '\n\
  end\n\
  PlayerIndex = me\n\
  Msg2Player(s..'#'..GetMSPlayerCount(1, 0))\n\
  Msg2MSAll(1, 'roster')\n\
end\n",
        )
        .expect("script");
        std::fs::write(
            dir.join("script/leave.lua"),
            "function OnTimer()\nPlayerIndex = 1\nSetLogoutRV(0)\nend\n",
        )
        .expect("script");
        *world.root.lock().expect("root") = DataRoot::open(&dir).expect("temp root");
        world.player_tables.timer_scripts =
            Arc::new(HashMap::from([(9, r"\script\leave.lua".to_string())]));
        world.npcs.lock().expect("npcs").push(script_npc(9401, r"\script\join.lua"));

        let mut filler = Session::default();
        assert_eq!(command("register zz pw", &mut filler, &world), "ok register\n");
        assert_eq!(command("login zz pw", &mut filler, &world), "ok\n");
        for name in ["FillOne", "FillTwo"] {
            assert!(command(&format!("createchar {name}"), &mut filler, &world).contains("ok createchar"));
        }
        assert_eq!(command("logout", &mut filler, &world), "ok logout\n");

        let mut b = enter_role(&world, "gb", "MgrB");
        let mut a = enter_role(&world, "ga", "MgrA");
        let _c = enter_role(&world, "gc", "MgrC");
        let index_of = |acct: &str| {
            world.missions.lock().expect("missions").directory.index_of_account(acct)
        };
        assert_eq!((index_of("gb"), index_of("ga"), index_of("gc")), (Some(1), Some(2), Some(3)));
        let id_b = with_role(&world, "gb", |r| r.character_id);
        assert_ne!(id_b, 1, "PlayerIndex is a slot, not the character id");

        let out = command("talk 9401", &mut a, &world);
        assert!(out.ends_with("ok talk\n"), "{out}");
        assert!(out.contains("msg MgrB/2 MgrA/1 #2\n"), "{out}");
        {
            let missions = world.missions.lock().expect("missions");
            assert_eq!(missions.next_player(53, 1, 0, 0), (2, 1));
            assert_eq!(missions.next_player(53, 1, 2, 0), (1, 2));
            assert_eq!(missions.next_player(53, 1, 1, 0), (0, 0));
        }
        assert_eq!(with_role(&world, "gb", |r| r.stats.logout_rv), 1, "SetLogoutRV landed on B");
        assert_eq!(with_role(&world, "ga", |r| r.stats.logout_rv), 0, "SetLogoutRV did not hit A");
        let roster = |acct: &str| with_role(&world, acct, |r| r.pending_msgs.iter().filter(|m| *m == "roster").count());
        assert_eq!((roster("ga"), roster("gb"), roster("gc")), (1, 1, 0));

        world.missions.lock().expect("missions").start_timer(53, 1, 9, 10, 100);
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            tick_mission_timers(&world, &mut accounts, 110);
        }
        assert_eq!(with_role(&world, "gb", |r| r.stats.logout_rv), 0, "mission timer script wrote B by index");

        assert_eq!(command("logout", &mut b, &world), "ok logout\n");
        assert_eq!(index_of("gb"), None);
        assert_eq!(world.missions.lock().expect("missions").player_count(53, 1, 0), 1);
        assert_eq!(world.missions.lock().expect("missions").next_player(53, 1, 0, 0), (1, 2));
        assert_eq!(world.missions.lock().expect("missions").next_player(53, 1, 2, 0), (0, 0));
        assert_eq!(world.missions.lock().expect("missions").player_group(53, 1, 2), 2);

        let _d = enter_role(&world, "gd", "MgrD");
        assert_eq!(index_of("gd"), Some(1), "the freed slot is reused first");
        assert_eq!(
            world.missions.lock().expect("missions").recipients(53, 1),
            vec![2],
            "the new owner of the slot does not inherit the mission"
        );
        let _b = relog(&world, "gb", "MgrB");
        assert_eq!(index_of("gb"), Some(4));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn add_npc_and_revival_all_npc_update_the_world_npc_list() {
        let Some(world) = test_world() else { return };
        let dir = std::env::temp_dir().join(format!("jx-mission-npc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("script")).expect("mkdir");
        std::fs::write(
            dir.join("script/npc.lua"),
            "function spawn() local i = AddNpc(0, 5, 53, 100, 200); Msg2Player(i) end\n\
             function revive() RevivalAllNpc() end\n",
        )
        .expect("script");
        *world.root.lock().expect("root") = DataRoot::open(&dir).expect("temp root");
        {
            let mut npcs = world.npcs.lock().expect("npcs");
            npcs.push(NpcInstance {
                id: 7001,
                world: 53,
                template: 0,
                name: "dead".into(),
                script: String::new(),
                kind: 0,
                level: 1,
                cur_frame: 0,
                spawn_x: 300,
                spawn_y: 400,
                x: 310,
                y: 410,
                hp: 0,
                hp_max: 50,
                exp: 0,
                ar: 0,
                def: 0,
                min_dmg: 0,
                max_dmg: 0,
                walk_speed: 4,
                revive_ticks: 360,
                has_drops: false,
                state: NpcState::Dead {
                    death_tick: 1,
                    revive_at: 9999,
                },
                aggro: Some("hero".into()),
                next_attack_tick: 0,
                patrol_target: Some((1, 1)),
                next_patrol_tick: 0,
                resist: Default::default(),
                poison: None,
                cast_ai: None,
            });
            npcs.push(NpcInstance {
                id: 7002,
                world: 53,
                template: 42,
                name: "hurt".into(),
                script: r"\script\keep.lua".into(),
                kind: 3,
                level: 7,
                cur_frame: 2,
                spawn_x: 320,
                spawn_y: 420,
                x: 350,
                y: 450,
                hp: 10,
                hp_max: 50,
                exp: 0,
                ar: 0,
                def: 0,
                min_dmg: 0,
                max_dmg: 0,
                walk_speed: 4,
                revive_ticks: 360,
                has_drops: false,
                state: NpcState::Walk,
                aggro: Some("hero".into()),
                next_attack_tick: 0,
                patrol_target: Some((2, 2)),
                next_patrol_tick: 0,
                resist: Default::default(),
                poison: None,
                cast_ai: None,
            });
            npcs.push(NpcInstance {
                id: 7003,
                world: 25,
                template: 42,
                name: "otherworld".into(),
                script: r"\script\keep.lua".into(),
                kind: 3,
                level: 7,
                cur_frame: 0,
                spawn_x: 500,
                spawn_y: 500,
                x: 510,
                y: 510,
                hp: 5,
                hp_max: 50,
                exp: 0,
                ar: 0,
                def: 0,
                min_dmg: 0,
                max_dmg: 0,
                walk_speed: 4,
                revive_ticks: 360,
                has_drops: false,
                state: NpcState::Walk,
                aggro: Some("hero".into()),
                next_attack_tick: 0,
                patrol_target: Some((3, 3)),
                next_patrol_tick: 0,
                resist: Default::default(),
                poison: None,
                cast_ai: None,
            });
        }
        let mut pv = ScriptPlayerView {
            name: "Hero".into(),
            world: 53,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&world.player_tables),
            now: 100,
        };
        let script = r"\script\npc.lua";
        let out = run_view_script(&world, &mut pv, script, "spawn", None).expect("spawn script");
        assert_eq!(out.added_npcs.len(), 1);
        let added_id = out.added_npcs[0].id;
        assert!(added_id > 0);
        {
            let npcs = world.npcs.lock().expect("npcs");
            let added = npcs
                .iter()
                .find(|n| n.id == added_id)
                .expect("added npc appears in world list");
            assert_eq!((added.template, added.level, added.world), (0, 5, 53));
            assert_eq!((added.x, added.y), (100, 200));
            assert_eq!(added.state, NpcState::Stand);
            assert_eq!(added.name, "东北虎");
        }
        let out = run_view_script(&world, &mut pv, script, "revive", None).expect("revive script");
        assert_eq!(out.revive_all_worlds, vec![53]);
        {
            let npcs = world.npcs.lock().expect("npcs");
            let dead = npcs.iter().find(|n| n.id == 7001).expect("dead npc");
            assert_eq!(dead.state, NpcState::Stand);
            assert_eq!(dead.hp, dead.hp_max);
            assert_eq!((dead.x, dead.y), (300, 400));
            assert!(dead.aggro.is_none());
            assert!(dead.patrol_target.is_none());

            let hurt = npcs.iter().find(|n| n.id == 7002).expect("living hurt npc");
            assert_eq!(hurt.state, NpcState::Stand, "living hurt npc resets to Stand");
            assert_eq!(hurt.hp, hurt.hp_max, "living hurt npc heals to full");
            assert_eq!((hurt.x, hurt.y), (320, 420), "living moved npc returns to spawn");
            assert!(hurt.aggro.is_none());
            assert!(hurt.patrol_target.is_none());
            assert_eq!(hurt.script, r"\script\keep.lua", "template script is preserved");
            assert_eq!((hurt.kind, hurt.level, hurt.template), (3, 7, 42));

            let other = npcs.iter().find(|n| n.id == 7003).expect("other world npc");
            assert_eq!(other.state, NpcState::Walk, "other world NPC untouched");
            assert_eq!(other.hp, 5);
            assert_eq!((other.x, other.y), (510, 510));
            assert!(other.aggro.is_some());
            assert!(other.patrol_target.is_some());
        }
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn mission_same_id_in_two_worlds_keeps_values_timers_and_messages_separate() {
        let Some(mut world) = test_world() else { return };
        let dir = std::env::temp_dir().join(format!("jx-mission-worlds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("script")).expect("mkdir");
        std::fs::write(
            dir.join("script/wt.lua"),
            "function OnTimer()\n\
SetMissionV(1, GetMissionV(1) + 1)\n\
Msg2MSAll(1, 'w'..GetMissionV(1))\n\
end\n",
        )
        .expect("script");
        *world.root.lock().expect("root") = DataRoot::open(&dir).expect("temp root");
        world.player_tables.timer_scripts = Arc::new(HashMap::from([(9, r"\script\wt.lua".to_string())]));

        let _a = enter_role(&world, "wa", "WorldA");
        let _b = enter_role(&world, "wb", "WorldB");
        let ida = with_role(&world, "wa", |r| r.character_id) as u64;
        let idb = with_role(&world, "wb", |r| r.character_id) as u64;
        with_role(&world, "wb", |r| r.world = 25);
        {
            let mut missions = world.missions.lock().expect("missions");
            missions.set_value(53, 1, 1, 0);
            missions.start_timer(53, 1, 9, 10, 100);
            missions.add_player(53, 1, ida, 1);
            missions.set_value(25, 1, 1, 10);
            missions.start_timer(25, 1, 9, 10, 100);
            missions.add_player(25, 1, idb, 1);
        }
        world.frames.store(110, Ordering::Relaxed);
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            tick_mission_timers(&world, &mut accounts, 110);
        }
        {
            let missions = world.missions.lock().expect("missions");
            assert_eq!(missions.get_value(53, 1, 1), 1);
            assert_eq!(missions.get_value(25, 1, 1), 11);
            assert_eq!(missions.next_player(53, 1, 0, 0), (1, ida));
            assert_eq!(missions.next_player(25, 1, 0, 0), (1, idb));
        }
        assert_eq!(with_role(&world, "wa", |r| r.pending_msgs.clone()), vec!["w1"]);
        assert_eq!(with_role(&world, "wb", |r| r.pending_msgs.clone()), vec!["w11"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn add_npc_talker_copies_action_script_and_talks_over_protocol() {
        let Some(mut world) = test_world() else { return };
        let real_npcs = world
            .root
            .lock()
            .expect("root")
            .read(r"\settings\NpcS.txt")
            .expect("real NpcS.txt");
        let text = jx_data::decode_gbk(&real_npcs);
        let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
        let header: Vec<&str> = lines[0].split('\t').collect();
        let action_col = header
            .iter()
            .position(|name| *name == "ActionScript")
            .expect("ActionScript column in real NpcS.txt header");
        let kind_col = header.iter().position(|name| *name == "Kind").expect("Kind column");
        let name_col = header.iter().position(|name| *name == "Name").expect("Name column");
        let mut row: Vec<String> = lines[1].split('\t').map(str::to_string).collect();
        row[name_col] = "Talker".to_string();
        row[kind_col] = "3".to_string();
        row[action_col] = r"\script\talker.lua".to_string();
        lines[1] = row.join("\t");
        let dir = std::env::temp_dir().join(format!("jx-npc-talker-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("settings")).expect("mkdir settings");
        std::fs::create_dir_all(dir.join("script")).expect("mkdir script");
        std::fs::write(dir.join("settings/NpcS.txt"), lines.join("\n")).expect("write NpcS");
        std::fs::write(
            dir.join("script/talker.lua"),
            "function spawn() local i = AddNpc(0, 1, 53, 50432, 100864); Msg2Player(i) end\n\
             function main() Msg2Player('talker ok') end\n",
        )
        .expect("write script");
        let root = DataRoot::open(&dir).expect("temp root");
        world.npc_templates = NpcTemplateTable::load(&root);
        *world.root.lock().expect("root") = root;

        let mut pv = ScriptPlayerView {
            name: "Hero".into(),
            world: 53,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&world.player_tables),
            now: 100,
        };
        let out = run_view_script(&world, &mut pv, r"\script\talker.lua", "spawn", None)
            .expect("spawn script");
        let added_id = out.added_npcs.first().expect("AddNpc request").id;
        {
            let npcs = world.npcs.lock().expect("npcs");
            let added = npcs.iter().find(|n| n.id == added_id).expect("added npc");
            assert_eq!(added.script, r"\script\talker.lua");
            assert_eq!(added.kind, 3);
            assert_eq!(added.name, "Talker");
        }
        let mut session = enter_role(&world, "talker", "Hero");
        let reply = command(&format!("talk {added_id}"), &mut session, &world);
        assert!(reply.contains("msg talker ok"), "{reply}");
        assert!(reply.ends_with("ok talk\n"), "{reply}");
        let _ = std::fs::remove_dir_all(dir);
    }

    fn load_objs_from_real_maps(world: &mut World, ids: &[i32]) {
        load_real_worlds(world, ids);
        let objs = {
            let root = world.root.lock().expect("root");
            let report = crate::boot::boot(&root);
            let maps: Vec<_> = ids
                .iter()
                .map(|&id| {
                    let slot = report.worlds.iter().find(|s| s.id == id).cloned().expect("world slot");
                    crate::region::load_map(&root, &slot).expect("real map")
                })
                .collect();
            build_objs(&ObjTemplateTable::load(&root), &maps)
        };
        world.objs = objs;
    }

    fn obj_by_script_in(world: &World, world_id: i32, suffix: &str) -> (u32, i32, i32) {
        let found: Vec<&ObjInstance> = world
            .objs
            .iter()
            .filter(|o| o.world == world_id && o.script.ends_with(suffix))
            .collect();
        assert_eq!(found.len(), 1, "{suffix} in world {world_id}");
        (found[0].id, found[0].x, found[0].y)
    }

    fn visible_obj_lines(world: &World, session: &mut Session, x: i32, y: i32) -> Vec<String> {
        command(&format!("npcs {x} {y} 4000"), session, world)
            .lines()
            .filter(|l| l.starts_with("obj "))
            .map(str::to_string)
            .collect()
    }

    #[test]
    fn obj_command_is_ignored_without_login_or_enter_and_rejects_bad_ids() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[53, 25]);
        let mut anon = Session::default();
        assert_eq!(command("obj 1", &mut anon, &world), "fail login first\n");
        let mut s = enter_game(&world, "objbad", "Objbad");
        assert_eq!(command("obj", &mut s, &world), "fail obj <obj_id>\n");
        assert_eq!(command("obj x", &mut s, &world), "fail obj <obj_id>\n");
        assert_eq!(command("obj 0", &mut s, &world), "fail no_obj\n");
        assert_eq!(command("obj 4000000", &mut s, &world), "fail no_obj\n");
        let before = with_role(&world, "objbad", |r| (r.world, r.x, r.y, r.stats.event_items.clone()));
        let (jade, jx, jy) = obj_by_script_in(&world, 53, r"\obj\玉佩.lua");
        with_role(&world, "objbad", |r| (r.world, r.x, r.y) = (25, jx, jy));
        assert_eq!(command(&format!("obj {jade}"), &mut s, &world), "fail no_obj\n", "obj of another world");
        with_role(&world, "objbad", |r| (r.world, r.x, r.y) = (53, jx, jy));
        with_role(&world, "objbad", |r| assert_eq!(r.stats.event_items, before.3));
    }

    #[test]
    fn tangmen_map_objs_load_from_real_data_including_the_two_portal_instances() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[25]);
        assert_eq!(world.objs.len(), 12);
        assert!(world.objs.iter().all(|o| o.world == 25 && o.interactive()));
        assert_eq!(world.objs.iter().filter(|o| o.script.contains("传送门")).count(), 2);
        let mut ids: Vec<u32> = world.objs.iter().map(|o| o.id).collect();
        ids.sort_unstable();
        assert_eq!(ids, (1..=12).collect::<Vec<u32>>());
        let (id, x, y) = obj_by_script_in(&world, 25, r"\obj\西南北区-唐门-储物箱1.lua");
        let mut s = enter_game(&world, "tmmiss", "Tmmiss");
        with_role(&world, "tmmiss", |r| (r.world, r.x, r.y) = (25, x, y));
        let before = with_role(&world, "tmmiss", |r| state_sig(r));
        let out = command(&format!("obj {id}"), &mut s, &world);
        assert!(!out.contains("Tính năng rương chứa đồ chưa mở"), "{out}");
        assert!(out.contains("box 0\nbox_end\n"), "{out}");
        assert!(out.ends_with("ok obj\n"), "{out}");
        with_role(&world, "tmmiss", |r| {
            assert!(r.active_box);
            assert!(state_sig(r) == before);
        });
    }

    #[test]
    fn real_tangmen_portal_objs_return_to_the_saved_point_once_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[53, 25]);
        let field = (53, 50432, 100864);
        let portals = [
            (r"\obj\西南北区-唐门-传送门1.lua", 127376, 167568),
            (r"\obj\西南北区-唐门-传送门2.lua", 112560, 184208),
        ];
        for (n, (suffix, px, py)) in portals.into_iter().enumerate() {
            let (portal_id, x, y) = obj_by_script_in(&world, 25, suffix);
            assert_eq!((x, y), (px, py));
            let found = world.objs.iter().find(|o| o.id == portal_id).expect("portal");
            assert_eq!((found.template, found.kind, found.name.as_str()), (39, crate::objects::ObjKind::Box, "传送点"));
            let user = format!("objp{n}");
            let mut s = enter_game(&world, &user, &format!("Objp{n}"));
            with_role(&world, &user, |r| {
                (r.world, r.x, r.y) = (25, px + 1000, py);
                r.stats.return_pos = field;
            });
            assert_eq!(command(&format!("obj {portal_id}"), &mut s, &world), "fail too_far\n");
            with_role(&world, &user, |r| {
                assert_eq!((r.world, r.x, r.y, r.stats.return_pos), (25, px + 1000, py, field));
            });
            with_role(&world, &user, |r| (r.x, r.y) = (px + 150, py));
            let out = command(&format!("obj {portal_id}"), &mut s, &world);
            assert!(out.contains(&format!("warp {} {} {}\n", field.0, field.1, field.2)), "{out}");
            assert!(out.ends_with("ok obj\n"), "{out}");
            with_role(&world, &user, |r| {
                assert_eq!((r.world, r.x, r.y, r.stats.return_pos), (53, field.1, field.2, (0, 0, 0)));
            });
            let saved = world.store.load_character(n as i64 + 1).expect("load").expect("row");
            assert_eq!((saved.world, saved.x, saved.y), field);
            assert_eq!((saved.return_world, saved.return_x, saved.return_y), (0, 0, 0));
            assert_eq!(
                command(&format!("obj {portal_id}"), &mut s, &world),
                "fail no_obj\n",
                "the player is now in world 53, the portal is in world 25"
            );
            with_role(&world, &user, |r| (r.world, r.x, r.y) = (25, px, py));
            let again = command(&format!("obj {portal_id}"), &mut s, &world);
            assert!(!again.contains("warp "), "the point is used up: {again}");
            assert!(again.ends_with("ok obj\n"), "{again}");
            with_role(&world, &user, |r| assert_eq!((r.world, r.x, r.y), (25, px, py)));
        }
    }

    #[test]
    fn obj_lines_translate_names_through_overlay_and_keep_unkeyed_names() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[25]);
        let (portal_id, px, py) =
            obj_by_script_in(&world, 25, r"\obj\西南北区-唐门-传送门1.lua");
        let unkeyed_id = world.objs.iter().map(|o| o.id).max().expect("objs") + 1;
        world.objs.push(ObjInstance {
            id: unkeyed_id,
            world: 25,
            template: 39,
            name: "未翻译名称".into(),
            kind: crate::objects::ObjKind::Box,
            x: px,
            y: py,
            script: r"\obj\西南北区-唐门-传送门1.lua".into(),
            life_time: 0,
            hidden_until: AtomicU64::new(0),
            box_open_until: AtomicU64::new(0),
        });
        let mut s = enter_game(&world, "objvi", "Objvi");
        with_role(&world, "objvi", |r| (r.world, r.x, r.y) = (25, px, py));
        let lines = visible_obj_lines(&world, &mut s, px, py);
        assert!(
            lines.contains(&format!("obj {portal_id} {px} {py} 39 box Điểm_truyền_tống")),
            "{lines:?}"
        );
        let portal_line = lines
            .iter()
            .find(|l| l.starts_with(&format!("obj {portal_id} ")))
            .expect("portal line");
        assert!(!portal_line.contains("传送点"), "{portal_line}");
        assert!(
            lines.contains(&format!("obj {unkeyed_id} {px} {py} 39 box 未翻译名称")),
            "{lines:?}"
        );
    }

    #[test]
    fn npcs_reply_localizes_interactive_obj_names_in_vietnamese_without_han() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[25, 37, 53]);
        let mut s = enter_game(&world, "objvi2", "Objvi2");
        let cases = [
            (25, r"\obj\西南北区-唐门-传送门1.lua", "Điểm_truyền_tống"),
            (25, r"\obj\西南北区-唐门-储物箱1.lua", "Bảo_rương_1"),
            (25, r"\obj\西南北区-唐门-告示牌1.lua", "bảng_cáo_thị_3"),
            (37, r"\obj\汴京-告示牌2.lua", "bảng_cáo_thị_1"),
            (37, r"\obj\汴京-储物箱1.lua", "Bảo_rương_1"),
            (37, r"\obj\汴京-石碑1.lua", "dấu_hiệu_2"),
            (53, r"\obj\玉佩.lua", "Tử_Yên_Ngọc_Bội"),
            (53, r"\obj\巴陵县-告示牌1.lua", "bảng_cáo_thị_2"),
        ];
        for (world_id, suffix, expected_name) in cases {
            let (id, x, y) = obj_by_script_in(&world, world_id, suffix);
            let found = world.objs.iter().find(|o| o.id == id).expect("obj");
            let expected = format!(
                "obj {id} {x} {y} {} {} {expected_name}",
                found.template,
                found.kind.protocol_name()
            );
            with_role(&world, "objvi2", |r| (r.world, r.x, r.y) = (world_id, x, y));
            let lines = visible_obj_lines(&world, &mut s, x, y);
            assert!(lines.contains(&expected), "{suffix}: {lines:?}");
            for line in &lines {
                assert!(
                    !line.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c) || ('\u{3400}'..='\u{4dbf}').contains(&c)),
                    "Han in obj line for {suffix}: {line}"
                );
            }
        }
    }

    #[test]
    fn baling_jade_obj_is_listed_picked_once_and_respawns_after_its_life_time() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[53]);
        let (jade, jx, jy) = obj_by_script_in(&world, 53, r"\obj\玉佩.lua");
        assert_eq!((jx, jy), (57712, 96746));
        let mut s = enter_game(&world, "jade", "Jade");
        with_role(&world, "jade", |r| (r.x, r.y) = (jx, jy + 900));
        let lines = visible_obj_lines(&world, &mut s, jx, jy);
        assert!(lines.contains(&format!("obj {jade} {jx} {jy} 303 prop Tử_Yên_Ngọc_Bội")), "{lines:?}");
        assert_eq!(command(&format!("obj {jade}"), &mut s, &world), "fail too_far\n");
        with_role(&world, "jade", |r| assert!(r.stats.event_items.is_empty()));
        assert_eq!(visible_obj_lines(&world, &mut s, jx, jy), lines, "a failed click hides nothing");

        with_role(&world, "jade", |r| (r.x, r.y) = (jx + 120, jy + 90));
        let out = command(&format!("obj {jade}"), &mut s, &world);
        assert!(out.ends_with("ok obj\n"), "{out}");
        assert!(out.lines().any(|l| l.starts_with("msg ")), "{out}");
        with_role(&world, "jade", |r| assert_eq!(r.stats.event_items.get("紫烟玉佩"), Some(&1)));
        let saved = world.store.load_character(1).expect("load").expect("row");
        assert_eq!(saved.event_items.get("紫烟玉佩"), Some(&1));
        assert_eq!(command(&format!("obj {jade}"), &mut s, &world), "fail no_obj\n", "hidden by SetPropState");
        assert!(visible_obj_lines(&world, &mut s, jx, jy).iter().all(|l| !l.starts_with(&format!("obj {jade} "))));
        with_role(&world, "jade", |r| assert_eq!(r.stats.event_items.get("紫烟玉佩"), Some(&1)));

        world.frames.store(2399, Ordering::Relaxed);
        assert_eq!(command(&format!("obj {jade}"), &mut s, &world), "fail no_obj\n");
        world.frames.store(2400 + 1, Ordering::Relaxed);
        assert!(visible_obj_lines(&world, &mut s, jx, jy).contains(&format!("obj {jade} {jx} {jy} 303 prop Tử_Yên_Ngọc_Bội")));
        let out = command(&format!("obj {jade}"), &mut s, &world);
        assert!(out.ends_with("ok obj\n"), "{out}");
        with_role(&world, "jade", |r| assert_eq!(r.stats.event_items.get("紫烟玉佩"), Some(&2)));
    }

    #[test]
    fn box_obj_with_set_prop_state_script_stays_visible() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[53]);
        let (jade, jx, jy) = obj_by_script_in(&world, 53, r"\obj\玉佩.lua");
        let script = world.objs.iter().find(|o| o.id == jade).expect("jade").script.clone();
        let box_id = world.objs.iter().map(|o| o.id).max().expect("objs") + 1;
        world.objs.push(ObjInstance {
            id: box_id,
            world: 53,
            template: 6,
            name: "box".into(),
            kind: crate::objects::ObjKind::Box,
            x: jx + 100,
            y: jy,
            script,
            life_time: 2400,
            hidden_until: AtomicU64::new(0),
            box_open_until: AtomicU64::new(0),
        });
        let mut s = enter_game(&world, "boxprop", "Boxprop");
        with_role(&world, "boxprop", |r| (r.x, r.y) = (jx + 50, jy));
        let out = command(&format!("obj {box_id}"), &mut s, &world);
        assert!(out.ends_with("ok obj\n"), "{out}");
        let obj = world.objs.iter().find(|o| o.id == box_id).expect("box");
        assert_eq!(obj.hidden_until.load(Ordering::Relaxed), 0, "SetPropState must not hide a Box");
        assert!(obj.visible_at(world.frames.load(Ordering::Relaxed)));
        let lines = visible_obj_lines(&world, &mut s, jx + 100, jy);
        assert!(lines.iter().any(|l| l.starts_with(&format!("obj {box_id} "))), "{lines:?}");
        let again = command(&format!("obj {box_id}"), &mut s, &world);
        assert!(again.ends_with("ok obj\n"), "{again}");
    }

    #[test]
    fn real_box_obj_opens_with_set_prop_state_and_skips_click_while_open() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[81]);
        let (box_id, bx, by) = obj_by_script_in(&world, 81, r"\obj\wdobj01.lua");
        let jade_script = r"\script\两湖区\巴陵县\obj\玉佩.lua";
        {
            let obj = world.objs.iter_mut().find(|o| o.id == box_id).expect("real box");
            assert_eq!((obj.kind, obj.template, obj.name.as_str()), (crate::objects::ObjKind::Box, 2, "宝箱2"));
            assert_eq!(obj.life_time, 0, "shipped Box templates have LifeTime 0");
            obj.script = jade_script.to_string();
        }
        let mut s = enter_game(&world, "boxopen", "Boxopen");
        with_role(&world, "boxopen", |r| (r.world, r.x, r.y) = (81, bx, by));
        world.frames.store(10, Ordering::Relaxed);
        let out = command(&format!("obj {box_id}"), &mut s, &world);
        assert!(out.ends_with("ok obj\n"), "{out}");
        with_role(&world, "boxopen", |r| assert_eq!(r.stats.event_items.get("紫烟玉佩"), Some(&1)));
        {
            let obj = world.objs.iter().find(|o| o.id == box_id).expect("box");
            assert!(obj.box_is_open_at(10));
            assert_eq!(obj.hidden_until.load(Ordering::Relaxed), 0, "opening a Box does not hide it");
        }
        let again = command(&format!("obj {box_id}"), &mut s, &world);
        assert_eq!(again, "ok obj\n", "an open Box does not run its script again");
        with_role(&world, "boxopen", |r| assert_eq!(r.stats.event_items.get("紫烟玉佩"), Some(&1)));
        world.frames.store(11, Ordering::Relaxed);
        assert!(!world.objs.iter().find(|o| o.id == box_id).expect("box").box_is_open_at(11));
        let third = command(&format!("obj {box_id}"), &mut s, &world);
        assert!(third.ends_with("ok obj\n"), "{third}");
        with_role(&world, "boxopen", |r| assert_eq!(r.stats.event_items.get("紫烟玉佩"), Some(&2)));
    }

    #[test]
    fn box_obj_closes_when_set_prop_state_zero_runs_on_it() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[81]);
        let (box_id, bx, by) = obj_by_script_in(&world, 81, r"\obj\wdobj01.lua");
        let dir = std::env::temp_dir().join(format!("jx-box-close-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("script")).expect("mkdir");
        std::fs::write(
            dir.join("script/closebox.lua"),
            "function main() Msg2Player('box') SetPropState(1) SetPropState(0) end\n",
        )
        .expect("script");
        *world.root.lock().expect("root") = DataRoot::open(&dir).expect("temp root");
        world.objs.iter_mut().find(|o| o.id == box_id).expect("real box").script =
            r"\script\closebox.lua".to_string();
        let mut s = enter_game(&world, "boxclose", "Boxclose");
        with_role(&world, "boxclose", |r| (r.world, r.x, r.y) = (81, bx, by));
        world.frames.store(20, Ordering::Relaxed);
        let out = command(&format!("obj {box_id}"), &mut s, &world);
        assert!(out.contains("msg box"), "{out}");
        assert!(out.ends_with("ok obj\n"), "{out}");
        assert!(!world.objs.iter().find(|o| o.id == box_id).expect("box").box_is_open_at(20));
        let again = command(&format!("obj {box_id}"), &mut s, &world);
        assert!(again.contains("msg box"), "closed Box runs its script again: {again}");
        assert!(again.ends_with("ok obj\n"), "{again}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn unsupported_obj_kinds_still_fail_not_interactive() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[53]);
        let (jade, jx, jy) = obj_by_script_in(&world, 53, r"\obj\玉佩.lua");
        let script = world.objs.iter().find(|o| o.id == jade).expect("jade").script.clone();
        let other_id = world.objs.iter().map(|o| o.id).max().expect("objs") + 1;
        world.objs.push(ObjInstance {
            id: other_id,
            world: 53,
            template: -1,
            name: "other".into(),
            kind: crate::objects::ObjKind::Other,
            x: jx,
            y: jy,
            script,
            life_time: 0,
            hidden_until: AtomicU64::new(0),
            box_open_until: AtomicU64::new(0),
        });
        let mut s = enter_game(&world, "objother", "Objother");
        with_role(&world, "objother", |r| (r.world, r.x, r.y) = (53, jx, jy));
        assert_eq!(command(&format!("obj {other_id}"), &mut s, &world), "fail not_interactive\n");
    }

    #[test]
    fn baling_task_47_runs_through_the_jade_obj_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[53]);
        let npcs = {
            let root = world.root.lock().expect("root");
            let report = crate::boot::boot(&root);
            let slot = report.worlds.iter().find(|s| s.id == 53).cloned().expect("world 53 slot");
            let map = crate::region::load_map(&root, &slot).expect("Baling map");
            build_npcs(&root, &[map], &world.npc_templates)
        };
        world.npcs.lock().expect("npcs").extend(npcs);
        let (granny, nx, ny) = npc_by_script(&world, "巴陵县_路人2古老太对话.lua");
        let (jade, jx, jy) = obj_by_script_in(&world, 53, r"\obj\玉佩.lua");
        let mut s = enter_game(&world, "t47", "Tfortyseven");
        let task = |w: &World| with_role(w, "t47", |r| r.stats.tasks.get(&47).copied().unwrap_or(0));
        let items = |w: &World, n: &str| with_role(w, "t47", |r| r.stats.event_items.get(n).copied().unwrap_or(0));

        with_role(&world, "t47", |r| (r.x, r.y) = (nx, ny));
        let first = command(&format!("talk {granny}"), &mut s, &world);
        assert!(first.contains("dlg_opt 0 "), "{first}");
        let accepted = command("choose 0", &mut s, &world);
        assert!(accepted.ends_with("ok choose\n"), "{accepted}");
        assert_eq!(task(&world), 1, "{accepted}");

        with_role(&world, "t47", |r| (r.x, r.y) = (nx, ny));
        let without = command(&format!("talk {granny}"), &mut s, &world);
        assert!(without.ends_with("ok talk\n"), "{without}");
        assert_eq!((task(&world), items(&world, "紫烟玉佩")), (1, 0), "no jade, no reward");

        with_role(&world, "t47", |r| (r.x, r.y) = (jx + 60, jy));
        let picked = command(&format!("obj {jade}"), &mut s, &world);
        assert!(picked.ends_with("ok obj\n"), "{picked}");
        assert_eq!((task(&world), items(&world, "紫烟玉佩")), (1, 1));

        with_role(&world, "t47", |r| (r.x, r.y) = (nx, ny));
        let mut all = command(&format!("talk {granny}"), &mut s, &world);
        for _ in 0..6 {
            if task(&world) == 2 {
                break;
            }
            all.push_str(&command("choose 0", &mut s, &world));
        }
        assert_eq!(task(&world), 2, "{all}");
        assert_eq!((items(&world, "紫烟玉佩"), items(&world, "字画")), (0, 1), "{all}");
        let saved = world.store.load_character(1).expect("load").expect("row");
        assert_eq!(saved.tasks.get(&47), Some(&2));
        assert_eq!(saved.event_items.get("字画"), Some(&1));
    }
    #[test]
    fn obj3_ported_sign_storage_and_citywar_scripts_run_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[11, 37]);
        let mut s = enter_game(&world, "obj3sign", "Obj3sign");

        let (stele_id, sx, sy) = obj_by_script_in(&world, 37, r"\obj\汴京-石碑1.lua");
        with_role(&world, "obj3sign", |r| (r.world, r.x, r.y) = (37, sx, sy));
        let out = command(&format!("obj {stele_id}"), &mut s, &world);
        assert!(out.contains("dlg_text Thiết Tháp\n"), "{out}");
        assert!(out.ends_with("ok obj\n"), "{out}");

        let (ladder_id, lx, ly) = obj_by_script_in(&world, 37, r"\obj\汴京-告示牌2.lua");
        with_role(&world, "obj3sign", |r| (r.world, r.x, r.y) = (37, lx, ly));
        let out = command(&format!("obj {ladder_id}"), &mut s, &world);
        assert!(out.ends_with("ok obj\n"), "ShowLadder cut must still run: {out}");
        assert!(!out.contains("fail lua"), "{out}");

        let (box_id, bx, by) = obj_by_script_in(&world, 11, r"\地图Obj\西南北区-成都府-储物箱1.lua");
        with_role(&world, "obj3sign", |r| (r.world, r.x, r.y) = (11, bx, by));
        let out = command(&format!("obj {box_id}"), &mut s, &world);
        assert!(!out.contains("Tính năng rương chứa đồ chưa mở"), "{out}");
        assert!(out.contains("box 0\nbox_end\n"), "{out}");
        assert!(out.ends_with("ok obj\n"), "{out}");
        with_role(&world, "obj3sign", |r| {
            assert_eq!(r.stats.rev_pos, (11, 5));
            assert!(r.active_box);
        });

        let (notice_id, nx, ny) = obj_by_script_in(&world, 11, r"\地图Obj\西南北区-成都府-告示牌1.lua");
        with_role(&world, "obj3sign", |r| (r.world, r.x, r.y) = (11, nx, ny));
        let out = command(&format!("obj {notice_id}"), &mut s, &world);
        assert!(out.lines().any(|l| l.starts_with("dlg_text Thông cáo:")), "{out}");
        assert!(out.contains("dlg_opt 0 Bảng niêm yết\n"), "{out}");
        assert!(out.contains("dlg_opt 1 Không màng\n"), "{out}");
        assert!(out.ends_with("ok obj\n"), "{out}");
        let picked = command("choose 0", &mut s, &world);
        assert!(picked.contains("dlg_text Bạn giật lấy bản thông cáo"), "{picked}");
        assert!(picked.ends_with("ok choose\n"), "{picked}");
        with_role(&world, "obj3sign", |r| assert_eq!(r.stats.tasks.get(&11), Some(&1)));

        let (bulletin_id, cx, cy) = obj_by_script_in(&world, 11, r"\missions\citywar_global\citybulletin.lua");
        with_role(&world, "obj3sign", |r| (r.world, r.x, r.y) = (11, cx, cy));
        let out = command(&format!("obj {bulletin_id}"), &mut s, &world);
        assert!(out.contains("dlg_text Khu vực không có quản lý. \n"), "{out}");
        assert!(out.ends_with("ok obj\n"), "{out}");
    }

    #[test]
    fn obj3_ported_mineral_and_flower_scripts_grant_items_hide_props_and_arm_timer() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[11, 154]);
        let mut s = enter_game(&world, "obj3reward", "Obj3reward");

        let (mineral_id, mx, my) = world
            .objs
            .iter()
            .find(|o| o.world == 11 && o.script.ends_with(r"\地图Obj\emobj01.lua"))
            .map(|o| (o.id, o.x, o.y))
            .expect("emobj01 instance");
        with_role(&world, "obj3reward", |r| {
            (r.world, r.x, r.y) = (11, mx, my);
            r.stats.tasks.insert(1, 15 * 256);
        });
        let out = command(&format!("obj {mineral_id}"), &mut s, &world);
        assert!(out.contains("msg Nhặt được một miếng Lượng Ngân Khoáng. "), "{out}");
        assert!(out.ends_with("ok obj\n"), "{out}");
        with_role(&world, "obj3reward", |r| assert_eq!(r.stats.event_items.get("118"), Some(&1)));
        assert!(world.objs.iter().find(|o| o.id == mineral_id).expect("mineral").hidden_until.load(Ordering::Relaxed) > 0);
        assert_eq!(command(&format!("obj {mineral_id}"), &mut s, &world), "fail no_obj\n");

        let (flower_id, fx, fy) = world
            .objs
            .iter()
            .find(|o| o.world == 154 && o.script.ends_with(r"\obj\捡拾_cyl20_大曼陀罗花.lua"))
            .map(|o| (o.id, o.x, o.y))
            .expect("flower instance");
        with_role(&world, "obj3reward", |r| {
            (r.world, r.x, r.y) = (154, fx, fy);
            r.stats.series = 2;
            r.stats.faction = "翠烟门".into();
            r.stats.tasks.insert(6, 20 * 256 + 10);
        });
        let out = command(&format!("obj {flower_id}"), &mut s, &world);
        assert!(out.contains("msg Hái một bông hoa Đại Man Đà La. "), "{out}");
        assert!(out.contains("msg Bạn cảm thấy tay bị tê liệt, đã trúng độc rồI. "), "{out}");
        assert!(out.ends_with("ok obj\n"), "{out}");
        with_role(&world, "obj3reward", |r| {
            assert_eq!(r.stats.event_items.get("1"), Some(&1));
            assert_eq!(r.stats.tasks.get(&6), Some(&(20 * 256 + 20)));
            let timer = r.stats.timer.expect("timer 8 armed via TimerHead globals");
            assert_eq!((timer.id, timer.interval), (8, 3 * 600 * 18));
        });
        assert!(world.objs.iter().find(|o| o.id == flower_id).expect("flower").hidden_until.load(Ordering::Relaxed) > 0);
    }

    #[test]
    fn obj3_ported_tangmen_stele_task_and_chest_scripts_run_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[25]);
        let mut s = enter_game(&world, "obj3tm", "Obj3tm");

        let (stele_id, sx, sy) = obj_by_script_in(&world, 25, r"\obj\tmobj01.lua");
        with_role(&world, "obj3tm", |r| {
            (r.world, r.x, r.y) = (25, sx, sy);
            r.stats.tasks.insert(2, 20 * 256 + 20);
            for key in ["37", "38", "39", "40"] {
                r.stats.event_items.insert(key.into(), 1);
            }
        });
        let out = command(&format!("obj {stele_id}"), &mut s, &world);
        assert!(out.contains("dlg_text Cho dù ngươi"), "{out}");
        assert!(out.ends_with("ok obj\n"), "{out}");
        with_role(&world, "obj3tm", |r| {
            assert_eq!(r.stats.tasks.get(&2), Some(&(20 * 256 + 40)));
            for key in ["37", "38", "39", "40"] {
                assert_eq!(r.stats.event_items.get(key), Some(&0), "{key}");
            }
        });
        let saved = world.store.load_character(1).expect("load").expect("row");
        assert_eq!(saved.tasks.get(&2), Some(&(20 * 256 + 40)));

        let (chest_id, cx, cy) = obj_by_script_in(&world, 25, r"\obj\西南北区-唐门-储物箱1.lua");
        with_role(&world, "obj3tm", |r| {
            (r.world, r.x, r.y) = (25, cx, cy);
            r.stats.faction = "唐门".into();
        });
        let out = command(&format!("obj {chest_id}"), &mut s, &world);
        assert!(!out.contains("Tính năng rương chứa đồ chưa mở"), "{out}");
        assert!(out.contains("box 0\nbox_end\n"), "{out}");
        assert!(out.ends_with("ok obj\n"), "{out}");
        with_role(&world, "obj3tm", |r| {
            assert_eq!(r.stats.rev_pos, (25, 15));
            assert!(r.active_box);
        });
    }

    #[test]
    fn obj4_new_map_box_objs_run_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[101, 131]);
        let mut s = enter_game(&world, "obj4box", "Obj4box");

        let (notice_id, nx, ny) = obj_by_script_in(&world, 101, r"\obj\稻香村_告示牌.lua");
        with_role(&world, "obj4box", |r| (r.world, r.x, r.y) = (101, nx, ny));
        let out = command(&format!("obj {notice_id}"), &mut s, &world);
        assert!(out.contains("dlg_text Đạo Hương thôn\n"), "{out}");
        assert!(out.ends_with("ok obj\n"), "{out}");

        let (ladder_id, lx, ly) = obj_by_script_in(&world, 101, r"\obj\稻香村_告示牌1.lua");
        with_role(&world, "obj4box", |r| (r.world, r.x, r.y) = (101, lx, ly));
        let out = command(&format!("obj {ladder_id}"), &mut s, &world);
        assert!(out.ends_with("ok obj\n"), "ShowLadder cut must still run: {out}");
        assert!(!out.contains("fail lua"), "{out}");

        let (sign_id, sx, sy) = obj_by_script_in(&world, 131, r"\obj\路标_昆仑派to龙门镇.lua");
        with_role(&world, "obj4box", |r| (r.world, r.x, r.y) = (131, sx, sy));
        let out = command(&format!("obj {sign_id}"), &mut s, &world);
        assert!(out.contains("dlg_text Đi Long Môn trấn \n"), "{out}");
        assert!(out.ends_with("ok obj\n"), "{out}");
    }

    #[test]
    fn obj4_new_map_prop_chests_run_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[103, 115]);
        let mut s = enter_game(&world, "obj4prop", "Obj4prop");

        let (shaolin_id, sx, sy) = obj_by_script_in(&world, 103, r"\obj\少林派储物箱1.lua");
        with_role(&world, "obj4prop", |r| {
            (r.world, r.x, r.y) = (103, sx, sy);
            r.stats.faction = "少林派".into();
        });
        let out = command(&format!("obj {shaolin_id}"), &mut s, &world);
        assert!(!out.contains("Tính năng rương chứa đồ chưa mở"), "{out}");
        assert!(out.contains("box 0\nbox_end\n"), "{out}");
        assert!(out.ends_with("ok obj\n"), "{out}");
        with_role(&world, "obj4prop", |r| {
            assert_eq!(r.stats.rev_pos, (103, 51));
            assert!(r.active_box);
        });

        let (gaibang_id, gx, gy) = obj_by_script_in(&world, 115, r"\obj\丐帮储物箱1.lua");
        with_role(&world, "obj4prop", |r| {
            (r.world, r.x, r.y) = (115, gx, gy);
            r.stats.faction = "丐帮".into();
        });
        let out = command(&format!("obj {gaibang_id}"), &mut s, &world);
        assert!(!out.contains("Tính năng rương chứa đồ chưa mở"), "{out}");
        assert!(out.contains("box 0\nbox_end\n"), "{out}");
        assert!(out.ends_with("ok obj\n"), "{out}");
        with_role(&world, "obj4prop", |r| {
            assert_eq!(r.stats.rev_pos, (115, 53));
            assert!(r.active_box);
        });
    }

    #[test]
    fn item_protocol_lines_use_vietnamese_names_for_shop_bag_eq_box_ground() {
        let Some(world) = test_world() else { return };
        let names = &world.player_tables.item_names;
        let is_han = |c: char| {
            ('\u{4e00}'..='\u{9fff}').contains(&c) || ('\u{3400}'..='\u{4dbf}').contains(&c)
        };
        for (sale, sample) in [
            (37, "Thiết_Trủy_thủ"),
            (39, "Kim_Sáng_Dược_(tiểu)"),
            (65, "Kim_Sáng_Dược_(trung)"),
        ] {
            let lines = world.item_catalog.shop_lines(sale, names);
            assert!(!lines.chars().any(is_han), "sale {sale} leaked Han:\n{lines}");
            assert!(lines.contains(sample), "sale {sale} missing {sample}:\n{lines}");
        }

        let mut session = enter_game(&world, "itemvi", "ItemVi");
        with_role(&world, "itemvi", |r| {
            r.stats.cash = 10_000;
            r.active_sale = Some(39);
        });
        let bought = command("buy 39 561", &mut session, &world);
        assert!(!bought.chars().any(is_han), "{bought}");
        assert!(bought.contains("msg Đã mua [Kim Sáng Dược (trung)] với giá 100 lượng!\n"), "{bought}");
        let bag_line = bought.lines().find(|l| l.starts_with("bag 0 ")).expect(&bought);
        let bag_parts: Vec<&str> = bag_line.split_whitespace().collect();
        let potion_uid = bag_parts[2].to_string();
        assert_eq!(bag_parts[17], "Kim_Sáng_Dược_(trung)", "{bag_line}");

        let used = command(&format!("use {potion_uid}"), &mut session, &world);
        assert!(!used.chars().any(is_han), "{used}");
        assert!(used.contains("msg Đã dùng [Kim Sáng Dược (trung)]!\n"), "{used}");
        assert!(used.ends_with(&format!("ok use {potion_uid}\n")), "{used}");

        with_role(&world, "itemvi", |r| r.active_sale = Some(37));
        let bought_weapon = command("buy 37 0", &mut session, &world);
        assert!(!bought_weapon.chars().any(is_han), "{bought_weapon}");
        assert!(bought_weapon.contains("msg Đã mua [Thiết Trủy thủ] với giá 100 lượng!\n"), "{bought_weapon}");
        let bag_line = bought_weapon.lines().find(|l| l.starts_with("bag 0 ")).expect(&bought_weapon);
        let bag_parts: Vec<&str> = bag_line.split_whitespace().collect();
        let weapon_uid = bag_parts[2].to_string();
        assert_eq!(bag_parts[17], "Thiết_Trủy_thủ", "{bag_line}");

        with_role(&world, "itemvi", |r| {
            r.active_box = true;
            r.box_pos = Some((r.world, r.x, r.y));
        });
        let put = command(&format!("boxput {weapon_uid}"), &mut session, &world);
        assert!(!put.chars().any(is_han), "{put}");
        assert!(put.contains("msg Đã gửi [Thiết Trủy thủ] vào rương!\n"), "{put}");
        let box_line = put.lines().find(|l| l.starts_with("boxitem 0 ")).expect(&put);
        assert!(box_line.ends_with(" Thiết_Trủy_thủ"), "{box_line}");
        let got = command(&format!("boxget {weapon_uid}"), &mut session, &world);
        assert!(!got.chars().any(is_han), "{got}");
        assert!(got.contains("msg Đã lấy [Thiết Trủy thủ] khỏi rương!\n"), "{got}");
        let bag_line = got.lines().find(|l| l.starts_with("bag 0 ")).expect(&got);
        assert!(bag_line.ends_with(" Thiết_Trủy_thủ"), "{bag_line}");

        let equipped = command(&format!("equip {weapon_uid}"), &mut session, &world);
        assert!(!equipped.chars().any(is_han), "{equipped}");
        assert!(equipped.contains("msg Đã trang bị [Thiết Trủy thủ]!\n"), "{equipped}");
        let eq_line = equipped.lines().find(|l| l.starts_with("eq 2 ")).expect(&equipped);
        assert!(eq_line.ends_with(" Thiết_Trủy_thủ"), "{eq_line}");

        let unequipped = command("unequip 2", &mut session, &world);
        assert!(!unequipped.chars().any(is_han), "{unequipped}");
        assert!(unequipped.contains("msg Đã tháo [Thiết Trủy thủ] về hành trang!\n"), "{unequipped}");
        let dropped = command(&format!("dropitem {weapon_uid}"), &mut session, &world);
        assert!(!dropped.chars().any(is_han), "{dropped}");
        assert!(dropped.contains("msg Đã vứt bỏ [Thiết Trủy thủ]!\n"), "{dropped}");

        let seen = command("npcs 50432 100864 600", &mut session, &world);
        let drop_line = seen.lines().find(|l| l.starts_with("drop ") && l.contains(" item ")).expect(&seen);
        let drop_parts: Vec<&str> = drop_line.split_whitespace().collect();
        assert_eq!(drop_parts[8], "Thiết_Trủy_thủ", "{drop_line}");
    }

    #[test]
    fn chest_open_box_put_get_items_and_cash_over_protocol() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[37]);
        let mut s = enter_game(&world, "boxmain", "BoxMain");
        let item = world.item_catalog.make_shop_item(0, 1001, 0).expect("equip template");
        with_role(&world, "boxmain", |r| {
            r.stats.cash = 500;
            r.stats.bag.push(item);
        });
        let (chest_id, cx, cy) = obj_by_script_in(&world, 37, r"\obj\汴京-储物箱1.lua");
        with_role(&world, "boxmain", |r| (r.world, r.x, r.y) = (37, cx, cy));

        for cmd in ["boxput 1001", "boxget 1001", "boxcashput 100", "boxcashget 100"] {
            assert_eq!(command(cmd, &mut s, &world), "fail no_box\n", "{cmd}");
        }
        with_role(&world, "boxmain", |r| {
            assert_eq!((r.stats.bag.len(), r.stats.storage.len(), r.stats.cash, r.stats.storage_cash), (1, 0, 500, 0));
        });

        let out = command(&format!("obj {chest_id}"), &mut s, &world);
        assert!(!out.contains("Tính năng rương chứa đồ chưa mở"), "{out}");
        assert!(out.contains("box 0\nbox_end\n"), "{out}");
        assert!(out.ends_with("ok obj\n"), "{out}");
        with_role(&world, "boxmain", |r| {
            assert!(r.active_box);
            assert_eq!(r.stats.rev_pos, (37, 23));
        });

        let out = command("boxput 1001", &mut s, &world);
        assert!(out.ends_with("ok boxput 1001\n"), "{out}");
        assert!(out.contains(&format!("box 0\nboxitem 0 1001 ")), "{out}");
        assert!(out.contains("\ninv_end\n"), "{out}");
        with_role(&world, "boxmain", |r| {
            assert!(r.stats.bag.is_empty());
            assert_eq!(r.stats.storage.len(), 1);
            assert_eq!(r.stats.storage[0].uid, 1001);
        });
        let saved = world.store.load_character(1).expect("load").expect("row");
        assert_eq!(saved.storage.len(), 1);
        assert_eq!(saved.storage[0].uid, 1001);
        assert!(saved.bag.is_empty());

        assert_eq!(command("boxput 1001", &mut s, &world), "fail no_item\n");
        with_role(&world, "boxmain", |r| {
            assert!(r.stats.bag.is_empty());
            assert_eq!(r.stats.storage.len(), 1);
        });

        let out = command("boxget 1001", &mut s, &world);
        assert!(out.ends_with("ok boxget 1001\n"), "{out}");
        assert!(out.contains("box 0\nbox_end\n"), "{out}");
        assert!(out.contains("bag 0 1001 "), "{out}");
        with_role(&world, "boxmain", |r| {
            assert!(r.stats.storage.is_empty());
            assert_eq!(r.stats.bag.len(), 1);
            assert_eq!(r.stats.bag[0].uid, 1001);
        });
        assert_eq!(command("boxget 1001", &mut s, &world), "fail no_item\n");

        assert_eq!(command("boxcashput 0", &mut s, &world), "fail bad_amount\n");
        assert_eq!(command("boxcashput -5", &mut s, &world), "fail bad_amount\n");
        assert_eq!(command("boxcashput 501", &mut s, &world), "fail not_enough_cash\n");
        let out = command("boxcashput 200", &mut s, &world);
        assert!(out.ends_with("ok boxcashput 200\n"), "{out}");
        assert!(out.contains("cash=300 "), "{out}");
        assert!(out.contains("box 200\nbox_end\n"), "{out}");
        with_role(&world, "boxmain", |r| {
            assert_eq!((r.stats.cash, r.stats.storage_cash), (300, 200));
        });
        assert_eq!(command("boxcashget 0", &mut s, &world), "fail bad_amount\n");
        assert_eq!(command("boxcashget -1", &mut s, &world), "fail bad_amount\n");
        assert_eq!(command("boxcashget 201", &mut s, &world), "fail not_enough_cash\n");
        let out = command("boxcashget 200", &mut s, &world);
        assert!(out.ends_with("ok boxcashget 200\n"), "{out}");
        assert!(out.contains("cash=500 "), "{out}");
        assert!(out.contains("box 0\nbox_end\n"), "{out}");
        with_role(&world, "boxmain", |r| {
            assert_eq!((r.stats.cash, r.stats.storage_cash), (500, 0));
        });

        with_role(&world, "boxmain", |r| {
            r.stats.cash = i32::MAX;
            r.stats.storage_cash = 1;
        });
        assert_eq!(command("boxcashput 2147483647", &mut s, &world), "fail amount_overflow\n");
        with_role(&world, "boxmain", |r| {
            assert_eq!((r.stats.cash, r.stats.storage_cash), (i32::MAX, 1));
        });
    }

    #[test]
    fn chest_rejects_full_storage_and_full_bag_without_losing_items() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[25]);
        let mut s = enter_game(&world, "boxlim", "BoxLim");
        let (chest_id, cx, cy) = obj_by_script_in(&world, 25, r"\obj\西南北区-唐门-储物箱1.lua");
        with_role(&world, "boxlim", |r| (r.world, r.x, r.y) = (25, cx, cy));
        let out = command(&format!("obj {chest_id}"), &mut s, &world);
        assert!(out.ends_with("ok obj\n"), "{out}");
        with_role(&world, "boxlim", |r| assert!(r.active_box));

        let make = |uid: u32| world.item_catalog.make_shop_item(0, uid, 0).expect("equip template");
        let storage_fill: Vec<ItemInstance> = (0..STORAGE_CAPACITY).map(|i| make(2000 + i as u32)).collect();
        with_role(&world, "boxlim", |r| {
            r.stats.storage = storage_fill.clone();
            r.stats.bag = vec![make(2100)];
        });
        assert_eq!(command("boxput 2100", &mut s, &world), "fail box_full\n");
        with_role(&world, "boxlim", |r| {
            assert_eq!(r.stats.storage.len(), STORAGE_CAPACITY);
            assert_eq!(r.stats.bag.len(), 1);
            assert_eq!(r.stats.bag[0].uid, 2100);
            assert!(r.stats.storage.iter().all(|i| i.uid != 2100));
        });

        let bag_fill: Vec<ItemInstance> = (0..BAG_CAPACITY).map(|i| make(2300 + i as u32)).collect();
        with_role(&world, "boxlim", |r| {
            r.stats.storage = vec![make(2200)];
            r.stats.bag = bag_fill.clone();
        });
        assert_eq!(command("boxget 2200", &mut s, &world), "fail bag_full\n");
        with_role(&world, "boxlim", |r| {
            assert_eq!(r.stats.storage.len(), 1);
            assert_eq!(r.stats.storage[0].uid, 2200);
            assert_eq!(r.stats.bag.len(), BAG_CAPACITY);
            assert!(r.stats.bag.iter().all(|i| i.uid != 2200));
        });
    }

    #[test]
    fn chest_storage_persists_across_sqlite_relog() {
        let Some(mut world) = test_world() else { return };
        let path = std::env::temp_dir().join(format!("jx-chest-relog-{}.sqlite", std::process::id()));
        let cleanup = |path: &std::path::Path| {
            let _ = std::fs::remove_file(path);
            let _ = std::fs::remove_file(format!("{}-wal", path.display()));
            let _ = std::fs::remove_file(format!("{}-shm", path.display()));
        };
        cleanup(&path);
        world.store = Arc::new(crate::store::SqliteStore::open(&path).expect("sqlite file store"));
        load_objs_from_real_maps(&mut world, &[37]);
        let mut s = enter_game(&world, "boxsql", "BoxSql");
        let (chest_id, cx, cy) = obj_by_script_in(&world, 37, r"\obj\汴京-储物箱1.lua");
        with_role(&world, "boxsql", |r| {
            (r.world, r.x, r.y) = (37, cx, cy);
            r.stats.cash = 1000;
            r.stats.bag.push(world.item_catalog.make_shop_item(0, 3001, 0).expect("item 3001"));
            r.stats.bag.push(world.item_catalog.make_shop_item(0, 3002, 0).expect("item 3002"));
            assert!(persist(&world, r));
        });
        let out = command(&format!("obj {chest_id}"), &mut s, &world);
        assert!(out.ends_with("ok obj\n"), "{out}");
        assert!(command("boxput 3001", &mut s, &world).ends_with("ok boxput 3001\n"));
        let out = command("boxput 3002", &mut s, &world);
        assert!(out.ends_with("ok boxput 3002\n"), "{out}");
        let out = command("boxget 3002", &mut s, &world);
        assert!(out.ends_with("ok boxget 3002\n"), "{out}");
        let out = command("boxcashput 400", &mut s, &world);
        assert!(out.ends_with("ok boxcashput 400\n"), "{out}");
        with_role(&world, "boxsql", |r| {
            assert_eq!((r.stats.cash, r.stats.storage_cash), (600, 400));
            assert_eq!(r.stats.storage.iter().map(|i| i.uid).collect::<Vec<_>>(), vec![3001]);
            assert_eq!(r.stats.bag.iter().map(|i| i.uid).collect::<Vec<_>>(), vec![3002]);
        });
        let saved = world.store.load_character(1).expect("load").expect("row");
        assert_eq!((saved.cash, saved.storage_cash), (600, 400));
        assert_eq!(saved.storage.iter().map(|i| i.uid).collect::<Vec<_>>(), vec![3001]);
        assert_eq!(saved.bag.iter().map(|i| i.uid).collect::<Vec<_>>(), vec![3002]);

        assert_eq!(command("logout", &mut s, &world), "ok logout\n");
        drop(s);
        world.store = Arc::new(crate::store::SqliteStore::open(&path).expect("reopen sqlite file store"));
        let mut relogged = relog(&world, "boxsql", "BoxSql");
        with_role(&world, "boxsql", |r| {
            assert!(!r.active_box, "opening the box is session state, not persisted");
            assert_eq!((r.stats.cash, r.stats.storage_cash), (600, 400));
            assert_eq!(r.stats.storage.iter().map(|i| i.uid).collect::<Vec<_>>(), vec![3001]);
            assert_eq!(r.stats.bag.iter().map(|i| i.uid).collect::<Vec<_>>(), vec![3002]);
        });
        assert_eq!(command("boxget 3001", &mut relogged, &world), "fail no_box\n");
        with_role(&world, "boxsql", |r| (r.world, r.x, r.y) = (37, cx, cy));
        let out = command(&format!("obj {chest_id}"), &mut relogged, &world);
        assert!(out.contains("box 400\nboxitem 0 3001 "), "{out}");
        assert!(out.contains("\nbox_end\n"), "{out}");
        let out = command("boxget 3001", &mut relogged, &world);
        assert!(out.ends_with("ok boxget 3001\n"), "{out}");
        with_role(&world, "boxsql", |r| {
            assert!(r.stats.storage.is_empty());
            let mut uids: Vec<u32> = r.stats.bag.iter().map(|i| i.uid).collect();
            uids.sort_unstable();
            assert_eq!(uids, vec![3001, 3002]);
            assert_eq!(r.stats.bag.len(), 2, "no duplicated or lost item after withdraw");
        });
        drop(relogged);
        drop(world);
        cleanup(&path);
    }

    #[test]
    fn chest_commands_roll_back_when_save_fails() {
        let Some(mut world) = test_world() else { return };
        let flaky = Arc::new(FlakySaveStore {
            inner: crate::store::InMemoryStore::new(),
            fail: std::sync::atomic::AtomicBool::new(false),
        });
        world.store = flaky.clone();
        load_objs_from_real_maps(&mut world, &[37]);
        let mut s = enter_game(&world, "boxfail", "BoxFail");
        let (chest_id, cx, cy) = obj_by_script_in(&world, 37, r"\obj\汴京-储物箱1.lua");
        with_role(&world, "boxfail", |r| {
            (r.world, r.x, r.y) = (37, cx, cy);
            r.stats.cash = 500;
            r.stats.bag.push(world.item_catalog.make_shop_item(0, 4001, 0).expect("item 4001"));
            r.stats.bag.push(world.item_catalog.make_shop_item(0, 4002, 0).expect("item 4002"));
            assert!(persist(&world, r));
        });
        let out = command(&format!("obj {chest_id}"), &mut s, &world);
        assert!(out.ends_with("ok obj\n"), "{out}");
        assert!(command("boxput 4001", &mut s, &world).ends_with("ok boxput 4001\n"));
        assert!(command("boxcashput 100", &mut s, &world).ends_with("ok boxcashput 100\n"));
        let baseline = |w: &World| {
            with_role(w, "boxfail", |r| {
                (
                    r.stats.bag.iter().map(|i| i.uid).collect::<Vec<_>>(),
                    r.stats.storage.iter().map(|i| i.uid).collect::<Vec<_>>(),
                    r.stats.cash,
                    r.stats.storage_cash,
                )
            })
        };
        let before = baseline(&world);
        assert_eq!(before, (vec![4002], vec![4001], 400, 100));
        let row_before = flaky.load_character(1).expect("load").expect("row");
        assert_eq!((row_before.cash, row_before.storage_cash), (400, 100));
        assert_eq!(row_before.storage.iter().map(|i| i.uid).collect::<Vec<_>>(), vec![4001]);
        assert_eq!(row_before.bag.iter().map(|i| i.uid).collect::<Vec<_>>(), vec![4002]);

        flaky.fail.store(true, Ordering::SeqCst);
        for cmd in ["boxput 4002", "boxget 4001", "boxcashput 100", "boxcashget 100"] {
            assert_eq!(command(cmd, &mut s, &world), SAVE_FAILED, "{cmd}");
            assert_eq!(baseline(&world), before, "{cmd} must roll back memory");
            let row = flaky.load_character(1).expect("load").expect("row");
            assert_eq!((row.cash, row.storage_cash), (row_before.cash, row_before.storage_cash));
            assert_eq!((row.bag.clone(), row.storage.clone()), (row_before.bag.clone(), row_before.storage.clone()));
        }
        flaky.fail.store(false, Ordering::SeqCst);
        let out = command("boxput 4002", &mut s, &world);
        assert!(out.ends_with("ok boxput 4002\n"), "{out}");
        with_role(&world, "boxfail", |r| {
            assert!(r.stats.bag.is_empty());
            assert_eq!(r.stats.storage.iter().map(|i| i.uid).collect::<Vec<_>>(), vec![4001, 4002]);
        });
        let row = flaky.load_character(1).expect("load").expect("row");
        assert!(row.bag.is_empty());
        assert_eq!(row.storage.iter().map(|i| i.uid).collect::<Vec<_>>(), vec![4001, 4002]);
        let out = command("boxget 4001", &mut s, &world);
        assert!(out.ends_with("ok boxget 4001\n"), "{out}");
        with_role(&world, "boxfail", |r| {
            assert_eq!(r.stats.bag.iter().map(|i| i.uid).collect::<Vec<_>>(), vec![4001]);
            assert_eq!(r.stats.storage.iter().map(|i| i.uid).collect::<Vec<_>>(), vec![4002]);
        });
        let row = flaky.load_character(1).expect("load").expect("row");
        assert_eq!(row.bag.iter().map(|i| i.uid).collect::<Vec<_>>(), vec![4001]);
        assert_eq!(row.storage.iter().map(|i| i.uid).collect::<Vec<_>>(), vec![4002]);
    }

    #[test]
    fn obj4_map_obj_without_script_still_fails_not_interactive_without_state_change() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[78]);
        let found = world
            .objs
            .iter()
            .find(|o| o.world == 78 && o.template == 283 && o.script.is_empty())
            .expect("亮银矿 instance without script");
        assert_eq!(found.kind, crate::objects::ObjKind::Prop);
        assert_eq!(found.name, "亮银矿");
        assert!(!found.interactive());
        let (id, x, y) = (found.id, found.x, found.y);
        let mut s = enter_game(&world, "obj4none", "Obj4none");
        with_role(&world, "obj4none", |r| (r.world, r.x, r.y) = (78, x, y));
        let before = with_role(&world, "obj4none", |r| state_sig(r));
        assert_eq!(command(&format!("obj {id}"), &mut s, &world), "fail not_interactive\n");
        with_role(&world, "obj4none", |r| assert!(state_sig(r) == before));
    }


    #[test]
    fn songjin_world44_death_and_town_portal_use_ported_revive_points() {
        let Some(mut world) = test_world() else { return };
        load_real_worlds(&mut world, &[44]);
        {
            let root = world.root.lock().expect("root");
            let txt = root.read_text(r"\settings\RevivePos.ini").expect("RevivePos.ini");
            crate::combat::register_revive_points(crate::combat::parse_revive_points(&txt));
        }
        assert_eq!(crate::combat::revive_point((44, 49)), Some((28352, 143968)));
        assert_eq!(crate::combat::revive_point((44, 50)), Some((50720, 102880)));

        let mut session = enter_role(&world, "sjrev", "SJRev");
        with_role(&world, "sjrev", |r| {
            r.world = 44;
            r.x = 31168;
            r.y = 133472;
            r.stats.rev_pos = (44, 49);
            r.stats.fight_state = 1;
            r.stats.life = 1;
        });
        let mut npcs = vec![NpcInstance {
            id: 1,
            world: 44,
            template: 0,
            name: "general".into(),
            script: String::new(),
            kind: 0,
            level: 1,
            cur_frame: 0,
            spawn_x: 31168,
            spawn_y: 133512,
            x: 31168,
            y: 133512,
            hp: 100,
            hp_max: 100,
            exp: 0,
            ar: 100_000,
            def: 0,
            min_dmg: 5000,
            max_dmg: 5000,
            walk_speed: 4,
            revive_ticks: 360,
            has_drops: false,
            state: NpcState::Stand,
            aggro: Some("sjrev".into()),
            next_attack_tick: 0,
            patrol_target: None,
            next_patrol_tick: 100_000,
            resist: Default::default(),
            poison: None,
            cast_ai: None,
        }];
        let mut accounts = world.accounts.lock().expect("accounts");
        for now in 1..=400u64 {
            crate::combat::tick_npcs(
                now,
                &mut accounts,
                &mut npcs,
                &world.obstacles,
                &world.loaded_worlds,
                &world.safe_zones,
                &world.player_tables,
            );
            if accounts
                .get("sjrev")
                .and_then(|a| a.role.as_ref())
                .is_some_and(|r| r.pending_warp.is_some())
            {
                break;
            }
        }
        let role = accounts["sjrev"].role.as_ref().expect("role");
        assert_eq!(role.pending_warp, Some((44, 28352, 143968)), "death revives at [44] 49");
        assert_eq!((role.world, role.x, role.y), (44, 28352, 143968));
        assert_eq!(role.stats.rev_pos, (44, 49));
        assert_eq!(role.stats.fight_state, 0);
        assert_eq!(role.stats.life, role.stats.life_max);
        assert!(role.save_pending);
        drop(accounts);
        let reply = command("npcs 28352 143968 600", &mut session, &world);
        assert!(reply.contains("warp 44 28352 143968\n"), "{reply}");
        assert!(reply.contains("msg Bạn bị trọng thương và đã hồi thành!"), "{reply}");

        let mut s2 = enter_role(&world, "sjportal", "SJPortal");
        let portal = world
            .item_catalog
            .make_town_portal(0, 4001)
            .expect("TownPortal.txt row 0");
        with_role(&world, "sjportal", |r| {
            r.world = 44;
            r.x = 31168;
            r.y = 133472;
            r.stats.fight_state = 1;
            r.stats.rev_pos = (44, 50);
            r.stats.bag.push(portal);
        });
        let out = command("use 4001", &mut s2, &world);
        assert!(out.contains("warp 44 50720 102880\n"), "{out}");
        assert!(out.ends_with("ok use 4001\n"), "{out}");
        with_role(&world, "sjportal", |r| {
            assert_eq!((r.world, r.x, r.y), (44, 50720, 102880), "[44] 50");
            assert_eq!(r.stats.return_pos, (44, 31168, 133472));
            assert_eq!(r.stats.fight_state, 0);
            assert!(r.stats.bag.iter().all(|i| i.uid != 4001));
        });

        let mut s3 = enter_role(&world, "sjrevjin", "SJRevJin");
        let (_, snap) = run_role_script(&world, "sjrevjin", r"\宋金战场头文件.lua", "SJ_JoinJ", None)
            .expect("real header SJ_JoinJ");
        with_role(&world, "sjrevjin", |r| {
            r.stats = snap.stats;
            assert_eq!(r.stats.rev_pos, (44, 50), "SJ_JoinJ sets Jin revive point via SetRevPos");
            r.world = 44;
            r.x = 31168;
            r.y = 133472;
            r.stats.fight_state = 1;
            r.stats.life = 1;
        });
        npcs[0].aggro = Some("sjrevjin".into());
        npcs[0].state = NpcState::Stand;
        npcs[0].hp = npcs[0].hp_max;
        npcs[0].next_attack_tick = 0;
        let mut accounts = world.accounts.lock().expect("accounts");
        for now in 1..=400u64 {
            crate::combat::tick_npcs(
                now,
                &mut accounts,
                &mut npcs,
                &world.obstacles,
                &world.loaded_worlds,
                &world.safe_zones,
                &world.player_tables,
            );
            if accounts
                .get("sjrevjin")
                .and_then(|a| a.role.as_ref())
                .is_some_and(|r| r.pending_warp.is_some())
            {
                break;
            }
        }
        let role = accounts["sjrevjin"].role.as_ref().expect("role");
        assert_eq!(role.pending_warp, Some((44, 50720, 102880)), "death revives at [44] 50");
        assert_eq!((role.world, role.x, role.y), (44, 50720, 102880));
        assert_eq!(role.stats.rev_pos, (44, 50));
        assert_eq!(role.stats.fight_state, 0);
        assert_eq!(role.stats.life, role.stats.life_max);
        assert!(role.save_pending);
        drop(accounts);
        let reply = command("npcs 50720 102880 600", &mut s3, &world);
        assert!(reply.contains("warp 44 50720 102880\n"), "{reply}");
        assert!(reply.contains("msg Bạn bị trọng thương và đã hồi thành!"), "{reply}");

        let mut s4 = enter_role(&world, "sjportal49", "SJPortal49");
        let (_, snap) = run_role_script(&world, "sjportal49", r"\宋金战场头文件.lua", "SJ_JoinS", None)
            .expect("real header SJ_JoinS");
        let portal = world
            .item_catalog
            .make_town_portal(0, 4002)
            .expect("TownPortal.txt row 0");
        with_role(&world, "sjportal49", |r| {
            r.stats = snap.stats;
            assert_eq!(r.stats.rev_pos, (44, 49), "SJ_JoinS sets Song revive point via SetRevPos");
            r.world = 44;
            r.x = 31168;
            r.y = 133472;
            r.stats.fight_state = 1;
            r.stats.bag.clear();
            r.stats.bag.push(portal);
        });
        let out = command("use 4002", &mut s4, &world);
        assert!(out.contains("warp 44 28352 143968\n"), "{out}");
        assert!(out.ends_with("ok use 4002\n"), "{out}");
        with_role(&world, "sjportal49", |r| {
            assert_eq!((r.world, r.x, r.y), (44, 28352, 143968), "[44] 49");
            assert_eq!(r.stats.return_pos, (44, 31168, 133472));
            assert_eq!(r.stats.fight_state, 0);
            assert!(r.stats.bag.iter().all(|i| i.uid != 4002));
        });
    }

    #[test]
    fn songjin_general_death_rewards_both_winning_players_over_real_scripts() {
        const DEATH: &str = r"\script\missions\宋金战场pk战\宋方大将死亡.lua";
        let Some(mut world) = test_world() else { return };
        let path = std::env::temp_dir().join(format!(
            "jx-songjin-rewards-{}.sqlite",
            std::process::id()
        ));
        let cleanup = |path: &std::path::Path| {
            let _ = std::fs::remove_file(path);
            let _ = std::fs::remove_file(format!("{}-wal", path.display()));
            let _ = std::fs::remove_file(format!("{}-shm", path.display()));
        };
        cleanup(&path);
        world.store = Arc::new(
            crate::store::SqliteStore::open(&path).expect("sqlite file store for rewards test"),
        );
        load_real_worlds(&mut world, &[44]);
        let mut s1 = enter_role(&world, "wj1", "JinOne");
        let mut s2 = enter_role(&world, "wj2", "JinTwo");
        let mut s3 = enter_role(&world, "sl", "SongLoser");
        for acct in ["wj1", "wj2", "sl"] {
            with_role(&world, acct, |r| {
                r.world = 44;
                r.x = 31168;
                r.y = 133472;
                r.stats.cash = 0;
                r.stats.lead_exp = 0;
                r.stats.lead_level = 1;
                r.stats.repute = 0;
                r.stats.bag.clear();
            });
        }
        with_role(&world, "wj1", |r| {
            r.stats.tasks.insert(233, 2);
        });
        with_role(&world, "wj2", |r| {
            r.stats.tasks.insert(233, 5);
        });
        {
            let mut missions = world.missions.lock().expect("missions");
            missions.set_value(44, 1, 1, 2);
            missions.set_value(44, 1, 5, 1);
            missions.set_value(44, 1, 6, 1);
            let a = missions.directory.index_of_account("wj1").expect("wj1 index");
            let b = missions.directory.index_of_account("wj2").expect("wj2 index");
            let c = missions.directory.index_of_account("sl").expect("sl index");
            missions.add_online_player(44, 1, a, 2);
            missions.add_online_player(44, 1, b, 2);
            missions.add_online_player(44, 1, c, 1);
        }
        let (outcome, snap) = run_role_script(&world, "wj1", DEATH, "OnDeath", None)
            .expect("general death script");
        with_role(&world, "wj1", |r| {
            r.world = snap.world;
            r.x = snap.x;
            r.y = snap.y;
            r.stats = snap.stats;
            assert!(persist(&world, r));
        });
        assert!(!world.missions.lock().expect("missions").contains_mission(44, 1));
        assert_eq!(outcome.mission_group_messages.len(), 1);
        assert_eq!(outcome.global_news.len(), 1);
        with_role(&world, "wj1", |r| {
            assert_eq!(r.stats.cash, 5700, "winning group member gets Bonus 2700 + 3000");
            assert_eq!(r.stats.lead_exp, 500);
            assert_eq!(r.stats.repute, 3, "not top NPC killer");
            assert!(r.stats.bag.is_empty());
            assert!(
                r.pending_msgs.iter().any(|m| m.contains("Kết quả chiến dịch Tống Kim")),
                "Msg2MSAll survives CloseMission via captured recipients: {:?}",
                r.pending_msgs
            );
            assert!(
                r.pending_msgs.iter().any(|m| m.contains("Tốt quá!") && m.contains("JinOne")),
                "Msg2MSGroup reaches winning group: {:?}",
                r.pending_msgs
            );
            assert!(
                r.pending_msgs.iter().any(|m| m.contains("giết địch NPC cao nhất")),
                "AddGlobalCountNews reaches caller: {:?}",
                r.pending_msgs
            );
        });
        assert!(
            outcome.messages.iter().any(|m| m.contains("Chúc mừng phe bạn")),
            "{:?}",
            outcome.messages
        );
        assert!(
            outcome
                .global_news
                .iter()
                .any(|m| m.contains("giết địch NPC cao nhất") && m.contains("JinTwo")),
            "{:?}",
            outcome.global_news
        );
        with_role(&world, "wj2", |r| {
            assert_eq!(r.stats.cash, 5700, "second winner is rewarded through target writes");
            assert_eq!(r.stats.lead_exp, 500);
            assert_eq!(r.stats.repute, 33, "top NPC killer gets +30 repute");
            assert_eq!(r.stats.bag.len(), 1, "top NPC killer receives armor");
            assert_eq!(r.stats.bag[0].detail, 2);
            assert!(r.pending_msgs.iter().any(|m| m.contains("30 điểm danh vọng")));
            assert!(r.pending_msgs.iter().any(|m| m.contains("Tốt quá!")), "group message to JinTwo");
            assert!(r.pending_msgs.iter().any(|m| m.contains("giết địch NPC cao nhất")), "global news to JinTwo");
        });
        with_role(&world, "sl", |r| {
            assert_eq!(r.stats.cash, 0, "losing group gets no WinBonus");
            assert_eq!(r.stats.lead_exp, 0);
            assert_eq!(r.stats.repute, 0);
            assert!(r.stats.bag.is_empty());
            assert!(
                r.pending_msgs.iter().any(|m| m.contains("Kết quả chiến dịch Tống Kim")),
                "Msg2MSAll reaches loser"
            );
            assert!(
                !r.pending_msgs.iter().any(|m| m.contains("Tốt quá!")),
                "Msg2MSGroup must not reach losing group"
            );
            assert!(
                r.pending_msgs.iter().any(|m| m.contains("giết địch NPC cao nhất")),
                "AddGlobalCountNews reaches all online roles"
            );
        });
        let row = {
            let id = with_role(&world, "wj2", |r| r.character_id);
            world.store.load_character(id).expect("load").expect("row")
        };
        assert_eq!((row.cash, row.lead_exp, row.lead_level, row.repute), (5700, 500, 2, 33));
        assert_eq!(row.bag.len(), 1, "WinBonus rewards are persisted");

        for (session, acct) in [(&mut s1, "wj1"), (&mut s2, "wj2"), (&mut s3, "sl")] {
            assert_eq!(
                command("logout", session, &world),
                "ok logout\n",
                "{acct} logout"
            );
        }
        world.store = Arc::new(
            crate::store::SqliteStore::open(&path).expect("reopen sqlite file store"),
        );
        let _r1 = relog(&world, "wj1", "JinOne");
        let _r2 = relog(&world, "wj2", "JinTwo");
        let _r3 = relog(&world, "sl", "SongLoser");
        with_role(&world, "wj1", |r| {
            assert_eq!(
                (r.stats.cash, r.stats.lead_exp, r.stats.lead_level, r.stats.repute),
                (5700, 500, 2, 3)
            );
            assert!(r.stats.bag.is_empty());
        });
        with_role(&world, "wj2", |r| {
            assert_eq!(
                (r.stats.cash, r.stats.lead_exp, r.stats.lead_level, r.stats.repute),
                (5700, 500, 2, 33)
            );
            assert_eq!(r.stats.bag.len(), 1);
            assert_eq!(r.stats.bag[0].detail, 2);
        });
        with_role(&world, "sl", |r| {
            assert_eq!(
                (r.stats.cash, r.stats.lead_exp, r.stats.lead_level, r.stats.repute),
                (0, 0, 1, 0)
            );
            assert!(r.stats.bag.is_empty());
        });
        drop(_r1);
        drop(_r2);
        drop(_r3);
        drop(world);
        cleanup(&path);
    }

    #[test]
    fn songjin_general_death_skips_lead_exp_for_dead_winner_and_rewards_living_one() {
        const DEATH: &str = r"\script\missions\宋金战场pk战\宋方大将死亡.lua";
        let Some(mut world) = test_world() else { return };
        load_real_worlds(&mut world, &[44]);
        let _s_dead = enter_role(&world, "wd", "DeadWinner");
        let _s_alive = enter_role(&world, "wa", "AliveWinner");
        for acct in ["wd", "wa"] {
            with_role(&world, acct, |r| {
                r.world = 44;
                r.x = 31168;
                r.y = 133472;
                r.stats.cash = 0;
                r.stats.lead_exp = 0;
                r.stats.lead_level = 1;
                r.stats.repute = 0;
                r.stats.bag.clear();
                r.stats.tasks.insert(234, 0);
            });
        }
        with_role(&world, "wd", |r| {
            r.stats.life = 0;
            r.stats.tasks.insert(233, 0);
        });
        with_role(&world, "wa", |r| {
            r.stats.life = r.stats.life_max;
            r.stats.tasks.insert(233, 5);
        });
        {
            let mut missions = world.missions.lock().expect("missions");
            missions.set_value(44, 1, 1, 2);
            missions.set_value(44, 1, 5, 1);
            missions.set_value(44, 1, 6, 1);
            let a = missions.directory.index_of_account("wd").expect("wd index");
            let b = missions.directory.index_of_account("wa").expect("wa index");
            missions.add_online_player(44, 1, a, 2);
            missions.add_online_player(44, 1, b, 2);
        }
        let (outcome, snap) = run_role_script(&world, "wd", DEATH, "OnDeath", None)
            .expect("general death script");
        with_role(&world, "wd", |r| {
            r.world = snap.world;
            r.x = snap.x;
            r.y = snap.y;
            r.stats = snap.stats;
            assert_eq!(r.stats.life, 0, "caller is still dead");
            assert!(persist(&world, r));
        });
        assert!(!world.missions.lock().expect("missions").contains_mission(44, 1));
        assert_eq!(outcome.mission_group_messages.len(), 1);
        with_role(&world, "wd", |r| {
            assert_eq!(r.stats.cash, 5700, "dead winner still gets WinBonus cash");
            assert_eq!(r.stats.lead_exp, 0, "dead winner gets no AddLeadExp(500)");
            assert_eq!(r.stats.lead_level, 1);
            assert_eq!(r.stats.repute, 3, "dead winner still gets AddRepute(3)");
            assert!(r.stats.bag.is_empty());
        });
        with_role(&world, "wa", |r| {
            assert_eq!(r.stats.cash, 5700);
            assert_eq!(r.stats.lead_exp, 500, "living winner gets AddLeadExp(500) via TargetOp");
            assert_eq!(r.stats.lead_level, 2);
            assert_eq!(r.stats.repute, 33, "living top NPC killer gets +30 repute");
            assert_eq!(r.stats.bag.len(), 1, "living top NPC killer gets armor");
            assert_eq!(r.stats.bag[0].detail, 2);
        });
    }

    #[test]
    fn songjin_winbonus_tie_picks_newest_added_top_killer_like_cpp_get_next_player() {
        const DEATH: &str = r"\script\missions\宋金战场pk战\宋方大将死亡.lua";
        let Some(mut world) = test_world() else { return };
        load_real_worlds(&mut world, &[44]);
        let _s1 = enter_role(&world, "wj1", "JinOne");
        let _s2 = enter_role(&world, "wj2", "JinTwo");
        for acct in ["wj1", "wj2"] {
            with_role(&world, acct, |r| {
                r.world = 44;
                r.x = 31168;
                r.y = 133472;
                r.stats.cash = 0;
                r.stats.lead_exp = 0;
                r.stats.lead_level = 1;
                r.stats.repute = 0;
                r.stats.bag.clear();
                r.stats.tasks.insert(233, 5);
                r.stats.tasks.insert(234, 0);
            });
        }
        {
            let mut missions = world.missions.lock().expect("missions");
            missions.set_value(44, 1, 1, 2);
            missions.set_value(44, 1, 5, 1);
            missions.set_value(44, 1, 6, 1);
            let a = missions.directory.index_of_account("wj1").expect("wj1 index");
            let b = missions.directory.index_of_account("wj2").expect("wj2 index");
            assert!(a < b, "directory slots: wj1=1, wj2=2");
            missions.add_online_player(44, 1, a, 2);
            missions.add_online_player(44, 1, b, 2);
            assert_eq!(
                missions.next_player(44, 1, 0, 2),
                (2, b as u64),
                "C++ m_UseIdx.Insert puts newest-added record at the head"
            );
            assert_eq!(missions.next_player(44, 1, 2, 2), (1, a as u64));
        }
        let (outcome, snap) = run_role_script(&world, "wj1", DEATH, "OnDeath", None)
            .expect("general death script");
        with_role(&world, "wj1", |r| {
            r.world = snap.world;
            r.x = snap.x;
            r.y = snap.y;
            r.stats = snap.stats;
            assert!(persist(&world, r));
        });
        assert!(!world.missions.lock().expect("missions").contains_mission(44, 1));
        assert!(
            outcome
                .global_news
                .iter()
                .any(|m| m.contains("giết địch NPC cao nhất") && m.contains("JinTwo")),
            "newest added JinTwo wins tie: {:?}",
            outcome.global_news
        );
        with_role(&world, "wj1", |r| {
            assert_eq!(r.stats.cash, 5700);
            assert_eq!(r.stats.lead_exp, 500);
            assert_eq!(r.stats.repute, 3, "oldest added loser of strict > tie gets no +30");
            assert!(r.stats.bag.is_empty(), "oldest added gets no armor");
        });
        with_role(&world, "wj2", |r| {
            assert_eq!(r.stats.cash, 5700);
            assert_eq!(r.stats.lead_exp, 500);
            assert_eq!(r.stats.repute, 33, "newest added gets +30 repute");
            assert_eq!(r.stats.bag.len(), 1, "newest added gets armor");
            assert_eq!(r.stats.bag[0].detail, 2);
        });
    }


    #[test]
    fn songjin_system_time_task_opens_at_20_00_and_battle_timer_closes_with_game_over_warp() {
        const OPENER: &str = r"\script\missions\宋金战场pk战\定时任务触发.lua";
        let Some(mut world) = test_world() else { return };
        let slot44 = {
            let root = world.root.lock().expect("root");
            crate::world::load_worlds(&root)
                .into_iter()
                .find(|slot| slot.id == 44)
                .expect("world 44 slot")
        };
        let map44 = {
            let root = world.root.lock().expect("root");
            crate::region::load_map(&root, &slot44).expect("world 44 real map")
        };
        assert_eq!(map44.cells, 1177);
        world.loaded_worlds.insert(map44.id, (map44.spawn_x, map44.spawn_y));
        for (k, g) in &map44.obstacles {
            world.obstacles.insert((map44.id, k.0, k.1), g.clone());
        }
        {
            let tasks = world.time_tasks.lock().expect("time_tasks");
            assert!(tasks.tasks().iter().any(|t| t.script == OPENER && (t.hour, t.min) == (20, 0)));
        }
        world.missions.lock().expect("missions").set_global_value(30, 5);
        const DAY: i64 = 7;
        world.sim_day.store(DAY, Ordering::Relaxed);
        world.sim_minute.store(19 * 60, Ordering::Relaxed);
        world
            .time_tasks
            .lock()
            .expect("time_tasks")
            .reset(LocalClock { day: DAY, minute: 19 * 60 });
        let open_frame = 60 * 1080;
        assert!(!world
            .time_tasks
            .lock()
            .expect("time_tasks")
            .is_due(LocalClock { day: DAY, minute: 19 * 60 }));

        world.sim_minute.store(19 * 60 + 59, Ordering::Relaxed);
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            tick_system_time_tasks(&world, &mut accounts, open_frame - 1);
        }
        assert!(!world.missions.lock().expect("missions").contains_mission(44, 1), "before 20:00 must not open");
        assert_eq!(world.missions.lock().expect("missions").get_global_value(30), 5);

        world.sim_minute.store(20 * 60, Ordering::Relaxed);
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            tick_system_time_tasks(&world, &mut accounts, open_frame);
        }
        let key = {
            let missions = world.missions.lock().expect("missions");
            assert!(missions.contains_mission(44, 1), "scheduler opener runs 定时任务触发 main");
            assert_eq!(missions.get_value(44, 1, 1), 1, "InitMission set signup state");
            assert!(missions.get_value(44, 1, 7) > 0, "InitMission rolled MS_KEY");
            assert_eq!(missions.get_global_value(30), 0, "SetGlbValue(GLB_BATTLESTATE, 0) ran");
            let timer4 = missions
                .mission(44, 1)
                .and_then(|m| m.timers.iter().find(|t| t.id == 4))
                .expect("InitMission armed timer 4");
            assert_eq!((timer4.interval, timer4.deadline), (360, open_frame + 360));
            missions.get_value(44, 1, 7)
        };
        assert!(!world
            .time_tasks
            .lock()
            .expect("time_tasks")
            .is_due(LocalClock { day: DAY, minute: 20 * 60 }));
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            tick_system_time_tasks(&world, &mut accounts, open_frame + 1);
        }
        assert_eq!(
            world.missions.lock().expect("missions").get_value(44, 1, 7),
            key,
            "scheduler does not re-fire during the same minute"
        );

        let _sa = enter_role(&world, "sksa", "SKSong");
        let _jb = enter_role(&world, "skjb", "SKJin");
        let _oc = enter_role(&world, "skoc", "SKOut");
        for (acct, camp) in [("sksa", 3), ("skjb", 4), ("skoc", 2)] {
            with_role(&world, acct, |r| {
                r.stats.camp = camp;
                r.stats.cur_camp = 0;
                r.stats.level = 40;
                r.stats.cash = 10_000;
                r.stats.fight_state = 1;
                r.stats.logout_rv = 0;
                r.world = 44;
                r.x = 31168;
                r.y = 133472;
            });
        }
        let outsider = with_role(&world, "skoc", |r| (state_sig(r), r.stats.cur_camp));
        for (acct, func, path) in [
            ("sksa", "SJ_JoinS", r"\script\missions\宋金战场pk战\主角死亡.lua"),
            ("skjb", "SJ_JoinJ", r"\script\missions\宋金战场pk战\主角死亡1.lua"),
        ] {
            let (_, snap) = run_role_script(&world, acct, r"\宋金战场头文件.lua", func, None)
                .unwrap_or_else(|e| panic!("{func}: {e}"));
            with_role(&world, acct, |r| {
                r.world = snap.world;
                r.x = snap.x;
                r.y = snap.y;
                r.stats = snap.stats;
                assert_eq!(r.stats.death_script, path, "{func} registers death script for the battle");
            });
        }
        {
            let mut missions = world.missions.lock().expect("missions");
            assert_eq!(missions.player_count(44, 1, 1), 1);
            assert_eq!(missions.player_count(44, 1, 2), 1);
            for i in 0..10 {
                missions.add_player(44, 1, 1000 + i, 1);
                missions.add_player(44, 1, 2000 + i, 2);
            }
            assert_eq!(missions.player_count(44, 1, 1), 11);
            assert_eq!(missions.player_count(44, 1, 2), 11);
        }

        let mut accounts = world.accounts.lock().expect("accounts");
        let mut now = open_frame;
        let mut fight_started = false;
        for step in 1..=271 {
            now += 360;
            world.frames.store(now, Ordering::Relaxed);
            world.sim_minute.store(20 * 60 + step * 20 / 60, Ordering::Relaxed);
            tick_mission_timers(&world, &mut accounts, now);
            if step < 271 {
                let missions = world.missions.lock().expect("missions");
                assert!(
                    missions.contains_mission(44, 1),
                    "mission stays open until battle timer tick {step}"
                );
                if step == 91 {
                    assert_eq!(missions.get_value(44, 1, 1), 2, "GO_TIME starts battle via RunMission");
                    assert!(missions.has_timer(44, 1, 5), "RunMission armed timer 5");
                }
            }
            if step == 100 {
                let sa = accounts.get("sksa").and_then(|a| a.role.as_ref()).expect("sksa");
                let jb = accounts.get("skjb").and_then(|a| a.role.as_ref()).expect("skjb");
                assert_eq!((sa.stats.fight_state, jb.stats.fight_state), (1, 1), "RunMission SetFightState(1) on both camps");
                fight_started = true;
            }
        }
        assert!(fight_started);
        drop(accounts);
        assert!(
            !world.missions.lock().expect("missions").contains_mission(44, 1),
            "timer 5 runs CloseMission/EndMission/GameOver"
        );
        assert!(world.missions.lock().expect("missions").take_target_writes().is_empty());
        let song_pos = (44, 886 * 32, 4499 * 32);
        let jin_pos = (44, 1585 * 32, 3215 * 32);
        for (acct, pos, camp, rev) in [("sksa", song_pos, 3, (78, 33)), ("skjb", jin_pos, 4, (100, 45))] {
            let id = with_role(&world, acct, |r| {
                assert_eq!((r.world, r.x, r.y), pos, "{acct}");
                assert_eq!(r.stats.cur_camp, camp, "{acct}");
                assert_eq!(r.stats.rev_pos, rev, "{acct}");
                assert_eq!(r.stats.task_temps.get(&200), Some(&0), "{acct}");
                assert_eq!((r.stats.logout_rv, r.stats.fight_state), (0, 0), "{acct}");
                assert_eq!(r.stats.death_script, "", "{acct}: GameOver clears death script");
                r.character_id
            });
            let row = world.store.load_character(id).expect("load").expect("row");
            assert_eq!((row.world, row.x, row.y), pos, "{acct} persisted");
            assert_eq!((row.cur_camp, row.rev_world, row.rev_index), (camp, rev.0, rev.1));
        }
        assert_eq!(with_role(&world, "skoc", |r| (state_sig(r), r.stats.cur_camp)), outsider);
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            tick_system_time_tasks(&world, &mut accounts, now + 1);
        }
        assert!(
            !world.missions.lock().expect("missions").contains_mission(44, 1),
            "scheduler does not reopen after closing later in the day"
        );
    }


    #[test]
    fn songjin_player_death_scripts_run_before_revive_for_both_camps_and_outsider_unchanged() {
        const HEADER: &str = r"\宋金战场头文件.lua";
        const PK: &str = r"\script\missions\宋金战场pk战\宋金战场pk大战.lua";
        const SONG_DEATH: &str = r"\script\missions\宋金战场pk战\主角死亡.lua";
        const JIN_DEATH: &str = r"\script\missions\宋金战场pk战\主角死亡1.lua";
        let Some(mut world) = test_world() else { return };
        load_real_worlds(&mut world, &[44]);
        {
            let root = world.root.lock().expect("root");
            let txt = root.read_text(r"\settings\RevivePos.ini").expect("RevivePos.ini");
            crate::combat::register_revive_points(crate::combat::parse_revive_points(&txt));
        }
        let mut song_session = enter_role(&world, "sjsong", "SJSong");
        let mut jin_session = enter_role(&world, "sjjin", "SJJin");
        let mut out_session = enter_role(&world, "sjout", "SJOut");
        for acct in ["sjsong", "sjjin", "sjout"] {
            with_role(&world, acct, |r| {
                r.world = 44;
                r.x = 31168;
                r.y = 133472;
                r.stats.level = 40;
                r.stats.fight_state = 1;
                r.stats.life = r.stats.life_max;
            });
        }
        with_role(&world, "sjout", |r| {
            r.stats.rev_pos = (44, 50);
            r.stats.death_script.clear();
        });
        let (_, _) = run_role_script(&world, "sjsong", PK, "InitMission", None).expect("real InitMission");
        assert_eq!(world.missions.lock().expect("missions").get_value(44, 1, 1), 1);

        for (acct, func, path) in [
            ("sjsong", "SJ_JoinS", SONG_DEATH),
            ("sjjin", "SJ_JoinJ", JIN_DEATH),
        ] {
            let (_, snap) = run_role_script(&world, acct, HEADER, func, None)
                .unwrap_or_else(|e| panic!("{func}: {e}"));
            with_role(&world, acct, |r| {
                r.world = snap.world;
                r.x = snap.x;
                r.y = snap.y;
                r.stats = snap.stats;
                assert_eq!(r.stats.death_script, path, "{func} registers server1 death script");
                assert_eq!(r.stats.fight_state, 0, "signup leaves fight state 0");
            });
        }
        assert!(with_role(&world, "sjout", |r| r.stats.death_script.is_empty()));
        {
            let missions = world.missions.lock().expect("missions");
            assert_eq!(missions.player_count(44, 1, 1), 1);
            assert_eq!(missions.player_count(44, 1, 2), 1);
            assert_eq!(missions.get_value(44, 1, 1), 1);
        }
        let (_, run_snap) = run_role_script(&world, "sjsong", PK, "RunMission", None).expect("real RunMission");
        with_role(&world, "sjsong", |r| r.stats = run_snap.stats);
        {
            let missions = world.missions.lock().expect("missions");
            assert_eq!(missions.get_value(44, 1, 1), 2, "RunMission starts battle");
            assert!(missions.has_timer(44, 1, 4), "battle start leaves timer 4 armed");
            assert!(missions.has_timer(44, 1, 5), "RunMission arms battle timer 5");
        }
        for acct in ["sjsong", "sjjin"] {
            with_role(&world, acct, |r| {
                assert_eq!(r.stats.fight_state, 1, "RunMission SetFightState(1) reached {acct}");
                r.x = 31168;
                r.y = 133472;
                r.stats.life = 1;
            });
        }
        with_role(&world, "sjout", |r| {
            r.x = 31168;
            r.y = 133472;
            r.stats.fight_state = 1;
            r.stats.life = 1;
        });

        let killer_npc = |id: u32, acct: &str| NpcInstance {
            id,
            world: 44,
            template: 0,
            name: format!("killer{id}"),
            script: String::new(),
            kind: 0,
            level: 1,
            cur_frame: 0,
            spawn_x: 31168,
            spawn_y: 133472,
            x: 31168,
            y: 133512,
            hp: 100,
            hp_max: 100,
            exp: 0,
            ar: 100_000,
            def: 0,
            min_dmg: 5000,
            max_dmg: 5000,
            walk_speed: 4,
            revive_ticks: 360,
            has_drops: false,
            state: NpcState::Stand,
            aggro: Some(acct.into()),
            next_attack_tick: 0,
            patrol_target: None,
            next_patrol_tick: 100_000,
            resist: Default::default(),
            poison: None,
            cast_ai: None,
        };
        world.npcs.lock().expect("npcs").extend([
            killer_npc(201, "sjsong"),
            killer_npc(202, "sjjin"),
            killer_npc(203, "sjout"),
        ]);

        let mut kills = Vec::new();
        let mut deaths = Vec::new();
        for frame in 1000..1400u64 {
            let mut accounts = world.accounts.lock().expect("accounts");
            let (step_kills, step_deaths) = tick_world_npcs_with_deaths(&world, &mut accounts, frame);
            kills.extend(step_kills);
            deaths.extend(step_deaths);
            if deaths.len() >= 2 {
                break;
            }
        }
        assert!(kills.is_empty());
        let mut death_accounts: Vec<&str> = deaths.iter().map(|d| d.account.as_str()).collect();
        death_accounts.sort_unstable();
        assert_eq!(death_accounts, vec!["sjjin", "sjsong"], "only scripted mission roles defer death");
        let song_death = deaths.iter().find(|d| d.account == "sjsong").expect("Song death");
        let jin_death = deaths.iter().find(|d| d.account == "sjjin").expect("Jin death");
        assert_eq!((song_death.killer_npc_id, jin_death.killer_npc_id), (201, 202));
        with_role(&world, "sjsong", |r| {
            assert_eq!(r.stats.life, 0, "death script runs while still dead");
            assert_eq!((r.world, r.x, r.y), (44, 31168, 133472), "still at death spot before revive");
        });
        with_role(&world, "sjjin", |r| assert_eq!(r.stats.life, 0));
        with_role(&world, "sjout", |r| {
            assert_eq!(r.stats.life, r.stats.life_max, "unscripted death revives immediately like before");
            assert_eq!(r.pending_warp, Some((44, 50720, 102880)));
            assert_eq!(r.stats.tasks.get(&251), None, "outsider death script did not run");
        });

        {
            let mut accounts = world.accounts.lock().expect("accounts");
            settle_player_deaths(&world, &mut accounts, deaths, 1000);
        }
        {
            let missions = world.missions.lock().expect("missions");
            assert_eq!(missions.get_value(44, 1, 1), 2, "mission state remains battle");
            assert_eq!(missions.get_value(44, 1, 4), 1, "Song player death count");
            assert_eq!(missions.get_value(44, 1, 3), 1, "Jin player death count");
            assert_eq!(missions.get_value(44, 1, 11), 0);
            assert_eq!(missions.get_value(44, 1, 12), 0);
            assert_eq!(missions.get_player_param(44, 1, 0, 1), 2, "both NPC kills use unknown killer data index 0");
            assert_eq!(missions.get_player_param(44, 1, 1, 1), 0);
            assert_eq!(missions.get_player_param(44, 1, 2, 1), 0);
            assert!(missions.has_timer(44, 1, 4), "death script leaves timer 4 untouched");
        }
        for (acct, script, warp, rev) in [
            ("sjsong", SONG_DEATH, (44, 28352, 143968), (44, 49)),
            ("sjjin", JIN_DEATH, (44, 50720, 102880), (44, 50)),
        ] {
            with_role(&world, acct, |r| {
                assert_eq!(r.stats.death_script, script, "death script stays registered after death");
                assert_eq!(r.stats.tasks.get(&251), Some(&1), "{acct} MS_TOTALKO");
                assert_eq!(r.stats.tasks.get(&234), None, "killer branch skipped for monster launcher");
                assert_eq!(r.pending_warp, Some(warp), "{acct} revived at its camp point");
                assert_eq!((r.world, r.x, r.y), warp);
                assert_eq!(r.stats.rev_pos, rev);
                assert_eq!(r.stats.life, r.stats.life_max);
                assert_eq!(r.stats.fight_state, 0);
                assert!(r.poison.is_none());
                assert!(r.pending_msgs.iter().any(|m| m == "Bạn bị trọng thương và đã hồi thành!"));
                assert!(r.pending_msgs.iter().all(|m| !m.contains("tổng PK")), "no PK message without player killer");
            });
        }
        with_role(&world, "sjout", |r| {
            assert!(r.stats.death_script.is_empty());
            assert_eq!(r.stats.tasks.get(&251), None);
            assert_eq!(r.stats.rev_pos, (44, 50));
        });

        let out = command("npcs 28352 143968 600", &mut song_session, &world);
        assert!(out.contains("warp 44 28352 143968\n"), "{out}");
        assert!(out.contains("msg Bạn bị trọng thương và đã hồi thành!"), "{out}");
        let out = command("npcs 50720 102880 600", &mut jin_session, &world);
        assert!(out.contains("warp 44 50720 102880\n"), "{out}");
        let _ = command("npcs 50720 102880 600", &mut out_session, &world);

        let jin_pidx = world
            .missions
            .lock()
            .expect("missions")
            .directory
            .index_of_account("sjjin")
            .expect("Jin PlayerIndex");
        world
            .missions
            .lock()
            .expect("missions")
            .set_player_npc_owner(201, jin_pidx);
        with_role(&world, "sjsong", |r| {
            r.x = 31168;
            r.y = 133472;
            r.stats.life = 1;
            r.stats.fight_state = 1;
        });
        {
            let mut npcs = world.npcs.lock().expect("npcs");
            for npc in npcs.iter_mut() {
                if npc.id == 201 {
                    npc.state = NpcState::Stand;
                    npc.aggro = Some("sjsong".into());
                    npc.next_attack_tick = 0;
                    npc.x = 31168;
                    npc.y = 133512;
                } else {
                    npc.aggro = None;
                }
            }
        }
        let mut deaths = Vec::new();
        for frame in 1100..1500u64 {
            let mut accounts = world.accounts.lock().expect("accounts");
            let (_, step_deaths) = tick_world_npcs_with_deaths(&world, &mut accounts, frame);
            deaths.extend(step_deaths);
            if !deaths.is_empty() {
                break;
            }
        }
        assert_eq!(deaths.len(), 1);
        assert_eq!(deaths[0].account, "sjsong");
        assert_eq!(deaths[0].killer_npc_id, 201);
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            settle_player_deaths(&world, &mut accounts, deaths, 1100);
        }
        {
            let missions = world.missions.lock().expect("missions");
            assert_eq!(missions.get_value(44, 1, 4), 2, "second Song death increments");
            assert_eq!(missions.get_value(44, 1, 3), 1, "Jin count untouched");
            assert_eq!(missions.get_player_param(44, 1, 0, 1), 2, "slot 0 stays from first round");
            let jin_data = missions.player_data_index(44, 1, jin_pidx as i64);
            assert_eq!(jin_data, 2, "Jin mission data index");
            assert_eq!(missions.get_player_param(44, 1, 2, 1), 1, "killer Jin data index param1 increments");
        }
        with_role(&world, "sjsong", |r| {
            assert_eq!(r.stats.tasks.get(&251), Some(&2), "Song MS_TOTALKO increments again");
            assert!(
                r.pending_msgs.iter().any(|m| m == "<#>Quân Kim SJJin<#>Đánh trọng thương quân Tống SJSong<#>, tổng PK là 1"),
                "killer-branch Msg2MSAll reaches Song: {:?}",
                r.pending_msgs
            );
        });
        with_role(&world, "sjjin", |r| {
            assert_eq!(r.stats.tasks.get(&234), Some(&1), "killer SJKILLPK via TargetOp::Task");
            assert_eq!(r.stats.tasks.get(&250), Some(&1), "killer MS_TOTALPK via TargetOp::Task");
            assert!(
                r.pending_msgs.iter().any(|m| m.contains("Quân Kim SJJin") && m.contains("SJSong")),
                "killer-branch Msg2MSAll reaches Jin: {:?}",
                r.pending_msgs
            );
        });
    }

    #[test]
    fn songjin_timer4_early_cancel_game_over_clears_death_scripts_for_mission_players_only() {
        const HEADER: &str = r"\宋金战场头文件.lua";
        const PK: &str = r"\script\missions\宋金战场pk战\宋金战场pk大战.lua";
        const SONG_DEATH: &str = r"\script\missions\宋金战场pk战\主角死亡.lua";
        const JIN_DEATH: &str = r"\script\missions\宋金战场pk战\主角死亡1.lua";
        let Some(mut world) = test_world() else { return };
        load_real_worlds(&mut world, &[44]);
        {
            let root = world.root.lock().expect("root");
            let txt = root.read_text(r"\settings\RevivePos.ini").expect("RevivePos.ini");
            crate::combat::register_revive_points(crate::combat::parse_revive_points(&txt));
        }
        let _s1 = enter_role(&world, "sjt4a", "SJT4A");
        let _s2 = enter_role(&world, "sjt4b", "SJT4B");
        let _s3 = enter_role(&world, "sjt4out", "SJT4Out");
        for acct in ["sjt4a", "sjt4b", "sjt4out"] {
            with_role(&world, acct, |r| {
                r.world = 44;
                r.x = 31168;
                r.y = 133472;
                r.stats.level = 40;
                r.stats.cash = 10_000;
            });
        }
        with_role(&world, "sjt4out", |r| r.stats.death_script = SONG_DEATH.into());
        let (_, _) = run_role_script(&world, "sjt4a", PK, "InitMission", None).expect("real InitMission");
        for (acct, func, path) in [
            ("sjt4a", "SJ_JoinS", SONG_DEATH),
            ("sjt4b", "SJ_JoinJ", JIN_DEATH),
        ] {
            let (_, snap) = run_role_script(&world, acct, HEADER, func, None)
                .unwrap_or_else(|e| panic!("{func}: {e}"));
            with_role(&world, acct, |r| {
                r.world = snap.world;
                r.x = snap.x;
                r.y = snap.y;
                r.stats = snap.stats;
                assert_eq!(r.stats.death_script, path, "{func} registered death script");
            });
        }
        {
            let missions = world.missions.lock().expect("missions");
            assert_eq!(missions.get_value(44, 1, 1), 1);
            assert_eq!(missions.player_count(44, 1, 1), 1);
            assert_eq!(missions.player_count(44, 1, 2), 1);
            assert!(missions.has_timer(44, 1, 4));
        }
        let mut accounts = world.accounts.lock().expect("accounts");
        let mut closed = false;
        for step in 1..=91u64 {
            let now = 360 * step;
            world.frames.store(now, Ordering::Relaxed);
            tick_mission_timers(&world, &mut accounts, now);
            if !world.missions.lock().expect("missions").contains_mission(44, 1) {
                closed = true;
                assert_eq!(step, 91, "GO_TIME cancel closes at callback 91");
                break;
            }
        }
        drop(accounts);
        assert!(closed, "timer 4 GO_TIME <=10 branch called CloseMission");
        assert!(!world.missions.lock().expect("missions").contains_mission(44, 1));
        with_role(&world, "sjt4a", |r| assert_eq!(r.stats.death_script, "", "GameOver cleared Song death script"));
        with_role(&world, "sjt4b", |r| assert_eq!(r.stats.death_script, "", "GameOver cleared Jin death script"));
        with_role(&world, "sjt4out", |r| {
            assert_eq!(r.stats.death_script, SONG_DEATH, "outside mission player untouched by GameOver loop")
        });
    }

    #[test]
    fn death_script_settle_holds_accounts_lock_until_revive_completes() {
        let Some(mut world) = test_world() else { return };
        let dir = std::env::temp_dir().join(format!("jx-death-race-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("script")).expect("script dir");
        let gate = dir.join("entered");
        let release = dir.join("release");
        let gate_lua = gate.display().to_string().replace('\\', "\\\\");
        let release_lua = release.display().to_string().replace('\\', "\\\\");
        std::fs::write(
            dir.join("script").join("racedeath.lua"),
            format!(
                "function OnDeath()\n\
                 local f = io.open('{gate_lua}', 'w')\n\
                 if f then f:write('1'); f:close() end\n\
                 local stop = os.time() + 10\n\
                 while true do\n\
                   local g = io.open('{release_lua}', 'r')\n\
                   if g then g:close(); break end\n\
                   if os.time() > stop then break end\n\
                 end\n\
                 SetTask(251, 1)\n\
                 end\n"
            ),
        )
        .expect("write death script");
        world.root = Mutex::new(DataRoot::open(&dir).expect("temp root"));
        let _session = enter_role(&world, "race", "Race");
        let id = with_role(&world, "race", |r| {
            r.stats.death_script = r"\script\racedeath.lua".into();
            r.stats.life = 0;
            r.character_id
        });
        let death = PlayerDeath {
            account: "race".into(),
            character_id: id,
            killer_npc_id: 0,
        };
        let world = Arc::new(world);
        let settle_world = Arc::clone(&world);
        let settle = thread::spawn(move || {
            let mut accounts = settle_world.accounts.lock().expect("accounts");
            settle_player_deaths(&settle_world, &mut accounts, vec![death], 1000);
            drop(accounts);
        });
        let deadline = Instant::now() + Duration::from_secs(5);
        while !gate.exists() {
            assert!(Instant::now() < deadline, "OnDeath did not start");
            thread::sleep(Duration::from_millis(1));
        }
        let mut acquired_during_script = false;
        let probe_deadline = Instant::now() + Duration::from_millis(50);
        while Instant::now() < probe_deadline {
            if let Ok(mut accounts) = world.accounts.try_lock() {
                acquired_during_script = true;
                if let Some(role) = accounts.get_mut("race").and_then(|a| a.role.as_mut()) {
                    role.stats.tasks.insert(999, 1);
                }
                drop(accounts);
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        std::fs::write(&release, "1").expect("release");
        settle.join().expect("settle thread");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            !acquired_during_script,
            "accounts lock must stay held while OnDeath runs"
        );
        let (life, life_max, task251, task999) = with_role(&world, "race", |r| {
            (
                r.stats.life,
                r.stats.life_max,
                r.stats.tasks.get(&251).copied(),
                r.stats.tasks.get(&999).copied(),
            )
        });
        assert_eq!(life, life_max, "role revived after settle");
        assert_eq!(task251, Some(1), "OnDeath script ran");
        assert_eq!(task999, None, "client mutation could not interleave");
    }
    #[test]
    fn chest_closes_on_death_revive_before_warp_and_death_script_open_box_stays_closed() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[37]);
        let mut s = enter_game(&world, "boxdeath", "BoxDeath");
        let mut alive = enter_game(&world, "boxalive", "BoxAlive");
        let death_item = world.item_catalog.make_shop_item(0, 5001, 0).expect("item 5001");
        let alive_item = world.item_catalog.make_shop_item(0, 5002, 0).expect("item 5002");
        let (chest_id, cx, cy) = obj_by_script_in(&world, 37, r"\obj\汴京-储物箱1.lua");
        with_role(&world, "boxdeath", |r| {
            (r.world, r.x, r.y) = (37, cx, cy);
            r.stats.bag.push(death_item);
        });
        with_role(&world, "boxalive", |r| {
            (r.world, r.x, r.y) = (37, cx, cy);
            r.stats.bag.push(alive_item);
        });
        let out = command(&format!("obj {chest_id}"), &mut s, &world);
        assert!(out.ends_with("ok obj\n"), "{out}");
        let out = command(&format!("obj {chest_id}"), &mut alive, &world);
        assert!(out.ends_with("ok obj\n"), "{out}");
        with_role(&world, "boxalive", |r| assert!(r.active_box));
        assert!(command("boxput 5002", &mut alive, &world).ends_with("ok boxput 5002\n"));
        with_role(&world, "boxalive", |r| assert!(r.active_box));

        let dir = std::env::temp_dir().join(format!("jx-chest-death-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("script")).expect("mkdir");
        std::fs::write(
            dir.join("script/deathbox.lua"),
            "function OnDeath()\nOpenBox()\nend\n",
        )
        .expect("death script");
        world.root = Mutex::new(DataRoot::open(&dir).expect("temp root"));
        with_role(&world, "boxdeath", |r| {
            r.stats.death_script = r"\script\deathbox.lua".into();
            r.stats.life = 1;
            r.stats.fight_state = 1;
        });
        world.npcs.lock().expect("npcs").push(NpcInstance {
            id: 5_000_001,
            world: 37,
            template: 0,
            name: "killer".into(),
            script: String::new(),
            kind: 0,
            level: 1,
            cur_frame: 0,
            spawn_x: cx,
            spawn_y: cy,
            x: cx,
            y: cy,
            hp: 100,
            hp_max: 100,
            exp: 0,
            ar: 100_000,
            def: 0,
            min_dmg: 5000,
            max_dmg: 5000,
            walk_speed: 0,
            revive_ticks: 360,
            has_drops: false,
            state: NpcState::Stand,
            aggro: Some("boxdeath".into()),
            next_attack_tick: 0,
            patrol_target: None,
            next_patrol_tick: 100_000,
            resist: Default::default(),
            poison: None,
            cast_ai: None,
        });
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            let mut deaths = Vec::new();
            for frame in 1..=400u64 {
                let (_, step_deaths) = tick_world_npcs_with_deaths(&world, &mut accounts, frame);
                if !step_deaths.is_empty() {
                    deaths = step_deaths;
                    break;
                }
            }
            assert_eq!(deaths.len(), 1, "hostile NPC killed the role");
            {
                let role = accounts
                    .get("boxdeath")
                    .and_then(|a| a.role.as_ref())
                    .expect("role");
                assert_eq!(role.stats.life, 0);
                assert!(!role.active_box, "death clears active_box before settle and warp flush");
                assert!(role.pending_warp.is_none());
            }
            settle_player_deaths(&world, &mut accounts, deaths, 1000);
            let role = accounts
                .get("boxdeath")
                .and_then(|a| a.role.as_ref())
                .expect("role");
            assert_eq!(role.stats.life, role.stats.life_max);
            assert!(role.pending_warp.is_some(), "revive warp is pending, not flushed yet");
            assert!(!role.active_box, "revive keeps the box closed");
            assert!(
                !role.pending_events.iter().any(|e| e.contains("box 0") || e.contains("box_end")),
                "OnDeath OpenBox must not open the box while dying: {:?}",
                role.pending_events
            );
            assert!(role.box_pos.is_none());
        }
        assert_eq!(command("boxput 5001", &mut s, &world), "fail no_box\n");
        assert_eq!(command("boxget 5001", &mut s, &world), "fail no_box\n");
        with_role(&world, "boxalive", |r| assert!(r.active_box));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn chest_closes_when_shop_sale_opens_and_reopens_normally() {
        let Some(mut world) = test_world() else { return };
        let real_root = DataRoot::open(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server"),
        )
        .expect("real root");
        load_objs_from_real_maps(&mut world, &[37]);
        let mut s = enter_game(&world, "boxshop", "BoxShop");
        let item = world.item_catalog.make_shop_item(0, 5101, 0).expect("item 5101");
        let (chest_id, cx, cy) = obj_by_script_in(&world, 37, r"\obj\汴京-储物箱1.lua");
        with_role(&world, "boxshop", |r| {
            (r.world, r.x, r.y) = (37, cx, cy);
            r.stats.bag.push(item);
            r.stats.cash = 1000;
        });
        let out = command(&format!("obj {chest_id}"), &mut s, &world);
        assert!(out.ends_with("ok obj\n"), "{out}");
        with_role(&world, "boxshop", |r| assert!(r.active_box));

        let dir = std::env::temp_dir().join(format!("jx-chest-shop-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("script")).expect("mkdir");
        std::fs::write(
            dir.join("script/shopsale.lua"),
            "function main()\nSale(10)\nend\n",
        )
        .expect("sale script");
        std::fs::write(
            dir.join("script/silenttalk.lua"),
            "function main()\nMsg2Player('hi')\nend\n",
        )
        .expect("silent script");
        world.root = Mutex::new(DataRoot::open(&dir).expect("temp root"));
        {
            let mut npcs = world.npcs.lock().expect("npcs");
            let mut sale_npc = script_npc(5_100_001, r"\script\shopsale.lua");
            sale_npc.world = 37;
            sale_npc.x = cx;
            sale_npc.y = cy;
            npcs.push(sale_npc);
            let mut silent_npc = script_npc(5_100_002, r"\script\silenttalk.lua");
            silent_npc.world = 37;
            silent_npc.x = cx;
            silent_npc.y = cy;
            npcs.push(silent_npc);
        }
        let out = command("talk 5100001", &mut s, &world);
        assert!(out.contains("shop 10 "), "{out}");
        assert!(out.ends_with("ok talk\n"), "{out}");
        with_role(&world, "boxshop", |r| {
            assert!(!r.active_box, "opening Sale closes the storage box");
            assert!(r.box_pos.is_none());
            assert_eq!(r.active_sale, Some(10));
        });
        assert_eq!(command("boxput 5101", &mut s, &world), "fail no_box\n");

        world.root = Mutex::new(real_root);
        let out = command(&format!("obj {chest_id}"), &mut s, &world);
        assert!(out.contains("box 0\nbox_end\n"), "{out}");
        assert!(out.ends_with("ok obj\n"), "{out}");
        with_role(&world, "boxshop", |r| assert!(r.active_box));
        assert!(command("boxput 5101", &mut s, &world).ends_with("ok boxput 5101\n"));

        let out = command_with_dev("openshop 10", &mut s, &world, true);
        assert!(out.ends_with("ok openshop 10\n"), "{out}");
        with_role(&world, "boxshop", |r| {
            assert!(!r.active_box, "openshop closes the storage box");
            assert_eq!(r.active_sale, Some(10));
        });
        assert_eq!(command("boxput 5101", &mut s, &world), "fail no_box\n");

        world.root = Mutex::new(DataRoot::open(&dir).expect("temp root"));
        with_role(&world, "boxshop", |r| {
            r.active_box = true;
            r.box_pos = Some((r.world, r.x, r.y));
        });
        let out = command("talk 5100002", &mut s, &world);
        assert!(out.contains("msg hi"), "{out}");
        assert!(out.ends_with("ok talk\n"), "{out}");
        with_role(&world, "boxshop", |r| assert!(!r.active_box, "a dialogless talk closes the box"));

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn role_timer_open_box_opens_box_and_emits_protocol_lines() {
        let Some(mut world) = test_world() else { return };
        let dir = std::env::temp_dir().join(format!("jx-chest-role-timer-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("script")).expect("mkdir");
        std::fs::write(
            dir.join("script/opentimer.lua"),
            "function OnTimer()\nOpenBox()\nStopTimer()\nend\n",
        )
        .expect("timer script");
        world.root = Mutex::new(DataRoot::open(&dir).expect("temp root"));
        world.player_tables.timer_scripts = Arc::new(HashMap::from([(
            9,
            r"\script\opentimer.lua".to_string(),
        )]));
        let mut s = enter_game(&world, "boxtimer", "BoxTimer");
        let item = world.item_catalog.make_shop_item(0, 5201, 0).expect("item 5201");
        with_role(&world, "boxtimer", |r| {
            r.stats.bag.push(item);
            r.stats.timer = Some(crate::player::RoleTimer { id: 9, interval: 10, deadline: 110 });
        });
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            tick_role_timers(&world, &mut accounts, 110);
        }
        with_role(&world, "boxtimer", |r| {
            assert!(r.active_box, "OpenBox from a role timer opens the box");
            assert_eq!(r.box_pos, Some((53, 50432, 100864)));
            assert!(r.stats.timer.is_none());
        });
        let out = command("npcs 50432 100864 600", &mut s, &world);
        assert!(out.contains("box 0\nbox_end\n"), "{out}");
        assert!(command("boxput 5201", &mut s, &world).ends_with("ok boxput 5201\n"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn mission_timer_open_box_opens_box_for_mission_players_in_world() {
        let Some(mut world) = test_world() else { return };
        let dir = std::env::temp_dir().join(format!("jx-chest-mission-timer-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("script")).expect("mkdir");
        std::fs::write(
            dir.join("script/mtbox.lua"),
            "function OnTimer()\nOpenBox()\nStopMissionTimer(1, 9)\nend\n",
        )
        .expect("mission timer script");
        world.root = Mutex::new(DataRoot::open(&dir).expect("temp root"));
        world.player_tables.timer_scripts = Arc::new(HashMap::from([(
            9,
            r"\script\mtbox.lua".to_string(),
        )]));
        let mut sa = enter_game(&world, "mtboxa", "MissionBoxA");
        let _sb = enter_game(&world, "mtboxb", "MissionBoxB");
        let ida = with_role(&world, "mtboxa", |r| r.character_id) as u64;
        let idb = with_role(&world, "mtboxb", |r| {
            r.world = 25;
            r.character_id
        }) as u64;
        {
            let mut missions = world.missions.lock().expect("missions");
            missions.set_value(53, 1, 1, 0);
            missions.start_timer(53, 1, 9, 10, 100);
            missions.add_player(53, 1, ida, 1);
            missions.add_player(53, 1, idb, 1);
        }
        world.frames.store(110, Ordering::Relaxed);
        {
            let mut accounts = world.accounts.lock().expect("accounts");
            tick_mission_timers(&world, &mut accounts, 110);
        }
        with_role(&world, "mtboxa", |r| {
            assert!(r.active_box, "OpenBox from a mission timer opens the box for mission players");
            assert_eq!(r.box_pos, Some((53, 50432, 100864)));
        });
        with_role(&world, "mtboxb", |r| assert!(!r.active_box, "player in another world is untouched"));
        let out = command("npcs 50432 100864 600", &mut sa, &world);
        assert!(out.contains("box 0\nbox_end\n"), "{out}");
        assert!(!world.missions.lock().expect("missions").has_timer(53, 1, 9));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn moving_far_from_box_closes_active_box_but_near_move_keeps_it() {
        let Some(mut world) = test_world() else { return };
        load_objs_from_real_maps(&mut world, &[37]);
        let mut s = enter_game(&world, "boxmove", "BoxMove");
        let first = world.item_catalog.make_shop_item(0, 5301, 0).expect("item 5301");
        let second = world.item_catalog.make_shop_item(0, 5302, 0).expect("item 5302");
        let (chest_id, cx, cy) = obj_by_script_in(&world, 37, r"\obj\汴京-储物箱1.lua");
        let free = |x: i32, y: i32| {
            let ((rx, ry), cell) = jx_data::locate(x, y);
            world
                .obstacles
                .get(&(37, rx, ry))
                .is_some_and(|g| !jx_data::is_blocked(g, cell))
        };
        let near = [(96, 0), (-96, 0), (0, 96), (0, -96), (64, 64), (-64, 64), (64, -64), (-64, -64)]
            .into_iter()
            .map(|(dx, dy)| (cx + dx, cy + dy))
            .find(|&(x, y)| free(x, y))
            .expect("walkable near cell");
        let far = [(256, 0), (-256, 0), (0, 256), (0, -256), (320, 0), (0, 320), (256, 256)]
            .into_iter()
            .map(|(dx, dy)| (cx + dx, cy + dy))
            .find(|&(x, y)| free(x, y))
            .expect("walkable far cell");
        with_role(&world, "boxmove", |r| {
            (r.world, r.x, r.y) = (37, cx, cy);
            r.stats.bag.push(first);
            r.stats.bag.push(second);
        });
        let out = command(&format!("obj {chest_id}"), &mut s, &world);
        assert!(out.ends_with("ok obj\n"), "{out}");
        with_role(&world, "boxmove", |r| {
            assert!(r.active_box);
            assert_eq!(r.box_pos, Some((37, cx, cy)));
        });

        let out = command(&format!("move {} {}", near.0, near.1), &mut s, &world);
        assert!(out.ends_with(&format!("ok move {} {}\n", near.0, near.1)), "{out}");
        with_role(&world, "boxmove", |r| assert!(r.active_box, "near movement keeps the box open"));
        assert!(command("boxput 5301", &mut s, &world).ends_with("ok boxput 5301\n"));

        let out = command(&format!("move {} {}", far.0, far.1), &mut s, &world);
        assert!(out.ends_with(&format!("ok move {} {}\n", far.0, far.1)), "{out}");
        with_role(&world, "boxmove", |r| {
            assert!(!r.active_box, "moving farther than EXEC_DISTANCE closes the box");
            assert!(r.box_pos.is_none());
        });
        assert_eq!(command("boxput 5302", &mut s, &world), "fail no_box\n");

        with_role(&world, "boxmove", |r| (r.x, r.y) = (cx, cy));
        let out = command(&format!("obj {chest_id}"), &mut s, &world);
        assert!(out.contains("box 0\nboxitem 0 5301 "), "{out}");
        assert!(out.ends_with("ok obj\n"), "{out}");
        assert!(command("boxput 5302", &mut s, &world).ends_with("ok boxput 5302\n"));
    }

}
