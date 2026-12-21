//! Browser runtime around the pure clock engine: WASM timers, localStorage,
//! Web Audio ringtone, reactive revision signals and the shell wake-up event.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use leptos::prelude::{Get, GetUntracked, RwSignal, Set, Update};
use rustonos_clock_core::{
    Alarm, CivilDateTime, Command, Effect, Engine, Lap, LocalZone, Now, RingInfo, RingKind,
    Stopwatch, Timer, utc_from_epoch_ms,
};
use serde::{Deserialize, Serialize};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    AudioContext, AudioContextState, CustomEvent, GainNode, HtmlElement, OscillatorNode,
    OscillatorType, Storage, Window,
};

use crate::i18n::Locale;
use crate::timezone::{ClockZone, format_utc_offset};

pub const STORAGE_KEY: &str = "rustonos.clock.v1";
/// Time zone preference, kept separately from engine state so changing it
/// never touches alarms or the running timer.
pub const SETTINGS_KEY: &str = "rustonos.clock.settings.v1";
const SETTINGS_SCHEMA: u32 = 1;
/// The shell listens for this event and opens/focuses the Clock window.
pub const ATTENTION_EVENT: &str = "rustonos:clock-attention";

thread_local! {
    static RUNTIME: RefCell<Option<Rc<Runtime>>> = const { RefCell::new(None) };
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredSettings {
    schema: u32,
    #[serde(default)]
    zone: Option<String>,
}

/// Parses persisted Clock settings and returns a canonical IANA zone id, or
/// `None` for system time / missing / corrupt / unknown-zone settings.
fn parse_zone_setting(raw: &str) -> Option<String> {
    let settings: StoredSettings = serde_json::from_str(raw).ok()?;
    if settings.schema != SETTINGS_SCHEMA {
        return None;
    }
    let stored = settings.zone?;
    let zone = ClockZone::from_zone_id(Some(&stored));
    zone.zone_id().map(str::to_owned)
}

fn read_timezone_setting() -> Option<String> {
    let raw = storage()?.get_item(SETTINGS_KEY).ok().flatten()?;
    parse_zone_setting(&raw)
}

fn write_timezone_setting(zone_id: Option<&str>) {
    let settings = StoredSettings {
        schema: SETTINGS_SCHEMA,
        zone: zone_id.map(str::to_owned),
    };
    if let Ok(json) = serde_json::to_string(&settings) {
        if let Some(storage) = storage() {
            let _ = storage.set_item(SETTINGS_KEY, &json);
        }
    }
}

fn finite_to_i64(value: f64) -> Option<i64> {
    if !value.is_finite() {
        return None;
    }
    // Epoch milliseconds stay far inside i64 and JS safe-integer bounds for
    // any realistic date; clamp anyway instead of relying on wrapping casts.
    let truncated = value.trunc();
    if truncated >= 9_007_199_254_740_991.0 {
        return Some(9_007_199_254_740_991);
    }
    if truncated <= -9_007_199_254_740_991.0 {
        return Some(-9_007_199_254_740_991);
    }
    Some(truncated as i64)
}

fn window() -> Option<Window> {
    web_sys::window()
}

fn monotonic_ms() -> u64 {
    let value = window()
        .and_then(|win| win.performance())
        .map_or(0.0, |performance| performance.now());
    if value.is_finite() && value > 0.0 {
        value.trunc().min(u64::MAX as f64) as u64
    } else {
        0
    }
}

/// Current wall time and monotonic time in one value.
#[must_use]
pub fn current_now() -> Now {
    Now::new(
        finite_to_i64(js_sys::Date::now()).unwrap_or(0),
        monotonic_ms(),
    )
}

/// Current monotonic time for the stopwatch display.
#[must_use]
pub fn current_mono_ms() -> u64 {
    monotonic_ms()
}

fn storage() -> Option<Storage> {
    window()?.local_storage().ok().flatten()
}

fn read_storage() -> Option<String> {
    storage()?.get_item(STORAGE_KEY).ok().flatten()
}

fn write_storage(json: &str) {
    if let Some(storage) = storage() {
        // Quota or privacy-mode errors must not break the running clock; the
        // engine keeps working in memory and simply will not restore later.
        let _ = storage.set_item(STORAGE_KEY, json);
    }
}

fn notify_attention() {
    if let Some(win) = window() {
        if let Ok(event) = CustomEvent::new(ATTENTION_EVENT) {
            let _ = win.dispatch_event(&event);
        }
    }
}

/// A copyable handle that can be passed into reactive UI components.
#[derive(Clone, Copy)]
pub struct RuntimeHandle {
    pub revision: RwSignal<u64>,
    pub locale: RwSignal<Locale>,
    pub sound_ready: RwSignal<bool>,
}

impl RuntimeHandle {
    pub fn bump(self) {
        self.revision
            .update(|revision| *revision = revision.wrapping_add(1));
    }

    /// Snapshot subscribed to the runtime revision. Cheap enough to call from
    /// fine-grained reactive closures.
    #[must_use]
    pub fn snapshot(self) -> UiSnapshot {
        let _ = self.revision.get();
        with_runtime(|runtime| runtime.snapshot()).unwrap_or_else(UiSnapshot::empty)
    }

    /// Dispatches a user command and unlocks audio inside the click/keypress
    /// gesture so a later alarm is allowed to play sound.
    pub fn send(self, command: Command) {
        with_runtime_rc(|runtime| runtime.dispatch(command, true));
    }

    /// Called by the "enable sound" button on a ring overlay. Must run inside
    /// a real user gesture or the browser will keep the context suspended.
    pub fn unlock_audio(self) {
        with_runtime_rc(|runtime| runtime.unlock_audio());
    }

    /// Locale currently selected in the shell.
    #[must_use]
    pub fn active_locale(self) -> Locale {
        self.locale.get()
    }

    /// Selected manual IANA zone, or `None` when following the system zone.
    /// Subscribes to runtime changes, so settings UI updates immediately.
    #[must_use]
    pub fn selected_zone_id(self) -> Option<&'static str> {
        let _ = self.revision.get();
        with_runtime(|runtime| runtime.current_zone().zone_id()).flatten()
    }

    /// Wall-clock parts in the active time zone. Not reactive by itself:
    /// callers pair it with their own tick signal (clock frames, dialogs).
    #[must_use]
    pub fn local(self, epoch_ms: i64) -> CivilDateTime {
        with_runtime(|runtime| runtime.current_zone().local(epoch_ms))
            .unwrap_or_else(|| utc_from_epoch_ms(epoch_ms))
    }

    /// Next alarm occurrence in the active time zone.
    #[must_use]
    pub fn next_occurrence(self, alarm: &Alarm, after_wall_ms: i64) -> Option<i64> {
        let zone = with_runtime(|runtime| runtime.current_zone())?;
        alarm.next_occurrence(after_wall_ms, &zone)
    }

    /// `UTC+03:00`-style offset of the active zone at the given instant.
    #[must_use]
    pub fn offset_label(self, epoch_ms: i64) -> String {
        let zone = with_runtime(|runtime| runtime.current_zone()).unwrap_or(ClockZone::System);
        format_utc_offset(&zone, epoch_ms)
    }

    /// Switches to a manual IANA zone (`Some("Europe/Berlin")`) or system
    /// time (`None`). Persists the choice and reschedules alarms immediately.
    pub fn set_timezone(self, zone_id: Option<String>) {
        with_runtime_rc(|runtime| runtime.set_timezone(zone_id));
    }
}

