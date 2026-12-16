use std::fs;
use std::io::Write;

use jx_data::{decode_gbk, DataRoot};

use crate::world::{WorldSlot, WorldState};

/// Bytes of `KSPNpc` before the variable-length script name.
const NPC_FIXED: usize = 60;
const TRAP_SECTION: usize = 1;
const NPC_SECTION: usize = 2;
const OBJ_SECTION: usize = 3;
/// Bytes of `KSPObj` before the variable-length script name.
const OBJ_FIXED: usize = 24;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ObjSpawn {
    pub template: i32,
    pub x: i32,
    pub y: i32,
    pub dir: i16,
    pub script: String,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct NpcSpawn {
    pub template: i32,
    pub x: i32,
    pub y: i32,
    pub name: String,
    pub level: i16,
    pub cur_frame: i16,
    pub kind: i16,
    pub script: String,
}

#[derive(Debug)]
pub struct LoadedMap {
    pub id: i32,
    pub folder: String,
    pub cells: usize,
    pub npcs: Vec<NpcSpawn>,
    pub objs: Vec<ObjSpawn>,
    pub spawn_x: i32,
    pub spawn_y: i32,
    /// obstacle kinds per region, keyed by (region x, region y)
    pub obstacles: std::collections::HashMap<(i32, i32), jx_data::Obstacles>,
    /// server traps keyed by global cell `(gx, gy) = (x.div_euclid(32), y.div_euclid(32))` -> `uTrapId`
    pub traps: std::collections::HashMap<(i32, i32), u32>,
}

/// Read every `Region_S.dat` that exists under the map folder.
/// Cells inside the `.wor` rect with no file are left empty.
pub fn load_map(root: &DataRoot, slot: &WorldSlot) -> Option<LoadedMap> {
    let WorldState::Loaded {
        left,
        top,
        right,
        bottom,
        ..
    } = slot.state
    else {
        return None;
    };
    let wor = root.path(&format!(r"\maps\{}.wor", slot.folder))?;
    let map_dir = wor.parent()?.join(wor.file_stem()?);
    let mut npcs = Vec::new();
    let mut objs = Vec::new();
    let mut cells = 0usize;
    let mut obstacles = std::collections::HashMap::new();
    let mut traps = std::collections::HashMap::new();
    if map_dir.is_dir() {
        if let Ok(rows) = fs::read_dir(&map_dir) {
            for row in rows.flatten() {
                let path = row.path();
                if !path.is_dir() {
                    continue;
                }
                let Ok(files) = fs::read_dir(&path) else {
                    continue;
                };
                for file in files.flatten() {
                    let path = file.path();
                    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                        continue;
                    };
                    if !name.to_ascii_lowercase().ends_with("_region_s.dat") {
                        continue;
                    }
                    cells += 1;
                    if let Ok(bytes) = fs::read(&path) {
                        npcs.extend(npcs_in_region(&bytes));
                        objs.extend(objs_in_region(&bytes));
                        // v_<y>/<x>_Region_S.dat
                        let ry = path.parent().and_then(|d| d.file_name()).and_then(|n| n.to_str())
                            .and_then(|n| n.strip_prefix("v_")).and_then(|n| n.parse::<i32>().ok());
                        let rx = name.split('_').next().and_then(|n| n.parse::<i32>().ok());
                        if let (Some(rx), Some(ry)) = (rx, ry) {
                            if let Some(grid) = jx_data::obstacles_of(&bytes) {
                                obstacles.insert((rx, ry), grid);
                            }
                            collect_traps_in_region(&bytes, rx, ry, &mut traps);
                        }
                    }
                }
            }
        }
    }
    let spawn_x = (left + right) / 2 * 512 + 256;
    let spawn_y = (top + bottom) / 2 * 1024 + 512;
    Some(LoadedMap {
        id: slot.id,
        folder: slot.folder.clone(),
        cells,
        npcs,
        objs,
        spawn_x,
        spawn_y,
        obstacles,
        traps,
    })
}

