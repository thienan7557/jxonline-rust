//! Client character stats, skill metadata, original movement math, and modern Wuxia UI (`bevy::ui`).

use std::collections::HashMap;

use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::dialog_ui::DialogState;
use crate::files::{frame_image, full_frame_image, Files};
use crate::Form;
use crate::Player;

pub const GAME_FPS: f32 = 18.0;

pub const BG_PANEL: Color = Color::srgba(0.075, 0.068, 0.060, 0.94);
pub const BG_CARD: Color = Color::srgba(0.125, 0.110, 0.092, 0.96);
const BG_TRACK: Color = Color::srgb_u8(20, 17, 14);
pub const BG_BTN: Color = Color::srgb_u8(48, 40, 31);
pub const BG_BTN_HOVER: Color = Color::srgb_u8(76, 62, 45);
pub const BG_BTN_PRESS: Color = Color::srgb_u8(32, 26, 20);
const BG_BTN_DIS: Color = Color::srgb_u8(34, 32, 30);
const BG_BTN_GOLD: Color = Color::srgb_u8(126, 92, 34);
const BG_BTN_GOLD_HI: Color = Color::srgb_u8(162, 120, 44);
const BG_RUN_ON: Color = Color::srgb_u8(30, 96, 55);
const BG_RUN_ON_HI: Color = Color::srgb_u8(42, 126, 72);
const BG_WALK_OFF: Color = Color::srgb_u8(44, 50, 62);
const BG_WALK_OFF_HI: Color = Color::srgb_u8(60, 68, 84);
pub const BG_CLOSE: Color = Color::srgb_u8(94, 36, 34);
pub const BG_CLOSE_HI: Color = Color::srgb_u8(138, 48, 44);

pub const BORDER_GOLD: Color = Color::srgb_u8(186, 149, 86);
pub const BORDER_GOLD_HI: Color = Color::srgb_u8(244, 210, 126);
pub const BORDER_DIM: Color = Color::srgb_u8(88, 74, 54);
const BORDER_RUN: Color = Color::srgb_u8(116, 224, 142);

pub const TEXT_MAIN: Color = Color::srgb_u8(244, 235, 218);
pub const TEXT_MUTED: Color = Color::srgb_u8(182, 166, 140);
pub const TEXT_GOLD: Color = Color::srgb_u8(248, 216, 120);
pub const TEXT_JADE: Color = Color::srgb_u8(128, 228, 142);
pub const TEXT_RED: Color = Color::srgb_u8(240, 96, 88);

const BAR_HP: Color = Color::srgb_u8(212, 48, 48);

/// Compute scene-space displacement for one frame (`BaseValue.ini` speed @ 18 FPS).
/// In JX Online, `ServeMove` steps `speed` units per tick in scene space `(MpsX, MpsY)`;
/// screen projection halves Y (`screen_y = scene_y / 2`).
pub fn scene_step(scene_dir: Vec2, speed_per_tick: i32, dt: f32) -> Vec2 {
    if scene_dir.length_squared() <= f32::EPSILON || speed_per_tick <= 0 || dt <= 0.0 {
        return Vec2::ZERO;
    }
    scene_dir.normalize() * (speed_per_tick as f32 * GAME_FPS * dt)
}

#[derive(Clone, Debug)]
pub struct SkillMeta {
    pub name: String,
    pub icon: String,
}

#[derive(Resource, Default)]
pub struct SkillCatalog(pub HashMap<u16, SkillMeta>);

impl SkillCatalog {
    pub fn load(files: &Files) -> Self {
        let mut map = HashMap::new();
        let Some(txt) = files.text("settings/Skills.txt") else {
            warn!("missing settings/Skills.txt");
            return Self(map);
        };
        let mut lines = txt.lines();
        let Some(hdr_line) = lines.next() else {
            return Self(map);
        };
        let hdr: Vec<&str> = hdr_line.trim_end_matches('\r').split('\t').map(str::trim).collect();
        let col = |name: &str| hdr.iter().position(|h| h.eq_ignore_ascii_case(name));
        let (Some(c_name), Some(c_id), Some(c_icon)) = (col("SkillName"), col("SkillId"), col("SkillIcon")) else {
            return Self(map);
        };
        for line in lines {
            let cells: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
            let Ok(id) = cells.get(c_id).map(|s| s.trim()).unwrap_or("").parse::<u16>() else {
                continue;
            };
            let name = cells.get(c_name).map(|s| s.trim()).unwrap_or("").to_string();
            let icon = cells.get(c_icon).map(|s| s.trim()).unwrap_or("").to_string();
            map.insert(id, SkillMeta { name, icon });
        }
        info!("loaded {} client skill definitions", map.len());
        Self(map)
    }
}

#[derive(Clone, Debug)]
pub struct SkillEntry {
    pub id: u16,
    pub level: i32,
    pub max_level: i32,
    pub req_level: i32,
}

#[derive(Resource)]
pub struct PlayerStats {
    pub series: u8,
    pub level: i32,
    pub exp: i32,
    pub next_exp: i32,
    pub hp: i32,
    pub hp_max: i32,
    pub mp: i32,
    pub mp_max: i32,
    pub sp: i32,
    pub sp_max: i32,
    pub sp_smooth: f32,
    pub strength: i32,
    pub dexterity: i32,
    pub vitality: i32,
    pub energy: i32,
    pub attr_pts: i32,
    pub skill_pts: i32,
    pub walk_speed: i32,
    pub run_speed: i32,
    pub dmg: i32,
    pub dmg_max: i32,
    pub ar: i32,
    pub def: i32,
    pub rphy: i32,
    pub rcold: i32,
    pub rlight: i32,
    pub rfire: i32,
    pub rpois: i32,
    pub server_run: bool,
    pub server_sit: bool,
    pub fight_state: i32,
    pub sex: i32,
    pub synced: bool,
    pub faction: String,
    pub cash: i32,
    pub active_skill: u16,
    pub skills: Vec<SkillEntry>,
    pub task33: i32,
    pub task28: i32,
    pub task29: i32,
    pub task30: i32,
}

impl Default for PlayerStats {
    fn default() -> Self {
        Self {
            series: 1,
            level: 1,
            exp: 0,
            next_exp: 100,
            hp: 41,
            hp_max: 41,
            mp: 38,
            mp_max: 38,
            sp: 100,
            sp_max: 100,
            sp_smooth: 100.0,
            strength: 20,
            dexterity: 35,
            vitality: 20,
            energy: 25,
            attr_pts: 0,
            skill_pts: 0,
            walk_speed: 5,
            run_speed: 10,
            dmg: 5,
            dmg_max: 5,
            ar: 112,
            def: 8,
            rphy: -15,
            rcold: 0,
            rlight: 25,
            rfire: 0,
            rpois: 0,
            server_run: true,
            server_sit: false,
            fight_state: 0,
            sex: 0,
            synced: false,
            faction: String::new(),
            cash: 0,
            active_skill: 53,
            skills: Vec::new(),
            task33: 0,
            task28: 0,
            task29: 0,
            task30: 0,
        }
    }
}

impl PlayerStats {
    /// Parse `stat k=v ...` from server. Returns `true` if the player leveled up after initial sync.
    pub fn apply_stat_line(&mut self, line: &str) -> bool {
        let prev_level = self.level;
        let was_synced = self.synced;
        for token in line.split_whitespace().skip(1) {
            let Some((k, v)) = token.split_once('=') else { continue };
            if k == "faction" {
                self.faction = if v == "none" || v.is_empty() {
                    String::new()
                } else {
                    v.replace('_', " ")
                };
                continue;
            }
            let Ok(val) = v.parse::<i32>() else { continue };
            match k {
                "series" => self.series = val.clamp(0, 4) as u8,
                "level" => self.level = val.max(1),
                "exp" => self.exp = val.max(0),
                "next" => self.next_exp = val.max(1),
                "hp" => self.hp = val.max(0),
                "hpmax" => self.hp_max = val.max(1),
                "mp" => self.mp = val.max(0),
                "mpmax" => self.mp_max = val.max(1),
                "sp" => {
                    if !was_synced
                        || val == 0
                        || val == self.sp_max
                        || (self.sp_smooth - val as f32).abs() > 4.0
                    {
                        self.sp_smooth = val.max(0) as f32;
                    }
                    self.sp = val.max(0);
                }
                "spmax" => self.sp_max = val.max(1),
                "str" => self.strength = val,
                "dex" => self.dexterity = val,
                "vit" => self.vitality = val,
                "eng" => self.energy = val,
                "attr" => self.attr_pts = val.max(0),
                "spoint" => self.skill_pts = val.max(0),
                "ws" => self.walk_speed = val.max(1),
                "rs" => self.run_speed = val.max(1),
                "dmg" => {
                    self.dmg = val;
                    self.dmg_max = val;
                }
                "dmgmax" => self.dmg_max = val.max(self.dmg),
                "ar" => self.ar = val,
                "def" => self.def = val,
                "rphy" => self.rphy = val,
                "rcold" => self.rcold = val,
                "rlight" => self.rlight = val,
                "rfire" => self.rfire = val,
                "rpois" => self.rpois = val,
                "run" => self.server_run = val != 0,
                "sit" => self.server_sit = val != 0,
                "fight" => self.fight_state = val,
                "sex" => self.sex = val,
                "cash" => self.cash = val.max(0),
                "task33" => self.task33 = val.max(0),
                "t28" => self.task28 = val.max(0),
                "t29" => self.task29 = val.max(0),
                "t30" => self.task30 = val.max(0),
                _ => {}
            }
        }
        self.synced = true;
        was_synced && self.level > prev_level
    }

    pub fn series_name(&self) -> &'static str {
        match self.series {
            0 => "Kim",
            1 => "Mộc",
            2 => "Thủy",
            3 => "Hỏa",
            4 => "Thổ",
            _ => "Vô",
        }
    }

    pub fn title_name(&self) -> &str {
        if !self.faction.is_empty() {
            return match self.faction.as_str() {
                "唐门" => "Đường Môn",
                "天王帮" => "Thiên Vương Bang",
                "少林派" => "Thiếu Lâm",
                "五毒教" => "Ngũ Độc",
                "峨嵋派" => "Nga Mi",
                "翠烟门" => "Thúy Yên",
                "丐帮" => "Cái Bang",
                "天忍教" => "Thiên Nhẫn",
                "武当派" => "Võ Đang",
                "昆仑派" => "Côn Lôn",
                other => other,
            };
        }
        match self.series {
            0 => "Tân thủ hệ Kim",
            1 => "Tân thủ hệ Mộc",
            2 => "Tân thủ hệ Thủy",
            3 => "Tân thủ hệ Hỏa",
            4 => "Tân thủ hệ Thổ",
            _ => "Tân thủ giang hồ",
        }
    }
}