/// Everything the view needs from the engine, cloned per revision.
#[derive(Clone, Debug, PartialEq)]
pub struct UiSnapshot {
    pub alarms: Vec<Alarm>,
    pub timer: Timer,
    pub stopwatch: Stopwatch,
    pub laps: Vec<Lap>,
    pub rings: Vec<RingInfo>,
    pub missed: Vec<RingInfo>,
}

impl UiSnapshot {
    #[must_use]
    pub fn empty() -> Self {
        Self {
            alarms: Vec::new(),
            timer: Timer::default(),
            stopwatch: Stopwatch::default(),
            laps: Vec::new(),
            rings: Vec::new(),
            missed: Vec::new(),
        }
    }
}

#[derive(Default)]
struct AudioState {
    context: Option<AudioContext>,
    interval_handle: Option<i32>,
    interval_closure: Option<Closure<dyn FnMut()>>,
    /// What the engine currently wants to hear (the front ring).
    kind: Option<RingKind>,
}

pub struct Runtime {
    handle: RuntimeHandle,
    engine: RefCell<Engine>,
    zone: RefCell<ClockZone>,
    timeout_handle: Cell<Option<i32>>,
    timeout_closure: RefCell<Option<Closure<dyn FnMut()>>>,
    audio: RefCell<AudioState>,
}

