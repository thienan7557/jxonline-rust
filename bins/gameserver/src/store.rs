use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use argon2::password_hash::{PasswordHash, SaltString};
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use rusqlite::{params, Connection, OptionalExtension};

use crate::item::{ItemInstance, BAG_CAPACITY, EQUIP_SLOT_COUNT, STORAGE_CAPACITY};
use crate::player::PlayerSkill;

pub trait Store: Send + Sync {
    fn create_account(&self, name: &str, password: &str) -> Result<i64, StoreError>;
    fn authenticate(&self, name: &str, password: &str) -> Result<Option<i64>, StoreError>;
    fn account_exists(&self, name: &str) -> Result<bool, StoreError>;
    fn list_characters(&self, account_id: i64) -> Result<Vec<CharacterSummary>, StoreError>;
    fn create_character(
        &self,
        account_id: i64,
        snap: &PersistedCharacter,
    ) -> Result<i64, StoreError>;
    fn load_character(&self, character_id: i64) -> Result<Option<PersistedCharacter>, StoreError>;
    fn delete_character(&self, account_id: i64, character_id: i64) -> Result<bool, StoreError>;
    fn get_personal_notes(&self, character_id: i64) -> Result<String, StoreError>;
    fn set_personal_notes(&self, character_id: i64, text: &str) -> Result<(), StoreError>;
    // From v2, save_core stores the whole row.
    fn save_core(&self, snap: &PersistedCharacter) -> Result<(), StoreError>;
}

#[derive(Debug, Clone, PartialEq)]
pub struct PersistedCharacter {
    pub id: i64,
    pub account_id: i64,
    pub name: String,
    pub series: i32,
    pub level: i32,
    pub exp: i32,
    pub life: i32,
    pub life_max: i32,
    pub mana: i32,
    pub mana_max: i32,
    pub stamina: i32,
    pub stamina_max: i32,
    pub strength: i32,
    pub dexterity: i32,
    pub vitality: i32,
    pub energy: i32,
    pub attr_points: i32,
    pub skill_points: i32,
    pub cash: i32,
    pub world: i32,
    pub x: i32,
    pub y: i32,
    pub created_at: i64,
    pub updated_at: i64,
    pub skills: Vec<PlayerSkill>,
    pub bag: Vec<ItemInstance>,
    pub equipped: Vec<Option<ItemInstance>>,
    pub tasks: HashMap<i32, i32>,
    pub faction: String,
    pub camp: i32,
    pub cur_camp: i32,
    pub rank: i32,
    pub sex: i32,
    pub rev_world: i32,
    pub rev_index: i32,
    pub return_world: i32,
    pub return_x: i32,
    pub return_y: i32,
    pub lead_exp: i32,
    pub lead_level: i32,
    pub repute: i32,
    pub event_items: HashMap<String, i32>,
    pub storage: Vec<ItemInstance>,
    pub storage_cash: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CharacterSummary {
    pub id: i64,
    pub name: String,
    pub level: i32,
    pub world: i32,
    pub x: i32,
    pub y: i32,
    pub series: i32,
    pub sex: i32,
}

#[derive(Debug)]
pub enum StoreError {
    Exists,
    NameTaken,
    NotFound,
    Db(String),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Exists => write!(f, "account already exists"),
            StoreError::NameTaken => write!(f, "character name already taken"),
            StoreError::NotFound => write!(f, "not found"),
            StoreError::Db(msg) => write!(f, "database error: {msg}"),
        }
    }
}

impl std::error::Error for StoreError {}

const SCHEMA_V1: &str = "\
CREATE TABLE IF NOT EXISTS accounts (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE,
  password_hash TEXT NOT NULL,
  created_at INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS characters (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  account_id INTEGER NOT NULL,
  name TEXT NOT NULL UNIQUE,
  series INTEGER NOT NULL DEFAULT 1,
  level INTEGER NOT NULL DEFAULT 1 CHECK (level BETWEEN 1 AND 200),
  exp INTEGER NOT NULL DEFAULT 0 CHECK (exp >= 0),
  life INTEGER NOT NULL, life_max INTEGER NOT NULL,
  mana INTEGER NOT NULL, mana_max INTEGER NOT NULL,
  stamina INTEGER NOT NULL, stamina_max INTEGER NOT NULL,
  strength INTEGER NOT NULL, dexterity INTEGER NOT NULL,
  vitality INTEGER NOT NULL, energy INTEGER NOT NULL,
  attr_points INTEGER NOT NULL, skill_points INTEGER NOT NULL,
  cash INTEGER NOT NULL DEFAULT 0 CHECK (cash >= 0),
  world INTEGER NOT NULL, x INTEGER NOT NULL, y INTEGER NOT NULL,
  created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL,
  FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE CASCADE);
CREATE INDEX IF NOT EXISTS idx_characters_account ON characters(account_id);";

const SCHEMA_V2: &str = "\
CREATE TABLE IF NOT EXISTS accounts (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE,
  password_hash TEXT NOT NULL,
  created_at INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS characters (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  account_id INTEGER NOT NULL,
  name TEXT NOT NULL UNIQUE,
  series INTEGER NOT NULL DEFAULT 1,
  level INTEGER NOT NULL DEFAULT 1 CHECK (level BETWEEN 1 AND 200),
  exp INTEGER NOT NULL DEFAULT 0 CHECK (exp >= 0),
  life INTEGER NOT NULL, life_max INTEGER NOT NULL,
  mana INTEGER NOT NULL, mana_max INTEGER NOT NULL,
  stamina INTEGER NOT NULL, stamina_max INTEGER NOT NULL,
  strength INTEGER NOT NULL, dexterity INTEGER NOT NULL,
  vitality INTEGER NOT NULL, energy INTEGER NOT NULL,
  attr_points INTEGER NOT NULL, skill_points INTEGER NOT NULL,
  cash INTEGER NOT NULL DEFAULT 0 CHECK (cash >= 0),
  world INTEGER NOT NULL, x INTEGER NOT NULL, y INTEGER NOT NULL,
  created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL,
  skills TEXT NOT NULL DEFAULT '[]',
  bag TEXT NOT NULL DEFAULT '[]',
  equipped TEXT NOT NULL DEFAULT '[null,null,null,null,null,null,null,null,null,null]',
  tasks TEXT NOT NULL DEFAULT '{}',
  event_items TEXT NOT NULL DEFAULT '{}',
  FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE CASCADE);
CREATE INDEX IF NOT EXISTS idx_characters_account ON characters(account_id);";

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn db_err(e: rusqlite::Error) -> StoreError {
    StoreError::Db(e.to_string())
}

fn is_unique(e: &rusqlite::Error) -> bool {
    matches!(
        e,
        rusqlite::Error::SqliteFailure(ffi_err, _) if ffi_err.extended_code == 2067
    )
}

fn validate_snap(snap: &PersistedCharacter) -> Result<(), StoreError> {
    if !(1..=200).contains(&snap.level) {
        return Err(StoreError::Db(format!(
            "level {} out of range 1..=200",
            snap.level
        )));
    }
    if snap.exp < 0 {
        return Err(StoreError::Db(format!("exp {} must be >= 0", snap.exp)));
    }
    if snap.cash < 0 {
        return Err(StoreError::Db(format!("cash {} must be >= 0", snap.cash)));
    }
    if !(0..=4).contains(&snap.series) {
        return Err(StoreError::Db(format!(
            "series {} out of range 0..=4",
            snap.series
        )));
    }
    if !(0..=1).contains(&snap.sex) {
        return Err(StoreError::Db(format!("sex {} out of range 0..=1", snap.sex)));
    }
    if snap.bag.len() > BAG_CAPACITY {
        return Err(StoreError::Db(format!(
            "bag len {} exceeds capacity {BAG_CAPACITY}",
            snap.bag.len()
        )));
    }
    if snap.storage.len() > STORAGE_CAPACITY {
        return Err(StoreError::Db(format!(
            "storage len {} exceeds capacity {STORAGE_CAPACITY}",
            snap.storage.len()
        )));
    }
    if snap.storage_cash < 0 {
        return Err(StoreError::Db(format!(
            "storage_cash {} must be >= 0",
            snap.storage_cash
        )));
    }
    if snap.equipped.len() != EQUIP_SLOT_COUNT {
        return Err(StoreError::Db(format!(
            "equipped len {} != {EQUIP_SLOT_COUNT}",
            snap.equipped.len()
        )));
    }
    for skill in &snap.skills {
        if skill.level < 0 {
            return Err(StoreError::Db(format!(
                "skill {} level {} must be >= 0",
                skill.id, skill.level
            )));
        }
    }
    let mut seen_uids = HashSet::new();
    let all_items = snap
        .bag
        .iter()
        .chain(snap.equipped.iter().flatten())
        .chain(snap.storage.iter());
    for item in all_items {
        if !seen_uids.insert(item.uid) {
            return Err(StoreError::Db(format!("duplicate item uid {}", item.uid)));
        }
    }
    Ok(())
}

pub fn hash_password(password: &str) -> Result<String, StoreError> {
    use std::io::Read;
    let mut salt_bytes = [0u8; 16];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut salt_bytes))
        .map_err(|e| StoreError::Db(format!("cannot read /dev/urandom: {e}")))?;
    let salt = SaltString::encode_b64(&salt_bytes).map_err(|e| StoreError::Db(e.to_string()))?;
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|e| StoreError::Db(e.to_string()))
}

pub fn verify_password(password: &str, phc: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(phc) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

fn json_column<T: serde::de::DeserializeOwned>(
    row: &rusqlite::Row<'_>,
    column: &str,
) -> rusqlite::Result<T> {
    let index = row.as_ref().column_index(column)?;
    let text: String = row.get(index)?;
    let id: i64 = row.get(0)?;
    serde_json::from_str(&text).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(
            index,
            rusqlite::types::Type::Text,
            format!(
                "invalid {column} for character {id} at line {}, column {}",
                e.line(),
                e.column()
            )
            .into(),
        )
    })
}

fn to_json<T>(value: &T) -> Result<String, StoreError>
where
    T: serde::Serialize,
{
    serde_json::to_string(value).map_err(|e| StoreError::Db(e.to_string()))
}

