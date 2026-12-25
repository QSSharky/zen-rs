# CONVENTIONS.md — Реестры конвенций батчей

Единый источник конвенций портинга (решение пользователя 2026-12-18; действует с B271).
Файл переживает компакции сессии; обновляется каждый батч (дельта GOAL «infra/registries»
или в дельте самого батча — закрытие/открытие швов, новые skip-решения, новые классы дефектов).

## 1. Канон имени (правило B269)

- Имя порта = `canonical_name(оригинала)` — реализация `src/tools/mod.rs:184`:
  camel-split на границах lower/digit→upper (`([a-z0-9])([A-Z])` → `$1_$2`),
  не-алфавитные → `_`, lowercase, трим `_` с краёв.
- Префикс `#` (приватная конвенция JS) ДРОПИТСЯ (B171).
- АКРОНИМ-СЛИЯНИЕ: последовательные capitals НЕ делятся (в canonical_name нет
  правила RE_CAPS_PAIR): `resolveWorkspaceFromCLIString` → `resolve_workspace_from_clistring` (B123).
- ПОРЯДОК слов сохраняется — семантическая перестановка недопустима:
  `handleMouseMove` → `handle_mouse_move`, НЕ `handle_move_mouse` (B269 инцидент).
- Прецеденты: B092 (get_single_rgbcolor), B123 (АКРОНИМ-РЕКУРРЕНЦИЯ), B269 (handle_mouse_move),
  B079-tail (tear_down).
- **Пре-чек (правило R3)**: перед именованием порта — `python3 scripts/canonical_precheck.py
  "<оригинал>" <имя-порта...>` — точная реплика Rust-алгоритма; ловит класс ренейма ДО гейтов.

## 2. Конвенции швов

- Чтения event/field → ПАРАМЕТРЫ (host-extract): `initialized`, `current_dissolve_index`,
  `pool_size` (`#dissolvePoolSize` никогда не пишется — host-invariant → параметр).
- Записи host-state → швы `impl FnOnce(значение)`.
- Вызовы DONE-портов ТОГО ЖЕ модуля = BARE-шов (`impl FnOnce()` — B255/B267 конвенция,
  НЕ прямой вызов): preview_zap → cancel_zap (Q0653 требует set_state — здесь недоступен),
  show_highlight (Q0584 host-wired).
- DONE-порты ДРУГИХ модулей — host-wired через bare-шов (B257: flat-export для zap-семьи
  ОТМЕНЁН — в тестах полный путь `rewritten_rust::zen::boosts::zap_overlay_ops::<fn>`).
- Async-тела: B205/B257 host-resolved-seam конвенция — promise НЕ моделируется;
  await = шов, возвращающий РЕШЕННОЕ значение; async-возврат = plain u64.
- rAF/deferred-тела: 'static-швы захватываются через Box (B267/B268 прецедент).
- Лог-паттерн: `RefCell<Vec<String>>`; для 'static-швов — `Rc<RefCell<Vec<String>>>`
  с pre-clone против E0382.
- Семантику непортированных зависимостей и nullish-строки НЕ фабриковать (GOAL §2 п.2).
- Точечный `#[allow(clippy::too_many_arguments)]` при >7 аргументов;
  `#[allow(clippy::explicit_counter_loop)]` — если counter — шлюз cap, не индекс (tools/mod.rs).

## 3. Конвенции носителей

- DOM-элемент = u64 handle; falsy/null element = handle 0 (конвенция харнесса).
- Selection/список носителей = `Vec<u64>` (get_selection Q0599 прецедент).
- Пары ключ-значение = `Vec<(&str, String)>` / `Vec<(&str, usize)>` (assign_style B269;
  entries B270 — члены НАБЛЮДАЮТСЯ на позиции конструирования).
- px = `format!("{}px", v)`; DOMRect = 4-tuple (left, top, width, height).
- JS null не representable → `""` (пустая строка) — дивергенция записывается в FINDINGS.
- Opaque-маркер = юнит-структа (ZapBarEntry child_ops:60 — chrome-сторона;
  члены НЕ фабрикулись на позиции-владельце).

## 4. Конвенции тестов

- ≥7 тестов/функция (unit + домен/эталон + purity + security + family/edge);
  size>20 очереди → пер-веточный `branch_<case>` (правило 2026-12-15).
- Бин: `tests/zen_boosts_<fn_name>_tests.rs` (префикс = модуль); MPL-2.0 +
  «Changed: clean-room» заголовок + `#![forbid(unsafe_code)]`.
- `panic!` ЗАПРЕЩЁН; `unwrap()` → `.expect("msg")`; `#[should_panic]` допустим;
  catch_unwind допустим.
- Имена тестов: `unit_*` / `behavioral_*` / `edge_*` / `purity_1000_*` / `branch_<case>`.
- Порт, ЗАКРЫВАЮЩИЙ шов DONE-соседа → CHAIN-WITNESS тест (B269/B270 прецедент:
  host-wire DONE-сестры инстанцирует новый порт end-to-end).
