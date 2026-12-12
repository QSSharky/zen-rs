# Архитектурные выводы (FINDINGS)

## Обзор структуры проекта
Проект ZenBrowserOnRust основан на структуре, аналогичной Firefox, с разделением на основные компоненты: `src` и `engine`.

### Основные директории:
- `src/`: Содержит основной код интерфейса, инструментов и компонентов.
- `engine/`: Содержит движок браузера, включая графику, сетевой стек и другие низкоуровневые компоненты.
- `zen/`: Специализированные компоненты ZenBrowser в обеих директориях (`src/zen` и `engine/zen`).

### Ключевые компоненты:
- **Toolkit**: Базовые элементы интерфейса и механизмы отрисовки.
- **Browser**: Основная логика работы браузера, управление вкладками и окнами.
- **Widget**: Базовые виджеты пользовательского интерфейса.
- **XPFE**: Среда выполнения для расширений.
- **DOM**: Модель объекта документа.
- **GFX**: Графический движок.

## Архитектурные особенности Zen
- **Zen-specific features**: Большинство уникальных функций Zen реализованы в директории `zen/`.
- **Integration**: Zen интегрируется с основным движком через общие интерфейсы в `toolkit` и `browser`.
- **Toolkit-Browser Interaction**: 
    - Компоненты `browser` (например, `tabbrowser`) активно используют сервисы из `toolkit` (например, `ContextualIdentityService`).
    - Компоненты `toolkit` (например, `pictureinpicture`) могут зависеть от глобальных состояний `browser` (например, `browser.audioMuted` или `browser.documentGlobal.gZenWorkspaces`).
    - Это указывает на необходимость четкого разделения ответственности и обеспечения доступа к состоянию браузера для компонентов `toolkit` в Rust-реализации.

## Технический стек (текущий)
- Основные компоненты написаны на C++ / Rust (в зависимости от части) и JavaScript.
- Использование Gradle для сборки некоторых компонентов.
- Наличие системы патчей (`.patch` файлы).

## План переписывания на Rust
- Перенос логики из `zen/` в первую очередь.
- Постепенная замена компонентов `toolkit` и `browser` на Rust-реализации.
- Обеспечение совместимости с существующими интерфейсами через FFI или общие абстракции.

### ZenSpacesSync
- Отвечает за синхронизацию "Spaces" (пространств).
- Использует `Store`, `SyncEngine`, `Tracker`, `CryptoWrapper`.
- Реализует логику создания записей, применения входящих пакетов и отслеживания изменений.

### ZenPinnedTabManager
- Управляет закрепленными вкладками.
- Включает слушатели событий (`TabPinned`, `TabUnpinned`) и логику восстановления закрепленных вкладок по URL.
- Реализует методы:
    - `reset_pinned_tab()`: Сбрасывает закрепленную вкладку до состояния, сохраненного в `SessionStore`.
    - `replace_pinned_url_with_current()`: Заменяет URL закрепленной вкладки текущим URL.
    - `edit_pinned_url()`: Редактирует URL закрепленной вкладки.
    - `on_pinned_tab_event()`: Обрабатывает события закрепления/разкрепления вкладок.
    - `set_essential_tab_icon()`: Устанавливает иконку для "важных" (essential) вкладок.
- Использует `ZenPinnedTabsObserver` для управления слушателями событий.
- Интегрируется с `gZenWorkspaces` для получения состояния рабочего пространства и `gBrowser` для обновления UI.

### ZenWelcome
- Управляет экраном приветствия.
- `start_zen_welcome()`: Инициализирует и запускает экран приветствия.
- `fetch_ad_blocker()`: Получает данные о блокировщике рекламы.
- `clear_browser_elements()`: Очищает элементы браузера.
- `animate_initial_stage()`: Запускает начальную анимацию.
- `center_window_on_screen()`: Центрирует окно на экране.
- `lock_window_size(width, height)`: Блокирует размер окна.
- `unlock_window_size()`: Разблокирует размер окна.
- `initialize_zen_welcome()`: Инициализирует ресурсы приветствия.

### nsZenTabRenamer
- Позволяет переименовывать метки вкладок или папок через двойной клик.
- Создает динамические поля ввода поверх существующей метки.

### nsZenAboutDialog
- Отображает диалоговое окно "О программе".
- Содержит логику определения версии (Rolling/Twilight) и архитектуры системы.

