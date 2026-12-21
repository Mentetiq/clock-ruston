//! Civil-time helpers and the time-zone boundary used by alarms.
//!
//! WASM has no access to the operating system's local time zone, so the
//! browser side implements [`LocalZone`] with JavaScript `Date`. Everything
//! else (date arithmetic, weekday matching, DST-gap handling) lives here and
//! is covered by native unit tests.

use serde::{Deserialize, Serialize};

pub const MS_PER_SECOND: i64 = 1_000;
pub const MS_PER_MINUTE: i64 = 60 * MS_PER_SECOND;
pub const MS_PER_HOUR: i64 = 60 * MS_PER_MINUTE;
pub const MS_PER_DAY: i64 = 24 * MS_PER_HOUR;

/// Day of week, Monday first. The index matches JavaScript's weekday helpers
/// after converting Sunday from `0` to `6`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

impl Weekday {
    pub const ALL: [Weekday; 7] = [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
        Weekday::Sat,
        Weekday::Sun,
    ];

    #[must_use]
    pub fn from_monday_index(index: u32) -> Option<Self> {
        Self::ALL.get(index as usize).copied()
    }

    #[must_use]
    pub fn monday_index(self) -> u32 {
        match self {
            Weekday::Mon => 0,
            Weekday::Tue => 1,
            Weekday::Wed => 2,
            Weekday::Thu => 3,
            Weekday::Fri => 4,
            Weekday::Sat => 5,
            Weekday::Sun => 6,
        }
    }

    /// Converts JS `Date.getDay()` (Sunday = 0) into a weekday.
    #[must_use]
    pub fn from_js_day(day: u32) -> Option<Self> {
        match day {
            0 => Some(Weekday::Sun),
            1 => Some(Weekday::Mon),
            2 => Some(Weekday::Tue),
            3 => Some(Weekday::Wed),
            4 => Some(Weekday::Thu),
            5 => Some(Weekday::Fri),
            6 => Some(Weekday::Sat),
            _ => None,
        }
    }
}

/// A proleptic Gregorian calendar date without a time zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CivilDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl CivilDate {
    /// Builds a date, rejecting impossible days such as 31 April.
    #[must_use]
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        if !(1..=9999).contains(&year) || !(1..=12).contains(&month) || day == 0 {
            return None;
        }
        if day > days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Days since 1970-01-01 (may be negative).
    #[must_use]
    pub fn to_epoch_days(self) -> i64 {
        let year = i64::from(self.year) - i64::from(self.month <= 2);
        let era = if year >= 0 { year } else { year - 399 } / 400;
        let year_of_era = year - era * 400;
        let month = i64::from(self.month);
        let month_prime = if month > 2 { month - 3 } else { month + 9 };
        let day_of_year = (153 * month_prime + 2) / 5 + i64::from(self.day) - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era - 719_468
    }

    #[must_use]
    pub fn from_epoch_days(days: i64) -> Self {
        let shifted = days + 719_468;
        let era = if shifted >= 0 {
            shifted
        } else {
            shifted - 146_096
        } / 146_097;
        let day_of_era = (shifted - era * 146_097) as u64;
        let year_of_era =
            (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let mut year = i64::try_from(year_of_era).unwrap_or(i64::MAX) + era * 400;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_prime = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
        let month = if month_prime < 10 {
            month_prime + 3
        } else {
            month_prime - 9
        };
        if month <= 2 {
            year += 1;
        }
        Self {
            year: i32::try_from(year).unwrap_or(i32::MAX),
            month: u8::try_from(month).unwrap_or(1),
            day: u8::try_from(day).unwrap_or(1),
        }
    }

    #[must_use]
    pub fn weekday(self) -> Weekday {
        // 1970-01-01 was a Thursday, index 3 with Monday = 0.
        let index = (self.to_epoch_days() + 3).rem_euclid(7);
        Weekday::from_monday_index(u32::try_from(index).unwrap_or(0)).unwrap_or(Weekday::Mon)
    }

    #[must_use]
    pub fn add_days(self, days: i64) -> Self {
        Self::from_epoch_days(self.to_epoch_days().saturating_add(days))
    }
}

/// A local wall-clock date and time with millisecond precision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CivilDateTime {
    pub date: CivilDate,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub millisecond: u16,
}

impl CivilDateTime {
    /// Returns `None` when the date or any time component is out of range.
    #[must_use]
    pub fn new(
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
        millisecond: u16,
    ) -> Option<Self> {
        let date = CivilDate::new(year, month, day)?;
        if hour > 23 || minute > 59 || second > 59 || millisecond > 999 {
            return None;
        }
        Some(Self {
            date,
            hour,
            minute,
            second,
            millisecond,
        })
    }

    /// Interprets the wall-clock components as UTC. Useful for fixed-offset
    /// zones and tests; real local zones go through [`LocalZone::resolve`].
    #[must_use]
    pub fn as_utc_ms(self) -> i64 {
        self.date.to_epoch_days() * MS_PER_DAY
            + i64::from(self.hour) * MS_PER_HOUR
            + i64::from(self.minute) * MS_PER_MINUTE
            + i64::from(self.second) * MS_PER_SECOND
            + i64::from(self.millisecond)
    }
}

