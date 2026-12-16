//! Embedded Lua 5.4 runtime (loaded at runtime via `libloading` from a `.so`
//! on Linux or a `.dylib` on macOS; override with env `JX_LUA_LIB`)
//! for executing `data/server/script/` NPC level formulas and NPC dialog/faction scripts.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::env;
use std::ffi::{c_char, c_int, c_void, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::OnceLock;

use jx_data::DataRoot;
use libloading::{Library, Symbol};

use crate::combat::NpcTemplateTable;
use crate::item::{ItemCatalog, BAG_CAPACITY};
use crate::player::{CharacterStats, PlayerTables};
use crate::vi_overlay::ViOverlay;
use crate::travel_tables::{record_station, record_waypoint, visited_stations, visited_waypoints, MapPoint};

const LUA_TNUMBER: c_int = 3;
const LUA_TSTRING: c_int = 4;
const LUA_TTABLE: c_int = 5;
const LUA_TFUNCTION: c_int = 6;

const CTX_GLOBAL: &[u8] = b"__jx_ctx\0";

const LUA4_PRELUDE: &str = r#"
strfind = string.find
strsub = string.sub
strlen = string.len
strlower = string.lower
strupper = string.upper
format = string.format
floor = math.floor
ceil = math.ceil
abs = math.abs
mod = math.fmod
random = math.random
getn = function(t) return #t end
tinsert = table.insert
tremove = table.remove
log10 = function(x)
  local r = math.log(x, 10)
  return math.tointeger(r) or r
end
"#;

type FnNewState = unsafe extern "C" fn() -> *mut c_void;
type FnClose = unsafe extern "C" fn(*mut c_void);
type FnOpenLibs = unsafe extern "C" fn(*mut c_void);
type FnLoadBufferX = unsafe extern "C" fn(*mut c_void, *const c_char, usize, *const c_char, *const c_char) -> c_int;
type FnPCallK = unsafe extern "C" fn(*mut c_void, c_int, c_int, c_int, isize, *const c_void) -> c_int;
type FnGetGlobal = unsafe extern "C" fn(*mut c_void, *const c_char) -> c_int;
type FnSetGlobal = unsafe extern "C" fn(*mut c_void, *const c_char);
type FnPushCClosure = unsafe extern "C" fn(*mut c_void, unsafe extern "C" fn(*mut c_void) -> c_int, c_int);
type FnPushLString = unsafe extern "C" fn(*mut c_void, *const c_char, usize) -> *const c_char;
type FnPushInteger = unsafe extern "C" fn(*mut c_void, i64);
type FnPushNumber = unsafe extern "C" fn(*mut c_void, f64);
type FnPushNil = unsafe extern "C" fn(*mut c_void);
type FnPushLightUserdata = unsafe extern "C" fn(*mut c_void, *mut c_void);
type FnToUserdata = unsafe extern "C" fn(*mut c_void, c_int) -> *mut c_void;
type FnToLString = unsafe extern "C" fn(*mut c_void, c_int, *mut usize) -> *const c_char;
type FnToIntegerX = unsafe extern "C" fn(*mut c_void, c_int, *mut c_int) -> i64;
type FnToNumberX = unsafe extern "C" fn(*mut c_void, c_int, *mut c_int) -> f64;
type FnType = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
type FnGetTop = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnSetTop = unsafe extern "C" fn(*mut c_void, c_int);
type FnGetI = unsafe extern "C" fn(*mut c_void, c_int, i64) -> c_int;
type FnRawLen = unsafe extern "C" fn(*mut c_void, c_int) -> usize;

struct LuaLib {
    _lib: &'static Library,
    newstate: FnNewState,
    close: FnClose,
    openlibs: FnOpenLibs,
    loadbufferx: FnLoadBufferX,
    pcallk: FnPCallK,
    getglobal: FnGetGlobal,
    setglobal: FnSetGlobal,
    pushcclosure: FnPushCClosure,
    pushlstring: FnPushLString,
    pushinteger: FnPushInteger,
    pushnumber: FnPushNumber,
    pushnil: FnPushNil,
    pushlightuserdata: FnPushLightUserdata,
    touserdata: FnToUserdata,
    tolstring: FnToLString,
    tointegerx: FnToIntegerX,
    tonumberx: FnToNumberX,
    lua_type: FnType,
    gettop: FnGetTop,
    settop: FnSetTop,
    geti: FnGetI,
    rawlen: FnRawLen,
}

unsafe impl Send for LuaLib {}
unsafe impl Sync for LuaLib {}

static LUA_LIB: OnceLock<Result<LuaLib, String>> = OnceLock::new();

fn lua_candidates(env_override: Option<&str>) -> Vec<String> {
    let mut candidates: Vec<String> = Vec::new();
    if let Some(trimmed) = env_override.map(str::trim).filter(|v| !v.is_empty()) {
        candidates.push(trimmed.to_string());
    }
    candidates.extend(
        [
            "liblua5.4.so.0",
            "liblua5.4.so",
            "liblua.so.5.4",
            "liblua.5.4.dylib",
            "liblua5.4.dylib",
            "/opt/homebrew/opt/lua@5.4/lib/liblua.5.4.dylib",
            "/usr/local/opt/lua@5.4/lib/liblua.5.4.dylib",
            "/opt/homebrew/opt/lua/lib/liblua.5.4.dylib",
            "/usr/local/opt/lua/lib/liblua.5.4.dylib",
            "/opt/homebrew/lib/liblua.5.4.dylib",
            "/usr/local/lib/liblua.5.4.dylib",
        ]
        .into_iter()
        .map(|s| s.to_string()),
    );
    candidates
}

fn active_candidates(env_override: Option<&str>) -> Vec<String> {
    if let Some(trimmed) = env_override.map(str::trim).filter(|v| !v.is_empty()) {
        return vec![trimmed.to_string()];
    }
    lua_candidates(None)
}

fn lua_env_override() -> Result<Option<String>, String> {
    match env::var_os("JX_LUA_LIB") {
        None => Ok(None),
        Some(value) => {
            let value = value
                .into_string()
                .map_err(|_| "JX_LUA_LIB is not valid UTF-8".to_string())?;
            let trimmed = value.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else {
                Ok(Some(trimmed.to_string()))
            }
        }
    }
}

fn lua_lib() -> Result<&'static LuaLib, String> {
    LUA_LIB
        .get_or_init(|| unsafe {
            let env_override = lua_env_override()?;
            let candidates = active_candidates(env_override.as_deref());
            let mut opened = None;
            let mut opened_name = String::new();
            let mut errors = Vec::new();
            for name in &candidates {
                match Library::new(name) {
                    Ok(lib) => {
                        opened = Some(lib);
                        opened_name = name.clone();
                        break;
                    }
                    Err(e) => {
                        if let Some(path) = &env_override {
                            return Err(format!("cannot load JX_LUA_LIB {path}: {e}"));
                        }
                        errors.push(format!("{name}: {e}"));
                    }
                }
            }
            let lib = opened.ok_or_else(|| {
                format!(
                    "cannot load Lua 5.4 shared library ({})",
                    errors.join("; ")
                )
            })?;
            let lib_ref: &'static Library = Box::leak(Box::new(lib));
            macro_rules! sym {
                ($name:literal) => {{
                    let s: Symbol<_> = lib_ref
                        .get($name)
                        .map_err(|e| format!("missing symbol {} in {opened_name}: {e}", std::str::from_utf8($name).unwrap_or("?")))?;
                    *s
                }};
            }
            Ok(LuaLib {
                _lib: lib_ref,
                newstate: sym!(b"luaL_newstate\0"),
                close: sym!(b"lua_close\0"),
                openlibs: sym!(b"luaL_openlibs\0"),
                loadbufferx: sym!(b"luaL_loadbufferx\0"),
                pcallk: sym!(b"lua_pcallk\0"),
                getglobal: sym!(b"lua_getglobal\0"),
                setglobal: sym!(b"lua_setglobal\0"),
                pushcclosure: sym!(b"lua_pushcclosure\0"),
                pushlstring: sym!(b"lua_pushlstring\0"),
                pushinteger: sym!(b"lua_pushinteger\0"),
                pushnumber: sym!(b"lua_pushnumber\0"),
                pushnil: sym!(b"lua_pushnil\0"),
                pushlightuserdata: sym!(b"lua_pushlightuserdata\0"),
                touserdata: sym!(b"lua_touserdata\0"),
                tolstring: sym!(b"lua_tolstring\0"),
                tointegerx: sym!(b"lua_tointegerx\0"),
                tonumberx: sym!(b"lua_tonumberx\0"),
                lua_type: sym!(b"lua_type\0"),
                gettop: sym!(b"lua_gettop\0"),
                settop: sym!(b"lua_settop\0"),
                geti: sym!(b"lua_geti\0"),
                rawlen: sym!(b"lua_rawlen\0"),
            })
        })
        .as_ref()
        .map_err(Clone::clone)
}

pub struct LuaState {
    lib: &'static LuaLib,
    ptr: *mut c_void,
}

impl LuaState {
    fn new() -> Result<Self, String> {
        let lib = lua_lib()?;
        let ptr = unsafe { (lib.newstate)() };
        if ptr.is_null() {
            return Err("luaL_newstate returned null".into());
        }
        unsafe { (lib.openlibs)(ptr) };
        let st = Self { lib, ptr };
        st.exec_chunk("jx_prelude", LUA4_PRELUDE)?;
        Ok(st)
    }

    fn exec_chunk(&self, name: &str, code: &str) -> Result<(), String> {
        let cname = CString::new(name.replace('\0', "_")).unwrap_or_else(|_| CString::new("chunk").unwrap());
        let bytes = code.as_bytes();
        unsafe {
            let rc = (self.lib.loadbufferx)(
                self.ptr,
                bytes.as_ptr() as *const c_char,
                bytes.len(),
                cname.as_ptr(),
                ptr::null(),
            );
            if rc != 0 {
                return Err(pop_err(self.lib, self.ptr));
            }
            let rc = (self.lib.pcallk)(self.ptr, 0, 0, 0, 0, ptr::null());
            if rc != 0 {
                return Err(pop_err(self.lib, self.ptr));
            }
        }
        Ok(())
    }

    fn register_fn(&self, name: &str, f: unsafe extern "C" fn(*mut c_void) -> c_int) {
        let cname = CString::new(name).unwrap();
        unsafe {
            (self.lib.pushcclosure)(self.ptr, f, 0);
            (self.lib.setglobal)(self.ptr, cname.as_ptr());
        }
    }
}

impl Drop for LuaState {
    fn drop(&mut self) {
        unsafe {
            (self.lib.close)(self.ptr);
        }
    }
}

unsafe fn pop_err(lib: &LuaLib, l: *mut c_void) -> String {
    let mut len: usize = 0;
    let p = (lib.tolstring)(l, -1, &mut len);
    let msg = if p.is_null() {
        "lua error".to_string()
    } else {
        String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, len)).into_owned()
    };
    (lib.settop)(l, -2);
    msg
}

unsafe fn read_str(lib: &LuaLib, l: *mut c_void, idx: c_int) -> Option<String> {
    let t = (lib.lua_type)(l, idx);
    if t != LUA_TSTRING && t != LUA_TNUMBER {
        return None;
    }
    let mut len: usize = 0;
    let p = (lib.tolstring)(l, idx, &mut len);
    if p.is_null() {
        return None;
    }
    Some(String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, len)).into_owned())
}

unsafe fn push_str(lib: &LuaLib, l: *mut c_void, s: &str) {
    let b = s.as_bytes();
    (lib.pushlstring)(l, b.as_ptr() as *const c_char, b.len());
}

#[derive(Clone, Copy, Debug)]
pub struct NpcFormulaParams {
    pub exp_param: f64,
    pub exp_p1: f64,
    pub exp_p2: f64,
    pub exp_p3: f64,
    pub life_param: f64,
    pub life_p1: f64,
    pub life_p2: f64,
    pub life_p3: f64,
    pub ar_param: f64,
    pub ar_p1: f64,
    pub ar_p2: f64,
    pub ar_p3: f64,
    pub def_param: f64,
    pub def_p1: f64,
    pub def_p2: f64,
    pub def_p3: f64,
    pub min_dmg_param: f64,
    pub min_dmg_p1: f64,
    pub min_dmg_p2: f64,
    pub min_dmg_p3: f64,
    pub max_dmg_param: f64,
    pub max_dmg_p1: f64,
    pub max_dmg_p2: f64,
    pub max_dmg_p3: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct NpcComputedStats {
    pub hp_max: i32,
    pub exp: i32,
    pub ar: i32,
    pub def: i32,
    pub min_dmg: i32,
    pub max_dmg: i32,
}

/// Evaluates `NpcS.txt` level formulas via `\script\NpcLevelScript\*.lua` (cached per script file).
pub struct NpcLevelScriptEvaluator<'a> {
    root: &'a DataRoot,
    states: HashMap<String, Option<LuaState>>,
}

impl<'a> NpcLevelScriptEvaluator<'a> {
    pub fn new(root: &'a DataRoot) -> Self {
        Self {
            root,
            states: HashMap::new(),
        }
    }

    pub fn eval(&mut self, script_vpath: &str, level: i32, p: &NpcFormulaParams) -> NpcComputedStats {
        let lv = level.max(1);
        let key = script_vpath.trim().replace('/', "\\").to_ascii_lowercase();
        let state = if key.is_empty() {
            None
        } else {
            if !self.states.contains_key(&key) {
                let loaded = self.load_level_script(script_vpath);
                self.states.insert(key.clone(), loaded);
            }
            self.states.get(&key).and_then(|o| o.as_ref())
        };

        let eval_field = |style: &str, param: f64, p1: f64, p2: f64, p3: f64| -> i32 {
            let base = if let Some(st) = state {
                call_get_npc_key_data(st, lv, style, p1, p2, p3).unwrap_or_else(|| {
                    let l = lv as f64;
                    p1 * l * l + p2 * l + p3
                })
            } else {
                let l = lv as f64;
                p1 * l * l + p2 * l + p3
            };
            ((param * base) / 100.0).floor() as i32
        };

        let hp_max = eval_field("Life", p.life_param, p.life_p1, p.life_p2, p.life_p3).max(1);
        let exp = eval_field("Exp", p.exp_param, p.exp_p1, p.exp_p2, p.exp_p3).max(0);
        let ar = eval_field("AttackRating", p.ar_param, p.ar_p1, p.ar_p2, p.ar_p3).max(1);
        let def = eval_field("Defense", p.def_param, p.def_p1, p.def_p2, p.def_p3).max(0);
        let min_dmg = eval_field("MinDamage", p.min_dmg_param, p.min_dmg_p1, p.min_dmg_p2, p.min_dmg_p3).max(0);
        let max_dmg = eval_field("MaxDamage", p.max_dmg_param, p.max_dmg_p1, p.max_dmg_p2, p.max_dmg_p3).max(min_dmg);
        NpcComputedStats {
            hp_max,
            exp,
            ar,
            def,
            min_dmg,
            max_dmg,
        }
    }

    /// Physical and elemental resistances as `KNpcTemplate::InitNpcLevelData` (`GetNpcLevelData` on the
    /// `NpcS.txt` column string, 0 when shorter than 3 chars), capped like `KNpc::CalcDamage`.
    pub fn eval_resist(
        &mut self,
        script_vpath: &str,
        level: i32,
        p: &crate::combat::ResistParams,
    ) -> crate::combat::ElementResist {
        let lv = level.max(1);
        let key = script_vpath.trim().replace('/', "\\").to_ascii_lowercase();
        if !key.is_empty() && !self.states.contains_key(&key) {
            let loaded = self.load_level_script(script_vpath);
            self.states.insert(key.clone(), loaded);
        }
        let state = self.states.get(&key).and_then(|o| o.as_ref());
        let field = |style: &str, col: &crate::combat::ResistColumn| -> i32 {
            let current = state
                .filter(|_| col.param.len() >= 3)
                .and_then(|st| call_get_npc_level_data(st, lv, style, &col.param))
                .map_or(0, |v| v as i32);
            crate::combat::effective_resist(current, col.max)
        };
        crate::combat::ElementResist {
            physics: field("PhysicsResist", &p.physics),
            cold: field("ColdResist", &p.cold),
            fire: field("FireResist", &p.fire),
            light: field("LightResist", &p.light),
            poison: field("PoisonResist", &p.poison),
        }
    }

    pub fn eval_level_data(&mut self, script_vpath: &str, level: i32, style: &str, param: &str) -> i32 {
        if param.len() < 3 {
            return 0;
        }
        let key = script_vpath.trim().replace('/', "\\").to_ascii_lowercase();
        if key.is_empty() {
            return 0;
        }
        if !self.states.contains_key(&key) {
            let loaded = self.load_level_script(script_vpath);
            self.states.insert(key.clone(), loaded);
        }
        self.states
            .get(&key)
            .and_then(|o| o.as_ref())
            .and_then(|st| call_get_npc_level_data(st, level.max(1), style, param))
            .map_or(0, |v| v as i32)
    }

    fn load_level_script(&self, vpath: &str) -> Option<LuaState> {
        let code = self.root.read_text(vpath).ok()?;
        let st = LuaState::new().ok()?;
        if let Err(err) = st.exec_chunk(vpath, &code) {
            eprintln!("npc level script {vpath}: {err}");
            return None;
        }
        Some(st)
    }
}

fn call_get_npc_level_data(st: &LuaState, level: i32, style: &str, param: &str) -> Option<f64> {
    let cname = CString::new("GetNpcLevelData").unwrap();
    unsafe {
        let ty = (st.lib.getglobal)(st.ptr, cname.as_ptr());
        if ty != LUA_TFUNCTION {
            (st.lib.settop)(st.ptr, -2);
            return None;
        }
        (st.lib.pushinteger)(st.ptr, level as i64);
        push_str(st.lib, st.ptr, style);
        push_str(st.lib, st.ptr, param);
        if (st.lib.pcallk)(st.ptr, 3, 1, 0, 0, ptr::null()) != 0 {
            eprintln!("GetNpcLevelData({level}, {style}, {param}): {}", pop_err(st.lib, st.ptr));
            return None;
        }
        let mut ok: c_int = 0;
        let val = (st.lib.tonumberx)(st.ptr, -1, &mut ok);
        (st.lib.settop)(st.ptr, -2);
        (ok != 0).then_some(val)
    }
}

fn call_get_npc_key_data(st: &LuaState, level: i32, style: &str, p1: f64, p2: f64, p3: f64) -> Option<f64> {
    let cname = CString::new("GetNpcKeyData").unwrap();
    let cstyle = CString::new(style).unwrap();
    unsafe {
        let ty = (st.lib.getglobal)(st.ptr, cname.as_ptr());
        if ty != LUA_TFUNCTION {
            (st.lib.settop)(st.ptr, -2);
            return None;
        }
        (st.lib.pushinteger)(st.ptr, level as i64);
        (st.lib.pushlstring)(st.ptr, cstyle.as_ptr(), style.len());
        (st.lib.pushnumber)(st.ptr, p1);
        (st.lib.pushnumber)(st.ptr, p2);
        (st.lib.pushnumber)(st.ptr, p3);
        let rc = (st.lib.pcallk)(st.ptr, 5, 1, 0, 0, ptr::null());
        if rc != 0 {
            let _ = pop_err(st.lib, st.ptr);
            return None;
        }
        let mut ok: c_int = 0;
        let val = (st.lib.tonumberx)(st.ptr, -1, &mut ok);
        (st.lib.settop)(st.ptr, -2);
        (ok != 0).then_some(val)
    }
}

/// Runs `GetSkillLevelData(levelname, 0, level)` from a skill level script for every
/// `name` in `names` and `level` in `1..=max_level`. Each result is the script's
/// `"p1,p2,p3"` string parsed to numbers; `None` means the script returned nothing
/// parseable for that name/level. Any load/call error fails the whole script.
pub fn eval_skill_level_script(
    root: &DataRoot,
    script_vpath: &str,
    names: &[String],
    max_level: i32,
) -> Result<HashMap<String, Vec<Option<[f64; 3]>>>, String> {
    let code = root
        .read_text(script_vpath)
        .map_err(|e| format!("read {script_vpath}: {e}"))?;
    let st = LuaState::new()?;
    st.exec_chunk(script_vpath, &code)?;
    let fname = CString::new("GetSkillLevelData").unwrap();
    let mut out: HashMap<String, Vec<Option<[f64; 3]>>> = HashMap::new();
    for name in names {
        let mut rows = Vec::with_capacity(max_level.max(0) as usize);
        for level in 1..=max_level {
            let text = unsafe {
                let ty = (st.lib.getglobal)(st.ptr, fname.as_ptr());
                if ty != LUA_TFUNCTION {
                    (st.lib.settop)(st.ptr, -2);
                    return Err(format!("{script_vpath}: GetSkillLevelData missing"));
                }
                push_str(st.lib, st.ptr, name);
                (st.lib.pushinteger)(st.ptr, 0);
                (st.lib.pushinteger)(st.ptr, i64::from(level));
                if (st.lib.pcallk)(st.ptr, 3, 1, 0, 0, ptr::null()) != 0 {
                    return Err(format!("{script_vpath}: {}", pop_err(st.lib, st.ptr)));
                }
                let text = read_str(st.lib, st.ptr, -1);
                (st.lib.settop)(st.ptr, -2);
                text
            };
            rows.push(text.and_then(|t| parse_level_triple(&t)));
        }
        out.insert(name.clone(), rows);
    }
    Ok(out)
}

fn parse_level_triple(text: &str) -> Option<[f64; 3]> {
    if text.trim().is_empty() {
        return None;
    }
    let mut vals = [0.0f64; 3];
    for (i, part) in text.split(',').enumerate().take(3) {
        vals[i] = part.trim().parse::<f64>().ok().filter(|v| v.is_finite())?;
    }
    Some(vals)
}

#[derive(Clone, Debug)]
pub enum LuaDialog {
    Talk {
        pages: Vec<String>,
        callback: String,
    },
    Select {
        text: String,
        options: Vec<(String, String)>,
    },
}

pub const MAX_MISSION_VALUE_COUNT: i32 = 100;
pub const MAX_PLAYER_SLOTS: i32 = 1200;
pub const MAX_NPC: i32 = 16384;
pub const TASK_GLOBAL_VALUE_COUNT: i32 = 5000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissionTimer {
    pub id: i32,
    pub interval: u32,
    pub deadline: u64,
}

impl MissionTimer {
    pub fn rest(&self, now: u64) -> u64 {
        self.deadline.saturating_sub(now)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissionPlayer {
    pub data_index: i32,
    pub player_index: u64,
    pub group: i32,
    pub alive: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Mission {
    pub world: i32,
    pub values: HashMap<i32, i32>,
    pub timers: Vec<MissionTimer>,
    pub players: Vec<MissionPlayer>,
    pub player_params: HashMap<i32, [i32; 2]>,
}

impl Mission {
    fn player_slot(&self, data_index: i32) -> Option<&MissionPlayer> {
        self.players
            .get(usize::try_from(data_index).ok()?.checked_sub(1)?)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnlinePlayer {
    pub account: String,
    pub character_id: i64,
    pub name: String,
}

/// `PlayerIndex` slots of online characters, allocated like `KPlayerSet`: indexes start at 1
/// and a freed slot is pushed to the head of the free list, so it is the next one reused.
#[derive(Clone, Debug, Default)]
pub struct PlayerDirectory {
    slots: Vec<Option<OnlinePlayer>>,
    free: Vec<usize>,
}

impl PlayerDirectory {
    fn slot(&self, index: i64) -> Option<&Option<OnlinePlayer>> {
        self.slots.get(usize::try_from(index).ok()?.checked_sub(1)?)
    }

    pub fn get(&self, index: i64) -> Option<&OnlinePlayer> {
        self.slot(index)?.as_ref()
    }

    pub fn is_released(&self, index: i64) -> bool {
        matches!(self.slot(index), Some(None))
    }

    fn index_where(&self, pred: impl Fn(&OnlinePlayer) -> bool) -> Option<i64> {
        self.slots
            .iter()
            .position(|s| s.as_ref().is_some_and(&pred))
            .map(|i| i as i64 + 1)
    }

    pub fn index_of_account(&self, account: &str) -> Option<i64> {
        self.index_where(|p| p.account == account)
    }

    pub fn index_of_name(&self, name: &str) -> Option<i64> {
        if name.is_empty() {
            return None;
        }
        self.index_where(|p| p.name == name)
    }

    fn allocate(&mut self, player: OnlinePlayer) -> i64 {
        if let Some(slot) = self.free.pop() {
            self.slots[slot] = Some(player);
            slot as i64 + 1
        } else {
            self.slots.push(Some(player));
            self.slots.len() as i64
        }
    }

    fn release_account(&mut self, account: &str) -> Option<i64> {
        let index = self.index_of_account(account)?;
        let slot = index as usize - 1;
        self.slots[slot] = None;
        self.free.push(slot);
        Some(index)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetView {
    pub world: i32,
    pub camp: i32,
    pub cur_camp: i32,
    pub sex: i32,
    pub tasks: HashMap<i32, i32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TargetOp {
    CurCamp(i32),
    Task(i32, i32),
    TaskTemp(i32, i32),
    LogoutRv(i32),
    RevPos(i32, i32),
    FightState(i32),
    Warp(i32, i32, i32),
    Message(String),
    EarnCash(i32),
    LeadExp(i32),
    Repute(i32),
    AddItem(Box<crate::item::ItemInstance>),
    DeathScript(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetWrite {
    pub account: String,
    pub character_id: i64,
    pub op: TargetOp,
}

#[derive(Clone, Debug, Default)]
pub struct MissionState {
    missions: BTreeMap<(i32, i32), Mission>,
    pub directory: PlayerDirectory,
    target_views: HashMap<i64, TargetView>,
    target_writes: Vec<TargetWrite>,
    global_values: HashMap<i32, i32>,
    player_npc_owners: HashMap<i32, i64>,
}

impl MissionState {
    pub fn set_target_views(&mut self, views: HashMap<i64, TargetView>) {
        self.target_views = views;
    }

    pub fn take_target_writes(&mut self) -> Vec<TargetWrite> {
        std::mem::take(&mut self.target_writes)
    }

    pub fn mission(&self, world: i32, mission_id: i32) -> Option<&Mission> {
        self.missions.get(&(world, mission_id))
    }

    pub fn mission_mut(&mut self, world: i32, mission_id: i32) -> &mut Mission {
        self.missions
            .entry((world, mission_id))
            .or_insert_with(|| Mission {
                world,
                ..Mission::default()
            })
    }

    pub fn contains_mission(&self, world: i32, mission_id: i32) -> bool {
        self.missions.contains_key(&(world, mission_id))
    }

    pub fn set_value(&mut self, world: i32, mission_id: i32, value_id: i32, value: i32) {
        if value_id < 0 || value_id >= MAX_MISSION_VALUE_COUNT {
            return;
        }
        let mission = self.mission_mut(world, mission_id);
        mission.world = world;
        mission.values.insert(value_id, value);
    }

    pub fn get_value(&self, world: i32, mission_id: i32, value_id: i32) -> i32 {
        if value_id <= 0 || value_id >= MAX_MISSION_VALUE_COUNT {
            return 0;
        }
        self.missions
            .get(&(world, mission_id))
            .and_then(|m| m.values.get(&value_id).copied())
            .unwrap_or(0)
    }

    pub fn get_global_value(&self, index: i32) -> i32 {
        if !(1..=TASK_GLOBAL_VALUE_COUNT).contains(&index) {
            return 0;
        }
        self.global_values.get(&index).copied().unwrap_or(0)
    }

    pub fn set_global_value(&mut self, index: i32, value: i32) {
        if !(1..=TASK_GLOBAL_VALUE_COUNT).contains(&index) {
            return;
        }
        self.global_values.insert(index, value);
    }

    /// Engine-side mirror of `Npc[npc_index].IsPlayer()` / `GetPlayerIdx()` used by
    /// `NpcIdx2PIdx` (`ScriptFuns.cpp:4322-4344`). Online roles in this engine are not
    /// stored in the NPC array; callers can register a player-backed NPC slot explicitly.
    pub fn set_player_npc_owner(&mut self, npc_index: i32, player_index: i64) {
        if (1..MAX_NPC).contains(&npc_index) && player_index > 0 {
            self.player_npc_owners.insert(npc_index, player_index);
        }
    }

    pub fn npc_player_index(&self, npc_index: i32) -> i64 {
        if !(1..MAX_NPC).contains(&npc_index) {
            return 0;
        }
        let player_index = self.player_npc_owners.get(&npc_index).copied().unwrap_or(0);
        if player_index > 0 && self.directory.get(player_index).is_some() {
            player_index
        } else {
            0
        }
    }

    pub fn get_player_param(
        &self,
        world: i32,
        mission_id: i32,
        data_index: i32,
        param_id: i32,
    ) -> i32 {
        if mission_id < 0
            || !(0..MAX_PLAYER_SLOTS).contains(&data_index)
            || param_id > 2
        {
            return 0;
        }
        let slot = usize::from(param_id != 1);
        self.missions
            .get(&(world, mission_id))
            .and_then(|m| m.player_params.get(&data_index))
            .map_or(0, |params| params[slot])
    }

    pub fn set_player_param(
        &mut self,
        world: i32,
        mission_id: i32,
        data_index: i32,
        param_id: i32,
        value: i32,
    ) {
        if mission_id < 0
            || !(0..MAX_PLAYER_SLOTS).contains(&data_index)
            || param_id > 2
        {
            return;
        }
        let Some(mission) = self.missions.get_mut(&(world, mission_id)) else {
            return;
        };
        let slot = usize::from(param_id != 1);
        mission.player_params.entry(data_index).or_insert([0, 0])[slot] = value;
    }

    pub fn start_timer(
        &mut self,
        world: i32,
        mission_id: i32,
        timer_id: i32,
        frames: u32,
        now: u64,
    ) {
        if mission_id < 0 || timer_id <= 0 || frames == 0 {
            return;
        }
        let mission = self.mission_mut(world, mission_id);
        mission.world = world;
        let timer = MissionTimer {
            id: timer_id,
            interval: frames,
            deadline: now.saturating_add(u64::from(frames)),
        };
        if let Some(existing) = mission.timers.iter_mut().find(|t| t.id == timer_id) {
            *existing = timer;
        } else {
            mission.timers.push(timer);
        }
    }

    pub fn stop_timer(&mut self, world: i32, mission_id: i32, timer_id: i32) {
        if mission_id < 0 || timer_id < 0 {
            return;
        }
        if let Some(mission) = self.missions.get_mut(&(world, mission_id)) {
            mission.timers.retain(|t| t.id != timer_id);
        }
    }

    pub fn timer_rest(&self, world: i32, mission_id: i32, timer_id: i32, now: u64) -> u64 {
        if mission_id < 0 || timer_id < 0 {
            return 0;
        }
        self.missions
            .get(&(world, mission_id))
            .and_then(|m| m.timers.iter().find(|t| t.id == timer_id))
            .map_or(0, |t| t.rest(now))
    }

    pub fn due_timers(&mut self, now: u64) -> Vec<(i32, i32, i32)> {
        let mut due = Vec::new();
        for (&(world, mission_id), mission) in self.missions.iter_mut() {
            for timer in mission.timers.iter_mut() {
                if timer.deadline != 0 && timer.deadline <= now {
                    timer.deadline = now.saturating_add(u64::from(timer.interval));
                    if timer.id != 0 {
                        due.push((world, mission_id, timer.id));
                    }
                }
            }
        }
        due
    }

    pub fn has_timer(&self, world: i32, mission_id: i32, timer_id: i32) -> bool {
        self.missions
            .get(&(world, mission_id))
            .is_some_and(|m| m.timers.iter().any(|t| t.id == timer_id))
    }

    pub fn add_player(
        &mut self,
        world: i32,
        mission_id: i32,
        player_index: u64,
        group: i32,
    ) -> i32 {
        if mission_id < 0 || player_index == 0 || group < 0 {
            return 0;
        }
        let mission = self.mission_mut(world, mission_id);
        mission.world = world;
        let data_index = mission.players.len() as i32 + 1;
        mission.player_params.remove(&data_index);
        mission.players.push(MissionPlayer {
            data_index,
            player_index,
            group,
            alive: true,
        });
        data_index
    }

    pub fn bind_player(&mut self, account: &str, character_id: i64, name: &str) -> i64 {
        if let Some(index) = self.directory.index_of_account(account) {
            if self
                .directory
                .get(index)
                .is_some_and(|p| p.character_id == character_id)
            {
                return index;
            }
            self.release_player(account);
        }
        self.directory.allocate(OnlinePlayer {
            account: account.to_string(),
            character_id,
            name: name.to_string(),
        })
    }

    pub fn release_player(&mut self, account: &str) {
        let Some(index) = self.directory.release_account(account) else {
            return;
        };
        for mission in self.missions.values_mut() {
            for player in mission.players.iter_mut() {
                if player.player_index == index as u64 {
                    player.alive = false;
                }
            }
        }
    }

    pub fn add_online_player(&mut self, world: i32, mission_id: i32, index: i64, group: i32) {
        if self.directory.get(index).is_none() {
            return;
        }
        if !self.contains_mission(world, mission_id) {
            return;
        }
        self.add_player(world, mission_id, index as u64, group);
    }

    pub fn remove_player(&mut self, world: i32, mission_id: i32, index: i64) -> bool {
        let Some(mission) = self.missions.get_mut(&(world, mission_id)) else {
            return false;
        };
        let Some(player) = mission
            .players
            .iter_mut()
            .rev()
            .find(|p| p.alive && p.player_index == index as u64)
        else {
            return false;
        };
        player.alive = false;
        true
    }

    pub fn player_data_index(&self, world: i32, mission_id: i32, player_index: i64) -> i32 {
        if mission_id < 0 || player_index <= 0 {
            return 0;
        }
        let Some(mission) = self.missions.get(&(world, mission_id)) else {
            return 0;
        };
        mission
            .players
            .iter()
            .find(|p| p.alive && p.player_index == player_index as u64)
            .map_or(0, |p| p.data_index)
    }

    pub fn player_group(&self, world: i32, mission_id: i32, data_index: i32) -> i32 {
        self.missions
            .get(&(world, mission_id))
            .and_then(|m| m.player_slot(data_index))
            .map_or(0, |p| p.group)
    }

    pub fn next_player(&self, world: i32, mission_id: i32, idx: i32, group: i32) -> (i32, u64) {
        if mission_id < 0 || idx < 0 || group < 0 {
            return (0, 0);
        }
        let Some(mission) = self.missions.get(&(world, mission_id)) else {
            return (0, 0);
        };
        let older = if idx == 0 {
            mission.players.as_slice()
        } else {
            match mission.player_slot(idx) {
                Some(prev) if prev.alive => &mission.players[..idx as usize - 1],
                _ => return (0, 0),
            }
        };
        older
            .iter()
            .rev()
            .find(|p| p.alive && (group == 0 || p.group == group))
            .map_or((0, 0), |p| (p.data_index, p.player_index))
    }

    pub fn player_count(&self, world: i32, mission_id: i32, group: i32) -> u64 {
        if mission_id < 0 || group < 0 {
            return 0;
        }
        let Some(mission) = self.missions.get(&(world, mission_id)) else {
            return 0;
        };
        mission
            .players
            .iter()
            .filter(|p| p.alive && (group == 0 || p.group == group))
            .count() as u64
    }

    pub fn close_mission(&mut self, world: i32, mission_id: i32) -> bool {
        self.missions.remove(&(world, mission_id)).is_some()
    }

    pub fn recipients(&self, world: i32, mission_id: i32) -> Vec<u64> {
        self.missions
            .get(&(world, mission_id))
            .map(|m| {
                let mut seen = HashSet::new();
                m.players
                    .iter()
                    .filter(|p| p.alive && seen.insert(p.player_index))
                    .map(|p| p.player_index)
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn recipients_group(&self, world: i32, mission_id: i32, group: i32) -> Vec<u64> {
        if group < 0 {
            return Vec::new();
        }
        self.missions
            .get(&(world, mission_id))
            .map(|m| {
                let mut seen = HashSet::new();
                m.players
                    .iter()
                    .filter(|p| p.alive && p.group == group && seen.insert(p.player_index))
                    .map(|p| p.player_index)
                    .collect()
            })
            .unwrap_or_default()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddNpcRequest {
    pub id: u32,
    pub template: i32,
    pub level: i32,
    pub world: i32,
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug)]
pub struct ScriptPlayerView {
    pub name: String,
    pub world: i32,
    pub x: i32,
    pub y: i32,
    pub stats: CharacterStats,
    pub now: u64,
}

#[derive(Clone, Debug, Default)]
pub struct ScriptOutcome {
    pub dialog: Option<LuaDialog>,
    pub messages: Vec<String>,
    pub skills_changed: bool,
    pub warped: Option<(i32, i32, i32)>,
    pub sale: Option<i32>,
    pub bag_changed: bool,
    pub mission_messages: Vec<(i32, i32, String)>,
    /// Recipient player-index snapshots captured when each `Msg2MSAll` ran.
    pub mission_message_targets: Vec<Vec<u64>>,
    /// `Msg2MSGroup`: (world, mission id, group id, text).
    pub mission_group_messages: Vec<(i32, i32, i32, String)>,
    /// Recipient player-index snapshots captured when each `Msg2MSGroup` ran.
    pub mission_group_targets: Vec<Vec<u64>>,
    /// Server-wide news pushed by `AddGlobalCountNews`.
    pub global_news: Vec<String>,
    /// `SetLogoutRV` calls aimed at another online role: (account, character id, value).
    pub logout_rv_writes: Vec<(String, i64, i32)>,
    pub added_npcs: Vec<AddNpcRequest>,
    pub revive_all_worlds: Vec<i32>,
    /// `SetPropState([state])`: `Some(true)` hides a Prop or opens a Box, `Some(false)` shows a Prop or closes a Box.
    pub prop_hidden: Option<bool>,
    /// `OpenBox()`: original `LuaOpenBox` ignores arguments and sends `s2c_openstorebox` to the client.
    pub open_box: bool,
}

#[derive(Clone, Copy)]
pub struct ItemGrantEnv<'a> {
    pub catalog: &'a ItemCatalog,
    pub next_uid: &'a AtomicU32,
}

pub struct ScriptWorldEnv<'a> {
    pub missions: &'a mut MissionState,
    pub mission_id: i32,
    pub npc_templates: Option<&'a NpcTemplateTable>,
    pub next_npc_id: Option<&'a AtomicU32>,
}

struct ScriptCtx<'a> {
    lib: &'static LuaLib,
    items: Option<ItemGrantEnv<'a>>,
    root: &'a DataRoot,
    tables: &'a PlayerTables,
    loaded_worlds: &'a HashMap<i32, (i32, i32)>,
    included: HashSet<String>,
    script_path: String,
    player: &'a mut ScriptPlayerView,
    outcome: ScriptOutcome,
    prepaid: i32,
    missions: &'a mut MissionState,
    mission_id: i32,
    mission_world: i32,
    self_index: Option<i64>,
    npc_templates: Option<&'a NpcTemplateTable>,
    next_npc_id: Option<&'a AtomicU32>,
    mission_call_depth: usize,
    closing: HashSet<(i32, i32)>,
}

const MAX_MISSION_CALL_DEPTH: usize = 8;

unsafe fn ctx_ptr<'a>(l: *mut c_void) -> Option<*mut ScriptCtx<'a>> {
    let lib = lua_lib().ok()?;
    let top = (lib.gettop)(l);
    (lib.getglobal)(l, CTX_GLOBAL.as_ptr() as *const c_char);
    let ptr = (lib.touserdata)(l, -1) as *mut ScriptCtx<'a>;
    (lib.settop)(l, top);
    (!ptr.is_null()).then_some(ptr)
}

unsafe fn get_ctx<'a>(l: *mut c_void) -> Option<&'a mut ScriptCtx<'a>> {
    ctx_ptr(l).map(|ptr| &mut *ptr)
}

enum ScriptTarget {
    Caller,
    Other {
        index: i64,
        account: String,
        character_id: i64,
    },
    Nobody,
}

unsafe fn script_target(ctx: &ScriptCtx<'_>, l: *mut c_void) -> ScriptTarget {
    let unresolved = if ctx.mission_call_depth > 0 {
        ScriptTarget::Nobody
    } else {
        ScriptTarget::Caller
    };
    let Some(index) = global_player_index(ctx.lib, l) else {
        return unresolved;
    };
    if Some(index) == ctx.self_index {
        return ScriptTarget::Caller;
    }
    match ctx.missions.directory.get(index) {
        Some(player) => ScriptTarget::Other {
            index,
            account: player.account.clone(),
            character_id: player.character_id,
        },
        None if ctx.missions.directory.is_released(index) => ScriptTarget::Nobody,
        None => unresolved,
    }
}

unsafe fn global_named_number(lib: &LuaLib, l: *mut c_void, name: &str) -> Option<i64> {
    let cname = CString::new(name).ok()?;
    let top = (lib.gettop)(l);
    (lib.getglobal)(l, cname.as_ptr() as *const c_char);
    let ty = (lib.lua_type)(l, -1);
    let mut ok: c_int = 0;
    let value = if ty == LUA_TNUMBER {
        (lib.tointegerx)(l, -1, &mut ok)
    } else {
        0
    };
    (lib.settop)(l, top);
    (ok != 0).then_some(value)
}

unsafe fn resolve_mission_world(ctx: &ScriptCtx<'_>, l: *mut c_void) -> i32 {
    let Some(slot) = global_named_number(ctx.lib, l, "SubWorld") else {
        return ctx.mission_world;
    };
    let slot = i32::try_from(slot).unwrap_or(-1);
    if slot <= 0 || slot >= 80 {
        return ctx.mission_world;
    }
    ctx.tables
        .world_id_by_slot
        .get(&slot)
        .copied()
        .unwrap_or(ctx.mission_world)
}

fn write_target(ctx: &mut ScriptCtx<'_>, account: String, character_id: i64, op: TargetOp) {
    ctx.missions.target_writes.push(TargetWrite {
        account,
        character_id,
        op,
    });
}

unsafe fn run_mission_function(
    ctx: *mut ScriptCtx<'_>,
    mission_id: i32,
    func: &str,
    arg: i64,
    player_index: Option<i64>,
) {
    let (root, script) = {
        let c = &*ctx;
        let Some(script) = c.tables.mission_scripts.get(&mission_id).cloned() else {
            eprintln!("mission {mission_id} has no missions.txt script; {func} skipped");
            return;
        };
        if c.mission_call_depth >= MAX_MISSION_CALL_DEPTH {
            eprintln!("mission {mission_id} {func}: nesting limit reached; skipped");
            return;
        }
        (c.root, script)
    };
    let code = match root.read_text(&script) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("mission {mission_id} {func}: read {script}: {e}");
            return;
        }
    };
    let st = match LuaState::new() {
        Ok(st) => st,
        Err(e) => {
            eprintln!("mission {mission_id} {func}: {e}");
            return;
        }
    };
    register_jx_api(&st);
    (st.lib.pushlightuserdata)(st.ptr, ctx.cast());
    (st.lib.setglobal)(st.ptr, CTX_GLOBAL.as_ptr() as *const c_char);
    if let Some(index) = player_index {
        (st.lib.pushinteger)(st.ptr, index);
        (st.lib.setglobal)(st.ptr, b"PlayerIndex\0".as_ptr() as *const c_char);
    }
    let (included, outer_mission_id, outer_script_path) = {
        let c = &mut *ctx;
        c.mission_call_depth += 1;
        let key = script.trim().replace('/', "\\").to_ascii_lowercase();
        (
            std::mem::replace(&mut c.included, HashSet::from([key])),
            std::mem::replace(&mut c.mission_id, mission_id),
            std::mem::replace(&mut c.script_path, script.clone()),
        )
    };
    let result = st.exec_chunk(&script, &code).and_then(|()| {
        let cfn = CString::new(func).map_err(|_| "invalid function name".to_string())?;
        if (st.lib.getglobal)(st.ptr, cfn.as_ptr()) != LUA_TFUNCTION {
            (st.lib.settop)(st.ptr, -2);
            return Ok(());
        }
        (st.lib.pushinteger)(st.ptr, arg);
        if (st.lib.pcallk)(st.ptr, 1, 0, 0, 0, ptr::null()) != 0 {
            return Err(pop_err(st.lib, st.ptr));
        }
        Ok(())
    });
    if let Err(e) = result {
        eprintln!("mission {mission_id} {func} in {script}: {e}");
    }
    let c = &mut *ctx;
    c.mission_call_depth -= 1;
    c.included = included;
    c.script_path = outer_script_path;
    c.mission_id = outer_mission_id;
}

macro_rules! lua_cb {
    ($name:ident, |$ctx:ident, $lib:ident, $l:ident| $body:block) => {
        unsafe extern "C" fn $name(l: *mut c_void) -> c_int {
            match catch_unwind(AssertUnwindSafe(|| {
                let Some($ctx) = get_ctx(l) else {
                    return 0;
                };
                let $lib = $ctx.lib;
                let $l = l;
                $body
            })) {
                Ok(n) => n,
                Err(_) => 0,
            }
        }
    };
}

fn split_opt(raw: &str) -> (String, String) {
    match raw.split_once('/') {
        Some((label, cb)) => (label.trim().to_string(), cb.trim().to_string()),
        None => (raw.trim().to_string(), String::new()),
    }
}

fn item_display_name(tables: &PlayerTables, name: &str) -> String {
    let is_han = |s: &str| {
        s.chars().any(|c| {
            ('\u{4e00}'..='\u{9fff}').contains(&c) || ('\u{3400}'..='\u{4dbf}').contains(&c)
        })
    };
    if let Some(translated) = tables.item_names.get(name) {
        if !translated.is_empty() && !is_han(translated) {
            return translated.to_string();
        }
    }
    let translated = tables.vi.translate(name);
    if is_han(&translated) {
        tables.item_names.display(name)
    } else {
        translated
    }
}

fn translate_option(vi: &ViOverlay, raw: &str) -> (String, String) {
    let (label, callback) = split_opt(raw);
    if let Some(full) = vi.get(raw.trim()) {
        let (full_label, full_callback) = split_opt(full);
        if full_callback == callback && !full_label.is_empty() {
            return (full_label, callback);
        }
    }
    let translated = vi.translate(&label);
    if translated.contains('/') {
        return (label, callback);
    }
    (translated, callback)
}

unsafe fn say_id_text(tables: &PlayerTables, lib: &LuaLib, l: *mut c_void) -> Option<String> {
    if (lib.lua_type)(l, 1) != LUA_TNUMBER {
        return None;
    }
    let mut ok: c_int = 0;
    let value = (lib.tonumberx)(l, 1, &mut ok);
    if ok == 0 || !value.is_finite() || value.fract() != 0.0 || value.abs() > 9.0e15 {
        return None;
    }
    tables.string_ids.get(value as i64).map(str::to_string)
}

lua_cb!(cb_say, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    let id_text = say_id_text(ctx.tables, lib, l);
    let Some(text) = read_str(lib, l, 1) else {
        return 0;
    };
    let text = id_text.unwrap_or(text);
    let text = ctx.tables.vi.translate(&text);
    let mut count: i64 = 0;
    if top >= 2 {
        count = (lib.tointegerx)(l, 2, ptr::null_mut());
    }
    let mut options = Vec::new();
    if count > 0 && top >= 3 {
        if (lib.lua_type)(l, 3) == LUA_TTABLE {
            let tlen = (lib.rawlen)(l, 3) as i64;
            let n = count.min(tlen);
            for i in 1..=n {
                (lib.geti)(l, 3, i);
                if let Some(opt) = read_str(lib, l, -1) {
                    options.push(translate_option(&ctx.tables.vi, &opt));
                }
                (lib.settop)(l, top);
            }
        } else {
            let available = (top - 2) as i64;
            let n = count.min(available);
            for i in 0..n {
                if let Some(opt) = read_str(lib, l, 3 + i as c_int) {
                    options.push(translate_option(&ctx.tables.vi, &opt));
                }
            }
        }
    }
    ctx.outcome.dialog = Some(LuaDialog::Select { text, options });
    0
});

lua_cb!(cb_talk, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    if top < 3 {
        return 0;
    }
    let count = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0);
    let callback = read_str(lib, l, 2).unwrap_or_default();
    let n = count.min((top - 2) as i64);
    let mut pages = Vec::new();
    for i in 0..n {
        if let Some(page) = read_str(lib, l, 3 + i as c_int) {
            pages.push(ctx.tables.vi.translate(&page));
        }
    }
    if !pages.is_empty() {
        ctx.outcome.dialog = Some(LuaDialog::Talk { pages, callback });
    }
    0
});

lua_cb!(cb_msg2player, |ctx, lib, l| {
    if let Some(msg) = read_str(lib, l, 1) {
        if !msg.trim().is_empty() {
            ctx.outcome.messages.push(ctx.tables.vi.translate(&msg));
        }
    }
    0
});

lua_cb!(cb_get_faction, |ctx, lib, l| {
    push_str(lib, l, &ctx.player.stats.faction);
    1
});

lua_cb!(cb_set_faction, |ctx, lib, l| {
    let name = read_str(lib, l, 1).unwrap_or_default();
    ctx.player.stats.faction = name.trim().to_string();
    (lib.pushinteger)(l, 1);
    1
});

lua_cb!(cb_get_series, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.series as i64);
    1
});

lua_cb!(cb_get_level, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.level as i64);
    1
});

lua_cb!(cb_get_sex, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.sex as i64);
    1
});

lua_cb!(cb_get_lucky, |_ctx, lib, l| {
    if (lib.gettop)(l) >= 1 {
        let kind = int_arg(lib, l, 1) as i32;
        if !matches!(kind, 0 | 1 | 2) {
            (lib.pushnil)(l);
            return 1;
        }
    }
    (lib.pushinteger)(l, 0);
    1
});

lua_cb!(cb_get_camp, |ctx, lib, l| {
    let camp = match script_target(ctx, l) {
        ScriptTarget::Caller => Some(ctx.player.stats.camp),
        ScriptTarget::Other { index, .. } => ctx.missions.target_views.get(&index).map(|v| v.camp),
        ScriptTarget::Nobody => None,
    };
    match camp {
        Some(camp) => (lib.pushinteger)(l, i64::from(camp)),
        None => (lib.pushnil)(l),
    }
    1
});

lua_cb!(cb_get_cur_camp, |ctx, lib, l| {
    let camp = match script_target(ctx, l) {
        ScriptTarget::Caller => Some(ctx.player.stats.cur_camp),
        ScriptTarget::Other { index, .. } => ctx
            .missions
            .target_views
            .get(&index)
            .map(|v| v.cur_camp),
        ScriptTarget::Nobody => None,
    };
    match camp {
        Some(camp) => (lib.pushinteger)(l, i64::from(camp)),
        None => (lib.pushnil)(l),
    }
    1
});

lua_cb!(cb_set_camp, |ctx, lib, l| {
    ctx.player.stats.camp = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    0
});

lua_cb!(cb_set_cur_camp, |ctx, lib, l| {
    let value = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    match script_target(ctx, l) {
        ScriptTarget::Caller if value >= 0 => ctx.player.stats.cur_camp = value,
        ScriptTarget::Other { account, character_id, .. } if value >= 0 => {
            write_target(ctx, account, character_id, TargetOp::CurCamp(value));
        }
        _ => {}
    }
    0
});

lua_cb!(cb_set_rank, |ctx, lib, l| {
    ctx.player.stats.rank = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    0
});

lua_cb!(cb_get_task, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let val = match script_target(ctx, l) {
        ScriptTarget::Caller => ctx.player.stats.tasks.get(&id).copied().unwrap_or(0),
        ScriptTarget::Other { index, .. } => ctx
            .missions
            .target_views
            .get(&index)
            .and_then(|view| view.tasks.get(&id))
            .copied()
            .unwrap_or(0),
        ScriptTarget::Nobody => 0,
    };
    (lib.pushinteger)(l, val as i64);
    1
});

lua_cb!(cb_set_task, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let val = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    match script_target(ctx, l) {
        ScriptTarget::Caller => {
            ctx.player.stats.tasks.insert(id, val);
        }
        ScriptTarget::Other { index, account, character_id } => {
            if let Some(view) = ctx.missions.target_views.get_mut(&index) {
                view.tasks.insert(id, val);
            }
            write_target(ctx, account, character_id, TargetOp::Task(id, val));
        }
        ScriptTarget::Nobody => {}
    }
    0
});

lua_cb!(cb_get_task_temp, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let val = ctx.player.stats.task_temps.get(&id).copied().unwrap_or(0);
    (lib.pushinteger)(l, val as i64);
    1
});

lua_cb!(cb_set_task_temp, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let val = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    match script_target(ctx, l) {
        ScriptTarget::Caller => {
            ctx.player.stats.task_temps.insert(id, val);
        }
        ScriptTarget::Other { account, character_id, .. } => {
            write_target(ctx, account, character_id, TargetOp::TaskTemp(id, val));
        }
        ScriptTarget::Nobody => {}
    }
    0
});

lua_cb!(cb_get_cash, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.cash as i64);
    1
});

lua_cb!(cb_pay, |ctx, lib, l| {
    let amt = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if amt >= 0 && ctx.player.stats.cash >= amt {
        ctx.player.stats.cash -= amt;
        (lib.pushinteger)(l, 1);
    } else {
        (lib.pushinteger)(l, 0);
    }
    1
});

lua_cb!(cb_earn, |ctx, lib, l| {
    let amt = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if amt > 0 {
        ctx.player.stats.cash = ctx.player.stats.cash.saturating_add(amt);
    }
    0
});

fn resolve_skill_arg(ctx: &ScriptCtx<'_>, l: *mut c_void, idx: c_int) -> Option<u16> {
    unsafe {
        if (ctx.lib.lua_type)(l, idx) == LUA_TNUMBER {
            let id = (ctx.lib.tointegerx)(l, idx, ptr::null_mut());
            (1..=u16::MAX as i64).contains(&id).then_some(id as u16)
        } else {
            let name = read_str(ctx.lib, l, idx)?;
            ctx.tables.skill_id_by_name(&name)
        }
    }
}

lua_cb!(cb_add_magic, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    if top < 1 {
        return 0;
    }
    let Some(skill_id) = resolve_skill_arg(ctx, l, 1) else {
        return 0;
    };
    let level = if top >= 2 {
        (lib.tointegerx)(l, 2, ptr::null_mut()) as i32
    } else {
        0
    };
    ctx.player.stats.learn_magic(skill_id, level);
    ctx.outcome.skills_changed = true;
    0
});

lua_cb!(cb_del_magic, |ctx, _lib, l| {
    if let Some(skill_id) = resolve_skill_arg(ctx, l, 1) {
        ctx.player.stats.del_magic(skill_id);
        ctx.outcome.skills_changed = true;
    }
    0
});

lua_cb!(cb_have_magic, |ctx, lib, l| {
    let lv = resolve_skill_arg(ctx, l, 1)
        .map(|sid| ctx.player.stats.have_magic(sid))
        .unwrap_or(-1);
    (lib.pushinteger)(l, lv as i64);
    1
});

lua_cb!(cb_add_magic_point, |ctx, lib, l| {
    let pts = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    ctx.player.stats.skill_points = ctx.player.stats.skill_points.saturating_add(pts).max(0);
    0
});

fn refund_prepaid(ctx: &mut ScriptCtx<'_>) {
    if ctx.prepaid > 0 {
        ctx.player.stats.cash = ctx.player.stats.cash.saturating_add(ctx.prepaid);
    }
    ctx.prepaid = 0;
}

lua_cb!(cb_new_world, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    match script_target(ctx, l) {
        ScriptTarget::Caller => {}
        ScriptTarget::Nobody => {
            (lib.pushinteger)(l, 0);
            return 1;
        }
        ScriptTarget::Other { index, account, character_id } => {
            let mut moved = false;
            if top >= 3 && (1..=3).all(|i| (lib.lua_type)(l, i) == LUA_TNUMBER) {
                let wid = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
                let tx = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
                let ty = (lib.tointegerx)(l, 3, ptr::null_mut()) as i32;
                moved = ctx.loaded_worlds.contains_key(&wid);
                let op = if moved {
                    if let Some(view) = ctx.missions.target_views.get_mut(&index) {
                        view.world = wid;
                    }
                    TargetOp::Warp(wid, tx.saturating_mul(32), ty.saturating_mul(32))
                } else {
                    TargetOp::Message(format!(
                        "Bản đồ {wid} chưa được tải, tạm ở lại bản đồ hiện tại."
                    ))
                };
                write_target(ctx, account, character_id, op);
            }
            (lib.pushinteger)(l, i64::from(moved));
            return 1;
        }
    }
    if top < 3 || (1..=3).any(|i| (lib.lua_type)(l, i) != LUA_TNUMBER) {
        refund_prepaid(ctx);
        (lib.pushinteger)(l, 0);
        return 1;
    }
    let wid = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let tx = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let ty = (lib.tointegerx)(l, 3, ptr::null_mut()) as i32;
    let mps_x = tx.saturating_mul(32);
    let mps_y = ty.saturating_mul(32);
    if ctx.loaded_worlds.contains_key(&wid) {
        ctx.prepaid = 0;
        ctx.player.world = wid;
        ctx.player.x = mps_x;
        ctx.player.y = mps_y;
        ctx.outcome.warped = Some((wid, mps_x, mps_y));
        (lib.pushinteger)(l, 1);
    } else {
        refund_prepaid(ctx);
        ctx.outcome
            .messages
            .push(format!("Bản đồ {wid} chưa được tải, tạm ở lại bản đồ hiện tại."));
        (lib.pushinteger)(l, 0);
    }
    1
});

lua_cb!(cb_return_from_portal, |ctx, lib, l| {
    let (wid, rx, ry) = ctx.player.stats.return_pos;
    if wid != 0 && ctx.loaded_worlds.contains_key(&wid) {
        ctx.player.stats.return_pos = (0, 0, 0);
        ctx.player.stats.fight_state = 1;
        ctx.player.world = wid;
        ctx.player.x = rx;
        ctx.player.y = ry;
        ctx.outcome.warped = Some((wid, rx, ry));
        (lib.pushinteger)(l, 1);
    } else {
        (lib.pushinteger)(l, 0);
    }
    1
});

lua_cb!(cb_get_world_pos, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.world as i64);
    (lib.pushinteger)(l, (ctx.player.x / 32) as i64);
    (lib.pushinteger)(l, (ctx.player.y / 32) as i64);
    3
});

lua_cb!(cb_set_pos, |ctx, lib, l| {
    let tx = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let ty = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let mps_x = tx.saturating_mul(32);
    let mps_y = ty.saturating_mul(32);
    ctx.player.x = mps_x;
    ctx.player.y = mps_y;
    ctx.outcome.warped = Some((ctx.player.world, mps_x, mps_y));
    0
});

lua_cb!(cb_set_rev_pos, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    if top == 0 {
        return 0;
    }
    let target = script_target(ctx, l);
    let current_world = match &target {
        ScriptTarget::Caller => Some(ctx.player.world),
        ScriptTarget::Other { index, .. } => ctx.missions.target_views.get(index).map(|v| v.world),
        ScriptTarget::Nobody => return 0,
    };
    let rev_pos = if top == 1 {
        if (lib.lua_type)(l, 1) != LUA_TNUMBER {
            return 0;
        }
        let mut ok: c_int = 0;
        let idx = (lib.tointegerx)(l, 1, &mut ok);
        let Some(world) = current_world.filter(|_| ok != 0) else {
            return 0;
        };
        (world, idx as i32)
    } else {
        (
            (lib.tointegerx)(l, 1, ptr::null_mut()) as i32,
            (lib.tointegerx)(l, 2, ptr::null_mut()) as i32,
        )
    };
    match target {
        ScriptTarget::Caller => ctx.player.stats.rev_pos = rev_pos,
        ScriptTarget::Other { account, character_id, .. } => {
            write_target(ctx, account, character_id, TargetOp::RevPos(rev_pos.0, rev_pos.1));
        }
        ScriptTarget::Nobody => {}
    }
    0
});

lua_cb!(cb_get_fight_state, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.fight_state as i64);
    1
});

lua_cb!(cb_set_fight_state, |ctx, lib, l| {
    let value = i32::from((lib.tonumberx)(l, 1, ptr::null_mut()) != 0.0);
    match script_target(ctx, l) {
        ScriptTarget::Caller => ctx.player.stats.fight_state = value,
        ScriptTarget::Other { account, character_id, .. } => {
            write_target(ctx, account, character_id, TargetOp::FightState(value));
        }
        ScriptTarget::Nobody => {}
    }
    0
});

lua_cb!(cb_add_station, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    record_station(&mut ctx.player.stats.tasks, &ctx.tables.travel, id);
    0
});

lua_cb!(cb_add_termini, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    record_waypoint(&mut ctx.player.stats.tasks, &ctx.tables.travel, id);
    0
});

lua_cb!(cb_get_station_count, |ctx, lib, l| {
    (lib.pushinteger)(l, visited_stations(&ctx.player.stats.tasks).len() as i64);
    1
});

lua_cb!(cb_get_station, |ctx, lib, l| {
    if (lib.gettop)(l) < 2 {
        (lib.pushinteger)(l, 0);
        return 1;
    }
    let nth = (lib.tointegerx)(l, 1, ptr::null_mut());
    let cur = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let travel = &ctx.tables.travel;
    let found = nth
        .checked_sub(1)
        .and_then(|skip| usize::try_from(skip).ok())
        .and_then(|skip| {
            visited_stations(&ctx.player.stats.tasks)
                .into_iter()
                .filter(|&id| id != cur && travel.station_price(cur, id) > 0)
                .nth(skip)
        })
        .unwrap_or(0);
    (lib.pushinteger)(l, found as i64);
    1
});

lua_cb!(cb_get_station_name, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let name = ctx.tables.travel.station_name(id);
    push_str(lib, l, &ctx.tables.vi.translate(&name));
    1
});

lua_cb!(cb_get_price_to_station, |ctx, lib, l| {
    let from = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let to = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    (lib.pushinteger)(l, ctx.tables.travel.station_price(from, to) as i64);
    1
});

fn random_pick() -> usize {
    use std::time::{SystemTime, UNIX_EPOCH};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    (nanos ^ SEQ.fetch_add(0x9E37_79B9, Ordering::Relaxed)) as usize >> 3
}

unsafe fn push_point(lib: &LuaLib, l: *mut c_void, point: Option<MapPoint>) -> c_int {
    let Some(p) = point else {
        return 0;
    };
    (lib.pushinteger)(l, p.map_id as i64);
    (lib.pushinteger)(l, p.x as i64);
    (lib.pushinteger)(l, p.y as i64);
    3
}

lua_cb!(cb_get_station_pos, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    push_point(lib, l, ctx.tables.travel.station_pos(id, random_pick()))
});

lua_cb!(cb_get_way_point, |ctx, lib, l| {
    let nth = (lib.tointegerx)(l, 1, ptr::null_mut());
    let id = nth
        .checked_sub(1)
        .and_then(|i| usize::try_from(i).ok())
        .and_then(|i| visited_waypoints(&ctx.player.stats.tasks).get(i).copied())
        .unwrap_or(0);
    (lib.pushinteger)(l, id as i64);
    1
});

lua_cb!(cb_get_way_point_name, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let name = ctx.tables.travel.waypoint_name(id);
    push_str(lib, l, &ctx.tables.vi.translate(&name));
    1
});

lua_cb!(cb_get_way_point_pos, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let point = ctx
        .tables
        .travel
        .waypoint(id)
        .map(|w| w.point)
        .unwrap_or(MapPoint { map_id: 0, x: 0, y: 0 });
    push_point(lib, l, Some(point))
});

lua_cb!(cb_get_termini_fstate, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let state = ctx.tables.travel.waypoint(id).map_or(0, |w| w.fight_state);
    (lib.pushinteger)(l, state as i64);
    1
});

lua_cb!(cb_get_wharf_count, |ctx, lib, l| {
    let cur = if (lib.gettop)(l) >= 1 {
        (lib.tointegerx)(l, 1, ptr::null_mut()) as i32
    } else {
        0
    };
    (lib.pushinteger)(l, ctx.tables.travel.wharf_destinations(cur).len() as i64);
    1
});

lua_cb!(cb_get_wharf, |ctx, lib, l| {
    let cur = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let nth = (lib.tointegerx)(l, 2, ptr::null_mut());
    let id = nth
        .checked_sub(1)
        .and_then(|i| usize::try_from(i).ok())
        .and_then(|i| ctx.tables.travel.wharf_destinations(cur).get(i).copied())
        .unwrap_or(0);
    (lib.pushinteger)(l, id as i64);
    1
});

lua_cb!(cb_get_wharf_price, |ctx, lib, l| {
    let from = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let to = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    (lib.pushinteger)(l, ctx.tables.travel.wharf_price(from, to) as i64);
    1
});

lua_cb!(cb_get_wharf_name, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let name = ctx.tables.travel.wharf_name(id);
    push_str(lib, l, &ctx.tables.vi.translate(&name));
    1
});

lua_cb!(cb_get_wharf_pos, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    push_point(lib, l, ctx.tables.travel.wharf_pos(id, random_pick()))
});

lua_cb!(cb_pre_pay, |ctx, lib, l| {
    let amt = (lib.tointegerx)(l, 1, ptr::null_mut());
    if amt <= 0 || amt > i32::MAX as i64 {
        return 0;
    }
    let amt = amt as i32;
    if ctx.player.stats.cash >= amt {
        ctx.player.stats.cash -= amt;
        ctx.prepaid = ctx.prepaid.saturating_add(amt);
        (lib.pushinteger)(l, 1);
    } else {
        (lib.pushinteger)(l, 0);
    }
    1
});

lua_cb!(cb_add_event_item, |ctx, lib, l| {
    if let Some(name) = read_str(lib, l, 1) {
        let entry = ctx.player.stats.event_items.entry(name).or_insert(0);
        *entry += 1;
        (lib.pushinteger)(l, 1);
        return 1;
    }
    (lib.pushinteger)(l, 0);
    1
});

unsafe fn read_add_item_args(
    lib: &LuaLib,
    l: *mut c_void,
    top: c_int,
) -> Option<(i32, i32, i32, i32, i32, i32, [i32; 6])> {
    if top < 4 {
        return None;
    }
    let arg = |i: c_int| (lib.tointegerx)(l, i, ptr::null_mut()) as i32;
    let genre = arg(1);
    if !matches!(genre, 0 | 1) {
        return None;
    }
    let detail = arg(2);
    let particular = arg(3);
    let level = arg(4);
    let series = if top >= 5 { arg(5) } else { 0 };
    if !(0..=9).contains(&detail)
        || !(0..=255).contains(&particular)
        || !(0..=4).contains(&series)
    {
        return None;
    }
    let luck = if top >= 6 { arg(6) } else { 0 };
    let mut item_levels = [0i32; 6];
    if top >= 7 {
        if top >= 12 {
            for (i, slot) in item_levels.iter_mut().enumerate() {
                *slot = arg(7 + i as c_int);
            }
        } else {
            item_levels = [arg(7); 6];
        }
    }
    Some((genre, detail, particular, level, series, luck, item_levels))
}

lua_cb!(cb_add_item, |ctx, lib, l| {
    if (lib.lua_type)(l, 1) != LUA_TNUMBER {
        if let Some(name) = read_str(lib, l, 1) {
            let entry = ctx.player.stats.event_items.entry(name).or_insert(0);
            *entry += 1;
            (lib.pushinteger)(l, 1);
            return 1;
        }
        (lib.pushinteger)(l, 0);
        return 1;
    }
    let top = (lib.gettop)(l);
    let granted = (|| {
        let env = ctx.items?;
        let (genre, detail, particular, level, series, luck, item_levels) =
            read_add_item_args(lib, l, top)?;
        let tpl_idx = env.catalog.find_template_in_genre(
            genre,
            detail as u8,
            particular as u8,
            level,
        )?;
        if ctx.player.stats.bag.len() >= BAG_CAPACITY {
            let name = item_display_name(ctx.tables, &env.catalog.templates[tpl_idx].name);
            let msg = format!("Hành trang đã đầy, không nhận được [{name}].");
            ctx.outcome.messages.push(ctx.tables.vi.translate(&msg));
            return None;
        }
        let uid = env.next_uid.fetch_add(1, Ordering::Relaxed);
        let item = env.catalog.make_add_item(
            tpl_idx,
            uid,
            series as u8,
            luck,
            item_levels,
            random_pick() as u64,
        )?;
        let shown = item_display_name(ctx.tables, &item.name);
        let msg = format!("Bạn nhận được [{shown}].");
        ctx.outcome.messages.push(ctx.tables.vi.translate(&msg));
        ctx.player.stats.bag.push(item);
        ctx.outcome.bag_changed = true;
        Some(())
    })();
    (lib.pushinteger)(l, i64::from(granted.is_some()));
    1
});

lua_cb!(cb_del_item, |ctx, lib, l| {
    if let Some(name) = read_str(lib, l, 1) {
        if let Some(v) = ctx.player.stats.event_items.get_mut(&name) {
            if *v > 0 {
                *v -= 1;
                (lib.pushinteger)(l, 1);
                return 1;
            }
        }
    }
    (lib.pushinteger)(l, 0);
    1
});

lua_cb!(cb_have_item, |ctx, lib, l| {
    let cnt = read_str(lib, l, 1)
        .and_then(|name| ctx.player.stats.event_items.get(&name).copied())
        .unwrap_or(0);
    (lib.pushinteger)(l, cnt as i64);
    1
});

lua_cb!(cb_get_item_count, |ctx, lib, l| {
    let is_name = (lib.lua_type)(l, 1) == LUA_TSTRING;
    let Some(key) = read_str(lib, l, 1) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    let held = |k: &str| i64::from(ctx.player.stats.event_items.get(k).copied().unwrap_or(0));
    let cnt = if is_name {
        let id = ctx.root.read_text(r"\settings\item\questkey.txt").ok().and_then(|txt| {
            let tab = jx_data::TabFile::parse(&txt);
            let row = (2..=tab.height()).find(|&row| tab.get(row, "名称") == Some(key.as_str()))?;
            Some(tab.get(row, "具体类别")?.trim().parse::<i32>().ok()?.to_string())
        });
        match id {
            Some(id) if id != key => held(&key) + held(&id),
            Some(_) => held(&key),
            None => 0,
        }
    } else {
        held(&key)
    };
    (lib.pushinteger)(l, cnt);
    1
});

fn byte_shift(number: i32) -> Option<u32> {
    (1..=4).contains(&number).then(|| (number as u32 - 1) * 8)
}

lua_cb!(cb_get_byte, |_ctx, lib, l| {
    let value = int_arg(lib, l, 1) as i32;
    let byte = byte_shift(int_arg(lib, l, 2) as i32).map_or(0, |shift| (value & (0xff_i32 << shift)) >> shift);
    (lib.pushinteger)(l, i64::from(byte));
    1
});

lua_cb!(cb_set_byte, |_ctx, lib, l| {
    let value = int_arg(lib, l, 1) as i32;
    let byte = (int_arg(lib, l, 3) as i32) & 0xff;
    let result = byte_shift(int_arg(lib, l, 2) as i32)
        .map_or(value, |shift| (value & !(0xff_i32 << shift)) | (byte << shift));
    (lib.pushinteger)(l, i64::from(result));
    1
});

lua_cb!(cb_add_note, |_ctx, _lib, _l| {
    0
});

lua_cb!(cb_sale, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    ctx.outcome.sale = Some(id);
    0
});

lua_cb!(cb_open_box, |ctx, _lib, _l| {
    ctx.outcome.open_box = true;
    0
});

lua_cb!(cb_set_prop_state, |ctx, lib, l| {
    let hidden = if (lib.gettop)(l) >= 1 {
        (lib.tointegerx)(l, 1, ptr::null_mut()) != 0
    } else {
        true
    };
    ctx.outcome.prop_hidden = Some(hidden);
    0
});

lua_cb!(cb_set_timer, |ctx, lib, l| {
    if (lib.gettop)(l) < 2 {
        return 0;
    }
    let frames = (lib.tonumberx)(l, 1, ptr::null_mut()) as i64 as i32;
    let id = (lib.tonumberx)(l, 2, ptr::null_mut()) as i64 as i32;
    if frames <= 0 || id <= 0 {
        return 0;
    }
    ctx.player.stats.timer = Some(crate::player::RoleTimer {
        id,
        interval: frames as u32,
        deadline: ctx.player.now + frames as u64,
    });
    0
});

lua_cb!(cb_stop_timer, |ctx, _lib, _l| {
    ctx.player.stats.timer = None;
    0
});

lua_cb!(cb_get_rest_time, |ctx, lib, l| {
    let rest = ctx
        .player
        .stats
        .timer
        .map_or(0, |t| t.rest(ctx.player.now));
    (lib.pushinteger)(l, rest as i64);
    1
});

lua_cb!(cb_get_timer_id, |ctx, lib, l| {
    let id = ctx.player.stats.timer.map_or(0, |t| t.id);
    (lib.pushinteger)(l, i64::from(id));
    1
});

unsafe fn int_arg(lib: &LuaLib, l: *mut c_void, idx: c_int) -> i64 {
    (lib.tonumberx)(l, idx, ptr::null_mut()) as i64
}

lua_cb!(cb_get_mission_v, |ctx, lib, l| {
    if (lib.gettop)(l) < 1 {
        (lib.pushinteger)(l, 0);
        return 1;
    }
    let value_id = int_arg(lib, l, 1) as i32;
    let world = ctx.mission_world;
    let value = ctx.missions.get_value(world, ctx.mission_id, value_id);
    (lib.pushinteger)(l, value as i64);
    1
});

lua_cb!(cb_set_mission_v, |ctx, lib, l| {
    if (lib.gettop)(l) < 2 {
        return 0;
    }
    let value_id = int_arg(lib, l, 1) as i32;
    let value = int_arg(lib, l, 2) as i32;
    if value_id < 0 {
        return 0;
    }
    let world = ctx.mission_world;
    ctx.missions.set_value(world, ctx.mission_id, value_id, value);
    0
});

lua_cb!(cb_start_mission_timer, |ctx, lib, l| {
    if (lib.gettop)(l) < 3 {
        return 0;
    }
    let mission_id = int_arg(lib, l, 1) as i32;
    let timer_id = int_arg(lib, l, 2) as i32;
    let frames = int_arg(lib, l, 3);
    if mission_id < 0 || timer_id < 0 || frames < 0 {
        return 0;
    }
    if frames > 0 {
        let world = ctx.mission_world;
        let now = ctx.player.now;
        ctx.missions
            .start_timer(world, mission_id, timer_id, frames as u32, now);
    }
    0
});

lua_cb!(cb_stop_mission_timer, |ctx, lib, l| {
    if (lib.gettop)(l) < 2 {
        return 0;
    }
    let mission_id = int_arg(lib, l, 1) as i32;
    let timer_id = int_arg(lib, l, 2) as i32;
    if mission_id < 0 || timer_id < 0 {
        return 0;
    }
    let world = ctx.mission_world;
    ctx.missions.stop_timer(world, mission_id, timer_id);
    0
});

lua_cb!(cb_get_ms_rest_time, |ctx, lib, l| {
    let mut rest = 0u64;
    if (lib.gettop)(l) >= 2 {
        let mission_id = int_arg(lib, l, 1) as i32;
        let timer_id = int_arg(lib, l, 2) as i32;
        if mission_id >= 0 && timer_id >= 0 {
            let world = ctx.mission_world;
            rest = ctx.missions
                .timer_rest(world, mission_id, timer_id, ctx.player.now);
        }
    }
    (lib.pushinteger)(l, rest as i64);
    1
});

unsafe extern "C" fn cb_close_mission(l: *mut c_void) -> c_int {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let Some(ctx) = ctx_ptr(l) else {
            return;
        };
        let (world, mission_id) = {
            let c = &mut *ctx;
            if (c.lib.gettop)(l) < 1 {
                return;
            }
            let key = (c.mission_world, int_arg(c.lib, l, 1) as i32);
            if key.1 < 0 || !c.missions.contains_mission(key.0, key.1) || !c.closing.insert(key) {
                return;
            }
            key
        };
        run_mission_function(ctx, mission_id, "EndMission", 0, None);
        let c = &mut *ctx;
        c.closing.remove(&(world, mission_id));
        c.missions.close_mission(world, mission_id);
    }));
    0
}

lua_cb!(cb_game_over, |ctx, _lib, _l| {
    let mission_id = ctx.mission_id;
    let world = ctx.mission_world;
    ctx.missions.close_mission(world, mission_id);
    0
});

unsafe extern "C" fn cb_open_mission(l: *mut c_void) -> c_int {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let Some(ctx) = ctx_ptr(l) else {
            return;
        };
        let mission_id = {
            let c = &mut *ctx;
            if (c.lib.gettop)(l) < 1 {
                return;
            }
            int_arg(c.lib, l, 1) as i32
        };
        if mission_id < 0 {
            return;
        }
        let world = resolve_mission_world(&*ctx, l);
        if (*ctx).missions.contains_mission(world, mission_id) {
            return;
        }
        (*ctx).missions.mission_mut(world, mission_id);
        let previous_world = (*ctx).mission_world;
        (*ctx).mission_world = world;
        run_mission_function(ctx, mission_id, "InitMission", 0, None);
        (*ctx).mission_world = previous_world;
    }));
    0
}

unsafe extern "C" fn cb_run_mission(l: *mut c_void) -> c_int {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let Some(ctx) = ctx_ptr(l) else {
            return;
        };
        let mission_id = {
            let c = &mut *ctx;
            if (c.lib.gettop)(l) < 1 {
                return;
            }
            int_arg(c.lib, l, 1) as i32
        };
        if mission_id < 0 {
            return;
        }
        let world = resolve_mission_world(&*ctx, l);
        if !(*ctx).missions.contains_mission(world, mission_id) {
            return;
        }
        let previous_world = (*ctx).mission_world;
        (*ctx).mission_world = world;
        run_mission_function(ctx, mission_id, "RunMission", 0, None);
        (*ctx).mission_world = previous_world;
    }));
    0
}

lua_cb!(cb_sub_world_id_to_idx, |ctx, lib, l| {
    let slot = if (lib.gettop)(l) < 1 {
        -1
    } else {
        let id = int_arg(lib, l, 1) as i32;
        ctx.tables.world_slot_by_id.get(&id).copied().unwrap_or(-1)
    };
    (lib.pushinteger)(l, i64::from(slot));
    1
});

lua_cb!(cb_get_glb_value, |ctx, lib, l| {
    let value = if (lib.gettop)(l) < 1 {
        0
    } else {
        let index = int_arg(lib, l, 1) as i32;
        ctx.missions.get_global_value(index)
    };
    (lib.pushinteger)(l, i64::from(value));
    1
});

lua_cb!(cb_set_glb_value, |ctx, lib, l| {
    if (lib.gettop)(l) < 2 {
        return 0;
    }
    let index = int_arg(lib, l, 1) as i32;
    let value = int_arg(lib, l, 2) as i32;
    ctx.missions.set_global_value(index, value);
    0
});

lua_cb!(cb_get_pm_param, |ctx, lib, l| {
    let value = if (lib.gettop)(l) < 3 {
        0
    } else {
        let mission_id = int_arg(lib, l, 1) as i32;
        let data_index = int_arg(lib, l, 2) as i32;
        let param_id = int_arg(lib, l, 3) as i32;
        ctx.missions
            .get_player_param(ctx.mission_world, mission_id, data_index, param_id)
    };
    (lib.pushinteger)(l, i64::from(value));
    1
});

lua_cb!(cb_set_pm_param, |ctx, lib, l| {
    if (lib.gettop)(l) < 4 {
        return 0;
    }
    let mission_id = int_arg(lib, l, 1) as i32;
    let data_index = int_arg(lib, l, 2) as i32;
    let param_id = int_arg(lib, l, 3) as i32;
    let value = int_arg(lib, l, 4) as i32;
    ctx.missions
        .set_player_param(ctx.mission_world, mission_id, data_index, param_id, value);
    0
});

lua_cb!(cb_pidx2msdidx, |ctx, lib, l| {
    let mut data_index = 0;
    if (lib.gettop)(l) >= 2 {
        let mission_id = int_arg(lib, l, 1) as i32;
        let player_index = int_arg(lib, l, 2);
        data_index = ctx
            .missions
            .player_data_index(ctx.mission_world, mission_id, player_index);
    }
    (lib.pushinteger)(l, i64::from(data_index));
    1
});

lua_cb!(cb_msg2ms_all, |ctx, lib, l| {
    if (lib.gettop)(l) < 2 {
        return 0;
    }
    let mission_id = int_arg(lib, l, 1) as i32;
    if mission_id < 0 {
        return 0;
    }
    let Some(raw) = read_str(lib, l, 2) else {
        return 0;
    };
    if raw.is_empty() {
        return 0;
    }
    let world = ctx.mission_world;
    if ctx.missions.mission(world, mission_id).is_none() {
        return 0;
    }
    let targets = ctx.missions.recipients(world, mission_id);
    let text = ctx.tables.vi.translate(&raw);
    ctx.outcome.mission_messages.push((world, mission_id, text));
    ctx.outcome.mission_message_targets.push(targets);
    0
});

lua_cb!(cb_get_next_player, |ctx, lib, l| {
    if (lib.gettop)(l) < 2 {
        (lib.pushinteger)(l, 0);
        (lib.pushinteger)(l, 0);
        return 2;
    }
    let mission_id = int_arg(lib, l, 1) as i32;
    let idx = int_arg(lib, l, 2) as i32;
    let group = if (lib.gettop)(l) >= 3 {
        int_arg(lib, l, 3) as i32
    } else {
        0
    };
    let world = ctx.mission_world;
    let (next_idx, player_index) = if mission_id < 0 || idx < 0 || group < 0 {
        (0, 0)
    } else {
        ctx.missions.next_player(world, mission_id, idx, group)
    };
    (lib.pushinteger)(l, next_idx as i64);
    (lib.pushinteger)(l, player_index as i64);
    2
});

lua_cb!(cb_get_ms_player_count, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    let count = if top < 1 {
        0
    } else {
        let mission_id = int_arg(lib, l, 1) as i32;
        let group = if top >= 2 {
            int_arg(lib, l, 2) as i32
        } else {
            0
        };
        if mission_id < 0 || group < 0 {
            0
        } else {
            let world = ctx.mission_world;
            ctx.missions.player_count(world, mission_id, group)
        }
    };
    (lib.pushinteger)(l, count as i64);
    1
});

unsafe fn mission_player_args(lib: &LuaLib, l: *mut c_void) -> Option<(i32, i64, i32)> {
    let top = (lib.gettop)(l);
    if top < 2 {
        return None;
    }
    let mission_id = int_arg(lib, l, 1) as i32;
    let (index, group) = if top >= 3 {
        (int_arg(lib, l, 2), int_arg(lib, l, 3) as i32)
    } else {
        (global_player_index(lib, l).unwrap_or(0), int_arg(lib, l, 2) as i32)
    };
    (mission_id >= 0 && index > 0 && group >= 0).then_some((mission_id, index, group))
}

lua_cb!(cb_add_ms_player, |ctx, lib, l| {
    if let Some((mission_id, index, group)) = mission_player_args(lib, l) {
        ctx.missions
            .add_online_player(ctx.mission_world, mission_id, index, group);
    }
    0
});

unsafe extern "C" fn cb_del_ms_player(l: *mut c_void) -> c_int {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let Some(ctx) = ctx_ptr(l) else {
            return;
        };
        let (mission_id, index) = {
            let c = &mut *ctx;
            let Some((mission_id, index, _)) = mission_player_args(c.lib, l) else {
                return;
            };
            if !c.missions.remove_player(c.mission_world, mission_id, index) || mission_id == 0 {
                return;
            }
            (mission_id, index)
        };
        run_mission_function(ctx, mission_id, "OnLeave", index, Some(index));
    }));
    0
}

lua_cb!(cb_get_ms_idx_group, |ctx, lib, l| {
    let mut group = 0;
    if (lib.gettop)(l) >= 2 {
        let mission_id = int_arg(lib, l, 1) as i32;
        let data_index = int_arg(lib, l, 2) as i32;
        if mission_id >= 0 && data_index > 0 {
            group = ctx.missions.player_group(ctx.mission_world, mission_id, data_index);
        }
    }
    (lib.pushinteger)(l, i64::from(group));
    1
});

lua_cb!(cb_put_message, |ctx, lib, l| {
    if let Some(msg) = read_str(lib, l, 1) {
        if !msg.trim().is_empty() {
            ctx.outcome.messages.push(ctx.tables.vi.translate(&msg));
        }
    }
    0
});

unsafe fn global_player_index(lib: &LuaLib, l: *mut c_void) -> Option<i64> {
    let cname = CString::new("PlayerIndex").unwrap();
    let top = (lib.gettop)(l);
    (lib.getglobal)(l, cname.as_ptr() as *const c_char);
    let ty = (lib.lua_type)(l, -1);
    let mut ok: c_int = 0;
    let value = if ty == LUA_TNUMBER {
        (lib.tointegerx)(l, -1, &mut ok)
    } else {
        0
    };
    (lib.settop)(l, top);
    (ok != 0 && value > 0).then_some(value)
}

lua_cb!(cb_get_name, |ctx, lib, l| {
    let name = match global_player_index(lib, l) {
        None => String::new(),
        Some(index) => match script_target(ctx, l) {
            ScriptTarget::Caller => ctx.player.name.clone(),
            ScriptTarget::Other { .. } => ctx
                .missions
                .directory
                .get(index)
                .map_or_else(String::new, |p| p.name.clone()),
            ScriptTarget::Nobody => String::new(),
        },
    };
    push_str(lib, l, &name);
    1
});

lua_cb!(cb_set_death_script, |ctx, lib, l| {
    let index = match global_player_index(lib, l) {
        Some(index) => index,
        None => return 0,
    };
    let raw = read_str(lib, l, 1).unwrap_or_default();
    let script = if raw.trim().is_empty() { String::new() } else { raw };
    if Some(index) == ctx.self_index {
        ctx.player.stats.death_script = script;
    } else if let Some(player) = ctx.missions.directory.get(index).cloned() {
        write_target(ctx, player.account, player.character_id, TargetOp::DeathScript(script));
    }
    0
});

lua_cb!(cb_npc_idx_to_pidx, |ctx, lib, l| {
    let mut result = 0i64;
    if (lib.gettop)(l) >= 1 {
        let raw = (lib.tonumberx)(l, 1, ptr::null_mut());
        if raw.is_finite() && raw > 0.0 && raw < f64::from(MAX_NPC) {
            let idx = raw as i32;
            if idx > 0 {
                result = ctx.missions.npc_player_index(idx);
            }
        }
    }
    (lib.pushinteger)(l, result);
    1
});

lua_cb!(cb_set_logout_rv, |ctx, lib, l| {
    if global_player_index(lib, l).is_none() {
        return 0;
    }
    let value = i32::from(int_arg(lib, l, 1) != 0);
    match script_target(ctx, l) {
        ScriptTarget::Caller if !ctx.player.name.is_empty() => ctx.player.stats.logout_rv = value,
        ScriptTarget::Other { account, character_id, .. } => {
            ctx.outcome.logout_rv_writes.push((account, character_id, value));
        }
        _ => {}
    }
    0
});

lua_cb!(cb_add_npc, |ctx, lib, l| {
    if (lib.gettop)(l) < 5 {
        (lib.pushinteger)(l, 0);
        return 1;
    }
    let Some(templates) = ctx.npc_templates else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    let template_id = if (lib.lua_type)(l, 1) == LUA_TNUMBER {
        int_arg(lib, l, 1) as i32
    } else if let Some(name) = read_str(lib, l, 1) {
        match templates.find_by_name(&name) {
            Some(id) => id,
            None => {
                (lib.pushinteger)(l, 0);
                return 1;
            }
        }
    } else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    if template_id < 0 || templates.get(template_id).is_none() {
        (lib.pushinteger)(l, 0);
        return 1;
    }
    let level = (int_arg(lib, l, 2) as i32).max(1);
    let world_id = int_arg(lib, l, 3) as i32;
    let x = int_arg(lib, l, 4) as i32;
    let y = int_arg(lib, l, 5) as i32;
    let Some(next_id) = ctx.next_npc_id else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    let id = next_id.fetch_add(1, Ordering::Relaxed);
    if id == 0 {
        (lib.pushinteger)(l, 0);
        return 1;
    }
    ctx.outcome.added_npcs.push(AddNpcRequest {
        id,
        template: template_id,
        level,
        world: world_id,
        x,
        y,
    });
    (lib.pushinteger)(l, id as i64);
    1
});

lua_cb!(cb_revival_all_npc, |ctx, _lib, _l| {
    let world_id = ctx.player.world;
    if !ctx.outcome.revive_all_worlds.contains(&world_id) {
        ctx.outcome.revive_all_worlds.push(world_id);
    }
    0
});

fn include_vpath(root: &DataRoot, script_path: &str, include: &str) -> String {
    if include.starts_with(['\\', '/']) {
        return include.to_string();
    }
    let script = script_path.trim().replace('/', "\\");
    let dir = script.rsplit_once('\\').map_or("", |(dir, _)| dir);
    let local = format!("{dir}\\{}", include.replace('/', "\\"));
    if root.exists(&local) {
        local
    } else {
        include.to_string()
    }
}

lua_cb!(cb_include, |ctx, lib, l| {
    let Some(raw) = read_str(lib, l, 1) else {
        return 0;
    };
    let vpath = include_vpath(ctx.root, &ctx.script_path, &raw);
    let key = vpath.trim().replace('/', "\\").to_ascii_lowercase();
    if !ctx.included.insert(key) {
        return 0;
    }
    let Ok(code) = ctx.root.read_text(&vpath) else {
        return 0;
    };
    let cname = CString::new(vpath.replace('\0', "_")).unwrap_or_else(|_| CString::new("inc").unwrap());
    let bytes = code.as_bytes();
    let rc = (lib.loadbufferx)(l, bytes.as_ptr() as *const c_char, bytes.len(), cname.as_ptr(), ptr::null());
    if rc != 0 {
        let _ = pop_err(lib, l);
        return 0;
    }
    let rc = (lib.pcallk)(l, 0, 0, 0, 0, ptr::null());
    if rc != 0 {
        let _ = pop_err(lib, l);
    }
    0
});


lua_cb!(cb_msg2ms_group, |ctx, lib, l| {
    if (lib.gettop)(l) < 3 {
        return 0;
    }
    let mission_id = int_arg(lib, l, 1) as i32;
    let Some(raw) = read_str(lib, l, 2) else {
        return 0;
    };
    let group = int_arg(lib, l, 3) as i32;
    if mission_id < 0 || group < 0 || raw.is_empty() {
        return 0;
    }
    let world = ctx.mission_world;
    if ctx.missions.mission(world, mission_id).is_none() {
        return 0;
    }
    let targets = ctx.missions.recipients_group(world, mission_id, group);
    let text = ctx.tables.vi.translate(&raw);
    ctx.outcome
        .mission_group_messages
        .push((world, mission_id, group, text));
    ctx.outcome.mission_group_targets.push(targets);
    0
});

lua_cb!(cb_add_global_count_news, |ctx, lib, l| {
    if (lib.gettop)(l) < 2 {
        return 0;
    }
    if let Some(raw) = read_str(lib, l, 1) {
        let text = ctx.tables.vi.translate(&raw);
        if !text.trim().is_empty() {
            ctx.outcome.global_news.push(text);
        }
    }
    0
});

lua_cb!(cb_add_lead_exp, |ctx, lib, l| {
    if (lib.gettop)(l) < 1 {
        return 0;
    }
    let amount = int_arg(lib, l, 1) as i32;
    match script_target(ctx, l) {
        ScriptTarget::Caller => {
            let tables = ctx.tables;
            ctx.player.stats.add_lead_exp(amount, tables);
        }
        ScriptTarget::Other { account, character_id, .. } => {
            write_target(ctx, account, character_id, TargetOp::LeadExp(amount));
        }
        ScriptTarget::Nobody => {}
    }
    0
});

lua_cb!(cb_add_repute, |ctx, lib, l| {
    if (lib.gettop)(l) < 1 {
        return 0;
    }
    let amount = int_arg(lib, l, 1) as i32;
    match script_target(ctx, l) {
        ScriptTarget::Caller => {
            ctx.player.stats.repute = ctx.player.stats.repute.saturating_add(amount);
        }
        ScriptTarget::Other { account, character_id, .. } => {
            write_target(ctx, account, character_id, TargetOp::Repute(amount));
        }
        ScriptTarget::Nobody => {}
    }
    0
});

lua_cb!(cb_get_repute, |ctx, lib, l| {
    let value = match script_target(ctx, l) {
        ScriptTarget::Caller => ctx.player.stats.repute,
        _ => 0,
    };
    (lib.pushinteger)(l, i64::from(value));
    1
});

lua_cb!(cb_restore_life, |ctx, _lib, l| {
    if matches!(script_target(ctx, l), ScriptTarget::Caller) {
        ctx.player.stats.life = ctx.player.stats.life_max;
    }
    0
});

lua_cb!(cb_restore_mana, |ctx, _lib, l| {
    if matches!(script_target(ctx, l), ScriptTarget::Caller) {
        ctx.player.stats.mana = ctx.player.stats.mana_max;
    }
    0
});

lua_cb!(cb_restore_stamina, |ctx, _lib, l| {
    if matches!(script_target(ctx, l), ScriptTarget::Caller) {
        ctx.player.stats.stamina = ctx.player.stats.stamina_max;
    }
    0
});

const SJ_ITEM_NAMES: [&str; 14] = [
    "Tiên Thảo Lộ ",
    "Gia Bào hoàn",
    "Cao Trung hoàn",
    "Cao Thiểm hoàn",
    "Trường Mệnh hoàn",
    "Phi Tốc hoàn",
    "Độc Phòng hoàn",
    "Băng Phòng hoàn",
    "Hỏa Phòng hoàn",
    "Lôi Phòng hoàn",
    "Đại Lực hoàn",
    "Pháo Hoa",
    "Mai Khôi Hoa Vũ ",
    "Tâm Tâm Tương ánh phù ",
];

fn rand_range(lo: i32, hi: i32) -> i32 {
    if hi <= lo {
        return lo;
    }
    lo + (random_pick() % ((hi - lo + 1) as usize)) as i32
}

fn win_bonus_target(ctx: &ScriptCtx<'_>, index: i64) -> Option<(bool, String, i64)> {
    if ctx.self_index == Some(index) {
        return Some((true, String::new(), 0));
    }
    let player = ctx.missions.directory.get(index)?;
    Some((false, player.account.clone(), player.character_id))
}

fn win_bonus_message(ctx: &mut ScriptCtx<'_>, index: i64, raw: &str) {
    let text = ctx.tables.vi.translate(raw);
    match win_bonus_target(ctx, index) {
        Some((true, _, _)) => ctx.outcome.messages.push(text),
        Some((false, account, character_id)) => {
            write_target(ctx, account, character_id, TargetOp::Message(text));
        }
        None => {}
    }
}

fn win_bonus_earn(ctx: &mut ScriptCtx<'_>, index: i64, amount: i32) {
    match win_bonus_target(ctx, index) {
        Some((true, _, _)) => {
            if amount > 0 {
                ctx.player.stats.cash = ctx.player.stats.cash.saturating_add(amount);
            }
        }
        Some((false, account, character_id)) => {
            write_target(ctx, account, character_id, TargetOp::EarnCash(amount));
        }
        None => {}
    }
}

fn win_bonus_lead_exp(ctx: &mut ScriptCtx<'_>, index: i64, amount: i32) {
    match win_bonus_target(ctx, index) {
        Some((true, _, _)) => {
            let tables = ctx.tables;
            ctx.player.stats.add_lead_exp(amount, tables);
        }
        Some((false, account, character_id)) => {
            write_target(ctx, account, character_id, TargetOp::LeadExp(amount));
        }
        None => {}
    }
}

fn win_bonus_repute(ctx: &mut ScriptCtx<'_>, index: i64, amount: i32) {
    match win_bonus_target(ctx, index) {
        Some((true, _, _)) => {
            ctx.player.stats.repute = ctx.player.stats.repute.saturating_add(amount);
        }
        Some((false, account, character_id)) => {
            write_target(ctx, account, character_id, TargetOp::Repute(amount));
        }
        None => {}
    }
}

fn win_bonus_task(ctx: &ScriptCtx<'_>, index: i64, task_id: i32) -> i32 {
    if ctx.self_index == Some(index) {
        return ctx.player.stats.tasks.get(&task_id).copied().unwrap_or(0);
    }
    ctx.missions
        .target_views
        .get(&index)
        .and_then(|v| v.tasks.get(&task_id))
        .copied()
        .unwrap_or(0)
}

fn win_bonus_sex(ctx: &ScriptCtx<'_>, index: i64) -> i32 {
    if ctx.self_index == Some(index) {
        return ctx.player.stats.sex;
    }
    ctx.missions
        .target_views
        .get(&index)
        .map_or(0, |v| v.sex)
}

fn win_bonus_name(ctx: &ScriptCtx<'_>, index: i64) -> String {
    if ctx.self_index == Some(index) {
        return ctx.player.name.clone();
    }
    ctx.missions
        .directory
        .get(index)
        .map_or_else(String::new, |p| p.name.clone())
}

fn make_item_for_args(
    ctx: &ScriptCtx<'_>,
    genre: i32,
    detail: i32,
    particular: i32,
    level: i32,
    series: i32,
    luck: i32,
    item_levels: [i32; 6],
) -> Option<crate::item::ItemInstance> {
    if !matches!(genre, 0 | 1)
        || !(0..=9).contains(&detail)
        || !(0..=255).contains(&particular)
        || !(0..=4).contains(&series)
    {
        return None;
    }
    let env = ctx.items?;
    let tpl_idx = env
        .catalog
        .find_template_in_genre(genre, detail as u8, particular as u8, level)?;
    let uid = env.next_uid.fetch_add(1, Ordering::Relaxed);
    env.catalog.make_add_item(
        tpl_idx,
        uid,
        series as u8,
        luck,
        item_levels,
        random_pick() as u64,
    )
}

fn win_bonus_add_item(
    ctx: &mut ScriptCtx<'_>,
    index: i64,
    genre: i32,
    detail: i32,
    particular: i32,
    level: i32,
    series: i32,
    luck: i32,
    item_levels: [i32; 6],
) -> bool {
    let Some(item) = make_item_for_args(
        ctx,
        genre,
        detail,
        particular,
        level,
        series,
        luck,
        item_levels,
    ) else {
        return false;
    };
    match win_bonus_target(ctx, index) {
        Some((true, _, _)) => {
            if ctx.player.stats.bag.len() >= BAG_CAPACITY {
                return false;
            }
            ctx.player.stats.bag.push(item);
            ctx.outcome.bag_changed = true;
            true
        }
        Some((false, account, character_id)) => {
            write_target(ctx, account, character_id, TargetOp::AddItem(Box::new(item)));
            true
        }
        None => false,
    }
}

lua_cb!(cb_win_bonus, |ctx, lib, l| {
    let win_group = int_arg(lib, l, 1) as i32;
    let loser_group = int_arg(lib, l, 2) as i32;
    let mission_id = ctx.mission_id;
    let world = ctx.mission_world;
    let l_count = ctx.missions.get_value(world, mission_id, loser_group + 4);
    let w_count = ctx.missions.get_value(world, mission_id, win_group + 4);
    let total_money = (l_count + w_count) as f64 * 3000.0 * 0.9;
    let winner_count = ctx.missions.player_count(world, mission_id, win_group);
    let bonus = if winner_count > 0 {
        total_money / winner_count as f64
    } else {
        3000.0
    };
    let award = (bonus + 3000.0) as i32;

    let mut max_npc_idx: i64 = 0;
    let mut max_pk_idx: i64 = 0;
    let mut max_npc_c: i32 = 0;
    let mut max_pk_c: i32 = 0;
    let mut idx = 0i32;
    for _ in 0..500 {
        let (next, pidx) = ctx
            .missions
            .next_player(world, mission_id, idx, win_group);
        if next == 0 {
            break;
        }
        idx = next;
        if pidx > 0 {
            let target = pidx as i64;
            win_bonus_earn(ctx, target, award);
            win_bonus_lead_exp(ctx, target, 500);
            win_bonus_repute(ctx, target, 3);
            win_bonus_message(
                ctx,
                target,
                "Chúc mừng phe bạn giành thắng lợi! Danh vọng của bạn tăng thêm 3 điểm, kinh nghiệm thống lĩnh tăng 500 điểm!",
            );
            let randitem = (random_pick() % SJ_ITEM_NAMES.len()) + 1;
            if randitem > 0 {
                let item_name = SJ_ITEM_NAMES[randitem - 1];
                win_bonus_message(
                    ctx,
                    target,
                    &format!("Chúc mừng bạn nhận được <#>{item_name}"),
                );
            }
            let kill_npc = win_bonus_task(ctx, target, 233);
            if kill_npc > max_npc_c {
                max_npc_idx = target;
                max_npc_c = kill_npc;
            }
            let kill_pk = win_bonus_task(ctx, target, 234);
            if kill_pk > max_pk_c {
                max_pk_idx = target;
                max_pk_c = kill_pk;
            }
        }
    }

    let mut resultstr = String::new();
    if max_npc_idx > 0 {
        let sex = win_bonus_sex(ctx, max_npc_idx);
        let p1 = if sex == 0 {
            rand_range(0, 6)
        } else {
            rand_range(7, 13)
        };
        let p2 = rand_range(8, 9);
        let p3 = rand_range(0, 4);
        let p4 = rand_range(50, 70);
        win_bonus_add_item(ctx, max_npc_idx, 0, 2, p1, p2, p3, p4, [6, 6, 0, 0, 0, 0]);
        win_bonus_repute(ctx, max_npc_idx, 30);
        win_bonus_message(
            ctx,
            max_npc_idx,
            "Bạn nhận được 30 điểm danh vọng và 1 bộ trang bị!",
        );
        let name = win_bonus_name(ctx, max_npc_idx);
        if sex == 0 {
            resultstr = format!(
                "<#> Người có số điểm giết địch NPC cao nhất là {name}<#>, anh ta đã giết được {max_npc_c}<#> tên kẻ địch!"
            );
        } else {
            resultstr = format!(
                "<#> Người có số điểm giết địch NPC cao nhất là {name}<#>, cô ta đã giết được {max_npc_c}<#> tên kẻ địch!"
            );
        }
    }
    if max_pk_idx > 0 {
        win_bonus_repute(ctx, max_pk_idx, 15);
        win_bonus_lead_exp(ctx, max_pk_idx, 5000);
        win_bonus_message(
            ctx,
            max_pk_idx,
            "Chúc mừng! Trong chiến dịch này bạn là người có số PK cao nhất, được 15 điểm danh vọng, kinh nghiệm thống lĩnh tăng lên 5000 điểm!",
        );
        let name = win_bonus_name(ctx, max_pk_idx);
        resultstr.push_str(&format!(
            "<#>. Người chơi PK cao nhất là {name}<#>, số lượng:{max_pk_c}"
        ));
    }
    push_str(lib, l, &resultstr);
    1
});

fn register_jx_api(st: &LuaState) {
    let funcs: &[(&str, unsafe extern "C" fn(*mut c_void) -> c_int)] = &[
        ("Include", cb_include),
        ("Say", cb_say),
        ("Talk", cb_talk),
        ("Msg2Player", cb_msg2player),
        ("GetFaction", cb_get_faction),
        ("SetFaction", cb_set_faction),
        ("GetSeries", cb_get_series),
        ("GetLevel", cb_get_level),
        ("GetSex", cb_get_sex),
        ("GetLucky", cb_get_lucky),
        ("GetCamp", cb_get_camp),
        ("GetCurCamp", cb_get_cur_camp),
        ("SetCamp", cb_set_camp),
        ("SetCurCamp", cb_set_cur_camp),
        ("SetRank", cb_set_rank),
        ("GetTask", cb_get_task),
        ("SetTask", cb_set_task),
        ("GetTaskTemp", cb_get_task_temp),
        ("SetTaskTemp", cb_set_task_temp),
        ("GetCash", cb_get_cash),
        ("Pay", cb_pay),
        ("Earn", cb_earn),
        ("AddMagic", cb_add_magic),
        ("DelMagic", cb_del_magic),
        ("HaveMagic", cb_have_magic),
        ("AddMagicPoint", cb_add_magic_point),
        ("NewWorld", cb_new_world),
        ("ReturnFromPortal", cb_return_from_portal),
        ("GetWorldPos", cb_get_world_pos),
        ("SetPos", cb_set_pos),
        ("SetRevPos", cb_set_rev_pos),
        ("GetFightState", cb_get_fight_state),
        ("SetFightState", cb_set_fight_state),
        ("AddStation", cb_add_station),
        ("AddTermini", cb_add_termini),
        ("GetStationCount", cb_get_station_count),
        ("GetStation", cb_get_station),
        ("GetStationName", cb_get_station_name),
        ("GetPrice2Station", cb_get_price_to_station),
        ("GetStationPos", cb_get_station_pos),
        ("GetWayPoint", cb_get_way_point),
        ("GetWayPointName", cb_get_way_point_name),
        ("GetWayPointPos", cb_get_way_point_pos),
        ("GetTerminiFState", cb_get_termini_fstate),
        ("GetWharfCount", cb_get_wharf_count),
        ("GetWharf", cb_get_wharf),
        ("GetWharfPrice", cb_get_wharf_price),
        ("GetWharfName", cb_get_wharf_name),
        ("GetWharfPos", cb_get_wharf_pos),
        ("PrePay", cb_pre_pay),
        ("AddEventItem", cb_add_event_item),
        ("AddItem", cb_add_item),
        ("DelItem", cb_del_item),
        ("HaveItem", cb_have_item),
        ("GetItemCount", cb_get_item_count),
        ("GetByte", cb_get_byte),
        ("SetByte", cb_set_byte),
        ("AddNote", cb_add_note),
        ("Sale", cb_sale),
        ("OpenBox", cb_open_box),
        ("SetTimer", cb_set_timer),
        ("StopTimer", cb_stop_timer),
        ("GetRestTime", cb_get_rest_time),
        ("GetTimerId", cb_get_timer_id),
        ("GetMissionV", cb_get_mission_v),
        ("SetMissionV", cb_set_mission_v),
        ("StartMissionTimer", cb_start_mission_timer),
        ("StopMissionTimer", cb_stop_mission_timer),
        ("GetMSRestTime", cb_get_ms_rest_time),
        ("CloseMission", cb_close_mission),
        ("OpenMission", cb_open_mission),
        ("RunMission", cb_run_mission),
        ("SubWorldID2Idx", cb_sub_world_id_to_idx),
        ("GetGlbValue", cb_get_glb_value),
        ("SetGlbValue", cb_set_glb_value),
        ("GetPMParam", cb_get_pm_param),
        ("SetPMParam", cb_set_pm_param),
        ("PIdx2MSDIdx", cb_pidx2msdidx),
        ("GameOver", cb_game_over),
        ("Msg2MSAll", cb_msg2ms_all),
        ("GetNextPlayer", cb_get_next_player),
        ("GetMSPlayerCount", cb_get_ms_player_count),
        ("AddMSPlayer", cb_add_ms_player),
        ("DelMSPlayer", cb_del_ms_player),
        ("RemoveMSPlayer", cb_del_ms_player),
        ("GetMSIdxGroup", cb_get_ms_idx_group),
        ("PutMessage", cb_put_message),
        ("GetName", cb_get_name),
        ("SetLogoutRV", cb_set_logout_rv),
        ("SetDeathScript", cb_set_death_script),
        ("NpcIdx2PIdx", cb_npc_idx_to_pidx),
        ("Msg2MSGroup", cb_msg2ms_group),
        ("AddGlobalCountNews", cb_add_global_count_news),
        ("AddLeadExp", cb_add_lead_exp),
        ("AddRepute", cb_add_repute),
        ("GetRepute", cb_get_repute),
        ("RestoreLife", cb_restore_life),
        ("RestoreMana", cb_restore_mana),
        ("RestoreStamina", cb_restore_stamina),
        ("WinBonus", cb_win_bonus),
        ("AddNpc", cb_add_npc),
        ("RevivalAllNpc", cb_revival_all_npc),
        ("SetPropState", cb_set_prop_state),
    ];
    for &(name, f) in funcs {
        st.register_fn(name, f);
    }
}

pub fn run_script(
    root: &DataRoot,
    tables: &PlayerTables,
    loaded_worlds: &HashMap<i32, (i32, i32)>,
    script_vpath: &str,
    func_name: &str,
    player: &mut ScriptPlayerView,
) -> Result<ScriptOutcome, String> {
    run_script_with_items(root, tables, loaded_worlds, script_vpath, func_name, None, player, None)
}

pub fn run_script_with_items(
    root: &DataRoot,
    tables: &PlayerTables,
    loaded_worlds: &HashMap<i32, (i32, i32)>,
    script_vpath: &str,
    func_name: &str,
    sel: Option<i32>,
    player: &mut ScriptPlayerView,
    items: Option<ItemGrantEnv<'_>>,
) -> Result<ScriptOutcome, String> {
    let mut missions = MissionState::default();
    run_script_with_env(
        root,
        tables,
        loaded_worlds,
        script_vpath,
        func_name,
        sel,
        player,
        items,
        ScriptWorldEnv {
            missions: &mut missions,
            mission_id: 1,
            npc_templates: None,
            next_npc_id: None,
        },
    )
}

pub fn run_script_with_env(
    root: &DataRoot,
    tables: &PlayerTables,
    loaded_worlds: &HashMap<i32, (i32, i32)>,
    script_vpath: &str,
    func_name: &str,
    sel: Option<i32>,
    player: &mut ScriptPlayerView,
    items: Option<ItemGrantEnv<'_>>,
    env: ScriptWorldEnv<'_>,
) -> Result<ScriptOutcome, String> {
    let code = root
        .read_text(script_vpath)
        .map_err(|e| format!("read {script_vpath}: {e}"))?;
    let st = LuaState::new()?;
    register_jx_api(&st);

    let ScriptWorldEnv {
        missions,
        mission_id,
        npc_templates,
        next_npc_id,
    } = env;
    let self_index = missions.directory.index_of_name(&player.name);
    let mission_world = player.world;
    let mut ctx = ScriptCtx {
        lib: st.lib,
        items,
        root,
        tables,
        loaded_worlds,
        included: HashSet::new(),
        script_path: script_vpath.to_string(),
        player,
        outcome: ScriptOutcome::default(),
        prepaid: 0,
        missions,
        mission_id,
        mission_world,
        self_index,
        npc_templates,
        next_npc_id,
        mission_call_depth: 0,
        closing: HashSet::new(),
    };
    ctx.included
        .insert(script_vpath.trim().replace('/', "\\").to_ascii_lowercase());

    unsafe {
        (st.lib.pushlightuserdata)(st.ptr, (&mut ctx as *mut ScriptCtx<'_>).cast());
        (st.lib.setglobal)(st.ptr, CTX_GLOBAL.as_ptr() as *const c_char);
        if let Some(index) = self_index {
            (st.lib.pushinteger)(st.ptr, index);
            (st.lib.setglobal)(st.ptr, b"PlayerIndex\0".as_ptr() as *const c_char);
        }
    }

    let exec_res = st.exec_chunk(script_vpath, &code);
    let call_res = if exec_res.is_ok() {
        let cfn = CString::new(func_name).map_err(|_| "invalid function name".to_string())?;
        unsafe {
            let ty = (st.lib.getglobal)(st.ptr, cfn.as_ptr());
            if ty == LUA_TFUNCTION {
                let nargs = if let Some(sel) = sel {
                    (st.lib.pushinteger)(st.ptr, i64::from(sel));
                    1
                } else if func_name == "main" {
                    (st.lib.pushinteger)(st.ptr, 0);
                    1
                } else {
                    0
                };
                if (st.lib.pcallk)(st.ptr, nargs, 0, 0, 0, ptr::null()) != 0 {
                    Err(pop_err(st.lib, st.ptr))
                } else {
                    Ok(())
                }
            } else {
                (st.lib.settop)(st.ptr, -2);
                Ok(())
            }
        }
    } else {
        Ok(())
    };

    unsafe {
        (st.lib.pushnil)(st.ptr);
        (st.lib.setglobal)(st.ptr, CTX_GLOBAL.as_ptr() as *const c_char);
    }

    refund_prepaid(&mut ctx);
    if let Err(e) = exec_res.and(call_res) {
        for (account, character_id, value) in std::mem::take(&mut ctx.outcome.logout_rv_writes) {
            write_target(&mut ctx, account, character_id, TargetOp::LogoutRv(value));
        }
        return Err(e);
    }
    Ok(ctx.outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::sync::Arc;

    fn server_data() -> Option<DataRoot> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        DataRoot::open(path).ok()
    }

    #[test]
    fn tangmen_script_blocks_under_lv10_and_teaches_skill_45_at_lv10() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let mut loaded_worlds = HashMap::new();
        loaded_worlds.insert(53, (50432, 100864));
        loaded_worlds.insert(25, (127424, 167520));
        let script = r"\script\两湖区\巴陵县\npc\巴陵县_唐门弟子对话.lua";

        // 1. Lv 5 Wood novice -> Talk -> select -> yes -> rejected ("十级"), no skill 45
        let mut pv5 = ScriptPlayerView {
            name: String::new(),
            world: 53,
            x: 50432,
            y: 100864,
            stats: {
                let mut s = CharacterStats::new_wood(&tables);
                s.level = 5;
                s
            },
            now: 0,
        };
        let out = run_script(&root, &tables, &loaded_worlds, script, "yes", &mut pv5).unwrap();
        let Some(LuaDialog::Select { text, options }) = out.dialog else {
            panic!("expected reject Say dialog, got {:?}", out.dialog);
        };
        assert!(text.contains("Thập cấp"), "unexpected text: {text}");
        assert!(options.is_empty());
        assert_eq!(pv5.stats.faction, "");
        assert_eq!(pv5.stats.have_magic(45), -1);

        // 2. Lv 10 Wood -> main (Talk) -> select -> yes -> go -> faction="唐门" + skill 45 added!
        let mut pv10 = ScriptPlayerView {
            name: String::new(),
            world: 53,
            x: 50432,
            y: 100864,
            stats: {
                let mut s = CharacterStats::new_wood(&tables);
                s.level = 10;
                s
            },
            now: 0,
        };
        let out_main = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv10).unwrap();
        assert!(matches!(out_main.dialog, Some(LuaDialog::Talk { callback, .. }) if callback == "select"));

        let out_sel = run_script(&root, &tables, &loaded_worlds, script, "select", &mut pv10).unwrap();
        assert!(matches!(out_sel.dialog, Some(LuaDialog::Select { .. })));

        let out_yes = run_script(&root, &tables, &loaded_worlds, script, "yes", &mut pv10).unwrap();
        let Some(LuaDialog::Select { options, .. }) = out_yes.dialog else {
            panic!("expected confirm dialog at Lv 10");
        };
        assert_eq!(options[0].1, "go");

        let out_go = run_script(&root, &tables, &loaded_worlds, script, "go", &mut pv10).unwrap();
        assert_eq!(pv10.stats.faction, "唐门");
        assert_eq!(out_go.warped, Some((25, 3982 * 32, 5235 * 32)));
        assert_eq!((pv10.world, pv10.x, pv10.y), (25, 3982 * 32, 5235 * 32));
        assert!(out_go.skills_changed);
        assert_eq!(pv10.stats.have_magic(45), 0);
        assert!(out_go.messages.iter().any(|m| m.contains("Đường Môn") || m.contains("Phích Lịch Đạn")));
        for id in [43u16, 44, 45, 46] {
            assert_eq!(pv10.stats.have_magic(id), 0, "skill {id} learned at lv10");
        }
        for id in [47u16, 48, 49] {
            assert_eq!(pv10.stats.have_magic(id), -1, "skill {id} must wait for lv20");
        }
        let count = |pv: &ScriptPlayerView, id: u16| pv.stats.skills.iter().filter(|s| s.id == id).count();

        // 3. Repeat talk at lv10 and lv15: nothing new, no duplicates
        for lvl in [10, 15] {
            pv10.stats.level = lvl;
            let again = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv10).unwrap();
            assert!(!again.skills_changed, "lv{lvl} repeat must not change skills");
            assert!(matches!(again.dialog, Some(LuaDialog::Select { .. })));
            for id in [43u16, 44, 45, 46] {
                assert_eq!(count(&pv10, id), 1);
            }
            assert_eq!(pv10.stats.have_magic(47), -1);
            assert_eq!(pv10.stats.have_magic(48), -1);
            assert_eq!(pv10.stats.have_magic(49), -1);
        }

        // 4. Level 20, talk again -> 47, 48 and 49 added, once
        pv10.stats.level = 20;
        pv10.stats.learn_magic(45, 3);
        let at20 = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv10).unwrap();
        assert!(at20.skills_changed);
        assert_eq!(at20.messages.len(), 3, "{:?}", at20.messages);
        assert!(at20.messages.iter().any(|m| m.contains("Đoạt Hồn Tiêu")));
        assert!(at20.messages.iter().any(|m| m.contains("Tâm Nhãn")));
        assert!(at20.messages.iter().any(|m| m.contains("Địa Diễm Cơ Quan")));
        for id in [47u16, 48, 49] {
            assert_eq!(pv10.stats.have_magic(id), 0);
        }
        assert_eq!(pv10.stats.have_magic(45), 3, "existing skill level must be kept");
        let again20 = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv10).unwrap();
        assert!(!again20.skills_changed);
        assert!(again20.messages.is_empty());
        for id in [43u16, 44, 45, 46, 47, 48, 49] {
            assert_eq!(count(&pv10, id), 1, "skill {id} duplicated");
        }

        // 5. Joining directly at lv20 learns all seven at once
        let mut pv20 = ScriptPlayerView {
            name: String::new(),
            world: 53,
            x: 50432,
            y: 100864,
            stats: {
                let mut s = CharacterStats::new_wood(&tables);
                s.level = 20;
                s
            },
            now: 0,
        };
        run_script(&root, &tables, &loaded_worlds, script, "go", &mut pv20).unwrap();
        assert_eq!(pv20.stats.faction, "唐门");
        for id in [43u16, 44, 45, 46, 47, 48, 49] {
            assert_eq!(pv20.stats.have_magic(id), 0, "skill {id}");
        }

        // 6. Other-faction player never gets Tangmen skills from the faction branch
        let mut pvo = ScriptPlayerView {
            name: String::new(),
            world: 53,
            x: 50432,
            y: 100864,
            stats: {
                let mut s = CharacterStats::new_wood(&tables);
                s.level = 30;
                s.faction = "少林派".into();
                s
            },
            now: 0,
        };
        let out_o = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pvo).unwrap();
        assert!(!out_o.skills_changed);
        assert_eq!(pvo.stats.have_magic(43), -1);
    }

    struct BalingFactionCase {
        file: &'static str,
        gate: &'static str,
        block_skill: Option<u16>,
        faction: &'static str,
        series: u8,
        blocked_sex: Option<i32>,
        task_slot: i32,
        skills: &'static [(u16, &'static str, i32)],
        world: i32,
        tx: i32,
        ty: i32,
        rev: (i32, i32),
        camp: i32,
        rank: i32,
        fight_state: i32,
        join_messages: usize,
        repo_loaded: bool,
    }

    const BALING_FACTION_CASES: &[BalingFactionCase] = &[
        BalingFactionCase {
            file: "巴陵县_峨嵋弟子对话.lua",
            gate: "yes",
            block_skill: None,
            faction: "峨嵋派",
            series: 2,
            blocked_sex: Some(0),
            task_slot: 1,
            skills: &[(80, "飘雪穿云", 10)],
            world: 13,
            tx: 1898,
            ty: 4978,
            rev: (13, 13),
            camp: 1,
            rank: 13,
            fight_state: 0,
            join_messages: 2,
            repo_loaded: true,
        },
        BalingFactionCase {
            file: "巴陵县_武当弟子对话.lua",
            gate: "yes",
            block_skill: None,
            faction: "武当派",
            series: 4,
            blocked_sex: None,
            task_slot: 5,
            skills: &[(153, "怒雷指", 10)],
            world: 81,
            tx: 1574,
            ty: 3224,
            rev: (81, 40),
            camp: 1,
            rank: 7,
            fight_state: 0,
            join_messages: 2,
            repo_loaded: true,
        },
        BalingFactionCase {
            file: "巴陵县_天忍教徒对话.lua",
            gate: "yes",
            block_skill: None,
            faction: "天忍教",
            series: 3,
            blocked_sex: None,
            task_slot: 4,
            skills: &[(135, "残阳如血", 10)],
            world: 49,
            tx: 1644,
            ty: 3215,
            rev: (49, 28),
            camp: 2,
            rank: 55,
            fight_state: 0,
            join_messages: 2,
            repo_loaded: true,
        },
        BalingFactionCase {
            file: "巴陵县_天王帮众对话.lua",
            gate: "yes",
            block_skill: None,
            faction: "天王帮",
            series: 0,
            blocked_sex: Some(1),
            task_slot: 3,
            skills: &[(29, "斩龙决", 10), (30, "回风落雁", 10), (31, "行云决", 20)],
            world: 59,
            tx: 1425,
            ty: 3472,
            rev: (59, 21),
            camp: 3,
            rank: 43,
            fight_state: 1,
            join_messages: 1,
            repo_loaded: true,
        },
        BalingFactionCase {
            file: "巴陵_职能_少林罗汉.lua",
            gate: "enroll_select",
            block_skill: Some(29),
            faction: "少林派",
            series: 0,
            blocked_sex: None,
            task_slot: 7,
            skills: &[(14, "行龙不雨", 30), (10, "金刚伏魔", 10)],
            world: 103,
            tx: 1845,
            ty: 2983,
            rev: (103, 51),
            camp: 1,
            rank: 1,
            fight_state: 0,
            join_messages: 1,
            repo_loaded: true,
        },
        BalingFactionCase {
            file: "巴陵_职能_五毒散人.lua",
            gate: "enroll_select",
            block_skill: None,
            faction: "五毒教",
            series: 1,
            blocked_sex: None,
            task_slot: 10,
            skills: &[(63, "毒砂掌", 10), (65, "血手毒杀", 20)],
            world: 183,
            tx: 1746,
            ty: 2673,
            rev: (183, 70),
            camp: 2,
            rank: 49,
            fight_state: 0,
            join_messages: 1,
            repo_loaded: true,
        },
        BalingFactionCase {
            file: "巴陵_职能_翠烟花使.lua",
            gate: "enroll_select",
            block_skill: None,
            faction: "翠烟门",
            series: 2,
            blocked_sex: None,
            task_slot: 6,
            skills: &[(99, "风花雪月", 10), (102, "风卷残雪", 20)],
            world: 154,
            tx: 403,
            ty: 1361,
            rev: (154, 61),
            camp: 3,
            rank: 31,
            fight_state: 0,
            join_messages: 1,
            repo_loaded: true,
        },
        BalingFactionCase {
            file: "巴陵_职能_昆仑护法.lua",
            gate: "enroll_select",
            block_skill: None,
            faction: "昆仑派",
            series: 4,
            blocked_sex: None,
            task_slot: 9,
            skills: &[(169, "呼风法", 10), (179, "狂雷震地", 40)],
            world: 131,
            tx: 1582,
            ty: 3175,
            rev: (131, 57),
            camp: 3,
            rank: 19,
            fight_state: 0,
            join_messages: 1,
            repo_loaded: true,
        },
        BalingFactionCase {
            file: "巴陵_职能_丐帮弟子.lua",
            gate: "enroll_select",
            block_skill: None,
            faction: "丐帮",
            series: 3,
            blocked_sex: None,
            task_slot: 8,
            skills: &[(122, "见人伸手", 30), (119, "沿门托钵", 20)],
            world: 115,
            tx: 1501,
            ty: 3672,
            rev: (115, 53),
            camp: 1,
            rank: 37,
            fight_state: 0,
            join_messages: 1,
            repo_loaded: true,
        },
    ];

    fn baling_view(tables: &PlayerTables, series: u8, sex: i32, level: i32) -> ScriptPlayerView {
        let mut stats = CharacterStats::new_wood(tables);
        stats.series = series;
        stats.sex = sex;
        stats.level = level;
        ScriptPlayerView {
            name: String::new(),
            world: 53,
            x: 50432,
            y: 100864,
            stats,
            now: 0,
        }
    }

    fn learned_non_basic(pv: &ScriptPlayerView) -> Vec<u16> {
        let mut ids: Vec<u16> = pv
            .stats
            .skills
            .iter()
            .map(|s| s.id)
            .filter(|id| !CharacterStats::is_basic_attack(*id))
            .collect();
        ids.sort_unstable();
        ids
    }

    fn assert_join_blocked(
        root: &DataRoot,
        tables: &PlayerTables,
        loaded: &HashMap<i32, (i32, i32)>,
        script: &str,
        gate: &str,
        mut pv: ScriptPlayerView,
        label: &str,
    ) {
        let out = run_script(root, tables, loaded, script, gate, &mut pv).unwrap();
        let Some(LuaDialog::Select { options, .. }) = out.dialog else {
            panic!("{label}: expected a refusal Say dialog, got {:?}", out.dialog);
        };
        assert!(options.is_empty(), "{label}: refusal must offer no go option, got {options:?}");
        assert_eq!(pv.stats.faction, "", "{label}");
        assert!(learned_non_basic(&pv).is_empty(), "{label}");
        assert!(out.warped.is_none(), "{label}");
        assert!(!out.skills_changed, "{label}");
    }

    fn skills_txt_rows(root: &DataRoot) -> HashMap<u16, (String, i32)> {
        let text = root.read_text(r"\settings\Skills.txt").unwrap();
        let mut lines = text.lines();
        let header: Vec<&str> = lines.next().unwrap().trim_end_matches('\r').split('\t').collect();
        let col = |name: &str| header.iter().position(|h| *h == name).unwrap();
        let (c_name, c_id, c_req) = (col("SkillName"), col("SkillId"), col("ReqLevel"));
        let mut rows = HashMap::new();
        for line in lines {
            let cells: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
            if cells.len() <= c_req {
                continue;
            }
            let (Ok(id), Ok(req)) = (cells[c_id].parse::<u16>(), cells[c_req].parse::<i32>()) else {
                continue;
            };
            rows.insert(id, (cells[c_name].to_string(), req));
        }
        rows
    }

    fn vanished_child_skill_ids(root: &DataRoot) -> HashSet<u16> {
        let text = root.read_text(r"\settings\Skills.txt").unwrap();
        let mut lines = text.lines();
        let header: Vec<&str> = lines.next().unwrap().trim_end_matches('\r').split('\t').collect();
        let col = |name: &str| header.iter().position(|h| *h == name).unwrap();
        let (c_id, c_vanished) = (col("SkillId"), col("VanishedSkillId"));
        lines
            .filter_map(|line| {
                let cells: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
                let id = cells.get(c_id)?.parse::<u16>().ok()?;
                let child = cells.get(c_vanished)?.parse::<u16>().ok()?;
                (child != 0 && child != id).then_some(child)
            })
            .collect()
    }

    #[test]
    fn baling_faction_recruiters_matrix_gate_join_skills_and_warp() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let skills_txt = skills_txt_rows(&root);
        let only_baling: HashMap<i32, (i32, i32)> = HashMap::from([(53, (50432, 100864))]);
        let mut repo_worlds = only_baling.clone();
        let mut repo_obstacles: HashMap<(i32, i32, i32), jx_data::Obstacles> = HashMap::new();
        let boot_report = crate::boot::boot(&root);
        for case in BALING_FACTION_CASES.iter().filter(|c| c.repo_loaded) {
            let slot = boot_report
                .worlds
                .iter()
                .find(|s| s.id == case.world)
                .unwrap_or_else(|| panic!("{}: world {} missing from WorldSet", case.faction, case.world));
            let map = crate::region::load_map(&root, slot)
                .unwrap_or_else(|| panic!("{}: world {} has no loaded map", case.faction, case.world));
            assert!(map.cells > 0, "{}: world {} has no Region_S", case.faction, case.world);
            repo_worlds.insert(map.id, (map.spawn_x, map.spawn_y));
            for (k, g) in map.obstacles {
                repo_obstacles.insert((map.id, k.0, k.1), g);
            }
        }

        for case in BALING_FACTION_CASES {
            let script = format!(r"\script\两湖区\巴陵县\npc\{}", case.file);
            let ok_sex = case.blocked_sex.map(|s| 1 - s).unwrap_or(0);
            let label = case.faction;

            let mut want: Vec<u16> = case.skills.iter().map(|s| s.0).collect();
            want.sort_unstable();
            for &(id, name, req) in case.skills {
                let (txt_name, txt_req) = skills_txt.get(&id).unwrap_or_else(|| panic!("{label}: skill {id} not in Skills.txt"));
                assert_eq!(txt_name, name, "{label}: skill {id} name in Skills.txt");
                assert_eq!(*txt_req, req, "{label}: skill {id} ReqLevel in Skills.txt");
            }

            assert_join_blocked(&root, &tables, &only_baling, &script, case.gate, baling_view(&tables, case.series, ok_sex, 9), &format!("{label} lv9"));
            assert_join_blocked(&root, &tables, &only_baling, &script, case.gate, baling_view(&tables, case.series, ok_sex, 1), &format!("{label} lv1"));
            for wrong in (0u8..=4).filter(|s| *s != case.series) {
                assert_join_blocked(
                    &root,
                    &tables,
                    &only_baling,
                    &script,
                    case.gate,
                    baling_view(&tables, wrong, ok_sex, 10),
                    &format!("{label} series {wrong}"),
                );
                assert_join_blocked(
                    &root,
                    &tables,
                    &only_baling,
                    &script,
                    case.gate,
                    baling_view(&tables, wrong, ok_sex, 60),
                    &format!("{label} lv60 series {wrong}"),
                );
            }
            if let Some(bad) = case.blocked_sex {
                assert_join_blocked(
                    &root,
                    &tables,
                    &only_baling,
                    &script,
                    case.gate,
                    baling_view(&tables, case.series, bad, 10),
                    &format!("{label} sex {bad}"),
                );
            } else {
                let mut pv = baling_view(&tables, case.series, 1, 10);
                let out = run_script(&root, &tables, &only_baling, &script, case.gate, &mut pv).unwrap();
                let Some(LuaDialog::Select { options, .. }) = out.dialog else {
                    panic!("{label}: expected confirm dialog for female");
                };
                assert_eq!(options.first().map(|o| o.1.as_str()), Some("go"), "{label}: no sex condition");
            }

            if let Some(sk) = case.block_skill {
                let mut pb = baling_view(&tables, case.series, ok_sex, 10);
                pb.stats.learn_magic(sk, 0);
                let out = run_script(&root, &tables, &only_baling, &script, case.gate, &mut pb).unwrap();
                let Some(LuaDialog::Select { options, .. }) = out.dialog else {
                    panic!("{label}: expected refusal when skill {sk} is already known");
                };
                assert!(options.is_empty(), "{label}: skill {sk} must block joining");
                assert_eq!(pb.stats.faction, "", "{label}");
                assert_eq!(learned_non_basic(&pb), vec![sk], "{label}");
                assert!(!out.skills_changed && out.warped.is_none(), "{label}");
            }
            if case.gate != "yes" {
                let src = root.read_text(&script).unwrap();
                let at = |needle: &str| src.rfind(needle).unwrap_or_else(|| panic!("{label}: {needle} missing"));
                assert!(
                    at("SetFaction(") < at("AddMagic(") && at("AddMagic(") < at("Msg2Player(") && at("Msg2Player(") < at("NewWorld("),
                    "{label}: state must be written before NewWorld"
                );
            }

            let mut pv = baling_view(&tables, case.series, ok_sex, 10);
            let out_main = run_script(&root, &tables, &only_baling, &script, "main", &mut pv).unwrap();
            let out_yes = if case.gate == "yes" {
                let yes_dialog = match out_main.dialog {
                    Some(LuaDialog::Talk { callback, .. }) => {
                        assert_eq!(callback, "select", "{label}");
                        let sel = run_script(&root, &tables, &only_baling, &script, "select", &mut pv).unwrap();
                        let Some(LuaDialog::Select { options, .. }) = sel.dialog else {
                            panic!("{label}: select must offer join/no");
                        };
                        options
                    }
                    Some(LuaDialog::Select { options, .. }) => options,
                    other => panic!("{label}: unexpected main dialog {other:?}"),
                };
                assert_eq!(yes_dialog.iter().map(|o| o.1.as_str()).collect::<Vec<_>>(), ["yes", "no"], "{label}");
                run_script(&root, &tables, &only_baling, &script, "yes", &mut pv).unwrap()
            } else {
                let Some(LuaDialog::Talk { callback, .. }) = out_main.dialog else {
                    panic!("{label}: main must open the intro talk, got {:?}", out_main.dialog);
                };
                assert_eq!(callback, case.gate, "{label}");
                run_script(&root, &tables, &only_baling, &script, case.gate, &mut pv).unwrap()
            };
            let Some(LuaDialog::Select { options, .. }) = out_yes.dialog else {
                panic!("{label}: expected confirm dialog at lv10");
            };
            assert_eq!(options.iter().map(|o| o.1.as_str()).collect::<Vec<_>>(), ["go", "no"], "{label}");
            assert_eq!(pv.stats.faction, "", "{label}: not joined before go");

            let go_worlds = if case.repo_loaded { &repo_worlds } else { &only_baling };
            let out_go = run_script(&root, &tables, go_worlds, &script, "go", &mut pv).unwrap();
            let not_loaded = format!("Bản đồ {} chưa được tải", case.world);
            if case.repo_loaded {
                let dest = (case.tx * 32, case.ty * 32);
                assert_eq!(out_go.warped, Some((case.world, dest.0, dest.1)), "{label}: world {} is loaded from repo data", case.world);
                assert_eq!((pv.world, pv.x, pv.y), (case.world, dest.0, dest.1), "{label}");
                let ((rx, ry), cell) = jx_data::locate(dest.0, dest.1);
                let grid = repo_obstacles
                    .get(&(case.world, rx, ry))
                    .unwrap_or_else(|| panic!("{label}: no Region_S for destination region ({rx},{ry})"));
                assert!(!jx_data::is_blocked(grid, cell), "{label}: destination cell must be walkable");
                assert!(!out_go.messages.iter().any(|m| m.contains(&not_loaded)), "{label}: {:?}", out_go.messages);
            } else {
                assert_eq!(out_go.warped, None, "{label}: destination world {} is not in the loaded set", case.world);
                assert_eq!((pv.world, pv.x, pv.y), (53, 50432, 100864), "{label}");
                assert!(out_go.messages.iter().any(|m| m.contains(&not_loaded)), "{label}: {:?}", out_go.messages);
            }
            assert_eq!(pv.stats.faction, case.faction, "{label}");
            assert_eq!(pv.stats.tasks.get(&case.task_slot), Some(&10), "{label}");
            assert_eq!((pv.stats.camp, pv.stats.cur_camp), (case.camp, case.camp), "{label}");
            assert_eq!(pv.stats.rank, case.rank, "{label}");
            assert_eq!(pv.stats.rev_pos, case.rev, "{label}");
            assert_eq!(pv.stats.fight_state, case.fight_state, "{label}");
            assert!(out_go.skills_changed, "{label}");
            assert_eq!(learned_non_basic(&pv), want, "{label}: skills learned");
            for s in &pv.stats.skills {
                if !CharacterStats::is_basic_attack(s.id) {
                    assert_eq!(s.level, 0, "{label}: skill {} level", s.id);
                }
            }
            let join_msgs: Vec<&String> = out_go.messages.iter().filter(|m| !m.contains(&not_loaded)).collect();
            assert_eq!(join_msgs.len(), case.join_messages, "{label}: {:?}", out_go.messages);
            for m in &out_go.messages {
                assert!(!m.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)), "{label}: untranslated {m}");
            }

            let again = run_script(&root, &tables, go_worlds, &script, "main", &mut pv).unwrap();
            assert!(!again.skills_changed, "{label}: member talk changes nothing");
            assert_eq!(learned_non_basic(&pv), want, "{label}: member talk keeps skills");
            run_script(&root, &tables, go_worlds, &script, "go", &mut pv).unwrap();
            assert_eq!(learned_non_basic(&pv), want, "{label}: second go does not duplicate");

            let mut loaded_dest = only_baling.clone();
            loaded_dest.insert(case.world, (0, 0));
            let mut pw = baling_view(&tables, case.series, ok_sex, 10);
            let out_warp = run_script(&root, &tables, &loaded_dest, &script, "go", &mut pw).unwrap();
            assert_eq!(out_warp.warped, Some((case.world, case.tx * 32, case.ty * 32)), "{label}");
            assert_eq!((pw.world, pw.x, pw.y), (case.world, case.tx * 32, case.ty * 32), "{label}");
            assert_eq!(pw.stats.faction, case.faction, "{label}");
            assert_eq!(learned_non_basic(&pw), want, "{label}: skills with warp");

            for other in BALING_FACTION_CASES.iter().filter(|c| c.faction != case.faction) {
                let mut po = baling_view(&tables, other.series, 1 - other.blocked_sex.unwrap_or(1), 30);
                po.stats.faction = other.faction.to_string();
                let out_o = run_script(&root, &tables, &only_baling, &script, "main", &mut po).unwrap();
                assert!(!out_o.skills_changed, "{label}: {} member must not receive skills", other.faction);
                assert!(learned_non_basic(&po).is_empty(), "{label}/{}", other.faction);
                assert!(
                    matches!(out_o.dialog, Some(LuaDialog::Select { .. } | LuaDialog::Talk { .. })),
                    "{label}/{}",
                    other.faction
                );
            }
        }
    }

    struct HomeTrainerCase {
        faction: &'static str,
        script: &'static str,
        id_range: (u16, u16),
        only: Option<&'static [u16]>,
        teaches_req_31_to_60: bool,
    }

    const HOME_TRAINER_CASES: &[HomeTrainerCase] = &[
        HomeTrainerCase {
            faction: "天王帮",
            script: r"\script\两湖区\天王帮\前殿\npc\twnpc02\twnpc02.lua",
            id_range: (23, 42),
            only: None,
            teaches_req_31_to_60: true,
        },
        HomeTrainerCase {
            faction: "武当派",
            script: r"\script\中原南区\武当派\紫霄大殿\npc\wdnpc02\wdnpc02.lua",
            id_range: (151, 166),
            only: None,
            teaches_req_31_to_60: true,
        },
        HomeTrainerCase {
            faction: "天忍教",
            script: r"\script\中原北区\天忍教\天忍教室内3\npc\trnpc02\trnpc02.lua",
            id_range: (131, 150),
            only: None,
            teaches_req_31_to_60: true,
        },
        HomeTrainerCase {
            faction: "昆仑派",
            script: r"\script\西北北区\昆仑派\昆仑派\npc\路人_小寒.lua",
            id_range: (167, 184),
            only: None,
            teaches_req_31_to_60: true,
        },
        HomeTrainerCase {
            faction: "丐帮",
            script: r"\script\中原南区\丐帮\丐帮\npc\路人_何人我.lua",
            id_range: (115, 130),
            only: None,
            teaches_req_31_to_60: true,
        },
        HomeTrainerCase {
            faction: "峨嵋派",
            script: r"\script\西南北区\峨嵋派\峨嵋派\npc\emnpc09\emnpc09.lua",
            id_range: (77, 94),
            only: Some(&[82]),
            teaches_req_31_to_60: false,
        },
        HomeTrainerCase {
            faction: "少林派",
            script: r"\script\中原北区\少林派\方丈禅室\npc\路人_方丈玄因.lua",
            id_range: (3, 21),
            only: Some(&[3, 4, 5, 6, 7, 8, 9, 11, 12, 13, 15, 16]),
            teaches_req_31_to_60: true,
        },
        HomeTrainerCase {
            faction: "五毒教",
            script: r"\script\江南区\五毒教\墨蛛寨\npc\路人_桑珠.lua",
            id_range: (60, 76),
            only: Some(&[60, 61, 62, 64, 66, 67, 68, 69, 70]),
            teaches_req_31_to_60: true,
        },
        HomeTrainerCase {
            faction: "峨嵋派",
            script: r"\script\西南北区\峨嵋派\前殿\npc\emnpc07\emnpc07.lua",
            id_range: (77, 94),
            only: Some(&[77, 79, 81, 83, 84, 85, 86, 87]),
            teaches_req_31_to_60: true,
        },
        HomeTrainerCase {
            faction: "翠烟门",
            script: r"\script\西南南区\翠烟门\主房\npc\路人_尹含烟.lua",
            id_range: (95, 114),
            only: Some(&[95, 96, 97, 100, 101, 103, 104, 105, 106, 107]),
            teaches_req_31_to_60: true,
        },
    ];

    const ALL_FACTION_NAMES: &[&str] = &["少林派", "天王帮", "唐门", "五毒教", "峨嵋派", "翠烟门", "丐帮", "天忍教", "武当派", "昆仑派"];

    fn home_trainer_expected(skills_txt: &HashMap<u16, (String, i32)>, vanished: &HashSet<u16>, case: &HomeTrainerCase) -> Vec<(u16, i32, String)> {
        let mut out: Vec<(u16, i32, String)> = (case.id_range.0..=case.id_range.1)
            .filter_map(|id| skills_txt.get(&id).map(|(n, r)| (id, *r, n.clone())))
            .filter(|(id, r, n)| *r <= 60 && !n.contains("取消") && *id != 94 && *id != 53 && !vanished.contains(id))
            .filter(|(id, r, _)| {
                *r <= 20 || !BALING_FACTION_CASES.iter().any(|c| c.faction == case.faction && c.skills.iter().any(|s| s.0 == *id))
            })
            .filter(|(id, r, _)| if *r > 30 { case.teaches_req_31_to_60 } else { case.only.is_none_or(|o| o.contains(id)) })
            .collect();
        out.sort_unstable();
        out
    }

    #[test]
    fn home_trainers_teach_each_skill_at_its_req_level_only_to_their_own_faction() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let skills_txt = skills_txt_rows(&root);
        let vanished = vanished_child_skill_ids(&root);
        let only_baling: HashMap<i32, (i32, i32)> = HashMap::from([(53, (50432, 100864))]);

        for case in HOME_TRAINER_CASES {
            let label = case.faction;
            let expected = home_trainer_expected(&skills_txt, &vanished, case);
            assert!(!expected.is_empty(), "{label}");
            if case.only.is_none() {
                assert!(expected.len() >= 7, "{label}: whole faction set expected, got {expected:?}");
            }
            let src = root.read_text(case.script).unwrap_or_else(|e| panic!("{label}: {e}"));
            for (id, req, name) in &expected {
                assert!(src.contains(&format!("{{{id}, {req}, \"{name}\"}}")), "{label}: table row for {id} {name} req {req}");
            }
            assert_eq!(src.matches("AddMagic(").count(), 1, "{label}: single dedup'd AddMagic call site");
            assert!(src.contains("HaveMagic(") && src.contains(&format!("GetFaction() == \"{}\"", case.faction)), "{label}");

            let series = BALING_FACTION_CASES.iter().find(|c| c.faction == case.faction).unwrap().series;
            for level in 1..=60 {
                let mut pv = baling_view(&tables, series, 1, level);
                pv.stats.faction = case.faction.to_string();
                let out = run_script(&root, &tables, &only_baling, case.script, "main", &mut pv).unwrap();
                let want: Vec<u16> = expected.iter().filter(|(_, r, _)| *r <= level).map(|(i, _, _)| *i).collect();
                assert_eq!(learned_non_basic(&pv), want, "{label}: level {level}");
                assert_eq!(out.skills_changed, !want.is_empty(), "{label}: level {level}");
                let learn_msgs: Vec<&String> = out.messages.iter().filter(|m| m.starts_with("Học được kỹ năng")).collect();
                assert_eq!(learn_msgs.len(), want.len(), "{label}: level {level}: {:?}", out.messages);
                for m in &out.messages {
                    assert!(!m.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)), "{label}: untranslated {m}");
                }
                assert!(matches!(out.dialog, Some(LuaDialog::Select { ref options, .. }) if options.is_empty()), "{label}");
                for s in &pv.stats.skills {
                    if !CharacterStats::is_basic_attack(s.id) {
                        assert_eq!(s.level, 0, "{label}: skill {} starts at level 0", s.id);
                    }
                }
                let again = run_script(&root, &tables, &only_baling, case.script, "main", &mut pv).unwrap();
                assert!(!again.skills_changed, "{label}: level {level}: second talk teaches nothing");
                assert!(again.messages.iter().all(|m| !m.starts_with("Học được kỹ năng")), "{label}");
                assert_eq!(learned_non_basic(&pv), want, "{label}: level {level}: no duplicates");
            }

            let recruiter = BALING_FACTION_CASES.iter().find(|c| c.faction == case.faction).unwrap();
            let recruiter_script = format!(r"\script\两湖区\巴陵县\npc\{}", recruiter.file);
            let mut pj = baling_view(&tables, series, 1, 10);
            run_script(&root, &tables, &only_baling, &recruiter_script, "go", &mut pj).unwrap();
            assert_eq!(pj.stats.faction, case.faction, "{label}");
            let join_set: Vec<u16> = recruiter.skills.iter().map(|s| s.0).collect();
            let mut join_sorted = join_set.clone();
            join_sorted.sort_unstable();
            assert_eq!(learned_non_basic(&pj), join_sorted, "{label}: join set unchanged");
            run_script(&root, &tables, &only_baling, case.script, "main", &mut pj).unwrap();
            let mut want10: Vec<u16> = expected.iter().filter(|(_, r, _)| *r <= 10).map(|(i, _, _)| *i).chain(join_set.iter().copied()).collect();
            want10.sort_unstable();
            want10.dedup();
            assert_eq!(learned_non_basic(&pj), want10, "{label}: lv10 after join + trainer");
            pj.stats.level = 20;
            run_script(&root, &tables, &only_baling, case.script, "main", &mut pj).unwrap();
            let mut want20: Vec<u16> = expected.iter().filter(|(_, r, _)| *r <= 20).map(|(i, _, _)| *i).chain(join_set.iter().copied()).collect();
            want20.sort_unstable();
            want20.dedup();
            assert_eq!(learned_non_basic(&pj), want20, "{label}: lv20 union of join set and trainer set");
            pj.stats.level = 29;
            run_script(&root, &tables, &only_baling, case.script, "main", &mut pj).unwrap();
            assert_eq!(learned_non_basic(&pj), want20, "{label}: lv29 adds nothing over lv20");
            pj.stats.level = 30;
            run_script(&root, &tables, &only_baling, case.script, "main", &mut pj).unwrap();
            let mut want30: Vec<u16> = expected.iter().filter(|(_, r, _)| *r <= 30).map(|(i, _, _)| *i).chain(join_set.iter().copied()).collect();
            want30.sort_unstable();
            want30.dedup();
            assert_eq!(learned_non_basic(&pj), want30, "{label}: lv30 union of join set and trainer set");
            pj.stats.level = 39;
            run_script(&root, &tables, &only_baling, case.script, "main", &mut pj).unwrap();
            assert_eq!(learned_non_basic(&pj), want30, "{label}: lv39 adds nothing over lv30");
            pj.stats.level = 40;
            run_script(&root, &tables, &only_baling, case.script, "main", &mut pj).unwrap();
            let mut want40: Vec<u16> = expected.iter().filter(|(_, r, _)| *r <= 40).map(|(i, _, _)| *i).chain(join_set.iter().copied()).collect();
            want40.sort_unstable();
            want40.dedup();
            assert_eq!(learned_non_basic(&pj), want40, "{label}: lv40 union of join set and trainer set");
            pj.stats.level = 49;
            run_script(&root, &tables, &only_baling, case.script, "main", &mut pj).unwrap();
            assert_eq!(learned_non_basic(&pj), want40, "{label}: lv49 adds nothing over lv40");
            pj.stats.level = 50;
            run_script(&root, &tables, &only_baling, case.script, "main", &mut pj).unwrap();
            let mut want50: Vec<u16> = expected.iter().filter(|(_, r, _)| *r <= 50).map(|(i, _, _)| *i).chain(join_set.iter().copied()).collect();
            want50.sort_unstable();
            want50.dedup();
            assert_eq!(learned_non_basic(&pj), want50, "{label}: lv50 union of join set and trainer set");
            pj.stats.level = 59;
            run_script(&root, &tables, &only_baling, case.script, "main", &mut pj).unwrap();
            assert_eq!(learned_non_basic(&pj), want50, "{label}: lv59 adds nothing over lv50");
            pj.stats.level = 60;
            run_script(&root, &tables, &only_baling, case.script, "main", &mut pj).unwrap();
            let mut want60: Vec<u16> = expected.iter().map(|(i, _, _)| *i).chain(join_set.iter().copied()).collect();
            want60.sort_unstable();
            want60.dedup();
            assert_eq!(learned_non_basic(&pj), want60, "{label}: lv60 union of join set and trainer set");
            let total = pj.stats.skills.iter().filter(|s| !CharacterStats::is_basic_attack(s.id)).count();
            assert_eq!(total, want60.len(), "{label}: no duplicated skill rows");

            for other in ALL_FACTION_NAMES.iter().copied().chain([""]).filter(|f| *f != case.faction) {
                let mut po = baling_view(&tables, series, 1, 60);
                po.stats.faction = other.to_string();
                let out = run_script(&root, &tables, &only_baling, case.script, "main", &mut po).unwrap();
                assert!(!out.skills_changed, "{label}: {other:?} must not learn");
                assert!(learned_non_basic(&po).is_empty(), "{label}/{other:?}");
                assert!(out.messages.is_empty(), "{label}/{other:?}: {:?}", out.messages);
                assert!(matches!(out.dialog, Some(LuaDialog::Select { ref options, .. }) if options.is_empty()), "{label}/{other:?}");
            }
        }
    }

    #[test]
    fn recruiter_plus_trainers_cover_the_whole_req_20_faction_range_at_lv20() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let skills_txt = skills_txt_rows(&root);
        let only_baling: HashMap<i32, (i32, i32)> = HashMap::from([(53, (50432, 100864))]);

        let mut factions: Vec<&str> = HOME_TRAINER_CASES.iter().map(|c| c.faction).collect();
        factions.sort_unstable();
        factions.dedup();
        assert_eq!(factions.len(), 9);
        for faction in factions {
            let range = HOME_TRAINER_CASES.iter().find(|c| c.faction == faction).unwrap().id_range;
            let full: Vec<u16> = (range.0..=range.1)
                .filter_map(|id| skills_txt.get(&id).map(|(n, r)| (id, *r, n.clone())))
                .filter(|(id, r, n)| *r <= 20 && !n.contains("取消") && *id != 94)
                .map(|(id, _, _)| id)
                .collect();
            let recruiter = BALING_FACTION_CASES.iter().find(|c| c.faction == faction).unwrap();
            let recruiter_script = format!(r"\script\两湖区\巴陵县\npc\{}", recruiter.file);
            let mut pv = baling_view(&tables, recruiter.series, 1, 20);
            run_script(&root, &tables, &only_baling, &recruiter_script, "go", &mut pv).unwrap();
            assert_eq!(pv.stats.faction, faction);
            for case in HOME_TRAINER_CASES.iter().filter(|c| c.faction == faction) {
                run_script(&root, &tables, &only_baling, case.script, "main", &mut pv).unwrap();
            }
            let learned = learned_non_basic(&pv);
            for id in &full {
                assert!(learned.contains(id), "{faction}: skill {id} has no way to be learned by lv20 (learned {learned:?})");
            }
            let late: Vec<u16> = recruiter.skills.iter().filter(|s| s.2 > 20).map(|s| s.0).collect();
            for id in &learned {
                assert!(
                    full.contains(id) || late.contains(id),
                    "{faction}: skill {id} is outside the faction's Req<=20 range and not a join skill"
                );
            }
        }
    }

    #[test]
    fn trainers_open_every_req_21_to_60_skill_at_its_req_level_for_all_ten_factions() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let skills_txt = skills_txt_rows(&root);
        let vanished = vanished_child_skill_ids(&root);
        assert!(!vanished.is_empty());
        let mut req_41_to_50: Vec<u16> = Vec::new();
        let mut req_51_to_60: Vec<u16> = Vec::new();
        let loaded: HashMap<i32, (i32, i32)> = HashMap::from([(53, (50432, 100864)), (25, (127424, 167520))]);
        let tangmen = r"\script\两湖区\巴陵县\npc\巴陵县_唐门弟子对话.lua";
        let cases: [(&str, &str, (u16, u16), &[u16], &[u16]); 10] = [
            ("少林派", r"\script\中原北区\少林派\方丈禅室\npc\路人_方丈玄因.lua", (3, 21), &[15, 16], &[14]),
            ("天王帮", r"\script\两湖区\天王帮\前殿\npc\twnpc02\twnpc02.lua", (23, 42), &[34, 35, 36], &[]),
            ("唐门", tangmen, (43, 59), &[50, 51, 52], &[]),
            ("五毒教", r"\script\江南区\五毒教\墨蛛寨\npc\路人_桑珠.lua", (60, 76), &[68, 69, 70], &[]),
            ("峨嵋派", r"\script\西南北区\峨嵋派\前殿\npc\emnpc07\emnpc07.lua", (77, 94), &[85, 86, 87], &[]),
            ("翠烟门", r"\script\西南南区\翠烟门\主房\npc\路人_尹含烟.lua", (95, 114), &[105, 106, 107], &[]),
            ("丐帮", r"\script\中原南区\丐帮\丐帮\npc\路人_何人我.lua", (115, 130), &[123, 124], &[122]),
            ("天忍教", r"\script\中原北区\天忍教\天忍教室内3\npc\trnpc02\trnpc02.lua", (131, 150), &[141, 142, 143, 144], &[]),
            ("武当派", r"\script\中原南区\武当派\紫霄大殿\npc\wdnpc02\wdnpc02.lua", (151, 166), &[158, 159, 160], &[]),
            ("昆仑派", r"\script\西北北区\昆仑派\昆仑派\npc\路人_小寒.lua", (167, 184), &[176, 177, 178], &[]),
        ];
        let talk = |script: &str, pv: &mut ScriptPlayerView| run_script(&root, &tables, &loaded, script, "main", pv).unwrap();
        let learn_messages = |out: &ScriptOutcome| out.messages.iter().filter(|m| m.starts_with("Học được kỹ năng")).count();

        for (faction, script, range, targets, joined) in cases {
            let in_tier: Vec<u16> = (range.0..=range.1)
                .filter(|id| skills_txt.get(id).is_some_and(|(n, r)| (21..=30).contains(r) && !n.contains("取消") && *id != 94 && *id != 53 && !vanished.contains(id)))
                .collect();
            let mut all: Vec<u16> = targets.iter().chain(joined).copied().collect();
            all.sort_unstable();
            assert_eq!(in_tier, all, "{faction}: Req 21..30 set from Skills.txt");
            let in_upper_tier: Vec<u16> = (range.0..=range.1)
                .filter(|id| skills_txt.get(id).is_some_and(|(n, r)| (31..=60).contains(r) && !n.contains("取消") && *id != 53 && *id != 94 && !vanished.contains(id)))
                .collect();
            assert!(in_upper_tier.iter().all(|id| !vanished.contains(id)), "{faction}: event child skill in the target set");
            let tier_50: Vec<u16> = in_upper_tier.iter().filter(|id| (41..=50).contains(&skills_txt[*id].1)).copied().collect();
            if faction == "翠烟门" {
                assert_eq!(tier_50, [113, 114], "{faction}: Req 41..50 set from Skills.txt");
            }
            req_41_to_50.extend(tier_50);
            let tier_60: Vec<u16> = in_upper_tier.iter().filter(|id| (51..=60).contains(&skills_txt[*id].1)).copied().collect();
            if faction == "唐门" {
                assert!(tier_60.is_empty(), "{faction}: no Req 51..60 skill in the range: {tier_60:?}");
            } else {
                assert_eq!(tier_60.len(), 1, "{faction}: Req 51..60 set from Skills.txt: {tier_60:?}");
                assert!(tier_60.iter().all(|id| skills_txt[id].1 == 60), "{faction}: {tier_60:?}");
            }
            if faction == "翠烟门" {
                assert_eq!(tier_60, [111], "{faction}: Req 51..60 set from Skills.txt");
                assert!(vanished.contains(&112));
            }
            req_51_to_60.extend(tier_60);
            for tier in [31..=40, 41..=50] {
                assert!(in_upper_tier.iter().any(|id| tier.contains(&skills_txt[id].1)), "{faction}: Req {tier:?} set from Skills.txt");
            }

            let recruiter = BALING_FACTION_CASES.iter().find(|c| c.faction == faction);
            let (recruiter_script, series) = match recruiter {
                Some(c) => (format!(r"\script\两湖区\巴陵县\npc\{}", c.file), c.series),
                None => (tangmen.to_string(), 1),
            };
            let join_late: Vec<u16> = recruiter
                .map(|c| c.skills.iter().filter(|s| s.2 > 20).map(|s| s.0).collect())
                .unwrap_or_default();
            for id in joined {
                assert!(join_late.contains(id), "{faction}: {id} comes from the recruiter");
            }
            let scripts: Vec<&str> = if recruiter.is_some() {
                let mut v: Vec<&str> = HOME_TRAINER_CASES.iter().filter(|c| c.faction == faction).map(|c| c.script).collect();
                assert!(v.contains(&script), "{faction}");
                v.sort_unstable();
                v
            } else {
                vec![script]
            };
            let src = root.read_text(script).unwrap();
            for id in targets {
                let (name, req) = &skills_txt[id];
                assert!(src.contains(&format!("{{{id}, {req}, \"{name}\"}}")), "{faction}: table row for {id}");
            }
            for id in joined {
                assert!(!src.contains(&format!("{{{id}, ")), "{faction}: {id} is a join skill, not a trainer row");
            }
            let (upper_joined, upper_targets): (Vec<u16>, Vec<u16>) = in_upper_tier.iter().partition(|id| join_late.contains(id));
            assert!(!upper_targets.is_empty(), "{faction}");
            for id in &upper_targets {
                let (name, req) = &skills_txt[id];
                assert!(src.contains(&format!("{{{id}, {req}, \"{name}\"}}")), "{faction}: table row for {id}");
            }
            for id in &upper_joined {
                assert!(!src.contains(&format!("{{{id}, ")), "{faction}: {id} is a join skill, not a trainer row");
            }

            let mut pv = baling_view(&tables, series, 1, 20);
            run_script(&root, &tables, &loaded, &recruiter_script, "go", &mut pv).unwrap();
            assert_eq!(pv.stats.faction, faction);
            for s in &scripts {
                talk(s, &mut pv);
            }
            let at20 = learned_non_basic(&pv);
            for level in 21..=29 {
                pv.stats.level = level;
                for s in &scripts {
                    let out = talk(s, &mut pv);
                    assert_eq!(learn_messages(&out), 0, "{faction}: level {level}: {:?}", out.messages);
                }
                assert_eq!(learned_non_basic(&pv), at20, "{faction}: level {level}");
            }
            for id in targets {
                assert_eq!(pv.stats.have_magic(*id), -1, "{faction}: {id} must wait for its ReqLevel");
            }

            pv.stats.level = 30;
            let mut messages = Vec::new();
            for s in &scripts {
                messages.extend(talk(s, &mut pv).messages);
            }
            let learned: Vec<&String> = messages.iter().filter(|m| m.starts_with("Học được kỹ năng")).collect();
            assert_eq!(learned.len(), targets.len(), "{faction}: {messages:?}");
            for m in &messages {
                assert!(!m.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)), "{faction}: untranslated {m}");
            }
            let mut want: Vec<u16> = at20.iter().chain(targets).copied().collect();
            want.sort_unstable();
            assert_eq!(learned_non_basic(&pv), want, "{faction}: lv30");
            let now = learned_non_basic(&pv);
            for id in (range.0..=range.1).filter(|id| {
                skills_txt.get(id).is_some_and(|(n, r)| *r <= 30 && !n.contains("取消") && *id != 94 && *id != 53 && !vanished.contains(id))
            }) {
                assert_eq!(now.iter().filter(|x| **x == id).count(), 1, "{faction}: skill {id} known exactly once at lv30");
            }
            for id in &now {
                let (_, req) = &skills_txt[id];
                assert!(*req <= 30 || join_late.contains(id), "{faction}: {id} is beyond lv30 and not a join skill");
            }
            for s in &scripts {
                assert_eq!(learn_messages(&talk(s, &mut pv)), 0, "{faction}: repeat");
            }
            assert_eq!(learned_non_basic(&pv), want, "{faction}: repeat keeps the set");

            let at30 = want;
            let mut want = at30.clone();
            for level in 31..=60 {
                let due: Vec<u16> = upper_targets.iter().filter(|id| skills_txt[*id].1 == level).copied().collect();
                for id in &due {
                    assert_eq!(pv.stats.have_magic(*id), -1, "{faction}: {id} must wait for its ReqLevel {level}");
                }
                pv.stats.level = level;
                let mut messages = Vec::new();
                for s in &scripts {
                    messages.extend(talk(s, &mut pv).messages);
                }
                let learned = messages.iter().filter(|m| m.starts_with("Học được kỹ năng")).count();
                assert_eq!(learned, due.len(), "{faction}: level {level}: {messages:?}");
                for m in &messages {
                    assert!(!m.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)), "{faction}: untranslated {m}");
                }
                want.extend(&due);
                want.sort_unstable();
                assert_eq!(learned_non_basic(&pv), want, "{faction}: level {level}");
                if [40, 50, 60].contains(&level) {
                    let now = learned_non_basic(&pv);
                    for id in (range.0..=range.1).filter(|id| {
                        skills_txt.get(id).is_some_and(|(n, r)| *r <= level && !n.contains("取消") && *id != 94 && *id != 53 && !vanished.contains(id))
                    }) {
                        assert_eq!(now.iter().filter(|x| **x == id).count(), 1, "{faction}: skill {id} known exactly once at lv{level}");
                    }
                    for id in &now {
                        let (_, req) = &skills_txt[id];
                        assert!(*req <= level, "{faction}: {id} is beyond lv{level}");
                    }
                }
            }
            let src = root.read_text(script).unwrap();
            for id in &vanished {
                assert!(!src.contains(&format!("{{{id}, ")), "{faction}: event child skill {id} has a trainer row");
                if (range.0..=range.1).contains(id) {
                    assert_eq!(pv.stats.have_magic(*id), -1, "{faction}: event child skill {id} learned by lv60");
                }
            }
            for level in [50, 60] {
                pv.stats.level = level;
                for s in &scripts {
                    assert_eq!(learn_messages(&talk(s, &mut pv)), 0, "{faction}: repeat at level {level}");
                }
                assert_eq!(learned_non_basic(&pv), want, "{faction}: level {level} keeps the Req<=60 set");
            }

            for other in ALL_FACTION_NAMES.iter().copied().chain([""]).filter(|f| *f != faction) {
                let mut po = baling_view(&tables, series, 1, 60);
                po.stats.faction = other.to_string();
                let out = talk(script, &mut po);
                assert_eq!(learn_messages(&out), 0, "{faction}/{other:?}: {:?}", out.messages);
                for id in targets.iter().chain(joined).chain(&in_upper_tier) {
                    assert_eq!(po.stats.have_magic(*id), -1, "{faction}/{other:?}: {id}");
                }
            }
        }
        assert_eq!(req_41_to_50.len(), 21, "Req 41..50 targets of all ten factions: {req_41_to_50:?}");
        assert_eq!(req_51_to_60, [21, 42, 76, 92, 111, 128, 150, 166, 182], "Req 51..60 targets of all ten factions");
    }

    #[test]
    fn standard_lua_computes_deer_and_hedgehog_stats() {
        let Some(root) = server_data() else { return };
        let mut eval = NpcLevelScriptEvaluator::new(&root);
        let animal_params = NpcFormulaParams {
            exp_param: 100.0, exp_p1: 0.0, exp_p2: 10.0, exp_p3: 50.0,
            life_param: 100.0, life_p1: 0.5, life_p2: 20.0, life_p3: 50.0,
            ar_param: 100.0, ar_p1: 0.07, ar_p2: 2.5, ar_p3: 10.0,
            def_param: 100.0, def_p1: 0.1, def_p2: 2.5, def_p3: 10.0,
            min_dmg_param: 100.0, min_dmg_p1: 0.01, min_dmg_p2: 0.1, min_dmg_p3: 3.0,
            max_dmg_param: 100.0, max_dmg_p1: 0.01, max_dmg_p2: 0.3, max_dmg_p3: 3.0,
        };
        let stats = eval.eval(r"\script\npclevelscript\standard.lua", 1, &animal_params);
        assert_eq!(stats.hp_max, 53);
        assert_eq!(stats.exp, 45);
        assert!(stats.min_dmg >= 3, "expected min_dmg >= 3, got {}", stats.min_dmg);
    }

    #[test]
    fn baling_east_gate_trap_toggles_fight_state_and_pos() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let loaded_worlds = HashMap::new();
        let script = r"\script\两湖区\巴陵县\trap\巴陵县东门.lua";
        let mut pv = ScriptPlayerView {
            name: String::new(),
            world: 53,
            x: 52864,
            y: 103680,
            stats: CharacterStats::new_wood(&tables),
            now: 0,
        };
        assert_eq!(pv.stats.fight_state, 0);

        let out_leave = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv).unwrap();
        assert_eq!(pv.stats.fight_state, 1);
        assert_eq!(out_leave.warped, Some((53, 1654 * 32, 3242 * 32)));

        let out_enter = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv).unwrap();
        assert_eq!(pv.stats.fight_state, 0);
        assert_eq!(out_enter.warped, Some((53, 1652 * 32, 3237 * 32)));
    }

    #[test]
    fn baling_martial_master_quest_teaches_khinh_cong_210() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let loaded_worlds = HashMap::new();
        let master = r"\script\两湖区\巴陵县\npc\巴陵县武师.lua";
        let stake = r"\script\两湖区\巴陵县\npc\巴陵县木桩.lua";
        let sandbag = r"\script\两湖区\巴陵县\npc\巴陵县沙袋.lua";
        let dummy = r"\script\两湖区\巴陵县\npc\巴陵县木人.lua";

        let mut pv = ScriptPlayerView {
            name: String::new(),
            world: 53,
            x: 53493,
            y: 95313,
            stats: CharacterStats::new_wood(&tables),
            now: 0,
        };

        // Step 0: Say("Võ Sư: ...", 2, "Học/yes", "Không học/no"); cash == 0 -> rejected, Task(33) stays 0
        let o0 = run_script(&root, &tables, &loaded_worlds, master, "main", &mut pv).unwrap();
        assert!(matches!(
            o0.dialog,
            Some(LuaDialog::Select { ref text, ref options })
                if text.contains("Võ Sư:") && options.iter().any(|(l, _)| l == "Học") && options.iter().any(|(l, _)| l == "Không học")
        ));
        run_script(&root, &tables, &loaded_worlds, master, "yes", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&33).copied().unwrap_or(0), 0);

        // Give 50 silver -> pay 50, Task(33) becomes 2
        pv.stats.cash = 50;
        run_script(&root, &tables, &loaded_worlds, master, "yes", &mut pv).unwrap();
        assert_eq!(pv.stats.cash, 0);
        assert_eq!(pv.stats.tasks.get(&33).copied().unwrap_or(0), 2);

        // Step 1: Kill 50 木桩 -> Task(33) advances to 4
        for _ in 0..50 {
            run_script(&root, &tables, &loaded_worlds, stake, "OnDeath", &mut pv).unwrap();
        }
        assert_eq!(pv.stats.task_temps.get(&28).copied().unwrap_or(0), 50);
        run_script(&root, &tables, &loaded_worlds, master, "main", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&33).copied().unwrap_or(0), 4);

        // Step 2: Kill 50 沙袋 -> Task(33) advances to 6
        for _ in 0..50 {
            run_script(&root, &tables, &loaded_worlds, sandbag, "OnDeath", &mut pv).unwrap();
        }
        assert_eq!(pv.stats.task_temps.get(&29).copied().unwrap_or(0), 50);
        run_script(&root, &tables, &loaded_worlds, master, "main", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&33).copied().unwrap_or(0), 6);

        // Step 3: Kill 50 木人 -> Martial Master teaches Khinh Công (210, lv 1) and Task(33) = 10
        for _ in 0..50 {
            run_script(&root, &tables, &loaded_worlds, dummy, "OnDeath", &mut pv).unwrap();
        }
        assert_eq!(pv.stats.task_temps.get(&30).copied().unwrap_or(0), 50);
        let fin = run_script(&root, &tables, &loaded_worlds, master, "main", &mut pv).unwrap();
        assert!(fin.skills_changed);
        assert!(fin.messages.iter().any(|m| m == "Chúc mừng ngươi đã học thành Khinh Công!"));
        assert_eq!(pv.stats.have_magic(210), 1);
        assert_eq!(pv.stats.tasks.get(&33).copied().unwrap_or(0), 10);
    }

    #[test]
    fn lua_candidates_env_first() {
        let candidates = lua_candidates(Some("  /custom/liblua.so  "));
        assert_eq!(candidates.first().map(String::as_str), Some("/custom/liblua.so"));
    }

    #[test]
    fn lua_candidates_blank_env_ignored() {
        for env_override in [None, Some(""), Some("   ")] {
            let candidates = lua_candidates(env_override);
            assert_eq!(candidates.first().map(String::as_str), Some("liblua5.4.so.0"));
        }
    }

    #[test]
    fn lua_candidates_include_linux_and_homebrew_dylib() {
        let candidates = lua_candidates(None);
        assert!(candidates.iter().any(|c| c == "liblua5.4.so.0"));
        assert!(candidates
            .iter()
            .any(|c| c == "/opt/homebrew/opt/lua@5.4/lib/liblua.5.4.dylib"));
    }

    #[test]
    fn active_candidates_valid_env_only() {
        let candidates = active_candidates(Some("  /custom/liblua.so  "));
        assert_eq!(candidates, vec!["/custom/liblua.so".to_string()]);
    }

    #[test]
    fn active_candidates_blank_env_uses_defaults() {
        for env_override in [None, Some(""), Some("   ")] {
            let candidates = active_candidates(env_override);
            assert!(candidates.iter().any(|c| c == "liblua5.4.so.0"));
            assert!(candidates
                .iter()
                .any(|c| c == "/opt/homebrew/opt/lua@5.4/lib/liblua.5.4.dylib"));
        }
    }

    #[test]
    fn return_from_portal_uses_only_stored_town_portal_point_once() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let mut loaded_worlds = HashMap::new();
        loaded_worlds.insert(53, (50432, 100864));
        loaded_worlds.insert(25, (127424, 167520));
        let go = r"\script\两湖区\巴陵县\npc\巴陵县_唐门弟子对话.lua";
        let portals = [
            r"\script\西南北区\唐门\唐门\obj\西南北区-唐门-传送门1.lua",
            r"\script\西南北区\唐门\唐门\obj\西南北区-唐门-传送门2.lua",
        ];
        for portal in portals {
            let mut pv = grant_view(&tables, 0, 0);
            pv.stats.level = 10;
            assert_eq!(pv.stats.return_pos, (0, 0, 0));

            let out = run_script(&root, &tables, &loaded_worlds, portal, "main", &mut pv).unwrap();
            assert_eq!(out.warped, None, "{portal}");
            assert_eq!((pv.world, pv.x, pv.y), (53, 50432, 100864));
            assert_eq!(pv.stats.return_pos, (0, 0, 0));

            let out = run_script(&root, &tables, &loaded_worlds, go, "go", &mut pv).unwrap();
            assert_eq!(out.warped, Some((25, 127424, 167520)));
            assert_eq!((pv.world, pv.x, pv.y), (25, 127424, 167520));
            assert_eq!(pv.stats.return_pos, (0, 0, 0));

            let out = run_script(&root, &tables, &loaded_worlds, portal, "main", &mut pv).unwrap();
            assert_eq!(out.warped, None, "{portal}");
            assert_eq!((pv.world, pv.x, pv.y), (25, 127424, 167520));

            let mut kept = grant_view(&tables, 0, 0);
            kept.stats.level = 10;
            kept.stats.return_pos = (77, 11, 22);
            loaded_worlds.insert(77, (0, 0));
            run_script(&root, &tables, &loaded_worlds, go, "go", &mut kept).unwrap();
            assert_eq!((kept.world, kept.x, kept.y), (25, 127424, 167520));
            assert_eq!(kept.stats.return_pos, (77, 11, 22), "NewWorld must not touch return_pos");

            kept.stats.fight_state = 0;
            let out = run_script(&root, &tables, &loaded_worlds, portal, "main", &mut kept).unwrap();
            assert_eq!(out.warped, Some((77, 11, 22)), "{portal}");
            assert_eq!((kept.world, kept.x, kept.y), (77, 11, 22));
            assert_eq!(kept.stats.return_pos, (0, 0, 0));
            assert_eq!(kept.stats.fight_state, 1);

            let out = run_script(&root, &tables, &loaded_worlds, portal, "main", &mut kept).unwrap();
            assert_eq!(out.warped, None, "{portal}");
            assert_eq!((kept.world, kept.x, kept.y), (77, 11, 22));
            loaded_worlds.remove(&77);

            let mut stale = grant_view(&tables, 0, 0);
            stale.stats.return_pos = (99, 1, 2);
            stale.stats.fight_state = 0;
            let out =
                run_script(&root, &tables, &loaded_worlds, portal, "main", &mut stale).unwrap();
            assert_eq!(out.warped, None);
            assert_eq!((stale.world, stale.x, stale.y), (53, 50432, 100864));
            assert_eq!(stale.stats.return_pos, (99, 1, 2));
            assert_eq!(stale.stats.fight_state, 0);
        }
    }

    fn grant_view(tables: &PlayerTables, sex: i32, cash: i32) -> ScriptPlayerView {
        let mut stats = CharacterStats::new_wood(tables);
        stats.sex = sex;
        stats.cash = cash;
        ScriptPlayerView {
            name: String::new(),
            world: 53,
            x: 50432,
            y: 100864,
            stats,
            now: 0,
        }
    }

    fn run_with_items(
        root: &DataRoot,
        tables: &PlayerTables,
        cat: &ItemCatalog,
        uid: &AtomicU32,
        script: &str,
        func: &str,
        pv: &mut ScriptPlayerView,
    ) -> ScriptOutcome {
        let mut worlds = HashMap::new();
        worlds.insert(53, (50432, 100864));
        run_script_with_items(
            root,
            tables,
            &worlds,
            script,
            func,
            None,
            pv,
            Some(ItemGrantEnv {
                catalog: cat,
                next_uid: uid,
            }),
        )
        .unwrap()
    }

    #[test]
    fn baling_newbie_task_46_xiaoyu_grants_real_boots() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let cat = ItemCatalog::load(&root);
        let uid = AtomicU32::new(5000);
        let xiaoyu = r"\script\两湖区\巴陵县\npc\巴陵县_路人4小渔对话.lua";
        let tianwang = r"\script\两湖区\巴陵县\npc\巴陵县_天王帮众对话.lua";
        for (sex, particular, name) in [(0, 0u8, "草鞋"), (1, 2u8, "绣鞋")] {
            let mut pv = grant_view(&tables, sex, 0);
            run_with_items(&root, &tables, &cat, &uid, xiaoyu, "main", &mut pv);
            run_with_items(&root, &tables, &cat, &uid, xiaoyu, "yes", &mut pv);
            assert_eq!(pv.stats.tasks.get(&46), Some(&1));
            run_with_items(&root, &tables, &cat, &uid, tianwang, "main", &mut pv);
            assert_eq!(pv.stats.tasks.get(&46), Some(&2));
            assert_eq!(pv.stats.event_items.get("枇杷丸"), Some(&1));
            assert!(pv.stats.bag.is_empty());
            let out = run_with_items(&root, &tables, &cat, &uid, xiaoyu, "main", &mut pv);
            assert_eq!(pv.stats.tasks.get(&46), Some(&3));
            assert_eq!(pv.stats.event_items.get("枇杷丸").copied().unwrap_or(0), 0);
            assert!(!pv.stats.event_items.contains_key("0"));
            assert_eq!(pv.stats.bag.len(), 1);
            let it = &pv.stats.bag[0];
            assert_eq!((it.detail, it.particular, it.level, it.series), (5, particular, 1, 0));
            assert_eq!(it.name, name);
            assert!(it.uid >= 5000);
            let shown = tables.item_names.display(name);
            let expected = match name {
                "草鞋" => "Thảo Ngoa",
                "绣鞋" => "Tú Ngoa",
                _ => unreachable!(),
            };
            assert_eq!(shown, expected);
            assert_eq!(out.messages, vec![format!("Bạn nhận được [{shown}].")]);
            assert!(!shown.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)));
            let inv = pv.stats.inv_lines(&tables.item_names);
            assert!(
                inv.lines().any(|l| l.starts_with("bag 0 ") && l.contains(&shown.replace(' ', "_"))),
                "{inv}"
            );
        }
    }

    #[test]
    fn baling_newbie_task_48_afang_grants_real_helm_after_200_cash_purchase() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let cat = ItemCatalog::load(&root);
        let uid = AtomicU32::new(7000);
        let afang = r"\script\两湖区\巴陵县\npc\巴陵县_路人9阿芳对话.lua";
        let merchant = r"\script\两湖区\巴陵县\npc\巴陵县_路人10商人对话.lua";
        for (sex, particular, name) in [(0, 6u8, "布巾"), (1, 4u8, "铜盔")] {
            let mut pv = grant_view(&tables, sex, 300);
            run_with_items(&root, &tables, &cat, &uid, afang, "main", &mut pv);
            run_with_items(&root, &tables, &cat, &uid, afang, "yes", &mut pv);
            assert_eq!(pv.stats.tasks.get(&48), Some(&1));
            run_with_items(&root, &tables, &cat, &uid, merchant, "yes", &mut pv);
            assert_eq!(pv.stats.tasks.get(&48), Some(&2));
            assert_eq!(pv.stats.cash, 100);
            assert_eq!(pv.stats.event_items.get("耳环"), Some(&1));
            assert!(pv.stats.bag.is_empty());
            let out = run_with_items(&root, &tables, &cat, &uid, afang, "main", &mut pv);
            assert_eq!(pv.stats.tasks.get(&48), Some(&0));
            assert_eq!(pv.stats.event_items.get("耳环").copied().unwrap_or(0), 0);
            assert!(!pv.stats.event_items.contains_key("0"));
            assert_eq!(pv.stats.bag.len(), 1);
            let it = &pv.stats.bag[0];
            assert_eq!((it.detail, it.particular, it.level, it.series), (7, particular, 1, 0));
            assert_eq!(it.name, name);
            assert_eq!(pv.stats.cash, 100);
            let shown = tables.item_names.display(name);
            let expected = match name {
                "布巾" => "Bố Cân",
                "铜盔" => "Đồng Khôi",
                _ => unreachable!(),
            };
            assert_eq!(shown, expected);
            assert_eq!(out.messages, vec![format!("Bạn nhận được [{shown}].")]);
            let inv = pv.stats.inv_lines(&tables.item_names);
            assert!(
                inv.lines().any(|l| l.starts_with("bag 0 ") && l.contains(&shown.replace(' ', "_"))),
                "{inv}"
            );
        }
    }

    #[test]
    fn add_item_dispatches_by_first_argument_type() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let cat = ItemCatalog::load(&root);
        let uid = AtomicU32::new(1);
        let dir = std::env::temp_dir().join(format!("jx_add_item_{}", std::process::id()));
        let script_dir = dir.join("script");
        std::fs::create_dir_all(&script_dir).unwrap();
        std::fs::write(
            script_dir.join("t.lua"),
            "function main()\nSetTask(1, AddItem(\"evt\"))\nSetTask(2, AddItem(0,5,0,1,3,0))\nSetTask(3, AddItem(0,5,99,1,0,0))\nSetTask(4, AddItem(1,5,0,1,0,0))\nSetTask(5, AddItem(0,5,0,1,7,0))\nSetTask(6, AddItem(0,5,0))\nend\n",
        )
        .unwrap();
        let troot = DataRoot::open(&dir).unwrap();
        let script = r"\script\t.lua";

        let mut pv = grant_view(&tables, 0, 0);
        let out = run_with_items(&troot, &tables, &cat, &uid, script, "main", &mut pv);
        assert_eq!(out.messages, vec!["Bạn nhận được [Thảo Ngoa]."]);
        let inv = pv.stats.inv_lines(&tables.item_names);
        assert!(inv.lines().any(|l| l.starts_with("bag 0 ") && l.contains("Thảo_Ngoa")), "{inv}");
        assert!(!inv.contains("Giày_cỏ"), "{inv}");
        let t = |k: i32| pv.stats.tasks.get(&k).copied();
        assert_eq!(
            (t(1), t(2), t(3), t(4), t(5), t(6)),
            (Some(1), Some(1), Some(0), Some(0), Some(0), Some(0))
        );
        assert_eq!(pv.stats.event_items.get("evt"), Some(&1));
        assert_eq!(pv.stats.event_items.len(), 1);
        assert_eq!(pv.stats.bag.len(), 1);
        assert_eq!(pv.stats.bag[0].series, 3);

        let mut full = grant_view(&tables, 0, 0);
        let filler = pv.stats.bag[0].clone();
        full.stats.bag = vec![filler; BAG_CAPACITY];
        let out = run_with_items(&troot, &tables, &cat, &uid, script, "main", &mut full);
        assert_eq!(full.stats.bag.len(), BAG_CAPACITY);
        assert_eq!(full.stats.tasks.get(&2), Some(&0));
        assert_eq!(out.messages, vec!["Hành trang đã đầy, không nhận được [Thảo Ngoa]."]);

        let mut worlds = HashMap::new();
        worlds.insert(53, (50432, 100864));
        let mut bare = grant_view(&tables, 0, 0);
        run_script(&troot, &tables, &worlds, script, "main", &mut bare).unwrap();
        assert!(bare.stats.bag.is_empty());
        assert_eq!(bare.stats.tasks.get(&2), Some(&0));
        assert!(!bare.stats.event_items.contains_key("0"));

        let _ = std::fs::remove_dir_all(&dir);
    }


    #[test]
    fn add_item_message_uses_vietnamese_item_name_without_han() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let cat = ItemCatalog::load(&root);
        let uid = AtomicU32::new(1);
        let dir = std::env::temp_dir().join(format!("jx_add_item_vi_{}", std::process::id()));
        let script_dir = dir.join("script");
        std::fs::create_dir_all(&script_dir).unwrap();
        std::fs::write(
            script_dir.join("t.lua"),
            "function main()\nAddItem(0,0,0,1,0,0)\nend\n",
        )
        .unwrap();
        let troot = DataRoot::open(&dir).unwrap();
        let script = r"\script\t.lua";
        let is_han = |c: char| {
            ('\u{4e00}'..='\u{9fff}').contains(&c) || ('\u{3400}'..='\u{4dbf}').contains(&c)
        };

        let mut pv = grant_view(&tables, 0, 0);
        let out = run_with_items(&troot, &tables, &cat, &uid, script, "main", &mut pv);
        assert_eq!(pv.stats.bag.len(), 1);
        assert_eq!(pv.stats.bag[0].name, "铁匕首");
        assert_eq!(out.messages, vec!["Bạn nhận được [Thiết Trủy thủ].".to_string()]);
        assert!(!out.messages.iter().any(|m| m.chars().any(is_han)), "{:?}", out.messages);

        let mut full = grant_view(&tables, 0, 0);
        let filler = pv.stats.bag[0].clone();
        full.stats.bag = vec![filler; BAG_CAPACITY];
        let out = run_with_items(&troot, &tables, &cat, &uid, script, "main", &mut full);
        assert_eq!(full.stats.bag.len(), BAG_CAPACITY);
        assert_eq!(
            out.messages,
            vec!["Hành trang đã đầy, không nhận được [Thiết Trủy thủ].".to_string()]
        );
        assert!(!out.messages.iter().any(|m| m.chars().any(is_han)), "{:?}", out.messages);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn add_item_overlay_divergent_keys_match_bag_names() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let cat = ItemCatalog::load(&root);
        let uid = AtomicU32::new(1);
        let dir = std::env::temp_dir().join(format!("jx_add_item_divergent_{}", std::process::id()));
        let script_dir = dir.join("script");
        std::fs::create_dir_all(&script_dir).unwrap();
        std::fs::write(
            script_dir.join("t.lua"),
            "function main()\n\
AddItem(0,5,0,1,0,0)\n\
AddItem(0,5,2,1,0,0)\n\
AddItem(0,7,6,1,0,0)\n\
AddItem(0,7,4,1,0,0)\n\
end\n",
        )
        .unwrap();
        let troot = DataRoot::open(&dir).unwrap();
        let script = r"\script\t.lua";

        let mut pv = grant_view(&tables, 0, 0);
        let out = run_with_items(&troot, &tables, &cat, &uid, script, "main", &mut pv);
        let expected = [("草鞋", "Thảo Ngoa"), ("绣鞋", "Tú Ngoa"), ("布巾", "Bố Cân"), ("铜盔", "Đồng Khôi")];
        let messages: Vec<String> = expected
            .iter()
            .map(|(_, vi)| format!("Bạn nhận được [{vi}]."))
            .collect();
        assert_eq!(out.messages, messages);
        assert_eq!(pv.stats.bag.len(), expected.len());
        let inv = pv.stats.inv_lines(&tables.item_names);
        for (i, (zh, vi)) in expected.iter().enumerate() {
            assert_eq!(pv.stats.bag[i].name, *zh);
            let token = vi.replace(' ', "_");
            assert!(
                inv.lines().any(|l| l.starts_with(&format!("bag {i} ")) && l.contains(&token)),
                "{inv}"
            );
        }
        for old in ["Giày_cỏ", "Giày_thêu", "Khăn_vải", "Đồng_khôi"] {
            assert!(!inv.contains(old), "{inv}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn assert_add_item_magic(cat: &ItemCatalog, line: &crate::item::MagicLine, slot: usize, detail: u8, series: u8, max_level: i32) {
        let want_prefix = slot % 2 == 0;
        let ok = cat.magic_rows.iter().any(|row| {
            row.attr_id == line.attr_id
                && row.is_prefix == want_prefix
                && row.req_level <= max_level
                && row.series_req.is_none_or(|s| s == series)
                && row.drop_rates[usize::from(detail)] > 0
                && (row.min_val..=row.max_val).contains(&line.val)
        });
        assert!(ok, "magic line {line:?} slot {slot} must come from magicattrib");
    }

    #[test]
    fn add_item_reads_all_cpp_args_genres_and_item_levels() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let cat = ItemCatalog::load(&root);
        let uid = AtomicU32::new(100);
        let dir = std::env::temp_dir().join(format!("jx_add_item_args_{}", std::process::id()));
        let script_dir = dir.join("script");
        std::fs::create_dir_all(&script_dir).unwrap();
        std::fs::write(
            script_dir.join("t.lua"),
            "function main()\n\
SetTask(1, AddItem(0,5,0,1))\n\
SetTask(2, AddItem(0,5,2,1,3))\n\
SetTask(3, AddItem(0,2,0,8,3,50,6,6,0,0,0,0))\n\
SetTask(4, AddItem(0,2,0,8,3,50,6,6,6,6,0,0))\n\
SetTask(5, AddItem(0,2,0,8,3,50,0,6,6,6,6,6))\n\
SetTask(6, AddItem(1,0,0,1,0,0,0))\n\
SetTask(7, AddItem(0,2,0,8,3,50,6))\n\
end\n",
        )
        .unwrap();
        let troot = DataRoot::open(&dir).unwrap();
        let mut pv = grant_view(&tables, 0, 0);
        run_with_items(&troot, &tables, &cat, &uid, r"\script\t.lua", "main", &mut pv);
        for k in 1..=7 {
            assert_eq!(pv.stats.tasks.get(&k), Some(&1), "AddItem call {k} must succeed");
        }
        assert_eq!(pv.stats.bag.len(), 7);

        let four = &pv.stats.bag[0];
        assert_eq!((four.name.as_str(), four.detail, four.particular, four.level, four.series), ("草鞋", 5, 0, 1, 0));
        assert!(four.magic.is_empty());
        assert_eq!(four.quality, 0);

        let five = &pv.stats.bag[1];
        assert_eq!((five.name.as_str(), five.detail, five.particular, five.level, five.series), ("绣鞋", 5, 2, 1, 3));
        assert!(five.magic.is_empty());
        assert_eq!(five.quality, 0);

        let two_lines = &pv.stats.bag[2];
        assert_eq!((two_lines.name.as_str(), two_lines.detail, two_lines.particular, two_lines.level, two_lines.series), ("明静袈裟", 2, 0, 8, 3));
        assert_eq!(two_lines.magic.len(), 2, "12 args [6,6,0,0,0,0] => prefix+postfix");
        assert_eq!(two_lines.quality, 1);
        assert_ne!(two_lines.magic[0].attr_id, two_lines.magic[1].attr_id);
        for (slot, line) in two_lines.magic.iter().enumerate() {
            assert_add_item_magic(&cat, line, slot, 2, 3, 6);
        }

        let four_lines = &pv.stats.bag[3];
        assert_eq!(four_lines.magic.len(), 4, "args 9/10 add two more magic lines");
        for (slot, line) in four_lines.magic.iter().enumerate() {
            assert_add_item_magic(&cat, line, slot, 2, 3, 6);
        }

        let stopped = &pv.stats.bag[4];
        assert!(stopped.magic.is_empty(), "arg7 level 0 stops magic generation");
        assert_eq!(stopped.quality, 0);

        let potion = &pv.stats.bag[5];
        assert_eq!((potion.name.as_str(), potion.detail, potion.particular, potion.level, potion.series), ("金创药（小）", 0, 0, 1, 0));
        assert!(potion.magic.is_empty());
        assert_eq!(potion.quality, 0);
        assert_eq!(cat.medicine_attribs(potion), Some([(153, 10, 100), (0, 0, 0)]));

        let seven_args = &pv.stats.bag[6];
        assert_eq!(seven_args.magic.len(), 6, "argc 7..11 copies arg7 to all six item levels");
        for (slot, line) in seven_args.magic.iter().enumerate() {
            assert_add_item_magic(&cat, line, slot, 2, 3, 6);
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn real_scripts_add_item_six_to_seven_args_apply_without_lua_errors() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let cat = ItemCatalog::load(&root);
        let uid = AtomicU32::new(200);
        let sumama = r"\script\中原南区\稻香村\npc\稻香村_苏大妈对话.lua";
        for branch in [2, 3] {
            let mut pv = grant_view(&tables, 0, 0);
            pv.stats.tasks.insert(71, branch);
            run_with_items(&root, &tables, &cat, &uid, sumama, "main", &mut pv);
            assert_eq!(pv.stats.tasks.get(&71), Some(&(branch + 2)));
            assert_eq!(pv.stats.bag.len(), 3);
            for it in &pv.stats.bag {
                assert_eq!((it.name.as_str(), it.detail, it.particular, it.level, it.series), ("金创药（小）", 0, 0, 1, 0));
                assert!(it.magic.is_empty());
                assert_eq!(cat.medicine_attribs(it), Some([(153, 10, 100), (0, 0, 0)]));
            }
        }

        let huzi_father = r"\script\西南北区\江津村\路人npc\西南北区--江津村-路人5虎子爹对话.lua";
        for (sex, particular, name) in [(0, 6u8, "布巾"), (1, 4u8, "铜盔")] {
            let mut pv = grant_view(&tables, sex, 0);
            pv.stats.tasks.insert(48, 2);
            run_with_items(&root, &tables, &cat, &uid, huzi_father, "main", &mut pv);
            assert_eq!(pv.stats.tasks.get(&48), Some(&3));
            assert_eq!(pv.stats.bag.len(), 1);
            let it = &pv.stats.bag[0];
            assert_eq!((it.name.as_str(), it.detail, it.particular, it.level, it.series), (name, 7, particular, 1, 0));
            assert!(it.magic.is_empty());
        }

        let wu_hongmei = r"\script\西南北区\江津村\路人npc\西南北区--江津村-路人8吴红梅对话.lua";
        for (sex, particular, name) in [(0, 0u8, "草鞋"), (1, 2u8, "绣鞋")] {
            let mut pv = grant_view(&tables, sex, 0);
            pv.stats.tasks.insert(49, 3);
            run_with_items(&root, &tables, &cat, &uid, wu_hongmei, "main", &mut pv);
            assert_eq!(pv.stats.tasks.get(&49), Some(&0));
            assert_eq!(pv.stats.bag.len(), 1);
            let it = &pv.stats.bag[0];
            assert_eq!((it.name.as_str(), it.detail, it.particular, it.level, it.series), (name, 5, particular, 1, 0));
            assert!(it.magic.is_empty());
        }

        let huzi = r"\script\西南北区\江津村\路人npc\西南北区--江津村-路人3虎子对话.lua";
        let mut pv = grant_view(&tables, 0, 0);
        pv.stats.tasks.insert(46, 3);
        pv.stats.event_items.insert("弹弓".to_string(), 1);
        run_with_items(&root, &tables, &cat, &uid, huzi, "main", &mut pv);
        assert_eq!(pv.stats.tasks.get(&46), Some(&4));
        assert_eq!(pv.stats.event_items.get("弹弓").copied().unwrap_or(0), 0);
        assert_eq!(pv.stats.bag.len(), 1);
        let weapon = &pv.stats.bag[0];
        assert_eq!((weapon.detail, weapon.level), (0, 2));
        assert!(weapon.particular <= 5 && weapon.series <= 4 && !weapon.name.is_empty());
        assert!(cat.find_template_in_genre(0, weapon.detail, weapon.particular, weapon.level).is_some());
        assert!(weapon.magic.is_empty(), "6-arg call has no itemLevel args");

        let luopo = r"\script\西南北区\成都\成都\路人npc\西南北区-成都府-路人23落魄子弟对话.lua";
        for _ in 0..24 {
            let mut pv = grant_view(&tables, 0, 5000);
            run_with_items(&root, &tables, &cat, &uid, luopo, "accept", &mut pv);
            assert_eq!(pv.stats.cash, 0);
            assert_eq!(pv.stats.bag.len(), 1);
            let it = &pv.stats.bag[0];
            assert!(it.detail <= 9 && (2..=8).contains(&it.level) && it.series <= 4);
            let tpl = cat
                .find_template_in_genre(0, it.detail, it.particular, it.level)
                .expect("random AddItem template exists");
            assert_eq!(cat.templates[tpl].name, it.name);
            assert!(it.magic.is_empty(), "6-arg call has no itemLevel args");
        }
    }

    const BALING_DRIVER: &str = r"\script\两湖区\巴陵县\npc\巴陵县_驿站车夫对话.lua";
    const BALING_FERRY: &str = r"\script\两湖区\巴陵县\npc\巴陵县_长江码头船夫对话.lua";
    const JIANGJIN_DRIVER: &str = r"\script\西南北区\江津村\职能npc\西南北区--江津村-驿站车夫对话.lua";

    fn travel_view(tables: &PlayerTables, cash: i32) -> ScriptPlayerView {
        let mut pv = grant_view(tables, 0, cash);
        pv.stats.level = 10;
        pv
    }

    fn travel_worlds(ids: &[i32]) -> HashMap<i32, (i32, i32)> {
        ids.iter().map(|&id| (id, (50432, 100864))).collect()
    }

    fn call(
        root: &DataRoot,
        tables: &PlayerTables,
        worlds: &HashMap<i32, (i32, i32)>,
        script: &str,
        func: &str,
        sel: Option<i32>,
        pv: &mut ScriptPlayerView,
    ) -> ScriptOutcome {
        run_script_with_items(root, tables, worlds, script, func, sel, pv, None).unwrap()
    }

    fn select_options(out: &ScriptOutcome) -> Vec<String> {
        match &out.dialog {
            Some(LuaDialog::Select { options, .. }) => options.iter().map(|(l, _)| l.clone()).collect(),
            other => panic!("expected select dialog, got {other:?}"),
        }
    }

    fn inline_root(tag: &str, code: &str) -> (DataRoot, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("jx_travel_{tag}_{}", std::process::id()));
        let script_dir = dir.join("script");
        std::fs::create_dir_all(&script_dir).unwrap();
        std::fs::write(script_dir.join("t.lua"), code).unwrap();
        (DataRoot::open(&dir).unwrap(), dir)
    }

    #[test]
    fn say_numeric_id_uses_string_ids_else_keeps_raw_number() {
        let Some(real) = server_data() else { return };
        let mut tables = PlayerTables::load(&real);
        tables.vi = Arc::new(ViOverlay::default());
        tables.string_ids = Arc::new(crate::vi_overlay::StringIds::parse("7\tMuoi bay\n8\tTam xe\n"));
        let code = "function known()\n Say(7, 0)\nend\n\
            function unknown()\n Say(99, 0)\nend\n\
            function asfloat()\n Say(8.0, 1, \"Ok/cb\")\nend\n\
            function frac()\n Say(7.5, 0)\nend\n\
            function str()\n Say(\"7\", 0)\nend\n\
            function opts()\n Say(7, 2, \"A/x\", \"B/y\")\nend\n";
        let (troot, dir) = inline_root("sayid", code);
        let text_of = |tables: &PlayerTables, func: &str| {
            let mut pv = travel_view(tables, 0);
            let out = call(&troot, tables, &travel_worlds(&[53]), r"\script\t.lua", func, None, &mut pv);
            match out.dialog {
                Some(LuaDialog::Select { text, options }) => (text, options),
                other => panic!("expected select, got {other:?}"),
            }
        };
        assert_eq!(text_of(&tables, "known").0, "Muoi bay");
        assert_eq!(text_of(&tables, "unknown").0, "99");
        let (t, o) = text_of(&tables, "asfloat");
        assert_eq!(t, "Tam xe");
        assert_eq!(o, vec![("Ok".to_string(), "cb".to_string())]);
        assert_eq!(text_of(&tables, "frac").0, "7.5");
        assert_eq!(text_of(&tables, "str").0, "7");
        let (t, o) = text_of(&tables, "opts");
        assert_eq!(t, "Muoi bay");
        assert_eq!(
            o,
            vec![("A".to_string(), "x".to_string()), ("B".to_string(), "y".to_string())]
        );

        tables.vi = Arc::new(ViOverlay::parse("Muoi\tMUOI\n"));
        assert_eq!(text_of(&tables, "known").0, "MUOI bay");

        tables.string_ids = Arc::new(crate::vi_overlay::StringIds::default());
        assert_eq!(text_of(&tables, "known").0, "7");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn overlay_translates_say_text_options_talk_pages_and_messages() {
        let Some(real) = server_data() else { return };
        let mut tables = PlayerTables::load(&real);
        tables.vi = Arc::new(ViOverlay::default());
        let code = "function t()\n\
            Say(\"MAIN text\", 5, \"opt1/cbA\", \"Go/yes\", \"Bad/no\", \"slash/cbS\", \"plain/zz\")\n\
            Msg2Player(\"msg 1\")\n\
            Msg2Player(\"keep me\")\n\
            end\n\
            function pages()\n\
            Talk(2, \"nextfn\", \"MAIN one\", \"two msg\")\n\
            end\n";
        let (troot, dir) = inline_root("overlay", code);
        let run = |tables: &PlayerTables, func: &str| {
            let mut pv = travel_view(tables, 0);
            call(&troot, tables, &travel_worlds(&[53]), r"\script\t.lua", func, None, &mut pv)
        };

        let plain = run(&tables, "t");
        let Some(LuaDialog::Select { text, options }) = &plain.dialog else {
            panic!("expected select, got {:?}", plain.dialog);
        };
        assert_eq!(text, "MAIN text");
        assert_eq!(
            options,
            &vec![
                ("opt1".to_string(), "cbA".to_string()),
                ("Go".to_string(), "yes".to_string()),
                ("Bad".to_string(), "no".to_string()),
                ("slash".to_string(), "cbS".to_string()),
                ("plain".to_string(), "zz".to_string()),
            ]
        );
        assert_eq!(plain.messages, vec!["msg 1", "keep me"]);

        tables.vi = Arc::new(ViOverlay::parse(
            "MAIN\tCHINH\nopt1\tNHAN1\nGo/yes\tDi/yes\nBad/no\tX/Y\nslash\ta/b\nmsg\tTHONG BAO\ntwo\tHAI\n",
        ));
        let vi = run(&tables, "t");
        let Some(LuaDialog::Select { text, options }) = &vi.dialog else {
            panic!("expected select, got {:?}", vi.dialog);
        };
        assert_eq!(text, "CHINH text");
        assert_eq!(
            options,
            &vec![
                ("NHAN1".to_string(), "cbA".to_string()),
                ("Di".to_string(), "yes".to_string()),
                ("Bad".to_string(), "no".to_string()),
                ("slash".to_string(), "cbS".to_string()),
                ("plain".to_string(), "zz".to_string()),
            ]
        );
        assert_eq!(vi.messages, vec!["THONG BAO 1", "keep me"]);

        let pages = run(&tables, "pages");
        let _ = std::fs::remove_dir_all(&dir);
        let Some(LuaDialog::Talk { pages, callback }) = pages.dialog else {
            panic!("expected talk");
        };
        assert_eq!(pages, vec!["CHINH one", "HAI THONG BAO"]);
        assert_eq!(callback, "nextfn");
    }

    #[test]
    fn station_api_lists_only_recorded_stations_with_a_priced_route() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let code = "function probe()\n\
            Msg2Player(\"c0=\"..GetStationCount()..\" s1=\"..GetStation(1,10))\n\
            AddStation(11) AddStation(2) AddStation(11) AddStation(99) AddStation(0)\n\
            Msg2Player(\"c1=\"..GetStationCount()..\" s1=\"..GetStation(1,10)..\" s2=\"..GetStation(2,10)..\" s0=\"..GetStation(0,10)..\" sx=\"..GetStation(1))\n\
            Msg2Player(\"p=\"..GetPrice2Station(10,11)..\" \"..GetPrice2Station(10,2)..\" \"..GetPrice2Station(10,10)..\" \"..GetPrice2Station(8,2)..\" \"..GetPrice2Station(13,8)..\" \"..GetPrice2Station(8,13)..\" \"..GetPrice2Station(10,99))\n\
            Msg2Player(\"n=\"..GetStationName(2)..\"|\"..GetStationName(99))\n\
            end\n";
        let (troot, dir) = inline_root("stations", code);
        let mut pv = travel_view(&tables, 0);
        let out = call(&troot, &tables, &travel_worlds(&[53]), r"\script\t.lua", "probe", None, &mut pv);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            out.messages,
            vec![
                "c0=0 s1=0",
                "c1=2 s1=11 s2=0 s0=0 sx=0",
                "p=100 -10 0 100 400 -10 0",
                "n=Thành Đô Phủ|Vô Danh Thành",
            ]
        );
        assert_eq!(pv.stats.tasks.get(&210), Some(&(11 | (2 << 16))));
    }

    #[test]
    fn station_waypoint_and_wharf_indices_treat_mininteger_as_out_of_range() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let code = "function probe()\n\
            AddStation(11) AddStation(2) AddTermini(125)\n\
            local m = math.mininteger\n\
            Msg2Player(\"m=\"..tostring(m)..\" s=\"..GetStation(m, 10)..\" w=\"..GetWayPoint(m)..\" h=\"..GetWharf(5, m))\n\
            end\n";
        let (troot, dir) = inline_root("index_overflow", code);
        let mut pv = travel_view(&tables, 0);
        let out = call(&troot, &tables, &travel_worlds(&[53]), r"\script\t.lua", "probe", None, &mut pv);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(out.messages, vec!["m=-9223372036854775808 s=0 w=0 h=0"]);
    }

    #[test]
    fn waypoint_api_keeps_the_three_latest_and_reads_table_rows() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let code = "function probe()\n\
            AddTermini(125) AddTermini(128) AddTermini(125) AddTermini(130) AddTermini(1) AddTermini(9999)\n\
            Msg2Player(GetWayPoint(1)..\" \"..GetWayPoint(2)..\" \"..GetWayPoint(3)..\" \"..GetWayPoint(4)..\" \"..GetWayPoint(0))\n\
            w,x,y = GetWayPointPos(125)\n\
            Msg2Player(GetWayPointName(125)..\" \"..w..\" \"..x..\" \"..y..\" \"..GetTerminiFState(125))\n\
            w,x,y = GetWayPointPos(9999)\n\
            Msg2Player(GetWayPointName(9999)..\" \"..w..\" \"..x..\" \"..y..\" \"..GetTerminiFState(9999))\n\
            end\n";
        let (troot, dir) = inline_root("waypoints", code);
        let mut pv = travel_view(&tables, 0);
        let out = call(&troot, &tables, &travel_worlds(&[53]), r"\script\t.lua", "probe", None, &mut pv);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            out.messages,
            vec!["128 130 1 0 0", "鸡冠洞洞口 90 1629 3062 1", "Chưa Ghi Nhận 0 0 0 0"]
        );
        let ids: Vec<i32> = (201..=203).map(|k| pv.stats.tasks.get(&k).copied().unwrap_or(0)).collect();
        assert_eq!(ids, vec![128, 130, 1]);
    }

    #[test]
    fn prepay_is_refunded_unless_a_warp_happens_and_rejects_non_positive() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let code = "function none()\nr0 = PrePay(0)\nr1 = PrePay(-5)\nr2 = PrePay(100)\nMsg2Player(\"r=\"..tostring(r0)..tostring(r1)..tostring(r2))\nend\n\
            function warp()\nPrePay(100)\nPrePay(50)\nNewWorld(53, 10, 10)\nend\n\
            function lost()\nPrePay(100)\nNewWorld(77, 10, 10)\nend\n\
            function bad()\nPrePay(100)\nNewWorld(nil, nil, nil)\nend\n\
            function broke()\nMsg2Player(\"p=\"..PrePay(1000))\nNewWorld(53, 10, 10)\nend\n";
        let (troot, dir) = inline_root("prepay", code);
        let worlds = travel_worlds(&[53]);
        let script = r"\script\t.lua";

        let mut pv = travel_view(&tables, 300);
        let out = call(&troot, &tables, &worlds, script, "none", None, &mut pv);
        assert_eq!(out.messages, vec!["r=nilnil1"]);
        assert_eq!(pv.stats.cash, 300, "unspent PrePay returns the money at script end");

        let mut pv = travel_view(&tables, 300);
        let out = call(&troot, &tables, &worlds, script, "warp", None, &mut pv);
        assert!(out.warped.is_some());
        assert_eq!(pv.stats.cash, 150, "both PrePay amounts are kept when NewWorld succeeds");

        let mut pv = travel_view(&tables, 300);
        let out = call(&troot, &tables, &worlds, script, "lost", None, &mut pv);
        assert!(out.warped.is_none());
        assert_eq!(pv.stats.cash, 300, "failed NewWorld refunds");

        let mut pv = travel_view(&tables, 300);
        call(&troot, &tables, &worlds, script, "bad", None, &mut pv);
        assert_eq!(pv.stats.cash, 300, "NewWorld with nil arguments refunds");

        let mut pv = travel_view(&tables, 300);
        let out = call(&troot, &tables, &worlds, script, "broke", None, &mut pv);
        assert_eq!(out.messages, vec!["p=0"]);
        assert_eq!(pv.stats.cash, 300);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn baling_driver_station_menu_prices_and_pays_through_the_real_script() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let worlds = travel_worlds(&[53, 54]);

        let mut pv = travel_view(&tables, 500);
        let main = call(&root, &tables, &worlds, BALING_DRIVER, "main", None, &mut pv);
        assert_eq!(select_options(&main).len(), 5);

        let list = call(&root, &tables, &worlds, BALING_DRIVER, "StationFun", None, &mut pv);
        let labels = select_options(&list);
        assert_eq!(labels.len(), 3, "{labels:?}");
        assert_eq!(&labels[..2], ["Nam Nhạc Trấn[100lượng]", "Long Tuyền Thôn[300lượng]"]);
        let visited = crate::travel_tables::visited_stations(&pv.stats.tasks);
        assert_eq!(visited, vec![1, 2, 4, 5, 6, 3, 7, 8, 9, 10, 11, 12, 13, 14, 15]);

        let go = call(&root, &tables, &worlds, BALING_DRIVER, "SelStation", Some(0), &mut pv);
        assert_eq!(go.warped, Some((54, 1588 * 32, 3098 * 32)));
        assert_eq!((pv.world, pv.x, pv.y), (54, 1588 * 32, 3098 * 32));
        assert_eq!(pv.stats.cash, 400);

        let mut poor = travel_view(&tables, 99);
        let no = call(&root, &tables, &worlds, BALING_DRIVER, "SelStation", Some(0), &mut poor);
        assert!(no.warped.is_none());
        assert_eq!((poor.world, poor.stats.cash), (53, 99));
        let expected = tables.string_ids.get(13969).expect("13969 in string_ids.tsv");
        assert_eq!(expected, "Không tiền không thể ngồi xe! ");
        assert!(matches!(no.dialog, Some(LuaDialog::Select { ref text, .. }) if text == expected));

        let mut nowhere = travel_view(&tables, 500);
        let none = call(&root, &tables, &worlds, BALING_DRIVER, "SelStation", Some(1), &mut nowhere);
        assert!(none.warped.is_none(), "龙泉村 has no landing point in Station.txt");
        assert_eq!((nowhere.world, nowhere.stats.cash), (53, 500));

        let mut unloaded = travel_view(&tables, 500);
        let off = call(&root, &tables, &travel_worlds(&[53]), BALING_DRIVER, "SelStation", Some(0), &mut unloaded);
        assert!(off.warped.is_none());
        assert_eq!((unloaded.world, unloaded.stats.cash), (53, 500));
    }

    #[test]
    fn jiangjin_driver_reaches_chengdu_for_100_and_lists_only_priced_routes() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let worlds = travel_worlds(&[20, 11]);
        let mut pv = travel_view(&tables, 150);
        pv.world = 20;
        let list = call(&root, &tables, &worlds, JIANGJIN_DRIVER, "StationFun", None, &mut pv);
        assert_eq!(
            select_options(&list)[..5],
            [
                "Phượng Tường Phủ[300lượng]",
                "Thành Đô Phủ[100lượng]",
                "Biện Kinh Phủ[400lượng]",
                "Tương Dương Phủ[400lượng]",
                "Dương Châu Phủ[500lượng]",
            ]
        );
        let go = call(&root, &tables, &worlds, JIANGJIN_DRIVER, "SelStation", Some(1), &mut pv);
        let (w, x, y) = go.warped.expect("warp to Chengdu");
        assert_eq!(w, 11);
        assert!([(3193, 5192), (3266, 5004)].contains(&(x / 32, y / 32)), "{x} {y}");
        assert_eq!(pv.stats.cash, 50);

        let mut far = travel_view(&tables, 150);
        far.world = 20;
        let off = call(&root, &tables, &worlds, JIANGJIN_DRIVER, "SelStation", Some(0), &mut far);
        assert!(off.warped.is_none(), "凤翔 (world 1) is not loaded");
        assert_eq!(far.stats.cash, 150);
    }

    #[test]
    fn real_station_menus_reach_phuong_tuong_and_dao_huong_on_real_maps() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let boot_report = crate::boot::boot(&root);
        let mut worlds: HashMap<i32, (i32, i32)> = HashMap::new();
        let mut obstacles: HashMap<(i32, i32, i32), jx_data::Obstacles> = HashMap::new();
        for id in [1, 101, 11, 78, 80, 20] {
            let slot = boot_report
                .worlds
                .iter()
                .find(|s| s.id == id)
                .unwrap_or_else(|| panic!("world {id} missing from WorldSet"));
            let map = crate::region::load_map(&root, slot).unwrap_or_else(|| panic!("world {id} has no loaded map"));
            assert!(map.cells > 0, "world {id} has no Region_S");
            worlds.insert(map.id, (map.spawn_x, map.spawn_y));
            for (k, g) in map.obstacles {
                obstacles.insert((map.id, k.0, k.1), g);
            }
        }
        let chengdu = r"\script\西南北区\成都\成都\职能npc\西南北区-成都府--驿站车夫对话.lua";
        let xiangyang = r"\script\中原南区\襄阳\襄阳\npc\襄阳_驿站车夫对话.lua";
        let yangzhou = r"\script\中原南区\扬州\npc\扬州_驿站车夫对话.lua";
        let cases: [(&str, &str, i32, &str, i32, (i32, i32, i32)); 5] = [
            ("Thành Đô", chengdu, 11, "Phượng Tường Phủ[200lượng]", 200, (1, 1557, 3112)),
            ("Giang Tân", JIANGJIN_DRIVER, 20, "Phượng Tường Phủ[300lượng]", 300, (1, 1557, 3112)),
            ("Tương Dương", xiangyang, 78, "Đạo Hương Thôn[100lượng]", 100, (101, 1621, 3104)),
            ("Dương Châu", yangzhou, 80, "Đạo Hương Thôn[100lượng]", 100, (101, 1621, 3104)),
            ("Thành Đô", chengdu, 11, "Đạo Hương Thôn[500lượng]", 500, (101, 1621, 3104)),
        ];
        for (from, script, cur_world, label, price, (w, tx, ty)) in cases {
            let mut pv = travel_view(&tables, 1000);
            pv.world = cur_world;
            let list = call(&root, &tables, &worlds, script, "StationFun", None, &mut pv);
            let labels = select_options(&list);
            let idx = labels
                .iter()
                .position(|l| l == label)
                .unwrap_or_else(|| panic!("{from}: {label} missing from menu {labels:?}"));
            let go = call(&root, &tables, &worlds, script, "SelStation", Some(idx as i32), &mut pv);
            let dest = (tx * 32, ty * 32);
            assert_eq!(go.warped, Some((w, dest.0, dest.1)), "{from} -> {label}");
            assert_eq!((pv.world, pv.x, pv.y), (w, dest.0, dest.1), "{from} -> {label}");
            assert_eq!(pv.stats.cash, 1000 - price, "{from} -> {label}: exact fare");
            let ((rx, ry), cell) = jx_data::locate(dest.0, dest.1);
            let grid = obstacles
                .get(&(w, rx, ry))
                .unwrap_or_else(|| panic!("{from} -> {label}: no Region_S for ({rx},{ry})"));
            assert!(!jx_data::is_blocked(grid, cell), "{from} -> {label}: destination cell must be walkable");

            let mut without = worlds.clone();
            without.remove(&w);
            let mut off = travel_view(&tables, 1000);
            off.world = cur_world;
            let list = call(&root, &tables, &without, script, "StationFun", None, &mut off);
            let idx = select_options(&list).iter().position(|l| l == label).expect("menu lists unloaded world too");
            let refused = call(&root, &tables, &without, script, "SelStation", Some(idx as i32), &mut off);
            assert!(refused.warped.is_none(), "{from} -> {label}: unloaded world must refund");
            assert_eq!((off.world, off.stats.cash), (cur_world, 1000), "{from} -> {label}: refund");
        }
    }

    #[test]
    fn real_station_menus_reach_bien_kinh_on_the_real_map() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let boot_report = crate::boot::boot(&root);
        let mut worlds: HashMap<i32, (i32, i32)> = HashMap::new();
        let mut obstacles: HashMap<(i32, i32, i32), jx_data::Obstacles> = HashMap::new();
        for id in [37, 11, 78, 80, 20] {
            let slot = boot_report
                .worlds
                .iter()
                .find(|s| s.id == id)
                .unwrap_or_else(|| panic!("world {id} missing from WorldSet"));
            let map = crate::region::load_map(&root, slot).unwrap_or_else(|| panic!("world {id} has no loaded map"));
            assert!(map.cells > 0, "world {id} has no Region_S");
            worlds.insert(map.id, (map.spawn_x, map.spawn_y));
            for (k, g) in map.obstacles {
                obstacles.insert((map.id, k.0, k.1), g);
            }
        }
        let point = tables.travel.station_pos(4, 0).expect("Station.txt id 4 (汴京府) has a landing point");
        let bien_kinh = (point.map_id, point.x, point.y);
        assert_eq!(bien_kinh, (37, 1598, 3000));
        let chengdu = r"\script\西南北区\成都\成都\职能npc\西南北区-成都府--驿站车夫对话.lua";
        let xiangyang = r"\script\中原南区\襄阳\襄阳\npc\襄阳_驿站车夫对话.lua";
        let yangzhou = r"\script\中原南区\扬州\npc\扬州_驿站车夫对话.lua";
        let cases: [(&str, &str, i32, i32); 4] = [
            ("Tương Dương", xiangyang, 78, 200),
            ("Giang Tân", JIANGJIN_DRIVER, 20, 400),
            ("Thành Đô", chengdu, 11, 300),
            ("Dương Châu", yangzhou, 80, 300),
        ];
        for (from, script, cur_world, price) in cases {
            let label = format!("Biện Kinh Phủ[{price}lượng]");
            let (w, tx, ty) = bien_kinh;
            let mut pv = travel_view(&tables, 1000);
            pv.world = cur_world;
            let list = call(&root, &tables, &worlds, script, "StationFun", None, &mut pv);
            let labels = select_options(&list);
            let idx = labels
                .iter()
                .position(|l| *l == label)
                .unwrap_or_else(|| panic!("{from}: {label} missing from menu {labels:?}"));
            let go = call(&root, &tables, &worlds, script, "SelStation", Some(idx as i32), &mut pv);
            let dest = (tx * 32, ty * 32);
            assert_eq!(go.warped, Some((w, dest.0, dest.1)), "{from} -> {label}");
            assert_eq!((pv.world, pv.x, pv.y), (w, dest.0, dest.1), "{from} -> {label}");
            assert_eq!(pv.stats.cash, 1000 - price, "{from} -> {label}: exact fare");
            let ((rx, ry), cell) = jx_data::locate(dest.0, dest.1);
            let grid = obstacles
                .get(&(w, rx, ry))
                .unwrap_or_else(|| panic!("{from} -> {label}: no Region_S for ({rx},{ry})"));
            assert!(!jx_data::is_blocked(grid, cell), "{from} -> {label}: destination cell must be walkable");

            let mut without = worlds.clone();
            without.remove(&w);
            let mut off = travel_view(&tables, 1000);
            off.world = cur_world;
            let list = call(&root, &tables, &without, script, "StationFun", None, &mut off);
            let idx = select_options(&list).iter().position(|l| *l == label).expect("menu lists unloaded world too");
            let refused = call(&root, &tables, &without, script, "SelStation", Some(idx as i32), &mut off);
            assert!(refused.warped.is_none(), "{from} -> {label}: unloaded world must refund");
            assert_eq!((off.world, off.stats.cash), (cur_world, 1000), "{from} -> {label}: refund");
        }
    }

    #[test]
    fn baling_ferry_lists_wharf_routes_and_charges_the_fare() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let worlds = travel_worlds(&[53, 78]);
        let mut pv = travel_view(&tables, 120);
        let list = call(&root, &tables, &worlds, BALING_FERRY, "WharfFun", None, &mut pv);
        assert_eq!(
            &select_options(&list)[..3],
            ["Giang Tân Thôn[400lượng]", "Tương Dương Phủ[100lượng]", "Dương Châu Phủ[400lượng]"]
        );
        let go = call(&root, &tables, &worlds, BALING_FERRY, "SelWharf", Some(1), &mut pv);
        assert_eq!(go.warped, Some((78, 1299 * 32, 3483 * 32)));
        assert_eq!(pv.stats.cash, 20);

        let mut poor = travel_view(&tables, 99);
        let no = call(&root, &tables, &worlds, BALING_FERRY, "SelWharf", Some(1), &mut poor);
        assert!(no.warped.is_none());
        assert_eq!(poor.stats.cash, 99);
    }

    #[test]
    fn baling_driver_waypoint_menu_is_free_and_sets_the_table_fight_state() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let worlds = travel_worlds(&[53, 90]);
        let mut pv = travel_view(&tables, 0);
        let empty = call(&root, &tables, &worlds, BALING_DRIVER, "WayPointFun", None, &mut pv);
        let expected = tables.string_ids.get(13962).expect("13962 in string_ids.tsv");
        assert!(expected.starts_with("Xin lỗi!"));
        assert!(matches!(empty.dialog, Some(LuaDialog::Select { ref text, .. }) if text == expected));

        assert!(crate::travel_tables::record_waypoint(&mut pv.stats.tasks, &tables.travel, 125));
        let list = call(&root, &tables, &worlds, BALING_DRIVER, "WayPointFun", None, &mut pv);
        assert_eq!(select_options(&list)[0], "鸡冠洞洞口");
        pv.stats.fight_state = 0;
        let go = call(&root, &tables, &worlds, BALING_DRIVER, "SelWayPoint", Some(0), &mut pv);
        assert_eq!(go.warped, Some((90, 1629 * 32, 3062 * 32)));
        assert_eq!((pv.stats.cash, pv.stats.fight_state), (0, 1));
    }

    #[test]
    fn town_portal_menu_uses_the_stored_point_once_without_charging() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let worlds = travel_worlds(&[53, 11]);
        let mut pv = travel_view(&tables, 40);
        let none = call(&root, &tables, &worlds, BALING_DRIVER, "TownPortalFun", None, &mut pv);
        assert!(none.warped.is_none());
        pv.stats.return_pos = (11, 103168, 173856);
        let back = call(&root, &tables, &worlds, BALING_DRIVER, "TownPortalFun", None, &mut pv);
        assert_eq!(back.warped, Some((11, 103168, 173856)));
        assert_eq!(pv.stats.return_pos, (0, 0, 0));
        pv.world = 53;
        let again = call(&root, &tables, &worlds, BALING_DRIVER, "TownPortalFun", None, &mut pv);
        assert!(again.warped.is_none());
        assert_eq!((pv.world, pv.stats.cash), (53, 40));
    }

    #[test]
    fn log10_shim_matches_lua4_base10_logarithm() {
        let dir = std::env::temp_dir().join(format!("jx_log10_{}", std::process::id()));
        let script_dir = dir.join("script");
        std::fs::create_dir_all(&script_dir).unwrap();
        std::fs::write(
            script_dir.join("l.lua"),
            "function GetSkillLevelData(n, d, level)\nif n == \"a\" then return log10(1000)..\",\"..log10(2)..\",\"..log10(level) end\nif n == \"b\" then return log10(1000.0)..\",\"..log10(0.001)..\",\"..log10(1) end\nreturn \"\"\nend\n",
        )
        .unwrap();
        let troot = DataRoot::open(&dir).unwrap();
        let names = vec!["a".to_string(), "b".to_string(), "zz".to_string()];
        let out = eval_skill_level_script(&troot, r"\script\l.lua", &names, 2).unwrap();
        let a = out["a"][0].unwrap();
        assert_eq!(a[0], 3.0);
        assert!((a[1] - 0.30103).abs() < 1e-5, "{a:?}");
        assert_eq!(a[2], 0.0);
        assert!((out["a"][1].unwrap()[2] - 0.30103).abs() < 1e-5);
        let b = out["b"][0].unwrap();
        assert_eq!(b, [3.0, -3.0, 0.0]);
        assert_eq!(out["zz"], vec![None, None]);
    }

    #[test]
    fn tangmen_formula_scripts_match_hand_calculation() {
        let Some(root) = server_data() else { return };
        let names = vec!["firedamage_v".to_string(), "skill_cost_v".to_string()];
        let out = eval_skill_level_script(&root, r"\script\skill\tangmeng\霹雳弹.lua", &names, 10).unwrap();
        // 霹雳弹.lua: firedamage_v = (10+lv*10, 0, 48+lv*27); skill_cost_v = (12, 0, 0)
        let expect = [(1usize, 20.0, 75.0), (5, 60.0, 183.0), (10, 110.0, 318.0)];
        for (lv, min, max) in expect {
            assert_eq!(out["firedamage_v"][lv - 1], Some([min, 0.0, max]), "lv {lv}");
            assert_eq!(out["skill_cost_v"][lv - 1], Some([12.0, 0.0, 0.0]), "lv {lv}");
        }
        // 青木功.lua: lightingres_p = floor(log10(lv+1)/2*60) -> lv1 9, lv9 30, lv10 31
        let res = eval_skill_level_script(
            &root,
            r"\script\skill\tangmeng\青木功.lua",
            &["lightingres_p".to_string()],
            10,
        )
        .unwrap();
        for (lv, v) in [(1usize, 9.0), (9, 30.0), (10, 31.0)] {
            assert_eq!(res["lightingres_p"][lv - 1], Some([v, -1.0, 0.0]), "lv {lv}");
        }
    }

    #[test]
    fn skill_tables_precompute_script_formulas_for_active_skills() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let mut failed: Vec<&str> = tables
            .skill_formula_failures
            .iter()
            .map(|f| f.split(':').next().unwrap_or(""))
            .collect();
        failed.sort_unstable();
        // Listed LvlSetting name (physicsenhance_p) is absent from the script file, so the
        // mapping is unclear and these keep the temporary formula.
        assert_eq!(
            failed,
            ["skill 14", "skill 194", "skill 227", "skill 228"],
            "{:?}",
            tables.skill_formula_failures
        );
        for id in [14u16, 194, 227, 228] {
            assert!(tables.skill_effect(id, 1).is_none(), "{id}");
        }
        for (lv, min, max) in [(1, 20, 75), (5, 60, 183), (10, 110, 318)] {
            let e = tables.skill_effect(45, lv).expect("45 formula");
            assert_eq!((e.fire.min, e.fire.max, e.cost, e.phys_enhance_pct), (min, max, Some(12), None), "lv {lv}");
        }
        // 夺魂箭.lua: physicsenhance_p = 50+25*lv, skill_cost_v = 16
        let e = tables.skill_effect(47, 3).expect("47 formula");
        assert_eq!((e.phys_enhance_pct, e.cost, e.physics.max), (Some(125), Some(16), 0));
        assert_eq!(
            e.poison,
            Some(crate::player::PoisonPacket { damage: 2, duration: 100, interval: 10 })
        );
        for lv in [1, 5, 10] {
            for id in [54u16, 249] {
                let e = tables.skill_effect(id, lv).expect("flat formula");
                assert_eq!(e.phys_enhance_pct, None, "{id} lv {lv}");
                assert!(e.physics.max > 0, "{id} lv {lv}");
            }
        }
        let e = tables.skill_effect(74, 1).expect("poison-only formula");
        assert_eq!(
            (e.cost, e.poison),
            (Some(50), Some(crate::player::PoisonPacket { damage: 7, duration: 200, interval: 5 }))
        );
        for passive_or_trap in [43u16, 44, 46, 48, 51, 55, 57] {
            assert!(tables.skill_effect(passive_or_trap, 1).is_none(), "{passive_or_trap}");
        }
        assert!(tables.skill_effect(45, 0).is_none());
        assert!(tables.skill_effect(45, 21).is_none());
    }

    fn temp_script_root(tag: &str, files: &[(&str, &str)]) -> (std::path::PathBuf, DataRoot) {
        let dir = std::env::temp_dir().join(format!("jx-timer-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (name, body) in files {
            let path = dir.join(name.trim_start_matches('/'));
            std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
            std::fs::write(path, body).expect("write script");
        }
        let root = DataRoot::open(&dir).expect("open temp root");
        (dir, root)
    }

    #[test]
    fn timer_functions_set_replace_stop_and_report_rest_frames() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "fns",
            &[(
                "script/t.lua",
                "function arm() SetTimer(100, 7) end\n\
                 function peek() SetTask(50, GetRestTime()) end\n\
                 function say() Say('rest:'..GetRestTime(), 0) end\n\
                 function stop() StopTimer() end\n\
                 function rearm() SetTimer(40, 7) end\n\
                 function zero() SetTimer(0, 7) end\n\
                 function badid() SetTimer(50, 0) end\n\
                 function other() SetTimer(60, 8) end\n",
            )],
        );
        let worlds = HashMap::new();
        let mut pv = ScriptPlayerView {
            name: String::new(),
            world: 53,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&tables),
            now: 10,
        };
        let script = r"\script\t.lua";
        let call = |pv: &mut ScriptPlayerView, now: u64, func: &str| {
            pv.now = now;
            run_script(&root, &tables, &worlds, script, func, pv).expect(func)
        };
        let timer = |pv: &ScriptPlayerView| pv.stats.timer.map(|t| (t.id, t.interval, t.deadline));
        let task50 = |pv: &ScriptPlayerView| pv.stats.tasks.get(&50).copied();

        call(&mut pv, 10, "peek");
        assert_eq!(task50(&pv), Some(0), "no timer -> 0");
        call(&mut pv, 10, "arm");
        assert_eq!(timer(&pv), Some((7, 100, 110)));
        call(&mut pv, 60, "peek");
        assert_eq!(task50(&pv), Some(50));
        call(&mut pv, 109, "peek");
        assert_eq!(task50(&pv), Some(1));
        call(&mut pv, 110, "peek");
        assert_eq!(task50(&pv), Some(0));
        call(&mut pv, 500, "peek");
        assert_eq!(task50(&pv), Some(0), "expired rest never negative");
        let out = call(&mut pv, 60, "say");
        let Some(LuaDialog::Select { text, .. }) = out.dialog else {
            panic!("expected Say dialog");
        };
        assert_eq!(text, "rest:50", "integer concatenation, not 50.0");

        call(&mut pv, 75, "rearm");
        assert_eq!(timer(&pv), Some((7, 40, 115)), "same id replaces the deadline");
        call(&mut pv, 75, "zero");
        call(&mut pv, 75, "badid");
        assert_eq!(timer(&pv), Some((7, 40, 115)), "zero frames / zero id are no-ops");
        call(&mut pv, 80, "other");
        assert_eq!(timer(&pv), Some((8, 60, 140)), "single slot per role: new id replaces");
        call(&mut pv, 90, "stop");
        assert_eq!(timer(&pv), None);
        call(&mut pv, 91, "peek");
        assert_eq!(task50(&pv), Some(0));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn get_timer_id_reports_role_timer_id_and_zero_without_or_after_stop() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "timerid",
            &[(
                "script/t.lua",
                "function get() SetTask(50, GetTimerId()) end\n\
                 function arm1() SetTimer(100, 1) end\n\
                 function arm8() SetTimer(60, 8) end\n\
                 function stop() StopTimer() end\n\
                 function say() Say('id:'..GetTimerId(), 0) end\n",
            )],
        );
        let worlds = HashMap::new();
        let mut pv = ScriptPlayerView {
            name: String::new(),
            world: 53,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&tables),
            now: 10,
        };
        let script = r"\script\t.lua";
        let call = |pv: &mut ScriptPlayerView, func: &str| {
            run_script(&root, &tables, &worlds, script, func, pv).expect(func)
        };
        let task50 = |pv: &ScriptPlayerView| pv.stats.tasks.get(&50).copied();

        call(&mut pv, "get");
        assert_eq!(task50(&pv), Some(0), "no timer -> 0");
        call(&mut pv, "arm1");
        call(&mut pv, "get");
        assert_eq!(task50(&pv), Some(1));
        call(&mut pv, "arm8");
        call(&mut pv, "get");
        assert_eq!(task50(&pv), Some(8));
        let out = call(&mut pv, "say");
        let Some(LuaDialog::Select { text, .. }) = out.dialog else {
            panic!("expected Say dialog");
        };
        assert_eq!(text, "id:8", "integer concatenation, not 8.0");
        call(&mut pv, "stop");
        call(&mut pv, "get");
        assert_eq!(task50(&pv), Some(0), "StopTimer -> 0");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn flower_obj_uses_real_timer_id_to_block_grant_and_hide() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let (dir, tmp) = temp_script_root(
            "flower",
            &[(
                "script/t.lua",
                "function arm1() SetTimer(100, 1) end\n\
                 function arm8() SetTimer(60, 8) end\n\
                 function stop() StopTimer() end\n",
            )],
        );
        let worlds = HashMap::new();
        let script = r"\script\西南南区\翠烟门\翠烟门\obj\捡拾_cyl20_大曼陀罗花.lua";
        let new_view = || {
            let mut stats = CharacterStats::new_wood(&tables);
            stats.series = 2;
            stats.faction = "翠烟门".into();
            stats.tasks.insert(6, 20 * 256 + 10);
            ScriptPlayerView {
                name: String::new(),
                world: 154,
                x: 0,
                y: 0,
                stats,
                now: 100,
            }
        };
        let arm = |pv: &mut ScriptPlayerView, func: &str| {
            run_script(&tmp, &tables, &worlds, r"\script\t.lua", func, pv).expect(func);
        };

        let mut pv = new_view();
        arm(&mut pv, "arm1");
        assert_eq!(pv.stats.timer.map(|t| (t.id, t.interval, t.deadline)), Some((1, 100, 200)));
        let out = run_script(&root, &tables, &worlds, script, "main", &mut pv).unwrap();
        assert!(matches!(out.dialog, Some(LuaDialog::Talk { .. })), "{:?}", out.dialog);
        assert_eq!(pv.stats.event_items.get("1"), None, "timer 1 must block the pickup");
        assert_eq!(out.prop_hidden, None, "Prop must stay visible");
        assert_eq!(pv.stats.tasks.get(&6), Some(&(20 * 256 + 10)), "task unchanged");
        assert_eq!(pv.stats.timer.map(|t| (t.id, t.interval, t.deadline)), Some((1, 100, 200)));

        arm(&mut pv, "stop");
        let out = run_script(&root, &tables, &worlds, script, "main", &mut pv).unwrap();
        assert!(out.dialog.is_none(), "{:?}", out.dialog);
        assert_eq!(out.prop_hidden, Some(true));
        assert_eq!(pv.stats.event_items.get("1"), Some(&1));
        assert_eq!(pv.stats.tasks.get(&6), Some(&(20 * 256 + 20)));
        assert_eq!(
            pv.stats.timer.map(|t| (t.id, t.interval, t.deadline)),
            Some((8, 3 * 600 * 18, 100 + 3 * 600 * 18))
        );

        let mut pv = new_view();
        arm(&mut pv, "arm8");
        let out = run_script(&root, &tables, &worlds, script, "main", &mut pv).unwrap();
        assert!(out.dialog.is_none(), "{:?}", out.dialog);
        assert_eq!(out.prop_hidden, Some(true));
        assert_eq!(pv.stats.event_items.get("1"), Some(&1));
        assert_eq!(pv.stats.tasks.get(&6), Some(&(20 * 256 + 10)), "i==8 does not advance task");
        assert_eq!(pv.stats.timer.map(|t| (t.id, t.interval, t.deadline)), Some((8, 60, 160)));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn mission_values_are_world_level_per_mission_id_and_separate_from_tasks() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "missionv",
            &[(
                "script/m.lua",
                "function set5() SetMissionV(1, 5); SetTask(1, 105) end\n\
                 function set9() SetMissionV(1, 9); SetTask(1, 109) end\n\
                 function get() Msg2Player(GetMissionV(1)..','..GetTask(1)) end\n",
            )],
        );
        let worlds = HashMap::new();
        let mut pv = ScriptPlayerView {
            name: "Hero".into(),
            world: 53,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&tables),
            now: 100,
        };
        let mut missions = MissionState::default();
        let script = r"\script\m.lua";
        let call = |missions: &mut MissionState, mission_id: i32, pv: &mut ScriptPlayerView, func: &str| {
            run_script_with_env(
                &root,
                &tables,
                &worlds,
                script,
                func,
                None,
                pv,
                None,
                ScriptWorldEnv {
                    missions,
                    mission_id,
                    npc_templates: None,
                    next_npc_id: None,
                },
            )
            .expect(func)
        };

        call(&mut missions, 1, &mut pv, "set5");
        assert_eq!(missions.get_value(53, 1, 1), 5);
        assert_eq!(pv.stats.tasks.get(&1), Some(&105));
        call(&mut missions, 2, &mut pv, "set9");
        assert_eq!(missions.get_value(53, 2, 1), 9);
        assert_eq!(missions.get_value(53, 1, 1), 5, "mission 1 stays independent of mission 2");
        assert_eq!(pv.stats.tasks.get(&1), Some(&109));

        let out = call(&mut missions, 1, &mut pv, "get");
        assert_eq!(out.messages, vec!["5,109"], "GetMissionV = mission value, GetTask = character task");
        let out = call(&mut missions, 2, &mut pv, "get");
        assert_eq!(out.messages, vec!["9,109"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn mission_state_is_keyed_by_world_and_mission_id() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "missionw",
            &[(
                "script/w.lua",
                "function set(v) SetMissionV(1, v) end\n\
                 function get() Msg2Player(GetMissionV(1)) end\n\
                 function arm() StartMissionTimer(1, 5, 50) end\n\
                 function count() Msg2Player(GetMSPlayerCount(1, 0)) end\n\
                 function say() Msg2MSAll(1, 'notice') end\n\
                 function close() CloseMission(1) end\n",
            )],
        );
        let worlds = HashMap::new();
        let mut pv53 = ScriptPlayerView {
            name: "Hero53".into(),
            world: 53,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&tables),
            now: 100,
        };
        let mut pv25 = ScriptPlayerView {
            name: "Hero25".into(),
            world: 25,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&tables),
            now: 100,
        };
        let mut missions = MissionState::default();
        let script = r"\script\w.lua";
        let call_sel = |missions: &mut MissionState, pv: &mut ScriptPlayerView, func: &str, sel: Option<i32>| {
            run_script_with_env(
                &root,
                &tables,
                &worlds,
                script,
                func,
                sel,
                pv,
                None,
                ScriptWorldEnv {
                    missions,
                    mission_id: 1,
                    npc_templates: None,
                    next_npc_id: None,
                },
            )
            .expect(func)
        };
        let call = |missions: &mut MissionState, pv: &mut ScriptPlayerView, func: &str| {
            call_sel(missions, pv, func, None)
        };
        let msg = |out: ScriptOutcome| out.messages.last().cloned().unwrap_or_default();

        call_sel(&mut missions, &mut pv53, "set", Some(5));
        call_sel(&mut missions, &mut pv25, "set", Some(9));
        assert_eq!(msg(call(&mut missions, &mut pv53, "get")), "5");
        assert_eq!(msg(call(&mut missions, &mut pv25, "get")), "9");
        assert_eq!(missions.get_value(53, 1, 1), 5);
        assert_eq!(missions.get_value(25, 1, 1), 9);

        call(&mut missions, &mut pv53, "arm");
        call(&mut missions, &mut pv25, "arm");
        assert_eq!(missions.timer_rest(53, 1, 5, 100), 50);
        assert_eq!(missions.timer_rest(25, 1, 5, 100), 50);

        assert_eq!(missions.add_player(53, 1, 101, 1), 1);
        assert_eq!(missions.add_player(25, 1, 202, 2), 1);
        assert_eq!(msg(call(&mut missions, &mut pv53, "count")), "1");
        assert_eq!(msg(call(&mut missions, &mut pv25, "count")), "1");
        assert_eq!(missions.next_player(53, 1, 0, 0), (1, 101));
        assert_eq!(missions.next_player(25, 1, 0, 0), (1, 202));
        assert_eq!(missions.next_player(53, 1, 0, 2), (0, 0));
        assert_eq!(missions.next_player(25, 1, 0, 2), (1, 202));

        let out53 = call(&mut missions, &mut pv53, "say");
        let out25 = call(&mut missions, &mut pv25, "say");
        assert_eq!(out53.mission_messages, vec![(53, 1, "notice".to_string())]);
        assert_eq!(out25.mission_messages, vec![(25, 1, "notice".to_string())]);

        call(&mut missions, &mut pv53, "close");
        assert!(!missions.contains_mission(53, 1));
        assert!(missions.contains_mission(25, 1));
        assert_eq!(missions.get_value(25, 1, 1), 9);
        assert_eq!(missions.timer_rest(25, 1, 5, 100), 50);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn getname_and_set_logout_rv_read_global_player_index() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "playerindex",
            &[(
                "script/pi.lua",
                "function named() Msg2Player('N:'..GetName()) end\n\
                 function leave(idx) PlayerIndex = idx; Msg2Player('N:'..GetName()); SetLogoutRV(0) end\n\
                 function logoutOnly() SetLogoutRV(0) end\n",
            )],
        );
        let worlds = HashMap::new();
        let mut missions = MissionState::default();
        let mut pv = ScriptPlayerView {
            name: "Hero".into(),
            world: 53,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&tables),
            now: 100,
        };
        pv.stats.logout_rv = 1;
        let script = r"\script\pi.lua";
        let run = |missions: &mut MissionState, pv: &mut ScriptPlayerView, func: &str, sel: Option<i32>| {
            run_script_with_env(
                &root,
                &tables,
                &worlds,
                script,
                func,
                sel,
                pv,
                None,
                ScriptWorldEnv {
                    missions,
                    mission_id: 1,
                    npc_templates: None,
                    next_npc_id: None,
                },
            )
            .expect(func)
        };

        let out = run(&mut missions, &mut pv, "named", None);
        assert_eq!(out.messages, vec!["N:"], "no PlayerIndex -> empty name");
        run(&mut missions, &mut pv, "logoutOnly", None);
        assert_eq!(pv.stats.logout_rv, 1, "no PlayerIndex -> SetLogoutRV is a no-op");

        let out = run(&mut missions, &mut pv, "leave", Some(101));
        assert_eq!(out.messages, vec!["N:Hero"], "PlayerIndex selects the active role view");
        assert_eq!(pv.stats.logout_rv, 0);

        pv.stats.logout_rv = 1;
        let mut empty = ScriptPlayerView {
            name: String::new(),
            world: 53,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&tables),
            now: 100,
        };
        empty.stats.logout_rv = 1;
        let out = run(&mut missions, &mut empty, "leave", Some(101));
        assert_eq!(out.messages, vec!["N:"], "empty mission view stays empty");
        assert_eq!(empty.stats.logout_rv, 1, "fake empty view is not mutated");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn mission_timers_next_player_close_and_game_over_are_isolated() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "missiont",
            &[(
                "script/t.lua",
                "function set1() SetMissionV(1, 5) end\n\
                 function set2() SetMissionV(1, 9) end\n\
                 function get1() Msg2Player(GetMissionV(1)) end\n\
                 function get2() Msg2Player(GetMissionV(1)) end\n\
                 function arm1() StartMissionTimer(1, 5, 50) end\n\
                 function arm2() StartMissionTimer(2, 5, 80) end\n\
                 function rest() Msg2Player(GetMSRestTime(1, 5)..':'..GetMSRestTime(2, 5)) end\n\
                 function stop1() StopMissionTimer(1, 5) end\n\
                 function close1() CloseMission(1) end\n\
                 function over2() GameOver() end\n\
                 function nextp0() local i,p=GetNextPlayer(1,0,0); Msg2Player(i..':'..p) end\n\
                 function nextp1() local i,p=GetNextPlayer(1,1,0); Msg2Player(i..':'..p) end\n\
                 function nextp2() local i,p=GetNextPlayer(1,2,0); Msg2Player(i..':'..p) end\n\
                 function nextg1a() local i,p=GetNextPlayer(1,0,1); Msg2Player(i..':'..p) end\n\
                 function nextg1b() local i,p=GetNextPlayer(1,1,1); Msg2Player(i..':'..p) end\n",
            )],
        );
        let worlds = HashMap::new();
        let mut pv = ScriptPlayerView {
            name: "Hero".into(),
            world: 53,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&tables),
            now: 100,
        };
        let mut missions = MissionState::default();
        let script = r"\script\t.lua";
        let call = |missions: &mut MissionState, mission_id: i32, pv: &mut ScriptPlayerView, func: &str| {
            run_script_with_env(
                &root,
                &tables,
                &worlds,
                script,
                func,
                None,
                pv,
                None,
                ScriptWorldEnv {
                    missions,
                    mission_id,
                    npc_templates: None,
                    next_npc_id: None,
                },
            )
            .expect(func)
        };
        let msg = |out: ScriptOutcome| out.messages.last().cloned().unwrap_or_default();

        call(&mut missions, 1, &mut pv, "set1");
        call(&mut missions, 2, &mut pv, "set2");
        assert_eq!(missions.get_value(53, 1, 1), 5);
        assert_eq!(missions.get_value(53, 2, 1), 9);
        assert_eq!(missions.add_player(53, 1, 101, 1), 1);
        assert_eq!(missions.add_player(53, 1, 202, 2), 2);
        assert_eq!(missions.add_player(53, 2, 303, 1), 1);

        call(&mut missions, 1, &mut pv, "arm1");
        call(&mut missions, 2, &mut pv, "arm2");
        assert_eq!(missions.timer_rest(53, 1, 5, 100), 50);
        assert_eq!(missions.timer_rest(53, 2, 5, 100), 80);
        pv.now = 110;
        assert_eq!(msg(call(&mut missions, 1, &mut pv, "rest")), "40:70");
        pv.now = 150;
        assert_eq!(msg(call(&mut missions, 1, &mut pv, "rest")), "0:30");
        call(&mut missions, 1, &mut pv, "stop1");
        pv.now = 110;
        assert_eq!(msg(call(&mut missions, 1, &mut pv, "rest")), "0:70");
        assert!(missions.mission(53, 2).is_some_and(|m| m.timers.iter().any(|t| t.id == 5)));

        assert_eq!(msg(call(&mut missions, 1, &mut pv, "nextp0")), "2:202");
        assert_eq!(msg(call(&mut missions, 1, &mut pv, "nextp2")), "1:101");
        assert_eq!(msg(call(&mut missions, 1, &mut pv, "nextp1")), "0:0");
        assert_eq!(msg(call(&mut missions, 1, &mut pv, "nextg1a")), "1:101");
        assert_eq!(msg(call(&mut missions, 1, &mut pv, "nextg1b")), "0:0");

        missions.set_value(53, 3, 1, 33);
        call(&mut missions, 1, &mut pv, "close1");
        assert!(!missions.contains_mission(53, 1));
        assert_eq!(missions.get_value(53, 1, 1), 0);
        assert_eq!(missions.get_value(53, 2, 1), 9);
        assert_eq!(missions.next_player(53, 2, 0, 0), (1, 303));

        call(&mut missions, 2, &mut pv, "over2");
        assert!(!missions.contains_mission(53, 2));
        assert_eq!(missions.get_value(53, 3, 1), 33);
        assert!(missions.contains_mission(53, 3));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn real_songjin_mission_scripts_run_without_lua_failures() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let dir = std::env::temp_dir().join(format!("jx-songjin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mission_dir = dir.join("script").join("missions").join("宋金战场pk战");
        std::fs::create_dir_all(&mission_dir).expect("mkdir");
        let names = ["宋金战场pk大战.lua", "宋金战场消息触发器.lua", "赛程总时间触发器.lua"];
        for name in names {
            let vpath = format!("\\script\\missions\\宋金战场pk战\\{name}");
            let bytes = real.read(&vpath).expect("read real mission script");
            std::fs::write(mission_dir.join(name), bytes).expect("copy script");
        }
        std::fs::write(
            dir.join("宋金战场头文件.lua"),
            real.read("宋金战场头文件.lua").expect("real header"),
        )
        .expect("copy real header");
        let root = DataRoot::open(&dir).expect("open fixture root");
        let worlds = HashMap::new();
        let mut pv = ScriptPlayerView {
            name: "Hero".into(),
            world: 53,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&tables),
            now: 100,
        };
        let mut missions = MissionState::default();
        let pk = r"\script\missions\宋金战场pk战\宋金战场pk大战.lua";
        let reports = r"\script\missions\宋金战场pk战\宋金战场消息触发器.lua";
        let schedule = r"\script\missions\宋金战场pk战\赛程总时间触发器.lua";
        let run_sel = |missions: &mut MissionState, mission_id: i32, pv: &mut ScriptPlayerView, script: &str, func: &str, sel: Option<i32>| {
            run_script_with_env(
                &root,
                &tables,
                &worlds,
                script,
                func,
                sel,
                pv,
                None,
                ScriptWorldEnv {
                    missions,
                    mission_id,
                    npc_templates: None,
                    next_npc_id: None,
                },
            )
            .unwrap_or_else(|e| panic!("{script} {func}: {e}"))
        };
        let run = |missions: &mut MissionState, mission_id: i32, pv: &mut ScriptPlayerView, script: &str, func: &str| {
            run_sel(missions, mission_id, pv, script, func, None)
        };

        let out = run(&mut missions, 1, &mut pv, pk, "InitMission");
        assert_eq!(missions.get_value(53, 1, 1), 1);
        assert!(missions.get_value(53, 1, 7) > 0, "MS_KEY random stored");
        let timer4 = missions
            .mission(53, 1)
            .and_then(|m| m.timers.iter().find(|t| t.id == 4))
            .expect("timer 4 armed by InitMission");
        assert_eq!((timer4.interval, timer4.deadline), (360, 460));
        assert_eq!(out.revive_all_worlds, vec![53]);
        assert!(!out.messages.is_empty(), "Msg2Player in InitMission");

        assert_eq!(missions.add_player(53, 1, 101, 1), 1);
        assert_eq!(missions.add_player(53, 1, 202, 2), 2);
        pv.now = 120;
        let out = run(&mut missions, 1, &mut pv, pk, "RunMission");
        assert_eq!(missions.get_value(53, 1, 1), 2);
        assert_eq!(pv.stats.fight_state, 1);
        let timer5 = missions
            .mission(53, 1)
            .and_then(|m| m.timers.iter().find(|t| t.id == 5))
            .expect("timer 5 armed by RunMission");
        assert_eq!((timer5.interval, timer5.deadline), (64800, 64920));
        assert_eq!(out.messages.len(), 1, "PutMessage emitted");

        missions.set_value(53, 1, 3, 5);
        missions.set_value(53, 1, 4, 2);
        pv.now = 140;
        let out = run(&mut missions, 1, &mut pv, reports, "OnTimer");
        assert_eq!(out.mission_messages.len(), 1, "ReportBattle Msg2MSAll");
        assert!(out
            .mission_messages
            .iter()
            .any(|(world, id, text)| *world == 53 && *id == 1 && text.contains('5') && text.contains('2')));

        missions.set_value(53, 1, 1, 1);
        missions.set_value(53, 1, 10, 0);
        let out = run(&mut missions, 1, &mut pv, reports, "OnTimer");
        assert!(out.mission_messages.is_empty(), "server1 trigger uses AddGlobalCountNews in signup");
        let news = out.global_news.first().expect("ReportMemberState AddGlobalCountNews");
        assert!(news.contains("Tống Kim"), "{news}");
        assert!(news.contains("3000"), "{news}");

        pv.stats.logout_rv = 1;
        let out = run_sel(&mut missions, 1, &mut pv, pk, "OnLeave", Some(101));
        assert_eq!(pv.stats.logout_rv, 0, "OnLeave SetLogoutRV(0) hits the role stats");
        assert_eq!(out.mission_messages.len(), 1, "OnLeave Msg2MSAll(1, name..leave)");
        assert_eq!((out.mission_messages[0].0, out.mission_messages[0].1), (53, 1));
        assert!(out.mission_messages[0].2.contains("Hero"), "GetName from PlayerIndex: {}", out.mission_messages[0].2);

        missions.set_value(53, 1, 1, 3);
        missions.start_timer(53, 1, 1, 10, pv.now);
        let out = run(&mut missions, 1, &mut pv, reports, "OnTimer");
        assert!(out.mission_messages.is_empty(), "one-arg Msg2MSAll is a no-op like C++");
        assert!(!missions.has_timer(53, 1, 1), "StopMissionTimer(1,1) clears timer 1 in state 3");

        missions.set_value(53, 2, 1, 9);
        missions.start_timer(53, 2, 5, 30, pv.now);
        let out = run(&mut missions, 1, &mut pv, schedule, "OnTimer");
        assert_eq!(out.mission_messages.len(), 1);
        assert!(!missions.contains_mission(53, 1), "CloseMission(1) removes mission 1");
        assert_eq!(missions.get_value(53, 2, 1), 9);
        assert!(missions.mission(53, 2).is_some_and(|m| m.timers.iter().any(|t| t.id == 5)));

        pv.now = 200;
        let out = run(&mut missions, 1, &mut pv, pk, "InitMission");
        assert_eq!(missions.get_value(53, 1, 1), 1);
        assert_eq!(out.revive_all_worlds, vec![53]);
        pv.now = 201;
        run(&mut missions, 1, &mut pv, pk, "EndMission");
        assert!(missions.close_mission(53, 1), "engine CloseMission removes the mission after EndMission");
        assert!(!missions.contains_mission(53, 1), "EndMission + close clears mission 1");
        assert_eq!(missions.get_value(53, 2, 1), 9, "mission 2 untouched");
        assert!(missions.mission(53, 2).is_some_and(|m| m.timers.iter().any(|t| t.id == 5)));
        let _ = std::fs::remove_dir_all(dir);
    }
    fn mgr_view(tables: &PlayerTables, name: &str) -> ScriptPlayerView {
        let mut stats = CharacterStats::new_wood(tables);
        stats.logout_rv = 1;
        ScriptPlayerView {
            name: name.into(),
            world: 53,
            x: 0,
            y: 0,
            stats,
            now: 100,
        }
    }

    fn mgr_run(
        root: &DataRoot,
        tables: &PlayerTables,
        missions: &mut MissionState,
        pv: &mut ScriptPlayerView,
        script: &str,
        func: &str,
        sel: Option<i32>,
    ) -> ScriptOutcome {
        let worlds = HashMap::from([(44, (0, 0)), (53, (0, 0))]);
        run_script_with_env(
            root,
            tables,
            &worlds,
            script,
            func,
            sel,
            pv,
            None,
            ScriptWorldEnv {
                missions,
                mission_id: 1,
                npc_templates: None,
                next_npc_id: None,
            },
        )
        .unwrap_or_else(|e| panic!("{script} {func}: {e}"))
    }

    #[test]
    fn player_directory_allocates_from_one_reuses_last_freed_and_leaves_missions() {
        let mut state = MissionState::default();
        assert_eq!(state.bind_player("a", 11, "Alpha"), 1);
        assert_eq!(state.bind_player("b", 22, "Beta"), 2);
        assert_eq!(state.bind_player("c", 33, "Gamma"), 3);
        assert_eq!(state.bind_player("b", 22, "Beta"), 2);
        state.set_value(53, 1, 1, 1);
        state.set_value(25, 2, 1, 1);
        state.add_online_player(53, 1, 1, 1);
        state.add_online_player(53, 1, 2, 2);
        state.add_online_player(25, 2, 1, 1);

        state.release_player("a");
        assert!(state.directory.is_released(1));
        assert!(!state.directory.is_released(0) && !state.directory.is_released(99));
        assert_eq!(state.recipients(53, 1), vec![2]);
        assert!(state.recipients(25, 2).is_empty());
        state.add_online_player(53, 1, 1, 1);
        assert_eq!(state.recipients(53, 1), vec![2], "offline index is not added");

        state.release_player("c");
        assert_eq!(state.bind_player("d", 44, "Delta"), 3, "last freed slot first");
        assert_eq!(state.bind_player("e", 55, "Eps"), 1);
        assert_eq!(state.bind_player("f", 66, "Zeta"), 4);

        assert_eq!(state.bind_player("b", 77, "BetaTwo"), 2);
        assert_eq!(state.directory.get(2).map(|p| p.character_id), Some(77));
        assert!(state.recipients(53, 1).is_empty(), "switching character leaves missions");
    }

    #[test]
    fn mission_player_removal_of_the_current_player_ends_the_iteration() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "mgr-iter",
            &[(
                "script/it.lua",
                "function main()\n\
                   local idx, p, seen = 0, 0, ''\n\
                   for n = 1, 10 do\n\
                     idx, p = GetNextPlayer(1, idx, 0)\n\
                     if idx == 0 then break end\n\
                     seen = seen..p\n\
                     DelMSPlayer(1, p, 0)\n\
                   end\n\
                   Msg2Player(seen..'#'..GetMSPlayerCount(1, 0))\n\
                 end\n",
            )],
        );
        let mut missions = MissionState::default();
        missions.set_value(53, 1, 1, 1);
        for (i, name) in ["A", "B", "C"].iter().enumerate() {
            let index = missions.bind_player(name, i as i64 + 1, name);
            missions.add_online_player(53, 1, index, 1);
        }
        let mut pv = mgr_view(&tables, "A");
        let out = mgr_run(&root, &tables, &mut missions, &mut pv, r"\script\it.lua", "main", None);
        assert_eq!(out.messages, vec!["3#2"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    fn mgr_slots(script_body: &str, tag: &str) -> Option<(Vec<String>, MissionState)> {
        let real = server_data()?;
        let tables = PlayerTables::load(&real);
        let source = format!(
            "function walk(idx)\n\
               local p, s = 0, ''\n\
               for n = 1, 20 do\n\
                 idx, p = GetNextPlayer(1, idx, 0)\n\
                 if idx == 0 then break end\n\
                 s = s..idx..':'..p..'/'..GetMSIdxGroup(1, idx)..' '\n\
               end\n\
               return s..'#'..GetMSPlayerCount(1, 0)\n\
             end\n\
             function main()\n{script_body}\nend\n"
        );
        let (dir, root) = temp_script_root(tag, &[("script/s.lua", source.as_str())]);
        let mut missions = MissionState::default();
        missions.set_value(53, 1, 1, 1);
        for (i, name) in ["A", "B", "C"].iter().enumerate() {
            assert_eq!(missions.bind_player(name, i as i64 + 1, name), i as i64 + 1);
        }
        let mut pv = mgr_view(&tables, "A");
        let out = mgr_run(&root, &tables, &mut missions, &mut pv, r"\script\s.lua", "main", None);
        let _ = std::fs::remove_dir_all(dir);
        Some((out.messages, missions))
    }

    #[test]
    fn mission_players_are_walked_from_the_newest_slot_to_the_oldest() {
        let Some((messages, missions)) = mgr_slots(
            "AddMSPlayer(1, 1, 1) AddMSPlayer(1, 2, 1) Msg2Player(walk(0))\n\
             AddMSPlayer(1, 3, 2) Msg2Player(walk(0))",
            "mgr2-order",
        ) else {
            return;
        };
        assert_eq!(messages, vec!["2:2/1 1:1/1 #2", "3:3/2 2:2/1 1:1/1 #3"]);
        assert_eq!(missions.next_player(53, 1, 0, 1), (2, 2), "group filter starts at the newest match");
        assert_eq!(missions.next_player(53, 1, 3, 1), (2, 2));
        assert_eq!(missions.next_player(53, 1, 2, 1), (1, 1));
        assert_eq!(missions.next_player(53, 1, 1, 1), (0, 0));
    }

    #[test]
    fn mission_player_added_while_iterating_is_not_visited_by_the_running_loop() {
        let Some((messages, _)) = mgr_slots(
            "AddMSPlayer(1, 1, 1) AddMSPlayer(1, 2, 1)\n\
             local idx, p = GetNextPlayer(1, 0, 0)\n\
             AddMSPlayer(1, 3, 1)\n\
             Msg2Player(idx..':'..p..' then '..walk(idx))\n\
             Msg2Player(walk(0))",
            "mgr2-add-mid",
        ) else {
            return;
        };
        assert_eq!(messages, vec!["2:2 then 1:1/1 #3", "3:3/1 2:2/1 1:1/1 #3"]);
    }

    #[test]
    fn mission_del_of_the_player_just_returned_stops_get_next_player() {
        let Some((messages, missions)) = mgr_slots(
            "AddMSPlayer(1, 1, 1) AddMSPlayer(1, 2, 1) AddMSPlayer(1, 3, 1)\n\
             local idx, p = GetNextPlayer(1, 0, 0)\n\
             idx, p = GetNextPlayer(1, idx, 0)\n\
             DelMSPlayer(1, p, 0)\n\
             local ni, np = GetNextPlayer(1, idx, 0)\n\
             Msg2Player(idx..':'..p..' -> '..ni..':'..np)\n\
             Msg2Player(walk(0))",
            "mgr2-del-current",
        ) else {
            return;
        };
        assert_eq!(messages, vec!["2:2 -> 0:0", "3:3/1 1:1/1 #2"]);
        assert_eq!(missions.next_player(53, 1, 99, 0), (0, 0), "a slot that never existed ends the loop");
    }

    #[test]
    fn mission_idx_group_reads_the_old_group_of_a_deleted_slot() {
        let Some((messages, mut missions)) = mgr_slots(
            "AddMSPlayer(1, 1, 1) AddMSPlayer(1, 2, 2)\n\
             DelMSPlayer(1, 2, 0)\n\
             Msg2Player(GetMSIdxGroup(1, 2)..','..GetMSIdxGroup(1, 3)..','..GetMSIdxGroup(1, 0))\n\
             AddMSPlayer(1, 3, 5)\n\
             Msg2Player(walk(0)..' old='..GetMSIdxGroup(1, 2))",
            "mgr2-tombstone",
        ) else {
            return;
        };
        assert_eq!(messages, vec!["2,0,0", "3:3/5 1:1/1 #2 old=2"]);
        missions.release_player("A");
        assert_eq!(missions.player_group(53, 1, 1), 1, "logout tombstones the slot and keeps its group");
        assert_eq!(missions.player_count(53, 1, 0), 1);
    }

    #[test]
    fn mission_add_same_player_twice_keeps_two_records_and_del_drops_the_newest() {
        let Some((messages, mut missions)) = mgr_slots(
            "AddMSPlayer(1, 2, 1) AddMSPlayer(1, 2, 2)\n\
             Msg2Player(walk(0)..' g1='..GetMSPlayerCount(1, 1)..' g2='..GetMSPlayerCount(1, 2))\n\
             DelMSPlayer(1, 2, 0) Msg2Player(walk(0))\n\
             AddMSPlayer(1, 2, 3) AddMSPlayer(1, 1, 1)",
            "mgr2-dup",
        ) else {
            return;
        };
        assert_eq!(messages, vec!["2:2/2 1:2/1 #2 g1=1 g2=1", "1:2/1 #1"]);
        assert_eq!(missions.player_count(53, 1, 0), 3);
        assert_eq!(missions.recipients(53, 1), vec![2, 1], "messages go once to each live player");
        missions.release_player("B");
        assert_eq!(missions.player_count(53, 1, 0), 1, "logout drops every record of the player");
        assert_eq!(missions.recipients(53, 1), vec![1]);
    }

    #[test]
    fn real_songjin_header_loads_and_drives_add_del_ms_player_and_game_over() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let header_name = "宋金战场头文件.lua";
        let header = real.read_text(header_name).expect("ported header at the Include path");

        let st = LuaState::new().expect("lua");
        register_jx_api(&st);
        st.exec_chunk(header_name, &header).expect("header loads");
        st.exec_chunk(
            "header_check",
            "assert(FRAME2TIME == 18 and TIMER_1 == 360 and TIMER_2 == 64800)\n\
             assert(MS_STATE == 1 and MS_KEY == 7 and MS_J_DEATHCOUNT == 3 and MS_S_DEATHCOUNT == 4)\n\
             assert(MS_SIGN_MONEY == 3000 and SJTASKID == 230 and SJTASKVLAUE == 231 and SJTASKKEY == 232)\n\
             for _, f in ipairs({'GameOver','SJ_JoinS','SJ_JoinJ','CheckLastBattle','GetMinAndSec','CheckShowKing'}) do\n\
               assert(type(_G[f]) == 'function', f)\n\
             end\n\
             local m, s = GetMinAndSec(62)\n\
             assert(m == 1 and s == 2)\n",
        )
        .expect("header constants and functions");

        let driver = "Include(\"宋金战场头文件.lua\");\n\
            function open() SetMissionV(MS_STATE, 1) end\n\
            function joinS() SJ_JoinS() end\n\
            function joinJ() SJ_JoinJ() end\n\
            function over() GameOver() end\n\
            function addOffline() AddMSPlayer(1, 99, 1) end\n\
            function addNoMission() AddMSPlayer(7, 1) end\n\
            function delB() DelMSPlayer(1, 2, 2) end\n\
            function removeSelf() RemoveMSPlayer(1, 1) end\n\
            function list()\n\
              local idx, p, s = 0, 0, ''\n\
              for n = 1, 20 do\n\
                idx, p = GetNextPlayer(1, idx, 0)\n\
                if idx == 0 then break end\n\
                s = s..p..'/'..GetMSIdxGroup(1, idx)..' '\n\
              end\n\
              Msg2Player(s..'#'..GetMSPlayerCount(1, 0))\n\
            end\n";
        let mut bom_header = vec![0xEF, 0xBB, 0xBF];
        bom_header.extend_from_slice(header.as_bytes());
        let bom_header = String::from_utf8(bom_header).expect("utf8");
        let bom_driver = format!("\u{feff}{driver}");
        let (dir, root) = temp_script_root(
            "mgr-header",
            &[
                (header_name, bom_header.as_str()),
                ("script/drv.lua", bom_driver.as_str()),
                ("script/bare.lua", "function over() GameOver() end\n"),
            ],
        );
        let script = r"\script\drv.lua";
        let mut missions = MissionState::default();
        assert_eq!(missions.bind_player("acc-a", 11, "Alpha"), 1);
        assert_eq!(missions.bind_player("acc-b", 22, "Beta"), 2);
        let mut a = mgr_view(&tables, "Alpha");
        let mut b = mgr_view(&tables, "Beta");
        let list = |missions: &mut MissionState, pv: &mut ScriptPlayerView| {
            mgr_run(&root, &tables, missions, pv, script, "list", None).messages.join("|")
        };

        mgr_run(&root, &tables, &mut missions, &mut a, script, "open", None);
        assert_eq!(list(&mut missions, &mut a), "#0");
        let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "joinS", None);
        assert!(out.dialog.is_some(), "SJ_JoinS runs to its closing Talk");
        assert_eq!(a.stats.cur_camp, 1);
        assert_eq!(a.stats.tasks.get(&231), Some(&1));
        assert_eq!(list(&mut missions, &mut a), "1/1 #1");
        let out = mgr_run(&root, &tables, &mut missions, &mut b, script, "joinJ", None);
        assert!(out.dialog.is_some(), "SJ_JoinJ runs to its closing Talk");
        assert_eq!(out.mission_messages.len(), 1);
        assert!(out.mission_messages[0].2.contains("Beta"), "{:?}", out.mission_messages);
        assert_eq!(list(&mut missions, &mut a), "2/2 1/1 #2");

        mgr_run(&root, &tables, &mut missions, &mut a, script, "addOffline", None);
        assert_eq!(list(&mut missions, &mut a), "2/2 1/1 #2", "no offline index");
        mgr_run(&root, &tables, &mut missions, &mut a, script, "joinS", None);
        assert_eq!(list(&mut missions, &mut a), "1/1 2/2 1/1 #3", "joining again adds a second record");
        mgr_run(&root, &tables, &mut missions, &mut a, script, "addNoMission", None);
        assert!(!missions.contains_mission(53, 7), "AddMSPlayer does not create a mission");

        a.stats.logout_rv = 1;
        a.world = 53;
        let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "over", None);
        assert!(missions.contains_mission(53, 1), "header GameOver shadows the engine hook");
        assert_eq!(a.stats.logout_rv, 0, "own entry writes the caller view");
        assert_eq!(out.logout_rv_writes, vec![("acc-b".to_string(), 22, 0)]);
        assert_eq!(a.world, 44, "NewWorld inside the loop does not end the iteration");

        a.world = 53;
        mgr_run(&root, &tables, &mut missions, &mut a, script, "delB", None);
        assert_eq!(list(&mut missions, &mut a), "1/1 1/1 #2");
        mgr_run(&root, &tables, &mut missions, &mut a, script, "removeSelf", None);
        assert_eq!(list(&mut missions, &mut a), "1/1 #1", "one call drops one record");
        mgr_run(&root, &tables, &mut missions, &mut a, script, "removeSelf", None);
        assert_eq!(list(&mut missions, &mut a), "#0");

        mgr_run(&root, &tables, &mut missions, &mut a, r"\script\bare.lua", "over", None);
        assert!(!missions.contains_mission(53, 1), "without the header the engine hook closes the mission");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn songjin_open_mission_and_signup_heads_join_by_camp_on_real_scripts() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let dir = std::env::temp_dir().join(format!("jx-songjin-entry-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mission_dir = dir.join("script").join("missions").join("宋金战场pk战");
        std::fs::create_dir_all(&mission_dir).expect("mkdir");
        for name in ["宋金战场pk大战.lua", "宋金战场宋方主管npc.lua", "宋金战场金方主管npc.lua"] {
            let vpath = format!("\\script\\missions\\宋金战场pk战\\{name}");
            std::fs::write(mission_dir.join(name), real.read(&vpath).expect("real script")).expect("copy");
        }
        std::fs::write(
            dir.join("宋金战场头文件.lua"),
            real.read("宋金战场头文件.lua").expect("real header"),
        )
        .expect("copy header");
        std::fs::write(
            dir.join("script").join("drv.lua"),
            "function open() OpenMission(1) end\n\
             function probe() Msg2Player(PIdx2MSDIdx(1, PlayerIndex)..':'..GetMSIdxGroup(1, PIdx2MSDIdx(1, PlayerIndex))) end\n",
        )
        .expect("driver");
        let root = DataRoot::open(&dir).expect("temp root");
        const SHEAD: &str = r"\script\missions\宋金战场pk战\宋金战场宋方主管npc.lua";
        const JHEAD: &str = r"\script\missions\宋金战场pk战\宋金战场金方主管npc.lua";
        let mut missions = MissionState::default();
        assert_eq!(missions.bind_player("acc-a", 11, "Alpha"), 1);
        assert_eq!(missions.bind_player("acc-b", 22, "Beta"), 2);
        let view = |name: &str| {
            let mut pv = mgr_view(&tables, name);
            pv.world = 44;
            pv.stats.level = 40;
            pv.stats.cash = 10_000;
            pv
        };
        let mut a = view("Alpha");
        mgr_run(&root, &tables, &mut missions, &mut a, r"\script\drv.lua", "open", None);
        assert!(missions.contains_mission(44, 1), "OpenMission creates the mission in the caller world");
        assert_eq!(missions.get_value(44, 1, 1), 1, "InitMission ran and opened signup");
        assert!(missions.has_timer(44, 1, 4), "InitMission armed report timer 4");

        let out = mgr_run(&root, &tables, &mut missions, &mut a, SHEAD, "main", None);
        assert!(out.dialog.is_some(), "Song head offers signup while state=1");
        let out = mgr_run(&root, &tables, &mut missions, &mut a, SHEAD, "Yes", None);
        assert_eq!(out.warped, Some((44, 31168, 133472)), "SJ_JoinS SetPos to the Song camp");
        assert_eq!((a.world, a.x, a.y), (44, 31168, 133472));
        assert_eq!(a.stats.cur_camp, 1);
        assert_eq!(a.stats.rev_pos, (44, 49));
        assert_eq!(a.stats.tasks.get(&231), Some(&1));
        assert_eq!(a.stats.cash, 7_000, "3000 signup fee paid");
        let out = mgr_run(&root, &tables, &mut missions, &mut a, r"\script\drv.lua", "probe", None);
        assert_eq!(out.messages.last().map(String::as_str), Some("1:1"), "PIdx2MSDIdx + group of the Song signup");

        let mut b = view("Beta");
        let out = mgr_run(&root, &tables, &mut missions, &mut b, JHEAD, "main", None);
        assert!(out.dialog.is_some(), "Jin head offers signup while state=1");
        let out = mgr_run(&root, &tables, &mut missions, &mut b, JHEAD, "Yes", None);
        assert_eq!(out.warped, Some((44, 47584, 106880)), "SJ_JoinJ SetPos to the Jin camp");
        assert_eq!((b.world, b.x, b.y), (44, 47584, 106880));
        assert_eq!(b.stats.cur_camp, 2);
        assert_eq!(b.stats.rev_pos, (44, 50));
        assert_eq!(b.stats.tasks.get(&231), Some(&2));
        assert_eq!(b.stats.cash, 7_000);
        let out = mgr_run(&root, &tables, &mut missions, &mut b, r"\script\drv.lua", "probe", None);
        assert_eq!(out.messages.last().map(String::as_str), Some("3:2"), "Jin record follows the two Song records");
        assert_eq!(missions.player_count(44, 1, 1), 2, "Song head adds explicitly and SJ_JoinS adds again, as shipped");
        assert_eq!(missions.player_count(44, 1, 2), 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn open_mission_twice_keeps_state_and_skips_init_again() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let dir = std::env::temp_dir().join(format!("jx-open-mission-dup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mission_dir = dir.join("script").join("missions").join("宋金战场pk战");
        std::fs::create_dir_all(&mission_dir).expect("mkdir");
        for name in ["宋金战场pk大战.lua", "宋金战场宋方主管npc.lua", "宋金战场金方主管npc.lua"] {
            let vpath = format!("\\script\\missions\\宋金战场pk战\\{name}");
            std::fs::write(mission_dir.join(name), real.read(&vpath).expect("real script")).expect("copy");
        }
        std::fs::write(
            dir.join("宋金战场头文件.lua"),
            real.read("宋金战场头文件.lua").expect("real header"),
        )
        .expect("copy header");
        std::fs::write(
            dir.join("script").join("drv.lua"),
            "function open() OpenMission(1) end\n",
        )
        .expect("driver");
        let root = DataRoot::open(&dir).expect("temp root");
        let mut missions = MissionState::default();
        let mut a = mgr_view(&tables, "Alpha");
        a.world = 44;
        assert!(!missions.contains_mission(44, 1));
        let out = mgr_run(&root, &tables, &mut missions, &mut a, r"\script\drv.lua", "open", None);
        assert!(missions.contains_mission(44, 1), "first OpenMission creates the mission");
        assert_eq!(missions.get_value(44, 1, 1), 1, "first OpenMission runs InitMission");
        assert!(missions.get_value(44, 1, 7) > 0, "MS_KEY seed set by InitMission");
        let timer = missions
            .mission(44, 1)
            .and_then(|m| m.timers.iter().find(|t| t.id == 4))
            .expect("first OpenMission arms timer 4");
        assert_eq!((timer.interval, timer.deadline), (360, 460));
        assert!(!out.messages.is_empty(), "InitMission Msg2Player emitted");

        missions.set_value(44, 1, 1, 77);
        missions.set_value(44, 1, 7, 12345);
        missions.start_timer(44, 1, 4, 999, 500);
        let out = mgr_run(&root, &tables, &mut missions, &mut a, r"\script\drv.lua", "open", None);
        assert!(missions.contains_mission(44, 1), "duplicate OpenMission leaves the mission in place");
        assert_eq!(missions.get_value(44, 1, 1), 77, "duplicate OpenMission does not reset state");
        assert_eq!(missions.get_value(44, 1, 7), 12345, "duplicate OpenMission does not reseed key");
        let timer = missions
            .mission(44, 1)
            .and_then(|m| m.timers.iter().find(|t| t.id == 4))
            .expect("timer 4 still present");
        assert_eq!((timer.interval, timer.deadline), (999, 1499), "duplicate OpenMission does not reset timer 4");
        assert!(out.messages.is_empty(), "duplicate OpenMission does not rerun InitMission Msg2Player");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn getname_and_set_logout_rv_resolve_another_role_through_player_index() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let pk = r"\script\missions\宋金战场pk战\宋金战场pk大战.lua";
        let mut missions = MissionState::default();
        assert_eq!(missions.bind_player("acc-a", 11, "Alpha"), 1);
        assert_eq!(missions.bind_player("acc-b", 22, "Beta"), 2);
        missions.set_value(53, 1, 1, 1);
        let mut a = mgr_view(&tables, "Alpha");

        let out = mgr_run(&root, &tables, &mut missions, &mut a, pk, "OnLeave", Some(2));
        assert_eq!(out.mission_messages.len(), 1);
        assert!(out.mission_messages[0].2.contains("Beta"), "{:?}", out.mission_messages);
        assert!(!out.mission_messages[0].2.contains("Alpha"));
        assert_eq!(out.logout_rv_writes, vec![("acc-b".to_string(), 22, 0)]);
        assert_eq!(a.stats.logout_rv, 1, "caller is not written");

        let out = mgr_run(&root, &tables, &mut missions, &mut a, pk, "OnLeave", Some(1));
        assert!(out.mission_messages[0].2.contains("Alpha"));
        assert!(out.logout_rv_writes.is_empty());
        assert_eq!(a.stats.logout_rv, 0, "own index writes the caller view");

        a.stats.logout_rv = 1;
        missions.release_player("acc-b");
        let out = mgr_run(&root, &tables, &mut missions, &mut a, pk, "OnLeave", Some(2));
        assert!(!out.mission_messages.iter().any(|m| m.2.contains("Alpha") || m.2.contains("Beta")));
        assert!(out.logout_rv_writes.is_empty());
        assert_eq!(a.stats.logout_rv, 1, "released index writes nobody");

        let (dir, troot) = temp_script_root(
            "mgr-self",
            &[("script/self.lua", "function main() Msg2Player(PlayerIndex..':'..GetName()) end\n")],
        );
        let out = mgr_run(&troot, &tables, &mut missions, &mut a, r"\script\self.lua", "main", None);
        assert_eq!(out.messages, vec!["1:Alpha"], "a run starts with PlayerIndex = its own slot");
        let _ = std::fs::remove_dir_all(dir);
    }

    fn mgr3_fixture(tag: &str, mission_script: &str, driver: &str) -> Option<(std::path::PathBuf, DataRoot, PlayerTables)> {
        let real = server_data()?;
        let mut tables = PlayerTables::load(&real);
        tables.mission_scripts = Arc::new(HashMap::from([
            (0, r"\script\ms.lua".to_string()),
            (1, r"\script\ms.lua".to_string()),
        ]));
        let (dir, root) = temp_script_root(tag, &[("script/ms.lua", mission_script), ("script/drv.lua", driver)]);
        Some((dir, root, tables))
    }

    fn mgr3_write(op: TargetOp) -> TargetWrite {
        TargetWrite {
            account: "acc-b".into(),
            character_id: 22,
            op,
        }
    }

    #[test]
    fn close_mission_runs_end_mission_before_stopping_the_mission() {
        let Some((dir, root, tables)) = mgr3_fixture(
            "mgr3-close",
            "function EndMission()\n\
               Msg2Player('end:'..GetMissionV(1)..':'..GetMSPlayerCount(1, 0)..':'..GetMSRestTime(1, 5))\n\
               SetMissionV(2, 77)\n\
               Msg2Player('written:'..GetMissionV(2))\n\
               CloseMission(1)\n\
             end\n",
            "function main()\n\
               Msg2Player('before:'..GetMissionV(1)..':'..GetMSPlayerCount(1, 0)..':'..GetMSRestTime(1, 5))\n\
               CloseMission(1)\n\
               Msg2Player('after:'..GetMissionV(1)..':'..GetMissionV(2)..':'..GetMSPlayerCount(1, 0)..':'..GetMSRestTime(1, 5))\n\
               CloseMission(1)\n\
               CloseMission(9)\n\
             end\n",
        ) else {
            return;
        };
        let real_tables = PlayerTables::load(&server_data().unwrap());
        assert_eq!(
            real_tables.mission_scripts.get(&1).map(String::as_str),
            Some(r"\script\missions\宋金战场pk战\宋金战场pk大战.lua"),
            "settings/task/missions.txt row id + 1"
        );
        let mut missions = MissionState::default();
        assert_eq!(missions.bind_player("acc-a", 11, "Alpha"), 1);
        missions.set_value(53, 1, 1, 5);
        missions.start_timer(53, 1, 5, 50, 100);
        missions.add_online_player(53, 1, 1, 1);
        missions.set_value(53, 2, 1, 9);
        missions.start_timer(53, 2, 6, 50, 100);
        missions.set_value(53, 9, 1, 3);
        let mut a = mgr_view(&tables, "Alpha");
        let out = mgr_run(&root, &tables, &mut missions, &mut a, r"\script\drv.lua", "main", None);
        assert_eq!(out.messages, vec!["before:5:1:50", "end:5:1:50", "written:77", "after:0:0:0:0"]);
        assert!(!missions.contains_mission(53, 1));
        assert!(!missions.contains_mission(53, 9), "a mission without a missions.txt row still closes");
        assert!(missions.contains_mission(53, 2));
        assert_eq!(missions.due_timers(10_000), vec![(53, 2, 6)]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn lua_error_in_end_mission_still_closes_the_whole_mission() {
        let Some((dir, root, tables)) = mgr3_fixture(
            "mgr3-error",
            "function EndMission()\n\
               Msg2Player('partial')\n\
               error('boom')\n\
               Msg2Player('unreachable')\n\
             end\n",
            "function main()\n\
               CloseMission(1)\n\
               Msg2Player('caller continues:'..GetMSPlayerCount(1, 0))\n\
             end\n",
        ) else {
            return;
        };
        let mut missions = MissionState::default();
        assert_eq!(missions.bind_player("acc-a", 11, "Alpha"), 1);
        missions.set_value(53, 1, 1, 5);
        missions.start_timer(53, 1, 5, 50, 100);
        missions.add_online_player(53, 1, 1, 1);
        let mut a = mgr_view(&tables, "Alpha");
        let out = mgr_run(&root, &tables, &mut missions, &mut a, r"\script\drv.lua", "main", None);
        assert_eq!(out.messages, vec!["partial", "caller continues:0"]);
        assert!(missions.mission(53, 1).is_none());
        assert!(missions.due_timers(10_000).is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn del_ms_player_runs_on_leave_as_the_removed_player() {
        let Some((dir, root, tables)) = mgr3_fixture(
            "mgr3-leave",
            "function OnLeave(RoleIndex)\n\
               Msg2Player('leave:'..RoleIndex..':'..PlayerIndex..':'..GetName()..':'..GetMSPlayerCount(1, 0))\n\
               SetTaskTemp(200, 7)\n\
               SetFightState(1)\n\
               SetLogoutRV(0)\n\
             end\n",
            "function kickB() DelMSPlayer(1, 2, 0) Msg2Player('back:'..PlayerIndex) end\n\
             function kickSelf() DelMSPlayer(1, 1) end\n\
             function kickZero() DelMSPlayer(0, 2, 0) end\n",
        ) else {
            return;
        };
        let script = r"\script\drv.lua";
        let mut missions = MissionState::default();
        assert_eq!(missions.bind_player("acc-a", 11, "Alpha"), 1);
        assert_eq!(missions.bind_player("acc-b", 22, "Beta"), 2);
        missions.set_value(53, 0, 1, 1);
        missions.set_value(53, 1, 1, 1);
        missions.add_online_player(53, 1, 1, 1);
        missions.add_online_player(53, 1, 2, 2);
        missions.add_online_player(53, 0, 2, 2);
        let mut a = mgr_view(&tables, "Alpha");
        a.stats.fight_state = 0;

        let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "kickB", None);
        assert_eq!(out.messages, vec!["leave:2:2:Beta:1", "back:1"], "record is gone before OnLeave runs");
        assert_eq!(out.logout_rv_writes, vec![("acc-b".to_string(), 22, 0)]);
        assert_eq!(
            missions.take_target_writes(),
            vec![mgr3_write(TargetOp::TaskTemp(200, 7)), mgr3_write(TargetOp::FightState(1))]
        );
        assert!(!a.stats.task_temps.contains_key(&200), "caller task temp untouched");
        assert_eq!((a.stats.fight_state, a.stats.logout_rv), (0, 1), "caller flags untouched");

        let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "kickB", None);
        assert_eq!(out.messages, vec!["back:1"], "no record removed, no OnLeave");
        assert!(missions.take_target_writes().is_empty());

        let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "kickZero", None);
        assert!(out.messages.is_empty(), "mission id 0 never runs OnLeave");
        assert_eq!(missions.player_count(53, 0, 0), 0);

        let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "kickSelf", None);
        assert_eq!(out.messages, vec!["leave:1:1:Alpha:0"]);
        assert!(missions.take_target_writes().is_empty());
        assert_eq!(a.stats.task_temps.get(&200), Some(&7));
        assert_eq!((a.stats.fight_state, a.stats.logout_rv), (1, 0));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn player_index_target_writes_survive_a_failing_run_and_skip_released_slots() {
        let Some((dir, root, tables)) = mgr3_fixture(
            "mgr3-target",
            "",
            "function boom()\n\
               SetFightState(1)\n\
               PlayerIndex = 2\n\
               SetFightState(1)\n\
               SetLogoutRV(1)\n\
               error('x')\n\
             end\n\
             function probe()\n\
               PlayerIndex = 2\n\
               Msg2Player(tostring(GetCamp())..':'..NewWorld(44, 10, 20))\n\
               SetRevPos(5)\n\
               Msg2Player(NewWorld(999, 10, 20))\n\
               SetCurCamp(3)\n\
             end\n",
        ) else {
            return;
        };
        let script = r"\script\drv.lua";
        let mut missions = MissionState::default();
        assert_eq!(missions.bind_player("acc-a", 11, "Alpha"), 1);
        assert_eq!(missions.bind_player("acc-b", 22, "Beta"), 2);
        let mut a = mgr_view(&tables, "Alpha");
        a.stats.fight_state = 0;
        let worlds = HashMap::new();
        let err = run_script_with_env(
            &root,
            &tables,
            &worlds,
            script,
            "boom",
            None,
            &mut a,
            None,
            ScriptWorldEnv {
                missions: &mut missions,
                mission_id: 1,
                npc_templates: None,
                next_npc_id: None,
            },
        );
        assert!(err.is_err());
        assert_eq!(
            missions.take_target_writes(),
            vec![mgr3_write(TargetOp::FightState(1)), mgr3_write(TargetOp::LogoutRv(1))]
        );

        missions.set_target_views(HashMap::from([(2, TargetView { world: 53, camp: 4, cur_camp: 4, sex: 0, tasks: HashMap::new() })]));
        let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "probe", None);
        assert_eq!(out.messages, vec!["4:1", "0"]);
        assert!(out.warped.is_none());
        assert_eq!(a.world, 53);
        assert_eq!(
            missions.take_target_writes(),
            vec![
                mgr3_write(TargetOp::Warp(44, 320, 640)),
                mgr3_write(TargetOp::RevPos(44, 5)),
                mgr3_write(TargetOp::Message("Bản đồ 999 chưa được tải, tạm ở lại bản đồ hiện tại.".into())),
                mgr3_write(TargetOp::CurCamp(3)),
            ]
        );

        missions.release_player("acc-b");
        let (rev, cur) = (a.stats.rev_pos, a.stats.cur_camp);
        let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "probe", None);
        assert_eq!(out.messages, vec!["nil:0", "0"]);
        assert!(missions.take_target_writes().is_empty());
        assert!(out.warped.is_none());
        assert_eq!((a.world, a.stats.rev_pos, a.stats.cur_camp), (53, rev, cur));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn set_fight_state_normalizes_to_bool_and_set_cur_camp_rejects_negative_caller() {
        let Some((dir, root, tables)) = mgr3_fixture(
            "mgr3-fix",
            "",
            "function fight(v)\nSetFightState(v)\nend\n\
             function fightHalf()\nSetFightState(0.5)\nend\n\
             function fightNegHalf()\nSetFightState(-0.5)\nend\n\
             function fightNil()\nSetFightState(nil)\nend\n\
             function fightNoArg()\nSetFightState()\nend\n\
             function enemyFight(v)\nPlayerIndex = 2\nSetFightState(v)\nend\n\
             function callerCamp(v)\nSetCurCamp(v)\nend\n\
             function enemyCamp(v)\nPlayerIndex = 2\nSetCurCamp(v)\nend\n",
        ) else {
            return;
        };
        let script = r"\script\drv.lua";
        let mut missions = MissionState::default();
        assert_eq!(missions.bind_player("acc-a", 11, "Alpha"), 1);
        assert_eq!(missions.bind_player("acc-b", 22, "Beta"), 2);
        let mut a = mgr_view(&tables, "Alpha");

        a.stats.fight_state = 0;
        mgr_run(&root, &tables, &mut missions, &mut a, script, "fight", Some(2));
        assert_eq!(a.stats.fight_state, 1, "SetFightState(2) -> 1");
        mgr_run(&root, &tables, &mut missions, &mut a, script, "fight", Some(0));
        assert_eq!(a.stats.fight_state, 0, "SetFightState(0) -> 0");
        mgr_run(&root, &tables, &mut missions, &mut a, script, "fight", Some(-3));
        assert_eq!(a.stats.fight_state, 1, "SetFightState(-3) -> 1");
        a.stats.fight_state = 0;
        mgr_run(&root, &tables, &mut missions, &mut a, script, "fightHalf", None);
        assert_eq!(a.stats.fight_state, 1, "SetFightState(0.5) -> 1");
        a.stats.fight_state = 0;
        mgr_run(&root, &tables, &mut missions, &mut a, script, "fightNegHalf", None);
        assert_eq!(a.stats.fight_state, 1, "SetFightState(-0.5) -> 1");
        a.stats.fight_state = 1;
        mgr_run(&root, &tables, &mut missions, &mut a, script, "fightNil", None);
        assert_eq!(a.stats.fight_state, 0, "SetFightState(nil) -> 0");
        a.stats.fight_state = 1;
        mgr_run(&root, &tables, &mut missions, &mut a, script, "fightNoArg", None);
        assert_eq!(a.stats.fight_state, 0, "SetFightState() -> 0");

        mgr_run(&root, &tables, &mut missions, &mut a, script, "enemyFight", Some(7));
        assert_eq!(
            missions.take_target_writes(),
            vec![mgr3_write(TargetOp::FightState(1))]
        );

        a.stats.cur_camp = 2;
        mgr_run(&root, &tables, &mut missions, &mut a, script, "callerCamp", Some(-1));
        assert_eq!(a.stats.cur_camp, 2, "negative camp is ignored for the caller");
        mgr_run(&root, &tables, &mut missions, &mut a, script, "callerCamp", Some(3));
        assert_eq!(a.stats.cur_camp, 3);
        mgr_run(&root, &tables, &mut missions, &mut a, script, "enemyCamp", Some(-1));
        assert!(missions.take_target_writes().is_empty(), "negative camp is ignored for the target");
        mgr_run(&root, &tables, &mut missions, &mut a, script, "enemyCamp", Some(3));
        assert_eq!(
            missions.take_target_writes(),
            vec![mgr3_write(TargetOp::CurCamp(3))]
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn real_close_mission_game_over_applies_header_reset_to_each_player_once() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let schedule = r"\script\missions\宋金战场pk战\赛程总时间触发器.lua";
        let mut missions = MissionState::default();
        assert_eq!(missions.bind_player("acc-a", 11, "Alpha"), 1);
        assert_eq!(missions.bind_player("acc-b", 22, "Beta"), 2);
        missions.set_value(53, 1, 1, 2);
        missions.start_timer(53, 1, 5, 50, 100);
        missions.add_online_player(53, 1, 1, 1);
        missions.add_online_player(53, 1, 2, 2);
        missions.set_target_views(HashMap::from([(2, TargetView { world: 53, camp: 4, cur_camp: 4, sex: 0, tasks: HashMap::new() })]));
        let mut a = mgr_view(&tables, "Alpha");
        a.stats.camp = 3;
        a.stats.cur_camp = 1;
        a.stats.fight_state = 1;
        a.stats.task_temps.insert(200, 1);
        a.stats.death_script = r"\script\missions\宋金战场pk战\主角死亡.lua".into();

        let out = mgr_run(&root, &tables, &mut missions, &mut a, schedule, "OnTimer", None);
        assert!(!missions.contains_mission(53, 1));
        assert!(missions.due_timers(10_000).is_empty());

        assert_eq!((a.stats.cur_camp, a.stats.camp), (3, 3), "caller gets its own camp, not Beta's");
        assert_eq!(a.stats.task_temps.get(&200), Some(&0));
        assert_eq!((a.stats.logout_rv, a.stats.fight_state), (0, 0));
        assert_eq!(a.stats.death_script, "", "GameOver clears SetDeathScript on the caller");
        assert_eq!(a.stats.rev_pos, (78, 33), "Song branch");
        assert_eq!((a.world, a.x, a.y), (44, 886 * 32, 4499 * 32));
        assert_eq!(out.warped, Some((44, 886 * 32, 4499 * 32)));

        assert_eq!(out.logout_rv_writes, vec![("acc-b".to_string(), 22, 0)]);
        assert_eq!(
            missions.take_target_writes(),
            vec![
                mgr3_write(TargetOp::CurCamp(4)),
                mgr3_write(TargetOp::TaskTemp(200, 0)),
                mgr3_write(TargetOp::DeathScript(String::new())),
                mgr3_write(TargetOp::RevPos(100, 45)),
                mgr3_write(TargetOp::FightState(0)),
                mgr3_write(TargetOp::Warp(44, 1585 * 32, 3215 * 32)),
            ],
            "Jin branch, once, and nothing addressed to the caller"
        );
    }

    #[test]
    fn obj3_ported_scripts_load_and_run_main() {
        const SCRIPTS: &[&str] = &[
        r"\script\missions\citywar_global\citybulletin.lua",
        r"\script\中原北区\天忍教\天忍教室内3\obj\天忍教-储物箱1.lua",
        r"\script\中原北区\天忍教\天忍教室内3\obj\天忍教-储物箱2.lua",
        r"\script\中原北区\少林派\少林派\obj\地图_sll50_石头1.lua",
        r"\script\中原北区\少林派\少林派\obj\地图_sll50_石头2.lua",
        r"\script\中原北区\少林派\少林派\obj\少林派储物箱1.lua",
        r"\script\中原北区\少林派\少林派\obj\少林派储物箱2.lua",
        r"\script\中原北区\汴京\汴京\obj\汴京-储物箱1.lua",
        r"\script\中原北区\汴京\汴京\obj\汴京-储物箱2.lua",
        r"\script\中原北区\汴京\汴京\obj\汴京-储物箱4.lua",
        r"\script\中原北区\汴京\汴京\obj\汴京-储物箱5.lua",
        r"\script\中原北区\汴京\汴京\obj\汴京-告示牌1.lua",
        r"\script\中原北区\汴京\汴京\obj\汴京-告示牌2.lua",
        r"\script\中原北区\汴京\汴京\obj\汴京-石碑1.lua",
        r"\script\中原北区\汴京\汴京\obj\汴京-石碑2.lua",
        r"\script\中原北区\汴京\汴京\obj\汴京-路标1.lua",
        r"\script\中原北区\汴京\汴京\obj\汴京-路标2.lua",
        r"\script\中原北区\汴京\汴京\obj\汴京-路标3.lua",
        r"\script\中原北区\汴京\汴京\obj\汴京-路标4.lua",
        r"\script\中原南区\丐帮\丐帮\obj\丐帮储物箱1.lua",
        r"\script\中原南区\稻香村\obj\稻香村_储物箱1.lua",
        r"\script\中原南区\稻香村\obj\稻香村_储物箱2.lua",
        r"\script\中原南区\稻香村\obj\稻香村_告示牌.lua",
        r"\script\中原南区\稻香村\obj\稻香村_告示牌1.lua",
        r"\script\中原南区\稻香村\obj\稻香村_路标1.lua",
        r"\script\中原南区\稻香村\obj\稻香村_路标2.lua",
        r"\script\江南区\五毒教\五毒教\obj\五毒教储物箱1.lua",
        r"\script\江南区\五毒教\五毒教\obj\五毒教储物箱2.lua",
        r"\script\江南区\五毒教\五毒教\obj\路标_五毒教to武夷山.lua",
        r"\script\西北北区\昆仑派\昆仑派\obj\昆仑派储物箱1.lua",
        r"\script\西北北区\昆仑派\昆仑派\obj\昆仑派储物箱2.lua",
        r"\script\西北北区\昆仑派\昆仑派\obj\路标_昆仑派to快活林迷宫.lua",
        r"\script\西北北区\昆仑派\昆仑派\obj\路标_昆仑派to龙门镇.lua",
        r"\script\西北南区\凤翔\地图Obj\西北南区-凤翔府-储物箱1.lua",
        r"\script\西北南区\凤翔\地图Obj\西北南区-凤翔府-储物箱2.lua",
        r"\script\西北南区\凤翔\地图Obj\西北南区-凤翔府-储物箱3.lua",
        r"\script\西北南区\凤翔\地图Obj\西北南区-凤翔府-储物箱4.lua",
        r"\script\西北南区\凤翔\地图Obj\西北南区-凤翔府-储物箱5.lua",
        r"\script\西北南区\凤翔\地图Obj\西北南区-凤翔府-告示牌1.lua",
        r"\script\西北南区\凤翔\地图Obj\西北南区-凤翔府-告示牌2.lua",
        r"\script\西北南区\凤翔\地图Obj\西北南区-凤翔府-告示牌4.lua",
        r"\script\西北南区\凤翔\地图Obj\西北南区-凤翔府-路标1.lua",
        r"\script\西北南区\凤翔\地图Obj\西北南区-凤翔府-路标2.lua",
        r"\script\西北南区\凤翔\地图Obj\西北南区-凤翔府-路标3.lua",
        r"\script\西南北区\唐门\唐门\obj\tmobj01.lua",
        r"\script\西南北区\唐门\唐门\obj\西南北区-唐门-储物箱1.lua",
        r"\script\西南北区\唐门\唐门\obj\西南北区-唐门-储物箱2.lua",
        r"\script\西南北区\唐门\唐门\obj\西南北区-唐门-告示牌1.lua",
        r"\script\西南北区\唐门\唐门\obj\西南北区-唐门-告示牌2.lua",
        r"\script\西南北区\唐门\唐门\obj\西南北区-唐门-告示牌3.lua",
        r"\script\西南北区\唐门\唐门\obj\西南北区-唐门-告示牌4.lua",
        r"\script\西南北区\唐门\唐门\obj\西南北区-唐门-告示牌5.lua",
        r"\script\西南北区\峨嵋派\峨嵋派\Obj\西南北区-峨嵋派-储物箱1.lua",
        r"\script\西南北区\峨嵋派\峨嵋派\Obj\西南北区-峨嵋派-储物箱2.lua",
        r"\script\西南北区\峨嵋派\峨嵋派\Obj\西南北区-峨嵋派-告示牌1.lua",
        r"\script\西南北区\峨嵋派\峨嵋派\Obj\西南北区-峨嵋派-告示牌3.lua",
        r"\script\西南北区\峨嵋派\峨嵋派\Obj\西南北区-峨嵋派-告示牌5.lua",
        r"\script\西南北区\峨嵋派\峨嵋派\Obj\西南北区-峨嵋派-告示牌7.lua",
        r"\script\西南北区\成都\成都\地图Obj\emobj01.lua",
        r"\script\西南北区\成都\成都\地图Obj\西南北区-成都府-储物箱1.lua",
        r"\script\西南北区\成都\成都\地图Obj\西南北区-成都府-储物箱2.lua",
        r"\script\西南北区\成都\成都\地图Obj\西南北区-成都府-储物箱3.lua",
        r"\script\西南北区\成都\成都\地图Obj\西南北区-成都府-储物箱4.lua",
        r"\script\西南北区\成都\成都\地图Obj\西南北区-成都府-储物箱5.lua",
        r"\script\西南北区\成都\成都\地图Obj\西南北区-成都府-告示牌1.lua",
        r"\script\西南北区\成都\成都\地图Obj\西南北区-成都府-告示牌2.lua",
        r"\script\西南北区\成都\成都\地图Obj\西南北区-成都府-告示牌3.lua",
        r"\script\西南北区\成都\成都\地图Obj\西南北区-成都府-告示牌4.lua",
        r"\script\西南北区\成都\成都\地图Obj\西南北区-成都府-告示牌5.lua",
        r"\script\西南北区\成都\成都\地图Obj\西南北区-成都府-路标1.lua",
        r"\script\西南北区\成都\成都\地图Obj\西南北区-成都府-路标2.lua",
        r"\script\西南北区\成都\成都\地图Obj\西南北区-成都府-路标3.lua",
        r"\script\西南北区\成都\成都\地图Obj\西南北区-成都府-路标4.lua",
        r"\script\西南北区\成都\成都\地图Obj\西南北区-成都府-路标5.lua",
        r"\script\西南北区\成都\成都\地图Obj\西南北区-成都府-路标6.lua",
        r"\script\西南南区\翠烟门\翠烟门\obj\捡拾_cyl20_大曼陀罗花.lua",
        r"\script\西南南区\翠烟门\翠烟门\obj\翠烟门储物箱1.lua",
        r"\script\西南南区\翠烟门\翠烟门\obj\翠烟门储物箱2.lua",
        r"\script\西南南区\翠烟门\翠烟门\obj\路标_翠烟门to大理府.lua",
        ];
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let worlds = travel_worlds(&[53]);
        for script in SCRIPTS {
            let bytes = root.read(script).unwrap_or_else(|e| panic!("{script}: {e}"));
            assert!(bytes.starts_with(&[0xEF, 0xBB, 0xBF]), "{script}: UTF-8 BOM expected");
            assert!(std::str::from_utf8(&bytes[3..]).is_ok(), "{script}: UTF-8 body expected");
            let mut pv = grant_view(&tables, 0, 0);
            let out = run_script(&root, &tables, &worlds, script, "main", &mut pv);
            assert!(out.is_ok(), "{script}: {out:?}");
        }
        let timer_head = r"\script\Global\TimerHead.lua";
        let bytes = root.read(timer_head).expect("TimerHead.lua included by the flower obj");
        assert!(bytes.starts_with(&[0xEF, 0xBB, 0xBF]), "{timer_head}: UTF-8 BOM expected");
        assert!(std::str::from_utf8(&bytes[3..]).is_ok(), "{timer_head}: UTF-8 body expected");
    }

    #[test]
    fn get_item_count_by_name_counts_the_questkey_id_as_well() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let questkey = format!("\u{feff}{}", real.read_text(r"\settings\item\questkey.txt").expect("questkey.txt"));
        let (dir, root) = temp_script_root(
            "itemcountname",
            &[
                ("settings/item/questkey.txt", questkey.as_str()),
                (
                    "script/count.lua",
                    "\u{feff}function main()\n\
                     local name = '大曼陀罗花'\n\
                     local before = GetItemCount(name)\n\
                     AddEventItem(1) AddEventItem(1) AddEventItem(2)\n\
                     local by_id = GetItemCount(name)\n\
                     AddEventItem(name) AddEventItem('no such item') AddEventItem(351)\n\
                     Say(table.concat({before, by_id, GetItemCount(name), GetItemCount(1), HaveItem(name),\n\
                       GetItemCount('银雪鱼'), GetItemCount('no such item'), HaveItem('no such item'),\n\
                       GetItemCount('351'), GetItemCount(351)}, ','), 0)\n\
                     end\n",
                ),
            ],
        );
        let mut pv = grant_view(&tables, 0, 0);
        assert_eq!(says(&root, &tables, r"\script\count.lua", &mut pv), "0,2,3,2,1,1,0,1,0,1");
        let _ = std::fs::remove_dir_all(dir);
    }

    fn sale_ids_reachable_from(root: &DataRoot, scripts: impl IntoIterator<Item = String>) -> BTreeMap<i32, Vec<String>> {
        let mut pending: Vec<String> = scripts.into_iter().collect();
        let mut seen = std::collections::BTreeSet::new();
        let mut ids: BTreeMap<i32, Vec<String>> = BTreeMap::new();
        while let Some(script) = pending.pop() {
            if !seen.insert(script.replace('/', "\\").to_ascii_lowercase()) {
                continue;
            }
            let Ok(text) = root.read_text(&script) else { continue };
            for line in text.lines() {
                let code = line.split("--").next().unwrap_or("");
                for (at, _) in code.match_indices("Include") {
                    let rest = code[at + "Include".len()..].trim_start();
                    let Some(arg) = rest.strip_prefix('(').map(str::trim_start) else { continue };
                    let Some(path) = arg.strip_prefix('"').and_then(|a| a.split('"').next()) else { continue };
                    pending.push(include_vpath(root, &script, &path.replace("\\\\", "\\")));
                }
                for (at, _) in code.match_indices("Sale") {
                    if code[..at].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_') {
                        continue;
                    }
                    let Some(arg) = code[at + "Sale".len()..].trim_start().strip_prefix('(') else { continue };
                    let digits: String = arg.trim_start().chars().take_while(char::is_ascii_digit).collect();
                    if let Ok(id) = digits.parse::<i32>() {
                        ids.entry(id).or_default().push(script.clone());
                    }
                }
            }
        }
        ids
    }

    #[test]
    fn t2_cities_loaded_world_talker_scripts_all_exist_and_run_main() {
        const NOT_YET_PORTED: &[(&str, &str)] = &[
            (r"\script\global\seasonnpc.lua", "Dã Tẩu: bản gốc là hệ quest daily 47KB/56 hàm, chờ lát riêng"),
            (r"\script\global\路人_礼官.lua", "Lễ Quan: bản gốc là menu sự kiện 19KB/15 hàm, chờ lát riêng"),
            (r"\script\missions\bw\bwmanager_chengdu.lua", "BW manager Thành Đô: hệ lôi đài BW/mission theo đội chưa cài (bwhead/branch_bwsj), chờ lát riêng"),
            (r"\script\中原北区\天忍教\天忍教室内3\npc\trnpc08\trnpc08.lua", "Tả Hộ pháp Thiên Nhẫn: hệ nhiệm vụ mới (newtask/master/xiepai) + hội thoại 150 skill (G_TASK/DailogClass/GetLastDiagNpc/GetLocalDate) chưa cài"),
            (r"\script\中原北区\天忍教\天忍教室内3\npc\trnpc09\trnpc09.lua", "Giáo chủ Thiên Nhẫn: hệ sự kiện lớn (LunarYear2011/teachersday06/lv120skill/daiyitoushi/MUA2) + GetLastFactionNumber/GetTong/Describe/Add120SkillExp chưa cài"),
            (r"\script\西南南区\翠烟门\翠烟门\npc\路人_郦秋水.lua", "Lệ Thu Thủy: hệ nhiệm vụ mới (newtask/master/zhonglitasknpc, nt_getTask/nt_setTask) chưa cài"),
            (r"\script\两湖区\天王帮\寝宫\npc\twnpc10\twnpc10.lua", "Dương Anh (bang chủ Thiên Vương): hệ sự kiện/nhiệm vụ lớn teachersday06/lv120skill/daiyitoushi/g_task/g_dialog/MUA2 + DailogClass/G_TASK/GetLastDiagNpc/GetLocalDate/GetLastFactionNumber/GetTong/GetCamp/GetBit/SetBit/Msg2Faction chưa cài"),
        ];
        const NO_DIALOG_OR_SHOP_EXCEPTIONS: &[(&str, &str)] = &[
            (r"\script\missions\宋金战场pk战\宋兵死亡.lua", "NPC quân Tống kind=3 nhưng bản server1 chỉ có OnDeath(Launcher), không có function main (script xử lý chết, không phải talker)"),
            (r"\script\missions\宋金战场pk战\金兵死亡.lua", "NPC quân Kim kind=3 nhưng bản server1 chỉ có OnDeath(Launcher), không có function main (script xử lý chết, không phải talker)"),
            (r"\script\missions\宋金战场pk战\宋方大将死亡.lua", "Tướng Tống kind=3 nhưng bản server1 chỉ có OnDeath(), không có function main (script xử lý chết, không phải talker)"),
            (r"\script\missions\宋金战场pk战\金方大将死亡.lua", "Tướng Kim kind=3 nhưng bản server1 chỉ có OnDeath(), không có function main (script xử lý chết, không phải talker)"),
            (r"\script\两湖区\衡山派\衡山大厅\npc\衡山派_张琳心对话.lua", "bản server1 69 byte chỉ có function main(sel) rỗng, không thoại"),
            (r"\script\两湖区\衡山派\独孤剑卧室\npc\衡山派_独孤雯对话.lua", "bản server1 69 byte chỉ có function main(sel) rỗng, không thoại"),
            (r"\script\两湖区\衡山派\衡山大厅\npc\衡山派_独孤剑对话.lua", "repo là stub main rỗng; bản server1 8.5KB là world quest 武林向背 dùng DailogClass/G_ACTIVITY/GetLastDiagNpc/GetNpcName/NpcName2Replace + activitysys/npcdailog, dailogsys/g_dialog, lib/awardtemplet, task/lv120skill/head chưa cài, chờ lát riêng"),
            (r"\script\两湖区\天王帮\青螺岛山洞\npc\twenemy06_2\twenemy06_2.lua", "NPC quái kind=3 nhưng bản server1 chỉ có OnDeath(), không có function main"),
            (r"\script\中原南区\襄阳\襄阳城衙门秘道\npc\wdenemy06\wdenemy06.lua", "NPC quái kind=3 nhưng bản server1 chỉ có OnDeath(), không có function main"),
        ];
        const EMPTY_SHOPS: &[(i32, &str)] = &[
            (97, "thiệp chúc: code chết trong BuyChristmasCard của 2 tạp hoá, không option nào của main dẫn tới; goods ngoài catalog trang bị"),
        ];
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let templates = NpcTemplateTable::load(&root);
        let mut maps = Vec::new();
        let mut worlds = HashMap::new();
        for slot in crate::world::load_worlds(&root) {
            let Some(map) = crate::region::load_map(&root, &slot) else { continue };
            worlds.insert(slot.id, (map.spawn_x, map.spawn_y));
            maps.push(map);
        }
        let mut talker_worlds = std::collections::BTreeSet::new();
        let mut scripts: BTreeMap<String, (String, i32)> = BTreeMap::new();
        for map in &maps {
            let npcs = crate::combat::build_npcs(&root, std::slice::from_ref(map), &templates);
            for npc in npcs.iter().filter(|n| n.kind == 3 && !n.script.is_empty()) {
                talker_worlds.insert(map.id);
                let key = npc.script.replace('/', "\\").to_ascii_lowercase();
                scripts.entry(key).or_insert_with(|| (npc.script.clone(), map.id));
            }
        }
        assert_eq!(talker_worlds.len(), 39, "loaded worlds with kind=3 talker NPCs");
        assert_eq!(scripts.len(), 517, "distinct talker scripts across all loaded worlds");
        for (path, reason) in NOT_YET_PORTED {
            let key = path.replace('/', "\\").to_ascii_lowercase();
            assert!(scripts.remove(&key).is_some(), "{path} ({reason}) is no longer referenced; drop it from the list");
            assert!(root.read(*path).is_err(), "{path} ({reason}) now exists; drop it from the list");
        }
        assert_eq!(scripts.len(), 510, "in-scope talker scripts that must run across all loaded worlds");
        let mut no_dialog_scripts = std::collections::BTreeSet::new();
        for (path, reason) in NO_DIALOG_OR_SHOP_EXCEPTIONS {
            let key = path.replace('/', "\\").to_ascii_lowercase();
            assert!(scripts.contains_key(&key), "{path} ({reason}) is no longer referenced; drop it from the list");
            assert!(root.read(*path).is_ok(), "{path} ({reason}) is missing; drop it from the list");
            no_dialog_scripts.insert(key);
        }
        assert_eq!(no_dialog_scripts.len(), 9, "documented non-talking exceptions that must not yield dialog/shop");
        let dialog_scripts: std::collections::BTreeSet<String> = scripts
            .keys()
            .filter(|key| !no_dialog_scripts.contains(*key))
            .cloned()
            .collect();
        assert_eq!(dialog_scripts.len(), 501, "talker scripts expected to produce a dialog or shop");
        let sales = sale_ids_reachable_from(&root, dialog_scripts.iter().map(|key| scripts[key].0.clone()));
        assert!(!sales.is_empty(), "no Sale(<id>) literal found in the in-scope scripts");
        let catalog = ItemCatalog::load(&root);
        for (id, reason) in EMPTY_SHOPS {
            assert!(sales.contains_key(id), "Sale({id}) ({reason}) is no longer called; drop it from the list");
            assert!(catalog.shop_goods(*id).is_empty(), "Sale({id}) ({reason}) has goods now; drop it from the list");
        }
        let empty_shops: Vec<String> = sales
            .iter()
            .filter(|(id, _)| !EMPTY_SHOPS.iter().any(|(known, _)| known == *id))
            .filter(|(id, _)| catalog.shop_goods(**id).is_empty())
            .map(|(id, from)| format!("Sale({id}) has no goods, called from {from:?}"))
            .collect();
        assert!(empty_shops.is_empty(), "{}", empty_shops.join("\n"));
        let mut failures = Vec::new();
        for (key, (script, world)) in &scripts {
            let bytes = match root.read(script) {
                Ok(bytes) => bytes,
                Err(e) => {
                    failures.push(format!("world {world} {script}: {e}"));
                    continue;
                }
            };
            if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) && std::str::from_utf8(&bytes[3..]).is_err() {
                failures.push(format!("world {world} {script}: BOM with a non UTF-8 body"));
            }
            let mut pv = grant_view(&tables, 0, 0);
            pv.world = *world;
            match run_script(&root, &tables, &worlds, script, "main", &mut pv) {
                Ok(out) => {
                    if dialog_scripts.contains(key) && out.dialog.is_none() && out.sale.is_none() {
                        failures.push(format!("world {world} {script}: main produced neither dialog nor shop"));
                    }
                    if no_dialog_scripts.contains(key) && (out.dialog.is_some() || out.sale.is_some()) {
                        failures.push(format!("world {world} {script}: documented no-dialog exception now produces a dialog or shop"));
                    }
                }
                Err(e) => failures.push(format!("world {world} {script}: {e}")),
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    fn says(root: &DataRoot, tables: &PlayerTables, script: &str, pv: &mut ScriptPlayerView) -> String {
        match run_script(root, tables, &HashMap::new(), script, "main", pv).unwrap().dialog {
            Some(LuaDialog::Select { text, .. }) => text,
            other => panic!("expected Say output, got {other:?}"),
        }
    }

    #[test]
    fn get_byte_and_set_byte_follow_the_original_int32_layout() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "bytes",
            &[(
                "script/bytes.lua",
                "function main()\n\
                 local v = 0x04030201\n\
                 local out = {GetByte(v, 1), GetByte(v, 2), GetByte(v, 3), GetByte(v, 4),\n\
                   GetByte(v, 0), GetByte(v, 5), GetByte(-1, 1), GetByte(-1, 4),\n\
                   SetByte(v, 1, 10), SetByte(v, 2, 127), SetByte(v, 3, 0), SetByte(v, 4, 5),\n\
                   SetByte(v, 0, 9), SetByte(v, 5, 9), SetByte(0, 1, 0x1ff), SetByte(0, 4, 255)}\n\
                 Say(table.concat(out, ','), 0)\n\
                 end\n",
            )],
        );
        let mut pv = grant_view(&tables, 0, 0);
        assert_eq!(
            says(&root, &tables, r"\script\bytes.lua", &mut pv),
            "1,2,3,4,0,0,255,-1,67305994,67337985,67109377,84083201,67305985,67305985,255,-16777216"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn get_item_count_reports_task_items_by_id() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "itemcount",
            &[(
                "script/count.lua",
                "function main()\n\
                 local before = GetItemCount(351)\n\
                 AddEventItem(351) AddEventItem(351) AddEventItem(352)\n\
                 local both = GetItemCount(351)\n\
                 DelItem(351)\n\
                 Say(before..','..both..','..GetItemCount(351)..','..GetItemCount(352)..','..GetItemCount(), 0)\n\
                 end\n",
            )],
        );
        let mut pv = grant_view(&tables, 0, 0);
        assert_eq!(says(&root, &tables, r"\script\count.lua", &mut pv), "0,2,1,1,0");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn add_note_is_client_only_and_changes_no_server_state() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "addnote",
            &[(
                "script/note.lua",
                "function main()\nAddNote('ghi chep')\nAddNote(12, 1)\nAddNote()\nend\n",
            )],
        );
        let mut pv = grant_view(&tables, 0, 77);
        let before = format!("{:?}", pv.stats);
        let out = run_script(&root, &tables, &HashMap::new(), r"\script\note.lua", "main", &mut pv).unwrap();
        assert!(out.dialog.is_none() && out.messages.is_empty() && out.warped.is_none());
        assert_eq!(format!("{:?}", pv.stats), before);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn sun_wan_tangmen_entry_branch_sends_hint_and_advances_task() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let script = r"\script\西南北区\成都\成都\路人npc\西南北区-成都府-路人22孙婉对话.lua";
        for task in [10 * 256 + 20, 10 * 256 + 30] {
            let mut pv = grant_view(&tables, 0, 0);
            pv.stats.tasks.insert(2, task);
            let out = run_script(&root, &tables, &HashMap::new(), script, "main", &mut pv).unwrap();
            assert_eq!(pv.stats.tasks.get(&2), Some(&(10 * 256 + 40)), "{task}");
            assert_eq!(out.messages.len(), 1, "{task}: {:?}", out.messages);
            assert!(out.messages[0].contains("Ma Vũ Châm"), "{task}: {}", out.messages[0]);
            let Some(LuaDialog::Talk { pages, .. }) = &out.dialog else {
                panic!("expected Talk dialog for task {task}, got {:?}", out.dialog);
            };
            assert_eq!(pages.len(), 5, "{task}");
            assert!(pages[0].contains("Thật là tức chết"), "{task}: {}", pages[0]);
        }
        let mut pv = grant_view(&tables, 0, 0);
        let out = run_script(&root, &tables, &HashMap::new(), script, "main", &mut pv).unwrap();
        assert!(out.messages.is_empty(), "{:?}", out.messages);
        let Some(LuaDialog::Talk { pages, .. }) = &out.dialog else {
            panic!("expected default Talk dialog, got {:?}", out.dialog);
        };
        assert_eq!(pages.len(), 1);
        assert!(pages[0].contains("Lạc Phách Tử Đệ"), "{}", pages[0]);
        assert_eq!(pv.stats.tasks.get(&2).copied().unwrap_or(0), 0);
    }

    #[test]
    fn tangmen_help_main_offers_no_dead_skill_help_option() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let script = r"\script\西南北区\唐门\唐门\npc\唐门帮助npc.lua";
        for task in [70 * 256, 20 * 256] {
            let mut pv = grant_view(&tables, 0, 0);
            pv.stats.tasks.insert(2, task);
            let out = run_script(&root, &tables, &HashMap::new(), script, "main", &mut pv).unwrap();
            let Some(LuaDialog::Select { options, .. }) = &out.dialog else {
                panic!("expected Say dialog for task {task}, got {:?}", out.dialog);
            };
            let callbacks: Vec<&str> = options.iter().map(|(_, cb)| cb.as_str()).collect();
            assert_eq!(callbacks, ["org", "member", "config", "task3", "map_help"], "{task}");
            assert!(!callbacks.contains(&"skill_help"), "{task}");
        }
        let mut pv = grant_view(&tables, 0, 0);
        pv.stats.tasks.insert(2, 20 * 256);
        let out = run_script(&root, &tables, &HashMap::new(), script, "org", &mut pv).unwrap();
        let Some(LuaDialog::Select { options, .. }) = &out.dialog else {
            panic!("expected Say dialog from org, got {:?}", out.dialog);
        };
        assert_eq!(options.len(), 4);
    }

    #[test]
    fn relative_include_prefers_the_running_script_directory_and_falls_back_to_the_data_root() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "relinclude",
            &[
                (
                    "script/town/npc/main.lua",
                    "Include('child.lua')\nInclude('\\\\script\\\\town\\\\shared.lua')\nInclude('rootonly.lua')\n\
                     function main()\nSay(child_text()..nested_text()..shared_text()..root_text(), 0)\nend\n",
                ),
                ("script/town/npc/child.lua", "Include('nested.lua')\nfunction child_text() return 'child,' end\n"),
                ("script/town/npc/nested.lua", "function nested_text() return 'nested,' end\n"),
                ("script/town/shared.lua", "function shared_text() return 'shared' end\n"),
                ("child.lua", "function child_text() return 'root,' end\n"),
                ("rootonly.lua", "function root_text() return ',rootonly' end\n"),
            ],
        );
        let mut pv = grant_view(&tables, 0, 0);
        assert_eq!(says(&root, &tables, r"\script\town\npc\main.lua", &mut pv), "child,nested,shared,rootonly");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn obj4_loaded_world_obj_scripts_all_exist_and_run_main() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let templates = crate::objects::ObjTemplateTable::load(&root);
        let slots = crate::world::load_worlds(&root);
        let mut instances = 0usize;
        let mut scripts = std::collections::BTreeSet::new();
        let mut worlds = HashMap::new();
        for slot in &slots {
            let Some(map) = crate::region::load_map(&root, slot) else { continue };
            if matches!(slot.state, crate::world::WorldState::Loaded { .. }) {
                worlds.insert(slot.id, (map.spawn_x, map.spawn_y));
            }
            for obj in &map.objs {
                let Some(template) = templates.get(obj.template) else { continue };
                if !matches!(template.kind, crate::objects::ObjKind::Box | crate::objects::ObjKind::Prop) {
                    continue;
                }
                instances += 1;
                if !obj.script.is_empty() {
                    scripts.insert(obj.script.clone());
                }
            }
        }
        assert_eq!(instances, 286, "all loaded Box/Prop instances");
        assert_eq!(scripts.len(), 174, "distinct Box/Prop scripts in loaded maps");
        for script in &scripts {
            let bytes = root.read(script).unwrap_or_else(|e| panic!("{script}: {e}"));
            if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
                assert!(std::str::from_utf8(&bytes[3..]).is_ok(), "{script}: UTF-8 body expected");
            }
            let mut pv = grant_view(&tables, 0, 0);
            let out = run_script(&root, &tables, &worlds, script, "main", &mut pv);
            assert!(out.is_ok(), "{script}: {out:?}");
        }
    }

    #[test]
    fn set_rev_pos_one_arg_uses_current_world_and_two_args_keep_world_idx() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let worlds = HashMap::new();
        let mut legacy = ScriptPlayerView {
            name: String::new(),
            world: 53,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&tables),
            now: 0,
        };
        run_script(
            &real,
            &tables,
            &worlds,
            r"\script\中原南区\襄阳\襄阳\obj\襄阳-储物箱1.lua",
            "main",
            &mut legacy,
        )
        .unwrap();
        assert_eq!(legacy.stats.rev_pos, (53, 29), "real one-arg script uses the current world");

        let (dir, root) = temp_script_root(
            "revpos",
            &[(
                "script/revpos.lua",
                "function one() SetRevPos(29) end\n\
                 function two() SetRevPos(25, 15) end\n\
                 function none() SetRevPos() end\n\
                 function text() SetRevPos('29') end\n\
                 function nil_arg() SetRevPos(nil) end\n\
                 function table_arg() SetRevPos({}) end\n\
                 function extra() SetRevPos(25, 15, 99) end\n",
            )],
        );
        let script = r"\script\revpos.lua";
        let mut pv = ScriptPlayerView {
            name: String::new(),
            world: 53,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&tables),
            now: 0,
        };
        pv.stats.rev_pos = (7, 8);
        run_script(&root, &tables, &worlds, script, "one", &mut pv).unwrap();
        assert_eq!(pv.stats.rev_pos, (53, 29));
        pv.world = 25;
        run_script(&root, &tables, &worlds, script, "one", &mut pv).unwrap();
        assert_eq!(pv.stats.rev_pos, (25, 29), "one arg uses the current world");
        pv.world = 53;
        pv.stats.rev_pos = (7, 8);
        run_script(&root, &tables, &worlds, script, "two", &mut pv).unwrap();
        assert_eq!(pv.stats.rev_pos, (25, 15));
        for func in ["none", "text", "nil_arg", "table_arg"] {
            pv.stats.rev_pos = (7, 8);
            run_script(&root, &tables, &worlds, script, func, &mut pv).unwrap();
            assert_eq!(pv.stats.rev_pos, (7, 8), "{func} must leave rev_pos unchanged");
        }
        pv.stats.rev_pos = (7, 8);
        run_script(&root, &tables, &worlds, script, "extra", &mut pv).unwrap();
        assert_eq!(pv.stats.rev_pos, (25, 15), ">=2 args uses the first two args like C++");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn one_arg_set_rev_pos_respawns_at_real_revive_point_after_death() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let revive_txt = root.read_text(r"\settings\RevivePos.ini").expect("RevivePos.ini");
        crate::combat::register_revive_points(crate::combat::parse_revive_points(&revive_txt));

        let loaded = HashMap::from([(9001, (2000, 2000)), (53, (50432, 100864))]);
        let mut pv = ScriptPlayerView {
            name: "R".into(),
            world: 53,
            x: 50432,
            y: 100864,
            stats: CharacterStats::new_wood(&tables),
            now: 0,
        };
        run_script(
            &root,
            &tables,
            &loaded,
            r"\script\两湖区\巴陵县\Obj\巴陵县-储物箱1.lua",
            "main",
            &mut pv,
        )
        .unwrap();
        assert_eq!(pv.stats.rev_pos, (53, 19));

        let mut stats = pv.stats;
        stats.fight_state = 1;
        stats.life = 1;
        let role = crate::listen::Role {
            name: "R".into(),
            world: 9001,
            x: 2000,
            y: 2000,
            stats,
            stat_dirty: false,
            last_combat_tick: 0,
            last_trap_id: 0,
            dialog: None,
            active_sale: None,
            active_box: false,
            box_pos: None,
            pending_events: Vec::new(),
            pending_msgs: Vec::new(),
            pending_warp: None,
            character_id: 1,
            account_id: 1,
            save_pending: false,
            poison: None,
        };
        let mut accounts = HashMap::new();
        accounts.insert(
            "acct".to_string(),
            crate::listen::Account {
                account_id: 1,
                role: Some(role),
                pending_close: None,
            },
        );
        let mut npcs = vec![crate::combat::NpcInstance {
            id: 1,
            world: 9001,
            template: 0,
            name: "wolf".into(),
            script: String::new(),
            kind: 0,
            level: 1,
            cur_frame: 0,
            spawn_x: 2000,
            spawn_y: 2000,
            x: 2000,
            y: 2040,
            hp: 100,
            hp_max: 100,
            exp: 0,
            ar: 100_000,
            def: 0,
            min_dmg: 5000,
            max_dmg: 5000,
            walk_speed: 4,
            revive_ticks: 360,
            has_drops: false,
            state: crate::combat::NpcState::Stand,
            aggro: Some("acct".into()),
            next_attack_tick: 0,
            patrol_target: None,
            next_patrol_tick: 100_000,
            resist: Default::default(),
            poison: None,
            cast_ai: None,
        }];
        let mut obstacles: HashMap<(i32, i32, i32), jx_data::Obstacles> = HashMap::new();
        for (world, x, y) in [(9001, 2000, 2000), (9001, 2000, 2040), (53, 52032, 101696)] {
            let ((rx, ry), _) = jx_data::locate(x, y);
            obstacles
                .entry((world, rx, ry))
                .or_insert_with(|| Box::new([0u8; 16 * 32]));
        }
        let safe: HashMap<i32, HashSet<(i32, i32)>> = HashMap::new();
        let mut fallen = None;
        for now in 1..=400u64 {
            crate::combat::tick_npcs(now, &mut accounts, &mut npcs, &obstacles, &loaded, &safe, &tables);
            let died = accounts
                .get("acct")
                .and_then(|a| a.role.as_ref())
                .is_some_and(|r| r.pending_warp.is_some());
            if died {
                fallen = accounts.remove("acct").and_then(|a| a.role);
                break;
            }
        }
        let role = fallen.expect("npc never killed the role");
        assert_eq!(role.stats.rev_pos, (53, 19));
        assert_eq!(role.pending_warp, Some((53, 52032, 101696)));
        assert_eq!((role.world, role.x, role.y), (53, 52032, 101696));
        assert_eq!(role.stats.fight_state, 0);
        assert_eq!(role.stats.life, role.stats.life_max);
        assert!(role.save_pending);
    }

    #[test]
    fn new_faction_kunlun_chest_rev_pos_respawns_at_ported_revive_point() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let revive_txt = root.read_text(r"\settings\RevivePos.ini").expect("RevivePos.ini");
        crate::combat::register_revive_points(crate::combat::parse_revive_points(&revive_txt));
        assert_eq!(crate::combat::revive_point((131, 57)), Some((50624, 101600)));

        let loaded = HashMap::from([(9001, (2000, 2000)), (131, (50624, 101600))]);
        let mut pv = ScriptPlayerView {
            name: "K".into(),
            world: 131,
            x: 50624,
            y: 101600,
            stats: CharacterStats::new_wood(&tables),
            now: 0,
        };
        pv.stats.faction = "昆仑派".into();
        run_script(
            &root,
            &tables,
            &loaded,
            r"\script\西北北区\昆仑派\昆仑派\obj\昆仑派储物箱1.lua",
            "main",
            &mut pv,
        )
        .unwrap();
        assert_eq!(pv.stats.rev_pos, (131, 57));

        let mut stats = pv.stats;
        stats.fight_state = 1;
        stats.life = 1;
        let role = crate::listen::Role {
            name: "K".into(),
            world: 9001,
            x: 2000,
            y: 2000,
            stats,
            stat_dirty: false,
            last_combat_tick: 0,
            last_trap_id: 0,
            dialog: None,
            active_sale: None,
            active_box: false,
            box_pos: None,
            pending_events: Vec::new(),
            pending_msgs: Vec::new(),
            pending_warp: None,
            character_id: 1,
            account_id: 1,
            save_pending: false,
            poison: None,
        };
        let mut accounts = HashMap::new();
        accounts.insert(
            "acct".to_string(),
            crate::listen::Account {
                account_id: 1,
                role: Some(role),
                pending_close: None,
            },
        );
        let mut npcs = vec![crate::combat::NpcInstance {
            id: 1,
            world: 9001,
            template: 0,
            name: "wolf".into(),
            script: String::new(),
            kind: 0,
            level: 1,
            cur_frame: 0,
            spawn_x: 2000,
            spawn_y: 2000,
            x: 2000,
            y: 2040,
            hp: 100,
            hp_max: 100,
            exp: 0,
            ar: 100_000,
            def: 0,
            min_dmg: 5000,
            max_dmg: 5000,
            walk_speed: 4,
            revive_ticks: 360,
            has_drops: false,
            state: crate::combat::NpcState::Stand,
            aggro: Some("acct".into()),
            next_attack_tick: 0,
            patrol_target: None,
            next_patrol_tick: 100_000,
            resist: Default::default(),
            poison: None,
            cast_ai: None,
        }];
        let mut obstacles: HashMap<(i32, i32, i32), jx_data::Obstacles> = HashMap::new();
        for (world, x, y) in [(9001, 2000, 2000), (9001, 2000, 2040), (131, 50624, 101600)] {
            let ((rx, ry), _) = jx_data::locate(x, y);
            obstacles
                .entry((world, rx, ry))
                .or_insert_with(|| Box::new([0u8; 16 * 32]));
        }
        let safe: HashMap<i32, HashSet<(i32, i32)>> = HashMap::new();
        let mut fallen = None;
        for now in 1..=400u64 {
            crate::combat::tick_npcs(now, &mut accounts, &mut npcs, &obstacles, &loaded, &safe, &tables);
            let died = accounts
                .get("acct")
                .and_then(|a| a.role.as_ref())
                .is_some_and(|r| r.pending_warp.is_some());
            if died {
                fallen = accounts.remove("acct").and_then(|a| a.role);
                break;
            }
        }
        let role = fallen.expect("npc never killed the role");
        assert_eq!(role.stats.rev_pos, (131, 57));
        assert_eq!(role.pending_warp, Some((131, 50624, 101600)));
        assert_eq!((role.world, role.x, role.y), (131, 50624, 101600));
        assert_eq!(role.stats.fight_state, 0);
        assert_eq!(role.stats.life, role.stats.life_max);
        assert!(role.save_pending);
    }


    fn songjin_fixture(tag: &str, script_names: &[&str]) -> Option<(std::path::PathBuf, DataRoot, PlayerTables, ItemCatalog)> {
        let real = server_data()?;
        let tables = PlayerTables::load(&real);
        let catalog = ItemCatalog::load(&real);
        let dir = std::env::temp_dir().join(format!("jx-songjin2-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mission_dir = dir.join("script").join("missions").join("宋金战场pk战");
        std::fs::create_dir_all(&mission_dir).expect("mkdir");
        std::fs::write(
            dir.join("宋金战场头文件.lua"),
            real.read("宋金战场头文件.lua").expect("real header"),
        )
        .expect("copy header");
        for name in script_names {
            let vpath = format!("\\script\\missions\\宋金战场pk战\\{name}");
            let bytes = real.read(&vpath).expect("real script");
            std::fs::write(mission_dir.join(name), bytes).expect("copy script");
        }
        let root = DataRoot::open(&dir).expect("temp root");
        Some((dir, root, tables, catalog))
    }

    #[test]
    fn restore_life_mana_stamina_and_get_repute_follow_original_state() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "restore-getrepute",
            &[(
                "script/r.lua",
                "function main()\n\
                 local r = GetRepute()\n\
                 RestoreLife() RestoreMana() RestoreStamina()\n\
                 Say(r..','..GetLevel(), 0)\n\
                 end\n",
            )],
        );
        let mut pv = grant_view(&tables, 0, 0);
        pv.stats.life = 3;
        pv.stats.mana = 4;
        pv.stats.stamina = 5;
        pv.stats.repute = 123;
        assert_eq!(says(&root, &tables, r"\script\r.lua", &mut pv), "123,1");
        assert_eq!((pv.stats.life, pv.stats.mana, pv.stats.stamina), (pv.stats.life_max, pv.stats.mana_max, pv.stats.stamina_max));
        assert_eq!(pv.stats.repute, 123, "GetRepute must not change reputation");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn add_lead_exp_add_repute_and_global_count_news_apply_to_caller_and_target() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "songjin2-rewards",
            &[(
                "script/r.lua",
                "function inc() AddLeadExp(500); AddRepute(3) end\n\
                 function enemy() PlayerIndex = 2; AddLeadExp(5000); AddRepute(15) end\n\
                 function news() AddGlobalCountNews('server news', 3) end\n\
                 function newsOne() AddGlobalCountNews('ignored') end\n",
            )],
        );
        let script = r"\script\r.lua";
        let mut missions = MissionState::default();
        assert_eq!(missions.bind_player("acc-a", 11, "Alpha"), 1);
        assert_eq!(missions.bind_player("acc-b", 22, "Beta"), 2);
        let mut a = mgr_view(&tables, "Alpha");
        assert_eq!((a.stats.lead_exp, a.stats.lead_level, a.stats.repute), (0, 1, 0));
        mgr_run(&root, &tables, &mut missions, &mut a, script, "inc", None);
        assert_eq!(a.stats.lead_exp, 500, "AddLeadExp adds leader experience");
        assert_eq!(a.stats.lead_level, 2, "level follows level_lead_exp.txt");
        assert_eq!(a.stats.repute, 3, "AddRepute adds reputation");
        mgr_run(&root, &tables, &mut missions, &mut a, script, "enemy", None);
        assert_eq!(
            missions.take_target_writes(),
            vec![
                mgr3_write(TargetOp::LeadExp(5000)),
                mgr3_write(TargetOp::Repute(15)),
            ],
            "target writes carry leader exp and repute to PlayerIndex"
        );
        let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "news", None);
        assert_eq!(out.global_news, vec!["server news"]);
        let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "newsOne", None);
        assert!(out.global_news.is_empty(), "one-arg AddGlobalCountNews is a no-op like C++");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn msg2ms_group_targets_only_that_group_and_captures_recipients_before_close() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "songjin2-msg",
            &[(
                "script/g.lua",
                "function send() Msg2MSGroup(1, 'to-jin', 2) end\n\
                 function bad() Msg2MSGroup(1, 'x', -1) end\n\
                 function empty() Msg2MSGroup(1, '', 2) end\n\
                 function noMission() Msg2MSGroup(9, 'x', 2) end\n",
            )],
        );
        let script = r"\script\g.lua";
        let mut missions = MissionState::default();
        assert_eq!(missions.bind_player("acc-a", 11, "Alpha"), 1);
        assert_eq!(missions.bind_player("acc-b", 22, "Beta"), 2);
        missions.set_value(53, 1, 1, 2);
        missions.add_online_player(53, 1, 1, 1);
        missions.add_online_player(53, 1, 2, 2);
        let mut a = mgr_view(&tables, "Alpha");
        let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "send", None);
        assert_eq!(out.mission_group_messages.len(), 1);
        assert_eq!(
            (out.mission_group_messages[0].0, out.mission_group_messages[0].1),
            (53, 1)
        );
        assert_eq!(out.mission_group_messages[0].2, 2);
        assert_eq!(out.mission_group_messages[0].3, "to-jin");
        assert_eq!(out.mission_group_targets, vec![vec![2]], "only group 2 receives it");
        for func in ["bad", "empty", "noMission"] {
            let out = mgr_run(&root, &tables, &mut missions, &mut a, script, func, None);
            assert!(out.mission_group_messages.is_empty(), "{func} is a no-op");
            assert!(out.mission_group_targets.is_empty());
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn real_songjin_soldier_death_scripts_count_mission_npc_deaths_and_show_king() {
        let Some((dir, root, tables, _catalog)) =
            songjin_fixture("soldier", &["宋兵死亡.lua", "金兵死亡.lua"])
        else {
            return;
        };
        let worlds = HashMap::from([(44, (0, 0))]);
        let run_death = |missions: &mut MissionState,
                         pv: &mut ScriptPlayerView,
                         script: &str,
                         mission_id: i32| {
            run_script_with_env(
                &root,
                &tables,
                &worlds,
                script,
                "OnDeath",
                None,
                pv,
                None,
                ScriptWorldEnv {
                    missions,
                    mission_id,
                    npc_templates: None,
                    next_npc_id: None,
                },
            )
            .unwrap_or_else(|e| panic!("{script}: {e}"))
        };
        let mut missions = MissionState::default();
        assert_eq!(missions.bind_player("acc-a", 11, "Hero"), 1);
        missions.set_value(44, 1, 1, 2);
        missions.set_value(44, 1, 8, 99);
        missions.set_value(44, 1, 9, 99);
        missions.set_value(44, 1, 4, 50);
        missions.set_value(44, 1, 3, 50);
        missions.add_online_player(44, 1, 1, 1);
        let mut pv = mgr_view(&tables, "Hero");
        pv.world = 44;

        run_death(&mut missions, &mut pv, r"\script\missions\宋金战场pk战\宋兵死亡.lua", 1);
        assert_eq!(missions.get_value(44, 1, 8), 100, "Song soldier death counts MS_S_NPCDEATH");
        assert_eq!(missions.get_value(44, 1, 9), 99, "other side untouched");
        assert_eq!(pv.stats.tasks.get(&233), Some(&1), "SJKILLNPC increments");
        assert_eq!(missions.get_value(44, 1, 11), 1, "CheckShowKing(1) marks Song king ready");
        assert_eq!(missions.get_value(44, 1, 12), 0);
        run_death(&mut missions, &mut pv, r"\script\missions\宋金战场pk战\金兵死亡.lua", 1);
        assert_eq!(missions.get_value(44, 1, 9), 100, "Jin soldier death counts MS_J_NPCDEATH");
        assert_eq!(pv.stats.tasks.get(&233), Some(&2));
        assert_eq!(missions.get_value(44, 1, 12), 1, "CheckShowKing(2) marks Jin king ready");

        // A death script outside the fight (State != 2) must not count.
        missions.set_value(44, 1, 1, 1);
        run_death(&mut missions, &mut pv, r"\script\missions\宋金战场pk战\宋兵死亡.lua", 1);
        assert_eq!(missions.get_value(44, 1, 8), 100);
        assert_eq!(pv.stats.tasks.get(&233), Some(&2));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn real_songjin_general_death_winbonus_closes_mission_and_rewards_only_winners() {
        let Some((dir, root, tables, catalog)) = songjin_fixture(
            "winbonus",
            &["宋金战场pk大战.lua", "宋方大将死亡.lua", "金方大将死亡.lua"],
        ) else {
            return;
        };
        let worlds = HashMap::from([(44, (0, 0))]);
        for (tag, death_script, win_group) in [
            ("song-general", r"\script\missions\宋金战场pk战\宋方大将死亡.lua", 2),
            ("jin-general", r"\script\missions\宋金战场pk战\金方大将死亡.lua", 1),
        ] {
            let (caller_name, loser_name, loser_group) = if win_group == 2 {
                ("JinHero", "SongLoser", 1)
            } else {
                ("SongHero", "JinLoser", 2)
            };
            let mut missions = MissionState::default();
            assert_eq!(missions.bind_player("acc-c", 11, caller_name), 1);
            assert_eq!(missions.bind_player("acc-o", 22, loser_name), 2);
            missions.set_value(44, 1, 1, 2);
            missions.set_value(44, 1, 5, 1);
            missions.set_value(44, 1, 6, 1);
            missions.add_online_player(44, 1, 1, win_group);
            missions.add_online_player(44, 1, 2, loser_group);
            missions.set_target_views(HashMap::from([(
                2,
                TargetView {
                    world: 44,
                    camp: loser_group,
                    cur_camp: loser_group,
                    sex: 0,
                    tasks: HashMap::new(),
                },
            )]));
            let mut pv = mgr_view(&tables, caller_name);
            pv.world = 44;
            pv.stats.cash = 0;
            pv.stats.lead_exp = 0;
            pv.stats.lead_level = 1;
            pv.stats.repute = 0;
            pv.stats.tasks.insert(233, 7);
            pv.stats.tasks.insert(234, 0);
            let next_uid = AtomicU32::new(1000);
            let result = run_script_with_env(
                &root,
                &tables,
                &worlds,
                death_script,
                "OnDeath",
                None,
                &mut pv,
                Some(ItemGrantEnv {
                    catalog: &catalog,
                    next_uid: &next_uid,
                }),
                ScriptWorldEnv {
                    missions: &mut missions,
                    mission_id: 1,
                    npc_templates: None,
                    next_npc_id: None,
                },
            );
            let out = result.unwrap_or_else(|e| panic!("{tag}: {e}"));
            assert!(!missions.contains_mission(44, 1), "{tag}: CloseMission removes mission 1");
            assert_eq!(pv.stats.cash, 8400, "{tag}: winner gets (1+1)*3000*0.9 + 3000");
            assert_eq!(pv.stats.lead_exp, 500, "{tag}: WinBonus AddLeadExp(500)");
            assert_eq!(pv.stats.lead_level, 2, "{tag}: leader level from real table");
            assert_eq!(pv.stats.repute, 33, "{tag}: AddRepute(3) + top NPC killer 30");
            assert_eq!(pv.stats.bag.len(), 1, "{tag}: top NPC killer armor");
            assert_eq!(pv.stats.bag[0].detail, 2);
            assert!(pv.stats.bag[0].level == 8 || pv.stats.bag[0].level == 9);
            assert_eq!(out.mission_messages.len(), 1, "{tag}: Msg2MSAll");
            assert_eq!(out.mission_group_messages.len(), 1, "{tag}: Msg2MSGroup");
            assert_eq!(out.mission_group_messages[0].2, win_group, "{tag}");
            assert_eq!(out.mission_group_targets[0], vec![1], "{tag}: only winning group");
            assert_eq!(out.global_news.len(), 1, "{tag}: AddGlobalCountNews after CloseMission");
            assert!(out.global_news[0].contains(caller_name), "{tag}: {}", out.global_news[0]);
            let reward_ops_for_loser = missions
                .take_target_writes()
                .into_iter()
                .filter(|w| w.account == "acc-o")
                .filter(|w| {
                    matches!(
                        w.op,
                        TargetOp::EarnCash(_)
                            | TargetOp::LeadExp(_)
                            | TargetOp::Repute(_)
                            | TargetOp::AddItem(_)
                    )
                })
                .count();
            assert_eq!(reward_ops_for_loser, 0, "{tag}: loser gets no WinBonus reward");
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn real_songjin_winbonus_armor_receives_two_magic_lines_from_p4_and_6_6_args() {
        let Some((dir, root, tables, catalog)) = songjin_fixture(
            "winbonus-args",
            &["宋金战场pk大战.lua", "宋方大将死亡.lua", "金方大将死亡.lua"],
        ) else {
            return;
        };
        let worlds = HashMap::from([(44, (0, 0))]);
        let mut missions = MissionState::default();
        assert_eq!(missions.bind_player("acc-c", 11, "JinHero"), 1);
        assert_eq!(missions.bind_player("acc-o", 22, "SongLoser"), 2);
        missions.set_value(44, 1, 1, 2);
        missions.set_value(44, 1, 5, 1);
        missions.set_value(44, 1, 6, 1);
        missions.add_online_player(44, 1, 1, 2);
        missions.add_online_player(44, 1, 2, 1);
        missions.set_target_views(HashMap::from([(
            2,
            TargetView {
                world: 44,
                camp: 1,
                cur_camp: 1,
                sex: 0,
                tasks: HashMap::new(),
            },
        )]));
        let mut pv = mgr_view(&tables, "JinHero");
        pv.world = 44;
        pv.stats.cash = 0;
        pv.stats.lead_exp = 0;
        pv.stats.lead_level = 1;
        pv.stats.repute = 0;
        pv.stats.tasks.insert(233, 7);
        pv.stats.tasks.insert(234, 0);
        let next_uid = AtomicU32::new(1000);
        run_script_with_env(
            &root,
            &tables,
            &worlds,
            r"\script\missions\宋金战场pk战\宋方大将死亡.lua",
            "OnDeath",
            None,
            &mut pv,
            Some(ItemGrantEnv {
                catalog: &catalog,
                next_uid: &next_uid,
            }),
            ScriptWorldEnv {
                missions: &mut missions,
                mission_id: 1,
                npc_templates: None,
                next_npc_id: None,
            },
        )
        .expect("WinBonus death script");
        assert_eq!(pv.stats.bag.len(), 1);
        let armor = &pv.stats.bag[0];
        assert_eq!(armor.detail, 2);
        assert!(armor.particular <= 6, "male winner gets a male armor particular 0..6");
        assert!(armor.level == 8 || armor.level == 9);
        assert!(armor.series <= 4);
        assert_eq!(armor.magic.len(), 2, "AddItem(...,p4,6,6,0,0,0,0) gives prefix+postfix");
        assert_eq!(armor.quality, 1);
        assert_ne!(armor.magic[0].attr_id, armor.magic[1].attr_id);
        for (slot, line) in armor.magic.iter().enumerate() {
            assert_add_item_magic(&catalog, line, slot, 2, armor.series, 6);
        }
        let _ = std::fs::remove_dir_all(dir);
    }


    #[test]
    fn sub_world_id_to_idx_uses_worldset_slots_and_missing_is_minus_one() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "subworldidx",
            &[(
                "script/sub.lua",
                "function slots() Msg2Player(SubWorldID2Idx(44)..','..SubWorldID2Idx(20)..','..SubWorldID2Idx(53)) end\n\
                 function missing() Msg2Player(SubWorldID2Idx(9999)) end\n\
                 function noarg() Msg2Player(SubWorldID2Idx()) end\n",
            )],
        );
        assert_eq!(tables.world_slot_by_id.get(&44), Some(&60));
        assert_eq!(tables.world_slot_by_id.get(&20), Some(&0));
        assert_eq!(tables.world_id_by_slot.get(&60), Some(&44));
        let script = r"\script\sub.lua";
        let mut missions = MissionState::default();
        let mut pv = mgr_view(&tables, "Alpha");
        let out = mgr_run(&root, &tables, &mut missions, &mut pv, script, "slots", None);
        assert_eq!(out.messages, vec!["60,0,1"]);
        let out = mgr_run(&root, &tables, &mut missions, &mut pv, script, "missing", None);
        assert_eq!(out.messages, vec!["-1"]);
        let out = mgr_run(&root, &tables, &mut missions, &mut pv, script, "noarg", None);
        assert_eq!(out.messages, vec!["-1"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn global_values_are_one_based_bounded_and_isolated_per_mission_state() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "glbvalues",
            &[(
                "script/g.lua",
                "function write() SetGlbValue(1, 42); SetGlbValue(5000, -7); SetGlbValue(0, 9); SetGlbValue(5001, 9); SetGlbValue(1) end\n\
                 function read() Msg2Player(GetGlbValue(1)..','..GetGlbValue(5000)..','..GetGlbValue(0)..','..GetGlbValue(5001)..','..GetGlbValue()) end\n\
                 function read2() Msg2Player(GetGlbValue(2)) end\n",
            )],
        );
        let script = r"\script\g.lua";
        let mut missions = MissionState::default();
        let mut pv = mgr_view(&tables, "Alpha");
        let out = mgr_run(&root, &tables, &mut missions, &mut pv, script, "read2", None);
        assert_eq!(out.messages, vec!["0"]);
        mgr_run(&root, &tables, &mut missions, &mut pv, script, "write", None);
        assert_eq!(missions.get_global_value(1), 42);
        assert_eq!(missions.get_global_value(5000), -7);
        assert_eq!(missions.get_global_value(0), 0);
        assert_eq!(missions.get_global_value(5001), 0);
        let out = mgr_run(&root, &tables, &mut missions, &mut pv, script, "read", None);
        assert_eq!(out.messages, vec!["42,-7,0,0,0"]);
        let other = MissionState::default();
        assert_eq!(other.get_global_value(1), 0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn mission_player_params_match_km_mission_bounds_and_clear_with_mission() {
        let Some(real) = server_data() else { return };
        let mut tables = PlayerTables::load(&real);
        tables.mission_scripts = Arc::new(HashMap::from([(1, r"\script\mission.lua".to_string())]));
        let (dir, root) = temp_script_root(
            "pmparams",
            &[
                (
                    "script/mission.lua",
                    "function InitMission() end\nfunction EndMission() end\n",
                ),
                (
                    "script/pm.lua",
                    "function write() SetPMParam(1,1,1,42); SetPMParam(1,1,2,99); SetPMParam(1,0,2,8) end\n\
                     function read() Msg2Player(GetPMParam(1,1,1)..','..GetPMParam(1,1,2)..','..GetPMParam(1,0,2)..','..GetPMParam(1,2,1)) end\n\
                     function bad() SetPMParam(1,-1,1,5); SetPMParam(1,1200,1,5); SetPMParam(1,1,3,5); SetPMParam(1,1,1) end\n\
                     function negParam() SetPMParam(1,1,-1,13) end\n\
                     function noMission() SetPMParam(2,1,1,77); Msg2Player(GetPMParam(2,1,1)) end\n\
                     function missing() Msg2Player(GetPMParam(1,1)..','..GetPMParam()) end\n\
                     function open() OpenMission(1) end\n\
                     function close() CloseMission(1) end\n",
                ),
            ],
        );
        let script = r"\script\pm.lua";
        let mut missions = MissionState::default();
        let mut pv = mgr_view(&tables, "Alpha");
        mgr_run(&root, &tables, &mut missions, &mut pv, script, "open", None);
        assert!(missions.contains_mission(53, 1));
        let out = mgr_run(&root, &tables, &mut missions, &mut pv, script, "read", None);
        assert_eq!(out.messages, vec!["0,0,0,0"]);
        let out = mgr_run(&root, &tables, &mut missions, &mut pv, script, "noMission", None);
        assert_eq!(out.messages, vec!["0"]);
        mgr_run(&root, &tables, &mut missions, &mut pv, script, "write", None);
        let out = mgr_run(&root, &tables, &mut missions, &mut pv, script, "read", None);
        assert_eq!(out.messages, vec!["42,99,8,0"]);
        mgr_run(&root, &tables, &mut missions, &mut pv, script, "bad", None);
        let out = mgr_run(&root, &tables, &mut missions, &mut pv, script, "read", None);
        assert_eq!(out.messages, vec!["42,99,8,0"]);
        mgr_run(&root, &tables, &mut missions, &mut pv, script, "negParam", None);
        let out = mgr_run(&root, &tables, &mut missions, &mut pv, script, "read", None);
        assert_eq!(out.messages, vec!["42,13,8,0"]);
        let out = mgr_run(&root, &tables, &mut missions, &mut pv, script, "missing", None);
        assert_eq!(out.messages, vec!["0,0"]);
        let data_index = missions.add_player(53, 1, 101, 1);
        assert_eq!(data_index, 1);
        assert_eq!(missions.get_player_param(53, 1, 1, 1), 0, "AddPlayer initializes params to 0");
        assert_eq!(missions.get_player_param(53, 1, 1, 2), 0);
        assert_eq!(missions.get_player_param(53, 1, 0, 2), 8, "index 0 slot survives adding a player");
        mgr_run(&root, &tables, &mut missions, &mut pv, script, "write", None);
        mgr_run(&root, &tables, &mut missions, &mut pv, script, "close", None);
        assert!(!missions.contains_mission(53, 1));
        assert_eq!(missions.get_player_param(53, 1, 1, 1), 0);
        let out = mgr_run(&root, &tables, &mut missions, &mut pv, script, "read", None);
        assert_eq!(out.messages, vec!["0,0,0,0"]);
        mgr_run(&root, &tables, &mut missions, &mut pv, script, "open", None);
        let out = mgr_run(&root, &tables, &mut missions, &mut pv, script, "read", None);
        assert_eq!(out.messages, vec!["0,0,0,0"], "reopened mission starts clean");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn run_mission_callback_executes_the_mission_scripts_run_hook() {
        let Some(real) = server_data() else { return };
        let mut tables = PlayerTables::load(&real);
        tables.mission_scripts = Arc::new(HashMap::from([(1, r"\script\mission.lua".to_string())]));
        let (dir, root) = temp_script_root(
            "runmission",
            &[
                (
                    "script/mission.lua",
                    "function InitMission() SetMissionV(1, 5) end\nfunction RunMission() SetMissionV(2, 77) end\nfunction EndMission() end\n",
                ),
                (
                    "script/drv.lua",
                    "function run() RunMission(1) end\nfunction open() OpenMission(1) end\nfunction read() Msg2Player(GetMissionV(1)..':'..GetMissionV(2)) end\n",
                ),
            ],
        );
        let script = r"\script\drv.lua";
        let mut missions = MissionState::default();
        let mut pv = mgr_view(&tables, "Alpha");
        mgr_run(&root, &tables, &mut missions, &mut pv, script, "run", None);
        assert!(!missions.contains_mission(53, 1), "RunMission does not create a missing mission");
        mgr_run(&root, &tables, &mut missions, &mut pv, script, "open", None);
        let out = mgr_run(&root, &tables, &mut missions, &mut pv, script, "read", None);
        assert_eq!(out.messages, vec!["5:0"]);
        mgr_run(&root, &tables, &mut missions, &mut pv, script, "run", None);
        let out = mgr_run(&root, &tables, &mut missions, &mut pv, script, "read", None);
        assert_eq!(out.messages, vec!["5:77"]);
        let _ = std::fs::remove_dir_all(dir);
    }


    #[test]
    fn set_death_script_stores_on_player_index_clears_on_empty_and_skips_unknown_targets() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "deathscript",
            &[(
                "script/d.lua",
                r#"function setSelf() SetDeathScript('\\script\\death.lua') end
                   function clearSelf() SetDeathScript('') end
                   function blank() SetDeathScript('   ') end
                   function setOther() PlayerIndex = 2; SetDeathScript('\\script\\other.lua') end
                   function setUnknown() PlayerIndex = 99; SetDeathScript('\\script\\bad.lua') end
                   function setNil() PlayerIndex = nil; SetDeathScript('\\script\\nil.lua') end
                   function missing() SetDeathScript() end
                "#,
            )],
        );
        let script = r"\script\d.lua";
        let mut missions = MissionState::default();
        assert_eq!(missions.bind_player("acc-a", 11, "Alpha"), 1);
        assert_eq!(missions.bind_player("acc-b", 22, "Beta"), 2);
        let mut a = mgr_view(&tables, "Alpha");
        mgr_run(&root, &tables, &mut missions, &mut a, script, "setSelf", None);
        assert_eq!(a.stats.death_script, r"\script\death.lua");
        mgr_run(&root, &tables, &mut missions, &mut a, script, "clearSelf", None);
        assert_eq!(a.stats.death_script, "");
        mgr_run(&root, &tables, &mut missions, &mut a, script, "setSelf", None);
        mgr_run(&root, &tables, &mut missions, &mut a, script, "blank", None);
        assert_eq!(a.stats.death_script, "", "blank string disables like empty in C++ (g_GetScript miss)");
        mgr_run(&root, &tables, &mut missions, &mut a, script, "setSelf", None);
        mgr_run(&root, &tables, &mut missions, &mut a, script, "missing", None);
        assert_eq!(a.stats.death_script, "", "missing arg disables");
        mgr_run(&root, &tables, &mut missions, &mut a, script, "setSelf", None);
        mgr_run(&root, &tables, &mut missions, &mut a, script, "setOther", None);
        assert_eq!(a.stats.death_script, r"\script\death.lua", "caller untouched when PlayerIndex is other");
        assert_eq!(
            missions.take_target_writes(),
            vec![mgr3_write(TargetOp::DeathScript(r"\script\other.lua".into()))],
            "other online role receives the death script"
        );
        mgr_run(&root, &tables, &mut missions, &mut a, script, "setUnknown", None);
        assert_eq!(a.stats.death_script, r"\script\death.lua");
        assert!(missions.take_target_writes().is_empty(), "unknown PlayerIndex is a no-op");
        mgr_run(&root, &tables, &mut missions, &mut a, script, "setNil", None);
        assert_eq!(a.stats.death_script, r"\script\death.lua");
        assert!(missions.take_target_writes().is_empty(), "nil PlayerIndex is a no-op");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn npc_idx_to_pidx_reads_engine_player_npc_owners_and_checks_bounds() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "npc2pidx",
            &[(
                "script/n.lua",
                "function probe(v) Msg2Player(NpcIdx2PIdx(v)) end\n\
                 function none() Msg2Player(NpcIdx2PIdx()) end\n",
            )],
        );
        let script = r"\script\n.lua";
        let mut missions = MissionState::default();
        assert_eq!(missions.bind_player("acc-a", 11, "Alpha"), 1);
        assert_eq!(missions.bind_player("acc-b", 22, "Beta"), 2);
        let mut a = mgr_view(&tables, "Alpha");
        for (arg, label) in [(-1, "negative"), (0, "zero"), (1, "unmapped"), (16383, "max"), (16384, "max+1"), (99_999, "huge")] {
            let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "probe", Some(arg));
            assert_eq!(out.messages, vec!["0"], "{label} maps to 0");
        }
        let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "none", None);
        assert_eq!(out.messages, vec!["0"]);
        missions.set_player_npc_owner(7, 2);
        let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "probe", Some(7));
        assert_eq!(out.messages, vec!["2"], "registered player-backed Npc slot maps to PlayerIndex");
        let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "probe", Some(8));
        assert_eq!(out.messages, vec!["0"]);
        missions.set_player_npc_owner(0, 2);
        missions.set_player_npc_owner(16384, 2);
        missions.set_player_npc_owner(9, -1);
        for arg in [0, 16384, 9] {
            let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "probe", Some(arg));
            assert_eq!(out.messages, vec!["0"], "bad owner registration ignored for {arg}");
        }
        missions.release_player("acc-b");
        let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "probe", Some(7));
        assert_eq!(out.messages, vec!["0"], "released player's Npc slot is no longer a player");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn get_task_and_set_task_follow_player_index_and_emit_target_task_writes() {
        let Some(real) = server_data() else { return };
        let tables = PlayerTables::load(&real);
        let (dir, root) = temp_script_root(
            "task-target",
            &[(
                "script/t.lua",
                "function run()\n\
                   PlayerIndex = 2\n\
                   Msg2Player(GetTask(10)..','..GetTask(11))\n\
                   SetTask(11, GetTask(10) + 2)\n\
                   SetTask(12, 9)\n\
                   Msg2Player(GetTask(12))\n\
                   PlayerIndex = 1\n\
                   Msg2Player(GetTask(10)..','..GetTask(11))\n\
                   SetTask(10, 7)\n\
                 end\n",
            )],
        );
        let script = r"\script\t.lua";
        let mut missions = MissionState::default();
        assert_eq!(missions.bind_player("acc-a", 11, "Alpha"), 1);
        assert_eq!(missions.bind_player("acc-b", 22, "Beta"), 2);
        missions.set_target_views(HashMap::from([(
            2,
            TargetView {
                world: 53,
                camp: 4,
                cur_camp: 4,
                sex: 0,
                tasks: HashMap::from([(10, 5), (250, 2)]),
            },
        )]));
        let mut a = mgr_view(&tables, "Alpha");
        a.stats.tasks.insert(10, 1);
        a.stats.tasks.insert(11, 2);
        let out = mgr_run(&root, &tables, &mut missions, &mut a, script, "run", None);
        assert_eq!(out.messages, vec!["5,0", "9", "1,2"]);
        assert_eq!(a.stats.tasks.get(&10), Some(&7), "caller SetTask after restoring PlayerIndex");
        assert_eq!(a.stats.tasks.get(&11), Some(&2), "other target SetTask did not touch caller");
        assert_eq!(
            missions.take_target_writes(),
            vec![
                mgr3_write(TargetOp::Task(11, 7)),
                mgr3_write(TargetOp::Task(12, 9)),
            ]
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn real_songjin_player_death_scripts_count_both_camps_and_killer_branch() {
        let Some((dir, root, tables, _catalog)) =
            songjin_fixture("playerdeath", &["主角死亡.lua", "主角死亡1.lua"])
        else {
            return;
        };
        let worlds = HashMap::from([(44, (0, 0)), (53, (0, 0))]);
        let run_death = |missions: &mut MissionState,
                         pv: &mut ScriptPlayerView,
                         script: &str,
                         launcher: Option<i32>| {
            run_script_with_env(
                &root,
                &tables,
                &worlds,
                script,
                "OnDeath",
                launcher,
                pv,
                None,
                ScriptWorldEnv {
                    missions,
                    mission_id: 1,
                    npc_templates: None,
                    next_npc_id: None,
                },
            )
            .unwrap_or_else(|e| panic!("{script}: {e}"))
        };

        let mut missions = MissionState::default();
        assert_eq!(missions.bind_player("acc-dead", 11, "SongDead"), 1);
        assert_eq!(missions.bind_player("acc-killer", 22, "JinKiller"), 2);
        missions.set_value(44, 1, 1, 2);
        missions.set_value(44, 1, 8, 100);
        missions.set_value(44, 1, 4, 49);
        missions.add_online_player(44, 1, 1, 1);
        missions.add_online_player(44, 1, 2, 2);
        missions.set_target_views(HashMap::from([(
            2,
            TargetView {
                world: 44,
                camp: 2,
                cur_camp: 2,
                sex: 0,
                tasks: HashMap::from([(234, 1), (250, 2)]),
            },
        )]));
        missions.set_player_npc_owner(700, 2);
        let mut pv = mgr_view(&tables, "SongDead");
        pv.world = 44;
        pv.stats.tasks.insert(251, 0);
        let out = run_death(&mut missions, &mut pv, r"\script\missions\宋金战场pk战\主角死亡.lua", Some(700));
        assert_eq!(missions.get_value(44, 1, 4), 50, "Song death count increments");
        assert_eq!(missions.get_value(44, 1, 11), 1, "CheckShowKing(1) at 50 player deaths + 100 npc deaths");
        assert_eq!(pv.stats.tasks.get(&251), Some(&1), "dead Song player MS_TOTALKO increments");
        assert_eq!(missions.get_player_param(44, 1, 2, 1), 1, "killer data index param1 increments");
        assert_eq!(missions.get_player_param(44, 1, 0, 1), 0, "no slot 0 when killer player resolved");
        assert_eq!(
            missions.take_target_writes(),
            vec![
                TargetWrite {
                    account: "acc-killer".into(),
                    character_id: 22,
                    op: TargetOp::Task(234, 2),
                },
                TargetWrite {
                    account: "acc-killer".into(),
                    character_id: 22,
                    op: TargetOp::Task(250, 3),
                },
            ],
            "killer SJKILLPK/MS_TOTALPK updated through PlayerIndex"
        );
        assert_eq!(out.mission_messages.len(), 1);
        assert_eq!(out.mission_messages[0].2, "<#>Quân Kim JinKiller<#>Đánh trọng thương quân Tống SongDead<#>, tổng PK là 2");
        assert_eq!(out.mission_message_targets, vec![vec![1, 2]]);

        missions.set_value(44, 1, 1, 1);
        let before = pv.stats.tasks.get(&251).copied();
        let out = run_death(&mut missions, &mut pv, r"\script\missions\宋金战场pk战\主角死亡.lua", Some(700));
        assert_eq!(missions.get_value(44, 1, 4), 50, "State ~= 2 returns without counting");
        assert_eq!(pv.stats.tasks.get(&251).copied(), before);
        assert!(out.mission_messages.is_empty());
        assert!(missions.take_target_writes().is_empty());

        let mut jm = MissionState::default();
        assert_eq!(jm.bind_player("acc-jdead", 33, "JinDead"), 1);
        jm.set_value(44, 1, 1, 2);
        jm.set_value(44, 1, 9, 100);
        jm.set_value(44, 1, 3, 49);
        jm.add_online_player(44, 1, 1, 2);
        let mut jp = mgr_view(&tables, "JinDead");
        jp.world = 44;
        jp.stats.tasks.insert(251, 0);
        let out = run_death(&mut jm, &mut jp, r"\script\missions\宋金战场pk战\主角死亡1.lua", Some(999));
        assert_eq!(jm.get_value(44, 1, 3), 50, "Jin death count increments");
        assert_eq!(jm.get_value(44, 1, 12), 1, "CheckShowKing(2) at 50 player deaths + 100 npc deaths");
        assert_eq!(jp.stats.tasks.get(&251), Some(&1), "dead Jin player MS_TOTALKO increments");
        assert_eq!(jm.get_player_param(44, 1, 0, 1), 1, "unknown/non-player killer maps data index 0");
        assert_eq!(jm.get_player_param(44, 1, 1, 1), 0);
        assert_eq!(jp.stats.tasks.get(&234), None, "killer branch skipped for non-player launcher");
        assert!(out.mission_messages.is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

}
