//! In-game minimap (`*24.jpg` + `.wor` bounds), toggled between compact corner view
//! and expanded centered view with `Tab`.
//!
//! Original JX Online constants (`ScenePlaceMapC.h`):
//! - `MAP_SCALE_H = 16` scene units per minimap pixel horizontally
//! - `MAP_SCALE_V = 32` scene units per minimap pixel vertically
//! - Region dimensions: `512 x 1024` scene units (`32 x 32` minimap pixels per region)

use std::path::{Path, PathBuf};

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::dialog_ui::DialogState;
use crate::files::frame_image;
use crate::hud_ui::UiBlocker;
use crate::npcres::NpcAction;
use crate::world::MapView;
use crate::{Form, NpcMark, Player};

pub const MAP_SCALE_H: f32 = 16.0;
pub const MAP_SCALE_V: f32 = 32.0;
const REGION_SCENE_W: f32 = 512.0;
const REGION_SCENE_H: f32 = 1024.0;

const COMPACT_VP_W: f32 = 128.0;
const COMPACT_VP_H: f32 = 128.0;
const MAX_NPC_DOTS: usize = 64;
const MAX_PATH_DOTS: usize = 48;

const BG_VP: Color = Color::srgb_u8(16, 18, 16);
const BG_BTN: Color = Color::srgb_u8(48, 40, 31);
const BG_BTN_HOVER: Color = Color::srgb_u8(76, 62, 45);

const BORDER_GOLD: Color = Color::srgb_u8(186, 149, 86);
const BORDER_GOLD_HI: Color = Color::srgb_u8(244, 210, 126);
const BORDER_DIM: Color = Color::srgb_u8(88, 74, 54);

const TEXT_MAIN: Color = Color::srgb_u8(244, 235, 218);
const TEXT_MUTED: Color = Color::srgb_u8(182, 166, 140);
const TEXT_GOLD: Color = Color::srgb_u8(248, 216, 120);

const DOT_PLAYER: Color = Color::srgb_u8(255, 248, 120);
const DOT_TARGET: Color = Color::srgb_u8(86, 232, 186);
const DOT_NPC: Color = Color::srgb_u8(246, 214, 72);
const DOT_MONSTER: Color = Color::srgb_u8(236, 72, 64);

#[derive(Resource, Default)]
pub struct MinimapState {
    pub expanded: bool,
    pub loaded_dir: Option<PathBuf>,
    pub has_image: bool,
    pub image_handle: Handle<Image>,
    pub img_w: f32,
    pub img_h: f32,
    pub lt_scene_x: f32,
    pub lt_scene_y: f32,
    pub hover_coords: Option<(i32, i32)>,
    pub pending_move_target: Option<Vec2>,
    pub root_entity: Option<Entity>,
    /// Current viewport layout cached each frame for accurate mouse-to-scene mapping.
    vp_w: f32,
    vp_h: f32,
    scale: f32,
    offset_x: f32,
    offset_y: f32,
    toggle_was_hot: bool,
}

impl MinimapState {
    /// Convert scene coordinates `(sx, sy)` to minimap image pixel coordinates `(px, py)`.
    pub fn scene_to_map_px(&self, sx: f32, sy: f32) -> Vec2 {
        Vec2::new(
            (sx - self.lt_scene_x) / MAP_SCALE_H,
            (sy - self.lt_scene_y) / MAP_SCALE_V,
        )
    }

    /// Convert minimap image pixel coordinates `(px, py)` back to scene coordinates `(sx, sy)`.
    pub fn map_px_to_scene(&self, px: f32, py: f32) -> Vec2 {
        Vec2::new(
            self.lt_scene_x + px * MAP_SCALE_H,
            self.lt_scene_y + py * MAP_SCALE_V,
        )
    }

    /// Convert a local UI position inside the minimap viewport to scene coordinates.
    pub fn viewport_local_to_scene(&self, local: Vec2) -> Option<Vec2> {
        if !self.has_image || self.scale <= f32::EPSILON {
            return None;
        }
        let px = ((local.x - self.offset_x) / self.scale).clamp(0.0, self.img_w);
        let py = ((local.y - self.offset_y) / self.scale).clamp(0.0, self.img_h);
        Some(self.map_px_to_scene(px, py))
    }

