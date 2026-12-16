//! JX client (Bevy). Login screen is built from data/client/Ui/ctc/uinewlogin/登陆.ini.
//! Usage: client [data/client] [host:port]  (host:port alone also works; data is then resolved from the app bundle Resources)
//! Env: JX_AUTOLOGIN=acct:pass, JX_AUTOPANEL=acct:pass, JX_PANEL_ACTION=select:<id|name>|create:<name>|logout (requires JX_AUTOPANEL), JX_SHOT=file.png (screenshot then exit).

mod audio;
mod charsel_ui;
mod chat_ui;
mod dialog_ui;
mod files;
mod hud_ui;
mod inv_ui;
mod mapobj;
mod minimap;
mod npcres;
mod pathfind;
mod settings_ui;
mod shop_ui;
mod skillfx;
mod ui;
mod world;

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

use files::Files;
use npcres::{dir8_from_screen, NpcAction, PlayerAction, PlayerRes, PLAYER_PARTS};
use ui::{Clicked, LoginUi, Rect4, H, W};

#[derive(Resource)]
struct Layout {
    account: Rect4,
    password: Rect4,
    mode_toggle: Rect4,
}

#[derive(Resource)]
struct Net {
    addr: String,
    tx: Sender<String>,
    rx: Mutex<Receiver<String>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CharEntry {
    pub id: i64,
    pub name: String,
    pub level: i32,
    pub world: i32,
    pub x: i32,
    pub y: i32,
    pub series: i32,
    pub sex: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Login,
    CharSelect,
    Selecting,
}

pub struct AuthFlow {
    pub register_mode: bool,
    pub phase: Phase,
    pub chars: Vec<CharEntry>,
    pub pending_chars: Vec<CharEntry>,
    pub creating: bool,
    pub list_loaded: bool,
    pub new_char_name: String,
    pub create_series: i32,
    pub create_sex: i32,
    pub auto_direct: bool,
    pub status: String,
    pub entered: Option<(String, i32, i32, i32)>,
    pub logged_out: bool,
    pub creating_inflight: bool,
}

impl Default for AuthFlow {
    fn default() -> Self {
        Self::new()
    }
}

impl AuthFlow {
    pub fn new() -> Self {
        Self {
            register_mode: false,
            phase: Phase::Login,
            chars: Vec::new(),
            pending_chars: Vec::new(),
            creating: false,
            list_loaded: false,
            new_char_name: String::new(),
            create_series: 1,
            create_sex: 0,
            auto_direct: false,
            status: String::new(),
            entered: None,
            logged_out: false,
            creating_inflight: false,
        }
    }

    pub fn on_submit_create(&mut self) -> Option<String> {
        if self.creating_inflight {
            return None;
        }
        let name = self.new_char_name.trim();
        if name.is_empty() || name.chars().any(|c| c.is_whitespace()) {
            self.status = "Tên nhân vật không hợp lệ.".into();
            return None;
        }
        self.status.clear();
        self.creating_inflight = true;
        Some(format!(
            "createchar {name} {} {}",
            self.create_series, self.create_sex
        ))
    }

    pub fn retry_listchars(&mut self) -> String {
        self.pending_chars.clear();
        self.creating_inflight = false;
        self.list_loaded = false;
        if self.phase == Phase::Selecting {
            self.phase = Phase::CharSelect;
        }
        self.creating = self.chars.is_empty();
        "listchars".to_string()
    }

