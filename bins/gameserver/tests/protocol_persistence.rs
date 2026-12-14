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
        if !line.starts_with("npc ") || !line.contains("梅花鹿") {
            continue;
        }
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 4 {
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
            .find(|line| line.ends_with(" 唐门侍卫"))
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
    let smith = npc_id_named(&npcs, " 铁匠").ok_or("Baling smith not found")?;
    let talk = a.command(&format!("talk {smith}"))?;
    assert!(
        talk.iter().any(|l| l.starts_with("dlg_opt 0 ")),
        "{talk:?}"
    );
    assert_eq!(a.command("buy 37 375")?, ["fail no_shop"]);
    let opened = a.command("choose 0")?;
    assert!(opened.iter().any(|l| l.starts_with("shop 37 ")), "{opened:?}");
    assert_eq!(opened.last().unwrap(), "ok choose");

    let cash_before = cash_of(&a.command("stats")?).ok_or("cash before")?;
    assert_eq!(cash_before, 100000);
    let bought = a.command("buy 37 375")?;
    assert_eq!(bought.last().unwrap(), "ok buy 375", "{bought:?}");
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
        .filter(|l| l.starts_with("npc ") && !l.ends_with(" 铁匠"))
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
