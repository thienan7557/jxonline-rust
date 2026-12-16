use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

struct ServerGuard {
    child: Child,
}

impl Drop for ServerGuard {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct TempDb {
    path: PathBuf,
}

impl TempDb {
    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        remove_db_files(&self.path);
    }
}

struct Client {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
}

impl Client {
    fn connect(port: u16, server: &mut ServerGuard) -> Result<Self, String> {
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            if let Some(status) = server
                .child
                .try_wait()
                .map_err(|e| format!("try_wait gameserver: {e}"))?
            {
                return Err(format!("gameserver exited early with {status}"));
            }
            match TcpStream::connect(("127.0.0.1", port)) {
                Ok(stream) => {
                    stream
                        .set_read_timeout(Some(Duration::from_secs(10)))
                        .map_err(|e| e.to_string())?;
                    let writer = stream.try_clone().map_err(|e| e.to_string())?;
                    return Ok(Self {
                        reader: BufReader::new(stream),
                        writer,
                    });
                }
                Err(e) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(250));
                    let _ = e;
                }
                Err(e) => return Err(format!("cannot connect to 127.0.0.1:{port}: {e}")),
            }
        }
    }

    fn command(&mut self, cmd: &str) -> Result<Vec<String>, String> {
        self.writer
            .write_all(cmd.as_bytes())
            .and_then(|()| self.writer.write_all(b"\n"))
            .and_then(|()| self.writer.flush())
            .map_err(|e| format!("send {cmd}: {e}"))?;
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut lines = Vec::new();
        for _ in 0..100 {
            if Instant::now() >= deadline {
                break;
            }
            let mut line = String::new();
            let n = self
                .reader
                .read_line(&mut line)
                .map_err(|e| format!("read after {cmd}: {e}"))?;
            if n == 0 {
                break;
            }
            let line = line.trim_end_matches(['\r', '\n']).to_string();
            let done =
                line.starts_with("ok") || line.starts_with("fail") || line.starts_with("bye");
            lines.push(line);
            if done {
                break;
            }
        }
        Ok(lines)
    }
}

fn start_server(data_root: &Path, db_path: &Path) -> Result<(ServerGuard, u16), String> {
    start_server_dev(data_root, db_path, true)
}

fn start_server_dev(
    data_root: &Path,
    db_path: &Path,
    dev: bool,
) -> Result<(ServerGuard, u16), String> {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_gameserver"));
    cmd.arg(data_root).arg("0").env("JX_DB_PATH", db_path);
    if dev {
        cmd.env("JX_DEV", "1");
    } else {
        cmd.env_remove("JX_DEV");
    }
    let mut child = cmd
        .env_remove("JX_GAME_ROOT")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("spawn gameserver: {e}"))?;
    let stdout = child.stdout.take().ok_or("gameserver stdout not piped")?;
    let guard = ServerGuard { child };
    let (tx, rx) = mpsc::channel::<u16>();
    std::thread::spawn(move || {
        let mut sent = false;
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            if !sent {
                if let Some(rest) = line.strip_prefix("listening ") {
                    if let Some(port) = rest.rsplit(':').next().and_then(|p| p.parse().ok()) {
                        sent = true;
                        let _ = tx.send(port);
                    }
                }
            }
        }
    });
    match rx.recv_timeout(Duration::from_secs(60)) {
        Ok(port) => Ok((guard, port)),
        Err(e) => Err(format!("gameserver did not report its port: {e}")),
    }
}

fn remove_db_files(path: &Path) {
    for suffix in ["", "-wal", "-shm"] {
        let _ = fs::remove_file(format!("{}{suffix}", path.display()));
    }
}

fn find_stat<'a>(lines: &'a [String], needle: &str) -> Option<&'a str> {
    lines
        .iter()
        .map(String::as_str)
        .find(|line| line.contains(needle))
}

fn find_deer(lines: &[String], target: (i32, i32)) -> Option<(u32, i32, i32)> {
    let mut best: Option<(u32, i32, i32, i64)> = None;
    for line in lines {
        if !line.starts_with("npc ") {
            continue;
        }
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 12 || fields[11] != "Hươu_đốm" {
            continue;
        }
        let Ok(id) = fields[1].parse::<u32>() else {
            continue;
        };
        let Ok(x) = fields[2].parse::<i32>() else {
            continue;
        };
        let Ok(y) = fields[3].parse::<i32>() else {
            continue;
        };
        let dist = (i64::from(target.0 - x)).pow(2) + (i64::from(target.1 - y)).pow(2);
        if best.is_none_or(|(_, _, _, d)| (x, y) == target || dist < d) {
            best = Some((id, x, y, dist));
        }
    }
    best.map(|(id, x, y, _)| (id, x, y))
}

fn stat_level_exp(lines: &[String]) -> Option<(i32, i32)> {
    let stat = lines.iter().find(|l| l.starts_with("stat "))?;
    let mut level = None;
    let mut exp = None;
    for tok in stat.split_whitespace() {
        if let Some(v) = tok.strip_prefix("level=") {
            level = v.parse().ok();
        } else if let Some(v) = tok.strip_prefix("exp=") {
            exp = v.parse().ok();
        }
    }
    Some((level?, exp?))
}

fn run_scenario(
    data_root: &Path,
    db_path: &Path,
    account: &str,
    char_name: &str,
) -> Result<(), String> {
    {
        let (mut server, port) = start_server(data_root, db_path)?;
        let mut client = Client::connect(port, &mut server)?;
        let reply = client.command(&format!("register {account} pw"))?;
        if reply != ["ok register"] {
            return Err(format!("register: {reply:?}"));
        }
        let reply = client.command(&format!("login {account} wrongpw"))?;
        if reply != ["fail password"] {
            return Err(format!("login wrong password: {reply:?}"));
        }
        let reply = client.command(&format!("login {account} pw"))?;
        if reply != ["ok"] {
            return Err(format!("login: {reply:?}"));
        }
        let reply = client.command(&format!("createchar {char_name}"))?;
        if reply.len() != 2
            || !reply[0].starts_with("char ")
            || !reply[0].contains(char_name)
            || !reply[1].starts_with("ok createchar")
        {
            return Err(format!("createchar: {reply:?}"));
        }
        let reply = client.command(&format!("selectchar {char_name}"))?;
        if reply.len() != 1 || !reply[0].starts_with(&format!("ok {char_name} 53 ")) {
            return Err(format!("selectchar: {reply:?}"));
        }
        let reply = client.command("addexp 500")?;
        match find_stat(&reply, "level=2") {
            Some(stat) if stat.contains("exp=400") && stat.contains("cash=50") => {}
            other => return Err(format!("addexp stat: {other:?} in {reply:?}")),
        }
        if !reply.last().is_some_and(|l| l.starts_with("ok addexp")) {
            return Err(format!("addexp terminator: {reply:?}"));
        }
        let reply = client.command("quit")?;
        if reply != ["bye"] {
            return Err(format!("quit: {reply:?}"));
        }
        drop(client);
        drop(server);
    }
    assert!(
        db_path.is_file(),
        "JX_DB_PATH db file not created: {}",
        db_path.display()
    );

    {
        let (mut server, port) = start_server(data_root, db_path)?;
        let mut client = Client::connect(port, &mut server)?;
        let reply = client.command(&format!("login {account} pw"))?;
        if reply != ["ok"] {
            return Err(format!("login after restart: {reply:?}"));
        }
        let reply = client.command("listchars")?;
        let listed = reply
            .iter()
            .any(|l| l.starts_with("char ") && l.contains(&format!("{char_name} 2 53")));
        if !listed || !reply.last().is_some_and(|l| l.starts_with("ok listchars")) {
            return Err(format!("listchars after restart: {reply:?}"));
        }
        let reply = client.command(&format!("selectchar {char_name}"))?;
        if reply.len() != 1 || !reply[0].starts_with(&format!("ok {char_name} 53 ")) {
            return Err(format!("selectchar after restart: {reply:?}"));
        }
        let reply = client.command("stats")?;
        match find_stat(&reply, "level=2") {
            Some(stat) if stat.contains("exp=400") && stat.contains("cash=50") => {}
            other => return Err(format!("stats after restart: {other:?} in {reply:?}")),
        }
        let reply = client.command("npcs 52148 97217 600")?;
        let (deer_id, deer_x, deer_y) =
            find_deer(&reply, (52148, 97217)).ok_or_else(|| format!("deer not found: {reply:?}"))?;
        let reply = client.command("move 51456 98816")?;
        if !reply.last().is_some_and(|l| l.starts_with("ok move")) {
            return Err(format!("move intermediate: {reply:?}"));
        }
        let reply = client.command(&format!("move {deer_x} {deer_y}"))?;
        if !reply.last().is_some_and(|l| l.starts_with("ok move")) {
            return Err(format!("move to deer: {reply:?}"));
        }
        let mut killed = false;
        let combat_start = Instant::now();
        let combat_deadline = combat_start + Duration::from_secs(10);
        let mut attempts = 0u32;
        for _ in 0..200 {
            if Instant::now() >= combat_deadline {
                return Err(format!(
                    "deer not killed within deadline after {attempts} attacks in {:?}",
                    combat_start.elapsed()
                ));
            }
            attempts += 1;
            let reply = client.command(&format!("attack {deer_id}"))?;
            if reply.iter().any(|l| l.starts_with("warp ")) {
                return Err(format!("died during combat: {reply:?}"));
            }
            if reply.iter().any(|l| l.starts_with("kill ")) {
                killed = true;
                break;
            }
            if reply.iter().any(|l| l == "fail dead") {
                break;
            }
            if reply.iter().any(|l| l.starts_with("miss ")) {
                std::thread::sleep(Duration::from_millis(60));
            }
        }
        if !killed {
            return Err(format!(
                "deer not killed after {attempts} attacks in {:?}",
                combat_start.elapsed()
            ));
        }
        let reply = client.command("stats")?;
        match stat_level_exp(&reply) {
            Some((level, exp)) if level > 2 || exp > 400 => {}
            other => return Err(format!("exp did not increase after kill: {other:?} in {reply:?}")),
        }
        let reply = client.command("quit")?;
        if reply != ["bye"] {
            return Err(format!("quit after restart: {reply:?}"));
        }
        drop(client);
        drop(server);
    }
    Ok(())
}