    pub fn on_reply(&mut self, msg: &str) -> Vec<String> {
        let trimmed = msg.trim();
        if trimmed.starts_with("fail login first") {
            self.status = "Phiên đăng nhập đã hết — hãy đăng nhập lại.".into();
            self.phase = Phase::Login;
            self.create_series = 1;
            self.create_sex = 0;
            self.chars.clear();
            self.pending_chars.clear();
            self.creating = false;
            self.list_loaded = false;
            self.creating_inflight = false;
            self.entered = None;
            return Vec::new();
        }
        if trimmed.starts_with("fail connect")
            || trimmed.starts_with("fail no reply")
            || trimmed.starts_with("fail connection lost")
        {
            self.creating_inflight = false;
            self.status = trimmed.to_string();
            if self.phase == Phase::Selecting {
                self.phase = Phase::CharSelect;
                self.pending_chars.clear();
            }
            return Vec::new();
        }
        if self.creating_inflight && trimmed.starts_with("fail ") {
            self.creating_inflight = false;
            self.status = trimmed.to_string();
        }
        if trimmed == "ok logout" {
            self.phase = Phase::Login;
            self.chars.clear();
            self.pending_chars.clear();
            self.new_char_name.clear();
            self.create_series = 1;
            self.create_sex = 0;
            self.creating = false;
            self.register_mode = false;
            self.status.clear();
            self.entered = None;
            self.logged_out = true;
            self.list_loaded = false;
            self.creating_inflight = false;
            return Vec::new();
        }
        match self.phase {
            Phase::Login => {
                if trimmed == "ok" {
                    self.phase = Phase::CharSelect;
                    self.pending_chars.clear();
                    self.creating = false;
                    self.list_loaded = false;
                    self.status.clear();
                    return vec!["listchars".to_string()];
                }
                if trimmed == "ok register" {
                    self.register_mode = false;
                    self.status = "Đăng ký thành công — hãy đăng nhập.".into();
                    return Vec::new();
                }
                if let Some(text) = auth_error_text(trimmed) {
                    self.status = text;
                }
                Vec::new()
            }
            Phase::CharSelect => {
                if let Some(entry) = parse_char_line(trimmed) {
                    self.pending_chars.push(entry);
                    return Vec::new();
                }
                if trimmed.starts_with("ok listchars") {
                    self.chars = std::mem::take(&mut self.pending_chars);
                    self.creating = self.chars.is_empty();
                    self.list_loaded = true;
                    self.status.clear();
                    if self.auto_direct {
                        if !self.chars.is_empty() {
                            self.phase = Phase::Selecting;
                            return vec![format!("selectchar {}", self.chars[0].id)];
                        }
                        self.auto_direct = false;
                        self.status =
                            "Chưa có nhân vật nào — hãy tạo nhân vật để vào game.".into();
                    }
                    return Vec::new();
                }
                if trimmed.starts_with("ok delchar") {
                    self.chars = std::mem::take(&mut self.pending_chars);
                    self.creating = self.chars.is_empty();
                    self.status = "Đã xóa nhân vật.".into();
                    return Vec::new();
                }
                if trimmed.starts_with("ok createchar") {
                    self.creating_inflight = false;
                    let Some(id) = trimmed
                        .split_whitespace()
                        .last()
                        .and_then(|tok| tok.parse::<i64>().ok())
                    else {
                        return Vec::new();
                    };
                    if self.pending_chars.iter().any(|c| c.id == id)
                        && !self.chars.iter().any(|c| c.id == id)
                    {
                        if let Some(entry) = self.pending_chars.iter().find(|c| c.id == id) {
                            let entry = entry.clone();
                            self.chars.push(entry);
                        }
                    }
                    self.phase = Phase::Selecting;
                    self.creating = false;
                    return vec![format!("selectchar {id}")];
                }
                if trimmed == "fail name_taken" {
                    self.status = "Tên nhân vật đã có người dùng — hãy chọn tên khác.".into();
                    self.creating = true;
                    self.creating_inflight = false;
                    return Vec::new();
                }
                if trimmed.starts_with("fail createchar") {
                    self.creating_inflight = false;
                }
                if let Some(text) = auth_error_text(trimmed) {
                    self.status = text;
                }
                Vec::new()
            }
            Phase::Selecting => {
                if matches!(
                    trimmed,
                    "fail already_online" | "fail save_failed" | "fail character_unavailable"
                ) {
                    self.phase = Phase::CharSelect;
                    self.status = auth_error_text(trimmed).unwrap_or_default();
                    return Vec::new();
                }
                if trimmed == "fail no_character" {
                    self.status =
                        "Nhân vật không còn tồn tại — danh sách đã được làm mới.".into();
                    self.phase = Phase::CharSelect;
                    self.list_loaded = false;
                    self.pending_chars.clear();
                    self.creating = false;
                    self.entered = None;
                    return vec!["listchars".to_string()];
                }
                if trimmed == "fail selectchar_first" {
                    self.status = "Hãy chọn một nhân vật để vào game.".into();
                    self.phase = Phase::CharSelect;
                    self.list_loaded = false;
                    self.pending_chars.clear();
                    self.entered = None;
                    return vec!["listchars".to_string()];
                }
                let tokens: Vec<&str> = trimmed.split_whitespace().collect();
                if tokens.len() >= 5 && tokens[0] == "ok" {
                    let parsed = (|| {
                        Some((
                            tokens[1].to_string(),
                            tokens[2].parse::<i32>().ok()?,
                            tokens[3].parse::<i32>().ok()?,
                            tokens[4].parse::<i32>().ok()?,
                        ))
                    })();
                    match parsed {
                        Some(entered) => self.entered = Some(entered),
                        None => self.status = "Phản hồi không hợp lệ từ server.".into(),
                    }
                }
                Vec::new()
            }
        }
    }
}

pub fn parse_char_line(msg: &str) -> Option<CharEntry> {
    let tokens: Vec<&str> = msg.split_whitespace().collect();
    if (tokens.len() != 7 && tokens.len() != 9) || tokens[0] != "char" {
        return None;
    }
    let (series, sex) = if tokens.len() == 9 {
        (tokens[7].parse().ok()?, tokens[8].parse().ok()?)
    } else {
        (1, 0)
    };
    Some(CharEntry {
        id: tokens[1].parse().ok()?,
        name: tokens[2].to_string(),
        level: tokens[3].parse().ok()?,
        world: tokens[4].parse().ok()?,
        x: tokens[5].parse().ok()?,
        y: tokens[6].parse().ok()?,
        series,
        sex,
    })
}

fn parse_npc_line(msg: &str) -> Option<NetNpc> {
    let parts: Vec<&str> = msg.split_whitespace().collect();
    if parts.first() != Some(&"npc") || parts.len() < 11 {
        return None;
    }
    let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
    Some(NetNpc {
        id: n(1) as u32,
        x: n(2),
        y: n(3),
        template: n(4) as usize,
        cur_frame: n(5) as i16,
        kind: n(6) as i16,
        level: n(7) as i16,
        hp: n(8),
        hp_max: n(9).max(1),
        action: NpcAction::parse(parts[10]),
        name: parts[11..].join(" ").replace('_', " "),
    })
}

pub fn auth_error_text(msg: &str) -> Option<String> {
    let rest = msg.trim().strip_prefix("fail ")?;
    if rest == "character_unavailable" {
        Some("Không thể tải dữ liệu nhân vật. Vui lòng liên hệ quản trị viên.".into())
    } else if rest == "already_online" {
        Some("Tài khoản đang được sử dụng.".into())
    } else if rest == "save_failed" {
        Some("Máy chủ chưa lưu được nhân vật. Vui lòng thử lại.".into())
    } else if rest.starts_with("login first") {
        Some("Phiên đăng nhập đã hết — hãy đăng nhập lại.".into())
    } else if rest.starts_with("no_account") {
        Some("Tài khoản chưa tồn tại — hãy đăng ký trước.".into())
    } else if rest.starts_with("password") {
        Some("Sai mật khẩu.".into())
    } else if rest.starts_with("exists") {
        Some("Tài khoản đã tồn tại — hãy đăng nhập.".into())
    } else if rest.starts_with("name_taken") {
        Some("Tên nhân vật đã có người dùng — hãy chọn tên khác.".into())
    } else if rest.starts_with("char_online") {
        Some("Nhân vật đang trực tuyến, không thể xóa.".into())
    } else if rest.starts_with("no_character") {
        Some("Nhân vật không còn tồn tại — danh sách đã được làm mới.".into())
    } else if rest.starts_with("selectchar_first") {
        Some("Hãy chọn một nhân vật để vào game.".into())
    } else if rest.starts_with("bad_series") {
        Some("Ngũ hành không hợp lệ.".into())
    } else if rest.starts_with("bad_sex") {
        Some("Giới tính không hợp lệ.".into())
    } else if rest.starts_with("createchar") {
        Some("Tên nhân vật không hợp lệ.".into())
    } else {
        None
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PanelAction {
    Select(String),
    Create {
        name: String,
        series: i32,
        sex: i32,
    },
    OpenCreate {
        sex: i32,
    },
    Logout,
}

pub fn parse_panel_action(s: &str) -> Option<PanelAction> {
    let trimmed = s.trim();
    if trimmed == "logout" {
        return Some(PanelAction::Logout);
    }
    if let Some(token) = trimmed.strip_prefix("select:") {
        let token = token.trim();
        if token.is_empty() {
            return None;
        }
        return Some(PanelAction::Select(token.to_string()));
    }
    if trimmed == "opencreate" {
        return Some(PanelAction::OpenCreate { sex: 0 });
    }
    if let Some(rest) = trimmed.strip_prefix("opencreate:") {
        return match rest.trim().parse::<i32>() {
            Ok(v) if (0..=1).contains(&v) => Some(PanelAction::OpenCreate { sex: v }),
            _ => None,
        };
    }
    if let Some(rest) = trimmed.strip_prefix("create:") {
        let parts: Vec<&str> = rest.split(':').collect();
        if parts.len() > 3 {
            return None;
        }
        let name = parts[0].trim();
        if name.is_empty() {
            return None;
        }
        let series = if parts.len() >= 2 {
            match parts[1].trim().parse::<i32>() {
                Ok(v) if (0..=4).contains(&v) => v,
                _ => return None,
            }
        } else {
            1
        };
        let sex = if parts.len() >= 3 {
            match parts[2].trim().parse::<i32>() {
                Ok(v) if (0..=1).contains(&v) => v,
                _ => return None,
            }
        } else {
            0
        };
        return Some(PanelAction::Create {
            name: name.to_string(),
            series,
            sex,
        });
    }
    None
}

#[derive(Clone, Debug, PartialEq)]
pub enum Route {
    AuthHandled(Vec<String>),
    EnterGame(String, i32, i32, i32),
    Raw,
}

fn auth_fingerprint(
    auth: &AuthFlow,
) -> (
    Phase,
    bool,
    bool,
    bool,
    usize,
    usize,
    bool,
    bool,
    bool,
    String,
) {
    (
        auth.phase,
        auth.register_mode,
        auth.creating,
        auth.auto_direct,
        auth.chars.len(),
        auth.pending_chars.len(),
        auth.entered.is_some(),
        auth.logged_out,
        auth.creating_inflight,
        auth.status.clone(),
    )
}

pub fn apply_auth_reply(auth: &mut AuthFlow, msg: &str) -> Route {
    let phase_before = auth.phase;
    let handled_msg = auth_error_text(msg).is_some()
        || msg.split_whitespace().next() == Some("ok")
        || (phase_before == Phase::CharSelect && parse_char_line(msg).is_some());
    let before = auth_fingerprint(auth);
    let cmds = auth.on_reply(msg);
    if let Some((name, world, x, y)) = auth.entered.take() {
        return Route::EnterGame(name, world, x, y);
    }
    if handled_msg || !cmds.is_empty() || before != auth_fingerprint(auth) {
        Route::AuthHandled(cmds)
    } else {
        Route::Raw
    }
}

#[derive(Resource, Default)]
struct Form {
    account: String,
    password: String,
    focus_pass: bool,
    status: String,
    in_game: bool,
    started: bool,
    restore_login: bool,
    mouse_armed: bool,
    spawn: Option<(i32, i32, i32)>,
    role: String,
    auto: Option<(String, String)>,
    shot_at: Option<u32>,
    shot_taken: bool,
    frame: u32,
    panel_driver_done: bool,
    panel_logout_sent: bool,
    auth: AuthFlow,
}

#[derive(Resource)]
struct CjkFont(Handle<Font>);

#[derive(Component)]
enum Label {
    Account,
    Password,
    Status,
    ModeToggle,
}

#[derive(Clone, Debug)]
struct JumpMotion {
    start: Vec2,
    end: Vec2,
    elapsed: f32,
    duration: f32,
    peak_height: f32,
}

impl JumpMotion {
    fn height(&self) -> f32 {
        let u = (self.elapsed / self.duration.max(0.01)).clamp(0.0, 1.0);
        4.0 * self.peak_height * u * (1.0 - u)
    }
}

/// The local player, in scene coordinates (x, y); screen y = y / 2.
#[derive(Component)]
struct Player {
    pos: Vec2,
    target: Option<Vec2>,
    path: VecDeque<Vec2>,
    path_goal: Option<Vec2>,
    path_retries: u8,
    hold_replan_cd: f32,
    last_click_cell: Option<(i32, i32)>,
    jump: Option<JumpMotion>,
    jump_cd: f32,
    dir: usize,
    moving: bool,
    running: bool,
    sitting: bool,
    anim_t: f32,
    prev_action: Option<PlayerAction>,
    attack_target: Option<u32>,
    talk_target: Option<u32>,
    pickup_target: Option<u32>,
    obj_target: Option<u32>,
    attack_cd: f32,
    attack_anim_t: f32,
    attack_anim_action: Option<PlayerAction>,
    hurt_flash_t: f32,
    pending_oneshot_sfx: Option<PlayerAction>,
    hovered_npc: Option<u32>,
}

#[derive(Component)]
struct GroundTargetMarker;

#[derive(Component)]
struct PlayerShadow;

#[derive(Component)]
struct PlayerPart(u8);

#[derive(Component)]
struct PlayerHpBg;

#[derive(Component)]
struct PlayerHpFill {
    max_w: f32,
}

#[derive(Component)]
struct PlayerNameTag;

#[derive(Component)]
struct NpcMark {
    id: u32,
    template: usize,
    kind: i16,
    level: i16,
    hp: i32,
    hp_max: i32,
    action: NpcAction,
    x: i32,
    y: i32,
    render_pos: Vec2,
    name: String,
}

#[derive(Component)]
struct GroundDropRoot;

#[derive(Component)]
struct GroundDropLabel {
    id: u32,
    is_money: bool,
    quality: u8,
}

#[derive(Clone, Debug)]
struct NetDrop {
    id: u32,
    x: i32,
    y: i32,
    is_money: bool,
    obj_idx: i32,
    quality: u8,
    name: String,
}

#[derive(Resource, Default)]
struct ObjCatalog {
    images: HashMap<i32, String>,
}

impl ObjCatalog {
    fn load(files: &Files) -> Self {
        let mut images = HashMap::new();
        if let Some(txt) = files.text("settings/obj/ObjData.txt") {
            let mut lines = txt.lines();
            if let Some(hdr_line) = lines.next() {
                let hdr: Vec<&str> = hdr_line.trim_end_matches('\r').split('\t').map(str::trim).collect();
                let col = |name: &str| hdr.iter().position(|h| h.eq_ignore_ascii_case(name));
                if let (Some(c_id), Some(c_img)) = (col("DataID"), col("ImageName")) {
                    for line in lines {
                        let cols: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
                        let Ok(id) = cols.get(c_id).map(|s| s.trim()).unwrap_or("").parse::<i32>() else {
                            continue;
                        };
                        let img = cols.get(c_img).map(|s| s.trim()).unwrap_or("");
                        if !img.is_empty() {
                            images.insert(id, img.to_string());
                        }
                    }
                }
            }
        }
        info!("loaded {} ground object definitions", images.len());
        Self { images }
    }
}

#[derive(Resource, Default)]
struct GroundLoot {
    incoming: Vec<NetDrop>,
    fresh: Option<Vec<NetDrop>>,
    active: HashMap<u32, Entity>,
    positions: HashMap<u32, Vec2>,
    hovered_drop: Option<u32>,
    obj_incoming: Vec<mapobj::NetObj>,
    obj_fresh: Option<Vec<mapobj::NetObj>>,
    objs: Vec<mapobj::NetObj>,
    obj_active: HashMap<u32, Entity>,
    hovered_obj: Option<u32>,
}

#[derive(Component)]
struct NpcAnim {
    id: u32,
    template: usize,
    action: NpcAction,
    path: String,
    cur_frame: i16,
    facing_dir: Option<usize>,
    dirs: usize,
    frame_secs: f32,
    phase: f32,
    anim_t: f32,
}

#[derive(Component)]
struct NpcLabel {
    id: u32,
}

#[derive(Component)]
struct NpcHpBg(u32);

#[derive(Component)]
struct NpcHpFill {
    id: u32,
    max_w: f32,
}

#[derive(Component)]
struct FloatingText {
    ttl: f32,
    max_ttl: f32,
}

#[derive(Resource, Default)]
struct NpcRegistry {
    active: HashMap<u32, Entity>,
}

#[derive(Clone, Debug)]
struct NetNpc {
    id: u32,
    x: i32,
    y: i32,
    template: usize,
    cur_frame: i16,
    kind: i16,
    level: i16,
    hp: i32,
    hp_max: i32,
    action: NpcAction,
    name: String,
}

#[derive(Clone, Debug)]
enum CombatEvent {
    Hit { id: u32, dmg: i32 },
    Miss { id: u32 },
    Kill { id: u32, exp: i32, levels: i32 },
    PlayerHit { npc_id: u32, dmg: i32 },
    PlayerMiss { npc_id: u32 },
}

#[derive(Resource, Default)]
struct AnimCache {
    /// Cached GPU image handles keyed by `(lowercase vpath, frame_idx)` to avoid per-frame allocations.
    images: HashMap<(String, usize), Handle<Image>>,
}

impl AnimCache {
    fn get_or_insert(
        &mut self,
        images: &mut Assets<Image>,
        path: &str,
        spr: &jx_spr::Spr,
        frame: usize,
    ) -> Option<Handle<Image>> {
        let key = (files::key(path), frame);
        if let Some(h) = self.images.get(&key) {
            return Some(h.clone());
        }
        let img = files::frame_image(spr, frame)?;
        let h = images.add(img);
        self.images.insert(key, h.clone());
        Some(h)
    }
}

#[derive(Resource, Default)]
struct Sync {
    since_report: f32,
    since_move: f32,
    last_sent_moving: bool,
    last_sent_running: bool,
    last_sent_sitting: bool,
    last_npcs_pos: Vec2,
    last_npcs_rx: i32,
    last_npcs_ry: i32,
    incoming: Vec<NetNpc>,
    fresh: Option<Vec<NetNpc>>,
    incoming_skills: Vec<hud_ui::SkillEntry>,
    incoming_dlg_text: Option<String>,
    incoming_dlg_opts: Vec<String>,
    combat_events: Vec<CombatEvent>,
    fx: skillfx::FxQueue,
    pending_warp: Option<(i32, i32, i32)>,
    pending_jump_land: Option<Vec2>,
    /// server rejected our position; go back here
    snap: Option<Vec2>,
}

pub fn parse_window_size(s: &str) -> Option<(u32, u32)> {
    let sep = s.find(|c| c == 'x' || c == 'X')?;
    let w: u32 = s[..sep].trim().parse().ok()?;
    let h: u32 = s[sep + 1..].trim().parse().ok()?;
    if w == 0 || h == 0 {
        return None;
    }
    Some((w.max(320), h.max(320)))
}

pub fn looks_like_socket_addr(s: &str) -> bool {
    let Some((host, port)) = s.rsplit_once(':') else {
        return false;
    };
    if host.is_empty() || host.contains(['/', '\\']) {
        return false;
    }
    if host.contains(':') && !(host.starts_with('[') && host.ends_with(']')) {
        return false;
    }
    if host.len() == 1 && host.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    port.parse::<u16>().is_ok()
}

pub fn split_client_args(args: &[String]) -> (Option<String>, Option<String>) {
    let mut data_arg = None;
    let mut addr_arg = None;
    for a in args.iter().skip(1) {
        if addr_arg.is_none() && looks_like_socket_addr(a) {
            addr_arg = Some(a.clone());
        } else if data_arg.is_none() {
            data_arg = Some(a.clone());
        }
    }
    (data_arg, addr_arg)
}

pub fn resolve_data_root(explicit: Option<&str>, exe_dir: &Path, cwd: &Path) -> PathBuf {
    if let Some(path) = explicit {
        return PathBuf::from(path);
    }
    let resources = exe_dir.join("..").join("Resources").join("data");
    if resources.is_dir() {
        return resources;
    }
    let sibling = exe_dir.join("data");
    if sibling.is_dir() {
        return sibling;
    }
    cwd.join("data").join("client")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let (data_arg, addr_arg) = split_client_args(&args);
    let root = resolve_data_root(data_arg.as_deref(), &exe_dir, &cwd);
    eprintln!("client: data root {}", root.display());
    let addr = addr_arg.unwrap_or("127.0.0.1:6666".into());

    let files = Files::scan(&root);
    if files.is_empty() {
        eprintln!(
            "client: data root {} contains no indexed files (missing or unreadable); refusing to start",
            root.display()
        );
        std::process::exit(1);
    }
    let mut form = Form::default();
    if let Ok(v) = std::env::var("JX_AUTOLOGIN") {
        if let Some((a, p)) = v.split_once(':') {
            form.auto = Some((a.into(), p.into()));
        }
    }

    let (win_w, win_h) = std::env::var("JX_WINDOW")
        .ok()
        .and_then(|v| parse_window_size(&v))
        .unwrap_or((W as u32, H as u32));

    App::new()
        .add_plugins(DefaultPlugins.set(bevy::log::LogPlugin {
            // the text shaper warns once per Chinese string; it is harmless
            filter: "info,wgpu=error,naga=warn,icu_provider=off,symphonia_core=error,symphonia_bundle_mp3=error".into(),
            ..default()
        }).set(WindowPlugin {
            primary_window: Some(Window {
                title: "JX Online".into(),
                resolution: (win_w, win_h).into(),
                resizable: true,
                ime_enabled: true,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::BLACK))
        .insert_resource(files)
        .insert_resource(form)
        .insert_resource(Clicked::default())
        .insert_resource(Sync::default())
        .insert_resource(AnimCache::default())
        .insert_resource(NpcRegistry::default())
        .insert_resource(npcres::NpcTables::default())
        .insert_resource(PlayerRes::default())
        .insert_resource(hud_ui::SkillCatalog::default())
        .insert_resource(skillfx::FxTable::default())
        .insert_resource(hud_ui::PlayerStats::default())
        .insert_resource(hud_ui::InGameUiState::default())
        .insert_resource(hud_ui::HudActions::default())
        .insert_resource(minimap::MinimapState::default())
        .insert_resource(pathfind::PathGrid::default())
        .insert_resource(inv_ui::InventoryState::default())
        .insert_resource(shop_ui::ShopState::default())
        .insert_resource(chat_ui::ChatState::default())
        .insert_resource(settings_ui::SettingsState::default())
        .insert_resource(ObjCatalog::default())
        .insert_resource(GroundLoot::default())
        .insert_resource(dialog_ui::DialogState::default())
        .insert_resource(world::MapView::default())
        .insert_resource(Net::new(addr))
        .add_systems(Last, restore_login)
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                sync_ime_enabled,
                typing,
                ui::buttons,
                handle_clicks,
                network,
                refresh,
                enter_game,
                (
                    handle_warp,
                    minimap::sync_minimap_asset,
                    pathfind::sync_path_grid,
                    dialog_ui::update_dialog_ui,
                    hud_ui::sync_button_states,
                    hud_ui::update_ui_input,
                    inv_ui::update_inventory_ui,
                    minimap::update_minimap_input,
                    walk,
                    sync_ground_target_marker,
                    send_actions,
                    audio_hotkeys,
                    hud_ui::sync_top_and_bars,
                    hud_ui::sync_status_panel,
                    hud_ui::sync_skills_panel,
                    inv_ui::sync_inventory_ui,
                    inv_ui::sync_inventory_tooltip,
                    (minimap::sync_minimap_ui, minimap::sync_minimap_root_height).chain(),
                    minimap::sync_minimap_path_dots,
                    dialog_ui::sync_dialog_ui,
                )
                    .chain(),
                (
                    charsel_ui::update_charsel_ui,
                    send_charsel_actions,
                    charsel_ui::sync_charsel_ui,
                    charsel_ui::sync_preview,
                )
                    .chain(),
                hud_ui::sync_quest_panel,
                shop_ui::update_shop_ui,
                shop_ui::sync_shop_ui,
                animate_player,
                sync_player_hp_bar,
                report,
                (show_npcs, interpolate_npcs, animate_npcs, sync_ground_drops, sync_map_objs).chain(),
                animate_floating_text,
                skillfx::run,
                world::stream,
                (autologin, panel_driver, shot).chain(),
            ),
        )
        .add_systems(
            Update,
            (chat_ui::update_chat_ui, chat_ui::sync_chat_ui, hud_ui::update_quest_scroll),
        )
        .add_systems(
            Update,
            (inv_ui::update_box_ui, inv_ui::sync_box_ui).chain(),
        )
        .add_systems(
            Update,
            (settings_ui::update_settings_ui, settings_ui::sync_settings_ui),
        )
        .add_systems(Update, sync_login_visibility)
        .add_systems(Update, charsel_ui::sync_charsel_views.before(charsel_ui::sync_preview))
        .run();
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut fonts: ResMut<Assets<Font>>,
    files: Res<Files>,
) {
    commands.spawn(Camera2d);
    commands.insert_resource(npcres::NpcTables::load(&files));
    commands.insert_resource(PlayerRes::load(&files));
    commands.insert_resource(hud_ui::SkillCatalog::load(&files));
    commands.insert_resource(skillfx::FxTable::load(&files));
    commands.insert_resource(ObjCatalog::load(&files));
    let mut audio = audio::Audio::start(files.clone());
    audio.play_title_music();
    audio.play_ui(audio::UiSound::PopupOutgameWnd);
    commands.insert_resource(audio);
    let font_handle = match files.read("fonts/NotoSansSC-Regular.otf").map(Font::from_bytes) {
        Some(f) => fonts.add(f),
        None => {
            warn!("no CJK font in data/client/fonts; Chinese text will not render");
            Handle::default()
        }
    };
    commands.insert_resource(CjkFont(font_handle.clone()));

    spawn_login(&mut commands, &files, &mut images, font_handle);
}

fn spawn_login(
    commands: &mut Commands,
    files: &Files,
    images: &mut Assets<Image>,
    font_handle: Handle<Font>,
) {
    let sections = ui::spawn_ui(commands, files, images, "Ui/ctc/uinewlogin/登陆.ini", true);
    let rect_of = |n: &str| {
        sections
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(n))
            .map(|s| s.rect())
            .unwrap_or(Rect4 { x: 416.0, y: if n == "Account" { 253.0 } else { 286.0 }, w: 210.0, h: 20.0 })
    };
    let layout = Layout {
        account: rect_of("Account"),
        password: rect_of("Password"),
        mode_toggle: Rect4 { x: 260.0, y: 428.0, w: 280.0, h: 20.0 },
    };

    let text = |s: &str, c: Color, r: Rect4, label: Label, z: f32| {
        let mut pos = r.top_left();
        pos.y -= r.h / 2.0;
        pos.x += 3.0;
        pos.z = z;
        (
            Text2d::new(s),
            TextFont { font: font_handle.clone().into(), font_size: FontSize::Px(14.0), ..default() },
            TextColor(c),
            bevy::sprite::Anchor::CENTER_LEFT,
            Transform::from_translation(pos),
            label,
            LoginUi,
        )
    };
    let field_text = Color::srgb_u8(238, 222, 170);
    commands.spawn(text("", field_text, layout.account, Label::Account, 5.0));
    commands.spawn(text("", field_text, layout.password, Label::Password, 5.0));
    let st = Rect4 { x: 260.0, y: 405.0, w: 280.0, h: 20.0 };
    commands.spawn(text("", Color::srgb(1.0, 0.4, 0.4), st, Label::Status, 5.0));
    commands.spawn(text(
        "Chưa có tài khoản? Đăng ký",
        field_text,
        layout.mode_toggle,
        Label::ModeToggle,
        5.0,
    ));
    commands.insert_resource(layout);
    charsel_ui::spawn_charsel_ui(commands, font_handle, files, images);
}

pub fn insert_text(field: &mut String, text: &str) {
    for ch in text.chars().filter(|c| !c.is_whitespace()) {
        if field.chars().count() >= 80 {
            break;
        }
        field.push(ch);
    }
}

fn insert_into_focused(f: &mut Form, text: &str) {
    if f.auth.phase == Phase::CharSelect {
        if f.auth.creating {
            insert_text(&mut f.auth.new_char_name, text);
        }
    } else if f.auth.phase == Phase::Login {
        if f.focus_pass {
            insert_text(&mut f.password, text);
        } else {
            insert_text(&mut f.account, text);
        }
    }
}

fn sync_login_visibility(
    f: Res<Form>,
    mut q: Query<&mut Visibility, (With<LoginUi>, Without<charsel_ui::CharSelectOverlay>)>,
) {
    let want = if f.auth.phase == Phase::Login && !f.in_game {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut v in &mut q {
        if *v != want {
            *v = want;
        }
    }
}

pub fn ime_should_enable(phase: Phase, creating: bool, in_game: bool) -> bool {
    !in_game && (phase == Phase::Login || (phase == Phase::CharSelect && creating))
}

fn sync_ime_enabled(f: Res<Form>, chat: Res<chat_ui::ChatState>, mut win_q: Query<&mut Window>) {
    let target = ime_should_enable(f.auth.phase, f.auth.creating, f.in_game) || chat.input_open || chat.notes_draft.is_some();
    for mut w in &mut win_q {
        if w.ime_enabled != target {
            w.ime_enabled = target;
        }
    }
}

fn typing(
    mut ev: MessageReader<KeyboardInput>,
    mut ime_ev: MessageReader<Ime>,
    mut f: ResMut<Form>,
    net: Res<Net>,
) {
    for e in ev.read() {
        if !e.state.is_pressed() || f.in_game {
            continue;
        }
        let creating = f.auth.phase == Phase::CharSelect && f.auth.creating;
        match &e.logical_key {
            Key::Tab => {
                if f.auth.phase == Phase::Login {
                    f.focus_pass = !f.focus_pass;
                }
            }
            Key::Backspace => {
                if creating {
                    f.auth.new_char_name.pop();
                } else if f.auth.phase == Phase::Login {
                    if f.focus_pass { f.password.pop(); } else { f.account.pop(); }
                }
            }
            Key::Enter => {
                if creating {
                    submit_create(&mut f, &net);
                } else if f.auth.phase == Phase::Login {
                    f.auth.auto_direct = false;
                    submit(&mut f, &net);
                } else {
                    let cmd = f.auth.retry_listchars();
                    f.status = "connecting...".into();
                    let _ = net.tx.send(cmd);
                }
            }
            _ => {
                if let Some(t) = &e.text {
                    insert_into_focused(&mut f, t);
                }
            }
        }
    }
    for e in ime_ev.read() {
        if f.in_game {
            continue;
        }
        if let Ime::Commit { value, .. } = e {
            insert_into_focused(&mut f, value);
        }
    }
}

fn submit(f: &mut Form, net: &Net) {
    if f.auth.phase != Phase::Login {
        return;
    }
    if f.account.is_empty() || f.password.is_empty() {
        f.status = "enter account and password".into();
        return;
    }
    f.auth.status.clear();
    f.status = "connecting...".into();
    let verb = if f.auth.register_mode { "register" } else { "login" };
    let _ = net.tx.send(format!("{verb} {} {}", f.account, f.password));
}

fn submit_create(f: &mut Form, net: &Net) {
    match f.auth.on_submit_create() {
        Some(cmd) => {
            f.status = "connecting...".into();
            let _ = net.tx.send(cmd);
        }
        None => {
            if !f.auth.status.is_empty() {
                f.status = f.auth.status.clone();
            }
        }
    }
}

#[derive(Component)]
struct GameUi;

// Run after Update commands have been applied, including any last region/NPC spawns.
fn restore_login(
    mut commands: Commands,
    mut f: ResMut<Form>,
    roots: Query<
        Entity,
        Or<(
            With<GameUi>,
            With<Player>,
            With<GroundTargetMarker>,
            With<NpcMark>,
            With<GroundDropRoot>,
            With<FloatingText>,
            With<LoginUi>,
        )>,
    >,
    mut view: ResMut<world::MapView>,
    mut camera: Query<&mut Transform, With<Camera2d>>,
    files: Res<Files>,
    font: Res<CjkFont>,
    mut images: ResMut<Assets<Image>>,
    mut audio: ResMut<audio::Audio>,
) {
    if !std::mem::take(&mut f.restore_login) {
        return;
    }
    for e in &roots {
        commands.entity(e).despawn();
    }
    view.reset_for_warp(&mut commands);
    *view = world::MapView::default();
    for mut t in &mut camera {
        t.translation = Vec3::ZERO;
    }
    commands.insert_resource(Clicked::default());
    commands.insert_resource(Sync::default());
    commands.insert_resource(NpcRegistry::default());
    commands.insert_resource(hud_ui::PlayerStats::default());
    commands.insert_resource(hud_ui::InGameUiState::default());
    commands.insert_resource(hud_ui::HudActions::default());
    commands.insert_resource(minimap::MinimapState::default());
    commands.insert_resource(pathfind::PathGrid::default());
    commands.insert_resource(inv_ui::InventoryState::default());
    commands.insert_resource(shop_ui::ShopState::default());
    commands.insert_resource(chat_ui::ChatState::default());
    commands.insert_resource(settings_ui::SettingsState::default());
    commands.insert_resource(GroundLoot::default());
    commands.insert_resource(dialog_ui::DialogState::default());
    spawn_login(&mut commands, &files, &mut images, font.0.clone());
    audio.play_title_music();
}

fn reset_after_logout(f: &mut Form) {
    f.panel_driver_done = false;
    f.restore_login = true;
    f.spawn = None;
    f.mouse_armed = false;
    f.auto = None;
    f.auth = AuthFlow {
        status: f.auth.status.clone(),
        ..Default::default()
    };
    f.in_game = false;
    f.started = false;
    f.role.clear();
    f.password.clear();
    f.status = f.auth.status.clone();
}

fn handle_clicks(
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    l: Option<Res<Layout>>,
    mut clicked: ResMut<Clicked>,
    mut f: ResMut<Form>,
    net: Res<Net>,
) {
    if f.in_game {
        clicked.0 = None;
        return;
    }
    if let (Some(l), true) = (l, mouse.just_pressed(MouseButton::Left)) {
        if let Some(p) = win.iter().next().and_then(ui::ui_cursor) {
            if l.account.contains(p) { f.focus_pass = false }
            if l.password.contains(p) { f.focus_pass = true }
            if l.mode_toggle.contains(p) && f.auth.phase == Phase::Login {
                f.auth.register_mode = !f.auth.register_mode;
                f.status.clear();
            }
        }
    }
    match clicked.0.take().as_deref() {
        Some("Login") => {
            f.auth.auto_direct = false;
            submit(&mut f, &net)
        }
        Some("Cancel") => {
            f.account.clear();
            f.password.clear();
            f.status.clear();
        }
        _ => {}
    }
}

impl Net {
    fn new(addr: String) -> Self {
        let (tx, commands) = channel();
        let (replies, rx) = channel();
        let remote = addr.clone();
        std::thread::spawn(move || net_thread(remote, commands, replies));
        Self {
            addr,
            tx,
            rx: Mutex::new(rx),
        }
    }
}

fn net_thread(addr: String, cmds: Receiver<String>, replies: Sender<String>) {
    let mut conn: Option<(TcpStream, BufReader<TcpStream>)> = None;
    while let Ok(cmd) = cmds.recv() {
        if conn.is_none() {
            match TcpStream::connect(&addr).and_then(|s| {
                s.set_read_timeout(Some(std::time::Duration::from_secs(3)))?;
                let r = s.try_clone()?;
                Ok((s, BufReader::new(r)))
            }) {
                Ok(c) => conn = Some(c),
                Err(e) => {
                    let _ = replies.send(format!("fail connect {e}"));
                    return;
                }
            }
        }
        let (s, r) = conn.as_mut().unwrap();
        if writeln!(s, "{cmd}").is_err() {
            let _ = replies.send("fail connection lost".into());
            return;
        }
        // skip the server banner until an ok/fail line
        loop {
            let mut line = String::new();
            match r.read_line(&mut line) {
                Ok(0) | Err(_) => {
                    let _ = replies.send("fail no reply".into());
                    return;
                }
                Ok(_) => {
                    let l = line.trim();
                    let forward = l.starts_with("char ")
                        || l.starts_with("npc ")
                        || l.starts_with("drop ")
                        || l.starts_with("obj ")
                        || l == "drops_end"
                        || l.starts_with("eq ")
                        || l.starts_with("bag ")
                        || l == "inv_end"
                        || l.starts_with("box ")
                        || l.starts_with("boxitem ")
                        || l == "box_end"
                        || l.starts_with("stat ")
                        || l.starts_with("skill ")
                        || l == "skills_end"
                        || l.starts_with("hit ")
                        || l.starts_with("miss ")
                        || l.starts_with("kill ")
                        || l.starts_with("phit ")
                        || l.starts_with("pmiss ")
                        || l.starts_with("msg ")
                        || l.starts_with("dlg_text ")
                        || l.starts_with("dlg_opt ")
                        || l == "dlg_end"
                        || l == "dlg_close"
                        || l.starts_with("shop ")
                        || l == "notes"
                        || l.starts_with("notes ")
                        || l.starts_with("chat ")
                        || l.starts_with("goods ")
                        || l == "shop_end"
                        || l.starts_with("warp ");
                    if matches!(l, "ok logout" | "fail login first") {
                        let _ = replies.send(l.to_string());
                        return;
                    }
                    if forward {
                        let _ = replies.send(l.to_string());
                    } else if l.starts_with("ok") || l.starts_with("fail") {
                        let _ = replies.send(l.to_string());
                        break;
                    }
                }
            }
        }
    }
}


pub fn unescape_notes_reply(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn network(
    mut commands: Commands,
    net: Res<Net>,
    mut f: ResMut<Form>,
    mut sync: ResMut<Sync>,
    mut stats: ResMut<hud_ui::PlayerStats>,
    mut ui_state: ResMut<hud_ui::InGameUiState>,
    mut inv: ResMut<inv_ui::InventoryState>,
    mut shop: ResMut<shop_ui::ShopState>,
    mut chat: ResMut<chat_ui::ChatState>,
    mut loot: ResMut<GroundLoot>,
    mut dialog: ResMut<dialog_ui::DialogState>,
    audio: Res<audio::Audio>,
) {
    let rx = net.rx.lock().unwrap();
    while let Ok(msg) = rx.try_recv() {
        if msg.starts_with("fail connect")
            || msg == "fail no reply"
            || msg == "fail connection lost"
            || msg == "fail login first"
            || msg == "ok logout"
        {
            shop.reset();
            chat.reset();
            inv.close_box();
            // Rotate both channels so the next character cannot consume stale replies.
            commands.insert_resource(Net::new(net.addr.clone()));
            f.auth.status = if msg == "ok logout" {
                String::new()
            } else {
                "Mất kết nối — hãy đăng nhập lại.".into()
            };
            reset_after_logout(&mut f);
            return;
        }
        let parts: Vec<&str> = msg.split_whitespace().collect();
        if inv.apply_box_protocol_line(&msg) {
            if msg.starts_with("box ") && f.in_game {
                ui_state.inventory_open = true;
            }
            continue;
        }
        if parts.first() == Some(&"stat") {
            let first_sync = !stats.synced;
            let leveled = stats.apply_stat_line(&msg);
            if first_sync || leveled {
                info!("server: {msg}");
            }
            if leveled {
                audio.play_game(audio::GameSound::LevelUp);
            }
            continue;
        }
        if parts.first() == Some(&"eq") && parts.len() >= 18 {
            if let Ok(slot) = parts[1].parse::<usize>() {
                if slot < inv_ui::EQUIP_SLOT_COUNT {
                    inv.incoming_eq[slot] = inv_ui::ClientItem::parse_fields(&parts[2..]);
                }
            }
            continue;
        }
        if parts.first() == Some(&"bag") && parts.len() >= 18 {
            if let Some(it) = inv_ui::ClientItem::parse_fields(&parts[2..]) {
                inv.incoming_bag.push(it);
            }
            continue;
        }
        if msg == "inv_end" {
            inv.equipped = std::mem::take(&mut inv.incoming_eq);
            inv.bag = std::mem::take(&mut inv.incoming_bag);
            continue;
        }
        if parts.first() == Some(&"shop") && parts.len() >= 3 {
            if let Ok(id) = parts[1].parse::<i32>() {
                shop.begin_shop(id);
            }
            continue;
        }
        if parts.first() == Some(&"goods") {
            if let Some(good) = shop_ui::parse_goods_line(&parts) {
                if shop.goods.len() < shop_ui::SHOP_GOODS_MAX {
                    shop.goods.push(good);
                }
            }
            continue;
        }
        if msg == "shop_end" {
            shop.finish_shop();
            continue;
        }
        if parts.first() == Some(&"chat") {
            if let Some(line) = chat_ui::parse_chat_line(&msg) {
                chat.push_message(line);
            }
            continue;
        }
        if msg == "notes" || msg.starts_with("notes ") {
            chat.notes = unescape_notes_reply(msg.strip_prefix("notes ").unwrap_or(""));
            continue;
        }
        if parts.first() == Some(&"drop") && parts.len() >= 9 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            loot.incoming.push(NetDrop {
                id: n(1) as u32,
                x: n(2),
                y: n(3),
                is_money: parts[4] == "money",
                obj_idx: n(5),
                quality: n(6).clamp(0, 3) as u8,
                name: parts[8..].join(" ").replace('_', " "),
            });
            continue;
        }
        if let Some(o) = mapobj::parse_obj_line(&msg) {
            loot.obj_incoming.push(o);
            continue;
        }
        if msg == "drops_end" {
            loot.fresh = Some(std::mem::take(&mut loot.incoming));
            loot.obj_fresh = Some(std::mem::take(&mut loot.obj_incoming));
            continue;
        }
        if parts.first() == Some(&"skill") && parts.len() >= 5 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            sync.incoming_skills.push(hud_ui::SkillEntry {
                id: n(1) as u16,
                level: n(2),
                max_level: n(3),
                req_level: n(4),
            });
            continue;
        }
        if msg == "skills_end" {
            stats.skills = std::mem::take(&mut sync.incoming_skills);
            audio.play_game(audio::GameSound::LearnSkill);
            continue;
        }
        if let Some(rest) = msg.strip_prefix("msg ") {
            dialog.push_msg(rest);
            continue;
        }
        if let Some(rest) = msg.strip_prefix("dlg_text ") {
            sync.incoming_dlg_text = Some(rest.to_string());
            sync.incoming_dlg_opts.clear();
            continue;
        }
        if let Some(rest) = msg.strip_prefix("dlg_opt ") {
            if let Some((_, label)) = rest.split_once(' ') {
                sync.incoming_dlg_opts.push(label.to_string());
            }
            continue;
        }
        if msg == "dlg_end" {
            dialog.open = true;
            dialog.text = sync.incoming_dlg_text.take().unwrap_or_default();
            dialog.options = std::mem::take(&mut sync.incoming_dlg_opts);
            dialog.hovered = None;
            continue;
        }
        if msg == "dlg_close" {
            dialog.open = false;
            dialog.options.clear();
            dialog.hovered = None;
            continue;
        }
        if parts.first() == Some(&"warp") && parts.len() >= 4 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            sync.pending_warp = Some((n(1), n(2), n(3)));
            continue;
        }
        if parts.first() == Some(&"hit") && parts.len() >= 3 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            sync.fx.on_reply(n(1) as u32);
            sync.combat_events.push(CombatEvent::Hit {
                id: n(1) as u32,
                dmg: n(2),
            });
            continue;
        }
        if parts.first() == Some(&"miss") && parts.len() >= 2 {
            if let Ok(id) = parts[1].parse::<u32>() {
                sync.fx.on_reply(id);
                sync.combat_events.push(CombatEvent::Miss { id });
            }
            continue;
        }
        if parts.first() == Some(&"kill") && parts.len() >= 4 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            sync.combat_events.push(CombatEvent::Kill {
                id: n(1) as u32,
                exp: n(2),
                levels: n(3),
            });
            continue;
        }
        if parts.first() == Some(&"phit") && parts.len() >= 3 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            sync.combat_events.push(CombatEvent::PlayerHit {
                npc_id: n(1) as u32,
                dmg: n(2),
            });
            continue;
        }
        if parts.first() == Some(&"pmiss") && parts.len() >= 2 {
            if let Ok(npc_id) = parts[1].parse::<u32>() {
                sync.combat_events.push(CombatEvent::PlayerMiss { npc_id });
            }
            continue;
        }
        if !f.in_game {
            match apply_auth_reply(&mut f.auth, &msg) {
                Route::EnterGame(name, world, x, y) => {
                    f.role = name;
                    f.spawn = Some((world, x, y));
                    f.in_game = true;
                    let _ = net.tx.send("stats".into());
                    let _ = net.tx.send("skills".into());
                    let _ = net.tx.send("inv".into());
                    continue;
                }
                Route::AuthHandled(cmds) => {
                    for cmd in cmds {
                        let _ = net.tx.send(cmd);
                    }
                    f.status = f.auth.status.clone();
                    continue;
                }
                Route::Raw => {
                    f.auth.creating_inflight = false;
                }
            }
        }
        if !msg.starts_with("ok move ")
            && !msg.starts_with("ok jump ")
            && !msg.starts_with("npc ")
            && !msg.starts_with("ok npcs ")
            && !msg.starts_with("ok attack ")
            && !msg.starts_with("ok pickup ")
            && !msg.starts_with("ok equip ")
            && !msg.starts_with("ok unequip ")
            && !msg.starts_with("ok dropitem ")
            && !msg.starts_with("ok box")
            && msg != "ok inv"
        {
            info!("server: {msg}");
        }
        if let Some(npc) = parse_npc_line(&msg) {
            sync.incoming.push(npc);
        } else if parts.len() == 3 && parts[..2] == ["ok", "npcs"] {
            sync.fresh = Some(std::mem::take(&mut sync.incoming));
        } else if parts.len() == 2 && parts[..2] == ["ok", "skills"] {
            stats.skills = std::mem::take(&mut sync.incoming_skills);
        } else if parts.len() == 3 && parts[..2] == ["ok", "addskill"] {
            stats.skills = std::mem::take(&mut sync.incoming_skills);
            audio.play_game(audio::GameSound::LearnSkill);
        } else if parts.len() >= 2 && parts[..2] == ["ok", "pickup"] {
            audio.play_ui(audio::UiSound::PickPutItem);
        } else if parts.len() >= 2
            && matches!(
                parts[..2],
                ["ok", "addexp"]
                    | ["ok", "addstat"]
                    | ["ok", "stats"]
                    | ["ok", "talk"]
                    | ["ok", "obj"]
                    | ["ok", "choose"]
                    | ["ok", "attack"]
                    | ["ok", "inv"]
                    | ["ok", "equip"]
                    | ["ok", "unequip"]
                    | ["ok", "dropitem"]
                    | ["ok", "buy"]
                    | ["ok", "sell"]
                    | ["ok", "chat"]
                    | ["ok", "setnotes"]
                    | ["ok", "getnotes"]
                    | ["ok", "openshop"]
                    | ["ok", "boxput"]
                    | ["ok", "boxget"]
                    | ["ok", "boxcashput"]
                    | ["ok", "boxcashget"]
            )
        {
            // already reflected in preceding lines
        } else if parts.len() == 4 && parts[..2] == ["fail", "blocked"] {
            sync.snap = Some(Vec2::new(parts[2].parse().unwrap_or(0.0), parts[3].parse().unwrap_or(0.0)));
        } else if parts.len() == 4 && parts[..2] == ["ok", "move"] {
            sync.snap = None;
        } else if parts.len() == 4 && parts[..2] == ["ok", "jump"] {
            sync.pending_jump_land = Some(Vec2::new(
                parts[2].parse().unwrap_or(0.0),
                parts[3].parse().unwrap_or(0.0),
            ));
            sync.snap = None;
        } else if f.in_game {
            if msg.starts_with("fail ") {
                sync.fx.on_fail();
            }
            let hint = match msg.as_str() {
                "fail cannot_upgrade_basic" => "Đánh thường không thể cộng điểm nâng cấp!",
                "fail not_learned" => "Chưa học võ công này, đạt cấp 10 hãy tìm đệ tử môn phái để nhập phái học!",
                "fail req_level" => "Cấp độ nhân vật chưa đủ để sử dụng hoặc nâng cấp!",
                "fail req_sex" => "Giới tính nhân vật không phù hợp để mặc trang bị này!",
                "fail no_skill_point" => "Không đủ điểm kỹ năng!",
                "fail max_level" => "Kỹ năng này đã đạt cấp tối đa!",
                "fail no_mana" => "Không đủ nội lực!",
                "fail too_far" => "Khoảng cách quá xa, hãy tiến lại gần hơn!",
                "fail safe_zone" => "Khu vực an toàn trong thành không thể chiến đấu!",
                "fail skill_not_learned" => "Chưa học võ công này!",
                "fail not_attack_skill" => "Khinh công không dùng để tấn công — hãy nhấn Chuột phải hoặc Space để nhảy!",
                "fail bag_full" => "Hành trang đã đầy (30/30), hãy vứt bớt vật phẩm!",
                "fail no_shop" => "Hãy mở cửa hàng của NPC trước!",
                "fail no_goods" => "Cửa hàng không bán vật phẩm này!",
                "fail not_enough_cash" => "Không đủ ngân lượng!",
                "fail no_item" => "Vật phẩm không còn trong hành trang!",
                "fail no_box" => "Chưa mở rương đồ!",
                "fail box_full" => "Rương đồ đã đầy (60/60)!",
                "fail bad_amount" => "Số lượng không hợp lệ!",
                "fail amount_overflow" => "Số tiền vượt giới hạn!",
                "fail empty_chat" => "Tin nhắn trống!",
                "fail save_failed" => "Không lưu được nhân vật. Vui lòng thử lại.",
                "fail reward_pending" => "Máy chủ đang thử lưu lại phần thưởng.",
                "fail no_drop" => "Vật phẩm trên đất không còn tồn tại!",
                _ => msg.as_str(),
            };
            dialog.push_msg(hint);
        } else {
            f.status = msg;
        }
    }
}

