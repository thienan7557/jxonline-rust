//! Vietnamese display-text layer: TCVN3 legacy text to Unicode and a
//! display-string overlay loaded from `data/vi/overlay.tsv`.
//!
//! The overlay only carries visible text. Identifiers, script paths, map and
//! sprite names, Lua functions and callbacks are never translated here.

use std::collections::HashMap;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use jx_data::DataRoot;

const TCVN3_TABLE: &[(u8, char)] = &[
    (0xA1, 'Ă'),
    (0xA2, 'Â'),
    (0xA3, 'Ê'),
    (0xA4, 'Ô'),
    (0xA5, 'Ơ'),
    (0xA6, 'Ư'),
    (0xA7, 'Đ'),
    (0xA8, 'ă'),
    (0xA9, 'â'),
    (0xAA, 'ê'),
    (0xAB, 'ô'),
    (0xAC, 'ơ'),
    (0xAD, 'ư'),
    (0xAE, 'đ'),
    (0xB5, 'à'),
    (0xB6, 'ả'),
    (0xB7, 'ã'),
    (0xB8, 'á'),
    (0xB9, 'ạ'),
    (0xBB, 'ằ'),
    (0xBC, 'ẳ'),
    (0xBD, 'ẵ'),
    (0xBE, 'ắ'),
    (0xC6, 'ặ'),
    (0xC7, 'ầ'),
    (0xC8, 'ẩ'),
    (0xC9, 'ẫ'),
    (0xCA, 'ấ'),
    (0xCB, 'ậ'),
    (0xCC, 'è'),
    (0xCE, 'ẻ'),
    (0xCF, 'ẽ'),
    (0xD0, 'é'),
    (0xD1, 'ẹ'),
    (0xD2, 'ề'),
    (0xD3, 'ể'),
    (0xD4, 'ễ'),
    (0xD5, 'ế'),
    (0xD6, 'ệ'),
    (0xD7, 'ì'),
    (0xD8, 'ỉ'),
    (0xDC, 'ĩ'),
    (0xDD, 'í'),
    (0xDE, 'ị'),
    (0xDF, 'ò'),
    (0xE1, 'ỏ'),
    (0xE2, 'õ'),
    (0xE3, 'ó'),
    (0xE4, 'ọ'),
    (0xE5, 'ồ'),
    (0xE6, 'ổ'),
    (0xE7, 'ỗ'),
    (0xE8, 'ố'),
    (0xE9, 'ộ'),
    (0xEA, 'ờ'),
    (0xEB, 'ở'),
    (0xEC, 'ỡ'),
    (0xED, 'ớ'),
    (0xEE, 'ợ'),
    (0xEF, 'ù'),
    (0xF1, 'ủ'),
    (0xF2, 'ũ'),
    (0xF3, 'ú'),
    (0xF4, 'ụ'),
    (0xF5, 'ừ'),
    (0xF6, 'ử'),
    (0xF7, 'ữ'),
    (0xF8, 'ứ'),
    (0xF9, 'ự'),
    (0xFA, 'ỳ'),
    (0xFB, 'ỷ'),
    (0xFC, 'ỹ'),
    (0xFD, 'ý'),
    (0xFE, 'ỵ'),
];

/// Decode TCVN3 bytes to Unicode. Bytes in `TCVN3_TABLE` map to their
/// Vietnamese character, ASCII bytes pass through unchanged, and any byte
/// outside the table (for example a GBK lead byte) is preserved as its
/// Latin-1 scalar (`u8 as char`) so no byte is lost.
#[allow(dead_code)] // first production caller arrives with the TCVN3 script port in later tiers
pub fn tcvn3_to_unicode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        let ch = TCVN3_TABLE
            .iter()
            .find_map(|(key, value)| (*key == byte).then_some(*value))
            .unwrap_or(byte as char);
        out.push(ch);
    }
    out
}

/// Display-string replacement table built from `key<TAB>translation` lines.
/// Keys with matching prefixes are applied longest first; unmatched text is
/// returned unchanged. Translations are inserted without being re-translated.
#[derive(Debug, Clone, Default)]
pub struct ViOverlay {
    entries: Vec<(String, String)>,
}

impl ViOverlay {
    pub fn load(root: &DataRoot) -> Self {
        let env_path = env::var_os("JX_VI_OVERLAY");
        let path = overlay_path(root, env_path.as_deref());
        Self::load_from_path(&path)
    }

    pub fn load_from_path(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(text) => Self::parse(&text),
            Err(_) => Self::default(),
        }
    }

    pub fn parse(text: &str) -> Self {
        let mut entries = Vec::new();
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((key, translation)) = line.split_once('\t') else {
                continue;
            };
            if key.is_empty() {
                continue;
            }
            entries.push((key.to_string(), translation.to_string()));
        }
        entries.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
        Self { entries }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries
            .iter()
            .find_map(|(k, v)| (k == key).then_some(v.as_str()))
    }

    #[cfg(test)]
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|(key, _)| key.as_str())
    }

    pub fn translate(&self, text: &str) -> String {
        if self.entries.is_empty() || text.is_empty() {
            return text.to_string();
        }
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while !rest.is_empty() {
            let mut matched = false;
            for (key, translation) in &self.entries {
                if let Some(after) = rest.strip_prefix(key.as_str()) {
                    out.push_str(translation);
                    rest = after;
                    matched = true;
                    break;
                }
            }
            if !matched {
                let ch = rest.chars().next().unwrap();
                out.push(ch);
                rest = &rest[ch.len_utf8()..];
            }
        }
        out
    }
}

fn overlay_path(root: &DataRoot, env_path: Option<&OsStr>) -> PathBuf {
    sibling_path(root, env_path, "overlay.tsv")
}