impl RuntimeHandle {
    fn from_signals(
        revision: RwSignal<u64>,
        locale: RwSignal<Locale>,
        sound_ready: RwSignal<bool>,
    ) -> Self {
        Self {
            revision,
            locale,
            sound_ready,
        }
    }
}

type SignalTriple = (RwSignal<u64>, RwSignal<Locale>, RwSignal<bool>);
type SignalSlot = Rc<RefCell<Option<SignalTriple>>>;

fn init_signals(locale: Locale) -> Option<SignalTriple> {
    let document = window()?.document()?;
    let host = document
        .create_element("div")
        .ok()?
        .dyn_into::<HtmlElement>()
        .ok()?;
    let slot: SignalSlot = Rc::new(RefCell::new(None));
    let slot_for_view = Rc::clone(&slot);
    let handle = leptos::mount::mount_to(host, move || {
        let revision = RwSignal::new(0u64);
        let locale_signal = RwSignal::new(locale);
        let sound_ready = RwSignal::new(false);
        slot_for_view
            .borrow_mut()
            .replace((revision, locale_signal, sound_ready));
        leptos::prelude::view! { <span></span> }
    });
    // The runtime lives for the whole page, so its reactive owner must too.
    handle.forget();
    let signals = slot.borrow_mut().take()?;
    Some(signals)
}

fn build_runtime(locale: Locale) -> Option<Rc<Runtime>> {
    let (revision, locale_signal, sound_ready) = init_signals(locale)?;
    let handle = RuntimeHandle::from_signals(revision, locale_signal, sound_ready);
    let zone_id = read_timezone_setting();
    let zone = ClockZone::from_zone_id(zone_id.as_deref());
    let now = current_now();
    let raw = read_storage();
    let (engine, effects) = Engine::load(raw.as_deref(), now, &zone);

    let runtime = Rc::new(Runtime {
        handle,
        engine: RefCell::new(engine),
        zone: RefCell::new(zone),
        timeout_handle: Cell::new(None),
        timeout_closure: RefCell::new(None),
        audio: RefCell::new(AudioState::default()),
    });

    let weak = Rc::downgrade(&runtime);
    let timeout_closure = Closure::wrap(Box::new(move || {
        if let Some(runtime) = weak.upgrade() {
            runtime.on_timeout();
        }
    }) as Box<dyn FnMut()>);
    runtime.timeout_closure.replace(Some(timeout_closure));

    runtime.apply_effects(effects);
    runtime.handle.bump();
    runtime.sync_audio();
    runtime.arm();
    Some(runtime)
}

/// Starts the engine once. Safe to call repeatedly (e.g. from React effects).
pub fn ensure_runtime(locale: Locale) -> bool {
    if let Some(runtime) = with_runtime_rc(Rc::clone) {
        if runtime.handle.locale.get_untracked() != locale {
            runtime.handle.locale.set(locale);
        }
        return true;
    }
    let Some(runtime) = build_runtime(locale) else {
        return false;
    };
    RUNTIME.with(|slot| {
        slot.borrow_mut().replace(Rc::clone(&runtime));
    });
    true
}