#[test]
fn protocol_persistence_survives_restart() {
    let data_root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    if !data_root.is_dir() {
        eprintln!("skipping: data server dir not found at {}", data_root.display());
        return;
    }
    let pid = std::process::id();
    let db_path = std::env::temp_dir().join(format!("jx-e2e-persist-{pid}.sqlite"));
    remove_db_files(&db_path);
    let db = TempDb { path: db_path };
    let account = format!("e2eacct{pid}");
    let char_name = format!("E2eChar{}", pid % 100000);
    let result = run_scenario(&data_root, db.path(), &account, &char_name);
    remove_db_files(db.path());
    if let Err(e) = result {
        panic!("{e}");
    }
}

#[test]
fn baling_npcs_reply_localizes_display_names_but_keeps_player_name() -> Result<(), String> {
    let (db, root) = fixture("vinpcnames");
    let (mut server, port) = start_server(&root, db.path())?;
    let mut a = Client::connect(port, &mut server)?;
    assert_eq!(a.command("register vinames pw")?, ["ok register"]);
    assert_eq!(a.command("login vinames pw")?, ["ok"]);
    let created = a.command("createchar 东北虎 1 0")?;
    assert!(created.last().is_some_and(|l| l.starts_with("ok createchar")), "{created:?}");
    assert_eq!(
        a.command("selectchar 东北虎")?,
        ["ok 东北虎 53 50432 100864"],
        "player name must not be translated"
    );

    let hunting = a.command("npcs 52148 97217 600 1200")?;
    let mut names = HashSet::new();
    for line in &hunting {
        if !line.starts_with("npc ") {
            continue;
        }
        let fields: Vec<&str> = line.split_whitespace().collect();
        assert!(fields.len() >= 12, "{line}");
        names.insert(fields[11].to_string());
        assert!(!contains_han(line), "npc name leaked Han: {line}");
        assert!(!line.ends_with(" 东北虎"), "player name leaked into npc list: {line}");
    }
    assert!(names.contains("Hươu_đốm"), "deer missing from {hunting:?}");
    assert!(names.contains("Heo_trắng"), "pig missing from {hunting:?}");

    let guard = a.command("npcs 51623 101582 600")?;
    assert!(
        guard
            .iter()
            .any(|line| line.starts_with("npc ") && line.ends_with(" Đường_Môn_Thị_Vệ")),
        "Tangmen guard talker name not localized: {guard:?}"
    );
    for line in &guard {
        if line.starts_with("npc ") {
            assert!(!contains_han(line), "talker name leaked Han: {line}");
        }
    }
    let listed = a.command("listchars")?;
    assert!(
        listed
            .iter()
            .any(|line| line.starts_with("char ") && line.split_whitespace().nth(2) == Some("东北虎")),
        "player name changed in listchars: {listed:?}"
    );
    assert_eq!(a.command("quit")?, ["bye"]);
    Ok(())
}

fn fixture(case: &str) -> (TempDb, PathBuf) {
    let path = std::env::temp_dir().join(format!("jx-{case}-{}.sqlite", std::process::id()));
    remove_db_files(&path);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    (TempDb { path }, root)
}

#[test]
fn faction_survives_logout_and_restart() -> Result<(), String> {
    let (db, root) = fixture("faction");
    {
        let (mut server, port) = start_server(&root, db.path())?;
        let mut client = Client::connect(port, &mut server)?;
        assert_eq!(client.command("register school pw")?, ["ok register"]);
        assert_eq!(client.command("login school pw")?, ["ok"]);
        client.command("createchar Hero")?;
        // Use the real Baling guard, without relying on filesystem-dependent NPC IDs.
        let conn = rusqlite::Connection::open(db.path()).unwrap();
        conn.execute("UPDATE characters SET level=10,x=51623,y=101582", [])
            .unwrap();
        assert_eq!(
            client.command("selectchar Hero")?,
            ["ok Hero 53 51623 101582"]
        );
        let npcs = client.command("npcs 51623 101582 600")?;
        let guard = npcs
            .iter()
            .find(|line| line.ends_with(" Đường_Môn_Thị_Vệ"))
            .expect("Tangmen guard");
        let id = guard.split_whitespace().nth(1).unwrap();
        client.command(&format!("talk {id}"))?;
        for _ in 0..3 {
            assert_eq!(client.command("choose 0")?.last().unwrap(), "ok choose");
        }
        conn.execute_batch(
            "CREATE TRIGGER refuse BEFORE UPDATE ON characters
            BEGIN SELECT RAISE(ABORT,'simulated failure'); END;",
        )
        .unwrap();
        assert_eq!(client.command("choose 0")?, ["fail save_failed"]);
        assert!(client.command("stats")?[0].contains("faction=none"));
        conn.execute_batch("DROP TRIGGER refuse").unwrap();
        let go = client.command("choose 0")?;
        assert_eq!(go.last().unwrap(), "ok choose");
        assert!(
            go.iter().any(|line| line == "warp 25 127424 167520"),
            "no warp to world 25: {go:?}"
        );
        assert!(client.command("stats")?[0].contains("faction=唐门"));
        assert_eq!(client.command("logout")?, ["ok logout"]);
        assert_eq!(client.command("listchars")?, ["fail login first"]);
    }
    let (mut server, port) = start_server(&root, db.path())?;
    let mut client = Client::connect(port, &mut server)?;
    assert_eq!(client.command("login school pw")?, ["ok"]);
    assert_eq!(
        client.command("selectchar Hero")?,
        ["ok Hero 25 127424 167520"]
    );
    assert!(client.command("stats")?[0].contains("faction=唐门"));
    assert_eq!(
        client
            .command("skills")?
            .iter()
            .filter(|s| s.starts_with("skill 45 "))
            .count(),
        1
    );
    assert_eq!(client.command("quit")?, ["bye"]);
    Ok(())
}

#[test]
fn dev_commands_rejected_without_jx_dev() -> Result<(), String> {
    let (db, root) = fixture("devoff");
    let (mut server, port) = start_server_dev(&root, db.path(), false)?;
    let mut a = Client::connect(port, &mut server)?;
    a.command("register nodev pw")?;
    assert_eq!(a.command("login nodev pw")?, ["ok"]);
    a.command("createchar Hero")?;
    assert_eq!(a.command("selectchar Hero")?, ["ok Hero 53 50432 100864"]);
    assert_eq!(a.command("addexp 500")?, ["fail dev_disabled"]);
    assert_eq!(a.command("openshop 10")?, ["fail dev_disabled"]);
    let stats = a.command("stats")?;
    assert!(stats[0].contains("level=1 exp=0") && stats[0].contains("cash=0"));
    assert_eq!(a.command("quit")?, ["bye"]);
    Ok(())
}

#[test]
fn concurrent_sessions_cannot_share_or_clear_a_role() -> Result<(), String> {
    let (db, root) = fixture("sessions");
    let (mut server, port) = start_server(&root, db.path())?;
    let mut a = Client::connect(port, &mut server)?;
    let mut b = Client::connect(port, &mut server)?;
    a.command("register shared pw")?;
    assert_eq!(a.command("login shared pw")?, ["ok"]);
    assert_eq!(b.command("login shared pw")?, ["ok"]);
    a.command("createchar Hero")?;
    assert_eq!(a.command("selectchar Hero")?, ["ok Hero 53 50432 100864"]);
    assert_eq!(b.command("enter Hero")?, ["fail already_online"]);
    assert_eq!(b.command("selectchar Hero")?, ["fail already_online"]);
    assert_eq!(b.command("stats")?, ["fail enter first"]);
    assert_eq!(b.command("quit")?, ["bye"]);
    let mut c = Client::connect(port, &mut server)?;
    assert_eq!(c.command("login shared pw")?, ["fail already_online"]);
    drop(c);
    assert_eq!(a.command("stats")?.last().unwrap(), "ok stats");
    assert_eq!(a.command("quit")?, ["bye"]);
    Ok(())
}

#[test]
fn failed_save_rolls_back_and_blocks_exit_until_recovery() -> Result<(), String> {
    let (db, root) = fixture("write");
    let (mut server, port) = start_server(&root, db.path())?;
    let mut a = Client::connect(port, &mut server)?;
    a.command("register save pw")?;
    a.command("login save pw")?;
    a.command("createchar Hero")?;
    a.command("createchar Other")?;
    let conn = rusqlite::Connection::open(db.path()).unwrap();
    conn.execute("UPDATE characters SET world=100 WHERE name='Hero'", [])
        .unwrap();
    assert_eq!(a.command("selectchar Hero")?, ["ok Hero 53 50432 100864"]);
    conn.execute_batch(
        "CREATE TRIGGER refuse BEFORE UPDATE ON characters
        BEGIN SELECT RAISE(ABORT,'simulated failure'); END;",
    )
    .unwrap();
    for cmd in ["addexp 500", "selectchar Other", "logout", "quit"] {
        assert_eq!(a.command(cmd)?, ["fail save_failed"], "{cmd}");
    }
    let stats = a.command("stats")?;
    assert!(stats[0].contains("level=1 exp=0") && stats[0].contains("cash=0"));
    conn.execute_batch("DROP TRIGGER refuse").unwrap();
    assert_eq!(a.command("addexp 500")?.last().unwrap(), "ok addexp 1");
    assert_eq!(a.command("quit")?, ["bye"]);
    let row: (i32, i32, i32, i32) = conn
        .query_row(
            "SELECT level,exp,cash,world FROM characters WHERE name='Hero'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    assert_eq!(row, (2, 400, 50, 53));
    Ok(())
}

#[test]
fn failed_item_transfers_and_disconnect_recover_without_duplicates() -> Result<(), String> {
    let (db, root) = fixture("items");
    let (mut server, port) = start_server(&root, db.path())?;
    let mut a = Client::connect(port, &mut server)?;
    a.command("register items pw")?;
    a.command("login items pw")?;
    a.command("createchar Hero")?;
    let conn = rusqlite::Connection::open(db.path()).unwrap();
    let item = serde_json::json!([{
        "uid": 77, "name":"Test", "detail":0, "particular":0, "series":0,
        "level":1, "req_level":1, "req_sex":null, "quality":0, "price":1,
        "icon":"test", "obj_idx":0, "min_dmg":0, "max_dmg":0, "defense":0, "magic":[]
    }]);
    conn.execute("UPDATE characters SET bag=?1", [item.to_string()])
        .unwrap();
    a.command("selectchar Hero")?;
    let refuse = "CREATE TRIGGER refuse BEFORE UPDATE ON characters
        BEGIN SELECT RAISE(ABORT,'simulated failure'); END;";
    conn.execute_batch(refuse).unwrap();
    assert_eq!(a.command("dropitem 77")?, ["fail save_failed"]);
    assert!(!a
        .command("npcs 50432 100864 600")?
        .iter()
        .any(|s| s.starts_with("drop ")));
    conn.execute_batch("DROP TRIGGER refuse").unwrap();
    assert_eq!(a.command("dropitem 77")?.last().unwrap(), "ok dropitem 77");
    let nearby = a.command("npcs 50432 100864 600")?;
    let drop_id = nearby
        .iter()
        .find(|s| s.starts_with("drop "))
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap();
    let pickup = format!("pickup {drop_id}");
    conn.execute_batch(refuse).unwrap();
    assert_eq!(a.command(&pickup)?, ["fail save_failed"]);
    conn.execute_batch("DROP TRIGGER refuse").unwrap();
    assert_eq!(a.command(&pickup)?.last().unwrap(), &format!("ok {pickup}"));
    assert_eq!(a.command(&pickup)?, ["fail no_drop"]);
    conn.execute_batch(refuse).unwrap();
    assert!(a
        .command("move 51456 98816")?
        .last()
        .unwrap()
        .starts_with("ok move "));
    assert_eq!(a.command("logout")?, ["fail save_failed"]);
    drop(a);
    let mut b = Client::connect(port, &mut server)?;
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        let reply = b.command("login items pw")?;
        if reply == ["fail save_failed"] {
            break;
        }
        assert_eq!(reply, ["fail already_online"]);
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(50));
    }
    conn.execute_batch("DROP TRIGGER refuse").unwrap();
    while b.command("login items pw")? != ["ok"] {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(b.command("selectchar Hero")?, ["ok Hero 53 51456 98816"]);
    assert_eq!(
        b.command("inv")?
            .iter()
            .filter(|s| s.starts_with("bag "))
            .count(),
        1
    );
    assert_eq!(b.command("quit")?, ["bye"]);
    Ok(())
}

