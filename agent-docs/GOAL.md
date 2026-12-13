# /goal — Clean-room Rust equivalence: ZenBrowserOnRust → rewritten-rust (этап: B059+)

## 1. Миссия и следующие этапы

Порт JS-функций `src/` в `rewritten-rust` с доказуемым соответствием. Батч = 2–3 головы pending-очереди (ранги 1–3 `sort`; правило B034; complex → 1 за батч). B001–B068 завершены; очередь после B068 — 2833 позиций (метки батчей очереди B061..B1813 — пересчёт после каждого батча). Этапы: (a) B069+ — головы очереди; новая голова (ранги 1–3, все medium → кластеры body-similarity): Q0403 `copyBuildInfo` (`src/zen/about/zen-about.js:124`, medium size=9), Q0408 `initUpdater` (`zen-about.js:180`, medium size=15), Q0406 `initLinks` (`zen-about.js:153`, medium size=19); (b) батч stale-Q-ID (×162).

## 2. Жёсткие правила

- `src/`/`engine/` (оригиналы) не трогать; код не копировать; проектные python-скрипты не запускать (inline `python3 -c` разрешён).
- CLI/вывод/exit-коды/regex'ы — дословно; фиксы багов только с регрессионными тестами; quirks порта — записывать в FINDINGS, не чинить (кроме §5).
- MPL-2.0 + `Changed: clean-room` заголовки на новом коде.
- Среда: dash (без PIPESTATUS); compare-progress только из корня проекта; все cargo с `--offline`, кроме `cargo fmt`; инструмент `./target/debug/rewritten-rust` (exit 0=ok).

## 3. Процедура батча

1. Наблюдение оригиналов: тело, JSDoc, потребители, семьи одноимённых sibling'ов. Divergent-семья: каноническое имя — на голове очереди, сёстры — module-prefixed; аудит flip'ит все строки по canonical-имени (DONE = имя, эквивалентность НЕ проверена).
2. Дизайн: один носитель на набор членов (существующие — AS-IS); швы — `impl Fn`-handles; семантику непортированных зависимостей и nullish-строки не фабриковать.
3. Код + тесты: 7 на функцию (unit + исчерпывающий домен/независимый эталон + чистота + security + family/edge-пины).
4. Документы: TODO.md (удалить строки) → TODO\_DONE.md (дописать в конец, порядок очереди) → FINDINGS.md (секция \~10–15 строк) → FUNCTIONS.md (3 секции) → ротация последних 2 батчей в архив + индексы → ре-индексация в ctx\_index → грамматическая вычитка appended-русского + токен-проверка на диске.
5. Отчёт по-русски, заканчивается ровно `**BATCH BXXX - ЗАВЕРШЁН!**`.

## 4. Врата (после каждого батча; при провале — чинить и повторить)

Порядок: `compare-progress` → `cargo fmt`+`fmt --check` → `check --offline` (lib=baseline) → `test --offline` (новые тесты по имени) → `clippy --offline` (=baseline; не `--all-targets`) → `audit-functions --root` ×2 байт-идентично (stdout/queue A==B; Q-ID diff=0; sort 1..N) → `cargo audit --no-fetch` + `cargo deny check` → `check-duplicates` ПОСЛЕДНИМ (после всех правок доков): default root, `--self-test`, `--check-function` на каждое новое имя (duplicates: 0) → чистота оригинала (porcelain+diff пусты).

## 5. Функция не в TODO — баг .rs-скрипта (правило пользователя)

Найдена функция, которой нет в TODO/очереди, — выяснить, почему её не нашёл .rs-скрипт поиска: найти и исправить баг, улучшить скрипт, перезапустить и убедиться, что новая версия находит новую функцию и её зависимости (с большой вероятностью зависимости будут и в других функциях). Обновить TODO и общее количество функций, отсортировать по сложности; на основе новых данных составлять батчи или, если функции слишком большие, работать по одной. Принцип: исправлять баги, улучшать скрипты.

## 6. Baselines (после B068; дельту фиксировать каждый батч)

