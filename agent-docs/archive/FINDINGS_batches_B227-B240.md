# Архив FINDINGS — заметки батчей B227-B240 (14 секций; ротация 2026-12-18 infra/registries-2; живой файл: B241+).
# Исходные строки в FINDINGS.md на момент ротации: B227:5315-5399; B228:5400-5484; B229:5485-5555; B230:5556-5625; B231:5626-5682; B232:5683-5738; B233:5739-5792; B234:5793-5846; B235:5847-5899; B236:5900-5958; B237:5959-6022; B238:6023-6087; B239:6088-6146; B240:6147-6212.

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