### nsZenDownloadAnimation
- Реализует анимацию загрузки в интерфейсе.
- Использует Shadow DOM для изоляции стилей и анимации дуги.

### nsZenFolder & nsZenFolders
- Реализует визуальные компоненты папок и логику управления ими.
- Поддерживает складные папки и иконки папок.

### ZenMediaCard & ZenMediaController
- Управляет карточками медиа-файлов в боковой панели.
- Поддерживает воспроизведение, отображение метаданных и кнопку "Картинка в картинке".

### nsZenWorkspaces & nsZenWorkspace
- Управляет рабочими местами (Workspaces).
- Реализует логику переключения между пространствами, анимации и индикаторы текущего рабочего места.

### ZenViewSplitter
- Управляет разделением экрана (Split View).
- Обеспечивает логику разделения и визуальные разделители.

## Реализованные структуры данных (Rust)
- `ZenSpacesSyncModel`: Основная модель данных для синхронизации пространств.
- `ZenSpacesSyncStore`: Хранилище для записей синхронизации.
- `ZenMediaCard`: Структура для отображения медиа-карточек.
- `ZenSpaceManager`: Менеджер рабочих мест.
- `ZenDownloadAnimation`: Конфигурация анимации загрузки.
- `ZenAboutDialog`: Модель данных для диалогового окна "О программе".
- `ZenFolderComponent`: Визуальный компонент папки.
- `ZenFoldersManager`: Менеджер логики папок.
- `ZenUrlbarController`: Контроллер URL-бара.
- `ZenWelcome`: Модель данных и логики экрана приветствия.

## Текущие проблемы (Current Issues)
- `zen::drag_and_drop::tests::test_add_drag_image`: Ошибка утверждения (assertion failed).
- `zen::drag_and_drop::tests::test_on_drag_start`: Ошибка утверждения (assertion failed).
- `zen::migration::tests::test_flatten_tabs`: Ошибка утверждения (assertion failed).
- `zen::urlbar::tests::test_handle_new_tab`: Ошибка утверждения (assertion failed).


## Индекс архива батчей (token-оптимизация, с B035)
- Ранние по-функциевые заметки (B001–B005; исходные строки 111–938): `archive/FINDINGS_early_per_function.md`
- Заметки батчей B006–B015 (исходные строки 939–1349): `archive/FINDINGS_batches_B006-B015.md`
- Заметки батчей B016–B027, включая B025 toolfix и B026-T (портирование тулчейна на Rust; исходные строки 1350–1781): `archive/FINDINGS_batches_B016-B027.md`
- Заметки батча B033 (исходные строки 119–127, ротация при появлении B035): `archive/FINDINGS_batches_B033.md`
- Заметки батча B034 (исходные строки 120–128, ротация при появлении B036): `archive/FINDINGS_batches_B034.md`
- Заметки батча B035 (исходные строки 121–129, ротация при появлении B037): `archive/FINDINGS_batches_B035.md`
- Заметки батча B036 (исходные строки 122–131, ротация при появлении B038): `archive/FINDINGS_batches_B036.md`
- Заметки батча B037 (исходные строки 123–131, ротация при появлении B039): `archive/FINDINGS_batches_B037.md`
- Заметки батча B038 (исходные строки 124–135, ротация при появлении B040): `archive/FINDINGS_batches_B038.md`
- Заметки батча B039 (исходные строки 125–139, ротация при появлении B041): `archive/FINDINGS_batches_B039.md`
- Заметки батча B040 (исходные строки 126–140, ротация при появлении B042): `archive/FINDINGS_batches_B040.md`
- Заметки батча B041 (исходные строки 127–141, ротация при появлении B043): `archive/FINDINGS_batches_B041.md`
- Заметки батча B042 (исходные строки 128–142, ротация при появлении B044): `archive/FINDINGS_batches_B042.md`
- Заметки батча B043 (исходные строки 129–144, ротация при появлении B045): `archive/FINDINGS_batches_B043.md`
- Заметки батча B044 (исходные строки 130–143, ротация при появлении B046): `archive/FINDINGS_batches_B044.md`
- Заметки батча B045 (исходные строки 131–144, ротация при появлении B047): `archive/FINDINGS_batches_B045.md`
- Заметки батча B046 (исходные строки 132–145, ротация при появлении B048): `archive/FINDINGS_batches_B046.md`
- Заметки батча B047 (исходные строки 133–147, ротация при появлении B049): `archive/FINDINGS_batches_B047.md`
- Заметки батча B048 (исходные строки 143–157, ротация при появлении B050): `archive/FINDINGS_batches_B048.md`
- Заметки батча B049 (исходные строки 144–157, ротация при появлении B051): `archive/FINDINGS_batches_B049.md`
- Заметки батча B050 (исходные строки 145–157, ротация при появлении B052): `archive/FINDINGS_batches_B050.md`
- Заметки батча B051 (исходные строки 146–157, ротация при появлении B053): `archive/FINDINGS_batches_B051.md`
- Заметки батча B052 (исходные строки 147–158, ротация при появлении B054): `archive/FINDINGS_batches_B052.md`
- Заметки батча B053 (исходные строки 149–160, ротация при появлении B055): `archive/FINDINGS_batches_B053.md`
- Заметки батча B054 (исходные строки 150–164, ротация при появлении B056): `archive/FINDINGS_batches_B054.md`
- Заметки батча B055 (исходные строки 151–165, ротация при появлении B057): `archive/FINDINGS_batches_B055.md`
- Заметки батча B056 (исходные строки 152–167, ротация при появлении B058): `archive/FINDINGS_batches_B056.md`
- Заметки батча B057 (исходные строки 153–166, ротация при появлении B059): `archive/FINDINGS_batches_B057.md`
- Все архивы постоянно лежат в `ctx_index` (source `agent-docs/archive`): прошлые решения ищутся через `ctx_search`, архивы не читаются целиком.
- Правило (GOAL.md §8): здесь остаются шапка + индекс + последние 2 батча; секции батчей пишутся компактно (~10–15 строк); при появлении третьего батча самый старый переносится в `archive/` и индекс обновляется.

