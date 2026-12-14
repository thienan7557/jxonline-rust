//! Generic loader for the original UI `.ini` files (`Ui/<theme>/*.ini`).
//! Each section is an element: Left/Top/Width/Height, Image=*.spr, and for
//! buttons Up/Down/Over frame numbers (CheckBox=1 toggles).

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::files::{full_frame_image, Files};

pub const W: f32 = 800.0;
pub const H: f32 = 600.0;

#[derive(Clone, Copy, Default, Debug)]
pub struct Rect4 {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect4 {
    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.x && p.x <= self.x + self.w && p.y >= self.y && p.y <= self.y + self.h
    }
    /// Top-left of this rect in Bevy world space (window centred on origin).
    pub fn top_left(&self) -> Vec3 {
        Vec3::new(self.x - W / 2.0, H / 2.0 - self.y, 0.0)
    }
}

pub struct Section {
    pub name: String,
    pub keys: HashMap<String, String>,
}

impl Section {
    pub fn num(&self, k: &str) -> Option<f32> {
        self.keys.get(&k.to_ascii_lowercase())?.split(',').next()?.trim().parse().ok()
    }
    pub fn str(&self, k: &str) -> Option<&str> {
        self.keys.get(&k.to_ascii_lowercase()).map(|s| s.as_str())
    }
    pub fn rect(&self) -> Rect4 {
        Rect4 {
            x: self.num("left").unwrap_or(0.0),
            y: self.num("top").unwrap_or(0.0),
            w: self.num("width").unwrap_or(0.0),
            h: self.num("height").unwrap_or(0.0),
        }
    }
    pub fn color(&self, k: &str) -> Option<Color> {
        let v: Vec<u8> = self.str(k)?.split(',').filter_map(|s| s.trim().parse().ok()).collect();
        (v.len() >= 3).then(|| Color::srgb_u8(v[0], v[1], v[2]))
    }
}

/// Rebase non-[Main] sections from window-relative to absolute 800x600
/// coordinates (the ctc login box stores child rects relative to its [Main]).
pub fn absolute_sections(sections: &mut [Section]) {
    let Some(main) = sections.iter().find(|s| s.name.eq_ignore_ascii_case("main")) else {
        return;
    };
    let origin = main.rect();
    if origin.x == 0.0 && origin.y == 0.0 {
        return;
    }
    for s in sections.iter_mut() {
        if s.name.eq_ignore_ascii_case("main") {
            continue;
        }
        for (key, delta) in [("left", origin.x), ("top", origin.y)] {
            if let Some(v) = s.keys.get_mut(key) {
                if let Ok(n) = v.parse::<f32>() {
                    *v = format!("{}", n + delta);
                }
            }
        }
    }
}

pub fn parse_ini(text: &str) -> Vec<Section> {
    let mut out: Vec<Section> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(n) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            out.push(Section { name: n.to_string(), keys: HashMap::new() });
        } else if let (Some((k, v)), Some(s)) = (line.split_once('='), out.last_mut()) {
            s.keys.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    out
}

/// Marks everything created for the login screen so it can be torn down.
#[derive(Component)]
pub struct LoginUi;

#[derive(Component)]
pub struct Widget {
    pub name: String,
    pub rect: Rect4,
    pub frames: Vec<Handle<Image>>,
    pub up: usize,
    pub down: usize,
    pub over: usize,
    pub checkbox: bool,
    pub checked: bool,
    pub was_hot: bool,
}

