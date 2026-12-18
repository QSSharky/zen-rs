# QUESTIONS — журнал отложенных вопросов (непрерывный режим)

Назначение: агент НЕ останавливается ради вопросов пользователю. Любой вопрос,
неоднозначность или тупик в ходе работы записывается сюда; выбирается разумный
default, допущение явно фиксируется в доках/коде, работа продолжается.
По запросу пользователя («были ли вопросы во время работы?») ответ даётся
из этого файла.

Формат записи (один блок на вопрос):

```
## [ГГГГ-ММ-ДД ЧЧ:ММ, итерация/батч] Краткий вопрос
- Контекст: ...
- Выбранный default: ... (где отражён: код/доки/комментарий)
- Что нужно для решения: ...
- Альтернативы: ...
```

Закрытые вопросы переносятся в секцию «Закрытые» внизу с результатом решения.

---

## [2026-12-18 02:30, B197] Q1343/Q1344 activeTab + Q1349 libraryOnRight — коллизия имён с существующими портами (отложены)
- Контекст: кластер B197 (ZenLibrary.mjs layout-семья Q1332/Q1333/Q1334/Q1342/Q1350/Q1351 — 6 портов DONE) оставил вне кластера три функции: (a) Q1343 `set activeTab` (:215, s=9) и Q1344 `get activeTab` (:225, s=3) — get/set-пара одного канонического имени `active_tab`; в zen_library.rs:105 УЖЕ есть порт раннего батча `active_tab` (get-форма, «details: FUNCTIONS.md (active_tab)» — pre-queue эпоха); аудит обе строки помечает «canonical-name-collision; best body-sim=0.25/0.55 < 0.60; attribution unconfirmed»; (b) Q1349 `get #libraryOnRight` (:304, s=3) — коллизия имени с уже DONE Q1339 static `get libraryOnRight` (:195 → порт `library_on_right` zen_library.rs:122).
- Выбранный default: ОТЛОЖИТЬ все три (задокументировано здесь + секция FINDINGS B197). Основание: флиппинг Q1344/Q1349 потребовал бы ВТОРОГО top-level `active_tab`/`library_on_right` (другой файл + canonical-путь + test-citation R4 — механизм B195), но аудит-механика «attribution unconfirmed» при коллизии с ранним портом может отказать — это вопрос политики атрибуции для pre-queue портов, а не портирования; B138 name-only урок: две функции — одно имя.
- Что нужно для решения: решение пользователя по политике атрибуции: (1) попробовать механизм B195 (новый файл + canonical-путь + citation R4) на Q1344 первым; (2) признать ранний порт active_tab(:105) покрывающим Q1344 и скорректировать аудит (порог body-sim/атрибуция — §5-процедура); (3) оставить NS с обоснованием в FINDINGS.
- Альтернативы: портировать все три сразу (риск ложной атрибуции + rust-fn-duplicate при том же файле); переименовать порт (нарушение канон-правила camel-split).

## [2026-12-18 02:35, B198] Q2994 enabled (ZenPinnedTabManager) — двойная коллизия канонического имени (отложен)
- Контекст: `get enabled()` (ZenPinnedTabManager.mjs:135, s=3 — `return !gZenWorkspaces.privateWindowOrDisabled;`) — канон `enabled` занят ДВУМЯ существующими портами: zen/share/lib.rs:43 `pub fn enabled(private_window_or_disabled: bool)` (тело-близнец того же ambient-рида — вероятно, порт очереди share-модуля) и zen/library/sections/media.rs:62 `pub fn enabled(get_bool_pref: ...)` (иная форма). В оригинале `get enabled()` — 45 мест (имя-масса across классы); строка Q2994 — одна из них.
- Выбранный default: отложить Q2994 (задокументировано здесь + FINDINGS B198). Третий top-level `enabled` усугубил бы zen:: glob-амбивалити (прецедент B167 NOTE в tabs/mod.rs); атрибуция через canonical-путь возможна (механизм B195), но при ДВУХ существующих одноимённых портах политика неясна.
- Что нужно для решения: та же политика, что для вопроса #1 (атрибуция одноимённых портов): (1) механизм B195 (canonical-путь + citation R4); (2) признание share/lib.rs enabled (тело-близнец) покрывающим Q2994 — требуется сверка его строки очереди; (3) оставить NS с обоснованием.
- Альтернативы: суффикс в имени (нарушение канон-правила); flat re-export (zen:: амбивалити — конфликт с share::lib).

