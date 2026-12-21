<div align="center">
  <img src="assets/banner.png" alt="Ruston Clock - стеклянный баннер" width="100%" />
</div>

<p align="center">
  <a href="README.md">English</a> · <strong>Русский</strong>
</p>

<p align="center">
  <img src="https://readme-typing-svg.demolab.com?font=Inter&weight=600&size=19&pause=1400&color=FFA476&center=true&vCenter=true&width=760&lines=%D0%A7%D0%B0%D1%81%D1%8B%2C%20%D1%82%D0%B0%D0%B9%D0%BC%D0%B5%D1%80%2C%20%D1%81%D0%B5%D0%BA%D1%83%D0%BD%D0%B4%D0%BE%D0%BC%D0%B5%D1%80%20%D0%B8%20%D0%B1%D1%83%D0%B4%D0%B8%D0%BB%D1%8C%D0%BD%D0%B8%D0%BA%D0%B8.;Rust%2C%20Leptos%20%D0%B8%20WebAssembly.;11%20%D1%8F%D0%B7%D1%8B%D0%BA%D0%BE%D0%B2.%20%D0%A7%D0%B0%D1%81%D0%BE%D0%B2%D1%8B%D0%B5%20%D0%BF%D0%BE%D1%8F%D1%81%D0%B0%20IANA%20%D1%81%20DST.;%D0%9A%D0%B0%D0%B6%D0%B4%D0%B0%D1%8F%20%D1%81%D0%B5%D0%BA%D1%83%D0%BD%D0%B4%D0%B0%20%E2%80%94%20%D0%BD%D0%B0%D0%B3%D0%BB%D1%8F%D0%B4%D0%BD%D0%BE." alt="Typing SVG" />
</p>

<p align="center">
  <a href="https://github.com/Mentetiq/ruston-clock/releases/latest"><img src="https://img.shields.io/badge/release-v0.1.0-252335?style=for-the-badge&logo=github&logoColor=FFA476" alt="Последний релиз" /></a>
  <img src="https://img.shields.io/badge/platform-Web_%7C_WASM_%7C_RustonOS-252335?style=for-the-badge&logo=webassembly&logoColor=72D9FF" alt="Web, WASM, RustonOS" />
  <img src="https://img.shields.io/badge/Rust-1.85+-252335?style=for-the-badge&logo=rust&logoColor=FFA476" alt="Rust 1.85+" />
  <img src="https://img.shields.io/badge/Leptos-0.8-252335?style=for-the-badge&logoColor=FFD27D" alt="Leptos 0.8" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-252335?style=for-the-badge&logo=opensourceinitiative&logoColor=D7A1FF" alt="Лицензия MIT" /></a>
</p>

## { О проекте }

