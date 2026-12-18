# Архив FINDINGS — заметки батчей B152-B176 (25 секций; ротация 2026-12-18 infra/registries-2; живой файл: B241+).
# Исходные строки в FINDINGS.md на момент ротации: B152:1330-1339; B153:1340-1349; B154:1350-1360; B155:1361-1370; B156:1371-1380; B157:1381-1390; B158:1391-1400; B159:1401-1411; B160:1412-1421; B161:1422-1432; B162:1433-1443; B163:1444-1453; B164:1454-1493; B165:1494-1534; B166:1535-1574; B167:1575-1621; B168:1622-1651; B169:1652-1695; B170:1696-1736; B171:1737-1777; B172:1778-1818; B173:1819-1865; B174:1866-1905; B175:1906-1951; B176:1952-1997.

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

