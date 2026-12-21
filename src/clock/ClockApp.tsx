import { useEffect, useRef, useState } from "react";
import { useI18n } from "../i18n";
// Scoped Clock styles live next to the Rust UI; Vite inlines them into the build.
import "../../crates/clock-app/src/ui/style.css";
import {
  cancelScheduledClockClose,
  ensureClockRuntime,
  mountClock,
  scheduleClockWindowClosed,
  type ClockView,
} from "./runtime";

/**
 * Thin React adapter for the Rust Clock app.
 *
 * React owns only the host element and the window lifecycle: mounting the
 * Leptos view after the WASM runtime is ready, passing locale changes through,
 * and letting the Rust engine know when the window has really closed. All
 * Clock markup, state, timers, alarms and sound live in crates/clock-app.
 */
export default function ClockApp() {
  const { locale } = useI18n();
  const hostRef = useRef<HTMLDivElement>(null);
  const localeRef = useRef(locale);
  localeRef.current = locale;
  const [failed, setFailed] = useState(false);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let disposed = false;
    let view: ClockView | null = null;

    cancelScheduledClockClose();
    setFailed(false);

    ensureClockRuntime(localeRef.current)
      .then(() => {
        if (disposed || !hostRef.current) return;
        view = mountClock(hostRef.current);
      })
      .catch(() => {
        if (!disposed) setFailed(true);
      });

    return () => {
      disposed = true;
      if (view) {
        view.free();
        view = null;
      }
      hostRef.current?.replaceChildren();
      // Real closes are applied on the next macrotask; a StrictMode remount
      // cancels this in the effect setup above before it can run.
      scheduleClockWindowClosed();
    };
  }, [attempt]);

  useEffect(() => {
    void ensureClockRuntime(locale).catch(() => {
      // The mount effect above owns the visible error/retry state.
    });
  }, [locale]);

  if (failed) {
    const ru = locale === "ru";
    return (
      <div className="box center">
        <p>
          {ru
            ? "Не удалось загрузить модуль часов. Проверьте, что папка dist раздаётся по HTTP вместе с файлами WebAssembly."
            : "Could not load the Clock module. Make sure the dist folder is served over HTTP together with its WebAssembly files."}
        </p>
        <button type="button" onClick={() => setAttempt((value) => value + 1)}>
          {ru ? "Повторить" : "Retry"}
        </button>
      </div>
    );
  }

  return <div className="clk-host" ref={hostRef} />;
}
