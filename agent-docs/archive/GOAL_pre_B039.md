# GOAL — Clean-room Rust equivalence: ZenBrowserOnRust → rewritten-rust

Единый свод правил сессии переписывания. Сырая формулировка сохранена по смыслу полностью; улучшены структура и читаемость. Все технические токены (команды, статусы, имена) — без изменений. Обновлено в B035: политика батчей (§4), Rust-тулчейн и baseline'ы врат (§6), token-политика документации (§8), живой checkpoint состояния (§9). Сжатая версия этого файла для живого /goal (≤4000 симв.) — `agent-docs/GOAL_COMPACT.md`.

## 1. Миссия
- Clean-room полное переписывание `/home/sharky/Downloads/ZenBrowserOnRust` → `/home/sharky/Downloads/ZenBrowserOnRust/rewritten-rust` с доказуемой эквивалентностью каждой функции.
- Никакого копирования оригинала: только наблюдение → вывод → неизвестно (observation / inference / unknown); каждый вывод подкреплён Evidence.
- Только собственный/авторизованный код; nothing harmful.
- Вся работа — uncommitted (до явной просьбы пользователя); оригинал `src`/`engine` никогда не изменяется.

## 2. Инструменты и среда
- `@reverse-engineer-anything` + REA MCP + `analyze_javascript_application` + `webgate`.
- Оригинальные `src`, `engine` — строго read-only (проверка каждый батч: `git status --porcelain -- src engine` и `git diff --stat -- src engine` — пустые). `rewritten-rust` — наше рабочее место: пишем только код, тесты и agent-docs.
- Без загрузок (downloads); без claim о запуске оригинала (no original-run claim).
- OpenCode v2.4.5: без `/goal clear`, `/pause_goal`, `/resume_goal`; fallback — `opencode run --continue --thinking`, `opencode --continue --prompt`, `compaction.auto=true`, `compaction.buffer=5120`; без вложенного `opencode run`, без `opencode run --prompt`, без `opencode upgrade`.
- Среда: rustc/cargo 1.95.0; все cargo-команды с `--offline`; shell — dash (без `PIPESTATUS`); крупные выводы (>~20 строк) — только через grep/`ctx_execute`, не в чат; учитывать output cap; `thinking=true`; вывод на русском.

## 3. Аудит и FUNCTION_QUEUE
- Первым шагом — ПОЛНЫЙ ПОСЛЕДОВАТЕЛЬНЫЙ АУДИТ каждой функции со статусом `[DONE]` / `[IN PROGRESS]` / `[NOT STARTED]`; `[DONE]` не повторять.
- Артефакт — `rewritten-rust/agent-docs/FUNCTION_QUEUE.md`: ни одна позиция не теряется (no lost positions), никаких no-op, никаких unknown-drop, ничего не fabrication-ить. Файл tool-managed: перезаписывается `audit-functions --root`; ручное редактирование запрещено; чтение — только через grep.
- Сортировка очереди: `size → rewrite_complexity → dependencies`; сначала самые маленькие и простые; для каждой записи — метаданные, testability, DOM/FFI-флаги, risk.
- В начале сессии / после компаксации: `ctx_resume` + checkpoint §9 + grep очереди за следующими `[NOT STARTED]` позициями; держать checkpoint в актуальном состоянии (§9).
- Каждый ход: читать агент-доки через якоря (grep + offset-хвосты; политика в §8), а не целиком; в работе — `[NOT STARTED]` первыми.

## 4. Порядок работы и батчи
- Размер батча: 2–3 функции за батч (указание пользователя, зафиксировано в B034, из-за контекстного давления); большие аудиты — отдельными выделенными батчами.
- EASY BATCH — только батчи коротких функций без зависимостей и без риска; agent-docs обновлять ПОСЛЕ КАЖДОГО БАТЧА (не после каждой easy-функции).
- Сложные функции — строго одна за раз; полный набор проверок ПОСЛЕ КАЖДОЙ функции.
- Сначала `sync`, затем `split_view`.
- Отложенные юниты держат готовые дизайны в FINDINGS (записано в B034: `createUpdateAnimation` Q0752, `isLastItem` Q0814, `setAnimationState` Q1176). Систематический аудит устаревших Q-ID (162 флага, список `agent-docs/archive/qid_flags_162.txt`) — отдельный выделенный батч (отложен).
- Жизненный цикл батча (последовательность): (1) checkpoint (`ctx_resume` + §9) → выбор 2–3 `[NOT STARTED]` позиций из очереди (сортировка size→complexity→deps); (2) сверка строк очереди и цитат `file:line` с оригиналами ДО написания кода; (3) реализация + тесты; (4) врата §6; (5) документы — flip строки TODO в `[DONE]`, компактная секция в FINDINGS, секции модулей в FUNCTIONS, дописывание выполненного в `archive/TODO_DONE.md`, ротация при появлении третьего батча, обновление §9; (6) отчёт на русском с терминатором §6.

