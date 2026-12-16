//! Client equipment (10 worn slots) and personal bag (30 slots) window (`F4`).

use std::collections::HashMap;

use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::dialog_ui::DialogState;
use crate::files::Files;
use crate::hud_ui::{
    load_icon, spawn_ui_sprite, spawn_ui_sprite_full, txt_nowrap, InGameUiState, PlayerStats,
    UiBlocker, BG_BTN,
    BG_BTN_HOVER, BG_CARD, BG_CLOSE, BORDER_DIM, BORDER_GOLD, BORDER_GOLD_HI, TEXT_GOLD,
    TEXT_MAIN, TEXT_MUTED,
};
use crate::Form;

pub const EQUIP_SLOT_COUNT: usize = 10;
pub const BAG_CAPACITY: usize = 30;

pub const INV_PANEL_LEFT: f32 = 560.0;
pub const INV_PANEL_TOP: f32 = 40.0;
pub const INV_PANEL_W: f32 = 214.0;
pub const INV_PANEL_H: f32 = 474.0;
pub const INV_SPRITE_H: f32 = 454.0;
pub const INV_BAG_ORIGIN_X: f32 = 24.0;
pub const INV_BAG_ORIGIN_Y: f32 = 72.0;
pub const INV_BAG_CELL: f32 = 28.0;
pub const INV_EQUIP_ORIGIN_X: f32 = 24.0;
pub const INV_EQUIP_ORIGIN_Y: f32 = 216.0;
pub const INV_EQUIP_CELL: f32 = 32.0;
pub const INV_EQUIP_STEP_X: f32 = 34.0;
pub const INV_EQUIP_STEP_Y: f32 = 36.0;

pub const BOX_CAPACITY: usize = 60;
pub const BOX_PANEL_LEFT: f32 = 346.0;
pub const BOX_PANEL_TOP: f32 = 40.0;
pub const BOX_PANEL_W: f32 = 214.0;
pub const BOX_PANEL_H: f32 = 474.0;
pub const BOX_SPRITE_H: f32 = 454.0;
pub const BOX_GRID_ORIGIN_X: f32 = 35.0;
pub const BOX_GRID_ORIGIN_Y: f32 = 40.0;
pub const BOX_COLS: usize = 6;
pub const BOX_CELL: f32 = 24.0;

pub fn box_cell_pos(idx: usize) -> (f32, f32) {
    (
        BOX_GRID_ORIGIN_X + (idx % BOX_COLS) as f32 * BOX_CELL,
        BOX_GRID_ORIGIN_Y + (idx / BOX_COLS) as f32 * BOX_CELL,
    )
}

pub fn inv_bag_cell_pos(idx: usize) -> (f32, f32) {
    (
        INV_BAG_ORIGIN_X + (idx % 6) as f32 * INV_BAG_CELL,
        INV_BAG_ORIGIN_Y + (idx / 6) as f32 * INV_BAG_CELL,
    )
}

pub fn inv_equip_cell_pos(slot: usize) -> (f32, f32) {
    (
        INV_EQUIP_ORIGIN_X + (slot % 5) as f32 * INV_EQUIP_STEP_X,
        INV_EQUIP_ORIGIN_Y + (slot / 5) as f32 * INV_EQUIP_STEP_Y,
    )
}

const BORDER_BLUE: Color = Color::srgb_u8(90, 180, 255);
const BG_MAGIC: Color = Color::srgba(0.11, 0.16, 0.25, 0.96);
const BG_TOOLTIP: Color = Color::srgba(0.05, 0.04, 0.04, 0.96);
const TEXT_BLUE: Color = Color::srgb_u8(116, 199, 255);
const TEXT_HIDDEN_OFF: Color = Color::srgb_u8(105, 120, 145);
const TEXT_RED: Color = Color::srgb_u8(245, 92, 92);
const TEXT_JADE: Color = Color::srgb_u8(140, 224, 165);

pub const EQUIP_SLOT_LABELS: [&str; EQUIP_SLOT_COUNT] = [
    "Mũ",
    "Dây chuyền",
    "Vũ khí",
    "Áo",
    "Đai lưng",
    "Bao tay",
    "Nhẫn 1",
    "Nhẫn 2",
    "Ngọc bội",
    "Giày",
];

const ACTIVATED_BY: [[usize; 2]; EQUIP_SLOT_COUNT] = [
    [3, 1], // 0 Mũ         <- Áo, Dây chuyền
    [4, 7], // 1 Dây chuyền <- Đai lưng, Nhẫn 2
    [1, 3], // 2 Vũ khí     <- Dây chuyền, Áo
    [7, 4], // 3 Áo         <- Nhẫn 2, Đai lưng
    [8, 5], // 4 Đai lưng   <- Ngọc bội, Bao tay
    [9, 6], // 5 Bao tay    <- Giày, Nhẫn 1
    [2, 0], // 6 Nhẫn 1     <- Vũ khí, Mũ
    [5, 8], // 7 Nhẫn 2     <- Bao tay, Ngọc bội
    [9, 6], // 8 Ngọc bội   <- Giày, Nhẫn 1
    [2, 0], // 9 Giày       <- Vũ khí, Mũ
];

pub fn series_name(s: u8) -> &'static str {
    match s {
        0 => "Kim",
        1 => "Mộc",
        2 => "Thủy",
        3 => "Hỏa",
        _ => "Thổ",
    }
}

pub fn series_color(s: u8) -> Color {
    match s {
        0 => Color::srgb_u8(255, 226, 118), // Kim
        1 => Color::srgb_u8(118, 232, 134), // Mộc
        2 => Color::srgb_u8(102, 198, 255), // Thủy
        3 => Color::srgb_u8(255, 122, 92),  // Hỏa
        _ => Color::srgb_u8(216, 180, 118), // Thổ
    }
}

pub fn accrued_by(dst: u8) -> u8 {
    match dst {
        0 => 4,
        1 => 2,
        2 => 0,
        3 => 1,
        4 => 3,
        _ => 0,
    }
}

/// Equipment details are 0..=9; anything above (e.g. `TownPortal.txt` rows) is used, not worn.
pub fn is_equippable_detail(detail: u8) -> bool {
    detail <= 9
}