fn refresh(f: Res<Form>, mut q: Query<(&Label, &mut Text2d)>) {
    for (l, mut t) in &mut q {
        t.0 = match l {
            Label::Account => f.account.clone(),
            Label::Password => "*".repeat(f.password.chars().count()),
            Label::Status => f.status.clone(),
            Label::ModeToggle => {
                if f.auth.register_mode {
                    "Đã có tài khoản? Đăng nhập".into()
                } else {
                    "Chưa có tài khoản? Đăng ký".into()
                }
            }
        };
    }
}

/// Tear down the login screen and start streaming the spawn map.
fn enter_game(
    mut commands: Commands,
    mut f: ResMut<Form>,
    mut sync: ResMut<Sync>,
    login: Query<Entity, With<LoginUi>>,
    mut cam: Query<&mut Transform, With<Camera2d>>,
    win: Query<&Window>,
    files: Res<Files>,
    mut view: ResMut<world::MapView>,
    font: Res<CjkFont>,
    mut images: ResMut<Assets<Image>>,
    mut audio: ResMut<audio::Audio>,
    mut ui_state: ResMut<hud_ui::InGameUiState>,
    mut stats: ResMut<hud_ui::PlayerStats>,
    mut chat: ResMut<chat_ui::ChatState>,
    minimap_state: ResMut<minimap::MinimapState>,
) {
    if !f.in_game || f.started {
        return;
    }
    f.started = true;
    if let Some(entry) = f.auth.chars.iter().find(|c| c.name == f.role) {
        stats.sex = entry.sex;
        stats.series = u8::try_from(entry.series).unwrap_or(1);
    }
    sync.since_report = 10.0;
    sync.since_move = 0.25;
    let Some((wid, x, y)) = f.spawn else { return };
    audio.play_ui(audio::UiSound::WndOpenClose);
    audio.play_map_music(wid);
    for e in &login {
        commands.entity(e).despawn();
    }
    let cam_x = x as f32;
    let cam_y = -(y as f32) / 2.0;
    if let Ok(mut t) = cam.single_mut() {
        t.translation = Vec3::new(cam_x, cam_y, 0.0);
    }
    view.dir = world::map_dir(&files, wid);
    if view.dir.is_none() {
        warn!("no map directory for world {wid}");
    }
    let (win_w, win_h) = win.iter().next().map(|w| (w.width(), w.height())).unwrap_or((W, H));
    world::prime_viewport(&mut commands, &files, &mut images, &mut view, cam_x, cam_y, win_w, win_h);
    ui_state.map_name = view
        .dir
        .as_ref()
        .and_then(|d| d.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    ui_state.player_coords = (x, y);
    let open_panels = std::env::var_os("JX_OPEN_PANELS").is_some();
    let open_inv = std::env::var_os("JX_OPEN_INV").is_some();
    let show_tip = std::env::var_os("JX_SHOW_TIP").is_some();
    hud_ui::spawn_in_game_ui(
        &mut commands,
        font.0.clone(),
        &f.role,
        open_panels,
        &mut ui_state,
        stats.sex,
        &files,
        &mut images,
    );
    if open_inv {
        ui_state.status_open = true;
        ui_state.inventory_open = true;
    } else if show_tip {
        ui_state.inventory_open = true;
    }
    if std::env::var_os("JX_OPEN_QUEST").is_some() {
        ui_state.quest_open = true;
    }
    if std::env::var_os("JX_OPEN_QUEST_TAB1").is_some() {
        ui_state.quest_tab = 1;
        chat.pending_getnotes = true;
    }
    if std::env::var_os("JX_OPEN_QUEST_SCROLL").is_some() {
        ui_state.quest_scroll = usize::MAX / 2;
    }
    inv_ui::spawn_inventory_panel(&mut commands, font.0.clone(), open_inv || show_tip, &files, &mut images);
    shop_ui::spawn_shop_panel(&mut commands, font.0.clone(), &files, &mut images);
    settings_ui::spawn_settings_panel(&mut commands, &font.0, &files, &mut images);
    minimap::spawn_minimap_ui(&mut commands, font.0.clone(), &files, &mut images, minimap_state);
    dialog_ui::spawn_dialog_ui(&mut commands, font.0.clone());
    chat_ui::spawn_chat_ui(&mut commands, &font.0);
    commands
        .spawn((
            Transform::from_xyz(x as f32, -(y as f32) / 2.0, world::depth(y as f32 / 2.0) + 0.0001),
            Visibility::Visible,
            Player {
                pos: Vec2::new(x as f32, y as f32),
                target: None,
                path: VecDeque::new(),
                path_goal: None,
                path_retries: 0,
                hold_replan_cd: 0.0,
                last_click_cell: None,
                jump: None,
                jump_cd: 0.0,
                dir: 0,
                moving: false,
                running: true,
                sitting: false,
                anim_t: 0.0,
                prev_action: None,
                attack_target: None,
                talk_target: None,
                pickup_target: None,
                obj_target: None,
                attack_cd: 0.0,
                attack_anim_t: 0.0,
                attack_anim_action: None,
                hurt_flash_t: 0.0,
                pending_oneshot_sfx: None,
                hovered_npc: None,
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                Sprite::default(),
                bevy::sprite::Anchor::TOP_LEFT,
                Transform::default(),
                Visibility::Hidden,
                PlayerShadow,
            ));
            for part_id in PLAYER_PARTS {
                parent.spawn((
                    Sprite::default(),
                    bevy::sprite::Anchor::TOP_LEFT,
                    Transform::default(),
                    Visibility::Hidden,
                    PlayerPart(part_id),
                ));
            }
            parent.spawn((
                Sprite::from_color(Color::srgba(0.05, 0.05, 0.05, 0.85), Vec2::new(44.0, 5.0)),
                bevy::sprite::Anchor::CENTER,
                Transform::from_xyz(0.0, 71.0, 148.0),
                PlayerHpBg,
            ));
            parent.spawn((
                Sprite::from_color(Color::srgb(0.22, 0.84, 0.34), Vec2::new(42.0, 3.0)),
                bevy::sprite::Anchor::CENTER_LEFT,
                Transform::from_xyz(-21.0, 71.0, 149.0),
                PlayerHpFill { max_w: 42.0 },
            ));
            parent.spawn((
                Text2d::new(f.role.clone()),
                TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                TextFont { font: font.0.clone().into(), font_size: FontSize::Px(13.0), ..default() },
                TextColor(Color::srgb(0.85, 1.0, 0.85)),
                Transform::from_xyz(0.0, 82.0, 150.0),
                PlayerNameTag,
            ));
        });
    commands.spawn((
        Sprite::from_color(Color::srgba(0.35, 0.96, 0.68, 0.82), Vec2::new(10.0, 10.0)),
        Transform::from_xyz(0.0, 0.0, -8.0).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
        Visibility::Hidden,
        GroundTargetMarker,
    ));
}