fn sibling_path(root: &DataRoot, env_path: Option<&OsStr>, file: &str) -> PathBuf {
    if let Some(path) = env_path {
        if !path.is_empty() {
            return PathBuf::from(path);
        }
    }
    root.root().join("..").join("vi").join(file)
}

/// Numeric `Say(<id>)` text table built from `id<TAB>text` lines. Missing
/// file or unknown ids yield no entry so callers keep the raw number.
#[derive(Debug, Clone, Default)]
pub struct StringIds {
    entries: HashMap<i64, String>,
}

impl StringIds {
    pub fn load(root: &DataRoot) -> Self {
        let env_path = env::var_os("JX_VI_STRING_IDS");
        let path = sibling_path(root, env_path.as_deref(), "string_ids.tsv");
        Self::load_from_path(&path)
    }

    pub fn load_from_path(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(text) => Self::parse(&text),
            Err(_) => Self::default(),
        }
    }

    pub fn parse(text: &str) -> Self {
        let mut entries = HashMap::new();
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((id, text)) = line.split_once('\t') else {
                continue;
            };
            let Ok(id) = id.trim().parse::<i64>() else {
                continue;
            };
            if text.is_empty() {
                continue;
            }
            entries.insert(id, text.to_string());
        }
        Self { entries }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn get(&self, id: i64) -> Option<&str> {
        self.entries.get(&id).map(String::as_str)
    }
}

/// NPC display-name table built from `source_name<TAB>vietnamese_name` lines.
/// Keys are matched exactly; unmatched names are returned unchanged so tests,
/// dynamic NPCs and script-only names keep their original text.
#[derive(Debug, Clone, Default)]
pub struct NpcNames {
    entries: HashMap<String, String>,
}

impl NpcNames {
    pub fn load(root: &DataRoot) -> Self {
        let env_path = env::var_os("JX_VI_NPC_NAMES");
        let path = sibling_path(root, env_path.as_deref(), "npc_names.tsv");
        Self::load_from_path(&path)
    }

    pub fn load_from_path(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(text) => Self::parse(&text),
            Err(_) => Self::default(),
        }
    }

    pub fn parse(text: &str) -> Self {
        let mut entries = HashMap::new();
        for line in text.lines() {
            let line = line.trim_end_matches('\r');
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((key, translation)) = line.split_once('\t') else {
                continue;
            };
            if key.is_empty() {
                continue;
            }
            entries.insert(key.to_string(), translation.trim().to_string());
        }
        Self { entries }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries.get(name).map(String::as_str)
    }

    pub fn display(&self, name: &str) -> String {
        self.get(name)
            .map(str::to_string)
            .unwrap_or_else(|| name.to_string())
    }
}

/// Interactive map-object display-name table built from
/// `source_name<TAB>vietnamese_name` lines. Keys are matched exactly; names
/// missing from the table fall back to the overlay, and unknown names keep
/// their original text.
#[derive(Debug, Clone, Default)]
pub struct ObjNames {
    entries: HashMap<String, String>,
}

impl ObjNames {
    pub fn load(root: &DataRoot) -> Self {
        let env_path = env::var_os("JX_VI_OBJ_NAMES");
        let path = sibling_path(root, env_path.as_deref(), "obj_names.tsv");
        Self::load_from_path(&path)
    }

    pub fn load_from_path(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(text) => Self::parse(&text),
            Err(_) => Self::default(),
        }
    }

    pub fn parse(text: &str) -> Self {
        let mut entries = HashMap::new();
        for line in text.lines() {
            let line = line.trim_end_matches('\r');
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((key, translation)) = line.split_once('\t') else {
                continue;
            };
            if key.is_empty() {
                continue;
            }
            entries.insert(key.to_string(), translation.trim().to_string());
        }
        Self { entries }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries.get(name).map(String::as_str)
    }

    pub fn display(&self, name: &str) -> String {
        self.get(name)
            .map(str::to_string)
            .unwrap_or_else(|| name.to_string())
    }

    pub fn display_with(&self, name: &str, overlay: &ViOverlay) -> String {
        if self.get(name).is_some() {
            self.display(name)
        } else {
            overlay.translate(name)
        }
    }
}

/// Item display-name table built from `source_name<TAB>vietnamese_name` lines.
/// Keys are matched exactly; unmatched names are returned unchanged so
/// internal identifiers and scripts keep their original text.
#[derive(Debug, Clone, Default)]
pub struct ItemNames {
    entries: HashMap<String, String>,
}

impl ItemNames {
    pub fn load(root: &DataRoot) -> Self {
        let env_path = env::var_os("JX_VI_ITEM_NAMES");
        let path = sibling_path(root, env_path.as_deref(), "item_names.tsv");
        Self::load_from_path(&path)
    }

