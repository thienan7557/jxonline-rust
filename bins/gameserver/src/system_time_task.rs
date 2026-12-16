use jx_data::{DataRoot, TabFile};

pub const FRAMES_PER_MINUTE: u64 = 18 * 60;
pub const MINUTES_PER_DAY: i32 = 24 * 60;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemTimeTask {
    pub hour: i32,
    pub min: i32,
    pub script: String,
}

impl SystemTimeTask {
    pub fn minute_of_day(&self) -> i32 {
        self.hour * 60 + self.min
    }
}

#[derive(Clone, Debug, Default)]
pub struct SystemTimeSchedule {
    tasks: Vec<SystemTimeTask>,
    next_index: Option<usize>,
    next_deadline: u64,
}

impl SystemTimeSchedule {
    pub fn load(root: &DataRoot) -> Self {
        let mut tasks = Vec::new();
        if let Ok(txt) = root.read_text(r"\settings\systemtimetask.txt") {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let script = tab.get(row, "SCRIPT").unwrap_or("").trim();
                if script.is_empty() {
                    continue;
                }
                let hour = tab.get_int(row, "HOUR", 0);
                let min = tab.get_int(row, "MIN", 0);
                if (0..24).contains(&hour) && (0..60).contains(&min) {
                    tasks.push(SystemTimeTask {
                        hour,
                        min,
                        script: script.to_string(),
                    });
                } else {
                    eprintln!("systemtimetask row {row}: invalid time {hour}:{min}");
                }
            }
        }
        let mut schedule = Self {
            tasks,
            next_index: None,
            next_deadline: u64::MAX,
        };
        schedule.reset(0, 0);
        schedule
    }

    #[cfg(test)]
    pub fn from_tasks(tasks: Vec<SystemTimeTask>) -> Self {
        Self {
            tasks,
            next_index: None,
            next_deadline: u64::MAX,
        }
    }

    #[cfg(test)]
    pub fn tasks(&self) -> &[SystemTimeTask] {
        &self.tasks
    }

    #[cfg(test)]
    pub fn next_deadline(&self) -> u64 {
        self.next_deadline
    }

    pub fn is_due(&self, now_frame: u64) -> bool {
        self.next_index.is_some() && now_frame >= self.next_deadline
    }

    pub fn reset(&mut self, now_minute: i32, now_frame: u64) {
        let now = now_minute.rem_euclid(MINUTES_PER_DAY);
        let mut best = i32::MAX;
        let mut chosen = None;
        for (index, task) in self.tasks.iter().enumerate() {
            let interval = interval_minutes(now, task.minute_of_day(), true);
            if interval < best {
                best = interval;
                chosen = Some(index);
            }
        }
        self.next_index = chosen;
        self.next_deadline = chosen.map_or(u64::MAX, |_| {
            now_frame.saturating_add(u64::try_from(best).unwrap_or(0) as u64 * FRAMES_PER_MINUTE)
        });
    }

    pub fn take_due(&mut self, now_frame: u64, now_minute: i32) -> Vec<String> {
        if !self.is_due(now_frame) {
            return Vec::new();
        }
        let Some(index) = self.next_index else {
            return Vec::new();
        };
        let due_minute = self.tasks[index].minute_of_day();
        let scripts: Vec<String> = self
            .tasks
            .iter()
            .filter(|task| task.minute_of_day() == due_minute)
            .map(|task| task.script.clone())
            .collect();
        let now = now_minute.rem_euclid(MINUTES_PER_DAY);
        let mut best = i32::MAX;
        let mut chosen = None;
        for (index, task) in self.tasks.iter().enumerate() {
            let interval = interval_minutes(now, task.minute_of_day(), false);
            if interval < best {
                best = interval;
                chosen = Some(index);
            }
        }
        self.next_index = chosen;
        self.next_deadline = chosen.map_or(u64::MAX, |_| {
            now_frame.saturating_add(u64::try_from(best).unwrap_or(0) as u64 * FRAMES_PER_MINUTE)
        });
        scripts
    }
}