#[derive(Clone, Debug)]
pub struct TargetInfo {
    pub name: String,
    pub level: i16,
    pub hp: i32,
    pub hp_max: i32,
}

#[derive(Resource, Default)]
pub struct InGameUiState {
    pub status_open: bool,
    pub skills_open: bool,
    pub skills_page: usize,
    pub inventory_open: bool,
    pub quest_open: bool,
    pub quest_tab: usize,
    pub quest_scroll: usize,
    pub pointer_over_ui: bool,
    pub target: Option<TargetInfo>,
    pub map_name: String,
    pub player_coords: (i32, i32),
}

#[derive(Resource, Default)]
pub struct HudActions {
    pub toggle_run: bool,
    pub toggle_sit: bool,
    pub trigger_jump: bool,
    pub add_stat: Option<&'static str>,
    pub add_skill: Option<u16>,
    pub add_exp: Option<i32>,
    pub vol_delta: f32,
    pub toggle_mute: bool,
}

#[derive(Component)]
pub struct UiBlocker;

#[derive(Component)]
pub struct TargetPanel;

#[derive(Component)]
pub struct StatusPanel;

#[derive(Component)]
pub struct SkillsPanel;

#[derive(Component)]
pub struct QuestPanel;

#[derive(Component)]
pub struct QuestLine(pub usize);

#[derive(Component)]
pub struct QuestEditBtn;

#[derive(Component)]
pub struct QuestEditLabel;

#[derive(Component)]
pub struct QuestEditorText;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PanelKind {
    Always,
    Status,
    Skills,
    Quest,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HudBtnAction {
    SelectSkillSlot(usize),
    ToggleRun,
    ToggleSit,
    ToggleStatus,
    ToggleInventory,
    ToggleSkills,
    ToggleQuest,
    CloseStatus,
    CloseSkills,
    CloseQuest,
    SkillsPrevPage,
    SkillsNextPage,
    QuestTab(usize),
    EditQuestNotes,
    AddStat(&'static str),
    SkillRowAction(usize),
}

#[derive(Component)]
pub struct HudBtn {
    pub panel: PanelKind,
    pub action: HudBtnAction,
    pub disabled: bool,
    pub active: bool,
    pub highlight: bool,
    pub was_hot: bool,
}

impl HudBtn {
    fn new(panel: PanelKind, action: HudBtnAction) -> Self {
        Self {
            panel,
            action,
            disabled: false,
            active: false,
            highlight: false,
            was_hot: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BarKind {
    Life,
    Mana,
    Stamina,
    Exp,
    TargetLife,
}

#[derive(Component)]
pub struct BarFill {
    pub kind: BarKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HudTextKind {
    Level,
    HpText,
    MpText,
    SpText,
    ExpText,
    TargetTitle,
    TargetHp,
    Slot2Fallback,
    Slot3Fallback,
}

#[derive(Component)]
pub struct HudTextTag(pub HudTextKind);

#[derive(Component)]
pub struct HotbarSlotIcon(pub usize);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StatusField {
    SummaryTop,
    SummaryBot,
    AttrPts,
    Strength,
    Dexterity,
    Vitality,
    Energy,
    CombatLine,
    ResistLine,
}

#[derive(Component)]
pub struct StatusTextTag(pub StatusField);

#[derive(Component)]
pub struct SkillRow(pub usize);

#[derive(Component)]
pub struct SkillRowIcon(pub usize);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SkillPanelField {
    Points,
    DetailTitle,
    DetailSub,
    PageLabel,
}

pub const SKILLS_PER_PAGE: usize = 25;

pub fn skill_page_count(len: usize) -> usize {
    if len == 0 {
        1
    } else {
        len.div_ceil(SKILLS_PER_PAGE).max(1)
    }
}

pub fn skill_page_start(len: usize, page: usize) -> usize {
    page.min(skill_page_count(len) - 1) * SKILLS_PER_PAGE
}

pub fn skill_global_index(page: usize, slot: usize) -> usize {
    page * SKILLS_PER_PAGE + slot
}

#[derive(Component)]
pub struct SkillPanelText(pub SkillPanelField);

pub(crate) fn txt_nowrap() -> TextLayout {
    TextLayout {
        linebreak: LineBreak::NoWrap,
        ..default()
    }
}

pub(crate) fn load_icon(
    files: &Files,
    images: &mut Assets<Image>,
    cache: &mut HashMap<String, Handle<Image>>,
    vpath: &str,
) -> Option<Handle<Image>> {
    if vpath.is_empty() {
        return None;
    }
    if let Some(h) = cache.get(vpath) {
        return Some(h.clone());
    }
    let spr = files.spr(vpath)?;
    let img = full_frame_image(&spr, 0)?;
    let h = images.add(img);
    cache.insert(vpath.to_string(), h.clone());
    Some(h)
}

pub(crate) fn spawn_ui_sprite(
    parent: &mut ChildSpawnerCommands,
    files: &Files,
    images: &mut Assets<Image>,
    vpath: &str,
    left: f32,
    top: f32,
    w: f32,
    h: f32,
) {
    spawn_ui_sprite_mode(parent, files, images, vpath, left, top, w, h, false);
}

pub(crate) fn spawn_ui_sprite_full(
    parent: &mut ChildSpawnerCommands,
    files: &Files,
    images: &mut Assets<Image>,
    vpath: &str,
    left: f32,
    top: f32,
    w: f32,
    h: f32,
) {
    spawn_ui_sprite_mode(parent, files, images, vpath, left, top, w, h, true);
}

fn spawn_ui_sprite_mode(
    parent: &mut ChildSpawnerCommands,
    files: &Files,
    images: &mut Assets<Image>,
    vpath: &str,
    left: f32,
    top: f32,
    w: f32,
    h: f32,
    full: bool,
) {
    let Some(spr) = files.spr(vpath) else { return };
    let img = if full {
        full_frame_image(&spr, 0)
    } else {
        frame_image(&spr, 0)
    };
    let Some(img) = img else { return };
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(left),
            top: Val::Px(top),
            width: Val::Px(w),
            height: Val::Px(h),
            ..default()
        },
        ImageNode::new(images.add(img)),
    ));
}


fn spawn_bar_row(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    kind: BarKind,
    text_kind: HudTextKind,
    fill_color: Color,
    height: f32,
    font_size: f32,
    initial_text: &str,
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(height),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(4.0)),
                overflow: Overflow::clip(),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(BG_TRACK),
            BorderColor::all(BORDER_DIM),
        ))
        .with_children(|track| {
            track.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(fill_color),
                BarFill { kind },
            ));
            track.spawn((
                Text::new(initial_text),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(font_size), ..default() },
                TextColor(Color::WHITE),
                HudTextTag(text_kind),
            ));
        });
}