fn row_to_character(row: &rusqlite::Row<'_>) -> rusqlite::Result<PersistedCharacter> {
    let character = PersistedCharacter {
        id: row.get(0)?,
        account_id: row.get(1)?,
        name: row.get(2)?,
        series: row.get(3)?,
        level: row.get(4)?,
        exp: row.get(5)?,
        life: row.get(6)?,
        life_max: row.get(7)?,
        mana: row.get(8)?,
        mana_max: row.get(9)?,
        stamina: row.get(10)?,
        stamina_max: row.get(11)?,
        strength: row.get(12)?,
        dexterity: row.get(13)?,
        vitality: row.get(14)?,
        energy: row.get(15)?,
        attr_points: row.get(16)?,
        skill_points: row.get(17)?,
        cash: row.get(18)?,
        world: row.get(19)?,
        x: row.get(20)?,
        y: row.get(21)?,
        created_at: row.get(22)?,
        updated_at: row.get(23)?,
        faction: row.get("faction")?,
        camp: row.get("camp")?,
        cur_camp: row.get("cur_camp")?,
        rank: row.get("rank")?,
        sex: row.get("sex")?,
        rev_world: row.get("rev_world")?,
        rev_index: row.get("rev_index")?,
        return_world: row.get("return_world")?,
        return_x: row.get("return_x")?,
        return_y: row.get("return_y")?,
        lead_exp: row.get("lead_exp")?,
        lead_level: row.get("lead_level")?,
        repute: row.get("repute")?,
        skills: json_column(row, "skills")?,
        bag: json_column(row, "bag")?,
        equipped: json_column(row, "equipped")?,
        tasks: json_column(row, "tasks")?,
        event_items: json_column(row, "event_items")?,
        storage: json_column(row, "storage")?,
        storage_cash: row.get("storage_cash")?,
    };
    validate_snap(&character).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(
            0,
            rusqlite::types::Type::Integer,
            format!("character {}: {e}", character.id).into(),
        )
    })?;
    Ok(character)
}

const SCHEMA_V4_NOTES: &str = "
CREATE TABLE IF NOT EXISTS personal_notes (
    character_id INTEGER PRIMARY KEY,
    text TEXT NOT NULL DEFAULT ''
);
";

const V5_COLUMNS: [(&str, &str); 3] = [
    ("return_world", "INTEGER NOT NULL DEFAULT 0"),
    ("return_x", "INTEGER NOT NULL DEFAULT 0"),
    ("return_y", "INTEGER NOT NULL DEFAULT 0"),
];

const V6_COLUMNS: [(&str, &str); 3] = [
    ("lead_exp", "INTEGER NOT NULL DEFAULT 0"),
    ("lead_level", "INTEGER NOT NULL DEFAULT 1"),
    ("repute", "INTEGER NOT NULL DEFAULT 0"),
];

const V7_COLUMNS: [(&str, &str); 2] = [
    ("storage", "TEXT NOT NULL DEFAULT '[]'"),
    ("storage_cash", "INTEGER NOT NULL DEFAULT 0 CHECK (storage_cash >= 0)"),
];

fn add_missing_columns(
    tx: &rusqlite::Transaction<'_>,
    additions: &[(&str, &str)],
) -> Result<(), StoreError> {
    let existing: Vec<String> = {
        let mut stmt = tx
            .prepare("PRAGMA table_info(characters)")
            .map_err(db_err)?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(1))
            .map_err(db_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(db_err)?
    };
    for (name, def) in additions {
        if !existing.iter().any(|c| c == name) {
            tx.execute(
                &format!("ALTER TABLE characters ADD COLUMN {name} {def}"),
                [],
            )
            .map_err(db_err)?;
        }
    }
    Ok(())
}

fn init_schema(conn: &mut Connection) -> Result<(), StoreError> {
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(db_err)?;
    match version {
        0 | 1 | 2 => {
            let tx = conn.transaction().map_err(db_err)?;
            if version == 0 {
                tx.execute_batch(SCHEMA_V2).map_err(db_err)?;
            }
            let additions = [
                ("faction", "TEXT NOT NULL DEFAULT ''"),
                ("camp", "INTEGER NOT NULL DEFAULT 0"),
                ("cur_camp", "INTEGER NOT NULL DEFAULT 0"),
                ("rank", "INTEGER NOT NULL DEFAULT 0"),
                ("sex", "INTEGER NOT NULL DEFAULT 0"),
                ("rev_world", "INTEGER NOT NULL DEFAULT 53"),
                ("rev_index", "INTEGER NOT NULL DEFAULT 0"),
                ("skills", "TEXT NOT NULL DEFAULT '[]'"),
                ("bag", "TEXT NOT NULL DEFAULT '[]'"),
                (
                    "equipped",
                    "TEXT NOT NULL DEFAULT '[null,null,null,null,null,null,null,null,null,null]'",
                ),
                ("tasks", "TEXT NOT NULL DEFAULT '{}'"),
                ("event_items", "TEXT NOT NULL DEFAULT '{}'"),
            ];
            add_missing_columns(&tx, &additions)?;
            tx.execute_batch(SCHEMA_V4_NOTES)
                .map_err(db_err)?;
            add_missing_columns(&tx, &V5_COLUMNS)?;
            add_missing_columns(&tx, &V6_COLUMNS)?;
            add_missing_columns(&tx, &V7_COLUMNS)?;
            tx.execute_batch("PRAGMA user_version = 7;")
                .map_err(db_err)?;
            tx.commit().map_err(db_err)?;
            Ok(())
        }
        3 => {
            let tx = conn.transaction().map_err(db_err)?;
            tx.execute_batch(SCHEMA_V4_NOTES)
                .map_err(db_err)?;
            add_missing_columns(&tx, &V5_COLUMNS)?;
            add_missing_columns(&tx, &V6_COLUMNS)?;
            add_missing_columns(&tx, &V7_COLUMNS)?;
            tx.execute_batch("PRAGMA user_version = 7;")
                .map_err(db_err)?;
            tx.commit().map_err(db_err)?;
            Ok(())
        }
        4 => {
            let tx = conn.transaction().map_err(db_err)?;
            add_missing_columns(&tx, &V5_COLUMNS)?;
            add_missing_columns(&tx, &V6_COLUMNS)?;
            add_missing_columns(&tx, &V7_COLUMNS)?;
            tx.execute_batch("PRAGMA user_version = 7;")
                .map_err(db_err)?;
            tx.commit().map_err(db_err)?;
            Ok(())
        }
        5 => {
            let tx = conn.transaction().map_err(db_err)?;
            add_missing_columns(&tx, &V6_COLUMNS)?;
            add_missing_columns(&tx, &V7_COLUMNS)?;
            tx.execute_batch("PRAGMA user_version = 7;")
                .map_err(db_err)?;
            tx.commit().map_err(db_err)?;
            Ok(())
        }
        6 => {
            let tx = conn.transaction().map_err(db_err)?;
            add_missing_columns(&tx, &V7_COLUMNS)?;
            tx.execute_batch("PRAGMA user_version = 7;")
                .map_err(db_err)?;
            tx.commit().map_err(db_err)?;
            Ok(())
        }
        7 => Ok(()),
        other => Err(StoreError::Db(format!(
            "unsupported schema version {other}"
        ))),
    }
}

pub struct SqliteStore {
    conn: Mutex<Connection>,
}

impl SqliteStore {
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        let conn = Connection::open(path).map_err(db_err)?;
        Self::from_connection(conn)
    }

    pub fn open_in_memory() -> Result<Self, StoreError> {
        let conn = Connection::open_in_memory().map_err(db_err)?;
        Self::from_connection(conn)
    }

    fn from_connection(mut conn: Connection) -> Result<Self, StoreError> {
        conn.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON; PRAGMA busy_timeout=5000;",
        )
        .map_err(db_err)?;
        init_schema(&mut conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, StoreError> {
        self.conn
            .lock()
            .map_err(|e| StoreError::Db(format!("lock poisoned: {e}")))
    }
}