fn npc_id_named(lines: &[String], suffix: &str) -> Option<String> {
    lines
        .iter()
        .find(|l| l.starts_with("npc ") && l.ends_with(suffix))
        .and_then(|l| l.split_whitespace().nth(1))
        .map(str::to_string)
}

fn cash_of(lines: &[String]) -> Option<i64> {
    lines
        .iter()
        .find(|l| l.starts_with("stat "))?
        .split_whitespace()
        .find_map(|t| t.strip_prefix("cash=")?.parse().ok())
}

#[test]
fn baling_smith_sale_via_real_npc_talk_without_jx_dev() -> Result<(), String> {
    let (db, root) = fixture("smithsale");
    let (mut server, port) = start_server_dev(&root, db.path(), false)?;
    let mut a = Client::connect(port, &mut server)?;
    a.command("register smith pw")?;
    assert_eq!(a.command("login smith pw")?, ["ok"]);
    a.command("createchar Hero")?;
    let conn = rusqlite::Connection::open(db.path()).unwrap();
    conn.execute(
        "UPDATE characters SET cash=100000,x=50756,y=100944",
        [],
    )
    .unwrap();
    a.command("selectchar Hero")?;
    assert_eq!(a.command("buy 37 375")?, ["fail no_shop"]);
    assert_eq!(a.command("sell 1")?, ["fail no_shop"]);
    assert_eq!(a.command("openshop 37")?, ["fail dev_disabled"]);

    let npcs = a.command("npcs 50756 100944 600")?;
    let smith = npc_id_named(&npcs, " Thợ_rèn").ok_or("Baling smith not found")?;
    let talk = a.command(&format!("talk {smith}"))?;
    assert!(
        talk.iter().any(|l| l.starts_with("dlg_opt 0 ")),
        "{talk:?}"
    );
    assert_eq!(a.command("buy 37 375")?, ["fail no_shop"]);
    let opened = a.command("choose 0")?;
    assert!(opened.iter().any(|l| l == "shop 37 6"), "{opened:?}");
    let goods: Vec<&str> = opened
        .iter()
        .filter_map(|l| l.strip_prefix("goods ")?.split_whitespace().next())
        .collect();
    assert_eq!(goods, ["0", "10", "20", "30", "40", "50"], "{opened:?}");
    assert_eq!(opened.last().unwrap(), "ok choose");
    assert_eq!(a.command("buy 37 375")?, ["fail no_goods"]);

    let cash_before = cash_of(&a.command("stats")?).ok_or("cash before")?;
    assert_eq!(cash_before, 100000);
    let bought = a.command("buy 37 0")?;
    assert_eq!(bought.last().unwrap(), "ok buy 0", "{bought:?}");
    let cash_after = cash_of(&bought).ok_or("cash after buy")?;
    assert!(cash_after < cash_before, "{cash_before} -> {cash_after}");
    let uid = bought
        .iter()
        .filter(|l| l.starts_with("bag "))
        .filter_map(|l| l.split_whitespace().nth(2))
        .next_back()
        .ok_or("bag uid")?
        .to_string();
    let sold = a.command(&format!("sell {uid}"))?;
    assert_eq!(sold.last().unwrap(), &format!("ok sell {uid}"), "{sold:?}");
    let cash_sold = cash_of(&sold).ok_or("cash after sell")?;
    assert!(cash_sold > cash_after && cash_sold < cash_before);

    let others: Vec<String> = npcs
        .iter()
        .filter(|l| l.starts_with("npc ") && !l.ends_with(" Thợ_rèn"))
        .filter_map(|l| l.split_whitespace().nth(1).map(str::to_string))
        .collect();
    let mut closed = false;
    for id in others {
        let reply = a.command(&format!("talk {id}"))?;
        if reply.last().is_some_and(|l| l == "ok talk")
            && reply.iter().any(|l| l.starts_with("dlg_text "))
            && !reply.iter().any(|l| l.starts_with("shop "))
        {
            closed = true;
            break;
        }
    }
    assert!(closed, "no non-shop NPC dialog reachable near the smith");
    assert_eq!(a.command("buy 37 375")?, ["fail no_shop"]);
    assert_eq!(a.command("quit")?, ["bye"]);
    Ok(())
}

#[test]
fn baling_pharmacy_talk_opens_real_potions_and_buy_puts_potion_in_bag() -> Result<(), String> {
    let (db, root) = fixture("pharmacysale");
    let (mut server, port) = start_server_dev(&root, db.path(), false)?;
    let mut a = Client::connect(port, &mut server)?;
    a.command("register pharm pw")?;
    assert_eq!(a.command("login pharm pw")?, ["ok"]);
    a.command("createchar Hero")?;
    let conn = rusqlite::Connection::open(db.path()).unwrap();
    conn.execute(
        "UPDATE characters SET cash=100000,world=53,x=51150,y=102713",
        [],
    )
    .unwrap();
    assert_eq!(a.command("selectchar Hero")?, ["ok Hero 53 51150 102713"]);

    let npcs = a.command("npcs 51150 102713 600")?;
    let healer = npc_id_named(&npcs, " Ngô_Thần_Y").ok_or("Baling pharmacy healer not found")?;
    let talk = a.command(&format!("talk {healer}"))?;
    assert!(
        talk.iter().any(|l| l.starts_with("dlg_opt 0 ")),
        "{talk:?}"
    );
    let opened = a.command("choose 0")?;
    assert!(opened.iter().any(|l| l == "shop 39 7"), "{opened:?}");
    let goods: Vec<&str> = opened
        .iter()
        .filter_map(|l| l.strip_prefix("goods ")?.split_whitespace().next())
        .collect();
    assert_eq!(
        goods,
        ["560", "561", "565", "566", "575", "580", "581"],
        "{opened:?}"
    );
    assert!(
        opened
            .iter()
            .any(|l| l.starts_with("goods 560 ") && l.contains("Kim_Sáng_Dược_(tiểu)")),
        "{opened:?}"
    );
    assert_eq!(opened.last().unwrap(), "ok choose");

    let cash_before = cash_of(&a.command("stats")?).ok_or("cash before")?;
    let bought = a.command("buy 39 561")?;
    assert_eq!(bought.last().unwrap(), "ok buy 561", "{bought:?}");
    let cash_after = cash_of(&bought).ok_or("cash after buy")?;
    assert_eq!(cash_before - cash_after, 100);
    let bag = bought
        .iter()
        .find(|l| l.starts_with("bag 0 "))
        .ok_or_else(|| format!("no bag line: {bought:?}"))?;
    let f: Vec<&str> = bag.split_whitespace().collect();
    assert_eq!((f[3], f[4], f[6], f[14]), ("0", "0", "2", "100"), "{bag}");
    assert_eq!(f[17], "Kim_Sáng_Dược_(trung)", "{bag}");
    assert!(
        !bag.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)),
        "bag line leaked Han: {bag}"
    );
    assert_eq!(a.command("quit")?, ["bye"]);
    Ok(())
}

