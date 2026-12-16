//! Equipment catalog, ground loot drops, and player equipment/bag items.

use std::collections::HashMap;

use jx_data::{DataRoot, TabFile};
use serde::{Deserialize, Serialize};

use crate::vi_overlay::ItemNames;

pub const EQUIP_SLOT_COUNT: usize = 10;
pub const BAG_CAPACITY: usize = 30;
pub const STORAGE_CAPACITY: usize = 60;

/// `ItemInstance::detail` sentinel for `item_townportal` (genre 5) rows of `TownPortal.txt`; never an equip detail (0..=9).
pub const TOWN_PORTAL_DETAIL: u8 = 100;
/// `ITEMGENRE::item_townportal` in `KItem.h`.
const GENRE_TOWN_PORTAL: i32 = 5;

#[allow(dead_code)]
pub const EQUIP_SLOT_NAMES: [&str; EQUIP_SLOT_COUNT] = [
    "Mũ",
    "Dây chuyền",
    "Vũ khí",
    "Áo",
    "Đai lưng",
    "Bao tay",
    "Nhẫn 1",
    "Nhẫn 2",
    "Ngọc bội",
    "Giày",
];

/// Exact VLTK (`KItemList::ms_ActivedEquip`) activator pairs for each of the 10 equipment slots.
pub const ACTIVATED_BY: [[usize; 2]; EQUIP_SLOT_COUNT] = [
    [3, 1], // 0 Mũ         <- Áo, Dây chuyền
    [4, 7], // 1 Dây chuyền <- Đai lưng, Nhẫn 2
    [1, 3], // 2 Vũ khí     <- Dây chuyền, Áo
    [7, 4], // 3 Áo         <- Nhẫn 2, Đai lưng
    [8, 5], // 4 Đai lưng   <- Ngọc bội, Bao tay
    [9, 6], // 5 Bao tay    <- Giày, Nhẫn 1
    [2, 0], // 6 Nhẫn 1     <- Vũ khí, Mũ
    [5, 8], // 7 Nhẫn 2     <- Bao tay, Ngọc bội
    [9, 6], // 8 Ngọc bội   <- Giày, Nhẫn 1
    [2, 0], // 9 Giày       <- Vũ khí, Mũ
];

/// Five-elements mutual generation (`KMath.cpp`: Kim 0 -> Thủy 2 -> Mộc 1 -> Hỏa 3 -> Thổ 4 -> Kim 0).
pub fn accrues(src: u8, dst: u8) -> bool {
    matches!((src, dst), (0, 2) | (2, 1) | (1, 3) | (3, 4) | (4, 0))
}