- Ассерции: `assert_eq!/assert!` с msg-аргументом.
- Общие примитивы харнесса (архи C4, 2026-12-19): `tests/common/mod.rs` —
  `new_leg_log` / `assert_legs` / `purity_twice` / `purity_x1000`; модуль
  подключает генератор (`new_test_bin.py --harness`:
  `#[path = "common/mod.rs"] mod harness;` + use). СТАРЫЕ бины не мигрируются
  (стабильность baseline); примитивы — только для НОВЫХ бинов; ≥7/fn не
  отменяется (примитивы заменяют клей, тела тестов — по поведению).
- Полный сьют запускать В ФОНЕ через инструмент `shell` с `background: true`:
  OpenCode уведомляет о завершении, поллинг не нужен; `background`-параметр
  `ctx_execute` уведомления НЕ гарантирует (урок 2026-12-21, INTEGRATION-1).
  Сырой вывод сьюта сохранять в файл (`/tmp/opencode/<tag>_suite.txt`), итоги
  — awk по футеру `test result:` (сумма passed/failed + число бинов).

## 5. Конвенции проб

- `bNNN_probe.js` в /tmp/opencode/ — Node v24 host-language РЕИМПЛЕМЕНТАЦИЯ
  (наблюдаемого control flow; НЕ запуск оригинального кода).
- Дефекты пинов чинятся ДО портов. Серия: B258–B270 чистая по итогу;
  дефекты: B264: 3, B265: 2, B268: 1, B269: 1 (S9 харнесс), B270: 0.
- Чек-лист ПОВТОРЯЮЩИХСЯ классов дефектов харнесса (проверить перед запуском):
  1. пин ассертит ТОЛЬКО свои ноги, а не все log-строки (B269 S9);
  2. purity-итог: число ног ПОСЧИТАНО до ассерта (B269 10-vs-11 —
     assign_style+assign_keys = ДВЕ log-ноги);
  3. порядок аргументов хелпера харнесса = порядок сигнатуры порта (B270 run_update).

## 6. Чек-лист компиляционных ошибок F (перед написанием тестов)

- E0593 — арность замыканий швов: пример B247 get_or_create/sync = 1 арг `|_| {}`,
  set = 3, notify = 2.
- E0596 — FnMut-параметр требует объявления `mut` (B270 count_query).
- E0716 — временный Ref: связать `let legs = log.legs.borrow();` ДО filter-collect.
- E0382 — move-before-reuse кортежа; Rc-лог — pre-clone.
- E0106 — lifetime для url-шва.
- `unwrap()` → `.expect("msg")` (B134/B142); `panic!` ЗАПРЕЩЁН (B193).

## 7. Нотация deepscan

- Устоявшаяся нотация HEAD: — – → ← ∞ × ± ≥ ≤ «» − (0x2212) § кириллица é ü;
  в ДОКАХ символы U+0394/U+2261/U+2208 — только контекст (новые НЕ писать).