/// Converts an epoch timestamp to UTC wall-clock components.
#[must_use]
pub fn utc_from_epoch_ms(epoch_ms: i64) -> CivilDateTime {
    let days = epoch_ms.div_euclid(MS_PER_DAY);
    let of_day = epoch_ms.rem_euclid(MS_PER_DAY);
    let hour = of_day / MS_PER_HOUR;
    let minute = (of_day % MS_PER_HOUR) / MS_PER_MINUTE;
    let second = (of_day % MS_PER_MINUTE) / MS_PER_SECOND;
    let millisecond = of_day % MS_PER_SECOND;
    CivilDateTime {
        date: CivilDate::from_epoch_days(days),
        hour: u8::try_from(hour).unwrap_or(0),
        minute: u8::try_from(minute).unwrap_or(0),
        second: u8::try_from(second).unwrap_or(0),
        millisecond: u16::try_from(millisecond).unwrap_or(0),
    }
}

/// Local time zone boundary. The browser implementation delegates to JS
/// `Date`, which knows the user's zone and DST rules.
pub trait LocalZone {
    /// Local wall-clock time at `epoch_ms`.
    fn local(&self, epoch_ms: i64) -> CivilDateTime;

    /// Epoch for a local wall-clock time. Returns `None` for a time that does
    /// not exist locally (the spring-forward DST gap). In a fall-back overlap
    /// it returns one deterministic instant, so an alarm rings only once.
    fn resolve(&self, civil: CivilDateTime) -> Option<i64>;
}

/// A zone with a constant UTC offset. Used by tests and as a safe fallback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixedZone {
    offset_ms: i64,
}

impl FixedZone {
    #[must_use]
    pub fn from_minutes(offset_minutes: i32) -> Self {
        Self {
            offset_ms: i64::from(offset_minutes) * MS_PER_MINUTE,
        }
    }
}

impl LocalZone for FixedZone {
    fn local(&self, epoch_ms: i64) -> CivilDateTime {
        utc_from_epoch_ms(epoch_ms.saturating_add(self.offset_ms))
    }

    fn resolve(&self, civil: CivilDateTime) -> Option<i64> {
        Some(civil.as_utc_ms().saturating_sub(self.offset_ms))
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_day_zero_is_thursday() {
        let date = CivilDate::new(1970, 1, 1).expect("valid date");
        assert_eq!(date.to_epoch_days(), 0);
        assert_eq!(date.weekday(), Weekday::Thu);
        assert_eq!(CivilDate::from_epoch_days(0), date);
    }

    #[test]
    fn round_trips_dates_across_leap_years() {
        let dates = [
            CivilDate::new(1899, 12, 31).expect("valid"),
            CivilDate::new(1900, 3, 1).expect("valid"),
            CivilDate::new(2000, 2, 29).expect("valid"),
            CivilDate::new(2024, 2, 29).expect("valid"),
            CivilDate::new(2026, 12, 21).expect("valid"),
            CivilDate::new(2100, 3, 1).expect("valid"),
            CivilDate::new(9999, 12, 31).expect("valid"),
        ];
        for date in dates {
            let days = date.to_epoch_days();
            assert_eq!(CivilDate::from_epoch_days(days), date);
        }
    }

    #[test]
    fn rejects_impossible_dates() {
        assert!(CivilDate::new(2026, 2, 29).is_none());
        assert!(CivilDate::new(2026, 4, 31).is_none());
        assert!(CivilDate::new(2026, 13, 1).is_none());
        assert!(CivilDate::new(0, 1, 1).is_none());
        assert!(CivilDateTime::new(2026, 1, 1, 24, 0, 0, 0).is_none());
        assert!(CivilDateTime::new(2026, 1, 1, 0, 60, 0, 0).is_none());
    }

    #[test]
    fn weekdays_advance_across_year_boundary() {
        let dec31 = CivilDate::new(2026, 12, 31).expect("valid");
        let jan01 = CivilDate::new(2027, 1, 1).expect("valid");
        assert_eq!(
            dec31.weekday().monday_index() + 1,
            jan01.weekday().monday_index()
        );
        assert_eq!(dec31.add_days(1), jan01);
        assert_eq!(
            CivilDate::new(2024, 2, 28).expect("valid").add_days(2),
            CivilDate::new(2024, 3, 1).expect("valid")
        );
    }

    #[test]
    fn fixed_zone_shifts_wall_clock() {
        let zone = FixedZone::from_minutes(180);
        // 2026-01-01 00:00 UTC is 03:00 in UTC+3.
        let local = zone.local(1_767_225_600_000);
        assert_eq!((local.hour, local.minute), (3, 0));
        assert_eq!(zone.resolve(local), Some(1_767_225_600_000));
    }

    #[test]
    fn utc_conversion_handles_negative_timestamps() {
        let local = utc_from_epoch_ms(-1);
        assert_eq!(
            local,
            CivilDateTime {
                date: CivilDate::new(1969, 12, 31).expect("valid"),
                hour: 23,
                minute: 59,
                second: 59,
                millisecond: 999,
            }
        );
    }
}