Тесты 2077/0; clippy 192 (A/B-метод против HEAD — см. дельту B067); check 118; compare-progress: 2655/757/58/492/2151 (28.51%); очередь: DONE=380/NOT\_STARTED=2833.

Дельта B068 (destroy/openLink/updateVersion → `zen/about/update_ops.rs`, test-citation пути; головы рангов 1–3): тесты +21 (2056→2077, 3 файла ×7: `zen_about_destroy_tests.rs`, `zen_about_open_link_tests.rs`, `zen_about_update_version_tests.rs`); ok-бинари 333 (331 tests/*.rs + lib + main; +3 новых тест-бинаря); compare-progress Δ+2 rust (755→757 — новое имя `destroy` уже было в множестве имён через старый stub-counterpart; open_link/update_version новые) / нормализация +2 (490→492) / remaining −2 (2153→2151); ровно 3 flip'а Q0396/Q0407/Q0411→DONE (R4 test-citation, ложный DONE=0, reason-only changes=0); побочный эффект: 5 других исходных строк с каноническим `destroy` (Q0747/Q1423/Q1463/Q1932/Q2176 — другие файлы) переведены из stub_demoted в collision_unconfirmed (164→158, 299→304) — появился реальный counterpart, цитат для их файлов нет — корректно NOT_STARTED до их батчей; TODO.md −2 строки (:1515 open_link, :2220 update_version) + TODO_DONE.md +2 (конец; `destroy` — строки в TODO нет, TODO_DONE уже имеет DONE :153 — no-op); метки очереди B061..B1813 (1753 метки; до B068 по записи B067 — B061..B1816/1756: перестейдж тулзой); clippy 192 = baseline Δ0 (A/B-метод); тесты 21/21 с первого прогона, предкомпиляционные фиксы: dangling-темпорары (&String.repeat внутри vec! — пред-связанные String ×3) и порядок формата даты в эталоне (" ({date})"); stub-micro safe проверен через ALNUM_RUN_RE = [A-Za-z0-9]+ (подчёркивание не alnum — тело destroy = 7 нормализованных токенов >3, sim с оригиналом ≈ 0.5+); остальные врата = baseline. Детали — FINDINGS «B068».

Дельта B067 (update/stopUpdateChecks/addEventListener → `zen/about/update_ops.rs`, test-citation пути; головы рангов 1–3): тесты +21 (2035→2056, 3 файла ×7: `zen_about_update_tests.rs`, `zen_about_stop_update_checks_tests.rs`, `zen_about_add_event_listener_tests.rs`); ok-бинари 330 (328 tests/*.rs + lib + main; +3 новых тест-бинаря); compare-progress Δ+1 rust (754→755 — новое имя только stop_update_checks; update/add_event_listener уже в множестве имён через существующие вхождения) / нормализация +1 (489→490) / remaining −1 (2154→2153); ровно 3 flip'а Q0410/Q0401/Q0409→DONE (R4 test-citation, ложный DONE=0, reason-only changes=0); TODO.md −1 строка (:2028 stop_update_checks) + TODO_DONE.md +1 (конец; `update`/`add_event_listener` — строк в TODO нет, TODO_DONE уже имеет DONE :426/:81 — no-op); метки очереди B061..B1816 (1756 меток; до B067 по записи B066 — B061..B1817: перестейдж тулзой); clippy A/B против HEAD (stash) 192=192 Δ0 новых — записанные «191» расхождение метода подсчёта (grep -cE "^warning: |^error" включает summary-строку rustc); дизайн-заметки: clippy manual_map (match → .map(), тело всё ещё >3 токенов — stub-micro safe), clippy type_complexity (type alias UpdateCheckSeams), E0382 (prop_token move в два замыкания → clone ×2), E0308 (unsize-коэрция потеряна через let без аннотации); Q0401 — строка очереди коллсайт (:104), не определение (quirk записан, не чинится); остальные врата = baseline. Детали — FINDINGS «B067».

Дельта B066 (_buildModsList → `zen/mods/marketplace.rs`, test-citation путь; complex → 1 за батч): тесты +7 (2028→2035, `zen_mods_build_mods_list_tests.rs`); ok-бинари 327 Executable (325 tests/*.rs + lib + main; +1 новый тест-бинарь); compare-progress Δ+1 rust (753→754) / нормализация +1 (488→489) / remaining −1 (2155→2154); ровно 1 flip Q0015→DONE (ложный DONE=0, reason-only changes=0); TODO.md −1 строка (:272) + TODO_DONE.md +1 (конец); метки очереди B061..B1817 (1757 меток; до B066 по записи B065 — B061..B1818: метка B061 у Q0015 снята вместе с DONE); дизайн-заметки: E0310 (arm_timeout → 'static для Rc), E0505 (menulist borrow+move в add_listener → clone ref-аргумента), FnOnce-в-цикле → Fn ×2 (get_mod_preferences, set_l10n_attributes_named), Rc-move в move-замыканиях → локальные clone ×3, clippy needless_borrow ×2 (&&str → &str); остальные врата = baseline. Детали — FINDINGS «B066».

Дельта B065 (init → `zen/mods/marketplace.rs`, test-citation путь; complex → 1 за батч): тесты +7 (2021→2028, `zen_mods_init_tests.rs`); ok-бинари 327; compare-progress Δ+0 (753 без изменения — `init` duplicate имя: 4 Rust-вхождения, HashSet уникальных имён; rewritten-path-представитель folders_manager.rs:15); ровно 1 flip Q0001→DONE (ложный DONE=0, reason-only changes=0); TODO.md/TODO_DONE.md — no-op (отдельной строки `init` в TODO.md нет — только семейство init_*; TODO_DONE.md уже имеет `init` DONE :241); метки очереди B061..B1818 (перестейдж тулзой, до B065 по записи B064 — B061..B1819); дизайн-заметки: E0310 (boxed-листенер → 'static-границы), E0277×5 (single-expression хэндлы → block body), E0061/E0308 (тест-хэндлы); остальные врата = baseline. Детали — FINDINGS «B065».

Дельта B064 (_importThemes/_initDisableAll/_exportThemes → `zen/mods/marketplace.rs`, test-citation пути): тесты +21 (2000→2021, 3 файла ×7: `zen_mods_import_themes_tests.rs`/`zen_mods_init_disable_all_tests.rs`/`zen_mods_export_themes_tests.rs`); ok-бинари 326; compare-progress Δ+3 rust (750→753) / нормализация +3 (485→488) / remaining −3 (2158→2155); ровно 3 flip'а Q0004/Q0012/Q0014→DONE (ложный DONE=0, reason-only changes=0); TODO.md −3 строки + TODO_DONE.md +3; дизайн-заметки: E0382 (двойной set_input_attribute → FnMut+mut), E0310 (boxed-колбэки → 'static-границы), clippy::too_many_arguments → #[allow] (прецедент tools/mod.rs:301); остальные врата = baseline. Детали — FINDINGS «B064».

Дельта B063 (_checkForThemeUpdates/modsList/_initImportExport → `zen/mods/marketplace.rs`, test-citation путь; допись пропущена при B064-хирургии — восстановлено при B065-хирургии): тесты +21 (1979→2000, 3 файла ×7: `zen_mods_check_for_theme_updates_tests.rs`/`zen_mods_mods_list_tests.rs`/`zen_mods_init_import_export_tests.rs`); ok-бинари 323; compare-progress Δ+3 rust (747→750) / нормализация +3 (482→485) / remaining −3 (2161→2158); ровно 3 flip'а Q0006/Q0007/Q0003→DONE (ложный DONE=0, reason-only changes=0); очередь после B063: DONE=369/NOT_STARTED=2844; TODO.md −3 строки + TODO_DONE.md +3 (rust-имена check_for_theme_updates/mods_list/init_import_export — конец TODO_DONE); остальные врата = baseline. Детали — FINDINGS «B063» (`archive/FINDINGS_batches_B063.md`).

Дельта B062 (checkForUpdateClick → `zen/mods/marketplace.rs`, test-citation путь): тесты +7 (1972→1979, `zen_mods_check_for_update_click_tests.rs`); ok-бинари 320; compare-progress Δ+1 rust (746→747) / нормализация +1 (481→482) / remaining −1 (2162→2161) — имя checkForUpdateClick впервые совпало (до B062 отсутствовало в Rust); Q0002 единственный flip (ложный DONE=0, reason-only changes=0); TODO.md:348 удалена + TODO_DONE.md дописан в конец (первая допись с B060); дизайн-заметка: E0277 → `E: ?Sized` (тест→исправление→тест); остальные врата = baseline. Детали — FINDINGS «B062».

Дельта B061 (removeMod/disableMod/enableMod → `zen/mods/marketplace.rs`, test-citation путь): тесты +21 (3 файла ×7: `zen_mods_remove_mod_tests.rs`/`zen_mods_disable_mod_tests.rs`/`zen_mods_enable_mod_tests.rs`); ok-бинари 319; compare-progress Δ=0 (три canonical-имена уже присутствовали в Rust через mock'ы ZenMods → name-based extracktu не remaining); Q2032-Q2034 — только flip reason (stub-body → collision sim<0.60), статусы не менялись; остальные врата = baseline. Детали — FINDINGS «B061».

Пост-B060 FIX (collision guard): DONE присваивается только при УНИКАЛЬНОМ canonical name среди оригинальных вхождений; 472 коллидирующие DONE-строки отозваны в NOT\_STARTED (false DONE=0, предсказание 375/472/2838 сошлось с фактом). Метод и проверки — FINDINGS «Collision guard (post-B060 fix)».

Пост-collision-guard FIX (confirmation cascade): каскад R1–R4 (ambient / empty-original mirror / all-stub demotion / test-citation + sim-winner T=0.60) + `seq_ratio_nojunk` (autojunk-фикс метрики) + сортировка по модулям + батчинг B061..B1827; DONE 375→362 (ложные stub-DONE понижены, 21 sim-winner подтверждён — прогноз == факт), false DONE=0 (независимый верификатор). Метод и проверки — FINDINGS «Confirmation cascade».

Пост-каскад FIX (ретроактивная компрессия заметок): 261 блок заметок src+tests сжат до ≤2 строк (маркер+суть+pointer; 4172→521 строк, −87%; 79 файлов; `//!`-хедеры 21 блок пропущены, `src/tools/**` не сжимается); 64 детали без архивного дома перенесены в FUNCTIONS.md (секция «Сжатые заметки», line-номера ре-анкорены LCP-матчером, unresolved=0). Побочный эффект: '#' убран из doc-комментариев → известный ATTR_STRIP-bug (очередь, pending fix) частично разряжен: cp\_invisible 14→9, 5 zen-функций стали видимыми (apply\_batch, set\_data, activate\_media\_controls, active\_workspace\_element, detached\_browser) → compare-progress 733→746 Rust-имён, remaining 2166→2162 (27.61%→28.10%) — благоприятная сходимость, не регрессия (все врата зелёные; тесты 1951/0 без изменений). Метод и проверки — FINDINGS «Retroactive note compression».

## 7. Политика доков

Главные доки не читать целиком — grep-якоря и offset-хвосты. Секции батчей FINDINGS/FUNCTIONS — по одной огромной строке. Архивы — в `ctx_index`. `FUNCTION_QUEUE.md` — tool-managed, только grep. Строка перед `#[attr]`/сигнатурой — без mid-line `#` (ATTR\_STRIP-hazard).

## 8. Quirks и отложенные дизайны (не чинить / не блокируют)

1 скрытое имя (ATTR\_STRIP); 1-байтовый `agent-docs/compact_mode.md` (ждёт решения); stale-Q-ID×162. Отложены: FILE\_GROUPS, Q1598, Q1436, Q1391, Q1387, Q1482/Q1434, Q1414, filterTitle/tabMenu/searchPlaceholder siblings, Q0752, Q0814, Q1176.

## 9. Чекпоинт-дисциплина

В конце батча обновлять §6. Открытые вопросы (не блокируют): ambient `.d.ts` (366); GLSL f64; вложенные generics в `<>`.