impl Store for SqliteStore {
    fn create_account(&self, name: &str, password: &str) -> Result<i64, StoreError> {
        let hash = hash_password(password)?;
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO accounts (name, password_hash, created_at) VALUES (?1, ?2, ?3)",
            params![name, hash, now_unix()],
        )
        .map_err(|e| {
            if is_unique(&e) {
                StoreError::Exists
            } else {
                db_err(e)
            }
        })?;
        Ok(conn.last_insert_rowid())
    }

    fn authenticate(&self, name: &str, password: &str) -> Result<Option<i64>, StoreError> {
        let found = {
            let conn = self.lock()?;
            conn.query_row(
                "SELECT id, password_hash FROM accounts WHERE name = ?1",
                params![name],
                |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()
            .map_err(db_err)?
        };
        Ok(match found {
            Some((id, hash)) if verify_password(password, &hash) => Some(id),
            _ => None,
        })
    }

    fn account_exists(&self, name: &str) -> Result<bool, StoreError> {
        let conn = self.lock()?;
        let found = conn
            .query_row(
                "SELECT 1 FROM accounts WHERE name = ?1",
                params![name],
                |row| row.get::<_, i64>(0),
            )
            .optional()
            .map_err(db_err)?;
        Ok(found.is_some())
    }

    fn list_characters(&self, account_id: i64) -> Result<Vec<CharacterSummary>, StoreError> {
        let conn = self.lock()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, level, world, x, y, series, sex FROM characters \
                 WHERE account_id = ?1 ORDER BY id ASC",
            )
            .map_err(db_err)?;
        let rows = stmt
            .query_map(params![account_id], |row| {
                Ok(CharacterSummary {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    level: row.get(2)?,
                    world: row.get(3)?,
                    x: row.get(4)?,
                    y: row.get(5)?,
                    series: row.get(6)?,
                    sex: row.get(7)?,
                })
            })
            .map_err(db_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(db_err)
    }

    fn create_character(
        &self,
        account_id: i64,
        snap: &PersistedCharacter,
    ) -> Result<i64, StoreError> {
        validate_snap(snap)?;
        let conn = self.lock()?;
        let exists = conn
            .query_row(
                "SELECT 1 FROM accounts WHERE id = ?1",
                params![account_id],
                |row| row.get::<_, i64>(0),
            )
            .optional()
            .map_err(db_err)?;
        if exists.is_none() {
            return Err(StoreError::NotFound);
        }
        let now = now_unix();
        let skills_json = to_json(&snap.skills)?;
        let bag_json = to_json(&snap.bag)?;
        let equipped_json = to_json(&snap.equipped)?;
        let tasks_json = to_json(&snap.tasks)?;
        let event_items_json = to_json(&snap.event_items)?;
        let storage_json = to_json(&snap.storage)?;
        conn.execute(
            "INSERT INTO characters (account_id, name, series, level, exp, life, life_max, \
             mana, mana_max, stamina, stamina_max, strength, dexterity, vitality, energy, \
             attr_points, skill_points, cash, world, x, y, created_at, updated_at, \
             skills, bag, equipped, tasks, event_items, faction, camp, cur_camp, rank, sex, rev_world, rev_index, \
             return_world, return_x, return_y, lead_exp, lead_level, repute, storage, storage_cash) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, \
             ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31, ?32, ?33, ?34, ?35, ?36, ?37, ?38, ?39, ?40, ?41, ?42, ?43)",
            params![
                account_id,
                snap.name,
                snap.series,
                snap.level,
                snap.exp,
                snap.life,
                snap.life_max,
                snap.mana,
                snap.mana_max,
                snap.stamina,
                snap.stamina_max,
                snap.strength,
                snap.dexterity,
                snap.vitality,
                snap.energy,
                snap.attr_points,
                snap.skill_points,
                snap.cash,
                snap.world,
                snap.x,
                snap.y,
                now,
                now,
                skills_json,
                bag_json,
                equipped_json,
                tasks_json,
                event_items_json,
                snap.faction, snap.camp, snap.cur_camp, snap.rank, snap.sex, snap.rev_world, snap.rev_index,
                snap.return_world, snap.return_x, snap.return_y,
                snap.lead_exp, snap.lead_level, snap.repute,
                storage_json, snap.storage_cash
            ],
        )
        .map_err(|e| {
            if is_unique(&e) {
                StoreError::NameTaken
            } else {
                db_err(e)
            }
        })?;
        Ok(conn.last_insert_rowid())
    }

    fn load_character(&self, character_id: i64) -> Result<Option<PersistedCharacter>, StoreError> {
        let conn = self.lock()?;
        let sql = "SELECT id, account_id, name, series, level, exp, life, life_max, \
mana, mana_max, stamina, stamina_max, strength, dexterity, vitality, energy, \
attr_points, skill_points, cash, world, x, y, created_at, updated_at, \
skills, bag, equipped, tasks, event_items, faction, camp, cur_camp, rank, sex, rev_world, rev_index, \
return_world, return_x, return_y, lead_exp, lead_level, repute, storage, storage_cash \
FROM characters WHERE id = ?1";
        conn.query_row(&sql, params![character_id], row_to_character)
            .optional()
            .map_err(db_err)
    }

    fn delete_character(&self, account_id: i64, character_id: i64) -> Result<bool, StoreError> {
        let conn = self.lock()?;
        let n = conn
            .execute(
                "DELETE FROM characters WHERE id = ?1 AND account_id = ?2",
                params![character_id, account_id],
            )
            .map_err(db_err)?;
        if n > 0 {
            conn.execute(
                "DELETE FROM personal_notes WHERE character_id = ?1",
                params![character_id],
            )
            .map_err(db_err)?;
        }
        Ok(n > 0)
    }

    fn get_personal_notes(&self, character_id: i64) -> Result<String, StoreError> {
        let conn = self.lock()?;
        let text = conn
            .query_row(
                "SELECT text FROM personal_notes WHERE character_id = ?1",
                params![character_id],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(db_err)?;
        Ok(text.unwrap_or_default())
    }

    fn set_personal_notes(&self, character_id: i64, text: &str) -> Result<(), StoreError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO personal_notes (character_id, text) VALUES (?1, ?2) \
             ON CONFLICT(character_id) DO UPDATE SET text = excluded.text",
            params![character_id, text],
        )
        .map_err(db_err)?;
        Ok(())
    }

    fn save_core(&self, snap: &PersistedCharacter) -> Result<(), StoreError> {
        validate_snap(snap)?;
        let conn = self.lock()?;
        let character_exists = conn
            .query_row(
                "SELECT 1 FROM characters WHERE id = ?1",
                params![snap.id],
                |row| row.get::<_, i64>(0),
            )
            .optional()
            .map_err(db_err)?;
        if character_exists.is_none() {
            return Err(StoreError::NotFound);
        }
        let account_exists = conn
            .query_row(
                "SELECT 1 FROM accounts WHERE id = ?1",
                params![snap.account_id],
                |row| row.get::<_, i64>(0),
            )
            .optional()
            .map_err(db_err)?;
        if account_exists.is_none() {
            return Err(StoreError::NotFound);
        }
        let skills_json = to_json(&snap.skills)?;
        let bag_json = to_json(&snap.bag)?;
        let equipped_json = to_json(&snap.equipped)?;
        let tasks_json = to_json(&snap.tasks)?;
        let event_items_json = to_json(&snap.event_items)?;
        let storage_json = to_json(&snap.storage)?;
        let affected = conn
            .execute(
                "UPDATE characters SET account_id = ?1, name = ?2, series = ?3, level = ?4, \
                 exp = ?5, life = ?6, life_max = ?7, mana = ?8, mana_max = ?9, \
                 stamina = ?10, stamina_max = ?11, strength = ?12, dexterity = ?13, \
                 vitality = ?14, energy = ?15, attr_points = ?16, skill_points = ?17, \
                 cash = ?18, world = ?19, x = ?20, y = ?21, updated_at = ?22, \
                 skills = ?23, bag = ?24, equipped = ?25, tasks = ?26, event_items = ?27, \
                 faction = ?29, camp = ?30, cur_camp = ?31, rank = ?32, sex = ?33, rev_world = ?34, rev_index = ?35, \
                 return_world = ?36, return_x = ?37, return_y = ?38, \
                 lead_exp = ?39, lead_level = ?40, repute = ?41, \
                 storage = ?42, storage_cash = ?43 WHERE id = ?28",
                params![
                    snap.account_id,
                    snap.name,
                    snap.series,
                    snap.level,
                    snap.exp,
                    snap.life,
                    snap.life_max,
                    snap.mana,
                    snap.mana_max,
                    snap.stamina,
                    snap.stamina_max,
                    snap.strength,
                    snap.dexterity,
                    snap.vitality,
                    snap.energy,
                    snap.attr_points,
                    snap.skill_points,
                    snap.cash,
                    snap.world,
                    snap.x,
                    snap.y,
                    now_unix(),
                    skills_json,
                    bag_json,
                    equipped_json,
                    tasks_json,
                    event_items_json,
                    snap.id,
                    snap.faction, snap.camp, snap.cur_camp, snap.rank, snap.sex, snap.rev_world, snap.rev_index,
                    snap.return_world, snap.return_x, snap.return_y,
                    snap.lead_exp, snap.lead_level, snap.repute,
                    storage_json, snap.storage_cash
                ],
            )
            .map_err(|e| {
                if is_unique(&e) {
                    StoreError::NameTaken
                } else {
                    db_err(e)
                }
            })?;
        if affected == 0 {
            return Err(StoreError::NotFound);
        }
        Ok(())
    }
}

struct AccountRow {
    id: i64,
    name: String,
    password_hash: String,
}

struct MemState {
    accounts: HashMap<i64, AccountRow>,
    characters: HashMap<i64, PersistedCharacter>,
    notes: HashMap<i64, String>,
    next_account_id: i64,
    next_character_id: i64,
}

pub struct InMemoryStore {
    state: Mutex<MemState>,
}

impl InMemoryStore {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(MemState {
                accounts: HashMap::new(),
                characters: HashMap::new(),
                notes: HashMap::new(),
                next_account_id: 1,
                next_character_id: 1,
            }),
        }
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, MemState>, StoreError> {
        self.state
            .lock()
            .map_err(|e| StoreError::Db(format!("lock poisoned: {e}")))
    }
}

impl Default for InMemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl Store for InMemoryStore {
    fn create_account(&self, name: &str, password: &str) -> Result<i64, StoreError> {
        let hash = hash_password(password)?;
        let mut state = self.lock()?;
        if state.accounts.values().any(|a| a.name == name) {
            return Err(StoreError::Exists);
        }
        let id = state.next_account_id;
        state.next_account_id += 1;
        state.accounts.insert(
            id,
            AccountRow {
                id,
                name: name.to_string(),
                password_hash: hash,
            },
        );
        Ok(id)
    }

    fn authenticate(&self, name: &str, password: &str) -> Result<Option<i64>, StoreError> {
        let found = {
            let state = self.lock()?;
            state
                .accounts
                .values()
                .find(|a| a.name == name)
                .map(|a| (a.id, a.password_hash.clone()))
        };
        Ok(match found {
            Some((id, hash)) if verify_password(password, &hash) => Some(id),
            _ => None,
        })
    }

    fn account_exists(&self, name: &str) -> Result<bool, StoreError> {
        let state = self.lock()?;
        Ok(state.accounts.values().any(|a| a.name == name))
    }

    fn list_characters(&self, account_id: i64) -> Result<Vec<CharacterSummary>, StoreError> {
        let state = self.lock()?;
        let mut rows: Vec<_> = state
            .characters
            .values()
            .filter(|c| c.account_id == account_id)
            .collect();
        rows.sort_by_key(|c| c.id);
        Ok(rows
            .into_iter()
            .map(|c| CharacterSummary {
                id: c.id,
                name: c.name.clone(),
                level: c.level,
                world: c.world,
                x: c.x,
                y: c.y,
                series: c.series,
                sex: c.sex,
            })
            .collect())
    }

    fn create_character(
        &self,
        account_id: i64,
        snap: &PersistedCharacter,
    ) -> Result<i64, StoreError> {
        validate_snap(snap)?;
        let mut state = self.lock()?;
        if !state.accounts.contains_key(&account_id) {
            return Err(StoreError::NotFound);
        }
        if state.characters.values().any(|c| c.name == snap.name) {
            return Err(StoreError::NameTaken);
        }
        let id = state.next_character_id;
        state.next_character_id += 1;
        let now = now_unix();
        let mut stored = snap.clone();
        stored.id = id;
        stored.account_id = account_id;
        stored.created_at = now;
        stored.updated_at = now;
        state.characters.insert(id, stored);
        Ok(id)
    }

