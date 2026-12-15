//! Monster template loading (`NpcS.txt`), Lua-driven level stat scaling, combat math, and 18 FPS AI.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

use jx_data::{is_blocked, locate, DataRoot, Obstacles, TabFile};

use crate::listen::Account;
use crate::lua_vm::{NpcComputedStats, NpcFormulaParams, NpcLevelScriptEvaluator};
use crate::player::{DamageRange, PlayerTables, PoisonPacket, SkillLevelEffect};
use crate::region::LoadedMap;

pub const MAX_RESIST: i32 = 95;
pub const MIN_HIT_PERCENT: i32 = 5;
pub const MAX_HIT_PERCENT: i32 = 95;

#[derive(Clone, Debug, Default)]
pub struct ResistColumn {
    pub param: String,
    pub max: i32,
}

#[derive(Clone, Debug, Default)]
pub struct ResistParams {
    pub physics: ResistColumn,
    pub cold: ResistColumn,
    pub fire: ResistColumn,
    pub light: ResistColumn,
    pub poison: ResistColumn,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ElementResist {
    pub physics: i32,
    pub cold: i32,
    pub fire: i32,
    pub light: i32,
    pub poison: i32,
}

pub fn effective_resist(current: i32, template_max: i32) -> i32 {
    current.min(template_max).min(MAX_RESIST)
}

pub fn apply_resist(damage: i32, resist: i32) -> i32 {
    (i64::from(damage) * (100 - i64::from(resist)) / 100).clamp(0, i64::from(i32::MAX)) as i32
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoisonState {
    pub damage: i32,
    pub interval: i32,
    pub applied_at: u64,
    pub expires_at: u64,
    pub account: String,
    pub character_id: i64,
}

pub fn receive_poison(
    current: Option<&PoisonState>,
    packet: PoisonPacket,
    now: u64,
    account: &str,
    character_id: i64,
) -> Option<PoisonState> {
    let active = current.and_then(|p| {
        let remaining = p.expires_at.saturating_sub(now);
        (remaining > 0).then_some((p, remaining as i64))
    });
    let (damage, time, interval) = match active {
        None => (i64::from(packet.damage), i64::from(packet.duration), i64::from(packet.interval)),
        Some((p, t1)) => {
            let (d1, c1) = (i64::from(p.damage), i64::from(p.interval));
            let (d2, t2, c2) = (i64::from(packet.damage), i64::from(packet.duration), i64::from(packet.interval));
            if c1 > 0 && c2 > 0 && d1 > 0 && d2 > 0 {
                (
                    ((c1 + c2) * d1 / c1 + (c1 + c2) * d2 / c2) / 2,
                    (t1 * d1 * c2 + t2 * d2 * c1) / (d1 * c2 + d2 * c1),
                    (c1 + c2) / 2,
                )
            } else {
                (d1, t1, c1)
            }
        }
    };
    (time > 0).then(|| PoisonState {
        damage: damage.min(i64::from(i32::MAX)) as i32,
        interval: interval.clamp(1, i64::from(i32::MAX)) as i32,
        applied_at: now,
        expires_at: now.saturating_add(time as u64),
        account: account.to_string(),
        character_id,
    })
}

#[derive(Clone, Debug)]
pub struct PoisonKill {
    pub account: String,
    pub character_id: i64,
    pub npc_id: u32,
    pub exp: i32,
    pub npc_level: i16,
    pub npc_name: String,
    pub npc_world: i32,
    pub npc_x: i32,
    pub npc_y: i32,
    pub has_drops: bool,
    pub script: String,
}

fn tick_poison(
    npc: &mut NpcInstance,
    now: u64,
    accounts: &mut HashMap<String, Account>,
) -> Option<PoisonKill> {
    let poison = npc.poison.as_ref()?;
    if now <= poison.applied_at {
        return None;
    }
    let Some(remaining) = poison.expires_at.checked_sub(now) else {
        npc.poison = None;
        return None;
    };
    let due = remaining % poison.interval.max(1) as u64 == 0;
    let damage = if due { apply_resist(poison.damage, npc.resist.poison) } else { 0 };
    let (account, character_id) = (poison.account.clone(), poison.character_id);
    if remaining == 0 {
        npc.poison = None;
    }
    if damage <= 0 {
        return None;
    }
    npc.hp = (npc.hp - damage).max(0);
    if let Some(role) = accounts
        .get_mut(&account)
        .and_then(|a| a.role.as_mut())
        .filter(|r| r.character_id == character_id)
    {
        role.pending_events.push(format!("hit {} {damage} {} {}", npc.id, npc.hp, npc.hp_max));
    }
    if npc.hp > 0 {
        return None;
    }
    npc.state = NpcState::Dead {
        death_tick: now,
        revive_at: now + npc.revive_ticks,
    };
    npc.aggro = None;
    npc.poison = None;
    Some(PoisonKill {
        account,
        character_id,
        npc_id: npc.id,
        exp: npc.exp,
        npc_level: npc.level,
        npc_name: npc.name.clone(),
        npc_world: npc.world,
        npc_x: npc.x,
        npc_y: npc.y,
        has_drops: npc.has_drops,
        script: npc.script.clone(),
    })
}

#[derive(Clone, Debug)]
pub struct NpcTemplate {
    pub name: String,
    pub kind: i16,
    pub action_script: String,
    pub level_script: String,
    pub params: NpcFormulaParams,
    pub walk_speed: i32,
    pub revive_ticks: u64,
    pub has_drops: bool,
    pub resist: ResistParams,
}

#[derive(Default)]
pub struct NpcTemplateTable {
    rows: Vec<NpcTemplate>,
}

fn resist_column(tab: &TabFile, row: usize, col: &str) -> ResistColumn {
    ResistColumn {
        param: tab.get(row, col).unwrap_or("").trim().to_string(),
        max: tab.get_int(row, &format!("{col}Max"), 0),
    }
}

fn col_f64(tab: &TabFile, row: usize, col: &str, default: f64) -> f64 {
    tab.get(row, col)
        .and_then(|s| s.trim().parse::<f64>().ok())
        .unwrap_or(default)
}

impl NpcTemplateTable {
    pub fn load(root: &DataRoot) -> Self {
        let Ok(txt) = root.read_text(r"\settings\NpcS.txt") else {
            return Self::default();
        };
        let tab = TabFile::parse(&txt);
        let mut rows = Vec::with_capacity(tab.data_rows());
        for row in 2..=tab.height() {
            let name = tab.get(row, "Name").unwrap_or("").trim().to_string();
            let kind = tab.get_int(row, "Kind", 0) as i16;
            let action_script = tab.get(row, "ActionScript").unwrap_or("").trim().to_string();
            let level_script = tab.get(row, "LevelScript").unwrap_or("").trim().to_string();
            let walk_speed = tab.get_int(row, "WalkSpeed", 4);
            let revive_frame = tab.get_int(row, "ReviveFrame", 0);
            let has_drops = !tab.get(row, "DropRateFile").unwrap_or("").trim().is_empty();
            let revive_ticks = if revive_frame > 0 {
                (revive_frame as u64).max(180)
            } else if walk_speed == 0 {
                // Training dummies (ReviveFrame=0, static) respawn quickly for Võ Sư quest
                27
            } else {
                360
            };
            let params = NpcFormulaParams {
                exp_param: col_f64(&tab, row, "ExpParam", 100.0),
                exp_p1: col_f64(&tab, row, "ExpParam1", 0.0),
                exp_p2: col_f64(&tab, row, "ExpParam2", 0.0),
                exp_p3: col_f64(&tab, row, "ExpParam3", 0.0),
                life_param: col_f64(&tab, row, "LifeParam", 100.0),
                life_p1: col_f64(&tab, row, "LifeParam1", 0.0),
                life_p2: col_f64(&tab, row, "LifeParam2", 0.0),
                life_p3: col_f64(&tab, row, "LifeParam3", 100.0),
                ar_param: col_f64(&tab, row, "ARParam", 100.0),
                ar_p1: col_f64(&tab, row, "ARParam1", 0.0),
                ar_p2: col_f64(&tab, row, "ARParam2", 0.0),
                ar_p3: col_f64(&tab, row, "ARParam3", 10.0),
                def_param: col_f64(&tab, row, "DefenseParam", 100.0),
                def_p1: col_f64(&tab, row, "DefenseParam1", 0.0),
                def_p2: col_f64(&tab, row, "DefenseParam2", 0.0),
                def_p3: col_f64(&tab, row, "DefenseParam3", 0.0),
                min_dmg_param: col_f64(&tab, row, "MinDamageParam", 100.0),
                min_dmg_p1: col_f64(&tab, row, "MinDamageParam1", 0.0),
                min_dmg_p2: col_f64(&tab, row, "MinDamageParam2", 0.0),
                min_dmg_p3: col_f64(&tab, row, "MinDamageParam3", 0.0),
                max_dmg_param: col_f64(&tab, row, "MaxDamageParam", 100.0),
                max_dmg_p1: col_f64(&tab, row, "MaxDamageParam1", 0.0),
                max_dmg_p2: col_f64(&tab, row, "MaxDamageParam2", 0.0),
                max_dmg_p3: col_f64(&tab, row, "MaxDamageParam3", 0.0),
            };
            let resist = ResistParams {
                physics: resist_column(&tab, row, "PhysicsResist"),
                cold: resist_column(&tab, row, "ColdResist"),
                fire: resist_column(&tab, row, "FireResist"),
                light: resist_column(&tab, row, "LightResist"),
                poison: resist_column(&tab, row, "PoisonResist"),
            };
            rows.push(NpcTemplate {
                name,
                resist,
                kind,
                action_script,
                level_script,
                params,
                walk_speed,
                revive_ticks,
                has_drops,
            });
        }
        Self { rows }
    }

    pub fn get(&self, template_id: i32) -> Option<&NpcTemplate> {
        usize::try_from(template_id).ok().and_then(|idx| self.rows.get(idx))
    }

    pub fn find_by_name(&self, name: &str) -> Option<i32> {
        let target = name.trim();
        self.rows
            .iter()
            .position(|row| row.name == target)
            .and_then(|idx| i32::try_from(idx).ok())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcState {
    Stand,
    Walk,
    Attack { until: u64 },
    Hurt { until: u64 },
    Dead { death_tick: u64, revive_at: u64 },
}

impl NpcState {
    pub fn protocol_name(&self) -> &'static str {
        match self {
            Self::Stand => "stand",
            Self::Walk => "walk",
            Self::Attack { .. } => "attack",
            Self::Hurt { .. } => "hurt",
            Self::Dead { .. } => "dead",
        }
    }

    pub fn is_dead(&self) -> bool {
        matches!(self, Self::Dead { .. })
    }
}

#[derive(Clone, Debug)]
pub struct NpcInstance {
    pub id: u32,
    pub world: i32,
    pub template: i32,
    pub name: String,
    pub script: String,
    pub kind: i16,
    pub level: i16,
    pub cur_frame: i16,
    pub spawn_x: i32,
    pub spawn_y: i32,
    pub x: i32,
    pub y: i32,
    pub hp: i32,
    pub hp_max: i32,
    pub exp: i32,
    pub ar: i32,
    pub def: i32,
    pub min_dmg: i32,
    pub max_dmg: i32,
    pub walk_speed: i32,
    pub revive_ticks: u64,
    pub has_drops: bool,
    pub state: NpcState,
    pub aggro: Option<String>,
    pub next_attack_tick: u64,
    pub patrol_target: Option<(i32, i32)>,
    pub next_patrol_tick: u64,
    pub resist: ElementResist,
    pub poison: Option<PoisonState>,
}

impl NpcInstance {
    pub fn visible_at(&self, now: u64) -> bool {
        match self.state {
            NpcState::Dead { death_tick, revive_at } => {
                let linger = if revive_at.saturating_sub(death_tick) <= 36 { 10 } else { 45 };
                now.saturating_sub(death_tick) <= linger
            }
            _ => true,
        }
    }
}

pub type RevivePoints = HashMap<(i32, i32), (i32, i32)>;

/// `\settings\RevivePos.ini`: `[world_id]` sections, `region=a,b`, then `index=x,y` (scene units).
/// The saved `rev_pos = (world_id, index)` is looked up exactly as `KSubWorldSet::GetRevivalPosFromId` does.
pub fn parse_revive_points(txt: &str) -> RevivePoints {
    let mut out = RevivePoints::new();
    let mut world: Option<i32> = None;
    for line in txt.lines() {
        let line = line.trim();
        if let Some(sec) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            world = sec.trim().parse().ok();
            continue;
        }
        let (Some(w), Some((k, v))) = (world, line.split_once('=')) else {
            continue;
        };
        let (Ok(idx), Some((xs, ys))) = (k.trim().parse::<i32>(), v.split_once(',')) else {
            continue;
        };
        if let (Ok(x), Ok(y)) = (xs.trim().parse::<i32>(), ys.trim().parse::<i32>()) {
            out.insert((w, idx), (x, y));
        }
    }
    out
}

fn revive_registry() -> &'static Mutex<RevivePoints> {
    static REGISTRY: OnceLock<Mutex<RevivePoints>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(RevivePoints::new()))
}

