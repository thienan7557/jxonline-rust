#!/usr/bin/env python3
import glob
import os
import re
import socket
import struct
import sys
import time
from collections import deque

HUNTING_GROUND = (52148, 97217)
BALING_MOVES = [(51456, 98816), HUNTING_GROUND]
TANGMEN_GUARD = (51623, 101582)
CHENGDU_DRIVERS = [(102326, 166191), (104395, 160114), (96559, 162841), (96892, 158668)]
JIANGJIN_FERRYMAN = (107537, 201049)
JIANGJIN_LANDING = (3450 * 32, 6106 * 32)
CHENGDU_FROM_TRAP = (103168, 173856)
BALING_WHARF_LANDINGS = {(1519 * 32, 2894 * 32), (1803 * 32, 3148 * 32)}


class StepError(Exception):
    def __init__(self, message, lines=None):
        super().__init__(message)
        self.lines = lines or []


def fail(step, message, lines=None):
    detail = f"{step}: {message}"
    if lines:
        detail += "\n  server reply:\n    " + "\n    ".join(str(x) for x in lines)
    raise StepError(detail, lines)


class Client:
    def __init__(self, host, port):
        deadline = time.time() + 20.0
        last = None
        while time.time() < deadline:
            try:
                sock = socket.create_connection((host, port), timeout=10.0)
                break
            except OSError as exc:
                last = exc
                time.sleep(0.1)
        else:
            raise StepError(f"cannot connect to {host}:{port}: {last}")
        sock.settimeout(20.0)
        self.sock = sock
        self.reader = sock.makefile("rb")

    def close(self):
        try:
            self.reader.close()
        except Exception:
            pass
        try:
            self.sock.close()
        except Exception:
            pass

    def command(self, cmd):
        self.sock.sendall(cmd.encode("utf-8") + b"\n")
        lines = []
        for _ in range(1000):
            raw = self.reader.readline()
            if not raw:
                break
            line = raw.decode("utf-8", errors="replace").rstrip("\r\n")
            lines.append(line)
            if line.startswith("ok") or line.startswith("fail") or line.startswith("bye"):
                break
        return lines


def stat_of(lines):
    for line in lines:
        if line.startswith("stat "):
            out = {}
            for tok in line.split()[1:]:
                if "=" in tok:
                    k, v = tok.split("=", 1)
                    out[k] = v
            return out
    return None


def get_stats(client, step, context):
    reply = client.command("stats")
    stat = stat_of(reply)
    if stat is None:
        fail(step, f"stats reply missing stat_line ({context})", reply)
    return stat, reply


def skill_ids(lines):
    ids = set()
    for line in lines:
        if line.startswith("skill "):
            parts = line.split()
            if len(parts) >= 2 and parts[1].isdigit():
                ids.add(int(parts[1]))
    return ids


def warp_of(lines):
    for line in lines:
        if line.startswith("warp "):
            parts = line.split()
            if len(parts) == 4:
                try:
                    return int(parts[1]), int(parts[2]), int(parts[3])
                except ValueError:
                    pass
    return None


def ok_tail(lines, prefix, step, context):
    if not lines or not lines[-1].startswith(prefix):
        fail(step, f"expected terminator {prefix!r} ({context})", lines)


def section(blob, index):
    if len(blob) < 4:
        return None
    count = struct.unpack_from("<I", blob, 0)[0]
    if count == 0 or count > 32 or index >= count:
        return None
    table_end = 4 + count * 8
    if len(blob) < table_end:
        return None
    at = 4 + index * 8
    off, length = struct.unpack_from("<II", blob, at)
    start = table_end + off
    if start + length > len(blob):
        return None
    return blob[start:start + length]


def file_name_to_id(path_bytes):
    idx = 0
    ident = 0
    for byte in path_bytes:
        idx += 1
        c = byte
        if 65 <= c <= 90:
            c += 32
        signed = c - 256 if c >= 128 else c
        term = (idx * signed) & 0xFFFFFFFF
        total = (ident + term) & 0xFFFFFFFF
        reduced = total % 0x8000000B
        ident = (reduced * 0xFFFFFFEF) & 0xFFFFFFFF
    return (ident ^ 0x12345678) & 0xFFFFFFFF