fn handle_warp(
    mut commands: Commands,
    mut sync: ResMut<Sync>,
    mut f: ResMut<Form>,
    files: Res<Files>,
    mut view: ResMut<world::MapView>,
    mut images: ResMut<Assets<Image>>,
    mut audio: ResMut<audio::Audio>,
    mut registry: ResMut<NpcRegistry>,
    mut loot: ResMut<GroundLoot>,
    mut minimap_state: ResMut<minimap::MinimapState>,
    win: Query<&Window>,
    npcs_q: Query<Entity, (With<NpcMark>, Without<GroundDropRoot>)>,
    drops_q: Query<Entity, (With<GroundDropRoot>, Without<NpcMark>)>,
    mut player: Query<(&mut Player, &mut Transform), (Without<Camera2d>, Without<NpcMark>, Without<GroundDropRoot>)>,
    mut cam: Query<&mut Transform, (With<Camera2d>, Without<Player>, Without<NpcMark>, Without<GroundDropRoot>)>,
) {
    let Some((wid, x, y)) = sync.pending_warp.take() else { return };
    if !f.in_game {
        return;
    }
    let world_changed = f.spawn.map(|s| s.0) != Some(wid);
    f.spawn = Some((wid, x, y));
    let new_pos = Vec2::new(x as f32, y as f32);
    let cam_x = x as f32;
    let cam_y = -(y as f32) / 2.0;
    if let Ok((mut p, mut pt)) = player.single_mut() {
        let prev_pos = p.pos;
        let old_goal = p.path_goal;
        p.pos = new_pos;
        p.target = None;
        p.path.clear();
        p.path_goal = None;
        p.last_click_cell = None;
        p.jump = None;
        p.attack_target = None;
        p.talk_target = None;
        p.pickup_target = None;
        p.obj_target = None;
        p.moving = false;
        p.sitting = false;
        if !world_changed && (new_pos - prev_pos).length() <= 512.0 {
            if let Some(goal) = old_goal {
                minimap_state.pending_move_target = Some(goal);
            }
        }
        pt.translation = Vec3::new(cam_x, cam_y, world::depth(-cam_y) + 0.0001);
    }
    if let Ok(mut ct) = cam.single_mut() {
        ct.translation.x = cam_x;
        ct.translation.y = cam_y;
    }
    if world_changed {
        for e in &npcs_q {
            commands.entity(e).despawn();
        }
        registry.active.clear();
        for e in &drops_q {
            commands.entity(e).despawn();
        }
        loot.active.clear();
        loot.positions.clear();
        loot.hovered_drop = None;
        loot.fresh = None;
        loot.incoming.clear();
        for (_, e) in loot.obj_active.drain() {
            commands.entity(e).despawn();
        }
        loot.objs.clear();
        loot.obj_incoming.clear();
        loot.obj_fresh = None;
        loot.hovered_obj = None;
        view.reset_for_warp(&mut commands);
        view.dir = world::map_dir(&files, wid);
        let (win_w, win_h) = win.iter().next().map(|w| (w.width(), w.height())).unwrap_or((W, H));
        world::prime_viewport(&mut commands, &files, &mut images, &mut view, cam_x, cam_y, win_w, win_h);
        audio.play_map_music(wid);
    }
    sync.last_npcs_rx = 0;
    sync.since_report = 10.0;
}

fn send_actions(
    f: Res<Form>,
    mut actions: ResMut<hud_ui::HudActions>,
    mut inv: ResMut<inv_ui::InventoryState>,
    mut shop: ResMut<shop_ui::ShopState>,
    mut chat: ResMut<chat_ui::ChatState>,
    mut dialog: ResMut<dialog_ui::DialogState>,
    net: Res<Net>,
) {
    if !f.in_game {
        return;
    }
    if let Some(stat) = actions.add_stat.take() {
        let _ = net.tx.send(format!("addstat {stat} 1"));
    }
    if let Some(sid) = actions.add_skill.take() {
        let _ = net.tx.send(format!("addskill {sid}"));
    }
    if let Some(amt) = actions.add_exp.take() {
        let _ = net.tx.send(format!("addexp {amt}"));
    }
    if let Some(uid) = inv.pending_equip.take() {
        let _ = net.tx.send(format!("equip {uid}"));
    }
    if let Some(uid) = inv.pending_use.take() {
        let _ = net.tx.send(format!("use {uid}"));
    }
    if let Some(slot) = inv.pending_unequip.take() {
        let _ = net.tx.send(format!("unequip {slot}"));
    }
    if let Some(uid) = inv.pending_drop.take() {
        let _ = net.tx.send(format!("dropitem {uid}"));
    }
    for cmd in inv.take_box_commands() {
        let _ = net.tx.send(cmd);
    }
    if let Some(idx) = dialog.pending_choose.take() {
        let _ = net.tx.send(format!("choose {idx}"));
    }
    if let Some(tpl_idx) = shop.pending_buy.take() {
        let _ = net.tx.send(format!("buy {} {tpl_idx}", shop.shop_id));
    }
    if let Some(uid) = shop.pending_sell.take() {
        let _ = net.tx.send(format!("sell {uid}"));
    }
    if let Some(text) = chat.pending_send.take() {
        let _ = net.tx.send(format!("chat {text}"));
    }
    if chat.pending_getnotes {
        chat.pending_getnotes = false;
        let _ = net.tx.send("getnotes".to_string());
    }
    if let Some(notes) = chat.pending_notes.take() {
        let escaped = notes.replace('\\', "\\\\").replace('\n', "\\n");
        let _ = net.tx.send(format!("setnotes {escaped}"));
    }
}

fn send_charsel_actions(
    mut f: ResMut<Form>,
    mut state: ResMut<charsel_ui::CharSelectState>,
    net: Res<Net>,
) {
    if let Some(id) = state.pending_select.take() {
        if net.tx.send(format!("selectchar {id}")).is_ok() {
            f.auth.phase = Phase::Selecting;
        } else {
            f.auth.status = "Không gửi được lệnh chọn nhân vật.".to_string();
            f.status = f.auth.status.clone();
        }
    }
    if state.pending_create {
        state.pending_create = false;
        submit_create(&mut f, &net);
    }
    if state.pending_logout {
        state.pending_logout = false;
        let _ = net.tx.send("logout".to_string());
    }
    if let Some(id) = state.pending_delete.take() {
        let _ = net.tx.send(format!("delchar {id}"));
    }
}