- CJK (включая Hangul) ЗАПРЕЩЁН в коде и доках (B270 инцидент — корейский слог в кириллическом
  слове; пойман deepscan'ом до коммита).
- Greek в commit-msg ЗАПРЕЩЁН (scriptcheck; B270 инцидент — пойман).
- Дефисные компаунды — устоявшаяся нотация; MIXED-script слова БЕЗ дефиса — scriptcheck.
- Deepscan запускается на: код-дифф + новые файлы + док-дифф (только ADDED-строки;
  контекст HEAD не считается).

## 8. SKIP-РЕЕСТР (головы НЕ переоценивать)

| Q-ID | Имя | Файл:строка | Категория | Причина/прецедент |
|------|-----|-------------|-----------|-------------------|
| Q0660 | forEach | ZenZapOverlayChild:238 | R1 lambda-хвост | тело покрыто tear_down (B079-tail) |
| Q0539 | forEach | ZenBoostsManager:271 | R1 lambda-хвост | тело покрыто load_boosts_from_store (B079-tail) |
| Q0608 | forEach | ZenSelectorComponent:723 | R1 lambda-хвост | B258 решение |
| Q0454 | forEach | ZenBoostsEditor:192 | R1 lambda-хвост | покрыт портом uninit (B295) |
| Q0652 | forEach | ZenZapOverlayChild:125 | R1 lambda-хвост | async-колбэк внутри handleZap (B006-B015 DEFERRED) |
| Q0655 | map | ZenZapOverlayChild:171 | R1 lambda-хвост | покрыта циклом update_zap_list (B270) |
| Q0642 | markup | ZenZapDissolve:542 | R1-голова | B258 решение |
| Q0570 | Promise | ZenBoostsManager:990 | Promise-класс | fabrication-prone (B006-B015 SKIPPED) |
| Q0572 | Promise | ZenBoostsManager:1026 | Promise-класс | fabrication-prone |
| Q0618 | main | ZenZapDissolve:13 | R1-голова | entry-point, B258 решение |
| Q0627 | main | ZenZapDissolve:105 | R1-голова | entry-point (VERT-твин), B292 решение (прецедент Q0618/B258) |
| Q0609 | connectedCallback | ZenZapBar:24 | lifecycle-стаб | B258 решение |
| Q0610 | disconnectedCallback | ZenZapBar:31 | lifecycle-стаб | B258 решение |
| Q0535 | deleteBoost | ZenBoostsManager:169 | R1-голова | B258 решение |
| Q0579 | markup | ZenSelectorComponent:180 | R1-голова | B258 решение |
| Q0587 | tearDown | ZenSelectorComponent:329 | коллизия | sim 0.13 < 0.60 (B079-tail ложный flip) |
| Q0548 | clear | ZenBoostsManager:462 | стаб R3 | B258 решение |
| Q0601 | cssescape | ZenSelectorComponent:601 | R1 lambda-хвост | CSS.escape — host-side браузерная API (FFI); покрыт швом css_escape порта get_selection_path (B306) |
| Q0602 | isValidNode | ZenSelectorComponent:604 | lambda-кластер | материализован инлайн в порту get_selection_path (B306; B258-решение) |
| Q0603 | nthChild | ZenSelectorComponent:615 | lambda-кластер | материализован инлайн в порту get_selection_path (B306; B258-решение) |
| Q0604 | getIdentification | ZenSelectorComponent:634 | lambda-кластер | материализован инлайн в порту get_selection_path (B306; B258-решение) |
| Q0580 | fragment | ZenSelectorComponent:205 | fragment | B258 решение |
| Q0643 | fragment | ZenZapDissolve:551 | fragment | B258 решение |
| Q0605 | traverse | ZenSelectorComponent:647 | traverse | материализован инлайн в порту get_selection_path (B306; B258 решение) |
| Q0682 | forEach | ZenBoostsChild:366 | attribution | порт sweep_set_unhide_attribute (B303); canonical-name-collision forEach ×43; sim 0.31 < 0.60; R4 требует canonical for_each в импортах — name-miss (Q0587/Q0454 прецедент: строка остаётся NS) |
| Q0684 | forEach | ZenBoostsChild:376 | attribution | порт sweep_remove_unhide_attributes (B303); sim 0.41 < 0.60 — тот же механизм |
| Q0685 | forEach | ZenBoostsChild:377 | attribution | порт sweep_remove_unhide_per_selector (B303); sim 0.29 < 0.60 — тот же механизм |
| Q0691 | forEach | ZenBoostsParent:38 | lifecycle-stab | constructor actor-lifecycle (super + bind + addObserver — host-side); B258 lifecycle-stab класс (Q0609/Q0610 прецедент) |
| Q0693 | forEach | ZenBoostsParent:47 | R1 lambda-хвост | покрыт портом did_destroy (B304 — лупа инлайн; Q0454/Q0660 прецедент) |
| Q2493 | forEachWindowSync | ZenGradientGenerator:2004 | R1 lambda-хвост (call-site) | call-site артефакт: атрибутированная «функция» = лямбда-хвост внутри onWorkspaceChange (Q2492 NS, complex s303); реальное определение forEachWindowSync = Q0734 DONE (for_each_window_sync multi_window.rs:184); sim 0.10 < 0.60; attribution unconfirmed; B400-решение (кандидат B309; B12) |

Отклонённые КОМПОЗИЦИИ (не скипы — не предлагать без нового аргумента):
- ShareDialog init-пара Q0425/Q0426 — отклонена ДВАЖДЫ (async×2 + NS×2);
- updateTooltips Q0613 — async + entries-identity race;
- editor-головы #23/#26 (Q0488/Q0495) — связь «НЕТ» (B268 прецедент).
- Q0640 content (ZenZapDissolve:526) — canonical-name-collision + ffi (Cu.isDeadWrapper) + tied max body-sim=0.22 + attribution unconfirmed (B294 отказ; профиль Q0577).

## 9. РЕЕСТР ОТКРЫТЫХ ШВОВ (DONE-порт → шов → чем закрывается)

Открытые (NS-кандидаты — сильнейшие связи для будущих батчей):

| Q-ID | Метод (шов) | Порт-владелец шва | Модуль | Чем закрыть |
|------|-------------|-------------------|--------|-------------|
| Q0458 | initCodeEditor | on_save_boost_click | editor_ops.rs | порт initCodeEditor |
| Q0569 | exportBoost | on_font_change | editor_ops.rs | порт exportBoost |
| Q0580 | fragment | handle_page_change | selector_ops.rs | см. SKIP-реестр (fragment) |
| Q0634 | loadTexture | dissolve (Q0639) | zap_dissolve.rs | порт Q0634 |
| Q2949 | invalidate (шов «invalidate: impl FnOnce()») | observe | tracker_ops.rs | порт invalidate — строка canonical-name-collision (B060-страж; голова Q2497 DONE) |
| Q2037 | installMod (шов «install_mod: impl FnMut(u64)» — NEVER-THROWS квирк: полный внутренний try/catch :636-657 владеет ВСЕМИ сбоями; единственный источник броска в try check_for_mod_changes — нога exists) | check_for_mod_changes | lifecycle.rs | порт Q2037 (s=24 medium — кандидат следующего батча; B242 DEFERRED-список) |
| Q2009 | getEnabledMods (шов «get_enabled_mods» — rebuild: impl FnOnce() -> Vec<StylesheetModInput>, reject host-side: getMods-нога без порта catch; init (B205): impl FnOnce() -> Result<Vec<ModsMapInput>, String> — reject в catch) | rebuild_mods_stylesheet; ops::init | stylesheet.rs; ops.rs | порт Q2009 (s=23 — кандидат ops-семьи; pref-нога + warn-шаблон VERBATIM) |
| Q2010 | setDefaults (шов «set_defaults: impl FnOnce(&[ModPrefsEntry])») | rebuild_mods_stylesheet | stylesheet.rs | порт Q2010 (s=48 — итератор preferences {type, property, defaultValue}) |
| Q2011 | writeToDom (шов «write_to_dom» — rebuild: impl FnOnce(&[ModPrefsEntry]); init (B205): impl FnOnce(&[ModsMapOutput])) | rebuild_mods_stylesheet; ops::init | stylesheet.rs; ops.rs | порт Q2011 (s=78 — DOM-тяжёлый; Q2012 map :185 внутри) |

Закрытые (хроника):

| Q-ID | Шов | Closed |
|------|-----|--------|
| Q2008 | map (шов «map_one» в rebuild_mods_stylesheet инкапсулировал тело лямбды :87-96 + вызов getModPreferences) — закрыт портом B205 (ops.rs; ДВОЙНАЯ атрибуция Q2008 :87 == Q2028 :500 — ОДИН порт ops::map на обе атрибуции — B203 literal-name политика отвергает префиксные двойники; воркер get_mod_preferences — шов (B204 insert_stylesheet read_stylesheet / B203 lifecycle::map request_mod прецедент — порт-воркер НЕ-pure = шов); Promise.all-семантика: ВСЕ воркеры исполняются, первый reject (input-order — time-order дивергенция записана) сбрасывает outputs; NON-FLAT (литеральное имя map занято lifecycle.rs — QUESTIONS B203)) | B205 |
| Q2025 | getModPreferences (map_one-шов инкапсулировал вызов :88; exists-нога без try) — закрыт портом B205 (ops.rs; FLAT — твинов нет; exists-нога ВНЕ try — reject Result-нога пропагируется вверх (catch внутри цепочки — init — B204 chrome.css host-side прецедент покрывает catch ВНЕ семьи); falsy-гард None + Some(«») B238; catch-шаблон VERBATIM + «undefined»-нога (B203 warn-прецедент); Q2026 filter — ПРЯМОЙ PURE-вызов (B203 compare_versions); 3-арг join-шов (lib.rs mods_root_path прецедент — «preferences.json» VERBATIM port-side)) | B205 |
| Q0453 | uninit ← handle_close (editor_ops.rs:1130 — шов «uninit: impl FnOnce()», FIRST leg ALWAYS) — закрыт портом B295 (editor_ops.rs; 4 параметра = 1 скаляр self_handle + 3 шейва: uninit_color_picker FnOnce + remove_picker_observer FnOnce + remove_observer Fn(u64,&str) TWO-argument FFI call-shape — spaces_lifecycle.rs:141 прецедент, B171 capture-form альтернатива записана; OBSERVERS const ×6 port-side (:15-22 вербатим — kill-editor FIRST, theme-change LAST); Q0454 forEach lambda-хвост → SKIP §8 (Q0608-прецедент — луп инлайн); CHAIN-WITNESS: РЕАЛЬНЫЙ uninit_color_picker (Q0483 — 8 внутренних ног) + РЕАЛЬНЫЙ remove_picker_observer (Q0479 — mirror guard added=false → ноль ног); flat re-export НЕ — canonical path zen::boosts::editor_ops::uninit (B290/B121/B172/B273 цепь) | B295 |
| Q1253 | closeGlance ← handleMainCommandSet (Q1213 :251) + onOverlayClick (Q1217 :298) + onTabClose (Q1277 :1658) + manageTabClose (Q1279 :1700) + finishOpeningGlance (Q1285 :1821) — шейв был НЕЗАРЕГИСТРИРОВАН (seam-scan аудит b287_seam_scan.py T1-пул дал ×4 — Q1285 ПРОПУЩЕН; верифицировано 5 коллсайтов); закрыт портом B289 (manager_lifecycle.rs; 16 параметров = 7 скаляр + 9 шейвов; Option<u64> return — JSDoc Promise|undefined; ?. -цепочка host-extract; шейвы = JS call-shape — B287-прецедент; формы owner-шейвов РАЗНЫЕ — 4 формы, host-bridge-фаза согласует); CHAIN-WITNESS: РЕАЛЬНЫЙ handle_confirmation_timeout (Q1256 — внутренние ноги + guard-3 early return) | B289 |
| Q0516 | windowImportAnimation ← on_load_boost_click (editor_ops.rs:631 — ТРЕТЬЯ нога триады set_current → update_all_visuals → window_import_animation) — шейв был НЕЗАРЕГИСТРИРОВАН (registry gap: объявлен в DONE-порту, отсутствовал в §9 — пойман head_scan #34); закрыт портом B286 (editor_ops.rs; Box 'static rAF-шейв + Vec<u64> promise-шейв — promise НЕ моделируется B205/B257); CHAIN-WITNESS встроен: РЕАЛЬНЫЙ on_load_boost_click вокруг РЕАЛЬНОГО порта (20 ног; None-guard → 0) | B286 |
| Q0492 | setDotPos ← on_mouse_move (Q0484 :1611, animate=false) + on_theme_picker_click (Q0491 :1095, !wasDragging) — шейвы были НЕЗАРЕГИСТРИРОВАНЫ (второй registry-gap класса Q0516 — пойман seam-scan аудитом b287_seam_scan.py: 44 T1-реальных незарегистрированных швов = standing-пул); закрыт портом B287 (editor_ops.rs; 18 параметров; SetDotPosWritten written-state; atan2 round-trip + lastDot RAW-write квирки); CHAIN-WITNESS ×2: РЕАЛЬНЫЙ on_mouse_move (18 ног) + РЕАЛЬНЫЙ on_theme_picker_click (16 ног) | B287 |
| Q0521 | updateAllVisuals ← on_load_boost_click + reset_boost + load_boost (editor_ops.rs) — закрыт портом B285 (editor_ops.rs); CHAIN-WITNESS встроен: ВСЕ 11 callee — РЕАЛЬНЫЕ DONE-порты (10 visual Q0462/Q0476/Q0481/Q0493/Q0495/Q0501-Q0504/Q0508 + get_empty_boost_entry Q0536; тест заводит РЕАЛЬНЫЕ update_dot + update_circle_radius в consecutive-шейвы) | B285 |
| Q0565 | boostDataFromShared ← on_boost_info_button_pressed + on_get_pressed (share_dialog.rs) — закрыт портом B284 (manager_ops.rs); CHAIN-WITNESS встроен: ВСЕ 3 callee — РЕАЛЬНЫЕ DONE-порты (get_empty_boost_entry Q0536 + sanitize_shared_css B283 + is_safe_shared_selector Q0568) | B284 |
| Q0498 | initArcSVG ← update_arc_fill (B278, editor_ops.rs) — закрыт портом B279; CHAIN-WITNESS с РЕАЛЬНЫМ update_arc_fill (структура == запросы) | B279 |
| Q0593 | setSelectorComponentPosition ← show_selector_component (Q0592, :191) + handle_page_change (Q0595, :238) — КОРРЕКЦИЯ владельца: открытая таблица указывала «get_element_by_id + show_selector_component» (B272-прецедент); CHAIN-WITNESS D6 | B276 |
| Q0635 | bindParameters ← dissolve (Q0639, zap_dissolve.rs) — same-batch-порт + CHAIN-WITNESS D6 | B274 |
| Q0508 | updateFontButtonVisuals ← on_font_change (Q0507, editor_ops.rs:800) — КОРРЕКЦИЯ: столбец владельца указывал on_toggle_disable, реальный владелец on_font_change (:807 «FIRST trailing leg»; on_toggle_disable владеет швом Q0503) | B272 |
| Q0629 | initialize (ZapDissolve) ← initialize_elements (Q0629) + create_program (Q0631) | B271 |
| Q0654 | updateZapList ← initialize (Q0647) + unzap + on_zap_update (Q0650) | B270 |
| Q0584 | showHighlight ← Q0583 update_highlight (generic `<S>` → Vec<u64>) | B269 |
| Q0599 | getSelection ← selector_ops кластер | B269 |
| Q0436/Q0438/Q0439/Q0446 | share_dialog сигнатурные швы | ранние батчи |
| Q0460/Q0501/Q0509 | editor_ops reset/save/pickerObserver | ранние батчи |

Правило мейнтенанса: каждый батч двигает строки — закрытый шов → в хронику;
новый вызов NS-функции из порта → новая строка в открытые.

## 10. Поведенческие квирки между батчами (предотвращение противоречий)

Форматирование чисел/строк:
- px = `format!("{}px", v)` (B269 handle_mouse_move/show_highlight);
- f64 Display: целые БЕЗ «.0» — совпадает с JS template literals (B269); Infinity —
  дивергенция записана (теоретический случай);
- JS-числа: js_round/js_sign/js_number_to_string/js_to_fixed — ЕДИНСТВЕННЫЕ источники
  (модуль spaces/ — НЕ изобретать повторно; js_to_fixed exact-rational, B085).

DOM-семантика:
- display «initial» — семейно-вербатим (Q0589/B269: НЕ block/flex);
- DOMRect = 4-tuple (left, top, width, height) (B269);
- falsy element = handle 0 (конвенция харнесса); falsy selector = "" (B270 —
  JS null не представим; дивергенция записывается в FINDINGS).

Async/deferred:
- host-resolved швы: await = шов, возвращающий РЕШЕННОЕ значение; async-возврат =
  plain-значение (B205/B257/B270); promise-моделирование НЕ вводится;
- EAGER-чтение параметра: JS читает флаг внутри deferred-тела → порт читает
  параметр при вызове (B268 disableAllPickers, B270 initialized — дивергенция записана);
- синхронный хвост ПОСЛЕ schedule — B268/B270 cancelZap-прецедент.

Арифметика:
- портовая арифметика с записью дивергенций: JS NaN vs Rust паника (B270 pool_size 0
  modulo — host-invariant поля не фабрикуем);
- индекс = usize; знаковое = i64 (ZapBarState hovered_index B033 прецедент).

Лог/харнесс:
- формат ноги: `leg_name(args)` строкой; purity_1000_* = число_ног × 1000;
- `expect("msg")` с префиксом «guard: ...» на guarded-ветках (manager_ops:1457 прецедент).

## 11. Реестр скриптов (scripts/)

| Скрипт | Назначение | Правило |
|--------|-----------|---------|
| backup_batch.sh | бэкап ПЕРВЫЙ ШАГ батча (4 дока + модуль + mod.rs) | R1 |
| canonical_precheck.py | канон-пре-чек имени порта (реплика tools/mod.rs:184) | R3/§1 |
| metrics_delta.py | авто-транскрипция чисел дельты из выводов гейтов (C6: явные --audit/--fulltest; неизвестный аргумент = ОШИБКА exit 2; недостающий источник = ПРЕДУПРЕЖДЕНИЕ stderr) | R4 |
| deepscan.py | нотация deepscan (гейт = ADDED-строки; CODE/DOCS наборы; whole-file legacy = инфо) | R6/§7 |
| head_scan.py | ранжирование голов (очередь + §8 skip + §9 швы) | R7 |
| gates.sh | механическая цепочка врат: quick/audit/net/dup/originals/tests/deps/progress/full | R8/§4 |
| flip_check.py | верификация флипов очереди (ложный DONE=0) | R9 |
| conventions_lint.py | согласованность реестров §8/§9 с очередью | R10 |
| new_test_bin.py | скелет тест-бина (run_-хелпер = сигнатура порта; --harness — общие примитивы tests/common/, архи C4) | R11/§4 |
| rotate_findings.py | ротация FINDINGS в архив (проверки дословности) | R12/§3.4 |
| generate_site.py | сайт-борд + --self-test (после доковых правок) | §4 |
| mission_lib.py | общие примитивы: canonical_name + parse_queue (единый источник истины; дубли запрещены) | QA-5 |
| archive/audit_functions.py | архивирован (C5, 2026-12-19): legacy python-зеркало (DIVERGED от Rust writer — WARNING B249); канон = Rust audit-functions | — |
| batch_metrics.py | сборщик цифр гейтов для доковой фазы (рычаг G) | G |
| batch_recon.py | recon-паковщик по строке очереди (рычаг G) | G |
| batch_docs.py | single-source рендер доковой фазы: FINDINGS + GOAL-дельта + commit-msg + метка §1 из одного мета-JSON (пример — batch_meta.example.json); режим check = fusion + deepscan (жёстко ДО add) | рычаги A/G, решение 2026-12-19 |
| batch_close.sh | механический хвост закрытия: символ-пречек (ДО add) → add → commit → fetch+rebase → push (redact ghp_) → HEAD==origin → сайт self-test | рычаг D, решение 2026-12-19 |
| archive/check_duplicates.py | архивирован (C5, 2026-12-19): python-скан дублей (зеркало); канон = Rust check-duplicates | — |
| archive/compare_progress.py | архивирован (C5, 2026-12-19): legacy python-аналог бинарного compare-progress (пути cwd-относительны; гейт = бинарь) | — |

Правило мейнтенанса §10/§11: новый межбатчевый квирк → строка в §10; новый скрипт →
строка в §11 + правило в GOAL §3.

## 12. Архитектурные решения (архи-ревизия 2026-12-19)

Источник: HTML-отчёт архи-ревизии — /tmp/opencode/architecture-review-20261219.html
(транзиентный; в agent-docs НЕ копировался: презентационная нотация U+00B7, U+2194,
U+2713, U+2717, U+2248, U+26A0 вне инвентаря deepscan — поймано до коммита);
содержание зафиксировано в этой секции. Grilling loop: раунд 1 — шесть вопросов
(пользователь: «да» ×6), раунд 2 — Q7 + план A–E (question tool). Коммиты:
A d73ebf0, B 834af59, C 47b07bb, D a29a66c, E — доки (этот коммит).

- C1 (Strong — выполнено, коммит A): файл-сирота src/zen/boosts_tests.rs (51 строка)
  удалён: ни один mod не включает файл (grep: ноль ссылок), cargo не компилирует;
  diff с живым tests/boosts_tests.rs = 1 строка (форма импорта). Доказательство:
  cargo check 120 = baseline.
- C2 (Strong — выполнено, коммиты A+B): канон имени — batch_recon.py делегирован на
  mission_lib.canonical_name (прежняя camel_to_snake — 4-я реализация с ИНЫМ
  алгоритмом; расхождение: 155 имён из 2833 очереди — класс B269/B123); before/after
  ×7: updateTooltips/Q0629 байт-идентичны, дивергентные snake исправлены на канон,
  snake-ключ get_current_urls exit 1 → 0. Дубль canonical_name в compare_progress.py
  ушёл вместе с файлом (C5). Канон един: mission_lib.py (QA-5) + Rust src/tools/mod.rs:184.
- C3 (Worth exploring — статус-кво): re-export-слои mod.rs (git-хотспоты: spaces ×44,
  boosts ×43 коммитов; плоский путь use rewritten_rust::zen::X — 0 потребителей из
  1064 бинов, 1052 ходят полными модульными путями). Решение: слой СОХРАНЁН —
  конфликт с установившейся конвенцией (GOAL §1 чек-лист (c): коллизия по репо +
  glob re-export) и с аудит-атрибуциями (FUNCTION_QUEUE.md :file:line; перенумерация
  ×14 коммитов). Unilateral-рефакторинг запрещён; возвращение — только явным
  решением (запись нового пункта в этой секции).
- C4 (Worth exploring — выполнено инкрементально, коммит D): общие примитивы
  харнесса tests/common/mod.rs (new_leg_log / assert_legs / purity_twice /
  purity_x1000) — только для НОВЫХ бинов (new_test_bin.py --harness); СТАРЫЕ бины
  не мигрированы (стабильность baseline); tests/common/ — не cargo-таргет; запись §4.
  Доказательство: скелет 2/2 тестов (удалён до коммита).
- C5 (Worth exploring — выполнено, коммит B): три legacy python-зеркала →
  scripts/archive/ (audit_functions.py 463 строк + check_duplicates.py 439 +
  compare_progress.py 217; DIVERGED уже случился — WARNING B249); канон =
  Rust-подкоманды; строки §11 помечены «архивирован»; README + комментарий
  gates.sh обновлены.
- C6 (Speculative — выполнено, коммит C): metrics_delta.py явный контракт
  (--audit/--fulltest приоритет над фикс. именами; неизвестный аргумент = ОШИБКА
  exit 2; недостающий источник = ПРЕДУПРЕЖДЕНИЕ stderr — деградация видимая);
  stdout старого/нового байт-идентичен на фикстуре. grep-счётчики gates.sh не
  тронуты (решение Q6).

Правило мейнтенанса §12: решения по портированным модулям (вербатим GOAL §2)
не принимаются unilateral; в этой секции фиксируются только явными решениями
(запись формата C3).

## 13. Ускорение батча — раунд 3 (решение пользователя 2026-12-19)

Источник: вопрос пользователя «Как можно ускорить работу?» → анализ ~45–50 вызовов
на батч (основные затраты: доковая фаза из ТРЁХ текстов об одних фактах; рваные
grep-цепочки сбора фактов; инциденты — pi-рецидив B337). Решение: тулкит A/D/G +
пайплайн C + scratchpad E + кластерная стратегия F (easy/medium; complex — как
раньше). Открытие: экосистема рычагов УЖЕ существует (§11: batch_recon / head_scan
/ batch_metrics / deepscan / flip_check / metrics_delta / new_test_bin /
backup_batch — «действуют с B271»), но батчи B336/B337 использовали ад-hoc в /tmp
— адопшн ОБЯЗАТЕЛЕН с B338.

- **Адопшн-карта (с B338)**: факты = batch_recon.py (один вызов на имя/QID:
  исходник + коллсайты + camel→snake-прецеденты + тест-конвенции модуля); головы =
  head_scan.py (ранжирование + флаг seam:); числа = batch_metrics.py +
  metrics_delta.py; R1 = backup_batch.sh; deepscan-гейт = deepscan.py (ад-hoc в
  /tmp ЗАПРЕЩЁН); флипы = flip_check.py; скелет теста = new_test_bin.py.
- **Single-source-доки (A)**: batch_docs.py render --meta <json> — FINDINGS +
  GOAL-дельта + commit-msg + метка §1 из одного мета-JSON; символ-пречек всех
  трёх текстов ДО записи; пример — scripts/batch_meta.example.json.
- **Close (D)**: batch_close.sh BNNN <msg> — символ-пречек (ЖЁСТКО ДО add) → add
  → commit → fetch+rebase → push (redact ghp_) → HEAD==origin → сайт self-test;
  rebase-конфликт = abort + ручной разбор.
- **Символ-пречек (G)**: batch_docs.py check [--docs] <файлы> — fusion (склейка
  кириллицы с латиницей в одном слове; дефис/пробел НЕ ловится — established) +
  нотация deepscan; запуск ДО записи/коммита.
- **Scratchpad (E)**: /tmp/opencode/scratchpad.md — состояние батча (факты /
  квирки / следующий шаг); перезапись в начале батча, обновление на вехах.
- **Пайплайн (C)**: полный тест-сьют В ФОНЕ во время доковой фазы (рычаг C
  2026-12-18 — обязательно); explore-субагент для фактов батча N+1 во время
  гейтов батча N.
- **Кластеры (F — ПЕРВАЯ СТРАТЕГИЯ с B338, решение 2026-12-19)**: батч = плотный
  кластер 4–6 easy (size ≤ 10) / medium (≤ 20) из одного модуля/семьи (dom=no ffi=no);
  выбор — скан очереди по модулю/семье + batch_recon на коллизии; если кластера ≥4 нет
  — крупнейшая связная группа, минимум пара; complex (>20/DOM/FFI-тяжёлые) — КАК РАНЕЕ
  (continuous-режим; ≥3 нерешаемых вопроса → QUESTIONS.md).

## 14. Скиллы миссии (загрузочная дисциплина)

Внешние скиллы для фаз порт / тест / equivalence. Загружаются через skill tool
ПОВТОРНО после компакта (inline-содержимое скиллов не переживает компакцию — см.
CLAUDE.md «OpenCode Скиллы») и в начале соответствующей фазы батча. Установлены
глобально (решение пользователя 2026-12-19); скан всех установленных подтвердил:
самые подходящие миссии — эти три (+ проектный `verify-zen-rs`).

- `property-based-testing` — методология equivalence: свойство на ВЕСЬ домен
  входа (оракул / инвариант / обратимость), а не набор ручных примеров.
  ЗАГРУЖАТЬ: дизайн witness-проб, домен / edge / purity-тесты, квирк-пиннинг
  (`??` vs `||`, truthiness, коэрция типов) — когда покрытие должно быть доменным.
  Оракул = Node host-language reimplementation оригинала (прецедент проб миссии).
- `ocaml2moonbit-migration` — дисциплина clean-room миграции: «behavior /
  invariants / contracts FIRST, syntax LAST»; «classify every field by meaning
  before choosing a type»; ловушки тихой коэрции (byte-string vs text).
  Языко-агностична (тот же дух: OCaml→MoonBit, JS→Rust). ЗАГРУЖАТЬ: выбор carrier /
  типа для JS-семантики (truthy→bool, `??`→Option, число→f64/i64 по смыслу),
  разбор коэрционных квирок (NaN, направление round, string-интерполяция).
- `rust-testing` — Rust-тесты: unit / integration / PBT, TDD-методология,
  организация. ЗАГРУЖАТЬ: написание тест-бинов (конвенция `zen_<module>_<fn>_tests.rs`,
  `run_`-хелпер, ≥7 тестов на функцию — B270), TDD-цикл «проба-эталон → порт».
- `verify-zen-rs` (ПРОЕКТНЫЙ, repo `.agents/skills/`) — драйв и доказательство
  zen-rs CLI-инструментов (audit-functions / check-duplicates / check-network /
  compare-progress / verify-all). Уже проектный — доступен в repo-контексте.
- `thermo-nuclear-code-quality-review` (глобальный, `~/.agents/skills/`) —
  строгое quality-ревью интеграционного кода: «code judo»-перестройки (удалить
  сложность, а не переставить), анти-спагетти, чистота типов/границ, порог
  1k строк. ЗАГРУЖАТЬ И ПРИМЕНЯТЬ ПОСТОЯННО: интеграционная фаза (`src/host/`,
  харнес слоя 4, `scripts/`) — на границах слоёв и на значимых изменениях
  (решение пользователя 2026-12-21). ЗАПРЕЩЕНО применять к портированному
  lib-crate коду (`src/zen/...`): его структура зафиксирована канонами миссии
  (`// JS:`-зеркала, VERBATIM-константы, записанные квирки) — агрессивная
  перестройка уничтожит якорь эквивалентности. Прецедент применения:
  INTEGRATION-2 (MigrationItems dual-structure -> single Vec).

Правило: перед фазой порт / тест — убедиться, что нужный скилл загружен; после
компакта — перезагрузить скиллы ТЕКУЩЕЙ фазы (не все сразу). Антиматчи (НЕ грузить):
reverse-engineer-anything (миссия чистая — читает JS-исходник, не реверсит бинари),
write-swift (миссия на Rust), фронтенд / дизайн-скиллы (миссия портирует логику).

## 15. Семантика метрик cp/dup (решение пользователя 2026-12-20, A4)

Два инструмента считают прогресс РАЗНО — это НЕ баг, а разделённая семантика
(записано по итогам B377 п.9 + B395 DEDUP-находки; подтверждено пользователем):

- `check-duplicates` — same-file canonical-скан: дубль = два тела с одинаковым
  canonical-именем В ОДНОМ файле (impl-стаб + free-fn одного файла = дубль).
  Cross-file коллизии имён НЕ видит.
- `compare-progress` (cp) — ГЛОБАЛЬНЫЙ пул имён: `get_functions` собирает имена
  через `HashSet<String>` (compare_progress.rs:371), поэтому:
  - collision-имя (порт с именем, уже существующим в другом файле) даёт +0 к
    name-based метрикам cp/remaining (прецедент B395 normalize_url: cp остался
    плоским 1599/1366/1277 при DONE 1400→1401);
  - impl-методы считаются ГЛОБАЛЬНО по имени (B377 tell_section: +3 вместо +4 —
    одно имя уже встречалось);
  - REAL-прогресс collision-порта виден ТОЛЬКО в очереди (FUNCTION_QUEUE.md DONE)
    и flip_check — это и есть критерий закрытия батча.
- `dup` (compare-progress) — same-file canonical-скан, зеркалит check-duplicates.
- Инструменты НЕ трогаем: tool-managed checkpoint (FQ-audit-2026-12-07).
- WALKER — runtime (бинарь-age не имеет значения); WALK_EXCLUDE (compare_progress.rs:116)
  не содержит utils.rs и новых home-файлов — проверять при смене homes.
- Правило прогноза cp (урок B395): ПЕРЕД портом проверять УНИКАЛЬНОСТЬ имени —
  collision-name порт даёт +0 к cp; прогноз «+1 к cp» верен только для уникальных имён.
- Урок бакетов cp (B399): прогноз различает БАКЕТЫ — direct сравнивает ТОЧНЫЕ строки
  пулов, norm сравнивает canonical_name (camelCase JS-имя против snake_case Rust-имени
  уходит в NORM-бакет): уникальные snake_case-порты дают Rust +1 и NORM +1, но direct +0
  (compute_visible B399: Rust 1602→1603, direct плоский, norm 1368→1369, remaining 1275→1274).