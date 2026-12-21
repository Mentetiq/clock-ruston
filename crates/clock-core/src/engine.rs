//! Clock, timer, stopwatch and alarm state combined into one testable engine.
//!
//! The engine never talks to the browser. Callers pass the current wall time,
//! monotonic time and a [`LocalZone`], then execute the returned [`Effect`]s
//! (persisting state, starting a ring, showing a missed-alarm notice).

use std::collections::{BTreeSet, VecDeque};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::alarm::{ALARM_GRACE_MS, Alarm, AlarmDraft, AlarmError, SNOOZE_MS, validate_draft};
use crate::stopwatch::Stopwatch;
use crate::time::LocalZone;
use crate::timer::{Timer, TimerStatus};

/// While at least one alarm or snooze exists, the engine asks to be woken this
/// often so clock changes and long sleeps are noticed and `last_checked` is
/// kept fresh for the next page load.
pub const HEARTBEAT_MS: i64 = 30_000;
const STORAGE_SCHEMA: u32 = 1;

/// Both kinds of time available to the engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// Wall-clock milliseconds since the Unix epoch.
    pub wall_ms: i64,
    /// Monotonic milliseconds (`performance.now()` rounded down).
    pub mono_ms: u64,
}

impl Now {
    #[must_use]
    pub fn new(wall_ms: i64, mono_ms: u64) -> Self {
        Self { wall_ms, mono_ms }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RingKind {
    Timer,
    Alarm,
}

/// A ringing item or a missed notice. For timers, `label` is empty and
/// `alarm_id` is `None`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingInfo {
    pub kind: RingKind,
    pub alarm_id: Option<u64>,
    pub label: String,
    /// When the item was scheduled to fire.
    pub scheduled_for_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Serialized state that the host should store verbatim.
    Persist(String),
    /// A new front ring (the first one, or the next after dismissing one).
    RingStarted(RingInfo),
    /// An occurrence was noticed too late and was recorded as missed.
    Missed(RingInfo),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    TimerSetDuration(u64),
    TimerStart,
    TimerPause,
    TimerReset,
    StopwatchStart,
    StopwatchStop,
    StopwatchLap,
    StopwatchReset,
    SaveAlarm(AlarmDraft),
    SetAlarmEnabled {
        id: u64,
        enabled: bool,
    },
    DeleteAlarm(u64),
    DismissRing,
    SnoozeRing,
    ClearMissed,
    /// Closing the Clock window while it rings acts like "stop".
    WindowClosed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoreError {
    InvalidAlarm(AlarmError),
    AlarmNotFound,
    /// Only alarm rings can be snoozed; a finished timer cannot.
    SnoozeUnavailable,
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoreError::InvalidAlarm(AlarmError::TimeOutOfRange) => {
                f.write_str("alarm time is out of range")
            }
            CoreError::InvalidAlarm(AlarmError::LabelTooLong) => {
                f.write_str("alarm label is too long")
            }
            CoreError::InvalidAlarm(AlarmError::EmptyRepeat) => {
                f.write_str("select at least one weekday")
            }
            CoreError::InvalidAlarm(AlarmError::NotFound) => f.write_str("alarm not found"),
            CoreError::AlarmNotFound => f.write_str("alarm not found"),
            CoreError::SnoozeUnavailable => f.write_str("this ring cannot be snoozed"),
        }
    }
}

impl std::error::Error for CoreError {}