pub fn spawn_in_game_ui(
    commands: &mut Commands,
    font: Handle<Font>,
    role_name: &str,
    open_panels: bool,
    ui_state: &mut InGameUiState,
    sex: i32,
    files: &Files,
    images: &mut Assets<Image>,
) {
    ui_state.status_open = open_panels;
    ui_state.skills_open = open_panels;

    // 1. Top-Center Health/Mana/Stamina/Exp strip (original UI3 layout)
    commands
        .spawn((
            crate::GameUi,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(120.0),
                top: Val::Px(0.0),
                width: Val::Px(552.0),
                height: Val::Px(17.0),
                ..default()
            },
            GlobalZIndex(10),
            UiBlocker,
        ))
        .with_children(|strip| {
            spawn_ui_sprite(
                strip,
                files,
                images,
                "\\Spr\\Ui3\\主界面\\新血条面板.spr",
                0.0,
                0.0,
                552.0,
                17.0,
            );
            strip
                .spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(35.0),
                    top: Val::Px(2.0),
                    width: Val::Px(20.0),
                    height: Val::Px(12.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|lv| {
                    lv.spawn((
                        Text::new("1"),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(11.0), ..default() },
                        TextColor(TEXT_GOLD),
                        HudTextTag(HudTextKind::Level),
                    ));
                });
            for (kind, left, spr_path, text_kind) in [
                (BarKind::Stamina, 58.0, "\\Spr\\Ui3\\主界面\\体力条.spr", HudTextKind::SpText),
                (BarKind::Life, 168.0, "\\Spr\\Ui3\\主界面\\生命条.spr", HudTextKind::HpText),
                (BarKind::Mana, 278.0, "\\Spr\\Ui3\\主界面\\内力条.spr", HudTextKind::MpText),
                (BarKind::Exp, 388.0, "\\Spr\\Ui3\\主界面\\经验条.spr", HudTextKind::ExpText),
            ] {
                strip
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(left),
                            top: Val::Px(3.0),
                            width: Val::Px(104.0),
                            height: Val::Px(14.0),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        BarFill { kind },
                    ))
                    .with_children(|clip| {
                        spawn_ui_sprite(clip, files, images, spr_path, 0.0, 0.0, 104.0, 9.0);
                    });
                strip
                    .spawn(Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(left),
                        top: Val::Px(12.0),
                        width: Val::Px(104.0),
                        height: Val::Px(12.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|t| {
                        t.spawn((
                            Text::new(""),
                            txt_nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(10.0), ..default() },
                            TextColor(TEXT_MAIN),
                            HudTextTag(text_kind),
                        ));
                    });
            }
        });


    // 2. Top-Center Target Monster Plate
    commands
        .spawn((
            crate::GameUi,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(8.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::FlexStart,
                ..default()
            },
            GlobalZIndex(10),
        ))
        .with_children(|wrap| {
            wrap.spawn((
                Node {
                    width: Val::Px(220.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(5.0),
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(9.0)),
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(BG_PANEL),
                BorderColor::all(TEXT_RED),
                UiBlocker,
                TargetPanel,
            ))
            .with_children(|tp| {
                tp.spawn((
                    Text::new(""),
                    txt_nowrap(),
                    TextFont { font: font.clone().into(), font_size: FontSize::Px(13.0), ..default() },
                    TextColor(TEXT_MAIN),
                    HudTextTag(HudTextKind::TargetTitle),
                ));
                spawn_bar_row(tp, &font, BarKind::TargetLife, HudTextKind::TargetHp, BAR_HP, 15.0, 11.0, "");
            });
        });

    // 4. Bottom frame + toolbar + edge slots (original UI3 layout)
    commands
        .spawn((
            crate::GameUi,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(800.0),
                height: Val::Px(600.0),
                ..default()
            },
            GlobalZIndex(1),
        ))
        .with_children(|frame| {
            spawn_ui_sprite(
                frame,
                files,
                images,
                "\\Spr\\Ui3\\主界面\\主界面新版.spr",
                0.0,
                0.0,
                800.0,
                600.0,
            );
        });

    commands
        .spawn((
            crate::GameUi,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(800.0),
                height: Val::Px(600.0),
                ..default()
            },
            GlobalZIndex(15),
        ))
        .with_children(|wrap| {
            spawn_ui_sprite(
                wrap,
                files,
                images,
                "\\Spr\\Ui3\\主界面\\主界面按钮条.spr",
                220.0,
                542.0,
                298.0,
                28.0,
            );
            for (left, vpath, action) in [
                (255.0, "\\Spr\\Ui3\\主界面\\按钮条按钮\\人物.spr", HudBtnAction::ToggleStatus),
                (278.0, "\\Spr\\Ui3\\主界面\\按钮条按钮\\物品.spr", HudBtnAction::ToggleInventory),
                (324.0, "\\Spr\\Ui3\\主界面\\按钮条按钮\\武功.spr", HudBtnAction::ToggleSkills),
                (370.0, "\\Spr\\Ui3\\主界面\\按钮条按钮\\跑步.spr", HudBtnAction::ToggleRun),
                (497.0, "\\spr\\Ui3\\按钮条按钮\\任务按钮.spr", HudBtnAction::ToggleQuest),
                (429.0, "\\Spr\\Ui3\\主界面\\按钮条按钮\\打坐.spr", HudBtnAction::ToggleSit),
            ] {
                wrap.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(left),
                        top: Val::Px(534.0),
                        width: Val::Px(20.0),
                        height: Val::Px(20.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    BorderColor::all(BORDER_DIM),
                    HudBtn::new(PanelKind::Always, action),
                ))
                .with_children(|b| {
                    if let Some(spr) = files.spr(vpath) {
                        if let Some(img) = frame_image(&spr, 0) {
                            b.spawn((
                                Node {
                                    width: Val::Px(17.0),
                                    height: Val::Px(17.0),
                                    ..default()
                                },
                                ImageNode::new(images.add(img)),
                            ));
                        }
                    }
                });
            }
            for (left, top, w, h, vpath) in [
                (232.0, 534.0, 20.0, 20.0, "\\Spr\\Ui3\\主界面\\按钮条按钮\\聊天室按钮.spr"),
                (301.0, 534.0, 28.0, 28.0, "\\spr\\Ui3\\按钮条按钮\\子母袋按钮.spr"),
                (347.0, 534.0, 20.0, 20.0, "\\Spr\\Ui3\\主界面\\按钮条按钮\\组队.spr"),
                (406.0, 534.0, 20.0, 20.0, "\\Spr\\Ui3\\主界面\\按钮条按钮\\帮派.spr"),
                (451.0, 534.0, 20.0, 20.0, "\\Spr\\Ui3\\主界面\\按钮条按钮\\骑马.spr"),
                (474.0, 534.0, 20.0, 20.0, "\\Spr\\Ui3\\主界面\\按钮条按钮\\交易.spr"),
                (520.0, 534.0, 20.0, 20.0, "\\Spr\\Ui3\\主界面\\按钮条按钮\\pk.spr"),
                (543.0, 534.0, 20.0, 20.0, "\\Spr\\Ui3\\主界面\\按钮条按钮\\录像按钮.spr"),
            ] {
                wrap.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(left),
                        top: Val::Px(top),
                        width: Val::Px(w),
                        height: Val::Px(h),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    UiBlocker,
                ))
                .with_children(|b| {
                    if let Some(spr) = files.spr(vpath) {
                        if let Some(img) = frame_image(&spr, 0) {
                            b.spawn((
                                Node {
                                    width: Val::Px(w - 3.0),
                                    height: Val::Px(h - 3.0),
                                    ..default()
                                },
                                ImageNode::new(images.add(img)),
                            ));
                        }
                    }
                });
            }
            for (slot_idx, left, top, size) in [
                (0usize, 714.0, 547.0, 36.0),
                (1usize, 750.0, 547.0, 36.0),
                (2usize, 21.0, 551.0, 30.0),
            ] {
                wrap.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(left),
                        top: Val::Px(top),
                        width: Val::Px(size),
                        height: Val::Px(size),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(BG_CARD),
                    BorderColor::all(if slot_idx == 0 { BORDER_GOLD_HI } else { BORDER_DIM }),
                    HudBtn::new(PanelKind::Always, HudBtnAction::SelectSkillSlot(slot_idx)),
                ))
                .with_children(|slot| {
                    slot.spawn((
                        ImageNode::default(),
                        Node {
                            width: Val::Px(size - 8.0),
                            height: Val::Px(size - 8.0),
                            ..default()
                        },
                        Visibility::Hidden,
                        HotbarSlotIcon(slot_idx),
                    ));
                    if slot_idx == 1 || slot_idx == 2 {
                        let (txt, tag) = if slot_idx == 1 {
                            ("Lv10", HudTextKind::Slot2Fallback)
                        } else {
                            ("Khinh", HudTextKind::Slot3Fallback)
                        };
                        slot.spawn((
                            Text::new(txt),
                            txt_nowrap(),
                            TextFont {
                                font: font.clone().into(),
                                font_size: FontSize::Px(if size >= 36.0 { 11.0 } else { 9.0 }),
                                ..default()
                            },
                            TextColor(TEXT_MUTED),
                            HudTextTag(tag),
                        ));
                    }
                    slot.spawn((
                        Text::new(match slot_idx {
                            0 => "1",
                            1 => "2",
                            _ => "3",
                        }),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(11.0), ..default() },
                        TextColor(TEXT_GOLD),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(3.0),
                            top: Val::Px(1.0),
                            ..default()
                        },
                    ));
                });
            }
            for left in [55.0, 89.0] {
                wrap.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(left),
                        top: Val::Px(551.0),
                        width: Val::Px(30.0),
                        height: Val::Px(30.0),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BackgroundColor(BG_CARD),
                    BorderColor::all(BORDER_DIM),
                    UiBlocker,
                ));
            }
        });


    // 5. Status Window (F3)
    spawn_status_panel(commands, &font, role_name, open_panels, sex, files, images);

    // 6. Skills Window (F5)
    spawn_skills_panel(commands, &font, open_panels, files, images);

    // 7. Quest Journal (toolbar Task button / F6)
    spawn_quest_panel(commands, &font, open_panels, files, images);
}

fn spawn_status_panel(
    commands: &mut Commands,
    font: &Handle<Font>,
    role_name: &str,
    open: bool,
    sex: i32,
    files: &Files,
    images: &mut Assets<Image>,
) {
    let frame_path = if sex == 1 {
        "\\Spr\\Ui3\\状态与装备\\装备和属性－女.spr"
    } else {
        "\\Spr\\Ui3\\状态与装备\\装备和属性-男.spr"
    };
    commands
        .spawn((
            crate::GameUi,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(25.0),
                top: Val::Px(40.0),
                width: Val::Px(428.0),
                height: Val::Px(430.0),
                display: if open { Display::Flex } else { Display::None },
                ..default()
            },
            BackgroundColor(Color::NONE),
            GlobalZIndex(20),
            UiBlocker,
            StatusPanel,
        ))
        .with_children(|panel| {
            spawn_ui_sprite_full(panel, files, images, frame_path, 0.0, 0.0, 428.0, 430.0);

            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(16.0),
                    top: Val::Px(58.0),
                    width: Val::Px(396.0),
                    height: Val::Px(172.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.04, 0.04, 0.78)),
                BorderColor::all(BORDER_DIM),
            ));

            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(58.0),
                    top: Val::Px(64.0),
                    width: Val::Px(380.0),
                    height: Val::Px(16.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Text::new(format!("{role_name} · Tân thủ hệ Mộc · 0 lượng")),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(13.5), ..default() },
                TextColor(TEXT_JADE),
                StatusTextTag(StatusField::SummaryTop),
            ));
            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(58.0),
                    top: Val::Px(82.0),
                    width: Val::Px(380.0),
                    height: Val::Px(15.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Text::new("Ngũ hành: Mộc · Lv.1 · KN 0/100"),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(12.5), ..default() },
                TextColor(TEXT_MUTED),
                StatusTextTag(StatusField::SummaryBot),
            ));

            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(58.0),
                    top: Val::Px(104.0),
                    width: Val::Px(150.0),
                    height: Val::Px(15.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Text::new("Tiềm năng cơ bản"),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(13.0), ..default() },
                TextColor(TEXT_GOLD),
            ));
            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(300.0),
                    top: Val::Px(104.0),
                    width: Val::Px(104.0),
                    height: Val::Px(15.0),
                    justify_content: JustifyContent::FlexEnd,
                    align_items: AlignItems::Center,
                    ..default()
                },
                Text::new("Điểm tiềm năng: 0"),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(13.0), ..default() },
                TextColor(TEXT_MUTED),
                StatusTextTag(StatusField::AttrPts),
            ));

            for (idx, (lbl, val, stat_key, field)) in [
                ("Sức mạnh", "20", "str", StatusField::Strength),
                ("Thân pháp", "35", "dex", StatusField::Dexterity),
                ("Sinh khí", "20", "vit", StatusField::Vitality),
                ("Nội công", "25", "eng", StatusField::Energy),
            ]
            .iter()
            .enumerate()
            {
                let left = 24.0 + (idx % 2) as f32 * 196.0;
                let top = 126.0 + (idx / 2) as f32 * 36.0;
                panel
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(left),
                            top: Val::Px(top),
                            width: Val::Px(184.0),
                            height: Val::Px(30.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            ..default()
                        },
                        BackgroundColor(BG_PANEL),
                        BorderColor::all(BORDER_DIM),
                    ))
                    .with_children(|cell| {
                        cell.spawn((
                            Text::new(format!("{lbl} {val}")),
                            txt_nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(13.5), ..default() },
                            TextColor(TEXT_MAIN),
                            StatusTextTag(*field),
                        ));
                        cell.spawn((
                            Node {
                                width: Val::Px(34.0),
                                height: Val::Px(24.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.5)),
                                border_radius: BorderRadius::all(Val::Px(6.0)),
                                ..default()
                            },
                            BackgroundColor(BG_BTN_DIS),
                            BorderColor::all(BORDER_DIM),
                            HudBtn::new(PanelKind::Status, HudBtnAction::AddStat(stat_key)),
                        ))
                        .with_children(|plus| {
                            plus.spawn((
                                Text::new("+"),
                                txt_nowrap(),
                                TextFont { font: font.clone().into(), font_size: FontSize::Px(17.0), ..default() },
                                TextColor(TEXT_GOLD),
                            ));
                        });
                    });
            }

            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(58.0),
                    top: Val::Px(206.0),
                    width: Val::Px(380.0),
                    height: Val::Px(15.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Text::new("Công 5-5 · Chính xác 112 · Né 8 · Tốc độ 10"),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(12.5), ..default() },
                TextColor(TEXT_MAIN),
                StatusTextTag(StatusField::CombatLine),
            ));
            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(58.0),
                    top: Val::Px(224.0),
                    width: Val::Px(380.0),
                    height: Val::Px(15.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Text::new("PT -15% · Băng 0% · Lôi 25% · Hỏa 0% · Độc 0%"),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(12.5), ..default() },
                TextColor(TEXT_GOLD),
                StatusTextTag(StatusField::ResistLine),
            ));

            panel
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(7.0),
                        top: Val::Px(369.0),
                        width: Val::Px(207.0),
                        height: Val::Px(29.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    BorderColor::all(BORDER_DIM),
                    HudBtn::new(PanelKind::Status, HudBtnAction::ToggleInventory),
                ))
                .with_children(|b| {
                    if let Some(spr) = files.spr("\\spr\\Ui3\\状态与装备\\装备和属性－物品.spr") {
                        if let Some(img) = frame_image(&spr, 0) {
                            b.spawn((
                                Node {
                                    width: Val::Px(204.0),
                                    height: Val::Px(26.0),
                                    ..default()
                                },
                                ImageNode::new(images.add(img)),
                            ));
                        }
                    }
                });

            panel
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(214.0),
                        top: Val::Px(369.0),
                        width: Val::Px(140.0),
                        height: Val::Px(22.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    BorderColor::all(BORDER_DIM),
                    HudBtn::new(PanelKind::Status, HudBtnAction::CloseStatus),
                ))
                .with_children(|b| {
                    if let Some(spr) = files.spr("\\spr\\Ui3\\技能\\技能－关闭.spr") {
                        if let Some(img) = frame_image(&spr, 0) {
                            b.spawn((
                                Node {
                                    width: Val::Px(137.0),
                                    height: Val::Px(19.0),
                                    ..default()
                                },
                                ImageNode::new(images.add(img)),
                            ));
                        }
                    }
                });
        });
}


