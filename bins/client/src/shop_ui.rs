//! NPC shop window (`买卖界面`): buy goods from Lua `Sale(id)` catalog, sell bag items.

use std::collections::HashMap;

use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::dialog_ui::DialogState;
use crate::files::Files;
use crate::hud_ui::{
    load_icon, spawn_ui_sprite, spawn_ui_sprite_full, txt_nowrap, PlayerStats, UiBlocker, BG_CARD,
    BORDER_DIM, BORDER_GOLD, BORDER_GOLD_HI, TEXT_GOLD, TEXT_MUTED,
};
use crate::inv_ui::{
    equip_slot_for_detail, ClientItem, InventoryState, BAG_CAPACITY, EQUIP_SLOT_LABELS,
};
use crate::Form;

pub const SHOP_LEFT: f32 = 0.0;
pub const SHOP_TOP: f32 = 40.0;
pub const SHOP_W: f32 = 211.0;
pub const SHOP_H: f32 = 430.0;
pub const SHOP_GRID_X: f32 = 24.0;
pub const SHOP_GRID_Y: f32 = 72.0;
pub const SHOP_CELL: f32 = 28.0;
pub const SHOP_COLS: usize = 6;
pub const SHOP_GOODS_MAX: usize = 60;

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct ShopGood {
    pub tpl_idx: usize,
    pub detail: u8,
    pub particular: u8,
    pub level: i32,
    pub price: i32,
    pub req_level: i32,
    pub icon: String,
    pub name: String,
}

pub fn parse_goods_line(parts: &[&str]) -> Option<ShopGood> {
    if parts.len() < 9 || parts[0] != "goods" {
        return None;
    }
    Some(ShopGood {
        tpl_idx: parts[1].parse().ok()?,
        detail: parts[2].parse().ok()?,
        particular: parts[3].parse().ok()?,
        level: parts[4].parse().ok()?,
        price: parts[5].parse().ok()?,
        req_level: parts[6].parse().ok()?,
        icon: parts[7].to_string(),
        name: parts[8..].join(" ").replace('_', " "),
    })
}

#[derive(Resource, Default)]
pub struct ShopState {
    pub shop_id: i32,
    pub goods: Vec<ShopGood>,
    pub open: bool,
    pub sell_mode: bool,
    pub hovered_good: Option<usize>,
    pub hovered_bag: Option<usize>,
    pub pending_buy: Option<usize>,
    pub pending_sell: Option<u32>,
}

impl ShopState {
    pub fn begin_shop(&mut self, shop_id: i32) {
        self.shop_id = shop_id;
        self.goods.clear();
        self.hovered_good = None;
        self.hovered_bag = None;
    }

    pub fn finish_shop(&mut self) {
        self.open = true;
        self.sell_mode = false;
    }

    pub fn reset(&mut self) {
        self.shop_id = 0;
        self.goods.clear();
        self.open = false;
        self.sell_mode = false;
        self.hovered_good = None;
        self.hovered_bag = None;
        self.pending_buy = None;
        self.pending_sell = None;
    }
}

#[derive(Component)]
pub struct ShopPanel;

#[derive(Component)]
pub struct ShopGoodCell(pub usize);

#[derive(Component)]
pub struct ShopGoodIcon(pub usize);

#[derive(Component)]
pub struct ShopBagCell(pub usize);

#[derive(Component)]
pub struct ShopBagIcon(pub usize);

#[derive(Component)]
pub struct ShopBuyModeBtn;

#[derive(Component)]
pub struct ShopSellModeBtn;

#[derive(Component)]
pub struct ShopCloseBtn;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShopTextKind {
    Info,
    Cash,
}

#[derive(Component)]
pub struct ShopTextTag(pub ShopTextKind);

fn shop_cell_pos(idx: usize) -> (f32, f32) {
    (
        SHOP_GRID_X + (idx % SHOP_COLS) as f32 * SHOP_CELL,
        SHOP_GRID_Y + (idx / SHOP_COLS) as f32 * SHOP_CELL,
    )
}

