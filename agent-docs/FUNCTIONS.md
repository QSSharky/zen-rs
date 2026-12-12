# Функции (FUNCTIONS) — описания реализованных модулей

## Индекс архива (token-оптимизация, с B035)
- Ранние модули (без batch-тега) + батчи B005–B027 (исходные строки 1–1046, 149 секций): `archive/FUNCTIONS_modules_early_B005-B027.md`
- Модули батча B033 (исходные строки 8–22, 5 секций, ротация при появлении B035): `archive/FUNCTIONS_modules_B033.md`
- Модули батча B034 (исходные строки 9–13, 2 секции, ротация при появлении B036): `archive/FUNCTIONS_modules_B034.md`
- Модули батча B035 (исходные строки 10–15, 3 секции, ротация при появлении B037): `archive/FUNCTIONS_modules_B035.md`
- Модули батча B036 (исходные строки 11–17, 3 секции, ротация при появлении B038): `archive/FUNCTIONS_modules_B036.md`
- Модули батча B037 (исходные строки 12–17, 3 секции, ротация при появлении B039): `archive/FUNCTIONS_modules_B037.md`
- Модули батча B038 (исходные строки 13–18, 3 секции, ротация при появлении B040): `archive/FUNCTIONS_modules_B038.md`
- Модули батча B039 (исходные строки 14–22, 3 секции, ротация при появлении B041): `archive/FUNCTIONS_modules_B039.md`
- Модули батча B040 (исходные строки 15–23, 3 секции, ротация при появлении B042): `archive/FUNCTIONS_modules_B040.md`
- Модули батча B041 (исходные строки 16–24, 3 секции, ротация при появлении B043): `archive/FUNCTIONS_modules_B041.md`
- Модули батча B042 (исходные строки 17–25, 3 секции, ротация при появлении B044): `archive/FUNCTIONS_modules_B042.md`
- Модули батча B043 (исходные строки 18–26, 3 секции, ротация при появлении B045): `archive/FUNCTIONS_modules_B043.md`
- Модули батча B044 (исходные строки 19–27, 3 секции, ротация при появлении B046): `archive/FUNCTIONS_modules_B044.md`
- Модули батча B045 (исходные строки 20–28, 3 секции, ротация при появлении B047): `archive/FUNCTIONS_modules_B045.md`
- Модули батча B046 (исходные строки 21–28, 3 секции, ротация при появлении B048): `archive/FUNCTIONS_modules_B046.md`
- Модули батча B047 (исходные строки 22–29, 3 секции, ротация при появлении B049): `archive/FUNCTIONS_modules_B047.md`
- Модули батча B048 (исходные строки 23–31, 3 секции, ротация при появлении B050): `archive/FUNCTIONS_modules_B048.md`
- Модули батча B049 (исходные строки 24–32, 3 секции, ротация при появлении B051): `archive/FUNCTIONS_modules_B049.md`
- Модули батча B050 (исходные строки 25–33, 3 секции, ротация при появлении B052): `archive/FUNCTIONS_modules_B050.md`
- Модули батча B051 (исходные строки 26–34, 3 секции, ротация при появлении B053): `archive/FUNCTIONS_modules_B051.md`
- Модули батча B052 (исходные строки 27–35, 3 секции, ротация при появлении B054): `archive/FUNCTIONS_modules_B052.md`
- Модули батча B053 (исходные строки 28–35, 3 секции, ротация при появлении B055): `archive/FUNCTIONS_modules_B053.md`
- Модули батча B054 (исходные строки 29–37, 3 секции, ротация при появлении B056): `archive/FUNCTIONS_modules_B054.md`
- Модули батча B055 (исходные строки 30–38, 3 секции, ротация при появлении B057): `archive/FUNCTIONS_modules_B055.md`
- Модули батча B056 (исходные строки 31–38, 3 секции, ротация при появлении B058): `archive/FUNCTIONS_modules_B056.md`
- Архивы постоянно лежат в `ctx_index`; поиск модулей — через `ctx_search`, архив не читается целиком.
- Правило (GOAL.md §8): здесь остаются последние 2 батча; новые секции дописываются в конец с тегом `(BXXX)`; при появлении третьего батча самый старый переносится в `archive/`.

## Модуль: ZenWindowSync / on_TabAddedToEssentials (B057)
Clean-room `on_TabAddedToEssentials(aEvent)` (`src/zen/sessionstore/ZenWindowSync.sys.mjs:1571-1573`, публичный метод класса `ZenWindowSync`, Q2151; JSDoc нет): `#[must_use] pub fn on_tab_added_to_essentials<T, R>(a_event: T, on_tab_move: impl FnOnce(T) -> R) -> R` (`src/zen/sessionstore/zen_window_sync.rs:138`, существующий carrier AS-IS, module-level функция — precedent B055) — однострочная делегация `return this.on_TabMove(aEvent);` с форвардом результата (вызывающий цепляет `.then()` на `:1548`/`:1564`); `on_TabMove` (`:1532-1535`, Q2148) не портирован → цель делегации инжектится generic-швом, promise-механика host-side; регистрация: EVENTS-массив `:61` ("TabAddedToEssentials", 20 символов); семья: твин `on_TabRemovedFromEssentials` (`:1575-1577`, Q2152) и sibling `on_TabGroupMoved` (`:1739-1741`, observation only); тесты 7/7 (`tests/sessionstore_on_tab_added_to_essentials_tests.rs`).

