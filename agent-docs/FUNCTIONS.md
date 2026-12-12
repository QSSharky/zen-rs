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
- Модули батча B057 (исходные строки 32–39, 3 секции, ротация при появлении B059): `archive/FUNCTIONS_modules_B057.md`
- Архивы постоянно лежат в `ctx_index`; поиск модулей — через `ctx_search`, архив не читается целиком.
- Правило (GOAL.md §8): здесь остаются последние 2 батча; новые секции дописываются в конец с тегом `(BXXX)`; при появлении третьего батча самый старый переносится в `archive/`.

## Модуль: nsZenSettings / windowType (B058)
Clean-room `get windowType()` (`src/zen/settings/ZenSettings.sys.mjs:20-22`, геттер класса `nsZenSettings`, Q2166; JSDoc нет): `#[must_use] pub fn window_type() -> &'static str` (`src/zen/settings/lib.rs:129`, существующий carrier initial-import AS-IS) — возвращает private-константу `SETTINGS_WINDOW_TYPE` (оригинал `:13`, "Zen:Settings", 12 символов) дословно; consumers: `src/zen/tests/settings/browser_settings_window.js:11` (argument) и `head.js:18`/`:27` (`Services.wm.getEnumerator(ZenSettings.windowType)`); siblings: `windowURL` (Q2165, портирован в B057 — distinct literal, 73 символа) и геттер `window` (`:26-32`, перечисляет открытые окна настроек, observation only); initial-import поле struct'а `ZenSettings.window_type` (`lib.rs:8`/`:16`) несёт тот же литерал — coexistence записана, не унифицирована; тесты 7/7 (`tests/zen_settings_window_type_tests.rs`).