#[derive(Clone, Copy)]
enum ShopBtnKind {
    Buy,
    Sell,
    Repair,
    Close,
}

fn spawn_shop_button(
    panel: &mut ChildSpawnerCommands,
    files: &Files,
    images: &mut Assets<Image>,
    left: f32,
    w: f32,
    vpath: &str,
    kind: ShopBtnKind,
) {
    let mut cmd = panel.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(left),
            top: Val::Px(370.0),
            width: Val::Px(w),
            height: Val::Px(28.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(1.5)),
            border_radius: BorderRadius::all(Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(Color::NONE),
        BorderColor::all(BORDER_DIM),
    ));
    match kind {
        ShopBtnKind::Buy => {
            cmd.insert(ShopBuyModeBtn);
        }
        ShopBtnKind::Sell => {
            cmd.insert(ShopSellModeBtn);
        }
        ShopBtnKind::Repair => {
            cmd.insert(UiBlocker);
        }
        ShopBtnKind::Close => {
            cmd.insert(ShopCloseBtn);
        }
    }
    cmd.with_children(|b| {
            if let Some(spr) = files.spr(vpath) {
                if let Some(img) = crate::files::frame_image(&spr, 0) {
                    b.spawn((
                        Node {
                            width: Val::Px(w - 3.0),
                            height: Val::Px(25.0),
                            ..default()
                        },
                        ImageNode::new(images.add(img)),
                    ));
                }
            }
        });
}

pub fn spawn_shop_panel(
    commands: &mut Commands,
    font: Handle<Font>,
    files: &Files,
    images: &mut Assets<Image>,
) {
    commands
        .spawn((
            crate::GameUi,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(SHOP_LEFT),
                top: Val::Px(SHOP_TOP),
                width: Val::Px(SHOP_W),
                height: Val::Px(SHOP_H),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::NONE),
            GlobalZIndex(23),
            UiBlocker,
            ShopPanel,
        ))
        .with_children(|panel| {
            spawn_ui_sprite_full(panel, files, images, "\\spr\\Ui3\\买卖\\买卖面板.spr", 0.0, 0.0, SHOP_W, SHOP_H);

            for idx in 0..SHOP_GOODS_MAX {
                let (left, top) = shop_cell_pos(idx);
                panel
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(left),
                            top: Val::Px(top),
                            width: Val::Px(SHOP_CELL),
                            height: Val::Px(SHOP_CELL),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(4.0)),
                            overflow: Overflow::clip(),
                            display: Display::None,
                            ..default()
                        },
                        BackgroundColor(BG_CARD),
                        BorderColor::all(BORDER_DIM),
                        ShopGoodCell(idx),
                    ))
                    .with_children(|cell| {
                        cell.spawn((
                            ImageNode::default(),
                            Node {
                                width: Val::Px(SHOP_CELL - 6.0),
                                height: Val::Px(SHOP_CELL - 6.0),
                                ..default()
                            },
                            Visibility::Hidden,
                            ShopGoodIcon(idx),
                        ));
                    });
            }

            for idx in 0..BAG_CAPACITY {
                let (left, top) = shop_cell_pos(idx);
                panel
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(left),
                            top: Val::Px(top),
                            width: Val::Px(SHOP_CELL),
                            height: Val::Px(SHOP_CELL),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(4.0)),
                            overflow: Overflow::clip(),
                            display: Display::None,
                            ..default()
                        },
                        BackgroundColor(BG_CARD),
                        BorderColor::all(BORDER_DIM),
                        ShopBagCell(idx),
                    ))
                    .with_children(|cell| {
                        cell.spawn((
                            ImageNode::default(),
                            Node {
                                width: Val::Px(SHOP_CELL - 6.0),
                                height: Val::Px(SHOP_CELL - 6.0),
                                ..default()
                            },
                            Visibility::Hidden,
                            ShopBagIcon(idx),
                        ));
                    });
            }

            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(24.0),
                    top: Val::Px(322.0),
                    width: Val::Px(168.0),
                    height: Val::Px(14.0),
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
                Text::new(""),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(10.0), ..default() },
                TextColor(TEXT_GOLD),
                ShopTextTag(ShopTextKind::Info),
            ));
            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(24.0),
                    top: Val::Px(336.0),
                    width: Val::Px(168.0),
                    height: Val::Px(14.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Text::new(""),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(10.0), ..default() },
                TextColor(TEXT_MUTED),
                ShopTextTag(ShopTextKind::Cash),
            ));

            for (left, w, vpath) in [
                (43.0, 10.0, "\\Spr\\Ui3\\买卖\\买卖面板－左.spr"),
                (165.0, 10.0, "\\Spr\\Ui3\\买卖\\买卖面板－右.spr"),
            ] {
                panel.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(left),
                        top: Val::Px(353.0),
                        width: Val::Px(w),
                        height: Val::Px(16.0),
                        ..default()
                    },
                    UiBlocker,
                ));
                spawn_ui_sprite(panel, files, images, vpath, left, 353.0, w, 16.0);
            }

            spawn_shop_button(panel, files, images, 7.0, 57.0, "\\Spr\\Ui3\\买卖\\买卖面板买.spr", ShopBtnKind::Buy);
            spawn_shop_button(panel, files, images, 63.0, 36.0, "\\Spr\\Ui3\\买卖\\买卖面板卖.spr", ShopBtnKind::Sell);
            spawn_shop_button(panel, files, images, 99.0, 43.0, "\\Spr\\Ui3\\买卖\\买卖面板修.spr", ShopBtnKind::Repair);
            spawn_shop_button(panel, files, images, 142.0, 65.0, "\\spr\\Ui3\\道具\\道具－关闭.spr", ShopBtnKind::Close);
        });
}