#[test]
fn baling_new_faction_recruiters_are_met_in_the_booted_map_over_tcp() -> Result<(), String> {
    let (db, root) = fixture("balingrecruit");
    let (mut server, port) = start_server(&root, db.path())?;
    let mut a = Client::connect(port, &mut server)?;
    a.command("register recruit pw")?;
    for (name, series, x, y, npc_name, faction, warp) in [
        ("Shao", 0, 50936, 100144, " Thiếu_Lâm_La_Hán", "faction=少林派", Some(("warp 103 59040 95456", (103, 59040, 95456, "少林派", 103, 51)))),
        ("Wu", 1, 51891, 102620, " Ngũ_Độc_Tán_nhân", "faction=五毒教", Some(("warp 183 55872 85536", (183, 55872, 85536, "五毒教", 183, 70)))),
        ("Cui", 2, 50608, 102481, " Thúy_Yên_Hoa_Sứ", "faction=翠烟门", Some(("warp 154 12896 43552", (154, 12896, 43552, "翠烟门", 154, 61)))),
        ("Kun", 4, 50439, 100656, " Côn_Lôn_Hộ_Pháp", "faction=昆仑派", Some(("warp 131 50624 101600", (131, 50624, 101600, "昆仑派", 131, 57)))),
        ("Gai", 3, 51214, 99970, " Đệ_tử_Cái_Bang", "faction=丐帮", Some(("warp 115 48032 117504", (115, 48032, 117504, "丐帮", 115, 53)))),
    ] {
        assert_eq!(a.command("login recruit pw")?, ["ok"]);
        let created = a.command(&format!("createchar {name} {series} 0"))?;
        assert!(created.last().is_some_and(|l| l.starts_with("ok createchar")), "{created:?}");
        let conn = rusqlite::Connection::open(db.path()).unwrap();
        conn.execute(
            &format!("UPDATE characters SET level=10,world=53,x={x},y={y} WHERE name='{name}'"),
            [],
        )
        .unwrap();
        a.command(&format!("selectchar {name}"))?;
        let npcs = a.command(&format!("npcs {x} {y} 600"))?;
        let id = npc_id_named(&npcs, npc_name).ok_or_else(|| format!("{npc_name} missing: {npcs:?}"))?;
        let talk = a.command(&format!("talk {id}"))?;
        assert_eq!(talk.last().map(String::as_str), Some("ok talk"), "{talk:?}");
        assert!(talk.iter().any(|l| l.starts_with("dlg_text ")), "{talk:?}");
        let mut warps: Vec<String> = Vec::new();
        for _ in 0..8 {
            if a.command("stats")?[0].contains(faction) {
                break;
            }
            let step = a.command("choose 0")?;
            warps.extend(step.into_iter().filter(|l| l.starts_with("warp ")));
        }
        assert!(a.command("stats")?[0].contains(faction), "{name} did not join");
        match warp {
            Some((want, _)) => assert_eq!(warps, [want], "{name}: destination world is loaded, one warp expected"),
            None => assert!(warps.is_empty(), "{name}: destination world is not loaded, no warp expected: {warps:?}"),
        }
        assert_eq!(a.command("logout")?, ["ok logout"]);
        if let Some((_, (w, wx, wy, fac, rw, ri))) = warp {
            let conn = rusqlite::Connection::open(db.path()).unwrap();
            let row: (i32, i32, i32, String, i32, i32) = conn
                .query_row(
                    &format!("SELECT world,x,y,faction,rev_world,rev_index FROM characters WHERE name='{name}'"),
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
                )
                .unwrap();
            assert_eq!(row, (w, wx, wy, fac.to_string(), rw, ri), "{name}: persisted join + warp");
        }
    }
    assert_eq!(a.command("quit")?, ["bye"]);
    Ok(())
}

#[derive(Clone, Debug)]
struct CatalogTemplate {
    name: String,
    display_name: String,
    detail: u8,
    particular: u8,
    level: i32,
    req_level: i32,
    req_sex: Option<u8>,
    min_dmg: i32,
    max_dmg: i32,
    defense: i32,
}

fn load_catalog_templates(root: &Path) -> Result<Vec<CatalogTemplate>, String> {
    let data = jx_data::DataRoot::open(root).map_err(|e| format!("open data root: {e}"))?;
    let names_path = root
        .parent()
        .ok_or("data root has no parent")?
        .join("vi/item_names.tsv");
    let names_text = fs::read_to_string(&names_path)
        .map_err(|e| format!("read {}: {e}", names_path.display()))?;
    let mut item_names = HashMap::new();
    for line in names_text.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let Some((key, value)) = line.split_once('\t') else {
            continue;
        };
        item_names.insert(key.to_string(), value.trim().to_string());
    }
    let files: [(&str, u8); 10] = [
        (r"\settings\item\meleeweapon.txt", 0),
        (r"\settings\item\rangeweapon.txt", 1),
        (r"\settings\item\armor.txt", 2),
        (r"\settings\item\ring.txt", 3),
        (r"\settings\item\amulet.txt", 4),
        (r"\settings\item\boot.txt", 5),
        (r"\settings\item\belt.txt", 6),
        (r"\settings\item\helm.txt", 7),
        (r"\settings\item\cuff.txt", 8),
        (r"\settings\item\pendant.txt", 9),
    ];
    let mut out = Vec::new();
    for (vpath, default_detail) in files {
        let txt = data
            .read_text(vpath)
            .map_err(|e| format!("read {vpath}: {e}"))?;
        let tab = jx_data::TabFile::parse(&txt);
        for row in 2..=tab.height() {
            let name = tab.get(row, "名称").unwrap_or("").trim().to_string();
            if name.is_empty() {
                continue;
            }
            let detail = tab
                .get_int(row, "具体类别", default_detail as i32)
                .clamp(0, 9) as u8;
            let particular = tab.get_int(row, "详细类别", 0).clamp(0, 255) as u8;
            let level = tab.get_int(row, "等级", 1).clamp(1, 10);
            let (mut min_dmg, mut max_dmg, mut defense) = (0, 0, 0);
            for i in 1..=3 {
                let ty = tab.get_int(row, &format!("基础属性{i}类型"), 0);
                let vmin = tab.get_int(row, &format!("基础属性{i}最小值"), 0);
                let vmax = tab
                    .get_int(row, &format!("基础属性{i}最大值"), vmin)
                    .max(vmin);
                let avg = (vmin + vmax) / 2;
                match ty {
                    28 => min_dmg += avg.max(0),
                    29 => max_dmg += avg.max(0),
                    30 => defense += avg.max(0),
                    _ => {}
                }
            }
            if min_dmg > max_dmg {
                max_dmg = min_dmg;
            }
            let mut req_level = None;
            let mut req_sex = None;
            for i in 1..=6 {
                let ty = tab.get_int(row, &format!("需求属性{i}类型"), 0);
                let val = tab.get_int(row, &format!("需求属性{i}数值"), -1);
                match ty {
                    36 => req_level = Some(val.max(1)),
                    38 if val == 0 || val == 1 => req_sex = Some(val as u8),
                    _ => {}
                }
            }
            let req_level =
                req_level.unwrap_or_else(|| if level <= 1 { 1 } else { (level - 1) * 7 });
            let display_name = item_names
                .get(&name)
                .cloned()
                .ok_or_else(|| format!("item_names.tsv missing {name}"))?;
            out.push(CatalogTemplate {
                name,
                display_name,
                detail,
                particular,
                level,
                req_level,
                req_sex,
                min_dmg,
                max_dmg,
                defense,
            });
        }
    }
    Ok(out)
}

#[derive(Clone, Debug, PartialEq)]
struct ItemSnap {
    uid: u32,
    detail: u8,
    particular: u8,
    series: u8,
    level: i32,
    req_level: i32,
    req_sex: i32,
    quality: u8,
    active_count: u8,
    min_dmg: i32,
    max_dmg: i32,
    defense: i32,
    price: i32,
    magic: Vec<(u16, i32)>,
    name: String,
}

impl ItemSnap {
    fn same_identity(&self, other: &Self) -> bool {
        self.uid == other.uid
            && self.detail == other.detail
            && self.particular == other.particular
            && self.series == other.series
            && self.level == other.level
            && self.req_level == other.req_level
            && self.req_sex == other.req_sex
            && self.quality == other.quality
            && self.min_dmg == other.min_dmg
            && self.max_dmg == other.max_dmg
            && self.defense == other.defense
            && self.price == other.price
            && self.magic == other.magic
            && self.name == other.name
    }
}

fn parse_item_line(line: &str) -> Option<ItemSnap> {
    let t: Vec<&str> = line.split_whitespace().collect();
    if t.len() < 18 || (t[0] != "bag" && t[0] != "eq") {
        return None;
    }
    let magic = if t[15] == "none" {
        Vec::new()
    } else {
        let mut rows = Vec::new();
        for part in t[15].split(',') {
            let (attr, val) = part.split_once(':')?;
            rows.push((attr.parse().ok()?, val.parse().ok()?));
        }
        rows
    };
    Some(ItemSnap {
        uid: t[2].parse().ok()?,
        detail: t[3].parse().ok()?,
        particular: t[4].parse().ok()?,
        series: t[5].parse().ok()?,
        level: t[6].parse().ok()?,
        req_level: t[7].parse().ok()?,
        req_sex: t[8].parse().ok()?,
        quality: t[9].parse().ok()?,
        active_count: t[10].parse().ok()?,
        min_dmg: t[11].parse().ok()?,
        max_dmg: t[12].parse().ok()?,
        defense: t[13].parse().ok()?,
        price: t[14].parse().ok()?,
        magic,
        name: t[17].to_string(),
    })
}

fn stat_map(lines: &[String]) -> Option<HashMap<String, String>> {
    let line = lines.iter().find(|l| l.starts_with("stat "))?;
    Some(
        line.split_whitespace()
            .skip(1)
            .filter_map(|tok| tok.split_once('='))
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    )
}

fn stat_int(stats: &HashMap<String, String>, key: &str) -> Result<i32, String> {
    stats
        .get(key)
        .ok_or_else(|| format!("missing stat {key}"))?
        .parse()
        .map_err(|e| format!("bad stat {key}: {e}"))
}

struct MonsterSnap {
    id: u32,
    x: i32,
    y: i32,
    level: i32,
    name: String,
}

fn parse_monsters(lines: &[String]) -> Vec<MonsterSnap> {
    lines
        .iter()
        .filter(|l| l.starts_with("npc "))
        .filter_map(|l| {
            let t: Vec<&str> = l.split_whitespace().collect();
            if t.len() < 12 || t[6] != "0" || t[10] == "dead" {
                return None;
            }
            Some(MonsterSnap {
                id: t[1].parse().ok()?,
                x: t[2].parse().ok()?,
                y: t[3].parse().ok()?,
                level: t[7].parse().ok()?,
                name: t[11].to_string(),
            })
        })
        .collect()
}

struct GroundDropSnap {
    id: u32,
    x: i32,
    y: i32,
    is_item: bool,
    item_level: i32,
    name: String,
}

fn parse_drops(lines: &[String]) -> Vec<GroundDropSnap> {
    lines
        .iter()
        .filter(|l| l.starts_with("drop "))
        .filter_map(|l| {
            let t: Vec<&str> = l.split_whitespace().collect();
            if t.len() < 5 {
                return None;
            }
            let is_item = t[4] == "item";
            let item_level = if is_item {
                t.get(7).and_then(|v| v.parse().ok()).unwrap_or(0)
            } else {
                0
            };
            let name = if is_item {
                t.get(8).copied().unwrap_or("").to_string()
            } else {
                String::new()
            };
            Some(GroundDropSnap {
                id: t[1].parse().ok()?,
                x: t[2].parse().ok()?,
                y: t[3].parse().ok()?,
                is_item,
                item_level,
                name,
            })
        })
        .collect()
}