## Модуль: ZenSettingsPref / isToggle (B058)
Clean-room `get isToggle()` (`src/zen/settings/ZenSettingsWindow.mjs:38-40`, геттер класса `ZenSettingsPref`, Q2171; JSDoc нет): `#[must_use] pub fn is_toggle(element_local_name: &str) -> bool` (`src/zen/settings/lib.rs:161`) — шов инжектит DOM-значение `this.element.localName` (DOM-чтение host-side, не фабрикуется); сравнение с литералом "moz-toggle" (10 символов): JS `==` двух строк побайтово точно, литерал ASCII → Rust `==` точен; оригинал без null-guard (`element` null бросает — host-side, записано); consumers: `:81`/`:95` (`if (!this.isToggle)` ветки) и `:280` (`pref.isToggle ? "toggle" : "command"` выбор listener'а); siblings класса (observation only): `value` getter (`:42-52`, Services.prefs switch), `value` setter (`:54-70`), `render` (`:72`), `commit` (`:93`); class-форма — деталь host-диспетчера (precedent B055); тесты 7/7 (`tests/zen_settings_is_toggle_tests.rs`).

## Модуль: ZenSettingsFilter / words (B058)
Clean-room `get #words()` (`src/zen/settings/sections/ZenSettingsFilter.mjs:52-54`, приватный геттер класса `ZenSettingsFilter`, Q2212; JSDoc нет): `#[must_use] pub fn words(input_value: &str, lower: impl FnOnce(&str) -> String) -> Vec<String>` (`src/zen/settings/lib.rs:234`) — цепочка из трёх шагов: DOM-чтение `#input.value` (`:16`, host-side) инжектится параметром `input_value`; `toLowerCase()` — шов движковой семантики (V8-улики: contextual final sigma; Rust `to_lowercase` — simple mapping; SpiderMonkey локально недоступен — не фабрикуем); spec-level `split(/\s+/)` + `filter(Boolean)` портированы точно: private `is_js_whitespace` (`:174`, точное ES-множество; расхождения с Rust `char::is_whitespace` на U+0085/U+FEFF записаны) + per-char split + non-empty filter = та же последовательность токенов; consumers: `#onInput` (`:67-68`, `:87`) и `#filter` (`:96-132`, сопоставление токенов с метками pane); тесты 7/7 (`tests/zen_settings_words_tests.rs`, включая исчерпывающий домен 259 строк против независимого эталона).

## Модуль: ZenSettingsFilter / matches (B059)
Clean-room `matches(text, words)` (`src/zen/settings/sections/ZenSettingsFilter.mjs:154-156`, module-level функция, Q2219; JSDoc нет): `#[must_use] pub fn matches(text: &str, words: &[&str]) -> bool` (`src/zen/settings/lib.rs:275`, carrier AS-IS) — `words.every(word => text.includes(word))` портирован точно: iterator `all` (пустой массив → true = vacuous `every`) + `str::contains` (побайтово точный substring-поиск по валидному UTF-8, case-sensitive, без regex); consumers: 4 call-site — `:105` (`#filter`, проверка label) и `:142`/`:143`/`:146` (`#filterGroup`, heading/group/row), все питаются `#words`-геттером (Q2212, B058) через `textOf`; siblings (observation only): `textOf` (`:158-163`), `isHiddenWithin` (`:165-172`); name collision: локальный `const matches` boolean внутри `#filterShortcuts` (`ZenSettingsShortcuts.mjs:373-376`) — иное значение, локальная область; UTF-16 lone-surrogate слова невыразимы в Rust `&str` — host-side, записано; тесты 7/7 (`tests/zen_settings_matches_tests.rs`, исчерпывающий домен 15 строк над {a,b,""} против независимого char-level эталона).

## Модуль: ZenSettingsGeneral / setDisabled (B059)
Clean-room `const setDisabled = disabled => { list.disabled = disabled; }` (`src/zen/settings/sections/ZenSettingsGeneral.mjs:346-348`, локальная стрелочная closure внутри `#initUpdates()` (`:324`, класс `ZenSettingsGeneral` `:32`), Q2238; JSDoc нет): `pub fn set_disabled(disabled: bool, set_list_disabled: impl FnOnce(bool))` (`src/zen/settings/lib.rs:307`) — DOM-запись инжектится FnOnce-хэндлом (closure-injection precedent B009/B026; `mods_update.rs` precedent); захват `list` = `document.getElementById("zen-settings-update-install")` (`:339`, host-side, не фабрикуется); consumers: `:349` `setDisabled(true)` (начальная блокировка), `:357` `setDisabled(isLocked)` (внутри `render`; `isLocked` `:343-345` = `bool || bool`), `:361` `setDisabled(true)` (command listener); quirk порта: IDL ToBoolean coercion при присваивании — все наблюдаемые call sites передают boolean-выражения, coercion не наблюдаема — записано; siblings — нет (single-use локальная closure); тесты 7/7 (`tests/zen_settings_set_disabled_tests.rs`, exactly-once forwarding witness, 10 000 вызовов).

## Модуль: ZenSettingsShortcuts / shortcutsWindow (B059)
Clean-room `get #shortcutsWindow()` (`src/zen/settings/sections/ZenSettingsShortcuts.mjs:179-181`, приватный геттер класса `ZenSettingsShortcuts` (`:29`), Q2264; JSDoc нет): `#[must_use] pub fn shortcuts_window<W>(get_top_window: impl FnOnce() -> Option<W>) -> Option<W>` (`src/zen/settings/lib.rs:338`) — тело делегирует XPCOM-сервису `lazy.BrowserWindowTracker.getTopWindow()` (непортированная зависимость — вызов сервиса инжектится, тип окна остаётся generic `W`, не фабрикуется); null → `None` (witnesses: `:130` `!win` внутри `#updateConflict`, `:455` `!!this.#shortcutsWindow`, fallback `|| window` в utilityOverlay-патче); consumers: 7 call-site — `:127`/`:251`/`:355`/`:455`/`:539`/`:619`/`:649`; sibling getters (observation only): `#shortcutsList` (`:165-167`), `#shortcutRows` (`:169-171`), `#selectedShortcutRow` (`:173-177`) — та же DOM/window access семья; тесты 7/7 (`tests/zen_settings_shortcuts_window_tests.rs`, generic-W witness + nullability pin).