    fn load_character(&self, character_id: i64) -> Result<Option<PersistedCharacter>, StoreError> {
        let state = self.lock()?;
        Ok(state.characters.get(&character_id).cloned())
    }

    fn delete_character(&self, account_id: i64, character_id: i64) -> Result<bool, StoreError> {
        let mut state = self.lock()?;
        let owned = state
            .characters
            .get(&character_id)
            .is_some_and(|c| c.account_id == account_id);
        if owned {
            state.characters.remove(&character_id);
            state.notes.remove(&character_id);
        }
        Ok(owned)
    }

    fn get_personal_notes(&self, character_id: i64) -> Result<String, StoreError> {
        let state = self.lock()?;
        Ok(state.notes.get(&character_id).cloned().unwrap_or_default())
    }

    fn set_personal_notes(&self, character_id: i64, text: &str) -> Result<(), StoreError> {
        let mut state = self.lock()?;
        state.notes.insert(character_id, text.to_string());
        Ok(())
    }

    fn save_core(&self, snap: &PersistedCharacter) -> Result<(), StoreError> {
        validate_snap(snap)?;
        let mut state = self.lock()?;
        if !state.characters.contains_key(&snap.id) {
            return Err(StoreError::NotFound);
        }
        if !state.accounts.contains_key(&snap.account_id) {
            return Err(StoreError::NotFound);
        }
        if state
            .characters
            .values()
            .any(|c| c.id != snap.id && c.name == snap.name)
        {
            return Err(StoreError::NameTaken);
        }
        let created_at = state.characters[&snap.id].created_at;
        let mut updated = snap.clone();
        updated.created_at = created_at;
        updated.updated_at = now_unix();
        state.characters.insert(snap.id, updated);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn sample_character(account_id: i64, name: &str) -> PersistedCharacter {
        PersistedCharacter {
            id: 0,
            account_id,
            name: name.to_string(),
            series: 1,
            level: 1,
            exp: 0,
            life: 41,
            life_max: 41,
            mana: 38,
            mana_max: 38,
            stamina: 100,
            stamina_max: 100,
            strength: 20,
            dexterity: 35,
            vitality: 20,
            energy: 25,
            attr_points: 0,
            skill_points: 0,
            cash: 0,
            world: 53,
            x: 50432,
            y: 100864,
            created_at: 0,
            updated_at: 0,
            skills: vec![PlayerSkill { id: 53, level: 1 }],
            bag: Vec::new(),
            equipped: vec![None; EQUIP_SLOT_COUNT],
            tasks: HashMap::new(),
            faction: String::new(),
            camp: 0,
            cur_camp: 0,
            rank: 0,
            sex: 0,
            rev_world: 53,
            rev_index: 0,
            return_world: 0,
            return_x: 0,
            return_y: 0,
            lead_exp: 0,
            lead_level: 1,
            repute: 0,
            event_items: HashMap::new(),
            storage: Vec::new(),
            storage_cash: 0,
        }
    }

    fn sample_item(uid: u32, name: &str, magic: Vec<crate::item::MagicLine>) -> ItemInstance {
        ItemInstance {
            uid,
            name: name.to_string(),
            detail: 0,
            particular: 1,
            series: 0,
            level: 1,
            req_level: 1,
            req_sex: None,
            quality: 1,
            price: 100,
            icon: String::new(),
            obj_idx: 0,
            min_dmg: 5,
            max_dmg: 9,
            defense: 2,
            magic,
        }
    }

    fn assert_store_roundtrip<S: Store>(s: &S) {
        let account_id = s
            .create_account("tester", "secret-pw")
            .expect("create account");
        assert!(account_id > 0);
        assert!(matches!(
            s.create_account("tester", "other-pw"),
            Err(StoreError::Exists)
        ));
        assert_eq!(
            s.authenticate("tester", "wrong-pw").expect("auth wrong"),
            None
        );
        assert_eq!(
            s.authenticate("tester", "secret-pw").expect("auth"),
            Some(account_id)
        );
        assert_eq!(
            s.authenticate("nobody", "secret-pw").expect("auth missing"),
            None
        );
        assert!(s.account_exists("tester").expect("account exists"));
        assert!(!s.account_exists("nobody").expect("account missing"));
        assert!(matches!(
            s.create_character(999_999, &sample_character(999_999, "Ghost")),
            Err(StoreError::NotFound)
        ));
        let mut bad_level = sample_character(account_id, "BadLevel");
        bad_level.level = 201;
        assert!(matches!(
            s.create_character(account_id, &bad_level),
            Err(StoreError::Db(_))
        ));
        let mut bad_cash = sample_character(account_id, "BadCash");
        bad_cash.cash = -5;
        assert!(matches!(
            s.create_character(account_id, &bad_cash),
            Err(StoreError::Db(_))
        ));

        let first_id = s
            .create_character(account_id, &sample_character(account_id, "Tester"))
            .expect("create first");
        assert!(first_id > 0);
        let mut second_snap = sample_character(account_id, "TesterTwo");
        second_snap.level = 7;
        second_snap.world = 52;
        second_snap.x = 111;
        second_snap.y = 222;
        let second_id = s
            .create_character(account_id, &second_snap)
            .expect("create second");
        assert!(second_id > first_id);
        assert!(matches!(
            s.create_character(account_id, &sample_character(account_id, "Tester")),
            Err(StoreError::NameTaken)
        ));

        let list = s.list_characters(account_id).expect("list");
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, first_id);
        assert_eq!(list[0].name, "Tester");
        assert_eq!(list[0].level, 1);
        assert_eq!(list[0].world, 53);
        assert_eq!(list[0].x, 50432);
        assert_eq!(list[0].y, 100864);
        assert_eq!(list[1].id, second_id);
        assert_eq!(list[1].name, "TesterTwo");
        assert_eq!(list[1].level, 7);
        assert_eq!(list[1].world, 52);
        assert_eq!(list[1].x, 111);
        assert_eq!(list[1].y, 222);

        let loaded = s
            .load_character(first_id)
            .expect("load")
            .expect("load exists");
        assert_eq!(loaded.id, first_id);
        assert_eq!(loaded.account_id, account_id);
        assert_eq!(loaded.name, "Tester");
        assert_eq!(loaded.series, 1);
        assert_eq!(loaded.level, 1);
        assert_eq!(loaded.exp, 0);
        assert_eq!(loaded.life, 41);
        assert_eq!(loaded.life_max, 41);
        assert_eq!(loaded.mana, 38);
        assert_eq!(loaded.mana_max, 38);
        assert_eq!(loaded.stamina, 100);
        assert_eq!(loaded.stamina_max, 100);
        assert_eq!(loaded.strength, 20);
        assert_eq!(loaded.dexterity, 35);
        assert_eq!(loaded.vitality, 20);
        assert_eq!(loaded.energy, 25);
        assert_eq!(loaded.attr_points, 0);
        assert_eq!(loaded.skill_points, 0);
        assert_eq!(loaded.cash, 0);
        assert_eq!(loaded.world, 53);
        assert_eq!(loaded.x, 50432);
        assert_eq!(loaded.y, 100864);
        assert!(loaded.created_at > 0);
        assert!(loaded.updated_at >= loaded.created_at);

        let mut mutated = loaded.clone();
        mutated.exp = 123;
        mutated.cash = 456;
        mutated.world = 54;
        mutated.x = 999;
        mutated.life = 10;
        mutated.skills = vec![
            PlayerSkill { id: 53, level: 1 },
            PlayerSkill { id: 1, level: 3 },
            PlayerSkill { id: 210, level: 0 },
        ];
        mutated.bag = vec![sample_item(
            7,
            "铁匕首",
            vec![
                crate::item::MagicLine {
                    attr_id: 85,
                    val: 15,
                },
                crate::item::MagicLine {
                    attr_id: 101,
                    val: 5,
                },
            ],
        )];
        mutated.equipped[2] = Some(sample_item(
            9,
            "铁剑",
            vec![crate::item::MagicLine {
                attr_id: 85,
                val: 20,
            }],
        ));
        mutated.storage = vec![
            sample_item(
                11,
                "箱中剑",
                vec![crate::item::MagicLine {
                    attr_id: 126,
                    val: 8,
                }],
            ),
            sample_item(12, "箱中铁匕首", Vec::new()),
        ];
        mutated.storage_cash = 789;
        mutated.tasks = HashMap::from([(33, 4)]);
        mutated.event_items = HashMap::from([("evt".to_string(), 2)]);
        s.save_core(&mutated).expect("save core");
        let reloaded = s
            .load_character(first_id)
            .expect("reload")
            .expect("reload exists");
        assert_eq!(reloaded.exp, 123);
        assert_eq!(reloaded.cash, 456);
        assert_eq!(reloaded.world, 54);
        assert_eq!(reloaded.x, 999);
        assert_eq!(reloaded.life, 10);
        assert_eq!(reloaded.created_at, loaded.created_at);
        assert!(reloaded.updated_at >= loaded.updated_at);
        assert_eq!(reloaded.skills, mutated.skills);
        assert_eq!(reloaded.bag, mutated.bag);
        assert_eq!(reloaded.storage, mutated.storage);
        assert_eq!(reloaded.storage_cash, mutated.storage_cash);
        assert_eq!(reloaded.equipped, mutated.equipped);
        assert_eq!(reloaded.tasks, mutated.tasks);
        assert_eq!(reloaded.event_items, mutated.event_items);

        let mut invalid = reloaded.clone();
        invalid.exp = -1;
        assert!(matches!(s.save_core(&invalid), Err(StoreError::Db(_))));
        let unchanged = s
            .load_character(first_id)
            .expect("load after invalid save")
            .expect("load exists");
        assert_eq!(unchanged.exp, 123);
        let mut wrong_account = reloaded.clone();
        wrong_account.account_id = 999_999;
        assert!(matches!(
            s.save_core(&wrong_account),
            Err(StoreError::NotFound)
        ));
        let mut bad_bag = reloaded.clone();
        bad_bag.bag = (0..31)
            .map(|i| sample_item(1000 + i, "铁匕首", Vec::new()))
            .collect();
        assert!(matches!(s.save_core(&bad_bag), Err(StoreError::Db(_))));
        let unchanged_bag = s
            .load_character(first_id)
            .expect("load after bad bag")
            .expect("load exists");
        assert_eq!(unchanged_bag.bag, reloaded.bag);
        let mut bad_skill = reloaded.clone();
        bad_skill.skills.push(PlayerSkill { id: 53, level: -1 });
        assert!(matches!(s.save_core(&bad_skill), Err(StoreError::Db(_))));
        let mut dup_uid = reloaded.clone();
        dup_uid.bag = vec![
            sample_item(7, "铁匕首", Vec::new()),
            sample_item(7, "铁匕首", Vec::new()),
        ];
        assert!(matches!(s.save_core(&dup_uid), Err(StoreError::Db(_))));
        let mut dup_across_bag_storage = reloaded.clone();
        dup_across_bag_storage.storage.push(sample_item(7, "铁匕首", Vec::new()));
        assert!(matches!(
            s.save_core(&dup_across_bag_storage),
            Err(StoreError::Db(_))
        ));
        let mut bad_storage = reloaded.clone();
        bad_storage.storage = (0..61)
            .map(|i| sample_item(3000 + i, "箱中物", Vec::new()))
            .collect();
        assert!(matches!(s.save_core(&bad_storage), Err(StoreError::Db(_))));
        let mut bad_storage_cash = reloaded.clone();
        bad_storage_cash.storage_cash = -1;
        assert!(matches!(
            s.save_core(&bad_storage_cash),
            Err(StoreError::Db(_))
        ));

        let mut ghost = sample_character(account_id, "Ghost");
        ghost.id = 999_999;
        assert!(matches!(s.save_core(&ghost), Err(StoreError::NotFound)));
        assert_eq!(s.load_character(999_999).expect("load missing"), None);
    }