fn expected_req_level(tpl: &CatalogTemplate, item: &ItemSnap) -> i32 {
    let mut req_level = tpl.req_level;
    for (idx, (attr, val)) in item.magic.iter().enumerate() {
        if idx % 2 == 0 && *attr == 42 {
            req_level = (req_level * (100 - *val).max(10) / 100).max(1);
        }
    }
    req_level
}

impl CatalogTemplate {
    fn protocol_name(&self) -> String {
        self.display_name.replace(' ', "_")
    }
}

fn find_catalog<'a>(
    catalog: &'a [CatalogTemplate],
    snap: &ItemSnap,
) -> Option<&'a CatalogTemplate> {
    catalog.iter().find(|t| {
        t.protocol_name() == snap.name
            && t.detail == snap.detail
            && t.particular == snap.particular
            && t.level == snap.level
    })
}

fn load_npc_exp_param(root: &Path, npc_name: &str) -> Result<i32, String> {
    let data = jx_data::DataRoot::open(root).map_err(|e| format!("open data root: {e}"))?;
    let txt = data
        .read_text(r"\settings\NpcS.txt")
        .map_err(|e| format!("read NpcS.txt: {e}"))?;
    let tab = jx_data::TabFile::parse(&txt);
    for row in 2..=tab.height() {
        if tab.get(row, "Name").unwrap_or("").trim() == npc_name {
            return Ok(tab.get_int(row, "ExpParam", 0));
        }
    }
    Err(format!("NpcS.txt has no row named {npc_name}"))
}

fn load_character_vitals(db_path: &Path, name: &str) -> Result<(i32, i32, i32), String> {
    let conn = rusqlite::Connection::open(db_path).map_err(|e| format!("open sqlite db: {e}"))?;
    conn.query_row(
        "SELECT life, mana, stamina FROM characters WHERE name=?1",
        [name],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )
    .map_err(|e| format!("query character vitals: {e}"))
}

