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

## [2026-12-17 01:20, B082] Анонимные функции в ChromeUtils.defineLazyGetter (MAX_OPACITY/MIN_OPACITY) отсутствуют в очереди — баг аудита или design?
- Контекст: правило GOAL.md §5 (пользователь): «функция не в очереди → выяснить, почему .rs-скрипт аудита её не нашёл, исправить баг и улучшить скрипт». При выборе кластера B082 (ZenGradientGenerator.mjs) обнаружено, что lazy-значения `lazy.MAX_OPACITY`/`lazy.MIN_OPACITY` (оригинал :142–:152), от которых зависит `layerIntensity` (Q2451), НЕ присутствуют в FUNCTION_QUEUE.md. Расследование: внутри `ChromeUtils.defineLazyGetter` они заданы АНОНИМНЫМИ стрелками; `JS_FUNC_RE` (compare_progress.rs:87, audit_functions.rs iter_original) матчит только именованные вхождения (4 альтернативы: function/method/getter/setter) — анонимные лямбды исключены ДИЗАЙНО (прецедент B079 lambda-tail). Баг скрипта не найден: regex работает по спецификации; «чин» изменил бы глобальную семантику очереди и создал дубли с класс-геттерами Q2490/Q2491 (:1990/:1994).
- Выбранный default: by design — анонимные лямбды не являются единицами очереди; порт `layer_intensity` принимает currentOpacity/maxOpacity/minOpacity явными параметрами (задокументированный шов в `src/zen/spaces/gradient_alpha.rs`); regex НЕ менялся. Вердикт зафиксирован в FINDINGS «B082» §5-вердикт.
- Что нужно для решения: одобрение пользователя на расширение audit-functions (анонимные функции внутри defineLazyGetter и других wrapper'ов как отдельные строки очереди) — либо подтверждение текущего design.
- Альтернативы: (a) оставить как есть (default — применён); (b) расширить regex аудита на анонимные функции в известных wrapper'ах (глобальная перестановка очереди + риск дублей); (c) ручные строки очереди без изменения regex (нарушение идемпотентности audit ×2).

## [2026-12-17 01:55, B083] Атрибуция Q2402 (isDarkMode ZenGradientGenerator) на чужого носителя имени — улучшать ли audit-functions?
- Контекст: в кластере B083 обнаружена коллизия канон-имени: `is_dark_mode` уже существовал в `zen::boosts::editor_ops` (ДРУГОЙ оригинал — `ZenBoostsEditor.mjs:66`, Q0441/Q1637). Порт Q2402 (`ZenGradientGenerator.mjs:346`) выполнен по рецепту store_path (module-qualified канон `zen::spaces::theme_values::is_dark_mode`, без плоского re-export — glob-пара zen/mod.rs не амбивальна, check 119 Δ0). Однако audit-functions (name-based по дизайну) атрибутировал строку Q2402 на `rewritten-rust/src/zen/boosts/editor_ops.rs:23` (первый носитель имени в порядке скана) вместо `src/zen/spaces/theme_values.rs:51`. DONE-статус при этом ЧЕСТНЫЙ: R4 test-citation сработал (тест цитирует `ZenGradientGenerator.mjs:346` + module-path импорт), порт и 7 тестов зелёные — дефект только в колонке rust= очереди.
- Выбранный default: принять атрибуцию как есть (audit name-based по дизайну; порт Q2402 существует и протестирован); дефект записан в FINDINGS «B083». Regex/логика аудита НЕ менялись (прецедент B082 §5-вердикта: изменения глобальной семантики аудита — только с одобрения пользователя).
- Что нужно для решения: одобрение улучшения атрибуции audit-functions — например, tie-break при нескольких носителях имени в пользу модульного дерева, совпадающего с оригиналом (`src/zen/spaces/...` → предпочесть носителя под `src/zen/spaces/`); потенциально затрагивает ДРУГИЕ collision-строки (store_path и т.п.) → требует полного повторного аудита и diff-ревью.
- Альтернативы: (a) оставить как есть (default — применён); (b) tie-break по модульному дереву оригинала (улучшение точности, глобальный эффект); (c) ручная правка строки Q2402 в очереди (нарушит идемпотентность audit ×2).

## [2026-12-17 03:30, B086] Акронимы в canonical_name: getJSONPos → get_jsonpos (не get_json_pos) — переименовать порт или улучшать скрипт?
- Контекст: порт `getJSONPos` (`ZenGradientGenerator.mjs:822`, Q2425) выполнен в B086 как `get_json_pos` (идиоматичный snake_case с разделением акронима), однако `canonical_name("getJSONPos")` = **"get_jsonpos"** (regex `([a-z0-9])([A-Z])` делит только границу lower→Upper: `t_J` → `get_JSONPos` → lower `get_jsonpos`; внутренности акронима `JSONPos` не делятся — N,P,P-o оба не под паттерном). Аудит (name-based, `rust_by_canon`) не нашёл совпадения → строка Q2425 осталась NOT_STARTED ("canonical-name-miss; absence not proven"), R4 test-citation недостижим (требует непустых name-matches). ПРЕЦЕДЕНТ: `getSVGURL` (Q0726) → `get_svgurl` в emoji_ops.rs:13 — DONE через test-citation; конвенция проекта = имя порта СЛЕДУЕТ канон-форме аудита (акроним склеен), а не идиоматичному snake_case.
- Выбранный default: следуя прецеденту get_svgurl — ПЕРЕМЕНОВАТЬ порт в `get_jsonpos` (geometry.rs + mod.rs + тест-бин); скрипт аудита НЕ менять (глобальная семантика canonical_name — только с одобрения пользователя, прецедент B082 §5-вердикта). Порт и 7 тестов остаются валидными (меняется только имя).
- Что нужно для решения: одобрение улучшения `canonical_name` (разделение границы АКРОНИМ+слово: `JSONPos` → `json_pos`) — затрагивает ВСЕ строки с акронимами (getSVGURL, canonicalJSON, baseUrl-семья и т.д.) → полный повторный аудит + diff-ревью + вероятные переименования УЖЕ портированных имён (get_svgurl и др.).
- Альтернативы: (a) переименовать порт в get_jsonpos (default — применён); (b) улучшить canonical_name (точнее идиомы, глобальный эффект, требует одобрения); (c) оставить get_json_pos + ручная правка строки (нарушит идемпотентность audit ×2).

## [2026-12-17 04:20, B087] hsbToRgb: JS бросает TypeError на NaN/±Inf hue — шов для Rust?
- Контекст: `hsbToRgb` (`ZenGradientGenerator.mjs:806`, Q2424, порт `hsb_to_rgb` в B087) вычисляет sector = `floor((((hue % 360) + 360) % 360) / 60) % 6`; при NaN/±Inf hue sector = NaN → `table[NaN]` = undefined → деструктурирование `const [r, g, b] = undefined` БРОСАЕТ `TypeError: undefined is not iterable` (проба Node v24). Устав запрещает `panic!`/`unreachable!`. Вызов (:795) передаёт hue из углов цветовых гармоний (конечные); NaN saturation/brightness НЕ бросает (IEEE-пропагация → [NaN, NaN, NaN] — порт зеркалит, запинено).
- Выбранный default: шов — при `!hue.is_finite()` возврат `[NaN; 3]`; задокументирован в докстринге модуля; тесты пинят шов (zen_spaces_hsb_to_rgb_tests::nan_seam_and_nan_channels).
- Что нужно для решения: одобрение шва или иной выбор (Option-возврат).
- Альтернативы: (a) `[NaN; 3]` (default — применён); (b) `Option<[f64; 3]>` = None при невалидном sector; (c) паника (запрещена уставом).

## [2026-12-17 04:25, B087] compare_progress: `#`-regex скрывает get_browser_bg (6-я скрытая порт-функция) — чинить или нет?
- Контекст: `scripts/compare_progress.py:124` `re.sub(r'#[^\n]*\n', '', content)` съедает ХВОСТ любой строки с `#` (включая doc-комментарии) ВМЕСТЕ с переводом строки → следующая строка склеивается; если хвост начинается с `///`, склеенная строка отсеивается `is_comment` → имя функции ГИБНЕТ из Rust-скана. Проверено симуляцией B087: док-строка `getBrowserBg` с `"#131313"` съедает строку `pub fn get_browser_bg(` →cp-счётчик не видит имя (нормализация 537→541 вместо +5; Rust-функции 728→734 = +6 вместо +8: −1 скрыт get_browser_bg, −1 уже существовавшее имя is_js_whitespace). БАГ УЖЕ ЗАДОКУМЕНТ в шапке очереди (строка 9: «5 real port-side Rus…» — observation); B087 добавляет 6-ю скрытую порт-функцию. Строка Q2477 при этом DONE корректно — аудит (audit_functions.rs, отдельный сканер) видит имя и тест-цитату.
- Выбранный default: cp НЕ менять (прецедент B082 §5-вердикта: изменения аудит-инструментации только с одобрения пользователя; смена счётчика сломает компарабельность всех дельт GOAL §6, посчитанных старым методом); факт скрытия + математика +6/+4 записаны в FINDINGS B087.
- Что нужно для решения: одобрение починки cp (корректная чистка Rust-комментариев с защитой строковых литералов — по образцу `clean_js_text` для JS) → полный пересчёт baseline'ов и diff-ревью всех дельт.
- Альтернативы: (a) не менять (default — применён); (b) починить cp + пересчитать все baseline'ы (требует одобрения); (c) игнорировать расхождение в доках (нарушает честность учёта — отклонено).

## [2026-12-17 04:40, B088] GradientColor/Theme-структуры: минимальный scope vs полная схема (7 полей)?
- Контекст: четвёрка B088 (`getTheme` :1867/Q2480, `fixTheme` :2302/Q2495, `getPrimaryColor` :2384/Q2502, `getMostDominantColor` :1981/Q2489 → модуль `theme_structure.rs`) оперирует записями gradient-цветов; вызов (:2453-2462) конструирует запись с ПОЛНОЙ 7-польной схемой: {c, isCustom, algorithm, isPrimary, lightness, position, type}. B088 потребляет только `c` (union string|array) + `isPrimary`; следующая функция `getSingleRGBColor` (Q2471) — дополнительно `isCustom`. Типы position/type/algorithm/lightness вызывающими четвёрки НЕ запинены (position — произвольный результат JSON.parse, включая null; type — data-type-атрибут или null; algorithm — useAlgo с `?? ""`; lightness — `?? 50`).
- Выбранный default: (1) минимальный `GradientColor { c: GradientColorValue (Css(String)|Rgb([f64;3])), is_primary: bool, is_custom: bool }` — покрывает B088 + Q2471; (2) `Theme<T>` — ГЕНЕРИК по типу записи (схема вызова :2453-2462 не ограничивается); (3) шов `get_theme` — by-value `Vec<Option<T>>` (None ≡ undefined/null; дивергенция falsy-скаляров записана: проба — JS filter выбрасывает и `0`, вне домена — записи-объекты, вызов пре-фильтрует null на :2464); (4) шов `get_most_dominant_color` — резолвер `&dyn Fn() -> [f64; 3]` (getNativeAccentColor Q2499 COMPLEX не начат; ОБЕ ветки оригинала возвращают тройку: :2359 blend dark / :2361 [...rgb] light); (5) kind/texture_type — `&'static str` (все значения — литералы: "gradient", "grain" :29/:177/:628); texture — f64 (дробные :615/:623); (6) `fix_theme` — `&mut` вход/выход зеркалит `return theme` (probe: fixTheme(t) === t).
- Что нужно для решения: одобрение минимального scope (или полная 7-польная схема сразу — потребует запинить типы position/type/algorithm/lightness + обработку null/undefined каждого поля — 4+ не-запиненных типов).
- Альтернативы: (a) минимальный + generic T (default — применён); (b) полная схема сразу (больше неоднозначностей); (c) не-generic Theme (теряет схему вызова).

## [2026-12-17 04:55, B089] mediaQuery/isMica/invalidate/recalculateDots/handlePanelOpen: швы seam-дизайна?
- Контекст: пятёрка B089 (`mediaQuery` :1488/Q2448, `isMica` :1497/Q2449 → `media_queries.rs`; `invalidate` :2314/Q2497, `recalculateDots` :2396/Q2503, `handlePanelOpen` :2501/Q2510 → `picker_actions.rs`) делегирует платформу швам: (1) `window.matchMedia` — FFI-вызов; кэш-поле `#mediaQueries = new Map()` (:192); JS-кэш хранит ЖИВОЙ объект списка (`.matches` отслеживает платформу, идентичность объекта на запрос), (2) `invalidate` — имя коллидирует с `zen::sync::model::invalidate` (model.rs:412), (3) `recalculateDots` — JS `for..of` БРОСАЕТ TypeError на null/undefined (проба), `createDot` — DOM-метод (:2410+, document.createElement), (4) `handlePanelOpen` — `setTimeout` (асинхронные часы).
- Выбранный default: (1) `MediaQueryList` — минимальный seam-строкт `{matches: bool}`, Copy; кэш — caller-owned `&mut HashMap<String, MediaQueryList>`; `match_media: &dyn Fn(&str) -> MediaQueryList`; ДИВЕРГЕНЦИИ записаны: идентичность объекта (JS same-object → port equal-values) и live-снапшот (порт снапшотит `.matches` при вставке; вызывающий обновляет очисткой кэша); HashMap вместо Map (порядок вставки не наблюдаем — потребители только get/set); (2) `invalidate` — НЕ flat re-export (прецедент B079 `store_path`/`is_dark_mode`): канон-путь `zen::spaces::picker_actions::invalidate`; (3) срез `&[GradientColor]` (null/undefined схлопываются в `&[]` — Rust не бросает; вне домена), `create_dot: &dyn Fn(&GradientColor, bool)`; (4) три шва: `init_theme_picker`/`update_current_workspace`/`set_timeout: &dyn Fn(f64, &dyn Fn())`, задержка `K_PANEL_OPEN_DELAY_MS`=200 дословно, асинхронные часы не моделируются (файринг — шов вызывающего). Все швы `&dyn Fn` (конвенция модуля; тесты — RefCell/Cell interior mutability).
- Что нужно для решения: одобрение seam-дизайна (или full MediaQueryList-шов с идентичностью/liveness).
- Альтернативы: (a) минимальный Copy-шов + снапшот (default — применён); (b) Rc-идентичный live-шов (сложнее, liveness всё равно платформен); (c) flat re-export invalidate (ломает baseline +1 warning — отклонено).

## [2026-12-17 05:05, B090] overlay-math: paint fan-out шов (8 аргументов) + js_min/js_max zero-tie правила?
- Контекст: пара B090 (`baseMixAt` :1659/Q2467 easy, `solveOverlayStop` :1710/Q2469 medium → модуль `overlay_math.rs`): (1) `solveOverlayStop` вызывает DONE-порты `paint` (paint_pipeline, 6 аргументов) и `mix_in_linear` — флэт fan-out швов (for_toolbar/allow_transparency_on_sidebar/can_be_transparent/layer_intensity/underlay) даёт сигнатуре 8 аргументов → clippy::too_many_arguments (baseline 192 Δ0 сломается без allow); (2) JS `Math.min/max` — NaN-пропагация (Rust `f64::min/max` расходится: возвращает не-NaN операнд) И ±0 tie (Rust неопределён): проба запинула `max(0,-0)=+0`, `max(-0,0)=+0`, `max(-0,-0)=-0`; `min(0,-0)=-0`, `min(-0,0)=-0` — существующие приватные js_min/js_max (welcome/startup.rs:285, tabs_toolbar.rs:84/93, selector_ops.rs:14) не обрабатывают zero-tie; (3) expected-литералы solve_overlay_stop требуют реальной цепочки DONE-примитивов (paint/mix_in_linear/layer_alpha/composite_exact/to_linear/to_gamma — каждый запинен своим батчем).
- Выбранный default: (1) флэт fan-out + `#[allow(clippy::too_many_arguments)]` с обоснованием (прецедент zen/about/update_ops.rs:154); (2) приватные js_min/js_max В overlay_math.rs с NaN-пропагацией И zero-tie правилами из проба (max: +0 кроме (-0,-0); min: -0 кроме (+0,+0)); (3) Node-цепочка (b090_probe2.js) — host-переизживание цепочки, сверенное с пинами B083/B084 (layerAlpha(1)=0.8799999999999999 ≡ 0.87999999999999989 — один double; compositeExact 73.5; toGamma(1)=0.9999999999999999); (4) base_mix_at — ЧИСТО над экспортированными константами (K_OVERLAY_REFERENCE_ASPECT/K_BASE_GRADIENT_START/K_BASE_GRADIENT_END — класс-состояния нет).
- Что нужно для решения: одобрение allow-атрибута + zero-tie хелперов + методологии цепочки.
- Альтернативы: (a) применён (default); (b) seam-структа вместо 8 аргументов (ломает флэт-конвенцию paint-семьи); (c) хелперы без zero-tie (расхождение с JS на ±0 — недостижимо в домене вызова, но менее честно).

Открытых вопросов: 8 (выше). Три начальных вопроса закрыты решением пользователя 2026-12-17 (см. «Закрытые»).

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