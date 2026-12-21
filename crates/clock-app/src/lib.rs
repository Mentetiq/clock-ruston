//! RustonOS Clock: a Leptos/WASM UI on top of the pure `rustonos-clock-core`
//! engine, mounted into the existing React shell with a minimal JS adapter.

mod i18n;
mod runtime;
mod timezone;
mod ui;

use std::any::Any;

use leptos::prelude::{IntoAny, view};
use wasm_bindgen::prelude::wasm_bindgen;
use web_sys::HtmlElement;

use crate::i18n::resolve_locale;
use crate::runtime::{ensure_runtime, runtime_handle, set_runtime_locale, window_closed};
use crate::ui::ClockApp;

/// Starts the background engine and its scheduler. Called once by the shell
/// adapter, even if the Clock window has never been opened.
#[wasm_bindgen]
pub fn start_clock_runtime(locale: &str) {
    let _ = ensure_runtime(resolve_locale(locale));
}

/// Updates the UI language without restarting the engine.
#[wasm_bindgen]
pub fn set_clock_locale(locale: &str) {
    set_runtime_locale(resolve_locale(locale));
}

/// Applies the time zone chosen in RustonOS Settings (`None` = system zone)
/// without restarting the engine; alarms are rescheduled immediately.
#[wasm_bindgen]
pub fn set_clock_timezone(zone: Option<String>) {
    crate::runtime::apply_timezone(zone);
}

/// Must be called by the adapter after the Clock window has really closed
/// (debounced), so a ringing alarm/timer becomes silent and "stop" is applied.
#[wasm_bindgen]
pub fn close_clock_window() {
    window_closed();
}

/// Handle returned by [`mount_clock`]. Dropping or freeing it unmounts the
/// Leptos view from the React-managed container.
#[wasm_bindgen]
pub struct ClockView {
    // Type-erased `UnmountHandle`: dropping it runs Leptos' unmount cleanup.
    _unmount: Option<Box<dyn Any>>,
}

/// Mounts the full Clock UI into the container rendered by the React adapter.
#[wasm_bindgen]
pub fn mount_clock(container: HtmlElement) -> ClockView {
    if runtime_handle().is_none() {
        let _ = ensure_runtime(resolve_locale(""));
    }
    let Some(handle) = runtime_handle() else {
        return ClockView { _unmount: None };
    };
    let unmount = leptos::mount::mount_to(container, move || {
        view! { <ClockApp runtime=handle /> }.into_any()
    });
    ClockView {
        _unmount: Some(Box::new(unmount)),
    }
}
