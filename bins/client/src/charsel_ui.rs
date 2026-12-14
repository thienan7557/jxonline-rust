//! Character select / create panel shown after login, before entering the world.

use bevy::prelude::*;

use crate::files::{frame_image, Files};
use crate::npcres::{PlayerAction, PlayerRes, PLAYER_PARTS};
use crate::ui::LoginUi;
use crate::{CharEntry, Form, Phase};

const MAX_VISIBLE_CHARS: usize = 6;

const BG_PANEL: Color = Color::srgba(0.075, 0.068, 0.060, 0.95);
const BG_OPT: Color = Color::srgb_u8(46, 39, 31);
const BG_OPT_HOVER: Color = Color::srgb_u8(76, 63, 45);
const BG_OPT_PRESS: Color = Color::srgb_u8(32, 26, 20);
const BG_CLOSE: Color = Color::srgb_u8(92, 36, 34);
const BORDER_GOLD: Color = Color::srgb_u8(186, 149, 86);
const BORDER_GOLD_HI: Color = Color::srgb_u8(244, 210, 126);
const BORDER_DIM: Color = Color::srgb_u8(88, 74, 54);
const TEXT_MAIN: Color = Color::srgb_u8(244, 235, 218);
const TEXT_GOLD: Color = Color::srgb_u8(248, 216, 120);
const TEXT_DIM: Color = Color::srgb_u8(180, 168, 145);

#[derive(Resource, Default)]
pub struct CharSelectState {
    pub hovered: Option<usize>,
    pub pending_select: Option<i64>,
    pub pending_create: bool,
    pub pending_logout: bool,
    pub pending_delete: Option<i64>,
    pub confirm_delete: bool,
    pub confirm_elapsed: f32,
    pub list_container: Option<Entity>,
    pub preview_container: Option<Entity>,
    pub preview_entities: Vec<Entity>,
    pub preview_key: Option<(bool, i64, i32)>,
    pub selected_idx: usize,
    pub row_entities: Vec<Entity>,
    pub last_sig: Vec<(i64, String, i32, i32, i32)>,
    pub last_name_text: String,
    pub last_status_text: String,
}

#[derive(Component)]
pub struct CharSelectOverlay;

#[derive(Component)]
pub struct CharRow(pub i64);

#[derive(Component)]
pub struct CharNewBtn;

#[derive(Component)]
pub struct CharCreateBtn;

#[derive(Component)]
pub struct CharSeriesBtn(pub i32);

#[derive(Component)]
pub struct CharSexBtn(pub i32);

#[derive(Component)]
pub struct CharSeriesRow;

#[derive(Component)]
pub struct CharSexRow;

#[derive(Component)]
pub struct CharLogoutBtn;

#[derive(Component)]
pub struct CharDelBtn;

#[derive(Component)]
pub struct CharListContainer;

#[derive(Component)]
pub struct CharStatusText;

#[derive(Component)]
pub struct CharExtraText;

#[derive(Component)]
pub struct CharNameText;

#[derive(Component)]
pub struct CharPreviewContainer;

#[derive(Component)]
pub struct CharSelView;

#[derive(Component)]
pub struct CharCreateView;

#[derive(Component)]
pub struct CharOkBtn;

#[derive(Component)]
pub struct CharPrevBtn;

#[derive(Component)]
pub struct CharNextBtn;

#[derive(Component)]
pub struct CharCancelCreateBtn;

#[derive(Component)]
pub struct CharPlateName;

#[derive(Component)]
pub struct CharPlateLevel;

#[derive(Component)]
pub struct CharPropertyText;

pub const PREVIEW_ANCHOR_X: f32 = 130.0;
pub const PREVIEW_ANCHOR_Y: f32 = 280.0;
pub const PREVIEW_SCALE: f32 = 3.0;

pub fn preview_part_pos(offset_x: i16, offset_y: i16, cx: i32, cy: i32) -> (f32, f32) {
    (
        PREVIEW_ANCHOR_X + (offset_x as i32 - cx) as f32,
        PREVIEW_ANCHOR_Y + (offset_y as i32 - cy) as f32,
    )
}

pub fn preview_part_pos_scaled(offset_x: i16, offset_y: i16, cx: i32, cy: i32, scale: f32) -> (f32, f32) {
    (
        PREVIEW_ANCHOR_X + (offset_x as i32 - cx) as f32 * scale,
        PREVIEW_ANCHOR_Y + (offset_y as i32 - cy) as f32 * scale,
    )
}

