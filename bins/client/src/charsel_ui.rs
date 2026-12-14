//! Character select / create panel shown after login, before entering the world.

use bevy::prelude::*;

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
    pub list_container: Option<Entity>,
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
pub struct CharListContainer;

#[derive(Component)]
pub struct CharStatusText;

#[derive(Component)]
pub struct CharExtraText;

#[derive(Component)]
pub struct CharNameText;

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

pub fn spawn_charsel_ui(commands: &mut Commands, font: Handle<Font>) {
    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            GlobalZIndex(30),
            CharSelectOverlay,
            LoginUi,
        ))
        .id();
    let panel = commands
        .spawn((
            Node {
                width: Val::Px(480.0),
                max_width: Val::Percent(92.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(12.0),
                padding: UiRect::all(Val::Px(14.0)),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(BG_PANEL),
            BorderColor::all(BORDER_GOLD),
        ))
        .id();
    commands.entity(root).add_child(panel);

    let text_font = |size: f32| TextFont {
        font: font.clone().into(),
        font_size: FontSize::Px(size),
        ..default()
    };

    let title = commands
        .spawn((
            Text::new("Chọn nhân vật"),
            TextLayout {
                linebreak: LineBreak::NoWrap,
                ..default()
            },
            text_font(17.0),
            TextColor(TEXT_GOLD),
        ))
        .id();
    commands.entity(panel).add_child(title);

    let status = commands
        .spawn((
            Text::new(""),
            TextLayout {
                linebreak: LineBreak::NoWrap,
                ..default()
            },
            text_font(14.0),
            TextColor(Color::srgb(1.0, 0.4, 0.4)),
            CharStatusText,
        ))
        .id();
    commands.entity(panel).add_child(status);

    let list_container = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                overflow: Overflow::clip(),
                ..default()
            },
            CharListContainer,
        ))
        .id();
    commands.entity(panel).add_child(list_container);

    let extra = commands
        .spawn((
            Node {
                display: Display::None,
                ..default()
            },
            Text::new(""),
            TextLayout {
                linebreak: LineBreak::NoWrap,
                ..default()
            },
            text_font(14.0),
            TextColor(TEXT_DIM),
            CharExtraText,
        ))
        .id();
    commands.entity(panel).add_child(extra);

    let new_btn = commands
        .spawn((button_node(), BackgroundColor(BG_OPT), BorderColor::all(BORDER_DIM), CharNewBtn))
        .with_children(|b| {
            b.spawn((
                Text::new("Tạo nhân vật mới"),
                TextLayout {
                    linebreak: LineBreak::NoWrap,
                    ..default()
                },
                text_font(15.0),
                TextColor(TEXT_MAIN),
            ));
        })
        .id();
    commands.entity(panel).add_child(new_btn);

    let name_text = commands
        .spawn((
            Text::new("Nhập tên nhân vật..."),
            TextLayout {
                linebreak: LineBreak::NoWrap,
                ..default()
            },
            text_font(15.0),
            TextColor(TEXT_MAIN),
            CharNameText,
        ))
        .id();
    commands.entity(panel).add_child(name_text);

    let series_row = commands
        .spawn((Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(8.0),
            align_items: AlignItems::Center,
            width: Val::Percent(100.0),
            display: Display::None,
            ..default()
        }, CharSeriesRow))
        .with_children(|b| {
            b.spawn((
                Text::new("Ngũ hành:"),
                TextLayout {
                    linebreak: LineBreak::NoWrap,
                    ..default()
                },
                text_font(15.0),
                TextColor(TEXT_DIM),
            ));
            for (value, label) in [(0, "Kim"), (1, "Mộc"), (2, "Thủy"), (3, "Hỏa"), (4, "Thổ")] {
                b.spawn((
                    Node {
                        width: Val::Px(66.0),
                        height: Val::Px(36.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(BG_OPT),
                    BorderColor::all(BORDER_DIM),
                    CharSeriesBtn(value),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(label),
                        TextLayout {
                            linebreak: LineBreak::NoWrap,
                            ..default()
                        },
                        text_font(14.0),
                        TextColor(TEXT_MAIN),
                    ));
                });
            }
        })
        .id();
    commands.entity(panel).add_child(series_row);

    let sex_row = commands
        .spawn((Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(8.0),
            align_items: AlignItems::Center,
            width: Val::Percent(100.0),
            display: Display::None,
            ..default()
        }, CharSexRow))
        .with_children(|b| {
            b.spawn((
                Text::new("Giới tính:"),
                TextLayout {
                    linebreak: LineBreak::NoWrap,
                    ..default()
                },
                text_font(15.0),
                TextColor(TEXT_DIM),
            ));
            for (value, label) in [(0, "Nam"), (1, "Nữ")] {
                b.spawn((
                    Node {
                        width: Val::Px(84.0),
                        height: Val::Px(36.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(BG_OPT),
                    BorderColor::all(BORDER_DIM),
                    CharSexBtn(value),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(label),
                        TextLayout {
                            linebreak: LineBreak::NoWrap,
                            ..default()
                        },
                        text_font(14.0),
                        TextColor(TEXT_MAIN),
                    ));
                });
            }
        })
        .id();
    commands.entity(panel).add_child(sex_row);

    let create_btn = commands
        .spawn((
            button_node(),
            BackgroundColor(BG_OPT),
            BorderColor::all(BORDER_DIM),
            CharCreateBtn,
        ))
        .with_children(|b| {
            b.spawn((
                Text::new("Tạo nhân vật"),
                TextLayout {
                    linebreak: LineBreak::NoWrap,
                    ..default()
                },
                text_font(15.0),
                TextColor(TEXT_MAIN),
            ));
        })
        .id();
    commands.entity(panel).add_child(create_btn);

    let logout_btn = commands
        .spawn((
            button_node(),
            BackgroundColor(BG_CLOSE),
            BorderColor::all(BORDER_GOLD),
            CharLogoutBtn,
        ))
        .with_children(|b| {
            b.spawn((
                Text::new("Đăng xuất"),
                TextLayout {
                    linebreak: LineBreak::NoWrap,
                    ..default()
                },
                text_font(15.0),
                TextColor(TEXT_MAIN),
            ));
        })
        .id();
    commands.entity(panel).add_child(logout_btn);

    commands.insert_resource(CharSelectState {
        hovered: None,
        pending_select: None,
        pending_create: false,
        pending_logout: false,
        list_container: Some(list_container),
        row_entities: Vec::new(),
        last_sig: Vec::new(),
        last_name_text: String::new(),
        last_status_text: String::new(),
    });
}

