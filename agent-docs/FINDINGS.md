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

## B065: complex single (1 unit) — init (gZenMarketplaceManager)

- Голова батча (queue audit rank 1): Q0001 `init` (`src/browser/components/preferences/zen-settings.js:12`, size=83) — complex → 1 за батч; батч миссии B065.
- Q0001 observed (`:12-94`): двойной lookup checkForUpdates/header (:13-16) → combined falsy guard (:18-20) → __hasInitializedEvents latch guard (:22-24) → conditional gZenMods bootstrap (:26-28) → header.appendChild(_initDisableAll()) (:30) → _initImportExport() (:32) → latch=true (:34) → prefs.addObserver + unload-once removeObserver (:36-43) → await _buildModsList() (:45, Err останавливает последовательность) → click listener checkForUpdateClick композиция (:47-55, B062+B063) → document listener CheckForUpdatesFinished (:57-78, ветвление updates) → unload cleanup (:80-93: latch=false + removeEventListener×2 + removeClick + innerHTML="" + _doNotRebuildModsList=false).
- Дизайн: carrier `src/zen/mods/marketplace.rs` AS-IS (`pub fn init<B, E>`, :311); 24 параметра = 22 impl Fn-шва (2 FnMut: get_element_by_id, add_window_unload_listener) + 2 инжект-bool (has_initialized_events, g_zen_mods_missing); композиция B062 (check_for_update_click) + B063 (check_for_theme_updates) внутри click-колбэка; `B: Clone + 'static` (токен элемента — захват boxed finished-колбэком), `E: ?Sized` (событие); Rc-clone check_for_updates для листенеров. Дизайн-заметки (тест→исправление→тест): E0310 (get_element_by_id в boxed листенере → 'static граница), E0061/E0308 (тест-хэндлы: аргументы run_init + click &String), 5 single-expression хэндлов → block body (E0277).
- Пининг flip'ов: ровно 1 — Q0001→DONE (`marketplace.rs:311`), reason R4 test-citation (тест цитирует `zen-settings.js:12-94` + импортирует `init`); ложный DONE=0; reason-only changes=0; stdout/queue A==B байт-идентично; Q-ID diff=0 (3213); sort 1..2840 непрерывен; DONE=373/NOT_STARTED=2840.
- Амбивалентное имя `init` (39 JS-вхождений, 4 Rust: downloads:13/folders:15/mods:311/tabs:50): compare-progress Δ+0 (HashSet уникальных имён — `init` уже в множестве, 753 без изменения); rewritten-path=folders_manager.rs:15 (name-match representative, не mods:311) — quirk name-based matching; TODO.md не имеет отдельной строки `init` (дедупликация по имени), TODO_DONE.md уже имеет `init` DONE (:241) — TODO/TODO_DONE-хирургия = no-op.
- Метки очереди: после аудита B061..B1818 (1758 меток); до B065 по записи B064 — B061..B1819 (у B063 было B061..B1822) — перестейдж тулзой при каждом аудите, quirk tool-managed, не чинить.
- Тесты: 7 новых (`tests/zen_mods_init_tests.rs`): unit skeleton, guard shapes, contract pin (verbatim-литералы: observer-опции (:38/:42 true, :80 без опций), "click" (:55), имя finished-события (:58/:84), "ZenCheckForModUpdates" (:87), innerHTML "" (:91), false-литералы (:60/:92)), исчерпывающий домен vs эталон (check×header×latch×gzen_missing×build_outcome = 32), no-state, behavioral consumer листенеры (fire click + finished + unload), adversarial payloads. Полный сет 2028/0, 327 ok-бинаря.
- Baselines: compare-progress 2655/753/58/488/2155 (28.36%) — Δ+0 rust (init — duplicate имя); тесты 2021→2028 (+7); clippy 191 (=baseline); check lib 118 (=baseline); cargo audit exit=0 (60 crates), deny ok; оригинал чист (porcelain+diff пусты).
- Новая голова очереди (пересчёт после батча): ранг 1 Q0015 `_buildModsList` (`zen-settings.js:308`, size=406), ранг 2 Q0410 `update` (`src/zen/about/zen-about.js:205`, size=3), ранг 3 Q0401 `addEventListener` (`zen-about.js:104`, size=4); следующий батч миссии B066; этап (b) stale-Q-ID (×162) — позже.
- Ротация: секция B063 (исходные строки 187–199) перенесена в `archive/FINDINGS_batches_B063.md` (ротация при появлении B065).

## B066: complex single (1 unit) — _buildModsList (gZenMarketplaceManager)

- Голова батча (queue audit rank 1): Q0015 `_buildModsList` (`src/browser/components/preferences/zen-settings.js:308`, size=406) — complex → 1 за батч; батч миссии B066.
- Q0015 observed (`:308-713`): modsList falsy guard (:309-311) → latch guard + reset false (:313-316) → await getMods (:318) → currentBrowser capture (:319, host-side) → modList div (:320) → sort localeCompare (:322-324) → per mod: sanitize (:325) + isModEnabled=enabled===undefined||enabled (:326) + verbatim XUL-шаблон (:327-341: условные ConfigureButton-${sanitizedName} hidden / HomePageLink-${sanitizedName}+zen-mod-id=${mod.id} + безусловный UninstallButton data-l10n-id) + modName `${name} (v${version ?? "1.0.0"})` (:343) + base/baseHeader querySelector (:345-348) + dialog-дерево createElement×7 + classNames/ids/textContent/l10n setAttributes (:350-382) + appendChild×7 (:384-392) + close click→dialog.close (:394-396) + toggle listener (:398-440: modId через closest(".zenThemeMarketplaceItem")→querySelector(UninstallButton)→zen-mod-id; setAttribute disabled "true"; !hasAttribute(pressed)→disableMod+l10n disabled+configure hidden=true; else enableMod+l10n enabled+configure remove hidden; setTimeout 400→removeAttribute disabled) + title/description textContent (:442-446) + uninstall click (formatValues remove-confirmation→confirm→removeMod zen-mod-id, :447-459) + homepage click→window.open(url,"_blank") (:461-471) + configure click→showModal + if enabled remove hidden (:473-485) + await getModPreferences (:487) + preferences.length→wrapper vbox flex 1 (:489-492) + switch type (:497): dropdown (:498-594: container hbox class/align/role; menulist+menupopup; sizetopopup none; id property+"-popup-menulist"; value getStringPref(property, default ?? "none"); tooltiptext property; defaultItem value "none" + label placeholder||"-"|l10n dropdown-default-label; options loop typeof gate [string,number] → warn+continue, иначе menuitem value toString/label; command listener: selectedItem.value→browser.document.getElementById(sanitizedName)|create div+display none+id+body.appendChild→setAttribute(property?.replaceAll(/\./g,"-"), value)→setStringPref(value==="none"?"":value)→_triggerBuildUpdateWithoutRebuild; nameLabel flex/class/value/tooltiptext; appends+aria-labelledby) / checkbox (:596-633: verbatim-шаблон; label/tooltiptext/zen-pref; getBoolPref(default ?? false)→checked "true"; click: closest→zen-pref→hasAttribute checked→dead if/else (:622-626)→setBoolPref !checked) / string (:635-697: getStringPref(default ?? ""); sanitizedProperty replaceAll; input flex/type/id `${sanitized}-input`/value; placeholder guard dead "-"|l10n input-default-placeholder; change debounce 500: setStringPref+_triggerBuildUpdateWithoutRebuild+value===""?root.removeProperty(`--${sanitized}`):setProperty; nameLabel+appends) / default (:699-703: warn unknown type+continue) + contentDiv.appendChild(wrapper) (:706) + modList.appendChild(fragment) (:708) → tail replaceChildren(...modList.children)+modList.remove() (:711-712). Потребители: :45 (init await), :145 (observe await).
- Дизайн: carrier `src/zen/mods/marketplace.rs` AS-IS; 56 параметров = 55 impl Fn-швов + 1 инжект-bool (do_not_rebuild); `B: Clone + 'static` (токен элемента), `E: ?Sized`; Rc-клоны швов для boxed-листенеров (close/toggle/uninstall/homepage/configure/command/checkbox/change); композиция B061 (remove_mod/disable_mod/enable_mod) + Q0008 (trigger_build_update_without_rebuild) внутри листенеров; data-структуры ModEntry/ModOption/ModPreference (+#[derive(Clone)] для тестов); константы TOGGLE_REENABLE_TIMEOUT_MS=400/DEBOUNCE_DELAY_MS=500; JS-дабл-чит getter'а (:309/:711) смоделирован single-read; homepage url (:467) захватывается при билде (immutable host data) — cache-эквивалент; дизайн-заметки (тест→исправление→тест): E0310 (arm_timeout → 'static для Rc), E0505 (menulist borrow+move в add_listener → clone в ref-аргументе), FnOnce-в-цикле → Fn (get_mod_preferences, set_l10n_attributes_named), Rc-move в move-замыканиях → локальные clone (close/homepage/configure), clippy needless_borrow ×2 (&&str → &str).
- Quirks (записаны, не чинятся): dead `placeholder || "-"` внутри truthy-guard (:525/:654); dead if/else checkbox-атрибута (:622-626 — presence⇒"true", обе ветви no-op по факту); nullish `property?.` (:570/:645) → Rust replace('.',"-") (null-property не моделируется — хост передаёт String); continue в options-loop пропускает только option (:543); default-case continue == break (:703); `setAttribute("disabled"/"hidden", true)` — boolean→"true" коэрция (:403/:418).
- Пининг flip'ов аудит-инструментом: ровно 1 — Q0015→DONE (`marketplace.rs:472`), reason R4 test-citation (тесты цитируют `zen-settings.js:308-713` + импортируют `build_mods_list`); ложный DONE=0; reason-only changes=0; stdout/queue A==B байт-идентично; Q-ID diff=0 (3213); sort 1..2839 непрерывен; DONE=374/NOT_STARTED=2839.
- TODO-хирургия: строка ``- [NOT STARTED] `build_mods_list` `` (TODO.md:272) удалена, ``- [DONE] Реализовать `build_mods_list` `` дописана в `archive/TODO_DONE.md` (2286/527 строк).
- Метки очереди: после аудита B061..B1817 (1757 меток; до B066 — B061..B1818: метка B061 у Q0015 снята вместе с DONE) — перестейдж тулзой при каждом аудите, quirk tool-managed, не чинить.
- Тесты: 7 новых (`tests/zen_mods_build_mods_list_tests.rs`): unit skeleton (2 мода × dropdown), guard shapes (×3: modsList absent/latch/getMods Err), contract pin (verbatim XUL item+checkbox шаблоны + warn ×2 + l10n ids + tail order), domain vs эталон (пустое имя/version/homepage + undefined enabled + пустые mods/prefs + invalid option), no-state (нормализация порядка входа сортировкой), behavioral consumer (12 dispatch-сценариев: close/toggle disable+enable+timeout/uninstall confirm+decline/homepage/configure/command create+reuse/checkbox/change set+remove style), adversarial payloads (unicode/кавычки/точки/пустые типы). Полный сет 2035/0.
- Baselines: compare-progress 2655/754/58/489/2154 (28.40%) — Δ+1 rust (753→754), нормализация +1 (488→489), remaining −1 (2155→2154); тесты 2028→2035 (+7); clippy 191 (=baseline); check lib 118 (=baseline); cargo audit exit=0 (60 crates), deny ok; оригинал чист (porcelain+diff пусты).
- Новая голова очереди (пересчёт после батча): ранг 1 Q0410 `update` (`src/zen/about/zen-about.js:205`, size=3, easy), ранг 2 Q0401 `addEventListener` (`zen-about.js:104`, size=4, easy), ранг 3 Q0409 `stopUpdateChecks` (`zen-about.js:196`, size=8, easy), ранг 4 Q0411 `updateVersion` (`zen-about.js:209`, size=11, easy); следующий батч миссии B067; этап (b) stale-Q-ID (×162) — позже.
- Ротация: секция B064 (исходные строки 188–199) перенесена в `archive/FINDINGS_batches_B064.md` (ротация при появлении B066).