pub fn series_description(series: i32) -> &'static str {
    match series {
        0 => "Kim: công thủ cân bằng, nội lực vững chắc.",
        1 => "Mộc: hồi phục mạnh, thiện trường dùng độc.",
        2 => "Thủy: nội công thâm hậu, thân pháp linh hoạt.",
        3 => "Hỏa: sát thương bùng nổ, ra chiêu nhanh.",
        4 => "Thổ: sinh lực dồi dào, phòng ngự kiên cường.",
        _ => "",
    }
}

pub fn visible_char_count(total: usize) -> usize {
    total.min(MAX_VISIBLE_CHARS)
}

pub fn extra_char_count(total: usize) -> usize {
    total.saturating_sub(MAX_VISIBLE_CHARS)
}

pub fn series_label(series: i32) -> &'static str {
    match series {
        0 => "Kim",
        1 => "Mộc",
        2 => "Thủy",
        3 => "Hỏa",
        4 => "Thổ",
        _ => "?",
    }
}

pub fn sex_label(sex: i32) -> &'static str {
    match sex {
        0 => "Nam",
        1 => "Nữ",
        _ => "?",
    }
}

pub fn char_signature(chars: &[CharEntry]) -> Vec<(i64, String, i32, i32, i32)> {
    chars
        .iter()
        .map(|c| (c.id, c.name.clone(), c.level, c.series, c.sex))
        .collect()
}

fn button_node() -> Node {
    Node {
        width: Val::Percent(100.0),
        height: Val::Px(40.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        border: UiRect::all(Val::Px(1.5)),
        border_radius: BorderRadius::all(Val::Px(8.0)),
        ..default()
    }
}

fn abs_node(left: f32, top: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(left),
        top: Val::Px(top),
        width: Val::Px(w),
        height: Val::Px(h),
        ..default()
    }
}

