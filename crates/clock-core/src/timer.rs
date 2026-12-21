//! Countdown timer state machine. Countdowns use absolute wall-clock deadlines
//! so throttled timers, sleep, and reloads do not make them drift.

use serde::{Deserialize, Serialize};

/// 99:59:59, the largest value the hour/minute/second inputs can express.
pub const MAX_TIMER_MS: u64 = (99 * 3_600 + 59 * 60 + 59) * 1_000;
pub const DEFAULT_TIMER_MS: u64 = 5 * 60 * 1_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimerStatus {
    Idle,
    Running,
    Paused,
    Finished,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timer {
    duration_ms: u64,
    remaining_ms: u64,
    status: TimerStatus,
    deadline_ms: Option<i64>,
}

impl Default for Timer {
    fn default() -> Self {
        Self::with_duration(DEFAULT_TIMER_MS)
    }
}

impl Timer {
    #[must_use]
    pub fn with_duration(duration_ms: u64) -> Self {
        let duration_ms = duration_ms.min(MAX_TIMER_MS);
        Self {
            duration_ms,
            remaining_ms: duration_ms,
            status: TimerStatus::Idle,
            deadline_ms: None,
        }
    }

    #[must_use]
    pub fn duration_ms(&self) -> u64 {
        self.duration_ms
    }

    #[must_use]
    pub fn status(&self) -> TimerStatus {
        self.status
    }

    #[must_use]
    pub fn deadline_ms(&self) -> Option<i64> {
        self.deadline_ms
    }

    /// Remaining time at `now_epoch_ms`. While running this is derived from
    /// the deadline instead of a decrementing counter.
    #[must_use]
    pub fn remaining_at(&self, now_epoch_ms: i64) -> u64 {
        match (self.status, self.deadline_ms) {
            (TimerStatus::Running, Some(deadline)) => {
                u64::try_from(deadline.saturating_sub(now_epoch_ms).max(0)).unwrap_or(u64::MAX)
            }
            _ => self.remaining_ms,
        }
    }

    /// Fraction of the configured duration already elapsed, in `0.0..=1.0`.
    #[must_use]
    pub fn progress_at(&self, now_epoch_ms: i64) -> f32 {
        if self.duration_ms == 0 {
            return 0.0;
        }
        let remaining = self.remaining_at(now_epoch_ms).min(self.duration_ms);
        let elapsed = self.duration_ms - remaining;
        elapsed as f32 / self.duration_ms as f32
    }

    /// Changes the configured duration. Only an idle timer can be edited;
    /// the UI hides the inputs while a timer is running, paused, or finished.
    pub fn set_duration(&mut self, duration_ms: u64) {
        if self.status != TimerStatus::Idle {
            return;
        }
        self.duration_ms = duration_ms.min(MAX_TIMER_MS);
        self.remaining_ms = self.duration_ms;
        self.deadline_ms = None;
    }

    /// Starts or resumes the timer. A finished timer restarts from its full
    /// duration. A zero-length timer does not start.
    pub fn start(&mut self, now_epoch_ms: i64) {
        if self.status == TimerStatus::Running {
            return;
        }
        if self.status == TimerStatus::Finished {
            self.remaining_ms = self.duration_ms;
        }
        if self.remaining_ms == 0 {
            return;
        }
        let remaining = i64::try_from(self.remaining_ms).unwrap_or(i64::MAX);
        self.status = TimerStatus::Running;
        self.deadline_ms = Some(now_epoch_ms.saturating_add(remaining));
    }

    pub fn pause(&mut self, now_epoch_ms: i64) {
        if self.status != TimerStatus::Running {
            return;
        }
        self.remaining_ms = self.remaining_at(now_epoch_ms);
        self.deadline_ms = None;
        self.status = if self.remaining_ms == 0 {
            TimerStatus::Finished
        } else {
            TimerStatus::Paused
        };
    }

    /// Returns to the idle state keeping the configured duration.
    pub fn reset(&mut self) {
        self.remaining_ms = self.duration_ms;
        self.deadline_ms = None;
        self.status = TimerStatus::Idle;
    }

    /// Marks the timer finished if its deadline has passed. Returns `true`
    /// only on the transition, so completion is reported exactly once.
    pub fn finish_if_due(&mut self, now_epoch_ms: i64) -> bool {
        if self.status != TimerStatus::Running {
            return false;
        }
        if self
            .deadline_ms
            .is_some_and(|deadline| deadline <= now_epoch_ms)
        {
            self.remaining_ms = 0;
            self.deadline_ms = None;
            self.status = TimerStatus::Finished;
            true
        } else {
            false
        }
    }

    /// Repairs fields loaded from untrusted storage.
    pub fn normalize(&mut self) {
        self.duration_ms = self.duration_ms.min(MAX_TIMER_MS);
        match self.status {
            TimerStatus::Idle => {
                self.remaining_ms = self.duration_ms;
                self.deadline_ms = None;
            }
            TimerStatus::Paused => {
                self.remaining_ms = self.remaining_ms.min(self.duration_ms);
                if self.remaining_ms == 0 {
                    self.status = TimerStatus::Finished;
                }
                self.deadline_ms = None;
            }
            TimerStatus::Finished => {
                self.remaining_ms = 0;
                self.deadline_ms = None;
            }
            TimerStatus::Running => {
                if self.deadline_ms.is_none() {
                    self.status = TimerStatus::Paused;
                    self.remaining_ms = self.remaining_ms.min(self.duration_ms);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: i64 = 1_800_000_000_000;

    #[test]
    fn counts_down_from_absolute_deadline() {
        let mut timer = Timer::with_duration(10_000);
        assert_eq!(timer.status(), TimerStatus::Idle);
        timer.start(T0);
        assert_eq!(timer.status(), TimerStatus::Running);
        assert_eq!(timer.deadline_ms(), Some(T0 + 10_000));
        // Simulate a suspended page that wakes up 4 seconds later.
        assert_eq!(timer.remaining_at(T0 + 4_000), 6_000);
        assert!(!timer.finish_if_due(T0 + 9_999));
        assert_eq!(timer.remaining_at(T0 + 9_999), 1);
    }

    #[test]
    fn finishes_exactly_once_at_deadline() {
        let mut timer = Timer::with_duration(1_000);
        timer.start(T0);
        assert!(timer.finish_if_due(T0 + 1_000));
        assert_eq!(timer.status(), TimerStatus::Finished);
        assert_eq!(timer.remaining_at(T0 + 1_000), 0);
        assert!(!timer.finish_if_due(T0 + 1_000));
        assert!(!timer.finish_if_due(T0 + 10_000));
    }

    #[test]
    fn pause_and_resume_keep_the_remaining_time() {
        let mut timer = Timer::with_duration(60_000);
        timer.start(T0);
        timer.pause(T0 + 15_250);
        assert_eq!(timer.status(), TimerStatus::Paused);
        assert_eq!(timer.remaining_at(T0 + 999_000), 44_750);
        assert!(!timer.finish_if_due(T0 + 999_000));
        timer.start(T0 + 1_000_000);
        assert_eq!(timer.deadline_ms(), Some(T0 + 1_044_750));
        assert_eq!(timer.remaining_at(T0 + 1_044_750), 0);
    }

    #[test]
    fn pause_at_or_after_deadline_finishes() {
        let mut timer = Timer::with_duration(5_000);
        timer.start(T0);
        timer.pause(T0 + 6_000);
        assert_eq!(timer.status(), TimerStatus::Finished);
        assert_eq!(timer.remaining_at(T0 + 6_000), 0);
    }

    #[test]
    fn reset_restores_full_duration() {
        let mut timer = Timer::with_duration(30_000);
        timer.start(T0);
        timer.reset();
        assert_eq!(timer.status(), TimerStatus::Idle);
        assert_eq!(timer.remaining_at(T0 + 99_000), 30_000);
    }

    #[test]
    fn finished_timer_restarts_from_full_duration() {
        let mut timer = Timer::with_duration(2_000);
        timer.start(T0);
        assert!(timer.finish_if_due(T0 + 2_000));
        timer.start(T0 + 5_000);
        assert_eq!(timer.status(), TimerStatus::Running);
        assert_eq!(timer.remaining_at(T0 + 5_000), 2_000);
    }

    #[test]
    fn zero_duration_never_starts() {
        let mut timer = Timer::with_duration(0);
        timer.start(T0);
        assert_eq!(timer.status(), TimerStatus::Idle);
        assert!(!timer.finish_if_due(T0 + 1));
    }

    #[test]
    fn duration_is_clamped_and_only_editable_while_idle() {
        let mut timer = Timer::with_duration(u64::MAX);
        assert_eq!(timer.duration_ms(), MAX_TIMER_MS);
        timer.start(T0);
        timer.set_duration(1_000);
        assert_eq!(timer.duration_ms(), MAX_TIMER_MS);
        timer.reset();
        timer.set_duration(1_000);
        assert_eq!(timer.duration_ms(), 1_000);
        assert_eq!(timer.remaining_at(T0), 1_000);
    }

    #[test]
    fn progress_is_clamped_between_zero_and_one() {
        let mut timer = Timer::with_duration(10_000);
        assert!((timer.progress_at(T0) - 0.0).abs() < f32::EPSILON);
        timer.start(T0);
        assert!((timer.progress_at(T0 + 2_500) - 0.25).abs() < 0.0001);
        assert!((timer.progress_at(T0 + 20_000) - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn normalize_repairs_corrupt_running_state() {
        let mut running_without_deadline = Timer {
            duration_ms: 5_000,
            remaining_ms: 3_000,
            status: TimerStatus::Running,
            deadline_ms: None,
        };
        running_without_deadline.normalize();
        assert_eq!(running_without_deadline.status(), TimerStatus::Paused);
        assert_eq!(running_without_deadline.remaining_at(T0), 3_000);

        let mut oversized = Timer::with_duration(10_000);
        oversized.remaining_ms = 999_999;
        oversized.status = TimerStatus::Paused;
        oversized.normalize();
        assert_eq!(oversized.remaining_at(T0), 10_000);

        let mut finished = Timer::with_duration(10_000);
        finished.status = TimerStatus::Finished;
        finished.remaining_ms = 4_000;
        finished.normalize();
        assert_eq!(finished.remaining_at(T0), 0);
    }
}