pub fn set_runtime_locale(locale: Locale) {
    with_runtime(|runtime| {
        runtime.handle.locale.set(locale);
    });
}

/// Applies a time zone coming from RustonOS Settings. Persists it even if the
/// runtime has not been started yet, and reschedules alarms when it is running.
pub fn apply_timezone(zone_id: Option<String>) {
    let canonical = ClockZone::from_zone_id(zone_id.as_deref())
        .zone_id()
        .map(str::to_owned);
    let applied = with_runtime_rc(|runtime| {
        if runtime.current_zone().zone_id() == canonical.as_deref() {
            return false;
        }
        runtime.set_timezone(canonical.clone());
        true
    });
    if applied.is_none() {
        write_timezone_setting(canonical.as_deref());
    }
}

/// Returns a snapshot of the runtime handle, if the runtime has been started.
#[must_use]
pub fn runtime_handle() -> Option<RuntimeHandle> {
    with_runtime(|runtime| runtime.handle)
}

/// Stops the UI after the Clock window has really closed (the adapter debounces
/// this call so React StrictMode's development remount does not dismiss rings).
pub fn window_closed() {
    with_runtime_rc(|runtime| runtime.on_window_closed());
}

fn with_runtime<T>(f: impl FnOnce(&Runtime) -> T) -> Option<T> {
    RUNTIME.with(|slot| {
        let runtime = slot.borrow().as_ref().map(Rc::clone)?;
        Some(f(&runtime))
    })
}

fn with_runtime_rc<T>(f: impl FnOnce(&Rc<Runtime>) -> T) -> Option<T> {
    RUNTIME.with(|slot| {
        let runtime = slot.borrow().as_ref().map(Rc::clone)?;
        Some(f(&runtime))
    })
}

impl Runtime {
    fn current_zone(&self) -> ClockZone {
        *self.zone.borrow()
    }

    /// Applies and persists a new zone, then immediately re-evaluates alarms
    /// and re-arms the scheduler in that zone.
    fn set_timezone(self: &Rc<Self>, zone_id: Option<String>) {
        let new_zone = ClockZone::from_zone_id(zone_id.as_deref());
        *self.zone.borrow_mut() = new_zone;
        write_timezone_setting(new_zone.zone_id());

        let now = current_now();
        let effects = self.engine.borrow_mut().tick(now.wall_ms, &new_zone);
        self.apply_effects(effects);
        self.handle.bump();
        self.sync_audio();
        self.arm();
    }

    fn snapshot(&self) -> UiSnapshot {
        let engine = self.engine.borrow();
        let stopwatch = engine.stopwatch().clone();
        let laps = stopwatch.laps().to_vec();
        UiSnapshot {
            alarms: engine.alarms().to_vec(),
            timer: engine.timer().clone(),
            stopwatch,
            laps,
            rings: engine.rings().iter().cloned().collect(),
            missed: engine.missed().to_vec(),
        }
    }

    fn persist(&self, json: &str) {
        write_storage(json);
    }

    fn apply_effects(&self, effects: Vec<Effect>) {
        for effect in effects {
            match effect {
                Effect::Persist(json) => self.persist(&json),
                Effect::RingStarted(_) | Effect::Missed(_) => notify_attention(),
            }
        }
    }

    fn dispatch(self: &Rc<Self>, command: Command, user_gesture: bool) {
        if user_gesture {
            self.ensure_audio_unlocked();
        }
        // Dismissing/closing should not pay the cost of creating an audio
        // context, but unlocking it is harmless if one already exists.
        let now = current_now();
        let zone = self.current_zone();
        let outcome = self.engine.borrow_mut().dispatch(command, now, &zone);
        self.apply_effects(outcome.effects);
        self.handle.bump();
        self.sync_audio();
        self.arm();
    }

    fn on_timeout(self: &Rc<Self>) {
        // The fired timeout is already removed from the queue.
        self.timeout_handle.set(None);
        let now = current_now();
        let zone = self.current_zone();
        let effects = self.engine.borrow_mut().tick(now.wall_ms, &zone);
        self.apply_effects(effects);
        self.handle.bump();
        self.sync_audio();
        self.arm();
    }