fn interval_minutes(now_minute: i32, task_minute: i32, allow_zero: bool) -> i32 {
    let delta = (task_minute - now_minute).rem_euclid(MINUTES_PER_DAY);
    if delta == 0 && !allow_zero {
        MINUTES_PER_DAY
    } else {
        delta
    }
}

pub fn local_minute_of_day() -> i32 {
    let mut now: libc::time_t = 0;
    unsafe {
        libc::time(&mut now);
    }
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let ok = unsafe { !libc::localtime_r(&now, &mut tm).is_null() };
    if !ok {
        return 0;
    }
    (tm.tm_hour as i32).rem_euclid(24) * 60 + (tm.tm_min as i32).clamp(0, 59)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(hour: i32, min: i32, script: &str) -> SystemTimeTask {
        SystemTimeTask {
            hour,
            min,
            script: script.to_string(),
        }
    }

    #[test]
    fn fires_at_daily_hour_and_does_not_fire_before_the_deadline() {
        let mut schedule = SystemTimeSchedule::from_tasks(vec![task(20, 0, r"\s\t.lua")]);
        schedule.reset(19 * 60, 100);
        assert_eq!(schedule.next_deadline(), 100 + 60 * FRAMES_PER_MINUTE);
        assert!(schedule.take_due(100 + 60 * FRAMES_PER_MINUTE - 1, 19 * 60 + 59).is_empty());
        assert_eq!(
            schedule.take_due(100 + 60 * FRAMES_PER_MINUTE, 20 * 60),
            vec![r"\s\t.lua".to_string()]
        );
        assert_eq!(
            schedule.next_deadline(),
            100 + 60 * FRAMES_PER_MINUTE + 1440 * FRAMES_PER_MINUTE
        );
        assert!(schedule
            .take_due(100 + 60 * FRAMES_PER_MINUTE + 1, 20 * 60)
            .is_empty());
    }

    #[test]
    fn wraps_to_tomorrow_when_time_already_passed_or_exactly_equal_at_boot() {
        let mut schedule = SystemTimeSchedule::from_tasks(vec![task(20, 0, r"\a.lua")]);
        schedule.reset(21 * 60, 0);
        assert_eq!(schedule.next_deadline(), 23 * 60 * FRAMES_PER_MINUTE);
        schedule.reset(20 * 60, 50);
        assert_eq!(schedule.next_deadline(), 50);
        assert_eq!(schedule.take_due(50, 20 * 60), vec![r"\a.lua".to_string()]);
        assert_eq!(schedule.next_deadline(), 50 + 1440 * FRAMES_PER_MINUTE);
    }

    #[test]
    fn multiple_rows_at_the_same_minute_all_fire_in_row_order_once_per_day() {
        let mut schedule = SystemTimeSchedule::from_tasks(vec![
            task(8, 30, r"\first.lua"),
            task(20, 0, r"\second.lua"),
            task(20, 0, r"\third.lua"),
        ]);
        schedule.reset(19 * 60, 0);
        let due = schedule.take_due(60 * FRAMES_PER_MINUTE, 20 * 60);
        assert_eq!(due, vec![r"\second.lua".to_string(), r"\third.lua".to_string()]);
        assert_eq!(schedule.next_deadline(), (60 + 750) * FRAMES_PER_MINUTE);
        assert!(schedule.take_due(60 * FRAMES_PER_MINUTE + 1, 20 * 60).is_empty());
    }

    #[test]
    fn real_filesystem_schedule_has_songjin_opener_at_20_00() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else {
            return;
        };
        let schedule = SystemTimeSchedule::load(&root);
        assert!(schedule.tasks().iter().any(|task| {
            (task.hour, task.min) == (20, 0)
                && task.script == r"\script\missions\宋金战场pk战\定时任务触发.lua"
        }));
    }
}