    /// Compute `(vp_w, vp_h, scale, offset_x, offset_y)` for the current mode and player position.
    pub fn compute_layout(&self, win_w: f32, win_h: f32, player_pos: Vec2) -> (f32, f32, f32, f32, f32) {
        let img_w = self.img_w.max(1.0);
        let img_h = self.img_h.max(1.0);
        if self.expanded {
            let max_w = (win_w - 84.0).clamp(280.0, 760.0);
            let max_h = (win_h - 150.0).clamp(220.0, 540.0);
            let scale = (max_w / img_w).min(max_h / img_h).clamp(0.25, 1.5);
            let vp_w = (img_w * scale).round();
            let vp_h = (img_h * scale).round();
            (vp_w, vp_h, scale, 0.0, 0.0)
        } else {
            let vp_w = COMPACT_VP_W;
            let vp_h = COMPACT_VP_H;
            let scale = 1.0;
            let p_px = self.scene_to_map_px(player_pos.x, player_pos.y);
            let ox = if img_w <= vp_w {
                (vp_w - img_w) * 0.5
            } else {
                (vp_w * 0.5 - p_px.x).clamp(vp_w - img_w, 0.0)
            };
            let oy = if img_h <= vp_h {
                (vp_h - img_h) * 0.5
            } else {
                (vp_h * 0.5 - p_px.y).clamp(vp_h - img_h, 0.0)
            };
            (vp_w, vp_h, scale, ox, oy)
        }
    }
}

#[derive(Component)]
pub struct MinimapWrap;

#[derive(Component)]
pub struct MinimapRoot;

#[derive(Component)]
pub struct MinimapTitle;

#[derive(Component)]
pub struct MinimapToggleBtn;

#[derive(Component)]
pub struct MinimapToggleLabel;

#[derive(Component)]
pub struct MinimapViewport;

#[derive(Component)]
pub struct MinimapImage;

#[derive(Component)]
pub struct MinimapPlayerDot;

#[derive(Component)]
pub struct MinimapTargetDot;

#[derive(Component)]
pub struct MinimapNpcDot(pub usize);

#[derive(Component)]
pub struct MinimapPathDot(pub usize);

#[derive(Component)]
pub struct MinimapScenePos;

#[derive(Component)]
pub struct MinimapFooter;

fn parse_wor_lt_region(wor_text: &str) -> Option<(i32, i32)> {
    let mut in_main = false;
    let mut lt: Option<(i32, i32)> = None;
    let mut rect_lt: Option<(i32, i32)> = None;
    for raw in wor_text.lines() {
        let line = raw.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some(sec) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            in_main = sec.eq_ignore_ascii_case("MAIN");
            continue;
        }
        if !in_main {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        let k = k.trim();
        let nums: Vec<i32> = v
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter_map(|s| s.parse().ok())
            .collect();
        if k.eq_ignore_ascii_case("MapLTRegionIndex") && nums.len() >= 2 && nums[0] >= 0 {
            lt = Some((nums[0], nums[1]));
        } else if k.eq_ignore_ascii_case("rect") && nums.len() >= 4 {
            rect_lt = Some((nums[0], nums[1]));
        }
    }
    lt.or(rect_lt)
}