pub fn bag_click_equips(item: &ClientItem) -> bool {
    let icon = item.icon.to_ascii_lowercase();
    is_equippable_detail(item.detail)
        && !icon.starts_with(r"\spr\item\medecine\")
        && !icon.ends_with(r"\special\月饼.spr")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemClickAction {
    Use(u32),
    Equip(u32),
    BoxPut(u32),
    BoxGet(u32),
}

pub fn bag_click_action(item: &ClientItem, box_open: bool) -> ItemClickAction {
    if box_open {
        ItemClickAction::BoxPut(item.uid)
    } else if bag_click_equips(item) {
        ItemClickAction::Equip(item.uid)
    } else {
        ItemClickAction::Use(item.uid)
    }
}

pub fn box_click_action(item: &ClientItem) -> ItemClickAction {
    ItemClickAction::BoxGet(item.uid)
}

pub fn equip_slot_for_detail(detail: u8) -> usize {
    match detail {
        0 | 1 => 2,
        2 => 3,
        3 => 6,
        4 => 1,
        5 => 9,
        6 => 4,
        7 => 0,
        8 => 5,
        9 => 8,
        _ => 0,
    }
}

pub fn format_magic_line(attr_id: u16, val: i32) -> String {
    match attr_id {
        42 => format!("Giảm yêu cầu trang bị -{val}%"),
        43 => "Không thể phá hủy".into(),
        58 => format!("Bỏ qua né tránh đối phương {val}%"),
        85 => format!("Sinh lực tối đa +{val}"),
        88 => format!("Phục hồi sinh lực +{val}"),
        89 => format!("Nội lực tối đa +{val}"),
        92 => format!("Phục hồi nội lực +{val}"),
        93 => format!("Thể lực tối đa +{val}"),
        96 => format!("Phục hồi thể lực +{val}"),
        97 => format!("Sức mạnh +{val}"),
        98 => format!("Thân pháp +{val}"),
        99 => format!("Sinh khí +{val}"),
        101 => format!("Kháng độc +{val}%"),
        102 => format!("Kháng hỏa +{val}%"),
        103 => format!("Kháng lôi +{val}%"),
        104 => format!("Phòng thủ vật lý +{val}%"),
        105 => format!("Kháng băng +{val}%"),
        106 => format!("Thời gian làm chậm -{val}%"),
        108 => format!("Thời gian trúng độc -{val}%"),
        110 => format!("Thời gian choáng -{val}%"),
        111 => format!("Tốc độ di chuyển +{val}%"),
        112 => format!("Tầm nhìn ban đêm +{val}"),
        113 => format!("Thời gian phục hồi +{val}%"),
        114 => format!("Kháng tất cả +{val}%"),
        115 => format!("Tốc độ xuất chiêu +{val}%"),
        117 => format!("Phản đòn cận chiến +{val}"),
        121 => format!("Sát thương vật lý +{val}"),
        122 => format!("Hỏa sát ngoại công +{val}"),
        123 => format!("Băng sát ngoại công +{val}"),
        124 => format!("Lôi sát ngoại công +{val}"),
        125 => format!("Độc sát ngoại công +{val}"),
        126 => format!("Sát thương vật lý +{val}%"),
        134 => format!("Chuyển hóa sát thương thành nội lực +{val}%"),
        135 => format!("May mắn +{val}%"),
        136 => format!("Hút sinh lực {val}%"),
        137 => format!("Hút nội lực {val}%"),
        139 => format!("Kỹ năng vốn có +{val}"),
        140 => format!("Kỹ năng hệ Kim +{val}"),
        141 => format!("Kỹ năng hệ Mộc +{val}"),
        142 => format!("Kỹ năng hệ Thủy +{val}"),
        143 => format!("Kỹ năng hệ Hỏa +{val}"),
        144 => format!("Kỹ năng hệ Thổ +{val}"),
        150 => format!("Né tránh +{val}%"),
        166 => format!("Độ chính xác +{val}"),
        _ => format!("Thuộc tính ({attr_id}) +{val}"),
    }
}

#[derive(Clone, Debug)]
pub struct ClientItem {
    pub uid: u32,
    pub detail: u8,
    pub particular: u8,
    pub series: u8,
    pub level: i32,
    pub req_level: i32,
    pub req_sex: Option<u8>,
    pub quality: u8,
    pub active_count: u8,
    pub min_dmg: i32,
    pub max_dmg: i32,
    pub defense: i32,
    pub price: i32,
    pub magic: Vec<(u16, i32)>,
    pub icon: String,
    pub name: String,
}

impl ClientItem {
    pub fn parse_fields(p: &[&str]) -> Option<Self> {
        if p.len() < 16 {
            return None;
        }
        let n = |i: usize| p[i].parse::<i32>().ok();
        let uid = p[0].parse::<u32>().ok()?;
        let detail = n(1)?.clamp(0, 255) as u8;
        let particular = n(2)?.clamp(0, 255) as u8;
        let series = n(3)?.clamp(0, 4) as u8;
        let req_sex = match n(6)? {
            0 => Some(0),
            1 => Some(1),
            _ => None,
        };
        let price = n(12)?.max(0);
        let magic = if p[13] == "none" {
            Vec::new()
        } else {
            p[13]
                .split(',')
                .filter_map(|tok| {
                    let (a, v) = tok.split_once(':')?;
                    Some((a.parse::<u16>().ok()?, v.parse::<i32>().ok()?))
                })
                .collect()
        };
        let icon_raw = p[14];
        let icon = if icon_raw == "none" {
            String::new()
        } else {
            icon_raw.to_string()
        };
        let name = p[15..].join(" ").replace('_', " ");
        Some(Self {
            uid,
            detail,
            particular,
            series,
            level: n(4)?,
            req_level: n(5)?,
            req_sex,
            quality: n(7)?.clamp(0, 3) as u8,
            active_count: n(8)?.clamp(0, 3) as u8,
            min_dmg: n(9)?,
            max_dmg: n(10)?,
            defense: n(11)?,
            price,
            magic,
            icon,
            name,
        })
    }

    pub fn req_sex_label(&self) -> Option<&'static str> {
        match self.req_sex {
            Some(0) => Some("Nam"),
            Some(1) => Some("Nữ"),
            _ => None,
        }
    }

    pub fn base_stats_line(&self) -> String {
        let mut s = Vec::new();
        if self.max_dmg > 0 {
            s.push(format!("Sát thương {}-{}", self.min_dmg, self.max_dmg));
        }
        if self.defense > 0 {
            s.push(format!("Né tránh +{}", self.defense));
        }
        s.join(" · ")
    }

    pub fn stats_summary(&self) -> String {
        let mut s = Vec::new();
        if self.max_dmg > 0 {
            s.push(format!("ST {}-{}", self.min_dmg, self.max_dmg));
        }
        if self.defense > 0 {
            s.push(format!("Né +{}", self.defense));
        }
        if !self.magic.is_empty() {
            let vis = (self.magic.len() + 1) / 2;
            let hid = self.magic.len() / 2;
            s.push(format!("{vis} hiện/{hid} ẩn"));
        }
        s.push(format!("Hệ {}", series_name(self.series)));
        s.push(format!("Cần Lv.{}", self.req_level));
        if let Some(sex_lbl) = self.req_sex_label() {
            s.push(sex_lbl.to_string());
        }
        s.join(" · ")
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InvSlotRef {
    Equip(usize),
    Bag(usize),
}

#[derive(Resource, Default)]
pub struct InventoryState {
    pub equipped: [Option<ClientItem>; EQUIP_SLOT_COUNT],
    pub bag: Vec<ClientItem>,
    pub incoming_eq: [Option<ClientItem>; EQUIP_SLOT_COUNT],
    pub incoming_bag: Vec<ClientItem>,
    pub hovered: Option<InvSlotRef>,
    pub selected_bag_uid: Option<u32>,
    pub pending_equip: Option<u32>,
    pub pending_use: Option<u32>,
    pub pending_unequip: Option<usize>,
    pub pending_drop: Option<u32>,
    pub box_open: bool,
    pub box_cash: i64,
    pub box_items: Vec<ClientItem>,
    pub box_ready: bool,
    pub box_hovered: Option<usize>,
    pub pending_box_put: Option<u32>,
    pub pending_box_get: Option<u32>,
    pub pending_box_cash_put: Option<i32>,
    pub pending_box_cash_get: Option<i32>,
}

impl InventoryState {
    pub fn apply_box_protocol_line(&mut self, msg: &str) -> bool {
        if let Some(rest) = msg.strip_prefix("box ") {
            let Ok(cash) = rest.trim().parse::<i64>() else {
                return false;
            };
            self.box_open = true;
            self.box_cash = cash.max(0);
            self.box_items.clear();
            self.box_ready = false;
            self.box_hovered = None;
            return true;
        }
        if let Some(rest) = msg.strip_prefix("boxitem ") {
            let fields: Vec<&str> = rest.split_whitespace().collect();
            if fields.len() < 17 {
                return false;
            }
            let Ok(idx) = fields[0].parse::<usize>() else {
                return false;
            };
            let Some(item) = ClientItem::parse_fields(&fields[1..]) else {
                return false;
            };
            if !self.box_open {
                return false;
            }
            if idx < self.box_items.len() {
                self.box_items[idx] = item;
            } else {
                self.box_items.push(item);
            }
            return true;
        }
        if msg == "box_end" {
            if self.box_open {
                self.box_ready = true;
            }
            return true;
        }
        if msg.starts_with("dlg_text ")
            || msg == "dlg_end"
            || msg == "dlg_close"
            || msg.starts_with("warp ")
        {
            self.close_box();
        }
        false
    }

    pub fn close_box(&mut self) {
        self.box_open = false;
        self.box_cash = 0;
        self.box_items.clear();
        self.box_ready = false;
        self.box_hovered = None;
        self.pending_box_put = None;
        self.pending_box_get = None;
        self.pending_box_cash_put = None;
        self.pending_box_cash_get = None;
    }

    pub fn request_box_put(&mut self, uid: u32) -> bool {
        if !self.box_open {
            return false;
        }
        self.pending_box_put = Some(uid);
        true
    }

    pub fn request_box_get(&mut self, uid: u32) -> bool {
        if !self.box_open {
            return false;
        }
        self.pending_box_get = Some(uid);
        true
    }

    pub fn request_box_cash_put(&mut self, cash: i32) -> bool {
        if !self.box_open || cash <= 0 {
            return false;
        }
        self.pending_box_cash_put = Some(cash);
        true
    }

    pub fn request_box_cash_get(&mut self) -> bool {
        if !self.box_open || self.box_cash <= 0 || self.box_cash > i32::MAX as i64 {
            return false;
        }
        self.pending_box_cash_get = Some(self.box_cash as i32);
        true
    }

    pub fn take_box_commands(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(uid) = self.pending_box_put.take() {
            out.push(format!("boxput {uid}"));
        }
        if let Some(uid) = self.pending_box_get.take() {
            out.push(format!("boxget {uid}"));
        }
        if let Some(amt) = self.pending_box_cash_put.take() {
            out.push(format!("boxcashput {amt}"));
        }
        if let Some(amt) = self.pending_box_cash_get.take() {
            out.push(format!("boxcashget {amt}"));
        }
        out
    }
}

#[derive(Component)]
pub struct InventoryPanel;

#[derive(Component)]
pub struct InvCloseBtn;

#[derive(Component)]
pub struct InvDropBtn;

#[derive(Component)]
pub struct InvStatusBtn;

#[derive(Component)]
pub struct InvEquipSlotBtn(pub usize);

#[derive(Component)]
pub struct InvBagSlotBtn(pub usize);

#[derive(Component)]
pub struct InvEquipIcon(pub usize);

#[derive(Component)]
pub struct InvBagIcon(pub usize);

#[derive(Component)]
pub struct InvEquipLabel(pub usize);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InvTextKind {
    BagHeader,
    Money,
    TipTitle,
    TipStats,
}

#[derive(Component)]
pub struct InvTextTag(pub InvTextKind);

#[derive(Component)]
pub struct InvTooltipPanel;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InvTipLineKind {
    Title,
    Series,
    Base,
    Req,
    Magic(usize),
    ActiveHint,
}

#[derive(Component)]
pub struct InvTipLine(pub InvTipLineKind);

#[derive(Component)]
pub struct BoxPanel;

#[derive(Component)]
pub struct BoxSlotBtn(pub usize);

#[derive(Component)]
pub struct BoxSlotIcon(pub usize);

#[derive(Component)]
pub struct BoxCashPutBtn;

#[derive(Component)]
pub struct BoxCashGetBtn;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BoxTextKind {
    Header,
    Cash,
    PlayerCash,
    Info,
    Hint,
}

#[derive(Component)]
pub struct BoxTextTag(pub BoxTextKind);

fn spawn_box_text(
    panel: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    kind: BoxTextKind,
    top: f32,
    size: f32,
    color: Color,
) {
    panel.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(24.0),
            top: Val::Px(top),
            width: Val::Px(168.0),
            height: Val::Px(14.0),
            align_items: AlignItems::Center,
            overflow: Overflow::clip(),
            ..default()
        },
        Text::new(""),
        txt_nowrap(),
        TextFont { font: font.clone().into(), font_size: FontSize::Px(size), ..default() },
        TextColor(color),
        BoxTextTag(kind),
    ));
}