fn audio_hotkeys(
    f: Res<Form>,
    keys: Res<ButtonInput<KeyCode>>,
    chat: Res<chat_ui::ChatState>,
    mut actions: ResMut<hud_ui::HudActions>,
    mut audio: ResMut<audio::Audio>,
) {
    if !f.in_game || chat.input_open || chat.notes_draft.is_some() {
        return;
    }
    if keys.just_pressed(KeyCode::KeyM) || std::mem::take(&mut actions.toggle_mute) {
        audio.toggle_mute();
    }
    if keys.just_pressed(KeyCode::Minus) || keys.just_pressed(KeyCode::NumpadSubtract) {
        audio.adjust_volume(-0.1);
    }
    if keys.just_pressed(KeyCode::Equal) || keys.just_pressed(KeyCode::NumpadAdd) {
        audio.adjust_volume(0.1);
    }
    if actions.vol_delta.abs() > f32::EPSILON {
        audio.adjust_volume(actions.vol_delta);
        actions.vol_delta = 0.0;
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct NavParams<'w> {
    minimap_state: ResMut<'w, minimap::MinimapState>,
    path_grid: ResMut<'w, pathfind::PathGrid>,
    dialog: ResMut<'w, dialog_ui::DialogState>,
    loot: ResMut<'w, GroundLoot>,
}

fn plan_path_to(
    p: &mut Player,
    goal: Vec2,
    path_grid: &pathfind::PathGrid,
    view: &world::MapView,
    dialog: &mut dialog_ui::DialogState,
    notify_on_fail: bool,
) -> bool {
    if let Some(pts) = path_grid.map.find_path(p.pos, goal, Some(&view.obstacles)) {
        p.path = VecDeque::from(pts);
        p.path_goal = p.path.back().copied();
        p.target = p.path.pop_front();
        true
    } else {
        p.path.clear();
        p.path_goal = None;
        p.target = None;
        if notify_on_fail {
            dialog.push_msg("Không tìm thấy đường đi tới vị trí này.");
        }
        false
    }
}

fn step_along_target(p: &mut Player, cur_speed: i32, dt: f32) -> Vec2 {
    let Some(t) = p.target else {
        return Vec2::ZERO;
    };
    let to_scene = t - p.pos;
    let max_step = cur_speed as f32 * hud_ui::GAME_FPS * dt;
    if to_scene.length() <= max_step {
        p.target = p.path.pop_front();
        if p.target.is_none() {
            p.path_goal = None;
        }
        to_scene
    } else {
        hud_ui::scene_step(to_scene, cur_speed, dt)
    }
}

fn scene_dir_from_dir8(dir8: usize) -> Vec2 {
    let angle = (dir8 % 8) as f32 * std::f32::consts::FRAC_PI_4;
    Vec2::new(-angle.sin(), angle.cos() * 2.0).normalize_or_zero()
}

/// Hold or click left mouse to walk (pathfinding around obstacles) or interact with NPCs/monsters; Right-click/Space leaps with Khinh Công; `R` toggles run/walk; `1/2/3` selects skills.
fn walk(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    time: Res<Time>,
    mut f: ResMut<Form>,
    mut sync: ResMut<Sync>,
    mut player: Query<
        (&mut Player, &mut Transform),
        (Without<Camera2d>, Without<NpcMark>, Without<GroundTargetMarker>),
    >,
    mut cam: Query<
        &mut Transform,
        (With<Camera2d>, Without<Player>, Without<NpcMark>, Without<GroundTargetMarker>),
    >,
    view: Res<world::MapView>,
    mut stats: ResMut<hud_ui::PlayerStats>,
    mut ui_state: ResMut<hud_ui::InGameUiState>,
    mut actions: ResMut<hud_ui::HudActions>,
    mut nav: NavParams,
    chat: Res<chat_ui::ChatState>,
    npcs_q: Query<&NpcMark, (Without<Player>, Without<Camera2d>, Without<GroundTargetMarker>)>,
    net: Res<Net>,
) {
    if !f.in_game {
        return;
    }
    let kb_locked = nav.dialog.open || chat.input_open || chat.notes_draft.is_some();
    if ui_state.pointer_over_ui && mouse.just_pressed(MouseButton::Left) {
        f.mouse_armed = false;
    } else if !f.mouse_armed && !mouse.pressed(MouseButton::Left) {
        f.mouse_armed = true;
    }

    let (Ok((mut p, mut pt)), Ok(mut ct)) = (player.single_mut(), cam.single_mut()) else { return };
    let dt = time.delta_secs().min(0.05);
    p.hold_replan_cd = (p.hold_replan_cd - dt).max(0.0);
    p.jump_cd = (p.jump_cd - dt).max(0.0);

    if !kb_locked && (keys.just_pressed(KeyCode::KeyR) || std::mem::take(&mut actions.toggle_run)) {
        if p.running {
            p.running = false;
        } else if stats.fight_state == 0 || (stats.sp > 0 && stats.sp_smooth >= 1.0) {
            p.running = true;
        }
    }
    if stats.fight_state != 0 && (stats.sp <= 0 || stats.sp_smooth <= 0.0) {
        p.running = false;
    }

    if !kb_locked
        && p.jump.is_none()
        && (keys.just_pressed(KeyCode::KeyV) || std::mem::take(&mut actions.toggle_sit))
    {
        if p.sitting {
            p.sitting = false;
            p.anim_t = 0.0;
        } else if p.attack_anim_t <= 0.0 {
            p.sitting = true;
            p.moving = false;
            p.target = None;
            p.path.clear();
            p.path_goal = None;
            p.last_click_cell = None;
            p.attack_target = None;
            p.talk_target = None;
            p.pickup_target = None;
            p.obj_target = None;
            p.anim_t = 0.0;
        }
    }

    if !kb_locked {
        if keys.just_pressed(KeyCode::Digit1) {
            stats.active_skill = 53;
        }
        if keys.just_pressed(KeyCode::Digit2) {
            if let Some(sk) = stats
                .skills
                .iter()
                .find(|s| !matches!(s.id, 1 | 2 | 53 | 210) && s.level >= 1)
            {
                stats.active_skill = sk.id;
            }
        }
    }

    if let Some(land) = sync.pending_jump_land.take() {
        if let Some(ref mut jm) = p.jump {
            jm.end = land;
        } else {
            p.pos = land;
        }
    }

    if let Some(s) = sync.snap.take() {
        let rejected = p.pos;
        p.pos = s;
        p.jump = None;
        p.attack_target = None;
        p.talk_target = None;
        p.pickup_target = None;
        p.obj_target = None;
        p.last_click_cell = None;
        if let Some(goal) = p.path_goal {
            let rc = pathfind::scene_to_cell(rejected);
            if p.path_retries < 2 {
                p.path_retries += 1;
                if rc != pathfind::scene_to_cell(s) && (rejected - s).length() < 400.0 {
                    nav.path_grid.map.blocked_overrides.insert(rc);
                }
                plan_path_to(&mut p, goal, &nav.path_grid, &view, &mut nav.dialog, false);
            } else {
                p.target = None;
                p.path.clear();
                p.path_goal = None;
            }
        } else {
            p.target = None;
            p.path.clear();
            p.path_goal = None;
        }
    }

    if let Some(mt) = nav.minimap_state.pending_move_target.take() {
        p.sitting = false;
        p.attack_target = None;
        p.talk_target = None;
        p.pickup_target = None;
        p.obj_target = None;
        p.last_click_cell = None;
        p.path_retries = 0;
        plan_path_to(&mut p, mt, &nav.path_grid, &view, &mut nav.dialog, true);
    }

    let cursor_screen = win
        .iter()
        .next()
        .and_then(|w| w.cursor_position().map(|c| {
            let sx = ct.translation.x + c.x - w.width() / 2.0;
            let sy = -(ct.translation.y) + c.y - w.height() / 2.0;
            Vec2::new(sx, sy)
        }));

    p.hovered_npc = if ui_state.pointer_over_ui {
        None
    } else {
        cursor_screen.and_then(|sc| {
            let mut best: Option<(u32, i32, f32)> = None;
            for n in &npcs_q {
                if n.action == NpcAction::Dead {
                    continue;
                }
                let nx = n.render_pos.x;
                let nsy = n.render_pos.y * 0.5;
                let ny = n.render_pos.y as i32;
                let dx = (sc.x - nx).abs();
                let dy = sc.y - nsy;
                if dx <= 34.0 && (-78.0..=16.0).contains(&dy) {
                    let dist2 = dx * dx + (dy + 28.0) * (dy + 28.0);
                    let replace = match best {
                        None => true,
                        Some((_, by, bdist)) => ny > by || (ny == by && dist2 < bdist),
                    };
                    if replace {
                        best = Some((n.id, ny, dist2));
                    }
                }
            }
            best.map(|(id, _, _)| id)
        })
    };

    nav.loot.hovered_drop = if ui_state.pointer_over_ui || p.hovered_npc.is_some() {
        None
    } else {
        cursor_screen.and_then(|sc| {
            let mut best: Option<(u32, f32)> = None;
            for (&id, &pos) in &nav.loot.positions {
                let dx = (sc.x - pos.x).abs();
                let dy = sc.y - pos.y * 0.5;
                if dx <= 28.0 && (-34.0..=18.0).contains(&dy) {
                    let dist2 = dx * dx + (dy + 8.0) * (dy + 8.0);
                    if best.is_none_or(|(_, bdist)| dist2 < bdist) {
                        best = Some((id, dist2));
                    }
                }
            }
            best.map(|(id, _)| id)
        })
    };

    nav.loot.hovered_obj = if ui_state.pointer_over_ui || p.hovered_npc.is_some() || nav.loot.hovered_drop.is_some() {
        None
    } else {
        cursor_screen.and_then(|sc| mapobj::pick(&nav.loot.objs, (sc.x, sc.y)))
    };

    if !kb_locked && p.jump.is_none() {
        let right_click_jump = !ui_state.pointer_over_ui && mouse.just_pressed(MouseButton::Right);
        let hotkey_jump = keys.just_pressed(KeyCode::Space)
            || keys.just_pressed(KeyCode::Digit3)
            || std::mem::take(&mut actions.trigger_jump);
        let has_jump = stats.skills.iter().any(|s| s.id == 210 && s.level >= 1);
        if !has_jump && hotkey_jump {
            nav.dialog.push_msg(
                "Chưa học Khinh Công! Hãy gặp Võ Sư ở Đông Bắc cổng Bắc Ba Lăng Huyện (534, 953) để học.",
            );
        } else if has_jump && (right_click_jump || hotkey_jump) && p.jump_cd <= 0.0 {
            if stats.mp < 1 {
                nav.dialog.push_msg("Không đủ nội lực để thi triển Khinh Công!");
            } else {
                let target_scene = if right_click_jump || keys.just_pressed(KeyCode::Space) {
                    if let Some(sc) = cursor_screen.filter(|_| !ui_state.pointer_over_ui) {
                        Vec2::new(sc.x, sc.y * 2.0)
                    } else {
                        p.pos + scene_dir_from_dir8(p.dir) * 320.0
                    }
                } else {
                    p.pos + scene_dir_from_dir8(p.dir) * 320.0
                };
                if let Some(end) = nav.path_grid.map.compute_jump_landing(
                    p.pos,
                    target_scene,
                    Some(&view.obstacles),
                ) {
                    let dist = end.distance(p.pos);
                    let duration = (dist / (12.0 * hud_ui::GAME_FPS)).clamp(0.28, 0.72);
                    let peak_height = (dist * 0.24).clamp(26.0, 92.0);
                    p.sitting = false;
                    p.moving = false;
                    p.target = None;
                    p.path.clear();
                    p.path_goal = None;
                    p.last_click_cell = None;
                    p.talk_target = None;
                    p.attack_target = None;
                    p.pickup_target = None;
                    p.obj_target = None;
                    p.dir = dir8_from_screen(end.x - p.pos.x, (end.y - p.pos.y) * 0.5);
                    p.anim_t = 0.0;
                    p.jump_cd = 0.35;
                    p.jump = Some(JumpMotion {
                        start: p.pos,
                        end,
                        elapsed: 0.0,
                        duration,
                        peak_height,
                    });
                    let _ = net.tx.send(format!(
                        "jump {} {}",
                        target_scene.x as i32, target_scene.y as i32
                    ));
                } else {
                    nav.dialog.push_msg("Không thể nhảy tới vị trí này!");
                }
            }
        }
    }

    if !ui_state.pointer_over_ui && f.mouse_armed && !kb_locked && p.jump.is_none() {
        if mouse.just_pressed(MouseButton::Left) {
            let mut picked_npc = false;
            if let Some(nid) = p.hovered_npc {
                if let Some(npc) = npcs_q.iter().find(|n| n.id == nid) {
                    if npc.kind == 3 {
                        p.sitting = false;
                        p.talk_target = Some(nid);
                        p.attack_target = None;
                        p.pickup_target = None;
                        p.obj_target = None;
                        p.target = None;
                        p.path.clear();
                        p.path_goal = None;
                        p.last_click_cell = None;
                        p.hold_replan_cd = 0.0;
                        f.mouse_armed = false;
                        picked_npc = true;
                    } else if npc.kind == 0 {
                        p.sitting = false;
                        p.attack_target = Some(nid);
                        p.talk_target = None;
                        p.pickup_target = None;
                        p.obj_target = None;
                        p.target = None;
                        p.path.clear();
                        p.path_goal = None;
                        p.last_click_cell = None;
                        p.hold_replan_cd = 0.0;
                        f.mouse_armed = false;
                        picked_npc = true;
                    }
                }
            }
            let mut picked_entity = picked_npc;
            if !picked_entity {
                if let Some(did) = nav.loot.hovered_drop {
                    p.sitting = false;
                    p.pickup_target = Some(did);
                    p.attack_target = None;
                    p.talk_target = None;
                    p.target = None;
                    p.path.clear();
                    p.path_goal = None;
                    p.last_click_cell = None;
                    p.hold_replan_cd = 0.0;
                    f.mouse_armed = false;
                    picked_entity = true;
                }
            }
            if !picked_entity {
                if let Some(oid) = nav.loot.hovered_obj {
                    p.sitting = false;
                    p.obj_target = Some(oid);
                    p.pickup_target = None;
                    p.attack_target = None;
                    p.talk_target = None;
                    p.target = None;
                    p.path.clear();
                    p.path_goal = None;
                    p.last_click_cell = None;
                    p.hold_replan_cd = 0.0;
                    f.mouse_armed = false;
                    picked_entity = true;
                }
            }
            if !picked_entity {
                if let Some(sc) = cursor_screen {
                    p.pickup_target = None;
                    p.obj_target = None;
                    p.attack_target = None;
                    p.talk_target = None;
                    p.path_retries = 0;
                    let goal = Vec2::new(sc.x, sc.y * 2.0);
                    let goal_cell = pathfind::scene_to_cell(goal);
                    let screen_delta = Vec2::new(sc.x - p.pos.x, sc.y - p.pos.y * 0.5);
                    if screen_delta.length() < 6.0 {
                        p.target = None;
                        p.path.clear();
                        p.path_goal = None;
                        p.last_click_cell = None;
                    } else {
                        p.sitting = false;
                        p.last_click_cell = Some(goal_cell);
                        p.hold_replan_cd = 0.15;
                        if nav.path_grid.map.scene_line_clear(p.pos, goal, Some(&view.obstacles)) {
                            p.path.clear();
                            p.path_goal = Some(goal);
                            p.target = Some(goal);
                        } else {
                            plan_path_to(&mut p, goal, &nav.path_grid, &view, &mut nav.dialog, true);
                        }
                    }
                }
            }
        } else if mouse.pressed(MouseButton::Left) {
            if let Some(sc) = cursor_screen {
                let goal = Vec2::new(sc.x, sc.y * 2.0);
                let goal_cell = pathfind::scene_to_cell(goal);
                let screen_delta = Vec2::new(sc.x - p.pos.x, sc.y - p.pos.y * 0.5);
                if screen_delta.length() < 6.0 {
                    p.pickup_target = None;
                    p.obj_target = None;
                    p.attack_target = None;
                    p.talk_target = None;
                    p.target = None;
                    p.path.clear();
                    p.path_goal = None;
                    p.last_click_cell = None;
                } else if nav.path_grid.map.scene_line_clear(p.pos, goal, Some(&view.obstacles)) {
                    p.pickup_target = None;
                    p.obj_target = None;
                    p.attack_target = None;
                    p.talk_target = None;
                    p.sitting = false;
                    p.path.clear();
                    p.path_goal = Some(goal);
                    p.target = Some(goal);
                    p.last_click_cell = Some(goal_cell);
                } else if (p.last_click_cell != Some(goal_cell) || (p.target.is_none() && p.path.is_empty()))
                    && p.hold_replan_cd <= 0.0
                {
                    p.pickup_target = None;
                    p.obj_target = None;
                    p.attack_target = None;
                    p.talk_target = None;
                    p.sitting = false;
                    p.hold_replan_cd = 0.15;
                    p.last_click_cell = Some(goal_cell);
                    p.path_retries = 0;
                    plan_path_to(&mut p, goal, &nav.path_grid, &view, &mut nav.dialog, false);
                }
            }
        }
    }

    let mut d = Vec2::ZERO;
    if !kb_locked {
        if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) { d.y -= 1.0 }
        if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) { d.y += 1.0 }
        if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) { d.x -= 1.0 }
        if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) { d.x += 1.0 }
    }

    p.attack_cd = (p.attack_cd - dt).max(0.0);
    p.attack_anim_t = (p.attack_anim_t - dt).max(0.0);
    if p.attack_anim_t <= 0.0 {
        p.attack_anim_action = None;
    }

    if let Some(mut jm) = p.jump.take() {
        jm.elapsed += dt;
        let u = (jm.elapsed / jm.duration.max(0.01)).clamp(0.0, 1.0);
        p.pos = jm.start.lerp(jm.end, u);
        p.moving = false;
        if u < 1.0 {
            p.jump = Some(jm);
        } else {
            p.anim_t = 0.0;
            let _ = net.tx.send(format!("move {} {} stand", p.pos.x as i32, p.pos.y as i32));
        }
    } else {
        let cur_speed = if p.running { stats.run_speed } else { stats.walk_speed };
        let mut delta = Vec2::ZERO; // scene units
        if d != Vec2::ZERO {
            p.sitting = false;
            p.target = None;
            p.path.clear();
            p.path_goal = None;
            p.last_click_cell = None;
            p.attack_target = None;
            p.talk_target = None;
            p.pickup_target = None;
            p.obj_target = None;
            let scene_dir = Vec2::new(d.x, d.y * 2.0);
            delta = hud_ui::scene_step(scene_dir, cur_speed, dt);
        } else if let Some(tid) = p.talk_target {
            if let Some(npc) = npcs_q.iter().find(|n| n.id == tid) {
                let goal = npc.render_pos;
                let to = goal - p.pos;
                if to.length() <= 160.0 {
                    p.talk_target = None;
                    p.target = None;
                    p.path.clear();
                    p.path_goal = None;
                    p.last_click_cell = None;
                    p.dir = dir8_from_screen(to.x, to.y * 0.5);
                    let _ = net.tx.send(format!("talk {tid}"));
                } else if nav.path_grid.map.scene_line_clear(p.pos, goal, Some(&view.obstacles)) {
                    p.path.clear();
                    p.path_goal = None;
                    p.target = None;
                    delta = hud_ui::scene_step(to, cur_speed, dt);
                } else {
                    let goal_cell = pathfind::scene_to_cell(goal);
                    let mut ok = true;
                    if (p.target.is_none() && p.path.is_empty())
                        || (p.last_click_cell != Some(goal_cell) && p.hold_replan_cd <= 0.0)
                    {
                        p.hold_replan_cd = 0.25;
                        p.last_click_cell = Some(goal_cell);
                        p.path_retries = 0;
                        ok = plan_path_to(&mut p, goal, &nav.path_grid, &view, &mut nav.dialog, false);
                        if !ok {
                            p.talk_target = None;
                            p.last_click_cell = None;
                            nav.dialog.push_msg("Không tìm thấy đường đi tới mục tiêu này.");
                        }
                    }
                    if ok {
                        delta = step_along_target(&mut p, cur_speed, dt);
                    }
                }
            } else {
                p.talk_target = None;
                p.path.clear();
                p.path_goal = None;
                p.target = None;
                p.last_click_cell = None;
            }
        } else if let Some(aid) = p.attack_target {
            if let Some(npc) = npcs_q.iter().find(|n| n.id == aid && n.action != NpcAction::Dead) {
                let goal = npc.render_pos;
                let to = goal - p.pos;
                let use_skill = if !matches!(stats.active_skill, 53 | 210) && stats.mp >= 4 {
                    stats.active_skill
                } else {
                    53
                };
                let range = if matches!(use_skill, 45 | 47) { 360.0 } else { 88.0 };
                if to.length() <= range {
                    p.target = None;
                    p.path.clear();
                    p.path_goal = None;
                    p.last_click_cell = None;
                    if stats.fight_state == 0 {
                        if p.attack_cd <= 0.0 {
                            p.attack_cd = 1.0;
                            nav.dialog.push_msg("Khu vực an toàn trong thành không thể chiến đấu!");
                        }
                        p.attack_target = None;
                    } else {
                        if to.length_squared() > 1.0 {
                            p.dir = dir8_from_screen(to.x, to.y * 0.5);
                        }
                        if p.attack_cd <= 0.0 {
                            p.attack_cd = 0.65;
                            let act = if use_skill == 53 {
                                PlayerAction::Attack
                            } else {
                                PlayerAction::Magic
                            };
                            p.attack_anim_action = Some(act);
                            p.attack_anim_t = 12.0 / 18.0;
                            p.anim_t = 0.0;
                            p.pending_oneshot_sfx = Some(act);
                            sync.fx.note_cast(use_skill, aid, p.pos, goal);
                            let _ = net.tx.send(format!("attack {aid} {use_skill}"));
                        }
                    }
                } else if nav.path_grid.map.scene_line_clear(p.pos, goal, Some(&view.obstacles)) {
                    p.path.clear();
                    p.path_goal = None;
                    p.target = None;
                    delta = hud_ui::scene_step(to, cur_speed, dt);
                } else {
                    let goal_cell = pathfind::scene_to_cell(goal);
                    let mut ok = true;
                    if (p.target.is_none() && p.path.is_empty())
                        || (p.last_click_cell != Some(goal_cell) && p.hold_replan_cd <= 0.0)
                    {
                        p.hold_replan_cd = 0.25;
                        p.last_click_cell = Some(goal_cell);
                        p.path_retries = 0;
                        ok = plan_path_to(&mut p, goal, &nav.path_grid, &view, &mut nav.dialog, false);
                        if !ok {
                            p.attack_target = None;
                            p.last_click_cell = None;
                            nav.dialog.push_msg("Không tìm thấy đường đi tới mục tiêu này.");
                        }
                    }
                    if ok {
                        delta = step_along_target(&mut p, cur_speed, dt);
                    }
                }
            } else {
                p.attack_target = None;
                p.path.clear();
                p.path_goal = None;
                p.target = None;
                p.last_click_cell = None;
            }
        } else if let Some(did) = p.pickup_target {
            if let Some(goal) = nav.loot.positions.get(&did).copied() {
                let to = goal - p.pos;
                if to.length() <= 110.0 {
                    p.pickup_target = None;
                    p.obj_target = None;
                    p.target = None;
                    p.path.clear();
                    p.path_goal = None;
                    p.last_click_cell = None;
                    if to.length_squared() > 1.0 {
                        p.dir = dir8_from_screen(to.x, to.y * 0.5);
                    }
                    let _ = net.tx.send(format!("pickup {did}"));
                } else if nav.path_grid.map.scene_line_clear(p.pos, goal, Some(&view.obstacles)) {
                    p.path.clear();
                    p.path_goal = None;
                    p.target = None;
                    delta = hud_ui::scene_step(to, cur_speed, dt);
                } else {
                    let goal_cell = pathfind::scene_to_cell(goal);
                    let mut ok = true;
                    if (p.target.is_none() && p.path.is_empty())
                        || (p.last_click_cell != Some(goal_cell) && p.hold_replan_cd <= 0.0)
                    {
                        p.hold_replan_cd = 0.25;
                        p.last_click_cell = Some(goal_cell);
                        p.path_retries = 0;
                        ok = plan_path_to(&mut p, goal, &nav.path_grid, &view, &mut nav.dialog, false);
                        if !ok {
                            p.pickup_target = None;
                            p.obj_target = None;
                            p.last_click_cell = None;
                            nav.dialog.push_msg("Không tìm thấy đường đi tới vật phẩm này.");
                        }
                    }
                    if ok {
                        delta = step_along_target(&mut p, cur_speed, dt);
                    }
                }
            } else {
                p.pickup_target = None;
                p.obj_target = None;
                p.path.clear();
                p.path_goal = None;
                p.target = None;
                p.last_click_cell = None;
            }
        } else if let Some(oid) = p.obj_target {
            if let Some(goal) = nav
                .loot
                .objs
                .iter()
                .find(|o| o.id == oid)
                .map(|o| Vec2::new(o.x as f32, o.y as f32))
            {
                let to = goal - p.pos;
                if to.length() <= mapobj::TRIGGER_DISTANCE {
                    p.obj_target = None;
                    p.target = None;
                    p.path.clear();
                    p.path_goal = None;
                    p.last_click_cell = None;
                    if to.length_squared() > 1.0 {
                        p.dir = dir8_from_screen(to.x, to.y * 0.5);
                    }
                    let _ = net.tx.send(format!("obj {oid}"));
                } else if nav.path_grid.map.scene_line_clear(p.pos, goal, Some(&view.obstacles)) {
                    p.path.clear();
                    p.path_goal = None;
                    p.target = None;
                    delta = hud_ui::scene_step(to, cur_speed, dt);
                } else {
                    let goal_cell = pathfind::scene_to_cell(goal);
                    let mut ok = true;
                    if (p.target.is_none() && p.path.is_empty())
                        || (p.last_click_cell != Some(goal_cell) && p.hold_replan_cd <= 0.0)
                    {
                        p.hold_replan_cd = 0.25;
                        p.last_click_cell = Some(goal_cell);
                        p.path_retries = 0;
                        ok = plan_path_to(&mut p, goal, &nav.path_grid, &view, &mut nav.dialog, false);
                        if !ok {
                            p.obj_target = None;
                            p.last_click_cell = None;
                            nav.dialog.push_msg("Không tìm thấy đường đi tới vật thể này.");
                        }
                    }
                    if ok {
                        delta = step_along_target(&mut p, cur_speed, dt);
                    }
                }
            } else {
                p.obj_target = None;
                p.path.clear();
                p.path_goal = None;
                p.target = None;
                p.last_click_cell = None;
            }
        } else if p.target.is_some() {
            delta = step_along_target(&mut p, cur_speed, dt);
        }

        let prev_pos = p.pos;
        if delta != Vec2::ZERO {
            let pos = p.pos;
            // try the full step, then slide along one axis, otherwise stop
            if view.walkable(pos.x + delta.x, pos.y + delta.y) {
                p.pos += delta;
            } else if view.walkable(pos.x + delta.x, pos.y) {
                p.pos.x += delta.x;
            } else if view.walkable(pos.x, pos.y + delta.y) {
                p.pos.y += delta.y;
            } else if let Some(goal) = p.path_goal {
                let rc = pathfind::scene_to_cell(pos + delta);
                if p.path_retries < 2 {
                    p.path_retries += 1;
                    if rc != pathfind::scene_to_cell(pos) {
                        nav.path_grid.map.blocked_overrides.insert(rc);
                    }
                    plan_path_to(&mut p, goal, &nav.path_grid, &view, &mut nav.dialog, false);
                } else {
                    p.target = None;
                    p.path.clear();
                    p.path_goal = None;
                    p.last_click_cell = None;
                    p.talk_target = None;
                    p.attack_target = None;
                    p.pickup_target = None;
                    p.obj_target = None;
                }
            } else {
                p.target = None;
            }
            p.dir = dir8_from_screen(delta.x, delta.y * 0.5);
        }
        let now_moving = (p.pos - prev_pos).length_squared() > 0.01;
        if now_moving != p.moving {
            p.moving = now_moving;
            p.anim_t = 0.0;
        }
    }
    p.anim_t += dt;

    // Mirror server stamina rate (per 10/18s = 0.556s: run in-combat -3, run in-town/walk +1, stand/sit +2)
    let sp_rate = if p.moving && p.running && stats.fight_state != 0 {
        -5.4
    } else if p.moving {
        1.8
    } else {
        3.6
    };
    stats.sp_smooth = (stats.sp_smooth + sp_rate * dt).clamp(0.0, stats.sp_max as f32);
    if stats.fight_state != 0 && stats.sp_smooth <= 0.0 && p.running {
        p.running = false;
    }

    pt.translation = Vec3::new(p.pos.x, -p.pos.y / 2.0, world::depth(p.pos.y / 2.0) + 0.0001);
    ct.translation.x = p.pos.x;
    ct.translation.y = -p.pos.y / 2.0;

    ui_state.player_coords = (p.pos.x as i32, p.pos.y as i32);
    ui_state.map_name = view
        .dir
        .as_ref()
        .and_then(|d| d.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
}

fn sync_ground_target_marker(
    time: Res<Time>,
    f: Res<Form>,
    player_q: Query<&Player>,
    mut marker_q: Query<(&mut Transform, &mut Visibility), (With<GroundTargetMarker>, Without<Player>)>,
) {
    let Ok((mut tf, mut vis)) = marker_q.single_mut() else { return };
    if !f.in_game {
        *vis = Visibility::Hidden;
        return;
    }
    let Ok(p) = player_q.single() else {
        *vis = Visibility::Hidden;
        return;
    };
    if let Some(goal) = p.path_goal {
        if p.talk_target.is_none()
            && p.attack_target.is_none()
            && p.pickup_target.is_none()
            && p.obj_target.is_none()
            && (goal - p.pos).length() > 14.0
        {
            let pulse = 1.0 + 0.15 * (time.elapsed_secs() * 7.0).sin();
            tf.translation = Vec3::new(goal.x, -goal.y / 2.0, -8.0);
            tf.scale = Vec3::splat(pulse);
            *vis = Visibility::Visible;
            return;
        }
    }
    *vis = Visibility::Hidden;
}

fn apply_spr_frame(
    spr: &jx_spr::Spr,
    path: &str,
    frame_idx: usize,
    local_z: f32,
    cache: &mut AnimCache,
    images: &mut Assets<Image>,
    sprite: &mut Sprite,
    tf: &mut Transform,
    vis: &mut Visibility,
) {
    let (Some(f), Some(img)) = (spr.frame(frame_idx), cache.get_or_insert(images, path, spr, frame_idx)) else {
        *vis = Visibility::Hidden;
        return;
    };
    if sprite.image != img {
        sprite.image = img;
    }
    let (cx, cy) = spr.ref_spot();
    tf.translation = Vec3::new(
        (f.offset_x as i32 - cx) as f32,
        -((f.offset_y as i32 - cy) as f32),
        local_z,
    );
    *vis = Visibility::Inherited;
}

fn animate_player(
    time: Res<Time>,
    f: Res<Form>,
    files: Res<Files>,
    player_res: Res<PlayerRes>,
    stats: Res<hud_ui::PlayerStats>,
    inv: Res<inv_ui::InventoryState>,
    audio: Res<audio::Audio>,
    mut cache: ResMut<AnimCache>,
    mut images: ResMut<Assets<Image>>,
    mut player: Query<&mut Player>,
    mut shadow_q: Query<(&mut Sprite, &mut Transform, &mut Visibility), (With<PlayerShadow>, Without<PlayerPart>)>,
    mut part_q: Query<(&PlayerPart, &mut Sprite, &mut Transform, &mut Visibility), Without<PlayerShadow>>,
) {
    if !f.in_game {
        return;
    }
    let Ok(mut p) = player.single_mut() else { return };
    p.hurt_flash_t = (p.hurt_flash_t - time.delta_secs()).max(0.0);
    if let Some(sfx) = p.pending_oneshot_sfx.take() {
        audio.play_player_oneshot(sfx);
    }
    let hurt_tint = if p.hurt_flash_t > 0.0 {
        Color::srgb(1.0, 0.42, 0.42)
    } else {
        Color::WHITE
    };
    let jump_h = p.jump.as_ref().map(JumpMotion::height).unwrap_or(0.0);
    let action = if p.jump.is_some() {
        PlayerAction::Jump
    } else if p.attack_anim_t > 0.0 {
        p.attack_anim_action.unwrap_or(PlayerAction::Attack)
    } else if p.moving {
        if p.running {
            PlayerAction::Run
        } else {
            PlayerAction::Walk
        }
    } else if p.sitting {
        PlayerAction::Sit
    } else {
        PlayerAction::Stand
    };
    if p.prev_action != Some(action) {
        audio.stop_player_action();
        p.prev_action = Some(action);
    }
    let (base_speed, cur_speed) = match action {
        PlayerAction::Walk => (5.0, stats.walk_speed.max(1) as f32),
        PlayerAction::Run => (10.0, stats.run_speed.max(1) as f32),
        PlayerAction::Stand
        | PlayerAction::Sit
        | PlayerAction::Jump
        | PlayerAction::Attack
        | PlayerAction::Magic
        | PlayerAction::Hurt
        | PlayerAction::Dead => (1.0, 1.0),
    };
    let cycle = (player_res.cycle_secs(action) * base_speed / cur_speed).max(0.1);
    let frac = if let Some(ref jm) = p.jump {
        (jm.elapsed / jm.duration.max(0.01)).clamp(0.0, 0.999)
    } else if p.attack_anim_t > 0.0 {
        (1.0 - p.attack_anim_t / cycle).clamp(0.0, 0.999)
    } else if action == PlayerAction::Sit {
        // KNpc::OnSit holds the final frame once seated
        (p.anim_t / cycle).clamp(0.0, 0.999)
    } else {
        (p.anim_t / cycle).rem_euclid(1.0)
    };
    if p.jump.is_none() && p.moving && matches!(action, PlayerAction::Walk | PlayerAction::Run) && frac < 0.25 {
        audio.play_player_action(action);
    }
    let dir = p.dir;

    let set_part = |path: Option<&str>,
                    local_z: f32,
                    lift_y: f32,
                    cache: &mut AnimCache,
                    images: &mut Assets<Image>,
                    sprite: &mut Sprite,
                    tf: &mut Transform,
                    vis: &mut Visibility| {
        let Some(path) = path else {
            *vis = Visibility::Hidden;
            return;
        };
        let Some(spr) = files.spr(path) else {
            *vis = Visibility::Hidden;
            return;
        };
        let dirs = (spr.directions as usize).max(1);
        let fpd = (spr.frames.len() / dirs).max(1);
        let frame_idx = (dir % dirs) * fpd + (((frac * fpd as f32) as usize) % fpd);
        apply_spr_frame(&spr, path, frame_idx, local_z, cache, images, sprite, tf, vis);
        tf.translation.y += lift_y;
    };

    let appearance = player_res.appearance_from_equipped(
        inv.equipped[0].as_ref().map(|i| (i.particular, i.level)),
        inv.equipped[3].as_ref().map(|i| (i.particular, i.level)),
        inv.equipped[2].as_ref().map(|i| (i.detail, i.particular, i.level)),
    );

    for (mut sp, mut tf, mut vis) in &mut shadow_q {
        set_part(
            player_res.shadow_path_for(stats.sex, action, appearance.weapon),
            -0.00004,
            0.0,
            &mut cache,
            &mut images,
            &mut sp,
            &mut tf,
            &mut vis,
        );
    }
    for (part, mut sp, mut tf, mut vis) in &mut part_q {
        sp.color = hurt_tint;
        let rank = player_res.layer_rank_for(stats.sex, dir, part.0);
        let z = -0.00003 + rank as f32 * 0.000005;
        set_part(
            player_res.part_path_for(stats.sex, action, part.0, appearance),
            z,
            jump_h,
            &mut cache,
            &mut images,
            &mut sp,
            &mut tf,
            &mut vis,
        );
    }
}