## Модуль: ZenWindowSync / on_TabRemovedFromEssentials (B057)
Clean-room `on_TabRemovedFromEssentials(aEvent)` (`src/zen/sessionstore/ZenWindowSync.sys.mjs:1575-1577`, публичный метод класса, Q2152; JSDoc нет): `#[must_use] pub fn on_tab_removed_from_essentials<T, R>(a_event: T, on_tab_move: impl FnOnce(T) -> R) -> R` (`src/zen/sessionstore/zen_window_sync.rs:165`, тот же carrier AS-IS) — байт-идентичная делегация `on_TabMove` (Q2148, не портирован), зеркало твина Q2151; регистрация: EVENTS `:62` ("TabRemovedFromEssentials", 24 символа); sibling `on_TabGroupMoved` (`:1739-1741`, observation only) — та же однострочная форма; тесты 7/7 (`tests/sessionstore_on_tab_removed_from_essentials_tests.rs`).

## Модуль: nsZenSettings / windowURL (B057)
Clean-room `get windowURL()` (`src/zen/settings/ZenSettings.sys.mjs:16-18`, геттер класса `nsZenSettings`, Q2165; JSDoc нет): `#[must_use] pub fn window_url() -> 'static str` (`src/zen/settings/lib.rs:97`, существующий carrier initial-import AS-IS) — возвращает private-константу `SETTINGS_WINDOW_URL` (`:11-12`, 73 символа) дословно; consumer `src/zen/tests/settings/head.js:38` (`win.location.href == ZenSettings.windowURL`), константа используется напрямую `:76` (openPreferences, host side); siblings: `windowType` (Q2166, observation only — "Zen:Settings", 12 символов) и геттер `window` (`:26-32`, перечисляет открытые окна настроек); initial-import поле struct'а `ZenSettings.window_url` (`lib.rs:7`/`:14`) несёт тот же литерал — coexistence записана, не унифицирована; тесты 7/7 (`tests/zen_settings_window_url_tests.rs`).

## Модуль: nsZenSettings / windowType (B058)
Clean-room `get windowType()` (`src/zen/settings/ZenSettings.sys.mjs:20-22`, геттер класса `nsZenSettings`, Q2166; JSDoc нет): `#[must_use] pub fn window_type() -> &'static str` (`src/zen/settings/lib.rs:129`, существующий carrier initial-import AS-IS) — возвращает private-константу `SETTINGS_WINDOW_TYPE` (оригинал `:13`, "Zen:Settings", 12 символов) дословно; consumers: `src/zen/tests/settings/browser_settings_window.js:11` (argument) и `head.js:18`/`:27` (`Services.wm.getEnumerator(ZenSettings.windowType)`); siblings: `windowURL` (Q2165, портирован в B057 — distinct literal, 73 символа) и геттер `window` (`:26-32`, перечисляет открытые окна настроек, observation only); initial-import поле struct'а `ZenSettings.window_type` (`lib.rs:8`/`:16`) несёт тот же литерал — coexistence записана, не унифицирована; тесты 7/7 (`tests/zen_settings_window_type_tests.rs`).

## Модуль: ZenSettingsPref / isToggle (B058)
Clean-room `get isToggle()` (`src/zen/settings/ZenSettingsWindow.mjs:38-40`, геттер класса `ZenSettingsPref`, Q2171; JSDoc нет): `#[must_use] pub fn is_toggle(element_local_name: &str) -> bool` (`src/zen/settings/lib.rs:161`) — шов инжектит DOM-значение `this.element.localName` (DOM-чтение host-side, не фабрикуется); сравнение с литералом "moz-toggle" (10 символов): JS `==` двух строк побайтово точно, литерал ASCII → Rust `==` точен; оригинал без null-guard (`element` null бросает — host-side, записано); consumers: `:81`/`:95` (`if (!this.isToggle)` ветки) и `:280` (`pref.isToggle ? "toggle" : "command"` выбор listener'а); siblings класса (observation only): `value` getter (`:42-52`, Services.prefs switch), `value` setter (`:54-70`), `render` (`:72`), `commit` (`:93`); class-форма — деталь host-диспетчера (precedent B055); тесты 7/7 (`tests/zen_settings_is_toggle_tests.rs`).

## Модуль: ZenSettingsFilter / words (B058)
Clean-room `get #words()` (`src/zen/settings/sections/ZenSettingsFilter.mjs:52-54`, приватный геттер класса `ZenSettingsFilter`, Q2212; JSDoc нет): `#[must_use] pub fn words(input_value: &str, lower: impl FnOnce(&str) -> String) -> Vec<String>` (`src/zen/settings/lib.rs:234`) — цепочка из трёх шагов: DOM-чтение `#input.value` (`:16`, host-side) инжектится параметром `input_value`; `toLowerCase()` — шов движковой семантики (V8-улики: contextual final sigma; Rust `to_lowercase` — simple mapping; SpiderMonkey локально недоступен — не фабрикуем); spec-level `split(/\s+/)` + `filter(Boolean)` портированы точно: private `is_js_whitespace` (`:174`, точное ES-множество; расхождения с Rust `char::is_whitespace` на U+0085/U+FEFF записаны) + per-char split + non-empty filter = та же последовательность токенов; consumers: `#onInput` (`:67-68`, `:87`) и `#filter` (`:96-132`, сопоставление токенов с метками pane); тесты 7/7 (`tests/zen_settings_words_tests.rs`, включая исчерпывающий домен 259 строк против независимого эталона).
