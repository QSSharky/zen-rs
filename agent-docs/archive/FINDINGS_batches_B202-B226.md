# Архив FINDINGS — заметки батчей B202-B226 (25 секций; ротация 2026-12-18 infra/registries-2; живой файл: B241+).
# Исходные строки в FINDINGS.md на момент ротации: B202:3513-3567; B203:3568-3630; B204:3631-3686; B205:3687-3749; B206:3750-3807; B207:3808-3871; B208:3872-3936; B209:3937-3995; B210:3996-4057; B211:4058-4124; B212:4125-4197; B213:4198-4270; B214:4271-4341; B215:4342-4426; B216:4427-4512; B217:4513-4590; B218:4591-4665; B219:4666-4738; B220:4739-4811; B221:4812-4889; B222:4890-4959; B223:4960-5033; B224:5034-5107; B225:5108-5205; B226:5206-5314.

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