#[test]
fn leveling_loop_kill_loot_equip_stats_and_relog() -> Result<(), String> {
    let (db, root) = fixture("leveling");
    let catalog = load_catalog_templates(&root)?;
    let account = "leveler";
    let char_name = "Hero";
    let (
        selected_uid,
        eq_before_quit,
        bag_before_quit,
        stats_before_quit,
        db_vitals,
        (hp_regen, mp_regen, sp_regen),
    ) = {
        let (mut server, port) = start_server_dev(&root, db.path(), false)?;
        let mut client = Client::connect(port, &mut server)?;
        assert_eq!(client.command(&format!("register {account} pw"))?, ["ok register"]);
        assert_eq!(client.command(&format!("login {account} pw"))?, ["ok"]);
        let created = client.command(&format!("createchar {char_name}"))?;
        if !created
            .last()
            .is_some_and(|l| l.starts_with("ok createchar"))
        {
            return Err(format!("createchar: {created:?}"));
        }
        assert_eq!(
            client.command(&format!("selectchar {char_name}"))?,
            ["ok Hero 53 50432 100864"]
        );
        let initial = stat_map(&client.command("stats")?).ok_or("initial stats")?;
        assert_eq!(stat_int(&initial, "level")?, 1);
        assert_eq!(stat_int(&initial, "exp")?, 0);
        assert_eq!(stat_int(&initial, "cash")?, 0);

        let moved = client.command("move 51456 98816")?;
        if !moved.last().is_some_and(|l| l.starts_with("ok move")) {
            return Err(format!("move intermediate: {moved:?}"));
        }
        let moved = client.command("move 52148 97217")?;
        if !moved.last().is_some_and(|l| l.starts_with("ok move")) {
            return Err(format!("move to hunting ground: {moved:?}"));
        }
        let mut pos = (52148i32, 97217i32);
        let mut current_stats = stat_map(&client.command("stats")?).ok_or("stats at ground")?;
        assert_eq!(stat_int(&current_stats, "fight")?, 1);

        let mut kills = 0u32;
        let mut seen_drops: HashSet<u32> = HashSet::new();
        let mut bag_uids: HashSet<u32> = HashSet::new();
        let mut selected: Option<ItemSnap> = None;
        let mut exp_before_first: Option<(i32, i32)> = None;
        let mut exp_checked = false;
        let mut first_item_kill = 0u32;
        let mut first_kill: Option<(String, i32)> = None;
        let deadline = Instant::now() + Duration::from_secs(90);

        while kills < 60 && !(selected.is_some() && bag_uids.len() >= 2) {
            if Instant::now() >= deadline {
                return Err(format!(
                    "hunting deadline after {kills} kills and {} bag items",
                    bag_uids.len()
                ));
            }
            let nearby = client.command(&format!("npcs {} {} 600 1200", pos.0, pos.1))?;
            let mut monsters: Vec<MonsterSnap> = parse_monsters(&nearby)
                .into_iter()
                .filter(|m| {
                    m.level <= 5
                        && matches!(m.name.as_str(), "Hươu_đốm" | "Heo_trắng" | "Kim_Miêu")
                })
                .collect();
            monsters.sort_by_key(|m| {
                i64::from(m.x - pos.0).pow(2) + i64::from(m.y - pos.1).pow(2)
            });
            let mut target = None;
            for m in monsters {
                if m.x == pos.0 && m.y == pos.1 {
                    target = Some(m);
                    break;
                }
                let mv = client.command(&format!("move {} {}", m.x, m.y))?;
                if mv.iter().any(|l| l.starts_with("warp ")) {
                    return Err(format!("died moving to monster {}: {mv:?}", m.id));
                }
                if mv.last().is_some_and(|l| l.starts_with("ok move")) {
                    pos = (m.x, m.y);
                    target = Some(m);
                    break;
                }
            }
            let Some(target) = target else {
                return Err(format!(
                    "no reachable low-level monster near {pos:?} after {kills} kills"
                ));
            };
            if exp_before_first.is_none() {
                let before = stat_map(&client.command("stats")?).ok_or("stats before kill")?;
                exp_before_first = Some((
                    stat_int(&before, "level")?,
                    stat_int(&before, "exp")?,
                ));
            }
            let mut killed = false;
            let mut gained = 0i32;
            let combat_start = Instant::now();
            for _ in 0..200 {
                if combat_start.elapsed() > Duration::from_secs(10) {
                    return Err(format!(
                        "monster {} not killed within deadline after {kills} kills",
                        target.id
                    ));
                }
                let reply = client.command(&format!("attack {}", target.id))?;
                if reply.iter().any(|l| l.starts_with("warp ")) {
                    return Err(format!(
                        "died fighting monster {}: {reply:?}",
                        target.id
                    ));
                }
                if let Some(line) = reply.iter().find(|l| l.starts_with("kill ")) {
                    let t: Vec<&str> = line.split_whitespace().collect();
                    gained = t
                        .get(2)
                        .and_then(|v| v.parse::<i32>().ok())
                        .unwrap_or(0);
                    killed = true;
                    break;
                }
                if reply.iter().any(|l| {
                    matches!(
                        l.as_str(),
                        "fail dead" | "fail no_npc" | "fail too_far" | "fail safe_zone"
                    )
                }) {
                    break;
                }
                if reply.iter().any(|l| l.starts_with("miss ")) {
                    std::thread::sleep(Duration::from_millis(60));
                }
                if let Some(fail) = reply
                    .iter()
                    .find(|l| *l == "fail" || l.starts_with("fail "))
                {
                    return Err(format!("attack {} failed: {fail:?} in {reply:?}", target.id));
                }
            }
            if !killed {
                continue;
            }
            kills += 1;
            if first_kill.is_none() {
                first_kill = Some((target.name.clone(), target.level));
            }
            current_stats = stat_map(&client.command("stats")?).ok_or("stats after kill")?;
            if !exp_checked {
                let (kill_name, kill_level) =
                    first_kill.clone().ok_or("first kill monster missing")?;
                let (lb, eb) = exp_before_first.ok_or("exp baseline")?;
                let la = stat_int(&current_stats, "level")?;
                let ea = stat_int(&current_stats, "exp")?;
                if gained <= 0 {
                    return Err(format!("kill reported no exp gain: {gained}"));
                }
                if !(la > lb || ea > eb) {
                    return Err(format!(
                        "exp did not increase after first kill: before {lb}/{eb}, after {la}/{ea}"
                    ));
                }
                if la == lb && ea != eb + gained {
                    return Err(format!(
                        "exp delta mismatch: before {eb}, gained {gained}, after {ea}"
                    ));
                }
                eprintln!(
                    "M3.2: first_kill monster={kill_name} level={kill_level} exp={eb}->{ea} gained={gained}"
                );
                let template_name = match kill_name.as_str() {
                    "Hươu_đốm" => "梅花鹿",
                    "Heo_trắng" => "白猪",
                    "Kim_Miêu" => "金猫",
                    _ => {
                        return Err(format!(
                            "unexpected first kill monster {kill_name:?}: no absolute EXP oracle"
                        ))
                    }
                };
                if kill_level > 10 {
                    return Err(format!("unexpected {kill_name} level {kill_level}"));
                }
                // NpcS.txt 梅花鹿/白猪/金猫 ExpParam (column "ExpParam") = 100;
                // standard.lua GetExp(level<=10) = 5*level+40;
                // npc exp = floor(ExpParam * base / 100), so level 1 => 45.
                let exp_param = load_npc_exp_param(&root, template_name)?;
                let expected_exp = exp_param * (5 * kill_level + 40) / 100;
                if la != lb || ea != eb + expected_exp {
                    return Err(format!(
                        "exp absolute mismatch for {kill_name} level {kill_level}: before {lb}/{eb}, after {la}/{ea}, expected exp +{expected_exp} (ExpParam={exp_param})"
                    ));
                }
                if kill_level == 1 && ea != 45 {
                    return Err(format!(
                        "exp after first {kill_name} kill {ea} != 45 (before {eb})"
                    ));
                }
                exp_checked = true;
            }
            let drop_lines = client.command(&format!("npcs {} {} 600 1200", pos.0, pos.1))?;
            for d in parse_drops(&drop_lines) {
                if !seen_drops.insert(d.id) {
                    continue;
                }
                if !d.is_item || bag_uids.len() >= 30 {
                    continue;
                }
                let tpl0 = catalog
                    .iter()
                    .find(|t| t.protocol_name() == d.name && t.level == d.item_level)
                    .ok_or_else(|| {
                        format!(
                            "ground item {} level {} not in catalog",
                            d.name, d.item_level
                        )
                    })?;
                let _ = tpl0;
                if d.x != pos.0 || d.y != pos.1 {
                    let mv = client.command(&format!("move {} {}", d.x, d.y))?;
                    if mv.last().is_some_and(|l| l.starts_with("ok move")) {
                        pos = (d.x, d.y);
                    }
                }
                let pickup = client.command(&format!("pickup {}", d.id))?;
                let expected_ok = format!("ok pickup {}", d.id);
                if pickup.last().map(String::as_str) != Some(expected_ok.as_str()) {
                    return Err(format!("pickup {}: {pickup:?}", d.id));
                }
                let bag_line = pickup
                    .iter()
                    .rev()
                    .find(|l| l.starts_with("bag "))
                    .ok_or_else(|| format!("pickup {} no bag line: {pickup:?}", d.id))?;
                let snap = parse_item_line(bag_line)
                    .ok_or_else(|| format!("bad bag line: {bag_line}"))?;
                if first_item_kill == 0 {
                    first_item_kill = kills;
                }
                if !bag_uids.insert(snap.uid) {
                    return Err(format!("duplicate bag uid {}: {pickup:?}", snap.uid));
                }
                let tpl = find_catalog(&catalog, &snap)
                    .ok_or_else(|| format!("dropped item not in catalog: {snap:?}"))?;
                let tpl_req_sex = tpl.req_sex.map(i32::from).unwrap_or(-1);
                if snap.req_sex != tpl_req_sex
                    || snap.min_dmg != tpl.min_dmg
                    || snap.max_dmg != tpl.max_dmg
                    || snap.defense != tpl.defense
                {
                    return Err(format!(
                        "item {} differs from catalog template {:?}: {:?}",
                        snap.name, tpl, snap
                    ));
                }
                let expected_req = expected_req_level(tpl, &snap);
                if snap.req_level != expected_req {
                    return Err(format!(
                        "item {} req_level {} != expected {}",
                        snap.name, snap.req_level, expected_req
                    ));
                }
                let expected_quality = if snap.magic.is_empty() { 0 } else { 1 };
                if snap.quality != expected_quality {
                    return Err(format!(
                        "item {} quality {} != {}",
                        snap.name, snap.quality, expected_quality
                    ));
                }
                let cur_level = stat_int(&current_stats, "level")?;
                let cur_sex = stat_int(&current_stats, "sex")?;
                let equippable =
                    snap.req_level <= cur_level && (snap.req_sex == -1 || snap.req_sex == cur_sex);
                let has_template_stat = match snap.detail {
                    0 | 1 => snap.min_dmg > 0 || snap.max_dmg > 0,
                    2 | 5 | 6 | 7 | 8 => snap.defense > 0,
                    _ => false,
                };
                if selected.is_none() && equippable && has_template_stat {
                    selected = Some(snap);
                }
            }
        }
        if !exp_checked {
            return Err(format!("no monster killed after {kills} kills"));
        }
        let selected = selected.ok_or_else(|| {
            format!(
                "no equippable template-stat item dropped after {kills} kills ({} bag items)",
                bag_uids.len()
            )
        })?;
        if bag_uids.len() < 2 {
            return Err(format!(
                "bag holds no second item after {kills} kills (uid {})",
                selected.uid
            ));
        }
        let stats_before_equip =
            stat_map(&client.command("stats")?).ok_or("stats before equip")?;
        let equip_reply = client.command(&format!("equip {}", selected.uid))?;
        let expected_equip = format!("ok equip {}", selected.uid);
        if equip_reply.last().map(String::as_str) != Some(expected_equip.as_str()) {
            return Err(format!("equip {}: {equip_reply:?}", selected.uid));
        }
        let stats_after_equip = stat_map(&equip_reply)
            .ok_or_else(|| format!("equip reply has no stat line: {equip_reply:?}"))?;
        let eq_line = equip_reply
            .iter()
            .find(|l| {
                l.starts_with("eq ")
                    && parse_item_line(l).is_some_and(|s| s.uid == selected.uid)
            })
            .ok_or_else(|| format!("equip reply missing eq line: {equip_reply:?}"))?;
        let eq_snap = parse_item_line(eq_line).ok_or("parse eq line")?;
        if !eq_snap.same_identity(&selected) {
            return Err(format!(
                "equipped item changed: bag {:?} vs eq {:?}",
                selected, eq_snap
            ));
        }
        let mut str_b = 0i32;
        let mut dex_b = 0i32;
        let mut dmg_pct = 0i32;
        let mut flat_dmg = 0i32;
        let mut def_pct = 0i32;
        let mut hp_regen = 0i32;
        let mut mp_regen = 0i32;
        let mut sp_regen = 0i32;
        for (idx, (attr, val)) in eq_snap.magic.iter().enumerate() {
            let active = if idx % 2 == 0 {
                true
            } else {
                (idx / 2) < eq_snap.active_count as usize
            };
            if !active {
                continue;
            }
            match *attr {
                88 => hp_regen += *val,
                92 => mp_regen += *val,
                96 => sp_regen += *val,
                97 => str_b += *val,
                98 => dex_b += *val,
                121..=125 => flat_dmg += *val,
                126 => dmg_pct += *val,
                150 => def_pct += *val,
                _ => {}
            }
        }
        let tpl = find_catalog(&catalog, &selected).ok_or("selected template missing")?;
        match selected.detail {
            2 | 5 | 6 | 7 | 8 => {
                if tpl.defense <= 0 {
                    return Err(format!("{} has no template defense", selected.name));
                }
                let base_dex = stat_int(&stats_before_equip, "dex")?;
                let expected_def =
                    (base_dex + dex_b) / 4 + (tpl.defense * (100 + def_pct) + 50) / 100;
                let before_def = stat_int(&stats_before_equip, "def")?;
                let after_def = stat_int(&stats_after_equip, "def")?;
                if after_def != expected_def || after_def <= before_def {
                    return Err(format!(
                        "def mismatch for {}: before {before_def}, after {after_def}, expected {expected_def}, template defense {}, magic {:?}, active {}",
                        selected.name, tpl.defense, eq_snap.magic, eq_snap.active_count
                    ));
                }
                if dex_b == 0 && def_pct == 0 {
                    assert_eq!(
                        after_def - before_def,
                        tpl.defense,
                        "armor delta mismatch for {}: before {before_def}, after {after_def}, template defense {}",
                        selected.name,
                        tpl.defense
                    );
                    eprintln!(
                        "M3.2: armor_delta={} template_def={} dex_b={} def_pct={}",
                        after_def - before_def,
                        tpl.defense,
                        dex_b,
                        def_pct
                    );
                }
                eprintln!(
                    "M3.2: armor={} template_def={} def={}->{}",
                    selected.name, tpl.defense, before_def, after_def
                );
            }
            0 | 1 => {
                if tpl.min_dmg <= 0 && tpl.max_dmg <= 0 {
                    return Err(format!("{} has no template damage", selected.name));
                }
                let base_str = stat_int(&stats_before_equip, "str")?;
                let base_dex = stat_int(&stats_before_equip, "dex")?;
                let stat_term = if selected.detail == 0 {
                    (base_str + str_b) / 5
                } else {
                    (base_dex + dex_b) / 5
                };
                let expected_min =
                    stat_term + (tpl.min_dmg * (100 + dmg_pct) + 50) / 100 + flat_dmg;
                let expected_max = stat_term
                    + (tpl.max_dmg.max(tpl.min_dmg) * (100 + dmg_pct) + 50) / 100
                    + flat_dmg;
                let before_min = stat_int(&stats_before_equip, "dmg")?;
                let before_max = stat_int(&stats_before_equip, "dmgmax")?;
                let after_min = stat_int(&stats_after_equip, "dmg")?;
                let after_max = stat_int(&stats_after_equip, "dmgmax")?;
                if after_min != expected_min
                    || after_max != expected_max
                    || after_max <= before_max
                {
                    return Err(format!(
                        "damage mismatch for {}: before {before_min}/{before_max}, after {after_min}/{after_max}, expected {expected_min}/{expected_max}, template {}/{}, magic {:?}, active {}",
                        selected.name, tpl.min_dmg, tpl.max_dmg, eq_snap.magic, eq_snap.active_count
                    ));
                }
                if str_b == 0 && dex_b == 0 && dmg_pct == 0 && flat_dmg == 0 {
                    let bare = base_str / 5 + 1;
                    assert_eq!(before_min, bare, "bare-hand min is str/5+1");
                    assert_eq!(before_max, bare, "bare-hand max is str/5+1");
                    assert_eq!(
                        after_min - before_min,
                        stat_term + tpl.min_dmg - bare,
                        "weapon min delta mismatch for {}: before {before_min}, after {after_min}, template min {}",
                        selected.name,
                        tpl.min_dmg
                    );
                    assert_eq!(
                        after_max - before_max,
                        stat_term + tpl.max_dmg.max(tpl.min_dmg) - bare,
                        "weapon max delta mismatch for {}: before {before_max}, after {after_max}, template max {}",
                        selected.name,
                        tpl.max_dmg.max(tpl.min_dmg)
                    );
                    eprintln!(
                        "M3.2: weapon_delta={}/{} template_dmg={}/{}",
                        after_min - before_min,
                        after_max - before_max,
                        tpl.min_dmg,
                        tpl.max_dmg.max(tpl.min_dmg)
                    );
                }
                eprintln!(
                    "M3.2: weapon={} template_dmg={}/{} dmg={}/{}->{}/{}",
                    selected.name,
                    tpl.min_dmg,
                    tpl.max_dmg,
                    before_min,
                    before_max,
                    after_min,
                    after_max
                );
            }
            other => return Err(format!("unexpected selected detail {other}")),
        }
        let inv_before = client.command("inv")?;
        let eq_before_quit: Vec<String> = inv_before
            .iter()
            .filter(|l| l.starts_with("eq "))
            .cloned()
            .collect();
        let bag_before_quit: Vec<String> = inv_before
            .iter()
            .filter(|l| l.starts_with("bag "))
            .cloned()
            .collect();
        if eq_before_quit.len() != 1 {
            return Err(format!("expected one equipped item: {eq_before_quit:?}"));
        }
        if bag_before_quit.is_empty() {
            return Err("bag empty after equip".to_string());
        }
        if !eq_before_quit
            .iter()
            .any(|l| parse_item_line(l).is_some_and(|s| s.uid == selected.uid))
        {
            return Err(format!(
                "equipped uid {} missing from inv: {inv_before:?}",
                selected.uid
            ));
        }
        let stats_before_quit =
            stat_map(&client.command("stats")?).ok_or("stats before quit")?;
        eprintln!(
            "M3.2: kills={kills} first_item_kill={first_item_kill} equipped_uid={} name={} detail={}",
            selected.uid, selected.name, selected.detail
        );
        assert_eq!(client.command("quit")?, ["bye"]);
        drop(client);
        drop(server);
        let db_vitals = load_character_vitals(db.path(), char_name)?;
        eprintln!(
            "M3.2: db_vitals name={char_name} life={} mana={} stamina={}",
            db_vitals.0, db_vitals.1, db_vitals.2
        );
        (
            selected.uid,
            eq_before_quit,
            bag_before_quit,
            stats_before_quit,
            db_vitals,
            (hp_regen, mp_regen, sp_regen),
        )
    };
    let (mut server, port) = start_server_dev(&root, db.path(), false)?;
    let mut client = Client::connect(port, &mut server)?;
    assert_eq!(client.command(&format!("login {account} pw"))?, ["ok"]);
    let selected = client.command(&format!("selectchar {char_name}"))?;
    if selected.len() != 1 || !selected[0].starts_with(&format!("ok {char_name} 53 ")) {
        return Err(format!("selectchar after relog: {selected:?}"));
    }
    let relog_observe_start = Instant::now();
    let inv_after = client.command("inv")?;
    let eq_after: Vec<String> = inv_after
        .iter()
        .filter(|l| l.starts_with("eq "))
        .cloned()
        .collect();
    let bag_after: Vec<String> = inv_after
        .iter()
        .filter(|l| l.starts_with("bag "))
        .cloned()
        .collect();
    if eq_after != eq_before_quit {
        return Err(format!(
            "equipment changed after relog: before {eq_before_quit:?}, after {eq_after:?}"
        ));
    }
    if bag_after != bag_before_quit {
        return Err(format!(
            "bag changed after relog: before {bag_before_quit:?}, after {bag_after:?}"
        ));
    }
    if !eq_after
        .iter()
        .any(|l| parse_item_line(l).is_some_and(|s| s.uid == selected_uid))
    {
        return Err(format!("uid {selected_uid} missing after relog: {inv_after:?}"));
    }
    let stats_after = stat_map(&client.command("stats")?).ok_or("stats after relog")?;
    let relog_observe_elapsed = relog_observe_start.elapsed();
    for key in [
        "series", "level", "exp", "next", "str", "dex", "vit", "eng", "attr", "spoint",
        "ws", "rs", "dmg", "dmgmax", "ar", "def", "rphy", "rcold", "rlight", "rfire",
        "rpois", "sex", "faction", "cash", "hpmax", "mpmax", "spmax",
    ] {
        if stats_before_quit.get(key) != stats_after.get(key) {
            return Err(format!(
                "stat {key} changed after relog: {:?} -> {:?}",
                stats_before_quit.get(key),
                stats_after.get(key)
            ));
        }
    }
    {
        let (db_life, db_mana, db_stamina) = db_vitals;
        let after_hp = stat_int(&stats_after, "hp")?;
        let after_mp = stat_int(&stats_after, "mp")?;
        let after_sp = stat_int(&stats_after, "sp")?;
        let hp_max = stat_int(&stats_after, "hpmax")?;
        let mp_max = stat_int(&stats_after, "mpmax")?;
        let sp_max = stat_int(&stats_after, "spmax")?;
        // listen.rs ticks every 55ms (18 FPS): tick_update every 10 frames (+2 stamina standing),
        // tick_regen every 20 frames (+1+regen hp/mp, +sp_regen sp). +2 frames/tick slack.
        let frames = i64::try_from(relog_observe_elapsed.as_millis() / 55).unwrap_or(i64::MAX) + 2;
        let max_regens = frames / 20 + 2;
        let max_updates = frames / 10 + 2;
        let hp_allow = max_regens * i64::from(1 + hp_regen.max(0));
        let mp_allow = max_regens * i64::from(1 + mp_regen.max(0));
        let sp_allow = max_updates * 2 + max_regens * i64::from(sp_regen.max(0));
        eprintln!(
            "M3.2: relog_vitals db_hp={db_life} after_hp={after_hp}/{hp_max} allow={hp_allow} db_mp={db_mana} after_mp={after_mp}/{mp_max} allow={mp_allow} db_sp={db_stamina} after_sp={after_sp}/{sp_max} allow={sp_allow} elapsed_ms={}",
            relog_observe_elapsed.as_millis()
        );
        let check = |label: &str, after: i32, saved: i32, actual_max: i32, allow: i64| -> Result<(), String> {
            let lo = i64::from(saved);
            let hi = (lo + allow).min(i64::from(actual_max));
            let after = i64::from(after);
            if after < lo || after > hi {
                return Err(format!(
                    "relog {label} out of recovery bound: saved {saved}, after {after}, actual_max {actual_max}, allowed [{lo}, {hi}]"
                ));
            }
            Ok(())
        };
        check("hp", after_hp, db_life, hp_max, hp_allow)?;
        check("mp", after_mp, db_mana, mp_max, mp_allow)?;
        check("sp", after_sp, db_stamina, sp_max, sp_allow)?;
    }
    assert_eq!(client.command("quit")?, ["bye"]);
    Ok(())
}

