use leptos::prelude::*;
use rustonos_clock_core::{Command, TimerStatus, format_timer_remaining};

use crate::i18n::tr;
use crate::runtime::{RuntimeHandle, UiSnapshot};

use super::icons::{IconPause, IconPlay, IconReset};
use super::util::use_wall_interval_ms;

const PRESETS: [(u64, &str, &str); 4] = [
    (60, "1 мин", "1 min"),
    (300, "5 мин", "5 min"),
    (600, "10 мин", "10 min"),
    (1_500, "25 мин", "25 min"),
];

#[component]
pub fn TimerTab(runtime: RuntimeHandle, snapshot: Memo<UiSnapshot>) -> impl IntoView {
    // 20 Hz is plenty for a smooth ring and a once-per-second digit change.
    let now_wall = use_wall_interval_ms(50);
    let locale = move || runtime.active_locale();
    let timer = move || snapshot.get().timer;
    let status = move || timer().status();
    let is_idle = move || status() == TimerStatus::Idle;

    let remaining = move || timer().remaining_at(now_wall.get());
    let display = move || format_timer_remaining(remaining());
    let progress = move || timer().progress_at(now_wall.get());
    let dash_offset = move || format!("{:.3}", 100.0 - progress() * 100.0);

    let mode_label = move || match status() {
        TimerStatus::Idle => tr(locale(), "Таймер", "Timer"),
        TimerStatus::Running => tr(locale(), "Осталось", "Remaining"),
        TimerStatus::Paused => tr(locale(), "Пауза", "Paused"),
        TimerStatus::Finished => tr(locale(), "Время вышло", "Time's up"),
    };
    let announcement = move || match status() {
        TimerStatus::Idle => "",
        TimerStatus::Running => tr(locale(), "Таймер запущен", "Timer started"),
        TimerStatus::Paused => tr(locale(), "Таймер на паузе", "Timer paused"),
        TimerStatus::Finished => tr(locale(), "Время вышло", "Time is up"),
    };

    let hours = move || (timer().duration_ms() / 3_600_000).min(99);
    let minutes = move || (timer().duration_ms() / 60_000) % 60;
    let seconds = move || (timer().duration_ms() / 1_000) % 60;

    let set_hours = move |event: web_sys::Event| {
        use leptos::prelude::event_target_value;
        let value = event_target_value(&event)
            .parse::<u64>()
            .unwrap_or(0)
            .min(99);
        let ms = value * 3_600_000 + minutes() * 60_000 + seconds() * 1_000;
        runtime.send(Command::TimerSetDuration(ms));
    };
    let set_minutes = move |event: web_sys::Event| {
        use leptos::prelude::event_target_value;
        let value = event_target_value(&event)
            .parse::<u64>()
            .unwrap_or(0)
            .min(59);
        let ms = hours() * 3_600_000 + value * 60_000 + seconds() * 1_000;
        runtime.send(Command::TimerSetDuration(ms));
    };
    let set_seconds = move |event: web_sys::Event| {
        use leptos::prelude::event_target_value;
        let value = event_target_value(&event)
            .parse::<u64>()
            .unwrap_or(0)
            .min(59);
        let ms = hours() * 3_600_000 + minutes() * 60_000 + value * 1_000;
        runtime.send(Command::TimerSetDuration(ms));
    };

    view! {
        <section
            class="clk-panel clk-timer"
            aria-label=move || tr(locale(), "Таймер", "Timer")
        >
            <div class="clk-ring">
                <svg viewBox="0 0 200 200" aria-hidden="true">
                    <circle class="clk-ring-track" cx="100" cy="100" r="88" />
                    <circle
                        class="clk-ring-bar"
                        cx="100"
                        cy="100"
                        r="88"
                        pathLength="100"
                        stroke-dasharray="100"
                        stroke-dashoffset=dash_offset
                    />
                </svg>
                <div class="clk-ring-center">
                    <span class="clk-timer-time" dir="ltr" aria-hidden="true">{display}</span>
                    <span class="clk-timer-mode">{mode_label}</span>
                </div>
            </div>

            <span class="clk-sr" role="status" aria-live="polite">{announcement}</span>

            <Show when=is_idle>
                <div class="clk-timer-editor">
                    <div class="clk-time-row" dir="ltr">
                        <label class="clk-time-field">
                            <input
                                class="clk-time-input"
                                type="number"
                                inputmode="numeric"
                                min="0"
                                max="99"
                                prop:value=move || hours().to_string()
                                on:input=set_hours
                                aria-label=move || tr(locale(), "Часы", "Hours")
                            />
                            <span>{move || tr(locale(), "часы", "hours")}</span>
                        </label>
                        <span class="clk-time-sep" aria-hidden="true">:</span>
                        <label class="clk-time-field">
                            <input
                                class="clk-time-input"
                                type="number"
                                inputmode="numeric"
                                min="0"
                                max="59"
                                prop:value=move || minutes().to_string()
                                on:input=set_minutes
                                aria-label=move || tr(locale(), "Минуты", "Minutes")
                            />
                            <span>{move || tr(locale(), "минуты", "minutes")}</span>
                        </label>
                        <span class="clk-time-sep" aria-hidden="true">:</span>
                        <label class="clk-time-field">
                            <input
                                class="clk-time-input"
                                type="number"
                                inputmode="numeric"
                                min="0"
                                max="59"
                                prop:value=move || seconds().to_string()
                                on:input=set_seconds
                                aria-label=move || tr(locale(), "Секунды", "Seconds")
                            />
                            <span>{move || tr(locale(), "секунды", "seconds")}</span>
                        </label>
                    </div>
                    <div class="clk-presets" role="group" aria-label=move || tr(locale(), "Быстрая настройка", "Quick presets")>
                        {PRESETS
                            .iter()
                            .map(|(ms, ru, en)| {
                                let ms = *ms;
                                view! {
                                    <button
                                        type="button"
                                        class="clk-preset"
                                        aria-pressed=move || (timer().duration_ms() == ms).to_string()
                                        on:click=move |_| runtime.send(Command::TimerSetDuration(ms))
                                    >
                                        {move || tr(locale(), ru, en)}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
            </Show>

            <div class="clk-controls">
                {move || match status() {
                    TimerStatus::Idle => view! {
                        <button
                            type="button"
                            class="clk-btn clk-btn-primary clk-btn-wide"
                            disabled=move || timer().duration_ms() == 0
                            on:click=move |_| runtime.send(Command::TimerStart)
                        >
                            <IconPlay />
                            <span>{move || tr(locale(), "Старт", "Start")}</span>
                        </button>
                    }.into_any(),
                    TimerStatus::Running => view! {
                        <button
                            type="button"
                            class="clk-btn clk-btn-primary clk-btn-wide"
                            on:click=move |_| runtime.send(Command::TimerPause)
                        >
                            <IconPause />
                            <span>{move || tr(locale(), "Пауза", "Pause")}</span>
                        </button>
                        <button
                            type="button"
                            class="clk-btn clk-btn-wide"
                            on:click=move |_| runtime.send(Command::TimerReset)
                        >
                            <IconReset />
                            <span>{move || tr(locale(), "Сброс", "Reset")}</span>
                        </button>
                    }.into_any(),
                    TimerStatus::Paused => view! {
                        <button
                            type="button"
                            class="clk-btn clk-btn-primary clk-btn-wide"
                            on:click=move |_| runtime.send(Command::TimerStart)
                        >
                            <IconPlay />
                            <span>{move || tr(locale(), "Продолжить", "Resume")}</span>
                        </button>
                        <button
                            type="button"
                            class="clk-btn clk-btn-wide"
                            on:click=move |_| runtime.send(Command::TimerReset)
                        >
                            <IconReset />
                            <span>{move || tr(locale(), "Сброс", "Reset")}</span>
                        </button>
                    }.into_any(),
                    TimerStatus::Finished => view! {
                        <button
                            type="button"
                            class="clk-btn clk-btn-primary clk-btn-wide"
                            on:click=move |_| runtime.send(Command::TimerStart)
                        >
                            <IconPlay />
                            <span>{move || tr(locale(), "Заново", "Restart")}</span>
                        </button>
                        <button
                            type="button"
                            class="clk-btn clk-btn-wide"
                            on:click=move |_| runtime.send(Command::TimerReset)
                        >
                            <IconReset />
                            <span>{move || tr(locale(), "Сброс", "Reset")}</span>
                        </button>
                    }.into_any(),
                }}
            </div>
        </section>
    }
}