fn spawn_skills_panel(
    commands: &mut Commands,
    font: &Handle<Font>,
    open: bool,
    files: &Files,
    images: &mut Assets<Image>,
) {
    commands
        .spawn((
            crate::GameUi,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(338.0),
                top: Val::Px(108.0),
                width: Val::Px(205.0),
                height: Val::Px(376.0),
                display: if open { Display::Flex } else { Display::None },
                ..default()
            },
            BackgroundColor(Color::NONE),
            GlobalZIndex(20),
            UiBlocker,
            SkillsPanel,
        ))
        .with_children(|panel| {
            spawn_ui_sprite(panel, files, images, "\\Spr\\Ui3\\技能\\技能.spr", 0.0, 0.0, 205.0, 376.0);
            spawn_ui_sprite(panel, files, images, "\\spr\\Ui3\\技能\\技能－战斗技能按钮.spr", 7.0, 42.0, 95.0, 14.0);
            spawn_ui_sprite(panel, files, images, "\\spr\\Ui3\\技能\\技能－生活技能按钮.spr", 103.0, 42.0, 95.0, 14.0);

            panel
                .spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(7.0),
                    top: Val::Px(57.0),
                    width: Val::Px(191.0),
                    height: Val::Px(257.0),
                    overflow: Overflow::clip(),
                    ..default()
                })
                .with_children(|grid| {
                    for i in 0..25usize {
                        let col = (i % 5) as f32 * 39.0;
                        let top = 3.0 + (i / 5) as f32 * 51.0;
                        grid.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(col),
                                top: Val::Px(top),
                                width: Val::Px(36.0),
                                height: Val::Px(36.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.5)),
                                border_radius: BorderRadius::all(Val::Px(6.0)),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(BG_CARD),
                            BorderColor::all(BORDER_DIM),
                            SkillRow(i),
                            HudBtn::new(PanelKind::Skills, HudBtnAction::SkillRowAction(i)),
                        ))
                        .with_children(|cell| {
                            cell.spawn((
                                ImageNode::default(),
                                Node {
                                    width: Val::Px(28.0),
                                    height: Val::Px(28.0),
                                    ..default()
                                },
                                SkillRowIcon(i),
                            ));
                        });
                    }
                });

            for (left, label, action) in [
                (6.0, "<", HudBtnAction::SkillsPrevPage),
                (183.0, ">", HudBtnAction::SkillsNextPage),
            ] {
                panel
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(left),
                            top: Val::Px(302.0),
                            width: Val::Px(16.0),
                            height: Val::Px(11.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        BorderColor::all(BORDER_DIM),
                        HudBtn::new(PanelKind::Skills, action),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new(label),
                            txt_nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(11.0), ..default() },
                            TextColor(TEXT_GOLD),
                        ));
                    });
            }
            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(22.0),
                    top: Val::Px(302.0),
                    width: Val::Px(161.0),
                    height: Val::Px(11.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                Text::new("Trang 1/1"),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(9.0), ..default() },
                TextColor(TEXT_MUTED),
                SkillPanelText(SkillPanelField::PageLabel),
            ));

            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(7.0),
                    top: Val::Px(316.0),
                    width: Val::Px(100.0),
                    height: Val::Px(14.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Text::new(""),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(11.0), ..default() },
                TextColor(TEXT_GOLD),
                SkillPanelText(SkillPanelField::DetailTitle),
            ));
            panel
                .spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(110.0),
                    top: Val::Px(316.0),
                    width: Val::Px(88.0),
                    height: Val::Px(14.0),
                    justify_content: JustifyContent::FlexEnd,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|p| {
                    p.spawn((
                        Text::new("Điểm KN: 0"),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(11.0), ..default() },
                        TextColor(TEXT_MUTED),
                        SkillPanelText(SkillPanelField::Points),
                    ));
                });
            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(7.0),
                    top: Val::Px(330.0),
                    width: Val::Px(191.0),
                    height: Val::Px(12.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Text::new(""),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(10.0), ..default() },
                TextColor(TEXT_MUTED),
                SkillPanelText(SkillPanelField::DetailSub),
            ));

            panel
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(53.0),
                        top: Val::Px(342.0),
                        width: Val::Px(97.0),
                        height: Val::Px(29.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BackgroundColor(BG_BTN),
                    BorderColor::all(BORDER_DIM),
                    HudBtn::new(PanelKind::Skills, HudBtnAction::CloseSkills),
                ))
                .with_children(|b| {
                    if let Some(spr) = files.spr("\\spr\\Ui3\\技能\\技能－关闭.spr") {
                        if let Some(img) = frame_image(&spr, 0) {
                            b.spawn((
                                Node {
                                    width: Val::Px(94.0),
                                    height: Val::Px(26.0),
                                    ..default()
                                },
                                ImageNode::new(images.add(img)),
                            ));
                        }
                    }
                });
        });
}


fn spawn_quest_panel(
    commands: &mut Commands,
    font: &Handle<Font>,
    open: bool,
    files: &Files,
    images: &mut Assets<Image>,
) {
    commands
        .spawn((
            crate::GameUi,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(182.0),
                top: Val::Px(60.0),
                width: Val::Px(433.0),
                height: Val::Px(300.0),
                display: if open { Display::Flex } else { Display::None },
                ..default()
            },
            BackgroundColor(Color::NONE),
            GlobalZIndex(24),
            UiBlocker,
            QuestPanel,
        ))
        .with_children(|panel| {
            spawn_ui_sprite_full(panel, files, images, "\\Spr\\Ui3\\任务记事\\任务记事.spr", 0.0, 0.0, 433.0, 300.0);
            spawn_ui_sprite(panel, files, images, "\\Spr\\Ui3\\任务记事\\任务记事－分页.spr", 18.0, 42.0, 397.0, 255.0);

            for (left, tab) in [(18.0, 0usize), (217.0, 1usize)] {
                panel.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(left),
                        top: Val::Px(24.0),
                        width: Val::Px(198.0),
                        height: Val::Px(18.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    BorderColor::all(Color::NONE),
                    HudBtn::new(PanelKind::Quest, HudBtnAction::QuestTab(tab)),
                ));
            }

            for i in 0..QUEST_LINE_SLOTS {
                panel.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(24.0),
                        top: Val::Px(48.0 + i as f32 * 16.0),
                        width: Val::Px(382.0),
                        height: Val::Px(14.0),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Text::new(""),
                    txt_nowrap(),
                    TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                    TextColor(Color::srgb_u8(218, 255, 165)),
                    QuestLine(i),
                ));
            }

            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(24.0),
                    top: Val::Px(48.0),
                    width: Val::Px(382.0),
                    height: Val::Px(210.0),
                    overflow: Overflow::clip(),
                    display: Display::None,
                    ..default()
                },
                Text::new(""),
                TextLayout {
                    linebreak: LineBreak::WordBoundary,
                    ..default()
                },
                TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                TextColor(Color::srgb_u8(218, 255, 165)),
                QuestEditorText,
            ));

            panel
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(19.0),
                        top: Val::Px(277.0),
                        width: Val::Px(191.0),
                        height: Val::Px(19.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    BorderColor::all(BORDER_DIM),
                    HudBtn::new(PanelKind::Quest, HudBtnAction::EditQuestNotes),
                    QuestEditBtn,
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("Sửa ghi chép"),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(11.0), ..default() },
                        TextColor(TEXT_GOLD),
                        QuestEditLabel,
                    ));
                });

            panel
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(209.0),
                        top: Val::Px(277.0),
                        width: Val::Px(205.0),
                        height: Val::Px(19.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    BorderColor::all(BORDER_DIM),
                    HudBtn::new(PanelKind::Quest, HudBtnAction::CloseQuest),
                ))
                .with_children(|b| {
                    if let Some(spr) = files.spr("\\spr\\Ui3\\任务记事\\任务记事－关闭.spr") {
                        if let Some(img) = frame_image(&spr, 0) {
                            b.spawn((
                                Node {
                                    width: Val::Px(202.0),
                                    height: Val::Px(16.0),
                                    ..default()
                                },
                                ImageNode::new(images.add(img)),
                            ));
                        }
                    }
                });
        });
}