/// Which source element generates `dst`.
#[allow(dead_code)]
pub fn accrued_by(dst: u8) -> u8 {
    match dst {
        0 => 4,
        1 => 2,
        2 => 0,
        3 => 1,
        4 => 3,
        _ => 0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MagicLine {
    pub attr_id: u16,
    pub val: i32,
}

pub fn equip_slots_for_detail(detail: u8) -> &'static [usize] {
    match detail {
        0 | 1 => &[2],    // melee / range weapon -> Vũ khí
        2 => &[3],        // armor -> Áo
        3 => &[6, 7],     // ring -> Nhẫn 1 / Nhẫn 2
        4 => &[1],        // amulet -> Dây chuyền
        5 => &[9],        // boot -> Giày
        6 => &[4],        // belt -> Đai lưng
        7 => &[0],        // helm -> Mũ
        8 => &[5],        // cuff -> Bao tay
        9 => &[8],        // pendant -> Ngọc bội
        _ => &[],
    }
}

#[derive(Clone, Debug)]
pub struct ItemTemplate {
    pub genre: i32,
    pub name: String,
    pub detail: u8,
    pub particular: u8,
    pub level: i32,
    pub req_level: i32,
    /// `magic_requiresex` (38): `None` = unisex, `Some(0)` = Male, `Some(1)` = Female.
    pub req_sex: Option<u8>,
    pub price: i32,
    pub icon: String,
    pub obj_idx: i32,
    pub min_dmg: i32,
    pub max_dmg: i32,
    pub defense: i32,
    pub medicine: [(i32, i32, i32); 2],
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ItemInstance {
    pub uid: u32,
    pub name: String,
    pub detail: u8,
    pub particular: u8,
    pub series: u8, // 0 Kim, 1 Mộc, 2 Thủy, 3 Hỏa, 4 Thổ
    pub level: i32,
    pub req_level: i32,
    /// `magic_requiresex` (38): `None` = unisex, `Some(0)` = Male, `Some(1)` = Female.
    pub req_sex: Option<u8>,
    pub quality: u8, // 0 = normal (white), 1 = magic (blue)
    pub price: i32,
    pub icon: String,
    pub obj_idx: i32,
    pub min_dmg: i32,
    pub max_dmg: i32,
    pub defense: i32,
    /// Up to 6 magic attributes: even indices (0, 2, 4) = dòng hiện, odd indices (1, 3, 5) = dòng ẩn.
    pub magic: Vec<MagicLine>,
}

impl ItemInstance {
    pub fn protocol_fields(&self, active_count: u8, item_names: &ItemNames) -> String {
        let magic_csv = if self.magic.is_empty() {
            "none".to_string()
        } else {
            self.magic
                .iter()
                .map(|m| format!("{}:{}", m.attr_id, m.val))
                .collect::<Vec<_>>()
                .join(",")
        };
        let icon = if self.icon.is_empty() {
            "none".to_string()
        } else {
            self.icon.replace(' ', "_")
        };
        let name = item_names.display(&self.name).replace(' ', "_");
        let req_sex = self.req_sex.map(|s| s as i32).unwrap_or(-1);
        format!(
            "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
            self.uid,
            self.detail,
            self.particular,
            self.series,
            self.level,
            self.req_level,
            req_sex,
            self.quality,
            active_count,
            self.min_dmg,
            self.max_dmg,
            self.defense,
            self.price,
            magic_csv,
            icon,
            name
        )
    }
}

#[derive(Clone, Debug)]
pub enum GroundKind {
    Money(i32),
    Item(ItemInstance),
}

#[derive(Clone, Debug)]
pub struct GroundItem {
    pub id: u32,
    pub world: i32,
    pub x: i32,
    pub y: i32,
    pub spawned_tick: u64,
    pub kind: GroundKind,
}

impl GroundItem {
    pub fn obj_idx(&self) -> i32 {
        match &self.kind {
            GroundKind::Money(amt) => {
                if *amt <= 200 {
                    267
                } else if *amt <= 1000 {
                    268
                } else if *amt <= 5000 {
                    269
                } else if *amt <= 10000 {
                    270
                } else {
                    271
                }
            }
            GroundKind::Item(item) => item.obj_idx,
        }
    }

    pub fn protocol_line(&self, item_names: &ItemNames) -> String {
        let obj = self.obj_idx();
        match &self.kind {
            GroundKind::Money(amt) => {
                format!(
                    "drop {} {} {} money {} 0 {} {}_lượng\n",
                    self.id, self.x, self.y, obj, amt, amt
                )
            }
            GroundKind::Item(item) => {
                format!(
                    "drop {} {} {} item {} {} {} {}\n",
                    self.id,
                    self.x,
                    self.y,
                    obj,
                    item.quality,
                    item.level,
                    item_names.display(&item.name).replace(' ', "_")
                )
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct MagicAttrRow {
    pub is_prefix: bool,
    pub series_req: Option<u8>,
    pub req_level: i32,
    pub attr_id: u16,
    pub min_val: i32,
    pub max_val: i32,
    pub drop_rates: [i32; 10],
}

#[derive(Clone, Debug)]
pub struct TownPortalTemplate {
    pub name: String,
    pub price: i32,
    pub icon: String,
    pub obj_idx: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct GoodsRow {
    pub genre: i32,
    pub detail: i32,
    pub particular: i32,
    #[allow(dead_code)]
    pub series: i32,
    pub level: i32,
}

#[derive(Clone, Default)]
pub struct ItemCatalog {
    pub templates: Vec<ItemTemplate>,
    /// Rows of `\settings\item\TownPortal.txt` whose `道具种类` is `item_townportal`; an empty set when the file is missing.
    pub town_portals: Vec<TownPortalTemplate>,
    pub magic_rows: Vec<MagicAttrRow>,
    pub buy_rows: Vec<Vec<i32>>,
    pub goods_rows: Vec<GoodsRow>,
    pub goods_lookup: HashMap<(i32, i32, i32, i32), usize>,
    /// Number of templates loaded from the original 10 equipment files (the pre-existing drop pool).
    pub legacy_equipment_len: usize,
}

fn splitmix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl ItemCatalog {
    pub fn load(root: &DataRoot) -> Self {
        const FILES: &[(&str, u8)] = &[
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
            (r"\settings\item\horse.txt", 10),
        ];

        let mut templates = Vec::new();
        let mut goods_lookup: HashMap<(i32, i32, i32, i32), usize> = HashMap::new();
        let mut legacy_equipment_len = 0;
        for (file_idx, &(vpath, default_detail)) in FILES.iter().enumerate() {
            if file_idx == 10 {
                legacy_equipment_len = templates.len();
            }
            let Ok(txt) = root.read_text(vpath) else { continue };
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let name = tab.get(row, "名称").unwrap_or("").trim().to_string();
                if name.is_empty() {
                    continue;
                }
                let detail = tab.get_int(row, "具体类别", default_detail as i32).clamp(0, 255) as u8;
                let particular = tab.get_int(row, "详细类别", 0).clamp(0, 255) as u8;
                let level = tab.get_int(row, "等级", 1).clamp(1, 10);
                let price = tab.get_int(row, "价格", 100).max(1);
                let icon = tab.get(row, "动画文件名").unwrap_or("").trim().to_string();
                let obj_idx = tab.get_int(row, "对应物件索引", 22).max(1);

                let mut min_dmg = 0;
                let mut max_dmg = 0;
                let mut defense = 0;
                for i in 1..=3 {
                    let ty = tab.get_int(row, &format!("基础属性{i}类型"), 0);
                    let vmin = tab.get_int(row, &format!("基础属性{i}最小值"), 0);
                    let vmax = tab.get_int(row, &format!("基础属性{i}最大值"), vmin).max(vmin);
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
                    match ty {
                        36 => {
                            req_level = Some(tab.get_int(row, &format!("需求属性{i}数值"), 1).max(1));
                        }
                        38 => {
                            let v = tab.get_int(row, &format!("需求属性{i}数值"), -1);
                            if v == 0 || v == 1 {
                                req_sex = Some(v as u8);
                            }
                        }
                        _ => {}
                    }
                }
                let req_level = req_level.unwrap_or_else(|| if level <= 1 { 1 } else { (level - 1) * 7 });

                let idx = templates.len();
                goods_lookup
                    .entry((0, detail as i32, particular as i32, level))
                    .or_insert(idx);
                templates.push(ItemTemplate {
                    genre: 0,
                    name,
                    detail,
                    particular,
                    level,
                    req_level,
                    req_sex,
                    price,
                    icon,
                    obj_idx,
                    min_dmg,
                    max_dmg,
                    defense,
                    medicine: [(0, 0, 0); 2],
                });
            }
        }

        if let Ok(txt) = root.read_text(r"\settings\item\potion.txt") {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let name = tab.get(row, "名称").unwrap_or("").trim().to_string();
                if name.is_empty() {
                    continue;
                }
                let detail = tab.get_int(row, "具体类别", 0).clamp(0, 255) as u8;
                let particular = tab.get_int(row, "详细类别", 0).clamp(0, 255) as u8;
                let level = tab.get_int(row, "等级", 1).max(1);
                let price = tab.get_int(row, "价格", 100).max(1);
                let icon = tab.get(row, "动画文件名").unwrap_or("").trim().to_string();
                let obj_idx = tab.get_int(row, "对应物件索引", 22).max(1);
                let medicine = [
                    (
                        tab.get_int(row, "药品属性1", 0),
                        tab.get_int(row, "属性1数值", 0),
                        tab.get_int(row, "属性1时间(游戏循环数）", 0),
                    ),
                    (
                        tab.get_int(row, "药品属性2", 0),
                        tab.get_int(row, "属性2数值", 0),
                        tab.get_int(row, "属性2时间", 0),
                    ),
                ];
                let idx = templates.len();
                goods_lookup
                    .entry((1, detail as i32, particular as i32, level))
                    .or_insert(idx);
                templates.push(ItemTemplate {
                    genre: 1,
                    name,
                    detail,
                    particular,
                    level,
                    req_level: 1,
                    req_sex: None,
                    price,
                    icon,
                    obj_idx,
                    min_dmg: 0,
                    max_dmg: 0,
                    defense: 0,
                    medicine,
                });
            }
        }

        if let Ok(txt) = root.read_text(r"\settings\item\questkey.txt") {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let name = tab.get(row, "名称").unwrap_or("").trim().to_string();
                if name.is_empty() {
                    continue;
                }
                let detail = tab.get_int(row, "具体类别", 0).clamp(0, 255) as u8;
                let particular = tab.get_int(row, "详细类别", 0).clamp(0, 255) as u8;
                let icon = tab.get(row, "动画文件名").unwrap_or("").trim().to_string();
                let obj_idx = tab.get_int(row, "对应物件索引", 22).max(1);
                let idx = templates.len();
                goods_lookup
                    .entry((4, detail as i32, particular as i32, 1))
                    .or_insert(idx);
                templates.push(ItemTemplate {
                    genre: 4,
                    name,
                    detail,
                    particular,
                    level: 1,
                    req_level: 1,
                    req_sex: None,
                    price: 100,
                    icon,
                    obj_idx,
                    min_dmg: 0,
                    max_dmg: 0,
                    defense: 0,
                    medicine: [(0, 0, 0); 2],
                });
            }
        }

        const RATE_COLS: [&str; 10] = [
            "近程武器",
            "暗器",
            "盔甲",
            "戒指",
            "项链",
            "靴子",
            "腰带",
            "头盔",
            "护腕",
            "腰坠",
        ];
        let mut magic_rows = Vec::new();
        if let Ok(txt) = root.read_text(r"\settings\item\magicattrib.txt") {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let attr_id = tab.get_int(row, "属性调整类别", 0);
                if attr_id <= 0 {
                    continue;
                }
                let is_prefix = tab.get_int(row, "是否前缀", 0) == 1;
                let series_req = tab
                    .get(row, "五行属性要求")
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .and_then(|s| s.parse::<u8>().ok())
                    .filter(|&s| s < 5);
                let req_level = tab.get_int(row, "等级要求", 1).max(1);
                let min_val = tab.get_int(row, "参数1最小值", 0);
                let max_val = tab.get_int(row, "参数1最大值", min_val).max(min_val);
                let mut drop_rates = [0i32; 10];
                for (i, col) in RATE_COLS.iter().enumerate() {
                    drop_rates[i] = tab.get_int(row, col, 0).max(0);
                }
                if drop_rates.iter().all(|&r| r == 0) {
                    continue;
                }
                magic_rows.push(MagicAttrRow {
                    is_prefix,
                    series_req,
                    req_level,
                    attr_id: attr_id as u16,
                    min_val,
                    max_val,
                    drop_rates,
                });
            }
        }

        let mut buy_rows = Vec::new();
        if let Ok(txt) = root.read_text(r"\settings\buysell.txt") {
            for line in txt.lines().skip(1) {
                let row: Vec<i32> = line
                    .split_whitespace()
                    .filter_map(|t| t.parse::<i32>().ok())
                    .filter(|&c| c > 0)
                    .collect();
                if !row.is_empty() {
                    buy_rows.push(row);
                }
            }
        }

        let mut town_portals = Vec::new();
        if let Ok(txt) = root.read_text(r"\settings\item\TownPortal.txt") {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let name = tab.get(row, "名称").unwrap_or("").trim().to_string();
                if name.is_empty() || tab.get_int(row, "道具种类", -1) != GENRE_TOWN_PORTAL {
                    continue;
                }
                let price = tab.get_int(row, "价格", 1).max(1);
                let icon = tab.get(row, "动画文件名").unwrap_or("").trim().to_string();
                let obj_idx = tab.get_int(row, "对应物件索引", 22).max(1);
                let particular = u8::try_from(town_portals.len()).unwrap_or(255);
                let idx = templates.len();
                goods_lookup
                    .entry((GENRE_TOWN_PORTAL, 0, 0, 1))
                    .or_insert(idx);
                templates.push(ItemTemplate {
                    genre: GENRE_TOWN_PORTAL,
                    name: name.clone(),
                    detail: TOWN_PORTAL_DETAIL,
                    particular,
                    level: 1,
                    req_level: 1,
                    req_sex: None,
                    price,
                    icon: icon.clone(),
                    obj_idx,
                    min_dmg: 0,
                    max_dmg: 0,
                    defense: 0,
                    medicine: [(0, 0, 0); 2],
                });
                town_portals.push(TownPortalTemplate {
                    name,
                    price,
                    icon,
                    obj_idx,
                });
            }
        }

        let mut goods_rows = Vec::new();
        if let Ok(txt) = root.read_text(r"\settings\goods.txt") {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                goods_rows.push(GoodsRow {
                    genre: tab.get_int(row, "道具种类", -1),
                    detail: tab.get_int(row, "具体类别", -1),
                    particular: tab.get_int(row, "详细类别", -1),
                    series: tab.get_int(row, "五行属性", -1),
                    level: tab.get_int(row, "等级", -1),
                });
            }
        }

        Self {
            templates,
            town_portals,
            magic_rows,
            buy_rows,
            goods_rows,
            goods_lookup,
            legacy_equipment_len,
        }
    }

    #[allow(dead_code)]
    pub fn make_town_portal(&self, idx: usize, uid: u32) -> Option<ItemInstance> {
        let tpl = self.town_portals.get(idx)?;
        Some(ItemInstance {
            uid,
            name: tpl.name.clone(),
            detail: TOWN_PORTAL_DETAIL,
            particular: u8::try_from(idx).ok()?,
            series: 0,
            level: 1,
            req_level: 1,
            req_sex: None,
            quality: 0,
            price: tpl.price,
            icon: tpl.icon.clone(),
            obj_idx: tpl.obj_idx,
            min_dmg: 0,
            max_dmg: 0,
            defense: 0,
            magic: Vec::new(),
        })
    }

    pub fn is_town_portal(&self, item: &ItemInstance) -> bool {
        item.detail == TOWN_PORTAL_DETAIL
            && self
                .town_portals
                .get(item.particular as usize)
                .is_some_and(|t| t.name == item.name)
    }

    pub fn shop_goods(&self, sale_id: i32) -> Vec<usize> {
        let row = usize::try_from(sale_id).ok().and_then(|id| self.buy_rows.get(id.checked_sub(1)?));
        let Some(row) = row else {
            return Vec::new();
        };
        row.iter()
            .filter_map(|&code| {
                let idx = usize::try_from(code.checked_sub(1)?).ok()?;
                let goods = self.goods_rows.get(idx)?;
                if !matches!(goods.genre, 0 | 1 | GENRE_TOWN_PORTAL) {
                    return None;
                }
                self.goods_lookup
                    .get(&(goods.genre, goods.detail, goods.particular, goods.level))
                    .copied()
            })
            .collect()
    }

    fn template_for(&self, item: &ItemInstance) -> Option<&ItemTemplate> {
        self.templates.iter().find(|t| {
            t.name == item.name
                && t.detail == item.detail
                && t.particular == item.particular
                && t.level == item.level
                && t.icon == item.icon
        })
    }

    pub fn item_genre(&self, item: &ItemInstance) -> i32 {
        self.template_for(item).map_or(0, |t| t.genre)
    }

    pub fn medicine_attribs(&self, item: &ItemInstance) -> Option<[(i32, i32, i32); 2]> {
        let tpl = self.template_for(item)?;
        (tpl.genre == 1).then_some(tpl.medicine)
    }

    #[allow(dead_code)]
    pub fn find_template(&self, detail: u8, particular: u8, level: i32) -> Option<usize> {
        self.find_template_in_genre(0, detail, particular, level)
    }

    pub fn find_template_in_genre(
        &self,
        genre: i32,
        detail: u8,
        particular: u8,
        level: i32,
    ) -> Option<usize> {
        self.templates.iter().position(|t| {
            t.genre == genre
                && t.detail == detail
                && t.particular == particular
                && t.level == level
        })
    }

    pub fn make_shop_item(&self, tpl_idx: usize, uid: u32, series: u8) -> Option<ItemInstance> {
        let tpl = self.templates.get(tpl_idx)?;
        Some(ItemInstance {
            uid,
            name: tpl.name.clone(),
            detail: tpl.detail,
            particular: tpl.particular,
            series,
            level: tpl.level,
            req_level: tpl.req_level,
            req_sex: tpl.req_sex,
            quality: 0,
            price: tpl.price,
            icon: tpl.icon.clone(),
            obj_idx: tpl.obj_idx,
            min_dmg: tpl.min_dmg,
            max_dmg: tpl.max_dmg,
            defense: tpl.defense,
            magic: Vec::new(),
        })
    }

    /// Script `AddItem`: mirrors `KItemSet::Add` (`Gen_Equipment` / `Gen_Medicine`).
    /// `luck` is arg6 (`nLuck`); `item_levels` is args 7..12 (`nItemLevel[0..5]`).
    pub fn make_add_item(
        &self,
        tpl_idx: usize,
        uid: u32,
        series: u8,
        luck: i32,
        item_levels: [i32; 6],
        seed: u64,
    ) -> Option<ItemInstance> {
        let tpl = self.templates.get(tpl_idx)?;
        let mut item = self.make_shop_item(tpl_idx, uid, series)?;
        if tpl.genre != 0 {
            return Some(item);
        }
        let magic = self.gen_script_magic(tpl.detail, series, luck, item_levels, seed);
        if !magic.is_empty() {
            item.quality = 1;
            for (idx, line) in magic.iter().enumerate() {
                if idx % 2 == 0 && line.attr_id == 42 {
                    item.req_level = (item.req_level * (100 - line.val).max(10) / 100).max(1);
                }
            }
            item.magic = magic;
        }
        Some(item)
    }

    /// Mirrors `KItemGenerator::Gen_MagicAttrib`:
    /// alternating prefix/postfix slots, `nDecide = rand(0..99) / (1 + luck*20/100)`,
    /// `drop_rate[detail] > nDecide`, `req_level <= slot_level`, matching series,
    /// distinct attr ids, uniform candidate pick and uniform value in [min, max].
    fn gen_script_magic(
        &self,
        detail: u8,
        series: u8,
        luck: i32,
        item_levels: [i32; 6],
        seed: u64,
    ) -> Vec<MagicLine> {
        let detail_idx = usize::from(detail);
        if detail_idx >= 10 {
            return Vec::new();
        }
        let mut state = seed;
        let mut next = || {
            state = splitmix(state);
            state
        };
        let mut magic = Vec::new();
        let mut chosen_attrs: Vec<u16> = Vec::new();
        for (slot, &ma_level) in item_levels.iter().enumerate() {
            if ma_level == 0 || !(1..=10).contains(&ma_level) {
                break;
            }
            let want_prefix = slot % 2 == 0;
            let divisor = (1 + luck * 20 / 100).max(1);
            let n_decide = (next() % 100) as i32 / divisor;
            let candidates: Vec<&MagicAttrRow> = self
                .magic_rows
                .iter()
                .filter(|row| {
                    row.is_prefix == want_prefix
                        && row.req_level <= ma_level
                        && row.series_req.is_none_or(|s| s == series)
                        && row.drop_rates[detail_idx] > 0
                        && row.drop_rates[detail_idx] > n_decide
                        && !chosen_attrs.contains(&row.attr_id)
                })
                .collect();
            if candidates.is_empty() {
                break;
            }
            let pick = (next() % candidates.len() as u64) as usize;
            let row = candidates[pick];
            let span = (row.max_val - row.min_val + 1).max(1) as u64;
            let val = row.min_val + (next() % span) as i32;
            chosen_attrs.push(row.attr_id);
            magic.push(MagicLine { attr_id: row.attr_id, val });
        }
        magic
    }

    pub fn shop_lines(&self, sale_id: i32, item_names: &ItemNames) -> String {
        let goods = self.shop_goods(sale_id);
        let mut out = format!("shop {sale_id} {}\n", goods.len());
        for idx in goods {
            let t = &self.templates[idx];
            out.push_str(&format!(
                "goods {idx} {} {} {} {} {} {} {}\n",
                t.detail,
                t.particular,
                t.level,
                t.price,
                t.req_level,
                t.icon.replace(' ', "_"),
                item_names.display(&t.name).replace(' ', "_")
            ));
        }
        out.push_str("shop_end\n");
        out
    }

    pub fn roll_money_drop(npc_level: i16, seed: u64) -> i32 {
        let lv = (npc_level as i32).clamp(1, 100);
        let r = splitmix(seed ^ 0x4D4F_4E45);
        15 + (lv - 1) * 8 + (r % 26) as i32
    }

    pub fn roll_equip_drop(&self, npc_level: i16, uid: u32, seed: u64) -> Option<ItemInstance> {
        let drop_templates = &self.templates[..self.legacy_equipment_len.min(self.templates.len())];
        if drop_templates.is_empty() {
            return None;
        }
        let r0 = splitmix(seed ^ 0x4954_454D);
        if (r0 % 100) >= 65 {
            return None;
        }
        let max_lv = ((npc_level as i32 + 9) / 10).clamp(1, 5);
        let pool: Vec<&ItemTemplate> = drop_templates
            .iter()
            .filter(|t| t.level <= max_lv)
            .collect();
        let cand = if pool.is_empty() {
            drop_templates.iter().collect()
        } else {
            pool
        };
        let r1 = splitmix(seed ^ 0x5049_434B);
        let tpl = cand[(r1 as usize) % cand.len()];
        let series = (splitmix(seed ^ 0x5345_5249) % 5) as u8;
        let detail_idx = (tpl.detail as usize).min(9);

        let mut magic: Vec<MagicLine> = Vec::new();
        if !self.magic_rows.is_empty() {
            let base_ma_lv = tpl.level.clamp(1, 10);
            for slot in 0..6u64 {
                // Mirrors MagicRate=3 from npcdroprate.ini / KNpc::DropItem
                if splitmix(seed ^ 0x4D41_4749 ^ (slot.wrapping_add(1).wrapping_mul(0x9E37_79B9))) % 3 == 0 {
                    break;
                }
                let want_prefix = (slot & 1) == 0;
                let mut picked: Option<&MagicAttrRow> = None;
                for cap in [base_ma_lv, (base_ma_lv + 1).max(2), (base_ma_lv + 2).max(3)] {
                    let rows: Vec<&MagicAttrRow> = self
                        .magic_rows
                        .iter()
                        .filter(|m| {
                            m.is_prefix == want_prefix
                                && m.drop_rates[detail_idx] > 0
                                && m.req_level <= cap
                                && (m.series_req.is_none() || m.series_req == Some(series))
                                && !magic.iter().any(|existing| existing.attr_id == m.attr_id)
                        })
                        .collect();
                    if rows.is_empty() {
                        continue;
                    }
                    let total_w: i64 = rows.iter().map(|m| m.drop_rates[detail_idx] as i64).sum();
                    if total_w <= 0 {
                        continue;
                    }
                    let mut roll = (splitmix(seed ^ 0x5745_4947 ^ slot.wrapping_mul(0x517C_C1B7)) as i64)
                        .rem_euclid(total_w);
                    for m in rows {
                        let w = m.drop_rates[detail_idx] as i64;
                        if roll < w {
                            picked = Some(m);
                            break;
                        }
                        roll -= w;
                    }
                    if picked.is_some() {
                        break;
                    }
                }
                let Some(row) = picked else { break };
                let span = (row.max_val - row.min_val + 1).max(1) as u64;
                let val = row.min_val
                    + (splitmix(seed ^ 0x5641_4C55 ^ slot.wrapping_mul(0x94D0_49BB)) % span) as i32;
                magic.push(MagicLine {
                    attr_id: row.attr_id,
                    val,
                });
            }
        }

        let mut req_level = tpl.req_level;
        for (idx, line) in magic.iter().enumerate() {
            if idx % 2 == 0 && line.attr_id == 42 {
                req_level = (req_level * (100 - line.val).max(10) / 100).max(1);
            }
        }
        let quality = if magic.is_empty() { 0 } else { 1 };
        let price = tpl.price.saturating_mul(1 + (magic.len() as i32 + 1) / 2);

        Some(ItemInstance {
            uid,
            name: tpl.name.clone(),
            detail: tpl.detail,
            particular: tpl.particular,
            series,
            level: tpl.level,
            req_level,
            req_sex: tpl.req_sex,
            quality,
            price,
            icon: tpl.icon.clone(),
            obj_idx: tpl.obj_idx,
            min_dmg: tpl.min_dmg,
            max_dmg: tpl.max_dmg,
            defense: tpl.defense,
            magic,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn server_data() -> Option<DataRoot> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        DataRoot::open(path).ok()
    }

    fn item_names() -> ItemNames {
        ItemNames::load_from_path(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/vi/item_names.tsv"),
        )
    }

    #[test]
    fn loads_real_jx_equipment_tables_covering_all_slots() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        assert!(cat.templates.len() >= 300, "loaded only {} templates", cat.templates.len());
        assert!(cat.magic_rows.len() >= 150, "loaded only {} magic rows", cat.magic_rows.len());
        for d in 0..=9u8 {
            assert!(
                cat.templates.iter().any(|t| t.detail == d),
                "missing detail type {d}"
            );
            assert!(!equip_slots_for_detail(d).is_empty());
        }
        assert!(cat.templates.iter().any(|t| t.req_sex == Some(0)), "expected male-only items");
        assert!(cat.templates.iter().any(|t| t.req_sex == Some(1)), "expected female-only items");
        // Verify closed five-element generation cycle: Kim(0)->Thủy(2)->Mộc(1)->Hỏa(3)->Thổ(4)->Kim(0)
        for s in 0..5u8 {
            let src = accrued_by(s);
            assert!(accrues(src, s));
            for other in 0..5u8 {
                assert_eq!(accrues(other, s), other == src);
            }
        }
    }

    #[test]
    fn shop_goods_opens_the_same_buysell_row_as_the_original_sale() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        assert_eq!(cat.buy_rows.len(), 152);
        assert_eq!(cat.goods_rows.len(), 539);
        assert_eq!(cat.templates.len(), 827);
        assert_eq!(cat.templates[0].name, "铁匕首");
        assert_eq!(cat.templates[25].name, "杆棒");
        assert_eq!(cat.templates[445].name, "赤血钗");
        assert_eq!(cat.templates[446].name, "琉璃钗");
        assert_eq!(cat.templates[499].name, "羊脂白玉");
        assert_eq!(cat.templates[500].name, "劣黄马");
        assert_eq!(cat.templates[560].name, "金创药（小）");
        assert_eq!(cat.templates[584].name, "龙延化毒丹");
        assert_eq!(cat.templates[826].name, "土地符");
        assert_eq!(
            (cat.goods_rows[0].genre, cat.goods_rows[0].detail, cat.goods_rows[0].particular, cat.goods_rows[0].level),
            (1, 0, 0, 1)
        );
        assert_eq!(
            (cat.goods_rows[25].genre, cat.goods_rows[25].detail, cat.goods_rows[25].particular, cat.goods_rows[25].series, cat.goods_rows[25].level),
            (0, 0, 0, 4, 1)
        );
        assert_eq!(cat.shop_goods(37), [0, 10, 20, 30, 40, 50]);
        let smith_names: Vec<&str> = cat
            .shop_goods(37)
            .into_iter()
            .map(|i| cat.templates[i].name.as_str())
            .collect();
        assert_eq!(
            smith_names,
            ["铁匕首", "腰刀", "烧火棍", "铁枪", "蒜头锤", "峨嵋刺"]
        );
        assert_eq!(
            cat.shop_goods(38),
            [130, 131, 160, 161, 360, 361, 380, 381, 260, 261, 270, 271, 300, 310, 460, 470, 826]
        );
        assert_eq!(cat.templates[826].name, "土地符");
        assert_eq!(cat.shop_goods(39), [560, 561, 565, 566, 575, 580, 581]);
        let shop39_names: Vec<&str> = cat
            .shop_goods(39)
            .into_iter()
            .map(|i| cat.templates[i].name.as_str())
            .collect();
        assert_eq!(
            shop39_names,
            ["金创药（小）", "金创药（中）", "凝神丹（小）", "凝神丹（中）", "三花散", "青牛解毒散", "藿香正气丸"]
        );
        assert_eq!(cat.buy_rows[98].first(), Some(&656));
        assert_eq!(
            cat.shop_goods(99),
            [560, 561, 562, 563, 564, 565, 566, 567, 568, 569, 570, 571, 572, 573, 574, 580, 581, 582, 583, 584]
        );
        let shop99_names: Vec<&str> = cat
            .shop_goods(99)
            .into_iter()
            .map(|i| cat.templates[i].name.as_str())
            .collect();
        assert_eq!(shop99_names[0], "金创药（小）");
        assert_eq!(shop99_names[3], "回天丹");
        assert_eq!(shop99_names[19], "龙延化毒丹");
        assert!(
            cat.shop_goods(99).iter().all(|&i| (560..585).contains(&i)),
            "Sale(99) must sell only potion templates, got {:?}",
            cat.shop_goods(99)
        );
        assert_eq!(cat.buy_rows[99], [683, 684, 685, 686]);
        assert!(cat.shop_goods(100).is_empty());
        for id in [i32::MIN, -1, 0, 153, i32::MAX] {
            assert!(cat.shop_goods(id).is_empty(), "Sale({id})");
        }
    }

    #[test]
    fn potion_templates_carry_the_real_attrib_columns() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        let med = |detail: u8, level: i32| {
            cat.templates
                .iter()
                .find(|t| t.genre == 1 && t.detail == detail && t.level == level)
                .expect("potion row")
                .medicine
        };
        assert_eq!(med(0, 1), [(153, 10, 100), (0, 0, 0)]);
        assert_eq!(med(0, 2), [(153, 25, 100), (0, 0, 0)]);
        assert_eq!(med(1, 2), [(154, 10, 200), (0, 0, 0)]);
        assert_eq!(med(2, 1), [(153, 10, 100), (154, 6, 100)]);
        assert_eq!(med(3, 1), [(95, 50, 200), (0, 0, 0)]);
        assert_eq!(med(3, 3), [(153, 100, 100), (154, 100, 100)]);
        assert_eq!(med(3, 4), [(95, 200, 200), (0, 0, 0)]);
        assert_eq!(med(4, 1), [(109, 2, 200), (0, 0, 0)]);
        assert_eq!(med(4, 5), [(109, 100, 200), (0, 0, 0)]);
        let item = cat.make_shop_item(561, 1, 0).expect("shop potion");
        assert_eq!(cat.medicine_attribs(&item), Some([(153, 25, 100), (0, 0, 0)]));
        let gear = cat.make_shop_item(0, 2, 0).expect("gear");
        assert_eq!(cat.medicine_attribs(&gear), None);
    }

    #[test]
    fn shop_goods_skips_codes_without_goods_row_or_template() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        let sale99_codes = &cat.buy_rows[98];
        assert_eq!(sale99_codes.len(), 22);
        assert!(sale99_codes.contains(&656) && sale99_codes.contains(&2108));
        assert_eq!(cat.shop_goods(99).len(), 20);
        let mut missing = cat.clone();
        let removed = missing.goods_lookup.remove(&(1, 0, 0, 1));
        assert_eq!(removed, Some(560));
        assert_eq!(missing.shop_goods(39), [561, 565, 566, 575, 580, 581]);
    }

    #[test]
    fn shop_goods_resolves_only_genres_handled_by_kbuysell_init() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        for sale in [50, 81, 82] {
            let codes = &cat.buy_rows[sale as usize - 1];
            assert!(!codes.is_empty());
            assert!(
                codes.iter().all(|&c| cat.goods_rows.get(c as usize - 1).is_none_or(|g| g.genre == 4)),
                "Sale({sale}) codes {codes:?}"
            );
            assert!(
                codes.iter().any(|&c| cat.goods_rows.get(c as usize - 1).is_some_and(|g| {
                    cat.goods_lookup.contains_key(&(g.genre, g.detail, g.particular, g.level))
                })),
                "Sale({sale}) must hit a questkey key so the genre gate is what empties it"
            );
            assert!(cat.shop_goods(sale).is_empty(), "Sale({sale})");
            assert_eq!(cat.shop_lines(sale, &item_names()), format!("shop {sale} 0\nshop_end\n"));
        }
        for sale in 1..=cat.buy_rows.len() as i32 {
            for idx in cat.shop_goods(sale) {
                assert!(matches!(cat.templates[idx].genre, 0 | 1 | 5), "Sale({sale}) template {idx}");
            }
        }
        assert_eq!(cat.shop_goods(99).len(), 20);
        assert_eq!(cat.shop_goods(37), [0, 10, 20, 30, 40, 50]);
    }

    #[test]
    fn item_genre_is_recovered_for_every_loaded_template() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        for (idx, t) in cat.templates.iter().enumerate() {
            let item = cat.make_shop_item(idx, 1, 0).expect("item");
            assert_eq!(cat.item_genre(&item), t.genre, "template {idx} {}", t.name);
        }
    }

    #[test]
    fn rolls_money_and_equippable_lv1_drops() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        let mut saw_item = false;
        let mut saw_lv1_wearable = false;
        let mut saw_visible_and_hidden = false;
        for seed in 1..=80u64 {
            let cash = ItemCatalog::roll_money_drop(1, seed);
            assert!((15..=40).contains(&cash), "unexpected cash drop {cash}");
            if let Some(it) = cat.roll_equip_drop(1, seed as u32, seed) {
                saw_item = true;
                assert!(it.series < 5);
                assert_eq!(it.level, 1);
                assert!(it.req_level <= 5, "Grade-1 item had unexpected req_level {:?}", it);
                if it.req_level <= 1 {
                    saw_lv1_wearable = true;
                }
                if it.magic.len() >= 2 {
                    saw_visible_and_hidden = true;
                }
            }
        }
        assert!(
            saw_item && saw_lv1_wearable && saw_visible_and_hidden,
            "expected Grade-1 Lv1-wearable drops with visible & hidden magic lines"
        );
    }

    fn assert_magic_matches_row(cat: &ItemCatalog, line: &MagicLine, slot: usize, detail: u8, series: u8, max_level: i32) {
        let want_prefix = slot % 2 == 0;
        let ok = cat.magic_rows.iter().any(|row| {
            row.attr_id == line.attr_id
                && row.is_prefix == want_prefix
                && row.req_level <= max_level
                && row.series_req.is_none_or(|s| s == series)
                && row.drop_rates[usize::from(detail)] > 0
                && (row.min_val..=row.max_val).contains(&line.val)
        });
        assert!(ok, "magic line {line:?} at slot {slot} has no matching magicattrib row");
    }

    #[test]
    fn display_protocol_lines_use_vietnamese_item_names_without_han() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        let names = item_names();
        let is_han = |c: char| {
            ('\u{4e00}'..='\u{9fff}').contains(&c) || ('\u{3400}'..='\u{4dbf}').contains(&c)
        };

        for (sale, expected) in [
            (
                37,
                vec![
                    "Thiết_Trủy_thủ",
                    "Yêu_Đao",
                    "Thiêu_Hỏa_Côn",
                    "Thiết_Thương",
                    "Toán_Đầu_chùy",
                    "Nga_Mi_Thích",
                ],
            ),
            (
                39,
                vec![
                    "Kim_Sáng_Dược_(tiểu)",
                    "Kim_Sáng_Dược_(trung)",
                    "Ngưng_Thần_đan_(tiểu)",
                    "Ngưng_Thần_đan_(trung)",
                    "Tam_Hoa_Tán",
                    "Thanh_Ngưu_Giải_độc_tán",
                    "Hoắc_Hương_Chính_khí_hoàn",
                ],
            ),
            (
                65,
                vec![
                    "Kim_Sáng_Dược_(trung)",
                    "Kim_Sáng_Dược_(đại)",
                    "Hồi_Thiên_đan",
                    "Ngưng_Thần_đan_(tiểu)",
                    "Ngưng_Thần_đan_(trung)",
                    "Ngưng_Thần_đan_(đại)",
                    "Thừa_Tiên_Mật_(tiểu)",
                    "Thừa_Tiên_Mật_(trung)",
                    "Tam_Hoa_Tán",
                    "Hoắc_Hương_Chính_khí_hoàn",
                    "Tam_Thuận_tán",
                    "Ngân_Kiều_Khứ_độc_đan",
                ],
            ),
        ] {
            let lines = cat.shop_lines(sale, &names);
            assert!(!lines.chars().any(is_han), "sale {sale} leaked Han:\n{lines}");
            let goods_names: Vec<&str> = lines
                .lines()
                .filter_map(|line| {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    (parts.first() == Some(&"goods")).then(|| parts[8])
                })
                .collect();
            assert_eq!(goods_names, expected, "sale {sale}: {lines}");
        }

        let potion = cat.make_shop_item(561, 900, 0).expect("potion template");
        assert_eq!(potion.name, "金创药（中）");
        let fields = potion.protocol_fields(0, &names);
        assert!(!fields.chars().any(is_han), "{fields}");
        let parts: Vec<&str> = fields.split_whitespace().collect();
        assert_eq!(parts.len(), 16);
        assert_eq!(parts[15], "Kim_Sáng_Dược_(trung)");

        let weapon = cat.make_shop_item(0, 901, 0).expect("weapon template");
        let fields = weapon.protocol_fields(1, &names);
        let parts: Vec<&str> = fields.split_whitespace().collect();
        assert_eq!(parts.len(), 16);
        assert_eq!(parts[15], "Thiết_Trủy_thủ");
        assert!(!fields.chars().any(is_han), "{fields}");

        let portal = cat.make_town_portal(0, 902).expect("town portal");
        let fields = portal.protocol_fields(0, &names);
        let parts: Vec<&str> = fields.split_whitespace().collect();
        assert_eq!(parts[15], "Thổ_địa_phù");
        assert!(!fields.chars().any(is_han), "{fields}");

        for (quality, level, expected) in [
            (0, 1, "Thiết_Trủy_thủ"),
            (1, 8, "Minh_Tĩnh_Cà_Sa"),
        ] {
            let item = ItemInstance {
                uid: 910,
                name: if level == 1 { "铁匕首" } else { "明静袈裟" }.into(),
                detail: if level == 1 { 0 } else { 2 },
                particular: 0,
                series: 0,
                level,
                req_level: 1,
                req_sex: None,
                quality,
                price: 100,
                icon: String::new(),
                obj_idx: 22,
                min_dmg: 0,
                max_dmg: 0,
                defense: 0,
                magic: Vec::new(),
            };
            let ground = GroundItem {
                id: 77,
                world: 53,
                x: 50432,
                y: 100864,
                spawned_tick: 0,
                kind: GroundKind::Item(item),
            };
            let line = ground.protocol_line(&names);
            assert!(!line.chars().any(is_han), "{line}");
            assert!(line.contains(expected), "{line}");
        }
    }

    #[test]
    fn make_add_item_reads_item_levels_and_luck_like_cpp() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        let armor = cat.find_template_in_genre(0, 2, 0, 8).expect("armor (2,0,8)");
        let two = cat
            .make_add_item(armor, 1, 3, 50, [6, 6, 0, 0, 0, 0], 42)
            .expect("two-line armor");
        assert_eq!((two.name.as_str(), two.detail, two.particular, two.series, two.level), ("明静袈裟", 2, 0, 3, 8));
        assert_eq!(two.magic.len(), 2, "[6,6,0,0,0,0] must give prefix+postfix");
        assert_eq!(two.quality, 1);
        assert_ne!(two.magic[0].attr_id, two.magic[1].attr_id);
        for (slot, line) in two.magic.iter().enumerate() {
            assert_magic_matches_row(&cat, line, slot, 2, 3, 6);
        }

        let four = cat
            .make_add_item(armor, 2, 3, 50, [6, 6, 6, 6, 0, 0], 42)
            .expect("four-line armor");
        assert_eq!(four.magic.len(), 4, "args 9/10 extend magic slots");
        for (slot, line) in four.magic.iter().enumerate() {
            assert_magic_matches_row(&cat, line, slot, 2, 3, 6);
        }
        let mut ids: Vec<u16> = four.magic.iter().map(|l| l.attr_id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 4, "magic attr ids must stay distinct");

        let stopped = cat
            .make_add_item(armor, 3, 3, 50, [0, 6, 6, 6, 6, 6], 42)
            .expect("zero-first armor");
        assert!(stopped.magic.is_empty(), "slot 0 level 0 stops Gen_MagicAttrib");
        assert_eq!(stopped.quality, 0);

        let seven = cat
            .make_add_item(armor, 4, 3, 50, [6; 6], 42)
            .expect("seven-arg style armor");
        assert_eq!(seven.magic.len(), 6, "argc 7..11 copies arg7 to all six slots");
        for (slot, line) in seven.magic.iter().enumerate() {
            assert_magic_matches_row(&cat, line, slot, 2, 3, 6);
        }

        let potion = cat.find_template_in_genre(1, 0, 0, 1).expect("potion (0,0,1)");
        let med = cat
            .make_add_item(potion, 5, 0, 99, [9; 6], 42)
            .expect("medicine ignores luck/itemLevel");
        assert_eq!(med.name, "金创药（小）");
        assert!(med.magic.is_empty());
        assert_eq!(med.quality, 0);
        assert_eq!(cat.medicine_attribs(&med), Some([(153, 10, 100), (0, 0, 0)]));

        let weapon = cat.find_template_in_genre(0, 0, 0, 1).expect("melee (0,0,1)");
        let mut luck_changed = false;
        for seed in 0..4096u64 {
            let low_luck = cat.make_add_item(weapon, 10, 0, 0, [6, 0, 0, 0, 0, 0], seed).unwrap();
            let high_luck = cat.make_add_item(weapon, 10, 0, 50, [6, 0, 0, 0, 0, 0], seed).unwrap();
            assert_eq!(low_luck.magic.len(), 1);
            assert_eq!(high_luck.magic.len(), 1);
            assert_magic_matches_row(&cat, &low_luck.magic[0], 0, 0, 0, 6);
            assert_magic_matches_row(&cat, &high_luck.magic[0], 0, 0, 0, 6);
            if low_luck.magic != high_luck.magic {
                luck_changed = true;
                break;
            }
        }
        assert!(luck_changed, "nLuck must change the drop-rate threshold like Gen_MagicAttrib");
    }
}
