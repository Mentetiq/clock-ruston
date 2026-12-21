//! Small browser-loop helpers with deterministic cleanup on unmount.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::runtime::current_mono_ms;

type FrameCallback = Closure<dyn FnMut(f64)>;
type SharedFrameCallback = Rc<RefCell<Option<FrameCallback>>>;

struct FrameLoop {
    alive: Rc<Cell<bool>>,
    handle: Rc<Cell<i32>>,
    closure: SharedFrameCallback,
}

impl Drop for FrameLoop {
    fn drop(&mut self) {
        self.alive.set(false);
        if let Some(window) = web_sys::window() {
            let handle = self.handle.get();
            if handle != 0 {
                let _ = window.cancel_animation_frame(handle);
            }
        }
        // The callback checks `alive` before scheduling again, so after this
        // point the closure is never re-entered.
        self.closure.borrow_mut().take();
    }
}

fn start_frame_loop(mut callback: impl FnMut() + 'static) -> FrameLoop {
    let alive = Rc::new(Cell::new(true));
    let handle = Rc::new(Cell::new(0));
    let closure: SharedFrameCallback = Rc::new(RefCell::new(None));

    let closure_inner = Rc::clone(&closure);
    let alive_inner = Rc::clone(&alive);
    let handle_inner = Rc::clone(&handle);
    *closure.borrow_mut() = Some(Closure::wrap(Box::new(move |_timestamp: f64| {
        if !alive_inner.get() {
            return;
        }
        callback();
        if !alive_inner.get() {
            return;
        }
        if let Some(window) = web_sys::window() {
            let borrow = closure_inner.borrow();
            if let Some(function) = borrow.as_ref() {
                let function: &js_sys::Function = function.as_ref().unchecked_ref();
                if let Ok(id) = window.request_animation_frame(function) {
                    handle_inner.set(id);
                }
            }
        }
    }) as Box<dyn FnMut(f64)>));

    if let Some(window) = web_sys::window() {
        let borrow = closure.borrow();
        if let Some(function) = borrow.as_ref() {
            let function: &js_sys::Function = function.as_ref().unchecked_ref();
            if let Ok(id) = window.request_animation_frame(function) {
                handle.set(id);
            }
        }
    }

    FrameLoop {
        alive,
        handle,
        closure,
    }
}

struct IntervalLoop {
    handle: Option<i32>,
    closure: Option<Closure<dyn FnMut()>>,
}

impl Drop for IntervalLoop {
    fn drop(&mut self) {
        if let Some(window) = web_sys::window() {
            if let Some(handle) = self.handle.take() {
                window.clear_interval_with_handle(handle);
            }
        }
        self.closure = None;
    }
}

fn start_interval(interval_ms: i32, callback: impl FnMut() + 'static) -> IntervalLoop {
    let closure = Closure::wrap(Box::new(callback) as Box<dyn FnMut()>);
    let mut loop_guard = IntervalLoop {
        handle: None,
        closure: None,
    };
    if let Some(window) = web_sys::window() {
        let function: &js_sys::Function = closure.as_ref().unchecked_ref();
        if let Ok(handle) =
            window.set_interval_with_callback_and_timeout_and_arguments_0(function, interval_ms)
        {
            loop_guard.handle = Some(handle);
            loop_guard.closure = Some(closure);
        }
    }
    loop_guard
}

/// Wall-clock milliseconds updated once per animation frame while the calling
/// tab is mounted. rAF pauses naturally in hidden tabs/windows.
pub fn use_frame_wall_ms() -> ReadSignal<f64> {
    let (now, set_now) = signal(js_sys::Date::now());
    let loop_guard = StoredValue::new_local(start_frame_loop(move || {
        set_now.set(js_sys::Date::now());
    }));
    on_cleanup(move || loop_guard.dispose());
    now
}

/// Wall-clock milliseconds refreshed on an interval while mounted.
pub fn use_wall_interval_ms(interval_ms: i32) -> ReadSignal<i64> {
    let initial = js_sys::Date::now();
    let (now, set_now) = signal(if initial.is_finite() {
        initial as i64
    } else {
        0
    });
    let loop_guard = StoredValue::new_local(start_interval(interval_ms, move || {
        let value = js_sys::Date::now();
        if value.is_finite() {
            set_now.set(value as i64);
        }
    }));
    on_cleanup(move || loop_guard.dispose());
    now
}

/// Monotonic milliseconds refreshed on an interval while mounted.
pub fn use_mono_interval_ms(interval_ms: i32) -> ReadSignal<u64> {
    let (now, set_now) = signal(current_mono_ms());
    let loop_guard = StoredValue::new_local(start_interval(interval_ms, move || {
        set_now.set(current_mono_ms());
    }));
    on_cleanup(move || loop_guard.dispose());
    now
}