impl From<AlarmError> for CoreError {
    fn from(value: AlarmError) -> Self {
        CoreError::InvalidAlarm(value)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandOutcome {
    pub effects: Vec<Effect>,
    pub error: Option<CoreError>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Snooze {
    alarm_id: u64,
    label: String,
    fire_at_ms: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PersistedState {
    schema: u32,
    next_alarm_id: u64,
    alarms: Vec<Alarm>,
    snoozes: Vec<Snooze>,
    timer: Timer,
    last_checked_ms: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct Engine {
    next_alarm_id: u64,
    alarms: Vec<Alarm>,
    snoozes: Vec<Snooze>,
    timer: Timer,
    stopwatch: Stopwatch,
    last_checked_ms: i64,
    rings: VecDeque<RingInfo>,
    missed: Vec<RingInfo>,
}

impl Default for Engine {
    fn default() -> Self {
        Self {
            next_alarm_id: 1,
            alarms: Vec::new(),
            snoozes: Vec::new(),
            timer: Timer::default(),
            stopwatch: Stopwatch::default(),
            last_checked_ms: 0,
            rings: VecDeque::new(),
            missed: Vec::new(),
        }
    }
}

impl Engine {
    /// Creates an engine from optional persisted JSON. Invalid JSON falls back
    /// to a clean state. Overdue timers are completed silently; alarms due
    /// within [`ALARM_GRACE_MS`] still ring immediately.
    #[must_use]
    pub fn load(raw: Option<&str>, now: Now, zone: &dyn LocalZone) -> (Self, Vec<Effect>) {
        let mut effects = Vec::new();
        let mut changed = false;
        let parsed = raw.and_then(|json| serde_json::from_str::<PersistedState>(json).ok());
        let had_state = parsed.is_some();

        let mut engine = Self::default();
        if let Some(state) = parsed.filter(|state| state.schema == STORAGE_SCHEMA) {
            engine.next_alarm_id = state.next_alarm_id;
            engine.alarms = state.alarms;
            engine.snoozes = state.snoozes;
            engine.timer = state.timer;
            engine.last_checked_ms = state.last_checked_ms.unwrap_or(now.wall_ms);
            changed |= engine.normalize();
        } else {
            engine.last_checked_ms = now.wall_ms;
        }

        changed |= engine.advance(now.wall_ms, zone, true, &mut effects);
        if changed || had_state {
            if let Some(json) = engine.to_json() {
                effects.push(Effect::Persist(json));
            }
        }
        (engine, effects)
    }

    #[must_use]
    pub fn alarms(&self) -> &[Alarm] {
        &self.alarms
    }

    #[must_use]
    pub fn timer(&self) -> &Timer {
        &self.timer
    }

    #[must_use]
    pub fn stopwatch(&self) -> &Stopwatch {
        &self.stopwatch
    }

    /// Pending rings, oldest first.
    #[must_use]
    pub fn rings(&self) -> &VecDeque<RingInfo> {
        &self.rings
    }

    #[must_use]
    pub fn next_ring(&self) -> Option<&RingInfo> {
        self.rings.front()
    }

    /// Missed alarm/timer notices for the dismissible banner.
    #[must_use]
    pub fn missed(&self) -> &[RingInfo] {
        &self.missed
    }

    #[must_use]
    pub fn last_checked_ms(&self) -> i64 {
        self.last_checked_ms
    }

    /// Earliest next occurrence among enabled alarms, excluding snoozes.
    #[must_use]
    pub fn upcoming_alarm(&self, now_wall_ms: i64, zone: &dyn LocalZone) -> Option<(u64, i64)> {
        self.alarms
            .iter()
            .filter(|alarm| alarm.enabled)
            .filter_map(|alarm| {
                alarm
                    .next_occurrence(now_wall_ms, zone)
                    .map(|at| (alarm.id, at))
            })
            .min_by_key(|(_, at)| *at)
    }

    /// When the host should next call [`Engine::tick`].
    #[must_use]
    pub fn next_deadline_ms(&self, now_wall_ms: i64, zone: &dyn LocalZone) -> Option<i64> {
        let mut next: Option<i64> = None;
        let mut consider = |at: i64| {
            next = Some(next.map_or(at, |current| current.min(at)));
        };

        if self.timer.status() == TimerStatus::Running {
            if let Some(deadline) = self.timer.deadline_ms() {
                consider(deadline);
            }
        }
        for snooze in &self.snoozes {
            consider(snooze.fire_at_ms);
        }

        let mut has_alarm_timer = !self.snoozes.is_empty();
        for alarm in self.alarms.iter().filter(|alarm| alarm.enabled) {
            has_alarm_timer = true;
            if let Some(at) = alarm.next_occurrence(now_wall_ms, zone) {
                consider(at);
            }
        }
        if has_alarm_timer {
            consider(now_wall_ms.saturating_add(HEARTBEAT_MS));
        }
        next
    }

    /// Processes due timers and alarms. Returns `true` when persisted state
    /// (or `last_checked`) changed.
    pub fn tick(&mut self, now_wall_ms: i64, zone: &dyn LocalZone) -> Vec<Effect> {
        let mut effects = Vec::new();
        if self.advance(now_wall_ms, zone, false, &mut effects) {
            if let Some(json) = self.to_json() {
                effects.push(Effect::Persist(json));
            }
        }
        effects
    }

    /// Handles a user command. Due items are processed before the command so
    /// e.g. starting a timer at an alarm's exact instant still rings it.
    pub fn dispatch(&mut self, command: Command, now: Now, zone: &dyn LocalZone) -> CommandOutcome {
        let mut effects = Vec::new();
        let mut changed = self.advance(now.wall_ms, zone, false, &mut effects);

        let result: Result<bool, CoreError> = (|| match command {
            Command::TimerSetDuration(ms) => {
                let before = self.timer.clone();
                self.timer.set_duration(ms);
                Ok(before != self.timer)
            }
            Command::TimerStart => {
                let before = self.timer.clone();
                self.timer.start(now.wall_ms);
                Ok(before != self.timer)
            }
            Command::TimerPause => {
                let before = self.timer.clone();
                self.timer.pause(now.wall_ms);
                Ok(before != self.timer)
            }
            Command::TimerReset => {
                let before = self.timer.clone();
                self.timer.reset();
                Ok(before != self.timer)
            }
            Command::StopwatchStart => {
                self.stopwatch.start(now.mono_ms);
                Ok(false)
            }
            Command::StopwatchStop => {
                self.stopwatch.stop(now.mono_ms);
                Ok(false)
            }
            Command::StopwatchLap => {
                self.stopwatch.lap(now.mono_ms);
                Ok(false)
            }
            Command::StopwatchReset => {
                self.stopwatch.reset();
                Ok(false)
            }
            Command::SaveAlarm(draft) => {
                let label = validate_draft(&draft)?;
                match draft.id {
                    Some(id) => {
                        let alarm = self
                            .alarms
                            .iter_mut()
                            .find(|alarm| alarm.id == id)
                            .ok_or(CoreError::AlarmNotFound)?;
                        alarm.hour = draft.hour;
                        alarm.minute = draft.minute;
                        alarm.label = label;
                        alarm.repeat = draft.repeat;
                        alarm.enabled = draft.enabled;
                        self.snoozes.retain(|snooze| snooze.alarm_id != id);
                    }
                    None => {
                        let id = self.next_alarm_id;
                        self.next_alarm_id = self.next_alarm_id.saturating_add(1);
                        self.alarms.push(Alarm {
                            id,
                            hour: draft.hour,
                            minute: draft.minute,
                            label,
                            repeat: draft.repeat,
                            enabled: draft.enabled,
                        });
                    }
                }
                Ok(true)
            }
            Command::SetAlarmEnabled { id, enabled } => {
                let alarm = self
                    .alarms
                    .iter_mut()
                    .find(|alarm| alarm.id == id)
                    .ok_or(CoreError::AlarmNotFound)?;
                alarm.enabled = enabled;
                if !enabled {
                    self.snoozes.retain(|snooze| snooze.alarm_id != id);
                }
                Ok(true)
            }
            Command::DeleteAlarm(id) => {
                let position = self
                    .alarms
                    .iter()
                    .position(|alarm| alarm.id == id)
                    .ok_or(CoreError::AlarmNotFound)?;
                self.alarms.remove(position);
                self.snoozes.retain(|snooze| snooze.alarm_id != id);
                self.remove_rings_for_alarm(id, &mut effects);
                Ok(true)
            }
            Command::DismissRing | Command::WindowClosed => {
                self.dismiss_ring(&mut effects);
                Ok(false)
            }
            Command::SnoozeRing => {
                self.snooze_ring(now.wall_ms, &mut effects)?;
                Ok(true)
            }
            Command::ClearMissed => {
                self.missed.clear();
                Ok(false)
            }
        })();

        let (command_changed, error) = match result {
            Ok(command_changed) => (command_changed, None),
            Err(error) => (false, Some(error)),
        };
        if command_changed {
            changed = true;
        }
        if changed {
            if let Some(json) = self.to_json() {
                effects.push(Effect::Persist(json));
            }
        }
        CommandOutcome { effects, error }
    }

    fn dismiss_ring(&mut self, effects: &mut Vec<Effect>) {
        self.rings.pop_front();
        if let Some(next) = self.rings.front() {
            effects.push(Effect::RingStarted(next.clone()));
        }
    }

    fn snooze_ring(
        &mut self,
        now_wall_ms: i64,
        effects: &mut Vec<Effect>,
    ) -> Result<(), CoreError> {
        let Some(front) = self.rings.front() else {
            return Err(CoreError::SnoozeUnavailable);
        };
        let Some(alarm_id) = front.alarm_id else {
            return Err(CoreError::SnoozeUnavailable);
        };
        let snooze = Snooze {
            alarm_id,
            label: front.label.clone(),
            fire_at_ms: now_wall_ms.saturating_add(SNOOZE_MS),
        };
        self.rings.pop_front();
        self.snoozes.push(snooze);
        if let Some(next) = self.rings.front() {
            effects.push(Effect::RingStarted(next.clone()));
        }
        Ok(())
    }

    fn remove_rings_for_alarm(&mut self, alarm_id: u64, effects: &mut Vec<Effect>) {
        let old_front = self.rings.front().cloned();
        self.rings.retain(|ring| ring.alarm_id != Some(alarm_id));
        let new_front = self.rings.front().cloned();
        if new_front.is_some() && new_front != old_front {
            if let Some(next) = new_front {
                effects.push(Effect::RingStarted(next));
            }
        }
    }

    fn enqueue_ring(&mut self, info: RingInfo, effects: &mut Vec<Effect>) {
        if self.rings.is_empty() {
            effects.push(Effect::RingStarted(info.clone()));
        }
        self.rings.push_back(info);
    }

    fn record_missed(&mut self, info: RingInfo, effects: &mut Vec<Effect>) {
        if !self.missed.contains(&info) {
            self.missed.push(info.clone());
            effects.push(Effect::Missed(info));
        }
    }

    /// Processes everything due at `now_wall_ms`. `startup` suppresses ringing
    /// an overdue timer after a reload; all other rules are identical.
    fn advance(
        &mut self,
        now_wall_ms: i64,
        zone: &dyn LocalZone,
        startup: bool,
        effects: &mut Vec<Effect>,
    ) -> bool {
        let mut changed = false;

        // Timer: capture the scheduled deadline before clearing it.
        let timer_deadline = self.timer.deadline_ms();
        if self.timer.finish_if_due(now_wall_ms) {
            changed = true;
            let info = RingInfo {
                kind: RingKind::Timer,
                alarm_id: None,
                label: String::new(),
                scheduled_for_ms: timer_deadline.unwrap_or(now_wall_ms),
            };
            if startup {
                self.record_missed(info, effects);
            } else {
                self.enqueue_ring(info, effects);
            }
        }

        let from = self.last_checked_ms;
        if now_wall_ms > from {
            let due_alarms: Vec<(u64, bool, RingInfo)> = self
                .alarms
                .iter()
                .filter(|alarm| alarm.enabled)
                .filter_map(|alarm| {
                    let occurrence = alarm.previous_occurrence(now_wall_ms, zone)?;
                    if occurrence > from && occurrence <= now_wall_ms {
                        Some((
                            alarm.id,
                            alarm.repeat.is_once(),
                            RingInfo {
                                kind: RingKind::Alarm,
                                alarm_id: Some(alarm.id),
                                label: alarm.label.clone(),
                                scheduled_for_ms: occurrence,
                            },
                        ))
                    } else {
                        None
                    }
                })
                .collect();

            for (alarm_id, once, info) in due_alarms {
                if now_wall_ms.saturating_sub(info.scheduled_for_ms) <= ALARM_GRACE_MS {
                    self.enqueue_ring(info, effects);
                } else {
                    self.record_missed(info, effects);
                }
                if once {
                    if let Some(alarm) = self.alarms.iter_mut().find(|alarm| alarm.id == alarm_id) {
                        alarm.enabled = false;
                    }
                }
                changed = true;
            }

            let mut due_snoozes = Vec::new();
            self.snoozes.retain(|snooze| {
                if snooze.fire_at_ms <= now_wall_ms {
                    due_snoozes.push(snooze.clone());
                    false
                } else {
                    true
                }
            });
            due_snoozes.sort_by_key(|snooze| snooze.fire_at_ms);
            for snooze in due_snoozes {
                let info = RingInfo {
                    kind: RingKind::Alarm,
                    alarm_id: Some(snooze.alarm_id),
                    label: snooze.label,
                    scheduled_for_ms: snooze.fire_at_ms,
                };
                if now_wall_ms.saturating_sub(info.scheduled_for_ms) <= ALARM_GRACE_MS {
                    self.enqueue_ring(info, effects);
                } else {
                    self.record_missed(info, effects);
                }
                changed = true;
            }
        }

        if self.last_checked_ms != now_wall_ms {
            self.last_checked_ms = now_wall_ms;
            changed = true;
        }
        changed
    }

    fn normalize(&mut self) -> bool {
        let before = (
            self.alarms.clone(),
            self.snoozes.clone(),
            self.timer.clone(),
            self.next_alarm_id,
        );
        self.timer.normalize();

        // Drop invalid alarms and duplicate ids, then repair next_alarm_id.
        let mut seen = BTreeSet::new();
        self.alarms
            .retain(|alarm| alarm.is_valid() && seen.insert(alarm.id));
        let max_id = self.alarms.iter().map(|alarm| alarm.id).max().unwrap_or(0);
        self.next_alarm_id = self.next_alarm_id.max(max_id.saturating_add(1)).max(1);

        // Snoozes may only reference an existing alarm.
        let ids: BTreeSet<u64> = self.alarms.iter().map(|alarm| alarm.id).collect();
        self.snoozes.retain(|snooze| ids.contains(&snooze.alarm_id));

        before
            != (
                self.alarms.clone(),
                self.snoozes.clone(),
                self.timer.clone(),
                self.next_alarm_id,
            )
    }

    fn to_json(&self) -> Option<String> {
        let state = PersistedState {
            schema: STORAGE_SCHEMA,
            next_alarm_id: self.next_alarm_id,
            alarms: self.alarms.clone(),
            snoozes: self.snoozes.clone(),
            timer: self.timer.clone(),
            last_checked_ms: Some(self.last_checked_ms),
        };
        serde_json::to_string(&state).ok()
    }

    /// Public for tests and diagnostics; hosts use the `Persist` effect.
    #[must_use]
    pub fn persisted_json(&self) -> Option<String> {
        self.to_json()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alarm::AlarmRepeat;
    use crate::time::FixedZone;
    use crate::timer::DEFAULT_TIMER_MS;

    const NOW: Now = Now {
        wall_ms: 1_800_000_000_000,
        mono_ms: 10_000,
    };

    fn zone() -> FixedZone {
        FixedZone::from_minutes(0)
    }

    fn persisted(effects: &[Effect]) -> Option<&str> {
        effects.iter().rev().find_map(|effect| match effect {
            Effect::Persist(json) => Some(json.as_str()),
            _ => None,
        })
    }

    fn ring_starts(effects: &[Effect]) -> Vec<&RingInfo> {
        effects
            .iter()
            .filter_map(|effect| match effect {
                Effect::RingStarted(info) => Some(info),
                _ => None,
            })
            .collect()
    }

    fn missed(effects: &[Effect]) -> Vec<&RingInfo> {
        effects
            .iter()
            .filter_map(|effect| match effect {
                Effect::Missed(info) => Some(info),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn fresh_engine_has_documented_defaults() {
        let (engine, effects) = Engine::load(None, NOW, &zone());
        assert!(effects.is_empty());
        assert_eq!(engine.timer().duration_ms(), DEFAULT_TIMER_MS);
        assert_eq!(engine.timer().status(), TimerStatus::Idle);
        assert!(engine.alarms().is_empty());
        assert!(engine.rings().is_empty());
        assert_eq!(engine.last_checked_ms(), NOW.wall_ms);
        assert_eq!(engine.next_deadline_ms(NOW.wall_ms, &zone()), None);
    }

    #[test]
    fn invalid_storage_falls_back_to_defaults() {
        for raw in ["not json", "{}", "{\"schema\":99}", "null"] {
            let (engine, effects) = Engine::load(Some(raw), NOW, &zone());
            assert!(engine.alarms().is_empty());
            assert_eq!(engine.timer().status(), TimerStatus::Idle);
            assert!(ring_starts(&effects).is_empty());
            assert!(missed(&effects).is_empty());
        }
    }

    #[test]
    fn adding_rejects_invalid_drafts_without_changing_state() {
        let (mut engine, _) = Engine::load(None, NOW, &zone());
        let bad = engine.dispatch(
            Command::SaveAlarm(AlarmDraft {
                id: None,
                hour: 24,
                minute: 0,
                label: String::new(),
                repeat: AlarmRepeat::Once,
                enabled: true,
            }),
            NOW,
            &zone(),
        );
        assert_eq!(
            bad.error,
            Some(CoreError::InvalidAlarm(AlarmError::TimeOutOfRange))
        );
        assert!(engine.alarms().is_empty());
        let no_days = engine.dispatch(
            Command::SaveAlarm(AlarmDraft {
                id: None,
                hour: 7,
                minute: 0,
                label: String::new(),
                repeat: AlarmRepeat::Days(BTreeSet::new()),
                enabled: true,
            }),
            NOW,
            &zone(),
        );
        assert_eq!(
            no_days.error,
            Some(CoreError::InvalidAlarm(AlarmError::EmptyRepeat))
        );
        assert!(engine.alarms().is_empty());
    }

    #[test]
    fn editing_and_deleting_alarms_persist() {
        let (mut engine, _) = Engine::load(None, NOW, &zone());
        let created = engine.dispatch(
            Command::SaveAlarm(AlarmDraft {
                id: None,
                hour: 7,
                minute: 0,
                label: "  ".to_owned(),
                repeat: AlarmRepeat::Once,
                enabled: true,
            }),
            NOW,
            &zone(),
        );
        assert!(persisted(&created.effects).is_some());
        let id = engine.alarms()[0].id;
        let edited = engine.dispatch(
            Command::SaveAlarm(AlarmDraft {
                id: Some(id),
                hour: 8,
                minute: 30,
                label: "  Работа  ".to_owned(),
                repeat: AlarmRepeat::Once,
                enabled: true,
            }),
            NOW,
            &zone(),
        );
        assert!(edited.error.is_none());
        assert_eq!(engine.alarms()[0].label, "Работа");
        assert_eq!(engine.alarms()[0].time_text(), "08:30");
        let deleted = engine.dispatch(Command::DeleteAlarm(id), NOW, &zone());
        assert!(deleted.error.is_none());
        assert!(engine.alarms().is_empty());
        let missing = engine.dispatch(Command::DeleteAlarm(999), NOW, &zone());
        assert_eq!(missing.error, Some(CoreError::AlarmNotFound));
    }

    #[test]
    fn one_shot_alarm_rings_at_time_and_disables_itself() {
        // 2026-12-21 07:00:00 UTC (Monday).
        let at = Now::new(
            crate::time::CivilDateTime::new(2026, 12, 21, 7, 0, 0, 0)
                .expect("valid")
                .as_utc_ms(),
            1,
        );
        let (mut engine, _) = Engine::load(None, at, &zone());
        engine.dispatch(
            Command::SaveAlarm(AlarmDraft {
                id: None,
                hour: 7,
                minute: 0,
                label: "Будильник".to_owned(),
                repeat: AlarmRepeat::Once,
                enabled: true,
            }),
            at,
            &zone(),
        );
        // 07:00 was already consumed at creation; the alarm targets tomorrow.
        let next = engine
            .upcoming_alarm(at.wall_ms, &zone())
            .expect("upcoming");
        assert_eq!(next.1, at.wall_ms + 24 * 3_600_000);
        let before_due = engine.tick(next.1 - 1, &zone());
        assert!(ring_starts(&before_due).is_empty());
        assert!(engine.next_ring().is_none());
        let due = engine.tick(next.1, &zone());
        assert_eq!(ring_starts(&due).len(), 1);
        let ring = engine.next_ring().expect("ringing");
        assert_eq!(ring.scheduled_for_ms, next.1);
        assert_eq!(ring.label, "Будильник");
        assert!(!engine.alarms()[0].enabled);
        // Repeated ticking does not ring twice.
        assert!(ring_starts(&engine.tick(next.1 + 1_000, &zone())).is_empty());
        assert_eq!(engine.rings().len(), 1);
    }

    #[test]
    fn weekly_alarm_keeps_ringing_next_week() {
        let base = crate::time::CivilDateTime::new(2026, 12, 21, 6, 0, 0, 0)
            .expect("valid")
            .as_utc_ms();
        let (mut engine, _) = Engine::load(None, Now::new(base, 0), &zone());
        let repeat = AlarmRepeat::Days([crate::time::Weekday::Mon].into_iter().collect());
        engine.dispatch(
            Command::SaveAlarm(AlarmDraft {
                id: None,
                hour: 7,
                minute: 0,
                label: String::new(),
                repeat,
                enabled: true,
            }),
            Now::new(base, 0),
            &zone(),
        );
        let due_at = base + 3_600_000;
        let due = engine.tick(due_at, &zone());
        assert_eq!(ring_starts(&due).len(), 1);
        assert!(engine.alarms()[0].enabled);
        let next = engine.upcoming_alarm(due_at, &zone()).expect("next week");
        assert_eq!(next.1, due_at + 7 * 86_400_000);
        let outcome = engine.dispatch(Command::DismissRing, Now::new(due_at + 5_000, 0), &zone());
        assert!(ring_starts(&outcome.effects).is_empty());
        assert!(engine.next_ring().is_none());
    }

    #[test]
    fn alarm_is_not_ringing_before_its_time() {
        let base = crate::time::CivilDateTime::new(2026, 12, 21, 6, 0, 0, 0)
            .expect("valid")
            .as_utc_ms();
        let (mut engine, _) = Engine::load(None, Now::new(base, 0), &zone());
        engine.dispatch(
            Command::SaveAlarm(AlarmDraft {
                id: None,
                hour: 7,
                minute: 0,
                label: String::new(),
                repeat: AlarmRepeat::Once,
                enabled: true,
            }),
            Now::new(base, 0),
            &zone(),
        );
        let at = base + 3_600_000;
        let heartbeat = engine.tick(at - 30_000, &zone());
        assert!(persisted(&heartbeat).is_some());
        assert!(ring_starts(&heartbeat).is_empty());
        assert!(engine.next_ring().is_none());
    }

    #[test]
    fn due_alarms_are_queued_behind_the_current_ring() {
        let base = crate::time::CivilDateTime::new(2026, 12, 21, 6, 59, 50, 0)
            .expect("valid")
            .as_utc_ms();
        let (mut engine, _) = Engine::load(None, Now::new(base, 0), &zone());
        for label in ["Первый", "Второй"] {
            engine.dispatch(
                Command::SaveAlarm(AlarmDraft {
                    id: None,
                    hour: 7,
                    minute: 0,
                    label: label.to_owned(),
                    repeat: AlarmRepeat::Once,
                    enabled: true,
                }),
                Now::new(base, 0),
                &zone(),
            );
        }
        let due_at = base + 10_000;
        let due = engine.tick(due_at, &zone());
        assert_eq!(ring_starts(&due).len(), 1);
        assert_eq!(engine.rings().len(), 2);
        assert_eq!(engine.next_ring().expect("front").label, "Первый");

        let next = engine.dispatch(Command::DismissRing, Now::new(due_at + 1_000, 0), &zone());
        assert_eq!(ring_starts(&next.effects).len(), 1);
        assert_eq!(ring_starts(&next.effects)[0].label, "Второй");
        let done = engine.dispatch(Command::DismissRing, Now::new(due_at + 2_000, 0), &zone());
        assert!(ring_starts(&done.effects).is_empty());
        assert!(engine.next_ring().is_none());
    }

    #[test]
    fn snooze_rings_five_minutes_later() {
        let base = crate::time::CivilDateTime::new(2026, 12, 21, 6, 59, 50, 0)
            .expect("valid")
            .as_utc_ms();
        let (mut engine, _) = Engine::load(None, Now::new(base, 0), &zone());
        engine.dispatch(
            Command::SaveAlarm(AlarmDraft {
                id: None,
                hour: 7,
                minute: 0,
                label: "Подъём".to_owned(),
                repeat: AlarmRepeat::Once,
                enabled: true,
            }),
            Now::new(base, 0),
            &zone(),
        );
        let due_at = base + 10_000;
        engine.tick(due_at, &zone());
        let snoozed = engine.dispatch(Command::SnoozeRing, Now::new(due_at + 15_000, 0), &zone());
        assert!(snoozed.error.is_none());
        assert!(engine.next_ring().is_none());
        assert!(ring_starts(&snoozed.effects).is_empty());
        let snooze_until = due_at + 15_000 + SNOOZE_MS;
        assert_eq!(
            engine.next_deadline_ms(due_at + 15_000, &zone()),
            Some(snooze_until.min(due_at + 15_000 + HEARTBEAT_MS))
        );
        assert!(ring_starts(&engine.tick(snooze_until - 1, &zone())).is_empty());
        let due = engine.tick(snooze_until, &zone());
        assert_eq!(ring_starts(&due).len(), 1);
        assert_eq!(ring_starts(&due)[0].label, "Подъём");
        assert_eq!(
            engine.next_ring().expect("ring").scheduled_for_ms,
            snooze_until
        );
        // Snoozing again from the snooze ring is allowed and does not duplicate alarms.
        let again = engine.dispatch(
            Command::SnoozeRing,
            Now::new(snooze_until + 1_000, 0),
            &zone(),
        );
        assert!(again.error.is_none());
        assert!(
            engine
                .tick(snooze_until + SNOOZE_MS + 1_000, &zone())
                .iter()
                .any(|e| matches!(e, Effect::RingStarted(_)))
        );
    }

    #[test]
    fn timer_ring_cannot_be_snoozed() {
        let (mut engine, _) = Engine::load(None, NOW, &zone());
        engine.dispatch(Command::TimerSetDuration(1_000), NOW, &zone());
        engine.dispatch(Command::TimerStart, NOW, &zone());
        let due = engine.tick(NOW.wall_ms + 1_000, &zone());
        assert_eq!(ring_starts(&due)[0].kind, RingKind::Timer);
        let outcome = engine.dispatch(
            Command::SnoozeRing,
            Now::new(NOW.wall_ms + 2_000, 100),
            &zone(),
        );
        assert_eq!(outcome.error, Some(CoreError::SnoozeUnavailable));
        assert!(engine.next_ring().is_some());
    }

    #[test]
    fn late_alarm_is_missed_instead_of_ringing_late() {
        let base = crate::time::CivilDateTime::new(2026, 12, 21, 6, 0, 0, 0)
            .expect("valid")
            .as_utc_ms();
        let (mut engine, _) = Engine::load(None, Now::new(base, 0), &zone());
        engine.dispatch(
            Command::SaveAlarm(AlarmDraft {
                id: None,
                hour: 7,
                minute: 0,
                label: "Зарядка".to_owned(),
                repeat: AlarmRepeat::Once,
                enabled: true,
            }),
            Now::new(base, 0),
            &zone(),
        );
        // The page wakes up at 07:05 after being closed.
        let at = base + 65 * 60_000;
        let effects = engine.tick(at, &zone());
        assert!(ring_starts(&effects).is_empty());
        let notices = missed(&effects);
        assert_eq!(notices.len(), 1);
        assert_eq!(notices[0].label, "Зарядка");
        assert_eq!(notices[0].scheduled_for_ms, base + 3_600_000);
        assert_eq!(engine.missed().len(), 1);
        assert!(!engine.alarms()[0].enabled);
        assert!(missed(&engine.tick(at + 1_000, &zone())).is_empty());
        let cleared = engine.dispatch(Command::ClearMissed, Now::new(at + 2_000, 0), &zone());
        assert!(cleared.error.is_none());
        assert!(engine.missed().is_empty());
    }

    #[test]
    fn alarm_due_within_grace_rings_after_reload() {
        let base = crate::time::CivilDateTime::new(2026, 12, 21, 6, 59, 50, 0)
            .expect("valid")
            .as_utc_ms();
        let (mut engine, _) = Engine::load(None, Now::new(base, 0), &zone());
        engine.dispatch(
            Command::SaveAlarm(AlarmDraft {
                id: None,
                hour: 7,
                minute: 0,
                label: "Подъём".to_owned(),
                repeat: AlarmRepeat::Once,
                enabled: true,
            }),
            Now::new(base, 0),
            &zone(),
        );
        // The page closes at 06:59:55 and opens again at 07:01:00.
        let saved = engine.tick(base + 5_000, &zone());
        let json = persisted(&saved).expect("persisted").to_owned();

        let reload = Now::new(base + 70_000, 0);
        let (mut reopened, effects) = Engine::load(Some(&json), reload, &zone());
        let started = ring_starts(&effects);
        assert_eq!(started.len(), 1);
        assert_eq!(started[0].label, "Подъём");
        assert!(!reopened.alarms()[0].enabled);
        let after = reopened.dispatch(Command::DismissRing, Now::new(base + 71_000, 0), &zone());
        assert!(after.error.is_none());
        assert!(reopened.next_ring().is_none());
        // Reloading again during the same minute must not ring again.
        let again = persisted(&after.effects).expect("persisted").to_owned();
        let (_, effects) = Engine::load(Some(&again), Now::new(base + 72_000, 0), &zone());
        assert!(ring_starts(&effects).is_empty());
    }

    #[test]
    fn alarm_missed_while_closed_is_reported_on_reload_without_ringing() {
        let base = crate::time::CivilDateTime::new(2026, 12, 21, 6, 0, 0, 0)
            .expect("valid")
            .as_utc_ms();
        let (mut engine, _) = Engine::load(None, Now::new(base, 0), &zone());
        engine.dispatch(
            Command::SaveAlarm(AlarmDraft {
                id: None,
                hour: 7,
                minute: 0,
                label: "Зарядка".to_owned(),
                repeat: AlarmRepeat::Once,
                enabled: true,
            }),
            Now::new(base, 0),
            &zone(),
        );
        let saved = engine.tick(base + 10_000, &zone());
        let json = persisted(&saved).expect("persisted").to_owned();
        let (reopened, effects) = Engine::load(Some(&json), Now::new(base + 7_200_000, 0), &zone());
        assert!(ring_starts(&effects).is_empty());
        assert_eq!(missed(&effects).len(), 1);
        assert_eq!(missed(&effects)[0].label, "Зарядка");
        assert!(!reopened.alarms()[0].enabled);
    }

    #[test]
    fn overdue_timer_after_reload_does_not_ring() {
        let (mut engine, _) = Engine::load(None, NOW, &zone());
        engine.dispatch(Command::TimerSetDuration(5_000), NOW, &zone());
        engine.dispatch(Command::TimerStart, NOW, &zone());
        let saved = engine.tick(NOW.wall_ms + 1_000, &zone());
        let json = persisted(&saved).expect("persisted").to_owned();

        let (reopened, effects) =
            Engine::load(Some(&json), Now::new(NOW.wall_ms + 60_000, 0), &zone());
        assert!(ring_starts(&effects).is_empty());
        assert_eq!(missed(&effects).len(), 1);
        assert_eq!(missed(&effects)[0].kind, RingKind::Timer);
        assert_eq!(reopened.timer().status(), TimerStatus::Finished);
        assert_eq!(reopened.timer().remaining_at(NOW.wall_ms + 60_000), 0);
    }

    #[test]
    fn running_timer_restores_after_reload() {
        let (mut engine, _) = Engine::load(None, NOW, &zone());
        engine.dispatch(Command::TimerSetDuration(10_000), NOW, &zone());
        engine.dispatch(Command::TimerStart, NOW, &zone());
        let json = engine.persisted_json().expect("json");
        let (reopened, effects) =
            Engine::load(Some(&json), Now::new(NOW.wall_ms + 4_000, 0), &zone());
        assert!(ring_starts(&effects).is_empty());
        assert_eq!(reopened.timer().status(), TimerStatus::Running);
        assert_eq!(reopened.timer().remaining_at(NOW.wall_ms + 4_000), 6_000);
    }

    #[test]
    fn timer_lifecycle_and_persistence() {
        let (mut engine, _) = Engine::load(None, NOW, &zone());
        let changed = engine.dispatch(Command::TimerSetDuration(10_000), NOW, &zone());
        assert!(persisted(&changed.effects).is_some());
        engine.dispatch(Command::TimerStart, NOW, &zone());
        assert_eq!(
            engine.next_deadline_ms(NOW.wall_ms, &zone()),
            Some(NOW.wall_ms + 10_000)
        );
        let paused = engine.dispatch(
            Command::TimerPause,
            Now::new(NOW.wall_ms + 4_000, 0),
            &zone(),
        );
        assert!(persisted(&paused.effects).is_some());
        assert_eq!(engine.timer().status(), TimerStatus::Paused);
        assert_eq!(engine.next_deadline_ms(NOW.wall_ms + 4_000, &zone()), None);
        engine.dispatch(
            Command::TimerStart,
            Now::new(NOW.wall_ms + 10_000, 0),
            &zone(),
        );
        let due = engine.tick(NOW.wall_ms + 16_000, &zone());
        assert_eq!(ring_starts(&due).len(), 1);
        assert_eq!(ring_starts(&due)[0].kind, RingKind::Timer);
        assert_eq!(engine.timer().status(), TimerStatus::Finished);
        let reset = engine.dispatch(
            Command::TimerReset,
            Now::new(NOW.wall_ms + 17_000, 0),
            &zone(),
        );
        assert!(persisted(&reset.effects).is_some());
        assert_eq!(engine.timer().status(), TimerStatus::Idle);
        assert_eq!(engine.timer().duration_ms(), 10_000);
    }

    #[test]
    fn stopwatch_laps_use_monotonic_time() {
        let (mut engine, _) = Engine::load(None, NOW, &zone());
        let start = engine.dispatch(
            Command::StopwatchStart,
            Now::new(NOW.wall_ms, 1_000),
            &zone(),
        );
        assert!(persisted(&start.effects).is_none());
        engine.dispatch(
            Command::StopwatchLap,
            Now::new(NOW.wall_ms + 500_000, 2_500),
            &zone(),
        );
        engine.dispatch(
            Command::StopwatchLap,
            Now::new(NOW.wall_ms + 900_000, 4_000),
            &zone(),
        );
        assert_eq!(engine.stopwatch().elapsed_ms(4_000), 3_000);
        assert_eq!(engine.stopwatch().laps().len(), 2);
        engine.dispatch(
            Command::StopwatchStop,
            Now::new(NOW.wall_ms + 900_000, 5_000),
            &zone(),
        );
        engine.dispatch(
            Command::StopwatchStart,
            Now::new(NOW.wall_ms + 900_000, 10_000),
            &zone(),
        );
        assert_eq!(engine.stopwatch().elapsed_ms(11_000), 5_000);
        engine.dispatch(
            Command::StopwatchReset,
            Now::new(NOW.wall_ms + 900_000, 11_000),
            &zone(),
        );
        assert_eq!(engine.stopwatch().elapsed_ms(99_000), 0);
        assert!(engine.stopwatch().laps().is_empty());
    }

    #[test]
    fn window_closed_dismisses_the_current_ring() {
        let (mut engine, _) = Engine::load(None, NOW, &zone());
        engine.dispatch(Command::TimerSetDuration(1_000), NOW, &zone());
        engine.dispatch(Command::TimerStart, NOW, &zone());
        engine.tick(NOW.wall_ms + 1_000, &zone());
        assert!(engine.next_ring().is_some());
        let closed = engine.dispatch(
            Command::WindowClosed,
            Now::new(NOW.wall_ms + 2_000, 0),
            &zone(),
        );
        assert!(closed.error.is_none());
        assert!(engine.next_ring().is_none());
    }

    #[test]
    fn deleting_or_disabling_clears_snoozes_and_queued_rings() {
        let base = crate::time::CivilDateTime::new(2026, 12, 21, 6, 59, 50, 0)
            .expect("valid")
            .as_utc_ms();
        let (mut engine, _) = Engine::load(None, Now::new(base, 0), &zone());
        for label in ["A", "B"] {
            engine.dispatch(
                Command::SaveAlarm(AlarmDraft {
                    id: None,
                    hour: 7,
                    minute: 0,
                    label: label.to_owned(),
                    repeat: AlarmRepeat::Once,
                    enabled: true,
                }),
                Now::new(base, 0),
                &zone(),
            );
        }
        engine.tick(base + 10_000, &zone());
        let alarm_b = engine.alarms()[1].id;
        // Delete the queued (non-front) alarm.
        let deleted = engine.dispatch(
            Command::DeleteAlarm(alarm_b),
            Now::new(base + 11_000, 0),
            &zone(),
        );
        assert!(ring_starts(&deleted.effects).is_empty());
        assert_eq!(engine.rings().len(), 1);
        // Snooze A, then disable it: the snooze must disappear too.
        engine.dispatch(Command::SnoozeRing, Now::new(base + 12_000, 0), &zone());
        let snoozed_deadline = engine.next_deadline_ms(base + 12_000, &zone());
        assert!(snoozed_deadline.is_some());
        let alarm_a = engine.alarms()[0].id;
        engine.dispatch(
            Command::SetAlarmEnabled {
                id: alarm_a,
                enabled: false,
            },
            Now::new(base + 13_000, 0),
            &zone(),
        );
        assert_eq!(engine.next_deadline_ms(base + 13_000, &zone()), None);
        let ring = engine.tick(base + 12_000 + SNOOZE_MS + 10_000, &zone());
        assert!(ring_starts(&ring).is_empty());
    }

    #[test]
    fn deleting_front_ring_starts_the_next_one() {
        let base = crate::time::CivilDateTime::new(2026, 12, 21, 6, 59, 50, 0)
            .expect("valid")
            .as_utc_ms();
        let (mut engine, _) = Engine::load(None, Now::new(base, 0), &zone());
        for label in ["A", "B"] {
            engine.dispatch(
                Command::SaveAlarm(AlarmDraft {
                    id: None,
                    hour: 7,
                    minute: 0,
                    label: label.to_owned(),
                    repeat: AlarmRepeat::Once,
                    enabled: true,
                }),
                Now::new(base, 0),
                &zone(),
            );
        }
        engine.tick(base + 10_000, &zone());
        let alarm_a = engine.alarms()[0].id;
        let deleted = engine.dispatch(
            Command::DeleteAlarm(alarm_a),
            Now::new(base + 11_000, 0),
            &zone(),
        );
        let started = ring_starts(&deleted.effects);
        assert_eq!(started.len(), 1);
        assert_eq!(started[0].label, "B");
        assert_eq!(engine.rings().len(), 1);
    }

    #[test]
    fn clock_moving_backwards_does_not_duplicate_alarms() {
        let base = crate::time::CivilDateTime::new(2026, 12, 21, 6, 59, 50, 0)
            .expect("valid")
            .as_utc_ms();
        let (mut engine, _) = Engine::load(None, Now::new(base, 0), &zone());
        engine.dispatch(
            Command::SaveAlarm(AlarmDraft {
                id: None,
                hour: 7,
                minute: 0,
                label: "A".to_owned(),
                repeat: AlarmRepeat::Once,
                enabled: true,
            }),
            Now::new(base, 0),
            &zone(),
        );
        engine.tick(base + 10_000, &zone());
        engine.dispatch(Command::DismissRing, Now::new(base + 11_000, 0), &zone());
        let effects = engine.tick(base - 60_000, &zone());
        assert!(ring_starts(&effects).is_empty());
        assert_eq!(engine.last_checked_ms(), base - 60_000);
        // Moving forward again to the original instant must not re-ring a finished alarm.
        assert!(ring_starts(&engine.tick(base + 10_000, &zone())).is_empty());
    }

    #[test]
    fn persisted_schema_can_be_loaded_after_round_trip() {
        let (mut engine, _) = Engine::load(None, NOW, &zone());
        engine.dispatch(Command::TimerSetDuration(42_000), NOW, &zone());
        engine.dispatch(
            Command::SaveAlarm(AlarmDraft {
                id: None,
                hour: 6,
                minute: 15,
                label: "Работа".to_owned(),
                repeat: AlarmRepeat::Days(
                    [crate::time::Weekday::Mon, crate::time::Weekday::Fri]
                        .into_iter()
                        .collect(),
                ),
                enabled: true,
            }),
            NOW,
            &zone(),
        );
        let json = engine.persisted_json().expect("json");
        let (loaded, effects) = Engine::load(Some(&json), NOW, &zone());
        assert!(ring_starts(&effects).is_empty());
        assert_eq!(loaded.timer().duration_ms(), 42_000);
        assert_eq!(loaded.alarms().len(), 1);
        assert_eq!(loaded.alarms()[0].label, "Работа");
        assert_eq!(loaded.alarms()[0].time_text(), "06:15");
    }
}
