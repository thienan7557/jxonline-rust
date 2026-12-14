//! NPC template -> animated sprite & starter-village player (`男主角`) appearance.
//!
//! Ordinary NPCs: `NpcS.txt` -> `NpcResType` + `StandFrame` -> `人物类型.txt` ->
//! `普通npc资源.txt` + `普通npc资源信息.txt`.
//! Starter player: `BaseValue.ini` + `HelmRes.txt`/`ArmorRes.txt` + `人物类型.txt` (`男主角`)
//! -> part tables (`头部`, `发型`, `肩膀`, `躯体`, `左手`, `右手`), `主角动作阴影对应表.txt`,
//! and `男主角贴图顺序表.txt`.

use std::collections::HashMap;

use bevy::prelude::*;

use crate::files::Files;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NpcAction {
    Stand,
    Walk,
    Attack,
    Hurt,
    Dead,
}

impl NpcAction {
    pub fn parse(s: &str) -> Self {
        match s {
            "walk" => Self::Walk,
            "attack" => Self::Attack,
            "hurt" => Self::Hurt,
            "dead" => Self::Dead,
            _ => Self::Stand,
        }
    }
}

#[derive(Clone, Debug)]
pub struct NpcStandAnim {
    pub path: String,
    pub dirs: usize,
    pub frame_secs: f32,
}

#[derive(Resource, Default)]
pub struct NpcTables {
    template_res: Vec<String>,
    template_stand_ticks: Vec<u16>,
    folders: HashMap<String, String>,
    actions: HashMap<String, Vec<String>>,
    info: HashMap<String, Vec<String>>,
}

fn is_normal_npc_type(kind: &str) -> bool {
    kind == "普通npc" || kind == "NormalNpc"
}

fn rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .map(|l| l.trim_end_matches('\r').split('\t').map(|c| c.trim().to_string()).collect())
        .collect()
}

fn parse_info_cell(cell: &str) -> (usize, usize, u32) {
    let mut parts = cell.split(',').filter_map(|s| s.trim().parse::<u32>().ok());
    let total = parts.next().unwrap_or(0) as usize;
    let dirs = parts.next().unwrap_or(1) as usize;
    let interval_ms = parts.next().unwrap_or(0);
    (total, dirs.max(1), interval_ms)
}

impl NpcTables {
    pub fn load(files: &Files) -> Self {
        let mut t = Self::default();
        if let Some(npcs) = files.text("settings/NpcS.txt") {
            let r = rows(&npcs);
            if let Some(hdr) = r.first() {
                if let Some(col) = hdr.iter().position(|c| c == "NpcResType") {
                    t.template_res = r.iter().skip(1).map(|row| row.get(col).cloned().unwrap_or_default()).collect();
                }
                if let Some(col) = hdr.iter().position(|c| c == "StandFrame") {
                    t.template_stand_ticks = r
                        .iter()
                        .skip(1)
                        .map(|row| row.get(col).and_then(|s| s.parse().ok()).unwrap_or(0))
                        .collect();
                }
            }
        }
        if let Some(types) = files.text("settings/NpcRes/人物类型.txt") {
            for row in rows(&types).iter().skip(1) {
                if row.len() > 2 && is_normal_npc_type(&row[1]) {
                    t.folders.insert(row[0].clone(), row[2].clone());
                }
            }
        }
        if let Some(res) = files.text("settings/npcres/普通npc资源.txt") {
            for row in rows(&res).into_iter().skip(1) {
                if !row[0].is_empty() {
                    t.actions.insert(row[0].clone(), row);
                }
            }
        }
        if let Some(info) = files.text("settings/npcres/普通npc资源信息.txt") {
            for row in rows(&info).into_iter().skip(1) {
                if !row[0].is_empty() {
                    t.info.insert(row[0].clone(), row);
                }
            }
        }
        info!("npc tables: {} templates, {} sprite sets", t.template_res.len(), t.actions.len());
        t
    }

    pub fn res_type(&self, template: usize) -> Option<&str> {
        self.template_res.get(template).map(|s| s.as_str()).filter(|s| !s.is_empty())
    }

