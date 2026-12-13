use std::collections::HashMap;
use std::fmt;
use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use argon2::password_hash::{PasswordHash, SaltString};
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use rusqlite::{params, Connection, OptionalExtension};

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
}

#[derive(Debug, Clone, PartialEq)]
pub struct CharacterSummary {
    pub id: i64,
    pub name: String,
    pub level: i32,
    pub world: i32,
    pub x: i32,
    pub y: i32,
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

fn row_to_character(row: &rusqlite::Row<'_>) -> rusqlite::Result<PersistedCharacter> {
    Ok(PersistedCharacter {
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
    })
}

fn init_schema(conn: &mut Connection) -> Result<(), StoreError> {
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(db_err)?;
    match version {
        0 => {
            let tx = conn.transaction().map_err(db_err)?;
            tx.execute_batch(SCHEMA_V1).map_err(db_err)?;
            tx.execute_batch("PRAGMA user_version = 1;")
                .map_err(db_err)?;
            tx.commit().map_err(db_err)?;
            Ok(())
        }
        1 => Ok(()),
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
                "SELECT id, name, level, world, x, y FROM characters \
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
        conn.execute(
            "INSERT INTO characters (account_id, name, series, level, exp, life, life_max, \
             mana, mana_max, stamina, stamina_max, strength, dexterity, vitality, energy, \
             attr_points, skill_points, cash, world, x, y, created_at, updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, \
             ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23)",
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
                now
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
attr_points, skill_points, cash, world, x, y, created_at, updated_at \
FROM characters WHERE id = ?1";
        conn.query_row(&sql, params![character_id], row_to_character)
            .optional()
            .map_err(db_err)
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
        let affected = conn
            .execute(
                "UPDATE characters SET account_id = ?1, name = ?2, series = ?3, level = ?4, \
                 exp = ?5, life = ?6, life_max = ?7, mana = ?8, mana_max = ?9, \
                 stamina = ?10, stamina_max = ?11, strength = ?12, dexterity = ?13, \
                 vitality = ?14, energy = ?15, attr_points = ?16, skill_points = ?17, \
                 cash = ?18, world = ?19, x = ?20, y = ?21, updated_at = ?22 WHERE id = ?23",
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
                    snap.id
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
}