fn load_map_jpg(dir: &Path, images: &mut Assets<Image>) -> Option<(Handle<Image>, f32, f32, f32, f32)> {
    let name = dir.file_name()?.to_string_lossy();
    let parent = dir.parent()?;
    let jpg_path = parent.join(format!("{name}24.jpg"));
    let wor_path = parent.join(format!("{name}.wor"));

    let jpg_bytes = std::fs::read(&jpg_path).ok()?;
    let wor_bytes = std::fs::read(&wor_path).ok()?;
    let wor_text = jx_data::decode_gbk(&wor_bytes);
    let (lt_rx, lt_ry) = parse_wor_lt_region(&wor_text)?;

    let img = Image::from_buffer(
        &jpg_bytes,
        ImageType::Extension("jpg"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::default(),
    )
    .ok()?;
    let w = img.width() as f32;
    let h = img.height() as f32;
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let handle = images.add(img);
    Some((handle, w, h, lt_rx as f32 * REGION_SCENE_W, lt_ry as f32 * REGION_SCENE_H))
}

fn display_map_name(dir: Option<&Path>) -> String {
    let raw = dir
        .and_then(|d| d.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    match raw.as_str() {
        "" => "Giang Hồ".to_string(),
        "巴陵县" => "Ba Lăng Huyện".to_string(),
        "唐门" => "Đường Môn".to_string(),
        "武陵山" => "Vũ Lăng Sơn".to_string(),
        "白水洞迷宫" => "Bạch Thủy Động Mê Cung".to_string(),
        "伏流洞迷宫" => "Phục Lưu Động Mê Cung".to_string(),
        "南岳镇" => "Nam Nhạc Trấn".to_string(),
        "桃花源" => "Đào Hoa Nguyên".to_string(),
        "稻香村" => "Đạo Hương Thôn".to_string(),
        "江津村" => "Giang Tân Thôn".to_string(),
        "朱仙镇" => "Chu Tiên Trấn".to_string(),
        "扬州" => "Dương Châu".to_string(),
        "襄阳" => "Tương Dương".to_string(),
        "峨嵋派" => "Nga Mi".to_string(),
        "天忍教室内3" => "Thiên Nhẫn".to_string(),
        "少林派" => "Thiếu Lâm".to_string(),
        "五毒" => "Ngũ Độc".to_string(),
        "翠烟" => "Thúy Yên".to_string(),
        "昆仑派" => "Côn Lôn".to_string(),
        "丐帮" => "Cái Bang".to_string(),
        "凤翔" => "Phượng Tường".to_string(),
        "汴京" => "Biện Kinh".to_string(),
        "方丈禅室" => "Thiền Phòng".to_string(),
        "墨蛛寨" => "Mặc Chu Trại".to_string(),
        "前殿" => {
            let parent = dir
                .and_then(|d| d.parent())
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            match parent.as_str() {
                "峨嵋派" => "Nga Mi Điện".to_string(),
                "天王帮" => "Thiên Vương Điện".to_string(),
                _ => raw.clone(),
            }
        }
        "主房" => "Thúy Yên Phòng".to_string(),
        "宋金战场" => "Tống Kim".to_string(),
        other => other.to_string(),
    }
}

pub fn spawn_minimap_ui(
    commands: &mut Commands,
    font: Handle<Font>,
    files: &crate::Files,
    images: &mut Assets<Image>,
    mut state: ResMut<MinimapState>,
) {
    commands
        .spawn((
            crate::GameUi,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            GlobalZIndex(12),
            MinimapWrap,
        ))
        .with_children(|wrap| {
            let mut root_cmd = wrap.spawn((
                Node {
                    position_type: PositionType::Relative,
                    width: Val::Px(130.0),
                    height: Val::Px(144.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(0.0)),
                    border: UiRect::all(Val::Px(0.0)),
                    border_radius: BorderRadius::all(Val::Px(0.0)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor::all(BORDER_GOLD),
                UiBlocker,
                MinimapRoot,
            ));
            state.root_entity = Some(root_cmd.id());
            root_cmd.with_children(|root| {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(144.0),
                        width: Val::Px(130.0),
                        height: Val::Px(14.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Text::new("Bản đồ"),
                    TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                    TextFont { font: font.clone().into(), font_size: FontSize::Px(11.0), ..default() },
                    TextColor(TEXT_GOLD),
                    GlobalZIndex(13),
                    MinimapTitle,
                ));
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(-24.0),
                        top: Val::Px(129.0),
                        width: Val::Px(110.0),
                        height: Val::Px(14.0),
                        justify_content: JustifyContent::FlexEnd,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Text::new(""),
                    TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                    TextFont { font: font.clone().into(), font_size: FontSize::Px(11.0), ..default() },
                    TextColor(TEXT_MAIN),
                    MinimapScenePos,
                ));
                for (left, vpath) in [
                    (87.0, "\\Spr\\Ui3\\小地图\\小地图－切换按钮0.spr"),
                    (101.0, "\\Spr\\Ui3\\小地图\\小地图－世界大地图按钮.spr"),
                ] {
                    let mut btn = root.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(left),
                            top: Val::Px(129.0),
                            width: Val::Px(14.0),
                            height: Val::Px(14.0),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(BG_BTN),
                        BorderColor::all(BORDER_DIM),
                        MinimapToggleBtn,
                    ));
                    if let Some(spr) = files.spr(vpath) {
                        if let Some(img) = frame_image(&spr, 0) {
                            btn.insert(ImageNode::new(images.add(img)));
                        }
                    }
                }


                // Map viewport (clipped)
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(1.0),
                        top: Val::Px(1.0),
                        width: Val::Px(COMPACT_VP_W),
                        height: Val::Px(COMPACT_VP_H),
                        overflow: Overflow::clip(),
                        border: UiRect::all(Val::Px(0.0)),
                        border_radius: BorderRadius::all(Val::Px(0.0)),
                        ..default()
                    },
                    BackgroundColor(BG_VP),
                    BorderColor::all(BORDER_DIM),
                    MinimapViewport,
                ))
                .with_children(|vp| {
                    vp.spawn((
                        ImageNode::default(),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            top: Val::Px(0.0),
                            width: Val::Px(COMPACT_VP_W),
                            height: Val::Px(COMPACT_VP_H),
                            ..default()
                        },
                        Visibility::Hidden,
                        MinimapImage,
                    ));

                    for i in 0..MAX_NPC_DOTS {
                        vp.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(0.0),
                                top: Val::Px(0.0),
                                width: Val::Px(5.0),
                                height: Val::Px(5.0),
                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(DOT_NPC),
                            Visibility::Hidden,
                            MinimapNpcDot(i),
                        ));
                    }

                    for i in 0..MAX_PATH_DOTS {
                        vp.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(0.0),
                                top: Val::Px(0.0),
                                width: Val::Px(4.0),
                                height: Val::Px(4.0),
                                border_radius: BorderRadius::all(Val::Px(2.0)),
                                ..default()
                            },
                            BackgroundColor(DOT_TARGET),
                            Visibility::Hidden,
                            MinimapPathDot(i),
                        ));
                    }

                    vp.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            top: Val::Px(0.0),
                            width: Val::Px(7.0),
                            height: Val::Px(7.0),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(4.0)),
                            ..default()
                        },
                        BackgroundColor(DOT_TARGET),
                        BorderColor::all(Color::BLACK),
                        Visibility::Hidden,
                        MinimapTargetDot,
                    ));

                    vp.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            top: Val::Px(0.0),
                            width: Val::Px(8.0),
                            height: Val::Px(8.0),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(4.0)),
                            ..default()
                        },
                        BackgroundColor(DOT_PLAYER),
                        BorderColor::all(Color::BLACK),
                        Visibility::Inherited,
                        MinimapPlayerDot,
                    ));
                });

                // Expanded-mode footer tip
                root.spawn((
                    Text::new("Click lên bản đồ để tự động tìm đường · Nhấn Tab hoặc Esc để thu nhỏ"),
                    TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                    TextFont { font: font.into(), font_size: FontSize::Px(11.5), ..default() },
                    TextColor(TEXT_MUTED),
                    Node {
                        display: Display::None,
                        ..default()
                    },
                    MinimapFooter,
                ));
            });
        });
}

