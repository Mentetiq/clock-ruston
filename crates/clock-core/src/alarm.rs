//! Alarm model, validation, and local-time occurrence search.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::time::{CivilDate, CivilDateTime, LocalZone, Weekday};

pub const MAX_LABEL_CHARS: usize = 48;
pub const SNOOZE_MS: i64 = 5 * 60_000;
/// How late an occurrence may be noticed and still ring immediately. Anything
/// older is reported as missed instead of ringing at an unexpected hour.
pub const ALARM_GRACE_MS: i64 = 2 * 60_000;
/// How many local dates are searched for the next/previous occurrence. Two
/// weeks cover a full week plus an occurrence skipped by a DST gap.
const SEARCH_DAYS: i64 = 14;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "days", rename_all = "snake_case")]
pub enum AlarmRepeat {
    /// Fires on the next matching clock time, then switches itself off.
    Once,
    /// Fires at the given local time on each selected weekday (Monday first).
    Days(BTreeSet<Weekday>),
}

impl AlarmRepeat {
    #[must_use]
    pub fn is_once(&self) -> bool {
        matches!(self, AlarmRepeat::Once)
    }

    #[must_use]
    pub fn matches(&self, date: CivilDate) -> bool {
        match self {
            AlarmRepeat::Once => true,
            AlarmRepeat::Days(days) => days.contains(&date.weekday()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alarm {
    pub id: u64,
    pub hour: u8,
    pub minute: u8,
    pub label: String,
    pub repeat: AlarmRepeat,
    pub enabled: bool,
}

/// Editable alarm fields coming from the UI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlarmDraft {
    /// `None` creates a new alarm; `Some(id)` updates an existing one.
    pub id: Option<u64>,
    pub hour: u8,
    pub minute: u8,
    pub label: String,
    pub repeat: AlarmRepeat,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AlarmError {
    TimeOutOfRange,
    LabelTooLong,
    EmptyRepeat,
    NotFound,
}

impl Alarm {
    #[must_use]
    pub fn time_text(&self) -> String {
        crate::format::format_hm(self.hour, self.minute)
    }

    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.hour < 24
            && self.minute < 60
            && self.label.chars().count() <= MAX_LABEL_CHARS
            && match &self.repeat {
                AlarmRepeat::Once => true,
                AlarmRepeat::Days(days) => !days.is_empty(),
            }
    }

    /// Latest occurrence at or before `now_epoch_ms`. Used together with the
    /// persisted `last_checked` timestamp to detect ringing and missed alarms.
    #[must_use]
    pub fn previous_occurrence(&self, now_epoch_ms: i64, zone: &dyn LocalZone) -> Option<i64> {
        let today = zone.local(now_epoch_ms).date;
        let mut best: Option<i64> = None;
        for offset in 0..=SEARCH_DAYS {
            let date = today.add_days(-offset);
            let Some(occurrence) = occurrence_on(self, date, zone) else {
                continue;
            };
            if occurrence > now_epoch_ms {
                continue;
            }
            if best.is_none_or(|current| occurrence > current) {
                best = Some(occurrence);
            }
        }
        best
    }

    /// First occurrence strictly after `after_epoch_ms`.
    #[must_use]
    pub fn next_occurrence(&self, after_epoch_ms: i64, zone: &dyn LocalZone) -> Option<i64> {
        let today = zone.local(after_epoch_ms).date;
        for offset in 0..=SEARCH_DAYS {
            let date = today.add_days(offset);
            let Some(occurrence) = occurrence_on(self, date, zone) else {
                continue;
            };
            if occurrence > after_epoch_ms {
                return Some(occurrence);
            }
        }
        None
    }
}

/// Validates a draft and returns the trimmed label or a typed error.
pub fn validate_draft(draft: &AlarmDraft) -> Result<String, AlarmError> {
    if draft.hour > 23 || draft.minute > 59 {
        return Err(AlarmError::TimeOutOfRange);
    }
    let label = draft.label.trim().to_owned();
    if label.chars().count() > MAX_LABEL_CHARS {
        return Err(AlarmError::LabelTooLong);
    }
    if let AlarmRepeat::Days(days) = &draft.repeat {
        if days.is_empty() {
            return Err(AlarmError::EmptyRepeat);
        }
    }
    Ok(label)
}

/// Resolves an alarm on a specific local date. A time that does not exist due
/// to the spring-forward DST gap returns `None`.
fn occurrence_on(alarm: &Alarm, date: CivilDate, zone: &dyn LocalZone) -> Option<i64> {
    if !alarm.repeat.matches(date) {
        return None;
    }
    let civil = CivilDateTime::new(
        date.year,
        date.month,
        date.day,
        alarm.hour,
        alarm.minute,
        0,
        0,
    )?;
    zone.resolve(civil)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::FixedZone;

    fn epoch(year: i32, month: u8, day: u8, hour: u8, minute: u8) -> i64 {
        CivilDateTime::new(year, month, day, hour, minute, 0, 0)
            .expect("valid time")
            .as_utc_ms()
    }

    fn alarm(hour: u8, minute: u8, repeat: AlarmRepeat) -> Alarm {
        Alarm {
            id: 1,
            hour,
            minute,
            label: String::new(),
            repeat,
            enabled: true,
        }
    }

    fn days(list: &[Weekday]) -> AlarmRepeat {
        AlarmRepeat::Days(list.iter().copied().collect())
    }

    /// UTC+3 with a European-style DST switch for 2026:
    /// 29 March 02:00 -> 03:00 (02:30 does not exist) and
    /// 25 October 03:00 -> 02:00 (02:30 happens twice).
    struct TestDstZone;

    impl LocalZone for TestDstZone {
        fn local(&self, epoch_ms: i64) -> CivilDateTime {
            let shift = if (epoch_ms >= dst_start()) && (epoch_ms < dst_end()) {
                3 * 3_600_000
            } else {
                2 * 3_600_000
            };
            crate::time::utc_from_epoch_ms(epoch_ms + shift)
        }

        fn resolve(&self, civil: CivilDateTime) -> Option<i64> {
            let wall = civil.as_utc_ms();
            // Wall time 02:00..02:59 on the spring-forward day does not exist.
            let gap_start = dst_start() + 2 * 3_600_000;
            if wall >= gap_start && wall < gap_start + 3_600_000 {
                return None;
            }
            // DST wall time spans [29 Mar 03:00, 25 Oct 03:00). It includes the
            // ambiguous 02:00..02:59 on 25 Oct; choosing the DST mapping picks
            // the first of the two real instants.
            let dst_wall_start = dst_start() + 3 * 3_600_000;
            let dst_wall_end = dst_end() + 3 * 3_600_000;
            let offset = if wall >= dst_wall_start && wall < dst_wall_end {
                3 * 3_600_000
            } else {
                2 * 3_600_000
            };
            Some(wall - offset)
        }
    }

    fn dst_start() -> i64 {
        // 2026-03-29 00:00 UTC: local clocks jump from 02:00 to 03:00.
        epoch(2026, 3, 29, 0, 0)
    }

    fn dst_end() -> i64 {
        // 2026-10-25 00:00 UTC: local clocks fall from 03:00 back to 02:00.
        epoch(2026, 10, 25, 0, 0)
    }

    #[test]
    fn validates_time_label_and_repeat() {
        let mut draft = AlarmDraft {
            id: None,
            hour: 7,
            minute: 5,
            label: "  Зарядка  ".to_owned(),
            repeat: days(&[Weekday::Mon]),
            enabled: true,
        };
        assert_eq!(validate_draft(&draft), Ok("Зарядка".to_owned()));
        draft.hour = 24;
        assert_eq!(validate_draft(&draft), Err(AlarmError::TimeOutOfRange));
        draft.hour = 7;
        draft.repeat = AlarmRepeat::Days(BTreeSet::new());
        assert_eq!(validate_draft(&draft), Err(AlarmError::EmptyRepeat));
        draft.repeat = AlarmRepeat::Once;
        draft.label = "x".repeat(MAX_LABEL_CHARS + 1);
        assert_eq!(validate_draft(&draft), Err(AlarmError::LabelTooLong));
        draft.label = "я".repeat(MAX_LABEL_CHARS);
        assert!(validate_draft(&draft).is_ok());
    }

    #[test]
    fn next_occurrence_same_day_or_tomorrow_for_once() {
        let zone = FixedZone::from_minutes(0);
        let a = alarm(7, 0, AlarmRepeat::Once);
        assert_eq!(
            a.next_occurrence(epoch(2026, 12, 21, 6, 59), &zone),
            Some(epoch(2026, 12, 21, 7, 0))
        );
        assert_eq!(
            a.next_occurrence(epoch(2026, 12, 21, 7, 0), &zone),
            Some(epoch(2026, 12, 22, 7, 0))
        );
        assert_eq!(
            a.next_occurrence(epoch(2026, 12, 31, 23, 0), &zone),
            Some(epoch(2027, 1, 1, 7, 0))
        );
    }

    #[test]
    fn weekly_alarm_finds_selected_weekday() {
        let zone = FixedZone::from_minutes(0);
        // 2026-12-21 is Monday.
        let a = alarm(9, 30, days(&[Weekday::Wed, Weekday::Fri]));
        assert_eq!(
            a.next_occurrence(epoch(2026, 12, 21, 10, 0), &zone),
            Some(epoch(2026, 12, 23, 9, 30))
        );
        // Exactly at the alarm instant, the next one is the following week.
        assert_eq!(
            a.next_occurrence(epoch(2026, 12, 23, 9, 30), &zone),
            Some(epoch(2026, 12, 25, 9, 30))
        );
        assert_eq!(
            a.next_occurrence(epoch(2026, 12, 25, 9, 31), &zone),
            Some(epoch(2026, 12, 30, 9, 30))
        );
    }

    #[test]
    fn previous_occurrence_is_at_or_before_now() {
        let zone = FixedZone::from_minutes(0);
        let a = alarm(7, 0, days(&[Weekday::Mon, Weekday::Thu]));
        // Monday 2026-12-21, after 07:00 -> today's Monday occurrence.
        assert_eq!(
            a.previous_occurrence(epoch(2026, 12, 21, 8, 0), &zone),
            Some(epoch(2026, 12, 21, 7, 0))
        );
        // Exactly 07:00 counts as the current occurrence.
        assert_eq!(
            a.previous_occurrence(epoch(2026, 12, 21, 7, 0), &zone),
            Some(epoch(2026, 12, 21, 7, 0))
        );
        // Just before 07:00 -> previous Thursday.
        assert_eq!(
            a.previous_occurrence(epoch(2026, 12, 21, 6, 59), &zone),
            Some(epoch(2026, 12, 17, 7, 0))
        );
    }

    #[test]
    fn previous_and_next_ignore_disabled_weekdays() {
        let zone = FixedZone::from_minutes(0);
        let a = alarm(12, 0, days(&[Weekday::Sun]));
        // Sunday 2026-12-27.
        assert_eq!(
            a.next_occurrence(epoch(2026, 12, 21, 0, 0), &zone),
            Some(epoch(2026, 12, 27, 12, 0))
        );
        assert_eq!(
            a.previous_occurrence(epoch(2026, 12, 27, 11, 59), &zone),
            Some(epoch(2026, 12, 20, 12, 0))
        );
    }

    #[test]
    fn timezone_offset_changes_utc_instant() {
        let zone = FixedZone::from_minutes(180);
        let a = alarm(7, 0, AlarmRepeat::Once);
        assert_eq!(
            a.next_occurrence(epoch(2026, 12, 21, 0, 0), &zone),
            Some(epoch(2026, 12, 21, 4, 0))
        );
    }

    #[test]
    fn dst_gap_skips_the_missing_time() {
        let zone = TestDstZone;
        // Sunday 2026-03-29, weekly alarm at 02:30 does not exist that day.
        let a = alarm(2, 30, days(&[Weekday::Sun]));
        let before = epoch(2026, 3, 28, 12, 0);
        // Next valid Sunday 2026-04-05 02:30 local (UTC+3) is 23:30 UTC on 4 April.
        assert_eq!(
            a.next_occurrence(before, &zone),
            Some(epoch(2026, 4, 4, 23, 30))
        );
        // The previous real occurrence is 22 March 02:30 local (UTC+2),
        // there is no phantom occurrence inside the gap.
        assert_eq!(
            a.previous_occurrence(epoch(2026, 3, 29, 12, 0), &zone),
            Some(epoch(2026, 3, 22, 0, 30))
        );
    }

    #[test]
    fn dst_overlap_rings_once_at_the_first_instant() {
        let zone = TestDstZone;
        // Sunday 2026-10-25, 02:30 occurs twice; choose the first (DST, UTC+3).
        let a = alarm(2, 30, days(&[Weekday::Sun]));
        let first = epoch(2026, 10, 24, 23, 30);
        let after_first = epoch(2026, 10, 24, 23, 45); // 02:45 still in the first pass
        assert_eq!(
            a.next_occurrence(epoch(2026, 10, 24, 12, 0), &zone),
            Some(first)
        );
        // Next Sunday 2026-11-01 02:30 local (UTC+2) is 00:30 UTC.
        assert_eq!(
            a.next_occurrence(after_first, &zone),
            Some(epoch(2026, 11, 1, 0, 30))
        );
        let local = zone.local(after_first);
        assert_eq!(local.date, CivilDate::new(2026, 10, 25).expect("valid"));
        assert_eq!((local.hour, local.minute), (2, 45));
    }

    #[test]
    fn stored_repeat_round_trips_as_json() {
        let repeat = days(&[Weekday::Mon, Weekday::Fri]);
        let json = serde_json::to_string(&repeat).expect("serialize");
        assert!(json.contains("days"));
        assert_eq!(
            serde_json::from_str::<AlarmRepeat>(&json).expect("parse"),
            repeat
        );
    }
}