    #[test]
    fn in_memory_roundtrip() {
        assert_store_roundtrip(&InMemoryStore::new());
    }

    #[test]
    fn sqlite_in_memory_roundtrip() {
        let store = SqliteStore::open_in_memory().expect("open in-memory");
        assert_store_roundtrip(&store);
    }

    #[test]
    fn sqlite_file_reopen() {
        let path =
            std::env::temp_dir().join(format!("jx-store-test-{}.sqlite", std::process::id()));
        let cleanup = |path: &Path| {
            let _ = fs::remove_file(path);
            let _ = fs::remove_file(format!("{}-wal", path.display()));
            let _ = fs::remove_file(format!("{}-shm", path.display()));
        };
        cleanup(&path);

        let (account_id, character_id) = {
            let store = SqliteStore::open(&path).expect("open file store");
            let account_id = store
                .create_account("filetester", "secret-pw")
                .expect("create");
            let character_id = store
                .create_character(account_id, &sample_character(account_id, "FileTester"))
                .expect("create character");
            (account_id, character_id)
        };

        let store = SqliteStore::open(&path).expect("reopen file store");
        assert_eq!(
            store.authenticate("filetester", "secret-pw").expect("auth"),
            Some(account_id)
        );
        let loaded = store
            .load_character(character_id)
            .expect("load")
            .expect("load exists");
        assert_eq!(loaded.name, "FileTester");
        assert_eq!(loaded.account_id, account_id);
        assert_eq!(loaded.level, 1);
        assert_eq!(loaded.world, 53);
        assert_eq!(loaded.x, 50432);
        assert_eq!(loaded.y, 100864);
        drop(store);
        cleanup(&path);
    }

    #[test]
    fn sqlite_migration_v1_to_v5() {
        let path =
            std::env::temp_dir().join(format!("jx-store-migrate-{}.sqlite", std::process::id()));
        let cleanup = |path: &Path| {
            let _ = fs::remove_file(path);
            let _ = fs::remove_file(format!("{}-wal", path.display()));
            let _ = fs::remove_file(format!("{}-shm", path.display()));
        };
        cleanup(&path);

        let (account_id, character_id) = {
            let conn = Connection::open(&path).expect("open raw connection");
            conn.execute_batch(SCHEMA_V1).expect("create v1 schema");
            conn.execute_batch("PRAGMA user_version = 1;")
                .expect("set user_version 1");
            let hash = hash_password("pw").expect("hash password");
            conn.execute(
                "INSERT INTO accounts (name, password_hash, created_at) VALUES (?1, ?2, ?3)",
                params!["migtester", hash, now_unix()],
            )
            .expect("insert account");
            let account_id = conn.last_insert_rowid();
            let now = now_unix();
            conn.execute(
                "INSERT INTO characters (account_id, name, series, level, exp, life, life_max, \
                 mana, mana_max, stamina, stamina_max, strength, dexterity, vitality, energy, \
                 attr_points, skill_points, cash, world, x, y, created_at, updated_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, \
                 ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23)",
                params![
                    account_id, "MigChar", 1, 3, 77, 90, 95, 40, 44, 80, 90, 21, 36, 22, 26, 4, 2,
                    321, 52, 12345, 67890, now, now
                ],
            )
            .expect("insert character");
            (account_id, conn.last_insert_rowid())
        };

        let store = SqliteStore::open(&path).expect("open migrates to v2");
        let loaded = store
            .load_character(character_id)
            .expect("load migrated")
            .expect("load exists");
        assert_eq!(loaded.account_id, account_id);
        assert_eq!(loaded.name, "MigChar");
        assert_eq!(loaded.series, 1);
        assert_eq!(loaded.level, 3);
        assert_eq!(loaded.exp, 77);
        assert_eq!(loaded.life, 90);
        assert_eq!(loaded.life_max, 95);
        assert_eq!(loaded.mana, 40);
        assert_eq!(loaded.mana_max, 44);
        assert_eq!(loaded.stamina, 80);
        assert_eq!(loaded.stamina_max, 90);
        assert_eq!(loaded.strength, 21);
        assert_eq!(loaded.dexterity, 36);
        assert_eq!(loaded.vitality, 22);
        assert_eq!(loaded.energy, 26);
        assert_eq!(loaded.attr_points, 4);
        assert_eq!(loaded.skill_points, 2);
        assert_eq!(loaded.cash, 321);
        assert_eq!(loaded.world, 52);
        assert_eq!(loaded.x, 12345);
        assert_eq!(loaded.y, 67890);
        assert!(loaded.skills.is_empty());
        assert!(loaded.bag.is_empty());
        assert_eq!(loaded.equipped.len(), EQUIP_SLOT_COUNT);
        assert!(loaded.equipped.iter().all(|item| item.is_none()));
        assert!(loaded.tasks.is_empty());
        assert!(loaded.event_items.is_empty());
        let version: i64 = {
            let conn = store.conn.lock().expect("lock conn");
            conn.query_row("PRAGMA user_version", [], |row| row.get(0))
                .expect("read user_version")
        };
        assert_eq!(version, 7);
        drop(store);

        let store = SqliteStore::open(&path).expect("second open is idempotent");
        assert!(store
            .load_character(character_id)
            .expect("reload")
            .is_some());
        drop(store);
        cleanup(&path);
    }

    #[test]
    fn sqlite_migration_v3_to_v5_preserves_data() {
        let path = std::env::temp_dir().join(format!(
            "jx-store-migrate-v3-{}.sqlite",
            std::process::id()
        ));
        let cleanup = |path: &Path| {
            let _ = fs::remove_file(path);
            let _ = fs::remove_file(format!("{}-wal", path.display()));
            let _ = fs::remove_file(format!("{}-shm", path.display()));
        };
        cleanup(&path);

        let mut expected = sample_character(0, "V3Hero");
        expected.series = 2;
        expected.level = 42;
        expected.exp = 123456;
        expected.life = 800;
        expected.life_max = 900;
        expected.mana = 300;
        expected.mana_max = 350;
        expected.stamina = 90;
        expected.stamina_max = 100;
        expected.strength = 60;
        expected.dexterity = 55;
        expected.vitality = 70;
        expected.energy = 45;
        expected.attr_points = 7;
        expected.skill_points = 3;
        expected.cash = 98765;
        expected.world = 25;
        expected.x = 40000;
        expected.y = 80000;
        expected.created_at = 1_700_000_000;
        expected.updated_at = 1_700_001_234;
        expected.skills = vec![
            PlayerSkill { id: 53, level: 5 },
            PlayerSkill { id: 54, level: 12 },
        ];
        expected.bag = vec![
            sample_item(1001, "Bag Sword", Vec::new()),
            sample_item(1002, "Bag Ring", Vec::new()),
        ];
        expected.equipped[0] = Some(sample_item(2001, "Worn Helm", Vec::new()));
        expected.equipped[3] = Some(sample_item(2002, "Worn Armor", Vec::new()));
        expected.tasks = HashMap::from([(7, 42), (11, 1)]);
        expected.event_items = HashMap::from([("lantern".to_string(), 3)]);
        expected.faction = "唐门".to_string();
        expected.camp = 3;
        expected.cur_camp = 2;
        expected.rank = 25;
        expected.sex = 1;
        expected.rev_world = 25;
        expected.rev_index = 6;

        let (account_id, character_id) = {
            let conn = Connection::open(&path).expect("open raw connection");
            conn.execute_batch(SCHEMA_V2).expect("create v2 base schema");
            for (name, def) in [
                ("faction", "TEXT NOT NULL DEFAULT ''"),
                ("camp", "INTEGER NOT NULL DEFAULT 0"),
                ("cur_camp", "INTEGER NOT NULL DEFAULT 0"),
                ("rank", "INTEGER NOT NULL DEFAULT 0"),
                ("sex", "INTEGER NOT NULL DEFAULT 0"),
                ("rev_world", "INTEGER NOT NULL DEFAULT 53"),
                ("rev_index", "INTEGER NOT NULL DEFAULT 0"),
            ] {
                conn.execute(
                    &format!("ALTER TABLE characters ADD COLUMN {name} {def}"),
                    [],
                )
                .expect("add v3 column");
            }
            conn.execute_batch("PRAGMA user_version = 3;")
                .expect("set user_version 3");
            let hash = hash_password("pw").expect("hash password");
            conn.execute(
                "INSERT INTO accounts (name, password_hash, created_at) VALUES (?1, ?2, ?3)",
                params!["v3tester", hash, 1_700_000_000i64],
            )
            .expect("insert account");
            let account_id = conn.last_insert_rowid();
            conn.execute(
                "INSERT INTO characters (account_id, name, series, level, exp, life, life_max, \
                 mana, mana_max, stamina, stamina_max, strength, dexterity, vitality, energy, \
                 attr_points, skill_points, cash, world, x, y, created_at, updated_at, \
                 skills, bag, equipped, tasks, event_items, \
                 faction, camp, cur_camp, rank, sex, rev_world, rev_index) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, \
                 ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, \
                 ?29, ?30, ?31, ?32, ?33, ?34, ?35)",
                params![
                    account_id,
                    expected.name,
                    expected.series,
                    expected.level,
                    expected.exp,
                    expected.life,
                    expected.life_max,
                    expected.mana,
                    expected.mana_max,
                    expected.stamina,
                    expected.stamina_max,
                    expected.strength,
                    expected.dexterity,
                    expected.vitality,
                    expected.energy,
                    expected.attr_points,
                    expected.skill_points,
                    expected.cash,
                    expected.world,
                    expected.x,
                    expected.y,
                    expected.created_at,
                    expected.updated_at,
                    to_json(&expected.skills).expect("skills json"),
                    to_json(&expected.bag).expect("bag json"),
                    to_json(&expected.equipped).expect("equipped json"),
                    to_json(&expected.tasks).expect("tasks json"),
                    to_json(&expected.event_items).expect("event_items json"),
                    expected.faction,
                    expected.camp,
                    expected.cur_camp,
                    expected.rank,
                    expected.sex,
                    expected.rev_world,
                    expected.rev_index,
                ],
            )
            .expect("insert character");
            let version: i64 = conn
                .query_row("PRAGMA user_version", [], |row| row.get(0))
                .expect("read user_version");
            assert_eq!(version, 3);
            let notes_table: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='personal_notes'",
                    [],
                    |row| row.get(0),
                )
                .expect("probe personal_notes");
            assert_eq!(notes_table, 0);
            (account_id, conn.last_insert_rowid())
        };
        expected.id = character_id;
        expected.account_id = account_id;

