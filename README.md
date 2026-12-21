<div align="center">
  <img src="assets/banner.png" alt="Ruston Clock - glass banner" width="100%" />
</div>

<p align="center">
  <strong>English</strong> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <img src="https://readme-typing-svg.demolab.com?font=Inter&weight=600&size=19&pause=1400&color=FFA476&center=true&vCenter=true&width=760&lines=Clock%2C%20timer%2C%20stopwatch%20and%20alarms.;Rust%2C%20Leptos%20and%20WebAssembly.;11%20languages.%20IANA%20time%20zones%20with%20DST.;Every%20second%2C%20visible." alt="Typing SVG" />
</p>

<p align="center">
  <a href="https://github.com/Mentetiq/ruston-clock/releases/latest"><img src="https://img.shields.io/badge/release-v0.1.0-252335?style=for-the-badge&logo=github&logoColor=FFA476" alt="Latest release" /></a>
  <img src="https://img.shields.io/badge/platform-Web_%7C_WASM_%7C_RustonOS-252335?style=for-the-badge&logo=webassembly&logoColor=72D9FF" alt="Web, WASM, RustonOS" />
  <img src="https://img.shields.io/badge/Rust-1.85+-252335?style=for-the-badge&logo=rust&logoColor=FFA476" alt="Rust 1.85+" />
  <img src="https://img.shields.io/badge/Leptos-0.8-252335?style=for-the-badge&logoColor=FFD27D" alt="Leptos 0.8" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-252335?style=for-the-badge&logo=opensourceinitiative&logoColor=D7A1FF" alt="MIT License" /></a>
</p>

## { About }

