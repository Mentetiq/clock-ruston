//! Pure Rust core for the RustonOS Clock app.
//!
//! No browser APIs, globals, or hidden clock reads live here: callers pass
//! timestamps and a [`LocalZone`], and the engine returns [`Effect`]s for the
//! WASM host to execute. This keeps timer, stopwatch, alarm, DST, snooze and
//! persistence rules testable with plain `cargo test`.

pub mod alarm;
pub mod engine;
pub mod format;
pub mod stopwatch;
pub mod time;
pub mod timer;

pub use alarm::{Alarm, AlarmDraft, AlarmError, AlarmRepeat, SNOOZE_MS, validate_draft};
pub use engine::{
    Command, CommandOutcome, CoreError, Effect, Engine, HEARTBEAT_MS, Now, RingInfo, RingKind,
};
pub use format::{
    DialAngles, dial_angles, format_clock, format_hm, format_hms, format_iso_date,
    format_stopwatch, format_timer_remaining, format_until,
};
pub use stopwatch::{Lap, Stopwatch};
pub use time::{CivilDate, CivilDateTime, FixedZone, LocalZone, Weekday, utc_from_epoch_ms};
pub use timer::{DEFAULT_TIMER_MS, MAX_TIMER_MS, Timer, TimerStatus};