## §5 FIX (после B047): extractor `JS_FUNC_RE` alt4 — захват HOF-коллбэков
- Корень (доказано, observation): старый regex имел лишь 3 альтернативы — (1) именованная `function name(`, (2) `const/let/var name = (...) =>`, (3) `name(...) {` — коллбэки со скобочным телом внутри HOF-вызовов не захватывались отдельными строками (`.filter(function (x) {`, `.map((x) => {`, `.forEach(x => {`); тела коллбэков местами «съедались» artifact-строками alt3 (addEventListener и др.) с неверным size=3. Доказательства: `src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:501` (filter — новая строка, старой не было вовсе), `src/zen/live-folders/providers/RssLiveFolder.sys.mjs:68` (filter, старый size=3 → реальный 19).
- Фикс (lockstep, оба языка): в `JS_FUNC_RE` добавлена альтернатива 4 — `\.\s*(filter|map|forEach|some|every|find|findIndex|findLast|findLastIndex|reduce|reduceRight|flatMap|sort)\s*\(\s*(?:(?:async\s+)?function\s*[a-zA-Z0-9_]*\s*\([^()]*\)|(?:async\s+)?\([^()]*\)\s*=>|(?:async\s+)?[a-zA-Z0-9_$]+\s*=>)\s*\{`, группа 4 = имя HOF-метода; в Rust (`compare_progress.rs`, `audit_functions.rs`) диапазон групп `(1..=3)`→`(1..=4)`; python-потребители (`get_functions`, `audit_functions.py`) подхватывают группу 4 автоматически без изменений кода. Файлы: `compare_progress.py:12`, `rewritten-rust/src/tools/compare_progress.rs`, `rewritten-rust/src/tools/audit_functions.rs`.
- Результат (детерминированная симуляция + реальные прогоны ×2): очередь 3136→3213 строк (+77/−0): +39 DONE (`forEach` → canonical `for_each` в `rewritten-rust/src/zen/boosts/zap_overlay_ops.rs`; эквивалентность НЕ проверена), +38 NOT_STARTED (map×25, filter×6, flatMap×3, sort×2, reduce×1, find×1). Новые уникальные canonical-имена в TODO: `flat_map`, `map`, `reduce`, `sort` (+4; записи 2196→2200). У 8 общих строк исправлены size/complexity и они пересортированы (главное: `filter Rss:68` 3→19 easy→complex, старый head sort=2 → sort=1386).
- Проверка сортировки (запрос пользователя, всё зелёное): колонка `sort` = 1..2422 (полная, без пропусков/дублей; DONE=`-`), монотонность ключа ambient→size→complexity→risk→dom→ffi→path→line→name — 0 нарушений; ambient `.d.ts` (364 строки) — единый хвостовой блок; easy-batches B001..B149 последовательны, по 5 строк (последний B149=1 строка); cx монотонна внутри групп равного size. Ручная пересортировка не потребовалась — инструмент пересортировал при регенерации; код сортировки Python и Rust идентичен (`SIZE_UNKNOWN_KEY=10**6` в обоих).
- Дизайн v1→v2: lookbehind-дизайн отклонён (в regex crate нет lookaround; он потерял бы 39 artifact-строк); альтернативы 1–3 НЕ тронуты — artifact'ы alt3 (addEventListener ×44 и др.) перехватывают реальные тела обработчиков и сохраняются by design; alt4 — дополнительная альтернатива (additive-only). Отклонение Rust alt2 по bare-identifier-стрелкам сохранено (задокументировано); Python сохраняет старую форму alt2; alt4 идентичен в обоих языках.
- Регрессионные тесты: `unit_js_func_regex_alt4_captures_hof_callbacks` + `unit_get_functions_captures_hof_callback_names` (`rewritten-rust/tests/tools_compare_progress_tests.rs`); тесты 1659→1661/0. Врата: fmt✓, check lib=118✓, clippy=191✓, compare-progress 2655/693/53/438/2205✓, audit-functions ×2 stdout+queue байт-идентичны✓, cargo audit+deny✓.
- Головы очереди изменились (inference для следующего батча): старые sort1-3 = Q1828 `storePath` / Q1851 `filter Rss:68` / Q1861 `isSharing`; новые sort1-3 = Q0720 `filter ZenEmojiPicker:155` (новая строка) / Q1861 `storePath` / Q1899 `isSharing` (ренумерованы). Q-ID всей очереди перенумерованы — старые ссылки в доках устарели (отмечено в TODO).


