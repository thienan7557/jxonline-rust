//! Monster template loading (`NpcS.txt`), Lua-driven level stat scaling, combat math, and 18 FPS AI.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};

use jx_data::{is_blocked, locate, DataRoot, Obstacles, TabFile};

use crate::listen::{Account, Role};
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerPoison {
    pub state: PoisonState,
    pub npc_id: u32,
}

pub(crate) fn revive_role(
    role: &mut Role,
    loaded_worlds: &HashMap<i32, (i32, i32)>,
    obstacles: &HashMap<(i32, i32, i32), Obstacles>,
) {
    let (dw, sx, sy) = resolve_revive_target(role.stats.rev_pos, loaded_worlds, obstacles)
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
    role.poison = None;
    role.stats.life_potion = crate::player::PotionOverTime::default();
    role.stats.mana_potion = crate::player::PotionOverTime::default();
    role.stats.fight_state = 0;
    role.stats.life = role.stats.life_max;
    role.stats.mana = role.stats.mana_max;
    role.stats.stamina = role.stats.stamina_max;
    role.pending_msgs.push("Bạn bị trọng thương và đã hồi thành!".into());
    role.pending_warp = Some((dw, sx, sy));
    role.close_box();
    role.save_pending = true;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerDeath {
    pub account: String,
    pub character_id: i64,
    pub killer_npc_id: u32,
}

fn hit_role(role: &mut Role, npc_id: u32, dmg: i32) -> bool {
    role.stats.life = (role.stats.life - dmg).max(0);
    if role.stats.move_state == crate::player::MoveState::Sit {
        role.stats.move_state = crate::player::MoveState::Stand;
    }
    role.pending_events.push(format!("phit {npc_id} {dmg}"));
    role.stat_dirty = true;
    if role.stats.life <= 0 {
        role.close_box();
        true
    } else {
        false
    }
}

fn tick_role_poison(role: &mut Role, now: u64, tables: &PlayerTables) -> Option<u32> {
    let poison = role.poison.as_ref()?;
    if now <= poison.state.applied_at {
        return None;
    }
    let Some(remaining) = poison.state.expires_at.checked_sub(now) else {
        role.poison = None;
        return None;
    };
    let due = remaining % poison.state.interval.max(1) as u64 == 0;
    let (raw, npc_id) = (poison.state.damage, poison.npc_id);
    if remaining == 0 {
        role.poison = None;
    }
    if !due {
        return None;
    }
    let damage = apply_resist(raw, player_resist(role, tables).poison);
    if damage <= 0 {
        return None;
    }
    role.stats.life = (role.stats.life - damage).max(0);
    role.pending_events.push(format!("phit {npc_id} {damage}"));
    role.stat_dirty = true;
    if role.stats.life <= 0 {
        role.close_box();
        Some(npc_id)
    } else {
        None
    }
}

fn resolve_role_death(
    role: &mut Role,
    account: &str,
    killer_npc_id: u32,
    loaded_worlds: &HashMap<i32, (i32, i32)>,
    obstacles: &HashMap<(i32, i32, i32), Obstacles>,
    deaths: &mut Vec<PlayerDeath>,
) {
    if role.stats.death_script.trim().is_empty() {
        revive_role(role, loaded_worlds, obstacles);
    } else {
        deaths.push(PlayerDeath {
            account: account.to_string(),
            character_id: role.character_id,
            killer_npc_id,
        });
    }
}

fn player_resist(role: &Role, tables: &PlayerTables) -> ElementResist {
    let (physics, cold, light, fire, poison) = role.stats.resistances(tables);
    ElementResist { physics, cold, fire, light, poison }
}

pub const NPC_AI_PERIOD: u64 = 25;
const NPC_MELEE_REACH: i32 = 112;
const MINI_ATTACK_RANGE: i32 = 32;
const NPC_SKILL_MAX_LEVEL: i32 = 64;

#[derive(Clone, Debug)]
struct NpcSkillDef {
    id: u16,
    radius: i32,
    time_per_cast: i32,
    is_physical: bool,
    use_ar: bool,
    physical_damage: bool,
    effects: Option<Vec<SkillLevelEffect>>,
}

fn load_npc_skills(root: &DataRoot, wanted: &HashSet<String>) -> HashMap<String, NpcSkillDef> {
    let mut out = HashMap::new();
    let Ok(txt) = root.read_text(r"\settings\Skills.txt") else {
        return out;
    };
    let tab = TabFile::parse(&txt);
    for row in 2..=tab.height() {
        let name = tab.get(row, "SkillName").unwrap_or("").trim().to_string();
        let id = tab.get_int(row, "SkillId", 0);
        if !wanted.contains(&name) || out.contains_key(&name) || id <= 0 || id > u16::MAX as i32 {
            continue;
        }
        let names: Vec<String> = (1..=10)
            .filter_map(|i| tab.get(row, &format!("LvlSetting{i}")))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let has = |kind: &str| names.iter().any(|n| n == kind);
        let elemental = ["colddamage_v", "firedamage_v", "lightingdamage_v", "poisondamage_v"]
            .into_iter()
            .any(has);
        let single_missile = tab.get_int(row, "SkillStyle", -1) == 0
            && tab.get_int(row, "BaseSkill", 0) == 1
            && tab.get_int(row, "ChildSkillNum", 0) == 1
            && tab.get_int(row, "MisslesForm", 0) == 1
            && ["StartEvent", "FlyEvent", "ColideEvent", "VanishedEvent"]
                .into_iter()
                .all(|c| tab.get_int(row, c, 0) == 0);
        let mut effects = None;
        if elemental && single_missile {
            let script = tab.get(row, "LvlSetScript").unwrap_or("").trim();
            let settings: Vec<String> = names
                .iter()
                .filter(|n| crate::player::is_skill_formula_setting(n))
                .cloned()
                .collect();
            match crate::lua_vm::eval_skill_level_script(root, script, &settings, NPC_SKILL_MAX_LEVEL)
                .and_then(|data| crate::player::build_skill_effects(&data, &settings, NPC_SKILL_MAX_LEVEL))
            {
                Ok(v) => effects = Some(v),
                Err(err) => eprintln!("npc skill {id} stays physical-only: {err}"),
            }
        }
        out.insert(
            name,
            NpcSkillDef {
                id: id as u16,
                radius: tab.get_int(row, "AttackRadius", 50),
                time_per_cast: tab.get_int(row, "TimePerCast", 0),
                is_physical: tab.get_int(row, "IsPhysical", 0) != 0,
                use_ar: tab.get_int(row, "IsUseAR", 0) != 0,
                physical_damage: has("physicsenhance_p") || has("physicsdamage_v") || elemental,
                effects,
            },
        );
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NpcCastSkill {
    pub id: u16,
    pub level: i32,
    pub radius: i32,
    pub period: u64,
    pub use_ar: bool,
    pub effect: SkillLevelEffect,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NpcSlot {
    Idle,
    Empty,
    Physical,
    Cast(NpcCastSkill),
}

#[derive(Clone, Debug)]
pub struct NpcCaster {
    pub choices: Vec<(i32, NpcSlot)>,
    pub vision: i32,
    pub max_radius: i32,
    pub ranged: bool,
}

impl NpcCaster {
    pub fn choose(&self, roll: i32) -> &NpcSlot {
        let mut upper = 0;
        for (percent, slot) in &self.choices {
            upper += percent;
            if roll < upper {
                return slot;
            }
        }
        &NpcSlot::Idle
    }
}

pub fn npc_ai_roll(now: u64, npc_id: u32) -> i32 {
    rng_percent(now ^ ((npc_id as u64) << 16) ^ 0xA1C4_57)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcPlan {
    Stand,
    Chase,
    Walk,
}

#[derive(Clone, Debug)]
pub struct NpcCastAi {
    pub caster: Arc<NpcCaster>,
    pub plan: NpcPlan,
    pub next_ai_tick: u64,
}

enum CastStep {
    Physical,
    Idle,
    Approach,
    KeepRange,
    Wander,
    Walk,
    Cast(NpcCastSkill),
}

impl NpcCastAi {
    fn new(caster: Arc<NpcCaster>) -> Self {
        Self { caster, plan: NpcPlan::Stand, next_ai_tick: 0 }
    }

    fn step(&mut self, now: u64, npc_id: u32, dist: f64) -> CastStep {
        if now < self.next_ai_tick {
            return match self.plan {
                NpcPlan::Stand => CastStep::Idle,
                NpcPlan::Chase => CastStep::Approach,
                NpcPlan::Walk => CastStep::Walk,
            };
        }
        self.next_ai_tick = now + NPC_AI_PERIOD;
        let step = if dist > f64::from(self.caster.max_radius) {
            CastStep::Approach
        } else {
            match self.caster.choose(npc_ai_roll(now, npc_id)) {
                NpcSlot::Idle => CastStep::Idle,
                NpcSlot::Empty => CastStep::Wander,
                _ if self.caster.ranged && dist as i32 <= MINI_ATTACK_RANGE => CastStep::KeepRange,
                NpcSlot::Physical if dist <= f64::from(NPC_MELEE_REACH) => CastStep::Physical,
                NpcSlot::Cast(skill)
                    if dist <= f64::from(skill.radius) && dist < f64::from(self.caster.vision) =>
                {
                    CastStep::Cast(skill.clone())
                }
                NpcSlot::Physical | NpcSlot::Cast(_) => CastStep::Approach,
            }
        };
        self.plan = match step {
            CastStep::Approach => NpcPlan::Chase,
            CastStep::KeepRange | CastStep::Wander => NpcPlan::Walk,
            _ => NpcPlan::Stand,
        };
        step
    }
}

#[derive(Clone, Debug, Default)]
pub struct NpcSkillSlots {
    pub slots: [(String, String); 4],
    pub ai_mode: i32,
    pub ai_params: [i32; 7],
    pub vision: i32,
    pub attack_frames: i32,
    pub cast_frames: i32,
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
    pub skills: NpcSkillSlots,
}

#[derive(Default)]
pub struct NpcTemplateTable {
    rows: Vec<NpcTemplate>,
    skill_defs: HashMap<String, NpcSkillDef>,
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
            let skills = NpcSkillSlots {
                slots: std::array::from_fn(|k| {
                    let cell = |col: String| tab.get(row, &col).unwrap_or("").trim().to_string();
                    (cell(format!("Skill{}", k + 1)), cell(format!("Level{}", k + 1)))
                }),
                ai_mode: tab.get_int(row, "AIMode", 0),
                ai_params: std::array::from_fn(|k| tab.get_int(row, &format!("AIParam{}", k + 1), 0)),
                vision: tab.get_int(row, "VisionRadius", 40),
                attack_frames: tab.get_int(row, "AttackSpeed", 20),
                cast_frames: tab.get_int(row, "CastSpeed", 20),
            };
            rows.push(NpcTemplate {
                name,
                skills,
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
        let wanted: HashSet<String> = rows
            .iter()
            .filter(|t| t.kind == 0)
            .flat_map(|t| t.skills.slots.iter().map(|(name, _)| name.clone()))
            .filter(|name| !name.is_empty())
            .collect();
        Self { rows, skill_defs: load_npc_skills(root, &wanted) }
    }

    fn caster(
        &self,
        eval: &mut NpcLevelScriptEvaluator,
        template_id: i32,
        level: i16,
    ) -> Option<Arc<NpcCaster>> {
        let tpl = self.get(template_id)?;
        let s = &tpl.skills;
        let defs: [Option<&NpcSkillDef>; 4] = std::array::from_fn(|k| self.skill_defs.get(&s.slots[k].0));
        if !defs.iter().flatten().any(|d| d.effects.is_some()) {
            return None;
        }
        let mut max_radius = 0;
        let slots: [NpcSlot; 4] = std::array::from_fn(|k| {
            let Some(def) = defs[k] else {
                return NpcSlot::Empty;
            };
            let style = format!("Level{}", k + 1);
            let lv = eval.eval_level_data(&tpl.level_script, i32::from(level), &style, &s.slots[k].1);
            if lv <= 0 {
                return NpcSlot::Empty;
            }
            if lv > NPC_SKILL_MAX_LEVEL {
                return NpcSlot::Idle;
            }
            max_radius = max_radius.max(def.radius);
            match &def.effects {
                Some(effects) => {
                    let frames = if def.is_physical { s.attack_frames } else { s.cast_frames };
                    NpcSlot::Cast(NpcCastSkill {
                        id: def.id,
                        level: lv,
                        radius: def.radius,
                        period: NPC_AI_PERIOD.max(frames.max(def.time_per_cast).max(0) as u64),
                        use_ar: def.use_ar,
                        effect: effects[lv as usize - 1],
                    })
                }
                None if def.physical_damage => NpcSlot::Physical,
                None => NpcSlot::Idle,
            }
        });
        let p = &s.ai_params;
        let [s1, s2, s3, s4] = slots;
        let choices = match s.ai_mode {
            1 | 4 => vec![(p[1], s1), (p[2], s2), (p[3], s3), (p[4], s4)],
            2 | 3 | 5 | 6 => vec![(p[4], s2), (p[5], s3), (p[6], s4)],
            _ => return None,
        };
        let casts = || {
            choices.iter().filter_map(|(percent, slot)| match slot {
                NpcSlot::Cast(skill) if *percent > 0 => Some(skill),
                _ => None,
            })
        };
        casts().next()?;
        let ranged = casts().any(|skill| skill.radius > NPC_MELEE_REACH);
        Some(Arc::new(NpcCaster { choices, vision: s.vision, max_radius, ranged }))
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
    pub cast_ai: Option<NpcCastAi>,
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
    let mut caster_cache: HashMap<(i32, i16), Option<Arc<NpcCaster>>> = HashMap::new();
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
            let cast_ai = (kind == 0)
                .then(|| {
                    caster_cache
                        .entry((s.template, lv))
                        .or_insert_with(|| templates.caster(&mut eval, s.template, lv))
                        .clone()
                })
                .flatten()
                .map(NpcCastAi::new);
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
                cast_ai,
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
    let cast_ai = if tpl.kind == 0 {
        templates.caster(&mut eval, template_id, lv).map(NpcCastAi::new)
    } else {
        None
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
        cast_ai,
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

fn in_safe_zone(safe_zones: &HashMap<i32, HashSet<(i32, i32)>>, world: i32, x: i32, y: i32) -> bool {
    safe_zones
        .get(&world)
        .is_some_and(|s| s.contains(&(x.div_euclid(32), y.div_euclid(32))))
}

fn keep_range_point(
    npc: &NpcInstance,
    tx: i32,
    ty: i32,
    obstacles: &HashMap<(i32, i32, i32), Obstacles>,
    safe_zones: &HashMap<i32, HashSet<(i32, i32)>>,
) -> Option<(i32, i32)> {
    let dist = scene_dist(npc.x, npc.y, tx, ty);
    let (ux, uy) = if dist < 1.0 {
        (1.0, 0.0)
    } else {
        (f64::from(npc.x - tx) / dist, f64::from(npc.y - ty) / dist)
    };
    let range = f64::from(MINI_ATTACK_RANGE + 2);
    let (px, py) = (tx + (ux * range).round() as i32, ty + (uy * range).round() as i32);
    (walkable(obstacles, npc.world, px, py) && !in_safe_zone(safe_zones, npc.world, px, py)).then_some((px, py))
}

fn wander_point(
    now: u64,
    npc: &NpcInstance,
    obstacles: &HashMap<(i32, i32, i32), Obstacles>,
    safe_zones: &HashMap<i32, HashSet<(i32, i32)>>,
) -> Option<(i32, i32)> {
    let s = now ^ ((npc.id as u64).wrapping_mul(0x9E37_79B9));
    let ox = (rng_percent(s) * 256 / 100) - 128;
    let oy = (rng_percent(s ^ 0x5A5A_A5A5) * 256 / 100) - 128;
    let (px, py) = (npc.x + ox, npc.y + oy);
    (ox.abs().max(oy.abs()) >= 32
        && walkable(obstacles, npc.world, px, py)
        && !in_safe_zone(safe_zones, npc.world, px, py))
    .then_some((px, py))
}

fn walk_to_plan_target(
    npc: &mut NpcInstance,
    obstacles: &HashMap<(i32, i32, i32), Obstacles>,
    safe_zones: &HashMap<i32, HashSet<(i32, i32)>>,
) {
    let next = npc
        .patrol_target
        .and_then(|(gx, gy)| step_toward(npc.x, npc.y, gx, gy, npc.walk_speed.max(5), npc.world, obstacles, false))
        .filter(|&(nx, ny)| !in_safe_zone(safe_zones, npc.world, nx, ny));
    match next {
        Some((nx, ny)) => {
            npc.x = nx;
            npc.y = ny;
            npc.state = NpcState::Walk;
            if npc.patrol_target == Some((nx, ny)) {
                npc.patrol_target = None;
            }
        }
        None => {
            npc.patrol_target = None;
            npc.state = NpcState::Stand;
        }
    }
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

/// Advances NPC state machines and returns both NPC poison kills and player deaths deferred
/// to the caller because the dying player has a death script. Lock order caller MUST keep:
/// `accounts` before `npcs`.
pub fn tick_npcs_with_deaths(
    now: u64,
    accounts: &mut HashMap<String, Account>,
    npcs: &mut [NpcInstance],
    obstacles: &HashMap<(i32, i32, i32), Obstacles>,
    loaded_worlds: &HashMap<i32, (i32, i32)>,
    safe_zones: &HashMap<i32, HashSet<(i32, i32)>>,
    tables: &PlayerTables,
) -> (Vec<PoisonKill>, Vec<PlayerDeath>) {
    let mut poison_kills = Vec::new();
    let mut player_deaths = Vec::new();
    let mut dying_accounts: HashSet<String> = HashSet::new();
    for (acct_name, account) in accounts.iter_mut() {
        let Some(role) = account.role.as_mut() else {
            continue;
        };
        if let Some(killer_npc_id) = tick_role_poison(role, now, tables) {
            resolve_role_death(
                role,
                acct_name,
                killer_npc_id,
                loaded_worlds,
                obstacles,
                &mut player_deaths,
            );
            dying_accounts.insert(acct_name.clone());
        }
    }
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
                    if let Some(ai) = npc.cast_ai.as_mut() {
                        ai.plan = NpcPlan::Stand;
                        ai.next_ai_tick = 0;
                    }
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

        if npc.aggro.is_none() {
            if let Some(ai) = npc.cast_ai.as_mut().filter(|ai| now >= ai.next_ai_tick) {
                ai.plan = NpcPlan::Stand;
                ai.next_ai_tick = now + NPC_AI_PERIOD;
            }
        }

        if let Some(acct) = npc.aggro.clone() {
            if !npc.cast_ai.as_ref().is_some_and(|ai| ai.plan == NpcPlan::Walk) {
                npc.patrol_target = None;
            }
            if npc.max_dmg <= 0 {
                npc.aggro = None;
                continue;
            }
            let target = accounts
                .get_mut(&acct)
                .and_then(|a| a.role.as_mut())
                .filter(|r| {
                    r.world == npc.world
                        && r.stats.fight_state != 0
                        && !dying_accounts.contains(&acct)
                        && scene_dist(r.x, r.y, npc.spawn_x, npc.spawn_y) <= 550.0
                });
            let Some(role) = target else {
                npc.aggro = None;
                continue;
            };
            let dist = scene_dist(npc.x, npc.y, role.x, role.y);
            let step = npc
                .cast_ai
                .as_mut()
                .map_or(CastStep::Physical, |ai| ai.step(now, npc.id, dist));
            match step {
                CastStep::Idle => {
                    npc.patrol_target = None;
                    npc.state = NpcState::Stand;
                    continue;
                }
                CastStep::KeepRange => {
                    npc.patrol_target = keep_range_point(npc, role.x, role.y, obstacles, safe_zones);
                    walk_to_plan_target(npc, obstacles, safe_zones);
                    continue;
                }
                CastStep::Wander => {
                    npc.patrol_target = wander_point(now, npc, obstacles, safe_zones);
                    walk_to_plan_target(npc, obstacles, safe_zones);
                    continue;
                }
                CastStep::Walk => {
                    walk_to_plan_target(npc, obstacles, safe_zones);
                    continue;
                }
                CastStep::Cast(skill) => {
                    npc.patrol_target = None;
                    if now < npc.next_attack_tick {
                        npc.state = NpcState::Stand;
                        continue;
                    }
                    npc.next_attack_tick = now + skill.period;
                    if let Some(ai) = npc.cast_ai.as_mut() {
                        ai.next_ai_tick = now + skill.period;
                    }
                    npc.state = NpcState::Attack { until: now + 10 };
                    role.last_combat_tick = now;
                    let seed = now ^ ((npc.id as u64) << 16);
                    if !skill.use_ar || check_hit_target(npc.ar, role.stats.defense(), seed) {
                        let dmg = skill_formula_damage(
                            &skill.effect,
                            npc.min_dmg,
                            npc.max_dmg,
                            &player_resist(role, tables),
                            seed ^ 0x55AA,
                        );
                        if let Some(packet) = skill.effect.poison {
                            let current = role.poison.as_ref().map(|p| &p.state);
                            role.poison = receive_poison(current, packet, now, "", 0)
                                .map(|state| PlayerPoison { state, npc_id: npc.id });
                        }
                        if hit_role(role, npc.id, dmg) {
                            npc.aggro = None;
                            resolve_role_death(
                                role,
                                &acct,
                                npc.id,
                                loaded_worlds,
                                obstacles,
                                &mut player_deaths,
                            );
                            dying_accounts.insert(acct.clone());
                        }
                    } else {
                        role.pending_events.push(format!("pmiss {}", npc.id));
                    }
                    continue;
                }
                CastStep::Physical | CastStep::Approach => {}
            }
            npc.patrol_target = None;
            if dist <= f64::from(NPC_MELEE_REACH) && !matches!(step, CastStep::Approach) {
                if now >= npc.next_attack_tick {
                    let period = if npc.cast_ai.is_some() { NPC_AI_PERIOD } else { 22 };
                    npc.next_attack_tick = now + period;
                    if let Some(ai) = npc.cast_ai.as_mut() {
                        ai.next_ai_tick = now + period;
                    }
                    npc.state = NpcState::Attack { until: now + 10 };
                    role.last_combat_tick = now;
                    let seed = now ^ ((npc.id as u64) << 16);
                    if check_hit_target(npc.ar, role.stats.defense(), seed) {
                        let dmg = apply_resist(
                            damage_roll(npc.min_dmg, npc.max_dmg, seed ^ 0x55AA),
                            role.stats.resistances(tables).0,
                        );
                        if hit_role(role, npc.id, dmg) {
                            npc.aggro = None;
                            resolve_role_death(
                                role,
                                &acct,
                                npc.id,
                                loaded_worlds,
                                obstacles,
                                &mut player_deaths,
                            );
                            dying_accounts.insert(acct.clone());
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
    (poison_kills, player_deaths)
}

/// Compatibility entry point used by tests/older callers: revives any deferred deaths
/// immediately without running their death scripts. The server loop uses
/// `tick_npcs_with_deaths` so `listen::settle_player_deaths` can run `OnDeath` before revive.
pub fn tick_npcs(
    now: u64,
    accounts: &mut HashMap<String, Account>,
    npcs: &mut [NpcInstance],
    obstacles: &HashMap<(i32, i32, i32), Obstacles>,
    loaded_worlds: &HashMap<i32, (i32, i32)>,
    safe_zones: &HashMap<i32, HashSet<(i32, i32)>>,
    tables: &PlayerTables,
) -> Vec<PoisonKill> {
    let (kills, deaths) = tick_npcs_with_deaths(
        now,
        accounts,
        npcs,
        obstacles,
        loaded_worlds,
        safe_zones,
        tables,
    );
    for death in deaths {
        if let Some(role) = accounts
            .get_mut(&death.account)
            .and_then(|a| a.role.as_mut())
            .filter(|r| r.character_id == death.character_id && r.stats.life <= 0)
        {
            revive_role(role, loaded_worlds, obstacles);
        }
    }
    kills
}

#[cfg(test)]
mod tests {
    use super::*;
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
            active_box: false,
            box_pos: None,
            pending_events: Vec::new(),
            pending_msgs: Vec::new(),
            pending_warp: None,
            character_id: 1,
            account_id: 1,
            save_pending: false,
            poison: None,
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
            cast_ai: None,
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
    fn monster_skill_slots_radius_period_and_formulas_come_from_real_data() {
        let Some(root) = open_root() else { return };
        let table = NpcTemplateTable::load(&root);
        let mut eval = NpcLevelScriptEvaluator::new(&root);
        let mut at = |id: i32, level: i16| table.caster(&mut eval, id, level);
        let fixed = |v| DamageRange { min: v, max: v };

        assert_eq!(table.find_by_name("山贼01"), Some(163));
        let bandit = at(163, 20).expect("山贼01 casts");
        let fire = NpcCastSkill {
            id: 233,
            level: 5,
            radius: 270,
            period: 25,
            use_ar: false,
            effect: SkillLevelEffect {
                cost: Some(8),
                fire: DamageRange { min: 41, max: 86 },
                ..Default::default()
            },
        };
        assert_eq!(
            bandit.choices,
            [(60, NpcSlot::Cast(fire.clone())), (0, NpcSlot::Physical), (0, NpcSlot::Physical)]
        );
        assert_eq!((bandit.vision, bandit.max_radius), (400, 270));
        for roll in 0..100 {
            let expected = if roll < 60 { NpcSlot::Cast(fire.clone()) } else { NpcSlot::Idle };
            assert_eq!(*bandit.choose(roll), expected, "roll {roll}");
        }

        let cast_frame = (0u64..).find(|&f| npc_ai_roll(f, 1) < 60).unwrap();
        let idle_frame = (0u64..).find(|&f| npc_ai_roll(f, 1) >= 60).unwrap();
        let mut ai = NpcCastAi::new(bandit.clone());
        assert!(matches!(ai.step(cast_frame, 1, 270.0), CastStep::Cast(s) if s.id == 233));
        assert!(matches!(ai.step(cast_frame + 1, 1, 270.0), CastStep::Idle));
        let mut ai = NpcCastAi::new(bandit.clone());
        assert!(matches!(ai.step(cast_frame, 1, 270.5), CastStep::Approach));
        assert!(matches!(ai.step(cast_frame + 24, 1, 100.0), CastStep::Approach));
        let mut ai = NpcCastAi::new(bandit);
        assert!(matches!(ai.step(idle_frame, 1, 100.0), CastStep::Idle));
        assert_eq!(ai.next_ai_tick, idle_frame + 25);

        let slot = |c: &NpcCaster, i: usize| match &c.choices[i].1 {
            NpcSlot::Cast(s) => s.clone(),
            other => panic!("slot {i} is {other:?}"),
        };
        let snake = at(20, 15).expect("眼镜蟒蛇 casts");
        assert_eq!(snake.choices.iter().map(|c| c.0).collect::<Vec<_>>(), [60, 10, 0]);
        let poison = slot(&snake, 0);
        assert_eq!((poison.id, poison.level, poison.radius, poison.period, poison.use_ar), (200, 1, 180, 25, false));
        assert_eq!(poison.effect.poison, Some(PoisonPacket { damage: 3, duration: 300, interval: 10 }));

        let chopper = at(158, 40).expect("东北山贼2 casts");
        let s = slot(&chopper, 0);
        assert_eq!((s.id, s.level, s.radius, s.period, s.use_ar), (242, 9, 72, 25, true));
        assert_eq!((s.effect.phys_enhance_pct, s.effect.fire), (Some(23), fixed(33)));
        assert_eq!(chopper.choices[1], (20, NpcSlot::Physical));

        let leader = at(146, 30).expect("中原山贼首领 casts");
        let s = slot(&leader, 0);
        assert_eq!((s.id, s.level, s.radius, s.use_ar), (239, 7, 400, false));
        assert_eq!(s.effect.light, DamageRange { min: 56, max: 115 });

        let ice = at(155, 90).expect("华南山贼1 casts");
        let s = slot(&ice, 0);
        assert_eq!((s.id, s.level, s.radius), (236, 19, 360));
        assert_eq!(s.effect.cold, DamageRange { min: 162, max: 420 });

        let nun = at(412, 20).expect("战斗尼姑 casts");
        let s = slot(&nun, 0);
        assert_eq!((s.id, s.level, s.use_ar), (88, 4, false));
        assert_eq!((s.effect.phys_enhance_pct, s.effect.cold), (Some(109), fixed(14)));

        let mixed = at(149, 38).expect("西北山贼1 casts");
        assert_eq!(mixed.choices[0], (60, NpcSlot::Physical));
        assert_eq!((mixed.choices[1].0, slot(&mixed, 1).id), (20, 233));
    }

    struct AiRig {
        tables: PlayerTables,
        loaded: HashMap<i32, (i32, i32)>,
        obstacles: HashMap<(i32, i32, i32), Obstacles>,
        accounts: HashMap<String, Account>,
        npcs: Vec<NpcInstance>,
    }

    impl AiRig {
        fn new(root: &DataRoot, caster: Option<Arc<NpcCaster>>, dist: i32) -> Self {
            let tables = PlayerTables::load(root);
            let mut role = make_role(&tables, (-1, -1));
            role.x = 2000 + dist;
            role.stats.life_max = 1_000_000;
            role.stats.life = 500_000;
            let mut npc = make_npc(0);
            npc.y = 2000;
            npc.min_dmg = 10;
            npc.max_dmg = 10;
            npc.cast_ai = caster.map(NpcCastAi::new);
            let mut obstacles = HashMap::new();
            for x in (1500..=2800).step_by(32) {
                for y in (1500..=2500).step_by(32) {
                    grid_for(&mut obstacles, TRAIN, x, y);
                }
            }
            Self {
                tables,
                loaded: HashMap::from([(TRAIN, TRAIN_SPAWN)]),
                obstacles,
                accounts: account_with(role),
                npcs: vec![npc],
            }
        }

        fn tick(&mut self, now: u64) -> Vec<String> {
            tick_npcs(now, &mut self.accounts, &mut self.npcs, &self.obstacles, &self.loaded, &HashMap::new(), &self.tables);
            self.role().pending_events.drain(..).collect()
        }

        fn role(&mut self) -> &mut Role {
            self.accounts.get_mut("acct").unwrap().role.as_mut().unwrap()
        }

        fn dist(&mut self) -> f64 {
            let (x, y) = (self.role().x, self.role().y);
            scene_dist(self.npcs[0].x, self.npcs[0].y, x, y)
        }
    }

    fn is_attack(events: &[String]) -> bool {
        events.len() == 1 && (events[0] == "pmiss 1" || events[0].starts_with("phit 1 "))
    }

    #[test]
    fn caster_entering_range_mid_window_waits_for_the_next_ai_mark() {
        let Some(root) = open_root() else { return };
        let table = NpcTemplateTable::load(&root);
        let caster = table.caster(&mut NpcLevelScriptEvaluator::new(&root), 163, 20).unwrap();
        let start = (100u64..)
            .find(|&f| npc_ai_roll(f, 1) < 60 && npc_ai_roll(f + 25, 1) < 60)
            .unwrap();
        let mut rig = AiRig::new(&root, Some(caster), 300);
        let mut entered = None;
        for now in start..start + 25 {
            assert!(rig.tick(now).is_empty(), "acted at +{}", now - start);
            assert_eq!(rig.role().stats.life, 500_000);
            assert_eq!(rig.npcs[0].cast_ai.as_ref().unwrap().next_ai_tick, start + 25);
            if entered.is_none() && rig.dist() <= 270.0 {
                entered = Some(now);
            }
        }
        assert_eq!(entered, Some(start + 5));
        assert_eq!(rig.dist(), 175.0);
        let events = rig.tick(start + 25);
        assert!(is_attack(&events) && events[0].starts_with("phit "), "{events:?}");
        assert!(rig.role().stats.life < 500_000);
        assert_eq!(rig.dist(), 175.0);
    }

    #[test]
    fn idle_caster_keeps_its_ai_phase_until_it_gets_a_target() {
        let Some(root) = open_root() else { return };
        let table = NpcTemplateTable::load(&root);
        let caster = table.caster(&mut NpcLevelScriptEvaluator::new(&root), 163, 20).unwrap();
        let start = (100u64..).find(|&f| npc_ai_roll(f + 25, 1) < 60).unwrap();
        let mut rig = AiRig::new(&root, Some(caster), 200);
        rig.npcs[0].aggro = None;
        assert!(rig.tick(start).is_empty());
        assert_eq!(rig.npcs[0].cast_ai.as_ref().unwrap().next_ai_tick, start + 25);
        rig.npcs[0].aggro = Some("acct".into());
        for now in start + 1..start + 25 {
            assert!(rig.tick(now).is_empty(), "acted at +{}", now - start);
        }
        assert!(is_attack(&rig.tick(start + 25)));
    }

    #[test]
    fn caster_physical_slot_repeats_every_25_frames_and_plain_melee_keeps_22() {
        let Some(root) = open_root() else { return };
        let table = NpcTemplateTable::load(&root);
        let caster = table.caster(&mut NpcLevelScriptEvaluator::new(&root), 149, 38).unwrap();
        assert_eq!(caster.choices[0], (60, NpcSlot::Physical));
        let start = (100u64..)
            .find(|&f| [0, 22, 25].into_iter().all(|d| npc_ai_roll(f + d, 1) < 60))
            .unwrap();
        let mut rig = AiRig::new(&root, Some(caster.clone()), 60);
        assert!(is_attack(&rig.tick(start)));
        for now in start + 1..start + 25 {
            assert!(rig.tick(now).is_empty(), "acted at +{}", now - start);
        }
        assert!(is_attack(&rig.tick(start + 25)));

        let mut rig = AiRig::new(&root, Some(caster), 200);
        for now in start..start + 25 {
            assert!(rig.tick(now).is_empty(), "approach acted at +{}", now - start);
        }
        assert_eq!(rig.dist(), 75.0);
        assert!(is_attack(&rig.tick(start + 25)));

        let mut rig = AiRig::new(&root, None, 60);
        assert!(is_attack(&rig.tick(start)));
        for now in start + 1..start + 22 {
            assert!(rig.tick(now).is_empty(), "melee acted at +{}", now - start);
        }
        assert!(is_attack(&rig.tick(start + 22)));
    }

    #[test]
    fn ranged_caster_steps_back_when_too_close_instead_of_attacking() {
        let Some(root) = open_root() else { return };
        let table = NpcTemplateTable::load(&root);
        let caster = table.caster(&mut NpcLevelScriptEvaluator::new(&root), 163, 20).unwrap();
        assert!(caster.ranged);
        let start = (100u64..)
            .find(|&f| npc_ai_roll(f, 1) < 60 && npc_ai_roll(f + 25, 1) < 60)
            .unwrap();
        for dist in [0, 20, 32] {
            let mut rig = AiRig::new(&root, Some(caster.clone()), dist);
            assert!(rig.tick(start).is_empty(), "dist {dist}");
            assert_eq!(rig.role().stats.life, 500_000);
            assert!(rig.dist() > f64::from(dist), "dist {dist} -> {}", rig.dist());
            for now in start + 1..start + 25 {
                assert!(rig.tick(now).is_empty(), "dist {dist} acted at +{}", now - start);
            }
            assert_eq!(rig.dist(), 34.0);
            assert_eq!(rig.npcs[0].patrol_target, None);
            assert!(is_attack(&rig.tick(start + 25)));
        }

        let mut rig = AiRig::new(&root, Some(caster.clone()), 33);
        assert!(is_attack(&rig.tick(start)));

        let mut rig = AiRig::new(&root, Some(caster), 20);
        for grid in rig.obstacles.values_mut() {
            grid.fill(1);
        }
        for now in start..start + 25 {
            assert!(rig.tick(now).is_empty());
            assert_eq!((rig.npcs[0].x, rig.npcs[0].y), (2000, 2000));
        }
    }

    #[test]
    fn melee_only_caster_does_not_keep_attack_range() {
        let Some(root) = open_root() else { return };
        let table = NpcTemplateTable::load(&root);
        let mut eval = NpcLevelScriptEvaluator::new(&root);
        for (id, level, ranged) in [
            (20, 15, true), (21, 15, true), (22, 25, true), (23, 18, true), (141, 68, true),
            (142, 29, true), (146, 28, true), (149, 38, true), (155, 91, true), (156, 93, true),
            (157, 94, false), (158, 38, false), (159, 72, false), (160, 39, false), (161, 62, true),
            (163, 22, true), (164, 25, true), (166, 27, false), (168, 65, false), (412, 15, true),
        ] {
            let caster = table.caster(&mut eval, id, level).unwrap();
            assert_eq!(caster.ranged, ranged, "template {id}");
            assert!(
                caster.choices.iter().all(|(percent, slot)| *percent <= 0 || *slot != NpcSlot::Empty),
                "template {id} rolls an empty slot"
            );
        }
        let caster = table.caster(&mut eval, 158, 40).unwrap();
        let start = (100u64..).find(|&f| npc_ai_roll(f, 1) < 60).unwrap();
        let mut rig = AiRig::new(&root, Some(caster), 20);
        assert!(is_attack(&rig.tick(start)));
        assert_eq!(rig.dist(), 20.0);
    }

    #[test]
    fn rolled_empty_slot_wanders_to_a_walkable_point_near_the_monster() {
        let Some(root) = open_root() else { return };
        let mut table = NpcTemplateTable::load(&root);
        let skills = &mut table.rows[163].skills;
        assert_eq!(skills.ai_mode, 3);
        skills.slots[2] = (String::new(), String::new());
        skills.ai_params[4] = 60;
        skills.ai_params[5] = 40;
        skills.ai_params[6] = 0;
        let caster = table.caster(&mut NpcLevelScriptEvaluator::new(&root), 163, 20).unwrap();
        assert_eq!(caster.choices[1], (40, NpcSlot::Empty));
        let mut rig = AiRig::new(&root, Some(caster), 200);
        let start = (100u64..)
            .find(|&f| npc_ai_roll(f, 1) >= 60 && wander_point(f, &rig.npcs[0], &rig.obstacles, &HashMap::new()).is_some())
            .unwrap();
        let goal = wander_point(start, &rig.npcs[0], &rig.obstacles, &HashMap::new()).unwrap();
        assert!((goal.0 - 2000).abs() <= 128 && (goal.1 - 2000).abs() <= 128);
        assert!(walkable(&rig.obstacles, TRAIN, goal.0, goal.1));
        let before = scene_dist(2000, 2000, goal.0, goal.1);
        assert!(rig.tick(start).is_empty());
        assert_eq!(rig.npcs[0].state, NpcState::Walk);
        assert_eq!(rig.npcs[0].patrol_target, Some(goal));
        assert_eq!(rig.npcs[0].cast_ai.as_ref().unwrap().plan, NpcPlan::Walk);
        assert!(scene_dist(rig.npcs[0].x, rig.npcs[0].y, goal.0, goal.1) < before);
        let first = (rig.npcs[0].x, rig.npcs[0].y);
        assert!(rig.tick(start + 1).is_empty());
        assert_ne!((rig.npcs[0].x, rig.npcs[0].y), first);
        assert_eq!(rig.role().stats.life, 500_000);
    }

    #[test]
    fn only_templates_with_elemental_or_poison_slots_get_a_cast_ai() {
        let Some(root) = open_root() else { return };
        let table = NpcTemplateTable::load(&root);
        let mut eval = NpcLevelScriptEvaluator::new(&root);
        for (id, level) in [
            (20, 15), (21, 15), (22, 25), (23, 18), (141, 68), (142, 29), (146, 28), (149, 38),
            (155, 91), (156, 93), (157, 94), (158, 38), (159, 72), (160, 39), (161, 62), (163, 22),
            (164, 25), (166, 27), (168, 65), (412, 15),
        ] {
            assert!(table.caster(&mut eval, id, level).is_some(), "template {id} lv{level}");
        }
        for name in ["东北虎", "白虎", "金钱豹", "狐狸", "蜘蛛", "练功木桩"] {
            let id = table.find_by_name(name).expect(name);
            assert!(table.caster(&mut eval, id, 20).is_none(), "{name}");
            let npc = build_dynamic_npc(1, id, 20, 53, 0, 0, &root, &table).expect(name);
            assert!(npc.cast_ai.is_none(), "{name}");
        }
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
        assert_eq!(pts.get(&(44, 49)), Some(&(28352, 143968)), "world 44 Song camp");
        assert_eq!(pts.get(&(44, 50)), Some(&(50720, 102880)), "world 44 Jin camp");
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