pub fn register_revive_points(points: RevivePoints) {
    revive_registry().lock().expect("revive points").extend(points);
}

pub fn revive_point(rev_pos: (i32, i32)) -> Option<(i32, i32)> {
    revive_registry().lock().expect("revive points").get(&rev_pos).copied()
}

/// Saved revive point if its world is loaded and the point is walkable; `None` means use the old fallback.
pub(crate) fn resolve_revive_target(
    rev_pos: (i32, i32),
    loaded_worlds: &HashMap<i32, (i32, i32)>,
    obstacles: &HashMap<(i32, i32, i32), Obstacles>,
) -> Option<(i32, i32, i32)> {
    let (x, y) = revive_point(rev_pos)?;
    let world = rev_pos.0;
    (loaded_worlds.contains_key(&world) && walkable(obstacles, world, x, y)).then_some((world, x, y))
}

pub fn build_npcs(root: &DataRoot, maps: &[LoadedMap], templates: &NpcTemplateTable) -> Vec<NpcInstance> {
    if let Ok(txt) = root.read_text(r"\settings\RevivePos.ini") {
        register_revive_points(parse_revive_points(&txt));
    }
    let mut eval = NpcLevelScriptEvaluator::new(root);
    let mut cache: HashMap<(i32, i16), NpcComputedStats> = HashMap::new();
    let mut resist_cache: HashMap<(i32, i16), ElementResist> = HashMap::new();
    let mut out = Vec::new();
    let mut next_id: u32 = 1;

    for map in maps {
        for s in &map.npcs {
            let tpl = templates.get(s.template);
            let kind = if s.kind != 0 {
                s.kind
            } else {
                tpl.map(|t| t.kind).unwrap_or(0)
            };
            let lv = s.level.max(1);
            let stats = if kind == 0 {
                *cache.entry((s.template, lv)).or_insert_with(|| {
                    if let Some(t) = tpl {
                        eval.eval(&t.level_script, lv as i32, &t.params)
                    } else {
                        NpcComputedStats {
                            hp_max: 50,
                            exp: 100,
                            ar: 20,
                            def: 10,
                            min_dmg: 2,
                            max_dmg: 3,
                        }
                    }
                })
            } else {
                NpcComputedStats {
                    hp_max: 100,
                    exp: 0,
                    ar: 0,
                    def: 0,
                    min_dmg: 0,
                    max_dmg: 0,
                }
            };
            let resist = match tpl {
                Some(t) if kind == 0 => *resist_cache
                    .entry((s.template, lv))
                    .or_insert_with(|| eval.eval_resist(&t.level_script, lv as i32, &t.resist)),
                _ => ElementResist::default(),
            };
            out.push(NpcInstance {
                id: next_id,
                world: map.id,
                template: s.template,
                name: s.name.clone(),
                script: s.script.clone(),
                kind,
                level: lv,
                cur_frame: s.cur_frame,
                spawn_x: s.x,
                spawn_y: s.y,
                x: s.x,
                y: s.y,
                hp: stats.hp_max,
                hp_max: stats.hp_max,
                exp: stats.exp,
                ar: stats.ar,
                def: stats.def,
                min_dmg: stats.min_dmg,
                max_dmg: stats.max_dmg,
                walk_speed: tpl.map(|t| t.walk_speed).unwrap_or(4),
                revive_ticks: tpl.map(|t| t.revive_ticks).unwrap_or(960),
                has_drops: tpl.is_some_and(|t| t.has_drops),
                state: NpcState::Stand,
                aggro: None,
                next_attack_tick: 0,
                patrol_target: None,
                next_patrol_tick: 18 + ((next_id as u64 * 17) % 108),
                resist,
                poison: None,
            });
            next_id += 1;
        }
    }
    out
}

