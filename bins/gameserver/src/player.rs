use std::collections::HashMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use jx_data::{DataRoot, IniFile, TabFile};

use crate::item::{accrues, equip_slots_for_detail, ItemCatalog, ItemInstance, ACTIVATED_BY, BAG_CAPACITY, EQUIP_SLOT_COUNT};
use crate::travel_tables::TravelTables;
use crate::vi_overlay::{ItemNames, NpcNames, ObjNames, StringIds, ViOverlay};

#[derive(Clone, Debug)]
pub struct SeriesGrowth {
    pub life_per_level: i32,
    pub stamina_per_level: i32,
    pub mana_per_level: i32,
    pub life_per_vitality: i32,
    pub stamina_per_vitality: i32,
    pub mana_per_energy: i32,
    pub fire_res: i32,
    pub cold_res: i32,
    pub poison_res: i32,
    pub light_res: i32,
    pub physics_res: i32,
}

impl Default for SeriesGrowth {
    fn default() -> Self {
        // Wood (木系) defaults from level_add.txt
        Self {
            life_per_level: 3,
            stamina_per_level: 1,
            mana_per_level: 2,
            life_per_vitality: 5,
            stamina_per_vitality: 1,
            mana_per_energy: 3,
            fire_res: 0,
            cold_res: 0,
            poison_res: 0,
            light_res: 25,
            physics_res: -15,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SkillDef {
    pub req_level: i32,
    pub max_level: i32,
    pub attack_radius: i32,
    pub eqt_limit: i32,
}

pub const EQT_LIMIT_NONE: i32 = -2;
pub const EQT_LIMIT_BARE_HANDS: i32 = -1;
pub const RANGE_WEAPON_EQT_OFFSET: i32 = 100;

/// Weapon class in the same number space as `Skills.txt` `EqtLimit`
/// (`KSkill::CanCast`, KSkills.cpp:185-212): -1 bare hands, 0..99 melee `particular`,
/// 100..199 range `particular + 100`.
pub fn weapon_eqt_class(weapon: Option<(u8, u8)>) -> i32 {
    match weapon {
        None => EQT_LIMIT_BARE_HANDS,
        Some((1, particular)) => particular as i32 + RANGE_WEAPON_EQT_OFFSET,
        Some((_, particular)) => particular as i32,
    }
}

pub fn eqt_limit_satisfied(limit: i32, weapon: Option<(u8, u8)>) -> bool {
    limit == EQT_LIMIT_NONE || weapon_eqt_class(weapon) == limit
}

/// Per-skill-level contribution of an active skill, computed from the original
/// `GetSkillLevelData` script (`Skills.txt` `LvlSetScript` + `LvlSettingN`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SkillLevelEffect {
    pub cost: Option<i32>,
    pub phys_enhance_pct: Option<i32>,
    pub physics: DamageRange,
    pub cold: DamageRange,
    pub fire: DamageRange,
    pub light: DamageRange,
    pub poison: Option<PoisonPacket>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DamageRange {
    pub min: i32,
    pub max: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoisonPacket {
    pub damage: i32,
    pub duration: i32,
    pub interval: i32,
}

pub const ATTR_LIFE_POTION: i32 = 153;
pub const ATTR_MANA_POTION: i32 = 154;
pub const ATTR_STAMINA: i32 = 95;
pub const ATTR_POISON_DAMAGE_REDUCE: i32 = 109;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PotionOverTime {
    pub rate: i32,
    pub remaining: i32,
}

impl PotionOverTime {
    pub fn apply(&mut self, rate: i32, time: i32) {
        if time <= 0 {
            return;
        }
        let (old_rate, old_time) = if self.remaining > 0 {
            (self.rate, self.remaining)
        } else {
            (0, 0)
        };
        let total = old_time.max(time);
        self.rate = ((i64::from(old_rate) * i64::from(old_time)
            + i64::from(rate) * i64::from(time))
            / i64::from(total)) as i32;
        self.remaining = total;
    }

    pub fn take_chunk(&mut self) -> i32 {
        if self.remaining <= 0 {
            return 0;
        }
        self.remaining = (self.remaining - 10).max(0);
        self.rate
    }
}

impl SkillLevelEffect {
    pub fn has_damage_packet(&self) -> bool {
        self.phys_enhance_pct.is_some()
            || self.physics.max > 0
            || self.cold.max > 0
            || self.fire.max > 0
            || self.light.max > 0
            || self.poison.is_some()
    }
}

const SKILL_DAMAGE_KINDS: [&str; 5] = [
    SKILL_PHYSICS_FLAT_KIND,
    SKILL_COLD_KIND,
    SKILL_FIRE_KIND,
    SKILL_LIGHT_KIND,
    SKILL_POISON_KIND,
];
const SKILL_PHYSICS_FLAT_KIND: &str = "physicsdamage_v";
const SKILL_COLD_KIND: &str = "colddamage_v";
const SKILL_FIRE_KIND: &str = "firedamage_v";
const SKILL_LIGHT_KIND: &str = "lightingdamage_v";
const SKILL_POISON_KIND: &str = "poisondamage_v";
const SKILL_ENHANCE_KIND: &str = "physicsenhance_p";
const SKILL_COST_KIND: &str = "skill_cost_v";
const WEAPON_SLOT: usize = 2;
const SKILL_FORMULA_LEVEL_CAP: i32 = 60;
const BASE_RESIST_MAX: i32 = 75;
const LEVEL_ADD_MAX_LEVEL: i32 = 150;

pub(crate) fn is_skill_formula_setting(name: &str) -> bool {
    name == SKILL_ENHANCE_KIND || name == SKILL_COST_KIND || SKILL_DAMAGE_KINDS.contains(&name)
}

fn load_skill_formulas(
    root: &DataRoot,
    tab: &TabFile,
) -> (HashMap<u16, Vec<SkillLevelEffect>>, Vec<String>) {
    let mut formulas = HashMap::new();
    let mut failures = Vec::new();
    for row in 2..=tab.height() {
        let id = tab.get_int(row, "SkillId", 0);
        if id <= 0 || id > u16::MAX as i32 || tab.get_int(row, "SkillStyle", -1) != 0 {
            continue;
        }
        let script = tab.get(row, "LvlSetScript").unwrap_or("").trim().to_string();
        if script.is_empty() {
            continue;
        }
        let names: Vec<String> = (1..=10)
            .filter_map(|i| tab.get(row, &format!("LvlSetting{i}")))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let has_damage = names
            .iter()
            .any(|n| n == SKILL_ENHANCE_KIND || SKILL_DAMAGE_KINDS.contains(&n.as_str()));
        if !has_damage {
            continue;
        }
        let names: Vec<String> = names
            .into_iter()
            .filter(|n| is_skill_formula_setting(n))
            .collect();
        let max_level = tab.get_int(row, "MaxLevel", 0).clamp(1, SKILL_FORMULA_LEVEL_CAP);
        let result = crate::lua_vm::eval_skill_level_script(root, &script, &names, max_level)
            .and_then(|data| build_skill_effects(&data, &names, max_level));
        match result {
            Ok(effects) => {
                formulas.insert(id as u16, effects);
            }
            Err(err) => failures.push(format!("skill {id}: {err}")),
        }
    }
    (formulas, failures)
}

pub(crate) fn build_skill_effects(
    data: &HashMap<String, Vec<Option<[f64; 3]>>>,
    names: &[String],
    max_level: i32,
) -> Result<Vec<SkillLevelEffect>, String> {
    let mut effects = Vec::with_capacity(max_level as usize);
    for lv in 0..max_level as usize {
        let mut effect = SkillLevelEffect::default();
        for name in names {
            let kind = name.as_str();
            let Some(v) = data.get(name).and_then(|rows| rows.get(lv)).copied().flatten() else {
                return Err(format!("{name} level {} returned nothing", lv + 1));
            };
            let (lo, mid, hi) = (v[0].floor() as i32, v[1].floor() as i32, v[2].floor() as i32);
            let range = DamageRange { min: lo, max: hi.max(lo) };
            match kind {
                SKILL_PHYSICS_FLAT_KIND => {
                    effect.physics = range;
                    effect.phys_enhance_pct = None;
                }
                SKILL_ENHANCE_KIND => {
                    effect.phys_enhance_pct = Some(lo);
                    effect.physics = DamageRange::default();
                }
                SKILL_COLD_KIND => effect.cold = range,
                SKILL_FIRE_KIND => effect.fire = range,
                SKILL_LIGHT_KIND => effect.light = range,
                SKILL_POISON_KIND => {
                    effect.poison = (lo > 0).then_some(PoisonPacket {
                        damage: lo,
                        duration: mid,
                        interval: hi.max(1),
                    });
                }
                _ => effect.cost = Some(lo),
            }
        }
        effects.push(effect);
    }
    Ok(effects)
}

#[derive(Clone)]
pub struct PlayerTables {
    pub walk_speed: i32,
    pub run_speed: i32,
    pub level_exp: Vec<i32>,
    pub lead_level_exp: Vec<i32>,
    pub series: [SeriesGrowth; 5],
    pub skills: HashMap<u16, SkillDef>,
    pub skill_by_name: HashMap<String, u16>,
    pub skill_formulas: Arc<HashMap<u16, Vec<SkillLevelEffect>>>,
    pub skill_formula_failures: Arc<Vec<String>>,
    pub travel: TravelTables,
    pub vi: Arc<ViOverlay>,
    pub string_ids: Arc<StringIds>,
    pub npc_names: Arc<NpcNames>,
    pub obj_names: Arc<ObjNames>,
    pub item_names: Arc<ItemNames>,
    pub timer_scripts: Arc<HashMap<i32, String>>,
    pub mission_scripts: Arc<HashMap<i32, String>>,
    pub world_slot_by_id: Arc<HashMap<i32, i32>>,
    pub world_id_by_slot: Arc<HashMap<i32, i32>>,
}

pub const TIMER_TASK_ID_KEY: i32 = 220;
pub const TIMER_TASK_REST_KEY: i32 = 221;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoleTimer {
    pub id: i32,
    pub interval: u32,
    pub deadline: u64,
}

impl RoleTimer {
    pub fn rest(&self, now: u64) -> u64 {
        self.deadline.saturating_sub(now)
    }
}

fn load_timer_scripts(root: &DataRoot) -> HashMap<i32, String> {
    let mut map = HashMap::new();
    if let Ok(txt) = root.read_text(r"\settings\TimerTask.txt") {
        let tab = TabFile::parse(&txt);
        for row in 2..=tab.height() {
            let id = tab.get_int(row, "TASK", 0);
            let script = tab.get(row, "SCRIPT").unwrap_or("").trim();
            if id > 0 && !script.is_empty() {
                map.insert(id, script.to_string());
            }
        }
    }
    map
}

fn load_mission_scripts(root: &DataRoot) -> HashMap<i32, String> {
    let mut map = HashMap::new();
    if let Ok(txt) = root.read_text(r"\settings\task\missions.txt") {
        let tab = TabFile::parse(&txt);
        for row in 2..=tab.height() {
            let script = tab.get(row, "SCRIPT").unwrap_or("").trim();
            if let (Ok(id), false) = (i32::try_from(row - 1), script.is_empty()) {
                map.insert(id, script.to_string());
            }
        }
    }
    map
}

fn load_world_slots(root: &DataRoot) -> (HashMap<i32, i32>, HashMap<i32, i32>) {
    let mut by_id = HashMap::new();
    let mut by_slot = HashMap::new();
    if let Ok(txt) = root.read_text(r"\maps\WorldSet.ini") {
        let ini = IniFile::parse(&txt);
        let count = ini.get_int("Init", "Count", 0).max(0);
        for slot in 0..count {
            let id = ini.get_int("World", &format!("World{slot:02}"), 0);
            if id > 0 {
                by_id.entry(id).or_insert(slot);
                by_slot.entry(slot).or_insert(id);
            }
        }
    }
    (by_id, by_slot)
}

impl PlayerTables {
    pub fn load(root: &DataRoot) -> Self {
        let (walk_speed, run_speed) = match root.read_text(r"\settings\npc\player\BaseValue.ini") {
            Ok(txt) => {
                let ini = IniFile::parse(&txt);
                (
                    ini.get_int("Common", "WalkSpeed", 5).max(1),
                    ini.get_int("Common", "RunSpeed", 10).max(1),
                )
            }
            Err(_) => (5, 10),
        };

        let mut level_exp = Vec::new();
        if let Ok(txt) = root.read_text(r"\settings\npc\player\level_exp.txt") {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let need = tab.get_int(row, "升级需要经验", 0);
                if need > 0 {
                    level_exp.push(need);
                }
            }
        }
        if level_exp.is_empty() {
            level_exp.push(100);
        }

        let mut lead_level_exp = Vec::new();
        if let Ok(txt) = root.read_text(r"\settings\npc\player\level_lead_exp.txt") {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                lead_level_exp.push(tab.get_int(row, "经验", 0));
            }
        }
        lead_level_exp.resize(100, lead_level_exp.last().copied().unwrap_or(0));

        let mut series: [SeriesGrowth; 5] = std::array::from_fn(|_| SeriesGrowth::default());
        if let Ok(txt) = root.read_text(r"\settings\npc\player\level_add.txt") {
            let tab = TabFile::parse(&txt);
            for (idx, row) in (2..=tab.height()).take(5).enumerate() {
                series[idx] = SeriesGrowth {
                    life_per_level: tab.get_int(row, "LifePerLevel", 3),
                    stamina_per_level: tab.get_int(row, "StaminaPerLevel", 1),
                    mana_per_level: tab.get_int(row, "ManaPerLevel", 2),
                    life_per_vitality: tab.get_int(row, "LifePerVitality", 5),
                    stamina_per_vitality: tab.get_int(row, "StaminaPerVitality", 1),
                    mana_per_energy: tab.get_int(row, "ManaPerEnergy", 3),
                    fire_res: tab.get_int(row, "fireres", 0),
                    cold_res: tab.get_int(row, "coldres", 0),
                    poison_res: tab.get_int(row, "poisonres", 0),
                    light_res: tab.get_int(row, "lightingres", 0),
                    physics_res: tab.get_int(row, "physicres", 0),
                };
            }
        }

        let mut skills = HashMap::new();
        let mut skill_by_name = HashMap::new();
        let mut skill_formulas = HashMap::new();
        let mut skill_formula_failures = Vec::new();
        if let Ok(txt) = root.read_text(r"\settings\Skills.txt") {
            let tab = TabFile::parse(&txt);
            (skill_formulas, skill_formula_failures) = load_skill_formulas(root, &tab);
            for failure in &skill_formula_failures {
                eprintln!("skill formula fallback: {failure}");
            }
            for row in 2..=tab.height() {
                let id = tab.get_int(row, "SkillId", 0);
                if id <= 0 || id > u16::MAX as i32 {
                    continue;
                }
                let sid = id as u16;
                let req_level = tab.get_int(row, "ReqLevel", 0).max(0);
                let raw_max = tab.get_int(row, "MaxLevel", 0);
                let max_level = if raw_max <= 0 { 1 } else { raw_max };
                let attack_radius = tab.get_int(row, "AttackRadius", 75).max(50);
                let name = tab.get(row, "SkillName").unwrap_or("").trim().to_string();
                if !name.is_empty() {
                    skill_by_name.insert(name, sid);
                }
                let eqt_limit = tab.get_int(row, "EqtLimit", EQT_LIMIT_NONE);
                skills.insert(sid, SkillDef { req_level, max_level, attack_radius, eqt_limit });
            }
        }

        Self {
            walk_speed,
            run_speed,
            level_exp,
            lead_level_exp,
            series,
            skills,
            skill_by_name,
            skill_formulas: Arc::new(skill_formulas),
            skill_formula_failures: Arc::new(skill_formula_failures),
            travel: TravelTables::load(root),
            vi: Arc::new(ViOverlay::load(root)),
            string_ids: Arc::new(StringIds::load(root)),
            npc_names: Arc::new(NpcNames::load(root)),
            obj_names: Arc::new(ObjNames::load(root)),
            item_names: Arc::new(ItemNames::load(root)),
            timer_scripts: Arc::new(load_timer_scripts(root)),
            mission_scripts: Arc::new(load_mission_scripts(root)),
            world_slot_by_id: {
                let (by_id, _) = load_world_slots(root);
                Arc::new(by_id)
            },
            world_id_by_slot: {
                let (_, by_slot) = load_world_slots(root);
                Arc::new(by_slot)
            },
        }
    }

    pub fn next_exp(&self, level: i32) -> i32 {
        let idx = level.saturating_sub(1) as usize;
        self.level_exp
            .get(idx)
            .copied()
            .filter(|&v| v > 0)
            .unwrap_or_else(|| self.level_exp.last().copied().unwrap_or(100))
    }

    pub fn lead_level_for_exp(&self, exp: i32, current_level: i32) -> i32 {
        const MAX_LEAD_LEVEL: i32 = 100;
        let threshold = |lv: i32| -> i32 {
            if lv < 1 {
                return 0;
            }
            self.lead_level_exp
                .get((lv - 1) as usize)
                .copied()
                .unwrap_or(0)
        };
        if exp <= 0 {
            return 1;
        }
        if current_level > 0 {
            if current_level >= MAX_LEAD_LEVEL {
                return MAX_LEAD_LEVEL;
            }
            if exp < threshold(current_level - 1) {
                return current_level;
            }
            if exp < threshold(current_level + 1) {
                return current_level + 1;
            }
        }
        for i in 0..MAX_LEAD_LEVEL {
            if exp < threshold(i + 1) {
                return i + 1;
            }
        }
        MAX_LEAD_LEVEL
    }

    pub fn skill_limits(&self, id: u16) -> (i32, i32) {
        self.skills
            .get(&id)
            .map(|d| (d.req_level, d.max_level))
            .unwrap_or((0, 1))
    }

    pub fn skill_id_by_name(&self, name: &str) -> Option<u16> {
        self.skill_by_name.get(name.trim()).copied()
    }

    pub fn skill_effect(&self, id: u16, level: i32) -> Option<SkillLevelEffect> {
        let idx = usize::try_from(level.checked_sub(1)?).ok()?;
        self.skill_formulas.get(&id)?.get(idx).copied()
    }

    pub fn skill_range(&self, id: u16) -> i32 {
        self.skills.get(&id).map(|d| d.attack_radius).unwrap_or(75)
    }

    pub fn skill_eqt_limit(&self, id: u16) -> i32 {
        self.skills.get(&id).map(|d| d.eqt_limit).unwrap_or(EQT_LIMIT_NONE)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveState {
    Stand,
    Walk,
    Run,
    Sit,
}

impl MoveState {
    pub fn parse(s: &str) -> Self {
        if s.eq_ignore_ascii_case("run") {
            Self::Run
        } else if s.eq_ignore_ascii_case("walk") {
            Self::Walk
        } else if s.eq_ignore_ascii_case("sit") {
            Self::Sit
        } else {
            Self::Stand
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StatKind {
    Strength,
    Dexterity,
    Vitality,
    Energy,
}

impl StatKind {
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "str" | "strength" => Some(Self::Strength),
            "dex" | "dexterity" => Some(Self::Dexterity),
            "vit" | "vitality" => Some(Self::Vitality),
            "eng" | "energy" | "engergy" => Some(Self::Energy),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlayerSkill {
    pub id: u16,
    pub level: i32,
}

#[derive(Clone, Debug)]
pub struct CharacterStats {
    pub series: u8,
    pub level: i32,
    pub exp: i32,
    pub next_exp: i32,
    pub life: i32,
    pub life_max: i32,
    pub mana: i32,
    pub mana_max: i32,
    pub stamina: i32,
    pub stamina_max: i32,
    pub strength: i32,
    pub dexterity: i32,
    pub vitality: i32,
    pub energy: i32,
    pub attr_points: i32,
    pub skill_points: i32,
    pub walk_speed: i32,
    pub run_speed: i32,
    pub move_state: MoveState,
    pub skills: Vec<PlayerSkill>,
    pub faction: String,
    pub camp: i32,
    pub cur_camp: i32,
    pub rank: i32,
    pub sex: i32,
    pub cash: i32,
    pub rev_pos: (i32, i32),
    pub return_pos: (i32, i32, i32),
    pub fight_state: i32,
    pub logout_rv: i32,
    pub lead_exp: i32,
    pub lead_level: i32,
    pub repute: i32,
    pub tasks: HashMap<i32, i32>,
    pub timer: Option<RoleTimer>,
    pub task_temps: HashMap<i32, i32>,
    pub event_items: HashMap<String, i32>,
    pub equipped: [Option<ItemInstance>; EQUIP_SLOT_COUNT],
    pub bag: Vec<ItemInstance>,
    pub storage: Vec<ItemInstance>,
    pub storage_cash: i32,
    pub equip_hp_bonus: i32,
    pub equip_mp_bonus: i32,
    pub equip_sp_bonus: i32,
    pub equip_ws_bonus: i32,
    pub equip_speed_bonus: i32,
    pub life_potion: PotionOverTime,
    pub mana_potion: PotionOverTime,
    pub death_script: String,
}

#[derive(Default, Clone, Debug)]
pub struct EquipBonuses {
    pub base_min_dmg: i32,
    pub base_max_dmg: i32,
    pub base_defense: i32,
    pub hp: i32,
    pub mp: i32,
    pub sp: i32,
    pub hp_regen: i32,
    pub mp_regen: i32,
    pub sp_regen: i32,
    pub str_b: i32,
    pub dex_b: i32,
    pub vit_b: i32,
    pub ar: i32,
    pub speed_pct: i32,
    pub dmg_pct: i32,
    pub flat_dmg: i32,
    pub def_pct: i32,
    pub rphy: i32,
    pub rcold: i32,
    pub rlight: i32,
    pub rfire: i32,
    pub rpois: i32,
    pub steal_life_pct: i32,
    pub steal_mana_pct: i32,
}

impl CharacterStats {
    /// Wood-element (`木系`, `series = 1`) Lv 1 starter matching `NewPlayerIni02.ini`.
    pub fn new_wood(tables: &PlayerTables) -> Self {
        Self {
            series: 1,
            level: 1,
            exp: 0,
            next_exp: tables.next_exp(1),
            life: 41,
            life_max: 41,
            mana: 38,
            mana_max: 38,
            stamina: 100,
            stamina_max: 100,
            strength: 20,
            dexterity: 35,
            vitality: 20,
            energy: 25,
            attr_points: 0,
            skill_points: 0,
            walk_speed: tables.walk_speed,
            run_speed: tables.run_speed,
            move_state: MoveState::Stand,
            skills: vec![
                PlayerSkill { id: 53, level: 1 }, // 短兵物理攻击
                PlayerSkill { id: 1, level: 1 },  // 长兵物理攻击
                PlayerSkill { id: 2, level: 1 },  // 远程物理攻击
            ],
            faction: String::new(),
            camp: 0,
            cur_camp: 0,
            rank: 0,
            sex: 0,
            cash: 0,
            rev_pos: (53, 0),
            return_pos: (0, 0, 0),
            fight_state: 0,
            logout_rv: 0,
            lead_exp: 0,
            lead_level: 1,
            repute: 0,
            tasks: HashMap::new(),
            timer: None,
            task_temps: HashMap::new(),
            event_items: HashMap::new(),
            equipped: [const { None }; EQUIP_SLOT_COUNT],
            bag: Vec::new(),
            storage: Vec::new(),
            storage_cash: 0,
            equip_hp_bonus: 0,
            equip_mp_bonus: 0,
            equip_sp_bonus: 0,
            equip_ws_bonus: 0,
            equip_speed_bonus: 0,
            life_potion: PotionOverTime::default(),
            mana_potion: PotionOverTime::default(),
            death_script: String::new(),
        }
    }

    pub fn add_lead_exp(&mut self, n: i32, tables: &PlayerTables) {
        if self.lead_level >= 100 {
            return;
        }
        if self.life <= 0 {
            return;
        }
        self.lead_exp = self.lead_exp.saturating_add(n).max(0);
        if self.lead_level <= 0 {
            self.lead_level = 1;
        }
        let need = tables
            .lead_level_exp
            .get((self.lead_level - 1).max(0) as usize)
            .copied()
            .unwrap_or(0);
        if self.lead_exp >= need {
            self.lead_level = tables.lead_level_for_exp(self.lead_exp, self.lead_level);
        }
    }

    pub fn restore_timer(&mut self, now: u64) {
        let id = self.tasks.remove(&TIMER_TASK_ID_KEY).unwrap_or(0);
        let rest = self.tasks.remove(&TIMER_TASK_REST_KEY).unwrap_or(0);
        self.timer = if id > 0 && rest > 0 {
            Some(RoleTimer {
                id,
                interval: rest as u32,
                deadline: now + rest as u64,
            })
        } else {
            None
        };
    }

    pub fn tasks_with_timer(&self, now: u64) -> HashMap<i32, i32> {
        let mut tasks = self.tasks.clone();
        tasks.remove(&TIMER_TASK_ID_KEY);
        tasks.remove(&TIMER_TASK_REST_KEY);
        if let Some(timer) = self.timer {
            tasks.insert(TIMER_TASK_ID_KEY, timer.id);
            tasks.insert(
                TIMER_TASK_REST_KEY,
                timer.rest(now).clamp(1, i32::MAX as u64) as i32,
            );
        }
        tasks
    }

    pub fn is_basic_attack(skill_id: u16) -> bool {
        matches!(skill_id, 1 | 2 | 53)
    }

    pub fn learn_magic(&mut self, skill_id: u16, level: i32) {
        let lv = level.max(0);
        if let Some(entry) = self.skills.iter_mut().find(|s| s.id == skill_id) {
            entry.level = entry.level.max(lv);
        } else {
            self.skills.push(PlayerSkill { id: skill_id, level: lv });
        }
    }

    pub fn del_magic(&mut self, skill_id: u16) {
        self.skills.retain(|s| s.id != skill_id);
    }

    pub fn have_magic(&self, skill_id: u16) -> i32 {
        self.skills
            .iter()
            .find(|s| s.id == skill_id)
            .map(|s| s.level)
            .unwrap_or(-1)
    }

    /// Count how many hidden attributes (`0..=3`) on worn `slot` are unlocked via Five Elements.
    pub fn equip_active_count(&self, slot: usize) -> u8 {
        let Some(item) = self.equipped.get(slot).and_then(Option::as_ref) else {
            return 0;
        };
        let mut count = u8::from(accrues(self.series, item.series));
        for &act_slot in &ACTIVATED_BY[slot] {
            if let Some(other) = self.equipped.get(act_slot).and_then(Option::as_ref) {
                if accrues(other.series, item.series) {
                    count += 1;
                }
            }
        }
        count
    }

    pub fn compute_equip_bonuses(&self) -> EquipBonuses {
        let mut b = EquipBonuses::default();
        for (slot, item_opt) in self.equipped.iter().enumerate() {
            let Some(item) = item_opt else { continue };
            let active = self.equip_active_count(slot) as usize;
            b.base_min_dmg += item.min_dmg;
            b.base_max_dmg += item.max_dmg.max(item.min_dmg);
            b.base_defense += item.defense;
            for (idx, line) in item.magic.iter().enumerate() {
                // Even indices (0,2,4) = dòng hiện; odd indices (1,3,5) = dòng ẩn unlocked by Five Elements.
                if (idx & 1) == 1 && (idx >> 1) >= active {
                    continue;
                }
                match line.attr_id {
                    85 => b.hp += line.val,
                    88 => b.hp_regen += line.val,
                    89 => b.mp += line.val,
                    92 => b.mp_regen += line.val,
                    93 => b.sp += line.val,
                    96 => b.sp_regen += line.val,
                    97 => b.str_b += line.val,
                    98 => b.dex_b += line.val,
                    99 => b.vit_b += line.val,
                    101 => b.rpois += line.val,
                    102 => b.rfire += line.val,
                    103 => b.rlight += line.val,
                    104 => b.rphy += line.val,
                    105 => b.rcold += line.val,
                    111 => b.speed_pct += line.val,
                    114 => {
                        b.rphy += line.val;
                        b.rcold += line.val;
                        b.rfire += line.val;
                        b.rlight += line.val;
                        b.rpois += line.val;
                    }
                    121..=125 => b.flat_dmg += line.val,
                    126 => b.dmg_pct += line.val,
                    136 => b.steal_life_pct += line.val,
                    137 => b.steal_mana_pct += line.val,
                    150 => b.def_pct += line.val,
                    166 => b.ar += line.val,
                    _ => {}
                }
            }
        }
        b
    }

    pub fn meets_skill_equip_limit(&self, tables: &PlayerTables, skill_id: u16) -> bool {
        let weapon = self
            .equipped
            .get(WEAPON_SLOT)
            .and_then(Option::as_ref)
            .map(|w| (w.detail, w.particular));
        eqt_limit_satisfied(tables.skill_eqt_limit(skill_id), weapon)
    }

    fn stat_damage_term(&self, eb: &EquipBonuses) -> i32 {
        let eff_str = self.strength + eb.str_b;
        let eff_dex = self.dexterity + eb.dex_b;
        match self.equipped.get(WEAPON_SLOT).and_then(Option::as_ref).map(|w| w.detail) {
            Some(0) => eff_str / 5,
            Some(1) => eff_dex / 5,
            _ => eff_str / 5 + 1,
        }
    }

    pub fn damage_min(&self) -> i32 {
        let eb = self.compute_equip_bonuses();
        let eq = (eb.base_min_dmg * (100 + eb.dmg_pct) + 50) / 100 + eb.flat_dmg;
        self.stat_damage_term(&eb) + eq
    }

    pub fn damage_max(&self) -> i32 {
        let eb = self.compute_equip_bonuses();
        let eq = (eb.base_max_dmg * (100 + eb.dmg_pct) + 50) / 100 + eb.flat_dmg;
        self.stat_damage_term(&eb) + eq
    }

    pub fn attack_rating(&self) -> i32 {
        let eb = self.compute_equip_bonuses();
        let eff_dex = self.dexterity + eb.dex_b;
        (eff_dex * 4 - 28).max(0) + eb.ar
    }

    pub fn defense(&self) -> i32 {
        let eb = self.compute_equip_bonuses();
        let eff_dex = self.dexterity + eb.dex_b;
        let eq_def = (eb.base_defense * (100 + eb.def_pct) + 50) / 100;
        eff_dex / 4 + eq_def
    }

    pub fn resistances(&self, tables: &PlayerTables) -> (i32, i32, i32, i32, i32) {
        let g = &tables.series[(self.series as usize).min(4)];
        let eb = self.compute_equip_bonuses();
        let level = if (1..LEVEL_ADD_MAX_LEVEL).contains(&self.level) { self.level } else { 0 };
        let total = |per_level: i32, equip: i32| {
            crate::combat::effective_resist(per_level * level / 100 + equip, BASE_RESIST_MAX)
        };
        (
            total(g.physics_res, eb.rphy),
            total(g.cold_res, eb.rcold),
            total(g.light_res, eb.rlight),
            total(g.fire_res, eb.rfire),
            total(g.poison_res, eb.rpois),
        )
    }

    pub fn recalc_equip_bonuses(&mut self, tables: &PlayerTables) {
        let g = &tables.series[(self.series as usize).min(4)];
        let eb = self.compute_equip_bonuses();
        let new_hp = eb.hp + eb.vit_b * g.life_per_vitality;
        let new_mp = eb.mp;
        let new_sp = eb.sp + eb.vit_b * g.stamina_per_vitality;
        let new_ws = if eb.speed_pct > 0 {
            (tables.walk_speed * eb.speed_pct / 100).max(1)
        } else {
            0
        };
        let new_rs = if eb.speed_pct > 0 {
            (tables.run_speed * eb.speed_pct / 100).max(1)
        } else {
            0
        };

        self.life_max = (self.life_max - self.equip_hp_bonus + new_hp).max(1);
        self.mana_max = (self.mana_max - self.equip_mp_bonus + new_mp).max(1);
        self.stamina_max = (self.stamina_max - self.equip_sp_bonus + new_sp).max(1);
        self.walk_speed = (self.walk_speed - self.equip_ws_bonus + new_ws).max(1);
        self.run_speed = (self.run_speed - self.equip_speed_bonus + new_rs).max(1);
        self.life = self.life.min(self.life_max);
        self.mana = self.mana.min(self.mana_max);
        self.stamina = self.stamina.min(self.stamina_max);

        self.equip_hp_bonus = new_hp;
        self.equip_mp_bonus = new_mp;
        self.equip_sp_bonus = new_sp;
        self.equip_ws_bonus = new_ws;
        self.equip_speed_bonus = new_rs;
    }

    pub fn equip_from_bag(
        &mut self,
        uid: u32,
        tables: &PlayerTables,
        catalog: &ItemCatalog,
    ) -> Result<String, &'static str> {
        let idx = self
            .bag
            .iter()
            .position(|i| i.uid == uid)
            .ok_or("no_item")?;
        let item = &self.bag[idx];
        if catalog.item_genre(item) != 0 {
            return Err("invalid_slot");
        }
        if self.level < item.req_level {
            return Err("req_level");
        }
        if let Some(req_sex) = item.req_sex {
            if self.sex != req_sex as i32 {
                return Err("req_sex");
            }
        }
        let slots = equip_slots_for_detail(item.detail);
        let &slot = slots
            .iter()
            .find(|&&s| self.equipped[s].is_none())
            .or_else(|| slots.first())
            .ok_or("invalid_slot")?;

        let new_item = self.bag.remove(idx);
        let name = new_item.name.clone();
        if let Some(old_item) = self.equipped[slot].replace(new_item) {
            self.bag.insert(idx, old_item);
        }
        self.recalc_equip_bonuses(tables);
        Ok(name)
    }

    pub fn unequip_slot(&mut self, slot: usize, tables: &PlayerTables) -> Result<String, &'static str> {
        if slot >= EQUIP_SLOT_COUNT {
            return Err("invalid_slot");
        }
        if self.equipped[slot].is_none() {
            return Err("empty_slot");
        }
        if self.bag.len() >= BAG_CAPACITY {
            return Err("bag_full");
        }
        let item = self.equipped[slot].take().unwrap();
        let name = item.name.clone();
        self.bag.push(item);
        self.recalc_equip_bonuses(tables);
        Ok(name)
    }

    pub fn remove_from_bag(&mut self, uid: u32) -> Option<ItemInstance> {
        let idx = self.bag.iter().position(|i| i.uid == uid)?;
        Some(self.bag.remove(idx))
    }

    pub fn inv_lines(&self, item_names: &ItemNames) -> String {
        let mut out = String::new();
        for (slot, item_opt) in self.equipped.iter().enumerate() {
            if let Some(item) = item_opt {
                let act = self.equip_active_count(slot);
                out.push_str(&format!("eq {slot} {}\n", item.protocol_fields(act, item_names)));
            }
        }
        for (idx, item) in self.bag.iter().enumerate() {
            out.push_str(&format!("bag {idx} {}\n", item.protocol_fields(0, item_names)));
        }
        out.push_str("inv_end\n");
        out
    }

    pub fn box_lines(&self, item_names: &ItemNames) -> String {
        let mut out = format!("box {}\n", self.storage_cash);
        for (idx, item) in self.storage.iter().enumerate() {
            out.push_str(&format!("boxitem {idx} {}\n", item.protocol_fields(0, item_names)));
        }
        out.push_str("box_end\n");
        out
    }

    /// Runs every `GAME_UPDATE_TIME = 10` ticks (10/18s = 0.556s):
    /// Running outside safe zones (`fight_state != 0`) drains 3 stamina (forcing Walk at 0);
    /// inside safe zones / towns (`fight_state == 0`), running does NOT drain stamina and recovers +1.
    /// Walking recovers +1, standing/sitting recover +2.
    /// When sitting (`do_sit` in `KNpc::ProcessState`), recovers 0.3% max HP & MP (min 1) per tick.
    pub fn tick_update(&mut self) {
        match self.move_state {
            MoveState::Run => {
                if self.fight_state == 0 {
                    self.stamina = (self.stamina + 1).min(self.stamina_max);
                } else {
                    self.stamina = (self.stamina - 3).max(0);
                    if self.stamina == 0 {
                        self.move_state = MoveState::Walk;
                    }
                }
            }
            MoveState::Walk => {
                self.stamina = (self.stamina + 1).min(self.stamina_max);
            }
            MoveState::Stand => {
                self.stamina = (self.stamina + 2).min(self.stamina_max);
            }
            MoveState::Sit => {
                self.stamina = (self.stamina + 2).min(self.stamina_max);
                if self.life > 0 && self.life < self.life_max {
                    let add = (self.life_max * 3 / 1000).max(1);
                    self.life = (self.life + add).min(self.life_max);
                }
                if self.mana < self.mana_max {
                    let add = (self.mana_max * 3 / 1000).max(1);
                    self.mana = (self.mana + add).min(self.mana_max);
                }
            }
        }
    }

    pub fn tick_potion_over_time(&mut self) {
        if self.life <= 0 {
            self.life_potion = PotionOverTime::default();
            self.mana_potion = PotionOverTime::default();
        } else {
            let life_chunk = self.life_potion.take_chunk();
            if life_chunk > 0 {
                self.life = (self.life + life_chunk).min(self.life_max);
            }
            let mana_chunk = self.mana_potion.take_chunk();
            if mana_chunk > 0 {
                self.mana = (self.mana + mana_chunk).min(self.mana_max);
            }
        }
    }

    /// Runs every 20 ticks (~1.11s): recovers mana naturally, and recovers HP only when out of combat.
    pub fn tick_regen(&mut self, in_combat: bool) -> bool {
        let eb = self.compute_equip_bonuses();
        let mut changed = false;
        if !in_combat && self.life > 0 && self.life < self.life_max {
            self.life = (self.life + 1 + eb.hp_regen.max(0)).min(self.life_max);
            changed = true;
        }
        if self.mana < self.mana_max {
            self.mana = (self.mana + 1 + eb.mp_regen.max(0)).min(self.mana_max);
            changed = true;
        }
        if eb.sp_regen > 0 && self.stamina < self.stamina_max && self.move_state != MoveState::Run {
            self.stamina = (self.stamina + eb.sp_regen).min(self.stamina_max);
            changed = true;
        }
        changed
    }

    pub fn add_combat_exp(&mut self, raw_exp: i32, target_level: i32, tables: &PlayerTables) -> (i32, i32) {
        if raw_exp <= 0 {
            return (0, 0);
        }
        let sub = self.level - target_level;
        let gained = if sub <= 5 {
            raw_exp
        } else if sub <= 15 {
            raw_exp * (295 - 19 * sub) / 200
        } else {
            raw_exp / 20
        }
        .max(1);
        let levels = self.add_exp(gained, tables);
        (gained, levels)
    }

    pub fn add_exp(&mut self, amount: i32, tables: &PlayerTables) -> i32 {
        if amount <= 0 {
            return 0;
        }
        self.exp = self.exp.saturating_add(amount);
        let growth = &tables.series[(self.series as usize).min(4)];
        let mut gained = 0;
        while self.level < 200 && self.exp >= self.next_exp {
            self.exp -= self.next_exp;
            self.level += 1;
            self.attr_points += 5;
            self.skill_points += 1;
            self.life_max += growth.life_per_level;
            self.stamina_max += growth.stamina_per_level;
            self.mana_max += growth.mana_per_level;
            self.life = self.life_max;
            self.mana = self.mana_max;
            self.stamina = self.stamina_max;
            self.next_exp = tables.next_exp(self.level);
            gained += 1;
        }
        gained
    }

    pub fn add_stat(&mut self, kind: StatKind, amount: i32, tables: &PlayerTables) -> Result<(), &'static str> {
        if amount <= 0 || amount > self.attr_points {
            return Err("no_points");
        }
        let growth = &tables.series[(self.series as usize).min(4)];
        match kind {
            StatKind::Strength => self.strength += amount,
            StatKind::Dexterity => self.dexterity += amount,
            StatKind::Vitality => {
                self.vitality += amount;
                self.life_max += growth.life_per_vitality * amount;
                self.stamina_max += growth.stamina_per_vitality * amount;
            }
            StatKind::Energy => {
                self.energy += amount;
                self.mana_max += growth.mana_per_energy * amount;
            }
        }
        self.attr_points -= amount;
        Ok(())
    }

    pub fn add_skill(&mut self, skill_id: u16, tables: &PlayerTables) -> Result<i32, &'static str> {
        if Self::is_basic_attack(skill_id) {
            return Err("cannot_upgrade_basic");
        }
        let Some(entry) = self.skills.iter_mut().find(|s| s.id == skill_id) else {
            return Err("not_learned");
        };
        if self.skill_points < 1 {
            return Err("no_skill_point");
        }
        let (req_level, max_level) = tables.skill_limits(skill_id);
        let next_lv = entry.level + 1;
        if next_lv > max_level {
            return Err("max_level");
        }
        if self.level < req_level || next_lv > self.level - req_level + 1 {
            return Err("req_level");
        }
        self.skill_points -= 1;
        entry.level = next_lv;
        Ok(entry.level)
    }

    pub fn stat_line(&self, tables: &PlayerTables) -> String {
        let eb = self.compute_equip_bonuses();
        let (rphy, rcold, rlight, rfire, rpois) = self.resistances(tables);
        let eff_str = self.strength + eb.str_b;
        let eff_dex = self.dexterity + eb.dex_b;
        let eff_vit = self.vitality + eb.vit_b;
        let run = if self.move_state == MoveState::Run && (self.fight_state == 0 || self.stamina > 0) { 1 } else { 0 };
        let sit = if self.move_state == MoveState::Sit { 1 } else { 0 };
        let faction = if self.faction.is_empty() {
            "none".to_string()
        } else {
            self.faction.replace(' ', "_")
        };
        format!(
            "stat series={} level={} exp={} next={} hp={} hpmax={} mp={} mpmax={} sp={} spmax={} str={} dex={} vit={} eng={} attr={} spoint={} ws={} rs={} dmg={} dmgmax={} ar={} def={} rphy={} rcold={} rlight={} rfire={} rpois={} run={} sit={} fight={} sex={} faction={} cash={} task33={} t28={} t29={} t30={}\n",
            self.series,
            self.level,
            self.exp,
            self.next_exp,
            self.life,
            self.life_max,
            self.mana,
            self.mana_max,
            self.stamina,
            self.stamina_max,
            eff_str,
            eff_dex,
            eff_vit,
            self.energy,
            self.attr_points,
            self.skill_points,
            self.walk_speed,
            self.run_speed,
            self.damage_min(),
            self.damage_max(),
            self.attack_rating(),
            self.defense(),
            rphy,
            rcold,
            rlight,
            rfire,
            rpois,
            run,
            sit,
            self.fight_state,
            self.sex,
            faction,
            self.cash,
            self.tasks.get(&33).copied().unwrap_or(0),
            self.task_temps.get(&28).copied().unwrap_or(0),
            self.task_temps.get(&29).copied().unwrap_or(0),
            self.task_temps.get(&30).copied().unwrap_or(0)
        )
    }

    pub fn skill_lines(&self, tables: &PlayerTables) -> String {
        let mut out = String::new();
        for sk in &self.skills {
            let (req, max) = tables.skill_limits(sk.id);
            out.push_str(&format!("skill {} {} {} {}\n", sk.id, sk.level, max, req));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn load_tables() -> Option<PlayerTables> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        DataRoot::open(path).ok().map(|r| PlayerTables::load(&r))
    }

    #[test]
    fn wood_starter_stats_match_original_tables() {
        let Some(tables) = load_tables() else { return };
        assert_eq!(tables.walk_speed, 5);
        assert_eq!(tables.run_speed, 10);
        assert_eq!(tables.next_exp(1), 100);
        assert_eq!(tables.series[1].life_per_level, 3);
        assert_eq!(tables.series[1].life_per_vitality, 5);
        assert_eq!(tables.series[1].mana_per_energy, 3);
        assert_eq!(tables.series[1].light_res, 25);
        assert_eq!(tables.series[1].physics_res, -15);

        let stats = CharacterStats::new_wood(&tables);
        assert_eq!(stats.series, 1);
        assert_eq!(stats.level, 1);
        assert_eq!(stats.strength, 20);
        assert_eq!(stats.dexterity, 35);
        assert_eq!(stats.vitality, 20);
        assert_eq!(stats.energy, 25);
        assert_eq!(stats.life_max, 41);
        assert_eq!(stats.mana_max, 38);
        assert_eq!(stats.stamina_max, 100);
        assert_eq!(stats.damage_min(), 5);
        assert_eq!(stats.damage_max(), 5);
        assert_eq!(stats.attack_rating(), 112);
        assert_eq!(stats.defense(), 8);
    }

    #[test]
    fn add_lead_exp_skips_dead_character_and_rewards_living() {
        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        stats.life = 0;
        stats.add_lead_exp(500, &tables);
        assert_eq!((stats.lead_exp, stats.lead_level), (0, 1), "dead role gains no lead exp");
        stats.life = stats.life_max;
        stats.add_lead_exp(500, &tables);
        assert_eq!((stats.lead_exp, stats.lead_level), (500, 2), "living role gains 500 lead exp");
    }

    #[test]
    fn level_up_and_stat_allocation_follow_wood_formulas() {
        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        assert_eq!(stats.skills.iter().map(|s| s.id).collect::<Vec<_>>(), vec![53, 1, 2]);
        stats.life = 10;
        stats.mana = 5;
        stats.stamina = 20;

        let gained = stats.add_exp(150, &tables);
        assert_eq!(gained, 1);
        assert_eq!(stats.level, 2);
        assert_eq!(stats.exp, 50);
        assert_eq!(stats.next_exp, 500);
        assert_eq!(stats.attr_points, 5);
        assert_eq!(stats.skill_points, 1);
        assert_eq!(stats.life_max, 44);
        assert_eq!(stats.mana_max, 40);
        assert_eq!(stats.stamina_max, 101);
        assert_eq!(stats.life, 44);
        assert_eq!(stats.mana, 40);
        assert_eq!(stats.stamina, 101);

        stats.add_stat(StatKind::Vitality, 2, &tables).unwrap();
        assert_eq!(stats.vitality, 22);
        assert_eq!(stats.life_max, 54);
        assert_eq!(stats.stamina_max, 103);
        stats.add_stat(StatKind::Energy, 2, &tables).unwrap();
        assert_eq!(stats.energy, 27);
        assert_eq!(stats.mana_max, 46);
        assert_eq!(stats.attr_points, 1);

        // Cannot upgrade basic attacks or unlearned faction skills
        assert_eq!(stats.add_skill(53, &tables), Err("cannot_upgrade_basic"));
        assert_eq!(stats.add_skill(45, &tables), Err("not_learned"));

        // At Lv 10 after Lua AddMagic(45), player can upgrade 45 from 0 -> 1,
        // and a second point at Lv 10 fails with req_level (needs Lv 11 for skill Lv 2).
        stats.level = 10;
        stats.skill_points = 2;
        stats.learn_magic(45, 0);
        assert_eq!(stats.add_skill(45, &tables), Ok(1));
        assert_eq!(stats.skill_points, 1);
        assert_eq!(stats.add_skill(45, &tables), Err("req_level"));
    }

    #[test]
    fn stamina_drains_on_run_and_forces_walk_at_zero() {
        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);

        // In town / safe zone (fight_state == 0): running never drains stamina, recovers +1.
        stats.fight_state = 0;
        stats.stamina = 98;
        stats.move_state = MoveState::Run;
        stats.tick_update();
        assert_eq!(stats.stamina, 99);
        assert_eq!(stats.move_state, MoveState::Run);
        stats.stamina = 0;
        stats.tick_update();
        assert_eq!(stats.stamina, 1);
        assert_eq!(stats.move_state, MoveState::Run);

        // Outside town / combat zone (fight_state == 1): running drains -3 and forces Walk at 0.
        stats.fight_state = 1;
        stats.stamina = 5;
        stats.move_state = MoveState::Run;
        stats.tick_update();
        assert_eq!(stats.stamina, 2);
        assert_eq!(stats.move_state, MoveState::Run);

        stats.tick_update();
        assert_eq!(stats.stamina, 0);
        assert_eq!(stats.move_state, MoveState::Walk);

        stats.tick_update();
        assert_eq!(stats.stamina, 1);

        stats.move_state = MoveState::Stand;
        stats.tick_update();
        assert_eq!(stats.stamina, 3);

        // Meditation (do_sit): recovers HP & MP by max(max*3/1000, 1) and stamina +2
        stats.life = 10;
        stats.mana = 5;
        stats.move_state = MoveState::Sit;
        stats.tick_update();
        assert_eq!(stats.life, 11);
        assert_eq!(stats.mana, 6);
        assert_eq!(stats.stamina, 5);

        stats.life_max = 1000;
        stats.mana_max = 1000;
        stats.life = 500;
        stats.mana = 500;
        stats.tick_update();
        assert_eq!(stats.life, 503);
        assert_eq!(stats.mana, 503);
    }

    #[test]
    fn equip_and_unequip_applies_and_reverts_stats() {
        use crate::item::MagicLine;

        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        let base_hp = stats.life_max;
        let base_dmg = stats.damage_min();
        let base_def = stats.defense();
        let base_spd = stats.run_speed;

        stats.bag.push(ItemInstance {
            uid: 101,
            name: "铁匕首".into(),
            detail: 0,
            particular: 0,
            series: 3, // Hỏa (được Mộc của nhân vật kích 1 dòng ẩn!)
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
            magic: vec![MagicLine { attr_id: 85, val: 15 }],
        });
        stats.bag.push(ItemInstance {
            uid: 102,
            name: "草鞋".into(),
            detail: 5,
            particular: 0,
            series: 0,
            level: 2,
            req_level: 1,
            req_sex: Some(0),
            quality: 1,
            price: 200,
            icon: "\\spr\\item\\equip\\boots\\obj-shoes01.spr".into(),
            obj_idx: 28,
            min_dmg: 0,
            max_dmg: 0,
            defense: 12,
            magic: vec![MagicLine { attr_id: 111, val: 15 }], // +15% walk/run speed -> +1..+2
        });

        stats.equip_from_bag(101, &tables, &ItemCatalog::default()).expect("equip weapon");
        assert_eq!(stats.bag.len(), 1);
        assert_eq!(stats.damage_min(), base_dmg - 1 + 4);
        assert_eq!(stats.damage_max(), base_dmg - 1 + 7);
        assert_eq!(stats.life_max, base_hp + 15);
        assert_eq!(stats.defense(), base_def);

        stats.equip_from_bag(102, &tables, &ItemCatalog::default()).expect("equip boots");
        assert!(stats.bag.is_empty());
        assert_eq!(stats.defense(), base_def + 12);
        assert_eq!(stats.run_speed, base_spd + 1);

        stats.unequip_slot(2, &tables).expect("unequip weapon");
        stats.unequip_slot(9, &tables).expect("unequip boots");
        assert_eq!(stats.bag.len(), 2);
        assert_eq!(stats.damage_min(), base_dmg);
        assert_eq!(stats.life_max, base_hp);
        assert_eq!(stats.run_speed, base_spd);
        assert_eq!(stats.defense(), base_def);
    }

    #[test]
    fn inv_and_box_lines_show_vietnamese_item_names_without_han() {
        use crate::item::MagicLine;

        let Some(tables) = load_tables() else { return };
        let is_han = |c: char| {
            ('\u{4e00}'..='\u{9fff}').contains(&c) || ('\u{3400}'..='\u{4dbf}').contains(&c)
        };
        let mut stats = CharacterStats::new_wood(&tables);
        let sample = |uid, name: &str, detail: u8, particular: u8, level: i32, icon: &str| ItemInstance {
            uid,
            name: name.into(),
            detail,
            particular,
            series: 0,
            level,
            req_level: 1,
            req_sex: None,
            quality: 0,
            price: 100,
            icon: icon.into(),
            obj_idx: 22,
            min_dmg: 0,
            max_dmg: 0,
            defense: 0,
            magic: Vec::<MagicLine>::new(),
        };
        stats.equipped[2] = Some(sample(
            101,
            "铁匕首",
            0,
            0,
            1,
            "\\spr\\item\\equip\\closeweapon\\obj-sword01.spr",
        ));
        stats.bag.push(sample(
            102,
            "草鞋",
            5,
            0,
            1,
            "\\spr\\item\\equip\\boots\\obj-shoes01.spr",
        ));
        stats.storage.push(sample(
            103,
            "金创药（中）",
            0,
            0,
            2,
            "\\spr\\item\\medecine\\obj-potion01.spr",
        ));

        let inv = stats.inv_lines(&tables.item_names);
        assert!(!inv.chars().any(is_han), "inv leaked Han:\n{inv}");
        assert!(inv.contains("eq 2 101 "), "{inv}");
        assert!(inv.contains("Thiết_Trủy_thủ"), "{inv}");
        assert!(inv.contains("bag 0 102 "), "{inv}");
        assert!(inv.contains("Thảo_Ngoa"), "{inv}");
        let box_lines = stats.box_lines(&tables.item_names);
        assert!(!box_lines.chars().any(is_han), "box leaked Han:\n{box_lines}");
        assert!(box_lines.contains("boxitem 0 103 "), "{box_lines}");
        assert!(box_lines.contains("Kim_Sáng_Dược_(trung)"), "{box_lines}");
        assert_eq!(stats.bag[0].name, "草鞋");
        assert_eq!(stats.storage[0].name, "金创药（中）");
        assert_eq!(stats.equipped[2].as_ref().expect("weapon").name, "铁匕首");
    }

    #[test]
    fn physical_base_damage_follows_set_npc_physics_damage_for_three_weapon_cases() {
        let Some(root) = DataRoot::open(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server"),
        )
        .ok() else {
            return;
        };
        let Some(tables) = load_tables() else { return };
        let catalog = crate::item::ItemCatalog::load(&root);
        let mut stats = CharacterStats::new_wood(&tables);
        assert_eq!((stats.strength, stats.dexterity), (20, 35));

        // No weapon: GetWeaponDamage -> str/5+1 for both bounds = 5.
        assert_eq!((stats.damage_min(), stats.damage_max()), (5, 5));

        let make = |name: &str, uid: u32| {
            let idx = catalog
                .templates
                .iter()
                .position(|t| t.name == name)
                .unwrap_or_else(|| panic!("{name} missing"));
            catalog.make_shop_item(idx, uid, 0).expect("item")
        };

        // Melee 铁匕首 (meleeweapon.txt row 2, 4..7): weapon + str/5 = 4+4 / 7+4, no +1.
        let dagger = make("铁匕首", 1);
        assert_eq!((dagger.detail, dagger.min_dmg, dagger.max_dmg), (0, 4, 7));
        stats.bag.push(dagger);
        stats.equip_from_bag(1, &tables, &ItemCatalog::default()).expect("equip dagger");
        assert_eq!((stats.damage_min(), stats.damage_max()), (8, 11));
        stats.unequip_slot(2, &tables).expect("unequip dagger");

        // Range 金钱镖 (rangeweapon.txt row 2, 4..9): weapon + dex/5 = 4+7 / 9+7.
        let dart = make("金钱镖", 2);
        assert_eq!((dart.detail, dart.min_dmg, dart.max_dmg), (1, 4, 9));
        stats.bag.push(dart);
        stats.equip_from_bag(2, &tables, &ItemCatalog::default()).expect("equip dart");
        assert_eq!((stats.damage_min(), stats.damage_max()), (11, 16));

        stats.strength = 100;
        stats.dexterity = 60;
        assert_eq!((stats.damage_min(), stats.damage_max()), (4 + 12, 9 + 12), "range ignores str");
        stats.unequip_slot(2, &tables).expect("unequip dart");
        assert_eq!((stats.damage_min(), stats.damage_max()), (21, 21), "bare hands use str only");
        stats.bag.push(make("铁匕首", 3));
        stats.equip_from_bag(3, &tables, &ItemCatalog::default()).expect("equip dagger again");
        assert_eq!((stats.damage_min(), stats.damage_max()), (4 + 20, 7 + 20), "melee ignores dex");
    }

    #[test]
    fn five_elements_hidden_lines_activate_and_deactivate_accurately() {
        use crate::item::MagicLine;

        let Some(tables) = load_tables() else { return };
        // Player is Wood (series = 1). Wood accrues Fire (3), NOT Earth (4).
        let mut stats = CharacterStats::new_wood(&tables);
        let (_, _, _, base_fire, base_poison) = stats.resistances(&tables);
        let base_hp = stats.life_max;

        // Armor (slot 3) of Metal (0), activated by: player's Earth? No -> active_count = 0 initially;
        // ACTIVATED_BY[3] = [7 (Nhẫn 2), 4 (Đai lưng)], needing Earth (4) to activate Metal (0).
        stats.bag.push(ItemInstance {
            uid: 201,
            name: "测试铁甲".into(),
            detail: 2, // armor -> slot 3
            particular: 0,
            series: 0, // Metal
            level: 1,
            req_level: 1,
            req_sex: Some(0),
            quality: 1,
            price: 100,
            icon: String::new(),
            obj_idx: 22,
            min_dmg: 0,
            max_dmg: 0,
            defense: 40,
            magic: vec![
                MagicLine { attr_id: 85, val: 20 },  // idx 0: Dòng hiện -> Sinh +20 (always active)
                MagicLine { attr_id: 101, val: 15 }, // idx 1: Dòng ẩn 1 -> Kháng độc +15%
                MagicLine { attr_id: 89, val: 30 },  // idx 2: Dòng hiện -> Nội +30 (always active)
                MagicLine { attr_id: 102, val: 18 }, // idx 3: Dòng ẩn 2 -> Kháng hỏa +18%
            ],
        });
        // Belt (slot 4) of Earth (4) activates Armor's 1st hidden line (Earth -> Metal).
        stats.bag.push(ItemInstance {
            uid: 202,
            name: "测试腰带".into(),
            detail: 6, // belt -> slot 4
            particular: 0,
            series: 4, // Earth
            level: 1,
            req_level: 1,
            req_sex: None,
            quality: 0,
            price: 50,
            icon: String::new(),
            obj_idx: 22,
            min_dmg: 0,
            max_dmg: 0,
            defense: 5,
            magic: vec![],
        });
        // Ring (detail 3 -> fills slot 6 Nhẫn 1 first; second ring goes into slot 7 Nhẫn 2!) of Earth (4).
        stats.bag.push(ItemInstance {
            uid: 203,
            name: "测试绿戒1".into(),
            detail: 3,
            particular: 0,
            series: 2,
            level: 1,
            req_level: 1,
            req_sex: None,
            quality: 0,
            price: 50,
            icon: String::new(),
            obj_idx: 22,
            min_dmg: 0,
            max_dmg: 0,
            defense: 0,
            magic: vec![],
        });
        stats.bag.push(ItemInstance {
            uid: 204,
            name: "测试土戒2".into(),
            detail: 3,
            particular: 0,
            series: 4, // Earth in slot 7 activates Armor's 2nd hidden line!
            level: 1,
            req_level: 1,
            req_sex: None,
            quality: 0,
            price: 50,
            icon: String::new(),
            obj_idx: 22,
            min_dmg: 0,
            max_dmg: 0,
            defense: 0,
            magic: vec![],
        });

        stats.equip_from_bag(201, &tables, &ItemCatalog::default()).unwrap();
        assert_eq!(stats.equip_active_count(3), 0);
        assert_eq!(stats.life_max, base_hp + 20); // visible active
        assert_eq!(stats.resistances(&tables).4, base_poison); // hidden 1 inactive
        assert_eq!(stats.resistances(&tables).3, base_fire);   // hidden 2 inactive

        stats.equip_from_bag(202, &tables, &ItemCatalog::default()).unwrap(); // equips Belt (slot 4, Earth)
        assert_eq!(stats.equip_active_count(3), 1);
        assert_eq!(stats.resistances(&tables).4, base_poison + 15); // hidden 1 unlocked!
        assert_eq!(stats.resistances(&tables).3, base_fire);        // hidden 2 still locked

        stats.equip_from_bag(203, &tables, &ItemCatalog::default()).unwrap(); // Nhẫn 1
        stats.equip_from_bag(204, &tables, &ItemCatalog::default()).unwrap(); // Nhẫn 2 (Earth)
        assert_eq!(stats.equip_active_count(3), 2);
        assert_eq!(stats.resistances(&tables).4, base_poison + 15);
        assert_eq!(stats.resistances(&tables).3, base_fire + 18); // hidden 2 unlocked!

        // Remove Belt -> active drops back to 1 (hidden 2 turns off cleanly)
        stats.unequip_slot(4, &tables).unwrap();
        assert_eq!(stats.equip_active_count(3), 1);
        assert_eq!(stats.resistances(&tables).4, base_poison + 15);
        assert_eq!(stats.resistances(&tables).3, base_fire);
    }

    #[test]
    fn player_resistances_sum_level_base_and_real_magicattrib_rows_like_calc_damage() {
        use crate::item::MagicLine;

        let Some(root) = DataRoot::open(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server"),
        )
        .ok() else {
            return;
        };
        let tables = PlayerTables::load(&root);
        let catalog = crate::item::ItemCatalog::load(&root);
        let row = |attr: u16, req_level: i32| {
            catalog
                .magic_rows
                .iter()
                .find(|m| m.attr_id == attr && m.req_level == req_level)
                .unwrap_or_else(|| panic!("magicattrib {attr} lv{req_level}"))
        };
        let physics = row(104, 2);
        assert_eq!((physics.is_prefix, physics.series_req, physics.min_val, physics.max_val), (false, Some(3), 3, 6));
        assert!(physics.drop_rates[6] > 0);
        let all = row(114, 1);
        assert_eq!((all.is_prefix, all.min_val, all.max_val), (true, 1, 2));
        assert!(all.drop_rates[4] > 0);

        let make = |detail: u8, uid: u32, series: u8, magic: Vec<MagicLine>| {
            let idx = catalog
                .templates
                .iter()
                .position(|t| t.detail == detail && t.level == 1 && t.req_sex != Some(1))
                .expect("tier 1 template");
            let mut item = catalog.make_shop_item(idx, uid, series).expect("item");
            assert!(item.magic.is_empty());
            item.magic = magic;
            item
        };

        let mut stats = CharacterStats::new_wood(&tables);
        stats.level = 20;
        assert_eq!(stats.resistances(&tables), (-3, 0, 5, 0, 0));

        let mut belt = make(6, 1, 3, vec![
            MagicLine { attr_id: 85, val: 0 },
            MagicLine { attr_id: 104, val: physics.max_val },
        ]);
        belt.req_level = 1;
        stats.bag.push(belt);
        stats.equip_from_bag(1, &tables, &ItemCatalog::default()).expect("equip belt");
        assert_eq!(stats.equip_active_count(4), 1);
        assert_eq!(stats.resistances(&tables), (3, 0, 5, 0, 0));

        let mut amulet = make(4, 2, 0, vec![MagicLine { attr_id: 114, val: all.max_val }]);
        amulet.req_level = 1;
        stats.bag.push(amulet);
        stats.equip_from_bag(2, &tables, &ItemCatalog::default()).expect("equip amulet");
        assert_eq!(stats.resistances(&tables), (5, 2, 7, 2, 2));

        stats.equipped[1].as_mut().unwrap().magic[0].val = 200;
        assert_eq!(stats.resistances(&tables), (75, 75, 75, 75, 75));

        stats.unequip_slot(1, &tables).expect("unequip amulet");
        stats.unequip_slot(4, &tables).expect("unequip belt");
        for (level, physics, light) in [(1, 0, 0), (7, -1, 1), (100, -15, 25), (149, -22, 37), (150, 0, 0)] {
            stats.level = level;
            assert_eq!(stats.resistances(&tables), (physics, 0, light, 0, 0), "lv{level}");
        }
    }

    #[test]
    fn male_character_cannot_equip_female_only_item() {
        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        assert_eq!(stats.sex, 0); // Male

        stats.bag.push(ItemInstance {
            uid: 301,
            name: "铜项链".into(),
            detail: 4, // amulet -> slot 1
            particular: 0,
            series: 0,
            level: 1,
            req_level: 1,
            req_sex: Some(1), // Female only
            quality: 0,
            price: 50,
            icon: String::new(),
            obj_idx: 22,
            min_dmg: 0,
            max_dmg: 0,
            defense: 5,
            magic: vec![],
        });
        stats.bag.push(ItemInstance {
            uid: 302,
            name: "沙弥服".into(),
            detail: 2, // armor -> slot 3
            particular: 0,
            series: 0,
            level: 1,
            req_level: 1,
            req_sex: Some(0), // Male only
            quality: 0,
            price: 50,
            icon: String::new(),
            obj_idx: 22,
            min_dmg: 0,
            max_dmg: 0,
            defense: 10,
            magic: vec![],
        });

        assert_eq!(stats.equip_from_bag(301, &tables, &ItemCatalog::default()), Err("req_sex"));
        assert!(stats.equipped[1].is_none());
        assert!(stats.bag.iter().any(|i| i.uid == 301));

        assert_eq!(stats.equip_from_bag(302, &tables, &ItemCatalog::default()), Ok("沙弥服".to_string()));
        assert!(stats.equipped[3].is_some());
    }

    #[test]
    fn timer_persists_as_rest_frames_and_restores_relative_to_new_clock() {
        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        stats.tasks.insert(3, 6);
        assert_eq!(stats.tasks_with_timer(500), HashMap::from([(3, 6)]));
        stats.timer = Some(RoleTimer { id: 1, interval: 14400, deadline: 15400 });
        let saved = stats.tasks_with_timer(1000);
        assert_eq!(
            saved,
            HashMap::from([(3, 6), (TIMER_TASK_ID_KEY, 1), (TIMER_TASK_REST_KEY, 14400)])
        );
        assert_eq!(stats.tasks_with_timer(15400).get(&TIMER_TASK_REST_KEY), Some(&1));
        assert!(!stats.tasks.contains_key(&TIMER_TASK_ID_KEY));

        let mut loaded = CharacterStats::new_wood(&tables);
        loaded.tasks = saved;
        loaded.restore_timer(90_000);
        assert_eq!(loaded.tasks, HashMap::from([(3, 6)]));
        assert_eq!(loaded.timer, Some(RoleTimer { id: 1, interval: 14400, deadline: 104_400 }));

        let mut empty = CharacterStats::new_wood(&tables);
        empty.tasks = HashMap::from([(TIMER_TASK_ID_KEY, 1), (TIMER_TASK_REST_KEY, 0)]);
        empty.restore_timer(10);
        assert_eq!(empty.timer, None);
        assert!(empty.tasks.is_empty());
    }

    #[test]
    fn potion_over_time_blends_like_life_potion_v() {
        let mut hot = PotionOverTime::default();
        hot.apply(25, 100);
        assert_eq!((hot.rate, hot.remaining), (25, 100));
        assert_eq!(hot.take_chunk(), 25);
        assert_eq!(hot.remaining, 90);
        hot.apply(10, 200);
        assert_eq!((hot.rate, hot.remaining), (21, 200));
        let total: i32 = (0..20).map(|_| hot.take_chunk()).sum();
        assert_eq!(total, 420);
        assert_eq!(hot.remaining, 0);
        assert_eq!(hot.take_chunk(), 0);
        hot.apply(0, 0);
        assert_eq!(hot.remaining, 0);
    }
}