## B058: easy batch (3 units) — windowType, isToggle, words

- Batch heads (queue audit ranks 1–3): Q2166 `windowType` (`src/zen/settings/ZenSettings.sys.mjs:20`), Q2171 `isToggle` (`src/zen/settings/ZenSettingsWindow.mjs:38`), Q2212 `words` (`src/zen/settings/sections/ZenSettingsFilter.mjs:52`) — все size=3, complexity=easy, easy=yes.
- Q2166 observed (`:20-22`): геттер возвращает модульную константу `SETTINGS_WINDOW_TYPE` (`:13`, "Zen:Settings", 12 символов) дословно — JSDoc нет; портирована как private `const` (`lib.rs:101`); consumers: `src/zen/tests/settings/browser_settings_window.js:11` (argument) и `head.js:18`/`:27` (`Services.wm.getEnumerator(ZenSettings.windowType)`); sibling-геттер `window` (`:26-32`) — observation only.
- Q2171 observed (`:38-40`): `return this.element.localName == "moz-toggle";` (литерал 10 символов) — JSDoc нет; класс `ZenSettingsPref` (constructor `:32-36` хранит `element`, `name`, `type`); consumers `:81`/`:95` (`if (!this.isToggle)` ветки) и `:280` (`pref.isToggle ? "toggle" : "command"`); DOM-чтение `localName` — шов: значение инжектится параметром, DOM не фабрикуется.
- Q2212 observed (`:52-54`): `return this.#input.value.toLowerCase().split(/\s+/).filter(Boolean);` — JSDoc нет; класс `ZenSettingsFilter`, `#input` = `document.getElementById("zen-settings-filter")` (`:16`, DOM host-side); consumers `#onInput` (`:67-68`, `:87`) и `#filter` (`:96-132`, сопоставление токенов с метками pane).
- Дизайн: Q2166 — carrier `src/zen/settings/lib.rs` AS-IS (зеркало B057 Q2165): `#[must_use] pub fn window_type() -> &'static str` (`:129`) + private const `SETTINGS_WINDOW_TYPE` (`:101`); initial-import поле struct'а `ZenSettings.window_type` (`lib.rs:8`/`:16`) несёт тот же литерал — coexistence записана, не унифицирована.
- Дизайн: Q2171 — `#[must_use] pub fn is_toggle(element_local_name: &str) -> bool` (`:161`): JS `==` двух строк = побайтовая эквивалентность, "moz-toggle" ASCII → Rust `==` точен; class-форма — деталь host-диспетчера (precedent B055).
- Дизайн: Q2212 — `#[must_use] pub fn words(input_value: &str, lower: impl FnOnce(&str) -> String) -> Vec<String>` (`:234`): `toLowerCase()` — шов движковой семантики, НЕ фабрикуем (V8-пробы: contextual final sigma — "ΑΣ" → alpha + финальная сигма; Rust `to_lowercase` — simple per-char mapping без финальной сигмы; оригинал исполняется на Firefox/SpiderMonkey, локально не протобирован — записанный шов); spec-level `split(/\s+/)` + `filter(Boolean)` портированы точно: private `is_js_whitespace` (`:174`) + per-char split + non-empty filter = та же последовательность токенов.
- Quirk порта (записан, не чинится): оригинальный `isToggle` без null-guard — `this.element` null бросает в оригинале (host-side); ECMAScript `\s` vs Rust `char::is_whitespace`: U+0085 (NEL) — Rust true / JS false, U+FEFF (ZWNBSP) — Rust false / JS true; портировано точное ES-множество (node v24.22.1 — независимый референс), расхождения Rust записаны, не следованы; U+200B (ZWSP) не `\s` ни там, ни там (запинено тестом).
- Пининг flipов аудит-инструментом: ровно 3 — Q2166→DONE (`settings/lib.rs:129`), Q2171 (`settings/lib.rs:161`), Q2212 (`settings/lib.rs:234`); Q-ID diff=0; sort 1..2374 — точная перестановка; DONE=839/NOT_STARTED=2374; stdout A==B, queue A==B байт-идентично.
- Тесты: 21 новых (7 на функцию): unit + точный пининг + edge + чистота + behavioral-эталон + family-пин + adversarial security; для `words` — исчерпывающий домен: все 259 строк длины 0..=3 по алфавиту {a, SP, NEL, FEFF, TAB, NBSP} сверены с независимым эталоном (maximal-run scan); кромки split/filter: ""→[], " a "→[a], только NBSP/только FEFF→[], NEL внутри токена токен не разбивает.
- Baselines: compare-progress (repo root) **2655/727/56/471/2172 (27.38%)** (+4 rust / +1 direct / +3 normalized / −3 remaining); тесты 1892/0/0, ok-бинарей 308; clippy 191 (после touch); check lib 118.
- Security-гейты: `cargo audit --no-fetch` — exit 0 (1568 записей advisory-базы, 60 crate в Cargo.lock); `cargo deny check` — exit 0 (advisories/bans/licenses/sources — все ok); adversarial-пининг: lookalike-литералы, NUL-байты, traversal-сегменты, ZWSP-инсерции, 10000-символьные входы — юниты тотальны, без паник и I/O.
- B059 heads (inference from the regenerated queue, sorted ranks 1–3, все size=3, easy): Q2219 `matches` (`src/zen/settings/sections/ZenSettingsFilter.mjs:154`), Q2238 `setDisabled` (`src/zen/settings/sections/ZenSettingsGeneral.mjs:346`), Q2264 `shortcutsWindow` (`src/zen/settings/sections/ZenSettingsShortcuts.mjs:179`).
- Ротация: секция B056 (исходные строки 152–167) перенесена в `archive/FINDINGS_batches_B056.md`; индексная строка вставлена после B055-индекса.

