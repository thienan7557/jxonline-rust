use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use jx_data::{DataRoot, TabFile};

use crate::region::LoadedMap;

/// `defMAX_EXEC_OBJ_SCRIPT_DISTANCE` (server `GameDataDef.h`).
pub const EXEC_DISTANCE: f64 = 200.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjKind {
    Box,
    Prop,
    Other,
}

impl ObjKind {
    fn parse(text: &str) -> Self {
        match text.trim() {
            "Box" => Self::Box,
            "Prop" => Self::Prop,
            _ => Self::Other,
        }
    }

    pub fn protocol_name(self) -> &'static str {
        match self {
            Self::Box => "box",
            Self::Prop => "prop",
            Self::Other => "other",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ObjTemplate {
    pub name: String,
    pub kind: ObjKind,
    pub life_time: u64,
}

#[derive(Debug, Default)]
pub struct ObjTemplateTable {
    rows: HashMap<i32, ObjTemplate>,
}

impl ObjTemplateTable {
    /// `\settings\obj\ObjData.txt`: `DataID`, `Name`, `Kind`, `LifeTime` (frames a hidden prop waits to respawn).
    pub fn load(root: &DataRoot) -> Self {
        let Ok(text) = root.read_text(r"\settings\obj\ObjData.txt") else {
            return Self::default();
        };
        let tab = TabFile::parse(&text);
        let mut rows = HashMap::new();
        for row in 2..=tab.height() {
            let Some(id) = tab.get(row, "DataID").and_then(|v| v.trim().parse::<i32>().ok()) else {
                continue;
            };
            rows.insert(
                id,
                ObjTemplate {
                    name: tab.get(row, "Name").unwrap_or("").trim().to_string(),
                    kind: ObjKind::parse(tab.get(row, "Kind").unwrap_or("")),
                    life_time: tab.get_int(row, "LifeTime", 0).max(0) as u64,
                },
            );
        }
        Self { rows }
    }

    pub fn get(&self, id: i32) -> Option<&ObjTemplate> {
        self.rows.get(&id)
    }
}

#[derive(Debug)]
pub struct ObjInstance {
    /// Server-assigned, 1-based, in load order across the loaded maps. Separate namespace from NPC ids.
    pub id: u32,
    pub world: i32,
    pub template: i32,
    pub name: String,
    pub kind: ObjKind,
    pub x: i32,
    pub y: i32,
    pub script: String,
    /// Frames a hidden prop waits before it shows again (`ObjData.LifeTime`).
    pub life_time: u64,
    /// Frame at which the prop shows again; 0 means visible.
    pub hidden_until: AtomicU64,
    /// Frame at which an open box closes again; 0 means closed.
    pub box_open_until: AtomicU64,
}

impl ObjInstance {
    pub fn interactive(&self) -> bool {
        matches!(self.kind, ObjKind::Box | ObjKind::Prop) && !self.script.is_empty()
    }

    pub fn visible_at(&self, now: u64) -> bool {
        now >= self.hidden_until.load(Ordering::Relaxed)
    }

    pub fn hide_from(&self, now: u64) {
        self.hidden_until
            .store(now.saturating_add(self.life_time.max(1)), Ordering::Relaxed);
    }

    pub fn show(&self) {
        self.hidden_until.store(0, Ordering::Relaxed);
    }

    pub fn box_is_open_at(&self, now: u64) -> bool {
        self.kind == ObjKind::Box && now < self.box_open_until.load(Ordering::Relaxed)
    }

    pub fn open_box_from(&self, now: u64) {
        self.box_open_until
            .store(now.saturating_add(self.life_time.max(1)), Ordering::Relaxed);
    }

    pub fn close_box(&self) {
        self.box_open_until.store(0, Ordering::Relaxed);
    }
}

pub fn build_objs(templates: &ObjTemplateTable, maps: &[LoadedMap]) -> Vec<ObjInstance> {
    let mut out = Vec::new();
    let mut next_id = 1u32;
    for map in maps {
        for s in &map.objs {
            let tpl = templates.get(s.template);
            out.push(ObjInstance {
                id: next_id,
                world: map.id,
                template: s.template,
                name: tpl.map(|t| t.name.clone()).unwrap_or_default(),
                kind: tpl.map(|t| t.kind).unwrap_or(ObjKind::Other),
                x: s.x,
                y: s.y,
                script: s.script.clone(),
                life_time: tpl.map(|t| t.life_time).unwrap_or(0),
                hidden_until: AtomicU64::new(0),
                box_open_until: AtomicU64::new(0),
            });
            next_id += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_open_uses_life_time_and_closes_explicitly() {
        let obj = ObjInstance {
            id: 1,
            world: 53,
            template: 2,
            name: "宝箱2".into(),
            kind: ObjKind::Box,
            x: 0,
            y: 0,
            script: String::new(),
            life_time: 2400,
            hidden_until: AtomicU64::new(0),
            box_open_until: AtomicU64::new(0),
        };
        assert!(!obj.box_is_open_at(100));
        obj.open_box_from(100);
        assert!(obj.box_is_open_at(100));
        assert!(obj.box_is_open_at(2499));
        assert!(!obj.box_is_open_at(2500));
        obj.open_box_from(300);
        obj.close_box();
        assert!(!obj.box_is_open_at(300));
    }

    #[test]
    fn object_templates_read_kind_and_life_time_from_obj_data() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else {
            return;
        };
        let table = ObjTemplateTable::load(&root);
        let jade = table.get(303).expect("紫烟玉佩");
        assert_eq!((jade.name.as_str(), jade.kind, jade.life_time), ("紫烟玉佩", ObjKind::Prop, 2400));
        assert_eq!(table.get(6).expect("路标1").kind, ObjKind::Box);
        assert!(table.get(-1).is_none());
    }
}