pub fn spawn_inventory_panel(
    commands: &mut Commands,
    font: Handle<Font>,
    open: bool,
    files: &Files,
    images: &mut Assets<Image>,
) {
    commands
        .spawn((
            crate::GameUi,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(INV_PANEL_LEFT),
                top: Val::Px(INV_PANEL_TOP),
                width: Val::Px(INV_PANEL_W),
                height: Val::Px(INV_PANEL_H),
                display: if open { Display::Flex } else { Display::None },
                ..default()
            },
            BackgroundColor(Color::NONE),
            GlobalZIndex(22),
            UiBlocker,
            InventoryPanel,
        ))
        .with_children(|panel| {
            spawn_ui_sprite_full(panel, files, images, "\\spr\\Ui3\\道具\\daojumianban.spr", 0.0, 0.0, INV_PANEL_W, INV_SPRITE_H);
            spawn_ui_sprite(panel, files, images, "\\spr\\Ui3\\道具\\yingliangtubiao.spr", 25.0, 353.0, 18.0, 14.0);

            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(24.0),
                    top: Val::Px(330.0),
                    width: Val::Px(168.0),
                    height: Val::Px(14.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Text::new("Hành trang (0/30)"),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(10.0), ..default() },
                TextColor(TEXT_GOLD),
                InvTextTag(InvTextKind::BagHeader),
            ));
            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(53.0),
                    top: Val::Px(353.0),
                    width: Val::Px(139.0),
                    height: Val::Px(14.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Text::new("0 lượng"),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(11.0), ..default() },
                TextColor(TEXT_GOLD),
                InvTextTag(InvTextKind::Money),
            ));

            for idx in 0..BAG_CAPACITY {
                let (left, top) = inv_bag_cell_pos(idx);
                panel
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(left),
                            top: Val::Px(top),
                            width: Val::Px(INV_BAG_CELL),
                            height: Val::Px(INV_BAG_CELL),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(4.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(BG_CARD),
                        BorderColor::all(BORDER_DIM),
                        InvBagSlotBtn(idx),
                    ))
                    .with_children(|cell| {
                        cell.spawn((
                            ImageNode::default(),
                            Node {
                                width: Val::Px(INV_BAG_CELL - 6.0),
                                height: Val::Px(INV_BAG_CELL - 6.0),
                                ..default()
                            },
                            Visibility::Hidden,
                            InvBagIcon(idx),
                        ));
                    });
            }

            for slot in 0..EQUIP_SLOT_COUNT {
                let (left, top) = inv_equip_cell_pos(slot);
                panel
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(left),
                            top: Val::Px(top),
                            width: Val::Px(INV_EQUIP_CELL),
                            height: Val::Px(INV_EQUIP_CELL),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(BG_CARD),
                        BorderColor::all(BORDER_DIM),
                        InvEquipSlotBtn(slot),
                    ))
                    .with_children(|cell| {
                        cell.spawn((
                            ImageNode::default(),
                            Node {
                                position_type: PositionType::Absolute,
                                width: Val::Px(24.0),
                                height: Val::Px(24.0),
                                ..default()
                            },
                            Visibility::Hidden,
                            InvEquipIcon(slot),
                        ));
                        cell.spawn((
                            Text::new(EQUIP_SLOT_LABELS[slot]),
                            TextLayout {
                                linebreak: LineBreak::WordBoundary,
                                ..default()
                            },
                            TextFont {
                                font: font.clone().into(),
                                font_size: FontSize::Px(8.0),
                                ..default()
                            },
                            TextColor(TEXT_MUTED),
                            Node {
                                width: Val::Px(30.0),
                                ..default()
                            },
                            InvEquipLabel(slot),
                        ));
                    });
            }

            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(24.0),
                    top: Val::Px(288.0),
                    width: Val::Px(168.0),
                    height: Val::Px(14.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Text::new("Di chuột vào trang bị để xem chỉ số"),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(11.0), ..default() },
                TextColor(TEXT_MAIN),
                InvTextTag(InvTextKind::TipTitle),
            ));
            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(24.0),
                    top: Val::Px(304.0),
                    width: Val::Px(114.0),
                    height: Val::Px(12.0),
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
                Text::new("Trái: Mặc/Tháo · Phải: Vứt"),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(10.0), ..default() },
                TextColor(TEXT_MUTED),
                InvTextTag(InvTextKind::TipStats),
            ));
            panel
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(144.0),
                        top: Val::Px(300.0),
                        width: Val::Px(60.0),
                        height: Val::Px(26.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BackgroundColor(BG_CLOSE),
                    BorderColor::all(BORDER_GOLD),
                    Visibility::Hidden,
                    InvDropBtn,
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("Vứt bỏ"),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                        TextColor(Color::WHITE),
                    ));
                });

            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(7.0),
                    top: Val::Px(394.0),
                    width: Val::Px(64.0),
                    height: Val::Px(28.0),
                    ..default()
                },
                UiBlocker,
            ));
            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(70.0),
                    top: Val::Px(394.0),
                    width: Val::Px(72.0),
                    height: Val::Px(28.0),
                    ..default()
                },
                InvStatusBtn,
            ));
            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(142.0),
                    top: Val::Px(394.0),
                    width: Val::Px(65.0),
                    height: Val::Px(28.0),
                    ..default()
                },
                InvCloseBtn,
            ));


        });


    // Floating VLTK visible/hidden magic attribute tooltip card (left of InventoryPanel)
    commands
        .spawn((
            crate::GameUi,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(414.0),
                top: Val::Px(160.0),
                width: Val::Px(268.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                padding: UiRect::all(Val::Px(10.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(9.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(BG_TOOLTIP),
            BorderColor::all(BORDER_GOLD),
            GlobalZIndex(30),
            InvTooltipPanel,
        ))
        .with_children(|tip| {
            let wrap = TextLayout {
                linebreak: LineBreak::WordBoundary,
                ..default()
            };
            tip.spawn((
                Text::new(""),
                wrap,
                TextFont { font: font.clone().into(), font_size: FontSize::Px(14.0), ..default() },
                TextColor(TEXT_MAIN),
                InvTipLine(InvTipLineKind::Title),
            ));
            tip.spawn((
                Text::new(""),
                wrap,
                TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                TextColor(TEXT_GOLD),
                InvTipLine(InvTipLineKind::Series),
            ));
            tip.spawn((
                Text::new(""),
                wrap,
                TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                TextColor(TEXT_MAIN),
                InvTipLine(InvTipLineKind::Base),
            ));
            tip.spawn((
                Text::new(""),
                wrap,
                TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                TextColor(TEXT_MAIN),
                InvTipLine(InvTipLineKind::Req),
            ));
            for idx in 0..6 {
                tip.spawn((
                    Text::new(""),
                    wrap,
                    TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                    TextColor(TEXT_BLUE),
                    InvTipLine(InvTipLineKind::Magic(idx)),
                ));
            }
            tip.spawn((
                Text::new(""),
                wrap,
                TextFont { font: font.clone().into(), font_size: FontSize::Px(11.0), ..default() },
                TextColor(TEXT_GOLD),
                InvTipLine(InvTipLineKind::ActiveHint),
            ));
        });

    commands
        .spawn((
            crate::GameUi,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(BOX_PANEL_LEFT),
                top: Val::Px(BOX_PANEL_TOP),
                width: Val::Px(BOX_PANEL_W),
                height: Val::Px(BOX_PANEL_H),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::NONE),
            GlobalZIndex(22),
            UiBlocker,
            BoxPanel,
        ))
        .with_children(|panel| {
            spawn_ui_sprite_full(
                panel,
                files,
                images,
                "\\spr\\Ui3\\道具\\daojumianban.spr",
                0.0,
                0.0,
                BOX_PANEL_W,
                BOX_SPRITE_H,
            );

            spawn_box_text(panel, &font, BoxTextKind::Header, 288.0, 10.0, TEXT_GOLD);
            spawn_box_text(panel, &font, BoxTextKind::Cash, 305.0, 10.0, TEXT_GOLD);
            spawn_box_text(panel, &font, BoxTextKind::PlayerCash, 321.0, 10.0, TEXT_GOLD);
            spawn_box_text(panel, &font, BoxTextKind::Info, 338.0, 10.0, TEXT_MAIN);
            spawn_box_text(panel, &font, BoxTextKind::Hint, 354.0, 9.0, TEXT_MUTED);

            for idx in 0..BOX_CAPACITY {
                let (left, top) = box_cell_pos(idx);
                panel
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(left),
                            top: Val::Px(top),
                            width: Val::Px(BOX_CELL),
                            height: Val::Px(BOX_CELL),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(3.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(BG_CARD),
                        BorderColor::all(BORDER_DIM),
                        BoxSlotBtn(idx),
                    ))
                    .with_children(|cell| {
                        cell.spawn((
                            ImageNode::default(),
                            Node {
                                width: Val::Px(BOX_CELL - 5.0),
                                height: Val::Px(BOX_CELL - 5.0),
                                ..default()
                            },
                            Visibility::Hidden,
                            BoxSlotIcon(idx),
                        ));
                    });
            }

            for (left, label, is_put) in [
                (18.0, "Cất hết tiền", true),
                (109.0, "Lấy hết tiền", false),
            ] {
                let mut btn = panel.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(left),
                        top: Val::Px(392.0),
                        width: Val::Px(86.0),
                        height: Val::Px(28.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BackgroundColor(BG_BTN),
                    BorderColor::all(BORDER_GOLD),
                ));
                if is_put {
                    btn.insert(BoxCashPutBtn);
                } else {
                    btn.insert(BoxCashGetBtn);
                }
                btn.with_children(|b| {
                    b.spawn((
                        Text::new(label),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(10.0), ..default() },
                        TextColor(TEXT_GOLD),
                    ));
                });
            }
        });
}