/// Reload `*24.jpg` whenever the active map directory changes (initial spawn or warp).
pub fn sync_minimap_asset(
    f: Res<Form>,
    view: Res<MapView>,
    mut images: ResMut<Assets<Image>>,
    mut state: ResMut<MinimapState>,
) {
    if !f.in_game {
        return;
    }
    if state.loaded_dir == view.dir {
        return;
    }
    state.loaded_dir = view.dir.clone();
    state.has_image = false;
    if let Some(ref dir) = view.dir {
        if let Some((handle, w, h, lt_x, lt_y)) = load_map_jpg(dir, &mut images) {
            state.image_handle = handle;
            state.img_w = w;
            state.img_h = h;
            state.lt_scene_x = lt_x;
            state.lt_scene_y = lt_y;
            state.has_image = true;
            info!(
                "minimap loaded for {}: {}x{}, lt=({}, {})",
                dir.display(),
                w as i32,
                h as i32,
                lt_x as i32,
                lt_y as i32
            );
        } else {
            warn!("no minimap *24.jpg for {}", dir.display());
        }
    }
}

/// Handles `Tab` toggle, `Esc` collapse, toggle button click, and click-to-move on the minimap.
pub fn update_minimap_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    f: Res<Form>,
    dialog: Res<DialogState>,
    chat: Res<crate::chat_ui::ChatState>,
    audio: Res<Audio>,
    mut state: ResMut<MinimapState>,
    mut toggle_q: Query<
        (&ComputedNode, &UiGlobalTransform, &mut BackgroundColor, &mut BorderColor),
        (With<MinimapToggleBtn>, Without<MinimapViewport>),
    >,
    vp_q: Query<(&ComputedNode, &UiGlobalTransform), (With<MinimapViewport>, Without<MinimapToggleBtn>)>,
) {
    if !f.in_game || dialog.open || chat.input_open || chat.notes_draft.is_some() {
        state.hover_coords = None;
        return;
    }

    if keys.just_pressed(KeyCode::Tab) {
        state.expanded = !state.expanded;
        audio.play_ui(UiSound::WndOpenClose);
    } else if keys.just_pressed(KeyCode::Escape) && state.expanded {
        state.expanded = false;
        audio.play_ui(UiSound::WndOpenClose);
    }

    let phys_cursor = win.iter().next().and_then(|w| w.physical_cursor_position());
    let released = mouse.just_released(MouseButton::Left);

    for (cn, tf, mut bg, mut border) in &mut toggle_q {
        let hot = cn.size.x > 0.0 && phys_cursor.is_some_and(|pt| cn.contains_point(*tf, pt));
        if hot && !state.toggle_was_hot {
            audio.play_ui(UiSound::OverOutgameBtn);
        }
        state.toggle_was_hot = hot;
        bg.0 = if hot { BG_BTN_HOVER } else { BG_BTN };
        *border = BorderColor::all(if hot || state.expanded { BORDER_GOLD_HI } else { BORDER_DIM });
        if hot && released {
            state.expanded = !state.expanded;
            audio.play_ui(UiSound::WndOpenClose);
        }
    }

    state.hover_coords = None;
    if let (Some(pt), Ok((cn, tf))) = (phys_cursor, vp_q.single()) {
        if cn.size.x > 0.0 && cn.size.y > 0.0 && cn.contains_point(*tf, pt) {
            let top_left = tf.translation - cn.size * 0.5;
            let frac = ((pt - top_left) / cn.size).clamp(Vec2::ZERO, Vec2::ONE);
            let local = Vec2::new(frac.x * state.vp_w, frac.y * state.vp_h);
            if let Some(scene_pos) = state.viewport_local_to_scene(local) {
                state.hover_coords = Some((scene_pos.x as i32, scene_pos.y as i32));
                if released {
                    state.pending_move_target = Some(scene_pos);
                }
            }
        }
    }
}

