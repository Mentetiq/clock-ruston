mod alarm_tab;
mod clock_tab;
mod icons;
mod stopwatch_tab;
mod time_settings;
mod timer_tab;
mod util;

use std::cell::Cell;

use leptos::prelude::*;
use rustonos_clock_core::{Command, RingInfo, RingKind, format_hm};

use crate::i18n::{format_missed_alarm, format_more_missed, format_queued_rings, tr};
use crate::runtime::RuntimeHandle;

use alarm_tab::AlarmTab;
use clock_tab::ClockTab;
use icons::{
    IconBell, IconBellOff, IconBellRing, IconClock, IconHourglass, IconSettings, IconStopwatch,
    IconVolume, IconX,
};
use stopwatch_tab::StopwatchTab;
use time_settings::TimeSettingsDialog;
use timer_tab::TimerTab;

thread_local! {
    /// Remember the active tab for the lifetime of the page, so closing and
    /// reopening the Clock window returns to where the user left off.
    static ACTIVE_TAB: Cell<Tab> = const { Cell::new(Tab::Clock) };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Clock,
    Timer,
    Stopwatch,
    Alarms,
}

const TABS: [(Tab, &str, &str); 4] = [
    (Tab::Clock, "Часы", "Clock"),
    (Tab::Timer, "Таймер", "Timer"),
    (Tab::Stopwatch, "Секундомер", "Stopwatch"),
    (Tab::Alarms, "Будильник", "Alarms"),
];

fn tab_icon(tab: Tab) -> AnyView {
    match tab {
        Tab::Clock => view! { <IconClock /> }.into_any(),
        Tab::Timer => view! { <IconHourglass /> }.into_any(),
        Tab::Stopwatch => view! { <IconStopwatch /> }.into_any(),
        Tab::Alarms => view! { <IconBell /> }.into_any(),
    }
}

fn missed_text(info: &RingInfo, locale: crate::i18n::Locale, runtime: RuntimeHandle) -> String {
    match info.kind {
        RingKind::Timer => tr(
            locale,
            "Таймер завершился, пока приложение было закрыто.",
            "A timer finished while the app was closed.",
        )
        .to_owned(),
        RingKind::Alarm => {
            let at = runtime.local(info.scheduled_for_ms);
            let time = format_hm(at.hour, at.minute);
            let label = if info.label.is_empty() {
                tr(locale, "Будильник", "Alarm")
            } else {
                info.label.as_str()
            };
            format_missed_alarm(locale, label, &time)
        }
    }
}

