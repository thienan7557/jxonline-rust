#!/usr/bin/env python3
"""Full-parity manifest scanner (P0-tool).

Usage:
    JX_SERVER1_ROOT=/path/to/server1 JX_CLIENT_VLTK_ROOT=/path/to/Client_VLTK \
        python3 scripts/parity/scan.py [--out DIR] [--skip-external]

Reads (read-only):
  * repo side: git blobs of HEAD (never the working tree), so uncommitted edits
    of other workers do not change the result;
  * server1 (JX_SERVER1_ROOT): script/, settings/, maps/worldset.ini and the
    index pak/maps.pak.txt only. Root-level files and directories outside those
    are only listed (names/counts) and flagged secret=blocklist, never opened;
  * Client_VLTK (JX_CLIENT_VLTK_ROOT): headers/indexes of data/*.pak only.

Writes scripts.csv, functions.csv, settings.csv, worlds.csv (deterministic,
UTF-8, LF) into data/parity/ (default). CSVs only hold paths, classification,
short hashes and counts - never file content.

--check-blocklist: only verify that `git ls-files` contains no blocklisted
secret path (HIT = under data/server/, exit 1; WARN = name-only match elsewhere).

--skip-external: do not require the two env vars; only the repo side is
scanned and the output goes to data/parity/repo-only/ unless --out is given.
Without the flag a missing/invalid env var prints a warning and exits with 2.

Python 3 standard library only.
"""
import argparse
import collections
import csv
import difflib
import fnmatch
import hashlib
import os
import re
import struct
import subprocess
import sys
import unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))

TIERS = ["T1", "T2", "T3", "T4", "T5", "T6"]
T1_WORLDS = {53, 96, 98, 25, 29, 30, 31, 32, 33, 34, 35, 36, 70, 71, 73}
FORCE_T2_PREFIXES = ("西南北区/成都/成都", "西南北区/剑阁西南")
CHENGDU_PREFIXES = ("西南北区/成都", "西南北区/剑阁西南")
HOOK_TOPS = {"event", "vng_event", "activitysys", "sukien_nam"}
HOOK_INCLUDE_PREFIXES = ("script/event/", "script/vng_event/", "script/activitysys/", "script/sukien_nam/")

BLOCK_NAMES = {
    "serverlist.ini", "goc_serverlist.ini", "servercfg.ini", "servercf0.ini",
    "sysalarmconfig.ini", "package.ini", "antibotconfig.ini",
    "rolenamechangehis.ini", "accounts.txt",
}
BLOCK_GLOBS = ("serverlist*", "*.so", "*.so.*", "accounts*")
BLOCK_DIRS = {"worldrank", "logs"}
BLOCK_DISPLAY = [
    "Serverlist.ini", "goc_serverlist.ini", "servercfg.ini", "servercf0.ini",
    "sysalarmconfig.ini", "package.ini", "antibotconfig.ini",
    "rolenamechangehis.ini", "worldrank/", "Logs/", "*.so", "accounts*",
    "serverlist*",
]
ROOT_CLASSIFIED = {"script", "settings", "maps"}
ROOT_INDEX_ALLOW = {"pak/maps.pak.txt", "maps/worldset.ini", "settings/maplist.ini"}


def norm(rel):
    rel = unicodedata.normalize("NFC", rel.replace("\\", "/"))
    rel = re.sub(r"/+", "/", rel).lstrip("/")
    return rel.lower()


def nfc(rel):
    return unicodedata.normalize("NFC", rel.replace("\\", "/"))


def is_blocked(rel):
    n = norm(rel)
    parts = n.split("/")
    if any(p in BLOCK_DIRS for p in parts[:-1]):
        return True
    base = parts[-1]
    if base in BLOCK_NAMES:
        return True
    return any(fnmatch.fnmatch(base, g) for g in BLOCK_GLOBS)


def sha16(b):
    return hashlib.sha256(b).hexdigest()[:16]


def git(*args, **kw):
    return subprocess.run(["git", "-c", "core.quotepath=off"] + list(args), cwd=REPO,
                          capture_output=True, check=True, **kw).stdout


def head_blobs(prefix):
    out = git("ls-tree", "-r", "-z", "HEAD", prefix)
    entries = []
    for rec in out.split(b"\0"):
        if not rec:
            continue
        meta, path = rec.split(b"\t", 1)
        entries.append((path.decode("utf-8"), meta.split()[2].decode()))
    return entries