        let assert_migrated = |store: &SqliteStore| {
            let version: i64 = {
                let conn = store.conn.lock().expect("lock conn");
                conn.query_row("PRAGMA user_version", [], |row| row.get(0))
                    .expect("read user_version")
            };
            assert_eq!(version, 7);
            let (notes_table, notes_rows): (i64, i64) = {
                let conn = store.conn.lock().expect("lock conn");
                let table = conn
                    .query_row(
                        "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='personal_notes'",
                        [],
                        |row| row.get(0),
                    )
                    .expect("probe personal_notes");
                let rows = conn
                    .query_row("SELECT COUNT(*) FROM personal_notes", [], |row| row.get(0))
                    .expect("count personal_notes");
                (table, rows)
            };
            assert_eq!(notes_table, 1);
            assert_eq!(notes_rows, 0);
            assert_eq!(
                store.authenticate("v3tester", "pw").expect("auth"),
                Some(account_id)
            );
            let loaded = store
                .load_character(character_id)
                .expect("load migrated")
                .expect("character exists");
            assert_eq!(loaded, expected);
            assert_eq!(store.get_personal_notes(character_id).expect("notes"), "");
        };

        let store = SqliteStore::open(&path).expect("open migrates v3 to v5");
        assert_migrated(&store);
        store
            .set_personal_notes(character_id, "ghi chú sau migrate")
            .expect("write notes");
        drop(store);