pub fn build_dynamic_npc(
    id: u32,
    template_id: i32,
    level: i32,
    world: i32,
    x: i32,
    y: i32,
    root: &DataRoot,
    templates: &NpcTemplateTable,
) -> Option<NpcInstance> {
    let tpl = templates.get(template_id)?;
    let lv = level.max(1).min(i16::MAX as i32) as i16;
    let mut eval = NpcLevelScriptEvaluator::new(root);
    let resist = if tpl.kind == 0 {
        eval.eval_resist(&tpl.level_script, lv as i32, &tpl.resist)
    } else {
        ElementResist::default()
    };
    let stats = if tpl.kind == 0 {
        eval.eval(&tpl.level_script, lv as i32, &tpl.params)
    } else {
        NpcComputedStats {
            hp_max: 100,
            exp: 0,
            ar: 0,
            def: 0,
            min_dmg: 0,
            max_dmg: 0,
        }
    };
    Some(NpcInstance {
        id,
        world,
        template: template_id,
        name: tpl.name.clone(),
        script: tpl.action_script.clone(),
        kind: tpl.kind,
        level: lv,
        cur_frame: 0,
        spawn_x: x,
        spawn_y: y,
        x,
        y,
        hp: stats.hp_max,
        hp_max: stats.hp_max,
        exp: stats.exp,
        ar: stats.ar,
        def: stats.def,
        min_dmg: stats.min_dmg,
        max_dmg: stats.max_dmg,
        walk_speed: tpl.walk_speed,
        revive_ticks: tpl.revive_ticks,
        has_drops: tpl.has_drops,
        state: NpcState::Stand,
        aggro: None,
        next_attack_tick: 0,
        patrol_target: None,
        next_patrol_tick: 18 + ((id as u64 * 17) % 108),
        resist,
        poison: None,
    })
}

pub fn rng_percent(seed: u64) -> i32 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z % 100) as i32
}

pub fn hit_percent(ar: i32, def: i32) -> i32 {
    (ar * 100 / (ar + def).max(1)).clamp(MIN_HIT_PERCENT, MAX_HIT_PERCENT)
}

pub fn check_hit_target(ar: i32, def: i32, seed: u64) -> bool {
    rng_percent(seed) < hit_percent(ar, def)
}

pub fn damage_roll(min_dmg: i32, max_dmg: i32, seed: u64) -> i32 {
    let lo = min_dmg.max(1);
    let hi = max_dmg.max(lo);
    if hi == lo {
        return lo;
    }
    let span = (hi - lo) as u64;
    let mut z = seed.wrapping_add(0xD6E8_FEB8_6659_FD93);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z ^= z >> 27;
    lo + (z % span) as i32
}

