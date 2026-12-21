use leptos::prelude::*;
use rustonos_clock_core::{dial_angles, format_clock};

use crate::i18n::{format_long_date, tr};
use crate::runtime::RuntimeHandle;
use crate::timezone::CITIES;

use super::util::use_frame_wall_ms;

#[component]
pub fn ClockTab(runtime: RuntimeHandle) -> impl IntoView {
    let now = use_frame_wall_ms();
    let locale = move || runtime.active_locale();
    let parts = move || runtime.local(now.get() as i64);

    let main_time = move || {
        let p = parts();
        format!("{:02}:{:02}", p.hour, p.minute)
    };
    let seconds = move || format!(":{:02}", parts().second);
    let full_time = move || format_clock(&parts(), true);
    let date_text = move || format_long_date(parts().date, locale());
    let angles = move || dial_angles(&parts());
    // System zone shows just the offset; a manually chosen city shows
    // "Tokyo · UTC+09:00" so the active zone is visible without opening Settings.
    let zone_chip = move || {
        let offset = runtime.offset_label(now.get() as i64);
        match runtime
            .selected_zone_id()
            .and_then(|id| CITIES.iter().find(|entry| entry.id == id))
        {
            Some(entry) => format!("{} · {offset}", entry.city),
            None => offset,
        }
    };

    // 60 minute ticks; every fifth one is longer. Built once, rotated with SVG.
    let ticks = (0..60)
        .map(|index| {
            let major = index % 5 == 0;
            let angle = index * 6;
            let (y1, y2) = if major { (14.0, 27.0) } else { (18.5, 24.5) };
            view! {
                <line
                    class=if major { "clk-tick clk-tick-major" } else { "clk-tick" }
                    x1="110"
                    y1=y1
                    x2="110"
                    y2=y2
                    transform=format!("rotate({angle} 110 110)")
                />
            }
        })
        .collect_view();

    view! {
        <section
            class="clk-panel clk-clock"
            aria-label=move || tr(locale(), "Часы", "Clock")
        >
            <div class="clk-dial-wrap">
                <svg
                    class="clk-dial"
                    viewBox="0 0 220 220"
                    role="img"
                    aria-label=move || format!("{} · {}", full_time(), date_text())
                >
                    <circle class="clk-dial-ring" cx="110" cy="110" r="104" />
                    {ticks}
                    <line
                        class="clk-hand clk-hand-hour"
                        x1="110"
                        y1="118"
                        x2="110"
                        y2="62"
                        transform=move || format!("rotate({:.3} 110 110)", angles().hour)
                    />
                    <line
                        class="clk-hand clk-hand-minute"
                        x1="110"
                        y1="121"
                        x2="110"
                        y2="42"
                        transform=move || format!("rotate({:.3} 110 110)", angles().minute)
                    />
                    <line
                        class="clk-hand clk-hand-second"
                        x1="110"
                        y1="128"
                        x2="110"
                        y2="30"
                        transform=move || format!("rotate({:.3} 110 110)", angles().second)
                    />
                    <circle class="clk-hand-pin" cx="110" cy="110" r="6.5" />
                    <circle class="clk-hand-cap" cx="110" cy="110" r="3" />
                </svg>
            </div>
            <div class="clk-clock-info">
                <span class="clk-eyebrow">
                    {move || tr(locale(), "Местное время", "Local time")}
                </span>
                <div class="clk-digital" dir="ltr" aria-hidden="true">
                    <span>{main_time}</span>
                    <span class="clk-seconds">{seconds}</span>
                </div>
                <div class="clk-date">{date_text}</div>
                <div class="clk-clock-chips">
                    <span class="clk-chip" dir="ltr">{zone_chip}</span>
                    <span class="clk-chip">
                        {move || tr(locale(), "24-часовой формат", "24-hour clock")}
                    </span>
                </div>
            </div>
        </section>
    }
}