        let store = SqliteStore::open(&path).expect("second open is idempotent");
        let loaded = store
            .load_character(character_id)
            .expect("reload")
            .expect("character still exists");
        assert_eq!(loaded, expected);
        assert_eq!(
            store.get_personal_notes(character_id).expect("notes"),
            "ghi chú sau migrate"
        );
        let version: i64 = {
            let conn = store.conn.lock().expect("lock conn");
            conn.query_row("PRAGMA user_version", [], |row| row.get(0))
                .expect("read user_version")
        };
        assert_eq!(version, 7);
        drop(store);
        cleanup(&path);
    }

    #[test]
    fn sqlite_migration_v4_to_v5_adds_return_columns_and_preserves_data() {
        let path = std::env::temp_dir().join(format!(
            "jx-store-migrate-v4-{}.sqlite",
            std::process::id()
        ));
        let cleanup = |path: &Path| {
            let _ = fs::remove_file(path);
            let _ = fs::remove_file(format!("{}-wal", path.display()));
            let _ = fs::remove_file(format!("{}-shm", path.display()));
        };
        cleanup(&path);

        let mut expected = sample_character(0, "V4Hero");
        expected.series = 3;
        expected.level = 31;
        expected.exp = 54321;
        expected.cash = 4242;
        expected.world = 25;
        expected.x = 127424;
        expected.y = 167520;
        expected.created_at = 1_700_000_000;
        expected.updated_at = 1_700_002_000;
        expected.skills = vec![PlayerSkill { id: 53, level: 3 }];
        expected.bag = vec![sample_item(1001, "Bag Sword", Vec::new())];
        expected.equipped[0] = Some(sample_item(2001, "Worn Helm", Vec::new()));
        expected.tasks = HashMap::from([(2, 10)]);
        expected.event_items = HashMap::from([("lantern".to_string(), 2)]);
        expected.faction = "唐门".to_string();
        expected.camp = 3;
        expected.cur_camp = 3;
        expected.rank = 25;
        expected.sex = 1;
        expected.rev_world = 25;
        expected.rev_index = 15;

        let (account_id, character_id) = {
            let conn = Connection::open(&path).expect("open raw connection");
            conn.execute_batch(SCHEMA_V2).expect("create v2 base schema");
            for (name, def) in [
                ("faction", "TEXT NOT NULL DEFAULT ''"),
                ("camp", "INTEGER NOT NULL DEFAULT 0"),
                ("cur_camp", "INTEGER NOT NULL DEFAULT 0"),
                ("rank", "INTEGER NOT NULL DEFAULT 0"),
                ("sex", "INTEGER NOT NULL DEFAULT 0"),
                ("rev_world", "INTEGER NOT NULL DEFAULT 53"),
                ("rev_index", "INTEGER NOT NULL DEFAULT 0"),
            ] {
                conn.execute(
                    &format!("ALTER TABLE characters ADD COLUMN {name} {def}"),
                    [],
                )
                .expect("add v3 column");
            }
            conn.execute_batch(SCHEMA_V4_NOTES).expect("create v4 notes");
            conn.execute_batch("PRAGMA user_version = 4;")
                .expect("set user_version 4");
            let hash = hash_password("pw").expect("hash password");
            conn.execute(
                "INSERT INTO accounts (name, password_hash, created_at) VALUES (?1, ?2, ?3)",
                params!["v4tester", hash, 1_700_000_000i64],
            )
            .expect("insert account");
            let account_id = conn.last_insert_rowid();
            conn.execute(
                "INSERT INTO characters (account_id, name, series, level, exp, life, life_max, \
                 mana, mana_max, stamina, stamina_max, strength, dexterity, vitality, energy, \
                 attr_points, skill_points, cash, world, x, y, created_at, updated_at, \
                 skills, bag, equipped, tasks, event_items, \
                 faction, camp, cur_camp, rank, sex, rev_world, rev_index) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, \
                 ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, \
                 ?29, ?30, ?31, ?32, ?33, ?34, ?35)",
                params![
                    account_id,
                    expected.name,
                    expected.series,
                    expected.level,
                    expected.exp,
                    expected.life,
                    expected.life_max,
                    expected.mana,
                    expected.mana_max,
                    expected.stamina,
                    expected.stamina_max,
                    expected.strength,
                    expected.dexterity,
                    expected.vitality,
                    expected.energy,
                    expected.attr_points,
                    expected.skill_points,
                    expected.cash,
                    expected.world,
                    expected.x,
                    expected.y,
                    expected.created_at,
                    expected.updated_at,
                    to_json(&expected.skills).expect("skills json"),
                    to_json(&expected.bag).expect("bag json"),
                    to_json(&expected.equipped).expect("equipped json"),
                    to_json(&expected.tasks).expect("tasks json"),
                    to_json(&expected.event_items).expect("event_items json"),
                    expected.faction,
                    expected.camp,
                    expected.cur_camp,
                    expected.rank,
                    expected.sex,
                    expected.rev_world,
                    expected.rev_index,
                ],
            )
            .expect("insert character");
            conn.execute(
                "INSERT INTO personal_notes (character_id, text) VALUES (?1, ?2)",
                params![conn.last_insert_rowid(), "ghi chú v4"],
            )
            .expect("insert note");
            let has_return: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM pragma_table_info('characters') WHERE name = 'return_world'",
                    [],
                    |row| row.get(0),
                )
                .expect("probe return_world");
            assert_eq!(has_return, 0);
            let id: i64 = conn
                .query_row("SELECT id FROM characters", [], |row| row.get(0))
                .expect("character id");
            (account_id, id)
        };
        expected.id = character_id;
        expected.account_id = account_id;

        let store = SqliteStore::open(&path).expect("open migrates v4 to v5");
        let version: i64 = {
            let conn = store.conn.lock().expect("lock conn");
            conn.query_row("PRAGMA user_version", [], |row| row.get(0))
                .expect("read user_version")
        };
        assert_eq!(version, 7);
        assert_eq!(
            store.authenticate("v4tester", "pw").expect("auth"),
            Some(account_id)
        );
        let loaded = store
            .load_character(character_id)
            .expect("load migrated")
            .expect("character exists");
        assert_eq!(loaded, expected);
        assert_eq!((loaded.return_world, loaded.return_x, loaded.return_y), (0, 0, 0));
        assert_eq!(store.get_personal_notes(character_id).expect("notes"), "ghi chú v4");

        let mut moved = loaded.clone();
        moved.world = 53;
        moved.x = 50432;
        moved.y = 100864;
        moved.return_world = 25;
        moved.return_x = 127424;
        moved.return_y = 167520;
        store.save_core(&moved).expect("save return point");
        drop(store);

        let store = SqliteStore::open(&path).expect("second open is idempotent");
        let reloaded = store
            .load_character(character_id)
            .expect("reload")
            .expect("character still exists");
        moved.updated_at = reloaded.updated_at;
        assert_eq!(reloaded, moved);
        assert_eq!(
            (reloaded.return_world, reloaded.return_x, reloaded.return_y),
            (25, 127424, 167520)
        );
        drop(store);
        cleanup(&path);
    }

    #[test]
    fn sqlite_migration_v5_to_v6_adds_lead_and_repute_columns_with_defaults() {
        let path = std::env::temp_dir().join(format!(
            "jx-store-migrate-v5-{}.sqlite",
            std::process::id()
        ));
        let cleanup = |path: &Path| {
            let _ = fs::remove_file(path);
            let _ = fs::remove_file(format!("{}-wal", path.display()));
            let _ = fs::remove_file(format!("{}-shm", path.display()));
        };
        cleanup(&path);

        let mut expected = sample_character(0, "V5Hero");
        expected.series = 2;
        expected.level = 22;
        expected.exp = 1234;
        expected.cash = 9001;
        expected.world = 44;
        expected.x = 31168;
        expected.y = 133472;
        expected.created_at = 1_700_000_000;
        expected.updated_at = 1_700_000_500;
        expected.skills = vec![PlayerSkill { id: 53, level: 2 }];
        expected.bag = vec![sample_item(3301, "V5 Armor", Vec::new())];
        expected.tasks = HashMap::from([(233, 4)]);
        expected.event_items = HashMap::from([("key".to_string(), 1)]);
        expected.faction = "宋".to_string();
        expected.camp = 1;
        expected.cur_camp = 1;
        expected.rank = 7;
        expected.sex = 1;
        expected.rev_world = 44;
        expected.rev_index = 49;
        expected.return_world = 44;
        expected.return_x = 28352;
        expected.return_y = 143968;

        let (account_id, character_id) = {
            let conn = Connection::open(&path).expect("open raw connection");
            conn.execute_batch(SCHEMA_V2).expect("create v2 base schema");
            for (name, def) in [
                ("faction", "TEXT NOT NULL DEFAULT ''"),
                ("camp", "INTEGER NOT NULL DEFAULT 0"),
                ("cur_camp", "INTEGER NOT NULL DEFAULT 0"),
                ("rank", "INTEGER NOT NULL DEFAULT 0"),
                ("sex", "INTEGER NOT NULL DEFAULT 0"),
                ("rev_world", "INTEGER NOT NULL DEFAULT 53"),
                ("rev_index", "INTEGER NOT NULL DEFAULT 0"),
                ("return_world", "INTEGER NOT NULL DEFAULT 0"),
                ("return_x", "INTEGER NOT NULL DEFAULT 0"),
                ("return_y", "INTEGER NOT NULL DEFAULT 0"),
            ] {
                conn.execute(
                    &format!("ALTER TABLE characters ADD COLUMN {name} {def}"),
                    [],
                )
                .expect("add v5 column");
            }
            conn.execute_batch(SCHEMA_V4_NOTES).expect("create notes table");
            conn.execute_batch("PRAGMA user_version = 5;")
                .expect("set user_version 5");
            let hash = hash_password("pw").expect("hash password");
            conn.execute(
                "INSERT INTO accounts (name, password_hash, created_at) VALUES (?1, ?2, ?3)",
                params!["v5tester", hash, 1_700_000_000i64],
            )
            .expect("insert account");
            let account_id = conn.last_insert_rowid();
            conn.execute(
                "INSERT INTO characters (account_id, name, series, level, exp, life, life_max, \
                 mana, mana_max, stamina, stamina_max, strength, dexterity, vitality, energy, \
                 attr_points, skill_points, cash, world, x, y, created_at, updated_at, \
                 skills, bag, equipped, tasks, event_items, \
                 faction, camp, cur_camp, rank, sex, rev_world, rev_index, \
                 return_world, return_x, return_y) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, \
                 ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, \
                 ?29, ?30, ?31, ?32, ?33, ?34, ?35, ?36, ?37, ?38)",
                params![
                    account_id,
                    expected.name,
                    expected.series,
                    expected.level,
                    expected.exp,
                    expected.life,
                    expected.life_max,
                    expected.mana,
                    expected.mana_max,
                    expected.stamina,
                    expected.stamina_max,
                    expected.strength,
                    expected.dexterity,
                    expected.vitality,
                    expected.energy,
                    expected.attr_points,
                    expected.skill_points,
                    expected.cash,
                    expected.world,
                    expected.x,
                    expected.y,
                    expected.created_at,
                    expected.updated_at,
                    to_json(&expected.skills).expect("skills json"),
                    to_json(&expected.bag).expect("bag json"),
                    to_json(&expected.equipped).expect("equipped json"),
                    to_json(&expected.tasks).expect("tasks json"),
                    to_json(&expected.event_items).expect("event_items json"),
                    expected.faction,
                    expected.camp,
                    expected.cur_camp,
                    expected.rank,
                    expected.sex,
                    expected.rev_world,
                    expected.rev_index,
                    expected.return_world,
                    expected.return_x,
                    expected.return_y,
                ],
            )
            .expect("insert character");
            for missing in ["lead_exp", "lead_level", "repute"] {
                let count: i64 = conn
                    .query_row(
                        "SELECT COUNT(*) FROM pragma_table_info('characters') WHERE name = ?1",
                        params![missing],
                        |row| row.get(0),
                    )
                    .expect("probe v6 column");
                assert_eq!(count, 0, "{missing} must not exist before migration");
            }
            let id: i64 = conn
                .query_row("SELECT id FROM characters", [], |row| row.get(0))
                .expect("character id");
            (account_id, id)
        };
        expected.id = character_id;
        expected.account_id = account_id;

        let store = SqliteStore::open(&path).expect("open migrates v5 to v6");
        let version: i64 = {
            let conn = store.conn.lock().expect("lock conn");
            conn.query_row("PRAGMA user_version", [], |row| row.get(0))
                .expect("read user_version")
        };
        assert_eq!(version, 7);
        let loaded = store
            .load_character(character_id)
            .expect("load migrated")
            .expect("character exists");
        assert_eq!(loaded, expected);
        assert_eq!(
            (loaded.lead_exp, loaded.lead_level, loaded.repute),
            (0, 1, 0),
            "v6 columns take their SQL defaults on existing rows"
        );
        assert_eq!(loaded.bag, expected.bag);
        assert_eq!(loaded.tasks, expected.tasks);
        drop(store);
        cleanup(&path);
    }

    #[test]
    fn sqlite_file_reopen_persists_non_default_lead_exp_level_repute_and_item() {
        let path = std::env::temp_dir().join(format!(
            "jx-store-v6-fields-{}.sqlite",
            std::process::id()
        ));
        let cleanup = |path: &Path| {
            let _ = fs::remove_file(path);
            let _ = fs::remove_file(format!("{}-wal", path.display()));
            let _ = fs::remove_file(format!("{}-shm", path.display()));
        };
        cleanup(&path);

        let mut expected = sample_character(0, "V6Fields");
        let item = sample_item(
            7788,
            "V6 Armor",
            vec![crate::item::MagicLine {
                attr_id: 85,
                val: 12,
            }],
        );
        expected.bag = vec![item.clone()];

        let character_id = {
            let store = SqliteStore::open(&path).expect("open file store");
            let account_id = store.create_account("v6fields", "pw").expect("account");
            expected.account_id = account_id;
            let character_id = store
                .create_character(account_id, &expected)
                .expect("create character");
            expected.id = character_id;
            let mut saved = expected.clone();
            saved.lead_exp = 4321;
            saved.lead_level = 7;
            saved.repute = 88;
            store.save_core(&saved).expect("save v6 fields");
            let loaded = store
                .load_character(character_id)
                .expect("load saved")
                .expect("row exists");
            assert_eq!(
                (loaded.lead_exp, loaded.lead_level, loaded.repute),
                (4321, 7, 88)
            );
            assert_eq!(loaded.bag, vec![item.clone()]);
            character_id
        };

        let store = SqliteStore::open(&path).expect("reopen file store");
        let loaded = store
            .load_character(character_id)
            .expect("load after reopen")
            .expect("row exists");
        assert_eq!(
            (loaded.lead_exp, loaded.lead_level, loaded.repute),
            (4321, 7, 88)
        );
        assert_eq!(loaded.bag, vec![item]);
        assert_eq!(loaded.name, "V6Fields");
        drop(store);
        cleanup(&path);
    }

    #[test]
    fn sqlite_file_reopen_persists_storage_items_and_money() {
        let path = std::env::temp_dir().join(format!(
            "jx-store-storage-reopen-{}.sqlite",
            std::process::id()
        ));
        let cleanup = |path: &Path| {
            let _ = fs::remove_file(path);
            let _ = fs::remove_file(format!("{}-wal", path.display()));
            let _ = fs::remove_file(format!("{}-shm", path.display()));
        };
        cleanup(&path);

        let mut expected = sample_character(0, "BoxKeeper");
        expected.storage = vec![
            sample_item(
                501,
                "箱中甲",
                vec![crate::item::MagicLine {
                    attr_id: 104,
                    val: 7,
                }],
            ),
            sample_item(502, "箱中匕", Vec::new()),
        ];
        expected.storage_cash = 12345;

        let character_id = {
            let store = SqliteStore::open(&path).expect("open file store");
            let account_id = store.create_account("boxfile", "pw").expect("account");
            expected.account_id = account_id;
            let character_id = store
                .create_character(account_id, &expected)
                .expect("create character");
            expected.id = character_id;
            store
                .save_core(&expected)
                .expect("save storage fields");
            let loaded = store
                .load_character(character_id)
                .expect("load saved")
                .expect("row exists");
            assert_eq!(loaded.storage, expected.storage);
            assert_eq!(loaded.storage_cash, 12345);
            character_id
        };

        let store = SqliteStore::open(&path).expect("reopen file store");
        let loaded = store
            .load_character(character_id)
            .expect("load after reopen")
            .expect("row exists");
        assert_eq!(loaded.storage, expected.storage);
        assert_eq!(loaded.storage_cash, 12345);
        assert_eq!(loaded.bag, expected.bag);
        drop(store);
        cleanup(&path);
    }

    #[test]
    fn sqlite_migration_v6_to_v7_adds_storage_with_empty_defaults() {
        let path = std::env::temp_dir().join(format!(
            "jx-store-migrate-v6-{}.sqlite",
            std::process::id()
        ));
        let cleanup = |path: &Path| {
            let _ = fs::remove_file(path);
            let _ = fs::remove_file(format!("{}-wal", path.display()));
            let _ = fs::remove_file(format!("{}-shm", path.display()));
        };
        cleanup(&path);

        let mut expected = sample_character(0, "V6Hero");
        expected.level = 12;
        expected.exp = 777;
        expected.cash = 4321;
        expected.world = 37;
        expected.x = 12345;
        expected.y = 67890;
        expected.bag = vec![sample_item(601, "V6 Bag", Vec::new())];
        expected.tasks = HashMap::from([(11, 1)]);
        expected.lead_exp = 99;
        expected.lead_level = 3;
        expected.repute = 12;
        expected.storage = Vec::new();
        expected.storage_cash = 0;

        let (account_id, character_id) = {
            let conn = Connection::open(&path).expect("open raw connection");
            conn.execute_batch(SCHEMA_V2).expect("create v2 base schema");
            for (name, def) in [
                ("faction", "TEXT NOT NULL DEFAULT ''"),
                ("camp", "INTEGER NOT NULL DEFAULT 0"),
                ("cur_camp", "INTEGER NOT NULL DEFAULT 0"),
                ("rank", "INTEGER NOT NULL DEFAULT 0"),
                ("sex", "INTEGER NOT NULL DEFAULT 0"),
                ("rev_world", "INTEGER NOT NULL DEFAULT 53"),
                ("rev_index", "INTEGER NOT NULL DEFAULT 0"),
                ("return_world", "INTEGER NOT NULL DEFAULT 0"),
                ("return_x", "INTEGER NOT NULL DEFAULT 0"),
                ("return_y", "INTEGER NOT NULL DEFAULT 0"),
                ("lead_exp", "INTEGER NOT NULL DEFAULT 0"),
                ("lead_level", "INTEGER NOT NULL DEFAULT 1"),
                ("repute", "INTEGER NOT NULL DEFAULT 0"),
            ] {
                conn.execute(
                    &format!("ALTER TABLE characters ADD COLUMN {name} {def}"),
                    [],
                )
                .expect("add v6 column");
            }
            conn.execute_batch(SCHEMA_V4_NOTES).expect("create notes table");
            conn.execute_batch("PRAGMA user_version = 6;")
                .expect("set user_version 6");
            let hash = hash_password("pw").expect("hash password");
            conn.execute(
                "INSERT INTO accounts (name, password_hash, created_at) VALUES (?1, ?2, ?3)",
                params!["v6tester", hash, 1_700_000_000i64],
            )
            .expect("insert account");
            let account_id = conn.last_insert_rowid();
            conn.execute(
                "INSERT INTO characters (account_id, name, series, level, exp, life, life_max, \
                 mana, mana_max, stamina, stamina_max, strength, dexterity, vitality, energy, \
                 attr_points, skill_points, cash, world, x, y, created_at, updated_at, \
                 skills, bag, equipped, tasks, event_items, \
                 faction, camp, cur_camp, rank, sex, rev_world, rev_index, \
                 return_world, return_x, return_y, lead_exp, lead_level, repute) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, \
                 ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, \
                 ?29, ?30, ?31, ?32, ?33, ?34, ?35, ?36, ?37, ?38, ?39, ?40, ?41)",
                params![
                    account_id,
                    expected.name,
                    expected.series,
                    expected.level,
                    expected.exp,
                    expected.life,
                    expected.life_max,
                    expected.mana,
                    expected.mana_max,
                    expected.stamina,
                    expected.stamina_max,
                    expected.strength,
                    expected.dexterity,
                    expected.vitality,
                    expected.energy,
                    expected.attr_points,
                    expected.skill_points,
                    expected.cash,
                    expected.world,
                    expected.x,
                    expected.y,
                    expected.created_at,
                    expected.updated_at,
                    to_json(&expected.skills).expect("skills json"),
                    to_json(&expected.bag).expect("bag json"),
                    to_json(&expected.equipped).expect("equipped json"),
                    to_json(&expected.tasks).expect("tasks json"),
                    to_json(&expected.event_items).expect("event_items json"),
                    expected.faction,
                    expected.camp,
                    expected.cur_camp,
                    expected.rank,
                    expected.sex,
                    expected.rev_world,
                    expected.rev_index,
                    expected.return_world,
                    expected.return_x,
                    expected.return_y,
                    expected.lead_exp,
                    expected.lead_level,
                    expected.repute,
                ],
            )
            .expect("insert character");
            for missing in ["storage", "storage_cash"] {
                let count: i64 = conn
                    .query_row(
                        "SELECT COUNT(*) FROM pragma_table_info('characters') WHERE name = ?1",
                        params![missing],
                        |row| row.get(0),
                    )
                    .expect("probe v7 column");
                assert_eq!(count, 0, "{missing} must not exist before migration");
            }
            let id: i64 = conn
                .query_row("SELECT id FROM characters", [], |row| row.get(0))
                .expect("character id");
            (account_id, id)
        };
        expected.id = character_id;
        expected.account_id = account_id;

        let store = SqliteStore::open(&path).expect("open migrates v6 to v7");
        let version: i64 = {
            let conn = store.conn.lock().expect("lock conn");
            conn.query_row("PRAGMA user_version", [], |row| row.get(0))
                .expect("read user_version")
        };
        assert_eq!(version, 7);
        let loaded = store
            .load_character(character_id)
            .expect("load migrated")
            .expect("character exists");
        assert_eq!(loaded, expected);
        assert!(loaded.storage.is_empty());
        assert_eq!(loaded.storage_cash, 0);

        let mut saved = loaded.clone();
        saved.storage = vec![sample_item(602, "V6 Box Item", Vec::new())];
        saved.storage_cash = 888;
        store.save_core(&saved).expect("save migrated storage");
        drop(store);

        let store = SqliteStore::open(&path).expect("second open is idempotent");
        let reloaded = store
            .load_character(character_id)
            .expect("reload")
            .expect("row exists");
        assert_eq!((reloaded.storage_cash, reloaded.lead_exp, reloaded.lead_level, reloaded.repute), (888, 99, 3, 12));
        assert_eq!(reloaded.storage.len(), 1);
        assert_eq!(reloaded.storage[0].uid, 602);
        assert_eq!(reloaded.bag.len(), 1);
        drop(store);
        cleanup(&path);
    }

    #[test]
    fn personal_notes_roundtrip_and_delete_cascade() {
        let store = SqliteStore::open_in_memory().unwrap();
        let account = store.create_account("notes", "pw").unwrap();
        let snap = sample_character(account, "NotesChar");
        let cid = store.create_character(account, &snap).unwrap();
        assert_eq!(store.get_personal_notes(cid).unwrap(), "");
        store.set_personal_notes(cid, "dòng một\ndòng hai").unwrap();
        assert_eq!(store.get_personal_notes(cid).unwrap(), "dòng một\ndòng hai");
        store.set_personal_notes(cid, "ghi đè").unwrap();
        assert_eq!(store.get_personal_notes(cid).unwrap(), "ghi đè");
        assert_eq!(store.get_personal_notes(cid + 100).unwrap(), "");
        assert!(store.delete_character(account, cid).unwrap());
        assert_eq!(store.get_personal_notes(cid).unwrap(), "");
        assert!(!store.delete_character(account, cid).unwrap());
    }

    #[test]
    fn invalid_columns_are_never_replaced_with_defaults() {
        let store = SqliteStore::open_in_memory().unwrap();
        let account = store.create_account("bad", "pw").unwrap();
        for (i, (column, raw)) in [
            ("tasks", "[1]"),
            ("event_items", "null"),
            ("skills", "invalid"),
            ("bag", "[{}]"),
            ("equipped", "[]"),
            (
                "equipped",
                "[null,null,null,null,null,null,null,null,null,null,null]",
            ),
        ]
        .iter()
        .enumerate()
        {
            let id = store
                .create_character(account, &sample_character(account, &format!("Test{i}")))
                .unwrap();
            let sql = format!("UPDATE characters SET {column}=?1 WHERE id=?2");
            store
                .lock()
                .unwrap()
                .execute(&sql, params![raw, id])
                .unwrap();
            assert!(store.load_character(id).is_err(), "{column}");
            let sql = format!("SELECT {column} FROM characters WHERE id=?1");
            let actual: String = store
                .lock()
                .unwrap()
                .query_row(&sql, [id], |r| r.get(0))
                .unwrap();
            assert_eq!(&actual, raw);
        }
    }

    #[test]
    fn migrates_existing_v2_rows_once() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(SCHEMA_V2).unwrap();
        conn.execute_batch("PRAGMA user_version=2;
            INSERT INTO accounts VALUES(1,'fixture','unused',0);
            INSERT INTO characters(account_id,name,life,life_max,mana,mana_max,stamina,stamina_max,
                strength,dexterity,vitality,energy,attr_points,skill_points,world,x,y,created_at,updated_at,tasks)
            VALUES(1,'Hero',41,41,38,38,100,100,20,35,20,25,0,0,53,50432,100864,0,0,'{\"7\":42}');").unwrap();
        init_schema(&mut conn).unwrap();
        init_schema(&mut conn).unwrap();
        let store = SqliteStore::from_connection(conn).unwrap();
        let mut row = store.load_character(1).unwrap().unwrap();
        assert_eq!(row.tasks[&7], 42);
        assert_eq!(row.faction, "");
        row.faction = "唐门".into();
        row.camp = 3;
        row.cur_camp = 2;
        row.rank = 25;
        row.sex = 1;
        row.rev_world = 25;
        row.rev_index = 6;
        assert_eq!((row.return_world, row.return_x, row.return_y), (0, 0, 0));
        row.return_world = 53;
        row.return_x = 50432;
        row.return_y = 100864;
        store.save_core(&row).unwrap();
        let saved = store.load_character(1).unwrap().unwrap();
        row.updated_at = saved.updated_at;
        assert_eq!(saved, row);
    }
}