pub fn sync_quest_panel(
    f: Res<Form>,
    stats: Res<PlayerStats>,
    mut ui_state: ResMut<InGameUiState>,
    chat: Res<crate::chat_ui::ChatState>,
    mut panel_q: Query<&mut Node, With<QuestPanel>>,
    mut lines_q: Query<(&QuestLine, &mut Text, &mut Node), (Without<QuestPanel>, Without<QuestEditLabel>, Without<QuestEditorText>)>,
    mut edit_btn_q: Query<&mut Node, (With<QuestEditBtn>, Without<QuestPanel>, Without<QuestLine>, Without<QuestEditorText>)>,
    mut edit_label_q: Query<&mut Text, (With<QuestEditLabel>, Without<QuestLine>, Without<QuestEditorText>)>,
    mut editor_q: Query<(&mut Text, &mut Node), (With<QuestEditorText>, Without<QuestPanel>, Without<QuestLine>, Without<QuestEditLabel>)>,
) {
    if !f.in_game {
        return;
    }
    let want_disp = if ui_state.quest_open {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut panel_q {
        if node.display != want_disp {
            node.display = want_disp;
        }
    }
    if !ui_state.quest_open {
        return;
    }
    let tab = ui_state.quest_tab.min(1);
    for mut n in &mut edit_btn_q {
        n.display = if tab == 1 {
            Display::Flex
        } else {
            Display::None
        };
    }
    let editing = chat.notes_draft.is_some();
    for (mut t, mut n) in &mut editor_q {
        n.display = if editing {
            Display::Flex
        } else {
            Display::None
        };
        if editing {
            let draft = chat.notes_draft.as_deref().unwrap_or("");
            t.0 = quest_editor_visible(draft, &chat.preedit);
        }
    }
    let edit_label = if editing {
        "Lưu ghi chép"
    } else {
        "Sửa ghi chép"
    };
    for mut t in &mut edit_label_q {
        if t.0 != edit_label {
            t.0 = edit_label.to_string();
        }
    }
    if tab == 1 {
        let total = quest_personal_wrapped(&chat.notes).len();
        let shown = QUEST_LINE_SLOTS.min(total);
        let max_back = total - shown;
        if ui_state.quest_scroll > max_back {
            ui_state.quest_scroll = max_back;
        }
    }
    let lines = quest_tab_lines(
        tab,
        &chat.notes,
        ui_state.quest_scroll,
        stats.task33,
        stats.task28,
        stats.task29,
        stats.task30,
    );
    for (line, mut t, mut node) in &mut lines_q {
        if editing {
            node.display = Display::None;
            continue;
        }
        match lines.get(line.0) {
            Some(text) => {
                t.0 = text.clone();
                node.display = Display::Flex;
            }
            None => {
                node.display = Display::None;
            }
        }
    }
}


/// Sync button enabled/active/highlight flags from latest stats & player state.
pub fn sync_button_states(
    f: Res<Form>,
    stats: Res<PlayerStats>,
    ui_state: Res<InGameUiState>,
    player: Query<&Player>,
    mut btns: Query<&mut HudBtn>,
) {
    if !f.in_game {
        return;
    }
    let (is_running, is_sitting) = player.single().map(|p| (p.running, p.sitting)).unwrap_or((true, false));
    let faction_skill = stats
        .skills
        .iter()
        .find(|s| !matches!(s.id, 1 | 2 | 53 | 210) && s.level >= 1);
    let has_jump = stats.skills.iter().any(|s| s.id == 210 && s.level >= 1);

    for mut b in &mut btns {
        match b.action {
            HudBtnAction::SelectSkillSlot(0) => {
                b.disabled = false;
                b.active = stats.active_skill == 53;
                b.highlight = b.active;
            }
            HudBtnAction::SelectSkillSlot(1) => {
                b.disabled = false;
                b.active = faction_skill.is_some_and(|s| stats.active_skill == s.id);
                b.highlight = b.active;
            }
            HudBtnAction::SelectSkillSlot(2) => {
                b.disabled = false;
                b.active = has_jump;
                b.highlight = has_jump;
            }
            HudBtnAction::ToggleRun => {
                b.disabled = !is_running && (stats.sp <= 0 || stats.sp_smooth < 1.0);
                b.active = is_running;
                b.highlight = is_running;
            }
            HudBtnAction::ToggleSit => {
                b.disabled = false;
                b.active = is_sitting;
                b.highlight = is_sitting;
            }
            HudBtnAction::ToggleStatus => {
                b.disabled = false;
                b.active = ui_state.status_open;
                b.highlight = stats.attr_pts > 0 || ui_state.status_open;
            }
            HudBtnAction::ToggleInventory => {
                b.disabled = false;
                b.active = ui_state.inventory_open;
                b.highlight = ui_state.inventory_open;
            }
            HudBtnAction::ToggleSkills => {
                b.disabled = false;
                b.active = ui_state.skills_open;
                b.highlight = stats.skill_pts > 0 || ui_state.skills_open;
            }
            HudBtnAction::ToggleQuest => {
                b.disabled = false;
                b.active = ui_state.quest_open;
                b.highlight = ui_state.quest_open;
            }
            HudBtnAction::AddStat(_) => {
                b.disabled = stats.attr_pts <= 0;
                b.active = false;
                b.highlight = stats.attr_pts > 0;
            }
            HudBtnAction::SkillsPrevPage => {
                b.disabled = ui_state.skills_page == 0;
                b.active = false;
                b.highlight = false;
            }
            HudBtnAction::SkillsNextPage => {
                b.disabled = ui_state.skills_page + 1 >= skill_page_count(stats.skills.len());
                b.active = false;
                b.highlight = false;
            }
            HudBtnAction::SkillRowAction(idx) => {
                if let Some(entry) = stats.skills.get(skill_global_index(ui_state.skills_page, idx)) {
                    if matches!(entry.id, 1 | 2 | 53) {
                        b.disabled = false;
                        b.active = stats.active_skill == 53;
                        b.highlight = b.active;
                    } else if entry.id == 210 {
                        b.disabled = false;
                        b.active = entry.level >= 1;
                        b.highlight = entry.level >= 1;
                    } else {
                        let can_up = stats.skill_pts > 0
                            && entry.level < entry.max_level
                            && stats.level >= entry.req_level + entry.level;
                        b.disabled = !can_up && entry.level <= 0;
                        b.active = entry.level >= 1 && stats.active_skill == entry.id;
                        b.highlight = can_up || b.active;
                    }
                } else {
                    b.disabled = true;
                    b.active = false;
                    b.highlight = false;
                }
            }
            _ => {
                b.disabled = false;
                b.active = false;
                b.highlight = false;
            }
        }
    }
}

fn dev_enabled() -> bool {
    std::env::var("JX_DEV").is_ok_and(|v| v == "1")
}

fn f9_add_exp(pressed: bool, dev: bool, next_exp: i32) -> Option<i32> {
    (pressed && dev).then(|| ((next_exp + 1) / 2).max(50))
}

/// Processes hotkeys (`F3`, `F5`, `Esc`, `F9`), blocks clicks over UI panels, and dispatches button actions.
pub fn update_ui_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    f: Res<Form>,
    mut stats: ResMut<PlayerStats>,
    dialog: Res<DialogState>,
    mut chat: ResMut<crate::chat_ui::ChatState>,
    mut ui_state: ResMut<InGameUiState>,
    mut actions: ResMut<HudActions>,
    audio: Res<Audio>,
    blockers: Query<(&ComputedNode, &UiGlobalTransform), Or<(With<UiBlocker>, With<HudBtn>)>>,
    mut btns: Query<
        (&mut HudBtn, &ComputedNode, &UiGlobalTransform, &mut BackgroundColor, &mut BorderColor),
        Without<UiBlocker>,
    >,
) {
    if !f.in_game {
        ui_state.pointer_over_ui = false;
        return;
    }

    if keys.just_pressed(KeyCode::Escape) && chat.notes_draft.is_some() {
        chat.cancel_notes_draft();
        return;
    }
    if dialog.open || chat.input_open {
        ui_state.pointer_over_ui = true;
        for (mut b, _, _, _, _) in &mut btns {
            b.was_hot = false;
        }
        return;
    }
    let editing_notes = chat.notes_draft.is_some();
    if !editing_notes {

    if keys.just_pressed(KeyCode::F3) {
        ui_state.status_open = !ui_state.status_open;
        audio.play_ui(UiSound::WndOpenClose);
    }
    if keys.just_pressed(KeyCode::F4) {
        ui_state.inventory_open = !ui_state.inventory_open;
        if ui_state.inventory_open {
            ui_state.skills_open = false;
            ui_state.quest_open = false;
        }
        audio.play_ui(UiSound::WndOpenClose);
    }
    if keys.just_pressed(KeyCode::F5) {
        ui_state.skills_open = !ui_state.skills_open;
        if ui_state.skills_open {
            ui_state.skills_page = 0;
            ui_state.inventory_open = false;
            ui_state.quest_open = false;
        }
        audio.play_ui(UiSound::WndOpenClose);
    }
    if keys.just_pressed(KeyCode::F6) {
        ui_state.quest_open = !ui_state.quest_open;
        if ui_state.quest_open {
            ui_state.quest_tab = 0;
            ui_state.quest_scroll = 0;
            chat.pending_getnotes = true;
            ui_state.skills_open = false;
            ui_state.inventory_open = false;
        }
        audio.play_ui(UiSound::WndOpenClose);
    }
    if keys.just_pressed(KeyCode::Escape)
        && (ui_state.status_open
            || ui_state.skills_open
            || ui_state.inventory_open
            || ui_state.quest_open)
    {
        ui_state.status_open = false;
        ui_state.skills_open = false;
        ui_state.inventory_open = false;
        ui_state.quest_open = false;
        audio.play_ui(UiSound::WndOpenClose);
    }
    if let Some(amt) = f9_add_exp(
        keys.just_pressed(KeyCode::F9),
        dev_enabled(),
        stats.next_exp,
    ) {
        actions.add_exp = Some(amt);
    }
    }

    let phys_cursor = win.iter().next().and_then(|w| w.physical_cursor_position());
    ui_state.pointer_over_ui = phys_cursor.is_some_and(|pt| {
        blockers
            .iter()
            .any(|(cn, tf)| cn.size.x > 0.0 && cn.contains_point(*tf, pt))
    });

    let pressed = mouse.pressed(MouseButton::Left);
    let released = mouse.just_released(MouseButton::Left);

    for (mut btn, cn, tf, mut bg, mut border) in &mut btns {
        let panel_visible = match btn.panel {
            PanelKind::Always => true,
            PanelKind::Status => ui_state.status_open,
            PanelKind::Skills => ui_state.skills_open,
            PanelKind::Quest => ui_state.quest_open,
        };
        let hot = panel_visible
            && !btn.disabled
            && cn.size.x > 0.0
            && phys_cursor.is_some_and(|pt| cn.contains_point(*tf, pt));

        if hot && !btn.was_hot {
            audio.play_ui(UiSound::OverOutgameBtn);
        }
        btn.was_hot = hot;

        if hot && released && (!editing_notes || matches!(btn.action, HudBtnAction::EditQuestNotes | HudBtnAction::CloseQuest | HudBtnAction::ToggleQuest)) {
            audio.play_ui(UiSound::WndOpenClose);
            match btn.action {
                HudBtnAction::SelectSkillSlot(0) => {
                    stats.active_skill = 53;
                }
                HudBtnAction::SelectSkillSlot(1) => {
                    if let Some(sk) = stats
                        .skills
                        .iter()
                        .find(|s| !matches!(s.id, 1 | 2 | 53 | 210) && s.level >= 1)
                    {
                        stats.active_skill = sk.id;
                    } else {
                        ui_state.skills_open = true;
                    }
                }
                HudBtnAction::SelectSkillSlot(2) => actions.trigger_jump = true,
                HudBtnAction::SelectSkillSlot(_) => {}
                HudBtnAction::ToggleRun => actions.toggle_run = true,
                HudBtnAction::ToggleSit => actions.toggle_sit = true,
                HudBtnAction::ToggleStatus => ui_state.status_open = !ui_state.status_open,
                HudBtnAction::ToggleInventory => {
                    ui_state.inventory_open = !ui_state.inventory_open;
                    if ui_state.inventory_open {
                        ui_state.skills_open = false;
                        ui_state.quest_open = false;
                    }
                }
                HudBtnAction::ToggleSkills => {
                    ui_state.skills_open = !ui_state.skills_open;
                    if ui_state.skills_open {
                        ui_state.skills_page = 0;
                        ui_state.inventory_open = false;
                        ui_state.quest_open = false;
                    }
                }
                HudBtnAction::ToggleQuest => {
                    ui_state.quest_open = !ui_state.quest_open;
                    if ui_state.quest_open {
                        if chat.notes_draft.is_none() {
                            ui_state.quest_tab = 0;
                            ui_state.quest_scroll = 0;
                            chat.pending_getnotes = true;
                        }
                        ui_state.skills_open = false;
                        ui_state.inventory_open = false;
                    }
                }
                HudBtnAction::QuestTab(tab) => {
                    ui_state.quest_tab = tab.min(1);
                    if ui_state.quest_tab == 1 {
                        ui_state.quest_scroll = 0;
                        chat.pending_getnotes = true;
                    }
                }
                HudBtnAction::EditQuestNotes => {
                    if chat.notes_draft.is_some() {
                        if let Some(text) = chat.commit_notes_draft() {
                            chat.pending_notes = Some(text);
                        }
                    } else {
                        chat.start_notes_draft();
                    }
                }
                HudBtnAction::CloseStatus => ui_state.status_open = false,
                HudBtnAction::CloseSkills => ui_state.skills_open = false,
                HudBtnAction::CloseQuest => ui_state.quest_open = false,
                HudBtnAction::SkillsPrevPage => {
                    ui_state.skills_page = ui_state.skills_page.saturating_sub(1);
                }
                HudBtnAction::SkillsNextPage => {
                    let pages = skill_page_count(stats.skills.len());
                    ui_state.skills_page = (ui_state.skills_page + 1).min(pages - 1);
                }


                HudBtnAction::AddStat(stat) => actions.add_stat = Some(stat),
                HudBtnAction::SkillRowAction(idx) => {
                    if let Some(entry) = stats
                        .skills
                        .get(skill_global_index(ui_state.skills_page, idx))
                        .cloned()
                    {
                        if matches!(entry.id, 1 | 2 | 53) {
                            stats.active_skill = 53;
                        } else if entry.id == 210 {
                            actions.trigger_jump = true;
                        } else if stats.skill_pts > 0
                            && entry.level < entry.max_level
                            && stats.level >= entry.req_level + entry.level
                        {
                            actions.add_skill = Some(entry.id);
                        } else if entry.level >= 1 {
                            stats.active_skill = entry.id;
                        }
                    }
                }
            }
        }

        let (fill, edge) = match btn.action {
            HudBtnAction::CloseStatus | HudBtnAction::CloseSkills | HudBtnAction::CloseQuest => (
                if hot { BG_CLOSE_HI } else { BG_CLOSE },
                if hot { BORDER_GOLD_HI } else { BORDER_GOLD },
            ),
            HudBtnAction::ToggleRun | HudBtnAction::ToggleSit => {
                if btn.active {
                    (if hot { BG_RUN_ON_HI } else { BG_RUN_ON }, BORDER_RUN)
                } else {
                    (
                        if hot { BG_WALK_OFF_HI } else { BG_WALK_OFF },
                        if hot { BORDER_GOLD_HI } else { BORDER_DIM },
                    )
                }
            }
            HudBtnAction::QuestTab(_) => (
                Color::NONE,
                if hot { BORDER_GOLD_HI } else { Color::NONE },
            ),
            HudBtnAction::SkillsPrevPage | HudBtnAction::SkillsNextPage => (
                Color::NONE,
                if btn.disabled {
                    BORDER_DIM
                } else if hot {
                    BORDER_GOLD_HI
                } else {
                    BORDER_DIM
                },
            ),
            _ if btn.disabled => (BG_BTN_DIS, BORDER_DIM),
            _ if btn.highlight && !btn.active && matches!(btn.action, HudBtnAction::AddStat(_) | HudBtnAction::SkillRowAction(_)) => (
                if hot { BG_BTN_GOLD_HI } else { BG_BTN_GOLD },
                if hot { BORDER_GOLD_HI } else { BORDER_GOLD },
            ),
            _ => (
                if hot && pressed {
                    BG_BTN_PRESS
                } else if hot {
                    BG_BTN_HOVER
                } else {
                    BG_BTN
                },
                if btn.active || hot || btn.highlight {
                    BORDER_GOLD_HI
                } else {
                    BORDER_DIM
                },
            ),
        };
        bg.0 = fill;
        *border = BorderColor::all(edge);
    }
}