pub fn update_shop_ui(
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    f: Res<Form>,
    audio: Res<Audio>,
    dialog: Res<DialogState>,
    chat: Res<crate::chat_ui::ChatState>,
    net: Res<crate::Net>,
    mut shop: ResMut<ShopState>,
    inv: Res<InventoryState>,
    mut env_sent: Local<bool>,
    good_q: Query<(&ShopGoodCell, &ComputedNode, &UiGlobalTransform), Without<ShopBagCell>>,
    bag_q: Query<(&ShopBagCell, &ComputedNode, &UiGlobalTransform), Without<ShopGoodCell>>,
    buy_q: Query<(&ComputedNode, &UiGlobalTransform), With<ShopBuyModeBtn>>,
    sell_q: Query<(&ComputedNode, &UiGlobalTransform), With<ShopSellModeBtn>>,
    close_q: Query<(&ComputedNode, &UiGlobalTransform), With<ShopCloseBtn>>,
) {
    if !*env_sent && f.in_game {
        *env_sent = true;
        if let Some(v) = std::env::var_os("JX_OPEN_SHOP") {
            let id = v.to_string_lossy().parse::<i32>().unwrap_or(10);
            let _ = net.tx.send(format!("openshop {id}"));
        }
    }
    if !f.in_game || !shop.open || dialog.open || chat.input_open || chat.notes_draft.is_some() {
        shop.hovered_good = None;
        shop.hovered_bag = None;
        return;
    }

    let phys_cursor = win.iter().next().and_then(|w| w.physical_cursor_position());
    let hit = |cn: &ComputedNode, tf: &UiGlobalTransform| {
        cn.size.x > 0.0 && phys_cursor.is_some_and(|pt| cn.contains_point(*tf, pt))
    };

    shop.hovered_good = None;
    shop.hovered_bag = None;
    if !shop.sell_mode {
        for (cell, cn, tf) in &good_q {
            if cell.0 < shop.goods.len() && hit(cn, tf) {
                shop.hovered_good = Some(cell.0);
                break;
            }
        }
    } else {
        for (cell, cn, tf) in &bag_q {
            if cell.0 < inv.bag.len() && hit(cn, tf) {
                shop.hovered_bag = Some(cell.0);
                break;
            }
        }
    }

    if !mouse.just_released(MouseButton::Left) {
        return;
    }
    if close_q.iter().any(|(cn, tf)| hit(cn, tf)) {
        shop.open = false;
        audio.play_ui(UiSound::WndOpenClose);
        return;
    }
    if buy_q.iter().any(|(cn, tf)| hit(cn, tf)) {
        shop.sell_mode = false;
        audio.play_ui(UiSound::WndOpenClose);
        return;
    }
    if sell_q.iter().any(|(cn, tf)| hit(cn, tf)) {
        shop.sell_mode = true;
        audio.play_ui(UiSound::WndOpenClose);
        return;
    }
    if !shop.sell_mode {
        if let Some(idx) = shop.hovered_good {
            if let Some(good) = shop.goods.get(idx) {
                shop.pending_buy = Some(good.tpl_idx);
                audio.play_ui(UiSound::PickPutItem);
            }
        }
    } else if let Some(idx) = shop.hovered_bag {
        if let Some(item) = inv.bag.get(idx) {
            shop.pending_sell = Some(item.uid);
            audio.play_ui(UiSound::PickPutItem);
        }
    }
}