fn spawn_sprite_child(
    btn: &mut EntityCommands,
    files: &Files,
    images: &mut Assets<Image>,
    vpath: &str,
    w: f32,
    h: f32,
) {
    btn.with_children(|b| {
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

fn spawn_abs_button(
    commands: &mut Commands,
    parent: Entity,
    left: f32,
    top: f32,
    w: f32,
    h: f32,
    vpath: &str,
    files: &Files,
    images: &mut Assets<Image>,
) -> Entity {
    let mut btn = commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(left),
            top: Val::Px(top),
            width: Val::Px(w),
            height: Val::Px(h),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(1.5)),
            border_radius: BorderRadius::all(Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(Color::NONE),
        BorderColor::all(BORDER_DIM),
    ));
    spawn_sprite_child(&mut btn, files, images, vpath, w, h);
    let id = btn.id();
    commands.entity(parent).add_child(id);
    id
}

pub fn spawn_charsel_ui(
    commands: &mut Commands,
    font: Handle<Font>,
    files: &Files,
    images: &mut Assets<Image>,
) {
    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                display: Display::None,
                ..default()
            },
            GlobalZIndex(30),
            CharSelectOverlay,
            LoginUi,
        ))
        .id();

    let text_font = |size: f32| TextFont {
        font: font.clone().into(),
        font_size: FontSize::Px(size),
        ..default()
    };
    let nowrap = || TextLayout {
        linebreak: LineBreak::NoWrap,
        ..default()
    };

    let sel_view = commands.spawn((abs_node(0.0, 0.0, 800.0, 600.0), CharSelView)).id();
    commands.entity(root).add_child(sel_view);

    let status = commands
        .spawn((
            abs_node(16.0, 12.0, 768.0, 18.0),
            Text::new(""),
            nowrap(),
            text_font(14.0),
            TextColor(Color::srgb(1.0, 0.4, 0.4)),
            CharStatusText,
        ))
        .id();
    commands.entity(sel_view).add_child(status);

    let list_container = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(24.0),
                top: Val::Px(44.0),
                width: Val::Px(752.0),
                height: Val::Px(34.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                overflow: Overflow::clip(),
                ..default()
            },
            CharListContainer,
        ))
        .id();
    commands.entity(sel_view).add_child(list_container);

    let extra = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(600.0),
                top: Val::Px(478.0),
                width: Val::Px(176.0),
                height: Val::Px(16.0),
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            Text::new(""),
            nowrap(),
            text_font(13.0),
            TextColor(TEXT_DIM),
            CharExtraText,
        ))
        .id();
    commands.entity(sel_view).add_child(extra);

    let plate_name = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(301.0),
                top: Val::Px(466.0),
                width: Val::Px(194.0),
                height: Val::Px(16.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Text::new(""),
            nowrap(),
            text_font(14.0),
            TextColor(Color::srgb_u8(218, 255, 165)),
            CharPlateName,
        ))
        .id();
    commands.entity(sel_view).add_child(plate_name);

    let plate_level = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(301.0),
                top: Val::Px(485.0),
                width: Val::Px(194.0),
                height: Val::Px(16.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Text::new(""),
            nowrap(),
            text_font(14.0),
            TextColor(Color::srgb_u8(251, 255, 137)),
            CharPlateLevel,
        ))
        .id();
    commands.entity(sel_view).add_child(plate_level);

    let ok_btn = spawn_abs_button(commands, sel_view, 88.0, 547.0, 120.0, 30.0, "\\spr\\ui3\\login\\button_xac_dinh.spr", files, images);
    commands.entity(ok_btn).insert(CharOkBtn);
    let new_btn = spawn_abs_button(commands, sel_view, 214.0, 547.0, 186.0, 30.0, "\\spr\\ui3\\login\\button_register_create_role.spr", files, images);
    commands.entity(new_btn).insert(CharNewBtn);
    let del_btn = spawn_abs_button(commands, sel_view, 404.0, 547.0, 186.0, 30.0, "\\spr\\ui3\\login\\button_register_del_role.spr", files, images);
    commands.entity(del_btn).insert(CharDelBtn);
    let logout_btn = spawn_abs_button(commands, sel_view, 594.0, 547.0, 120.0, 30.0, "\\spr\\ui3\\login\\button_huy.spr", files, images);
    commands.entity(logout_btn).insert(CharLogoutBtn);
    let prev_btn = spawn_abs_button(commands, sel_view, 32.0, 513.0, 28.0, 28.0, "\\Spr\\Ui3\\登入界面\\人物选择向左.spr", files, images);
    commands.entity(prev_btn).insert(CharPrevBtn);
    let next_btn = spawn_abs_button(commands, sel_view, 740.0, 513.0, 28.0, 28.0, "\\Spr\\Ui3\\登入界面\\人物选择向右.spr", files, images);
    commands.entity(next_btn).insert(CharNextBtn);

    let create_view = commands.spawn((abs_node(0.0, 0.0, 800.0, 600.0), CharCreateView)).id();
    commands.entity(root).add_child(create_view);

    let sex_row = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(32.0),
                width: Val::Px(800.0),
                height: Val::Px(440.0),
                ..default()
            },
            CharSexRow,
        ))
        .id();
    commands.entity(create_view).add_child(sex_row);
    for (value, left) in [(0, 0.0), (1, 400.0)] {
        let zone = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(left),
                    top: Val::Px(0.0),
                    width: Val::Px(400.0),
                    height: Val::Px(440.0),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor::all(Color::NONE),
                CharSexBtn(value),
            ))
            .id();
        commands.entity(sex_row).add_child(zone);
    }

    let series_row = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(1.0),
                top: Val::Px(20.0),
                width: Val::Px(105.0),
                height: Val::Px(200.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            CharSeriesRow,
        ))
        .id();
    commands.entity(create_view).add_child(series_row);
    for (value, vpath) in [
        (0, "\\spr\\ui3\\login\\button_create_role_kim.spr"),
        (1, "\\spr\\ui3\\login\\button_create_role_moc.spr"),
        (2, "\\spr\\ui3\\login\\button_create_role_thuy.spr"),
        (3, "\\spr\\ui3\\login\\button_create_role_hoa.spr"),
        (4, "\\spr\\ui3\\login\\button_create_role_tho.spr"),
    ] {
        let mut btn = commands.spawn((
            Node {
                width: Val::Px(105.0),
                height: Val::Px(40.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(4.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(BORDER_DIM),
            CharSeriesBtn(value),
        ));
        spawn_sprite_child(&mut btn, files, images, vpath, 105.0, 40.0);
        let id = btn.id();
        commands.entity(series_row).add_child(id);
    }

    commands.entity(create_view).with_children(|p| {
        crate::hud_ui::spawn_ui_sprite(p, files, images, "\\spr\\ui3\\login\\frame_create_role_name.spr", 305.0, 488.0, 137.0, 16.0);
    });

    let name_text = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(305.0),
                top: Val::Px(488.0),
                width: Val::Px(137.0),
                height: Val::Px(16.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Text::new("Nhập tên nhân vật..."),
            nowrap(),
            text_font(14.0),
            TextColor(Color::srgb_u8(255, 252, 178)),
            CharNameText,
        ))
        .id();
    commands.entity(create_view).add_child(name_text);

    let property_text = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(200.0),
                top: Val::Px(529.0),
                width: Val::Px(397.0),
                height: Val::Px(28.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            Text::new(""),
            TextLayout {
                linebreak: LineBreak::WordBoundary,
                ..default()
            },
            text_font(12.0),
            TextColor(Color::srgb_u8(218, 255, 165)),
            CharPropertyText,
        ))
        .id();
    commands.entity(create_view).add_child(property_text);

    let create_btn = spawn_abs_button(commands, create_view, 445.0, 482.0, 63.0, 30.0, "\\spr\\ui3\\login\\button_create_role_xac_nhan.spr", files, images);
    commands.entity(create_btn).insert(CharCreateBtn);
    let cancel_btn = spawn_abs_button(commands, create_view, 530.0, 482.0, 63.0, 30.0, "\\spr\\ui3\\login\\button_create_role_huy.spr", files, images);
    commands.entity(cancel_btn).insert(CharCancelCreateBtn);

    let preview_container = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(270.0),
                top: Val::Px(120.0),
                width: Val::Px(260.0),
                height: Val::Px(330.0),
                overflow: Overflow::visible(),
                display: Display::None,
                ..default()
            },
            CharPreviewContainer,
        ))
        .id();
    commands.entity(root).add_child(preview_container);

    commands.insert_resource(CharSelectState {
        hovered: None,
        pending_select: None,
        pending_create: false,
        pending_logout: false,
        pending_delete: None,
        confirm_delete: std::env::var_os("JX_ARM_DELETE").is_some(),
        confirm_elapsed: 0.0,
        list_container: Some(list_container),
        preview_container: Some(preview_container),
        preview_entities: Vec::new(),
        preview_key: None,
        row_entities: Vec::new(),
        last_sig: Vec::new(),
        last_name_text: String::new(),
        last_status_text: String::new(),
        selected_idx: 0,
    });
}