## B059: easy batch (3 units) — matches, setDisabled, shortcutsWindow

- Batch heads (queue audit ranks 1–3): Q2219 `matches` (`src/zen/settings/sections/ZenSettingsFilter.mjs:154`), Q2238 `setDisabled` (`src/zen/settings/sections/ZenSettingsGeneral.mjs:346`), Q2264 `shortcutsWindow` (`src/zen/settings/sections/ZenSettingsShortcuts.mjs:179`) — все size=3, complexity=easy, easy=yes.
- Q2219 observed (`:154-156`): module-level функция `function matches(text, words) { return words.every(word => text.includes(word)); }` — JSDoc нет; consumers (4 call-site): `:105` (`#filter`, проверка label) и `:142`/`:143`/`:146` (`#filterGroup`, heading/group/row); sibling-хелперы модуля: `textOf` (`:158-163`), `isHiddenWithin` (`:165-172`).
- Q2238 observed (`:346-348`): локальная стрелочная closure `const setDisabled = disabled => { list.disabled = disabled; };` внутри `#initUpdates()` (`:324`, класс `ZenSettingsGeneral` `:32`) — JSDoc нет; захват `list` = `document.getElementById("zen-settings-update-install")` (`:339`); consumers `:349`/`:357`/`:361`; siblings — нет (single-use локальная closure).
- Q2264 observed (`:179-181`): приватный геттер `get #shortcutsWindow() { return lazy.BrowserWindowTracker.getTopWindow(); }` класса `ZenSettingsShortcuts` (`:29`) — JSDoc нет; consumers (7 call-site): `:127`/`:251`/`:355`/`:455`/`:539`/`:619`/`:649`; sibling-геттеры: `#shortcutsList` (`:165-167`), `#shortcutRows` (`:169-171`), `#selectedShortcutRow` (`:173-177`).
- Дизайн: Q2219 — carrier `src/zen/settings/lib.rs` AS-IS (settings-area carrier, precedent B057/B058): `#[must_use] pub fn matches(text: &str, words: &[&str]) -> bool` (`:275`); JS `every` на пустом массиве → true ≡ Rust `all` на пустом итераторе (vacuous truth — no-query состояние); `String.includes` ≡ `str::contains` (побайтово точный substring-поиск по валидному UTF-8, case-sensitive, без regex).
- Дизайн: Q2238 — `pub fn set_disabled(disabled: bool, set_list_disabled: impl FnOnce(bool))` (`:307`): DOM-запись `list.disabled = disabled` инжектится FnOnce-хэндлом (closure-injection precedent B009/B026; `mods_update.rs` precedent); элемент `list` — host-side, не фабрикуется; local-closure форма — деталь host-диспетчера (precedent B055).
- Дизайн: Q2264 — `#[must_use] pub fn shortcuts_window<W>(get_top_window: impl FnOnce() -> Option<W>) -> Option<W>` (`:338`): XPCOM `BrowserWindowTracker.getTopWindow()` — непортированная зависимость, вызов сервиса инжектится, тип окна generic (`W`, не фабрикуется); null → `None` (witnesses: `:130` `!win`, `:455` `!!`, fallback `|| window` в utilityOverlay-патче).
- Quirk порта (записан, не чинится): name collision — локальный `const matches` boolean внутри `#filterShortcuts` (`ZenSettingsShortcuts.mjs:373-376`) ≠ функция Q2219 (иное значение, локальная область); IDL ToBoolean coercion у setDisabled — все наблюдаемые call sites передают boolean-выражения (`isLocked` `:343-345` = `bool || bool`), coercion не наблюдаема; case-sensitivity `matches` — consumers понижают регистр через `textOf`/`toLowerCase`, сама юнита не fold'ит; UTF-16 lone-surrogate слова невыразимы в Rust `&str` — host-side.
- Пининг flip'ов аудит-инструментом: ровно 3 — Q2219→DONE (`settings/lib.rs:275`), Q2238→DONE (`:307`), Q2264→DONE (`:338`); stdout/queue A==B байт-идентично; Q-ID diff=0 (3213 id); sort 1..2371 точная перестановка (rows=2371, not_exactly_once=0); DONE=842/NOT_STARTED=2371.
- Тесты: 21 новых (7 на функцию): matches — исчерпывающий домен (15 строк над {a,b,""} × word-списки) против независимого char-level эталона; set_disabled — exactly-once forwarding witness (Cell-счётчик, 10 000 вызовов); shortcuts_window — generic-W witness (`&str`/`u8`/`()`/`String`) + nullability pin; все 1913/0/0, 311 ok-бинарей.
- Baselines: compare-progress 2655/730/57/474/2169 (27.50%) — +3 rust/+1 direct/+3 normalized/−3 remaining; тесты 1892→1913 (+21), бинари 308→311; clippy 191 (=baseline); check lib 118 (=baseline); cargo audit 1568 advisories, cargo deny OK (advisories/bans/licenses/sources).
- B060 heads (inference from the regenerated queue, sorted ranks 1–3, все size=3, easy): Q2289 `baseUrl` (`src/zen/share/ZenShareClient.sys.mjs:67`), Q2304 `enabled` (`src/zen/share/ZenShareManager.mjs:52`), Q2360 `takesExternalUrisWithoutWindow` (`src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:426`).
- Ротация: секция B057 (исходные строки 153–166) перенесена в `archive/FINDINGS_batches_B057.md` (ротация при появлении B059).