pub fn update_inventory_ui(
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    f: Res<Form>,
    audio: Res<Audio>,
    dialog: Res<DialogState>,
    chat: Res<crate::chat_ui::ChatState>,
    mut ui_state: ResMut<InGameUiState>,
    mut inv: ResMut<InventoryState>,
    close_q: Query<(&ComputedNode, &UiGlobalTransform), (With<InvCloseBtn>, Without<InvEquipSlotBtn>, Without<InvBagSlotBtn>, Without<InvDropBtn>)>,
    drop_btn_q: Query<(&ComputedNode, &UiGlobalTransform), (With<InvDropBtn>, Without<InvCloseBtn>, Without<InvEquipSlotBtn>, Without<InvBagSlotBtn>)>,
    eq_q: Query<(&InvEquipSlotBtn, &ComputedNode, &UiGlobalTransform), (Without<InvCloseBtn>, Without<InvBagSlotBtn>, Without<InvDropBtn>)>,
    bag_q: Query<(&InvBagSlotBtn, &ComputedNode, &UiGlobalTransform), (Without<InvCloseBtn>, Without<InvEquipSlotBtn>, Without<InvDropBtn>)>,
    status_q: Query<(&ComputedNode, &UiGlobalTransform), (With<InvStatusBtn>, Without<InvCloseBtn>, Without<InvBagSlotBtn>, Without<InvDropBtn>, Without<InvEquipSlotBtn>)>,
) {
    if !f.in_game || !ui_state.inventory_open || dialog.open || chat.input_open || chat.notes_draft.is_some() {
        inv.hovered = None;
        return;
    }

    let phys_cursor = win.iter().next().and_then(|w| w.physical_cursor_position());
    let mut new_hover = None;
    for (slot, cn, tf) in &eq_q {
        if cn.size.x > 0.0 && phys_cursor.is_some_and(|pt| cn.contains_point(*tf, pt)) {
            new_hover = Some(InvSlotRef::Equip(slot.0));
            break;
        }
    }
    if new_hover.is_none() {
        for (slot, cn, tf) in &bag_q {
            if cn.size.x > 0.0 && phys_cursor.is_some_and(|pt| cn.contains_point(*tf, pt)) {
                new_hover = Some(InvSlotRef::Bag(slot.0));
                break;
            }
        }
    }
    inv.hovered = new_hover;

    let left_click = mouse.just_released(MouseButton::Left);
    let right_click = mouse.just_released(MouseButton::Right);

    if left_click {
        if close_q
            .iter()
            .any(|(cn, tf)| cn.size.x > 0.0 && phys_cursor.is_some_and(|pt| cn.contains_point(*tf, pt)))
        {
            ui_state.inventory_open = false;
            audio.play_ui(UiSound::WndOpenClose);
            return;
        }
        if let Some(uid) = inv.selected_bag_uid {
            if drop_btn_q
                .iter()
                .any(|(cn, tf)| cn.size.x > 0.0 && phys_cursor.is_some_and(|pt| cn.contains_point(*tf, pt)))
            {
                inv.pending_drop = Some(uid);
                inv.selected_bag_uid = None;
                audio.play_ui(UiSound::PickPutItem);
                return;
            }
        }
        if status_q
            .iter()
            .any(|(cn, tf)| cn.size.x > 0.0 && phys_cursor.is_some_and(|pt| cn.contains_point(*tf, pt)))
        {
            ui_state.status_open = true;
            audio.play_ui(UiSound::WndOpenClose);
            return;
        }
        match inv.hovered {
            Some(InvSlotRef::Equip(slot)) if inv.equipped.get(slot).and_then(Option::as_ref).is_some() => {
                inv.pending_unequip = Some(slot);
                audio.play_ui(UiSound::PickPutItem);
            }
            Some(InvSlotRef::Bag(idx)) => {
                if let Some(action) = inv.bag.get(idx).map(|item| bag_click_action(item, inv.box_open)) {
                    inv.selected_bag_uid = Some(match action {
                        ItemClickAction::Use(uid)
                        | ItemClickAction::Equip(uid)
                        | ItemClickAction::BoxPut(uid)
                        | ItemClickAction::BoxGet(uid) => uid,
                    });
                    match action {
                        ItemClickAction::BoxPut(uid) => inv.pending_box_put = Some(uid),
                        ItemClickAction::Equip(uid) => inv.pending_equip = Some(uid),
                        ItemClickAction::Use(uid) => inv.pending_use = Some(uid),
                        ItemClickAction::BoxGet(_) => {}
                    }
                    audio.play_ui(UiSound::PickPutItem);
                }
            }
            _ => {}
        }
    } else if right_click {
        if let Some(InvSlotRef::Bag(idx)) = inv.hovered {
            if let Some(item) = inv.bag.get(idx) {
                inv.pending_drop = Some(item.uid);
                inv.selected_bag_uid = None;
                audio.play_ui(UiSound::PickPutItem);
            }
        }
    }
}