/// Section 3 of `Region_S`: `KObjFileHead` (`u32 count`, 8 reserved bytes), then `count`
/// records of `KSPObj` (24 fixed bytes): `i32 template` (`nTemplateID`, 0), `i16 state` (4),
/// `u16 bioIndex` (6), `i32 x, y, z` (`Pos`, 8/12/16), `char dir` (20), `bool skipPaint` (21),
/// `u16 script_len` (`nScriptNameLen`, 22); each followed by `script_len` bytes of GBK script path.
pub fn objs_in_region(bytes: &[u8]) -> Vec<ObjSpawn> {
    let Some(blob) = section(bytes, OBJ_SECTION) else {
        return Vec::new();
    };
    if blob.len() < 12 {
        return Vec::new();
    }
    let count = u32::from_le_bytes(blob[0..4].try_into().unwrap()) as usize;
    let mut pos = 12;
    let mut objs = Vec::with_capacity(count.min(4096));
    for _ in 0..count {
        if pos + OBJ_FIXED > blob.len() {
            break;
        }
        let template = i32::from_le_bytes(blob[pos..pos + 4].try_into().unwrap());
        let x = i32::from_le_bytes(blob[pos + 8..pos + 12].try_into().unwrap());
        let y = i32::from_le_bytes(blob[pos + 12..pos + 16].try_into().unwrap());
        let dir = i16::from_le_bytes(blob[pos + 20..pos + 22].try_into().unwrap());
        let script_len = u16::from_le_bytes(blob[pos + 22..pos + 24].try_into().unwrap()) as usize;
        pos += OBJ_FIXED;
        if script_len > 256 || pos + script_len > blob.len() {
            break;
        }
        let script = text_field(&blob[pos..pos + script_len]);
        pos += script_len;
        objs.push(ObjSpawn {
            template,
            x,
            y,
            dir,
            script,
        });
    }
    objs
}

pub fn npcs_in_region(bytes: &[u8]) -> Vec<NpcSpawn> {
    let Some(blob) = section(bytes, NPC_SECTION) else {
        return Vec::new();
    };
    if blob.len() < 12 {
        return Vec::new();
    }
    let count = u32::from_le_bytes(blob[0..4].try_into().unwrap()) as usize;
    let mut pos = 12;
    let mut npcs = Vec::with_capacity(count.min(4096));
    for _ in 0..count {
        if pos + NPC_FIXED > blob.len() {
            break;
        }
        let template = i32::from_le_bytes(blob[pos..pos + 4].try_into().unwrap());
        let x = i32::from_le_bytes(blob[pos + 4..pos + 8].try_into().unwrap());
        let y = i32::from_le_bytes(blob[pos + 8..pos + 12].try_into().unwrap());
        let name = text_field(&blob[pos + 16..pos + 48]);
        let level = i16::from_le_bytes(blob[pos + 48..pos + 50].try_into().unwrap());
        let cur_frame = i16::from_le_bytes(blob[pos + 50..pos + 52].try_into().unwrap());
        let kind = i16::from_le_bytes(blob[pos + 54..pos + 56].try_into().unwrap());
        let script_len = u16::from_le_bytes(blob[pos + 58..pos + 60].try_into().unwrap()) as usize;
        pos += NPC_FIXED;
        if script_len > 128 || pos + script_len > blob.len() {
            break;
        }
        let script = text_field(&blob[pos..pos + script_len]);
        pos += script_len;
        npcs.push(NpcSpawn {
            template,
            x,
            y,
            name,
            level,
            cur_frame,
            kind,
            script,
        });
    }
    npcs
}

pub fn collect_traps_in_region(
    bytes: &[u8],
    rx: i32,
    ry: i32,
    out: &mut std::collections::HashMap<(i32, i32), u32>,
) {
    let Some(blob) = section(bytes, TRAP_SECTION) else {
        return;
    };
    if blob.len() < 12 {
        return;
    }
    let count = u32::from_le_bytes(blob[0..4].try_into().unwrap()) as usize;
    if 12 + count * 8 != blob.len() {
        return;
    }
    for i in 0..count {
        let off = 12 + i * 8;
        let cx = blob[off] as usize;
        let cy = blob[off + 1] as usize;
        let num_cell = blob[off + 2] as usize;
        let tid = u32::from_le_bytes(blob[off + 4..off + 8].try_into().unwrap());
        if tid == 0 || cy >= 32 || num_cell == 0 || cx + num_cell > 16 {
            continue;
        }
        for j in 0..num_cell {
            out.insert((rx * 16 + (cx + j) as i32, ry * 32 + cy as i32), tid);
        }
    }
}