/// Tell the server where we are, our movement state (for stamina), and ask nearby NPCs across the full viewport.
fn report(
    time: Res<Time>,
    win: Query<&Window>,
    f: Res<Form>,
    net: Res<Net>,
    mut sync: ResMut<Sync>,
    player: Query<&Player>,
) {
    if !f.in_game {
        return;
    }
    let Ok(p) = player.single() else { return };
    let dt = time.delta_secs();
    sync.since_move += dt;
    sync.since_report += dt;

    let state_changed = p.moving != sync.last_sent_moving
        || p.running != sync.last_sent_running
        || p.sitting != sync.last_sent_sitting;
    let move_interval = if p.moving { 0.15 } else { 0.25 };
    if p.jump.is_none() && (state_changed || sync.since_move >= move_interval) {
        sync.since_move = 0.0;
        sync.last_sent_moving = p.moving;
        sync.last_sent_running = p.running;
        sync.last_sent_sitting = p.sitting;
        let state_str = if p.moving {
            if p.running { "run" } else { "walk" }
        } else if p.sitting {
            "sit"
        } else {
            "stand"
        };
        let _ = net.tx.send(format!("move {} {} {state_str}", p.pos.x as i32, p.pos.y as i32));
    }

    let (win_w, win_h) = win.iter().next().map(|w| (w.width(), w.height())).unwrap_or((W, H));
    let rx = ((win_w * 0.5) as i32 + 320).clamp(800, 4000);
    let ry = (((win_h * 0.5) as i32 + 320) * 2).clamp(1600, 8000);
    let need_npcs = sync.last_npcs_rx != rx
        || sync.last_npcs_ry != ry
        || (p.pos - sync.last_npcs_pos).length() >= 96.0
        || sync.since_report >= 0.10;

    if need_npcs {
        sync.since_report = 0.0;
        sync.last_npcs_rx = rx;
        sync.last_npcs_ry = ry;
        sync.last_npcs_pos = p.pos;
        let _ = net.tx.send(format!("npcs {} {} {rx} {ry}", p.pos.x as i32, p.pos.y as i32));
    }
}

fn npc_anim_for(files: &Files, tables: &npcres::NpcTables, template: usize, action: NpcAction) -> Option<npcres::NpcStandAnim> {
    tables
        .action_anim(template, action)
        .filter(|a| files.spr(&a.path).is_some())
        .or_else(|| tables.stand_anim(template).filter(|a| files.spr(&a.path).is_some()))
}

fn show_npcs(
    mut commands: Commands,
    mut sync: ResMut<Sync>,
    mut registry: ResMut<NpcRegistry>,
    font: Res<CjkFont>,
    files: Res<Files>,
    tables: Res<npcres::NpcTables>,
    audio: Res<audio::Audio>,
    mut ui_state: ResMut<hud_ui::InGameUiState>,
    mut player_q: Query<&mut Player>,
    mut root_q: Query<
        (&mut NpcMark, &mut Transform),
        (Without<NpcAnim>, Without<NpcLabel>, Without<NpcHpBg>, Without<NpcHpFill>, Without<Player>),
    >,
    mut anim_q: Query<
        &mut NpcAnim,
        (Without<NpcMark>, Without<NpcLabel>, Without<NpcHpBg>, Without<NpcHpFill>, Without<Player>),
    >,
    mut label_q: Query<
        (&NpcLabel, &mut Text2d, &mut TextColor),
        (Without<NpcMark>, Without<NpcAnim>, Without<NpcHpBg>, Without<NpcHpFill>, Without<Player>),
    >,
    mut hp_bg_q: Query<
        (&NpcHpBg, &mut Visibility),
        (Without<NpcMark>, Without<NpcAnim>, Without<NpcLabel>, Without<NpcHpFill>, Without<Player>),
    >,
    mut hp_fill_q: Query<
        (&NpcHpFill, &mut Sprite, &mut Visibility),
        (Without<NpcMark>, Without<NpcAnim>, Without<NpcLabel>, Without<NpcHpBg>, Without<Player>),
    >,
) {
    let (hovered_id, targeted_id, player_pos) = match player_q.single() {
        Ok(p) => (p.hovered_npc, p.attack_target.or(p.talk_target), p.pos),
        Err(_) => (None, None, Vec2::ZERO),
    };

    if let Some(list) = sync.fresh.take() {
        let wanted: HashSet<u32> = list.iter().map(|n| n.id).collect();
        registry.active.retain(|id, e| {
            if wanted.contains(id) {
                true
            } else {
                commands.entity(*e).despawn();
                false
            }
        });

        let by_id: HashMap<u32, &NetNpc> = list.iter().map(|n| (n.id, n)).collect();
        let mut moved_dir: HashMap<u32, usize> = HashMap::new();

        for (mut mark, mut tf) in &mut root_q {
            if let Some(n) = by_id.get(&mark.id) {
                let dx = n.x - mark.x;
                let dy = n.y - mark.y;
                if dx != 0 || dy != 0 {
                    moved_dir.insert(n.id, dir8_from_screen(dx as f32, dy as f32 * 0.5));
                }
                mark.x = n.x;
                mark.y = n.y;
                let target = Vec2::new(n.x as f32, n.y as f32);
                if (target - mark.render_pos).length() > 384.0 {
                    mark.render_pos = target;
                    tf.translation = Vec3::new(target.x, -target.y * 0.5, world::depth(target.y * 0.5));
                }
                mark.level = n.level;
                mark.hp = n.hp;
                mark.hp_max = n.hp_max;
                mark.action = n.action;
            }
        }
        for mut anim in &mut anim_q {
            if let Some(n) = by_id.get(&anim.id) {
                anim.cur_frame = n.cur_frame;
                if n.action == NpcAction::Attack {
                    let dx = player_pos.x - n.x as f32;
                    let dy = (player_pos.y - n.y as f32) * 0.5;
                    if dx * dx + dy * dy > 1.0 {
                        anim.facing_dir = Some(dir8_from_screen(dx, dy));
                    }
                } else if let Some(&d) = moved_dir.get(&n.id) {
                    anim.facing_dir = Some(d);
                }
                if anim.action != n.action {
                    anim.action = n.action;
                    anim.anim_t = 0.0;
                    if n.action == NpcAction::Attack {
                        if let Some(res) = tables.res_type(anim.template) {
                            audio.play_npc_action(res, NpcAction::Attack);
                        }
                    }
                    if let Some(a) = npc_anim_for(&files, &tables, anim.template, n.action) {
                        anim.path = a.path;
                        anim.dirs = a.dirs;
                        anim.frame_secs = a.frame_secs;
                    }
                }
            }
        }

        for n in &list {
            if registry.active.contains_key(&n.id) {
                continue;
            }
            let anim = npc_anim_for(&files, &tables, n.template, n.action);
            let label_y = anim
                .as_ref()
                .and_then(|a| {
                    let spr = files.spr(&a.path)?;
                    let (_, cy) = spr.ref_spot();
                    let f0 = spr.frame((n.cur_frame.max(0) as usize) % spr.frames.len().max(1))?;
                    Some(((cy - f0.offset_y as i32) as f32 + 12.0).clamp(55.0, 95.0))
                })
                .unwrap_or(75.0);
            let phase = ((n.x.wrapping_mul(31) ^ n.y.wrapping_mul(17)) as u32 % 100) as f32 * 0.02;
            let label_str = if n.kind == 0 {
                format!("{} Lv.{}", n.name, n.level)
            } else {
                n.name.clone()
            };
            let base_color = if n.kind == 0 {
                Color::srgb(1.0, 0.72, 0.72)
            } else {
                Color::srgb(1.0, 1.0, 0.6)
            };

            let e = commands
                .spawn((
                    Transform::from_xyz(n.x as f32, -(n.y as f32) / 2.0, world::depth(n.y as f32 / 2.0)),
                    Visibility::Visible,
                    NpcMark {
                        id: n.id,
                        template: n.template,
                        kind: n.kind,
                        level: n.level,
                        hp: n.hp,
                        hp_max: n.hp_max,
                        action: n.action,
                        x: n.x,
                        y: n.y,
                        render_pos: Vec2::new(n.x as f32, n.y as f32),
                        name: n.name.clone(),
                    },
                ))
                .with_children(|parent| {
                    if let Some(a) = anim {
                        parent.spawn((
                            Sprite::default(),
                            bevy::sprite::Anchor::TOP_LEFT,
                            Transform::default(),
                            Visibility::Hidden,
                            NpcAnim {
                                id: n.id,
                                template: n.template,
                                action: n.action,
                                path: a.path,
                                cur_frame: n.cur_frame,
                                facing_dir: None,
                                dirs: a.dirs,
                                frame_secs: a.frame_secs,
                                phase,
                                anim_t: 0.0,
                            },
                        ));
                    } else {
                        parent.spawn((
                            Sprite::from_color(Color::srgb(0.95, 0.8, 0.2), Vec2::new(10.0, 20.0)),
                            bevy::sprite::Anchor::BOTTOM_CENTER,
                        ));
                    }
                    if n.kind == 0 {
                        let hp_vis = if n.action != NpcAction::Dead {
                            Visibility::Inherited
                        } else {
                            Visibility::Hidden
                        };
                        let init_ratio = (n.hp as f32 / n.hp_max.max(1) as f32).clamp(0.0, 1.0);
                        parent.spawn((
                            Sprite::from_color(Color::srgba(0.05, 0.05, 0.05, 0.85), Vec2::new(44.0, 5.0)),
                            bevy::sprite::Anchor::CENTER,
                            Transform::from_xyz(0.0, label_y - 11.0, 148.0),
                            hp_vis,
                            NpcHpBg(n.id),
                        ));
                        parent.spawn((
                            Sprite::from_color(
                                Color::srgb(0.88, 0.16, 0.16),
                                Vec2::new((42.0 * init_ratio).max(1.0), 3.0),
                            ),
                            bevy::sprite::Anchor::CENTER_LEFT,
                            Transform::from_xyz(-21.0, label_y - 11.0, 149.0),
                            if n.action != NpcAction::Dead && n.hp > 0 {
                                Visibility::Inherited
                            } else {
                                Visibility::Hidden
                            },
                            NpcHpFill { id: n.id, max_w: 42.0 },
                        ));
                    }
                    parent.spawn((
                        Text2d::new(label_str),
                        TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                        TextFont { font: font.0.clone().into(), font_size: FontSize::Px(13.0), ..default() },
                        TextColor(base_color),
                        Transform::from_xyz(0.0, label_y, 150.0),
                        NpcLabel { id: n.id },
                    ));
                })
                .id();
            registry.active.insert(n.id, e);
        }
    }

    let state_by_id: HashMap<u32, (i32, i32, NpcAction, i16, i32, i32, usize)> = root_q
        .iter()
        .map(|(m, _)| (m.id, (m.hp, m.hp_max, m.action, m.kind, m.render_pos.x as i32, m.render_pos.y as i32, m.template)))
        .collect();

    ui_state.target = targeted_id.or(hovered_id).and_then(|tid| {
        root_q
            .iter()
            .find(|(m, _)| m.id == tid && m.kind == 0 && m.action != NpcAction::Dead)
            .map(|(m, _)| hud_ui::TargetInfo {
                name: m.name.clone(),
                level: m.level,
                hp: m.hp,
                hp_max: m.hp_max,
            })
    });

    for (lbl, _t, mut color) in &mut label_q {
        let Some(&(_, _, action, kind, _, _, _)) = state_by_id.get(&lbl.id) else { continue };
        color.0 = if action == NpcAction::Dead {
            Color::srgba(0.65, 0.65, 0.65, 0.7)
        } else if targeted_id == Some(lbl.id) || hovered_id == Some(lbl.id) {
            if kind == 0 {
                Color::srgb(1.0, 0.35, 0.25)
            } else {
                Color::srgb(0.55, 1.0, 0.55)
            }
        } else if kind == 0 {
            Color::srgb(1.0, 0.72, 0.72)
        } else {
            Color::srgb(1.0, 1.0, 0.6)
        };
    }

    for (bg, mut vis) in &mut hp_bg_q {
        if let Some(&(_, _, action, _, _, _, _)) = state_by_id.get(&bg.0) {
            let show = action != NpcAction::Dead;
            *vis = if show { Visibility::Inherited } else { Visibility::Hidden };
        }
    }
    for (fill, mut sp, mut vis) in &mut hp_fill_q {
        if let Some(&(hp, hp_max, action, _, _, _, _)) = state_by_id.get(&fill.id) {
            let show = action != NpcAction::Dead;
            *vis = if show && hp > 0 { Visibility::Inherited } else { Visibility::Hidden };
            let ratio = (hp as f32 / hp_max.max(1) as f32).clamp(0.0, 1.0);
            sp.custom_size = Some(Vec2::new((fill.max_w * ratio).max(1.0), 3.0));
        }
    }

    let mut spawn_float = |wx: f32, wy: f32, msg: String, color: Color| {
        commands.spawn((
            Text2d::new(msg),
            TextLayout { linebreak: LineBreak::NoWrap, ..default() },
            TextFont { font: font.0.clone().into(), font_size: FontSize::Px(15.0), ..default() },
            TextColor(color),
            Transform::from_xyz(wx, wy, 210.0),
            FloatingText { ttl: 1.1, max_ttl: 1.1 },
        ));
    };

    for ev in sync.combat_events.drain(..) {
        match ev {
            CombatEvent::Hit { id, dmg } => {
                if let Some(&(_, _, _, _, nx, ny, tpl)) = state_by_id.get(&id) {
                    if let Some(res) = tables.res_type(tpl) {
                        audio.play_npc_action(res, NpcAction::Hurt);
                    }
                    spawn_float(nx as f32, -(ny as f32) * 0.5 + 65.0, format!("-{dmg}"), Color::srgb(1.0, 0.92, 0.25));
                }
            }
            CombatEvent::Miss { id } => {
                if let Some(&(_, _, _, _, nx, ny, _)) = state_by_id.get(&id) {
                    spawn_float(nx as f32, -(ny as f32) * 0.5 + 65.0, "MISS".into(), Color::srgb(0.85, 0.85, 0.85));
                }
            }
            CombatEvent::Kill { id, exp, levels } => {
                if let Some(&(_, _, _, _, nx, ny, tpl)) = state_by_id.get(&id) {
                    if let Some(res) = tables.res_type(tpl) {
                        audio.play_npc_action(res, NpcAction::Dead);
                    }
                    if exp > 0 {
                        spawn_float(nx as f32, -(ny as f32) * 0.5 + 84.0, format!("+{exp} EXP"), Color::srgb(0.45, 1.0, 0.45));
                    }
                }
                if levels > 0 {
                    spawn_float(player_pos.x, -player_pos.y * 0.5 + 100.0, "LEVEL UP!".into(), Color::srgb(1.0, 0.88, 0.2));
                }
            }
            CombatEvent::PlayerHit { npc_id, dmg } => {
                if let Ok(mut p) = player_q.single_mut() {
                    p.hurt_flash_t = 0.22;
                    p.sitting = false;
                }
                audio.play_player_oneshot(PlayerAction::Hurt);
                if let Some(&(_, _, _, _, _, _, tpl)) = state_by_id.get(&npc_id) {
                    if let Some(res) = tables.res_type(tpl) {
                        audio.play_npc_action(res, NpcAction::Attack);
                    }
                }
                spawn_float(player_pos.x, -player_pos.y * 0.5 + 80.0, format!("-{dmg}"), Color::srgb(1.0, 0.25, 0.25));
            }
            CombatEvent::PlayerMiss { npc_id } => {
                if let Some(&(_, _, _, _, _, _, tpl)) = state_by_id.get(&npc_id) {
                    if let Some(res) = tables.res_type(tpl) {
                        audio.play_npc_action(res, NpcAction::Attack);
                    }
                }
                spawn_float(player_pos.x, -player_pos.y * 0.5 + 80.0, "MISS".into(), Color::srgb(0.75, 0.85, 0.95));
            }
        }
    }
}

fn interpolate_npcs(time: Res<Time>, mut q: Query<(&mut NpcMark, &mut Transform)>) {
    let dt = time.delta_secs().min(0.05);
    let alpha = 1.0 - (-14.0 * dt).exp();
    for (mut mark, mut tf) in &mut q {
        let target = Vec2::new(mark.x as f32, mark.y as f32);
        let delta = target - mark.render_pos;
        if delta.length_squared() < 0.25 {
            mark.render_pos = target;
        } else {
            mark.render_pos += delta * alpha;
        }
        tf.translation = Vec3::new(
            mark.render_pos.x,
            -mark.render_pos.y * 0.5,
            world::depth(mark.render_pos.y * 0.5),
        );
    }
}

fn drop_label_color(hovered: bool, is_money: bool, quality: u8) -> Color {
    if hovered {
        Color::srgb(1.0, 1.0, 0.35)
    } else if is_money {
        Color::srgb(1.0, 0.84, 0.25)
    } else if quality > 0 {
        Color::srgb(0.45, 0.82, 1.0)
    } else {
        Color::srgb(0.95, 0.95, 0.95)
    }
}