pub fn update_box_ui(
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    f: Res<Form>,
    audio: Res<Audio>,
    dialog: Res<DialogState>,
    chat: Res<crate::chat_ui::ChatState>,
    stats: Res<PlayerStats>,
    mut inv: ResMut<InventoryState>,
    cells_q: Query<(&BoxSlotBtn, &ComputedNode, &UiGlobalTransform), Without<BoxPanel>>,
    put_q: Query<(&ComputedNode, &UiGlobalTransform), (With<BoxCashPutBtn>, Without<BoxSlotBtn>)>,
    get_q: Query<(&ComputedNode, &UiGlobalTransform), (With<BoxCashGetBtn>, Without<BoxSlotBtn>)>,
) {
    if !f.in_game || !inv.box_open || dialog.open || chat.input_open || chat.notes_draft.is_some() {
        inv.box_hovered = None;
        return;
    }
    let phys_cursor = win.iter().next().and_then(|w| w.physical_cursor_position());
    let hit = |cn: &ComputedNode, tf: &UiGlobalTransform| {
        cn.size.x > 0.0 && phys_cursor.is_some_and(|pt| cn.contains_point(*tf, pt))
    };

    let mut hovered = None;
    for (cell, cn, tf) in &cells_q {
        if cell.0 < inv.box_items.len() && hit(cn, tf) {
            hovered = Some(cell.0);
            break;
        }
    }
    inv.box_hovered = hovered;

    if !mouse.just_released(MouseButton::Left) {
        return;
    }
    if put_q.iter().any(|(cn, tf)| hit(cn, tf)) {
        if inv.request_box_cash_put(stats.cash) {
            audio.play_ui(UiSound::PickPutItem);
        }
        return;
    }
    if get_q.iter().any(|(cn, tf)| hit(cn, tf)) {
        if inv.request_box_cash_get() {
            audio.play_ui(UiSound::PickPutItem);
        }
        return;
    }
    if let Some(idx) = hovered {
        let action = inv.box_items.get(idx).map(box_click_action);
        if let Some(ItemClickAction::BoxGet(uid)) = action {
            if inv.request_box_get(uid) {
                audio.play_ui(UiSound::PickPutItem);
            }
        }
    }
}

