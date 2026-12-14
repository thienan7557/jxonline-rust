//! Options window (`选项.ini`): brightness/music/sound sliders + fullscreen toggle.

use bevy::prelude::*;
use bevy::window::{MonitorSelection, WindowMode};

use crate::audio::Audio;
use crate::files::Files;
use crate::hud_ui::{spawn_ui_sprite_full, txt_nowrap, UiBlocker, BORDER_DIM};
use crate::Form;

pub const SETTINGS_LEFT: f32 = 297.0;
pub const SETTINGS_TOP: f32 = 160.0;
pub const SETTINGS_W: f32 = 205.0;
pub const SETTINGS_H: f32 = 252.0;
pub const SLIDER_X: f32 = 77.0;
pub const SLIDER_W: f32 = 105.0;
pub const THUMB_W: f32 = 27.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SliderKind {
    Brightness,
    Music,
    Sound,
}

impl SliderKind {
    pub fn top(self) -> f32 {
        match self {
            SliderKind::Brightness => 47.0,
            SliderKind::Music => 76.0,
            SliderKind::Sound => 105.0,
        }
    }
}

pub fn slider_value_from_x(client_x: f32) -> u8 {
    let rel = ((client_x - SLIDER_X) / (SLIDER_W - THUMB_W)).clamp(0.0, 1.0);
    (rel * 100.0).round() as u8
}

pub fn thumb_left(value: u8) -> f32 {
    SLIDER_X + (value.min(100) as f32 / 100.0) * (SLIDER_W - THUMB_W)
}

pub fn brightness_to_ev(value: u8) -> f32 {
    (value.min(100) as f32 - 50.0) / 25.0
}

pub fn window_mode_for(fullscreen: bool) -> WindowMode {
    if fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    }
}

#[derive(Resource)]
pub struct SettingsState {
    pub open: bool,
    pub brightness: u8,
    pub music: u8,
    pub sound: u8,
    pub fullscreen: bool,
    pub synced_from_audio: bool,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            open: false,
            brightness: 50,
            music: 80,
            sound: 100,
            fullscreen: false,
            synced_from_audio: false,
        }
    }
}

#[derive(Component)]
pub struct SettingsPanel;

#[derive(Component)]
pub struct SliderThumb(pub SliderKind);

#[derive(Component)]
pub struct SettingsCloseBtn;

#[derive(Component)]
pub struct FullscreenToggleBtn;

#[derive(Component)]
pub struct FullscreenCheck;

