use leptos::prelude::*;
use rustonos_clock_core::{Command, Lap, format_stopwatch};

use crate::i18n::tr;
use crate::runtime::{RuntimeHandle, UiSnapshot};

use super::icons::{IconFlag, IconPause, IconPlay, IconReset};
use super::util::use_mono_interval_ms;

/// Fastest and slowest lap indices, only when there are at least two laps and
/// their splits actually differ (otherwise badges would be meaningless).
fn lap_extremes(laps: &[Lap]) -> (Option<u32>, Option<u32>) {
    if laps.len() < 2 {
        return (None, None);
    }
    let fastest = laps.iter().map(|lap| lap.split_ms).min();
    let slowest = laps.iter().map(|lap| lap.split_ms).max();
    if fastest.is_none() || fastest == slowest {
        return (None, None);
    }
    let best = laps
        .iter()
        .find(|lap| Some(lap.split_ms) == fastest)
        .map(|lap| lap.index);
    let worst = laps
        .iter()
        .find(|lap| Some(lap.split_ms) == slowest)
        .map(|lap| lap.index);
    (best, worst)
}

#[component]
pub fn StopwatchTab(runtime: RuntimeHandle, snapshot: Memo<UiSnapshot>) -> impl IntoView {
    let mono = use_mono_interval_ms(33);
    let locale = move || runtime.active_locale();
    let stopwatch = move || snapshot.get().stopwatch;
    let is_running = move || stopwatch().is_running();
    let elapsed = move || stopwatch().elapsed_ms(mono.get());
    let has_laps = move || !snapshot.get().laps.is_empty();
    let is_pristine = move || elapsed() == 0 && !has_laps();

    let main_display = move || {
        let text = format_stopwatch(elapsed());
        text.split_once('.')
            .map_or_else(|| text.clone(), |(main, _)| main.to_owned())
    };
    let fraction = move || {
        let text = format_stopwatch(elapsed());
        text.split_once('.')
            .map_or_else(String::new, |(_, fraction)| format!(".{fraction}"))
    };
    let announcement = move || {
        if is_running() {
            tr(locale(), "Секундомер идёт", "Stopwatch running")
        } else if elapsed() > 0 {
            tr(locale(), "Секундомер остановлен", "Stopwatch stopped")
        } else {
            ""
        }
    };

    let laps_view = move || {
        let snap = snapshot.get();
        let locale = locale();
        let (best, worst) = lap_extremes(&snap.laps);
        if snap.laps.is_empty() {
            return view! {
                <div class="clk-laps-empty">
                    {tr(
                        locale,
                        "Нажмите «Круг», чтобы зафиксировать отрезок. Лучший и худший круги подсветятся автоматически.",
                        "Press “Lap” to record a split. The fastest and slowest laps are highlighted automatically.",
                    )}
                </div>
            }
            .into_any();
        }
        let rows = snap
            .laps
            .iter()
            .rev()
            .map(|lap| {
                let is_best = Some(lap.index) == best;
                let is_worst = Some(lap.index) == worst;
                let row_class = if is_best {
                    "clk-lap clk-lap-best"
                } else if is_worst {
                    "clk-lap clk-lap-worst"
                } else {
                    "clk-lap"
                };
                view! {
                    <div class=row_class>
                        <span class="clk-lap-label">
                            <span>{format!("{} {}", tr(locale, "Круг", "Lap"), lap.index)}</span>
                            {if is_best {
                                Some(view! { <span class="clk-lap-badge">{tr(locale, "Лучший", "Best")}</span> })
                            } else if is_worst {
                                Some(view! { <span class="clk-lap-badge clk-lap-badge-slow">{tr(locale, "Худший", "Slowest")}</span> })
                            } else {
                                None
                            }}
                        </span>
                        <span class="clk-lap-split" dir="ltr">{format_stopwatch(lap.split_ms)}</span>
                        <span class="clk-lap-total" dir="ltr">{format_stopwatch(lap.total_ms)}</span>
                    </div>
                }
            })
            .collect_view();
        view! { <div class="clk-laps">{rows}</div> }.into_any()
    };

    view! {
        <section
            class="clk-panel clk-stopwatch"
            aria-label=move || tr(locale(), "Секундомер", "Stopwatch")
        >
            <div class="clk-stopwatch-display" dir="ltr" aria-hidden="true">
                <span>{main_display}</span>
                <span class="clk-sw-frac">{fraction}</span>
            </div>
            <span class="clk-sr" role="status" aria-live="polite">{announcement}</span>

            <div class="clk-controls">
                <button
                    type="button"
                    class="clk-btn clk-btn-primary clk-btn-wide"
                    on:click=move |_| {
                        if is_running() {
                            runtime.send(Command::StopwatchStop);
                        } else {
                            runtime.send(Command::StopwatchStart);
                        }
                    }
                >
                    {move || if is_running() {
                        view! { <IconPause /> <span>{tr(locale(), "Стоп", "Stop")}</span> }.into_any()
                    } else {
                        let label = if elapsed() > 0 {
                            tr(locale(), "Продолжить", "Resume")
                        } else {
                            tr(locale(), "Старт", "Start")
                        };
                        view! { <IconPlay /> <span>{label}</span> }.into_any()
                    }}
                </button>
                <button
                    type="button"
                    class="clk-btn clk-btn-wide"
                    disabled=move || !is_running()
                    on:click=move |_| runtime.send(Command::StopwatchLap)
                >
                    <IconFlag />
                    <span>{move || tr(locale(), "Круг", "Lap")}</span>
                </button>
                <button
                    type="button"
                    class="clk-btn clk-btn-wide"
                    disabled=is_pristine
                    on:click=move |_| runtime.send(Command::StopwatchReset)
                >
                    <IconReset />
                    <span>{move || tr(locale(), "Сброс", "Reset")}</span>
                </button>
            </div>

            {laps_view}
        </section>
    }
}