## 5. Реализация каждой функции
- Тесты в `rewritten-rust/tests` (или модульный `tests.rs`): unit + edge + независимая поведенческая эквивалентность + security.
- `#![forbid(unsafe_code)]`; без `unsafe`; без panic; без bounds-panic; без overflow; без FFI; без command-exec; `unwrap` / `expect` / `panic!` / `catch_unwind` — только если явным образом протестированы.
- Никаких no-op; никаких алиасов `apply_*`; невалидированные `[SIMILAR]` запрещены.
- Имена и эквивалентность: `applyOrdering` = `apply_ordering` = `apply-ordering` — одно и то же поведение под тремя формами имени.
- Запрещены заглушки и ярлыки: `applyOrdering...unimplemented`, `apply_relative_order_noop`, `apply_grid_layout_*noop`, `apply_folder_create_dom_unimplemented`. Известные проблемные токены из исходного промпта (не обходить молча; покрывать тестами или явно записывать): `apply_tabs_core failed`, `applyOrdering` DOM, `applyFolders` DOM, `split_view`, полный Sync, `apply_tabs_core_with_fail`.
- Никаких fabrication DOM / `SessionStore` / `ContextualIdentityService`.
- `Total duplicates=0`; никаких `[DUP]`; никаких `[NOOP]`.
- `compare_progress` — только на основе имён (name-based only); никаких `check=0` / `test=0`.
- License: MPL-2.0; заголовок нового файла: MPL-2.0 + `Changed: clean-room`; notices с пометкой `changed`.
- Цитаты (`file:line`) сверять с оригиналами ДО реализации (урок B034: при сверке найдены 3 ошибки цитат).
- Pending port quirks — записывать в FINDINGS, не исправлять; исправления — только с регрессионными тестами.
- Конвенции тестов: явные импорты `use crate::…` в `tests.rs` (`super::*` не видит re-export'ы); deref для RefCell (`*cell.borrow_mut() += 1`); файлы, не подключённые к `mod` (orphan), не компилируются — не использовать.

## 6. Врата качества (после каждого батча; для сложных функций — после каждой)
- Rust-инструменты вместо Python-скриптов (портированы в B026-T с регрессионными тестами): `./target/debug/rewritten-rust compare-progress --top 0`; `check-duplicates` — ПОСЛЕДНИМ, default root (без `--root`), + `--self-test` + `--check-function NAME` для каждого нового имени; `audit-functions --root /home/sharky/Downloads/ZenBrowserOnRust` — ×2 (stdout и очередь байт-идентичны), проверить отсутствие перенумерации (diff identity-set = ровно перевороты статусов; сдвиг производной колонки рангов — ожидаемо, не идентичность). Если Rust-версии не работают или выдают неполные списки файлов — проверить, исправить, улучшить, повторить (правило действует для всех используемых скриптов).
- `cargo fmt`, `cargo fmt --check`, `cargo check --offline`, `cargo test --offline`, `cargo clippy --offline`, `cargo audit --no-fetch`, `cargo deny check`. Baseline'ы: clippy — ровно 191 предупреждений (plain clippy, не `--all-targets`), новые файлы — ноль предупреждений; lib `check` — 118 предупреждений; тесты — только растут (на B035: 1389 passed / 0 failed).
- Оригинал неизменён: `git status --porcelain -- src engine` пусто; `git diff --stat -- src engine` пусто.
- Security-скан + license + nothing-fabricated.
- Отчёт батча — на русском; последняя строка строго `**BATCH B<номер> - ЗАВЕРШЁН!**` (например `**BATCH B035 - ЗАВЕРШЁН!**`).

## 7. Условия остановки (только при полном совпадении)
Все функции `[DONE]`; нет `[NOT STARTED]`; нет `[IN PROGRESS]`; нет no-op; ничего не fabrication-ено; оригинал неизменён; MPL-документация на месте; все документы обновлены; финальные полные проверки пройдены; security пройдена; license соответствует; `Total duplicates=0`.

## 8. Управление агент-доками (token-оптимизация, с B035; принято пользователем)
- Файлы не читаются целиком: чтение через grep-якоря и offset-хвосты; дописывание — по точному якорю хвоста.
- `agent-docs/archive/` хранит полную историю без потерь: `FINDINGS_early_per_function.md`, `FINDINGS_batches_B006-B015.md`, `FINDINGS_batches_B016-B027.md`, `FUNCTIONS_modules_early_B005-B027.md`, `TODO_DONE.md`. Архивы постоянно лежат в `ctx_index`; прошлые решения ищутся через `ctx_search`, архивы целиком не читаются.
- `FINDINGS.md` и `FUNCTIONS.md` содержат шапку/индекс + последние 2 батча. При появлении третьего батча самая старая секция переносится в соответствующий архивный файл, индекс обновляется.
- `TODO.md` содержит только заголовки и `[NOT STARTED]`; выполненные пункты живут в `archive/TODO_DONE.md` (дописывать в конец, порядок сохранять, дубликаты запрещены).
- Стиль записей: секция батча в `FINDINGS.md` — компактно, ~10–15 строк (решения, цитаты-якоря, врата одной строкой); подробности — только для беспрецедентных случаев. Секции модулей в `FUNCTIONS.md` — reference для будущих батчей (подпись, файл:line, queue id, зависимости/носители, имена тестов), без дублирования FINDINGS.
- `FUNCTION_QUEUE.md` — tool-managed (перезаписывается `audit-functions --root`); только grep-чтение, ручное редактирование запрещено.

## 9. Текущее состояние (живой checkpoint; обновлять в конце каждого батча)
- По состоянию после B034 (checkpoint B035): батчи B001–B034 завершены. Очередь 3074 позиций: `DONE=661` / `NOT_STARTED=2413`. `compare-progress`: original=2598 / Rust=642 / direct=49 / canon=388 / remaining=2198 / 24.71%. Тесты: 1389 passed / 0 failed. Duplicates: 0. `cargo audit` / `cargo deny`: ok. Оригинал: 0/0.
- Открытые вопросы (ожидают решения пользователя, не блокируют работу): объём ambient `.d.ts` (366 вхождений); модели GLSL f64; фикс generics-blindness в RS_FUNC_RE.
