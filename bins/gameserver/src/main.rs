mod boot;
mod combat;
mod item;
mod listen;
mod lua_vm;
mod objects;
mod player;
mod region;
mod store;
mod system_time_task;
mod travel_tables;
mod vi_overlay;
mod world;

use std::env;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use jx_data::DataRoot;

use crate::boot::{boot, print_report};
use crate::region::load_all;
use crate::store::{SqliteStore, Store};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let data = args.next().unwrap_or_else(|| "data/server".to_string());
    let port = args
        .next()
        .and_then(|text| text.parse().ok())
        .unwrap_or(6666);
    let root = match DataRoot::open(&data) {
        Ok(root) => root,
        Err(err) => {
            eprintln!("gameserver: {err}");
            return ExitCode::from(1);
        }
    };
    let report = boot(&root);
    print_report(&root, &report);
    let player_tables = player::PlayerTables::load(&root);
    println!("regions");
    let _ = std::io::stdout().flush();
    let maps = load_all(&root, &report.worlds);
    let cells: usize = maps.iter().map(|map| map.cells).sum();
    let npcs: usize = maps.iter().map(|map| map.npcs.len()).sum();
    println!("loaded {} maps, {cells} cells, {npcs} npcs", maps.len());
    let _ = std::io::stdout().flush();
    let db_path = env::var("JX_DB_PATH")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("data/server.sqlite"));
    if let Some(parent) = db_path.parent() {
        if !parent.as_os_str().is_empty() {
            if let Err(err) = std::fs::create_dir_all(parent) {
                eprintln!("gameserver: cannot create db dir {}: {err}", parent.display());
                return ExitCode::from(1);
            }
        }
    }
    let store: Arc<dyn Store> = match SqliteStore::open(&db_path) {
        Ok(store) => Arc::new(store),
        Err(err) => {
            eprintln!("gameserver: cannot open db {}: {err}", db_path.display());
            return ExitCode::from(1);
        }
    };
    if let Err(err) = listen::serve(port, root, &maps, player_tables, store) {
        eprintln!("gameserver: {err}");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::WorldState;

    fn server_data() -> Option<DataRoot> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        DataRoot::open(path).ok()
    }

    #[test]
    fn boots_the_gameserver_tree() {
        let Some(root) = server_data() else {
            return;
        };
        let report = boot(&root);
        assert!(report.missing.is_empty(), "{:?}", report.missing);
        assert!(report.lua_files >= 500);
        assert_eq!(report.worlds.len(), 61);
        let loaded = report
            .worlds
            .iter()
            .filter(|slot| matches!(slot.state, WorldState::Loaded { .. }))
            .count();
        assert_eq!(loaded, 57);
        assert!(report
            .worlds
            .iter()
            .any(|slot| slot.id == 25 && matches!(slot.state, WorldState::Loaded { .. })));
        assert!(report
            .worlds
            .iter()
            .any(|slot| slot.id == 11 && matches!(slot.state, WorldState::Loaded { .. })));
        assert!(report
            .worlds
            .iter()
            .any(|slot| slot.id == 13 && matches!(slot.state, WorldState::Loaded { .. })));
        assert!(report
            .worlds
            .iter()
            .any(|slot| slot.id == 49 && matches!(slot.state, WorldState::Loaded { .. })));
        assert!(report
            .worlds
            .iter()
            .any(|slot| slot.id == 103 && matches!(slot.state, WorldState::Loaded { .. })));
        assert!(report
            .worlds
            .iter()
            .any(|slot| slot.id == 183 && matches!(slot.state, WorldState::Loaded { .. })));
        assert!(report
            .worlds
            .iter()
            .any(|slot| slot.id == 154 && matches!(slot.state, WorldState::Loaded { .. })));
        assert!(report
            .worlds
            .iter()
            .any(|slot| slot.id == 131 && matches!(slot.state, WorldState::Loaded { .. })));
        assert!(report
            .worlds
            .iter()
            .any(|slot| slot.id == 115 && matches!(slot.state, WorldState::Loaded { .. })));
        assert!(report
            .worlds
            .iter()
            .any(|slot| slot.id == 44 && slot.index == 60 && matches!(slot.state, WorldState::Loaded { .. })));
        for id in [109, 186, 16, 161, 1, 101, 37] {
            assert!(
                report
                    .worlds
                    .iter()
                    .any(|slot| slot.id == id && matches!(slot.state, WorldState::Loaded { .. })),
                "world {id} not Loaded"
            );
        }
        let missing: Vec<i32> = report
            .worlds
            .iter()
            .filter(|slot| slot.state == WorldState::MissingWor)
            .map(|slot| slot.id)
            .collect();
        assert_eq!(missing, vec![63, 64, 88, 89]);
        assert_eq!(report.timer_scripts_missing.len(), 3);
        assert_eq!(report.travel.stats.total_errors(), 0);
        assert_eq!(report.travel.stations.len(), 15);
        assert!(report.vi_overlay.len() > 0);
        assert_eq!(report.string_ids.len(), 8);
        assert_eq!(report.npc_names.len(), 838);
        assert_eq!(report.obj_names.len(), 99);
        assert_eq!(report.item_names.len(), 783);
    }
}