pub fn update_charsel_ui(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    mut f: ResMut<Form>,
    mut state: ResMut<CharSelectState>,
    row_q: Query<(&CharRow, &ComputedNode, &UiGlobalTransform)>,
    new_q: Query<(&ComputedNode, &UiGlobalTransform), With<CharNewBtn>>,
    create_q: Query<(&ComputedNode, &UiGlobalTransform), With<CharCreateBtn>>,
    logout_q: Query<(&ComputedNode, &UiGlobalTransform), With<CharLogoutBtn>>,
    series_q: Query<(&CharSeriesBtn, &ComputedNode, &UiGlobalTransform)>,
    sex_q: Query<(&CharSexBtn, &ComputedNode, &UiGlobalTransform)>,
    ok_q: Query<(&ComputedNode, &UiGlobalTransform), With<CharOkBtn>>,
    prev_q: Query<(&ComputedNode, &UiGlobalTransform), With<CharPrevBtn>>,
    next_q: Query<(&ComputedNode, &UiGlobalTransform), With<CharNextBtn>>,
    cancel_create_q: Query<(&ComputedNode, &UiGlobalTransform), With<CharCancelCreateBtn>>,
    del_q: Query<(&ComputedNode, &UiGlobalTransform), With<CharDelBtn>>,
) {
    if f.auth.phase != Phase::CharSelect || f.in_game {
        state.hovered = None;
        state.confirm_delete = false;
        state.confirm_elapsed = 0.0;
        return;
    }
    if state.confirm_delete {
        state.confirm_elapsed += time.delta_secs();
        if state.confirm_elapsed > 5.0 {
            state.confirm_delete = false;
            state.confirm_elapsed = 0.0;
        }
    }
    let phys_cursor = win.iter().next().and_then(|w| w.physical_cursor_position());
    let hot_row = phys_cursor.and_then(|pt| {
        row_q
            .iter()
            .find_map(|(row, cn, tf)| (cn.size.x > 0.0 && cn.contains_point(*tf, pt)).then_some(row.0))
    });
    state.hovered = hot_row.and_then(|id| f.auth.chars.iter().position(|c| c.id == id));
    if mouse.just_released(MouseButton::Left) {
        if let Some(idx) = state.hovered {
            state.selected_idx = idx;
            state.confirm_delete = false;
            state.confirm_elapsed = 0.0;
            return;
        }
        let hot = |cn: &ComputedNode, tf: &UiGlobalTransform| {
            cn.size.x > 0.0 && phys_cursor.is_some_and(|pt| cn.contains_point(*tf, pt))
        };
        let hot_series = series_q
            .iter()
            .find_map(|(btn, cn, tf)| hot(cn, tf).then_some(btn.0));
        let hot_sex = sex_q
            .iter()
            .find_map(|(btn, cn, tf)| hot(cn, tf).then_some(btn.0));
        if let Some(v) = hot_series {
            f.auth.create_series = v;
        } else if new_q.iter().any(|(cn, tf)| hot(cn, tf)) {
            state.confirm_delete = false;
            state.confirm_elapsed = 0.0;
            f.auth.creating = true;
        } else if create_q.iter().any(|(cn, tf)| hot(cn, tf)) {
            state.pending_create = true;
        } else if cancel_create_q.iter().any(|(cn, tf)| hot(cn, tf)) {
            f.auth.creating = false;
        } else if ok_q.iter().any(|(cn, tf)| hot(cn, tf)) {
            if let Some(c) = f.auth.chars.get(state.selected_idx) {
                state.pending_select = Some(c.id);
            }
        } else if prev_q.iter().any(|(cn, tf)| hot(cn, tf)) {
            state.confirm_delete = false;
            state.confirm_elapsed = 0.0;
            let len = visible_char_count(f.auth.chars.len());
            if len > 0 {
                state.selected_idx = (state.selected_idx + len - 1) % len;
            }
        } else if next_q.iter().any(|(cn, tf)| hot(cn, tf)) {
            state.confirm_delete = false;
            state.confirm_elapsed = 0.0;
            let len = visible_char_count(f.auth.chars.len());
            if len > 0 {
                state.selected_idx = (state.selected_idx + 1) % len;
            }
        } else if del_q.iter().any(|(cn, tf)| hot(cn, tf)) {
            if let Some(c) = f.auth.chars.get(state.selected_idx) {
                if state.confirm_delete {
                    state.pending_delete = Some(c.id);
                    state.confirm_delete = false;
                    state.confirm_elapsed = 0.0;
                } else {
                    state.confirm_delete = true;
                    state.confirm_elapsed = 0.0;
                    f.status = format!("Bấm Xóa Nhân Vật lần nữa để xác nhận xóa {}!", c.name);
                }
            }
        } else if let Some(v) = hot_sex {
            f.auth.create_sex = v;
        } else if logout_q.iter().any(|(cn, tf)| hot(cn, tf)) {
            state.pending_logout = true;
        }
    }
}