fn section(bytes: &[u8], index: usize) -> Option<&[u8]> {
    if bytes.len() < 4 {
        return None;
    }
    let count = u32::from_le_bytes(bytes[0..4].try_into().ok()?) as usize;
    if count > 32 || index >= count {
        return None;
    }
    let table = 4 + count * 8;
    if bytes.len() < table {
        return None;
    }
    let at = 4 + index * 8;
    let offset = u32::from_le_bytes(bytes[at..at + 4].try_into().ok()?) as usize;
    let length = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().ok()?) as usize;
    let start = table + offset;
    bytes.get(start..start + length)
}

fn text_field(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    decode_gbk(&bytes[..end])
        .trim_matches(char::from(0))
        .trim()
        .to_string()
}

// A .wor describes bounds, not whether this installation has a walkable map.
fn playable_spawn(map: &LoadedMap) -> Option<(i32, i32)> {
    let (region, cell) = jx_data::locate(map.spawn_x, map.spawn_y);
    let spawn_cell = (map.spawn_x.div_euclid(32), map.spawn_y.div_euclid(32));
    if !map.traps.contains_key(&spawn_cell)
        && map
            .obstacles
            .get(&region)
            .is_some_and(|grid| !jx_data::is_blocked(grid, cell))
    {
        return Some((map.spawn_x, map.spawn_y));
    }
    let mut best = None;
    for (&(rx, ry), grid) in &map.obstacles {
        for (i, &kind) in grid.iter().enumerate() {
            if kind != jx_data::OBSTACLE_NULL {
                continue;
            }
            let x = rx * 512 + (i as i32 / 32) * 32 + 16;
            let y = ry * 1024 + (i as i32 % 32) * 32 + 16;
            if map
                .traps
                .contains_key(&(x.div_euclid(32), y.div_euclid(32)))
            {
                continue;
            }
            let distance = x.abs_diff(map.spawn_x) as u64 + y.abs_diff(map.spawn_y) as u64;
            let candidate = (distance, x, y);
            if best.is_none_or(|b| candidate < b) {
                best = Some(candidate);
            }
        }
    }
    best.map(|(_, x, y)| (x, y))
}