    pub fn load_from_path(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(text) => Self::parse(&text),
            Err(_) => Self::default(),
        }
    }

    pub fn parse(text: &str) -> Self {
        let mut entries = HashMap::new();
        for line in text.lines() {
            let line = line.trim_end_matches('\r');
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((key, translation)) = line.split_once('\t') else {
                continue;
            };
            if key.is_empty() {
                continue;
            }
            entries.insert(key.to_string(), translation.trim().to_string());
        }
        Self { entries }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries.get(name).map(String::as_str)
    }

    pub fn display(&self, name: &str) -> String {
        self.get(name)
            .map(str::to_string)
            .unwrap_or_else(|| name.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jx_data::decode_gbk;

    const EXPECTED_SOURCE: &[u8] = &[
        0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xAB, 0xAC, 0xAD, 0xAE,
        0xB5, 0xB6, 0xB7, 0xB8, 0xB9, 0xBB, 0xBC, 0xBD, 0xBE, 0xC6, 0xC7, 0xC8, 0xC9, 0xCA,
        0xCB, 0xCC, 0xCE, 0xCF, 0xD0, 0xD1, 0xD2, 0xD3, 0xD4, 0xD5, 0xD6, 0xD7, 0xD8, 0xDC,
        0xDD, 0xDE, 0xDF, 0xE1, 0xE2, 0xE3, 0xE4, 0xE5, 0xE6, 0xE7, 0xE8, 0xE9, 0xEA, 0xEB,
        0xEC, 0xED, 0xEE, 0xEF, 0xF1, 0xF2, 0xF3, 0xF4, 0xF5, 0xF6, 0xF7, 0xF8, 0xF9, 0xFA,
        0xFB, 0xFC, 0xFD, 0xFE,
    ];
    const EXPECTED_TARGET: &str = "ĂÂÊÔƠƯĐăâêôơưđàảãáạằẳẵắặầẩẫấậèẻẽéẹềểễếệìỉĩíịòỏõóọồổỗốộờởỡớợùủũúụừửữứựỳỷỹýỵ";

    fn server_data() -> Option<DataRoot> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        DataRoot::open(path).ok()
    }

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn tcvn3_table_maps_every_byte_exactly() {
        assert_eq!(EXPECTED_SOURCE.len(), 74);
        assert_eq!(EXPECTED_SOURCE.len(), EXPECTED_TARGET.chars().count());
        for (byte, expected) in EXPECTED_SOURCE
            .iter()
            .zip(EXPECTED_TARGET.chars())
        {
            assert_eq!(
                tcvn3_to_unicode(&[*byte]),
                expected.to_string(),
                "byte 0x{byte:02X}"
            );
        }
    }

    #[test]
    fn tcvn3_passes_ascii_and_keeps_unknown_bytes_as_latin1() {
        assert_eq!(tcvn3_to_unicode(b"abc XYZ 123\t\r\n"), "abc XYZ 123\t\r\n");
        assert_eq!(
            tcvn3_to_unicode(&[0x80, 0xB0, 0xC4, 0xFF]),
            "\u{80}°Äÿ"
        );
        let mixed = b"V\xad S\xf1";
        assert_eq!(tcvn3_to_unicode(mixed), "Vư Sủ");
    }

    #[test]
    fn translate_prefers_longest_key_and_keeps_unknown_text() {
        let overlay = ViOverlay::parse(
            "ab\tSHORT\nabc\tLONG\ncomment\n# skip\tme\n\r\nx\ty\n\n",
        );
        assert_eq!(overlay.len(), 3);
        assert_eq!(overlay.translate("abc"), "LONG");
        assert_eq!(overlay.translate("ab"), "SHORT");
        assert_eq!(overlay.translate("zabcabz"), "zLONGSHORTz");
        assert_eq!(overlay.translate("no key here"), "no key here");
        assert_eq!(overlay.translate("x"), "y");

        let empty = ViOverlay::default();
        assert!(empty.is_empty());
        assert_eq!(empty.translate("唐门侍卫：想加入本门吗？"), "唐门侍卫：想加入本门吗？");

        let missing = ViOverlay::load_from_path(Path::new("/nonexistent/jx-vi-overlay.tsv"));
        assert!(missing.is_empty());
    }

    #[test]
    fn overlay_translations_are_not_retranslated() {
        let overlay = ViOverlay::parse("a\tb\nb\tc\n");
        assert_eq!(overlay.translate("ab"), "bc");
    }

    #[test]
    fn overlay_path_uses_env_override_or_data_root_parent() {
        let Some(root) = server_data() else {
            return;
        };
        let default = overlay_path(&root, None);
        assert!(default.ends_with("vi/overlay.tsv"));
        #[cfg(unix)]
        assert_eq!(default, root.root().join("../vi/overlay.tsv"));
        let custom = overlay_path(&root, Some(OsStr::new("/tmp/custom-vi.tsv")));
        assert_eq!(custom, PathBuf::from("/tmp/custom-vi.tsv"));
    }

    #[test]
    fn string_ids_parse_skips_comments_bad_ids_and_missing_file_is_empty() {
        let ids = StringIds::parse("# c\n\n1\tuno\nabc\tx\n2.5\ty\n3\n4\t\n 5 \tcinco \n");
        assert_eq!(ids.len(), 2);
        assert_eq!(ids.get(1), Some("uno"));
        assert_eq!(ids.get(5), Some("cinco "));
        assert_eq!(ids.get(4), None);
        let none = StringIds::load_from_path(Path::new("/nonexistent/string_ids.tsv"));
        assert_eq!(none.len(), 0);
        if let Some(root) = server_data() {
            let default = sibling_path(&root, None, "string_ids.tsv");
            assert!(default.ends_with("vi/string_ids.tsv"));
            assert_eq!(StringIds::load_from_path(&default).len(), 8);
        }
    }

    #[test]
    fn real_string_ids_cover_station_say_ids() {
        let ids = StringIds::load_from_path(&repo_root().join("data/vi/string_ids.tsv"));
        assert_eq!(ids.len(), 8);
        for id in 13962..=13969 {
            let text = ids.get(id).unwrap_or_else(|| panic!("missing {id}"));
            assert!(!text.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)), "{id}");
        }
        assert_eq!(ids.get(13969), Some("Không tiền không thể ngồi xe! "));
        assert_eq!(ids.get(13966), Some("Không tiền không thể ngồi thuyền"));
        assert_eq!(ids.get(13968), ids.get(13963));
    }

    #[test]
    fn real_overlay_and_keys_in_repository_scripts() {
        let overlay_file = repo_root().join("data/vi/overlay.tsv");
        let overlay = ViOverlay::load_from_path(&overlay_file);
        assert!(overlay.len() > 0, "overlay.tsv should not be empty");
        assert!(overlay.len() >= 30);

        let mut texts = Vec::new();
        let mut stack = vec![repo_root().join("data/server/script")];
        while let Some(dir) = stack.pop() {
            for entry in fs::read_dir(&dir).unwrap_or_else(|err| panic!("{}: {err}", dir.display())) {
                let path = entry.expect("dir entry").path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|ext| ext == "lua") {
                    let bytes = fs::read(&path).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
                    texts.push(decode_gbk(&bytes));
                }
            }
        }
        for entry in fs::read_dir(repo_root().join("data/server/settings/item")).expect("item dir") {
            let path = entry.expect("item entry").path();
            if path.extension().is_some_and(|ext| ext == "txt") {
                let bytes = fs::read(&path).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
                texts.push(decode_gbk(&bytes));
            }
        }
        for rel in [
            "data/server/settings/Station.txt",
            "data/server/settings/Wharf.txt",
            "data/server/settings/WayPoint.txt",
            "data/server/settings/obj/ObjData.txt",
        ] {
            let path = repo_root().join(rel);
            let bytes = fs::read(&path).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
            texts.push(decode_gbk(&bytes));
        }
        let travel_source = repo_root().join("bins/gameserver/src/travel_tables.rs");
        texts.push(
            fs::read_to_string(&travel_source)
                .unwrap_or_else(|err| panic!("{}: {err}", travel_source.display())),
        );
        assert!(texts.iter().any(|t| t.contains("唐门侍卫：想加入本门吗？")));
        assert!(texts.iter().any(|t| t.contains("铁匠：我这里的生意红火得很")));
        let all = texts.join("\n");
        for key in overlay.keys() {
            assert!(all.contains(key), "overlay key not found in scripts or item data: {key}");
        }
    }

    #[test]
    fn city_overlay_entries_are_clean_and_cover_city_samples() {
        let overlay_file = repo_root().join("data/vi/overlay.tsv");
        let raw = fs::read_to_string(&overlay_file).expect("overlay.tsv");
        let mut keys = Vec::new();
        let mut entries = Vec::new();
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((key, translation)) = line.split_once('\t') else {
                panic!("bad overlay line: {line:?}");
            };
            assert!(!key.trim().is_empty(), "empty overlay key in {line:?}");
            assert!(!translation.trim().is_empty(), "empty translation for {key:?}");
            assert!(
                !translation.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)),
                "translation still contains Han for {key:?}"
            );
            keys.push(key.to_string());
            entries.push((key.to_string(), translation.to_string()));
        }
        assert_eq!(keys.len(), 901, "overlay entry count");
        let unique: std::collections::HashSet<&String> = keys.iter().collect();
        assert_eq!(unique.len(), keys.len(), "duplicate overlay keys");
        for (key, translation) in &entries {
            assert!(!translation.contains(key), "translation repeats key: {key:?}");
            for other in &keys {
                assert!(
                    !translation.contains(other),
                    "translation for {key:?} contains overlay key {other:?}"
                );
            }
        }
        let overlay = ViOverlay::load_from_path(&overlay_file);
        assert_eq!(overlay.len(), 901);
        for (key, expected) in [
            (
                "估价先生：估价这一行学问可大了，表面上是按物估价，其实是看人估价。",
                "Người định giá: Nghề định giá này học vấn lớn lắm, bề ngoài là định giá theo vật, thực chất là định giá theo người.",
            ),
            (
                "城门卫兵：当年岳将军曾从金人铁蹄下收复过襄阳，从那以后，襄阳就成了保卫大宋的战略要地，襄阳一失，大宋危殆啊。",
                "Vệ binh cổng thành: Năm xưa Nhạc tướng quân từng thu hồi Tương Dương từ móng ngựa quân Kim, từ đó về sau Tương Dương trở thành đất chiến lược bảo vệ Đại Tống, Tương Dương mà mất, Đại Tống nguy hiểm vô cùng.",
            ),
            (
                "客栈老板：看客官的样子，也是个在刀口上讨生活的人吧？我们这里经常会有江湖中人出入，都是上山拜访独孤大侠的。",
                "Chủ quán trọ: Xem khách quan trông cũng là người kiếm sống trên lưỡi đao nhỉ? Chỗ chúng ta thường có người giang hồ qua lại, đều là lên núi bái kiến Độc Cô đại hiệp.",
            ),
            (
                "药店老板：方圆几十里就我这有药卖，过了这个村就没有这个店罗！",
                "Chủ hiệu thuốc: Trong bán kính vài chục dặm chỉ có chỗ ta bán thuốc, qua thôn này là không có tiệm này nữa đâu!",
            ),
            (
                "车夫：要坐车去哪儿？",
                "Xa phu: Muốn ngồi xe đi đâu?",
            ),
            ("经过的地点/WayPointFun", "Địa điểm đã qua/WayPointFun"),
            ("愿意/b", "Đồng ý/b"),
            ("不帮忙/no", "Không giúp/no"),
            ("买/buy", "Mua/buy"),
            (
                "天王帮众：要回天王岛吗？本帮兄弟，坐船免费。",
                "Thiên Vương bang chúng: Muốn về Thiên Vương Đảo không? Huynh đệ bản bang, đi thuyền miễn phí.",
            ),
            (
                "天王帮众：要回天王岛吗？不是本帮兄弟，坐船可不是免费的。",
                "Thiên Vương bang chúng: Muốn về Thiên Vương Đảo không? Không phải huynh đệ bản bang, đi thuyền không miễn phí đâu.",
            ),
            (
                "天王帮众：没钱还到处乱逛？",
                "Thiên Vương bang chúng: Không có tiền còn đi lang thang khắp nơi?",
            ),
            ("是/yes", "Có/yes"),
            ("否/no", "Không/no"),
            ("坐/yes1", "Đi/yes1"),
            (
                "衡山弟子：你是来拜访盟主的吗？他就在大厅里。",
                "Đệ tử Hằng Sơn: Ngươi đến bái kiến minh chủ phải không? Ngài ấy ở ngay trong đại sảnh.",
            ),
            (
                "衡山弟子：盟主和夫人情深爱重，膝下只有一个女儿，那可是个调皮的鬼精灵。",
                "Đệ tử Hằng Sơn: Minh chủ và phu nhân tình sâu nghĩa nặng, chỉ có một cô con gái, mà lại là một tiểu quỷ tinh nghịch.",
            ),
        ] {
            assert_eq!(overlay.get(key), Some(expected), "sample {key}");
            assert_eq!(overlay.translate(key), expected, "sample translate {key}");
        }
    }
    #[derive(Debug, Clone)]
    enum LuaTok {
        Str(String, usize),
        Ident(String),
        Op(char),
    }

    fn long_bracket_open(chars: &[char], at: usize) -> Option<(usize, usize)> {
        if chars.get(at) != Some(&'[') {
            return None;
        }
        let mut j = at + 1;
        while j < chars.len() && chars[j] == '=' {
            j += 1;
        }
        (chars.get(j) == Some(&'[')).then_some((j - at - 1, j + 1))
    }

    fn long_bracket_body(chars: &[char], body_start: usize, eq_len: usize) -> (String, usize, usize) {
        let mut j = body_start;
        let mut body = String::new();
        let mut newlines = 0usize;
        while j < chars.len() {
            if chars[j] == ']' {
                let mut close = true;
                for k in 0..eq_len {
                    if chars.get(j + 1 + k) != Some(&'=') {
                        close = false;
                        break;
                    }
                }
                if close && chars.get(j + 1 + eq_len) == Some(&']') {
                    return (body, j + eq_len + 2, newlines);
                }
            }
            if chars[j] == '\n' {
                newlines += 1;
            }
            body.push(chars[j]);
            j += 1;
        }
        (body, chars.len(), newlines)
    }

    fn lex_lua(text: &str) -> Vec<LuaTok> {
        let chars: Vec<char> = text.chars().collect();
        let n = chars.len();
        let mut toks = Vec::new();
        let mut i = 0usize;
        let mut line = 1usize;
        while i < n {
            let c = chars[i];
            if c == '\n' {
                line += 1;
                i += 1;
                continue;
            }
            if c.is_whitespace() {
                i += 1;
                continue;
            }
            if c == '-' && i + 1 < n && chars[i + 1] == '-' {
                if let Some((eq_len, body_start)) = long_bracket_open(&chars, i + 2) {
                    let (_, end, newlines) = long_bracket_body(&chars, body_start, eq_len);
                    line += newlines;
                    i = end;
                    continue;
                }
                while i < n && chars[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            if c == '\'' || c == '"' {
                let quote = c;
                let start_line = line;
                i += 1;
                let mut body = String::new();
                while i < n {
                    let ch = chars[i];
                    if ch == '\\' && i + 1 < n {
                        let esc = chars[i + 1];
                        match esc {
                            'n' => body.push('\n'),
                            't' => body.push('\t'),
                            'r' => body.push('\r'),
                            other => body.push(other),
                        }
                        i += 2;
                        continue;
                    }
                    if ch == quote {
                        i += 1;
                        break;
                    }
                    if ch == '\n' {
                        line += 1;
                    }
                    body.push(ch);
                    i += 1;
                }
                toks.push(LuaTok::Str(body, start_line));
                continue;
            }
            if c == '[' {
                if let Some((eq_len, body_start)) = long_bracket_open(&chars, i) {
                    let start_line = line;
                    let (body, end, newlines) = long_bracket_body(&chars, body_start, eq_len);
                    line += newlines;
                    i = end;
                    toks.push(LuaTok::Str(body, start_line));
                    continue;
                }
            }
            if c.is_alphabetic() || c == '_' || !c.is_ascii() {
                let start = i;
                while i < n
                    && (chars[i].is_alphanumeric() || chars[i] == '_' || !chars[i].is_ascii())
                {
                    i += 1;
                }
                toks.push(LuaTok::Ident(chars[start..i].iter().collect()));
                continue;
            }
            if c.is_ascii_digit() {
                while i < n
                    && (chars[i].is_ascii_alphanumeric() || chars[i] == '.' || chars[i] == '_')
                {
                    i += 1;
                }
                continue;
            }
            toks.push(LuaTok::Op(c));
            i += 1;
        }
        toks
    }

    const DISPLAY_CALLS: &[&str] = &[
        "Say",
        "Talk",
        "Msg2Player",
        "Msg2MSAll",
        "Msg2MSGroup",
        "Msg2Faction",
        "AddGlobalCountNews",
        "Msg2All",
        "Msg2Team",
        "PutMessage",
        "AddNote",
    ];

    fn display_literals(toks: &[LuaTok]) -> Vec<(String, usize, String)> {
        let mut out = Vec::new();
        for i in 0..toks.len() {
            let LuaTok::Ident(name) = &toks[i] else {
                continue;
            };
            if !DISPLAY_CALLS.contains(&name.as_str()) {
                continue;
            }
            if i > 0 && matches!(toks.get(i - 1), Some(LuaTok::Op('.') | LuaTok::Op(':'))) {
                continue;
            }
            if !matches!(toks.get(i + 1), Some(LuaTok::Op('('))) {
                continue;
            }
            let mut depth = 0i32;
            let mut k = i + 1;
            while k < toks.len() {
                match &toks[k] {
                    LuaTok::Op('(') => depth += 1,
                    LuaTok::Op(')') => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    LuaTok::Str(lit, line) => out.push((lit.clone(), *line, name.clone())),
                    _ => {}
                }
                k += 1;
            }
        }
        out
    }

    fn include_paths(toks: &[LuaTok]) -> Vec<String> {
        let mut out = Vec::new();
        for i in 0..toks.len() {
            let LuaTok::Ident(name) = &toks[i] else {
                continue;
            };
            if name != "Include" || !matches!(toks.get(i + 1), Some(LuaTok::Op('('))) {
                continue;
            }
            if let Some(LuaTok::Str(inc, _)) = toks.get(i + 2) {
                out.push(inc.replace("\\\\", "\\"));
            }
        }
        out
    }

    fn include_vpath(root: &DataRoot, script_path: &str, include: &str) -> String {
        if include.starts_with(['\\', '/']) {
            return include.to_string();
        }
        let script = script_path.trim().replace('/', "\\");
        let dir = script.rsplit_once('\\').map_or("", |(dir, _)| dir);
        let local = format!("{dir}\\{}", include.replace('/', "\\"));
        if root.exists(&local) {
            local
        } else {
            include.to_string()
        }
    }

    fn contains_han(text: &str) -> bool {
        text.chars().any(|c| {
            ('\u{4e00}'..='\u{9fff}').contains(&c) || ('\u{3400}'..='\u{4dbf}').contains(&c)
        })
    }

    #[test]
    fn loaded_world_talker_and_helper_display_literals_translate_without_han() {
        let Some(root) = server_data() else { return };
        let templates = crate::combat::NpcTemplateTable::load(&root);
        let mut maps = Vec::new();
        for slot in crate::world::load_worlds(&root) {
            if let Some(map) = crate::region::load_map(&root, &slot) {
                maps.push(map);
            }
        }
        let mut talker_worlds = std::collections::BTreeSet::new();
        let mut scripts: std::collections::BTreeMap<String, String> =
            std::collections::BTreeMap::new();
        for map in &maps {
            let npcs = crate::combat::build_npcs(&root, std::slice::from_ref(map), &templates);
            for npc in npcs.iter().filter(|n| n.kind == 3 && !n.script.is_empty()) {
                talker_worlds.insert(map.id);
                let key = npc.script.replace('/', "\\").to_ascii_lowercase();
                scripts.entry(key).or_insert_with(|| npc.script.clone());
            }
        }
        assert_eq!(talker_worlds.len(), 39, "loaded worlds with kind=3 talker NPCs");
        assert_eq!(scripts.len(), 517, "distinct talker scripts across all loaded worlds");
        let overlay = ViOverlay::load_from_path(&repo_root().join("data/vi/overlay.tsv"));
        let mut pending: Vec<String> = scripts.values().cloned().collect();
        let mut seen = std::collections::BTreeSet::new();
        let mut scanned = 0usize;
        let mut helper_count = 0usize;
        let mut checked_han = 0usize;
        let mut failures = Vec::new();
        while let Some(script) = pending.pop() {
            let key = script.replace('/', "\\").to_ascii_lowercase();
            if !seen.insert(key.clone()) {
                continue;
            }
            let Ok(bytes) = root.read(&script) else {
                continue;
            };
            scanned += 1;
            if !scripts.contains_key(&key) {
                helper_count += 1;
            }
            let text = decode_gbk(&bytes);
            let toks = lex_lua(&text);
            for inc in include_paths(&toks) {
                let next = include_vpath(&root, &script, &inc);
                if !seen.contains(&next.replace('/', "\\").to_ascii_lowercase()) {
                    pending.push(next);
                }
            }
            for (lit, line, call) in display_literals(&toks) {
                if !contains_han(&lit) {
                    continue;
                }
                checked_han += 1;
                let translated = overlay.translate(&lit);
                if contains_han(&translated) {
                    failures.push(format!("{script}:{line} {call}({lit:?}) -> {translated:?}"));
                }
            }
        }
        assert!(scanned >= 530, "expected talker scripts and helpers, scanned {scanned}");
        assert_eq!(helper_count, 22, "reachable helper files outside talker scripts");
        assert!(checked_han > 900, "expected Han display literals to check, checked {checked_han}");
        assert!(
            failures.is_empty(),
            "untranslated Han display literals:\n{}",
            failures.join("\n")
        );
    }
    #[test]
    fn npc_names_parse_skips_comments_and_display_falls_back() {
        let names = NpcNames::parse("# c\n\n东北虎\tĐông Bắc hổ \nbad line\n\tempty key\n白猪\tHeo trắng\n");
        assert_eq!(names.len(), 2);
        assert_eq!(names.get("白猪"), Some("Heo trắng"));
        assert_eq!(names.display("东北虎"), "Đông Bắc hổ");
        assert_eq!(names.display("Nguyễn Văn A"), "Nguyễn Văn A");
        let none = NpcNames::load_from_path(Path::new("/nonexistent/npc_names.tsv"));
        assert_eq!(none.len(), 0);
        assert_eq!(none.display("东北虎"), "东北虎");
    }

    #[test]
    fn real_npc_names_cover_templates_and_map_names_without_han() {
        let path = repo_root().join("data/vi/npc_names.tsv");
        let raw = fs::read_to_string(&path).expect("npc_names.tsv");
        let mut keys = std::collections::HashSet::new();
        let mut entries = 0usize;
        for line in raw.lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let (key, value) = line.split_once('\t').expect("key<TAB>value");
            assert!(keys.insert(key.to_string()), "duplicate npc name key {key}");
            assert!(!value.trim().is_empty(), "empty translation for {key}");
            assert!(
                !value.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)),
                "Han translation for {key}: {value}"
            );
            entries += 1;
        }
        let names = NpcNames::load_from_path(&path);
        assert_eq!(names.len(), 838);
        assert_eq!(entries, 838);
        assert_eq!(names.get("东北虎"), Some("Đông Bắc hổ"));
        assert_eq!(names.get("华南虎"), Some("Hoa Nam hổ"));
        assert_eq!(names.get("梅花鹿"), Some("Hươu đốm"));
        assert_eq!(names.get("白猪"), Some("Heo trắng"));
        assert_eq!(names.get("唐门侍卫"), Some("Đường Môn Thị Vệ"));
        assert_eq!(names.get("车夫"), Some("Xa phu"));
        assert_eq!(names.get("船夫"), Some("Thuyền Phu"));
        if let Some(root) = server_data() {
            let txt = root.read_text(r"\settings\NpcS.txt").expect("NpcS.txt");
            let tab = jx_data::TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let name = tab.get(row, "Name").unwrap_or("").trim();
                assert!(
                    names.get(name).is_some(),
                    "missing npc_names entry for template row {row}: {name}"
                );
            }
            let default = sibling_path(&root, None, "npc_names.tsv");
            assert!(default.ends_with("vi/npc_names.tsv"));
            assert_eq!(NpcNames::load_from_path(&default).len(), 838);
        }
    }


    #[test]
    fn obj_names_parse_falls_back_to_overlay_and_keeps_unknown_text() {
        let names = ObjNames::parse("# c\n\n宝箱1\tBảo rương 1 \nbad line\n\tempty key\n石头\tĐá\n");
        assert_eq!(names.len(), 2);
        assert_eq!(names.get("宝箱1"), Some("Bảo rương 1"));
        assert_eq!(names.display("石头"), "Đá");
        assert_eq!(names.display("未翻译名称"), "未翻译名称");
        let none = ObjNames::load_from_path(Path::new("/nonexistent/obj_names.tsv"));
        assert_eq!(none.len(), 0);
        let overlay = ViOverlay::parse("宝箱1\tOVERLAY\n仅覆盖\tChỉ overlay\n");
        assert_eq!(names.display_with("宝箱1", &overlay), "Bảo rương 1");
        assert_eq!(names.display_with("仅覆盖", &overlay), "Chỉ overlay");
        assert_eq!(names.display_with("未翻译名称", &overlay), "未翻译名称");
        assert_eq!(none.display_with("仅覆盖", &overlay), "Chỉ overlay");
    }

    #[test]
    fn real_obj_names_cover_obj_data_templates_without_han() {
        let path = repo_root().join("data/vi/obj_names.tsv");
        let raw = fs::read_to_string(&path).expect("obj_names.tsv");
        assert!(!raw.contains('\r'), "obj_names.tsv must use LF");
        let mut keys = std::collections::HashSet::new();
        let mut entries = 0usize;
        for line in raw.lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let (key, value) = line.split_once('\t').expect("key<TAB>value");
            assert!(keys.insert(key.to_string()), "duplicate obj name key {key}");
            assert!(!key.trim().is_empty(), "empty obj name key");
            assert!(!value.trim().is_empty(), "empty translation for {key}");
            assert_eq!(value, value.trim(), "untrimmed translation for {key}");
            assert!(!value.contains('_'), "underscore in translation for {key}: {value}");
            assert!(
                !value.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)),
                "Han translation for {key}: {value}"
            );
            entries += 1;
        }
        let names = ObjNames::load_from_path(&path);
        assert_eq!(names.len(), 99);
        assert_eq!(entries, 99);
        assert_eq!(names.get("宝箱1"), Some("Bảo rương 1"));
        assert_eq!(names.get("告示牌1"), Some("bảng cáo thị 1"));
        assert_eq!(names.get("传送点"), Some("Điểm truyền tống"));
        assert_eq!(names.get("紫烟玉佩"), Some("Tử Yên Ngọc Bội"));
        assert_eq!(names.get("石头"), Some("Đá"));
        assert_eq!(names.get("路标1"), Some("dấu hiệu 1"));
        assert_eq!(names.get("大曼陀罗花"), Some("Đại Mạn đà la hoa"));
        if let Some(root) = server_data() {
            let txt = root.read_text(r"\settings\obj\ObjData.txt").expect("ObjData.txt");
            let tab = jx_data::TabFile::parse(&txt);
            let mut han_templates = 0usize;
            for row in 2..=tab.height() {
                let name = tab.get(row, "Name").unwrap_or("").trim();
                let has_han = name
                    .chars()
                    .any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c) || ('\u{3400}'..='\u{4dbf}').contains(&c));
                if has_han {
                    han_templates += 1;
                    assert!(names.get(name).is_some(), "missing obj_names entry for row {row}: {name}");
                }
            }
            assert_eq!(han_templates, 105, "Han template rows in ObjData.txt");
            let default = sibling_path(&root, None, "obj_names.tsv");
            assert!(default.ends_with("vi/obj_names.tsv"));
            assert_eq!(ObjNames::load_from_path(&default).len(), 99);
        }
    }

    #[test]
    fn loaded_world_interactive_obj_names_translate_without_han() {
        let Some(root) = server_data() else { return };
        let templates = crate::objects::ObjTemplateTable::load(&root);
        let mut maps = Vec::new();
        for slot in crate::world::load_worlds(&root) {
            if let Some(map) = crate::region::load_map(&root, &slot) {
                maps.push(map);
            }
        }
        let objs = crate::objects::build_objs(&templates, &maps);
        let names = ObjNames::load_from_path(&repo_root().join("data/vi/obj_names.tsv"));
        let overlay = ViOverlay::load_from_path(&repo_root().join("data/vi/overlay.tsv"));
        let mut interactive = 0usize;
        let mut distinct = std::collections::BTreeSet::new();
        let mut failures = Vec::new();
        for obj in objs.iter().filter(|o| o.interactive()) {
            interactive += 1;
            distinct.insert(obj.name.clone());
            assert!(
                names.get(&obj.name).is_some(),
                "interactive obj name missing from obj_names.tsv: {}",
                obj.name
            );
            let display = names.display_with(&obj.name, &overlay);
            if display.chars().any(|c| {
                ('\u{4e00}'..='\u{9fff}').contains(&c) || ('\u{3400}'..='\u{4dbf}').contains(&c)
            }) {
                failures.push((obj.name.clone(), display));
            }
        }
        assert_eq!(maps.len(), 57, "loaded worlds");
        assert_eq!(interactive, 285, "interactive obj instances");
        assert_eq!(distinct.len(), 26, "distinct interactive obj names");
        assert!(failures.is_empty(), "Han obj display names remain: {failures:?}");
    }

    #[test]
    fn item_names_parse_skips_comments_and_display_falls_back() {
        let names = ItemNames::parse("# c\n\n铁匕首\tThiết Trủy thủ \nbad line\n\tempty key\n金创药（中）\tKim Sáng Dược (trung)\n");
        assert_eq!(names.len(), 2);
        assert_eq!(names.get("铁匕首"), Some("Thiết Trủy thủ"));
        assert_eq!(names.display("金创药（中）"), "Kim Sáng Dược (trung)");
        assert_eq!(names.display("未翻译名称"), "未翻译名称");
        let none = ItemNames::load_from_path(Path::new("/nonexistent/item_names.tsv"));
        assert_eq!(none.len(), 0);
        assert_eq!(none.display("铁匕首"), "铁匕首");
        if let Some(root) = server_data() {
            let default = sibling_path(&root, None, "item_names.tsv");
            assert!(default.ends_with("vi/item_names.tsv"));
            assert_eq!(ItemNames::load_from_path(&default).len(), 783);
        }
    }

    #[test]
    fn real_item_names_cover_item_catalog_templates_without_han() {
        let path = repo_root().join("data/vi/item_names.tsv");
        let raw = fs::read_to_string(&path).expect("item_names.tsv");
        assert!(!raw.contains('\r'), "item_names.tsv must use LF");
        let mut keys = std::collections::HashSet::new();
        let mut values = std::collections::HashSet::new();
        let mut entries = 0usize;
        for line in raw.lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let (key, value) = line.split_once('\t').expect("key<TAB>value");
            assert!(keys.insert(key.to_string()), "duplicate item name key {key}");
            assert!(!key.trim().is_empty(), "empty item name key");
            assert_eq!(key, key.trim(), "untrimmed item name key {key:?}");
            assert!(!value.is_empty(), "empty translation for {key}");
            assert_eq!(value, value.trim(), "untrimmed translation for {key}");
            assert!(!value.contains('_'), "underscore in translation for {key}: {value}");
            assert!(!contains_han(value), "Han translation for {key}: {value}");
            values.insert(value.to_string());
            entries += 1;
        }
        assert_eq!(entries, 783);
        assert_eq!(values.len(), 773);
        let names = ItemNames::load_from_path(&path);
        assert_eq!(names.len(), 783);
        assert_eq!(names.get("铁匕首"), Some("Thiết Trủy thủ"));
        assert_eq!(names.get("金创药（小）"), Some("Kim Sáng Dược (tiểu)"));
        assert_eq!(names.get("金创药（中）"), Some("Kim Sáng Dược (trung)"));
        assert_eq!(names.get("三花散"), Some("Tam Hoa Tán"));
        assert_eq!(names.get("月饼"), Some("Bánh Trung Thu hư"));
        assert_eq!(names.get("土地符"), Some("Thổ địa phù"));
        assert_eq!(names.get("翠羽簪"), Some("Thúy Vũ trâm"));
        assert_eq!(names.get("大曼陀罗花"), Some("Đại Mạn đà la hoa"));
        assert_eq!(names.get("亮银矿"), Some("Lượng Ngân Khoáng"));
        assert_eq!(names.get("岳王剑"), Some("Nhạc Vương Kiếm"));
        assert_eq!(names.get("草鞋"), Some("Thảo Ngoa"));
        assert_eq!(names.get("明静袈裟"), Some("Minh Tĩnh Cà Sa"));
        assert_eq!(names.get("碧玺戒指"), Some("Bích Tỷ Giới Chỉ"));
        assert_eq!(names.get("阿琼的戒指"), Some("Nhẫn của A Kinh"));
        assert_eq!(names.get("梅花玉佩"), Some("Mai Hoa Ngọc Bội"));
        assert_eq!(names.get("铜钥匙"), Some("Chìa khóa Đồng"));
        assert_eq!(names.get("见性峰山洞钥匙"), Some("Chìa khóa Kiến Tính phong sơn động"));
        assert_eq!(names.get("BUG"), Some("BUG"));

        let Some(root) = server_data() else { return };
        let catalog = crate::item::ItemCatalog::load(&root);
        assert_eq!(catalog.templates.len(), 827);
        let mut han_left = Vec::new();
        for (idx, tpl) in catalog.templates.iter().enumerate() {
            assert!(
                names.get(&tpl.name).is_some(),
                "missing item_names entry for template {idx}: {}",
                tpl.name
            );
            let shown = names.display(&tpl.name);
            if shown.is_empty() || contains_han(&shown) || shown.contains('_') {
                han_left.push((idx, tpl.name.clone(), shown));
            }
        }
        assert!(han_left.is_empty(), "untranslated item display names: {han_left:?}");
    }
}