fn contains_han(text: &str) -> bool {
    text.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))
}

fn dlg_opt_index(lines: &[String], label: &str) -> Option<usize> {
    lines
        .iter()
        .filter_map(|l| l.strip_prefix("dlg_opt "))
        .find_map(|rest| {
            let (idx, text) = rest.split_once(' ')?;
            (text == label).then(|| idx.parse().ok())?
        })
}

fn warp_of(lines: &[String]) -> Option<(i32, i32, i32)> {
    let rest = lines.iter().find_map(|l| l.strip_prefix("warp "))?;
    let mut it = rest.split_whitespace().map(|v| v.parse::<i32>());
    Some((it.next()?.ok()?, it.next()?.ok()?, it.next()?.ok()?))
}

const CHENGDU_LANDING: (i32, i32) = (3193 * 32, 5192 * 32);
const JIANGJIN_LANDING: (i32, i32) = (3450 * 32, 6106 * 32);
const JIANGJIN_FERRYMAN: (i32, i32) = (107537, 201049);

fn chengdu_driver_id(client: &mut Client) -> Result<String, String> {
    let npcs = client.command(&format!("npcs {} {} 600", CHENGDU_LANDING.0, CHENGDU_LANDING.1))?;
    npc_id_named(&npcs, " Xa_phu").ok_or_else(|| format!("Chengdu driver not found: {npcs:?}"))
}