pub fn sync_charsel_ui(
    f: Res<Form>,
    font: Res<crate::CjkFont>,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    mut state: ResMut<CharSelectState>,
    mut commands: Commands,
    mut overlay_q: Query<
        &mut Node,
        (
            With<CharSelectOverlay>,
            Without<CharExtraText>,
            Without<CharListContainer>,
            Without<CharSeriesRow>,
            Without<CharSexRow>,
            Without<CharPreviewContainer>,
        ),
    >,
    mut list_q: Query<
        &mut Node,
        (
            With<CharListContainer>,
            Without<CharExtraText>,
            Without<CharSelectOverlay>,
            Without<CharSeriesRow>,
            Without<CharSexRow>,
            Without<CharPreviewContainer>,
        ),
    >,
    mut status_q: Query<
        &mut Text,
        (With<CharStatusText>, Without<CharNameText>, Without<CharExtraText>),
    >,
    mut name_q: Query<
        &mut Text,
        (With<CharNameText>, Without<CharStatusText>, Without<CharExtraText>),
    >,
    mut extra_q: Query<
        (&mut Node, &mut Text),
        (
            With<CharExtraText>,
            Without<CharStatusText>,
            Without<CharNameText>,
            Without<CharSelectOverlay>,
            Without<CharListContainer>,
            Without<CharSeriesRow>,
            Without<CharSexRow>,
            Without<CharPreviewContainer>,
        ),
    >,
    mut row_q: Query<
        (&CharRow, &mut BackgroundColor, &mut BorderColor),
        (Without<CharSelectOverlay>, Without<CharSeriesBtn>, Without<CharSexBtn>),
    >,
    mut series_btn_q: Query<
        (&CharSeriesBtn, &mut BackgroundColor, &mut BorderColor),
        (Without<CharRow>, Without<CharSexBtn>),
    >,
    mut sex_btn_q: Query<
        (&CharSexBtn, &mut BackgroundColor, &mut BorderColor),
        (Without<CharRow>, Without<CharSeriesBtn>),
    >,
    mut series_row_q: Query<
        &mut Node,
        (
            With<CharSeriesRow>,
            Without<CharSelectOverlay>,
            Without<CharListContainer>,
            Without<CharSexRow>,
            Without<CharExtraText>,
            Without<CharPreviewContainer>,
        ),
    >,
    mut sex_row_q: Query<
        &mut Node,
        (
            With<CharSexRow>,
            Without<CharSelectOverlay>,
            Without<CharListContainer>,
            Without<CharSeriesRow>,
            Without<CharExtraText>,
            Without<CharPreviewContainer>,
        ),
    >,
) {
    let open = f.auth.phase == Phase::CharSelect && !f.in_game;
    for mut n in &mut overlay_q {
        n.display = if open { Display::Flex } else { Display::None };
    }

    let _ = win.iter().next();
    for mut n in &mut list_q {
        n.display = Display::Flex;
    }
    for mut n in &mut series_row_q {
        n.display = if f.auth.creating {
            Display::Flex
        } else {
            Display::None
        };
    }
    for mut n in &mut sex_row_q {
        n.display = if f.auth.creating {
            Display::Flex
        } else {
            Display::None
        };
    }

    let sig = char_signature(&f.auth.chars);
    if sig != state.last_sig {
        state.last_sig = sig;
        for e in state.row_entities.drain(..) {
            commands.entity(e).try_despawn();
        }
        if let Some(container) = state.list_container {
            let visible = visible_char_count(f.auth.chars.len());
            for c in f.auth.chars.iter().take(visible) {
                let row = commands
                    .spawn((
                        Node {
                            height: Val::Px(32.0),
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(0.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(8.0)),
                            ..default()
                        },
                        BackgroundColor(BG_OPT),
                        BorderColor::all(BORDER_DIM),
                        CharRow(c.id),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new(format!(
                                "{} · Cấp {} · {} · {}",
                                c.name,
                                c.level,
                                series_label(c.series),
                                sex_label(c.sex)
                            )),
                            TextLayout {
                                linebreak: LineBreak::NoWrap,
                                ..default()
                            },
                            TextFont {
                                font: font.0.clone().into(),
                                font_size: FontSize::Px(15.0),
                                ..default()
                            },
                            TextColor(TEXT_GOLD),
                        ));
                    })
                    .id();
                commands.entity(container).add_child(row);
                state.row_entities.push(row);
            }
        }
    }

    let extra = extra_char_count(f.auth.chars.len());
    for (mut n, mut t) in &mut extra_q {
        n.display = if extra > 0 { Display::Flex } else { Display::None };
        let text = format!("+{extra} nhân vật nữa chưa hiện");
        if t.0 != text {
            t.0 = text;
        }
    }

    let name_text = if f.auth.new_char_name.is_empty() {
        "Nhập tên nhân vật...".to_string()
    } else {
        f.auth.new_char_name.clone()
    };
    if name_text != state.last_name_text {
        state.last_name_text = name_text.clone();
        for mut t in &mut name_q {
            if t.0 != name_text {
                t.0 = name_text.clone();
            }
        }
    }

    if f.status != state.last_status_text {
        state.last_status_text = f.status.clone();
        for mut t in &mut status_q {
            if t.0 != f.status {
                t.0 = f.status.clone();
            }
        }
    }

    let pressed = mouse.pressed(MouseButton::Left);
    for (idx, (_row, mut bg, mut border)) in row_q.iter_mut().enumerate() {
        let hot = state.hovered == Some(idx);
        let selected = state.selected_idx == idx;
        bg.0 = if hot && pressed {
            BG_OPT_PRESS
        } else if hot || selected {
            BG_OPT_HOVER
        } else {
            BG_OPT
        };
        *border = BorderColor::all(if hot || selected {
            BORDER_GOLD_HI
        } else {
            BORDER_DIM
        });
    }
    for (btn, mut bg, mut border) in &mut series_btn_q {
        let selected = f.auth.create_series == btn.0;
        bg.0 = Color::NONE;
        *border = BorderColor::all(if selected {
            BORDER_GOLD_HI
        } else {
            BORDER_DIM
        });
    }
    for (_btn, mut bg, mut border) in &mut sex_btn_q {
        bg.0 = Color::NONE;
        *border = BorderColor::all(Color::NONE);
    }
}