pub fn sync_top_and_bars(
    f: Res<Form>,
    stats: Res<PlayerStats>,
    ui_state: Res<InGameUiState>,
    catalog: Res<SkillCatalog>,
    files: Res<Files>,
    _audio: Res<Audio>,
    player: Query<&Player>,
    mut images: ResMut<Assets<Image>>,
    mut icon_cache: Local<HashMap<String, Handle<Image>>>,
    mut bars: Query<
        (&BarFill, &mut Node),
        (Without<TargetPanel>, Without<StatusPanel>, Without<SkillsPanel>, Without<HudTextTag>),
    >,
    mut texts: Query<(&HudTextTag, &mut Text, &mut TextColor), Without<BarFill>>,
    mut panels: Query<
        (&mut Node, Option<&TargetPanel>, Option<&StatusPanel>, Option<&SkillsPanel>),
        (Without<BarFill>, Or<(With<TargetPanel>, With<StatusPanel>, With<SkillsPanel>)>),
    >,
    mut slot_icons: Query<(&HotbarSlotIcon, &mut ImageNode, &mut Visibility)>,
) {
    if !f.in_game {
        return;
    }

    for (mut node, tp, sp, sk) in &mut panels {
        node.display = if tp.is_some() {
            if ui_state.target.is_some() { Display::Flex } else { Display::None }
        } else if sp.is_some() {
            if ui_state.status_open { Display::Flex } else { Display::None }
        } else if sk.is_some() {
            if ui_state.skills_open { Display::Flex } else { Display::None }
        } else {
            node.display
        };
    }

    let pct = |cur: f32, max: f32| (cur / max.max(1.0) * 100.0).clamp(0.0, 100.0);
    let sp_pct = pct(stats.sp_smooth, stats.sp_max as f32);
    for (bar, mut node) in &mut bars {
        let p = match bar.kind {
            BarKind::Life => pct(stats.hp as f32, stats.hp_max as f32),
            BarKind::Mana => pct(stats.mp as f32, stats.mp_max as f32),
            BarKind::Stamina => sp_pct,
            BarKind::Exp => pct(stats.exp as f32, stats.next_exp as f32),
            BarKind::TargetLife => ui_state
                .target
                .as_ref()
                .map(|t| pct(t.hp as f32, t.hp_max as f32))
                .unwrap_or(0.0),
        };
        node.width = if bar.kind == BarKind::TargetLife {
            Val::Percent(p)
        } else {
            Val::Px(104.0 * p / 100.0)
        };
    }

    let (_is_running, _is_sitting) = player.single().map(|p| (p.running, p.sitting)).unwrap_or((true, false));
    let faction_skill = stats.skills.iter().find(|s| !matches!(s.id, 1 | 2 | 53 | 210));
    let jump_skill = stats.skills.iter().find(|s| s.id == 210 && s.level >= 1);
    for (tag, mut t, _color) in &mut texts {
        match tag.0 {
            HudTextKind::Level => t.0 = stats.level.to_string(),
            HudTextKind::HpText => t.0 = format!("{}/{}", stats.hp, stats.hp_max),
            HudTextKind::MpText => t.0 = format!("{}/{}", stats.mp, stats.mp_max),
            HudTextKind::SpText => t.0 = format!("{}/{}", stats.sp_smooth.round() as i32, stats.sp_max),
            HudTextKind::ExpText => t.0 = format!("{}/{}", stats.exp, stats.next_exp),
            HudTextKind::TargetTitle => {
                if let Some(ref tg) = ui_state.target {
                    t.0 = format!("{}  Lv.{}", tg.name, tg.level);
                }
            }
            HudTextKind::TargetHp => {
                if let Some(ref tg) = ui_state.target {
                    t.0 = format!("{}/{}", tg.hp.max(0), tg.hp_max);
                }
            }
            HudTextKind::Slot2Fallback => {
                t.0 = if faction_skill.is_some() { String::new() } else { "Lv10".to_string() };
            }
            HudTextKind::Slot3Fallback => {
                t.0 = if jump_skill.is_some() { String::new() } else { "Khinh".to_string() };
            }
        }
    }

    for (icon, mut img, mut vis) in &mut slot_icons {
        let skill = match icon.0 {
            0 => Some((53u16, 1)),
            1 => faction_skill.map(|s| (s.id, s.level)),
            2 => jump_skill.map(|s| (s.id, s.level)),
            _ => None,
        };
        if let Some((sid, lv)) = skill {
            if let Some(meta) = catalog.0.get(&sid) {
                if let Some(h) = load_icon(&files, &mut images, &mut icon_cache, &meta.icon) {
                    if img.image != h {
                        img.image = h;
                    }
                    img.color = if lv <= 0 {
                        Color::srgba(0.55, 0.55, 0.55, 0.9)
                    } else {
                        Color::WHITE
                    };
                    *vis = Visibility::Inherited;
                    continue;
                }
            }
        }
        *vis = Visibility::Hidden;
    }
}