/// Sync minimap container layout (compact corner vs expanded center), image crop/scale, and markers.
pub fn sync_minimap_ui(
    f: Res<Form>,
    win: Query<&Window>,
    view: Res<MapView>,
    mut state: ResMut<MinimapState>,
    player_q: Query<&Player>,
    npcs_q: Query<&NpcMark>,
    mut wrap_q: Query<
        (&mut Node, &mut GlobalZIndex),
        (
            With<MinimapWrap>,
            Without<MinimapViewport>,
            Without<MinimapImage>,
            Without<MinimapPlayerDot>,
            Without<MinimapTargetDot>,
            Without<MinimapNpcDot>,
            Without<MinimapPathDot>,
            Without<MinimapFooter>,
            Without<MinimapScenePos>,
        ),
    >,
    mut vp_q: Query<
        &mut Node,
        (
            With<MinimapViewport>,
            Without<MinimapWrap>,
            Without<MinimapImage>,
            Without<MinimapPlayerDot>,
            Without<MinimapTargetDot>,
            Without<MinimapNpcDot>,
            Without<MinimapPathDot>,
            Without<MinimapFooter>,
            Without<MinimapScenePos>,
        ),
    >,
    mut img_q: Query<
        (&mut ImageNode, &mut Node, &mut Visibility),
        (
            With<MinimapImage>,
            Without<MinimapWrap>,
            Without<MinimapViewport>,
            Without<MinimapPlayerDot>,
            Without<MinimapTargetDot>,
            Without<MinimapNpcDot>,
            Without<MinimapPathDot>,
            Without<MinimapFooter>,
            Without<MinimapScenePos>,
        ),
    >,
    mut player_dot_q: Query<
        (&mut Node, &mut Visibility),
        (
            With<MinimapPlayerDot>,
            Without<MinimapWrap>,
            Without<MinimapViewport>,
            Without<MinimapImage>,
            Without<MinimapTargetDot>,
            Without<MinimapNpcDot>,
            Without<MinimapPathDot>,
            Without<MinimapFooter>,
            Without<MinimapScenePos>,
        ),
    >,
    mut target_dot_q: Query<
        (&mut Node, &mut Visibility),
        (
            With<MinimapTargetDot>,
            Without<MinimapWrap>,
            Without<MinimapViewport>,
            Without<MinimapImage>,
            Without<MinimapPlayerDot>,
            Without<MinimapNpcDot>,
            Without<MinimapPathDot>,
            Without<MinimapFooter>,
            Without<MinimapScenePos>,
        ),
    >,
    mut npc_dots_q: Query<
        (&MinimapNpcDot, &mut Node, &mut BackgroundColor, &mut Visibility),
        (
            Without<MinimapWrap>,
            Without<MinimapViewport>,
            Without<MinimapImage>,
            Without<MinimapPlayerDot>,
            Without<MinimapTargetDot>,
            Without<MinimapPathDot>,
            Without<MinimapFooter>,
            Without<MinimapScenePos>,
        ),
    >,
    mut title_q: Query<
        (&mut Text, &mut Node),
        (
            With<MinimapTitle>,
            Without<MinimapToggleLabel>,
            Without<MinimapScenePos>,
            Without<MinimapWrap>,
            Without<MinimapViewport>,
            Without<MinimapImage>,
            Without<MinimapPlayerDot>,
            Without<MinimapTargetDot>,
            Without<MinimapNpcDot>,
            Without<MinimapPathDot>,
            Without<MinimapFooter>,
        ),
    >,
    mut toggle_lbl_q: Query<
        &mut Text,
        (With<MinimapToggleLabel>, Without<MinimapTitle>, Without<MinimapScenePos>),
    >,
    mut scene_pos_q: Query<
        (&mut Text, &mut Node),
        (
            With<MinimapScenePos>,
            Without<MinimapTitle>,
            Without<MinimapToggleLabel>,
            Without<MinimapWrap>,
            Without<MinimapViewport>,
            Without<MinimapImage>,
            Without<MinimapPlayerDot>,
            Without<MinimapTargetDot>,
            Without<MinimapNpcDot>,
            Without<MinimapPathDot>,
            Without<MinimapFooter>,
        ),
    >,
    mut footer_q: Query<
        &mut Node,
        (
            With<MinimapFooter>,
            Without<MinimapWrap>,
            Without<MinimapViewport>,
            Without<MinimapImage>,
            Without<MinimapPlayerDot>,
            Without<MinimapTargetDot>,
            Without<MinimapNpcDot>,
            Without<MinimapPathDot>,
            Without<MinimapScenePos>,
        ),
    >,
) {
    if !f.in_game {
        return;
    }
    let Ok(player) = player_q.single() else { return };
    let (win_w, win_h) = win
        .iter()
        .next()
        .map(|w| (w.width(), w.height()))
        .unwrap_or((800.0, 600.0));

    let (vp_w, vp_h, scale, ox, oy) = state.compute_layout(win_w, win_h, player.pos);
    state.vp_w = vp_w;
    state.vp_h = vp_h;
    state.scale = scale;
    state.offset_x = ox;
    state.offset_y = oy;

    for (mut node, mut z) in &mut wrap_q {
        if state.expanded {
            node.left = Val::Px(0.0);
            node.right = Val::Px(0.0);
            node.top = Val::Px(0.0);
            node.bottom = Val::Px(0.0);
            node.width = Val::Percent(100.0);
            node.height = Val::Percent(100.0);
            z.0 = 26;
        } else {
            node.left = Val::Auto;
            node.right = Val::Px(0.0);
            node.top = Val::Px(0.0);
            node.bottom = Val::Auto;
            node.width = Val::Auto;
            node.height = Val::Auto;
            z.0 = 12;
        }
    }

    for mut node in &mut vp_q {
        node.width = Val::Px(vp_w);
        node.height = Val::Px(vp_h);
        if state.expanded {
            node.position_type = PositionType::Relative;
            node.left = Val::Px(0.0);
            node.top = Val::Px(0.0);
        } else {
            node.position_type = PositionType::Absolute;
            node.left = Val::Px(1.0);
            node.top = Val::Px(1.0);
        }
    }

    for (mut img, mut node, mut vis) in &mut img_q {
        if state.has_image {
            if img.image != state.image_handle {
                img.image = state.image_handle.clone();
            }
            node.left = Val::Px(ox);
            node.top = Val::Px(oy);
            node.width = Val::Px(state.img_w * scale);
            node.height = Val::Px(state.img_h * scale);
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    let to_vp = |sx: f32, sy: f32| -> Vec2 {
        let p = state.scene_to_map_px(sx, sy);
        Vec2::new(ox + p.x * scale, oy + p.y * scale)
    };

    if let Ok((mut node, mut vis)) = player_dot_q.single_mut() {
        if state.has_image {
            let p = to_vp(player.pos.x, player.pos.y);
            node.left = Val::Px(p.x - 4.0);
            node.top = Val::Px(p.y - 4.0);
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    if let Ok((mut node, mut vis)) = target_dot_q.single_mut() {
        if let (true, Some(t)) = (state.has_image, player.path_goal.or(player.target)) {
            let p = to_vp(t.x, t.y);
            if p.x >= -4.0 && p.x <= vp_w + 4.0 && p.y >= -4.0 && p.y <= vp_h + 4.0 {
                node.left = Val::Px(p.x - 3.5);
                node.top = Val::Px(p.y - 3.5);
                *vis = Visibility::Inherited;
            } else {
                *vis = Visibility::Hidden;
            }
        } else {
            *vis = Visibility::Hidden;
        }
    }

    let mut visible_npcs: Vec<(Vec2, Color)> = Vec::new();
    if state.has_image {
        for n in &npcs_q {
            if n.action == NpcAction::Dead {
                continue;
            }
            let p = to_vp(n.x as f32, n.y as f32);
            if p.x >= -3.0 && p.x <= vp_w + 3.0 && p.y >= -3.0 && p.y <= vp_h + 3.0 {
                let col = if n.kind == 0 { DOT_MONSTER } else { DOT_NPC };
                visible_npcs.push((p, col));
                if visible_npcs.len() >= MAX_NPC_DOTS {
                    break;
                }
            }
        }
    }
    for (dot, mut node, mut bg, mut vis) in &mut npc_dots_q {
        if let Some(&(p, col)) = visible_npcs.get(dot.0) {
            node.left = Val::Px(p.x - 2.5);
            node.top = Val::Px(p.y - 2.5);
            bg.0 = col;
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    let map_name = display_map_name(view.dir.as_deref());
    let title_str = if let Some((hx, hy)) = state.hover_coords {
        format!("{map_name}  ({}, {})", hx / 100, hy / 100)
    } else if state.expanded {
        format!(
            "Bản đồ · {map_name}  ({}, {})",
            player.pos.x as i32 / 100,
            player.pos.y as i32 / 100
        )
    } else {
        map_name
    };
    for (mut t, mut n) in &mut title_q {
        t.0 = title_str.clone();
        if state.expanded {
            n.position_type = PositionType::Relative;
            n.left = Val::Auto;
            n.top = Val::Auto;
            n.width = Val::Px(vp_w);
        } else {
            n.position_type = PositionType::Absolute;
            n.left = Val::Px(0.0);
            n.top = Val::Px(144.0);
            n.width = Val::Px(130.0);
        }
    }
    for (mut t, mut n) in &mut scene_pos_q {
        n.display = if state.expanded {
            Display::None
        } else {
            Display::Flex
        };
        let (cx, cy) = state
            .hover_coords
            .unwrap_or((player.pos.x as i32, player.pos.y as i32));
        t.0 = format!("{}, {}", cx / 100, cy / 100);
    }
    for mut t in &mut toggle_lbl_q {
        t.0 = if state.expanded {
            "[Tab] Thu nhỏ".into()
        } else {
            "[Tab] Phóng to".into()
        };
    }
    for mut node in &mut footer_q {
        node.display = if state.expanded {
            Display::Flex
        } else {
            Display::None
        };
    }
}

pub fn sync_minimap_root_height(
    state: Res<MinimapState>,
    mut root_q: Query<&mut Node, (With<MinimapRoot>, Without<MinimapToggleBtn>)>,
    mut toggle_q: Query<&mut Node, (With<MinimapToggleBtn>, Without<MinimapRoot>)>,
) {
    for mut node in &mut root_q {
        node.width = if state.expanded {
            Val::Auto
        } else {
            Val::Px(130.0)
        };
        node.height = if state.expanded {
            Val::Auto
        } else {
            Val::Px(144.0)
        };
    }
    for mut node in &mut toggle_q {
        node.display = if state.expanded {
            Display::None
        } else {
            Display::Flex
        };
    }
}

/// Render breadcrumb trail dots for the active A* path across the minimap viewport.
pub fn sync_minimap_path_dots(
    f: Res<Form>,
    state: Res<MinimapState>,
    player_q: Query<&Player>,
    mut dots_q: Query<(&MinimapPathDot, &mut Node, &mut Visibility)>,
) {
    if !f.in_game {
        return;
    }
    let Ok(player) = player_q.single() else { return };

    let mut samples: Vec<Vec2> = Vec::new();
    if state.has_image && player.path_goal.is_some() {
        let mut poly = Vec::with_capacity(2 + player.path.len());
        poly.push(player.pos);
        if let Some(t) = player.target {
            poly.push(t);
        }
        poly.extend(player.path.iter().copied());

        let to_vp = |sx: f32, sy: f32| -> Vec2 {
            let p = state.scene_to_map_px(sx, sy);
            Vec2::new(state.offset_x + p.x * state.scale, state.offset_y + p.y * state.scale)
        };
        let vp_pts: Vec<Vec2> = poly.into_iter().map(|pt| to_vp(pt.x, pt.y)).collect();
        let total_vp_len: f32 = vp_pts.windows(2).map(|w| w[0].distance(w[1])).sum();
        if total_vp_len > 6.0 {
            let step = (total_vp_len / (MAX_PATH_DOTS as f32 + 1.0)).max(6.0);
            let mut next_d = step;
            let mut acc = 0.0f32;
            for seg in vp_pts.windows(2) {
                let len = seg[0].distance(seg[1]);
                if len <= f32::EPSILON {
                    continue;
                }
                while acc + len >= next_d && samples.len() < MAX_PATH_DOTS {
                    let frac = (next_d - acc) / len;
                    let pt = seg[0].lerp(seg[1], frac);
                    if pt.x >= -2.0
                        && pt.x <= state.vp_w + 2.0
                        && pt.y >= -2.0
                        && pt.y <= state.vp_h + 2.0
                    {
                        samples.push(pt);
                    }
                    next_d += step;
                }
                acc += len;
            }
        }
    }

    for (dot, mut node, mut vis) in &mut dots_q {
        if let Some(&p) = samples.get(dot.0) {
            node.left = Val::Px(p.x - 2.0);
            node.top = Val::Px(p.y - 2.0);
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wor_parser_and_minimap_coordinate_roundtrip() {
        let wor = "[MAIN]\r\nHaveMap=1\r\nrect=82,89,114,108\r\n";
        assert_eq!(parse_wor_lt_region(wor), Some((82, 89)));

        let st = MinimapState {
            expanded: false,
            has_image: true,
            img_w: 1056.0,
            img_h: 704.0,
            lt_scene_x: 82.0 * 512.0,
            lt_scene_y: 89.0 * 1024.0,
            ..default()
        };
        let sx = 50_000.0;
        let sy = 100_000.0;
        let px = st.scene_to_map_px(sx, sy);
        let back = st.map_px_to_scene(px.x, px.y);
        assert!((back.x - sx).abs() < 0.01);
        assert!((back.y - sy).abs() < 0.01);

        let (vp_w, vp_h, scale, ox, oy) = st.compute_layout(1280.0, 720.0, Vec2::new(sx, sy));
        assert_eq!((vp_w, vp_h, scale), (COMPACT_VP_W, COMPACT_VP_H, 1.0));
        assert!(ox <= 0.0 && oy <= 0.0);

        let mut expanded = st;
        expanded.expanded = true;
        let (evw, evh, esc, eox, eoy) = expanded.compute_layout(1280.0, 720.0, Vec2::new(sx, sy));
        assert!(evw > COMPACT_VP_W && evh > COMPACT_VP_H);
        assert!(esc > 0.25 && esc <= 1.5);
        assert_eq!((eox, eoy), (0.0, 0.0));
    }

    #[test]
    fn display_map_name_covers_loaded_tier1_maps() {
        let cases = [
            ("53", "两湖区/巴陵县", "Ba Lăng Huyện"),
            ("25", "西南北区/唐门", "Đường Môn"),
            ("70", "两湖区/武陵山/武陵山", "Vũ Lăng Sơn"),
            ("71", "两湖区/武陵山/白水洞迷宫", "Bạch Thủy Động Mê Cung"),
            ("73", "两湖区/武陵山/伏流洞迷宫", "Phục Lưu Động Mê Cung"),
            ("13", "西南北区/峨嵋派/峨嵋派", "Nga Mi"),
            ("49", "中原北区/天忍教/天忍教室内3", "Thiên Nhẫn"),
            ("103", "中原北区/少林派/少林派", "Thiếu Lâm"),
            ("183", "江南区/五毒教/五毒", "Ngũ Độc"),
            ("154", "西南南区/翠烟门/翠烟", "Thúy Yên"),
            ("131", "西北北区/昆仑派/昆仑派", "Côn Lôn"),
            ("115", "中原南区/丐帮/丐帮", "Cái Bang"),
            ("1", "西北南区/凤翔", "Phượng Tường"),
            ("101", "中原南区/稻香村", "Đạo Hương Thôn"),
            ("37", "中原北区/汴京/汴京", "Biện Kinh"),
            ("109", "中原北区/少林派/方丈禅室", "Thiền Phòng"),
            ("186", "江南区/五毒教/墨蛛寨", "Mặc Chu Trại"),
            ("16", "西南北区/峨嵋派/前殿", "Nga Mi Điện"),
            ("60", "两湖区/天王帮/前殿", "Thiên Vương Điện"),
            ("161", "西南南区/翠烟门/主房", "Thúy Yên Phòng"),
            ("44", "中原北区/宋金战场", "Tống Kim"),
        ];
        for (world, rel, want) in cases {
            let dir = Path::new("data/client/maps").join(rel);
            let got = display_map_name(Some(&dir));
            assert_eq!(got, want, "world {world} ({rel})");
            assert!(
                !got.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)),
                "world {world} ({rel}) still contains Han characters: {got}"
            );
        }
        let nga_mi = display_map_name(Some(&Path::new("data/client/maps").join("西南北区/峨嵋派/前殿")));
        let thien_vuong = display_map_name(Some(&Path::new("data/client/maps").join("两湖区/天王帮/前殿")));
        assert_ne!(nga_mi, thien_vuong, "the two 前殿 maps (world 16 and 60) need different labels");
    }

    #[test]
    fn root_height_system_initializes_without_query_conflicts() {
        let mut app = App::new();
        app.init_resource::<MinimapState>()
            .add_systems(Update, sync_minimap_root_height);
        app.update();
    }

    #[test]
    fn loads_baling_minimap_jpg_from_client_tree() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client/maps/两湖区/巴陵县");
        if !dir.is_dir() {
            return;
        }
        let mut images = Assets::<Image>::default();
        let (_, w, h, lt_x, lt_y) = load_map_jpg(&dir, &mut images).expect("baling 24.jpg");
        assert_eq!((w as i32, h as i32), (1056, 704));
        assert_eq!((lt_x as i32, lt_y as i32), (82 * 512, 89 * 1024));
    }
}