    fn on_window_closed(self: &Rc<Self>) {
        let now = current_now();
        let zone = self.current_zone();
        let outcome = self
            .engine
            .borrow_mut()
            .dispatch(Command::WindowClosed, now, &zone);
        self.apply_effects(outcome.effects);
        self.handle.bump();
        self.sync_audio();
        self.arm();
    }

    /// Re-arms the single one-shot timeout for the engine's next deadline.
    /// The same `Closure` is reused, so rescheduling never drops a closure
    /// while it is executing.
    fn arm(self: &Rc<Self>) {
        if let (Some(win), Some(handle)) = (window(), self.timeout_handle.get()) {
            win.clear_timeout_with_handle(handle);
            self.timeout_handle.set(None);
        }
        let now = current_now();
        let zone = self.current_zone();
        let next = self.engine.borrow().next_deadline_ms(now.wall_ms, &zone);
        let Some(at) = next else {
            return;
        };
        let Some(win) = window() else {
            return;
        };
        // Long timers wake at most once a minute (cheap, and notices clock
        // changes); when alarms exist the engine's own heartbeat is 30s.
        let delay = at
            .saturating_sub(now.wall_ms)
            .clamp(0, 60_000)
            .min(i64::from(i32::MAX)) as i32;
        let closure = self.timeout_closure.borrow();
        let Some(closure) = closure.as_ref() else {
            return;
        };
        let callback: &js_sys::Function = closure.as_ref().unchecked_ref();
        if let Ok(handle) =
            win.set_timeout_with_callback_and_timeout_and_arguments_0(callback, delay)
        {
            self.timeout_handle.set(Some(handle));
        }
    }

    fn ensure_audio(&self) {
        let mut audio = self.audio.borrow_mut();
        if audio.context.is_some() {
            return;
        }
        match AudioContext::new() {
            Ok(context) => audio.context = Some(context),
            Err(_) => self.handle.sound_ready.set(false),
        }
    }

    fn audio_is_running(&self) -> bool {
        self.audio
            .borrow()
            .context
            .as_ref()
            .is_some_and(|ctx| ctx.state() == AudioContextState::Running)
    }

    fn resume_audio(self: &Rc<Self>) {
        let Some(context) = self.audio.borrow().context.clone() else {
            self.handle.sound_ready.set(false);
            return;
        };
        let running_now = context.state() == AudioContextState::Running;
        match context.resume() {
            Ok(promise) => {
                let handle = self.handle;
                spawn_local(async move {
                    let _ = JsFuture::from(promise).await;
                    let running =
                        with_runtime(|runtime| runtime.audio_is_running()).unwrap_or(false);
                    handle.sound_ready.set(running);
                });
            }
            Err(_) => {
                self.handle.sound_ready.set(false);
            }
        }
        if running_now {
            self.handle.sound_ready.set(true);
        }
    }

    /// Creates/resumes audio from inside a user gesture.
    fn ensure_audio_unlocked(self: &Rc<Self>) {
        self.ensure_audio();
        self.resume_audio();
    }

    /// Sound button on the ring overlay: resume in-gesture and chime at once.
    fn unlock_audio(self: &Rc<Self>) {
        self.ensure_audio_unlocked();
        self.audio_pulse();
    }

    /// Keeps the ringtone interval in sync with the engine's front ring.
    fn sync_audio(self: &Rc<Self>) {
        let desired = self.engine.borrow().next_ring().map(|ring| ring.kind);
        let current = self.audio.borrow().kind;
        if desired == current {
            return;
        }
        self.stop_audio_interval();
        self.audio.borrow_mut().kind = desired;
        let Some(kind) = desired else {
            return;
        };
        self.ensure_audio();
        self.resume_audio();

        let weak = Rc::downgrade(self);
        let closure = Closure::wrap(Box::new(move || {
            if let Some(runtime) = weak.upgrade() {
                runtime.audio_pulse_for(kind);
            }
        }) as Box<dyn FnMut()>);
        if let Some(win) = window() {
            let callback: &js_sys::Function = closure.as_ref().unchecked_ref();
            if let Ok(handle) =
                win.set_interval_with_callback_and_timeout_and_arguments_0(callback, 1_150)
            {
                let mut audio = self.audio.borrow_mut();
                audio.interval_handle = Some(handle);
                audio.interval_closure = Some(closure);
            }
        }
        self.audio_pulse();
    }

