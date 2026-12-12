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


## B054: easy batch (3 units) — modsRootPath, modsDataFile, modsManager

- Batch heads (queue audit ranks 1–3): Q2021 `modsRootPath` (`src/zen/mods/ZenMods.mjs:416`), Q2022 `modsDataFile` (`src/zen/mods/ZenMods.mjs:420`), Q2052 `modsManager` (`src/zen/mods/actors/ZenModsMarketplaceParent.sys.mjs:10`) — все size=3, easy, stale batch tag «B001» в очереди (tool-managed, не трогали).
- Q2021 observed (`:416-418`, публичный getter `nsZenMods`): `get modsRootPath() { return PathUtils.join(PathUtils.profileDir, "chrome", "zen-themes"); }` — корневой каталог всех установленных мод-папок; 3-компонентный join; `"zen-themes"` = 10 симв., БЕЗ суффикса `.css` (отличие от sibling-геттера `styleSheetPath` `:52-54`, портирован в B052); потребители: `:65` (проверка существования при чтении стилей), `:425` (`getModFolder` — портирован как `get_mod_folder`), `:459` (`getModPreferences`: 3-компонентный join с `"preferences.json"`), `:638` (`installMod`: join + makeDirectory с `ignoreExisting`).
- Q2022 observed (`:420-422`): `get modsDataFile() { return PathUtils.join(PathUtils.profileDir, "zen-themes.json"); }` — JSON-файл-индекс всех установленных модов; 2-компонентный join; `"zen-themes.json"` = 15 симв.; потребители: `:429`/`:430` (проверка существования и начальная запись `{}` в `getMods`), `:438` (`readJSON`), `:445` (fallback-запись `{}`), `:591`/`:606`/`:617`/`:625` (`writeJSON` обновлённой карты модов — всё host-side).
- Q2052 observed (`ZenModsMarketplaceParent.sys.mjs:10-12`, публичный getter actor-класса `ZenModsMarketplaceParent extends JSWindowActorParent`): `get modsManager() { return this.browsingContext.topChromeWindow.gZenMods; }` — цепочка свойств на receiver'е; все хопы (`browsingContext` → `topChromeWindow` → `gZenMods`) — DOM/XPCOM-территория (window-actor plumbing); потребители: `receiveMessage` `:18`/`:24`/`:27`/`:36`/`:40`/`:41`/`:48`/`:57` (cases InstallMod/UninstallMod/CheckForUpdates/IsModInstalled).
- Дизайн: Q2021/Q2022 — join-швы на carrier `src/zen/mods/lib.rs`: `mods_root_path(profile_dir, join)` (`lib.rs:217`; форма 3-аргументного шва — прототип `style_sheet_path` B052) и `mods_data_file(profile_dir, join)` (`lib.rs:243`; форма 2-аргументного шва — прототип `get_stylesheet_path_for_mod` B053); Q2052 — новый carrier `src/zen/mods/marketplace_parent.rs`: `mods_manager(resolve_gzen_mods)` (`:30`, resolver-seam `impl FnOnce() -> ZenMods`; симметрично `marketplace_child.rs` для дочернего actor'а); DOM-типы не фабриковались — вся цепочка `browsingContext.topChromeWindow.gZenMods` host-side (принцип «no DOM, no FFI, no unsafe, no panic» из `marketplace_child.rs`).
- Coexistence: поля carrier-структуры `mods_data_file: PathBuf`/`mods_root_path: PathBuf` (`lib.rs:11-12`; host-supplied, используются приватным `get_mod_folder` `:83-85`) и свободные функции — разные пространства имён (field access vs module-level fn), коллизии нет — тот же паттерн, что B053 проверил для `update_pref`.
- Quirk порта (запись, не фикс): JS-геттер `modsManager` возвращает ссылку на общий `gZenMods`-инстанс; Rust-шов переносит resolved-инстанс по значению — ownership-перенос зафиксирован в doc-комментарии, host wiring поставляет общий инстанс. Унаследованный quirk B053 (в портированном `get_mod_folder`): `PathBuf::join("")` добавляет завершающий разделитель.
- Семейных flip'ов не было: три имени уникальны в `src/`+`engine/` (git grep; Q2052 встречается только в файле actor'а); строки очереди Q2021/Q2022/Q2052 flip'нуты в DONE по canonical-name match (`FUNCTION_QUEUE.md:2057/:2058/:2088`); Q-ID diff=0 против очереди B053 (3213 строк, ровно 3 flip'а статуса, gone/added пусты, sort 1..2386 без пропусков).
- Тесты: 21 новых (по 7 на функцию — unit, независимый оракул/исчерпывающий домен, edge, чистота, семейный пин, security; join-швы — recording-шов с захватом полученной тройки/пары аргументов и счётчика вызовов, resolver-шов — счётчик резолвов и grid идентичности): `tests/zen_mods_mods_root_path_tests.rs`, `tests/zen_mods_mods_data_file_tests.rs`, `tests/zen_mods_mods_manager_tests.rs`; таргет 21/21, полный прогон exit 0 — 1808/0/0, 296 бинарника.
- Baselines: compare-progress (repo root) **2655/714/55/459/2184 (26.89%)** (+3 rust / +0 direct / +3 normalized / −3 remaining); тесты 1787→1808 (+21); clippy 191 (принудительная перекомпиляция после touch — без новых предупреждений); check lib 118 (baseline); audit-functions ×2 байт-идентично (stdout md5 `e187c3cca52d41a7686de97ba89cb31a`, queue md5 `45af5f0187e44c627640bdbd416f05fd`); очередь DONE=824→827 / NOT_STARTED=2389→2386 (сумма 3213).
- Security-гейты: `cargo audit --no-fetch` и `cargo deny check` — оба exit 0; Cargo.lock (60 зависимостей) просканирован, новых advisory нет (advisories, bans, licenses, sources — ok).
- B055 heads (inference from the regenerated queue, sorted ranks 1–3, все size=3, easy): Q2054 `updateChildProcesses` (`src/zen/mods/actors/ZenModsMarketplaceParent.sys.mjs:65`), Q2060 `storeFilePath` (`src/zen/sessionstore/ZenSessionManager.sys.mjs:130`), Q2061 `backupFolderPath` (`src/zen/sessionstore/ZenSessionManager.sys.mjs:134`).
- Ротация: секция B052 (исходные строки 147–158) перенесена в `archive/FINDINGS_batches_B052.md`; индексная строка вставлена после B051-индекса.

