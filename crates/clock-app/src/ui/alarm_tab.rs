use std::collections::BTreeSet;

use leptos::prelude::*;
use rustonos_clock_core::{Alarm, AlarmDraft, AlarmRepeat, Command, Weekday};

use crate::i18n::{
    Locale, format_next_alarm, next_occurrence_hint, relative_until, repeat_summary, tr,
    weekday_short_by_index,
};
use crate::runtime::{RuntimeHandle, UiSnapshot};

use super::icons::{IconBell, IconPlus, IconTrash, IconX};
use super::util::use_wall_interval_ms;

const MAX_LABEL_CHARS: usize = 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RepeatMode {
    Once,
    Days,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FormError {
    Time,
    Days,
    Label,
}

fn error_text(error: FormError, locale: Locale) -> &'static str {
    match error {
        FormError::Time => tr(
            locale,
            "Укажите время: часы 0–23, минуты 0–59.",
            "Enter a valid time: hours 0–23, minutes 0–59.",
        ),
        FormError::Days => tr(
            locale,
            "Выберите хотя бы один день недели.",
            "Select at least one weekday.",
        ),
        FormError::Label => tr(
            locale,
            "Подпись длиннее 48 символов.",
            "The label is longer than 48 characters.",
        ),
    }
}

/// Next full hour in local time, e.g. 14:32 -> 15:00 and 23:10 -> 00:00.
fn default_new_time(runtime: RuntimeHandle) -> (u8, u8) {
    let now = runtime.local(js_sys::Date::now() as i64);
    ((now.hour + 1) % 24, 0)
}

fn weekday_days() -> BTreeSet<Weekday> {
    [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
    ]
    .into_iter()
    .collect()
}

fn default_label(locale: Locale) -> &'static str {
    tr(locale, "Будильник", "Alarm")
}

