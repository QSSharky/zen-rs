# GOAL — Clean-room Rust equivalence: ZenBrowserOnRust → rewritten-rust
Полные правила: rewritten-rust/agent-docs/GOAL.md.

## Миссия
Clean-room переписывание ZenBrowserOnRust → rewritten-rust с доказуемой эквивалентностью функций; не копировать оригинал (наблюдение→вывод→неизвестно, Evidence); свой код, nothing harmful; всё uncommitted; src/engine read-only (батч-чек git status/diff — пусто).

## Среда
@reverse-engineer-anything + REA MCP + analyze_javascript_application + webgate; без downloads; no original-run claim. OpenCode v2.4.5: нет /goal clear, /pause_goal, /resume_goal, вложенного opencode run, opencode run --prompt, upgrade; fallback: opencode run --continue --thinking, --continue --prompt, compaction.auto=true, compaction.buffer=5120. rustc/cargo 1.95.0, cargo --offline; dash (без PIPESTATUS); крупные выводы через grep/ctx_execute; thinking=true.

## Очередь
FUNCTION_QUEUE.md tool-managed (audit-functions), только grep. Статусы [DONE]/[IN PROGRESS]/[NOT STARTED], [DONE] не повторять; no lost positions/no-op/unknown-drop/fabrication. Сортировка size→rewrite_complexity→dependencies. После компаксации: ctx_resume + grep очереди.

## Батчи
2–3 функции за батч; большие аудиты — отдельные батчи; сложные — одна за раз, врата после каждой. Цикл: (1) checkpoint → выбрать [NOT STARTED]; (2) сверить очередь и цитаты file:line с оригиналами до кода; (3) код+тесты; (4) врата; (5) документы: TODO→[DONE], FINDINGS (~10–15 строк), FUNCTIONS, append в archive/TODO_DONE.md, ротация на 3-м батче, checkpoint; (6) отчёт на русском; последняя строка `**BATCH B<номер> - ЗАВЕРШЁН!**`. Отложено (FINDINGS): createUpdateAnimation Q0752, isLastItem Q0814, setAnimationState Q1176; stale-Q-ID×162 (archive/qid_flags_162.txt) — отдельным батчем.

## Реализация
Тесты (rewritten-rust/tests): unit+edge+эквивалентность+security. #![forbid(unsafe_code)]; без unsafe/panic/bounds-panic/overflow/FFI/command-exec; unwrap/expect/panic!/catch_unwind — только протестированные. Никаких no-op/алиасов apply_*/невалидированных [SIMILAR]/[DUP]/[NOOP]/fabrication DOM/SessionStore/ContextualIdentityService. Total duplicates=0; compare_progress name-based only; check=0/test=0 запрещены. Имена: applyOrdering=apply_ordering=apply-ordering. Запрещены заглушки apply_relative_order_noop, apply_grid_layout_*noop, apply_folder_create_dom_unimplemented, applyOrdering...unimplemented; не обходить молча: apply_tabs_core failed, applyOrdering DOM, applyFolders DOM, split_view, полный Sync, apply_tabs_core_with_fail. Новые файлы: MPL-2.0 + Changed: clean-room. Pending quirks — в FINDINGS, не чинить; фиксы только с регресс-тестами. Тесты: явные use crate::…; deref RefCell; orphan-файлы не компилируются.

## Врата (каждый батч)
./target/debug/rewritten-rust compare-progress --top 0; check-duplicates ПОСЛЕДНИМ, default root, --self-test, --check-function NAME для новых имён; audit-functions --root /home/sharky/Downloads/ZenBrowserOnRust ×2 байт-идентично, без перенумерации (сдвиг рангов ожидаем); сломан/неполон — чинить и повторять (все скрипты). cargo fmt, fmt --check, check/test/clippy --offline, audit --no-fetch, deny check. Baseline: clippy=191 (plain; не --all-targets), новые файлы 0; lib check=118; тесты только растут (1389/0). Security+license+nothing-fabricated.

## Стоп
Все [DONE]; нет [NOT STARTED]/[IN PROGRESS]; оригинал неизменён; MPL-доки/документы/врата/security/license ок; Total duplicates=0.

## Доки
Не читать целиком: grep-якоря+offset-хвосты; append по якорю хвоста. archive/ = полная история в ctx_index, поиск через ctx_search. FINDINGS/FUNCTIONS = шапка+индекс+2 батча; на 3-м старый → архив. TODO.md = только [NOT STARTED].

## Checkpoint (B034)
B001–B034 done; queue 3074: DONE=661/NOT_STARTED=2413; compare: original=2598/Rust=642/direct=49/canon=388/remaining=2198/24.71%; тесты 1389/0; dups=0; audit/deny ok; оригинал 0/0. Открытые (не блокируют): ambient .d.ts (366), GLSL f64, RS_FUNC_RE generics.