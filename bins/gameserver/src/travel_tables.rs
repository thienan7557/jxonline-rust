use jx_data::DataRoot;

const STATION_FILE: &str = r"\settings\Station.txt";
const STATION_PRICE_FILE: &str = r"\settings\StationPrice.txt";
const WAYPOINT_FILE: &str = r"\settings\WayPoint.txt";
const WAYPOINT_PRICE_FILE: &str = r"\settings\WayPointPrice.txt";
const WHARF_FILE: &str = r"\settings\Wharf.txt";
const WHARF_PRICE_FILE: &str = r"\settings\WharfPrice.txt";

/// Cột `SECTn` / `SECT`: `map_id, x, y` (dấu phẩy ASCII hoặc `，` toàn chiều rộng).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapPoint {
    pub map_id: i32,
    pub x: i32,
    pub y: i32,
}

/// Dòng của `Station.txt` / `Wharf.txt`: cột `ID`, `DESC`, `COUNT`, `SECT1..SECT4`.
/// `points` giữ mọi ô SECT có dữ liệu; `count` là giá trị cột `COUNT` (file thật có
/// dòng khai `COUNT` nhỏ hơn số SECT, ví dụ `Wharf` id 3), dùng `active_points()` để lấy `count` ô đầu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Landing {
    pub id: i32,
    pub name: String,
    pub count: usize,
    pub points: Vec<MapPoint>,
}

#[allow(dead_code)]
impl Landing {
    pub fn active_points(&self) -> &[MapPoint] {
        &self.points[..self.count.min(self.points.len())]
    }
}

/// Dòng của `WayPoint.txt`: cột `ID`, `DESC`, `SECT`, `FightState`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WayPoint {
    pub id: i32,
    pub name: String,
    pub point: MapPoint,
    pub fight_state: i32,
}

/// Ma trận giá `StationPrice.txt` / `WharfPrice.txt`: dòng đầu là ô góc + tên điểm đi,
/// mỗi dòng sau là tên điểm đến + giá từ từng cột; `-1` = không có tuyến (lưu `None`).
/// Quy ước theo C++ gốc (`KTaskFuns.cpp` `GetInteger(nNextStationId + 1, nStationId + 1)`):
/// dòng = điểm đến, cột = điểm đi.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PriceMatrix {
    pub corner: i32,
    pub columns: Vec<String>,
    pub rows: Vec<(String, Vec<Option<i32>>)>,
}

#[allow(dead_code)]
impl PriceMatrix {
    pub fn fare(&self, from: &str, to: &str) -> Option<i32> {
        let column = self.columns.iter().position(|name| name == from)?;
        let (_, fares) = self.rows.iter().find(|(name, _)| name == to)?;
        fares.get(column).copied().flatten()
    }
}

