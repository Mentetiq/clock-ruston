//! Time settings dialog: system time zone or a city from the curated world
//! list, with live local time and UTC offset previews for every entry.

use leptos::prelude::*;
use rustonos_clock_core::{LocalZone, format_hm};

use crate::i18n::{Locale, tr};
use crate::runtime::RuntimeHandle;
use crate::timezone::{CITIES, ClockZone, ZoneCity, format_utc_offset};

use super::icons::{IconCheck, IconSearch, IconX};
use super::util::use_wall_interval_ms;

fn selected_title(zone_id: Option<&str>, locale: Locale) -> String {
    match zone_id {
        None => tr(locale, "Системный часовой пояс", "System time zone").to_owned(),
        Some(id) => CITIES.iter().find(|entry| entry.id == id).map_or_else(
            || id.to_owned(),
            |entry| format!("{}, {}", entry.city, entry.country.name(locale)),
        ),
    }
}

fn zone_time(zone: &dyn LocalZone, epoch_ms: i64) -> String {
    let parts = zone.local(epoch_ms);
    format_hm(parts.hour, parts.minute)
}

#[component]
pub fn TimeSettingsDialog(runtime: RuntimeHandle, open: RwSignal<bool>) -> impl IntoView {
    let now_wall = use_wall_interval_ms(1_000);
    let locale = move || runtime.active_locale();
    let selected = move || runtime.selected_zone_id();
    let query = RwSignal::new(String::new());
    let search_ref: NodeRef<leptos::html::Input> = NodeRef::new();
    let close = move || open.set(false);

    // As soon as the dialog opens: focus search (keyboard users can type at
    // once) and bring an already selected city into view in the list. Both run
    // once on open; disposed NodeRefs are ignored safely.
    Effect::new(move |_| {
        let initial_zone = untrack(|| runtime.selected_zone_id()).unwrap_or("system");
        leptos::prelude::request_animation_frame(move || {
            // The dialog can be closed and reopened before this frame runs;
            // try_get_untracked returns None instead of panicking on a
            // disposed NodeRef.
            if let Some(input) = untrack(|| search_ref.try_get_untracked()).flatten() {
                let _ = input.focus();
            }
            if let Some(row) = web_sys::window()
                .and_then(|window| window.document())
                .and_then(|document| {
                    document
                        .query_selector(&format!("[data-zone='{initial_zone}']"))
                        .ok()
                        .flatten()
                })
            {
                row.scroll_into_view_with_bool(true);
            }
        });
    });

    let current_zone = move || ClockZone::from_zone_id(selected());
    let current_title = move || selected_title(selected(), locale());
    let current_time = move || zone_time(&current_zone(), now_wall.get());
    let current_offset = move || format_utc_offset(&current_zone(), now_wall.get());

    let system_offset = move || format_utc_offset(&ClockZone::System, now_wall.get());
    let system_time = move || zone_time(&ClockZone::System, now_wall.get());

    // Only query/locale recreate the city rows; live time, offset and selected
    // state are fine-grained closures inside each row, so typing and selection
    // do not rebuild the list or steal focus every second.
    let city_rows = move || {
        let loc = locale();
        let needle = query.get().trim().to_lowercase();
        let visible: Vec<&'static ZoneCity> = CITIES
            .iter()
            .filter(|entry| entry.matches(&needle, loc))
            .collect();
        if visible.is_empty() {
            return view! {
                <div class="clk-zone-empty" role="status">
                    {tr(loc, "Ничего не найдено", "Nothing found")}
                </div>
            }
            .into_any();
        }
        visible
            .into_iter()
            .map(|entry| {
                let zone = ClockZone::from_zone_id(Some(entry.id));
                let is_selected = move || selected() == Some(entry.id);
                view! {
                    <button
                        type="button"
                        class="clk-zone-row"
                        data-zone=entry.id
                        aria-pressed=move || is_selected().to_string()
                        on:click=move |_| runtime.set_timezone(Some(entry.id.to_owned()))
                    >
                        <span class="clk-zone-row-main">
                            <span class="clk-zone-city">{entry.city}</span>
                            <span class="clk-zone-country">
                                {move || entry.country.name(locale())}
                            </span>
                        </span>
                        <span class="clk-zone-row-side">
                            <span class="clk-chip clk-zone-offset">
                                {move || format_utc_offset(&zone, now_wall.get())}
                            </span>
                            <span class="clk-zone-time" dir="ltr">
                                {move || zone_time(&zone, now_wall.get())}
                            </span>
                        </span>
                        <span class="clk-zone-check" aria-hidden="true">
                            {move || {
                                if is_selected() {
                                    view! { <IconCheck /> }.into_any()
                                } else {
                                    ().into_any()
                                }
                            }}
                        </span>
                    </button>
                }
            })
            .collect_view()
            .into_any()
    };

    view! {
        <div class="clk-backdrop clk-settings-backdrop">
            <div
                class="clk-dialog clk-zone-dialog"
                role="dialog"
                aria-modal="true"
                aria-labelledby="clk-time-settings-title"
                tabindex="-1"
                on:keydown=move |event: web_sys::KeyboardEvent| {
                    if event.key() == "Escape" {
                        event.prevent_default();
                        close();
                    }
                }
            >
                <div class="clk-dialog-head">
                    <h3 id="clk-time-settings-title">
                        {move || tr(locale(), "Настройки времени", "Time settings")}
                    </h3>
                    <button
                        type="button"
                        class="clk-btn clk-btn-ghost"
                        aria-label=move || tr(locale(), "Закрыть", "Close")
                        on:click=move |_| close()
                    >
                        <IconX />
                    </button>
                </div>

                <p class="clk-zone-hint">
                    {move || {
                        tr(
                            locale(),
                            "Будильники используют выбранный часовой пояс.",
                            "Alarms use the selected time zone.",
                        )
                    }}
                </p>

                <label class="clk-zone-search">
                    <IconSearch />
                    <input
                        node_ref=search_ref
                        type="search"
                        autocomplete="off"
                        spellcheck="false"
                        placeholder=move || tr(locale(), "Поиск страны или города", "Search country or city")
                        aria-label=move || tr(locale(), "Поиск страны или города", "Search country or city")
                        prop:value=move || query.get()
                        on:input=move |event| query.set(event_target_value(&event))
                    />
                </label>

                <div
                    class="clk-zone-list"
                    role="group"
                    aria-label=move || tr(locale(), "Часовой пояс", "Time zone")
                >
                    <button
                        type="button"
                        class="clk-zone-row clk-zone-system"
                        data-zone="system"
                        aria-pressed=move || selected().is_none().to_string()
                        on:click=move |_| runtime.set_timezone(None)
                    >
                        <span class="clk-zone-row-main">
                            <span class="clk-zone-city">
                                {move || tr(locale(), "Системный часовой пояс", "System time zone")}
                            </span>
                            <span class="clk-zone-country">
                                {move || tr(locale(), "Как на устройстве", "Follow your device time zone")}
                            </span>
                        </span>
                        <span class="clk-zone-row-side">
                            <span class="clk-chip clk-zone-offset">{system_offset}</span>
                            <span class="clk-zone-time" dir="ltr">{system_time}</span>
                        </span>
                        <span class="clk-zone-check" aria-hidden="true">
                            {move || {
                                if selected().is_none() {
                                    view! { <IconCheck /> }.into_any()
                                } else {
                                    ().into_any()
                                }
                            }}
                        </span>
                    </button>
                    {city_rows}
                </div>

                <div class="clk-zone-footer">
                    <div class="clk-zone-footer-info" role="status" aria-live="polite">
                        <span class="clk-zone-footer-name">{current_title}</span>
                        <span class="clk-zone-footer-meta">
                            <span class="clk-chip">{current_offset}</span>
                            <span>
                                {move || format!("{} {}", tr(locale(), "Сейчас", "Now"), current_time())}
                            </span>
                        </span>
                    </div>
                    <button
                        type="button"
                        class="clk-btn clk-btn-primary"
                        on:click=move |_| close()
                    >
                        {move || tr(locale(), "Готово", "Done")}
                    </button>
                </div>
            </div>
        </div>
    }
}