**Ruston Clock** is the clock, timer, stopwatch and alarms app for RustonOS from [Mentetiq](https://github.com/Mentetiq): the interface is written in Rust with [Leptos](https://leptos.dev/) and compiled to WebAssembly, and all time logic lives in a separate pure-Rust core crate with no browser dependencies. It runs inside the RustonOS shell and as a standalone glass page with zero build step.

- **One window, four tools** - an analog and digital clock, a timer up to `99:59:59`, a lap stopwatch and recurring alarms in a single flat glass panel with four tabs.
- **Timers that do not drift** - countdowns run from an absolute deadline, so tab throttling and computer sleep do not slow them down; circular progress, quick presets (1 / 5 / 10 / 25 min) and a full "Time is up" state.
- **Alarms that know the calendar** - one-time or weekday repeats, labels, next-ring hints, snooze for 5 minutes, a queue of simultaneous rings and a missed-alarm summary.
- **Time zones done properly** - follow the system zone or pick one of 34 cities in 26 countries, from UTC-10 to UTC+14 including half-hour and quarter-hour zones; DST is resolved from the bundled IANA database (`chrono-tz`).
- **A UI that feels native** - flat glass shell without a window-in-a-window, light and dark themes, three accents, 11 languages including RTL Arabic, keyboard and screen-reader support, `prefers-reduced-motion`.
- **RustonOS integration** - a thin React adapter mounts the WASM view into the shell and follows the shell locale; when an alarm or timer fires while the Clock window is closed, the runtime emits `rustonos:clock-attention` and the shell opens the Clock window.

## { Screenshots }

<p align="center">
  <img src="assets/screenshot-main.png" alt="Ruston Clock main window - analog and digital clock" width="100%" />
</p>

<p align="center">
  <img src="assets/screenshot-timer.png" alt="Timer - 45 second countdown with progress ring" width="49%" />
  <img src="assets/screenshot-stopwatch.png" alt="Stopwatch - laps with best and slowest marks" width="49%" />
</p>

<p align="center">
  <img src="assets/screenshot-alarms.png" alt="Alarms - one-time and weekday alarms" width="49%" />
  <img src="assets/screenshot-timezones.png" alt="Time settings - search over 34 cities with live local time" width="49%" />
</p>

## { Features }

| Area | What it does |
| :--- | :--- |
| **Clock** | Analog dial with a smooth sweep second hand, large digital time with separate seconds, localized date and weekday, UTC offset and the selected time zone; 24-hour clock. |
| **Timer** | Up to `99:59:59`, quick presets 1 / 5 / 10 / 25 min, start, pause, resume, reset and restart, circular progress ring; runs from an absolute deadline so it survives tab throttling and sleep. |
| **Stopwatch** | Monotonic timing via `performance.now()`, laps with split and total time, automatic **Best** and **Slowest** lap badges, reset to zero. |
| **Alarms** | One-time or weekday repeats, optional label, enable/disable switch, next-ring hint ("tomorrow at 07:30 in 13 h 17 min"), snooze for 5 minutes, a queue of simultaneous rings and missed-alarm notices. |
| **Background engine** | Keeps running while the Clock window is closed in the RustonOS shell: the core emits effects, the runtime raises `rustonos:clock-attention` and the shell opens the Clock window for an alarm or timer. The ring screen shows the label and time, with a synthesized Web Audio chime and an explicit **Enable sound** button when the browser blocks audio. |
| **Time settings** | System time zone or a curated list of 34 cities in 26 countries (from Honolulu to Kiritimati), search by city, country, IANA identifier and national variants, live local time for every city; selection is saved locally. |
| **Languages** | 11 languages: Русский, English, Deutsch, Français, Español, Português (Brasil), Polski, Türkçe, 简体中文, 日本語 and العربية with RTL. Auto-detected from `navigator.languages`, switchable live; dates, weekdays, repeats, relative time, errors and the ring screen are localized. |
| **Interface** | Glass shell with dark and light themes, coral / cyan / lilac accents, keyboard operation, ARIA labels and live regions, `prefers-reduced-motion`; scales from a narrow mobile window to full screen. |

## { Time settings }

| Option | Behaviour |
| :--- | :--- |
| **System time zone** | Follows the device time zone reported by the browser; shown with the current UTC offset. |
| **City** | 34 cities in 26 countries: Honolulu, Los Angeles, Denver, Mexico City, Chicago, New York, Toronto, St. John's, São Paulo, Buenos Aires, Lisbon, London, Paris, Berlin, Madrid, Warsaw, Lagos, Cairo, Johannesburg, Nairobi, Istanbul, Moscow, Dubai, New Delhi, Kathmandu, Bangkok, Shanghai, Tokyo, Perth, Adelaide, Sydney, Vladivostok, Auckland, Kiritimati. |
| **DST & offsets** | Resolved through `chrono-tz` (IANA database), including half-hour (New Delhi, Adelaide) and quarter-hour (Kathmandu) zones; the selected zone drives the clock, date, alarm hints, ring screen and background scheduler. |
| **Storage** | Time zone preference: `localStorage["rustonos.clock.settings.v1"]`. Timer and alarms: `localStorage["rustonos.clock.v1"]`; a running countdown keeps its absolute deadline across reloads. |

## { Demo & download }

The prebuilt WASM already lives in `src/clock-wasm/`, so the standalone demo needs neither Rust nor Node.js:

```bash
python -m http.server 8080
# open http://localhost:8080/
```

`index.html` mounts the Rust app in a demo window and adds a language selector (11 languages), a light/dark switch and three accent colors. The WASM file is loaded over HTTP, so `file://` will not work - use any static server.

Grab the packaged demo from **[Releases](https://github.com/Mentetiq/ruston-clock/releases/latest)**:

- **`ruston-clock-0.1.0-demo.zip`** - `index.html`, the compiled WASM module, styles and docs; unzip, serve the folder over HTTP and open it.
- **Source** - `ruston-clock-0.1.0.zip` / `.tar.gz` generated by GitHub from the `v0.1.0` tag.

Your alarm labels and time-zone choice stay in your browser's `localStorage` - the demo sends nothing to any server.

## { Build }

Needed: Rust stable (edition 2024, `rust-version = 1.85`) with the `wasm32-unknown-unknown` target, [wasm-pack](https://rustwasm.github.io/wasm-pack/), and Node.js 20+ only to run the build script.

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack        # if not installed yet

# tests on the host (no browser needed)
cargo test -p rustonos-clock-core
cargo test -p rustonos-clock-app --lib
cargo clippy -p rustonos-clock-core -p rustonos-clock-app --all-targets -- -D warnings
cargo fmt --all --check

# rebuild WASM and refresh src/clock-wasm/
node scripts/build-clock.mjs          # release + wasm-opt
node scripts/build-clock.mjs --no-opt # skip wasm-opt when it cannot be downloaded
```

`scripts/build-clock.mjs` builds `crates/clock-app` for the `web` target in release mode, runs `wasm-opt` and copies `clock.js`, `clock.d.ts` and `clock_bg.wasm` into `src/clock-wasm/`. CI runs formatting, clippy, both test suites and a `wasm32-unknown-unknown` release build on Windows, Linux and macOS, and packages the demo zip.

The banner is `scripts/banner.html`; after editing it, render it at 1200×380 with a 2× device scale into `assets/banner.png` (2400×760).

## { Stack }

<p align="center">
  <img src="https://img.shields.io/badge/Rust-252335?style=for-the-badge&logo=rust&logoColor=FFA476" alt="Rust" />
  <img src="https://img.shields.io/badge/Leptos-252335?style=for-the-badge&logoColor=FFD27D" alt="Leptos" />
  <img src="https://img.shields.io/badge/WebAssembly-252335?style=for-the-badge&logo=webassembly&logoColor=72D9FF" alt="WebAssembly" />
  <img src="https://img.shields.io/badge/chrono--tz-252335?style=for-the-badge&logoColor=72DFAA" alt="chrono-tz" />
  <br />
  <img src="https://img.shields.io/badge/wasm--bindgen-252335?style=for-the-badge&logoColor=D7A1FF" alt="wasm-bindgen" />
  <img src="https://img.shields.io/badge/Web_Audio-252335?style=for-the-badge&logoColor=FF8A5B" alt="Web Audio" />
  <img src="https://img.shields.io/badge/localStorage-252335?style=for-the-badge&logoColor=72D9FF" alt="localStorage" />
  <img src="https://img.shields.io/badge/IANA_tzdb-252335?style=for-the-badge&logoColor=FFD27D" alt="IANA time zone database" />
</p>

<details>
<summary><b>Repository layout</b></summary>

```
crates/
  clock-core/     pure-Rust time logic: civil time and LocalZone, timer, stopwatch, alarms, engine, formatting
  clock-app/      Leptos UI and browser runtime
    src/ui/       clock, timer, stopwatch, alarms and time-settings tabs, style.css
    src/i18n.rs   11 languages: strings, dates, weekdays, relative time, errors, ring screen
    src/timezone.rs  34 cities in 26 countries, Country enum, search keywords
    src/runtime.rs   scheduler, localStorage, Web Audio chime, attention events
    src/lib.rs    wasm-bindgen exports: mount_clock, close_clock_window, set_clock_locale, set_clock_timezone, start_clock_runtime
src/
  clock-wasm/     generated wasm-bindgen glue: clock.js, clock.d.ts, clock_bg.wasm
  clock/          thin React adapter for the RustonOS shell (ClockApp.tsx, runtime.ts)
assets/           banner, app icon, screenshots
scripts/          build-clock.mjs (wasm-pack + wasm-opt), banner.html
index.html        standalone demo page: mounts the WASM app, locale/theme/accent controls
Cargo.toml        workspace: clock-core + clock-app (edition 2024, rust-version 1.85)
package.json      npm run build:clock shortcut
.github/workflows/build.yml   fmt, clippy, tests, wasm build and demo packaging in CI
```

</details>

The core knows nothing about the browser: `Engine::dispatch` and `Engine::tick` receive the current time and return effects (`Persist`, `RingStarted`, `Missed`), and the runtime executes them through `localStorage`, Web Audio and shell events. Time zones implement the `LocalZone` trait: the system zone uses JavaScript `Date`, while a chosen city uses `chrono-tz`, so DST transitions and ambiguous hours are handled correctly. The WASM module is rendered by [Leptos](https://leptos.dev/) (CSR).

## { Security & limits }

- **No network, no secrets, no telemetry.** The app is fully local: the WASM module makes no network requests, contains no API keys or tokens and sends nothing anywhere. The repository ships no secrets or personal data; `src/clock-wasm/` is reproducible from source with `node scripts/build-clock.mjs`.
- **State stays in `localStorage` as plain JSON.** Timer and alarms live under `rustonos.clock.v1`, the time-zone preference under `rustonos.clock.settings.v1`; labels and times are readable by scripts on the same origin - expected for a local-first app, so do not put secrets into alarm labels.
- **Sound needs a user gesture after a reload.** Browsers suspend Web Audio until the page is interacted with; the ring screen shows an explicit **Enable sound** button when audio is still blocked.
- **Honest limitations:** timers and alarms ring while the page (or the RustonOS shell with Clock loaded) is running - there is no OS-level background daemon and nothing rings while the browser or computer is off. Alarms more than 2 minutes late are reported as missed instead of ringing; snooze is fixed at 5 minutes. The stopwatch resets on reload, while timers and alarms are restored. Countdowns and alarms are anchored to wall-clock timestamps, so they resume correctly after sleep and tab throttling. One selected time zone is shown at a time; the IANA database comes from `chrono-tz`.
- **Third-party licenses:** Leptos, wasm-bindgen, js-sys, web-sys, serde, serde_json, chrono and chrono-tz - MIT / Apache-2.0; IANA time-zone database via `chrono-tz`; project code - MIT.

## { Links }

- **Author** - [Yaroslav (synt2x)](https://github.com/synt2x)
- **Organization** - [@Mentetiq](https://github.com/Mentetiq)
- **Releases** - [Mentetiq/ruston-clock/releases](https://github.com/Mentetiq/ruston-clock/releases)
- **Русская страница** - [README.ru.md](README.ru.md)
- **License** - [MIT](LICENSE)

---

<p align="center">
  <sub>{ Ruston Clock — pure-Rust timepiece for RustonOS — small tools, visible results. }</sub>
</p>