/// `WayPointPrice.txt`: dòng đầu là ô góc + tên trạm (cột), các dòng sau không có khóa riêng
/// (tên điểm lặp lại, có dòng trống) nên chỉ định vị theo thứ tự dòng, `row` 1-based
/// khớp `WayPoint.ID` tuần tự. Dòng trống/thừa lưu `fares = None`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WayPointFares {
    pub corner: i32,
    pub stations: Vec<String>,
    pub rows: Vec<WayPointFareRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WayPointFareRow {
    pub label: String,
    pub fares: Option<Vec<i32>>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TableStats {
    pub rows: usize,
    pub errors: usize,
}

#[derive(Debug, Clone, Default)]
pub struct TravelTables {
    pub stations: Vec<Landing>,
    pub station_prices: PriceMatrix,
    pub waypoints: Vec<WayPoint>,
    pub waypoint_prices: WayPointFares,
    pub wharves: Vec<Landing>,
    pub wharf_prices: PriceMatrix,
    pub stats: TravelStats,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TravelStats {
    pub stations: TableStats,
    pub station_prices: TableStats,
    pub waypoints: TableStats,
    pub waypoint_prices: TableStats,
    pub wharves: TableStats,
    pub wharf_prices: TableStats,
}

#[allow(dead_code)]
impl TravelStats {
    pub fn total_errors(&self) -> usize {
        self.stations.errors
            + self.station_prices.errors
            + self.waypoints.errors
            + self.waypoint_prices.errors
            + self.wharves.errors
            + self.wharf_prices.errors
    }
}

#[allow(dead_code)]
impl TravelTables {
    pub fn load(root: &DataRoot) -> Self {
        let read = |path: &str| root.read_text(path).unwrap_or_default();
        Self::parse(
            &read(STATION_FILE),
            &read(STATION_PRICE_FILE),
            &read(WAYPOINT_FILE),
            &read(WAYPOINT_PRICE_FILE),
            &read(WHARF_FILE),
            &read(WHARF_PRICE_FILE),
        )
    }

    pub fn parse(
        station: &str,
        station_price: &str,
        waypoint: &str,
        waypoint_price: &str,
        wharf: &str,
        wharf_price: &str,
    ) -> Self {
        let (stations, station_stats) = parse_landings(station);
        let (station_prices, station_price_stats) = parse_price_matrix(station_price);
        let (waypoints, waypoint_stats) = parse_waypoints(waypoint);
        let (waypoint_prices, waypoint_price_stats) = parse_waypoint_fares(waypoint_price);
        let (wharves, wharf_stats) = parse_landings(wharf);
        let (wharf_prices, wharf_price_stats) = parse_price_matrix(wharf_price);
        Self {
            stations,
            station_prices,
            waypoints,
            waypoint_prices,
            wharves,
            wharf_prices,
            stats: TravelStats {
                stations: station_stats,
                station_prices: station_price_stats,
                waypoints: waypoint_stats,
                waypoint_prices: waypoint_price_stats,
                wharves: wharf_stats,
                wharf_prices: wharf_price_stats,
            },
        }
    }

    pub fn station(&self, id: i32) -> Option<&Landing> {
        self.stations.iter().find(|landing| landing.id == id)
    }

    pub fn wharf(&self, id: i32) -> Option<&Landing> {
        self.wharves.iter().find(|landing| landing.id == id)
    }

    pub fn waypoint(&self, id: i32) -> Option<&WayPoint> {
        self.waypoints.iter().find(|point| point.id == id)
    }

    pub fn waypoints(&self) -> &[WayPoint] {
        &self.waypoints
    }

    /// Giá một chiều giữa hai trạm theo `Station.ID`; `None` nếu không có tuyến (`-1`) hoặc id lạ.
    pub fn station_fare(&self, from_id: i32, to_id: i32) -> Option<i32> {
        let from = self.station(from_id)?;
        let to = self.station(to_id)?;
        self.station_prices.fare(&from.name, &to.name)
    }

    /// Giá một chiều giữa hai bến thuyền theo `Wharf.ID`.
    pub fn wharf_fare(&self, from_id: i32, to_id: i32) -> Option<i32> {
        let from = self.wharf(from_id)?;
        let to = self.wharf(to_id)?;
        self.wharf_prices.fare(&from.name, &to.name)
    }

    /// Giá từ một trạm tới một waypoint (hàng = waypoint đích, cột = trạm đi theo
    /// `KTaskFuns.cpp` `GetInteger(nWayPoint + 1, nStationId + 1)`), định vị waypoint
    /// theo thứ tự dòng (`WayPoint.ID` = số dòng).
    pub fn waypoint_fare_by_order(&self, waypoint_id: i32, station_id: i32) -> Option<i32> {
        let station = self.station(station_id)?;
        let column = self
            .waypoint_prices
            .stations
            .iter()
            .position(|name| *name == station.name)?;
        let index = usize::try_from(waypoint_id).ok()?.checked_sub(1)?;
        self.waypoint_prices
            .rows
            .get(index)?
            .fares
            .as_ref()?
            .get(column)
            .copied()
    }
}

fn data_lines(text: &str) -> impl Iterator<Item = &str> {
    text.split('\n')
        .map(|line| line.trim_end_matches('\r'))
        .filter(|line| !line.is_empty())
}

fn parse_point(cell: &str) -> Option<MapPoint> {
    let mut parts = cell.split([',', '，']).map(|part| part.trim().parse::<i32>());
    let map_id = parts.next()?.ok()?;
    let x = parts.next()?.ok()?;
    let y = parts.next()?.ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some(MapPoint { map_id, x, y })
}

fn parse_landing_row(line: &str) -> Option<Landing> {
    let cells: Vec<&str> = line.split('\t').collect();
    if cells.len() < 3 {
        return None;
    }
    let id = cells[0].trim().parse().ok()?;
    let name = cells[1].trim();
    if name.is_empty() {
        return None;
    }
    let count: usize = cells[2].trim().parse().ok()?;
    let mut points = Vec::new();
    for cell in cells[3..].iter().filter(|cell| !cell.trim().is_empty()) {
        points.push(parse_point(cell)?);
    }
    if points.len() < count {
        return None;
    }
    Some(Landing {
        id,
        name: name.to_string(),
        count,
        points,
    })
}

fn parse_landings(text: &str) -> (Vec<Landing>, TableStats) {
    let mut landings = Vec::new();
    let mut stats = TableStats::default();
    for line in data_lines(text).skip(1) {
        match parse_landing_row(line) {
            Some(landing) => landings.push(landing),
            None => stats.errors += 1,
        }
    }
    stats.rows = landings.len();
    (landings, stats)
}

fn parse_waypoint_row(line: &str) -> Option<WayPoint> {
    let cells: Vec<&str> = line.split('\t').collect();
    if cells.len() != 4 {
        return None;
    }
    Some(WayPoint {
        id: cells[0].trim().parse().ok()?,
        name: cells[1].trim().to_string(),
        point: parse_point(cells[2])?,
        fight_state: cells[3].trim().parse().ok()?,
    })
}

fn parse_waypoints(text: &str) -> (Vec<WayPoint>, TableStats) {
    let mut points = Vec::new();
    let mut stats = TableStats::default();
    for line in data_lines(text).skip(1) {
        match parse_waypoint_row(line) {
            Some(point) => points.push(point),
            None => stats.errors += 1,
        }
    }
    stats.rows = points.len();
    (points, stats)
}

fn parse_header(line: &str) -> Option<(i32, Vec<String>)> {
    let mut cells = line.split('\t');
    let corner = cells.next()?.trim().parse().ok()?;
    let names: Vec<String> = cells.map(|cell| cell.trim().to_string()).collect();
    if names.is_empty() || names.iter().any(String::is_empty) {
        return None;
    }
    Some((corner, names))
}

fn parse_fare(cell: &str) -> Option<Option<i32>> {
    let value: i32 = cell.trim().parse().ok()?;
    Some((value >= 0).then_some(value))
}

fn parse_price_matrix(text: &str) -> (PriceMatrix, TableStats) {
    let mut lines = data_lines(text);
    let mut stats = TableStats::default();
    let Some((corner, columns)) = lines.next().and_then(parse_header) else {
        if !text.trim().is_empty() {
            stats.errors += 1;
        }
        return (PriceMatrix::default(), stats);
    };
    let mut rows = Vec::new();
    for line in lines {
        let cells: Vec<&str> = line.split('\t').collect();
        let name = cells[0].trim();
        let fares: Option<Vec<Option<i32>>> = cells[1..].iter().map(|cell| parse_fare(cell)).collect();
        match fares {
            Some(fares) if !name.is_empty() && fares.len() == columns.len() => {
                rows.push((name.to_string(), fares));
            }
            _ => stats.errors += 1,
        }
    }
    stats.rows = rows.len();
    (PriceMatrix { corner, columns, rows }, stats)
}

fn parse_waypoint_fares(text: &str) -> (WayPointFares, TableStats) {
    let mut lines = data_lines(text);
    let mut stats = TableStats::default();
    let Some((corner, stations)) = lines.next().and_then(parse_header) else {
        if !text.trim().is_empty() {
            stats.errors += 1;
        }
        return (WayPointFares::default(), stats);
    };
    let mut rows = Vec::new();
    for line in lines {
        let cells: Vec<&str> = line.split('\t').collect();
        let label = cells[0].trim();
        let blank = cells.iter().all(|cell| cell.trim().is_empty());
        if blank {
            rows.push(WayPointFareRow {
                label: String::new(),
                fares: None,
            });
            continue;
        }
        let fares: Option<Vec<i32>> = cells[1..]
            .iter()
            .map(|cell| cell.trim().parse().ok())
            .collect();
        match fares {
            Some(fares) if !label.is_empty() && fares.len() == stations.len() => {
                rows.push(WayPointFareRow {
                    label: label.to_string(),
                    fares: Some(fares),
                });
            }
            _ => {
                stats.errors += 1;
                rows.push(WayPointFareRow {
                    label: label.to_string(),
                    fares: None,
                });
            }
        }
    }
    stats.rows = rows.len();
    (WayPointFares { corner, stations, rows }, stats)
}

#[allow(dead_code)]
impl WayPointFares {
    pub fn priced_rows(&self) -> usize {
        self.rows.iter().filter(|row| row.fares.is_some()).count()
    }
}

/// Task id đầu tiên lưu danh sách waypoint đã qua (`TASKVALUE_SAVEWAYPOINT_BEGIN` của C++ gốc);
/// 3 ô liên tiếp, mỗi ô một `WayPoint.ID`, cũ nhất ở ô đầu.
pub const WAYPOINT_TASK_BASE: i32 = 201;
pub const WAYPOINT_LIST_MAX: usize = 3;
/// Task id đầu tiên lưu danh sách trạm đã đến (`TASKVALUE_SAVESTATION_BEGIN`); mỗi task chứa hai
/// `Station.ID` (16 bit thấp = trạm đến trước, 16 bit cao = trạm đến sau). Giới hạn 16 trạm để không
/// chạm task 220/221 (`TASKVALUE_TIMERTASK_*`) của gốc; `Station.txt` chỉ có 15 trạm.
pub const STATION_TASK_BASE: i32 = 210;
pub const STATION_LIST_MAX: usize = 16;

pub fn visited_stations(tasks: &std::collections::HashMap<i32, i32>) -> Vec<i32> {
    let mut list = Vec::new();
    for pair in 0..(STATION_LIST_MAX / 2) as i32 {
        let packed = tasks.get(&(STATION_TASK_BASE + pair)).copied().unwrap_or(0) as u32;
        for id in [packed & 0xFFFF, packed >> 16] {
            if id != 0 {
                list.push(id as i32);
            }
        }
    }
    list
}

/// `AddStation`: thêm cuối danh sách nếu chưa có; id phải là một trạm trong `Station.txt`.
/// Trả `true` khi danh sách thay đổi.
pub fn record_station(
    tasks: &mut std::collections::HashMap<i32, i32>,
    known: &TravelTables,
    station_id: i32,
) -> bool {
    if known.station(station_id).is_none() {
        return false;
    }
    let mut list = visited_stations(tasks);
    if list.contains(&station_id) || list.len() >= STATION_LIST_MAX {
        return false;
    }
    list.push(station_id);
    for pair in 0..(STATION_LIST_MAX / 2) {
        let low = list.get(pair * 2).copied().unwrap_or(0) as u32;
        let high = list.get(pair * 2 + 1).copied().unwrap_or(0) as u32;
        let key = STATION_TASK_BASE + pair as i32;
        let packed = (low | (high << 16)) as i32;
        if packed == 0 {
            tasks.remove(&key);
        } else {
            tasks.insert(key, packed);
        }
    }
    true
}

pub fn visited_waypoints(tasks: &std::collections::HashMap<i32, i32>) -> Vec<i32> {
    (0..WAYPOINT_LIST_MAX as i32)
        .filter_map(|slot| tasks.get(&(WAYPOINT_TASK_BASE + slot)).copied())
        .filter(|&id| id > 0)
        .collect()
}

/// `AddTermini`: thêm cuối danh sách nếu chưa có, giữ tối đa 3 waypoint gần nhất (đầy thì bỏ cũ nhất,
/// đúng `LuaAddPlayerWayPoint`). Id phải là một waypoint trong `WayPoint.txt`.
pub fn record_waypoint(
    tasks: &mut std::collections::HashMap<i32, i32>,
    known: &TravelTables,
    waypoint_id: i32,
) -> bool {
    if known.waypoint(waypoint_id).is_none() {
        return false;
    }
    let mut list = visited_waypoints(tasks);
    if list.contains(&waypoint_id) {
        return false;
    }
    list.push(waypoint_id);
    while list.len() > WAYPOINT_LIST_MAX {
        list.remove(0);
    }
    for slot in 0..WAYPOINT_LIST_MAX {
        let key = WAYPOINT_TASK_BASE + slot as i32;
        match list.get(slot) {
            Some(&id) => {
                tasks.insert(key, id);
            }
            None => {
                tasks.remove(&key);
            }
        }
    }
    true
}

/// Giá và tra cứu theo `ScriptFuns.cpp`/`KTaskFuns.cpp` của C++ gốc.
impl TravelTables {
    /// `g_GetPriceToStation`: cùng trạm hoặc id lạ = 0; ô `-1` (không có tuyến) trả `-đơn vị` (âm,
    /// `GetStation` lọc bằng `> 0`); còn lại = đơn vị giá (ô góc ma trận) × ô giá.
    pub fn station_price(&self, from_id: i32, to_id: i32) -> i32 {
        if from_id == to_id || self.station(from_id).is_none() || self.station(to_id).is_none() {
            return 0;
        }
        let unit = self.station_prices.corner;
        unit.saturating_mul(self.station_fare(from_id, to_id).unwrap_or(-1))
    }

    /// `g_GetPriceToDock`, cùng quy ước với `station_price`.
    pub fn wharf_price(&self, from_id: i32, to_id: i32) -> i32 {
        if from_id == to_id || self.wharf(from_id).is_none() || self.wharf(to_id).is_none() {
            return 0;
        }
        let unit = self.wharf_prices.corner;
        unit.saturating_mul(self.wharf_fare(from_id, to_id).unwrap_or(-1))
    }

    pub fn station_name(&self, id: i32) -> String {
        self.station(id).map_or("无名城".to_string(), |s| s.name.clone())
    }

    pub fn wharf_name(&self, id: i32) -> String {
        self.wharf(id).map_or("未知码头".to_string(), |s| s.name.clone())
    }

    pub fn waypoint_name(&self, id: i32) -> String {
        self.waypoint(id).map_or("未记录".to_string(), |w| w.name.clone())
    }

    /// `GetStationPos`: một trong `COUNT` điểm đầu (`pick` chọn, lấy modulo); `None` khi `COUNT <= 0`.
    pub fn station_pos(&self, id: i32, pick: usize) -> Option<MapPoint> {
        pick_point(self.station(id)?, pick)
    }

    pub fn wharf_pos(&self, id: i32, pick: usize) -> Option<MapPoint> {
        pick_point(self.wharf(id)?, pick)
    }

    /// `GetWharfCount(cur)`: số bến có giá `> 0` từ `cur` (duyệt `1..=số dòng bảng giá`).
    pub fn wharf_destinations(&self, from_id: i32) -> Vec<i32> {
        (1..=self.wharf_prices.rows.len() as i32)
            .filter(|&to| self.wharf_price(from_id, to) > 0)
            .collect()
    }
}

fn pick_point(landing: &Landing, pick: usize) -> Option<MapPoint> {
    let active = landing.active_points();
    if active.is_empty() {
        None
    } else {
        Some(active[pick % active.len()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn station_name_index(tables: &TravelTables) -> HashMap<&str, i32> {
        tables
            .stations
            .iter()
            .map(|landing| (landing.name.as_str(), landing.id))
            .collect()
    }

    fn server_data() -> Option<DataRoot> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        DataRoot::open(path).ok()
    }

    const STATION_ROWS: usize = 15;
    const STATION_PRICE_ROWS: usize = 15;
    const WAYPOINT_ROWS: usize = 151;
    const WAYPOINT_PRICE_ROWS: usize = 159;
    const WAYPOINT_PRICE_PRICED_ROWS: usize = 145;
    const WHARF_ROWS: usize = 8;
    const WHARF_PRICE_ROWS: usize = 8;

    fn raw_lines(root: &DataRoot, path: &str) -> Vec<String> {
        root.read_text(path)
            .unwrap()
            .split('\n')
            .map(|line| line.trim_end_matches('\r').to_string())
            .filter(|line| !line.is_empty())
            .collect()
    }

    #[test]
    fn real_tables_have_the_counted_data_rows() {
        let Some(root) = server_data() else {
            return;
        };
        let tables = TravelTables::load(&root);
        assert_eq!(tables.stats.total_errors(), 0);
        assert_eq!(tables.stations.len(), STATION_ROWS);
        assert_eq!(tables.station_prices.rows.len(), STATION_PRICE_ROWS);
        assert_eq!(tables.waypoints.len(), WAYPOINT_ROWS);
        assert_eq!(tables.waypoint_prices.rows.len(), WAYPOINT_PRICE_ROWS);
        assert_eq!(tables.waypoint_prices.priced_rows(), WAYPOINT_PRICE_PRICED_ROWS);
        assert_eq!(tables.wharves.len(), WHARF_ROWS);
        assert_eq!(tables.wharf_prices.rows.len(), WHARF_PRICE_ROWS);
        assert_eq!(tables.stats.stations.rows, STATION_ROWS);
        assert_eq!(tables.stats.waypoint_prices.rows, WAYPOINT_PRICE_ROWS);
    }

    #[test]
    fn real_row_counts_match_the_files_line_for_line() {
        let Some(root) = server_data() else {
            return;
        };
        let tables = TravelTables::load(&root);
        let lines = |path| raw_lines(&root, path).len();
        assert_eq!(lines(STATION_FILE) - 1, tables.stations.len());
        assert_eq!(lines(STATION_PRICE_FILE) - 1, tables.station_prices.rows.len());
        assert_eq!(lines(WAYPOINT_FILE) - 1, tables.waypoints.len());
        assert_eq!(lines(WHARF_FILE) - 1, tables.wharves.len());
        assert_eq!(lines(WHARF_PRICE_FILE) - 1, tables.wharf_prices.rows.len());
        let price_lines = raw_lines(&root, WAYPOINT_PRICE_FILE);
        assert_eq!(price_lines.len() - 1, tables.waypoint_prices.rows.len());
        let priced = price_lines[1..]
            .iter()
            .filter(|line| !line.split('\t').next().unwrap_or("").trim().is_empty())
            .count();
        assert_eq!(priced, tables.waypoint_prices.priced_rows());
    }

    #[test]
    fn real_station_and_wharf_lookups() {
        let Some(root) = server_data() else {
            return;
        };
        let tables = TravelTables::load(&root);
        let baling = tables.station(10).unwrap();
        assert_eq!(baling.name, "巴陵县");
        assert_eq!(
            baling.points,
            vec![MapPoint { map_id: 53, x: 1582, y: 3237 }]
        );
        let zhuxian = tables.station(15).unwrap();
        assert_eq!(zhuxian.points.len(), 4);
        assert!(tables.station(3).unwrap().points.is_empty());
        assert!(tables.station(99).is_none());
        let tianwang = tables.wharf(7).unwrap();
        assert_eq!(tianwang.name, "天王帮");
        assert_eq!(tianwang.points.len(), 4);
        assert_eq!(tianwang.points[0], MapPoint { map_id: 59, x: 1932, y: 2908 });
        assert_eq!(tables.wharf(5).unwrap().name, "巴陵县");
        let bianjing = tables.wharf(3).unwrap();
        assert_eq!(bianjing.count, 1);
        assert_eq!(bianjing.points.len(), 2);
        assert_eq!(bianjing.active_points(), &bianjing.points[..1]);
    }

    #[test]
    fn real_fares_match_the_price_files() {
        let Some(root) = server_data() else {
            return;
        };
        let tables = TravelTables::load(&root);
        assert_eq!(tables.station_prices.corner, 10);
        assert_eq!(tables.station_fare(1, 2), Some(20));
        assert_eq!(tables.station_fare(10, 11), Some(10));
        assert_eq!(tables.station_fare(10, 12), Some(30));
        assert_eq!(tables.station_fare(1, 1), None);
        assert_eq!(tables.station_fare(3, 1), None);
        assert_eq!(tables.station_fare(1, 99), None);
        assert_eq!(tables.wharf_fare(1, 3), Some(40));
        assert_eq!(tables.wharf_fare(2, 6), Some(80));
        assert_eq!(tables.wharf_fare(7, 1), None);
        assert_eq!(tables.waypoint_fare_by_order(1, 1), Some(2000));
        assert_eq!(tables.waypoint_fare_by_order(41, 1), None);
        assert_eq!(tables.waypoint_fare_by_order(1, 13), None);
        assert_eq!(tables.waypoint_fare_by_order(0, 1), None);
    }

    #[test]
    fn real_station_fare_uses_row_as_destination_and_column_as_origin() {
        let Some(root) = server_data() else {
            return;
        };
        let tables = TravelTables::load(&root);
        assert_eq!(tables.station(13).unwrap().name, "稻香村");
        assert_eq!(tables.station(8).unwrap().name, "江津村");
        let rows = |name: &str| tables.station_prices.rows.iter().find(|(row, _)| row == name).unwrap();
        let columns = |name: &str| {
            tables
                .station_prices
                .columns
                .iter()
                .position(|column| column == name)
                .unwrap()
        };
        assert_eq!(rows("江津村").1[columns("稻香村")], Some(40));
        assert_eq!(rows("稻香村").1[columns("江津村")], None);
        assert_eq!(tables.station_fare(13, 8), Some(40));
        assert_eq!(tables.station_fare(8, 13), None);
    }

    #[test]
    fn real_waypoints_and_price_rows_line_up() {
        let Some(root) = server_data() else {
            return;
        };
        let tables = TravelTables::load(&root);
        let first = tables.waypoint(1).unwrap();
        assert_eq!(first.name, "华山脚下");
        assert_eq!(first.point, MapPoint { map_id: 2, x: 2288, y: 4091 });
        assert_eq!(first.fight_state, 1);
        assert_eq!(tables.waypoints().last().unwrap().id, 151);
        assert!(tables
            .waypoints()
            .iter()
            .enumerate()
            .all(|(index, point)| point.id == index as i32 + 1));
        let blank_rows: Vec<i32> = tables
            .waypoint_prices
            .rows
            .iter()
            .enumerate()
            .take(WAYPOINT_ROWS)
            .filter(|(_, row)| row.fares.is_none())
            .map(|(index, _)| index as i32 + 1)
            .collect();
        let placeholder: Vec<i32> = tables
            .waypoints()
            .iter()
            .filter(|point| point.name == "1")
            .map(|point| point.id)
            .collect();
        assert_eq!(blank_rows, placeholder);
        let differing: Vec<i32> = tables
            .waypoints()
            .iter()
            .zip(&tables.waypoint_prices.rows)
            .filter(|(point, row)| row.fares.is_some() && point.name != row.label)
            .map(|(point, _)| point.id)
            .collect();
        assert_eq!(differing, vec![3]);
        assert_eq!(tables.waypoint_prices.stations.len(), 12);
        let ids = station_name_index(&tables);
        for (index, name) in tables.waypoint_prices.stations.iter().enumerate() {
            assert_eq!(ids.get(name.as_str()), Some(&(index as i32 + 1)));
        }
    }

    #[test]
    fn station_counts_match_their_sections() {
        let Some(root) = server_data() else {
            return;
        };
        let tables = TravelTables::load(&root);
        for (path, landings) in [(STATION_FILE, &tables.stations), (WHARF_FILE, &tables.wharves)] {
            let lines = raw_lines(&root, path);
            for landing in landings {
                let declared: usize = lines
                    .iter()
                    .map(|line| line.split('\t').collect::<Vec<_>>())
                    .find(|cells| cells[0].trim() == landing.id.to_string())
                    .map(|cells| cells[2].trim().parse().unwrap())
                    .unwrap();
                assert_eq!(declared, landing.count, "{}", landing.name);
                assert!(landing.points.len() >= landing.count, "{}", landing.name);
                if (path, landing.id) != (WHARF_FILE, 3) {
                    assert_eq!(landing.points.len(), landing.count, "{}", landing.name);
                }
            }
        }
    }

    #[test]
    fn parser_skips_header_blank_lines_and_counts_bad_rows() {
        let station = "ID\tDESC\tCOUNT\tSECT1\tSECT2\tSECT3\tSECT4\r\n\
            \r\n\
            1\tA\t1\t1, 10, 20\t\t\t\r\n\
            x\tBadId\t1\t1, 10, 20\t\t\t\r\n\
            2\tB\t2\t5，1, 2\t6, 3, 4\t\t\r\n\
            3\tBadCount\t2\t1, 1, 1\t\t\t\r\n\
            6\tExtra\t1\t1, 1, 1\t2, 2, 2\t\t\r\n\
            4\tBadSect\t1\t1, 1\t\t\t\r\n\
            5\tC\t0\t\t\t\t\r\n\
            \r\n";
        let price = "10\tA\tB\r\nA\t-1\t20\r\nB\t30\t-1\r\nC\t1\r\nD\tx\t1\r\n";
        let waypoint = "ID\tDESC\tSECT\tFightState\r\n1\tP\t2,1,2\t1\r\nbad\r\n2\tQ\t2,1\t1\r\n";
        let waypoint_price = "1\tA\tB\r\nP\t2000\t2000\r\n\t\t\r\nQ\t5\r\nR\t1\t2\r\n";
        let wharf = "ID\tDESC\tCOUNT\tSECT1\r\n1\tW\t1\t7，1, 2\r\n";
        let wharf_price = "10\tW\r\nW\t-1\r\n";
        let tables = TravelTables::parse(station, price, waypoint, waypoint_price, wharf, wharf_price);

        assert_eq!(tables.stations.len(), 4);
        assert_eq!(tables.stats.stations, TableStats { rows: 4, errors: 3 });
        assert_eq!(tables.station(6).unwrap().active_points().len(), 1);
        assert_eq!(tables.station(2).unwrap().points[0], MapPoint { map_id: 5, x: 1, y: 2 });
        assert_eq!(tables.station(5).unwrap().points.len(), 0);

        assert_eq!(tables.stats.station_prices, TableStats { rows: 2, errors: 2 });
        assert_eq!(tables.station_prices.fare("A", "B"), Some(30));
        assert_eq!(tables.station_prices.fare("B", "A"), Some(20));
        assert_eq!(tables.station_prices.fare("A", "A"), None);
        assert_eq!(tables.station_prices.fare("A", "Z"), None);
        assert_eq!(tables.station_fare(1, 2), Some(30));
        assert_eq!(tables.station_fare(2, 1), Some(20));

        assert_eq!(tables.stats.waypoints, TableStats { rows: 1, errors: 2 });
        assert_eq!(tables.waypoint(1).unwrap().point.map_id, 2);

        assert_eq!(tables.stats.waypoint_prices, TableStats { rows: 4, errors: 1 });
        assert_eq!(tables.waypoint_prices.priced_rows(), 2);
        assert_eq!(tables.waypoint_prices.rows[2].label, "Q");
        assert_eq!(tables.waypoint_prices.rows[2].fares, None);
        assert_eq!(tables.waypoint_fare_by_order(1, 2), Some(2000));
        assert_eq!(tables.waypoint_fare_by_order(2, 1), None);
        assert_eq!(tables.waypoint_fare_by_order(3, 2), None);
        assert_eq!(tables.waypoint_fare_by_order(4, 1), Some(1));
        assert_eq!(tables.waypoint_fare_by_order(4, 2), Some(2));

        assert_eq!(tables.stats.wharves, TableStats { rows: 1, errors: 0 });
        assert_eq!(tables.wharf_fare(1, 1), None);
        assert_eq!(tables.stats.total_errors(), 3 + 2 + 2 + 1);
    }

    #[test]
    fn parser_tolerates_empty_and_headerless_input() {
        let tables = TravelTables::parse("", "", "", "", "", "");
        assert_eq!(tables.stats, TravelStats::default());
        assert!(tables.stations.is_empty());
        let broken = TravelTables::parse("", "oops\tA\r\n", "", "x\r\n", "", "");
        assert_eq!(broken.stats.station_prices.errors, 1);
        assert_eq!(broken.stats.waypoint_prices.errors, 1);
        assert_eq!(broken.station_fare(1, 2), None);
    }


    #[test]
    fn real_station_list_round_trips_in_tasks_210_to_217_and_rejects_unknown_ids() {
        let Some(root) = server_data() else { return };
        let tables = TravelTables::load(&root);
        let mut tasks = HashMap::new();
        assert!(visited_stations(&tasks).is_empty());
        for id in [5, 1, 5, 99, 0, -3] {
            record_station(&mut tasks, &tables, id);
        }
        assert_eq!(visited_stations(&tasks), vec![5, 1]);
        assert_eq!(tasks.get(&210), Some(&(5 | (1 << 16))));
        for id in 1..=15 {
            record_station(&mut tasks, &tables, id);
        }
        assert_eq!(visited_stations(&tasks), vec![5, 1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
        assert!(tasks.keys().all(|k| (210..218).contains(k)), "{tasks:?}");
        assert!(!record_station(&mut tasks, &tables, 15));
    }

    #[test]
    fn real_waypoint_list_is_a_three_slot_fifo_in_tasks_201_to_203() {
        let Some(root) = server_data() else { return };
        let tables = TravelTables::load(&root);
        let mut tasks = HashMap::new();
        for id in [3, 7, 3, 9999, 0] {
            record_waypoint(&mut tasks, &tables, id);
        }
        assert_eq!(visited_waypoints(&tasks), vec![3, 7]);
        assert_eq!(tasks.get(&203), None);
        assert!(record_waypoint(&mut tasks, &tables, 11));
        assert!(record_waypoint(&mut tasks, &tables, 12));
        assert_eq!(visited_waypoints(&tasks), vec![7, 11, 12]);
        assert!(!record_waypoint(&mut tasks, &tables, 11));
        assert_eq!(
            (201..=203).map(|k| tasks[&k]).collect::<Vec<_>>(),
            vec![7, 11, 12]
        );
    }

    #[test]
    fn real_prices_multiply_the_corner_unit_and_mark_missing_routes_negative() {
        let Some(root) = server_data() else { return };
        let tables = TravelTables::load(&root);
        assert_eq!(tables.station_prices.corner, 10);
        assert_eq!(tables.wharf_prices.corner, 10);
        assert_eq!(tables.station_price(10, 11), 100);
        assert_eq!(tables.station_price(10, 12), 300);
        assert_eq!(tables.station_price(10, 2), -10);
        assert_eq!(tables.station_price(8, 2), 100);
        assert_eq!(tables.station_price(2, 8), 100);
        assert_eq!(tables.station_price(13, 8), 400);
        assert_eq!(tables.station_price(8, 13), -10);
        assert_eq!(tables.station_price(10, 10), 0);
        assert_eq!(tables.station_price(10, 99), 0);
        assert_eq!(tables.wharf_price(5, 4), 100);
        assert_eq!(tables.wharf_price(5, 7), -10);
        assert_eq!(tables.wharf_destinations(5), vec![2, 4, 6]);
        assert_eq!(tables.wharf_destinations(7), Vec::<i32>::new());
        assert_eq!(tables.wharf_destinations(0), Vec::<i32>::new());
    }

    #[test]
    fn prices_saturate_instead_of_overflowing_on_huge_unit_and_fare() {
        let station = "ID\tDESC\tCOUNT\tSECT1\r\n1\tA\t1\t1, 10, 20\r\n2\tB\t1\t1, 10, 20\r\n";
        let station_price = "1000000000\tA\tB\r\nA\t-1\t20\r\nB\t100\t-1\r\n";
        let wharf = "ID\tDESC\tCOUNT\tSECT1\r\n1\tW1\t1\t1, 10, 20\r\n2\tW2\t1\t1, 10, 20\r\n";
        let wharf_price = "-2000000000\tW1\tW2\r\nW1\t-1\t20\r\nW2\t100\t-1\r\n";
        let tables = TravelTables::parse(station, station_price, "", "", wharf, wharf_price);
        assert_eq!(tables.station_price(1, 2), i32::MAX);
        assert_eq!(tables.wharf_price(1, 2), i32::MIN);
    }

    #[test]
    fn real_landing_positions_use_only_the_counted_points() {
        let Some(root) = server_data() else { return };
        let tables = TravelTables::load(&root);
        let chengdu: Vec<_> = (0..4).filter_map(|n| tables.station_pos(2, n)).collect();
        assert_eq!(chengdu.len(), 4);
        assert_eq!((chengdu[0].map_id, chengdu[0].x, chengdu[0].y), (11, 3193, 5192));
        assert_eq!((chengdu[1].map_id, chengdu[1].x, chengdu[1].y), (11, 3266, 5004));
        assert_eq!(chengdu[2], chengdu[0]);
        assert_eq!(tables.station_pos(12, 0), None);
        assert_eq!(tables.station_pos(99, 0), None);
        assert_eq!(tables.wharf_pos(3, 1), tables.wharf_pos(3, 0));
        assert_eq!(tables.station_name(10), "巴陵县");
        assert_eq!(tables.station_name(99), "无名城");
        assert_eq!(tables.wharf_name(99), "未知码头");
        assert_eq!(tables.waypoint_name(0), "未记录");
    }
}