pub fn spawn_settings_panel(
    commands: &mut Commands,
    font: &Handle<Font>,
    files: &Files,
    images: &mut Assets<Image>,
) {
    commands
        .spawn((
            crate::GameUi,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(SETTINGS_LEFT),
                top: Val::Px(SETTINGS_TOP),
                width: Val::Px(SETTINGS_W),
                height: Val::Px(SETTINGS_H),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::NONE),
            GlobalZIndex(25),
            UiBlocker,
            SettingsPanel,
        ))
        .with_children(|panel| {
            spawn_ui_sprite_full(panel, files, images, "\\Spr\\Ui3\\系统选项\\选项3.spr", 0.0, 0.0, SETTINGS_W, SETTINGS_H);

            for kind in [SliderKind::Brightness, SliderKind::Music, SliderKind::Sound] {
                panel.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(SLIDER_X),
                        top: Val::Px(kind.top()),
                        width: Val::Px(THUMB_W),
                        height: Val::Px(13.0),
                        ..default()
                    },
                    ImageNode::default(),
                    SliderThumb(kind),
                ));
            }

            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(7.0),
                    top: Val::Px(163.0),
                    width: Val::Px(120.0),
                    height: Val::Px(16.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Text::new("Toàn màn hình"),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                TextColor(Color::srgb_u8(254, 255, 195)),
                FullscreenToggleBtn,
            ));
            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(87.0),
                    top: Val::Px(163.0),
                    width: Val::Px(14.0),
                    height: Val::Px(14.0),
                    display: Display::None,
                    ..default()
                },
                ImageNode::default(),
                FullscreenCheck,
            ));

            panel
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(53.0),
                        top: Val::Px(218.0),
                        width: Val::Px(97.0),
                        height: Val::Px(29.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    BorderColor::all(BORDER_DIM),
                    SettingsCloseBtn,
                ))
                .with_children(|b| {
                    if let Some(spr) = files.spr("\\spr\\Ui3\\技能\\技能－关闭.spr") {
                        if let Some(img) = crate::files::frame_image(&spr, 0) {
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

fn apply_window_mode(win: &mut Window, fullscreen: bool) {
    win.mode = window_mode_for(fullscreen);
    if !fullscreen {
        win.resolution = (crate::W as u32, crate::H as u32).into();
    }
}

pub fn update_settings_ui(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut win_q: Query<&mut Window>,
    f: Res<Form>,
    chat: Res<crate::chat_ui::ChatState>,
    mut settings: ResMut<SettingsState>,
    mut audio: ResMut<Audio>,
    mut env_opened: Local<bool>,
    panel_q: Query<(&ComputedNode, &UiGlobalTransform), With<SettingsPanel>>,
    close_q: Query<(&ComputedNode, &UiGlobalTransform), With<SettingsCloseBtn>>,
    fs_q: Query<(&ComputedNode, &UiGlobalTransform), With<FullscreenToggleBtn>>,
) {
    if !f.in_game {
        return;
    }
    if !settings.synced_from_audio {
        settings.synced_from_audio = true;
        settings.music = (audio.master_volume() * 100.0).round().clamp(0.0, 100.0) as u8;
        settings.sound = (audio.sfx_volume() * 100.0).round().clamp(0.0, 100.0) as u8;
        if let Ok(v) = std::env::var("JX_BRIGHTNESS") {
            if let Ok(parsed) = v.parse::<u8>() {
                settings.brightness = parsed.min(100);
            }
        }
    }
    if !*env_opened {
        *env_opened = true;
        if std::env::var_os("JX_OPEN_SETTINGS").is_some() {
            settings.open = true;
        }
    }
    if keys.just_pressed(KeyCode::F11) {
        settings.fullscreen = !settings.fullscreen;
        for mut w in &mut win_q {
            apply_window_mode(&mut w, settings.fullscreen);
        }
        return;
    }
    if chat.input_open || chat.notes_draft.is_some() {
        return;
    }
    if keys.just_pressed(KeyCode::F10) {
        settings.open = !settings.open;
        return;
    }
    if !settings.open {
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        settings.open = false;
        return;
    }

    let phys_cursor = win_q.iter().next().and_then(|w| w.physical_cursor_position());
    let Some(cursor) = phys_cursor else { return };
    let hit = |cn: &ComputedNode, tf: &UiGlobalTransform| {
        cn.size.x > 0.0 && cn.contains_point(*tf, cursor)
    };

    if mouse.just_released(MouseButton::Left) && close_q.iter().any(|(cn, tf)| hit(cn, tf)) {
        settings.open = false;
        return;
    }
    if mouse.just_released(MouseButton::Left) && fs_q.iter().any(|(cn, tf)| hit(cn, tf)) {
        settings.fullscreen = !settings.fullscreen;
        for mut w in &mut win_q {
            apply_window_mode(&mut w, settings.fullscreen);
        }
        return;
    }

    if mouse.pressed(MouseButton::Left) {
        let Some((pcn, ptf)) = panel_q.iter().next() else { return };
        if pcn.size.x <= 0.0 {
            return;
        }
        let origin = ptf.to_scale_angle_translation().2;
        let inv_scale = pcn.inverse_scale_factor();
        let local_x = (cursor.x - origin.x) * inv_scale;
        let local_y = (cursor.y - origin.y) * inv_scale;
        for kind in [SliderKind::Brightness, SliderKind::Music, SliderKind::Sound] {
            let top = kind.top();
            if local_x >= SLIDER_X - 4.0
                && local_x <= SLIDER_X + SLIDER_W + 4.0
                && local_y >= top - 3.0
                && local_y <= top + 16.0
            {
                let value = slider_value_from_x(local_x);
                match kind {
                    SliderKind::Brightness => settings.brightness = value,
                    SliderKind::Music => {
                        settings.music = value;
                        audio.set_volume(value as f32 / 100.0);
                    }
                    SliderKind::Sound => {
                        settings.sound = value;
                        audio.set_sfx_volume(value as f32 / 100.0);
                    }
                }
            }
        }
    }
}

pub fn sync_settings_ui(
    mut commands: Commands,
    f: Res<Form>,
    settings: Res<SettingsState>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    mut cam_q: Query<(Entity, Option<&mut bevy::render::view::ColorGrading>), With<Camera2d>>,
    mut panel_q: Query<&mut Node, With<SettingsPanel>>,
    mut thumbs_q: Query<(&SliderThumb, &mut Node, &mut ImageNode), (Without<SettingsPanel>, Without<FullscreenCheck>)>,
    mut checks_q: Query<(&FullscreenCheck, &mut Node, &mut ImageNode), (Without<SettingsPanel>, Without<SliderThumb>)>,
    mut check_cache: Local<Option<Handle<Image>>>,
    mut thumb_cache: Local<Option<Handle<Image>>>,
    mut check_tried: Local<bool>,
    mut thumb_tried: Local<bool>,
) {
    if !f.in_game {
        return;
    }
    let target_ev = brightness_to_ev(settings.brightness);
    for (entity, grading) in &mut cam_q {
        match grading {
            Some(mut g) => {
                if (g.global.exposure - target_ev).abs() > f32::EPSILON {
                    g.global.exposure = target_ev;
                }
            }
            None => {
                if target_ev != 0.0 {
                    let mut g = bevy::render::view::ColorGrading::default();
                    g.global.exposure = target_ev;
                    commands.entity(entity).insert(g);
                }
            }
        }
    }
    let want_disp = if settings.open {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut panel_q {
        if node.display != want_disp {
            node.display = want_disp;
        }
    }
    if check_cache.is_none() && !*check_tried {
        *check_tried = true;
        if let Some(spr) = files.spr("\\Spr\\Ui3\\系统选项\\订阅打勾按钮.spr") {
            if let Some(img) = crate::files::frame_image(&spr, 1) {
                *check_cache = Some(images.add(img));
            }
        }
    }
    if thumb_cache.is_none() && !*thumb_tried {
        *thumb_tried = true;
        if let Some(spr) = files.spr("\\Spr\\Ui3\\系统选项\\通用拖动条-横.spr") {
            if let Some(img) = crate::files::frame_image(&spr, 0) {
                *thumb_cache = Some(images.add(img));
            }
        }
    }
    let value_of = |kind: SliderKind| match kind {
        SliderKind::Brightness => settings.brightness,
        SliderKind::Music => settings.music,
        SliderKind::Sound => settings.sound,
    };
    for (thumb, mut node, mut img) in &mut thumbs_q {
        node.left = Val::Px(thumb_left(value_of(thumb.0)));
        if let Some(h) = thumb_cache.as_ref() {
            if img.image != *h {
                img.image = h.clone();
            }
        }
    }
    for (_check, mut node, mut img) in &mut checks_q {
        node.display = if settings.fullscreen {
            Display::Flex
        } else {
            Display::None
        };
        if let Some(h) = check_cache.as_ref() {
            if img.image != *h {
                img.image = h.clone();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_mapping_cases() {
        assert_eq!(slider_value_from_x(SLIDER_X), 0);
        assert_eq!(slider_value_from_x(SLIDER_X + (SLIDER_W - THUMB_W)), 100);
        assert_eq!(slider_value_from_x(SLIDER_X + (SLIDER_W - THUMB_W) / 2.0), 50);
        assert_eq!(slider_value_from_x(SLIDER_X - 50.0), 0);
        assert_eq!(slider_value_from_x(SLIDER_X + 500.0), 100);
        assert_eq!(thumb_left(0), SLIDER_X);
        assert_eq!(thumb_left(100), SLIDER_X + SLIDER_W - THUMB_W);
        assert_eq!(thumb_left(50), SLIDER_X + (SLIDER_W - THUMB_W) / 2.0);
    }

    #[test]
    fn brightness_ev_mapping_cases() {
        assert_eq!(brightness_to_ev(0), -2.0);
        assert_eq!(brightness_to_ev(50), 0.0);
        assert_eq!(brightness_to_ev(75), 1.0);
        assert_eq!(brightness_to_ev(100), 2.0);
        assert_eq!(brightness_to_ev(200), 2.0);
    }

    #[test]
    fn window_mode_mapping_cases() {
        assert!(matches!(window_mode_for(false), WindowMode::Windowed));
        assert!(matches!(
            window_mode_for(true),
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        ));
    }
}