**Ruston Clock** - приложение часов, таймера, секундомера и будильников для RustonOS от [Mentetiq](https://github.com/Mentetiq): интерфейс написан на Rust с [Leptos](https://leptos.dev/) и скомпилирован в WebAssembly, а вся логика времени вынесена в отдельный чистый Rust-крейт без браузерных зависимостей. Работает внутри оболочки RustonOS и как самостоятельная стеклянная страница без этапа сборки.

- **Одно окно, четыре инструмента** - аналоговые и цифровые часы, таймер до `99:59:59`, секундомер с кругами и повторяющиеся будильники в одной плоской стеклянной панели с четырьмя вкладками.
- **Таймер, который не плывёт** - отсчёт идёт от абсолютного дедлайна, поэтому throttling вкладки и сон компьютера его не замедляют; круговой прогресс, быстрые пресеты (1 / 5 / 10 / 25 мин) и полноэкранный экран «Время вышло».
- **Будильники, которые знают календарь** - разовые и повторяющиеся по дням недели, подписи, подсказка о следующем срабатывании, «Отложить на 5 минут», очередь одновременных сигналов и сводка пропущенных.
- **Часовые пояса по-честному** - системный пояс или один из 34 городов в 26 странах, от UTC−10 до UTC+14, включая получасовые и четвертьчасовые пояса; летнее время берётся из встроенной базы IANA (`chrono-tz`).
- **Интерфейс, который ощущается нативным** - плоская стеклянная оболочка без «окна в окне», светлая и тёмная темы, три акцента, 11 языков включая арабский с RTL, управление с клавиатуры, поддержка скринридеров и `prefers-reduced-motion`.
- **Интеграция с RustonOS** - тонкий React-адаптер монтирует WASM-представление в оболочку и следует её локали; когда будильник или таймер срабатывает при закрытом окне Clock, рантайм отправляет событие `rustonos:clock-attention`, и оболочка открывает окно Clock.

## { Скриншоты }

<p align="center">
  <img src="assets/screenshot-main.png" alt="Главное окно Ruston Clock - аналоговые и цифровые часы" width="100%" />
</p>

<p align="center">
  <img src="assets/screenshot-timer.png" alt="Таймер - обратный отсчёт 45 секунд с круговым прогрессом" width="49%" />
  <img src="assets/screenshot-stopwatch.png" alt="Секундомер - круги с лучшим и худшим результатом" width="49%" />
</p>

<p align="center">
  <img src="assets/screenshot-alarms.png" alt="Будильники - разовые и по дням недели" width="49%" />
  <img src="assets/screenshot-timezones.png" alt="Настройки времени - поиск по 34 городам с местным временем" width="49%" />
</p>

## { Возможности }

| Область | Что умеет |
| :--- | :--- |
| **Часы** | Аналоговый циферблат с плавной секундной стрелкой, крупное цифровое время с отдельными секундами, локализованные дата и день недели, смещение UTC и выбранный часовой пояс; 24-часовой формат. |
| **Таймер** | До `99:59:59`, быстрые пресеты 1 / 5 / 10 / 25 мин, старт, пауза, продолжение, сброс и перезапуск, круговой прогресс; идёт от абсолютного дедлайна и переживает throttling вкладки и сон. |
| **Секундомер** | Монотонный отсчёт через `performance.now()`, круги с временем круга и общим временем, автоматические отметки **Лучший** и **Худший**, сброс в ноль. |
| **Будильники** | Разовые или по дням недели, необязательная подпись, переключатель вкл/выкл, подсказка о следующем звонке («завтра в 07:30 через 13 ч 17 мин»), «Отложить на 5 минут», очередь одновременных сигналов и уведомления о пропущенных. |
| **Фоновый движок** | Продолжает работать при закрытом окне Clock в оболочке RustonOS: ядро возвращает эффекты, рантайм отправляет событие `rustonos:clock-attention`, и оболочка открывает окно Clock для будильника или таймера. Экран звонка показывает подпись и время, звук синтезируется через Web Audio, а если браузер заблокировал аудио - есть явная кнопка **Включить звук**. |
| **Настройки времени** | Системный часовой пояс или список из 34 городов в 26 странах (от Гонолулу до Киритимати), поиск по городу, стране, IANA-идентификатору и национальным вариантам названий, живое местное время для каждого города; выбор сохраняется локально. |
| **Языки** | 11 языков: русский, английский, немецкий, французский, испанский, португальский (Бразилия), польский, турецкий, китайский (упрощённый), японский и арабский с RTL. Определяется по `navigator.languages`, переключается на лету; локализованы даты, дни недели, повторения, относительное время, ошибки и экран звонка. |
| **Интерфейс** | Стеклянная оболочка со светлой и тёмной темами, акценты коралл / циан / сирень, управление с клавиатуры, ARIA-атрибуты и live-регионы, `prefers-reduced-motion`; масштабируется от узкого мобильного окна до полного экрана. |

## { Настройки времени }

| Параметр | Поведение |
| :--- | :--- |
| **Системный часовой пояс** | Следует за часовым поясом устройства из браузера; показывается текущее смещение UTC. |
| **Город** | 34 города в 26 странах: Гонолулу, Лос-Анджелес, Денвер, Мехико, Чикаго, Нью-Йорк, Торонто, Сент-Джонс, Сан-Паулу, Буэнос-Айрес, Лиссабон, Лондон, Париж, Берлин, Мадрид, Варшава, Лагос, Каир, Йоханнесбург, Найроби, Стамбул, Москва, Дубай, Нью-Дели, Катманду, Бангкок, Шанхай, Токио, Перт, Аделаида, Сидней, Владивосток, Окленд, Киритимати. |
| **DST и смещения** | Считаются через `chrono-tz` (база IANA), включая получасовые (Нью-Дели, Аделаида) и четвертьчасовые (Катманду) пояса; выбранный пояс задаёт часы, дату, подсказки будильников, экран звонка и фоновый планировщик. |
| **Хранение** | Настройка пояса: `localStorage["rustonos.clock.settings.v1"]`. Таймер и будильники: `localStorage["rustonos.clock.v1"]`; запущенный таймер сохраняет абсолютный дедлайн между перезагрузками. |

## { Демо и загрузка }

Готовая WASM-сборка уже лежит в `src/clock-wasm/`, поэтому для самостоятельного демо не нужны ни Rust, ни Node.js:

```bash
python -m http.server 8080
# открыть http://localhost:8080/
```

`index.html` монтирует Rust-приложение в демо-окно и добавляет выбор языка (11 языков), переключатель светлой/тёмной темы и три акцента. WASM-файл загружается по HTTP, поэтому `file://` не подойдёт - используйте любой статический сервер.

Готовый архив демо лежит в **[Releases](https://github.com/Mentetiq/ruston-clock/releases/latest)**:

- **`ruston-clock-0.1.0-demo.zip`** - `index.html`, скомпилированный WASM-модуль, стили и документация; распакуйте, раздайте папку по HTTP и откройте.
- **Исходники** - `ruston-clock-0.1.0.zip` / `.tar.gz`, которые GitHub генерирует из тега `v0.1.0`.

Подписи будильников и выбранный пояс остаются в `localStorage` вашего браузера - демо ничего не отправляет на сервер.

## { Сборка }

Нужны: Rust stable (edition 2024, `rust-version = 1.85`) с целью `wasm32-unknown-unknown`, [wasm-pack](https://rustwasm.github.io/wasm-pack/) и Node.js 20+ только для запуска скрипта сборки.

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack        # если ещё не установлен

# тесты на хосте (браузер не нужен)
cargo test -p rustonos-clock-core
cargo test -p rustonos-clock-app --lib
cargo clippy -p rustonos-clock-core -p rustonos-clock-app --all-targets -- -D warnings
cargo fmt --all --check

# пересборка WASM и обновление src/clock-wasm/
node scripts/build-clock.mjs          # release + wasm-opt
node scripts/build-clock.mjs --no-opt # без wasm-opt, если он недоступен
```

`scripts/build-clock.mjs` собирает `crates/clock-app` под цель `web` в release-режиме, прогоняет `wasm-opt` и копирует `clock.js`, `clock.d.ts` и `clock_bg.wasm` в `src/clock-wasm/`. CI запускает форматирование, clippy, оба набора тестов и release-сборку под `wasm32-unknown-unknown` на Windows, Linux и macOS, а также упаковывает архив демо.

Баннер - это `scripts/banner.html`; после правок отрендерьте его в 1200×380 с масштабом 2× в `assets/banner.png` (2400×760).

## { Стек }

<p align="center">
  <img src="https://img.shields.io/badge/Rust-252335?style=for-the-badge&logo=rust&logoColor=FFA476" alt="Rust" />
  <img src="https://img.shields.io/badge/Leptos-252335?style=for-the-badge&logoColor=FFD27D" alt="Leptos" />
  <img src="https://img.shields.io/badge/WebAssembly-252335?style=for-the-badge&logo=webassembly&logoColor=72D9FF" alt="WebAssembly" />
  <img src="https://img.shields.io/badge/chrono--tz-252335?style=for-the-badge&logoColor=72DFAA" alt="chrono-tz" />
  <br />
  <img src="https://img.shields.io/badge/wasm--bindgen-252335?style=for-the-badge&logoColor=D7A1FF" alt="wasm-bindgen" />
  <img src="https://img.shields.io/badge/Web_Audio-252335?style=for-the-badge&logoColor=FF8A5B" alt="Web Audio" />
  <img src="https://img.shields.io/badge/localStorage-252335?style=for-the-badge&logoColor=72D9FF" alt="localStorage" />
  <img src="https://img.shields.io/badge/IANA_tzdb-252335?style=for-the-badge&logoColor=FFD27D" alt="База часовых поясов IANA" />
</p>

<details>
<summary><b>Структура репозитория</b></summary>

```
crates/
  clock-core/     чистая логика времени на Rust: гражданское время и LocalZone, таймер, секундомер, будильники, движок, форматирование
  clock-app/      интерфейс на Leptos и браузерный рантайм
    src/ui/       вкладки часов, таймера, секундомера, будильников и настроек времени, style.css
    src/i18n.rs   11 языков: строки, даты, дни недели, относительное время, ошибки, экран звонка
    src/timezone.rs  34 города в 26 странах, перечисление Country, ключевые слова для поиска
    src/runtime.rs   планировщик, localStorage, звонок Web Audio, события внимания
    src/lib.rs    экспорт wasm-bindgen: mount_clock, close_clock_window, set_clock_locale, set_clock_timezone, start_clock_runtime
src/
  clock-wasm/     сгенерированная обвязка wasm-bindgen: clock.js, clock.d.ts, clock_bg.wasm
  clock/          тонкий React-адаптер для оболочки RustonOS (ClockApp.tsx, runtime.ts)
assets/           баннер, иконка приложения, скриншоты
scripts/          build-clock.mjs (wasm-pack + wasm-opt), banner.html
index.html        автономная демо-страница: монтирует WASM-приложение, переключатели языка/темы/акцента
Cargo.toml        workspace: clock-core + clock-app (edition 2024, rust-version 1.85)
package.json      ярлык npm run build:clock
.github/workflows/build.yml   fmt, clippy, тесты, сборка WASM и упаковка демо в CI
```

</details>

Ядро ничего не знает о браузере: `Engine::dispatch` и `Engine::tick` получают текущее время и возвращают эффекты (`Persist`, `RingStarted`, `Missed`), а рантайм выполняет их через `localStorage`, Web Audio и события для оболочки. Часовые пояса реализуют трейт `LocalZone`: системный пояс использует JavaScript `Date`, выбранный город - `chrono-tz`, поэтому переходы на летнее время и неоднозначные часы обрабатываются корректно. WASM-модуль рендерится через [Leptos](https://leptos.dev/) (CSR).

## { Безопасность и ограничения }

- **Никакой сети, секретов и телеметрии.** Приложение полностью локальное: WASM-модуль не делает сетевых запросов, не содержит API-ключей и токенов и ничего никуда не отправляет. В репозитории нет секретов и личных данных; `src/clock-wasm/` воспроизводится из исходников командой `node scripts/build-clock.mjs`.
- **Состояние хранится в `localStorage` обычным JSON.** Таймер и будильники лежат под `rustonos.clock.v1`, настройка пояса - под `rustonos.clock.settings.v1`; подписи и время доступны скриптам того же origin - это ожидаемо для локального приложения, поэтому не кладите секреты в подписи будильников.
- **Звуку нужен жест пользователя после перезагрузки.** Браузеры приостанавливают Web Audio до первого взаимодействия со страницей; экран звонка показывает явную кнопку **Включить звук**, если звук всё ещё заблокирован.
- **Честные ограничения:** таймер и будильники звонят, пока открыта страница (или загружена оболочка RustonOS с Clock) - фонового демона ОС нет, и при выключенном браузере или компьютере ничего не сработает. Будильники, опоздавшие больше чем на 2 минуты, отмечаются как пропущенные, а не звонят; отложить можно ровно на 5 минут. Секундомер после перезагрузки начинается заново, таймер и будильники восстанавливаются. Отсчёт таймера и будильников привязан к настенным меткам времени, поэтому корректно переживает сон и throttling вкладки. Одновременно показывается один выбранный часовой пояс; база IANA приходит из `chrono-tz`.
- **Лицензии третьих сторон:** Leptos, wasm-bindgen, js-sys, web-sys, serde, serde_json, chrono и chrono-tz - MIT / Apache-2.0; база часовых поясов IANA через `chrono-tz`; код проекта - MIT.

## { Ссылки }

- **Автор** - [Ярослав (synt2x)](https://github.com/synt2x)
- **Организация** - [@Mentetiq](https://github.com/Mentetiq)
- **Релизы** - [Mentetiq/ruston-clock/releases](https://github.com/Mentetiq/ruston-clock/releases)
- **English page** - [README.md](README.md)
- **Лицензия** - [MIT](LICENSE)

---

<p align="center">
  <sub>{ Ruston Clock — чистое время на Rust для RustonOS — маленькие инструменты, видимый результат. }</sub>
</p>
