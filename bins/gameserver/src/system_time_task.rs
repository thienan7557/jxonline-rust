use jx_data::{DataRoot, TabFile};

pub const MINUTES_PER_DAY: i32 = 24 * 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalClock {
    pub day: i64,
    pub minute: i32,
}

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
    handled_day: Vec<Option<i64>>,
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
        Self::from_tasks(tasks)
    }

    fn from_tasks(tasks: Vec<SystemTimeTask>) -> Self {
        let handled_day = vec![None; tasks.len()];
        Self { tasks, handled_day }
    }

    #[cfg(test)]
    pub fn tasks(&self) -> &[SystemTimeTask] {
        &self.tasks
    }

    fn due_tasks(&self, clock: LocalClock) -> Vec<usize> {
        let minute = clock.minute.rem_euclid(MINUTES_PER_DAY);
        let mut due: Vec<(i32, usize)> = self
            .tasks
            .iter()
            .enumerate()
            .filter(|(index, task)| {
                self.handled_day[*index] != Some(clock.day) && minute >= task.minute_of_day()
            })
            .map(|(index, task)| (task.minute_of_day(), index))
            .collect();
        due.sort_unstable();
        due.into_iter().map(|(_, index)| index).collect()
    }

    pub fn is_due(&self, clock: LocalClock) -> bool {
        !self.due_tasks(clock).is_empty()
    }

    pub fn reset(&mut self, clock: LocalClock) {
        let minute = clock.minute.rem_euclid(MINUTES_PER_DAY);
        self.handled_day = self
            .tasks
            .iter()
            .map(|task| (task.minute_of_day() < minute).then_some(clock.day))
            .collect();
    }

    pub fn take_due(&mut self, clock: LocalClock) -> Vec<String> {
        let due = self.due_tasks(clock);
        let mut scripts = Vec::with_capacity(due.len());
        for index in due {
            self.handled_day[index] = Some(clock.day);
            scripts.push(self.tasks[index].script.clone());
        }
        scripts
    }
}