#[component]
pub fn ClockApp(runtime: RuntimeHandle) -> impl IntoView {
    let snapshot = Memo::new(move |_| runtime.snapshot());
    let active = RwSignal::new(ACTIVE_TAB.with(Cell::get));
    let settings_open = RwSignal::new(false);
    let locale = move || runtime.active_locale();

    Effect::new(move |_| {
        ACTIVE_TAB.with(|cell| cell.set(active.get()));
    });

    // When a ring appears, move keyboard focus to its primary action.
    let ring_primary: NodeRef<leptos::html::Button> = NodeRef::new();
    Effect::new(move |_| {
        if !snapshot.get().rings.is_empty() {
            leptos::prelude::request_animation_frame(move || {
                // A ring can be dismissed before this frame runs; ignore a
                // disposed NodeRef instead of panicking.
                if let Some(button) = untrack(|| ring_primary.try_get_untracked()).flatten() {
                    let _ = button.focus();
                }
            });
        }
    });

    let tabs = TABS
        .iter()
        .map(|(tab, ru, en)| {
            let tab = *tab;
            let ru = *ru;
            let en = *en;
            view! {
                <button
                    type="button"
                    class=move || {
                        if active.get() == tab { "clk-tab is-active" } else { "clk-tab" }
                    }
                    aria-pressed=move || (active.get() == tab).to_string()
                    title=move || tr(locale(), ru, en)
                    on:click=move |_| active.set(tab)
                >
                    {tab_icon(tab)}
                    <span>{move || tr(locale(), ru, en)}</span>
                </button>
            }
        })
        .collect_view();

    let missed_banner = move || {
        let snap = snapshot.get();
        let loc = locale();
        let Some(first) = snap.missed.first() else {
            return ().into_any();
        };
        let extra = snap.missed.len().saturating_sub(1);
        let mut text = missed_text(first, loc, runtime);
        if extra > 0 {
            text.push(' ');
            text.push_str(&format_more_missed(loc, extra));
        }
        view! {
            <div class="clk-banner" role="status">
                <IconBellOff />
                <span class="clk-banner-text">{text}</span>
                <button
                    type="button"
                    class="clk-btn clk-btn-ghost clk-banner-close"
                    aria-label=tr(loc, "Скрыть уведомление", "Dismiss notification")
                    on:click=move |_| runtime.send(Command::ClearMissed)
                >
                    <IconX />
                </button>
            </div>
        }
        .into_any()
    };

    let ring_overlay = move || {
        let snap = snapshot.get();
        let loc = locale();
        let Some(ring) = snap.rings.first().cloned() else {
            return ().into_any();
        };
        let is_alarm = ring.kind == RingKind::Alarm;
        let queued = snap.rings.len().saturating_sub(1);
        let sound_ready = runtime.sound_ready.get();

        let eyebrow = if is_alarm {
            tr(loc, "Будильник", "Alarm")
        } else {
            tr(loc, "Таймер", "Timer")
        };
        let title = if is_alarm {
            if ring.label.is_empty() {
                tr(loc, "Будильник", "Alarm").to_owned()
            } else {
                ring.label.clone()
            }
        } else {
            tr(loc, "Время вышло", "Time’s up").to_owned()
        };
        let time_text = if is_alarm {
            let at = runtime.local(ring.scheduled_for_ms);
            format_hm(at.hour, at.minute)
        } else {
            "00:00".to_owned()
        };
        let base_sub = if is_alarm {
            tr(loc, "Будильник звонит", "Alarm is ringing")
        } else {
            tr(loc, "Таймер завершён", "Timer finished")
        };
        let subtitle = if queued > 0 {
            format!("{base_sub} · {}", format_queued_rings(loc, queued))
        } else {
            base_sub.to_owned()
        };

        let icon = if is_alarm {
            view! { <IconBellRing /> }.into_any()
        } else {
            view! { <IconHourglass /> }.into_any()
        };

        let sound_button = if sound_ready {
            None
        } else {
            Some(view! {
                <button
                    type="button"
                    class="clk-btn clk-sound-btn"
                    on:click=move |_| runtime.unlock_audio()
                >
                    <IconVolume />
                    <span>{tr(loc, "Включить звук", "Turn sound on")}</span>
                </button>
            })
        };

        let actions = if is_alarm {
            view! {
                <button
                    type="button"
                    class="clk-btn clk-btn-primary"
                    node_ref=ring_primary
                    on:click=move |_| runtime.send(Command::SnoozeRing)
                >
                    <IconHourglass />
                    <span>{tr(loc, "Отложить на 5 минут", "Snooze for 5 minutes")}</span>
                </button>
                <button
                    type="button"
                    class="clk-btn"
                    on:click=move |_| runtime.send(Command::DismissRing)
                >
                    <span>{tr(loc, "Выключить", "Turn off")}</span>
                </button>
            }
            .into_any()
        } else {
            view! {
                <button
                    type="button"
                    class="clk-btn clk-btn-primary"
                    node_ref=ring_primary
                    on:click=move |_| runtime.send(Command::DismissRing)
                >
                    <span>{tr(loc, "Готово", "Done")}</span>
                </button>
            }
            .into_any()
        };

        view! {
            <div class="clk-backdrop clk-ringing-backdrop">
                <div
                    class="clk-ringing"
                    role="alertdialog"
                    aria-modal="true"
                    aria-labelledby="clk-ring-title"
                    aria-describedby="clk-ring-sub"
                >
                    <div class="clk-ringing-halo" aria-hidden="true">
                        <div class="clk-ringing-icon">{icon}</div>
                    </div>
                    <p class="clk-ringing-eyebrow">{eyebrow}</p>
                    <h2 class="clk-ringing-title" id="clk-ring-title">{title}</h2>
                    <p class="clk-ringing-time" dir="ltr">{time_text}</p>
                    <p class="clk-ringing-sub" id="clk-ring-sub">{subtitle}</p>
                    <div class="clk-ringing-actions">
                        {sound_button}
                        {actions}
                    </div>
                </div>
            </div>
        }
        .into_any()
    };

    view! {
        <div class="clk-app">
            <div class="clk-topbar">
                <div
                    class="clk-tabs"
                    role="group"
                    aria-label=move || tr(locale(), "Разделы часов", "Clock sections")
                >
                    {tabs}
                </div>
                <button
                    type="button"
                    class="clk-settings-btn"
                    data-clock-action="settings"
                    aria-label=move || tr(locale(), "Открыть настройки времени", "Open time settings")
                    aria-haspopup="dialog"
                    aria-expanded=move || settings_open.get().to_string()
                    title=move || tr(locale(), "Настройки времени", "Time settings")
                    on:click=move |_| settings_open.set(true)
                >
                    <IconSettings />
                </button>
            </div>

            {missed_banner}

            <div class="clk-body">
                {move || match active.get() {
                    Tab::Clock => view! { <ClockTab runtime=runtime /> }.into_any(),
                    Tab::Timer => view! { <TimerTab runtime=runtime snapshot=snapshot /> }.into_any(),
                    Tab::Stopwatch => view! { <StopwatchTab runtime=runtime snapshot=snapshot /> }.into_any(),
                    Tab::Alarms => view! { <AlarmTab runtime=runtime snapshot=snapshot /> }.into_any(),
                }}
            </div>

            <Show when=move || settings_open.get()>
                <TimeSettingsDialog runtime=runtime open=settings_open />
            </Show>

            {ring_overlay}
        </div>
    }
}