def read_blobs(shas):
    shas = sorted(set(shas))
    proc = subprocess.Popen(["git", "cat-file", "--batch"], cwd=REPO,
                            stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    data = {}
    for sha in shas:
        proc.stdin.write((sha + "\n").encode())
        proc.stdin.flush()
        header = proc.stdout.readline().split()
        size = int(header[2])
        data[sha] = proc.stdout.read(size)
        proc.stdout.read(1)
    proc.stdin.close()
    proc.wait()
    return data


def head_file(path):
    try:
        return git("show", "HEAD:" + path)
    except subprocess.CalledProcessError:
        return b""


def is_gbpair(a, b):
    return 0xA1 <= a <= 0xFE and 0xA1 <= b <= 0xFE


def classify_bytes(b):
    if not any(c >= 0x80 for c in b):
        return "ascii"
    try:
        s = b.decode("utf-8")
        if any(ord(ch) > 0x7F for ch in s):
            return "utf8"
    except UnicodeDecodeError:
        pass
    i, n = 0, len(b)
    gb = other = 0
    while i < n:
        c = b[i]
        if c < 0x80:
            i += 1
            continue
        if i + 1 < n and is_gbpair(c, b[i + 1]):
            gb += 1
            i += 2
        else:
            other += 1
            i += 1
    tot = gb + other
    if tot == 0:
        return "ascii"
    if other == 0 or other / tot < 0.05:
        return "gb"
    if gb / tot < 0.35:
        return "tcvn3"
    return "mixed"


KW = set("and break do else elseif end false for function if in local nil not or repeat return then true until while goto".split())
INC_TAIL = re.compile(rb"Include\s*\(\s*$")


def lex(b, gbk):
    out = bytearray()
    strings = []
    includes = []
    i, n = 0, len(b)
    while i < n:
        c = b[i]
        if c == 0x2D and b[i + 1:i + 2] == b"-":
            m = re.match(rb"--\[(=*)\[", b[i:i + 64])
            if m:
                close = b"]" + m.group(1) + b"]"
                j = b.find(close, i + m.end())
                i = n if j < 0 else j + len(close)
                out += b" "
                continue
            j = b.find(b"\n", i)
            i = n if j < 0 else j
            continue
        if c == 0x5B:
            m = re.match(rb"\[(=*)\[", b[i:i + 64])
            if m:
                close = b"]" + m.group(1) + b"]"
                j = b.find(close, i + m.end())
                end = n if j < 0 else j
                strings.append(b[i + m.end():end])
                if INC_TAIL.search(bytes(out[-40:])):
                    includes.append(b[i + m.end():end])
                i = n if j < 0 else j + len(close)
                out += b'""'
                continue
        if c in (0x22, 0x27):
            q = c
            j = i + 1
            buf = bytearray()
            while j < n:
                d = b[j]
                if gbk and 0x81 <= d <= 0xFE and j + 1 < n:
                    buf += b[j:j + 2]
                    j += 2
                    continue
                if d == 0x5C and j + 1 < n:
                    buf += b[j:j + 2]
                    j += 2
                    continue
                if d == q or d == 0x0A:
                    break
                buf.append(d)
                j += 1
            strings.append(bytes(buf))
            if INC_TAIL.search(bytes(out[-40:])):
                includes.append(bytes(buf))
            i = j + 1
            out += b'""'
            continue
        out.append(c)
        i += 1
    return bytes(out), strings, includes


CALL_RE = re.compile(rb"(?<![\w.:])([A-Za-z_][A-Za-z0-9_]*)\s*\(")
DEF_RE = re.compile(rb"\bfunction\s+([A-Za-z_][A-Za-z0-9_.:]*)\s*\(")
LOCALDEF_RE = re.compile(rb"\blocal\s+function\s+([A-Za-z_][A-Za-z0-9_]*)")
ASSIGNFN_RE = re.compile(rb"(?<![\w.:])([A-Za-z_][A-Za-z0-9_]*)\s*=\s*function\b")
TASK47_RE = re.compile(rb"\b(?:Get|Set)Task\s*\(\s*47\b")


def analyse(b):
    enc = classify_bytes(b)
    code, strings, raw_incs = lex(b, enc in ("gb", "mixed"))
    defs = set()
    for m in DEF_RE.finditer(code):
        name = m.group(1).decode()
        if "." in name or ":" in name:
            continue
        defs.add(name)
    defs |= {m.group(1).decode() for m in LOCALDEF_RE.finditer(code)}
    defs |= {m.group(1).decode() for m in ASSIGNFN_RE.finditer(code)}
    calls = {}
    for m in CALL_RE.finditer(code):
        name = m.group(1).decode()
        if name in KW:
            continue
        pre = code[max(0, m.start() - 10):m.start()]
        if re.search(rb"function\s*$", pre):
            continue
        calls[name] = calls.get(name, 0) + 1
    incs = [r.decode("gb18030", "replace").replace("\\\\", "\\") for r in raw_incs]
    return {"enc": enc, "code": code, "defs": defs, "calls": calls, "includes": incs,
            "task47": bool(TASK47_RE.search(code))}


def toks(code):
    return re.findall(rb"[A-Za-z_][A-Za-z0-9_]*|\d+|\S", code)


T3 = {0xA1: "Ă", 0xA2: "Â", 0xA3: "Ê", 0xA4: "Ô", 0xA5: "Ơ", 0xA6: "Ư", 0xA7: "Đ", 0xA8: "ă", 0xA9: "â", 0xAA: "ê", 0xAB: "ô", 0xAC: "ơ", 0xAD: "ư", 0xAE: "đ",
      0xB5: "à", 0xB6: "ả", 0xB7: "ã", 0xB8: "á", 0xB9: "ạ", 0xBB: "ằ", 0xBC: "ẳ", 0xBD: "ẵ", 0xBE: "ắ", 0xC6: "ặ", 0xC7: "ầ", 0xC8: "ẩ", 0xC9: "ẫ", 0xCA: "ấ", 0xCB: "ậ",
      0xCC: "è", 0xCE: "ẻ", 0xCF: "ẽ", 0xD0: "é", 0xD1: "ẹ", 0xD2: "ề", 0xD3: "ể", 0xD4: "ễ", 0xD5: "ế", 0xD6: "ệ", 0xD7: "ì", 0xD8: "ỉ", 0xDC: "ĩ", 0xDD: "í", 0xDE: "ị",
      0xDF: "ò", 0xE1: "ỏ", 0xE2: "õ", 0xE3: "ó", 0xE4: "ọ", 0xE5: "ồ", 0xE6: "ổ", 0xE7: "ỗ", 0xE8: "ố", 0xE9: "ộ", 0xEA: "ờ", 0xEB: "ở", 0xEC: "ỡ", 0xED: "ớ", 0xEE: "ợ",
      0xEF: "ù", 0xF1: "ủ", 0xF2: "ũ", 0xF3: "ú", 0xF4: "ụ", 0xF5: "ừ", 0xF6: "ử", 0xF7: "ữ", 0xF8: "ứ", 0xF9: "ự", 0xFA: "ỳ", 0xFB: "ỷ", 0xFC: "ỹ", 0xFD: "ý", 0xFE: "ỵ"}


def tcvn3(b):
    return "".join(T3.get(c, chr(c) if c < 0x80 else "?") for c in b).strip()


def file_id(path_bytes):
    i = 0
    idv = 0
    for c in path_bytes:
        i += 1
        if 65 <= c <= 90:
            c += 32
        s = c - 256 if c >= 128 else c
        term = (i * s) & 0xFFFFFFFF
        idv = ((idv + term) & 0xFFFFFFFF) % 0x8000000B
        idv = (idv * 0xFFFFFFEF) & 0xFFFFFFFF
    return idv ^ 0x12345678


def ini_raw(b):
    out = {}
    for line in b.split(b"\n"):
        line = line.strip(b"\r ")
        if b"=" in line and not line.startswith(b";"):
            k, v = line.split(b"=", 1)
            out[k.strip().lower()] = v.strip()
    return out


def worldset_ids(b):
    d = ini_raw(b)
    return [int(v) for k, v in d.items() if re.fullmatch(rb"world\d+", k) and v.strip().lstrip(b"-").isdigit()]


def contained_real(base, rel):
    raw = rel.replace("\\", "/")
    if "\0" in raw or raw.startswith("/") or any(p == ".." for p in raw.split("/")):
        raise RuntimeError("refusing unsafe path: " + rel)
    real_base = os.path.realpath(base)
    real = os.path.realpath(os.path.join(real_base, *[p for p in raw.split("/") if p not in ("", ".")]))
    if os.path.commonpath([real_base, real]) != real_base or real == real_base:
        raise RuntimeError("refusing path escaping its root: " + rel)
    return real_base, real


class Server1:
    DIR_ALLOW = ("script", "settings")

    def __init__(self, root):
        self.root = root

    def _guard(self, rel):
        raw = rel.replace("\\", "/")
        if "\0" in raw or raw.startswith("/") or any(p == ".." for p in raw.split("/")):
            raise RuntimeError("refusing unsafe path: " + rel)
        n = norm(rel)
        if n not in ROOT_INDEX_ALLOW and is_blocked(n):
            raise RuntimeError("refusing to open blocklisted path: " + rel)
        top = n.split("/")[0]
        if n in ROOT_INDEX_ALLOW:
            allowed_base = None
        elif n.startswith(tuple(d + "/" for d in self.DIR_ALLOW)):
            allowed_base = top
        else:
            raise RuntimeError("refusing to open unclassified server1 path: " + rel)
        real_root, real = contained_real(self.root, rel)
        if allowed_base is None:
            expect = os.path.join(real_root, *[p for p in raw.split("/") if p not in ("", ".")])
            if real != expect:
                raise RuntimeError("refusing allowlisted file resolving elsewhere: " + rel)
            return real
        sub_real = os.path.realpath(os.path.join(real_root, *[p for p in raw.split("/") if p not in ("", ".")][:1]))
        if os.path.commonpath([sub_real, real]) != sub_real or real == sub_real:
            raise RuntimeError("refusing symlink escaping allowlisted subtree: " + rel)
        real_rel = allowed_base + "/" + os.path.relpath(real, sub_real).replace(os.sep, "/")
        if is_blocked(real_rel):
            raise RuntimeError("refusing blocklisted real path: " + rel)
        return real

    def read(self, rel):
        real = self._guard(rel)
        with open(real, "rb") as f:
            return f.read()

    def walk(self, sub, exts=None):
        base = os.path.join(self.root, sub)
        for dp, dn, fn in os.walk(base):
            dn.sort()
            for f in sorted(fn):
                if f == ".DS_Store":
                    continue
                if exts and not f.lower().endswith(exts):
                    continue
                full = os.path.join(dp, f)
                yield os.path.relpath(full, base), os.path.relpath(full, self.root)


def write_csv(path, header, rows):
    with open(path, "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(header)
        for r in rows:
            w.writerow([r.get(h, "") for h in header])


def load_repo_rs():
    entries = [(p, s) for p, s in head_blobs("bins") + head_blobs("crates") if p.endswith(".rs")]
    blobs = read_blobs([s for _, s in entries])
    return {p: blobs[s].decode("utf-8", "replace") for p, s in entries}


def boot_and_test_green(rs):
    boot = rs.get("bins/gameserver/src/boot.rs", "")
    green_scripts, green_settings = set(), set()
    if "const BOOT_FILES" in boot:
        block = boot[boot.index("const BOOT_FILES"):]
        block = block[:block.index("];")]
        for lit in re.findall(r'r"([^"\n]+)"', block):
            n = norm(lit)
            if n.startswith("script/"):
                green_scripts.add(n[len("script/"):])
            elif n.startswith("settings/"):
                green_settings.add(n[len("settings/"):])
    green_suffix = set()
    for text in rs.values():
        if "#[cfg(test)]" not in text:
            continue
        t = text[text.index("#[cfg(test)]"):].replace("\\\\", "\\")
        for m in re.finditer(r"\\script\\([^\"\n]*?\.lua)", t):
            green_scripts.add(norm(m.group(1)))
        for m in re.finditer(r'ends_with\("([^"\n]*\.lua)"\)', t):
            green_suffix.add(norm(m.group(1)))
    return green_scripts, green_suffix, green_settings


def test_words(rs):
    out = {}
    for p, text in rs.items():
        if p.startswith("bins/gameserver/") and "#[cfg(test)]" in text:
            out[p] = set(re.findall(r"[A-Za-z_][A-Za-z0-9_]*", text[text.index("#[cfg(test)]"):]))
    return out


LUA54 = set("print tostring tonumber type pairs ipairs next error assert select setmetatable getmetatable rawget rawset rawequal rawlen pcall xpcall require dofile load loadfile collectgarbage".split())
LUA4 = set("getn tinsert tremove strsub strlen strfind strupper strlower strrep strchar strbyte format gsub random randomseed floor ceil mod abs max min sqrt sin cos tan asin acos atan atan2 exp log log10 deg rad frexp ldexp date time clock foreach foreachi call dostring tag settag newtag getglobal setglobal read write openfile closefile readfrom writeto appendto remove rename tmpname getenv execute exit sort unpack loadstring setlocale rawgettable rawsettable globals gcinfo seterrormethod getinfo getlocal setcallhook setlinehook".split())
GROUPS = [
    ("gm_admin", r"^(GM|Gm)|GM[A-Z]|Kick|Ban[A-Z]|^Ban$|Shutdown|ReLoad|Reload|ExeSQL|SQL|Exec(ute)?Script|DoScript|Debug|WriteLog|^Log|SetGlobal|Announce|Admin|Cheat|Freeze|Jail|Prison"),
    ("account_real_money", r"Account|Passw|ExtPoint|Ext[A-Z]|Coin|JinBi|Jinbi|KimBi|Recharge|Card|IBShop|Ib[A-Z]|Rmb|RMB|Paysys|PayPoint|Point2|CDKey|Gift[cC]ode|Vip|VIP|IP[A-Z]|GetIP|Mac[A-Z]"),
    ("network_interserver", r"Relay|Remote|Http|Socket|Gateway|Gc[A-Z]|GC[A-Z]|SendScript|GlobalExecute|Global(Exe|Exec)|ServerId|ServerName|Cross|Bishop|Goddess|Lead2|Send[A-Z].*Server|S2C|C2S|Ladder|Mail"),
    ("travel", r"Station|Wharf|WayPoint|Termini|Portal|NewWorld|SetPos|GetPos|WorldPos|SubWorld|RevPos|LogoutRV|Transfer|Teleport|Ride|Horse|Map[A-Z]|Map$|MapId|Fly|Goto|Trip"),
    ("mission_timer", r"Mission|Timer|MS[A-Z]|^MS|RestTime|GameOver|NextPlayer|Battle|Trigger|Schedule|Clock|Countdown|Delay|Tick|Time[A-Z]|Date"),
    ("economy_item", r"Cash|Pay|Earn|Money|Silver|Gold|Item|Sale|Shop|Price|Trade|Stall|Buy|Sell|Repair|Box|Goods|Equip|Award|Prize|Reward|Lottery|Bag|Room|Storage|Gem|Medicine"),
    ("skill_state", r"Magic|Skill|State|Buff|Cast|Missle|Missile|Damage|Attack|Defend|Resist|Fight|Pk|PK|Kill|Life|Mana|Stamina|Restore|Revive|Exp|Level|Attr|Prop|Lucky|Series|Faction|Camp|Rank|Title|Repute|Fu[Yy]uan|Leadership|Lead"),
    ("guild_team_social", r"Tong|Team|Party|Friend|Master|Apprentice|Shitu|Member|Leader|Captain|Union|Mate|Marry|Couple|Spouse|Relation"),
    ("chat_ui", r"Msg|Say|Talk|Chat|Channel|Broadcast|News|Notice|Dialog|Describe|Window|Ui[A-Z]|UI|Show|Open|Close|Input|Select|Tip"),
    ("npc_obj", r"Npc|NPC|Obj|Trap|Boss|Monster|Pet|Partner|Summon|Spawn|Revival"),
    ("task_data", r"Task|Byte|Bit|Value|Var|Flag|Data|Ini|Tab|File|Table|String|Str|Num|Rand|Random|Name|Sex|Player|Index|Count|Id$|ID"),
]
CURATED = {
    "gm": "GMMsg2Player GMTongDismiss GMTongAddMember GMCancleBoxPassword ReloadAllScript LoadScript RenameRole RenameTong CheckAccountGM CheckAccountMod LoginDelaySync KickOutSelf SaveNow",
    "code_exec": "DynamicExecute DynamicExecuteByPlayer CallPlayerFunction dostring call getglobal setglobal LG_ApplyDoScript",
    "filesystem_os": "File_Create IniFile_Save IniFile_SetData openfile closefile write read rename execute exit WriteGoldLog",
    "real_money_account": "GetExtPoint PayExtPoint AddExtPoint GetCashCoin PayCoin SendSpreaderCDKey checkPayCardTime GetPayTicket GetPayTicketCount GetIP GetBoxLockState OpenCardBack OpenCardsUi RemoveOpenCardUiItem",
    "interserver_relay": "RemoteExecute SendScriptData SendScriptDataToServer GetServerName TripC_GetServerCount TripC_GetServerName BT_SortLadder BT_BroadAllLadder BT_SortWorldLadder BT_SendLadderNo Ladder_NewLadder Ladder_GetLadderInfo Ladder_ClearLadder BotLadderClear BotLadderAdd BotLadderBroadcast AddGlobalNews AddGlobalCountNews",
}
DANGER_OF = {n: k for k, v in CURATED.items() for n in v.split()}
PREFIX_RELAY = ("LG_", "LGM_", "TONG_", "TONGM_", "Ladder_", "BT_")
INCLUDE_DEF = re.compile(r"^[a-z]+\d*(_\d+)?_(Default|UTask_\d+)$")
POLICY_EXCLUDE = {"execute", "exit", "openfile", "closefile", "write", "read", "rename"}


def group_of(name):
    for g, rx in GROUPS:
        if re.search(rx, name):
            return g
    return "other"


def policy_of(name, danger):
    if not danger:
        return ""
    if danger == "gm":
        return "jx-dev-only"
    if danger == "real_money_account":
        return "local-fake+jx-dev-only"
    if danger == "code_exec":
        return "script-dir-sandbox"
    if danger == "filesystem_os":
        if name in POLICY_EXCLUDE:
            return "exclude"
        if name == "WriteGoldLog":
            return "log-local"
        return "data-dir-sandbox"
    if danger == "interserver_relay":
        return "single-server-stub"
    return ""


def check_blocklist():
    tracked = [p for p in git("ls-files", "-z").decode("utf-8").split("\0") if p]
    hits = [p for p in tracked if p.startswith("data/server/") and is_blocked(p)]
    warns = [p for p in tracked if not p.startswith("data/server/") and is_blocked(p)]
    print("blocklist: %s" % ", ".join(BLOCK_DISPLAY))
    print("tracked files checked: %d" % len(tracked))
    print("HIT (server data tree, must be 0): %d" % len(hits))
    for p in hits:
        print("  HIT  " + p)
    print("WARN (name-only match outside data/server, review): %d" % len(warns))
    for p in warns:
        print("  WARN " + p)
    return 1 if hits else 0


def main():
    ap = argparse.ArgumentParser(description="Full-parity manifest scanner")
    ap.add_argument("--out", help="output directory (default data/parity)")
    ap.add_argument("--skip-external", action="store_true",
                    help="do not require JX_SERVER1_ROOT/JX_CLIENT_VLTK_ROOT; repo side only")
    ap.add_argument("--check-blocklist", action="store_true",
                    help="only check that git ls-files holds no blocklisted secret path, then exit")
    args = ap.parse_args()
    if args.check_blocklist:
        return check_blocklist()

    s1root = os.environ.get("JX_SERVER1_ROOT", "")
    clroot = os.environ.get("JX_CLIENT_VLTK_ROOT", "")
    external = not args.skip_external
    if external:
        bad = []
        if not s1root or not os.path.isdir(s1root):
            bad.append("JX_SERVER1_ROOT")
        if not clroot or not os.path.isdir(clroot):
            bad.append("JX_CLIENT_VLTK_ROOT")
        if bad:
            sys.stderr.write("WARNING: missing or invalid environment variable(s): %s\n"
                             "Set JX_SERVER1_ROOT (server1 root) and JX_CLIENT_VLTK_ROOT (Client_VLTK root), "
                             "or pass --skip-external to scan the repo side only.\n" % ", ".join(bad))
            return 2
    out_dir = args.out or os.path.join(REPO, "data", "parity" if external else os.path.join("parity", "repo-only"))
    os.makedirs(out_dir, exist_ok=True)
    s1 = Server1(s1root) if external else None

    rs = load_repo_rs()
    green_scripts, green_suffix, green_settings = boot_and_test_green(rs)
    twords = test_words(rs)

    # ---------------------------------------------------------------- scripts
    repo_sc = {}
    entries = head_blobs("data/server/script")
    blobs = read_blobs([s for _, s in entries])
    for path, sha in entries:
        if path.lower().endswith(".lua"):
            rel = path[len("data/server/script/"):]
            repo_sc[norm(rel)] = (nfc(rel), blobs[sha])
    s1_sc = {}
    if external:
        for rel_in, rel_root in s1.walk("script", (".lua",)):
            if is_blocked(rel_root):
                continue
            s1_sc[norm(rel_in)] = (nfc(rel_in), s1.read(rel_root))
    keys = sorted(set(repo_sc) | set(s1_sc))
    an = {}
    srows = {}
    for key in keys:
        r, s = repo_sc.get(key), s1_sc.get(key)
        ar = analyse(r[1]) if r else None
        a1 = analyse(s[1]) if s else None
        an[("repo", key)] = ar
        an[("s1", key)] = a1
        row = {"path": (s or r)[0], "enc_repo": ar["enc"] if ar else "", "enc_server1": a1["enc"] if a1 else "",
               "sha_repo": sha16(r[1]) if r else "", "sha_server1": sha16(s[1]) if s else "",
               "detail": "", "token_ratio": ""}
        if r and s:
            if r[1] == s[1]:
                row["class"] = "identical"
            else:
                row["class"] = "same-path-different"
                cr = re.sub(rb"\s+", b" ", ar["code"]).strip()
                cs = re.sub(rb"\s+", b" ", a1["code"]).strip()
                if cr == cs:
                    row["detail"], ratio = "text_only", 1.0
                else:
                    tr, ts = toks(cr)[:20000], toks(cs)[:20000]
                    ratio = difflib.SequenceMatcher(None, tr, ts, autojunk=False).ratio()
                    row["detail"] = "similar" if ratio >= 0.7 else ("partial" if ratio >= 0.3 else "rewritten")
                row["token_ratio"] = "%.3f" % ratio
        elif s:
            row["class"] = "only-server1"
        else:
            row["class"] = "only-repo"
        srows[key] = row

    # ------------------------------------------------------------------ maps
    repo_ws = worldset_ids(head_file("data/server/maps/WorldSet.ini"))
    repo_ml = ini_raw(head_file("data/server/settings/MapList.ini"))
    if external:
        s1_ws = worldset_ids(s1.read("maps/worldset.ini"))
        s1_ml = ini_raw(s1.read("settings/maplist.ini"))
    else:
        s1_ws, s1_ml = [], {}
    ml = s1_ml if s1_ml else repo_ml

    ml_ids = sorted(int(k) for k in ml if k.isdigit())
    wid_path = {}
    path_first = {}
    level_of_id = {}
    for wid in ml_ids:
        k = str(wid).encode()
        pb = ml[k]
        p = pb.decode("gb18030", "replace")
        wid_path[wid] = p
        np_ = norm(p)
        path_first.setdefault(np_, wid)
        drop = (ml.get(k + b"_normaldroprate") or b"").decode("gb18030", "replace")
        lv = re.findall(r"(\d+)", os.path.basename(drop.replace("\\", "/")))
        level_of_id[wid] = int(lv[0]) if lv else -1
    lv_path = {p: level_of_id[w] for p, w in path_first.items()}
    parent_min = collections.defaultdict(lambda: 999)
    for p, l in lv_path.items():
        if l > 0:
            par = p.rsplit("/", 1)[0]
            parent_min[par] = min(parent_min[par], l)

    def tier_of_map(p, wid):
        if wid in T1_WORLDS:
            return "T1"
        if p.startswith("特殊用地") or p.startswith("rongyuxitong"):
            return "T6"
        if p in {norm(x) for x in FORCE_T2_PREFIXES}:
            return "T2"
        l = lv_path.get(p, -1)
        if l < 0:
            l = parent_min.get(p.rsplit("/", 1)[0], 999)
            if l == 999:
                l = 10
        if l <= 20:
            return "T2"
        if l <= 40:
            return "T3"
        if l <= 60:
            return "T4"
        return "T5"

    map_tier = {p: tier_of_map(p, w) for p, w in path_first.items()}
    parents = collections.defaultdict(list)
    for p, t in map_tier.items():
        if p.count("/") >= 2:
            parents[p.rsplit("/", 1)[0]].append(t)

    def script_tier(k):
        best = None
        for p, t in map_tier.items():
            if k.startswith(p + "/") and (best is None or len(p) > len(best[0])):
                best = (p, t)
        if best:
            return best[1], best[0]
        for par, ts in sorted(parents.items()):
            if k.startswith(par + "/"):
                return min(ts, key=TIERS.index), par
        return None, None

    tier, anchor = {}, {}
    for k in keys:
        t, a = script_tier(k)
        if t:
            tier[k], anchor[k] = t, a

    def version_of(k):
        cls = srows[k]["class"]
        if cls in ("only-server1",):
            return an[("s1", k)]
        return an[("repo", k)] or an[("s1", k)]

    def includes_of(k):
        out = []
        a = version_of(k)
        for inc in a["includes"] if a else []:
            p = norm(inc)
            if p.startswith("script/"):
                p = p[7:]
            else:
                p = norm(k.rsplit("/", 1)[0] + "/" + p)
            if p in srows:
                out.append(p)
        return out

    for t in TIERS:
        frontier = [k for k, v in tier.items() if v == t]
        while frontier:
            nxt = []
            for k in frontier:
                for inc in includes_of(k):
                    if inc not in tier:
                        tier[inc] = t
                        anchor[inc] = "include-closure"
                        nxt.append(inc)
            frontier = nxt
    for k in keys:
        if k not in tier:
            tier[k] = "T6"
            anchor[k] = "system/unanchored:" + (k.split("/")[0] if "/" in k else "(root)")

    # --------------------------------------------------------------- functions
    lua_vm = rs.get("bins/gameserver/src/lua_vm.rs", "")
    registered, prelude_names = {}, set()
    if "fn register_jx_api" in lua_vm:
        blk = lua_vm[lua_vm.index("fn register_jx_api"):]
        blk = blk[:blk.index("\n}\n")]
        registered = dict(re.findall(r'\("([A-Za-z0-9_]+)",\s*(cb_[a-z0-9_]+)\)', blk))
    if "LUA4_PRELUDE" in lua_vm:
        pre = lua_vm[lua_vm.index("LUA4_PRELUDE"):]
        pre = pre[:pre.index('"#;')]
        prelude_names = set(re.findall(r"^\s*([A-Za-z_][A-Za-z0-9_]*)\s*=", pre, re.M))
        prelude_names |= set(re.findall(r"function\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(", pre))
    noop = {k for k, v in registered.items() if v in ("cb_noop_zero", "cb_add_station") or v.startswith("cb_noop")}

    fan = {}
    for (kind, k), a in an.items():
        if a is not None:
            fan[(kind, k)] = a
    if external:
        for rel in ("settings/trigger_challengeoftime.lua", "settings/trigger.lua", "settings/trigger_include.lua",
                    "settings/trigger_dragonboat.lua"):
            if os.path.exists(os.path.join(s1root, rel)) and not is_blocked(rel):
                fan[("s1x", rel)] = analyse(s1.read(rel))
    defined = collections.Counter()
    for a in fan.values():
        for d in a["defs"]:
            defined[d] += 1
    calls = {}
    for (kind, k), a in fan.items():
        t = "T6" if kind == "s1x" else tier[k]
        top = k.split("/")[0] if "/" in k else "(root)"
        for name, n in a["calls"].items():
            c = calls.setdefault(name, {"fr": 0, "fs": 0, "calls": 0, "tops": collections.Counter(), "tiers": collections.defaultdict(set)})
            if kind == "repo":
                c["fr"] += 1
            else:
                c["fs"] += 1
            c["calls"] += n
            c["tops"][top] += 1
            c["tiers"][t].add(k)
    frows = []
    status_of = {}
    for name in sorted(calls):
        c = calls[name]
        if name in registered:
            st = "registered_noop" if name in noop else "registered"
        elif name in prelude_names:
            st = "prelude"
        elif name in LUA54:
            st = "lua54_builtin"
        elif name in LUA4:
            st = "lua4_missing_shim"
        elif defined[name]:
            st = "script_defined"
        elif INCLUDE_DEF.match(name):
            st = "include_target_missing"
        else:
            st = "engine_missing"
        status_of[name] = st
        danger = DANGER_OF.get(name, "interserver_relay" if name.startswith(PREFIX_RELAY) else "")
        conf = "high" if re.match(r"^[A-Z][A-Za-z0-9]*$", name) else ("medium" if name[:1].isupper() else "low")
        tiers_hit = {t: len(v) for t, v in c["tiers"].items()}
        first = min(tiers_hit, key=TIERS.index) if tiers_hit else ""
        impl = ""
        if st in ("registered", "registered_noop"):
            impl = "bins/gameserver/src/lua_vm.rs::" + registered[name]
        elif st == "prelude":
            impl = "bins/gameserver/src/lua_vm.rs::LUA4_PRELUDE"
        tref = ""
        if st in ("registered", "registered_noop"):
            tref = ";".join(sorted(p for p, w in twords.items() if name in w))
        tops = sorted(c["tops"].items(), key=lambda kv: (-kv[1], kv[0]))[:4]
        frows.append({
            "name": name, "status": st, "group": group_of(name), "danger": danger,
            "policy": policy_of(name, danger), "first_tier": first,
            "files_by_tier": ";".join("%s:%d" % (t, tiers_hit[t]) for t in TIERS if t in tiers_hit),
            "impl_ref": impl, "test_ref": tref, "confidence": conf,
            "files_total": c["fr"] + c["fs"], "files_repo": c["fr"], "files_server1": c["fs"],
            "call_sites": c["calls"], "top_dirs": ";".join("%s:%d" % kv for kv in tops),
        })
    frows.sort(key=lambda r: (-r["files_total"], r["name"]))
    missing_names = {r["name"] for r in frows if r["status"] == "engine_missing"}

    # ------------------------------------------------- scripts decision / tags
    def hook_kind(k):
        top = k.split("/")[0] if "/" in k else ""
        if top in HOOK_TOPS:
            return "side"
        a = version_of(k)
        for inc in a["includes"] if a else []:
            p = norm(inc)
            if p.startswith(HOOK_INCLUDE_PREFIXES):
                return "event-hook"
        return ""

    def is_green_script(k):
        return k in green_scripts or k.rsplit("/", 1)[-1] in green_suffix

    out_scripts = []
    for k in keys:
        row = srows[k]
        cls = row["class"]
        tags = []
        if any(anchor[k].startswith(norm(x)) for x in CHENGDU_PREFIXES):
            tags.append("chengdu-jiange-t2")
        a_pref = an[("s1", k)] or an[("repo", k)]
        if tier[k] == "T1" and a_pref["task47"]:
            tags.append("task47-obj")
        if tier[k] in ("T1", "T2") and "酒" in k:
            tags.append("wine-timer")
        if "宋金" in k or "songjin" in k:
            tags.append("songjin-pk")
        hk = hook_kind(k) if tier[k] == "T1" else ""
        if hk == "side":
            tags.append("tier1-side")
        elif hk == "event-hook":
            tags.append("tier1-event-hook")
        hook = bool(hk)
        repo_status = "absent" if cls == "only-server1" else ("test-green" if is_green_script(k) else "untested")
        if is_blocked(k):
            decision, reason = "excluded-secret", "blocklist"
        elif cls == "identical":
            decision, reason = "keep-repo", "identical-to-server1"
        elif cls == "only-repo":
            decision, reason = "keep-repo", "repo-only"
        elif cls == "same-path-different":
            if repo_status == "test-green":
                decision, reason = "keep-repo", "repo-test-green"
            else:
                decision, reason = "repo-broken-use-server1-standard", "repo-untested:" + row["detail"]
        else:
            if hook:
                decision, reason = "adapt", "cut-hook-event-tier1-side"
            else:
                decision, reason = "port-server1", "server1-only"
        if decision in ("keep-repo",):
            ver = an[("repo", k)]
        elif decision == "excluded-secret":
            ver = None
        else:
            ver = an[("s1", k)] or an[("repo", k)]
        miss = sorted(n for n in ver["calls"] if n in missing_names) if ver else []
        enc1 = row["enc_server1"]
        row.update({
            "tier": tier[k], "repo_status": repo_status, "decision": decision, "reason": reason,
            "backlog_tag": ";".join(sorted(set(tags))), "missing_api": ";".join(miss),
            "vi": {"tcvn3": "tcvn3", "gb": "zh", "mixed": "mixed", "utf8": "utf8"}.get(enc1 or row["enc_repo"], ""),
            "anchor": anchor[k],
        })
        out_scripts.append(row)

    # --------------------------------------------------------------- settings
    set_repo = {}
    entries = head_blobs("data/server/settings")
    blobs = read_blobs([s for _, s in entries])
    for path, sha in entries:
        rel = path[len("data/server/settings/"):]
        if rel.endswith(".DS_Store"):
            continue
        set_repo[norm(rel)] = (nfc(rel), blobs[sha])
    set_s1 = {}
    if external:
        for rel_in, rel_root in s1.walk("settings"):
            set_s1[norm(rel_in)] = (nfc(rel_in), rel_root)

    path_re = re.compile(r"(?i)settings[\\/]+([^\"'\]\[\s,;)(<>|*?]+)")

    def refs_in_text(text):
        return {norm(m.group(1)).rstrip(".") for m in path_re.finditer(text)}

    boot_txt = rs.get("bins/gameserver/src/boot.rs", "")
    boot_refs = refs_in_text(boot_txt[:boot_txt.index("];")]) if "];" in boot_txt else set()
    rs_refs, rs_base = set(), set()
    for text in rs.values():
        rs_refs |= refs_in_text(text)
        for lit in re.findall(r'"([^"\n]{3,120})"', text):
            b = lit.replace("\\\\", "\\").split("\\")[-1].split("/")[-1].lower()
            if "." in b:
                rs_base.add(b)
    rs_refs -= boot_refs
    lua_repo_refs, lua_s1_refs = set(), set()
    for v in repo_sc.values():
        lua_repo_refs |= refs_in_text(v[1].decode("gb18030", "replace"))
    for v in s1_sc.values():
        lua_s1_refs |= refs_in_text(v[1].decode("gb18030", "replace"))

    secret_word = re.compile(rb"(?i)password|passwd|pwd\s*=|account\s*=|username|user\s*=|secret|token|mysql|database|dsn\s*=|\b\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}\b")
    s1_content = {}
    xref = collections.Counter()
    review = set()
    for key, (rel, rel_root) in set_s1.items():
        if is_blocked(rel_root):
            continue
        b = s1.read(rel_root)
        s1_content[key] = b
        if len(b) < 5000000:
            for r in refs_in_text(b.decode("gb18030", "replace")):
                if r != key:
                    xref[r] += 1
            if secret_word.search(b):
                review.add(key)

    def resolve(refs):
        found = set()
        for r in refs:
            if r in set_s1:
                found.add(r)
                continue
            for ext in (".txt", ".ini"):
                if r + ext in set_s1:
                    found.add(r + ext)
        return found

    R_BOOT, R_RS, R_LREPO, R_LS1, R_SET = map(resolve, (boot_refs, rs_refs, lua_repo_refs, lua_s1_refs, set(xref)))
    out_settings = []
    for key in sorted(set(set_repo) | set(set_s1)):
        r, s = set_repo.get(key), set_s1.get(key)
        rel = (s or r)[0]
        blocked = is_blocked("settings/" + rel)
        row = {"path": rel, "content": "", "repo_status": "", "secret": ""}
        if r and s:
            row["class"] = "both"
            if blocked:
                row["content"] = "not-compared"
            else:
                a, b = r[1], s1_content[key]
                if a == b:
                    row["content"] = "identical"
                elif a.replace(b"\r\n", b"\n").strip() == b.replace(b"\r\n", b"\n").strip():
                    row["content"] = "eol-only"
                else:
                    ha, hb = a.split(b"\n", 1)[0].strip(), b.split(b"\n", 1)[0].strip()
                    row["content"] = "differ:lines=%d>%d;header=%s" % (a.count(b"\n"), b.count(b"\n"), "same" if ha == hb else "diff")
        elif s:
            row["class"] = "only-server1"
        else:
            row["class"] = "only-repo"
        refs = []
        if key in R_BOOT:
            refs.append("BOOT_FILES")
        if key in R_RS or key.rsplit("/", 1)[-1] in rs_base:
            refs.append("rust_code")
        if key in R_LREPO:
            refs.append("lua_repo")
        if key in R_LS1:
            refs.append("lua_server1")
        if key in R_SET:
            refs.append("settings_xref")
        row["refs"] = "+".join(refs)
        green = key in green_settings
        row["repo_status"] = "absent" if not r else ("test-green" if green else "untested")
        if blocked:
            row["secret"], row["decision"] = "blocklist", "excluded-secret"
        else:
            if key in review:
                row["secret"] = "review"
            if row["class"] == "only-server1":
                row["decision"] = "port-server1"
            elif row["class"] == "only-repo":
                row["decision"] = "keep-repo"
            elif row["content"] in ("identical", "eol-only") or green:
                row["decision"] = "keep-repo"
            else:
                row["decision"] = "repo-broken-use-server1-standard"
        out_settings.append(row)

    if external:
        for entry in sorted(os.listdir(s1root)):
            if entry in ROOT_CLASSIFIED or entry == ".DS_Store":
                continue
            full = os.path.join(s1root, entry)
            if os.path.isdir(full):
                n = 0
                for dp, dn, fn in os.walk(full):
                    n += len([f for f in fn if f != ".DS_Store"])
                volatile = norm(entry) in BLOCK_DIRS
                row = {"path": "@root/" + nfc(entry) + "/", "class": "server1-root-dir",
                       "content": "" if volatile else "files=%d" % n}
            else:
                row = {"path": "@root/" + nfc(entry), "class": "server1-root-file", "content": ""}
            row.update({"refs": "", "repo_status": "absent", "decision": "excluded-secret", "secret": "blocklist"})
            if entry == "pak":
                row["refs"] = "index-read-only:pak/maps.pak.txt"
            out_settings.append(row)
        nonlua = [r for r, _ in s1.walk("script") if not r.lower().endswith(".lua")]
        out_settings.append({"path": "@script/(non-lua)", "class": "server1-script-nonlua", "content": "files=%d" % len(nonlua),
                             "refs": "", "repo_status": "absent", "decision": "excluded-secret", "secret": "blocklist"})

    # ----------------------------------------------------------------- worlds
    regions, rc_found, wor_crc = collections.defaultdict(int), collections.defaultdict(int), {}
    pak_wor = set()
    client_ids = set()
    if external:
        lines = s1.read("pak/maps.pak.txt").split(b"\n")[2:]
        reg_paths = collections.defaultdict(list)
        for line in lines:
            cols = line.rstrip(b"\r").split(b"\t")
            if len(cols) < 8:
                continue
            raw = cols[3]
            name = norm(raw.decode("gb18030", "replace"))
            if name.endswith(".wor") and name.startswith("maps/"):
                pak_wor.add(name[5:-4])
                wor_crc[name[5:-4]] = cols[7].decode()
            m = re.match(rb"\\maps\\(.+?)\\(v_\d+)\\(\d+)_region_s\.dat$", raw, re.I)
            if m:
                reg_paths[norm(m.group(1).decode("gb18030", "replace"))].append(raw)
        cdir = os.path.join(clroot, "data")
        for fn in sorted(os.listdir(cdir)):
            if not fn.lower().endswith(".pak"):
                continue
            _, real_pak = contained_real(clroot, "data/" + fn)
            with open(real_pak, "rb") as f:
                hdr = f.read(32)
                if hdr[:4] != b"PACK":
                    continue
                count, off = struct.unpack("<II", hdr[4:12])
                f.seek(off)
                blob = f.read(count * 16)
                for i in range(count):
                    client_ids.add(struct.unpack_from("<I", blob, i * 16)[0])
        for p, raws in reg_paths.items():
            regions[p] = len(raws)
            for raw in raws:
                c = re.sub(rb"_region_s\.dat$", b"_Region_C.dat", raw, flags=re.I)
                if file_id(c) in client_ids:
                    rc_found[p] += 1

    repo_tree = {norm(p[len("data/server/maps/"):-4]) for p, _ in head_blobs("data/server/maps") if p.endswith(".wor")}
    crc_groups = collections.defaultdict(list)
    for wid in ml_ids:
        np_ = norm(wid_path[wid])
        if wor_crc.get(np_):
            crc_groups[(wor_crc[np_], regions.get(np_, 0))].append(wid)
    first_of_path = {}
    for wid in ml_ids:
        first_of_path.setdefault(norm(wid_path[wid]), wid)
    out_worlds = []
    for wid in ml_ids:
        k = str(wid).encode()
        p = wid_path[wid]
        np_ = norm(p)
        in_repo = wid in repo_ws
        variant = ""
        if first_of_path[np_] != wid:
            variant = "path:%d" % first_of_path[np_]
        else:
            sib = [w for w in crc_groups.get((wor_crc.get(np_, ""), regions.get(np_, 0)), []) if w < wid and np_ != norm(wid_path[w])]
            if wor_crc.get(np_) and sib:
                variant = "crc:%d" % sib[0]
        sr, cr = regions.get(np_, 0), rc_found.get(np_, 0)
        if in_repo:
            decision = "keep-repo"
        elif variant:
            decision = "share-data"
        elif sr > 0 and cr > 0:
            decision = "port-server1"
        else:
            decision = "no-data-defer"
        out_worlds.append({
            "id": wid, "path": nfc(p), "name_vi": tcvn3(ml.get(k + b"_name", b"")),
            "type": (ml.get(k + b"_maptype") or b"").decode(),
            "level_hint": level_of_id[wid] if level_of_id[wid] > 0 else "",
            "tier": map_tier[np_], "in_repo": int(in_repo), "server_regions": sr, "client_regions": cr,
            "variant_of": variant, "decision": decision, "shot_ref": "",
            "in_server1_worldset": int(wid in s1_ws), "in_repo_worldset": int(in_repo),
            "repo_wor": int(np_ in repo_tree), "server1_pak_wor": int(np_ in pak_wor),
        })

    out_scripts.sort(key=lambda r: norm(r["path"]))
    write_csv(os.path.join(out_dir, "scripts.csv"),
              ["path", "tier", "class", "detail", "enc_repo", "enc_server1", "sha_repo", "sha_server1", "repo_status",
               "decision", "reason", "backlog_tag", "missing_api", "vi", "token_ratio", "anchor"], out_scripts)
    write_csv(os.path.join(out_dir, "functions.csv"),
              ["name", "status", "group", "danger", "policy", "first_tier", "files_by_tier", "impl_ref", "test_ref",
               "confidence", "files_total", "files_repo", "files_server1", "call_sites", "top_dirs"], frows)
    out_settings.sort(key=lambda r: (r["path"].startswith("@"), norm(r["path"])))
    write_csv(os.path.join(out_dir, "settings.csv"),
              ["path", "class", "content", "refs", "repo_status", "decision", "secret"], out_settings)
    write_csv(os.path.join(out_dir, "worlds.csv"),
              ["id", "path", "name_vi", "type", "level_hint", "tier", "in_repo", "server_regions", "client_regions",
               "variant_of", "decision", "shot_ref", "in_server1_worldset", "in_repo_worldset", "repo_wor",
               "server1_pak_wor"], out_worlds)

    for name, rows in (("scripts", out_scripts), ("functions", frows), ("settings", out_settings), ("worlds", out_worlds)):
        print("%s.csv rows=%d" % (name, len(rows)))
    print("function status:", dict(sorted(collections.Counter(r["status"] for r in frows).items())))
    miss = [r for r in frows if r["status"] == "engine_missing"]
    print("engine_missing by confidence:", dict(sorted(collections.Counter(r["confidence"] for r in miss).items())))
    print("scripts by tier:", dict(sorted(collections.Counter(r["tier"] for r in out_scripts).items())))
    print("scripts by decision:", dict(sorted(collections.Counter(r["decision"] for r in out_scripts).items())))
    return 0


if __name__ == "__main__":
    sys.exit(main())
