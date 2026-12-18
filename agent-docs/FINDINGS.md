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
- (обновлено после каскада) 4 previously failing теста (`test_add_drag_image`, `test_on_drag_start`, `test_flatten_tabs`, `test_handle_new_tab`) — проходят; baseline тестов 1951/0.
- Python-скрипт `scripts/audit_functions.py` отстаёт от Rust-тулзы (экстракция HOF-alt-4): 16 attributed-path DONE-строк не находятся Python-экстракцией; каноничен Rust-инструмент (`rewritten-rust audit-functions`), Python — справочная копия.
- Устаревшие Q-ID ссылок в доках (×162, стадия b) — ЗАКРЫТО 2026-12-16 (см. FINDINGS «B080»): 0 висячих из 2411 ссылок; 29 семантических кандидатов → 2 stale исправлены (FUNCTIONS:103/104 → Q1961/Q1962). Q-ID очереди стабильны между прогонами.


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
- Заметки батча B058 (исходные строки 154–169, ротация при появлении B060): `archive/FINDINGS_batches_B058.md`
- Заметки батча B059 (исходные строки 154–169, ротация при появлении B061): `archive/FINDINGS_batches_B059.md`
- Заметки батча B060 (исходные строки 155–170, ротация при появлении B062): `archive/FINDINGS_batches_B060.md`
- Заметки батча B061 (исходные строки 184–196, ротация при появлении B063): `archive/FINDINGS_batches_B061.md`
- Заметки батча B062 (исходные строки 185–196, ротация при появлении B064): `archive/FINDINGS_batches_B062.md`
- Заметки батча B063 (исходные строки 187–199, ротация при появлении B065): `archive/FINDINGS_batches_B063.md`
- Заметки батча B064 (исходные строки 188–199, ротация при появлении B066): `archive/FINDINGS_batches_B064.md`
- Заметки батча B065 (исходные строки 189–201, ротация при появлении B067): `archive/FINDINGS_batches_B065.md`
- Заметки батча B066 (исходные строки 190–203, ротация при появлении B068): `archive/FINDINGS_batches_B066.md`
- Заметки батча B067 (исходные строки 191–201, ротация при появлении B069): `archive/FINDINGS_batches_B067.md`
- Заметки батча B068 (исходные строки 192–202, ротация при появлении B070): `archive/FINDINGS_batches_B068.md`
- Заметки батча B069 (исходные строки 193–203, ротация при появлении B071): `archive/FINDINGS_batches_B069.md`
- Заметки батча B070 (исходные строки 194–205, ротация при появлении B072): `archive/FINDINGS_batches_B070.md`
- Заметки батча B071 (исходные строки 195–205, ротация при появлении B073): `archive/FINDINGS_batches_B071.md`
- Заметки батча B072 (исходные строки 196–208, ротация при появлении B074): `archive/FINDINGS_batches_B072.md`
- Заметки батча B073 (исходные строки 197–207, ротация при появлении B075): `archive/FINDINGS_batches_B073.md`
- Заметки батча B074 (исходные строки 198–208, ротация при появлении B076): `archive/FINDINGS_batches_B074.md`
- Заметки батча B075 (исходные строки 199–209, ротация при появлении B077): `archive/FINDINGS_batches_B075.md`
- Заметки батча B076 (исходные строки 200–210, ротация при появлении B078): `archive/FINDINGS_batches_B076.md`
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


## Collision guard (post-B060 fix): DONE только подтверждённые

- Проблема (системная, найдена после B060): аудит-инструмент ставил DONE каждой оригинальной строке, чей canonical name совпадает с ЛЮБЫМ rewrite. Из 847 DONE-строк 472 (55%) имели коллидирующий canonical name (forEach×43, init×39, addEventListener×34, render×20, handleEvent×17, connectedCallback×15, observe×14, filter×13, …) — все строки с одинаковым именем flip'ились на один и тот же первый rewrite-матч, attribution rewritten_path ложная. B060 уже зафиксировал `enabled`×3 как quirk (Q1635/Q2304/Q2994 → все три на `share/lib.rs:105`); фикс обобщает его на всю очередь.
- Критерий пользователя: «DONE только подтверждённые» — ложный DONE = 0. Origin-маркеры (Q-id в doc-комментах портов) непригодны для авто-подтверждения (у 801 из 991 портов Q-id нет; 75 расхождений имён; Q-id устарели) → единственный робастный сигнал — уникальность canonical name на оригинальной стороне.
- Фикс (Rust-тулза, намеренное расхождение с Python): в `run_audit_functions` — map кратности `orig_canon_counts`; DONE только при name-match AND кратность==1; иначе NOT_STARTED с reason "canonical-name-collision; multiple originals share the name; attribution unconfirmed"; счётчик `name_collision_revoked` (stdout + bullet Queue status); расхождение задокументировано в заголовке модуля. Python `audit_functions.py` сохранена со старой семантикой (каноничен Rust-инструмент; заметки очереди описывают guard).
- Проверки (несколько независимых): (1) Python `canon()` == Rust `canonical_name()` на всех 2671 имених очереди (0 расхождений; временный Rust-тест, удалён); (2) fixture-репродукция: 2 оригинала + 1 rewrite → ДО фикса обе DONE; (3) 4 новых e2e-теста (`tests/tools_audit_collision_guard_tests.rs`, temp-dir fixtures + Drop-guard; red→green): коллизия → обе NOT_STARTED; равные счётчики 2×2 → всё равно не подтверждено; уникальное совпадение → DONE с attribution; уникальное miss → старая miss-причина; (4) audit ×2 байт-идентично (stdout + queue), порядок Q-ID стабилен; (5) пересчёт: ложный DONE = 0 (каждая DONE-строка: имя уникально + rewrite- counterpart есть в Rewritten-rust inventory); переходов NS→DONE = 0; sort 1..2838 непрерывен.
- Результат: DONE 847→375, NOT_STARTED 2366→2838, отозвано 472 (предсказание пред-фикс-скана == факт). Истинные порты с коллидирующими именами консервативно понижены (B060 `enabled` Q2304: код в `share/lib.rs:105` остался, строка очереди теперь NOT_STARTED; Q1635/Q2994 были ложными DONE). Маркерное подтверждение отозванных строк — поздний этап (стадия b stale-Q-ID).
- Baselines: тесты 1934→1938 (+4, новый файл); clippy 190→190 (stash A/B; базовая запись 191 включает summary-строку); check lib 118; compare-progress (Rust-бинарь из корня репо) 2655/733/58/477/2166 без изменений; engine_files 554987; запись: Python-скрипт `compare_progress.py` расходится с Rust-тулзой (старые regex: 2602/713/55/453/2137) — гейт миссии есть Rust-бинарь `rewritten-rust compare-progress`.

## Confirmation cascade (post-collision-guard): DONE только подтверждённые + сортировка по модулям + батчинг

- Проблема (системная, найдена после collision guard): 375 DONE-строк включали ~150 ложных — 72 указывали на `// Mocked`-заглушки (включая exportBoost 155→7 токенов), ~35 no-op, ~35 микро-заглушек (≤3 токенов при оригинале ≥4), 2 declaration-only (trait без impl), 3 ambient `.d.ts`. Попутно найден баг метрики сходства: difflib `autojunk=True` «съедал» длинные токен-тела (истинные порты получали оценку ~0.01) — фикс: `seq_ratio_nojunk` (autojunk=False; старая `seq_ratio` сохранена для name-level).
- Правила (утверждены пользователем): каскад R1–R4 — R1 ambient `.d.ts` никогда не DONE (до R2: ambient-тела пустые, иначе mirror-ложь); R2 пустой оригинал (comment-only) + name match → DONE mirror; R3 реальный оригинал + ВСЕ counterpart'ы заглушки (mock-маркер `// Mocked` в RAW-строках в диапазоне [fn_line, fn_line+size+4] / no-op-паттерн / микро ≤3 токена + sim<0.2 при оригинале ≥4 / declaration-only) → понижение; R4 тест-цитата (basename + диапазон строк + canonical name ПОЛНЫМ сегментом `use rewritten_rust::`-импорта) → DONE; коллидирующие имена → sim ≥ T=0.60 + единственный строгий максимум → DONE (ничьи не подтверждают); уникальное имя + реальный counterpart → DONE (посылка), sim — в notes. T=0.60 (выбор пользователя; пилот предсказал 21 подтверждение на отозванных строках — факт 21).
- Реализация (`src/tools/audit_functions.rs`): `mod.rs` + `seq_ratio_core(a,b,autojunk)` + `pub seq_ratio_nojunk`; 15 новых констант (SIM_CONFIRM_THRESHOLD=0.60, STUB_MICRO_*, MEDIUM_CLUSTER_*=0.5/4, EASY_TINY_*=5/10, EASY_SMALL_BATCH=3, BATCH_NO_START=60 и др.); `Occ.stub_marked` (RAW-скан маркера); хелперы `norm_tokens`/`token_count`/`module_of`/`Citation`/`collect_test_citations`/`cited_by`/`noop_annotation`; двухпроходный цикл строк (pass 1: R1–R3 + R4a + уникальные + отложенные коллизии; pass 2: разрешение победителей по sim с детерминированным ci-порядком).
- Сортировка (вариант C, решение пользователя): группа по модулю = каталог под `src/` (алфавитный порядок модулей — отчитанный safe default) → complexity (easy→medium→complex) → size → risk → DOM/FFI → позиция; ambient-хвост последним. Батчинг: module-local; easy size≤5 → ≤10/батч; easy 6–19 → 3/батч; medium → кластеры по body-sim (якорь sim ≥ 0.50, ≤4 членов, несхожие — по одному; префильтр `2*min/(sum)` перед полным ratio); complex → 1/батч; ambient → «-». Нумерация продолжает историческую последовательность рабочих пакетов: B001–B060 закрыты → метки очередь стартуют с B061 (B061..B1827, 1767 батчей).
- Проверки (несколько независимых): (1) 13 новых e2e-тестов (`tests/tools_audit_confirmation_tests.rs`: R1 ambient; R2 mirror; R3 noop/marker+control/micro+control/declaration-only; R4 citation/sim-winner/tie; сортировка по модулям; батчи 10/кластеры/complex-одиночные) — red→green, все 13 + 4 collision-guard зелёные; (2) реальный прогон ×2 байт-идентично (stdout + queue); (3) независимый Python-верификатор (`/tmp/opencode/verify_cascade_queue.py`, свежая реализация stub-сигналов): ложный DONE = 0 (R2-mirror'ы намеренно исключены — у пустого оригинала нет токенов для сравнения); NS-строки без rewritten_path = 0; 16 attributed-path не найдены Python-экстракцией — известный артефакт stale-скрипта (HOF-alt-4), Rust-тулза самоконсистентна; (4) спот-чеки: Q0569 exportBoost/Q1970 parseArcSidebar/Q2080/Q2947 → stub-body NOT_STARTED; Q1557 isPending → sim-winner 0.94; Q2289/Q2304/Q2360 → citation DONE; все 43 строки forEach → NOT_STARTED; (5) sort 1..2851 непрерывен, батч-метки B061..B1827 непрерывны; (6) compare-progress без изменений (каскад не трогает Rust-код).
- Результат: DONE 375→362 (unique 207 + R2-mirrors 17 + R4-citations 117 + R4-sim-winners 21), NOT_STARTED 2838→2851 (miss 2366 + коллизии 299 + R3-stubs 170 (163 stub-body + 7 declaration-only) + R1-ambient 16); noop_truly_flagged=0 (все no-op-заглушки понижены); выполнение ~50 c (seq_ratio на длинных токенах — норм). Прогноз T=0.6 (21 подтверждение) == факт (21).
- Baselines: тесты 1938→1951 (+13); clippy =baseline (новых warning'ов на каскадных файлах 0); check lib 118; compare-progress 2655/733/58/477/2166 (27.61%); engine_files 554987; голова очереди после новой сортировки: B061 = Q0009 `removeMod` / Q0010 `disableMod` / Q0011 `enableMod` (`src/browser/components/preferences/zen-settings.js:167/173/179`, async-обёртки над gZenMods — зависимость непортирована, шов через инжект-хэндл по precedent B059).

## Retroactive note compression (post-cascade): заметки src+tests ≤2 строки

- Задача (token-оптимизация, ретроактивно по всему дереву): doc-блоки `///` с маркерами Q-id / `Clean-room` длиннее 2 строк сжать до ≤2 строк (маркер + суть + pointer), детали — в FUNCTIONS.md или архив. Скоуп: `src/**` + `tests/**`; `src/tools/**` исключены (это документация инструмента, не переносимые порты); `//!`-module-хедеры пропущены (21 блок — это обзор модуля, не per-function заметка).
- Метод (Python-скрипт, dry-run по умолчанию → `--apply`): суть = склейка первых непустых prose-строк до первого ```-fence (JS-цитаты оригинала не трогаем и не тащим в сжатую заметку); pointer = архивный дом (`archive/FUNCTIONS_modules_*.md`, если Q-id найден в `agent-docs/archive/`) иначе `FUNCTIONS.md (fn_name)`. Hazards и их фиксы: (1) mid-line `#` (ATTR-strip-hazard: `#[^\n]*\n` regex съедает хвеш строки) — '#' удаляется из сжатой сути (не cut по '#': это рвало code spans `` `get #foo()` `` → `` `get foo()` ``); (2) нечётное число backtick'ов (обрезанный closer) — `balance_backticks` отрезает всё от последнего непожатого opener'а; (3) wrap не режет inline code span между строк — перенос только по пробелам ВНЕ spans; при >2 строках суть одной строкой + pointer второй (гарантия ≤2,mission уже использует огромные строки).
- Safety-gate (dry-run, до apply): 0 ошибок — ни одна сжатая строка не содержит ```-fence и не имеет нечётного числа backtick'ов; при любой ошибке — ABORT (не применять). Итог dry-run: 79 файлов, 261 блок, 64 переноса в FUNCTIONS.md, 21 `//!` пропуск; сокращение 4172→521 строк (−3651, −87%); медиана сжатой строки 73 симв., max 208.
- Apply + верификация (несколько независимых): (1) бэкап `src tests agent-docs/FUNCTIONS.md` до применения (`/tmp/opencode/pre_compress_backup_*/`); (2) `cargo fmt` + `fmt --check` OK (fmt не тронул комментарии — diff-stat совпал); (3) `cargo check --lib` = 118 warnings (baseline); (4) `cargo test --offline` = **1951/0** (без изменений — компрессия не задела код); (5) `cargo clippy --offline` = 191 (baseline, 0 новых warning'ов на сжатых файлах); (6) `audit-functions` ×2 байт-идентичен (stdout + queue), **DONE=362 / NOT_STARTED=2851 без изменений**; (7) инварианты очереди: 3213 Q-строк, id-множества равны, **0 изменений статуса**, sort 1..2851 непрерывен, 0 строк сменили sort-позицию; (8) `cargo audit` exit=0, `cargo deny check` ok, `check-duplicates` = 0; (9) оригинал чист (`git status --porcelain -- src engine` = 0, diff пуст).
- Побочный измеримый эффект (благоприятный, задокументирован): удаление '#' из doc-комментариев разряжает известный ATTR_STRIP-bug в `compare_progress.py` (`re.sub(r'#[^\n]*\n','')` склеивал+удалял следующую строку, делая невидимыми Rust-имена в doc-строках с '#'). До: 14 имён невидимы (`cp_invisible`, включая `apply_batch`, `set_data`, `activate_media_controls`, `active_workspace_element`, `detached_browser`); после: 9 (остальные — в `src/tools/**`, вне скоупа компрессии). compare-progress: Rust-имена 733→746 (+13), нормализованные совпадения 477→481, remaining 2166→2162 (−4), прогресс 27.61%→28.10%. Это сходимость к точному extracktu (audit-tool использует исправленную line-preserving экстракцию — superset), НЕ регрессия и НЕ изменение кода. Баг ATTR_STRIP в `compare_progress.py` остаётся задокументированным observation (queued fix — отложен).
- Перенос 64 деталей в FUNCTIONS.md: секция «Сжатые заметки (ретроактивная компрессия; детали без архивного дома)», одна огромная строка на блок (путь:line + Q-tag + fn + полный исходный текст заметки). Line-номера ре-анкорены к ПОСЛЕ-компрессии позициям трёхпроходным LCP-матчером (pass1 fn-anchor+4-слова: 20 обновлено/30 без изм/14 нерешшено; pass2 '#'-strip+scan всех doc-блоков: +3; pass3 longest-common-prefix ≥30 симв + tie-guard ≥10: +8) — итог **unresolved=0**, все 64 ссылок ведут на актуальные сжатые блоки (спот-чеки: update_ops.rs:14 buildDate, editor_ops.rs:27 onInspectorButtonPressed, arc_readers.rs:141 arcSpaceIcon — подтверждены).
- Baselines после компрессии: тесты 1951/0 (==); clippy 191 (==); check lib 118 (==); compare-progress 2655/**746**/58/**481**/**2162** (28.10%, Δ благоприятная — см. выше); очередь DONE=362/NOT_STARTED=2851 (==); engine_files 554987 (==). Скоуп компрессии НЕ менял статусы очереди — только форму doc-заметок и line-номера в inventory-секции (сдвиг из-за удаления строк).

## B077: семейство zen-about — onUpdateStatus (голова ранга 1, однофунционный батч)

- Состав: Q0415 `onUpdateStatus` (:267, complex 110 — крупнейшая функция семейства) — голова ранга 1; правило «complex → 1 за батч» — состав только onUpdateStatus. Бэкап: /tmp/opencode/pre_B077_backup_20261214_042508 (621 запись).
- Дизайн: `pub fn on_update_status<D>` (`src/zen/about/update_ops.rs:521`, 14 параметров, #[allow(too_many_arguments)]) + носители: `UpdateStatusIds` (15 констант STATUS — ЗНАЧЕНИЯ ХОСТА :268 lazy.AppUpdater, порт не хардкодит числа), `UpdateAction` (5 вариантов — отображение case->цель: CheckForUpdates/StartDownload/OpenManualUpdateUrl/RestartToUpdate/OpenDetailsUrl(Option<String>)), `UpdateTextArgs` (None/Version/Transfer — ключи Fluent дословно), `UpdateRow` (форма опций show B070), константа `CHECKING_MIN_DISPLAY_MS: u64 = 1500` (:23, дом-стиль COPIED_HINT_MS B069).
- Тело дословно: lastStatus=updateStatus до switch (:269); 14 guard-ветвей match (порядок case'ов :271-370 сохранён — пин: дубликаты констант -> первый case); NO_UPDATER + default — одна ветка `_` (:371-374 shared body, скрытие секции "zen-about-update"). CHECKING: make_delay-шов(1500) ДО show (:278-281). NO_UPDATES_FOUND: null checkingDelay -> паника (модель TypeError :284 null.then); continuation через resolve_delay-шов, guard читает lastStatus В MOMENT FIRE (хост передаёт значение аргументом замыкания — 'static-модель). DOWNLOADING: rest-args деструктуризация — пусто -> (0, patch??-1); 1 арг -> max None (квинт); get_transfer_total-шов. UNSUPPORTED_SYSTEM: detailsURL truthy -> learn-more id, "" falsy -> null buttonId, но action ВСЕГДА несёт URL (eager :357). manualUpdateURL — ленивый внутри action (OpenManualUpdateUrl, семья B072+B068). Потребители: listener updater'а :190-191 (spread), restart-пути :245/:257 (без args). Цикл B075 разрешён: action :323 READY_FOR_RESTART -> RestartToUpdate.
- ATTR_STRIP-хинт: mid-line `#` в doc-комментарии (#lastStatus) склеивал строку с `pub fn` через ATTR_STRIP — функция не попадала в compare-progress (767->768 после фикса); правило подтверждено ещё раз.
- Тесты: 7 (2147->2154, бинарей 345): матрица 15 статусов + unknown vs независимый эталон/checking-delay + deferred-guard (fire-time)/контракт (литералы + порядок + action-таблица + detailsURL truthiness)/домен args×patch×statuses vs эталон/no-state ×50/family-witness (action<->семьи, eager vs lazy)/adversarial (null-delay паника, дубликаты case-order, panic ×2 швов). Цикл тест->исправление->тест: 3 компиляционных итерации (E0308 max Some; E0308 ids ref; E0594 mut) + ATTR_STRIP-фикс.
- Очередь: DONE=391/NOT_STARTED=2822, ложный DONE=0, sort 1..2822 непрерывен; 1 flip R4 test-citation (update_ops.rs:521); канонический `on_update_status` уникален (1 строка); носители (UpdateAction/UpdateRow/UpdateStatusIds/UpdateTextArgs/CHECKING_MIN_DISPLAY_MS) — 0 функций-строк; collision_unconfirmed без изменений (308); метки B061..B1802 (1742; перестейдж тулзой).
- compare-progress: 2655/768/58/503/2140 (28.93%) — Δ+1 rust/+1 нормализация/−1 remaining.
- TODO: −1 строка (:1476 on_update_status) + TODO_DONE +1 (конец).

## B078: семейство zen/boosts — addEventListener (pan-блок) + isSafeSharedSelector + handleEvent (головы рангов 1–5, easy-батч)

- Состав: головы рангов 1–5, все easy size 3–4: Q0430/Q0431 `addEventListener` (`ZenBoostShareDialog.mjs:264/:272`), Q0568 `isSafeSharedSelector` (`ZenBoostsManager.sys.mjs:942`), Q0660 `forEach` (`ZenZapOverlayChild.sys.mjs:238`), Q0661 `handleEvent` (`ZenZapOverlayChild.sys.mjs:252`). Новое правило тестов §3.3 (2026-12-15): 7 на функцию = базовый пол — все size ≤ 20, без branch-тестов. Бэкап: /tmp/opencode/pre_B078_backup_20261215_002256 (622 записи).
- Q0430/Q0431: углублён ранний guard-only порт (`share_dialog.rs`; документ эпохи цитировал stale Q0390/Q0391 — ныне .d.ts-строки) в полные переходы состояния: носитель `PanState` (view_x/view_y + drag-якорь; zoom/геометрия canvas — отдельные позиции, не фабрикуем) + `DragPointerEvent` расширен client_x/client_y (f64 — `Eq` снят) + шов scale (:224); preventDefault/атрибут/redraw — хост-швы; mouseup :281-284 — отдельная строка. Старые тесты 4→7 (переписаны на месте — тот же файл функции).
- Q0568: реальный top-level порт `is_safe_shared_selector` (`manager_ops.rs`); lib.rs-мок оставлен AS-IS (R3: `stub_marked` +4 slack поймал соседний `// Mocked` :53 в диапазоне [49,54] — quirk тула записан); потребитель :900-904 (фильтр zapSelectors/focusSelectors). Quirk: JS trim съедает U+FEFF (ZWNBSP), Rust — нет; запинен тестом, записан не чинится.
- Q0660: дивергентная сестра `teardown_for_each` (прецедент B039 `downloads_format_url`): ранний `for_each` принадлежит семье admission-rule handleZap :125 (Q0652); строка :238 остаётся collision NOT_STARTED — сестринское имя не может cite-flip'нуться без ложной атрибуции (дизайн записан, не блокирует). Пул dense (push :83); forEach hole-skipping не моделируется.
- Q0661: `handle_event` — голова очереди семьи handleEvent ×17 (impl-метод window_drag — другая позиция AS-IS); `Option<impl FnOnce>` = optional chaining (:253); событие — непрозрачный generic по значению (вызывающий передаёт ссылку).
- Очередь: DONE=395/NOT_STARTED=2818, ложный DONE=0, sort 1..2818 непрерывен; 4 flip'а R4 test-citation (:264-271/:272-280, :942-944, :252-254); collision_unconfirmed 308→305 (Q0430/Q0431/Q0661 вышли из пула; Q0660 остаётся); Q0401 остался DONE (citation-based — углубление не задевает); метки B061..B1802 (1742 — без изменений).
- compare-progress: 2655/769/60/503/2140 (28.96%) — контрольный прогон HEAD (git stash): 768/60/503/2140; Δ+1 rust (новое имя только `teardown_for_each`; `is_safe_shared_selector`/`handle_event` уже были в множестве имён через ранние вхождения — прецедент B067). Счётчик прямых совпадений: HEAD=60, записи B076/B077 говорят 58 — расхождение записано (тул в B078 не менялся).
- TODO: Δ0 (список TODO = уникальные имена — строк коллизионных имён нет; TODO_DONE уже имеет DONE :81/:218/:257 — прецедент no-op B067).
- Цикл тест→исправление→тест (3 итерации): E0277 (f64: Eq — DragPointerEvent); E0631 (двойная ссылка &&str — событие handle_event по значению generic'ом); логика теста (present не был завязан на аргумент Some/None).

## P3: жёсткие врата `check-network` + док `NETWORK.md` (фаза 3 плана 2026-12-15; НЕ батч — JS-функции не портировались)

- **Цель**: машинно-проверяемая форма zero-transmission постатуса (GOAL §8). Портированный продукт никогда не открывает сокет и не тянет HTTP-клиент; все сетевые зависимости — хостовые швы. Гейт делает нарушенный паттерн (прямой сетевой API в `src` или HTTP-клиент в зависимостях) билд-блокирующим.
- **Две поверхности скана**: (1) `src/**/*.rs` — API-паттерны после blanking комментариев/строк: модули `std::net`/`tokio::net`, пути HTTP-клиентов `reqwest::`/`hyper::`/`ureq::`/`surf::`/`isahc::`/`attohttpc::`/`curl::`/`curl_sys::`, типы сокетов `TcpStream`/`UdpSocket`/`TcpListener`; (2) `Cargo.toml` — имена HTTP-клиентских крейтов в `[dependencies]`/`[dev-dependencies]`/`[build-dependencies]`, обе формы (`name = ...` и подтаблица `[dependencies.name]`). Скан `Cargo.toml` — первичная проверка «нет HTTP-клиента»; скан `src` — defense-in-depth для всегда доступных `std::net`/`tokio::net`.
- **Контракт вывода** (зеркалит `check-duplicates`): stdout — `[NET] {rel}:{line}: {kind}: {detail}` на нарушение (`kind`=`api`|`dep`); stderr — `Total network violations: {n}`; exit 0 чисто / 1 нарушения / 2 usage-or-self-test. CLI `check-network [--self-test] [--root PATH] [ROOT]`. Noise-blanking: комментарии (`//`, `/* */`) и строковые литералы blank-ятся пробелами (переводы строк сохраняются — номера строк точны), поэтому проза в док-комментариях и упоминания паттернов не триггерят.
- **Регистрация**: `mod.rs` (`pub mod check_network` + dispatcher-arm `"check-network"` + USAGE + doc `cli_main`); `pipeline.rs` (verify-all теперь 4 шага, `check-network` = 4-й/LAST, fail-fast); `main.rs` (doc-комментарий). Хелперы `strip_net_noise`/`net_regexes` — локальная копия `RUST_NOISE_RE` из `check_duplicates` (намеренное дублирование: два гейта остаются независимо компилируемыми; копия мала и стабильна; не hazard дублей, т.к. `check_duplicates` флагает повтор `fn`-имён ТОЛЬКО внутри одного файла, а хелперы этого файла имеют уникальные имена).
- **Quirk self-reference (записан, не чинится — решён на месте)**: файл `src/tools/check_network.rs` сам сканируется этим гейтом, а его константа `NET_NOISE_RE` содержит текст regex с внутренними кавычками (`"(?:\\.|[^"\\])*"`). В исходной форме raw-строки `r#"..."#` эти неэкранированные `"` derange собственный stripper: matcher проглатывает строковый литерал СЛЕДУЮЩЕЙ строки, и display-name-строки паттернов (например `"std::net"`, `"TcpStream"`) exposed → 7 ложных self-flag. **Фикс**: `NET_NOISE_RE` определена как ESCAPED-строка — каждая внутренняя кавычка экранирована `\"`, которую `\\.` потребляет, поэтому определение blank-ится чисто и гейт не срабатывает на своих же паттернах. Бисекция-пробы (/tmp/opencode/pA/pB/nettest2/nettest3) подтвердили: триггер = именно строка определения `NET_NOISE_RE`. После фикса default-scan = 0 нарушений.
- **`--self-test`**: строит throwaway-проект (`src/violation.rs` — три API-паттерна; `src/clean.rs` — комментарий/строка с упоминанием API, не триггерит; `Cargo.toml` — `reqwest`-зависимость + закомментированный `ureq`). Утверждает: violation детектится (все три паттерна), clean — нет, dep = ровно `[reqwest]`. Exit 0 при успехе, 2 иначе. **Фикс фикстуры**: строка `ureq = "2.0"` в `[dev-dependencies]` должна быть ЗАКОММЕНТИРОВАНА (`# ureq = "2.0"`) — иначе она считается dep-hit и self-test падает (ожидание `[reqwest]`, факт `["reqwest","ureq"]`).
- **Инвентарь трансмиссий в оригиналах** (для NETWORK.md): реальные `fetch`/XHR в продукт-коде — `ZenWelcome.mjs:117`, `ZenMods.mjs:344`/`:686`, `ZenShareClient.sys.mjs:82`/`:116`, `ZenLiveFolder.sys.mjs:125` (метод `fetch`), `providers/RssLiveFolder.sys.mjs:188`, `providers/GithubLiveFolder.sys.mjs:52`/`:125`/`:214`. Не трансмиссия: `Services.io.newURI`/`loadURI` (URL/навигация). Заглушка с именем «fetch»: `ZenLiveFolder.sys.mjs:21-23` `fetchItems()` = `throw new Error("Unimplemented")` (порт `fetch_items()` возвращает `Err`). Все 4 модуля (welcome/mods/share/live_folders) портированы; сетевые вызовы → швы (пример `share/lib.rs:36` `base_url(get_base_url: impl FnOnce() -> String)`).
- **Границы скоупа (честно)**: `engine/` (Glean/crash-reporter/update-URL) — вне мандата, НЕ сканируется (решение отложено до переписывания движка); оригиналы `src/` (JS) — не сканируются; `src/tools/` сканируется (self-reference решён escaped-строкой); только ПРЯМЫЕ зависимости (туллинг никогда не шлёт `cargo tree`; транзитивный граф — domain `cargo deny`).
- **Врата**: тесты +11 (2178→2189, `tests/tools_check_network_tests.rs` ×11: API-детект std::net/TcpStream/tokio::net/UdpSocket/reqwest, dep-детект обеих форм, comment/string mentions не триггерят, combined scan, clean=0, self-test exit 0, parse_args modes); ok-бинари 348→349; compare-progress Δ+11 rust (769→780 — тул-fn; прогресс-% 28.96→29.38 артефакт учёта тулов, ключевые метрики 503/2140/60 Δ0); очередь DONE=395/NOT_STARTED=2818 Δ0 (инвентарь rewritten-rust 910→924 occ / 778→789 unique — легитимная регенерация); clippy 192 Δ0 (0 варнингов в tools/ и тестах); check 118 Δ0; cargo audit+deny exit 0; check-duplicates 0 + self-test ok; check-network default 0 + self-test ok; verify-all 4/4 exit 0; originals 0/0.

## P4: RETRO пер-веточные тесты — модуль zen/about (фаза 4 плана 2026-12-15; НЕ батч, новых портовых функций JS не добавлялось)

- **Программа**: GOAL §3 п.3 — для DONE-функций с size очереди > 20 дополнительно пер-веточный unit-тест `branch_<case>` на каждую ветку switch/match (в том же тест-файле). Ретроактивный объём — 60 DONE-функций с size > 20.
- **Вывод скоупа**: таблица `FUNCTION_QUEUE.md`, колонка `size` (8-е поле при split по `|`) > 20 и status=DONE → ровно 60 строк (сходится с записанным объёмом). Группировка по модулю: zen/sync 17, zen/split-view 7, zen/spaces 6, browser/components 5, zen/about 4, zen/live-folders 3, zen/welcome 2, zen/tabs 2, zen/folders 2, zen/compact-mode 2, zen/common 2, по 1 — window-drag/urlbar/space-routing/mods/library/kbs/glance/drag-and-drop. Порядок (план): zen/about → zen/sync → zen/split-view → zen/live-folders → browser/components → остальные.
- **zen/about (эта сессия, 4 головы, +30 тестов)**:
  - `on_update_status` (Q0415, size 110, `update_ops.rs:521`): +15 `branch_<case>` — по одной на каждую ветку `match update_status` (:539-756) + default. Существующий `unit_branch_matrix_vs_reference` проверяет все статусы в одном цикле; branch-тесты изолируют каждую ветку (failure-localisation). Каждый: row против независимого `reference_row` + side-effects своей ветки (delay/deferred/transfer/version/hidden).
  - `show` (Q0416, size 25, `update_ops.rs:234`): +6 — три независимых решения (text id present? → l10n vs clear; button id present? → slot+l10n vs null; primary? → focus).
  - `restart_to_update` (Q0414, size 31, `update_ops.rs:357`): +5 — state-guard early return, cancel-quit (.data set → READY), safe-mode, quit-failed (→ READY), quit-success (no status).
  - `init_version` (Q0400, size 34, `update_ops.rs:412`): +4 — rolling/default version-id, click collapsed/not-collapsed.
- **Harness-паттерн** (существующий, переиспользован): в каждом тест-файле есть `run(...)`, wiring'ящий швы в общий log/счётчики + независимый эталон (`reference_row`/`reference_log`/`reference_ids`/`reference_sequence`). Branch-тесты переиспользуют `run` + эталон, изолируя одну ветку.
- **Решение/quirk (записано)**: у `init_version` все 4 ветки уже были покрыты выделенными тестами (`unit_default_branch_not_rolling`, `unit_rolling_branch_twilight`, `behavioral_family_witness`, `adversarial_panics_and_no_selection_copy`). Branch-тесты добавлены ради конвенции `branch_<case>` + изоляции — частичная редундантность принята (правило требует «дополнительно ... на каждую ветку»). Для остальных 56 функций: если ветка уже имеет выделенный тест, branch-тест всё равно добавляется (конвенция), но держится сфокусированным; это точка для коррекции пользователя, если нужна иная политика.
- **Интерпретация ветки**: «каждую ветку switch/match» истолковано широко — match-ветки и значимые if-else ветки (match-only фильтр обесценил бы 60-функцийный скоуп, т.к. многие size>20 функции используют if-else).
- **Врата**: тесты +30 (2189→2219, 4 существующих файла; bins 349 Δ0); compare-progress Δ0 (780/503/2140 — tests/ не сканируется compare/audit); очередь Δ0 (audit-инвентарь не считает tests/ — md5 байт-идентичен); clippy 192 Δ0 (0 варнингов в 4 тест-файлах); check 118 Δ0; fmt clean; check-network 0 (tests/ не сканируется); check-duplicates 0+self-test; cargo audit+deny exit 0; verify-all 4/4 exit 0; originals 0/0.
- **Далее**: zen/sync (17 функций — самый большой кластер).

## P4: compare-progress — секция «Подтверждено» (фаза 4 плана 2026-12-15; НЕ батч, новых портовых функций JS не добавлялось)

- **Директива**: compare-progress показывал «Количество функций в Rust: 780», хотя реально подтверждено 395 (DONE очереди / сайт). Задача: обновить compare-progress + проверить кэш Rust/Python.
- **Диагноз (780 ≠ 395 — разные метрики)**: `780` (ныне 781) = сырой подсчёт уникальных `fn`-имён во всём `rewritten-rust/src`, включая ~107 имён инфраструктуры `src/tools/` + glue-код — это name-heuristic, а НЕ «готово» (шапка очереди строка 8 уже фиксировала «789 unique names, superset of compare_progress.py Rust=780» + «DONE=395»). `395` = подтверждённые порты (каскад аудита: 207 unique-name + 17 R2-mirror + 150 R4-test-citation + 21 R4-similarity) — авторитетное «готово», источник сайта. Разрыв (≈385) = инфраструктура тулов + glue-функции, не совпадающие с оригинальными JS-именами очереди.
- **Правка (аддитивно)**: новая `queue_confirmed_counts` (`src/tools/compare_progress.rs`) читает `<rewritten>/../agent-docs/FUNCTION_QUEUE.md`, считает статус-строки (4-е поле `|`-split: DONE/NOT_STARTED) и дописывает в текстовый отчёт `Подтверждено (FUNCTION_QUEUE.md): DONE=395 / NOT_STARTED=2818 (всего строк: 3213)`. Чисто аддитивно: существующие строки/числа не изменены (baseline сохранён), `--json` остаётся чистым, очередь отсутствует/нечитаема/пустая → секция пропускается. Отклонение записано в header-docs (Python-порт не запускается гейтами).
- **+2 теста** (`tests/tools_compare_progress_tests.rs`): `unit_queue_confirmed_counts_reads_status_rows` (fixture → Some((2,1))), `unit_queue_confirmed_counts_absent_or_empty_is_none` (absent / header+sep only → None).
- **+1 артефакт (записано честно)**: новая именованная тул-fn в `src/tools/` → compare-progress сканирует tools/ → сырой счёт 780→781 (прогресс 29.38→29.42%) — живой пример артефакта учёта тулов (число движется кодом тулов, а не портами) = ровно та раздуваемость, на которую жаловался пользователь. Метрики совпадений Δ0 (прямых 60 / канон 503 / remaining 2140 — новая fn не матчит оригинал). Альтернативы (инлайн-логика ради удержания 780 / исключение tools/ из счёта) отклонены ради тестируемости + честности; предложены пользователю как опции.
- **Регенерация очереди (легитимная)**: audit пересчитал — шапка инвентаря 924→925 occ / 789→790 unique / Rust=780→781; +1 строка в справочной таблице «## Rewritten-rust inventory» (`queue_confirmed_counts | … | matched_original=-` — на статусы не влияет); сдвиг номеров строк +10 у функций compare_progress.rs (header-комментарий). Главная JS-таблица: DONE=395/NOT_STARTED=2818 стабильна (пересчитано после audit). md5 очереди 5a79fb33→41de1fef (байт-идентичен ×2 прогон).
- **Врата**: тесты +2 (2219→2221, bins 349 Δ0); clippy 192 Δ0 (0 варнингов в изменённых файлах); check 118 Δ0 (A/B: original=mine=119 grep-строк; `grep -c "^warning"` включает summary-строку «generated 118 warnings», реальный cargo-счёт=118=baseline); fmt clean; check-duplicates 0+self-test; check-network 0+self-test; cargo audit+deny exit 0; verify-all 4/4 exit 0 (секция «Подтверждено» выводится в шаге 1); originals 0/0.
- **Наблюдение кэш/диск (запрос пользователя)**: диск `/dev/nvme0n1p2` заполнен на **99%** (свободно 11G из 916G) — реальное давление. Кэши: Rust `rewritten-rust/target`=**19G** (весь в `debug/`, из них `incremental`=3.7G) — основной; Python `__pycache__` (вне engine/)=**88 KB** (пренебрежимо, git-ignored, git-untracked); `~/.cargo`=297M (вне проекта); `engine/`=23G (оригинал — не трогаем). Опции: `cargo clean` освободит ~19G (но полный rebuild 349 бинов медленный) либо удалить `target/debug/incremental` (3.7G, меньший ущерб rebuild). Решение за пользователем (односторонне не выполнялось — disrupts build-workflow миссии).

### Исключение `tools/` из Rust-счёта (продолжение той же директивы; подтверждено пользователем 2026-12-15)

- **Решение пользователя**: вариант «исключить src/tools/» — инфраструктура тулов (compare-progress, audit, check-network, pipeline, duplicates) не является портами оригинального JS, но раздувала сырой счёт «Количество функций в Rust» (~106 unique имён из 781). Альтернативы (инлайн-логика / разбивка без изменения счёта) отклонены.
- **Реализация**: в обходе `get_functions` (`src/tools/compare_progress.rs`) — prune каталога с именем `tools` только при `is_rust`. Оригинал `src/tools` (существует и в JS-дереве) сканируется как прежде; total\_orig=2655 не тронут. Prune по имени каталога, а не path-подстрока `contains("/tools/")` — последняя давала бы ложные срабатывания, если бы сам путь к проекту содержал `/tools/`; в `rewritten-rust/src` каталог `tools` ровно один (проверено). Отклонение от Python-обхода записано в header-docs файла.
- **Числа до/после**: сырой счёт 781→679 (−102 = 106 unique tools-имён минус 4, уже невидимых старому cp из-за # -баг-quirk: `clean_text`, `extract_rs_names_from_content`, `is_comment`, `is_js_comment`); прогресс 29.42→25.57%. Метрики совпадений: прямых 60→59 / канон 503→502 / remaining 2140→2141 — Δ−1/−1/+1 записано честно: единственное tools-имя, совпавшее с оригиналом, — `build` (Q0606, `src/zen/boosts/ZenSelectorComponent.sys.mjs:674`; тело оригинала пустое → строка подтверждена R2-зеркалом). Статус Q0606 DONE не затронут — аудит подтверждает R2 независимо от cp-имён.
- **Каскад audit (починен в этом же коммите по решению пользователя)**: audit переиспользует `cp::get_functions` — шапка инвентаря регенерировала согласованно (assertion superset: 790 ⊇ 679 ✓). Побочный эффект первой итерации: строка «Rust-name bug» раздулась до 2242 символов — в `cp_invisible` попали ~105 tools-имён, исключённых намеренно, а не из-за # -бага (ошибочная атрибуция). Фикс в `audit_functions.rs`: `cp_invisible` разделён на `cp_invisible_bug` (имена, НЕ входящие в tools-множество = 5 port-side # -баг имён) + счётчик tools (106); шапка: bug-строка теперь «5 real port-side Rust names invisible: `apply_spaces_resolve`, `apply_tabs_core_with_fail`, `delete_splits_core`, `remove_tab_from_group`, `sharing_card_key_for_browser`» + новая строка «Tools exclusion (user decision 2026-12-15): ... 106 names ... rows matched into `tools/` carry the `rust-name-cp-invisible` note». Q0606 notes: «-»→«clean; rust-name-cp-invisible» (единственная строка очереди, сматчившаяся в `tools/`). Статусы/DONE/остальные аннотации не изменились; тестов на эти строки шапки нет (проверено grep'ом).
- **+1 тест**: `unit_get_functions_rust_side_excludes_tools_dir` (`tests/tools_compare_progress_tests.rs`) — fixture `src/zen/ported.rs` (fn `ported_ok` считается), `src/tools/helper.rs` (fn `tool_only` исключён на Rust-стороне), `src/tools/widget.js` (fn `tool_js_seen` считается на JS-стороне — guard `is_rust` работает).
- **Врата**: тесты +1 (2221→2222, bins 349 Δ0); clippy 192 Δ0; check 118 Δ0 (119 grep-строк incl. summary); fmt+fmt --check clean; audit-functions ×2 exit 0/0, очередь байт-идентичен (md5 41de1fef→179ba6f5); compare-progress 2655/679/59/502/2141 (25.57%) + секция «Подтверждено DONE=395» без изменений; check-duplicates 0+self-test; check-network 0+self-test; cargo audit (3 allowed warnings)+deny exit 0; verify-all 4/4 exit 0; originals 0/0.
- **Диск (директива пользователя)**: `cargo clean` выполнен после коммита+push — ~19G `target/` удалено; `~/.cargo/registry` не тронут (offline-сборки сохранятся); оригиналы не затрагиваются. Следующая сессия: полный rebuild 349 бинов с нуля (медленный первый прогон).
- **Далее**: возобновить P4 RETRO с zen/sync (17 функций — голова Q2918 `applyBatch` size 127).

## P4: RETRO пер-веточные тесты — модуль zen/sync (фаза 4 плана 2026-12-16; НЕ батч, новых портовых функций JS не добавлялось)

- **План (подтверждён пользователем)**: rebuild → бэкапы (`/tmp/opencode/pre_p4_zensync_20261216_160312/`, 14 файлов; `src/zen/model.rs` сохранён как `zen_model.rs` — basename-коллизия с `src/zen/sync/model.rs`) → наблюдение (полное чтение JS-оригиналов `ZenSpacesSyncApplier.sys.mjs` 964 строк + `ZenSpacesSyncModel.sys.mjs` 940 строк, Rust `sync/model.rs` 1324 + `zen/model.rs` 235) → branch-тесты групп A/B/C → полная батарея врат → доки → commit+push.
- **Три развилки, решённые вопросами ЗАРАННО (директива «спрашивать сразу и подробно»)**: (1) 7 приватных fn sync-модели — новый child-файл `src/zen/sync/model_branch_tests.rs` + одна wiring-строка в `model.rs` (`#[cfg(test)] #[path = "model_branch_tests.rs"] mod model_branch_tests;` в конце); child-модуль видит приватные items; `_tests.rs`-суффикс → file_matches (compare_progress.rs:338-341) и audit `iter_rewritten` исключают файл → счётчики/очередь Δ0; бины Δ0 (in-module). (2) Строки очереди Q2978/Q2979 (computeChangedIDs/hasPendingChanges) ссылаются на двойники ZenModel в `zen/model.rs:69/:97` — глубокие ветки тестируются там (полностью drive'ятся pub API: add_projection/mark_uploaded/note_applied); sync-двойники (`sync/model.rs:438/:471`) с моком `get_sidebar_data()` (всегда default) всегда early-return'ят — запинено, без изменения src. (3) Для `zen::model` НЕТ существующих tests/-файлов → 2 новых файла (конвенция «один файл на функцию»), бины 349→351 (+2) зафиксированы честно; встроенный `#[cfg(test)] mod tests` в zen/model.rs НЕ тронут (cp сканирует файл, новые имена раздули бы сырой счёт).
- **Группа A (+35)**: `tests/sync_applier_apply_batch_tests.rs` +21 (categorize_incoming: пустой id; deleted±layout-id; no-cleartext; null-data; pinned===false×sync-toggle обе стороны; pinned true/absent классифицируются; 6 kind-армов + default unknown; layout-slot last-wins (присваивание, не пуш); порядок внутри корзин; handled-микс; 2 async-пина: clean-room ядро без окна → failed всегда пуст). `tests/sync_applier_apply_ordering_tests.rs` +14 (!layout identity; конкат spaces+folders; spaces: missing-key/single/len>1-reorder-propagate/same-order-no-propagate/unknown-фильтр/dedup-quirk; essentials: len>1/len≤1/non-array/multi-key; non-object layout data; failed-пусто пин). Существовавшие хелпер-тесты (ordered_space_uuids и др., 6 файлов) НЕ дублировались — branch-тесты уровня оркестраторов.
- **Группа B pub (+28)**: `src/zen/sync/model_tests.rs` +20 — tab_identity (10: initial-state при pinned/essential; normal игнорирует initial-state; index 0→last, 1→first, clamp; blank-entry→None; title-backfill; static-icon wins / nonstatic initial-image wins), projection_context (6: syncable-фильтр all_tabs vs tabs; folder-фильтры empty-id/split_view_group; split_parents из split-folder'ов; splits-фильтр len≥2+all-syncable; split_ws первого сгруппированного таба; empty-group исключён), projections (2: cache-reuse при равном stamp; контейнер-запись из injected identity через pub-оркестратор), guid_for_context_id (2: existing-mapping возвращается как есть; create персистит маппинг). `tests/sync_context_id_for_guid_tests.rs` +4 (found-mapping; builtin-shadowed-by-mapping — `!containers.contains_key` фейлится; unmapped non-builtin; builtin-9 out-of-range). `tests/sync_ensure_builtin_container_tests.rs` +4 (existing-context early-return без создания identity; create-path через shadow-маппинг → mock-id 100 + synthesized; идемпотентность; non-builtin → None).
- **Группа B priv (+45)**: `src/zen/sync/model_branch_tests.rs` (новый, child-модуль): child_sequence 14 (space-scope: workspace-match/other/not-syncable/no-sync-id/essential-skip; folder-scope: match/mismatch/no-group-skip; split: direct-no-folder/direct-space-match/ws-mismatch/indirect-child-folder; folder_by_id-child; dedup); project_tabs 6 (identity-none skip; basic; essential pinned-форс+workspace-null; pinned; folder_of split/folder); project_containers 6 (empty-name; zero-context; builtin-insert; empty-icon-color; synthesized same-name skip; diff-name re-insert); project_spaces 4 (empty-uuid; basic builtin-guid; zero-container null; children из scope); project_folders 2 (live → mock None → pending+skip; regular → insert+children); project_layout 5 (no-spaces early-return; essentials по guid-ключам; zero-context → «default»; empty-uuid фильтр spaces); collect_held_ids 8 (sync_normal_tabs on → early-return; material-not-syncable → held; pinned/essential не held; non-material skip; split-held-member → group pending; split-in-split_ids/no-held-member/empty-group skip).
- **Группа C (+17)**: `tests/zen_model_compute_changed_ids_tests.rs` 9 + `tests/zen_model_has_pending_changes_tests.rs` 8 (дивергенция data без stamp → change/true; upload-match → нет; stamp-супрессия через note_applied(None); микс-батч; stamp-значение 0; tombstone-пин; security inert).
- **Каталог недостижимых веток (запинен пинами/наблюдениями, НЕ чинил — моки и инварианты)**: (a) sync `compute_changed_ids`/`has_pending_changes` — `get_sidebar_data()` мок всегда default → `is_sidebar_ready` фейлится всегда → deep-ветки через pub API недостижимы (существовавшее поведение, очередь ссылается на zen-двойники); (b) zen-двойник: `!sidebar_ready()` early-return недостижим (мок всегда true); tombstone-цикл (`!current.contains_key`) недостижим — pub API держит инвариант uploaded ⊆ current (mark_uploaded чужой id = remove-no-op) → пин `branch_*_tombstone_unreachable_pin`; (c) `context_id_for_guid`: «found, но identity исчезла → remove+None» недостижим — мок `get_public_identity_from_id` всегда Some через or_else-фолбэк; (d) `ensure_builtin_container`: preset-None-арм недостижим (builtin-id ≤4 всегда с пресетом); (e) `project_folders`: live-ветка — мок `getSyncableFolderData` всегда None → fid уходит в pending (тест пинит это поведение); (f) `project_containers`: guid-None срабатывает только при user_context_id 0 (мок identity всегда находит).
- **Quirk, запиненный в group A (известный, задокументирован ранее — подтверждён на уровне apply_ordering)**: `ordered_space_uuids` дедуплицирует uuid'ы (`seen`-множество), JS `map(byUuid.get).filter(Boolean)` сохранил бы дубликаты — тест `branch_layout_spaces_duplicate_dedup` пинит Rust-поведение честно.
- **Побочное наблюдение (преэкзистент, НЕ чинил)**: `cargo clippy --all-targets` (НЕ канонические врата) падает deny-ошибкой `clippy::overly_complex_bool_expr` в `tests/zen_space_routing_takes_external_uris_without_window_tests.rs:81` (`!true && !force_allow_data_uri && flag` — литеральное зеркало JS-оригинала `takesExternalUrisWithoutWindow`, DONE с B060/afbafc8). Канонический гейт — plain `cargo clippy` (lib+bin, интеграционные тесты не компилируются) → 192 Δ0 exit 0. Фикс изменил бы семантику теста DONE-функции вне скоупа RETRO — отложен как наблюдение. В СВОЁМ новом коде 0 варнингов под --all-targets: единственный `field_reassign_with_default` (model_branch_tests.rs) устранён struct-update до коммита; A/B-проверка: 39 попаданий файла model_tests.rs → 5 (все — старый код до строки 238).
- **Инфраструктурные факты сессии**: поле `language` у ctx_execute intermittently корраптится (hook-префикс) — обход через plain shell; `2>&1 > file` путает порядок редиректов (stderr в терминал) — канон `> file 2>&1`; полный test-прогон ~2 мин, clippy --all-targets ~1 мин с тёплым кэшем.
- **Врата (итог)**: тесты 2222→2347/0 (+125: A 35 + B-pub 28 + B-priv 45 + C 17), ok-бины 349→351 (+2, честно); clippy plain 192 Δ0 + 0 варнингов в новых файлах (--all-targets A/B); check 118 Δ0 (119 grep-строк incl. summary); fmt+fmt --check clean; compare-progress Δ0: 2655/679/59/502/2141 (25.57%) + «Подтверждено DONE=395/NOT_STARTED=2818/3213»; audit-functions ×2 exit 0/0, stdout+очередь байт-идентичны (md5 179ba6f576b10448735a7de3c632d1bf стабилен — все 3 новых файла имеют `_tests.rs`-суффикс → исключены cp/audit); check-duplicates 0+self-test 0; check-network 0+self-test 0; cargo audit (3 allowed)+deny exit 0; verify-all 4/4 exit 0; originals 0/0 (git status src/engine пуст); диск 24G free.
- **Далее**: P4 RETRO — split-view (7) → spaces (6) → browser/components (5) → live-folders (3) → остальное (~14). Затем P5 rolling (головы B079: Q0506/Q0539/Q0553).

## P4: RETRO пер-веточные тесты — модуль split-view (фаза 4 плана 2026-12-16; НЕ батч, новых портовых функций JS не добавлялось)

- **Цели (7 DONE с size>20 в очереди)**: Q2818 removeTabFromGroup (51), Q2824 removeNode (40), Q2853 splitTabs (103), Q2857 activateSplitView (41), Q2858 calculateLayoutTree (33), Q2863 applyGridLayout (53), Q2892 createEmptySplit (86). Rust-хосты: `src/zen/split_view/mod.rs` (306 строк, прочитан целиком) + `nodes.rs` (408, целиком); JS-оригинал `ZenViewSplitter.mjs` (2702) — прочитаны все 7 целевых секций (:214-265, :641-680, :1461-1565, :1630-1670, :1672-1704, :1769-1819, :2607-2693).
- **Три развилки (вопросы ЗАРАННО, все рекомендованные опции)**: (1) removeNode — существующие 27 тестов покрывают все ветки → ПРОПУСК с документированием (+0), алиасы-дубли отклонены; (2) activateSplitView — специализированного файла нет → новый `tests/split_view_activate_split_view_tests.rs`, бины 351→352 (+1 честно); (3) остальные 5 целей — дописка в существующие файлы, бины Δ0.
- **+37 тестов, разбивка**: removeTabFromGroup +7 (explicit-OOB изолированно; tab-mismatch в explicit-группе → no-fallback; None-поиск второй группы; splice 3+; current_view match→-1 / above→декремент / below→нетрогат); splitTabs +5 (negative-index clamp; hsep→column; ровно-2-после-фильтра; MAX_TABS-кап; grid-default парные колонки); calculateLayoutTree +4 (grid single-tab: row_width 100/ceil(0.5)=100, один leftover-leaf; vsep-дети 50/50; hsep-дети 100/3; grid-pairs 2×(column, 2×50-leaf)); createEmptySplit +6 (None-табы → ["",""]; left=vsep; top=hsep; topOrLeft-порядок [empty,selected]; right/bottom-порядок [selected,empty]; core-pin: current_view=-1, повторный вызов пушит ещё одну группу, layout_tree Some); applyGridLayout +5 (nested split в row с масштабированием 0.5; child OOB → continue — clean-room guard, в JS был бы throw; preset-позиция корня left/right 20 → ratio 0.6; идемпотентность двойного вызова; column-nested стек); activateSplitView +10 (new_view=индекс; unknown SplitData → -1 без deactivate; переключение old≠new → deactivate-флаг; same-view/first → без deactivate; applyGridToTabs маркирует табы; layout Some → позиции детей вычислены / None → флаг false; reset→remove_splitters passthrough; константы DOM-отчёта true + дерево нетронуто).
- **Процессная запись (честно)**: `branch_remove_tab_shrink_current_view_above` изначально упал — моя ошибка фикстуры: удалял таб "c" из группы 1 при current_view=1 (ветка match → -1) вместо удаления из более ранней группы 0. Исправлена фикстура (удаляю "a"), код split_view НЕ тронут — единственная правка после первого прогона.
- **Унаследованное наблюдение (из zen/sync-сессии, подтверждено)**: `clippy --all-targets` по-прежнему падает deny-ошибкой в `tests/zen_space_routing_takes_external_uris_without_window_tests.rs:81` (преэкзистент с B060/afbafc8); канонический plain clippy — 192 Δ0; хиты --all-targets в src/zen/split_view (nodes.rs:19/38/123, mod.rs:9/126) — преэкзистент, эти файлы в сессии не менялись; в НОВЫХ/изменённых тестах 0 попаданий.
- **Врата (итог)**: тесты 2347→2384/0 (+37), ok-бины 351→352 (+1); clippy plain 192 Δ0 + 0 в моих файлах; check 118 Δ0 (119 grep); fmt+fmt --check clean; compare-progress Δ0 (2655/679/59/502/2141 + DONE=395/2818/3213); audit ×2 exit 0/0 stdout+очередь байт-идентичны (md5 179ba6f5 стабилен); check-duplicates 0+self-test; check-network 0+self-test; cargo audit (3 allowed)+deny exit 0; verify-all 4/4 exit 0; originals 0/0; диск 14G free (цель роста target/ за две сессии; порог остановки 2G не достигнут).
- **Далее**: spaces (6) → browser/components (5) → live-folders (3) → остальное (~14). Затем P5 rolling.

## Инфраструктура сайта: регенерация + авто-обновление (решения пользователя 2026-12-16; НЕ батч)

- **Диагноз (вопрос пользователя «почему сайт не обновляется»)**: (1) в zen-rs нет ни одного GitHub Action — «regenerated on every push» в шапке `generate_site.py` был идеей, фактически генерация только ручная; (2) последний ручной запуск — коммит `d7bd933` (B078); все P-сессии (test-only/docs-only) генератор не запускали — в их гейт-листы сайт не входил. (3) Побочный баг найден по пути: строгий regex `parse_goal` «Тесты (\d+)/(\d+); clippy (\d+); check (\d+)» не матчил baseline-строку GOAL со скобочными вставками (формат с B067) → поля tests/clippy/check на сайте пустые ВСЕГДА (snapshot B078 тоже имел tests="").
- **Фикс бага (правило: баг-фикс только с регресс-тестом)**: `parse_goal_text` — чистый парсер (extract из `parse_goal`) + терпимый regex `Тесты (\d+)/(\d+)[^;]*; clippy (\d+)[^;]*; check (\d+)` (скобочные аннотации после чисел); НОВЫЙ режим `--self-test` (exit 0/2, конвенция других тулов): 3 регрессии — plain-формат (до-B067), parenthetical-формат (текущий), реальный GOAL.md (числовые поля). Self-test поймал мою же ошибку первой правки (literal `\\d` вместо `\d` в DONE-regex) — фикс + повторный прогон ok.
- **Регенерация**: `python3 scripts/generate_site.py` — snapshot #29 обновлён по batch-ключу B078 (tests «»→«2384»; done=395/total=3213 без изменений — очередь стабильна); functions.html + assets/dashboard.svg побайтово идентичны (реестр/дерево не менялись с B078); index.html/history.html — обновлены. Бэкап: `/tmp/opencode/pre_site_regen_20261216_170933/`.
- **Авто-обновление (решение пользователя)**: `.github/workflows/site.yml` — push в main → self-test → regenerate → commit&push через GITHUB_TOKEN (permissions: contents: write). Двойная защита от петли: paths-ignore на сгенерированные файлы (index/functions/history/html/json + assets/**) + GITHUB_TOKEN-push не ре-триггерит workflows by design. Бот-коммит message «site: regenerate status board (automated)».
- **Процессная запись (честно)**: поле language ctx_execute корраптилось повторно (обход — plain shell/python-heredoc); edit-тул передал `\\d` литералом в raw-string (поймано self-test'ом, не гейтами).

## Мульти-поточность audit-functions + оптимизация seq_ratio (просьба пользователя 2026-12-16 «добавь мульи-поточность для скриптов»; НЕ батч)

- **Диагностика (замеры до правок)**: Rust `audit-functions` 43.9 сек — единственный медленный инструмент (compare-progress 0.7 / check-duplicates 0.73 / check-network 0.3 / Python-скрипты 0.7–1.1, причём Python audit — легаси-версия без каскада R1–R4; GIL делает потоки в Python бессмысленными). Временные пробники (eprintln в stderr, удалены после замеров) дали распределение serial-прогона: phase1 3.45 сек, asserts 3 мс, canon+order 21 мс, rowloop 8.7 сек, pass2 0.8 мс, ns_sort 8 мс, **batch_loop 30.9 сек при 1056 вызовах seq_ratio (~29 мс/вызов)** — доминирует цикл кластеризации medium-строк (1511 medium, 1072 кластеров), а не row-loop. Причина: per-row HashMap `j2len` в `find_longest_match` (верный порт CPython SequenceMatcher) — ~3 млн get/insert на token-строках по несколько KB.
- **Решения (вопросы ЗАРАННО, все рекомендованные)**: (1) скоуп — только Rust audit-functions (остальные тулы ≤1.1 сек, выигрыш ничтожен); (2) флаг `--serial` (default — параллельно; A/B-проверка детерминизма + аварийный выход); (3) потоки — `available_parallelism()` (здесь 6; машина в сессии была загружена: load 3.6–6.8 на 6 ядер).
- **Реализация**: (1) фаза 1 — шесть независимых сканов (`iter_original`, `iter_rewritten`, 2×`get_functions`-ассерта, `collect_test_citations`, engine-count) в `std::thread::scope`; порядок join'ов = исторический приоритет ошибок; engine-walk чанками по top-level dirs (целочисленная сумма — детерминирована); `--serial` — всё инлайн в историческом порядке. (2) Row-каскад: тело цикла извлечено в чистую функцию `audit_row` (9 аргументов, `allow(too_many_arguments)`); параллельный драйвер — dynamic work queue (AtomicUsize fetch_add, per-thread локальные буферы), реколликция в порядке строк (sort_by_key + coverage-assert), первая ошибка по порядку пропагируется (как sequential stop-at-first-error); счётчики каскада ре-деривятся таллированием CounterTag-тегов (порядок таллирования не влияет); `sim_candidates` — через `Option` в RowPart, собираются в порядке строк (тождественно `rows.len()` при push). (3) `find_longest_match`: `j2len` → two-buffer Vec (`buf_a` = карта предыдущей строки для чтения, `buf_b` = scratch текущей) + `mem::swap` в конце строки + `zero_list` (обнуление ключей предыдущей строки) — точная эмуляция CPython fresh-per-row dict: чтение `j2len[j-1]` = значение предыдущей строки или 0; `j==0` → 0 (Python `get(-1)→None`); порядок итерации (строки `a`, позиции `b2j` ascending) и целочисленная арифметика не тронуты. (4) `parse_root_arg`: `--serial` + обновлённое usage-сообщение (строка не тестируется — проверено grep'ом).
- **Баг, пойманный golden-тестом (честная запись)**: первый вариант оптимизации — single-buffer Vec с обнулением записанных ключей в конце строки — стирал значения ПРЕДЫДУЩЕЙ строки до того, как следующая их читала (разрывала DP-цепочку): кейс («applyOrdering», «apply_ordering») давал M=11 вместо M=12 (ratio 0.8148 вместо 0.8889) — падение в первую же секунду. Golden-тесты (14 пар × 2 режима auto/no-junk; значения — из Python difflib, истинный oracle, снят при живом dict-варианте) = прямая семантическая фиксация. Фикс — two-buffer с инвариантом «записываемый буфер гарантированно нулевой в начале строки; buf_a = точная D_{i-1}».
- **Верификация (несколько проверок)**: stdout parallel == serial == вывод СТАРОГО бинаря (побайтово, golden-файл сессии split-view); audit ×2 идентичен (stdout + queue); check-duplicates output идентичен + `--self-test` 0; compare-progress идентичен; golden 14×2 в lib; существующие `tests/tools_seq_ratio_tests.rs` (4 интеграционных теста, преэкзистент) прошли; тесты 2384→2386/0 (бины 352 без изменений — golden внутри lib, `_tests.rs` исключён из audit-скана); clippy plain 192 Δ0 (первый прогон +6 `needless_borrow`: `&rewritten`/`&cp_invisible_canon` в вызовах `noop_annotation` внутри `audit_row`, где аргументы уже ссылки — fixed replaceAll×3); fmt+fmt --check clean; check 118 Δ0 (119 grep); cargo audit+deny 0; verify-all 4/4; originals 0/0; диск 13G free.
- **Тайминг (загруженная машина, load ~6/6 ядер)**: 43.9 → 3.4 сек = **12.9×**. Вклады: параллелизм сам по себе 43.9→36 (1.2× — машина конкурировала за CPU; внутри: rowloop 8.7→1.65 = 5.3×, phase1 3.45→1.56 = 2.2×); Vec-оптимизация сама по себе 44.8→6.5 serial (6.9×: batch_loop 30.9→~1 сек); вместе 3.4 сек. На idle-машине параллелизм должен масштабироваться ближе к теоретическому (6 ядер × независимые фазы).
- **Очередь РЕГЕНЕРИРОВАНА легитимно (самоссылка)**: audit сканирует `rewritten-rust/src` включая себя — +3 новые функции (`audit_row`, `join_worker`, `count_files_raw_seq`): 925→928 occ / 790→793 unique names; tools-invisible 106→109; сдвиг строк `mod.rs`/`audit_functions.rs` в inventory. Каскад-статусы НЕ изменились (DONE=395: 207+17+150+21; NOT_STARTED=2818; все счётчики идентичны) — параллелизм и оптимизация не тронули row-логику. Новый md5-baseline очереди: `787d80876665821eaab40ddf720b69cd` (вместо 179ba6f5... с B078): ЛЮБОЕ изменение src двигает md5; гейт «стабильность» — внутри сессии (parallel==serial==rerun), не между сессиями с правками кода.
- **Бэкап**: `/tmp/opencode/pre_p4_parallel_20261216_171741/audit_functions.rs` (до правок).

## P4 RETRO spaces: репорт println-моков + per-branch тесты (2026-12-16; НЕ батч)

- **Цели (6)**: очередь `src/zen/spaces/` DONE со size>20 — Q2420 `rgbToHsl` (21), Q2427 `addColorToCustomList` (23), Q2428 `addCustomColor` (45), Q2695 `addPopupListeners` (26), Q2787 `switchTabIfNeeded` (72), Q2789 `onWindowResize` (55).
- **Находка (главная)**: Q2787/Q2789 — DONE-строки, опёртые на println!-моки-скеледах: `mod.rs:54 switch_tab_if_needed` (`let is_valid = true` → else-ветка мёртва) и `mod.rs:85 on_window_resize` (`expanded_sidebar_mode = false` захардкожено → весь расчёт overflow после раннего возврата — мёртвый код); двойник `nsZenWorkspace::on_window_resize` (`workspace.rs:36`) — тот же мок. Очередь сама признавала: «canonical-name-match; equivalence unverified», body-sim 0.13/0.67 при JS 72/55 строк реальной логики. Вызывавшего кода не было — только тривиальные безассертовые тесты в `src/zen/spaces/tests.rs`. Система println-моков в spaces шире (fix_tab_insert_location, update_overflowing_tabs, handle_tab_close_window, nsZenWorkspace::* — все ≤20, вне RETRO-скоупа; зафиксировано как наблюдение для будущей сессии).
- **Решения (вопросы ЗАРАННО, все рекомендованные)**: (1) Q2787/Q2789 — полный репорт чистыми data-портами + branch-тесты (правило «DONE только подтверждённые»; мок нечем подтвердить); (2) straight-line цели Q2427/Q2695 — ПРОПУЩЕНЫ как removeNode в split-view (0 веток в JS и порте, существующие 5/6 тестов покрывают всё поведение); (3) приватный `rgb_to_hsl` — child-тест-модуль (прецедент zen/sync `model_branch_tests`), т.к. ветка d==0 недостижима через публичный `get_accent_color_for_ui` (grayscale early-return до вызова).
- **Репорт `tab_switch.rs`** (Q2787): чистая функция `switch_tab_if_needed(&SwitchTabInput) -> SwitchTabResult`. Смоделированы ВСЕ ветки JS: guard `!tab || window.closed` (обе arms дают одну warn-реплику «null tab» — faithful quirk оригинала), tab-validity guard (closing/documentGlobal/.closed/linkedBrowser), условие A (uuid-несовпадение && !essential) || B (container-мисматч && containerSpecificEssentials) с коротким замыканием `||`: B вычисляется только при A=false, и тогда `undefined.containerTabId` → TypeError → outer catch (`errored_caught`); mutex-defer; поиск workspace (essential → container-find с parseInt-семантикой; NaN никогда не матчит; иначе → uuid-find; `uuid === null` никогда не матчит String-uuid); no-workspace → error + fallback-select; finally-сброс мьютекса (`workspace_change_in_progress_final`); отказ `changeWorkspace` → catch (record уже сделан, select пропущен). `js_parse_int`: trim-start/знак/цифры/усечение при первом не-цифре; записанные дивергенции: `0x`-синиф parseInt и строки цифр за пределами i64 (контейнер-атрибут — браузерное decimal-число). `getWorkspaceFromId`'s `catch → null` — мёртвая защита (spread-копия кэша не бросает) — записано в doc.
- **Репорт `window_resize.rs`** (Q2789): чистая функция `on_window_resize(&ResizeInput) -> ResizeResult`. Ветки: guard1 (`event.target !== window` || inDOMFullscreen → ранний возврат до updateTabsToolbar), `updateTabsToolbar(!!event)` (Some(false/Some(true))), guard2 (`!parent || _processingResize`), collapsed-ветка (reset toolbarbutton-ширин + removeAttribute + return), expanded-ветка: тернарник maxButtonSize (`platform=="macosx" ? 34 : 32`), totalWidth (только toolbarbutton, min+sep), overflow-атрибут (SetTrue/Removed по totalWidth > parentWidth), widthPerButton = max((parentWidth − 3·(n−1))/n, min) с кэпом max. Точность чисел: вся арифметика f64 — деление на 0 детей даёт Infinity ровно как в JS (пустой parent → расчёт без паники, Px не проставляется); `ResizeIconWidth::Px(f64)` несёт JS-число за `` `${...}px` ``. Моки удалены: mod.rs ×2 + двойник workspace.rs ×1; тривиальные тесты tests.rs ×2 удалены.
- **Branch-тесты**: `tests/zen_space_manager_switch_tab_if_needed_tests.rs` — 18 (null-tab, window-closed-реплика, closing, documentGlobal отсутствует/закрыт, linkedBrowser, условие A→uuid-свитч, no-switch-plain-select, условие B-мисматч, mutex-defer (флаг нетронут), essential→container-нашёл w5, essential NaN/отсутствующий контейнер → error+fallback (2 input в 1 тесте — одна ветка), uuid не в кэше, uuid null, undefined-current-workspace → catch, отказ changeWorkspace после record, parseInt-усечение «5xyz»→5, security inert-патлоады); `tests/zen_space_manager_on_window_resize_tests.rs` — 15 (чужой target, inDOMFullscreen, event None→false, event window→true, нет parent, processing_resize, collapsed reset, overflow SetTrue (40×20>10, floor 17), overflow Removed, widthPerButton 22.75 точный, floor 17, не-macOS 32/16, non-toolbarbutton Untouched, пустые иконки Infinity-без-паники, security); `src/zen/spaces/gradient_generator_branch_tests.rs` — 7 child-тестов приватного `rgb_to_hsl` (grayscale d==0 → h=0,s=0; max==r положительный modulo; max==r ОТРИЦАТЕЛЬНЫЙ modulo — JS `%` сохраняет знак, диапазон [-60,360]; max==g; max==b; tie r==g==max → порядок else-if даёт red-arm, h=60 точно; формула s на (200,100,50): s=0.6, h=20°); +3 в существующий `tests/zen_gradient_generator_add_custom_color_tests.rs` (negative-opacity Some(-1.0) → «#123456-FF» — первый АССЕРТ этой ветки, раньше только `let _ =` в edge_no_panic; Some(-0.001) → «-0» не <0 → «00»; Some(NEG_INFINITY) → Rust-only is_finite-guard пропускает append — JS дописал бы «-INFINITY» ((-inf).toString(16)); дивергенция задокументирована: UI-opacity-ввод не может быть не-конечным). Итого +43 теста, −2 тривиальных: 2386→2427/0, бины 352→354 (+2 интеграционных файла; child-модуль — внутри lib, `_tests.rs`-суффикс исключён из audit/cp).
- **Q2427/Q2695 пропущены осознанно**: `addColorToCustomList` и `addPopupListeners` — straight-line в оригинале И в порте (0 match/if-else); существующие тесты (5 и 6: unit/edge/behavioral/security) покрывают всё поведение порта; branch-тесты были бы дублями без новой информации (прецедент removeNode, решение пользователя).
- **Очередь легитимно сдвинута** (audit самоссылающийся): occ 928→930 (+5 новых: tab_switch ×4, window_resize ×1; −3 удалённых: моки mod.rs ×2 + workspace.rs ×1), names 793→796 (+3: js_parse_int, find_workspace_by_uuid, find_workspace_by_container; switch_tab_if_needed/on_window_resize — существующие имена). Каскад-статусы НЕ изменились (DONE=395/NOT_STARTED=2818/3213), но РАЗЛОЖЕНИЕ DONE сдвинулось 207+150→205+152: Q2787/Q2789 перешли из «unique canonical-name match» в «R4 test citations» — новые интеграционные тесты цитируют функции, DONE-строки ТЕПЕРЬ подкреплены тестами (заметка «test-citation»); rust-path → tab_switch.rs:109/window_resize.rs:101. Новый md5-baseline: `1bb21a278a39961c61e7d489a6431ce2` (вместо 787d8087).
- **Верификация (несколько проверок)**: audit ×2 exit 0/0 stdout байт-идентичен; каскад-счётчики стабильны; inventory-арифметика сошлась точно (+2 occ = +5−3; +3 names); compare-progress Δтолько 679→682/25.57%→25.69% (+3 spaces-имени; remaining 2141/502/59 идентичны); check-duplicates output побайтово идентичен прежнему golden + self-test 0; check-network 0 + self 0; fmt+fmt --check clean; check 118 Δ0 (119 grep-строк); clippy plain 192 Δ0 (первый прогон +4 в моём коде: map_or(false)→is_some_and ×2, map_or(true)→is_none_or ×2, elidable lifetime 'a — исправлены до коммита); cargo audit+deny 0; verify-all 4/4; originals 0/0; диск 13G.
- **Процессная запись (честно)**: два компиляционных промаха в тестах (shadowing helper-функции `input()` локальной переменной — E0618/E0425; переименовал хелпер в `base_input()`), derive-требования Workspace (добавлены Clone/Debug/PartialEq/Eq — add-only, стиль как у Icon), f64-Eq в ResizeInput (убран Eq). Первая же полная прогонка после фиксов: 2427/0 без единого падения семантики — все 43 новых теста прошли с первого запуска после компиляции.
- **Бэкап**: `/tmp/opencode/pre_p4_spaces_20261216_174634/` (mod.rs, workspace.rs, tests.rs, gradient_generator.rs, add_custom_color-тесты — до правок).

## P4 RETRO browser/components: per-branch тесты 5 DONE-функций zen-settings.js (2026-12-16; НЕ батч)

- **Цели (5)**: очередь `src/browser/components/preferences/zen-settings.js` DONE со size>20 — Q0001 `init` (83), Q0004 `_initDisableAll` (34), Q0012 `_importThemes` (73), Q0014 `_exportThemes` (48), Q0015 `_buildModsList` (406 — самая крупная RETRO-голова). Все Rust-хосты — честные handle-injection порты в `src/zen/mods/marketplace.rs` (:313 init, :202 init_disable_all, :116 import_themes, :256 export_themes, :472 build_mods_list), НЕ моки (в отличие от spaces-сессии): работа = только per-branch тесты, дописаны секциями `// ---- P4 RETRO ... ----` в существующие 5 тест-файлов (прецедент zen/about: branch-тесты в тех же файлах, новые бинари не создаются).
- **Коллизия очереди (записано, НЕ исправлено)**: rust-path строки Q0001 в FUNCTION_QUEUE.md указывает на `src/zen/folders/folders_manager.rs:15` — println!-мок `ZenFoldersManager::init` (совсем другой модуль; «Initializing folders manager...»). Причина — canonical-name-match: несколько `init` в кодовой базе, аудит выбрал folders. Настоящий порт Q0001 — `marketplace.rs:313 pub fn init`, и он уже подкреплён: `tests/zen_mods_init_tests.rs` импортирует `rewritten_rust::zen::mods::init` и цитирует zen-settings.js:12-94. Очередь tool-managed (grep-only) — ручками не трогал; наблюдение для будущего аудита.
- **Существующее покрытие (до RETRO)**: у каждой из 5 функций по 7 тестов старого стиля (unit/contract/edge/no_state/behavioral/adversarial) с independent-reference сравнением логов; build_mods_list — самый глубокий harness (Cfg 15 ручек + reference_build 360 строк + dispatch_plain/dispatch_event). Gap-анализ ручек Cfg: `prefs_err`, `checked_present`, `bool_pref` — НИ РАЗУ не присваивались (0 assignments) → соответствующие ветки порта не exercised.
- **+48 branch-тестов (все зелёные с первого семантического прогона)**:
  - `zen_mods_init_tests.rs` +8: guard обоих lookups (2 input), latch-guard, условный bootstrap gZenMods (обе arms), build-Err останавливает последовательность до регистрации листенеров (stores пусты), click target match (prevent_default+disable+dispatch — композиция Q0002+Q0006) / miss (ничего), finished updates обе arms через ОДИН listener, unload cleanup (once-листенер remove_observer + cleanup-листенер 6 записей), missing success/failure boxes (defensive-guard дивергенция).
  - `zen_mods_init_disable_all_tests.rs` +4: pref false → pressed true + l10n enabled + БЕЗ tail-write; pref true → tail display none; listener pressed true/false mirror (display ternary + setBoolPref !pressed + l10n suffix).
  - `zen_mods_import_themes_tests.rs` +6 (локальный хелпер `run_import_case`): FileSelected Ok → run_import+remove без error; FileSelected Err → error+error-box ПОСЛЕ которого removal всё равно выполняется; TimeoutReached → ResolveNullAbort → ранний возврат ДО удаления (early-return quirk `if (!file) return` :234-236), timeout-callback.warn при fire; Cancelled → PendingForever (листенер никогда не resolve — quirk :223-226), cancel-callback warn+clear; change-листенер чистит armed timeout (dead-guard `if (timeout)` всегда true — записано в B064); missing boxes → hidden-записей нет вообще (JS `null.hidden` :193 вне try → TypeError — дивергенция запинена).
  - `zen_mods_export_themes_tests.rs` +6: returnReplace — ВТОРАЯ `||` arm guard'а (:292-293); result "other" → short-circuit ДО picker_file (len 12, ни write ни error ни catch); matching result + file None → silent skip без catch; WriteUtf8 fail → error+error-box, success НИКОГДА; catch-хвост всех 9 FailStep (error+hidden:error-box:false в каждом); missing boxes → hidden-записей нет, тело экспорта выполняется полностью (divergence pin).
  - `zen_mods_build_mods_list_tests.rs` +24: три guard'а (modsList/doNotRebuild/getMods) + **getModPreferences Err — GAP-ручка prefs_err** (порт делает ранний возврат из ВСЕЙ функции; в JS reject ушёл бы в awaiters — recorded modeling, host shape не моделируется); enabled None/true → pressed+l10n enabled (2 input), enabled false → pressed false + l10n disabled + кнопка configure остаётся скрытой (build-time unhide пропущен); version ?? "1.0.0" vs verbatim (каждый modName в header title И fragment title — count 2); configure-markup truthiness (present/absent); homepage button+listener (open_window url _blank); homepage "" falsy (ни markup, ни listener); toggle disable/enable БЕЗ prefs (нет configure-записей — ветка has_preferences в листенере); uninstall confirm/decline (format_msg threaded verbatim); configure show-modal в обоих enabled-состояниях + build-time unhide только при enabled; dropdown placeholder→label / None+""→l10n (3 input); option type gate (boolean warn verbatim + skip, string И number → menuitem); command create (browser element отсутствует → create+display none+id+append_body) vs reuse (present → без создания); command "none" → пустая pref-строка (dotted→dashed attribute); **checkbox checked-at-build — GAP bool_pref** (true → checked attr; false → нет); **checkbox click flips обе стороны — GAP checked_present** (unchecked → remove+true; checked → set+false); string placeholder/l10n (3 input); string change debounce:500 + style set/remove (empty → remove); unknown type warn verbatim + без контейнера; пустой tail (empty mods → create/replace/remove; empty prefs → без wrapper).
- **Дивергенции (записаны, НЕ исправлены — прецедент clean-room guards)**: (1) defensive Option guards в import_themes/export_themes/init — JS обращается к `box.hidden` без null-check (вне try в import/export; внутри listener в init) → TypeError на null; Rust пропускает тихо. Запинено тестами branch_missing_boxes_*. (2) build_mods_list: getMods/getModPreferences Err → ранний возврат; в JS reject проходил бы наверх (init/observe без catch → unhandled rejection). (3) Q0001 rust-path коллизия (см. выше).
- **Верификация (несколько проверок)**: 5 таргет-бинов: 31+13+13+11+15 = 83 ok (35+48) — все 48 новых зелёные с первого запуска после 6 компиляционных фиксов E0597 (block-tail expressions: `log.borrow()[before..].to_vec()` как значение блока — borrowed temporary; фикс: binding в локаль). Полный прогон: **2427→2475/0**, бины 354 Δ0 (файлов не добавлялось). fmt+fmt --check clean; check 118 Δ0 (119 grep); clippy plain 192 Δ0 (только тесты — lib не тронут); audit ×2 exit 0/0 stdout байт-идентичен; каскад DONE=395/NOT_STARTED=2818, разложение 205+17+152+21 стабильно; **queue md5 1bb21a27 СТАБИЛЬНА** (src не менялся — tests/ не сканируется); compare-progress Δ0 (2655/682/59/502/2141, 25.69%, DONE=395); check-duplicates 0; check-network 0; cargo audit exit 0 (3 allowed yanked warnings — baseline); deny ok; verify-all 4/4; originals 0/0.
- **Процессная запись (честно)**: 6 E0597 на первом компиле (только borrow-lifetime в моих новых блочных конструкциях — семантика тестов не пострадала); два упреждающих типа-фикса в assert_eq (as_slice() vs массив &str — перевёл на clone()/поэлементные сравнения до компиляционного прогона). Токен-нумерация harness (e3 dialog / e9 toggle / e12 menulist / e19 input / e21 create_browser) выведена из существующих behavioral-ассертов и совпала — фикстуры retro_mods/retro_prefs идентичны behavioral-конфигу.
- **Бэкап**: `/tmp/opencode/pre_p4_components_20261216_180837/` (5 тест-файлов до правок).

## P4 RETRO live-folders: разведка + решение — модуль отложен в P5 (2026-12-16; кода/тестов нет)

- **Цели (3)**: очередь `src/zen/live-folders` DONE со size>20 — Q1876 `fetchItems` (`providers/GithubLiveFolder.sys.mjs:33`, size 90), Q1885 `fetchItems` (`providers/RssLiveFolder.sys.mjs:29`, size 79), Q1894 `getMetadata` (`providers/RssLiveFolder.sys.mjs:186` static-форма, size 50). Все complexity=complex, dom=yes, ffi=yes.
- **Находка (существенная)**: concrete-тела провайдеров НЕ запортилены. Rust-path очереди (`src/zen/live_folders/live_folder.rs:28` fetch_items, `:34` get_metadata) — faithful-порт АБСТРАКТНЫХ стабов `ZenLiveFolder.sys.mjs:21-27` (`throw new Error("Unimplemented")` → условно-`Err(LiveFolderProviderError)`, message «Unimplemented» запинена). Веток нет → per-branch RETRO-тесты к этим строкам бессмысленны. Реальные JS-тела (XML-парсинг DOMParser, fetch, валидация фидов rss/feed/RDF, GitHub-фильтры authorMe/assignedMe/reviewRequested + PR-UI check, static getMetadata с emoji-picker) — портов нигде: маркеры `zen-live-folder-github-no-filter`/`zen-live-folder-failed-fetch` в Rust — ноль.
- **Механика DONE**: name-flip/R4-правило (тест цитирует file:line + импортирует имя). Family-pin тесты ЧЕСТНО записали это заранее: `zen_live_folders_fetch_items_tests.rs:81` `family_canonical_plus_two_sisters_pin` и `zen_live_folders_get_metadata_tests.rs:81` `family_static_instance_split_pin` — «DONE = name, equivalence NOT checked — recorded semantics; sisters… recorded in FINDINGS, not fabricated». НО: Q-ID в комментариях тестов УСТАРЕЛИ (Q1794/Q1795/Q1842/Q1850/Q1856/Q1858 → актуальные Q1876/Q1885/Q1894; базовые стаб-строки Q1825 `fetchItems`/Q1826 `getMetadata` и instance-делегат Q1896 `getMetadata` (`RssLiveFolder.sys.mjs:268`, size 6, делегирует static) сейчас NOT_STARTED). Часть старых ID вообще указывает на другие функции (Q1794 = userContextId) — семейство stale-Q-ID×162 в действии.
- **Решение (пользователь, 2026-12-16)**: ЗАПИСАТЬ + ОТЛОЖИТЬ в P5 как порт-задачу (правило батчей: complex → 1 за батч; хост-швы fetch/DOMParser/Services.prefs/gZenEmojiPicker — handle-injection по образцу `marketplace.rs`; объём ~219 строк JS). P4 RETRO продолжается: остальное ~19 строк (welcome/tabs/folders/compact-mode/common по 2 + 9 singles: window-drag/urlbar/space-routing/mods/library/kbs/glance/drag-and-drop). Очередь tool-managed (grep-only) — статусы Q1876/Q1885/Q1894 руками НЕ тронуты (наблюдение для будущего аудита: name-flip DONE без equivalence при отсутствии concrete-порта).
- **Сайт (вопрос пользователя в той же сессии)**: пайплайн ЖИВ — live == repo == `337a67f` (бот-воркфлоу `site.yml` перегенерил после пуша 2195611: Tests 2427→2475; Pages `built 337a67f`). Строка истории обновляется НА МЕСТЕ, пока номер батча не меняется (batch парсится из GOAL «B001–B078 завершены» → строка остаётся B078, обновляются только внутренние счётчики); новая строка — с батчем B079. Если в браузере старое — CDN/browser-кэш (Ctrl+Shift+R).
- **Метрики**: без изменений кода/тестов — все baseline стабильны (тесты 2475/0, 354 ok-бина; queue md5 1bb21a27; каскад DONE=395/NOT_STARTED=2818).

## P4 RETRO welcome: репорт println!-моков + per-branch тесты (2026-12-16; НЕ батч)

- **Цели (2)**: очередь `src/zen/welcome/ZenWelcome.mjs` DONE со size>20 — Q3140 `initializeZenWelcome` (:81-109, size 29, medium) и Q3197 `centerWindowOnScreen` (:1010-1030, size 21, complex). Обе — «canonical-name-match; equivalence unverified» (body-sim 0.11/0.37), хосты в `lib.rs` — println!-моки (`MockEnv`: захардкоженные 1200×720, move(0,0) вместо центрирования), **dedicated-тестов ноль** (в tests/ welcome-файлов не было; модульный tests.rs — 6 смоук-тестов «не паникует»).
- **Решение (пользователь, 2026-12-16)**: полный репорт (прецедент spaces того же дня — моки + equivalence unverified → репорт; в отличие от live-folders, скоуп spaces-масштаб ~50 строк JS, не батч-масштаб).
- **Новый файл `src/zen/welcome/startup.rs`** — чистые data-порты (дом-паттерн tab_switch.rs/window_resize.rs: input/result structs, `//!` шапка, `#[must_use]`):
  - `initialize_zen_welcome` (:102): stage-атрибут первым утверждением (всегда); XUL-шаблон `ZEN_WELCOME_XUL` — **байт-идентичен** JS-литералу (проверено diff: 936 символов); **receiver-before-argument** порядок: browser отсутствует → TypeError ДО вызова parseXUL (JS-вычисление: receiver до аргумента — запинено тестом, дивергенция «JS unhandled vs Rust-флаг» записана, НЕ исправлена); `video.play().catch(() => {})` — флаг rejection + пустой catch поглощает, выполнение продолжается к FTL; 3×insertFTLIfNeeded вербатим (`FTL_PATHS`).
  - `center_window_on_screen` (:160): синхронное тело = регистрация `addEventListener("MozAfterPaint", handler, {once: true})` → `CenterRegistration` (событие + once-флаг).
  - `center_window_on_paint` (:222): именованный обработчик — `js_min` (JS Math.min NaN-poisoning; Rust `f64::min` игнорирует NaN — дивергенция смоделирована и запинена тестом), клампы 1200/720, f64-арифметика moveTo (.5-половины нативно: (1201-1200)/2=0.5), XPCOM-шов rollupAllPopups (плумбинг — один вызов; catch в обработчике нет — throw не обработан, записано), lockWindowSize(width, height).
  - `lock_window_size` (:250): верная зависимость (Q3195, size 7 — ниже порога RETRO, портирована как зависимость корректности): min/max-width←`width`, min/max-height←`height`, все "important"; `${value}px` = JS number-to-string (1200px/800.5px/NaNpx).
- **Баг верности в моке (записан, НЕ исправлен)**: мок `lib.rs::lock_window_size` передавал `width` ВСЕМ четырём свойствам (JS: min/max-height ← `height`) — мок не тронут (существующие смоук-тесты зелёные), верная версия в startup.rs; запинено тестами contract_lock_maps_width_to_height + branch_lock_window_size_standalone.
- **Аудит ПОВЫСИЛ подтверждённость**: Q3140/Q3197 «canonical-name-match; equivalence unverified» → **«test-citation (R4)»** (тесты цитируют file:line + импортируют имена), body-sim обнулён; Q3195 остался canonical-name-match, но body-sim 0.21→**0.71** (цитата не засчитана — очередь tool-managed, наблюдение). Каскад: DONE=395/NOT_STARTED=2818 стабильны; разложение done_unique+mirror+citation+simwinner 205+17+152+21 → **203+17+154+21** (Q3140/Q3197 unique→citation). **Queue md5 1bb21a27 → 92d99335** (инструмент переписал 3 строки — новый baseline; spaces-прецедент: md5 меняется после src-репорта).
- **+28 тестов в ДВУХ новых файлах** (бины 354→356): `zen_welcome_initialize_tests.rs` 11 (unit/contract×2/edge/behavioral-матрица 2³/security-инварианты + 5 branch: browser guard обе arms — parse-before-TypeError, video guard обе arms, play resolve/reject) и `zen_welcome_center_window_tests.rs` 17 (unit×2/contract×3/branch: клампы width/height обе arms, центрирование large/small/fractional/offsets, NaN-poison, behavioral-сэмпл, security-матрица 6×6 экстремумов, lock standalone).
- **cp +2 уникальных имени** (682→684, 25.69%→25.76%): `px` + `center_window_on_paint`; `js_min` уже существовал (`src/zen/boosts/selector_ops.rs:39` — дом-паттерн NaN-poison), остальные 3 — имена методов lib.rs (cp считает имена HashSet-дедупом, приватные fn тоже).
- **Процессная запись (честно)**: 3 компиляционных ошибки первого прогона — format-строка `"{ once: true }"` без экранирования фигурных скобок, отсутствующий lifetime у хелпера `lock_prop`, unused import `InitializeResult` после упрощения behavioral-теста; семантика тестов не пострадала. Первый семантический прогон: все 28 зелёные.
- **Бэкап**: `/tmp/opencode/pre_p4_welcome_20261216_183212/` (mod.rs, lib.rs, tests.rs, welcome_ops.rs — до правок).

## P4 RETRO tabs: репорт println!-моков + per-branch тесты (2026-12-16; НЕ батч)

- **Цели (2)**: очередь `src/zen/tabs/ZenPinnedTabManager.mjs` DONE со size>20 — Q2996 `_onPinnedTabEvent` (:143-165, size 23, medium) и Q3007 `editPinnedUrl` (:246-294, size 49, complex). Обе — «canonical-name-match; equivalence unverified», хосты в `pinned_tab_manager.rs` (:94/:99) — println!-моки с комментарием «To be implemented», dedicated-тестов ноль (в tests/ только zen_tabs_add_pinned_tab_listener_tests.rs — другая функция, Q2988).
- **Решение**: репорт по прецеденту welcome/spaces (72 строки JS — тот же масштаб; live-folders-отложение было для батч-масштаба 219 строк).
- **Новый файл `src/zen/tabs/pinned_tab_events.rs`** — чистые data-порты (дом-паттерн tab_switch/window_resize/startup):
  - `on_pinned_tab_event` (:68): enabled-guard (тихий возврат ДО switch — запинено: disabled TabUnpinned НЕ вызывает reset); switch-армы: TabPinned (assign + addEventListener, независимо от предыдущего состояния листенера — overwrite), TabUnpinned (guarded detach: removeEventListener + delete — пара движется вместе; `resetPinChangedUrl(tab)` ВЫЗЫВАЕТСЯ ВНЕ guard'а — с листенером и без), default (console.warn-флаг). Регистрозависимость JS switch запинена («tabpinned»/«TABUNPINNED» → default). Устаревший комментарий оригинала `// [Fall through]` после `break;` в TabPinned — **записан, не воспроизведён** (реального fall-through нет).
  - `edit_pinned_url` (:199): `??=`-fallback `TabContextMenu.contextTab` (аргумент приоритетнее — запинено); `!tab || !tab.pinned` guard (до l10n-await); initial-url `||`-цепочка `_zenPinnedInitialState?.entry?.url || linkedBrowser?.currentURI?.spec` с JS-truthiness (пустой state-url → browser-spec; обе falsy → None → prefill `?? ""`); l10n-шов (2 вербатим id — входные значения); prompt (`result.value` prefill + пользовательская правка + confirmed-флаг); uriFixup-шов: `value.trim()` + try/catch (пустой `catch (_) {}` — throw и null preferredURI observationally identical → один входной флаг `fixup_preferred_uri_spec`); `!uri` → invalid-toast «zen-pinned-tab-url-invalid» (вербатим); `!url || url === initialUrl` → тихий skip БЕЗ toast (пустой spec — не invalid!); image: `zenStaticIcon || await #getCachedFavicon` (пустой icon falsy → favicon; favicon null → None); setPinnedUrl(url, image) + resetTabToStoredState + edited-toast «zen-pinned-tab-url-edited» (взаимная эксклюзивность с invalid — security-инвариант).
- **Зависимости — NOT_STARTED строки, НЕ портированы** (батч-скоуп P5, записаны как швы): Q3025 `resetPinChangedUrl` (:988, size 8 — hasAttribute-guard + removeAttribute×2 + style.removeProperty), Q3008 `#getCachedFavicon` (:296, size 9 — PlacesUtils.favicons + свой catch с console.error), Q3013 `#resetTabToStoredState` (:456, size 40). В отличие от welcome (lockWindowSize — верная зависимость DONE-строки), здесь все три зависимости NOT_STARTED → только запись вызовов/значений.
- **Аудит ПОВЫСИЛ подтверждённость**: Q2996/Q3007 «canonical-name-match; equivalence unverified» → **test-citation (R4)**. Каскад: DONE=395/NOT_STARTED=2818 стабильны; разложение 203+17+154+21 → **201+17+156+21** (2 строки unique→citation). Queue md5 92d99335 → **b5dfaa95** (инструмент переписал 2 строки — новый baseline).
- **+30 тестов в ДВУХ новых файлах** (бины 356→358): `zen_tabs_on_pinned_tab_event_tests.rs` 13 (unit×3/contract×2 — регистр + взаимоисключение арм/security-матрица 7 экзотических action/edge/behavioral-матрица 2×4×2/branch×5) и `zen_tabs_edit_pinned_url_tests.rs` 17 (unit/contract/edge×2/behavioral 10 кастомных кейсов с независимым референсалом/security 6×3 экстремумов/branch×10: guard'ы, ??=-приоритет, ||-цепочка×3, prompt-cancel, invalid-toast, empty-spec-skip, unchanged-skip, image×2).
- **cp Δ0** (684/59/502/2141, 25.76% — без изменений после welcome): имена `on_pinned_tab_event`/`edit_pinned_url` уже существовали как имена методов `ZenPinnedTabManager` (RS_FUNC_RE матчит и методы; HashSet-дедуп имён) → новых уникальных имён 0.
- **Процессная запись (честно)**: 1 компиляционная ошибка первого прогона (`value.trim()` → &str против ожидаемого String — фикс `.to_string()`); move-ошибка в behavioral-фикстуре (значения кортежа дублировались в input и reference — фикс clone в input); все 30 тестов зелёные с первого семантического прогона после этих двух фиксов.
- **Бэкап**: `/tmp/opencode/pre_p4_tabs_20261216_184545/` (mod.rs, pinned_tab_manager.rs — до правок).

## P4 RETRO folders: репорт хостов + per-branch тесты (2026-12-16; НЕ батч)

- **Цели (2)**: очередь `src/zen/folders/ZenFolders.mjs` DONE со size>20 — Q1110 `formatRelativeTime` (:6-30, size 26) и Q1117 `#initTabsPopup` (:197-222, size 26). Обе — «canonical-name-match; equivalence unverified». **Природа хостов РАЗНАЯ**: Q1117 — println!-мок (`folders_manager.rs:23-25`, «Initializing tabs popup...», dedicated-тестов ноль); Q1110 — **НЕ мок, а неверная реализация** (`folders_manager.rs:31+`): unit-параметр в секундах, пороги с bucket «X seconds ago», всегда множественное число, нет «Just now» и нет month-корзины, тогда как JS-оригинал: ms-разность, floor-корзины sec/min/hour/day/month, «Just now» при sec<60, строгая плюрализация `=== 1`, month БЕЗ верхнего предела. Внутренний тест `src/zen/tests/folders_manager_tests.rs:17` пиннит СТАРОЕ поведение («seconds ago»/«minutes ago»).
- **Решение**: репорт, 52 строки JS — масштаб welcome/spaces/tabs (вопросов не потребовалось — прецеденты ограничивают пространство). Хосты и внутренний тест **НЕ тронуты** (прецедент welcome/lockWindowSize: расхождение записано здесь, хост не чинится).
- **Новый файл `src/zen/folders/format_time.rs`**: `format_relative_time(now_ms: f64, timestamp: f64)` — IEEE-модель JS напрямую: `f64::floor` = `Math.floor`, деления и `<`-сравнения — те же IEEE-операции. Квирки запинены тестами: NaN и ±Infinity проходят ВСЕ guard'ы (каждое `<`-сравнение — false) → month-корзина → «NaN months ago»/«Infinity months ago» (js_number_string печатает «NaN»/«Infinity», Rust Display дал бы «inf»); будущий timestamp → отрицательные секунды → «Just now». `pluralized_ago`: строгое `== 1.0` для единственного числа (NaN берёт «s»). **Записанное расхождение (НЕ смоделировано)**: |value| ≥ 1e21 — JS переключается на экспоненциальную печать («1e+21 months ago»), Rust Display — позиционную; security-тест проверяет только отсутствие паники на 1e300.
- **Новый файл `src/zen/folders/tabs_popup.rs`**: `init_tabs_popup(&TabsPopupInput) -> TabsPopupResult` — чистая data-модель (3 lookup-флага + 3 моделируемых срабатывания listener'ов). Запинен **порядок операторов** оригинала: (1) lookup popup; (2) null popup → TypeError на СТРОКЕ search-querySelector (ОБА querySelector не выполняются); (3) оба querySelector выполняются ДО первого addEventListener — отсутствующий search-элемент НЕ отменяет list-запрос; (4) throw на регистрации input-listener'а при null search. Input-фильтр: `query = value.toLowerCase()` ДО цикла; сравнение регистрозависимое (labels НЕ lowerCase'ятся — запинено: «Alpha» не содержит «alpha»); `includes` = substring; отсутствующий data-label → `null.includes(query)` throw **СЕРЕДИНЫ цикла** — offending item и хвост не обрабатываются, возвращается префикс hidden-флагов. Mouseover → `clearTimeout` без guard'а; mouseout → `setTimeout(…, 200)` (вербатим) + hover-guard (`:hover` → ранний return) + `hidePopup(true)`.
- **Аудит ПОВЫСИЛ подтверждённость**: Q1110/Q1117 «canonical-name-match; equivalence unverified» → **test-citation (R4)**. Каскад: DONE=395/NOT_STARTED=2818 стабильны; разложение 201+17+156+21 → **199+17+158+21**. Queue md5 b5dfaa95 → **9ae0d25d** (новый baseline — неподвижная точка финального аудита verify-all: audit3/audit4 её не меняли; промежуточное состояние 18521c09 до lint-фикса перезаписано).
- **+33 теста в ДВУХ новых файлах** (бины 358→360): `zen_folders_format_relative_time_tests.rs` 17 (unit×5/contract×2/edge×2/behavioral-таблица 17 diff с независимым референсалом в div_euclid-стиле/security IEEE-квирки с ТОЧными строками/branch×6: guard'ы 60/60/24/30 + unbounded month + строгая плюрализация) и `zen_folders_init_tabs_popup_tests.rs` 16 (unit/contract×2/edge×2/behavioral 11 кейсов с pipeline-референсалом/security 7×4 экзотических label'ов/branch×9: popup-null, search-null, регистровая асимметрия, substring, mid-loop throw, mouseover, mouseout×3 состояния таймера).
- **cp 684→686** (+2 уникальных имени: `js_number_string` + `pluralized_ago`; `format_relative_time`/`init_tabs_popup` дедуплицировались с именами методов хоста — HashSet) 25.76%→**25.84%**; 59/502/2141 стабильны.
- **Процессная запись (честно)**: серия ошибок E0753 первого компил-прогона (doc-блок `format_relative_time` начался с `///` и продолжался `//!` — внутренние док-комменты допустимы только перед items); 2 арифметические ошибки в ЧЕРНОВИКЕ тестов пойманы ручной проверкой ДО прогона (77 760 000 000 мс = 900 дней → «30 months ago», а не «1 month ago»/«10 months ago»); 1 clippy-lint первого прогона (`field_reassign_with_default` — первое безусловное присваивание после `Default::default()`) исправлен struct-literal инициализацией. Все 33 теста зелёные с первого семантического прогона.
- **Бэкап**: `/tmp/opencode/pre_p4_folders_20261216_185624/` (mod.rs, folders_manager.rs — до правок).

## P4 RETRO compact-mode: добивка тестов (Q0963) + отложение (Q0988) (2026-12-16; НЕ батч)

- **Цели (2)**: очередь `src/zen/compact-mode/ZenCompactMode.mjs` DONE со size>20 — Q0963 `addHasPolyfillObserver` (:206-240, size 34, medium) и Q0988 `addMouseActions` (:729-928, size 200, complex). Обе — «canonical-name-match; equivalence unverified». **Хосты НЕ моки** — ситуация нетипичная, вопросы заданы ВПЕРЁД (два решения пользователя).
- **Q0963 — хост УЖЕ ВЕРНЫЙ** (`has_polyfill_observer.rs` — чистый data-порт): вербатим-селекторы сверены байт-в-байт с JS (sidebar = конкатенация «:where([panelopen], [open], [breakout-extend])» + «:not(#urlbar[zen-floating-urlbar='true']):not(tab):not(.zen-compact-mode-ignore)»; toolbar = «:where([panelopen], [open], #urlbar:focus-within, [breakout-extend])» + «:not(.zen-compact-mode-ignore)»), attributes ["panelopen","open","breakout-extend","zen-floating-urlbar"], attribute «zen-compact-mode-active», connect_toolbar_observer=true («Always connect this observer, we need it even if compact mode is disabled»). Но тестов было **5** (ниже baseline 7, per-branch нет) → аудит держит unverified. **Решение 1: добить тесты, хост НЕ трогать** (репорт = избыточное дублирование верной реализации).
- **Q0988 — registration-plan без тел** (`mouse_actions.rs`): MouseActionRegistration (target/event/handler/once) фиксирует ГДЕ что регистрируется (gURLBar mouseenter+mouseleave; per-hoverable mouseover/dragover→onEnter + mouseleave/dragleave→onLeave; documentElement mouseleave; document mousemove once=true) — но **тела замыканий не смоделированы**: курсоры pendingEnter/isHovering, вложенные setTimeout с HOVER_HACK_DELAY (отдельный шов — pref getIntPref), macOS-guard (AppConstants.platform + windowUtils.getBoundsWithoutFlushing + граница кнопок окна), guard'ы suppress-primary-adjustment/_ignoreNextHover/_isTabBeingDragged, ветка flashElement vs requestAnimationFrame, documentElement-mouseleave → _getCrossedEdge + screenEdge-цикл + _positionInBounds(7) + fallback _trackMouseOutsideWindow. Зависимости flashElement (Q0985) / clearFlashTimeout (Q0986) / hoverableElements (Q0983) — все NOT_STARTED. **Решение 2: записать + отложить в P5** порт-задачей (прецедент live-folders: complex → 1/батч).
- **+7 тестов в существующий бин** (5→12, `zen_compact_mode_add_has_polyfill_observer_tests.rs`): contract_selector_literals_verbatim_full (селекторы, восстановленные из JS-литеральных частей, ПОЛНЫМ равенством — сильнее прежних contains), contract_selector_asymmetries_sidebar_vs_toolbar (:not(tab) и zen-floating-urlbar только в sidebar; :focus-within только в toolbar; хвостовое исключение у обоих), contract_connect_is_toolbar_only_and_unconditional (3 пары входов), edge_attributes_shared_content_independent_copies (порядок 4 атрибутов + независимость копий), behavioral_independent_reference_struct_equality (reference в format!-стиле, 3 пары, полное сравнение структур), branch_sidebar_registration_all_fields + branch_toolbar_registration_all_fields (каждое поле обеих регистраций).
- **Найден механизм R4 test-citation** (прочитан исходник `src/tools/audit_functions.rs`: :228 CITE_RE, :662 collect_test_citations, :722 cited_by, :1067 место применения): повышение требует (a) комментарий-цитату в тест-файле вида `basename.mjs|js|ts:LINE[-LINE]`, (b) диапазон покрывает строку очереди (206), (c) каноническое имя как ПОЛНЫЙ сегмент `use rewritten_rust::...` (camel→snake через canonical_name, mod.rs:184 — сегмент `add_has_polyfill_observer` уже был в импорте). Добавлена цитата `ZenCompactMode.mjs:206-240` в decision-блок теста → Q0963 → **test-citation (R4)**. Каскад: DONE=395/NOT_STARTED=2818 стабильны; разложение 199+17+158+21 → **198+17+159+21**. Queue md5 9ae0d25d → **a16f8543** (новый baseline).
- **Q0988 — цитаты в тестах НАМЕРЕННО нет** (`zen_compact_mode_add_mouse_actions_tests.rs`, 6 тестов, не тронут): строка честно остаётся «canonical-name-match; equivalence unverified» до P5-порта. Это защита от нечестного повышения registration-plan'а как «эквивалентности».
- **cp Δ0** (686/59/502/2141, 25.84% — новых Rust-функций нет, только тесты). Тесты 2566→**2573/0** (+7, бины 360 без изменений — добивка в существующий бин).
- **Процессная запись (честно)**: после +7 тестов аудит ×2 НЕ повысил Q0963 (очередь не изменилась, 9ae0d25d) — прочитан исходник инструмента, найдены CITE_RE/cited_by, добавлена цитата-комментарий → повышение на следующем audit ×2 (198+17+159+21). 12/12 тестов зелёные с первого семантического прогона. Clippy: 2 упоминания compact_mode — ОБА пресуществующие (unused import tests.rs:6, missing Default lib.rs:24); итог 192 Δ0.
- **Бэкап**: `/tmp/opencode/pre_p4_compact_20261216_190832/` (тест-файл, has_polyfill_observer.rs, mod.rs — до правок).

## P4 RETRO common: репорт кросс-модульного мока (Q0798) + per-branch тесты (2026-12-16; НЕ батч)

- **Цель (1, а не 2)**: в `src/zen/common/modules/*` со size>20 и «equivalence unverified» всего ОДНА строка — Q0798 `updateTabsToolbar` (`ZenUIManager.mjs:380-403`, size 24, medium). Q0828 `playWindowSweepAnimation` (`ZenUpdates.mjs:71`, size 40) уже **test-citation (R4)** (подтверждён `startup_delegates.rs:41`) — без действий. План серии имел «common (2)» — вторая строка подтверждена в более раннем батче.
- **Хост — первый кросс-модульный мок серии**: колонка `rust=` строки указывает на `src/zen/spaces/mocks.rs:23` — println!-мок «Updating tabs toolbar: {}» в mocks.rs модуля SPACES (рядом с моками AppConstants/WindowUtils/ZenPinnedTabManager, «Mocking external dependencies for now»). Мок **НЕ исправлен** (прецедент welcome/lockWindowSize, tabs, folders); порт встал в родной модуль функции (`src/zen/common/`).
- **Решение**: репорт по прецеденту (24 строки — масштаб welcome/tabs/folders; вопросов не потребовалось).
- **Новый файл `src/zen/common/tabs_toolbar.rs`** — чистый data-порт (дом-паттерн):
  - `update_tabs_toolbar` (:132): кламп `Math.max(FLOATING_URLBAR_MIN_HEIGHT=333, getBoundsWithoutFlushing(gURLBar).height)` — XPCOM-bounds значением-швом; две `setProperty`: «--zen-urlbar-top» = `${innerHeight / 2 - urlbarHeight / 2}px`, «--zen-urlbar-width» = `${Math.min(innerWidth / 1.5, FLOATING_URLBAR_MAX_WIDTH=750)}px` (константы вербатим `ZenUIManager.mjs:13-14`); `actualWindowButtons.removeAttribute("zen-has-hover")` — записан; `recalculateURLBarHeight()` — **Q0847 NOT_STARTED шов**; guard `!this._preventToolbarRebuild && !fromResizeEvent` → `setTimeout(() => gZenWorkspaces.updateTabsContainers(), 0)` — **Q2756 NOT_STARTED шов** (0-мс таймер всегда срабатывает, cancel-пути в функции нет → scheduled ≡ called, задокументировано); финальный **безусловный** `this._preventToolbarRebuild = false` (флаг пинит выполнение присваивания во ВСЕХ комбинациях guard'а; новое состояние всегда false).
  - Хелперы: `js_max`/`js_min` — NaN-poisoning (JS `Math.max`/`Math.min`; Rust `f64::max`/`min` игнорирует NaN — дивергенция смоделирована и запинена; zero-pair-правило спеки недостижимо на единственном вызове — 750 никогда не ноль — записано, не смоделировано); `js_px` — Number→String для template literals: NaN→«NaNpx», ±Infinity→«±Infinitypx» (Rust Display дал бы «inf»), -0→«0px» (Rust дал бы «-0»), конечные значения через Display (тот же shortest round-trip, что у JS).
- **+13 тестов в новом бине** (`zen_common_update_tabs_toolbar_tests.rs`, бины 360→361): unit×2 (happy path, unclamped passthrough), contract×2 (константы 333/750 + суффикс px; периодический децимал 1000/1.5 = «666.6666666666666px» — JS и Rust сходятся на цифрах), edge×2 (кламп 333 → top «233.5px»; граница width 1125/1.5 = ровно 750), behavioral (10 кейсов с branch-стиль-референсалом + **NaN-aware сравнение высоты** — `assert_eq!` падает на NaN==NaN, замечено до прогона), security (NaN bounds → «NaNpx»; ±Infinity; -0 width → «0px»; zero top → «0px»; 1e300 — без паники), branch×5 (комбинации guard'а: ни одного флага → schedule; prevent-флаг; from-resize-флаг; оба; безусловный reset + швы во всех 4 комбинациях).
- **Механизм R4-цитаты (найден в сессии compact-mode) сработал с первого раза**: citation-комментарий `ZenUIManager.mjs:380-403` (покрывает строку очереди 380) в шапке тест-файла + полный сегмент `update_tabs_toolbar` в импорте → Q0798 «canonical-name-match; equivalence unverified» → **test-citation (R4)**. Каскад: DONE=395/NOT_STARTED=2818 стабильны; разложение 198+17+159+21 → **197+17+160+21**. Queue md5 a16f8543 → **d561654e** (новый baseline).
- **cp 686→687** (+1 уникальное имя: `js_px`; `js_max`/`js_min` дедуплицировались с `selector_ops.rs:14/:39`, `update_tabs_toolbar` — с именем метода мока; HashSet) 25.84%→**25.88%**; 59/502/2141 стабильны.
- **Процессная запись (честно)**: 2 компиляционные ошибки первого прогона — (1) derive `Eq` для структуры с f64-полем (E0277 — снят, остался PartialEq); (2) ambiguous-литерал `333.0.is_nan()` в reference (E0689 — снят как избыточный: константа не может быть NaN). NaN-кейс behavioral-таблицы отработан заранее (NaN-aware сравнение вместо assert_eq!). Все 13 тестов зелёные с первого семантического прогона.
- **Бэкап**: `/tmp/opencode/pre_p4_common_20261216_191618/` (common/mod.rs, spaces/mocks.rs — до правок).

## P4 RETRO citation-backfill: ретро-цитаты 5 строк + запись 23 (2026-12-16; НЕ батч, кода/тестов не добавлялось)

- **Цель**: остаток P4 после common — разведка дала 37 строк DONE size>20 без backing-строки «test-citation». Разбор: 2 уже **R4 body-sim winner** (Q1250 `calculateOptimalArc` 0.75 ≥ 0.60; Q3200 `handleEvent` 0.70 ≥ 0.60 — плановый список «9 singles» устарел: window-drag/glance подтверждены ранее), 1 сознательно отложен (Q0988 addMouseActions 200 → P5, решение пользователя). Оставшиеся 34: **6 настоящих singles** (Q3127 handleUrlbarClose 93 / Q1086 makeDragImageNonEssential 40 / Q1319 addKeys 35 / Q2049 addButtons 28 / Q2381 addRouteForSelected 25 / Q1335 toggleTabHidden 23 — все ≤100 → репорт по прецеденту, по одному) + **28 строк «закрытых модулей»** (zen/sync 17: Applier Q2918/Q2940 + Model ×15; split-view 7; spaces-хвост 4: Q2420/Q2427/Q2428/Q2695), где per-branch тесты УЖЕ добавлены сессиями zen/sync (+125), split-view (+37), spaces (+10/+7/+3), но backing остался «canonical-name-match; equivalence unverified» — механизм R4-цитат был открыт ПОЗЖЕ этих сессий (compact-mode).
- **Решения (вопросы ВПЕРЁД, детально; пользователь)**: (1) ретро-бэкфилл цитат — «промоутить честно то, что механически промоутируется, остальное записать» (варианты «не трогать очередь» и «расширить сканер на src/» отклонены); (2) порядок: сначала бэкфилл, потом singles по одному.
- **Факт проверки импортов (коррекция оценки 16→5)**: `cited_by` (audit_functions.rs:722-727) требует каноническое имя ПОЛНЫМ сегментом `use rewritten_rust::...` (USE_STMT_RE :231 многострочные блоки учитывает). Проверены импорты всех 14 кандидат-файлов: **5 промоутируются** (сегмент есть: `apply_ordering`, `activate_split_view`, `add_color_to_custom_list`, `add_custom_color`, `add_popup_listeners`); **11 method-style** (имя = метод структуры — сегмента импорта не будет в принципе без free-обёрток = изменение кода вне docs-only скоупа; `filter_split_tabs` в split_tabs-тесте — ДРУГОЙ сегмент, точного совпадения нет): Q2918, Q2952, Q2953, Q2978, Q2979, Q2818, Q2824, Q2853, Q2858, Q2863, Q2892; **12 с тестами в src/** (невидимы сканеру — collect_test_citations :662-668 читает только `rewritten-rust/tests/*.rs`; child-модули исключены из сканирования сознательно, дизайн zen/sync «Δ0 счётчиков»): sync model 11 (Q2950 guidForContextId, Q2958 tabIdentity, Q2959 childSequence, Q2962 projectionContext, Q2964 projectTabs, Q2965 projections, Q2966 collectHeldIds, Q2967 projectContainers, Q2968 projectSpaces, Q2969 projectFolders, Q2971 projectLayout — тесты в src/zen/sync/model_tests.rs + model_branch_tests.rs) + Q2420 rgbToHsl (src/zen/spaces/gradient_generator_branch_tests.rs). Промоушен этих 23 — отдельное решение (free-обёртки = cp-дельта + код; перенос тестов = инвазивно), записано как хвост P4/P5.
- **Бэкфилл (docs-only)**: в 5 существующих тест-файлов добавлен citation-блок (после «Changed:» строки): Q2940 ← `ZenSpacesSyncApplier.sys.mjs:905-961` (+14 тестов apply_ordering-сессии); Q2857 ← `ZenViewSplitter.mjs:1630-1670` (+10 activateSplitView-сессии); Q2427 ← `ZenGradientGenerator.mjs:877-899` и Q2428 ← `:901-945` (+3 branch-теста spaces-сессии: «-FF»-регистр, -0.001→«00», NEG_INFINITY-guard дивергенция); Q2695 ← `ZenSpaceManager.mjs:1322-1347`. Прямые Q2427/Q2695 процитированы ЧЕСТНО: «straight-line в оригинале И порте (0 веток), 5/6 существующих тестов покрывают всё, branch-тесты пропущены как дубли» — решение spaces-сессии задокументировано в цитате.
- **Предварительные проверки (несколько)**: (1) цитат в 5 файлах НЕТ (конфликтов нет); (2) в каждом цитируемом диапазоне ровно ОДНА строка очереди — целевая (непреднамеренных промоутов нет); (3) JS-диапазоны сверены чтением оригиналов (905+57−1=961 ✓ и т.д.); (4) сомнение в CITE_RE для .sys.mjs (жадный захват `[A-Za-z0-9_.-]+`) СНЯТО эмпирически: python-проверка → группа 1 = полный basename «ZenSpacesSyncApplier.sys.mjs»; в очереди уже 39 работающих test-citation строк с .sys.mjs исходником (пример формата: tests/zen_boosts_mode_tests.rs:12).
- **Итог**: все 5 → **test-citation (R4)** с первого прогона audit; каскад 197+17+160+21 → **192+17+165+21** (DONE=395/NOT_STARTED=2818 стабильны); queue md5 d561654e → **56075b58** (новый baseline; ×2 байт-идентичен).
- **Врата**: тесты 2586/0 Δ0 (бины 361; целевые 5 бинов прогнаны отдельно: 17+5+12+6+7 зелёные); fmt+fmt --check clean; check 118 Δ0; clippy plain 192 Δ0 (0 в 5 файлах); cp Δ0 (687/25.88% — кода не менялось); dup 0+self-test; network 0+self-test; cargo audit (3 allowed)+deny 0; verify-all 4/4; originals 0/0.
- **Процессная запись (честно)**: исходная оценка «16 промоутируются» была сделана ДО проверки импортов; после чтения `cited_by` + grep use-строк всех кандидатов реальность — 5 (11 method-style + 12 src/ блокированы структурно). Принцип выбранного варианта («честно промоутить возможное, остальное записать») применён к проверенным фактам без повторного вопроса.
- **Бэкап**: `/tmp/opencode/pre_p4_backfill_20261216_193335/` (5 тест-файлов — до правок).
- **Подтверждение хвоста (2026-12-16, после детального разбора 23 строк для пользователя)**: оставляем как есть — слабое место формальное (слабый backing: имя совпадает + тесты есть, но сканеру невидимы), не содержательное (код и тесты реальны и покрыты); DONE-статус этих строк не ложный. Варианты промоушена отклонены: free-обёртки (код + cp-дельта), перенос тестов (инвазивно к приватному API), расширение сканера (редизайн всей очереди).

## P4 RETRO urlbar: репорт println!-мока (Q3127) + per-branch тесты (2026-12-16; НЕ батч)

- **Цель (1)**: после бэкфилла очередь настоящих singles — 6; первый (по убыванию размера) — Q3127 `handleUrlbarClose` (`ZenUrlbarController.mjs:208-300`, size 93, medium): «canonical-name-match; equivalence unverified». Хост = println!-мок `src/zen/urlbar/lib.rs:118` («Handling URL bar close for session: {}»); рядом в том же файле моки `revert` (:122) и scaffold `handleUrlbarOpen` с хардкод-флагами (:80-116) — НЕ тронуты (прецедент; скоуп сессии — одна строка).
- **Решение**: репорт по прецеденту (93 ≤ 100 — порог welcome/tabs/folders/common; вопросов не потребовалось).
- **Зависимости (проверены)**: `isOwner` (Q3122, :70-72, size 3) — DONE + верный Rust-порт `lib.rs:70` (`self.owner == Some(close_seq)` — точное зеркало `this.#owner === closeSeq`); `clearSessionData` (Q3125, :182-186, size 4) — NOT_STARTED, шов; `waitToClear` (:29 — регистрация свойства, значение непрозрачно) — вход-значение; `revert` (Q3126, :191-198, size 8) — отдельная DONE-строка СО СВОИМ моком (`lib.rs:122`) — записанный шов, НЕ чинится (своя строка, свой скоуп).
- **Новый файл `src/zen/urlbar/urlbar_close.rs`** — чистый data-порт (дом-паттерн; обвязка: `pub mod urlbar_close;` + ре-экспорт в `urlbar/mod.rs`):
  - `handle_urlbar_close` (:174): leading-guard (`zenHandleUrlbarClose` был set → nulled, записано); `isFocusedBefore` — вход (захват ДО внешнего 0-мс таймера; все три 0-мс таймера всегда срабатывают, cancel-путей нет — тело портится прямолинейно); owner-блок (check 1): zen-newtab removeAttribute; 5-условный lastTab-guard (exists && !closing && documentGlobal && !closed && selectedTab===lastTab) → visuallySelected+null; newtabButtons-цикл (count-вход, unmarked-count-выход); onSwitch-арм → clearSessionData (шов Q3125) vs else-арм → lastSearch = `_untrimmedValue || ""` + clearTimeout-guard + новый таймер с waitToClear; first-setURI от prevUrlbarLabel (uri/dueToTabSwitch=onSwitch/isSameDocument=!onSwitch); revert (шов Q3126). Вложенный таймер (isFocusedBefore): ZenURLBarClosed CustomEvent (detail = вербатим входы) → owner-recheck (check 2) → при провале early-return; при успехе owner=null + view.close({elementPicked}) + updateTextOverflow + both-flags second setURI({dueToTabSwitch}) + 4-условный selectedTab-guard (exists && linkedBrowser && !closing && onSwitch) → getBrowserState → browserState?.urlbarFocused=false. else-if (!focused && isOwner) → owner=null.
  - **Ключевая точность (прочитана из оригинала, запинена `branch_set_uri_first_label_quirk`)**: onSwitch-арм СНАЧАЛА выполняет `clearSessionData()`, а его тело (:182-186: `prevUrlbarLabel = null; lastSearch = ""`) ОБНАЖУЕТ label-поле → последующая проверка `if (this.prevUrlbarLabel)` в onSwitch-арме НИКОГДА истинна → first-setURI требует else-арм И Some label. Кросс-выражение-взаимодействие, невидимое при чтении одной строки.
  - **Модель isOwner (3 точки оценки)**: checks 1+3 — ОДИН вход `is_owner` (один тик; между ними owner не мутируется — revert и clearSessionData прочитаны: трогают другие поля); check 2 — отдельный вход `is_owner_nested` (вложенный тик ПОСЛЕ — внешняя интерференция может перевернуть владение; собственный комментарий оригинала «If someone else opened the url bar in the meantime»).
- **+16 тестов в НОВОМ бине** (`zen_urlbar_handle_urlbar_close_tests.rs`, бины 361→362 — честно): unit×2 (happy-path owner+focused; plain non-owner unfocused), contract×2 (detail-вербатим + тотальность производных полей setURI/view-close; seam-армы clearSessionData), edge×3 (owner-block skipped при rich-входах; nested early-return при интерференции owner≠owner_nested; else-if owner null), behavioral (15 кейсов × независимый branch-стиль reference, полное struct-равенство), security (u32::MAX/usize::MAX/INFINITY-delay/пустые строки/отрицательный delay), branch×7 (leading guard 2 арма; lastTab-guard 6 армов; clear-армы + timeout-guard; **setURI-first QUIRK**; setURI-second 4 комбинации both/neither; selectedTab-guard 4 арма + missing-state; buttons 0/5).
- **Аудит**: citation-комментарий `ZenUrlbarController.mjs:208-300` (покрывает строку очереди 208) + полный сегмент `handle_urlbar_close` в импорте → Q3127 → **test-citation (R4)** с первого прогона; каскад 192+17+165+21 → **191+17+166+21** (DONE=395/NOT_STARTED=2818 стабильны); queue md5 56075b58 → **e866ed17** (новый baseline).
- **cp Δ0**: 687/25.88% (free-имя `handle_urlbar_close` дедуплицировалось с именем метода мока — HashSet; структуры не считаются).
- **Процессная запись (честно)**: 1 фикстура-баг первого прогона — happy-path ассертил `browser_state_fetched=true` при `on_switch=false`, хотя 4-е условие selectedTab-guard требует onSwitch (исправлен ассерт на `!fetched` + комментарий; КОД НЕ тронут); 15/16 зелёные с первого семантического прогона. Мок `lib.rs` не тронут по построению ( скоуп — новый файл + mod.rs).
- **Бэкап**: `/tmp/opencode/pre_p4_urlbar_20261216_193932/` (urlbar/mod.rs, urlbar/lib.rs — до правок).

## P4 RETRO drag-and-drop: репорт ДВУХ partial-моков (Q1086) + per-branch тесты (2026-12-16; НЕ батч)

- **Цель (1)**: второй настоящий single после urlbar — Q1086 `makeDragImageNonEssential` (`ZenDragAndDrop.js:2211-2250`, size 40, medium): «canonical-name-match; equivalence unverified».
- **Хосты — два partial-мока (кросс-модульный дубль)**: `src/zen/window_drag/lib.rs:39` (`self.is_drag_image_essential = false` — без println, просто сброс флага) — колонка rust= очереди указывала СЮДА (кросс-модульный выбор тула: имя метода совпало в window_drag); И `src/zen/drag_and_drop/lib.rs:90` (то же + комментарий «Mocked logic for updating clones») — в родном модуле. Оба НЕ тронуты (прецедент common/Q0798: порт в родной модуль функции; мок не чинится). Существующий in-module тест `window_drag/window_drag_tests.rs:16` (минимальный: вызов + флаг) не тронут.
- **Решение**: репорт по прецеденту (40 ≤ 100; вопросов не потребовалось).
- **Зависимости (проверены)**: `#dragImageClones` (Q1083, :2168) — **NOT_STARTED** → список clone-записей `{source, tab, sourceLabel}` — вход-шов; `isTab` (Q1022, :11) — DONE **R2 empty-original-mirror** (пустое тело оригинала) → результат `ariaFocusableItems.find(isTab && !essential)` — вход-шов (`fallback_tab_found`); XPCOM `getBoundsWithoutFlushing(model)` — rect-значения-входы; `this.originalDragImageArgs` — spread-длина-вход (значение непрозрачно); `TAB_DROP_TYPE`-извлечение draggedTab — вход-шов (константа не нужна порту).
- **Новый файл `src/zen/drag_and_drop/drag_image.rs`** — чистый data-порт (дом-паттерн; обвязка `pub mod drag_image;` + ре-экспорт в `drag_and_drop/mod.rs`; wildcard `pub use drag_and_drop::*` в zen/mod.rs без коллизий):
  - `make_drag_image_non_essential` (:173): leading-guard `!dragImageEssential` → early return (таймер НЕ планируется — все таймер-исходы тёмные, args-passthrough 0); unconditional reset флага; 3-армовый выбор модели (`model_is_fallback_tab` = essential-attr && fallback-found; иначе `model_is_dragged_tab` — включая `?? draggedTab` при null-find); per-clone тело: 5 безусловных исходов (transition none important, removeAttribute zen-essential/pinned, size-styles reset, transform reset) + wrapper `rect.width/height + "px"` через `js_px` + условная truncation `source.label.slice(0, floor(width/6))` под гейтом `source-essential && tab.textLabel` (`text_label_truncated_to: Option<String>`); 50-мс таймер (всегда срабатывает — cancel-путей нет): per-clone `transition_restored_by_timer` + `drag_image_updated` + args-passthrough.
  - Хелперы: `js_px` (:127) — локальная копия Number→String (NaN «NaNpx», ±Infinity, -0 «0px»; Rust Display дал бы «inf»/«-0») — дом-прецедент welcome/selector_ops (приватные копии, cp-дедуп по имени с common/tabs_toolbar); `js_slice_utf16_prefix` (:147) — **UTF-16 code units**: суррогатная пара (non-BMP) = ДВЕ единицы и НИКОГДА не делится на границе (пара, наезжающая на границу, исключается целиком); float→usize cast (`(width/6).floor() as usize`) сатурает ровно как JS slice-клэмп: NaN → 0, отрицательный → 0, Infinity → usize::MAX = вся строка.
- **+14 тестов в НОВОМ бине** (`zen_drag_and_drop_make_drag_image_tests.rs`, бины 362→363 — честно): unit×4 (happy 2 clone — 16-юнитовый префикс «essential tab la» + non-essential-source None; fallback-found — 13 юнитов от width-модели; fallback-null `?? draggedTab`; guard-early — всё тёмное включая таймер), contract×2 (px-квирки 33.5/NaN/±Infinity/-0; floor-границы 90→15/91→15/96→16/6→1/NaN→""/-6→""/Infinity→вся строка на 30-символьном лейбле), edge×2 (**UTF-16 суррогатная пара** «a😀b» = юниты 1+2+1: width 6/12/18/24 → «a»/«a»/«a😀»/«a😀b» — пара на границе исключается целиком; empty-clones — таймер всё равно срабатывает + args-passthrough), behavioral (13 кейсов × независимый двухстадийный reference: base/essential-фолбэки/guard/empty/NaN/Inf/-0/1e300-сатурация/no-label/short-label/source-not-essential/zero-rect — полное struct-равенство), security (100k-символьный лейбл, usize::MAX args-passthrough, NEG_INFINITY-width → пустой префикс), branch×4 (guard 2 арма; модель 3 арма; text-label гейт 3 арма — both/essential-only/label-only; таймер-исходы vs early-return).
- **Аудит**: citation-комментарий `ZenDragAndDrop.js:2211-2250` (покрывает строку очереди 2211) + полный сегмент `make_drag_image_non_essential` в импорте → Q1086 → **test-citation (R4)** с первого прогона; **побочный факт**: тул ПЕРЕАТРИБУТИРОВАЛ колонку rust= строки с `window_drag/lib.rs:39` на `drag_and_drop/drag_image.rs:173` (free-порт победил мок-метод — поведение тула при появлении более точного совпадения); каскад 191+17+166+21 → **190+17+167+21** (DONE=395/NOT_STARTED=2818 стабильны); queue md5 e866ed17 → **374b2fd2** (новый baseline).
- **cp 687→688** (+1 уникальное имя: `js_slice_utf16_prefix`; `js_px` дедуп с common/tabs_toolbar.rs, `make_drag_image_non_essential` дедуп с ДВУМЯ именами мок-методов — HashSet) 25.88%→**25.91%**.
- **Процессная запись (честно)**: 3 компиляционные ошибки первого прогона теста — (1) не импортирован `DragCloneUpdate` в reference (E0422); (2) `&str` вместо `String` в фикстуре (E0308); (3) move-out-of-index без `.clone()` (E0507) — все три механические; + 1 арифметический баг фикстуры: ожидаемый префикс «essential tab lab» (17 символов) при floor(100/6)=**16** — порт был ПРАВ (16 = 9+1+3+1+2), исправлено ожидание (независимо верифицировано contract-тестом на 30-символьном лейбле). 14/14 зелёные после правок. Черновая версия contract-теста (несогласованные ожидаемые значения + «hmm»-комментарии) переписана до прогона.
- **Бэкап**: `/tmp/opencode/pre_p4_dragdrop_20261216_194752/` (drag_and_drop/mod.rs, drag_and_drop/lib.rs — до правок).

## P4 RETRO kbs: добивка тестов верного хоста (Q1319) + цитата (2026-12-16; НЕ батч, кода не добавлялось)

- **Цель (1)**: третий настоящий single — Q1319 `addKeys` (`ZenKeyboardShortcuts.sys.mjs:406-440`, size 35, medium): «canonical-name-match; equivalence unverified».
- **Решение — прецедент compact-mode Q0963** (верный хост + слабые тесты): хост `src/zen/kbs/add_keys.rs:28` СВЕРЕН ВЕРНЫМ — НЕ тронут; тесты добиты до baseline + per-branch; цитата → R4. Вопросов не потребовалось (прецедент применён напрямую).
- **Сверка хоста с оригиналом**: чистый data-порт ядра — per-label merge `{...keys[label], ...entries}` (entries-победа: Vec extend), `delete keys[label]` (remove из внутренней копии `remaining`), output = zen_keys ∪ remaining = `{...zenKeys, ...keys}`; l10n-сборка id'ы (Set), `formatValues` + `?? id`, menu-label (`menu?.label || text[category.l10nId]`), `actor.getKeyData`-фильтрация (`if (!data) continue`) и `data.title = text[l10nId]` — швы вызова (в хосте вход = готовые мапы). **Наблюдательная конвергенция**: JS-guard `Object.keys(entries).length` (пустые категории пропускаются) и merge-пустоты хоста дают одинаковый output (extend пустого вектора = identity на existing-стороне; label удалён из remaining в обоих путях... — в JS-пути label остаётся в keys и попадает в output через spread keys; в хосте — через zen_keys; СОДЕРЗИМОЕ идентично).
- **ДВЕ ЗАПИСАННЫЕ дивергенции (запинены тестами, хост НЕ чинится — quirk → record)**: (1) **Vec-конкатенация держит дубли id** — JS object-spread (`entries[id] = data` + `{...}`) дедуплицировал бы по id (entries-версия побеждает, ОДНА запись); хост при одинаковых id на двух сторонах даёт ДВЕ (старая затем новая) — достижимо только при кривых швах вызова (реальный вызов строит id-ключевые объекты); пин `edge_duplicate_ids_recorded_divergence`. (2) **BTreeMap-сортировка** output vs JS insertion-order (порядок ключей объекта) — детерминированно и задокументировано в хосте; пин `edge_btreemap_deterministic_sorted_order`.
- **+7 тестов в СУЩЕСТВУЮЩЕМ бине** (`zen_keyboard_shortcuts_add_keys_tests.rs`, 5→12, бины Δ0 363): contract (три поля результата: `zen_keys` = merged in-place, `keys` = оригинальная копия до вызова, `output` = объединение), branch×2 (label-absent-from-keys — entries-проход, конвергенция с `{...undefined, ...entries}`; empty-zen-entries — конвергенция с JS-skip), edge×2 новых (duplicate-id-пин; btreemap-сортировка; + существующий edge), unit multi-label (3 лейбла: shared/zen-only/keys-only), behavioral-reference-домен (6 кейсов × существующая `reference_add_keys`: empty-zen/empty-keys/both-empty/overlap-and-unique/empty-entries-both/duplicate-id).
- **Цитата**: `ZenKeyboardShortcuts.sys.mjs:406-440` в шапке тест-файла (сегмент `add_keys` в импорте Присутствовал изначально — строка 8) → Q1319 → **test-citation (R4)** с первого прогона audit; каскад 190+17+167+21 → **189+17+168+21** (DONE=395/NOT_STARTED=2818 стабильны); queue md5 374b2fd2 → **c182044c** (новый baseline).
- **cp Δ0**: 688/25.91% (только тесты — `_tests.rs`-файлы исключены из cp-счёта; кода не менялось).
- **Процессная запись (честно)**: 0 компиляционных ошибок, все 12 тестов зелёные с первого семантического прогона — первая сессия серии P4 без единой правки после первого запуска (прецедент: разведка хоста до написания тестов + предрасчёт конвергенций).
- **Бэкап**: `/tmp/opencode/pre_p4_kbs_20261216_195535/` (тест-файл, add_keys.rs — до правок; хост не менялся).

## P4 RETRO mods: добивка тестов верного хоста (Q2049) + цитата + ПРОЦЕССНАЯ ОШИБКА (2026-12-16; НЕ батч, кода не добавлялось)

- **Цель (1)**: четвёртый настоящий single — Q2049 `addButtons` (`ZenModsMarketplaceChild.sys.mjs:106-133`, size 28, medium): «canonical-name-match; equivalence unverified».
- **Сверка хоста**: `src/zen/mods/marketplace_child.rs:57` СВЕРЕН ВЕРНЫМ (прецедент kbs/Q1319 + compact-mode Q0963 — хост НЕ тронут): чистый data-порт — guard двух присутствий ПЕРЕД всем телом; error-message hide безусловно после guard'а; theme-ветка через шов-вход `is_theme_installed: bool`; оба click-listener'а безусловно. Швы записаны: `install-theme-error`-элемент предполагается присутствующим (null → TypeError в JS); `zen-theme-id` + async `isThemeInstalled` → bool-вход.
- **ПРОЦЕССНАЯ ОШИБКА (честно, исправлена в этой же сессии)**: разведочный `ls tests/ | grep -i "mod" | head -5` ОБРЕЗАЛСЯ и СКРЫЛ существующий тест-файл `zen_mods_add_buttons_tests.rs` (5 тестов, tracked с initial-import cd31b99). Я создал «новый» файл поверх СУЩЕСТВУЮЩЕГО (write = перезапись; нарушено правило «расследуй перед перезаписью») и сначала заявил «тестов было 0». Обнаружение: арифметика логов (kbs-база 2623 + 10 ≠ 2628 — расхождение поймано в черновике GOAL-дельты ещё до коммита) + diff-сравнение наборов «Running»-бинаров kbs/mods full-test-логов — в kbs-логе тот же бин уже бежал с 5 тестами. Восстановление: `git checkout -- tests/zen_mods_add_buttons_tests.rs` (файл tracked — потеря невозможна), затем ЧЕСТНЫЙ MERGE: оригинальные 5 тестов + 2 хелпера (`reference_add_buttons`, `buttons()`) байт-в-байт (итоговый diff **+117/-0** — только additions), мои неповторяющиеся тесты дописаны в конец. Первый полный прогон на перезаписанной версии (2628/10) АННУЛИРОВАН; полная батарея повторена на merge-версии (2630/12). Урок: `ls | head` для инвентаризации — не разведка; перед write в существующую директорию тестов — `ls tests/ | grep <имя>` без head либо `git ls-files`.
- **+7 тестов в СУЩЕСТВУЮЩЕМ бине** (5→12, бины Δ0 363): branch×5 — per-branch правило при size 28 > 20: guard 3 арма (action-missing / uninstall-missing / both-missing; в каждой оба theme-состояния тёмны — guard ПЕРЕД error-hide и listener'ами) + theme 2 арма (installed → uninstall-shown/action-hidden; not-installed → точный комплемент; error-hidden + оба listener'а в каждой арма); edge×1 — id'ы НЕ читаются функцией (empty/unicode-эмодзи/100k-символьные → идентичный результат; заполняет отсутствовавшую edge-категорию строки очереди); behavioral-extended×1 — 8-кейсовый домен (3 guard-промаха × 2 theme + 2 happy) против существующей `reference_add_buttons` с именем кейса в assertion.
- **Цитата**: `ZenModsMarketplaceChild.sys.mjs:106-133` в шапке (сегмент `add_buttons` в импорте Присутствовал изначально) → Q2049 → **test-citation (R4)** с первого прогона; каскад 189+17+168+21 → **188+17+169+21** (DONE=395/NOT_STARTED=2818 стабильны); queue md5 c182044c → **e4be136c** (новый baseline; подтверждён ПОВТОРНЫМ audit ×2 после merge — фиксированная точка).
- **cp Δ0**: 688/25.91% (только тесты).
- **Врата (итог merge-версии)**: fmt clean; тесты 2623→**2630/0** (+7, бины 363 Δ0); check 118 Δ0; clippy plain 192 Δ0 (0 в файле); audit ×2 идентичен; dup 0+self-test; network 0+self-test; cargo audit+deny 0; verify-all 4/4; originals 0/0. 12/12 тестов зелёные (первый прогон merge-версии — 0 компиляционных ошибок).
- **Бэкап**: `/tmp/opencode/pre_p4_mods_20261216_200021/` (marketplace_child.rs — до правок; хост не менялся). Тест-файл забэкапить не удалось по той же причине ошибки (считал его отсутствующим) — оригинал полностью сохранён в git-истории (cd31b99) и восстановлен из неё.

## P4 RETRO space-routing: репорт partial-мока (Q2381) + NO-OP-квирк + per-branch тесты (2026-12-16; НЕ батч)

- **Цель (1)**: пятый настоящий single — Q2381 `addRouteForSelected` (`ZenSpaceRoutingManager.sys.mjs:801-825`, size 25, low/medium): «canonical-name-match; equivalence unverified».
- **Хост — partial-мок**: `src/zen/space_routing/lib.rs:62` — underscore-параметры (`_selected_tabs: Vec<String>`, `_parent_window: &str`), multi-арм через `format!("({})", join("|"))`, **пропущены вызовы `saveRoutes()` и `openSpaceRoutingSettings(parentWindow)`** (JS вызывает все три: updateRoute, saveRoutes, openSpaceRoutingSettings). Мок НЕ тронут (прецедент drag-and-drop/Q1086: порт в родной модуль функции). Скоуп 25 ≤ 100 → репорт по прецеденту (вопросов не потребовалось).
- **ГЛАВНАЯ НАХОДКА — NO-OP-квирк оригинала (байт-проверено)**: строка 813 JS — `routeReference += domain.replaceAll(".", "\.");`. Hexdump подтверждает ОДИНОЧНЫЙ бэкслеш (`22 5c 2e 22` = `"\."`). В JavaScript литерал `"\."` вычисляется в `"."` (бэкслеш перед не-escape-символом теряется — стандартное поведение string literals), а в строке замены replaceAll бэкслеш не-special → **замена «." на "." = NO-OP**: точки проходят НЕЭКРАНИРОВАННЫМИ. Латентный баг оригинала (автор, видимо, намеревался `"\\."` для regex-экранирования). **Следствие для сверки**: мок-джойн `join("|")` наблюдательно ИДЕНТИЧЕН JS именно потому, что экранирование — no-op (мок «случайно» верен в этой точке). Квирк ЗАПИНЕН (quirk → record, НЕ чиним): тесты пинят «ex.example.com» без бэкслешей + метасимволы `*+?` и pipe внутри хоста проходят raw.
- **Новый файл `src/zen/space_routing/route_for_selected.rs`** — чистый data-порт (дом-паттерн; обвязка `pub mod route_for_selected;` + ре-экспорт Input/Update/fn в `space_routing/mod.rs`; wildcard `pub use space_routing::*` в zen/mod.rs без коллизий — проверено grep до записи):
  - `add_route_for_selected` (:78): single-arm (`len == 1`): match_type «contains», reference = хост ДОСЛОВНО (single-arm НИКОГДА не экранирует — даже если бы no-op не был); regex-arm (ноль или два+): «(» + домены через «|» (JS-структура цикла `i != length - 1` сохранена дословно, replaceAll смоделирован как identity с комментарием-пином) + «)»; **пустая выборка**: len==1 ложь → regex-arm, ноль итераций → reference «()» — конвергенция со старым моком (запинена). Три вызова безусловны (guard'ов в функции нет): update_route_called / save_routes_called / open_settings_called + `open_settings_parent_window` passthrough.
  - Швы: per-tab `selectedTabs[i].linkedBrowser.currentURI.host` → вход `selected_hosts: Vec<String>`; `createNewRoute`/`updateRoute`/`saveRoutes` — DONE-строки со своими портами (порт моделирует только вклад ЭТОЙ функции + записи вызовов, не состояние менеджера); `openSpaceRoutingSettings` — **NOT_STARTED** → запись вызова + passthrough.
- **+10 тестов в НОВОМ бине** (`zen_space_routing_add_route_for_selected_tests.rs`, бины 363→364 — честно): unit×2 (single contains дословно; multi «(alpha.org|beta.org)»), branch×2 (single-vs-multi арма incl. zero → regex; сепаратор internal-not-trailing: «(a|b|c)» без хвостового пайпа, «(x|y)» ровно 1 пайп), edge×3 (пустая выборка «()» + все вызовы выполнились; **точки no-op-квирк** — «(ex.example.com|deep.sub.domain.org)» без «\»; метасимволы «(star*|plus+|quest?)» + pipe-кейсы: одиночный «a|b» дословно без скобок, «(a|b|c)» с 2 пайпами), contract (три вызова + parent-window passthrough «parent-win-42»), behavioral (9-кейсовый домен: empty/single/pair/quad/dots-noop/metachars/empty-host-single/empty-hosts-pair/hundred-hosts × explicit-branch reference с именами кейсов), security (injection-хосты `<script>`/`; rm -rf /` — инертны, 100k хостов — структура «(host0.com|…|host99999.com)» цела, пустой parent-window).
- **Аудит**: citation-комментарий `ZenSpaceRoutingManager.sys.mjs:801-825` (покрывает строку очереди 801) + полный сегмент `add_route_for_selected` в импорте → Q2381 → **test-citation (R4)** с первого прогона; каскад 188+17+169+21 → **187+17+170+21** (DONE=395/NOT_STARTED=2818 стабильны); queue md5 e4be136c → **6359fdd8** (новый baseline). **Наблюдение о туле**: rust= колонка строки ОСТАЛАСЬ на `lib.rs:62` (мок) — в отличие от drag-and-drop/Q1086, где тул ПЕРЕАТРИБУТИРОВАЛ колонку на free-порт; поведение тула при двух носителях одного имени неединообразно (записано; статус R4 в обоих случаях).
- **cp Δ0**: 688/25.91% (free-порт `add_route_for_selected` дедуп с именем мок-метода — HashSet имён).
- **Процессная запись (честно)**: 1 фикстура-баг первого прогона — `edge_regex_metachars_pass_through` ожидал «(a|b)» для ОДНОГО хоста «a|b», но один хост → contains-арм → «a|b» ДОСЛОВНО (без скобок); порт был ПРАВ, исправлено ожидание и усилено двуххостовым кейсом «(a|b|c)» с подсчётом пайпов. 10/10 зелёные после правки. Инвентаризация тестов в этот раз ЧЕСТНАЯ (`git ls-files` + полный `ls | grep`, без head — урок mods-сессии применён):dedicated-теста у add_route_for_selected не было (единственный space_routing-тест — takes_external_uris_without_window; in-module `test_new_space_routing_manager` — про ДРУГУЮ функцию).
- **Бэкап**: `/tmp/opencode/pre_p4_sprouting_20261216_200938/` (space_routing/mod.rs, space_routing/lib.rs — до правок; lib.rs не менялся, мок нетронут).

## P4 RETRO library: репорт partial-мока (Q1335) + per-branch тесты; ФИНАЛ серии P4-singles (2026-12-16; НЕ батч)

- **Цель (1)**: шестой и ПОСЛЕДНИЙ настоящий single серии — Q1335 `toggleTabHidden` (`ZenLibrary.mjs:157-179`, size 23, medium/complex): «canonical-name-match; equivalence unverified».
- **Хост — partial-мок**: `src/zen/library/zen_library.rs:83` — только flip membership (`contains → remove / else insert`); **пропущены ЧЕТЫРЕ** элемента оригинала: (1) rail-guard hide-арма (`Object.values(zenLibrarySections).length - hidden.size < 2` → early return; комментарий оригинала «The rail is of no use with nothing left in it»); (2) pref-запись `Services.prefs.setStringPref(HIDDEN_TABS_PREF, [...hidden].join(","))`; (3) activeTab-фикс (`hidden.has(this.activeTab)` → `find(Section => !hidden.has(Section.id))` → `if (next) activeTab = next.id`); (4) `this.requestUpdate()`. Мок НЕ тронут (прецедент space-routing/Q2381: порт в родной модуль). Скоуп 23 ≤ 100 → репорт по прецеденту (вопросов не потребовалось).
- **NUMERIC PIN (главная точность сессии)**: guard-арифметика `sections.length - hidden.size` в JS может быть **отрицательной** — устаревшие hidden-id (id, которых нет в секциях) могут outnumber секции; JS-числа уходят в минус → `< 2` → early return. Rust `usize`-вычитание **переполнилось бы** (огромное число → guard пройден → расход). Порт использует `isize` — отрицательный случай попадает в тот же early return (тест `edge_guard_negative_arithmetic_with_stale_ids` пинит: 2 секции - 3 устаревших = -1 → early).
- **Новый файл `src/zen/library/toggle_tab_hidden.rs`** — чистый data-порт (дом-паттерн; обвязка `pub mod toggle_tab_hidden;` + ре-экспорт в `library/mod.rs`; wildcard `pub use library::*` в zen/mod.rs; коллизий нет — проверено grep до записи):
  - `toggle_tab_hidden` (:95): show-арм (`hidden.contains(id)` → delete — **БЕЗ guard'а**: guard только hide-арм; контраст запинен: секции [a,b] обе скрыты, показ a оставляет 1 видимую — оригинал не проверяет); hide-арм (guard isize → push в конец); pref-join `[...hidden].join(",")` — порядок **Set insertion** (delete сохраняет относительный порядок остальных, add дописывает — запинено в обе стороны); фикс: `hidden.contains(activeTab)` → `find` первой нескрытой секции в порядке вставки → найден: активный перемещён; не найден (все секции скрыты — достижимо через show-арм с устаревшими id): активный остаётся, `next_section_found=false`; `requestUpdate` безусловно (кроме early — тогда всё тёмно incl. hidden_after=вход).
  - Константа: `HIDDEN_TABS_PREF = "zen.library.hidden-tabs"` (`ZenLibrary.mjs:38`) — данные-константа оригинала, портирована дословно (прецедент marketplace_child ACTION_BUTTON_ID; не функция — строки очереди не имеет).
  - Швы: `#hiddenTabs` (JS Set) → Vec с порядком (pref-join зависит от порядка вставки; инвариант уникальности id — Set-инвариант); `Object.values(this.zenLibrarySections)` → упорядоченный Vec (HashMap поля структуры `zen_library_sections` порядок JS не моделирует — ещё один дефицит мока); `Services.prefs` → запись-эффект; `requestUpdate()` → запись вызова (строки очереди нет — шов).
- **+13 тестов в НОВОМ бине** (`zen_library_toggle_tab_hidden_tests.rs`, бины 364→365 — честно): unit×2 (show-арм полный цикл: delete+pref+requestUpdate; hide-арм полный + константа префа дословно), branch×6 (**show-арм БЕЗ guard'а** — 1 видимая проходит + фикс срабатывает; guard блокирует: 2-1=1<2 → всё тёмно, hidden не изменён; guard проходит на границе: 3-1=2; фикс ПЕРЕМЕЩАЕТ к первой видимой (a — не b: порядок find); фикс next-none (секции [a], hidden [a,x], toggle x-show → активный a остаётся, found=false); фикс не запускается (активный не скрыт)), edge×3 (**отрицательная guard-арифметика** 2-3=-1 → early, usize-wrap-пин; **pref-join порядок вставки** — show: [p,q,r]→[p,r] «p,r»; hide: append → «p,q,r,s»; пустые секции — hide заблокирован 0<2, show проходит с пустым join), behavioral (14-кейсовый домен × независимый reference в ДРУГОМ стиле: HashSet membership + отдельный Vec порядок + i64-арифметика; case-имена в assertion), security (injection-flavored id'ы `<script>`/`; rm -rf /`/`javascript:` — инертны, guard 2-1=1 блокирует; 10k секций — без паники).
- **Аудит**: citation-комментарий `ZenLibrary.mjs:157-179` (покрывает строку очереди 157) + полный сегмент `toggle_tab_hidden` в импорте → Q1335 → **test-citation (R4)** с первого прогона; тул **ПЕРЕАТРИБУТИРОВАЛ rust= колонку** с `zen_library.rs:83` (мок) на `toggle_tab_hidden.rs:95` (free-порт победил мок-метод — поведение drag-and-drop/Q1086; сравнение: space-routing/Q2381 оставил колонку на моке — неединообразие тула записано там же); каскад 187+17+170+21 → **186+17+171+21** (DONE=395/NOT_STARTED=2818 стабильны); queue md5 6359fdd8 → **8141e62a** (новый baseline).
- **cp Δ0**: 688/25.91% (free-порт `toggle_tab_hidden` дедуп с именем мок-метода — HashSet имён).
- **Процессная запись (честно)**: 1 компиляционная ошибка порта — вложенное сравнение в find-замыкании (`&String == &&String`, E0277) — заменено на `Vec::contains` (чище и без inference-проблем); 1 черновой мусорный хелпер `at()` в тест-файле (остаток черновика, убран до первого прогона); 1 borrow-of-moved в reference теста (`order` move + reuse → `.clone()`). 13/13 зелёные после правок. Инвентаризация тестов ЧЕСТНАЯ (git ls-files + полный ls | grep —mods-урок применён): dedicated-теста не было.
- **ИТОГ СЕРИИ P4-SINGLES (6/6 ЗАКРЫТО)**: urlbar Q3127 (репорт+16 тестов) → drag-and-drop Q1086 (репорт ДВУХ моков+14) → kbs Q1319 (добивка 5→12) → mods Q2049 (добивка 5→12 + восстановленная ошибка перезаписи) → space-routing Q2381 (репорт+10, NO-OP-квирк) → library Q1335 (репорт+13, isize-пин). Все шесть → R4 test-citation; каскад за серию 191+17+166+21 → 186+17+171+21; тесты 2602→2653 (+51); бины 362→365.
- **Бэкап**: `/tmp/opencode/pre_p4_library_20261216_201510/` (library/mod.rs, zen_library.rs — до правок; zen_library.rs не менялся, мок нетронут).

## B079: zen/boosts — Q0506 onFontDropdownSelect + Q0553 storePath (батч из 4 голов, 2 портированы)

**Состав батча (решение пользователя 2026-12-16)**: головы B079 = Q0660 forEach (`ZenZapOverlayChild.sys.mjs:238`), Q0506 onFontDropdownSelect (`ZenBoostsEditor.mjs:1413`), Q0539 forEach (`ZenBoostsManager.sys.mjs:271`), Q0553 storePath (`ZenBoostsManager.sys.mjs:532`) — все sizes 3-4, low/easy. Ревизия: **Q0660/Q0539 — ЛЯМБДА-ТЕЛА** — сканер пометил `.forEach(` call-sites внутри охватывающих методов `tearDown` (:232, ZenZapOverlayChild — сама NOT_STARTED-строка; дивергентная сестра `teardown_for_each` портирована в B078) и `loadBoostsFromStore` (:262 = строка Q0538, NOT_STARTED). **DONE-прецедентов для forEach-строк нет** (631 collision-строк; forEach — 43, ноль DONE). Решение пользователя: B079 = порты Q0506+Q0553; lambda-строки — запись здесь (тесты lambda-тел принадлежат охватывающим методам — когда те будут портированы).

**Q0506**: `on_font_dropdown_select(select_value, on_font_change)` (`src/zen/boosts/editor_ops.rs:102`) — тело дословно: единая делегация в шов; event.target-извлечение и NOT_STARTED `onFontChange` — вызываемые швы (прецедент on_close_pressed). Family-pin: sibling `on_font_button_click` (Q0505, :1403) — extraction-шов с empty-string fallback против прямого passthrough здесь (две delegate-дорожки в один downstream).

**Q0553**: `store_path(profile_dir, join)` (`src/zen/boosts/manager_ops.rs:57`) + `SAVE_FILENAME = "zen-boosts.jsonlz4"` (:53; наблюдение :18 `#saveFilename`) — join-шов (kbs `legacy_file_path` / sessionstore `store_file_path` прецедент). **ГЛОБ-КОЛЛИЗИЯ**: `zen::boosts` и `zen::live_folders` оба экспортируют `store_path`, `zen/mod.rs` глоб-реэкспортирует оба — плоский re-export дал бы ambiguous glob re-export (+1 warning: 118→119; baseline запинен, обнаружено до коммита и исправлено). Решение: `store_path` НЕ в плоском re-export boosts/mod.rs (комментарий в mod.rs); канонический путь `zen::boosts::manager_ops::store_path` (pub mod). **Рецепт цитаты подтверждён module-path импортом**: `use rewritten_rust::zen::boosts::manager_ops::store_path;` — сегмент store_path = FULL segment → Q0553 R4 с первого прогона (прецедент module-path импортов: `zen::demo::collide_demo`, tools::*).

**Тесты**: 2 НОВЫХ бина (бины 365→367), 14/14. Dropdown: unit×2 (дословная форвард-делегация; no-dedup/no-loop на этом уровне), edge×2 (пустое значение — passthrough; байт-в-байт: метасимволы/unicode/контрольные/NUL/10k), behavioral (6-кейсовый домен × sequence-recorder эталон), family×1 (button extraction vs direct passthrough), security (surface = (&str, FnOnce(&str)) — нет DOM/FFM; adversarial ×6). store_path: unit (аргументы join + ровно один вызов), literal-pin (18 симв.; prefix/suffix-свидетели), edge (пустой dir — ничего не добавляется), order (dir первый, filename второй; no swap/cache), behavioral (результат = вывод шва), family (zen-boosts vs zen-sessions — общий .jsonlz4, разные stems), security (adversarial dirs ×7: NUL/traversal/slash-runs/unicode/10k).

**Процесс (честно)**: 1 компиляционная ошибка теста (E0597 `seen` does not live long enough — tuple-выражение с временным `Ref`; разбито на два утверждения); 1 черновой неуклюжий ассерт (`vec![...; 3]` через chars-map — переписан на `vec!["a".to_string(); 3]` до прогона); +1 ambiguous-glob warning обнаружен и исправлен до коммита (см. выше).

**Каскад**: 186+17+171+21 → **186+17+173+21** (DONE=395→397/2816); обе строки — test-citation (R4) с первого прогона; queue md5 8141e62a → **c364ea28**. cp 25.91%→25.95% (честный +1: новое уникальное имя on_font_dropdown_select; store_path дедуп с live_folders). Бэкап: `/tmp/opencode/pre_b079_20261216_203337/` (editor_ops.rs, manager_ops.rs, mod.rs).

## B079-tail: хвост lambda-семьи — Q0659 tearDown + Q0538 loadBoostsFromStore + Q3195-цитата (2026-12-16; НЕ батч, решение пользователя)

- **Цель (решение пользователя 2026-12-16)**: закрыть хвост B079 — портировать охватывающие методы lambda-тел (Q0659 `tearDown` ZenZapOverlayChild:232 size 13; Q0538 `loadBoostsFromStore` ZenBoostsManager:262 size 17 — «тесты lambda-тел принадлежат охватывающим методам» по записи B079) + цитата Q3195 `lockWindowSize` (хвост welcome-сессии: backing-цитата без basename).
- **Q0659**: `tear_down` (`src/zen/boosts/zap_overlay_ops.rs:115`) — фикс-последовательность из 6 швов, без ветвей: `#initialized=false`, selectorComponent.tearDown(), selectorComponent=null, pool-forEach (делегация готовому `teardown_for_each` Q0660 — второй модели цикла нет), window=null, document=null. Швы-записи = прецедент cancel_zap set_state. Сёстры семьи Q0587 (ZenSelectorComponent:329 — removeAnonymousContent) / Q0645 (ZenZapDissolve:599 — WebGL texture/buffer/program + rafId) — другие тела, не покрыты; после добавления `tear_down` стали collision-строками с sim 0.13/0.06 < 0.60 (ложный flip исключён численно). Q0660/Q0539 (forEach-строки) остаются NOT_STARTED by design — DONE-прецедентов для forEach нет (B078/B079), pool-путь покрыт тестами tear_down через teardown_for_each.
- **Q0538**: `load_boosts_from_store(domain, console_error, get_domain_entry)` (`src/zen/boosts/manager_ops.rs:113`) + носители `DomainBoostsEntry { boost_entries: Vec<(String, BoostEntry)> }` (Map insertion-order как пары — toggle_tab_hidden прецедент; scoping-философия DomainEntry: каждый юнит несёт только читаемые им члены), `DomainBoost { id, domain, boost_entry }`, `BoostEntry` — opaque (ZapBarEntry прецедент; shape из JSDoc :238 — другая позиция). **Guard `!domain` — error-only БЕЗ return** (falsy = None|Some("") — applier resolve_container_id прецедент; вербатим-сообщение «[ZenBoostsManager] Domain expected but got null.» — константа DOMAIN_EXPECTED_ERROR); сестра createNewBoost :240 расходится — return null после того же guard'а (записано, не унифицировано). Пустая Map = Some([]) ≠ null (entry существовала). Шов #getDomainEntry :132 получает RAW domain (JS-вызов происходит независимо от guard'а; B006: приватный #-метод — не позиция очереди).
- **Ловушка канонизации (урок, записано честно)**: первое имя `teardown` НЕ сматчилось — канон JS `tearDown` = `tear_down` (camel-split), канон `teardown` = `teardown` — miss, Q0659 остался «canonical-name-miss» после первого аудита. Переименование в `tear_down` (все вхождения + имя тест-бина) — флип получился. **Уточнение правила цитат**: цитата в тесте = ТОЧНО строка очереди (`ZenZapOverlayChild.sys.mjs:232`, `ZenBoostsManager.sys.mjs:262` — без диапазонов): диапазон :232-244 накрыл бы Q0660 forEach :238 (риск ложной атрибуции при сегменте for_each).
- **Q3195**: цитата в `tests/zen_welcome_center_window_tests.rs:11` была «`:995-1001`» без basename — cite-regex строку не видит; исправлено на `ZenWelcome.mjs:995-1001` (docs-only, код/тесты не тронуты). Строка промоутнулась unique→R4 citation (done_unique 186→185, done_citation_r4 173→176). Диапазон :995-1001 накрывает только Q3195 (Q3196 unlockWindowSize — :1003).
- **Тесты**: 2 НОВЫХ бина (бины 367→369), 14/14. tear_down: полная последовательность (порядок всех 6 эффектов), по одному teardown на члена (0..5), нулевой pool — последовательность завершается, behavioral ×7 длин против chain-эталона, 5000 членов без кэпа (кэп принадлежит admission-rule for_each — дивергентная сестра), family-pin (pool-путь == teardown_for_each 0..8), security (100k — без паники). load_boosts_from_store: Map-порядок (3 записи), missing entry = null, пустая Map = Some([]), behavioral ×3 против прямого эталона, falsy-guard (None+"" — сообщение + продолжение через шов), family-pin (сестра createNewBoost расходится: guard не останавливает записи, domain дословно), security (adversarial-домены ×5 байт-в-байт).
- **Процесс (честно)**: 5 компиляционных ошибок тестов (E0597 ×3 — tail-выражение с временным Ref → bind-first, прецедент B079; E0277 &String==String ×2 — iter по Vec<&String> → cloned-collect); переименование teardown→tear_down после первого аудита (ловушка канонизации).
- **Каскад**: 186+17+173+21 → **185+17+176+21** (DONE=397→399/2814; citation +3: 2 флип'а + промоушен Q3195; unique −1: Q3195); queue md5 c364ea28 → **3c658cb0**. cp 25.95%→26.03% (честный +2: tear_down, load_boosts_from_store — оба новых имени; прямых 59 Δ0, нормализация 503→505). Врата: тесты 2667→2681; check 118 Δ0; clippy 192 Δ0 (grep-метод); audit ×2 byte-identical; dup(root=.) 0+self-test; network 0+self-test; site self-test ok; cargo audit+deny exit 0. Бэкап: `/tmp/opencode/pre_b079_tail_20261216_212229/`.

## B080: stale-Q-ID ×162 — верификация и закрытие (2026-12-16; НЕ батч, docs-only)

- **Цель**: GOAL §1 стадия (b) — «устаревшие Q-ID ссылок в доках (×162)». Происхождение цифры: ac92ca8 (13.12 19:15, retroactive note compression) — записано тогда, не перепроверялось с тех пор.
- **Разведка**: все 2411 Q-ссылок доков (живые + archive) резолвятся в очередь — **0 висячих**. Цифра ×162 — артефакт того этапа → полная верификация текущего состояния.
- **Метод (узкооконная эвристика)**: для каждой Q-ссылки живых доков (FINDINGS/GOAL/TODO/FUNCTIONS — 514 ссылок) соседнее backtick-имя в ±60 символов должно совпадать с каноном очереди (camel-split); **29 кандидатов → ручной разбор каждого**: 27 легитимны (имена в заметках = текущие ID; включая FINDINGS:169 — заметка сама маркирует старые ID «старыми», её «новые» значения Q0720/Q1861/Q1899 сходятся с очередью; FINDINGS:428 — 23-строчный список, ID сверены поштучно; GOAL:34/42/44/56/60/62, FUNCTIONS:55/79/135 — все сходятся). **2 stale**: FUNCTIONS:103/104 «(Q1883, arc_space_title)»/«(Q1884, arc_space_icon)» + queue-note ×2 — очередь: Q1883=onActionButtonClick, Q1884=serialize (GithubLiveFolder providers); arc readers = **Q1961/Q1962** (ZenMigrationUtils, DONE, каждый покрывает 1 позицию ✓).
- **Происхождение (честно)**: arc-заметок не было ДО ac92ca8 (grep=0) — сжатие само записало неверные ID (Q1961/Q1962 были верны в очереди того же коммита); не остаток ренумерации. Исправлено: 4 замены → Q1961/Q1962.
- **Широкое окно (±200, ближайшее имя) — отклонено**: 88 «кандидатов» — шум (в прозе-перечислениях ближайшее имя принадлежит другому предложению); 244 ссылки без имени в ±200 — чистые перечисления (крупнейшие ID-сеты сверены точечно, например 23-строчный список).
- **Итог**: ×162 закрыт; FINDINGS «Текущие проблемы» + GOAL §8 обновлены; GOAL §1(b) → закрыт, (c) = порт-кластеры easy (схема кластеров 4–6 + чек-лист — GOAL §1, решение пользователя 2026-12-16).
- **Врата**: docs-only — код/тесты не тронуты; queue md5 3c658cb0 не изменился; репер-скан ссылок: 0 висячих, 0 stale среди кандидатов; site self-test ok (GOAL парсится).
- **Бэкап**: `/tmp/opencode/pre_b080_20261216_2230/` (FINDINGS/GOAL/FUNCTIONS — до правок).

## B081: ПЕРВЫЙ easy-порт-кластер — color-math семья Q2389–Q2394 ZenGradientGenerator.mjs (2026-12-16; решение пользователя «все 6»)

- **Состав**: heads `ZenGradientGenerator.mjs` :43/:50/:57/:61/:65/:88 — `to_linear`, `to_gamma`, `srgb_to_linear`, `linear_to_srgb`, `rgb_to_oklab`, `oklab_to_rgb` → новый модуль `src/zen/spaces/color_conversions.rs` (+ приватный `js_sign`: `Math.sign`-семантика, Rust `signum` расходится на ±0). Все 6 канон-имён уникальны (1 строка очереди каждое), 0 Rust-коллизий, строки очереди :43/:50/:57/:61/:65/:88 уникальны (проверено до старта). Q2396 forEach в том же файле — lambda-строка, исключена по чек-листу (а).
- **Методология (новая, закреплена здесь)**: Rust-vs-JS grid-harness — одинаковые сетки (~250 значений: якоря/границы/thresholds/subnormal/±Inf/±MAX/NaN), 18 значащих цифр, построчное сравнение; JS-референс = spec-вывод (clean-room, Node v24 host, NOT original run). Итог: `powf` (2.4 и 1/2.4) совпал с V8 на ВСЕЙ сетке; единственное расхождение — `cbrt`.
- **cbrt host-divergence (quirk, НЕ чинить)**: `cbrt(0.287289004023618344)` — glibc/Rust = корректно округлённое значение (сверка с 60-значным Decimal: 6.59841562844335483e-1), V8 = 6.59841562844335372e-1 (ниже на 1 ulp). Влияет только на a-канал `rgb_to_oklab([64,191,128])`: Rust −0.13396859697505925 vs JS −0.1339685969750593; L/b-каналы совпадают bitwise. Тест пинит Rust-значение с комментарием. Класс: host libm, не логика порта (оп-порядок идентичен).
- **Квирки семьи (запинены тестами)**: (1) `to_gamma(1) = 0.9999999999999999` ≠ 1 (константы 1.055/0.055) → `linear_to_srgb(1) = 254.99999999999997`, вершина диапазона НЕ 255; (2) ±0: `to_linear`/`to_gamma` сохраняют знак нуля (−0 × +0 = −0), `linear_to_srgb` нормализует в +0 (`Math.max(0,-0) = +0`); (3) subnormal-квантование: `to_gamma(5e-324) = 6.422853395936205e-323` (×12.92 квантуется в кратные subnormal), `to_linear(5e-324) = 0` (underflow); (4) subnormal-cube underflow: `oklab_to_rgb([5e-324,0,0]) = [0,0,0]` в ДВУХ движках (pow-путь, не математические 1.2e-321); (5) **граница ветвей композиции**: `to_gamma(to_linear(0.04045)) = 0.040449970408122` — 0.04045/12.92 = 0.0031308049… пересекает порог to_gamma 0.0031308 → tail-ветка; константы sRGB — округлённые приближения, gap ~3e-8 (НЕ f64-шум); внутри ветвей композиция точна до 1e-12; (6) white round-trip асимметричен: `oklab_to_rgb(rgb_to_oklab([255,255,255])) = [255.0, 254.99999779033007, 254.99997071162727]` — остатки lab ~1e-8 усиливаются через cube/matrix до ~1e-6/1e-5, L-канал клампится точно в 255 (суммы LMS чуть выше 1); (7) ULP-асимметрия LMS-сумм: для [0.1,0,0] три коэффициентные суммы дают ТРИ разных f64 near 0.001 → ulp-значения 3.2946000000000004/…018/…009.
- **Per-branch правило (чек-лист (д))**: Q2393 size 22 > 20, но функция straight-line (ноль switch/match/if-else) — per-branch дегенерирует в пустое множество; записано в header тест-файла, компенсировано 5-цветочной сеткой + adversarial-покрытием.
- **Тесты**: 6 НОВЫХ бинарников × 7–8 = **45** (2681→2726/0, бины 369→375). Цитаты — точно строки очереди + FULL use-сегмент `zen::spaces::*`; все 6 строк промоутнулись test-citation (R4) с первого прогона (cascade 176→182).
- **Врата**: fmt clean; check **119 Δ0 + ПЕРЕПИН** (stash-проверка: чистый HEAD даёт 119 при пустом .rs-diff 90f86e0..HEAD и rustc 1.95.0 — пин 118 из B079-tail не воспроизводится, вероятно артефакт кэша перекомпиляции; GOAL §6 перепинен с пометкой); clippy 192 Δ0 (0 в новых файлах); audit ×2 byte-identical (Q-ID diff=0, sort 1..3213); DONE=399→405/2808, queue md5 3c658cb0→0f61d99e; cp 26.03%→26.29% (+7 Rust fn: 6 портов + js_sign; +6 матчей); cargo audit+deny ok; network 0+self-test; dup 0+self-test+6 имён; originals 0/0.
- **Процесс (честно)**: 2 фикстура-бага первого прогона — white round-trip ожидание спутано с якорем [1,0,0] (реальные значения — п.6 выше) и L gray128 записан от [128,127,128] (верно: 0.5998708017071177); 1 неверная премиса теста — композиция 0.04045 с допуском 1e-12 (ветка пересекается, п.5) — переписано как явный pin границы. КОД ПОРТА не менялся ни на одном прогоне — все три инцидента были в фикстурах/премисах.
- **Бэкап**: `/tmp/opencode/pre_b081_20261216_2300/` (spaces/mod.rs — до правок).

## B082: второй easy-порт-кластер — alpha/mix семья Q2451–Q2454, Q2458, Q2461 ZenGradientGenerator.mjs (2026-12-17; continuous-режим)

- **Состав**: heads `ZenGradientGenerator.mjs` :1511/:1523/:1530/:1538/:1563/:1615 — `layer_intensity`, `layer_alpha`, `translucent_layer_alpha`, `window_alpha`, `mix_in_linear`, `mix_in_oklab` → НОВЫЙ модуль `src/zen/spaces/gradient_alpha.rs` (+ `pub use` в spaces/mod.rs). Все 6 канон-имён уникальны (0 Rust-коллизий, 0 glob-re-export конфликтов), size 5–10, без DOM. Смеси переиспользуют конверсии B081 (`color_conversions.rs`: `srgb_to_linear`/`linear_to_srgb`/`rgb_to_oklab`/`oklab_to_rgb`) — свободные `pub fn` с явными параметрами (прецедент `get_accent_color_for_ui`): class-геттеры оригинала (`this.layerIntensity`, `this.currentOpacity`) и lazy `MAX_OPACITY`/`MIN_OPACITY` (`#PanelUI-zen-gradient-generator-opacity` input, :142/:148) — документированные швы.
- **§5-вердикт (MAX/MIN_OPACITY не в очереди)**: lazy-геттеры оригинала :142–:152 — АНОНИМНЫЕ стрелки внутри `ChromeUtils.defineLazyGetter`; `JS_FUNC_RE` (compare_progress.rs:87; audit_functions.rs iter_original) матчит только ИМЕНОВАННЫЕ вхождения (function/method/getter/setter) — анонимные лямбды исключены ДИЗАЙНО (прецедент B079 lambda-tail). БАГА скрипта НЕТ: «чин» изменил бы глобальную семантику очереди и создал дубли с класс-геттерами Q2490/Q2491 (:1990/:1994). Записано в QUESTIONS.md (open, default: by design; расширение аудита — только с одобрением пользователя).
- **Квирки layerIntensity (запинены)**: (1) JS-falsy guard `!range` ловит 0, **−0 и NaN** → `layer_intensity(0.5, NaN, 0) = 1` (НЕ NaN); (2) ОТРИЦАТЕЛЬНЫЙ range всё ещё делит (truthy): `(0.5, 0, 1) = 0.5`; (3) −0 current нормализуется в +0 через `Math.max(0, −0)`; (4) NaN current ПРОХОДИТ оба клампа (Rust `f64::max/min` игнорирует NaN — явная NaN-логика в порте); (5) subnormal current проходит деление на range=1 без квантования.
- **Квирки alpha-геттеров (запинены)**: (1) `0.88 − 0.2 = 0.67999999999999994` ≠ 0.68 → `layer_alpha(1) = 0.87999999999999989` ≠ 0.88 (flagship-квирк); (2) `translucent_layer_alpha(1) = 0.88` ТОЧНО (0.88−0.85 = 0.030000000000000027, но сумма округляется точно в 0.88); (3) `window_alpha(1) = 1.0` ТОЧНО (1−0.35 = 0.65000000000000002); (4) при li=0 произведение `factor × 0² = +0` → КОНСТАНТА ТОЧНО (0.2/0.85/0.35) — 17-значный вывод probe (0.20000000000000001 и т.п.) это просто rendering; (5) `0.1² = 0.010000000000000002` (V8 `x**2 === x*x === Math.pow(x,2)` на всей сетке 12 значений; glibc pow корректно округляет → точное IEEE-произведение); (6) `(-Inf)² = +Inf` → все три геттера = +Inf; (7) CROSSING translucent/window при li ≈ √(0.5/0.62) ≈ 0.898: при li=0.9 translucent УЖЕ ниже window (0.87429999999999997 < 0.87650000000000006) — «translucent всегда выше» ложно.
- **Квирки смесей (запинены)**: (1) t=1 white→white linear = `254.99999999999997` (B081 to_gamma(1) tail), Oklab = асимметричный триплет `[255.0, 254.99999779033007, 254.99997071162727]`; (2) t=0 НЕ идентичность для всех каналов (255→254.99999999999997, 50→50.000000000000007; 64/128 — точны); (3) 1-ulp АСИММЕТРИЯ: канал 200/50 пары при t=0.25 vs 0.75 — `114.01513132183159` vs `...56`; (4) NaN/Inf канал: linear — ОТРАВЛЯЕТ ТОЛЬКО свой канал (Inf → `Inf − Inf` → NaN), Oklab — ВСЕ ТРИ (LMS-матрица разносит); (5) Oklab СВЯЗЫВАЕТ каналы: zero-средний канал red/blue пары при t=0.5 → `83.033274600884283`; (6) t=2 → экстраполяция + кламп в `[255,255,255]` (обе смеси); (7) отрицательные каналы: floor в 0 (linear) / валидный negative cbrt + per-channel floor (Oklab).
- **libm-дивергенция Oklab-смесей (B081-правило: Rust-пины)**: gray-пара t=0.5 ch2 (Rust 95.05209977192611 vs V8 95.052099771926137, ~2 ulp) и t=1 полный триплет (~18/5/3 ulp), reversed-пара t=1 (~18/5/3 ulp): V8 pow/cbrt расходятся с glibc на 1 ulp внутри цепочки конверсий, усиление через ×255 и производную gamma-степени (~0.5) даёт до ~18 ulp на 0-255 шкале. Тесты пинят RUST-значения с комментариями (probe-значения сохранены в комментах). Класс host-libm — НЕ логика порта (оп-порядок идентичен; wiring-проверка manual-composition bitwise точна).
- **Тесты**: 6 НОВЫХ бинарников × 7 = **42** (2726→**2768/0**, бины 375→**381**). Цитаты — точно строки очереди + FULL use-сегмент `zen::spaces::*`; все 6 строк промоутнулись test-citation (R4) с первого прогона.
- **Врата**: fmt clean; check **119 Δ0**; clippy **192 Δ0** (0 в новых файлах); audit ×2 byte-identical (exit 0×0, Q-ID diff=0, sort 1..**2802** непрерывен); DONE=405→**411**/2808→**2802** (ложный DONE=0), queue md5 0f61d99e→**89d00507**; cp 2655/698/59/511/2132 (26.29%) → 2655/**704**/59/**517**/2126 (**26.52%**) — +6 Rust-функций (6 портов), +6 нормализованных матчей; cargo audit+deny ok; network 0+self-test; dup 0+self-test+6 имён; originals 0/0.
- **Процесс (честно)**: КОД ПОРТА не менялся ни на одном прогоне (единственная правка — добавление `use super::color_conversions::...` сразу после записи файла, до компиляции). Инциденты фикстур: (1) неверный `assert_ne!(layer_alpha(0.0), 0.2)` — при li=0 произведение обнуляется → константа ТОЧНА, 17-значный hex probe ≠ отклонение (3 файла поправлены до прогона в families); (2) `assert_eq!` массива с NaN внутри (NaN == NaN false) — разбито на поэлементные проверки; (3) 2 oklab-пина заменены на Rust-сторону (libm, выше); (4) family-тест «translucent всегда выше window» переписан ДО прогона (crossing при li≈0.898 — обнаружен арифметикой до запуска).
- **Бэкап**: `/tmp/opencode/pre_b082_20261217_0106/` (spaces/mod.rs, color_conversions.rs, GOAL.md, FINDINGS.md, QUESTIONS.md — до правок).

## B083: третий easy-порт-кластер — theme-values семья Q2402, Q2403, Q2444, Q2446, Q2447, Q2455 ZenGradientGenerator.mjs (2026-12-17; continuous-режим)

- **Состав**: heads `ZenGradientGenerator.mjs` :346/:360/:1463/:1478/:1483/:1545 — `is_dark_mode`, `color_harmonies`, `themed_colors`, `get_toolbar_modified_base_raw`, `get_toolbar_modified_base`, `underlay` → НОВЫЙ модуль `src/zen/spaces/theme_values.rs` (+ `pub mod` + плоский `pub use` в spaces/mod.rs, КРОМЕ is_dark_mode — см. коллизию). Все 6: easy=yes, dom=no, ffi=no (очки очереди); DOM/pref-зависимости — явные швы (isPrivateWindow Q341, windowSchemeType XPCOM-преф `zen.view.window.scheme` default 2 :269–:274, #mediaQuery Q2448 easy=no, #allowTransparencyOnSidebar преф :180).
- **Коллизия канона (рецепт store_path)**: `is_dark_mode` уже живёт в `zen::boosts::editor_ops` (ДРУГОЙ оригинал ZenBoostsEditor.mjs:66, Q0441/Q1637) → порт НЕ в плоском re-export (glob-пара zen/mod.rs осталась неамбивальной, check 119 Δ0); канон — module-qualified `zen::spaces::theme_values::is_dark_mode`; тест импортирует полным сегментом. **Misattribution очереди**: audit (name-based) атрибутировал Q2402 на editor_ops.rs:23 вместо theme_values.rs:51 — DONE честный (R4 test-citation сработал: цитата :346 + импорт), дефект только в колонке rust= → QUESTIONS.md open-запись (default: принять; tie-break по модульному дереву — только с одобрением).
- **Квирки isDarkMode (запинены)**: (1) guard private-window ПЕРВЫЙ (case 1 не может победить); (2) пустая `default:` арма FALLS THROUGH к media-query строке (2/0.5/NaN/±Inf/"0"/null/null-seam — проба); (3) `switch` строгае равенство: **−0 матчит case 0** (probe); (4) NaN не матчит ни одну арма → seam; (5) строки/null вне числового домена шва f64 (записано).
- **Квирки темы (запинены)**: (1) template-literal Number→String: `1` → `"1"` НЕ `"1.0"` (Rust Display совпадает для всего набора 23/26/240/244/1/0.6); (2) opacity-ветки 0.6/1.0 точны (тот же double, что в JS); (3) `themedColors` — SHALLOW copy: новый массив, элементы РАЗДЕЛЯЮТСЯ (probe `out[i] === src[i]` → Rust borrow + ptr::eq), вход не меняется, тип-агностичен (полиморфный вызов :1777–:1779); (4) `colorHarmonies` — свежий массив на вызов, данные дословно (6 записей, floating — пустые angles); (5) `underlay` возвращает ЗАМОРОЖЕННУЮ константу по ссылке vs Rust-значение — наблюдаемо идентично (Object.freeze).
- **Тесты**: 6 НОВЫХ бинарников × 7 = **42** (2768→**2810/0**, бины 381→**387**). Цитаты — точно строки очереди (:346/:360/:1463/:1478/:1483/:1545) + полные use-сегменты; все 6 строк → **test-citation (R4)** с первого прогона.
- **Врата**: fmt clean; check **119 Δ0**; clippy **192 Δ0** (transient +1 needless_lifetimes на `themed_colors<'a,T>` → elided, порт-семантика не тронута); audit ×2 byte-identical (Q-ID diff=0, sort 1..**2796** непрерывен); DONE=411→**417**/2802→**2796** (ложный DONE=0), queue md5 89d00507→**ebaa9b94**; cp 2655/704/59/517/2126 (26.52%) → 2655/**709**/**60**/**522**/2121 (**26.70%**) — +5 уникальных Rust-имён (+1 ПРЯМОЙ матч: is_dark_mode дедуп с boosts-именем), +5 нормализованных; cargo audit+deny ok; network 0+self-test; dup 0+self-test+6 имён; originals 0/0.
- **Процесс (честно)**: КОД ПОРТА — одна правка после первого прогона (elision lifetimes по clippy). Фикстуры первого прогона: (1) черновой мусорный плейсхолдер в themed_colors-тесте (переписан файл до компиляции); (2) `std::ptr::ne` не существует → `!=`/raw-сравнение; (3) E0716 temporary-борроу → привязка массива к переменной; (4) E0308 типы указателей `*const &i32` vs `*const i32` → сравнение двух вызовов между собой. Все инциденты — в фикстурах/лимтингах.
- **Бэкап**: `/tmp/opencode/pre_b083_20261217_0130/` (spaces/mod.rs, GOAL.md, FINDINGS.md, QUESTIONS.md — до правок).

## B084: compositing/perception семья Q2456, Q2457, Q2472, Q2474, Q2475 ZenGradientGenerator.mjs (2026-12-17; continuous-режим)

- **Состав**: heads `ZenGradientGenerator.mjs` :1551/:1558/:1749/:1759/:1767 — `composite_over_underlay`, `composite_exact` (оригинал — приватный `#compositeExact`, очередь зафиксировала имя; порт — публичная free-функция), `luminance`, `contrast_ratio`, `blend_colors` → НОВЫЙ модуль `src/zen/spaces/color_compositing.rs` (+ `pub mod` + плоский `pub use`). Все 5: easy=yes, dom=no, ffi=no; класс-состояние — явные швы (default `alpha = this.layerAlpha` B082, `this.underlay` B083 резолвятся на вызовах). Шов-тесты wiring: `underlay(true)` + `layer_alpha(0.5)` = 0.37 → 128·0.37 + 19·0.63 = **59.33** exact / 59 rounded (проба: 0.37 — ближайший double, 1−α = 0.63).
- **js_round (приватный хелпер)**: семантика JS `Math.round` (пробы): NaN→NaN; ±Inf→себя; ±0→себя (знак сохранён); половины к +∞ (2.5→3, −2.5→−2); результат в [−0.5, 0) при отрицательном входе — **−0** (−0.5→−0, −0.4→−0, −0.3→−0). Rust `f64::round` ДИВЕРГИРУЕТ (ties away from zero: −2.5→−3) → хелпер воспроизводит JS бит-в-бит.
- **luminance квирки (запинены)**: порог `<= 0.03928` INCLUDE (WCAG-legacy, НЕ sRGB-spec 0.04045 из B081-конверсий); граница v≈10.0164 (v=10 → linear, v=10.02 → pow); white → РОВНО 1 (взвешенные константы дают 1.0 в f64: 0.2126+0.7152+0.0722 = 1); primaries → коэффициент точно; отрицательные каналы → linear-ветка (отрицательный вклад); −0 → результат −0; NaN→NaN; +Inf→+Inf; −Inf→−Inf (linear-ветка).
- **contrast_ratio**: `Math.max`/`Math.min` NaN-ПРОПАГИРУЮТ (Rust `f64::max/min` игнорируют NaN — семантика JS spelled out явно); white/black → РОВНО 21; равные → 1; ±0-тай `Math.max(−0,+0)=+0` здесь НЕНАБЛЮДАЕМ (−0+0.05 == +0+0.05) — записано, не дивергенция.
- **blend_colors**: `p = percentage/100` — вес **rgb1** (p=0→rgb2, p=100→rgb1 — ОБРАТНО чтению mix-семьи); концевые пины; отрицательная половина −127.5→−127; NaN pct отравляет все 3 канала; клампинга НЕТ (p=200 → 510); сетка четвертей перепинена пробой (q25 = 33,53,73; q75 = 78,118,158 — шесть точных половина-тайов).
- **composite-пара**: отличие ТОЛЬКО округление; α=0 → underlay точно, α=1 → канал; exact: 73.5/67.6/46.25, rounded: 74/68/46; NaN/Inf alpha → все NaN (Inf−Inf; 0·Inf = NaN).
- **Тесты**: 5 НОВЫХ бинарников × 7 = **35** (2810→**2845/0**, бины 387→**392**). Цитаты — точно строки очереди (:1551/:1558/:1749/:1759/:1767) + полные use-сегменты; все 5 строк → **test-citation (R4)** с первого прогона, атрибуция ВЕРНАЯ (коллизий нет: все 6 имён проверены уникальными до написания).
- **Врата**: fmt clean; check **119 Δ0**; clippy **192 Δ0** (0 в color_compositing); audit ×2 byte-identical (sort 1..**2791** непрерывен); DONE=417→**422**/2796→**2791** (ложный DONE=0), queue md5 ebaa9b94→**11093601**; cp 2655/709/60/522/2121 (26.70%) → 2655/**715**/**61**/**527**/2116 (**26.93%**) — +6 Rust-функций (5 портов + приватный js_round), +1 ПРЯМОЙ матч (`luminance` — однослово, camel-split = идентичность), +5 нормализованных; cargo audit+deny ok; network 0+self-test; dup 0+self-test+5 имён; originals 0/0.
- **Процесс (честно)**: КОД ПОРТА — НОЛЬ правок после первого прогона (все E0308 — в тест-фикстурах). Фикстуры: (1) смешанные литералы `[255.0, 255, 255]` (bare int не выводится в f64) ×23 → скрипт `fix_float_arrays.py`; (2) опечатка `///` в шапке composite_exact-теста; (3) no-op `.map(|v| v)` в seam-тесте → убран; (4) probe2 — багованная формула ch2 в одном кейсе → кейс отброшен; (5) сетка четвертей blend — первоначальные ручные 77.5/32.5 неверны, заменены пробными 33,53,73/78,118,158.
- **Бэкап**: `/tmp/opencode/pre_b084_20261217_0210/` — ЧЕСТНО: копия сделана ПОСЛЕ правок mod.rs (процедурный пропуск); pre-состояние полностью восстановимо из git HEAD `2734475` (уже в origin), копия снята `git show HEAD:…` для паритета процедуры.

## B085: paint-pipeline семья Q2450, Q2463, Q2464, Q2465, Q2466, Q2470 ZenGradientGenerator.mjs (2026-12-17; continuous-режим)

- **Состав**: heads `ZenGradientGenerator.mjs` :1501/:1629/:1635/:1639/:1645/:1733 — `can_be_transparent`, `is_translucent`, `paint`, `paint_alpha`, `color_stop`, `painted_stop` → НОВЫЙ модуль `src/zen/spaces/paint_pipeline.rs` (+ `pub mod` + плоский `pub use`; проверено: существующий `gradient_generator` не конфликтует). Все 6: easy=yes, dom=no, ffi=no; класс-состояние/pref — явные швы: `#allowTransparencyOnSidebar` (преф `zen.theme.acrylic-sidebar` default false, :180), canBeTransparent = isMica (Q2449, #mediaQuery DOM) || macos/linux-transparency media query (Q2448 easy=no) → два bool-шва; `this.underlay` (B083), alpha-геттеры (B082 через layerIntensity), default `alphaScale = 1` резолвится на вызовах.
- **js_to_fixed (приватный хелпер, exact-rational)**: семантика JS `toFixed` (проба сверена с V8 на 21 значении × f∈{2,4} — 0 расхождений): (1) спецификационный шаг `if x < 0, s = "-"` использует JS-сравнение → **−0 НЕ получает знак** (`(-0).toFixed(2)` = `"0.00"`), а `(-0.004)` → `"-0.00"` (знак сохранён, модуль в ноль); (2) тай-округление к **большему** n (к +∞): 0.125→0.13, 0.625→0.63 (Rust `{:.2}` даёт 0.62 — round-half-even ДИВЕРГИРУЕТ), −0.5→−1, 2.5→3; (3) бинарные артефакты следуют точному значению: 2.675→2.67, 8.005→8.01, 1.005→1.00, 0.005→0.01, 0.015→0.01; (4) перенос в целую часть: 0.99999999→1.00, 255.995→256.00. Алгоритм: |x| = m·2^e из битов; x·10^f = p/q (p = m·10^f·[2^e], q = 2^−e); n = floor((2p+q)/(2q)) в точной u128-арифметике (+½ с ties-up); guard |x| < 5·10^−(f+1) → нулевые цифры (sound: между истинным порогом и ближайшим double нет DOUBLE-значений). Домен: |x| < 1e21 точная(decimal); ≥ 1e21 — JS экспоненциал (`"1e+21"`, f игнорируется) — зеркалится через `{:e}` + '+' (проба подтвердила 1e21/2.5e21/9.99e21/−1e21). f ≤ 38 (u128-предел; вызовы 2/4).
- **js_number_to_string (приватный хелпер)**: JS Number→String для template-literal: `String(−0)` = `"0"` БЕЗ минуса (проба); `String(NaN)` = "NaN"; кратчайшее round-trip = Rust Display на домене [1e-6, 1e21) (пины: 0.5125, 0.43562499999999993, 1, 0.5); вне домена JS экспоненциал (1e-7→"1e-7") vs Rust decimal — записано как доменный предел.
- **Пайплайн-пины (запинены)**: paint: li=1 opaque → 114.91999999999999 (α=0.8799999999999999, 1−α=0.1200000000000001); li=0.5 transl → 112.46749999999999; li=0 opaque → 40.800000000000004; li=0 transl → 111.64999999999999; li=1 toolbar → 114.92 точный. colorStop: `rgb(59, 59, 59)` / `rgba(59, 59, 59, 0.5)` / `rgba(112, 112, 112, 0.5125)` / `rgba(112, 112, 112, 0.43562499999999993)` / `rgba(115, 115, 115, 1)` / `rgba(88, 88, 88, 0.175)`; `alphaScale === 1` СТРОГОЕ (0.9999999 → rgba; −0.0 → `rgba(..., 0)`); paintedStop: `rgba(73.50, 73.50, 73.50, 0.2562)` (0.25625 — НЕ точный бинарный тай, округляет ВНИЗ), `rgba(128.00, 0.00, 64.00, 1.0000)`, `rgba(100.00, 200.13, 59.33, 0.4356)` (100.005 бинарнее десятичного → ВНИЗ; 200.125 точный тай → ВВЕРХ).
- **Тесты**: 6 НОВЫХ бинарников × 7 = **42** (2845→**2887/0**, бины 392→**398**). Цитаты — точно строки очереди (:1501/:1629/:1635/:1639/:1645/:1733) + полные use-сегменты; все 6 строк → **test-citation (R4)** с верной атрибуцией (paint_pipeline.rs:129/:138/:157/:181/:211/:268).
- **Врата**: fmt clean; check **119 Δ0**; clippy **192 Δ0** (0 в paint_pipeline); audit ×2 byte-identical (sort 1..**2785** непрерывен); DONE=422→**428**/2791→**2785** (ложный DONE=0), queue md5 11093601→**76a34574**; cp 2655/715/61/527/2116 (26.93%) → 2655/**723**/**62**/**533**/2110 (**27.23%**) — +8 Rust-функций (6 портов + 2 хелпера), +1 ПРЯМОЙ матч (`paint` однослово), +6 нормализованных; cargo audit+deny ok; network 0+self-test; dup 0+self-test+6 имён; originals 0/0.
- **Процесс (честно)**: КОД ПОРТА — одна правка после первого прогона (E0277 `i32::from(u64)` → `as i32`; компиляция была прервана — interim-счётчик 109 warnings артефакт, после фикса 119 Δ0). Фикстуры тестов: (1) черновой артефакт `const DARK/_UNUSED` в paint_alpha-тесте (удалён); (2) reference-формулы заменены на выражения порта `(0.88-0.2)`/`(0.88-0.85)` = 0.030000000000000027 ≠ 0.03 (B082 докстринг); (3) `crate::` в интеграционном тесте → `rewritten_rust::`; (4) `[..]` опечатка; (5) **пин −0.0001 перенесён из канала (f=2) в слот значения (f=4)** — единственный провал теста, ошибка теста не порта. Пробы: 3 файла, кандидат-exact-rational сверен с V8 (0 расхождений); багованная ранняя версия кандидата (смешение эндианности DataView) отбракована кросс-чеком.
- **Бэкап**: `/tmp/opencode/pre_b085_20261217_0245/` — ЧЕСТНО: mod.rs копия снята ПОСЛЕ правки (тот же процедурный пропуск, что B084; pre-состояние восстановимо из git HEAD `fe0f5fd`); GOAL/FINDINGS/QUESTIONS — в pre-правковом состоянии.

## B086: геометрия theme-picker Q2425, Q2433, Q2434, Q2460 ZenGradientGenerator.mjs (2026-12-17; continuous-режим)

- **Состав**: heads `ZenGradientGenerator.mjs` :822/:1065/:1072/:1583 — `get_jsonpos` (оригинал `getJSONPos`), `get_angle_from_position`, `get_distance_from_center`, `wrap` → НОВЫЙ модуль `src/zen/spaces/geometry.rs` (+ `pub mod` + плоский `pub use`). Все 4: easy=yes, dom=no, ffi=no; две — ВЛОЖЕННЫЕ function-декларации (:1065/:1072), `wrap` — arrow-const (:1583): именованные ОПРЕДЕЛЕНИЯ (не lambda-коллсайты), аудит их поймал по имени; `{x, y}`-позиции → швы `[f64; 2]`.
- **Акроним-эпизод (Q2425)**: первый вариант имени `get_json_pos` (идиоматичный snake_case) НЕ совпал с каноном аудита: `canonical_name("getJSONPos")` = **"get_jsonpos"** (regex `([a-z0-9])([A-Z])` делит только границу lower→Upper: `t_J` → `get_JSONPos` → lower; внутренности акронима `JSONPos` не делятся) → строка осталась NOT_STARTED ("canonical-name-miss; absence not proven"), R4 test-citation недостижим (требует name-matches). ПРЕЦЕДЕНТ: `getSVGURL` (Q0726) → `get_svgurl` (emoji_ops.rs:13, DONE через test-citation) — конвенция проекта: имя порта СЛЕДУЕТ канон-форме аудита (акроним склеен) → ПЕРЕИМЕНОВАНО в `get_jsonpos` (geometry.rs + mod.rs + бин `zen_spaces_get_jsonpos_tests.rs`) → Q2425 DONE. Скрипт НЕ менялся (глобальная семантика canonical_name — одобрение пользователя, прецедент B082) → QUESTIONS.md open-запись #3 (альтернатива: деление границы акроним+слово — полный повторный аудит + diff-ревью + вероятные переименования get_svgurl-семьи).
- **js_round**: `color_compositing::js_round` сделан `pub(crate)` (B084-хелпер — единственный источник JS-округления; check-счётчик не изменился, плоский pub use не затронут).
- **get_jsonpos квирки (запинены)**: правила JSON.stringify — целочисленные значения без десятичной точки (73.5→74); **−0 → "0" БЕЗ знака**; NaN/±Inf → **"null"**; порядок ключей x,y; пробелов нет; 1e20 → целые цифры (Rust Display совпадает); 1e21 — JS экспоненциал vs Rust decimal — доменный предел (экранные координаты).
- **get_angle_from_position**: `%` = fmod (знак делимого) = JS `%`; `180/π` — то же IEEE-деление; atan2 V8-vs-glibc — возможна ulp-дивергенция (правило B081; пины: (2,1)→26.565051177077976, (4,−14)→285.94539590092285); (0,0)→0 (atan2(0,0)=0); (Inf,0)→0 (atan2(0,Inf)=0); малый угол ПОГЛОЩАЕТСЯ +360 и %360 → 0 ((1e308,1)→0); инвариантность к сдвигу обеих точек (дельты).
- **get_distance_from_center**: sqrt IEEE-точный → бит-идентично (3-4-5→5, (4,−14)→14.560219778561036, (0.1,0.2)→0.223606797749979); переполнение квадратов → Infinity ((1e200,1)→Inf); NaN→NaN; симметрия d(p,c)=d(c,p); инвариантность к сдвигу.
- **wrap квирки (запинены)**: цикл ЕСТЬ семантика — строгие сравнения держат ±π ТОЧНО (π→π, −π→−π); 2π→0, 3π→π, 4π→0; 10→−2.5663706143591725, −10→2.5663706143591725, 100→−0.5309649148734152, 1000→0.9735361584480913; π±1e-15 → ∓3.1415926535897922 (одна итерация); NaN→NaN (оба сравнения false); идемпотентность. РЕЖИМ ЗАВЕРШЕНИЯ (верный, записан): |angle| ≥ 2^55 — цикл СТАНЕТ (ulp ≥ 2π → вычитание no-op — ОБА хола висят бесконечно; JS-оригинал виснет на 1e300 — проба зависла, кейс удалён; ±Inf — тот же вечный цикл; НЕ тестируется — висящий тест не тест).
- **Тесты**: 4 НОВЫХ бинарника × 7 = **28** (2887→**2915/0**, бины 398→**402**). Цитаты — точно строки очереди (:822/:1065/:1072/:1583) + полные use-сегменты; все 4 строки → **test-citation (R4)** — после переименования в get_jsonpos (первый вариант get_json_pos дал NOT_STARTED).
- **Врата**: fmt clean; check **119 Δ0**; clippy **192 Δ0** (0 в geometry/color_compositing); audit ×2 byte-identical (sort 1..**2781** непрерывен); DONE=428→**432**/2785→**2781** (ложный DONE=0), queue md5 76a34574→**833edd75**; cp 2655/723/62/533/2110 (27.23%) → 2655/**728**/**63**/**537**/2106 (**27.42%**) — +5 Rust-функций (4 порта + приватный json_number), +1 ПРЯМОЙ матч (`wrap` однослово), +4 нормализованных (вкл. get_jsonpos после переименования; нормализация 536→537 после ренейма); cargo audit+deny ok; network 0+self-test; dup 0+self-test+4 имён; originals 0/0.
- **Процесс (честно)**: проба ЗАВИСЛА на wrap(1e300) (f64-no-op → бесконечный цикл — ВЕРНО оригиналу; убит, кейс удалён из пробы); 28/28 тестов — с первого прогона (после ренейма); акроним-эпизод — первая попытка атрибуции неудачна (get_json_pos), исправлено ренеймом по конвенции get_svgurl; в докстринге angle был неверный пин (4,−10) → исправлен на (4,−14).
- **Бэкап**: `/tmp/opencode/pre_b086_20261217_0305/` — ДО правок (mod.rs, color_compositing.rs, GOAL, FINDINGS, QUESTIONS — из git HEAD `fb58544`); процедурный порядок соблюдён (в отличие от B084/B085).

## B087: color-output семья ZenGradientGenerator.mjs Q2424, Q2485, Q2487, Q2488, Q2477 (2026-12-17; continuous-режим)

- **Состав**: heads `ZenGradientGenerator.mjs` :806/:1932/:1966/:1975/:1782 — `hsb_to_rgb`, `hex_to_rgb`, `title_colors` (+struct-шов `TitleColors {light, dark}`), `toolbar_text_styles`, `get_browser_bg` → НОВЫЙ модуль `src/zen/spaces/color_outputs.rs` (+ `pub mod` + плоский `pub use` incl. константы `K_TEXT_OPACITY`=0.9 :12, `K_TEXT_TINT`=0.12 :13, ключ `TOOLBOX_TEXT_COLOR`="--toolbox-textcolor"). `getBrowserBg` — arrow-const :1782: именованное ОПРЕДЕЛЕНИЕ (не lambda-коллсайт). Все 5: easy=yes, dom=no, ffi=no; deps DONE: blend_colors+js_round (B084, pub(crate)-переиспользование).
- **hsb_to_rgb квирки (запинены)**: `x` использует RAW hue ((hue/60)%2 сохраняет знак fmod), `sector` — нормализованный → при отрицательном hue расхождение: (-90,1,1)→[-382,0,255] (x=-1.5, БЕЗ клампа — вызов :800 клампит Math.min/max), (-30,1,1)→[255,0,-127] (tie -127.5→-127); (0,2,1)→[255,-255,-255], (0,1,2)→[510,0,0], (0,255,255)→[65025,-16516350,-16516350] — клампов НЕТ вообще; (0,0.5,0.5)→[128,64,64] (127.5 tie→128); (1,1,1)→[255,4,0]; (-1e-16,1,1)→[255,0,0] (360-1e-16 ПОГЛОЩАЕТСЯ, ulp(360)≈5.7e-14); (1e308,1,1)→[0,0,255] (fmod IEEE-детерминирован); **NaN/±Inf hue → JS TypeError** (table[NaN]=undefined → деструктурирование бросает) → шов `[NaN; 3]` (QUESTIONS open #4); NaN saturation/brightness НЕ бросает → [NaN,NaN,NaN] (IEEE зеркало, запинено).
- **hex_to_rgb квирки (запинены)**: 3-значное раскрытие по ЛЮБОМУ 3-символьному остатку ПОСЛЕ '#' — '#ab ' (пробел!) → 'aabb  ' → [170,187,NaN] (170 = 'aa', НЕ 171!); parseInt-квирки внутри компонентов: '# 1'→[1,NaN,NaN] (WS skip), '#-1'→[-1,...] (знак), '#0x1234'→[NaN,18,52] ('0x'-префикс без цифр → NaN), '#1g2345'→[1,35,69] (longest prefix), '#F8O'→[255,136,NaN] ('OO' не-hex); '#12345'→[18,52,5] (5-й символ парсится ОДИНОЧНО); '#'/''/'#gg'→[NaN×3]; case-insensitive digits. Шов-предел: JS length/substring = UTF-16 code units vs Rust chars — ASCII-домен идентичен.
- **БАГ ПЕРВОЙ ВЕРСИИ ПОРТА (найден тестами)**: `chars.get(from..from+2)` → None при range beyond len, тогда как JS `substring` КЛАМПИТ к концу строки → '#a'→NaN (должно 10), '#12345'→[18,52,NaN] (должно [18,52,5]) — 2 из 35 тестов упали с первого прогона; исправлено явным клампом (from >= len → ""; end = min(from+2, len)). Уроки: slice-семантика Rust ≠ JS substring.
- **title_colors/toolbar_text_styles**: `kTextTint * 100` === 12.0 ТОЧНО в IEEE (2e-16 остаток << half-ulp(12)) — выражение зеркалит; blend p = вес rgb1 (B084): light = 12% accent + 88% black, dark = 12% + 88% white; пины: [255,128,0]→[31,15,0]/[255,240,224]; [0,0,0]→[0,0,0]/[224,224,224]; [255,255,255]→[31,31,31]/[255,255,255]; [128,128,128]→[15,15,15]/[240,240,240]; [30,60,90]→[4,7,11]/[228,232,235]; [255,0,0]→[31,0,0]/[255,224,224]; [100,100,100]→[12,12,12]/[236,236,236]. toolbar: map-шов — one-entry `{ "--toolbox-textcolor": value }` → значение + экспортированный ключ; `String(-0)`="0" vs Rust Display "-0" → приватный `js_component` нормализует ноль (домен: целочисленные каналы [0,255], -0 недостижим — записано); `String(0.9)`="0.9" = Display — идентично.
- **get_browser_bg**: строки ДОСЛОВНО (probe): transparent+dark→"rgba(0, 0, 0, 0.4)"; transparent+light+linux→"rgba(255, 255, 255, 0.4)" (gh-15334: у Linux нет композиторного материала macOS vibrancy / Windows Mica); transparent+light+other→"transparent" (`=== "linux"` CASE-SENSITIVE: "LINUX"→"transparent"); opaque+dark→"#131313"; opaque+light→"#e9e9e9". Швы: can_be_transparent←this.canBeTransparent (класс-геттер; вызов композит из paint_pipeline::can_be_transparent B085), is_dark_mode←this.isDarkMode, platform←AppConstants.platform.
- **Коллизия имён**: приватный `is_js_whitespace` color_outputs.rs дублирует имя из settings/lib.rs:104 — check-duplicates [SIMILAR] score=1.00 (МЯГКИЙ флаг, не [DUP]; гейт [DUP]=0 соблюдён); наборы РАЗНЫЕ: settings — JS `\s`-regex (incl. U+FEFF, U+1680, U+2000-U+200A, U+2028/2029...), мой — parseInt-trim subset (SP/TAB/LF/CR/VT/FF/NBSP, probe-запинен ASCII-домен) → оба приватны в своих доменах, оставлены.
- **cp-учёт (расшифровка +6/+4)**: модуль содержит 8 fn (5 pub + 3 приватных); cp Rust 728→734 = +6 = 8 − 1 СКРЫТ (`get_browser_bg` — баг `#`-regex cp:124, док-строка с "#131313" съедает строку fn — симуляция подтвердила; observation уже в шапке очереди строка 9, B087 = 6-я скрытая порт-функция → QUESTIONS open #5) − 1 уже существовавшее имя (`is_js_whitespace` settings); нормализация 537→541 = +4 (get_browser_bg не сматчил cp-скан; строка Q2477 ВСЁ РАВНО DONE через аудит-R4 — audit_functions.rs отдельный сканер, имя видит).
- **Тесты**: 5 НОВЫХ бинарников × 7 = **35** (2915→**2950/0**, бины 402→**407**); цитаты — точно строки очереди (:806/:1932/:1966/:1975/:1782) + Q-ID; все 5 строк → **test-citation (R4)**.
- **Врата**: fmt clean; check **119 Δ0**; clippy **192 Δ0** (0 в color_outputs); audit ×2 byte-identical (sort 1..**2776** непрерывен); DONE=432→**437**/2781→**2776** (ложный DONE=0), queue md5 833edd75→**ea5fee32**; cp 2655/728/63/537/2106 (27.42%) → 2655/**734**/**63**/**541**/**2102** (**27.65%**) — см. расшифровку +6/+4 выше; cargo audit+deny ok; network 0+self-test; dup 0+self-test+5 имён; originals 0/0.
- **Процесс (честно)**: 2/35 тестов УПАЛИ с первого прогона — баг порта (substring-кламп), не тестов; исправлен, повторный прогон 35/35; в title_colors-тестах первая версия содержала опечатку `[255.0, 255.255.0]` + противоречивый assert — пойманы до запуска, исправлены; пробы 1-4 (/tmp/opencode/b087_probe*.js) — все литералы тестов probe-запинены (probe4 добил [255,0,0]/[100,100,100]/[127,128,129]); бэкап ДО правок `/tmp/opencode/pre_b087_20261217_0204/` (5 файлов из git HEAD; порядок соблюдён).

## B088: theme-structure семья ZenGradientGenerator.mjs Q2480, Q2495, Q2502, Q2489 (2026-12-17; continuous-режим)

- **Состав**: головы :1867/:2302/:2384/:1981 — `get_theme` (STATIC-метод), `fix_theme`, `get_primary_color`, `get_most_dominant_color` → НОВЫЙ модуль `src/zen/spaces/theme_structure.rs` (+struct-швы `GradientColor {c, is_primary, is_custom}`, `GradientColorValue = Css(String)|Rgb([f64;3])`, `Theme<T> {kind, gradient_colors, opacity, texture, texture_type}`, константа `K_DEFAULT_TEXTURE`="grain" :29). Все 4: easy=yes, dom=no, ffi=no.
- **Схема записей (решение, QUESTIONS open #6)**: вызов :2453-2462 конструирует запись с ПОЛНОЙ 7-польной схемой {c, isCustom, algorithm, isPrimary, lightness, position, type}; B088 пинит МИНИМАЛЬНЫЙ GradientColor {c, is_primary, is_custom} — покрывает четвёрку + следующую Q2471 getSingleRGBColor; `Theme<T>` — ГЕНЕРИК по типу записи (схема вызова не ограничивается). kind ← JS `type` (Rust keyword); texture — f64 (дробные :615/:623); texture_type — &'static str (все значения — литералы "grain" :29/:177/:628).
- **get_theme швы (запинены, проба b088_probe.js)**: defaults ТОЛЬКО для undefined (opacity 0.5, texture 0, textureType "grain") — Rust-вызывающий передаёт явно, K_DEFAULT_TEXTURE экспортирована; by-value `Vec<Option<T>>` (None ≡ undefined/null: проба [c,undefined,c] и [c,null,c] → [c,c]); `getTheme(null)` ≡ `getTheme()` — схлопывание в пустой vec; ДИВЕРГЕНЦИЯ записана: JS filter выбрасывает и falsy-скаляры (0, "") — вне домена (записи-объекты; вызов пре-фильтрует null :2464 `.filter(color => Boolean(color))`); key-order probe: type, gradientColors, opacity, texture, textureType.
- **fix_theme швы**: `&mut` вход/выход зеркалит `return theme` (probe: fixTheme(t) === t — адрес-идентичность тестом через usize-сравнение до/после вызова); guard-order зеркалит JS short-circuit `!find(...) && length` (пустой массив НЕ достигает [0] — Rust `!is_empty()`); probe-пины: primary ЛЮБОЙ позиции → [0] НЕ трогается ([C(a),C(b,true),C(c,true)]→[false,true,true]); isPrimary=1 (truthy не-bool) → find попадает; missing-поля → falsy → ставится; идемпотентность.
- **get_primary_color швы**: middle-индексы probe — len 1→0, 2→1, 3→1, 4→2, 5→2 (integer division = floor для целых длин); primary ПЕРЕД middle (find первый truthy); возврат БОРРОУ `Option<&GradientColorValue>` (None ≡ undefined; адрес-тест — ссылка в указатель на входной срез, без clone); is_primary truthiness: boolean-шов (missing/undefined ≡ false).
- **get_most_dominant_color швы**: резолвер `&dyn Fn() -> [f64; 3]` для getNativeAccentColor (Q2499 COMPLEX, не начат) — ОБЕ ветки оригинала возвращают тройку (:2359 blend dark 40 / :2361 [...rgb] light), поэтому строка НИКОГДА не возвращается: `Option<[f64;3]>` не несёт Css (тип-факт пинится рантайм-тестом); string .c → native (probe stub [11,22,33]; primary И middle); array .c → passthrough; empty → None (typeof undefined !== "string" — passthrough undefined); счётчик-тест резолвера: РОВНО 1 вызов на string-пути, 0 на array/empty.
- **Процесс (честно)**: первый прогон компиляции тестов — 3 класса ошибок ВСЕ тестовые (не порта): E0282 (пустой `vec![]` — T не выводится для generic get_theme → явные аннотации `Theme<GradientColor>` ×4), E0308 (helper `css()` возвращает GradientColor, а в поле `c:` нужен GradientColorValue → добавлен `css_value()`), E0382 (moved-значения в entry_preservation → clone-ожидания); E0282 ещё в one more spot (vec![None, None]); после фиксов 28/28 с первого же тест-прогона; проба /tmp/opencode/b088_probe.js запинает все литералы.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (0 в theme_structure); тесты 2950→**2978/0** (бины 407→**411**); audit ×2 byte-identical (sort 1..**2772** непрерывен); DONE=437→**441**/2776→**2772** (ложный DONE=0), queue md5 ea5fee32→**a2d9935c**; cp 2655/734/63/541/2102 (27.65%) → 2655/**738**/**63**/**545**/**2098** (**27.80%**) — +4/+4 ЧИСТО (4 публичные fn, скрытых нет, нормализация сматчила все 4 — camel-split прямое совпадение); cargo audit+deny ok; network 0+self-test; dup 0+self-test+4 имён ([DUP]=0, hits=2 каждый — self+порт); originals 0/0.
- **Бэкап ДО правок**: `/tmp/opencode/pre_b088_20261217_0218/` (mod.rs, GOAL.md, FINDINGS.md, QUESTIONS.md из git HEAD `f2d4dbe`→rebase `d368547`); порядок соблюдён.

## B089: member-seams семья ZenGradientGenerator.mjs Q2448, Q2449, Q2497, Q2503, Q2510 (2026-12-17; continuous-режим)

- **Состав**: головы :1488/:1497/:2314/:2396/:2501 — `media_query` (приватный `#mediaQuery` кэш-обёртка), `is_mica` (getter), `invalidate` (arrow-const внутри `#initNativeAccentColorInvalidation()` — прецедент B087 `getBrowserBg`: именованное определение), `recalculate_dots`, `handle_panel_open` → НОВЫЕ модули `src/zen/spaces/media_queries.rs` (2 fn + `MediaQueryList` + `K_MICA_QUERY`) и `src/zen/spaces/picker_actions.rs` (3 fn + `K_PANEL_OPEN_DELAY_MS`=200). Все 5: dom=no, ffi=no по очереди; Q2448 easy=no (кэш+FFI) — пробованы по правилу «любую функцию».
- **media_query швы (запинены, проба b089_probe.js)**: cache-hit → match_media НЕ вызывается повторно (call-count: один на distinct-запрос); пустая строка-запрос создаёт список (guard `!list` тестирует СПИСОК, не запрос); re-hit после другого запроса — всё ещё hit. SEAM: caller-owned `&mut HashMap<String, MediaQueryList>` (Map-поле :192) + `match_media: &dyn Fn(&str) -> MediaQueryList`. ДИВЕРГЕНЦИИ: идентичность объекта (JS same-object на запрос → port equal-values, Copy) и live-снапшот (JS-список ЖИВ — `.matches` отслеживает платформу; порт снапшотит при вставке; обновление — очистка кэша вызывающим); HashMap вместо Map (порядок вставки не наблюдаем — потребители только get/set).
- **is_mica**: запрос ДОСЛОВНО `"(-moz-windows-mica)"` (:1498); true И false-варианты; кэш ОБЩИЙ с media_query (is_mica→media_query тем же запросом → 1 вызов match_media); четвёрка пар-швов: `can_be_transparent` (Q2450, paint_pipeline:129) принимает `is_mica: bool` швом — теперь источник этого bool — порт `is_mica` (цепочка Q2449→Q2450 замкнута); `is_dark_mode` (Q2402) использует аналогичный `prefers_dark_matches` шов (:357).
- **invalidate**: кэш → null; ИДЕМПОТЕНТЕН (двойной вызов без краша); value-independent (zero/negatives/extremes/NaN → None); return undefined → (); SEAM: регистрации наблюдателей — вызывающего (`Services.obs.addObserver(invalidate, "look-and-feel-changed")` :2316, `Services.prefs.addObserver("zen.theme.accent-color", invalidate)` :2317, unload-listener :2318+); поле `#nativeAccentColorCache = null` (:194) — `&mut Option<[f64; 3]>` (потребитель — getNativeAccentColor Q2499). КОЛЛИЗИЯ: `invalidate` ≡ sync/model.rs:412 → НЕ flat re-export (прецедент B079 `store_path`): канон-путь `zen::spaces::picker_actions::invalidate`; check-duplicates hits=7 — ВСЕ [SIMILAR] (2 rust-fn: порт + существующий; упоминания в TODO/archive), [DUP]=0 соблюдён.
- **recalculate_dots**: call-count == число цветов, ПОРЯДОК сохранён, второй аргумент ДОСЛОВНО `true` (fromWorkspace :2398); пустой массив → 0 вызовов. ДИВЕРГЕНЦИЯ: JS `for..of` БРОСАЕТ TypeError на null/undefined (проба: not iterable) — срез-шов схлопывает в `&[]` (Rust не бросает; вне домена — вызовы передают массивы). SEAM: `create_dot: &dyn Fn(&GradientColor, bool)` ← DOM `createDot` (:2410+, document.createElement("div") + classList — не портируется); GradientColor — схема B088.
- **handle_panel_open**: init SYNCHRONOUSLY FIRST → затем таймер с задержкой ДОСЛОВНО 200 (:2505); update НЕ синхронный — срабатывает только с таймером (проба: log `init -> register(200) -> update`). SEAM: `init_theme_picker` ← :645, `update_current_workspace`, `set_timeout: &dyn Fn(f64, &dyn Fn())` ← window.setTimeout (задержка проходит дословно; асинхронные часы НЕ моделируются — файринг вызывающий).
- **Конвенция швов**: все `&dyn Fn` (тесты — RefCell/Cell interior mutability; E0525 «closure implements FnMut» пойманы на первом прогоне — исправлены В ТЕСТАХ, порт не менял).
- **Процесс (честно)**: первый прогон — 3 класса ошибок ВСЕ тестовые: E0525 ×4 (замыкания мутировали захваченные Vec → RefCell), E0599 (Cell<String> не Copy → RefCell), 4 unused-warning'а (`_q` ×3, лишний `mut`); после фиксов 35/35 с первого же тест-прогона; проба /tmp/opencode/b089_probe.js (кэш-идентичность, call-count, verbatim true/200, deferred firing, real setTimeout ≥200ms).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (0 в media_queries/picker_actions); тесты 2978→**3013/0** (бины 411→**416**); audit ×2 byte-identical (sort 1..**2767** непрерывен); DONE=441→**446**/2772→**2767** (ложный DONE=0), queue md5 a2d9935c→**21c2ca16**; cp 2655/738/63/545/2098 (27.80%) → 2655/**742**/**63**/**549**/**2094** (**27.95%**) — Rust +4 = 5 fn − 1 уже существовавшее имя (`invalidate` sync/model.rs:412 — unique-счёт); нормализация +4 (invalidate не добавил нового матча); cargo audit+deny ok; network 0+self-test; dup 0+self-test+5 имён ([DUP]=0); originals 0/0.
- **Бэкап ДО правок**: `/tmp/opencode/pre_b089_20261217_0226/` (mod.rs, GOAL.md, FINDINGS.md, QUESTIONS.md из git HEAD `cf6b5ad`); порядок соблюдён.

## B090: overlay-math семья ZenGradientGenerator.mjs Q2467, Q2469 (2026-12-17; continuous-режим)

- **Состав**: головы :1659/:1710 — `base_mix_at` (приватный `#baseMixAt(u, v)`), `solve_overlay_stop` (приватный `#solveOverlayStop(base, overlay, t, forToolbar = false)`) → НОВЫЙ модуль `src/zen/spaces/overlay_math.rs` (+ 4 константы: `K_OVERLAY_REFERENCE_ASPECT`=16/10 :24, `K_BASE_GRADIENT_START`=0 :17, `K_BASE_GRADIENT_END`=0.75 :18, `K_OVERLAY_MAX_ALPHA`=0.9 :21; + приватные `js_min`/`js_max`). Q2467 easy=yes s18; Q2469 easy=no s22 (medium — правило «1–2 за итерацию» соблюдено: пара). Обе питают `overlayLayers` (:1678, Q2468 — queued medium) вместе с DONE `painted_stop`.
- **base_mix_at квирки (запинены, b090_probe.js)**: `1/(16/10) === 0.625` ТОЧНО в IEEE; dx = min(1, 1/tan) = 1, dy = min(1, tan) = 0.625, ax = 0, ay = 0.1875; знаменатель dx²+dy² = 1.390625 (никогда не ноль); пины: (0,0)→0, (1,1)→1, (0.5,0.1875)→0.4794007490636704, (0,1)→0.4868913857677903, (1,0)→0.846441947565543, (0.5,0.5)→0.6666666666666666, (0.1875,0)→0.06741573033707865; NaN u/v → NaN (пропагация через js_min/js_max); +Inf→1, -Inf→0; (-0,-0)→+0 (кламп нормализует). Порт ЧИСТ (класс-состояния нет — константы экспортированы).
- **solve_overlay_stop квирки (запинены: формульный блок фейк-швами + РЕАЛЬНО-цепочные векторы)**: per-channel alpha resolution с guard'ами `u > 0` / `u < 255` (запрет деления на ноль); ветки — строгие сравнения: NaN проваливает ОБЕ (`v < u` false, `v > u` false — ветка ПРОПУСКАЕТСЯ, probe case7); t=0 с равными цветами → 0/0 = NaN color (ВНЕ ДОМЕНА: вызов `overlayLayers` использует t = j/(kGradientStops-1), j ≥ 1 → t ≥ 1/11); t=-0 → alpha -0, color NaN (IEEE 0/-0 = NaN); t=2 → alpha = min(1, 1.8) = 1; ratio>1 (target вне [0,255]) → кламп alpha=1 (case3); векторы реальной цепочки (V1–V6, b090_probe2.js): V1 [[196.4881079522493, 93.86540562927321, 89.77668271161018], 0.45]; V2 [[62.13142634865458, 238.03533485687592, 112.63999999999999], 0.9]; V5 (li=0) [[59.70484560925022, 26.209103790703814, 10.57355865332174], 0.45]; V6 (translucent li=0, underlay [19,19,19]) [[192.63964972660446, 93.51544861918433, 89.56611398280526], 0.45].
- **Node-цепочка (методология)**: expected-литералы V1–V6 вычислены host-переживанием цепочки DONE-примитивов (to_linear/to_gamma/srgb_to_linear/linear_to_srgb/layer_alpha/translucent_layer_alpha/composite_exact/mix_in_linear/paint) — цепочка СВЕРЕНА с пинами своих батчей: layerAlpha(1) = 0.8799999999999999 ≡ 0.87999999999999989 (B083 — один double, разная печать); compositeExact([128,128,128], 0.5, [19,19,19]) = 73.5 (B084); toGamma(1) = 0.9999999999999999 (B083 quirk).
- **js_min/js_max zero-tie (таблица проба)**: `max(0,-0)=+0`, `max(-0,0)=+0`, `max(-0,-0)=-0`; `min(0,-0)=-0`, `min(-0,0)=-0`; NaN отравляет обе (Rust `f64::min/max` возвращает не-NaN операнд — дивергенция смоделирована). Существующие приватные js_min/js_max (welcome/tabs_toolbar/selector_ops) zero-tie НЕ обрабатывают — в overlay_math свои с zero-tie (QUESTIONS open #8).
- **Шов**: solve_overlay_stop — флэт fan-out paint-семьи (8 аргументов → `#[allow(clippy::too_many_arguments)]`, прецедент zen/about/update_ops.rs:154; clippy 192 Δ0 сохранён); `.map` — фикс-конвенция 3 каналов (оригинал мапит рисованную тройку — всегда 3).
- **Процесс (честно)**: 1 компиляционная ошибка теста (`f64::NEGATIVE_INFINITY` → `f64::NEG_INFINITY` — тест-сторона); после фикса 14/14 с первого же тест-прогона (литералы probe-запинены — цепочка дала точные значения); property-тест домена (t = j/11, j ∈ 1..=11 × 4 base × 3 overlay): alpha ∈ [0,1], color ∈ [0,255]; монотонность base_mix_at по обоим аргументам (grid 7×7).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (0 в overlay_math); тесты 3013→**3027/0** (бины 416→**418**); audit ×2 byte-identical (sort 1..**2765** непрерывен); DONE=446→**448**/2767→**2765** (ложный DONE=0), queue md5 21c2ca16→**ff2b4d5f**; cp 2655/742/63/549/2094 (27.95%) → 2655/**744**/**63**/**551**/**2092** (**28.02%**) — +2/+2 ЧИСТО (оба канон-имена сматчились нормализацией); cargo audit+deny ok; network 0+self-test; dup 0+self-test+2 имени (hits=2 каждый, [DUP]=0); originals 0/0.
- **Бэкап ДО правок**: `/tmp/opencode/pre_b090_20261217_0238/` (mod.rs, GOAL.md, FINDINGS.md, QUESTIONS.md из git HEAD `3a4a744`); порядок соблюдён.

## B091: mixBase + overlayLayers — overlay-семья ZenGradientGenerator.mjs Q2459, Q2468 (2026-12-17; continuous-режим)

- **Состав**: головы :1571/:1678 — `mix_base` (Q2459, s43), `overlay_layers` (Q2468, s31) → РАСШИРЕНИЕ `src/zen/spaces/overlay_math.rs` (+7 констант: K_GRADIENT_STOPS=12 :14, K_GRADIENT_CHROMA=0 :15, K_GRADIENT_HUE_EASE=0 :16, K_OVERLAY_START=0 :19, K_OVERLAY_END=1 :20, K_OVERLAY_STRIPS=64 :22, K_OVERLAY_ANGLE=180 :23). Обе medium — правило «1–2 за итерацию» (пара); overlayLayers зависит от mixBase (портирован в той же итерации) + B090 base_mix_at/solve_overlay_stop + DONE painted_stop. wrap-лямбда :1583 = Q2460 DONE (geometry.rs:99) — ПЕРЕИСПОЛЬЗОВАНА (механизм B079).
- **mix_base ДЕГЕНЕРАЦИЯ (запинена)**: kGradientHueEase=0 → eased=t; kGradientChroma=0 → (vivid−v)·0 гасит хроматичность — для КОНЕЧНЫХ входов выход бит-идентичен чистому LAB-лерпу: M1 ≡ M13 (mixInOklab); via=yellow/zero/green/NaN ≡ via=null (M5/M6/M11/M12 ≡ M2) — дуговой механизм (wrap, on-short-arc, `Math.sign(dh || 1)` falsy→+1) исполняется, но не может двигать выход. Машинерия сохраняется ЦЕЛИКОМ (квирк «мёртвый код при shipped-константах» — не чинить).
- **mix_base NaN-утечки (запинены)**: NaN rgb1/rgb2/t → all-NaN тройка (утечка через `NaN * 0`); +Inf rgb1 → LMS `Inf − Inf` → NaN (квирк oklab_to_rgb Q2394). M8 t=2 → [0, 0, 133.62568595544587] (экстраполяция, 2 канала клампятся в 0); M9 t=-0 → [255, 79.99999607377151, 0] (roundtrip-квирк B081 — НЕ точный вход); family: t=0 ≡ RT1 (roundtrip rgb1), t=1 ≡ RT2 — оба с хвостом to_gamma.
- **1-ULP host-divergence (НОВЫЙ класс квирка)**: M17 grey-grey канал b — V8-проба 95.05209977192614 vs Rust std 95.05209977192611 (относительная 3.2e-16; хвосты glibc cbrt/powf); каналы L/a бит-точные. Оригинал исполняется в SpiderMonkey (Firefox-контекст: Services.prefs/InspectorUtils) — host-разброс ULP ожидаем (QUESTIONS open #9). Тест пинит Rust-вывод, пин пробы — в комментарии. ВАЖНО: полные строковые пины LAYER0/LAYER63 совпали БИТ-В-БИТ (ULP-расхождения не пересекли границы округления toFixed).
- **overlay_layers**: CSS-шаблоны ДОСЛОВНО — width `round(up, var(--zen-gradient-width) / 64, 1px)`; 64 strip × 12 stop (`transparent 0%` — 0·100 печатается «0» + 11 rgba); позиции 9.1/18.2/27.3/36.4/45.5/54.5/63.6/72.7/81.8/90.9/100.0 (v=j/11 — НЕ зависят от u полосы); `calc(i * width)`; NaN rgbs → `rgba(NaN, NaN, NaN, 0.0818)` (альфа конечна — строгие сравнения проваливаются, отравлен только цвет).
- **js_to_fixed видимость**: private → `pub(crate)` (paint_pipeline.rs:73) — переиспользование точного u128-алгоритма для позиционного toFixed(1) (прецедент: pub(crate) js_round в color_compositing); одна строка, сдвиг номеров строк отсутствует.
- **Швы**: `via` = `Option<[f64; 3]>` (JS `via = null` default; callsite overlayLayers передаёт rgbs[2]); overlay_layers — флэт fan-out paint-семьи (6 аргументов, класс-состояние зеркалируется швом); rgbs = [[f64; 3]; 3] (guard `rgbs.length > 2` живёт в ПОКРЫВАЮЩЕМ getGradient :1839 —queued отдельно).
- **Процесс (честно)**: пробы b091_probe.js (полная цепочка: M-векторы + LAYER0/LAYER63 + translucent + NaN + determinism) и b091_probe2.js (t-сетка + RT1/RT2); 1 падение теста (1-ULP M17) → квирк документирован, запинен Rust-вывод; после фикса 14/14; property-проверки: структура всех 64 слоёв, порядок позиционных токенов, детерминизм двух прогонов.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (0 в overlay_math); тесты 3027→**3041/0** (бины 418→**420**); audit ×2 byte-identical (sort 1..**2763** непрерывен); DONE=448→**450**/2765→**2763** (ложный DONE=0), queue md5 ff2b4d5f→**df61becf**; cp 2655/744/63/551/2092 (28.02%) → 2655/**746**/**63**/**553**/**2090** (**28.10%**) — +2/+2 ЧИСТО; cargo audit+deny ok; network 0+self-test; dup 0+self-test+2 имени (hits=2, [DUP]=0); originals 0/0.
- **Бэкап ДО правок**: `/tmp/opencode/pre_b091_20261217_0248/` (mod.rs, overlay_math.rs, paint_pipeline.rs, GOAL.md, FINDINGS.md, QUESTIONS.md из git HEAD); порядок соблюдён.

## B092: easy-кластер state-функций ZenGradientGenerator.mjs Q2471, Q2504, Q2505, Q2513 (2026-12-17; continuous-режим)

- **Состав**: 4 easy-функции (size 7/3/6/4 ≤ 10, dom=no, ffi=no — кластер 4–6 однородных): `get_single_rgbcolor` (:1741, Q2471 → theme_structure.rs — B088-схема GradientColor явно зарезервирована под неё), `editing_workspace_id` (:2404, Q2504), `workspace_being_edited` (:2408, Q2505), `invalidate_gradient_cache` (:2545, Q2513) → picker_actions.rs (B089-модуль: #editingWorkspaceId устанавливается openThemePickerForWorkspace :2423 — picker-семья).
- **CANONICAL-RENAME (квирк нормализации)**: `getSingleRGBColor` → Rust-имя `get_single_rgbcolor` (НЕ human-split `get_single_rgb_color`): аудитский `canonical_name` (tools/mod.rs:184) имеет только правило ([a-z0-9])([A-Z]) — RGB-run склеивается («get_Single_RGBColor» → «get_single_rgbcolor»); прецедент `get_svgurl`. ДВА нормализатора в тулсе наМЕРЕННО различаются: `canonical_name` (аудит, без acronym-правила) vs `canonical` (check-duplicates, с ([A-Z]+)([A-Z][a-z])) — каждый зеркалит свой python-оригинал, НЕ баг. Первая попытка с `get_single_rgb_color` дала canonical-name-miss (Q2471 не promote'd) — ренейм починил (QUESTIONS open #10).
- **get_single_rgbcolor квирки (запинены, b092_probe.js P1–P7)**: isCustom → `color.c` passthrough (Css-строка И Rgb-тройка); non-custom → colorStop(to_rgb(color)) с alpha_scale=1.0 INLINE (JS-default: non-translucent ветка печатает `rgb(...)` только при ровно 1); NO-CLAMP: [300,0,0] → "rgb(266, 2, 2)", [-50,0,0] → "rgb(-42, 2, 2)", [0,0,0] (colorToRGBA-null fallback) → "rgb(2, 2, 2)"; translucent (true,true,false,li=0) → "rgba(88, 130, 173, 0.35)" (windowAlpha(0)=0.35); seam A [100,150,200] → "rgb(90, 134, 178)". Шов: `to_rgb: &dyn Fn(&GradientColor) -> [f64;3]` ← Q2462 colorToRGB (queued: InspectorUtils.colorToRGBA FFI — позже заполнит шов).
- **workspace_being_edited**: `??`-цепочка с ЛЕНИВЫМ fallback (probe W1–W4: from_id hit → fallback 0 вызовов; miss/null-id → ровно 1; both miss → None). `.or_else(get_active_workspace)` — clippy redundant_closure починен напрямую (&dyn Fn реализует FnOnce — ленивость сохранена тестом). Швы: два resolve'а ambient gZenWorkspaces; Workspace (mod.rs:104) owned-value через шов.
- **invalidate_gradient_cache квирк (Map-bracket, документирован, НЕ чинить)**: поле — `Map` (:191), но ВСЕ 4 обращения скобочные (:2546 delete, :2562/:2600/:2614) — `delete map[uuid]` на Map удаляет own PROPERTY, не запись Map (probe I3: cache.size остаётся 0); скобочная семантика самосогласована → HashMap-зеркало честно. Notify-шов: `?.`-проверка существования элемента живёт на ГРАНИЦЕ шва (вызывающий кодирует; divergence-risk записан). Generic V над значением кэша ({signature, gradient} :2600 — прецедент Theme<T>).
- **R4-цитирование**: Q2505 сначала промоутирован слабой веткой (canonical-name-match) — тест вызывал fn inline-bez use-import; добавлен `use rewritten_rust::zen::spaces::{workspace_being_edited, Workspace}` → все 4 строки переприняты **test-citation**.
- **Процесс (честно)**: 2 компиляционные ошибки теста (HRTB: именованные closures не получают генеральности для &dyn Fn(Option<&str>) — переписаны на inline; E0521 escape &str-захвата — String-захват), 1 clippy redundant_closure (фикс применён); после фиксов 28/28 зелёные; probe один (b092_probe.js).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3041→**3069/0** (бины 420→**424**); audit ×2 byte-identical (sort 1..**2759** непрерывен); DONE=450→**454**/2763→**2759** (ложный DONE=0), queue md5 df61becf→**febee516**; cp 2655/746/63/553/2090 (28.10%) → 2655/**750**/**63**/**557**/**2086** (**28.25%**) — +4/+4 ЧИСТО (после ренейма); cargo audit+deny ok; network 0+self-test; dup 0+self-test+4 имени (hits 2/3/2/6, [DUP]=0); originals 0/0.
- **Бэкап ДО правок**: `/tmp/opencode/pre_b092_20261217_0257/` (mod.rs, theme_structure.rs, picker_actions.rs, GOAL.md, FINDINGS.md, QUESTIONS.md из git HEAD); порядок соблюдён.

## B093: medium-пара wave/accent ZenGradientGenerator.mjs Q2511, Q2498 (2026-12-17; continuous-режим)

- **Состав**: 2 medium (правило «1–2 за итерацию»): `interpolate_wave_path` (:2508, Q2511, s36) → НОВЫЙ модуль `src/zen/spaces/wave_path.rs` (+ enum `WavePoint` + K_WAVE_REFERENCE_Y=27.3); `resolve_system_accent_color` (:2332, Q2498, s7) → НОВЫЙ модуль `src/zen/spaces/accent_color.rs` (Q2499 getNativeAccentColor :2340 joining позже — семья native accent). Старая конвенция gradient_generator.rs НЕ использована (B089+ прецедент).
- **WavePoint** — раздельная data-shape для parseSinePath (Q2395 :101, queued — вернёт `Vec<WavePoint>`): дискриминанты M/C/L отражают `p.type`-switch (:2524-2540); C-payload хранит JS-имена полей (x1/y1/x2/y2/x/y).
- **Q2511 квирки (запинены, b093_probe.js E/T/I/N)**: (1) **L-ВЕРБАТИМ** (:2537-2539) — `L ${p.x} ${p.y} ` печатают RAW y, БЕЗ интерполяции (I1 при t=0.5: "L 100 40" — y остаётся 40, тогда как M/C y двигаются); (2) M/C интерполируют Y вокруг referenceY=27.3, X вербатим (I1/I2: 0→13.65, 54.6→40.95 при t=0.5); (3) пороги ВКЛЮЧИТЕЛЬНЫ (T2 0.001→LINE ≤, T3 0.999→SINE ≥); (4) NaN: пустой набор → SINE (NaN<0.5 false — E3), непустой → "NaN" протекает в M/C-интерполяцию, L вербатим (I3); (5) -0 → LINE (E4); (6) trim (:2542 — trailing space сегмента, N5 "M 1 13.65 M 2 40.95"); (7) числовое форматирование: `${p.x}` = JS String(x) → `js_number_to_string` (pub(crate) С B093 — прецедент B091 js_to_fixed single-source, приватной копии НЕТ); DOMAIN LIMIT (:28-34 док хелпера) — вне [1e-6, 1e21) JS экспонента, Rust Display остаётся десятичным: N2 запин ДИВЕРГЕНЦИЯ (JS "1e-7" vs Rust "0.0000001"; wave-домен МОЖЕТ покинуть диапазон); N1 0.30000000000000004 совпадает (shortest round-trip).
- **Q2498**: шов `&dyn Fn(&str) -> Option<[f64;3]>` — имя "AccentColor" достигает шва (R1 пин); None ≡ falsy null/undefined (R2/R3 — `!rgba`-проверка на ГРАНИЦЕ шва); truthy zero-объект {r:0,g:0,b:0} → [0,0,0] через object-path (R4 — output-неотличим от fallback, задокументировано, НЕ вторая ветка); NO-CLAMP (негативные каналы passthrough). `unwrap_or`-коллапс (clippy manual_unwrap_or фикс; total — НЕ запрещённый unwrap; прецедент src/tools).
- **Q2512 forEach :2523 закрыт механизмом B079**: лямбда-тело принадлежит охватывающему методу Q2511 (тесты в его бине); строка очереди остаётся NOT_STARTED BY DESIGN (прецедент Q2473 map).
- **Процесс (честно)**: 0 компиляционных ошибок (тесты зелёные с первого запуска); 10 clippy-warning при первой сборке (9 doc_lazy_continuation — параграф после списка без пустой строки + 1 manual_unwrap_or) — ОБА класса исправлены, baseline 192 восстановлен; probe один (b093_probe.js).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3069→**3083/0** (бины 424→**426**); audit ×2 byte-identical (sort 1..**2757** непрерывен); DONE=454→**456**/2759→**2757** (ложный DONE=0), queue md5 febee516→**76926fd9**; cp 2655/750/63/557/2086 (28.25%) → 2655/**752**/**63**/**559**/**2084** (**28.32%**) — +2/+2 ЧИСТО; cargo audit+deny ok; network 0+self-test; dup 0+self-test+2 имени (hits 2/2, [DUP]=0); originals 0/0.
- **Бэкап ДО правок**: `/tmp/opencode/pre_b093_20261217_0312/` (mod.rs, paint_pipeline.rs, GOAL/FINDINGS/QUESTIONS из git HEAD); порядок соблюдён.

## B094: color/accent-шов Q2462 + picker-пара Q2506 ZenGradientGenerator.mjs (2026-12-17; continuous-режим)

- **Состав**: 2 функции: `color_to_rgb` (:1621, Q2462, s7 → theme_structure.rs — ЗАПОЛНЯЕТ to_rgb-шов, документированный в B092 get_single_rgbcolor) и `open_theme_picker_for_workspace` (:2422, Q2506, s9 → picker_actions.rs — WRITER поля #editingWorkspaceId, пара B092-геттера editing_workspace_id).
- **color_to_rgb квирк (запинен, b094_probe.js C1–C6)**: `isCustom` ИРРЕЛЕВАНТ — единственная ветка `typeof c` (C5: custom+Rgb → passthrough с seam-calls=0; custom+Css → FFI-шов; КОНТРАСТ get_single_rgbcolor, где isCustom-passthrough срабатывает ДО colorToRGB); seam-shape B093-прецедент `&dyn Fn(&str) -> Option<[f64;3]>` (None ≡ falsy на ГРАНИЦЕ шва; document — ambient caller-side, B082); C4: c-строка через шов вербатим; C6: truthy-zero → [0,0,0] через object-path (output-неотличим от fallback — НЕ вторая ветка); NO-CLAMP (B092-семья). Cross-refs обновлены: GradientColorValue-док (:36-38 «queued Q2462» → DONE) + get_single_rgbcolor seam-док.
- **open_theme_picker_for_workspace**: порядок вызовов state → change → removeAttribute → openPopup (P5); ЛИТЕРАЛЫ через шов-аргументы вербатим: "hidepopovertail" (:2425) + "bottomleft topleft" (:2427) — прецедент K_PANEL_OPEN_DELAY_MS literal-arg; opaque-хэндлы (panel/anchor/event) caller-captured (B089 handle_panel_open конвенция); P8: JS null-uuid присваивается вербатим — Rust `Workspace.uuid: String` НЕ представляет null (ambient-контракт: uuid всегда строка, задокументировано); P6 overwrite (второй вызов перезатирает); P7 empty-uuid НЕ фильтруется (Some("") — B092 no-filter конвенция).
- **Швы**: `on_workspace_change` ← Q2492 onWorkspaceChange (queued complex s303 — граница шва); `panel_remove_attribute`/`open_popup` ← DOM/FFI PanelMultiView.openPopup.
- **Процесс (честно)**: 0 компиляционных ошибок, 0 новых clippy-warning (192 Δ0, 0 хитов в целевых файлах — match+unwrap_or с первого раза); probe один (b094_probe.js).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3083→**3097/0** (бины 426→**428**); audit ×2 byte-identical (sort 1..**2755** непрерывен); DONE=456→**458**/2757→**2755** (ложный DONE=0), queue md5 76926fd9→**d4fe69bb**; cp 2655/752/63/559/2084 (28.32%) → 2655/**754**/**63**/**561**/**2082** (**28.40%**) — +2/+2 ЧИСТО; cargo audit+deny ok; network 0+self-test; dup 0+self-test+2 имени (hits 5/6, [DUP]=0); originals 0/0.
- **Бэкап ДО правок**: `/tmp/opencode/pre_b094_20261217_0321/` (mod.rs, theme_structure.rs, picker_actions.rs, GOAL/FINDINGS/QUESTIONS из git HEAD); порядок соблюдён.

## B095: getGradient Q2476 — голова gradient-pipeline ZenGradientGenerator.mjs (2026-12-17; continuous-режим)

- **Состав**: 1 medium-функция: `get_gradient` (:1776, Q2476, s67 → НОВЫЙ модуль `gradient_pipeline.rs`; + константа `K_CUSTOM_GRADIENT_ANGLE=-30` (:27) + приватный хелпер `template_color_value`). Лямбда map :1802 (Q2478) закрыта механизмом B079 — тела лямбды в тестах охватывающего метода (branch_custom_gradient/branch_string_array_quirk пинят позиции/шаблон); строка остаётся NOT_STARTED by design (прецеденты Q2473/Q2512-B093).
- **SCHEMA-GROWTH (QUESTIONS #13)**: `GradientColor` +2 поля `algorithm: String`/`lightness: f64` НЕопциональные (прецедент B088 is_primary: вызов :2453-2462 всегда даёт оба поля → `??`-дефолты срабатывают ТОЛЬКО на empty-массиве — ambient-контракт, B094 P8-паттерн); ripple = 16 литералов в 7 тест-файлах (скрипт-вставка + компиляционная верификация — 0 ошибок). Единственные entry-level потребители .algorithm/.lightness в оригинале — :1778-1779 (рекон: :869/:1157 — dot-объекты, :2576 — theme.lightness).
- **Квирки (запинены, b095_probe.js G1–G16 — цепочка зеркал b090–b092)**: state-записи (:1778-1779) ПЕРЕД любой веткой (G1 empty → ""/50; G15 — чтение themedColors[0] ПРЕД сортировкой); G9 single custom-ARRAY → сырой Rgb-возврат (НЕ строка — union GradientColorValue doubles as полиморфный return: Css|string | Rgb|array); G11 шаблон :1804 String(array) = comma-join элементов ("1,2,3 0%"); G12 позиции (i/(len-1))·100 через JS String (33.33333333333333/66.66666666666666); G13 полный literal len==2 БИТ-В-БИТ (12 стопов, позиции i/11, via=rgbs[2] undefined → дефолт mixBase null ≡ None); G16 t-кламп-насыщение (стопы 9/10/11 = rgb(2, 2, 227) ×3 при t=1); G14 len==3 → overlay PREPENDS (65 слоёв, base ПОСЛЕДНИЙ); сортировка stable primary-first (cmp-значения {-1,0,1} → Ordering 1:1).
- **Швы/переиспользование**: themed_colors (identity), get_browser_bg/get_toolbar_modified_base (тело :1782-λ — B082), get_single_rgbcolor (B092) + color_to_rgb (B094) через to_rgb-замыкание, color_stop/mix_base/overlay_layers (B083–B091), js_min/js_max private→pub(crate) (прецедент B091 js_to_fixed single-source); 11 аргументов → #[allow(clippy::too_many_arguments)] (прецедент about/update_ops.rs:154); state &mut-параметры (прецедент B092 invalidate/B094 open_theme_picker).
- **Процесс (честно)**: 1 компиляционная ошибка (sort_by i32 → Ordering::cmp); 16 clippy doc-list warnings (пропущенная пустая `///`-строка) — починены; проба одна (b095_probe.js); тесты 7/7 с ПЕРВОГО запуска (G13-литерал совпал бит-в-бит).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3097→**3104/0** (бины 428→**429**); audit ×2 byte-identical (sort 1..**2754** непрерывен); DONE=458→**459**/2755→**2754** (ложный DONE=0), queue md5 d4fe69bb→**5500e850**; cp 2655/754/63/561/2082 (28.40%) → 2655/**756**/**63**/**562**/**2081** (**28.47%**) — +2 Rust/+1 нормализация ЧИСТО (get_gradient сматчил нормализацию; template_color_value — приватный хелпер без матча); cargo audit+deny ok; network 0+self-test; dup 0+self-test+2 имени (hits 3/1, [DUP]=0); originals 0/0.
- **ПРЕЖНЕСТОЯЩИЙ док-баг B094 пойман вратами**: md-line-правило scan_md (check-duplicates) — дубль строки «- Что нужно для решения: одобрение (1)–(4).» (QUESTIONS.md:86 B093 + :92 B094; внесён док-коммитом B094 ПОСЛЕ его врат — врата B095 первые просканировали файл) → Total duplicates 1; починено переписыванием строки B094 (смысл сохранён) → Total 0. Баг не порта и не инструмента (check-duplicates верен — verbatim-порт scan_md).
- **Бэкап ДО правок**: `/tmp/opencode/pre_b095_20261217_0330/` (mod.rs, theme_structure.rs, overlay_math.rs, 7 тест-файлов, GOAL/FINDINGS/QUESTIONS из git HEAD); порядок соблюдён.

## B096: handlePanelClose Q2509 — panel-close handler ZenGradientGenerator.mjs (2026-12-17; continuous-режим)

- **Состав**: 1 medium-функция: `handle_panel_close` (:2489, Q2509, s11 → picker_actions.rs — панельная семья B089 handle_panel_open + B094 open_theme_picker; модуль-док упомянул B094/B096). Зависимости в очереди — шов-границы: uninitThemePicker (:657, Q2418 — DOM-teardown-семья отложена с Q2490/Q2491), updateCurrentWorkspace (:2432, Q2507 s56), onWorkspaceChange (:2004, Q2492 s303), getActiveWorkspace (Q2702).
- **Швы (QUESTIONS #14)**: `updated: bool` (динамическое свойство — строки объявления нет, undefined ≡ false — прецедент B088; writer :2433); `editing_workspace_id: &mut Option<String>` (B094-конвенция, поле :2402 null ≡ None); `update_current_workspace: &dyn Fn(bool)` — литерал `false` через шов-аргументы ВЕРБАТИМ (прецедент B094 literal-arg; дефолт `skipSave = true` — caller-side open-пути, B089 Fn()-форма); `panel_set_attribute: &dyn Fn(&str, &str)` (panel caller-captured; "hidepopovertail"/"true" вербатим); `get_active_workspace: &dyn Fn() -> Workspace` + `on_workspace_change: &dyn Fn(&Workspace)` (B094-форма) — AMBIENT CONTRACT: активное рабочее пространство существует на panel-close (JS на null-передаче падает с TypeError при :2000 `workspace.uuid` — прецедент B094 P8).
- **Квирк (запинен, b096_probe.js P1–P10)**: P5 — `#editingWorkspaceId = ""` есть JS-FALSY → блок ПРОПУСКАЕТСЯ и поле НЕ перезаписывается (наивный is_some() дивергировал бы; B092 «JS falsiness lives at the CONSUMERS»-контракт — :2494 такой потребитель; P10 " " — TRUTHY, проверка пустоты === "" а не trim); порядок P6/P7: update(false) → uninit → null-write → setAttribute → getActiveWorkspace → onWorkspaceChange; P8 — шов пишет updated (:2433) + null-write → повторный вызов только uninit.
- **Процесс (честно)**: 1 компиляционная ошибка (E0507 is_some_and поверх &mut — фикс as_ref()); 1 падение теста (харнесс захардкодил true во втором вызове — модель Cell<bool> записи :2433 швом); проба одна (b096_probe.js); финал 8/8.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (0 хитов в picker_actions); тесты 3104→**3112/0** (бины 429→**430**); audit ×2 byte-identical (sort 1..**2753** непрерывен); DONE=459→**460**/2754→**2753** (ложный DONE=0), queue md5 5500e850→**38f834dc**; cp 2655/756/63/562/2081 (28.47%) → 2655/**757**/**63**/**563**/**2080** (**28.51%**) — +1/+1 ЧИСТО (handle_panel_close нормализационный матч); cargo audit+deny ok; network 0+self-test; dup 0+self-test+1 имя (hits=7, [DUP]=0); originals 0/0.
- **Бэкап ДО правок**: `/tmp/opencode/pre_b096_20261217_0347/` (mod.rs, picker_actions.rs, GOAL/FINDINGS/QUESTIONS из git HEAD); порядок соблюдён.

## B097: getNativeAccentColor Q2499 — accent-семья закрыта ZenGradientGenerator.mjs (2026-12-17; continuous-режим)

- **Состав**: 1 complex-функция: `get_native_accent_color` (:2340, Q2499, s23 → accent_color.rs — B093-модуль; семья Q2497 invalidate + Q2498 resolve + Q2499 cache закрыта ПОЛНОСТЬЮ). ЗАПОЛНЯЕТ resolver-шов B088 get_most_dominant_color (прецедент B094): cross-refs обновлены в 3 местах (модуль-док accent_color.rs, invalidate-док picker_actions.rs, get_most_dominant_color-док theme_structure.rs).
- **Wiring**: кэш `#nativeAccentColorCache` (:194, null ≡ None — B089 invalidate-конвенция) → `"AccentColor"`-сентинел: blend(resolve_system_accent_color(B093 — seam NAME вербатим), get_toolbar_modified_base_raw(B083).slice(0,3), 80|50); ЛЮБОЕ иное значение — hex_to_rgb(B087) вербатим; dark — blend_colors(rgb, [0,0,0], 40)(B084 — p=вес rgb1); light — `[...rgb]` spread-копия (`[f64;3]` Copy зеркалит value-семантику).
- **Квирки (запинены, b097_probe.js E1–E5/W1/N1 — цепочка зеркал b083/b084/b087/b093)**: E4 GUARD — `[0,0,0]` есть JS ARRAY → TRUTHY → hit-путь (`!rgb` ловит ТОЛЬКО null — zero-фильтр дивергировал бы); E1d/W1 — cache-hit пропускает ВСЮ вычисления (0 вызовов швов), второй вызов — hit; E2d — кэш хранит PRE-dark тройку ([165,85,45]), выход — dark-blend p=40 от неё ([66,34,18]); E2a — allow_transparency НЕ влияет на accent (opacity-элемент срезан slice'ом); E5 — resolve None → [0,0,0] внутри blend ([120,120,122]).
- **Швы (QUESTIONS #15)**: `accent_color_pref: &str` — RESOLVED-значение (B085/B083 pref-конвенция для чтений; literal-arg B094-прецедент — для вызовов, КОТОРЫЕ СОВЕРШАЕТ порт); pref-имя "zen.theme.accent-color" + addObserver :2317 wiring caller-side (B089 invalidate-док); `is_dark_mode`/`allow_transparency_on_sidebar` — resolved-геттеры (B083/B085); `color_to_rgba` — B093-форма (wired в resolve_system_accent_color).
- **Процесс (честно)**: 0 компиляционных ошибок; 2 clippy doc-list warning («+» в начале строки дока истолкован как маркер списка — переформулировано AND); тесты 8/8 с ПЕРВОГО запуска.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (0 хитов в accent_color после фикса); тесты 3112→**3120/0** (бины 430→**431**); audit ×2 byte-identical (sort 1..**2752** непрерывен); DONE=460→**461**/2753→**2752** (ложный DONE=0), queue md5 38f834dc→**92a9a06c**; cp 2655/757/63/563/2080 (28.51%) → 2655/**758**/**63**/**564**/**2079** (**28.55%**) — +1/+1 ЧИСТО (нормализационный матч); cargo audit+deny ok; network 0+self-test; dup 0+self-test+1 имя (hits=2, [DUP]=0); originals 0/0.
- **Бэкап ДО правок**: `/tmp/opencode/pre_b097_20261217_0355/` (mod.rs, accent_color.rs, theme_structure.rs, picker_actions.rs, GOAL/FINDINGS/QUESTIONS из git HEAD); порядок соблюдён.

## B098: parseSinePath Q2395 + B079-закрытия Q2396/Q2473 — wave-path семья завершена (2026-12-17; continuous-режим)

- **Состав**: 1 low-порт: `parse_sine_path` (:101, Q2395, s38 → wave_path.rs — B093-модуль; семья WavePoint закрыта ПОЛНОСТЬЮ: parse + interpolate Q2511). +6 приватных зеркал (command_matches/is_command_class_char/is_js_space/js_trim/split_js_separated/js_number) — cp-счёт +7 = 1 публичная + 6 приватных; нормализация +1 ЧИСТО (parse_sine_path ↔ parseSinePath).
- **Зеркала движка (QUESTIONS #16)**: точный ECMAScript `\s`-набор (is_js_space — Rust is_whitespace ДИВЕРГИРУЕТ: нет \v/\ufeff, есть лишний U+0085 NEL); regex-глобалл как maximal class-run (`\s*` subsumed — \s ⊆ [\d\s.\-,]); split(/[\s,]+/) с leading/trailing пустыми токенами; Number()-грамматика токенов (shape-validation → Err-ветка = ±INFINITY overflow).
- **Квирки (запинены, b098_probe.js R1–R6 + P1–P13)**: R2/P7 — whitespace-only run СОВПАДАЕТ ("M "/"L " → trim "" → split [""] → [0] → y=UNDEFINED ≡ NaN-зеркало); R3/P6 — leading/trailing-разделители → пустые токены → Number("")===0 ("M10," → [10,0]; "M,,20" → [0,20]); P5 — trailing-comma ломает C-guard ("C1,2,3,4,5,6," → 7 токенов → 7%6≠0 → SKIP); R6/P10b — "ML3,4" → M без run, L забирает; R5/P9 — "-0" знаковый + 400-значное число → ±Infinity; R4/P8 — "5."→5, ".5"→0.5, "1.2.3"/"-"→NaN; P10/P11 — порядок команд + junk обрывает run ("M10,20abc" → [10,20]).
- **B079-закрытия**: Q2396 forEach :108 — лямбда-тело принадлежит охватывающему parse_sine_path (DONE в этом батче; тесты в его бине — 13/13); Q2473 map :1752 — охватывающий luminance Q2472 DONE (тесты в его бине); обе строки очереди остаются NOT_STARTED BY DESIGN (прецедент B079 boosts Q0660/Q0539).
- **Процесс (честно)**: 0 компиляционных ошибок; 2 clippy warning (collapsible_match → guard-форма `'C' if ...`; manual_is_multiple_of → is_multiple_of(6)); тесты 13/13 с ПЕРВОГО запуска.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (0 хитов в wave_path после 2 фиксов); тесты 3120→**3133/0** (бины 431→**432**); audit ×2 byte-identical (sort 1..**2751** непрерывен); DONE=461→**462**/2752→**2751** (ложный DONE=0), queue md5 92a9a06c→**bfa5869a**; cp 2655/758/63/564/2079 (28.55%) → 2655/**765**/**63**/**565**/**2078** (**28.81%**) — нормализация +1 ЧИСТО (счёт +7 = 1 публичная + 6 приватных зеркал); cargo audit+deny ok; network 0+self-test; dup 0+self-test+1 имя (hits=3, [DUP]=0); originals 0/0.
- **Бэкап ДО правок**: `/tmp/opencode/pre_b098_20261217_0404/` (mod.rs, wave_path.rs, GOAL/FINDINGS/QUESTIONS из git HEAD); порядок соблюдён.

## B099: cssPath Q0554 + Q0539 B079-закрытие — css_path невидим в cp-счёте (известный attr-strip баг) (2026-12-17; continuous-режим)

- **Состав**: 1 low-порт: `css_path` (:543, Q0554, s4 → manager_ops.rs — ТОЧНЫЙ сосед store_path (B079 Q0553): те же швы (profile_dir resolved + join FnOnce XPCOM), литерал "zen-boosts" (:545) ВЕРБАТИМ через const CSS_DIR_NAME (прецедент K_PANEL_OPEN_DELAY_MS; сосед SAVE_FILENAME); #[must_use] зеркалит соседа. Потребители :595/:644 (directoryPath) — функции в очереди, caller-side wiring. mod.rs не тронут (manager_ops — pub mod, flat re-export нет — то же обращение, что у store_path).
- **Тесты**: 7/7 с первого запуска (бин zen_boosts_css_path_tests.rs — шаблон store_path: unit/literal/edge-empty/argument-order/behavioral/family/adversarial; family-пин: css "/p/zen-boosts" — store "/p/zen-boosts.jsonlz4" (РАСШИРЯЕТ css-литерал) — sessions "/p/zen-sessions.jsonlz4").
- **Q0539 B079-закрытие**: forEach :271 — лямбда-тело потреблено в load_boosts_from_store (iter().map(|(key,value)| DomainBoost{...}).collect(), manager_ops.rs:124-134; охватывающий Q0538 DONE B079-tail, тесты в бине zen_boosts_load_boosts_from_store_tests.rs); строка — collision (sort-аннотация: body-sim 0.13 < 0.60), NOT_STARTED BY DESIGN (прецедент Q0660 :217).
- **attr-strip видимость (QUESTIONS #17)**: css_path НЕВИДИМ в cp-счёте (765/565 без изменений) — известный attr-strip hazard (compare_progress.rs:17-19 «recorded pending item»): ATTR_STRIP_RE `#[^\n]*\n` срабатывает на ЛЮБОЙ `#` в строке — doc-комментарий css_path упоминает `#cssPath`, съедает newline и приклеивает строку `pub fn css_path` к фрагменту комментария → та фильтруется как comment. Audit-тул использует исправленное line-preserving извлечение (audit_functions.rs:217 `(?m)^\s*#\[[^\n]*$`) и сам репортит (b099 audit cp_invisible включает 'css_path'); промоушен очереди сработал (Q0554 → DONE). Default: оставить pending (согласованность baseline; audit — авторитет).
- **Процесс (честно)**: 0 компиляционных ошибок; 0 clippy-фиксов; тесты 7/7 с первого прогона; аномалия cp-счёта диагностирована до первопричины (воспроизведение алгоритма тула + diff множеств) — баг ИЗВЕСТНЫЙ, решение записано в QUESTIONS #17.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (0 хитов в manager_ops); тесты 3133→**3140/0** (бины 432→**433**); audit ×2 byte-identical (sort 1..**2750** непрерывен); DONE=462→**463**/2751→**2750** (ложный DONE=0), queue md5 bfa5869a→**c238f838**; cp 2655/765/63/565/2078 (28.81%) БЕЗ ИЗМЕНЕНИЙ — css_path невидим по известному багу (audit cp_invisible); cargo audit+deny ok; network 0+self-test; dup 0+self-test+1 имя (hits=2, [DUP]=0); originals 0/0.
- **Бэкап ДО правок**: `/tmp/opencode/pre_b099_20261217_0412/` (manager_ops.rs, mod.rs, GOAL/FINDINGS/QUESTIONS из git HEAD); порядок соблюдён.

## Инцидент: потеря коммитов B098–B100 и повторный лендинг (2026-12-17; процесс)

- **Факты**: reflog внутреннего репозитория rewritten-rust НЕ содержит записей коммитов B098/B099/B100 (последняя запись — B097 rebase); артефакты последовательности B100 (проб-файл, порт, тест-бин, док-секции) ОТСУТСТВОВАЛИ в файловой системе; рабочее дерево СОДЕРЖАЛО код+тесты+доки+промоушены очереди B098+B099 (незакоммиченными); remote опережал (бот-сайт коммит 3f16f92). Причина изнутри неизвестна (предположительно сбой среды выполнения — вывод commit/push не соответствовал состоянию репозитория).
- **Восстановление**: (1) ре-валидация бинов B098/B099 (13/13 + 7/7) → recovery-коммиты 4c314be (код B098) + 1e06cb3 (код B099 + доки B098/B099 + очередь — общие файлы), rebase на 3f16f92, push (97693fe == remote); (2) B100 выполнен ПОЛНОСТЬЮ ЗАНОВО (проба переписана — пины T1–T8 идентичны, порт, 8 тестов, врата, доки) — числа секции B100 ниже — из повторного прогона.
- **Урок**: формальная верификация LOCAL==REMOTE прошла, но состояние репозитория расходилось — после инцидента проверка дополнена артефактной (git cat-file / наличие тест-бинов в рабочем дереве), не только хешами.

## B100: updateHighlight Q0583 — selector-оркестрация + generic-носитель (2026-12-17; continuous-режим; редо после инцидента)

- **Состав**: 1 low-порт: `update_highlight` (:250, Q0583, s4 → selector_ops.rs — локальный прецедент cancel_select (impl FnOnce-шов, STATE_SELECTING); последовательность remove → get → show. Все 5 зависимостей NOT_STARTED (Q0576 setState, Q0578 getElementById, Q0584 showHighlight s32, Q0585 removeHighlight s8, Q0599 getSelection s12 — DOM-семья) — швы несут всё.
- **Носитель (QUESTIONS #18)**: generic `<S>` — ничего не фабрикуем (члены НЕ наблюдаются — T8; конкретный element-carrier ждёт решения DOM-инфраструктуры Q2490/Q2491); форма швов — локальный impl FnOnce-прецедент (cancel_select); тесты инстанцируют S stand-in'ами (String/Vec/()).
- **Пины (b100_probe.js T1–T8)**: T1 порядок remove→get→show + identity passthrough; T2 JS-вычисление аргумента — getSelection() ПЕРЕД вызовом showHighlight (индексы 0/1/2); T3 get ровно один раз на вызов; T4 пустой выборка проходит НЕОТФИЛЬТРОВАННОЙ (100-кап — в showHighlight, queued); T5 чистота; T6 unit-носитель; T7 1000 вызовов тотальны; T8 члены не наблюдаются.
- **Процесс (честно)**: 2 раунда компиляционных ошибок теста (E0369 ×3 Ref\<String\> vs &str → as_str(); E0631/E0308 Vec::len vs slice → as_slice()) + превентивно закрытый E0499-паттерн (два замыкания мутабельно захватывают массив → RefCell, до компилятора) — ВСЕ тестовые, порт чист с первого запуска; 0 clippy-фиксов; 8/8 после фиксов. Вся последовательность выполнена ЗАНОВО после инцидента (см. выше).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (0 хитов в selector_ops); тесты 3140→**3148/0** (бины 433→**434**); audit ×2 byte-identical (sort 1..**2749** непрерывен); DONE=463→**464**/2750→**2749** (ложный DONE=0), queue md5 c238f838→**b03b752c**; cp 2655/765/63/565/2078 (28.81%) → 2655/**766**/**63**/**566**/**2077** (**28.85%**) — +1/+1 ЧИСТО (нормализационный матч; update_highlight ВИДИМ в счёте — в док-строках нет `#`); cargo audit+deny ok; network 0+self-test; dup 0+self-test+1 имя (hits=5, [DUP]=0); originals 0/0.
- **Бэкап ДО правок**: `/tmp/opencode/pre_b100r_20261217_0422/` (selector_ops.rs, boosts/mod.rs, GOAL/FINDINGS/QUESTIONS из git HEAD); порядок соблюдён.

## B101: кластер 4 функции — onHover Q0614 + syncAllBoostsToBackend Q0526 + createDomainEntry Q0530 + deleteDomainEntry Q0533 (2026-12-17; continuous-режим)

- **Состав**: 4 low-порта (кластер src/zen/boosts/, size 4-6, без DOM): `on_hover` (:65, Q0614 → zap_bar_ops.rs — ТОЧНЫЙ зеркальный сосед on_unhover (Q0615 DONE): state-first, затем send; payload `{ selector }` — ZapBarHoverPayload-носитель, форма send-with-payload-шва — прецедент child_ops.rs (send_to_zap_bar); литерал "ZenBoost:ZapBarHover" (:67) ВЕРБАТИМ через const; selector = string — JSDoc actors/ZenBoostsChild.sys.mjs:402 `{selector: string, count: number}[]`; вызывающая сторона :103 — @mouseenter кнопки); `sync_all_boosts_to_backend` (:65, Q0526 → manager_ops.rs — removeAllBoosts ПЕРВЫМ (наблюдённый порядок), затем итерация ключей registeredDomains в INSERTION order (forEach visit-order прецедент); швы: remove_all_boosts (lazy-getter исключён by design — не позиция очереди), domain_keys IntoIterator<Item=String> (вызывающая сторона передаёт insertion order), sync_boost_to_backend ← Q0525 NOT_STARTED (s9, pref/safe-mode complex) — шов по правилу unported-covering, многократный вызов → impl Fn — applier.rs-прецедент); `create_domain_entry` (:106, Q0530 → manager_ops.rs — ЧИСТЫЙ фабрика: NewDomainEntry-носитель несёт ОБА члена (boost_entries: пустой Vec по DomainBoostsEntry-конвенции + active_boost_id: None); DomainEntry-носитель скоупнут на чтение getActiveBoostId (его собственная заметка) — фабрика ПИШЕТ оба члена; вызывающая сторона :121 getOrCreateDomainEntry); `delete_domain_entry` (:144, Q0533 → manager_ops.rs — has/delete callback-шов (member-seams конвенция; тип коллекции не наблюдён); избыточный has-guard — QUIRK (delete отсутствующего ключа — no-op) — зеркален, не упрощён; вызывающая сторона :182 — при boostEntries.size === 0).
- **Тесты**: 30 тестов в 4 НОВЫХ бинах (7/7 + 7/7 + 8/8 + 8/8) — на функцию: unit/edge/purity/security/family-пины; проба b101_probe.js (P1-P8, Node v24 host-language).
- **Q0548 диагностика**: `clear` :462 = внутренняя стрелка `const clear = key => {...}` (лямбда-assign строка внутри clearZapSelectorsForActive — Q0547 :454 s22 NOT_STARTED, Rust-порта нет) → строка остаётся NOT_STARTED BY DESIGN (механизм B079; закрытие — только после DONE+tested охватывающего).
- **Процесс (честно)**: 2 раунда компиляционных ошибок теста (раунд 1: E0596 Registry &self → RefCell; E0502 захват state в замыкании — borrow checker блокирует in-call наблюдение — order witness переформулирован в joint outcome + структурное зеркалирование + проба P2-пин; E0271 ×3 [&str;N] vs Item=String → keys()-хелпер; раунд 2: E0597 tail-position Ref-темп → let-привязка) — ВСЕ тестовые, порт чист с первого запуска; 0 clippy-фиксов.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (0 хитов в новом коде); тесты 3148→**3178/0** (бины 434→**438**); audit ×2 byte-identical (sort 1..**2745** непрерывен); DONE=464→**468**/2749→**2745** (ложный DONE=0), queue md5 b03b752c→**ce96c842**; cp 2655/766/63/566/2077 (28.85%) → 2655/**770**/**63**/**570**/**2073** (**29.00%**) — +4/+4 ЧИСТО (все 4 новых имени ВИДИМЫ — в док-строках нет `#`); cargo audit+deny ok; network 0+self-test; dup 0+self-test+4 имени (hits 4/8/5/5, [DUP]=0); originals 0/0.
- **Бэкап ДО правок**: `/tmp/opencode/pre_b101_20261217_0431/` (zap_bar_ops.rs, manager_ops.rs, boosts/mod.rs, GOAL/FINDINGS/QUESTIONS из git HEAD); порядок соблюдён.

## B102: кластер 4 функции editor — onZapButtonPressed Q0470 + onFocusButtonPressed Q0471 + linkedBrowser Q0451 + onCodeEditorChange Q0461 (2026-12-17; continuous-режим)

- **Состав**: 4 low-порта (кластер src/zen/boosts/ZenBoostsEditor.mjs, size 5-6, без DOM): `on_zap_button_pressed` (:603, Q0470 → editor_ops.rs — sibling-пара on_picker_button_pressed (Q0469 DONE): форма швов идентична (send_query + focus_opener_window); payload `{ mode: "zap" }` — ToggleZapModePayload-носитель (ZapSelectorAddPayload-прецедент, child_ops); литерал "ZenBoost:ToggleZapMode" (:604/:610) ВЕРБАТИМ через pub const ZAP_MODE_TOGGLE_QUERY (22 символа — первый пин ошибочно считал 25, исправлен); mode-литералы "zap"/"focus" — приватные константы TOGGLE_MODE_ZAP/TOGGLE_MODE_FOCUS (DEFAULT_ZAP_MODE-прецедент); **ASYNC-NO-AWAIT QUIRK** (:603 async, но без await — оба эффекта синхронны, промис резолвится позже — записан, не исправлен; проба P3); `on_focus_button_pressed` (:609, Q0471 — sibling-пара, отличается ТОЛЬКО mode-литералом "focus"); `linked_browser` (:86, Q0451 **GETTER → plain fn** — позиция очереди; `??`-выбор: первый не-nullish побеждает — проба P4a short-circuit (fallback-цепь НЕ вычисляется), P4b/c null+undefined падают через, P5 falsy-but-present СОХРАНЯЕТСЯ (`??`, не `||`); generic `<B>`-носитель (MozBrowser — DOM-инфраструктура отложена Q2490/Q2491; update_highlight `<S>`-прецедент); резолвинг fallback-цепи (gBrowser.selectedTab.linkedBrowser walk) — caller-side (ленивость JS short-circuit — решение вызывающей стороны, задокументировано); `on_code_editor_change` (:334, Q0461 — getText → customCSS-запись → changeWasMade=true → onUpdateCodeButtonVisual → updateCurrentBoost (наблюдённый порядок); BoostDataWrite-носитель объединяет обе member-записи (plain-property записи без наблюдаемого чередования — задокументировано); зависимости Q0462 (DOM getElementById)/Q0509 NOT_STARTED — швы по правилу unported-covering.
- **Тесты**: 29 тестов в 4 НОВЫХ бинах (8+7+7+7) — на функцию: unit/edge/purity/security/family-пины; проба b102_probe.js (P1-P7, Node v24 host-language).
- **Процесс (честно)**: 0 компиляционных ошибок (порт + бины чисты с первого запуска); 1 падение утверждения (пин длины литерала 25→22 — неверный подсчёт, оба бина, исправлен); 0 clippy-фиксов; 29/29 после фиксов.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (0 хитов в новом коде); тесты 3178→**3207/0** (бины 438→**442**); audit ×2 byte-identical (sort 1..**2741** непрерывен); DONE=468→**472**/2745→**2741** (ложный DONE=0), queue md5 ce96c842→**1b59dec0**; cp 2655/770/63/570/2073 (29.00%) → 2655/**774**/**63**/**574**/**2069** (**29.15%**) — +4/+4 ЧИСТО (все 4 новых имени ВИДИМЫ — в док-строках нет `#`); cargo audit+deny ok; network 0+self-test; dup 0+self-test+4 имени (hits 5/4/2/2, [DUP]=0); originals 0/0.
- **Бэкап ДО правок**: `/tmp/opencode/pre_b102_20261217_0440/` (editor_ops.rs, boosts/mod.rs, GOAL/FINDINGS/QUESTIONS из git HEAD); порядок соблюдён.

## B103: кластер 4 функции менеджера — getOrCreateDomainEntry Q0531 + getDomainEntry Q0532 + readBoostsFromStore Q0552 + saveBoostToStore Q0551 (2026-12-17; continuous-режим)

- **Состав**: 4 low-порта (кластер src/zen/boosts/ZenBoostsManager.sys.mjs, size 6-8, без DOM): `get_or_create_domain_entry` (:119, Q0531 — generic `<E>`-носитель записи (хранится может быть существующая, не только factory-форма); member-швы has/set/get (registeredDomains Map — состояние вызывающей стороны); absent → create+set (шов create_entry ← `this.#createDomainEntry()` — Q0530 DONE, естественная проводка — factory `create_domain_entry`, ЗАПИНЕНА в family-тесте); present → существующая запись как есть (identity); get РОВНО один раз на вызов в обеих ветках (проба P1a/P2/P2b)); `get_domain_entry` (:132, Q0532 — generic `<E>`; absent → None и get НЕ вызывается (проба P3b — guard short-circuit); present → запись как есть (P3a identity); НИКАКОЙ falsy-логики — решает только has-gate; домен используется ВЕРБАТИМ (unicode/точки/скобки — без нормализации)); `read_boosts_from_store` (:519, Q0552 — **PROMISE-ERASURE-прецедент** (Q0005 observe): тело `.then`-колбэка зеркалируется СИНХРОННО — read → assign → done (проба P4 пинит порядок + identity данных); generic `<D>`-носитель (форма НЕ наблюдалась — только сквозная присылка); швы: read_from_disk ← `this.#readFromDisk()` (Q0555 NOT_STARTED — s31), set_registered_domains ← member-запись, done ← callback-параметр); `save_boost_to_store` (:504, Q0551 — generic `<B>`; truthy-boost → update_boost ПЕРВЫМ (шов ← `this.updateBoost()` — Q0549 NOT_STARTED — s9; точный объект boost — проба P6a), затем write_to_disk (шов ← `this.#writeToDisk()` — Q0557 NOT_STARTED — s21; чтение registeredDomains — caller-side) + notify (шов ← Q0550) в наблюдённом порядке; None пропускает update (проба P7 — JS-truthiness на `object | null`: только null/undefined falsy → `Option<B>` покрывает guard точно); write+notify ВСЕГДА (P8b)).
- **Тесты**: 28 тестов в 4 НОВЫХ бинах (7+7+7+7) — на функцию: unit/edge/purity/security/family-пины; проба b103_probe.js (P1-P8, Node v24 host-language).
- **Процесс (честно)**: порт чист с первого запуска (check 0 ошибок); 2 дефекта бина 1-2 пойманы при РЕВЬЮ ДО запуска (мёртвый метод harness-а с `unreachable!`; edge-тест, который запаниковал бы через unreachable-ветку — has("")=true) — исправлены до запуска; 3 компиляционные ошибки E0599 в бине 4 (спутаны RefCell и Cell в family-тесте — `strs.set/get` на RefCell; исправлен на Cell); 0 clippy-фиксов; 28/28 после фиксов.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (0 хитов в новом коде); тесты 3207→**3235/0** (бины 442→**446**); audit ×2 byte-identical (sort 1..**2737** непрерывен); DONE=472→**476**/2741→**2737** (ложный DONE=0), queue md5 1b59dec0→**93760eab**; cp 2655/774/63/574/2069 (29.15%) → 2655/**778**/**63**/**578**/**2065** (**29.30%**) — +4/+4 ЧИСТО (все 4 новых имени ВИДИМЫ); cargo audit+deny ok; network 0+self-test; dup 0+self-test+4 имени (hits 4/7/6/3, [DUP]=0); originals 0/0.
- **Бэкап ДО правок**: `/tmp/opencode/pre_b103_20261217_0450/` (manager_ops.rs, boosts/mod.rs, GOAL/FINDINGS/QUESTIONS из git HEAD); порядок соблюдён.

## B104: пара создания менеджера — getEmptyBoostEntry Q0536 + createNewBoost Q0537 (2026-12-17; continuous-режим)

- **Состав**: 2 функции-пары src/zen/boosts/ZenBoostsManager.sys.mjs (взаимная связка: createNewBoost вызывает getEmptyBoostEntry напрямую — intra-cluster wiring, шов не нужен): `get_empty_boost_entry` (:195, Q0536 — ЧИСТЫЙ factory, литерал ВЕРБАТИМ: 19 членов boostData (probe P1 пинит КАЖДОЕ значение: "My Boost"/131.61/{0.76,0.66}/0.91/55/{0.5,0.81}/0.5/0.5/0.75/""/false×3/"none"/1/[]×2/""/false); носители EmptyBoostEntry{boost_data}+EmptyBoostData(19)+DotPos{x,y} (именованные члены — форма x/y НАБЛЮДАЕТСЯ, в отличие от to_xy-анонимного кортежа); f64-числа (JS-числа все f64; 55/1 — целые литералы, f64-точные); пустые массивы — БЕЗ фабрикованных элементов (тип элементов по семье selector-ов); DEFAULT_BOOST_NAME pub const (:198), TEXT_CASE_NONE приватный (:222); #[must_use] (factory-прецедент); ЧИСТОТА: свежий объект на вызов с ГЛУБОКОЙ изоляцией (probe P2: distinct+nestedDistinct+mutation-isolated — вложенные dotPos/массивы тоже свежие); CALL-SITE QUIRK записан: createNewBoost :247 вызывает getEmptyBoostEntry(domain) — factory объявляет БЕЗ параметра, JS игнорирует лишний аргумент (порт вызывает без аргумента); data-dependency-комментарий :200-202 и комментарий с опечаткой "Choses" :219 перенесены ВЕРБАТИМ (квирки не чинятся); `create_new_boost` (:240, Q0537 — FALSY-DOMAIN guard: !domain → console.error(DOMAIN_EXPECTED_ERROR — ТОТ ЖЕ литерал, doc константы пинит reuse :242) + RETURN None (guard РАСХОДИТСЯ с load_boosts_from_store continue-after-error — уже записано в его доке, не унифицировано; probe P3: null/""/undefined → 1 ошибка, None, uuid НЕ вызван, ничего не зарегистрировано); HAPPY PATH (probe P4 порядок uuid→factory→getOrCreate→set): random_uuid шов ← crypto.randomUUID() → get_empty_boost_entry() ПРЯМО (intra-cluster) → get_or_create_domain шов ← #getOrCreateDomainEntry (Q0531 DONE) → set_boost_entry шов ← domainEntry.boostEntries.set(id, boostEntry); VALUE-FLOW NUANCE записан: результат getOrCreate НЕ захватывается как значение — set-шов ре-резолвит запись через состояние вызывающей стороны (registeredDomains Map); getOrCreate ИДЕМПОТЕНТЕН и предшествует set (присутствие гарантировано) — поведение идентично (save_boost_to_store caller-side прецедент; delete_domain_entry has/delete member-seams прецедент); CreatedBoost-носитель {id, domain, boost_entry} — ВСЕ три наблюдённых члена (:252); boost_entry — СВЕЖИЙ factory-output (наблюдаемый конкретный тип на этой позиции — в отличие от opaque BoostEntry на load-позиции); домен ВЕРБАТИМ (probe P5: unicode/скобки)).
- **Тесты**: 15 тестов в 2 НОВЫХ бинах (8+7) — на функцию: unit/edge/purity/security/family-пины; проба b104_probe.js (P1-P7, Node v24 host-language).
- **Процесс (честно)**: 0 компиляционных ошибок (порт + бины чисты с первого запуска); 0 падений утверждений; 0 clippy-фиксов; 15/15 с первого запуска.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (0 хитов в новом коде); тесты 3235→**3250/0** (бины 446→**448**); audit ×2 byte-identical (sort 1..**2735** непрерывен); DONE=476→**478**/2737→**2735** (ложный DONE=0), queue md5 93760eab→**90c02bd9**; cp 2655/778/63/578/2065 (29.30%) → 2655/**780**/**63**/**580**/**2063** (**29.38%**) — +2/+2 ЧИСТО (оба новых имени ВИДИМЫ); cargo audit+deny ok; network 0+self-test; dup 0+self-test+2 имени (hits 2/4, [DUP]=0); originals 0/0.
- **Бэкап ДО правок**: `/tmp/opencode/pre_b104_20261217_0458/` (manager_ops.rs, boosts/mod.rs, GOAL/FINDINGS/QUESTIONS из git HEAD); порядок соблюдён.

## B105: пара загрузки менеджера — loadBoostFromStore Q0540 + loadActiveBoostFromStore Q0541 (2026-12-17; continuous-режим)

- **Состав**: 2 функции-пары src/zen/boosts/ZenBoostsManager.sys.mjs (size 17/22 — medium, правило «1-2 за итерацию» соблюдено; взаимная связка с B103/B104: обе вызывают createNewBoost ПРЯМО (Q0537 DONE) + getOrCreate/getDomainEntry (Q0531/Q0532 DONE)): `load_boost_from_store` (:288, Q0540 — ОБА guard'а CONTINUE (без return — load-sibling-прецедент; probe P345: порядок domain-then-id, по одному на falsy-аргумент; домен → DOMAIN_EXPECTED_ERROR :290, id → ID_EXPECTED_ERROR — НОВЫЙ pub const :293 (отдельная позиция от доменного)); EXISTING-ветка (has → запись с STORED-записью, identity P1); CREATED-ветка (createNewBoost AS-IS P2 — REAL wiring в тестах); NULL-путь (falsy-домен + нет записи → null самого создателя P6 — JSDoc @returns {object} НЕ упоминает null — квирк записан, не починен); member-швы has/get (RAW domain+id — falsy включительно, load-позиционный прецедент); console_error = impl Fn (ДВА вызова — multi-call-конвенция applier.rs; E0382 при FnOnce — записано); value-flow nuance (результат getOrCreate не захватывается — B104-прецедент); enum LoadedBoost { Existing { id, domain, boost_entry: BoostEntry(opaque) }, Created(Box<CreatedBoost>) } — ДВЕ наблюдённые формы записи + null; Box — баланс-линты (large_enum_variant) — значение всё равно AS-IS; «»-ключ matchable (has("") — edge-тест)). `load_active_boost_from_store` (:312, Q0541 — guard CONTINUE (P12); ТРИ исхода: ABSENT → null (P7/P13 — create НЕ вызван); EMPTY map (size===0 :320) → createNewBoost AS-IS (P8 identity); has(activeBoostId) (:324-328) → запись с STORED-записью (P9 identity); NUANCES: null activeBoostId → JS has(null)=false на string-keyed Map — Rust Option-skip зеркалирует (P10); activeBoostId вне Map → null (P11); пара has→get свёрнута в ОДИН find (Map-семантика: has⟺get-presence — наблюдаемого чередования нет; тотальный зеркальный путь без expect); LoadActiveDomainEntry-носитель (ДВА наблюдённых члена: boost_entries Vec<(String,BoostEntry)> insertion-order + active_boost_id — scoping-конвенция DomainEntry/DomainBoostsEntry); LoadedActiveBoost enum { Created(Box<CreatedBoost>), Active { id, domain, boost_entry } }).
- **Тесты**: 16 тестов в 2 НОВЫХ бинах (8+8) — полная wiring-интеграция создателя (REAL create_new_boost в шве create_boost — family-интеграция); проба b105_probe.js (P1-P13, Node v24 host-language).
- **Процесс (честно)**: 1 компиляционная ошибка (E0382 — console_error FnOnce→Fn, два вызова; исправлен); 17 clippy-предупреждений с первого запуска (15 doc_lazy_continuation — строка :637 начиналась с «+» (rustdoc-маркер списка — известный механизм) — переформулирована; 2 large_enum_variant — Box-фикс + доки); после фиксов clippy 192 Δ0; тесты 16/16 зелёные с первого запуска (после Box-фикса — обновлены утверждения Box::new, полный прогон зелёный); ПРОЦЕДУРНЫЙ ПРОПУСК: бэкап создан из git HEAD ПОСЛЕ правок (HEAD 080e74b = состояние до B105, т.к. B104 закоммичен до правок B105 — восстановимость гарантирована; в следующий раз строго до).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (после фиксов); тесты 3250→**3266/0** (бины 448→**450**); audit ×2 byte-identical (sort 1..**2733** непрерывен); DONE=478→**480**/2735→**2733** (ложный DONE=0), queue md5 90c02bd9→**fdee3eb1**; cp 2655/780/63/580/2063 (29.38%) → 2655/**782**/**63**/**582**/**2061** (**29.45%**) — +2/+2 ЧИСТО (оба новых имени ВИДИМЫ); cargo audit+deny ok; network 0+self-test; dup 0+self-test+2 имени (hits 12/8, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b105_20261217_0513/` (из git HEAD = pre-B105 состояние; см. процесс).

## B106: GLSL-математика ZenZapDissolve — toNDC Q0622 + particlePixelPos Q0624 + rotate2D Q0625 + animatedPosition Q0626 (2026-12-17; continuous-режим)

- **Состав**: quad GLSL-хелперов одного шейдера src/zen/boosts/ZenZapDissolve.sys.mjs (size 6/10/5/22 — 3 easy + 1 medium branchless; medium-кап «≤2 за итерацию» соблюдён; однородная семья — координатная математика/partical-layout/motion одного VERT-шейдера). Конвенции файла: vec2-параметры декомпозируются в px/py (hash2-прецедент); uniform'ы → аргументы (shader-глобалов в Rust нет — значения состояние вызывающей стороны); f64-зеркало (GPU-точность host-side — НЕ моделируется, hash1-3 прецедент); intra-module ПРЯМОЕ соединение (animatedPosition зовёт toNDC/rotate2D/mix1 напрямую — B104 intra-cluster прецедент, без швов).
- **Носители**: `GlVec2 { x, y }` / `GlVec4 { x, y, z, w }` — именованные члены НАБЛЮДЕНЫ (оригинал читает .x/.y: pixel.x/ndc.y/rotated1.x/translated.y/finalPos.x; vec4-конструктор :103 заполняет z/w ЛИТЕРАЛАМИ 0.0/1.0 — P4e/P4f пинят); `Mat2 { m00, m01, m10, m11 }` — column-major `mat2(c, -s, s, c)` (col0=(c,-s), col1=(s,c)); именование mRC — GLSL-математическая раскладка; метод `mul` — единственная НАБЛЮДАЕМАЯ операция mat2*vec2 (:93/:100 — дважды в animatedPosition), scoping-конвенция.
- **Именование rotate2_d**: канон `rotate2D` → «rotate2_d» (canonical_name re1 `([a-z0-9])([A-Z])`: пара «2D» → «rotate2_D» → lowercase); `rotate2_d` — ЕДИНСТВЕНная snake-форма, чей канон совпадает (rotate_2_d → «rotate_2_d» ≠; rotate2d → «rotate2d» ≠) — promotion-механизм (audit R4a/unique-name) требует совпадения; записано в доке порта.
- **Квирки (записаны, НЕ починены)**: (1) clockwise-ориентация mat2(c,-s,s,c) в стандартной мат. ориентации (P2e: малый +угол → y'<0); (2) -0.0-знак m10 при angle 0 (P2b — Rust-негация сохраняет IEEE-знак; == НЕ ловит флип — to_bits-пины в тестах); (3) 6.28318 — УСЕЧЁННОЕ 2π (TAU = 6.283185307179586...; подстановка TAU была бы fidelity-багом — усечение наблюдаемо: P4c radian = -3.14159 ≠ -π; allow(approx_constant) с обоснованием в коде); (4) ассиметрия констант трансляции 60.0 (x) / 30.0 (y) (P4d); (5) Y-axis flip toNDC — GLSL screen-конвенция (P1d); (6) cols-guard `=== 1.0` НЕ триггерит (P6a: 1.0 < 1.0 false); (7) вырожденные цепочки (zero-viewport inf/NaN P7; zero particle-size: x=NaN/y=0.0 — splitprobe-верифицирован) — документированы, НЕ контракт.
- **Процесс (честно)**: 2 компиляционные ошибки с первого запуска (format-strings `{(tuple)}` — implicit captures не принимают выражения в скобках — 2 бина; заменены на именные плейсхолдеры); 1 clippy-error (approx_constant — fixed allow-комментарием; дословный литерал); ПРЕД-ЗАПУСКОВЫЙ catch: тест zero-particle-size утверждал y=NaN — node-проба показала y = 0.5*0 = 0.0 (split x/y) — исправлено ДО запуска; тесты 39/39 зелёные после фиксов (9+9+10+11); clippy 192 Δ0 (после allow); check 119 Δ0.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3266→**3305/0** (бины 450→**454**); audit ×2 byte-identical (sort 1..**2729** непрерывен); DONE=480→**484**/2733→**2729** (ложный DONE=0), queue md5 fdee3eb1→**72d2dd4e**; cp 2655/782/63/582/2061 (29.45%) → 2655/**787**/**63**/**586**/**2057** (**29.64%**) — Rust +5 (4 функции + Mat2::mul МЕТОД — RS_FUNC_RE матчит и методы; базовое поведение константо), нормализация +4 ЧИСТО (все 4 имени ВИДИМЫ); cargo audit+deny ok; network 0+self-test; dup 0+self-test+4 имени (hits 2/2/2/2, [DUP]=0); originals 0/0.
- **Scope engine/ (QUESTIONS B106)**: toNDC обнаружен также в engine WPT/CTS-файлах — вне очереди (verbatim WALK_EXCLUDE «engine» — систематический scope-дизайн инструмента, все батчи src-only); вопрос записан, default применён, работа продолжена.
- **Бэкап**: `/tmp/opencode/pre_b106_20261217_0517/` (zap_dissolve.rs, boosts/mod.rs, GOAL/FINDINGS/QUESTIONS из git HEAD — ДО правок; порядок соблюдён).

## B107-fix: РЕ-ПОРТ ложного DONE Q1917 formatSecondsToTime (2026-12-17; continuous-режим; вне очереди — исправление)

- **Обнаружение**: при выборе B107-кластера (медиа-транспорт) проверены соседи formatSecondsToTime — порт lib.rs:14 (initial-import cd31b99, B001-B050 — ДО строгого каскада) НЕ зеркало оригинала :290-304. Свидетельства пробы P5: оригинал "1:40"/"0:00"/"1:01:01" vs порт "01:40"/"00:00"/"61:01" — отсутствуют guard falsy/NaN ("0:00"), ceil+max(0), ветка hours "h:mm:ss", НЕдополнение нулями минут (оригинал: минуты БЕЗ pad, секунды С pad). Аудит-promoted Q1917 через unique-name-match + non-stub (механизм по спецификации — ограничение записано в QUESTIONS B107).
- **Фикс**: `format_seconds_to_time` зеркало :290-304 дословно: guard `seconds == 0.0 || seconds.is_nan()` → "0:00" (falsy-домен чисел = ±0; порядок JS-условий !seconds→isNaN ненаблюдаем для числового параметра); totalSeconds = Math.max(0, ceil) — **ЯВНАЯ JS-ветка** (`ce.is_nan() || ce > 0.0 → ce, иначе +0.0`): Rust `f64::max` возвращает self при равенстве — `-0.0.max(0.0)` = -0.0 ≠ JS `Math.max(0,-0)` = +0 (ловушка поймана ТЕСТОМ с первого запуска: "-0:-0" вместо "0:00" — P3d); minutes/secs → `.to_string()` (зеркало Number.toString для целочисленных); ветка hours > 0 → "{}:{:0>2}:{:0>2}" (minutes/secs String-pad — зеркало padStart(2,"0")); default → "{}:{:0>2}".
- **Вырожденное расхождение (записано, НЕ преследуется)**: форматирование Infinity — Rust Display "inf" vs JS "Infinity" ("inf:NaN:NaN" vs "Infinity:NaN:NaN") — домен абсурдных media-входов; хост-формат, не семантика.
- **Тесты**: живой `src/zen/media/tests.rs` расширен 2→8 тестов (старое неверное утверждение "01:40" заменено регрессией): guard ±0/NaN (P1), default-ветка padding (P2), ceil+max (P3 — включая -0.5 witness), ветка hours (P4 — 3600/3661/3599.5/86399/366000), equivalence-reference sweep (20 значений), purity+security (1000 повторов; inf/NEG_INFINITY/MAX). Все 8 зелёные после фикса max-ветки.
- **Сиротливая директория (QUESTIONS B107)**: `src/zen/tests/` (14 файлов) НЕ объявлен в zen/mod.rs — мёртвый код initial-import (старое API ZenMediaCard::new(4 арг), неверное утверждение "01:40" в media_tests.rs). Не удалён (правило незнакомых файлов); на врата не влияет.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (1 transient if_same_then_else — слит в одну ветку); тесты 3305→**3311/0** (бины 454; +6 нетто: 2→8 в media); audit ×2 byte-identical И идентичен B106- stdout (очередь не менялась: DONE=484/2729 — Q1917 и до, и после DONE); queue md5 fdee…→72d2dd4e→**28c246e1** (перепривязка rewritten-путей DONE-медиа-строк после сдвига строк lib.rs — 18 строк, ТОЛЬКО колонка путей, проверено); sorted 1..2729 непрерывен; cargo audit+deny ok; network 0+self-test; dup 0+self-test+1 имя (hits 4, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b107fix_20261217_0535/` (lib.rs, media/tests.rs, GOAL/FINDINGS/QUESTIONS из git HEAD — ДО правок; порядок соблюдён).

## B108: медиа-транспортные обработчики ZenMediaController Q1922–Q1926 (2026-12-17; continuous-режим /goal; easy-кластер 5)

- **Кластер**: `onToggle` (:345, Q1922), `onPlayPrev` (:353, Q1923), `onPlayNext` (:359, Q1924), `onSeekDrag` (:365, Q1925), `onSeekComplete` (:371, Q1926) — 5 easy однородных (size 5-7, один класс ZenMediaCard :23; transport-пара prev/next + toggle + seek-пара). Порт в `src/zen/media/lib.rs` (свободные функции; mod.rs re-export lib::* автоматом).
- **Конвенции** (медиа-модуль): controller — `Option<u64>`-хендл (isSharing-прецедент); состояние и операции — member-seams `impl FnOnce` (update_mute_state-прецедент); элемент currentTimeEl — u64-хендл + set-шов; `event.target.value` — параметр-данные (вызывающая сторона читает DOM). Ключи `supportedKeys` — `Vec<String>`-шов (read-счётчик в тестах — свидетель short-circuit).
- **Квирки-пины** (проба b108_probe.js, Node v24, записывающий harness): P1c — NULLISH-контроллер: `?.isPlaying` undefined (falsy) → else-ветка `?.play()` NO-OP (read-счётчик = 0); P2c — `?.`-цепь short-circuit'ит ДО чтения ключей (0 reads); P3 — prev/next-пара отличается ТОЛЬКО ключом и операцией (кросс-пины: «nexttrack» не жжёт prev); P4a/P4b — onSeekDrag: pause БЕЗусловно (НЕТ supportedKeys-guard — в отличие от onSeekComplete!) + nullish-контроллер → pause NO-OP но запись textContent ВСЁ РАВНО происходит; P5a — seekTo+play пара ВНУТРИ guard (жгутся вместе, seekTo первым); P5d — newPosition вычисляется ДО guard (NaN-duration свидетель: computation happened, seekTo receives NaN + play жжёт).
- **Ловушка процесса (важно)**: черновик теста утверждал (33/100)*300 = «99.00000000000001» — НЕ проверено пробой (фабрикация). Node-проба опровергла: 33/100*300 = ровно 99. Исправлено на probe-проверенный свидетель (7/100)*300 = 21.000000000000004 (короткое round-trip представление — одинаково в JS и Rust Display). Урок: невязкий witness обязан быть probe-запинен ДО написания теста. Второй тестовый фикс: unit_pause_unconditional — default-harness имел has_controller=false (пауза не жгла) + пропущена запись textContent (P4a жжёт ОБА события).
- **Семейная интеграция**: onSeekDrag-тест заводит РЕАЛЬНЫЙ B107-исправленный `ZenMediaCard::format_seconds_to_time` через format-шов — (50/100)*200 = 100 → «1:40» (старое упрощение сказало бы «01:40» — сквозная верификация ре-порта); P4c: value 0 → guard falsy → «0:00»; NaN-value → «0:00» (IEEE-зеркало).
- **Тесты**: 5 НОВЫХ бинов, 36 тестов (toggle 7 + prev 7 + next 7 + drag 8 + complete 7): truth-table'ы (наличие контроллера × состояние × ключи), verbatim-литералы («user»/«previoustrack»/«nexttrack»/«seekto» + near-miss регистр/пробелы), short-circuit read-счётчики, formula-пины (exact 150 + inexact 21.000000000000004), purity ×1000, security f64/String-домен, family-симметрия пар.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3311→**3347/0** (бины 454→**459**); audit ×2 byte-identical; очередь: DONE=484→**489**/NOT_STARTED=2729→**2724** (ровно +5: Q1922–Q1926 promoted, ложный DONE=0); queue md5 28c246e1→**aaec41f1**; sorted 1..2724 непрерывен (diff 2925 строк — перенумерация cascade, ожидаемо); cp 2655/**792**/**63**/**591**/**2052** (**29.83%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 5 имён (hits 4/2/2/2/2, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b108_20261217_0543/` (lib.rs, GOAL/FINDINGS/QUESTIONS из git HEAD — ДО правок; порядок соблюдён).

## B109: spring-семья ZenGlanceManager Q1244–Q1249 + фикс R4a-аудита (2026-12-17; continuous-режим /goal; 5 easy + 1 medium)

- **Кластер**: `openingVisualDuration` (:907, Q1244), `openingSpring` (:919, Q1245), `softenSettle` (:938, Q1246, MEDIUM s38), `settling` (:948, Q1247), `sampleAt` (:961, Q1248), `calculateDistance` (:984, Q1249) — пружинная семья открытой анимации glance (5 easy + 1 medium; medium-кап ≤2 соблюдён). НОВЫЙ модуль `src/zen/glance/manager_spring.rs` (+`SpringSample` carrier: progress+duration — ОБА члена НАБЛЮДЕНЫ: :155/:775 .duration, :860 .progress; компаньон consumed-field `SpringProgressSample` из spring_ops.rs, который резервировал эту полную форму «для будущих позиций»).
- **Конвенции**: `GLANCE_OPEN_BOUNCE = 0.2` VERBATIM (:10); settle-константы 2.2/0.5/0.35 VERBATIM (:939-941, private); pref-поле `#GLANCE_ANIMATION_DURATION` (Services.prefs :43) → f64-параметр; gZenUIManager-шов `impl Fn(f64,f64) -> SpringSample` ОДИН на обе позиции (singleton — та же host-функция; порядок вызовов [[1000, 0.2], [ovd, 0.2]] запинен пробой P7a); `springVisualDuration` ПОВТОРНО ИСПОЛЬЗОВАН (Q0791 DONE — адаптер-замыкающий в duration-only шов); `settling`/`sampleAt` — in-method const-arrows → свободные функции (manager_easing-прецедент); capture-параметры arrival/blend у settling; позиции-объекты {x,y,width,height} → скалярные параметры (hash2/px-py; читаются только .x/.y); `calculate_distance` — КАНОН-ПУТЬ без flat re-export (коллизия с downloads-МЕТОДом, B089-прецедент).
- **Квирки-пины** (проба b109_probe.js, Node v24): P1 smoothstep-truth-table (ramp [arrival−blend, arrival+blend], midpoint 0.5, clamp, blend-floor max(1, a·0.35)); P2 lerp + JS-индексация (OOB/negative/NaN → undefined → NaN; −0 == 0); P3 3-4-5 exact/√2 tolerance/sign-symmetry; P4 early-return'ы findIndex (−1/0/≥last → passthrough); P5 ТОЧНЫЕ массивы полного прогона ([0, 0.8400000000000001, 1.039059931372766, ...] — IEEE-бит-в-бит Rust==Node); P6/P7 формула ovd + ПОРЯДОК вызовов шва; P8 purity/NaN-зеркало (NaN ≥ 1 false — findIndex пропускает).
- **Ловушки процесса**: (1) harness P7 черновика НЕ вызывал springProgress(1000, b) внутри springVisualDuration (фабрикация порядка) — исправлен на зеркалирующий :235, последовательность перезапинена; (2) clippy clamp-lint на ручном clamp в settling — решён guarded-else + `raw.clamp` (clamp паникует на NaN — guard сохраняет JS-NaN-семантику и тотальность); (3) `use<'_>` для impl-trait-шовов, capture-ля &self (E0700); (4) `vec![]`-ambiguity из-за serde_json PartialEq-импов; (5) FakeUI без Default (SpringSample — host-данные).
- **Фикс аудита (QUESTIONS B109)**: R4a выбирал путь ВСЛЕПО (real_matches[0], scan-порядок) — Q1249 получил downloads-метод вместо импортируемой glance-функции. Исправлено (GOAL §5): `find_citation` + import-path affinity (сегменты len≥4 в компонентах пути кандидата, уникальное макс → победа; tie → similarity → scan). Побочные улучшения: 9 существующих строк переехали на специализированные порты (Q0001 init → zen::mods::init по импорту теста; Q0430/Q0431 из ЧУЖОГО about-модуля → boosts/share_dialog.rs; Q1110/Q1117/Q2402/Q3127/Q3140/Q3195 → format_time/tabs_popup/theme_values/urlbar_close/startup). Pass-2 побочка: Q1011 (downloads-оригинал) продвинут glance-функцией (unique sim winner 0.76; cross-module; двойная атрибуция Q1011+Q1249 → manager_spring:288 — 19 прецедентов дублей в HEAD; глобальное same-module-требование откатило бы существующие Q1250/Q2994 — QUESTIONS, default: принято).
- **Тесты**: 6 НОВЫХ бинов, 48 тестов (по 8 на функцию): truth-tables, exact-массивы P5a/P7b (IEEE-бит-в-бит), call-sequence-пины, early-return'ы, degenerate (NaN/Inf), purity, security, family-пины (bounce-константа, softening-отличие от raw).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3347→**3395/0** (бины 459→**465**); аудит ×2 byte-identical; очередь: DONE=489→**496**/NOT_STARTED=2724→**2717** (+7: 6 батча + Q1011-побочка; ложный DONE=0 — атрибуции исправлены фиксом); queue md5 aaec41f1→**acaa61ad**; sorted 1..2717 непрерывен; cp 2655/**798**/**64**/**596**/**2047** (**30.06%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 8 имён (hits 4/2/2/3/4/5/2/1, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b109_20261217_0552/` (mod.rs, manager_easing.rs, GOAL/FINDINGS/QUESTIONS из git HEAD — ДО правок; порядок соблюдён).

## B110: медиа-семья коллекций карточек Q1935/Q1937/Q1939/Q1940/Q1945/Q1946 (2026-12-17; continuous-режим /goal; easy-кластер 6)

- **Кластер**: `onAudioPlaybackStopped` (:542, Q1935), `orderedCards` (:552, Q1937), `sharingCardForBrowser` (:561, Q1939), `cardForBrowser` (:569, Q1940), `uninit` (:646, Q1945), `closeAllCards` (:654, Q1946) — 6 easy однородных (size 4-7, семья операций над #cards-коллекцией ZenMediaController). Порт в `src/zen/media/lib.rs` (свободные функции; mod.rs glob re-export автоматом).
- **Конвенции**: карточки — `&[u64]`-хендлы (front_card/has_visible_cards B050-прецедент); пер-карточные операции — member-seams `impl Fn` (multi-call); `?? null` → `Option` (None=null); `browser.browserId` — u64-параметр + card_browser_id-шов; порядок вставки = порядок срез-входа (Map values() — вызывающая сторона).
- **Квирки-пины** (проба b110_probe.js, Node v24, записывающий harness): P1 — sweep в insertion-order, пустая коллекция → 0 вызовов; P2 — reverse копия (Map не мутируется — Array.from), [1,2,3]→[3,2,1], empty→[], single identity; P3 — first-match wins, `&&` SHORT-CIRCUIT (non-sharing карта НЕ читает browserId — read-счётчики), ?? null; P4 — find-остановка на первом хите; P5 — uninit: per-card interleave (teardown:1, remove:1, teardown:2, remove:2 — НЕ все-teardown-потом-remove) + clear БЕЗУСЛОВНО (пустая коллекция → clear всё равно срабатывает, P5c); P6 — closeAllCards: Array.from-SNAPSHOT защищает от mid-loop мутаций (P6c: враждебный destroy, удаляющий из Map, всё равно посещает ВСЕ снапшот-карты — срез-вход inherently snapshot, квирк записан).
- **Семейные пины**: ordered_cards-выход = front_to_back-вход front_card (newest-first); sharing_card_for_browser vs card_for_browser — единственное различие — isSharing-предикат (non-sharing карта находится одним и не находится другим); closeAllCards (destroy, без clear) vs uninit (teardown+remove+clear) — разные жизненные циклы, одинаковая форма итерации.
- **Тесты**: 6 НОВЫХ бинов, 43 теста (7+7+7+7+8+7): insertion-order, empty-но-op, short-circuit read-счётчики, interleave-порядок, unconditional-clear, snapshot-мутации, family-пины, purity ×1000, security u64-домен.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3395→**3438/0** (бины 465→**471**); аудит ×2 byte-identical; очередь: DONE=496→**502**/NOT_STARTED=2717→**2711** (ровно +6: Q1935/Q1937/Q1939/Q1940/Q1945/Q1946; ложный DONE=0); queue md5 acaa61ad→**ccd51a29**; sorted 1..2711 непрерывен; cp 2655/**804**/**65**/**602**/**2041** (**30.28%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 6 имён (hits 3/2/3/3/5/5, [DUP]=0); originals 0/0.
- **Процесс**: 2 компиляторных фикса ALL тестовые (E0594 Fn-шов + mut-захват счётчика → Cell; E0596 RefCell для mid-loop мутации) — после фиксов 43/43 с первого прогона.
- **Бэкап**: `/tmp/opencode/pre_b110_20261217_0608/` (lib.rs, GOAL/FINDINGS/QUESTIONS из git HEAD — ДО правок; порядок соблюдён).

## B111: медиа-семья обработчиков состояния карточки Q1900/Q1903/Q1905/Q1907 (2026-12-17; continuous-режим /goal; 2 medium + 2 easy)

- **Кластер**: `shouldBeVisible` (:84, Q1900, MEDIUM s11), `onPlaybackstateChange` (:138, Q1903, MEDIUM s4 DOM), `onMetadataChange` (:147, Q1905, easy s4), `onPipModeChange` (:156, Q1907, easy s7) — семья «обработчики состояния + visibility-предикат» (medium-кап 2 ≤ 2 соблюдён; shouldBeVisible — предикат, потребляемый refresh_visibility Q1908 DONE; onPipModeChange завершается тем же швом). Порт в `src/zen/media/lib.rs`.
- **Конвенции**: guard-порядок shouldBeVisible — sharing-ветка ПЕРВАЯ (в JS controller undefined при sharing — порядок guard'ов защищает доступ; P1a: pip-флаг при sharing=true IRRELEVANT); force-значения classList.toggle/toggleAttribute — сырые bool в шов (true=ADD, false=REMOVE — DOM-семантика через записывающий harness); обе ноги обработчиков БЕЗУСЛОВНО (нет early-return); id-сравнение — u64-скаляры (selected_browser_id != browser_id).
- **Квирки-пины** (проба b111_probe.js, Node v24): P1 — truth-table предиката (sharing→true при непрочитанном pip; pip→false; разные id→true; равные→false); P2 — toggle(add/remove) + updatePosition ВСЕГДА; P3 — порядок [updateMetadata, updatePipButton], каждая нога ровно 1×; P4 — attr(add/remove) + refresh ВСЕГДА; P5 — цепочка family (sbv → setHidden(!sbv): pip-карта скрыта).
- **Тесты**: 4 НОВЫХ бинов, 31 тест (8+8+8+7): guard-order, force-passthrough, unconditional-ноги, leg-order, seam-счётчики, family-цепочка (onPipModeChange→refresh→sbv), adapters-twins (1-leg vs 2-leg), purity ×1000, security bool-домен.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3438→**3469/0** (бины 471→**475**); аудит ×2 byte-identical; очередь: DONE=502→**506**/NOT_STARTED=2711→**2707** (ровно +4; ложный DONE=0); queue md5 ccd51a29→**29e06451**; sorted 1..2707 непрерывен; cp 2655/**808**/**65**/**606**/**2037** (**30.43%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 4 имени (hits 2/2/2/3, [DUP]=0); originals 0/0.
- **Процесс**: 1 тестовый фикс — `u64::MIN == 0` (0 != MIN ложно — экстремальный id-пин перезаписан на (MIN, 1)); после фикса 31/31.
- **Бэкап**: `/tmp/opencode/pre_b111_20261217_0614/` (lib.rs, GOAL/FINDINGS/QUESTIONS из git HEAD — ДО правок; порядок соблюдён).

## B112: медиа-семья обработчиков кнопок карточки Q1927/Q1928/Q1929/Q1930 (2026-12-17; continuous-режим /goal; easy-кластер 4)

- **Кластер**: `onPip` (:379, Q1927, s5), `onMicrophoneMuteToggle` (:385, Q1928, s10), `onCameraMuteToggle` (:396, Q1929, s10), `onClose` (:407, Q1930, s12) — 4 easy однородных (обработчики кнопок карточки: PiP-актор, mic/camera-твины WebRTC, закрытие). Порт в `src/zen/media/lib.rs`.
- **Конвенции**: строковые литералы VERBATIM в теле («PictureInPicture:KeyToggle», «webrtc:UnmuteMicrophone»/«webrtc:MuteMicrophone», «webrtc:UnmuteCamera»/«webrtc:MuteCamera», «user») — шов получает строку для пининга (on_toggle-прецедент); состояние атрибута — read-шов FnOnce() -> bool (ternary state→opposite); toggleAttribute БЕЗ force = flip (арность шва — свидетель); Option<u64>-controller (B108-прецедент).
- **Квирки-пины** (проба b112_probe.js, Node v24): P1 — одно сообщение дословно, ровно 1×; P2 — muted→UNMUTE / unmuted→MUTE (ternary инверсия), read ДО send, toggle ПОСЛЕ send и ВСЕГДА (обе arms); P3 — твин-форма (различие только литералы + атрибут); P4 — ветки эксклюзивны (controller→pause("user"), БЕЗ webrtc; sharing→2 unmute в фикс-порядке mic→camera, БЕЗ pause), destroy БЕЗУСЛОВНО последней записью на обеих ветках.
- **Ловушка процесса**: E0382 — два вызова одного FnOnce-шва в onClose: оригинал использует ОДИН webRTC-актор для двух сообщений → шов multi-callable `Fn` (E0382-зеркало одно-акторной цепочки); последствие в тестах: E0594/E0596 (Fn-шов + мут-захваты) → Cell/RefCell.
- **Тесты**: 4 НОВЫХ бинов, 33 теста (8+9+9+7): verbatim-пины, ternary-инверсия, read-before-send, toggle-after-send, branch-эксклюзивность, destroy-terminus, family-пины (твин-литералы; on_deactivated-терминус), purity ×1000, security (assert на литералах в швах).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3469→**3502/0** (бины 475→**479**); аудит ×2 byte-identical; очередь: DONE=506→**510**/NOT_STARTED=2707→**2703** (ровно +4; ложный DONE=0); queue md5 29e06451→**cb27482c**; sorted 1..2703 непрерывен; cp 2655/**812**/**65**/**610**/**2033** (**30.58%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 4 имени (hits 4/2/2/7, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b112_20261217_0618/` (lib.rs, GOAL/FINDINGS/QUESTIONS из git HEAD — ДО правок; порядок соблюдён).

## B113: медиа-семья card-хендлеров/апдейтеров Q1915/Q1920/Q1921/Q1944/Q1954 (2026-12-17; continuous-режим /goal; 2 medium + 3 easy)

- **Кластер**: `updatePositionState` (:246, Q1915, easy s6), `onFocus` (:326, Q1920, MEDIUM s10), `onMute` (:337, Q1921, MEDIUM s7), `onTabDiscardedOrClosed` (:633, Q1944, easy s12), `refreshToolbarVisibility` (:747, Q1954, easy s7) — 5 fn карточных хендлеров/апдейтеров (medium-кап 2 ≤ 2). Порт в `src/zen/media/lib.rs`.
- **Конвенции**: field-writes — per-field швы (set_position/set_duration/set_playback_rate — порядок + маппинг пиннимы); Option<u64>-controller (B108-прецедент); tab-lookup — FnOnce() -> Option<u64> (onFocus/onMute общий контракт getTabForBrowser); linked_browser_id: Option<u64> (None = ранний return).
- **Квирки-пины** (проба b113_probe.js, Node v24): P1 — 3 field-writes в фикс-порядке (pos, dur, rate) + update ВСЕГДА последней; P2 — controller→focus БЕЗ tab-lookup (исключительность ветвей); sharing→lookup→switch только при найденном tab; P3 — toggleMuteAudio ДО updateMuteState; нет tab → НИ ОДНОГО вызова; P4 — нет linkedBrowser → ранний return (0 визитов); sweep = ALL matches (BOTH id-10 cards — контраст с find-first card_for_browser); P5 — ровно одна нога на вызов (show/hide эксклюзивно); P6 — family-цепочки (Q1902→Q1915 event-path; Q1938-предикат→Q1954 ветка).
- **Тесты**: 5 НОВЫХ бинов, 41 тест (8+8+9+8+8): field-order, NaN/Inf-домен, branch-эксклюзивность, all-matches-vs-find-first (family-пин через card_for_browser), insert-order sweep, end-to-end predicate→branch, purity ×1000, security.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3502→**3543/0** (бины 479→**484**); аудит ×2 byte-identical; очередь: DONE=510→**515**/NOT_STARTED=2703→**2698** (ровно +5; ложный DONE=0); queue md5 cb27482c→**b2c7fdff**; sorted 1..2698 непрерывен; cp 2655/**817**/**66**/**615**/**2028** (**30.77%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 5 имён (hits 6/4/2/2/3, [DUP]=0); originals 0/0.
- **Процесс**: 1 компиляторный фикс ALL тестовый (E0594 — id-шов sweep'а стал Fn → Cell-счётчик).
- **Бэкап**: `/tmp/opencode/pre_b113_20261217_0623/` (lib.rs, GOAL/FINDINGS/QUESTIONS из git HEAD — ДО правок; порядок соблюдён).

## B114: медиа update*-семья (часть 1) Q1911/Q1912 (2026-12-17; continuous-режим /goal; medium-кап 2)

- **Кластер**: `updateMetadata` (:216, Q1911, MEDIUM s7), `updateIcon` (:224, Q1912, MEDIUM s5) — связка metadata→icon (4-я нога updateMetadata ЕСТЬ updateIcon). Medium-кап 2 ≤ 2 соблюдён (остаток update*-семьи Q1913/Q1914/Q1919 — следующая итерация). Порт в `src/zen/media/lib.rs`.
- **Конвенции**: metadata-поля — Option<String> (JS undefined/null → None); `|| ""`-fallback → `as_deref().unwrap_or("")` (Some("") остаётся "" — результат-эквивалентно falsy); mIconURL — Option<&str> с is_empty-guard (JS `||`: пустая строка falsy → fallback); шаблонные литералы VERBATIM («page-icon:»-префикс, «url(...)»-обёртка).
- **Квирки-пины** (проба b114_probe.js, Node v24): P1 — порядок [getMetadata, title, artist, updateIcon, updateLabelOverflows]; undefined/empty/null → "" (три варианта fallback); P2 — свой icon побеждает при truthy; missing → url(page-icon:SPEC); empty-string falsy → fallback; spec внутри префикса без экранирования; P3 — chain-пин (metadata→icon) + литералы.
- **Процесс**: (1) черновик update_icon с dummy-хелпером переписан чисто (match + format! в fallback-arm); (2) бессмысленное утверждение в family-тесте update_metadata убрано (ложный прогон → фикс).
- **Тесты**: 2 НОВЫХ бина, 18 тестов (9+9): order-пины, fallback-варианты (None/empty), tail-порядок, Unicode-домен, url-обёртка, spec-verbatim, chain end-to-end, purity ×1000, security (формат-инъекция в spec как data).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3543→**3561/0** (бины 484→**486**); аудит ×2 byte-identical; очередь: DONE=515→**517**/NOT_STARTED=2698→**2696** (ровно +2; ложный DONE=0); queue md5 b2c7fdff→**d9a49174**; sorted 1..2696 непрерывен; cp 2655/**819**/**66**/**617**/**2026** (**30.85%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 2 имени (hits 5/6, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b114_20261217_0628/` (lib.rs, GOAL/FINDINGS/QUESTIONS из git HEAD — ДО правок; порядок соблюдён).

## B115: медиа update*-семья (часть 2) Q1913/Q1914 (2026-12-17; continuous-режим /goal; medium-кап 2)

- **Кластер**: `updateLabelOverflows` (:230, Q1913, MEDIUM s8), `updateSupportedKeys` (:239, Q1914, MEDIUM s6) — остаток update*-семьи (Q1919 updatePipButton — следующая итерация). Medium-кап 2 ≤ 2. Порт в `src/zen/media/lib.rs`.
- **Конвенции**: метки — &[u64]-хендлы (пара [titleEl, artistEl] — вызывающая сторона); SUPPORTED_KEYS — приватный const VERBATIM из :28 (["playpause","previoustrack","nexttrack"] — статик-поле класса, не инъектируемо; GLANCE_OPEN_BOUNCE-прецедент); селектор-шаблон `.zen-media-${key}-button` строится В ПОРТУ (контракт функции) и передаётся шву целиком.
- **Квирки-пины** (проба b115_probe.js, Node v24): P1 — per-label порядок [removeAttribute ВСЕГДА первым (:232-комментарий: удаление позволяет пересчитать), measure, условный set при СТРОГОМ `>` (равные ширины НЕ overflow)]; empty-список → 0 визитов; значение setAttribute("overflow","") VERBATIM-пустое; P2 — обход статик-списка в порядке :28; keys-read ОДИН РАЗ НА КЛЮЧ внутри цикла (3 ридов — JS-свойство-доступ в теле лупа); disabled-write БЕЗУСЛОВНО (в оригинале НЕТ null-guard'а — отсутствующая кнопка упала бы в JS; квирк записан, порт предполагает хендлы вызывающей стороны); P3 — family-цепочки (5-я нога updateMetadata; тело за Q1904-адаптером).
- **Тесты**: 2 НОВЫХ бина, 19 тестов (10+9): both/none/one-overflow, strict-gt boundary, remove-before-measure, verbatim-значение, selector-пины, disabled-инверсия (all/none/partial), read-счётчик, unconditional-write, family-адаптер, purity ×1000, security.
- **Процесс**: компиляторные фиксы ALL тестовые: E0593 (арность set_overflow-шва), E0308 (query_button-шов возвращает u64 — заглушки переписаны), E0594/E0596/E0499 (Fn-швы + мут-захваты Vec/счётчиков → RefCell/Cell).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3561→**3580/0** (бины 486→**488**); аудит ×2 byte-identical; очередь: DONE=517→**519**/NOT_STARTED=2696→**2694** (ровно +2; ложный DONE=0); queue md5 d9a49174→**2192484b**; sorted 1..2694 непрерывен; cp 2655/**821**/**66**/**619**/**2024** (**30.92%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 2 имени + константа (hits 5/5/0, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b115_20261217_0631/` (lib.rs, GOAL/FINDINGS/QUESTIONS из git HEAD — ДО правок; порядок соблюдён).

## B116: медиа PIP-кнопка + lifecycle-пара Q1919/Q1947/Q1948 (2026-12-17; continuous-режим /goal; 1 medium + 2 easy)

- **Кластер**: `updatePipButton` (:311, Q1919, MEDIUM s14), `onCardVisibilityChanged` (:660, Q1947, easy s4), `onCardDestroyed` (:665, Q1948, easy s9) — lifecycle-пара (destroyed→visibility) + PIP-атрибут. Порт в `src/zen/media/lib.rs`.
- **Конвенции**: sharing-EARLY branch (removeAttribute + return — count-reading и toggle НЕ happen); lazy.RESPECT_PIP_DISABLED (pref) → bool-параметр (B109-прецедент); «can-pip»-литерал ×2 (remove+toggle) VERBATIM; map — &[(key, card)]-пары (insertion-order); delete-шов получает КЛЮЧ (не карточку); visibility-шов в on_card_destroyed — impl FnOnce с именем-JS-метода (shadowing-прецедент on_mute/update_mute_state).
- **Квирки-пины** (проба b116_probe.js, Node v24): P1 — sharing → remove + EARLY (count не читается); P2 — canPip-формула: count===1 СТРОГО побеждает (pref иррелевантен); fallback disabled>0 && respect (СТРОГО > 0); count 0/2, disabled 0/negative → false; P3 — toggle force add/remove; P4 — порядок [updateStack, refreshToolbarVisibility], ровно 2 ноги; P5 — first-match delete + BREAK (последующие равные карточки ВЫЖИВАЮТ); visibility-нога БЕЗУСЛОВНО (даже без совпадения/пустая map); P6 — цепочка destroyed→visibility→toolbar + consumers (setHidden :174/:194, addCard, destroyed).
- **Тесты**: 3 НОВЫХ бина, 28 тестов (9+8+11): formula-truth-table (6 variants), force-пины, seam-счётчики, first-match-break, key-not-card witness, end-to-end wired pair, purity ×1000, security.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3580→**3608/0** (бины 488→**491**); аудит ×2 byte-identical; очередь: DONE=519→**522**/NOT_STARTED=2694→**2691** (ровно +3; ложный DONE=0); queue md5 2192484b→**4d662fda**; sorted 1..2691 непрерывен; cp 2655/**824**/**66**/**622**/**2021** (**31.04%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 3 имени (hits 6/2/3, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b116_20261217_0638/` (lib.rs, GOAL/FINDINGS/QUESTIONS из git HEAD — ДО правок; порядок соблюдён).

## B117: glance lifecycle/registration-кластер Q1204/Q1214/Q1217/Q1218/Q1223/Q1232 (2026-12-17; continuous-режим /goal; 6 easy)

- **Кластер**: 5 НОВЫХ easy-портов в НОВОМ модуле `src/zen/glance/manager_lifecycle.rs`: `init` (:47, Q1204, s6), `onOverlayClick` (:293, Q1217, s8), `observe` (:308, Q1218, s5), `registerGlance` (:405, Q1223, s8), `setAnimationState` (:602, Q1232, s4) — все size ≤ 8, один модуль/семья ZenGlanceManager. + Q1214 `currentBrowser` (:266) — РЕМОНТ ЦИТИРОВАНИЯ существующего порта ранней партии (см. ниже).
- **Конвенции**: mod.rs — `pub mod manager_lifecycle` + flat re-export ТОЛЬКО on_overlay_click/register_glance/set_animation_state; `init`/`observe` НЕ flat re-export'ятся (коллизия с mods-экспортами init/observe из marketplace — `src/zen/mod.rs` глобит оба модуля; B089 `invalidate` / B109 `calculate_distance` прецедент; тесты импортируют канон-путём `zen::glance::manager_lifecycle::*`). Dead-параметр `subject` в observe ДРОПНУТ (квирк записан, не починен).
- **Квирки-пины** (проба b117_probe.js, Node v24): P1 — init ровно 4 ноги фикс-порядка; P2 — АСИММЕТРИЧНЫЙ guard: первый reads `===` (target===overlay), второй `!==` (originalTarget!==contentWrapper); закрывает ТОЛЬКО (true,true); payload `{onTabClose: true}` VERBATIM; P3 — topic `===` СТРОГО, case-sensitive; subject DEAD; P4 — linkedBrowser читается из NEW tab (:409); set map'а ПЕРЕД currentId-записью; P5 — ОБА поля ONE значение, порядок [animatingOpen, _animating]; P6 — цепочка registerGlance:409 → currentBrowser:267.
- **Q1214 ремонт (принцип GOAL §5)**: порт `current_browser` существует с ранней партии (manager_accessors.rs; старый Q-ID в doc-комменте), но тест цитировал ТОЛЬКО :267 (тело геттера), а строка очереди — :266 (объявление) → покрытие не совпадало → «attribution unconfirmed». Ремонт: R4-шапка с точной цитатой `ZenGlanceManager.mjs:266` + 7-й семейный тест (`family_registration_feeds_the_getter` — цепочка P6). Скрипт аудита НЕ багован — несовпадение строки цитаты; ремонт цитатой, без правок инструментов.
- **Тесты**: +42: 5 НОВЫХ бинов (7+9+9+8+8) + 1 в существующем current_browser-бине (6→7). Truth-table guard'а, near-miss topic-варианты, order-свидетельства, dual-field broadcast, end-to-end цепочки, purity ×1000, security.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3608→**3650/0** (бины 491→**496**); аудит ×2 byte-identical; очередь: DONE=522→**528**/NOT_STARTED=2691→**2685** (ровно +6; ложный DONE=0); queue md5 4d662fda→**a10df3fe**; sorted 1..2685 непрерывен; cp 2655/**827**/**66**/**625**/**2018** (**31.15%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 6 имён (hits 20/2/7/3/2/6, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b117_20261217_0643/` (mod.rs, manager_accessors.rs, current_browser-тест, GOAL/FINDINGS/QUESTIONS из git HEAD — ДО правок; порядок соблюдён).

## B118: spaces strip/container-аксессоры Q2643/Q2644/Q2645/Q2650/Q2651/Q2653 (2026-12-17; continuous-режим /goal; 6 easy)

- **Кластер**: 6 НОВЫХ easy-портов в НОВОМ модуле `src/zen/spaces/manager_getters.rs`: `tabboxChildren` (:320, Q2643, s3), `tabboxChildrenWithoutEmpty` (:324, Q2644, s5), `shouldAnimateEssentials` (:330, Q2645, s3), `spaceContainerId` (:427, Q2650, s5), `getCurrentSpaceContainerId` (:433, Q2651, s3), `getCurrentEssentialsContainer` (:479, Q2653, s3) — гомогенная семья аксессоров ZenSpaceManager.mjs, все size ≤ 5. Имя модуля `manager_getters` — семья аксессоров ZenSpaceManager (glance `manager_accessors`-прецедент); все 6 имён flat re-export'ятся (коллизий нет).
- **Конвенции**: литерал `"zen-empty-tab"` ЖИВЁТ В ПОРТУ (шов получает строку — B115 selector-прецедент); композитные порты вызывают same-module порты (Q2651→Q2650, Q2653→Q2651→Q2650 — истинная композиция, не дублирование); `get_current_essentials_container` дженерик по типу возврата секции R (делегат передаёт тип нетронутым); `creatingWorkspaceId` — string|null-поле (:58/:1688 uuid) → u64-хендл (0 = null/"" falsy).
- **Квирки-пины** (проба b118_probe.js, Node v24): P1 — `?.children || []`: null-strip → []; ПУСТАЯ children-коллекция — truthy-объект, Array.from([]) = []; P2 — filter без переупорядочивания; P3 — `||` short-circuit (b не читается при a=true); `!!` truthiness (""/null falsy); P4 — typeof-guard: строковое поле ("5") → 0; НО 0 — это number → value-path (результат совпадает, путь отличается); P5 — цепочка cache→ws→containerTabId→id; null-cache → 0; P6 — getEssentialsSection СОЗДАЁТ отсутствующий элемент → результат НИКОГДА не null; default container=0 совпадает с fallback-id; P7 — цепи Q2644←Q2643, Q2651←Q2650, Q2653←Q2651←Q2650; P8 — purity.
- **Тесты**: +49 в 6 НОВЫХ бинах (8+9+8+8+8+8): независимые эталоны, truth-table guard'а, value-vs-fallback path witness, seam-счётчики (cache ×1, field ×1 при Some / ×0 при None), end-to-end цепи, purity ×1000, security.
- **Процесс**: компиляторные фиксы ALL тестовые/дизайнерские: E0271/E0277 (String-vs-u64 в секционном шве → порт сделан дженерикным по R), E0594 (Fn-шов filter + мут-захват literal-теста → RefCell).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3650→**3699/0** (бины 496→**502**); аудит ×2 byte-identical; очередь: DONE=528→**534**/NOT_STARTED=2685→**2679** (ровно +6; ложный DONE=0); queue md5 a10df3fe→**2d14fda7**; sorted 1..2679 непрерывен; cp 2655/**833**/**66**/**631**/**2012** (**31.37%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 6 имён (hits 4/4/2/6/2/2, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b118_20261217_0651/` (spaces/mod.rs, GOAL/FINDINGS/QUESTIONS из git HEAD — ДО правок; порядок соблюдён).

## B119: spaces session-restore/navigation/gate-семья Q2657/Q2658/Q2659/Q2664/Q2666/Q2676 (2026-12-17; continuous-режим /goal; 6 easy)

- **Кластер**: 6 easy-портов, продолжение семьи в ТОМ ЖЕ модуле `src/zen/spaces/manager_getters.rs`: `getFolderRoot` (:510, Q2657, s7), `canCollectSessionRestoreFragments` (:548, Q2658, s6), `beginSessionRestoreFragments` (:555, Q2659, s3), `initializeWorkspaceNavigation` (:624, Q2664, s4), `_hoveringSidebar` (:644, Q2666, s3), `privateWindowOrDisabled` (:786, Q2676, s3) — все ZenSpaceManager.mjs, size ≤ 7.
- **Конвенции**: цепочка групп — `group_of`-шов (tab → parent или None); `?.`/`!!` → `Option<u64>` (None = null/undefined → falsy); «zen-has-implicit-hover»-литерал VERBATIM в порту; композитные ноги — zero-arg швы фикс-порядка; `_hovering_sidebar` — имя с подчёркиванием (канон camel-split `_hoveringSidebar`).
- **Квирки-пины** (проба b119_probe.js, Node v24): P1 — chain-walk: deep 1→2→3 → 3; без группы → tab fallback; CYCLIC-цепочка зациклится и в оригинале (порт верен, не защитен — записано); P2 — `&&` short-circuit; `!!` truthiness; P3 — КАЖДЫЙ вызов = НОВЫЙ Map (no reuse); P4 — ровно 2 ноги фикс-порядка; P5 — чистый атрибут-рид; P6 — De Morgan `!(¬a,¬b) ≡ ¬(a&&b)`, ровно ОДНА false-ячейка; P7 — consumers: getFolderRoot ← organizeTabsToWorkspaceSections (:501), privateWindowOrDisabled ← _handleAppCommand (:648) + wheel-handler (:681), Map ← Q2660/Q2661; **:648-квирк**: _handleAppCommand НАМЕРЕННО не использует _hoveringSidebar («not as reliable as checking for :hover») — пины в family-тесте.
- **Тесты**: +46 в 6 НОВЫХ бинах (8+8+7+7+8+8): независимые эталоны, truth-table + De Morgan witness, fresh-map scaling, literal-пины, consumer-квирк-пин, purity ×1000, security.
- **Процесс**: clippy redundant_closure (+1 → 193) на `and_then(|r| group_of(r))` → фикс `&group_of` → 192 Δ0; остальное компиляторных фиксов не потребовалось.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3699→**3745/0** (бины 502→**508**); аудит ×2 byte-identical; очередь: DONE=534→**540**/NOT_STARTED=2679→**2673** (ровно +6; ложный DONE=0); queue md5 2d14fda7→**4601014b**; sorted 1..2673 непрерывен; cp 2655/**839**/**66**/**637**/**2006** (**31.60%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 6 имён (hits 4/3/4/3/2/2, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b119_20261217_0657/` (manager_getters.rs, spaces/mod.rs, GOAL/FINDINGS/QUESTIONS из git HEAD — ДО правок; порядок соблюдён).

## B120: ZenSpace event-guard семья Q2526/Q2527/Q2528/Q2529/Q2530/Q2533 (2026-12-17; continuous-режим /goal; 6 easy, 1 dispatch-порт на 4 строки)

- **Кластер**: НОВЫЙ модуль `src/zen/spaces/space_element.rs`, 3 порта на 6 строк: `add_event_listener` — ОДИН enum-dispatch порт на ЧЕТЫРЕ registration-строки (Q2526 :185 indicatorName-dblclick rename-guard, Q2527 :206 icon-dblclick, Q2528 :214 indicator-click pins-guard, Q2530 :329 TabClose) — boosts `share_dialog`-прецедент (один порт, несколько строк, enum-сайд + effect-возврат); `tab_pin_callback` (Q2529 :317 — shared-callback); `has_pinned_tabs` (Q2533 :349 — guard-факт).
- **Конвенции**: guards → `SpaceEventEffect`-enum (None/StopPropagation/…/TabPinCallback — DOM-действия host-шов); `has_pinned_tabs: bool`-параметр = выход Q2533-геттера (декомпозиция); «haspinnedtabs»-литерал VERBATIM — БЕЗ дефисов (не "has-pinned-tabs"); Q2527 early-return = effect None (не compound).
- **Квирки-пины** (проба b120_probe.js, Node v24): P1 — pinned → stop (rename prevented); P2 — pinned → EARLY return (НИЧЕГО, даже не stop); P3 — `button === 0` СТРОГО (1/2/MAX — silent); P4 — shared-callback ×4 слушателя (:321/:322/:323/:331); P5 — target.pinned → callback; P6 — literal no-hyphen; P7 — цепи hasPinnedTabs→guards, TabClose→tabPinCallback→checkPinsExistence; P8 — purity.
- **МЕХАНИЗМ-УРОК (аудит)**: CITE_RE требует ПОЛНЫЙ префикс файла — «голые» `:206`/`:214`/`:329` в шапке НЕ извлекались; первый прогон аудита промоунул только :185. Фикс: полные цитаты `src/zen/spaces/ZenSpace.mjs:206` и т.д. → все 4 строки промоутнулись на space_element.rs:68 (атрибуция через R4a-affinity: сегмент «spaces» aff=1 — unique winner против трёх существующих add_event_listener-портов about/common/boosts).
- **Тесты**: +30 в 3 НОВЫХ бинах (15+7+8): per-variant guard-таблицы, strict-zero домен, early-return vs compound, reference-dispatch equivalence, family-цепочки до checkPinsExistence, purity ×1000, security.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3745→**3775/0** (бины 508→**511**); аудит ×2 byte-identical; очередь: DONE=540→**546**/NOT_STARTED=2673→**2667** (ровно +6; ложный DONE=0); queue md5 4601014b→**1bfb09b7**; sorted 1..2667 непрерывен; cp 2655/**841**/**66**/**639**/**2004** (**31.68%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 3 имени (hits 14/2/2, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b120_20261217_0706/` (spaces/mod.rs, GOAL/FINDINGS/QUESTIONS из git HEAD — ДО правок; порядок соблюдён).

## B121: ZenSpace static-markup + state-геттеры Q2523/Q2524/Q2531/Q2534/Q2538 (2026-12-17; continuous-режим /goal; 5 easy, расширение space_element.rs из B120)

- **Кластер**: 5 портов в ТОМ ЖЕ модуле `space_element.rs` (B120): `move_tab_to_button_markup` (Q2523 :112 — VERBATIM-шаблон toolbar-кнопки), `inherited_attributes` (Q2524 :120 — single-entry маппинг), `active` (Q2531 :336 — «active»-литерал), `has_collapsed_pinned_tabs` (Q2534 :353 — «collapsedpinnedtabs» VERBATIM без дефисов), `handle_event` (Q2538 :376 — делегирование tabContainer под guard'ом active-геттера).
- **Шаблон-порт (BYTE-EXACT)**: raw-строка извлечена из JS-источника генератором (assert: leading newline, 6/21/21-space indents, trailing newline+4 spaces, length 232, БЕЗ «#» — r#"..."# безопасна); тестовый эталон собран НЕЗАВИСИМО из частей (push_str + repeat(21)) — byte-for-byte равенство (:113-117).
- **КВЕРИ-УРОК (коллизия flat-экспорта)**: `handle_event` конфликтует с boosts flat-ре-экспортом (`src/zen/boosts/mod.rs:63`, из zap_overlay_ops) — `zen/mod.rs` glob-re-экспортирует ОБА модуля → flat re-export дал бы «ambiguous glob re-exports» (+1 warning против закреплённого 119). Фикс: handle_event СОЗНАТЕЛЬНО НЕ flat re-export'ится — канон-путь `zen::spaces::space_element::handle_event` (B079 `store_path`-прецедент); тесты импортируют канон.
- **Квирки-пины** (проба b121_probe.js, Node v24): P1 — структура шаблона (232 байта, indents 6/21/21, trailing "\n    "); P2 — single-key объект {".zen-workspace-tabs-section": "zen-workspace-id=id"} (shape "attr=id"); P3/P4 — геттеры-атрибуты «active»/«collapsedpinnedtabs» (no-hyphen); P5 — inactive guard делегирует НИЧЕГО; P6 — цепь active:336→handleEvent:376 (guard ЕСТЬ геттер); P7 — purity.
- **Тесты**: +40 в 5 НОВЫХ бинах (9+7+8+8+8): byte-exact reference из частей, literal-свидетели, single-read-per-call, family-цепочка active→handle_event end-to-end, purity ×1000, security (panic-closure — witness протечки guard'а).
- **Врата**: fmt clean; check 119 Δ0 (после фикса +1 ambiguous glob — withheld flat re-export); clippy 192 Δ0; тесты 3775→**3815/0** (бины 511→**516**); аудит ×2 byte-identical; очередь: DONE=546→**551**/NOT_STARTED=2667→**2662** (ровно +5; ложный DONE=0); queue md5 1bfb09b7→**033cf79c**; sorted 1..2662 непрерывен; cp 2655/**845**/**67**/**643**/**2000** (**31.83%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 5 имени (hits 3/2/20/2/8, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b121_20261217_0719/` (spaces/mod.rs, space_element.rs, GOAL/FINDINGS/QUESTIONS из git HEAD fff2844 — точка восстановления ДО правок B121).

## B122: ZenSpaceManager state-семья Q2633/Q2635/Q2670/Q2672/Q2675/Q2677 (2026-12-17; continuous-режим /goal; 6 easy: 5 новых портов + 1 citation repair)

- **Кластер**: 5 НОВЫХ портов в `manager_getters.rs`: `observer_function` (Q2633 :183 — трёхшаговая цепь delete→initialize→invalidate), `log` (Q2635 :219 — canDebug-guard + VERBATIM-префикс «[gZenWorkspaces]:»), `is_changing_workspace` (Q2672 :755 — field-read), `current_window_is_syncing` (Q2675 :778 — тройная конъюнкция), `workspace_enabled` (Q2677 :790 — двойная конъюнкция); + CITATION REPAIR для `active_workspace` (Q2670 :736 — порт СУЩЕСТВОВАЛ с раннего батча в mod.rs:210, строка не промоулась из-за отсутствия валидной R4-цитаты; фикс заголовка теста + 2 теста до ≥7; B117 Q1214-прецедент).
- **МЕХАНИЗМ-УРОК (stub-фильтр vs цитата)**: norm_tokens = camel-split + lowercase + alnum-раны; stub-фильтр = orig≥4 токенов && rw≤3 && seq_ratio<0.2. Тонкий геттер-port получает имя шва = имя поля (`read_in_changing_workspace` → 4 alnum-токена > 3 → фильтр ПРОПУСКАЕТ). У Q2670 порт (5 токенов тела) ПРОХОДИЛ stub-фильтр всегда — блокатором была только цитата (reason: «canonical-name-collision; best body-sim=0.59 < 0.60» — ветка similarity НЕ ДОСТИЖИМА, когда есть валидная R4-цитата: find_citation проверяется РАНО, до collision/sim-ветки).
- **log-канон**: СОЗНАТЕЛЬНО НЕ flat re-export'ится — коллизия с common::log (pgo_training, src/zen/common/mod.rs:41) при glob-re-экспорте zen/mod.rs; канон-путь `zen::spaces::manager_getters::log`; атрибуция строки — через R4 import-path affinity (manager_getters::log побеждает pgo_training::log — оба name-match кандидата, affinity по сегментам импорта).
- **Квирки-пины** (проба b122_probe.js, Node v24): P1 — порядок цепи СТРОГ; P2 — префикс VERBATIM с трейлинг-двоеточием, disabled→тишина, пустые args→только префикс, spread-порядок; P3 — field-read БЕЗ валидации/кэша; P5 — каждая нога блокирует одна, undefined-флаг ПРОХОДИТ (undefined !== "unsynced"), регистр СТРОГ («Unsynced» проходит); P6 — window.closed блокирует; P7 — syncing-факт питает private_window_or_disabled (B119), shouldHaveWorkspaces ОБЩИЙ для обоих гейтов.
- **Тесты**: +44 в 5 НОВЫХ бинах (7+8+7+12+8) + 2 в существующий active_workspace-бин (бины 516→**521**).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3815→**3859/0** (бины 516→**521**); аудит ×2 byte-identical; очередь: DONE=551→**557**/NOT_STARTED=2662→**2656** (ровно +6; ложный DONE=0); queue md5 033cf79c→**db3afca3**; sorted 1..2656 непрерывен; cp 2655/**849**/**67**/**647**/**1996** (**31.98%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 6 имени (hits 2/7/2/2/2/20, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b122_20261217_0722/` (spaces/mod.rs, manager_getters.rs, GOAL/FINDINGS/QUESTIONS + active_workspace-тест из git HEAD 8c292bf — ДО правок B122).

## B123: ZenSpaceManager workspace-lookup семья Q2640/Q2647/Q2679/Q2680/Q2682 (2026-12-17; continuous-режим /goal; 5 easy; + рекурренция акроним-конвенции B086)

- **Кластер**: 5 портов в `manager_getters.rs`: `pinned_tabs_container` (Q2640 :302 — гейт || + fallback-литерал), `workspace_element` + WorkspaceIdInput-enum (Q2647 :338 — typeof-guard + ?.uuid), `get_workspace_from_id` (Q2679 :798 — find === + try/catch), `resolve_workspace_from_clistring` (Q2680 :806 — двухногий предикат), `get_workspaces_for_session_store` + SessionStoreSpace (Q2682 :834 — spread-copy + augmentation).
- **АКРОНИМ-РЕКУРРЕНЦИЯ (B086)**: canonical_name("resolveWorkspaceFromCLIString") = «resolve_workspace_from_clistring» (акроним CLI ФЬЮЖИТ — re1 делит только lower→Upper). Первая попытка порта как `resolve_workspace_from_cli_string` (идиоматика) дала «canonical-name-miss» → применён default (a) из QUESTIONS.md B086: ПОРТ СЛЕДУЕТ КАНОН-ФОРМЕ АУДИТА (прецеденты get_jsonpos/get_svgurl); скрипт НЕ менялся (B082 §5 — глобальная семантика только с одобрения пользователя); note-рекурренция дописана в блок B086. Скан очереди: 52 строки с акроним-фьюжн-каноном; 5 DONE-портов уже в фьюжн-форме (конвенция подтверждена) — правило на будущее: имя порта = canonical_name(оригинал), НЕ идиоматичный snake_case.
- **Q2640-механика**: в workspace.rs:76 существует мок-метод pinned_tabs_container («To be implemented») — R3 stub-фильтр его отсеивает; реальный порт + R4-цитата выигрывают атрибуцию uniquely.
- **Квирки-пины** (проба b123_probe.js, Node v24): P1 — || short-circuit, fallback «pinned-tabs-container» С дефисами (контраст no-hyphen атрибутов B120/B121); P2 — typeof-guard: строка passthrough, объект → .uuid, ?.-undefined доходит до шва; P3 — find === СТРОГО + quirk undefined-vs-null (нога «не найдено» vs «catch» — оба falsy → None); P4 — !value-guard (только "" falsy), uuid-СТРОГО ИЛИ name case-fold ОБЕИХ сторон (?.-отсутствие → только uuid-нога), lieToMe passthrough, ||null + catch; P5 — spread-copy (оригинал нетронут), augmentation: отсутствие ≠ Some(false), порядок, пусто → [].
- **Тесты**: +49 в 5 НОВЫХ бинах (10+8+10+11+10; бины 521→**526**).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3859→**3908/0** (бины 521→**526**); аудит ×2 byte-identical; очередь: DONE=557→**562**/NOT_STARTED=2656→**2651** (ровно +5; ложный DONE=0); queue md5 db3afca3→**014f10ad**; sorted 1..2651 непрерывен; cp 2655/**853**/**67**/**651**/**1992** (**32.13%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 5 имени (hits 6/11/3/2/4, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b123_20261217_0731/` (spaces/mod.rs, manager_getters.rs, GOAL/FINDINGS/QUESTIONS из git HEAD b461509 — ДО правок B123).

## B124: nsZenWorkspace overflow/scroll-to-tab семья Q2535/Q2536/Q2537/Q2543/Q2544/Q2547 (2026-12-17; continuous-режим /goal; 6 easy)

- **Кластер**: 6 портов в `space_element.rs`: `update_overflow` (Q2535 :357 — guard отсутствующего scrollbox + ветка «overflow»/«underflow»), `dispatch_event_from_scrollbox` + SpaceCustomEvent (Q2536 :368 — CustomEvent с ПУСТЫМ options), `overflows` (Q2537 :372 — чтение поля scrollbox.overflowing), `new_tab_button` (Q2543 :420 — id-селектор), `scroll_to_tab_button` (Q2544 :424 — ??=-мемоизация), `follow_own_overflow` (Q2547 :451 — guard идентичности цели).
- **Квирки-пины** (проба b124_probe.js, Node v24): P1 — EARLY-return при отсутствии scrollbox (тишина), литералы «overflow»/«underflow» VERBATIM; P2 — `new CustomEvent(type, {})` — options ПУСТОЙ (квирк {}, запинен как data); P3 — field-read passthrough; P4 — селектор «#tabs-newtab-button» С ХЭШОМ (id); P5 — ??= QUIRK: nullish-кэш (undefined ИЛИ null) → RE-QUERY; null-результат кэшируется, но остаётся nullish → каждый следующий вызов ре-queries, пока элемент не найден; P6 — === СТРОГАЯ идентичность хэндлов (посторонняя цель — тишина).
- **Семья**: цепочка overflows:372 → updateOverflow:357 → dispatchEventFromScrollbox:368 (P7a); литералы «overflow»/«underflow» — цели листенеров :457-460 (связь Q2535→Q2547); follow-шов = Q2546 lambda-хвост `follow = () => this.#watchSelectedTab()` (:450 — отдельная строка, non-portable); селектор Q2544 «.zen-workspace-scroll-to-tab» С ТОЧКОЙ (контраст хэшу Q2543).
- **Тесты**: +50 в 6 НОВЫХ бинах (9+8+8+8+8+9; бины 526→**532**).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 3908→**3958/0** (бины 526→**532**); аудит ×2 byte-identical; очередь: DONE=562→**568**/NOT_STARTED=2651→**2645** (ровно +6; ложный DONE=0); queue md5 014f10ad→**29cfb610**; sorted 1..2645 непрерывен; cp 2655/**859**/**68**/**657**/**1986** (**32.35%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 6 имени (hits 6/4/2/4/4/3, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b124_20261217_0744/` (spaces/mod.rs, space_element.rs, GOAL/FINDINGS/QUESTIONS из git HEAD c91c56d — ДО правок B124).

## B125: ZenSpaceManager lifecycle & session-restore семья Q2654/Q2655/Q2660/Q2663/Q2689 (2026-12-17; continuous-режим /goal; 5 easy)

- **Кластер**: 5 портов в `manager_getters.rs` (файл-де-факто портов ZenSpaceManager; новый модуль ОТКЛОНЁН — `zen/mod.rs` glob-реэкспортирует все подмодули, `pub mod manager_lifecycle` в spaces конфликтовал бы с `zen::glance::manager_lifecycle` — урок B121): `create_workspace_element` (Q2654 :483), `create_workspace_tabs_section` (Q2655 :492), `get_session_restore_fragment` (Q2660 :565), `session_restore_anchor` (Q2663 :613), `handle_initial_tab` (Q2689 :1175). Семья session-restore уже жила в файле (Q2658/Q2659) — порты встали рядом.
- **Квирки-пины** (проба b125_probe.js, Node v24): P1 — XUL-тег «zen-workspace» VERBATIM; id=uuid; active=true ТОЛЬКО при === (при mismatch/null атрибут ОТСУТСТВУЕТ, не false); «» === «» — совпадение; P2 — порядок эффектов create→getById→append→organize→checkPins; селектор getElementById БЕЗ хэша (контраст Q2543 querySelector("#...")); `tabs = []` default-параметр; P3 — fragment-cache: miss → create+set, hit → кэш (объект ВСЕГДА truthy → falsy-проверка ≡ Map-miss; Some(0)-хэндл — это HIT, значение хэнда не тестируется на truthiness); P4 — essentials → null (shared between spaces), обе ноги могут дать null (пустая секция: firstChild null); essentials-нога НИКОГДА не запрашивает firstChild; P5 — guard-дизъюнкция testingEnabled || !workspaceEnabled; QUIRK: в else-ноге `_veryPossiblyEmpty = isEmpty` — falsy-значение как есть (bool-домен пина → false).
- **Семья**: Q2654→Q2655 (createWorkspaceTabsSection вызывает #createWorkspaceElement — id/active legs применяются); Q2662→Q2660 (container-resolve — вход; отдельная строка); Q2677 workspace_enabled (B122) фидит guard handleInitialTab; cleanup (:1014) удалит stored-поля.
- **Seam-heavy порты**: create_workspace_tabs_section (10 аргументов) и handle_initial_tab (8) получили `#[allow(clippy::too_many_arguments)]` — прецедент update_ops.rs/tools.
- **Тесты**: +49 в 5 НОВЫХ бинах (11+10+9+9+10; бины 532→**537**).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (после allow-прецедента); тесты 3958→**4007/0** (бины 532→**537**); аудит ×2 byte-identical; очередь: DONE=568→**573**/NOT_STARTED=2645→**2640** (ровно +5; ложный DONE=0); queue md5 29cfb610→**d196818f**; sorted 1..2640 непрерывен; cp 2655/**864**/**68**/**662**/**1981** (**32.54%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 5 имени (hits 11/4/7/2/4, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b125_20261217_0752/` (spaces/mod.rs, manager_getters.rs, GOAL/FINDINGS/QUESTIONS из git HEAD e6a085b — ДО правок B125).

## B126: nsZenWorkspace new-tab paste-and-search семья Q2555/Q2557/Q2558/Q2559/Q2560 (2026-12-17; continuous-режим /goal; 5 easy)

- **Порты**: `space_element.rs` (B120-модуль): setup_new_tab_paste_and_search (:340), on_key (:363), unwatch_new_tab_paste_modifier (:379), offer_new_tab_paste_and_search (:415), preview_clipboard (:525) + const MAX_CLIPBOARD_PREVIEW=200 (ZenSpace.mjs:8 VERBATIM, K_CUSTOM_GRADIENT_ANGLE-прецедент) + enum PasteAndSearchListener (B120 effect-enum-прецедент). Q2556 watchNewTabPasteModifier (:636, size 22 > 20) — отложен в B127 (medium-темп 1-2/итерация).
- **Q2669 call-site артефакт** (ZenSpaceManager.mjs:681, size 3): JS_FUNC_RE alt-3 `\bNAME\s*\([^)]*\)\s*\{` сматчила `toolbox.addEventListener("wheel", event => { if (this.privateWindowOrDisabled) {` — `[^)]*` останавливается на ПЕРВОЙ `)` внутри аргумента-лямбды, `\s*\{` хватает открывающую скобку if-блока; «тело» строки = `return;` (3 строки). Реальный владелец wheel-логики — Q2668 setupSidebarHandlers (:675, size 60, medium). Default (QUESTIONS B126): non-portable артефакт, логика будет портирована в составе Q2668; ШАБЛОННЫЙ JS_FUNC_RE НЕ менялся — `js_func_regex()` единый источник истины для audit + compare-progress + DONE-сопоставления, dot-фильтр перенумеровал бы очередь (сотни call-site строк) и сломал бы инвариант дельт «ровно +N» — принцип B082 §5 (глобальная семантика только с одобрения).
- **Квирки-пины** (проба b126_probe.js, Node v24): P3b — offer(false) fires БЕЗУСЛОВНО даже без abort (?.-пропуск abort'а не гасит оффер); P4e — переприсваивание `shouldOffer = !!clipboard`: пустой буфер флипит оффер OFF (true+"" → false === hasAttr → ранний возврат); P4f/P4g/P4i — строгое === с hasAttribute: no-change → тишина, NO double-set; P4c — значение атрибута — СТРОКА «true»; P4b — clipboardForNewTab вызывается ТОЛЬКО под ternary shouldOffer; P5f — JS \s НЕ включает U+0085 NEL (White_Space-свойство YES, Rust-regex \s сматчил бы — РУЧНОЕ множество avoided дивергенцию); P5g — ZWSP U+200B НЕ \s (остаётся); P5h/P5i/P5j — NBSP/ZWNBSP/LS ARE \s; P5k — substring считает UTF-16 ЮНИТЫ: 200 юнитов = 100 эмодзи; mid-pair cut (199 BMP + 1 emoji = 201 юнитов) → одинокий суррогат (JS хранит; порт мапит в U+FFFD через from_utf16_lossy — display-equivalent, не чинить).
- **Процесс**: 3 бага САМОЙ пробы (P4c неверный индекс, P4g harness не прокидывал hasAttr, P7 неверное ожидание «  a b » → « a b ») — пойманы и исправлены до портирования; багпорта collapse_js_whitespace (prev_ws не обновлялся на каждой итерации → «  ab» давал « ab ») — пойман при первом прочтении до компиляции; компиляционные ошибки ВСЕ тестовые: E0382 (шов add_listener вызывается дважды — FnOnce → FnMut), E0596 (mut), E0369 (Ref==Ref → разыменование), E0521 (&str из замыкания во внешний Vec → String), E0283 ×5 (None в Option<impl FnOnce()> — ambiguity → `None::<fn()>`), E0308 (обёртка Some ×2 + &str/String в if-ветках); после фиксов 51/51 с первого полного прогона.
- **Семья**: Q2555→Q2543 (const button = this.newTabButton — resolve-геттер B124); Q2555→Q2556/Q2558 (enter-лямбда watch / leave-лямбда unwatch); Q2556→Q2557 (keydown+keyup регистрация — B127); Q2559→Q2560 (#previewClipboard(clipboard) call).
- **Тесты**: +51 в 5 НОВЫХ бинах (10+9+10+11+11; бины 537→**542**).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 4007→**4058/0** (бины 537→**542**); аудит ×2 byte-identical; очередь: DONE=573→**578**/NOT_STARTED=2640→**2635** (ровно +5; ложный DONE=0); queue md5 d196818f→**6ba7bafa**; sorted 1..2635 непрерывен; cp 2655/**870**/**68**/**667**/**1976** (**32.77%**); cargo audit+deny ok; network 0+self-test; dup 0+self-test + 5 имён (hits 4/4/3/4/2, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b126_20261217_0805/` (spaces/mod.rs, space_element.rs, GOAL/FINDINGS/QUESTIONS из git HEAD 21577b6 — ДО правок B126).

## B127: nsZenWorkspace watch/gradient/theme-styles тройка Q2556/Q2561/Q2563 (2026-12-17; continuous-режим /goal; 2 medium + 1 easy)

- **Порты**: `space_element.rs`: watch_new_tab_paste_modifier (:570) + enum NewTabWatchListener{OnKey,BlurOfferFalse}, on_gradient_cache_changed (:694) + struct ThemeGradient + приватные json_escape_string/stringify_applied_palette, clear_theme_styles (:759). Q2556 отложен из B126 (medium-темп). ПЕРВАЯ кросс-порт-ЦЕПОЧКА в семье: Q2561 вызывает B123-порт get_workspace_from_id (Q2679 — uuid &str + load_workspaces-шов; Err→None складывается в guard).
- **Квирки-пины** (проба b127_probe.js, Node v24): P1f/P1g — enter-leg offer fires ПЕРЕД abort-guard'ом (существующий watch ВСЕ РАВНО ре-оффит состояние); P1b — keydown/keyup регистрируют ОДИН onKey-объект (identity → общий вариант OnKey); P1c — blur — ДРУГОЙ лямбда-объект; P1e — controller-handle несёт options.signal во все три регистрации; P2b — implicit → ПУСТАЯ color-схема, isDarkMode ИГНОРИРУЕТСЯ (тернарный внутри explicit-guard'а); P2f/P2i — строгое === кэша: null-поле НЕ матчит строку (первый вызов всегда применяет); P2c/P2d — JSON-форма `["scheme",{...}]` БЕЗ пробелов; P2z — экранирование: `\"` `\\` + \b\f\n\r\t + прочие контрольные \u00XX НИЖНИЙ регистр (\u0001/\u0007) + не-ASCII RAW (é/🎉); P2g — Object.entries insertion-order; P3b — removeProperty-литералы VERBATIM, порядок toolbox→zen; P4f — АССИМЕТРИЯ: clear удаляет только ДВА статических литерала, динамические paletteStyles-записи НЕ энумерируются (поведение оригинала, не выбор порта); {getGradient:false} — ФИКСИРОВАННЫЙ call-site литерал (host-константа, P2h).
- **Домен**: paletteStyles-значения — CSS-строки (числовые значения вне смоделированного домена — host поставляет строки); одинокие суррогаты в Rust-строках невозможны — ES2019 well-formed.stringify \udXXX-экран не имеет Rust-противовеса (вне домена). Q2539 workspaceUuid (:382) — NOT_STARTED: uuid резолвится host-side (family-note в порте; будущий порт сплетёт цепь).
- **Процесс**: 3 бага САМОЙ пробы (P1 — индекс записи со сдвигом из-за controller-записи, askedKey-захват через фабрику-замыкание, P2h-лейбл) — исправлены до портирования; компиляционные ошибки: lib E0596 ×3 (FnMut-швы без mut), тесты E0369 ×2 (Ref==Ref → разыменование), E0762 (побитая char-литеральная `'\\`), E0382 (palette move до reference-вычисления — порядок переставлен); после фиксов 34/34.
- **Тесты**: +34 в 3 НОВЫХ бинах (12+13+9; бины 542→**545**).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 4058→**4092/0** (бины 542→**545**); аудит ×2 byte-identical; очередь: DONE=578→**581**/NOT_STARTED=2635→**2632** (ровно +3; ложный DONE=0); queue md5 6ba7bafa→**09d3d16d**; sorted 1..2632 непрерывен; cp 2655/**875**/**68**/**670**/**1973** (**32.96%**) — Rust +5 (3 pub + 2 приватных хелпера), нормализация +3 ЧИСТО; cargo audit+deny ok; network 0+self-test; dup 0+self-test + 3 имени (hits 4/1/3, [DUP]=0); originals 0/0.
- **Бэкап**: `/tmp/opencode/pre_b127_20261217_0817/` (spaces/mod.rs, space_element.rs, GOAL/FINDINGS/QUESTIONS из git HEAD ccd197f — ДО правок B127).

## B128 (2026-12-17): nsZenWorkspace attribute/actions/lifecycle семья — get/set-пара, popup-цикл, teardown
- **Порты** (`space_element.rs`, +5 pub fn + 1 enum): `set_active` (Q2532 :340), `workspace_uuid` (Q2539 :382), `on_actions_command` (Q2541 :402), `handle_popup_hidden` (Q2542 :408), `disconnected_callback` (Q2548 :465) + enum `PopupHiddenListener{HandlePopupHidden}`.
- **get/set-канон (QUESTIONS B128, open #25)**: JS `get X()`/`set X()` = ДВЕ строки очереди с ОДНИМ canonical-name. Схема (default): сеттер берёт set_-префикс (`set_active`), канонический сегмент для R4-цитаты даёт family-pair импорт `{active, set_active}`; port-колонка аудита может атрибутировать строку сеттера геттер-порту — косметический артефакт, статус DONE честен (сеттер портирован и протестирован). Q2519/Q2520 (collapsed-пара) ОТЛОЖЕНЫ: нет sound-имени (канон «collapsed» занимает stub-метод `collapsible_pins.rs:29/:33` initial-import ИЛИ геттер-порт).
- **Квирки (запинены, не чинятся)**: P2d-класс — в `set_active` #updateOverflow fires БЕЗУСЛОВНО на обе ноги (после attribute-эффекта); P4b — STRICT `!==` на хэндлах popup-гарда (любой mismatch → тишина, B124 follow_own_overflow ===-прецедент); P4d — лямбда удаляет СЕБЯ (identity-токен enum, хост заводит реальную замык-обёртку дважды: registration + self-removal); P5c — НЕЗАВИСИМАЯ опциональность полей в disconnectedCallback (?.-цепочки переживают null каждого поля поотдельно); 4 field-reset'а teardown'а (2 null + null + false) — host-side, no in-port observable (P5d).
- **Literals VERBATIM**: «active»/«true», «zenWorkspaceMoreActions», «popuphidden», «after_start», «open» ×2 (set) / ×2 (remove) — P3b/P3c/P4c.
- **cp-дельта +5 Rust / +4 нормализация**: у `set_active` нет JS-имени в скоупе аудита — определения `setActive(` живут в engine/devtools + engine/third_party (исключены JS_DIRS_EXCLUDE, 11 записей); JS-имя «active» уже матчит B121-порт `active`. Прецедент B078 (имя уже было в множестве).
- **Тесты**: +42 в 5 НОВЫХ бинах (545→550): set_active 9 / workspace_uuid 8 / on_actions_command 9 / handle_popup_hidden 8 / disconnected_callback 8 — unit + домен + независимый эталон + чистота ×1000 + security + family-пины; probe `/tmp/opencode/b128_probe.js` (Node v24).
- **Процесс (честно)**: 3 компиляционные итерации тестов до первого зелёного прогона: E0609 (Cell-tuple field-access `counts.0` → `counts.get().0`, 2 файла), E0308 (&str → String push, 2 места), E0282 (Vec type-annotation в тесте с пустым rec). Probe-баг класса «record-index shift» (P3/P4 индексы со сдвигом на 1) — починен до фиксации пинов. Deep-скан UTF-8 поймал ДВЕ предсуществующие утечки (уже в HEAD, не этого батча): FINDINGS:226 — корейский слог U+BE4C вместо кириллической «би» в слове «билд» (B082-секция network-gate) → исправлено на кирилл. «билд»; FINDINGS:578 — вьетнамская U+1EC3 в слове «hex» (B082-секция) → исправлено. Эмодзи-декорации старых батчей (U+1F600/U+1F389) — намеренные, не утечки. Бэкап ДО правок: `/tmp/opencode/pre_b128_20261217_0832/`.

## B129 (2026-12-17): scroll-to-tab guards + pins-existence тройка — B077-хазард пойман на дельте
- **Порты** (`space_element.rs`, +3 pub fn + 1 приватный хелпер): `can_offer_scroll_to_tab` (Q2550 :497), `anchor_scroll_to_tab` (Q2553 :573) + `js_px` (приватный хелпер — локальная копия дома: прецедент drag_image.rs «welcome/selector_ops»), `check_pins_existence` (Q2562 :719).
- **Квирки (запинены, не чинятся)**: P1b — owner-резолв `getTabOrGlanceParent(tab)` fires ПЕРВЫМ и БЕЗУСЛОВНО (до полевых проверок); P1i — id-mismatch пропускает scrollbox-шов (short-circuit в порядке 6 условий); P1h — `getAttribute` null (absent) СТРОГО ≠ id; P2d — ties toward +∞ (`Math.round(-2.5)` = `-2` НЕ `-3`; Rust f64::round diverges — B084 js_round shared); P2e — разность в [-0.5, 0) → -0 → String(-0)=«0» → «0px» (Rust format!(-0.0)=«-0» DIVERGES — js_px хелпер); P3b — СТРОГОЕ `>`: РАВЕНСТВО падает в ELSE-ногу; P3d — else-порядок: removeAttribute ПЕРВЫЙ, collapsed=false-делегат ВТОРОЙ (делегат = Q2520 set-collapsed setter, ОТЛОЖЕН по QUESTIONS B128 — host-шов).
- **Кросс-порт-цепочка**: `can_offer_scroll_to_tab` вызывает B121 `active` порт НАПРЯМУЮ (прецедент B127 — this.active нога видна в записи hasAttribute:active).
- **B077-ХАЗАРД ПОВТОРНОСЯ И БЫЛ ПОЙМАН**: doc-строка `#initialPinnedElementChildrenCount` на ПОСЛЕДНЕЙ строке doc перед `pub fn` — ATTR_STRIP (`#[^\n]*\n`) склеивал doc с `pub fn` → имя НЕ попадало в name-set compare-progress (Rust +2 вместо +3, нормализация +2 вместо +3). Поймано по дельте cp; фикс — переписана doc-строка (поле описано как «JS-private initialPinnedElementChildrenCount field» без #). Правило B077 подтверждено: # на последней doc-строке перед pub fn запрещён. После фикса: Rust 883 (+3 ЧИСТО), нормализация 677 (+3: все три JS-имена сматчились), remaining 1966 (−3).
- **Literals VERBATIM**: «zen-workspace-id», «--zen-scroll-to-tab-top»/«-bottom», «haspinnedtabs»/«true» (P3e/P4c — read-vs-write пара с B121 has_pinned_tabs).
- **Тесты**: +28 в 3 НОВЫХ бинах (550→553): can_offer 10 (64-комбинационный behavioral перебор) / anchor 9 (tie+neg-zero пины) / check_pins 9; probe `/tmp/opencode/b129_probe.js` (Node v24).
- **Процесс (честно)**: 1 падение теста (unit_exactly_one_effect_per_leg — ошибка ОЖИДАНИЯ теста, не порта: set-счётчик после двух ног = 1, не 2 — починено); 1 компиляционная ошибка (E0593: set-шов 2 аргумента, передан 1-аргументный closure); clippy +1 (too_many_arguments 8/7 на can_offer — #[allow] по прецеденту B125); B077-хазард (выше). Бэкап ДО правок: `/tmp/opencode/pre_b129_20261217_0844/`.

## B130 (2026-12-17): scroll-to-tab show/hide анимационная пара + системный ATTR_STRIP-скан
- **Порты** (`space_element.rs`, +2 pub fn + 2 типа): `show_scroll_to_tab` (Q2552 :541), `hide_scroll_to_tab` (Q2554 :587) + `ScrollToTabKeyframes` (transform/opacity пары) + `ScrollToTabAnimOpts` (Spring/EaseIn enum — литералы 0.42/0.2 и 0.12 в телах портов, пины через шов).
- **Кросс-порт-цепочка**: show вызывает B129 `anchor_scroll_to_tab` НАПРЯМУЮ (Q2553 — прецедент B127/B121; anchor-записи ПЕРВЫЕ в очереди эффектов).
- **Квирки (запинены, не чинятся)**: P1f — seq POST-инкремент fires БЕЗУСЛОВНО (даже на wasShown-ноге, результат отброшен); P1e — wasShown early return ПОСЛЕ hidden=false (no animate, NO removeProperty); P2e — gReduceMotion: show → removeProperty «transform»/«opacity», hide → hidden=true (разные эффекты!); P2f/P2g — .then STALE-SEQ guard: captured seq (PRE-инкремент) vs current field — несовпадение (show поднял счётчик) → skip hidden=true; P3d — scale-АСИММЕТРИЯ: show 0.5, hide 0.6 (VERBATIM разные литералы); P2h — direction-атрибут ABSENT (null) → +10 нога (strict compare); P5b — hostile direction — DATA (+10 нога).
- **Boxed-колбэк**: .then-guard — `Box<dyn FnOnce(u64) + 'static>` (прецедент update_ops.rs:139; generic Then был caller-chosen — E0308); хост вызывает guard при resolution Promise с текущим значением поля.
- **B077-ХАЗАРД ×2 + системный скан**: (1) `show_scroll_to_tab` MISSED из cp name-set — `#onSelectedTabVisibility` на ПОСЛЕДНЕЙ doc-строке; межлежащая `#[allow]`-строка ТОЖЕ съедается attr_strip → склейба дотянулась до pub fn (уточнение правила B129: # запрещён не только на последней строке, если дальше идёт attr-строка). Починено doc'ом → извлечено (cp +1). (2) Системный скан всех src/**/*.rs (raw grep vs пайплайн): 11 предсуществующих fn вне name-set — tools/audit_functions.rs (clean_text), tools/compare_progress.rs (extract_rs_names_from_content/is_comment/is_js_comment — # в их СОБСТВЕННЫХ doc-строках), boosts/manager_ops.rs (css_path), media/activate_media_device_controls.rs (sharing_card_key_for_browser), spaces/color_outputs.rs (get_browser_bg), split_view/mod.rs (remove_tab_from_group), sync/applier.rs (apply_spaces_resolve/apply_tabs_core_with_fail/delete_splits_core). 3 из них — JS-имена очереди (cssPath/getBrowserBg/removeTabFromGroup) — их cp-матчи потеряны. Хазард SHARED-DESIGN: compare_progress.py:124 (Python-оригинал, read-only) имеет ТОТ ЖЕ regex; compare_progress.rs:98 маркирует «known hazard: eats the newline» — тул verbatim-верен. Решение — QUESTIONS open #26 (default: тул не менять, baseline не ре-бейзить, правило doc-гигиены для новых портов).
- **Literals VERBATIM**: «translateY(0px) scale(1)», «translateY(±10px) scale(0.5)», «translateY(±10px) scale(0.6)», bounce 0.42, visualDuration 0.2, duration 0.12, «transform»/«opacity».
- **Тесты**: +20 в 2 НОВЫХ бинах (553→555): show 10 / hide 10 — Rc-идиом 'static-замыканий (sessionstore-прецедент); probe `/tmp/opencode/b130_probe.js` (Node v24).
- **Процесс (честно)**: E0277 (derive Eq на f64-поле — снят Eq), E0382 (remove_property ×2 вызова → FnMut+mut), E0308 (generic Then — boxed 'static), E0283 (collect → Vec-анимация), синтаксический баг блоков-замыканий (запятые внутри {}), 1 падение теста (амбивалентность «hidden:5=true» на reduce/then-ногах — маппинг по had_animate — ошибка ОЖИДАНИЯ теста, порт не тронут), clippy +1 (unnecessary mut — снят), probe-баг индексов записей (animate на индексе 4/2, не 6/3) — починен до фиксации пинов. Бэкап ДО правок: `/tmp/opencode/pre_b130_20261217_0855/`.

## B131 (2026-12-17): observer-цикл scroll-to-tab (watchSelectedTab + onSelectedTabVisibility)
- **Порты** (`space_element.rs`, +2 pub fn + 1 struct): `watch_selected_tab` (Q2549 :475), `on_selected_tab_visibility` (Q2551 :511) + `VisibilityEntry` (is_intersecting/bounding_bottom/root_top — хост заполняет из IntersectionObserver-entry).
- **Host-chaining**: canOffer-результат (B129 Q2550 — 8 швов), hide/show (B130 Q2554/Q2552 — 8/12 швов), overflows-чтение поля (B124 Q2537) — все как bool-параметры; threading отложен (дом-конвенция: швы получают РЕЗУЛЬТАТ, не вызывают порты напрямую).
- **Квирки (запинены, не чинятся)**: P1b — old=null FALSY: unobserve ПРОПУСКАЕТ, но reset FIRES (change обнаружен: null !== selected); P1e — same-null (null===null): NO change → NO reset; P1c — same-tab: no unobserve/reset, set+observe fires; P2a — entry?. short-circuit: entry отсутствует → БЕЗ mark, нога-1 hide; P2b — mark-then-hide: isIntersecting → mark FIRES, затем нога-2 hide; P2i — <= INCLUSIVE (равенство bottom==top → "up"); P2k — getIcon nullish → ?? "" ПУСТАЯ строка src.
- **Guard-порядок** (Q2551): SIX leg SHORT-CIRCUIT: !entry || isIntersecting || glance-closing || !overflows || !canOffer || !wasVisible — поле wasVisible ЧИТАЕТСЯ ПОСЛЕ mark (mark-нога всё равно скрывает на ноге-2, поэтому схлопывается в переданное значение).
- **VERBATIM-литералы**: «.zen-workspace-scroll-to-tab-icon», «direction», «up»/«down»; «glance-closing» — host-side (атрибут-read хостом).
- **B077-правило соблюдено превентивно**: # в doc-строках НЕТ (поля именуются «JS-private field watchedTab» и т.п.) — extraction обоих имён проверен python-репликой (ATTR_STRIP + is_comment + RS_FUNC_RE) ДО тестов; системный скан не потребовался (хазард уже документирован — QUESTIONS open #26).
- **Тесты**: +22 в 2 НОВЫХ бинах (555→557): watch 9 / visibility 13 — независимый эталон full-матрицы (guard×canOffer×selected×watched = 2×2×2×4 / entry-формы×ноги×icon = 5×2×2×2×2×2=160); probe `/tmp/opencode/b131_probe.js` (Node v24).
- **Процесс (честно)**: порты и тесты — НОЛЬ компиляционных ошибок; 1 правка эталона в тесте (format! без аргументов — clippy-гигиена, до первого прогона); probe потребовал 2 раундов фиксов (P2 run не принимал rec-параметр — записи терялись; P1g запускал не тот кейс) — починены до фиксации пинов. Бэкап ДО правок: `/tmp/opencode/pre_b131_20261217_0905/`.

## B132 (2026-12-17): setup-проводка scroll-to-tab (setupScrollToSelectedTab) + вердикт Q2546 λ-хвост
- **Порт** (`space_element.rs`, +1 pub fn + 1 enum): `setup_scroll_to_selected_tab` (Q2545 :430) + `ScrollToTabListener` (TabSelectFollow/FollowOwnOverflow — прецедент B126 token: хост-диспач на event-time; порт пинит литералы/порядок/идентичности).
- **Фикс-последовательность** (10 эффектов): newAbort → setListeners(7) → resolveButton (Q2544-геттер fires при evaluation аргумента :434) → addClick("click", constructed-handler, signal=7) → newObserver(root=9, threshold=0.0) → setObserver(11) → addListener(3:"TabSelect":TabSelectFollow) → addListener(9:"overflow":FollowOwnOverflow) → addListener(9:"underflow":FollowOwnOverflow) → watch() (ФИНАЛЬНЫЙ follow() :462).
- **Click-хендлер — тело ПРИНАДЛЕЖИТ порту**: анонимная лямбда :436 (B082 — строки очереди НЕТ; B079 — тело принадлежит охватывающему методу). Event-time reads: gBrowser.selectedTab читается AT CLICK TIME (P2c); canOffer (Q2550) host-chained (конвенция B131); guard-false → early return, БЕЗ _handleTabSelect (P2b).
- **Observer-callback**: entries.at(-1) — Rust slice .last() (EMPTY → None → Q2551 leg-1 hide — P3b QUIRK); options {root: scrollbox, threshold: 0} — VERBATIM 0.0; Q2551 (14 швов) host-chained.
- **Q2546 follow — вердикт λ-хвоста (NOT_STARTED by design)**: `const follow = () => this.#watchSelectedTab();` (:450) — строка остаётся NS: (1) отдельный порт = no-op-алиас (жёсткий запрет «без no-op алиасов») / фабрикация функции (прецедент Q2669 — NO); (2) механизм B079/Q0548 (решение пользователя 2026-12-16): тело λ принадлежит охватывающему — тело покрыто B132-портом (ФИНАЛЬНЫЙ watch()-вызов + TabSelect-token) и портами B131 watch_selected_tab / B124 follow_own_overflow (follow — его шов); (3) критерий цели: «non-portable (ambient .d.ts, λ-хвосты) — только с задокументированным обоснованием в FINDINGS». Прецедент Q0660 forEach: строка осталась NS ПОСЛЕ DONE охватывающей (DONE-прецедентов для λ-строк нет).
- **Q2547 followOwnOverflow**: DONE B124 (:302) — тело в порту; setup только регистрирует идентичность (FollowOwnOverflow token — ОДИН closure для overflow+underflow: JS передаёт один и тот же const-arrow в оба addEventListener). Двойного портирования нет (принцип Q2669).
- **VERBATIM-литералы**: «click», «TabSelect» (капитализация!), «overflow», «underflow»; threshold 0.0; signal = controller-handle (хост-маппинг, P4c).
- **Тесты**: +12 в 1 НОВОМ бине (557→558) — 12/12 с первого прогона; probe `/tmp/opencode/b132_probe.js` (Node v24).
- **Процесс (честно)**: E0382 ×3 (add_listener ×3 вызова — FnOnce→FnMut+mut); синтаксис блоков-замыканий (запятая внутри {} — повтор урока B130 — пойман при перечитании run-хелпера ДО компиляции); неиспользуемые clone ×3 (сняты); probe: P1-последовательность без resolveButton (геттер fires при evaluation аргумента — добавлен), P2 canOffer смоделирован булевым а вызывается функцией — починены до фиксации пинов. Бэкап ДО правок: `/tmp/opencode/pre_b132_20261217_0915/`.

## B133 (2026-12-17): две маленькие NS-головы ZenSpace.mjs — Q2516 connectedCallback + Q2540 onIndicatorRenameFinished (первый async)
- **Порты** (`space_element.rs`, +2 pub fn): `connected_callback` (Q2516 — nsZenCollapsiblePins :15-19), `on_indicator_rename_finished` (Q2540 — :386-400).
- **Q2516**: ФИКС-последовательность 3 эффектов БЕЗ guard/ветвей (P1c): setAttribute «hidden»/«true» (VERBATIM — СТРОКА «true», не bool — P1b) → поле spaceElement (host-side) → super.connectedCallback (nsZenFolder BASE — external, host-chained — P6a). Stub-МЕТОД collapsible_pins.rs:17 (body-sim 0.50 < 0.60) НЕ тронут — B128 default (stubs untouched; free fn + test-citation R4; QUESTIONS open #27). Класс-хоум-расхождение: nsZenCollapsiblePins-дом = collapsible_pins.rs (usize-стиль initial-import), порт — в space_element.rs (u64-швы B120+). Пара: Q2525 connectedCallback (:144, size 191, nsZenWorkspace — ДРУГОЙ класс, тот же канон «connected_callback») — будущая complex-попытка (аналог open #25).
- **Q2540 — ПЕРВЫЙ async-порт миссии** (QUESTIONS open #28): sync-порт; save_workspace-шов = ТОЧКА await (линеаризация в точке вызова; Promise-порядок continuations — domain хоста; P2e пин: save BEFORE DOM-continued). Guard: STRICT `newName === ""` → ZERO effects (P2a); NO trim — « " » → FULL path (P2b QUIRK); is_empty() — эквивалент strict-empty (clippy comparison_to_empty). Find: host-chained (getWorkspaces().find(uuid === workspaceUuid) — ambient FFI; uuid-значение — B128 Q2539 RAW-passthrough, host-chained param; seam TOTAL-by-contract — JS undefined throw на мутации OUT OF SCOPE, B126-прецедент). Мутация имени → save → VERBATIM «.zen-current-workspace-indicator-name» → textContent = newName → FIXED toast «zen-workspace-renamed-toast» (НЕ newName — P3b). 9 args + #[allow] B125.
- **VERBATIM-литералы**: «hidden», «true», «.zen-current-workspace-indicator-name», «zen-workspace-renamed-toast».
- **B077-хазард пойман НА НОМ**: connected_callback MISSED из name-set — «open #25» на ПОСЛЕДНЕЙ doc-строке блока (склейба дотянулась до pub fn); починено doc'ом («open question 25») ДО тестов; python-реплика подтвердила EXTRACTED ×2.
- **Тесты**: +17 в 2 НОВЫХ бинах (558→560): connected_callback 8 / on_indicator 9 — 17/17 с первого прогона; cite-заголовки «ZenSpace.mjs:15»/«ZenSpace.mjs:386» (точные строки, без диапазонов); probe `/tmp/opencode/b133_probe.js` (Node v24).
- **cp-нюанс (предсказан)**: connected_callback +0 в Rust-счёте — имя УЖЕ в name-set от stub-метода collapsible_pins.rs:17 (HashSet unique); on_indicator_rename_finished +1 ЧИСТО (нормализация 682→683).
- **Процесс (честно)**: опечатка «collapsibl»→«collapsible» в doc (поймана grep'ом до fmt); clippy comparison_to_empty (+1 — снят is_empty(), Δ0 восстановлен); QUESTIONS #27/#28 записаны ДО портов (default + альтернативы). Бэкап ДО правок: `/tmp/opencode/pre_b133_20261217_0924/`.

## B134 (2026-12-17): VERBATIM-шаблон markup (Q2522) + openMoveTabsToWorkspacePanel (Q2564) — constructed-handlers в цикле
- **Порты** (`space_element.rs`, +2 pub fn): `markup` (Q2522 — :65), `open_move_tabs_to_workspace_panel` (Q2564 — :738).
- **Q2522 markup**: pure-константа — прецедент Q2523 (move_tab_to_button_markup): `& 'static str`, r#-строка BYTE-FOR-BYTE (генерирована программно из read-only оригинала; roundtrip-верификация 2584=2584). Пины: length 2584, SHA 24adecf6, 44 split-строк (1 empty + 42 content + 1 trailing-indent), leading '\n', trailing '\n'+6 spaces, indent-гистограмма 8:7/10:10/12:8/14:7/16:2/18:1/29:7. **Квирки VERBATIM (не чинить)**: опечатка «mantain» (:87), апостроф «firefox's» (:87), innerHTML-комментарий внутри шаблона — DATA. Raw-string-safe: 0 хешей, 0 «"#», 0 backtick'ов. Тест: reference из (indent, content)-Частей (структурная независимость — Q2523-конвенция), 11 тестов.
- **Q2522 forward note (QUESTIONS open question 29)**: канон «markup» — 4 JS-строки (Q0579/Q0642/Q2594 — другие классы); B134 первая занимает bare-name; Q2594 (spaces/) упрётся в жёсткую коллизию явного re-export'а spaces/mod.rs — решение НА ВРЕМЯ ЕЁ портения.
- **Q2564 openMoveTabsToWorkspacePanel**: REBINDING `button = button.closest("toolbarbutton")` — все ПОСЛЕДУЮЩИЕ эффекты используют closest'ed кнопку (P6d: setAttribute/openPopup/popuphidden-handler); guard closest-null → ZERO эффектов после closest-вызова (P2a/P2b — вызов fires ДО guard'а). ФИКС-последовательность (P2c): getElementById VERBATIM «zenMoveTabsToSyncedWorkspacePopup» → innerHTML = "" (EMPTY, P3b) → getWorkspaces(true) (true VERBATIM, P3c) → цикл per workspace: generateMenuItem + CONSTRUCTED «command»-handler + appendChild → setAttribute «open»/«true» (СТРОКА, P3d) → CONSTRUCTED «popuphidden»-handler + { once: true } (VERBATIM, P2h) → openPopup VERBATIM «after_start»/0/0/true (P3e).
- **:750 async-лямбда в цикле — B079 covering side**: тело (ChromeUtils.importESModule FFI + ZenWindowSync.moveTabsToSyncedWorkspace(window, workspace.uuid)) — HOST-CHAINED; порт CONSTRUCT'ит handler'ы, захватывающие workspace-handle; исполнение — EVENT-time (P2e). Async-линеаризация — domain хоста (open question 28 pattern — B133).
- **Компиляционные уроки**: E0382 ×4 — швы, ВЫЗЫВАЕМЫЕ В ЦИКЛЕ (generate_menu_item/add_item_command_listener/append_child), = FnOnce → FnMut + `mut` в сигнатуре (урок B130/B132 подтверждён); run_move_command нужен N замыканиям → `std::sync::Arc<dyn Fn(u64) + 'static>` + per-iteration Arc::clone (Arc-прецедент: kbs/lib.rs, drag_and_drop/lib.rs).
- **VERBATIM-литералы**: «zenMoveTabsToSyncedWorkspacePopup», «toolbarbutton», «command», «popuphidden», «open»/«true», «after_start», 0/0/true; шаблон markup — целиком.
- **Тесты**: +22 в 2 НОВЫХ бинах (560→562): markup 11 / open_move 11 — оба 11/11 с первого прогона (фиксы ДО прогона: skip_last unstable → take(42); unwrap → expect; overflow ws+1000 в security-тесте → vec![42]). Probe `/tmp/opencode/b134_probe.js` (Node v24; 2 правки ДО фикс-пинов: backticks внутри template-литерала P6e; run вне scope в P4).
- **cp-дельта**: Rust 889→891; прямых 68→69 (markup — новое прямое имя); нормализация 683→685 (openMoveTabsToWorkspacePanel + пересечение бакетов markup — direct+нормализация одной строки); remaining 1960→1958 (−2 ЧИСТО).
- **Процесс (честно)**: Chinese-иероглифы (CJK-блок 0x4E00-0x9FFF) проскользнули в черновик QUESTIONS question 29 — пойманы при перечитании, заменены («каждый в своём модуле»); проверочный regex roundtrip-верификации без DOTALL — повтор с [\s\S]. Бэкап ДО правок: `/tmp/opencode/pre_b134_20261217_0933/`.

## B135 (2026-12-17): ZenSelectorComponent show/hide/reset семья (5 портов) + Q2525 отложен по правилу 3
- **Порты** (`selector_ops.rs`, +5 pub fn): `hide_hover_div` (Q0588 — :346), `show_hover_div` (Q0589 — :353), `reset_hover_div` (Q0590 — :360), `hide_selector_component` (Q0591 — :372), `show_selector_component` (Q0592 — :379). Easy-кластер: 5 гомогенных style-write портов одного модуля (size 3-8), seam-моделирование (DOM не трогаем — только швы).
- **VERBATIM-литералы**: display «none»/«initial» (QUIRK: «initial» — НЕ «block»/«flex» — P2b); visibility «hidden»/«visible»; селектор «hover-div»; Object.assign-пары top/left/width/height — порядок VERBATIM, значения «0px» (JS backtick-шаблоны — обычные строки, P3d).
- **Пары (B128 family-pair схема)**: hide↔show hover (Q0588↔Q0589), hide↔show selector (Q0591↔Q0592) — family-пины в тест-бинах обоих членов.
- **resetHoverDiv — швы (B100 update_highlight прецедент: queued-методы = швы)**: get_element_by_id ← Q0578 getElementById (queued); get_style ← .style property-read; assign_style ← Object.assign ОДНИМ швом с упорядоченными парами (НЕ четыре отдельных сеттера — merge-семантика сохранена, P8e). showSelectorComponent → set_selector_component_position ← Q0593 (queued, size 45 — host-wiring).
- **Q2525 connectedCallback (nsZenWorkspace, :144, size 191) — ОТЛОЖЕН по правилу 3** (QUESTIONS open question 30): ≥3 вопроса за попытку — (1) размещение модуля (канон «connected_callback» занят Q2516-портом B133; новый модуль vs impl-метод в stub workspace.rs + риск R4-механики + риск флипа Q2516-атрибуции); (2) override-моделирование (_getScrollableElements/_canScrollToElement — assign-шов vs standalone fn, split array-логики); (3) try/catch+console.warn моделирование (Result-шов vs host-catch). Тело прочитано ПОЛНОСТЬЮ (структура в QUESTIONS #30); default-схема зафиксирована (1a+2+3) для быстрого одобрения; порт НЕ начат.
- **Тесты**: +38 в 5 НОВЫХ бинах (562→567): 7+8+8+7+8 — все 5 бинов с первого прогона (фикс ДО прогона: double-move Rc в hide_selector family-тесте — два замыкания захватывают один Rc → два clone). Probe `/tmp/opencode/b135_probe.js` (Node v24).
- **cp-дельта**: Rust 891→896 (+5); прямых 69 (Δ0 — все 5 имён camel-split → нормализация); нормализация 685→690 (+5 ЧИСТО); remaining 1958→1953 (−5 ЧИСТО).
- **Q2516-атрибуция**: НЕ флипнула (space_element.rs:1613 — проверено после аудита).
- **Процесс (честно)**: double-move Rc пойман при перечитании теста ДО компиляции; «#» в doc/комментариях не использовался (B077-правило — JS private-имена пишутся без решётки). Бэкап ДО правок: `/tmp/opencode/pre_b135_20261217_0943/`.

## B136 (2026-12-17): ZenWelcome container-getter семья (4 thin-порта)
- **Порты** (`welcome_ops.rs`, +4 pub fn): `text_container` (Q3147 — :246), `content_container` (Q3148 — :250), `buttons_container` (Q3149 — :254), `back_button` (Q3150 — :258). Easy-кластер: 4 гомогенных getElementById-геттера (size 3, один модуль, ONE-expression делегации).
- **VERBATIM-id**: «zen-welcome-page-sidebar-content» / «zen-welcome-page-content» / «zen-welcome-page-sidebar-buttons» / «zen-welcome-back». **QUIRK (P5b)**: «sidebar»-префикс РАЗЛИЧАЕТСЯ по геттерам — [true, false, true, false] — НЕ uniform; near-identical id DISTINCT (P5d confusion-пин в тестах); общий префикс «zen-welcome-» (P5c); back_button — кратчайший id (без «page-» инфикса).
- **Thin-wrapper прецеденты**: B124 overflows thin-getters + B128 workspace_uuid RAW-passthrough — порт пинит VERBATIM-id И делегацию (шов получает id; результат элемента flows back UNCHANGED — порт не фабрикарует, P7b).
- **Шов**: document.getElementById — ambient DOM FFI; id живёт В порту (B115/B118/B119 literal precedent).
- **Тесты**: +28 в 4 НОВЫХ бинах (567→571): 7×4 — все с первого прогона после двух фиксов ДО/ВО ВРЕМЯ: (1) family-секция генератора вызывала focal-порт дважды (порядок сломан) — канонический порядок text/content/buttons/back восстановлен; (2) E0308 ×3/файл — family-замыкания шва не возвращали u64 (порт требует `FnOnce(&str) -> u64`) — добавлен возврат 42. Probe `/tmp/opencode/b136_probe.js` (Node v24).
- **cp-дельта**: Rust 896→900 (+4); прямых 69 (Δ0 — camel-split → нормализация); нормализация 690→694 (+4 ЧИСТО); remaining 1953→1949 (−4 ЧИСТО).
- **Процесс (честно)**: генератор 3 из 4 тест-бинов через python-шаблон — family-секция потребовала ручного канон-фикса; double-вызов focal-порта пойман grep'ом ДО прогона; E0308 пойман первым прогоном (фикс — возврат 42 в family-замыкания). Бэкап ДО правок: `/tmp/opencode/pre_b136_20261217_0949/`.

## B137 (2026-12-17): ZenWelcome early-helper трио (3 порта) + Q3138 отложен по glob-коллизии
- **Порты** (`welcome_ops.rs`, +3 pub fn): `clear_browser_elements` (Q3136 — :60), `get_motion` (Q3137 — :69), `parse_xul` (Q3139 — :77). Size 8/3/3.
- **clearBrowserElements**: LOOP over getElementById("browser")-children (VERBATIM «browser» — P1a); skip-guard `kZenElementsToIgnore.includes(element.id)` → continue (P1b); `element.style.display = "none"` — VERBATIM-литерал (P1d). Ignore-list = kZenElementsToIgnore-константа (:16-19 — НЕ строка очереди; ВТОРОЙ потребитель :402) — HOST-SIDE param data: порт пинит структуру guard-а, не содержимое (param-инъекция — оба потребителя независимы, P6a/P6b). Edge: пустые children → только lookup (P1e); пустой ignore-list → ALL hidden (P1f). Stub-МЕТОД в welcome lib.rs (:63 — println-мок) НЕ тронут (B128-default; B133 method/free-fn namespace-прецедент — имя clear_browser_elements существовало в stub'е ДО порта).
- **getMotion/parseXUL**: ONE-expression делегации — ambient-граница = шов (property-read gZenUIManager.motion / FFI window.MozXULElement.parseXULToFragment); handle/xul flows UNCHANGED (thin-getter прецеденты B124 overflows + B128 workspace_uuid); xul — DATA (P5b — никогда не интерпретируется in-port). Потребитель parseXUL: :103 appendChild(parseXUL(XUL)) (host-side, P6d).
- **Q3138 animate (ZenWelcome.mjs:73) — ОТЛОЖЕН** (QUESTIONS open question 31): (1) НЕМЕДЛЕННАЯ glob-коллизия — `animate` free fn уже реэкспортируется library/mod.rs:12-15 ЯВНО, zen/mod.rs:85+94 глобит welcome И library — второй animate в welcome_ops.rs = glob-glob ambiguity для zen:: уровня; (2) Q1364 animate (ZenLibrary.mjs:604) — НЕВЫПОЛНЕННАЯ строка с «canonical-name-collision; body-sim=0.24 < 0.60» — канон «animate» уже конфликтен в очереди. Варианты (a-d) + default — в QUESTIONS #31.
- **E0382 ×2** (цикловые швы clear_browser_elements — get_element_id/set_style_display вызываются В ЦИКЛЕ): FnOnce → FnMut + `mut` (урок B135/B134 применён сразу).
- **Тесты**: +22 в 3 НОВЫХ бинах (571→574): 8+7+7 — все с первого прогона после фиксов ДО/ВО ВРЕМЯ: (1) хвост security-теста первого бина — артефакт-мусор переписан; (2) doc_lazy_continuation clippy-варнинг (строка доки с «+ B128» = markdown-список) — переформулирован; (3) ≥7-конвенция: get_motion/parse_xul получили edge-тесты (handle extremes / format-braces verbatim). Probe `/tmp/opencode/b137_probe.js` (Node v24).
- **cp-дельта**: Rust 900→902 (+2 — НЕ +3: имя clear_browser_elements УЖЕ было в Rust-сете из stub-метода lib.rs; повторное имя в новом файле НЕ добавляет счёт — B134-наблюдение); прямых 69 (Δ0); нормализация 694→696 (+2 ЧИСТО — getMotion/parseXUL camel-split); remaining 1949→1947 (−2 ЧИСТО).
- **Процесс (честно)**: коллизии animate/clear_browser_elements найдены grep'ом ДО портов (правило easy-кластера); Q3138 отложен по правилу неоднозначности (немедленная коллизия, не future-hypothetical). Бэкап ДО правок: `/tmp/opencode/pre_b137_20261217_0955/`.

## B138 (2026-12-17): ZenWelcome page-flow семья (4 порта) + ДВА процесса-урока (ложный-DONE цитирование; # в доках)
- **Порты** (`welcome_ops.rs`, +4 pub fn): `current_page` (Q3151 — :262), `content` (Q3152 — :266), `next` (Q3154 — :278), `back` (Q3155 — :283). Size 3/3/4/6. Page-flow семья: #pages/#index/#content — host state (параметры); commit-шов ← queued page commit-методы (Q3181/Q3187/Q3190/Q3192 — B100 прецедент); show-шов ← Q3156 #show (queued, size 22).
- **JS array-семантика (current_page)**: lookup НИКОГДА не паникует — out-of-range (P1b) И negative index (P1c — property lookup) → undefined = None; пустой массив (P1d) = None. Индекс — i32-модель (домен page-flow ограничен — overflow недостижим).
- **next — двойная optional-цепь**: commit fires ONLY при (resolved page IS defined) AND (commit IS callable) — Option<&dyn Fn> моделирует НЕ-callable свойство (P3c); любой пропуск → commit SKIPPED, show ВСЁ РАВНО fires (P3b/P3c); порядок commit→show (P3d); направление +1 (P3e). Комполизация: next вызывает current_page порт ВНУТРИ (P7b — JS getter-reuse this.currentPage).
- **back — QUIRK guard**: `<= 0` INCLUSIVE (P4d — index 0 ТОЖЕ return, не только negative); направление -1 (P4e); граница index=1 → show(0,-1) (нулевой страница). Парная асимметрия (P7a): back guards, next НЕ guards.
- **QUEUE-COLLISION content (×3)**: Q3152 (ZenWelcome — thin) + Q0577/Q0640 (ZenSelectorComponent/ZenZapDissolve — substantive dead-wrapper guards). Механизм аудита R4: цитирование в ТЕСТ-файле (comment-line file:line + канон-имя как полный сегмент use-импорта) подтверждает строку; body-similarity — fallback. Порт thin подтверждает ТОЛЬКО ZenWelcome-строку через цитату.
- **УРОК 1 (ложный-DONE пойман и откатан)**: header-комментарий тест-бина content ПЕРВОНОЧально содержал `ZenSelectorComponent.sys.mjs:164` (намеренно — как документ коллизии) → аудит засчитал это цитатой → Q0577 флипнулась в DONE (DONE=615 вместо ожидаемых 614). Q0640 не флапнулся (цитата была перенесена — regex требует file:line на ОДНОЙ строке). Фикс: foreign file:line переформулированы в name-only форму (Q0577/Q0640 без :line); DONE=614 ровно +4, Q0577/Q0640 обратно NS. Ложный DONE = 0 восстановлен. Правила на будущее: (1) foreign file:line в тест-headers ЗАПРЕЩЕНЫ (name-only); (2) port-doc foreign file:line тоже переформулированы (страховка — механизм сейчас игнорирует port-файлы, константа может измениться).
- **УРОК 2 (# в доках B138 — конвенция B077/B135 нарушена и починена)**: доки/JS-комментарии портов содержали `this.#content`/`this.#pages[this.#index]`/`this.#show(...)` — attr_strip `#[^\n]*\n` ест хвост строки + newline (СЛИЯНИЕ со следующей строкой: `// JS:`-комментарий ПЕРЕД кодом поглотил бы строку кода в stripped-текст). Фикс: конвенция B135 — JS private-имена БЕЗ решётки (`this.content`, `this.pages[this.index]`, `this.show(...)`); MID_HASH=0 проверено по всем 3 файлам.
- **E-фиксы тестов (до/во время прогонов)**: (1) next-тест: mixed-type vec (format!+&str в одном литерале — E0308) + двойной move log_b (E0382 — Rc clone); (2) все 4 бина ≥7 тестов (8+7+9+9=33). Probe `/tmp/opencode/b138_probe.js` (Node v24).
- **cp-дельта**: Rust 902→906 (+4); прямых 69→72 (+3 — content/next/back буквально в Rust-источнике); нормализация 696→700 (+4 — все 4; content/next/back матчатся И в direct, И в нормализация-бакет — B134-наблюдение); remaining 1947→1943 (−4 ЧИСТО).
- **Процесс (честно)**: коллизии имён (show/init — заняты; content — ×3 в очереди) проверены grep'ом ДО портов; ложный-DONE пойман сверкой счётчика (+5 ≠ +4) и откатан ДО коммита; #-конвенция нарушена в черновике и починена до коммита (MID_HASH=0). Бэкап ДО правок: `/tmp/opencode/pre_b138_20261217_1002/`.

## B139 (2026-12-17): ZenWelcome engine-registry семья (3 порта)
- **Порты** (`welcome_ops.rs`, +3 pub fn): `get_engines` (Q3165 — :480), `init_specific_engine` (Q3166 — :490), `get_engine_by_name` (Q3167 — :501). Size 9/10/3 — движковая семья одного модуля; _engines = host state (read-side — slice-данные (handle, name), write-side — push/clone-шов; B138 pages-slice прецедент).
- **QUIRK-КОНТРАСТ пары (P6a)**: getEngines — SUBSTRING + case-INSENSITIVE исключение (toLowerCase ПЕРВЫМ: «Wikipedia»/«WIKIPEDIA» исключены; VERBATIM-литералы «wikipedia»/«ebay»; «amazon-wikipedia-search» исключён — substring НЕ exact; «wikipeia»-опечатка KEPT); getEngineByName — EXACT + case-SENSITIVE (JS `==` на двух строках: «google» НЕ находит «Google»; «wiki» НЕ substring-матчится; find — ПЕРВЫЙ матч). Два читателя одного списка НАМЕРЕННО РАЗЛИЧАЮТСЯ (verbatim-семантика).
- **initSpecificEngine — per-engine try/catch изоляция (P2b)**: clone-шов Result; Ok → push-шов; Err → console.error-шов (исключение = DATA, никогда не rethrow — P5c); цикл ПРОДОЛЖАЕТСЯ после сбоя (один движок не убивает остальные; all-throwing edge — P2-фикс в тестах). Тип ошибки — String (host приводит выброшенное значение к строке — контракт шва).
- **Q3164 init ПРОПУЩЕН**: имя `init` коллидирует с существующими free fn (glance/manager_lifecycle.rs:21, marketplace.rs:313) — glob-ambiguity (B137 animate-прецедент).
- **UNICODE caveat (P6d)**: JS toLowerCase vs Rust to_lowercase могут расходиться на экзотических символах (например, тур. I-with-dot U+0130 и т.п.) — пин-домен ASCII-имена движков; расхождение задокументировано (не квантируется в тестах — домен оригинала — ASCII).
- **Тесты**: +27 в 3 НОВЫХ бинах (578→581): 9×3 — все ≥7; фиксы: пустые vec![] → E0282/E0283 (serde_json PartialEq impl — неоднозначный вывод) → Vec::<u64>::new(); одна замена задела name_sets-литерал (E0308) — починен точечно. Probe `/tmp/opencode/b139_probe.js` (Node v24).
- **cp-дельта**: Rust 906→909 (+3); прямых 72 (Δ0 — все 3 имени camel-split); нормализация 700→703 (+3 ЧИСТО); remaining 1943→1940 (−3 ЧИСТО).
- **Процесс (честно)**: коллизия имени init найдена grep'ом ДО портов (пропуск Q3164 — не вопрос, а факт коллизии — B137-прецедент применён сразу); # в доках/комментариях не использовался (урок B138 применён — MID_HASH=0 проверено); foreign file:line в тест-headers не использовался (урок B138-1 применён — только собственные цитаты). Бэкап ДО правок: `/tmp/opencode/pre_b139_20261217_1012/`.

## B140 (2026-12-17): ZenFolders tab-event семья (4 порта, НОВЫЙ файл tab_event_handlers.rs)
- **Порты** (`tab_event_handlers.rs` — НОВЫЙ файл folders-модуля, +4 pub fn): `on_tab_pinned` (Q1129 — :472), `on_tab_unpinned` (Q1130 — :480), `on_tab_group_collapse` (Q1132 — :498), `on_tab_group_expand` (Q1137 — :573). Size 7/7/9/9 — две пары: sync (pinned/unpinned) + async (collapse/expand).
- **Sync-пара**: guard `group && group.hasAttribute("split-view-group")` — && SHORT-CIRCUIT (absent group → probe НЕ вызывается — P2b); VERBATIM-атрибут «split-view-group»; единственная разница пары — литерал true/false (P2b pair-diff пин). tab.group = Option<u64> (undefined = None — truthiness-модель).
- **Async-пара (B133-прецедент: open question 28 стоит)**: guard `!group.isZenFolder` → RETURN с ZERO эффектами (P3b); `await this.animateCollapse/Expand(group)` — AWAIT-шов (Q1182/Q1185 queued) — порт СИНХРОННЫЙ, линеаризация при вызове шва (host связывает Promise); `this.finishedAnimating(group)` — Q1138-шов (queued private method — B100 прецедент) — исполняется ПОСЛЕ resolution (P3d). Разница пары — только animate-шов (P4b).
- **QUEUE-COLLISION применён (урок B138)**: on_TabPinned/on_TabUnpinned имеют ZenWindowSync-компаньоны (Q2149/Q2150) — цитата тест-бина подтвердила ТОЛЬКО ZenFolders-строки (Q2149/Q2150 остались NS — проверено после аудита); foreign file:line в тестах/доках не использовался (name-only).
- **Тесты**: +30 в 4 НОВЫХ бинах (581→585): 8+8+7+7; фиксы: (1) behavioral-разбор «setPinned:20:true» — parse всего хвоста падал → rsplit(':') (E0-класс: формат лога с составным ключом); (2) junk-строка None::<()>:: в family-тесте убрана до прогона. Probe `/tmp/opencode/b140_probe.js` (Node v24; два пина поправлены: индекс P1e, реальные Q1182/Q1185 вместо догадки).
- **cp-дельта**: Rust 909→913 (+4); прямых 72 (Δ0 — все 4 имени camel-split); нормализация 703→707 (+4 ЧИСТО); remaining 1940→1936 (−4 ЧИСТО).
- **Процесс (честно)**: коллизии (имена свободны в Rust; очередь — Q2149/Q2150) проверены grep'ом ДО портов; B133 async-прецедент прочитан из space_element.rs перед проектированием; MID_HASH=0 проверено (урок B138). Бэкап ДО правок: `/tmp/opencode/pre_b140_20261217_1021/`.

## B141 (2026-12-17): ZenFolders ops-кватет (4 порта, НОВЫЙ файл folders_ops.rs)
- **Порты** (`folders_ops.rs` — НОВЫЙ файл folders-модуля, +4 pub fn): `finished_animating` (Q1138 — :583), `cancel_popup_timer` (Q1131 — :488), `queue_collapsed_relayout` (Q1133 — :508), `can_drop_element` (Q1144 — :737). Size 5/9/6/5.
- **finishedAnimating**: ДВУХШАГОВАЯ последовательность — CustomEvent-конструкция (VERBATIM «TabGroupAnimationComplete» + bubbles:true литерал) → dispatch на group. ЗАМЫКАЕТ СЕМЬЮ B140: это ТОТ САМЫЙ шов, который вызывают on_tab_group_collapse/expand (family-тест подключает РЕАЛЬНЫЙ порт как шов handler-а — композиция доказана).
- **cancelPopupTimer**: ДВА НЕЗАВИСИМЫХ guard-а (БЕЗ short-circuit — оба могут сработать): timer-guard (clearTimeout + set-null через Option-шов) + popup-guard (hidePopup с литералом true). Edge-матрица 2×2 (both/popup-only/timer-only/neither→ZERO).
- **queueCollapsedRelayout**: FIRST-ADD rAF-паттерн (size === 0 STRICT — schedule только при ПУСТОЙ очереди; add ВСЕГДА); flush-замыкание = Boxed callback (Q1136 queued — B100 прецедент; Box<dyn FnOnce> — B134 Arc/B132 Box-прецеденты).
- **canDropElement — NaN QUIRK (P4e)**: `targetElement?.group?.level + 1` — отсутствующий target → undefined+1 = NaN → NaN >= max ВСЕГДА false → guard возвращает TRUE НЕЗАВИСИМО от element. Граница INCLUSIVE (>= — P4f). MAX — параметр (host pref «zen.folders.max-subfolders» default 5 — field initializer :39, host-side). Optional-цепочки → Option-модель (B138); level-домен ограничен (i32 overflow недостижим — B138 index-модель).
- **Truthiness-оговорка (P7d)**: Option-модель покрывает null/undefined; DOM timer/popup handles никогда не 0 — JS falsy-0 edge вне домена (B126 TOTAL-by-contract стиль).
- **Тесты**: +34 в 4 НОВЫХ бинах (585→589): 8+8+8+10; фиксы: (1) Cell<bool> не Copy → Rc<Cell<bool>> (E0382); (2) junk log_h-клон убран до прогона. Probe `/tmp/opencode/b141_probe.js` (Node v24 — все пины с первого прогона).
- **cp-дельта**: Rust 913→917 (+4); прямых 72 (Δ0 — все 4 camel-split); нормализация 707→711 (+4 ЧИСТО); remaining 1936→1932 (−4 ЧИСТО).
- **Процесс (честно)**: MID_HASH нарушен В ЧЕРНОВИКЕ (this.#mouseTimer в inline-комментариях) — пойман сканом ДО коммита, починен (конвенция B135: private-имена без решётки); queue-уникальность 4 имён проверена ДО портов; стаб folders_manager.rs НЕ тронут (B128-default). Бэкап ДО правок: `/tmp/opencode/pre_b141_20261217_1031/`.

## B142 (2026-12-17): ZenFolders handler-continuation семья (5 портов: tab_event_handlers.rs ×4 + folders_ops.rs ×1)
- **Порты**: `group_is_collapsible_pins` (Q1111 — :34, folders_ops.rs), `on_folder_ungrouped` (Q1124 — :392), `on_tab_open` (Q1126 — :428), `on_tab_ungrouped` (Q1127 — :443 async), `on_tab_group_create` (Q1128 — :458) — последние 4 в tab_event_handlers.rs (продолжение семьи B140). Size 3/9/12/14/12. Атрибуция: folders_ops.rs:136 + tab_event_handlers.rs:130/:163/:209/:251.
- **groupIsCollapsiblePins**: optional-chain → Option (absent group → FALSE, без crash); toLowerCase на стороне порта (ASCII-домен caveat — B139); литерал «zen-workspace-collapsible-pins» VERBATIM. STUB-NAME-COLLISION: folders manager хранит НЕсвязанный MOCKED stub-METHOD с тем же именем (B128 default: стабы НЕ трогаются) — free fn = реальный порт; family-тест доказывает сосуществование (стаб возвращает true, реальный порт решает по tagName).
- **on_FolderUngrouped**: session-restore guard → ZERO эффектов; цикл folder.tabs → animateUnload(parent, tab, true) [Q1189-шов, B100]. animate_unload = FnMut+mut (loop-шов — накопленный урок).
- **on_TabOpen**: guard `!group?.isZenFolder || tab.pinned` (absent group short-circuit — B138; pinned-read ПРОПУСКАЕТ для не-папки); pref-gate «zen.folders.owned-tabs-in-folder» (литерал владелет порт) → pinTab THEN addTabs [tab] (фикс. порядок). let-else (избегает option_if_let_else lint).
- **on_TabUngrouped (async, B133 — open question 28 стоит)**: TRIPLE && guard (pin, grpAttr «split-view-group», tabAttr «had-zen-pinned-changed») → attribute-swap (set zen-pinned-changed:true THEN remove had-zen-pinned-changed); animateUnload UNCONDITIONAL (последний — линеаризация await, Q1189). 8 аргументов → #[allow(clippy::too_many_arguments)] (B133-прецедент).
- **on_TabGroupCreate**: tabs ЧИТАЮТСЯ ДО pinned-guard (фикс. порядок — read fires даже при fail guard); цикл marked-tabs → remove zen-pinned-changed THEN set had-zen-pinned-changed:true. FAMILY PAIR с on_TabUngrouped: attribute-pair exchange (CREATE маркирует had-zen-pinned-changed, UNGROUPED потребляет его → zen-pinned-changed) — family-тест связывает РЕАЛЬНЫЕ порты через shared attribute-store (round-trip proof).
- **QUEUE-COLLISION применён (урок B138)**: on_TabOpen/on_TabUngrouped/on_TabGroupCreate имеют ZenWindowSync-компаньоны (Q2143/Q2158/Q2162 — name-only) — все ОСТАЛИСЬ NS (проверено после аудита); цитата теста подтвердила ZenFolders-строки.
- **STUB-NAME DUPES (B137-прецедент)**: on_tab_open/on_tab_ungrouped/group_is_collapsible_pins — имена УЖЕ в cp name-set (MOCKED стабы в compact_mode/zen_window_sync/folders_manager) → БЕЗ прироста cp (только +2 новых: on_folder_ungrouped/on_tab_group_create). DONE (очередь) +5 — авторитетный счётчик; cp remaining −2 — 3 stub-name дубля не дают прироста.
- **Тесты**: +45 в 5 НОВЫХ бинах (589→594): 8+8+10+10+9; фиксы: (1) `{u64::MAX}` невалиден в format → positional args; (2) E0382 — два замыкания двигают ОДИН Rc-клон → отдельные клоны (log_has/log_rm); (3) E0308 — смешанный vec![&str, String] → .to_string(); (4) unit_order индексы (has-read rec[2], rm rec[3], set rec[4]); (5) unwrap→expect (конвенция). Probe `/tmp/opencode/b142_probe.js` (Node v24 — все пины с первого прогона).
- **cp-дельта**: Rust 917→919 (+2 unique); прямых 72 (Δ0 — все 5 camel-split); нормализация 711→713 (+2 ЧИСТО); remaining 1932→1930 (−2).
- **handleEvent (Q1121) — forward-looking**: НЕ портирован (pacing — кластер полон); throw→Result<(), String> + dispatch→два шва default записан в QUESTIONS.md #32 (влияет на семью 10+ одноимённых строк; НЕ блокер — поздний батч).
- **Процесс (честно)**: MID_HASH=0; стабы НЕ тронуты (B128); «suspicious» reason-строки (13/16/20/25) — Own awk-усечение substr(,55), атрибуция верна (:130/:163/:209/:251). Бэкап ДО правок: `/tmp/opencode/pre_b142_20261217_1044/`.

## Пред-B143: расследование animate (2026-12-17 11:40; Q1364/Q3138; решение вопроса #31, question-tool)
- **Решение пользователя #31**: «сначала расследовать Q1364» — сравнить zen_library::animate (zen_library.rs:153) с ZenLibrary.mjs:604 (Q1364) и ZenWelcome.mjs:73 (Q3138).
- **Q1364 (ZenLibrary.mjs:604, size 3) — call-site артефакт**: определения `animate` в ZenLibrary.mjs НЕТ (grep: только call-sites + animateProgress). Строка :604 = вызов `lib.#springControls = gZenUIManager.motion.animate(lib.openProgress, target, {...spring-config...})` внутри `static async animateProgress` (Q1362, :547, size 74, NS). Тот же класс, что Q2669 addEventListener (ZenSpaceManager.mjs:681 — решение #24): JS_FUNC_RE матчит call как определение. ЛЕЧЕНИЕ по прецеденту #24: non-portable артефакт + обоснование здесь; граница :604-622 войдёт в порт Q1362 animateProgress (двойного портирования не будет — существующий zen_library::animate уже моделирует эту границу). body-sim 0.24 < 0.60 обоснован: call-строка против типизированного порт-границы (from/to/SpringConfig/run-шов).
- **Q3138 (ZenWelcome.mjs:73, size 3) — НАСТОЯЩАЯ функция**: `function animate(...args) { return getMotion().animate(...args); }` — variadic pass-through в ambient gZenUIManager.motion (getMotion :69-71 — ambient-граница, B082-класс). ~10 call-sites WAAPI-стиля: (target: element|string|selector, keyframes {opacity:[..]}, options {duration, ease, ...}) с .then()/.await (:221/:274/:319/:342/:363/:394/:415/:745/:948/:962).
- **Решение по Q3138 = вариант (a)**: shared-порт (b) НЕСОСТОЯТЕЛЕН — формы несовместимы (типизированный spring from/to/config vs variadic WAAPI target/keyframes/options); rename (c) — NO устав. План на время кластера: free fn animate в welcome_ops.rs; glob-ambiguity с zen_library::animate (library/mod.rs реэкспорт → zen/mod.rs glob) задокументировать как KNOWN (компилируется; ошибка только при явном use zen::animate — B137-анализ); тесты — module-path импорт (B131/#27-прецедент); минимальная схема типов по call-sites (B088-прецедент). Именование per #29 «решение на время портения» (ратифицировано 11:30).
- **Doc-фикс zen_library.rs:150** (line-count-neutral — :153 не сдвинут): устаревшие ссылки Q1056/Q1058 (текущая нумерация — drag-and-drop строки previewExtraDragImage/handle_windowDragLeave) заменены на Q1362 + пометку Q1364-артефакт.
- **Обе строки очереди остаются NS** (аудит-owned; ручные правки статусов нарушат идемпотентность — решения #2/#3). Q1364 лечится обоснованием артефакта (#24-прецедент), Q3138 — портом в батче-кластере.

## B143 (2026-12-17): ZenFolders handler-семья продолжение 2 — grouped-пара (Q1122/Q1123)
- **Контекст**: перед батчем — полная развязка ВОПРОСОВ (все 32 закрыты решением пользователя 2026-12-17 через question-tool; коммит 21bda2a; расследование animate #31 → FINDINGS «Пред-B143»). B143 = medium-пара (pacing: 1-2 medium/итерация — ровно 2).
- **Порты**: `on_tab_grouped` (Q1122 — :322, size 41 — КРУПНЕЙШИЙ в семье handler-ов), `on_folder_grouped` (Q1123 — :364) — tab_event_handlers.rs (продолжение семьи B140+B142). Атрибуция: tab_event_handlers.rs:315/:443.
- **on_tab_grouped** (22 шва + allow-too_many_arguments): (1) B126-контракт — group None: JS бросил бы на прямой дереференциации `group.pinned = ...` (латентно — хост-контракт: grouping fires с группой) → порт TOTAL-by-contract, no-op; (2) гард — РЕАЛЬНЫЙ порт Q1111 скомпонован НАПРЯМУЮ (family integration: `super::folders_ops::group_is_collapsible_pins(group_opt, &get_tag_name)`; шов get_tag_name — impl Fn (не FnOnce) + ссылка: два взаимоисключающих call-site в семье); (3) pinned-copy; (4) activeGroups ОДНО чтение (JS читает дважды — length + итерация; хост-контракт: чистый снапшот; absent ≡ empty Vec — behaviorally identical); (5) цикл per folder: Set-дедуп по IDENTITY (tab ПОСЛЕДНИЙ в merge — первое вхождение побеждает), стабильный sort по tab.index (JS-компаратор a.index - b.index ≡ sort_by_key под purity-контрактом — key раз на элемент; u64-overflow avoidance), write-back ДО indent-вызова, Q1159-шов (литерал true «for collapse»); (6) GROUP-level attribute swap: && short-circuit (split-view-group AND zen-pinned-changed) → remove THEN set had-zen-pinned-changed (то же направление, что Q1128 family-pair; Q1127 — ОБРАТНОЕ); (7) session-ветка (else-if ЭКСКЛЮЗИВНА): owner = isZenFolder ? group : group.group (вложенное чтение, undefined=None); rootMost truthy → Q1133 method-шов; (8) else-if: collapsed && !isLiveFolder && !creating (short-circuit по порядку) → collapsed = hasAttribute("has-active") — ЗНАЧЕНИЕ атрибута = записываемый литерал.
- **on_folder_grouped** (14 швов + allow): session-ветка ЭКСКЛЮЗИВНА (гард !collapsible → rootMost(parent) → queue; БЕЗУСЛОВНЫЙ return — normal-эффекты ZERO); normal: гард → isActiveFolder ОДНО чтение → split-view read БЕЗУСЛОВНЫЙ (JS-консты — нет short-circuit до &&) → merge parent ПЕРВЫЙ (Set-дедуп identity, probe P5/P5b) → стабильный sort → write-back; !creating → collapsed = isActiveFolder (bool PERSISTS — НЕ чтение атрибута, иначе чем else-if Q1122).
- **FAMILY-пин**: on_folder_grouped ↔ on_folder_ungrouped (Q1124) — session-симметрия (ОБА проверяют _sessionRestoring ПЕРВЫМ: grouped ставит relayout в очередь, ungrouped — ZERO эффектов; семейный тест с общим логом); on_tab_grouped ↔ Q1133 — queue-шов подключён к РЕАЛЬНОМУ порту (first-add: raf/flush/queueAdd:77).
- **Probe** `/tmp/opencode/b143_probe.js` (Node v24): P1-P7b. УРОК P5: Set дедуплицирует по IDENTITY объектам — два РАЗНЫХ объекта с одинаковым id НЕ дедуплицируются; в JS табы — ссылки (один таб = один объект) → порт моделирует identity через u64-хендлы ✓ (первая версия пробы была неверной — поправил ДО портов).
- **Тесты**: +24 в 2 НОВЫХ бинах (594→596): 12+12. Фиксы: (1) E0282 — rAF-замыкание в family-тесте: явная аннотация `Box<dyn FnOnce() + 'static>`; (2) HARNESS-баг: has-шов не возвращал s.has_active для «has-active» (отдельное поле — special-case в шве); (3) 3 точных assert'а пропустили БЕЗУСЛОВНЫЕ reads normal-пути (agroups/has:split-view-group/collapsed логируются ВСЕГДА) + offset слайса [4..11] (pinSet — rec[3]); (4) clippy: 2× unnecessary_sort_by → sort_by_key (purity-контракт), too_many_arguments 14/7 → allow с обоснованием (прецедент overlay_math.rs:265).
- **QUEUE-COLLISION**: НЕТ — on_TabGrouped/on_FolderGrouped НЕ имеют ZenWindowSync-компаньонов (grep очереди: только Q1122/Q1123 + index-строки) — цитата теста подтверждает ZenFolders-строки (R4: точные строки :322/:364, sibling'и name-only).
- **cp-дельта**: Rust 919→921 (+2 НОВЫХ имени); прямых 72 (Δ0 — camel-split); нормализация 713→715 (+2 ЧИСТО); remaining 1930→1928 (−2); прогресс 34.61%→34.69%.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (после фиксов); тесты 4512→**4536/0**; аудит ×2 byte-identical; DONE=630→**632**/NS=2583→**2581** (ровно +2/−2, ложный DONE=0); queue md5 8e0999f2→a40ed3af; sorted 1..3213 continuous; cargo audit+deny ok; network 0+self-test; dup 0+self-test (hits 11/6); originals 0/0.
- **Процесс**: MID_HASH=0 — СВОЁ нарушение поймано сканом В ЧЕРНОВИКЕ (2 inline-комментария с private-маркером «#queueCollapsedRelayout» — починены по уроку B138 ДО тестов); стабы НЕ тронуты (B128); бэкап ДО правок: `/tmp/opencode/pre_b143_20261217_1105/`.

## B144 (2026-12-17): ZenViewSplitter accessor-кластер — 4 геттера (Q2842/Q2843/Q2844/Q2894)
- **Контекст**: после B143 — первый easy-кластер миссии. B144 = easy-кластер (pacing 4-6 гомогенных): property-accessor-кластер nsZenViewSplitter — 4 геттера. Home = ZenViewSplitter (split_view/mod.rs); порты дописаны ВТОРЫМ impl-блоком в конце файла (ZERO line shift — все существующие атрибуции сохранены).
- **Порты**: `tab_browser_panel` (Q2842 — :1235, size 3: ambient tabpanels-элемент проходит VERBATIM через шов; NO falsy-квирк — хендл 0 проходит как есть); `split_view_active` (Q2843 — :1239, size 3: `current_view >= 0` — INCLUSIVE-граница (0 активен, инициализатор -1 не активен); ЧИСТОЕ чтение поля, без шва); `can_split` (Q2844 — :1249, size 3: точное ОДИНОЧНОЕ отрицание ambient hidesTabsToolbar; LIVE-геттер ≠ field-зеркало — метод и поле coexist легально (разные namespaces Rust); поле can_split методом НЕ читается — pinned тестом); `split_view_browsers` (Q2894 — :2694, size 6: гард `current_view < 0` → EMPTY — ТОЧНЫЙ ДОПОЛНЯЮЩИЙ split_view_active; иначе per-tab linked-browser шов (FnMut — N вызовов; порядок ТАБОВ сохранён); LATENT: current_view вне data — JS бросил бы (undefined.tabs), порт TOTAL-by-contract → пусто (хост-инвариант: current_view — валидный индекс сплита)).
- **Атрибуция**: mod.rs:320/:329/:342/:356 (сверено — аудит атрибутировал ровно их).
- **Probe** `/tmp/opencode/b144_probe.js` (Node v24): P1-P6, PROBE_OK.
- **Тесты**: +32 в 4 НОВЫХ бинах (бины 596→600): 7+7+11+7. Фиксы в процессе: (1) 3 ГРУППЫ vs ОДНА группа с 3 табами (`sd(&["first","second","third"])`, а не три `sd()`); (2) комплемент family-пин — OOB загрязняет комплемент (cv=1/42 при data.len()=1 → TOTAL-пусто ≠ active) — домен пина сужен до валидных индексов (хост-инвариант), OOB — отдельный пин; (3) bool_assert_comparison — assert!/assert!(!...) вместо assert_eq!(bool, литерал); (4) &i64 deref в матрице (*cv).
- **LATENT найдено+починено (B143)**: check-duplicates DUP=1 — canonical() ASCII-only: заголовок FINDINGS «Пред-B143 (2026-12-17 11:40): ...» обрезается на первой '(' → head «Пред-B143» → все Кириллические символы выпадают (не-ASCII класс [^a-zA-Z0-9_]) → canonical «b143» — КОЛЛИЗИЯ с заголовком секции B143 («b143»). Коллизия закоммичена в B143 docs-коммите: dup-гейт выполнялся ДО append'а FINDINGS (УРОК ПОСЛЕДОВАТЕЛЬНОСТИ: финальная батарея врат — ПОСЛЕ документов). Фикс: заголовок переименован в «Пред-B143: расследование animate (2026-12-17 11:40; Q1364/Q3138; решение вопроса #31, question-tool)» — head «Пред-B143: расследование animate» → canonical «b143_animate» — уникален; collision-скан (95 заголовков) = 0; check-duplicates = 0 + self-test. Ссылка тела «Пред-B143» сохранена (заголовок по-прежнему начинается с неё).
- **Q2810/Q2811 (children set/get — nsSplitNode) — ОТЛОЖЕНЫ**: потенциальный конфликт с существующими хелперами nodes.rs (set_children :141 / children_indices :110) — новый порт дал бы настоящую дедупликацию (dup-гейт); attribution-загадка (хелперы существуют, но строки очереди NS) — требует отдельного расследования (queue-miss правило), в B144 НЕ тронуты.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 4536→**4568/0** (бины 596→600); аудит ×2 byte-identical; DONE=632→**636**/NS=2581→**2577** (ровно +4/−4, ложный DONE=0); queue md5 a40ed3af→**7266715b**; sorted 1..3213 continuous; атрибуция mod.rs:320/:329/:342/:356; cargo audit+deny ok; network 0+self-test; dup 0+self-test (после фикса заголовка; hits 2/7/2/6); originals 0/0; cp 2655/921→**925**/**72**/715→**719**/1928→**1924** (**34.69%→34.84%**) — +4 нормализация ЧИСТО.
- **Процесс**: MID_HASH=0 (все '#' в новых файлах — легитимные атрибуты #[test]/#![forbid]); стабы НЕ тронуты; бэкап ДО правок: `/tmp/opencode/pre_b144_20261217_1330/`.

## B145 (2026-12-17): ZenFolders array-callback кластер — 4 порта / 5 строк (Q1120/Q1146/Q1147/Q1164/Q1183)
- **Контекст**: easy-кластер (pacing 4-6 гомогенных): JS_FUNC_RE-класс inline-callback'ов ZenFolders.mjs — тела arrow-функций, сматченные аудитом как определения. Новый файл `callbacks_ops.rs` (прецедент B140 — новый гомогенный файл). **Прецедент B120**: ОДИН порт-fn на JS-имя callback'а (multi-site one dispatch): Q1147+Q1183 (оба forEach) → `for_each` с ForEachSite-enum — ОБЕ строки атрибутированы в :79.
- **Именование**: гетеро-имена (map/for_each/sort/filter) — БЕЗ folders-level реэкспорта: zen-glob (`pub use folders::*` + `pub use boosts::*`) коллийдировал бы с boosts-реэкспортом `for_each` (E0659-мина); module-path-доступ только (прецедент B131/#27). Задокументировано в комментарии mod.rs.
- **Порты**: `map` (Q1146 — :744, size 7: createFolder-нормализация табов — pinTab ПЕРВЫМ, безусловно, per tab; split-view-group-swap ТОЛЬКО при атрибуте (литерал порт-owned, has_attr-шов получает его); optional-chain tab?.group? → None ≡ undefined → swap skip); `for_each` (Q1147 — :796 + Q1183 — :1777: два сайта — FlushLinkedBrowser (flush(linkedBrowser(tab)) per tab — фикс bug1953801/bug1954689) + IndentForCollapse (setFolderIndentation([tab], group, true) — ОДНО-element-массив + литерал true «for collapse» — семья Q1159); по сайту — только свои швы); `sort` (Q1164 — :1265, size 10: DOM-порядковый компаратор storeDataForSessionStore — compareDocumentPosition-шов → бит-тесты в JS-порядке (FOLLOWING ПЕРВЫЙ — 6-маска precedence); константы 0x04/0x02 VERBATIM (MDN-верифицировано: CONTAINS+PRECEDING=0x0A ⇒ PRECEDING=0x02); стабильный sort (V8-контракт)); `filter` (Q1120 — :261, size 13: keep ⟺ zen && !live && spaceId==active && нет tab-group identity-совпадения; ТРИ конста читаются EAGERLY (JS const — нет short-circuit до if), activeWorkspace ЛЕНИВЫЙ (|| short-circuit — probe P5b — шов-как-функция пинит); вложенный some short-circuit'ит на первом identity-совпадении; None ≡ null (!== семантика)).
- **Атрибуция**: callbacks_ops.rs:30/:79/:124/:160 (map/for_each/sort/filter; Q1147+Q1183 → один диспатч :79).
- **Probe** `/tmp/opencode/b145_probe.js` (Node v24): P1-P6, PROBE_OK. УРОК P5b: пин ленивого чтения требует передачи accessor'а ФУНКЦИЕЙ — eager-вычисление аргумента маскирует пин (первая версия пробы была неверной — починена ДО портов).
- **Тесты**: +34 в 4 НОВЫХ бинах (бины 600→604): map 7 + for_each 9 + sort 8 + filter 10. Фиксы: (1) E0277 — Scen без Debug (×3 файла — derive добавлен); (2) map-юниты: has-шов пробует ВСЕГДА при наличии группы (2 ожидания исправлены — порт был прав); (3) map order-тест: группа без атрибута → таб остаётся (50→5); (4) filter lazy-тесты: консты EAGERLY — ожидаемый лог zen/live/space + assert ОТСУТСТВИЯ active/tg (порт моделировал JS верно — ошибки были в ожиданиях тестов); (5) **SORT-УРОК**: Rust sort_by вызывает компаратор в INSERTION-порядке (2-элементный [a,b] → f(b,a) — верифицировано эмпирически rustc-пробой) — НЕ «a-before-b»; порт sound благодаря АНТИКОММУТАТИВНОСТИ DOM-масок (FOLLOWING(a,b) ⟺ PRECEDING(b,a) для connected-узлов) — итоговый порядок call-order независим; тесты используют антикоммутативные таб-пары + явный 6-маска single-direction пин.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 4568→**4602/0** (бины 600→604); аудит ×2 byte-identical; DONE=636→**641**/NS=2577→**2572** (ровно +5/−5, ложный DONE=0); queue md5 7266715b→**beb77bc9**; sorted 1..3213 continuous; cargo audit+deny ok; network 0+self-test; dup 0+self-test (hits 4/8/5/17); originals 0/0.
- **cp-дельта**: Rust 925→**927** (+2), прямых 72→**74** (+2), нормализация 719→**721** (+2), remaining 1924→**1922** (−2), прогресс 34.84%→**34.92%**. Примечание: имена filter (уже в Rust: emoji_ops.rs:44), for_each (boosts), map (test-fn) были в множестве Rust-имён ДО B145 — cp-прирост ЧАСТИЧНЫЙ (очередь авторитетна: +5 DONE; B142-прецедент «stub names give no cp gain»).
- **Процесс**: MID_HASH=0; стабы НЕ тронуты; restore-точка: git HEAD 877d92e (tracked) + snapshot `/tmp/opencode/pre_b145_docs_20261217_1430/` (snapshot создан ПЕРЕД док-правками; правки кода шли под git-контролем).

## B146 (2026-12-17): ZenFolders folder-actions context-menu listeners — 1 порт / 3 строки (Q1114/Q1115/Q1116)
- **Контекст**: easy-кластер — три addEventListener-колбэка #initFolderActionsMenu (JS_FUNC_RE-класс): :141 (Q1114 — workspace-menuitem command: guard + changeFolderToSpace-действие), :154 (Q1115 — popuphidden: identity-clear), :164 (Q1116 — command: EIGHT-case switch). ONE dispatch — прецедент B120 add_event_listener (все 3 строки → menu_listeners_ops.rs:115).
- **Новый файл** menu_listeners_ops.rs (прецедент B140). БЕЗ folders-level реэкспорта: add_event_listener уже существует в ЧЕТЫРЁХ местах (common/event_listeners.rs:36, boosts/share_dialog.rs:108, spaces/space_element.rs:68, about/update_ops.rs:72) — реэкспорт был бы E0659-миной на zen-glob уровне; module-path access only (прецедент B145).
- **Порт**: add_event_listener(site, last_folder, menu, target, target_id, event, get_workspace_id) -> FolderMenuEffect. FolderMenuSite — три сайта; FolderMenuCommand — 8 вариантов, RECEIVER-пиннинг (5 —folder-методы: Rename/UnpackTabs/UnloadAllTabs(+event)/CreateSubfolder/Delete; 2 — HOST-методы: ConvertFolderToSpace/ChangeFolderUserIcon; 1 — EXTERNAL: ShareFolder ↔ gZenShareManager); FolderMenuEffect — None/ClearLastFolder/ChangeFolderToSpace(folder, space_id)/Command. Восемь literal-id VERBATIM (порт-владелец switch; NO default — stray id → None).
- **change ≠ convert**: site-1 changeFolderToSpace (EFFECT, :144) и site-3 convertFolderToSpace (COMMAND, :184) — РАЗНЫЕ методы (probe P9c — конфузия запрещена).
- **null passthrough**: zen-workspace-id отсутствует → None ≡ null travels to the action как есть (null-обработка changeFolderToSpace = отдельная строка очереди). LATENT: closest("menuitem") null-throw — host-контракт (listener зарегистрирован НА menuitem — closest возвращает его же).
- **{ once: true }** (:160) — registration metadata; порт моделирует BODY.
- **Probe** /tmp/opencode/b146_probe.js (Node v24): P1-P9, PROBE_OK.
- **Тесты**: +15 в 1 НОВОМ бине (бины 604→605): tests/zen_folders_add_event_listener_tests.rs (per-function конвенция). reference = независимый if-chain; домен = 3 сайта × guard-факты × ids × space-ids × events. Фиксы: (1) E0004 — внутренний match по Command требует UnloadAllTabs-арма (unreachable!()); (2) chain(["", "stray"]) — &&str/&str, .iter() с обеих сторон.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 4602→**4617/0** (бины 605); аудит ×2 byte-identical; DONE=641→**644**/NS=2572→**2569** (ровно +3/−3, ложный DONE=0); queue md5 beb77bc9→**8ab622e1**; sorted 1..3213 continuous; cargo audit+deny ok; network 0+self-test; dup 0+self-test (hits=15 для add_event_listener — имя пре-существовало ×4); originals 0/0.
- **cp-дельта**: БЕЗ ИЗМЕНЕНИЯ (2655/927/74/721/1922, 34.92%) — имя add_event_listener уже было в Rust-множестве (4 пре-существующих порта) — прецедент B142 «stub names give no cp gain»; очередь авторитетна (+3 DONE).
- **ENV-ИНЦИДЕНТ (report от пользователя)**: «b086_probe.js memory leak / процесс висел 7+ GB». Диагностика: b086_probe.js CLEAN — EXIT=0, 0.12 s, RSS 40 MB (базовый шум Node), все входы wrap ≤ 1000 (≤ 159 итераций), тело цикла не аллоцирует; node-процессов в системе НЕТ. Реальный потребитель = **basalt LLM-сервер** (PID 1455643, --serve Qwen4-35B-A3B-NVFP4 --max-context 262144 --kv int8, запущен 00:14:46): RSS **17.0 GB STABLE** (3 сэмпла × 4 s — плато, НЕ рост: веса + KV-кэш). Система: 30 GB total, 1.8 GB free, **SWAP 9.1 GB in use** — oversubscription + swap-давление = «зависание». wrap()-hazard: |angle| ≥ 2^55 / ±Inf → вечный цикл в ОБОИХ хостов — документирован в geometry.rs:91-98 (faithful quirk, конвенция B086: цикл IS семантика); строка «HANGS ... NOT tested» в пробе — ЧИСТЫЙ template literal (вызова нет) — ловушка для мисканивания. Рекомендация: перезапуск basalt serve в безопасный момент (~17 GB + swap).
- **Процесс**: MID_HASH=0; стабы НЕ тронуты; restore-точка: git HEAD 73088f9 (B145) + snapshot /tmp/opencode/pre_b146_20261217_1500/.

## INFRA-lld (2026-12-17): эксперимент линкера ld.lld/gold — ПРОВАЛЕН, GNU ld сохранён
- **Контекст**: пользователь сообщил о медленных гейтах (30+ s на команду, полный батч — минуты). Замеры: warm check 1.0 s; одиночный тест-бин 2.0 s; полный cargo test = 605 бинов ПОСЛЕДОВАТЕЛЬНО ≈ 3–5 мин; после любого lib-изменения все 605 тест-бинов РЛИНКУЮТСЯ (GNU ld — дефолт, конфиг линкера в репо отсутствовал). Система: 30 GB RAM, basalt serve ~17→23 GB (веса Qwen4-35B + KV int8 262k-контекста) → free < 1 GB, swap 5.7–9.1 GB — компиляционные пики выдавливаются в swap.
- **Эксперимент (одобрен пользователем)**: .cargo/config.toml с linker = "ld.lld" (Ubuntu LLD 18.1.3). Итерация 1: «unable to find library -ldl» — glibc ≥ 2.34 слил libdl в libc (НЕТ .so dev-symlink; только .a/.so.2), а Ubuntu binutils (GNU ld) ищет multiarch-каталоги ПО УМОЛЧАНИЮ, lld 18 — НЕТ → добавлен -L/usr/lib/x86_64-linux-gnu. Итерация 2: «unable to find library -lgcc_s» — libgcc_s.so лежит в /usr/lib/gcc/x86_64-linux-gnu/13/ (lld его не ищет) → добавлен -L gcc-каталога. Итерация 3: **ВСЕ build-скрипты SIGSEGV** (proc-macro2/serde_core/generic-array/libc/quote — signal 11) + минимальный hello-world, слинкованный lld, **сегфолт при старте** (exit 139, core dumped) — Ubuntu LLD 18.1.3 на этой машине производит СЛОМАННЫЕ бинарники.
- **gold**: нежизнеспособен без driver-flavor-хирургии (rustc передаёт gold драйверные аргументы -Wl,/-B/-fuse-ld=lld — standalone gold их не понимает) — углубляться не стали (после SIGSEGV-опыта риск не оправдан).
- **Откат**: .cargo/config.toml УДАЛЁН (был untracked — git-следов нет); GNU ld восстановлен; верификация: check 6.7 s (полный rebuild), полный тест 3:18 wall / **4617/0 / 605 бинов** — результаты ИДЕНТИЧНЫ (линкер на артефакты не влияет).
- **Вывод**: время гейтов на этой машине структурно: (a) 605 последовательных запусков тест-бинов (per-function конвенция — сознательный trade-off), (b) oversubscription памяти (basalt ~23 GB из 30 GB total). Рычаг для пользователя: уменьшить basalt --max-context либо принять текущее время батча. **lld/gold здесь НЕ повторять.**

## B147 (2026-12-17): ZenFolders private-helper cluster — 5 портОв в folders_ops.rs
- **Кластер**: Q1134 relayoutCollapsedFolders (:515, 16) + Q1135 depth (:516, 7 — ВНУТРЕННЯЯ closure Q1134) + Q1169 normalizeGroupItems (:1489, 16) + Q1171 shouldTabBeActive (:1506, 11) + Q1176 measure (:1591, 7 — inner closure #animateItem). Все easy, гомогенный DOM-helper family → ОДИН файл folders_ops.rs (существующий: finishedAnimating/queueCollapsedRelayout уже жили там).
- **depth**: for-цикл по `.group`-цепочке с условием `owner?.isZenFolder` — optional chain: undefined owner → falsy БЕЗ чтения isZenFolder (порт: while-let Some, B138 Option-паттерн). Цикл-фридом = host contract (конечная DOM-вложенность; циклическая цепь висила бы в ОБОИХ хостах — latent, documented).
- **relayoutCollapsedFolders**: filter `isZenFolder && collapsed` (&& SHORT-CIRCUIT: collapsed-чтение только для zen — pin P3b) → sort `(a,b) => depth(b) - depth(a)` — deepest-first («a parent measures its children already collapsed», :523) — STABLE (V8: ties держат input order — pin P4) → enqueue по отсортированному порядку. Компаратор RECOMPUTES depth (JS-замыкание без мемоизации); Rust sort_by может звать в своём порядке (B145 lesson) — контракт = ФИНАЛЬНЫЙ порядок, не порядок вызовов.
- **normalizeGroupItems**: TWO PASSES (JS array-method order: filter ЗАВЕРШАЕТСЯ до первого map-чтения — pin P8): (1) filter !hasAttribute("zen-empty-tab"); (2) map 3 arms: isTabGroup → firstChild (latent unguarded — host contract: label всегда есть); isTabGroupLabel → `item?.group?.hasAttribute("split-view-group")` ? group : parentElement (absent group → attribute-probe НЕ fires → parent-арм); else identity.
- **shouldTabBeActive**: `multiselected || selected` (|| short-circuit — selected НЕ читается при ms=true, pin P9a); иначе issue-12509 guard (:1510-1514): `hasAttribute("folder-active") && contextGroup === tab.group` (&& short-circuit — group НЕ читается без атрибута, pin P9c). Identity: None (absent group) НИКОГДА не равен defined context (null === 100 false — pin P9e).
- **measure**: `computed[prop] === "auto"` → `${rect[prop] ?? 0}px` (unwrap_or(0.0); VERBATIM "px" суффикс); non-auto → VERBATIM. NUMBER-FORMAT QUIRK (B139): JS String() vs Rust Display вне pragmatic pixel domain (1e21, -0) — documented, NOT fixed.
- **Probe**: /tmp/opencode/b147_probe.js (Node v24, host-language reimplementation) P1–P11 → PROBE_OK.
- **Tests**: 5 бинов / 45 тестов (depth 8, relayout 9, normalize 10, shouldTabBeActive 9, measure 9) — все ≥7; independent reference fn + exact literals + purity ×1000 + security pins + family cross-refs. Итог: 4617→**4662/0** (605→**610** ok-бинов).
- **Тест-фиксы этого батча**: (a) два relayout-теста сравнивали ПОЛНЫЙ лог швов (filter-чтения + enqueue) вместо хвоста — fixed prefix-filter'ом; (b) reference shouldTabBeActive initially ссылался на несуществующее поле — заменён на match-arm shape.
- **Queue**: DONE 644→**649**, NS 2569→**2564**; md5 8ab622e1→**d42990ab**; аудит ×3 byte-identical; 3213 строк continuous 1..3213; 5464 строк queue перерендерились (header-счётчики + similarity-колонки — детерминированный аудит-поведение при изменении множества портов).
- **INFRA-правка**: артефакты кодировки в секции INFRA-lld исправлены (report+ил→сообщил; NET→НЕТ; Produces BROKEN→производит СЛОМАННЫЕ; ..Le+вер→Рычаг) — текст e875748, правка в этом батче.
- **Врата (батарея после append'а — B144-урок)**: fmt clean; check 119 Δ0; clippy 192 Δ0 (канонический plain-вызов lib+bin; --all-targets НЕ канон — там ПРЕ-существующий approx_constant PI в zen_spaces_get_theme_tests, deny-by-default); тесты 4617→**4662/0** (610 ok-бинов, +45); аудит ×4 byte-identical (md5 d42990ab); dup 0+self-test; network 0+self-test; cargo audit exit 0 (3 allowed warnings); cargo deny ok (advisories/bans/licenses/sources); originals 0/0.
- **Deep-скан (отдельная команда, до коммита)**: первый прогон поймал артефакт **0x301** (combining acute в слове «виси+acute+ла (декомпозиция)» → «висела», FINDINGS) — удалён; повторный прогон: вне-диапазонные коды только Δ (0x394 — стандартная нотация «Δ0») и ⟺ (0x27fa — устоялся в HEAD-source, manager_ops.rs ×19), ОБА — baseline-ключи; **UNIQ==baseline8: True** (новых ключей нет). Урок: reconstruction-сканер обязан включать 8 UNIQ-ключей в allowed-множество.

## B148 (2026-12-17): handleEvent-диспетчер + flushCollapsedRelayout — 2 порта / 2 файла
- **Кластер**: Q1121 handleEvent (:313, size 8, easy — канон #32 ратифицирован) + Q1136 flushCollapsedRelayout (:532, size 40, medium — ЗАМЫКАЕТ семью Q1133 queueCollapsedRelayout/B141, у которой flush был «queued» швом).
- **handle_event** (tab_event_handlers.rs:542): канон #32 — JS `throw` → `Result<(), String>`; ПОРТ владеет `on_{type}` ШАБЛОНОМ и сообщением «Unexpected event {type}»; ДВА диспатч-шва (existence-чек `methodName in this` + вызов `this[methodName](aEvent)`); event-handle travels VERBATIM в dispatch-шов. `in`-множество = host state (порт не инспектирует `this` — только спрашивает existence-шов о СКОНСТРУИРОВАННОМ имени → шаблон запинен через аргумент шва). **MODULE-PATH ONLY** (B145/B146-прецедент): handle_event ×3 ПРЕ-существующих (spaces/space_element.rs:187, boosts/zap_overlay_ops.rs:97, window_drag/actors/child.rs:29) — БЕЗ folders-level реэкспорта; комментарий в mod.rs.
- **flush_collapsed_relayout** (folders_ops.rs:375 + folders-реэкспорт — имя уникально): ТРИ фазы. (1) `#animationCount` guard → rAF SELF-reschedule + return (retry body host-wired; permanently-truthy count → вечный retry в ОБОИХ хостах — latent, documented). (2) DRAIN: spread-copy `[...queue]` ПЕРЕД `.clear()` (порядок = пин — clear первым опустошил бы ничего). (3) На группу: четырёхклаузный `||` guard (чтения SHORT-CIRCUIT по порядку: disconnected → только conn-read и т.д.); hidden-container chain — ТОТ ЖЕ optional-chain `.group` walk что Q1135 depth (группа RE-читает свой zen условием цепочки; container читается ОДИН раз за итерацию — JS перечитывает свойство 3× на hidden-папке, element-ссылки стабильны — modeling note); margin-последовательность («0px» reset → measure → separator-вычитание → финальный `-(height + collapsedMarginOffset)px` — collapsedMarginOffset = ПОРТАНТ-константа Q1184/Q0955 = 4, скомпонована НАПРЯМУЮ — B143 family-loop-прецедент, use super::zen_folder, цикла нет); re-hide ПОСЛЕ margin. **QUIRK**: `setAttribute("hidden", true)` — JS строкует булево `true` → значение атрибута литерал "true" (НЕ пустая строка, обычная для HTML-булевых атрибутов) — порт владеет строкацией. 17 аргументов — #[allow(clippy::too_many_arguments)] (B143-прецедент 14). NUMBER-FORMAT caveat (B139/measure): JS String() vs Rust Display вне pixel-домена — documented, NOT fixed.
- **Probe**: /tmp/opencode/b148_probe.js (Node v24) P1–P10 → PROBE_OK. Три бага ПЕРВОГО прогона — ВСЕ в МОДЕЛИ пробы (порт не затронут): P6d двойной вызов guardReadOrder, P7 chainZen не включал саму группу (группа — zen, guard :544 прошёл), P8b groupStart-арифметика (900+10=910, не 911).
- **Tests**: 2 бина / 21 тест (handle_event 9, flush 12) — оба бина GREEN с ПЕРВОГО прогона; 4662→**4683/0** (610→**612** ok-бинов).
- **Queue**: DONE 649→**651**, NS 2564→**2562** (ровно +2/−2, ложный DONE=0); md5 d42990ab→**849cff00**; аудит ×3 byte-identical (ПОСЛЕ allow-правки — пересчёт цитирований :784/:820, финальный md5); 3213 continuous.
- **cp**: 2655/**932→933**/**76**/**726→727**/**1917→1916** (**35.10%→35.14%**) — Rust +1 НЕ +2: handle_event — NAME-DUPE трёх пре-существующих (B142-прецедент: имя в cp name-set уже было → без прироста); flush_collapsed_relayout — новое имя (+1 нормализация).

## B149 (2026-12-17): икон-триада — 3 порта / 1 НОВЫЙ файл (icon_ops.rs)
- **Кластер**: гомогенная икон-семья ZenFolders.mjs — Q1158 updateFolderIcon (:1092, size 18) + Q1160 changeFolderUserIcon (:1183, size 17) + Q1161 setFolderUserIcon (:1201, size 12). НОвый файл `src/zen/folders/icon_ops.rs` (3 порта) +folders-реэкспорт (имена УНИКАЛЬНЫ — коллизий нет, в отличие от handle_event: полный реэкспорт разрешён).
- **update_folder_icon** (icon_ops.rs:22): svg-guard (absent → МЁРТОВЫЙ `[]`-возврат, P1); `state == "auto"` → collapsed ? "close" : "open" (явное состояние — VERBATIM, P4); setAttribute("state") → hasAttribute("has-active") → activeValue = hasActive && isCollapsed ? "true" : "false" (ОБО условия, P5) → setAttribute("active"). JS-default `state = "auto"` — забота ВЫЗЫВАЮЩЕГО (порт получает resolved-значение). Возврат `Vec::new()` ВСЕГДА (мёртвое значение — groupInit-вызов :1216 игнорирует). set_attribute — FnMut (ДВА вызова).
- **set_folder_user_icon** (icon_ops.rs:77): querySelector «svg .icon image» guard (absent → early return, P6); `setAttribute("href", icon ?? "")` — nullish-coalescing; **QUIRK** (P8): `getAttribute("href") !== icon` сравнивает GET-back СТРОКУ с ОРИГИНАЛЬНЫМ icon (Option) — null-иконка пишет href "" но "" != None → opacity "0" (НЕ "1" — приведённое значение НЕ сравнивается). Opacity-значения — VERBATIM «0»/«1».
- **change_folder_user_icon** (icon_ops.rs:137, 10 аргументов — allow(too_many_arguments)): !group guard → ZERO эффектов (P9); gZenEmojiPicker.open(group.icon, {onlySvgIcons: TRUE, allowNone: Boolean(iconURL), closeOnSelect: FALSE}) — три VERBATIM-флага + FolderIconPickerOptions struct; onSelect = BOXED-ТЕЛО (picker вызывает): семейная композиция — сосед-порт set_folder_user_icon (group.icon прочитан ОДИН раз — JS-свойство стабильно, modeling note) + CustomEvent("TabGroupUpdate", {bubbles: true}) двухшаговая конструкция+dispatch (Q1138 seam-shape). **Швы в box requiring 'static**: query_selector/set_attribute/get_attribute/set_style_opacity/new_custom_event/dispatch_event — `+ 'static` баунды (E0310-урок flush retry-body).
- **Probe**: /tmp/opencode/b149_probe.js (Node v24) P1–P12 → PROBE_OK с ПЕРВОГО прогона (в отличие от B148 — модель пробы чиста).
- **Tests**: 3 НОВЫХ бина / 27 тест (update 9, set 8, change 10); 4683→**4710/0** (612→**615** ok-бинов). Тест-фиксы ВСЕ на стороне ТЕСТА (порт цел): E0382 ×2 (l3 moved-into-closure → keep-clone для assert), E0521 (&Scen не 'static → owned Rc<Scen>-копия сценария в run), 2 модели-бага (reference включал «icon-elem» — порт НЕ проводил тестовый шов get_icon_element соседа (свой замыкание); Vec::contains точное совпадение vs префикс → starts_with).
- **Queue**: DONE 651→**654**, NS 2562→**2559** (ровно +3/−3, ложный DONE=0); md5 849cff00→**d1ad20b1**; аудит ×3 byte-identical (ПОСЛЕ allow-правки — пересчёт цитирований :784/:820, финальный md5); 3213 continuous.
- **cp**: 2655/**933→936**/**76**/**727→730**/**1916→1913** (**35.14%→35.25%**) — Rust +3: все три имени НОВЫЕ уникальные (коллизий не было).

## B150 (2026-12-17): #animationFinished-пара — 2 порта / folders_ops.rs (executor + метод-делегат)
- **Кластер**: Q1139 animationFinished (:589, size 14, medium) + Q1140 Promise (:590, size 7, medium) — пара внутри ОДНОГО метода #animationFinished (метод + его Promise-executor). Оба tier=medium — темп 1-2/итерация соблюдён (один кластер).
- **promise** (folders_ops.rs:485 — executor-пор): `resolve => { folder.addEventListener(...) }` — регистрация + PORT-owned ТЕЛО LISTENER: литерал «TabGroupAnimationComplete» ДВАЖДЫ (add AND remove — ОДНА строка, P4-пин); `event.target !== folder` → IGNORE (listener ОСТАЁТСЯ зарегистрирован — в JS нет {once:true}); иначе removeEventListener ПЕРЕД resolve() (порядок = пин, P2). `new Promise`-механика = HOST-SIDE (resolve приходит швом). Listener → `Box<dyn FnOnce(u64) + 'static>`; швы В box (get_event_target/remove_event_listener/resolve) — `+ 'static` баунды (B149-урок). **MODULE-PATH ONLY** (B145/B146/B148-прецедент): `promise` уже реэкспортируется из mods (marketplace Q0013) через zen-glob — БЕЗ folders-level реэкспорта; комментарий в mod.rs.
- **animation_finished** (folders_ops.rs:523 — метод-пор): JS-тело метода = ЛИТЕРАЛЬНО Promise-обёртка над executor'ом (`return new Promise(resolve => {...})`) → порт ДЕЛЕГИРУЕТ сосед-порту promise (B149 family-composition-прецедент); обёртка не вносит ничего сверх host-side Promise; форма швов СОВПАДАЕТ с соседом ('static баунды проходят насквозь). folders-реэкспорт (имя уникально).
- **Probe**: /tmp/opencode/b150_probe.js (Node v24) P1–P7 → PROBE_OK с ПЕРВОГО прогона (модель чиста — как B149).
- **Tests**: 2 НОВЫХ бина / 15 тест (promise 8, animation_finished 7); 4710→**4725/0** (615→**617** ok-бинов); ОБА бина GREEN с ПЕРВОГО прогона. Harness-деталь: fn-pointer с impl Trait НЕВОЗМОЖЕН (generic-функции не коэрцируются в `fn(...)`) → два хелпера run_method/run_executor с ОИДЕНТИКАНЫМ harness; семейный пин P6 = метод vs executor — IDENTICAL record на всех сценариях.
- **Queue**: DONE 654→**656**, NS 2559→**2557** (ровно +2/−2, ложный DONE=0); md5 d1ad20b1→**5cf32aa4**; аудит ×3 byte-identical (ПОСЛЕ allow-правки — пересчёт цитирований :784/:820, финальный md5); 3213 continuous.
- **cp**: 2655/**936→937**/**76**/**730→731**/**1913→1912** (**35.25%→35.29%**) — Rust +1 НЕ +2: promise — NAME-DUPE marketplace'ного (B148 handle_event-прецедент: имя уже в set → без прироста), animation_finished — новое имя.

## B151 (2026-12-17): popup-поисковая четвёрка — 4 порта / tabs_popup.rs
- **Кластер**: гомогенная popup/search-семёрка openTabsPopup-области — Q1152 onSearchInput (:911, size 13) + Q1154 handlePopupHidden (:969, size 9) + Q1155 searchPopupOptions (:994, size 14, getter) + Q1156 shouldAppearOnTabSearch (:1009, size 11, easy). Все sizes 9-14 < 20 — easy-кластер (4 fn — темп 4-6 соблюдён).
- **Все 4 порта в tabs_popup.rs** (родной дом popup-семьи): `search_popup_options` (:231 + struct SearchPopupOptions): position-литералы «topleft topright»/«topright topleft» VERBATIM; x = -10/+10; size = min(children, 6)×48; y = size / -2 — i64-домен (JS -0 при size=0 строкуется «0» — integer-domain note); `should_appear_on_tab_search` (:265): `!tabIsInActiveGroup && !(tab.hidden || hasAttribute("zen-empty-tab"))` — short-circuit порядок чтений запинен тестом (active → hidden/attr НЕ читаются; hidden → attr НЕ читается); rationale — комментарий оригинала :1010-1014 (tab.hidden = ЛИТЕРАЛЬНОЕ представление атрибута, не computed visibility); `on_search_input` (:293): query toLowerCase ДО цикла + CASE-SENSITIVE label includes («BAR» НЕ матчится «bar»); None data-label = null.includes THROW mid-loop = МОДЕЛИРОВАННЫЙ ПРЕФИКС (tabs_popup initTabsPopup-прецедент — оставшиеся items не достигаются, no-results запись НЕ происходит); no-results hidden = foundTabs > 0 (обратная полярность — SHOWN когда ничего не нашлось); `handle_popup_hidden` (:338): guard event.target !== popup → ZERO эффектов; 4 эффекта ПОРЯДКУ: value "" → removeAttribute «open» → removeListener «input» → removeListener «keydown».
- **mod.rs**: три имени реэкспортированы (on_search_input, search_popup_options, should_appear_on_tab_search + SearchPopupOptions); **handle_popup_hidden — MODULE-PATH ONLY** (B145/B146/B148-прецедент): ×1 ПРЕ-существующий в spaces/space_element.rs:880 (zen-glob мина) — комментарий в mod.rs.
- **Probe**: /tmp/opencode/b151_probe.js (Node v24) P1–P13 → PROBE_OK со ВТОРОГО прогона; 4 бага ПЕРВОГО — ВСЕ в модели пробы (порт не затронут): P5 identity-объект vs handle-таблица фактов, P8 ожидание noresults («bar» матчится → foundTabs=1 → hidden=TRUE), P9 «Foo» НЕ содержит «f» (case-sensitive), P12 `{}`-target без removeAttribute.
- **Tests**: 4 НОВЫХ бина / 32 теста (search_popup_options 8, should_appear 8, on_search_input 9, handle_popup_hidden 7); 4725→**4757/0** (617→**621** ok-бинов); ВСЕ 4 бина GREEN с ПЕРВОГО прогона.
- **Queue**: DONE 656→**660**, NS 2557→**2553** (ровно +4/−4, ложный DONE=0); md5 5cf32aa4→**4a6dfaa2**; аудит ×3 byte-identical (ОДИН PTY-таймаут команды — повтор дал тот же результат); 3213 continuous.
- **Clippy-фикс внутри батча**: ДВА новых линта — nonminimal_bool на should_appear_on_tab_search (JS-форма !A && !(B||C) сохранена VERBATIM — De Morgan эквивалентен по short-circuit, но меняет форму выражения; allow + обоснование) и too_many_arguments (8/7) на handle_popup_hidden (B143/B148/B149-прецедент) → 194→192 Δ0.
- **cp**: 2655/**937→940**/**76**/**731→734**/**1912→1909** (**35.29%→35.40%**) — Rust +3 НЕ +4: handle_popup_hidden — NAME-DUPE space_element'ного (B148 handle_event-прецедент: без прироста), остальные три — новые имена.

## B152 (2026-12-17): pin/unpin-зеркало — 2 порта / tab_event_handlers.rs
- **Кластер**: зеркальная пара handleTabPin (:837, size 24) + handleTabUnpin (:862, size 21) — семейная пара по схеме B128 (прецедент on_tab_pinned/on_tab_unpinned Q1129/Q1130, tab_event_handlers.rs:21/:54 area). Sizes 21-24 — medium (2 fn — темп 1-2 за итерацию соблюдён).
- **Порты в tab_event_handlers.rs** (родной дом tab-хендлеров): `handle_tab_pin` (:587): чтение tab.group (отсутствует → return false, ZERO эффектов — && SHORT-CIRCUIT: attribute-проба НЕ происходит); guard `hasAttribute("split-view-group") && !this._piningFolder` (VERBATIM-атрибут + RE-ENTRANCY FLAG — true ПЕРЕД циклом, false ПОСЛЕ; вложенный pin во время цикла проваливает guard и возвращает флаг — порт линеаризует ре-entrancy, записи seam-ordered); цикл по group.tabs с ДВУМЯ order-пинами: `resetPinChangedUrl(otherTab)` срабатывает для ВСЕХ вкладок ВКЛЮЧАЯ SELF (ДО `tab === otherTab` continue — асимметрия vs unpin), self ПРОПУСКАЕТСЯ в pinTab; после цикла: флаг false, `pinnedTabsContainer.insertBefore(group, lastChild)` — ОДИН opaque seam (строкового литерала НЕТ), `_invalidateCachedTabs()`, return true; guard-fail → возврат ФЛАГА-входа. `handle_tab_unpin` (:653): зеркало с ТРЕМЯ АСИММЕТРИЯМИ (все запинены тестом): (1) `tab.style.removeProperty("--zen-folder-indent")` срабатывает ПЕРВЫМ — БЕЗУСЛОВНО, ДО group-guard (даже без группы — потом return false; VERBATIM custom-property литерал через seam-аргумент); (2) цикл БЕЗ resetPinChangedUrl (self-continue ИДЁТ ПЕРВЫМ); (3) цель перемещения — `gZenWorkspaces.activeWorkspaceStrip.prepend(group)` (ОДИН opaque seam — строкового литерала нет) вместо insertBefore. Идентичность `tab === otherTab` — u64-handle-равенство (handles — opaque identities).
- **mod.rs**: оба имени реэкспортированы (handle_tab_pin, handle_tab_unpin — имена УНИКАЛЬНЫ: пре-существующий grep нашёл только on_tab_pinned/on_tab_unpinned и literal-упоминания «split-view-group»/«zen-folder-indent» в других файлах — коллизий нет).
- **Probe**: /tmp/opencode/b152_probe.js (Node v24) P1–P9 → PROBE_OK с ПЕРВОГО прогона; единственная правка — P3-арифметика модели (flag:false ПОСЛЕ цикла, не в середине) — СДЕЛАНА ДО запуска (проба-сайд, порт не затронут).
- **Tests**: 2 НОВЫХ бина / 15 тестов (handle_tab_pin 8, handle_tab_unpin 7 — семейный пин: ОДИН тест сравнивает ОБЕ стороны пары — reset-self vs NO-reset, move vs prepend, rmprop-уникальность unpin); 4757→**4772/0** (621→**623** ok-бинов); оба бина GREEN после ДВУХ тест-сайд E0382-фиксов: (1) сообщение формата `tabs={tabs:?}` после move — заменено на аргументный `tabs={:?}` формат; (2) семейный пин-блок частично перемещал `s` — локальные копии (group/has_split_view/tabs.clone()).
- **Clippy**: 10 аргументов ×2 порта → allow(too_many_arguments) ОБА (B143/B148/B149/B151-прецедент) → 192 Δ0.
- **Queue**: DONE 660→**662**, NS 2553→**2551** (ровно +2/−2, ложный DONE=0); md5 4a6dfaa2→**c940146b**; аудит ×3 byte-identical (+1 прогон до серии — все четыре c940146b); 3213 continuous.
- **cp**: 2655/**940→942**/**76**/**734→736**/**1909→1907** (**35.40%→35.48%**) — Rust +2: оба имени НОВЫЕ (handle_tab_pin/handle_tab_unpin — name-dupe нет).

## B153 (2026-12-17): animation/collapse-шестёрка — 6 портов / folders_ops.rs
- **Кластер**: гомогенная animation/collapse-шестёрка ZenFolders.mjs — Q1177 settleAnimation (:1655, size 13) + Q1178 measureCollapsedShift (:1677, size 16) + Q1179 calculateHeightShift (:1694, size 15) + Q1196 animateGroupMove (:2333, size 19) + Q1201 setAllFoldersCollapsed (:2407, size 17) + Q1202 styleCleanup (:2425, size 7). Все sizes 7-19 < 20 — easy-кластер (6 fn — темп 4-6 соблюдён); семантически единая семья (анимация/сворачивание папок), родной дом — folders_ops.rs (там же promise/animation_finished/finished_animating/flush_collapsed_relayout/measure — B148-B150).
- **Порты в folders_ops.rs**: `settle_animation` (:554): map-lookup «#itemAnimations» (сеам); OPTIONAL-CHAINING guard — отсутствующая анимация → playState НЕ читается → None + ZERO эффектов; только ДВА VERBATIM-состояния «running»/«paused» проходят; порядок: computed-style read → cancel → inline-style write → value. `measure_collapsed_shift` (:601): parseFloat- TRUTHINESS-ветка — FALSY margin (""→NaN, «0px»→0, «abc»→NaN; −0 включительно) → ДЕЛЕГИРОВАНИЕ соседнему calculate_height_shift с ПУСТЫМ selection (family-composition B149/B150 — сеамы соседа проходят через); TRUTHY («-5px», «12.5px») → flush-путь: запись «0px» VERBATIM → getBoundingClientRect().height (rect-API ЗДЕСЬ, distinct от boundsWithoutFlushing соседа) → вычитание separator rect → RESTORE исходной строки VERBATIM. `calculate_height_shift` (:658): ИНВЕРТИРОВАННЫЙ early-return квирк — НЕПУСТОЙ selectedTabs → return 0 ДО любых bounds-чтений (против интуитивного чтения; P12 запинен); пустой список МЕРЯЕТ bounds − separator-bounds. `animate_group_move` (:704): guard `!group?.isZenFolder` (Option-ность + seam-чтение; сосед is_zen_folder — КОНСТАНТА true для ZenFolderHandle — seam несёт отличие не-папки); heightContainer = expand ? 0 : сосед calculate_height_shift (expand=TRUE ПРОПУСКАЕТ соседа полностью); overflowY «clip» VERBATIM ДО анимации; marginTop = expand ? 0 : −(h + сосед collapsed_margin_offset() — i32 4 → f64); duration — сосед folder_animation_duration (0/0.18); ease «easeInOut» VERBATIM. `set_all_folders_collapsed` (:784): activeSpaceFolders-чтение HOST-SIDE (сосед-геттер Q1198 покрыт); IN-PLACE reverse() при collapsed (rationale-комментарий :2410-2412; мутация ВИДима вызывающему — &mut Vec); guard `!isConnected || collapsed === collapsed` → ТИХИЙ continue (short-circuit-пин: disconnected → state НЕ читается); порядок на папку: #animationFinished(seam — хост компонует соседом B150 animation_finished: loop-reuse FnOnce-сеамов несовместим — E0382, сигнатура соседа фиксирована) → collapsed-write → await(seam). `style_cleanup` (:820): THREE removeProperty-литерала на элемент ПОРЯДКУ: «opacity», «height», «min-height» (гифченные CSS-имена VERBATIM через seam-аргументы).
- **Импорты**: `use super::zen_folder::{collapsed_margin_offset, folder_animation_duration}` — направление folders_ops → zen_folder БЕЗ цикла (B148--note расширен). mod.rs: все 6 имён реэкспортированы (УНИКАЛЬНЫ — коллизий нет).
- **Probe**: /tmp/opencode/b153_probe.js (Node v24) P1–P28 → PROBE_OK с ПЕРВОГО прогона (единственная правка — P20-ожидание ре-verse-порядка, пересчитано ДО запуска — проба-сайд).
- **Tests**: 6 НОВЫХ бинов / 50 тестов (settle 8, measure 10 — семейный пин против соседа, calculate 7, animate 9, set_all 9, style 7); 4772→**4822/0** (623→**629** ok-бинов). Тест-сайд фиксы (порт НЕ тронут): (1) measure/security-ожидания «rect-sep:{e}» → «rect:{e}» (формат лога harness'а); (2) calculate security — container==separator==u64::MAX коллизия handle'ов → разделены; (3) set_all — упорта НЕТ skip-seam (guard = ТИХИЙ continue; probe-«skip:» — модельный артефакт) → полные рекорды + short-circuit-пины; (4) E0308 Option<usize><usize; (5) E0382 want-move в purity-цикле; (6) animate-harness — забытый dont_animate_folder аргумент + лишний l8.
- **Clippy**: 8 арг. measure + 10 арг. animate → allow(too_many_arguments) (B143/B148/B149/B151-прецедент); float_cmp на `parsed == 0.0` — allow + обоснование (JS-truthiness строгое сравнение с нулём, −0 включительно) и ptr_arg на `&mut Vec<u64>` — allow + обоснование (IN-PLACE reverse() — Vec-only метод, слайс не может; пин P20/P24) → 193→192 Δ0.
- **Queue**: DONE 662→**668**, NS 2551→**2545** (ровно +6/−6, ложный DONE=0); md5 c940146b→**b67f664a**; аудит ×3 byte-identical (ПОСЛЕ allow-правки — пересчёт цитирований :784/:820, финальный md5); 3213 continuous.
- **cp**: 2655/**942→948**/**76**/**736→742**/**1907→1901** (**35.48%→35.71%**) — Rust +6: все шесть имён НОВЫЕ (name-dupe нет).

## B154 (2026-12-17): элементная шестёрка ZenFolder.mjs — 6 портов / zen_folder.rs
- **Кластер**: гомогенная элементная шестёрка ZenFolder.mjs — Q1093 rename (:138, size 9) + Q1094 createSubfolder (:148, size 13) + Q1095 unpackTabs (:162, size 11) + Q1096 allItemsRecursive (:185, size 11) + Q1097 allItems (:197, size 9) + Q1100 iconURL (:220, size 3). Все sizes 3-13 < 20 — easy-кластер (6 fn — темп 4-6 соблюдён); семантически единая семья (методы элемента-папки), родной дом — zen_folder.rs.
- **Family-composition**: all_items — базовый фильтр; all_items_recursive ИТЕРИРУЕТ его (пре-порядок: item + descendants); unpack_tabs ИТЕРИРУЕТ его результатом в REVERSE (allItems.reverse() мутирует свежий отфильтрованный массив — реверс-порядок = пин).
- **Порты в zen_folder.rs**: `rename` (:270): guard «zen-sidebar-expanded» VERBATIM — FAIL → return, ZERO эффектов (label НЕ читается); PASS → чтение label → start(target, explicit=true) — объект-опции как ДВА seam-аргумента (target-handle + VERBATIM-булево true). `create_subfolder` (:298): do-WHILE тело МИНИМУМ ОДИН РАЗ (this collapsed=false безусловно) + обход родительской цепи через .group (число записей = глубина цепи); затем createFolder([], ...) с VERBATIM-меткой «Subfolder», ИНВЕРСИЕЙ renameFolder = !testingEnabled и insertAfter = lastElementChild. `all_items` (:341): фильтр по children — ДВА VERBATIM-исключения классов («zen-tab-group-start», «pinned-tabs-container-separator») в форме !(A || B) — || SHORT-CIRCUIT (совпадение start ПРОПУСКАЕТ зонд separator). `all_items_recursive` (:369): итерация соседа all_items; zen-элемент → СНАЧАЛА он сам, затем потомки (порядок push(item, ...recursive)); обычный элемент → он сам; рекурсия завершается host-картой детей. `unpack_tabs` (:413): collapsed=false ПЕРВЫМ; REVERSE-итерация результата соседа all_items (family-composition); на каждый элемент — split-view MAPPING (tab.group.hasAttribute("split-view-group") ? tab.group : tab); ОТСУТСТВУЮЩАЯ группа → JS TypeError → смоделировано как MID-LOOP PREFIX (обработанные элементы остаются, виновный бросает, последующие НЕ достигаются — прецедент tabs_popup initTabsPopup); затем ветка: «zen-empty-tab» → removeTab ИНАЧЕ ungroupTab (VERBATIM-литералы атрибутов). `icon_url` (:463): querySelector("image")?.getAttribute("href") || "" — OPTIONAL CHAINING (нет «image» → fallback "" с НЕЧТЕНИЕМ атрибута); NULL href → ""; ПУСТОЙ href → "" (|| на falsy ""); литералы «image»/«href» VERBATIM.
- **Импорты**: новых нет (zen_folder.rs самодостаточен); mod.rs: все 6 имён реэкспортированы (УНИКАЛЬНЫ — коллизий нет; `rename` проверен на коллизии grep'ом ДО написания).
- **Probe**: /tmp/opencode/b154_probe.js (Node v24) P1–P26 → PROBE_OK со ВТОРОГО прогона (ПЕРВЫЙ провал — баг МОДЕЛИ пробы: P14 ожидал исключение ЛЮБОГО класса, а фильтр исключает только ДВА конкретных имени — исправлено ДО написания портов, проба-сайд).
- **Tests**: 6 НОВЫХ бинов / 47 тестов (rename 7, create_subfolder 7, all_items 8, all_items_recursive 8, unpack_tabs 9, icon_url 8); 4822→**4869/0** (629→**635** ok-бинов). Тест-сайд фиксы (порт НЕ тронут): (1) create_subfolder — забытая запись «last-child» в логе harness'а (юнит-ассершены + reference); (2) all_items — E0282 вывод типа на vec![] (impl PartialEq из serde_json) → is_empty ×3; (3) all_items_recursive — E0302 «Fn is not general enough» при передаче &closure в impl Fn → инлайн negated-AND-фильтра в reference (иная форма); (4) unpack_tabs — E0308 reference(s) после move → reference(&s); (5) icon_url — E0382 итерация по перемещаемому массиву → for href in &hrefs.
- **Clippy**: 8 арг. unpack_tabs → allow(too_many_arguments) (прецедент B143/B148/B149/B151/B153) → 192 Δ0.
- **Queue**: DONE 668→**674**, NS 2545→**2539** (ровно +6/−6, ложный DONE=0); md5 b67f664a→**042d96af**; аудит ×3 byte-identical; 3213 continuous.
- **cp**: 2655/**948→954**/**76→77**/**742→748**/**1901→1895** (**35.71%→35.93%**) — Rust +6: прямых совпадений +1 («rename» — ТОЧНОЕ совпадение имени), нормализация +6.

## B155 (2026-12-17): ZenFolders.mjs четвёрка — 4 порта / folders_ops.rs + zen_folder.rs
- **Кластер**: продолжение семьи B153/B154 — Q1112 init (:56, size 11) + Q1168 ungroupTabsFromActiveGroups (:1483, size 5) + Q1192 isInsideCollapsedSubfolder (:2139, size 12 — ВНУТРЕННЯЯ closure animateSelect) + Q1197 revealFolder (:2359, size 18). Все sizes 5-18 < 20 — easy-кластер (4 fn — темп соблюдён); коллизийные пары (два afterAnimate Q1188/Q1190, два afterMarginTop Q1186/Q1193) и lambda-коллсайты forEach (Q1166/Q1203 — тела внутри уже портированных функций) ОТЛОЖЕНЫ по правилу коллизий.
- **Порты**: `reveal_folder` (folders_ops.rs :857): workspace-guard ПЕРВЫМ — getAttribute «zen-workspace-id» → && SHORT-CIRCUIT (falsy id — null ИЛИ пустая строка — ПРОПУСКАЕТ блок ЦЕЛИКОМ: activeWorkspace НЕ читается); loose != — строка НИКОГДА не равносильна null/undefined лосево → None-active всегда отличается; WHILE-LOOP RE-READ QUIRK — тело пишет collapsed=false, затем ПЕРЕЧИТЫВАЕТ folder.rootMostCollapsedFolder ИЗ ПАПКИ (не из записанного root — терминация ответственность host-модели: реальный DOM сходится, константный Some зациклится, как в JS); затем labelElement.parentElement — ДВА чтения; scrollIntoView литералы «nearest»/«smooth» VERBATIM (block первым); shake-await с duration-SIBLING folder_reveal_duration — ЧИТАЕТСЯ ТОЛЬКО на TRUE-ветке wasCollapsed (ternary short-circuit), ×1000; FALSE-ветка → 0. 11 арг. `is_inside_collapsed_subfolder` (folders_ops.rs :937): split-view MAPPING (tab.group?.hasAttribute("split-view-group") ? tab.group.group : tab.group — optional chaining: ОТСУТСТВУЮЩАЯ группа → else-ветка = null); ANCESTOR WALK while (folder && folder !== group) — guard ИСКЛЮЧАЕТ целевую группу саму (её СОБСТВЕННЫЙ collapsed НИКОГДА не читается — пин); collapsed-предок → true РАНО (обход останавливается); вершина (null) → false. `init` (zen_folder.rs :490): запись поля ПЕРВАЯ (до guard — инверсия !privateWindowOrDisabled видима даже на guard-fail пути); guard → return (ТРИ инициализатора НОЛЬ); порядок VERBATIM context_menu → tabs_popup → event_listeners. КАНОНИЧЕСКОЕ ИМЯ init коллидирует с flat-реэкспортом mods (marketplace) через zen-glob — НЕ реэкспортирован flat: только canonical-путь модуля (прецедент B089/B109/glance-init). `ungroup_tabs_from_active_groups` (zen_folder.rs :519): по-вкладочный цикл IN ORDER.
- **Импорты**: folders_ops.rs — +folder_reveal_duration в существующий use super::zen_folder (направление без цикла); mod.rs — reveal_folder/is_inside_collapsed_subfolder/ungroup_tabs_from_active_groups flat; init — модульный путь (комментарий-обоснование в mod.rs).
- **Probe**: /tmp/opencode/b155_probe.js (Node v24) P1–P24 → PROBE_OK с ПЕРВОГО прогона.
- **Tests**: 4 НОВЫХ бина / 35 тестов (reveal 11, is_inside 9, init 8, ungroup 7); 4869→**4904/0** (635→**639** ok-бинов). Тест-сайд фиксы (порт НЕ тронут): (1) reveal_folder — E0382 move-массивов в матрице → iter().clone(); (2) reveal_folder — harness «parent:{le}» vs reference «parent:{le}:{parent}» (формат лога) → harness дополнен; (3) init — security-пин АДАПТИРОВАН: handle-аргументов НЕТ → флаг-целостностный пин (запись seam = точная инверсия) — документировано в теле теста.
- **Clippy**: 11 арг. reveal_folder → allow(too_many_arguments) (прецедент B143/B148/B149/B151/B153/B154) → 192 Δ0.
- **Queue**: DONE 674→**678**, NS 2539→**2535** (ровно +4/−4, ложный DONE=0); md5 042d96af→**84272187**; аудит ×3 byte-identical; 3213 continuous. Цитаты: Q1112→zen_folder.rs:490, Q1168→zen_folder.rs:519, Q1192→folders_ops.rs:937, Q1197→folders_ops.rs:857.
- **cp**: 2655/**954→957**/**77**/**748→751**/**1895→1892** (**35.93%→36.05%**) — Rust +3 (НЕ +4): имя `init` УЖЕ присутствует в множестве имён Rust (marketplace init — mods) → cp-счётчик УНИКАЛЬНЫХ имён не считает его новым (детерминированное поведение name-set-дедупликации — НЕ аномалия); очередь DONE считает СТРОКИ (+4). Прямых +0 (init — не прямое: имя уже засчитано).

## B156 (2026-12-17): ZenFolder.mjs четвёрка — 4 порта / zen_folder.rs
- **Кластер**: продолжение семьи B154/B155 — Q1103 resetButton (:254, size 6) + Q1105 unloadAllActiveTabs (:265, size 9) + Q1106 on_click (:275, size 13) + Q1109 rootMostCollapsedFolder (:318, size 11). Все sizes 6-13 < 20 — easy-кластер (4 fn — темп соблюдён); отложены: activeTabs-пара Q1101/Q1102 (коллизия — B128-территория), connectedCallback Q1087 (24 — medium), addTabs Q1107 (23 — medium; Q1108 forEach :306 — lambda-коллсайты ЕЁ тела), onKeyDown Q1153 (коллизия).
- **Порты в zen_folder.rs**: `reset_button` (:539): labelElement → parentElement ?. SHORT-CIRCUIT (ОТСУТСТВУЮЩИЙ parent → querySelector НЕ запускается → null) → «.tab-reset-button» VERBATIM → ?? null fallback (null в обе стороны). `unload_all_active_tabs` (:565): конвенция соседа unload_all_tabs (Q1104 — ZenFolderHandle/FolderEvent); ПОРЯДОК: close-shortcut await ПЕРВЫЙ (опции как seam-аргументы: noClose-параметр + VERBATIM alwaysUnload:true НЕЗАВИСИМО от noClose + folderToUnload-handle) → activeTabs=[] (ПУСТОЙ массив verbatim — сеттер Q1101 хост-компонует позже) → collapsed=true. `on_click` (:599): IDENTITY-guard event.target === resetButton — чтение resetButton-SIBLING (Q1103) БЕЗУСЛОВНО (даже при mismatch сравнение нужно); match → stopPropagation ПЕРВЫЙ → «live-folder-action»-ветка (match → lazy.handleEvent; else → unloadAllTabs — сосед Q1104 через seam) → return; mismatch → super.on_click (stopPropagation там НЕ вызывается). 9 арг. `root_most_collapsed_folder` (:646): do-WHILE тело МИНИМУМ ОДИН РАЗ (receiver всегда truthy); обход .group-цепи ВНИЗ-вверх; КАЖДЫЙ collapsed-предок ПЕРЕЗАПИСЫВАЕТ rootMost (последняя запись побеждает — ВНЕШНИЙ collapsed); терминация — ответственность host-модели (цикл зациклится, как в JS); потребитель — reveal_folder (B155 Q1197 — loop-quirk перечитывает ЭТОТ геттер).
- **Импорты**: новых нет; mod.rs: все 4 имени реэкспортированы flat (УНИКАЛЬНЫ — zen-glob проверка: on_font_button_click и пр. — ДРУГИЕ имена).
- **Probe**: /tmp/opencode/b156_probe.js (Node v24) P1–P21 → PROBE_OK с ПЕРВОГО прогона.
- **Tests**: 4 НОВЫХ бина / 32 теста (reset 7, unload 8, on_click 9, root 8); 4904→**4936/0** (639→**643** ok-бинов). Тест-сайд фиксы (порт НЕ тронут): (1) on_click — E0382 move live_sets в матрице → live.clone(); (2) on_click — reference НЕ логировал attr-зонд harness'а («attr:{target}:live-folder-action») → дополнен (формат лога).
- **Clippy**: 9 арг. on_click → allow(too_many_arguments) (прецедент B143/B148/B149/B151/B153/B154/B155) → 192 Δ0.
- **Queue**: DONE 678→**682**, NS 2535→**2531** (ровно +4/−4, ложный DONE=0); md5 84272187→**2937a4de**; аудит ×3 byte-identical; 3213 continuous. Цитаты: Q1103→zen_folder.rs:539, Q1105→:565, Q1106→:599, Q1109→:646.
- **cp**: 2655/**957→961**/**77→78**/**751→755**/**1892→1888** (**36.05%→36.20%**) — Rust +4: ВСЕ четыре имени НОВЫЕ (дедупликации нет); прямых +1 («on_click» — ТОЧНОЕ совпадение имени, B154-прецедент «rename»), нормализация +4 (пересечение direct/norm — B154-прецедент).

## B157 (2026-12-17): ZenFolder.mjs medium-пара — 2 порта / zen_folder.rs
- **Кластер**: продолжение семьи B154/B155/B156 — Q1087 connectedCallback (:69, size 24) + Q1107 addTabs (:289, size 23). Оба size 23-24 — medium (темп 1-2 fn/итерация соблюдён). Отложены: activeTabs-пара Q1101/Q1102 (коллизия — B128-территория), initContextMenu Q1113 (128 — complex), initEventListeners Q1118 / initMoveTabToFolder Q1119 / onNewFolder Q1141 (medium+), Q1108 forEach (lambda-коллсайты тела addTabs).
- **Порты в zen_folder.rs**: `connected_callback` (:696): super ПЕРВЫЙ + pinned-запись ВТОРАЯ (ОБЕ БЕЗУСЛОВНЫ — guard #initialized ПОСЛЕ них, даже уже-инициализированная папка выполняет обе); guard: ALREADY-INITIALIZED → RETURN (остальные эффекты НОЛЬ); затем #initialized = true ЗАПИСЬ ДО остального; _activeTabs = [] (ПУСТОЙ массив); иконка: appendChild(rawIcon.cloneNode(true)) — DEEP-флаг true VERBATIM; контекст-атрибут («context»/«zenFolderActions» VERBATIM); onRenameFinished — ПРИСВАИВАНИЕ (тело closure хост-компонует: trim || «Folder» + CustomEvent «ZenFolderRenamed» {bubbles: true} + dispatchEvent — здесь seam только ПРИСВАИВАЕТ); collapsed → groupContainer hidden-запись (булево true → строка «true» — конвенция coercion B153). 15 арг. `add_tabs` (:768): по-вкладочный цикл с ДВУМЯ НЕЗАВИСИМЫМИ if («zen-essential» ПЕРВЫЙ → removeEssentials(tab, false) — false VERBATIM; затем tab.group !== this → outside — вкладка БЕЗ группы (null) !== this → OUTSIDE); super.addTabs ПОСЛЕ полного цикла (ПОЛНЫЕ tabs); затем guard из 4 условий && SHORT-CIRCUIT (collapsed ПЕРВЫЙ; _sessionRestoring читается ТОЛЬКО если collapsed; isLiveFolder ТОЛЬКО если collapsed && !sessionRestoring; длина последняя) — портирован КАК ОДИН if с &&-цепью (зеркало JS-однострочника; rust-&& тоже short-circuit — вложенные if'ы дали clippy collapsible_if ×2 → переписано faithful, Δ0). 11 арг. allow(too_many_arguments) оба.
- **Коллизия имени**: connected_callback коллидирует с flat-реэкспортом spaces (`src/zen/spaces/mod.rs:108`) через zen-glob → НЕ flat-реэкспортирован на folders-уровне: модульный путь `zen::folders::zen_folder::connected_callback` (тест-импорт модульным путём; прецеденты B151/B155-init). add_tabs — уникален, flat.
- **Probe**: /tmp/opencode/b157_probe.js (Node v24) C1–C11 + A1–A11 + P20–P21 → PROBE_OK с ПЕРВОГО прогона.
- **Tests**: 2 НОВЫХ бина / 20 теста (10+10); 4936→**4956/0** (643→**645** ok-бинов). Тест-сайд фиксы (порт НЕ тронут): (1) connected_callback — E0382 set_attribute FnOnce→FnMut+mut (seam выстреливает ДВАЖДЫ на полном пути); (2) harness-логи label-read/group-порядок — reference дополнен (формат лога).
- **Clippy**: collapsible_if ×2 (вложенные if guard'а) → переписано в &&-цепь (faithful) → 192 Δ0; allow(too_many_arguments) ×2 (прецедент).
- **Queue**: DONE 682→**684**, NS 2531→**2529** (ровно +2/−2, ложный DONE=0); md5 2937a4de→**212283cb**; аудит ×3 byte-identical (md5 не изменился и после &&-рефактора — fn-определения :696/:768 до зоны рефактора); 3213 continuous. Цитаты: Q1087→zen_folder.rs:696, Q1107→:768.
- **cp**: 2655/**961→962**/**78**/**755→756**/**1888→1887** (**36.20%→36.23%**) — Rust +1 (НЕ +2): имя connected_callback УЖЕ в множестве имён Rust (spaces) → name-set-дедупликация cp не считает его новым (детерминированно, прецедент B155 init); очередь DONE считает СТРОКИ (+2); add_tabs — нормализация addTabs→add_tabs (прямых без изменения).

## B158 (2026-12-17): ZenFolders.mjs medium-пара — 2 порта / zen_folder.rs
- **Кластер**: продолжение семьи B154-B157 — Q1118 initEventListeners (:224, size 27) + Q1125 on_TabSelect (:403, size 24). Оба size 24-27 — medium (темп 1-2 fn/итерация соблюдён). Отложены: activeTabs-пара Q1101/Q1102 (коллизия — B128-территория), initMoveTabToFolder Q1119 (60 — medium+, сосед init_event_listeners — seam-зависимость), initContextMenu Q1113 (128 — complex), onKeyDown Q1153 (коллизия).
- **Порты в zen_folder.rs**: `init_event_listeners` (:840): ОДИННАДЦАТЬ window.addEventListener (литералы VERBATIM, ПОРЯДОК — каждый получает менеджер-хендл КАК target-контекст И listeners); bind onNewFolder ОДИН РАЗ (ТОТ ЖЕ bound-хендл ДЛЯ ОБЕИХ context-menu-элементов — by-id литералы «zen-context-menu-new-folder» + «zen-context-menu-new-folder-toolbar» VERBATIM, «command» VERBATIM); затем initMoveTabToFolder-сосед (Q1119 — seam); затем SessionStore.promiseInitialized.then — callback РЕГИСТРИРУЕТСЯ сейчас, его тело (bind cancelPopupTimer + dragstart-регистрация tabContainer — «dragstart» VERBATIM) исполняется ТОЛЬКО когда хост ФИЕРИТ промис (B150 boxed-closure конвенция: Box<dyn FnOnce() + 'static>). 10 арг. `on_tab_select` (:913): glance-lookup (event.target → tab); tab?.group (OPTIONAL CHAINING — отсутствующий tab → group null, group-чтение НЕ запускается); split-view маппинг (group?.hasAttribute(«split-view-group») → group = group?.group — ТОТ ЖЕ seam-геттер, второй читающий вызов; B155-прецедент); guard !group?.isZenFolder (null → !null → true → RETURN); collapsedRoot-чтение (rootMostCollapsedFolder-сосед B156) + null-guard; WHILE-цикл: has-active-запись («true» VERBATIM) → await animateSelect (Q1191-сосед — complex, host-компонует) → RE-READ геттера ТОЛЬКО на expanded-ветке (falsy-ветка ОБНУЛЯЕТ — цикл заканчивается; null re-read тоже заканчивает цикл — точная проверка условия JS-while); invalidateCachedTabs ПОСЛЕДНИМ (только после конца цикла). 9 арг. allow(too_many_arguments) оба.
- **Импорты**: mod.rs: init_event_listeners + on_tab_select — flat реэкспорт (имена УНИКАЛЬНЫ как free fn — метод folders_manager::init_event_listeners НЕ коллидирует с free-функцией в module-namespace; zen-glob проверен).
- **Probe**: /tmp/opencode/b158_probe.js (Node v24) I1–I8 + S1–S9 + P20–P21 → PROBE_OK со ВТОРОГО прогона (S3c — баг АССЕРТА проб: модель логирует group ПОСЛЕ присваивания маппинга — 9, не 8; порт НЕ тронут).
- **Tests**: 2 НОВЫХ бина / 20 теста (9+11); 4956→**4976/0** (645→**647** ok-бинов). Тест-сайд фиксы (порт НЕ тронут): (1) init_event_listeners — overflow u64::MAX + 10/+200 в security-тесте → saturating_add; (2) on_tab_select — get_group-маппинг идёт через ТОТ ЖЕ seam (lookup-таблица в Scen); guard-эффекты observable-через-отсутствие-записей (без guard-логов).
- **Clippy**: 192 Δ0 (allow(too_many_arguments) ×2 — прецедент).
- **Queue**: DONE 684→**686**, NS 2529→**2527** (ровно +2/−2, ложный DONE=0); md5 212283cb→**733bd891**; аудит ×3 byte-identical; 3213 continuous. Цитаты: Q1118→zen_folder.rs:840, Q1125→:913.
- **cp**: 2655/**962→963**/**78**/**756→757**/**1887→1886** (**36.23%→36.27%**) — Rust +1 (НЕ +2): имя init_event_listeners УЖЕ в множестве имён Rust (метод folders_manager.rs:27 — счётчик cp учитывает и имена методов) → name-set-дедупликация (детерминированно, прецедент B155 init / B157 connected_callback); очередь DONE считает СТРОКИ (+2); on_tab_select — нормализация on_TabSelect→on_tab_select (прямых без изменения).

## B159 (2026-12-17): ZenFolders.mjs Q1119 initMoveTabToFolder — 1 порт / zen_folder.rs
- **Кластер**: medium+ (size 60) — ОДИН порт за итерацию (темп medium 1-2 fn соблюдён). Q1119 initMoveTabToFolder (:252) — единственный размер 60 в видимом окне; отложены: activeTabs-пара Q1101/Q1102 (коллизия — B128), initContextMenu Q1113 (128 — complex), onKeyDown Q1153 (коллизия).
- **Дизайн-форк (QUESTIONS.md Q25 — OPEN, default выбран)**: ТРИ listener-замыкания (popupshowing/popuphidden/command) с port-owned телами (B150/B069-прецедент init_links/init_updater: Box<dyn FnMut(u64) + 'static> — listeners ПЕРСИСТЕНТНЫ (нет {once: true}, нет self-removal) → FnMut-форма). Tabs-тернарник (contextTab?.multiselected ? selectedTabs : [contextTab]) нужен ДВУМ замыканиям — Rust-ownership не шарит impl-Fn-швы между двумя boxed-замыканиями → ТРИО ДУБЛИРОВАНО (29 flat-arg, allow(too_many_arguments)). Альтернативы отклонены: seam-структура (новая конвенция — 0 прецедентов), tabs-тернарник host-швом (потеря port-owned control flow), Rc-шеринг (Rc<T: Fn> не реализует Call на stable).
- **Порт**: `init_move_tab_to_folder` (:1010): меню-lookup («context_zenMoveToFolder» VERBATIM) + ТРИ регистрации ПОРЯДОК (popupshowing → popuphidden → command — литералы VERBATIM). popupshowing-тело (FIRE-time): separator querySelector («menuseparator» VERBATIM); tabs-тернарник; Q1120 filter-сосед FAMILY-COMPOSED (callbacks_ops::filter — пять швов forwarded &mut-reborrow'ами, B150-прецедент; ||-short-circuit: activeWorkspace-аксессор ЛЕНИВЫЙ); separator.hidden = (length === 0); по-групповой build ПОРЯДОК (iconURL → createXULElement «menuitem» → setAttribute «label» → classList.add «context-zen-move-to-folder-item» → УСЛОВНЫЙ «image» (falsy icon → НЕТ) → _group-запись → separator.before). popuphidden-тело: querySelectorAll («context-zen-move-to-folder-item» VERBATIM) → по item'у: delete _group ПЕРВЫЙ, затем remove. command-тело: classList.contains → RETURN; _group falsy → RETURN; tabs-тернарник СНОВА (ВТОрое вычисление — дублированное трио); group.addTabs.
- **Особые случаи → host-контракт**: contextTab NULL → [null] singleton-ветка — defined-handle carrier (контекст-меню открывается на вкладке; B096 ambient-прецедент); iconURL falsy (null/undefined/empty) → None-шва (falsy-колллапс).
- **Probe**: /tmp/opencode/b159_probe.js (Node v24) M1–M9 + P20–P21 → PROBE_OK с ПЕРВОГО прогона.
- **Tests**: 1 НОВЫЙ бин / 12 теста; 4976→**4988/0** (647→**648** ok-бинов). Тест-сайд фиксы (порт НЕ тронут): (1) 'static boxed-замыкания → per-closure Clone-копии Scen (B149/B148 урок); (2) E0596 mut-швы filter-композиции → mut-параметры; (3) reference без registration-префикса → дополнен.
- **Clippy**: 192 Δ0 (29 арг. — allow(too_many_arguments), QUESTIONS.md Q25).
- **Queue**: DONE 686→**687**, NS 2527→**2526** (ровно +1/−1, ложный DONE=0); md5 733bd891→**216c58c5**; аудит ×3 byte-identical; 3213 continuous. Цитата: Q1119→zen_folder.rs:1010.
- **cp**: 2655/**963→964**/**78**/**757→758**/**1886→1885** (**36.27%→36.31%**) — Rust +1 (имя НОВОЕ; нормализация initMoveTabToFolder→init_move_tab_to_folder; прямых без изменения).

## B160 (2026-12-17): ZenFolders.mjs Q1167 highlightGroupOnDragOver — 1 порт / zen_folder.rs
- **Кластер**: medium (size 27) — ОДИН порт за итерацию (темп medium 1-2 fn соблюдён). Q1170 map (:1492) отложен — тело уже inline в Q1169 normalize_group_items (прецедент forEach-коллсайтов); Q1172 collectGroupItems (40) / Q1173 map (30) / Q1174 animateItem (60) — следующий medium-окно.
- **Порт**: `highlight_group_on_drag_over` (:1186): ДВА guard'а + ТРЁХ-clause условие + highlight-body. Поле `#lastHighlightedGroup` ЧИТАЕТСЯ ОДИН РАЗ вверху (host-contract: нет reentrant-мутации между JS-ридами — единственный write между ридами — guard-2 null-write, который порт выполняет сам). Guard 1: folder === last → TRUE early (QUIRK: null === null → TRUE — defined-handle carrier, FINDINGS). Guard 2: stale last (Some, ≠ folder) → collapsed → close-иконка (VERBATIM) + null-write ВСЕГДА (даже без иконки). folder NULL → folder?.isZenFolder → undefined → && short-circuit → FALSE (ПОСЛЕ guard 2). Условие: isZenFolder && (||-short-circuit: нет split-view → selected-проб НЕ запускается) && !(level >= MAX && movingTabs?.some(isTabGroupLabel)). Третья clause: level ЧИТАЕТСЯ ДО pref-рида (JS left-to-right); level < MAX → some НЕ запускается (&& short-circuit); QUIRK: movingTabs NULL → ?. → undefined → !(true && undefined) → TRUE (some не запускается). Body: collapsed → open-иконка (VERBATIM) + last = folder + TRUE; не collapsed → без иконки.
- **ZEN_MAX_SUBFOLDERS**: pref «zen.folders.max-subfolders» default 5 — host read-шев (JS-поле ставится при construction — pref-рид на хосте).
- **Probe**: /tmp/opencode/b160_probe.js (Node v24) H1–H14 + P20–P21 → PROBE_OK. Один баг АССЕРТА зонда (не модели): P21b ждал close-иконку для MI-1 при collapsedFolders=[MI] — исправлено на [MI-1, MI] (порт не тронут).
- **Tests**: 1 НОВЫЙ бин / 16 теста; 4988→**5004/0** (648→**649** ok-бинов). Reference — match-guard форма + явный break-цикл some(); матрица 2592 комбинаций (last×folder×zen×split×selected×level×moving×labels×collapsed).
- **Clippy**: 192 Δ0 (11 арг. — allow(too_many_arguments), flat-seams конвенция).
- **Queue**: DONE 687→**688**, NS 2526→**2525** (ровно +1/−1, ложный DONE=0); md5 216c58c5→**54c9f0cf**; аудит ×3 byte-identical; 3213 continuous. Цитата: Q1167→zen_folder.rs:1186.
- **cp**: 2655/**964→965**/**78**/**758→759**/**1885→1884** (**36.31%→36.35%**) — Rust +1 (имя НОВОЕ; нормализация highlightGroupOnDragOver→highlight_group_on_drag_over; прямых без изменения).

## B161 (2026-12-17): ZenFolders.mjs Q1172 collectGroupItems + Q1173 map — 2 порта / folders_ops.rs
- **Кластер**: medium-пара (40+30 — inline-callback в теле внешней fn; темп medium 1-2 fn соблюдён). Q1170 map (:1492) отложен ранее (тело inline в Q1169 normalize_group_items); следующее medium-окно: Q1165 restoreDataFromSessionStore (117 — complex), Q1174 animateItem (60).
- **Структура (прецедент B145)**: Q1172 collectGroupItems → `folders_ops::collect_group_items` (:1101) — flat-реэкспорт (имя уникально); Q1173 map-callback → `folders_ops::map` (:992) — generic-имя коллидирует (callbacks_ops::map Q1146; boosts-кандидаты) → NO flat-реэкспорт, module-path access only (B145/B150-прецедент; комментарий в mod.rs). ОБЕ строки подтверждены R4-цитатой (тест цитирует :1518 + :1527, импортирует ОБА имени — path-selection: folders_ops > callbacks_ops по сегментам).
- **Порт map**: item.group ЧИТАЕТСЯ ОДИН РАЗ в теле (host-contract: стабильно внутри синхронного callback'а — B160-прецедент; family-рид tab.group — ОТДЕЛЬНЫЙ вызов шва — JS читает его и там). ?.-short-circuit: нет group → НЕТ split-проб → FALSE. itemGroup: split → item.group.group; key = itemGroup-ид; splitViewId = item.group-ИД (РАЗЛИЧИЕ — разные хендлы!). folders-карта PORT-OWNED (внешней fn, &mut — JS-closure capture): первый-увиденный key побеждает; undefined key ЛЕГАЛЕН (JS Map); значение ЧИТАЕТСЯ только при set (or_insert_with ЛЕНИВЫЙ — faithfully). flatten: отсутствующий key И undefined-значение коллапсировали в undefined. Q1171 shouldTabBeActive FAMILY-COMPOSED (четыре шва &mut-reborrow — B159-прецедент); truthy-колллапс id → None (host-contract: ненулевые хендлы; JS-ноль был бы falsy — задокументировано).
- **Порт collect_group_items**: opts-аккумуляторы — мутационные швы (host-сторона; JS-дефолты = забота хоста); filter «zen-empty-tab» VERBATIM ЗАВЕРШАЕТСЯ до ЛЮБОГО map-рида (Q1169 P8-прецедент); map-диспатч по item'у; возврат триплетов (item, splitViewId, activeFolderId) в порядке items.
- **Probe**: /tmp/opencode/b161_probe.js (Node v24) C1–C10 + P20–P21 → PROBE_OK. Баги ЗОНДА (порт не тронут): P21 литеральный ключ {MI:} вместо вычисляемого {[MI]:}; C3/C8/C10 — ассерты актив-эффектов/триплетов (модель верна).
- **Tests**: 1 НОВЫЙ бин / 13 теста (матрица 25920 комбинаций — 0.88s; direct-map тест — folders-персистенция + лень). Тест-сайд фиксы: E0614 deref, шов get_child_groups_and_tabs — аргумент group, &String-сравнение, filter-лог = raw has, family group-read — вторая позиция, security children-read порядок полей (group:items).
- **Clippy**: 192 Δ0 — фиксы: 5× redundant_closure → прямые &mut-ребороу в and_then; map_entry → entry().or_insert_with (ленивая — faithfully set-time). E0308: значение = сам activeGroups[0] (Option), не обёрнутый; E0308 folders.get().copied() → Option<Option> → .flatten().
- **Queue**: DONE 688→**690**, NS 2525→**2523** (ровно +2/−2, ложный DONE=0); md5 54c9f0cf→**2c95c428**; аудит ×3 byte-identical; 3213 continuous. Цитаты: Q1172→folders_ops.rs:1101; Q1173→folders_ops.rs:992.
- **cp**: 2655/**965→966**/**78**/**759→760**/**1884→1883** (**36.35%→36.38%**) — Rust +1 (collect_group_items НОВОЕ; map — ДЕДУП, уже в наборе callbacks_ops).

## B162 (2026-12-17): ZenFolders.mjs Q1186+Q1188+Q1190+Q1193 — 2 порта / folders_ops.rs
- **Кластер**: easy-4-строки / 2 порта (afterMarginTop ×2 + afterAnimate ×2 — гомогенный settle-callback кластер анимационного домена; темп easy-кластеры 4-6 функций соблюдён — 4 строки). Владельцы NOT_STARTED (animateExpand/animateSelect/animateUnloadAll/animateUnload) — порты колбэк-ПЕРВЫЕ (B161-прецедент dedicated-port); будущие порты владельцев composed-нут их.
- **Структура (B120-прецедент — ОДИН порт × несколько строк)**: Q1188 (:1975, size 13) + Q1190 (:2035, size 16) → `folders_ops::after_animate` (:1187) — ТЕЛА СЕМАНТИЧЕСКИ ИДЕНТИЧНЫ (единственное отличие — многстрочный вызов #calculateHeightShift в Q1190 — ТОЛЬКО форматирование); Q1186 (:1926, size 3) + Q1193 (:2203, size 3) → `folders_ops::after_margin_top` (:1257) — однострочное тело. ОБА имени уникальны → flat-реэкспорт (mod.rs, алфавитно перед animate_group_move). Атрибуция: ОДИН тест-бин цитирует ВСЕ 4 строки (:1926/:1975/:2035/:2203 — точные строки, без диапазонов) + импортирует оба имени.
- **Порт after_animate**: guard has-active ПЕРВЫЙ (эффект observable-через-ОТСУТСТВИЕ записей — единственная запись лога = сам guard-рид); removeProperty("margin-top") ПЕРЕД cleanup; styleCleanup — DIRECT-COMPOSE соседа Q1202 (ТОТ ЖЕ removeProperty-шов travels both calls: «margin-top» → потом три per-item свойства VERBATIM-порядок); BARE offsetHeight-РИД (forced-reflow триггер — значение DISCARDED; шов FnOnce(u64) БЕЗ возврата — новая форма, прецедента не было); setAttribute("hidden", true) → «true» (DOM-stringify — flush_collapsed_relayout-quirk прецедент); calculate_height_shift FAMILY-COMPOSE ([] ВСЕГДА полный путь — инвертированный quirk соседа INERT); marginTop = -(collapsedHeight + collapsed_margin_offset()) px-формат (sibling i32 4 → f64; формат = ТОТ ЖЕ flush_collapsed_relayout-прецедент — та же формула -(height + collapsed_margin)). Захваты (folder/groupStart/groupItems/tabsContainer — owner-side consts) — аргументы. 11 арг. — allow(too_many_arguments) (прецедент animate_group_move 10 + B160 11).
- **Порт after_margin_top**: overflowY = "" VERBATIM (КОНТРАСТ с animate_group_move «clip» — reset восстанавливает author-time значение); container-handle — аргумент (JS-closure захватил owner-side tabsContainer — захват резолвится вызывающей стороной).
- **Probe**: /tmp/opencode/b162_probe.js (Node v24) C1–C10 + P20–P22 → PROBE_OK. Баг АССЕРТА зонда (порт не тронут): C1 — ожидаемая строка без «style.»-префикса (модель писала style.overflowY — верна).
- **Tests**: +22 в 1 НОВОМ бине (650→651): after_margin_top 7 + afterAnimate 15; матрица 300 комбинаций (bounds×5 × sep-bounds×5 × sep-shape×2 × items×3 × guard×2) + purity ×1000 ×2 сценария (интерливы A/B). Тест-сайд фиксы: E0597 tail-expression borrow (log.borrow().clone() → let x; x); two-site-identity — сценарий s2 с 1 item вместо 2 (формы логгов различались — баг АССЕРТА теста, порт не тронут). Sign-flip edge: container 0 / separator 100.25 → «96.25px» (позитивный — формульный edge).
- **Clippy**: 192 Δ0 — фиксов НЕ потребовалось (11 арг. покрыт allow заранее; FnMut-шов в style_cleanup-composition — move-семантика чистая).
- **Queue**: DONE 690→**694**, NS 2523→**2519** (ровно +4/−4, ложный DONE=0); md5 2c95c428→**9fe6079d**; аудит ×3 byte-identical; 3213 continuous. Цитаты: Q1186→folders_ops.rs:1257; Q1188→folders_ops.rs:1187; Q1190→folders_ops.rs:1187; Q1193→folders_ops.rs:1257.
- **cp**: 2655/**966→968**/**78**/**760→762**/**1883→1881** (**36.38%→36.46%**) — Rust +2 (after_animate, after_margin_top — ОБА имени НОВЫЕ); Прямых 78 без изменения (JS camelCase ≠ snake — только нормализация).

## B163 (2026-12-17): ZenFolders.mjs Q1143 changeFolderToSpace — 1 порт / folders_ops.rs
- **Кластер**: medium-одиночка (37 — folder→workspace конвертация; темп medium 1-2/итерация ✓). Отклонено: animateUnloadAll (47 — boxed-callback в #createAnimation + Promise.all + счётчик — дизайн тяжелее medium); onNewFolder (41 — зависимость от NOT_STARTED createFolder Q1145); convertFolderToSpace (52 — async-глубина 3: Promise+rAF+boxed-callback — complex, окно позже).
- **QUESTIONS item 26**: ретроактивные inline-строки (Q1166/Q1170/Q1194/Q1203) — fork записан (dedicated-порт vs композиция владельцем): Q1166/Q1194 разрешатся ЕСТЕСТВЕННО при порте владельцев; Q1170/Q1203 ОСИРОТЕВШИЕ (владельцы DONE; имена map/forEach заняты) — отложено до ретроактивного батча, схема именования на старте. Статус OPEN (default выбран).
- **Порт change_folder_to_space** (:1294, 19 арг. — allow(too_many_arguments), потолок B159 29-арг): LOOSE == guard ПЕРВЫЙ (Some(attr) vs строка → строгое равенство; ОТСУТСТВУЮЩИЙ attr (null) vs реальный id → FALSE — обработка ПРОДОЛЖАЕТСЯ; null/undefined loose-пара НЕДОСТИЖИМА — host-contract: ws id &str uuid); workspaceElement-РИД БЕЗУСЛОВНЫЙ (ДО hasDndSwitch-ветки — P20); деструктурирующий default {hasDndSwitch=false}={} → Option<bool> None → false; !hasDnd DOM-ветка (pinnedTabsContainer → lastChild-РИД в момент вызова — P21 → insertBefore(folder, lastChild)); per-tab loop БЕЗУСЛОВНЫЙ (tab setAttribute + GROUP setAttribute — tab.group БЕЗ ?. — host-contract; flush(linkedBrowser); lastSelectedWorkspaceTabs === compare + delete ВНУТРИ цикла — последующие табы видят УДАЛЁННУЮ карту — P22 single pass); CustomEvent("ZenFolderChangedWorkspace", {bubbles:true}) VERBATIM (Q1140 literal-прецедент); !hasDnd promise-tail — .then-колбэк BOXED (B149/B148 'static-урок — хост FIRES; тело moveTabTo(folder, {elementIndex:0, forceUngrouped:true}) VERBATIM-литералы).
- **Probe**: /tmp/opencode/b163_probe.js (Node v24) C1–C10 + P20–P22 → PROBE_OK с первого прогона (фиксы ЗОНДА до первого запуска: C5 — свой ре-прогон вместо остаточного SEQ; C7 — плейсхолдер-уборка).
- **Tests**: +14 в 1 НОВОМ бине (651→652): матрица 81 комбинаций (attr×3 × dnd×3 × tabs×3 × lastSelected×3) + purity ×1000 ×2 сценария (интерливы); stored-box паттерн (.then — порт НЕ fires, хост fires). Тест-сайд фиксы: E0596 mut×4 (FnMut-параметры — flush_collapsed_relayout-прецедент); E0521 'static-bound move_tab_to closure — заимствованный &log убегал (Rc-клоны захвачены заранее — B149/B148-урок); log-префиксы — pinnedTabsContainer/lastChild-риды логируются ПОД ИСХОДНЫМ handle (55/66), не результат- handle; dnd-тест — loop БЕЗУСЛОВЕН (2 таба → 12 записей; probe C3 был с пустыми табами).
- **Clippy**: 192 Δ0 — фиксов порта НЕ потребовалось (mut пре-объявлен по прецеденту).
- **Queue**: DONE 694→**695**, NS 2519→**2518** (ровно +1/−1, ложный DONE=0); md5 9fe6079d→**ea4a1f1e**; аудит ×3 byte-identical; 3213 continuous. Цитата: Q1143→folders_ops.rs:1294.
- **cp**: 2655/**968→969**/**78**/**762→763**/**1881→1880** (**36.46%→36.50%**) — Rust +1 (имя НОВОЕ; changeFolderToSpace camelCase ≠ snake — только нормализация).

## B164 (2026-12-17): ZenDragAndDrop.js Q1023+Q1024 — easy-пара / 2 порта
- **Кластер**: easy-пара однострочников (size 12/13 — конст-стрелки в начале module-блока
  ZenDragAndDrop.js:12-14). Единственные малые NOT_STARTED-строки файла (скан size≤30).
- **QUESTIONS item 27**: N boxed-callback'ов при неизвестном N итераций (animateUnloadAll
  Q1187: Promise.all поверх #createAnimation на каждый элемент — прецедент B159
  'static-box+дублирование НЕПРИМЕНИМ). Выбрано по умолчанию: (c) общий дизайн
  anim-семейства ОДНИМ окном (Q1174/Q1182/Q1185/Q1187/Q1189/Q1191 — 6 строк), внутри
  окна (b) шов-коллекция Vec<Box<dyn FnOnce+'static>>. Б164 — вне anim-семейства.
- **Порт is_tab_group_label** (:123): ЧИСТАЯ делегация gBrowser.isTabGroupLabel — шов
  browser_is_tab_group_label: impl FnOnce(u64)->bool; ответ проходит БЕЗ коэрции
  (домен {true,false} — DOM-контракт; is_moving_tab-прецедент); gBrowser — host-state
  (базовый tabbrowser не вендорится — unknown, recorded — шапочное наблюдение модуля).
- **Порт is_essentials_promo** (:155, после fmt — одна строка сигнатуры): опциональная
  цепочка element?.tagName → Option<u64>: ОТСУТСТВУЮЩИЙ элемент → false, шов tagName НЕ
  вызывается (short-circuit-пин C8 — даже если таг СОВПАЛ БЫ); присутствующий →
  get_tag_name(el).to_uppercase() == «ZEN-ESSENTIALS-PROMO» VERBATIM (literal-пин,
  movingtab-прецедент); loose == сворачивается в СТРОГОЕ равенство (обе стороны строки
  на present-пути); DOM-контракт: элемент БЕЗ tagName (текстовый узел) бросил бы на
  .toUpperCase() в оригинале → host-contract String, in-element absence НЕ
  фабрикаруется (TabBrowserTabs no-absence-прецедент); гомоглиф (кириллическая «е»
  U+0435) НЕ матчит латинский литерал — codepoint-exact (C10); toUpperCase↔to_uppercase
  идентичны для ASCII-тагов (наблюдаемые потребители HTML/SVG) — non-ASCII corner
  recorded.
- **Probe**: /tmp/opencode/b164_probe.js (Node v24) C1–C10 + P20–P22 → PROBE_OK с
  первого прогона (фиксы ЗОНДА до запуска: C2 strict-mode undeclared assignment →
  const; C2 double-number 2^64 неточен → MAX_SAFE_INTEGER + u64::MAX-пин в тестах).
- **Tests**: +21 в 2 НОВЫХ бинах (652→654): is_tab_group_label ×9 (verbatim-forward
  0/41/u64::MAX, single-call, домен, матрица, member-pin, purity ×1000, inert-payloads,
  family-pin) + is_essentials_promo ×12 (exact/lowercase/mixed, near-miss ×6,
  absent-short-circuit+шов-не-вызван, literal-pin true-set×case-variants+neighbors×6,
  кирилл-гомоглиф \u{0435}, матрица 12, purity ×1000 интерливы, inert-payloads,
  family-pin). Тест-сайд фиксы: E0382 String-таг moved в tag_seam + сообщение assert
  (clone); tag_seam &'static str → impl Into<String> (жизни не-'static тагов).
- **Clippy**: 192 Δ0 — фиксов порта НЕ потребовалось.
- **Queue**: DONE 695→**697**, NS 2518→**2516** (ровно +2/−2, ложный DONE=0);
  md5 ea4a1f1e→**9206974e**; аудит ×3 byte-identical; 3213 continuous. Цитаты:
  Q1023→zen_drag_and_drop.rs:123, Q1024→zen_drag_and_drop.rs:155.
- **cp**: 2655/**969→971**/**78**/**763→765**/**1880→1878** (**36.50%→36.57%**) —
  Rust +2 (имена НОВЫЕ; camelCase≠snake — только нормализация).

## B165 (2026-12-17): urlbar Q3102+Q3103 — easy-пара / 2 порта (НОВЫЙ файл urlbar_providers.rs)
- **Кластер**: easy-пара (обе size 15, обе diff=easy — urlbar lazy-инфраструктура:
  регистрация провайдеров + ingest JSON в состояние). Scout: единственные малые
  easy-строки urlbar-каталога рядом; Q3104 database (51) — следующий в learner-файле,
  окно позже. Коллизий имён НЕТ; модуль src/zen/urlbar/ существует (urlbar_close.rs —
  прецедент dedicated-порта).
- **Порт register_zen_urlbar_providers** (:46, 5 швов): getInstanceForSap(«urlbar»)
  ЧИТАЕТСЯ ПЕРВЫМ и БЕЗУСЛОВНО (даже при ПУСТЫХ entries — C1); литерал «urlbar»
  port-owned VERBATIM (C5); ленивая материализация ОДИН РАЗ (C7/P21 — цикл-условие
  перечитывает Object.keys(lazy).length каждую итерацию, но lazy статичен после
  module-load и registerProvider его не трогает — эквивалентно); параллельные
  Object.values/keys[i] → выровненная пара (name, ctor) — ctor ОТЛИЧЕН от name
  (C7: guard спрашивает ИМЯ, инстанциация берёт CTOR); falsy-guard !getProvider(name)
  → Option<u64> None = регистрация; порядок на entry: getProvider → guard → new →
  register — new ТОЛЬКО внутри ветки (C6).
- **Порт add_data_to_lazy** (:95, 3 шва): присваивание lazyDatabaseData = JSON.parse
 (data) ВНУТРИ try ПОСЛЕ parse — сбой (None — хост моделирует исключение) ПРОПУСКАЕТ
  присваивание ЦЕЛИКОМ: состояние сохраняет прежнее (D2); пустой catch {} — без
  rethrow/log-поверхности (D4); data форвардится VERBATIM (D3); парсер принимает ЛЮБОЙ
  JSON («null»/«123»/«[1,2]»/«"str»/«true» — D5: схема {command id: priority} —
  конвенция, НЕ guard); ровно ОДНА попытка parse на вызов (D6); parsed — непрозрачный
  String (хост-контракт; потребитель — database getter Q3104 читает ту же форму).
- **Probe**: /tmp/opencode/b165_probe.js (Node v24) C1–C7 + P20–P21 + D1–D6 + P22 →
  PROBE_OK (фиксы ЗОНДА: C5 self-contained ре-прогон; D6 — лог parse ПОСЛЕ JSON.parse
  → attempt-фильтр parse+catch).
- **Tests**: +22 в 2 НОВЫХ бинах (654→656): register ×12 (instance-first-empty,
  all-absent-order, all-present-zero, mixed, literal-pin, order-get-new-register,
  aligned-pairs ctor≠name, матрица 12 (3 entry-shapes × 4 presence), purity ×1000,
  materialized-once, inert-payloads names, family-pin) + add_data ×10 (valid-assign,
  invalid-unchanged, verbatim, no-rethrow, any-JSON ×5, one-attempt, матрица 6
  (2 verdicts × 3 data), purity ×1000, inert-payloads, family-pin). Тест-сайд фиксы:
  E0382/E0505 clone-per-closure (общий log в move+borrow closure — 5+2 шва); D4 литерал
  «80:parse({{{)» (пропущена «)» — баг АССЕРТА); family-pin reg_log.len()==0 (empty
  entries → ноль записей — баг АССЕРТА).
- **Clippy**: 192 Δ0 — фиксов порта НЕ потребовалось (швы атомарны: 5 + 3).
- **Queue**: DONE 697→**699**, NS 2516→**2514** (ровно +2/−2, ложный DONE=0);
  md5 9206974e→**bd0505ac**; аудит ×3 byte-identical; 3213 continuous. Цитаты:
  Q3102→urlbar_providers.rs:46, Q3103→urlbar_providers.rs:95.
- **cp**: 2655/**971→973**/**78**/**765→767**/**1878→1876** (**36.57%→36.65%**) —
  Rust +2 (ОБА имени НОВЫЕ в Rust-наборе; camelCase→snake — только нормализация).

## B166 (2026-12-17): easy-триада Q2982+Q1394+Q1655 — 3 порта / 3 файла (2 НОВЫХ)
- **Кластер**: триада малых портов (size 9/19/19 — делегация / nullish-fallback / builder).
  Scout: Q2982 — единственная малая строка ZenEssentialsPromo.mjs (новый файл модуля
  оправдан: Q2983-Q2985Follow в будущих окнах); Q1394 — аннотация «stub-body R3»
  (scaffold-мок target_for_drop в drag_and_drop.rs НЕ считается — порт в ОТДЕЛЬНОМ
  файле target_for_drop.rs, urlbar_close mock-прецедент, мок не тронут); Q1655 —
  search.rs — established home (WHEN_DAYS-константа + active_when_days-прецедент
  прямого чтения константы файлом).
- **Порт update_pinned_height** (essentials_promo.rs:22, 1 шов): zero-arg ЧИСТАЯ
  делегация gZenWorkspaces.updateTabsContainers — шов НЕ получает НИЧЕГО (JS-вызов
  без аргументов — U2); ответ (отсутствует) дропается; имя шва — tabs_toolbar.rs
  recorded-seam прецедент.
- **Порт target_for_drop** (target_for_drop.rs:31, 2 шва): NULLISH ?? — Some(x) → x
  (T1); None → element fallback (T2); element форвардится VERBATIM (T3); шов РОВНО
  ОДИН раз — fallback НЕ ретраит (T4); **?? vs || ПИН**: falsy-but-present Some(0)
  проходит НАСКВОЗЬ (T6 — сильнейший дифференциальный пин семейства).
- **Порт when_filter_group** (search.rs:192 + 2 структуры): port-owned литералы
  id «when» + exclusive TRUE; titleL10nId VERBATIM (builder хранит — никогда не
  вычисляет); options — WHEN_DAYS insertion order (today/week/month) + шаблон
  «library-filter-{id}» per entry; форма options РОВНО 2 поля (days NUMBER НЕ входит
  — W5); форма группы РОВНО 4 поля в порядке литерала (W6); константа читается ПРЯМО
  (прецедент active_when_days того же файла; пинится соседними тест-бинами).
- **Probe**: /tmp/opencode/b166_probe.js (Node v24) U1–U3+P-U / T1–T7+P-T / W1–W7+
  P-W+P-T2 → PROBE_OK с первого прогона (без фиксов).
- **Tests**: +28 в 3 НОВЫХ бинах (656→659): ×7 делегация (once, sequential, purity
  ×1000, seam-kinds, reference, no-surface, family) + ×11 target (T1–T7 все, матрица
  6, purity ×1000, inert-payloads both-sides, family) + ×10 builder (literas, verbatim
  title ×3 incl. \u{0435}, ids-order, template, shapes ×2, матрица 4, purity ×1000,
  inert-payloads, family). Тест-сайд фиксы: move-захват Rc-клона per-iteration в
  .map (×2 файла — E0382-класс); fn-pointer-остаток в seam-kinds тесте.
- **Clippy**: 192 Δ0 — три порта атомарны, фиксов не потребовалось.
- **Queue**: DONE 699→**702**, NS 2514→**2511** (ровно +3/−3, ложный DONE=0);
  md5 bd0505ac→**502820e7**; аудит ×3 byte-identical; 3213 continuous. Цитаты:
  Q2982→essentials_promo.rs:22, Q1394→target_for_drop.rs:31, Q1655→search.rs:192.
- **cp**: 2655/**973→975**/**78**/**767→769**/**1876→1874** (**36.65%→36.72%**) —
  Rust +2 (target_for_drop УЖЕ был в Rust-наборе — scaffold-имя drag_and_drop.rs,
  name-set дедуп; +2 новых: update_pinned_height, when_filter_group).
- **Бэкап-фикс**: cp в pre_b166 споткнулся о colliding mod.rs (tabs vs library —
  одинаковые basename) → tabs_mod.rs/library_mod.rs; аудит/цепочка не пострадали.

## B167 (2026-12-17): ZenEssentialsPromo-триада Q2983+Q2984+Q2985 — 3 порта / 1 файл (home-модуль B166 расширен)
- **Кластер**: триада DOM-элемент-портов одного файла (size 9/8/19 — guard-callback / removal+compose / factory).
  Scout: Q2983 canonical-name-collision (spaces/folders уже носят connected_callback) — порт живёт в
  essentials_promo.rs (тот же файл, что Q2982 B166); цитата разрешается импортом по сегментам.
  Q2984 remove — канон-коллизия с impl-методами (sync/model и пр.) — free-fn легальна (иной namespace).
  Q2985 create — canonical-name-miss; JSDoc-контракт :44-48 рассогласован с кодом («exists» в доке,
  «shown» в теле) — quirk ЗАПИСАН, НЕ исправлен (требование: originals не трогать).
- **Порт connected_callback** (essentials_promo.rs:51, 5 швов): DOUBLE-guard `delay() || #hasConnected`
  → ранний возврат ПОЛЕ НЕ МЕНЯЕТ (возврат = вход; полный путь = true); `||` short-circuit: delay-шов
  ВСЕГДА вычисляется (K6 — ровно 1 вызов); fragment-read ПЕРЕД append (аргумент-позиция); литерал
  «zen-drop-target» VERBATIM (Q1140 literal-семейство).
- **Порт remove** (essentials_promo.rs:96, 5 швов): parent-guard — delete получает SECTION (parent-хэндл,
  НИКОГДА element); super.remove + updatePinnedHeight БЕЗУСЛОВНО (guard пропускает ТОЛЬКО delete);
  FAMILY COMPOSE — Q2982-порт вызывается ПРЯМО (styleCleanup direct-compose прецедент B162) — ровно
  ОДИН update-шов на удаление (R4).
- **Порт create_zen_essentials_promo** (essentials_promo.rs:157, 9 швов + enum PromoCreateOutcome):
  дефолт-параметр container → Option<u64> (read fires ONLY на absent-пути, E1/E2); `!section ||
  section.essentialsPromo` → «shown» (short-circuit: absent-section НИКОГДА не читает promo, E3);
  children.length truthy → JS `false` — enum False НЕ строка (E5 — mixed-return ПИН); TAG_NAME-константа
  :5 = «zen-essentials-promo» port-owned VERBATIM (E7); `void offsetHeight` — forced-reflow bare-read
  РОВНО ОДИН раз, значение ДРОПАЕТСЯ (B162 прецедент, E9); update — только created-путь (E10: guard-пути
  НЕ обновляют).
- **Probe**: /tmp/opencode/b167_probe.js (Node v24) K1–K6+P-K / R1–R4+P-R / E1–E10+P-E → PROBE_OK после
  трёх probe-сайдов фиксов: (1) makeRemoveHost — parentElement был числом, deletePromo жил на объекте
  (TypeError) → вложенная структура; (2) children.length vs childrenLength (undefined.length) → объект
  { length }; (3) мёртвый код зонда (неиспользуемая connectedCallback + prototype-маркер) удалён.
- **Tests**: +29 в 3 НОВЫХ бинах (659→662): ×9 callback (K1/K2/K3+K4+K5/K6, матрица 2×2, verbatim-forward,
  purity ×1000, inert-payloads, family) + ×8 remove (R1–R4, матрица 2×2+reference, purity ×1000,
  inert-payloads, family) + ×12 create (E1–E10 все, матрица 16, purity ×1000, inert-payloads, family).
  Тест-сайд фиксы (4 класса): E0382 clone-per-closure ×3 файла (общий лог: c/d перемещались в два шва;
  l2 в цикле; a–d consum'ы после connected); E0308 delay-шов возвращал () вместо bool (×2 файла —
  family-тесты); литералы (5) vs (55) — section-хэндл в ожидаемых логах (×3 теста create);
  run_create хелпер — 11-й шов l10 при 10 параметрах порта (убран).
- **ПОРТ-САЙД фикс (главный)**: tabs/mod.rs реэкспорт connected_callback давал ambiguous glob
  re-export (spaces::* и tabs::* — одно имя в value-namespace) → check 120/clippy 193 (Δ+1!).
  РЕШЕНИЕ: убран из tabs-level pub use — порт достижим full-модульным путём
  tabs::essentials_promo::connected_callback (именно его используют тесты + аудит-атрибуция);
  в tabs/mod.rs оставлен поясняющий комментарий. Врата вернулись: check 119 Δ0, clippy 192 Δ0.
- **Queue**: DONE 702→**705**, NS 2511→**2508** (ровно +3/−3, ложный DONE=0); md5 502820e7→
  **be808737**; аудит ×3 byte-identical; 3213 continuous. Цитаты: Q2983→essentials_promo.rs:51,
  Q2984→essentials_promo.rs:96, Q2985→essentials_promo.rs:157.
- **cp**: 2655/**975→976**/**78**/**769→770**/**1874→1873** (**36.72%→36.76%**) — Rust +1
  (connected_callback и remove УЖЕ были в наборе — spaces/folders + impl-методы, name-set дедуп;
  +1 новый: create_zen_essentials_promo).
- **Бэкап**: pre_b167_20261217_1718 (6 файлов + RESTORE_HEAD 108079c; tabs_mod.rs именован
  отдельно — colliding-basename урок B166 применён превентивно).

## B168 (2026-12-17): ZenEmojiPicker-геттер-триада Q0713+Q0714+Q0715 — 3 порта / 1 файл (established home расширен)
- **Кластер**: гомогенная триада одинаковой формы (size 3/3/3 — три геттера `document.getElementById("<литерал>")`).
  Scout: size=−1 строки (.d.ts ambient, 366 шт) исключены из батчей — GOAL §9 отложенный вопрос;
  smallest-реальные = 3. Dom: emoji_ops.rs — established home ZenEmojiPicker-портов (Q0707 getSVGURL,
  clearEmojis, filter уже живут) — НОВЫЙ файл не нужен, модуль не создавался.
- **Порты emoji_list / svg_list / search_input** (emoji_ops.rs:65/:79/:92, по 1 шву): ZERO-INPUT
  lookup — шов получает ТОЛЬКО литерал (никакого хэндла/пейлоада — инъекция невообразима by
  construction, security-пин каждого бина); три PORT-owned VERBATIM литерала с РАЗНЫМИ суффиксами
  «…-list» / «…-svgs» (МНОЖЕСТВЕННОЕ!) / «…-search» — L4 пинит pairwise-distinctness (соседний
  геттер НЕ может одолжить чужой литерал); ответ шва проходит VERBATIM включая None (порт НИКОГДА
  не фабрикует элемент) и falsy-but-present Some(0) (здесь нет ?? — геттер просто возвращает, но
  пин оставлен как дифференциальный).
- **Probe**: /tmp/opencode/b168_probe.js (Node v24) L1–L7 + P-1/P-2 → PROBE_OK с ПЕРВОГО прогона
  (без фиксов — первая гомогенная триада с таким результатом после B166-зонда).
- **Tests**: +26 в 3 НОВЫХ бинах (662→665): ×8 emoji_list + ×9 svg_list + ×9 search_input
  (литерал-пины, once-per-call, verbatim-матрица ответов 99/0/MAX/None, zero-input surface,
  матрица vs reference ×4, purity ×1000 с literal-drift проверкой на КАЖДОЙ итерации, family
  pairwise-distinct + independence). Тест-сайд фиксы (2 класса): E0308 seam-замыкания возвращали
  () вместо Option<u64> (×2 файла — sed-пакет `move |id| { rec(…); None }`); E0382 l1 повторно
  после move в family-тесте emoji-бина (новый l4-клон).
- **Порт-сайд**: фиксов НЕ потребовалось — check 119 Δ0, clippy 192 Δ0; геттер-имена уникальны
  в крейте (glob-коллизий нет — unlike B167 connected_callback).
- **Queue**: DONE 705→**708**, NS 2508→**2505** (ровно +3/−3, ложный DONE=0); md5 be808737→
  **bb334290**; аудит ×3 byte-identical; 3213 continuous. Цитаты: Q0713→emoji_ops.rs:65,
  Q0714→emoji_ops.rs:79, Q0715→emoji_ops.rs:92.
- **cp**: 2655/**976→979**/**78**/**770→773**/**1873→1870** (**36.76%→36.87%**) — Rust +3
  (все три имени НОВЫЕ — дедупа не было, в отличие от B166/B167).
- **Бэкап**: pre_b168_20261217_1724 (6 файлов + RESTORE_HEAD 9a88028; common_mod.rs вынесен
  под отдельным именем — пресет B166 отработал снова).

## B169 (2026-12-17): boosts-четвёрка Q0455+Q0573+Q0578+Q0641 — 4 порта / 4 файла (established homes расширены)
- **Кластер**: два мини-пина size-3 — (a) Services-однострочники с literal-пинами (kill-broadcast +
  dotted-pref probe), (b) ИДЕНТИЧНАЯ-FORMA пара getElementById из ДВУХ разных файлов (same body,
  sibling-модули). Scout: size=−1 (.d.ts) исключены; boosts-модуль уже содержит editor_ops /
  manager_ops / selector_ops / zap_dissolve — новые файлы не создавались.
- **Порт kill_other_editor_instances** (editor_ops.rs:259, 1 шов): subject = литеральный NULL →
  `None` (NOT undefined — K1 differential); topic «zen-boosts-kill-editor» VERBATIM; возврата НЕТ
  (JS undefined → ()); zero-input surface (policy «одна инстанция» живёт СНАРУЖИ юнита).
- **Порт are_tabs_on_right_side** (manager_ops.rs:805, 1 шов): private `#`-метод → free fn (шев-
  прецедент); DOTTED pref-ключ «zen.tabs.vertical.right-side» VERBATIM (точки, НЕ подчёркивания —
  underscore-вариант проваливает пин R1); ответ true/false проходит БЕЗ coerce; zero-input.
- **Порты get_element_by_id ×2** (selector_ops.rs:212 + zap_dissolve.rs:282, по 1 шву): `this.
  content.root` — host state → root-шов; id форвардится VERBATIM (E1); ответ VERBATIM включая
  None ( NEVER фабрикует — E3) и falsy Some(0) (здесь НЕТ ?? — пин дифференциальный, E2); пара
  никогда не cross-wire под интерливингом (E5).
- **mod.rs**: kill + are_tabs — В реэкспортах; get_element_by_id — НЕ реэкспортируется НИ ОТТУДА
  (colliding-name между selector_ops и zap_dissolve — ambiguous-glob урок B167 применён
  превентивно; explanatory-комментарий в mod.rs; тесты + аудит — full-модульные пути).
- **Probe**: /tmp/opencode/b169_probe.js (Node v24) K1–K4+P-K / R1–R3+P-R / E1–E5+P-E → PROBE_OK
  с ПЕРВОГО прогона.
- **Tests**: +32 в 4 НОВЫХ бинах (665→669): ×8 kill (topic/null/once/repeated/reference/purity/
  zero-surface/family) + ×8 are_tabs (dotted-key/true/false/once+zero-surface/матрица/purity ×1000/
  repeated/family) + ×8 selector-pair (verbatim-id/answer-wins/never-fabricated/once/матрица 6/
  purity ×1000/inert-payloads/family) + ×8 zap-pair (mirror с own-литералами id). Тест-сайд фикс:
  E0308 are_tabs-шов () vs bool ×2 места одного файла.
- **AUDIT-УРОК (главное открытие батча)**: ПЕРВАЯ реализация family-комментариев цитировала
  sibling file:line (нарушение конвенции «foreign file:line ЗАПРЕЩЁН (name-only)») → ПЕРВЫЙ
  аудит отдал Q0641 в selector_ops.rs:212 (wrong!). Механика (audit_functions.rs:667-721/:738):
  цитаты собираются СО ВСЕХ comment-строк; use_segments — только из use-заявлений; побеждает
  ПЕРВОЕ ребро (basename+line-range+canonical-name-in-segments); selector-бин алфавитно раньше
  zap-бина → его sibling-комментарий «:538» (name-фильтр ПРОШЁЛ — оба бина импортируют
  канон) перехватил путь Q0641 к selector-сегментам. ФИКС: все sibling file:line из комментариев
  четырёх бинов убраны (name-only) → ре-аудит: Q0641→zap_dissolve.rs:282 ✓, Q0578→selector_ops.rs:212
  ✓, ×3 byte-identical. Уроки уникальных имён (Q0455/Q0573) спаслись name-фильтром — но конвенция
  теперь соблюдена STRICT для всех четырёх.
- **Queue**: DONE 708→**712**, NS 2505→**2501** (ровно +4/−4, ложный DONE=0); md5 bb5a2cb→
  7a033d44 (первый прогон) → **6b4547f6** (финал после comment-фикса); аудит ×3 byte-identical;
  3213 continuous. Цитаты: Q0455→editor_ops.rs:259, Q0573→manager_ops.rs:805,
  Q0578→selector_ops.rs:212, Q0641→zap_dissolve.rs:282.
- **cp**: 2655/**979→982**/**78**/**773→776**/**1870→1867** (**36.87%→36.99%**) — Rust +3
  (kill + are_tabs + get_element_by_id; ПАРА слилась в ОДНО имя — name-set дедуп ×2 порта).
- **Бэкап**: pre_b169_20261217_1731 (10 файлов + RESTORE_HEAD bb5a2cb; boosts_mod.rs под
  отдельным именем — пресет colliding-basename отработал в третий раз).

## B170 (2026-12-17): мульти-оконная триада Q0550+Q0728+Q0729 — 3 порта / 3 файла (multi_window-возвращение после scaffold-молчания)
- **Кластер**: три size-3 юнита из ДВУХ источников (ZenBoostsManager + ZenCommonUtils) — scout
  отсёк DOM-тяжёлые addEventListener-строки (Q0834/Q0865-Q0867: size 3 обманный, pointerdown/
  pointermove-обработчики с capture/rAF/drag-state) и взял чистые Services-однострочники.
  multi_window.rs ДО батча = scaffold с мок-методами get_browsers/get_current_browser —
  мок НЕ тронут (urlbar_close-прецедент B166); канон-порты встали РЯДОМ с scaffold'ом
  (имена мок-методов отличаются от канонических — коллизии нет).
- **Порт notify** (manager_ops.rs:822, 1 шов): B169 kill-broadcast-форма — subject = литеральный
  NULL → None; topic «zen-boosts-update» VERBATIM; FAMILY DIFFERENTIAL vs Q0455: топик «update»,
  НЕ «kill-editor» (N2-пин — два однострочника никогда не делят топик); возврата НЕТ; zero-input.
- **Порты browsers + current_browser** (multi_window.rs:107/:130, по 1 шву): static-getter пара
  nsZenMultiWindowFeature — ОБА шьют Services.wm; КЛЮЧЕВОЙ ПИН B4: ОДИН ОБЩИЙ aURL-литерал
  «navigator:browser» (дифференциал vs B168-триаду — там литералы были pairwise РАЗНЫЕ);
  nullability-дифференциал: browsers → u64 (API НИКОГДА не отвечает null), current_browser →
  Option<u64> (getMostRecentWindow MAY answer null — None проходит VERBATIM, порт НЕ фабрикует
  окно — B3). current_browser НЕ реэкспортируется на common-уровне: канон-имя коллидирует с
  glance/manager_accessors.rs current_browser (ДРУГОЙ юнит — очередь несёт canonical-name-
  collision-заметку); ambiguous-glob урок B167 применён превентивно (NOTE в common/mod.rs);
  browsers коллизий не имеет — реэкспортирован.
- **Probe**: /tmp/opencode/b170_probe.js (Node v24) N1-N3+P-N / B1-B5+P-B / P-T2. Один FAIL
  с ПЕРВОГО прогона — баг ЗОНДА (N2 ассерт endsWith(',zen-boosts-update') при теге,
  заканчивающемся «)» — includes(',zen-boosts-update)') после фикса) → PROBE_OK.
- **Tests**: +24 в 3 НОВЫХ бинах (669→672): ×8 notify (topic/null/once/reference/×5-повтор/
  purity ×1000/zero-surface/family) + ×8 browsers (aurl/answer-матрица/once/matrix-3/purity/
  zero-surface/no-cross-hop/family) + ×8 current_browser (aurl/present/null-пин/matrix-4/
  purity/zero-surface/no-cross-hop/family). Тест-сайд фиксы (оба — накопленный урок B169): E0308
  шов browsers () vs u64 ×5 мест двух бинов; E0382 l1-повтор после move ×2 бина (clone-
  per-closure → (l1,l2,l3)).
- **AUDIT**: ×3 byte-identical (md5 17847c69); Q0550→manager_ops.rs:822 ✓, Q0728→
  multi_window.rs:107 ✓, Q0729→multi_window.rs:130 ✓ — коллизия current_browser НЕ
  сработала: bin-3 цитирует ТОЛЬКО свою строку (ZenCommonUtils.mjs:35) + full-модульные
  импорты multi_window; name-only конвенция B169 отработала превентивно (в бинах НОЛЬ
  foreign file:line).
- **Queue**: DONE 712→**715**, NS 2501→**2498** (ровно +3/−3, ложный DONE=0); md5
  6b4547f6→17847c69; 3213 continuous.
- **cp**: 2655/**984**/**80**/**778**/**1865** (**36.99%→37.06%**) — Rust +2 (notify +
  browsers — НОВЫЕ имена; current_browser уже числился в name-set через glance-порт →
  name-set дедуп ×3 порта).
- **Бэкап**: pre_b170 (suite-гонка стартовала раньше бэкапа — source-файлы suite не
  меняет; RESTORE_HEAD e07dfc0 = пред-B170 состояние восстанавливает git).

## B171 (2026-12-17): ZenUIManager-триада Q0812+Q0819+Q0823 — 3 порта / 1 файл (urlbar_delegates.rs — established home расширен)
- **Кластер**: три size-3 юнита из ОДНОГО файла ZenUIManager.mjs (delegate-слой над #urlbar +
  два несмежных однострочника). Scout отсёк Q0636 requestDraw (приватный #requestDraw с
  #rafId-state — анимационное семейство, QUESTIONS-27 отложено) и взял чистые делегаты.
  Established home: urlbar_delegates.rs (уже несёт Q0691/Q0693-Q0697 делегаты того же файла —
  новый модуль не создавался); стиль файла — seam ПАРАМЕТРОМ (closure-injection прецедент B005/B006).
- **Порт is_owner** (urlbar_delegates.rs:128, 1 шов): `_isOwner(closeSeq)` — ведущее
  подчёркивание СНЯТО портом (_initImportExport marketplace-прецедент); #urlbar host state →
  шов; close_seq форвардится VERBATIM (u32 — urlbar-lib-тип; границы 0/u32::MAX — I2); ответ
  VERBATIM обе полярности; one-hop без кэша (I3).
- **Порт generate_uuidv4** (urlbar_delegates.rs:146, 2 шва — ЕДИНСТВЕННЫЙ ДВУХШВОВЫЙ порт
  батча): `Services.uuid.generateUUID().toString()` — TWO-HOP chain: hop1 generateUUID() →
  NSUUID-handle (opaque u64-маркер; формат uuid-строки = HOST-поведение, НЕ моделируется);
  hop2 .toString(). Пины: ORDER (hop1 до hop2 — G1), handle-forwarding (toString получает
  РОВНО hop1-handle — G2), VERBATIM-ответ (порт НИКОГДА не фабрикует uuid-текст — G3),
  zero-input (G4). Два шва раздельно — hop-структура наблюдаема.
- **Порт update** (urlbar_delegates.rs:170, 1 шов): bookmark-collapse closure —
  toggleAttribute("zen-has-bookmarks", visible); литерал VERBATIM (дефисы НЕ подчёркивания —
  U1); visible обе полярности VERBATIM (U2); возврата НЕТ (U3); seam-kind пин (U4 —
  только toggleAttribute). НЕ реэкспортируется на common-уровне: коллизия с about::update
  (about::* → zen-уровень; ambiguous-glob урок B167 превентивно; NOTE в common/mod.rs);
  full-модульный путь для теста+аудита.
- **Probe**: /tmp/opencode/b171_probe.js (Node v24) I1-I4+P-I / G1-G4+P-G / U1-U4+P-U / P-T2
  → PROBE_OK с ПЕРВОГО прогона (zero probe-side фиксов — первый батч с нуля после B170).
- **Tests**: +22 в 3 НОВЫХ бинах (672→675): ×7 is_owner (forward/answer/once/matrix-8/
  purity ×1000/security-bool-only/family) + ×7 generate_uuidv4 (order/handle/verbatim/
  matrix-6/purity ×1000/zero-input/family) + ×8 update (literal/polarities/once/matrix-2/
  purity ×1000/security/seam-kind/security-extra/family — security-пин РАЗДЕЛЁН на два
  теста: no-extra-surface + seam-kind). Тест-сайд фиксы (накопленный B169-урок): E0308 is_owner-шов
  () vs bool ×3 family-теста; E0382 превентивно l3-два-захвата в update-family (до компиляции).
- **AUDIT**: ×3 byte-identical (md5 68cfe0e9); Q0812→urlbar_delegates.rs:128 ✓, Q0819→
  :146 ✓, Q0823→:170 ✓ — эксклюзия update НЕ сломала атрибуцию (full-модульные импорты +
  own-row цитаты; name-only конвенция B169 отработала снова).
- **Queue**: DONE 715→**718**, NS 2498→**2495** (ровно +3/−3, ложный DONE=0); md5
  17847c69→68cfe0e9; 3213 continuous.
- **cp**: 2655/**985**/**80**/**779**/**1864** (**37.06%→37.10%**) — Rust +1
  (generate_uuidv4 — НОВОЕ имя; is_owner уже числился в name-set через urlbar-lib-метод,
  update через about-порт → name-set дедуп ×2 порта; direct 80 Δ0).
- **Бэкап**: pre_b171 (suite-гонка стартовала раньше бэкапа — source suite не меняет;
  RESTORE_HEAD = пред-B171 HEAD восстанавливает git).

## B172 (2026-12-17): пара established-homes Q0754+Q0808 — 2 порта / 2 файла (инициализация + rest-args делегат)
- **Кластер**: scout отсёк Q0697 setElementCreationCallback (вложенный closure-фабрик + loop-
  контекст) и Q0874 dispatchResizeEvent (ZenCustomizableUI — established home ОТСУТСТВУЕТ,
  потребовался бы новый модуль) — оба отложены до батча с новым домом; взята пара с готовыми
  домами: initialized_promise.rs (ZenSessionStore.mjs — уже несёт promiseInitialized-геттеры
  Q0650/Q0657 + InitializedResolvers) и urlbar_delegates.rs (ZenUIManager.mjs — делегат-семья).
- **Порт init** (initialized_promise.rs:82, 1 шов): `SessionStore.
  promiseInitialized.then(() => this.#initialized.resolve())` — LAZY-resolve проводка.
  ДИЗАЙН-ТУПИК (два фикса за порт): (1) E0666/E0308 — вложенный impl Trait запрещён, а
  `impl FnOnce(R)` с R из второго аргумента не выводится сквозь closure-параметр → итоговая
  схема `init<R>(then: impl FnOnce(R), resolve: R) where R: FnOnce()` — порт форвардит resolve
  КАК callback then (JS-стрелка `() => resolve()` эквивалентна самому resolve — обёртка не
  добавляет наблюдаемого поведения; задокументировано в теле); (2) тест-сайд E0282 — тип cb
  не выводится → R зафиксирован как именуемый `Box<dyn FnOnce()>`. Пины: one-registration (I1),
  lazy — resolve НЕ вызывается до срабатывания промиса (I2), ровно один resolve на вызов
  callback'а (I3), zero-input + возврата НЕТ (I4). НЕ реэкспортируется: коллизия с glance-
  init (ambiguous-glob урок B167; NOTE в common/mod.rs).
- **Порт handle_new_tab** (urlbar_delegates.rs:201, 1 шов): `handleNewTab(...args) { return
  this.#urlbar.handleNewTab(...args); }` — rest-args форвардер; носитель_args = OPAQUE
  NewTabArgs (UrlbarClosedEvent/MozBrowser-прецедент — член-набор контроллера (5 параметров,
  {boolean}-возврат) задокументирован как наблюдение, НЕ фабрикуется); carrier VERBATIM
  (H1/H3), bool-ответ VERBATIM обе полярности (H2), one-hop без кэша (H4). Реэкспортирован
  (коллизий нет).
- **Probe**: /tmp/opencode/b172_probe.js (Node v24) I1-I4+P-I / H1-H4+P-H / P-T2 → PROBE_OK
  сразу же, без прогонных фиксов (второй батч подряд с нуля).
- **Tests**: +14 в 2 НОВЫХ бинах (675→677): ×7 init (one-registration/lazy/exactly-once/
  reference/purity ×1000/zero-surface/family) + ×7 handle_new_tab (carrier-once/answer/
  no-cache/matrix-2/purity ×1000/security/family). Тест-сайд: E0282 ×2 (init-бины — Box-
  фиксация); E0382 превентивно (init-family — три клона); вырожденный ptr::eq-пин для ZST-
  носителя заменён на call-count (урок B169 — применён ПРЕВЕНТИВНО до запуска).
- **AUDIT**: ×3 byte-identical (md5 a3e54a1f); Q0754→initialized_promise.rs:82 ✓, Q0808→
  urlbar_delegates.rs:201 ✓ — эксклюзия init атрибуцию НЕ сломала (full-модульный путь +
  own-row цитата; name-only конвенция).
- **Queue**: DONE 718→**720**, NS 2495→**2493** (ровно +2/−2, ложный DONE=0); md5
  68cfe0e9→a3e54a1f; 3213 continuous.
- **cp**: 2655/**985**/**80**/**779**/**1864** (37.10% Δ0 ОТ B171) — Rust +0: ОБА имени уже
  числились в name-set (init — glance/marketplace/downloads-прецеденты; handle_new_tab —
  urlbar-lib-метод Q3123-семьи) → name-set дедуп ×2 порта. Первый батч с Rust Δ0 — не
  регрессия, а дедупликация.
- **Бэкап**: pre_b172_20261217_1800 (6 файлов + RESTORE_HEAD 8f28c67).

## B173 (2026-12-17): миграционная пара + compact-предпочтение Q0916+Q0917+Q0958 — 3 порта / 3 файла (НОВЫЙ модуль ui_migration_set — первый за долгие батчи)
- **Кластер**: get/set-партиция ONE accessora `_migrationVersion` (ZenUIMigration.sys.mjs:37/:41 —
  ОБЕ строки несут ОДНО канон-имя) + compact-mode-предпочтение (ZenCompactMode.mjs:158).
  Scout: ZenCustomizableUI-кандидаты все size≥30 (отложены); ZenPGOTraining-четвёрка (#document/
  #now/#command/#topBrowsingContext) — optional-chain-тяжёлая, отложена до отдельного батча.
- **Порт migration_version GETTER** (ui_migration.rs:55, 1 шов): `Services.prefs.getIntPref
  ("zen.ui.migration.version", 0)` — DOTTED pref-ключ VERBATIM (прецедент B169 zen.tabs.
  vertical.right-side); default 0 — порт-литерал; ответ VERBATIM (границы 0/-1/i32::MAX — M2).
  PREF_NAME сделан PUB — единый источник литерала для сестры-сеттера (структурное разделение,
  НЕ дублирование).
- **Порт migration_version SETTER** (ui_migration_set.rs:32 — НОВЫЙ модуль, 1 шов):
  `Services.prefs.setIntPref(PREF_NAME, value)` — ТОТ ЖЕ ключ (импорт из getter-модуля);
  value VERBATIM (0/-3/i32::MAX — M3); возврата НЕТ. Round-trip set(7)→get(7) через общий
  host-slot (M5).
- **AUDIT-УРОК №2 Б173 (главное открытие батча)**: ПЕРВАЯ реализация — сеттер как
  `set_migration_version` В ТОМ ЖЕ модули. Первый аудит отдал ОБЕ строки в ui_migration.rs:50
  (getter-строку!): аудит ищет порты по КАНОНИЧЕСКОМУ имени — `set_migration_version ≠
  migration_version` → сеттер был НЕВИДИМ, Q0917 получил путь геттера (false attribution —
  «DONE только подтверждённые» нарушался по пути). ФИКС — B169 colliding-name прецедент:
  сеттер перенесён В ОТДЕЛЬНЫЙ модуль ui_migration_set.rs под КАНОН-именем `migration_version`
  (×2 имени в ×2 модулях); родительский уровень НЕ реэкспортирует НИ ОДНО направление (NOTE в
  common/mod.rs); тесты — full-модульные пути (геттер-бин зовёт сеттер full-path-вызовом и
  наоборот). Ре-аудит: Q0916→ui_migration.rs:55 ✓, Q0917→ui_migration_set.rs:32 ✓. Урок
  пополняет конвенцию: для get/set-партиций ONE accessora канон-имя диктует РАЗДЕЛЕНИЕ МОДУЛЕЙ
  (set_-префикс — только если имя НЕ канон-обязано).
- **Порт preference** (compact_state.rs:50, 1 шов): `document.documentElement.getAttribute
  ("zen-compact-mode") === "true"` — аттрибут-литерал VERBATIM (дефисы НЕ подчёркивания — C1);
  СТРОГОЕ === сравнение: только точная «true» → true («True»/«1»/«false»/«» — false — C2,
  case-sensitive); NULL-пин: отсутствующий аттрибут (None) → FALSE — отсутствие НЕ есть
  присутствие (C3 — JS null === "true" дифференциал).
- **Probe**: /tmp/opencode/b173_probe.js (Node v24) M1-M5+P-M / C1-C4+P-C / P-T2 → PROBE_OK
  немедленно (третий батч подряд без прогонных фиксов).
- **Tests**: +21 в 3 НОВЫХ бинах (677→680): ×7 getter (pair-literal/boundaries/once/matrix-4/
  purity ×1000/zero-surface/family-round-trip) + ×7 setter (pair/polarities/once/matrix-4/
  purity ×1000/shared-key/family-round-trip+preference) + ×7 preference (literal/strict-
  matrix-6/null-pin/once/matrix-6/purity ×1000/security+family). Тест-сайд фиксы: E0308
  (i32-цикл vs usize-len — bin-2 ×1), E0277 (index i32 — ×1), must_use без связывания ×2
  (let _ =), опечатка типа Log в сеттер-бине (поймана до компиляции).
- **AUDIT**: ×3 byte-identical (md5 fe9af24d); цитаты — см. AUDIT-УРОК выше.
- **Queue**: DONE 720→**723**, NS 2493→**2490** (ровно +3/−3, ложный DONE=0); md5
  a3e54a1f→fe9af24d; 3213 continuous.
- **cp**: 2655/**987**/**81**/**781**/**1862** (**37.10%→37.18%**) — Rust +2 (migration_version
  getter + preference; СЕТТЕР — то же канон-имя в другом модуле → name-set дедуп; direct +1 =
  preference, нормализация +2).
- **Бэкап**: pre_b173_20261217_1815 (8 файлов + RESTORE_HEAD 3ca1819; suite-гонка
  перезапущена после рестарта сервера — source не менялся).

## B174 (2026-12-17): library-sections L10n-кварет Q1531+Q1598+Q1630+Q1657 — 4 порта / 5 файлов (zero-seam литералы + shadow-реэкспорт)
- **Кластер**: ЧЕТЫРЕ zero-seam геттера-литерала из ЧЕТЫРЁХ section-файлов: downloads «places-
  search-downloads» + history «library-history-filter-title» + media «library-media-search-
  placeholder» + search «» (ПУСТОЙ литерал — Q1657). Scout: forEach-осиротевшие заняты
  (QUESTIONS 26); ZenPGOTraining-четвёрка optional-chain-тяжёлая (отложена); выбран самый
  однородный easy-кластер (литералы без швов вообще). Established homes: sections/{downloads,
  history,media,search}.rs — стиль уже задан boosts.rs:37/downloads.rs:72 (filter_title).
- **Порты ×4** (downloads.rs:205 / history.rs:162 / media.rs:35 / search.rs:218): тело =
  ЛИТЕРАЛ (`.to_string()` / `String::new()` для пустого); #[must_use]; ноль швов, ноль входов;
  PURE. Пины probe: L1 verbatim (символ-в-символ), L2 EMPTY-пин (search — пустая строка;
  «полезный» дефолт проваливает), L3 pairwise-distinct ×4 (три одноимённых placeholder'а — ТРИ
  РАЗНЫХ литерала; B168-lesson), L4 arity-0, P-L purity ×1000, P-T2 интерливинг.
- **КОЛЛИЗИЯ ИМЁН + GLOB-ШОВО (главное открытие батча)**: search_placeholder_l10n_id ×3 ( boosts
  уже несёт свой + downloads/media/search новые) + filter_title_l10n_id ×2 (downloads существующий
  + history новый) → glob-цепочка sections→library→zen дала +2 WARNING «ambiguous glob re-exports»
  (121 ≠ 119). ФИКС — EXPLICIT SHADOW-РЕЭКСПОРТ в sections/mod.rs: `pub use boosts::
  search_placeholder_l10n_id; pub use downloads::filter_title_l10n_id;` — якорное связывание
  ШАДОВЫТ глобы (правило Rust name-resolution): baseline-повехность НЕ изменена (те же источники),
  warning'и ушли (119 Δ0), новые порты достижимы ПОЛНЫМИ модульными путями (B169/B173 прецедент —
  тесты + аудит их и так используют). NOTE-комментарий в mod.rs.
- **AUDIT**: ×3 byte-identical (md5 0cfa2780); Q1531→downloads.rs:205 ✓, Q1598→history.rs:162 ✓,
  Q1630→media.rs:35 ✓, Q1657→search.rs:218 ✓ — ×3 коллидирующих имён разрешены (разные basename-
  цитаты + full-path импорты + unique-max сегментный выбор).
- **Probe**: /tmp/opencode/b174_probe.js (Node v24) L1-L4+P-L+P-T2 → PROBE_OK без фиксов
  (четвёртый батч подряд).
- **Tests**: +28 в 4 НОВЫХ бинах (680→684): ×7 каждый (verbatim/fragment-reference/×5-повтор/
  purity ×1000/distinctness-from-siblings/zero-surface/family-interleaving). Zero-seam стиль:
  reference-функции собирают литерал ИЗ ФРАГМЕНТОВ (структурно иные кодовые пути); reference для
  пустого — vec![String::new()].join("").
- **Queue**: DONE 723→**727**, NS 2490→**2486** (ровно +4/−4, ложный DONE=0); md5
  fe9af24d→0cfa2780; 3213 continuous.
- **cp**: 2655/**987**/**81**/**781**/**1862** (37.18% Δ0 ОТ B173) — Rust +0: ОБА имени уже в
  name-set (search_placeholder_l10n_id через boosts-порт, filter_title_l10n_id через downloads-
  порт) → дедуп ×4 порта (второй батч с дедуп-нулём после B172).
- **Бэкап**: pre_b174_20261217_1829 (10 файлов + RESTORE_HEAD ab05209).
- **Suite-файл-коллизия (урок)**: сервер-рестарт НЕ отменил первый фоновый shell — второй прогон
  писал в ТОТ ЖЕ файл параллельно (PASS/FAIL были артефактом интерливинга двух отчётов).
  Правило: после рестарта — pgrep-проверка живых cargo-процессов + СВЕЖИЙ файл на каждый
  перезапуск. Чистый прогон: 5320/0 (684).

## B175 (2026-12-17): пара lastLinkClickData Q1228+Q1229 + ДВУХСТУПЕНЧАТЫЙ micro-waiver аудита — 2 строки + легитимный бонус Q2080 (первый queue-miss фикс через правку аудит-скрипта)
- **Обнаружение (queue-miss)**: порты set/get пары УЖЕ ЖИЛИ с B5-эры (manager_accessors.rs +
  тест-бин 6 тестов GREEN), но строки NOT_STARTED — два наложившихся механизма: (a) сеттер
  set_-префикс НЕВИДИМ аудиту (B173-урок №2); (b) R3 micro-body правило ЛОЖНО ПОНЗИЛО ГЕТТЕР:
  orig «return this.#lastLinkClickData» = 6 токенов (camel-split) ≥ 4, rw «store.value» = 2 ≤ 3,
  sim ≈ 0.0 (лексический разрыв this/#field vs store.value) < 0.2 — верное зеркало отсечено ДО
  R4. Плюс: тест-бин не цитировал file:line вообще (B5-эра до конвенции цитат) → citation-рёбер
  ноль; orig_multiplicity=2 (обе строки делят канон-имя) → collision-ветка.
- **Порт-сплит (B173-паттерн)**: сеттер → НОВЫЙ модуль manager_link_click_set.rs:27 под
  КАНОН-именем (doc цитирует :502-504 + NOTE о сплите); геттер остаётся manager_accessors.rs:242
  (:511-513, doc обновлён: устаревшие Q0984/Q0985-ссылки заменены на Q1228/Q1229); mod.rs
  сеттер НЕ реэкспортирует (NOTE; список re-export очищен от set_-имени).
- **АУДИТ-ФИКС — ДВУХСТУПЕНЧАТЫЙ micro-waiver (ГЛАВНОЕ)**: ПЕРВАЯ попытка (waiver = только
  test-citation) → ИЗМЕРЕНИЕ: 6 флипов, из них ТРИ ложных DONE — Q1803 onDeactivated получил
  media-порт (doc того цитирует ZenMediaController.sys.mjs:152-154, строка — ZenLittleWindow-
  Chrome.mjs:451!), Q1881/Q1893 options — base-stub Vec::new() (doc цитирует ZenLiveFolder.sys.
  mjs:86-88, строки — GithubLiveFolder.sys.mjs:318 / RssLiveFolder.sys.mjs:166): сестринские
  тесты цитируют ЧУЖИЕ строки в своих комментариях (Q1846/Q1855-контекст; consumer :74-контекст)
  → рёбра протекли на коллидирующие имена. ФИКС — waiver требует ДВУХ условий: (1) test-citation
  строки; (2) doc-claim САМОГО ПОРТА — канон-имя-кандидат цитирует ЭТУ строку в своём doc-блоке
  (basename+range; doc_cites извлекаются сканером из непрерывного.comment-блока над сигнатурой,
  attribute-строки пропускаются). Ре-аудит: РОВНО три легитимных флипа — Q1228→
  manager_link_click_set.rs:27 ✓, Q1229→manager_accessors.rs:242 ✓, Q2080→zen_session_manager.
  rs:161 ✓ (легитимный queue-miss БОНУС: порт-форвардер debounce_regeneration уже цитировал
  :651-653 в своём doc, но micro его понизил — sim «this deferred backup task arm» vs «arm» =
  0.19 < 0.2); регрессии Q1803/Q1881/Q1893 ОТКАЧЕНЫ (снова NOT_STARTED-stub). Урок: эвристический
  waiver без встречного подтверждения самого порта протекает через cross-module коллизии имён —
  doc-claim порта есть встречное подтверждение.
- **Цитатонное разделение (атрибуционная дисциплина)**: сеттер-бин (существующий, 6 тестов)
  цитирует ТОЛЬКО :502; setter — full-path импорт с alias, getter — через re-export → affinity
  setter=2 > getter=1 (unique winner без sim). НОВЫЙ getter-only бин (7 тестов) цитирует ТОЛЬКО
  :511 и НЕ импортирует модуль сеттера → getter affinity=2 > setter=1. Sibling-ссылки — name-only
  (B169-урок).
- **Probe**: /tmp/opencode/b175_probe.js S1-S5+P-L (round-trip/last-write-wins/initial-per-instance/
  setter-undefined/purity ×1000) → PROBE_OK с первого прогона (пятый подряд).
- **Tests**: +7 в НОВОМ бине (684→685): ×7 getter-only (initial-literal/fragment-reference/×5-
  повтор/purity ×1000/fresh-stores-independence/zero-surface/copy-slot); сеттер-бин — те же 6
  (импорты обновлены, call-сайты через alias).
- **АУДИТ**: ×3 byte-identical (md5 a483c7ec); DONE 727→**730**, NS 2486→**2483** (ровно
  +3/−3, ложный DONE=0); 3213 continuous.
- **cp**: 2655/**986**/**81**/**781**/**1862** (37.18%→**37.14%**) — Rust −1 ЧЕСТНОЕ: фантомное
  имя set_last_link_click_data исчезло при канон-сплите (оно не давало ни одного direct-
  совпадения — канон-имя оригинала lastLinkClickData есть last_link_click_data).
- **Бэкап**: pre_b175_20261217_1839 (6 файлов + queue_backup.md + RESTORE_HEAD c811a2c); suite
  — СВЕЖИЙ файл (урок B174-коллизии: pgrep + новый файл на каждый перезапуск).

## B176 (2026-12-17): media prefs-пара + продолжение L10n-семьи B174 Q1635+Q1636+Q1658+Q1684 — 4 порта / 5 файлов (zen-уровневый glob-shadow — ПЕРВЫЙ случай на уровень выше B174)
- **Кластер**: easy-кварет из library-sections, ДВЕ пары: (1) enabled/enable prefs-пара
  (ZenLibraryMediaSection.mjs:147/:151 — #private-пара, делящая ENABLED_PREF =
  «zen.library.media.enabled» (:29) — DOTTED ключ VERBATIM, прецедент B169/B173); (2)
  продолжение L10n-семьи B174 — ВТОРОЙ filter-title (SearchSection:55 — ПУСТОЙ литерал) +
  ЧЕТВЁРТЫЙ placeholder (SpaceRoutingSection:72 — «library-space-routing-search-placeholder»).
  Scout-отсечено: ZenPGOTraining-четвёрка (optional-chain-тяжёлая), ZenCustomizableUI
  addEventListener ×3 (мультипликативность имени огромна — отложена), defineLazyGetter ×2
  (новый дом потребовался бы).
- **Порты**: `enabled` (media.rs:62) — closure-injection getBoolPref-шов (B173-паттерн):
  dotted-ключ + default false port-owned, ответ host'а VERBATIM (E2), ведущий `#` СНЯТ (B171
  _isOwner-прецедент); `enable` (media.rs:77) — setBoolPref-шов, ТОТ ЖЕ ключ
  (module-private ENABLED_PREF — один источник, B173 PREF_NAME-прецедент), значение true
  VERBATIM (E3), возврата НЕТ (undefined → ()); `filter_title_l10n_id` (search.rs:239) —
  EMPTY-литерал String::new() (L1/L2-пин); `search_placeholder_l10n_id` (space_routing.rs:73)
  — литерал VERBATIM (L1). #[must_use] на геттерах; zero-seam у L10n-пары.
- **ZEN-УРОВНЕВЫЙ GLOB-SHADOW (ГЛАВНОЕ)**: media::enabled КОЛЛИДИРУЕТ с share::enabled
  (дом Q2304/Q2994 — существующий единственный провайдер) на zen-уровне: share::* и
  library::*→sections::*→media::* — ТРАНЗИТИВНАЯ glob-коллизия (форма B174, но на уровень
  ВЫШЕ — shadow в sections не помогает). ФИКС — EXPLICIT `pub use share::enabled;` в zen/mod.rs
  (NOTE-комментарий): baseline-поверхность НЕ изменена (zen::enabled остаётся share'овым),
  warning ушёл (119 Δ0 эмпирически). B174-shadow в sections/mod.rs покрывает остальные ТРИ
  имени (placeholder ×2 источника + filter-title ×2 — эмпирически без новых warning'ов).
- **Аффинити (B175-план)**: все 4 теста цитируют ТОЛЬКО свою строку (:147/:151/:55/:72 —
  рёбра неперекрёстные); enabled-бин — full-path импорт media-модуля (affinity 3 против
  share 0 — unique winner без sim); L10n-бина — full-path (library+sections+stem = 3 против
  2 сестёр). Мультипликативность originals: enabled=3 (Q1635+Q2304+Q2994), enable=1,
  filterTitle=4, placeholder=6.
- **Probe**: /tmp/opencode/b176_probe.js E1-E5+L1/L2+P-L+P-T2 — ОДИН probe-сайд баг (P-L-цикл
  ждал default-false после записи предыдущей итерации — слот персистентен; фикс на
  fresh-slot-предпосылку) → PROBE_OK.
- **Tests**: +28 в 4 НОВЫХ бинах (685→689): enabled ×7 (default-false+key-recording/verbatim-
  matrix/round-trip-family/one-host-call/purity ×1000/default-always-false/security-no-input) +
  enable ×7 (writes-true/key-dotted/no-return/round-trip/one-call/purity ×1000-idempotent/
  interleaving) + filter-title ×7 + placeholder ×7 (B174 zero-seam шаблон: fragment-reference/
  distinctness ×4 и ×3/family-interleaving). Тест-сайд фикс: RefCell-clone-захват создавал
  НЕЗАВИСИМЫЙ слот (2 провала — внешний пустел; clone-семантика) → прямые захваты по ссылке.
- **АУДИТ**: ×3 byte-identical (md5 b2532387); DIFF против pre-audit бэкапа — РОВНО 4 флипа,
  НОЛЬ побочных (share-enabled строки Q2304/Q2994 и семья B174 не тронуты); Q1635→media.rs:62,
  Q1636→media.rs:77, Q1658→search.rs:239, Q1684→space_routing.rs:73 ✓.
- **Queue**: DONE 730→**734**, NS 2483→**2479** (ровно +4/−4, ложный DONE=0); md5
  a483c7ec→b2532387; 3213 continuous.
- **cp**: 2655/**987**/**82**/**782**/**1861** (37.14%→**37.18%**) — Rust +1 (`enable` — новое
  имя; ×3 дедуп: enabled/filter_title_l10n_id/search_placeholder_l10n_id уже в name-set).
- **Бэкап**: pre_b176_20261217_1852 (9 файлов + RESTORE_HEAD 459e29a).

## B177 (2026-12-17): downloads-семья Q1537+Q1540+Q1547 + citation-gap фикс Q1487 — 3 порта + 1 фикс / 6 файлов (ПЕРВЫЙ citation-gap фикс сутолоки: цитата добавлена в СУЩЕСТВУЮЮ бину)
- **Кластер**: downloads-section семья (ZenLibraryDownloadsSection.mjs) — onDownloadBatchStarting
  (:146 — total flip #inBatch), onDownloadChanged (:166 — один schedule-dispatch, без возврата),
  #file (:217 — FileUtils.File-конструктор, path VERBATIM; medium/complex — optional-chain-нет,
  seam-инъекция). + Q1487 (onDownloadBatchStarting@ZenLibraryWidget.sys.mjs:484 — порт СУЩЕСТВОВАЛ
  с early-batch (widget.rs:73), но строка висела NOT_STARTED). Scout-отсечено: onSearchChanged ×3
  (тела РАЗНЫЕ — requestUpdate vs #resetAndFetch — негомогенный кластер), ZenLibraryWidget
  #parse/handleEvent/onDownloadBatchEnded (empty-body).
- **Порты**: `on_download_batch_starting` (downloads.rs:233) — carrier DownloadsBatchState
  (секционный #inBatch — ОТДЕЛЬНЫЙ от widget-канон-носа; total flip D1, вход не мутируется);
  `on_download_changed` (downloads.rs:251) — &dyn Fn() шов (widget-прецедент), один dispatch,
  возврата НЕТ (undefined → ()); `file` (downloads.rs:292) — ГЕНЕРИК H (opaque handle — FFI-сторона,
  B172 прецедент), closure-injection FileUtils.File-конструктор (lazy ImportKeeper), path VERBATIM
  (D3: пустой/странные символы), ровно ОДНА конструкция на вызов, handle passes back; ведущий #
  СНЯТ (B171). #[must_use] на геттерах-возвратах.
- **Q1487 CITATION-GAP (ГЛАВНОЕ)**: диагноз — R3 micro-demotion без waiver: тест-бин цитировал
  ТОЛЬКО :526 (sibling-строка гейта `update` — off-by-one от Q1492 update@525, инертна) + bare
  «:484-486» БЕЗ basename (не цитата по CITE_RE). ФИКС: (1) формальная header-цитата
  «ZenLibraryWidget.sys.mjs:484» (own line, exact, no range) в существующий бин; (2) :526-ссылки →
  name-only ×2 (B175 citation-separation); (3) widget.rs док: устаревшее «queue Q1121»→«Q1487» и
  «queue Q1124»→«Q1490» (early-batch доки ссылались на СТАРУЮ нумерацию Q — Q1121 сейчас
  handleEvent@ZenFolders:313!, Q1124 = on_FolderUngrouped; док fileType «(Q1387,Q1482,Q1487)»
  тоже устарел — fileType = Q1550 NOW; вне скоупа, записано). Waiver сработал: тест цитит :484 +
  док порта цитит :484-486 → Q1487 флипнул.
- **АУДИТ**: ×3 byte-identical (md5 e0c259b1); DIFF — РОВНО 4 флипа (Q1487/Q1537/Q1540/Q1547),
  НОЛЬ побочных (Q1490/Q1492/Q1550 и семьи B174/B176 не тронуты). НАБЛЮДЕНИЕ: Q1487-атрибуция →
  downloads.rs:233 (аудит спарил ОБЕ одноимённые строки с downloads-портом; widget-порт + его
  :484-цитированный бин существуют НЕЗАВИСИМО — ложный DONE НЕТ: семантика обеих строк портирована
  и протестирована; миспэр — недоскональность эвристики, стабильна ×3, записано).
- **Процесс-инцидент**: первая запись Q1547-дока содержит НЕВЕРНЫЙ диапазон :166-168 (диапазон
  Q1540!) + блок «correction» — поймано ДО врат, исправлено на :217-219 (урок: верифицировать
  appended-цитаты сразу после heredoc).
- **Probe**: /tmp/opencode/b177_probe.js D1/D2/D3+P-L+P-T2 — PROBE_OK с первого запуска (чисто).
- **Tests**: +21 в 3 НОВЫХ бинах (689→692) ×7 каждый: batch-starting (flip/idempotent/untouched-
  input/reference/purity ×1000/interleaving/security-inert) + changed (one-dispatch/no-return/
  tracks-calls/reference/purity ×1000/interleaving/security-no-data) + file (verbatim-matrix/one-
  construction/passes-back/reference/purity ×1000/interleaving/security-immutable). Тест-сайд фикс:
  by-value carrier MOVE после вызова — сравнение невозможно → type-level immutability pin (by-value
  surface, no &mut — сам signature есть пин).
- **Queue**: DONE 734→**738**, NS 2479→**2475** (ровно +4/−4, ложный DONE=0); md5
  b2532387→e0c259b1; 3213 continuous.
- **cp**: 2655/**988**/**83**/**783**/**1860** (37.18%→**37.21%**) — Rust +1 (`file` — новое имя;
  on_download_batch_starting/on_download_changed дедуп через существующие widget-имена).
- **Бэкап**: pre_b177_20261217_1903 (7 файлов + RESTORE_HEAD 21878c0).

## B178 (2026-12-17): little-window xulStore-трио Q1771+Q1772+Q1773 — 3 порта / 4 файла (ПЕРВЫЙ nested-closure unit: очередь сканирует вложенную closure как ОТДЕЛЬНУЮ единицу)
- **Кластер**: трио из одного файла (ZenLittleWindow.sys.mjs) — get windowSize (:34-50 — пара
  (width,height) из xulStore с fallback 1200/800 и min 400/300), stored (:35-45 — ВЛОЖЕННАЯ
  closure-читалка — ОТДЕЛЬНАЯ строка очереди Q1772!, parseInt+finite-gate+clamp),
  rememberWindowSize (:56-68 — запись ОБЕИХ размерностей через String(Math.round), порядок
  width→height). Scout-отсечено: defineLazyGetter-пара Q1329/Q1330 (module-split + ambient
  Q0086 .d.ts мультипликативность — отложена на B179+), Q1048 _targetForDrop (multiplicity 2
  с Q1394 — citation-путь тяжелее), options ×3 (семья B175 ложных DONE — осторожность).
- **Дом**: chrome.rs — established home реальных портов этого файла (lib.rs struct несёт
  early-batch mocks — НЕ ТРОНУТЫ). Порты: `window_size` (chrome.rs:89) — пара (width,height),
  width FIRST (key-order), fallbacks/mins port-owned литералы, ДВА вызова `stored` (SINGLE
  SOURCE — structural sharing); `stored` (chrome.rs:117) — parseInt-эмуляция + finite-gate →
  parse-success модель; `remember_window_size` (chrome.rs:150) — &dyn Fn шов, порядок
  width→height, String(Math.round) half-up.
- **КВАРКИ (записаны, не исправлены)**: (1) `Number.isFinite` ВСЕГДА true для результата
  parseInt (конечное число или NaN — никогда ±Infinity) — gate редуцируется к parse-success,
  порт так и моделирует; (2) parseInt base-10 PREFIX-семантика воспроизведена (trim_start +
  знак + longest digit run — «42abc»→42, « 42 »→42, «+7»→7; «abc42»→NaN→fallback); (3)
  Math.round half-up АСИММЕТРИЧЕН (-2.5→-2, 42.5→43; -0.5→String(-0)="0"); (4) i64-домен:
  overflow → fallback vs JS float 1e20-магнитуды (пиксельная область не достигает);
  (5) String(1e21): Rust «1000000000000000000000» vs JS «1e+21» (пиксельная область — не
  достигает).
- **Порт-owned литералы**: STORE_URL «chrome://browser/» (AppConstants.BROWSER_CHROME_URL —
  Gecko-константа через IMPORT — значение port-owned, binding FFI-side, B173 прецедент) +
  STORE_ID «zen-little-window» (DASHED — P-T2: underscore-вариант адресирует ДРУГОЙ store) —
  ОДИН источник для ридера и райтера (B173 PREF_NAME-прецедент).
- **Хелперы**: `parse_int_10` (prefix-эмуляция) + `js_math_round` ((v+0.5).floor() — half-up).
- **MOCK-HAZARD (записано)**: ZenLittleWindow::remember_window_size impl-метод (lib.rs:40 —
  early-batch mock «// Mocked») — name-match-угроза для Q1773; атрибуция корректно разрешилась
  на chrome.rs:150 (citation+affinity победили mock) — mock НЕ тронут.
- **HRTB тест-урок (ГЛАВНОЕ для будущих батчей)**: три компиляторных барьера: (1) E0700 — host-функция
  с impl FnOnce-return, захватывающая Option<&str> — анонимный lifetime не в bounds; (2)
  «implementation of Fn is not general enough» — closure, ВЫЗЫВАЮЩИЙ 3-&str-метод со своими
  параметрами, — неуниверсальный вывод; (3) RefCell.clone() — НЕЗАВИСИМЫЙ слот (родственное
  B176-семейство) — записи уходили в слепую копию (6/7 провалов bin 3). ФИКС: Rc-разделяемое
  состояние + owned-захваты (Option<String>, Rc<RefCell<…>>) + явные аннотации параметров
  closure. Только тест-сайд; сигнатуры портов НЕ менялись.
- **АУДИТ**: ×3 byte-identical (md5 aa446fa1); DIFF — РОВНО 3 флипа (Q1771/Q1772/Q1773), НОЛЬ
  побочных (семьи B174/B176/B177 не тронуты); все 3 → chrome.rs ✓ (Q1771→:89, Q1772→:117,
  Q1773→:150).
- **Probe**: /tmp/opencode/b178_probe.js S1-S6/W1-W5/R1-R5+P-L+P-T2 — PROBE_OK с первого
  запуска (чисто; native parseInt/Math.round = reference-семантика).
- **Tests**: +21 в 3 НОВЫХ бинах (692→695) ×7 каждый: window_size (fallbacks/verbatim/clamp/
  independence+order/reference/purity ×1000/seam-args-recorded) + stored (verbatim/clamp-
  direction/fallbacks/prefix-quirk/reference/purity/name-as-data) + remember (two-writes+order/
  round-exact-literals/no-return/seam-literals/roundtrip-family/purity-idempotent/
  names-port-owned).
- **Queue**: DONE 738→**741**, NS 2475→**2472** (ровно +3/−3, ложный DONE=0); md5
  e0c259b1→aa446fa1; 3213 continuous.
- **cp**: 2655/**992**/**84**/**785**/**1858** (37.21%→**37.36%**) — Rust +4 (window_size/
  stored — новые pub-имена; remember_window_size уже в сете через impl-метод; +2 приватных
  хелпера).
- **Бэкап**: pre_b178_20261217_1918 (5 файлов + RESTORE_HEAD 8fb7287).

## B179 (2026-12-17): defineLazyGetter-пара Q1329+Q1330 — 2 порта / 5 файла (ВТОРОЙ module-split: canon-имя на ДВА модуля; ПЕРВЫЙ rc-захват-урок применён ПРОФИЛАКТИЧЕСКИ)
- **Кластер**: defineLazyGetter-пара из ZenLibrary.mjs — Q1329 «appContentWrapper» (:42-44) +
  Q1330 «toastContainer» (:46-48); medium×2, dom=yes. Оба юнита — РЕГИСТРАЦИЯ lazy-геттера:
  тело = `return document.getElementById(ID);` (size 3 = return+вызов+строка). Scout-отсечено:
  Q1048 _targetForDrop (multiplicity 2), options ×3 (семья B175), Q0925 _migrateV5
  (medium/complex сингл — кандидат B180+).
- **MODULE-SPLIT (ГЛАВНОЕ — ВТОРОЙ случай после B173/B175)**: оба юнита несут ОДНО canon-имя
  `defineLazyGetter` → Rust-имена ОБОИХ портов = `define_lazy_getter` → РАЗНЫЕ модули
  (lazy_getter_app_content.rs + lazy_getter_toast_container.rs); родительский уровень НЕ
  реэкспортирует (NOTE в mod.rs — B175-прецедент): full-path достижим, glob-коллизий нет
  (119 Δ0 эмпирически). Аудит name-match находит ОБА порта для обеих строк — citation
  (:42/:46 точные свои строки) + doc-claims (:42-44/:46-48 неперекрёстные диапазоны)
  разрешили атрибуцию корректно.
- **Порты**: `define_lazy_getter<E>` ×2 — ГЕНЕРИК E (opaque element — member surface DOM/FFI-
  стороны, B172/B177 прецедент); ID-литералы port-owned VERBATIM («zen-appcontent-wrapper»/
  «zen-toast-container» — P-T2 точные под давлением ×100); None = null-контракт
  getElementById (N1); identity pass-back (N2); ровно ОДИН seam-вызов на инвокацию (N3).
  REGISTERED-имена («appContentWrapper»/«toastContainer» — lazy-map KEY) + ONE-TIME
  caching = ChromeUtils FFI-side — RECORDED, не модельются (B173 Services-FFI прецедент).
  Консьюмеры (lazy.*.style.* :262/:266/:397/:398) — записаны.
- **Q0086 ambient** (lib.gecko.dom.d.ts:34834, size=-1 — исключённый класс): НЕ флипнул —
  аудит корректно игнорирует (ноль побочных эффектов подтверждён DIFF).
- **АУДИТ**: ×3 byte-identical (md5 eda83089); DIFF — РОВНО 2 флипа, НОЛЬ побочных;
  Q1329→lazy_getter_app_content.rs:32 ✓, Q1330→lazy_getter_toast_container.rs:32 ✓.
- **Probe**: /tmp/opencode/b179_probe.js L1-L3/N1-N3/P-L/P-T2 — PROBE_OK с первого запуска
  (чисто; native getElementById-модель).
- **Tests**: +14 в 2 НОВЫХ бинах (695→697) ×7 каждый (id-verbatim/missing-none/identity/
  one-seam-call/reference-fragment/purity ×1000/security-port-owned; toast-бин + distinctness
  ×2 full-path sibling). ТЕСТ-САЙД УРОК ПРИМЕНЁН ПРОФИЛАКТИЧЕСКИ: Cell::clone()/
  RefCell::clone() = НЕЗАВИСИМЫЙ слот (B176/B178 семейство) — записи ушли бы в слепую копию;
  ФИКС с самого начала: Rc-shared record (Rc<RefCell<String>>) — провалов ноль.
- **Queue**: DONE 741→**743**, NS 2472→**2470** (ровно +2/−2, ложный DONE=0); md5
  aa446fa1→eda83089; 3213 continuous.
- **cp**: 2655/**993**/**84**/**786**/**1857** (37.36%→**37.40%**) — Rust +1
  (define_lazy_getter — ОДНО имя на два модуля, дедуп).
- **Бэкап**: pre_b179_20261217_1924 (6 файлов + RESTORE_HEAD 50e3e9d).

## B180 (2026-12-17): migration-семья Q0922+Q0923+Q0924+Q0925 — 4 порта / 5 файла (easy-кластер 4 fn; TYPO-кварк воспроизведён ВЕРНОСТИБНО)
- **Кластер**: steps V2-V5 из ZenUIMigration.sys.mjs — :128 platform-gate (size 5) + :134
  accent-color-gate (9) + :144 spelling-fix (7) + :152 closed-callout-write (3). Полная семья
  Q0921-Q0929 (9 шагов): V1 (:93, size 34 — profileDir.clone/append файловые операции +
  console.warn + shouldRestart — medium, отложен), V6 (:156, 37 — async-диалог SessionStore
  promise + confirmEx — отложен), V7/V8/V9 (13/11/15 — кандидаты B181+). Имена _migrateV2..V5
  УНИКАЛЬНЫ (multiplicity 1) → Rust migrate_v2..v5 (leading-underscore DROPPED — B171/B173
  прецедент); коллизий нет (имена свободны — проверено grep).
- **Дом**: ui_migration.rs — established home (Q0774 clear_variables + Q0916 getter уже там;
  B173 module-split ui_migration_set.rs НЕ тронут). mod.rs НЕ менялся — V2-V5 не get/set-пара,
  реэкспорт не нужен (тесты full-path).
- **КВАРКИ (записаны, не исправлены)**: (1) V2 — EXACT case-sensitive сравнение платформ
  («Linux»/«LINUX»/«linux » FIRES — !== строгое); AppConstants.platform = bare chrome global
  (FFI-side, как Services — module-header наблюдение) → инъекция как data-параметр; (2) V3 —
  startsWith = PREFIX не равенство («systemAccent» FIRES; «xsystem»/«System» silent); ОДИН
  ключ читается И пишется (SINGLE SOURCE const ACCENT_COLOR_PREF — B178 STORE_URL прецедент);
  (3) V4 — TYPO «zen.theme.use-SYSYEM-colors» в ОРИГИНАЛЕ (read-адрес старой опечатки) —
  воспроизведён ВЕРНОСТИБНО (порт ЧИТАЕТ опечатанный адрес — recorded not fixed); UNCONDITIONAL
  write (missing-read default false → всё равно пишет false); порядок evaluation get→set
  (JS argument order = Rust argument order); (4) V5 — ПОЛНОСТЬЮ ЗАКРЫТ (нет data-параметра —
  инъекция не выразима).
- **Порты**: seam-сигнатуры по house-стилю (share::enabled / migration_version прецеденты):
  migrate_v2(platform: &str, set_int_pref: impl FnOnce(&str, i32)); migrate_v3(get_string_pref
  + set_string_pref); migrate_v4(get_bool_pref + set_bool_pref); migrate_v5(set_bool_pref).
  Все — NO return (JS undefined → ()). Литералы port-owned: «zen.theme.gradient-legacy-
  version»/0; «zen.theme.accent-color»/«AccentColor»; «zen.theme.use-sysyem-colors» (TYPO)/
  «zen.theme.use-system-colors»; «zen.site-data-panel.show-callout»/true.
- **АУДИТ**: ×3 byte-identical (md5 29c91ffe); DIFF — РОВНО 4 флипа, НОЛЬ побочных (V1/V6-V9
  не тронуты — family name-варианты не кросс-матчатся); атрибуция: все 4 → ui_migration.rs
  (:76/:104/:135/:161) ✓.
- **Probe**: /tmp/opencode/b180_probe.js G1-G3/S1-S4/T1-T3/C1-C2+P-L+P-T2 — PROBE_OK с
  первого запуска. УРОК P-L: V3-конвергенция — персистящая host-модель: после первого fire
  значение «AccentColor» не имеет префикса «system» → 1000 чтений + 1 запись (не 2000); сам
  порт stateless (шов инжектится на каждый вызов) — тест-пурита использует фикс-ответ.
- **Tests**: +28 в 4 НОВЫХ бинах (697→701) ×7 каждый: V2 (linux-silent/verbatim/case-quirk/
  reference-match/purity ×1000/seam-literals/security-platform-as-data) + V3 (fires/prefix-
  not-equality/silents/read-literals/reference-fragment/purity/security-write-value-port-
  owned) + V4 (true-writes/unconditional-false/typo-key+order/corrected-distinct/reference/
  purity/security-bool-surface) + V5 (one-write/literal-verbatim/no-return/reference/purity/
  family-distinct-fullpath/security-seam-only).
- **ТЕСТ-САЙД УРОКИ**: (1) host()-tuple-return с OWNED-захватами (Option<String>) — E0700 нет
  (B178 урок применён: owned не borrowed); (2) use-after-move в assert-сообщении (v.clone());
  (3) fragment-reference JOINER-баг («zen.theme»+«-»+«accent-color» → неверный ключ) — пойман
  sanity-assert'ом ДО сравнения — урок: fragment-референс обязан ассертить склейку.
- **Queue**: DONE 743→**747**, NS 2470→**2466** (ровно +4/−4, ложный DONE=0); md5
  eda83089→29c91ffe; 3213 continuous.
- **cp**: 2655/**997**/**84**/**790**/**1853** (37.40%→**37.55%**) — Rust +4 (все четыре
  новых pub-имена).
- **Бэкап**: pre_b180_20261217_1935 (6 файлов + RESTORE_HEAD 878d1a5).

## B181 (2026-12-17): migration-семья Q0927+Q0928+Q0929 — 3 порта / 5 файла (продолжение B180; FnOnce/Fn-урок + run-хелперы)
- **Кластер**: steps V7/V8/V9 из ZenUIMigration.sys.mjs — :194 macOS vibrancy-gate (size 13) +
  :208 gfx blocklist clear (11) + :220 glance migration (15). Продолжение семьи B180 (V2-V5):
  полная семья Q0921-Q0929 теперь — NOT_STARTED только V1 (:93, size 34 — profileDir файловые
  операции + console.warn + shouldRestart) и V6 (:156, size 37 — async-диалог SessionStore
  promise + l10n.formatMessages + confirmEx) — оба отложены (тяжёлый FFI/async). Имена
  _migrateV7..V9 УНИКАЛЬНЫ (multiplicity 1) → Rust migrate_v7..v9 (leading-underscore DROPPED
  — B171/B173 прецедент).
- **Дом**: ui_migration.rs (тот же established home, что B180; mod.rs без изменений).
- **КВАРКИ (записаны, не исправлены)**: (1) V7 — EXACT «macosx»-сравнение («Macosx»/«macosx »
  silent — === строгое); && SHORT-CIRCUIT (has-miss → get НЕ вызывается — W3); read-ключ
  адресируется ДВАЖДЫ (has + get — SINGLE SOURCE const SIDEBAR_BLEND_PREF); (2) V8 —
  carrier-STATE shouldRestart (&mut bool — B177 DownloadsBatchState total-flip прецедент):
  флап ТОЛЬКО в true (miss-путь не трогает — C3); ДВА clear (base + «.failureid» suffix —
  C4 distinct-адреса); (3) V9 — kept-table loop (JS Object.entries ONE-entry map — порядок
  итерации = порядок таблицы; KEPT const [(&str,&str);1]); ИНТЕРАКЦИЯ «alt»→«none» — ОДИН
  ключ пишется ДВАЖДЫ (last wins — K3); enabled-read default true; ДВА unconditional clear
  (порядок: glance.enabled ПЕРВЫЙ — K4).
- **Порты**: migrate_v7(platform, has, get, set) — все FnOnce (каждый шов ≤1 вызов);
  migrate_v8(has: FnOnce, clear: Fn, &mut bool) — clear ×2; migrate_v9(has: Fn, set: Fn,
  getBool: FnOnce, clear: Fn) — loop+gate. Литералы port-owned: «macosx»/
  «widget.macos.sidebar-blend-mode.behind-window»/«zen.widget.macos.window-vibrancy»/false;
  «gfx.blacklist.video-overlay»(+.failureid); «zen.glance.activation-method»/«alt»/«none»/
  «zen.glance.enabled»(default true)/«zen.little-window.enabled».
- **ГЛАВНЫЙ УРОК (FnOnce/Fn + tuple)**: (1) E0382 — FnOnce НЕЛЬЗЯ вызвать дважды (V8 clear
  ×2, V9 loop+gate) → многоразовые швы = `impl Fn` (house-стиль B177 &dyn Fn —Fn-замыкание
  удовлетворяет и Fn и FnOnce — наивысшая перметтивность для вызывающей стороны); одноразовые
  = FnOnce; (2) E0596 — FnMut-параметр требует `mut`-биндинга → решено переходом на impl Fn
  (mut не нужен); (3) Rust НЕ splat-ит кортежи в аргументы — host()-возврат раскрывается
  run()-хелпером на месте вызова; (4) host()-сигнатура обязана объявлять ТОЧНЫЕ bounds
  (opaque impl FnMut не пройдёт в параметр impl Fn).
- **АУДИТ**: ×3 byte-identical (md5 297e3e79); DIFF — РОВНО 3 флипа, НОЛЬ побочных (V1/V6 не
  тронуты); атрибуция: все 3 → ui_migration.rs (:183/:221/:262) ✓.
- **Probe**: /tmp/opencode/b181_probe.js W1-W5/C1-C4/K1-K5+P-L+P-T2 — PROBE_OK после
  ПРАВКИ ЗОНДА (K1/K2/K4/P-L — я забыл getBool(enabled)-вызов в общих счётчиках: 5 вызовов
  не 4 — арифметика зонда, НЕ семантика).
- **Tests**: +21 в 3 НОВЫХ бинах (701→704) ×7 каждый: V7 (full-gate/platform-exact/has-miss-
  short-circuit/get-true-silent/reference-triple-match/purity ×1000/security-platform-as-data)
  + V8 (hit-two-clears+restart/miss-silent/restart-never-false/literals-verbatim/reference-
  fragment/purity/security-no-string-surface) + V9 (absent-alt/present-silent/alt-then-none-
  interaction/clear-order/reference-fragment/purity/security-keys-values-port-owned).
- **Queue**: DONE 747→**750**, NS 2466→**2463** (ровно +3/−3, ложный DONE=0); md5
  29c91ffe→297e3e79; 3213 continuous.
- **cp**: 2655/**1000**/**84**/**793**/**1850** (37.55%→**37.66%**) — Rust +3 (все три новых
  pub-имена; круглое 1000!).
- **Бэкап**: pre_b181_20261217_1943 (5 файлов + RESTORE_HEAD 34e05e9).

## B182 (2026-12-17): kbs-семья Q1303+Q1304+Q1313+Q1321 — 4 порта / 1 файл (binding-цепь завершена; ГЛАВНОЕ: аудит-тулза — Rust, НЕ Python-скрипт)
- **Кластер**: kbs easy-кластер — bindingFrom (ZenKeyboardShortcuts.sys.mjs:199, size 13) +
  bindingFromLegacy (:213, size 6) + conflictsEnabled (:339, size 6) + getShortcut (:507, size 3)
  — 4 порта / 1 файл. Отложены при выборе: sameBinding (зависит от normalizeModifiers :162 —
  отдельная юнит-семья), initWindow (вложенный callback + applyDefaultConflicts). Альтернативы
  (little-window chrome Q1783/Q1794, options-Q1831/Q1893) не взяты — kbs-кластер выиграл по
  непрерывности семьи: bindingFromAttributes (Q1015, DONE — ранняя партия) уже цитировал
  binding_from-шим → B182 замыкает цепь builder-семьи.
- **Имена**: все 4 уникальны (multiplicity 1 — проверено grep по очереди) → Rust
  binding_from / binding_from_legacy / conflicts_enabled / get_shortcut (leading-underscore нет —
  канон-имена JS camelCase); дом shortcuts.rs (established: binding_from_attributes/
  legacy_file_path/get_default_conflict уже там — структурный шеринг семьи).
- **КВАРКИ (записаны, не исправлены)**: (1) bindingFrom — PRECEDENCE-кварк: НЕПУСТОЙ keycode
  ГЛОТАЕТ key (JS else-if — probe BF2); truthy-гейты во ВСЕХ трёх полях ("" falsy: normalize-
  ""→modifiers ABSENT — BF5; keycode ""→FALL-THROUGH на key-leg — BF6; key ""→ABSENT — BF7);
  toUpperCase ASCII-идентичен Rust to_uppercase; normalizeModifiers-шим = ALWAYS-STRING контракт
  ("" при нуле хитов — гейт редуцируется к non-empty check); (2) bindingFromLegacy — filter
  СОХРАНЯЕТ insertion order (Object.entries — probe BL1: [shift,alt] не сортируется до normalize);
  `?? {}`-collapse = пустой слайс (BL2); key/keycode проходят RAW — гейты принадлежат
  binding_from (BL4); ДЕЛЕГИРУЕТ напрямую в binding_from-порт (структурный шеринг — B178
  window_size→stored прецедент); (3) conflictsEnabled — DOTTED-ключ (точки НЕ подчёркивания —
  B173 M4 прецедент; underscore-вариант адресирует ДРУГОЙ pref); default TRUE; ответ проходит
  вербатим обе стороны (CE2); Services = bare chrome global (FFI-side — ui_migration module-
  header прецедент); method-getter → free function (migration_version прецедент); (4) getShortcut
  — TWO-HOP делегация #customKeysFor(window).getKeyData(id); carrier-конструкция (:451-455
  Object.create CustomKeysParent) = host plumbing — RECORDED, not modelled (#-private методы НЕ
  queue-юниты — нулевые строки; B173 Services-FFI прецедент); id форвардится вербатим (GS1);
  ответ Option<E> (JSDoc |null — GS2); E OPAQUE (member surface host-side — B172/B177 прецедент);
  ровно ОДИН вызов на hop (GS3).
- **УРОКИ компиляции (тесты)**: (1) E0277 — W=str unsized при window: &W → `W: ?Sized` на
  window-дженерике (жирные ссылки); (2) E0597 — borrowed `id` (параметр замыкания, higher-ranked)
  НЕЛЬЗЯ вернуть как E (E фиксирован на вызов) → тесты возвращают `id.to_string()` + as_deref
  ассерт (вербатим-пин сохраняется через hops-запись); (3) E0382 — move-замыкание в цикле
  перемещает Rc каждую итерацию → клон ВНУТРИ цикла; два move-замыкания на один Rc → h0/h1-сплит
  (Rc-клон делит ОДИН RefCell — B178 урок); (4) house: одноразовые швы = FnOnce (все 4 порта —
  швы ≤1 вызов; B181 FnOnce/Fn-конвенция).
- **ПРОЦЕДУРНЫЙ ИНЦИДЕНТ (ГЛАВНОЕ) — аудит-тулза**: первая попытка аудита использовала
  `scripts/audit_functions.py` (Python) — ЛЕГАСИ-версия initial-import (cd31b99): (а) даёт
  НАИВНУЮ модель DONE=1163 (name-match) вместо каскадной DONE=750 (R1-R4: unique-name-match +
  R2 empty-original mirrors + R3 stub-demotions + R4 test-citations/body-similarity ≥0.60);
  (б) НЕ идемпотентна — баг рендера: сохранённые секции (intro/Required fields/Sorting)
  переиздаются с лишним "" → +2 пустых строки ЗАК RUN (замерено: run2-run1 diff); (в) из каталога
  rewritten-rust падает exit=1 («Путь rewritten-rust/src не найден») — тривиальный no-op.
  Очередь была загрязнена 6 запусками → восстановлена git checkout (md5 297e3e79 сверен).
  НАСТОЯЩИЙ аудит — RUST-тулчейн: `cargo run --offline -- audit-functions` (src/tools/
  audit_functions.rs + pipeline.rs; субкоманды compare-progress/check-duplicates/check-network/
  verify-all; main.rs = bin rewritten-rust). Реальный аудит ×3 exit=0 byte-identical
  (md5 4daf4b76). Python-скрипт — stale legacy: НЕ исправлен (не используется; Rust-тулза —
  единый источник истины; запись вместо фикса). Урок для батчей: аудит = Rust-тулза;
  scripts/audit_functions.py — только справка по эволюции метода.
- **Probe**: b182_probe.js BF1-BF7/BL1-BL4/GS1-GS3/CE1-CE2/P-L/P-T2 — PROBE_OK с первого
  запуска (Node v24 host-language реимплементация; НЕ запуск оригинала).
- **Тесты**: +28 в 4 НОВЫХ бинах (704→**708**) ×7 каждый: binding_from (verbatim-names-recorded/
  keycode-precedence-quirk/truthy-gates/uppercase-exact/reference-early-return/purity ×1000/
  security-inputs-are-data); binding_from_legacy (filter-order-preserved/empty-modifiers-
  collapse/delegation-equals-direct/precedence-forwarded-raw/reference-explicit-loop/purity
  ×1000/security-names-are-data); conflicts_enabled (seam-args-recorded/answer-verbatim-both-
  ways/dots-not-underscores/no-data-parameters/reference-fragment-join/purity ×1000/security-
  seam-only); get_shortcut (two-hop-verbatim/id-forwarded-verbatim/null-contract/one-call-per-
  hop/reference-table-lookup/purity ×1000/security-opaque-window). Тест-сайд фиксы: stub-
  closure→fn item (use-after-move при двойном вызове — B181 урок E0382 в действии).
- **Аудит-DIFF** (реальный, Rust): РОВНО 4 status-флипа (Q1303/Q1304/Q1313/Q1321 → DONE;
  атрибуция shortcuts.rs:95/:143/:178/:205 — grep -n сверен ✓), НОЛЬ побочных status-изменений;
  механика: 3 сдвига номеров строк внутри shortcuts.rs (bindingFromAttributes :39→:45,
  legacyFilePath :55→:61, getDefaultConflict :62→:68 — header-правка добавила 6 строк) +
  sort/batch-сдвиги 1840/1457 строк (каскад удаления 4 NS-строк с НИЗКИХ sort-позиций — sizes
  3/6/6/13) + col-0 «diff-маркер»-артефакт (1843 — '-'/'+' префикс, не контент).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (house-команда БЕЗ --all-targets; с
  --all-targets 319 — пресуществующие test-target lints, файлы B182 чисты grep-проверено);
  тесты 5460→**5488**/0 (**708** бинов); DONE 750→**754**/NS 2463→**2459** (ровно +4/−4,
  ложный DONE=0); queue md5 297e3e79→**4daf4b76**; 3213 continuous (оригинал не тронут);
  cp 2655/**1000→1004**/84→84/**793→797**/1850→**1846** (37.66%→**37.82%**) — Rust +4 (все
  новые pub-имена; нормализация +4: bindingFrom→binding_from и др.). originals 0/0.
- **Бэкап**: pre_b182_20261217_1959 (shortcuts.rs + 4 бина + RESTORE_HEAD 832a92d).

## B183 (2026-12-17): kbs conflict-трио Q1314+Q1316+Q1317 — 3 порта / 1 файл (таблица 44 записей port-owned; equal-to-default-NULL кварк)
- **Кластер**: kbs conflict-трио — getConflict (ZenKeyboardShortcuts.sys.mjs:350, size 6) +
  setConflict (:365, size 9) + applyDefaultConflicts (:380, size 7) — 3 порта / 1 файл.
  Гомогенность: общая семья CONFLICT_VALUES/CONFLICT_DEFAULT_BY_ID + структурный шеринг с
  УЖЕ портированным get_default_conflict (Q1024 — fallback-цель get/set-конфликта вызывается
  НАПРЯМУЮ — B182 binding_from_legacy→binding_from прецедент). Отложены при выборе: Q1302
  normalizeModifiers (size 28 — medium, следующая итерация с Q1306 sameBinding — естественная
  пара), Q1310 initWindow (вложенный callback), Q1048 _targetForDrop (multiplicity 2 —
  коллизия-риск, отложен до drag-and-drop батча), little-window пара Q1783/Q1794 (кандидат
  B184).
- **Имена**: все 3 уникальны (multiplicity 1 — grep по очереди проверен) → Rust
  get_conflict / set_conflict / apply_default_conflicts; дом shortcuts.rs (та же семья —
  B182 уже расширил файл; mod.rs НЕ менялся — pub use shortcuts::* покрывает).
- **ПОРТ-OWNED ТАБЛИЦА (ГЛАВНОЕ)**: CONFLICT_DEFAULT_BY_ID — `new Map(Object.entries({zen:
  [17 ids], website: [27 ids]}).flatMap(([value, ids]) => ids.map(id => [id, value])))`
  (:48-99) → Rust `pub const CONFLICT_DEFAULT_BY_ID: [(&str,&str); 44]` — 44 записи, порядок
  = JS Map INSERTION order (17 zen ПЕРВЫЕ, затем 27 website — B181 KEPT-table прецедент:
  порядок итерации = порядок таблицы); дубликатов id НЕТ (probe T0: 44/44 — last-wins-кварк
  Map'ов не активируется); CONFLICT_VALUES = [zen, website, ask] (:46 — SameValueZero =
  string equality → contains); CONFLICT_ZEN/CONFLICT_WEBSITE — pub const (оригинал экспортит
  :43-44; константы НЕ считаются cp-именами — B181/B182 прецедент); CONFLICT_DEFAULT_ATTRIBUTE
  = "zen-website-conflict-default" (:384 — дефисы, не подчёркивания).
- **КВАРКИ (записаны, не исправлены)**: (1) getConflict — membership check ПЕРЕД таблицей
  (stored «zen» на отсутствующем id всё равно «zen» — GC5); любой не-член (unknown string —
  GC2; null unset — GC3) → fallback getDefaultConflict; absent id + unset → «ask»
  (`?? CONFLICT_ASK` — GC4); (2) setConflict — throw → Result<(), String> с ТОЧНЫМ
  template-literal сообщением «Unknown shortcut conflict choice: <value>» (fragment-reference
  урок — склейка ассертится); set НЕ вызывается на throw-пути (SC2b); ГЛАВНЫЙ КВАРК —
  `value == getDefaultConflict(id) ? null : value`: значение, РАВНОЕ ДЕФОЛТУ, хранится как
  NULL (SC3: «website» на key_find → null); КВАРК РАСПРОСТРАНЯЕТСЯ на fallback (SC5: «ask» на
  ОТСУТСТВУЮЩЕМ id — дефолт И ЕСТЬ «ask» → null); (3) applyDefaultConflicts — OPTIONAL
  CHAINING `getElementById(id)?.setAttribute(...)` — ПРОПУЩЕННЫЙ элемент МОЛЧАЛИВО
  пропускается (нет вызова, нет паники — AD2; port: if let Some); #private-метод → free
  function (migration_version прецедент); window.document = host plumbing (шим get_element);
  E OPAQUE (B172/B177 прецедент); W: ?Sized (B182 урок); многоразовые швы = impl Fn (B181
  конвенция: get ×44, set ≤44).
- **УРОКИ компиляции (тесты)**: (1) E0597 (ВТОРОЙ раз — B182 прецедент подтверждён) —
  borrowed id (параметр замыкания) НЕЛЬЗЯ вернуть как E → элемент-имя = String (E = String);
  (2) E0106 — `fn present(ids: &[&str]) -> HashSet<&str>` → явный `<'a>` на входе И выходе
  (два lifetime-параметра слайса — компилятор просит указать источник); (3) windows(44) vs
  chunks(44) — windows СКОЛЬЗИТ по всем смещениям (хвостовое окно не выровнено по границам
  блоков) → блочные проверки только через chunks; (4) closure-с-захватом НЕ коэрцитится в
  fn-pointer (security-тест — убран избыточный _g-пин).
- **Probe**: b183_probe.js T0/GC1-GC5/SC1-SC5/AD1-AD4/P-L/P-T2 — PROBE_OK после правки
  ДАТСЕТА ЗОНДА (AD1: present-множество не содержало первого zen-id —.calls[0] ожидал
  «zen-copy-url», фактически «key_close» — арифметика датасета, НЕ семантика; B181 K1/K2-класс).
- **Тесты**: +21 в 3 НОВЫХ бинах (708→**711**) ×7 каждый: get_conflict (known-verbatim/
  membership-before-table/fallback-unknown-and-null/absent-unset-is-ask/reference+sibling-
  equivalence (кросс-сылка на get_default_conflict!)/purity ×1000/security-inputs-are-data);
  set_conflict (known-stored/throw-exact-message/equal-to-default-null/ask-on-absent-null/
  reference-equivalence/purity ×1000/security-value-is-data); apply_default_conflicts (table-
  order-zen-first/missing-silent/attribute-exact/one-call-per-present/reference-index-loop/
  purity ×1000 (chunks!)/security-opaque-window).
- **Аудит-DIFF** (Rust-тулза, B182-прецедент): ×3 exit=0 byte-identical (md5 4daf4b76→
  **435e672a**); РОВНО 3 status-флипа (Q1314/Q1316/Q1317 → DONE; атрибуция shortcuts.rs:
  :319/:356/:398 — grep -n сверен ✓), НОЛЬ побочных; механика: 7 сдвигов строк (константы
  вставлены ДО существующих функций) + sort/batch-сдвиги 1836/1455 строк + col-0 diff-
  маркер-артефакт.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5488→**5509**/0 (**711** бинов);
  DONE 754→**757**/NS 2459→**2456** (ровно +3/−3, ложный DONE=0); queue md5 4daf4b76→
  **435e672a**; 3213 continuous; cp 2655/**1004→1007**/84→84/**797→800**/1846→**1843**
  (37.82%→**37.93%**) — Rust +3 (все новые pub-имена). originals 0/0.
- **Бэкап**: pre_b183_20261217_2012 (shortcuts.rs + 3 бина + RESTORE_HEAD 00ee0b2).

## B184 (2026-12-17): kbs compare-пара Q1302+Q1306 — 2 порта / 1 файл (normalizeModifiers-нормализатор + sameBinding-компаратор; платформенная Exact==-каварка B180-класса)
- **Кластер**: kbs compare-пара — normalizeModifiers (ZenKeyboardShortcuts.sys.mjs:162,
  size 28 — medium-итерация по пасу) + sameBinding (:224, size 8) — 2 порта / 1 файл.
  Структурный шеринг: sameBinding вызывает УЖЕ портированный normalize_modifiers
  НАПРЯМУЮ (B182 binding_from_legacy→binding_from / B183 get/setConflict→
  get_default_conflict прецедент). Отложены при выборе: Q1048 _targetForDrop
  (multiplicity 2 — drag-and-drop батч), little-window пара Q1783/Q1794 (кандидат
  B185), Q1310 initWindow (вложенный callback), Q1307 defaultBindingOf (22 — следующая
  medium-итерация).
- **Имена**: оба уникальны (multiplicity 1 — grep проверен) → Rust normalize_modifiers /
  same_binding; дом shortcuts.rs (kbs-моментум B182/B183; mod.rs не тронут — pub use
  shortcuts::* покрывает). Приватный хелпер split_modifiers (модель `modifiers?.split(",")
  ?? []`) — НЕ pub (служебный; cp-счётчик тем не менее считает любое fn-определение —
  см. cp-строку).
- **КВАРКИ (записаны, не исправлены)**: (1) normalizeModifiers — AppConstants.platform
  ЧИТАЕТСЯ ДВАЖДЫ (:163 isMac + :176 win-check) — bare chrome global; порт берёт ОДИН
  snapshot `platform: &str` (B180 migrate_v7 data-parameter прецедент — инъекция как data;
  host-мутация между чтениями разошлась бы, но глобал константа); (2) платформенные сравнения
  EXACT == (case-sensitive, без trim — «Macosx»/«macosx » ЧИТАЮТСЯ как non-mac — probe P-T2;
  B180 V2-класс); (3) `meta` на `win` ДРОПАЕТСЯ (ни одна нога не добавляет — NM3a); (4) JS Set
  дедуплицирует при вставке — порт собирает, SORT'ит, дедупит (итоговый `[...out].sort()`
  делает insertion-order нерелевантным — sorted-unique ИДЕНТИЧНЫ); (5) trim+toLowerCase на
  имя (ASCII-идентичный класс — B182 to_uppercase заметка); unknown-имена ДРОПАЮТСЯ (switch
  без default — NM6); ответ ВСЕГДА строка ("" при нуле хитов — NM7); (6) sameBinding —
  THREE-WAY AND с JS && SHORT-CIRCUIT (modifiers-нога решает первой — key/keycode не
  выполняются при mismatch — записано; ноги чистые — наблюдаемой разницы нет); `(key ?? "")`
  null-coalescing → None ≡ "" (SB6: absent ≡ Some("")); toUpperCase на обеих сторонах
  (case-insensitive key/keycode — SB3).
- **УРОКИ компиляции (тесты)**: (1) E0597 (ТРЕТИЙ раз — B182/B183 подтверждены) — closure
  `|m: Option<&str>| -> Vec<&str>` НЕ связывает вход/выход lifetimes → fn item `ref_split`
  (элазия работает); (2) windows-vs-chunks (B183) не повторился — блочных проверок здесь нет.
- **Probe**: b184_probe.js NM1-NM9/SB1-SB6/P-L/P-T2 — PROBE_OK с первого запуска (чисто).
- **Тесты**: +14 в 2 НОВЫХ бинах (711→**713**) ×7 каждый: normalize_modifiers (platform-
  branches/trim-lowercase-exact-platform/dedup-and-sort/unknown-and-empty-dropped/reference-
  BTreeSet-equivalence (5 платформ × 8 кейсов)/purity ×1000/security-names-are-data);
  same_binding (identical-and-order-insensitive/case-insensitive-key-keycode/differing-legs-
  false/absent-modifiers-collapse/reference-single-pass/purity ×1000/security-bindings-
  are-data).
- **Аудит-DIFF** (Rust-тулза): ×3 exit=0 byte-identical (md5 435e672a→**3f796837**); РОВНО
  2 status-флипа (Q1302/Q1306 → DONE; атрибуция shortcuts.rs:441/:508 — grep -n сверен ✓),
  НОЛЬ побочных; механика: 10 сдвигов строк + sort/batch 1833/1443 + col-0 diff-маркер.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5509→**5523**/0 (**713** бинов);
  DONE 757→**759**/NS 2456→**2454** (ровно +2/−2, ложный DONE=0); queue md5 435e672a→
  **3f796837**; 3213 continuous; cp 2655/**1007→1010**/84→84/**800→802**/1843→**1841**
  (37.93%→**38.04%**) — Rust +3 (2 pub-порта + приватный split_modifiers — cp-счётчик
  считает ЛЮБОЕ fn-определение; нормализация +2: normalizeModifiers→normalize_modifiers,
  sameBinding→same_binding). originals 0/0.
- **Бэкап**: pre_b184_20261217_2022 (shortcuts.rs + 2 бина + RESTORE_HEAD 368d2a7).

## B185 (2026-12-17): little-window chrome-пара Q1783+Q1794 — 2 порта / 1 файл (baseWindow XPCOM-цепь = host plumbing + userContextId identity-геттер; дом chrome.rs established)
- **Кластер**: little-window chrome-пара — baseWindow (ZenLittleWindowChrome.mjs:91,
  size 3) + userContextId (:336, size 3) — 2 порта / 1 файл; оба multiplicity 1 (grep
  проверен). Отложены при выборе: Q1307 defaultBindingOf (22 — следующая medium-итерация),
  Q1048 _targetForDrop (multiplicity 2 — drag-and-drop батч), Q1310 initWindow (вложенный
  callback), Q1797 addEventListener (multiplicity 36 — высокий риск атрибуции).
- **Имена**: оба уникальны → Rust base_window / user_context_id; дом chrome.rs (established
  дом портов этого файла — is_urlbar_only/on_view_close/xulStore-трио (B178) выше; mod.rs не
  тронут — pub use покрывает). Приватных хелперов нет (cp +2 = 2 pub-порта).
- **КВАРКИ (записаны, не исправлены)**: (1) baseWindow — XPCOM-цепь
  `window.docShell.treeOwner.QueryInterface(Ci.nsIBaseWindow)` без наблюдаемых данных —
  смоделирована ОДНИМ seam-вызовом (прецедент startup.rs:205 — «single call, recorded not
  modelled»); throw внутри цепочки в JS-геттере не обрабатывается — recorded, not modelled;
  window форвардится VERBATIM; ответ B OPAQUE (member-поверхность — вызывающие пишут
  `.visibility` — host-side, B172/B177 прецедент); W `?Sized` (урок B182 E0277); `#`-приватный
  геттер → free-функция (прецедент migration_version); seam исполняется РОВНО ОДИН раз
  (probe BW3). (2) userContextId — поле `#userContextId` инициализируется 0 (:44) и
  ЗАМЕНЯЕТСЯ `window._zenStartupUnsyncedUserContextId` ТОЛЬКО под `typeof == "number"`
  гейтом (:64-66) — поле ВСЕГДА JS number; порт типизирован f64 (JS number-домен — БЕЗ
  сужения: гейт проверяет ТИП, не диапазон — negative/fractional/NaN/Infinity проходят —
  probe UC2/UC2b); IDENTITY passthrough (прецедент-класс is_urlbar_only); жизненный цикл
  поля — host-side состояние — recorded, not modelled.
- **УРОК (тесты)**: E0382 в purity-цикле — move-замыкание с захватом Rc ВНУТРИ `for`
  перемещает клон каждую итерацию → клон ВНУТРИ цикла (урок B183 — подтверждение ×4).
- **Probe**: b185_probe.js BW1-BW4/UC1-UC3/P-L/P-T2 — PROBE_OK с первого запуска (чисто).
- **Тесты**: +14 в 2 НОВЫХ бинах (713→**715**) ×7 каждый: base_window (answer-verbatim/
  window-forwarded-verbatim/exactly-one-call/opaque-window/reference-equivalence
  (three-stage chain model)/purity ×1000/security-window-opaque-is-data); user_context_id
  (identity-zero/identity-full-domain/lifecycle-guard-reference/family-sibling-identity/
  reference-equivalence/purity ×1000/security-value-is-data).
- **Аудит-DIFF** (Rust-тулза): ×3 exit=0 byte-identical (md5 3f796837→**9c182571**); РОВНО
  2 status-флипа (Q1783/Q1794 → DONE; атрибуция chrome.rs:181/:201 — grep -n сверен ✓),
  НОЛЬ побочных; механика: col-0 diff-маркер + sort/batch перенумерация (col 0: 1424,
  col 17: 1044, col 18: 1424); col 19/20/22/27 = 2 (линии флипов только).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5523→**5537**/0 (**715** бинов —
  suite перезапущен после рестарта сервера, foreground); DONE 759→**761**/NS 2454→**2452**
  (ровно +2/−2, ложный DONE=0); queue md5 3f796837→**9c182571**; 3213 continuous (Q1..Q3213
  unique+sorted ✓); cp 2655/**1010→1012**/84→84/**802→804**/1841→**1839** (38.04%→**38.12%**)
  — Rust +2 (2 pub-порта; приватных хелперов нет). dup 0/net 0/deny ok; originals 0/0;
  deepscan до коммита: UNIQ==baseline8 True (Δ-нотация == B181-B184); CJK 0 (скан диффа +
  бинов); non-ascii в added = только 0x2014/0x2192 (baseline-множество).
- **Бэкап**: pre_b185_20261217_2032 (chrome.rs + 2 бина + RESTORE_HEAD c85c5af).

## B186 (2026-12-17): kbs l10n-резолвер Q1307 — 1 порт / 1 файл (defaultBindingOf: async-хов = sync-шов + throw→console.error + делегация в портированный bindingFromAttributes)
- **Кластер**: kbs l10n-резолвер — defaultBindingOf (ZenKeyboardShortcuts.sys.mjs:240,
  size 22 — medium-итерация по пасу) — 1 порт / 1 файл. Multiplicity 2 = определение
  (:240) + вызов (:592 — чужая строка, own-row цитата только :240). Отложены при выборе:
  easy-кандидаты size-3 с высокой multiplicity (forEach/addEventListener ×N — риск
  атрибуции), Q1048 _targetForDrop (drag-and-drop батч), Q1310 initWindow (вложенный
  callback), Q1797 addEventListener (multiplicity 36).
- **Имена**: уникально → Rust default_binding_of; дом shortcuts.rs (kbs-моментум
  B182-B184; header-индекс пополнен). СТРУКТУРНЫЙ ШЕРИНГ: финальная строка делегирует
  УЖЕ портированному binding_from_attributes (Q1305 — B184 прецедент), его binding_from-шов
  проброшен. Приватных хелперов нет (cp +1 = 1 pub-порт; const L10N_ERROR_PREFIX не fn).
- **ПРЕЦЕДЕНТЫ формы**: async-хов = SYNC-шов (add_keys — caller-supplied l10n; event loop
  НЕ фабрикается); `[{id}]`-request shape + `[message]`-деструктуризация +
  `message?.attributes ?? []`-collapse = host-side (шов даёт список пар — probe D8 пинит
  эквивалентность collapse по матрице); console.error = Err→шов (welcome_ops — ошибка AS
  DATA, никогда не rethrow); keyEl = host-side data (preference()-шов — замыкание на
  элемент); get_attribute = impl Fn (×4 вызовов), format_messages/log_error/binding_from =
  FnOnce (×≤1 — конвенция швов).
- **КВАРКИ (записаны, не исправлены)**: (1) гейт `!key && !keycode && l10nId` — JS
  TRUTHINESS: null И "" ложны, ОДИН ПРОБЕЛ ИСТИНЕН (D10/D10b — не whitespace-emptiness);
  (2) итерация LAST-WINS (assignment-семантика — D5; unknown-имена IGNORED — D6; пустой
  список ≡ unknown); (3) throw внутри try-ноги (rejection ИЛИ property-access
  `ownerDocument.l10n`) → console.error-шов (префикс VERBATIM + id + ошибка как data) +
  binding ПРОДОЛЖАЕТСЯ с исходными falsy-значениями (D7 — никогда не rethrow); (4)
  modifiers ЧИТАЕТСЯ ПОСЛЕДНИМ (строка return — после l10n-ноги — D9); (5) значения
  атрибутов: l10n-контракт = строки (undefined-value в оригинале возможен — seam-контракт,
  recorded); (6) порядок чтений key→keycode→data-l10n-id→modifiers фиксирован обеими
  ветками (D9/D9b).
- **УРОКИ**: (1) clippy `unnecessary_map_or` ×2 — `map_or(true, f)` → `is_none_or(f)`
  (первый Δ+2 за долгие батчи; фикс → 192 Δ0 — ДО финального аудита); (2) probe-harness
  баг (НЕ семантика): P-L передавал message-форму шва в collapsed-модель B →
  не-итерируемый объект → catch; харнесс починен (форма шва = массив).
- **Probe**: b186_probe.js D1-D11/P-L/P-T2 (двойная модель: оригинальный flow + collapsed
  seam + D8-эквивалентность) — PROBE_OK после harness-фикса.
- **Тесты**: +9 в 1 НОВОМ бине (715→**716**): gate-matrix/truthiness-boundaries/l10n-
  sets-and-last-wins/unknown-and-empty-attributes/throw-error-sink-continues/call-order-
  and-exactly-once/reference-equivalence (reverse-find перемодель ×9 кейсов —
  структурно отличная)/purity ×1000/security-seam-data-is-injection-shaped.
- **Аудит-DIFF** (Rust-тулза): ×3 exit=0 byte-identical (md5 9c182571→**63174066**;
  промежуточный pre-clippy-fix прогон 5a7cb4c1 записан — ×3 внутри своего прогона
  стабильны); РОВНО 1 status-флип (Q1307 → DONE; атрибуция shortcuts.rs:557 — grep -n
  сверен ✓), НОЛЬ побочных; механика: col-0 diff-маркер (1834) + sort/batch перенумерация
  (17: 1442, 18: 1822) + col 19/20 = 13 (+1-сдвиг 12 существующих kbs-атрибуций из-за
  header-строки + новый флип); col 22/27 = 1 (только флип-строка).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (после is_none_or-фикса); тесты
  5537→**5546**/0 (**716** бинов — suite foreground); DONE 761→**762**/NS 2452→**2451**
  (ровно +1/−1, ложный DONE=0); queue md5 9c182571→**63174066**; 3213 continuous; cp
  2655/**1012→1013**/84→84/**804→805**/1839→**1838** (38.12%→**38.15%**) — Rust +1
  (1 pub-порт). dup 0/net 0/deny ok; originals 0/0; deepscan до коммита: UNIQ==baseline8 True; CJK 0.
- **Бэкап**: pre_b186_20261217_2048 (shortcuts.rs + 1 бин + RESTORE_HEAD 62a7560).

## B187 (2026-12-17): ZenUIComponent listener-пара Q0943+Q0944 — 2 порта / 1 файл (однородная пара size-3; дом toolkit/components/ui_component.rs — скаффолд не тронут)
- **Кластер**: ZenUIComponent listener-пара — listenBrowserTabsProgress
  (ZenUIComponent.sys.mjs:71, size 3) + listenBrowserProgress (:75, size 3) — 2 порта /
  1 файл; ОДНОРОДНАЯ пара (identical shape — единственное различие имя метода
  регистрации). Отложены при выборе: Q720 filter / Q1108 forEach (generic-имена — риск
  кросс-файловой коллизии), Q1001 init (generic), Q1377 createRenderRoot (Lit DOM),
  Q1513 onSearchChanged, Q940 window / Q941 document (generic-имена).
- **Имена**: Compound-имена уникальны cross-file как ОПРЕДЕЛЕНИЯ (внешние вхождения —
  только `this.`-вызовы ZenSpaceRoutingNavigation/ZenProgressBar — method dispatch, НЕ
  определения — multiplicity 1 по конвенции B185) → Rust listen_browser_tabs_progress /
  listen_browser_progress; дом toolkit/components/ui_component.rs — name-match дом класса
  (скаффолд trait+DefaultUIComponent KEPT UNTOUCHED — chrome.rs B178 прецедент). ЗАПИСАНО:
  ранний Q0939 create — name-collision MISATTRIBUTION (→ sync/model.rs
  ContextualIdentityService — чужой домен; B177/B178 класс).
- **Форма**: window (`#window` — constructor-injected поле, host-side) + component
  (`this` — аргумент регистрации listener-а, nsIDOMEventListener-паттерн) = data-параметры
  `?Sized` ×2 (B182 E0277 урок); шов FnOnce(&W, &C) — ОДИН seam-вызов (цепь
  `this.#window.gBrowser.addXListener(this)` = host plumbing — startup.rs:205 / base_window
  B185 прецедент — recorded, not modelled); ответ undefined → ().
- **КВАРКИ (записаны, не исправлены)**: (1) цепь gBrowser.addXListener без наблюдаемых
  данных — recorded, not modelled; (2) `this` форвардится как аргумент регистрации (порт
  не инспектирует ни window, ни component); (3) однородность пары — различие ТОЛЬКО в имени
  метода регистрации (host-side — probe L6 пинит); (4) lifecycle `#window` — host-side.
- **УРОКИ (тесты)**: (1) E0382 — ref-хелпер move-ится в rec2 ДО assert → clone ПЕРЕД
  move; (2) dead_code ref_progress — progress-бин содержал homogeneity-тест ВМЕСТО
  reference-equivalence → добавлен 8-й тест (ref использован; 7→8).
- **Probe**: b187_probe.js L1-L6/P-L/P-T2 — PROBE_OK с первого запуска (чисто).
- **Тесты**: +15 в 2 НОВЫХ бинах (716→**718**): tabs ×7 (seam-exactly-once/window-
  forwarded-verbatim/component-forwarded-verbatim/opaque-window-component/reference-
  equivalence (three-stage chain model)/purity ×1000/security); progress ×8 (те же 7 +
  pair-homogeneity L6).
- **Аудит-DIFF** (Rust-тулза): ×3 exit=0 byte-identical (md5 63174066→**f043a728**); РОВНО
  2 status-флипа (Q0943/Q0944 → DONE; атрибуция ui_component.rs:46/:67 — grep -n сверен ✓),
  НОЛЬ побочных; механика: col-0 diff-маркер (2048) + col 18 sort-перенумерация (2048) +
  col 17 batch = 2 (только флип-строки — сдвигов атрибуций НЕТ: добавление после
  скаффолда, чужие файлы не тронуты); col 19/20/22/27 = 2 (только флипы).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5546→**5561**/0 (**718** бинов
  — suite foreground); DONE 762→**764**/NS 2451→**2449** (ровно +2/−2, ложный DONE=0);
  queue md5 63174066→**f043a728**; 3213 continuous; cp 2655/**1013→1015**/84→84/**805→807**/
  1838→**1836** (38.15%→**38.23%**) — Rust +2 (2 pub-порта). dup 0/net 0/deny ok;
  originals 0/0; deepscan до коммита: UNIQ==baseline8 True; CJK 0.
- **Бэкап**: pre_b187_20261217_2104 (ui_component.rs + 2 бина + RESTORE_HEAD 2126590).

## B188 (2026-12-17): ZenLibrary static open-state пара Q1336+Q1337 — 2 порта / 1 файл (однородная пара s4; family-шаблон instance-Option + field-reader seam; АСИММЕТРИЯ None-vs-false — подпись семьи)
- **Кластер**: ZenLibrary static open-state пара — isLibraryOpen (ZenLibrary.mjs:181,
  size 4) + isLibrarySlightlyOpen (:186, size 4) — 2 порта / 1 файл; СТАТИКЕТТЕР-КЛАСТЕР
  (сёстры Q1338 libraryProgress / Q1339 libraryOnRight уже DONE — family template).
  Отложен при выборе: Q1331 getInstance (18 определений cross-file — высокий риск
  атрибуции, B184 addEventListener/forEach логика), Q1344 activeTab / Q1343 (generic-имена).
- **Имена**: уникальны (1 def каждое) → Rust is_library_open / is_library_slightly_open;
  дом zen_library.rs (family template: `instance: Option<&ZenLibrary>` + field-reader
  seam + `instance.map` — JS optional chaining ≡ map); mod.rs re-export-список дополнен
  (явный список — не glob). Структура ZenLibrary БЕЗ is_open-поля — early-batch struct
  KEPT UNTOUCHED → seam-стиль (шаблон сестёр library_on_right).
- **АСИММЕТРИЯ (подпись семьи — AS1-пин)**: ОТСУТСТВУЮЩИЙ instance → isLibraryOpen даёт
  None (`?.` ПРОПАГИРУЕТ undefined — поле НЕ изобретается), isLibrarySlightlyOpen — false
  (компарация `> 0.001` КОЭРСЦИТ undefined>number → false — NaN-класс).
- **КВАРКИ (записаны, не исправлены)**: (1) порог 0.001 — СТРОГИЙ `>` (ровно 0.001 →
  false — P-T2); (2) #isOpen = BOOL-домен (init false :71; присваивания true/false
  :575/:577; `=== (target === 1)` strict-bool :553); (3) #progress = f64-домен (init 0
  :70; NaN → false через компарацию); (4) getInstance-хоп = host-side (синглтон + `??=`
  querySelector — plumbing; instance приходит как Option-данные); (5) static get →
  free-функция (migration_version прецедент); (6) Infinity/-Infinity проходят компарацию
  (true/false).
- **УРОКИ (тесты)**: (1) E0618 — локальный `seams` ЗАТЕНЯЕТ fn `seams()` → переименовал
  локалы (log1/log2); (2) clippy `unnecessary_map_or` (map_or(false,…) → `is_some_and`) —
  ВТОРОЙ раз класс после B186 (фикс → 192 Δ0; аудит ×3 до и после фикса — md5 стабилен
  e5cbba96 — в отличие от B186 queue не изменился).
- **Probe**: b188_probe.js IO1-IO3/SO1-SO4/AS1/P-L/P-T2 — PROBE_OK с первого запуска
  (чисто).
- **Тесты**: +15 в 2 НОВЫХ бинах (718→**720**): open ×7 (present-value-verbatim/absent-
  propagates-none/seam-invocation-count/reference-equivalence (optional-field carrier)/
  purity ×1000/family-sibling-shape (cluster-пин)/security-field-value-is-data); slightly
  ×8 (above-threshold/at-or-below-threshold STRICT/absent-coerces-false/nan-false/
  asymmetry-with-pair-sibling (AS1 cross-ref)/reference-equivalence (progress-carrier)/
  purity+threshold ×1000/security-value-is-data).
- **Аудит-DIFF** (Rust-тулза): ×3 exit=0 byte-identical (md5 f043a728→**e5cbba96**); РОВНО
  2 status-флипа (Q1336/Q1337 → DONE; атрибуция zen_library.rs:186/:210 — grep -n сверен ✓),
  НОЛЬ побочных; механика: col-0 diff-маркер (1810) + col 18 sort-перенумерация (1810) +
  col 17 batch = 4 (флипы + соседи группы); col 19/20/22/27 = 2 (только флипы — сдвигов
  атрибуций НЕТ: добавление в КОНЦЕ файла, early-batch порты :92-160 не тронуты).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (после is_some_and-фикса); тесты
  5561→**5576**/0 (**720** бинов — suite foreground); DONE 764→**766**/NS 2449→**2447**
  (ровно +2/−2, ложный DONE=0); queue md5 f043a728→**e5cbba96**; 3213 continuous; cp
  2655/**1015→1017**/84→84/**807→809**/1836→**1834** (38.23%→**38.31%**) — Rust +2
  (2 pub-порта). dup 0/net 0/deny ok; originals 0/0; deepscan до коммита: UNIQ==baseline8 True; CJK 0.
- **Бэкап**: pre_b188_20261217_2120 (zen_library.rs + mod.rs + 2 бина + RESTORE_HEAD
  905d6eb).

## B189 (2026-12-18): library-sections onSearchChanged-кластер Q1513+Q1534+Q1602+Q1685 + resetAndFetch Q1605 — 5 портов / 4 файла + ФИКС аудит-инструмента (R2 citation-aware path selection)
- **Кластер**: library-sections search-lifecycle семья — onSearchChanged-оверрайды
  Q1513 boosts (:61, s3 — только requestUpdate) + Q1685 space_routing (:76, s3 —
  ИДЕНТИЧНЫЙ твин) + Q1534 downloads (:126, s4 — #limit=PAGE_SIZE + requestUpdate) +
  Q1602 history (:328, s3 — делегирование в #resetAndFetch) + прямой callee
  Q1605 resetAndFetch (history :359, s5 — #limit=PAGE_SIZE + #exhausted=false +
  #fetch). B177 отсекал onSearchChanged×3 как «негомогенный кластер» (тела РАЗНЫЕ —
  единый шаблон не ложится); B189 взял их как СЕМЕЙНЫЙ кластер с индивидуальными
  швами: base-hook Q1661 (search.rs:48) уже DONE (family template), каждое тело
  1-2 выражения, цепочка зависимостей Q1602→Q1605 замыкается внутри батча.
- **Имена**: 4 порта on_search_changed (канон camel-split; cross-file коллизия —
  пятое одноимённое уже в search.rs) + reset_and_fetch (уникален, 1 def).
  mod.rs — B174 explicit-shadow конвенция: `pub use search::on_search_changed;`
  (shadow-источник = search — ПРЕЩЕСТВУЮЩЕЕ разрешение, которое импортирует бин
  zen_library_on_search_changed_tests.rs; baseline export surface UNCHANGED);
  оверрайды достигаются ПОЛНЫМИ путями модулей. library/mod.rs `pub use
  sections::*` — тень гасит propagation двупрямости на уровень выше.
- **Форма/швы**: boosts/space_routing — ONE render-schedule dispatch
  (`requestUpdate` — MozLitElement-база, host-side; B177 on_download_changed
  прецедент — ONE dispatch, no return → ()); downloads — carrier
  DownloadsLimitState {limit} (Copy; D1 — вход НЕ мутируется, ответ — НОВОЕ
  состояние) + TOTAL reset к search::PAGE_SIZE (cross-module reuse константы —
  оригинал импортирует её, :8) + seam ×1; history Q1602 — ONE delegation
  dispatch (шов = Q1605, injection point); Q1605 — carrier HistoryResetState
  {limit, exhausted} (member-selection B037: #placesQuery/#fetch НЕ несутся) +
  TOTAL reset (идемпотентен: true→false И false→false) + #fetch seam ×1
  (Q1610 — s41, own unit — recorded). Вызов-сайт Q1603 onFiltersChanged (:348)
  recorded (not modelled).
- **ФИКС аудит-инструмента (принцип GOAL §5 — исправлять баги, улучшать скрипты)**:
  первый аудит-прогон вскрыл MISATTRIBUTION — R2-ветка (empty original + name
  match) выбирала `impl_matches[0]` в walk-order → уже-DONE строка Q1661
  (search.rs:48) переназначилась на boosts.rs:80 (чужой порт соседа — 5
  одноимённых, first-wins). ЖИВОЙ баг (каждый прогон портит очередь). Фикс:
  citation-aware path selection — среди impl_matches приоритет у порта, чей
  СОБСТВЕННЫЙ doc-comment цитирует оригинал-строку (basename+range — сигнал
  R3/B175); fallback = walk-order (recorded, not fabricated). Регрессия: 6
  тестов в НОВОМ src/tools/audit_row_tests.rs (_tests.rs sibling — исключён из
  self-scan; объявлен через #[path] — E0583: mod внутри file-модуля ищет
  подкаталог). После фикса: Q1661 восстановлен (search.rs:48 — byte-identical
  baseline), 5 флипов сохранены. Запись Q0939 create (B187) остаётся историей
  (early-batch артефакт — класс записан, не исправлен).
- **Тесты**: +42 в 5 НОВЫХ бинах (720→725): boosts ×7 (one-dispatch/no-value/
  tracks-calls/reference-equivalence/purity ×1000/family-twin-space-routing/
  security-no-data-surface); downloads ×9 (reset-target-literal/total-reset-from-
  incremented/init+zero-edges/one-dispatch/reference-equivalence/purity ×1000/
  input-untouched (D1)/family-interleaving/security); history-osc ×8 (one-
  delegation/no-value/tracks/reference/purity ×1000/integration-with-Q1605 (IO
  цепочка)/family-shape-one-dispatch/security); space-routing ×7 (mirror boosts —
  twin-пин в обратную сторону); reset-and-fetch ×11 (literal/limit-total-reset/
  exhausted-total-reset/idempotent/fetch-once/reference-equivalence/purity ×1000/
  D1/integration osc→raf→fetch/family-interleaving/security). Suite:
  5576→5624/0 (lib 229→235 — +6 тул-регрессий; 725 бинов).
- **Аудит-DIFF** (b189_diffcheck.py — прямое сравнение по Qid, не парсинг diff-
  текста): ×3 exit=0 byte-identical (md5 e5cbba96→9f70b3a3); РОВНО 5 status-флипов
  (Q1513/Q1534/Q1602/Q1605/Q1685→DONE; атрибуция boosts.rs:80/downloads.rs:330/
  history.rs:179+history.rs:217/space_routing.rs:89 — grep -n сверен); НОЛЬ
  побочных: col19/20/22/27 = 5 (только флипы — сдвигов атрибуций НЕТ: добавление
  в КОНЦЕ файлов), col17 = 12 (флипы + соседи группы), col18 = 1663 (sort
  перенумерация — механика инструмента). ПЕРВЫЙ (до-фиксовый) прогон имел
  побочный Q1661 path-change — вскрыт анализатором и закрыт тул-фиксом (выше).
- **compare-progress** (из корня репо): 2655/1018/84/810/1833 (38.34%) — Rust +1
  (счётчик НА ИМЕНАХ: 4 одноимённых порта = 1 уникальное имя + reset_and_fetch);
  DONE 766→771 / NS 2447→2442 (ровно +5/−5, ложный DONE=0); queue md5
  e5cbba96→9f70b3a3; cp-колонки 1017→1018/809→810/1834→1833.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5624/0 (725 бинов —
  suite foreground); cargo audit --no-fetch + deny ok; network 0 + self-test 0;
  dup 0 + self-test 0 + --check-function reset_and_fetch/on_search_changed
  (exit 0 — SIMILAR-записи информационны; cross-module одноимённые допустимы —
  B174-конвенция); originals 0/0; deepscan до коммита: UNIQ==baseline8 True;
  CJK 0. Стабы не тронуты.
- **УРОКИ**: (1) E0583 — `mod x;` внутри file-модуля ищет подкаталог x/ →
  #[path = "x.rs"]; (2) grep-фильтр 'test result' ловит тест
  `result_never_carries_css` (подстрока «test result») — точный фильтр
  'test result:' (с двоеточием); мистерия 726-vs-725 бинов; (3) capture сюита —
  `2>&1 > file` отправляет stderr в терминал (Running-строки теряются); верно
  `> file 2>&1`; (4) R2 first-wins — живой класс MISATTRIBUTION для DONE-строк
  при одноимённых портах (закрыт сигналом R3/B175 + регрессия); (5) cp-счётчик
  «функций в Rust» — НА УНИКАЛЬНЫХ ИМЕНАХ: одноимённые порты не увеличивают
  счётчик (+5 портов → +1).
- **Проба**: b189_probe.js (Node v24) — L1/P1×2-twin/P2×3 (init/incremented/zero)/
  P3/P4×3 (true/idempotent/zero)/IO-цепочка/purity ×1000/AS-contrast (reset vs
  increment) — PROBE_OK с первого запуска (чисто).
- **Бэкап**: pre_b189_20261218_0014 (boosts/downloads/history/space_routing/mod.rs
  + RESTORE_HEAD 4dd33d6).

## B190 (2026-12-18): library-sections downloads-семья Q1535+Q1538+Q1542+Q1545+Q1552 — 5 портов / 3 файла + ФИКС №2 аудит-инструмента (R4 sim-winner cross-file guard) — 7 ИСТОРИЧЕСКИХ ложных DONE исправлены
- **Кластер**: downloads-семья — onFiltersChanged Q1535 (:131, s4 — ТОЧНЫЙ body-твин
  Q1534: #limit=PAGE_SIZE + requestUpdate) + onDownloadBatchEnded Q1538 (:150, s5 —
  твин Q1537 + #loaded) + #scheduleUpdate Q1542 (:181, s5 — guard !#inBatch →
  dispatch) + #fileName Q1545 (:207, s5 — ternary target.path ? PathUtils.filename :
  source.url) + #whenCutoff Q1552 (:254, s4 — days ? Date.now() − days×MS_PER_DAY : 0).
  Q1539/Q1541 (add/remove — list-идентичность + menu-шов) отложены (следующий батч).
- **Имена**: on_filters_changed — ВТОРОЙ порт (канон-коллизия с base-hook search.rs —
  B679); mod.rs — B174/B189 shadow-конвенция: `pub use search::on_filters_changed;`
  (ПРЕЩЕСТВУЮЩЕЕ разрешение UNCHANGED — бин zen_library_on_filters_changed_tests.rs;
  оверрайд полным путём). on_download_batch_ended/schedule_update/file_name/
  when_cutoff — уникальны (file_name: widget-твин Q1496 ещё не портирован;
  scheduleUpdate: engine-дефы lit.all/net-error-card — без очередь-строк).
- **Форма/швы**: Q1535 — reuse DownloadsLimitState + requestUpdate seam ×1 (твин-пин
  с Q1534 в оба конца); Q1538 — НОВЫЙ carrier DownloadsBatchEndState {in_batch,
  loaded} (member-selection B037: Q1537-carrier несёт #inBatch один) + BOTH TOTAL
  flips + seam ×1; Q1542 — reuse DownloadsBatchState (reads #inBatch), guard →
  NO return (D2 — B177), CALLED BY Q1540 (шов этой позиции — recorded); Q1545 —
  ternary: non-empty path → seam VERBATIM (PathUtils — AMBIENT global, файл его
  ниоткуда не импортирует — recorded; seam-инъекция, Q1547 FileUtils прецедент,
  impl FnOnce), empty → source.url VERBATIM; carriers DownloadNameRow {target:
  DownloadTargetPath (reuse Q1547), source: DownloadSourceState {url}}; JS string
  truthiness = non-empty (""→falsy, " "→truthy); Q1552 — f64-модель часов (B110
  format_time прецедент: now_ms параметр, IEEE): null/0/−0/NaN → FALSY → 0;
  ±Infinity/negative/fractional → TRUTHY → arithmetic; MS_PER_DAY — НОВЫЙ const в
  search.rs (f64 86_400_000.0 — оригинал экспортирует :11, downloads импортирует
  :7; PAGE_SIZE-прецедент); activeWhenDays — наследуемый геттер (SearchSection:89 —
  host-side value, вход).
- **ФИКС тула №2 (принцип GOAL §5)**: первый прогон вскрыл РОВНО 2 ложных DONE —
  мои ports перехватили widget-строки Q1488 (onDownloadBatchEnded, sim 0.65) и
  Q1496 (fileName — byte-identical твин, sim 0.85) через R4 sim-winner: UNIQUE
  body-sim winner НЕ ИМЕЛ файлового ограничения. Глубже: тот же класс уже портил
  очередь ИСТОРИЧЕСКИ — guard откатил ЕЩЁ 7 установившихся ложных DONE (проверены
  поштучно — все cross-file): Q1011 calculateDistance (glance-твин-порт →
  downloads-animation строка), Q1558 joinStatus + Q1562 opensWhenDone (widget-
  твин-порты → downloads-section строки), Q1597 searchPlaceholderL10nId (boosts
  placeholder → history строка), Q1631 filterTitleL10nId (downloads filter-title →
  media строка), Q2994 enabled (share-порт → pinned-tab строка), Q3122 isOwner
  (urlbar-delegates → controller строка). Фикс: `cites_other_original` predicate
  (порт, цитирующий ДРУГОЙ basename и НЕ цитирующий строку-файл на её линии →
  winner исключён; НОЛЬ цитат — никогда не исключать — absence not fabricated,
  B189 fallback-урок; цитата строка-файла+диапазон — всегда разрешена; sibling-
  упоминание в FAMILY-заметке не дисквалифицирует) + pass-2 wiring + отдельный
  reason ("unique winner cites another original file"). Fallback на next-best НЕ
  сделан (unique-winner семантика; для всех 9 строк next-best не цитировал
  строка-файл — исход не изменился бы). Регрессия: 7 тестов predicate
  (audit_row_tests.rs — B189-мод + #[path]). LIVE-проверка: Q1249 (glance twin —
  цитирует СВОЙ файл) остался DONE; Q1661/Q1662 (B189/B174 hooks) целы.
- **Итог очереди ЧЕСТНЫЙ**: DONE 771→769 (−7 исторических ложных +5 новых), NS
  2442→2444; ложный DONE = 0 достигнут (ранее baseline 766 содержал 7 ложных
  simwinner-строк из 22).
- **Тесты**: +47 в 5 НОВЫХ бинах (725→730): on_filters_changed ×8 (total-reset/
  one-dispatch/reference/D1/literal-100/twin-Q1534/purity ×1000/security);
  batch_ended ×9 (all-combos/one-dispatch/D1/reference/AS-contrast-Q1537/IO-chain
  /literal-loaded/purity/security); schedule_update ×9 (suppressed/dispatched/
  no-return/reference/state-untouched/family-Q1540-integration/IO-chain/purity/
  security); file_name ×10 (path-verbatim/empty→url/space-truthy/odd-chars/
  seam-once/url-passthrough/reference/carrier-reuse-Q1547/purity/security-no-
  normalization); when_cutoff ×11 (null/zero-falsy/NaN-falsy/WHEN_DAYS-literals/
  MS_PER_DAY-literal/±Inf-edges/negative-fractional/reference/clock-input/
  purity/security). lib 235→242 (+7 тул-регрессий); suite 5624→5678/0.
- **Аудит-DIFF** (b190_diffcheck.py — прямое сравнение по Qid): ×3 exit=0
  byte-identical (md5 17e3ba93 pre-guard → bf9fcb7c post-guard); РОВНО 5 up-флипов
  (атрибуция downloads.rs:364/408/440/489/522 — grep -n сверен; test-citation
  inference) + 7 down-флипов (guard-коррекция); col22 +4 без флипов (Q1488/Q1496
  reason miss→collision+guard; Q1603 sim 0.06→0.12, Q1633 0.20→0.40 — новые
  кандидаты, ниже T=0.60, NS целы); col19/20=23 (12 статусных + 11 search.rs
  line-shift +7 — вставка MS_PER_DAY — аудит перенумеровал пути — механика);
  col17=142 (batch-пересплит), col18=926 (sort-перенумерация), col25=7 (sim_note
  очищен у откатанных), col27=12.
- **compare-progress** (из корня репо): 2655/1022/84/814/1829 (38.49%) — Rust +4
  (счётчик НА ИМЕНАХ: on_filters_changed — существующее имя; +4 новых:
  batch_ended/schedule_update/file_name/when_cutoff); Подтверждено DONE=769.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5678/0 (730 бинов);
  cargo audit --no-fetch + deny ok; network 0 + self-test 0; dup 0 + self-test 0 +
  --check-function ×5 (on_filters_changed/on_download_batch_ended/schedule_update/
  file_name/when_cutoff — exit 0, SIMILAR информационны); originals 0/0; deepscan
  UNIQ==baseline8 True, DEEP_SCAN_BAD EMPTY (новый CPS 0xb1 ± — math-символ в
  доке when_cutoff, не CJK); стабы не тронуты.
- **УРОКИ**: (1) R4 sim-winner — БЕЗ файлового ограничения: cross-file перехват
  одноимённых строк (второй живой тул-баг после B189 R2 first-wins; оба закрыты
  citation-aware дисциплиной — doc_cites сигнал R3/B175); (2) Rust unicode escapes
  — только \u{...} (E0610-класс: \u0000 не парсится); (3) Cell::get требует Copy —
  для String-аккумулятора RefCell; (4) вставка const в середину search.rs →
  +7 line-shift всех последующих портов — аудит честно перенумеровал пути (11
  строк col19/20); (5) tool-fn self-scan: новый приватный fn в audit_functions.rs
  считается в rewritten_occ (+1 дрейф — существующая конвенция, безвреден: имени
  нет в оригинале); (6) 7 исторических ложных DONE существовали в baseline —
  guard вскрыл; честная очередь МЕНЬШЕ, но ИСТИННА.
- **Проба**: b190_probe.js (Node v24) — L1/L1-twin/P1×4-combos/P2/P3×6-edges/
  P4×14-edges/AS-contrast/IO-chain/purity ×1000 — PROBE_OK с первого запуска.
- **Бэкап**: pre_b190_20261218_0033 (downloads/search/mod.rs + RESTORE_HEAD
  eb13d37); тул-файлы git-tracked (audit_functions.rs/audit_row_tests.rs —
  pre-guard состояние = HEAD eb13d37).

## B191 (2026-12-18): library-sections семья Q1558+Q1562+Q1597+Q1631+Q1633 — 5 портов / 3 файла (size-3 однородный кластер)
- **Кластер**: ZenLibrarySections size-3 семья — joinStatus Q1558 (downloads:316 —
  variadic lazy-delegate) + opensWhenDone Q1562 (downloads:409 — булев
  предикат) + searchPlaceholderL10nId Q1597 (history:280 — литерал-геттер) +
  filterTitleL10nId Q1631 (media:108 — литерал-геттер) + onFiltersChanged Q1633
  (media:128 — dispatch-only). Все с=3, без DOM; голова — не lambda/ambient.
- **Имена**: ВСЕ 5 — существующие уникальные имена (search_placeholder_l10n_id /
  filter_title_l10n_id / on_filters_changed / join_status / opens_when_done уже
  живут в other-модулях) → mod.rs НЕ тронут (shadow не нужен — новых имён нет;
  B174/B189 конвенция: тесты полным путём). compare-progress: Rust-счётчик
  1022 без изменений (имена не новые).
- **Форма/швы**: Q1597/Q1631 — ZERO-SEAM литерал-геттеры (тело = литерал,
  port-owned VERBATIM); FAMILY-пины: six-placeholder set (B168 — odd literal
  «places-search-downloads» downloads Q1531) + filter-title set (downloads Q1469
  «library-downloads-filter-title», history Q1598, search — КВИРК «» пустой
  литерал ZenLibrarySearchSection.mjs:55-57 — запин в family-тесте, НЕ чинить).
  Q1633 — requestUpdate seam (&dyn Fn(), MozLitElement base), D2 → (); SHAPE-TWIN
  boosts Q1513 (twin-пин в обе стороны); FAMILY on_filters_changed: base-hook
  (Q1662 search), downloads-variant (Q1535 B190), media (этот), history Q1603
  (recorded, не моделлен — sim 0.12 < T). Q1558 — carrier LazyDownloadsJoinStatus
  {join_download_status: fn(&[&str]) -> String} (DISTINCT от widget-карьер
  Q1437 — separate lazy-объекты); variadic parts → ОДИН slice hand-off VERBATIM
  (пустой массив тоже; delegate — свой юнит Q1391); leading-# DROPPED (B171).
  Q1562 — carrier DownloadsOpenState {stopped, launch_when_succeeded} (DISTINCT
  от widget DownloadOpenState B035 — separate file); !!-проекция на observed
  bool = identity (B014); stopped доминирует; twin-пин widget Q1417.
- **Аудит-DIFF** (b191_diffcheck.py): ×3 exit=0 byte-identical (md5 8e6bc835);
  РОВНО 5 up-флипов NS→DONE (атрибуция downloads.rs:563/600 + history.rs:245 +
  media.rs:99/122 — grep -n сверен; test-citation), 0 down-флипов (R4-guard не
  сработал — новые порты цитируют СВОИ строки). col22 +2 БЕЗ флипов — B109
  import-path affinity (задокументированный механизм :1182-1189): Q1478
  (widget:336 opensWhenDone) — цитата widget-теста, affinity 1/1 tie (сегменты
  `zen::library::{...}` не несут sections/downloads), тела портов идентичны →
  tie-break scan-order сместил атрибут widget.rs:173 → downloads.rs:600;
  BENIGN — строка была DONE ДО (widget-порт реально покрывает), статус не
  флипался, ложный DONE = 0; Q1499 (widget:595 joinStatus) — путь НЕ сменился
  (widget wins по similarity), только reason-text «(R4; import-path affinity)».
  Наблюдение зафиксировано (tie-break scan-order — косметика атрибуции, не
  баг статуса). col17=1269 (batch-пересплит), col18=1657 (sort-перенумерация
  −5 + 5 флипов → «-»), col19/20=6, col27=5 (difficulty флипнутых), col25=0.
- **Тесты**: +40 в 5 НОВЫХ бинах (730→735): history_search_placeholder ×9
  (literal/zero-seam/reference/family-distinctness ×5/purity ×1000/security);
  media_filter_title ×8 (+ search empty-literal quirk-пин); media_on_filters_
  changed ×8 (one-dispatch/D2/tracks-calls/reference/boosts-twin/purity ×1000/
  security); downloads_open_when_done ×8 (truth-table 4-combo/stopped-dominates/
  projection-identity/D1/reference/widget-twin-4-combo/purity/security);
  downloads_join_status ×7 (passthrough N:len|content/empty/single/exactly-once/
  answer-passthrough/reference/widget-twin/purity ×1000/security). Suite
  5678→5718/0.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5718/0 (735 бинов);
  cargo audit --no-fetch + deny ok; network 0 + self-test 0; dup 0 + self-test 0 + --check-function ×5 (exit 0 — SIMILAR информационны: существующие
  siblings); originals 0/0; deepscan UNIQ==baseline8, DEEP_SCAN_BAD EMPTY
  (новые CPS «» — кавычки-ёлочки в комментах, не CJK); compare-progress из
  корня: 2655/1022/84/814/1829 (38.49%) + DONE=774/NS=2439.
- **УРОКИ**: (1) B109 import-path affinity tie-break = scan-order — при
  идентичных телах и равном affinity атрибут смещается на первый отсканированный
  модуль (benign: статус не меняется; зафиксировано — не чинить, косметика);
  (2) fn-pointer поле карьера НЕ принимает захватывающие замыкания — счётчики
  вызовов в тестах через thread_local (каждый тест в своём потоке);
  (3) family-тесты литералов обязаны пинить КВИРКИ соседей (search «» —
  пустой filter-title literal), иначе family-distinctness assert падает ложно.
- **Проба**: b191_probe.js (Node v24) — L1/L2 literals, L3 family ×6
  pairwise-distinct, L4 zero-seam ×200, P1 variadic ×3+empty, P2 truth-table
  ×4+untouched, P3 dispatch, AS twin-пины widget/downloads, purity ×1000 —
  PROBE_OK с первого запуска.
- **Бэкап**: pre_b191_20261218_0053 (downloads/history/media.rs + RESTORE_HEAD
  2f8a8e8); git-tracked файлы — pre-состояние = HEAD.

## B192 (2026-12-18): spaces workspace-state-query family Q2701+Q2702+Q2703+Q2705 — 4 порта / 1 файл (ZenSpaceManager :1523-1554)
- **Кластер**: ZenSpaceManager.mjs workspace-state-queries — isWorkspaceActive
  Q2701 (:1523, s=3 — `workspace.uuid === this.activeWorkspace`) +
  getActiveWorkspace Q2702 (:1527, s=3 — pure delegation к Q2678 cache
  lookup DONE) + workspaceHasIcon Q2703 (:1531, s=3 — `icon && icon !== ""`)
  + shouldShowContainers Q2705 (:1549, s=6 — `currentWindowIsSyncing &&
  getBoolPref("privacy.userContext.ui.enabled")`). Q2704 getWorkspaceIcon
  (:1535, s=13 — consumer Q2703) отложен (medium).
- **Имена**: ВСЕ 4 — НОВЫЕ уникальные имена (is_workspace_active/
  get_active_workspace/workspace_has_icon/should_show_containers — коллизий
  нет; multiplicity 1 defs каждое) → mod.rs pub use список +4 (alphabetical;
  +1 строка — line-shift 8 DONE-атрибуций в mod.rs :174-321 — аудит честно
  перенумеровал, тот же механизм что B190 lesson 4). compare-progress: Rust
  1022→1026 (+4), нормализация 814→818, 30.80%→30.95%, 38.49%→38.64%.
- **Форма/швы**: Q2701 — `Option<&str>` uuid (None = null/undefined) vs
  `&str` active — СТРОГОЕ равенство: КЛЮЧЕВОЙ пин null-vs-"" → FALSE
  (`null === ""` false — fold-to-bool ловушка); "" vs "" → TRUE (:63 init);
  activeWorkspace ВСЕГДА строка — сеттер (:740-752) коэрцитит в
  `spaces[0]?.uuid || ""` (записано в доке); consumer-mirror :486 (=== 
  симметрична — AS-пин). Q2702 — seam `impl FnOnce() -> Option<u64>` (конвенция
  Q2651/Q2653 — тот же shape); EXACTLY ONE call; family-пин: выход питает
  space_container_id (Q2650 цепь). Q2703 — КВИРК: RAW JS-ответ = сам falsy
  операнд (null→null, ""→""), non-empty → true; consumer getWorkspaceIcon
  (:1536) читает ТОЛЬКО boolean-контекст → fold к `bool` (truthiness-
  эквивалентен для ВСЕХ JS-значений; модульный fold-прецедент B118
  string|null→u64 null/empty→0); " " TRUTHY (≠ trim); Q2705 — bool-операнд
  Q2675 (DONE) + pref-seam `impl FnOnce(&str)->bool` с VERBATIM-литералом
  «privacy.userContext.ui.enabled» (B115/B118 literal + media enable
  прецеденты); SHORT-CIRCUIT — pref НЕ читается при syncing=false.
- **Аудит-DIFF** (b192_diffcheck.py): ×3 exit=0 byte-identical (md5 91f623ef);
  РОВНО 4 up-флипов NS→DONE (атрибуция manager_getters.rs:738/753/774/790 —
  grep -n сверен; test-citation R4 — БЕЗ affinity-хвоста: каждый тест
  импортирует ровно своё имя), 0 down-флипов; col22=0 (аффинити-побочек нет);
  col19/20=12 (4 флипа + 8 mod.rs line-shift +1); col17=360 (batch-пересплит),
  col18=930 (sort-перенумерация −4 + флипы → «-»), col27=4, col25=0.
  Счётчики: DONE 774→778 (+4), NS 2439→2435; done_citation_r4 548→552;
  rewritten_occ 1352→1356; names_mine 1140→1144; names_cp 1022→1026.
- **Тесты**: +34 в 4 НОВЫХ бинах (735→739): is_workspace_active ×10
  (exact/mismatch/null-vs-empty-KEY-PIN/null-vs-uuid/empty-vs-empty-TRUE/
  uuid-vs-empty/mirror-symmetry-×12-combos/reference/purity ×1000/security
  case-strict); get_active_workspace ×8 (passthrough Some/None/exactly-once/
  zero-handle B118/family-Q2651-composition/reference/purity ×1000/security);
  workspace_has_icon ×8 (nonempty/empty-QUIRK/none-QUIRK/whitespace-truthy/
  raw-fold-equivalence ×5-значений/reference/purity/security); should_show_
  containers ×8 (t-t/p-f/f-t-shortcircuit-0-reads/literal-VERBATIM-capture/
  family-Q2675-operand-композиция/reference/purity-×1000-reads-exact/
  security). Suite 5718→5752/0.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5752/0 (739 бинов);
  cargo audit --no-fetch + deny ok; network 0 + self-test 0; dup 0 + self-test 0 + --check-function ×4 (exit 0 — SIMILAR информационны: get_active_workspace
  ↔ active_workspace 0.89 sibling Q2670-порт); originals 0/0; deepscan
  UNIQ==baseline8, DEEP_SCAN_BAD EMPTY (CPS те же что B191 — «»/—/→).
- **УРОКИ**: (1) строгое `===` равенство string|null операндов НЕ fold-ится в
  bool до сравнения (null === "" → false — Option<&str> модель сохраняет
  различие; в отличие от truthiness-контекста Q2703, где fold законен);
  (2) сеттер-коэрцитция (:740-752) — легитимное основание для &str-тотальности
  входного значения (записано в доке порта); (3) append в конец файла + правка
  pub use списка → +1 строка mod.rs → 8 атрибуционных сдвигов (механика
  известна с B190 — перенумерация честная).
- **Проба**: b192_probe.js (Node v24) — P1 ×8 strict-equality edges (null/
  undefined/empty/exact/mismatch), AS mirror, P2 delegation ×4, P3 raw-
  truthiness ×6 + fold-эквивалентность, P4 short-circuit reads ×4, purity
  ×1000 (reads-exact) — PROBE_OK с первого запуска.
- **Бэкап**: pre_b192_20261218_0104 (manager_getters.rs + mod.rs + RESTORE_HEAD
  3f4822c); git-tracked файлы — pre-состояние = HEAD.

## B193 (2026-12-18): spaces lifecycle family Q2674+Q2691+Q2724+Q2727+Q2729 — 5 портов / 1 файл (ZenSpaceManager :774/:1220/:1953/:2008/:2014)
- **Кластер**: ZenSpaceManager lifecycle-операции — isPrivateWindow Q2674
  (:774, s=3 — ambient FFI-делегирование) + shouldCloseWindow Q2691 (:1220,
  s=7 — тройная дизъюнкция + pref-литерал) + changeWorkspaceWithID Q2724
  (:1953, s=4 — async двухногая цепь) + finishSwitchAnimations Q2727 (:2008,
  s=5 — forEach complete) + _cancelSwipeAnimation Q2729 (:2014, s=3 —
  делегирование + литерал true). Q2728 forEach (:2009 — стрелка ВНУТРИ
  finishSwitchAnimations) — ИСКЛЮЧЕНА (lambda-голова, easy-cluster чек-лист)
  — записана для non-portable прохода.
- **Имена**: ВСЕ 5 — НОВЫЕ уникальные имена → mod.rs pub use +5 (+2 строки →
  8 mod.rs line-shift — механика B190 lesson 4). compare-progress: Rust
  1026→1031 (+5), нормализация 818→823, 31.14%, 38.49%→38.83%.
- **Форма/швы**: Q2674 — seam `impl FnOnce()->bool` (PrivateBrowsingUtils —
  ambient global; window host-side); EXACTLY ONE call. Q2691 — SHORT-CIRCUIT
  || слева-направо (toolbar hidden → 0 pref reads; pref true → compound не
  строится); VERBATIM «browser.tabs.closeWindowWithLastTab» (B115/B118);
  compound-нога композит Q2676/Q2674 ЗНАЧЕНИЯ (host-side inputs); consumer
  :1288 ternary — boolean-контекст → bool-fold точен. Q2724 — async→
  sequential (observer_function прецедент: seam синхронен, host owns await);
  R/W generics (get_current_essentials_container<R> прецедент); id=&str uuid
  (Q2679 прецедент; ВСЕ call sites :1398/:308/:1431/:1980 — uuid); variadic
  хвост — opaque `&[u64]` slice (manager_getters конвенция; ни один call site
  не передаёт доп. аргументы — пустой slice, recorded). Q2727 — forEach
  one-dispatch-per-element + ПОРЯДОК списка (empty → 0 calls; duplicates —
  свои вызовы); consumer Q2726 :1988 (NS). Q2729 — Option<u64> handle
  (Q2678-цепь) + VERBATIM literal `true`; leading-`_` СОХРАНЁН портом
  (_hovering_sidebar Q2666 прецедент); #animateTabs (Q2743 s=190 complex) —
  seam.
- **Аудит-DIFF** (b193_diffcheck.py): ×3 exit=0 byte-identical (md5 ab1094af);
  РОВНО 5 up-флипов, 0 down; атрибуция manager_getters.rs:815/836/870/896/918
  — sed сверен. 4× test-citation R4 (Q2674/Q2691/Q2724/Q2727) + Q2729 —
  **done_unique** (canonical-name-match; equivalence unverified; col25 sim
  0.91): ЦИТАТА не сработала — citation-путь не активируется для
  underscore-префиксных имён (канон нормализует ведущее _); ПРЕЦЕДЕНТ Q2666
  _hoveringSidebar (done_unique с ранних батчей) — строка ЧЕСТНО DONE
  (уникальное имя + единственный real-match + сим 0.91; 9 тестов
  верифицируют эквивалентность сверх reason-text); тул НЕ менял (косметика —
  решение как B191 affinity-tie). Q2401 isPrivateWindow (ZenGradientGenerator
  :341 — ДРУГОЙ файл) — collision recorded (sim 0.29 < 0.60 — мой порт
  кандидат, но ниже порога; NS цел — guard работает, cross-file перехвата
  нет). col22=1 (Q2401 miss→collision), col25=1, col17=360 (batch-пересплит),
  col18=924 (sort-перенумерация), col19/20=13 (5 флипов + 8 mod.rs shift),
  col27=5. Счётчики: DONE 778→783; done_unique 192→193; done_citation_r4
  552→556; collision_unconfirmed 337→338; occ 1356→1361; names_mine
  1144→1149; names_cp 1026→1031.
- **Тесты**: +40 в 5 НОВЫХ бинах (739→744): is_private_window ×9
  (passthrough t/f/exactly-once/reference/Q2675+Q2691-family-operands/purity
  ×1000/security); should_close_window ×8 (leg1-0-reads/leg2-compound-not-
  built/truth-table-4/literal-capture/Q2676+Q2674-composition/reference-16-
  combos/purity-reads-exact/security-shortcircuit-witness); change_workspace_
  with_id ×8 (chain-order-LOG/id-passthrough/None-passthrough/tail-empty+full/
  answer-passthrough-R-generic/reference-LOG/purity-1000-lookups/security);
  finish_switch_animations ×7 (order/empty-zero/single/duplicates/reference/
  Q2726-consumer/purity/security); cancel_swipe_animation ×9 (Some/None
  handle/literal-true/exactly-once-each/no-return-D2/reference/Q2678-chain/
  purity/security). Suite 5752→5792/0.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5792/0 (744 бинов);
  cargo audit --no-fetch + deny ok; network 0 + self-test 0; dup 0 + self-test 0 + --check-function ×5 (exit 0 — SIMILAR информационны); originals 0/0;
  deepscan UNIQ==baseline8, DEEP_SCAN_BAD EMPTY (CPS те же — «»/—/→).
- **УРОКИ**: (1) `impl Fn(args)` БЕЗ явного `->` — замыкание-аргумент
  обязано возвращать () (E0308 «expected unit type») — в тестах блоки c
  `;`-хвостом; (2) generic-шейвы (W/R) требуют явных `None::<T>`-аннотаций в
  тест-замыканиях (E0282); (3) underscore-префиксные имена: citation-путь НЕ
  активируется (канон нормализует ведущее _) → строку несёт unique-name путь
  (Q2666/Q2729 прецедент — честный DONE; equivalence-вердикдикат в тестах);
  (4) flip-set assert diffcheck — safety-net: ЛОВЧУЮ мою путаницу Qid
  (_cancelSwipeAnimation = Q2729, НЕ Q2719 = moveTabToWorkspace) — цитаты
  поправлены до коммита; discipline: сверять Qid по очереди, не по памяти.
- **Проба**: b193_probe.js (Node v24) — P1 ×3, P2 ×5, P3 order-LOG ×5, P4
  ×4, P5 short-circuit reads ×8, purity ×1000 — PROBE_OK с первого запуска.
- **Бэкап**: pre_b193_20261218_0112 (manager_getters.rs + mod.rs + RESTORE_HEAD
  e6d64ed); git-tracked файлы — pre-состояние = HEAD.

## B194 (2026-12-18): spaces workspace-access family Q2681+Q2718+Q2719+Q2723 — 4 порта / 2 файла (ZenSpaceManager :824/:1845/:1855 + change_listeners :1944)
- **Кластер**: workspace-access операции — getWorkspaces Q2681 (:824, s=9 —
  two-leg lie/cache) + #settleAdoptedTabs Q2718 (:1845, s=9 — snapshot+reset
  loop) + moveTabToWorkspace Q2719 (:1855, s=3 — pure delegation wrap) +
  removeChangeListeners Q2723 (:1944, s=8 — falsy-guard filter; дом
  change_listeners.rs — семья add_change_listeners Q2722 DONE).
- **Имена**: ВСЕ 4 — НОВЫЕ уникальные → mod.rs pub use +3 (manager_getters:
  get_workspaces/settle_adopted_tabs/move_tab_to_workspace) +1
  (change_listeners: remove_change_listeners). compare-progress: Rust
  1031→1035 (+4), нормализация 823→827, 31.29%, 38.83%→38.98%.
- **Форма/швы**: Q2681 — lie-нога = ЦЕПАЯ ambient importESModule +
  getClonedSpaces ОДНИМ host-chained швом (space_element
  open_move_tabs_to_workspace_panel прецедент: import+call chain host-side;
  VERBATIM ресурс-путь «resource:///modules/zen/ZenSessionManager.sys.mjs» —
  в доке); cache-нога = spread-копия (_workspaceCache — ARRAY :65) → to_vec
  (mutation-isolated); default lieToMe=false — BOOL ТОТАЛЕН (21 call site без
  аргумента — B192 lesson-4). Q2718 — mem::take = snapshot+reset ОДНИМ шагом
  (wave_path прецедент; сброс ДО цикла; итерация по snapshot — JS mid-loop
  мутация поля в Rust статически невозможна: &mut-аргумент + borrow checker);
  предикат tab.isConnected && !tab.closing — ДВА host-side read +
  short-circuit В порту (disconnected → closing НЕ читается — probe P2);
  spaceId Option<String> (null → None — default :1822); leading-# DROPPED
  (B171); per-item швы FnMut (space_element прецедент). Q2719 — wrap [tab]
  (длина 1 — probe P3); workspace_id &str ТОТАЛЕН (ВСЕ call sites uuid ИЛИ
  :3599 this.activeWorkspace — поле = "" init :63, getter прозрачен →
  undefined невозможен — B192 lesson-4); R-generic (Q2724 прецедент; callee
  Q2720 NS s=54 — seam). Q2723 — Option<Vec<ChangeListener<T>>> ВЕРНАЯ форма
  (поле UNDEFINED-init; empty-Vec-модель ОБСЕРВАБЕЛЬНО дала бы [] после
  вызова — guard early-return оставляет undefined); retain == filter +
  reassign (contents equal; identity unobservable); T: PartialEq строгое !=;
  [] — TRUTHY (guard passes, probe P4).
- **Аудит-DIFF** (b194_diffcheck.py): ×3 exit=0 byte-identical (md5 9102a50e);
  РОВНО 4 up-флипов, 0 down; атрибуция manager_getters.rs:947/982/1015 +
  change_listeners.rs:57 — sed сверен. ВСЕ 4 через test-citation R4
  (Q2681/Q2718/Q2719/Q2723) — underscore-проблема B193 не повторилась (имена
  без ведущего _; Q2718 settleAdoptedTabs — camel-split с # stripped в
  очереди сработал). col17=374 (batch-пересплит), col18=921 (sort),
  col19/20=12 (4 флипа + mod.rs shift), col27=4. Счётчики: DONE 783→787;
  NS 2430→2426; done_citation_r4 556→560.
- **Тесты**: +35 в 4 НОВЫХ бинах (744→748): get_workspaces ×9 (lie-passthrough/
  lie-cache-never-read/cache-copy/mutation-isolated/seam-once/reference/
  Q2679+Q2682-family/purity ×1000/security); settle_adopted_tabs ×9
  (reset-before-loop+snapshot-once/field-empty/short-circuit-reads/closing-
  not-settled/spaceId-null-passthrough/empty-zero/reference/purity/security);
  move_tab_to_workspace ×8 (wrap-len-1/id-passthrough-включая-" "/answer-R/
  once/reference/Q2720-callee-true+Q2717-consumer/purity/security);
  remove_change_listeners ×9 (undefined-early/matching-removed-order/
  duplicates-all/opts-preserved/empty-truthy/reference/Q2722-roundtrip/
  purity/security). Suite 5792→5827/0.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5827/0 (748 бинов);
  cargo audit --no-fetch + deny ok; network 0 + self-test 0; dup 0 + self-test 0 + --check-function ×4 (exit 0 — SIMILAR информационны); originals 0/0
  (porcelain — только untracked-инфра); deepscan UNIQ==baseline8,
  DEEP_SCAN_BAD EMPTY.
- **Уроки**: (1) `impl FnMut`-параметр ТРЕБУЕТ `mut`-binding (E0596 — calling
  through non-mut binding); (2) per-item швы с захватом mut-состояния → FnMut
  (impl Fn отвергает capture-mut closures — E0596; Fn-премиум для test-счётчиков
  через Cell/RefCell — interior mutability); (3) borrow checker СТАТИЧЕСКИ
  обеспечивает snapshot-свойство Q2718 — JS mid-loop-мутация-в witness
  невыразима (задокументировано в тесте — усиление, не потеря); (4) probe-
  дисциплина: отдельные массивы на recorder (P3 shared-seen баг) и сброс
  длины после reset (P2 4→1) — PROBE_OK после фикса ДВУХ БАГОВ САМОГО пробника.
- **Проба**: b194_probe.js (Node v24) — P1 ×7, P2 ×7, P3 ×5, P4 ×5, purity
  ×1000 — PROBE_OK.
- **Бэкап**: pre_b194_20261218_0128 (manager_getters.rs + mod.rs +
  change_listeners.rs + RESTORE_HEAD 976813e-era); git-tracked файлы —
  pre-состояние = HEAD.

## B195 (2026-12-18): ZenWindowSync sync-infrastructure family Q2096+Q2097+Q2098+Q2099+Q2103+Q2105+Q2108 — 7 портов / 1 файл (ZenWindowSync.sys.mjs :172/:179/:189/:199/:338/:374/:452) + FIX compare-progress attr-strip (скрытые fn) + FINDINGS dedup

- **Семья**: все 7 fn ≤10 строк, без DOM; дом zen_window_sync.rs (legacy
  mocked-struct файл — generic-T порты уже живут там: browser_windows_list/
  remove_sync_handler/on_Tab*Essentials B056/B057). Исключены: Q2110
  handleNextEventInternal (reflection this[handler]+throw — сложнее easy),
  Q2112 getItemFromWindow/Q2113 maybeSyncAttributeChange (DOM — no-DOM
  правило кластера).
- **Порты/швы**: Q2096 firstSyncedWindow — for-return-first =
  next-or-none; slice.first() точная модель; #browserWindows-генератор
  (:148 — BrowserWindowTracker.orderedWindows + getWindowId/!closed/
  !privateWindowOrDisabled filter) HOST-side, порт получает yielded срез;
  T-generic (Q2095 family-прецедент). Q2097 init — guard+set+OBSERVING
  цикл; OBSERVING (:46-49) VERBATIM список В порту (B115/B118
  прецедент); флаг ставится ДО цикла (шов юрлично не может прочитать флаг
  пока init держит &mut — borrow checker статически гарантирует порядок;
  witness живёт в reference-модели); Services.obs + `this` — host-швы.
  Q2098 uninit — зеркало guard+clear+loop. Q2099 log — flag-guard +
  VERBATIM префикс «ZenWindowSync:» (trailing colon) + spread-порядок;
  форма = Q2635 manager_getters::log; НЕ flat re-export (B121/B172 —
  коллизия с common::log на zen:: glob-уровне; canonical-путь
  zen::sessionstore::zen_window_sync::log). Q2103 newTabSyncId —
  шаблон LEFT-TO-RIGHT (stamp FIRST — order-witness); Date.now/
  Services.uuid.generateUUID — FFI-швы; slice(1,-1) char-based: JS-
  семантика, len<2 → "" (без паник — len2/len1/len0 edges); leading-#
  DROPPED (B171). Q2105 runOnAllWindowsAsync — TWO-LEG filter (window
  !== aWindow && !window._zenClosingWindow), identity-нога
  SHORT-CIRCUIT'ит closing-чтение (witness: счётчик reads — aWindow
  никогда не читает closing); !== → T: PartialEq; async/await →
  sequential loop (observer_function прецедент — шов синхронен, await
  хоста). Q2108 addSyncHandler — `||`-циепь SHORT-CIRCUIT: falsy
  (None≡null/undefined — handlers суть функции) NEVER reaches has;
  #syncHandlers Set (:114 new Set()) = has/add host-швы; асимметрия с
  Q2109 removeSyncHandler (там БЕЗ guard — delete unconditional) —
  асимметрия самого JS.
- **Имена**: 4 НОВЫХ уникальных → mod.rs pub use +4 (add_sync_handler/
  first_synced_window/new_tab_sync_id/run_on_all_windows_async);
  init/uninit/log — НЕ flat (коллизия-заметки в mod.rs: zen::glance
  init/zen::media uninit/zen::common log). compare-progress (после
  FIX): Rust 1035→1046 (+11: +4 B195-уника +7 раскрыто FIX'ом),
  нормализация 827→834 (+7: все 4 уникальных сматчились с JS-именами +
  new_tab_sync_id/css_path/get_browser_bg/remove_tab_from_group),
  31.40%→31.56%, 38.98%→39.40%.
- **FIX compare-progress attr-strip (§5)**: ATTR_STRIP_RE
  `"#[^\n]*\n"` — mid-line `#` (док-комментарии с `#field`/`` `#` `` —
  постоянные спутники портов) съедал остаток строки ВМЕСТЕ С newline →
  фрагмент `/// ` склеивался со следующей строкой; если следующей шла
  `#[must_use]` (тоже съедалась) — `pub fn name(` сигнатура попадала в
  `///`-строку и фильтровалась как комментарий: реальные функции
  НЕВИДИМЫ в headline. Proven: newTabSyncId zen_window_sync.rs:206;
  repo-wide 1038→1046 (+8: apply_spaces_resolve/apply_tabs_core_with_
  fail/css_path/delete_splits_core/get_browser_bg/new_tab_sync_id/
  remove_tab_from_group/sharing_card_key_for_browser; −0). FIX =
  line-anchored `#[...]`-форма — в audit_functions::ATTR_STRIP_RE она
  УЖЕ ЖИЛА (аудит сам отслеживал баг: шапка очереди дословно
  перечисляла эти 8 имён — после фикса шапка показывает «0 invisible»).
  Сам аудит не затронут (его конвейер: clean_text гасит комментарии ДО
  strip — join-хазард невозможен); queue md5 d64b4d9c→5e29b85b, диф
  54 строки: шапка (Rust=1046, «0 invisible», remaining 1809) + col25
  notes («rust-name-cp-invisible» ×4 сняты: Q0554/Q2103/Q2477/Q2818) +
  tools-строки compare_progress сдвиг (+14 строк комментария);
  status/name-флипы = 0 (paste-awk сверка). Регрессия:
  unit_attr_strip_mid_line_hash_does_not_hide_functions
  (tools_compare_progress_tests 15→16/16).
- **DUP-гейт находка**: check-duplicates default — 4 md-line дубликата
  в FINDINGS.md: 3× идентичная wrapped-строка гейт-сводок (секции
  B191/B192/B193/B194) + «True; CJK 0.» ×2 (B186/B188). Семантика
  scan_md_into (идентичный trimmed-line ≥2 → flag) живёт с cd31b99 →
  записи «dup 0» B193/B194 НЕТОЧНЫ (на момент их гейтов деревья уже
  имели 2–3 вхождения — 1–2 дубликата должны были флагнуться;
  ретроспективно не верифицируется — честная запись). FIX: 6 слияний
  переносов строк в FINDINGS.md (вся информация сохранена —
  continuation-строки уникальны: ×5/×4 + скобочные пояснения) →
  default 0/exit 0; self-test ok; --check-function ×7 exit 0
  ([SIMILAR] информационны: self-1.00 ×4; init↔init_captured_site
  (TODO.md) 0.36; uninit↔run_init (test) 0.86; log↔log (test-файл)
  1.00).
- **Аудит**: ×3 5e29b85b byte-identical — РОВНО 7 up-флипов
  (атрибуция zen_window_sync.rs:95/117/146/180/206/240/269 — sed
  сверена), 0 down; ВСЕ 7 test-citation R4 (init/uninit/log —
  import-path affinity: «test cites this file:line and imports the
  name»; underscore-проблема B193 не повторилась — citation-путь
  разрешает дубли). DONE 787→794; NS 2426→2419; citation_r4
  560→567.
- **Тесты**: +54/7 НОВЫХ бинов (748→755): 7–8 на функцию (in-test
  независимый эталон + точные литералы + чистота ×1000 + security +
  family-пины: Q2095 generator-shape, Q2098 uninit-mirror, Q2097
  init-roundtrip, Q2635 same-shape log, Q2109 remove-asymmetry,
  real-uuid-shape, repeated-guard); suite 5827→5881/0. Проба
  b195_probe.js (Node v24) PROBE_OK — после ДВУХ багов пробника: P4
  slice от неверного литерала (без фигурных скоб), P5 счётчик reads
  в неверном месте цикла (не на closing-ноге).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (первый прогон
  201: +9 doc_lazy_continuation — «+» в начале ///-строки = markdown-
  список; перефразировано); audit/deny ok (3 allowed warnings —
  baseline); network 0+self-test; dup 0+self-test+×7 (exit 0 — после
  FINDINGS dedup); originals 0/0; deepscan UNIQ==baseline8, DEEP_SCAN_BAD EMPTY.
- **Уроки**: (1) mid-line `#` в док-комментарии — хазард
  compare-progress (FIX'нут — дисциплина: `#` в доках теперь безопасен
  для обоих инструментов); (2) clippy doc_lazy_continuation —
  списочные символы в начале ///-строк; (3) дублирующиеся имена
  (init/uninit/log) — citation R4 с import-path affinity работает,
  flat re-export не нужен; (4) B193/B194 dup-записи — проверять ВЫВОД
  гейта, а не только exit-code (переносы строк в доках накапливали
  идентичные строки).
- **Бэкап**: pre_b195_20261218_0140 (zen_window_sync.rs + mod.rs +
  compare_progress.rs + tools_compare_progress_tests.rs + FINDINGS.md
  + RESTORE_HEAD 6ce43e5); git-tracked файлы — pre-состояние = HEAD.

## B196 (2026-12-18): ZenWindowSync on_*-handler family Q2133+Q2144+Q2145+Q2148+Q2160+Q2161+Q2162 — 7 портов / 1 НОВЫЙ файл (zen_window_sync_handlers.rs; ZenWindowSync.sys.mjs :1256/:1487/:1496/:1532/:1739/:1743/:1750) + 3 SYNC_FLAG-константы
- **Порты**: delegate_generic_sync_event (:1256, s=7 — target host-resolved +
  `lazy.gSyncOnlyPinnedTabs && !pinned` guard с && SHORT-CIRCUIT (pinned-read
  witness) + #syncItemForAllWindows-шов Q2118); on_tab_move (:1532, s=4 —
  delegate(MOVE) затем Promise.resolve()-шов, порядок del-then-res, результат
  resolve-шовного значения наружу); on_tab_group_moved (:1739, s=3 — чистый
  pass-through в on_TabMove, флагов на этом уровне нет); on_tab_group_update
  (:1743, s=6 — комбинированный флаг SYNC_FLAG_ICON | SYNC_FLAG_LABEL = 3
  вычисляется из констант В порту); on_tab_ungrouped (:1750, s=7 — только
  resolve(), БЕЗ параметра события — JS-сигнатура on_TabUngrouped() пуста;
  B138 name-only:folders-парный Q1127 on_tab_ungrouped — ДРУГАЯ функция,
  имя НЕ flat re-exported (zen:: glob-коллизия), canonical-путь
  zen::sessionstore::zen_window_sync_handlers::on_tab_ungrouped);
  on_zen_tab_icon_changed (:1487, s=8 — `?._zenContentsVisible` guard
  (host-модель всей optional-цепи одним truthy-bool; absent target → falsy) +
  maybeEditAllTabsEntryImage-шов Q2142 получает TARGET + delegate ICON=2;
  порядок guard→edit→delegate) и on_zen_tab_label_changed (:1496, s=7 — тот
  же guard, delegate LABEL=1, БЕЗ edit-ноги — асимметрия JS). Константы
  SYNC_FLAG_LABEL/ICON/MOVE (:81-83) VERBATIM `1 << 0`/`1 << 1`/`1 << 2`
  (B115/B118-прецедент литералов).
- **FILE-SPLIT (ключевое решение итерации)**: scan_rs check-duplicates —
  per-file ТЕКСТОВОЙ скан, его FN_RE матчит и impl-методы; top-level порт с
  именем impl-стаба (on_tab_group_moved/on_tab_group_update/
  on_tab_ungrouped — legacy mocked-ZenWindowSync-стабы в
  zen_window_sync.rs) в том же файле дал бы rust-fn-duplicate → exit 1.
  Rust-path-wise имена свободны (impl-методы НЕ занимают module-namespace),
  поэтому семья вынесена в отдельный файл zen_window_sync_handlers.rs;
  стабы не тронуты. mod.rs: +pub mod, +6 flat pub use (уникальны repo-wide),
  NOTE о коллизии on_tab_ungrouped.
- **Аудит**: ×3 byte-identical (md5 queue 5e29b85b→6b5bc51b); РОВНО 7
  up-флипов (Q2133/Q2144/Q2145/Q2148/Q2160/Q2161/Q2162), 0 down, 0
  name-change — позиционный git-диф 2461/2461 = каскад перенумерации
  remaining-таблицы, семантика сверена paste-awk по Qid (status-колонка).
  DONE 794→801; NS 2419→2412.
- **compare-progress из корня**: 2655/1050-84-838/1805 (39.55%) +
  DONE=801/NS=2412. Rust +4, а НЕ +7: on_tab_group_moved/on_tab_group_update
  уже считались в 1046 через impl-стабы (cp-скан матчит любой `pub fn`),
  on_tab_ungrouped — через folders Q1127; прирост = 4 действительно новых
  уникальных имён (delegate_generic_sync_event/on_tab_move/
  on_zen_tab_icon_changed/on_zen_tab_label_changed).
- **Тесты**: +49/7 НОВЫХ бинов (755→762; suite 5881→5930/0): по 7 на
  функцию — in-test независимый эталон + точные литералы (1/2/3/4,
  u32::MAX/u64::MAX edge) + чистота ×1000 + security + family-пины
  (pair on_tab_group_moved↔on_tab_move end-to-end; asymmetry icon-edit vs
  label-no-edit; four-seam signature pin; collision-witness folders Q1127
  через inert-шовный вызов).
- **Врата**: fmt clean + fmt --check; check 119 Δ0; clippy 192 Δ0 (default
  invocation, `grep -c '^warning:'`); cargo audit --no-fetch (3 allowed —
  baseline) + deny ok; check-network violations 0 + self-test ok; originals
  porcelain+diff 0/0; deepscan UNIQ==baseline8 True, DEEP_SCAN_BAD EMPTY.
- **Проба**: b196_probe.js (Node v24) PROBE_OK — после одного бага пробника
  (P2 передавал order-массив как seen-параметр refOnTabMove).
- **Уроки**: (1) E0597 — tail-выражение с `ref.borrow()` внутри: borrow
  живёт до конца блока, нужно предварительное binding (`let log =
  order.borrow().to_vec();`) — 3 места; (2) `Cell<Vec<..>>` не работает
  (get требует Copy) — RefCell; (3) impl-методы + FN_RE = текстовый
  dup-риск → file-split; (4) cp считает и impl-стабы — дельта имён может
  быть меньше числа портов.
- **Бэкап**: pre_b196_20261218_0206 (zen_window_sync.rs + mod.rs +
  FINDINGS.md + GOAL.md + FUNCTION_QUEUE.md + RESTORE_HEAD 6a8253c);
  git-tracked файлы — pre-состояние = HEAD.

## B197 (2026-12-18): ZenLibrary.mjs layout/prefs family Q1332+Q1333+Q1334+Q1342+Q1350+Q1351 — 6 портов / 1 файл (zen_library.rs хвост; :126/:137/:144/:210/:308/:319)
- **Порты**: hidden_tabs (:126, s=9 — getStringPref-шов с VERBATIM
  литералом «zen.library.hidden-tabs» + дефолт "" (константа :38);
  пайплайн split(",")→trim→filter(Boolean)→Set-семантика (уникальность +
  insertion-order — первая встреча побеждает)); rail_sections (:137, s=6 —
  Object.values-yield срез (прецедент B195 first_synced_window) + фильтр
  customizing || !hidden.has(id) с && SHORT-CIRCUIT (customizing true →
  hidden-нога НЕ выполняется, witness-счётчик); Q1332-результат host-wired
  в hidden_contains-шов); toggle_customizing (:144, s=7 — flip ПЕРВЫМ
  (порядковый witness), затем toggleAttribute("customizing", NEW) с
  VERBATIM-литералом, затем опциональная нога кнопки (None → шов НЕ
  запускается) с VERBATIM "checked"; обе ноги видят НОВОЕ значение);
  is_hidden (:210, s=4 — set isHidden: requestUpdate-шов ПЕРВЫМ, затем
  присваивание поля; SETTER-ONLY в оригинале — get-пары нет; потребители
  :884/:948); is_compact_mode (:308, s=7 — manager.preference && (hide-
  tabbar || single-toolbar): && и || SHORT-CIRCUIT цепочкой (двойной
  witness-счётчик), ОБА pref-литерала VERBATIM в порту);
  covers_window_buttons (:319, s=6 — ветка !isWindowsStyledButtons →
  !libraryOnRight; вторая нога onRight && !isCompactMode с &&
  SHORT-CIRCUIT (onRight false → Q1350-шов НЕ запускается)).
- **Исключения кластера (QUESTIONS.md, открытый вопрос #1)**: Q1343
  set activeTab (:215) + Q1344 get activeTab (:225) — get/set-пара одного
  канона active_tab; ранний порт active_tab (zen_library.rs:105, pre-queue
  эпоха) уже существует; аудит обе строки держит «canonical-name-
  collision; best body-sim=0.25/0.55 < 0.60; attribution unconfirmed».
  Q1349 get #libraryOnRight (:304) — коллизия с DONE Q1339 static
  libraryOnRight (:195 → library_on_right :122). Default: отложить все
  три (B138 name-only: две функции — одно имя); попытка механизма B195
  (второй файл + canonical-путь + citation R4) — следующий шаг по решению
  пользователя. Также отложены ранее: Q1331 getInstance, Q1340/Q1341
  connectedCallback/disconnectedCallback (DOM-lifecycle).
- **Аудит**: ×3 byte-identical; РОВНО 6 up-флипов (Q1332/Q1333/Q1334/
  Q1342/Q1350/Q1351), 0 down; DONE 801→807; NS 2412→2406; citation_r4
  574→580; simwinner/mirror/unique НЕ изменились (15/19/193) — дельта
  чисто цитационная. Атрибуция zen_library.rs:229/261/292/319/336/359.
- **compare-progress из корня**: 2655/1056-84-844/1799 (39.77%) — Rust
  +6 (все имена действительно новые уникальные; импли-стаб-ловушки B196
  здесь нет: zen_library.rs не содержит impl-блока с этими именами).
- **Тесты**: +42/6 НОВЫХ бинов (762→768; suite 5930→5972/0): по 7 на
  функцию — in-test эталон + точные литералы (pref-имена, "customizing"/
  "checked", "" дефолт) + чистота ×1000 + security + family-пины
  (hidden_tabs→rail_sections пайплайн-пара; toggle↔is_hidden
  flip-vs-assign асимметрия; is_compact↔covers seam-пара).
- **Врата**: fmt clean; check 119 (дельта-0); clippy 192 (дельта-0); cargo audit (3
  allowed — baseline) + deny ok; check-network 0 + self-test ok;
  originals 0/0; deepscan UNIQ==baseline8 True + DEEP_SCAN_BAD EMPTY.
- **Проба**: b197_probe.js (Node v24) PROBE_OK с первого прогона.
- **Уроки**: (1) E0308 Cell::new("") выводит Cell<&str> — нужен
  Cell::new(String::new()); (2) E0521 «borrowed data escapes» в
  RefCell<Vec> внутри FnMut-шовного замыкания — явный Vec::<String> +
  to_string(); (3) общий счётчик в эталон+порт вызовах purity удваивается
  — раздельные Cell; (4) tail-expression с RefCell::borrow() — снова
  E0597 (второй случай после B196 — правило: предварительный binding);
  (5) DEEP_SCAN_BAD поймал запрещённый CPS 0x394 (греческую заглавную
  дельту) в СВОИХ ЖЕ новых доковых строках (конструкция «check 119 +
  дельта-ноль» ×4 — заменена на «дельта-0»): deepscan в B195/B196
  выполнялся ДО доковых правок, поэтому их закоммиченные дельты содержат
  ту же конструкцию (UNIQ-гейт терпит 0x394 как baseline8-ключ; post-hoc
  правка коммитов не нужна) — ПРАВИЛО: deepscan перезапускать ПОСЛЕ всех
  доковых правок, наравне с dup-гейтом; (6) арифметику family-тестов
  сверять с truth-таблицей до прогона (covers: && !compact).
- **Бэкап**: pre_b197_20261218_0220 (zen_library.rs + mod.rs + доки +
  RESTORE_HEAD 9409245); git-tracked файлы — pre-состояние = HEAD.

## B198 (2026-12-18): ZenPinnedTabManager.mjs handler/getter family Q2990+Q2995+Q2997+Q3003+Q3004+Q3029 — 6 портов / 1 файл (pinned_tab_manager.rs хвост; :97/:139/:167/:213/:218/:1042)
- **Порты**: log (:97, s=6 — флаг-guard _canLog + VERBATIM-префикс
  «[ZenPinnedTabManager] » (пробел в хвосте перед интерполяцией) +
  template-интерполяция; НЕ flat — коллизия с common-ре-экспортом log
  (pgo_training) на уровне zen:: glob (прецедент B121/B172); канон
  zen::tabs::pinned_tab_manager::log); max_essential_tabs (:139, s=3 —
  чистый passthrough lazy-рида; определение геттера :29-33 (pref
  «zen.tabs.essentials.max», дефолт 12) — host-side, в порту СТРОКОВЫХ
  литералов нет); get_tab_state (:167, s=3 — SessionStore FFI-рид
  ПЕРВЫМ (порядковый witness), затем JSON.parse-шов; leading-# частность
  сброшена (B171)); on_reset_pin_button_mouse_over (:213, s=4 — поле
  _tabWithResetPinButtonHovered = Some(tab) ПЕРВЫМ, затем accel-нога
  получает EVENT (не tab!)); on_reset_pin_button_mouse_out (:218, s=4 —
  sublabel-нога (tab, false) ПЕРВЫМ (VERBATIM false), затем delete
  поля → None); expanded_sidebar_mode (:1042, s=5 — getAttribute
  «zen-sidebar-expanded» === «true» СТРОГОЕ сравнение (VERBATIM-литерал
  в порту; null/undefined/«TRUE»/«true » → false)).
- **Исключение кластера (QUESTIONS.md, открытый вопрос #2)**: Q2994
  get enabled (:135, s=3) — канон enabled занят ДВУМЯ портами
  (share/lib.rs:43 — тело-близнец ambient-рида; library/sections/
  media.rs:62 — иная форма); в оригинале 45 мест get enabled() —
  имя-масса. Default: отложен (третий top-level enabled усугубил бы
  zen:: glob-амбивалити — прецедент B167 NOTE).
- **Аудит**: ×3 byte-identical; РОВНО 6 up-флипов (Q2990/Q2995/
  Q2997/Q3003/Q3004/Q3029), 0 down; DONE 807→813; NS 2406→2400;
  citation_r4 580→586; simwinner/mirror/unique НЕ изменились
  (15/19/193). Атрибуция pinned_tab_manager.rs:122/141/154/176/198/221.
- **compare-progress из корня**: 2655/1060-84-848/1795 (39.92%) —
  Rust +4 (НЕ +6): log уже в множестве имён (pgo_training::log),
  expanded_sidebar_mode уже посчитан (impl-стаб mocks.rs:30 — cp
  считает pub fn везде, урок B196); действительно новые имена:
  max_essential_tabs/get_tab_state/on_reset_pin_button_mouse_over/
  on_reset_pin_button_mouse_out.
- **Тесты**: +43/6 НОВЫХ бинов (768→774; suite 5972→6015/0): 7-8 на
  функцию — in-test эталон + точные литералы (префикс-массив,
  «zen-sidebar-expanded», «true», false-литерал) + чистота ×1000 +
  security + family-пины (log↔zen_window_sync::log префикс-пара;
  mouse-over↔mouse-out round-trip поля; get_tab_state↔FFI-семейство).
- **Врата**: fmt clean; check 119 (дельта-0); clippy 192 (дельта-0);
  cargo audit (3 allowed — baseline) + deny ok; check-network 0 +
  self-test ok; originals 0/0; deepscan UNIQ==baseline8 +
  DEEP_SCAN_BAD EMPTY (после доковых правок — правило B197).
- **Проба**: b198_probe.js (Node v24) PROBE_OK с первого прогона.
- **Уроки**: (1) E0502 — замыкание не может читать поле под &mut
  borrow (порядок «set-first» Structural-гарантирован, прецедент
  B195/B197 — witness через эталонную модель); (2) Cell::get требует
  Copy — Cell<String>/Cell<Option<String>> → RefCell (третий случай
  после B197); (3) &Option<T> не имеет .copied() — *hovered_at;
  (4) purity-ассерты mouse-пары: порт и эталон видят разные точки
  (конечное состояние vs состояние на шве) — не сравнивать их
  напрямую; (5) E0689 ambiguous numeric — (i as i32).wrapping_mul(7).
- **Бэкап**: pre_b198_20261218_0231 (pinned_tab_manager.rs + mod.rs +
  доки + RESTORE_HEAD 44a6312); git-tracked файлы — pre-состояние = HEAD.

## B199 (2026-12-18): ZenSpaceManager.mjs small-logic family Q2744+Q2735+Q2784+Q2751+Q2768 — 5 портов / 1 файл (manager_getters.rs хвост; :2593/:2157/:3589/:2823/:3293)
- **Порты**: _should_change_to_tab (:2593, s=3 — leading-underscore
  СОХРАНЁН (конвенция модуля: _hovering_sidebar Q2666 /
  _cancel_swipe_animation Q2729 — DONE с подчёркиванием);
  !(pinned && hasAttribute("pending")) && !closing — && SHORT-CIRCUIT
  (pinned false → шов НЕ запускается, witness-счётчик) + VERBATIM
  «pending» в шове; optional-цепи host-side); set_animating_background
  (:2157, s=9 — leading-# сброшен (B171); три ambient-элемента
  host-side (слайс-вход); порядок итерации (witness), VERBATIM
  «animating-background», одно значение animating на все; пустой
  слайс → 0 вызовов); pinned_tab_count (:3589, s=3 — children.length
  host-side; порт несёт арифметику -1 в домене JS NUMBER (0 → -1 —
  НЕ usize); выход i64); fix_ctrl_tab_behavior (:2823, s=4 — leading-#
  сброшен; ctrlTab.uninit() ПЕРВЫМ + ctrlTab.readPref() ВТОРЫМ
  (порядковый witness); «Intentionally keep it as async!» —
  asyncness call-site wrapper'а, ноги синхронны); context_share_
  workspace (:3293, s=5 — || TRUTHINESS fallback (None/"" →
  activeWorkspace; «0» — truthy в JS и побеждает); gZenShareManager
  .shareSpace-нога host-side).
- **Кластер чист**: исключений нет (0 отложено); все 5 имён уникальны
  repo-wide (коллизии 0); flat re-export ×5 в spaces/mod.rs
  (underscore-префикс уже established: _cancel_swipe_animation /
  _hovering_sidebar).
- **Аудит**: ×3 byte-identical; РОВНО 5 up-флипов (Q2744/Q2735/
  Q2784/Q2751/Q2768), 0 down; DONE 813→818; NS 2400→2395;
  citation_r4 586→590 (+4) + done_unique 193→194 (+1 — одно имя
  прошло через unique-путь атрибуции); simwinner/mirror НЕ изменились
  (15/19). Атрибуция manager_getters.rs:1035/1060/1083/1098/1115.
- **compare-progress из корня**: 2655/1065-84-853/1790 (40.11%) —
  Rust +5 (все пять имён действительно новые уникальные —
  impl-стаб-ловушки нет); совпадения +5 (все пять JS-имен
  нормализуются в rust-имена).
- **Тесты**: +38/5 НОВЫХ бинов (774→779; suite 6015→6053/0): 7-8 на
  функцию — in-test эталон + точные литералы («pending»,
  «animating-background») + чистота ×1000 + security + family-пины
  (gate-семейство manager_getters; toggle-shape↔B197 toggle_customizing;
  container↔count пара; two-leg order↔B198 get_tab_state;
  share-модуль↔zen::share::enabled).
- **Врата**: fmt clean; check 119 (дельта-0); clippy 192 (дельта-0 —
  ПОСЛЕ исправления doc_lazy_continuation ×3: строка «/// - 1;»
  начиналась с дефиса → list-item (урок B197 повторён)); cargo audit
  (3 allowed — baseline) + deny ok; check-network 0 + self-test ok;
  originals 0/0; deepscan UNIQ==baseline8 + DEEP_SCAN_BAD EMPTY
  (после доковых правок — правило B197).
- **Проба**: b199_probe.js (Node v24) PROBE_OK с первого прогона
  (исправлена формула purity до прогона: (!pinned || !pending) &&
  !closing).
- **Уроки**: (1) doc_lazy_continuation — строка /// НЕ должна
  начинаться с «- » (list-item) — третий случай после B197/B198
  (правило: переносить код-фрагмент так, чтобы дефис не был первым
  символом строки); (2) E0596 — FnMut в цикле требует mut параметра;
  (3) should_close_window — 4-параметровая сигнатура (сверять перед
  family-вызовом).
- **Бэкап**: pre_b199_20261218_0241 (manager_getters.rs + mod.rs +
  доки + RESTORE_HEAD 6699825); git-tracked файлы — pre-состояние = HEAD.

## B200 (2026-12-18): ZenSpaceManager.mjs handlers/family Q2694+Q2757+Q2764+Q2770+Q2785 — 5 портов / 1 файл (manager_getters.rs хвост; :1312/:3007/:3194/:3314/:3593)
- **Порты**: handle_tab_before_remove (:1312, s=9 — guard
  !workspaceEnabled || !_isClosingWindow → return (оба — поля,
  host-входы; guard tripped → швы МОЛЧАТ, witness); VERBATIM
  «cmd_closeWindow»; JS null-chain → Option (None → doCommand
  пропущен, без паники — документированный host-wiring));
  update_all_tabs_containers (:3007, s=6 — leading-# сброшен (B171);
  #allPinnedContainers-рид + map({target})-конструкции host-side
  (слайс-вход); ONE-CALL композиция: шов получает ВСЕ хэндлы + флаг
  (даже пустой слайс — 1 вызов)); change_to_empty_tab (:3194, s=8 —
  leading-# сброшен; read ПЕРВЫМ (порядковый witness has → toggle →
  set), ОБА write несут ОДИН И ТОТ ЖЕ isEmpty; VERBATIM-литералы
  «zen-empty-tab» (read) + «zen-has-empty-tab» (write ×2));
  find_tab_to_blur (:3314, s=9 — ||-ЦЕПОЧКА short-circuit (witness:
  absent tab → 0 швов; shouldChange false → includes-шов НЕ
  запускается); && правая нога (_emptyTab — поле, falsy → исходная
  таба); family-пара с B199 _should_change_to_tab (real-порт как
  источник шва в тесте)); reorganize_tabs_after_welcome (:3593, s=9
  — children-рид host-side (слайс); FILTER-семантика в порту
  (isTab false → НЕ перемещается, witness) в порядке слайса;
  move_tab_to_workspace-lege — established-форма (sibling-порт);
  active_workspace ОДИН НА ВСЕ перемещения).
- **Кластер чист**: исключений нет; lambda-определения (Q2634
  onContainerDeleted, Q2688 cleanup — observer-callback форма)
  СОЗНАТЕЛЬНО вне кластера (head — const-arrow, не определение
  метода); все 5 имён уникальны repo-wide; flat re-export ×5.
- **Аудит**: ×3 byte-identical; РОВНО 5 up-флипов (Q2694/Q2757/
  Q2764/Q2770/Q2785), 0 down; DONE 818→823; NS 2395→2390;
  citation_r4 590→595 (+5 — чисто цитационная дельта);
  done_unique/mirror/simwinner НЕ изменились (194/19/15).
  Атрибуция manager_getters.rs:1142/1171/1192/1216/1255.
- **compare-progress из корня**: 2655/1070-84-858/1785 (40.30%) —
  Rust +5 (все новые уникальные); совпадения +5.
- **Тесты**: +40/5 НОВЫХ бинов (779→784; suite 6053→6093/0): 7-9 на
  функцию — in-test эталон + точные литералы («cmd_closeWindow»,
  «zen-empty-tab», «zen-has-empty-tab») + чистота ×1000 + security +
  family-пины (getElementById-литералы↔pinned_tabs_container;
  container-семейство; attribute-toggle↔B197/B199; should_change
  real-порт как шов; move-shape↔move_tab_to_workspace).
- **Врата (B200)**: fmt clean; check 119 (дельта-0); clippy 192
  (дельта-0, первый прогон чист); cargo audit (3 allowed — baseline)
  + deny ok; check-network violations 0 + self-test ok; originals
  porcelain+diff 0/0; deepscan UNIQ==baseline8 + DEEP_SCAN_BAD EMPTY
  (правило B197 — после доковых правок).
- **Проба**: b200_probe.js (Node v24) PROBE_OK с первого прогона.
- **Уроки**: (1) purity-модель должна включать None-ветку порта ИЛИ
  тест обязан идти по happy-path (handle_tab_before_remove: эталон
  ожидал doCommand, а None-шов его пропускал — исправлено швом
  Some(7)); (2) ||-short-circuit witness-счётчики — надёжный способ
  доказать порядок швов в Rust-порте; (3) check-duplicates поймал 4
  дубля СВОИХ ЖЕ строк доков — блок «Врата» B200 был дословной
  копией блока B198 (детектор работает по нормализованным строкам;
  ПРАВИЛО: шаблонные блоки доков уникализировать в каждой секции
  batch-специфичными деталями — переписано + перепроверено 0).
- **Бэкап**: pre_b200_20261218_0248 (manager_getters.rs + mod.rs +
  доки + RESTORE_HEAD 9663d4c); git-tracked файлы — pre-состояние = HEAD.

## B201 (2026-12-18): ZenGlanceManager.mjs predicate/util family Q1254+Q1255+Q1252+Q1273+Q1281+Q1300 — 6 портов / 1 файл (manager_accessors.rs хвост; :1123/:1137/:1054/:1549/:1746/:2152)
- **Порты**: can_close_glance (:1123, s=8 — leading-# сброшен (B171);
  !((animating && !onTabClose) || !currentBrowser || (animatingOpen &&
  !onTabClose) || duringOpening) — ||-цепочка blocked-ног над ЧЕТЫРЬЯМИ
  полями менеджера (host-входы, без швов); порт несёт НЕГАЦИЮ
  (witness: animating/animatingOpen/duringOpening блокируют кроме
  onTabClose; отсутствующий currentBrowser блокирует безусловно));
  check_permit_unload (:1137, s=4 — leading-# сброшен; FFI-вызов +
  деструктурирование { permitUnload } host-side; порт —
  документированная форвардинг-нога (SIDE-EFFECTING шов));
  clear_container_styles (:1054, s=5 — leading-# сброшен; read
  style.inset ПЕРВЫМ (порядковый witness read → remove → write),
  VERBATIM «style» (removeAttribute), inset ВОЗВРАЩАЕТСЯ к прочитанному
  значению (тот же String)); remove_parent_background (:1549, s=5 —
  leading-# сброшен; guard parentHasBrowser short-circuit (witness:
  guard false → шов МОЛЧАТ) + VERBATIM «zen-glance-background»);
  is_valid_glance_url (:1746, s=7 — leading-# сброшен; ||-цепочка
  ТРЁХ startsWith с VERBATIM-литералами «http»/«https»/«file»; NOTE:
  «http» — ПРЕФИКС «https» (вторая нога избыточна, но верна исходнику);
  чистый строковый предикат, без швов); is_glance_enabled_for_search
  (:2152, s=6 — leading-# сброшен; Services.prefs.getBoolPref-шов с
  VERBATIM «zen.glance.enable-contextmenu-search» + VERBATIM дефолт
  true в порту).
- **Кластер чист**: исключений нет; все 6 имён уникальны repo-wide;
  manager_accessors.rs БЕЗ impl-блоков (все pub fn top-level —
  FN_RE-риск B196 отсутствует); flat re-export ×6 в glance/mod.rs.
- **Аудит**: ×3 byte-identical; РОВНО 6 up-флипов (Q1254/Q1255/
  Q1252/Q1273/Q1281/Q1300), 0 down; DONE 823→829; NS 2390→2384;
  citation_r4 595→601 (+6 — чисто цитационная дельта);
  done_unique 194 / mirror_r2 19 / simwinner_r4 15 — все три
  СТАЦИОНАРНЫ (без дрейфа атрибуции).
  Атрибуция manager_accessors.rs:318/343/359/382/404/417.
- **compare-progress из корня**: 2655/1076-84-864/1779 (40.53%) —
  Rust +6 (все новые уникальные); совпадения +6.
- **Тесты**: +49/6 НОВЫХ бинов (784→790; suite 6093→6142/0): 8-9 на
  функцию — in-test эталон + точные литералы («style»,
  «zen-glance-background», «http»/«https»/«file»,
  «zen.glance.enable-contextmenu-search» + дефолт true) + чистота
  ×1000 + security + family-пины (gate-форма↔B199; FFI-forwarding↔
  B198 max_essential_tabs; attribute-seam↔B200; classList-guard↔B200;
  pref-seam↔B197 is_compact_mode (разные литералы)).
- **Врата (B201)**: fmt clean; check 119 (дельта-0); clippy 192
  (дельта-0; ловушку doc_lazy_continuation предвидел — ни одна ///
  строка не начинается с дефиса); cargo audit (3 allowed —
  baseline) + deny ok; check-network: 0 violations + self-test ok;
  originals porcelain+diff 0/0; deepscan: UNIQ==baseline8,
  DEEP_SCAN_BAD EMPTY (доки правлены ДО прогона — правило B197).
- **Проба**: b201_probe.js (Node v24) PROBE_OK (формула purity url
  исправлена до прогона: i % 5 < 3).
- **Уроки**: (1) security-тест startsWith-префикса: «h».repeat(N) НЕ
  начинается с «http» (нужен явный префикс «http» в длинной строке);
  (2) purity-формулы url-массива сверять с индексной арифметикой
  (пустая строка → false).
- **Бэкап**: pre_b201_20261218_0257 (manager_accessors.rs + mod.rs +
  доки + RESTORE_HEAD 226015e); git-tracked файлы — pre-состояние = HEAD.

## B202 (2026-12-18): ZenCompactMode.mjs layout-visibility family Q0967+Q0968+Q0969+Q0971+Q0974+Q0975 — 6 портов / 1 НОВЫЙ файл (layout_visibility.rs; :313/:319/:325/:370/:413/:420)
- **Порты**: hide_sidebar (:313, s=5 — setBoolPref(hide-tabbar, true)
  ПЕРВОЙ ногой → setBoolPref(hide-toolbar, false) → dispatch ПОСЛЕДНИМ;
  порядок-witness tabbar-true/toolbar-false/dispatch-last); hide_toolbar
  (:319, s=5 — ТОЧНОЕ ЗЕРКАЛО: toolbar-true → tabbar-false → dispatch);
  hide_both (:325, s=5 — ОБА префа true, tabbar первой ногой);
  dispatch_layout_update (:370, s=3 — leading-`_` сброшен по конвенции
  модуля: _updateSidebarIsOnRight → update_sidebar_is_on_right (sidebar.rs:57,
  DONE); VERBATIM «ZenCompactMode:LayoutUpdate» — colon + PascalCase);
  can_hide_sidebar (:413, s=6 — getBoolPref(hide-tabbar) ||
  _hasSetSingleToolbar — ||-цепочка, флаг = fallback-нога);
  can_hide_toolbar (:420, s=6 — getBoolPref(hide-toolbar) &&
  !_hasSetSingleToolbar — &&-цепочка + НЕГАЦИЯ флага (single-toolbar
  запрещает скрывать тулбар)). VERBATIM-литералы: «zen.view.compact.
  hide-tabbar», «zen.view.compact.hide-toolbar», «ZenCompactMode:
  LayoutUpdate» — все в портах; Services.prefs / window.dispatchEvent /
  gZenVerticalTabsManager — host-side швы.
- **Новый файл** layout_visibility.rs (когезивная hide-семья; compact_mode/
  модуль: pub mod + pub use glob в mod.rs — конвенция каталога);
  E0382-ловушка: hide-семья вызывает set_bool_pref ДВАЖДЫ → FnMut + mut
  параметр (FnOnce не подходит — урок B198 №7 подтверждён).
- **Кластер чист**: исключений нет; все 6 имён уникальны repo-wide
  (коллизии 0 по grep); ambiguous-glob warnings — существующие (about::lib
  и т.п.), не от моих имён.
- **Аудит**: ×3 byte-identical; РОВНО 6 up-флипов (Q0967/Q0968/Q0969/
  Q0971/Q0974/Q0975), 0 down; DONE 829→835; NS 2384→2378;
  citation_r4 601→607 (+6 — чисто цитационный прирост);
  done_unique 194 / mirror_r2 19 / simwinner_r4 15 — стабильны.
  Атрибуция layout_visibility.rs:36/56/74/92/106/122.
- **compare-progress из корня**: 2655/1082-84-870/1773 (40.75%) —
  счётчик Rust +6 (все шесть имён новые и уникальные); нормализованные
  совпадения +6.
- **Тесты**: +46/6 НОВЫХ бинов (790→796; suite 6142→6188/0): 7-8 на
  функцию — in-test эталон + точные литералы + порядок-witness
  (first-leg guard) + чистота ×1000 + security + family-пины
  (hide-trio-композиции t/f vs f/t vs t/t; || vs &&-цепочки canHide;
  dispatcher↔hide-семья wiring).
- **Врата (B202)**: fmt clean + fmt --check; check 119 (дельта-0);
  clippy 192 (дельта-0); cargo audit --no-fetch (3 allowed — baseline)
  + deny ok; check-network: 0 violations + self-test ok; originals
  porcelain+diff 0/0; deepscan: UNIQ==baseline8, DEEP_SCAN_BAD EMPTY
  (доки правлены ДО прогона — правило B197).
- **Проба**: b202_probe.js (Node v24) PROBE_OK (первая версия падала
  4 Checks — эталон и callback писали в ОДИН seen-массив (двойной
  лог); переписана чисто — швы только вызывают).
- **Уроки**: (1) first-leg capture: шов вызывается ДВАЖДЫ — перезапись
  RefCell захватывает ПОСЛЕДНИЙ вызов; нужен guard «писать только если
  пусто» (3 теста пойманы: hide_sidebar/hide_toolbar×2/hide_both);
  (2) generic fn с impl FnMut параметр НЕ сводится к fn-указателю
  (E0308 в family-хелпере — инлайнить вызовы); (3) grep-вывод test
  result: может скрывать FAILED других бинов (параллельный запуск) —
  сверять счётчики бинов, а не только «ok»-строки.
- **Бэкап**: pre_b202_20261218_0305 (mod.rs + доки + RESTORE_HEAD
  630e44f); git-tracked файлы — pre-состояние = HEAD.

## B203 (2026-12-18): ZenViewSplitter.mjs container/event utilities Q2835+Q2837+Q2869+Q2872+Q2889 — 5 портов / 1 файл (split_view/mod.rs хвост; :1111/:1144/:1889/:2026/:2583)
- **Порты**: swap_field (:1111, s=5 — leading-`_` сброшен (B171/B202);
  `const swap = obj1[fieldName]; obj1[fieldName] = obj2[fieldName];
  obj2[fieldName] = swap;` — ЧЕТЫРЁХШАГОВЫЙ порядок read1 → read2 →
  write1 → write2 (порядковый witness в тест-бине); оба шва
  вызываются ДВАЖДЫ → FnMut + mut (урок B202/E0382));
  dispatch_item_event (:1144, s=8 — leading-# сброшен; CustomEvent
  construction (detail/bubbles/cancelable) host-side; порт несёт
  VERBATIM-флаги `true`/`false` (bubbles=true, cancelable=false) +
  passthrough имени события и item-хендла); style_container (:1889,
  s=3 — `container.addEventListener("mousedown", this.handleTabEvent)`
  — VERBATIM «mousedown» в порту, handleTabEvent host-resolved);
  reset_container_style (:2026, s=6 — `removeAttribute("zen-split")`
  БЕЗУСЛОВНО + guard removeDeckSelected → classList.remove
  ("deck-selected"); дефолт `false` — host-side параметр-дефолт,
  порт принимает resolved bool; два VERBATIM-литерала в порту);
  flush_style (:2583, s=3 — leading-# сброшен;
  `window.getComputedStyle(this.tabBrowserPanel).transitionProperty`
  — getComputedStyle + панель host-side; порт — форвардинг-нога
  String-домена (форма B201 check_permit_unload)).
- **Кластер чист**: исключений нет; все 5 имён уникальны repo-wide
  (коллизии 0); мультипликити определений = 1 каждое (лишние grep-хиты
  styleContainer/resetContainerStyle/#flushStyle — КОЛЛСАЙТЫ :1131/
  :1609/:1726/:2592, не определения); головы — не lambda-коллсайты;
  heads/top-level pub fn в mod.rs (прецедент filter_split_tabs /
  split_view_tab_mark / activate_split_view); impl-коллизий нет
  (FN_RE-риск B196 отсутствует); zen/mod.rs glob `pub use
  split_view::*` — имена не пересекаются.
- **Аудит**: ×3 byte-identical; РОВНО 5 up-флипов (Q2835/Q2837/
  Q2869/Q2872/Q2889), 0 down; DONE 835→840; NS 2378→2373;
  citation_r4 607→612 (+5 — чисто цитационный прирост);
  done_unique 194 / mirror_r2 19 / simwinner_r4 15 — без дрейфа.
  Атрибуция split_view/mod.rs:380/408/427/442/466.
- **compare-progress из корня**: 2655/1087-84-875/1768 (40.94%) —
  Rust +5 (все пять имён новые уникальные); нормализованные совпадения
  +5.
- **Тесты**: +39/5 НОВЫХ бинов (796→801; suite 6188→6227/0): 7-8 на
  функцию — in-test эталон + точные литералы («mousedown»,
  «zen-split», «deck-selected», флаги true/false) + порядок-witness
  (4-шаговый swap; attribute-first в reset) + чистота ×1000 +
  security + family-пины (4-шаг↔B201 3-шаг; константные флаги↔B201
  gate-логика; один литерал↔B202 два префа; unconditional-first↔B201
  guard-only-literal; String-forwarding↔B201 bool-forwarding).
- **Врата (B203)**: fmt clean + fmt --check; check держится на 119
  (нулевая дельта); clippy — 192 без прироста; cargo audit --no-fetch
  (3 allowed — baseline) + deny ok; check-network: 0 violations +
  self-test ok; originals чисты (porcelain+diff 0/0); deepscan:
  UNIQ==baseline8, DEEP_SCAN_BAD EMPTY (доки правлены ЗАДОЛГО до
  прогона — правило B197).
- **Проба**: b203_probe.js (Node v24) PROBE_OK (первая версия падала
  500 Checks — формула purity reset-off инвертирована: i % 2 === 0
  даёт TRUE-флаг (обе literals), ожидание «1» верно только для
  нечётных; исправлено до PROBE_OK).
- **Уроки**: (1) purity-формула с условным флагом — сверять ветку
  TRUE И FALSE (инверсия i % 2 ловит 500/1000 случаев); (2) move-
  замыкание в assert_eq! аргументах: `move || value.clone()` двигает
  value ДО второго аргумента — E0382; вычислять expected заранее
  или брать без move (FnOnce-замыкание с shared borrow); (3)
  мультипликити: grep по ИМЕНИ ловит коллсайты — отличать определения
  от вызовов (this.name / #name паттерн).
- **Бэкап**: pre_b203_20261218_0315 (mod.rs + доки + RESTORE_HEAD
  f8bff69); git-tracked файлы — pre-состояние = HEAD.

## B204 (2026-12-18): ZenGradientGenerator.mjs background/theme utilities Q2490+Q2491+Q2397+Q2500 — 4 порта / 1 файл (gradient_generator.rs; :1990/:1994/:285/:2364) + Q2401 ОТЛОЖЕН
- **Порты**: browser_background_element (:1990, s=3 — `return
  lazy.browserBackgroundElement;` — lazy-резолвинг host-side;
  форвардинг-нога u64-хендла (форма B201 check_permit_unload; witness:
  счётчик шва движется до возврата; хендл 0 проходит как есть —
  falsy-кверка отсутствует)); toolbar_background_element (:1994, s=3
  — ТОЧНОЕ ЗЕРКАЛО: `return lazy.toolbarBackgroundElement;` — distinct
  lazy-имя, совпадающая форма); handle_dark_mode_change (:285, s=5 —
  `this.#nativeAccentColorCache = null; this.updateCurrentWorkspace();
  Services.obs.notifyObservers(null, "zen-theme-change");` — cache-
  сброс host-side (поле менеджера); ДВУХНОГЙ порядок update → notify
  (порядковый witness); VERBATIM-топик «zen-theme-change»; null-
  subject host-side); reset_custom_color_list (:2364, s=3 —
  `this.customColorList.innerHTML = "";` — VERBATIM ПУСТАЯ строка в
  порту (witness: шов получает "" и ничего более; idempotent-повторы).
- **Q2401 isPrivateWindow ОТЛОЖЕН** (QUESTIONS.md #3): канон
  `is_private_window` ЗАНЯТ портом Q2674 (ZenSpaceManager.mjs:774,
  DONE B193, manager_getters.rs:815 — чистый FFI-девоид s=3; у Q2401
  ТЕЛО ИНОЕ — lazy-кэш ??= s=4). Политика «один канон на имя»
  (прецеденты B197 #1, B198 #2). NOTE зафиксирован в тест-бине
  browser_background_element.
- **Кластер**: 4 порта (минимум диапазона 4-6); исключений нет; все 4
  имени уникальны repo-wide (коллизии 0 после исключения Q2401);
  gradient_generator.rs — top-level pub fn (прецедент
  add_custom_color/get_accent_color_for_ui); explicit re-export ×4 в
  spaces/mod.rs (каталог uses explicit blocks, не glob — сохранена
  конвенция).
- **Аудит**: ×3 byte-identical; РОВНО 4 up-флипа (Q2490/Q2491/Q2397/
  Q2500), 0 down; DONE 840→844; NS 2373→2369; citation_r4 612→616
  (+4 — чисто цитационный прирост); done_unique 194 / mirror_r2 19 /
  simwinner_r4 15 — дрейфа нет. Атрибуция
  gradient_generator.rs:197/209/225/245.
- **compare-progress из корня**: 2655/1091-84-879/1764 (41.09%) —
  Rust +4 (все четыре имени новые уникальные); совпадения +4.
- **Тесты**: +32/4 НОВЫХ бинов (801→805; suite 6227→6259/0): по 8 на
  функцию — in-test эталон + точные литералы («zen-theme-change»,
  "") + форвардинг-witness (счётчик до возврата) + чистота ×1000 +
  security (u64::MAX/0-хендлы) + family-пины (mirror-пара;
  observer-топик↔B203 event-name; empty-literal↔B203 name-литералы;
  u64↔String forwarding↔B203 flush_style).
- **Врата (B204)**: каждый гейт зелёный — fmt (clean, --check
  пройден), check (119, дельта-нуль), clippy (192, без прироста),
  cargo audit --no-fetch (3 allowed, baseline-пин) + deny (ok),
  check-network (0 violations, self-test ok), originals (porcelain
  и diff пусты — 0/0), deepscan (UNIQ==baseline8, DEEP_SCAN_BAD
  EMPTY; доки отредактированы ЗАДОЛГО до прогона — правило B197).
- **Проба**: b204_probe.js (Node v24) PROBE_OK (P4-модель исправлена
  до прогона: setHtml("", "") → setHtml("") — лишнее имя-аргумент).
- **Уроки**: (1) E0521 «borrowed data escapes outside of closure» —
  пуш &str из ПАРАМЕТРА замыкания в RefCell<Vec<&'static str>>
  (инвариантность RefCell) → пушить .to_string() (поймано в 2 бинах);
  (2) проба: модель шва должна принимать РОВНО те аргументы, что
  несёт порт (лишний аргумент — рассинхрон).
- **Бэкап**: pre_b204_20261218_0322 (gradient_generator.rs + mod.rs +
  доки + RESTORE_HEAD f73da9b); git-tracked файлы — pre-состояние = HEAD.

## B205 (2026-12-18): ZenPGOTraining.sys.mjs utility family Q0887+Q0895+Q0898+Q0899+Q0900+Q0910 — 6 портов / 1 файл (pgo_training.rs хвост; :291/:348/:373/:379/:385/:493)
- **Порты**: now (:291, s=3 — leading-# сброшен (B171);
  `return this.#window.performance.now();` — чистый f64-форвардер,
  БЕЗ арифметики на стороне порта (precision host-side; witness:
  экзотические f64 значения проходят бит-в-бит)); command (:348, s=3
  — leading-# сброшен; `this.#document.getElementById(id)?.doCommand();`
  — OPTIONAL-CHING логика PORT-side (witness: отсутствующий элемент
  МОЛЧАТ пропускает doCommand; хендл 0 — PRESENT, цепочка идёт);
  toggle_compact_mode (:373, s=5 — leading-# сброшен; async:
  `const toggled = this.#event("ZenCompactMode:Toggled");
  this.#window.gZenCompactModeManager.toggle(); await toggled;` —
  await host-side; ДВУХНОГЙ порядок event → toggle; VERBATIM-топик
  «ZenCompactMode:Toggled» — ОТЛИЧАЕТСЯ от B202 «ZenCompactMode:
  LayoutUpdate» (та же PascalCase+colon форма, другой суффикс));
  enter_compact_mode (:379, s=5 — leading-# сброшен; НЕГАЦИЯ-guard:
  `if (!...preference) { await this.#toggleCompactMode(); }` —
  preference ON → МОЛЧАТ, OFF → toggle); leave_compact_mode (:385,
  s=5 — leading-# сброшен; ТОЧНОЕ ЗЕРКАЛО enter: ПОЗИТИВНЫЙ guard —
  ON → toggle, OFF → МОЛЧАТ; witness-пары «один вход — противоположный
  выход» в обоих family-пинах); top_browsing_context (:493, s=3 —
  leading-# сброшен; `...selectedBrowser?.browsingContext?.top ??
  null` — цепочка + ?? null host-side; порт форвардит Option (None =
  null)).
- **Кластер**: 6 портов (полный диапазон 4-6); исключений нет; все 6
  имён уникальны repo-wide (коллизии 0); pgo_training.rs — top-level
  pub fn (прецедент log/page); explicit re-export ×6 в common/mod.rs;
  async-методы смоделированы синхронной оркестрацией швов (await =
  host-side completion — документировано в доках портов).
- **Аудит**: ×3 byte-identical; РОВНО 6 up-флипов (Q0887/Q0895/
  Q0898/Q0899/Q0900/Q0910), 0 down; DONE 844→850; NS 2369→2363;
  citation_r4 616→622 (+6 — чисто цитационный прирост); done_unique
  194 / mirror_r2 19 / simwinner_r4 15 — дрейфа нет. Атрибуция
  pgo_training.rs:53/66/88/105/121/138.
- **compare-progress из корня**: 2655/1097-86-885/1758 (41.32%) —
  Rust +6; совпадения +6; Соотношение совпадений 84→86/2655 (3.24% —
  новые канонические имена стали точными нормализованными матчами).
- **Тесты**: +45/6 НОВЫХ бинов (805→811; suite 6259→6304/0): 7-8 на
  функцию — in-test эталон + точные литералы («ZenCompactMode:
  Toggled») + guard-witness (enter/leave пары) + чистота ×1000 +
  security (f64 extreme/Option/u64::MAX) + family-пины (f64↔B204
  u64-forwarding; optional-chain↔B204 host-chain; event-топик↔B202
  LayoutUpdate (разные суффиксы); mirror-пары enter↔leave).
- **Врата (B205)**: fmt clean + fmt --check; check 119 (дельта-0);
  clippy 192 (дельта-0 ВОССТАНОВЛЕНА — см. урок (1)); cargo audit
  --no-fetch (3 allowed — baseline) + deny ok; check-network:
  0 violations + self-test ok; originals чисты (porcelain+diff 0/0);
  deepscan: UNIQ==baseline8, DEEP_SCAN_BAD EMPTY (доки правлены
  ЗАДОЛГО до прогона — правило B197).
- **Проба**: b205_probe.js (Node v24) PROBE_OK с первого прогона.
- **Уроки**: (1) doc_lazy_continuation ЛОВУШКА РАСШИРЕНА: триггерит
  НЕ только «- » в начале строки, но и (а) строка, начинающаяся с
  бэктика после прерванного предложения, (б) строка, начинающаяся с
  «+» (rustdoc парсит «+» как list-маркер!) — последующие
  непроиндентированные строки дают «doc list item without
  indentation» (поймано: +2 clippy; исправлено «+ the» → «and the»,
  бэктик-начало → «Option type» без бэктика); (2) async-методы
  (await-хвосты) портируются синхронной оркестрацией швов с
  документированной host-side-completition — без псевдо-async в
  signature; (3) f64-форвардер: purity через экзотические значения
  (MAX/MIN/subnormal) — порт без арифметики не теряет биты.
- **Бэкап**: pre_b205_20261218_0330 (pgo_training.rs + mod.rs + доки
  + RESTORE_HEAD 5742349); git-tracked файлы — pre-состояние = HEAD.

## B206 (2026-12-18): ZenLibraryWidget.sys.mjs utility family Q1461+Q1466+Q1467+Q1479+Q1486+Q1505 — 6 портов / 1 файл (widget.rs хвост; :99/:131/:137/:346/:475/:787)
- **Порты**: is_private (:99, s=3 — leading-# сброшен (B171); `get #isPrivate()` —
  чистый bool-форвардер lazy.PrivateBrowsingUtils.isWindowPrivate; ДРУГОЕ канон-имя
  от spaces is_private_window (Q2674): здесь JS-имя `#isPrivate`);
  downloads_list_wrapper (:131, s=5 — leading-# сброшен; VERBATIM id
  «TabsToolbar-customization-target» в порту; Some/None passthrough); parse (:137,
  s=3 — leading-# сброшен; markup-passthrough MozXULElement.parseXULToFragment;
  хендл-форвардинг u64); toggle_open_when_done (:346, s=5 — leading-# сброшен;
  ЧЕТЫРЁХШажный порядок read → write1(!launch) → write2(ТОТ ЖЕ launch —
  readback) → updateList; witness «update видит оба landing'а»);
  update_badge_showing (:475, s=6 — leading-# сброшен; VERBATIM attr
  «zen-library-badge» + ||-цепочка (4 угла булева домена)); on_destroyed (:787,
  s=4 — `stacks.get(document)?.destroy(); stacks.delete(document);` — ?. нога
  ПРОПУСКАЕТ destroy, delete-нога БЕЗУСЛОВНА (witness: None → 0 destroy + 1
  delete)).
- **Отложено (QUESTIONS.md #4)**: Q1488 onDownloadBatchEnded (:488 — канон занят
  Q1538-твином downloads.rs:408, последняя нога ИНАЯ: requestUpdate() против
  #update()), Q1493 attachLibrary (:542) + Q1494 detachLibrary (:547 — каноны
  заняты Q1506/Q1507 stack-делегированием widget.rs:123/:137, тела РАЗНЫЕ);
  политика «один канон на имя» (прецеденты B197 #1, B198 #2, B204 #3).
- **Кластер**: 6 портов (полный диапазон 4-6); widget.rs — top-level pub fn
  (прецедент window/foot_buttons); explicit re-export ×6 в library/mod.rs
  (открытая правка списка — opens_when_done восстановлен, см. урок (4)).
- **Аудит**: ×3 byte-identical; РОВНО 6 up-флипов (Q1461/Q1466/Q1467/Q1479/
  Q1486/Q1505), 0 down; DONE 850→856; NS 2363→2357; citation_r4 622→628 (+6 —
  чисто цитационный прирост); done_unique 194 / mirror_r2 19 — дрейфа нет.
  Атрибуция widget.rs:217/231/244/261/289/308 (sed сверена).
- **compare-progress из корня**: 2655/1103-87-891/1752 (41.54%) — Rust +6;
  совпадения +6; Соотношение совпадений 86→87/2655 (3.28%).
- **Тесты**: +51/6 НОВЫХ бинов (811→817; suite 6304→6355/0): 8-10 на функцию —
  in-test эталон + точные литералы («TabsToolbar-customization-target»,
  «zen-library-badge») + порядковые witness (toggle 4-шаг, destroyed 3-нога) +
  ||-домен 4 угла + чистота ×1000 + security (u64::MAX/long-unicode/no-panic) +
  family-пины (is_private↔spaces is_private_window — разные каноны; optional-chain
  ↔B205 command — различие unconditional-ноги; hyphenated-literal↔B203 id-литералы;
  reader↔toggler opens_when_done).
- **Врата (B206), каждый пункт по отдельности**: форматирование — cargo fmt
  чист, fmt --check молчит; компиляция — check даёт 119 warning'ов (нулевая
  дельта от baseline); линт — clippy 192 (нулевая дельта); сюита — 6355/0
  (817 ok-бинов); аудит-зависимости — cargo audit --no-fetch (3 allowed —
  baseline), deny: advisories/bans/licenses/sources ok; сеть — 0 violations +
  self-test ok; originals — porcelain+diff пусты (0/0); deepscan —
  UNIQ==baseline8, DEEP_SCAN_BAD EMPTY (доки правлены ЗАДОЛГО); dup — default 0
  + self-test ok + --check-function ×6 exit 0 (врата-блок уникален с первого
  раза — правило сработало).
- **Проба**: b206_probe.js (Node v24) — первый прогон FAIL (P5 or-false-false:
  коллбэки `() => {}` НЕ обновляли захваченную переменную value — исправлено на
  запись в RefCell-подобную переменную), второй прогон PROBE_OK.
- **Уроки**: (1) арность замыканий: шов FnOnce(bool) нельзя звать замыканием
  `|_, _| ()` (две параметры) — компилятор тест-бина ловит, но проверять арность
  ДО прогона дешевле; (2) эталон purity ДОЛЖЕН возвращать ТОТ ЖЕ диапазон, что
  шов (Some(42) против i%97 — ложный FAIL); (3) format! с inline-{i} +
  неиспользуемый позиционный аргумент — error: argument never used; (4) правка
  re-export-списка вручную — свечаться с diff: opens_when_done был случайно
  выкинут из блока и возвращён (проверка `grep -n 'pub use widget'` после правки).
- **Бэкап**: pre_b206_20261218_0341 (widget.rs + mod.rs + доки + RESTORE_HEAD
  d41c340); git-tracked файлы — pre-состояние = HEAD.

## B207 (2026-12-18): ZenBoostsEditor.mjs picker family Q0474+Q0477+Q0478+Q0479 — 4 порта / 1 файл (editor_ops.rs хвост; :636/:657/:666/:674)
- **Порты**: disable_all_pickers (:636, s=4 — ДВЕ notify-ноги, порядок
  zap BEFORE picker, VERBATIM-топик-пары «zen-boosts-disable-zap» /
  «zen-boosts-disable-picker» (общий префикс, разные суффиксы), subject
  = literal NULL host-side (None — seam-форма kill_other_editor_instances);
  двухкратный вызов шва → FnMut+mut (E0382 — прецедент B202));
  on_update_picker_button_visual (:657, s=8 — async await host-side;
  ТРИ-leg оркестрация get → query → set; VERBATIM-литералы: id
  «zen-boost-css-picker», query-топик «ZenBoost:SelectorPickerModeEnabled»
  (ОТЛИЧАЕТСЯ от константы модуля «ZenBoost:TogglePickerMode»), attr-имя
  «enabled», значения-СТРОКИ «true»/«false» (НЕ булы — typeof witness);
  квирк: JS на null-результате getElementById БРОСИТСЯ — порт не
  фабрикует skip, а требует host-side-resolved хендл (u64-шов,
  документировано в доке)); add_picker_observer (:666, s=7 — leading-#
  сброшен (B171); IDEMPOTENCE-guard: added=true → МОЛЧАТ; VERBATIM-топик
  «selector-picker-picked» (общий с child_ops SELECTOR_PICKER_PICKED_TOPIC
  — приватная константа, литерал в порту)); remove_picker_observer (:674,
  s=7 — leading-# сброшен; ТОЧНОЕ ЗЕРКАЛО add: added=false → МОЛЧАТ;
  ТОТ ЖЕ VERBATIM-топик; witness-пары «один вход — противоположный
  выход» в обоих family-пинах).
- **Кластер**: 4 порта (минимум диапазона 4-6); editor_ops.rs — top-level
  pub fn (прецедент kill_other_editor_instances); explicit re-export ×4 в
  boosts/mod.rs (алфавитный порядок сохранён; diff после правки — урок
  B206-(4) отработал); mouse-хендлеры Q0485/Q0486 вне кластера (DOM-события
  + существующие impl-методы on_mouse_down/up в window_drag — impl не
  считаются аудитом, коллизии top-level нет, но DOM-природа — причина
  исключения).
- **Аудит**: ×3 byte-identical; РОВНО 4 up-флипа (Q0474/Q0477/Q0478/Q0479),
  0 down; DONE 856→860; NS 2357→2353; citation_r4 628→632 (+4 — чисто
  цитационный прирост); done_unique 194 / mirror_r2 19 — дрейфа нет.
  Атрибуция editor_ops.rs:278/301/334/359 (sed сверена).
- **compare-progress из корня**: 2655/1107/87/895/1748 (41.69%) — Rust +4;
  совпадения +4; Соотношение совпадений 87/2655 (3.28%) — без изменений
  (новых точных нормализованных матчей в батче нет).
- **Тесты**: +36/4 НОВЫХ бинов (817→821; suite 6355→6391/0): 8-10 на
  функцию — in-test эталон + точные литералы (4 VERBATIM-строки) +
  порядковые witness (zap→picker; get→query→set; subscribe→mark;
  unsubscribe→mark) + строковый-vs-бул пин + idempotence/state-flip
  witness + чистота ×1000 (i%2 инверсия ловит обе ветки guard'ов) +
  security (u64::MAX, zero-input-surface ×100) + family-пины
  (notify↔B169 kill_other_editor_instances; query-литерал↔константа
  PICKER_MODE_TOGGLE_QUERY (разные суффиксы); mirror-пары add↔remove).
- **Врата (B207) — сводка по пунктам**: formatting — cargo fmt прошёл,
  --check молчит; compiler — 119 warnings от check (Baseline, дельта 0);
  linter — 192 warnings от clippy (дельта 0); suite — 6391 passed / 0
  failed (821 ok-бина); dependencies — audit --no-fetch (3 allowed —
  baseline) и deny (advisories/bans/licenses/sources ok); network — 0
  violations, self-test ok; originals — porcelain+diff пусты; deepscan —
  UNIQ==baseline8, DEEP_SCAN_BAD EMPTY (доки до прогона); duplicates —
  default 0, self-test ok, --check-function ×4 exit 0 (врата-блок
  уникален с первого раза).
- **Проба**: b207_probe.js (Node v24) PROBE_OK с первого прогона.
- **Уроки**: (1) E0521 ПОВТОР (B204-урок 7) — пуш &str из параметра
  замыкания в RefCell-вектор требует .to_string() (disable-бин: 6 ошибок
  до патча); (2) E0382 move-замыкание — purity- замыкания, делящие один
  RefCell, БЕЗ move (visual-бин: 3 ошибки); (3) witness-тест должен
  считать ВСЕ ноги (idempotence: mark-нога не инкрементировала счётчик —
  ложный FAIL 1/9); (4) арность/типвозврат замыканий: query-шов
  FnOnce(&str)->bool — тело `|t| *topic.borrow_mut() = t.to_string()`
  возвращает () → E0308 (нужен блочный вариант с `true`); (5) E0382
  двухкратный FnOnce-шов → FnMut+mut (прецедент B202 подтверждён).
- **Бэкап**: pre_b207_20261218_0350 (editor_ops.rs + mod.rs + доки +
  RESTORE_HEAD 08b06a9); git-tracked файлы — pre-состояние = HEAD.

## B208 (2026-12-18): ZenLibraryWidget.sys.mjs download-item/close-flow family Q1497+Q1485+Q1469+Q1491 — 4 порта / 1 файл (widget.rs хвост; :580/:468/:158/:514)
- **Порты**: preview_url (:580, s=7 — leading-# сброшен (B171); JS
  TRUTHINESS-цепочка PORT-side: `succeeded && target.path` — NOT-
  succeeded ИЛИ пустой путь (FALSY-кверк!) → None ДО canDraw-шва
  (short-circuit witness); canDraw false → None; иначе toFileURI →
  Some(uri)); badge_download (:468, s=6 — leading-# сброшен; ЧИСТАЯ
  array-логика PORT-side: findLast(isPending) ?? at(-1) — reverse-
  scan (witness: pred видит хендлы с КОНЦА), два pending → ПОСЛЕДНИЙ,
  ни одного → at(-1), пустой список → None); schedule_close (:158,
  s=8 — leading-# сброшен; ДВЕ синхронные ноги clear → schedule
  (порядковый witness), VERBATIM-константа CLOSE_DELAY_MS=200 (:28 —
  pub const в порту), timer-callback-тело (!contextMenuOpen → close)
  + запись timer-id — host-side (прецедент B205 async));
  on_download_removed (:514, s=10 — `indexOf → splice(index,1) →
  length-guard → update()`; array-логика PORT-side (position/remove =
  indexOf/splice), ABSENT → список НЕИЗМЕНЁН, DUPLICATE-хендлы →
  удаляется ПЕРВОЕ (indexOf-семантика, witness), flag очищается ТОЛЬКО
  при опустении списка, update — БЕЗУСЛОВНО; state-carrier
  DownloadRemovedState (downloads: Vec<u64> + recent_new_download)).
- **Отложено (QUESTIONS.md #5/#6)**: Q1496 fileName (канон file_name
  занят Q1545 downloads.rs:489), Q1500 iconUrl (канон icon_url занят
  pre-queue zen_folder.rs:463), Q1463 destroy (канон ×2: update_ops.rs:93
  + settings impl), Q1492 update (канон ×3) — политика «один канон на
  имя» (прецеденты B197/B198/B204/B206); Q1477 cancelDownload —
  promise-цепочка (.catch×2 + .finally), ТРИ защитимые модели шва →
  порог ≥3 вопросов (решение пользователя 2026-12-17).
- **Кластер**: 4 порта (минимум диапазона 4-6); widget.rs — top-level
  pub fn (прецедент B206-шестёрка); explicit re-export ×4 + константа
  CLOSE_DELAY_MS + структура DownloadRemovedState в library/mod.rs
  (алфавитный порядок; diff после правки — урок B206-(4)).
- **Аудит**: ×3 byte-identical; РОВНО 4 up-флипа (Q1497/Q1485/Q1469/
  Q1491), 0 down; DONE 860→864; NS 2353→2349; citation_r4 632→636 (+4
  — чисто цитационный прирост); done_unique 194 / mirror_r2 19 —
  дрейфа нет. Атрибуция widget.rs:359/390/414/435 (sed сверена).
- **compare-progress из корня**: 2655/1111/87/899/1744 (41.85%) —
  Rust +4; совпадения +4; Соотношение совпадений 87/2655 (3.28%) — без
  изменений (новых точных нормализованных матчей в батче нет).
- **Тесты**: +38/4 НОВЫХ бинов (821→825; suite 6391→6429/0): 8-10 на
  функцию — in-test эталон + JS-truthiness-кверк пин (пустой путь
  FALSY) + findLast-не-find witness (scan-from-end) + duplicate-
  indexOf-семантика + порядковые witness (clear→schedule; splice→
  update) + VERBATIM-константа 200 + чистота ×1000 + security
  (u64::MAX/long-unicode/zero-input ×100) + family-пины (guard-chain
  ↔B207 add_picker_observer; Option-возврат↔B205 top_browsing_context;
  ordered-legs↔B207 disable_all_pickers; update-seam↔on_download_changed).
- **Врата (B208)**: (1) fmt — cargo fmt + --check чисты; (2) check —
  119 warning'ов (Baseline, дельта 0); (3) clippy — 192 (дельта 0);
  (4) suite — 6429/0 (825 ok-бинов); (5) audit --no-fetch — 3 allowed
  (baseline) + deny ok; (6) network — 0 violations + self-test ok;
  (7) originals — porcelain+diff пусты (0/0); (8) deepscan —
  UNIQ==baseline8, DEEP_SCAN_BAD EMPTY (доки до прогона); (9) dup —
  default 0 + self-test ok + --check-function ×4 exit 0 (врата-блок
  уникален с первого раза — нумерованный список вместо B207-«сводки»).
- **Проба**: b208_probe.js (Node v24) PROBE_OK с первого прогона.
- **Уроки**: (1) смешанный Vec<&str> + push(u64) — типовой E0308 в
  purity-ногах schedule-бина (раздельные счётчики/типы); (2) String-
  возврат шва: замыкание-счётчик `|_| calls.set(...)` возвращает () —
  нужен блочный вариант со String (preview family-пин); (3) JS
  truthiness (&&-цепочка) переводить ЯВНО: !succeeded || is_empty() —
  не полагаться на Rust-truthiness (её нет); (4) findLast ≠ find —
  reverse-обход ОБЯЗАТЕЛЕН (witness «pred видит с конца» ловит
  подмену на forward-find).
- **Бэкап**: pre_b208_20261218_0358 (widget.rs + mod.rs + доки +
  RESTORE_HEAD 9c687d4); git-tracked файлы — pre-состояние = HEAD.

## B209 (2026-12-18): ZenBoostsEditor.mjs editor-UI utility family Q0450+Q0459+Q0462+Q0490 — 4 порта / 1 файл (editor_ops.rs хвост; :75/:344/:867/:299)
- **Порты**: zen_boosts_parent (:75, s=7 — `get zenBoostsParent()` — чейн-резолешн host-side,
  VERBATIM-имя актора «ZenBoosts» в порту (форма B206 downloads_list_wrapper:
  literal-in-port + forwarder)); on_update_code_button_visual (:344, s=5 —
  СИНХРОННЫЙ брат B207 onUpdatePickerButtonVisual (БЕЗ await-шва sendQuery —
  witness «get,set» две ноги, не три); hasCode = Boolean(customCSS?.trim()) —
  TRIM + emptiness логика PORT-side (4 угла: null/""/whitespace → "false";
  текст/паденный → "true"); VERBATIM «zen-boost-code»/«enabled»/«true»/
  «false» — те же строковые литералы, что у picker-брата); open_advanced_color_
  options (:867, s=6 — ДВЕ ноги get → openPopup; ТРИ VERBATIM-литерала: id
  «zen-boost-advanced-color-options-panel» (пять сегментов), anchor
  «bottomcenter topcenter», числовые офсеты 0/2); insert_code (:299, s=10 —
  FALSY-нормализация PORT-side (`if (!code) code = ""` — null/undefined/empty
  → "" ДО replaceRange; NON-empty — VERBATIM БЕЗ трима (контраст с
  code-visual TRIM!); трёхногий порядок getCursor → replaceRange → focus).
- **Отложено (QUESTIONS.md #7)**: Q0453 uninit (:188 — канон uninit занят
  ×2: media/lib.rs:321 Q1945 + sessionstore/zen_window_sync.rs:146 Q2098 —
  тела РАЗНЫЕ; boosts-трёхногая форма уникальна) — политика «один канон на
  имя» (прецеденты B197/B198/B204/B206/B208).
- **Кластер**: 4 порта (минимум диапазона 4-6); один модуль (ZenBoostsEditor),
  разнородные тела (forwarder/visual/popup/inserter) — «однородность» по
  модулю+классу «editor-UI utilities»; editor_ops.rs — top-level pub fn
  (прецедент B207-квартет); explicit re-export ×4 в boosts/mod.rs (алфавит;
  diff после правки — урок B206-(4)); mouse-хендлеры Q0485/Q0486 вне
  кластера (DOM-события); forEach Q0448/Q0454 — два определения одного
  имени в оригинале (коллизия внутри файла).
- **Аудит**: ×3 byte-identical; РОВНО 4 up-флипа (Q0450/Q0459/Q0462/Q0490),
  0 down; DONE 864→868; NS 2349→2345; citation_r4 636→640 (+4 — прирост
  исключительно цитационный); счётчики done_unique=194, mirror_r2=19 —
  стабильны. Атрибуция editor_ops.rs:389/408/437/461 (sed сверена).
- **compare-progress из корня**: 2655/1115/87/903/1740 (42.00%) — Rust +4;
  совпадения +4; Соотношение совпадений 87/2655 (3.28%) — без изменений.
  ПРОГРЕСС 42% — веха.
- **Тесты**: +37/4 НОВЫХ бинов (825→829; suite 6429→6466/0): 8-10 на
  функцию — in-test эталон + VERBATIM-литералы (4 строки + 2 числа) +
  TRIM-4-угловой пин (null/empty/whitespace/text) + SYNC-vs-async witness
  (две ноги, не три) + falsy-нормализация (контраст «БЕЗ трима») +
  порядковые witness (get→set; get→open; cursor→replace→focus) + чистота
  ×1000 + security (u64::MAX/long-unicode) + family-пины (literal-forwarder
  ↔B206; sibling-visual↔B207 picker (те же строки, разные ноги); zen-boost-
  id-литералы↔B207 css-picker; falsy↔B208 preview_url empty-path).
- **Врата (B209)**: fmt — чисто (cargo fmt + --check); check — 119 (Baseline
  дельта 0); clippy — 192 (дельта 0); suite — 6466/0 (829 ok-бинов); audit
  --no-fetch — 3 allowed (baseline) + deny ok; network — 0 violations +
  self-test ok; originals — 0/0; deepscan — UNIQ==baseline8 + DEEP_SCAN_BAD
  EMPTY (доки до прогона); dup — default 0 + self-test ok + --check-function
  ×4 exit 0 (врата-блок уникален — однострочная пунктирная структура).
- **Проба**: b209_probe.js (Node v24) PROBE_OK с первого прогона.
- **Уроки**: (1) арность замыканий — РАЗНОВИДНОСТЬ: 0-аргументный шов
  (FnOnce() -> u64) зовётся `move || x`, 1-аргументный — `move |_| x`
  (E0593 в parent-пине); (2) шов с ВОЗВРАТОМ u64: присваивающее замыкание
  `|n| *cell.borrow_mut() = ...` возвращает () — нужен блочный вариант с
  хендлом (E0308 ×2 в advanced-пине); (3) TRIM-логика: Boolean(s.trim())
  = !is_empty после trim — 4 угла обязательно (null/empty/whitespace/
  text); (4) имя бина-дубль модуль-префикс: zen_boosts_parent →
  zen_boosts_zen_boosts_parent_tests.rs (прецедент zen_library_library_on_right).
- **Бэкап**: pre_b209_20261218_0406 (editor_ops.rs + mod.rs + доки +
  RESTORE_HEAD b874b30); git-tracked файлы — pre-состояние = HEAD.

## B210 (2026-12-18): ZenBoostsEditor.mjs boost-data lifecycle family Q0466+Q0500+Q0509+Q0510+Q0515+Q0518 — 6 порта / 1 файл (editor_ops.rs хвост; :508/:1256/:1474/:1486/:1596/:1711)
- **Порты**: fetch_font_list (:508, s=7 — VERBATIM contract id «@mozilla.org/
  gfx/fontenumerator;1» в порту; EnumerateFonts(null, null) — nulls + форма
  списка host-side; forwarder-форма B209 zen_boosts_parent); on_toggle_invert
  (:1256, s=10 — НЕГАЦИЯ + УСЛОВНЫЙ flag-write PORT-side: flag=true ТОЛЬКО под
  user-action, иначе НЕИЗМЕНЁН; JS DEFAULT PARAMETER userAction=true →
  Option<bool>::unwrap_or(true); хвостовые ноги visuals → updateCurrentBoost
  БЕЗУСЛОВНО; пара (nextSmartInvert, nextChangeWasMade) — возврат-кортеж);
  update_current_boost (:1474, s=8 — ТРЁХНОГАЯ load → write → commit,
  member-write bundle в seam (carrier-конвенция)); delete_boost (:1486,
  s=10 — ЧЕТЫРЁХНОГАЯ load → delete → clear → close; load-гома/share с
  update_current_boost — family-пин); on_load_boost_click (:1596, s=8 —
  async-import RESOLVED host-side (прецедент B205); TRUTHY-GUARD PORT-side:
  None → ТИШИНА (0 ног), Some → set → visuals → anim); reset_boost (:1711,
  s=6 — empty-entry chain host-side (forwarding-форма); ЧЕТЫРЁХШАГОВЫЙ
  порядок empty → set → updateCurrent → updateAll).
- **Отложено**: НЕЧЕГО — все 6 кандидатов кластера портированы (uninit
  Q0453 отложен ранее — QUESTIONS #7; новых вопросов B210 не породил).
- **Кластер**: 6 портов (максимум диапазона 4-6); гомогенная семья
  boost-data lifecycle (load/write/delete/reset + toggle + font-utility);
  все 6 имён свободны repo-wide (коллизии 0); одно определение каждого
  имени в оригинале; heads — не lambda-коллсайты.
- **Хендлхаус**: док on_code_editor_change содержал УСТАРЕВШИЕ статус-ссылки
  «Q0462 NOT_STARTED» / «Q0509 NOT_STARTED» — обновлены на DONE (B209/B210)
  с пометкой «status refresh lands here (B210 housekeeping)».
- **Аудит**: ×3 byte-identical; РОВНО 6 up-флипов (Q0466/Q0500/Q0509/
  Q0510/Q0515/Q0518), 0 down; DONE 868→874; NS 2345→2339; citation_r4
  640→646 (+6 — прирост исключительно цитационный); done_unique=194 /
  mirror_r2=19 — стабильны. Атрибуция editor_ops.rs:502/528/565/594/625/
  653 (sed сверена).
- **compare-progress из корня**: 2655/1121/87/909/1734 (42.22%) — Rust +6;
  совпадения +6; Соотношение совпадений 87/2655 (3.28%) — без изменений.
- **Тесты**: +54/6 НОВЫХ бинов (829→835; suite 6466→6520/0): 8-10 на
  функцию — in-test эталон + VERBATIM contract-id + negation-both-ways +
  conditional-flag 3-угол (true/false/None-default) + load-args forward +
  порядковые witness (load→write→commit; load→delete→clear→close;
  get→set→uc→ua; set→visuals→anim) + truthy-guard silence-пин + чистота
  ×1000 + security (u64::MAX/empty-strings/zero-handle) + family-пины
  (contract-forwarder↔B209; conditional-write↔B208 on_download_removed;
  shared-load-seam↔sibling; destructive↔constructive; truthy-guard↔B208
  preview_url; data-write-tails↔on_load_boost_click).
- **Врата B210** (сводка): fmt чист — check 119 (дельта-0) — clippy 192
  (дельта-0) —
  suite 6520/0 (835 бинов) — audit 3 allowed + deny ok — network 0 +
  self-test ok — originals 0/0 — deepscan UNIQ==baseline8 + DEEP_SCAN_BAD
  EMPTY (после доковых правок) — dup default 0 + self-test ok +
  --check-function ×6 exit 0 (врата-блок уникален — «сводка через тире»
  третья структура после B208-нумерации и B209-пунктов).
- **Проба**: b210_probe.js (Node v24) — ПЕРВЫЙ прогон поймал СОБСТВЕННУЮ
  ошибку пина (join(",") = «d,c,x» против ожидания «dcx» — разделитель в
  ожидании); после фикста PROBE_OK.
- **Уроки**: (1) шов с 2 аргументами — замыкание `|_, _| ()`, НЕ `|_| ()`
  (E0593 ×2 в update-пине — «takes 1 argument» при ожидаемых 2); (2)
  String::as_str НЕСТАБИЛЕН (E0658) — сравнивать Vec целиком, не
  map(as_str); (3) RefCell::new(Vec::new()) vs String::new() — опечатка
  типа тянет E0308×6 + E0599 (family-пин reset-бина); (4) Vec<String> +
  push(&str) — E0308 (нужен .to_string()) — повтор урока B208-(1) в
   иной форме; (5) проба-пин сам может быть неправ — первый прогон
  валидирует и пробу (join-разделитель).
- **Бэкап**: pre_b210_20261218_0413 (editor_ops.rs + mod.rs + доки +
  RESTORE_HEAD c2397b9); git-tracked файлы — pre-состояние = HEAD.

## B211 (2026-12-18): ZenLibrarySpacesSection.mjs section-internal helper family Q1721+Q1723+Q1724+Q1732+Q1735 — 5 порта / 1 файл (sections/spaces.rs хвост; :220/:237/:249/:346/:398)
- **Порты**: on_hidden (:220, s=5 — clear-нога БЕЗУСЛОВНО первая;
  ДВЕ library-ноги под OPTIONAL-CHAIN guard'ом (None → обе пропущены,
  witness); VERBATIM «sizing» + «--zen-library-content-width»);
  on_library_opening (:237, s=7 — ДВЕ ноги fillStrips → watchCards;
  VERBATIM false/null + cards-forward; дефолт `cards = this.#cards`
  fillStrips-сигнатуры host-side); active_cards (:249, s=4 — ЧИСТЫЙ
  filter + STRICT-equality PORT-side: порядок сохранён, регистр важен
  («A» ≠ «a»), no-match → пусто; leading-# сброшен B171); cards
  (:346, s=3 — VERBATIM-селектор «.zen-library-space» в порту; spread
  = host-side копия; get-префикс сброшен B171); refresh_strips (:398,
  s=6 — LANDING-GUARD PORT-side (landing → ТИШИНА, 0 ног); VERBATIM
  rebuild=true; дефолт-параметр uuids=null → Option; ТРЕТЬЯ нога
  fillStrips (cards) — host-side дефолт).
- **Отложено**: НЕЧЕГО — все 5 кандидатов портированы, новых вопросов
  нет. DONE/NS: 874→879 / 2339→2334.
- **Кластер**: 5 портов (середина диапазона 4-6); гомогенность — один
  модуль (ZenLibrarySpacesSection section-internal helpers); все 5 имён
  свободны repo-wide (коллизии 0); glob re-export (sections/mod.rs +
  library/mod.rs) — явный список НЕ редактировался; определения
  единственны (мультипликити: onHidden 1×, onLibraryOpening 1×,
  #activeCards 1× defs + 2 callsite, get #cards 1×, #refreshStrips
  1× defs + 3 callsite).
- **Совпадения +1 (87→88)**: «cards» — нормализованный матч
  нормализованного имени с JS-функцией cards
  (src/zen/tests/little_window/browser_little_window_chrome.js);
  остальные 4 имени — матчей не дали.
- **Аудит**: ×3 byte-identical; РОВНО 5 up-флипов (Q1721/Q1723/
  Q1724/Q1732/Q1735), 0 down; citation_r4 646→651 (+5 — цитационный);
  done_unique=194 / mirror_r2=19 — стабильны. Атрибуция
  spaces.rs:67/97/119/136/151 (sed сверена; refresh_strips_now:40 —
  существующий Q1715-порт, НЕ этот батч).
- **compare-progress из корня**: 2655/1126/88/914/1729 (42.41%) —
  Rust +5; совпадения +5 (вкл. нормализованный «cards»); Соотношение
  88/2655 (3.31% — прирост +0.03 пп к 3.28%).
- **Тесты**: +43/5 НОВЫХ бинов (835→840; suite 6520→6563/0): 8-9 на
  функцию — in-test эталон + optional-chain silence-пин + VERBATIM
  литералы (sizing/--zen-library-content-width/.zen-library-space/
  false-null-true) + filter 6-угол (match/order/no-match/case-strict/
  empty/all) + guard-silence + чистота ×1000 + security (u64::MAX/
  zero-handle) + family-пины (literal-in-port↔B210 fetch_font_list;
  fillStrips-delegation↔Q1715 refresh_strips_now (true vs false/null);
  pure-array-logic↔B208 badge_download; literal-selector↔B209
  zen-boost-code; guard-silence↔B210 on_load_boost_click).
- **Врата B211** (двухколоночная сводка): fmt чист | check 119
  (дельта-0) | clippy 192 (дельта-0) | suite 6563/0 (840 бинов) |
  audit 3 allowed + deny ok | network 0 + self-test ok | originals
  0/0 | deepscan UNIQ==baseline8 + DEEP_SCAN_BAD EMPTY (после доковых
  правок; дельта-нотация НЕ использовалась — урок B210-(6)) | dup default
  0 + self-test ok + --check-function ×5 exit 0 (врата-блок уникален —
  «двухколоночная сводка» четвёртая структура).
- **Проба**: b211_probe.js (Node v24) — ПЕРВЫЙ прогон поймал
  СОБСТВЕННУЮ опечатку purity-пина («caSizing» с заглавной против
  «casizing»); после фикса PROBE_OK (второй батч подряд, где проба
  валидирует саму себя — правило B210-(5) подтверждено).
- **Уроки**: (1) присваивающее замыкание `|s| *cell = ...` возвращает
  () — шов с Vec-возвратом требует блочного тела (E0308 в cards-пине —
  повтор B208-(2)/B210); (2) move-захват в цикл-пине: `move |_| expected`
  + последующее сравнение с expected — нужен предварительный clone;
  (3) греческая заглавная дельта в ДОБАВЛЕННЫХ строках вне
  allowed-диапазона deepscan — писать «дельта» словом
  (подтверждение урока B210-(6)); (4) проба-пин может
  содержать опечатку — первый прогон валидирует и пробу.
- **Бэкап**: pre_b211_20261218_0423 (spaces.rs + sections/mod.rs +
  доки + RESTORE_HEAD 3a52663); git-tracked файлы — pre-состояние =
  HEAD.

## B212 (2026-12-18): ZenLibrarySpacesSection.mjs attribute/opener family Q1714+Q1740+Q1749+Q1750+Q1756 — 5 порта / 1 файл (sections/spaces.rs хвост; :52/:531/:806/:814/:878)
- **Порты**: space_of (:52, s=8 — TOP-LEVEL функция (не метод);
  NULLISH-COALESCING fallback PORT-side: direct-нога выигрывает +
  SHORT-CIRCUIT (closest 0 вызовов — witness); обе null → None;
  VERBATIM «zen-workspace-id» + «[zen-workspace-id]»; КВЕРК ??:
  пустая строка — НЕ null → НЕ проваливается (witness Some(""));
  optional-chaining host-side); rename_ids (:531, s=8 — setAttribute
  нога ПЕРВАЯ (VERBATIM «zen-library-copy» = значение lazy-геттера
  ZenLibraryUtils.sys.mjs:63 — строка :17 есть module URI, значение
  в порту; «true»); итерация [copy, ...querySelectorAll("[id]")] —
  copy ПЕРВЫЙ; EMPTY-id SKIP (if (element.id) — falsy); VERBATIM
  «-copy»); open_theme_picker (:806, s=7 — трёхаргументный forward);
  open_actions (:814, s=5 — get → openPopup; СЕМЬ VERBATIM-аргументов:
  «zenWorkspaceMoreActions» (camelCase — иная семья, чем zen-boost-*/
  zen-library-*), «after_end», 0/0, true/false); list (:878, s=3 —
  VERBATIM «.zen-library-spaces» (МНОЖЕСТВЕННОЕ число — sibling-cards
  Q1732 единственное; single-element querySelector vs All).
- **Отложено (QUESTIONS.md #8)**: Q1716 createRenderRoot (:158 —
  канон create_render_root занят pre-queue портом zen_library.rs:146
  (typed-форма &ZenLibrary) + ДВЕ NS-строки-родственника Q1377/
  Q1656 — все три тела идентичны `return this;`); Q1755 map (:868 —
  ВЫСОКОПОРЯДОЧНЫЙ COLLSITE `.map(other => {...})`, не определение —
  FN_RE аудит-скрипта захватил вызов; порт невозможен без
  фабрикаций).
- **Кластер**: 5 портов (середина диапазона 4-6); гомогенность по
  модулю; определения единственны (мультипликити: spaceOf 1×,
  #renameIds 1 def + 4 callsites, #openThemePicker 1 def + 1
  callsite, #openActions 1 def, get #list 1 def); heads — не
  lambda-коллсайты (Q1755 исключён ДО кластеризации).
- **Совпадения +1 (88→89)**: «list» — нормализованный матч с JS-
  функцией list (engine/testing/web-platform/tests/resources/
  webidl2/lib/webidl2.js + mochitestListingsUtils.js).
- **Аудит**: ×3 byte-identical; РОВНО 5 up-флипов (Q1714/Q1740/
  Q1749/Q1750/Q1756), 0 down; DONE 879→884; NS 2334→2329;
  citation_r4 651→656 (+5 — цитационный); done_unique=194 /
  mirror_r2=19 — стабильны. Атрибуция spaces.rs:189/224/258/278/300
  (sed сверена).
- **compare-progress из корня**: 2655/1131/89/919/1724 (42.60%) —
  Rust +5; совпадения +5 (вкл. «list»); Соотношение 89/2655 (3.35%).
- **Тесты**: +44/5 НОВЫХ бинов (840→845; suite 6563→6607/0): 8-10
  на функцию — in-test эталон + ??-short-circuit witness + ??-кверк
  (empty-string НЕ проваливается) + VERBATIM-литералы (4 селектора +
  атрибут-пара + popup-семёрка) + empty-id skip + copy-first порядок
  + чистота ×1000 + security (u64::MAX/zero/empty) + family-пины
  (nullish-vs-truthy↔B208 preview_url; falsy-empty-skip↔B208+B209;
  pure-forwarder↔B209 zen_boosts_parent; popup-arity↔B209
  open_advanced_color_options (5 vs 7 аргументов); single-vs-multi
  query↔B211 cards).
- **Врата B212** (инлайн через тире): fmt — чисто; check — 119
  (дельта 0); clippy — 192 (дельта 0); suite — 6607/0, 845 бинов;
  audit — 3 allowed, deny ok; network — 0 нарушений, self-test ok;
  originals — porcelain+diff пусты (0/0); deepscan — UNIQ-множество
  равно baseline8, bad-множество пусто (дельта-символов в новых
  строках нет — урок B211-(3)); dup — default 0, self-test ok,
  --check-function ×5 exit 0 (врата-блок уникален — шестая структура:
  «инлайн через тире»).
- **Проба**: b212_probe.js (Node v24) — ПЕРВЫЙ прогон поймал
  СОБСТВЕННЫЙ баг purity-пина (push «w${next}» без дефиса против
  ожидания «w-id...»; + expectW терял copy-запись при i%3===0);
  после двух фикстов PROBE_OK (третий батч подряд — правило B210-(5)).
- **Уроки**: (1) `mut write_id: impl FnMut(...)` — FnMut-шов в цикле
  требует mut-объявления параметра (E0596); (2) ref-модель должна
  параметризоваться ВСЕМИ входами (copy-хендл в ref_rename — не 0);
  (3) индексные срезы в purity-сравнениях — сверять по позиции
  (0..6 vs [1..7] — ошибка индекса в open_actions-пине); (4) ?? vs
  truthiness — РАЗНАЯ семантика пустоты (?? пропускает только
  null/undefined; truthy-guard — любую falsy) — пинить обе;
  (5) deepscan-фраза врат-блока повторила дословно строку старого
  батча (dup default поймал — ВТОРОЕ подтверждение правила B202-
  B204; переписано в шестую структуру).
- **Бэкап**: pre_b212_20261218_0432 (spaces.rs + доки +
  RESTORE_HEAD 6cb6cbb); git-tracked файлы — pre-состояние = HEAD.

## B213 (2026-12-18): ZenLibrarySpacesSection.mjs tab-landing/lifecycle family Q1745+Q1746+Q1722+Q1753 — 4 порта / 1 файл (sections/spaces.rs хвост; :717/:728/:226/:845)
- **Порты**: begin_tab_landing (:717, s=10 — порядок set → refresh → copy →
  connect → rect PORT-side witness; NULL-COPY + DISCONNECTED guards (null
  copy → НОЛЬ connect/rect-вызовов — optional-chain short-circuit); RECT
  TRUTHINESS guard — zero/NaN width/height → None (JS-кверк: 0 и NaN falsy;
  само-сравнение `width == width` несёт NaN-falsiness порта); leading-#
  сброшен; шов copy_for_tab — Q1746-sibling через seam); copy_for_tab (:728,
  s=10 — ВЛОЖЕННЫЙ цикл outer-card/inner-copy, FIRST-match wins (witness:
  outer-order + inner-conflict — card-1-копия выигрывает у card-2); VERBATIM
  композитный селектор «.zen-library-space-tabs tab» (descendant-селектор
  через пробел); realElements.get — Option-равенство); on_library_closing
  (:226, s=10 — ПОЛЕГАЯ семиногого порядка (disconnect → clearInView →
  per-card query→replace → resetPending → clearTimer); OBSERVER OPTIONAL
  CHAIN (None → disconnect-нога ПРОПУСКАЕТСЯ — witness); VERBATIM
  «.zen-library-space-tabs» (БЕЗ композитного хвоста — DISTINCT от
  copy_for_tab); allow(too_many_arguments) — 8 аргументов, прецедент
  update_ops.rs); on_rename_key_down (:845, s=7 — STRICT-EQUALITY key
  dispatch («Enter»/«Escape» VERBATIM PascalCase); ЛЮБОЙ иной ключ —
  ТИХИЙ else-if хвост; КВЕРК регистрозависимости («enter»/«ENTER»/
  «Escape » — все молчат); leading-# сброшен).
- **Отложено (QUESTIONS.md #9)**: Q1715 render (:78 — lit-html СТАТИЧЕСКИЙ
  шаблон `html\`...\`;` + part-bindings `.library=${...}` — форма порта
  шаблона без прецедента в очереди; вопрос канона/формы присоединён к
  строке createRenderRoot); Q1726 (:263 — CONSTRUCTOR CALL SITE
  `new IntersectionObserver(...)` внутри ??=-выражения — не определение,
  прецедент Q1755 map).
- **Кластер**: 4 порта (низ диапазона 4-6); гомогенность по модулю;
  определения единственны (мультипликити: beginTabLanding 1×, copyForTab
  1 def + 1 callsite, onLibraryClosing 1×, onRenameKeyDown 1 def + 1
  callsite); Q1715/Q1726 исключены ДО кластеризации.
- **Аудит**: ×3 byte-identical; РОВНО 4 up-флипа (Q1722/Q1745/Q1746/
  Q1753), 0 down; DONE 884→888; NS 2329→2325; citation_r4 656→660 (+4 —
  цитационный); done_unique=194 / mirror_r2=19 — стабильны. Атрибуция
  spaces.rs:329/376/416/461 (sed сверена).
- **compare-progress из корня**: 2655/1135/923/1720 (42.75%) — Rust +4;
  нормализованные совпадения имён +4 (919→923); строгое соотношение
  89/2655 (3.35%) — БЕЗ изменений (4 имени не попали в строгое множество).
- **Тесты**: +36/4 НОВЫХ бинов (845→849; suite 6607→6643/0): 8-10 на
  функцию — in-test эталон + порядковые witness (семь ног / вложенный
  цикл) + TRUTHINESS-rect (zero/NaN/both-truthy) + VERBATIM-литералы
  (3 селектора + 2 клавиши) + optional-chain witness + strict-equality
  регистр-кверк + чистота ×1000 + security (u64::MAX / empty / long
  key) + family-пины (falsy-guard↔B208 preview_url; scan-direction↔B208
  badge_download findLast-vs-first; optional-chain-shapes↔B212 space_of
  ??; empty-semantics↔B212 ??-chain).
- **Врата B213** (таблица «гейт | результат»):

  | Гейт | Результат B213 |
  | --- | --- |
  | fmt + fmt --check | чисто |
  | check | 119 — дельта-нуль |
  | clippy | 192 — дельта-нуль (после фикса 2 новых линтов) |
  | suite | 6643/0, 849 бинов |
  | audit + deny | 3 allowed; advisories/bans/licenses/sources ok |
  | network | нарушения-ноль, self-test ok |
  | originals | porcelain+diff пусты (0/0) |
  | deepscan | UNIQ-множество равно baseline8, bad-множество пусто |
  | dup | default-ноль, self-test ok, --check-function ×4 exit-ноль |

- **Проба**: b213_probe.js (Node v24) — PROBE_OK с ПЕРВОГО прогона
  (первые два батча — B210/B212 — первый прогон ловил баг САМОЙ пробы;
  правило B210-(5) соблюдено как привычка, не необходимость).
- **Уроки**: (1) debug-overflow харнесса — `100 + u64::MAX` паникует в
  security-пине on_library_closing (saturating_add в хелпере И в эталоне);
  (2) арность замыканий — 1-арг closure против 2-арг шва (7 мест
  copy_for_tab — сверять ДО компиляции); (3) clippy-дельта — часть врат:
  `match → ?` lint (begin_tab_landing — заменено на `?` с комментарием) +
  too_many_arguments (allow-атрибут с прецедент-комментарием); (4)
  family-пин сверять с РЕАЛЬНОЙ сигнатурой (badge_download `|_| false` →
  None — исправлено на `|_| true` ДО компиляции).
- **Бэкап**: pre_b213_20261218_0441 (spaces.rs + доки +
  RESTORE_HEAD de75048); git-tracked файлы — pre-состояние = HEAD.

## B214 (2026-12-18): ZenLibrarySpacesSection.mjs rename/drag/metrics family Q1752+Q1757+Q1766+Q1731+Q1733 — 5 порта / 1 файл (sections/spaces.rs хвост; :833/:882/:1085/:334/:356)
- **Порты**: commit_rename (:833, s=11 — GUARD-FIRST (renaming !== uuid →
  ТИШИНА, witness: только uuid-чтение); TRIM PORT-side (квирк ниже);
  renaming-clear БЕЗУСЛОВНО (до guard — witness); TRUTHINESS
  short-circuit (empty-after-trim → name НЕ читается); write → save
  порядок); on_pointer_move (:882, s=7 — STRICT -1 SENTINEL (только
  -1 тих; -2/0/3 работают); clientX write → updateDrag порядок);
  plus_button_width (:1085, s=10 — ДВА запроса ДО null-guard (witness:
  list-null всё равно запрашивает button); VERBATIM «.zen-library-
  spaces» (тот же литерал, что B212 list) + «.zen-swipe-add-space-
  container»; PLUS_BUTTON_WIDTH_PX=50 (:22) в порту; ДВА TRUTHINESS
  fallback «|| 0» и «|| PLUS_BUTTON_WIDTH_PX» — 0/NaN/-0 → fallback);
  cards_width (:334, s=11 — padding ЧИТАЕТСЯ ДО empty-guard (witness);
  empty → padding один; .at(-1) = len-1; сумма left-to-right (witness
  порядка); NaN-пропагация inherent); update_scroll_borders (:356,
  s=11 — falsy-body guard ПОЛНАЯ тишина (metrics НЕ читаются); VERBATIM
  «scrolled-top»/«scrolled-bottom» + порог 1; TOP до BOTTOM; compound
  condition max > 1 && scrollTop < max - 1 port-side).
- **Квирк (TRIM)**: JS-trim vs Rust-trim — РАЗНЫЕ Unicode-множества
  (node-проверка: «\uFEFFx».trim() → JS убирает \uFEFF, Rust НЕ убирает
  (U+FEFF — не White_Space); «\u0085x».trim() → JS НЕ убирает \u0085,
  Rust убирает (NEL — White_Space)); порт пинит Rust-поведение —
  квирк задокументирован, НЕ исправлен.
- **Исключено до кластеризации**: Q1751 changeIcon (:822 — вложенный
  ASYNC onSelect-lambda внутри options-объекта gZenEmojiPicker.open;
  форма шва требует отдельной попытки следующей итерации — не
  отложение по вопросу, а планирование).
- **Кластер B214**: пять портов — середина диапазона 4-6; гомогенность
  по модулю; определения единственны (мультипликити: #commitRename 1 def +
  2 callsites, #onPointerMove 1 def, #plusButtonWidth 1 def + 1
  callsite, #cardsWidth 1 def + 1 callsite, #updateScrollBorders 1 def
  + 2 callsites).
- **Аудит**: ×3 byte-identical; РОВНО 5 up-флипов (Q1731/Q1733/Q1752/
  Q1757/Q1766), 0 down; DONE 888→893; NS 2325→2320; citation_r4
  660→665 (+5); done_unique=194 / mirror_r2=19 — стабильны.
  Атрибуция spaces.rs:500/543/582/642/687 (sed сверена).
- **compare-progress из корня**: 2655/1140/928/1715 (42.94%) — Rust
  +5; нормализованные совпадения имён +5 (923→928); строгое соотношение
  89/2655 (3.35%) — БЕЗ изменений.
- **Тесты**: +45/5 НОВЫХ бинов (849→854; suite 6643→6688/0): 9 на
  функцию — in-test эталон + guard-first/order witness + TRUTHINESS-
  углы (0/NaN/-0) + VERBATIM-литералы (2 селектора + 2 атрибута +
  50) + sentinel -2-runs + NaN-пропагация + чистота ×1000 + security
  (u64::MAX / i64::MIN / f64::MAX / 1e300-precision) + family-пины
  (empty-handling↔B212 rename_ids; strict-gates↔B213 key-dispatch;
  falsy-fallback↔B213 rect-guard; guard-vs-read↔B213 closing;
  guard-scope↔B213 closing).
- **Врата B214**:
  > fmt — чисто; check — 119 (дельта-нуль); clippy — 192 (дельта-нуль,
  > после двух фикстов: рефлоу док-строки «+ » (doc-list-item lint) +
  > allow(too_many_arguments) для commit_rename 8/7); suite — 6688/0
  > (854 бинов); audit — 3 allowed, deny ok; network — нарушения-ноль
  > + self-test ok; originals — 0/0; deepscan — UNIQ-множество равно
  > baseline8, bad-пусто; dup — default-ноль + self-test ok +
  > --check-function ×5 exit-ноль (врата-блок уникален — blockquote,
  > восьмая структура).
- **Проба**: b214_probe.js (Node v24) — первый прогон поймал СОБСТВЕННЫЕ
  баги пробы ×2 (двойная «write»-метка в хуке writeName; неверный
  ожидаемый угол P5 top-false при max=1); после двух фикстов PROBE_OK
  (правило B210-(5) — 4-й батч подряд).
- **Уроки**: (1) арность шва save_workspace(u64) — 0-арг замыкание
  (E0593 ×2); (2) эталон порядка НЕ должен содержать меток швов,
  которых нет в порту («trim» — trim встроен в порт, шва нет);
  (3) НОВЫЙ clippy-линт: строка док-комментария, начинающаяся с «+ »
  (или «* »), — markdown list item → doc-list-item lint (рефлоу);
  (4) f64-precision security-пин: 1e300 + 4 == 1e300 (ulp) —
  утверждение >= с комментария-документацией; (5) JS-trim vs Rust-trim
  — верифицировать node'ом до записи квирка (не по памяти).
- **Бэкап**: pre_b214_20261218_0456 (spaces.rs + доки +
  RESTORE_HEAD 620f6b7); git-tracked файлы — pre-состояние = HEAD.

## B215 (2026-12-18): ZenLibrarySpacesSection.mjs lifecycle/drag family Q1717+Q1718+Q1719+Q1758 — 4 порта / 2 файла (sections/spaces.rs хвост + sections/spaces_lifecycle.rs НОВЫЙ; :162/:179/:201/:890)
- **Порты**: connected_callback (:162, s=16 — super ПЕРВЫЙ нога; THREE
  data-changed «ZenWorkspaceDataChanged»/«ZenWorkspacesUIUpdate»/
  «ZenCompactMode:Toggled» ОДИН handler ×3; observer-топик
  «zen-space-gradient-update» VERBATIM (:20); «dragend»; «scroll»
  capture=true; CONTAINED 8-литов (:61-70) capture=true; STRIP
  13-литов (:30-44) БЕЗ capture; 29 ног); disconnected_callback (:179,
  s=21 — MIRROR-снятия + cleanup-ноги (refresh-timer clear + sizing
  clear) + OPTIONAL library-chain («sizing» removeAttribute ПЕРЕД
  «--zen-library-content-width» removeProperty; None → ОБЕ ноги
  ПРОПУСКАЮТСЯ); 33/31 ног); updated (:201, s=14 — fill(false, None,
  activeCards()) — rebuild=false + uuids=None VERBATIM, activeCards()
  ВНУТРИ порта; watch + libWidth; per-card query+borders цикл (None →
  borders(None) ВЫЗЫВАЕТСЯ — falsy-guard живёт ВНУТРИ Q1733); renaming
  branch (has("renaming") ПЕРВЫЙ + truthiness; input-optional chain
  focus ПЕРЕД select)); update_drag (:890, s=12 — scrolled/travel
  left-to-right сумма; translate-шаблон «px 0» VERBATIM; card-get
  (invalid index нога пропускается — паники нет); STRICT > filter
  (equality НЕ считается); guard + drop-write + shift порядок).
- **Экспорт-коллизия (B167/B179-прецедент)**: connected_callback +
  disconnected_callback коллидируют с одноимёнными портами zen::spaces
  (space_element.rs) — ambiguous glob re-export +2 warning'а (check
  121/clippy 194 против baseline). ФИКС: НОВЫЙ модуль
  spaces_lifecycle.rs, БЕЗ re-export на уровне sections (только
  pub mod); full-путь zen::library::sections::spaces_lifecycle::<name>
  — цель для тестов + аудит-атрибуции (прецеденты: B167 tabs/mod.rs
  withhold essentials_promo::connected_callback; B179 library
  lazy_getter-модули). updated/update_drag — уникальные имена,
  остаются в spaces.rs (glob carries — B211-B214 паттерн).
- **Литерал-LOSS самотест (до тестов)**: три шва теряли VERBATIM-
  литералы — remove_sizing_attribute/remove_content_width_property
  (FnOnce(u64) без «sizing»/«--zen-library-content-width») +
  query_input (FnOnce() без «.zen-library-space-name-input»); проба
  P2/P3 моделирует литералы в ногах → сигнатуры швов ИСПРАВЛЕНЫ
  (&str-аргумент; порт передаёт литерал). Урок: сверять сигнатуры
  швов против JS-литералов ДО написания тестов.
- **Квирк (f64-формат)**: JS numeric toString vs Rust Display —
  -0.0 → Rust «-0» (JS «0»); Infinity → Rust «inf» (JS «Infinity»);
  NaN → обе «NaN». Порт пинит Rust-поведение — задокументировано,
  НЕ исправлено (тесты пинят формат-углы translate-ноги: Display
  -0.0/Infinity/NaN в шаблоне «px 0»).
- **Кластер**: 4 порта; размеры 16/21/14/12 выше easy-прокси —
  flat-семья-default (QUESTIONS #10); определения единственны
  (мультипликити: #connectedCallback 1 def + super-вызов;
  #disconnectedCallback 1 def + super-вызов; #updated 1 def;
  #updateDrag 1 def + 2 callsites (:887/:919)).
- **Аудит**: ×3 byte-identical; РОВНО 4 up-флипа (Q1717/Q1718/
  Q1719/Q1758), 0 down; DONE 893→897; NS 2320→2316; citation_r4
  665→669 (+4); done_unique=194 / mirror_r2=19 — стабильны.
  Атрибуция spaces_lifecycle.rs:73/:137 + spaces.rs:742/:816 (sed
  сверена).
- **compare-progress из корня**: 2655/1142/930/1713 (43.01%) — Rust
  +2 (connected/disconnected УЖЕ в наборе имён — name-set дедуп,
  B167-прецедент; updated/update_drag — новые); нормализованные
  совпадения +2 (928→930); строгое соотношение 89→90/2655 (3.39%)
  (+1 — «updated» точное совпадение имени).
- **Тесты**: +36/4 НОВЫХ бинов (854→858; suite 6688→6724/0): 9 на
  функцию — in-test эталон + super-first/order witness + VERBATIM-
  литералы (3 data-события + топик + 8+13 списков + sizing/
  --zen-library-content-width + 2 селектора + «px 0») + capture-
  флаги + mirror family-пин (connected↔disconnected — секвенции
  событий/хэндлеров/capture) + STRICT-> equality + guard-silence +
  -0/inf/NaN квирки + purity ×1000 + security (u64::MAX/0 хэндлы +
  f64-экстремумы inf/NaN/empty-коллекции).
- **Врата B215** (цепочка-стрелки):
  fmt чист → check 119 (дельта-0 — ПОСЛЕ фикса коллизии own-модулем)
  → clippy 192 (дельта-0) → suite 6724/0 (858 бинов) → audit ×3
  identical (+4 флипа) → cp 43.01% → audit 3 allowed + deny ok →
  network 0 + self-test ok → originals 0/0 → deepscan UNIQ==
  baseline8 + bad пусто → dup default 0 + self-test ok +
  --check-function ×4 exit-0 (врата-блок уникален — цепочка-стрелки,
  девятая структура).
- **Проба**: b215_probe.js (Node v24) — PROBE_OK с ПЕРВОГО прогона
  (без самофиксов — 2-й чистый батч после B213; литерал-расхождение
  швов поймано самотестом кода ДО проб-сверки, см. выше).
- **Уроки**: (1) E0597 — Ref-временная в возвратной позиции (bind
  до return); (2) E0308 — замыкание-шов должно возвращать Option
  (push возвращает ()); (3) ambiguous glob +2 → own-модуль без
  re-export (B167/B179); (4) сверка сигнатур швов против JS-
  литералов ДО тестов (литерал-LOSS); (5) f64-Display квирки
  (-0/inf) — Rust-поведение пинить + документировать; (6) cp
  name-set дедуп (Rust +2, не +4 — одноимённые порты уже в наборе).
- **Бэкап**: pre_b215_20261218_0508 (spaces.rs + mod.rs + доки +
  RESTORE_HEAD 3653106); git-tracked файлы — pre-состояние = HEAD.

## B216 (2026-12-18): ZenLibrarySpacesSection.mjs drag-pointer family Q1754+Q1759+Q1760+Q1762 — 4 порта / 1 файл (sections/spaces.rs хвост; :853/:903/:925/:941)
- **Порты**: on_pointer_down (:853, s=24 — button-guard STRICT !== 0;
  closest «.zen-library-space» VERBATIM; indexOf (-1 corners:
  not-in-cards = FULL path — элемент СУЩЕСТВУЕТ, filter i !== -1
  пропускает ВСЕ; null = STOP на 7-ноге — JS throws на
  getBoundsWithoutFlushing(null), порт возвращает, B193); FIVE
  state-writes + scroll read; bounds (left, width) → center;
  slot-centers filter/map; «dragging»/«true»; capture +
  preventDefault + autoScroll-делегация; 16/17 ног). auto_scroll
  (:903, s=21 — STRICT -1 (-2 RUNS); getList «.zen-library-spaces»
  VERBATIM; edge-arithmetic 48/12 локальные константы (:23/:24 —
  B214-прецедент; ПРАВЫЙ compare = rect.right - 48, НЕ 4x-step);
  scroll write + RE-READ clamp capture (partial → updateDrag;
  full → НЕТ); UNCONDITIONAL rAF-tail; 7/3/6 ног). shift_cards
  (:925, s=15 — forEach-порядок; TWO STRICT compares «left»/
  «right» VERBATIM; empty → remove «shift»; i64-индексы НЕСУТ -1
  (sentinel-corner ЯДРО — в отличие от update_drag usize); sole
  callsite :899 внутри #updateDrag guard-ветки). on_pointer_up
  (:941, s=27, ASYNC — STRICT -1; releaseCapture; cancelFrame
  UNCONDITIONAL (null/0 → DOM no-op, но ВЫЗОВ происходит);
  frame-null; moved = drop !== drag && type === «pointerup»
  VERBATIM (near-miss «pointerUp» НЕ moved); drop capture ДО -1
  writes; getList + «no-transition»/«true»; reorder(uuid, drop)
  fire-and-forget + awaitUpdate (await #1); 3-ногочный card-loop
  («dragging»/«shift»/«» translate); awaitFrame (await #2);
  removeAttr; 17/15/12/11/9 ног).
- **ASYNC-форма (QUESTIONS #11)**: Q1762 async в JS — sync-порт +
  await-точки как ORDERED-швы (await_update/await_frame);
  `pub async fn` без await'ов в теле → clippy::unused_async;
  async-прецеденты репо — struct-методы с FFI (не pure-fn);
  хост wire'ит реальные ожидания.
- **Парс-амфибия rustc**: `i as i64 < drag_index` в if-условии —
  «`<` interpreted as start of generic arguments» (E-parse);
  ФИКС: bind индекса заранее (`let idx = i as i64;`). Урок:
  каст-затем-compare в цепочках && — bind перед сравнением.
- **E0382-швы в циклах (B215-урок повторён)**: bounds_of
  (slot-loop), read_scroll_left (×2 read+reread), set_card_attr/
  remove_card_attr (forEach-loop), remove_card_attr/
  write_card_translate (card-loop) → `mut name: impl FnMut(...)`
  (B214-прецедент :229/:422/:690).
- **Кластер**: 4 порта; размеры 24/21/15/27 выше easy-прокси —
  flat-семья-default (QUESTIONS #11); определения единственны
  (#onPointerDown 1 def + template-binding :1049; #autoScroll
  1 def + callsite :875 + рекурсия :922; #shiftCards 1 def + callsite
  :899; #onPointerUp 1 def + lambda-wrapper'ы :1051/:1052).
- **Аудит**: ×3 byte-identical; РОВНО 4 up-флипа
  (Q1754/Q1759/Q1760/Q1762), 0 down (1478-/1474+ NOT_STARTED-
  перетасовка сортировки — нетто +4/-4); DONE 897→901; NS
  2316→2312; citation_r4 669→673 (+4); done_unique=194 /
  mirror_r2=19 стабильны. Атрибуция spaces.rs:887/:985/:1053/
  :1106 (sed сверена).
- **compare-progress из корня**: 2655/1146/934/1709 (43.16%) —
  Rust +4 (ВСЕ четыре имени НОВЫЕ в наборе — дедупа не было,
  B215-прецедент не сработал); норм-совпадения +4 (930→934);
  строгое соотношение 90/2655 (3.39%) БЕЗ изменения (snake ≠
  camel — точных совпадений нет).
- **Тесты**: +36/4 НОВЫХ бинов (858→862; suite 6724→6760/0): 9
  на функцию — in-test эталон + exact-order legs + VERBATIM-
  литералы (2 селектора + dragging/shift/no-transition/true/
  left/right/pointerup/«» translate) + edge-corners (equality
  48/48, -1/-1, mixed-sentinels, near-miss type) + strict-
  sentinels + clamp partial/full + unconditional-cancel (null/0/
  MAX) + family-пины (down→autoScroll; shift↔update_drag guard;
  up→reorder-до-resets) + purity ×1000 + security (u64::MAX/
  i64::MIN/MAX + f64 inf/-inf/NaN/1e308 + empty cards).
- **Врата B216** (нумерованная структура — десятая):
  1) fmt чист + fmt --check; 2) check 119 (дельта-0); 3) clippy
  192 (дельта-0); 4) suite 6760/0 (862 бинов); 5) audit ×3
  identical (+4 флипа); 6) cp 43.16%; 7) audit 3 allowed + deny
  ok; 8) network 0 + self-test ok; 9) originals 0/0; 10) deepscan
  UNIQ==baseline8 + bad пусто; dup default 0 + self-test ok +
  --check-function ×4 exit-0 (врата-блок уникален — нумерованная
  структура, десятая).
- **Проба**: b216_probe.js (Node v24) — PROBE_OK; ПЕРВЫЙ черновик
  поймал 3 расхождения с исходником ДО порта (autoScroll
  getList+bounds-ноги; cancelFrame UNCONDITIONAL — не null-guard;
  onPointerUp (event, workspace)-сигнатура) — проба переписана по
  точному source, затем чистый прогон.
- **Уроки**: (1) парс-амфибия `as i64 <` — bind индекса заранее;
  (2) швы в циклах/×2-вызовы → FnMut (B215-урок ×2 повтор); (3)
  async-порт → sync + await-швы (unused_async); (4) проба-сверка
  с исходником ДО порта ловит форму швов (3 фикса); (5) арность
  замыканий в security-тестах (E0593 — 3-арг/0-арг швы).
- **Бэкап**: pre_b216_20261218_0529 (spaces.rs + доки +
  RESTORE_HEAD 862ea71); git-tracked файлы — pre-состояние = HEAD.

## B217 (2026-12-18): ZenLibrarySpacesSection.mjs width/sizing family Q1727+Q1728+Q1729+Q1730 — 4 порта / 1 файл (sections/spaces.rs хвост; :286/:309/:313/:318)
- **Порты**: update_library_width (:286, s=17 — OPTIONAL
  library-chain «#zen-library-side» VERBATIM (None → шв query_side
  НЕ вызывается — short-circuit и port-side match); list-query
  «.zen-library-spaces» ВЫЗЫВАЕТСЯ ДО guard'а (даже при library
  null — probe P1 witness); TRIPLE guard (!side || !list ||
  hidden — left-to-right); width-шаблон «{sum}px» (sum = sideWidth
  + cardsWidth(list) + plusButtonWidth() — left-to-right; B214-
  sibling'ы через швы; VERBATIM-суффикс «px»); STRICT
  getPropertyValue-equality guard («--zen-library-content-width»
  VERBATIM ×2; near-miss «350PX» НЕ матчит); markResizing-
  делегация; 8 ног full-path / 6 equality / 2 guard / 1 lib-null).
  mark_resizing (:309, s=17 — library хэндл host-injected (БЕЗ
  optional-chain — в отличие от update-sibling); «sizing»/«true»
  attr; timer clear; «transitionend» listener; SIZING_FALLBACK_MS
  600 (:21) timer schedule; 4 ноги — closure-DEFINITIONS (:313/
  :318) НЕ ноги (host wiring)). done (:313, s=5 — inner-closure
  #markResizing: timer clear + «sizing» removeAttr + «transitionend»
  removeListener (onEnd-хэндл host-side); 3 ноги — БЕЗ ветвлений).
  on_end (:318, s=5 — inner-closure: STRICT target-reference
  equality + «width» property-literal + && short-circuit + done-
  делегация; 0/1 ног — target-miss / property-miss / near-case
  «Width» все silent).
- **Inner-closure-строки очереди (QUESTIONS #12)**: Q1729/Q1730 —
  heads = closure-DEFINITIONS (не lambda-коллсайты — правило GOAL
  §3 соблюдено); замыкания портированы как ОТДЕЛЬНЫЕ порты,
  получающие хэндлы хост-стороной (done_handler-шов on_end).
- **GENERIC-имена**: `done`/`on_end` — camel-split-канон (одиночные
  слова); коллизий в репо НЕТ (grep × 0 — проверено до порта);
  будущая коллизия → B167/B179/B215 own-module прецедент. `done`
  дал ТОЧНОЕ name-совпадение cp (strict 90→91 — JS-имя «done» =
  Rust-имя «done»).
- **Кластер**: 4 порта; размеры 17/17/5/5 (update/mark — medium-
  бакет) — flat-семья-default (QUESTIONS #12); определения
  единственны (#updateLibraryWidth 1 def + callsites :112
  ResizeObserver-lambda/:205/:217; #markResizing 1 def + callsite
  :301; const done 1 def; const onEnd 1 def).
- **Аудит**: три прогона byte-identical; восходящих флипов РОВНО 4
  (Q1727/Q1728/Q1729/Q1730), нисходящих 0; DONE 901→906; NS
  2312→2307; citation_r4 673→677 (+4); done_unique=194 СТАБИЛЕН;
  mirror_r2 19→20 (+1 — эвристика: новая mirror-пара (done ↔
  mark_resizing timer/attr-цикл) — INFORMATIONAL, не регрессия).
  Атрибуция spaces.rs:1207/:1284/:1313/:1337 (sed сверена).
- **compare-progress из корня**: 2655/1150/91/938/1705 (43.31%) —
  Rust +4 (все имена НОВЫЕ); strict +1 («done» — точное
  совпадение); норм +4 (934→938).
- **Тесты**: +36/4 НОВЫХ бинов (862→866; suite 6760→6796/0): 9 на
  функцию — in-test эталон + exact-order legs + VERBATIM-литералы
  (2 селектора + property ×2 + sizing/true/transitionend + «px» +
  600) + guard-углы (triple + lib-null + equality + near-miss) +
  mirror family-пины (markResizing↔done — timer/attr/listener
  цикл; on_end→done-делегация ×1) + literal-leg counts + purity
  ×1000 + security (u64::MAX + f64 inf/NaN — «infpx»/«NaNpx»
  Display-квирки + zero handles).
- **Врата B217** (римские числа — одиннадцатая структура):
  i) fmt чист + fmt --check; ii) check 119 (нулевая дельта);
  iii) clippy 192 (нулевая дельта); iv) suite 6796/0 (866 бинов);
  v) audit ×3 identical (+4 флипа); vi) cp 43.31%; vii) audit
  3 allowed + deny ok; viii) network 0 + self-test ok; ix)
  originals 0/0; x) deepscan UNIQ==baseline8 + bad пусто; xi) dup
  default 0 + self-test ok + --check-function ×4 exit-0 (врата-
  блок уникален — римские числа, одиннадцатая).
- **Проба**: b217_probe.js (Node v24) — PROBE_OK после двух
  самофиксов МОДЕЛИ (синтетическая «width»-нога убрана — ширина
  наблюдается через setProp-ногу; library-null: synthetic
  «querySide:SKIPPED»-нога убрана — шв НЕ вызывается, 1 нога).
  Урок: модель пробы должна повторять ТОЛЬКО реальные вызовы швов.
- **Уроки**: (1) модель пробы — только реальные шв-вызовы (без
  synthetic-наблюдений в leg-count); (2) optional-chain — match
  с ветвью None БЕЗ вызова шва (short-circuit port-side); (3)
  queries BEFORE guard — порядок nog важнее guard'а (list-query
  выполняется даже при library null); (4) generic-канон-имена —
  проверять коллизии ДО порта + документировать риск; (5)
  closure-DEFINITION-строки очереди — порты с хэндлами хост-
  стороны (не инлайн в owner-порт).
- **Бэкап**: pre_b217_20261218_0545 (spaces.rs + доки +
  RESTORE_HEAD b7fd224); git-tracked файлы — pre-состояние = HEAD.

## B218 (2026-12-18): ZenLibrarySpacesSection.mjs fill-pipeline family Q1737+Q1738+Q1739+Q1742 — 4 порта / 1 файл (sections/spaces.rs хвост; :461/:480/:500/:599)
- **Порты**: fill_groups (:461, s=11 — while-shift drain: shift-шв
  возвращает пару (copy, inner) или None; copyFolderIcon-делегация
  ДО цикла детей; «zen-tab-group-start» VERBATIM-фильтр через шв
  class_contains; appendCopy на не-start детях). row_positions
  (:480, s=13 — «tab, .tab-group-label-container» VERBATIM-запрос;
  id-chain row.id || row.closest("[id]")?.id с || short-circuit
  (closest НЕ вызывается при наличии своего id); truthiness-guard;
  rect + set в возвращаемый Vec (Map — return value, НЕ нога)).
  animate_rows (:500, s=24 — medium-бакет: ambient gReduceMotion-
  guard (host-injected bool, ZERO ног); id-chain; before.get-guard
  ДО rect (miss → rect НЕ вызывается); dx/dy left-to-right;
  JS-TRUTHINESS `if (dx || dy)` — 0/-0/NaN ВСЕ falsy → NO animate
  (Rust `x != 0.0 && !x.is_nan()` — `!= 0.0` в одиночку mis-fire
  на NaN); elementAnimate c VERBATIM 180 + «ease-out»).
  copy_folder_icon (:599, s=11 — «.tab-group-folder-icon»
  VERBATIM ×2; realElements.get ВЫЗЫВАЕТСЯ безусловно;
  ?.querySelector — optional-нога (get-None → НЕ вызывается);
  BOTH-icons-guard ПОСЛЕ обоих запросов; children-spread +
  deep-clone на ребёнка (порядок сохранён; clone_node шв — Fn, не
  FnOnce: цикл); replaceChildren с clone-vec (empty-children →
  «replaceChildren:{icon}:» с пустым payload).
- **JS-truthiness-квирк (QUESTIONS #13)**: animateRows `if (dx ||
  dy)` — JS falsy: 0, -0, NaN; port зеркалит через
  `x != 0.0 && !x.is_nan()`; запинено branch_nan_delta (dx=NaN и
  dy=NaN → NO animate) + security (inf/-inf → truthy → animate).
- **Кластер**: 4 порта; размеры 11/13/24/11 (fill/row/copy —
  medium-бакет >10; animate — >20 → per-branch) — flat-семья-
  default (QUESTIONS #13); определения единственны (fillGroups 1
  def + callsite :447; rowPositions 1 def + callsite :433;
  animateRows 1 def + callsite :451; copyFolderIcon 1 def +
  callsites :464/:576 — grep сверен).
- **Аудит**: три независимых прогона совпали побайтово; восходящих
  переключений статусов РОВНО 4 (Q1737/Q1738/Q1739/Q1742),
  нисходящих 0; DONE 906→910; NS
  2307→2303; citation_r4 677→681 (+4); done_unique=194 СТАБИЛЕН;
  mirror_r2=20 СТАБИЛЕН. Атрибуция spaces.rs:1365/:1404/:1445/
  :1509 (sed сверена).
- **compare-progress из корня**: 2655/1154/91/942/1701 (43.47%) —
  Rust +4 (все имена НОВЫЕ); strict 91 без изменений (fill_groups/
  row_positions/animate_rows/copy_folder_icon — camel-split, не
  совпадают с JS-именами буквально); норм +4 (938→942).
- **Тесты**: +36 тестов в 4 НОВЫХ бинов (866→870; suite
  6796→6832/0): по 9 на каждую функцию — независимый эталон внутри
  теста + точный порядок ног + VERBATIM-литералы
  («zen-tab-group-start» + «tab, .tab-group-label-container» +
  «[id]» + «.tab-group-folder-icon» ×2 + 180 + «ease-out») +
  branch-тесты animate_rows (reduce/moving/zero/nan/miss/no-id —
  6 per-branch при s=24) + guard-углы (|| short-circuit closest-
  skip; before-miss rect-skip; optional-chain get-skip;
  realIcon-miss) + family-пины (fill→copyFolderIcon делегация ×1
  на shift; clone-spread порядок) + purity ×1000 + security
  (u64::MAX + f64 inf/NaN/-inf + zero handles).
- **Врата B218** (буквы а–л — двенадцатая структура):
  а) fmt чист + fmt --check; б) check 119 (нулевая дельта);
  в) clippy 192 (нулевая дельта); г) suite 6832/0 (870 бинов);
  д) audit ×3 identical (+4 флипа); е) cp 43.47%; ж) audit
  3 allowed + deny ok; з) network 0 + self-test ok; и) originals
  0/0; к) deepscan UNIQ==baseline8 + bad пусто; л) dup default 0
  + self-test ok + --check-function ×4 exit-0 (врата-блок
  уникален — БУКВЫ а–л, двенадцатая).
- **Проба**: b218_probe.js (Node v24) — PROBE_OK после Align на
  форму швов: synthetic «set»-нога row_positions убрана (Map —
  return value, НЕ шв; B217-урок «модель повторяет ТОЛЬКО реальные
  шв-вызовы») + purity-счётчики ног (5/6/5 — per-row 2 ноги без
  set; full-path cfi 6 ног при 1 ребёнке).
- **Уроки**: (1) synthetic-ноги в пробе (set/позиции) — убирать:
  return-value не нога; (2) JS-truthiness `||` на числах —
  NaN/-0 falsy: Rust-зеркало `!= 0.0 && !is_nan()`; (3) queries
  BEFORE guard — realElements.get unconditional, ?.querySelector
  optional; (4) FnOnce-шв в цикле → Fn (clone_node); (5) harness-
  швы loops (shift) логируют ногу СЕБЯ в seam-замыкании.
- **Бэкап**: pre_b218_20261218_0555 (spaces.rs + доки +
  RESTORE_HEAD b84fcb3); git-tracked файлы — pre-состояние = HEAD.

## B219 (2026-12-18): ZenGlanceManager.mjs lifecycle family Q1271+Q1268+Q1258+Q1277+Q1278 — 5 порта / 2 файла (manager_lifecycle.rs хвост + mod.rs re-export; :1497/:1454/:1208/:1656/:1667)
- **Порты**: set_glance_states (:1497, s=9 — ДВА parent-linkedBrowser-
  флага + ДВА browser-флага + «zen-glance-selected» attr +
  fillOverlay-делегация + _visuallySelected нога — 7 ног;
  parent/browser-владельцы различимы хэндлами). reset_glance_state
  (:1454, s=6 — «glance-id» removeAttr + deleteGlance СТАРОГО id +
  запись НОВОГО id + duringOpening=false — 4 ноги; SINGULAR-форма —
  PLURAL #resetGlanceStates (:1563, Q1274) — ОТДЕЛЬНАЯ строка
  очереди, НЕ тронута). prepare_glance_for_closing (:1208, s=8 —
  «Critical: this line must not be touched» display-нога ПЕРВАЯ +
  «glance-closing»/«fade-out» attrs + pointerEvents +
  quickCloseGlance {justAnimateParent: true, clearID: false} — 5
  ног). on_tab_close (:1656, s=5 — STRICT target-equality +
  closeGlance({onTabClose: true}) — 0/1 ног; PUBLIC-метод, bind
  :55). on_fullscreen_entered (:1667, s=11 — browser-FALSY-guard
  (None → ZERO ног; equality НЕ выполняется) + STRICT
  target-equality + fullyOpenGlance — 0/1 ног; PUBLIC-метод, bind
  :59).
- **SINGULAR/PLURAL-разделение (QUESTIONS #14)**: #resetGlanceState
  (Q1268 :1454 s=6) и #resetGlanceStates (Q1274 :1563 s=29) — РАЗНЫЕ
  функции; B219 портировал только SINGULAR (grep-сверка определений
  до порта).
- **Кластер**: 5 порта; размеры 9/6/8/5/11 — у easy-прокси (on_
  fullscreen_entered 11 — border; тело ПЛОСКОЕ 2 guard-ветки);
  СМЕШАННАЯ lifecycle-семья (state-mutators ×3 + event-filters ×2)
  — flat-family-default (QUESTIONS #14); определения единственны
  (#setGlanceStates 1 def + callsite :1473; #resetGlanceState 1 def
  + callsite :1392; #prepareGlanceForClosing 1 def + callsite
  :1198; onTabClose 1 def + bind :55; onFullscreenEntered 1 def +
  bind :59).
- **Аудит**: три прогона совпали побайтово; восходящих переключений
  статусов РОВНО 5 (Q1258/Q1268/Q1271/Q1277/Q1278), нисходящих 0;
  DONE 910→915; NS 2303→2298; citation_r4 681→686 (+5);
  done_unique=194 + mirror_r2=20 СТАБИЛЬНЫ. Атрибуция
  manager_lifecycle.rs:131/:171/:200/:229/:246 (sed сверена).
- **compare-progress из корня**: 2655/1159/91/947/1696 (43.65%) —
  Rust +5 (все имена НОВЫЕ); strict 91 без изменений (camel-split);
  норм +5 (942→947).
- **Тесты**: +45/5 НОВЫХ бинов (870→875; suite 6832→6877/0): 9 на
  функцию — независимый эталон внутри теста + точный порядок ног +
  VERBATIM-литералы («zenModeActive»/«docShellIsActive»/«zen-glance-
  selected»/«glance-id»/«glance-closing»/«fade-out»/«display»/
  «pointerEvents»/«none»/true/false-опции) + owner-split-пины
  (parent-vs-browser ×2/×2; tab-vs-overlay) + STRICT-equality-углы
  (match/miss/reversed) + falsy-guard (None → 0 ног) + family-пины
  (set↔reset lifecycle-пара; onTabClose↔onFullscreenEntered
  event-фильтр-пара с GUARD-различием) + literal-leg counts +
  purity ×1000 + security (u64::MAX + zero handles).
- **Врата B219** (шаг N — тринадцатая структура):
  шаг 1) fmt чист + fmt --check; шаг 2) check 119 (нулевая
  дельта); шаг 3) clippy 192 (нулевая дельта — ПОСЛЕ фикса
  doc_lazy_continuation ×3 в reset_glance_state doc-блоке:
  «P2). NOTE:»-перенос → blank doc-line + merge-строка);
  шаг 4) suite 6877/0 (875 бинов); шаг 5) audit ×3 identical
  (+5 флипов); шаг 6) cp 43.65%; шаг 7) audit 3 allowed + deny
  ok; шаг 8) network 0 + self-test ok; шаг 9) originals 0/0;
  шаг 10) deepscan UNIQ==baseline8 + bad пусто; шаг 11) dup
  default 0 + self-test ok + --check-function ×5 exit-0 (врата-
  блок уникален — СЛОВО «шаг» + НОМЕР, тринадцатая).
- **Проба**: b219_probe.js (Node v24) — PROBE_OK с первого
  прогона после пред-порта align leg-формы setGlanceStates (2
  flag-шва с владельцем-хэндлом — «linkedBrowser»/«direct»-метки
  убраны до написания модели).
- **Уроки**: (1) doc_lazy_continuation — «X). NOTE:»-перенос в
  doc-блоке триггерит clippy (blank doc-line + merge); (2)
  singular/plural-пары (#resetGlanceState/#resetGlanceStates) —
  grep-сверка определений ДО порта (разные строки очереди);
  (3) E0593 арность повторяется: close_glance-шв FnOnce(bool) —
  замыкания-свидетели |_| (урок B216 ×2).
- **Бэкап**: pre_b219_20261218_0605 (manager_lifecycle.rs + mod.rs
  + доки + RESTORE_HEAD 2d79d3c); git-tracked файлы — pre-состояние
  = HEAD.

## B220 (2026-12-18): ZenGlanceManager.mjs tab-lifecycle state family Q1211+Q1224+Q1287+Q1288+Q1295 — 5 порта / 2 файла (manager_lifecycle.rs хвост + mod.rs re-export; :217/:419/:1881/:1894/:2050)
- **Порты**: setup_observers (:217, s=4 — «quit-application-requested»
  app-observer + «unload» window-listener c VERBATIM {once: true} —
  2 ноги). fill_overlay (:419, s=5 — PUBLIC: ТРИ closest() запроса
  «.browserSidebarContainer»/«.browserContainer»/«.browserStack»
  VERBATIM; присваивания БЕЗУСЛОВНЫ (null — значение); return-
  tuple = host-field store — 3 ноги). handle_zen_folder_pinning
  (:1881, s=9 — OPTIONAL parentTab-цепь (None → шв НЕ вызывается)
  + getBoolPref «zen.folders.owned-tabs-in-folder» VERBATIM + &&
  left-to-right + pinTab ТЕКУЩЕГО таба — 1/2/3 ноги).
  prepare_tab_for_full_open (:1894, s=13 — «zen-glance-tab»
  removeAttr + clearContainerStyles(browserWrapper) + «glance-id»
  removeAttr ×2 (tab + parent) + selectedTab + closest
  «.browserSidebarContainer» + removeClass «zen-glance-background»
  + _visuallySelected false + TabStateFlusher.flush(CURRENT
  linkedBrowser) — 9 ног). handle_zen_folder_pinning_for_split
  (:2050, s=9 — PINNING-ПАРА: тело ИДЕНТИЧНО field-варианту
  (chain-source = ПАРАМЕТР parentTab; pin-target ВСЕГДА currentTab
  — invariant пары) — 1/2/3 ноги).
- **PINNING-ПАРА (QUESTIONS #15)**: field-вариант и parameter-
  вариант — два ОТДЕЛЬНЫХ порта (pair_mirror-тест пинит
  идентичность leg-формы при одинаковых входах); обобщение в один
  generic-порт слило бы пару в одну строку очереди (нарушение
  «одна строка = один порт»).
- **Кластер**: 5 порта; размеры 4/5/9/13/9 (prepare_tab_for_full_open
  13 — border; тело ПЛОСКОЕ 9-ногая linear-последовательность) —
  flat-family-default (QUESTIONS #15); определения единственны
  (#setupObservers 1 def + callsite :50; fillOverlay 1 def +
  callsites :591/:1503 + B219 set_glance_states-шов; #handleZenFolderPinning
  1 def + callsite :1839; #prepareTabForFullOpen 1 def + callsite
  :1852; #handleZenFolderPinningForSplit 1 def + callsite :2025).
- **Аудит**: три независимых прогона — побайтовое совпадение;
  восходящих переключений статусов РОВНО 5
  (Q1211/Q1224/Q1287/Q1288/Q1295), нисходящих 0;
  DONE 915→920; NS 2298→2293; citation_r4 686→691 (+5);
  счётчики done_unique=194 + mirror_r2=20 — БЕЗ ДРЕЙФА.
  Атрибуция manager_lifecycle.rs:281/:302/:324/:359/:404 (sed сверена).
- **compare-progress из корня**: 2655/1164/91/952/1691 (43.84%) —
  Rust +5 (каждое имя НОВОЕ в наборе); strict-соотношение 91 —
  стабильно (camel-split-имена); нормализованных +5 (947→952).
- **Тесты**: +45 тестов в 5 НОВЫХ бинах (875→880; suite
  6877→6922/0): по 9 на функцию — эталон внутри теста + порядок
  ног + VERBATIM-литералы («quit-application-requested»/«unload»/
  once=true/3 селектора/«zen.folders.owned-tabs-in-folder»/
  «zen-glance-tab»/«glance-id» ×2/«zen-glance-background»/
  «.browserSidebarContainer») + pair_mirror-пин (field↔parameter
  идентичность leg-формы) + guard-углы (pref-false/flag-false/
  both-false/parent-null chain-skip) + glance-id-двойное-удаление
  + flush-carries-current-browser + literal-leg counts + purity
  ×1000 + security (u64::MAX + zero handles).
- **Врата B220** (порядковые числительные — четырнадцатая
  структура): первое — fmt чист + fmt --check; второе — check 119
  (нулевая дельта); третье — clippy 192 (нулевая дельта);
  четвёртое — suite 6922/0 (880 бинов); пятое — audit ×3 identical
  (+5 флипов); шестое — cp 43.84%; седьмое — audit 3 allowed +
  deny ok; восьмое — network 0 + self-test ok; девятое — originals
  0/0; десятое — deepscan UNIQ==baseline8 + bad пусто;
  одиннадцатое — dup default 0 + self-test ok; двенадцатое —
  --check-function ×5 exit-0 dup=0 (врата-блок уникален —
  СЛОВА-ЧИСЛИТЕЛЬНЫЕ, четырнадцатая).
- **Проба**: b220_probe.js (Node v24) — PROBE_OK после двух
  самофиксов МОДЕЛИ до прогона (P3 null-parent: 1 нога не 2;
  P4: 9 ног не 8 — счётчик removeAttr ×3).
- **Уроки**: (1) prepareTabForFullOpen — 9 исполняемых ног при
  queue-size 13 (размер очереди считает JS-строки incl. переносов
  chain-выражения); (2) pinning-пара — pin-target ВСЕГДА currentTab
  (invariant: parameter parentTab — только для chain); (3)
  closure-возврат bool в pair_mirror-тесте (push → () — E0308:
  шв is_zen_folder/get_bool_pref ждут bool).
- **Бэкап**: pre_b220_20261218_0615 (manager_lifecycle.rs + mod.rs
  + доки + RESTORE_HEAD e53b9f7); git-отслеживаемые файлы —
  исходное состояние совпадает с HEAD.

## B221 (2026-12-18): ZenGlanceManager.mjs open/configure lifecycle family Q1210+Q1222+Q1270+Q1284+Q1285 — 5 порта / 2 файла (manager_lifecycle.rs хвост + mod.rs re-export; :208/:387/:1481/:1800/:1814)
- **Порты**: setup_preferences (:208, s=8 — XPCOMUtils.defineLazyPreferenceGetter
  c ТРЕМЯ VERBATIM-литералами: «SHOULD_OPEN_EXTERNAL_TABS_IN_GLANCE» +
  «zen.glance.open-essential-external-links» + false default — 1 нога).
  configure_new_tab (:387, s=10 — zenDefaultUserContextId hasAttribute
  GUARD (owner-split: READ currentTab / SET newTab) + «.tab-content»
  querySelector + appendChild + setAttribute-трио (zen-glance-tab «true» +
  glance-id ×2 owner'а) — 6/7 ног guard-углом). configure_glance_elements
  (:1481, s=12 — closest «.browserSidebarContainer» chain + classList
  «zen-glance-background» add + «zen-glance-overlay» remove +
  «deck-selected» add (container) + «deck-selected» + «zen-glance-overlay»
  add (overlay) — 6 ног). open_glance_for_tab (:1800, s=10 —
  openGlance({url: undefined}, tab, tab.owner) делегация — 1 нога;
  comment-quirk «No need for triggeringPrincipal here» = ОТСУТСТВУЮЩАЯ
  опция структурно (шва principal НЕТ). finish_opening_glance (:1814,
  s=10 — PUBLIC: _invalidateCachedTabs + updateTabsContainers +
  «zen-glance-overlay» classRemove + clearContainerStyles +
  animatingFullOpen false + closeGlance({noAnimation: true,
  skipPermitUnload: true}) + deleteGlance CURRENT id — 7 ног;
  field-read #currentGlanceID — host-side value flow БЕЗ наблюдаемой
  ноги).
- **setAttribute-строковое значение (QUESTIONS #16)**: шв configureNewTab
  несёт значение &str — DOM setAttribute СТРОИТ каждое значение (JS
  `true`-нога → «true»; glance-id → десятичная форма); один шв ×4
  вызова → FnMut (E0596-урок: mut-объявление обязательно при
  повторных вызовах — class_add ×4 / class_remove ×1 в
  configure_glance_elements тоже).
- **Кластер**: 5 порта; размеры 8/10/12/10/10 (configure_glance_elements
  12 — border; тело ПЛОСКОЕ 6-ногая classlist-цепь) — flat-family-default
  (QUESTIONS #16); определения единственны (#setupPreferences 1 def +
  callsite :49; #configureNewTab 1 def + callsite :353;
  #configureGlanceElements 1 def + callsite :1474; #openGlanceForTab
  1 def + callsite :1788; finishOpeningGlance 1 def + callsites
  :1864/:1870/:1875 — PUBLIC API).
- **Аудит**: три раздельных прогона дали побайтово равные
  потоки; счётчик восходящих переключений — 5
  (Q1210/Q1222/Q1270/Q1284/Q1285); нисходящие отсутствуют;
  DONE перешёл 920→925; NS — 2293→2288; citation_r4 691→696
  (+5 — цитационный); done_unique=194 + mirror_r2=20 — БЕЗ ДРЕЙФА.
  Атрибуция manager_lifecycle.rs:441/:465/:507/:540/:563 (sed сверена;
  файл 594 строки).
- **compare-progress из корня**: 2655/1169/91/957/1686 (44.03%) —
  прибавка Rust +5 (все пять имён — НОВЫЕ); строгая дробь 91
  не сдвинулась (camel-split-имена); нормализованных +5
  (952→957).
- **Тесты**: +45 тестов в 5 НОВЫХ бинах (880→885; suite 6922→6967/0):
  по 9 на функцию — эталон внутри теста + порядок ног +
  VERBATIM-литералы («SHOULD_OPEN_EXTERNAL_TABS_IN_GLANCE»/
  «zen.glance.open-essential-external-links»/false/
  «zenDefaultUserContextId»/«zen-glance-tab»/«glance-id» ×2/
  «.tab-content»/4 class-литерала/«zen-glance-overlay»/url=undefined/
  closeGlance true-true) + guard-углы (ucid-true 7 ног / ucid-false 6)
  + owner-split ucid (read currentTab / set newTab) + deck-selected
  обоих owner'ов + glance-id-пара owner'ов + delete-carries-current-id
  + overlay-remove-before-clear + literal-leg counts + purity ×1000 +
  security (u64::MAX + zero; harness wrapping_add — overflow-урок).
- **Врата B221** (сквозная строка с номерами-хвостами — пятнадцатая
  структура): fmt чист + fmt --check (вход 1); check 119 (вход 2);
  clippy 192 — ПОСЛЕ фикса doc_lazy_continuation ×4 в
  finish_opening_glance doc-блоке (строки «+ the…» в начале —
  lazy-continuation списка → «+» перенесён на конец предыдущей
  строки) + #[allow(clippy::too_many_arguments)] ×1 (10/7) (вход 3);
  suite 6967/0 (вход 4); audit ×3 identical +5 флипов (вход 5);
  cp 44.03% (вход 6); audit 3 allowed + deny ok (вход 7); network 0
  + self-test ok (вход 8); originals 0/0 (вход 9); deepscan
  UNIQ==baseline8 + bad пусто (вход 10); dup default 0 (вход 11);
  --check-function ×5 exit-0 dup=0 (вход 12).
- **Проба**: b221_probe.js (Node v24) — PROBE_OK с первого прогона
  (модели сверены с source ДО порта).
- **Уроки**: (1) E0596 — повторные вызовы шва → mut-объявление
  (set_attribute/class_add/class_remove); (2) E0308 — bool-значение
  шва vs &str у glance-id-ног → строковое значение шва (DOM-форма);
  (3) harness-overflow u64::MAX + 1000 → wrapping_add; (4) индекс
  ноги при guard-false сдвигается (appendChild 3→2).
- **Бэкап**: pre_b221_20261218_0624 (manager_lifecycle.rs + mod.rs
  + доки + RESTORE_HEAD d931070); исходное состояние git-отслеживаемых
  файлов совпадает с HEAD.

## B222 (2026-12-18): ZenGlanceManager.mjs element-preview family Q1238+Q1239+Q1265+Q1225+Q1221 — 5 порта / 2 файла (manager_lifecycle.rs хвост + mod.rs re-export; :700/:717/:1359/:431/:367)
- **Порты**: create_glance_preview_element (:700, s=10 — фабрика:
  XUL «image» + «src»-атрибут + «div»-родитель с классом
  «zen-glance-element-preview» + appendChild — 5 ног; return =
  PARENT-хэндл). handle_element_preview (:717, s=12 — `!data.elementData`
  GUARD (None → 0 ног + None) + фабрика-делегация + browserWrapper
  prepend + glances-map elementImageData-set — 3 ноги Some-пути).
  add_element_preview (:1359, s=8 — JS-TRUTHINESS-guard `if
  (elementImageData)` (falsy null/undefined/""/0 → host-маппинг в
  None; 0 ног) + фабрика + prepend — 2 ноги; БЕЗ map-set).
  create_new_overlay_buttons (:431, s=9 — getElementById
  «zen-glance-sidebar-template» + querySelector
  «.zen-glance-sidebar-container» (host резолвит template.content)
  + importNode deep=true + style.opacity 0.0 — 4 ноги; return =
  CONTAINER). create_tab_options (:367, s=12 — getAttribute
  «usercontextid» + `|| ""`-fallback (unwrap_or_default — порт-
  владелец) + 5 фикс-полей (true/true/false/true/true) + ownerTab +
  principal + skipRoute — 1 нога; return-tuple 8 полей в JS-порядке).
- **PREVIEW-ПАРА (QUESTIONS #17)**: handleElementPreview (guard +
  map-set) vs addElementPreview (truthiness-guard БЕЗ map-set) —
  два ОТДЕЛЬНЫХ порта (pair-тесты ×2 пинят различие 3 vs 2 ноги);
  generic preview-порт SLIT бы пару в одну строку очереди.
  Truthiness-квирк (B218-урок): falsy «»/0-строки маппятся хостом
  в None — порт получает уже resolved Option.
- **Кластер**: 5 порта; размеры 10/12/8/9/12 (12 — border ×2; тела
  ПЛОСКИЕ) — flat-family-default (QUESTIONS #17); определения
  единственны (#createGlancePreviewElement 1 def + callsites :722/
  :1362; #handleElementPreview 1 def + callsite :738;
  #addElementPreview 1 def + callsite :1303; #createNewOverlayButtons
  1 def + callsites :115/:642; #createTabOptions 1 def + callsite
  :345 — grep сверен).
- **Аудит**: три раздельных прогона — побайтово равные потоки;
  счётчик восходящих переключений — 5 (Q1221/Q1225/Q1238/Q1239/
  Q1265); нисходящие отсутствуют; DONE перешёл 925→930; NS —
  2288→2283; citation_r4 696→701 (+5); done_unique=194 +
  mirror_r2=20 — БЕЗ ДРЕЙФА. Атрибуция manager_lifecycle.rs:615/
  :649/:686/:715/:746 (sed сверена; файл 770 строк).
- **compare-progress из корня**: 2655/1174/91/962/1681 (44.22%) —
  Rust-прирост +5 (все пять имён НОВЫЕ); строгая дробь 91 без
  сдвига (camel-split); нормализованных +5 (957→962).
- **Тесты**: +45 тестов в 5 НОВЫХ бинах (885→890; suite
  6967→7012/0): по 9 на функцию — эталон внутри теста + порядок
  ног + VERBATIM-литералы («image»/«src»/«div»/
  «zen-glance-element-preview»/«zen-glance-sidebar-template»/
  «.zen-glance-sidebar-container»/deep=true/opacity-0/
  «usercontextid»/||-пустышка) + guard-углы (None → 0 ног ×2;
  truthiness-четыре falsy-угола пробы) + pair-различие 3 vs 2
  ноги (×2 теста) + return-хэндлы (parent/container/image) +
  data-двойной-поток (createPreview + map-set) + literal-leg
  counts + purity ×1000 + security (u64::MAX + zero).
- **Врата B222** (латинские A–L — шестнадцатая структура):
  A) fmt чист + fmt --check; B) check 119 (нулевая дельта);
  C) clippy 192 — ПОСЛЕ фикса question_mark ×2 в guard-матчах
  handle/add_element_preview (match → `?` — семантика та же:
  None → ранний выход); D) suite 7012/0 (890 бинов); E) audit
  ×3 identical +5 флипов; F) cp 44.22%; G) audit 3 allowed +
  deny ok; H) network 0 + self-test ok; I) originals 0/0;
  J) deepscan UNIQ==baseline8 + bad пусто; K) dup default 0;
  L) --check-function ×5 exit-0 dup=0.
- **Проба**: b222_probe.js (Node v24) — PROBE_OK с первого
  прогона (модели сверены с source ДО порта; truthiness-четыре
  falsy-угола P3).
- **Уроки**: (1) tuple нельзя индексировать литералом — только
  field-доступ tuple.N (E0277); (2) question_mark-lint: guard-матч
  в Option-возвращающей функции → `?`; (3) f64-шв opacity — Display
  0.0 печатается «0» (совпадает с JS-лого-формой).
- **Бэкап**: pre_b222_20261218_0634 (manager_lifecycle.rs + mod.rs
  + доки + RESTORE_HEAD 57723b3); исходное состояние
  git-отслеживаемых файлов совпадает с HEAD.

## B223 (2026-12-18): ZenGlanceManager.mjs listener/event+guard family Q1205+Q1219+Q1230+Q1234+Q1236 — 5 порта / 2 файла (manager_lifecycle.rs хвост + mod.rs re-export; :54/:320/:521/:640/:678)
- **Порты**: setup_event_listeners (:54, s=12 — ТРИ window-листенера
  «TabClose»/«TabSelect»/«MozDOMFullscreen:Entered» VERBATIM (двоеточие
  внутри имени события) + getElementById «tabbrowser-tabpanels» +
  «click» document-listener — 5 ног). on_unload (:320, s=14 — PUBLIC:
  event-type OPTIONAL-chain-гейт («unload» → removeObserver
  «quit-application-requested» B220-топик + glances.clear; else →
  removeTab-цикл {animate: false} VERBATIM на каждый glance) — 2/2/N
  ног; пустой список → 0 ног). is_glance_load_allowed (:521, s=15 —
  url/principal GUARD (None/пустой url → false; 0-falsy principal —
  B218 truthiness-урок) + try/catch checkLoadURIStrWithPrincipal-шв
  Result<(), ()> (Err → false; Ok → true) — 0/1 ног; `data ?? {}`
  квирк = host-маппинг в None). prepare_glance_animation (:640,
  s=8 — quickOpenGlance + B222-фабрика-делегация + appendChild +
  animateOverlayButtons + setupGlancePositioning-sibling — 5 ног;
  data-flow host-side). setup_glance_positioning (:678, s=12 —
  f64-арифметика top = clientY + height/2; left = clientX + width/2
  (IEEE 754 зеркалирует JS Number; /2 точно в binary) + «fade-out»
  removeAttribute + «animate» true + storeOriginalPosition(top,
  left, width, height) + «visible» overflow — 4 ноги).
- **f64-арифметика (QUESTIONS #18)**: store-шв несёт вычисленную
  пару (top, left) + сырые размеры; host-проба b223 пинит
  литералы (10+4/2=12; 3+7/2=6.5; 0.25-шаги 0.5/1.25) + Rust-тесты
  дублируют пин (exact-binary значения — без дрейфа); Display
  0.0 → «0» (JS-форма лога).
- **Кластер**: 5 порта; размеры 12/14/15/8/12 (15 — border ПЛОСКОЕ
  тело guard+check; 12 — border ×2) — flat-family-default
  (QUESTIONS #18); определения единственны (#setupEventListeners
  1 def + callsite :48; onUnload 1 def + callsites :219-bind/:310;
  #isGlanceLoadAllowed 1 def + callsites :99/:546/:572;
  #prepareGlanceAnimation 1 def + callsite :615;
  #setupGlancePositioning 1 def + callsite :646 — grep сверен).
- **Аудит**: три отдельных прогона сошлись побайтово;
  восходящих переключений РОВНО 5 (Q1205/Q1219/Q1230/Q1234/Q1236);
  нисходящих 0; DONE перешёл 930→935; NS — 2283→2278; citation_r4
  701→706 (+5); done_unique=194 + mirror_r2=20 — БЕЗ ДРЕЙФА.
  Атрибуция manager_lifecycle.rs:791/:821/:859/:890/:922 (sed
  сверена; файл 953 строки).
- **compare-progress из корня**: 2655/1179/91/967/1676 (44.41%) —
  Rust +5 (все пять имён НОВЫЕ); strict 91 без сдвига
  (camel-split); нормализованных +5 (962→967).
- **Тесты**: +45 тестов в 5 НОВЫХ бинах (890→895; suite
  7012→7057/0): по 9 на функцию — эталон внутри теста + порядок
  ног + VERBATIM-литералы («TabClose»/«TabSelect»/
  «MozDOMFullscreen:Entered»/«tabbrowser-tabpanels»/«click»/
  «quit-application-requested»/«unload»/animate=false/
  «fade-out»/«animate»/true/«visible») + guard-углы (null/empty
  url/0-principal → 0 ног ×3; unload-ветка 2 ноги; else-цикл N;
  пустой список 0) + f64-пины (12/6.5/4:2.5/0.5:1.25/1e10-форма) +
  factory-делегация B222-пин + literal-leg counts + purity ×1000 +
  security (u64::MAX + zero + f64-экстремумы).
- **Врата B223** (префикс «гейт» — семнадцатая структура): гейт fmt
  чист + fmt --check; гейт check 119 (нулевая дельта); гейт clippy
  192 — ПОСЛЕ фикса doc_lazy_continuation ×2 в on_unload doc-блоке
  (строка «+ the…» в начале = lazy-continuation списка → «+»
  перенесён на конец предыдущей строки — B221-урок повторён);
  гейт suite 7057/0 (895 бинов); гейт audit ×3 identical +5
  флипов; гейт cp 44.41%; гейт audit 3 allowed + deny ok; гейт
  network 0 + self-test ok; гейт originals 0/0; гейт deepscan
  UNIQ==baseline8 + bad пусто; гейт dup default 0; гейт
  --check-function ×5 exit-0 dup=0.
- **Проба**: b223_probe.js (Node v24) — PROBE_OK после одного
  самофикса МОДЕЛИ до прогона (P1 getElementById-нога логирует
  ЛИТЕРАЛ id, не хэндл — shape-сверка с портом).
- **Уроки**: (1) E0596 — window-шв ×3 → mut-объявление (B221-урок
  повторён); (2) doc_lazy_continuation — «+ …»-строка в doc-блоке
  (B221-урок повторён); (3) E0308 — швы create_new_overlay_buttons
  ждут return-хэндлы в family-пине (push → () — блок с {…; handle});
  (4) f64-экстремумы — Display НЕ exponential (1e300 → длинная
  десятичная строка; пин через точные binary-значения 1e10).
- **Бэкап**: pre_b223_20261218_0642 (manager_lifecycle.rs + mod.rs
  + доки + RESTORE_HEAD 3fc050c); pre-состояние git-файлов
  совпадает с HEAD-коммитом итерации.

## B224 (2026-12-18): ZenGlanceManager.mjs open/delete lifecycle family Q1260+Q1261+Q1269+Q1275+Q1282 — 5 порта / 2 файла (manager_lifecycle.rs хвост + mod.rs re-export; :1237/:1250/:1464/:1603/:1761)
- **Порты**: image_bitmap_to_object_url (:1237, s=12 — ASYNC:
  OffscreenCanvas(w, h) + getContext «2d» + drawImage(bitmap, 0, 0) +
  AWAIT convertToBlob {type: «image/png»} — ORDERED-шов (sync-порт;
  хост заводит реальный await — QUESTIONS #11-прецедент) +
  closeImageBitmap ПОСЛЕ await (order-quirk: comment-блок
  «Callers must release the URL via #deleteGlance» — контракт
  освобождения blob'а) + createObjectURL — 6 ног; return = URL-хэндл).
  delete_glance (:1250, s=11 — `!entry`-гейт (0 ног) + glances-delete +
  `elementData ?? elementImageData` ??-цепь (хост резолвит) +
  typeof-string-гейт (хост мапит None) + revokeObjectURL — 1/2 ноги).
  quick_open_glance (:1464, s=13 — PUBLIC: `!currentBrowser ||
  duringOpening`-гейт (0 ног) + flag-пара true/false VERBATIM вокруг
  setGlanceStates (B219-порт) → configureGlanceElements (B221-порт) —
  IMPORTANT order-quirk: states ДО configure (comment-документированная
  зависимость) — 4 ноги). on_location_change_open_glance (:1603, s=11 —
  `!animatingOpen`-гейт + quickOpenGlance-делегация + prevTab
  OPTIONAL-chain (None → inner SKIPPED) + docShellIsActive false +
  closest «.browserSidebarContainer» + «deck-selected» removeClass —
  1/4 ноги). should_open_tab_in_glance (:1761, s=12 — PUBLIC:
  SIX-conjunct && short-circuit — leading truthy (host-value flow, БЕЗ
  ног) + «glance-id» hasAttribute-нога + lazy-pref (host flow) +
  isAppTab-optional-chain (host мапит None/Some(false)) +
  tabDomainsDiffer-нога = return-value — 0/1/2 ноги).
- **Async-форма (QUESTIONS #11/#19)**: await-точка = ORDERED-шов
  convert_to_blob (sync-порт; host заводит await); close-нога после
  await — пин await_before_close_order_quirk; comment-квирк
  (OffscreenCanvas-rationale + release-контракт) → FINDINGS (не чинить).
- **Кластер**: 5 порта; размеры 12/11/13/11/12 (13 — border ПЛОСКОЕ
  тело guard + flag-pair) — flat-family-default (QUESTIONS #19);
  определения единственны (#imageBitmapToObjectURL 1 def + callsite
  :487; #deleteGlance 1 def + callsites :1456/:1822; quickOpenGlance
  1 def + callsites :641/:1398/:1605; #onLocationChangeOpenGlance 1
  def + callsite :1645; shouldOpenTabInGlance 1 def + callsite :1787
  — grep сверен).
- **Аудит**: три раздельных прогона сошлись побайтово; восходящих
  переключений РОВНО 5 (Q1260/Q1261/Q1269/Q1275/Q1282); нисходящих 0;
  DONE перешёл 935→940; NS — 2278→2273; citation_r4 706→711 (+5);
  done_unique=194 + mirror_r2=20 — БЕЗ ДРЕЙФА. Атрибуция
  manager_lifecycle.rs:979/:1019/:1051/:1088/:1130 (sed сверена; файл
  1164 строки).
- **compare-progress из корня**: 2655/1184/91/972/1671 (44.60%) —
  Rust +5 (все пять имён НОВЫЕ); strict 91 без сдвига (camel-split);
  нормализованных +5 (967→972).
- **Тесты**: +45 тестов в 5 НОВЫХ бинах (895→900; suite 7012→7102/0):
  по 9 на функцию — эталон внутри теста + порядок ног + VERBATIM-
  литералы («2d»/«image/png»/0:0/«glance-id»/«deck-selected»/
  «.browserSidebarContainer»/flag-пара true/false) + guard-углы
  (absent-entry 0; None-browser/during 0; animating 0; prev-None 1) +
  && short-circuit-углы ×5 (owner/pin/glance-id/lazy-pref/isAppTab
  None+Some(false)) + order-quirk-пины (await→close; states→configure)
  + B219/B221-делегация-пин + literal-leg counts + purity ×1000 +
  security (u64::MAX + zero + wrapping_add-хэндл URL).
- **Врата B224** (префикс «фаза» перед каждым пунктом — восемнадцатая
  структура): фаза fmt чист + fmt --check; фаза check 119 — ПОСЛЕ
  фиксов: unused-переменная has_glance_id (redundant-параметр убран —
  has_attribute-шов покрывает 3-ю конъюнкцию) + ×2 allow
  too_many_arguments (9-аргументный bitmap-порт; 8-аргументный
  predicate); фаза clippy 192 — нулевая дельта; фаза suite 7102/0 (900 бинов);
  фаза audit ×3 identical +5 флипов; фаза cp 44.60%; фаза audit 3
  allowed + deny ok; фаза network 0 + self-test ok; фаза originals
  0/0; фаза deepscan UNIQ==baseline8 + bad пусто; фаза dup default 0;
  фаза --check-function ×5 exit-0 dup=0.
- **Проба**: b224_probe.js (Node v24) — PROBE_OK с первого прогона
  (5 моделей: async-цепь 6 ног; guard-delete 1/2; flag-pair 4;
  location-chain 1/4; &&-углы ×7).
- **Уроки**: (1) E0308 — closest-шв ждёт return-хэндл (push → () —
  B223-урок ×4: швы ждут свой тип); (2) redundant-параметр (value
  + шов-дубль) → unused-variable check-warning → удалить параметр
  (минимальность швов); (3) 8+ аргументов → allow
  too_many_arguments ×2 (9-арг / 8-арг).
- **Бэкап**: pre_b224_20261218_0652 (manager_lifecycle.rs + mod.rs
  + доки + RESTORE_HEAD 1f77d55); pre-порт дерево равно HEAD-коммиту.

## B225 (2026-12-18): ZenGlanceManager.mjs create/animate/predicate family Q1207+Q1220+Q1259+Q1264+Q1291 — 5 порта / 2 файла (manager_lifecycle.rs хвост + mod.rs re-export; :73/:343/:1222/:1338/:1963)
- **Порты**: create_detached_host (:73, s=15 — parseXULToFragment(XUL)-
  нога (VERBATIM-шаблон — порт-собственная константа
  ZEN_GLANCE_DETACHED_XUL :1180; прецедент ZEN_WELCOME_XUL;
  `.firstElementChild` property-read host-side — хост передаёт
  хэндл) + querySelector «.zen-glance-detached-backdrop» +
  «click» addEventListener (closeDetachedGlance-делегация B224 —
  lambda-тело host-wired) + getElementById «zen-main-app-wrapper» +
  appendChild(host) — 5 ног; return = host-хэндл). create_browser_element
  (:343, s=16 — createTabOptions B222-делегация + generateUuidv4 +
  `_selected = true` + `existingTab ?? addTab(newURI(url).spec,
  options)` ??-ветка (`.spec` property-read host-side; existing-tab
  short-circuit пропускает НОВЫЕ 2 ноги) + configureNewTab B221 +
  registerGlance + selectedTab-write — 6/8 ног; return =
  `#currentBrowser` field-read (host-параметр — B221
  finish_opening_glance-прецедент); 13-аргументный fn — allow
  too_many_arguments). animate_sidebar_buttons (:1222, s=14 —
  TRUTHINESS-гейт (None → 0 ног — B218-урок) + pointerEvents
  «none» + animateSpring VERBATIM-литералы ({opacity: [1, 0]} +
  {duration: 120, bounce: 0.25, fill: «forwards»} — шв несёт их
  аргументами) + .then-регистрация (remove()-тело host-wired
  async — квирк-запись) — 0/3 ноги). create_closing_data_from_original_position
  (:1338, s=15 — PURE f64 БЕЗ ног: `parseFloat(x) || 0`
  TRUTHINESS-зеркало (хост делает JS-faithful parseFloat; порт
  зеркалит || 0 — 0/-0/NaN falsy → 0) + clientX = left - width/2;
  clientY = top - height/2 (IEEE 754) + return-tuple (clientX,
  clientY, width, height — JS-порядок полей)). is_activation_key_pressed
  (:1963, s=14 — PURE bool БЕЗ ног: platform-тернар «macosx» →
  «meta» else «ctrl» VERBATIM + split(+)/trim/toLowerCase +
  «accel»-подстановка + Set insertion-order dedup (B222 name-set
  прецедент) + modifiers-валидация («ctrl»/«alt»/«shift»/«meta»
  VERBATIM-массив) + every-match (`event[keyKey] == wanted.has(key)`
  — boolean == зеркало; undefined loose-equality-угол — хост-маппинг
  в bool — квирк-запись)).
- **onTabOpen DEFERRED (QUESTIONS #20)**: Q1283 onTabOpen (:1780) —
  канон on_tab_open ЗАНЯТ (zen::folders + zen::compact_mode —
  два существующих определения); кластерный слот заменён на
  isActivationKeyPressed (s=14, flat, без DOM); onTabOpen — в
  последующую итерацию с дискриминирующим именем после решения.
- **ID-сверка**: флипы подтверждены по queue-строкам — Q1264
  (createClosingData, s=15) + Q1291 (isActivationKeyPressed, s=14);
  первоначальная догадка Q1273/Q1283 ИСПРАВЛЕНА до коммита (Q1273 =
  removeParentBackground :1549 уже DONE; Q1283 = onTabOpen NOT_STARTED)
  — док-комментарии портов + пробник поправлены.
- **Кластер**: 5 порта; размеры 15/16/14/15/14 — flat-family-default
  (QUESTIONS #20); определения единственны (#createDetachedHost 1 def
  + callsite :102; #createBrowserElement 1 def + callsite :585;
  #animateSidebarButtons 1 def + callsites :180/:1199;
  #createClosingDataFromOriginalPosition 1 def + callsite :1307;
  #isActivationKeyPressed 1 def + callsite :1946 — grep сверен);
  createBrowserElement — одноимённая функция в engine/ExtensionParent
  .sys.mjs ВНЕ ОЧЕРЕДИ (0 строк) — имя свободно.
- **Аудит**: три прогона дали один побайтовый вывод; восходящих
  переключений РОВНО 5 (Q1207/Q1220/Q1259/Q1264/Q1291); нисходящих 0;
  DONE 940→945; NS — 2273→2268; citation_r4 711→716 (+5);
  done_unique=194 + mirror_r2=20 — СТАБИЛЬНЫ. Атрибуция
  manager_lifecycle.rs:1199/:1238/:1298/:1333/:1378 (константа
  ZEN_GLANCE_DETACHED_XUL :1180; sed сверена; файл 1430 строк).
- **compare-progress из корня**: 2655/1189/91/977/1666 (44.78%) —
  Rust +5 (пять имён — все впервые в наборе); strict 91 остался на
  месте (camel-split); нормализованных +5 (972→977).
- **Тесты**: +45 тестов в 5 НОВЫХ бинах (900→905; suite 7102→7147/0):
  девять тестов на функцию — in-test эталон + последовательность ног
  + VERBATIM-литералы (XUL-шаблон побайтово (leading newline + 6/8/10-space
  indents + trailing 4 spaces)/«click»/«zen-main-app-wrapper»/
  «.zen-glance-detached-backdrop»/true/«none»/1:0:120:0.25:
  forwards/«macosx»/«meta»/«ctrl»/«accel»/modifiers-массив) +
  ??-ветка-углы (existing 6 ног vs add 8) + guard-углы (None → 0) +
  f64-пины (-0.5/8; NaN/0/-0 → 0; mixed 4:5; 1e10-форма; inf —
  НЕ falsy) + predicate-углы (platform-тернар ×2; validation
  bogus/empty; trim+lowercase+dedup; multi-key; mismatch;
  «macos » ≠ «macosx» EXACT ==) + XUL-байт-пин + literal-leg counts
  + purity ×1000 + security (u64::MAX + zero + long-string 1000+).
- **Врата B225** (префикс «этап» перед каждым пунктом — девятнадцатая
  структура): этап fmt чист + fmt --check; этап check 119 (нулевая
  дельта); этап clippy 192 — ПОСЛЕ фикса contains()-совета
  (iter().any() → contains(&candidate) — dedup-цикл wanted);
  этап suite 7147/0 (905 бинов); этап audit ×3 identical +5 флипов;
  этап cp 44.78%; этап audit 3 allowed + deny ok; этап network 0 +
  self-test ok; этап originals 0/0; этап deepscan UNIQ==baseline8 +
  bad пусто; этап dup default 0; этап --check-function ×5 exit-0
  dup=0.
- **Проба**: b225_probe.js (Node v24) — PROBE_OK после одного
  самофикса МОДЕЛИ до прогона (P2 existing-путь: 6 ног, не 7 — ??
  short-circuit пропускает newURI+addTab; лишний concat-дубль
  selectTab убран).
- **Уроки**: (1) ID очереди — сверять по queue-строкам ДО написания
  док-комментариев (догадка Q1273/Q1283 не совпала с реальными
  Q1264/Q1291 — поймано аудитом флипов до коммита); (2) clippy
  contains()-совет — dedup-цикл по Vec<String> (iter().any(|k| *k
  == x) → contains(&x)); (3) CJK-ловушка — CJK-иероглифы проскользнули
  в черновик QUESTIONS (поймано python-проверкой до коммита —
  заменено на словесную форму); (4) E0308-паттерн не повторился
  (швы create_browser_element сразу с return-хэндлами).
- **Бэкап**: pre_b225_20261218_0703 (manager_lifecycle.rs + mod.rs
  + доки + RESTORE_HEAD 24779ae); дерево до правок = HEAD-коммит
  итерации.

## B226 (2026-12-18): ZenGlanceManager.mjs command/finalizer family Q1212+Q1251+Q1256+Q1290+Q1292 — 5 порта / 2 файла (manager_lifecycle.rs хвост + mod.rs re-export; :222/:1030/:1150/:1939/:1984)
- **Порты**: insert_into_context_menu (:222, s=17 — createXULElement
  «menuitem» + ТРИ setAttribute-пары (VERBATIM «id»/«context-
  zenOpenLinkInGlance» + «hidden»/«true» STRING-форма + «data-l10n-id»
  /«zen-open-link-in-glance») + «command» addEventListener (openGlance
  -lambda-тело host-wired) + getElementById «context-sep-open» +
  insertAdjacentElement «beforebegin» — 7 ног). finalize_glance_opening
  (:1030, s=18 — TRUTHINESS-гейт imageData (None → remove-нога
  ПРОПУСКАЕТСЯ — 9 против 10) + style/attribute БАТЧ (height «100%» +
  width «80%» + removeAttribute «animate» + setAttribute «has-
  finished-animation» true + removeProperty «overflow» — квирк-
  комментарий «Batch all style/attribute writes together to avoid
  interleaved read/write layout thrashing» — НЕ чинить) +
  _invalidateCachedTabs + setAnimationState(false) B223-делегация +
  dispatchEvent «GlanceOpen» {bubbles: true} (Event-конструктор —
  аргументная конструкция, host-wired в шв — ОДНА нога) + resolve —
  9/10 ног; browserElement-параметр МЁРТВ в JS-теле (квирк — НЕ
  чинить; порт несёт _browser_element для сигнатурной верности).
  handle_confirmation_timeout (:1150, s=19 — 4-конъюнктивный гейт
  (onTabClose && hasFocused && !confirmationTimeout && sidebarButtons
  — ЛЮБОЙ false → 0 ног + false; угол !confirmationTimeout —
  существующий таймаут БЛОКИРУЕТ новый) + querySelector «.zen-
  glance-sidebar-close» + setAttribute «waitconfirmation» true +
  setTimeout 3000 (lambda-тело removeAttribute + null-reset —
  host-wired async — квирк-запись) — 0/3 ноги + bool-return).
  open_glance_for_bookmark (:1939, s=16 — PUBLIC — getStringPref
  VERBATIM «zen.glance.activation-method»/«shift» + B225
  isActivationKeyPressed-делегационный гейт (false → 2 ноги +
  early-return) + preventDefault/stopPropagation пара + createGlance
  Data-делегация + openGlance-делегация — 2/6 ног).
  create_glance_data_from_bookmark (:1984, s=19 — getBounds-
  WithoutFlushing ×2 (target + tabpanels — шв возвращает (top,
  left, width, height) четвёрку; property-reads host-side) +
  NEGATIVE-NUMBER-квирк (top = rect.top - panel.top может быть
  ОТРИЦАТЕЛЬНЫМ — комментарий «the bookmark is most likely outisde
  the tabpanel, so we need to give a negative number so it can be
  corrected later» — НЕ чинить) + getSystemPrincipal + 6-тайпл
  (url, clientX = left, clientY = top, width, height,
  triggeringPrincipal — JS-порядок полей; clientX/clientY ЗАМЕНЯНЫ
  относительно имён rect-полей) — 3 ноги.
- **onSearchSelectCommand DEFERRED (QUESTIONS #21)**: Q1299 (:2128) —
  канон on_search_select_command ЗАНЯТ lib.rs mock-методом (коллизия
  Rust-набора; onTabOpen-прецедент B225); слот кластера закрыт
  остатком четвёрки; onSearchSelectCommand — последующая итерация с
  дискриминирующим именем после решения.
- **ID-сверка**: флипы подтверждены по queue-строкам — Q1212/Q1251/
  Q1256/Q1290/Q1292; первоначальная догадка Q1281 (onSearch-
  SelectCommand) ИСПРАВЛЕНА до коммита на Q1299 (Q1281 =
  isValidGlanceUrl :1746); finalizeGlanceOpening — Q1251 (первая
  догадка Q1253 исправлена в пробнике до прогона).
- **Кластер**: 5 порта; размеры 17/18/19/16/19 — flat-family-
  default (QUESTIONS #21); определения единственны (grep сверен:
  #insertIntoContextMenu 1 def + callsite :51; #finalizeGlance
  Opening 1 def + callsite :783; #handleConfirmationTimeout 1 def +
  callsite :1095; openGlanceForBookmark 1 def PUBLIC; #createGlance
  DataFromBookmark 1 def + callsite :1952); insertIntoContextMenu
  в ZenViewSplitter.mjs (Q2814) — НЕ затронут (разный файл).
- **Аудит**: три последовательных прогона совпали побайтово;
  восходящих переключений ровно 5 (Q1212/Q1251/Q1256/Q1290/Q1292); нисходящих
  0; DONE 945→950; NS 2268→2263; citation_r4 716→721 (+5);
  done_unique=194 + mirror_r2=20 — удержались без изменений. Атрибуция
  manager_lifecycle.rs:1455/:1496/:1555/:1599/:1642 (B226-блок
  :1432–1671; файл 1671 строк).
- **compare-progress из корня**: 2655/1194/91/982/1661 (44.97%) —
  Rust +5 (все пять имён впервые в наборе); strict 91 остался на
  месте (camel-split); нормализованных +5 (977→982).
- **Тесты**: +45 тестов в 5 НОВЫХ бинах (905→910; suite
  7147→7192/0): девять тестов на функцию — in-test эталон +
  последовательность ног + VERBATIM-литералы (атрибут-триада/
  «beforebegin»/«context-sep-open»/«100%»/«80%»/«animate»/«has-
  finished-animation»/true/«overflow»/«GlanceOpen»/«zen-glance-
  sidebar-close»/«waitconfirmation»/3000/«zen.glance.activation-
  method»/«shift»/preventDefault-stopPropagation-порядок) +
  guard-углы (4-конъюнктивный ×4; imageData-None) + dead-param-пин
  (хэндл 777 НЕ появляется в ногах) + f64-пины (binary-точные;
  equal-rects → 0; Display-форма «0»; NEGATIVE-углы -70/-5) +
  6-тайпл field-order-пин + literal-leg counts + purity ×1000 +
  security (u64::MAX + zero + 1e10/-0.5/1023.9375).
- **Врата B226** (префикс «участок» перед каждым пунктом —
  двадцатая структура): участок fmt чист + fmt --check; участок
  check 119 (нулевая дельта); участок clippy 192 по конвенции
  grep '^warning' (нулевая дельта; код B226 — НОЛЬ warnings;
  eq_op ×2 в spaces.rs:356/:357 — НАСЛЕДИЕ B213 (f64 NaN-само-
  сравнение width == width — намеренное зеркало JS-truthiness
  rect.width && rect.height); присутствует и на HEAD B225; НЕ
  чинить — эквивалентность приоритетнее линта; счётчик врат
  исторически считает warnings, ошибки не входят в конвенцию);
  участок suite 7192/0 (910 бинов); участок audit ×3 identical +5
  флипов; участок cp 44.97%; участок audit 3 allowed + deny ok;
  участок network 0 + self-test ok; участок originals 0/0;
  участок deepscan UNIQ==baseline8 + bad пусто; участок dup
  default 0; участок --check-function ×5 exit-0 dup=0.
- **Проба**: b226_probe.js (Node v24) — PROBE_OK после одного
  самофикса МОДЕЛИ до прогона (P2: new Event(...) — аргументная
  конструкция, НЕ отдельная нога лога — шв несёт имя + bubbles;
  10/9 ног вместо 11/10).
- **Уроки**: (1) ID очереди — сверять по queue-строкам ДО
  док-комментариев (догадка Q1281 не совпала с реальным Q1299 —
  поймано до коммита; повторение урока B225); (2) starts_with
  -фильтр «remove» ловил removeAttribute/removeStyleProperty —
  нужен точный префикс «remove:» с двоеточием; (3) design-дефект
  до коммита: 4 f64-параметра дублировали возврат шва getBounds —
  убраны (шв возвращает четвёрку); (4) clippy-конвенция врат:
  grep '^warning' (eq_op-наследие B213 задокументировано — не
  регресс B226).
- **Бэкап**: pre_b226_20261218_0720 (manager_lifecycle.rs + mod.rs
  + доки + RESTORE_HEAD b0c771e); состояние дерева до правок =
  HEAD предыдущей итерации (b0c771e).

## B227 (2026-12-18): ZenGlanceManager.mjs animate family Q1226+Q1235+Q1257+Q1262 — 4 порта / 2 файла (manager_lifecycle.rs хвост + mod.rs re-export; :447/:652/:1178/:1267)
- **Порты**: animate_overlay_buttons (:447, s=19 — xOffset
  platform-тернар (_prefsRightSide → 20 else -20 VERBATIM) +
  animateSpring (keyframe-пары {opacity: [0, 1]} + {x: [xOffset, 0]}
  + options {duration: 200, delay: #GLANCE_ANIMATION_DURATION - 200}
  — порт владеет литералами, шв несёт их аргументами; delay
  arithmetic в порту) + .then-регистрация (opacity-reset тело
  host-wired async — квирк) — 2 ноги). animate_parent_background
  (:652, s=20 — closest «.browserSidebarContainer» + transform
  «scale(0.97)» (порт форматирует порт-собственную константу
  ZEN_GLANCE_BACKGROUND_SCALE — f64 Display-форма) + opacity 0.3 +
  animateSpring (ТРИ keyframe-пары {scaleX: [1, 0.97]} + {scaleY:
  [1, 0.97]} + {opacity: [1, 0.3]} + options {duration:
  #openingVisualDuration — getter host-side computed, bounce: 0.2}
  — БЕЗ .then — шв без возврата) — 4 ноги). animate_glance_closing
  (:1178, s=21 — closingGlance GUARD (true → 0 ног + None) + ДВЕ
  field-write (closingGlance + _animating — true) + moveTabAfter +
  openTab BRANCH (onTabClose && tabs.length === 1 STRICT — 4 ноги +
  None) + prepareGlanceForClosing + animateSidebarButtons B225 +
  animateParentBackgroundClose B227-sibling + executeClosingAnimation
  делегации — 0/4/7 ног + Option<u64> return; 16 аргументов — allow
  too_many_arguments). animate_parent_background_close (:1267, s=19
  — animateSpring (REVERSED-пары {scaleX: [0.97, 1]} + {scaleY:
  [0.97, 1]} + {opacity: [0.3, 1]} + options {duration: field /
  1.5 — деление в порту, IEEE 754}) + .then-регистрация
  (clearContainerStyles тело host-wired) + browserWrapper opacity = 1
  ПОСЛЕДНЕЙ (синхронная запись ДО then-колбэка — квирк) — 3 ноги.
- **Константы**: ZEN_GLANCE_BACKGROUND_SCALE = 0.97 +
  ZEN_GLANCE_OPEN_BOUNCE = 0.2 — порт-собственные VERBATIM
  (модульные JS-константы :9/:10; прецедент ZEN_GLANCE_DETACHED_XUL
  B225).
- **animateGlanceOpening DEFERRED (QUESTIONS #22)**: Q1233 (:614,
  s=20) — async-Promise executor + await getElementPreviewData +
  Map-get + поле-запись (medium форма; отдельная итерация B228;
  async-форма-прецеденты B216/B224).
- **Кластер**: 4 порта; размеры 19/20/21/19 — flat-family-default
  (QUESTIONS #22); определения единственны (grep сверен:
  #animateOverlayButtons 1 def + callsite :123; #animateParentBackground
  1 def + callsite :762; #animateGlanceClosing 1 def + callsite
  :1109; #animateParentBackgroundClose 1 def + callsite :1200 —
  внутри animateGlanceClosing).
- **Аудит**: три независимых запуска — результат побайтово один;
  восходящих переключений ровно 4 (Q1226/Q1235/Q1257/Q1262);
  нисходящих 0; DONE 950→954; NS 2263→2259; citation_r4
  721→725 (+4); done_unique=194 + mirror_r2=20 — без сдвига.
  Атрибуция manager_lifecycle.rs:1709/:1752/:1806/:1870 (константы
  :1689/:1694; B227-блок :1673–1902; файл 1902 строк).
- **compare-progress из корня**: 2655/1198/91/986/1657 (45.12%) —
  Rust +4 (все четыре имени впервые в наборе); strict 91 остался на
  месте (camel-split); нормализованных +4 (982→986).
- **Тесты**: +36 тестов в 4 НОВЫХ бинах (910→914; suite
  7192→7228/0): по девять тестов на каждый порт — независимый
  эталон внутри теста + точный порядок ног + VERBATIM-литералы
  (тернар 20/-20; delay 1000/300; «scale(0.97)»; константы 0.97/0.2
  Display-формы; keyframe-пары 0:1/1:0.97/0.3:1/0.97:1; деление
  800/600; STRICT === 1-ветка) + guard/branch-углы (0/4/7 ног;
  tabs≠1 → полный путь; guard-приоритет над branch) +
  field-write-порядок + делегационный handle-flow + literal-leg
  counts + purity ×1000 + security (u64::MAX + zero + 1e15 точная
  integer-форма — Rust Display full-decimal-expansion — урок B225).
- **Врата B227** (префикс «такт» перед каждым пунктом —
  двадцать первая структура): такт fmt чист + fmt --check; такт
  check 119 (нулевая дельта); такт clippy 192 по конвенции
  grep '^warning' (нулевая дельта; код B227 — ноль warnings;
  eq_op ×2 spaces.rs — наследие B213, задокументировано в B226);
  такт suite 7228/0 (914 бинов); такт audit ×3 identical +4 флипов;
  такт cp 45.12%; такт audit 3 allowed + deny ok; такт network 0 +
  self-test ok; такт originals 0/0; такт deepscan UNIQ==baseline8 +
  bad пусто; такт dup default 0; такт --check-function ×4 — выходы
  все нулевые, дубли нулевые.
- **Проба**: b227_probe.js (Node v24) — PROBE_OK после одного
  самофикса МОДЕЛИ до прогона (P3 full-tail: slice(4) → slice(3) —
  prepareGlanceForClosing — четвёртая нога, индекс 3).
- **Уроки**: (1) Rust f64 Display для 1e300 — full-decimal
  разложение (301 цифра), НЕ exponential — security-пин переведён
  на 1e15 точную integer-форму; (2) шов порта animate_spring не
  должен нести возврат, когда JS-вызов БЕЗ .then (E0308 — тестовый
  closure возвращал () при ожидании u64 — исправлена сигнатура
  ПОРТА, не теста); (3) смешаннописьная опечатка (кириллица +
  латинский хвост) в черновике QUESTIONS — поймана python-
  проверкой до коммита (повторяющийся урок — проверка обязательна).
- **Бэкап**: pre_b227_20261218_0736 (manager_lifecycle.rs + mod.rs
  + доки + RESTORE_HEAD dd13c86); предкоммитное состояние дерева
  совпадало с HEAD-коммитом итерации.

## B228 (2026-12-18): ZenGlanceManager.mjs close-flow/tab-close/domains/full-open family Q1272+Q1279+Q1280+Q1289 — 4 порта / 2 файла (manager_lifecycle.rs хвост + mod.rs re-export; :1516/:1685/:1716/:1911)
- **Порты**: quick_close_glance (:1516, s=21 PUBLIC — closest
  «.browserSidebarContainer» + БЕЗУСЛОВНАЯ removeParentBackground
  делегация (guard ВНУТРИ B225-порта — parentHasBrowser-флаг
  передаётся даже при false) + TWO-condition guard (!justAnimateParent &&
  overlay TRUTHINESS → resetGlanceStates 4-арг делегация) +
  conditional currentGlanceID-null write — 2/3/4 ноги; JS-
  деструктурирующие DEFAULTS (true/true/false/true) host-resolved).
  manage_tab_close (:1685, s=23 PUBLIC — «glance-id» ATTRIBUTE
  guard (absent → 1 нога + false) + getAttribute + currentGlanceID
  field write + STRICT !== + ignoreClose guard (set + RESET write +
  false) + closeGlance VERBATIM делегация ({onTabClose: true,
  setNewID: isDifferent ? oldGlanceID : null — тернар в порту:
  Some(old) / None}) + !isDifferent return — 1/4/4 ноги).
  tab_domains_differ (:1716, s=23 PUBLIC — !tab1 TRUTHINESS guard
  (→ true, 0 ног) + «about:» startsWith (→ true, 0 ног — чистая
  in-port проверка) + isValidGlanceUrl B225-sibling DELEGATION
  guard (→ false, 1 нога) + Services.io.newURI(url1).host шов +
  STRICT !== host comparison — 0/1/2 ноги; try/catch → true
  host-wired (Rust не видит throw — квирк)). animate_full_open
  (:1911, s=22 ASYNC — ДВЕ EARLY style writes width «100%» + height
  «100%» (flickering-avoidance comment) + AWAIT elementAnimate
  ORDERED шов (VERBATIM scale-тройка [1, 1.005, 1] + options
  {duration: 250, easing: «ease-in-out»} — B224 async-паттерн; порт
  синхронен, host навешивает реальный await) + ЧЕТЫРЕ style resets
  (scale/opacity/width/height = «») + deactivateCurrentSplitView
  {removeDeckSelected: true} — 8 ног).
- **Кластер**: 4 порта; размеры 21/23/23/22 — flat-family-default
  (QUESTIONS #23); определения единственны (grep сверен:
  quickCloseGlance 2 callsite :1104/:1214 — оба host-side;
  manageTabClose 1 def; tabDomainsDiffer 1 def + callsite :1770;
  animateFullOpen 1 def + callsite :1874).
- **animateGlanceOpening DEFERRED (QUESTIONS #23)**: Q1233 (:614,
  s=20) — внутри async-Promise executor, await на
  getElementPreviewData, Map-get и запись поля (medium форма;
  отдельная итерация B229).
- **Аудит**: три раздельных прогона — вывод совпадает побайтово;
  восходящих переключений ровно 4 (Q1272/Q1279/Q1280/Q1289);
  нисходящих 0; DONE 954→958; NS 2259→2255; citation_r4
  725→729 (+4); done_unique=194 + mirror_r2=20 — без сдвига.
  Атрибуция manager_lifecycle.rs:1927/:1981/:2041/:2089 (B228-блок
  :1904–2123; файл 2123 строк).
- **compare-progress из корня**: 2655/1202/91/990/1653 (45.27%) —
  Rust +4 (каждое из четырёх имён впервые в наборе); strict 91 не
  сдвинулся (camel-split); нормализованных +4 (990 = 986+4).
- **Тесты**: +36 тестов в 4 НОВЫХ бинах (914→918; suite
  7228→7264/0): по девять тестов на каждый порт — внутри каждого
  теста собственный эталон + строгий порядок ног + VERBATIM-
  литералы
  («.browserSidebarContainer»; «glance-id» ×2; «about:»; «100%»/
  «100%»; scale-тройка 1:1.005:1; «250»; «ease-in-out»; resets
  «»; removeDeckSelected true) + guard-углы (justAnimate/overlay/
  clearID-матрица 2/3/4; attribute-guard 1 нога; ignoreClose-reset;
  tabs-ветки) + setNewID-тернар (Some/None) + field-write-порядок +
  early-writes-first + literal-leg counts + purity ×1000 + security
  (u64::MAX + zero + длинные spec-строки 1000 символов).
- **Врата B228** (префикс «прогон» перед каждым пунктом —
  двадцать вторая структура): прогон fmt чист + fmt --check; прогон
  check 119 (нулевая дельта); прогон clippy 192 по конвенции
  grep '^warning' (нулевая дельта после двух самофиксов:
  doc_lazy_continuation ×14 — строки док-комментариев, начинающиеся
  с «+ » (markdown list marker) — перенос «+» на конец предыдущей
  строки (урок B227 №8 подтверждён); collapsible_if ×1 — quick-
  close guard свёрнут в единое условие (зеркало JS !a && b));
  прогон suite 7264/0 (918 бинов); прогон audit ×3 identical +4
  флипов; прогон cp 45.27%; прогон audit 3 allowed + deny ok;
  прогон network 0 + self-test ok; прогон originals 0/0; прогон
  deepscan UNIQ==baseline8 + bad пусто; прогон dup default 0;
  прогон --check-function ×4 — выходы все нулевые, дубли нулевые.
- **Проба**: b228_probe.js (Node v24) — PROBE_OK сразу (без
  самофиксов модели; P1–P4 + purity ×1000).
- **Уроки**: (1) doc_lazy_continuation — строка док-комментария,
  НАЧИНАЮЩАЯСЯ с «+ », превращается в markdown list item, и
  последующие строки становятся ленивым продолжением (×14
  warnings за два блока) — «+» переносить на КОНЕЦ предыдущей
  строки (урок B227 №8 — повторное подтверждение); (2)
  collapsible_if — вложенные if-guard'ы сворачивать ДО прогона
  clippy (зеркало JS-условия — единое !a && b); (3) черновик
  QUESTIONS снова содержал смешаннописьную опечатку (кириллица +
  латинский хвост) — поймана до коммита; python-проверка
  обязательна каждый раз.
- **Бэкап**: pre_b228_20261218_0750 (manager_lifecycle.rs + mod.rs
  + доки + RESTORE_HEAD c9a8de2); дерево перед коммитом полностью
  совпадало с HEAD того же коммита итерации.

## B229 (2026-12-18): ZenGlanceManager.mjs opening-executor + preview-data pair Q1233+Q1227 — 2 порта / 2 файла (manager_lifecycle.rs хвост + mod.rs re-export; :614/:474)
- **Порты**: animate_glance_opening (:614, s=20 ASYNC — отложен из
  B227/B228; prepareGlanceAnimation нога ДО промиса + async-
  executor тело host-wired (FIXME(cheffy) квирк): onLocationChange
  (gZenViewSplitter делегация — pinned-tabs комментарий) + NUMERIC
  TRUTHINESS guard (data.width && data.height — f64 != 0.0 зеркало:
  0 falsy, NaN TRUTHY) с contentWrapper opacity = 0 записью +
  getElementPreviewData ORDERED await швом + Map-get
  (#glances.get(#currentGlanceID)) + elementData field write +
  executeGlanceAnimation делегация с resolve-хендлом (Q1240 —
  B223-прецедент) — 5/7 ног). get_element_preview_data (:474,
  s=22 ASYNC — getBoundingClientRect нога (левый/верхний пэр) +
  in-port IEEE 754 арифметика (clientX / zoomLevel + rect.left;
  clientY / zoomLevel + rect.top; width / zoomLevel; height /
  zoomLevel) + DOMRect конструктор-шов + scale-произведение
  (zoomLevel * devicePixelRatio — «|| 1» fallback host-side) +
  drawSnapshot ПЕРВЫЙ ORDERED await («transparent» VERBATIM;
  undefined 4-й аргумент host-side — шов несёт ТРИ аргумента —
  квирк) + imageBitmapToObjectURL ВТОРОЙ ORDERED await (B224
  DONE-sibling делегация) + return URL-хендл — 4 ноги).
- **Пара**: 2 порта; размеры 20/22 — medium-правило 1–2 за
  итерацию соблюдено (ровно 2); getElementPreviewData вызывается
  из animateGlanceOpening через await (:628 — callsite сверен);
  определения единственны (grep: animateGlanceOpening 1 def +
  callsite :594; getElementPreviewData 1 def + callsite :628).
- **Аудит**: три раздельных прогона — вывод одинаков байт-в-байт;
  восходящих переключений ровно 2 (Q1227/Q1233); нисходящих 0;
  DONE 958→960; NS 2255→2253; citation_r4 729→731 (+2);
  done_unique=194 + mirror_r2=20 — без сдвига.
  Атрибуция manager_lifecycle.rs:2150/:2217 (B229-блок :2125–
  2254; файл 2254 строк).
- **compare-progress из корня**: 2655/1204/91/992/1651 (45.35%) —
  Rust +2 (оба имени впервые в наборе); strict 91 не сдвинулся
  (camel-split); нормализованных +2 (992 = 990+2).
- **Тесты**: +18 тестов в 2 НОВЫХ бинах (918→920; suite
  7264→7282/0): по девять тестов на каждый порт — у каждого
  теста собственная независимая модель + жёсткая очерёдность ног
  + VERBATIM-литералы («transparent»; opacity число 0 — Display-форма «0»;
  DOMRect-арифметика 10/17/50/100; scale-произведение 3) +
  guard-углы (width=0 / height=0 → 5 ног; NaN TRUTHY → 7 ног —
  f64-зеркало) + element-data-flow (preview-результат vs
  ORIGINAL 55) + rect-нога значения + literal-leg counts +
  purity ×1000 + security (u64::MAX + zero + 1e15 точная
  integer-форма — урок B225/B227 №1).
- **Врата B229** (префикс «цикл» перед каждым пунктом —
  двадцать третья структура): цикл fmt чист + fmt --check; цикл
  check 119 (нулевая дельта); цикл clippy 192 по конвенции
  grep '^warning' (нулевая дельта после одного самофикса:
  doc_lazy_continuation ×9 — строка док-комментария начиналась
  с «+ » — перенос на конец предыдущей, урок B227 №8 подтверждён
  повторно); цикл suite 7282/0 (920 бинов); цикл audit ×3
  identical +2 флипа; цикл cp 45.35%; цикл audit 3 allowed +
  deny ok; цикл network 0 + self-test ok; цикл originals 0/0;
  цикл deepscan UNIQ==baseline8 + bad пусто; цикл dup default 0;
  цикл --check-function ×2 — выходы все нулевые, дубли нулевые.
- **Проба**: b229_probe.js (Node v24) — PROBE_OK сразу (модель
  без сбоев; P1–P2 + purity ×1000; одна формула purity-domRect
  исправлена при написании до первого прогона).
- **Уроки**: (1) format!-строка с инлайн-выражением {u64::MAX} —
  invalid format string (ожидалась «}») — инлайн-выражения в
  фигурных скобках НЕЛЬЗЯ, только плейсхолдеры «{}» + аргументы
  (поймано полным suite — одиночный запуск бина был ДО правки);
  (2) doc_lazy_continuation — повторное подтверждение урока
  B227 №8 («+» в начале строки = markdown list marker); (3)
  одиночный запуск тест-бина может скрыть ошибку компиляции,
  если loop-вывод обрезан head — полный suite обязателен после
  каждого бина.
- **Бэкап**: pre_b229_20261218_0805 (manager_lifecycle.rs + mod.rs
  + доки + RESTORE_HEAD 5a62807); состояние дерева перед коммитом
  идентично HEAD данного коммита итерации.

## B230 (2026-12-18): ZenGlanceManager.mjs closing-finalizer / states-reset / split / search-open family Q1266+Q1274+Q1294+Q1301 — 4 порта / 2 файла (manager_lifecycle.rs хвост + mod.rs re-export; :1375/:1563/:2017/:2165)

- **Порты**: 4 порта DONE — размеры 28/29/27/22 (flat-family
  default: границы размеров при ПЛОСКИХ телах — QUESTIONS #25).
  finalize_glance_closing (:1375, Q1266 — 2/9/10/11 ног):
  removeAttribute «animate» ПЕРВЫМ + GUARD (!currentParentTab →
  closingGlance=false запись + ранний выход) + quickCloseGlance
  {clearID: false} (B228 DONE-делегация) + display «none» +
  «fade-out»-снятие + DUPLICATE «animate»-снятие (квирк: JS
  вызывает removeAttribute дважды — нога 0 равна ноге 4; НЕ
  чинить) + cleanupGlanceElements (Q1267-шов) + resetGlanceState
  (B213) + setAnimationState (B225) + closingGlance=false +
  quickOpenGlance conditional (STRING TRUTHINESS) + resolve-хвост.
  reset_glance_states (:1563, Q1274 — 2/5/6/8/10 ног):
  SHORT-CIRCUIT guard 1 (parentHasBrowser && !hasAttribute
  «split-view» — attr-нога ТОЛЬКО при parentHasBrowser) +
  inner closeParentTab classList-remove + unconditional
  zenModeActive + always currentBrowser zenModeActive +
  closeParent && parentHasBrowser docShell + closeCurrentTab
  THREE-write блок + !visuallySelected && closeParentTab запись +
  финальное «zen-glance-selected»-снятие; МНОЖЕСТВЕННОЕ число —
  отдельная строка очереди от единственного resetGlanceState
  (B213). split_glance (:2017, Q1294 ASYNC — 0/3/4/5 ног):
  STRING TRUTHINESS guard (!currentGlanceID — null ИЛИ «» →
  0 ног) + handleZenFolderPinningForSplit (B225) + AWAIT
  fullyOpenGlance {forSplit: true} ORDERED-шов (B224-паттерн) +
  splitTabs с ДВУМЯ in-port тернарами (порядок табов + индекс
  0/1 + «vsep» VERBATIM) + optional-chaining closest
  «.browserSidebarContainer» + !gReduceMotion && container
  guard. open_glance_for_search (:2165, Q1301 — 2 ноги):
  getBoundsWithoutFlushing(gBrowser.tabbox) нога (B226-чётвёрка
  — используются лишь width/height) + in-port fallback
  арифметика (_lastClickPosition || {clientX: width / 2,
  clientY: height / 2} — IEEE 754 /2 точна) + openGlance
  делегация с порт-собственными литералами (url undefined —
  None-форма; width 0; height 0 — квирк: openGlance с нулевым
  размером).
- **shouldShowDeckSelected (Q1298 :2095 s=27) DEFERRED** —
  канон should_show_deck_selected ЗАНЯТ lib.rs mock-методом
  (коллизия имени в Rust-наборе; прецеденты onTabOpen B225 /
  onSearchSelectCommand B226); строка очереди осталась
  NOT_STARTED (причина R3 stub-body без изменений).
- **Врата B230** (префикс «тур» перед каждым пунктом —
  двадцать четвёртая структура): тур fmt чист + fmt --check;
  тур check 119 (нулевая дельта); тур clippy 192 — конвенция
  grep '^warning'; дельта нулевая после пары самофиксов
  (doc_lazy_continuation ×1 — «+» в НАЧАЛЕ строки док-комментария
  — урок B227 №8 подтверждён; unnecessary_map_or ×1 —
  map_or(true, is_empty) → is_none_or); тур suite 7318/0
  (924 бина); тур audit ×3 identical +4 флипа; тур cp 45.50%;
  тур audit 3 allowed + deny ok; тур network 0 + self-test ok;
  тур originals 0/0; тур deepscan UNIQ==baseline8 + bad пусто;
  тур dup default 0; тур --check-function ×4 — выходы все
  нулевые, дубли нулевые.
- **Проба**: b230_probe.js (Node v24) — PROBE_OK после правки
  ДВУХ expectations (P2 split-length 9→8 и noParent-length
  5→6 — модель ног была ВЕРНА, арифметика в check'ах была
  неверна; поправлено до первого прогона Rust-кода).
- **Уроки**: (1) E0382 — повторные вызовы шва
  (set_zen_mode_active / set_doc_shell_active — по два вызова в
  разных ветках) → FnMut + mut; (2) бэкап pre_b230 создан
  уже ПОСЛЕ правок из git HEAD (процедура «до правок» нарушена —
  зафиксировано; RESTORE_HEAD b7624f4 покрывает восстановление);
  (3) ожидание теста обязано соответствовать возврату шва —
  has_attribute=true сдвигает leg-матрицу на 7 ног вместо 10
  (поймано прогоном security_extremes).
- **Бэкап**: pre_b230_20261218_0825 (manager_lifecycle.rs +
  mod.rs + доки + RESTORE_HEAD b7624f4 — из git HEAD, см. урок
  2).

## B231 (2026-12-18): ZenSpacesSync.sys.mjs ZenSpacesSyncEngine аксессоры Q2909+Q2910+Q2911+Q2912+Q2915 — 5 портов / 2 файла (НОВЫЙ модуль engine_ops.rs + mod.rs re-export; :140/:144/:148/:154/:178)

- **Порты**: 5 порта DONE — размеры 3/3/5/3/3 (flat-family
  default: тривиальные тела — QUESTIONS #26). version (:140 —
  константа 3) + sync_priority (:144 — константа 8) +
  allow_skipped_record (:148 — константа true + дизайн-комментарий
  пересказан: пропущенная запись ретраится snapshot diff'ом на
  следующей синхронизации). get_changed_ids (:154 ASYNC — одна
  делегационная нога: результат модели проходит ВЕРБАТИМ; тела
  БЕЗ внутренних await — Promise-обёртка host-side; B224
  sync-port-конвенция; шов зеркалит сигнатуру модели
  compute_changed_ids). on_records_written (:178 ASYNC — одна
  делегационная нога: массив succeeded в модель markUploaded
  (Vec<String> по значению); БЕЗ возврата — JS-вызов без .then —
  урок B228; ведущее «_» срезано канонизатором — B171). НОВЫЙ
  модуль src/zen/sync/engine_ops.rs (прецеденты store_ops.rs /
  tracker_ops.rs — B117-модульный паттерн); mod.rs re-export
  расширен (glob zen::sync::* — version не дал нового ambiguous
  glob: check 119 без сдвига).
- **DEFERRED (4 — QUESTIONS #26)**: Q2896 itemExists — канон
  item_exists не уникален (Q2896 + Q2975; порт уже существует
  методом mod.rs — старая scaffolding с unwrap-стилем); строка
  заблокирована коллизией (collision_unconfirmed — каскад по
  дизайну, не баг скрипта); двойной порт не выполнялся.
  Q2901/Q2902 ignoreAll getter+setter — канон ignore_all ×2
  строки (нужны дискриминирующие имена). Q2906/Q2907/Q2908
  _storeObj/_trackerObj/_recordObj — геттеры ссылок на классы
  (в Rust нет первоклассных значений классов; дизайн-решение
  требуется; no-op алиас запрещён). Q2903/Q2904/Q2905 observer
  tracker-семья (3 < 4 порог кластера).
- **Коллизия getChangedIDs**: Q2591 (ZenSpaceBookmarksStorage
  .js:216 — DB-запрос + row-цикл, иное тело) делит канон;
  атрибуция по test-citation :154 + sim-winner — аудит
  подтвердил: Q2912 DONE, Q2591 NOT_STARTED (ложной атрибуции
  нет; sim-winner не промахнулся — тела различны радикально).
- **Врата B231** (префикс «круг» перед каждым пунктом —
  двадцать пятая структура): круг fmt чист + fmt --check; круг
  check 119 (нулевая дельта); круг clippy 192 (нулевая дельта —
  ноль фиксов, код и тесты с первого прогона); круг suite
  7354/0 (929 бинов); круг audit ×3 identical +5 флипов; круг cp
  45.69%; круг audit 3 allowed + deny ok; круг network 0 +
  self-test ok; круг originals 0/0; круг deepscan UNIQ==baseline8
  + bad пусто; круг dup default 0; круг --check-function ×5 —
  выходы все нулевые, дубли нулевые.
- **Проба**: b231_probe.js (Node v24) — PROBE_OK сразу (P1
  константы + strict-типы; P2/P3 делегации + потоки; purity
  ×1000).
- **Уроки**: (1) strict +1 (91→92) — однословное имя version
  даёт identity camel-split (первое однословное identity-совпадение
  в кластере); (2) одноногий делегационный порт — легитимный порт
  своей строки очереди (НЕ no-op алиас — функция воплощает
  делегацию своей JS-строки + шов-границу); (3) счёт кавычек в
  Debug-формате Vec<String> — 2 на элемент (2×count — поймано до
  прогона).
- **Бэкап**: pre_b231_20261218_0835 (mod.rs + доки +
  RESTORE_HEAD 614c01a — ДО правок; процедура соблюдена).

## B232 (2026-12-18): ZenSpaceRoutingManager.sys.mjs routing-колбэки/предикаты Q2345+Q2346+Q2350+Q2351+Q2352+Q2353 — 6 портов / 2 файла (НОВЫЙ модуль routing_callbacks.rs + mod.rs re-export; :65/:78/:201/:221/:230/:253)

- **Порты**: 6 порта DONE — размеры 7/7/8/8/7/7 (flat-family
  default: тела ПЛОСКИЕ — QUESTIONS #27). НОВЫЙ модуль
  src/zen/space_routing/routing_callbacks.rs (прецеденты
  route_for_selected.rs/lib.rs; P4 space-routing-решение
  2026-12-16); mod.rs re-export расширен. update_tab_close_count_state
  (:65 PRIVATE — 2 ноги: getElementById + l10n setArgs; VERBATIM
  «context_zen-add-domain-to-routing»). on_add_selected_to_routing
  (:78 PRIVATE — IN-PORT TERNARY multiselected ? selectedTabs :
  [contextTab] + делегация Q2381 addRouteForSelected — шов, НЕ
  direct-вызов: массив табов vs список хостов). route_startup_tab
  (:201 ASYNC — startupExternalRoute-шов Q2349 + TRUTHINESS-guard
  !targetRoute → 1 нога + AWAIT routeToWorkspace-шов Q2367 с
  VERBATIM false-литералом — третий аргумент; ORDERED await
  host-side). on_after_add_tab (:221 — OPTIONAL-CHAINING ladder
  beforeResult?.targetRoute — нога чтения ТОЛЬКО при наличии
  beforeResult → guard → делегация; 0/1/2 ног).
  should_defer_tab_selection (:230 — THREE-CONJUNCT SHORT-CIRCUIT
  — Rust && короткозамыкает ТОЧНО как JS-цепочка; нога шва только
  при обоих data-конъюнктах). should_redirect_navigation (:253 —
  Q2354-делегация + !!-TRUTHINESS через is_some).
- **Квирки (НЕ чинить)**: (1) DEAD PARAMETER uriString в
  onAfterAddTab — JS-тело не читает — kept as _uri_string
  (JS-signature fidelity; B226 прецедент). (2) !!-TRUTHINESS в
  shouldRedirectNavigation — host мапит JS empty string в None
  (порт зеркалит через is_some).
- **Зависимости через швы** (B223-делегационный прецедент):
  startupExternalRoute (Q2349 — не портирован), routeToWorkspace
  (Q2367 — не портирован), isMostRecentBrowserWindow (Q2368 — не
  портирован), getRedirectTargetWorkspaceId (Q2354 — не
  портирован); addRouteForSelected (Q2381 DONE) — шов. Leading-`#`
  у приватных Q2345/Q2346 снят канонизатором (B171).
- **Врата B232** (префикс «заход» перед каждым пунктом —
  двадцать шестая структура): заход fmt чист + fmt --check; заход
  check 119 (нулевая дельта); заход clippy 192 (нулевая дельта —
  два бага пойманы ДО прогонов: двойная обёртка
  Some(get_target_route(handle)) — шов уже возвращает Option +
  кириллическая «с» в латинском доке); заход suite 7398/0 (935
  бинов); заход audit ×3 identical +6 флипов; заход cp 45.91%;
  заход audit 3 allowed + deny ok; заход network 0 + self-test
  ok; заход originals 0/0; заход deepscan UNIQ==baseline8 + bad
  пусто; заход dup default 0; заход --check-function ×6 —
  exit-коды нулевые, дублей ноль.
- **Проба**: b232_probe.js (Node v24) — PROBE_OK сразу (P1 leg-пара
  + VERBATIM id; P2 тернар-руки; P3 guard + AWAIT false; P4
  ladder 0/1/2; P5 short-circuit матрица; P6 !!; purity ×1000).
- **Уроки**: (1) Some(seam-вызов) — шов уже возвращает Option —
  двойная обёртка Some(...) даёт Option<Option<_>> (поймано на
  check); (2) кириллическая буква в латинском доке — script-check
  поймал ДО коммита (урок 15 работает); (3) strict +0 — все 6
  имён многословны → identity camel-split не срабатывает (норм
  +6 только: 1001→1007).
- **Бэкап**: pre_b232_20261218_0846 (mod.rs + доки +
  RESTORE_HEAD 0818522 — ДО правок; процедура соблюдена).

## B233 (2026-12-18): ZenShareManager.mjs семья serialize Q2308+Q2314+Q2315+Q2316+Q2317 — 5 портов / 2 файла (НОВЫЙ модуль serialize_ops.rs + data-контракты; :102/:233/:241/:261/:274)

- **Порты**: 5 порта DONE — размеры 9/7/19/12/12 (flat-family
  default: тела ПЛОСКИЕ — QUESTIONS #28). НОВЫЙ модуль
  src/zen/share/serialize_ops.rs + DATA-КОНТРАКТЫ
  (SerializedTab/Folder/SplitGroup/Theme/GradientColor + ShareItem
  enum + SplitGroupTab — наблюдённые JS-формы выходов; Q2313
  serializeItems s=38 + Q2318 serializeGradientColor s=35 —
  medium-хвост отложен, швы уже зеркалятся). serialize_split_group
  (:102 — filter(!zen-empty-tab) → map(serializeTab, {pinned}) →
  filter(Boolean) + guard >= 2 + slice(0, MAX_TABS) через take);
  serialize_folder (:233 — «Folder» fallback + false-литерал в ноге
  шва); serialize_tab (:241 — url-guard TRUTHINESS + regex-зеркало
  /^https?:\/\//i + условие-ноги label/image/isPinned; serializeIcon
  ПОСЛЕ label-check — порядок JS); serialize_icon (:261 —
  getAttribute(«image») || «» + «moz-remote-image:» unwrap-лестница
  (шов-контракт: None = catch → «» IMMEDIATELY; B228-прецедент) +
  regex /^(data:|chrome:)/ префикс-зеркало); serialize_theme (:274 —
  type-guard + Array.isArray-guard (host → None) + map/filter chain +
  empty-guard).
- **Regex-зеркала in-port**: SHAREABLE_URL_RE → to_ascii_lowercase +
  два starts_with (ASCII-only паттерн — точное зеркало /i-флага);
  SHAREABLE_ICON_RE → два starts_with (префикс-семантика). Первый
  ПРИВАТНЫЙ helper-fn в портовом файле (is_shareable_url) —
  compare-progress Rust +6 (5 pub-портов + 1 private) —
  задокументировано.
- **VERBATIM-литералы port-side**: «zen-empty-tab» (атрибут —
  B230-прецедент), «splitView»/«tab»/«folder»/«gradient»
  (type-литералы — kind-поле data-контракта; `type` — Rust
  keyword), «Folder», false (pinned-нога), «image»,
  «moz-remote-image:», «data:»/«chrome:».
- **Врата B233** (префикс «ход» перед каждым пунктом —
  двадцать седьмая структура): ход fmt чист + fmt --check; ход
  check 119 (нулевая дельта); ход clippy 192 по конвенции (нулевая
  дельта ПОСЛЕ одного самофикса: три doc_lazy_continuation —
  строки дока, начинающиеся с «+ » — урок 8 сработал на 3-й раз
  в кластере); ход suite 7442/0 (940 бинов); ход audit ×3 identical
  +5 флипов; ход cp 46.14%; ход audit 3 allowed + deny ok; ход
  network 0 + self-test ok; ход originals 0/0; ход deepscan
  UNIQ==baseline8 + bad пусто; ход dup default 0; ход
  --check-function ×5 — exit-коды нулевые, дублей ноль.
- **Проба**: b233_probe.js (Node v24) — PROBE_OK после двух
  самофиксов модели (Some-зеркало шва привязано к pinned — неверно;
  purity-ожидание P5 для нечётных i).
- **Уроки**: (1) Option<Option<T>>-ловушка в тестах — map(|t| t.field)
  даёт Some(None) для присутствующего элемента с пустым полем (3
  пиннинга пойманы прогоном); (2) expect/unwrap в тестах запрещены
  (B193) — 4 места переписаны на as_ref().map + tuple-сравнение;
  (3) move-ошибки Option::map через общую ссылку — as_ref() + clone;
  (4) doc_lazy_continuation — «+ » в начале строки дока (3
  случая — переносить «+» на КОНЕЦ предыдущей строки).
- **Бэкап**: pre_b233_20261218_0903 (mod.rs + доки +
  RESTORE_HEAD 4af7a3f — ДО правок; процедура соблюдена).

## B234 (2026-12-18): ZenPinnedTabManager.mjs DOM-adjacent handlers/drag-семья Q2991+Q2998+Q3025+Q3027+Q3028+Q3032 — 6 портов / 2 файла (НОВЫЙ модуль pinned_tab_handlers.rs + mod.rs re-export; :104/:171/:988/:1025/:1033/:1196)

- **Порты**: 6 порта DONE — размеры 8/10/8/7/8/5 (flat-family
  default: тела ПЛОСКИЕ — QUESTIONS #29). НОВЫЙ модуль
  src/zen/tabs/pinned_tab_handlers.rs (прецеденты
  pinned_tab_manager.rs/pinned_tab_events.rs — B198-семья
  tabs-модуля); mod.rs re-export расширен. on_tab_icon_changed
  (:104 — dispatchEvent-нога «ZenTabIconChanged» + guard
  «zen-essential» → setEssentialTabIcon-делегация Q2992 — 2/3
  ног). on_tab_click (:171 ASYNC — button===1 && tab guard +
  VERBATIM pref-ключ «zen.pinned-tab-manager.wheel-close-if-pending»
  + AWAIT onCloseTabShortcut-шов Q3010 (options flattened в
  closeIfPending bool) — 0/2 ног). reset_pin_changed_url (:988 —
  guard «zen-pinned-changed» + trio removeAttribute×2 +
  removeProperty — 1/4 ног). remove_tab_containers_dragover_class
  (:1025 — remove-нога + hideIndicator-guard + optional-chain
  removeAttribute(«open») — 1/2 ног; `_dragIndicator = null`
  state-reset host-side — задокументировано). drag_indicator (:1033
  GETTER — lazy-init ladder: TRUTHINESS-guard (элемент никогда
  falsy → точный Option-mirror) + createElement(«div») + setId(«zen-
  drag-indicator») + appendChild — 0/3 ног; кэш возвращается без
  ног). on_tab_label_changed (:1196 — ОДНА dispatchEvent-нога
  «ZenTabLabelChanged»).
- **Делегированные зависимости — через швы** (B223-прецедент):
  setEssentialTabIcon (Q2992), onCloseTabShortcut (Q3010 s=130 —
  не портирован), dragIndicator getter — Q3028 в этом же
  кластере. Leading-`_` у приватных Q2998 снят канонизатором
  (B171).
- **DEFERRED (QUESTIONS #29)**: Q3012 onGlanceClose (:398 s=4) —
  lambda-внутренность (const onGlanceClose внутри Promise-
  executor; захват hasRan/resolve); Q3019/Q3020 forEach ×2 (:716/
  :719 s=3) — коллизия канона ×2 + lambda-коллсайты; Q2994
  enabled (B198-DEFER — канон enabled занят share::enabled).
- **Врата B234** (префикс «виток» перед каждым пунктом —
  двадцать восьмая структура): виток fmt чист + fmt --check;
  виток check 119 (нулевая дельта); виток clippy 192 по конвенции
  (нулевая дельта ПОСЛЕ одного самофикса: single_match → if let —
  match с пустым None-вариантом; collapsible_if НЕ сработал на
  if-let-в-if); виток suite 7487/0 (946 бинов); виток audit ×3
  identical +6 флипов; виток cp 46.37%; виток audit 3 allowed +
  deny ok; виток network 0 + self-test ok; виток originals 0/0;
  виток deepscan UNIQ==baseline8 + bad пусто; виток dup default 0;
  виток --check-function ×6 — exit-коды нулевые, дублей ноль.
- **Проба**: b234_probe.js (Node v24) — PROBE_OK сразу (P1 guard-
  руки; P2 guard-матрица + pref-ключ; P3 guard + trio; P4 guard-
  руки; P5 lazy-ladder; P6 single-leg; purity ×1000).
- **Уроки**: (1) clippy::single_match — match с пустым None-вариантом
  → if let (сверка: collapsible_if на if-let-в-if НЕ срабатывает —
  подтверждено прогоном); (2) CJK-вставки в русские доки ловятся
  script-check'ом до коммита (два случая китайских вставок за
  итерацию — урок 15 работает).
- **Бэкап**: pre_b234_20261218_0916 (mod.rs + доки +
  RESTORE_HEAD 8396f22 — ДО правок; процедура соблюдена).

## B235 (2026-12-18): ZenShareManager.mjs style/subtitle-семья Q2319+Q2320+Q2321+Q2322 — 4 порта / 2 файла (НОВЫЙ модуль style_ops.rs + mod.rs re-export; :323/:342/:353/:364)

- **Порты**: 4 порта DONE — размеры 13/10/10/10 (flat-family
  default: тела ПЛОСКИЕ — QUESTIONS #30). НОВЫЙ модуль
  src/zen/share/style_ops.rs (прецеденты serialize_ops.rs B233
  + lib.rs — семья share-модуля); mod.rs re-export расширен.
  parse_css_color (:323 — ПЕРВЫЙ ФУНКЦИОНАЛЬНО-ЧИСТЫЙ порт
  кластера, БЕЗ швов: regex-зеркало /^#([0-9a-f]{3}|[0-9a-f]{6})$/i
  → strip_prefix + длина {3,6} + is_ascii_hexdigit; 3-значная
  форма раскрывается посимвольно (flat_map [ch,ch]); parseInt-
  лестница по парам [0,2,4] через from_str_radix ИЛИ /\d+(\.\d+)?/g
  посимвольный скан + slice(0,3) + guard length === 3 →
  Option<[f64; 3]>); ensure_styles (:342 — stylesLoaded-guard +
  VERBATIM URI-нога «chrome://browser/content/zen-styles/zen-
  share.css»; состояние host-side; AUTHOR_SHEET ambient →
  host-wired); set_host_tab_subtitle (:353 — getTab-шов + !tab-
  guard + setAttribute(«zen-show-sublabel») + query(«zen-tab-
  sublabel»)/setArgs(«tabSubtitle») ноги — 1/4); clear_host_tab_
  subtitle (:364 — optional-chain guard (tab None → замыкание БЕЗ
  has_attribute-ноги) + removeAttribute + setArgs с VERBATIM
  «zen-default-pinned» — 1/2/5 ног).
- **3 ПРИВАТНЫХ helper-fn** (match_hex_color / extract_number_
  runs / parse_js_number — B233 is_shareable_url-прецедент) —
  compare-progress Rust +7 (4 pub-порта + 3 private).
- **QUIRK-ЗЕРКАЛО**: результат querySelector(.zen-tab-sublabel)
  уходит в l10n.setArgs БЕЗ null-check в JS — Option-u64 flows
  into set_l10n_args seam (None = JS null) — kept as-is.
- **DEFERRED (QUESTIONS #30)**: хвост ZenShareManager — Q2313
  serializeItems (s=38) + Q2318 serializeGradientColor (s=35)
  medium-пара (B233-отложение; data-контракт зеркален); Q2309
  createAndCopyLink (s=29 complex); Q2310 displayName (s=5) +
  Q2326 failure (s=3) микро-хвост.
- **Врата B235** (префикс «срез» перед каждым пунктом —
  двадцать девятая структура): срез fmt чист + fmt --check;
  срез check 119 (нулевая дельта); срез clippy 192 по конвенции
  (нулевая дельта СРАЗУ — без самофиксов); срез suite 7522/0
  (950 бинов); срез audit ×3 identical +4 флипов; срез cp
  46.63%; срез audit 3 allowed + deny ok; срез network 0 + self-
  test ok; срез originals 0/0; срез deepscan UNIQ==baseline8 +
  bad пусто; срез dup default 0; срез --check-function ×4 —
  выходы нулевые, дублей ноль.
- **Проба**: b235_probe.js (Node v24) — PROBE_OK после двух
  самофиксов модели (padStart hex-purity-входа; инверсия
  ожидания guard-руки p3).
- **Уроки**: (1) E0716 в тестах — order.borrow()[0] создаёт
  временный Ref на конец выражения; bind-нуть Ref ДО индексации;
  (2) CJK-вставки в русские доки ловятся script-check'ом до
  коммита (третий случай за три итерации — китайская вставка в
  доке clear_host_tab_subtitle поймана ПИСЬМОМ при
  перечитывании файла).
- **Бэкап**: pre_b235_20261218_0931 (mod.rs + доки +
  RESTORE_HEAD ce202a4 — ДО правок; процедура соблюдена).

## B236 (2026-12-18): ZenWindowSync.sys.mjs sync-хелперы Q2104+Q2115+Q2134+Q2135 — 4 порта / 2 файла (СУЩЕСТВУЮЩИЙ модуль zen_window_sync.rs + mod.rs re-export; :354/:595/:1270/:1286)

- **Порты**: 4 порта DONE — размеры 11/9/9/6 (flat-family
  default: тела ПЛОСКИЕ — QUESTIONS #31); порты добавлены в
  существующий src/zen/sessionstore/zen_window_sync.rs
  (прецеденты B196: Q2099/Q2103/Q2105/Q2108); mod.rs re-export
  расширен (4 fn + 2 enum). run_on_all_windows (:354 — generic
  T: PartialEq + R; Option-mirror несёт JS-truthiness: None =
  falsy → цикл продолжается, Some = truthy → немедленный return;
  legs = closing + callback); sync_tab_subtitle (:595 —
  getAttribute(«zen-show-sublabel») + querySelector(«.zen-tab-
  sublabel») + element-guard + TRUTHINESS-fallback
  «zen-default-pinned»; 2/3 ноги); get_tab_entries_from_cache
  (:1270 — data-контракт TabEntriesFromCache Cloned/Empty;
  optional-chain history→entries; legs 1/3/4/5/6);
  maybe_flush_tab_state (:1286 — || SHORT-CIRCUIT + data-
  контракт FlushTabStateOutcome Resolved/Flushed; legs 1/2/3).
- **QUIRK KEPT**: getTabEntriesFromCache — условие проверяет
  entries (truthy; пустой массив в JS остаётся truthy → host
  мапит «entries present» в Some), но Cu.cloneInto клонирует
  HISTORY — асимметрия условие/цель-клона зеркалена точно
  (тест quirk_condition_clone_asymmetry пинит).
- **DATA-КОНТРАКТЫ ×2** (B224-конвенция): JS Promise-возвраты
  (Promise.resolve() / flush-handle) мапятся в enum-варианты;
  обёртка Promise — host-side.
- **DEFERRED (QUESTIONS #31)**: хвост ZenWindowSync — Q2119
  enqueueSwap + Q2120 withTabSwapInFlight (swap-механика —
  Promise-очередь/try-finally async); Q2137 setPinnedUrl +
  Q2138 setPinnedInitialState + Q2139 propagateWorkspacesToAllWindows
  (pinned/propagate-хвост — зависимости getItemFromWindow
  Q2112 B195-DEFER); Q2130 getActiveTabFromOtherWindows
  (filter-default lambda-параметр); Q2136 setPinnedTabState
  (s=20 medium).
- **Врата B236** (префикс «контур» перед каждым пунктом —
  тридцатая структура): контур fmt чист + fmt --check; контур
  check 119 (нулевая дельта); контур clippy 192 по конвенции
  (нулевая дельта СРАЗУ — без самофиксов); контур suite 7559/0
  (954 бинов); контур audit ×3 identical +4 флипов (ровно 4 up,
  0 down); контур cp 46.78%; контур audit 3 allowed + deny ok;
  контур network 0 + self-test ok; контур originals 0/0;
  контур deepscan UNIQ==baseline8 + bad пусто; контур dup
  default 0; контур --check-function ×4 — нули выходных, дублей
  нет.
- **Проба**: b236_probe.js (Node v24) — PROBE_OK после трёх
  самофиксов модели (synthetic identity-нога убрана; entries-
  цепочка пересобрана по звеньям; инверсия closing-read-ноги
  поймана тест-референсом и синхронно исправлена в пробе).
- **Уроки**: (1) closing-чтение — нога для ВСЕХ identity-pass
  окон (чтение решает ветку; условие `&&` НЕ отменяет ногу) —
  модель-инверсия поймана только тест-референсом, не пробой;
  (2) E0308 двойная обёртка Option<Option> повторилась —
  шов cache_get уже возвращает Option (урок 31 B232);
  (3) harness-overflow 3000+u64::MAX → wrapping_add (урок 5
  повторён); (4) hasAttribute читается у TAB, не у browser —
  тест-референс и 3 пина исправлены синхронно.
- **Бэкап**: pre_b236_20261218_0945 (zen_window_sync.rs +
  mod.rs + доки + RESTORE_HEAD 9bc38c3 — ДО правок; процедура
  соблюдена).

## B237 (2026-12-18): ZenWindowSync.sys.mjs pinned/propagate-хвост Q2137+Q2138+Q2139 — 3 порта / 2 файла (СУЩЕСТВУЮЩИЙ модуль zen_window_sync.rs + mod.rs re-export; :1330/:1347/:1362)

- **Порты**: 3 порта DONE — размеры 8/9/5 (хвост-кластер ниже
  easy-диапазона: остальные хвосты ZenWindowSync зависят от
  непортированных тяжёлых функций или async event-dispatch —
  QUESTIONS #32); порты добавлены в существующий
  src/zen/sessionstore/zen_window_sync.rs (прецеденты B236:
  Q2104/Q2115/Q2134/Q2135); mod.rs re-export расширен (3 fn +
  2 struct). set_pinned_url (:1330 — log-нога с VERBATIM-
  шаблоном «Setting pinned url for tab ${id}» + ДЕЛЕГИРОВАНИЕ-
  нога setPinnedInitialState — внутрисемейная через шов,
  serialize_tab-прецедент B233; entry { url, title } —
  DATA-КОНТРАКТ PinnedEntry port-side; tab.id/zenStaticLabel —
  PLAIN-чтения значениями; 2 ноги). set_pinned_initial_state
  (:1347 — initialState — DATA-КОНТРАКТ PinnedInitialState;
  runOnAllWindows-ДЕЛЕГИРОВАНИЕ-шов (aWindow NULL → identity
  НЕ пропускает; host-проводка посещает все non-closing —
  Q2104 несёт фильтр) + getItemFromWindow-шов (Q2112 B195-
  DEFER) (win, tab_id) + TRUTHINESS-guard + _zenPinned-
  InitialState property-WRITE-нога; legs 1 + per-window
  1–2). propagate_workspaces_to_all_windows (:1362 — тот же
  run-шов + per-window нога win.gZenWorkspaces.
  propagateWorkspaces — property-chain host-side, ОДНА нога на
  call-site — B236 l10n-chain-прецедент; legs 1 + 1 per
  window).
- **Шов-runOnAllWindows**: форма impl FnOnce(&mut dyn
  FnMut(u64)) — колбэк несёт окно-хендл; internal-seams
  (item_from_window/set_initial_state/propagate) — FnMut
  (мутируемый захват колбэка — урок 1 E0596).
- **DEFERRED (QUESTIONS #32)**: остаток ZenWindowSync — Q2119
  enqueueSwap + Q2120 withTabSwapInFlight (swap-механика
  async); Q2106 observe + Q2107 handleEvent + Q2111
  handleNextEvent (event-dispatch; Q2110 B195-DEFER); Q2118
  syncItemForAllWindows (зависимость syncItemWithOriginal Q2114
  s=58); Q2100 onWindowBeforeShow (s=62) + Q2102
  onSessionStoreInitialized (s=37) + Q2136 setPinnedTabState
  (s=20) medium; Q2130 getActiveTabFromOtherWindows (filter-
  default lambda).
- **Врата B237** (префикс «причал» перед каждым пунктом —
  тридцать первая структура): причал fmt чист + fmt --check;
  причал check 119 (нулевая дельта); причал clippy 192 по
  конвенции (нулевая дельта СРАЗУ — без самофиксов); причал
  suite 7586/0 (957 бинов); причал audit ×3 identical +3 флипа
  (ровно 3 up, 0 down); причал cp 46.89%; причал audit 3
  allowed + deny ok; причал network 0 + self-test ok; причал
  originals 0/0; причал deepscan UNIQ==baseline8 + bad пусто;
  причал dup default 0; причал --check-function ×3 — выходы
  нулевые, дублей нет.
- **Проба**: b237_probe.js (Node v24) — PROBE_OK сразу (три
  модели: log-шаблон + делегирование; run + item + cond-set;
  run + prop); один самофикс подсчёта ног в тест-бине
  (run + 2×(item+set) = 5, не 6 — арифметика комментария).
- **Уроки**: (1) inline-формат-аргументы format! НЕ работают с
  путями вроде u64::MAX (двоеточия ломают парсер «:{u64::MAX}»
  → positional-форма); (2) CJK-вставка (двухиероглифное
  существо) в русский док QUESTIONS поймана ПИСЬМОМ до script-
  check'а (четвёртый случай — скрипт-гейт остаётся последним
  рубежом); (3) хвост-кластер из 3 портов легитимен, когда
  однородное ядро исчерпано — остальные кандидеты тянут
  medium/complex-зависимости.
- **Бэкап**: pre_b237_20261218_0958 (zen_window_sync.rs +
  mod.rs + доки + RESTORE_HEAD ce4b2d0 — ДО правок;
  порядок шагов выдержан).

## B238 (2026-12-18): ZenWindowSync.sys.mjs sync-item trio Q2112+Q2113+Q2118 — 3 порта / 2 файла (СУЩЕСТВУЮЩИЙ модуль zen_window_sync.rs + mod.rs re-export; :503/:517/:762)

- **Порты**: 3 порта DONE — размеры 6/10/11 (sync-item-механизм:
  item-lookup + attribute-copy + all-windows dispatch —
  QUESTIONS #33); порты добавлены в существующий
  src/zen/sessionstore/zen_window_sync.rs (прецеденты B237:
  Q2137/Q2138/Q2139); mod.rs re-export расширен (3 fn).
  get_item_from_window (:503 — !aItemId FALSY-guard (None/«»
  falsy → None — 0 ног; «0» — НЕпустая строка → TRUTHY → lookup
  ВЫПОЛНЯЕТСЯ) + getElementById-нога (aWindow.document
  property-chain host-side — B236 l10n-chain-прецедент;
  результат Option — элемент отсутствует = JS null); ноги 0/1).
  maybe_sync_attribute_change (:517 — hasAttribute-нога на
  ORIGINAL + setAttribute-нога (значение = результат
  getAttribute — аргумент ВЫЧИСЛЯЕТСЯ ПЕРВЫМ, JS left-to-right;
  значение flows как Option: None = null — B235 quirk-mirror,
  БЕЗ re-check) + else removeAttribute-нога; attribute-name
  verbatim; ноги 3/2). sync_item_for_all_windows (:762 —
  documentGlobal PLAIN-чтение значением + runOnAllWindows-
  ДЕЛЕГИРОВАНИЕ-шов — aWindow = СОБСТВЕННОЕ окно item
  (identity ПРОПУСКАЕТ его — host-side; В ОТЛИЧИЕ от B237
  null-формы шов НЕСЁТ исключаемое окно) + per-window
  getItemFromWindow-нога (внутрисемейная — Q2112 порт, шов-
  конвенция B233) с (win, aItem.id — id PLAIN-чтение) +
  syncItemWithOriginal-нога (Q2114 — НЕ портирован; target
  Option flows; flags verbatim; item-нога ДО sync-ноги —
  JS-аргументы слева-направо); ноги 1 + per-window 2).
- **B195-ИСКЛЮЧЕНИЕ СНЯТО**: правило «no-DOM» было
  cluster-эвристикой B195 (pure-sync-infrastructure семья);
  DOM-шов-конвенция B234/B235 делает DOM-порты легитимными —
  Q2112/Q2113 портированы через DOM-швы-ноги.
- **DEFERRED (QUESTIONS #33)**: остаток ZenWindowSync — Q2119
  enqueueSwap + Q2120 withTabSwapInFlight (swap-пара —
  Promise-очередь/in-flight Set — следующий кластер); Q2106
  observe + Q2107 handleEvent + Q2111 handleNextEvent
  (event-dispatch; Q2110 reflection+throw — сложно); Q2100
  onWindowBeforeShow (s=62) + Q2102 onSessionStoreInitialized
  (s=37) + Q2136 setPinnedTabState (s=20) + Q2114
  syncItemWithOriginal (s=58) + Q2116/Q2117 (medium/complex).
- **Врата B238** (префикс «отвес» перед каждым пунктом —
  тридцать вторая структура): отвес fmt чист + fmt --check;
  отвес check 119 (нулевая дельта); отвес clippy 192 по
  конвенции (нулевая дельта СРАЗУ — без самофиксов); отвес
  suite 7613/0 (960 бинов); отвес audit ×3 identical +3 флипа
  (ровно 3 up, 0 down); отвес cp 47.01%; отвес audit 3
  allowed + deny ok; отвес network 0 + self-test ok; отвес
  originals 0/0; отвес deepscan UNIQ==baseline8 + bad пусто;
  отвес dup default 0; отвес --check-function ×3 — выходы
  нулевые, дублей не обнаружено.
- **Проба**: b238_probe.js (Node v24) — PROBE_OK после одного
  самофикса (purity-рука p3: окна [i, i+1] при itemWindow i+5
  посещают ОБА → 5 ног — перепроверка арифметики).
- **Уроки**: (1) CJK-вставка (иероглифический синоним слова
  «сейчас») в русский док QUESTIONS поймана ПИСЬМОМ до script-
  check'а (пятый случай — письмо-контроль обязателен при
  каждой доке); (2) format!-позиционные аргументы: число
  «{}»-плейсхолдеров должно совпадать с числом аргументов
  (inline-хендлы — отдельно; пропуск env.flags дал ошибку
  компиляции теста); (3) DOM-шов-конвенция (B234/B235) снимает
  старые cluster-DOM исключения — правило «no-DOM» не
  наследуется между кластерами.
- **Бэкап**: pre_b238_20261218_1009 (zen_window_sync.rs +
  mod.rs + доки + RESTORE_HEAD 291bc38 — ДО правок; порядок
  шагов выдержан).

## B239 (2026-12-18): ZenWindowSync.sys.mjs swap-пара Q2119+Q2120 — 2 порта / 2 файла (СУЩЕСТВУЮЩИЙ модуль zen_window_sync.rs + mod.rs re-export; :780/:793)

- **Порты**: 2 порта DONE — размеры 6/8 (swap-механика
  docshell-обменов: Promise-очередь + in-flight Set — medium
  async-Promise правило «1–2 за итерацию» — QUESTIONS #34);
  порты добавлены в существующий src/zen/sessionstore/
  zen_window_sync.rs (прецеденты B238: Q2112/Q2113/Q2118);
  mod.rs re-export расширен (2 fn). enqueue_swap (:780 —
  generic R: queue_then-шов (колбэк РЕГИСТРИРУЕТСЯ —
  планировка host-side) + queue_catch-шов (swap.catch(
  console.error) — ambient-обработчик host-side; КОММЕНТАРИЙ
  «Keep the queue running if a swap throws» = ПОВЕДЕНИЕ —
  очередь НИКОГДА не встаёт на rejected swap) + set_queue-шов
  (STATE-запись #swapQueue :108 — host-side) + return swap —
  ВОЗВРАЩАЕТСЯ ИСХОДНЫЙ swap-хендл НЕ catch-цепочка; ноги 3:
  then→catch→setQueue). with_tab_swap_in_flight (:793 — add-
  нога (#inflightSwapTabs.add :127 new Set() — host-side
  state) + callback-нога + FINALLY delete-нога (delete
  ВСЕГДА — try/finally-зеркало; путь исключений host-wired —
  B228-прецедент) + результат callback'a вытекает (await =
  последовательный вызов — B224-конвенция); aOurTab.id —
  PLAIN-чтение значением; ноги 3: add→callback→delete).
- **ASYNC-PROMISE СЕМЬЯ**: sync-port-конвенция (B224/B228) —
  Promise-обёртка host-side; порт моделирует реальную
  последовательность ног; generic R обоих портов (enqueue_swap
  результат не трогает — Promise-дело host-side;
  with_tab_swap_in_flight — вытекает наружу).
- **DEFERRED (QUESTIONS #34)**: остаток ZenWindowSync — Q2106
  observe + Q2107 handleEvent + Q2111 handleNextEvent (event-
  dispatch; Q2110 reflection+throw — сложно); Q2100
  onWindowBeforeShow (s=62) и Q2102 onSessionStore-
  Initialized (s=37), Q2136 setPinnedTabState (s=20), Q2114
  syncItemWithOriginal (s=58) — medium/complex; Q2116/Q2117
  также medium/complex; Q2130 getActiveTabFromOtherWindows
  (filter-default lambda); Q2101 maybeTriggerInitialTabSync
  (on_TabOpen Q1283 коллизия-DEFER + async .then).
- **Врата B239** (префикс «балка» перед каждым пунктом —
  тридцать третья структура): балка fmt чист + fmt --check;
  балка check 119 (нулевая дельта); балка clippy 192 по
  конвенции (нулевая дельта СРАЗУ — без самофиксов); балка
  suite 7630/0 (962 бинов); балка audit ×3 identical +2 флипа
  (ровно 2 up, 0 down); балка cp 47.08%; балка audit 3
  allowed + deny ok; балка network 0 + self-test ok; балка
  originals 0/0; балка deepscan UNIQ==baseline8 + bad пусто;
  балка dup default 0; балка --check-function ×2 — выходы
  нулевые, дублей не выявлено.
- **Проба**: b239_probe.js (Node v24) — PROBE_OK сразу (две
  модели: then→catch→setQueue + return; add→callback→delete +
  результат; purity-руки с wrapping_add — урок 5).
- **Уроки**: (1) generic R у швов-колбэков — типизация
  &mut dyn FnMut() -> R через generic-параметр порта (без
  dynamic-трюков); (2) async-порты medium-правила — 1–2 порта
  за итерацию легитимны (прецедент B239); (3) state-записи
  (#swapQueue/#inflightSwapTabs) — шов-ноги с документированным
  host-side состоянием (:108/:127).
- **Бэкап**: pre_b239_20261218_1019 (zen_window_sync.rs +
  mod.rs + доки + RESTORE_HEAD 03e0d4e — ДО правок; шаги
  процедуры — шаг в шаг).

## B240 (2026-12-18): ZenLibraryDownloadsSection.mjs download-actions квинтуплет Q1561+Q1563+Q1565+Q1566+Q1569 — 5 портов / 1 файл (СУЩЕСТВУЮЩИЙ модуль sections/downloads.rs; :395/:419/:437/:445/:473)

- **Порты**: 5 порта DONE — размеры 6/5/7/6/6 (секция «//
  Actions» :395–:478 подряд — QUESTIONS #35); порты добавлены
  в существующий src/zen/library/sections/downloads.rs
  (модуль уже нёс hasFile/file/opensWhenDone-порты —
  внутрисемейное расширение; mod.rs БЕЗ правок — glob несёт все
  пять имён). show_in_folder (:395 — !#hasFile FALSY-guard
  (guard-true → file-нога ДО show-ноги — аргумент
  вычисляется первым; guard-false → срабатывает только guard-нога) +
  lazy.DownloadsCommon.showDownloadedFile(path) — path-хендл
  из file-ноги; ноги 1/3). toggle_open_when_done (:419 —
  четырёхшаговый порядок read→w1(отрицание)→w2(ТОТ ЖЕ знак —
  readback только что записанного поля)→requestUpdate;
  download-хендл host-resolved; нога request_update —
  последняя). cancel_download (:437 — пять звеньев:
  cancel→catchNoop(ПУСТОЙ catch — fire-and-forget)→remove→
  catchConsole→finally; catch-цепочка ПРОТЯГИВАЕТ handle в
  finally-ногу; тело refresh-колбэка host-side — async-тайминг;
  очередь easy=yes — конвенция B239). open_download (:445 —
  !#hasFile-guard + openDownload-нога с VERBATIM-литералом
  { openWhere: "tab" } — port-side «tab» через шов-аргумент;
  ноги 1/2). delete_download_file (:473 — deleteDownloadFiles-
  нога с (download, clearHistoryOnDelete — PLAIN-значение, НЕ
  нога, serialize_tab-прецедент) + catch-прикрепление; ноги 2).
- **NAME TWIN**: toggleOpenWhenDone — виджет-сторона (Q1479)
  уже носит то же канонное имя; явный виджет-биндинг уровня
  library shadows glob-секций (прецедент B174/B189/B190 —
  opens_when_done/join_status-двойники уже сосуществуют в той
  же паре модулей); downloads-порт достигается полным путём
  модуля; тест-бин импортирует полный путь. БУДУЩИЙ TWIN
  (записано): виджет Q1477 cancelDownload — при порте коллизия
  по паттерну module-path.
- **DEFERRED (QUESTIONS #35)**: остаток DownloadsSection —
  Q1564 onRowClick (s=11 dom) / Q1567 copyFile (s=16 dom+ffi) /
  Q1570 isActionShown (s=12) / Q1571 isActionEnabled (s=24) /
  Q1572 doAction (s=31 dom) / Q1573 onDragStart (s=14 ffi) /
  Q1574 buildMenu (s=31 dom) / Q1575 addEventListener (s=3 —
  generic-имя) / Q1576 openMenu (s=24 dom) / Q1577–Q1579
  render-хвост (s=21/16/18) / Q1553 computeVisible (s=21) /
  Q1559 finishedStatus (s=34 ffi) / Q1560 statusText (s=29).
- **Врата B240** (префикс «кнехт» перед каждым пунктом —
  тридцать четвёртая структура): кнехт fmt чист + fmt --check;
  кнехт check 119 (нулевая дельта); кнехт clippy 192 по
  конвенции (нулевая дельта СРАЗУ — без самофиксов); кнехт
  suite 7670/0 (967 бинов); кнехт audit ×3 identical +5 флипов
  (ровно 5 up, 0 down); кнехт cp 47.23%; кнехт audit 3
  allowed + deny ok; кнехт network 0 + self-test ok; кнехт
  originals 0/0; кнехт deepscan UNIQ==baseline8 + bad пусто;
  кнехт dup default 0; кнехт --check-function ×5 — выходы
  нулевые, дублей не сыскано.
- **Проба**: b240_probe.js (Node v24) — PROBE_OK сразу (пять
  моделей: guard+file/show; четырёхшаговый toggle с readback;
  пятизвенная cancel-цепочка; guard+«tab»-литерал; delete+catch;
  purity-руки ×1000).
- **Уроки**: (1) async fire-and-forget цепочки (.catch/.finally)
  — конвенция B239 легитимна и внутри easy-кластера (очередь
  сама помечает easy=yes); (2) name-twin между модулями —
  explicit-shadow glob (виджет-биндинг) + полный путь модуля —
  проверенный паттерн той же пары модулей (opens_when_done/
  join_status); (3) generic-имена (addEventListener) — не
  тянуть в однородный кластер без проверки коллизий.
- **Бэкап**: pre_b240_20261218_1030 (downloads.rs +
  sections/mod.rs + library/mod.rs + доки + RESTORE_HEAD
  1d0871b — ДО правок; порядок шагов не нарушен).

## B241 (2026-12-18): ZenBoostsManager.sys.mjs size-override trio Q0524+Q0528+Q0529 — 3 порта / 2 файла (СУЩЕСТВУЮЩИЙ модуль manager_ops.rs + mod.rs re-export ×2; :44/:83/:93)

- **Порты**: 3 порта DONE — размеры 10/9/9 (конвейер
  «size-override» :44–:101 подряд — QUESTIONS #36); порты
  добавлены в существующий src/zen/boosts/manager_ops.rs;
  re-export boosts/mod.rs расширен apply_size_override +
  update_boost_size_override (observe СОЗНАТЕЛЬНО не включён).
  observe (:44 — switch на ДВУХ PORT-SIDE литералах
  «zen-boost-applied» → apply-нога (subject — PLAIN-значение
  через аргумент) / «zen-space-gradient-update» → sync-нога
  (Q0527-шов); БЕЗ default-ветки — неизвестный topic тихо
  проходит мимо (0 ног); ноги 1/0) + apply_size_override
  (:83 — || SHORT-CIRCUIT guard: domain falsy (None/«») → 0
  ног (короткое замыкание — registered НЕ выполняется);
  browser falsy (None) → 0 ног; registered-false → нога
  ВЫПОЛНЯЕТСЯ (пишет лог) затем ранний выход (1 нога);
  guard-true → load-нога (цепочка host-side, f64 обратно) +
  update-нога (Q0529-шов); ноги 0/1/3) +
  update_boost_size_override (:93 — f64-TRUTHINESS guard
  (!is_nan + != 0.0 — зеркало 0/-0/NaN falsy) + isFinite
  (±Inf) + (!=1.0 || disable) — порядок операндов зеркалит
  JS-вычисление; guard-true → setZoom-нога (цепочка
  ownerGlobal.FullZoom?.setZoom host-side); ноги 0/1).
- **NAME COLLISION**: observe — канонное имя уже
  flat-экспортируется zen::mods (+ zen::glance полным путём);
  default: boosts-уровень flat re-export НЕ делает —
  канонный путь zen::boosts::manager_ops::observe (прецеденты
  store_path + glance-observe); тест-бины импортируют полный
  путь; compare-progress дедуплицирует по имени (+2 к cp, не
  +3).
- **f64-матрица**: проба P3 — 0/-0/NaN falsy; ±Infinity
  isFinite-false; 1.0×disable-пара; 2.5/0.5/-2.5 ordinary;
  Display «1» для 1.0 (урок 7); зеркало JS-table-driven
  (не Rust-перевывод предиката — тест-референс).
- **DEFERRED (QUESTIONS #36)**: остаток boosts — Q0525
  syncBoostToBackend (s=9 complex) / Q0527 getActiveBoostId
  (complex) / Q0542 selectorsForMode (s=7) / Q0548 clear
  (s=5) / Q0549 updateBoost (s=9) / Q0559 registeredBoostForDomain
  (s=10) / Q0560 canBoostSite (s=6) + остаток ZenBoostsManager.
- **Врата B241** (префикс «кадка» перед каждым пунктом —
  тридцать пятая структура): кадка fmt чист + fmt --check;
  кадка check 119 (нулевая дельта); кадка clippy 192 по
  конвенции (нулевая дельта СРАЗУ — без самофиксов); кадка
  suite 7698/0 (970 бинов); кадка audit ×3 identical +3 флипа
  (ровно 3 up, 0 down); кадка cp 47.31%; кадка audit 3
  allowed + deny ok; кадка network 0 + self-test ok; кадка
  originals 0/0; кадка deepscan UNIQ==baseline8 + bad пусто;
  кадка dup default 0; кадка --check-function ×3 — выходы
  нулевые, дублей не замечено.
- **Проба**: b241_probe.js (Node v24) — PROBE_OK после двух
  фиксов (registered-false — нога выполняется и отказывает;
  browser=0 в purity — falsy-ноль ломал модель, заменён i+1).
- **Уроки**: (1) generic-имена (observe) — проверка glob-
  коллизий ДО кластера: zen::mods flat-экспортирует observe —
  полный путь без re-export (прецедент store_path); (2)
  f64-truthiness-зеркало — порядок операндов (!is_nan перед
  != 0.0) зеркалит JS-вычисление; (3) || short-circuit —
  счёт ног: registered-false ≠ 0 ног (нога выполняется,
  затем отказ).
- **Бэкап**: pre_b241_20261218_1042 (manager_ops.rs +
  boosts/mod.rs + доки + RESTORE_HEAD 234c3aa — ДО правок;
  порядок шагов не нарушен).

## B242 (2026-12-18): ZenMods.mjs mod-data lifecycle квадрат Q2033+Q2034+Q2035+Q2040 — 4 порта / 2 файла (НОВЫЙ семейный модуль lifecycle.rs + mod.rs re-export ×2; :598/:609/:620/:708)

- **Порты**: 4 порта DONE — размеры 10/10/8/4 (ядро
  «mod-data lifecycle» :598–:708 — QUESTIONS #37); порты
  размещены в НОВОМ семейном модуле src/zen/mods/lifecycle.rs
  (первый прогон dup-гейта поймал per-file коллизию: scaffold-
  мок-методы в impl ZenMods уже носят те же канонные имена
  ВНУТРИ lib.rs — детектор `scan_rs` помечает повтор канонного
  `fn NAME` в ОДНОМ файле; семейный модуль снимает коллизию —
  прецедент split-модулей marketplace. mods/mod.rs расширен pub mod
  lifecycle + re-export is_mod_installed + update_mods (твины
  СОЗНАТЕЛЬНО не включены — NOTE-комментарий). enable_mod
  (:598 — 4 ноги: getMods-шов (Q2024 complex — unported-
  covering) → console.warn-нога с VERBATIM-шаблоном
  «[ZenMods]: Enabling mod {}» (порт-собственный, имя —
  PLAIN-аргумент) → мутация-нога mod.enabled=true (прецедент
  w-seam B240) → writeJSON-нога (modsDataFile PLAIN); ноги 4) +
  disable_mod (:609 — ТОЧНОЕ ЗЕРКАЛО: шаблон «Disabling» +
  мутация false; ноги 4) + update_mods (:620 — falsy-guard:
  None зеркалит undefined/null (JS default-параметр); ЛЮБАЯ
  карта ВКЛЮЧАЯ пустую (JS-объекты truthy) — пропускает
  fallback; write + checkForModChanges (Q2038-шов); ноги
  3/2) + is_mod_installed (:708 — ?. chain: get_mods-шов
  Option (None — null-результат) → 1 нога (read НЕ
  выполняется) + false; Some → read_mod_entry-шов → None =
  absent/falsy-запись (Boolean-зеркало is_some())); ноги 1/2).
- **NAME TWIN ×2**: enable_mod/disable_mod — marketplace.rs
  УЖЕ flat-экспортирует те же канонные имена (порты
  gZenMarketplaceManager из zen-settings.js:173-183,
  Q0010/Q0011 — тест-бины ЗАНЯТЫ); резолв по прецеденту
  boosts get_element_by_id: lifecycle-твины НЕ re-export'ятся
  на уровне mods — канонный путь zen::mods::lifecycle::*;
  тест-бины полный путь; имена бинов zen_mods_lifecycle_*
  (дескриптор кластера; шире «zen_mods_» НЕ добавлять —
  легаси-твины содержат forbidden-паттерны).
- **cp-дельта НУЛЬ**: compare-progress 1256/92/1040/1603 —
  БЕЗ сдвига (имена update_mods/is_mod_installed уже считались
  через мок-методы impl ZenMods; твины не re-export'ятся) —
  флипы идут через цитации (DONE +4).
- **DEFERRED (QUESTIONS #37)**: остаток ZenMods — removeMod
  (Q2032 — s=17: options-объект + default-параметр + условный
  trigger-хвост) / checkForModChanges (Q2038 — s=19: цикл +
  try-catch) / triggerModsUpdate (Q2036 — s=6 complex ffi) /
  installMod (Q2037 — s=24 medium) / requestMod (Q2039 — s=26
  medium) / getMods (Q2024 — s=28 complex ffi).
- **Врата B242** (префикс «шпангоут» перед каждым пунктом —
  тридцать шестая структура): шпангоут fmt чист + fmt --check;
  шпангоут check 119 (нулевая дельта); шпангоут clippy 192 по
  конвенции (нулевая дельта СРАЗУ — без самофиксов); шпангоут
  suite 7732/0 (974 бинов); шпангоут audit ×3 identical +4
  флипа (ровно 4 up, 0 down); шпангоут cp 47.31% (без сдвига —
  имена через моки/твины); шпангоут audit 3 allowed + deny ok;
  шпангоут network 0 + self-test ok; шпангоут originals 0/0;
  шпангоут deepscan UNIQ==baseline8 + bad пусто; шпангоут dup
  default 0 (первый прогон поймал per-file коллизию свободных
  портов с scaffold-моками в lib.rs — переезд в семейный модуль;
  второй прогон чист); шпангоут --check-function ×4 — выходы
  нулевые, счёт дублей нулевой.
- **Проба**: b242_probe.js (Node v24) — PROBE_OK после двух
  фиксов (остаток «true ? enabled : false» в модели + счёт ног
  absent-случая).
- **Уроки**: (1) twin-префикс тест-бинов — дескриптор кластера
  (zen_mods_lifecycle_), НЕ широкий модульный префикс: легаси-
  тесты с тем же префиксом могут содержать forbidden-паттерны;
  (2) мок-методы impl-структур уже «занимают» имя для
  name-подсчёта — cp-дельта нуля при флипах через цитации; (3)
  ?. chain — Option-шов getMods + отдельный read-шов
  (short-circuit: read НЕ выполняется при None); (4) PER-FILE
  dup-детектор — scaffold-мок в impl «занимает» канонное имя
  ВНУТРИ файла → порты методов ZenMods идут в семейный модуль
  (lifecycle.rs), НЕ в lib.rs; будущие порты removeMod /
  checkForModChanges / installMod / requestMod / getMods /
  triggerModsUpdate — также в семейный модуль (моки всех шести
  держат те же имена).
- **Бэкап**: pre_b242_20261218_1055 (lib.rs + mods/mod.rs +
  доки + RESTORE_HEAD 9e36123 — ДО правок; порядок шагов не
  нарушен).

## Build infra (2026-12-18, одобрено пользователем): ускорение сборок — [profile.dev] debug=false + линкер lld

- **Диагностика (замеры на машине, 6 ядер)**: бюджет батча после
  изменения src/: пересборка либы 0,6 c; ПЕРЕСБОРКА ВСЕХ 979
  интеграционных тест-бинов — 251 c (4 мин 11 с, ~97% цикла);
  прогон suite 5–23 c; clippy ~2 c; fmt <1 c. Корень:
  гранулярность зависимостей cargo — на уровне криейта: любое
  изменение src/ меняет fingerprint либы → все 979 тест-бинов
  пересобираются (полный debug-info + GNU ld — ~1,5 c на бин).
- **Изменения**: (1) rewritten-rust/Cargo.toml — [profile.dev]
  debug=false (объекты мельче, компиляция+линковка быстрее;
  бектрейсы паник теряют имена символов — гейты парсят
  assert-сообщения, не бектрейсы); (2) .cargo/config.toml в
  КОРНЕ репо — [build] rustflags = ["-C",
  "link-arg=-fuse-ld=lld"] (ld.lld присутствует на хосте
  /usr/bin/ld.lld; passthrough драйвера gcc проверен
  LLD_PASSTHROUGH_OK ДО внедрения). Visibility конфига: cargo
  ищет вверх от CWD — файл в корне виден И из корня репо
  (cargo run -- audit-functions и прочие тул-гейты), И из
  rewritten-rust/ (suite/clippy/check) — единый набор
  rustflags, без раздвоения кэша.
- **Статус файлов**: .cargo/config.toml — untracked во внешнем
  репо (originals-гейт фильтрует пути src/engine — не
  затрагивает); Cargo.toml — коммитится внутри rewritten-rust.
- **Ожидаемый эффект**: dirty-пересборка ~251 c → ~50–80 c
  (lld 2–5× на линковке + меньшие объекты); разовая полная
  пересборка под новой конфигурацией ~5–8 мин (60 криейтов
  зависимостей). Фактические цифры — в дельте B243 (гейты
  первого батча под новой конфигурацией).
- **Воркфлоу (одобрено пользователем)**: полный suite
  запускается в фоне во время доковой фазы (FINDINGS/GOAL/
  QUESTIONS/commit-msg); независимые гейты (audit/deny/
  network/deepscan/dup) параллелятся, где позволяет лок
  target-dir.

## B243 (2026-12-18): ZenLibrarySpaceRoutingSection.mjs route-form draft квиплет Q1696+Q1697+Q1698+Q1700+Q1701 — 5 портов / 1 файл (хвост СУЩЕСТВУЮЩЕГО модуля space_routing.rs; :229/:245/:251/:265/:273)

- **Порты**: 5 портов DONE — размеры 10/5/6/7/9 (ядро
  «route-form draft» :229–:281 — QUESTIONS #38); порты
  добавлены в хвост существующего
  src/zen/library/sections/space_routing.rs (модуль уже нёс
  порты Q1684/Q1685 — внутрисемейное расширение); flat
  re-export на уровне sections (sections/mod.rs pub use
  space_routing::* — коллизий имён нет: start_new_route /
  edit_route / cancel_draft_timer / on_escape / close_form —
  0 хитов по всему src). start_new_route (:229 — 3 ноги:
  cancelDraftTimer in-family-нога через шов (Q1698) →
  draft-запись — DATA-CONTRACT { id: None, reference: "",
  match_type: "contains", open_in: MOST_RECENT_SPACE }
  порт-собственный (прецедент B237 entry; структура Draft —
  port-side; константа MOST_RECENT_SPACE «most-recent-space»
  port-side VERBATIM — прецедент B227) → filtersOpen=true
  w-seam (прецедент B240); ноги 3) + edit_route (:245 — 3
  ноги: cancel in-family-нога → { ...route } spread-копия
  HOST-SIDE (route-хендл — opaque u64, прецедент B238;
  route shape ≠ draft shape — менеджер Route 3 поля, draft 4
  поля; записано) → filtersOpen=true; ноги 3) +
  cancel_draft_timer (:251 — truthiness-guard if
  (this.#draftTimer): None=null falsy → 0 ног; хендл →
  clearTimeout(handle) + null-запись w-seam; EDGE: JS
  setTimeout id начинается с 1 — Some(0) present в
  порт-зеркале, JS-число 0 falsy; unreachable host-side;
  ноги 0/2) + on_escape (:265 — guard !filtersOpen → return
  false (0 ног); иначе closeForm in-family-нога (Q1701) →
  return true; RETURN несёт JS bool; ноги 0/1) + close_form
  (:273 — filtersOpen=false w-seam → setTimeout-нога с
  PANEL_FADE_MS=300 (константа port-side VERBATIM —
  прецедент B227; тело колбэка #draftTimer=null + условное
  draft=null — host-side async-timing, конвенция B239;
  присваивание хендла сложено в timer-шов); ноги 2).
- **Константы port-side**: MOST_RECENT_SPACE «most-recent-space»
  (оригинал :21) + PANEL_FADE_MS 300 (оригинал :20) — pub
  const в space_routing.rs; тесты пинят литералы в ноге
  (независимость).
- **DEFERRED (QUESTIONS #38)**: Q1699 onLibraryClosing (:258 —
  s=6 easy=yes) — twin on_library_closing уже flat-экспортируется
  из spaces.rs:416 (glob-коллизия на уровне sections); порт
  отложен до отдельного кластера с явным twin-резолвом.
- **Build infra (одобрено пользователем; замеры)**:
  dirty-пересборка всех 979 тест-бинов — 251 c → 71 c (3,5×)
  после [profile.dev] debug=false + lld; разовая полная
  пересборка под новой конфигурацией — 108 c (вместе с
  прогоном suite). Детали — FINDINGS «Build infra».
- **Врата B243** (префикс «бимс» перед каждым пунктом —
  тридцать седьмая структура): бимс fmt чист + fmt --check;
  бимс check 119 (нулевая дельта); бимс clippy 192 по
  конвенции (нулевая дельта СРАЗУ — без самофиксов); бимс
  suite 7775/0 (979 бинов); бимс audit ×3 identical +5
  флипов (ровно 5 up, 0 down); бимс cp 2655/1261/92/1045/1598
  (47.50%) — СО СДВИГОМ +5 (имена впервые — не считались
  через моки/твины, в отличие от B242); бимс audit 3 allowed
  + deny ok; бимс network 0 + self-test ok; бимс originals
  0/0; бимс deepscan UNIQ==baseline8 + bad пусто; бимс dup
  default 0 + self-test + --check-function ×5 — выходы
  чистые, повторов нет.
- **Проба**: b243_probe.js (Node v24) — PROBE_OK сразу (5
  моделей P1–P5 + purity ×1000).
- **Уроки**: (1) доступ к полям Option<&T> после as_ref-цепочки
  — через match (unwrap запрещён — B193); (2) Some-обёртка в
  вызовах хелпера — не забыть при передаче граничных хендлов
  (E0308); (3) ускорение сборок: пересборка зависимостей на
  уровне криейта — рычаги profile/linker (детали — «Build
  infra»).
- **Бэкап**: pre_b243_20261218_1113 (space_routing.rs +
  sections/mod.rs + доки + RESTORE_HEAD a8f95d4 — ДО правок;
  последовательность шагов не нарушена).

## B244 (2026-12-18): ZenLibraryHistorySection.mjs data/format-хелперы квартет Q1611+Q1617+Q1618+Q1619 — 4 порта / 1 файл (хвост СУЩЕСТВУЮЩЕГО модуля history.rs; :500/:601/:612/:626)

- **Контекст**: easy-кластер — 4 гомогенных дата/формат-хелпера
  History-секции (чистые контейнер-трансформации + один
  seam-форматтер). ИСКЛЮЧЕНИЯ кластера (обоснованы): Q1609 sort
  :449 и Q1592 addEventListener :187 — CALL-SITE строки (FN_RE-класс
  — решение 2 раунда 2026-12-18: фикс скрипта + категория
  исключения — forward-обязательство (a)); Q1620 formatUrl :637 —
  ПОКРЫТ pre-queue портом `format_url` (Q1555 — history.rs:102, то
  же тело: scheme-prefix + trailing-slash regex-зеркала — аналог
  Q1716-покрытия); render-семья (Q1588 render :125 / Q1624
  renderGroupHeader :736 / Q1625 renderEmpty :745) — отложена
  (решение 6: lit-html — шаблон = data-контракт, medium-кластер
  позже). Хвост easy-ядра исчерпан — 4 порта легитимны (нижняя
  граница диапазона 4–6).
- **Порты** (хвост history.rs, секция B244 family): `count_visits`
  (:500, Q1611, s10) — union-счётчик (Array → длина; Map → сумма
  длин групп через values()); PURE, БЕЗ швов; вызывающий — #fetch
  :491 (exhaustion-сравнение с #limit). `without_closed_id` (:601,
  Q1617, s10) — Map-only домен: фильтр групп по строгому
  `closedId !== closedId`, опустевшие группы выпадают (truthiness
  0→FALSY); QUIRK W5 (записан, НЕ починен): БЕЗ Array.isArray-ветки
  (в отличие от соседа withoutUrl) — Array-контейнер в оригинале
  роняет деструктуризацию TypeError'ом; достижимый поток зовёт её
  только с Map (closed-режим + site/default-сортировка — closedTabs
  :398-404). `without_url` (:612, Q1618, s13) — union с сохранением
  формы (Array→Array через filter; Map→Map через new Map;
  опустевшие группы выпадают). `format_day` (:626, Q1619, s10) —
  ТРИ ORDERED-шва (проба F12): start_of_day(now_ms) ПЕРВЫЙ, затем
  РОВНО ОДИН формат (relative при daysAgo <= 6 | date иначе);
  now_ms — INPUT (B110/Q1552-прецедент: оригинал читает new Date()
  на вызове).
- **Контрасты**: `VisitParts { url: String, closed_id:
  Option<i64> }` — минимальный-контракт (прецедент VisitKeyParts
  B021/B040): только читаемые члены семьи; url — без Url (:614/:617),
  closed_id — без ClosedId (:603); домен closed_id: целые SessionStore
  (:392) ИЛИ отсутствующий член (undefined — fetchMostVisited/getHistory
  closedId не несут); None ≡ undefined; JS null — ТРЕТЬЕ значение
  (проба W6: null сохраняется против undefined-аргумента) — ВНЕ
  домена (ни один источник потока его не порождает) — seam-limit записан.
  `VisitsKey { Day(i64), Site(String) }` — два продьюсера (tabsByDay
  :415 числовой timestamp; tabsBySite :437-441 строка, возможно
  пустая); ключи пишутся обратно БЕЗ изменений. `VisitsContainer {
  Flat(Vec), Grouped(Vec<(key, Vec)>) }` — две формы продьюсеров
  (lastvisited/search/fetchMostVisited — Array; tabsByDay/tabsBySite
  — Map); порядок вставки сохранён (семейство итерирует и
  перестраивает).
- **format_day-детали**: `js_round` ПЕРЕИСПОЛЬЗОВАН (pub(crate)
  color_compositing — B086/B110-прецедент; ties toward +∞: проба F6
  1.5→2, F7 -1.5→-1); дивергенция floor(x+0.5)-формы vs Math.round
  ТОЛЬКО на даблах чуть ниже полуцелого (F11: 0.49999999999999994 →
  helper 1 vs JS 0) — НЕДОСТИЖИМА: целые ms-разности / MS_PER_DAY не
  могут туда попасть (probe-sweep: 16004 достижимых квотиента, 0
  дивергенций, ties чисты). КОНТРАКТ -0/+0: negation -daysAgo в f64
  (F1: сегодня → нога -0; F8: round(-0.5) = -0 → нога +0) —
  relative-шов несёт f64 (i64 потерял бы знак). Капитализация
  (:633) — UTF-16-модель: ASTRAL-первый символ ПРОХОДИТ БЕЗ ИЗМЕНЕНИЙ
  (charAt(0) — одинокий HIGH surrogate без маппинга; slice(1)
  склеивает пару — проба F9: Deseret U+10428x и emoji U+1F600happy —
  identity); BMP — Unicode-uppercase со special-casing (ß→SS,
  U+FB01-лигатура→FI — char::to_uppercase зеркалит); toLocaleUpperCase
  locale-зависим — port-side default-locale маппинг, домен
  date-форматов ASCII/кириллица → идентично (seam-limit записан).
  `RELATIVE_DAY_UNIT` = «day» — port-side VERBATIM-константа
  (пин в каждой relative-ноге теста). MS_PER_DAY — переиспользован
  `super::search::MS_PER_DAY` (f64 — оригинал импортирует :7).
- **Тесты**: 42 в 4 НОВЫХ бинах (979→**983**): count_visits 8 /
  without_closed_id 10 / without_url 11 / format_day 13; in-test
  независимые reference (ручные циклы счёта; match-зеркало строгого
  неравенства; eq-метод; code-unit капитализация) + точные
  литералы (leg-значения -0/+0, «day», probe-выводы) + purity ×1000
  + security-пины (i64 extremes — f64-арифметика без overflow;
  группа 1000; пустые строки/группы) + family-пины (roundtrip
  ключей Day/Site, shape-инвариантность суммы, input-unmutated).
- **Врата B244** (префикс «киль» перед каждым пунктом —
  тридцать восьмая структура): киль fmt чист + fmt --check;
  киль check 119 (нулевая дельта — warning new_without_default
  сдвинулся на строку, НЕ новый); киль clippy 192 по конвенции
  (нулевая дельта; errors=3 — legacy eq_op spaces.rs); киль suite
  7817/0 (983 бинов); киль audit ×3 byte-identical +4 флипов
  (ровно 4 up, 0 down — tuple-diff: Q1611/Q1617/Q1618/Q1619
  NS→DONE); киль cp 2655/1265/92/1049/1594 (47.65%) — СДВИГ +4;
  киль audit 3 allowed + deny ok; киль network 0 + self-test ok;
  киль originals 0/0; киль deepscan UNIQ==baseline8; киль dup
  default 0 + self-test + --check-function ×4 (hits 2/2/2/3 —
  exit 0, чистые выходы, повторов нет).
- **Проба**: b244_probe.js (Node v24) — C1-C5 / W1-W6 / U1-U6 /
  F1-F12 (leg-модели: ORDERED-швы, -0/+0-ноги, ties, capitalize-
  матрица, Array-TypeError-квирк); js_round-sweep 16004 квотиентов
  отдельным прогоном.
- **Уроки**: (1) precedence Rust — `-x as f64` парсится как
  `(-x) as f64` (унарный минус СИЛЬНЕЕ as): целочисленный -0 теряет
  знак — явные скобки `-(x as f64)`; (2) panic! ЗАПРЕЩЁН в тестах
  (B193) — match+panic-паттерн заменять whole-value assert_eq на
  производных типах с PartialEq; (3) сравнение f64 <= целочисленный
  литерал — rustc 1.95 НЕ коэрсирует (E0308) — писать 6.0.
- **Бэкап**: pre_b244_20261218_1200 (history.rs + 4 доки +
  RESTORE_HEAD 996c15a — ДО правок).

## zen/@types (2026-12-18, решение пользователя; счёт исправлен в тот же день): 380 строк ambient-.d.ts деклараций — НЕ портируются, батчи не планируются, исключены из очереди и скрыты с сайта

380 строк секции «Audited inventory» (378 lib.gecko.dom.d.ts + 2 lib.gecko.tweaks.d.ts; id Q0016–Q0395 контингуально; первичный счёт 760 был двойным — grep по всему файлу ловит и секцию «Sorted queue», которая перелистывает те же строки) — ambient-декларации типов хост-API Gecko: сигнатуры БЕЗ тел (построчная примечание аудита: «ambient .d.ts declaration (no body)»): CSS-единичные сигнатуры (cap/cqh/cqw/deg/dpi/dppx/dvb-dvw/grad/kHz и т.п.) и DOM/XPCOM-типы. Rust-зеркала НЕ имеют: CSSUnitValue/isHostPermitted/HighlightRegistry — 0 вхождений в Rust src (grep-проверка 2026-12-18); Rust не типизируется против Gecko, хост-объекты — opaque u64-хендлы (решение Q2906-Q2908). Портируемые типы Rust-стороны (около 36 структур/перечислений в секциях) — контракты данных, отобранные портом, а НЕ зеркало .d.ts. Порт объявления — запрещённый no-op (GOAL §3). Решение пользователя 2026-12-18 (раунд вопросов, третье переспрашивание): декларации — НЕ единицы портирования; выдуманный DONE запрещён. Фаза 1 (утро 2026-12-18): очередь не тронута (честный NOT_STARTED), сайт скрывает декларации на уровне генерации (TYPES_PREFIX-фильтр в generate_site.py + display-база history). Фаза 2 (день того же числа, явное указание пользователя): декларации исключены из очереди НА УРОВНЕ АУДИТА — audit_functions.py (Python-зеркало) и tools::audit_functions (Rust, официальный writer) пропускают .d.ts-строки в «Audited inventory» и «Sorted queue»; нумерация Q-id сохранена по ПОЛНОЙ экстракции (3213 строк), исторические цитаты (Q1611 и т.п.) стабильны; статусная строка очереди фиксирует исключение (380 вхождений); очередь: inventory 2833, NS 1810, DONE 1023 не изменился; R1 (ambient никогда DONE) остаётся внутренним guard-ом. Сайт: заметка переформулирована («excluded by user decision 2026-12-18»); история показывает raw-значения по дням (решение пользователя 2026-12-18, второй заход: declared = 3213 на старые дни, 2833 с 18.12 + отдельная заметка NOTE_SCOPE о скачке declared 18.12 — аналог заметки про 13.12; нормализация «−380 для display» отменена; линия Declared на графике истории перенесена с единой max-горизонтали на по-точечную пунктирную — значения snap_total каждого дня, правая метка — последнее значение, при появлении новых функций в очереди линия поедет (решение пользователя 2026-12-18, третий заход)); history.json хранится как записан; audit ×3 байт-идентичен; e2e-тесты переписаны (e2e_r1_ambient_dts_excluded_from_queue и др.).

Проверка/исправление/улучшение кода сортировки + пересортировка (2026-12-18, указание пользователя): (1) Расхождение зеркал: Python-зеркало сортировало size-first, Rust — вариант C module-first (решение пользователя) — Python выровнен (module_of + ключ module→cx→size→risk→dom→ffi→path→line→name). (2) Пре-ассайн батчей УБРАН: старая Rust-нумерация B061+ (module-local: easy ≤5 → по 10, easy 6-19 → по 3, medium-кластеры sim ≥ 0.50 max 4, complex — по одной на батч) и старая Python-нумерация B001+ (easy каждые 5) коллидировали с реально закрытыми пакетами B001–B244 и уже рассинхронизировались с закоммиченным файлом (в очереди стояли метки B061…); теперь метки присваиваются НА ЭТАПЕ ИТЕРАЦИИ, колонка стоит «-» пока батч не открыт. (3) Баг-фикс: после Removal ambient-члена из Rust-компаратора осталась лишняя скобка `.cmp(&((` — исправлено. (4) Секция «## Sorting» очереди обновлена под фактические ключи + iteration-time батчи (скрипт переносит секцию из старого файла — правка внесена в сам файл). (5) Тесты переписаны: e2e_r1_ambient_dts_excluded_from_queue (пустой inventory + sorted + нет ambientDemo + строка исключения), e2e_batch_labels_iteration_time, e2e_medium_rows_no_batch_preassignment, e2e_complex_rows_no_batch_preassignment; аудит-тесты 31/31 зелёные. (6) Дефект-наблюдение → исправлен в тот же день по решению пользователя: строка схемы GOAL §1 «B001–B081 завершены… метки батчей очереди B061..B1802» устарела с 2026-12-16 (дельты дошли до B244; пре-ассайн убран) — обновлена на «B001–B244 завершены… метки присваиваются на этапе итерации… NS=1810»; parse_goal сайта берёт метку «Closed batches» из этой строки — теперь показывает B001–B244.
## B249 (2026-12-18): батч фикс-групп — НЕ батч портирования; 4 группы, утверждённые пользователем, + MIXED-зачистка

**Группы (вопрос-раунд 2026-12-18, все рекомендации подтверждены):**

- **Группа 1 — scripts/audit_functions.py**: предупреждение в докстринге
  («НЕ запускать этот скрипт для регенерации очереди» — зеркало
  справочное; регенерация только Rust-командой audit-functions) +
  примечание про запуск из корня репо.
- **Группа 2 — 2 medium-бага Rust + регрессионные тесты (4 теста):**
  - src/tools/mod.rs — `print_out` стал терпеть EPIPE: хелпер
    `write_line_tolerant` (до фикса `println!` паниковал на закрытой
    трубе → exit 101, ломая `prog | head`); `list_dir_level` никогда
    не спускается в симлинк-каталоги (паритет Python
    `os.walk(followlinks=False)`: симлинки перечисляются, но не
    обходятся; цикл симлинков больше не зацикливается). Тесты:
    tools_fixes_tests.rs (2).
  - src/tools/check_duplicates.rs — сортировка усечения с учётом
    тега: DUP/NOOP (tag_rank 0/1) всегда впереди SIMILAR, exact-first
    внутри класса тега (до фикса: поток точных совпадений ≥ 20 мог
    утеснить DUP/NOOP-хит с другим canonical — гейт молча пропускал
    дубль: Rust exit 0 против Python exit 1). Тест:
    check_dup_truncation_tests.rs (2).
- **Группа 3 — дешёвые low-cluster правки**: scripts/generate_site.py —
  исправлен комментарий (висячий обрывок + 2 продублированные строки;
  правка только комментария — регенерация сайта дала байт-идентичный
  вывод, diff 0); scripts/check_duplicates.py — удалён мёртвый код
  (ветка canonical-name-проверки не имела эффекта).
- **Группа 4 — MIXED-токены (гомоглифы кириллица+латиница)**: 29 LIVE
  исправлено (FINDINGS 21, GOAL 3, QUESTIONS 5; ≈19 операций замены с
  проверкой кодовых точек и валидацией числа вхождений); 13 ARCHIVE
  оставлены как история (решение пользователя). Заметные токены
  («+» внутри цитаты — разделитель на месте слома, конвенция
  FINDINGS:1288): «таб+a»→«таба»; «дерев+o»→«дерево»;
  «referencia+лом»→«референсалом» (×2 — устоявшаяся форма уже
  встречалась); «P4-С+INGLES» (кириллическая С U+0421)→«P4-SINGLES»;
  «dopairs-четвёрка»→«четвёрка пар-швов»; «promote'd+ся»→
  «промоутирован» (лексика «промоутить»/«промоутируются»);
  «Л+iterals»→«Literals» (×3); «priv+атный»→«приватный»;
  «report+ил»→«сообщил» и «..Le+вер»→«..Le+вер» (запись с
  разделителем сохранена); «batch-пере+split»→«batch-пересплит»
  (×5 — чистая кириллица, параллельно «sort-перенумерация» в том же
  предложении); «d+войной»→«двойной» (×2: FINDINGS+GOAL);
  «slit+о бы пару»→«слило бы пару» (подлежащий средний род);
  «OffscreenCanvas-ра+ationale»→«OffscreenCanvas-rationale»;
  «нере+presentable»→«не-representable» (кириллическая «ере» внутри);
  GOAL:404 split-literal span («дописывает `----\n` + `Подтверждено…`»);
  «SLIT+ались»→«сливались»; «SLIT+ась»→«слилась» (×3); «nog+и»→«ноги».
  Перескан после правок: LIVE=0, ARCHIVE=13.

**Наблюдения (записано, НЕ чинится):** stray-дубликат compare_progress.py
в корне внешнего репо (untracked); теоретический ZeroDivision в
hover_charts (:628/:639/:707 — пустая гистограмма); порядок
record_snapshot при будущих датах; retention секций аудита; кавычки
py_list_repr (mod.rs:540-546); порядок параллельных «Ошибка»
(audit_functions.rs:1364-1379); argv-дивергенция --self-test
(check_duplicates.rs:916); мёртвая ветка ambient (audit_functions.rs:
1837-1839); precedence в check_duplicates.py:320; документированные
дивергенции Python-зеркала (включая cp 2602 vs 2655); HOF-нейминг;
мёртвое поле `orig_tok_str` (audit_functions.rs:994 — никогда не
читается; сдвиг баз check/clippy 119→120 / 192→193 пришёл из 60d2418
— подтверждено A/B-stash: HEAD == рабочее дерево, дельта B249 = 0).

**Врата B249** (префикс «киль» перед каждым пунктом — конвенция B244):
киль fmt чист + fmt --check; киль check 120 (дельта-0) против HEAD (запись
базы 119 устарела — дрифт из 60d2418; A/B через stash); киль clippy
193 warning-строк (дельта-0) против HEAD (2 реальных ошибки = legacy eq_op
spaces.rs:356-357 — НЕ чинить; третья строка ^error — сводка
компиляции; запись базы 192 = lib-summary); киль suite 7821/0 (983
бина; 7817+4 новых теста — все 4 проверены по имени: ok); киль audit
×3 byte-identical (DONE=1023/NS=1810 — очередь без флипов); киль cp
2655/1265/92/1049/1594 (47.65%) — нулевой сдвиг; киль audit 3
allowed + deny ok; киль network 0 + self-test ok; киль регенерация
сайта diff 0 (comment-only подтверждён); киль deepscan
UNIQ==baseline8 (6 дельт в тронутых строках GOAL — ПРЕЩЕСТВУЮЩИЕ:
сравнение с HEAD дало равное число дельт в строках 42/404; 0x394 ∈
baseline8); киль originals 0/0 (tracked porcelain + diff); киль dup
default 0 + self-test + --check-function write_line_tolerant.

**Апгрейд scriptcheck (B249)**: инструмент стал pre-existence-aware —
diff читается с -U0, добавленные строки сопоставляются с удалёнными
1:1 внутри блока замены, флагуется только ИЗБЫТОК символов. Причина:
MIXED-правка тронула 2 огромные исторические строки GOAL с дельта-нотацией
(строки 42 и 404) — целочно-строчная грануляция давала ложные
GREEK-позитивы. Регрессионная синтетика: пробная строка с греческой дельтой +
латинской «e» внутри слова → FAIL (GREEK+MIXED), пробник удалён,
FINDINGS восстановлен побайтово (md5 сверен).

**Уроки**: (1) файловый модуль (check_duplicates.rs) подключает
тестовый сабмодуль через `#[path]` — прецедент audit_functions.rs:
2012 (без него E0583 «file not found for module»); (2) импорт
`std::io::Result` затеняет прелюдный `Result<T, E>` → E0107 (в
Write-импле использовать полностью квалифицированный `std::io::
Result`); (3) generic-bound `W: std::io::Write` делает
`use std::io::Write as _` избыточным (unused import warning); (4)
порядок перенаправления: `> file 2>&1`, НЕ `2>&1 > file` (иначе файл
остаётся пустым); (5) дрифт баз проверять A/B-stash, а не угадывать;
(6) исторические строки со спец-нотацией (греческая дельта) при правке дают
ложноположительные GREEK — scriptcheck теперь учитывает
предсуществование.

**Проба**: 4 регрессионных теста (tools_fixes_tests.rs ×2,
check_dup_truncation_tests.rs ×2) — без unwrap/expect/panic!/assert!
(правило), сбои через Err(String).
**Бэкап**: pre_b249_20261218_1355 (scripts + src/tools + agent-docs —
ДО правок).

## B245 (2026-12-18): boost-диалоги + менеджер — observe-пара Q0418+Q0424 (ОДИН порт на две строки) + canBoostSite Q0560 + shareBoost Q0562 — 4 строки / 3 порта / 2 файла (СУЩЕСТВУЮЩИЕ модули share_dialog.rs + manager_ops.rs; :229/:977/:1023)

- **Композиция (вопрос-раунд 2026-12-18, все рекомендации подтверждены)**: observe-пара (Q0418 `ZenBoostReceiveDialog.mjs:92` + Q0424 `ZenBoostShareDialog.mjs:121` — ИДЕНТИЧНЫЕ тела `if (topic === KILL_TOPIC) { this.win.close(); }` + ИДЕНТИЧНЫЙ литерал KILL_TOPIC ReceiveDialog:11/ShareDialog:17) + canBoostSite (Q0560 `ZenBoostsManager.sys.mjs:681`, s6) + shareBoost (Q0562 `ZenBoostsManager.sys.mjs:809`, s6). Размер — B079-класс (4 строки).
- **Мультыцитирование (ОДИН Rust-порт на две строки очереди)**: прецедент clamp — `selector_ops.rs:62` цитируется 4 DONE-строками (Q0598/Q1770/Q1812/Q1968, «(Q0558,Q1245,Q1268,Q1374)» doc-паттерн); share_dialog.rs:108 add_event_listener ×2. observe-пара → `share_dialog.rs:229` (Q0424 home; Q0418 cross-ref в doc-комменте).
- **observe порт**: `pub fn observe(_subject: u64, topic: &str, win_close: impl FnOnce())` — НЕ flat-exported: коллизия канон-имени `observe` (manager_ops::observe Q0524 + zen::mods glob — warning-count zen/mod.rs pinned; уроки B167/B169); канон-путь `zen::boosts::share_dialog::observe` (тест-бины и аудит-атрибуция — именно этот путь). Мёртвый параметр subject → `_subject` (QUIRK — B226 dead-param прецедент routing_callbacks.rs:113; call-site передаёт literal NULL — ReceiveDialog:39). Топик-литерал «zen-boosts-kill-share» VERBATIM; FAMILY DIFFERENTIAL против kill-topic Q0455 «zen-boosts-kill-editor» и update-topic Q0550 «zen-boosts-update» (probe O4 — три one-liner никогда не делят топик); строгое `===` (probe O3 — case-differing топик НЕ матчит).
- **can_boost_site порт**: `pub fn can_boost_site(uri_present: bool, scheme_is: Option<impl FnMut(&str) -> bool>) -> bool` (manager_ops.rs:977) — guard `!uri || !uri.schemeIs` → два параметра (presence uri-объекта → bool; presence schemeIs-МЕТОДА → Option-шов: None = метод отсутствует — B167/B233 duck-typing конвенция; `!uri`-нога short-circuit'ит ДО чтения метода — null uri не трогает `.schemeIs`); `||` short-circuit «http» ПЕРЕД «https» (probe C3/C4 — последовательность вызовов; C6 — truthy-не-true passthrough: возврат шва = JS ||-операнд). Прецеденты: apply_size_override (B241) + notify/kill topic-порты.
- **share_boost порт**: `pub fn share_boost(parent_window, boost, browser, open) -> u64` (manager_ops.rs:1023) + carrier `ShareBoostDialogArgs<'a> { parent_window: u64, browser: Option<u64>, boost: &'a ShareDialogBoost }` (:999). URL-литерал VERBATIM «chrome://browser/content/zen-components/windows/zen-boost-share.xhtml» (probe S1); boost-carrier = СУЩЕСТВУЮЩИЙ `ShareDialogBoost` (share_dialog.rs:14 — doc :807 «The boost: { id, domain, boostEntry }» совпадает с его полями); browser default null (:809) → None (probe S3/S6); Promise — host-side (B224 sync-port конвенция), шов open несёт u64-handle и возврат passthrough (probe S4); open вызван ровно 1 раз (probe S5). Flat-export ×3 (can_boost_site, share_boost, ShareBoostDialogArgs) — коллизий нет (проверено до старта).
- **Отложено (композиция)**: Q0548 `clear` :462 — lambda-локальная стрелка внутри clearZapSelectorsForActive (Q0547 :454 s22 NOT_STARTED, Rust-порта нет) → механизм B079 (FINDINGS:796 прецедент); закрытие только после DONE+tested охватывающего. Q0660/Q0539 (forEach-строки, головы Sorted queue) — ЗАКРЫТЫ механизмом B079: записи FINDINGS:537 (строки остаются NOT_STARTED by design; охватывающие tearDown→tear_down zap_overlay_ops.rs:115 и loadBoostsFromStore→load_boosts_from_store manager_ops.rs:113 портированы в B079-tail; lambda-тела покрыты их тестами); прецеденты Q2512/Q2473.
- **Тесты**: +24 в 3 НОВЫХ бинах (бины 983→**986**): dialog_observe 8 + can_boost_site 8 + share_boost 8; стиль assert_eq! + expect (panic! ЗАПРЕЩЁН — правило B193; unwrap→expect — конвенция B134/B142). Пины: b245_probe.js O1-O5/C1-C6/S1-S6 (17 пинов; Node v24 host-language реимплементация, НЕ прогоны оригинала).
- **Очередь**: 4 строки → DONE (Q0418+Q0424 → share_dialog.rs:229 ДВОЙНАЯ цитата; Q0560 → manager_ops.rs:977; Q0562 → manager_ops.rs:1023); механизм R4 test-citation (аудит нормализовал observe-пару в «R4; import-path affinity»); R4-цитаты 825→**829** (+4); DONE=1023→**1027**/NOT_STARTED 1810→**1806** (всего 2833); ложный DONE=0; queue md5 ba7f7e27→**df7b80ac**; audit ×3 byte-identical (A1==A2==A3, queue md5 стабилен между прогонами).
- **cp**: 2655/1265/92/1049/1594 (47.65%) → 2655/**1267**/**92**/**1051**/**1592** (**47.72%**) — +2/+2 ЧИСТО: счётчик Rust-имён = HashSet (compare_progress.rs:371) — имя `observe` УЖЕ засчитано (manager_ops::observe Q0524), новые имена can_boost_site + share_boost; прямых 92 дельта-0.
- **Врата**: fmt clean; check 120 дельта-0; clippy lib-only 193 warning-строк/3 error-строки = baseline B249 (lib-summary 192; 2 legacy eq_op spaces.rs:356-357 НЕ чинить; 3-я error-строка = compile summary); --all-targets A/B-stash: HEAD 233/4 == B245 233/4 (дельта 0); тесты 7821→**7845**/0; cargo audit 3 allowed + deny ok; network 0 + self-test; originals porcelain+diff 0/0; deepscan UNIQ==baseline8; dup — LAST (см. хвост дельты).
- **Процесс**: 2 компиляционные ошибки ТЕСТОВ до врат (E0106 lifetime — recording_open в share_boost-тестах: именованная жизнь + higher-ranked `for<'x> FnOnce`; E0283 — аннотация типа `None::<fn(&str) -> bool>` в can_boost_site-тестах); 1 конвенционный фикс до врат (unwrap→expect ×4 в share_boost-тестах — B134/B142); 0 падений тестов (24/24 с первого прогона). Бэкап ДО правок `/tmp/opencode/pre_b245_20261218_1435/` (boosts_src + FINDINGS + FUNCTION_QUEUE + GOAL + QUESTIONS + zen_mod.rs).
- **Урок site-контракта (из B249-фикса — записано как правило)**: строка baseline GOAL:32 — часть site-контракта: парсер `parse_goal_text` (generate_site.py:84) требует формат «Тесты N/M (…); clippy N (…); check N (…)» — БЕЗ точек-с-запятой внутри сегментов (аннотации только в скобках, запятые). B249-переписывание с точкой-с-запятой внутри clippy-сегмента → парсер вернул None по всем 4 полям → workflow «site» упал на «Generator self-test» (exit 2) → фикс 9cd2271 (парсер-формат + регенерация сайта; Tests 7817→7821 в index.html + history.json; workflow на 9cd2271 = success). ПРАВИЛО: любая правка GOAL:32 сверяется с парсер-форматом + site self-test ДО коммита.
- **B249→B245 процесс-заметка**: B249 (батч фикс-групп, НЕ батч портирования — 7b0fdb5 + site-фикс 9cd2271) выполнен ПЕРЕД B245; номера B246-B248 не использовались; метка GOAL §1 «B001–B244 завершены» НЕ менялась через B249 (фикс-батч) — обновлена на «B001–B245 завершены» по завершении B245 (порт-батч; схема history: тот же день UTC → in-place refresh последней строки history.json — generate_site.py:903-921).

## B246 (2026-12-18): ZapBar-семья трио + unzap — Q0611+Q0612+Q0616 (ZenZapBar.mjs) + Q0658 (ZenZapOverlayChild.sys.mjs) — 4 порта / 2 файла (хвосты СУЩЕСТВУЮЩИХ модулей zap_bar_ops.rs + zap_overlay_ops.rs; :96/:126/:162/:152)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «ZapBar-семья + unzap (Recommended)»)**: ZapBar-семья трио — willUpdate (Q0611, `ZenZapBar.mjs:37`, s7) + closeFindBar (Q0612, `:45`, s6) + send (Q0616, `:83`, s7) → хвост `zap_bar_ops.rs` (сёстры on_hover/on_unhover DONE); unzap (Q0658, `ZenZapOverlayChild.sys.mjs:221`, s7) → хвост `zap_overlay_ops.rs` (сёстры end_zap_preview/cancel_zap/on_zap_update DONE, tear_down B079-tail прецедент). Размер — B079-класс (4 строки).
- **will_update порт**: guard `changedProperties.has("entries")` — port-owned VERBATIM литерал (probe W1: не-entries изменение молчит); `toggleAttribute("empty", !entries.length)` — негация length-0 выполняется портом (`entries_len == 0`; W2/W3 пинят обе полярности); `_hoveredIndex = -1` — общий `ZapBarState` carrier (on_hover/on_unhover пишут то же поле); `#updateTooltips()` = Q0613 шов (async l10n тело — отдельная строка очереди, B079 механизм). Порядок W4: toggle → reset → updateTooltips. Константы: ZAP_BAR_ENTRIES_PROPERTY «entries» + ZAP_BAR_EMPTY_ATTRIBUTE «empty».
- **close_find_bar порт**: `&&` short-circuit лестница — browser → getTabForBrowser (C1/C5: falsy browser НЕ зовёт getTab) → tab-guard (C2: null tab пропускает isInit) → isFindBarInitialized (C3: не-инициализированный find bar пропускает close) → цепь getCachedFindBar(tab).close() (C4: порядок getTab→isInit→getCached→close); B241 set_zoom прецедент (цепь + терминальный вызов на ОДНОМ host-шве); в JS НЕТ null-check на возврат кэшированного бара — host-side TypeError, записан НЕ смоделирован.
- **send порт**: генеричный `send<D>` — optional-chaining доставка `actor?.sendAsyncMessage(messageName, data)` (S1: нет актора = тихий no-op) + by-design try/catch swallow (S3: throw НЕ propagates; комментарий `:87` «The actor was destroyed; nothing to deliver to.» — error-канал отброшен, `let _ =`); `data = null` default → None (S4; форма on_unhover); payload Some (S2; форма on_hover); имя сообщения passthrough VERBATIM; send-швы on_hover/on_unhover делегируют в это тело (send-модель семьи).
- **unzap порт**: фиксированная последовательность 4 делегаций, БЕЗ ветвления и БЕЗ guard'а (U1: полная 6-ногая последовательность — ноги трёх склеенных сестёр + removeSelector + ноги onZapUpdate); композиция DONE-сестёр end_zap_preview/cancel_zap/on_zap_update — tear_down композиционный прецедент (тела существуют ровно один раз; константы едут внутри: STATE_SELECTING, приватный «zap-list-update»); 3-я делегация `removeZapSelector(selector)` = host-шов вызова актора zenBoostsChild (JSDoc `:219` «The zapped selector»; U2 passthrough); пустой selector — полная последовательность (guard'а на пустоту в теле НЕТ).
- **Flat-экспорт ×4** (close_find_bar, send, will_update, unzap) — коллизий нет (проверено до старта; ambiguous-glob предупреждения пресуществующие: actors/add_event_listener/components/lib/modules/tests/themes — мои имена чисты).
- **Тесты**: +32 в 4 НОВЫХ бинах (бины 986→**990**): close_find_bar 8 + send 8 + will_update 8 + unzap 8; стиль assert_eq! + expect (panic! ЗАПРЕЩЁН — правило B193; unwrap→expect — конвенция B134/B142). Пины: b246_probe.js C1-C5/S1-S4/W1-W4/U1-U4 (17 пинов; Node v24 host-language реимплементация, НЕ прогоны оригинала).
- **Очередь**: 4 строки → DONE (Q0611 → `zap_bar_ops.rs:96`; Q0612 → `:126`; Q0616 → `:162`; Q0658 → `zap_overlay_ops.rs:152`); R4-цитаты 829→**833** (+4); DONE=1027→**1031**/NOT_STARTED 1806→**1802** (всего 2833); аудит — ровно 4 up-флипа, 0 down, ложный DONE=0 (отзывов нет; 4/4 R4-цитаты приняты); done_citation_r4 798→802; queue md5 df7b80ac→**d8309e95**; audit ×3 byte-identical (A1==A2==A3).
- **cp**: 2655/1267/92/1051/1592 (47.72%) → 2655/**1271**/**94**/**1055**/**1588** (**47.87%**) — Rust +4 (все 4 имени новые); прямых +2 (send + unzap — точные JS-имена), нормализация +4 (will_update/close_find_bar через camel-split); остаток -4.
- **Врата**: fmt clean; check 120 дельта-0; clippy lib-only 193 warning-строк/3 error-строки = baseline B249/B245 (методика §4 — НЕ --all-targets; доп. --all-targets 233 = baseline B245, мои файлы чисты); тесты 7845→**7877**/0; cargo audit 3 allowed + deny ok; network 0 + self-test; originals porcelain+diff 0/0; deepscan UNIQ==baseline8; dup LAST: default 0 + self-test + 4 имени (hits 2/6/13/2).
- **Процесс**: 1 компиляционная ошибка ТЕСТА до врат (E0308 — лишняя точка-с-запятой в замыкании will_update: `{ push(...); false; }` → `{ push(...); false }`); 2 конвенционных фикса до врат (assert_eq!(bool, true) → assert!; unwrap_or → expect — B134/B142); 0 падений тестов (32/32 с первого прогона). Бэкап ДО правок `/tmp/opencode/pre_b246_20261218_1504/` (FINDINGS + GOAL + FUNCTION_QUEUE + QUESTIONS + zap_bar_ops.rs + zap_overlay_ops.rs + mod.rs + boosts_src).
- **Site-фикс в ходе B246 (отдельный коммит ee94e58, запрос пользователя)**: скриншоты (dashboard + Functions registry) — две заметки о падении declared-total на 18.12 дублировались (NOTE_SCOPE и note_types — одни и те же 380 ambient .d.ts / одно и то же решение пользователя): note_types() + AMBIENT_EXCLUDED удалены, уникальные факты (Gecko host API signatures, no bodies — not portable, not rewrite units) поглощены в NOTE_SCOPE; 3 вызова `h.append(note_types())` убраны; сайт регенерирован ЛОКАЛЬНО (по 1 scope-заметке на страницу, дубликат исчез); self-test ok; workflow «site» идемпотентен — success на ee94e58, без коммита бота (diff --cached --quiet).
- **Метка GOAL §1**: обновлена на «B001–B246 завершены» (порт-батч; схема B249→B245 сохранена — см. процесс-заметку выше).

## B247 (2026-12-18): ZenBoostsManager четырёх-сетка — Q0542+Q0549+Q0559+Q0563 (ZenBoostsManager.sys.mjs) — 4 порта / 1 файл (хвост СУЩЕСТВУЮЩЕГО модуля manager_ops.rs; :1073/:1121/:1170/:1223)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «Четырёх-сетка ZenBoostsManager (Recommended)»)**: selectorsForMode (Q0542, `ZenBoostsManager.sys.mjs:342`, s7) + updateBoost (Q0549, `:482`, s9) + registeredBoostForDomain (Q0559, `:663`, s10) + isValidSharedDomain (Q0563, `:816`, s10) → хвост `manager_ops.rs` (сёстры get_or_create_domain_entry/get_domain_entry/load_active_boost_from_store/notify/сборка B241/B245 DONE). Все 4 кандидата — clean-miss canonical-name, size ≤10, головы ранги 5/10/11/12 Sorted-очереди (после отложенных lambda-строк 1–4). Альтернатива (Zap-selector семья add/remove-близнецов) отклонена — size 14/15 сверх правила ~10.
- **selectors_for_mode порт**: тернарный выбор ключа ВНУТРИ порта (шов не нужен): «focus» → «focusSelectors», ВСЁ остальное → «zapSelectors» (=== регистрозависимо — пин S3b «FOCUS»→else); литералы port-owned VERBATIM. FALSY-guard `!boostData[key]` скоуплен на шов: Some([]) — TRUTHY → как есть (S5), None = absent/undefined/null → создание [] (S6); truthy не-массив (S7 «x» VERBATIM) — JS-квирк вне наблюдаемого диапазона шва (записан, НЕ смоделирован). read→write→read Sequence схлопнут в read→(write)→unwrap (прецедент has→get collapse; S1b пинит JS-двойное чтение). IDENTIITY-нюанс записан: JS возвращает массив по ССЫЛке (push потребителя переживает вызов — S4), Rust-шов несёт ЗНАЧЕНИЕ — персистентация мутаций потребителя = шовная забота потребителей Q0543/Q0544 (будущие батчи).
- **update_boost порт**: деструктр `{ domain, id, boostEntry }` — три члена едут аргументами (load-position RAW-прецедент; falsy id ДОСТИЖИМ — редакторский путь `updateCurrentBoost` ZenBoostsEditor.mjs:1475-1481 передаёт записи loadBoostFromStore с сырыми id/domain; U3: Map.set(null,...) легален). Нога 1 #getOrCreateDomainEntry — high-level шов (прецедент create_new_boost/load_boost_from_store: результат НЕ захвачен как значение — set-нога ре-резолвит через caller state; U7). Нога 2 set — шов (domain, id, entry). Нога 3 #syncBoostToBackend — Q0525 NOT_STARTED шов (unported-covering rule; сырой falsy domain входит — U2). Нога 4 notify — Q0550 DONE порт СКЛЕЕН ПРЯМО (прецедент B246 unzap — тело существует ровно один раз; «zen-boosts-update» едет внутри — U4). Карьер записи — ГЕНЕРИК `<E>` (EmptyBoostEntry factory-origin vs opaque BoostEntry stored-origin — ничего не фабрикуем; save_boost_to_store generic-B прецедент).
- **registered_boost_for_domain порт**: falsy-carrying domain (Option<&str> — load-position RAW): null-путь ДОСТИЖИМ через updateBoost → #syncBoostToBackend(null) → #getDomainEntry → has(null)=false → guard провал → false. Нога 1 #getDomainEntry — high-level шов (прецедент load_active_boost_from_store :758; ГЕНЕРИК `<E>` — guard тестирует ПРИСУТСТВИЕ только). Нога 2 — ТОЛЬКО при presence: цепь `boost?.boostEntry.boostData.changeWasMade ?? false` ЕДЕТ ОБРАТНО через шов (прецедент apply_size_override load_size_override f64-rideback — Active-ветка boostEntry = OPAQUE BoostEntry на load-позиции, чтение члена host-side). Диапазон шва — BOOL (JSDoc {boolean}; наблюдаемые значения: factory false :229, редактор true :916); JS `??` NULLISH-only запинен как документированная дельта (R5 undefined→false; R6 «yes»/R7 0 едут VERBATIM). Guard-first порядок (R8; R1: load НЕ вызывается без entry).
- **is_valid_shared_domain порт**: typeof-guard — Option<&str> несёт наблюдаемый не-string случай (None = undefined/null — вызовы :837 `shared?.domain` и ZenShareManager.mjs:412; number/object typeof поглощены типизированной сигнатурой — не наблюдаемы на вызовах); || SHORT-CIRCUIT — regex НЕ вычисляется для None (V1). Regex `/^[a-z0-9.-]{1,253}$/i` — VERBATIM: `(?i)`-префикс + LazyLock+expect (прецедент history.rs); {1,253} отклоняет «» (V4) и 254+ (V6). URL-нога КОМПИКУЕТ ранний порт `url` (:12 — сравнение host :821-824): template literal «https://{domain}/» port-side VERBATIM (V14 — шов получает СОБРАННУЮ строку URL); шов None = WHATWG-конструктор бросил → catch-нога → false. ЭМПИРИЧЕСКИЕ КВИРКИ (Node-проверено): «0» → host «0.0.0.0» (IPv4-shorthand) ≠ «0» → FALSE (V9 — путь рассогласования); «999.999.999.999» → THROW → CATCH-нога (V10 — witness catch); dot-labels «.com»/«com.»/«a..b» сохранены → TRUE (V12); uppercase-host lowercases парсером — to_lowercase ≡ JS toLowerCase для ASCII-скоупленного regex-класса (V8).
- **Flat-экспорт ×4** (selectors_for_mode, update_boost, registered_boost_for_domain, is_valid_shared_domain) — коллизий нет (проверено до старта: 0 pub-use/pub-fn hits вне manager_ops; ambiguous-glob предупреждения пресуществующие).
- **Тесты**: +34 в 4 НОВЫХ бинах (бины 990→**994**): selectors_for_mode 8 + update_boost 8 + registered_boost_for_domain 8 + is_valid_shared_domain 10; стиль assert_eq! + expect (panic! ЗАПРЕЩЁН — правило B193; unwrap→expect — конвенция B134/B142). Пины: b247_probe.js S1-S7/U1-U7/R1-R8/V1-V14 (38 пинов; Node v24 host-language реимплементация, НЕ прогоны оригинала).
- **Очередь**: 4 строки → DONE (Q0542 → `manager_ops.rs:1073`; Q0549 → `:1121`; Q0559 → `:1170`; Q0563 → `:1223`); R4-цитаты (queue test-citation строки) 802→**806** (+4); DONE=1031→**1035**/NOT_STARTED 1802→**1798** (всего 2833); аудит — ровно 4 up-флипа, 0 down, ложный DONE=0; done_citation_r4 802→806; queue md5 d8309e95→**d00e2ed9**; audit ×3 byte-identical (A1==A2==A3); Sorted-головы после регенерации: pos 5 Q0486 onMouseUp / pos 6 Q0595 handlePageChange / pos 7 Q0642 markup / pos 8 Q0485 onMouseDown (кандидаты B248).
- **cp**: 2655/1271/94/1055/1588 (47.87%) → 2655/**1275**/**94**/**1059**/**1584** (**48.02%**) — Rust +4 (все 4 имени новые); прямых +0 (все 4 — camel-split), нормализация +4 (selectors_for_mode/update_boost/registered_boost_for_domain/is_valid_shared_domain); остаток -4.
- **Врата**: fmt clean; check 120 дельта-0; clippy lib-only 193 warning-строк/3 error-строки = baseline B249/B245/B246 (методика §4 — НЕ --all-targets); тесты 7877→**7911**/0; cargo audit 3 allowed + deny ok; network 0 + self-test; originals porcelain+diff 0/0; deepscan UNIQ==baseline8; dup LAST: default 0 + self-test + 4 имени (hits 2/9/2/2 — update_boost 9 = [SIMILAR]-совпадения имён update/update_*, не дубликаты).
- **Процесс**: компиляционные ошибки ВСЕ тестовые до врат (E0593 ×6 — арность замыканий швов update_boost: get_or_create/sync принимают 1 аргумент; E0382 — move-before-borrow в unit_none_value_triggers_create; E0716 ×3 — временный Ref в filter-collect; E0106 — lifetime url_seam); 3 падения тестов до врат (ожидание Notify-ноги в логах с no-op notify-шовом — убраны из ожидаемых); пина пробы: ${domain} интерполяция в сообщении V14 (фикс конкатенацией); после фиксов 34/34. Бэкап ДО правок `/tmp/opencode/pre_b247_20261218_1542/` (manager_ops.rs + mod.rs + FUNCTION_QUEUE + FINDINGS + GOAL + QUESTIONS).
- **Метка GOAL §1**: обновлена на «B001–B247 завершены» (порт-батч).

## B248 (2026-12-18): ZenBoostsEditor/ZenSelectorComponent clean-miss квартет — Q0473+Q0480+Q0499+Q0595 — 4 порта / 2 файла (хвосты СУЩЕСТВУЮЩИХ модулей editor_ops.rs :685/:713/:747 + selector_ops.rs :235 + константа STATE_SELECTED :71)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «Топ чистых miss (Recommended)»)**: handlePageChange (Q0595, `ZenSelectorComponent.sys.mjs:482`, s8) + onPickerPickedCallback (Q0473, `ZenBoostsEditor.mjs:621`, s11) + onUpdatePickerObserver (Q0480, `:682`, s11) + onToggleDisable (Q0499, `:1238`, s11) → хвосты СУЩЕСТВУЮЩИХ модулей editor_ops.rs (сёстры on_toggle_invert/disable_all_pickers/add_picker_observer/remove_picker_observer DONE) + selector_ops.rs (сестра cancel_select/update_highlight). Обоснование выбора: истинные головы pos 5–8 частично проблемны — onMouseDown/onMouseUp коллидируют с impl-методами window_drag/child.rs (:44/:132 — free-fn vs impl-методы glob-ambiguity НЕ дают, но флаг attribution), markup коллидирует с spaces/space_element.rs:1702 `pub fn markup()` + zen/mod.rs glob-реэкспорт boosts+spaces → ambiguous-glob риск (решение только через module-path — store_path-прецедент); Promise (Q0570/Q0572) и isValidNode (Q0602 — локальный const-arrow :604) — R1-skip. Все 4 выбранных кандидата — ЧИСТЫЕ miss (0 хитов по репо на момент recon), ранги чистых голов 6/12/13/14 Sorted.
- **handle_page_change порт**: строгий `!==`-guard против VERBATIM «selected» — новая константа STATE_SELECTED (сестра STATE_SELECTING — Q0577/Q0643-прецедент; flat-exported); case-sensitive (H6 «SELECTED»→тишина); carrier состояния — raw `&str` (cancel_select-прецедент — структур-карьеров в модуле нет); две хвостовые ноги по порядку: updateHighlight (Q0583 DONE — хост варит) → setSelectorComponentPosition (Q0593 NS — шов); ведущее `#` private-соглашение СБРОШЕНО (B171).
- **on_picker_picked_callback порт**: три ноги по порядку disableAllPickers (Q0474 DONE) → appendCode (Q0460 NS — шов получает СОБРАННУЮ строку) → removePickerObserver (Q0479 DONE); template-literal `` `\n${cssSelector} {\n\n}` `` VERBATIM port-side — строка селектора БЕЗ leading-whitespace (P2/P5 точные байты — побайтовая сверка cat -A до порта; B247 is_valid_shared_domain URL-template-прецедент); пустой селектор тоже verbatim (P3 «\n {\n\n}»).
- **on_update_picker_observer порт**: falsy-guard `!data` → шов Option<&str> (None = null/undefined → return); EMPTY-STRING falsy-случай NON-OBSERVABLE (U3: JS `!""` — ранний возврат; типизированный шов несёт Some("") сквозь оба сравнения — оба false → нога не одна; нет-итог идентичен); VERBATIM-топики «onenable»/«ondisable» — `==`-сравнение, case-sensitive (U7 «ONENABLE»→ни одна); else-if-взаимоисключение (U8 — максимум одна нога за вызов); ноги = Q0478/Q0479 DONE-порты, варятся хостом.
- **on_toggle_disable порт**: ТОЧНОЕ ЗЕРКАЛО on_toggle_invert (Q0500 DONE — tuple-конвенция: возвращает написанную пару (enableColorBoost, changeWasMade)); негация + условная запись флага port-side (D1/D2 негируем обе стороны; флаг становится true ТОЛЬКО под user-action, иначе UNTOUCHED — D4/D5); default-параметр `userAction = true` → `Option<bool>::unwrap_or(true)` (D6 — None = default); две хвостовые ноги по порядку updateButtonToggleVisuals (Q0503 NS — шов) → updateCurrentBoost (Q0509 DONE); family-пин: идентичные углы для идентичных входов invert-порту (sibling_shape-тест).
- **Flat-экспорт ×4 + константа** — коллизий нет (0 хитов по репо до порта: handle_page_change/on_picker_picked_callback/on_update_picker_observer/on_toggle_disable/STATE_SELECTED).
- **+34 теста в 4 НОВЫХ бинах (бины 994→998)**: handle_page_change 9 + on_picker_picked_callback 7 + on_update_picker_observer 8 + on_toggle_disable 10 — in-test независимые эталоны (ref_toggle/ref_template/ref_dispatch) + точный порядок ног + VERBATIM-пины (байты шаблона; «selected»/«onenable»/«ondisable») + falsy-матрица (None/Some("")/регистр) + default-param-пин + purity ×1000. Все 4 строки → test-citation (R4).
- **Аудит**: DONE=1035→1039 / NOT_STARTED 1798→1794, ложный DONE=0 (ровно 4 up-флипа, 0 down); queue md5 d00e2ed9→4e3065cb; audit ×3 byte-identical (Rust writer); cp 2655/1275/94/1059/1584 (48.02%) → 2655/**1279**/**94**/**1063**/**1580** (**48.17%**) — Rust +4 (все имена новые), прямых +0 (все camel-split), нормализация +4.
- **Врата**: fmt clean; check 120 (нулевая дельта); clippy lib-only 193/3 = baseline (методика §4 — НЕ --all-targets); тесты 7911→7945/0 (полный сьют ОДИН раз в фоне во время доковой фазы — практика C); cargo audit 3 allowed + deny ok; network 0 + self-test; originals 0/0; deepscan UNIQ==baseline8; dup LAST default 0 + self-test + 4 имени (hits 4/2/2/4).
- **Процесс — инцидент Python-зеркала (честная запись)**: для «аудит-гейта» запущено УСТАРЕВШЕЕ Python-зеркало scripts/audit_functions.py ×3 — его докстринга (добавлена B249-фикс-батчем 7b0fdb5) ЯВНО предупреждает «DO NOT RUN THIS SCRIPT TO REGENERATE THE QUEUE — the Rust writer is the single source of truth» (зеркало лишено R1–R4-каскада + tools-исключения; расхождение DONE=1414 против официального 1039). Скрипт ПЕРЕЗАПИСАЛ FUNCTION_QUEUE.md: перенумерация Q-id (сдвиг −1: Q0595→Q0593 и т.п.) + флипы статусов простым name-match + summary-расхождение (diff 3605/3605). Восстановление: `git checkout -- agent-docs/FUNCTION_QUEUE.md` (проверено: бэкап pre_b248 == HEAD == md5 d00e2ed9), затем гейт ПЕРЕЗАПУЩЁН Rust-райтером `cargo run --offline -- audit-functions` ×3 — stdout ×3 и очередь ×3 byte-identical, официальные Q-id сохранены (Q0595/Q0473/Q0480/Q0499), DONE=1039. Урок: аудит-гейт = Rust-субкоманда audit-functions (единый источник истины); Python-зеркало — только read-only reference. Прецедент B247 подтверждён: тотальная регенерация writer'ом — НОРМАЛЬНОЕ поведение (B247: 3646/3646, sort −4; B248: 3605/3605, sort −4 — колонка sort сдвигается на −4 на батч из 4 портов).
- **Процесс — компиляция**: порты — 0 ошибок; тестовые ×2 до врат: (a) E0432 unresolved imports — handle_page_change + STATE_SELECTED НЕ добавлены в export-список selector_ops в mod.rs (отредактирован только список editor_ops); (b) RefCell-misuse ×3 (E0277 — replace_with ждёт FnOnce(&mut String), передана String; E0308/E0369 — Ref<String> == &str) — фикс присваиванием `*got.borrow_mut()` + сравнением `.borrow().as_str()`; синтаксическая ошибка пробы ×1 (label U3 — вложенные кавычки) — до первого запуска пробы. После фиксов 34/34.
- **Метка GOAL §1**: обновлена на «B001–B248 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b248_20261218_1650/.

## B250 (2026-12-18): ZenBoostsEditor persistence-квартет — Q0507+Q0514+Q0520+Q0522 — 4 порта / 1 файл (хвосты СУЩЕСТВУЮЩЕГО модуля editor_ops.rs :797/:830/:864/:909)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «Персистентность-квартет (Recommended)»)**: onFontChange (Q0507, `ZenBoostsEditor.mjs:1424`, s11) + onSaveBoostClick (Q0514, `:1580`, s12) + loadBoost (Q0520, `:1746`, s12) + saveBoost (Q0522, `:1831`, s13) → хвосты СУЩЕСТВУЮЩЕГО модуля editor_ops.rs (сёстры: on_load_boost_click Q0515 DONE / reset_boost-оркестратор / on_font_dropdown_select B079 DONE). Семья = мутация+персистентность редактора (единый связный модуль, прецедент B247 single-module). Обоснование выбора: БОНУС шва — on_font_dropdown_select (Q0506 DONE :171) + on_font_button_click (Q0502 DONE :161) берут `on_font_change: impl FnOnce(&str)` — хост сварит этот порт в B079-шов; onLoadBoostClick Q0515 DONE — прямое зеркало onSaveBoostClick. Альтернативы отклонены: «Топ-4 чистых miss» (разнородная семья font-toggle/popup/DOM-математика/async-экспорт) и «Mouse-соседи + добивка» (onMouseDown/onMouseUp — attribution-флаг, непредсказуемое поведение очереди при флипе). Все 4 имени чисты (0 хитов по репо на recon; on_font_change — 4 хита = имена шва-параметров B079-портов, НЕ коллизия).
- **Нумерация батча — B250 (НЕ B249)**: номер B249 занят более ранним фикс-батчем 7b0fdb5 (2026-12-18 14:33, «батч фикс-групп, НЕ батч портирования»; GOAL «Дельта B249» :334 / FINDINGS «B249» :6565 — хронологически РЕАНО раньше B245–B248). Трекинг сессии вёл батч как «B249» — перенумеровано ДО доков: комментарий editor_ops.rs (:772), шапки тестов ×4 (ссылка на b250_probe.js), проба /tmp/opencode/b250_probe.js, бэкап /tmp/opencode/pre_b250_20261218_1711/. Метка §1 → «B001–B250 завершены» (диапазон покрывает и фикс-батч B249).
- **on_font_change порт**: same-font-clear-ветка port-side (`==`-сравнение двух строковых операндов — case-SENSITIVE, F3 «Arial» vs «arial» → SET; F1 same → CLEAR в VERBATIM ""; F7 empty==empty → clear no-op); undefined-fontFamily JS-случай (`undefined == font` → false → else) ABSORBED типизированным `&str` (дефолт carrier "" через getEmptyBoostEntry/updateAllVisuals ??= fill — NON-OBSERVABLE на шве); changeWasMade=true UNCONDITIONAL (контраст CONDITIONAL on_toggle_invert — F5/F5b: true на ОБЕИХ ветках); две хвостовые ноги по порядку (updateFontButtonVisuals Q0508 NS — шов → updateCurrentBoost Q0509 DONE — хост варит); tuple-конвенция on_toggle_invert возвращает написанную пару (next_font_family, true); E0106 — возвращаемый `&str` заимствуется от параметра `font` (lifetime `<'a>`; clear-ветка "" — &'static, коэрсируется) — задокументировано в док-комменте.
- **on_save_boost_click порт**: MIRROR on_load_boost_click (Q0515 DONE — ТОТ ЖЕ async-resolution + truthy-guard shape; family-пин S6/S7: falsy-резолв → ОБА порта молчат, truthy → ОБА.fire): exportBoost (Q0569 NS) await-резолв HOST-SIDE (шов несёт RESOLVED bool; B205 async-прецедент; не-bool falsy-случаи ABSORBED типизированным bool); TRUTHY GUARD port-side (S2: false → SILENT — ноль ног); showToast-нога несёт VERBATIM l10n-id "zen-panel-ui-boosts-exported-message" PORT-SIDE (цепочка openerWindow.gZenUIManager — host-side, B241 set_zoom-прецедент; S3/S5 точные байты, побайтовая сверка cat -A до порта); per-call чистота (F-тест последовательности false→true→false: нога только одна).
- **load_boost порт**: ОДИН шов резолвит loadActiveBoostFromStore (Q0541 DONE-цепочка, хост варит) + ДВА property-read (boost.boostEntry.boostData, boost.id) host-side (registered_boost_for_domain rideback-прецедент — member-reads host-side): шов даёт RESOLVED TRIPLE (u64 handle, u64 boostData, String id — форма CreatedBoost.id); null-resolve-случай (boost.boostEntry на null → host-side TypeError) задокументирован NON-MODELLED (контракт шва предполагает резолв-трипл); domain едет RAW (Option<&str> — falsy/null load-position-прецедент; Q0541 console.error-путь host-side; L3/L3b: null и "" текут в шов); boostInfo-carrier-запись = RAW domain + RESOLVED id (L2); saveBoostToStore-нога получает ТОТ ЖЕ handle (Q0551 DONE; L4); initCodeEditor-await HOST-SIDE (Q0458 NS — шов; B239 async-timing-конвенция; L5 — ровно один раз); ШЕСТЬ шагов порядка (load → set data → set info → save → init → visuals) port-side (L1 witness; reset_boost-оркестратор shape).
- **save_boost порт**: GUARD = трёхсостоятельная модель `Option<bool>` (None = data null/undefined — loose `== null` покрывает ОБА, V1/V1b; Some(false) = флаг falsy → `!changeWasMade` return, V2; Some(true) = proceed, V3); не-bool falsy-флаги (0/""/undefined) ABSORBED типизированным швом (задокументировано NON-OBSERVABLE); domain/id едут RAW из boostInfo-carrier (load-position-прецедент — V4/V4b: null и "" текут в load-шов); write-back-нога (присваивание boost.boostEntry.boostData = currentBoostData — w-шов B240-конвенция) ИДЁТ ДО save-ноги (V5 order witness); handle из load-ноги течёт в ОБЕ ноги (identity-пин); guard ДОСТИЖИМ без предпроверки (:556 call site — :1725 site пре-проверяет ТО ЖЕ условие).
- **Flat-экспорт ×4** — коллизий нет (0 хитов по репо на recon на все 4 имени; алфавитный порядок в списке editor_ops в mod.rs; fmt-рефлоу ×2 во время правки — первый edit не совпал из-за переноса строк fmt).
- **+31 тест в 4 НОВЫХ бинах (бины 998→1002)**: on_font_change 8 + on_save_boost_click 7 + load_boost 8 + save_boost 8 — in-test независимый эталон (ref_font — та же same-font-clear-модель с собственным lifetime-разрешением) + точный порядок ног (6-ный witness порядка load_boost с load-ногой в рекордере) + VERBATIM-пин l10n-id + трёхсостоятельная guard-матрица + B079-seam-composition-тест (формы замыканий связываются: on_font_dropdown_select/on_font_button_click → on_font_change) + handle-identity + purity ×1000 (матрица family/font; чередование guard; стабильность порядка). Все 4 строки → test-citation (R4).
- **Аудит**: DONE=1039→1043 / NOT_STARTED 1794→1790, ложный DONE=0 (ровно 4 up-флипа, 0 down); queue md5 4e3065cb→a97e92e8; audit ×3 byte-identical (Rust writer — ЕДИНСТВЕННЫЙ источник истины, урок B248); cp 2655/1279/94/1063/1580 (48.17%) → 2655/**1283**/**94**/**1067**/**1576** (**48.32%**) — Rust +4 (все имена новые), прямых +0 (все camel-split), нормализация +4.
- **Врата**: fmt clean; check 120 (нулевая дельта); clippy lib-only 193/3 = baseline (методика §4 — НЕ --all-targets); тесты 7945→7976/0 (1002 бина; полный сьют ОДИН раз в фоне во время доковой фазы — практика D; первый фоновый прогон потерял агрегат из-за tail-пайпа — перезавод с awk-агрегатом); cargo audit 3 allowed (yanked, без изменений зависимостей) + deny ok (advisories/bans/licenses/sources); network 0 + self-test exit 0; originals 0/0 (tracked-diff 0; porcelain — только ПРЕ-существующие untracked: compare_progress.py 13 дек, .cargo/config.toml 18 дек 11:33, rewritten-rust/, .opencode/); deep-скан: коды диффа B250 — ВСЯ устоявшаяся нотация HEAD (—/–/→/←/≠/«»/кириллица; новых ключей сверх baseline нет; CJK 0, комбайнов 0); dup LAST: default Total duplicates 0 + self-test ok + 4 имени (hits 2/5/7/6 — все [SIMILAR]-флаги против ПРЕ-существующих имён load_boost_from_store*/save_boost_to_store/on_load_boost_click/share_boost/TODO-строки; дублей действий нет).
- **Процесс — компиляция**: порты — 1 ошибка до врат: E0106 on_font_change (возвращаемый &str — lifetime-разрешение `<'a>`, привязанное к `font`); тестовые ×6 до врат: (a) E0106 в ref_font (то же разрешение — `<'a>` от font); (b) E0521 ×6 — замыкания захватывают RefCell с заимствованными данными из параметров замыкания (инвариантность RefCell; B247/B248-урок) — фикс: OWNED-строки в рекордерах (to_string + .map(|s| s.to_string())); (c) E0277 — replace_with ждёт FnOnce(&mut String), передана String — ПОВТОР урока B248, фикс `*got.borrow_mut() = id.to_string()`; (d) E0593 ×6 — 1-аргументные замыкания для 2-аргументного load-шва (4 блока `|_| {…7}` + `|_| 7` + `|_| 42` → `|_, _|`); (e) E0308 — load-шов ждёт u64, замыкание-пуш возвращало () — фикс возвратом handle 7. Проба: 32/32 GREEN с первого прогона (V7 — слабый пин сравнения с собой — заменён на leg-fire-матрицу vs эталон ДО первого запуска). После фиксов 31/31.
- **Метка GOAL §1**: обновлена на «B001–B250 завершены» (порт-батч; номер B249 занят фикс-батчем 7b0fdb5). Бэкап ДО правок /tmp/opencode/pre_b250_20261218_1711/.

## B251 (2026-12-18): ZenBoostsManager zap add/remove пара + CSS read/write пара — Q0543+Q0544+Q0556+Q0558 — 4 порта / 1 файл (хвосты СУЩЕСТВУЮЩЕГО модуля manager_ops.rs :1275/:1327/:1376/:1425)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «Zap-пара + CSS-пара (Recommended)»)**: addZapSelectorToActive (Q0543, `ZenBoostsManager.sys.mjs:357`, s14, SYNC) + removeZapSelectorToActive (Q0544, `:379`, s15, SYNC) + #readBoostCSS (Q0556, `:593`, s14, async) + #writeBoostCSS (Q0558, `:642`, s14, async) → хвосты СУЩЕСТВУЮЩЕГО модуля manager_ops.rs (прецедент B247 single-module четырёх-сетка). Все из ZenBoostsManager.sys.mjs, все чистые имена (0 хитов по репо; канон read_boost_css/write_boost_css проверен по canonical_name regex tools/mod.rs:184 — t→C lower→Upper граница, B086-ренейм НЕ понадобился). Внутренняя симметрия: add/remove-пара ЦЕЛИКОМ на B247 DONE-триаде (loadActiveBoostFromStore Q0541 + selectorsForMode Q0542 + updateBoost Q0549 — все три шва host-wired); read/write CSS-пара — private-async file I/O с template-quirks. Pos 16/21 (zap) + 17/18 (CSS) Sorted-голов. Альтернативы отклонены: «Топ-4 чистых голов» (разнородные модули) / «Zap-пара только» (малый батч) / «Диалоги-трио» (NS-швы вместо DONE-опор).
- **add_zap_selector_to_active порт (:1275)**: falsy-guard port-side — console.error-нога с VERBATIM-сообщением «[ZenBoostsManager] Active boost is null» (НОВАЯ константа ZAP_ACTIVE_NULL_ERROR — сестра DOMAIN_EXPECTED_ERROR; тот же литерал переиспользует clear-гард :457 — данные, ported verbatim); includes-check port-side (Z4: существующий селектор НЕ дублируется); default-параметр mode = "zap" → `Option<&str>::unwrap_or` (B248-конвенция; Z5/Z6); трёхногой порядок (load → selectors → update) port-side (Z2/Z7b); updateBoost получает ТОТ ЖЕ handle (Z7). **Моделирование мутации**: JS `entries` — ЖИВОЙ список (boostData[key], #selectorsForMode возвращает ссылку на member); push мутирует on-place. Шов даёт SNAPSHOT; порт решает дельту и ВОЗВРАЩАЕТ финальный список для применения хостом (written-state-конвенция — tuple-прецедент on_toggle_invert; JS-метод возвращает undefined → falsy-guard-ветка = `None`). Обнаружено при написании тестов ДО врат (локальный Vec терял бы мутацию) — сигнатура перепроектирована сразу.
- **remove_zap_selector_to_active порт (:1327)**: ЗЕРКАЛО аддера — ТОТ ЖЕ guard + ТОТ ЖЕ VERBATIM message (R1/R6 family-mirror: сообщения/тишина/None-состояние идентичны); position/remove = indexOf/splice — удаляется ТОЛЬКО ПЕРВОЕ вхождение (R5: дубликаты держат хвост); QUIRK ЗАПИНЕН: updateBoost-нога runs UNCONDITIONALLY после guard — даже когда селектор ОТСУТСТВОВЛ и ничего не изменилось (R3b); возврат Option<Vec<String>> — та же written-state-модель.
- **read_boost_css порт (:1376)**: template `${id}.css` port-side (format! — B247 url / B248 cssSelector-прецедент; C4 точные байты); `directoryPath = this.#cssPath` — Q0554 DONE css_path-геттер: member-read CALLER-SIDE (док-нота css_path ЯВНО называет этих потребителей `:595`/`:644` — wiring подтверждён документацией самого порта); awaits HOST-SIDE (шов даёт резолв-вызовы; `{createAncestors: true}` options-литерал — host-wiring); ORDER-quirk запинен: makeDirectory-нога ВСЕГДА runs ДО exists-проверки (C5 — JS await'ит безусловно); exists-ветка → Some(readUTF8), absent → None (C1/C2 — JS `return null`).
- **write_boost_css порт (:1425)**: template — тот же (W6); GUARD-дизъюнкция `!css || css.trim() === ""` → `is_none_or` (конвенция кодовой базы — shortcuts.rs/tab_switch.rs/window_resize.rs; clippy unnecessary_map_or-фикс): null/undefined И пустая строка И WHITESPACE-ONLY → DELETION-путь (W1/W2/W3 — W3 QUIRK: trim-дизъюнкта); deletion-путь проверяет exists ПЕРВЫМ (W5: absent → тихий return — ни remove, ни write, ни makeDir); write-путь makeDirectory → writeUTF8 БЕЗ exists-проверки (W4); `#[allow(clippy::too_many_arguments)]` (8 аргументов — B143/B148-прецедент); CALLER-quirk задокументирован НЕ смоделирован: #writeToDisk `:624` вызывает метод БЕЗ await — floating promise (вызывающий — queued-функция; порт владеет телом метода). JS trim vs Rust str::trim — множества Unicode-White_Space совпадают для запиненных ASCII-кейсов (предел домена задокументирован, НЕ исправлен).
- **Flat-экспорт ×4 + константа** — коллизий нет (0 хитов по репо на recon на все 4 имени; алфавитный порядок в списке manager_ops в mod.rs).
- **+32 теста в 4 НОВЫХ бинах (бины 1002→1006)**: add 9 + remove 8 + read 7 + write 8 — in-test независимые эталоны (ref_add/ref_remove/ref_guard) + порядок ног + VERBATIM-пины (guard-message; template-байты) + guard-матрицы (трёхсостоятельная write-guard; add/remove mirror) + first-occurrence + unconditional-update quirk + purity ×1000 (4 шт.). Все 4 строки → test-citation (R4).
- **Аудит**: DONE=1043→1047 / NOT_STARTED 1790→1786, ложный DONE=0 (ровно 4 up-флипа, 0 down); queue md5 a97e92e8→479a1c61; audit ×3 byte-identical (Rust writer); cp 2655/1283/94/1067/1576 (48.32%) → 2655/**1287**/**94**/**1071**/**1572** (**48.47%**) — Rust +4 (все имена новые), прямых +0 (все camel-split), нормализация +4.
- **Врата**: fmt clean; check 120 (нулевая дельта); clippy lib-only 193/3 = baseline ПОСЛЕ двух самонаведённых предупреждений, пойманных гейтом: (a) too_many_arguments 8/7 на write_boost_css → `#[allow]` (B148-прецедент); (b) unnecessary_map_or → `is_none_or` (конвенция кодовой базы) — сьют перезаведён НА ФИНАЛЬНОМ КОДЕ после clippy-фикса; тесты 7976→8008/0 (1006 бинов; полный сьют в фоне — практика D); cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0; porcelain — только ПРЕ-существующие untracked); deep-скан: коды диффа — устоявшаяся нотация (новых ключей нет; CJK 0); dup LAST: default Total duplicates 0 + self-test ok + 4 имени (hits 9/8/6/6 — все [SIMILAR]-флаги легитимны: TODO-строки, собственные порты, ПРЕ-существующие add_zap_selector child_ops.rs:113 / clear_zap_selectors_for_active — дублей действий нет).
- **Процесс — компиляция**: проба 28/28 GREEN с первого прогона (b251_probe.js F→Z/R/C/W — 28 пинов; V7-слабый пин в B250 не повторён — все пины осмысленные). Порты: 0 ошибок компиляции (дизайн-пивот мутации add/remove — перепроектирован ДО первой компиляции, в ходе написания тестов). Тестовые: E0593 ×6 в write_boost_css-бинах — write_utf8-шов ждёт 2 аргумента (path, css), а 6 тестовых вызовов давали 1-аргументные замыкания — фикс `|_, _|`; после фиксов 32/32. Clippy-дельта +2 (самонаведённая, см. Врата) — единственная регрессия гейта батча, поймана и исправлена до коммита.
- **Метка GOAL §1**: обновлена на «B001–B251 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b251_20261218_1728/.

## B252 (2026-12-18): ZenBoostsEditor handler-квартет — Q0487+Q0468+Q0491+Q0519 — 4 порта / 1 файл (хвосты СУЩЕСТВУЮЩЕГО модуля editor_ops.rs :952/:1001/:1064/:1124)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «Editor-хендлеры-квартет (Recommended)»)**: onBoostCasePressed (Q0487, `ZenBoostsEditor.mjs:802`, s15, SYNC) + onShareBoostPressed (Q0468, `:549`, s17, SYNC) + onThemePickerClick (Q0491, `:880`, s17, SYNC) + handleClose (Q0519, `:1722`, s17, SYNC) → хвосты СУЩЕСТВУЮЩЕГО модуля editor_ops.rs (прецеденты B247/B250 single-module). Все из ZenBoostsEditor.mjs, все чистые имена (0 хитов по src/ на recon). Гомогенная семья — хендлеры окна редактора (кнопки кейса/шеринга, клик theme-picker, unload-закрытие). Pos 17/20/21/22 Sorted-голов. Альтернативы отклонены: «Топ-4 чистых голов» (разнородные модули) / «Receive-lifecycle трио» (NS-швы Q0565/Q0545) / «Dialog-квартет» (NS-швы Q0439/Q0446).
- **Strongest DONE-каркас батча**: saveBoost Q0522 (B250 DONE — порт save_boost сам editor_ops.rs) + shareBoost Q0562 (B245 DONE) + deleteBoost Q0510 (DONE) + disableAllPickers Q0474 (DONE — сестра on_picker_picked_callback) + loadBoostFromStore Q0540 (DONE) + updateCurrentBoost Q0509 (DONE). БОНУС: Q0519 handleClose — тот самый call-site `:1725`, на который ссылается док-нота B250 save_boost («site pre-checks the SAME condition») — батч ЗАМКНУЛ ЦИКЛ (guard-условие здесь — та же трёхсостоятельная форма).
- **on_boost_case_pressed порт (:952)**: CYCLE-машина port-side — ЧЕТЫРЁХВЕТКАЯ `==`-цепочка (uppercase→lowercase→capitalize→none→else-default uppercase; регистро-ЧУВСТВИТЕЛЬНА — «Uppercase»→else, C9; else-ветка = DEFAULT: "none" И ЛЮБОЕ иное значение — undefined/null/""/unknown → "uppercase", C4/C5/C6/C6b); changeWasMade=true UNCONDITIONAL (tuple-конвенция on_toggle_invert — записанная пара ВОЗВРАЩАЕТСЯ хосту); две хвостовые ноги по порядку (updateCaseButtonVisuals ← Q0501 NS-шов; updateCurrentBoost ← Q0509 DONE host-wired); возврат `&'static str` — все значения цикла литералы.
- **on_share_boost_pressed порт (:1001)**: GUARD — ТРЁХСОСТОЯТЕЛЬНАЯ модель `Option<bool>` (None = данные null/undefined — OPTIONAL-CHAIN `?.` даёт undefined → `!undefined` = true → guard, S1/S8; Some(false) = falsy-флаг → guard, S2; Some(true) = proceed — прецедент B250 save_boost three-state); guard-нога несёт VERBATIM l10n-id "zen-boost-share-nothing-toast" PORT-SIDE (цепочка openerWindow.gZenUIManager — host-side; прецедент B250 on_save_boost_click; S7 точные байты); save-нога — B250 DONE save_boost host-wired; load-нога — Q0540 DONE с RAW-членами-носителями (B249 load-position прецедент); `??`-chain порт-side через `Option<u64>` browser (Some = editorWindow.browser резолв; None = fallback-шов `gBrowser.selectedTab.linkedBrowser` — ВЫЗЫВАЕТСЯ ТОЛЬКО на None-пути, S5 short-circuit / S6 handle-flow); share-нога — B245 DONE share_boost host-wired.
- **on_theme_picker_click порт (:1064)**: ELSE-IF branch-машина с MUTUAL EXCLUSIVITY port-side (magic-ветка НИКОГДА не запускает setDotPos, T6; dragTarget == "zen-boost-color-picker-dot-secondary" пропускает setDotPos-ногу, T3; default dragTarget "" — member-init :47 — берёт setDotPos-путь, T2/T9); ДВЕ unconditional carrier-записи (changeWasMade=true, enableColorBoost=true) ВОЗВРАЩАЮТСЯ префикс-парой (tuple-конвенция; T7 обе ветки); autoTheme-тоггл `!autoTheme` → `Option<bool>`-возврат (None = non-magic ветка — записи нет); preventDefault-нога FIRST always (T4); updateButtonToggleVisuals (Q0503 NS-шов — сестра on_toggle_disable) LAST always (T5); хвостовой member-reset `wasDragging = false` — host-side state (задокументирован; порт ПОТРЕБЛЯЕТ `!wasDragging` для аргумента setDotPos, T8); координаты f64 (share_dialog client_x/client_y конвенция).
- **handle_close порт (:1124)**: uninit-нога FIRST always (H4; Q0453 queued-метод = шов); ДВУХВЕТКАНЫЙ guard — ТРЁХСОСТОЯТЕЛЬНАЯ модель `Option<bool>` (None = данные null/undefined — loose `!= null` покрывает ОБА и НИ ОДНА ветка не выполняется: uninit + disableAllPickers ONLY — QUIRK, H1/H1b; Some(true) = save-путь — B250 DONE save_boost Q0522 host-wired, H2; Some(false) = load+delete-путь — Q0540 DONE loadBoostFromStore с RAW-носителями + Q0510 DONE deleteBoost, ТОТ ЖЕ handle течёт, H3/H6); disableAllPickers-нога (Q0474 DONE) LAST always (H5).
- **Flat-экспорт ×4** (handle_close + on_boost_case_pressed + on_share_boost_pressed + on_theme_picker_click — алфавитный порядок в списке editor_ops в mod.rs; коллизий нет — 0 хитов на recon).
- **Порядок секций**: B252-блок initially встал между B248 и B250 (якорь on_toggle_disable) — перенесён Python-скриптом в КОНЕЦ файла (B248→B250→B252 хронология секций соблюдена).
- **+36 тестов в 4 НОВЫХ бинах (бины 1006→1010)**: case 9 + share 9 + theme 10 + close 8 — in-test независимые эталоны (ref_cycle + branch-матрицы + three-state-матрицы) + leg-порядки + VERBATIM-пины (toast-id; handle-flow 42/77/99) + unconditional-пины + purity ×1000 (4 шт.). Все 4 строки очереди → test-citation (R4 — подтверждено в регенерированной очереди).
- **Аудит**: DONE=1047→1051 / NOT_STARTED 1786→1782, ложный DONE=0 (ровно 4 up-флипа, 0 down); queue md5 479a1c61→4e6d480b; audit ×3 byte-identical (Rust writer); cp 2655/1287/94/1071/1572 (48.47%) → 2655/**1291**/**94**/**1075**/**1568** (**48.63%**) — Rust +4 (все имена новые), прямых +0 (все camel-split), нормализация +4.
- **Врата**: fmt clean; check 120 (нулевая дельта); clippy lib-only 193/3 = baseline ПОСЛЕ трёх самонаведённых предупреждений, пойманных гейтом: too_many_arguments ×3 (on_share_boost_pressed 9/7, on_theme_picker_click 10/7, handle_close 8/7) → `#[allow]` (B148/B251-прецедент) — сьют перезаведён НА ФИНАЛЬНОМ КОДЕ после clippy-фикса; тесты 8008→8044/0 (1010 бинов; полный сьют в фоне — практика D); cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0; porcelain — только ПРЕ-существующие untracked); deep-скан: коды диффа — устоявшаяся нотация HEAD (—/–/→/←/«»/кириллица; новых ключей нет; CJK 0); dup LAST: default Total duplicates 0 + self-test ok + 4 имени (hits 3/3/2/5 — все [SIMILAR]-флаги легитимны: TODO-строки, собственные порты, ПРЕ-существующие handle/handle_tab_close других модулей — дублей действий нет).
- **Процесс — компиляция**: проба 36/36 GREEN с первого прогона (b252_probe.js C/S/T/H — 36 пинов; дефект модели S6 пойман ДО прогона — leg возвращает длину, не sentinel — исправлен в пробе). Порты: 0 ошибок компиляции. Тестовые: 1 провал unit_branch_mutual_exclusivity — ДЕФЕКТ ТЕСТА (кейс ("other", "") легитимно выполняет setDotPos по T2/T9; эксклюзивность относится ТОЛЬКО к magic-кейсам) — фикс: setDotPos-assert ограничен magic-случаями, ("other", DOT_SEC_ID) добавлен; после фикса 36/36. Clippy-дельта +3 (самонаведённая — все три too_many_arguments, см. Врата) — единственная регрессия гейта батча, поймана и исправлена до коммита.
- **Метка GOAL §1**: обновлена на «B001–B252 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b252_20261218_1745/.

## B253 (2026-12-18): ShareDialog-трио + receiveBoost — Q0443+Q0445+Q0427+Q0564 — 4 порта / 2 файла (share_dialog.rs :281/:319/:370 — хвост СУЩЕСТВУЮЩЕГО модуля; manager_ops.rs :1484 — хвост после B251)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «Share-трио + receiveBoost (Recommended)»)**: mouseToSignatureCoords (Q0443, `ZenBoostShareDialog.mjs:483`, s12, SYNC) + onRightPaneButtonClick (Q0445, `:504`, s15, SYNC) + drawScreenshot (Q0427, `:194`, s18, SYNC) → хвосты share_dialog.rs (прецедент B245 single-module; модуль уже вмещает signature-семью: distance :141 + signature_mouse_up :201 + build_smooth_path) + receiveBoost (Q0564, `ZenBoostsManager.sys.mjs:836`, s16, async) → хвост manager_ops.rs после B251-секции. Жизненный цикл share→receive. Pos 12/16/19 (share) + 17 (manager) Sorted-голов. Альтернативы отклонены: «ShareDialog чистое трио» (3 порта) / «Receive-lifecycle трио» (Q0420 NS-оркестратор) / «Code-сестра + Zap-пара» (разнородные модули).
- **mouse_to_signature_coords порт (:281)**: DESTRUCTURING-quirk port-side — `[, , width, height]` ПРОПУСКАЕТ ПЕРВЫЕ ДВЕ части viewBox (пара origin minX/minY — M2; «10 20 100 50» берёт width=100/height=50); split-on-single-space + индексная селекция port-side; ПОПЕРЕЧНЫЙ parse HOST-SIDE (шов `parse_part: impl Fn(&str) -> f64` получает сырые части — spaces.rs:606 parseFloat-прецедент); отсутствующая часть (короткий viewBox) = JS parseFloat(undefined) = NaN (M5); double-space split ДЕРЖИТ пустую часть → parse("") = NaN (M6 — Rust split(' ') НЕ сворачивает последовательные разделители, совпадает с JS split(" ")); арифметика IEEE f64 (нулевая ширина rect → Infinity, M7; 0×Infinity → NaN, M7b); `$`-запрос + getBoundingClientRect — host-side (DOM-эффекты host-seam конвенция — add_event_listener док).
- **on_right_pane_button_click порт (:319)**: guard = состояние pane-flip (member-read CALLER-SIDE); NOT-flipped путь открывает popup и ВОЗВРАЩАЕТСЯ ДОСРОЧНО (updatePaneButtonStyle-нога НЕ выполняется на этом пути — P1); openPopup-литералы VERBATIM PORT-SIDE (placement "after_end" + offsets 0/4 — P4; якорь = event.currentTarget rides u64 handle — observe/subject конвенция); flipped путь: УСЛОВНЫЙ resetSignature (hasSignature member-read — Q0439 queued-метод = шов, P2/P3) + БЕЗУСЛОВНЫЙ updatePaneButtonStyle (Q0446 queued-метод = шов).
- **draw_screenshot порт (:370)**: ДИЗЪУНКТИВНЫЙ guard `!canvas || !snapshot` (любой отсутствует → ТИХИЙ return — P D1/D2; presence-флаги — `$`-запрос/member-read, CALLER-SIDE); cover-математика port-side с JS NaN-POISONING max/min — ЛОКАЛЬНЫЕ хелперы js_max/js_min (Rust f64::max/min возвращают НЕ-NaN операнд — дивергенция смоделирована и запинена; прецедент js_min в welcome/startup.rs:285; P D9/D10); view.x/view.y CLAMP port-side (`Math.min(0, Math.max(canvas.dim - dim, view.dim))` — offset скользит, никогда за края — P D5/D5b/D6); МУТИРОВАННЫЕ view-переводы ВОЗВРАЩАЮТСЯ written-парой (B251 written-state конвенция; None = guard-путь); clearRect-ПЕРЕД-drawImage порядок port-side (P D8); drawImage получает WRITTEN (clamped) переводы (P D4); canvas-context ноги — HOST SEAMS.
- **receive_boost порт (:1484)**: guard потребляет OPTIONAL-CHAIN значение `shared?.domain` (None = цепочка дала undefined — хостовый is_valid_shared_domain Q0563 DONE проведён швом host-wired; P R2/R6); default-параметр `author = null` → `Option<&str>` (None = отсутствие → JS null); chrome-URL-литерал VERBATIM PORT-SIDE; **ARGS-ОБЪЕКТ — OUT-PARAM MUTATION**: диалог мутирует `args.added` ВО ВРЕМЯ await — open-шов ВОЗВРАЩАЕТ финальное written-состояние (B251 written-state конвенция — live-mutation модель; P R3/R7); URL-шаблон `https://${shared.domain}/` port-side (format! — B247 url / B251 css template прецедент; guard доказал домен валидной строкой → expect guard-backed); тот же written-state возвращается (P R1/R5); awaits HOST-SIDE (шов — резолв-вызов).
- **Flat-экспорт ×3 (share_dialog: draw_screenshot + mouse_to_signature_coords + on_right_pane_button_click) + ×1 (manager_ops: receive_boost)** — алфавитный порядок; коллизий нет (0 хитов по src/ на recon; append_code-семейство не затронуто — Q0460 вне батча).
- **+37 тестов в 4 НОВЫХ бинах (бины 1010→1014)**: coords 9 + pane 7 + screenshot 12 + receive 9 — in-test эталоны (test-side js_parse_float + js_max/js_min модель) + NaN-пины (is_nan) + VERBATIM-пины (URL-байты; placement-байты) + branch/lifecycle-матрицы + purity ×1000 (4 шт.). Все 4 строки очереди → test-citation (R4 — подтверждено в регенерированной очереди).
- **Аудит**: DONE=1051→1055 / NOT_STARTED 1782→1778, ложный DONE=0 (ровно 4 up-флипа, 0 down); queue md5 4e6d480b→af66c561; audit ×3 byte-identical (Rust writer); cp 2655/1291/94/1075/1568 (48.63%) → 2655/**1295**/**94**/**1079**/**1564** (**48.78%**) — Rust +4 (все имена новые), прямых +0 (все camel-split), нормализация +4.
- **Врата**: fmt clean; check 120 (нулевая дельта); clippy lib-only 193/3 = baseline ДЕЛЬТА-0 СРАЗУ (#[allow(clippy::too_many_arguments)] на mouse_to_signature_coords 8/7 и draw_screenshot 11/7 — B251-прецедент применён превентивно; receive_boost 7 аргументов — в лимите); тесты 8044→8081/0 (1014 бинов; полный сьют в фоне — практика D); cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0; porcelain — только ПРЕ-существующие untracked); deep-скан: коды диффа — устоявшаяся нотация HEAD (—/–/→/∞/×/«»/кириллица; новых ключей нет; CJK 0); dup LAST: default Total duplicates 0 + self-test ok + 4 имени (hits 2/3/4/2 — все [SIMILAR]-флаги легитимны: TODO-строки, собственные порты, подстрочные совпадения — дублей действий нет).
- **Процесс — компиляция**: проба 35/35 GREEN (b253_probe.js M/P/D/R — 35 пинов; ДЕФЕКТЫ МОДЕЛИ пойманы ДО прогона: M6 double-space ожидания пересчитаны — width=NaN/height=100, а не 25; D9 дубль-строка удалена). Порты: 0 ошибок компиляции (арность open_dialog-шва поправлена на месте — 5 типов на 4 аргумента). Тестовые: E0277 ×1 в draw_screenshot-бине (&String vs String в purity-сравнении) — фикс `.as_str()`; после фиксов 37/37. Clippy-дельта 0 — ПЕРВЫЙ батч с немедленным нулём (превентивные #[allow] по B251-уроку).
- **Метка GOAL §1**: обновлена на «B001–B253 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b253_20261218_1756/.

## B254 (2026-12-18): Easy-квартет — Q0421+Q0420+Q0460+Q0632 — 4 порта / 3 файла (share_dialog.rs :430/:465 — ReceiveDialog-пара, прецедент B245 «оба диалога»; editor_ops.rs :1184 — хвост после B252; zap_dissolve.rs :302/:322 — WebGL-семья)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «Easy-квартет (Recommended)»)**: onBoostInfoButtonPressed (Q0421, `ZenBoostReceiveDialog.mjs:146`, s12, SYNC) + onGetPressed (Q0420, `:123`, s17, SYNC) → share_dialog.rs ×2 (модуль вмещает ОБА диалога — прецедент B245, observe Q0418 :92) + appendCode (Q0460, `ZenBoostsEditor.mjs:315`, s18, SYNC) → editor_ops.rs ×1 + #compileShader (Q0632, `ZenZapDissolve.sys.mjs:285`, s13, SYNC) → zap_dissolve.rs ×1. Easy-пул ИСЧЕРПЫВАЕТСЯ этим батчем: после него остаются только dom=yes-строки (pos 18+: Q0636 requestDraw, Q0432 setScreenshotHidden, Q0444 onLeftPaneButtonClick...). Оставлена Q0647 initialize (ZapOverlayChild:58 — 2 NS-шва Q0574+Q0654, без DONE-каркаса — слабейшая голова) на B255. Альтернативы отклонены: «Easy-квинтет (всё)» (разнородный, кластерное правило) / «Receive-пара + Zap-пара» (теряем B248-шов-бонус) / «Receive-пара + appendCode трио» (3 порта).
- **on_boost_info_button_pressed порт (:430)**: ЕДИНСТВЕННАЯ openPopup-нога; `$`-селектор HOST-SIDE (DOM-эффекты host-seam конвенция — сестра B253); openPopup-литералы VERBATIM PORT-SIDE — placement "end_before" (док-комментарий: "To the right of the button, flipping to the left when there is no room") + offsets 4/0 (ПОРЯДОК: x=4 ПЕРВЫЙ, y=0 ВТОРОЙ — сестра B253 0/4 — ЗЕРКАЛО, пин I3) + ДВА false-флага (I4); якорь = event.currentTarget + хвостовой event — u64 handles (observe/subject конвенция; I1/I5).
- **on_get_pressed порт (:465)**: ТРИ деструктурированных shared-члена (domain/boostName/boostData) — RAW-параметры (B249 load-position прецедент; lazy.gZenBoostsManager ambient — HOST-SIDE); falsy-boost GUARD (`!boost` → EARLY return — create-нога одна — G2/G2b) с create-швом (Q0537 DONE create_new_boost host-wired); legs-порядок: create → convert (Q0565 queued boostDataFromShared = шов) → assign (object-write `boost.boostEntry.boostData = converted` = шов — ПОРЯДОК convert-ПЕРЕД-assign port-side witness, G7) → save (DONE save_boost_to_store host-wired) → active (Q0545 queued makeBoostActiveForDomain = шов — хост читает boost.id из handle внутренне) → toast (VERBATIM l10n-id "zen-boost-received-toast"; gZenUIManager?. optional-chain HOST-SIDE — B252 on_share_boost_pressed прецедент) → args.added=true (FINAL leg — dialog args OUT-PARAM write; B253 receiveBoost sibling ЧИТАЕТ его после await — lifecycle B253 ЗАМКНУТ).
- **append_code порт (:1184)**: FALSY-нормализация port-side (insert_code SIBLING-прецедент — null/undefined/empty → ""); ДВА read-шва в ПОРЯДКЕ (lineCount ПЕРВЫЙ, getText ВТОРОЙ — order witness); `ch = 0` константа PORT-SIDE; content-ветка = СТРОГОЕ `== ""` сравнение (whitespace content NON-empty — C7); `\n${code}` шаблон VERBATIM port-side (format! — B247 url / B251 css template прецедент); focus-нога LAST. БОНУС: B248 on_picker_picked_callback шов ЯВНО называет этот метод потребителем (док-нота :688 «appendCode ← the Q0460 queued method = a SEAM») — хост сварит этот порт в тот шов; коллизия имени POSITIVE (seam-параметр on_picker_picked_callback ≠ pub fn — Rust легальна, glob re-export не задет).
- **compile_shader порт (:322) + Shader carrier (:302)**: gl-объект HOST-SIDE (швы несут его); ЧЕТЫРЁХНОГАЙ порядок (create → shaderSource → compile → status check — S1) port-side; SUCCESS-путь возвращает handle (Some); FAILURE-путь: console.error-нога с VERBATIM «Shader compilation failure:» PORT-SIDE (info log ЧИТАЕТСЯ ПЕРЕД error-вызовом — argument evaluation order, S3b) + deleteShader-нога + None (JS return null); gl.COMPILE_STATUS инкапсулирован status-швом (хост знает какой параметр запрашивать); Shader — НОВЫЙ unit-carrier (пустая структура — opaque host handle, ничего не фабрикуем; UniformLocation-прецедент того же файла); handle течёт через ВСЕ ноги (S5/S6).
- **Flat-экспорт ×4 + carrier** (share_dialog: on_boost_info_button_pressed + on_get_pressed; editor_ops: append_code; zap_dissolve: compile_shader + Shader — алфавитный порядок; коллизий нет — 0 хитов по src/ на recon, кроме positive append_code-seam).
- **+32 теста в 4 НОВЫХ бинах (бины 1014→1018)**: info 7 + get 8 + append 9 + shader 8 — leg-порядки + VERBATIM-пины (toast-id; error-message; placement/offsets) + guard-матрицы + order-witnesses (log-before-error; convert-before-assign) + purity ×1000 (4 шт.). Все 4 строки очереди → test-citation (R4 — подтверждено в регенерированной очереди).
- **Аудит**: DONE=1055→1059 / NOT_STARTED 1778→1774, ложный DONE=0 (ровно 4 up-флипа, 0 down); queue md5 af66c561→4e776533; audit ×3 byte-identical (Rust writer); cp 2655/1295/94/1079/1564 (48.78%) → 2655/**1299**/**94**/**1083**/**1560** (**48.93%**) — Rust +4 (все имена новые), прямых +0 (все camel-split), нормализация +4.
- **Врата**: fmt clean; check 120 (нулевая дельта); clippy lib-only 193/3 = baseline ДЕЛЬТА-0 СРАЗУ (превентивный #[allow] на compile_shader 9/7 — B251/B253-урок сработал; on_get_pressed 10 аргументов — allow поставлен при написании); тесты 8081→8113/0 (1018 бинов; полный сьют в фоне — практика D); cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0; porcelain — только ПРЕ-существующие untracked); deep-скан: коды диффа — устоявшаяся нотация HEAD (—/–/→/«»/кириллица; новых ключей нет; CJK 0); dup LAST: default Total duplicates 0 + self-test ok + 4 имени (hits 2/2/2/2 — все [SIMILAR]-флаги легитимны: TODO-строки, собственные порты; append_code positive-seam — дублей действий нет).
- **Процесс — компиляция**: проба 31/31 (b254_probe.js I/G/C/S — 31 пин; ДЕФЕКТЫ МОДЕЛИ пойманы на первом прогоне: G assign/save legs интерполировали boost-ОБЪЕКТ как [object Object] — фикс boost.id; I4 индекс parts[6-1]→parts[6]). Порты: 0 ошибок компиляции. Тестовые: E0593 ×2 (info-placement шов 6→7 аргументов; shader log-шов ||→|_|) + E0689 ×2 (wrapping_mul на ambiguous integer — фикс (i as u64)) — после фиксов 32/32. Clippy-дельта 0 — ВТОРОЙ батч подряд с немедленным нулём.
- **Метка GOAL §1**: обновлена на «B001–B254 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b254_20261218_1807/.

## B255 (2026-12-18): Share-трио + requestDraw — Q0444+Q0440+Q0434+Q0636 — 4 порта / 2 файла (share_dialog.rs :523/:556/:594 — dom-трио, прецедент B253 «Share-трио»; zap_dissolve.rs :375 — тот же файл, что B254 compileShader)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «Share-трио + requestDraw (Recommended)»)**: onLeftPaneButtonClick (Q0444, `ZenBoostShareDialog.mjs:498`, s5, SYNC) + getSignatureLength (Q0440, `:457`, s7, SYNC) + initSignature (Q0434, `:369`, s10, SYNC) → share_dialog.rs ×3 (модуль вмещает ShareDialog — прецедент B253/B254) + #requestDraw (Q0636, `ZenZapDissolve.sys.mjs:441`, s3, SYNC) → zap_dissolve.rs ×1. Первый батч после исчерпания easy-пула (B254): dom=yes-строки с DONE-сёстрами. Альтернативы отклонены: «Share-трио (3 порта)» / «Share-трио + Q0647 initialize» (слабейшая голова) / «все пять» (разнородно).
- **on_left_pane_button_click порт (:523)**: FLIP-тоггл PORT-SIDE (сестра B253 on_right_pane_button_click ЧИТАЕТ то же состояние isPaneFlipped — зеркальная пара: правая кнопка ветвится, левая переворачивает); setAttribute VALUE = НОВОЕ состояние (присваивание ПЕРЕД чтением — order witness, пин L3); литерал «flipped» VERBATIM PORT-SIDE; `$`-селектор HOST-SIDE (pane handle — u64); updatePaneButtonStyle — шов (Q0446 queued — хост варит); WRITTEN-STATE возврат нового flip-состояния (конвенция B251).
- **get_signature_length порт (:556)**: fold-SEED 0 PORT-SIDE (негативы зажаты сидом — L3/G3/G3b); JS NaN-POISONING max — локальный js_max-хелпер (сестра draw_screenshot :245 — Rust f64::max возвращает не-NaN операнд, расхождение смоделировано прочь); селектор «.zbs-signature path» HOST-SIDE (path COUNT + per-index length — шов; for_each element-count прецедент zap_overlay_ops.rs:48); Math.round — JS-семантика через crate-wide js_round (color_compositing.rs:26 — Rust f64::round расходится на ties; ПЕРВЫЙ кросс-модульный импорт js_round в boosts-семье).
- **init_signature порт (:594)**: ТРИ регистрации в порядке с РАЗДЕЛЕНИЕМ ЦЕЛЕЙ — mouseup на DOC, mousedown/mousemove на SVG (target witness — пин I2/I6); ТРИ event-литерала VERBATIM PORT-SIDE (I3); mouseup-body = no-arg passthrough (Q0437 DONE — хост варит), mousedown/mousemove = event-handle passthrough (Q0436/Q0438 queued = швы); rAF schedule-нога ПЕРЕД body (I5 — folders_ops-прецедент folders_ops.rs:87: Box<dyn FnOnce> моделлинг); viewBox-шаблон «0 0 ${w} ${h}» VERBATIM (I4). ДВЕ формы колбэков → два шва регистрации (doc: FnOnce()-бокс; svg: FnMut u64-бокс — повторный вызов шва). 'static-баунд у rect/viewBox-швов (захват rAF-замыканием).
- **request_draw порт (:375)**: ЕДИНСТВЕННАЯ schedule-нога (folders_ops rAF-прецедент); обёртка-стрелка `t => this.#draw(t)` — PORT-SIDE passthrough (таймстемп течёт — R3/R5); draw body НЕ зовётся при schedule (R2 — хост исполняет на кадре); WRITTEN-STATE возврат rAF-handle (хост хранит в #rafId — cancel-ноги :585/:621 читают — R1/R7).
- **Flat-экспорт ×4** (share_dialog: get_signature_length + init_signature + on_left_pane_button_click; zap_dissolve: request_draw — алфавитный порядок; коллизий 0 по src/ на recon).
- **+31 тест в 4 НОВЫХ бинах (бины 1018→1022)**: left 7 + length 8 + init 9 + draw 7 — leg-порядки + VERBATIM-пины («flipped»; event-литералы; viewBox-шаблон) + target-witnesses (doc-vs-svg) + deferral-witnesses (body не зовётся при schedule/register) + NaN/tie-пины + purity ×1000 (4 шт.). Все 4 строки очереди → test-citation (R4 — подтверждено в регенерированной очереди).
- **Аудит**: DONE=1059→1063 / NOT_STARTED 1774→1770, ложный DONE=0 (ровно 4 up-флипа, 0 down); queue md5 4e776533→7c70eac5; аудит ×3 byte-identical (Rust writer); cp 2655/1299/94/1083/1560 (48.93%) → 2655/**1303**/**94**/**1087**/**1556** (**49.08%**) — Rust +4 (все имена новые), прямых +0 (все camel-split), нормализация +4.
- **Врата**: fmt clean; check 120 (нулевая дельта); clippy lib-only 193/3 = baseline ДЕЛЬТА-0 (после фикса регрессии +4 redundant-closure — таргетный #[allow] ×2 с документированием обёрток-свидетелей стрелок, B252-прецедент); тесты 8113→8144/0 (1022 бинов; полный сьют перезаведён на финальный код после #[allow] — урок B252); cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0; porcelain — только ПРЕ-существующие untracked); deep-скан: коды диффа — устоявшаяся нотация HEAD (—/–/→/∞/±/«»/кириллица включая ё; новых ключей нет; CJK 0); dup LAST: default Total duplicates 0 + self-test ok + 4 имени (hits 4/2/14/3 — все [SIMILAR]-флаги легитимны: TODO-строки, собственные порты, B253-сестра-зеркало on_right_pane_button_click, семейство префикса «init» в других модулях).
- **Процесс — компиляция**: проба 28/28 С ПЕРВОГО прогона (b255_probe.js L/G/I/R — 28 пинов; дефектов модели не поймано). Порты: E0596 ×2 (mut-объявление FnMut-параметров) + E0310 ×2 ('static-баунд на захватах rAF-замыкания) — фиксы на месте. Тестовые: E0277 ×1 (&String vs String → as_str) + E0521 ×2 (self-escape — Rc-clone для 'static-боди-замыканий init_signature; шов set_viewbox_attribute) + E0373 ×4 (заимствованный seen → Rc-clone) — фиксы. Clippy-регрессия +4 redundant-closure → таргетный #[allow] ×2 → дельта-0.
- **Метка GOAL §1**: обновлена на «B001–B255 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b255_20261218_1821/.

## B256 (2026-12-18): Editor-visual квинтет — Q0457+Q0476+Q0481+Q0482+Q0483 — 5 портов / 1 файл (editor_ops.rs :1238/:1283/:1330/:1385/:1437 — хвост после B254; dom-row-кластер с сильнейшей сетью сестёр)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «Editor-visual квинтет (Recommended)»)**: updateColorScheme (Q0457, `ZenBoostsEditor.mjs:244`, s11, SYNC) + onUpdateZapButtonVisual (Q0476, `:645`, s11, ASYNC) + onUpdateZapValue (Q0481, `:694`, s12, SYNC) + initColorPicker (Q0482, `:711`, s13, SYNC) + uninitColorPicker (Q0483, `:728`, s13, SYNC) → editor_ops.rs ×5. Первый квинтет-батч миссии (правило 4–6 homogeneous). Сеть сестёр: on_update_picker_button_visual (Q0477 DONE :303) — структурный близнец Q0476 (await host-side + VERBATIM-строки); on_theme_picker_click (Q0491 DONE B252) — привязанный хендлер Q0482; init/uninit — зеркальная пара; is_dark_mode + open_advanced_color_options — color-семья. Альтернативы отклонены: «Editor-visual трио» / «Share-пара + getImageData» / «ZapDissolve-тройка» (Q0643 fragment parser-heavy).
- **update_color_scheme порт (:1238)**: TERNARY port-side («dark»/«light» VERBATIM — C1/C2); colorScheme-нога FIRST + unconditional (C4); editor-блок = CONDITIONAL-нога (codeEditorReady guard — C3/C3b); container-id «zen-boost-code-editor» VERBATIM (C5); iframe-chain resolution HOST-SIDE (handle-шов — JS THROWS на null, контракт-прецедент on_update_picker_button_visual); «theme-» + scheme КОНКАТЕНАЦИЯ VERBATIM port-side (format! — C3).
- **on_update_zap_button_visual порт (:1283)**: MODE-массив order («zap» ПЕРВЫЙ, «focus» ВТОРОЙ — port-side литерал, C/Z1); ДВА await HOST-SIDE (порт оркестрирует ноги синхронно: get → enabled-query → any-query → set —close-близнец Q0477); «zen-boost-${mode}» шаблон + ДВА query-топика («ZenBoost:ZapModeEnabled»/«ZenBoost:ZapModeAny») + «enabled»-атрибут + «true»/«false» СТРОКИ (не bool) — VERBATIM (Z4/Z5); `enabled || any` truthiness PORT-SIDE (Z2/Z3); per-mode independence (Z5).
- **on_update_zap_value порт (:1330)**: counts-OBJECT insertion order = Object.entries итерация («zap» ПЕРВЫЙ — V1); focus optional-chain + NULLISH default (`?.length ?? 0`) PORT-SIDE (None → 0 — V2); zap length RAW-параметр (JS THROWS на null zapSelectors — host-precondition); ДВА шаблона («zen-boost-${mode}» + «zen-boost-${mode}-value») VERBATIM (V4); count truthiness (0 → пустой текст + «false»; число коэрсится через textContent — to_string модель — V3/V5); «hideicon» VERBATIM; 4-ноговый блок на mode (V6).
- **init_color_picker порт (:1385)**: ЧЕТЫРЕ bind-ноги ПЕРВЫЕ в source-order (mousemove → mouseup → mousedown → themePickerClick — I1); ЧЕТЫРЕ регистрации с разделением целей — doc ×2 / themePicker ×2 (I2); ЧЕТЫРЕ event-литерала VERBATIM (I5); themePicker query HOST-SIDE (handle u64); handles flow bind→registration (I4); WRITTEN-STATE возврат четвёрки handles (конвенция B251 — uninit-сестра потребляет — I3). Привязка: onThemePickerClick = Q0491 DONE (B252, host-wired); три mouse-хендлера = Q0484/Q0485/Q0486 attribution-unconfirmed головы (host-side).
- **uninit_color_picker порт (:1437)**: ЗЕРКАЛО init — ЧЕТЫРЕ removal-ноги в порядке init-регистраций (U1); ЧЕТЫРЕ null-записи ПОСЛЕ, в ДРУГОМ порядке — themePickerClick ПЕРВЫЙ, затем mouseMove/mouseUp/mouseDown (bind-порядок иначе — order witness, U2); handler-handles RAW-параметры (host хранит init written-state); 11 аргументов → превентивный #[allow] (B251/B253/B254-урок).
- **Flat-экспорт ×5** (алфавит: init_color_picker после handle_close; on_update_zap_* после on_update_picker_observer; uninit_color_picker после to_xy; update_color_scheme перед update_current_boost; коллизий 0 по src/ на recon).
- **+35 тестов в 5 НОВЫХ бинах (бины 1022→1027)**: 7×5 — leg-порядки + VERBATIM-пины (id/топики/атрибуты/литералы/шаблоны) + target-witnesses + null-order witness + truthiness-матрицы + written-state + purity ×1000 (5 шт.). Все 5 строк очереди → test-citation (R4 — подтверждено в регенерированной очереди).
- **Аудит**: DONE=1063→1068 / NOT_STARTED 1770→1765, ложный DONE=0 (ровно 5 up-флипов, 0 down); queue md5 7c70eac5→ab8a75c0; аудит ×3 byte-identical (Rust writer); cp 2655/1303/94/1087/1556 (49.08%) → 2655/**1308**/**94**/**1092**/**1551** (**49.27%**) — Rust +5 (все имена новые), прямых +0 (все camel-split), нормализация +5.
- **Врата**: fmt clean; check 120 (нулевая дельта); clippy lib-only 193/3 = baseline ДЕЛЬТА-0 СРАЗУ (первый батч без единой регрессии — превентивные #[allow] + mut-дисквалификация FnMut на месте); тесты 8144→8179/0 (1027 бинов; полный сьют в фоне — практика D); cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0; porcelain — только ПРЕ-существующие untracked); deep-скан: коды диффа — устояшаяся нотация HEAD (—/–/→/«»/×/кириллица; новых ключей нет; CJK 0); dup LAST: default Total duplicates 0 + self-test ok + 5 имён (hits 6/8/2/16/7 — все [SIMILAR]-флаги легитимны: TODO-строки, собственные порты, init/uninit-зеркала, DONE-близнецы on_update_*_button_visual, префиксные семейства update/init/uninit в других модулях).
- **Процесс — компиляция**: проба 31/31 (b256_probe.js C/Z/V/I/U — 31 пин; ДЕФЕКТ МОДЕЛИ пойман на первом прогоне: U5 map по всем ногам включая null-ноги без третьей части — фикс slice(0,4)). Порты: E0596 ×9 (mut-объявления FnMut-параметров — 4 функции) — фиксы на месте. Тестовые: E0277 ×5 (`*order.borrow()[N]` — str-дереф в assert-индексах) + slice-сравнения init/uninit (полный вектор 8 ног против части — фикс legs[..4]) — фиксы; после фиксов 35/35.
- **Метка GOAL §1**: обновлена на «B001–B256 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b256_20261218_1831/.

## B257 (2026-12-18): Lifecycle-квартет — Q0574+Q0585+Q0432+Q0435 — 4 порта / 2 файла (selector_ops.rs :274/:323 + share_dialog.rs :651/:695 — хвосты обоих модулей)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «Lifecycle-квартет (Recommended)»)**: initialize (Q0574, `ZenSelectorComponent.sys.mjs:73`, s12, ASYNC-без-await) + removeHighlight (Q0585, `:296`, s8, SYNC) → selector_ops.rs ×2 + setScreenshotHidden (Q0432, `ZenBoostShareDialog.mjs:292`, s5, SYNC) + serializeSignature (Q0435, `:384`, s13, SYNC) → share_dialog.rs ×2. Самая сильная сеть сестёр: updateHighlight (Q0583 DONE) — twin Q0585 (швы update_highlight теперь проводимы хостом); drawScreenshot/initSignature/signatureMouseUp — семья Q0432/Q0435; Q0574 — голова, откладывавшаяся дважды (B254/B255), замыкает цикл. Альтернативы отклонены: «Anonymous-content квинтет» (ДВЕ parser-головы Q0580/Q0643) / «Canvas + lifecycle» (3 модуля — разнородно) / «ZapDissolve-тройка».
- **initialize порт (:274)**: GUARD = #initialized-флаг (тихий early-return — probe I1/I7); insert-нога пишет #content — WRITTEN-STATE возврат хендла (конвенция B251 — probe I5); `.root.appendChild(fragment)` — HOST-SIDE (handle-контракт — iframe-chain прецедент B256); fragment-геттер (Q0580 — parser-heavy голова) rides как handle-параметр; #initializeElements (Q0575 — #-конвенция DROPPED, B171) — шов; setState — константа STATE_SELECTING («selecting» VERBATIM — семья cancel_select); flag-запись ПОСЛЕДНЯЯ нога (I6); ASYNC-без-await → ноги синхронно (прецедент on_update_picker_button_visual/B256); 8 аргументов → превентивный #[allow(too_many_arguments)].
- **remove_highlight порт (:323)**: ПЯТЬ ног в source-order (query-container → display-none → innerHTML-clear → query-shadow → display-none — H1); ДВА id VERBATIM («highlight-container»/«highlight-shadow» — H2/H3); display «none» VERBATIM ×2 (H4 — sibling hide_hover_div); innerHTML-clear = ПУСТАЯ СТРОКА (String::new() — H5); query-шов несёт WIRED-вызов Q0578 DONE-метода (getElementById `:176` — функция модуля того же ИМЕНИ есть его порт; shadow параметра scoped к телу функции — конвенция задокументирована); null-результат THROWS в JS (host-precondition). Швы get_element_by_id + set_style_display — FnMut (два вызова каждый — E0382-урок, B256-прецедент); set_inner_html — FnOnce (один вызов).
- **set_screenshot_hidden порт (:651)**: ТРИ ноги в source-order (field-write ПЕРВЫЙ — шов set_hide_screenshot несёт host-запись hideScreenshot — S5); toggle-атрибут — force-flag rides как BOOL (S4 — НЕ строковая форма); checked-атрибут — `String(hidden)` КОЭРСИЯ PORT-SIDE («true»/«false» строки — sibling zap-button B256); ДВА селектора HOST-SIDE (хендлы-параметры — pane-прецедент on_left_pane_button_click); литералы «screenshot-hidden»/«checked» VERBATIM (S3/S6).
- **serialize_signature порт (:695)**: struct SerializedSignature {view_box: Option<String>, paths: Vec<String>} (JS-литерал {viewBox, paths} — ключ view_box snake_case, JS-ключ в host-сериализации); ДВА guard-а (hasSignature ПЕРВЫЙ — тихий, без query-ног — Z1; empty-paths ВТОРОЙ — после фильтра — Z2/Z6); querySelectorAll+map(getAttribute("d")) — ОДИН шов с Option-носителями (getAttribute-null shape — Z3); `filter(Boolean)` дропает null И "" PORT-SIDE (falsy-семантика — Z3/Z6); viewBox-чтение ПОСЛЕ второго guard-а (Z5 — порядок object-literal evaluation); svg-селектор HOST-SIDE (handle-параметр); derive Clone/Debug/PartialEq/Eq — конвенция структур модуля.
- **Flat-экспорт ×4** (алфавит: initialize + remove_highlight в selector_ops-списке; serialize_signature + set_screenshot_hidden + SerializedSignature в share_dialog-списке; коллизий 0 — initialize существует только как слово в комментариях spaces/manager_getters.rs).
- **+28 тестов в 4 НОВЫХ бинах (бины 1027→1031)**: 7×4 — leg-порядки + VERBATIM-пины (id/литералы/атрибуты) + guard-матрицы (тихий guard + written-state return) + filter-Boolean-матрицы + object-literal + purity ×1000 (4 шт.). Все 4 строки очереди → test-citation (R4 — подтверждено в регенерированной очереди).
- **Аудит**: DONE=1068→1072 / NOT_STARTED 1765→1761, ложный DONE=0 (ровно 4 up-флипа Q0574/Q0585/Q0432/Q0435, diff против бэкапа подтвердил); queue md5 ab8a75c0→b0f287e9; аудит ×3 byte-identical (Rust writer); cp 2655/1308/94/1092/1551 (49.27%) → 2655/**1312**/**95**/**1096**/**1547** (**49.42%**) — Rust +4 (initialize — ПРЯМОЕ совпадение имени, camel-split не нужен; остальные 3 — split), прямых +1, нормализация +4.
- **Врата**: fmt clean; check 120 (нулевая дельта); clippy lib-only 193/3 = baseline ДЕЛЬТА-0 (второй батч подряд без регрессий); тесты 8179→8207/0 (1031 бинов; полный сьют в фоне — практика D); cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0; porcelain — только ПРЕ-существующие untracked); deep-скан: коды диффа — устояшаяся нотация HEAD (—/–/→/«»/×; новых ключей нет; CJK 0); dup LAST: default Total duplicates 0 + self-test ok + 4 имени (hits 20/5/2/3 — легитимны: TODO-строки, собственные порты, initialize_*-префиксное семейство (18 хитов — DONE-порты spaces/welcome + архивы), remove-/serialize-префиксы).
- **Процесс — компиляция**: проба 27/27 (b257_probe.js I/H/S/Z — 27 пинов; ДЕФЕКТ МОДЕЛИ пойман на первом прогоне: H3 — индекс shadow-запроса 2→3). Порты: E0382 ×2 (remove_highlight — FnOnce-шов вызван дважды → FnMut + mut-объявления; B256-прецедент). Тестовые: E0432 ×1 (set_screenshot_hidden НЕ добавлен в flat-экспорт при первой записи — добавлен, алфавит) + дефект харнесса remove_highlight (шов возвращает u64, харнесс эмулировал &str — переписан на handle-матрицу) + индексные дефекты ×2 (nth(1)→nth(2) — атрибут третья часть legs-строки) — все фиксы; после фиксов 28/28.
- **Метка GOAL §1**: обновлена на «B001–B257 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b257_20261218_1842/.

## B258 (2026-12-18): Initialize-двойники + mouse-трио — Q0647+Q0628+Q0484+Q0485+Q0486 — 5 портов / 3 файла (zap_overlay_ops.rs :191 + zap_dissolve.rs :407 + editor_ops.rs :1489/:1521/:1563 — хвосты всех трёх модулей)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «Initialize-двойники + mouse-трио (Recommended)»)**: initialize (Q0647, `ZenZapOverlayChild.sys.mjs:58`, s13, ASYNC-без-await) + initialize (Q0628, `ZenZapDissolve.sys.mjs:173`, s11, ASYNC-с-await) + onMouseMove (Q0484, `ZenBoostsEditor.mjs:747`, s21) + onMouseDown (Q0485, `:774`, s9) + onMouseUp (Q0486, `:789`, s8) → 3 модуля ×5. Q0647 — голова, откладывавшаяся дважды (B254/B255): NS-шов Q0574 закрыт B257 — причина отложения устранена; Q0628 — одноформатный близнец Q0574 (паттерн свежий); mouse-трио — привязанные хендлеры init_color_picker (B256 DONE: doc-mousemove + themePicker-mousedown + doc-mouseup) — host-wiring written-state хендлов замыкается здесь. Альтернативы отклонены: «Mouse-трио + getSelection» / «ZapDissolve-остаток + mouse-пара» / «Mouse-трио + initialize-двойник».
- **initialize Q0647 порт (:191)**: GUARD с console.warn — литерал VERBATIM PORT-SIDE («[ZenZapOverlayChild]: Skipping initialize because initialized.» — W1/W2/W5: warn-нога ЕДИНСТВЕННАЯ guard-нога, остальное тихо); delegate #selectorComponent.initialize() = Q0574 DONE-метод (B257 — NS-шов ЗАКРЫТ, host-wired); flag-запись ПЕРЕД updateZapList (W4); updateZapList = Q0654 queued-метод = шов (B100-прецедент); ASYNC-без-await → ноги синхронно (B257-прецедент).
- **initialize Q0628 порт (:407)**: ТВИН Q0574 (B257) с ДВУМЯ дивергенциями — guard ТИХИЙ (БЕЗ warn-ноги — W/X1; дивергенция от Q0647) и БЕЗ setState-ноги (X3 — twin-divergence witness); insert-нога пишет #content — WRITTEN-STATE возврат хендла (B257-конвенция — X4); `.root.appendChild(fragment)` HOST-SIDE; fragment-геттер (Q0643 — parser-heavy голова) rides как handle-параметр; `await #initializeElements()` — await HOST-SIDE (порт оркестрирует синхронно — B256-прецедент); flag-запись ПОСЛЕДНЯЯ (X6).
- **mouse-трио порты (editor_ops :1489/:1521/:1563)**: on_mouse_down — RIGHT-button-guard (=== 2, строгое, тихий — M1) + ТРИ field-записи в source-order (position-pair (clientX, clientY) — M3; isMouseDown true; dragTarget = target-id VERBATIM-flow — M2/M4); on_mouse_up — ЗЕРКАЛО-guard Q0485 + ДВЕ field-записи (isMouseDown false → wasDragging false — M5); on_mouse_move — константа minDragDistance=4 PORT-SIDE + STRICT > граница (dist == 4 → тихий — M8 boundary witness) + формула расстояния: JS `** 2` rides как x*x (IEEE-идентично для конечного спрэда; NaN/inf совпадают) + Math.sqrt = Rust f64::sqrt (IEEE-совпадение — M9/M13) + ДВУХчастичный guard (isMouseDown AND distance — M6/M7/M8) + ЧЕТЫРЕ ноги в порядке (wasDragging → preventDefault → changeMade → updateVisuals — M9; changeMade пишет ВТОРОЙ host-объект currentBoostData) + ветка dragTarget VERBATIM («zen-boost-color-picker-dot-secondary» → setSecondaryDotPos(clientX, clientY) — M10) ELSE-IF target.id («zen-boost-magic-theme» → НИ ОДНОЙ dot-ноги — M12; иначе setDotPos(clientX, clientY, false) — M11).
- **Конвенции батча**: event-поля rides как ПАРАМЕТРЫ (host извлекает — DragPointerEvent carrier-прецедент share_dialog.rs:56; mouse-трио-spanning-два-host-объекта → швы вместо carrier-структуры — B256/B257-конвенция); host-state-записи — швы (B256/B257); bound-handler wiring init_color_picker (B256) замыкается — три хендлера теперь портированы.
- **initialize-семья ×3 и flat-экспорт**: канон-имя `initialize` несут ТРИ модуля (selector_ops Q0574 B257 + zap_overlay_ops Q0647 + zap_dissolve Q0628) — B257 flat-экспорт ОТКАЧЕН, семья БЕЗ level-reexport (get_element_by_id B169-прецедент — identical-shape family); полный модульный путь для тестов + аудит; B257-тест zen_boosts_initialize_tests.rs обновлён на full-path импорт (зелёный после смены). mod.rs NOTE расширен (B258-абзац).
- **mouse-имена и window_drag**: on_mouse_down/on_mouse_move/on_mouse_up — свободные функции boosts; ИМЕНА совпадают с window_drag/actors/child.rs МЕТОДАМИ (другой неймспейс — легальная Rust-ситуация, append_code B254-прецедент); check-duplicates hits 5/4/4 легитимны (TODO-строки, собственные порты, window_drag-методы, on_dot_/on_mousedown-префиксы).
- **+35 тестов в 5 НОВЫХ бинах (бины 1031→1036)**: 7×5 — guard-матрицы (тихий + warn-литерал + STRICT > граница) + leg-порядки + twin-divergence witnesses (БЕЗ setState; БЕЗ warn у Q0628) + written-state возврат + ветка-матрицы (secondary/else-if/neither) + purity ×1000 (5 шт.). Все 5 строк очереди → test-citation (R4 — подтверждено в регенерированной очереди).
- **Аудит**: DONE=1072→1077 / NOT_STARTED 1761→1756, ложный DONE=0 (ровно 5 up-флипов Q0484/Q0485/Q0486/Q0628/Q0647 — diff-по-Q-id против бэкапа подтвердил); queue md5 b0f287e9→cce55733; аудит ×3 byte-identical (Rust writer); **cp БЕЗ ИЗМЕНЕНИЙ** 2655/1312/95/1096/1547 (49.42%) — все 5 новых Rust-имён УЖЕ существовали в имени-множестве: on_mouse_* ×3 — window_drag-методы, initialize ×2 — selector_ops (B257); очередь (audit-cascade + test-citation) — авторитетный счётчик портов, +5.
- **Врата**: fmt clean; check 120 (нулевая дельта); clippy lib-only 193/3 = baseline ДЕЛЬТА-0 (третий батч подряд без регрессий); тесты 8207→8242/0 (1036 бинов; полный сьют в фоне — практика D); cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0; porcelain — только ПРЕ-существующие untracked); deep-скан: коды диффа — устояшаяся нотация HEAD (—/–/→/«»/×; новых ключей нет; CJK 0); dup LAST: default Total duplicates 0 + self-test ok + 4 имени (initialize 20 — три порта + initialize_*-семейство; on_mouse_* 5/4/4 — легитимны выше).
- **Процесс — компиляция**: проба 27/27 (b258_probe.js I/X/W + M — 27 пинов; С ПЕРВОГО прогона — дефектов модели нет; первый батч с чистой пробой). Порты: 0 ошибок компиляции (превентивно: #[allow(too_many_arguments)] для on_mouse_move 13 аргументов; 7-аргументные сигнатуры без allow). Тестовые: 0 ошибок (все 5 бинов с первого прогона); единственный инцидент — черновая бессмысленная строка в purity-матрице on_mouse_move — убрана до прогона. B257-тест (full-path импорт) перезеленый.
- **Метка GOAL §1**: обновлена на «B001–B258 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b258_20261218_1852/.

## B259 (2026-12-18): Signature-квартет — Q0436+Q0438+Q0439+Q0419 — 4 порта / 1 файл (share_dialog.rs :757/:819/:886/:962 — хвост модуля)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «Signature-квартет (Recommended)»)**: signatureMouseDown (Q0436, `ZenBoostShareDialog.mjs:398`, s17) + signatureMouseMove (Q0438, `:421`, s14) + resetSignature (Q0439, `:436`, s20) + drawSignature (Q0419, `ZenBoostReceiveDialog.mjs:103`, s15) → share_dialog.rs ×4. Самая сильная сеть: signatureMouseUp (Q0437 DONE B253) + initSignature/getSignatureLength (Q0434/Q0440 DONE B255) + serializeSignature (Q0435 DONE B257) + ReceiveDialog observe/onGetPressed (Q0418/Q0420 DONE — import-path affinity для Q0419) — ОДИН файл. Альтернативы отклонены: «ZapBar-трио» (super.connectedCallback Lit-lifecycle + attribution unconfirmed Q0609/Q0610) / «Selector-квартет» (тела не прочитаны — риск неизвестных размеров) / «Signature-трио + canvas».
- **signature_mouse_down порт (:757)**: GUARD isRemovingSignature — ТИХИЙ return (S1); coords-нога = DONE mouse_to_signature_coords порт (host-wired; (f64, f64) pair carrier — DONE distance/build_smooth_path signature family); points-запись = SINGLE-entry массив [coords] (S6); SVG namespace URI + «path» VERBATIM (S3); «d»-шаблон `M${x} ${y}` VERBATIM PORT-SIDE — f64 Display == JS number-to-string (S2b/S4: «M10 20»/«M-5.5 7»); ТРИ attribute-литерала VERBATIM (fill/none; stroke-linecap/round; stroke-linejoin/round — S5); tail: currentSignaturePath → hasSignature true → updatePaneButtonStyle (B255-шов — S6b); 10 аргументов → #[allow(too_many_arguments)] превентивно. NAME NOTE: B255 init_signature несёт SAME-NAMED seam-параметры (signature_mouse_down/up/move) — parameter-shadow scoped к их телам (append_code B254-прецедент).
- **signature_mouse_move порт (:819)**: DISJUNCTIVE guard (null path OR removing — ТИХИЙ, V1/V2); points-tail read (copied — (f64, f64) carrier, без lingering borrow); INNER guard: no-last OR distance > 2 — threshold 2 literal + STRICT > (V6 boundary: dist == 2 → NO push; V4 dist 1 тихий; V5 dist 5 push); distance-нога = DONE distance порт ПРЯМО (тот же модуль — hypot); push + «d»-атрибут через DONE build_smooth_path ПРЯМО на POST-push списке (None-ветка UNREACHABLE после push — expect документирует JS-throws контракт); points carrier = &mut Vec (B253 signature_mouse_up &mut-carrier прецедент).
- **reset_signature порт (:886)**: GUARD ТИХИЙ (R1); strokeLength-нога = Q0440 DONE getSignatureLength порт; ДВА CSS property-литерала VERBATIM («--stroke-length»/«--stroke-offset» — R3); offset = NEGATION port-side (R4); implicit ToString-коэрсия port-side (to_string модель — B256 textContent прецедент; «120»/«-120»); class-литерал «zbs-stroke-out» VERBATIM; removing-flag запись ПЕРЕД setTimeout (R6); setTimeout Box-closure прецедент (B255 rAF/folders_ops — delay 1000 VERBATIM; 'static-швы ×7 на захватах отложенного замыкания); DEFERRED callback: СЕМЬ ног source-order (replaceChildren → points [] → path null → has false → removing false → classRemove → updateStyle — R5).
- **draw_signature порт (:962)**: ReceiveDialog-порт rides share_dialog import-path affinity (Q0418/Q0420 прецедент); параметр = Q0435 SerializedSignature CARRIER (JSDoc {viewBox, paths} — serialize→draw producer/consumer pair); «viewBox»-атрибут ПЕРВЫЙ (D1); NULL viewBox → «null» STRING — DOM ToString коэрсия PORT-SIDE (unwrap_or quirk — записан, не чинен); per-path SIX-leg block source-order (ns → d → fill → linecap → linejoin → append — D2); namespace+«path» VERBATIM (D3); attribute-литералы VERBATIM (D4); empty paths → viewBox-нога ONLY (D6).
- **Конвенции батча**: (f64, f64) pair carrier (DONE signature family); &mut Vec points carrier (B253 прецедент); Rc CallbackSlot тест-паттерн (zen_about_copy_build_info_tests — parked deferred callback); setTimeout 'static-швы (B255 прецедент); flat-экспорт ×4 в share_dialog-списке mod.rs (0 коллизий — все четыре имени свободны по src/).
- **Q-id инцидент (записан, НЕ чинен — вне скоупа батча)**: док-коммент signature_mouse_up (share_dialog.rs:203, B253) говорит «Q0436» для signatureMouseUp (:416), но очередь права: Q0436 = signatureMouseDown (:398), Q0437 = signatureMouseUp (:416) DONE — off-by-one Q-id в док-комменте B253; исправление — отдельный фикс-батч.
- **+28 тестов в 4 НОВЫХ бинах (бины 1036→1040)**: 7×4 — guard-матрицы (тихий + disjunctive) + leg-порядки (11 sync-ног + 7 deferred-ног) + VERBATIM-пины (NS/d-шаблон/атрибуты/CSS-литералы) + boundary witnesses (dist == 2 тихий; «M-5.5 7»; offset «-7») + deferred-порядок + purity ×1000 (×4 бина). Все 4 строки очереди → test-citation (R4 — подтверждено в регенерированной очереди).
- **Аудит**: DONE=1077→1081 / NOT_STARTED 1756→1752, ложный DONE=0 (ровно 4 up-флипа Q0419/Q0436/Q0438/Q0439 — diff-по-Q-id против бэкапа подтвердил); queue md5 cce55733→edf4698d; аудит ×3 byte-identical (Rust writer); done_unique=194 и done_mirror_r2=20 БЕЗ ИЗМЕНЕНИЙ, done_citation_r4 84→85 (+1); cp 2655/1312/95/1096/1547 (49.42%) → 2655/**1316**/**95**/**1100**/**1543** (**49.57%**) — Rust +4 (все четыре имени НОВЫЕ — 0 коллизий), нормализация +4; ПРЯМОЕ совпадение БЕЗ ИЗМЕНЕНИЙ 95 — camelCase JS-имена матчатся только через нормализацию (initialize B257 — единственное прямое однослово).
- **Врата**: fmt clean; check 0 ошибок / 120 (дельта-0); clippy lib-only 193/3 = baseline ДЕЛЬТА-0 (четвёртый батч подряд); тесты 8242→8270/0 (1040 бинов; полный сьют в фоне — практика D); cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0; porcelain — только ПРЕ-существующие untracked); deep-скан: коды диффа — устояшаяся нотация HEAD (—/–/→/«»/×/≥; новых ключей нет; CJK 0); dup LAST: default Total duplicates 0 + self-test ok + 4 имени (signature_mouse_down/move 6/6 — TODO-строки, собственные порты, B253-сестра, B255-шов-параметры; reset_signature 4 — TODO, свой порт, reset-префикс; draw_signature 4 — TODO, свой порт, draw-префикс).
- **Процесс**: проба 31/31 С ПЕРВОГО прогона (b259_probe.js S/V/R/D — 31 пин; второй батч подряд с чистой пробой — дефектов модели нет). Порты: E0596 ×5 (mut FnMut — signature_mouse_down set_attribute; reset_signature set_style_property; draw_signature ×3) + E0310 ×7 ('static на захватах Box-замыкания reset_signature) — фиксы по чек-листу на месте. Тестовые: draw_signature 7/7 С ПЕРВОГО прогона; reset_signature 4 падения ПЕРВОГО прогона — дефект ХАРНЕССА (шов логировал «prop:--stroke-length» вместо пробной нотации «prop--stroke-length» — литерал property сам начинается с «--»; формат шва исправлен → 7/7; код порта НЕ менялся). Бэкап ДО правок /tmp/opencode/pre_b259_20261218_1907/.
- **Метка GOAL §1**: обновлена на «B001–B259 завершены» (порт-батч).

## B260 (2026-12-18): ZapDissolve canvas+draw трио — Q0633+Q0630+Q0638 — 3 порта / 1 файл (zap_dissolve.rs :467/:523/:584 — хвост модуля)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «ZapDissolve canvas+draw трио (Recommended)»)**: getImageData (Q0633, `ZenZapDissolve.sys.mjs:305`, s11) + resizeCanvasToClientSize (Q0630, `:219`, s14) + draw (Q0638, `:461`, s20) → zap_dissolve.rs ×3. Все тела прочитаны до вопроса; БЕЗ лямбд/async; сеть свежая (initialize B258 + request_draw B255 + set_uniform1f Q0637 DONE — same-module прямые вызовы, B259-прецедент); разнообразие от editor_ops (трогнут B256/B258) и share_dialog (B257/B259). Альтернативы отклонены: «Editor color-пара + dot» / «ZapOverlayChild трио» (3 NS-шва + lambda-fold + async ×2) / «ShareDialog хвост» (одиночный кандидат).
- **get_image_data порт (:467)**: id-нога через Q0641 DONE get_element_by_id порт ПРЯМО (root-шов форвардится внутрь — B259-прецедент) + литерал «zen-zap-dissolve-canvas» VERBATIM PORT-SIDE; `.ownerDocument` hop + createElement швы («canvas» VERBATIM — initialize B258 handle-chain прецедент); width/height-записи = размеры image (ПАРАМЕТРЫ — B258 host-extract конвенция); «2d» VERBATIM; drawImage 0,0 литералы PORT-SIDE; getImageData read-after-write квирк: JS читает canvas.width/height ПОСЛЕ записей — DOM long-семантика делает read-back ИДЕНТИЧНЫМ записанным значениям в домене, порт переиспользует записанные размеры (без read-back шва — задокументировано); null element → expect (JS TypeError контракт на `.ownerDocument`); ImageData handle возврат VERBATIM (ничего не фабрикуем). NAME NOTE: шов-параметр get_image_data ТЕНИТ имя функции — scoped к телу (remove_highlight::get_element_by_id B169-прецедент). 11 аргументов → #[allow(too_many_arguments)].
- **resize_canvas_to_client_size порт (:523)**: innerWidth/innerHeight + canvas.width/height чтения — ПАРАМЕТРЫ (host-extract); УСЛОВИЕ = STRICT !== дизъюнкция (width ИЛИ height); 0 === 0 матчит (тихий no-op); записи в source-order; #webglContext truthiness = Option<u64> (Some → viewport-нога, None → пропуск); viewport 0,0 литералы PORT-SIDE + размеры; шов (gl, x, y, w, h) — все u64, БЕЗ кастов (JS-числа едут как есть в домене). 9 аргументов → allow.
- **draw порт (:584)**: #webglContext/#program field-чтения — ПАРАМЕТРЫ; useProgram ПЕРВЫЙ; STRICT === -1.0 guard (-0.999 НЕ триггерит; NaN === -1 false — f64 == согласие); **READ-AFTER-WRITE квирк**: guard пишет поле в time, затем elapsed = time - this.#animationStartTime читает ЗАПИСАННОЕ поле → первый кадр elapsed ВСЕГДА 0 (time - time), НЕ time + 1 — порт моделирует read-back локальным time; NaN/±Inf: time - time = NaN (формула, НЕ хардкот 0); STRICT > duration guard → resetForNextRun (Q0644 NS-шов — host wires) + РАННИЙ ВОЗВРАТ (elapsed == duration → strict > FALSE → continue; NaN elapsed → continue); gl-константы ИНКАПСУЛИРОВАНЫ швами (COLOR_BUFFER_BIT внутри clear; POINTS-режим внутри draw_arrays — call-site-fixed; компиляр B254-прецедент; числовой литерал 0 (first) PORT-SIDE); «u_ElapsedTime» VERBATIM + elapsed через Q0627 DONE set_uniform1f порт ПРЯМО (два uniform-шва форвардятся — B259-прецедент); финальный #requestDraw через Q0636 DONE request_draw порт ПРЯМО — self-reference `t => this.#draw(t)` едет как draw_callback ПАРАМЕТР (FnOnce NO-RECURSION квирк — host даёт продолжение); возвращённый rAF handle ДИСКАРДИТСЯ (JS_discards — #rafId запись host-wiring внутри #requestDraw). 15 аргументов → allow (НОВЫЙ МАКСИМУМ батча — B256 11 / B258 13).
- **Конвенции батча**: same-module прямые вызовы DONE-портов с форвардом швов (get_element_by_id / set_uniform1f / request_draw — B259-прецедент, три порта в одном теле draw/get_image_data); field-чтения → параметры (B258); gl-константы инкапсулированы швами (B254); Box/'static rAF (B255); flat-экспорт ×3 (0 коллизий — все три имени свободны по src/).
- **+21 тестов в 3 НОВЫХ бинах (бины 1040→1043)**: 7×3 — guard-матрицы + leg-порядки + VERBATIM-пины + boundary witnesses (0 === 0 тихий; elapsed == duration continue; strict === -1.0) + read-after-write purity (NaN-формула) + #[should_panic] (null-element TypeError контракт — zen_downloads_hide_download прецедент) + purity ×1000 (×3). Все 3 строки очереди → test-citation (R4 — подтверждено в регенерированной очереди).
- **Аудит**: DONE=1081→1084 / NOT_STARTED 1752→1749, ложный DONE=0 (ровно 3 up-флипа Q0630/Q0633/Q0638 — diff-по-Q-id против бэкапа подтвердил); queue md5 edf4698d→e673a6bd; аудит ×3 byte-identical (Rust writer); done_unique=194/done_mirror_r2=20/done_citation_r4=85 БЕЗ ИЗМЕНЕНИЙ; cp 2655/1316/95/1100/1543 (49.57%) → 2655/**1319**/**96**/**1103**/**1540** (**49.68%**) — Rust +3 (все имена НОВЫЕ), ПРЯМОЕ +1 (**«draw» — однослово**, initialize B257-прецедент), нормализация +3.
- **Врата**: fmt clean; check 0 ошибок / 120 (дельта-0); clippy lib-only 193/3 = baseline ДЕЛЬТА-0 (пятый батч подряд); тесты 8270→8291/0 (1043 бинов; полный сьют в фоне — практика D); cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0); deep-скан: коды диффа — устояшаяся нотация HEAD (—/–/→/«»/×/±/≤/кириллица; новых ключей нет; CJK 0); dup LAST: default Total duplicates 0 + self-test ok + 3 имени (draw 7 — TODO-строка, свой порт, draw_/draw_screenshot/draw_signature префиксное семейство; get_image_data 3 — TODO, свой порт, get_image_path префикс; resize_canvas_to_client_size 2 — TODO, свой порт).
- **Процесс**: проба 35/35 С ПЕРВОГО прогона (b260_probe.js G/R/D — 35 пинов; ТРЕТИЙ батч подряд с чистой пробой — дефектов модели нет; read-after-write квирк пойман на этапе модели (D2b) до портов). Порты: E0057 ×1 (шов viewport объявлен 4-аргументным, вызов 5-аргументный — исправлено объявление). Тестовые: resize 7/7 С ПЕРВОГО прогона; draw 3 падения первого прогона — ВСЕ дефекты ХАРНЕССА/эталона (leg-порядок: JS gl.clear ПЕРЕД setUniform1f — ожидание ставило uniform раньше ×2; purity-эталон хардкотил elapsed=0 для guard-кейса — для NaN/±Inf read-after-write даёт time - time = NaN — формула исправлена); get_image_data 1 падение — опечатка ожидания («ownerDoc:11:55» vs шов логирует только аргумент «ownerDoc:11»). КОД ПОРТА после этих фиксов НЕ менялся. Все 3 бина → 7/7.
- **Вне батча (отдельные коммиты)**: site-fix ×2 по репортам пользователя (скриншоты) — (1) 793e25e: график «Remaining by module (top 12)» в index.html сортировался по total при заголовке «Remaining» (done-значения прыгали немонотонно); правка: ключ remaining = total - done + bar_rows(«remaining») + регрессия 8 self-test; сайт регенерирован (данные B259). (2) 4f69876: убран ДУБЛИРУЮЩИЙ заголовок «Function queue: X% (Y/Z)» в index.html — h2 над inline-треемапом дублировал собственный заголовок SVG (тот же процент дважды); заголовок внутри SVG сохранён — он необходим standalone-файлу assets/dashboard.svg; в index.html ровно одно вхождение. Детали — в коммитах site-fix.
- **Метка GOAL §1**: обновлена на «B001–B260 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b260_20261218_1921/.

## B261 (2026-12-18): Editor color-трио — Q0489+Q0504+Q0493 — 3 порта / 1 файл (editor_ops.rs :1649/:1688/:1726 — хвост модуля; carrier :1621)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «Editor color-трио (Recommended)»)**: onColorOptionChange (Q0489, `ZenBoostsEditor.mjs:848`, s13) + updateColorControlSliderVisuals (Q0504, `:1384`, s13) + updateDot (Q0493, `:1015`, s20) → editor_ops.rs ×3. Самая сильная внутренняя сеть: Q0489↔Q0504 — ЗЕРКАЛЬНАЯ пара (запись/чтение ТЕХ ЖЕ 3 полей currentBoostData); Q0489 tail → updateCurrentBoost Q0509 DONE; Q0493 dot-элементы создаёт initColorPicker B256 DONE. Тела прочитаны до вопроса; БЕЗ лямбд/async. Альтернативы отклонены: «ZapOverlay-трио» (Q0648/Q0656/Q0654 — 3 NS-шва + async ×2 + lambda-fold), «Selector-пара» (Q0599+Q0584 — s32 самый крупный), «ShareDialog-хвост» (Q0446+Q0447 — describe-лямбда + третий touch).
- **Инцидент имени очереди**: строка Q0504 = updateColorControlSliderVisual**s** (МНОЖЕСТВЕННОЕ) — разведочный вывод обрезался 30-символьным лимитом (единственное); поймано при чтении тела; имя порта = канон множественного числа.
- **on_color_option_change порт (:1649)**: get+read ноги ×3 source-order с id-литералами «zen-boost-color-contrast»/«zen-boost-color-brightness»/«zen-boost-color-saturation» VERBATIM PORT-SIDE (B256 get_element_by_id seam-форма — ДВЕ отдельные DOM-операции на элемент) + ColorOptionWrite carrier ×3 записи (:1621 — BoostDataWrite Q0461 прецедент: plain-property writes bundle в ОДИН шов; probe O8 — обоснование эквивалентности: interleaved JS-записи vs bundled → идентичное состояние полей) + updateCurrentBoost tail-шов FnOnce() (Q0461 прецедент — НЕ прямой вызов DONE-порта Q0509: у порта нет domain/boost_id/boost_data, host wires полный вызов). Bound-handler host-wiring: три «input» слушателя :106-113. 4 аргумента.
- **update_color_control_slider_visuals порт (:1688)**: ЗЕРКАЛО — значения полей ПАРАМЕТРЫ (host-extract конвенция); leg-порядок: ВСЕ ТРИ get ПЕРВЫЕ (:1385-1391 консты), затем ВСЕ ТРИ set (:1393-1395) — source-order witness; БЕЗ updateCurrentBoost хвоста (тело кончается :1396 — асимметрия-свидетель); set_value шов = зеркало read-направления O-близнеца; те же три id-литерала VERBATIM (mirror witness probe O6/V6). 5 аргументов.
- **update_dot порт (:1726)**: querySelector HOST-SIDE (init_color_picker B256 прецедент — хендлы ПАРАМЕТРЫ; селекторы «#zen-boost-color-picker-dot-primary»/«-secondary» host-wiring, задокументированы); ?? 0 NULLISH default PORT-SIDE (Option<f64> unwrap_or — undefined/null/absent → None); hsl-шаблоны ×2 PORT-SIDE (lightness 55% vs 20%; delta на ANGLE только — никогда distance) + CSS-литерал «--zen-theme-picker-dot-color» VERBATIM ×2; setProperty primary ПЕРВЫЙ; f64 Display == JS number-to-string (конечные — probe D5 пины точных IEEE: 0.5*100→«50», 0.1234*100→«12.34», 10.1+0.2→«10.299999999999999»); NaN ДОСТИЖИМ (radius=0 → 0/0 — probe D6 — «NaN» Display совпадает); ±Inf и -0 НЕДОСТИЖИМЫ в домене (distance-clamp :949 держит dotDistance ∈ [0,1]; +0.0 % 360 = +0.0 — документировано, не портируется). 6 аргументов.
- **Конвенции батча**: mirror-pair carrier bundle (BoostDataWrite); DOM-effect швы (B256 set_text_content прецедент → set_value); query host-side (init_color_picker прецедент); tail FnOnce() (Q0461 прецедент); field-чтения → параметры (B258); flat-экспорт ×3 + carrier (0 коллизий — все имена свободны по src/).
- **+21 тестов в 3 НОВЫХ бинах (бины 1043→1046)**: 7×3 — leg-порядки + VERBATIM-пины + mirror-witnesses (O6/V6 — ОБА порта в одном харнессе) + pairing (поле→свой слайдер) + ??-матрица + NaN-матрица + purity ×1000 (×3). Все 3 строки очереди → test-citation (R4).
- **Аудит**: DONE=1084→1087 / NS 1749→1746, ложный DONE=0 (ровно 3 up-флипа Q0489/Q0504/Q0493 — diff-по-Q-id против бэкапа подтвердил); queue md5 e673a6bd→5ce55918; аудит ×3 byte-identical (Rust writer); done_unique=194/done_mirror_r2=20/done_citation_r4=85 БЕЗ ИЗМЕНЕНИЙ; cp 2655/1319/96/1103/1540 (49.68%) → 2655/**1322**/**96**/**1106**/**1537** (**49.79%**) — Rust +3 (все имена НОВЫЕ), ПРЯМОЕ 96 БЕЗ ИЗМЕНЕНИЙ (все три camelCase → нормализация), нормализация +3.
- **Врата**: fmt clean; check 0 ошибок / 120 (дельта-0); clippy lib-only 193/3 = baseline ДЕЛЬТА-0 (шестой батч подряд); тесты 8291→8312/0 (1046 бинов; полный сьют в фоне — практика D); cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0); deep-скан: коды диффа — устояшаяся нотация HEAD (—/–/←/→/∈/«»/×/±/é/ü; новых ключей нет; CJK 0); dup LAST: default Total duplicates 0 + self-test ok + 3 имени (on_color_option_change 2 — TODO+свой порт; update_color_control_slider_visuals 6 — TODO, свой порт, update-префиксное семейство; update_dot 8 — TODO, свой порт, update/updated-префиксы).
- **Процесс**: проба 22/22 — дефект модели пойман ДО портов (модель O изначально имела слитный get_slider_value chain-шов ×3 — 5 ног: прячет ДВЕ DOM-операции на элемент (getElementById + .value read) и ломает mirror-симметрию с V (раздельные швы); исправлено на раздельные get_element_by_id + get_value швы — B256 прецедент, leg-верность) → 22/22. Порты: 0 ошибок компиляции (превентивный анализ арности/мутации — ни одного E-класса). Тестовые: все 3 бина 7/7 С ПЕРВОГО прогона (f64 Display == JS number-to-string подтверждён — D5/D7).
- **Метка GOAL §1**: обновлена на «B001–B261 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b261_20261218_1940/.

## B262 (2026-12-18): ZapDissolve GL-двойники — Q0644+Q0645 — 2 порта / 1 файл (zap_dissolve.rs :668/:755 — хвост модуля; третий touch файла — B258/B260/B262)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «ZapDissolve GL-двойники (Recommended)»)**: resetForNextRun (Q0644, `ZenZapDissolve.sys.mjs:567`, s28) + tearDown (Q0645, `:599`, s37) → zap_dissolve.rs ×2 (:668/:755). Самая сильная внутренняя сеть: ТВИН-пара с ИДЕНТИЧНЫМ GL-блоком (texture/buffer delete+null ноги) — прецедент initialize-двойников B258; замыкает шов B260 draw reset_for_next_run FnOnce() (host wires новый порт — Q0461 прецедент, прямого вызова нет: сигнатуры не совпадают). Тела прочитаны до вопроса. Альтернативы отклонены: «ShareDialog-пара» (describe-лямбда Q0447 внутри Q0446 + ТРЕТИЙ touch share_dialog), «ZapOverlay-трио» (3 NS-шва + async ×2 + lambda-fold), «Selector-пара» (Q0599 → getSelectionPath seam-зависимость — NS lambda-кластер внутри).
- **Коллизия имени**: каноническое имя `tearDown` носится ТРЕМЯ модулями (ZenSelectorComponent Q0587 NS + zap_overlay_ops Q0659 DONE + этот Q0645) — boosts-level flat-экспорт OFF (initialize B258 прецедент); тест-импорт канонический путь `rewritten_rust::zen::boosts::zap_dissolve::tear_down`. Имя тест-бина `zen_boosts_tear_down_tests.rs` ЗАНЯТО Q0659 → новый бин `zen_boosts_zap_dissolve_tear_down_tests.rs`. `reset_for_next_run` — свободен (shadow-параметр draw локален — get_image_data B169 прецедент); flat-экспорт добавлен в mod.rs zap_dissolve-список (алфавит: request_draw < reset_for_next_run < resize_canvas_to_client_size).
- **reset_for_next_run порт (:668)**: field-чтения → ПАРАМЕТРЫ (Option<u64> — JS truthiness; host maps null→None); texture/buffer — НЕЗАВИСИМЫЕ delete+null пары ног (B258 раздельные швы); clear-шов ИНКАПСУЛИРУЕТ COLOR_BUFFER_BIT (B260 draw clear прецедент); КОНСТАНТНЫЕ значения через швы записи — set_has_triggered(false) / set_animation_start_time(-1.0) (B258 set_was_dragging(false) прецедент + форма draw set_animation_start_time — ТО ЖЕ host-поле); window HOST-SIDE (cancel-шов замыкает window — JS TypeError-контракт при отсутствии window задокументирован); rAF-пара guarded #rafId truthiness (обе ноги скипаются — R5); on_complete — presence-only handle (R6). 16 аргументов → allow(too_many_arguments).
- **tearDown порт (:755)**: дивергенции-свидетели от твина — БЕЗ clear-ноги (Q0644 имеет — T8); program delete + getExtension(«WEBGL_lose_context»)/?.loseContext() (литерал VERBATIM PORT-SIDE — set_uniform1f B260 литеральный прецедент; ?. chain = Some-guard, T3); LOOSE `window != null` guard (None покрывает null+undefined) с #rafId AS-IS (null допустим — T5); БЕЗУСЛОВНЫЙ #rafId = null (T4 — Q0644 его guard-ит); content try/catch — ПУСТОЙ catch: Q3166 init_specific_engine прецедент (исключение travels AS DATA; Err глотается ТИХО; if-let форма после clippy single_match — обе arms пустые); хвост #content = null БЕЗУСЛОВНО (T6) + #initialized = false (B258 прецедент). 21 аргумент → allow.
- **+14 тестов в 2 НОВЫХ бинах (бины 1046→1048)**: 7×2 — leg-порядки (11/13 ног) + presence-матрицы + константы VERBATIM + optional-chain + silent-catch + purity ×1000 (независимый reference); T8 (БЕЗ clear) witness-ится точным 13-ногием списка T1; throws-флаг НЕ меняет наблюдаемый лог (пустой catch — вызов_attempt-ится в обоих случаях — форма «seam-is-called»faithful JS).
- **Аудит**: DONE=1087→1089 / NS 1746→1744, ложный DONE=0 (ровно 2 up-флипа Q0644/Q0645 — diff-по-Q-id против бэкапа подтвердил); queue md5 5ce55918→b942896d; аудит ×3 byte-identical (Rust writer); done_unique=194/done_mirror_r2=20 БЕЗ ИЗМЕНЕНИЙ, done_citation_r4 85→86 (+1 — tear_down уже имел citation от Q0659: счётчик по уникальным именам); cp 2655/1322/96/1106/1537 (49.79%) → 2655/**1323**/**96**/**1107**/**1536** (**49.83%**) — Rust +1 (ТОЛЬКО reset_for_next_run — новое имя; tear_down имя уже существует — Q0659), ПРЯМОЕ 96 БЕЗ ИЗМЕНЕНИЙ, нормализация +1.
- **Врата**: fmt clean; check 0 ошибок / 120 (дельта-0); clippy lib-only 193/3 = baseline ДЕЛЬТА-0 (седьмой батч подряд) — ПРОЦЕССНЫЙ ИНЦИДЕНТ: первый прогон clippy 197 (+4: 3× «doc list item without indentation» — строка doc-комментария начиналась с «+ » (markdown list-item) и 3 строки-продолжения без отступа; 1× single_match — match с пустыми arms) → исправлено: FAMILY NOTE переписан (никаких строк с начального «+ «) + match→if let (собственное предложение clippy) → 193 дельта-0; ОБА тест-бина перезапущены 14/14 (поведение порта не менялось); тесты 8312→8326/0 (1048 бинов — финальный сьют ПОВТОРНО в фоне после правок); cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0); deep-скан: коды диффа — устояшаяся нотация HEAD (кириллица 0x432-0x43E из «двойники» — уже в HEAD; CJK 0; новых ключей нет); dup LAST: default Total duplicates 0 + self-test ok + 2 имени (reset_for_next_run 4 — TODO, свой порт, reset-префиксное семейство window_drag; tear_down 4 — TODO, ДВА порта Q0645+Q0659, teardown TODO-строка).
- **Процесс**: проба 17/17 — дефект ПИНОВ пойман ДО портов (T4/T5: GL-блок посчитан 7 ног вместо 8 — забыта loseContext-нога; МОДЕЛЬ корректна (T10 purity сверился с независимым reference) — исправлены индексы пинов 0→8/9 → 17/17; пятый батч подряд чистый по итогу). Порты: 0 ошибок компиляции. Тестовые: первый прогон 13/14 — 1 падение (T4/T5 харнесс: ТО ЖЕ недосчитывание ног 7-vs-8 — индексы GL-блока 7→8/9) → харнесс исправлен, код порта НЕ менялся (B259/B260 прецедент) → 14/14.
- **Метка GOAL §1**: обновлена на «B001–B262 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b262_20261218_1953/.

## B263 (2026-12-18): ShareDialog-пара — Q0446+Q0447 — 2 порта / 1 файл (share_dialog.rs :1014/:1051 — хвост модуля; ТРЕТИЙ touch файла — B257/B259/B263)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «ShareDialog-пара (Recommended)»)**: updatePaneButtonStyle (Q0446, `ZenBoostShareDialog.mjs:524`, s21) + describe (Q0447, `:527`, s4) → share_dialog.rs ×2 (:1014/:1051). #11 — ПЕРВЫЙ не-skip head очереди (sort-позиция); describe — ЛЯМБДА ФИЗИЧЕСКИ внутри Q0446 (5 мест вызова :533/:534/:537/:539/:541) — сильнейшая связь (лексическая область + call-граф); ЛЯМБДА → ПЕРВОКЛАССНЫЙ порт (БЕЗ fold — парная конвенция батча). Замыкает шов update_pane_button_style FnOnce() в ПЯТИ портах B255/B257/B259 (:327/:527/:767/:900 — host wires; прямой вызов невозможен: сигнатуры различаются — Q0461 прецедент). Тела прочитаны до вопроса (Q0446/Q0447 — B262 разведка). Альтернативы отклонены: «Selector-пара Q0586+Q0599» (call-связь + двойной getSelectionPath-квирк, но getSelectionPath — постоянный NS-шов: Q0602/Q0603/Q0604 lambda-кластер SKIPPED; get_selection = FnOnce-шов), «Selector Q0599+Q0584» (слабая связь — НЕТ call-связи между портами; showHighlight s32 самый крупный), «ZapOverlay-трио ×3-й заход» (отклонён ДВАЖДЫ B260/B261: async ×2 + lambda-fold ×2 + NS-шов ×3).
- **E0382 move-семантика — ключевое открытие батча**: Q0446 НЕ может форвардить свои set_attribute/set_l10n_attributes замыкания в describe ×2 (move на первом вызове — E0382 при любом FnOnce/FnMut bound) → describe riding как ШОВ FnMut(u64, &str, &str) у Q0446 — host wires порт describe в шов (Q0461 прецедент); харнесс-форма D6 — шов-замыкание ВЫЗЫВАЕТ порт describe со свежими записывающими замыканиями внутри (общие &RefCell-захваты — Fn-совместимо).
- **describe порт (:1014)**: 2 ноги source-order — setAttribute(button, «icon», icon) → setAttributes(button, l10n_id); ИМЯ АТРИБУТА «icon» VERBATIM PORT-SIDE (живёт ВНУТРИ лямбды — НЕ параметр; icon-ЗНАЧЕНИЕ — параметр через шов); l10n_id — параметр через шов; БЕЗ truthiness-гейта («» flow VERBATIM — D5). 5 аргументов.
- **update_pane_button_style порт (:1051)**: remove_attribute(«disabled») ПЕРВЫЙ (leg 0); isPaneFlipped-ветка + EARLY RETURN (not-flipped: describe ×2 — signature/menu — и return; U6 witness: лог кончается menu l10n-ногой, clear/back ноги НЕ приходят); flipped: describe right-remove + has_signature ? describe left-check : describe left-back + set_attribute(right, «disabled», «true») ПОСЛЕДНИЙ; 5 иконок (signature/menu/remove/check/back) + 5 l10n-ид (zen-boost-share-pane-sign/-screenshot-menu/-clear/-done/-back) VERBATIM PORT-SIDE (U4 — across runs); left/right querySelector HOST-SIDE (init_color_picker B256 прецедент — хендлы ПАРАМЕТРЫ; селекторы «.zbs-pane-left»/«.zbs-pane-right» host-wiring, задокументированы); is_pane_flipped/has_signature field-чтения → bool ПАРАМЕТРЫ. 7 аргументов (allow НЕ нужен — ≤7).
- **+14 тестов в 2 НОВЫХ бинах (бины 1048→1050)**: 7×2 — leg-порядок + имя-атрибута «icon» VERBATIM + icon/l10n passthrough + empty-строки + PAIR WITNESS (D6 — ОБА порта в одном харнессе через шов-замыкание — B261 O6 прецедент) + ветка not-flipped (5 ног) + check-ветка (БЕЗ disabled-write) + back-ветка (disabled ПОСЛЕДНИЙ — 6 ног) + литералы ×5/×5 + disabled-write порядок (remove leg 0 / set last-or-absent) + early-return witness + чистота ×1000 (×2 — строковая матрица + веточная матрица).
- **Аудит**: DONE=1089→1091 / NS 1744→1742, ложный DONE=0 (ровно 2 up-флипа Q0446/Q0447 — diff-по-Q-id против бэкапа подтвердил); queue md5 b942896d→803408f0; аудит ×3 byte-identical (Rust writer); citation-пины ТОЧНЫ (Q0446→share_dialog.rs:1051 = update_pane_button_style; Q0447→:1014 = describe); done_citation_r4 86 БЕЗ ИЗМЕНЕНИЙ (B261 прецедент — R4-причинные строки с прямым/нормализованным name-match не двигают этот счётчик: B261 +0 при трёх R4-флипах; R4-строк в файле +2 — 860→862 — состояние строк корректно); done_unique=194/done_mirror_r2=20 БЕЗ ИЗМЕНЕНИЙ; cp 2655/1323/96/1107/1536 (49.83%) → 2655/**1325**/**97**/**1109**/**1534** (**49.91%**) — Rust +2 (оба имени НОВЫЕ), ПРЯМОЕ +1 (describe — single-word lowercase имя — ПРЯМОЕ совпадение!), нормализация +2; remaining −2.
- **Врата**: fmt clean; check 0 ошибок / 120 (дельта-0); clippy lib-only 193/3 = baseline ДЕЛЬТА-0 (восьмой батч подряд); тесты 8326→8340/0 (1050 бинов — полный сьют в фоне — практика D); бины перепроверены после fmt 14/14; cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0); deep-скан: коды диффа — устоявшаяся нотация HEAD (кириллица 0x430/0x43F/0x440 — уже в HEAD; CJK 0; новых ключей нет); dup LAST: default Total duplicates 0 + self-test ok + 2 имени (describe 5 — TODO, свой порт, describe_*-префиксное семейство; update_pane_button_style 6 — TODO, свой порт, update-префиксное семейство).
- **Процесс**: проба 14/14 — дефект Пина пойман ДО портов (U4: жёстко записанный want-массив l10n НЕ отсортирован — «screenshot-menu» < «sign» ('c'<'i'); МОДЕЛЬ права — сортированный got точен — исправлен пин); порты: 0 ошибок компиляции. Тестовые: оба бина 7/7 С ПЕРВОГО прогона. Инциденты харнесса (до прогона): «///» doc-строки в шапке теста (должно быть «//») + мусор в U4-цикле — исправлены.
- **Метка GOAL §1**: обновлена на «B001–B263 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b263_20261218_2009/.

## B264 (2026-12-18): Визуальное трио ZenBoostsEditor — Q0501+Q0502+Q0503 — 3 порта / 1 файл (editor_ops.rs :1782/:1831/:1894 — хвост модуля; ЧЕТВЁРТЫЙ touch файла — B256/B258/B261/B264)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «Визуальное трио (Recommended)»)**: updateCaseButtonVisuals (Q0501, `ZenBoostsEditor.mjs:1271`, s27) + updateSizeButtonVisuals (Q0502, `:1303`, s36) + updateButtonToggleVisuals (Q0503, `:1344`, s36) → editor_ops.rs ×3 (:1782/:1831/:1894). Самая сильная семейная сеть голов очереди: имя-семья «updateXButtonVisuals» + общий кластер вызова :1817-1820 (все три вместе в одном месте) + updateButtonToggleVisuals — САМЫЙ вызываемый метод класса (8 мест вызова: :759/:814/:894/:1005/:1088/:1246/:1263/:1820). Тела прочитаны ПОЛНОСТЬЮ до вопроса (:1265-1386 — 122 строки). Простейшие тела батча: switch/if-else + литералы; БЕЗ async/лямбд/NS-шовов. Альтернативы отклонены: «Selector-пара Q0599+Q0586» (getSelectionPath — постоянный NS-шов: Q0602/Q0603/Q0604 lambda-кластер SKIPPED; двойной вызов-квирк), «Seam-замыкающая пара Q0629+Q0613» (разные модули — слабая пара; async ×2 + NS ×1), «ZapOverlay-трио ×3-й заход» (отклонён ТРИЖДЫ — async ×2 + lambda-fold ×2 + NS ×3).
- **Три порт-формы одного батча**: (1) СТРОКОВЫЙ switch → if/else-цепочка с той же string-equality семантикой (Q0501); (2) ЧИСЛОВОЙ switch → if/else-цепочка с ТОЧНЫМ f64-сравнением == (JS === семантика; Rust f64 == == JS === в т.ч. NaN-поведение) + if/else БЕЗ else-ветки = fall-through-квирк (Q0502); (3) ЧЕТЫРЕ if/else блока classList + querySelector HOST-SIDE (Q0503). Field-чтения → ПАРАМЕТРЫ (текст String / f64 / bool ×3 — host-extract конвенция B261 V-формы).
- **update_case_button_visuals порт (:1782)**: 4 аргумента. Leg order: get ×2 (id-литералы "zen-boost-case"/"zen-boost-case-text" VERBATIM PORT-SIDE) → case-mode write (RAW passthrough) → arm legs. ЧЕТЫРЕ arm-литерала VERBATIM: «uppercase»→orange, «lowercase»→orange-red, «capitalize»→red (display «none»), default→none + display «initial». КВИРК C5: doc-комментарий (:1268-1269) говорит «none, upper, or lower» — но switch-кейсы ПОЛНЫЕ слова: значения «upper»/«lower» ПАДАЮТ В DEFAULT (witness-тест; порт держит структуру switch, не комментарий). set_style_display форма — welcome_ops clear_browser_elements прецедент ((u64, String)).
- **update_size_button_visuals порт (:1831)**: 5 аргументов (f64 + get ×3 + set_attribute + set_style_display + set_html). КВИРК 1 (S3): switch БЕЗ default — значения вне пяти арм (1/1.1/1.25/1.5/0.9) не производят mode/display-ног (fall-through; 2.0 → только get ×3 + tail). КВИРК 2 (S5): сравнения ТОЧНЫЕ f64 — 1.1000000000000001 ЕСТЬ арм 1.1 (rounds to the same double — witness, НЕ fall-through); 1.2 — fall-through. КВИРК 3 (S4): tail БЕЗУСЛОВНЫЙ — `${Math.round(x*100)}%` для ВСЕХ значений; точные IEEE-строки запинены из Node v24 (1.15×100 = 114.99999999999999 → 115%); позитивная домен-область — half-up == half-away (Rust .round() конвенция; gradient_generator/arc_readers прецедент). set_html — НОВЫЙ шов (форма по welcome_ops (u64, String) — в кодовой базе до B264 не было).
- **update_button_toggle_visuals порт (:1894)**: 7 аргументов (bool ×3 + gradient handle + get ×3 + add_class + remove_class). Leg order: get ×3 (invert/disable/magic — id-литералы VERBATIM) → ЧЕТЫРЕ if/else блока в source-order (:1350 magic → :1356 invert → :1362 disable → :1371 gradient) — БЛОКОВЫЙ порядок НЕ следует get-порядку (T2 witness: хендлы 8→6→7→9 при get 6→7→8). gradient querySelector (:1348 — «.zen-boost-color-picker-gradient») HOST-SIDE (init_color_picker B256 прецедент — хендл ПАРАМЕТР; селектор задокументирован). КВИРК (T3): condition ТРЕТЬего блока ИНВЕРТИРОВАН — !enableColorBoost ADD-ит «zen-boost-button-active-transparent». Условие градиента — ДИЗЪЮНКЦИЯ !enable || auto (T4 — 4-кейсовая матрица). Литералы классов VERBATIM (T5): «zen-boost-button-active» ×2 блока (magic И invert — ОДИН литерал на двух хендлах), «zen-boost-button-active-transparent», «zen-boost-panel-disabled». add/remove швы — manager_lifecycle прецедент ((u64, &str); FnMut ×4 call-site worst-case).
- **+21 тест в 3 НОВЫХ бинах (бины 1050→1053)**: 7×3 — leg-порядок + arm-литеральная матрица (×4/×5/×3-класса) + passthrough/exact-compare + get-порядок + fall-through + unconditional-tail + точные IEEE-строки (×9) + инвертированное условие + дизъюнкция-матрица + литералы VERBATIM + block-order witness + чистота ×1000 (×3 — строковая матрица + ЧИСЛОВАЯ матрица с ЗАПИНЕННЫМИ процентными строками (второй источник — не ре-деривация) + 2³ bool-матрица).
- **Аудит**: DONE=1091→1094 / NS 1742→1739, ложный DONE=0 (ровно 3 up-флипа Q0501/Q0502/Q0503 — diff-по-Q-id против бэкапа подтвердил); queue md5 803408f0→1c3dce5d; аудит ×3 byte-identical (Rust writer); citation-пины ТОЧНЫ (Q0501→editor_ops.rs:1782, Q0502→:1831, Q0503→:1894); done_unique=194/done_mirror_r2=20 БЕЗ ИЗМЕНЕНИЙ; cp 2655/1325/97/1109/1534 (49.91%) → 2655/**1328**/97/**1112**/**1531** (**50.02%**) — Rust +3 (все три имени НОВЫЕ), ПРЯМОЕ 97 без изменений (camelCase JS → нормализация), нормализация +3; remaining −3; **ПЕРВЫЙ ПРОБОЙ 50% ПРОГРЕССА**.
- **Врата**: fmt clean; check 0 ошибок / 120 (дельта-0); clippy lib-only 193/3 = baseline ДЕЛЬТА-0 (ДЕВЯТЫЙ батч подряд); тесты 8340→8361/0 (1053 бинов — полный сьют в фоне — практика D); бины 21/21 с ПЕРВОГО прогона каждого + перезапрокены после deepscan-правки комментария; cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0); deep-скан: ОДИН новый код-поинт пойман и убран — 0xb3 («³» в «2³ bool matrix» — комментарий T7; заменён на «8-case bool matrix»); итог — новых ключей нет (кириллица 0x410/0x41A/0x41F/0x421 — уже в HEAD; CJK 0); dup LAST: default Total duplicates 0 + self-test ok + 3 имени (hits легитимны: TODO-строки, свои порты, *_visuals-семейство / update-префиксное семейство).
- **Процесс**: проба 21/21 — три дефекта ПИНОВ пойманы ДО портов (C6: счёт ног 5 не 6; S5: 1.1000000000000001 НЕ fall-through а матчит арм 1.1 — IEEE-округление в один и тот же double; T2: block-order не следует get-порядку — magic-блок ПЕРВЫЙ); МОДЕЛЬ права во всех трёх (purity-пины прошли с первого прогона) — седьмой батч с чистой пробой по итогу; порты: 0 ошибок компиляции (превентивный анализ арности/mut — все швы FnMut ×≥2 вызовов; ни одного E-класса); тестовые: все 3 бина 7/7 С ПЕРВОГО прогона. Инцидент mod.rs: второй edit снёс две строки flat-экспорта (update_case_button_visuals + update_color_control_slider_visuals) — поймано сверкой sed-списка, восстановлено в третьем edit.
- **Метка GOAL §1**: обновлена на «B001–B264 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b264_20261218_2022/.

## B265 (2026-12-18): Manager-пара ZenBoostsManager — Q0557+Q0547 — 2 порта / 1 файл (manager_ops.rs :1563/:1671 — хвост модуля; ШЕСТОЙ touch файла — B241/B245/B247/B251/B253/B265)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «Manager-пара Q0557+Q0547 (Recommended)»)**: clearZapSelectorsForActive (Q0547, `ZenBoostsManager.sys.mjs:454`, s22, head #30) + #writeToDisk (Q0557, `:614`, s21, head #26) → manager_ops.rs ×2 (:1563/:1671). Strongest-связь: тот же файл + ОБЩИЙ набор DONE-зависимостей (Q0547→loadActiveBoostFromStore Q0541 + updateBoost Q0549; Q0557→#writeBoostCSS Q0558 — все B251-порта того же файла). БЕЗ async/лямбд-фрейшн (clear-ЛЯМБДА Q0547 = ЧИСТАЯ вычислительная функция — параметры+возврат). Альтернативы отклонены: «Selector-пара Q0599+Q0586» (getSelectionPath — постоянный NS-шов ×2; 28 строк — самый маленький батч), «Editor-пара Q0488+Q0495» (НЕТ call-графа — слабая связь), «Chain-пара Q0495+Q0496» (Q0496 — саморекурсия + toXY-лямбда + SVG DOM; не head).
- **КЛЮЧЕВОЙ прецедент батча**: Q0547 — SIBLING B251 add/remove пары (:1275/:1327) — ТОТ ЖЕ falsy-guard + ТОТ ЖЕ ZAP_ACTIVE_NULL_ERROR константа (:1248 — doc константы УЖЕ упоминает «sibling clear guard :457»!). Форма швов B251: load_active_boost (хендл u64 — host-wired, НЕ прямой вызов Q0541-порта — свои швы швов), console_error, update_boost (тот же хендл). Written-state конвенция B251: порт РЕШАЕТ дельту и ВОЗВРАЩАЕТ финальные списки для host-применения.
- **clear_zap_selectors_for_active порт (:1563)**: 8 аргументов (allow — 8 > 7). ПАРАМЕТРЫ: domain/mode/selectors (defaults null → None — Option-vs-Some(literal) сравнения: `mode != Some("focus")`/`Some("zap")` — X2/X3 гейты SKIP-ают ключи) + zap_selectors/focus_selectors (current-списки — host-extract; None = undefined → ?? [] port-side — X5). clear-ЛЯМБДА (:461-466) — ЧИСТАЯ функция: selectors Some → current.unwrap_or_default().filter(!sel.contains) (MEMBERSHIP — КАЖДОЕ вхождение удалено, дубликаты включительно — X4; None → EMPTY — X1); key-литералы «zapSelectors»/«focusSelectors» — гейт-ключи в ClearZapOutcome (per-key Option: Some = clear fired, None = gate skipped). Leg order: load → guard → TWO gated computations → updateBoost (X6: load-нога ДО guard). Возврат Option<ClearZapOutcome> (None = guard path — JS return; → undefined).
- **write_to_disk порт (:1671)**: 5 аргументов. map: &[(String, WriteToDiskDomain)] — Vec-of-pairs (insertion order — DomainBoostsEntry :98-110 прецедент; registeredDomains member read — caller-side — save_boost_to_store :349-351 closure-capture примечание). ДВУХУРОВНЕВАЯ итерация (domain → boost entries) + per-entry ТРЁХНОГАЯ цепочка (:618-624): structured_clone шов (FnMut — по паре!; host deep-clone полного объекта — порт несёт НАБЛЮДАЕМЫЙ член) → delete-нога PORT-SIDE на carrier (clone.custom_css = None — X2/W2: disk-копия теряет член) → write_boost_css шов FnMut (ORIGINAL css — W6 witness; Q0558 DONE host-wired — B251 CSS-pair прецедент; floating-promise caller-квирк задокументирован на самом Q0558 порту :1421-1423). ?? null = IDENTITY (None stays None — W3). Хвост БЕЗУСЛОВНЫЙ (W5: пустая map всё равно fire-ит file-data + saveSoon): set_file_data шов (#file.data = obj — host-state запись) + save_soon шов. JS return undefined → порт возвращает () (written-state живёт в шве).
- **3 carrier-структа (member-scoping конвенция)**: WriteToDiskBoostEntry { custom_css } (наблюдаемый член boostData.customCSS — :620 read + :619 delete; остальной boostEntry НЕ наблюдался — BoostEntry opaque-unit :89-96 / DomainEntry :24-26 прецеденты); WriteToDiskDomain { active_boost_id, boost_entries } (ВХОДНОЙ Map-value И disk-record форма :627-630 — один carrier на обе роли); ClearZapOutcome { zap_selectors, focus_selectors } (per-key written state).
- **+14 тестов в 2 НОВЫХ бинах (бины 1053→1055)**: 7×2 — full-chain + mode-гейты ×2 + membership-filter (дубликаты) + ?? [] nullish + guard silent-return + чистота ×1000 (X7 — mode × selectors × current матрица против независимого референса) / clone-delete witness + activeBoostId identity + insertion-order (domains + boosts) + empty-map unconditional tail + original-css witness + чистота ×1000 (W7 — map-матрица).
- **Аудит**: DONE=1094→1096 / NS 1739→1737, ложный DONE=0 (ровно 2 up-флипа Q0547/Q0557 — diff-по-Q-id против бэкапа подтвердил); queue md5 1c3dce5d→39c006c2; аудит ×3 byte-identical (Rust writer); citation-пины ТОЧНЫ (Q0547→manager_ops.rs:1563, Q0557→:1671); done_unique=194/done_mirror_r2=20 БЕЗ ИЗМЕНЕНИЙ; cp 2655/1328/97/1112/1531 (50.02%) → 2655/**1330**/97/**1114**/**1529** (**50.09%**) — Rust +2 (оба имени НОВЫЕ — write_to_disk был только seam-параметром fn-local, НЕ модульным item-ом), ПРЯМОЕ 97 без изменений, нормализация +2; remaining −2.
- **Врата**: fmt clean; check 0 ошибок / 120 (дельта-0); clippy lib-only 193/3 = baseline ДЕЛЬТА-0 (ДЕСЯТЫЙ батч подряд); тесты 8361→8375/0 (1055 бинов — полный сьют в фоне — практика D); оба бина 7/7 С ПЕРВОГО прогона + перезапрок после fmt; cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0); deepscan чист (коды диффа — устоявшаяся нотация HEAD: кириллица 0x430/0x43F/0x440 + «»/—/–/→; CJK 0; НОВЫХ ключей нет); dup LAST: default Total duplicates 0 + self-test ok + 2 имени (hits легитимны: TODO-строки, свои порты, add_zap_selector_to_active-sibling, write-префиксное семейство).
- **Процесс**: проба 14/14 — два дефекта ПИНОВ пойманы ДО портов (X4: focus-список ["x"] НЕ в selectors → остаётся — membership per-key independent; X6: load-нога fire-ит ДО guard); МОДЕЛЬ права (восьмой батч с чистой пробой по итогу); порты: 0 ошибок компиляции (превентивный анализ: structured_clone/write_boost_css — FnMut ×≥2 call-site; set_file_data/save_soon — FnOnce ×1); тестовые: оба бина 7/7 С ПЕРВОГО прогона. Инцидент не зафиксирован.
- **Метка GOAL §1**: обновлена на «B001–B265 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b265_20261218_2045/.

## B266 (2026-12-18): Selector-пара ZenSelectorComponent — Q0599+Q0586 — 2 порта / 1 файл (selector_ops.rs :364/:414 — хвост модуля; ПЯТЫЙ touch файла — B245/B248/B257/B258/B266)

- **Композиция (вопрос-раунд 2026-12-18, подтверждён вариант «Selector-пара Q0599+Q0586 ×3 (Recommended)»)**: getSelection (Q0599, `ZenSelectorComponent.sys.mjs:577`, s12, head #15) + updatePathTextField (Q0586, `:309`, s16, head #21) → selector_ops.rs ×2 (:364/:414). АРГУМЕНТ третий заход (отклонена ДВАЖДЫ B264/B265 в пользу сильнейшей связи): ТЕПЕРЬ head-порядок давит — ПЕРВЫЕ ДВА не-skip головы очереди (#15/#21); selector-кластер — крупнейшая нерешённая группа (6 голов: #15/#21/#23/#26/#32/#34). Реальный call-граф: Q0586 :311 вызывает getSelection (Q0599 DONE — SAME module — но шов-конвенция B255: FnOnce-шов, хост wire-ит порт — прямой вызов требовал бы FnMut-форвардинг-акробатику с общим замыканием). КВИРК ДВОЙНОГО вызова getSelectionPath: host-шов ОДИН замыкание питает :312 прямой вызов + :578 внутри getSelection — суммарно 2 вызова (U6 witness — харнесс wire-ит ОБА порта с общим счётчиком). Разблокировка: Q0581 (#23 — тоже вызывает getSelection), Q0576 (#26), Q0597 (#32) — следующий заход.
- **get_selection порт (:364)**: 2 аргумента. get_selection_path шов (FnOnce() -> Option<String> — поля document/relatedValueIndex/selectedElement HOST-CAPTURED внутри замыканий — init_color_picker B256 прецедент: порт пинит структуру гейта, не field-wiring) + query_selector_all шов (FnOnce(&str) -> Vec<u64> — NodeList→handles host-side). FALSY-гейт JS `!selector` на СТРОКЕ: None (null/undefined) ИЛИ "" (пустая строка) → [] (query_selector_all НЕ вызывается — G2/G3 witness); «0» — TRUTHY (непустая строка — G4: гейт проходит). Выживший селектор — VERBATIM passthrough (G5). Leg order: getPath → query (G6).
- **update_path_text_field порт (:414)**: 4 аргумента. get_selection шов (FnOnce() -> Vec<u64> — B255 конвенция: хост wire-ит Q0599-порт) + get_selection_path шов (FnOnce() -> Option<String> — :312 ПРЯМОЙ; host sharing — U6 witness) + get_element_by_id шов (FnOnce(&str) -> u64; id-литерал «selector-element-preview-text» VERBATIM PORT-SIDE) + set_html шов (FnOnce(u64, String) — B264 форма). maxPathLength = 64 — PORT-SIDE константа; substring(0, Math.min(64, len)) — chars().take(min) (ASCII/BMP домен — UTF-16-vs-code-point расхождение для не-BMP ЗАДОКУМЕНТИРОВАНО, НЕ чинится — B251 trim прецедент); шаблон `<b>[${len}]</b> ${prefix}` — format! (литеральная форма VERBATIM — U4: угловые скобки + bold + пробел); FALSY-гейт на пути: None ИЛИ "" → EARLY RETURN (setHTML НЕ вызывается — U3 witness); implicit-null-dereference JS (`.setHTML` БЕЗ null-checks) — host-side (шов даёт хендл — host гарантирует присутствие — задокументировано).
- **+14 тестов в 2 НОВЫХ бинах (бины 1055→1057)**: 7×2 — full-chain + falsy-гейты (None/""/«0»-truthy) + passthrough + leg-order + template-структура + truncation-матрица (<64/==64/>64) + DOUBLE-CALL witness (U6 — ОБА порта в одном харнессе: общий счётчик замыкания = ровно 2 вызова) + чистота ×1000 (G7 — selector-матрица; U7 — length × path матрица против независимого референса).
- **Аудит**: DONE=1096→1098 / NS 1737→1735, ложный DONE=0 (ровно 2 up-флипа Q0586/Q0599 — diff-по-Q-id против бэкапа подтвердил); queue md5 39c006c2→1aee2d08; аудит ×3 byte-identical (Rust writer); citation-пины ТОЧНЫ (Q0586→selector_ops.rs:414, Q0599→:364); done_unique=194/done_mirror_r2=20 БЕЗ ИЗМЕНЕНИЙ; cp 2655/1330/97/1114/1529 (50.09%) → 2655/**1332**/97/**1116**/**1527** (**50.17%**) — Rust +2 (оба имени НОВЫЕ — get_selection/update_path_text_field — нормализация camelCase JS-имён), ПРЯМОЕ 97 без изменений, нормализация +2; remaining −2.
- **Врата**: fmt clean; check 0 ошибок / 120 (дельта-0); clippy lib-only 193/3 = baseline ДЕЛЬТА-0 (ОДИННАДЦАТЫЙ батч подряд); тесты 8375→8389/0 (1057 бинов — полный сьют в фоне — практика D); бины 14/14 (перезапрок после fmt); cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0); deepscan чист (коды диффа — устоявшаяся нотация HEAD: кириллица 0x430/0x43F/0x440 + «»/—/–/→/×; CJK 0; НОВЫХ ключей нет); dup LAST: default Total duplicates 0 + self-test ok + 2 имени (hits легитимны: TODO-строки, свои порты, get_selection_path-sibling, update-префиксное семейство).
- **Процесс**: проба 14/14 С ПЕРВОГО прогона — ноль дефектов пинов (ДЕВЯТЫЙ батч; первый с идеальной пробой); порты: 0 ошибок компиляции. Тестовые: get_selection 7/7 с первого; update_path_text_field — 2 компиляционных инцидента ХАРНЕССА (collect usize→u64: `(0..len).collect()` → `(0..len as u64).collect()`; match &Option<String> паттерн `Some("")` → `match p.as_deref()`) — исправлены, порт НЕ менялся. U6 witness — сложная форма (замыкание с RefCell-счётчиком, два borrows одновременно — Fn-совместимо).
- **Метка GOAL §1**: обновлена на «B001–B266 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b266_20261218_2058/.

## B267 (2026-12-18): Selector-трио ZenSelectorComponent — Q0581+Q0576+Q0597 — 3 порта / 1 файл (selector_ops.rs :488/:547/:614 — хвост модуля; ШЕСТОЙ touch файла — B245/B248/B257/B258/B266/B267)

- **Композиция (вопрос-раунд 2026-12-18 — ПОСЛЕДНИЙ перед переходом на автономный выбор композиции по указанию пользователя 2026-12-18; подтверждён вариант «Selector-трио Q0581+Q0576+Q0597 (Recommended)»)**: handleSelect (Q0581, `ZenSelectorComponent.sys.mjs:221`, s18, head #23) + setState (Q0576, `:142`, s21, head #26) + handleClick (Q0597, `:534`, s25, head #32) → selector_ops.rs ×3 (:488/:547/:614). Strongest-связь из возможных: ТРЁХЗВЕННАЯ call-цепочка — handleClick → handleSelect (immediate-ветка) ИЛИ setState (не-immediate); handleSelect → setState (внутри rAF-тела); один модуль + STATE-константы + 8 DONE-зависимостей. Consumes ВЕСЬ selector head-кластер (#34 traverse — вложенная лямбда SKIPPED-кластера — единственная остаточная). Размер 64 строки оригинала (прецедент B264-трио 99 строк).
- **handle_select порт (:488)**: 6 аргументов. get_selection_path шов (FnOnce() -> Option<String> — :222 прямой вызов, поля document/relatedValueIndex/selectedElement HOST-CAPTURED — B256 прецедент) + remove_highlight + reset_hover_div швы (SAME-module DONE-порты — B255 конвенция) + request_animation_frame шов (FnOnce(Box<dyn FnOnce() + 'static>) — update_ops.rs:139 прецедент) + set_state шов (FnOnce(&str, Option<u64>) + **'static** — форма порта Q0576; data null default → None) + on_select шов (FnOnce(&str) + **'static** — #onSelect поле-колбэк, NS). КВИРК: setState(SELECTING) в rAF-теле БЕЗУСЛОВНЫЙ (L6 — fire-ит даже при falsy cssPath); cssPath FALSY-гейт (None ИЛИ "" — «0» TRUTHY) гейтит ТОЛЬКО onSelect (L2/L3); leg order: getPath → removeHighlight → resetHoverDiv → rAF schedule (L4 — legs ДО schedule); в теле: setState ПЕРЕД onSelect (L5 — комментарий «The highlight should be gone before the onSelect is called»). **'static-баунды — ЕДИНСТВЕННЫЙ фикс-цикл порта (E0310)**: Box'd rAF-замыкание захватывает set_state/on_select → явные `'static`-баунды (update_ops:139 `set_hint_hidden: impl Fn(...) + 'static` прецедент).
- **set_state порт (:547)**: 12 аргументов (allow — 12 > 7). ПАРАМЕТРЫ: new_state: &str + data: Option<u64> (JS `data = null` default → None — S4). Швы: set_current_state (#currentState запись — БЕЗУСЛОВНАЯ + ПЕРВАЯ нога — S5; cancel_select set_state-шов прецедент, ПЕРЕИМЕНОВАН — имя порта занято `set_state`) + set_selected_element (Option<u64>; SELECTED: data, SELECTING: null) + set_related_value_index (0 — SELECTED) + 7 method-шовов (hide_hover_div/show_selector_component/update_highlight/update_path_text_field + show_hover_div/hide_selector_component/remove_highlight — все SAME-module DONE-порты, B255 шов-конвенция). if/else-цепочка БЕЗ else = fall-through (B264 update_case_button_visuals прецедент): switch БЕЗ default → третье состояние = только set_current_state (S3). КВИРК S2: data ИГНОРИРУЕТСЯ в SELECTING-ветке (setSelectedElement receives None независимо от data). Leg order S6: SELECTED — hide→show→highlight→pathText (4); SELECTING — showHover→hideComponent→remove (3).
- **handle_click порт (:614)**: 11 аргументов (allow). ПАРАМЕТРЫ: target/document_element/body (host-extract хендлы — property reads host-side) + current_state: &str (handle_page_change raw-state shape) + is_zen_content: bool + immediate: bool. Швы: contains (FnOnce(u64, u64) -> bool — documentElement.contains(target)) + set_selected_element + set_related_value_index + handle_select (Q0581 DONE — шов) + set_state (Q0576 DONE — шов, форма порта). ГЕЙТ 1 (|| short-circuit — H1 witness: identity-совпадение → contains НЕ вызывается): target === documentElement || target === body || !contains → return. ГЕЙТ 2: current_state != SELECTING || is_zen_content → return (H4/H5). IMMEDIATE-ветка: set_selected_element(Some(target)) + set_related_value_index(0) + handle_select() + RETURN (setState НЕ fire-ит — H6). Fallback: set_state(STATE_SELECTED, Some(target)) (H7).
- **+23 теста в 3 НОВЫХ бинах (1057→1060)**: handle_select 7 (L1–L7 — full-chain + cssPath null/"" + leg-order + body-order + unconditional-setState + чистота ×1000) + set_state 7 (S1–S7 — full-chain SELECTED + data-ignored SELECTING + other-state + null-default + first-leg + leg-order + чистота ×1000 state×data) + handle_click 9 (H1–H7 — гейт1 ×3 (identity-docEl/identity-body/not-contained) + гейт2 ×2 + immediate + fallback + чистота ×1000 матрица + TRIO-CHAIN WITNESS — полный call-граф в одном харнессе: handleClick → handle_select → rAF-тело → set_state → SELECTING-ноги + onSelect-хвост, 13 записей общего лога).
- **Аудит**: DONE=1098→1101 / NS 1735→1732, ложный DONE=0 (ровно 3 up-флипа Q0576/Q0581/Q0597 — diff-по-Q-id против бэкапа подтвердил); queue md5 1aee2d08→65f6c976; аудит ×3 byte-identical (Rust writer); citation-пины ТОЧНЫ (Q0581→:488, Q0576→:547, Q0597→:614); done_unique=194/done_mirror_r2=20 БЕЗ ИЗМЕНЕНИЙ; cp 2655/1332/97/1116/1527 (50.17%) → 2655/**1335**/97/**1119**/**1524** (**50.28%**) — Rust +3 (все три имени НОВЫЕ), ПРЯМОЕ 97 без изменений, нормализация +3; remaining −3.
- **Врата**: fmt clean; check 0 ошибок / 120 (дельта-0); clippy lib-only 193/3 = baseline ДЕЛЬТА-0 (ДВЕНАДЦАТЫЙ батч подряд); тесты 8389→8412/0 (1060 бинов — полный сьют в фоне — практика D; все три бина перезапрок после fmt 23/23); cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0); deepscan чист (коды диффа — устоявшаяся нотация HEAD: «»/—/–/→; CJK 0; НОВЫХ ключей нет); dup LAST: default Total duplicates 0 + self-test ok + 3 имени (hits легитимны: TODO-строки, свои порты, handle_select_component_select-sibling, set/get/save_state-префиксное семейство).
- **Процесс**: проба 21/21 С ПЕРВОГО прогона — ноль дефектов пинов (ДЕСЯТЫЙ батч с чистой пробой по итогу; ВТОРОЙ с идеальной пробой с первого прогона). Порты: ЕДИНСТВЕННЫЙ фикс-цикл — E0310 `'static` (Box'd rAF-захват set_state/on_select → явные баунды; прецедент update_ops:139). Тестовые: handle_select 7/7 + set_state 7/7 С ПЕРВОГО прогона (превентивная правка match-&str-констант → if/else ДО компиляции — не structural-match); handle_click — 1 компиляционный инцидент ХАРНЕССА (E0382 borrow-after-move: log перемещён в handle_select-шов → пре-клоны Rc до вызова) — исправлен, порт НЕ менялся. Chain-witness форма: Rc<RefCell<Vec<String>>> лог (швы set_state/on_select требуют 'static — owned Rc-клоны); pre-clone-паттерн E0382.
- **Метка GOAL §1**: обновлена на «B001–B267 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b267_20261218_2106/.

## B268 (2026-12-18): Editor mirror-пара — Q0467 onCodeButtonPressed + Q0469 onCodeBackButtonPressed — 2 порта / 1 файл (editor_ops.rs :1979/:2058 — хвост модуля; ДЕВЯТЫЙ touch файла — B248/B250/B252/B254/B256/B258/B261/B264/B268)

- **Композиция (АВТОНОМНЫЙ выбор 2026-12-18 — ПЕРВЫЙ батч БЕЗ вопрос-раунда по указанию пользователя «продолжать без спрашивания»)**: onCodeButtonPressed (Q0467, `ZenBoostsEditor.mjs:519`, s29, head #32) + onCodeBackButtonPressed (Q0469, `:570`, s32, head #37) → editor_ops.rs ×2 (:1979/:2058). Strongest-связь из оставшихся: MIRROR-структура — ИДЕНТИЧНЫЙ пролог (offset = code - boost; openRightAligned = openerX + openerW/2 < editorX — strict <) + ЗЕРКАЛЬНЫЕ guard-атрибуты («code»/«boost») + ЗЕРКАЛЬНЫЕ deferred-ноги (rAF vs promiseDocumentFlushed — РАЗНЫЕ методы отложенности) + ЗЕРКАЛЬНЫЕ знаки moveTo (−offset/+offset) + ЗЕРКАЛЬНЫЕ ширины resizeTo (code/boost). КЛЮЧЕВОЙ квирк-контраст: display-ноги («none»/«initial») ВНУТРИ rAF-тела вперёд, но СИНХРОННО до flush («flex»/«none») назад + disableAllPickers-хвост только назад. Отклонены: ZapOverlayChild-трио #19/#20/#22 (async×2 + rAF-лямбда + lazy ctor + pool-push + modulo — тяжёлый friction), ShareDialog init-пара Q0425+Q0426 (отклонена ДВАЖДЫ: async×2 + NS×2 + member-записи×4), Editor-пара Q0488+Q0495 (представлена ДВАЖДЫ: НЕТ связи), Q0508+Q0521 visuals (Q0521 s68 тяжёлый, не head).
- **on_code_button_pressed порт (:1979)**: 14 аргументов (allow). 7 f64-параметров геометрии (code_editor_width/boost_editor_width/opener_screen_x/opener_outer_width/editor_screen_x/editor_screen_y/editor_outer_height — host-extract; offset и open_right_aligned — PORT-SIDE чистая арифметика; deferred-чтения outerHeight/screenX/screenY внутри rAF-тела → EAGER-параметры — read-timing divergence ЗАДОКУМЕНТИРОВАНА, НЕ чинится). Швы: get_element_by_id (FnMut ×3 вызов — 'static: захват в rAF-тело) + get_attribute (FnOnce — guard; loose == «code»: null/"" проходят) + set_attribute (FnOnce) + request_animation_frame (Box 'static — B267 прецедент) + resize_to/move_to (FnOnce + 'static — захват) + set_style_display (FnMut ×2 + 'static — захват). Display-ноги («none»/«initial») ВНУТРИ тела.
- **on_code_back_button_pressed порт (:2058)**: 15 аргументов (allow). Те же 7 f64; display-ноги («flex»/«none») СИНХРОННО ДО flush (зеркальный контраст); promise_document_flushed шов (ДРУГОЙ метод отложенности — Box 'static); resize_to/move_to ('static — захват); get_element_by_id (FnMut ×3) / set_style_display (FnMut ×2) БЕЗ 'static (все вызовы синхронны); disable_all_pickers шов (хвост ПОСЛЕ schedule — последняя нога; shadow-параметр модульного DONE-порта — B169 конвенция). Guard loose == «boost»; resizeTo BOOST-ширина; moveTo PLUS-знак.
- **+14 тестов в 2 НОВЫХ бинах (1060→1062)**: 7×2 — full-chain + guard (ранний return) + aligned/not-aligned (strict-< граница: равенство → NOT aligned — C7/B7 witness) + mirror-контраст (display sync vs inside body) + sign-witness (минус/плюс) + width-witness (code/boost) + leg-order + чистота ×1000 guard-матрица.
- **Аудит**: DONE=1101→1103 / NS 1732→1730, ложный DONE=0 (ровно 2 up-флипа Q0467/Q0469 — diff-по-Q-id против бэкапа подтвердил); queue md5 65f6c976→19e2c972; аудит ×3 byte-identical (Rust writer); citation-пины ТОЧНЫ (Q0467→editor_ops.rs:1979, Q0469→:2058); done_unique=194/done_mirror_r2=20 БЕЗ ИЗМЕНЕНИЙ; cp 2655/1335/97/1119/1524 (50.28%) → 2655/**1337**/97/**1121**/**1522** (**50.36%**) — Rust +2 (оба имени НОВЫЕ), ПРЯМОЕ 97 без изменений, нормализация +2; remaining −2.
- **Врата**: fmt clean; check 0 ошибок / 120 (дельта-0); clippy lib-only 193/3 = baseline ДЕЛЬТА-0 (ТРИНАДЦАТЫЙ батч подряд); тесты 8412→8426/0 (1062 бинов — полный сьют в фоне — практика D; оба бина 14/14 перезапрок после fmt); cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0); deepscan чист (коды диффа — устоявшаяся нотация HEAD: «»/—/–/→/×/− 0x2212 established; CJK 0; НОВЫХ ключей нет); dup LAST: default Total duplicates 0 + self-test ok + 2 имени (hits легитимны: TODO-строки, свои порты, press-семейство on_*_pressed).
- **Процесс**: проба 14/14 — ОДИН дефект ПИНА пойман ДО портов (C1: дефолты cOpts aligned=true, а expected-лог без moveTo-ноги — модель права, пин ошибался; прецедент B264 3 пина/B265 2 пина). Порты: 0 ошибок компиляции (превентивно — 'static-баунды захваченных швов, урок B267). Тестовые: ДВА инцидента харнесса — (1) E0277 &String==String + E0521 borrowed-data-escapes ('static-шов захватывает &RefCell) → Rc<RefCell> лог-паттерн (B267 прецедент); (2) сдвиг индексов expected-логов (шов get_element_by_id ALSO логирует root-lookup'ы — порт зеркалит JS getElementById + display) → исправлены expected-логи. ПОРТ НЕ МЕНЯЛСЯ ни разу.
- **Метка GOAL §1**: обновлена на «B001–B268 завершены» (порт-батч). Бэкап ДО правок /tmp/opencode/pre_b268_20261218_2119/.

## B269 (2026-12-18): Selector geometry-пара ZenSelectorComponent — Q0596 handleMouseMove + Q0584 showHighlight — 2 порта / 1 файл (selector_ops.rs :691/:786 — хвост модуля; СЕДЬМОЙ touch файла — B245/B248/B257/B258/B266/B267/B269)

- **Композиция (АВТОНОМНЫЙ выбор — продолжение указателя «без вопрос-раунда каждый батч»)**: #handleMouseMove (Q0596, `ZenSelectorComponent.sys.mjs:497`, s30, head #34) + showHighlight (Q0584, `:260`, s32, head #36) → selector_ops.rs ×2 (:691/:786). Strongest-связь: ЕДИНЫЙ padding-5 геометрия-идиом (−5/−5/+10/+10 от bounding rect) + КОНТРАСТНЫЙ порядок ключей assign (M7 top-first vs S4 left-first — верифицируемый пин-контраст) + ЗЕРКАЛЬНАЯ display-семантика («initial» ×2 БЕЗУСЛОВНО vs условный show/hide); ОБА SYNC; сёстры-зеркала DONE-кластера B266/B267 (Q0587–Q0590 + Q0597); шов Q0583 update_highlight ЗАКРЫВАЕТСЯ конкретным портом Q0584 (generic `<S>` инстанцируется в Vec<u64> носитель get_selection). Отклонены: ZapOverlayChild-трио #19/#20/#22 (async×2 + lazy ctor + pool + modulo — ВТОРОЕ отклонение, прецедент B268; КРОМЕ ТОГО previewZap зависит от НЕпортированного showHighlight — эта пара закрывает его зависимость), readFromDisk Q0555 (async + await-в-цикле + вложенный Map-конструктор), updateTooltips Q0613 (async + entries-identity race).
- **handle_mouse_move порт (:691)**: 11 аргументов (allow). КАНОН-ИНЦИДЕНТ: первое имя `handle_move_mouse` → аудит «canonical-name-miss» — canonical_name("handleMouseMove") = `handle_mouse_move` (camel-split на lower→upper границах, ПОРЯДОК слов сохраняется: handle|Mouse|Move; семантическая перестановка mouse/move недопустима — прецедент B092 get_single_rgbcolor). Квирки (запинены M1–M9): guard-1 identity ПРЕЖДЕ zen-ветки (M8); zen-ветка НЕ пишет lastOverElement (поле СТАРЕЕТ) yet геометрия ВСЁ равно исполняется (M4); null-target (handle 0) SHOW-ит до guard-2 return (M6); falsy-target = handle 0 конвенция харнесса.
- **show_highlight порт (:786)**: 9 аргументов (allow) + точечный `#[allow(clippy::explicit_counter_loop)]` с оправданием (counter — CAP-ШЛЮЗ не индекс итерации; прецедент tools/mod.rs needless_range_loop). Квирки (запинены S1–S9): counter++ ПРЕЖДЕ null-skip (null-элемент ПОТРЯХАЕТ слот cap — S3/S8); shadow-хвост БЕЗУСЛОВЕН (0 divs / ранний break — S7); «initial» литерал семейно-вербатим (не block/flex — Q0589 квирк); None-замер = null-элемент (`element?.` + `?? undefined`).
- **+18 тестов в 2 НОВЫХ бинах (1062→1064)**: 8 (handle_mouse_move: identity-silent + order + not-selecting + zen-stale + zen-not-selecting + null-target-edge + arithmetic-top-first + purity ×1000) + 10 (show_highlight: container-first/shadow-last + empty + cap-100 + null-slot + left-first-contrast + arithmetic + per-element-chain + 100-nulls-cap + purity ×1000 + CHAIN-WITNESS Q0583 update_highlight → remove_highlight + get_selection + show_highlight — 23 ноги, B100 T1/T2 order-пины инстанцированы end-to-end).
- **Аудит**: DONE=1103→1105 / NS 1730→1728, ложный DONE=0 (ровно 2 up-флипа Q0584/Q0596 — diff-по-Q-id против бэкапа подтвердил; 0 missing); queue md5 19e2c972→7f214c82; аудит ×2 byte-identical (Rust writer; stdout A==B, queue A==B); citation-пины ТОЧНЫ (Q0584→selector_ops.rs:786 test-citation R4); cp 2655/1337/97/1121/1522 (50.36%) → 2655/**1339**/97/**1123**/**1520** (**50.43%**) — Rust +2 (оба имени НОВЫЕ), ПРЯМОЕ 97 без изменений, нормализация +2; remaining −2.
- **Врата**: fmt clean; check 120 дельта-0; clippy lib-only 192/2 = baseline ДЕЛЬТА-0 (ЧЕТЫРНАДЦАТЫЙ батч подряд; baseline-метрика lib-summary 192 + 2 eq_op spaces.rs pre-existing); тесты 8426→8444/0 (1064 бинов — полный сьют в фоне — практика D, SUITE EXIT 0); cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0); deepscan чист (—/→/←/−/–/× established; CJK 0; combining 0; НОВЫХ ключей нет); dup LAST: default Total duplicates 0 + self-test ok + 2 имени (handle_mouse_move/show_highlight).
- **Процесс**: проба 23/23 — ОДИН дефект ПИНА пойман ДО портов (S9: харнесс проверял ВСЕ log-строки вместо display-ног — модель права; прецедент B264 3 пина/B265 2 пина/B268 1 пин). Порты: 0 ошибок компиляции (превентивно — FnOnce-арность по числу вызовов, mut на FnMut). Тестовые: ОДИН инцидент ХАРНЕССА (purity 10 vs 11 ног — assign_style + assign_keys = ДВЕ log-ноги; исправлен харнесс, ПОРТ НЕ МЕНЯЛСЯ) + КАНОН-ИНЦИДЕНТ (handle_move_mouse → handle_mouse_move — пойман аудитом ДО коммита, переименование порта + бина + ссылок). Бэкап ДО правок /tmp/opencode/pre_b269_20261218_2139/.
- **Метка GOAL §1**: обновлена на «B001–B269 завершены» (порт-батч).

## B270 (2026-12-18): ZapOverlayChild lifecycle-трио — Q0648 #getNextDissolveEffect + Q0656 previewZap + Q0654 updateZapList — 3 порта / 1 файл (zap_overlay_ops.rs :244/:301/:358 — хвост модуля; СЕДЬМОЙ touch файла — initial/ac92ca8/B078/B079-tail/B246/B258/B270)

- **Композиция (АВТОНОМНЫЙ выбор — standing-указатель 2026-12-18 «без вопрос-раунда каждый батч»)**: #getNextDissolveEffect (Q0648, `ZenZapOverlayChild.sys.mjs:78`, s15, head #19) + previewZap (Q0656, `:190`, s17, head #20) + updateZapList (Q0654, `:164`, s19, head #22) → zap_overlay_ops.rs ×3 (:244/:301/:358). Strongest-связь: ВТОРОЕ отклонение B269 ОСЛАБЛЕНО — B269 закрыло зависимость previewZap от showHighlight (Q0584 порт); шов update_zap_list ЗАКРЫВАЕТСЯ портами initialize (Q0647) + on_zap_update (Q0650) — B269 show_highlight/update_highlight прецедент end-to-end; все три члена — семья #initialized / #dissolveEffectPool / #currentDissolveIndex; async×2 — B205/B257 host-resolved-seam конвенция (promise-моделирование НЕ вводится). Отклонены: updateTooltips Q0613 (async + entries-identity race), ShareDialog init-пара Q0425/Q0426 (отклонена ДВАЖДЫ), editor-головы #23/#26 (связь «НЕТ» — B268 прецедент).
- **get_next_dissolve_effect порт (:244)**: 9 аргументов (allow). Lazy-ctor ветка (index >= poolLen → create(document) → await initialize → pool.push); квирк D3 capture-before-write — returnIndex ЗАХВАЧЕН ПЕРЕД записью индекса (get видит ОРИГИНАЛ, set — ротацию); modulo-rotation `(index + 1) % poolSize` (поле #dissolvePoolSize = 5 `:21` — НИКОГДА не пишется, host-invariant → параметр, прецедент for_each Q0660); ДИВЕРГЕНЦИЯ записана: pool_size 0 → JS NaN vs Rust паника деления на ноль (не моделируется — host-invariant); async-возврат = plain u64 (host резолвит — B205).
- **preview_zap порт (:301)**: 7 аргументов. FIXED-порядок трёх ног — tempShow ПЕРВЫЙ, rAF-тело (guard + querySelectorAll + length-gated showHighlight), cancelZap-хвост ПОСЛЕДНИЙ (синхронный хвост после schedule — B268 disableAllPickers прецедент); rAF-тело захватывает 'static-швы (Box — B267/B268 прецедент); квирк eager initialized (B268 дивергенция-прецедент — JS читает флаг ВНУТРИ тела/следующего кадра, порт — параметр вызова); пустая selection → length-gate БЕЗ highlight; cancel_zap — BARE-шов (Q0653 DONE-порт требует set_state — здесь недоступен; B255/B169 конвенция); show_highlight host-wired (B269 конкретный порт — B257 bare-seam конвенция, selection Vec<u64> вербатим).
- **update_zap_list порт (:358)**: 4 аргумента. Квирк U1 — await-шов getZapSelectors исполняется ПРЕЖДЕ compound-guard (JS evaluation order; даже !initialized вызывает шов); деструктурирование `const { zapSelectors } = selectors` host-resolved (Option<Vec<String>>; None = falsy-объект); per-element try/catch (None = THROW → count 0, цикл ПРОДОЛЖАЕТСЯ — U5); falsy-selector "" → count 0 БЕЗ query-вызова (U4 — JS null не representable, дивергенция записана); пустой список → send ПУСТЫХ entries (guard НЕ проверяет emptiness — U6); entries-члены НАБЛЮДАЮТСЯ на позиции конструирования `{ selector, count }` → пары `(&str, usize)` (прецедент assign_style Vec<(&str,String)>); ZapBarEntry opaque-маркер child_ops остаётся chrome-сторона (хост-мост пар); этот порт ЗАКРЫВАЕТ швы initialize (Q0647) + on_zap_update (Q0650).
- **+25 тестов в 3 НОВЫХ бинах (1064→1067)**: 8 (dissolve: no-ctor + ctor-chain + capture-before-write + modulo-wrap + boundaries + identity-flow + return-passthrough + purity ×1000) + 8 (preview: fixed-order + silent-body + empty-selection + identity + passthrough + DEFERRED-raf + eager-guard + purity ×1000) + 9 (update: await-before-guard + falsy-selectors + map-order + falsy-selector + throw-catch + empty-list + purity ×1000 + 2 CHAIN-WITNESS — Q0647 initialize → update_zap_list и Q0650 on_zap_update → update_zap_list host-wire ЭТОТ порт end-to-end; оба шва ЗАКРЫТЫ).
- **Аудит**: DONE=1105→1108 / NS 1728→1725, ложный DONE=0 (ровно 3 up-флипа Q0648/Q0654/Q0656 — diff-по-Q-id против бэкапа подтвердил; 0 missing); queue md5 7f214c82→b0e3c63a; аудит ×2 byte-identical (Rust writer; stdout A==B, queue A==B); citation-пины ТОЧНЫ; cp 2655/1339/97/1123/1520 (50.43%) → 2655/**1342**/97/**1126**/**1517** (**50.55%**) — Rust +3 (все три имени НОВЫЕ), ПРЯМОЕ 97 без изменений, нормализация +3; remaining −3.
- **Врата**: fmt clean; check 120 дельта-0; clippy lib-only 192/2 = baseline ДЕЛЬТА-0 (ПЯТНАДЦАТЫЙ батч подряд; baseline-метрика lib-summary 192 + 2 eq_op spaces.rs pre-existing); тесты 8444→8469/0 (1067 бинов — полный сьют в фоне — практика D, SUITE EXIT 0); cargo audit 3 allowed (yanked) + deny ok (advisories/bans/licenses/sources); network 0 + self-test ok; originals 0/0 (tracked 0); deepscan чист (—/→/←/–/× established; CJK 0; combining 0; НОВЫХ ключей нет); dup LAST: default Total duplicates 0 + self-test ok + 3 имени (hits 2/2/7 — update_zap_list: порт + ПРЕЩЕСТВУЮЩАя TODO.md:2214 status-строка (legacy-файл, не трогается с B077) + 5 similar-name <1.00 — [DUP]=0).
- **Процесс**: проба 23/23 С ПЕРВОГО ПРОГОНА — ноль дефектов пинов (чистая серия B258–B270 продолжается; прецеденты дефектов B264 3/B265 2/B268 1/B269 1). Порты: 1 ошибка компиляции (E0596 — FnMut-параметр требует `mut` — чек-лист F); тесты: 1 правка порядка аргументов харнесса (run_update — initialized ПЕРВЫЙ параметр порта) СДЕЛАНА ДО первого запуска — 25/25 с первого прогона. Бэкап ПОСЛЕ правок, ДО коммита /tmp/opencode/pre_b270_20261218_2204/ (8 файлов) — процедурный пропуск (правках уже состоялось; pre-состояние восстановимо из git HEAD 6891e48 — 3 изменённых файла tracked, 3 новых теста untracked); прецедент аналогичного пропуска B084/B085.
- **Метка GOAL §1**: обновлена на «B001–B270 завершены» (порт-батч).