fn sync_ground_drops(
    mut commands: Commands,
    mut loot: ResMut<GroundLoot>,
    obj_cat: Res<ObjCatalog>,
    files: Res<Files>,
    font: Res<CjkFont>,
    mut cache: ResMut<AnimCache>,
    mut images: ResMut<Assets<Image>>,
    mut label_q: Query<(&GroundDropLabel, &mut TextColor)>,
) {
    if let Some(list) = loot.fresh.take() {
        let wanted: HashSet<u32> = list.iter().map(|d| d.id).collect();
        loot.active.retain(|id, e| {
            if wanted.contains(id) {
                true
            } else {
                commands.entity(*e).despawn();
                false
            }
        });
        loot.positions.clear();
        for d in &list {
            loot.positions.insert(d.id, Vec2::new(d.x as f32, d.y as f32));
        }

        for d in &list {
            if loot.active.contains_key(&d.id) {
                continue;
            }
            let img_opt = obj_cat
                .images
                .get(&d.obj_idx)
                .and_then(|p| files.spr(p).and_then(|spr| cache.get_or_insert(&mut images, p, &spr, 0)));
            let base_color = drop_label_color(loot.hovered_drop == Some(d.id), d.is_money, d.quality);
            let e = commands
                .spawn((
                    Transform::from_xyz(
                        d.x as f32,
                        -(d.y as f32) * 0.5,
                        world::depth(d.y as f32 * 0.5) - 0.0002,
                    ),
                    Visibility::Visible,
                    GroundDropRoot,
                ))
                .with_children(|parent| {
                    if let Some(img) = img_opt {
                        parent.spawn((
                            Sprite::from_image(img),
                            bevy::sprite::Anchor::CENTER,
                            Transform::from_xyz(0.0, 6.0, 0.0),
                        ));
                    } else {
                        parent.spawn((
                            Sprite::from_color(base_color, Vec2::new(12.0, 12.0)),
                            bevy::sprite::Anchor::CENTER,
                            Transform::from_xyz(0.0, 6.0, 0.0)
                                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
                        ));
                    }
                    parent.spawn((
                        Text2d::new(d.name.clone()),
                        TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                        TextFont { font: font.0.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                        TextColor(base_color),
                        Transform::from_xyz(0.0, 24.0, 145.0),
                        GroundDropLabel {
                            id: d.id,
                            is_money: d.is_money,
                            quality: d.quality,
                        },
                    ));
                })
                .id();
            loot.active.insert(d.id, e);
        }
    }

    for (lbl, mut color) in &mut label_q {
        color.0 = drop_label_color(loot.hovered_drop == Some(lbl.id), lbl.is_money, lbl.quality);
    }
}

fn sync_map_objs(
    mut commands: Commands,
    mut loot: ResMut<GroundLoot>,
    obj_cat: Res<ObjCatalog>,
    files: Res<Files>,
    font: Res<CjkFont>,
    mut cache: ResMut<AnimCache>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(list) = loot.obj_fresh.take() else { return };
    let wanted: HashSet<u32> = list.iter().map(|o| o.id).collect();
    loot.obj_active.retain(|id, e| {
        if wanted.contains(id) {
            true
        } else {
            commands.entity(*e).despawn();
            false
        }
    });
    for o in &list {
        if loot.obj_active.contains_key(&o.id) {
            continue;
        }
        let img_opt = obj_cat
            .images
            .get(&o.template)
            .and_then(|p| files.spr(p).and_then(|spr| cache.get_or_insert(&mut images, p, &spr, 0)));
        let e = commands
            .spawn((
                Transform::from_xyz(o.x as f32, -(o.y as f32) * 0.5, world::depth(o.y as f32 * 0.5) - 0.0002),
                Visibility::Visible,
            ))
            .with_children(|parent| {
                if let Some(img) = img_opt {
                    parent.spawn((
                        Sprite::from_image(img),
                        bevy::sprite::Anchor::BOTTOM_CENTER,
                        Transform::from_xyz(0.0, 0.0, 0.0),
                    ));
                }
                parent.spawn((
                    Text2d::new(o.name.clone()),
                    TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                    TextFont { font: font.0.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                    TextColor(Color::srgb(0.75, 0.95, 0.75)),
                    Transform::from_xyz(0.0, 30.0, 145.0),
                ));
            })
            .id();
        loot.obj_active.insert(o.id, e);
    }
    loot.objs = list;
}

fn sync_player_hp_bar(
    f: Res<Form>,
    stats: Res<hud_ui::PlayerStats>,
    player_res: Res<PlayerRes>,
    player_q: Query<&Player>,
    mut bg_q: Query<&mut Transform, (With<PlayerHpBg>, Without<PlayerHpFill>, Without<PlayerNameTag>)>,
    mut fill_q: Query<(&PlayerHpFill, &mut Sprite, &mut Transform, &mut Visibility), (Without<PlayerHpBg>, Without<PlayerNameTag>)>,
    mut name_q: Query<&mut Transform, (With<PlayerNameTag>, Without<PlayerHpBg>, Without<PlayerHpFill>)>,
) {
    if !f.in_game {
        return;
    }
    let (sit_drop, jump_h) = player_q
        .single()
        .map(|p| {
            let sit = if p.sitting && !p.moving && p.attack_anim_t <= 0.0 && p.jump.is_none() {
                let frac = (p.anim_t / player_res.cycle_secs(PlayerAction::Sit).max(0.1)).clamp(0.0, 1.0);
                if frac >= 0.8 { 26.0 } else { 0.0 }
            } else {
                0.0
            };
            let jh = p.jump.as_ref().map(JumpMotion::height).unwrap_or(0.0);
            (sit, jh)
        })
        .unwrap_or((0.0, 0.0));
    let hp_y = 71.0 - sit_drop + jump_h;
    let name_y = 82.0 - sit_drop + jump_h;
    for mut tf in &mut bg_q {
        tf.translation.y = hp_y;
    }
    for mut tf in &mut name_q {
        tf.translation.y = name_y;
    }
    let ratio = (stats.hp as f32 / stats.hp_max.max(1) as f32).clamp(0.0, 1.0);
    let color = if ratio > 0.5 {
        Color::srgb(0.22, 0.84, 0.34)
    } else if ratio > 0.25 {
        Color::srgb(0.92, 0.68, 0.18)
    } else {
        Color::srgb(0.90, 0.20, 0.20)
    };
    for (fill, mut sp, mut tf, mut vis) in &mut fill_q {
        tf.translation.y = hp_y;
        *vis = if stats.hp > 0 { Visibility::Inherited } else { Visibility::Hidden };
        sp.custom_size = Some(Vec2::new((fill.max_w * ratio).max(1.0), 3.0));
        sp.color = color;
    }
}

fn animate_npcs(
    time: Res<Time>,
    files: Res<Files>,
    mut cache: ResMut<AnimCache>,
    mut images: ResMut<Assets<Image>>,
    mut q: Query<(&mut NpcAnim, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let dt = time.delta_secs();
    for (mut anim, mut sp, mut tf, mut vis) in &mut q {
        anim.anim_t += dt;
        let Some(spr) = files.spr(&anim.path) else { continue };
        let dirs = anim.dirs.max(spr.directions as usize).max(1);
        let fpd = (spr.frames.len() / dirs).max(1);
        let dir = if let Some(d) = anim.facing_dir {
            d % dirs
        } else if anim.cur_frame >= 0 {
            (anim.cur_frame as usize / fpd) % dirs
        } else {
            0
        };
        let local_frame = if anim.action == NpcAction::Dead {
            ((anim.anim_t / anim.frame_secs) as usize).min(fpd - 1)
        } else {
            (((anim.anim_t + anim.phase) / anim.frame_secs) as usize) % fpd
        };
        let frame_idx = dir * fpd + local_frame;
        apply_spr_frame(&spr, &anim.path, frame_idx, 0.0, &mut cache, &mut images, &mut sp, &mut tf, &mut vis);
    }
}

fn animate_floating_text(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut FloatingText, &mut Transform, &mut TextColor)>,
) {
    let dt = time.delta_secs();
    for (e, mut ft, mut tf, mut color) in &mut q {
        ft.ttl -= dt;
        if ft.ttl <= 0.0 {
            commands.entity(e).despawn();
        } else {
            tf.translation.y += 28.0 * dt;
            let a = (ft.ttl / ft.max_ttl).clamp(0.0, 1.0);
            color.0 = color.0.with_alpha(a);
        }
    }
}

fn panel_driver(
    mut f: ResMut<Form>,
    net: Res<Net>,
    mut cached: Local<Option<Option<PanelAction>>>,
) {
    if cached.is_none() {
        let raw = std::env::var("JX_PANEL_ACTION").ok();
        let parsed = raw.as_deref().and_then(parse_panel_action);
        if raw.is_some() && parsed.is_none() {
            warn!("JX_PANEL_ACTION is set but could not be parsed; panel driver disabled");
        } else if parsed.is_some()
            && std::env::var("JX_AUTOPANEL").is_err()
            && std::env::var("JX_AUTOLOGIN").is_err()
        {
            warn!("JX_PANEL_ACTION requires JX_AUTOPANEL to log in");
        }
        *cached = Some(parsed);
    }
    let Some(action) = cached.as_ref().unwrap().clone() else {
        return;
    };
    if f.panel_driver_done
        || f.in_game
        || f.auth.phase != Phase::CharSelect
        || !f.auth.list_loaded
    {
        return;
    }
    match action {
        PanelAction::Select(token) => {
            let found = token
                .parse::<i64>()
                .ok()
                .and_then(|id| f.auth.chars.iter().any(|c| c.id == id).then_some(id))
                .or_else(|| {
                    f.auth
                        .chars
                        .iter()
                        .find(|c| c.name == token)
                        .map(|c| c.id)
                });
            match found {
                Some(id) => {
                    if net.tx.send(format!("selectchar {id}")).is_ok() {
                        f.auth.phase = Phase::Selecting;
                    }
                }
                None => {
                    f.status = auth_error_text("fail no_character").unwrap_or_default();
                }
            }
            f.panel_driver_done = true;
        }
        PanelAction::Create { name, series, sex } => {
            f.auth.creating = true;
            f.auth.new_char_name = name;
            f.auth.create_series = series;
            f.auth.create_sex = sex;
            submit_create(&mut f, &net);
            if !f.auth.creating_inflight {
                warn!("JX_PANEL_ACTION create was not sent: {}", f.auth.status);
            }
            f.panel_driver_done = true;
        }
        PanelAction::OpenCreate { sex } => {
            f.auth.creating = true;
            f.auth.create_sex = sex;
            f.panel_driver_done = true;
        }
        PanelAction::Logout => {
            match net.tx.send("logout".to_string()) {
                Ok(()) => f.panel_logout_sent = true,
                Err(e) => warn!("JX_PANEL_ACTION logout send failed: {e}"),
            }
            f.panel_driver_done = true;
        }
    }
}

fn autologin(mut f: ResMut<Form>, net: Res<Net>) {
    f.frame += 1;
    if f.frame == 30 {
        if let Some((a, p)) = f.auto.take() {
            f.account = a;
            f.password = p;
            f.auth.auto_direct = true;
            submit(&mut f, &net);
        } else if let Ok(v) = std::env::var("JX_AUTOPANEL") {
            if let Some((a, p)) = v.split_once(':') {
                f.account = a.to_string();
                f.password = p.to_string();
                f.auth.auto_direct = false;
                submit(&mut f, &net);
            }
        }
    }
}

fn shot(
    mut commands: Commands,
    mut f: ResMut<Form>,
    view: Res<world::MapView>,
    registry: Res<NpcRegistry>,
    stats: Res<hud_ui::PlayerStats>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(path) = std::env::var("JX_SHOT") else { return };
    let in_game_ready = f.in_game
        && view.loaded.len() >= 9
        && !registry.active.is_empty()
        && stats.synced
        && !stats.skills.is_empty();
    let ready = if std::env::var("JX_AUTOLOGIN").is_ok() {
        in_game_ready
    } else if let Some(action) = std::env::var("JX_PANEL_ACTION")
        .ok()
        .and_then(|v| parse_panel_action(&v))
    {
        match action {
            PanelAction::Select(_) | PanelAction::Create { .. } => in_game_ready,
            PanelAction::OpenCreate { .. } => {
                f.panel_driver_done && f.auth.creating && f.auth.phase == Phase::CharSelect
            }
            PanelAction::Logout => f.panel_logout_sent && f.auth.phase == Phase::Login,
        }
    } else if std::env::var("JX_AUTOPANEL").is_ok() {
        f.auth.phase == Phase::CharSelect && f.auth.list_loaded
    } else {
        f.frame > 60
    };
    if f.shot_at.is_none() && ready {
        f.shot_at = Some(f.frame + 20);
    }
    if !f.shot_taken && f.shot_at.is_some_and(|s| f.frame >= s) {
        f.shot_taken = true;
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }
    if f.shot_at.is_some_and(|s| f.frame > s + 30) {
        exit.write(AppExit::Success);
    }
    if f.frame > 1500 {
        exit.write(AppExit::Success);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flow_in_char_select() -> AuthFlow {
        let mut flow = AuthFlow::new();
        assert_eq!(flow.on_reply("ok"), vec!["listchars".to_string()]);
        flow
    }

    #[test]
    fn register_ok_clears_mode() {
        let mut flow = AuthFlow::new();
        flow.register_mode = true;
        assert!(flow.on_reply("ok register").is_empty());
        assert!(!flow.register_mode);
        assert_eq!(flow.phase, Phase::Login);
    }

    #[test]
    fn register_fail_exists_status() {
        let mut flow = AuthFlow::new();
        flow.register_mode = true;
        assert!(flow.on_reply("fail exists").is_empty());
        assert!(flow.status.contains("đã tồn tại"), "{}", flow.status);
        assert!(flow.register_mode);
        assert_eq!(flow.phase, Phase::Login);
    }

    #[test]
    fn login_ok_requests_listchars() {
        let mut flow = AuthFlow::new();
        assert_eq!(flow.on_reply("ok"), vec!["listchars".to_string()]);
        assert_eq!(flow.phase, Phase::CharSelect);
        assert!(flow.pending_chars.is_empty());
        assert!(!flow.creating);
        assert!(flow.status.is_empty());
    }

    #[test]
    fn login_fail_password_and_no_account_status() {
        let mut flow = AuthFlow::new();
        flow.auto_direct = true;
        assert!(flow.on_reply("fail password").is_empty());
        assert_eq!(flow.status, "Sai mật khẩu.");
        assert_eq!(flow.phase, Phase::Login);
        assert!(flow.auto_direct);
        assert!(flow.on_reply("fail no_account").is_empty());
        assert_eq!(flow.status, "Tài khoản chưa tồn tại — hãy đăng ký trước.");
        assert_eq!(flow.phase, Phase::Login);
        assert!(flow.auto_direct);
    }

    #[test]
    fn listchars_loads_two_chars_and_parse_char_line() {
        let mut flow = flow_in_char_select();
        assert!(flow.on_reply("char 3 Hero 7 53 50432 100864").is_empty());
        assert!(flow.on_reply("char 9 Second 2 52 111 222").is_empty());
        assert!(flow.on_reply("ok listchars 2").is_empty());
        assert_eq!(flow.chars.len(), 2);
        assert_eq!(flow.chars[0].id, 3);
        assert_eq!(flow.chars[0].name, "Hero");
        assert_eq!(flow.chars[1].id, 9);
        assert_eq!(flow.chars[1].name, "Second");
        assert!(!flow.creating);

        assert_eq!(
            parse_char_line("char 3 Hero 7 53 50432 100864"),
            Some(CharEntry {
                id: 3,
                name: "Hero".to_string(),
                level: 7,
                world: 53,
                x: 50432,
                y: 100864,
                series: 1,
                sex: 0,
            })
        );
        assert_eq!(
            parse_char_line("char 3 Hero 7 53 50432 100864 2 1"),
            Some(CharEntry {
                id: 3,
                name: "Hero".to_string(),
                level: 7,
                world: 53,
                x: 50432,
                y: 100864,
                series: 2,
                sex: 1,
            })
        );
        assert_eq!(parse_char_line("char 3 Hero 7 53 50432 100864 2 1 extra"), None);
        assert_eq!(parse_char_line("char 3 Hero 7 53 50432 100864 x 1"), None);
        assert_eq!(parse_char_line("char 3 Hero 7 53 50432"), None);
        assert_eq!(parse_char_line("char 3 Hero 7 53 50432 100864 extra"), None);
        assert_eq!(parse_char_line("ok Hero 7 53 50432 100864"), None);
        assert_eq!(parse_char_line("char x Hero 7 53 50432 100864"), None);
    }

    #[test]
    fn listchars_empty_sets_creating() {
        let mut flow = flow_in_char_select();
        assert!(flow.on_reply("ok listchars 0").is_empty());
        assert!(flow.chars.is_empty());
        assert!(flow.creating);
    }

    #[test]
    fn createchar_ok_selects_and_name_taken_keeps_creating() {
        let mut flow = flow_in_char_select();
        assert!(flow.on_reply("ok listchars 0").is_empty());
        assert!(flow.creating);
        assert!(flow.on_reply("fail name_taken").is_empty());
        assert!(flow.creating);
        assert_eq!(flow.status, "Tên nhân vật đã có người dùng — hãy chọn tên khác.");
        assert!(flow.on_reply("char 7 Hero 1 53 50432 100864").is_empty());
        assert_eq!(
            flow.on_reply("ok createchar 7"),
            vec!["selectchar 7".to_string()]
        );
        assert!(flow.chars.iter().any(|c| c.id == 7));
        assert_eq!(flow.phase, Phase::Selecting);
    }

    #[test]
    fn selectchar_ok_sets_entered() {
        let mut flow = flow_in_char_select();
        flow.on_reply("char 3 Hero 7 53 50432 100864");
        flow.on_reply("ok listchars 1");
        flow.phase = Phase::Selecting;
        assert!(flow.on_reply("ok Hero 53 50432 100864").is_empty());
        assert_eq!(
            flow.entered,
            Some(("Hero".to_string(), 53, 50432, 100864))
        );
    }

    #[test]
    fn delchar_reply_replaces_list_and_opens_create_when_empty() {
        let mut flow = flow_in_char_select();
        flow.on_reply("char 3 Hero 7 53 50432 100864");
        flow.on_reply("char 4 Other 2 53 50432 100864");
        flow.on_reply("ok listchars 2");
        assert_eq!(flow.chars.len(), 2);
        flow.on_reply("char 4 Other 2 53 50432 100864");
        assert!(flow.on_reply("ok delchar 3").is_empty());
        assert_eq!(flow.chars.len(), 1);
        assert_eq!(flow.chars[0].name, "Other");
        assert!(!flow.creating);
        assert!(flow.status.contains("Đã xóa"));
        flow.on_reply("ok delchar 4");
        assert!(flow.chars.is_empty());
        assert!(flow.creating);
    }

    #[test]
    fn selecting_fail_no_character_requests_listchars() {
        let mut flow = flow_in_char_select();
        flow.on_reply("char 3 Hero 7 53 50432 100864");
        flow.on_reply("ok listchars 1");
        flow.phase = Phase::Selecting;
        assert_eq!(flow.on_reply("fail no_character"), vec!["listchars".to_string()]);
        assert_eq!(flow.phase, Phase::CharSelect);
        assert!(!flow.list_loaded);
        assert!(flow.pending_chars.is_empty());
        assert!(!flow.creating);
        assert!(flow.status.contains("không còn tồn tại"), "{}", flow.status);
    }

    #[test]
    fn autologin_direct_selects_first_char() {
        let mut flow = AuthFlow::new();
        flow.auto_direct = true;
        assert_eq!(flow.on_reply("ok"), vec!["listchars".to_string()]);
        assert!(flow.on_reply("char 5 First 1 53 10 20").is_empty());
        assert!(flow.on_reply("char 6 Second 1 53 30 40").is_empty());
        assert_eq!(
            flow.on_reply("ok listchars 2"),
            vec!["selectchar 5".to_string()]
        );
        assert_eq!(flow.phase, Phase::Selecting);
    }

    #[test]
    fn ok_logout_returns_to_login() {
        let mut flow = flow_in_char_select();
        flow.on_reply("char 3 Hero 7 53 50432 100864");
        flow.on_reply("ok listchars 1");
        flow.new_char_name = "NewHero".to_string();
        flow.create_series = 3;
        flow.create_sex = 1;
        assert!(flow.on_reply("ok logout").is_empty());
        assert_eq!(flow.create_series, 1);
        assert_eq!(flow.create_sex, 0);
        assert_eq!(flow.phase, Phase::Login);
        assert!(flow.chars.is_empty());
        assert!(flow.pending_chars.is_empty());
        assert!(flow.new_char_name.is_empty());
        assert!(!flow.creating);
        assert!(!flow.register_mode);
        assert!(flow.status.is_empty());
        assert!(flow.logged_out);
    }

    #[test]
    fn logout_race_selecting_then_stale_ok_does_not_enter() {
        let mut flow = flow_in_char_select();
        flow.on_reply("char 3 Hero 7 53 50432 100864");
        flow.on_reply("ok listchars 1");
        flow.phase = Phase::Selecting;
        assert!(flow.on_reply("ok logout").is_empty());
        assert_eq!(flow.phase, Phase::Login);
        assert!(flow.entered.is_none());
        assert!(flow.logged_out);
        assert!(flow.on_reply("ok Hero 53 50432 100864").is_empty());
        assert!(flow.entered.is_none());
        assert_eq!(flow.phase, Phase::Login);
    }

    #[test]
    fn fail_login_first_resets_to_login() {
        let mut flow = flow_in_char_select();
        flow.on_reply("char 3 Hero 7 53 50432 100864");
        flow.on_reply("ok listchars 1");
        flow.phase = Phase::Selecting;
        flow.entered = Some(("Hero".to_string(), 53, 50432, 100864));
        assert!(flow.on_reply("fail login first").is_empty());
        assert_eq!(flow.phase, Phase::Login);
        assert!(flow.chars.is_empty());
        assert!(flow.pending_chars.is_empty());
        assert!(!flow.creating);
        assert!(flow.entered.is_none());
        assert_eq!(flow.status, "Phiên đăng nhập đã hết — hãy đăng nhập lại.");
    }

    #[test]
    fn route_stale_ok_at_login_does_not_enter_game() {
        let mut flow = AuthFlow::new();
        let route = apply_auth_reply(&mut flow, "ok Hero 53 50432 100864");
        assert_eq!(route, Route::AuthHandled(Vec::new()));
        assert!(flow.entered.is_none());
        assert_eq!(flow.phase, Phase::Login);
    }

    #[test]
    fn route_selecting_ok_enters_game() {
        let mut flow = flow_in_char_select();
        flow.on_reply("char 3 Hero 7 53 50432 100864");
        flow.on_reply("ok listchars 1");
        flow.phase = Phase::Selecting;
        let route = apply_auth_reply(&mut flow, "ok Hero 53 50432 100864");
        assert_eq!(
            route,
            Route::EnterGame("Hero".to_string(), 53, 50432, 100864)
        );
        assert!(flow.entered.is_none());
    }

    #[test]
    fn route_synthetic_fails_auth_handled_with_raw_status() {
        let mut flow = flow_in_char_select();
        flow.on_reply("char 3 Hero 7 53 50432 100864");
        flow.on_reply("ok listchars 1");
        flow.phase = Phase::Selecting;
        flow.pending_chars.push(CharEntry {
            id: 99,
            name: "Partial".to_string(),
            level: 1,
            world: 53,
            x: 1,
            y: 2,
            series: 1,
            sex: 0,
        });
        flow.creating_inflight = true;
        assert_eq!(
            apply_auth_reply(&mut flow, "fail connect Connection refused"),
            Route::AuthHandled(Vec::new())
        );
        assert_eq!(flow.status, "fail connect Connection refused");
        assert_eq!(flow.phase, Phase::CharSelect);
        assert!(flow.pending_chars.is_empty());
        assert!(!flow.creating_inflight);
        assert_eq!(
            apply_auth_reply(&mut flow, "fail no reply"),
            Route::AuthHandled(Vec::new())
        );
        assert_eq!(flow.status, "fail no reply");
        assert_eq!(
            apply_auth_reply(&mut flow, "fail connection lost"),
            Route::AuthHandled(Vec::new())
        );
        assert_eq!(flow.status, "fail connection lost");
    }

    #[test]
    fn route_login_ok_requests_listchars() {
        let mut flow = AuthFlow::new();
        let route = apply_auth_reply(&mut flow, "ok");
        assert_eq!(route, Route::AuthHandled(vec!["listchars".to_string()]));
        assert_eq!(flow.phase, Phase::CharSelect);
    }

    #[test]
    fn submit_create_inflight_blocks_duplicate() {
        let mut flow = flow_in_char_select();
        flow.on_reply("ok listchars 0");
        assert!(flow.creating);
        flow.new_char_name = "Hero".to_string();
        assert_eq!(
            flow.on_submit_create(),
            Some("createchar Hero 1 0".to_string())
        );
        assert!(flow.creating_inflight);
        assert_eq!(flow.on_submit_create(), None);
        assert!(flow.on_reply("char 7 Hero 1 53 50432 100864").is_empty());
        assert_eq!(
            flow.on_reply("ok createchar 7"),
            vec!["selectchar 7".to_string()]
        );
        assert!(!flow.creating_inflight);

        let mut flow2 = flow_in_char_select();
        flow2.on_reply("ok listchars 0");
        flow2.new_char_name = "Hero".to_string();
        flow2.create_series = 2;
        flow2.create_sex = 1;
        assert_eq!(
            flow2.on_submit_create(),
            Some("createchar Hero 2 1".to_string())
        );
        assert!(flow2.on_reply("fail name_taken").is_empty());
        assert!(!flow2.creating_inflight);
        assert!(flow2.creating);
    }

    #[test]
    fn submit_blocked_outside_login_phase() {
        let (tx, rx) = std::sync::mpsc::channel::<String>();
        let net = Net {
            addr: String::new(),
            tx,
            rx: Mutex::new(rx),
        };
        let mut form = Form::default();
        form.account = "acct".to_string();
        form.password = "pw".to_string();
        form.auth.phase = Phase::CharSelect;
        submit(&mut form, &net);
        assert!(net.rx.lock().unwrap().try_recv().is_err());
        assert!(form.status.is_empty());
        form.auth.phase = Phase::Login;
        submit(&mut form, &net);
        assert_eq!(
            net.rx.lock().unwrap().try_recv().ok(),
            Some("login acct pw".to_string())
        );
    }

    #[test]
    fn synthetic_fail_clears_creating_inflight_in_char_select() {
        let mut flow = flow_in_char_select();
        flow.on_reply("ok listchars 0");
        flow.new_char_name = "Hero".to_string();
        assert!(flow.on_submit_create().is_some());
        assert!(flow.creating_inflight);
        assert!(flow.on_reply("fail no reply").is_empty());
        assert!(!flow.creating_inflight);
        assert_eq!(flow.status, "fail no reply");
    }

    #[test]
    fn synthetic_fail_in_selecting_returns_to_char_select() {
        let mut flow = flow_in_char_select();
        flow.on_reply("char 3 Hero 7 53 50432 100864");
        flow.on_reply("ok listchars 1");
        flow.phase = Phase::Selecting;
        flow.pending_chars.push(CharEntry {
            id: 99,
            name: "Partial".to_string(),
            level: 1,
            world: 53,
            x: 1,
            y: 2,
            series: 1,
            sex: 0,
        });
        flow.creating_inflight = true;
        assert!(flow.on_reply("fail connection lost").is_empty());
        assert_eq!(flow.phase, Phase::CharSelect);
        assert!(flow.pending_chars.is_empty());
        assert!(!flow.creating_inflight);
        assert_eq!(flow.status, "fail connection lost");
    }

    #[test]
    fn retry_listchars_resets_pending_and_phase() {
        let mut flow = flow_in_char_select();
        flow.on_reply("char 3 Hero 7 53 50432 100864");
        flow.on_reply("ok listchars 1");
        flow.phase = Phase::Selecting;
        flow.pending_chars.push(CharEntry {
            id: 99,
            name: "Partial".to_string(),
            level: 1,
            world: 53,
            x: 1,
            y: 2,
            series: 1,
            sex: 0,
        });
        flow.creating_inflight = true;
        assert_eq!(flow.retry_listchars(), "listchars");
        assert!(flow.pending_chars.is_empty());
        assert_eq!(flow.phase, Phase::CharSelect);
        assert!(!flow.list_loaded);
        assert!(!flow.creating_inflight);
        assert!(!flow.creating);
    }

    #[test]
    fn reset_after_logout_clears_in_game_form_state() {
        let mut form = Form::default();
        form.in_game = true;
        form.started = true;
        form.role = "Hero".to_string();
        form.password = "pw".to_string();
        form.auth.phase = Phase::Selecting;
        form.auth.entered = Some(("Hero".to_string(), 53, 50432, 100864));
        let route = apply_auth_reply(&mut form.auth, "ok logout");
        assert_eq!(route, Route::AuthHandled(Vec::new()));
        reset_after_logout(&mut form);
        assert!(!form.in_game);
        assert!(!form.started);
        assert!(form.role.is_empty());
        assert!(form.password.is_empty());
        assert_eq!(form.auth.phase, Phase::Login);
        assert!(form.auth.entered.is_none());
    }

    #[test]
    fn disconnect_rebuilds_login_and_allows_a_fresh_character() {
        fn connection(app: &mut App) -> Sender<String> {
            let (reply, rx) = channel();
            app.insert_resource(Net {
                addr: String::new(),
                tx: channel().0,
                rx: Mutex::new(rx),
            });
            reply
        }
        let mut app = App::new();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        let files = Files::scan(&root);
        app.insert_resource(Form::default())
            .insert_resource(audio::Audio::silent(files.clone()))
            .insert_resource(files)
            .insert_resource(CjkFont(Handle::default()))
            .insert_resource(Assets::<Image>::default())
            .init_resource::<world::MapView>()
            .init_resource::<Sync>()
            .init_resource::<hud_ui::InGameUiState>()
            .init_resource::<minimap::MinimapState>()
            .init_resource::<hud_ui::PlayerStats>()
            .init_resource::<inv_ui::InventoryState>()
            .init_resource::<GroundLoot>()
            .init_resource::<dialog_ui::DialogState>()
            .init_resource::<shop_ui::ShopState>()
            .init_resource::<chat_ui::ChatState>()
            .add_systems(Update, (network, enter_game).chain())
            .add_systems(Last, restore_login);
        let replies = connection(&mut app);
        app.world_mut().resource_mut::<Form>().auth.phase = Phase::Selecting;
        replies.send("ok Hero 53 50432 100864".into()).unwrap();
        app.update();
        let world = app.world_mut();
        let mut players = world.query_filtered::<Entity, With<Player>>();
        let old = players.single(world).unwrap();
        assert!(world.query::<&GameUi>().iter(world).count() > 0);
        world.resource_mut::<Sync>().pending_warp = Some((53, 1, 2));
        replies.send("fail no reply".into()).unwrap();
        replies.send("ok Stale 53 1 2".into()).unwrap();
        app.update();
        let world = app.world_mut();
        assert!(world.get_entity(old).is_err());
        assert_eq!(world.query::<&GameUi>().iter(world).count(), 0);
        assert!(world.resource::<Sync>().pending_warp.is_none());
        assert_eq!(world.resource::<Form>().auth.phase, Phase::Login);
        let mut labels = world.query_filtered::<Entity, (With<Label>, With<LoginUi>)>();
        let first = labels.iter(world).collect::<Vec<_>>();
        assert_eq!(first.len(), 4);
        app.update();
        assert_eq!(labels.iter(app.world()).collect::<Vec<_>>(), first);
        let replies = connection(&mut app);
        app.world_mut().resource_mut::<Form>().auth.phase = Phase::Selecting;
        replies.send("ok Other 53 50432 100864".into()).unwrap();
        app.update();
        assert_ne!(players.single(app.world()).unwrap(), old);
        assert_eq!(app.world().resource::<Form>().role, "Other");
        assert_eq!(labels.iter(app.world()).count(), 0);
    }

    #[test]
    fn login_visibility_follows_phase_and_spares_overlay() {
        let mut app = App::new();
        app.insert_resource(Form::default())
            .add_systems(Update, sync_login_visibility);
        let plain = app
            .world_mut()
            .spawn((LoginUi, Visibility::Inherited))
            .id();
        let overlay = app
            .world_mut()
            .spawn((LoginUi, charsel_ui::CharSelectOverlay, Visibility::Inherited))
            .id();
        app.update();
        let world = app.world_mut();
        assert_eq!(*world.get::<Visibility>(plain).unwrap(), Visibility::Inherited);
        assert_eq!(*world.get::<Visibility>(overlay).unwrap(), Visibility::Inherited);
        world.resource_mut::<Form>().auth.phase = Phase::CharSelect;
        app.update();
        let world = app.world_mut();
        assert_eq!(*world.get::<Visibility>(plain).unwrap(), Visibility::Hidden);
        assert_eq!(*world.get::<Visibility>(overlay).unwrap(), Visibility::Inherited);
    }

    #[test]
    fn parse_panel_action_cases() {
        assert_eq!(parse_panel_action("select:7"), Some(PanelAction::Select("7".to_string())));
        assert_eq!(
            parse_panel_action("select:Hero"),
            Some(PanelAction::Select("Hero".to_string()))
        );
        assert_eq!(
            parse_panel_action("create:  Hero  "),
            Some(PanelAction::Create {
                name: "Hero".to_string(),
                series: 1,
                sex: 0,
            })
        );
        assert_eq!(
            parse_panel_action("create:Hero:2"),
            Some(PanelAction::Create {
                name: "Hero".to_string(),
                series: 2,
                sex: 0,
            })
        );
        assert_eq!(
            parse_panel_action("create:Hero:2:1"),
            Some(PanelAction::Create {
                name: "Hero".to_string(),
                series: 2,
                sex: 1,
            })
        );
        assert_eq!(parse_panel_action("create:Hero:5"), None);
        assert_eq!(parse_panel_action("create:Hero:2:2"), None);
        assert_eq!(parse_panel_action("create:Hero:x"), None);
        assert_eq!(
            parse_panel_action("opencreate"),
            Some(PanelAction::OpenCreate { sex: 0 })
        );
        assert_eq!(
            parse_panel_action("opencreate:1"),
            Some(PanelAction::OpenCreate { sex: 1 })
        );
        assert_eq!(parse_panel_action("opencreate:2"), None);
        assert_eq!(parse_panel_action("logout"), Some(PanelAction::Logout));
        assert_eq!(parse_panel_action("  logout  "), Some(PanelAction::Logout));
        assert_eq!(parse_panel_action("frobnicate"), None);
        assert_eq!(parse_panel_action("select:"), None);
        assert_eq!(parse_panel_action("create:"), None);
        assert_eq!(parse_panel_action("select:   "), None);
        assert_eq!(parse_panel_action("create:   "), None);
    }

    #[test]
    fn list_loaded_transitions() {
        let mut flow = AuthFlow::new();
        assert!(!flow.list_loaded);
        flow.on_reply("ok");
        assert_eq!(flow.phase, Phase::CharSelect);
        assert!(!flow.list_loaded);
        flow.on_reply("char 3 Hero 7 53 50432 100864");
        flow.on_reply("ok listchars 1");
        assert!(flow.list_loaded);
        flow.retry_listchars();
        assert!(!flow.list_loaded);
        flow.on_reply("ok listchars 1");
        assert!(flow.list_loaded);
        flow.on_reply("ok logout");
        assert_eq!(flow.phase, Phase::Login);
        assert!(!flow.list_loaded);
        flow.on_reply("ok");
        flow.on_reply("char 3 Hero 7 53 50432 100864");
        flow.on_reply("ok listchars 1");
        assert!(flow.list_loaded);
        flow.on_reply("fail login first");
        assert_eq!(flow.phase, Phase::Login);
        assert!(!flow.list_loaded);
    }

    #[test]
    fn ctc_login_ini_and_sprites_present() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        let files = Files::scan(&root);
        let text = files
            .text("Ui/ctc/uinewlogin/登陆.ini")
            .expect("ctc login ini copied into repo data");
        let sections = ui::parse_ini(&text);
        for name in ["Main", "Account", "Password", "Login"] {
            assert!(
                sections.iter().any(|s| s.name.eq_ignore_ascii_case(name)),
                "missing section {name}"
            );
        }
        assert!(files.spr("\\spr\\ui3\\login\\frame_user_pass.spr").is_some());
        assert!(files.spr("\\spr\\ui3\\login\\button_xac_dinh.spr").is_some());
    }

    #[test]
    fn split_client_args_cases() {
        let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(looks_like_socket_addr("127.0.0.1:6666"));
        assert!(looks_like_socket_addr("localhost:6666"));
        assert!(!looks_like_socket_addr("data/client"));
        assert!(!looks_like_socket_addr("data\\client"));
        assert!(!looks_like_socket_addr("C:\\data"));
        assert!(!looks_like_socket_addr("host:notaport"));
        assert_eq!(
            split_client_args(&args(&["client", "127.0.0.1:54363"])),
            (None, Some("127.0.0.1:54363".to_string()))
        );
        assert_eq!(
            split_client_args(&args(&["client", "data/client", "127.0.0.1:6666"])),
            (Some("data/client".to_string()), Some("127.0.0.1:6666".to_string()))
        );
        assert_eq!(
            split_client_args(&args(&["client", "data/client"])),
            (Some("data/client".to_string()), None)
        );
        assert_eq!(split_client_args(&args(&["client"])), (None, None));
    }

    #[test]
    fn resolve_data_root_priority() {
        fn fresh_base(tag: &str) -> PathBuf {
            let base = std::env::temp_dir()
                .join(format!("jx-resolve-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&base);
            std::fs::create_dir_all(&base).expect("create temp layout");
            base
        }

        // Explicit argument wins even when bundle candidates exist.
        let base = fresh_base("explicit");
        let exe_dir = base.join("Contents").join("MacOS");
        let cwd = base.join("work");
        std::fs::create_dir_all(exe_dir.join("..").join("Resources").join("data")).unwrap();
        std::fs::create_dir_all(exe_dir.join("data")).unwrap();
        assert_eq!(
            resolve_data_root(Some("some/where"), &exe_dir, &cwd),
            PathBuf::from("some/where")
        );
        let _ = std::fs::remove_dir_all(&base);

        // Bundle Resources/data wins over exe/data and cwd.
        let base = fresh_base("resources");
        let exe_dir = base.join("Contents").join("MacOS");
        let cwd = base.join("work");
        let resources = exe_dir.join("..").join("Resources").join("data");
        std::fs::create_dir_all(&resources).unwrap();
        std::fs::create_dir_all(exe_dir.join("data")).unwrap();
        assert_eq!(resolve_data_root(None, &exe_dir, &cwd), resources);
        let _ = std::fs::remove_dir_all(&base);

        // exe/data wins over cwd when there is no Resources/data.
        let base = fresh_base("sibling");
        let exe_dir = base.join("Contents").join("MacOS");
        let cwd = base.join("work");
        let sibling = exe_dir.join("data");
        std::fs::create_dir_all(&sibling).unwrap();
        assert_eq!(resolve_data_root(None, &exe_dir, &cwd), sibling);
        let _ = std::fs::remove_dir_all(&base);

        // Fallback is cwd/data/client when no bundle candidate exists.
        let base = fresh_base("cwd");
        let exe_dir = base.join("Contents").join("MacOS");
        let cwd = base.join("work");
        assert_eq!(
            resolve_data_root(None, &exe_dir, &cwd),
            cwd.join("data").join("client")
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn files_scan_empty_dir_is_empty() {
        let base = std::env::temp_dir()
            .join(format!("jx-empty-scan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).expect("create empty dir");
        assert!(Files::scan(&base).is_empty());
        std::fs::write(base.join("a.txt"), b"x").expect("write file");
        assert!(!Files::scan(&base).is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn parse_window_size_cases() {
        assert_eq!(parse_window_size("800x600"), Some((800, 600)));
        assert_eq!(parse_window_size("1280x720"), Some((1280, 720)));
        assert_eq!(parse_window_size("800"), None);
        assert_eq!(parse_window_size("800x"), None);
        assert_eq!(parse_window_size("0x600"), None);
        assert_eq!(parse_window_size("800x0"), None);
        assert_eq!(parse_window_size("axb"), None);
        assert_eq!(parse_window_size("800x600x2"), None);
        assert_eq!(parse_window_size("800X600"), Some((800, 600)));
        assert_eq!(parse_window_size("1x600"), Some((320, 600)));
    }

    #[test]
    fn insert_text_cases() {
        let mut field = String::new();
        insert_text(&mut field, "Nguyễn");
        assert_eq!(field, "Nguyễn");
        insert_text(&mut field, " a b\tc ");
        assert_eq!(field, "Nguyễnabc");
        let before = field.clone();
        insert_text(&mut field, "");
        assert_eq!(field, before);

        let mut long = "x".repeat(79);
        insert_text(&mut long, "áé");
        assert_eq!(long.chars().count(), 80);
        assert!(long.ends_with('á'));
        insert_text(&mut long, "y");
        assert_eq!(long.chars().count(), 80);

        let mut full = "z".repeat(80);
        insert_text(&mut full, "more");
        assert_eq!(full, "z".repeat(80));
        let mut blank = String::new();
        insert_text(&mut blank, "   \t  ");
        assert!(blank.is_empty());
    }

    #[test]
    fn ime_should_enable_truth_table() {
        assert!(ime_should_enable(Phase::Login, false, false));
        assert!(ime_should_enable(Phase::Login, true, false));
        assert!(ime_should_enable(Phase::CharSelect, true, false));
        assert!(!ime_should_enable(Phase::CharSelect, false, false));
        assert!(!ime_should_enable(Phase::Selecting, true, false));
        assert!(!ime_should_enable(Phase::Selecting, false, false));
        for phase in [Phase::Login, Phase::CharSelect, Phase::Selecting] {
            assert!(!ime_should_enable(phase, false, true));
            assert!(!ime_should_enable(phase, true, true));
        }
    }
    #[test]
    fn parse_npc_line_keeps_vietnamese_name_and_fields() {
        let npc = parse_npc_line("npc 42 52148 97217 44 0 0 1 45 45 stand Hươu_đốm")
            .expect("npc line");
        assert_eq!((npc.id, npc.x, npc.y, npc.template), (42, 52148, 97217, 44));
        assert_eq!((npc.cur_frame, npc.kind, npc.level), (0, 0, 1));
        assert_eq!((npc.hp, npc.hp_max), (45, 45));
        assert_eq!(npc.action, NpcAction::Stand);
        assert_eq!(npc.name, "Hươu đốm");

        let talker = parse_npc_line("npc 3 51623 101582 420 0 3 1 100 100 stand Đường_Môn_Thị_Vệ")
            .expect("talker line");
        assert_eq!(talker.name, "Đường Môn Thị Vệ");
        assert_eq!(talker.kind, 3);
        assert!(parse_npc_line("obj 8 1 2 6 box a_b").is_none());
    }

}