def map_ini(root):
    path = os.path.join(root, "data/server/settings/MapList.ini")
    text = open(path, "rb").read().decode("gb18030", errors="replace")
    out = {}
    for line in text.splitlines():
        m = re.match(r"^\s*(\d+)=(.+?)\s*$", line)
        if m:
            out[int(m.group(1))] = m.group(2)
    return out


class WorldMapData:
    def __init__(self, root, world_id, scripts_by_id):
        self.root = root
        self.world_id = world_id
        folders = map_ini(root)
        if world_id not in folders:
            raise StepError(f"world {world_id} missing from data/server/settings/MapList.ini")
        folder = folders[world_id].replace("\\", "/")
        self.map_dir = os.path.join(root, "data/server/maps", folder)
        self.regions = {}
        self.traps = {}
        self.gate_tids = set()
        self.scripts_by_id = scripts_by_id
        if not os.path.isdir(self.map_dir):
            raise StepError(f"world {world_id} map directory missing: {self.map_dir}")
        for path in glob.glob(os.path.join(self.map_dir, "v_*", "*_Region_S.dat")):
            try:
                ry = int(os.path.basename(os.path.dirname(path))[2:])
                rx = int(os.path.basename(path).split("_")[0])
            except ValueError:
                continue
            blob = open(path, "rb").read()
            obstacles = section(blob, 0)
            grid = None
            if obstacles is not None:
                if len(obstacles) == 0:
                    grid = bytearray(512)
                elif len(obstacles) == 512 * 4:
                    grid = bytearray(512)
                    for i in range(512):
                        grid[i] = obstacles[i * 4] & 0x0F
            self.regions[(rx, ry)] = grid
            trap_blob = section(blob, 1)
            if trap_blob is not None and len(trap_blob) >= 12:
                count = struct.unpack_from("<I", trap_blob, 0)[0]
                if 12 + count * 8 == len(trap_blob):
                    for i in range(count):
                        off = 12 + i * 8
                        cx, cy, num_cell = trap_blob[off], trap_blob[off + 1], trap_blob[off + 2]
                        tid = struct.unpack_from("<I", trap_blob, off + 4)[0]
                        if tid == 0 or cy >= 32 or num_cell == 0 or cx + num_cell > 16:
                            continue
                        for j in range(num_cell):
                            self.traps[(rx * 16 + cx + j, ry * 32 + cy)] = tid
        for tid in set(self.traps.values()):
            script = scripts_by_id.get(tid)
            if not script:
                continue
            fpath = os.path.join(root, "data/server", script.lstrip("\\").replace("\\", "/"))
            try:
                text = open(fpath, "rb").read().decode("gb18030", errors="replace")
            except OSError:
                continue
            if "SetFightState" in text and "SetPos" in text:
                self.gate_tids.add(tid)

    def free(self, gx, gy):
        grid = self.regions.get((gx // 16, gy // 32))
        if grid is None:
            return False
        return grid[(gx % 16) * 32 + (gy % 32)] == 0

    def cell_of(self, xy):
        return xy[0] // 32, xy[1] // 32

    def center(self, cell):
        return cell[0] * 32 + 16, cell[1] * 32 + 16

    def line_hits_forbidden(self, start, end, allowed_tids):
        dx = end[0] - start[0]
        dy = end[1] - start[1]
        steps = max(abs(dx), abs(dy)) // 16
        if steps < 1:
            steps = 1
        for i in range(steps + 1):
            sx = start[0] + int(dx * i / steps)
            sy = start[1] + int(dy * i / steps)
            tid = self.traps.get((sx // 32, sy // 32))
            if tid is not None and tid not in allowed_tids:
                return True
        return False

    def bfs(self, start_cell, is_goal, allow_traps):
        if not self.free(*start_cell):
            for r in range(1, 4):
                found = None
                for dx in range(-r, r + 1):
                    for dy in range(-r, r + 1):
                        c = (start_cell[0] + dx, start_cell[1] + dy)
                        if self.free(*c) and c not in self.traps:
                            found = c
                            break
                    if found:
                        break
                if found:
                    start_cell = found
                    break
            if not self.free(*start_cell):
                return None
        seen = {start_cell: None}
        queue = deque([start_cell])
        while queue:
            cur = queue.popleft()
            if is_goal(cur):
                path = []
                c = cur
                while c is not None:
                    path.append(c)
                    c = seen[c]
                return path[::-1]
            cx, cy = cur
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                nxt = (cx + dx, cy + dy)
                if nxt in seen or not self.free(*nxt):
                    continue
                tid = self.traps.get(nxt)
                if tid is not None and tid not in allow_traps:
                    continue
                seen[nxt] = cur
                queue.append(nxt)
        return None


def script_id_map(root):
    out = {}
    script_root = os.path.join(root, "data/server/script")
    for dirpath, _dirs, files in os.walk(script_root):
        for name in files:
            if not name.lower().endswith(".lua"):
                continue
            full = os.path.join(dirpath, name)
            rel = os.path.relpath(full, script_root).replace(os.sep, "\\")
            vpath = "\\script\\" + rel
            out[file_name_to_id(vpath.encode("gbk"))] = vpath
    return out


def move_command(client, target, step, context):
    reply = client.command(f"move {target[0]} {target[1]}")
    if reply and reply[-1].startswith("fail"):
        return False, reply
    ok_tail(reply, "ok move", step, context)
    return True, reply


def travel(client, maps, scripts_by_id, world_id, start_pos, step, goal_xy=None,
           goal_radius=300, target_trap_tid=None):
    wm = maps.get(world_id)
    if wm is None:
        wm = WorldMapData(client.root, world_id, scripts_by_id)
        maps[world_id] = wm
    world, pos = world_id, start_pos
    allowed_base = set(wm.gate_tids)
    if target_trap_tid is not None:
        allowed_base.add(target_trap_tid)
        target_cells = {cell for cell, tid in wm.traps.items() if tid == target_trap_tid}

        def is_goal(cell):
            return cell in target_cells and wm.free(*cell)
    else:
        radius2 = goal_radius * goal_radius

        def is_goal(cell):
            cx, cy = wm.center(cell)
            return (cx - goal_xy[0]) ** 2 + (cy - goal_xy[1]) ** 2 <= radius2 and cell not in wm.traps

    for _outer in range(200):
        path = wm.bfs(wm.cell_of(pos), is_goal, allowed_base)
        if not path:
            fail(step, f"no walkable path in world {world} from {pos} to "
                       f"{('trap %#x' % target_trap_tid) if target_trap_tid is not None else goal_xy}",
                 [f"position {pos}", f"map {wm.map_dir}"])
        idx = 0
        restarted = False
        while idx < len(path) - 1:
            best = idx
            limit = min(len(path), idx + 81)
            for j in range(idx + 1, limit):
                cand = wm.center(path[j])
                if abs(cand[0] - pos[0]) > 1100 or abs(cand[1] - pos[1]) > 2300:
                    break
                if wm.line_hits_forbidden(pos, cand, allowed_base):
                    break
                best = j
            if best == idx:
                next_cell = path[idx + 1]
                if wm.line_hits_forbidden(pos, wm.center(next_cell), allowed_base):
                    fail(step, f"no safe one-cell move from {pos} to path cell {next_cell}",
                         [f"map {wm.map_dir}"])
                best = idx + 1
            dest = wm.center(path[best])
            reply = client.command(f"move {dest[0]} {dest[1]}")
            ok_tail(reply, "ok move", step,
                    f"travel world {world} pos {pos} -> path cell {path[best]} dest {dest}")
            warp = warp_of(reply)
            parts = reply[-1].split()
            if len(parts) >= 4 and parts[0] == "ok" and parts[1] == "move":
                pos = (int(parts[2]), int(parts[3]))
            if warp is not None:
                wworld, wx, wy = warp
                if wworld != world:
                    return (wworld, (wx, wy), reply)
                pos = (wx, wy)
                restarted = True
                break
            idx = best
        if restarted:
            continue
        if target_trap_tid is not None:
            tid = wm.traps.get(wm.cell_of(pos))
            fail(step, f"reached supposed trap cell {pos} without warp",
                 [f"trap script id at cell: {tid!r}"])
        return world, pos, None
    fail(step, f"too many travel iterations in world {world}")


def parse_selectchar(reply, char_name, step):
    ok_tail(reply, "ok ", step, "selectchar")
    parts = reply[-1].split()
    if len(parts) != 5 or parts[1] != char_name:
        fail(step, f"unexpected selectchar reply for {char_name}", reply)
    try:
        return int(parts[2]), (int(parts[3]), int(parts[4]))
    except ValueError:
        fail(step, "selectchar world/position not numeric", reply)


def find_npc(client, pos, suffix, step, radius=600, ry=1200):
    reply = client.command(f"npcs {pos[0]} {pos[1]} {radius} {ry}")
    npcs = []
    for line in reply:
        if not line.startswith("npc "):
            continue
        parts = line.split()
        if len(parts) < 12:
            continue
        name = " ".join(parts[11:]).replace("_", " ")
        if name != suffix.lstrip(" "):
            continue
        npcs.append((int(parts[1]), int(parts[2]), int(parts[3])))
    if not npcs:
        fail(step, f"NPC {suffix!r} not found near {pos}", reply)
    best = min(npcs, key=lambda n: (n[1] - pos[0]) ** 2 + (n[2] - pos[1]) ** 2)
    dist2 = (best[1] - pos[0]) ** 2 + (best[2] - pos[1]) ** 2
    if dist2 > 400 * 400:
        fail(step, f"NPC {suffix!r} id {best[0]} too far ({dist2 ** 0.5:.1f}) from {pos}", reply)
    return best[0], best[1], best[2], reply


def find_monsters(client, pos, step):
    reply = client.command(f"npcs {pos[0]} {pos[1]} 600 1200")
    monsters = []
    for line in reply:
        if not line.startswith("npc "):
            continue
        parts = line.split()
        if len(parts) < 12:
            continue
        try:
            nid = int(parts[1])
            x = int(parts[2])
            y = int(parts[3])
            kind = int(parts[6])
            level = int(parts[7])
        except ValueError:
            continue
        state = parts[10]
        name = " ".join(parts[11:]).replace("_", " ")
        if kind == 0 and state != "dead" and level <= 5 and name in ("Hươu đốm", "Heo trắng", "Kim Miêu"):
            monsters.append((nid, x, y, name, level))
    monsters.sort(key=lambda m: (m[1] - pos[0]) ** 2 + (m[2] - pos[1]) ** 2)
    return monsters, reply


def approach_and_kill(client, maps, scripts_by_id, pos, step, allow_move=True):
    monsters, npcs_reply = find_monsters(client, pos, step)
    if not monsters:
        fail(step, f"no low-level monster near {pos}", npcs_reply)
    target = None
    for m in monsters:
        nid, mx, my, name, level = m
        if (mx, my) != pos:
            if not allow_move:
                continue
            moved, reply = move_command(client, (mx, my), step, f"move to monster {name}@{mx},{my}")
            if any(line.startswith("warp ") for line in reply):
                fail(step, "warped while moving to monster (died?)", reply)
            if not moved:
                continue
            pos = (mx, my)
        target = m
        break
    if target is None:
        fail(step, f"no reachable monster near {pos}", npcs_reply)
    nid, mx, my, name, level = target
    deadline = time.time() + 10.0
    last = []
    for _ in range(200):
        if time.time() > deadline:
            break
        reply = client.command(f"attack {nid}")
        last = reply
        if any(line.startswith("warp ") for line in reply):
            fail(step, f"warped/died fighting {name} ({nid})", reply)
        kill_line = next((line for line in reply if line.startswith("kill ")), None)
        if kill_line:
            parts = kill_line.split()
            gained = int(parts[2]) if len(parts) > 2 else 0
            levels = int(parts[3]) if len(parts) > 3 else 0
            return pos, (nid, name, level, gained, levels), reply
        if any(line in ("fail dead", "fail no_npc", "fail too_far", "fail safe_zone") for line in reply):
            fail(step, f"attack {name} ({nid}) refused", reply)
        if any(line.startswith("fail") for line in reply):
            fail(step, f"attack {name} ({nid}) failed", reply)
        if any(line.startswith("miss ") for line in reply):
            time.sleep(0.06)
    fail(step, f"did not kill {name} ({nid}) near {pos}", last)


def find_opt(lines, predicate, step, context):
    for line in lines:
        if not line.startswith("dlg_opt "):
            continue
        rest = line[len("dlg_opt "):]
        idx, _, label = rest.partition(" ")
        if predicate(label):
            return int(idx)
    fail(step, f"dialog option missing ({context})", lines)


def contains_han(lines):
    return any(any(0x4E00 <= ord(ch) <= 0x9FFF for ch in line) for line in lines
               if line.startswith(("dlg_text ", "dlg_opt ", "msg ")))


def run(host, port, root):
    scripts_by_id = script_id_map(root)
    maps = {}
    suffix = os.urandom(4).hex()
    account = "pt" + suffix
    char_name = "Pt" + suffix
    password = "pw" + suffix
    client = Client(host, port)
    client.root = root
    results = []

    reply = client.command(f"register {account} {password}")
    if reply != ["ok register"]:
        fail("a", "register failed", reply)
    reply = client.command(f"login {account} {password}")
    if reply != ["ok"]:
        fail("a", "login failed", reply)
    reply = client.command(f"createchar {char_name} 1 0")
    if not reply or not reply[-1].startswith("ok createchar"):
        fail("a", "createchar series=1 sex=0 failed", reply)
    reply = client.command(f"selectchar {char_name}")
    world, pos = parse_selectchar(reply, char_name, "a")
    if world != 53:
        fail("a", f"expected Ba Lăng world 53, got {world}", reply)
    stat, sreply = get_stats(client, "a", "initial")
    if stat.get("series") != "1" or stat.get("level") != "1" or stat.get("exp") != "0":
        fail("a", "new character is not level 1 Mộc exp 0", sreply)
    if stat.get("faction") != "none":
        fail("a", "new character unexpectedly has a faction", sreply)
    if pos != (50432, 100864):
        fail("a", f"expected spawn (50432,100864), got {pos}", reply)
    print(f"PASS a: account={account} char={char_name} world=53 pos={pos} series=1 level=1")
    results.append("a")

    pos = (50432, 100864)
    for target in BALING_MOVES:
        moved, reply = move_command(client, target, "b", f"move to {target}")
        if not moved:
            fail("b", f"move to {target} failed", reply)
        if any(line.startswith("warp ") for line in reply):
            fail("b", "unexpected warp during walk to hunting ground", reply)
        pos = target
    stat, sreply = get_stats(client, "b", "at hunting ground")
    if stat.get("fight") != "1":
        fail("b", "expected fight=1 outside safe zone", sreply)
    kills = 0
    while kills < 15:
        stat_before, _ = get_stats(client, "b", "before kill")
        pos, (nid, name, level, gained, levels), kill_reply = approach_and_kill(
            client, maps, scripts_by_id, pos, "b")
        stat_after, _ = get_stats(client, "b", "after kill")
        lb, eb = int(stat_before["level"]), int(stat_before["exp"])
        la, ea = int(stat_after["level"]), int(stat_after["exp"])
        if gained <= 0:
            fail("b", f"kill {name} reported no EXP gain", kill_reply)
        if la == lb:
            if ea != eb + gained:
                fail("b", f"EXP mismatch after kill {name}: {eb}+{gained} != {ea}", kill_reply)
        elif la < lb:
            fail("b", f"level dropped after kill {name}: {lb}->{la}", kill_reply)
        kills += 1
        print(f"PASS b.{kills}: killed {name} lv{level} gained={gained} level {lb}->{la} exp {eb}->{ea}")
        if la >= 2:
            if la != 2:
                fail("b", f"jumped past level 2 to {la}", kill_reply)
            break
    if int(stat_after["level"]) != 2:
        fail("b", f"did not reach level 2 after {kills} kills (max 15)", kill_reply)
    print(f"PASS b: reached level 2 via real combat ({kills} kills)")
    results.append("b")

    while int(stat_after["level"]) < 10:
        cur_level = int(stat_after["level"])
        need = int(stat_after["next"]) - int(stat_after["exp"])
        if need <= 0:
            fail("c", f"non-positive exp need at level {cur_level}", sreply)
        reply = client.command(f"addexp {need}")
        ok_tail(reply, "ok addexp", "c", f"addexp {need} from level {cur_level}")
        stat_after = stat_of(reply)
        if stat_after is None:
            fail("c", "addexp reply missing stat_line", reply)
        if int(stat_after["level"]) != cur_level + 1:
            fail("c", f"addexp {need} expected level {cur_level + 1}, got {stat_after['level']}", reply)
    if int(stat_after["level"]) != 10:
        fail("c", f"expected level 10, got {stat_after['level']}", [])
    while int(stat_after["cash"]) < 500:
        reply = client.command("addexp 0")
        ok_tail(reply, "ok addexp", "c", "addexp 0 for cash")
        stat_after = stat_of(reply)
        if stat_after is None:
            fail("c", "addexp 0 reply missing stat_line", reply)
    print(f"PASS c: dev addexp reached level=10 cash={stat_after['cash']}")
    results.append("c")

    world, pos, _ = travel(client, maps, scripts_by_id, 53, pos, "d", goal_xy=TANGMEN_GUARD)
    guard_id, gx, gy, _ = find_npc(client, pos, "Đường Môn Thị Vệ", "d")
    reply = client.command(f"talk {guard_id}")
    ok_tail(reply, "ok talk", "d", "talk Tangmen guard")
    last = reply
    joined = None
    for _ in range(10):
        warp = warp_of(last)
        if warp is not None:
            joined = warp
            break
        reply = client.command("choose 0")
        ok_tail(reply, "ok choose", "d", "choose 0 in Tangmen guard dialog")
        last = reply
    if joined is None or joined[0] != 25:
        fail("d", "did not receive warp 25 during Tangmen join dialog", last)
    if joined != (25, 127424, 167520):
        fail("d", f"unexpected Tangmen warp {joined}", last)
    if "skills_end" not in last:
        fail("d", "join response missing skills_end", last)
    ids = skill_ids(last)
    for sid in (43, 44, 45, 46):
        if sid not in ids:
            fail("d", f"missing skill {sid} in join skills list {sorted(ids)}", last)
    for sid in (47, 48):
        if sid in ids:
            fail("d", f"premature skill {sid} in join skills list", last)
    world, pos = 25, (127424, 167520)
    pre_quit_skills = set()
    sk_reply = client.command("skills")
    ok_tail(sk_reply, "ok skills", "d", "skills after join")
    pre_quit_skills = skill_ids(sk_reply)
    stat, sreply = get_stats(client, "d", "after join")
    if stat.get("faction") != "唐门":
        fail("d", "faction is not 唐门 after join", sreply)
    print(f"PASS d: joined Tangmen, warp={joined}, skills={sorted(ids)}")
    results.append("d")

    reply = client.command("quit")
    if reply != ["bye"]:
        fail("e", "quit did not return bye", reply)
    client.close()
    client = Client(host, port)
    client.root = root
    reply = client.command(f"login {account} {password}")
    if reply != ["ok"]:
        fail("e", "login after quit failed", reply)
    reply = client.command(f"selectchar {char_name}")
    world, pos = parse_selectchar(reply, char_name, "e")
    if world != 25:
        fail("e", f"expected world 25 after relog, got {world}", reply)
    stat, sreply = get_stats(client, "e", "after relog")
    if stat.get("faction") != "唐门":
        fail("e", "faction lost after relog", sreply)
    sk_reply = client.command("skills")
    ok_tail(sk_reply, "ok skills", "e", "skills after relog")
    after_skills = skill_ids(sk_reply)
    if after_skills != pre_quit_skills:
        fail("e", f"skills changed across relog: before {sorted(pre_quit_skills)}, after {sorted(after_skills)}", sk_reply)
    for sid in (43, 44, 45, 46):
        if sid not in after_skills:
            fail("e", f"missing persisted skill {sid}", sk_reply)
    for sid in (47, 48):
        if sid in after_skills:
            fail("e", f"unexpected persisted skill {sid}", sk_reply)
    print(f"PASS e: relog kept world=25 pos={pos} faction=唐门 skills={sorted(after_skills)}")
    results.append("e")

    target_vpath = "\\script\\西南北区\\唐门\\唐门\\Trap\\唐门to成都.lua"
    target_tid = file_name_to_id(target_vpath.encode("gbk"))
    wm25 = WorldMapData(root, 25, scripts_by_id)
    maps[25] = wm25
    trap_cells = sorted(cell for cell, tid in wm25.traps.items() if tid == target_tid)
    if not trap_cells:
        fail("f", f"trap {target_vpath} (tid {target_tid:#x}) not found in world 25 Region_S trap sections")
    print(f"PASS f0: trap 唐门to成都 tid={target_tid:#x} cells={len(trap_cells)} "
          f"first={trap_cells[0]} last={trap_cells[-1]}")
    wworld, wpos, wreply = travel(client, maps, scripts_by_id, 25, pos, "f",
                                  target_trap_tid=target_tid)
    warp = warp_of(wreply or [])
    if wworld != 11 or warp != (11, 103168, 173856):
        fail("f", f"expected warp 11 103168 173856, got {warp} / world={wworld}", wreply)
    world, pos = 11, (103168, 173856)
    print(f"PASS f: trap triggered warp={warp}")
    results.append("f")

    order = sorted(CHENGDU_DRIVERS, key=lambda xy: (xy[0] - pos[0]) ** 2 + (xy[1] - pos[1]) ** 2)
    moved = False
    last_err = None
    for driver_xy in order:
        try:
            world, pos, _ = travel(client, maps, scripts_by_id, 11, pos, "g",
                                   goal_xy=driver_xy, goal_radius=300)
            moved = True
            break
        except StepError as exc:
            last_err = exc
            world, pos = 11, (103168, 173856)
    if not moved:
        raise last_err
    driver_id, dx, dy, _ = find_npc(client, pos, "Xa phu", "g")
    reply = client.command(f"talk {driver_id}")
    ok_tail(reply, "ok talk", "g", "talk Chengdu driver")
    if contains_han(reply):
        fail("g", "Chengdu driver greeting leaked Han", reply)
    stations_idx = find_opt(reply, lambda label: label == "Những thành thị đã đi qua", "g", "driver main menu")
    reply = client.command(f"choose {stations_idx}")
    ok_tail(reply, "ok choose", "g", "choose station list")
    if contains_han(reply):
        fail("g", "Chengdu station list leaked Han", reply)
    jj_idx = find_opt(reply, lambda label: "Giang Tân" in label and "[100lượng]" in label,
                      "g", "station list should contain Giang Tân 100 lượng")
    cash_before = int(get_stats(client, "g", "cash before fare")[0]["cash"])
    reply = client.command(f"choose {jj_idx}")
    ok_tail(reply, "ok choose", "g", "choose Giang Tân")
    warp = warp_of(reply)
    if warp != (20, JIANGJIN_LANDING[0], JIANGJIN_LANDING[1]):
        fail("g", f"expected warp 20 {JIANGJIN_LANDING}, got {warp}", reply)
    cash_after = int(get_stats(client, "g", "cash after fare")[0]["cash"])
    if cash_after != cash_before - 100:
        fail("g", f"expected cash {cash_before}->{cash_before - 100}, got {cash_after}",
             get_stats(client, "g", "cash check")[1])
    world, pos = 20, JIANGJIN_LANDING
    print(f"PASS g: Chengdu driver -> Giang Tân warp={warp} cash {cash_before}->{cash_after}")
    results.append("g")

    world, pos, _ = travel(client, maps, scripts_by_id, 20, pos, "h",
                           goal_xy=JIANGJIN_FERRYMAN, goal_radius=300)
    ferry_id, fx, fy, _ = find_npc(client, pos, "Thuyền Phu", "h")
    reply = client.command(f"talk {ferry_id}")
    ok_tail(reply, "ok talk", "h", "talk Giang Tân ferryman")
    if contains_han(reply):
        fail("h", "Giang Tân ferryman greeting leaked Han", reply)
    board_idx = find_opt(reply, lambda label: label == "Đi thuyền", "h", "ferryman main menu")
    reply = client.command(f"choose {board_idx}")
    ok_tail(reply, "ok choose", "h", "choose ferry menu")
    if contains_han(reply):
        fail("h", "Jiangjin wharf menu leaked Han", reply)
    bl_idx = find_opt(reply, lambda label: "Ba Lăng Huyện" in label and "[400lượng]" in label,
                      "h", "wharf menu should contain Ba Lăng Huyện 400 lượng")
    cash_before = int(get_stats(client, "h", "cash before ferry")[0]["cash"])
    reply = client.command(f"choose {bl_idx}")
    ok_tail(reply, "ok choose", "h", "choose Ba Lăng ferry")
    warp = warp_of(reply)
    if warp is None or warp[0] != 53 or (warp[1], warp[2]) not in BALING_WHARF_LANDINGS:
        fail("h", f"expected warp 53 to a Baling wharf landing, got {warp}", reply)
    cash_after = int(get_stats(client, "h", "cash after ferry")[0]["cash"])
    if cash_after != cash_before - 400:
        fail("h", f"expected cash {cash_before}->{cash_before - 400}, got {cash_after}",
             get_stats(client, "h", "cash check")[1])
    world, pos = 53, (warp[1], warp[2])
    print(f"PASS h: Giang Tân ferry -> Ba Lăng warp={warp} cash {cash_before}->{cash_after}")
    results.append("h")

    world, pos, _ = travel(client, maps, scripts_by_id, 53, pos, "i",
                           goal_xy=HUNTING_GROUND, goal_radius=60)
    if world != 53:
        fail("i", f"expected to stay in world 53 at hunting ground, got world {world} pos {pos}")
    if (pos[0] - HUNTING_GROUND[0]) ** 2 + (pos[1] - HUNTING_GROUND[1]) ** 2 > 300 * 300:
        fail("i", f"expected pos near hunting ground {HUNTING_GROUND} in Ba Lăng, got {pos}")
    stat_before, _ = get_stats(client, "i", "before closing kill")
    pos, (nid, name, level, gained, levels), kill_reply = approach_and_kill(
        client, maps, scripts_by_id, pos, "i")
    stat_after, sreply = get_stats(client, "i", "after closing kill")
    lb, eb = int(stat_before["level"]), int(stat_before["exp"])
    la, ea = int(stat_after["level"]), int(stat_after["exp"])
    if gained <= 0 or not (la > lb or ea > eb):
        fail("i", f"EXP did not increase after closing kill {name}: level {lb}->{la}, exp {eb}->{ea}", sreply)
    print(f"PASS i: killed {name} lv{level} gained={gained} level {lb}->{la} exp {eb}->{ea}")
    results.append("i")

    reply = client.command("quit")
    if reply != ["bye"]:
        fail("all", "final quit did not return bye", reply)
    client.close()
    print("PASS summary: steps " + " ".join(results) + " all PASS")


def main():
    if len(sys.argv) < 3:
        print("usage: smoke.py <host> <port> [data-root]", file=sys.stderr)
        return 2
    host = sys.argv[1]
    try:
        port = int(sys.argv[2])
    except ValueError:
        print(f"invalid port: {sys.argv[2]}", file=sys.stderr)
        return 2
    root = sys.argv[3] if len(sys.argv) > 3 else os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
    try:
        run(host, port, root)
    except StepError as exc:
        print(f"FAIL {exc}", file=sys.stderr)
        return 1
    except Exception as exc:
        print(f"FAIL unexpected error: {type(exc).__name__}: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
