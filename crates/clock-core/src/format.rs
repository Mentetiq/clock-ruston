//! Pure formatting and dial-angle helpers shared by the UI and its tests.

use crate::time::{CivilDate, CivilDateTime, Weekday};

/// `07:05`
#[must_use]
pub fn format_hm(hour: u8, minute: u8) -> String {
    format!("{hour:02}:{minute:02}")
}

/// `07:05:09`
#[must_use]
pub fn format_hms(hour: u8, minute: u8, second: u8) -> String {
    format!("{hour:02}:{minute:02}:{second:02}")
}

/// Time for the digital clock. Seconds are optional for compact layouts.
#[must_use]
pub fn format_clock(parts: &CivilDateTime, with_seconds: bool) -> String {
    if with_seconds {
        format_hms(parts.hour, parts.minute, parts.second)
    } else {
        format_hm(parts.hour, parts.minute)
    }
}

/// Countdown display. Partial seconds round up so a running timer shows
/// `00:01` until it has actually reached zero.
#[must_use]
pub fn format_timer_remaining(remaining_ms: u64) -> String {
    let total_seconds = remaining_ms.saturating_add(999) / 1_000;
    let seconds = total_seconds % 60;
    let total_minutes = total_seconds / 60;
    let minutes = total_minutes % 60;
    let hours = total_minutes / 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

/// Stopwatch display with hundredths, flooring so it never shows a time that
/// has not elapsed yet.
#[must_use]
pub fn format_stopwatch(elapsed_ms: u64) -> String {
    let hundredths = (elapsed_ms / 10) % 100;
    let total_seconds = elapsed_ms / 1_000;
    let seconds = total_seconds % 60;
    let total_minutes = total_seconds / 60;
    let minutes = total_minutes % 60;
    let hours = total_minutes / 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}.{hundredths:02}")
    } else {
        format!("{minutes:02}:{seconds:02}.{hundredths:02}")
    }
}

/// Clock-hand angles in degrees, clockwise from 12 o'clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DialAngles {
    pub hour: f32,
    pub minute: f32,
    pub second: f32,
}

#[must_use]
pub fn dial_angles(parts: &CivilDateTime) -> DialAngles {
    let millis = f32::from(parts.millisecond) / 1_000.0;
    let second = (f32::from(parts.second) + millis) * 6.0;
    let minute = (f32::from(parts.minute) + f32::from(parts.second) / 60.0) * 6.0;
    let hour = (f32::from(parts.hour % 12)
        + f32::from(parts.minute) / 60.0
        + f32::from(parts.second) / 3_600.0)
        * 30.0;
    DialAngles {
        hour,
        minute,
        second,
    }
}

/// Formats a relative distance such as `in 2 h 05 min`, used by the alarm list.
#[must_use]
pub fn format_until(delta_ms: i64) -> String {
    let total_minutes = if delta_ms <= 0 {
        0
    } else {
        // Round up: "in 1 min" should not read "in 0 min" while still pending.
        (delta_ms + 59_999) / 60_000
    };
    let days = total_minutes / (24 * 60);
    let hours = (total_minutes % (24 * 60)) / 60;
    let minutes = total_minutes % 60;
    if days > 0 {
        if hours > 0 {
            format!("{days} d {hours} h")
        } else {
            format!("{days} d")
        }
    } else if hours > 0 {
        format!("{hours} h {minutes:02} min")
    } else {
        format!("{minutes} min")
    }
}

/// Day-of-year ordinal used for sorting/display is not needed; this helper
/// only keeps the weekday list in a stable Monday-first order.
#[must_use]
pub fn weekday_order(weekday: Weekday) -> u32 {
    weekday.monday_index()
}

/// Compact date used in deterministic tests and documentation.
#[must_use]
pub fn format_iso_date(date: CivilDate) -> String {
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(hour: u8, minute: u8, second: u8, millisecond: u16) -> CivilDateTime {
        CivilDateTime::new(2026, 12, 21, hour, minute, second, millisecond).expect("valid time")
    }

    #[test]
    fn timer_format_rounds_partial_seconds_up() {
        assert_eq!(format_timer_remaining(0), "00:00");
        assert_eq!(format_timer_remaining(1), "00:01");
        assert_eq!(format_timer_remaining(999), "00:01");
        assert_eq!(format_timer_remaining(1_000), "00:01");
        assert_eq!(format_timer_remaining(59_001), "01:00");
        assert_eq!(format_timer_remaining(3_599_000), "59:59");
        assert_eq!(format_timer_remaining(3_600_000), "1:00:00");
        assert_eq!(format_timer_remaining(359_999_000), "99:59:59");
    }

    #[test]
    fn stopwatch_format_floors_hundredths() {
        assert_eq!(format_stopwatch(0), "00:00.00");
        assert_eq!(format_stopwatch(9), "00:00.00");
        assert_eq!(format_stopwatch(10), "00:00.01");
        assert_eq!(format_stopwatch(59_999), "00:59.99");
        assert_eq!(format_stopwatch(60_000), "01:00.00");
        assert_eq!(format_stopwatch(3_600_000), "1:00:00.00");
        assert_eq!(format_stopwatch(36_061_050), "10:01:01.05");
        assert_eq!(format_stopwatch(360_000_000), "100:00:00.00");
    }

    #[test]
    fn dial_angles_move_smoothly() {
        let noon = dial_angles(&parts(12, 0, 0, 0));
        assert_eq!(
            noon,
            DialAngles {
                hour: 0.0,
                minute: 0.0,
                second: 0.0
            }
        );
        let fifteen = dial_angles(&parts(3, 30, 15, 500));
        assert!((fifteen.hour - 105.125).abs() < 0.001);
        assert!((fifteen.minute - 181.5).abs() < 0.001);
        assert!((fifteen.second - 93.0).abs() < 0.001);
    }

    #[test]
    fn until_rounds_up_and_splits_units() {
        assert_eq!(format_until(0), "0 min");
        assert_eq!(format_until(-50), "0 min");
        assert_eq!(format_until(1), "1 min");
        assert_eq!(format_until(60_000), "1 min");
        assert_eq!(format_until(60_001), "2 min");
        assert_eq!(format_until(2 * 3_600_000 + 5 * 60_000), "2 h 05 min");
        assert_eq!(format_until(25 * 3_600_000), "1 d 1 h");
        assert_eq!(format_until(48 * 3_600_000), "2 d");
    }

    #[test]
    fn clock_and_date_strings() {
        let p = parts(7, 5, 9, 0);
        assert_eq!(format_clock(&p, true), "07:05:09");
        assert_eq!(format_clock(&p, false), "07:05");
        assert_eq!(format_hm(23, 59), "23:59");
        assert_eq!(format_iso_date(p.date), "2026-12-21");
    }
}
