//! Stopwatch with laps. Elapsed time comes from a monotonic clock supplied by
//! the caller (`performance.now()` in the browser), never from wall time.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lap {
    /// One-based lap number in the order laps were taken.
    pub index: u32,
    /// Time since the previous lap (or since the start for the first lap).
    pub split_ms: u64,
    /// Total elapsed time when the lap was recorded.
    pub total_ms: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stopwatch {
    accumulated_ms: u64,
    started_mono_ms: Option<u64>,
    laps: Vec<Lap>,
}

impl Stopwatch {
    #[must_use]
    pub fn is_running(&self) -> bool {
        self.started_mono_ms.is_some()
    }

    /// Elapsed time at `now_mono_ms`.
    #[must_use]
    pub fn elapsed_ms(&self, now_mono_ms: u64) -> u64 {
        let running = self
            .started_mono_ms
            .map_or(0, |started| now_mono_ms.saturating_sub(started));
        self.accumulated_ms.saturating_add(running)
    }

    #[must_use]
    pub fn laps(&self) -> &[Lap] {
        &self.laps
    }

    /// Starts timing, or resumes after a stop. Calling it twice is a no-op.
    pub fn start(&mut self, now_mono_ms: u64) {
        if self.started_mono_ms.is_none() {
            self.started_mono_ms = Some(now_mono_ms);
        }
    }

    /// Stops timing while keeping the elapsed time and laps.
    pub fn stop(&mut self, now_mono_ms: u64) {
        if let Some(started) = self.started_mono_ms.take() {
            let running = now_mono_ms.saturating_sub(started);
            self.accumulated_ms = self.accumulated_ms.saturating_add(running);
        }
    }

    /// Records a lap. Only a running stopwatch can take laps; a lap cannot be
    /// faster than one millisecond.
    pub fn lap(&mut self, now_mono_ms: u64) -> Option<Lap> {
        if !self.is_running() {
            return None;
        }
        let total_ms = self.elapsed_ms(now_mono_ms);
        let previous_total = self.laps.last().map_or(0, |lap| lap.total_ms);
        if total_ms <= previous_total {
            return None;
        }
        let index = u32::try_from(self.laps.len().saturating_add(1)).ok()?;
        let lap = Lap {
            index,
            split_ms: total_ms - previous_total,
            total_ms,
        };
        self.laps.push(lap.clone());
        Some(lap)
    }

    /// Clears elapsed time and laps and stops the stopwatch.
    pub fn reset(&mut self) {
        self.accumulated_ms = 0;
        self.started_mono_ms = None;
        self.laps.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_stop_resume_and_reset() {
        let mut sw = Stopwatch::default();
        assert_eq!(sw.elapsed_ms(1_000), 0);
        sw.stop(1_000); // no-op while stopped
        sw.start(1_000);
        sw.start(1_500); // ignored: already running
        assert_eq!(sw.elapsed_ms(2_000), 1_000);
        sw.stop(2_250);
        assert_eq!(sw.elapsed_ms(50_000), 1_250);
        sw.start(50_000);
        assert_eq!(sw.elapsed_ms(51_000), 2_250);
        sw.reset();
        assert_eq!(sw.elapsed_ms(51_000), 0);
        assert!(!sw.is_running());
        assert!(sw.laps().is_empty());
    }

    #[test]
    fn lap_splits_are_relative_to_previous_lap() {
        let mut sw = Stopwatch::default();
        sw.start(1_000);
        assert_eq!(
            sw.lap(2_500),
            Some(Lap {
                index: 1,
                split_ms: 1_500,
                total_ms: 1_500
            })
        );
        assert_eq!(
            sw.lap(3_000),
            Some(Lap {
                index: 2,
                split_ms: 500,
                total_ms: 2_000
            })
        );
        sw.stop(4_000);
        assert_eq!(
            sw.laps(),
            &[
                Lap {
                    index: 1,
                    split_ms: 1_500,
                    total_ms: 1_500
                },
                Lap {
                    index: 2,
                    split_ms: 500,
                    total_ms: 2_000
                },
            ]
        );
    }

    #[test]
    fn laps_are_ignored_when_stopped_or_empty() {
        let mut sw = Stopwatch::default();
        assert!(sw.lap(100).is_none());
        sw.start(1_000);
        assert!(sw.lap(1_000).is_none());
        sw.lap(1_001);
        assert!(sw.lap(1_001).is_none());
        assert_eq!(sw.laps().len(), 1);
        sw.stop(2_000);
        assert!(sw.lap(3_000).is_none());
    }

    #[test]
    fn laps_continue_numbering_after_resume() {
        let mut sw = Stopwatch::default();
        sw.start(0);
        sw.lap(1_000);
        sw.stop(1_500);
        sw.start(10_000);
        let lap = sw.lap(11_000);
        // Paused time does not count: 1 000 ms before the stop plus 1 500 ms
        // after the resume gives a 1 500 ms split and a 2 500 ms total.
        assert_eq!(
            lap,
            Some(Lap {
                index: 2,
                split_ms: 1_500,
                total_ms: 2_500
            })
        );
    }

    #[test]
    fn saturates_instead_of_overflowing() {
        let mut sw = Stopwatch::default();
        sw.start(u64::MAX - 10);
        assert_eq!(sw.elapsed_ms(u64::MAX), 10);
        sw.stop(u64::MAX);
        sw.start(u64::MAX);
        assert_eq!(sw.elapsed_ms(u64::MAX), 10);
    }
}