pub fn sync_charsel_views(
    f: Res<Form>,
    mut state: ResMut<CharSelectState>,
    mut selview_q: Query<&mut Node, (With<CharSelView>, Without<CharSelectOverlay>, Without<CharCreateView>)>,
    mut createview_q: Query<&mut Node, (With<CharCreateView>, Without<CharSelectOverlay>, Without<CharSelView>)>,
    mut plate_name_q: Query<&mut Text, (With<CharPlateName>, Without<CharStatusText>, Without<CharNameText>, Without<CharExtraText>, Without<CharPlateLevel>, Without<CharPropertyText>)>,
    mut plate_level_q: Query<&mut Text, (With<CharPlateLevel>, Without<CharStatusText>, Without<CharNameText>, Without<CharExtraText>, Without<CharPlateName>, Without<CharPropertyText>)>,
    mut property_q: Query<&mut Text, (With<CharPropertyText>, Without<CharStatusText>, Without<CharNameText>, Without<CharExtraText>, Without<CharPlateName>, Without<CharPlateLevel>)>,
    mut del_border_q: Query<&mut BorderColor, With<CharDelBtn>>,
) {
    let visible_len = visible_char_count(f.auth.chars.len());
    if visible_len > 0 && state.selected_idx >= visible_len {
        state.selected_idx = visible_len - 1;
    }
    for mut n in &mut selview_q {
        n.display = if f.auth.creating {
            Display::None
        } else {
            Display::Flex
        };
    }
    for mut n in &mut createview_q {
        n.display = if f.auth.creating {
            Display::Flex
        } else {
            Display::None
        };
    }
    let selected_char = f.auth.chars.get(state.selected_idx);
    let plate_name = selected_char.map(|c| c.name.clone()).unwrap_or_default();
    for mut t in &mut plate_name_q {
        if t.0 != plate_name {
            t.0 = plate_name.clone();
        }
    }
    let plate_level = selected_char.map(|c| format!("Cấp {}", c.level)).unwrap_or_default();
    for mut t in &mut plate_level_q {
        if t.0 != plate_level {
            t.0 = plate_level.clone();
        }
    }
    for mut b in &mut del_border_q {
        *b = BorderColor::all(if state.confirm_delete {
            Color::srgb(0.86, 0.31, 0.31)
        } else {
            BORDER_DIM
        });
    }
    let property = if f.auth.creating {
        series_description(f.auth.create_series).to_string()
    } else {
        String::new()
    };
    for mut t in &mut property_q {
        if t.0 != property {
            t.0 = property.clone();
        }
    }
}

