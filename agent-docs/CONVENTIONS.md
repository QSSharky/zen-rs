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
| Q0652 | forEach | ZenZapOverlayChild:125 | R1 lambda-хвост | async-колбэк внутри handleZap (B006-B015 DEFERRED) |
| Q0655 | map | ZenZapOverlayChild:171 | R1 lambda-хвост | покрыта циклом update_zap_list (B270) |
| Q0642 | markup | ZenZapDissolve:542 | R1-голова | B258 решение |
| Q0570 | Promise | ZenBoostsManager:990 | Promise-класс | fabrication-prone (B006-B015 SKIPPED) |
| Q0572 | Promise | ZenBoostsManager:1026 | Promise-класс | fabrication-prone |
| Q0618 | main | ZenZapDissolve:13 | R1-голова | entry-point, B258 решение |
| Q0609 | connectedCallback | ZenZapBar:24 | lifecycle-стаб | B258 решение |
| Q0610 | disconnectedCallback | ZenZapBar:31 | lifecycle-стаб | B258 решение |
| Q0535 | deleteBoost | ZenBoostsManager:169 | R1-голова | B258 решение |
| Q0579 | markup | ZenSelectorComponent:180 | R1-голова | B258 решение |
| Q0587 | tearDown | ZenSelectorComponent:329 | коллизия | sim 0.13 < 0.60 (B079-tail ложный flip) |
| Q0548 | clear | ZenBoostsManager:462 | стаб R3 | B258 решение |
| Q0602 | isValidNode | ZenSelectorComponent:604 | lambda-кластер | getSelectionPath (B258) |
| Q0603 | nthChild | ZenSelectorComponent:615 | lambda-кластер | getSelectionPath (B258) |
| Q0604 | getIdentification | ZenSelectorComponent:634 | lambda-кластер | getSelectionPath (B258) |
| Q0580 | fragment | ZenSelectorComponent:205 | fragment | B258 решение |
| Q0643 | fragment | ZenZapDissolve:551 | fragment | B258 решение |
| Q0605 | traverse | ZenSelectorComponent:647 | traverse | B258 решение |

Отклонённые КОМПОЗИЦИИ (не скипы — не предлагать без нового аргумента):
- ShareDialog init-пара Q0425/Q0426 — отклонена ДВАЖДЫ (async×2 + NS×2);
- updateTooltips Q0613 — async + entries-identity race;
- editor-головы #23/#26 (Q0488/Q0495) — связь «НЕТ» (B268 прецедент).

## 9. РЕЕСТР ОТКРЫТЫХ ШВОВ ( DONE-порт → шов → чем закрывается )

Открытые (NS-кандидаты — сильнейшие связи для будущих батчей):

| Q-ID | Метод (шов) | Порт-владелец шва | Модуль | Чем закрыть |
|------|-------------|-------------------|--------|-------------|
| Q0453 | uninit | handle_close | editor_ops.rs | порт uninit |
| Q0458 | initCodeEditor | on_save_boost_click | editor_ops.rs | порт initCodeEditor |
| Q0508 | updateFontButtonVisuals | on_toggle_disable | editor_ops.rs | порт updateFontButtonVisuals (голова #32) |
| Q0521 | updateAllVisuals | load_boost | editor_ops.rs | порт updateAllVisuals |
| Q0565 | boostDataFromShared (ZenBoostsManager:860) | on_boost_info_button_pressed + on_get_pressed | share_dialog.rs | порт Q0565 |
| Q0569 | exportBoost | on_font_change | editor_ops.rs | порт exportBoost |
| Q0580 | fragment | handle_page_change | selector_ops.rs | см. SKIP-реестр (fragment) |
| Q0593 | setSelectorComponentPosition (ZenSelectorComponent:388) | get_element_by_id + show_selector_component | selector_ops.rs | порт Q0593 |
| Q0629 | initialize (ZapDissolve) | initialize (шов get_next_dissolve_effect) | zap_overlay_ops.rs | порт Q0629 initializeElements (голова #28) |

Закрытые (хроника):

| Q-ID | Шов | Closed |
|------|-----|--------|
| Q0654 | updateZapList ← initialize (Q0647) + unzap + on_zap_update (Q0650) | B270 |
| Q0584 | showHighlight ← Q0583 update_highlight (generic `<S>` → Vec<u64>) | B269 |
| Q0599 | getSelection ← selector_ops кластер | B269 |
| Q0436/Q0438/Q0439/Q0446 | share_dialog сигнатурные швы | ранние батчи |
| Q0460/Q0501/Q0509 | editor_ops reset/save/pickerObserver | ранние батчи |

Правило мейнтенанса: каждый батч двигает строки — закрытый шов → в хронику;
новый вызов NS-функции из порта → новая строка в открытые.