pub fn load_all(root: &DataRoot, slots: &[WorldSlot]) -> Vec<LoadedMap> {
    let mut maps = Vec::new();
    for slot in slots {
        if !matches!(slot.state, WorldState::Loaded { .. }) {
            continue;
        }
        let Some(mut map) = load_map(root, slot) else {
            eprintln!("  world {}  no region folder  {}", slot.id, slot.folder);
            continue;
        };
        println!(
            "  world {:3}  {} cells  {} npcs  {}",
            map.id,
            map.cells,
            map.npcs.len(),
            map.folder
        );
        let _ = std::io::stdout().flush();
        let Some(spawn) = playable_spawn(&map) else {
            eprintln!("world {} has no playable spawn, skipping", map.id);
            continue;
        };
        (map.spawn_x, map.spawn_y) = spawn;
        maps.push(map);
    }
    maps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_one_npc_from_a_combined_region() {
        let mut npc = Vec::new();
        npc.extend_from_slice(&1u32.to_le_bytes());
        npc.extend_from_slice(&0u32.to_le_bytes());
        npc.extend_from_slice(&0u32.to_le_bytes());
        let mut body = [0u8; NPC_FIXED];
        body[0..4].copy_from_slice(&42i32.to_le_bytes());
        body[4..8].copy_from_slice(&100i32.to_le_bytes());
        body[8..12].copy_from_slice(&200i32.to_le_bytes());
        body[16..22].copy_from_slice(&[0xc3, 0xb7, 0xbb, 0xa8, 0xc2, 0xb9]); // 梅花鹿
        body[48..50].copy_from_slice(&3i16.to_le_bytes());
        body[50..52].copy_from_slice(&19i16.to_le_bytes());
        body[54..56].copy_from_slice(&0i16.to_le_bytes());
        body[58..60].copy_from_slice(&1u16.to_le_bytes());
        npc.extend_from_slice(&body);
        npc.push(0);

        let mut file = Vec::new();
        file.extend_from_slice(&3u32.to_le_bytes());
        for index in 0..3 {
            let (offset, length) = if index == 2 {
                (0u32, npc.len() as u32)
            } else {
                (0, 0)
            };
            file.extend_from_slice(&offset.to_le_bytes());
            file.extend_from_slice(&length.to_le_bytes());
        }
        file.extend_from_slice(&npc);

        let found = npcs_in_region(&file);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].template, 42);
        assert_eq!(found[0].name, "梅花鹿");
        assert_eq!(found[0].cur_frame, 19);
        assert_eq!(found[0].x, 100);
        assert!(found[0].script.is_empty());
    }

    #[test]
    fn reads_one_obj_from_a_combined_region() {
        let mut obj = Vec::new();
        obj.extend_from_slice(&1u32.to_le_bytes());
        obj.extend_from_slice(&[0u8; 8]);
        let mut body = [0u8; OBJ_FIXED];
        body[0..4].copy_from_slice(&303i32.to_le_bytes());
        body[8..12].copy_from_slice(&57712i32.to_le_bytes());
        body[12..16].copy_from_slice(&96746i32.to_le_bytes());
        body[20..22].copy_from_slice(&1i16.to_le_bytes());
        let script = br"\script\a.lua";
        body[22..24].copy_from_slice(&(script.len() as u16 + 1).to_le_bytes());
        obj.extend_from_slice(&body);
        obj.extend_from_slice(script);
        obj.push(0);

        let mut file = Vec::new();
        file.extend_from_slice(&4u32.to_le_bytes());
        for index in 0..4 {
            let (offset, length) = if index == 3 { (0u32, obj.len() as u32) } else { (0, 0) };
            file.extend_from_slice(&offset.to_le_bytes());
            file.extend_from_slice(&length.to_le_bytes());
        }
        file.extend_from_slice(&obj);

        let found = objs_in_region(&file);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].template, found[0].x, found[0].y, found[0].dir), (303, 57712, 96746, 1));
        assert_eq!(found[0].script, r"\script\a.lua");
        assert!(objs_in_region(&file[..file.len() - 5]).is_empty(), "truncated record is dropped");
        assert!(npcs_in_region(&file).is_empty());
    }

    #[test]
    fn real_regions_carry_the_baling_and_tangmen_objs() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else {
            return;
        };
        let slots = crate::world::load_worlds(&root);
        let Some(baling) = slots.iter().find(|slot| slot.id == 53) else {
            return;
        };
        let map = load_map(&root, baling).expect("巴陵县");
        assert_eq!(map.objs.len(), 10);
        let jade: Vec<&ObjSpawn> = map.objs.iter().filter(|o| o.script.ends_with(r"\obj\玉佩.lua")).collect();
        assert_eq!(jade.len(), 1);
        assert_eq!((jade[0].template, jade[0].x, jade[0].y), (303, 57712, 96746));
        assert_eq!(jade[0].script, r"\script\两湖区\巴陵县\obj\玉佩.lua");
        let Some(tangmen) = slots.iter().find(|slot| slot.id == 25) else {
            return;
        };
        let map = load_map(&root, tangmen).expect("唐门");
        assert_eq!(map.objs.len(), 12);
        let portals: Vec<&ObjSpawn> = map.objs.iter().filter(|o| o.script.contains("传送门")).collect();
        assert_eq!(portals.len(), 2);
        let expected = [
            (127376, 167568, r"\script\西南北区\唐门\唐门\obj\西南北区-唐门-传送门1.lua"),
            (112560, 184208, r"\script\西南北区\唐门\唐门\obj\西南北区-唐门-传送门2.lua"),
        ];
        for (x, y, script) in expected {
            let portal = portals.iter().find(|o| o.script == script).expect("portal instance");
            assert_eq!((portal.template, portal.x, portal.y, portal.dir), (39, x, y, 0));
            let (region, cell) = jx_data::locate(x, y);
            let grid = map.obstacles.get(&region).expect("portal region obstacles");
            assert!(!jx_data::is_blocked(grid, cell), "portal cell ({x},{y}) is walkable");
            assert!(!map.traps.contains_key(&(x.div_euclid(32), y.div_euclid(32))));
        }
    }

    #[test]
    fn tangmen_portal_region_files_keep_every_other_section_and_only_grow_the_obj_section() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/server/maps/西南北区/唐门/唐门");
        let first = base.join("v_163/248_Region_S.dat");
        let second = base.join("v_179/219_Region_S.dat");
        let (Ok(first), Ok(second)) = (std::fs::read(first), std::fs::read(second)) else {
            return;
        };
        // 24 fixed + script bytes (NUL included, as the shipped records store it).
        let record = |script: &str| 24 + jx_data::encode_gbk(script).len() + 1;
        let p1 = record(r"\script\西南北区\唐门\唐门\obj\西南北区-唐门-传送门1.lua");
        let p2 = record(r"\script\西南北区\唐门\唐门\obj\西南北区-唐门-传送门2.lua");
        let lens = |b: &[u8]| -> Vec<usize> {
            (0..6)
                .map(|i| u32::from_le_bytes(b[4 + i * 8 + 4..4 + i * 8 + 8].try_into().unwrap()) as usize)
                .collect()
        };
        assert_eq!(lens(&first), vec![2048, 84, 0, 93 + p1, 0, 0]);
        assert_eq!(lens(&second), vec![2048, 0, 0, 12 + p2, 0, 0]);
        assert_eq!(first.len(), 2277 + p1);
        assert_eq!(second.len(), 2100 + 12 + p2);
        assert_eq!(objs_in_region(&first).len(), 2);
        assert_eq!(objs_in_region(&second).len(), 1);
    }

    #[test]
    fn spawn_requires_walkable_data() {
        let mut map = LoadedMap {
            id: 100,
            folder: String::new(),
            cells: 0,
            npcs: Vec::new(),
            objs: Vec::new(),
            spawn_x: 0,
            spawn_y: 0,
            obstacles: Default::default(),
            traps: Default::default(),
        };
        assert_eq!(playable_spawn(&map), None);
        map.obstacles.insert((0, 0), Box::new([1; 512]));
        assert_eq!(playable_spawn(&map), None);
        map.obstacles.get_mut(&(0, 0)).unwrap()[33] = 0;
        assert_eq!(playable_spawn(&map), Some((48, 48)));
        map.traps.insert((1, 1), 42);
        assert_eq!(playable_spawn(&map), None);
    }

    const BALING_RECRUITERS: [(i32, i32, i32, &str); 5] = [
        (189, 50936, 100144, r"\script\两湖区\巴陵县\npc\巴陵_职能_少林罗汉.lua"),
        (186, 51891, 102620, r"\script\两湖区\巴陵县\npc\巴陵_职能_五毒散人.lua"),
        (171, 50608, 102481, r"\script\两湖区\巴陵县\npc\巴陵_职能_翠烟花使.lua"),
        (309, 50439, 100656, r"\script\两湖区\巴陵县\npc\巴陵_职能_昆仑护法.lua"),
        (103, 51214, 99970, r"\script\两湖区\巴陵县\npc\巴陵_职能_丐帮弟子.lua"),
    ];

    #[test]
    fn baling_region_files_carry_exactly_five_new_faction_recruiters() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else {
            return;
        };
        let slots = crate::world::load_worlds(&root);
        let Some(slot) = slots.iter().find(|slot| slot.id == 53) else {
            return;
        };
        let map = load_map(&root, slot).expect("巴陵县");
        assert_eq!(map.npcs.len(), 1169, "1164 original + 5 recruiters");
        let recruiters: Vec<&NpcSpawn> = map.npcs.iter().filter(|n| n.script.contains("巴陵_职能_")).collect();
        assert_eq!(recruiters.len(), 5);
        for (template, x, y, script) in BALING_RECRUITERS {
            let found: Vec<&&NpcSpawn> = recruiters.iter().filter(|n| n.script == script).collect();
            assert_eq!(found.len(), 1, "{script}");
            let n = found[0];
            assert_eq!((n.template, n.x, n.y, n.kind), (template, x, y, 3), "{script}");
            let ((rx, ry), cell) = jx_data::locate(x, y);
            let grid = map.obstacles.get(&(rx, ry)).unwrap_or_else(|| panic!("{script}: no obstacle grid"));
            assert!(!jx_data::is_blocked(grid, cell), "{script}: spawn cell blocked");
        }
        let old_script = r"\script\两湖区\巴陵县\npc\巴陵县_酒店老板对话.lua";
        assert_eq!(map.npcs.iter().filter(|n| n.script == old_script).count(), 1);
        let unchanged_hotel = map.npcs.iter().find(|n| n.script == old_script).unwrap();
        assert_eq!((unchanged_hotel.template, unchanged_hotel.x, unchanged_hotel.y), (212, 51371, 99857));
    }

    #[test]
    fn songjin_world44_loads_its_regions_npcs_and_warp_cells() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else {
            return;
        };
        let slots = crate::world::load_worlds(&root);
        let Some(slot) = slots.iter().find(|slot| slot.id == 44) else {
            panic!("world 44 missing from WorldSet");
        };
        assert_eq!(slot.index, 60);
        assert_eq!(
            slot.state,
            WorldState::Loaded {
                regions: 2585,
                indoor: false,
                left: 52,
                top: 97,
                right: 106,
                bottom: 143,
            }
        );
        let map = load_map(&root, slot).expect("宋金战场");
        assert_eq!(map.cells, 1177, "server Region_S cells inside the .wor rect");
        assert_eq!(map.npcs.len(), 899);
        let by_script = |script: &str| -> Vec<&NpcSpawn> {
            map.npcs.iter().filter(|n| n.script == script).collect()
        };
        assert_eq!(by_script(r"\script\missions\宋金战场PK战\宋兵死亡.lua").len(), 382);
        assert_eq!(by_script(r"\script\missions\宋金战场PK战\金兵死亡.lua").len(), 413);
        let song_head = by_script(r"\script\missions\宋金战场PK战\宋金战场宋方主管Npc.lua");
        assert_eq!(song_head.len(), 1);
        assert_eq!(
            (song_head[0].template, song_head[0].x, song_head[0].y, song_head[0].kind),
            (62, 28501, 143490, 3)
        );
        let jin_head = by_script(r"\script\missions\宋金战场PK战\宋金战场金方主管Npc.lua");
        assert_eq!(jin_head.len(), 1);
        assert_eq!(
            (jin_head[0].template, jin_head[0].x, jin_head[0].y, jin_head[0].kind),
            (61, 50351, 103210, 3)
        );
        for (label, x, y) in [
            ("GameOver Song", 886 * 32, 4499 * 32),
            ("GameOver Jin", 1585 * 32, 3215 * 32),
            ("SJ_JoinS SetPos", 974 * 32, 4171 * 32),
            ("SJ_JoinJ SetPos", 1487 * 32, 3340 * 32),
        ] {
            let (region, cell) = jx_data::locate(x, y);
            let grid = map
                .obstacles
                .get(&region)
                .unwrap_or_else(|| panic!("{label}: no obstacle grid at {region:?}"));
            assert!(!jx_data::is_blocked(grid, cell), "{label}: destination cell blocked");
        }
    }

    #[test]
    fn baling_loads_its_npcs() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else {
            return;
        };
        let slots = crate::world::load_worlds(&root);
        let Some(slot) = slots.iter().find(|slot| slot.id == 53) else {
            return;
        };
        let map = load_map(&root, slot).expect("巴陵县");
        assert!(map.cells > 500, "cells {}", map.cells);
        assert!(map.npcs.len() > 1000, "npcs {}", map.npcs.len());
        let tids: std::collections::HashSet<u32> = map.traps.values().copied().collect();
        for gate_tid in [0x3ff69141, 0x4fd44e3d, 0x755ba406, 0x9399b5e0] {
            assert!(tids.contains(&gate_tid), "missing Baling gate trap 0x{gate_tid:08x}");
        }
    }
}