pub fn sync_status_panel(
    f: Res<Form>,
    stats: Res<PlayerStats>,
    ui_state: Res<InGameUiState>,
    mut texts: Query<(&StatusTextTag, &mut Text, &mut TextColor)>,
) {
    if !f.in_game || !ui_state.status_open {
        return;
    }
    for (tag, mut t, mut color) in &mut texts {
        match tag.0 {
            StatusField::SummaryTop => {
                t.0 = format!("{} · {} · {} lượng", f.role, stats.title_name(), stats.cash);
            }
            StatusField::SummaryBot => {
                t.0 = format!("Ngũ hành: {} · Lv.{} · KN {}/{}", stats.series_name(), stats.level, stats.exp, stats.next_exp);
            }
            StatusField::AttrPts => {
                t.0 = format!("Điểm tiềm năng: {}", stats.attr_pts);
                color.0 = if stats.attr_pts > 0 { TEXT_GOLD } else { TEXT_MUTED };
            }
            StatusField::Strength => t.0 = format!("Sức mạnh {}", stats.strength),
            StatusField::Dexterity => t.0 = format!("Thân pháp {}", stats.dexterity),
            StatusField::Vitality => t.0 = format!("Sinh khí {}", stats.vitality),
            StatusField::Energy => t.0 = format!("Nội công {}", stats.energy),
            StatusField::CombatLine => {
                t.0 = format!("Công {}-{} · Chính xác {} · Né {} · Tốc độ {}", stats.dmg, stats.dmg_max.max(stats.dmg), stats.ar, stats.def, stats.run_speed);
            }
            StatusField::ResistLine => {
                t.0 = format!("PT {}% · Băng {}% · Lôi {}% · Hỏa {}% · Độc {}%", stats.rphy, stats.rcold, stats.rlight, stats.rfire, stats.rpois);
            }
        }
    }
}

pub const QUEST_LINE_SLOTS: usize = 14;

pub fn quest_personal_wrapped(notes: &str) -> Vec<String> {
    notes
        .lines()
        .flat_map(|l| crate::chat_ui::wrap_one_line(l, 375.0, 12.0))
        .collect()
}

pub fn quest_window(lines: &[String], scroll_from_bottom: usize) -> Vec<String> {
    let total = lines.len();
    let shown = QUEST_LINE_SLOTS.min(total);
    let back = scroll_from_bottom.min(total - shown);
    let end = total - back;
    lines[end - shown..end].to_vec()
}

pub const QUEST_EDITOR_LINES: usize = 13;

pub fn quest_editor_visible(draft: &str, preedit: &str) -> String {
    let full = format!("{draft}{preedit}|");
    let wrapped: Vec<String> = full
        .lines()
        .flat_map(|l| crate::chat_ui::wrap_one_line(l, 375.0, 12.0))
        .collect();
    let start = wrapped.len().saturating_sub(QUEST_EDITOR_LINES);
    wrapped[start..].join("\n")
}

pub fn quest_tab_lines(
    tab: usize,
    notes: &str,
    scroll_from_bottom: usize,
    task33: i32,
    t28: i32,
    t29: i32,
    t30: i32,
) -> Vec<String> {
    if tab == 1 {
        if notes.trim().is_empty() {
            vec!["Chưa có ghi chép cá nhân.".to_string()]
        } else {
            quest_window(&quest_personal_wrapped(notes), scroll_from_bottom)
        }
    } else {
        quest_lines(task33, t28, t29, t30)
    }
}

pub fn update_quest_scroll(
    keys: Res<ButtonInput<KeyCode>>,
    mut wheel: MessageReader<MouseWheel>,
    f: Res<Form>,
    chat: Res<crate::chat_ui::ChatState>,
    mut ui_state: ResMut<InGameUiState>,
    mut env_applied: Local<bool>,
) {
    if !f.in_game || !ui_state.quest_open || chat.notes_draft.is_some() {
        return;
    }
    if !*env_applied
        && !chat.notes.is_empty()
        && std::env::var_os("JX_OPEN_QUEST_SCROLL").is_some()
    {
        *env_applied = true;
        ui_state.quest_scroll = usize::MAX / 2;
    }
    for e in wheel.read() {
        if e.y > 0.0 {
            ui_state.quest_scroll = ui_state.quest_scroll.saturating_add(3);
        } else if e.y < 0.0 {
            ui_state.quest_scroll = ui_state.quest_scroll.saturating_sub(3);
        }
    }
    if keys.just_pressed(KeyCode::PageUp) {
        ui_state.quest_scroll = ui_state.quest_scroll.saturating_add(QUEST_LINE_SLOTS);
    }
    if keys.just_pressed(KeyCode::PageDown) {
        ui_state.quest_scroll = ui_state.quest_scroll.saturating_sub(QUEST_LINE_SLOTS);
    }
    if keys.just_pressed(KeyCode::Home) {
        ui_state.quest_scroll = usize::MAX / 2;
    }
    if keys.just_pressed(KeyCode::End) {
        ui_state.quest_scroll = 0;
    }
}

pub fn quest_lines(task33: i32, t28: i32, t29: i32, t30: i32) -> Vec<String> {
    let mut lines = Vec::new();
    lines.push(match task33 {
        0 => "Nhiệm vụ tân thủ: Gặp Võ Sư ở Ba Lăng Huyện (phí 50 lượng).".to_string(),
        2 => "Giai đoạn 1: Đánh bại Mộc Cọc.".to_string(),
        4 => "Giai đoạn 2: Đánh bại Bao Cát.".to_string(),
        6 => "Giai đoạn 3: Đánh bại Mộc Nhân.".to_string(),
        v if v >= 10 => "Hoàn thành nhiệm vụ tân thủ: đã học Khinh Công.".to_string(),
        v => format!("Nhiệm vụ tân thủ: giai đoạn {v}."),
    });
    for (label, cur) in [("Mộc Cọc", t28), ("Bao Cát", t29), ("Mộc Nhân", t30)] {
        let done = if cur >= 50 { " ✓" } else { "" };
        lines.push(format!("{label}: {}/50{done}", cur.min(50).max(0)));
    }
    if task33 >= 10 {
        lines.push("Khinh Công (210): Space/chuột phải để nhảy.".to_string());
    }
    lines
}

fn skill_detail(stats: &PlayerStats, catalog: &SkillCatalog) -> (String, String) {
    match stats
        .skills
        .iter()
        .find(|s| s.id == stats.active_skill)
        .or_else(|| stats.skills.first())
    {
        None => (String::new(), String::new()),
        Some(entry) => {
            let name = catalog
                .0
                .get(&entry.id)
                .map(|m| m.name.as_str())
                .unwrap_or("Võ công");
            let sub = if matches!(entry.id, 1 | 2 | 53) {
                "Chiêu cơ bản · Không thể cộng điểm".to_string()
            } else if entry.id == 210 {
                "Khinh công · Tốn nội 1 · Chuột phải / Space để nhảy".to_string()
            } else if entry.id == 45 {
                format!("Tuyệt học Đường Môn · Tốn nội 4 · Cần Lv.{}", entry.req_level)
            } else {
                format!("Võ công môn phái · Cần Lv.{}", entry.req_level)
            };
            (
                format!("{name} Lv.{}/{}", entry.level, entry.max_level),
                sub,
            )
        }
    }
}