/// Spawn every `Image=` element of a UI ini. Returns the parsed sections so the
/// caller can pick up text fields (`Account`, `Password`) by name.
pub fn spawn_ui(
    commands: &mut Commands,
    files: &Files,
    images: &mut Assets<Image>,
    ini_path: &str,
    rebase_relative: bool,
) -> Vec<Section> {
    let Some(text) = files.text(ini_path) else {
        warn!("missing UI ini {ini_path}");
        return Vec::new();
    };
    let mut sections = parse_ini(&text);
    if rebase_relative {
        absolute_sections(&mut sections);
    }
    for (i, s) in sections.iter().enumerate() {
        if s.name.eq_ignore_ascii_case("invisible") {
            continue;
        }
        let Some(img) = s.str("image") else { continue };
        let Some(spr) = files.spr(img) else { continue };
        let rect = s.rect();
        let (w, h) = (spr.width as f32, spr.height as f32);
        // Elements whose Width/Height is absent use the sprite size.
        let rect = Rect4 { w: if rect.w > 0.0 { rect.w } else { w }, h: if rect.h > 0.0 { rect.h } else { h }, ..rect };
        let frames: Vec<Handle<Image>> =
            (0..spr.frames.len()).filter_map(|f| full_frame_image(&spr, f)).map(|im| images.add(im)).collect();
        let Some(first) = frames.first().cloned() else { continue };
        let is_main = s.name.eq_ignore_ascii_case("main");
        let mut pos = rect.top_left();
        pos.z = i as f32 * 0.01;
        let sprite = Sprite::from_image(first);
        let mut e = commands.spawn((sprite, Anchor::TOP_LEFT, Transform::from_translation(pos), LoginUi));
        if !is_main && frames.len() > 1 {
            e.insert(Widget {
                name: s.name.clone(),
                rect,
                frames,
                up: s.num("up").unwrap_or(0.0) as usize,
                down: s.num("down").unwrap_or(1.0) as usize,
                over: s.num("over").unwrap_or(2.0) as usize,
                checkbox: s.num("checkbox").unwrap_or(0.0) > 0.0,
                checked: false,
                was_hot: false,
            });
        }
    }
    sections
}

/// Map cursor position into the centred 800x600 UI coordinate space.
pub fn ui_cursor(win: &Window) -> Option<Vec2> {
    let p = win.cursor_position()?;
    Some(p - Vec2::new((win.width() - W) / 2.0, (win.height() - H) / 2.0))
}

#[derive(Resource, Default)]
pub struct Clicked(pub Option<String>);

pub fn buttons(
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    mut q: Query<(&mut Widget, &mut Sprite, &Visibility)>,
    mut clicked: ResMut<Clicked>,
    audio: Res<crate::audio::Audio>,
) {
    let cursor = win.iter().next().and_then(ui_cursor);
    let pressed = mouse.pressed(MouseButton::Left);
    let released = mouse.just_released(MouseButton::Left);
    for (mut w, mut sprite, vis) in &mut q {
        if *vis == Visibility::Hidden {
            w.was_hot = false;
            continue;
        }
        let hot = cursor.is_some_and(|p| w.rect.contains(p));
        if hot && !w.was_hot {
            audio.play_ui(crate::audio::UiSound::OverOutgameBtn);
        }
        w.was_hot = hot;
        if hot && released {
            if w.checkbox {
                w.checked = !w.checked;
            }
            audio.play_ui(crate::audio::UiSound::WndOpenClose);
            clicked.0 = Some(w.name.clone());
        }
        let f = if w.checkbox {
            if w.checked { w.down } else { w.up }
        } else if hot && pressed {
            w.down
        } else if hot {
            w.over
        } else {
            w.up
        };
        if let Some(h) = w.frames.get(f) {
            if sprite.image != *h {
                sprite.image = h.clone();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absolute_sections_rebases_child_rects_to_main_origin() {
        let text = "[Main]\nLeft=246\nTop=201\nWidth=308\nHeight=197\n[Account]\nLeft=170\nTop=52\nWidth=210\nHeight=20\n[Login]\nLeft=86\nTop=167\n";
        let mut sections = parse_ini(text);
        absolute_sections(&mut sections);
        let account = sections.iter().find(|s| s.name == "Account").unwrap();
        assert_eq!((account.rect().x, account.rect().y), (416.0, 253.0));
        let login = sections.iter().find(|s| s.name == "Login").unwrap();
        assert_eq!((login.rect().x, login.rect().y), (332.0, 368.0));
        let main = sections.iter().find(|s| s.name == "Main").unwrap();
        assert_eq!((main.rect().x, main.rect().y), (246.0, 201.0));
    }

    #[test]
    fn absolute_sections_origin_zero_is_noop() {
        let text = "[Main]\nLeft=0\nTop=0\nWidth=800\nHeight=600\n[Account]\nLeft=350\nTop=238\n";
        let mut sections = parse_ini(text);
        absolute_sections(&mut sections);
        let account = sections.iter().find(|s| s.name == "Account").unwrap();
        assert_eq!((account.rect().x, account.rect().y), (350.0, 238.0));
    }
}