#[test]
fn chengdu_driver_pays_100_to_jiangjin_then_ferry_reaches_baling_over_real_npcs() -> Result<(), String> {
    let (db, root) = fixture("chengdudriver");
    let (mut server, port) = start_server_dev(&root, db.path(), false)?;
    let mut a = Client::connect(port, &mut server)?;
    a.command("register cd pw")?;
    assert_eq!(a.command("login cd pw")?, ["ok"]);
    a.command("createchar Hero")?;
    let conn = rusqlite::Connection::open(db.path()).unwrap();
    conn.execute(
        &format!(
            "UPDATE characters SET level=10,cash=1000,world=11,x={},y={}",
            CHENGDU_LANDING.0, CHENGDU_LANDING.1
        ),
        [],
    )
    .unwrap();
    assert_eq!(
        a.command("selectchar Hero")?,
        [format!("ok Hero 11 {} {}", CHENGDU_LANDING.0, CHENGDU_LANDING.1)]
    );

    let driver = chengdu_driver_id(&mut a)?;
    let talk = a.command(&format!("talk {driver}"))?;
    let stations = dlg_opt_index(&talk, "Những thành thị đã đi qua").ok_or_else(|| format!("{talk:?}"))?;
    assert!(dlg_opt_index(&talk, "Những nơi đã đi qua").is_some(), "{talk:?}");
    assert!(dlg_opt_index(&talk, "Trở lại địa điểm cũ").is_some(), "{talk:?}");
    assert!(!talk.iter().any(|l| l.starts_with("warp ")), "{talk:?}");

    let list = a.command(&format!("choose {stations}"))?;
    assert!(!list.iter().any(|l| l.starts_with("warp ")), "{list:?}");
    assert_eq!(cash_of(&a.command("stats")?), Some(1000));
    assert!(
        !list.iter().any(|l| l.contains("[-")),
        "unpriced route listed: {list:?}"
    );
    let to_jiangjin = dlg_opt_index(&list, "Giang Tân Thôn[100lượng]").ok_or_else(|| format!("{list:?}"))?;

    let go = a.command(&format!("choose {to_jiangjin}"))?;
    assert_eq!(go.last().unwrap(), "ok choose", "{go:?}");
    assert_eq!(warp_of(&go), Some((20, JIANGJIN_LANDING.0, JIANGJIN_LANDING.1)), "{go:?}");
    assert_eq!(cash_of(&a.command("stats")?), Some(900));
    let (world_id, cash): (i64, i64) = conn
        .query_row("SELECT world,cash FROM characters", [], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap();
    assert_eq!((world_id, cash), (20, 900));

    assert_eq!(a.command("logout")?, ["ok logout"]);
    conn.execute(
        &format!("UPDATE characters SET x={},y={}", JIANGJIN_FERRYMAN.0, JIANGJIN_FERRYMAN.1),
        [],
    )
    .unwrap();
    assert_eq!(a.command("login cd pw")?, ["ok"]);
    assert_eq!(
        a.command("selectchar Hero")?,
        [format!("ok Hero 20 {} {}", JIANGJIN_FERRYMAN.0, JIANGJIN_FERRYMAN.1)]
    );
    let npcs = a.command(&format!("npcs {} {} 600", JIANGJIN_FERRYMAN.0, JIANGJIN_FERRYMAN.1))?;
    let ferryman = npc_id_named(&npcs, " Thuyền_Phu").ok_or_else(|| format!("{npcs:?}"))?;
    let talk = a.command(&format!("talk {ferryman}"))?;
    let greeting = "dlg_text Phu thuyền: Muốn đi thuyền đến đâu vậy?";
    assert!(talk.iter().any(|l| l == greeting), "{talk:?}");
    for line in &talk {
        let shown = line.starts_with("dlg_text ") || line.starts_with("dlg_opt ") || line.starts_with("msg ");
        if shown {
            assert!(!contains_han(line), "Jiangjin ferryman talk leaked Han: {line:?}");
        }
    }
    let refuse = dlg_opt_index(&talk, "Không đi").ok_or_else(|| format!("{talk:?}"))?;
    let refused = a.command(&format!("choose {refuse}"))?;
    let cancel_reply = "dlg_text Phu thuyền: Không có bạc thì chẳng đi đâu được!";
    assert!(refused.iter().any(|l| l == cancel_reply), "{refused:?}");
    for line in &refused {
        let shown = line.starts_with("dlg_text ") || line.starts_with("dlg_opt ") || line.starts_with("msg ");
        if shown {
            assert!(!contains_han(line), "Jiangjin ferryman cancel leaked Han: {line:?}");
        }
    }
    let talk = a.command(&format!("talk {ferryman}"))?;
    let board = dlg_opt_index(&talk, "Đi thuyền").ok_or_else(|| format!("{talk:?}"))?;
    let list = a.command(&format!("choose {board}"))?;
    for line in &list {
        let shown = line.starts_with("dlg_text ") || line.starts_with("dlg_opt ") || line.starts_with("msg ");
        if shown {
            assert!(!contains_han(line), "Jiangjin wharf menu leaked Han: {line:?}");
        }
    }
    let to_baling = dlg_opt_index(&list, "Ba Lăng Huyện[400lượng]").ok_or_else(|| format!("{list:?}"))?;
    assert!(dlg_opt_index(&list, "Tương Dương Phủ[400lượng]").is_some(), "{list:?}");
    assert!(dlg_opt_index(&list, "Dương Châu Phủ[800lượng]").is_some(), "{list:?}");
    let go = a.command(&format!("choose {to_baling}"))?;
    assert_eq!(go.last().unwrap(), "ok choose", "{go:?}");
    let (w, x, y) = warp_of(&go).ok_or_else(|| format!("no warp: {go:?}"))?;
    assert!(
        (w, x, y) == (53, 1519 * 32, 2894 * 32) || (w, x, y) == (53, 1803 * 32, 3148 * 32),
        "{go:?}"
    );
    assert_eq!(cash_of(&a.command("stats")?), Some(500));
    let (world_id, cash): (i64, i64) = conn
        .query_row("SELECT world,cash FROM characters", [], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap();
    assert_eq!((world_id, cash), (53, 500));
    assert_eq!(a.command("quit")?, ["bye"]);
    Ok(())
}

#[test]
fn chengdu_driver_without_100_cash_neither_charges_nor_warps() -> Result<(), String> {
    let (db, root) = fixture("chengdupoor");
    let (mut server, port) = start_server_dev(&root, db.path(), false)?;
    let mut a = Client::connect(port, &mut server)?;
    a.command("register poor pw")?;
    assert_eq!(a.command("login poor pw")?, ["ok"]);
    a.command("createchar Hero")?;
    let conn = rusqlite::Connection::open(db.path()).unwrap();
    conn.execute(
        &format!(
            "UPDATE characters SET cash=99,world=11,x={},y={}",
            CHENGDU_LANDING.0, CHENGDU_LANDING.1
        ),
        [],
    )
    .unwrap();
    a.command("selectchar Hero")?;
    let driver = chengdu_driver_id(&mut a)?;
    let talk = a.command(&format!("talk {driver}"))?;
    let stations = dlg_opt_index(&talk, "Những thành thị đã đi qua").ok_or_else(|| format!("{talk:?}"))?;
    let list = a.command(&format!("choose {stations}"))?;
    let to_jiangjin = dlg_opt_index(&list, "Giang Tân Thôn[100lượng]").ok_or_else(|| format!("{list:?}"))?;
    let refused = a.command(&format!("choose {to_jiangjin}"))?;
    assert_eq!(refused.last().unwrap(), "ok choose", "{refused:?}");
    assert!(warp_of(&refused).is_none(), "{refused:?}");
    assert_eq!(cash_of(&a.command("stats")?), Some(99));
    let (world_id, x, y, cash): (i64, i64, i64, i64) = conn
        .query_row("SELECT world,x,y,cash FROM characters", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .unwrap();
    assert_eq!(
        (world_id, x, y, cash),
        (11, i64::from(CHENGDU_LANDING.0), i64::from(CHENGDU_LANDING.1), 99)
    );
    assert_eq!(a.command("quit")?, ["bye"]);
    Ok(())
}

const FENGXIANG_LANDING: (i32, i32) = (1557 * 32, 3112 * 32);
const DAOXIANG_LANDING: (i32, i32) = (1621 * 32, 3104 * 32);
const XIANGYANG_LANDING: (i32, i32) = (1592 * 32, 3377 * 32);
const BIENKINH_LANDING: (i32, i32) = (1598 * 32, 3000 * 32);

struct StationTrip {
    case: &'static str,
    start: (i32, i32, i32),
    driver_suffix: &'static str,
    stations_label: &'static str,
    destination_label: &'static str,
    fare: i64,
    arrival: (i32, i32, i32),
}

fn station_trip_over_protocol(trip: StationTrip) -> Result<(), String> {
    let (db, root) = fixture(trip.case);
    let (mut server, port) = start_server_dev(&root, db.path(), false)?;
    let mut a = Client::connect(port, &mut server)?;
    a.command("register trip pw")?;
    assert_eq!(a.command("login trip pw")?, ["ok"]);
    a.command("createchar Hero")?;
    let conn = rusqlite::Connection::open(db.path()).unwrap();
    let before: (String, i64, i64) = conn
        .query_row("SELECT faction,rev_world,rev_index FROM characters", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })
        .unwrap();
    let (sw, sx, sy) = trip.start;
    conn.execute(
        &format!("UPDATE characters SET level=10,cash=1000,world={sw},x={sx},y={sy}"),
        [],
    )
    .unwrap();
    assert_eq!(a.command("selectchar Hero")?, [format!("ok Hero {sw} {sx} {sy}")]);

    let npcs = a.command(&format!("npcs {sx} {sy} 600"))?;
    let driver = npc_id_named(&npcs, trip.driver_suffix).ok_or_else(|| format!("driver missing: {npcs:?}"))?;
    let talk = a.command(&format!("talk {driver}"))?;
    let stations = dlg_opt_index(&talk, trip.stations_label).ok_or_else(|| format!("{talk:?}"))?;
    let list = a.command(&format!("choose {stations}"))?;
    assert!(!list.iter().any(|l| l.starts_with("warp ")), "{list:?}");
    assert_eq!(cash_of(&a.command("stats")?), Some(1000));
    let target = dlg_opt_index(&list, trip.destination_label).ok_or_else(|| format!("{list:?}"))?;

    let go = a.command(&format!("choose {target}"))?;
    assert_eq!(go.last().unwrap(), "ok choose", "{go:?}");
    let (aw, ax, ay) = trip.arrival;
    assert_eq!(go.iter().filter(|l| l.starts_with("warp ")).count(), 1, "{go:?}");
    assert_eq!(warp_of(&go), Some((aw, ax, ay)), "{go:?}");
    assert_eq!(cash_of(&a.command("stats")?), Some(1000 - trip.fare));

    assert_eq!(a.command("logout")?, ["ok logout"]);
    let row: (i64, i64, i64, i64, String, i64, i64) = conn
        .query_row(
            "SELECT world,x,y,cash,faction,rev_world,rev_index FROM characters",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)),
        )
        .unwrap();
    assert_eq!(
        row,
        (
            i64::from(aw),
            i64::from(ax),
            i64::from(ay),
            1000 - trip.fare,
            before.0,
            before.1,
            before.2
        ),
        "world/position/cash change, faction and revive point do not"
    );
    assert_eq!(a.command("login trip pw")?, ["ok"]);
    assert_eq!(a.command("selectchar Hero")?, [format!("ok Hero {aw} {ax} {ay}")]);
    let stats = a.command("stats")?;
    assert_eq!(cash_of(&stats), Some(1000 - trip.fare));
    assert!(!a.command(&format!("npcs {ax} {ay} 600"))?.is_empty());
    assert_eq!(a.command("quit")?, ["bye"]);
    Ok(())
}

#[test]
fn chengdu_driver_takes_the_player_to_fengxiang_for_200_over_protocol() -> Result<(), String> {
    station_trip_over_protocol(StationTrip {
        case: "chengdu_fengxiang",
        start: (11, CHENGDU_LANDING.0, CHENGDU_LANDING.1),
        driver_suffix: " Xa_phu",
        stations_label: "Những thành thị đã đi qua",
        destination_label: "Phượng Tường Phủ[200lượng]",
        fare: 200,
        arrival: (1, FENGXIANG_LANDING.0, FENGXIANG_LANDING.1),
    })
}

#[test]
fn xiangyang_driver_takes_the_player_to_daoxiang_for_100_over_protocol() -> Result<(), String> {
    station_trip_over_protocol(StationTrip {
        case: "xiangyang_daoxiang",
        start: (78, XIANGYANG_LANDING.0, XIANGYANG_LANDING.1),
        driver_suffix: " Xa_phu",
        stations_label: "Thành đã đi qua",
        destination_label: "Đạo Hương Thôn[100lượng]",
        fare: 100,
        arrival: (101, DAOXIANG_LANDING.0, DAOXIANG_LANDING.1),
    })
}

#[test]
fn xiangyang_driver_takes_the_player_to_bien_kinh_for_200_over_protocol() -> Result<(), String> {
    station_trip_over_protocol(StationTrip {
        case: "xiangyang_bienkinh",
        start: (78, XIANGYANG_LANDING.0, XIANGYANG_LANDING.1),
        driver_suffix: " Xa_phu",
        stations_label: "Thành đã đi qua",
        destination_label: "Biện Kinh Phủ[200lượng]",
        fare: 200,
        arrival: (37, BIENKINH_LANDING.0, BIENKINH_LANDING.1),
    })
}

#[test]
fn jiangjin_driver_takes_the_player_to_bien_kinh_for_400_over_protocol() -> Result<(), String> {
    station_trip_over_protocol(StationTrip {
        case: "jiangjin_bienkinh",
        start: (20, JIANGJIN_LANDING.0, JIANGJIN_LANDING.1),
        driver_suffix: " Xa_phu",
        stations_label: "Thành đã đi qua",
        destination_label: "Biện Kinh Phủ[400lượng]",
        fare: 400,
        arrival: (37, BIENKINH_LANDING.0, BIENKINH_LANDING.1),
    })
}