pub fn sync_skills_panel(
    f: Res<Form>,
    stats: Res<PlayerStats>,
    mut ui_state: ResMut<InGameUiState>,
    catalog: Res<SkillCatalog>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    mut icon_cache: Local<HashMap<String, Handle<Image>>>,
    mut rows: Query<(&SkillRow, &mut Node)>,
    mut row_icons: Query<(&SkillRowIcon, &mut ImageNode), Without<SkillRow>>,
    mut panel_texts: Query<(&SkillPanelText, &mut Text), Without<SkillRow>>,
) {
    if !f.in_game || !ui_state.skills_open {
        return;
    }

    let pages = skill_page_count(stats.skills.len());
    if ui_state.skills_page >= pages {
        ui_state.skills_page = pages - 1;
    }
    let start = skill_page_start(stats.skills.len(), ui_state.skills_page);

    for (row, mut node) in &mut rows {
        node.display = if start + row.0 < stats.skills.len() {
            Display::Flex
        } else {
            Display::None
        };
    }

    for (icon, mut img) in &mut row_icons {
        let Some(entry) = stats.skills.get(start + icon.0) else { continue };
        let Some(meta) = catalog.0.get(&entry.id) else { continue };
        if let Some(h) = load_icon(&files, &mut images, &mut icon_cache, &meta.icon) {
            if img.image != h {
                img.image = h;
            }
        }
        img.color = if entry.level <= 0 {
            Color::srgba(0.55, 0.55, 0.55, 0.9)
        } else {
            Color::WHITE
        };
    }

    let (detail_title, detail_sub) = skill_detail(&stats, &catalog);
    for (pt, mut t) in &mut panel_texts {
        match pt.0 {
            SkillPanelField::Points => t.0 = format!("Điểm KN: {}", stats.skill_pts),
            SkillPanelField::DetailTitle => t.0 = detail_title.clone(),
            SkillPanelField::DetailSub => t.0 = detail_sub.clone(),
            SkillPanelField::PageLabel => t.0 = format!("Trang {}/{}", ui_state.skills_page + 1, pages),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn f9_add_exp_requires_dev_flag() {
        assert_eq!(f9_add_exp(true, false, 1000), None);
        assert_eq!(f9_add_exp(false, true, 1000), None);
        assert_eq!(f9_add_exp(true, true, 1000), Some(500));
        assert_eq!(f9_add_exp(true, true, 10), Some(50));
    }

    #[test]
    fn quest_tab_lines_switches_views() {
        let system = quest_tab_lines(0, "", 0, 2, 10, 0, 0);
        assert!(system[0].contains("Giai đoạn 1"), "{}", system[0]);
        assert_eq!(system[1], "Mộc Cọc: 10/50");
        let personal_empty = quest_tab_lines(1, "", 0, 2, 10, 0, 0);
        assert_eq!(personal_empty, vec!["Chưa có ghi chép cá nhân.".to_string()]);
        let personal = quest_tab_lines(1, "Đánh Mộc Cọc\nquay lại Võ Sư", 0, 2, 10, 0, 0);
        assert_eq!(personal, vec!["Đánh Mộc Cọc".to_string(), "quay lại Võ Sư".to_string()]);
        let long_notes: Vec<String> = (0..20).map(|i| format!("dòng {i}")).collect();
        let joined = long_notes.join("\n");
        let shown = quest_tab_lines(1, &joined, 0, 0, 0, 0, 0);
        assert_eq!(shown.len(), QUEST_LINE_SLOTS);
        assert_eq!(shown[0], "dòng 6");
        assert_eq!(shown[QUEST_LINE_SLOTS - 1], "dòng 19");
        let scrolled = quest_tab_lines(1, &joined, 3, 0, 0, 0, 0);
        assert_eq!(scrolled[0], "dòng 3");
        assert_eq!(scrolled[QUEST_LINE_SLOTS - 1], "dòng 16");
        let clamped = quest_tab_lines(1, &joined, 999, 0, 0, 0, 0);
        assert_eq!(clamped[0], "dòng 0");
        assert_eq!(clamped[QUEST_LINE_SLOTS - 1], "dòng 13");
        assert_eq!(quest_tab_lines(9, "", 0, 0, 0, 0, 0), quest_lines(0, 0, 0, 0));
    }

    #[test]
    fn quest_editor_visible_tail_window() {
        let draft: Vec<String> = (0..20).map(|i| format!("dòng {i}")).collect();
        let visible = quest_editor_visible(&draft.join("\n"), "");
        let lines: Vec<&str> = visible.lines().collect();
        assert_eq!(lines.len(), QUEST_EDITOR_LINES);
        assert_eq!(lines[0], "dòng 7");
        assert!(lines[QUEST_EDITOR_LINES - 1].ends_with("dòng 19|"));
        assert_eq!(quest_editor_visible("", ""), "|");
        assert_eq!(quest_editor_visible("ngắn", "x"), "ngắnx|");
    }

    #[test]
    fn quest_lines_stages_and_counters() {
        let fresh = quest_lines(0, 0, 0, 0);
        assert!(fresh[0].contains("Võ Sư"), "{}", fresh[0]);
        assert_eq!(fresh[1], "Mộc Cọc: 0/50");
        assert_eq!(fresh.len(), 4);

        let mid = quest_lines(2, 37, 0, 0);
        assert!(mid[0].contains("Giai đoạn 1"), "{}", mid[0]);
        assert_eq!(mid[1], "Mộc Cọc: 37/50");

        let done_stage = quest_lines(4, 50, 50, 0);
        assert!(done_stage[0].contains("Giai đoạn 2"), "{}", done_stage[0]);
        assert_eq!(done_stage[2], "Bao Cát: 50/50 ✓");

        let finished = quest_lines(10, 50, 50, 50);
        assert!(finished[0].contains("Khinh Công"), "{}", finished[0]);
        assert!(finished.iter().any(|l| l.contains("Space")), "{finished:?}");

        let clamped = quest_lines(6, 99, 0, 0);
        assert_eq!(clamped[1], "Mộc Cọc: 50/50 ✓");
    }

    #[test]
    fn apply_stat_line_parses_quest_keys() {
        let mut stats = PlayerStats::default();
        stats.apply_stat_line("stat level=3 cash=250 task33=4 t28=50 t29=12 t30=0");
        assert_eq!(stats.task33, 4);
        assert_eq!(stats.task28, 50);
        assert_eq!(stats.task29, 12);
        assert_eq!(stats.task30, 0);
        assert_eq!(stats.cash, 250);
    }

    #[test]
    fn skill_pagination_cases() {
        assert_eq!(skill_page_count(0), 1);
        assert_eq!(skill_page_count(1), 1);
        assert_eq!(skill_page_count(25), 1);
        assert_eq!(skill_page_count(26), 2);
        assert_eq!(skill_page_count(50), 2);
        assert_eq!(skill_page_count(51), 3);
        assert_eq!(skill_page_start(26, 0), 0);
        assert_eq!(skill_page_start(26, 1), 25);
        assert_eq!(skill_page_start(26, 5), 25);
        assert_eq!(skill_page_start(0, 3), 0);
        assert_eq!(skill_global_index(1, 3), 28);
        assert_eq!(skill_global_index(0, 24), 24);
    }

    #[test]
    fn skill_detail_cases() {
        let catalog = SkillCatalog::default();
        let empty = PlayerStats::default();
        assert_eq!(skill_detail(&empty, &catalog), (String::new(), String::new()));

        let mut basic = PlayerStats::default();
        basic.skills = vec![SkillEntry { id: 53, level: 1, max_level: 20, req_level: 0 }];
        let (title, sub) = skill_detail(&basic, &catalog);
        assert_eq!(title, "Võ công Lv.1/20");
        assert_eq!(sub, "Chiêu cơ bản · Không thể cộng điểm");

        let mut jump = PlayerStats::default();
        jump.skills = vec![SkillEntry { id: 210, level: 1, max_level: 10, req_level: 0 }];
        let (_, sub) = skill_detail(&jump, &catalog);
        assert!(sub.starts_with("Khinh công"), "{sub}");

        let mut faction = PlayerStats::default();
        faction.skills = vec![SkillEntry { id: 45, level: 0, max_level: 20, req_level: 10 }];
        let (title, sub) = skill_detail(&faction, &catalog);
        assert!(title.contains("Lv.0/20"), "{title}");
        assert!(sub.contains("Cần Lv.10"), "{sub}");
    }

    #[test]
    fn scene_step_matches_original_walk_and_run_speeds() {
        // WalkSpeed = 5 @ 18 FPS => 90 scene/s (90 px/s E/W, 45 px/s screen N/S)
        let east_walk = scene_step(Vec2::new(1.0, 0.0), 5, 1.0);
        assert!((east_walk.x - 90.0).abs() < 0.01 && east_walk.y.abs() < 0.01);

        let south_walk = scene_step(Vec2::new(0.0, 2.0), 5, 1.0);
        assert!((south_walk.y - 90.0).abs() < 0.01 && south_walk.x.abs() < 0.01);
        assert!((south_walk.y * 0.5 - 45.0).abs() < 0.01);

        // RunSpeed = 10 @ 18 FPS => 180 scene/s
        let east_run = scene_step(Vec2::new(1.0, 0.0), 10, 1.0);
        assert!((east_run.x - 180.0).abs() < 0.01);
        let south_run = scene_step(Vec2::new(0.0, 2.0), 10, 1.0);
        assert!((south_run.y * 0.5 - 90.0).abs() < 0.01);
    }

    #[test]
    fn player_stats_parses_server_stat_line_and_loads_skills() {
        let mut st = PlayerStats::default();
        let lvl_first = st.apply_stat_line(
            "stat series=1 level=1 exp=0 next=100 hp=41 hpmax=41 mp=38 mpmax=38 sp=100 spmax=100 str=20 dex=35 vit=20 eng=25 attr=0 spoint=0 ws=5 rs=10 dmg=5 ar=112 def=8 rphy=-15 rcold=0 rlight=25 rfire=0 rpois=0 run=0 faction=none cash=0",
        );
        assert!(!lvl_first);
        assert_eq!(st.series_name(), "Mộc");
        assert_eq!(st.title_name(), "Tân thủ hệ Mộc");
        assert_eq!(st.hp_max, 41);
        assert_eq!(st.mp_max, 38);
        assert_eq!(st.dexterity, 35);

        let lvl_up = st.apply_stat_line(
            "stat series=1 level=2 exp=20 next=500 hp=44 hpmax=44 mp=40 mpmax=40 sp=101 spmax=101 str=20 dex=35 vit=20 eng=25 attr=5 spoint=1 ws=5 rs=10 dmg=5 ar=112 def=8 rphy=-15 rcold=0 rlight=25 rfire=0 rpois=0 run=0 faction=唐门 cash=10",
        );
        assert!(lvl_up);
        assert_eq!(st.level, 2);
        assert_eq!(st.attr_pts, 5);
        assert_eq!(st.skill_pts, 1);
        assert_eq!(st.title_name(), "Đường Môn");
        assert_eq!(st.cash, 10);

        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return;
        }
        let files = Files::scan(&root);
        let cat = SkillCatalog::load(&files);
        for id in [53u16, 1, 2, 210, 45, 63] {
            let meta = cat.0.get(&id).expect("skill meta present");
            assert!(files.find(&meta.icon).is_some(), "missing skill icon {}", meta.icon);
        }
    }
}