#[component]
pub fn AlarmTab(runtime: RuntimeHandle, snapshot: Memo<UiSnapshot>) -> impl IntoView {
    let now_wall = use_wall_interval_ms(5_000);
    let locale = move || runtime.active_locale();

    // Editor state. Text fields stay as strings until submit so partial input
    // (empty field, "2" on the way to "23") never fights the user.
    let editor_open = RwSignal::new(false);
    let edit_id = RwSignal::new(None::<u64>);
    let edit_enabled = RwSignal::new(true);
    let hour_text = RwSignal::new(String::new());
    let minute_text = RwSignal::new(String::new());
    let label_text = RwSignal::new(String::new());
    let repeat_mode = RwSignal::new(RepeatMode::Once);
    let repeat_days = RwSignal::new(BTreeSet::<Weekday>::new());
    let form_error = RwSignal::new(None::<FormError>);
    let hour_ref: NodeRef<leptos::html::Input> = NodeRef::new();

    let open_new = move || {
        let (hour, minute) = default_new_time(runtime);
        edit_id.set(None);
        edit_enabled.set(true);
        hour_text.set(hour.to_string());
        minute_text.set(minute.to_string());
        label_text.set(String::new());
        repeat_mode.set(RepeatMode::Once);
        repeat_days.set(BTreeSet::new());
        form_error.set(None);
        editor_open.set(true);
    };

    let open_edit = move |alarm: Alarm| {
        edit_id.set(Some(alarm.id));
        edit_enabled.set(alarm.enabled);
        hour_text.set(alarm.hour.to_string());
        minute_text.set(alarm.minute.to_string());
        label_text.set(alarm.label.clone());
        match &alarm.repeat {
            AlarmRepeat::Once => {
                repeat_mode.set(RepeatMode::Once);
                repeat_days.set(BTreeSet::new());
            }
            AlarmRepeat::Days(days) => {
                repeat_mode.set(RepeatMode::Days);
                repeat_days.set(days.clone());
            }
        }
        form_error.set(None);
        editor_open.set(true);
    };

    let close_editor = move || {
        editor_open.set(false);
        form_error.set(None);
    };

    let submit = move || {
        let Ok(hour) = hour_text.get().trim().parse::<u8>() else {
            form_error.set(Some(FormError::Time));
            return;
        };
        let Ok(minute) = minute_text.get().trim().parse::<u8>() else {
            form_error.set(Some(FormError::Time));
            return;
        };
        if hour > 23 || minute > 59 {
            form_error.set(Some(FormError::Time));
            return;
        }
        let label = label_text.get().trim().to_owned();
        if label.chars().count() > MAX_LABEL_CHARS {
            form_error.set(Some(FormError::Label));
            return;
        }
        let repeat = match repeat_mode.get() {
            RepeatMode::Once => AlarmRepeat::Once,
            RepeatMode::Days => {
                let days = repeat_days.get();
                if days.is_empty() {
                    form_error.set(Some(FormError::Days));
                    return;
                }
                AlarmRepeat::Days(days)
            }
        };
        runtime.send(Command::SaveAlarm(AlarmDraft {
            id: edit_id.get(),
            hour,
            minute,
            label,
            repeat,
            enabled: edit_enabled.get(),
        }));
        close_editor();
    };

    // Focus the hour field whenever the editor opens (including mouse users).
    Effect::new(move |_| {
        if editor_open.get() {
            leptos::prelude::request_animation_frame(move || {
                // The dialog may close before the frame callback runs; never
                // unwrap a disposed NodeRef.
                if let Some(input) = untrack(|| hour_ref.try_get_untracked()).flatten() {
                    let _ = input.focus();
                }
            });
        }
    });

    let next_hint = move || {
        let now = now_wall.get();
        let loc = locale();
        let snap = snapshot.get();
        let now_parts = runtime.local(now);
        let next = snap
            .alarms
            .iter()
            .filter(|alarm| alarm.enabled)
            .filter_map(|alarm| runtime.next_occurrence(alarm, now).map(|at| (alarm, at)))
            .min_by_key(|(_, at)| *at);
        match next {
            Some((alarm, at)) => {
                let label = if alarm.label.is_empty() {
                    default_label(loc).to_owned()
                } else {
                    alarm.label.clone()
                };
                format_next_alarm(
                    loc,
                    &next_occurrence_hint(loc, &now_parts, &runtime.local(at)),
                    &relative_until(loc, at.saturating_sub(now)),
                    &label,
                )
            }
            None => tr(loc, "Нет активных будильников", "No active alarms").to_owned(),
        }
    };

    let alarms_view = move || {
        let snap = snapshot.get();
        let loc = locale();
        let now = now_wall.get();
        let now_parts = runtime.local(now);

        if snap.alarms.is_empty() {
            return view! {
                <div class="clk-empty">
                    <div class="clk-empty-icon"><IconBell /></div>
                    <h3>{tr(loc, "Будильников пока нет", "No alarms yet")}</h3>
                    <p>
                        {tr(
                            loc,
                            "Добавьте будильник на нужное время — он сработает, даже если окно «Часы» закрыто.",
                            "Add an alarm for the time you need — it will ring even when the Clock window is closed.",
                        )}
                    </p>
                    <button
                        type="button"
                        class="clk-btn clk-btn-primary"
                        on:click=move |_| open_new()
                    >
                        <IconPlus />
                        <span>{tr(loc, "Добавить будильник", "Add alarm")}</span>
                    </button>
                </div>
            }
            .into_any();
        }

        let rows = snap
            .alarms
            .iter()
            .map(|alarm| {
                let id = alarm.id;
                let enabled = alarm.enabled;
                let time = alarm.time_text();
                let label = if alarm.label.is_empty() {
                    default_label(loc).to_owned()
                } else {
                    alarm.label.clone()
                };
                let repeat_text = repeat_summary(loc, &alarm.repeat);
                let next_text = if enabled {
                    runtime.next_occurrence(alarm, now).map_or_else(
                        || tr(loc, "Нет ближайшего срабатывания", "No upcoming ring").to_owned(),
                        |at| {
                            format!(
                                "{} · {}",
                                next_occurrence_hint(loc, &now_parts, &runtime.local(at)),
                                relative_until(loc, at.saturating_sub(now))
                            )
                        },
                    )
                } else {
                    tr(loc, "Выключен", "Off").to_owned()
                };
                let alarm_for_edit = alarm.clone();
                let row_class = if enabled {
                    "clk-alarm"
                } else {
                    "clk-alarm is-off"
                };
                let switch_label = format!("{} {time}", tr(loc, "Будильник", "Alarm"));
                let edit_label = format!("{} {time}", tr(loc, "Изменить будильник", "Edit alarm"));
                let delete_label =
                    format!("{} {time}", tr(loc, "Удалить будильник", "Delete alarm"));
                let delete_title = delete_label.clone();
                view! {
                    <div class=row_class>
                        <button
                            type="button"
                            class="clk-alarm-main"
                            aria-label=edit_label
                            on:click=move |_| open_edit(alarm_for_edit.clone())
                        >
                            <span class="clk-alarm-time" dir="ltr">{time.clone()}</span>
                            <span class="clk-alarm-meta">
                                <span class="clk-alarm-label">{label}</span>
                                <span class="clk-alarm-sub">
                                    {format!("{repeat_text} · {next_text}")}
                                </span>
                            </span>
                        </button>
                        <button
                            type="button"
                            role="switch"
                            class="clk-switch"
                            aria-checked=enabled.to_string()
                            aria-label=switch_label
                            on:click=move |_| {
                                runtime.send(Command::SetAlarmEnabled { id, enabled: !enabled });
                            }
                        >
                            <span class="clk-sr">
                                {move || if enabled {
                                    tr(locale(), "Включён", "On")
                                } else {
                                    tr(locale(), "Выключен", "Off")
                                }}
                            </span>
                        </button>
                        <button
                            type="button"
                            class="clk-alarm-delete"
                            aria-label=delete_label
                            title=delete_title
                            on:click=move |_| runtime.send(Command::DeleteAlarm(id))
                        >
                            <IconTrash />
                        </button>
                    </div>
                }
            })
            .collect_view();

        view! { <div class="clk-alarms-scroll">{rows}</div> }.into_any()
    };

    let dialog_title = move || {
        if edit_id.get().is_some() {
            tr(locale(), "Изменить будильник", "Edit alarm")
        } else {
            tr(locale(), "Новый будильник", "New alarm")
        }
    };

    view! {
        <section
            class="clk-panel clk-alarms"
            aria-label=move || tr(locale(), "Будильники", "Alarms")
        >
            <div class="clk-alarm-top">
                <div class="clk-next">{next_hint}</div>
                <button
                    type="button"
                    class="clk-add-btn"
                    on:click=move |_| open_new()
                >
                    <IconPlus />
                    <span>{move || tr(locale(), "Добавить", "Add")}</span>
                </button>
            </div>
            {alarms_view}
        </section>

        <Show when=move || editor_open.get()>
            <div class="clk-backdrop">
                <form
                    class="clk-dialog"
                    role="dialog"
                    aria-modal="true"
                    aria-labelledby="clk-editor-title"
                    novalidate=true
                    on:submit=move |event: web_sys::SubmitEvent| {
                        event.prevent_default();
                        submit();
                    }
                    on:keydown=move |event: web_sys::KeyboardEvent| {
                        if event.key() == "Escape" {
                            event.prevent_default();
                            close_editor();
                        }
                    }
                >
                    <div class="clk-dialog-head">
                        <h3 id="clk-editor-title">{dialog_title}</h3>
                        <button
                            type="button"
                            class="clk-btn clk-btn-ghost"
                            aria-label=move || tr(locale(), "Закрыть", "Close")
                            on:click=move |_| close_editor()
                        >
                            <IconX />
                        </button>
                    </div>

                    <div class="clk-time-edit" dir="ltr" role="group" aria-label=move || tr(locale(), "Время будильника", "Alarm time")>
                        <input
                            node_ref=hour_ref
                            type="number"
                            inputmode="numeric"
                            min="0"
                            max="23"
                            prop:value=move || hour_text.get()
                            on:input=move |event| {
                                hour_text.set(event_target_value(&event));
                                form_error.set(None);
                            }
                            aria-label=move || tr(locale(), "Часы", "Hours")
                        />
                        <span class="clk-time-colon" aria-hidden="true">:</span>
                        <input
                            type="number"
                            inputmode="numeric"
                            min="0"
                            max="59"
                            prop:value=move || minute_text.get()
                            on:input=move |event| {
                                minute_text.set(event_target_value(&event));
                                form_error.set(None);
                            }
                            aria-label=move || tr(locale(), "Минуты", "Minutes")
                        />
                    </div>

                    <label class="clk-form-row">
                        <span class="clk-form-label">
                            {move || tr(locale(), "Подпись", "Label")}
                        </span>
                        <input
                            class="clk-input"
                            type="text"
                            maxlength=MAX_LABEL_CHARS.to_string()
                            placeholder=move || tr(locale(), "Например, «Подъём»", "For example, “Wake up”")
                            prop:value=move || label_text.get()
                            on:input=move |event| {
                                label_text.set(event_target_value(&event));
                                if form_error.get_untracked() == Some(FormError::Label) {
                                    form_error.set(None);
                                }
                            }
                        />
                    </label>

                    <div class="clk-form-row">
                        <span class="clk-form-label">
                            {move || tr(locale(), "Повтор", "Repeat")}
                        </span>
                        <div class="clk-seg" role="group" aria-label=move || tr(locale(), "Повтор", "Repeat")>
                            <button
                                type="button"
                                aria-pressed=move || (repeat_mode.get() == RepeatMode::Once).to_string()
                                on:click=move |_| {
                                    repeat_mode.set(RepeatMode::Once);
                                    form_error.set(None);
                                }
                            >
                                {move || tr(locale(), "Один раз", "Once")}
                            </button>
                            <button
                                type="button"
                                aria-pressed=move || (repeat_mode.get() == RepeatMode::Days).to_string()
                                on:click=move |_| {
                                    repeat_mode.set(RepeatMode::Days);
                                    if repeat_days.get_untracked().is_empty() {
                                        repeat_days.set(weekday_days());
                                    }
                                    form_error.set(None);
                                }
                            >
                                {move || tr(locale(), "По дням", "By days")}
                            </button>
                        </div>
                    </div>

                    <Show when=move || repeat_mode.get() == RepeatMode::Days>
                        <div class="clk-days" role="group" aria-label=move || tr(locale(), "Дни недели", "Weekdays")>
                            {Weekday::ALL
                                .into_iter()
                                .map(|day| {
                                    let index = day.monday_index() as usize;
                                    view! {
                                        <button
                                            type="button"
                                            class="clk-day"
                                            aria-pressed=move || repeat_days.get().contains(&day).to_string()
                                            aria-label=move || weekday_short_by_index(locale(), index)
                                            on:click=move |_| {
                                                repeat_days.update(|days| {
                                                    if !days.remove(&day) {
                                                        days.insert(day);
                                                    }
                                                });
                                                form_error.set(None);
                                            }
                                        >
                                            {move || weekday_short_by_index(locale(), index)}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </Show>

                    {move || match form_error.get() {
                        Some(error) => view! {
                            <p class="clk-form-error" role="alert">
                                {error_text(error, locale())}
                            </p>
                        }
                        .into_any(),
                        None => ().into_any(),
                    }}

                    <div class="clk-dialog-actions">
                        <button type="button" class="clk-btn" on:click=move |_| close_editor()>
                            {move || tr(locale(), "Отмена", "Cancel")}
                        </button>
                        <button type="submit" class="clk-btn clk-btn-primary">
                            {move || tr(locale(), "Сохранить", "Save")}
                        </button>
                    </div>
                </form>
            </div>
        </Show>
    }
}