pub fn local_clock() -> LocalClock {
    let mut now: libc::time_t = 0;
    unsafe {
        libc::time(&mut now);
    }
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let ok = unsafe { !libc::localtime_r(&now, &mut tm).is_null() };
    if !ok {
        return LocalClock { day: 0, minute: 0 };
    }
    LocalClock {
        day: i64::from(tm.tm_year) * 366 + i64::from(tm.tm_yday),
        minute: (tm.tm_hour as i32).rem_euclid(24) * 60 + (tm.tm_min as i32).clamp(0, 59),
    }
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

    fn clock(day: i64, minute: i32) -> LocalClock {
        LocalClock { day, minute }
    }

    #[test]
    fn fires_at_daily_hour_and_does_not_fire_before_the_deadline() {
        let mut schedule = SystemTimeSchedule::from_tasks(vec![task(20, 0, r"\s\t.lua")]);
        schedule.reset(clock(7, 19 * 60));
        assert!(!schedule.is_due(clock(7, 19 * 60 + 59)));
        assert!(schedule.take_due(clock(7, 19 * 60 + 59)).is_empty());
        assert!(schedule.is_due(clock(7, 20 * 60)));
        assert_eq!(
            schedule.take_due(clock(7, 20 * 60)),
            vec![r"\s\t.lua".to_string()]
        );
        assert!(!schedule.is_due(clock(7, 20 * 60 + 1)));
        assert!(schedule.take_due(clock(7, 20 * 60 + 1)).is_empty());
        assert!(schedule.take_due(clock(7, 23 * 60 + 59)).is_empty());
        assert!(schedule.take_due(clock(8, 19 * 60 + 59)).is_empty());
        assert_eq!(
            schedule.take_due(clock(8, 20 * 60)),
            vec![r"\s\t.lua".to_string()]
        );
    }

    #[test]
    fn wraps_to_tomorrow_when_time_already_passed_or_exactly_equal_at_boot() {
        let mut schedule = SystemTimeSchedule::from_tasks(vec![task(20, 0, r"\a.lua")]);
        schedule.reset(clock(7, 21 * 60));
        assert!(!schedule.is_due(clock(7, 21 * 60)));
        assert!(schedule.take_due(clock(7, 21 * 60)).is_empty());
        assert!(schedule.take_due(clock(7, 23 * 60 + 59)).is_empty());
        assert!(schedule.take_due(clock(8, 19 * 60 + 59)).is_empty());
        assert_eq!(
            schedule.take_due(clock(8, 20 * 60)),
            vec![r"\a.lua".to_string()]
        );
        schedule.reset(clock(7, 20 * 60));
        assert!(schedule.is_due(clock(7, 20 * 60)));
        assert_eq!(
            schedule.take_due(clock(7, 20 * 60)),
            vec![r"\a.lua".to_string()]
        );
        assert!(schedule.take_due(clock(7, 20 * 60 + 1)).is_empty());
        assert_eq!(
            schedule.take_due(clock(8, 20 * 60)),
            vec![r"\a.lua".to_string()]
        );
    }

    #[test]
    fn multiple_rows_at_the_same_minute_all_fire_in_row_order_once_per_day() {
        let mut schedule = SystemTimeSchedule::from_tasks(vec![
            task(8, 30, r"\first.lua"),
            task(20, 0, r"\second.lua"),
            task(20, 0, r"\third.lua"),
        ]);
        schedule.reset(clock(7, 19 * 60));
        let due = schedule.take_due(clock(7, 20 * 60));
        assert_eq!(due, vec![r"\second.lua".to_string(), r"\third.lua".to_string()]);
        assert!(schedule.take_due(clock(7, 20 * 60 + 1)).is_empty());
        assert!(schedule.take_due(clock(7, 23 * 60 + 59)).is_empty());
        assert_eq!(
            schedule.take_due(clock(8, 8 * 60 + 30)),
            vec![r"\first.lua".to_string()]
        );
        assert!(schedule.take_due(clock(8, 8 * 60 + 31)).is_empty());
        assert_eq!(
            schedule.take_due(clock(8, 20 * 60)),
            vec![r"\second.lua".to_string(), r"\third.lua".to_string()]
        );
    }

    #[test]
    fn wall_clock_fires_at_20_00_without_early_fire_and_only_once_through_day() {
        let mut schedule = SystemTimeSchedule::from_tasks(vec![task(20, 0, r"\opener.lua")]);
        schedule.reset(clock(10, 19 * 60));
        for minute in 19 * 60..20 * 60 {
            assert!(schedule.take_due(clock(10, minute)).is_empty(), "minute {minute}");
            assert!(schedule.take_due(clock(10, minute)).is_empty(), "repeat minute {minute}");
        }
        assert_eq!(
            schedule.take_due(clock(10, 20 * 60)),
            vec![r"\opener.lua".to_string()]
        );
        for _ in 0..5 {
            assert!(schedule.take_due(clock(10, 20 * 60)).is_empty());
        }
        for minute in 20 * 60 + 1..MINUTES_PER_DAY {
            assert!(schedule.take_due(clock(10, minute)).is_empty(), "minute {minute}");
        }
    }

    #[test]
    fn simulated_tick_rates_do_not_fire_early_or_refire() {
        let start_ms: u64 = (19 * 60 + 0) * 60_000 + 37_000;
        let end_ms: u64 = (21 * 60 + 5) * 60_000;
        for tick_ms in [30_u64, 55, 70] {
            let start_minute = (start_ms / 60_000) as i32;
            let mut schedule = SystemTimeSchedule::from_tasks(vec![task(20, 0, r"\opener.lua")]);
            schedule.reset(clock(5, start_minute));
            let mut fired_at = Vec::new();
            let mut elapsed = start_ms;
            while elapsed <= end_ms {
                let total_minute = (elapsed / 60_000) as i32;
                let current = clock(5 + i64::from(total_minute / MINUTES_PER_DAY), total_minute % MINUTES_PER_DAY);
                let due = schedule.take_due(current);
                if !due.is_empty() {
                    assert!(current.minute >= 20 * 60, "tick {tick_ms}ms fired early at {current:?}");
                    fired_at.push(current);
                    assert_eq!(due, vec![r"\opener.lua".to_string()]);
                }
                elapsed += tick_ms;
            }
            assert_eq!(fired_at.len(), 1, "tick {tick_ms}ms fired {fired_at:?}");
            assert_eq!(fired_at[0].minute, 20 * 60, "tick {tick_ms}ms");
        }
    }

    #[test]
    fn fires_again_exactly_once_on_next_day_at_20_00() {
        let mut schedule = SystemTimeSchedule::from_tasks(vec![task(20, 0, r"\opener.lua")]);
        schedule.reset(clock(5, 19 * 60));
        assert_eq!(
            schedule.take_due(clock(5, 20 * 60)),
            vec![r"\opener.lua".to_string()]
        );
        assert!(schedule.take_due(clock(5, 23 * 60 + 59)).is_empty());
        assert!(schedule.take_due(clock(6, 0)).is_empty());
        assert!(schedule.take_due(clock(6, 19 * 60 + 59)).is_empty());
        assert_eq!(
            schedule.take_due(clock(6, 20 * 60)),
            vec![r"\opener.lua".to_string()]
        );
        assert!(schedule.take_due(clock(6, 20 * 60)).is_empty());
        assert!(schedule.take_due(clock(6, 23 * 60 + 59)).is_empty());
        assert_eq!(
            schedule.take_due(clock(7, 20 * 60)),
            vec![r"\opener.lua".to_string()]
        );
    }

    #[test]
    fn late_tick_past_scheduled_minute_fires_late_once_on_same_day() {
        let mut schedule = SystemTimeSchedule::from_tasks(vec![task(20, 0, r"\opener.lua")]);
        schedule.reset(clock(5, 19 * 60 + 59));
        assert_eq!(
            schedule.take_due(clock(5, 20 * 60 + 1)),
            vec![r"\opener.lua".to_string()]
        );
        assert!(schedule.take_due(clock(5, 20 * 60 + 1)).is_empty());
        assert!(schedule.take_due(clock(5, 21 * 60)).is_empty());
        assert!(schedule.take_due(clock(5, 23 * 60 + 59)).is_empty());
        assert_eq!(
            schedule.take_due(clock(6, 20 * 60)),
            vec![r"\opener.lua".to_string()]
        );
    }

    #[test]
    fn boot_after_scheduled_minute_waits_until_tomorrow() {
        let mut schedule = SystemTimeSchedule::from_tasks(vec![task(20, 0, r"\opener.lua")]);
        schedule.reset(clock(5, 20 * 60 + 1));
        assert!(schedule.take_due(clock(5, 20 * 60 + 1)).is_empty());
        assert!(schedule.take_due(clock(5, 23 * 60 + 59)).is_empty());
        assert!(schedule.take_due(clock(6, 19 * 60 + 59)).is_empty());
        assert_eq!(
            schedule.take_due(clock(6, 20 * 60)),
            vec![r"\opener.lua".to_string()]
        );
    }

    #[test]
    fn midnight_rollover_fires_zero_hour_task_once() {
        let mut schedule = SystemTimeSchedule::from_tasks(vec![task(0, 0, r"\midnight.lua")]);
        schedule.reset(clock(5, 23 * 60 + 59));
        assert!(schedule.take_due(clock(5, 23 * 60 + 59)).is_empty());
        assert_eq!(
            schedule.take_due(clock(6, 0)),
            vec![r"\midnight.lua".to_string()]
        );
        assert!(schedule.take_due(clock(6, 0)).is_empty());
        assert!(schedule.take_due(clock(6, 1)).is_empty());
        assert_eq!(
            schedule.take_due(clock(7, 0)),
            vec![r"\midnight.lua".to_string()]
        );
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
