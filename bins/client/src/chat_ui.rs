//! In-game chat: message list (left, above the bottom frame) and Enter-activated input field.

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

use crate::hud_ui::{txt_nowrap, UiBlocker, BG_CARD, BORDER_DIM, TEXT_GOLD};
use crate::Form;

pub const CHAT_LIST_X: f32 = 15.0;
pub const CHAT_LIST_W: f32 = 255.0;
pub const CHAT_LINE_H: f32 = 14.0;
pub const CHAT_SLOTS: usize = 10;
pub const CHAT_LIST_BOTTOM: f32 = 545.0;
pub const CHAT_INPUT_X: f32 = 240.0;
pub const CHAT_INPUT_Y: f32 = 574.0;
pub const CHAT_INPUT_W: f32 = 320.0;
pub const CHAT_MAX_MESSAGES: usize = 120;
pub const CHAT_MAX_CHARS: usize = 200;

#[derive(Resource, Default)]
pub struct ChatState {
    pub messages: Vec<String>,
    pub input: String,
    pub preedit: String,
    pub input_open: bool,
    pub pending_send: Option<String>,
    pub notes: String,
    pub pending_getnotes: bool,
    pub pending_notes: Option<String>,
    pub notes_draft: Option<String>,
}

impl ChatState {
    pub fn push_message(&mut self, line: String) {
        if line.trim().is_empty() {
            return;
        }
        self.messages.push(line);
        if self.messages.len() > CHAT_MAX_MESSAGES {
            let excess = self.messages.len() - CHAT_MAX_MESSAGES;
            self.messages.drain(0..excess);
        }
    }

    pub fn insert_text(&mut self, text: &str) {
        for ch in text.chars() {
            if ch.is_control() {
                continue;
            }
            if self.input.chars().count() >= CHAT_MAX_CHARS {
                break;
            }
            self.input.push(ch);
        }
    }

    pub fn backspace(&mut self) {
        self.input.pop();
    }

    pub fn reset(&mut self) {
        self.messages.clear();
        self.input.clear();
        self.preedit.clear();
        self.input_open = false;
        self.pending_send = None;
        self.notes.clear();
        self.pending_getnotes = false;
        self.pending_notes = None;
        self.notes_draft = None;
    }

    pub fn start_notes_draft(&mut self) {
        self.notes_draft = Some(self.notes.clone());
    }

    pub fn insert_draft_text(&mut self, text: &str) {
        if let Some(draft) = &mut self.notes_draft {
            for ch in text.chars() {
                if ch != '\n' && ch.is_control() {
                    continue;
                }
                if draft.chars().count() >= 2000 {
                    break;
                }
                draft.push(ch);
            }
        }
    }

    pub fn draft_backspace(&mut self) {
        if let Some(draft) = &mut self.notes_draft {
            draft.pop();
        }
    }

    pub fn cancel_notes_draft(&mut self) {
        self.notes_draft = None;
        self.preedit.clear();
    }

    pub fn commit_notes_draft(&mut self) -> Option<String> {
        let draft = self.notes_draft.take()?;
        let text: String = draft.trim().chars().take(2000).collect();
        self.notes = text.clone();
        self.preedit.clear();
        Some(text)
    }
}

pub fn char_display_width(ch: char, font_size: f32) -> f32 {
    let cp = ch as u32;
    if (0x0300..=0x036F).contains(&cp) {
        0.0
    } else if (0x3000..=0x303F).contains(&cp)
        || (0x3040..=0x30FF).contains(&cp)
        || (0x3400..=0x4DBF).contains(&cp)
        || (0x4E00..=0x9FFF).contains(&cp)
        || (0xAC00..=0xD7A3).contains(&cp)
        || (0xFF00..=0xFF60).contains(&cp)
    {
        font_size
    } else {
        font_size * 0.52
    }
}

pub fn text_display_width(text: &str, font_size: f32) -> f32 {
    text.chars().map(|c| char_display_width(c, font_size)).sum()
}