pub fn update_charsel_ui(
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
) {
    if f.auth.phase != Phase::CharSelect || f.in_game {
        state.hovered = None;
        return;
    }
    let phys_cursor = win.iter().next().and_then(|w| w.physical_cursor_position());
    let hot_row = phys_cursor.and_then(|pt| {
        row_q
            .iter()
            .find_map(|(row, cn, tf)| (cn.size.x > 0.0 && cn.contains_point(*tf, pt)).then_some(row.0))
    });
    state.hovered = hot_row.and_then(|id| f.auth.chars.iter().position(|c| c.id == id));
    if mouse.just_released(MouseButton::Left) {
        if let Some(id) = hot_row {
            state.pending_select = Some(id);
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
        } else if let Some(v) = hot_sex {
            f.auth.create_sex = v;
        } else if new_q.iter().any(|(cn, tf)| hot(cn, tf)) {
            f.auth.creating = true;
        } else if create_q.iter().any(|(cn, tf)| hot(cn, tf)) {
            state.pending_create = true;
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
        ),
    >,
) {
    let open = f.auth.phase == Phase::CharSelect && !f.in_game;
    for mut n in &mut overlay_q {
        n.display = if open { Display::Flex } else { Display::None };
    }

    let win_h = win.iter().next().map(|w| w.height()).unwrap_or(600.0);
    let mut overhead = if extra_char_count(f.auth.chars.len()) > 0 {
        308.0
    } else {
        279.0
    };
    if f.auth.creating {
        overhead += 96.0;
    }
    let list_cap = (win_h - 40.0 - overhead).max(80.0);
    for mut n in &mut list_q {
        n.max_height = Val::Px(list_cap);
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
                            width: Val::Percent(100.0),
                            height: Val::Px(40.0),
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(0.0)),
                            justify_content: JustifyContent::FlexStart,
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
        bg.0 = if hot && pressed {
            BG_OPT_PRESS
        } else if hot {
            BG_OPT_HOVER
        } else {
            BG_OPT
        };
        *border = BorderColor::all(if hot { BORDER_GOLD_HI } else { BORDER_DIM });
    }
    for (btn, mut bg, mut border) in &mut series_btn_q {
        let selected = f.auth.create_series == btn.0;
        bg.0 = if selected { BG_OPT_HOVER } else { BG_OPT };
        *border = BorderColor::all(if selected {
            BORDER_GOLD_HI
        } else {
            BORDER_DIM
        });
    }
    for (btn, mut bg, mut border) in &mut sex_btn_q {
        let selected = f.auth.create_sex == btn.0;
        bg.0 = if selected { BG_OPT_HOVER } else { BG_OPT };
        *border = BorderColor::all(if selected {
            BORDER_GOLD_HI
        } else {
            BORDER_DIM
        });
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
    fn visible_and_extra_counts() {
        for (total, visible, extra) in [(0, 0, 0), (3, 3, 0), (6, 6, 0), (7, 6, 1), (15, 6, 9)] {
            assert_eq!(visible_char_count(total), visible, "total={total}");
            assert_eq!(extra_char_count(total), extra, "total={total}");
        }
    }
}