/// Immediate damage of an active skill with a script formula, as `KNpc::AppendSkillEffect` +
/// `KNpc::ReceiveDamage`: one roll per packet, every packet (physical included) reduced by
/// the target's resistance after its roll, the poison packet's `nValue[0]` dealt once on hit. The character's physical
/// base only enters when the skill has `physicsenhance_p`. The first script range rolls on
/// `seed` itself so single-packet skills keep their previous rolls.
pub fn skill_formula_damage(
    effect: &SkillLevelEffect,
    base_min: i32,
    base_max: i32,
    resist: &ElementResist,
    seed: u64,
) -> i32 {
    let mut total = match effect.phys_enhance_pct {
        Some(pct) => {
            let scale = |v: i32| ((v as i64) * (100 + pct as i64) / 100) as i32;
            apply_resist(
                damage_roll(scale(base_min), scale(base_max), seed ^ 0xA55A),
                resist.physics,
            )
        }
        None => 0,
    };
    let packets: [(DamageRange, i32, u64); 4] = [
        (effect.physics, resist.physics, 0x9117),
        (effect.cold, resist.cold, 0xC01D),
        (effect.fire, resist.fire, 0xF12E),
        (effect.light, resist.light, 0x116E),
    ];
    let mut first = true;
    for (range, res, salt) in packets {
        if range.max <= 0 {
            continue;
        }
        let roll = damage_roll(range.min, range.max, if first { seed } else { seed ^ salt });
        first = false;
        total = total.saturating_add(apply_resist(roll, res));
    }
    if let Some(poison) = effect.poison {
        total = total.saturating_add(apply_resist(poison.damage, resist.poison));
    }
    total
}

pub fn scene_dist(ax: i32, ay: i32, bx: i32, by: i32) -> f64 {
    let dx = (ax - bx) as f64;
    let dy = (ay - by) as f64;
    (dx * dx + dy * dy).sqrt()
}

fn walkable(obstacles: &HashMap<(i32, i32, i32), Obstacles>, world: i32, x: i32, y: i32) -> bool {
    let ((rx, ry), cell) = locate(x, y);
    obstacles
        .get(&(world, rx, ry))
        .is_some_and(|g| !is_blocked(g, cell))
}

fn step_toward(
    x: i32,
    y: i32,
    gx: i32,
    gy: i32,
    speed: i32,
    world: i32,
    obstacles: &HashMap<(i32, i32, i32), Obstacles>,
    allow_unblock: bool,
) -> Option<(i32, i32)> {
    let dx = (gx - x) as f64;
    let dy = (gy - y) as f64;
    let dist = (dx * dx + dy * dy).sqrt();
    if dist < 1.0 {
        return None;
    }
    let step = (speed.max(1) as f64).min(dist);
    let nx = x + (dx / dist * step).round() as i32;
    let ny = y + (dy / dist * step).round() as i32;
    if walkable(obstacles, world, nx, ny) {
        Some((nx, ny))
    } else if nx != x && walkable(obstacles, world, nx, y) {
        Some((nx, y))
    } else if ny != y && walkable(obstacles, world, x, ny) {
        Some((x, ny))
    } else if allow_unblock && walkable(obstacles, world, gx, gy) {
        Some((nx, ny))
    } else {
        None
    }
}