pub fn wrap_one_line(msg: &str, budget: f32, font_size: f32) -> Vec<String> {
    if msg.is_empty() {
        return vec![String::new()];
    }
    let mut lines = Vec::new();
    let mut cur = String::new();
    let mut cur_w = 0.0f32;
    let mut last_space: Option<(usize, f32)> = None;
    for ch in msg.chars() {
        let w = char_display_width(ch, font_size);
        if cur_w + w > budget && !cur.is_empty() {
            if ch == ' ' {
                lines.push(std::mem::take(&mut cur));
                cur_w = 0.0;
                last_space = None;
                continue;
            }
            if let Some((byte_idx, space_w)) = last_space {
                if byte_idx > 0 && space_w > budget * 0.4 {
                    let rest = cur.split_off(byte_idx + 1);
                    lines.push(std::mem::take(&mut cur));
                    cur = rest;
                    cur_w = text_display_width(&cur, font_size);
                    last_space = None;
                    if text_display_width(&cur, font_size) + w > budget {
                        lines.push(std::mem::take(&mut cur));
                        cur_w = 0.0;
                    }
                } else {
                    lines.push(std::mem::take(&mut cur));
                    cur_w = 0.0;
                    last_space = None;
                }
            } else {
                lines.push(std::mem::take(&mut cur));
                cur_w = 0.0;
            }
        }
        if ch == ' ' {
            last_space = Some((cur.len(), cur_w));
        }
        cur.push(ch);
        cur_w += w;
    }
    if !cur.is_empty() || lines.is_empty() {
        lines.push(cur);
    }
    lines
}

pub fn wrap_chat_messages(messages: &[String], slots: usize) -> Vec<String> {
    let mut out = Vec::new();
    for m in messages {
        out.extend(wrap_one_line(m, CHAT_LIST_W - 7.0, 12.0));
    }
    let start = out.len().saturating_sub(slots);
    out[start..].to_vec()
}

pub fn chat_input_visible(input: &str, preedit: &str, budget: f32, font_size: f32) -> String {
    let combined: Vec<char> = input.chars().chain(preedit.chars()).collect();
    let mut width = 0.0f32;
    let mut start = combined.len();
    for i in (0..combined.len()).rev() {
        let w = char_display_width(combined[i], font_size);
        if width + w > budget && start < combined.len() {
            break;
        }
        width += w;
        start = i;
    }
    let suffix: String = combined[start..].iter().collect();
    format!("{suffix}|")
}

/// Parse a server `chat {name} {text}` line into the display string `{name}: {text}`.
pub fn parse_chat_line(msg: &str) -> Option<String> {
    let parts: Vec<&str> = msg.split_whitespace().collect();
    if parts.len() < 3 || parts[0] != "chat" {
        return None;
    }
    Some(format!("{}: {}", parts[1], parts[2..].join(" ")))
}

#[derive(Component)]
pub struct ChatPanel;

#[derive(Component)]
pub struct ChatLine(pub usize);

#[derive(Component)]
pub struct ChatInputBox;

#[derive(Component)]
pub struct ChatInputText;

pub fn spawn_chat_ui(commands: &mut Commands, font: &Handle<Font>) {
    let list_top = CHAT_LIST_BOTTOM - CHAT_SLOTS as f32 * CHAT_LINE_H;
    commands
        .spawn((
            crate::GameUi,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(CHAT_LIST_X),
                top: Val::Px(0.0),
                width: Val::Px(CHAT_LIST_W),
                height: Val::Px(600.0),
                ..default()
            },
            GlobalZIndex(9),
            ChatPanel,
        ))
        .with_children(|panel| {
            for i in 0..CHAT_SLOTS {
                panel.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(list_top + i as f32 * CHAT_LINE_H),
                        width: Val::Px(CHAT_LIST_W),
                        height: Val::Px(CHAT_LINE_H),
                        align_items: AlignItems::Center,
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    Text::new(""),
                    txt_nowrap(),
                    TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                    TextColor(Color::srgb_u8(255, 249, 148)),
                    ChatLine(i),
                ));
            }
        });

    commands
        .spawn((
            crate::GameUi,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(CHAT_INPUT_X),
                top: Val::Px(CHAT_INPUT_Y),
                width: Val::Px(CHAT_INPUT_W),
                height: Val::Px(18.0),
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(6.0), Val::Px(1.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(3.0)),
                overflow: Overflow::clip(),
                display: Display::None,
                ..default()
            },
            BackgroundColor(BG_CARD),
            BorderColor::all(BORDER_DIM),
            GlobalZIndex(26),
            UiBlocker,
            ChatInputBox,
        ))
        .with_child((
            Text::new(""),
            txt_nowrap(),
            TextFont { font: font.clone().into(), font_size: FontSize::Px(11.0), ..default() },
            TextColor(TEXT_GOLD),
            ChatInputText,
        ));
}