pub fn sync_box_ui(
    f: Res<Form>,
    stats: Res<PlayerStats>,
    inv: Res<InventoryState>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    mut icon_cache: Local<HashMap<String, Handle<Image>>>,
    mut panel_q: Query<&mut Node, With<BoxPanel>>,
    mut cells: Query<
        (&BoxSlotBtn, &mut Node, &mut BackgroundColor, &mut BorderColor),
        (Without<BoxPanel>, Without<BoxSlotIcon>, Without<BoxTextTag>, Without<BoxCashPutBtn>, Without<BoxCashGetBtn>),
    >,
    mut icons: Query<
        (&BoxSlotIcon, &mut ImageNode, &mut Visibility),
        (Without<BoxSlotBtn>, Without<BoxTextTag>, Without<BoxCashPutBtn>, Without<BoxCashGetBtn>),
    >,
    mut texts: Query<
        (&BoxTextTag, &mut Text, &mut TextColor),
        (Without<BoxSlotBtn>, Without<BoxSlotIcon>, Without<BoxCashPutBtn>, Without<BoxCashGetBtn>),
    >,
) {
    if !f.in_game {
        return;
    }
    let want_disp = if inv.box_open {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut panel_q {
        if node.display != want_disp {
            node.display = want_disp;
        }
    }
    if !inv.box_open {
        return;
    }

    for (cell, mut node, mut bg, mut border) in &mut cells {
        node.display = Display::Flex;
        let hot = inv.box_hovered == Some(cell.0);
        let item = inv.box_items.get(cell.0);
        bg.0 = if hot {
            BG_BTN_HOVER
        } else if let Some(it) = item {
            if it.quality > 0 { BG_MAGIC } else { BG_BTN }
        } else {
            BG_CARD
        };
        *border = BorderColor::all(if hot {
            BORDER_GOLD_HI
        } else if let Some(it) = item {
            if it.quality > 0 { BORDER_BLUE } else { BORDER_GOLD }
        } else {
            BORDER_DIM
        });
    }

    for (icon, mut img, mut vis) in &mut icons {
        let item = inv.box_items.get(icon.0);
        if let Some(h) = item.and_then(|it| load_icon(&files, &mut images, &mut icon_cache, &it.icon)) {
            if img.image != h {
                img.image = h;
            }
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    for (tag, mut t, mut color) in &mut texts {
        match tag.0 {
            BoxTextKind::Header => {
                t.0 = format!("Rương đồ ({}/{})", inv.box_items.len(), BOX_CAPACITY);
                color.0 = TEXT_GOLD;
            }
            BoxTextKind::Cash => {
                t.0 = format!("Rương: {} lượng", inv.box_cash);
                color.0 = TEXT_GOLD;
            }
            BoxTextKind::PlayerCash => {
                t.0 = format!("Ngân lượng: {}", stats.cash);
                color.0 = TEXT_GOLD;
            }
            BoxTextKind::Info => {
                if let Some(it) = inv.box_hovered.and_then(|i| inv.box_items.get(i)) {
                    t.0 = format!("{} (Cấp {})", it.name, it.level);
                    color.0 = if it.quality > 0 { TEXT_BLUE } else { TEXT_MAIN };
                } else if inv.box_items.is_empty() {
                    t.0 = "Rương trống.".to_string();
                    color.0 = TEXT_MUTED;
                } else {
                    t.0 = "Chạm vật phẩm để lấy ra khỏi rương".to_string();
                    color.0 = TEXT_MUTED;
                }
            }
            BoxTextKind::Hint => {
                t.0 = "Click túi để cất · Click rương để lấy".to_string();
                color.0 = TEXT_MUTED;
            }
        }
    }
}

pub fn sync_inventory_ui(
    f: Res<Form>,
    ui_state: Res<InGameUiState>,
    stats: Res<PlayerStats>,
    inv: Res<InventoryState>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    mut icon_cache: Local<HashMap<String, Handle<Image>>>,
    mut panel_q: Query<&mut Node, With<InventoryPanel>>,
    mut eq_btns: Query<(&InvEquipSlotBtn, &mut BackgroundColor, &mut BorderColor), (Without<InvBagSlotBtn>, Without<InvDropBtn>, Without<InventoryPanel>)>,
    mut bag_btns: Query<(&InvBagSlotBtn, &mut BackgroundColor, &mut BorderColor), (Without<InvEquipSlotBtn>, Without<InvDropBtn>, Without<InventoryPanel>)>,
    mut eq_icons: Query<(&InvEquipIcon, &mut ImageNode, &mut Visibility), (Without<InvBagIcon>, Without<InvTextTag>)>,
    mut bag_icons: Query<(&InvBagIcon, &mut ImageNode, &mut Visibility), (Without<InvEquipIcon>, Without<InvTextTag>)>,
    mut eq_labels: Query<(&InvEquipLabel, &mut Text, &mut TextColor), (Without<InvTextTag>, Without<InvEquipIcon>, Without<InvBagIcon>)>,
    mut texts: Query<(&InvTextTag, &mut Text, &mut TextColor), (Without<InvEquipLabel>, Without<InvEquipIcon>, Without<InvBagIcon>)>,
    mut drop_btn_vis: Query<&mut Visibility, (With<InvDropBtn>, Without<InvEquipIcon>, Without<InvBagIcon>)>,
) {
    if !f.in_game {
        return;
    }
    let want_disp = if ui_state.inventory_open {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut panel_q {
        if node.display != want_disp {
            node.display = want_disp;
        }
    }
    if !ui_state.inventory_open {
        return;
    }

    for (btn, mut bg, mut border) in &mut eq_btns {
        let hot = inv.hovered == Some(InvSlotRef::Equip(btn.0));
        let item = inv.equipped.get(btn.0).and_then(Option::as_ref);
        bg.0 = if let Some(it) = item {
            if hot {
                BG_BTN_HOVER
            } else if it.quality > 0 {
                BG_MAGIC
            } else {
                BG_BTN
            }
        } else if hot {
            BG_BTN_HOVER
        } else {
            BG_CARD
        };
        *border = BorderColor::all(if hot {
            BORDER_GOLD_HI
        } else if let Some(it) = item {
            if it.quality > 0 { BORDER_BLUE } else { BORDER_GOLD }
        } else {
            BORDER_DIM
        });
    }

    for (btn, mut bg, mut border) in &mut bag_btns {
        let hot = inv.hovered == Some(InvSlotRef::Bag(btn.0));
        let item = inv.bag.get(btn.0);
        let selected = item.is_some_and(|it| Some(it.uid) == inv.selected_bag_uid);
        bg.0 = if hot {
            BG_BTN_HOVER
        } else if let Some(it) = item {
            if it.quality > 0 { BG_MAGIC } else { BG_BTN }
        } else {
            BG_CARD
        };
        *border = BorderColor::all(if hot || selected {
            BORDER_GOLD_HI
        } else if let Some(it) = item {
            if it.quality > 0 { BORDER_BLUE } else { BORDER_GOLD }
        } else {
            BORDER_DIM
        });
    }

    for (icon, mut img, mut vis) in &mut eq_icons {
        let item = inv.equipped.get(icon.0).and_then(Option::as_ref);
        if let Some(h) = item.and_then(|it| load_icon(&files, &mut images, &mut icon_cache, &it.icon)) {
            if img.image != h {
                img.image = h;
            }
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    for (icon, mut img, mut vis) in &mut bag_icons {
        let item = inv.bag.get(icon.0);
        if let Some(h) = item.and_then(|it| load_icon(&files, &mut images, &mut icon_cache, &it.icon)) {
            if img.image != h {
                img.image = h;
            }
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    for (lbl, mut text, mut color) in &mut eq_labels {
        let item = inv.equipped.get(lbl.0).and_then(Option::as_ref);
        if let Some(it) = item {
            if !it.icon.is_empty() && icon_cache.contains_key(&it.icon) {
                text.0.clear();
            } else {
                text.0 = it.name.clone();
                color.0 = if it.quality > 0 { TEXT_BLUE } else { TEXT_MAIN };
            }
        } else {
            text.0 = EQUIP_SLOT_LABELS[lbl.0].to_string();
            color.0 = TEXT_MUTED;
        }
    }

    let inspected = match inv.hovered {
        Some(InvSlotRef::Equip(s)) => inv.equipped.get(s).and_then(Option::as_ref),
        Some(InvSlotRef::Bag(i)) => inv.bag.get(i),
        None => inv
            .selected_bag_uid
            .and_then(|uid| inv.bag.iter().find(|i| i.uid == uid)),
    };

    for (tag, mut t, mut color) in &mut texts {
        match tag.0 {
            InvTextKind::BagHeader => {
                t.0 = format!("Hành trang ({}/{})", inv.bag.len(), BAG_CAPACITY);
                color.0 = TEXT_GOLD;
            }
            InvTextKind::Money => {
                t.0 = format!("{} lượng", stats.cash);
                color.0 = TEXT_GOLD;
            }
            InvTextKind::TipTitle => {
                if let Some(it) = inspected {
                    let prefix = if inv.equipped.iter().flatten().any(|e| e.uid == it.uid) {
                        "[Đang mặc] "
                    } else {
                        ""
                    };
                    t.0 = format!("{prefix}{} (Cấp {})", it.name, it.level);
                    color.0 = if it.quality > 0 { TEXT_BLUE } else { TEXT_MAIN };
                } else {
                    t.0 = "Di chuột vào trang bị để xem chỉ số".to_string();
                    color.0 = TEXT_MAIN;
                }
            }
            InvTextKind::TipStats => {
                if let Some(it) = inspected {
                    t.0 = it.stats_summary();
                    color.0 = TEXT_GOLD;
                } else {
                    t.0 = "Trái: Mặc/Tháo · Phải: Vứt".to_string();
                    color.0 = TEXT_MUTED;
                }
            }
        }
    }

    let can_drop = inv
        .selected_bag_uid
        .is_some_and(|uid| inv.bag.iter().any(|i| i.uid == uid));
    for mut vis in &mut drop_btn_vis {
        *vis = if can_drop {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn sync_inventory_tooltip(
    f: Res<Form>,
    ui_state: Res<InGameUiState>,
    stats: Res<PlayerStats>,
    inv: Res<InventoryState>,
    mut tip_panel_q: Query<&mut Node, With<InvTooltipPanel>>,
    mut lines_q: Query<(&InvTipLine, &mut Node, &mut Text, &mut TextColor), Without<InvTooltipPanel>>,
) {
    let show_tip_env = std::env::var_os("JX_SHOW_TIP").is_some();
    let hovered_item: Option<(&ClientItem, Option<usize>)> = if f.in_game && ui_state.inventory_open {
        let by_cursor = match inv.hovered {
            Some(InvSlotRef::Equip(s)) => inv.equipped.get(s).and_then(Option::as_ref).map(|it| (it, Some(s))),
            Some(InvSlotRef::Bag(i)) => inv.bag.get(i).map(|it| (it, None)),
            None => None,
        };
        by_cursor.or_else(|| {
            if !show_tip_env {
                return None;
            }
            inv.equipped
                .iter()
                .enumerate()
                .find_map(|(s, o)| o.as_ref().map(|it| (it, Some(s))))
                .or_else(|| inv.bag.first().map(|it| (it, None)))
        })
    } else {
        None
    };

    let want_disp = if hovered_item.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut tip_panel_q {
        if node.display != want_disp {
            node.display = want_disp;
        }
    }

    let Some((item, worn_slot)) = hovered_item else {
        return;
    };

    let total_hidden = item.magic.len() / 2;
    let shown_hidden = if worn_slot.is_some() {
        (item.active_count as usize).min(total_hidden)
    } else {
        0
    };
    let need_series = accrued_by(item.series);
    let slot_idx = worn_slot.unwrap_or_else(|| equip_slot_for_detail(item.detail));
    let [act_a, act_b] = ACTIVATED_BY[slot_idx];
    let base_line = item.base_stats_line();

    for (tag, mut node, mut text, mut color) in &mut lines_q {
        match tag.0 {
            InvTipLineKind::Title => {
                node.display = Display::Flex;
                let prefix = if worn_slot.is_some() { "[Đang mặc] " } else { "" };
                text.0 = format!("{prefix}{} (Cấp {})", item.name, item.level);
                color.0 = if item.quality > 0 { TEXT_BLUE } else { TEXT_MAIN };
            }
            InvTipLineKind::Series => {
                node.display = Display::Flex;
                text.0 = format!("Ngũ hành: {}", series_name(item.series));
                color.0 = series_color(item.series);
            }
            InvTipLineKind::Base => {
                if base_line.is_empty() {
                    node.display = Display::None;
                } else {
                    node.display = Display::Flex;
                    text.0 = base_line.clone();
                    color.0 = TEXT_MAIN;
                }
            }
            InvTipLineKind::Req => {
                node.display = Display::Flex;
                let sex_mismatch = item.req_sex.is_some_and(|rs| stats.sex != rs as i32);
                text.0 = match item.req_sex_label() {
                    Some(sex_lbl) => format!("Yêu cầu cấp {} · Giới tính: {sex_lbl}", item.req_level),
                    None => format!("Yêu cầu cấp {}", item.req_level),
                };
                color.0 = if stats.level < item.req_level || sex_mismatch {
                    TEXT_RED
                } else {
                    TEXT_MAIN
                };
            }
            InvTipLineKind::Magic(idx) => {
                if let Some(&(attr_id, val)) = item.magic.get(idx) {
                    node.display = Display::Flex;
                    let is_hidden = (idx & 1) == 1;
                    let active = !is_hidden || (worn_slot.is_some() && (idx >> 1) < item.active_count as usize);
                    let line = format_magic_line(attr_id, val);
                    if active {
                        text.0 = line;
                        color.0 = TEXT_BLUE;
                    } else {
                        text.0 = format!("{line} (Ẩn)");
                        color.0 = TEXT_HIDDEN_OFF;
                    }
                } else {
                    node.display = Display::None;
                }
            }
            InvTipLineKind::ActiveHint => {
                if total_hidden == 0 {
                    node.display = Display::None;
                } else {
                    node.display = Display::Flex;
                    let self_match = if need_series == stats.series {
                        " / nhân vật"
                    } else {
                        ""
                    };
                    text.0 = format!(
                        "Kích ẩn ({shown_hidden}/{total_hidden}): Hệ {} ({}, {}{self_match})",
                        series_name(need_series),
                        EQUIP_SLOT_LABELS[act_a],
                        EQUIP_SLOT_LABELS[act_b],
                    );
                    color.0 = if shown_hidden >= total_hidden {
                        TEXT_JADE
                    } else {
                        TEXT_GOLD
                    };
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_equippable_detail_splits_gear_from_usable_items() {
        assert!((0..=9).all(is_equippable_detail));
        assert!(!is_equippable_detail(100));
    }

    #[test]
    fn parse_fields_preserves_town_portal_detail_above_equip_range() {
        let line = "500 100 0 0 1 1 -1 0 0 0 0 0 500 none \\spr\\item\\special\\Obj_TownPortal.spr 土地符";
        let fields: Vec<&str> = line.split_whitespace().collect();
        let item = ClientItem::parse_fields(&fields).expect("parse town portal");
        assert_eq!(item.uid, 500);
        assert_eq!(item.detail, 100);
        assert_eq!(item.particular, 0);
        assert_eq!(item.level, 1);
        assert_eq!(item.req_level, 1);
        assert_eq!(item.req_sex, None);
        assert_eq!(item.price, 500);
        assert!(item.magic.is_empty());
        assert_eq!(item.icon, "\\spr\\item\\special\\Obj_TownPortal.spr");
        assert_eq!(item.name, "土地符");
        assert!(!is_equippable_detail(item.detail));

        let gear = "42 9 3 0 1 1 0 1 1 0 0 36 100 none none Vòng";
        let fields: Vec<&str> = gear.split_whitespace().collect();
        let item = ClientItem::parse_fields(&fields).expect("parse gear detail 9");
        assert_eq!(item.detail, 9);
        assert!(is_equippable_detail(item.detail));
    }

    #[test]
    fn parse_fields_accepts_vietnamese_names_with_accents_and_underscores() {
        let line = "561 0 0 0 2 1 -1 0 0 0 0 0 100 none \\spr\\item\\medecine\\obj-potion01.spr Kim_Sáng_Dược_(trung)";
        let fields: Vec<&str> = line.split_whitespace().collect();
        let item = ClientItem::parse_fields(&fields).expect("parse accented name");
        assert_eq!(item.uid, 561);
        assert_eq!(item.price, 100);
        assert_eq!(item.name, "Kim Sáng Dược (trung)");

        let portal = "826 100 0 0 1 1 -1 0 0 0 0 0 500 none \\spr\\item\\special\\Obj_TownPortal.spr Thổ_địa_phù";
        let fields: Vec<&str> = portal.split_whitespace().collect();
        let item = ClientItem::parse_fields(&fields).expect("parse accented town portal");
        assert_eq!(item.name, "Thổ địa phù");

        let gear = "0 0 0 0 1 1 -1 0 0 4 7 0 100 none \\spr\\item\\equip\\closeweapon\\obj-sword01.spr Thiết_Trủy_thủ";
        let fields: Vec<&str> = gear.split_whitespace().collect();
        let item = ClientItem::parse_fields(&fields).expect("parse accented weapon");
        assert_eq!(item.name, "Thiết Trủy thủ");
        assert!(bag_click_equips(&item));
    }

    #[test]
    fn bag_click_uses_medicine_and_equips_gear() {
        let click = |line: &str| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            bag_click_equips(&ClientItem::parse_fields(&fields).expect("parse item"))
        };
        assert!(!click(r"7 0 0 0 1 1 -1 0 0 0 0 0 100 none \spr\item\medecine\obj-potion01.spr 金创药（小）"));
        assert!(!click(r"8 4 0 0 5 1 -1 0 0 0 0 0 100 none \spr\item\medecine\obj-potion27.spr 龙延化毒丹"));
        assert!(click(r"9 0 0 0 1 1 -1 0 0 0 0 0 100 none \spr\item\equip\closeweapon\obj-sword01.spr Kiếm"));
        assert!(click(r"10 2 3 0 1 1 0 0 0 0 0 36 100 none \spr\item\equip\armor\obj-ma-cloth01-1.spr 锁子甲"));
        assert!(!click(r"11 3 0 0 3 1 -1 0 0 0 0 0 100 none \spr\item\special\月饼.spr 月饼"));
        assert!(!click(r"12 100 0 0 1 1 -1 0 0 0 0 0 500 none \spr\item\special\Obj_TownPortal.spr 土地符"));
    }

    #[test]
    fn inventory_layout_matches_original_ini() {
        assert_eq!((INV_PANEL_LEFT, INV_PANEL_TOP, INV_PANEL_W, INV_PANEL_H), (560.0, 40.0, 214.0, 474.0));
        assert_eq!(INV_SPRITE_H, 454.0);
        assert!(394.0 + 28.0 <= INV_SPRITE_H);
        assert_eq!(inv_bag_cell_pos(0), (24.0, 72.0));
        assert_eq!(inv_bag_cell_pos(29), (164.0, 184.0));
        assert_eq!(inv_bag_cell_pos(29).0 + INV_BAG_CELL, 192.0);
        assert_eq!(inv_equip_cell_pos(0), (24.0, 216.0));
        assert_eq!(inv_equip_cell_pos(9), (160.0, 252.0));
        assert_eq!(inv_equip_cell_pos(9).0 + INV_EQUIP_CELL, 192.0);
    }

    #[test]
    fn parses_protocol_item_and_formats_evasion_and_hidden_lines() {
        let line = "42 2 3 0 1 1 0 1 1 0 0 36 100 85:20,101:15,150:25 \\spr\\item\\equip\\armor\\obj-ma-cloth01-1.spr 锁子甲";
        let fields: Vec<&str> = line.split_whitespace().collect();
        let item = ClientItem::parse_fields(&fields).expect("parse item");
        assert_eq!(item.uid, 42);
        assert_eq!(item.detail, 2);
        assert_eq!(item.particular, 3);
        assert_eq!(item.series, 0);
        assert_eq!(item.req_sex, Some(0));
        assert_eq!(item.req_sex_label(), Some("Nam"));
        assert_eq!(item.active_count, 1);
        assert_eq!(item.defense, 36);
        assert_eq!(item.magic, vec![(85, 20), (101, 15), (150, 25)]);
        assert_eq!(item.base_stats_line(), "Né tránh +36");
        assert_eq!(format_magic_line(150, 25), "Né tránh +25%");
        assert_eq!(series_name(accrued_by(0)), "Thổ");
    }

    #[test]
    fn box_protocol_lines_open_reset_fill_and_close_on_dialog_or_warp() {
        let item_a = r"42 2 3 0 1 1 0 1 1 0 0 36 100 85:20 \spr\item\equip\armor\obj.spr 锁子甲";
        let item_b = r"43 0 0 0 1 1 -1 0 0 0 0 0 100 none \spr\item\medecine\obj-potion01.spr 金创药";
        let mut st = InventoryState::default();
        assert!(!st.box_open);

        assert!(st.apply_box_protocol_line("box 123"));
        assert!(st.box_open);
        assert_eq!(st.box_cash, 123);
        assert!(st.box_items.is_empty());
        assert!(!st.box_ready);

        assert!(st.apply_box_protocol_line(&format!("boxitem 0 {item_a}")));
        assert!(st.apply_box_protocol_line(&format!("boxitem 1 {item_b}")));
        assert!(!st.box_ready);
        assert!(st.apply_box_protocol_line("box_end"));
        assert!(st.box_ready);
        assert_eq!(st.box_items.len(), 2);
        assert_eq!(st.box_items[0].uid, 42);
        assert_eq!(st.box_items[0].name, "锁子甲");
        assert_eq!(st.box_items[1].uid, 43);
        assert_eq!(st.box_items[1].name, "金创药");

        assert!(st.apply_box_protocol_line("box 0"));
        assert_eq!(st.box_cash, 0);
        assert!(st.box_items.is_empty());
        assert!(!st.box_ready);
        assert!(st.apply_box_protocol_line(&format!("boxitem 0 {item_b}")));
        assert_eq!(st.box_items.len(), 1);
        assert_eq!(st.box_items[0].uid, 43);
        assert!(st.apply_box_protocol_line("box_end"));

        assert!(!st.apply_box_protocol_line("dlg_text Xin chào"));
        assert!(!st.box_open);
        assert!(st.box_items.is_empty());
        assert!(!st.box_ready);

        assert!(st.apply_box_protocol_line("box 9"));
        assert!(st.box_open);
        assert!(!st.apply_box_protocol_line("warp 53 1 2"));
        assert!(!st.box_open);
        assert_eq!(st.box_cash, 0);
    }

    #[test]
    fn box_open_redirects_bag_click_and_box_click_requests_get() {
        let potion = r"7 0 0 0 1 1 -1 0 0 0 0 0 100 none \spr\item\medecine\obj-potion01.spr 金创药";
        let gear = r"9 0 0 0 1 1 -1 0 0 0 0 0 100 none \spr\item\equip\closeweapon\obj-sword01.spr Kiếm";
        let potion = ClientItem::parse_fields(&potion.split_whitespace().collect::<Vec<_>>()).expect("potion");
        let gear = ClientItem::parse_fields(&gear.split_whitespace().collect::<Vec<_>>()).expect("gear");

        assert_eq!(bag_click_action(&potion, true), ItemClickAction::BoxPut(7));
        assert_eq!(bag_click_action(&gear, true), ItemClickAction::BoxPut(9));
        assert_eq!(bag_click_action(&potion, false), ItemClickAction::Use(7));
        assert_eq!(bag_click_action(&gear, false), ItemClickAction::Equip(9));
        assert_eq!(box_click_action(&potion), ItemClickAction::BoxGet(7));
        assert_eq!(box_click_action(&gear), ItemClickAction::BoxGet(9));
    }

    #[test]
    fn box_cash_transfer_buttons_emit_positive_commands_only() {
        let mut st = InventoryState {
            box_open: true,
            box_cash: 250,
            ..Default::default()
        };
        assert!(!st.request_box_cash_put(0));
        assert!(!st.request_box_cash_put(-5));
        assert!(st.take_box_commands().is_empty());

        assert!(st.request_box_cash_put(400));
        assert_eq!(st.take_box_commands(), vec!["boxcashput 400".to_string()]);
        assert!(st.request_box_cash_get());
        assert_eq!(st.take_box_commands(), vec!["boxcashget 250".to_string()]);

        st.box_cash = 0;
        assert!(!st.request_box_cash_get());
        assert!(st.take_box_commands().is_empty());
        st.box_cash = i64::from(i32::MAX) + 1;
        assert!(!st.request_box_cash_get());
        assert!(st.take_box_commands().is_empty());

        st.box_cash = 5;
        assert!(st.request_box_put(42));
        assert!(st.request_box_get(43));
        assert_eq!(
            st.take_box_commands(),
            vec!["boxput 42".to_string(), "boxget 43".to_string()]
        );

        st.box_open = false;
        assert!(!st.request_box_put(1));
        assert!(!st.request_box_get(1));
        assert!(!st.request_box_cash_put(10));
    }
}