pub fn sync_preview(
    f: Res<Form>,
    player_res: Res<PlayerRes>,
    files: Res<crate::Files>,
    mut images: ResMut<Assets<Image>>,
    mut state: ResMut<CharSelectState>,
    mut commands: Commands,
    mut preview_q: Query<&mut Node, With<CharPreviewContainer>>,
) {
    let in_select = f.auth.phase == Phase::CharSelect && !f.in_game;
    let (want_preview, preview_key, preview_sex) = if !in_select {
        (false, None, 0)
    } else if f.auth.creating {
        (true, Some((true, -1, f.auth.create_sex)), f.auth.create_sex)
    } else if let Some(c) = f.auth.chars.get(state.selected_idx) {
        (true, Some((false, c.id, c.sex)), c.sex)
    } else {
        (false, None, 0)
    };
    if want_preview {
        if state.preview_key != preview_key {
            for e in state.preview_entities.drain(..) {
                commands.entity(e).try_despawn();
            }
            state.preview_key = preview_key;
            if let Some(container) = state.preview_container {
                let app = player_res.default_appearance();
                let dir = 0usize;
                let mut parts: Vec<(usize, u8)> = PLAYER_PARTS
                    .iter()
                    .map(|&part| (player_res.layer_rank_for(preview_sex, dir, part), part))
                    .collect();
                parts.sort_by_key(|&(rank, _)| rank);
                for (_, part_id) in parts {
                    let Some(vpath) = player_res.part_path_for(
                        preview_sex,
                        PlayerAction::Stand,
                        part_id,
                        app,
                    ) else {
                        continue;
                    };
                    let Some(spr) = files.spr(vpath) else {
                        continue;
                    };
                    let dirs = (spr.directions as usize).max(1);
                    let fpd = (spr.frames.len() / dirs).max(1);
                    let frame_idx = (dir % dirs) * fpd;
                    let Some(frame) = spr.frame(frame_idx) else {
                        continue;
                    };
                    let Some(img) = frame_image(&spr, frame_idx) else {
                        continue;
                    };
                    let (cx, cy) = spr.ref_spot();
                    let (left, top) = preview_part_pos_scaled(
                        frame.offset_x,
                        frame.offset_y,
                        cx,
                        cy,
                        PREVIEW_SCALE,
                    );
                    let e = commands
                        .spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(left),
                                top: Val::Px(top),
                                width: Val::Px(frame.width as f32 * PREVIEW_SCALE),
                                height: Val::Px(frame.height as f32 * PREVIEW_SCALE),
                                ..default()
                            },
                            ImageNode::new(images.add(img)),
                        ))
                        .id();
                    commands.entity(container).add_child(e);
                    state.preview_entities.push(e);
                }

            }
        }
    } else if state.preview_key.is_some() {
        for e in state.preview_entities.drain(..) {
            commands.entity(e).try_despawn();
        }
        state.preview_key = None;
    }
    for mut n in &mut preview_q {
        n.display = if want_preview {
            Display::Flex
        } else {
            Display::None
        };
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: i64, name: &str, level: i32) -> CharEntry {
        CharEntry {
            id,
            name: name.to_string(),
            level,
            world: 53,
            x: 0,
            y: 0,
            series: 1,
            sex: 0,
        }
    }

    #[test]
    fn char_signature_tracks_order_and_fields() {
        let a = vec![entry(1, "Alpha", 2), entry(2, "Beta", 5)];
        assert_eq!(char_signature(&a), char_signature(&a.clone()));
        let reordered = vec![entry(2, "Beta", 5), entry(1, "Alpha", 2)];
        assert_ne!(char_signature(&a), char_signature(&reordered));
        let leveled = vec![entry(1, "Alpha", 3), entry(2, "Beta", 5)];
        assert_ne!(char_signature(&a), char_signature(&leveled));
        let mut series_changed = a.clone();
        series_changed[0].series = 2;
        assert_ne!(char_signature(&a), char_signature(&series_changed));
        let mut sex_changed = a.clone();
        sex_changed[1].sex = 1;
        assert_ne!(char_signature(&a), char_signature(&sex_changed));
        assert!(char_signature(&[]).is_empty());
    }

    #[test]
    fn series_and_sex_labels() {
        assert_eq!(series_label(0), "Kim");
        assert_eq!(series_label(1), "Mộc");
        assert_eq!(series_label(2), "Thủy");
        assert_eq!(series_label(3), "Hỏa");
        assert_eq!(series_label(4), "Thổ");
        assert_eq!(series_label(9), "?");
        assert_eq!(sex_label(0), "Nam");
        assert_eq!(sex_label(1), "Nữ");
        assert_eq!(sex_label(-1), "?");
    }

    #[test]
    fn preview_part_pos_anchors_on_ref_spot() {
        assert_eq!(preview_part_pos(10, 20, 5, 5), (135.0, 295.0));
        assert_eq!(preview_part_pos(0, 0, 0, 0), (PREVIEW_ANCHOR_X, PREVIEW_ANCHOR_Y));
        assert_eq!(preview_part_pos(-4, -6, 2, 3), (124.0, 271.0));
        assert_eq!(preview_part_pos_scaled(10, 20, 5, 5, 3.0), (145.0, 325.0));
        assert_eq!(series_description(1), "Mộc: hồi phục mạnh, thiện trường dùng độc.");
        assert_eq!(series_description(9), "");
    }

    #[test]
    fn visible_and_extra_counts() {
        for (total, visible, extra) in [(0, 0, 0), (3, 3, 0), (6, 6, 0), (7, 6, 1), (15, 6, 9)] {
            assert_eq!(visible_char_count(total), visible, "total={total}");
            assert_eq!(extra_char_count(total), extra, "total={total}");
        }
    }
}