pub fn sync_shop_ui(
    f: Res<Form>,
    stats: Res<PlayerStats>,
    shop: Res<ShopState>,
    inv: Res<InventoryState>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    mut icon_cache: Local<HashMap<String, Handle<Image>>>,
    mut panel_q: Query<&mut Node, With<ShopPanel>>,
    mut good_cells: Query<(&ShopGoodCell, &mut Node, &mut BorderColor), (Without<ShopBagCell>, Without<ShopPanel>, Without<ShopBagIcon>, Without<ShopBuyModeBtn>, Without<ShopSellModeBtn>, Without<ShopCloseBtn>)>,
    mut good_icons: Query<(&ShopGoodIcon, &mut ImageNode, &mut Visibility), (Without<ShopBagIcon>, Without<ShopTextTag>, Without<ShopGoodCell>)>,
    mut bag_cells: Query<(&ShopBagCell, &mut Node, &mut BorderColor), (Without<ShopGoodCell>, Without<ShopPanel>, Without<ShopGoodIcon>, Without<ShopBuyModeBtn>, Without<ShopSellModeBtn>, Without<ShopCloseBtn>)>,
    mut bag_icons: Query<(&ShopBagIcon, &mut ImageNode, &mut Visibility), (Without<ShopGoodIcon>, Without<ShopTextTag>, Without<ShopBagCell>)>,
    mut texts: Query<(&ShopTextTag, &mut Text), (Without<ShopGoodIcon>, Without<ShopBagIcon>, Without<ShopGoodCell>, Without<ShopBagCell>)>,
    mut buy_border: Query<&mut BorderColor, (With<ShopBuyModeBtn>, Without<ShopGoodCell>, Without<ShopBagCell>, Without<ShopSellModeBtn>, Without<ShopCloseBtn>)>,
    mut sell_border: Query<&mut BorderColor, (With<ShopSellModeBtn>, Without<ShopGoodCell>, Without<ShopBagCell>, Without<ShopBuyModeBtn>, Without<ShopCloseBtn>)>,
) {
    if !f.in_game {
        return;
    }
    let want_disp = if shop.open {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut panel_q {
        if node.display != want_disp {
            node.display = want_disp;
        }
    }
    if !shop.open {
        return;
    }

    for (cell, mut node, mut border) in &mut good_cells {
        let shown = !shop.sell_mode && cell.0 < shop.goods.len();
        node.display = if shown { Display::Flex } else { Display::None };
        *border = BorderColor::all(if shop.hovered_good == Some(cell.0) {
            BORDER_GOLD_HI
        } else {
            BORDER_DIM
        });
    }
    for (icon, mut img, mut vis) in &mut good_icons {
        let good = shop.goods.get(icon.0);
        if let Some(h) = good.and_then(|g| load_icon(&files, &mut images, &mut icon_cache, &g.icon)) {
            if img.image != h {
                img.image = h;
            }
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    for (cell, mut node, mut border) in &mut bag_cells {
        let shown = shop.sell_mode && cell.0 < inv.bag.len();
        node.display = if shown { Display::Flex } else { Display::None };
        *border = BorderColor::all(if shop.hovered_bag == Some(cell.0) {
            BORDER_GOLD_HI
        } else {
            BORDER_DIM
        });
    }
    for (icon, mut img, mut vis) in &mut bag_icons {
        let item: Option<&ClientItem> = inv.bag.get(icon.0);
        if let Some(h) = item.and_then(|it| load_icon(&files, &mut images, &mut icon_cache, &it.icon)) {
            if img.image != h {
                img.image = h;
            }
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    for mut b in &mut buy_border {
        *b = BorderColor::all(if shop.sell_mode { BORDER_DIM } else { BORDER_GOLD });
    }
    for mut b in &mut sell_border {
        *b = BorderColor::all(if shop.sell_mode { BORDER_GOLD } else { BORDER_DIM });
    }

    let info = if shop.sell_mode {
        match shop.hovered_bag.and_then(|idx| inv.bag.get(idx)) {
            Some(it) => format!("{} · Bán được {} lượng", it.name, (it.price / 2).max(1)),
            None if inv.bag.is_empty() => "Hành trang trống.".to_string(),
            None => "Chọn vật phẩm để bán (click).".to_string(),
        }
    } else {
        match shop.hovered_good.and_then(|idx| shop.goods.get(idx)) {
            Some(g) => format!(
                "{} ({}) · {} lượng · Cần Lv.{}",
                g.name,
                EQUIP_SLOT_LABELS[equip_slot_for_detail(g.detail)],
                g.price,
                g.req_level
            ),
            None if shop.goods.is_empty() => "Chưa có hàng.".to_string(),
            None => "Chọn hàng để mua (click).".to_string(),
        }
    };
    for (tag, mut t) in &mut texts {
        match tag.0 {
            ShopTextKind::Info => t.0 = info.clone(),
            ShopTextKind::Cash => t.0 = format!("Ngân lượng: {}", stats.cash),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_goods_line_accepts_vietnamese_names_with_accents_and_underscores() {
        let parts: Vec<&str> = "goods 0 0 0 1 100 1 \\spr\\item\\equip\\closeweapon\\obj-sword01.spr Thiết_Trủy_thủ".split_whitespace().collect();
        let good = parse_goods_line(&parts).expect("accented goods line");
        assert_eq!(good.tpl_idx, 0);
        assert_eq!(good.name, "Thiết Trủy thủ");
        let parts: Vec<&str> = "goods 561 0 0 2 100 1 \\spr\\item\\medecine\\obj-potion01.spr Kim_Sáng_Dược_(trung)".split_whitespace().collect();
        let good = parse_goods_line(&parts).expect("accented potion goods line");
        assert_eq!(good.name, "Kim Sáng Dược (trung)");
    }

    #[test]
    fn parses_goods_line_and_shop_state_transitions() {
        let parts: Vec<&str> = "goods 42 0 3 1 250 1 \\spr\\item\\equip\\obj.spr 铁匕首".split_whitespace().collect();
        let good = parse_goods_line(&parts).expect("goods line");
        assert_eq!(good.tpl_idx, 42);
        assert_eq!(good.detail, 0);
        assert_eq!(good.particular, 3);
        assert_eq!(good.price, 250);
        assert_eq!(good.name, "铁匕首");
        assert!(parse_goods_line(&["goods", "x"]).is_none());
        assert!(parse_goods_line(&["shop", "1"]).is_none());

        let mut state = ShopState::default();
        state.begin_shop(10);
        state.goods.push(good);
        assert_eq!(state.shop_id, 10);
        assert!(!state.open);
        state.finish_shop();
        assert!(state.open);
        assert!(!state.sell_mode);
        state.reset();
        assert!(!state.open);
        assert!(state.goods.is_empty());
    }
}