    fn stop_audio_interval(&self) {
        let mut audio = self.audio.borrow_mut();
        if let (Some(win), Some(handle)) = (window(), audio.interval_handle.take()) {
            win.clear_interval_with_handle(handle);
        }
        // Dropping here is safe: only sync/stop calls reach this, never the
        // interval callback itself.
        audio.interval_closure = None;
    }

    fn audio_pulse(self: &Rc<Self>) {
        let Some(kind) = self.audio.borrow().kind else {
            return;
        };
        self.audio_pulse_for(kind);
    }

    fn audio_pulse_for(&self, kind: RingKind) {
        let audio = self.audio.borrow();
        let Some(context) = audio.context.as_ref() else {
            return;
        };
        if context.state() != AudioContextState::Running {
            return;
        }
        let _ = play_chime(context, kind);
    }
}

/// Schedules a short two/three-tone chime directly in Web Audio. No audio
/// assets are needed and no runaway oscillator keeps playing after the ring.
fn play_chime(context: &AudioContext, kind: RingKind) -> Result<(), JsValue> {
    let now = context.current_time();
    let (frequencies, wave): (&[f32], OscillatorType) = match kind {
        RingKind::Alarm => (&[880.0, 660.0, 880.0], OscillatorType::Triangle),
        RingKind::Timer => (&[660.0, 880.0, 990.0], OscillatorType::Sine),
    };
    let destination = context.destination();
    for (index, frequency) in frequencies.iter().enumerate() {
        let start = now + index as f64 * 0.19;
        let end = start + 0.17;
        let oscillator: OscillatorNode = context.create_oscillator()?;
        let gain: GainNode = context.create_gain()?;
        oscillator.set_type(wave);
        oscillator.frequency().set_value(*frequency);
        gain.gain().set_value(0.0001);
        let _ = gain
            .gain()
            .exponential_ramp_to_value_at_time(0.22, start + 0.02);
        let _ = gain.gain().exponential_ramp_to_value_at_time(0.0001, end);
        oscillator.connect_with_audio_node(&gain)?;
        gain.connect_with_audio_node(&destination)?;
        oscillator.start_with_when(start)?;
        oscillator.stop_with_when(end + 0.02)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_parser_accepts_canonical_and_iana_zones() {
        assert_eq!(
            parse_zone_setting(r#"{"schema":1,"zone":"Europe/Berlin"}"#),
            Some("Europe/Berlin".to_owned())
        );
        assert_eq!(
            parse_zone_setting(r#"{"schema":1,"zone":"Asia/Kathmandu"}"#),
            Some("Asia/Kathmandu".to_owned())
        );
        // Non-canonical ids are treated as corrupt settings -> system time.
        assert_eq!(
            parse_zone_setting(r#"{"schema":1,"zone":"europe/berlin"}"#),
            None
        );
    }

    #[test]
    fn settings_parser_treats_missing_and_invalid_as_system() {
        assert_eq!(parse_zone_setting(r#"{"schema":1,"zone":null}"#), None);
        assert_eq!(parse_zone_setting(r#"{"schema":1}"#), None);
        assert_eq!(
            parse_zone_setting(r#"{"schema":2,"zone":"Europe/Berlin"}"#),
            None
        );
        assert_eq!(
            parse_zone_setting(r#"{"schema":1,"zone":"Not/AZone"}"#),
            None
        );
        assert_eq!(parse_zone_setting(""), None);
        assert_eq!(parse_zone_setting("not json"), None);
    }
}