    /// Standing sprite path and animation timing for an ordinary NPC template.
    pub fn stand_anim(&self, template: usize) -> Option<NpcStandAnim> {
        self.action_anim(template, NpcAction::Stand)
    }

    pub fn action_anim(&self, template: usize, action: NpcAction) -> Option<NpcStandAnim> {
        let res_type = self.res_type(template)?;
        let folder = self.folders.get(res_type)?;
        let row = self.actions.get(res_type)?;
        // 普通npc资源.txt columns: 1=战斗站立, 2=普通站立1, 3=普通站立2, 4=战斗行走, 5=普通行走, 8=受伤, 9=死亡, 10=攻击1, 11=攻击2
        let cols: &[usize] = match action {
            NpcAction::Stand => &[2, 1, 3],
            NpcAction::Walk => &[5, 4, 2, 1, 3],
            NpcAction::Attack => &[10, 11, 2, 1],
            NpcAction::Hurt => &[8, 2, 1],
            NpcAction::Dead => &[9, 8, 2],
        };
        let (col, file) = cols
            .iter()
            .copied()
            .filter_map(|i| row.get(i).filter(|f| !f.is_empty()).map(|f| (i, f)))
            .next()?;
        let path = format!("{}\\{}", folder.trim_matches('\\'), file);
        let (total_frames, dirs, interval_ms) = self
            .info
            .get(res_type)
            .and_then(|r| r.get(col))
            .map(|c| parse_info_cell(c))
            .unwrap_or((0, 1, 0));
        let stand_ticks = self.template_stand_ticks.get(template).copied().unwrap_or(0);
        let frame_secs = if interval_ms >= 20 {
            interval_ms as f32 / 1000.0
        } else if stand_ticks > 0 && total_frames > 0 && action == NpcAction::Stand {
            let fpd = (total_frames / dirs.max(1)).max(1);
            (stand_ticks as f32 / 18.0) / fpd as f32
        } else {
            0.09
        };
        Some(NpcStandAnim {
            path,
            dirs: dirs.max(1),
            frame_secs: frame_secs.clamp(0.03, 0.5),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlayerAction {
    Stand,
    Walk,
    Run,
    Sit,
    Jump,
    Attack,
    Magic,
    Hurt,
    Dead,
}

/// Body part slot indices matching `男主角部件列表.txt` (`MAX_BODY_PART_SECT = 4`):
/// 0=头部, 1=发型, 4=肩膀, 5=躯体, 6=左手, 7=右手, 8=左手武器, 9=右手武器.
pub const PLAYER_PARTS: [u8; 8] = [0, 1, 4, 5, 6, 7, 8, 9];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerAppearance {
    pub helm: usize,
    pub armor: usize,
    pub weapon: usize,
}

#[derive(Resource)]
pub struct PlayerRes {
    /// `part_id -> equip_idx -> action_name -> spr_vpath`
    part_tables: HashMap<u8, Vec<HashMap<String, String>>>,
    /// `action_name -> shadow spr_vpath`
    shadows: HashMap<String, String>,
    /// `weapon_res_idx -> PlayerAction -> action_name` from `男主角未骑马关联表.txt`
    weapon_actions: Vec<HashMap<PlayerAction, String>>,
    /// 1-based row -> 0-based part table row index (value - 2), matching `KItemChangeRes.cpp`
    helm_res_tbl: Vec<Option<usize>>,
    armor_res_tbl: Vec<Option<usize>>,
    melee_res_tbl: Vec<Option<usize>>,
    range_res_tbl: Vec<Option<usize>>,
    pub default_helm: usize,
    pub default_armor: usize,
    pub default_weapon: usize,
    female_part_tables: HashMap<u8, Vec<HashMap<String, String>>>,
    female_shadows: HashMap<String, String>,
    female_weapon_actions: Vec<HashMap<PlayerAction, String>>,
    female_sort_order: [Vec<u8>; 8],
    pub has_female: bool,
    /// 8 directions (`Dir1`..`Dir8` from `男主角贴图顺序表.txt` `[DEFAULT]`), back-to-front.
    sort_order: [Vec<u8>; 8],
    pub stand_secs: f32,
    pub walk_secs: f32,
    pub run_secs: f32,
}

impl Default for PlayerRes {
    fn default() -> Self {
        let fallback = vec![1, 4, 9, 7, 5, 6, 8, 0];
        Self {
            part_tables: HashMap::new(),
            shadows: HashMap::new(),
            weapon_actions: Vec::new(),
            helm_res_tbl: Vec::new(),
            armor_res_tbl: Vec::new(),
            melee_res_tbl: Vec::new(),
            range_res_tbl: Vec::new(),
            default_helm: 18,
            default_armor: 18,
            default_weapon: 0,
            female_part_tables: HashMap::new(),
            female_shadows: HashMap::new(),
            female_weapon_actions: Vec::new(),
            female_sort_order: std::array::from_fn(|_| fallback.clone()),
            has_female: false,
            sort_order: std::array::from_fn(|_| fallback.clone()),
            stand_secs: 25.0 / 18.0,
            walk_secs: 12.0 / 18.0,
            run_secs: 14.0 / 18.0,
        }
    }
}

fn load_change_res_table(files: &Files, vpath: &str) -> Vec<Option<usize>> {
    let Some(text) = files.text(vpath) else {
        return Vec::new();
    };
    text.lines()
        .map(|line| {
            line.trim_end_matches('\r')
                .split('\t')
                .nth(1)
                .and_then(|s| s.trim().parse::<isize>().ok())
                .map(|v| (v - 2).max(0) as usize)
        })
        .collect()
}

fn lookup_change_res(tbl: &[Option<usize>], row_1based: usize, fallback: usize) -> usize {
    if row_1based == 0 {
        return fallback;
    }
    tbl.get(row_1based - 1).copied().flatten().unwrap_or(fallback)
}

fn parse_sort_dirs(text: &str) -> Option<[Vec<u8>; 8]> {
    let mut in_default = false;
    let mut dirs: [Option<Vec<u8>>; 8] = Default::default();
    for line in text.lines() {
        let line = line.trim();
        if let Some(sec) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            in_default = sec.eq_ignore_ascii_case("DEFAULT");
            continue;
        }
        if !in_default {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        let k = k.trim();
        if let Some(num) = k.strip_prefix("Dir").and_then(|n| n.parse::<usize>().ok()) {
            if (1..=8).contains(&num) {
                let order: Vec<u8> = v
                    .split(',')
                    .filter_map(|s| s.trim().parse::<i32>().ok())
                    .filter(|&id| id >= 0 && id < 16)
                    .map(|id| id as u8)
                    .collect();
                if !order.is_empty() {
                    dirs[num - 1] = Some(order);
                }
            }
        }
    }
    let fallback = vec![1, 4, 9, 7, 5, 6, 8, 0];
    Some(std::array::from_fn(|i| dirs[i].clone().unwrap_or_else(|| fallback.clone())))
}

#[derive(Clone)]
struct SexTables {
    part_tables: HashMap<u8, Vec<HashMap<String, String>>>,
    shadows: HashMap<String, String>,
    weapon_actions: Vec<HashMap<PlayerAction, String>>,
    sort_order: [Vec<u8>; 8],
    sprite_count: usize,
}

fn load_sex_tables(
    files: &Files,
    types_hdr: &[String],
    row: &[String],
    row_name: &str,
) -> SexTables {
    let res_path = row
        .get(2)
        .map(|s| s.trim_matches('\\'))
        .unwrap_or("spr\\npcres\\man");

    let mut sort_order: [Vec<u8>; 8] = std::array::from_fn(|_| vec![1, 4, 9, 7, 5, 6, 8, 0]);
    if let Some(sort_col) = types_hdr.iter().position(|h| h == "动作贴图顺序表") {
        if let Some(sort_file) = row.get(sort_col).filter(|s| !s.is_empty()) {
            if let Some(sort_txt) = files.text(&format!("settings/npcres/{sort_file}")) {
                if let Some(parsed) = parse_sort_dirs(&sort_txt) {
                    sort_order = parsed;
                }
            }
        }
    }

    let mut weapon_actions: Vec<HashMap<PlayerAction, String>> = Vec::new();
    if let Some(rel_col) = types_hdr.iter().position(|h| h == "武器行为关联表1") {
        if let Some(rel_file) = row.get(rel_col).filter(|s| !s.is_empty()) {
            if let Some(rel_txt) = files.text(&format!("settings/npcres/{rel_file}")) {
                let rel_rows = rows(&rel_txt);
                if let Some(hdr) = rel_rows.first() {
                    let col_of = |name: &str| hdr.iter().position(|h| h == name);
                    let c_stand_fight = col_of("战斗站立");
                    let c_stand_norm = col_of("普通站立2").or_else(|| col_of("普通站立1"));
                    let c_walk = col_of("普通行走").or_else(|| col_of("战斗行走"));
                    let c_run = col_of("普通跑步").or_else(|| col_of("战斗跑步"));
                    let c_sit = col_of("打坐");
                    let c_jump = col_of("跳跃");
                    let c_attack = col_of("攻击1");
                    let c_magic = col_of("魔法");
                    let c_hurt = col_of("受伤");
                    let c_dead = col_of("死亡");
                    for (w_idx, rel_row) in rel_rows.iter().skip(1).enumerate() {
                        let mut map = HashMap::new();
                        let get_cell = |c: Option<usize>| {
                            c.and_then(|i| rel_row.get(i))
                                .map(|s| s.trim())
                                .filter(|s| !s.is_empty())
                                .map(String::from)
                        };
                        let stand_col = if w_idx == 0 { c_stand_norm } else { c_stand_fight.or(c_stand_norm) };
                        if let Some(v) = get_cell(stand_col) { map.insert(PlayerAction::Stand, v); }
                        if let Some(v) = get_cell(c_walk) { map.insert(PlayerAction::Walk, v); }
                        if let Some(v) = get_cell(c_run) { map.insert(PlayerAction::Run, v); }
                        if let Some(v) = get_cell(c_sit) { map.insert(PlayerAction::Sit, v); }
                        if let Some(v) = get_cell(c_jump) { map.insert(PlayerAction::Jump, v); }
                        if let Some(v) = get_cell(c_attack) { map.insert(PlayerAction::Attack, v); }
                        if let Some(v) = get_cell(c_magic) { map.insert(PlayerAction::Magic, v); }
                        if let Some(v) = get_cell(c_hurt) { map.insert(PlayerAction::Hurt, v); }
                        if let Some(v) = get_cell(c_dead) { map.insert(PlayerAction::Dead, v); }
                        weapon_actions.push(map);
                    }
                }
            }
        }
    }

    let part_names = [
        (0u8, "头部"),
        (1u8, "发型"),
        (4u8, "肩膀"),
        (5u8, "躯体"),
        (6u8, "左手"),
        (7u8, "右手"),
        (8u8, "左手武器"),
        (9u8, "右手武器"),
    ];

    let mut part_tables: HashMap<u8, Vec<HashMap<String, String>>> = HashMap::new();
    let mut total_sprites = 0usize;
    for (part_id, col_name) in part_names {
        let Some(col) = types_hdr.iter().position(|h| h == col_name) else { continue };
        let Some(tbl_file) = row.get(col).filter(|s| !s.is_empty()) else { continue };
        let Some(tbl_txt) = files.text(&format!("settings/npcres/{tbl_file}")) else { continue };
        let tbl = rows(&tbl_txt);
        let Some(hdr) = tbl.first() else { continue };
        let mut equip_rows = Vec::with_capacity(tbl.len().saturating_sub(1));
        for tbl_row in tbl.iter().skip(1) {
            let mut act_map = HashMap::new();
            for (act_col, act_name) in hdr.iter().enumerate().skip(1) {
                if act_name.is_empty() {
                    continue;
                }
                let Some(spr_name) = tbl_row.get(act_col).filter(|s| !s.is_empty()) else { continue };
                let vpath = format!("{res_path}\\{spr_name}");
                if files.find(&vpath).is_some() {
                    act_map.insert(act_name.clone(), vpath);
                    total_sprites += 1;
                }
            }
            equip_rows.push(act_map);
        }
        part_tables.insert(part_id, equip_rows);
    }

    let mut shadows: HashMap<String, String> = HashMap::new();
    if let Some(sh_txt) = files.text("settings/npcres/主角动作阴影对应表.txt") {
        let sh_rows = rows(&sh_txt);
        if let (Some(hdr), Some(sh_row)) = (
            sh_rows.first(),
            sh_rows.iter().skip(1).find(|r| r.first().map(|s| s.as_str()) == Some(row_name)),
        ) {
            for (col, act_name) in hdr.iter().enumerate().skip(1) {
                if act_name.is_empty() {
                    continue;
                }
                let Some(spr_name) = sh_row.get(col).filter(|s| !s.is_empty()) else { continue };
                let vpath = format!("{res_path}\\{spr_name}");
                if files.find(&vpath).is_some() {
                    shadows.insert(act_name.clone(), vpath);
                }
            }
        }
    }

    SexTables {
        part_tables,
        shadows,
        weapon_actions,
        sort_order,
        sprite_count: total_sprites,
    }
}

impl PlayerRes {
    pub fn load(files: &Files) -> Self {
        let mut out = Self::default();

        if let Some(bv) = files.text("settings/npc/player/BaseValue.ini") {
            let sections = crate::ui::parse_ini(&bv);
            if let Some(male) = sections.iter().find(|s| s.name.eq_ignore_ascii_case("Male")) {
                out.stand_secs = male.num("StandFrame").unwrap_or(25.0).max(1.0) / 18.0;
                out.walk_secs = male.num("WalkFrame").unwrap_or(12.0).max(1.0) / 18.0;
                out.run_secs = male.num("RunFrame").unwrap_or(14.0).max(1.0) / 18.0;
            }
        }

        out.helm_res_tbl = load_change_res_table(files, "settings/item/HelmRes.txt");
        out.armor_res_tbl = load_change_res_table(files, "settings/item/ArmorRes.txt");
        out.melee_res_tbl = load_change_res_table(files, "settings/item/MeleeRes.txt");
        out.range_res_tbl = load_change_res_table(files, "settings/item/RangeRes.txt");
        out.default_helm = lookup_change_res(&out.helm_res_tbl, 2, 18);
        out.default_armor = lookup_change_res(&out.armor_res_tbl, 2, 18);
        out.default_weapon = lookup_change_res(&out.melee_res_tbl, 2, 0);

        let Some(types_txt) = files.text("settings/NpcRes/人物类型.txt") else {
            return out;
        };
        let types_rows = rows(&types_txt);
        let Some(types_hdr) = types_rows.first() else {
            return out;
        };
        let Some(man_row) = types_rows.iter().skip(1).find(|r| r.first().map(|s| s.as_str()) == Some("男主角")) else {
            return out;
        };
        let male = load_sex_tables(files, types_hdr, man_row, "男主角");
        out.sort_order = male.sort_order;
        out.weapon_actions = male.weapon_actions;
        out.part_tables = male.part_tables;
        out.shadows = male.shadows;
        let total_sprites = male.sprite_count;
        let mut female_sprites = 0usize;
        if let Some(woman_row) = types_rows
            .iter()
            .skip(1)
            .find(|r| r.first().map(|s| s.as_str()) == Some("女主角"))
        {
            let female = load_sex_tables(files, types_hdr, woman_row, "女主角");
            female_sprites = female.sprite_count;
            out.has_female = !female.part_tables.is_empty();
            if !out.has_female {
                warn!("female player row present but no female part tables loaded");
            }
            out.female_part_tables = female.part_tables;
            out.female_shadows = female.shadows;
            out.female_weapon_actions = female.weapon_actions;
            out.female_sort_order = female.sort_order;
        }

        info!(
            "player res loaded: {} part sprites, {} female part sprites, {} shadows, {} weapon action sets",
            total_sprites,
            female_sprites,
            out.shadows.len(),
            out.weapon_actions.len()
        );
        out
    }

    pub fn default_appearance(&self) -> PlayerAppearance {
        PlayerAppearance {
            helm: self.default_helm,
            armor: self.default_armor,
            weapon: self.default_weapon,
        }
    }

    /// Mirrors `KItemChangeRes::GetHelmRes(nParti, nLevel)`.
    pub fn helm_res(&self, particular: u8, level: i32) -> usize {
        if level <= 0 {
            return self.default_helm;
        }
        let row = particular as usize * 10 + level as usize + 2;
        lookup_change_res(&self.helm_res_tbl, row, self.default_helm)
    }

    /// Mirrors `KItemChangeRes::GetArmorRes(nParti, nLevel)`.
    pub fn armor_res(&self, particular: u8, level: i32) -> usize {
        if level <= 0 {
            return self.default_armor;
        }
        let row = particular as usize * 10 + level as usize + 2;
        lookup_change_res(&self.armor_res_tbl, row, self.default_armor)
    }

    /// Mirrors `KItemChangeRes::GetWeaponRes(nDetail, nParti, nLevel)`.
    pub fn weapon_res(&self, detail: u8, particular: u8, level: i32) -> usize {
        if level <= 0 {
            return self.default_weapon;
        }
        let row = particular as usize * 10 + level as usize + 2;
        match detail {
            0 => lookup_change_res(&self.melee_res_tbl, row, self.default_weapon),
            1 => lookup_change_res(&self.range_res_tbl, row.saturating_sub(1), self.default_weapon),
            _ => self.default_weapon,
        }
    }

    pub fn appearance_from_equipped(
        &self,
        helm: Option<(u8, i32)>,
        armor: Option<(u8, i32)>,
        weapon: Option<(u8, u8, i32)>,
    ) -> PlayerAppearance {
        PlayerAppearance {
            helm: helm.map(|(p, lv)| self.helm_res(p, lv)).unwrap_or(self.default_helm),
            armor: armor.map(|(p, lv)| self.armor_res(p, lv)).unwrap_or(self.default_armor),
            weapon: weapon
                .map(|(d, p, lv)| self.weapon_res(d, p, lv))
                .unwrap_or(self.default_weapon),
        }
    }

    fn action_name_in(
        actions: &[HashMap<PlayerAction, String>],
        weapon: usize,
        action: PlayerAction,
    ) -> &str {
        if let Some(name) = actions.get(weapon).and_then(|m| m.get(&action)) {
            return name.as_str();
        }
        match action {
            PlayerAction::Stand => "空手站立1",
            PlayerAction::Walk => "空手走路",
            PlayerAction::Run => "空手跑步",
            PlayerAction::Sit => "打坐",
            PlayerAction::Jump => "跳跃",
            PlayerAction::Attack => "空手攻击",
            PlayerAction::Magic => "暗器投掷",
            PlayerAction::Hurt => "空手受伤",
            PlayerAction::Dead => "空手死亡",
        }
    }

    fn fallback_action(action: PlayerAction) -> Option<PlayerAction> {
        match action {
            PlayerAction::Jump => Some(PlayerAction::Run),
            PlayerAction::Sit
            | PlayerAction::Attack
            | PlayerAction::Magic
            | PlayerAction::Hurt
            | PlayerAction::Dead => Some(PlayerAction::Stand),
            _ => None,
        }
    }

    fn lookup_part_in<'a>(
        tables: &'a HashMap<u8, Vec<HashMap<String, String>>>,
        part_id: u8,
        equip_idx: usize,
        action_name: &str,
    ) -> Option<&'a str> {
        tables
            .get(&part_id)?
            .get(equip_idx)?
            .get(action_name)
            .map(String::as_str)
    }

    #[cfg(test)]
    pub fn part_path(&self, action: PlayerAction, part_id: u8, app: PlayerAppearance) -> Option<&str> {
        self.part_path_for(0, action, part_id, app)
    }

    pub fn part_path_for(
        &self,
        sex: i32,
        action: PlayerAction,
        part_id: u8,
        app: PlayerAppearance,
    ) -> Option<&str> {
        let (tables, actions) = if sex == 1 && self.has_female {
            (&self.female_part_tables, &self.female_weapon_actions)
        } else {
            (&self.part_tables, &self.weapon_actions)
        };
        let (equip_idx, default_idx, allow_default_fallback) = match part_id {
            0 | 1 => (app.helm, self.default_helm, true),
            4 => (app.armor, self.default_armor, false),
            5 | 6 | 7 => (app.armor, self.default_armor, true),
            8 | 9 => (app.weapon, self.default_weapon, false),
            _ => return None,
        };

        let primary = Self::action_name_in(actions, app.weapon, action);
        if let Some(p) = Self::lookup_part_in(tables, part_id, equip_idx, primary) {
            return Some(p);
        }
        if let Some(fb_act) = Self::fallback_action(action) {
            let fb_name = Self::action_name_in(actions, app.weapon, fb_act);
            if let Some(p) = Self::lookup_part_in(tables, part_id, equip_idx, fb_name) {
                return Some(p);
            }
        }
        if app.weapon != 0 && part_id < 8 {
            let unarmed = Self::action_name_in(actions, 0, action);
            if let Some(p) = Self::lookup_part_in(tables, part_id, equip_idx, unarmed) {
                return Some(p);
            }
            if let Some(fb_act) = Self::fallback_action(action) {
                let unarmed_fb = Self::action_name_in(actions, 0, fb_act);
                if let Some(p) = Self::lookup_part_in(tables, part_id, equip_idx, unarmed_fb) {
                    return Some(p);
                }
            }
        }
        if allow_default_fallback && equip_idx != default_idx {
            if let Some(p) = Self::lookup_part_in(tables, part_id, default_idx, primary) {
                return Some(p);
            }
            let unarmed = Self::action_name_in(actions, 0, action);
            if let Some(p) = Self::lookup_part_in(tables, part_id, default_idx, unarmed) {
                return Some(p);
            }
            if let Some(fb_act) = Self::fallback_action(action) {
                let unarmed_fb = Self::action_name_in(actions, 0, fb_act);
                if let Some(p) = Self::lookup_part_in(tables, part_id, default_idx, unarmed_fb) {
                    return Some(p);
                }
            }
        }
        None
    }

    #[cfg(test)]
    pub fn shadow_path(&self, action: PlayerAction, weapon: usize) -> Option<&str> {
        self.shadow_path_for(0, action, weapon)
    }

    pub fn shadow_path_for(
        &self,
        sex: i32,
        action: PlayerAction,
        weapon: usize,
    ) -> Option<&str> {
        let (shadows, actions) = if sex == 1 && self.has_female {
            (&self.female_shadows, &self.female_weapon_actions)
        } else {
            (&self.shadows, &self.weapon_actions)
        };
        let primary = Self::action_name_in(actions, weapon, action);
        if let Some(p) = shadows.get(primary) {
            return Some(p.as_str());
        }
        if let Some(fb_act) = Self::fallback_action(action) {
            let fb_name = Self::action_name_in(actions, weapon, fb_act);
            if let Some(p) = shadows.get(fb_name) {
                return Some(p.as_str());
            }
        }
        let unarmed = Self::action_name_in(actions, 0, action);
        shadows
            .get(unarmed)
            .or_else(|| shadows.get("空手站立1"))
            .map(String::as_str)
    }

    pub fn cycle_secs(&self, action: PlayerAction) -> f32 {
        match action {
            PlayerAction::Stand => self.stand_secs,
            PlayerAction::Walk => self.walk_secs,
            PlayerAction::Run => self.run_secs,
            PlayerAction::Sit => 15.0 / 18.0,
            PlayerAction::Jump => 14.0 / 18.0,
            PlayerAction::Attack | PlayerAction::Magic => 12.0 / 18.0,
            PlayerAction::Hurt => 10.0 / 18.0,
            PlayerAction::Dead => 14.0 / 18.0,
        }
    }

    #[cfg(test)]
    pub fn layer_rank(&self, dir8: usize, part_id: u8) -> usize {
        self.layer_rank_for(0, dir8, part_id)
    }

    pub fn layer_rank_for(&self, sex: i32, dir8: usize, part_id: u8) -> usize {
        let sort_order = if sex == 1 && self.has_female {
            &self.female_sort_order
        } else {
            &self.sort_order
        };
        let order = &sort_order[dir8 % 8];
        order.iter().position(|&id| id == part_id).unwrap_or(order.len())
    }
}

/// Map screen-space movement vector `(vx, vy_screen)` (down positive) to 8 directions:
/// 0=S, 1=SW, 2=W, 3=NW, 4=N, 5=NE, 6=E, 7=SE.
pub fn dir8_from_screen(vx: f32, vy_screen: f32) -> usize {
    let angle = (-vx).atan2(vy_screen).rem_euclid(std::f32::consts::TAU);
    ((angle / std::f32::consts::TAU) * 8.0).round() as usize % 8
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn dir8_maps_all_compass_directions() {
        assert_eq!(dir8_from_screen(0.0, 1.0), 0);   // S
        assert_eq!(dir8_from_screen(-1.0, 1.0), 1);  // SW
        assert_eq!(dir8_from_screen(-1.0, 0.0), 2);  // W
        assert_eq!(dir8_from_screen(-1.0, -1.0), 3); // NW
        assert_eq!(dir8_from_screen(0.0, -1.0), 4);  // N
        assert_eq!(dir8_from_screen(1.0, -1.0), 5);  // NE
        assert_eq!(dir8_from_screen(1.0, 0.0), 6);   // E
        assert_eq!(dir8_from_screen(1.0, 1.0), 7);   // SE
    }

    #[test]
    fn loads_novice_player_and_baling_npcs_from_client_tree() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return;
        }
        let files = Files::scan(&root);
        let player = PlayerRes::load(&files);
        let novice = player.default_appearance();
        for action in [PlayerAction::Stand, PlayerAction::Walk, PlayerAction::Run, PlayerAction::Sit] {
            assert!(player.shadow_path(action, novice.weapon).is_some(), "missing shadow for {action:?}");
            for part_id in [0u8, 1, 5, 6, 7] {
                assert!(
                    player.part_path(action, part_id, novice).is_some(),
                    "missing part {part_id} for {action:?}"
                );
            }
            assert!(player.part_path(action, 4, novice).is_none(), "novice tunic has no shoulder sprite");
        }
        // Equipping helm (particular=0, lv=1), armor (particular=0, lv=1), and melee sword (detail=0, particular=0, lv=1)
        // changes body/head sprites away from novice and adds right-hand weapon sprite.
        let armed = player.appearance_from_equipped(Some((0, 1)), Some((0, 1)), Some((0, 0, 1)));
        assert_ne!(armed.helm, novice.helm);
        assert_ne!(armed.armor, novice.armor);
        assert_ne!(armed.weapon, novice.weapon);
        assert_ne!(
            player.part_path(PlayerAction::Stand, 5, armed),
            player.part_path(PlayerAction::Stand, 5, novice)
        );
        assert_ne!(
            player.part_path(PlayerAction::Stand, 0, armed),
            player.part_path(PlayerAction::Stand, 0, novice)
        );
        assert!(
            player.part_path(PlayerAction::Stand, 9, armed).is_some(),
            "equipped sword should resolve right-hand weapon sprite"
        );
        // Facing south (Dir1): hair (1) draws before head (0)
        assert!(player.layer_rank(0, 1) < player.layer_rank(0, 0));
        // Dir5 (index 4): left hand (6) draws before right hand (7)
        assert!(player.layer_rank(4, 6) < player.layer_rank(4, 7));

        assert!(player.has_female, "female player tables should load from client tree");
        for part_id in [0u8, 5, 6, 7] {
            let p = player
                .part_path_for(1, PlayerAction::Stand, part_id, novice)
                .unwrap_or_else(|| panic!("missing female part {part_id}"));
            assert!(p.contains("woman"), "{p}");
            assert!(files.spr(p).is_some(), "female part sprite not in files: {p}");
        }
        assert!(player.shadow_path_for(1, PlayerAction::Stand, novice.weapon).is_some());
        assert!(player.layer_rank_for(1, 0, 1) <= 16);

        let npcs = NpcTables::load(&files);
        let smith = npcs.stand_anim(198).expect("blacksmith template 198");
        assert_eq!(smith.dirs, 1);
        let child = npcs.stand_anim(360).expect("child template 360");
        assert_eq!(child.dirs, 8);
    }

    #[test]
    fn normal_npc_type_accepts_old_and_new_labels() {
        assert!(is_normal_npc_type("普通npc"));
        assert!(is_normal_npc_type("NormalNpc"));
        assert!(!is_normal_npc_type("特殊npc"));
        assert!(!is_normal_npc_type("SpecialNpc"));
        assert!(!is_normal_npc_type(""));
    }
}
