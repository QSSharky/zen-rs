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
- Устаревшие Q-ID ссылок в доках (×162, стадия b) — не блокируют; Q-ID очереди стабильны между прогонами.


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

- **Цель**: машинно-проверяемая форма zero-transmission постатуса (GOAL §8). Портированный продукт никогда не открывает сокет и не тянет HTTP-клиент; все сетевые зависимости — хостовые швы. Гейт делает нарушенный паттерн (прямой сетевой API в `src` или HTTP-клиент в зависимостях) 빌д-блокирующим.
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