pub fn update_chat_ui(
    mut ev: MessageReader<KeyboardInput>,
    mut ime_ev: MessageReader<Ime>,
    f: Res<Form>,
    dialog: Res<crate::dialog_ui::DialogState>,
    mut chat: ResMut<ChatState>,
    mut env_opened: Local<bool>,
    mut edit_env_done: Local<bool>,
) {
    if !f.in_game {
        return;
    }
    if !*env_opened {
        *env_opened = true;
        if let Some(v) = std::env::var_os("JX_OPEN_CHAT") {
            chat.input_open = true;
            chat.input.clear();
            chat.insert_text(&v.to_string_lossy());
            let shown = chat.input.clone();
            chat.push_message(format!("{}: {shown}", f.role));
        }
    }
    if !*edit_env_done
        && !chat.notes.is_empty()
        && chat.notes_draft.is_none()
        && std::env::var_os("JX_OPEN_QUEST_EDIT").is_some()
    {
        *edit_env_done = true;
        chat.start_notes_draft();
    }

    for e in ev.read() {
        if chat.notes_draft.is_some() {
            if e.state.is_pressed() {
                match &e.logical_key {
                    Key::Enter => chat.insert_draft_text("\n"),
                    Key::Backspace => chat.draft_backspace(),
                    Key::Escape => {}
                    _ => {
                        if let Some(t) = &e.text {
                            chat.insert_draft_text(t);
                        }
                    }
                }
            }
            continue;
        }
        if !e.state.is_pressed() {
            continue;
        }
        match &e.logical_key {
            Key::Enter => {
                if chat.input_open {
                    let text = format!("{}{}", chat.input, chat.preedit).trim().to_string();
                    chat.input.clear();
                    chat.preedit.clear();
                    chat.input_open = false;
                    if !text.is_empty() {
                        chat.push_message(format!("{}: {text}", f.role));
                        chat.pending_send = Some(text);
                    }
                } else if !dialog.open {
                    chat.input_open = true;
                }
            }
            Key::Escape => {
                if chat.input_open {
                    chat.input_open = false;
                    chat.input.clear();
                    chat.preedit.clear();
                }
            }
            Key::Backspace => {
                if chat.input_open {
                    chat.backspace();
                }
            }
            _ => {
                if chat.input_open {
                    if let Some(t) = &e.text {
                        chat.insert_text(t);
                    }
                }
            }
        }
    }
    for e in ime_ev.read() {
        if chat.notes_draft.is_some() {
            match e {
                Ime::Commit { value, .. } => {
                    chat.insert_draft_text(value);
                    chat.preedit.clear();
                }
                Ime::Preedit { value, .. } => {
                    chat.preedit = value.clone();
                }
                _ => {}
            }
        } else if chat.input_open {
            match e {
                Ime::Commit { value, .. } => {
                    chat.insert_text(value);
                    chat.preedit.clear();
                }
                Ime::Preedit { value, .. } => {
                    chat.preedit = value.clone();
                }
                _ => {}
            }
        }
    }
}

