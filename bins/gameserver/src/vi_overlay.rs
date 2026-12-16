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
        assert_eq!(keys.len(), 893, "overlay entry count");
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
        assert_eq!(overlay.len(), 893);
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
        ] {
            assert_eq!(overlay.get(key), Some(expected), "sample {key}");
            assert_eq!(overlay.translate(key), expected, "sample translate {key}");
        }
    }
}