## B055: easy batch (3 units) — updateChildProcesses, storeFilePath, backupFolderPath

- Batch heads (queue audit ranks 1–3): Q2054 `updateChildProcesses` (`src/zen/mods/actors/ZenModsMarketplaceParent.sys.mjs:65`), Q2060 `storeFilePath` (`src/zen/sessionstore/ZenSessionManager.sys.mjs:130`), Q2061 `backupFolderPath` (`:134`) — все size=3, easy, stale batch tag «B001» в очереди (tool-managed, не трогали).
- Q2054 observed (`:65-67`, метод actor-класса `ZenModsMarketplaceParent`): `async updateChildProcesses(modId) { this.sendAsyncMessage("ZenModsMarketplace:ModChanged", { modId }); }` — единственная actor-рассылка на фиксированный канал (29 симв.) с единственным полем payload `modId`; метод объявлен `async`, но в теле нет `await` (промис резолвится немедленно — см. quirk-запись ниже); потребители: `:28` (InstallMod — после `updateMods`), `:43` (UninstallMod — после `removeMod`/`updateMods`).
- Q2060 observed (`:130-132`, приватный геттер `#storeFilePath` класса `ZenSessionManager`): `get #storeFilePath() { return PathUtils.join(PathUtils.profileDir, FILE_NAME); }` — join с наблюдаемой константой `FILE_NAME = "zen-sessions.jsonlz4"` (`:49`, 20 симв.) — файл сессий менеджера; потребитель: `:109` (поле `path` объекта backup-payload).
- Q2061 observed (`:134-136`): `get #backupFolderPath() { return PathUtils.join(PathUtils.profileDir, "zen-sessions-backup"); }` — инлайновый литерал (19 симв.), в отличие от именованной константы `FILE_NAME` у sibling-геттера (запись, не нормализация); потребители: `:106` (`backupTo`), `:140`/`:141` (список backup-файлов в `getBackupRecoveryOrder`), `:143` (префикс `zen-sessions-`), `:145` (аргумент `IOUtils.getChildren`), `:612` (`cleanPath`) — 8 строк вхождений включая определение.
- Дизайн: Q2054 — carrier `src/zen/mods/marketplace_parent.rs`: константа `MOD_CHANGED_MESSAGE` + payload-структура `ModChangedPayload` + `update_child_processes(mod_id, send_async_message)` (`:69`; прецедент B006 `send_notify`: данные первыми, шов последним, без `#[must_use]` на send-функции); Q2060/Q2061 — carrier `src/zen/sessionstore/zen_session_manager.rs`: константа `FILE_NAME` + `store_file_path(profile_dir, join)` (`:233`) и `backup_folder_path(profile_dir, join)` (`:261`) — 2-аргументный join-шов (форма `mods_data_file`, B054); re-export'ы в `mods/mod.rs` (`update_child_processes`, `ModChangedPayload`) и `sessionstore/mod.rs`.
- Quirk порта (запись, не фикс): JS-метод `updateChildProcesses` объявлен `async`, но тело синхронно (один `sendAsyncMessage`, без `await`) — Rust-порт синхронный шов, резолв промиса host-side (зафиксировано в doc-комментарии carrier'а).
- Quirk порта 2 (запись, не фикс): оригинальные геттеры — JS class-private (`#storeFilePath`/`#backupFolderPath`); carrier экспонирует module-level функции — видимость есть деталь host-класса оригинала. Q2061 использует инлайновый литерал вместо именованной константы (в отличие от Q2060/`FILE_NAME`) — различие записано, не нормализовано.
- Семейных flip'ов не было: три имени уникальны — `updateChildProcesses` только в файле actor'а (3 строки: 2 потребителя + определение), `storeFilePath` только в файле sessionstore (3 строки), `backupFolderPath` только там же (8 строк); строки очереди Q2054/Q2060/Q2061 flip'нуты в DONE по canonical-name match; Q-ID diff=0 против очереди B054 (3213 строк, ровно 3 flip'а статуса, gone/added пусты, sort 1..2383 без пропусков).
- Тесты: 21 новых (по 7 на функцию — unit, независимый оракул, edge, чистота, семейный пин, security; send-шов — recording-шов с захватом канала+payload и счётчика вызовов, join-швы — recording-шов с захватом пары аргументов и счётчика): `tests/zen_mods_update_child_processes_tests.rs`, `tests/sessionstore_store_file_path_tests.rs`, `tests/sessionstore_backup_folder_path_tests.rs`; таргет 21/21, полный прогон exit 0 — 1829/0/0, 299 бинарника.
- Baselines: compare-progress (repo root) **2655/717/55/462/2181 (27.01%)** (+3 rust / +3 normalized / −3 remaining); тесты 1808→1829 (+21); clippy 191 (принудительная перекомпиляция после touch — без новых предупреждений); check lib 118 (baseline); audit-functions ×2 байт-идентично (stdout md5 `c24b013982e64b41b2771779236f534b`, queue md5 `c430e41332850a2f73deb14e4ee6ae0a`); очередь DONE=827→830 / NOT_STARTED=2386→2383 (сумма 3213).
- Security-гейты: `cargo audit --no-fetch` — exit 0 (база 1568 advisory, 60 зависимостей Cargo.lock); `cargo deny check` — exit 0 (advisories, bans, licenses, sources — ok); новых уязвимостей нет.
- B056 heads (inference from the regenerated queue, sorted ranks 1–3, все size=3, easy): Q2080 `debounceRegeneration` (`src/zen/sessionstore/ZenSessionManager.sys.mjs:651`), Q2095 `browserWindowsList` (`src/zen/sessionstore/ZenWindowSync.sys.mjs:165`), Q2109 `removeSyncHandler` (`src/zen/sessionstore/ZenWindowSync.sys.mjs:464`).
- Ротация: секция B053 (исходные строки 149–160) перенесена в `archive/FINDINGS_batches_B053.md`; индексная строка вставлена после B052-индекса.