pub fn sync_chat_ui(
    f: Res<Form>,
    chat: Res<ChatState>,
    mut lines_q: Query<(&ChatLine, &mut Text), Without<ChatPanel>>,
    mut input_q: Query<&mut Node, With<ChatInputBox>>,
    mut input_text_q: Query<&mut Text, (With<ChatInputText>, Without<ChatLine>)>,
) {
    if !f.in_game {
        return;
    }
    let shown = wrap_chat_messages(&chat.messages, CHAT_SLOTS);
    let pad = CHAT_SLOTS - shown.len();
    for (line, mut t) in &mut lines_q {
        t.0 = line
            .0
            .checked_sub(pad)
            .and_then(|k| shown.get(k))
            .cloned()
            .unwrap_or_default();
    }
    for mut node in &mut input_q {
        node.display = if chat.input_open {
            Display::Flex
        } else {
            Display::None
        };
    }
    for mut t in &mut input_text_q {
        t.0 = chat_input_visible(&chat.input, &chat.preedit, CHAT_INPUT_W - 15.0, 11.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_draft_multiline_edit_cycle() {
        let mut state = ChatState::default();
        state.notes = "dòng một\ndòng hai".to_string();
        state.start_notes_draft();
        state.insert_draft_text(" thêm");
        state.insert_draft_text("\n");
        state.insert_draft_text("dòng ba");
        state.draft_backspace();
        assert_eq!(
            state.notes_draft.as_deref(),
            Some("dòng một\ndòng hai thêm\ndòng b")
        );
        let saved = state.commit_notes_draft();
        assert_eq!(saved.as_deref(), Some("dòng một\ndòng hai thêm\ndòng b"));
        assert_eq!(state.notes, "dòng một\ndòng hai thêm\ndòng b");
        assert!(state.notes_draft.is_none());
        state.start_notes_draft();
        state.cancel_notes_draft();
        assert!(state.notes_draft.is_none());
        assert_eq!(state.notes, "dòng một\ndòng hai thêm\ndòng b");
    }

    #[test]
    fn chat_state_input_and_message_cap() {
        let mut state = ChatState::default();
        state.insert_text("Xìn chào");
        state.backspace();
        assert_eq!(state.input, "Xìn chà");
        state.push_message("  ".to_string());
        assert!(state.messages.is_empty());
        for i in 0..(CHAT_MAX_MESSAGES + 5) {
            state.push_message(format!("line{i}"));
        }
        assert_eq!(state.messages.len(), CHAT_MAX_MESSAGES);
        assert_eq!(state.messages[0], "line5");
        state.reset();
        assert!(state.messages.is_empty() && !state.input_open);
    }

    #[test]
    fn wrap_long_lines_into_slots() {
        let long = format!("A: {}", "x".repeat(100));
        let wrapped = wrap_chat_messages(std::slice::from_ref(&long), 10);
        assert_eq!(wrapped.len(), 3);
        assert!(wrapped.iter().all(|l| text_display_width(l, 12.0) <= CHAT_LIST_W - 7.0));
        let many: Vec<String> = (0..15).map(|i| format!("m{i}")).collect();
        let tail = wrap_chat_messages(&many, 10);
        assert_eq!(tail.len(), 10);
        assert_eq!(tail[0], "m5");
        assert_eq!(tail[9], "m14");
    }

    #[test]
    fn wrap_is_width_aware_for_cjk() {
        assert_eq!(char_display_width('好', 12.0), 12.0);
        assert_eq!(char_display_width('あ', 12.0), 12.0);
        assert!(char_display_width('x', 12.0) < 7.0);
        assert_eq!(char_display_width('\u{0301}', 12.0), 0.0);
        let cjk = "好".repeat(30);
        let wrapped = wrap_chat_messages(std::slice::from_ref(&cjk), 10);
        assert_eq!(wrapped.len(), 2);
        assert_eq!(wrapped[0].chars().count(), 20);
        assert_eq!(wrapped[1].chars().count(), 10);
        let latin = "x".repeat(30);
        let wrapped_latin = wrap_chat_messages(std::slice::from_ref(&latin), 10);
        assert_eq!(wrapped_latin.len(), 1);
    }

    #[test]
    fn chat_input_visible_shows_tail_when_long() {
        assert_eq!(chat_input_visible("hello", "", 305.0, 11.0), "hello|");
        let long_input = "x".repeat(60);
        let visible = chat_input_visible(&long_input, "", 305.0, 11.0);
        assert!(visible.ends_with('|'));
        assert_eq!(visible.chars().count(), 54);
        let cjk_visible = chat_input_visible("", &"好".repeat(40), 305.0, 11.0);
        assert_eq!(cjk_visible.chars().count(), 28);
    }

    #[test]
    fn parse_chat_line_display() {
        assert_eq!(
            parse_chat_line("chat MacHero hello world"),
            Some("MacHero: hello world".to_string())
        );
        assert_eq!(parse_chat_line("chat OnlyName"), None);
        assert_eq!(parse_chat_line("msg hello world"), None);
    }
}