/// Advances all NPC state machines at 18 FPS. Lock order caller MUST keep: `accounts` before `npcs`.
pub fn tick_npcs(
    now: u64,
    accounts: &mut HashMap<String, Account>,
    npcs: &mut [NpcInstance],
    obstacles: &HashMap<(i32, i32, i32), Obstacles>,
    loaded_worlds: &HashMap<i32, (i32, i32)>,
    safe_zones: &HashMap<i32, HashSet<(i32, i32)>>,
    tables: &PlayerTables,
) -> Vec<PoisonKill> {
    let mut poison_kills = Vec::new();
    for npc in npcs.iter_mut() {
        if !npc.state.is_dead() {
            if let Some(kill) = tick_poison(npc, now, accounts) {
                poison_kills.push(kill);
                continue;
            }
        }
        match npc.state {
            NpcState::Dead { revive_at, .. } => {
                if now >= revive_at {
                    npc.hp = npc.hp_max;
                    npc.x = npc.spawn_x;
                    npc.y = npc.spawn_y;
                    npc.aggro = None;
                    npc.patrol_target = None;
                    npc.poison = None;
                    npc.next_patrol_tick = now + 54;
                    npc.state = NpcState::Stand;
                }
                continue;
            }
            NpcState::Hurt { until } | NpcState::Attack { until } => {
                if now >= until {
                    npc.state = NpcState::Stand;
                } else {
                    continue;
                }
            }
            NpcState::Stand | NpcState::Walk => {}
        }

        if npc.kind != 0 {
            continue;
        }

        if let Some(ref acct) = npc.aggro.clone() {
            npc.patrol_target = None;
            if npc.max_dmg <= 0 {
                npc.aggro = None;
                continue;
            }
            let target = accounts
                .get_mut(acct)
                .and_then(|a| a.role.as_mut())
                .filter(|r| {
                    r.world == npc.world
                        && r.stats.fight_state != 0
                        && scene_dist(r.x, r.y, npc.spawn_x, npc.spawn_y) <= 550.0
                });
            let Some(role) = target else {
                npc.aggro = None;
                continue;
            };
            let dist = scene_dist(npc.x, npc.y, role.x, role.y);
            if dist <= 112.0 {
                if now >= npc.next_attack_tick {
                    npc.next_attack_tick = now + 22;
                    npc.state = NpcState::Attack { until: now + 10 };
                    role.last_combat_tick = now;
                    let seed = now ^ ((npc.id as u64) << 16);
                    if check_hit_target(npc.ar, role.stats.defense(), seed) {
                        let dmg = apply_resist(
                            damage_roll(npc.min_dmg, npc.max_dmg, seed ^ 0x55AA),
                            role.stats.resistances(tables).0,
                        );
                        role.stats.life = (role.stats.life - dmg).max(0);
                        if role.stats.move_state == crate::player::MoveState::Sit {
                            role.stats.move_state = crate::player::MoveState::Stand;
                        }
                        role.pending_events.push(format!("phit {} {dmg}", npc.id));
                        role.stat_dirty = true;
                        if role.stats.life <= 0 {
                            let (dw, sx, sy) =
                                resolve_revive_target(role.stats.rev_pos, loaded_worlds, obstacles)
                                    .unwrap_or_else(|| {
                                        let (fx, fy) = loaded_worlds
                                            .get(&role.world)
                                            .copied()
                                            .unwrap_or((role.x, role.y));
                                        (role.world, fx, fy)
                                    });
                            role.world = dw;
                            role.x = sx;
                            role.y = sy;
                            role.stats.fight_state = 0;
                            role.stats.life = role.stats.life_max;
                            role.stats.mana = role.stats.mana_max;
                            role.stats.stamina = role.stats.stamina_max;
                            role.pending_msgs.push("Bạn bị trọng thương và đã hồi thành!".into());
                            role.pending_warp = Some((dw, sx, sy));
                            role.save_pending = true;
                            npc.aggro = None;
                        }
                    } else {
                        role.pending_events.push(format!("pmiss {}", npc.id));
                    }
                }
            } else if let Some((nx, ny)) = step_toward(
                npc.x,
                npc.y,
                role.x,
                role.y,
                npc.walk_speed.max(5),
                npc.world,
                obstacles,
                true,
            ) {
                let enters_safe = safe_zones
                    .get(&npc.world)
                    .is_some_and(|s| s.contains(&(nx.div_euclid(32), ny.div_euclid(32))));
                if enters_safe {
                    npc.aggro = None;
                    npc.state = NpcState::Stand;
                } else {
                    npc.x = nx;
                    npc.y = ny;
                    npc.state = NpcState::Walk;
                }
            } else {
                npc.state = NpcState::Stand;
            }
        } else if npc.walk_speed > 0 && npc.max_dmg > 0 {
            if npc.patrol_target.is_none() && now >= npc.next_patrol_tick {
                let s = now ^ ((npc.id as u64).wrapping_mul(0x9E37_79B9));
                let ox = (rng_percent(s) * 256 / 100) - 128;
                let oy = (rng_percent(s ^ 0x5A5A_A5A5) * 256 / 100) - 128;
                let px = npc.spawn_x + ox;
                let py = npc.spawn_y + oy;
                let in_safe = safe_zones
                    .get(&npc.world)
                    .is_some_and(|sz| sz.contains(&(px.div_euclid(32), py.div_euclid(32))));
                if !in_safe && walkable(obstacles, npc.world, px, py) && ox.abs().max(oy.abs()) >= 32 {
                    npc.patrol_target = Some((px, py));
                } else {
                    npc.next_patrol_tick = now + 54;
                }
            }
            if let Some((gx, gy)) = npc.patrol_target {
                let spd = npc.walk_speed.max(3);
                if scene_dist(npc.x, npc.y, gx, gy) <= spd as f64 {
                    npc.patrol_target = None;
                    npc.state = NpcState::Stand;
                    npc.next_patrol_tick = now + 72 + (rng_percent(now ^ npc.id as u64) as u64 % 72);
                } else if let Some((nx, ny)) = step_toward(npc.x, npc.y, gx, gy, spd, npc.world, obstacles, false) {
                    let enters_safe = safe_zones
                        .get(&npc.world)
                        .is_some_and(|s| s.contains(&(nx.div_euclid(32), ny.div_euclid(32))));
                    if enters_safe {
                        npc.patrol_target = None;
                        npc.state = NpcState::Stand;
                        npc.next_patrol_tick = now + 90;
                    } else {
                        npc.x = nx;
                        npc.y = ny;
                        npc.state = NpcState::Walk;
                    }
                } else {
                    npc.patrol_target = None;
                    npc.state = NpcState::Stand;
                    npc.next_patrol_tick = now + 54;
                }
            }
        } else if npc.x != npc.spawn_x || npc.y != npc.spawn_y {
            if let Some((nx, ny)) = step_toward(
                npc.x,
                npc.y,
                npc.spawn_x,
                npc.spawn_y,
                npc.walk_speed.max(5),
                npc.world,
                obstacles,
                false,
            ) {
                npc.x = nx;
                npc.y = ny;
                npc.state = NpcState::Walk;
            } else {
                npc.x = npc.spawn_x;
                npc.y = npc.spawn_y;
                npc.state = NpcState::Stand;
            }
        }
    }
    poison_kills
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::listen::{Account, Role};
    use crate::player::CharacterStats;
    use std::path::Path;

    #[test]
    fn skill_formula_damage_groups_follow_append_skill_effect() {
        let none = ElementResist::default();
        let fire = DamageRange { min: 20, max: 75 };
        let flat = SkillLevelEffect {
            cost: Some(12),
            fire,
            ..Default::default()
        };
        let enhance = SkillLevelEffect {
            cost: Some(16),
            phys_enhance_pct: Some(75),
            ..Default::default()
        };
        let both = SkillLevelEffect {
            fire,
            phys_enhance_pct: Some(75),
            ..Default::default()
        };
        for seed in 0..500u64 {
            for (bmin, bmax) in [(10, 10), (10, 30), (100, 140)] {
                let d = skill_formula_damage(&flat, bmin, bmax, &none, seed);
                assert_eq!(d, damage_roll(20, 75, seed), "flat ignores base {seed}");
                assert!((20..75).contains(&d), "flat rolls half-open: {d}");
                let e = skill_formula_damage(&enhance, bmin, bmax, &none, seed);
                let (slo, shi) = (bmin * 175 / 100, bmax * 175 / 100);
                if shi > slo {
                    assert!((slo..shi).contains(&e), "enhance rolls in [scaled_min, scaled_max): {e}");
                } else {
                    assert_eq!(e, slo);
                }
                let b = skill_formula_damage(&both, bmin, bmax, &none, seed);
                assert_eq!(b, e + damage_roll(20, 75, seed), "enhance + script flat");
            }
        }
        assert_eq!(skill_formula_damage(&enhance, 20, 20, &none, 7), 35);
    }

    #[test]
    fn element_resist_is_loaded_from_real_npcs_txt_by_level_and_capped() {
        let Some(root) = open_root() else { return };
        let table = NpcTemplateTable::load(&root);
        let mut eval = NpcLevelScriptEvaluator::new(&root);
        let mut at = |name: &str, level: i32| {
            let tpl = table.get(table.find_by_name(name).expect(name)).unwrap();
            assert_eq!(tpl.kind, 0, "{name}");
            eval.eval_resist(&tpl.level_script, level, &tpl.resist)
        };
        let expect = |cold, fire, light, poison| (cold, fire, light, poison);
        let mut elements = |name: &str, level: i32| {
            let r = at(name, level);
            (r.cold, r.fire, r.light, r.poison)
        };
        assert_eq!(elements("白虎", 20), expect(10, 19, 0, 10));
        assert_eq!(elements("白虎", 100), expect(50, 90, 0, 50));
        assert_eq!(elements("金钱豹", 21), expect(0, 10, 10, 10));
        assert_eq!(elements("蜘蛛", 10), expect(0, 0, 0, 8));
        assert_eq!(elements("铜人", 100), expect(95, 95, 95, 95));
        assert_eq!(elements("练功木桩", 50), expect(0, 0, 0, 0));
    }

    #[test]
    fn physics_resist_is_loaded_from_real_npcs_txt_and_applied_after_the_roll() {
        let Some(root) = open_root() else { return };
        let table = NpcTemplateTable::load(&root);
        let mut eval = NpcLevelScriptEvaluator::new(&root);
        let mut at = |name: &str, level: i32| {
            let tpl = table.get(table.find_by_name(name).expect(name)).unwrap();
            assert_eq!(tpl.kind, 0, "{name}");
            eval.eval_resist(&tpl.level_script, level, &tpl.resist)
        };
        for (name, level, physics) in [
            ("金钱豹", 20, 19),
            ("金钱豹", 100, 90),
            ("东北虎", 20, 10),
            ("白虎", 20, 10),
            ("狐狸", 20, 10),
            ("东北虎", 200, 75),
            ("蜘蛛", 20, 0),
            ("练功木桩", 50, 0),
        ] {
            assert_eq!(at(name, level).physics, physics, "{name} lv{level}");
        }

        let resist = at("金钱豹", 20);
        let flat = SkillLevelEffect {
            physics: DamageRange { min: 20, max: 75 },
            ..Default::default()
        };
        let enhance = SkillLevelEffect {
            phys_enhance_pct: Some(75),
            ..Default::default()
        };
        let poison_only = SkillLevelEffect {
            poison: Some(PoisonPacket { damage: 7, duration: 100, interval: 10 }),
            ..Default::default()
        };
        for seed in 0..500u64 {
            let r = damage_roll(20, 75, seed);
            assert_eq!(skill_formula_damage(&flat, 999, 999, &resist, seed), r * 81 / 100);
            let r = damage_roll(100 * 175 / 100, 140 * 175 / 100, seed ^ 0xA55A);
            assert_eq!(skill_formula_damage(&enhance, 100, 140, &resist, seed), r * 81 / 100);
            assert_eq!(
                skill_formula_damage(&poison_only, 100, 140, &resist, seed),
                apply_resist(7, resist.poison)
            );
        }
    }

    #[test]
    fn resist_formula_matches_calc_damage_integer_math() {
        assert_eq!(apply_resist(61, 0), 61);
        assert_eq!(apply_resist(61, 19), 49);
        assert_eq!(apply_resist(61, 95), 3);
        assert_eq!(apply_resist(19, 95), 0);
        assert_eq!(apply_resist(61, -15), 70);
        assert_eq!(apply_resist(7, -50), 10);
        assert_eq!(effective_resist(38, 75), 38);
        assert_eq!(effective_resist(80, 75), 75);
        assert_eq!(effective_resist(99, 120), 95);
        assert_eq!(effective_resist(38, 0), 0);
        assert_eq!(effective_resist(-15, 75), -15);
    }

    #[test]
    fn each_packet_uses_its_own_resistance() {
        let fixed = |v| DamageRange { min: v, max: v + 1 };
        let effect = SkillLevelEffect {
            physics: fixed(10),
            cold: fixed(30),
            fire: fixed(40),
            light: fixed(20),
            poison: Some(PoisonPacket { damage: 7, duration: 100, interval: 10 }),
            ..Default::default()
        };
        let resist = ElementResist { physics: 30, cold: 10, fire: 19, light: -15, poison: 50 };
        for seed in 0..50 {
            assert_eq!(skill_formula_damage(&effect, 999, 999, &resist, seed), 7 + 27 + 32 + 23 + 3);
            assert_eq!(skill_formula_damage(&effect, 999, 999, &ElementResist::default(), seed), 107);
        }
    }

    #[test]
    fn receive_poison_sets_then_merges_like_receive_damage() {
        let packet = |damage, duration, interval| PoisonPacket { damage, duration, interval };
        let fresh = receive_poison(None, packet(4, 180, 18), 100, "a", 1).unwrap();
        assert_eq!((fresh.damage, fresh.interval, fresh.expires_at), (4, 18, 280));
        let same = receive_poison(Some(&fresh), packet(4, 180, 18), 140, "b", 2).unwrap();
        assert_eq!((same.damage, same.interval, same.expires_at - 140), (8, 18, 160));
        assert_eq!((same.account.as_str(), same.character_id), ("b", 2));
        let base = PoisonState { damage: 2, interval: 15, expires_at: 200, ..fresh.clone() };
        let mixed = receive_poison(Some(&base), packet(7, 200, 5), 100, "a", 1).unwrap();
        assert_eq!((mixed.damage, mixed.interval, mixed.expires_at - 100), (15, 10, 191));
        let expired = receive_poison(Some(&fresh), packet(3, 50, 5), 280, "a", 1).unwrap();
        assert_eq!((expired.damage, expired.interval, expired.expires_at), (3, 5, 330));
        assert!(receive_poison(None, packet(3, 0, 5), 10, "a", 1).is_none());
    }

    #[test]
    fn poison_ticks_on_remaining_time_multiples_through_hurt_state_and_clears() {
        let Some(root) = open_root() else { return };
        let tables = PlayerTables::load(&root);
        let (loaded, obstacles) = two_world_setup();
        let safe = HashMap::new();
        let mut accounts: HashMap<String, Account> = HashMap::new();
        let mut npc = make_npc(0);
        npc.aggro = None;
        npc.max_dmg = 0;
        npc.x = npc.spawn_x;
        npc.y = npc.spawn_y;
        npc.hp = 1000;
        npc.hp_max = 1000;
        npc.resist.poison = 19;
        npc.state = NpcState::Hurt { until: 10_000 };
        npc.poison = receive_poison(None, PoisonPacket { damage: 11, duration: 100, interval: 15 }, 500, "gone", 1);
        let mut npcs = vec![npc];
        let mut losses = Vec::new();
        for now in 500..=800u64 {
            let before = npcs[0].hp;
            assert!(tick_npcs(now, &mut accounts, &mut npcs, &obstacles, &loaded, &safe, &tables).is_empty());
            if npcs[0].hp != before {
                losses.push((now - 500, before - npcs[0].hp));
            }
        }
        assert_eq!(losses, [10, 25, 40, 55, 70, 85, 100].map(|t| (t, 8)));
        assert!(npcs[0].poison.is_none());
    }

    #[test]
    fn hit_percent_clamps_to_cpp_min_max_and_check_hit_target_uses_it() {
        assert_eq!(hit_percent(0, 100), 5);
        assert_eq!(hit_percent(4, 96), 5);
        assert_eq!(hit_percent(5, 95), 5);
        assert_eq!(hit_percent(6, 94), 6);
        assert_eq!(hit_percent(15, 85), 15);
        assert_eq!(hit_percent(29, 71), 29);
        assert_eq!(hit_percent(30, 70), 30);
        assert_eq!(hit_percent(40, 60), 40);
        assert_eq!(hit_percent(95, 5), 95);
        assert_eq!(hit_percent(100, 0), 95);
        let seed_with = |want: i32| (0..10_000u64).find(|&s| rng_percent(s) == want).unwrap();
        let below5 = seed_with(4);
        let at5 = seed_with(5);
        assert!(check_hit_target(0, 100, below5));
        assert!(!check_hit_target(0, 100, at5));
        let below15 = seed_with(14);
        let at15 = seed_with(15);
        let between = seed_with(20);
        assert!(check_hit_target(15, 85, below15));
        assert!(!check_hit_target(15, 85, at15));
        assert!(!check_hit_target(15, 85, between));
        let below40 = seed_with(39);
        let at40 = seed_with(40);
        assert!(check_hit_target(40, 60, below40));
        assert!(!check_hit_target(40, 60, at40));
        let below95 = seed_with(94);
        let at95 = seed_with(95);
        assert!(check_hit_target(100, 0, below95));
        assert!(!check_hit_target(100, 0, at95));
        assert_eq!(MIN_HIT_PERCENT, 5);
        assert_eq!(MAX_HIT_PERCENT, 95);
    }

    #[test]
    fn damage_roll_is_half_open_like_calc_damage() {
        let mut seen_lo = i32::MAX;
        let mut seen_hi = i32::MIN;
        for seed in 0..20_000u64 {
            let d = damage_roll(20, 75, seed);
            assert!((20..=74).contains(&d), "20..75 must never reach 75: {d}");
            seen_lo = seen_lo.min(d);
            seen_hi = seen_hi.max(d);
            assert_eq!(damage_roll(5, 6, seed), 5, "span 1 always yields min");
            assert_eq!(damage_roll(7, 7, seed), 7);
            assert!((1..=2).contains(&damage_roll(0, 3, seed)), "min clamped to 1, max exclusive");
            assert_eq!(damage_roll(9, 4, seed), 9, "min>max collapses to min");
        }
        assert_eq!((seen_lo, seen_hi), (20, 74));
    }

    const TRAIN: i32 = 9001;
    const HOME: i32 = 9025;
    const TRAIN_SPAWN: (i32, i32) = (2000, 2000);
    const HOME_SPAWN: (i32, i32) = (7000, 7000);

    fn open_root() -> Option<DataRoot> {
        DataRoot::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server")).ok()
    }

    fn open_grid() -> Obstacles {
        Box::new([0u8; 16 * 32])
    }

    fn grid_for(obstacles: &mut HashMap<(i32, i32, i32), Obstacles>, world: i32, x: i32, y: i32) {
        let ((rx, ry), _) = locate(x, y);
        obstacles.entry((world, rx, ry)).or_insert_with(open_grid);
    }

    fn make_role(tables: &PlayerTables, rev_pos: (i32, i32)) -> Role {
        let mut stats = CharacterStats::new_wood(tables);
        stats.rev_pos = rev_pos;
        stats.fight_state = 1;
        stats.life = 1;
        Role {
            name: "R".into(),
            world: TRAIN,
            x: 2000,
            y: 2000,
            stats,
            stat_dirty: false,
            last_combat_tick: 0,
            last_trap_id: 0,
            dialog: None,
            active_sale: None,
            pending_events: Vec::new(),
            pending_msgs: Vec::new(),
            pending_warp: None,
            character_id: 1,
            account_id: 1,
            save_pending: false,
        }
    }

    fn make_npc(kind: i16) -> NpcInstance {
        NpcInstance {
            id: 1,
            world: TRAIN,
            template: 0,
            name: "wolf".into(),
            script: String::new(),
            kind,
            level: 1,
            cur_frame: 0,
            spawn_x: 2000,
            spawn_y: 2000,
            x: 2000,
            y: 2040,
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
            aggro: Some("acct".into()),
            next_attack_tick: 0,
            patrol_target: None,
            next_patrol_tick: 100_000,
            resist: ElementResist::default(),
            poison: None,
        }
    }

    fn account_with(role: Role) -> HashMap<String, Account> {
        let mut accounts = HashMap::new();
        accounts.insert(
            "acct".to_string(),
            Account {
                account_id: 1,
                role: Some(role),
                pending_close: None,
            },
        );
        accounts
    }

    /// Ticks until the NPC kills the role; returns the role as left by the death branch.
    fn run_until_death(
        rev_pos: (i32, i32),
        loaded: &HashMap<i32, (i32, i32)>,
        obstacles: &HashMap<(i32, i32, i32), Obstacles>,
    ) -> Option<Role> {
        let root = open_root()?;
        let tables = PlayerTables::load(&root);
        let mut accounts = account_with(make_role(&tables, rev_pos));
        let mut npcs = vec![make_npc(0)];
        let safe = HashMap::new();
        for now in 1..=400u64 {
            tick_npcs(now, &mut accounts, &mut npcs, obstacles, loaded, &safe, &tables);
            let role = accounts.get("acct").and_then(|a| a.role.as_ref()).unwrap();
            if role.pending_warp.is_some() {
                return accounts.remove("acct").and_then(|a| a.role);
            }
        }
        panic!("npc never killed the role");
    }

    fn two_world_setup() -> (HashMap<i32, (i32, i32)>, HashMap<(i32, i32, i32), Obstacles>) {
        let loaded = HashMap::from([(TRAIN, TRAIN_SPAWN), (HOME, HOME_SPAWN)]);
        let mut obstacles = HashMap::new();
        grid_for(&mut obstacles, TRAIN, 2000, 2000);
        grid_for(&mut obstacles, TRAIN, 2000, 2040);
        grid_for(&mut obstacles, HOME, 7000, 7000);
        grid_for(&mut obstacles, HOME, 8000, 9000);
        (loaded, obstacles)
    }

    #[test]
    fn parse_revive_points_reads_sections_and_skips_region_lines() {
        let pts = parse_revive_points("[25]\r\nregion=15,16\r\n15=128896,165856\r\n16=132800,163200\r\n\r\n[53]\r\nregion=19,19\r\n19=52032,101696\r\n");
        assert_eq!(pts.get(&(25, 15)), Some(&(128896, 165856)));
        assert_eq!(pts.get(&(25, 16)), Some(&(132800, 163200)));
        assert_eq!(pts.get(&(53, 19)), Some(&(52032, 101696)));
        assert_eq!(pts.len(), 3);
        assert_eq!(pts.get(&(53, 0)), None);
    }

    #[test]
    fn real_revive_pos_ini_matches_known_points() {
        let Some(root) = open_root() else { return };
        let txt = root.read_text(r"\settings\RevivePos.ini").expect("RevivePos.ini");
        let pts = parse_revive_points(&txt);
        assert_eq!(pts.get(&(25, 15)), Some(&(128896, 165856)));
        assert_eq!(pts.get(&(53, 19)), Some(&(52032, 101696)));
        assert_eq!(pts.get(&(53, 0)), None, "default rev_pos (53,0) is not a real revive point");
    }

    #[test]
    fn death_warps_to_saved_revive_point_in_another_world() {
        register_revive_points(HashMap::from([((HOME, 15), (8000, 9000))]));
        let (loaded, obstacles) = two_world_setup();
        let Some(role) = run_until_death((HOME, 15), &loaded, &obstacles) else { return };
        assert_eq!(role.pending_warp, Some((HOME, 8000, 9000)));
        assert_eq!((role.world, role.x, role.y), (HOME, 8000, 9000));
        assert_eq!(role.stats.life, role.stats.life_max);
        assert_eq!(role.stats.fight_state, 0);
        assert!(role.save_pending);
    }

    #[test]
    fn death_warps_to_saved_revive_point_in_same_world() {
        register_revive_points(HashMap::from([((TRAIN, 3), (2000, 2040))]));
        let (loaded, obstacles) = two_world_setup();
        let Some(role) = run_until_death((TRAIN, 3), &loaded, &obstacles) else { return };
        assert_eq!(role.pending_warp, Some((TRAIN, 2000, 2040)));
    }

    #[test]
    fn death_falls_back_to_current_world_center_without_valid_revive_point() {
        register_revive_points(HashMap::from([
            ((9777, 1), (100, 100)),
            ((HOME, 40), (50_000, 50_000)),
        ]));
        let (loaded, obstacles) = two_world_setup();
        let expected = Some((TRAIN, TRAIN_SPAWN.0, TRAIN_SPAWN.1));
        for rev_pos in [
            (53, 0),
            (HOME, 99),
            (9777, 1),
            (HOME, 40),
            (-1, -1),
        ] {
            let Some(role) = run_until_death(rev_pos, &loaded, &obstacles) else { return };
            assert_eq!(role.pending_warp, expected, "rev_pos {rev_pos:?}");
            assert_eq!((role.world, role.x, role.y), (TRAIN, TRAIN_SPAWN.0, TRAIN_SPAWN.1));
            assert_eq!(role.stats.life, role.stats.life_max);
        }
    }

    #[test]
    fn killed_npc_disappears_then_revives_at_spawn_after_revive_ticks() {
        let Some(root) = open_root() else { return };
        let tables = PlayerTables::load(&root);
        let (loaded, obstacles) = two_world_setup();
        let mut npc = make_npc(0);
        npc.aggro = None;
        npc.hp = 0;
        npc.x = 2500;
        npc.y = 2600;
        let death_tick = 1000u64;
        let revive_at = death_tick + npc.revive_ticks;
        npc.state = NpcState::Dead { death_tick, revive_at };
        let mut npcs = vec![npc];
        let mut accounts: HashMap<String, Account> = HashMap::new();
        let safe = HashMap::new();

        assert!(npcs[0].visible_at(death_tick + 45));
        assert!(!npcs[0].visible_at(death_tick + 46));
        tick_npcs(revive_at - 1, &mut accounts, &mut npcs, &obstacles, &loaded, &safe, &tables);
        assert!(matches!(npcs[0].state, NpcState::Dead { .. }));
        assert_eq!(npcs[0].hp, 0);
        assert_eq!((npcs[0].x, npcs[0].y), (2500, 2600));

        tick_npcs(revive_at, &mut accounts, &mut npcs, &obstacles, &loaded, &safe, &tables);
        assert_eq!(npcs[0].state, NpcState::Stand);
        assert_eq!(npcs[0].hp, npcs[0].hp_max);
        assert_eq!((npcs[0].x, npcs[0].y), (npcs[0].spawn_x, npcs[0].spawn_y));
        assert!(npcs[0].visible_at(revive_at));
    }

    #[test]
    fn template_revive_ticks_never_below_minimum_for_walking_monsters() {
        let Some(root) = open_root() else { return };
        let table = NpcTemplateTable::load(&root);
        assert!(!table.rows.is_empty());
        for tpl in &table.rows {
            if tpl.walk_speed == 0 {
                assert!(tpl.revive_ticks >= 27);
            } else {
                assert!(tpl.revive_ticks >= 180, "revive_ticks {}", tpl.revive_ticks);
            }
        }
    }

    #[test]
    fn real_revive_points_of_loaded_worlds_are_walkable() {
        let Some(root) = open_root() else { return };
        let report = crate::boot::boot(&root);
        let slots: Vec<_> = report.worlds.into_iter().filter(|w| w.id == 25 || w.id == 53).collect();
        let maps = crate::region::load_all(&root, &slots);
        let txt = root.read_text(r"\settings\RevivePos.ini").expect("RevivePos.ini");
        let pts = parse_revive_points(&txt);
        let mut obstacles: HashMap<(i32, i32, i32), Obstacles> = HashMap::new();
        for m in &maps {
            for (k, g) in &m.obstacles {
                obstacles.insert((m.id, k.0, k.1), g.clone());
            }
        }
        let mut checked = 0;
        for ((w, idx), (x, y)) in &pts {
            if maps.iter().any(|m| m.id == *w) {
                assert!(walkable(&obstacles, *w, *x, *y), "revive point ({w},{idx}) = ({x},{y}) not walkable");
                checked += 1;
            }
        }
        assert!(maps.is_empty() || checked >= 3, "checked {checked}");
    }
}