## [2026-12-18 03:22, B204] Q2401 isPrivateWindow (ZenGradientGenerator) — канон занят портом Q2674 (отложен)
- Контекст: `get isPrivateWindow()` (ZenGradientGenerator.mjs:341, s=4 — `this.#isPrivateWindow ??= PrivateBrowsingUtils.isWindowPrivate(window); return this.#isPrivateWindow;` — ленивый кэш ??=) — канон `is_private_window` УЖЕ занят портом Q2674 (ZenSpaceManager.mjs:774, DONE, B193): spaces/manager_getters.rs:815 `pub fn is_private_window(is_window_private: impl FnOnce() -> bool)` (чистый FFI-девоид, s=3 — ТЕЛО ИНОЕ: у Q2401 добавлен lazy-кэш). Оба геттера в модуле spaces → глоб-амбивалити zen:: при втором top-level порте с тем же именем.
- Выбранный default: отложить Q2401 (задокументировано здесь + FINDINGS B204 + NOTE в тест-бине browser_background_element). политика «один канон на имя» соблюдена (прецеденты B197 #1, B198 #2 — отложение при занятом каноне).
- Что нужно для решения: та же политика, что для вопросов #1/#2: (1) механизм B195 (canonical-путь + citation R4) для второго одноимённого порта; (2) либо признание Q2674-порта покрывающим оба геттера (тела РАЗНЫЕ — lazy-кэш отсутствует у Q2674, покрытие сомнительно); (3) оставить NS с обоснованием.
- Альтернативы: суффикс в имени (нарушение канон-правила); порт impl-методом gradient_generator (FN_RE не считает impl — ложный NS + dup-риск B196).

## [2026-12-18 03:41, B206] Q1488 onDownloadBatchEnded + Q1493 attachLibrary + Q1494 detachLibrary (ZenLibraryWidget) — канон занят (отложены)
- Контекст: кластер B206 (ZenLibraryWidget.sys.mjs utility-семья Q1461/Q1466/Q1467/Q1479/Q1486/Q1505 — 6 портов DONE) оставил вне кластера три функции: (a) Q1488 `onDownloadBatchEnded()` (:488, s=5 — `this.#inBatch = false; this.#loaded = true; this.#update();`) — канон `on_download_batch_ended` занят портом Q1538 (ZenLibraryDownloadsSection.mjs:150, DONE): library/sections/downloads.rs:408 — тело-ТВИН, но последняя нога ИНАЯ (`this.requestUpdate()` против `this.#update()` — разные резолверы ренеджера); (b) Q1493 `attachLibrary(library)` (:542, s=4 — `this.#library = library; this.#applyDownloadState();`) и (c) Q1494 `detachLibrary(library)` (:547, s=3 — `if (this.#library === library) { this.#library = null; }`) — каноны `attach_library`/`detach_library` заняты портами Q1506/Q1507 (widget.rs:123/:137 — ДРУГИЕ определения :792/:796: `stacks.get(library.ownerDocument)?.attachLibrary(library);` — stack-делегирование, тела РАЗНЫЕ).
- Выбранный default: отложить все три (задокументировано здесь + FINDINGS B206 + NOTE-блок в widget.rs). политика «один канон на имя» соблюдена (прецеденты B197 #1, B198 #2, B204 #3 — отложение при занятом каноне с иным телом).
- Что нужно для решения: та же политика, что для вопросов #1/#2/#3: (1) механизм B195 (canonical-путь + citation R4) для второго/третьего одноимённого порта (Q1488 + Q1493/Q1494 — три функции, два имени); (2) признание существующих портов покрывающими (сомнительно: тела РАЗНЫЕ — stack-делегирование против прямого присваивания; твин Q1538 против Q1488 расходится последней ногой); (3) оставить NS с обоснованием.
- Альтернативы: суффикс в имени (нарушение канон-правила); порт impl-методом (FN_RE не считает impl — ложный NS + dup-риск B196); второй top-level в том же widget.rs (rust-fn-duplicate).

## [2026-12-18 03:58, B208] Q1496 fileName + Q1500 iconUrl + Q1463 destroy + Q1492 update (ZenLibraryWidget) — канон занят (отложены)
- Контекст: кластер B208 (ZenLibraryWidget download-item/close-flow семья Q1497/Q1485/Q1469/Q1491 — 4 порта DONE) оставил вне кластера четыре функции с занятыми канонами: (a) Q1496 `#fileName(download)` (:570, s=5 — `download.target.path ? PathUtils.filename(download.target.path) : download.source.url;`) — канон `file_name` занят портом Q1545 (ZenLibraryDownloadsSection.mjs:207, DONE → downloads.rs:489 — ДРУГОЙ файл, seam-иные тела); (b) Q1500 `#iconUrl(download)` (:599, s=8 — template-literal `moz-icon://...?size=32` + VERBATIM «moz-icon://.unknown?size=32» + conditional «&state=normal») — канон `icon_url` занят PRE-QUEUE портом zen_folder.rs:463 ( folders-модуль, иная семья); (c) Q1463 `destroy()` (:116, s=6 — четыре ноги removeListener/removeView/clearTimeout/list.remove, VERBATIM «unload») — канон `destroy` занят ДВУМЯ портами (about/update_ops.rs:93 top-level + settings/lib.rs:48 impl); (d) Q1492 `#update()` (:525, s=10 — inBatch-guard + четыре ноги updateList/updateBadge/updateBadgeShowing/applyDownloadState) — канон `update` занят ТРЕМЯ портами (sync/model.rs:136 impl + about/update_ops.rs:47 top-level + ещё один).
- Выбранный default: отложить все четыре (задокументировано здесь + FINDINGS B208 + NOTE-блок в widget.rs). политика «один канон на имя» соблюдена (прецеденты B197 #1, B198 #2, B204 #3, B206 #4).
- Что нужно для решения: та же политика, что для вопросов #1–#4: (1) механизм B195 (canonical-путь + citation R4) для второго/третьего одноимённого порта (ЧЕТЫРЕ функции, ЧЕТЫРЕ имени — крупный масштаб); (2) признание существующих портов покрывающими (сомнительно: тела РАЗНЫЕ — PathUtils-ветвление против filename-seam; destroy-ноги и update-ноги уникальны для виджета); (3) оставить NS с обоснованием.
- Альтернативы: суффикс в имени (нарушение канон-правила); порт impl-методом (FN_RE не считает impl — ложный NS + dup-риск B196).

## [2026-12-18 03:58, B208] Q1477 cancelDownload (ZenLibraryWidget) — promise-цепочка: три защитимых модели шва (отложен)
- Контекст: `#cancelDownload(download)` (:321, s=10 — `if (!download || download.stopped) { return; } download.cancel().catch(() => {}); download.removePartialData().catch(console.error).finally(() => download.target.refresh());`) — ТРИ promise-цепочки с разными обработчиками: .catch(() => {}) (глушение), .catch(console.error) (лог), .finally(refresh) (всегда). Guard: `!download || download.stopped`.
- Вопрос агента: три защитимые модели шва — (1) синхронные швы cancel/remove/refresh + console_error как отдельный шов, error-нога host-side (порт теряет observability catch-логи); (2) швы, возвращающие Result-модель, catch/finally оркестрируются PORT-side (максимальная faithful-ность, но псевдо-async в signature — против конвенции B205 «без псевдо-async»); (3) смешанная: guard + порядок ног port-side, promise-сеттлмент host-side (документирован как B205 async-precedent, но finally-после-catch ordering — host-side допущение).
- Выбранный default: ОТЛОЖИТЬ (задокументировано здесь + FINDINGS B208). порог «≥3 вопроса за одну функцию» (решение пользователя 2026-12-17: «Пробовать, но если возникает слишком много вопросов, откладывать») — здесь три моделей на один порт за одну попытку.
- Что нужно для решения: выбор модели шва (1/2/3) ИЛИ признание async-хвоста unportable-сегментом (обоснование в FINDINGS).
- Альтернативы: портировать моделью (3) сразу (риск: finally-порядок — допущение без host-подтверждения).

## [2026-12-18 04:06, B209] Q0453 uninit (ZenBoostsEditor) — канон занят ×2 (отложен)
- Контекст: кластер B209 (ZenBoostsEditor editor-UI utility family Q0450/Q0459/Q0462/Q0490 — 4 порта DONE) оставил вне кластера `uninit()` (:188, s=8 — `this.uninitColorPicker(); this.#removePickerObserver(); nsZenBoostEditor.OBSERVERS.forEach(observe => { Services.obs.removeObserver(this, observe); });`) — канон `uninit` занят ДВУМЯ существующими портами: media/lib.rs:321 (Q1945, ZenMediaController.sys.mjs:646 — иная семья) и sessionstore/zen_window_sync.rs:146 (Q2098, ZenWindowSync.sys.mjs:189 — seam-форма ИНАЯ: initialized-флаг + remove_observer). Тело Q0453 уникально для boosts-редактора (три ноги: uninitColorPicker + removePickerObserver (B207-порт существует!) + OBSERVERS.forEach-removeObserver).
- Выбранный default: отложить Q0453 (задокументировано здесь + FINDINGS B209 + NOTE-блок в editor_ops.rs). политика «один канон на имя» соблюдена (прецеденты B197 #1, B198 #2, B204 #3, B206 #4, B208 #5).
- Что нужно для решения: та же политика, что для вопросов #1–#5: (1) механизм B195 (canonical-путь + citation R4) для ТРЕТЬЕГО одноимённого top-level порта; (2) признание существующих портов покрывающими (сомнительно: тела РАЗНЫЕ — media/sessionstore-ноги не совпадают с boosts-трёхногой); (3) оставить NS с обоснованием.
- Альтернативы: имя-суффикс (канон-правило нарушается); порт impl-методом (FN_RE impl не учитывает — ложный NS + dup-риск из B196).

## [2026-12-18 04:32, B212] Q1716 createRenderRoot + Q1755 map (ZenLibrarySpacesSection) — канон занят ×1+2-rows / коллсайт-строка (отложены)
- Контекст: кластер B212 (ZenLibrarySpacesSection attribute/opener family Q1714/Q1740/Q1749/Q1750/Q1756 — 5 порта DONE) оставил вне кластера две функции: (a) Q1716 `createRenderRoot()` (:158, s=3 — `return this;`) — канон `create_render_root` занят PRE-QUEUE портом zen_library.rs:146 (иная форма: `library: &ZenLibrary -> &ZenLibrary`, typed-struct, НЕ u64-шов); ДОПОЛНИТЕЛЬНО в очереди ДВЕ NS-строки того же имени: Q1377 createRenderRoot (ZenLibrary.mjs:845) + Q1656 createRenderRoot (ZenLibrarySearchSection.mjs:47) — все три тела `return this;`, все три NS; (b) Q1755 `map` (:868, s=4) — строка очереди — ВЫСОКОПОРЯДОЧНЫЙ COLLSITE, не определение: `.map(other => {...})` внутри onPointerDown-хвоста (:868-871) — FN_RE аудит-скрипта захватил вызов как «функцию»; порт-как-top-level-fn невозможен (это lambda-callback).
- Выбранный default: отложить ОБЕ (задокументировано здесь + FINDINGS B212 + NOTE-блок в spaces.rs). Политика «один канон на имя» (прецеденты B197 #1, B198 #2, B204 #3, B206 #4, B208 #5, B209 #7); Q1755 — правило «голова — не lambda-коллсайт» (GOAL §3 easy-чеклист).
- Что нужно для решения: (1) для createRenderRoot — механизм B195 (canonical-путь + citation R4) для ТРЁХ одноимённых NS-строк + существующего pre-queue порта (ЧЕТЫРЕ вхожения одного тела `return this` — крупные dimensions; либо признание pre-queue порта покрывающим для всех трёх строк — тела ИДЕНТИЧНЫ `return this`, в отличие от тел B208/B209-коллизий); (2) для Q1755 — решение по строкам-коллсайтам в очереди: удалить/пометить строку (аудит-скрипт: FN_RE не должен матчить `.name(` вызовы) ИЛИ оставить NS с обоснованием (цель «ни одной NS» потребляет либо скрипт-фикс, либо пометку).
- Альтернативы: суффикс в имени (канон-правило нарушается); порт impl-методом (FN_RE не считает impl — ложный NS + dup-риск B196); для Q1755 — «порт» несуществующей функции (фабрикация — запрещено).

## [2026-12-18 04:41, B213] Q1715 render + Q1726 IntersectionObserver (ZenLibrarySpacesSection) — static-template / конструктор-коллсайт (отложены)
- Контекст: кластер B213 (ZenLibrarySpacesSection tab-landing/lifecycle family Q1745/Q1746/Q1722/Q1753 — 4 порта DONE) оставил вне кластера две строки: (a) Q1715 `render` (:78, s=9 — STATIC-метод, `return html\`<zen-library-spaces-section class="zen-library-section" data-section="spaces" .library=${library}></zen-library-spaces-section>\`;`) — lit-html СТАТИЧЕСКИЙ ШАБЛОН: template-литерал + part-bindings (`.library=${...}`) — host-side конструкция html``-тега; форма порта (строка vs структура шаблона) в очереди без прецедента — вопрос канона/формы присоединяется к строке createRenderRoot (#8); (b) Q1726 (:263, s=8) — строка очереди — CONSTRUCTOR CALL SITE: `this.#cardObserver ??= new IntersectionObserver(entries => {...}, ...)` — вызов `new IntersectionObserver(...)` внутри ??=-выражения, НЕ определение функции (FN_RE захватил вызов); аргумент-lambda `entries => {...}` — callback (прецедент Q1755 map из #8).
- Выбранный default: отложить ОБЕ (задокументировано здесь + FINDINGS B213 + NOTE-блок в spaces.rs). Прецеденты: #8 (Q1755 коллсайт); правило GOAL §3 «голова — не lambda-коллсайт».
- Что нужно для решения: (1) для render — решение по форме порта lit-html-шаблонов (проверить ВСЮ очередь на строки render/template-семьи перед решением — если есть прецедентный DONE-порт шаблона, форма берётся оттуда); (2) для Q1726 — решение по строкам-коллсайтам constructors (как Q1755: скрипт-фикс FN_RE либо NS с обоснованием).
- Альтернативы: порт render как string-builder (фабрикация template-семантики — lit-html parts host-side; риск ложного DONE); «порт» IntersectionObserver (конструктор — не портируемая функция-определение).

## [2026-12-18 05:30, B215] Q1717+Q1718+Q1719+Q1758 (ZenLibrarySpacesSection) — размеры кластера 16/21/14/12 выше easy-прокси (default: flat-семья — кластер ВЫПОЛНЕН)
- Контекст: кластер B215 (ZenLibrarySpacesSection lifecycle/drag family — 4 порта DONE): размеры по очереди 16 (Q1717 connectedCallback :162) / 21 (Q1718 disconnectedCallback :179) / 14 (Q1719 updated :201) / 12 (Q1758 updateDrag :890) — ВСЕ выше easy-прокси «size ≤ ~10»; Q1718 (21 > 20) + Q1719 (querySelector-швы — DOM-чтение) формально попадают в medium-бакет (правило 1–2 порта за итерацию).
- Выбранный default (непрерывный режим): flat-семья-эвристика — ВСЕ четыре тела ПЛОСКИЕ линейные последовательности (регистрация/снятие слушателей + линейная арифметика; ветвления ТОЛЬКО optional library-chain и renaming-branch; DOM — query-швы, без конструирования); одна семья = одна итерация; допущение зафиксировано в комментариях кода (cluster-scoping note в spaces.rs + spaces_lifecycle.rs) и в FINDINGS B215.
- Что нужно для решения: не требуется — default записан и применён; пересмотр только если пользователь потребует строгого следования size-бакетам (тогда B215 делился бы на две итерации: lifecycle-трио + updateDrag).
- Альтернативы: строгий сплит по бакетам (две итерации — удвоенная стоимость врат без снижения риска сложности: тела плоские).

## [2026-12-18 06:10, B216] Q1754+Q1759+Q1760+Q1762 (ZenLibrarySpacesSection) — размеры кластера 24/21/15/27 выше easy-прокси + ASYNC-форма Q1762 (default'ы: flat-семья — кластер ВЫПОЛНЕН; sync + await-швы)
- Контекст: кластер B216 (ZenLibrarySpacesSection drag-pointer family — 4 порта DONE): размеры по очереди 24 (Q1754 onPointerDown :853) / 21 (Q1759 autoScroll :903) / 15 (Q1760 shiftCards :925) / 27 (Q1762 onPointerUp :941) — ВСЕ выше easy-прокси «size ≤ ~10» (Q1754/Q1759/Q1762 формально >20 — medium-бакет). ДОПОЛНИТЕЛЬНО Q1762 — async в JS (два await'а: updateComplete + rAF-promise): форма async-порта не определена прецедентами (async-прецеденты репо — struct-методы little_window/sync с FFI, не pure-fn порты).
- Выбранные default'ы (непрерывный режим): (1) flat-семья-эвристика (прецедент #10/B215) — ВСЕ четыре тела ПЛОСКИЕ линейные последовательности pointer-state (guard -1 + линейная запись состояния; ветвления ТОЛЬКО strict-сентинелы и moved-short-circuit; DOM — query/bounds/attr-швы); одна семья = одна итерация. (2) ASYNC-форма: СИНХРОННЫЙ порт + await-точки как ORDERED-швы (await_update/await_frame) — `pub async fn` без await'ов в теле триггерил бы clippy::unused_async; хост wire'ит реальные ожидания через швы (портовый контракт — порядок ног, не runtime).
- Что нужно для решения: не требуется — default'ы записаны и применены (код-комментарии B216-блока spaces.rs + FINDINGS B216); пересмотр только если пользователь потребует (1) строгого бакет-сплита или (2) pub async fn-формы с async-швами.
- Альтернативы: строгий сплит (две итерации); async-порт с Future-швами (требует async-runtime зависимости — фабрикация ран-тайма в crate).

## [2026-12-18 06:40, B217] Q1727+Q1728+Q1729+Q1730 (ZenLibrarySpacesSection) — размеры кластера 17/17/5/5 выше easy-прокси + inner-closure строки очереди (default'ы: flat-семья — кластер ВЫПОЛНЕН; замыкания — порты с хэндлами)
- Контекст: кластер B217 (ZenLibrarySpacesSection width/sizing family — 4 порта DONE): размеры по очереди 17 (Q1727 updateLibraryWidth :286) / 17 (Q1728 markResizing :309) / 5 (Q1729 done :313) / 5 (Q1730 onEnd :318) — update/mark выше easy-прокси «size ≤ ~10» (medium-бакет); Q1729/Q1730 — ВНУТРЕННИЕ замыкания #markResizing (строки очереди указывают на closure-DEFINITIONS :313/:318 — heads не lambda-коллсайты, а определения).
- Выбранные default'ы (непрерывный режим): (1) flat-семья-эвристика (прецеденты #10/#11) — тела ПЛОСКИЕ линейные width/sizing последовательности (optional-chain + triple guard + template + equality guard; делегации markResizing/done/on_end); одна семья = одна итерация. (2) Inner-closure-строки: замыкания портируются КАК ОТДЕЛЬНЫЕ порты, получающие хэндлы хост-стороной (done/on_end — 3/0-ногочные тела; markResizing — 4 исполняемых ноги, closure-DEFINITIONS не ноги). (3) GENERIC-имена `done`/`on_end` — camel-split-канон (одиночные слова); коллизий в репо НЕТ (проверено); будущая коллизия — по B167/B179/B215 own-module прецеденту.
- Что нужно для решения: не требуется — default'ы записаны и применены (код-комментарии B217-блока spaces.rs + FINDINGS B217); пересмотр только если пользователь потребует строгого бакет-сплита или переименования генерик-канонов.
- Альтернативы: строгий сплит (две итерации); «порт» markResizing без отдельных done/on_end портов (строки очереди Q1729/Q1730 остались бы NS — нарушение «ни одной NS»).

## [2026-12-18 07:05, B218] Q1737+Q1738+Q1739+Q1742 (ZenLibrarySpacesSection) — размеры кластера 11/13/24/11 + animateRows medium-бакет >20 (default'ы: flat-семья — кластер ВЫПОЛНЕН; per-branch для >20)
- Контекст: кластер B218 (ZenLibrarySpacesSection fill-pipeline family — 4 порта DONE): размеры по очереди 11 (Q1737 fillGroups :461) / 13 (Q1738 rowPositions :480) / 24 (Q1739 animateRows :500 — medium-бакет >20) / 11 (Q1742 copyFolderIcon :599) — fill/row/copy выше easy-прокси «size ≤ ~10»; ВСЕ четыре — DOM-зависимые (querySelectorAll/closest/getBoundingClientRect/replaceChildren — через швы).
- Выбранные default'ы (непрерывный режим): (1) flat-семья-эвристика (прецеденты #10/#11/#12) — тела ПЛОСКИЕ линейные drain/build/slide последовательности (while-shift + class-фильтр; Map-build + id-chain; FLIP-slide + JS-truthiness; optional-chain + clone-spread); одна семья = одна итерация. (2) animateRows size 24 > 20 → per-branch-тесты (branch_reduce_motion_guard / branch_moving_row / branch_zero_delta / branch_nan_delta / branch_before_miss / branch_no_id — правило GOAL §3 «size >20 → per-branch»). (3) JS-TRUTHINESS-квирк animateRows: `if (dx || dy)` — 0/-0/NaN ВСЕ falsy → NO animate; Rust-порт зеркалирует (`x != 0.0 && !x.is_nan()`) — запинено тестами branch_nan_delta + security (inf/-inf truthy).
- Что нужно для решения: не требуется — default'ы записаны и применены (код-комментарии B218-блока spaces.rs + FINDINGS B218); пересмотр только если пользователь потребует строгого бакет-сплита.
- Альтернативы: строгий сплит (две итерации: medium animateRows отдельно); DOM-порты без швов (фабрикация DOM-объектов — нарушение запрета).

## [2026-12-18 07:30, B219] Q1271+Q1268+Q1258+Q1277+Q1278 (ZenGlanceManager) — кластер 5 портов lifecycle-семьи, размеры 9/6/8/5/11 у easy-прокси (default'ы: flat-семья — кластер ВЫПОЛНЕН; singular/plural-разделение)
- Контекст: кластер B219 (ZenGlanceManager lifecycle family — 5 порта DONE): размеры по очереди 9 (Q1271 setGlanceStates :1497) / 6 (Q1268 resetGlanceState :1454) / 8 (Q1258 prepareGlanceForClosing :1208) / 5 (Q1277 onTabClose :1656) / 11 (Q1278 onFullscreenEntered :1667) — все у easy-прокси «size ≤ ~10» (on_fullscreen_entered 11 — border, тело ПЛОСКОЕ: 2 guard-ветки); СМЕШАННАЯ семья (state-mutators ×3 + event-filters ×2 — все малые линейные lifecycle-обработчики одного модуля).
- Выбранные default'ы (непрерывный режим): (1) flat-семья-эвристика (прецеденты #10–#13) — тела ПЛОСКИЕ линейные последовательности (flag-серии + делегации; STRICT-equality-фильтры); одна семья = одна итерация. (2) SINGULAR/PLURAL-разделение: `#resetGlanceState` (Q1268 :1454) и `#resetGlanceStates` (Q1274 :1563 — s=29) — РАЗНЫЕ функции и РАЗНЫЕ строки очереди; порт B219 — только SINGULAR (канон reset_glance_state; plural — отдельная строка, не трогать). (3) PUBLIC-методы (onTabClose/onFullscreenEntered — без `#`; bind-registration :55/:59) — порты как pure-fn с event_target-швом (B117 event-handler форма).
- Что нужно для решения: не требуется — default'ы записаны и применены (код-комментарии B219-блока manager_lifecycle.rs + FINDINGS B219); пересмотр только если пользователь потребует разделения state-mutators и event-filters на две итерации.
- Альтернативы: строгий сплит (две итерации: mutators + filters); порт singular+plural вместе (plural s=29 — medium, смешение бакетов).

## [2026-12-18 07:50, B220] Q1211+Q1224+Q1287+Q1288+Q1295 (ZenGlanceManager) — кластер 5 портов tab-lifecycle-семьи, размеры 4/5/9/13/9 у easy-прокси (default'ы: flat-семья — кластер ВЫПОЛНЕН; pinning-пара field/parameter)
- Контекст: кластер B220 (ZenGlanceManager tab-lifecycle state family — 5 порта DONE): размеры по очереди 4 (Q1211 setupObservers :217) / 5 (Q1224 fillOverlay :419 — PUBLIC) / 9 (Q1287 handleZenFolderPinning :1881) / 13 (Q1288 prepareTabForFullOpen :1894 — border, тело ПЛОСКОЕ 9 ног) / 9 (Q1295 handleZenFolderPinningForSplit :2050) — все у easy-прокси «size ≤ ~10» (13 — border); СМЕШАННАЯ tab-lifecycle семья (observer-setup + overlay-fill + PINNING-ПАРА + full-open-prep).
- Выбранные default'ы (непрерывный режим): (1) flat-семья-эвристика (прецеденты #10–#14) — тела ПЛОСКИЕ линейные последовательности (2/3-ногочные; optional-chain + && guard; 9-ногая linear prep); одна семья = одна итерация. (2) PINNING-ПАРА: handleZenFolderPinning (chain-source = FIELD #currentParentTab) и handleZenFolderPinningForSplit (chain-source = ПАРАМЕТР parentTab) — ТЕЛА ИДЕНТИЧНЫ; порты — два отдельных fn (pair_mirror-тест пинит идентичность leg-формы); pin-target ВСЕГДА #currentTab (invariant пары — не parameter). (3) PUBLIC-метод fillOverlay — pure-fn порт с return-tuple (host-field store).
- Что нужно для решения: не требуется — default'ы записаны и применены (код-комментарии B220-блока manager_lifecycle.rs + FINDINGS B220); пересмотр только если пользователь потребует разделения observer/fill/pinning/prep на отдельные итерации.
- Альтернативы: строгий сплит (две итерации); один generic pinning-порт с chain-source-швом (пара SLITась бы в одну строку — нарушение «одна строка = один порт»).

## [2026-12-18 08:30, B221] Q1210+Q1222+Q1270+Q1284+Q1285 (ZenGlanceManager) — кластер 5 портов open/configure-семьи, размеры 8/10/12/10/10 у easy-прокси (default'ы: flat-семья — кластер ВЫПОЛНЕН; setAttribute-строковое значение)
- Контекст: кластер B221 (ZenGlanceManager open/configure lifecycle family — 5 порта DONE): размеры по очереди 8 (Q1210 setupPreferences :208) / 10 (Q1222 configureNewTab :387) / 12 (Q1270 configureGlanceElements :1481 — border) / 10 (Q1284 openGlanceForTab :1800) / 10 (Q1285 finishOpeningGlance :1814 — PUBLIC) — все у easy-прокси «size ≤ ~10» (12 — border; тело ПЛОСКОЕ 6 ног); СМЕШАННАЯ open/configure семья (lazy-pref setup + new-tab config + elements config + open-delegation + opening-finisher).
- Выбранные default'ы (непрерывный режим): (1) flat-семья-эвристика (прецеденты #10–#15) — тела ПЛОСКИЕ линейные последовательности (1/6-7-ногочные guard-вариант; 6-ногая classlist-цепь; 1-ногая делегация; 7-ногая teardown); одна семья = одна итерация. (2) setAttribute-шв configureNewTab — значение СТРОКОЙ (&str): DOM setAttribute СТРОИТ каждое значение (JS `true`-нога несёт «true»; id-нога — десятичная форма); один шв ×4 вызова → FnMut. (3) PUBLIC-метод finishOpeningGlance — pure-fn порт (7 ног; field-read #currentGlanceID — host-side value flow без наблюдаемой ноги). (4) openGlanceForTab — {url: undefined} = None-форма + comment-quirk «No need for triggeringPrincipal here» (отсутствующая опция — структурная).
- Что нужно для решения: не требуется — default'ы записаны и применены (код-комментарии B221-блока manager_lifecycle.rs + FINDINGS B221); пересмотр только если пользователь потребует разделения lazy-pref/tab-config/elements-config/open/finish на отдельные итерации.
- Альтернативы: строгий сплит (две итерации); setAttribute-шв с bool-значением (glance-id-ноги SLITались бы в два шва — нарушение «одна нога = один шв-вызов»).

## [2026-12-18 08:50, B222] Q1238+Q1239+Q1265+Q1225+Q1221 (ZenGlanceManager) — кластер 5 портов element-preview-семьи + overlay-buttons + tab-options, размеры 10/12/8/9/12 у easy-прокси (default'ы: flat-семья — кластер ВЫПОЛНЕН; JS-truthiness-пара preview)
- Контекст: кластер B222 (ZenGlanceManager element-preview family — 5 порта DONE): размеры по очереди 10 (Q1238 createGlancePreviewElement :700 — фабрика) / 12 (Q1239 handleElementPreview :717 — guard + map-set) / 8 (Q1265 addElementPreview :1359 — truthiness-guard) / 9 (Q1225 createNewOverlayButtons :431 — template-clone) / 12 (Q1221 createTabOptions :367 — options-билдер) — все у easy-прокси «size ≤ ~12» (12 — border; тела ПЛОСКИЕ); СМЕШАННАЯ семья: PREVIEW-ТРИО (фабрика + два guard-варианта) + overlay-buttons-клон + tab-options-билдер.
- Выбранные default'ы (непрерывный режим): (1) flat-семья-эвристика (прецеденты #10–#16) — тела ПЛОСКИЕ линейные последовательности (5-ногая фабрика; 3-ногая guard+map; 2-ногая truthiness-пара; 4-ногая clone-цепь; 1-ногая options-делегация); одна семья = одна итерация. (2) PREVIEW-ПАРА: handleElementPreview (!guard + glances-map set) и addElementPreview (JS-truthiness-guard `if (elementImageData)` — falsy null/undefined/""/0 → host-маппинг в None; БЕЗ map-set — пара-различие запинено pair-тестами ×2). (3) createTabOptions — return-tuple 8-полей в JS-порядке (host-side options-record); `|| ""`-fallback = Option::unwrap_or_default (порт-владелец пустой строки). (4) createNewOverlayButtons — opacity 0.0 (f64-шв; VERBATIM-ноль).
- Что нужно для решения: не требуется — default'ы записаны и применены (код-комментарии B222-блока manager_lifecycle.rs + FINDINGS B222); пересмотр только если пользователь потребует разделения preview-trio/overlay/options на отдельные итерации.
- Альтернативы: строгий сплит (две итерации); struct вместо return-tuple у createTabOptions (те же 8 полей — нарушение минимальности швов); generic preview-порт с guard-швом (пара SLITась бы в одну строку — нарушение «одна строка = один порт»).

## [2026-12-18 09:10, B223] Q1205+Q1219+Q1230+Q1234+Q1236 (ZenGlanceManager) — кластер 5 портов listener/event+guard-семьи, размеры 12/14/15/8/12 у easy-прокси (default'ы: flat-семья — кластер ВЫПОЛНЕН; f64-арифметика позиционирования)
- Контекст: кластер B223 (ZenGlanceManager listener/event + guard family — 5 порта DONE): размеры по очереди 12 (Q1205 setupEventListeners :54) / 14 (Q1219 onUnload :320 — PUBLIC) / 15 (Q1230 isGlanceLoadAllowed :521 — border) / 8 (Q1234 prepareGlanceAnimation :640) / 12 (Q1236 setupGlancePositioning :678 — border; f64-арифметика) — СМЕШАННАЯ семья: listener-wiring + unload-teardown + load-guard + animation-prep (B222-делегация) + positioning.
- Выбранные default'ы (непрерывный режим): (1) flat-семья-эвристика (прецеденты #10–#17) — тела ПЛОСКИЕ линейные последовательности (5-ногая wiring; guard-пара 2/2/N-ног; 0/1-ногая guard+check; 5-ногая prep-цепь; 4-ногая positioning); одна семья = одна итерация. (2) f64-арифметика setupGlancePositioning (top/left — IEEE 754 зеркалирует JS Number; деление на 2 точно в binary) — швы store_original_position несут вычисленную пару; host-проба + Rust-vs-JS harness пинят литералы (12/6.5/0.5/1.25). (3) isGlanceLoadAllowed — JS-truthiness 0-falsy principal (B218-урок: Some(0) → false) + try/catch-шв Result<(), ()> (Err → false). (4) onUnload — loop-шв remove_tab ×N (host даёт упорядоченный список таб-хэндлов; slice-порядок = leg-порядок).
- Что нужно для решения: не требуется — default'ы записаны и применены (код-комментарии B223-блока manager_lifecycle.rs + FINDINGS B223); пересмотр только если пользователь потребует разделения listener/guard/animation/positioning на отдельные итерации.
- Альтернативы: строгий сплит (две итерации); struct вместо f64-четвёнки у store-шва (те же 4 значения — нарушение минимальности); generic unload-порт с guard-швом (пара веток SLITась бы в одну строку).

## [2026-12-18 09:30, B224] Q1260+Q1261+Q1269+Q1275+Q1282 (ZenGlanceManager) — кластер 5 портов open/delete-lifecycle-семьи, размеры 12/11/13/11/12 у easy-прокси (default'ы: flat-семья — кластер ВЫПОЛНЕН; async-ORDERED-шв)
- Контекст: кластер B224 (ZenGlanceManager open/delete lifecycle family — 5 порта DONE): размеры по очереди 12 (Q1260 imageBitmapToObjectURL :1237 — ASYNC) / 11 (Q1261 deleteGlance :1250) / 13 (Q1269 quickOpenGlance :1464 — PUBLIC; border) / 11 (Q1275 onLocationChangeOpenGlance :1603) / 12 (Q1282 shouldOpenTabInGlance :1761 — PUBLIC) — СМЕШАННАЯ семья: async-bitmap-конвертер + glance-deleter + quick-opener + location-change-opener + tab-open predicate.
- Выбранные default'ы (непрерывный режим): (1) flat-семья-эвристика (прецеденты #10–#18) — тела ПЛОСКИЕ (6-ногая async-цепь; 1/2-ногая guard-delete; 4-ногая flag-pair цепь; 1/4-ногая guard+chain; 0/1/2-ногая &&-цепь); одна семья = одна итерация. (2) imageBitmapToObjectURL ASYNC (QUESTIONS #11-прецедент): sync-порт + await convertToBlob точка = ORDERED-шов (хост заводит реальный await; close-нога ПОСЛЕ await — order-quirk закреплён пинами). (3) quickOpenGlance — IMPORTANT order-quirk (#setGlanceStates() ДО #configureGlanceElements() — comment-документированная зависимость) + flag-пара true/false VERBATIM. (4) shouldOpenTabInGlance — SIX-conjunct && short-circuit; redundant-параметр has_glance_id убран (has_attribute-шов покрывает 3-ю конъюнкцию — минимальность швов).
- Что нужно для решения: не требуется — default'ы записаны и применены (код-комментарии B224-блока manager_lifecycle.rs + FINDINGS B224); пересмотр только если пользователь потребует разделения async/lifecycle/predicate на отдельные итерации.
- Альтернативы: строгий сплит (две итерации); async-обёртка PortFuture вместо ORDERED-шва (нарушение sync-формы порта); struct вместо f64-шестёрки у bitmap-швов (те же значения — нарушение минимальности); guard-шв вместо value-потока у &&-конъюнктов (ноги-свидетели были бы лишними).

## [2026-12-18 09:50, B225] Q1207+Q1220+Q1259+Q1264+Q1291 (ZenGlanceManager) — кластер 5 портов create/animate/predicate-семьи, размеры 15/16/14/15/14 у easy-прокси (default'ы: flat-семья — кластер ВЫПОЛНЕН; onTabOpen-коллизия)
- Контекст: кластер B225 (ZenGlanceManager create/animate/predicate family — 5 порта DONE): размеры по очереди 15 (Q1207 createDetachedHost :73) / 16 (Q1220 createBrowserElement :343) / 14 (Q1259 animateSidebarButtons :1222) / 15 (Q1264 createClosingDataFromOriginalPosition :1338 — PURE f64) / 14 (Q1291 isActivationKeyPressed :1963 — PURE bool) — СМЕШАННАЯ семья: DOM-фабрики + spring-анимация + pure-data ×2.
- Выбранные default'ы (непрерывный режим): (1) flat-семья-эвристика (прецеденты #10–#19) — тела ПЛОСКИЕ (5-ногая wiring-цепь; 6/8-ногая ??-ветка; 0/3-ногая guard-анимация; чистый f64 без ног; чистый bool без ног); одна семья = одна итерация. (2) onTabOpen (:1780, Q1283) DEFERRED — канон on_tab_open ЗАНЯТ (zen::folders::on_tab_open + zen::compact_mode::ZenCompactMode::on_tab_open — коллизия имени в Rust-наборе); default: в кластере заменён на isActivationKeyPressed (тот же размер 14, flat, без DOM); onTabOpen — в последующую итерацию с дискриминирующим именем (напр. on_glance_tab_open) после отдельного решения. (3) createBrowserElement — имя СОХРАНЕНО: одноимённая функция в engine/ExtensionParent.sys.mjs вне очереди (0 строк FUNCTION_QUEUE); marketplace.rs create_browser_element — параметр-замыкание НЕ pub fn (определение не конфликтует). (4) XUL-шаблон createDetachedHost — порт-собственная verbatim-константа ZEN_GLANCE_DETACHED_XUL (прецедент ZEN_WELCOME_XUL в zen/welcome/startup.rs); нога лога несёт литерал. (5) ID-очереди сверены по queue-строкам: Q1264/Q1291 (первоначальная догадка Q1273/Q1283 — исправлена до коммита; Q1273 = removeParentBackground, Q1283 = onTabOpen).
- Что нужно для решения: не требуется — default'ы записаны и применены (код-комментарии B225-блока manager_lifecycle.rs + FINDINGS B225); пересмотр только если пользователь потребует (a) отдельного имени для onTabOpen или (b) разделения DOM-фабрик/анимации/pure-data на отдельные итерации.
- Альтернативы: onTabOpen с префикс-именем сразу (нарушение канона camel-split — имя файла-владельца не часть канона); parseXUL-шов с возвратом хоста вместо fragment (потеря бы nogи firstElementChild — property-read host-side); struct вместо f64-четвёрки у closing-data (те же значения — нарушение минимальности).

## [2026-12-18 10:10, B226] Q1212+Q1251+Q1256+Q1290+Q1292 (ZenGlanceManager) — кластер 5 портов command/finalizer-семьи, размеры 17/18/19/16/19 у easy-прокси (default'ы: flat-семья — кластер ВЫПОЛНЕН; onSearchSelectCommand-коллизия)
- Контекст: кластер B226 (ZenGlanceManager command/finalizer family — 5 порта DONE): размеры по очереди 17 (Q1212 insertIntoContextMenu :222) / 18 (Q1251 finalizeGlanceOpening :1030) / 19 (Q1256 handleConfirmationTimeout :1150) / 16 (Q1290 openGlanceForBookmark :1939 — PUBLIC) / 19 (Q1292 createGlanceDataFromBookmark :1984) — СМЕШАННАЯ семья: DOM-wiring + finalizer-батч + timeout-guard + bookmark-опенеры ×2.
- Выбранные default'ы (непрерывный режим): (1) flat-семья-эвристика (прецеденты #10–#20) — тела ПЛОСКИЕ (7-ногая wiring-цепь; 9/10-ногая батч-цепь с remove-guard; 4-конъюнктивный guard + 3 ноги; 2/6-ногая guard-делегация; 3 ноги + f64-арифметика); одна семья = одна итерация. (2) onSearchSelectCommand (:2128, Q1299) DEFERRED — канон on_search_select_command ЗАНЯТ lib.rs mock-методом (коллизия имени в Rust-наборе; прецедент onTabOpen B225); кластерный слот закрыт четвёркой остатка; onSearchSelectCommand — в последующую итерацию с дискриминирующим именем (напр. on_search_command_glance) после отдельного решения. (3) finalizeGlanceOpening — МЁРТВЫЙ параметр browserElement СОХРАНЕН портом как _browser_element (JS-сигнатурная верность; квирк записан в FINDINGS — не чинить). (4) createGlanceDataFromBookmark — шв getBoundsWithoutFlushing возвращает (top, left, width, height) четвёрку (property-reads host-side); NEGATIVE-NUMBER-арифметический квирк (комментарий «corrected later») записан в FINDINGS — не чинить. (5) handleConfirmationTimeout setTimeout 3000 lambda-тело + insertIntoContextMenu openGlance-lambda — host-wired async (квирки в FINDINGS).
- Что нужно для решения: не требуется — default'ы записаны и применены (код-комментарии B226-блока manager_lifecycle.rs + FINDINGS B226); пересмотр только если пользователь потребует (a) отдельного имени для onSearchSelectCommand или (b) разделения wiring/finalizer/bookmark на отдельные итерации.
- Альтернативы: onSearchSelectCommand с префикс-именем сразу (нарушение канона camel-split — имя файла-владельца не часть канона); 4 f64-параметра rect дублирующие возврат шва (design-дефект — пойман до коммита и убран); struct вместо 6-тайпла glance-data (те же значения — нарушение минимальности).

## [2026-12-18 10:30, B227] Q1226+Q1235+Q1257+Q1262 (ZenGlanceManager) — кластер 4 порта animate-семьи, размеры 19/20/21/19 у easy-прокси (default'ы: flat-семья — кластер ВЫПОЛНЕН; animateGlanceOpening-DEFERRED)
- Контекст: кластер B227 (ZenGlanceManager animate family — 4 порта DONE): размеры по очереди 19 (Q1226 animateOverlayButtons :447) / 20 (Q1235 animateParentBackground :652) / 21 (Q1257 animateGlanceClosing :1178) / 19 (Q1262 animateParentBackgroundClose :1267) — ОДНОРОДНАЯ animate-семья: spring-анимации + closing-оркестратор.
- Выбранные default'ы (непрерывный режим): (1) flat-семья-эвристика (прецеденты #10–#21) — тела ПЛОСКИЕ (2-ногая spring+then цепь; 4-ногая closest+styles+spring цепь; 0/4/7-ногая guard+branch+делегации цепь; 3-ногая spring+then+opacity цепь); одна семья = одна итерация. (2) animateGlanceOpening (Q1233 :614 s=20) DEFERRED — async-Promise executor + await getElementPreviewData + Map-get + поле-запись (medium форма; отдельная итерация B228; async-форма-прецедент B216/B224). (3) Модульные константы GLANCE_BACKGROUND_SCALE = 0.97 (:9) + GLANCE_OPEN_BOUNCE = 0.2 (:10) — порт-собственные VERBATIM-константы ZEN_GLANCE_BACKGROUND_SCALE / ZEN_GLANCE_OPEN_BOUNCE (прецедент ZEN_GLANCE_DETACHED_XUL B225); scale-шаблон «scale(0.97)» форматируется ПОРТОМ (f64 Display-форма). (4) .then-тела (opacity-reset / clearContainerStyles) — host-wired async (квирки в FINDINGS — не чинить); trailing opacity = 1 в animateParentBackgroundClose — синхронная запись ДО then-колбэка (квирк — не чинить). (5) animateGlanceClosing — делегации prepareGlanceForClosing/animateSidebarButtons (B225)/animateParentBackgroundClose (B227-sibling)/executeClosingAnimation через швы (B223-делегационный прецедент); return Option<u64> (guard/branch → None).
- Что нужно для решения: не требуется — default'ы записаны и применены (код-комментарии B227-блока manager_lifecycle.rs + FINDINGS B227); пересмотр только если пользователь потребует (a) включения animateGlanceOpening в кластер или (b) разделения animate/close-подсемейств.
- Альтернативы: включить animateGlanceOpening в кластер (async-Promise executor + await усложняют модель ног — medium-итерация чище); константы аргументами шва (модульные JS-константы — порт-собственная вербатим-форма вернее); direct-вызовы портов вместо швов у animateGlanceClosing (вложенные швы удвоили бы параметрику — B223-делегационный прецедент).

## [2026-12-18 11:40, B228] Q1272+Q1279+Q1280+Q1289 (ZenGlanceManager) — кластер 4 порта close-flow/tab-close/domains/full-open, размеры 21/23/23/22 у easy-прокси (default'ы: flat-семья — кластер ВЫПОЛНЕН; animateGlanceOpening-DEFERRED → B229)
- Контекст: кластер B228 (ZenGlanceManager — 4 порта DONE): размеры по очереди 21 (Q1272 quickCloseGlance :1516 PUBLIC) / 23 (Q1279 manageTabClose :1685 PUBLIC) / 23 (Q1280 tabDomainsDiffer :1716 PUBLIC) / 22 (Q1289 animateFullOpen :1911 ASYNC) — ОДНОРОДНАЯ close-flow-семья: quick-close + tab-close + domains-предикат + full-open-анимация.
- Выбранные default'ы (непрерывный режим): (1) flat-семья-эвристика (прецеденты #10–#22) — тела ПЛОСКИЕ (2/3/4-ногая guard-матрица quick-close; 1/4/4-ногая attribute-guard цепь manage-tab-close; 0/1/2-ногая guard-цепь tab-domains-differ; 8-ногая early-writes+await+resets+deactivate цепь full-open); одна семья = одна итерация. (2) animateGlanceOpening (Q1233 :614 s=20) DEFERRED → B229 — async-Promise executor + await getElementPreviewData + Map-get + поле-запись (medium форма; async-форма-прецедент B216/B224). (3) quickCloseGlance — JS-деструктурирующие DEFAULTS (true/true/false/true) host-resolved; порт получает resolved-булы; removeParentBackground — БЕЗУСЛОВНАЯ делегация (guard ВНУТРИ B225-порта). (4) manageTabClose — setNewID-тернар в порту (Some(old) при различии, None при совпадении); ignoreClose-reset-запись — шов; return !isDifferent. (5) tabDomainsDiffer — try/catch → true host-wired (Rust-порт не видит throw — FINDINGS квирк); «about:» startsWith — чистая in-port проверка; newURI-host — шов. (6) animateFullOpen — await-точка как ORDERED-шов (B224-прецедент; порт синхронен, host навешивает реальный await); early-writes «100%»/«100%» + scale-тройка [1, 1.005, 1] + options {250, ease-in-out} — порт-литералы.
- Что нужно для решения: не требуется — default'ы записаны и применены (код-комментарии B228-блока manager_lifecycle.rs + FINDINGS B228); пересмотр только если пользователь потребует (a) включения animateGlanceOpening в кластер или (b) переноса try/catch-маппинга в порт.
- Альтернативы: включить animateGlanceOpening в кластер (async-Promise executor + await + Map-get усложняют модель ног — medium-итерация чище); try/catch → true как явный bool-параметр шва (host-wired форма точнее отражает JS-семантику); direct-вызовы портов вместо швов (вложенные швы удвоили бы параметрику — B223-делегационный прецедент).

## [2026-12-18 12:50, B229] Q1233+Q1227 (ZenGlanceManager) — medium-пара 2 порта opening-executor + preview-data, размеры 20/22 (default'ы: async-Promise executor host-wired — пара ВЫПОЛНЕНА)
- Контекст: пара B229 (ZenGlanceManager — 2 порта DONE): размеры по очереди 20 (Q1233 animateGlanceOpening :614 ASYNC — отложен из B227/B228) и 22 (Q1227 getElementPreviewData :474 ASYNC — сосед, вызывается из animateGlanceOpening через await); medium-правило 1–2 за итерацию соблюдено (ровно 2).
- Выбранные default'ы (непрерывный режим): (1) ОБА порта СИНХРОННЫ — async-форма как ORDERED-швы (прецедент B224 imageBitmapToObjectURL/B226): animateGlanceOpening — async-Promise executor тело host-wired (FIXME(cheffy) квирк — колбэк ОБЯЗАН быть async); getElementPreviewData — ДВА await-шва (drawSnapshot + imageBitmapToObjectURL — второй B224 DONE-sibling делегация). (2) data.width && data.height — NUMERIC TRUTHINESS guard: f64 != 0.0 зеркало (0 falsy; NaN TRUTHY — JS-семантика сохранена; урок B218/B225). (3) getElementPreviewData арифметика (clientX/zoom + rect.left и т.д.) — в порту (IEEE 754); zoomLevel + devicePixelRatio host-resolved (optional-chaining || 1 цепь). (4) drawSnapshot «transparent» — VERBATIM-литерал порт-стороны; undefined 4-й аргумент host-side (шов несёт три аргумента — FINDINGS квирк). (5) executeGlanceAnimation (Q1240 s=49 — не портирован) + onLocationChange (gZenViewSplitter — другой класс) + prepareGlanceAnimation (B213 DONE) — делегации через швы (B223-прецедент).
- Что нужно для решения: не требуется — default'ы записаны и применены (код-комментарии B229-блока manager_lifecycle.rs + FINDINGS B229); пересмотр только если пользователь потребует (a) переноса async-формы в порт или (b) разделения пары на две итерации.
- Альтернативы: async-форма портов (нестабильна в Rust-порте — ORDERED-швы B224 прецедент надёжнее); width/height как u64-параметры (f64-зеркало TRUTHINESS точнее — NaN-кейс); undefined 4-й аргумент drawSnapshot как Option-шов (три аргумента проще — квирк задокументирован).

## [2026-12-18 08:35, B230] Q1266+Q1274+Q1294+Q1301 (ZenGlanceManager) — кластер 4 порта closing-finalizer/states-reset/split/search-open семьи, размеры 28/29/27/22 (default'ы: flat-family — кластер ВЫПОЛНЕН; shouldShowDeckSelected-коллизия DEFERRED)
- Контекст: кластер B230 (ZenGlanceManager — 4 порта DONE): размеры по очереди 28 (Q1266 finalizeGlanceClosing :1375 — ASYNC-хвост) / 29 (Q1274 resetGlanceStates :1563 PRIVATE) / 27 (Q1294 splitGlance :2017 ASYNC) / 22 (Q1301 openGlanceForSearch :2165 PRIVATE) — СМЕШАННАЯ семья: closing-финализатор + states-reset + glance-сплиттер + search-opener; тела ПЛОСКИЕ (модель ног 2/9/10/11 + 2/5/6/8/10 + 0/3/4/5 + 2 — все wiring-цепи, без рекурсии).
- Выбранные default'ы (непрерывный режим): (1) flat-family-эвристика (прецеденты #10–#23) — размеры 22–29 пограничные, но тела ПЛОСКИЕ (leg-модель прямая); одна семья = одна итерация. (2) shouldShowDeckSelected (Q1298 :2095 s=27) DEFERRED — канон should_show_deck_selected ЗАНЯТ lib.rs mock-методом (коллизия имени в Rust-наборе; прецеденты onTabOpen B225 / onSearchSelectCommand B226); кластерный слот закрыт четвёркой остатка; shouldShowDeckSelected — в последующую итерацию с дискриминирующим именем после отдельного решения. (3) finalizeGlanceClosing — DUPLICATE removeAttribute «animate» (нога 0 и нога 4 — JS вызывает дважды) — QUIRK, не чинить; quickCloseGlance {clearID: false} — делегация B228 DONE-порта (bool-аргумент); cleanupGlanceElements (Q1267 s=39 — не портирован) + resetGlanceState (B213) + setAnimationState (B225) + quickOpenGlance (B224) — через швы (B223-делегационный прецедент); resolve — host-wired хвост. (4) resetGlanceStates — МНОЖЕСТВЕННОЕ число — отдельная строка очереди от единственного resetGlanceState (B213 — doc-заметка в порту); SHORT-CIRCUIT guard (parentHasBrowser && !hasAttribute «split-view» — attr-нога ТОЛЬКО при parentHasBrowser); leg-матрица 2/5/6/8/10. (5) splitGlance ASYNC — await fullyOpenGlance {forSplit: true} = ORDERED-шов (B224-паттерн; порт синхронен, host заводит реальный await); ДВА in-port тернара (порядок табов + индекс 0/1) + «vsep» VERBATIM; optional-chaining closest «.browserSidebarContainer» — Option-шов. (6) openGlanceForSearch — in-port IEEE 754 /2 арифметика (width / 2, height / 2 — точно для конечных double); порт-собственные литералы (url undefined — None-форма; width 0; height 0 — QUIRK: openGlance с нулевым размером); getBoundsWithoutFlushing — B226-конвенция четвёрки (используются лишь width/height).
- Что нужно для решения: не требуется — default'ы записаны и применены (код-комментарии B230-блока manager_lifecycle.rs + FINDINGS B230); пересмотр только если пользователь потребует (a) отдельного имени для shouldShowDeckSelected или (b) разделения finalizer/reset/split/search на отдельные итерации.
- Альтернативы: shouldShowDeckSelected с префикс-именем сразу (нарушение канона camel-split — имя файла-владельца не часть канона); async-обёртка splitGlance вместо ORDERED-шва (B224-прецедент надёжнее); direct-вызовы портов resetGlanceState/setAnimationState/quickOpenGlance вместо швов (вложенные швы удвоили бы параметрику — B223-делегационный прецедент).

Открытых вопросов: 25 (выше — B197 Q1343/Q1344/Q1349; B198 Q2994 enabled; B204 Q2401 isPrivateWindow; B206 Q1488/Q1493/Q1494; B208 Q1496/Q1500/Q1463/Q1492; B208 Q1477 cancelDownload; B209 Q0453 uninit; B212 Q1716 createRenderRoot + Q1755 map; B213 Q1715 render + Q1726 IntersectionObserver; B215 Q1717/Q1718/Q1719/Q1758 cluster-size (flat-family default — выполнен); B216 Q1754/Q1759/Q1760/Q1762 cluster-size + async-форма (default'ы — выполнены); B217 Q1727/Q1728/Q1729/Q1730 cluster-size + inner-closure + generic-имена (default'ы — выполнены); B218 Q1737/Q1738/Q1739/Q1742 cluster-size + medium-per-branch + JS-truthiness-квирк (default'ы — выполнены); B219 Q1271/Q1268/Q1258/Q1277/Q1278 mixed-family + singular/plural (default'ы — выполнены); B220 Q1211/Q1224/Q1287/Q1288/Q1295 mixed-family + pinning-пара (default'ы — выполнены); B221 Q1210/Q1222/Q1270/Q1284/Q1285 mixed-family + setAttribute-string (default'ы — выполнены); B222 Q1238/Q1239/Q1265/Q1225/Q1221 preview-trio + truthiness-пара + options-tuple (default'ы — выполнены); B223 Q1205/Q1219/Q1230/Q1234/Q1236 listener-family + f64-positioning + truthiness-principal (default'ы — выполнены); B224 Q1260/Q1261/Q1269/Q1275/Q1282 open/delete-lifecycle + async-ORDERED-шв (default'ы — выполнены); B225 Q1207/Q1220/Q1259/Q1264/Q1291 create/animate/predicate + onTabOpen-коллизия-DEFERRED + XUL-verbatim-константа (default'ы — выполнены); B226 Q1212/Q1251/Q1256/Q1290/Q1292 command/finalizer + onSearchSelectCommand-коллизия-DEFERRED + dead-param-quirk (default'ы — выполнены); B227 Q1226/Q1235/Q1257/Q1262 animate-семья + animateGlanceOpening-DEFERRED + константы-порт-собственные (default'ы — выполнены); B228 Q1272/Q1279/Q1280/Q1289 close-flow/tab-close/domains/full-open + try-catch-host-wired + await-ORDERED-шов (default'ы — выполнены); B229 Q1233/Q1227 opening-executor + preview-data medium-пара + async-ORDERED-швы ×2 + numeric-truthiness (default'ы — выполнены); B230 Q1266/Q1274/Q1294/Q1301 closing-finalizer/states-reset/split/search-open + shouldShowDeckSelected-коллизия-DEFERRED + duplicate-animate-квирк (default'ы — выполнены)). Прочие ВСЕ 32 вопроса закрыты решением пользователя 2026-12-17 (см. «Закрытые»: #25–#32 — question-tool 11:15; #1–#24 — question-tool 11:30, пакетное одобрение default'ов; три начальных — настройка цели).

## Закрытые

### [2026-12-17, настройка цели] Критерий завершения «полной переписи» + судьба «хвоста» очереди — ЗАКРЫТ
- Вопрос агента: критерий завершения; судьба строк collision_unconfirmed/stub_demoted/ambient_demoted.
- Ответ пользователя 2026-12-17: работать, пока есть функции; остановка и ожидание ответа — только когда ВСЕ функции исчерпаны.
- Уточнение «хвоста» (агент, верификация FUNCTION_QUEUE.md 2026-12-17): формулировка «в хвосте» была неточной. Файл очереди (7033 строки): основная таблица Audited inventory (Q0001–Q3213, строки ~38–3250, сортировка по путям файлов) — DONE и NOT_STARTED ПЕРЕМЕШАНЫ; секция Sorted queue (строки 4220–7033, конец файла) — все 2808 NOT_STARTED, сортировка easy→hard: collision 306 (sort 1–2428, преимущественно начало — мелкие easy-строки), stub R3 157 (sort 10–2415: 150 «stub-body» + 7 «declaration-only; trait declaration without impl body»), ambient .d.ts 380 (sort 2429–2808 — физический хвост файла, size=-1, «no body»). Т.е. collision/stub — НЕ «после всех DONE»; буквально в конце файла — только ambient .d.ts.
- Итоговое правило: collision/stub-функции портируются по мере подхода их кластеров; ambient .d.ts — не единицы реализации (R1), закрываются задокументированным обоснованием в FINDINGS.

### [2026-12-17, настройка цели] Push-токен в URL origin — ЗАКРЫТ
- Вопрос агента: подтверждение токена в origin URL (на машине нет credential helper/gh; push без токена не проходит).
- Ответ пользователя 2026-12-17: оставить текущий токен. Переписка происходит ТОЛЬКО на локальном ПК и с ЛОКАЛЬНОЙ моделью; ничего в сеть не утекает.
- Итог: origin URL с токеном оставлен (хранится только в локальном .git/config, в коммиты не попадает — grep-проверка 0 вхождений в доках).

### [2026-12-17, настройка цели] Поведение с complex-элементами — ЗАКРЫТ
- Вопрос агента: откладывать ли complex (по старой схеме — отдельная сессия с вопросом вперёд) или пробовать.
- Ответ пользователя 2026-12-17 (суть дословно): «Пробовать, но если возникает слишком много вопросов, откладывать функцию, пробовать следующую. Если все функции исчерпаны — остановиться и ждать ответа от пользователя. НО ТОЛЬКО ЕСЛИ ВСЕ ФУНКЦИИ ЗАКОНЧИЛИСЬ!!! ПОКА ФУНКЦИИ ЕСТЬ — ПРОДОЛЖАТЬ РАБОТУ!!!»
- Реализация: GOAL.md §1 (правило complex обновлено 2026-12-17); PROMPT_GOAL.md «PROMPT_GOAL v2» (правило 3 + процедура + критерий завершения).
- Default-порог «слишком много вопросов» (решение агента, корректируемо): ≥3 нерешаемых вопросов по одной функции за одну попытку → отложить функцию в этот журнал и перейти к следующей.

### [2026-12-17 11:15, B128→решение] #25 get/set-пары — ЗАКРЫТ
- Вопрос агента: как именовать сеттер-порт при ОДНОМ canonical-name на две JS-функции; судьба collapsed-пары Q2519/Q2520.
- Ответ пользователя 2026-12-17 (question-tool): одобрить default.
- Итог: set_active free fn + family-pair импорт ратифицированы (атрибуция на геттер-порт = косметический артефакт, DONE честен); collapsed-пара Q2519/Q2520 остаётся ОТЛОЖЕНА (сеттер без sound имени).

### [2026-12-17 11:15, B130→решение] #26 ATTR_STRIP-хазард системно — ЗАКРЫТ
- Вопрос агента: чинить doc'и 6 файлов + ре-бейзлайн cp или признать артефакт?
- Ответ пользователя 2026-12-17 (question-tool): документировать, не трогать.
- Итог: тул НЕ меняется (verbatim-зеркало Python-оригинала); 11 предсуществующих пропусков = known-артефакт (в FINDINGS уже отражён — 7 упоминаний ATTR_STRIP); cp-бейзлайн НЕ ре-бейзлен (счётчики консистентны 130+ батчей).

### [2026-12-17 11:15, B133→решение] #27 Q2516 connectedCallback — ЗАКРЫТ
- Вопрос агента: ратифицировать размещение free fn connected_callback в space_element.rs:1613 или перенести?
- Ответ пользователя 2026-12-17 (question-tool): ратифицировать.
- Итог: space_element.rs остаётся домом (класс-хоум-расхождение задокументировано FINDINGS B133); стабы не тронуты; реэкспорт mod.rs:108 в силе.

### [2026-12-17 11:15, B133→решение] #28 async-линеаризация — ЗАКРЫТ
- Вопрос агента: как линеаризовать await в async-портах (первый — Q2540)?
- Ответ пользователя 2026-12-17 (question-tool): ратифицировать паттерн.
- Итог: sync-порт + шов = ТОЧКА await (порт вызывает шов и продолжает; хост chain'ит Promise; порядок continuations — domain хоста) — КАНОН для всех будущих async-портов (применён B133 Q2540, B140 Q1132/Q1137, B142 Q1127 — всё зелёно).

### [2026-12-17 11:15, B134→решение] #29 markup ×4 — ЗАКРЫТ
- Вопрос агента: схема имён для 4 строк очереди на одном каноне (Q0579/Q0642/Q2522/Q2594).
- Ответ пользователя 2026-12-17 (question-tool): first-come-first-served.
- Итог: B134 занимает bare-name markup (space_element.rs, Q2522); решения по Q2594/Q0579/Q0642 — НА ВРЕМЯ портения (glob-ambiguity проверять при порте; module-qualified имя = нарушение canonical-правила, только с явным решением).

### [2026-12-17 11:15, B135→решение] #30 Q2525 connectedCallback (ZenSpace.mjs:144, nsZenWorkspace, size 191) — ЗАКРЫТ
- Вопрос агента: размещение при НЕМЕДЛЕННОЙ коллизии free fn connected_callback (занята space_element.rs:1613, ратифицирована в #27) + схема override/try-catch.
- Ответ пользователя 2026-12-17 (question-tool): impl-метод в workspace.rs.
- Итог: класс-хоум src/zen/spaces/workspace.rs (существует; nsZenWorkspace реэкспортирован mod.rs:144) — impl-метод НЕ конфликтует с free fn (разные kind — B133-прецедент); (2) assign-шов + boxed closures и (3) Result-шов + console_warn — в силе. ОТЛОЖЕНИЕ СНЯТО — порт запланирован как complex-батч (~350 строк Rust, ~35 швов, 25+ тестов); атрибуцию проверить после аудита.

### [2026-12-17 11:15, B137→решение] #31 Q3138 animate-коллизия — ЗАКРЫТ (решение: расследование)
- Вопрос агента: порт animate (ZenWelcome.mjs:73) при glob-коллизии с zen_library::animate:153 + неподтверждённой атрибуции (body-sim 0.42/0.24 < 0.60; обе строки Q3138/Q1364 — NS).
- Ответ пользователя 2026-12-17 (question-tool): сначала расследовать Q1364.
- Итог: ACTION — сравнить zen_library.rs:153 animate с ZenLibrary.mjs:604 (Q1364) и ZenWelcome.mjs:73 (Q3138); по результатам выбрать (a) module-порт + known-ambiguity или (b) shared-порт. Расследование — сразу после закрытия всех вопросов (2026-12-17).
- Расследование выполнено 2026-12-17 11:40: (1) Q1364 (ZenLibrary.mjs:604, size 3) — ОПРЕДЕЛЕНИЯ animate НЕТ: :604 = CALL-site `gZenUIManager.motion.animate(...)` внутри `static async animateProgress` (Q1362, :547, size 74, NS) — call-site артефакт JS_FUNC_RE того же класса, что Q2669 (решение #24 ратифицировано): лечение = non-portable артефакт + обоснование FINDINGS; граница :604-622 портируется в составе Q1362; body-sim 0.24 против zen_library::animate обоснован (call-строка vs типизированный порт-граница). (2) Q3138 (ZenWelcome.mjs:73) — НАСТОЯЩАЯ функция: variadic pass-through `return getMotion().animate(...args)` в ambient motion; ~10 call-sites WAAPI-стиля (target, keyframes, options).then/.await; shared-порт (b) НЕСОСТОЯТЕЛЕН — формы несовместимы (типизированный spring from/to/config vs variadic WAAPI) → РЕШЕНИЕ = (a): порт в welcome_ops.rs НА ВРЕМЯ кластера; glob-ambiguity с zen_library::animate задокументировать как known (zen::animate явно не использовать); тесты — module-path импорт (B131/#27-прецедент); схема — минимальная по call-sites (B088-прецедент); именование per #29 «решение на время портения». (3) Устаревшие Q-ссылки zen_library.rs:150 (Q1056/Q1058 — сейчас drag-and-drop строки) починены line-count-neutral (Q1362 + пометка Q1364-артефакт). Обе строки очереди остаются NS (аудит-owned). Детали — FINDINGS «Пред-B143: расследование animate».

### [2026-12-17 11:15, B142→решение] #32 handleEvent throw/dispatch — ЗАКРЫТ
- Вопрос агента: Rust-маппинг throw + динамического dispatch this[methodName] (семья 10+ одноимённых строк очереди).
- Ответ пользователя 2026-12-17 (question-tool): Result<(), String>.
- Итог: default ратифицирован — dispatch → два шва (has_method: FnOnce(&str)->bool; call_method: FnOnce(&str); порт владеет шаблоном on_{type}); throw → Result<(), String> (Err = «Unexpected event {type}»; хост маппит в throw). Консистентность семьи обеспечена; портить с этим default в позднем батче.

### [2026-12-17 11:30, question-tool] #1–#24 — ПАКЕТНОЕ ЗАКРЫТИЕ (все default'ы одобрены)
- Вопрос агента: ратификация 24 отложенных вопросов (B082–B126) — все с применёнными default'ами.
- Ответ пользователя 2026-12-17 (question-tool, 3 батча по 8): ОДОБРЕНЫ ВСЕ default'ы.
- Итог по вопросам (номер — тема — решение):
  1. B082 анонимы defineLazyGetter — by design, regex не менять;
  2. B083 Q2402 чужой носитель — принять атрибуцию как есть;
  3. B086 акронимы — порт get_jsonpos (скрипт не тронут);
  4. B087 hsbToRgb NaN/Inf — шов [NaN; 3];
  5. B087 cp #-regex get_browser_bg — не менять (консистентно с #17/#26);
  6. B088 GradientColor/Theme — минимум + generic T;
  7. B089 mediaQuery-швы — минимальный Copy-шов + снапшот;
  8. B090 paint fan-out — флэт 8 аргументов + allow + zero-tie js_min/js_max;
  9. B091 pub(crate) js_to_fixed — single-source + точный ULP-пин;
  10. B092 to_rgb — &dyn шов (Q2462 отдельной строкой);
  11. B093 wave/accent — js_number_to_string pub(crate) переиспользование;
  12. B094 picker — форма B093 + литералы вербатим через шов-аргументы;
  13. B095 GradientColor ext — неопциональные поля (ambient-контракт);
  14. B096 handlePanelClose — AMBIENT CONTRACT не-null швы;
  15. B097 getNativeAccentColor — RESOLVED pref-значение (конвенция B085/B083);
  16. B098 parseSinePath — NaN-зеркало + точный ECMAScript \s (is_js_space);
  17. B099 cp attr-strip — оставить pending (консистентно #5/#26);
  18. B100 updateHighlight — generic <S> + impl FnOnce;
  19. B106 scope engine/ — VERBATIM-ИСКЛЮЧЕНИЕ СОХРАНЕНО: engine вне scope очереди (решение пользователя — WPT/CTS вендоренная инфраструктура);
  20. B107-fix src/zen/tests/ — НЕ трогать (оставить как есть);
  21. B107-fix unique-name promotion — каскад НЕ менять (ручная верификация соседей кластера в батче);
  22. B109 R4a import-path affinity — ФИКС ОДОБРЕН;
  23. B109 pass-2 cross-module — принять как есть (модульная близость не в семантике pass 2);
  24. B126 Q2669 addEventListener — non-portable call-site артефакт, текущее лечение.
  25. B159 Q1119 initMoveTabToFolder — 29 flat-швов vs seam-структура vs host-композиция tabs-тернарника:
     Fork: функция size 60 — ТРИ listener-замыкания (popupshowing/popuphidden/command) с port-owned
     телами (B150/B069-прецедент init_links/init_updater: Box<dyn FnMut + 'static>); tabs-тернарник
     (contextTab?.multiselected ? selectedTabs : [contextTab]) нужен ДВУМ замыканиям — Rust-ownership
     не даёт шарить impl-Fn-швы между двумя boxed-замыканиями.
     Выбрано по умолчанию: ПОЛНОЕ владение портом + ДУБЛИРОВАНИЕ tabs-трио во второй раз
     (29 flat-arg, allow(too_many_arguments)) — консистентно с flat-швами-only (seam-структур
     в кодовой базе НЕТ — прецедентов 0; too_many_arguments использован 47 раз); тернарник остаётся
     PORT-ЛОГИКОЙ (B150: port-owned listener logic), дублирование механистично в harness.
     Альтернативы отклонены: (a) seam-структура — новая конвенция без прецедентов; (b) tabs-тернарник
     host-швом — потеря port-owned control flow; (c) Rc-шеринг швов — Rc<T: Fn> не реализует Call на
     stable, ломает flat-конвенцию. Статус: OPEN (default выбран — работа продолжается).
26. Ретроактивные inline-строки — Q1170 map (:1492, внутри DONE normalizeGroupItems Q1169),
    Q1203 forEach (:2426, внутри DONE styleCleanup Q1202), Q1166 forEach (:1345, внутри
    restoreDataFromSessionStore Q1165 NOT_STARTED), Q1194 forEach (:2261, внутри animateSelect
    Q1191 NOT_STARTED) — dedicated-порт vs композиция владельцем:
    Fork: Q1166/Q1194 разрешатся ЕСТЕСТВЕННО при порте владельцев (тест владельца цитирует
    inline-строку — паттерн B162 работает в обе стороны). Q1170/Q1203 — ОСИРОТЕВШИЕ (владельцы
    уже DONE): dedicated-порт дублирует тело внутри существующего порта; каноническое имя уже
    занято (folders_ops::map — Q1173/B161; «forEach» — ТРОЙНАЯ коллизия строк Q1166/Q1194/Q1203).
    Выбрано по умолчанию: ОТЛОЖИТЬ до отдельного ретроактивного батча после основных строк
    очереди; схема именования решается на старте батча (анализ коллизий: суффиксы? один
    generic-порт + per-row body-шов?); принцип миссия-исчерпания (решение B161 — отказ от
    «навсегда NOT_STARTED») действует.
    Альтернативы отклонены: (a) документирование без порта — нарушает принцип исчерпания;
    (b) немедленный порт в B163 — схема именования не решена, риск ложной атрибуции;
    (c) цитирование уже занятых имён (gaming аудита) — нарушение эквивалентности.
    Статус: OPEN (default выбран — работа продолжается: B163 = Q1143 changeFolderToSpace).
27. Анимационное семейство — N boxed-callback'ов при неизвестном N итераций
    (animateUnloadAll Q1187 :1964 size 47: Promise.all поверх #createAnimation
    на каждый табулярный/групповой элемент — число итераций = folder.tabs.length,
    СТАТИЧЕСКИ НЕИЗВЕСТНО):
    Fork: прецедент B159 (init_move_tab_to_folder — 'static Box + ДУБЛИРОВАНИЕ
    замыканий по СТАТИЧЕСКИ известному числу слотов) НЕПРИМЕНИМ — цикл N
    итераций, дублирование невозможно. Обходные пути: (a) GENERIC per-iteration
    порт тела (отдельная fn + оркестратор; атрибуция Q1187 цитатой владельца —
    работает, но добавляет лишний порт); (b) шов-коллекция: порт строит
    Vec<Box<dyn FnOnce+'static>> и отдаёт его хосту одним швом (список
    колбэков — хост fire'ает сам; конвенция не нарушена — колбэки 'static);
    (c) отложить до dedicated-окна anim-семейства (Q1174/Q1182/Q1185/Q1187/
    Q1189/Q1191 — 6 строк, общий дизайн Promise-машинерии).
    Выбрано по умолчанию: (c) — ОБЩИЙ ДИЗАЙН anim-семейства (Promise-машина +
    rAF-швы + счётчики) решается ОДНИМ окном; внутри окна (b) как рабочий
    паттерн. Б164 — ВНЕ anim-семейства.
    Альтернативы отклонены: (a) premature-порт вне общего дизайна — риск
    переделки; немедленный (b) в isolation — 47 > medium-темп при отсутствии
    Promise-контекста соседей.
    Статус: OPEN (default выбран — B164 выбирается вне anim-семейства).

## 28. Q1228+Q1229 lastLinkClickData — R3 micro-body ложное понижение верного порта + set_-префикс-слепота (РАЗРЕШЁН в B175)
- **Наблюдение**: порты set/get пары УЖЕ СУЩЕСТВУЮТ (manager_accessors.rs:236/:243, B5-эра, тест-бин
  7 тестов GREEN), но строки Q1228/Q1229 NOT_STARTED. Два наложившихся механизма:
  (a) сеттер `set_last_link_click_data` НЕВИДИМ аудиту (B173-урок: set_-префикс ≠ канон-имя);
  (b) геттер `last_link_click_data` (канон ✓) ПОНЖЕН R3 micro-body-правилом: orig
  «return this.#lastLinkClickData» → 6 токенов (camel-split) ≥ 4, rw «store.value» → 2 ≤ 3,
  sim ≈ 0.0 < 0.2 (лексический разрыв this/#field vs store.value) → «stub-body (R3)» — ложное
  понижение ВЕРНОГО зеркала-порта; до R4-цитирования дело не доходит (R3 фильтрует ПЕРЕД R4).
  Плюс:orig_multiplicity=2 (сеттер+геттер строки делят канон-имя) → collision-ветка; и тест-бин
  НЕ цитирует file:line (B5-эра до конвенции цитат) → citation-рёбра нет вообще.
- **Вопрос**: чинить ли аудит (micro-сигнал — слабейший эвристический сигнал R3) и как
  разрешить атрибуцию при 2 real-match-кандидатах (tie affinity zen/glance → sim-tiebreak
  проваливается: лексическая дистанция геттер-порта к оригиналу ≈ 0)?
- **Default (выбран, непрерывный режим)**: (1) ПРАВКА АУДИТА: micro-body-сигнал НЕ понижает
  строку, когда для неё существует citation-рёбро (тест цитирует точный file:line + канон-имя —
  прямое свидетельство; stub_marked/todo/noop/decl-only сигналы понижают безусловно как прежде).
  (2) B173-паттерн: сеттер → НОВЫЙ модуль manager_link_click_set.rs под КАНОН-именем; геттер
  остаётся; родительский уровень сеттер НЕ реэкспортирует. (3) РАЗДЕЛЕНИЕ ЦИТАТ: тест-бин
  сеттера цитирует ТОЛЬКО :502, новый getter-only бин цитирует ТОЛЬКО :511 (рёбра не
  перекрёстные); getter-only бин НЕ импортирует модуль сеттера (affinity: getter 2 > setter 1 →
  unique winner без sim); сеттер-бин: tie → sim → сеттер-порт побеждает (0.25 vs 0.0 —
  эмпирическая проверка). (4) ИЗМЕРЕНИЕ: бэкап очереди → аудит → DIFF всех статусов; каждое
  побочное изменение — расследовать (легитимный фикс или регрессия → откат).
- **Риск**: правка R3 может перевернуть другие строки — митигируется диффом; если регрессии —
  откат правки аудита, Q1228/Q1229 отложить (3-вопросный порог не достигнут: это вопрос №1).
- **Разрешение (B175)**: первая попытка (waiver = только test-citation) — измерение дало 6 флипов,
  из них 3 ложных DONE (Q1803/Q1881/Q1893: сестринские тесты цитировали чужие строки в своих
  комментариях → рёбра протекли на коллидирующие имена). Рефинамент waiver = test-citation строки
  + doc-claim САМОГО порта (basename+range из comment-блока над сигнатурой). Ре-аудит: РОВНО три
  легитимных флипа (Q1228/Q1229/Q2080 — третий бонус: порт уже цитировал свою строку); регрессии
  откачены. Метод измерения (бэкап очереди → аудит → DIFF статусов) признан рабочим для будущих
  правок аудит-эвристик.
