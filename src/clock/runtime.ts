import init, {
  close_clock_window,
  mount_clock,
  set_clock_locale,
  set_clock_timezone,
  start_clock_runtime,
  type ClockView,
} from "../clock-wasm/clock.js";

/** Event dispatched by the Rust runtime when an alarm or timer needs the user. */
export const CLOCK_ATTENTION_EVENT = "rustonos:clock-attention";

export type { ClockView };

// The generated wasm-bindgen glue resolves `clock_bg.wasm` relative to itself.
// Vite serves it in dev and vite-plugin-singlefile inlines it as a data URL in
// the production build, keeping dist/index.html self-contained.

/** First preferred browser/system language; Rust resolves it to a supported locale. */
function systemLocale(): string {
  if (typeof navigator === "undefined") return "en";
  return navigator.languages?.find(Boolean) ?? navigator.language ?? "en";
}

let ready: Promise<void> | null = null;
let booted = false;
// Used only until RustonOS passes its own locale (which is detected from the
// system on first launch). Keeping it system-based avoids a hardcoded Russian
// flash or fallback when Clock is mounted on its own.
let currentLocale = systemLocale();
let appliedLocale: string | null = null;
let pendingClose: number | undefined;
let pendingZone: { set: boolean; zone: string | null } = { set: false, zone: null };

/**
 * Loads the WASM module once and starts the background engine. Safe to call
 * before the Clock window is opened, and safe to call repeatedly.
 */
export function ensureClockRuntime(locale: string): Promise<void> {
  currentLocale = locale;
  if (!ready) {
    ready = (async () => {
      // Default wasm-bindgen init resolves the Vite-managed wasm URL (or the
      // inlined data URL in the single-file build) and falls back safely if
      // the server sends a non-WASM MIME type.
      await init();
      booted = true;
      appliedLocale = currentLocale;
      start_clock_runtime(currentLocale);
      if (pendingZone.set) set_clock_timezone(pendingZone.zone);
    })().catch((error: unknown) => {
      ready = null;
      booted = false;
      throw error;
    });
  }
  return ready.then(() => {
    if (booted && appliedLocale !== currentLocale) {
      appliedLocale = currentLocale;
      set_clock_locale(currentLocale);
    }
  });
}

/** Mounts the Leptos view into the React-owned container (after ensure). */
export function mountClock(container: HTMLElement): ClockView {
  return mount_clock(container);
}

/**
 * Applies the time zone chosen in Settings (or RustonOS «Язык и регион»)
 * to the running Clock engine: alarms are rescheduled immediately.
 * `null` means follow the system time zone.
 */
export function setClockTimezone(zone: string | null): void {
  pendingZone = { set: true, zone };
  if (booted) set_clock_timezone(zone);
}

/** Cancels a pending close notification (StrictMode remount, retry, etc.). */
export function cancelScheduledClockClose(): void {
  if (pendingClose !== undefined) {
    window.clearTimeout(pendingClose);
    pendingClose = undefined;
  }
}

/**
 * A zero-delay debounce so React StrictMode's development-only
 * mount → cleanup → mount cycle does not count as closing the Clock window
 * (which would dismiss a ringing alarm). A real window close still silences
 * the ring on the next macrotask.
 */
export function scheduleClockWindowClosed(): void {
  cancelScheduledClockClose();
  pendingClose = window.setTimeout(() => {
    pendingClose = undefined;
    if (booted) close_clock_window();
  }, 0);
}
