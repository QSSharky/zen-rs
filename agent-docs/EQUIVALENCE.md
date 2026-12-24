# EQUIVALENCE — отчёт эквивалентности (слой 4)

Канон: INTEGRATION.md §1 решение 2 — оригинальный JS запускается на
headless Firefox ИСКЛЮЧИТЕЛЬНО как оракул эквивалентности (запись
трасс/фактов); код портов не копируется. Дивергенции ЗАПИСЫВАЮТСЯ,
НЕ чинятся (прецедент B415 libm-atan2 ulp; тесты пинят RUST-значения).

## Движок

`src/host/equivalence/` — поддерево (INTEGRATION-25 движок;
INTEGRATION-26/28/30 oracle-срезы; INTEGRATION-27 ревью;
INTEGRATION-29 split: mod + types + wirings + report) —
trace-driven прогон портированных ядер: трасса
(`harness/traces/*.json`, один сценарий на файл) заполняет
fact-таблицы адаптеров слоя 2/3; wiring-реестр вызывает порт с
декомпозициями швов, проверенными в call-site (урок INTEGRATION-6);
движок сравнивает порт-side observable (результат +
последовательность seam-read / removal-pairs / attribute-sets /
sets) с expected-стороной трассы. Вердикты: Match / Divergence
(деталь expected-vs-actual — записывается, прогон НЕ валится) /
Unsupported (wiring-реестр ещё не покрывает порт — authoring-gap,
не дивергенция).

Форма трассы: scenario / port (Q-id имя) / source («hand-fixture»
или «oracle») / js_origin (цитата файла оригинала) / facts (домены
чтений; MISS-домены конвергируют с конвенцией адаптеров) / call
(аргументы — VERBATIM литералы едут в трассе) / expected (result +
reads / pairs / sets). Реестр — 7 портов folders-семьи + 4 порта
spaces-семьи (INTEGRATION-30); структура: mod (dispatch + load +
rows) + types (serde-модель) + wirings/ (швы пер-порт — один файл
на семью: folders + spaces) + report (таблица).

Конвенция сериализации: json_f64-нормализация — целые f64 пишутся
в INTEGER-лексической форме (браузер пишет `1`, serde_json пишет
`1.0` — JSON-число то же самое; лексинг — конвенция сериализации,
НЕ разница значений; NaN/Infinity-ноги не representable).

## Запись oracle-трасс

`harness/record/` (INTEGRATION-26; extraction — INTEGRATION-28;
runner-контракт __mod — INTEGRATION-30) — пайплайн записи на
headless Firefox: proxy_server.py раздаёт оригиналы VERBATIM
(read-only; переприсваивание chrome://-импортов — уровень
резолвинга; цепочки импортов резолвятся по имени файла), site/
shims.js — ambient-шимы (Services/ChromeUtils/Cc/Ci/gZenWorkspaces/
gBrowser; НЕ кормят трассируемые значения), site/runner.html —
страница записи (?mod=<Name>.mjs; namespace модуля едет в
window.__mod — экспортированные классы без собственных глобалов),
probes/*.js — run-code зонды (playwright-cli). Extraction-запись
top-level функций: текст модуля VERBATIM + ОДНА строка export
(binding-reachability — код исполняется без изменений) +
blob-ре-импорт (спецификаторы absolute). Ограничение формата:
JSON не несёт NaN/Infinity — такие ноги не representable (квирк
пинен тестами порта). Инструменты: playwright-cli 0.1.27 (npm -g,
nvm-prefix) + playwright firefox build (firefox-1588,
~/.cache/ms-playwright) — установка по решению пользователя
(2026-12-21, «ставь без sudo»).

## Срез 1 (INTEGRATION-25): folders-семья, fixture-источник

Десять сценариев — e2e-свидетели INTEGRATION-23 как источник
expected-стороны (пинненые RUST-значения): depth Q1135 (4 ноги:
chain walk / absent owner / non-zen break / undefined flag),
normalize_group_items Q1169 (three arms + filter-pass order),
is_inside_collapsed_subfolder Q1192 (5 ног: early true / target
guard P14 / split-view mapping / absent group / full walk).

## Срез 2 (INTEGRATION-26): folders-семья, ORACLE-источник

Шесть сценариев — запись оригиналов на headless Firefox (продакшн-
пайплайн harness/record/ воспроизвёл значения спайка побаточно):
styleCleanup Q1202 (VERBATIM-порядок removal-пар: opacity / height /
min-height на каждый item) + canDropElement Q1144 (5 ног:
inclusive-boundary block level+1==max / allow side / falsy element /
absent-target NaN-квирк P4e — записан, НЕ починен / absent element).
Максимум subfolders = 5 едет в call (host pref read — P6c).

## Срез 3 (INTEGRATION-28): pure-функция + icon-observable

Пятнадцать сценариев — запись оригиналов (extraction-техника +
public-вызов): formatRelativeTime Q1110 (10 ног — buckets
just-now/minute/hour/day/month + границы 59s/60s/24h + singular
формы + месяцы без верхнего предела + future-timestamp → Just now;
Date.now-стаб в зонде; NaN-квирк пинен тестами порта — JSON-формат
его не несёт) + updateFolderIcon Q1158 (5 ног: auto-collapsed
close/false / auto-open open/false / collapsed+has-active
true — P5 обе условия / explicit-state VERBATIM — P4 / no-svg
early-dead-return — P1; observable — triples setAttribute в
VERBATIM-порядке). Expected-стороны — ИЗ ЗАПИСАННОГО вывода зондов
(oracle-дисциплина: записано, не выведено).

## Срез 4 (INTEGRATION-30): spaces-семья — colour-compositing

Шестнадцать сценариев — ВТОРАЯ семья по каталогу (§2 spaces);
запись оригиналов runner-маршрутом: window.__mod.nsZenThemePicker +
Object.create(prototype) (чистые методы конструктор не трогают) +
аксессоры прототипа (get layerAlpha :1523 / get underlay :1545)
затеняются data-свойствами инстанса (Object.defineProperty) —
resolved-значения едут в call (P6c; B082/B083 call-site
разрешение). Порты: luminance Q2472 (black=0 / white=1 ровно /
red=0.2126 / gray128 — Rust powf == JS Math.pow побитово) +
contrastRatio Q2474 (white-black=21 / white-white=1 / red-green /
black-black=1 — Math.max/min NaN-семантика портовая) +
blendColors Q2475 (эндпоинты 0%/100% + tie 50%: 127.5→128 + tie
25%: 32.5→33 — js_round к +∞) + compositeOverUnderlay Q2456
(default alpha B082 / 0 / 1 / explicit 0.25; tie 41.5→42).
composite_exact Q2457 ОТЛОЖЕН: оригинал — приватный #compositeExact
(:1558; единственный вызов :1636 — DOM-путь #paintAlpha;
oracle-маршрут закрыт; возможен fixture-срез).

## Срез 5 (INTEGRATION-31): spaces-семья — конверсии цвета

Двадцать один сценарий — ВТОРОЙ срез spaces-семьи (конверсии);
запись извлечение-маршрутом: fetch /zen-mod/ZenGradientGenerator.mjs
+ абсолютные спецификаторы + ОДНА export-строка + blob-import
(прецедент format_relative_time, INTEGRATION-28); 22 ноги записаны,
21 в трассах. Порты: toLinear Q2389 (0 / 1 / нижняя граница 0.04 /
0.5 / отрицательный -0.3) + toGamma Q2390 (0 / 1 — квирк
0.9999999999999999 записан ВЕРБАТИМ / линейный сегмент 0.001 / 0.5) +
srgbToLinear Q2391 (0 / 128 / 255) + linearToSrgb Q2392 (0 / 0.5 /
1 — каскад квирка 254.99999999999997) + rgbToOklab Q2393 (black /
white — f64-пыль матрицы и cbrt записана ВЕРБАТИМ / red) +
oklabToRgb Q2394 (black / чистый L 0.5 / white — каскад квирка).
НАЙДЕНА И ЗАКРЫТА ЛОЖНАЯ ДИВЕРГЕНЦИЯ: парсер serde_json 1.0.157 по
умолчанию LOSSY — лексема 0.9999999999999999 парсилась ВВЕРХ до 1.0
(и ещё пять ног off-by-1-ulp); включена фича float_roundtrip
(без зависимостей — Cargo.lock не меняется) → 68/68 побитово.
Прогноз C-libm-прокси (red-нога rgbToOklab дивергирует на ulp
cbrt) ОПРОВЕРГНУТ реальным прогоном Rust: порт совпал с JS
побитово на всех трёх каналах. round_trip_red исключён: композиция
ДВУХ портов, не порт реестра.

## Срез 6 (INTEGRATION-32): spaces-семья — нативный акцент

Девять сценариев — ТРЕТИЙ срез spaces-семьи; ПЕРВЫЙ
adapter-served wiring (ColorFacts FACT-RESOLVER, src/host/spaces.rs
подаёт записанные oracle-ответы color_to_rgba как seam-замыкания,
которые берут порты). МАРШРУТ записи — runner + РЕАЛЬНЫЙ
конструктор (НОВАЯ техника): getNativeAccentColor читает
приватное поле #nativeAccentColorCache — у Object.create-инстанса
приватные поля НЕ установлены (TypeError), поэтому ноги исполняются
на new nsZenThemePicker() (super() пуст + shim observer-plumbing +
ранний возврат gZenWorkspaces). Платформенные факты — на стороне
зонда: моки getStringPref (pref + VERBATIM-лог имён) +
InspectorUtils.colorToRGBA (ответ + seam-call-лог — E1-свидетельство:
ноль вызовов на cache-hit) + getBoolPref (acrylic-нога — до
конструкции, класс-филд читает его при инициализации); isDarkMode-
геттер (:346) затенён data-свойством (Object.defineProperty).
Порты: get_native_accent_color Q2340 x6 oracle-ног — E2 dark
(result [55,29,16] + cache_final [137,73,41] — квирк E2d: кэш берёт
PRE-dark триплет, результат — dark-blend p=40 от кэша) + E2 light
p=50 ([203,163,145]) + E3 hex ([255,136,0], resolve=0) + E5 falsy
([2,2,2], кэш [5,5,5]) + E2a allow (rgb-равно dark-ноге — opacity
срезается) + E1/W1 hit (ноль seam-вызовов + spread-копия кэша);
resolve_system_accent_color Q2498 x3 fixture-ног (B093 R1/R2/R4 —
приватный #route без oracle; R2/R3 конвергируют на границе шва,
R4-квирк неотличим от fallback). Схема трасс расширена: домен
Facts.color_to_rgba (таблица по ИМЕНИ цвета) + observable
Expected.cache_final (состояние кэша после вызова). Shim-расширение
семьи: Services.obs + prefs.addObserver/removeObserver noops +
getStringPref default.

## Срез 7 (INTEGRATION-33): spaces-семья — цветовые выводы + структура темы

Двадцать два сценария — ЧЕТВЁРТЫЙ срез spaces-семьи; ВТОРОЙ
adapter-served wiring (ColorFacts FACT-RESOLVER подаёт записанные
color_to_rgba-ответы в шов typeof-c дискриминатора). Порты:
hsb_to_rgb Q2424 x11 oracle-ног (Object.create-маршрут — прецедент
compositing: метод ЧИСТЫЙ, не читает состояние конструктора; ноги
кавергов RAW-fmod вербатим: (-90,1,1) -> [-382,0,255] — x по сырому
hue без клампа против нормализованного sector; тай -127.5 -> -127 к
+inf; no-clamp overflow (0,2,1) -> [255,-255,-255] и (0,1,2) ->
[510,0,0]; абсорбция -1e-16 в 360.0 (ulp ~ 5.7e-14); IEEE-детерминированный
fmod на 1e308) + hex_to_rgb Q2485 x6 oracle-ног (3-digit expansion
#F80 -> FF8800; case-insensitive; odd-length хвост; longest-prefix
parseInt '1g' -> 1) + color_to_rgb Q2462 x5 fixture-ног (B094
C1-C6 — приватный #route закрыт: публичный getGradient едет через
#colorStop -> DOM #paintAlpha, прецедент батч-30; C1 triple
passthrough — шов НЕ консалтится (пустая facts-таблица + triple-нога
— свидетельство); C2/C4 Css-строка hitting seam VERBATIM; C3 falsy
-> [0,0,0] fallback на границе шва; C5-квирк: isCustom НЕ ветвится
(typeof-c — единственная ветка); C6-квирк: truthy zero-channel
результат неотличим от fallback — НЕ вторая ветка). NaN-ноги
(B087 seam + hex falsy-компоненты) в записи НЕ representable —
формат трасс не несёт NaN (прецедент format_time); порты их пинят.
Схема call: color-запись B088 (c-union untagged: строка = Css,
массив = Rgb + is_custom C5-свидетельство); TraceColorEntry
deny_unknown_fields — только читаемые портом поля.

## Срез 8 (INTEGRATION-34): spaces-семья — media-запросы

Семь сценариев — ПЯТЫЙ срез spaces-семьи; ТРЕТИЙ adapter-served
wiring (MediaFacts FACT-RESOLVER, src/host/spaces.rs, подаёт
записанные matchMedia-ответы как шов-замыкания). Порты: is_mica
Q2449 x3 oracle-ног — МАРШРУТ real-constructor (прецедент батч-32:
геттер читает приватное поле #mediaQueries :192 — у Object.create-
инстанса приватные поля НЕ установлены; мок window.matchMedia на
стороне зонда: ответ + VERBATIM-лог запросов + счётчик вызовов;
E1-свидетельство машинно проверено: cold-нога = 1 вызов, hit-нога
= 0 — счётчик НЕ растёт на втором вызове геттера на тёплом
инстансе) + media_query Q2448 x4 fixture-ног (B089 — приватный
#mediaQuery :1488 НЕ probe-reachable: cold-miss INSERT, HIT без
новых вызовов, empty-string запрос СОЗДАЁТ список (guard тестирует
LIST, не query), re-hit после другого запроса). НОВЫЕ observable
схемы: Facts.media_matches (домен MediaFacts: запрос -> matches-
снимок; unrecorded -> false MISS-домен — hit-ноги используют его
как свидетельство: unrecorded-запрос + recorded-true результат =
шов НЕ сработал) + Expected.seam_calls (машинно-проверяемый счётчик
вызовов шва — E1-тип; в accent-срезе счётчики писались только
probe-side) + Expected.cache_map_final (состояние media-кэша —
query -> matches; домен triple-кэша остаётся cache_final — два
домена кэшей НЕ смешиваются). Shim-расширений НЕ потребовалось.

## Срез 9 (INTEGRATION-35): spaces-семья — picker-state

Двенадцать сценариев — ШЕСТОЙ срез spaces-семьи; состояние
caller-owned полей picker_actions: invalidate Q2497 +
editing_workspace_id Q2504 + workspace_being_edited Q2505 +
invalidate_gradient_cache Q2513. Порты: 5 oracle-ног (invalidate —
МАРШРУТ observer-лога: shim батч-35 ЗАПИСЫВАЕТ arrow-const
замыкание #initNativeAccentColorInvalidation в __zenObsLog, нога
достаёт его и исполняет; refetch-свидетель: счётчик getStringPref
[1,2,3] — инвалидация обнуляет кэш между вызовами
getNativeAccentColor; editing_workspace_id — дефолт поля :2402
(null); workspace_being_edited x2 — ??-цепь на null-дефолте:
fallback срабатывает ровно один раз (счётчик [null]/1);
invalidate_gradient_cache — notify-лог VERBATIM + пустой кэш) +
7 fixture-ног (пины B089/B092: идемпотентность invalidate,
uuid/empty-проекция, HIT-ленивость ??-цепи (seam_calls 1 —
active-шов ноль разов), miss-fallback, existing-key REMOVE,
absent-key no-op). НОВЫЕ observable схемы: FieldFinal-обёртка
expected.field_final (значение ЯВНО: отсутствие поля = не
observable, ПРЕЗЕНТНОЕ null-значение = поле обнулилось —
свидетель invalidate) + Facts.workspaces / active_workspace (домен
WorkspaceFacts: таблица lookup + активный workspace; unrecorded id —
MISS-домен, fallback-нога срабатывает ровно один раз —
seam-свидетель). Shim-расширения батч-35: запись
observer-колбэков в __zenObsLog + notifyObservers +
PrivateBrowsingUtils.isWindowPrivate (false-домен — нога
invalidate доходит до isDarkMode через getNativeAccentColor
:2357). ?. element guard (нога F) + порядок двойного вызова (нога
G) — caller-side / probe-side свидетели (порт-шов срабатывает
безусловно — записанный DIVERGENCE RISK).

## Срез 10 (INTEGRATION-36): spaces-семья — handler-хендлеры

Девять сценариев — СЕДЬМОЙ срез spaces-семьи; handler-подмножество
picker_actions: recalculate_dots Q2503 + handle_panel_open
Q2510 + handle_panel_close Q2509 + open_theme_picker_for_workspace
Q2506. Все четыре метода публичные — МАРШРУТ записи
real-constructor с instance-моками (createDot / initThemePicker /
uninitThemePicker / updateCurrentWorkspace / onWorkspaceChange /
panel затеняются instance-assignment; window.PanelMultiView —
bare identifier, ES-импорта нет; fake-timer: shadow
window.setTimeout + ручной fire — паттерн port-тестов). Все 9 ног
oracle. Свидетели: P5-квирк — id «» есть JS-falsy, close-блок
пропускается, поле ВЫЖИВАЕТ (геттер читает его обратно); P10 —
пробельный id truthy; P7 — пустой uuid НЕ фильтруется; P2 —
идентичность workspace в change-шве; порядок close P6/P7
(update(false) then uninit then setAttribute then workspaceChanged);
порядок open P5 (state then change then removeAttribute then
openPopup); литерал 200 VERBATIM (K_PANEL_OPEN_DELAY_MS —
observable PanelTimer: НОВОЕ поле Expected.delays). Observable
ActionRecorder-последовательность — полный рендерер десяти
вариантов (render_actions) + field_final (свидетель P5) + delays.
Shim-расширений НЕ потребовалось (кит батч-35 достаточен).

## Срез 11 (INTEGRATION-37): spaces-семья — theme-values (хвост)

Пятнадцать сценариев — ВОСЬМОЙ срез spaces-семьи; хвост
theme_values: is_dark_mode Q2402 x5 + color_harmonies Q2403 +
themed_colors Q2444 + get_toolbar_modified_base_raw Q2446 x4 +
get_toolbar_modified_base Q2447 x2 + underlay Q2455 x2. Все шесть
портов ЧИСТЫЕ (каждый operand — seam-параметр вызова; приватные
члены оригинала — isPrivateWindow / windowSchemeType / #mediaQuery
/ #allowTransparencyOnSidebar — вынесены порт-сигнатурой в
параметры) → FIXTURE-маршрут (прецедент color_to_rgb / media_query
для приватных зависимостей). Ожидаемые значения ВЕРИФИЦИРОВАНЫ по
оригиналу (read-only oracle-роль): isDarkMode :346-358 (private-
guard даёт true; switch case 0 → true, case 1 → false, пустой
default пробрасывается к media-query), colorHarmonies :360-369
(статическая таблица из шести записей), themedColors :1463-1465
(копия [...colors]), getToolbarModifiedBaseRaw :1478-1481
(opacity 0.6 / 1; тёмные и светлые базы), getToolbarModifiedBase
:1483-1486 (шаблон rgba, rendering JS Number→String), underlay
:1545-1547 (замороженные константы). Свидетели: strict-equality
JS-switch (case 0 / case 1 / default-проброс), rendering JS
Number→String (1 → "1" без дробного хвоста, 0.6 → "0.6"),
integer-lexical формы каналов (json_f64: 23 → 23). Shim-
расширений не потребовалось. get_color_harmony_type Q2432
(quirk-rich внутренняя функция calculateCompliments) — отложена
в батч-38.

## Срез 12 (INTEGRATION-38): spaces-семья — harmony-picker (финал)

Двенадцать сценариев — девятый срез spaces-семьи; последний в
модуле theme_values: get_color_harmony_type Q2432. Внутренняя
функция getColorHarmonyType (:1019-1063) вложена в
calculateCompliments (:1011) — JS-замыкание с захватом
useHarmony/action и this.colorHarmonies; порт-сигнатура выносит
все зависимости параметрами: num_dots несёт арифметику
вызывающей стороны (dots.length ± 1; i64 защищает -1 ногу от
usize-андерфлоу), dots_len — минимальный носитель чтений (порт
читает лишь dots.length !== 0 на :1026).

МАРШРУТ: FIXTURE. Внутреннее замыкание браузерным зондом
недостижимо (его вызывал бы только body calculateCompliments —
Q2431 s126 dom=yes, отдельная сессия); прецедент color_to_rgb /
media_query для непрямых зависимостей. Ожидаемые значения
сверены по телу :1019-1063 и таблице :360-369 оригинала
(read-only) либо по зеркалу порта (theme_values.rs :143-253);
квирки — конденсат порт-фазовых проб b393_probe.js (14/14 ног).

СВИДЕТЕЛИ ног: (1) неизвестное действие проваливается через обе
ветки — gate-1 находит selected, внутренние if не срабатывают,
gate-2 повторяет провал, итог null (:1062); (2) неизвестное имя
гармонии («rainbow») — selected undefined, gate-1 проскакивает,
gate-2 add возвращает splitComplementary; (3) -1 нога: floating
selected (ноль углов) даёт цель -1, совпадений нет, итог null;
(4) свежий floating-литерал при dots_len=0 (:1033) — данные
равны табличной записи; (5) dead-leg: find-first-match при
numDots=1 возвращает complementary, переприсваивание analogous
(:1051-1052) статической таблицей НЕДОСТИЖИМО; (6) crash-нога:
numDots=7 — find undefined, JS-доступ harmony.type БРОСАЕТ
TypeError, порт складывает в None (прецедент A1 B386); (7)
идентичные ветви add/update (:1056-1060) — два одинаковых тела,
сохранены как в оригинале. Комментарий :1049-1050 («2 dots
left») РАСХОДИТСЯ с кодом (numDots === 1) — записано, НЕ
исправлено.

Все 12 трасс hand-fixture (gate-1 x7 + gate-2 x4 + итоговый
null x1); бин 142->154 (+2 inline-теста: gate-1 remove +
dead-leg). Shim-расширений не потребовалось.

## Срез 13 (INTEGRATION-39): library/sections-семья — dispatch-хендлеры

Пятнадцать сценариев — ПЕРВЫЙ срез вне spaces-семьи;
dispatch-группа library/sections каталога §2 (5 файлов): десять
портов — boosts Q1513, space-routing Q1685, media Q1633, квинтет
downloads Q1540/Q1534/Q1535/Q1538/Q1542 и пара history
Q1602/Q1605. Форма observable: переход состояния плюс счётчик
действий SectionRecorder (поле seam_calls — форма акцент-среза);
dispatch-only ноги отвечают null (JS-выражение вычисляется в
undefined — прецедент B177 D2).

МАРШРУТ: FIXTURE — хендлеры опираются на внутренности Lit-
элементов (requestUpdate и приватные #-члены), браузерный зонд
до них не достаёт; секционные префиксы в port-ключах
разводят коллизии on_search_changed/on_filters_changed
(по четыре хендлера — разные бинарники). Ожидаемые значения
сверены по оригиналам (read-only oracle-роль):
ZenLibraryBoostsSection.mjs :61-63,
ZenLibrarySpaceRoutingSection.mjs :76-78,
ZenLibraryMediaSection.mjs :128-130, ZenLibraryDownloadsSection.mjs
:126-134/:150-154/:166-168/:181-185, ZenLibraryHistorySection.mjs
:328-330/:359-363; PAGE_SIZE = 100 (ZenLibrarySearchSection.mjs:10).

СВИДЕТЕЛИ: probe P2 — тотальный reset лимита (от 50 и от
инкрементированного 200 — НЕ scrolled-to-end инкремент); L1
body-twin (Q1535 зеркалит Q1534 — два хука, одно тело); P1
комбинации both-flips (in_batch true→false и false→false);
guard-подавление (in_batch true → НОЛЬ действий); P4
идемпотентность history-сброса плюс FETCH-шов (recorder
считает действия). Адаптерный слой 2 подаёт швы
(SectionRecorder — FACT-RESOLVER-паттерн, прецедент акцент-
среза). Пятнадцать трасс — все hand-fixture; бин 154->169
(+2 inline-теста: guard-подавление + history reset-fetch).

## Срез 14 (INTEGRATION-40): history DATA-срез — контейнеры/геттеры/литералы

Двадцать пять сценариев — ВТОРОЙ срез library/sections-семьи;
DATA-группа ZenLibraryHistorySection.mjs: кластер B244 (Q1611
countVisits + Q1617 withoutClosedId + Q1618 withoutUrl + Q1619
formatDay), группировка B380 (Q1607 tabsByDay), геттер-трио
(Q1600 activeDaysOld + Q1601 activeSort + Q1596 showingClosed),
l10n-литералы (Q1598 filterTitleL10nId + Q1597
searchPlaceholderL10nId), строковые хелперы (Q1620 formatUrl +
Q1584 visitKey) и свидетель прокрутки (Q1604 onListScrolledToEnd).
Форма observable: результат в одиночку (ZERO-SEAM порты — форма
folders-семьи); швовые порты подают записанные факты через
closure-швы (FACT-RESOLVER-паттерн — незаписанный ключ → false/0,
домен MISS адаптера); нога tabsByDay ДОПОЛНИТЕЛЬНО считает
срабатывания шва на каждый таб (probe P7 — seam_calls).

МАРШРУТ: FIXTURE — хелперы опираются на приватные #-члены,
браузерный зонд до них не достаёт; префикс history_ в port-ключах
разводит одноимённые l10n-порты соседних секций (probe L3).
Ожидаемые значения сверены по оригиналу (read-only oracle-роль):
countVisits :500-510, withoutClosedId :601-611, withoutUrl
:612-625, геттеры :320-326, l10n :280-286, formatUrl :637-639,
visitKey :51, onListScrolledToEnd :351-357, formatDay :626-636,
tabsByDay :412-424.

СВИДЕТЕЛИ: домен MISS (пустая таблица filter_answers → «date»
fallback; unrecorded id → false); VERBATIM-пара («source»,
«closed») в ключах таблицы; обе regex-ноги formatUrl (scheme +
trailing + no-match); граница leg'ов formatDay (days_ago 2
relative / 10 absolute — probe F3/F4) + capitalize-хвост
(letter-first «december» → «December»); INSERTION-order
группировки tabsByDay (первое вхождение, НЕ сортировка — probe
P5/P6) + append существующего ключа + помесячный счёт шва;
guard-пара onListScrolledToEnd (exhausted / no-query — лимит
НЕ тронут) + PASS-нога (100 → 200 + fetch). Двадцать пять трасс
— все hand-fixture; бин 169->194 (+2 inline-теста — capitalize
sharp-s (U+00DF) → SS (probe F9) и undefined-аргумент
withoutClosedId (домен строгого равенства)).

## Срез 15 (INTEGRATION-41): cross-section срез — l10n-литералы + чистые хелперы

Двадцать четыре сценария — ТРЕТИЙ срез library/sections-семьи;
CROSS-группа четырёх секций: l10n-литеральная SIX-четвёрка (Q1512
boosts searchPlaceholderL10nId + Q1684 space-routing
searchPlaceholderL10nId + Q1630/Q1631 media searchPlaceholder/
filterTitle + Q1531/Q1532 downloads searchPlaceholder/filterTitle),
шаблонный ключ (Q1508 boostKey), guard-хендлер (Q1516 onRowClick),
поиск-пара space-routing (Q1690 space + Q1691 spaceName) и
downloads-предикаты (Q1546 hasFile + Q1556 isMissing + Q1557
isPending + Q1537 onDownloadBatchStarting). Форма observable:
результат в одиночку (ZERO-SEAM — форма folders-семьи); нога
onRowClick ДОПОЛНИТЕЛЬНО едет на READS observable (edit-нога
пишет row-handle, toggle-нога молчит — probe R7); нога
onDownloadBatchStarting несёт seam_calls 0 (probe AS — свидетель
ОТСУТСТВИЯ dispatch, контрастная сестра Q1538).

МАРШРУТ: FIXTURE — геттеры/хендлеры опираются на внутренности
Lit-элемента (приватные #-члены requestUpdate), браузерный зонд
до них не достаёт; section-префиксы в port-ключах разводят
четыре одноимённых search_placeholder_l10n_id + два
filter_title_l10n_id (попарно РАЗЛИЧные бинарники — probe L2/L3,
урок B168). Ожидаемые значения сверены по оригиналу (read-only
oracle-роль): boosts :16 boostKey + :57-59 l10n + :100-106
onRowClick; space-routing :72-74 l10n + :105-107 space +
:114-116 spaceName; media :104-106 + :108-110; downloads
:104-106 + :108-110 + :213-215 + :308-310 + :312-314 + :146-148.

СВИДЕТЕЛИ: попарная РАЗЛИЧимость литералов (четыре placeholder +
два filter-title — odd «places-search-downloads» вне
library-префикса); template-literal нога boostKey (domain/id —
какое бы id ни хранилось, строковая форма едет); строгий uuid
match space (find ?? null) + nullish-цепочка spaceName (absent
space ИЛИ null name — обе ноги -> пустая строка); трёх-конъюнкт
цепочка hasFile (порядок операндов сохранён); disjunct-формы
isMissing/isPending (первый disjunct short-circuit'ит второй —
операнд-изоляция); TOTAL-флип in_batch (false->true И true->true —
идемпотентен) с нулевым счётчиком recorder-действий. Двадцать
четыре трассы — все hand-fixture; бин 194->218 (+2 inline-теста —
reads-observable row-click и operand-изоляция isPending).

## Срез 16 (INTEGRATION-42): route-форма space_routing — leg-последовательности

Девятнадцать сценариев — ЧЕТВЁРТЫЙ срез library/sections-семьи;
route-form группа ZenLibrarySpaceRoutingSection.mjs (:133-:386):
открыватели формы (Q1696 startNewRoute + Q1697 editRoute),
сниматель таймера (Q1698 cancelDraftTimer), пара escape/close
(Q1700 onEscape + Q1701 closeForm), удалитель маршрута (Q1704
removeRoute), установщик default-external (Q1705
setDefaultExternal), валидатор черновика (Q1702 draftIsValid) и
сохранитель (Q1703 saveDraft). Форма observable: LEG-
последовательность — сработавшие швы С их записанными значениями,
по порядку (поле `legs` модели Expected — ЕДИНАЯ форма среза;
строковое соглашение «leg_name:value» живёт в доках wires);
void-порты отвечают JSON null (прецедент B177 D2), bool-порты
несут JS-возврат.

МАРШРУТ: FIXTURE — хендлеры формы опираются на внутренности
Lit-элемента (приватные #-члены), браузерный зонд до них не
достаёт. Ожидаемые значения сверены по оригиналу (read-only
oracle-роль): :229-237 + :245-249 + :251-256 + :265-271 +
:273-281 + :319-326 + :331-335 + :287-301 + :303-314.

СВИДЕТЕЛИ: DATA-контракт черновика Q1696 (порт-owned литералы —
JSON-проекция едет в leg-строке); opaque-handle spread Q1697;
truthiness-guard таймера Q1698 (null -> 0 legs, handle -> clear +
nullify); guard-пара onEscape (закрытая форма -> false + 0 legs,
открытая -> close + true); VERBATIM-задержка PANEL_FADE_MS 300 в
leg-строке closeForm; STRICT === guard removeRoute (undefined
НИКОГДА не равен строковому id — probe R3; match -> 4 legs,
guard -> 3); трёхногий no-guard набор setDefaultExternal (route_type
VERBATIM); трёхступенчатая цепочка draftIsValid (absent draft ->
false без чтений V1; empty/whitespace -> false V2/V3; non-regex ->
true short-circuit V4; regex leg: TRIMMED-паттерн в конструкции V7
+ ровно одно срабатывание V5 + Err-домен); saveDraft (guard -> 0
legs S1; present id пропускает create S2; null id срабатывает
create РОВНО ОДИН РАЗ S3; trimmed reference ЗАМЕЩЯЕТ raw S4;
порядок update -> save -> close -> load S6).

Девятнадцать трасс — все hand-fixture; бин 218->237 (+2
inline-теста — STRICT-match leg removeRoute и TRIMMED-паттерн
draftIsValid).

## Срез 17 (INTEGRATION-43): media-группа — классификатор/шаблоны/pref-пара

Двадцать сценариев — ПЯТЫЙ срез library/sections-семьи;
media-группа ZenLibraryMediaSection.mjs вне l10n-пары:
классификатор сетки (Q1627 kindFor), шаблон секции (Q1629
render), геттер filter-групп (Q1632 filterGroups), pref-пара
включённости (Q1635 get #enabled + Q1636 #enable), геттер
показанных элементов (Q1651 #shown) и шаблон элементов
(Q1652 renderItems). Форма observable: проекция результата +
последовательность `legs` там, где срабатывает шов (поле
route-form, ПОВТОРНО ИСПОЛЬЗУЕМОЕ); PURE-shape порты несут
результат в одиночку.

МАРШРУТ: FIXTURE — геттеры/хендлеры опираются на приватные
#-члены внутренностей Lit-элемента; браузерный зонд до них не
достаёт; ожидаемые значения сверены по оригиналу (read-only
oracle-роль): :44-53 + :94-102 + :112-126 + :147-149 + :151-153 +
:424-434 + :436-455.

СВИДЕТЕЛИ: kindFor — video-нога VERBATIM (probe KF1), image-нога
с split по canDrawThumbnail (drawable -> «image» / NOT_DRAWN ->
«file» — KF2/KF3), QUIRK «audio» DROPPED -> null (KF4/KF5
lazy-eval), no-extension имя НЕ достаёт до mime-шва (leg-строка
ПУСТА — guard !extension); render — два STATIC attr'а в
TEMPLATE-порядке + `.library` binding как записанная identity
(R4/R5 — binding НИКОГДА не attr); filterGroups — guard-цепочка
один-папочный скан -> NO groups (FG2/FG3), один folder-group с
VERBATIM-литералами + filename-шов по одному вызову на путь
(FG5), exclusive undefined -> null (FG6); pref-пара — общий
key-литерал «zen.library.media.enabled» + default false / value
true в leg-строках (E1-E5), host-ответ VERBATIM (E2); shown —
folder-нога (compound-ключи «group:option»), INERT-ноги обоих
фильтров (SH4 non-scanned folder -> folders EMPTY -> пропуск
всего; SH5 whitespace-query -> "" -> пропуск имён),
case-insensitive SUBSTRING (SH3); renderItems — FOUR-branch
порядок (opt-in ПЕРВЫЙ — IT1/IT6 marker-node шва, loading/empty
div'ы с attrs в template-порядке IT2/IT3/IT5, grid div class
ONLY — IT4).

Двадцать трасс — все hand-fixture; бин 237->257 (+2
inline-теста — NOT_DRAWN-leg классификатора и inert-folder quirk).

## Срез 18 (INTEGRATION-44): render-дескрипторы — история + downloads

Двадцать два сценария — ШЕСТОЙ срез library/sections-семьи;
decision-6 семейство шаблонов через ДВЕ секции: цепочка history
(Q1623 renderVisits — пара (ключ, рендер) на визит; Q1624
renderGroupHeader — диспетч по типу ключа Day/Site; Q1625
renderEmpty — PURE l10n-пара; Q1626 renderItems — guard-цепочка
Flat/Grouped + repeat) и quartet downloads (Q1577 renderSubtitle
— нога opens/status/url; Q1578 renderProgressRing — DASH
арифметика; Q1579 renderCancelButton + Q1580 renderShowButton —
ButtonRender node + записанная click-привязка). Форма
observable: проекции дескрипторных деревьев (render_node_json
ПОВТОРНО ИСПОЛЬЗОВАН из среза-17; button_render_json +
render_items_content_json — НОВЫЕ) + `legs`-последовательность
дерева вызовов там, где срабатывают швы.

FILE-маркер history.rs для renderVisits гласит Q1594, канон
очереди — Q1623 (расхождение записано; класс «file-маркер !=
queue-id» уже знаком по showingClosed/formatUrl/visitKey).

МАРШРУТ: FIXTURE — приватные #методы Lit-элемента закрыты для
зонда; ожидаемые значения выверены по телам оригиналов
(read-only oracle-роль): :732-734 + :736-743 + :745-756 +
:758-782 + :634-654 + :662-676 + :679-696 + :698-711 + :46-49.

СВИДЕТЕЛИ: renderGroupHeader — typeof-number диспетч ПЕРВЫЙ
(Day(0) -> formatDay нога, НЕ falsy — GH4/GH7), truthy-строка
VERBATIM (GH2), falsy "" -> l10n «other» (B236 — GH3);
renderEmpty — attrs в TEMPLATE-порядке (EM4) + void div (EM5);
renderItems — null-guard (IT1/IT2), flat-нога (IT3/IT4), .size
QUIRK считает ENTRIES — одна пустая группа НЕ пуста (IT8),
insertion-order repeat (IT6/IT7/IT11), children = [header,
...visits] (IT9/IT10); renderSubtitle — порядок ног opens ->
status (FALSE-only) -> format (RS1-RS6); renderProgressRing —
dash 25 default (RP1/RP2), rounding (RP5), Display-формат
«66» не «66.0» (RP6-RP8), negative-half дивергенция Math.round
vs .round() ЗАПИСАНА не починена (inline-пин RUST-значения);
кнопки — click-привязка как ДАННЫЕ не шов (RC1-RC4/RB1-RB6) +
платформенный conditional иконки (:46-49).

Двадцать две трассы — все hand-fixture; бин 257->279 (+2
inline — negative-half dash RUST-пин и pre-epoch double-dash
ключа визита).

## Срез 19 (INTEGRATION-45): library-utils-семья — цепочка/троица/пара

Тридцать два сценария — ПЕРВЫЙ срез НОВОЙ семьи wirings-каталога
(library.rs; zen_library_utils.rs, 13 портов): раннее троица
(Q1443 isLibraryCopy — двойной nullish-guard, шов FN-POINTER
(thread-scoped ячейки несут ответ + лог); Q1450 downloadString —
PURE pass-through с opaque-handle; Q1452 isBlocked — VALUE-нога,
НЕ presence) + B327 файловая цепочка (Q1444 extensionOf —
STRICT dot > 0 + оба разделителя; Q1445 contentTypeOf — guard
до шва + caller-owned cache; Q1446 mediaKindOf — startsWith-
порядок ПЕРВЫЙ над EXTRA_KINDS; Q1447 fileGroupOf — kind
побеждает группу + «image» ПЛЮРАЛИЗУЕТСЯ; Q1448
canDrawThumbnail — EXACT-множество NOT_DRAWN) + B350 статус-
троица (Q1451 joinDownloadStatus — filter-TRUE-truthiness +
fold без seed (None-нога) + left-to-right; Q1453 canRetry —
presence-нога + blocked-короткое замыкание; Q1458 speedText —
guard до швов + NaN seam-limit) + B357 текстовая пара (Q1449
blockedText — порядок switch + host-константы; Q1459
transferText — два VERBATIM-шаблона + строгое равенство юнитов
+ SEP через MIDDLE DOT).

FILE-маркеры ранней троицы гласят Q1097/Q1104/Q1106 — канон
очереди Q1443/Q1450/Q1452 (класс расхождений записан; очередь
канон, файлы lib-crate не трогаются).

МАРШРУТ: FIXTURE — модульные экспорты в принципе
probe-достижимы, но срез на hand-fixture-маршруте (oracle-роль
read-only; ожидаемые значения выверены по телам оригиналов
ZenLibraryUtils.sys.mjs и зеркалам портов).

СВИДЕТЕЛИ: ext:dotfile/ext:trailing-dot/ext:dir-with-dot
(b327 58/58); ct:no-ext-calls/ct:throw-cached;
mk:image-before-video/fg:kind-beats-group/fg:image-plural;
dt:not-drawn (EXACT-множество — inline-пин
«image/svg+xml_extra» drawable); B5/B6/B10/B12 (порядок switch + константы
host-injected); J1-J7 (fold + whitespace-survives + None-нога);
R2/R5/R7 (presence + blocked); S1b-S6 (guard + NaN); T1-T14
(шаблоны + порядок ног: convert -> speed -> convert ->
time_left).

Тридцать две трассы — все hand-fixture; бин 279->311 (+2
inline — exact-set-пин и backslash-путь).

## Срез 20 (INTEGRATION-46): downloads-хвост — PURE-половина (восьмёрка)

Семнадцать портов downloads-хвоста разрезаны надвое: настоящий
срез несёт PURE-половину — восемь единиц без action-хвоста.
Канон очереди: Q1529 tabMenu (СТАТИЧЕСКИЙ дескриптор — одна
запись, VERBATIM-литерал l10n «library-downloads-clear-all»,
opaque-хендл команды проецируется ПУСТЫМ объектом — rides
presence); Q1536 onListScrolledToEnd (лимитер — visible <
limit держит лимит с ранним выходом, visible >= limit растёт
на размер страницы + growth-bool; usize-насыщение пинит край —
граница моделирования JS-double против usize-носителя
записана); Q1547 file (конструкторный шов получает путь
VERBATIM — probe D3: без нормализации, пустой путь
включительно; ровно ОДНА конструкция на вызов); Q1550
fileType (цепочка ДВУХ fn-pointer швов — ответ #fileName из
thread-scoped ячейки, нога fileGroupOf witnessed
VERBATIM-именем в leg; null-ответ несёт фолд `?? undefined`
как JSON null); Q1551 activeTypes (фильтр над ИНЪЕКЦИОННЫМ
FILE_GROUPS — оригинал читает модульный импорт; первый
аргумент «type» VERBATIM внутри порта; leg witnessed пару на
каждую группу по порядку); Q1552 whenCutoff (JS-truthiness на
числе дней — probe P4: null/0/-0/NaN FALSY дают ноль, ЛЮБОЕ
иное значение TRUTHY ведёт к арифметике cutoff; часы — ВХОД
(прецедент B110 format_relative_time); f64-результат несёт
json_f64-нормализацию); Q1558 joinStatus (variadic-части
уходят делегату VERBATIM — probe P1: ровно ОДИН вызов
делегата на invocation; throw-нога всех-пустых частей —
записанный SEAM LIMIT, fn-pointer-сигнатура не несёт throw);
Q1562 opensWhenDone (конъюнкция отрицанного stopped и
двойного-отрицания launchWhenSucceeded — probe P2 truth
table; widget-двойник Q1417 — отдельная позиция).

Расхождения записаны: Q1536 — атрибуционный oddity (очередь
указывает базовый хук search.rs:73, прецедент b40 Q1604
провязывает секционный порт downloads.rs:27); FILE-маркеры
Q1466/Q1487/Q1488 против канона очереди Q1529/Q1550/Q1551 —
класс записанных расхождений (очередь канон, файлы lib-crate
не трогаются).

Наблюдаемое: проекция результата плюс legs-последовательность
там, где срабатывают швы (та же конвенция, что в срезах 18 и
19); PURE-shape-порты (tabMenu, лимитер, opensWhenDone,
whenCutoff) несут результат один. Маршрут: hand-fixture —
ожидаемая сторона сверена с телами ZenLibraryDownloadsSection.mjs
(:91-93 + :136-142 + :217-218 + :246-248 + :250-252 +
:254-257 + :316-318 + :409-411) и зеркалами портов.
Свидетели проб: D3 (file), P4 (whenCutoff), P1/P2
(joinStatus/opensWhenDone), архивы B036/B037/B038. Вторая
половина хвоста — девять портов (Q1561/Q1563/Q1565/Q1566/
Q1567/Q1568/Q1569/Q1571/Q1572) — следующий батч.

Девятнадцать трасс — все hand-fixture; бин 311->330.

## Срез 21 (INTEGRATION-47): downloads-хвост — ACTION-половина (девятка)

Компаньон среза A — action-половина 17-портового хвоста (9
единиц): Q1561 showInFolder (guard hasFile — ложный ответ даёт
ранний выход; нога file прежде ноги show); Q1563
toggleOpenWhenDone (отрицание прочитанного значения; панельная
запись получает записанный только что bool — readback;
requestUpdate последним); Q1565 cancelDownload (двух-catch
цепочка: пустой catch после cancel, консольный catch после
removePartialData, finally-рефреш последним — модель
цепочки B239); Q1566 openDownload (guard + open-шов получает
литерал «tab» VERBATIM); Q1567 copyFile (шестичленная цепочка:
VERBATIM contract-id «@mozilla.org/widget/transferable;1»,
init с host-resolved load context, addDataFlavor с порт-
константой FILE_MIME, нога file прежде setTransferData,
clipboard-set — null-слот и ambient-константа host-side);
Q1568 hideDownload (discard Result через `let _ =` — ok- и
err-варианты несут одно и то же observable); Q1569 deleteDownloadFile
(флаг — простое чтение; консольный catch несёт pending-
хендл); Q1571 isActionEnabled (восьмикейсовый гейт:
pause/resume/copy-link/default на состоянии одних — НОЛЬ
ног; fall-through-группа open/copy/show и unblock через швы;
delete — ||-цепочка с коротким замыканием); Q1572 doAction
(девять эксклюзивных кейсов + NO-default fall-through —
неизвестное действие даёт НОЛЬ ног).

Формы carrier разведены: семь портов с generic-шивами несут
ЛОКАЛЬНЫЙ RefCell-лог (прецедент b46); два порта со struct-
carrier (Q1567/Q1572) несут THREAD-SCOPED ячейки — поля
`Box<dyn FnOnce>` несут 'static-ограничение и запрещают
заимствование (прецедент b45, расширенный на boxed-форму).

Расхождение записано: Q1568 — FILE-маркер гласит Q1505, канон
очереди Q1568 (js-строка :469 совпадает). Остальные восемь
портов — маркеры совпадают с очередью.

Наблюдаемое: legs-последовательность (unit-порты — результат
несёт null, JS void-выражение, прецедент B177 D2) либо
результат плюс legs (гейт Q1571). Маршрут: hand-fixture —
ожидаемая сторона сверена с телами
ZenLibraryDownloadsSection.mjs (:395-400 + :419-423 + :437-443
+ :445-449 + :452-467 + :469-471 + :473-478 + :501-524 +
:526-554) и зеркалами портов. Свидетели: архивы модулей
B036/B037/B038.

Тридцать две трассы — все hand-fixture; бин 330->362.

## Срез 22 (INTEGRATION-48): media_preview-семья — пять портов library-файла

Второй слайс library-семьи (файл library.rs несут два слайса):
пять портов media_preview.rs — свёртка open-state (Q1411
is_open: отсутствующий root даёт FALSE; модульный doc-маркер
Q1083 против канона очереди Q1411 — класс расхождения b45
повторно); индексация item (Q1412 item: промах коалесцируется
в null через `?? null`; отрицательный индекс падает в
try_from-фейл — тот же домен null; маркер Q1084); формовка
keyframe (Q1426 fade_out: opening — passthrough; closing —
три кадра: LAST на offset 0, FIRST на CHROME_OUT 0.25 и FIRST
на offset 1, порядок spread переопределяет offset-член;
пустой arriving падает в default-карты — undefined-spread
коалесцирует в пустой объект; маркер Q1399); шажок степпера
(Q1429 step: reject пропускает ОБЕ ноги — граница
next == items_len есть REJECT (исключающая верхняя граница);
accept — ноги thumb_for затем show в исходном порядке,
записанное состояние отвечает Some(next); маркер B364
совпадает); форматтер относительной даты (Q1433
relative_date: js_round — зеркало Math.round с округлением
вверх — 6.5 суток дают 7 и порог |days| >= 7 тянет в WEEK
путь; недельный аргумент — второй round над days/7; часы —
INPUT; MS_PER_DAY — из sections-импорта VERBATIM; маркер
B379 совпадает).

Расхождения записаны: маркеры Q1083/Q1084/Q1399 против
канона очереди Q1411/Q1412/Q1426 — модульный doc-заголовок
несёт старые позиции очереди. Остальные два порта (B364/B379)
— маркеры совпадают.

Наблюдаемое: результат плюс legs на швах — конвенция utils-
слайса ПОВТОРНО; PURE-shape (is_open/item/fade_out) несут
результат один. Маршрут:
hand-fixture — за Lit-элементом стоят приватные #members,
браузерная проба недостижима; ожидаемая сторона сверена с
телами ZenLibraryMediaPreview.mjs (:58-60 + :62-64 +
:276-283 + :357-365 + :449-455) и зеркалами портов.
Свидетели: пробы S3/S4/S10 (step-reject), заметки B021
(#-line blanking quirk), архивы.

Двадцать трасс — все hand-fixture; бин 362->382.

## Срез 23 (INTEGRATION-49): widget-семья, слайс A — двенадцать портов widget.rs

Первый слайс widget-семьи (НОВЫЙ wirings-файл widget.rs —
конвенция ONE-wirings-file-per-family): двенадцать портов
ZenLibraryWidget.sys.mjs — пара аксессоров (Q1464 window +
Q1465 footButtons; маркеры файла Q1115/Q1116 против канона
очереди Q1464/Q1465 — класс записанных расхождений b45
ПОВТОРНО), частный ридер приватного окна (Q1461 isPrivate:
lazy-модуль и разрешение окна — хост-сторона, шов отвечает
разрешённый bool), геттер обёртки списка загрузок (Q1466:
VERBATIM-идентификатор элемента
«TabsToolbar-customization-target» едет в леге), разбор
XUL-фрагмента (Q1467), свёртка open-state (Q1478
opensWhenDone: маркер файла Q1417 против канона очереди
Q1478 — Q1417 есть строка media-preview «open»; коллизия
маркера записана), джойнер статусов (Q1499 joinStatus:
маркер файла Q1437 против канона очереди Q1499 — Q1437 есть
строка media-preview «reveal»; шов — FN POINTER (форма
carrier запрещает захват — thread-scoped ячейки, прецедент
b45 ПОВТОРНО)), форматтер иконок (Q1500 iconUrl: VERBATIM-
литералы «moz-icon://.unknown?size=32» и «&state=normal»),
пикер имени файла (Q1496 fileName: пустой путь пропускает
шов — falsy-ветка), пикер бейджа (Q1485 badgeDownload:
свёртка findLast-then-at(-1) — обратный обход с остановом на
первом попадании), планировщик закрытия (Q1469 scheduleClose:
порядок clear-then-set и константа CLOSE_DELAY_MS 200 едет
VERBATIM из :28) и флип начала батча (Q1487: маркер файла
Q1121 против канона очереди Q1487).

Наблюдаемое: результат плюс legs на швах (конвенция
library-семьи ПОВТОРНО); PURE-порты (window/foot_buttons/
opens_when_done/icon_url/on_download_batch_starting) несут
только результат. Маршрут: hand-fixture — за Lit-элементом
стоят приватные #members, браузерная проба недостижима;
ожидаемая сторона сверена с телами ZenLibraryWidget.sys.mjs
(:99-101 + :123-129 + :131-139 + :158-166 + :336-338 +
:468-473 + :484-486 + :570-574 + :595-605) и зеркалами
портов. Свидетели: архивы, форма шва B201, класс verbatim
B227.

Расхождения записаны: маркеры файла Q1115/Q1116/Q1121/
Q1417/Q1437 против канона очереди Q1464/Q1465/Q1487/
Q1478/Q1499 — заголовки несут старые позиции очереди
(класс b45); коллизии Q1417/Q1437 с строками media-preview
(Q1417 «open» и Q1437 «reveal» — обе NOT_STARTED) записаны.
Маркеры семи портов совпадают (Q1461/Q1466/Q1467/Q1469/
Q1485/Q1496/Q1500).

Заслуживает внимания: findLast пикера бейджа СТОПИТСЯ на
первом попадании обратного обхода (трейс all-pending несёт
одну ногу — дивергенция поймана целевым прогоном ДО
вставки таблиц и исправлена в генераторе); домен пустого
handles — at(-1) даёт undefined и коалесцирует в null;
краевые домены пустых parts и пустого markup едут с голым
разделителем (честные свидетели rest-spread).

Двадцать семь трасс — все hand-fixture; бин 382->409.

## Срез 24 (INTEGRATION-50): widget-семья, слайс B — ACTION-хвост widget.rs, тринадцать портов

Второй слайс widget-семьи (слайс A — двенадцать портов, срез
23): ACTION-хвост из тринадцати портов — пара регистрации
стеков onCreated Q1504 / onDestroyed Q1505 (маркер файла Q1128
против канона очереди Q1504 — класс b45; опциональная нога
destroy плюс БЕЗУСЛОВНЫЙ delete — запись карты уходит
независимо от стека), опциональный диспатч attachLibrary
Q1506 / detachLibrary Q1507 (маркеры файла Q1130/Q1131 против
канона Q1506/Q1507; малые класс-методные каноны js:542/js:547
— твин DEFERRED (заметка :203 файла)), голый апдейт
onDownloadChanged Q1490 (маркер файла Q1124), удаление с
пустым-фолдом onDownloadRemoved Q1491 (последнее удаление
гасит флаг recent-new), добавление с швом-фильтром little-window и флагами
onDownloadAdded Q1489 (домен falsy insertBefore — ветка push;
флаг loaded тянет запись recent-new), бейдж с ||-цепочкой
updateBadgeShowing Q1486 (VERBATIM-атрибут
«zen-library-badge»), переключатель с двойной записью
toggleOpenWhenDone Q1479 (негация читается обратно в обе
записи), превью с двумя швами-фильтрами previewUrl Q1497,
цепочка little-window isFromLittleWindow Q1460 (пять швов +
шорткат weakset-hit; фолд context_id — ?? 0), отмена с
пятишвовной цепочкой cancelDownload Q1477 (заметка B193 —
promise-chain модель, порт выбрал ОДИН дизайн) и конец
батча onDownloadBatchEnded (атрибуционная oddity Q1488 —
канон занят твин downloads-section, js:150-154 / очередь
Q1538 — заметка :203 файла).

Наблюдаемое: результат и legs на швах — конвенция
library-семьи ПОВТОРНО; UNIT-порты отвечают null
(дисциплина B177 D2). Маршрут: hand-fixture — за Lit-
элементом стоят приватные #members, браузерная проба
недостижима; ожидаемая сторона сверена с телами
ZenLibraryWidget.sys.mjs (:45-55 + :321-329 + :346-350 +
:475-480 + :488-524 + :580-586 + :783-798) и зеркалами
портов. Свидетели: архивы, заметка B193, маркер-блок B208.

Расхождения записаны: маркеры файла Q1124/Q1128/Q1130/
Q1131 против канона очереди Q1490/Q1504/Q1506/Q1507 (класс
b45); атрибуционная oddity Q1488 (канон занят твин
downloads-section — заметка :203); DEFERRED класс-методные
каноны js:542/547 (очередь Q1493/Q1494 — NOT_STARTED, слой
5). Маркеры остальных портов совпадают с каноном очереди
(Q1460/Q1486/Q1491/Q1497) либо отсутствуют (Q1479/Q1489 —
документ цитирует канон); Q1477 записан в заметке B208 как
DEFERRED (позиция очереди), порт существует и заведён.

Заслуживает внимания: домен falsy insertBefore (None и 0 —
ветка push; фолд порты по истинности аргумента); ZERO-guard отмены
(домен falsy-download — нулевой хендл); БЕЗУСЛОВНЫЙ delete
onDestroyed; шорткат weakset-hit (нога add НЕ срабатывает —
членство уже записано).

Тридцать четыре трассы — все hand-fixture; бин 409->443.

## Срез 25 (INTEGRATION-51): search-секция — первый слайс search-семьи, пятнадцать портов

Первый слайс search-семьи (library-каталог, секции):
пятнадцать портов ZenLibrarySearchSection.mjs — билдер
группы «when» Q1655 (VERBATIM-передача titleL10nId; маркер
файла совпадает с каноном), пара ПУСТЫХ плейсхолдеров
Q1657/Q1658 (тела — «»; третий из трёх попарно РАЗЛИЧНЫХ
одноимённых геттеров), пустой список фильтров Q1659 +
нулевые renderItems Q1660, ТРИ пустых-базовых хука
Q1661/Q1662/Q1663 (класс R2 empty-original-mirror — порт
моделирует их маркером disposition), читатель членства
Q1664 (ключ через двоеточие VERBATIM), обход when-дней
Q1665 (остановка на первом хите; префикс группы —
caller-owned), эксклюзивный переключатель Q1670 с квирком
TF4 (wasActive снимается ДО цикла — активная опция
эксклюзивной группы гасит группу целиком), билдер чипа
Q1671 (falsy-иконка — без img-ребёнка; l10nId-тернарник),
билдер верхней кнопки Q1672 (null-ветка + VERBATIM-
литералы), форвард панели Q1673 и Q1674 renderFooter
(null-ответ).

Расхождения записаны: маркеры заголовков файла
Q1630/Q1631/Q1635/Q1644/Q1645 указывают на строки
media-секции (Q1630/Q1631/Q1635 DONE, Q1644/Q1645
NOT_STARTED) против канона очереди Q1659/Q1660/Q1664/
Q1673/Q1674 (класс b45); R2 empty-original-mirror — три
хука с пустыми телами (маркер — Rust-модель).

Наблюдаемое: результат и legs на швах (активный обход,
переключатель, форвард панели); PURE-порты несут один
результат (одиннадцать из пятнадцати). Пустой список Q1659
проецируется длиной (тип порта без serde); множество
toggle проецируется отсортированным (порядок HashSet не
детерминирован). Маршрут: hand-fixture — приватные
#members за Lit-элементом; браузерная проба сюда
недостижима. Ожидаемая сторона сверена с телами
ZenLibrarySearchSection.mjs (:19-29 + :51-57 + :69-96 +
:161-223) и зеркалами портов. Свидетели: пробы b166 W1-W7 /
b344 TF1-TF7 + FC1-FC9 + TB1-TB7, архивы.

Тридцать трасс — все hand-fixture; бин 443->473.

## Срез 26 (INTEGRATION-52): ZenLibrary.mjs — слайс A, пятнадцать аксессор/state-портов

Первый слайс семьи главного элемента library — пятнадцать
портов zen_library.rs (wirings-файл library.rs — слайс
library-каталога по прецеденту utils b45 + media_preview
b48): читатели carrier-а (activeSection Q1345 — map-lookup
со стаб-свидетелем trait-карты + activeTab Q1344 +
openProgress Q1346 + hasAdoptedButtons Q1348 — presence-тест
+ createRenderRoot Q1377 — identity self-return) +
статическая четвёрка геттеров (isLibraryOpen Q1336 +
isLibrarySlightlyOpen Q1337 + libraryProgress Q1338 +
libraryOnRight Q1339 — шаблон instance-Option +
field-reader-шов; АСИММЕТРИЯ ОТСУТСТВИЯ: None у
isLibraryOpen против принудительного false у
isLibrarySlightlyOpen — UNDEFINED проходит через сравнение;
порог 0.001 строгий — ровно 0.001 даёт false) + конвейер
скрытых табов hiddenTabs Q1332 (split-trim-filter-dedup,
VERBATIM-имя префа) + фильтр рельсовых секций railSections
Q1333 (||-шорткат убивает ПРАВУЮ часть предиката ЦЕЛИКОМ —
нога id не срабатывает тоже) + переключатель кастомизации
toggleCustomizing Q1334 (flip ПЕРВЫЙ + опциональная нога
кнопки) + сеттер isHidden Q1342 (requestUpdate ПЕРВЫЙ) +
цепочка компактного режима isCompactMode Q1350 (&& и ||
шорткаты) + ветка coversWindowButtons Q1351 (&&-шорткат
перед швом компактности).

Расхождения записаны: ранние маркеры файла
Q1040/Q1041/Q1047/Q1048/Q1050/Q1067 — строки
ZenDragAndDrop.js NOT_STARTED против канона очереди
Q1338/Q1339/Q1345/Q1346/Q1348/Q1377 (класс b45);
сеттеры activeTab/openProgress (Q1343/Q1347) — NOT_STARTED
(слой 5); инстанс-твин libraryOnRight js:304 (Q1349) и
rubberBand js:705 (Q1369) живут в spaces/add_swipe.rs —
вне этого слайса.

Наблюдаемое: результат и legs на швах (десять портов со
швами; пять PURE — читатели carrier-а); post-call состояние
проецируется у переключателя и сеттера; стаб-секция —
хост-свидетель trait-карты carrier-а. Маршрут:
hand-fixture — приватные #members за Lit-элементом;
браузерная проба сюда недостижима. Ожидаемая сторона
сверена с телами ZenLibrary.mjs (:126-150 + :181-197 +
:210-235 + :300-324 + :845-847) и зеркалами портов.
Свидетели: пробы b188 IO/SO, пробы P1-P6, ранний архив
B005-B027.

УРОК прогона (третье подтверждение b46/b49): целевой прогон
ДО документов поймал ДВЕ дивергенции ОЖИДАЕМОЙ стороны —
(1) guard-трассы covers_window_buttons без инертного факта
compact-ответа (wire парсит безусловно — прецедент b50:
факты на всех трассах); (2) ||-шорткат rail_sections
убивает ОБЕ ноги (id-нога — аргумент hidden_contains).
Обе правки — в генераторе, до документов.

Сорок три трассы — все hand-fixture; бин 473->516.

## Срез 27 (INTEGRATION-53): ZenLibrary.mjs — слайс B, пятнадцать motion/lifecycle-портов

Второй слайс семьи главного элемента library — пятнадцать
портов (wirings-файл library.rs, тот же файл что слайс A):
октет zen_library.rs (animate Q1364 — call-site artifact
внутри static animateProgress Q1362, канон очереди остаётся
NOT_STARTED, конфиг-литерал spring/720/47/1.2 несёт
wire-side SpringConfig + close Q1365 +
readySwipeOpenLibrary Q1366 + swipeAnimationEnd Q1372 +
focusActiveSection Q1381 + onTabOpen Q1385 + keepOpenWhile
Q1386 + firstUpdated Q1388) + квартет library_ops
(restoreWindowButtons Q1356 + stopSwipe Q1371 + tellSection
Q1391 + updateMountedSections Q1392) + toggleTabHidden
Q1335 + два lazy-геттера (Q1329/Q1330 — тела getElementById,
ID-литералы VERBATIM «zen-appcontent-wrapper» и
«zen-toast-container»).

Квирки записаны (НЕ починены): RS4a — пустой массив с
правой стороной даёт target -1 в знаковой области, который
отсутствующий handle -1 РАВЕН — предикат TRUE ещё до
&&-цепочки; CL3a — handle 0 FALSY молчит у close (ноль тише
null); SE2a — handle 0 всё равно стреляет у
swipeAnimationEnd (шов БЕЗУСЛОВНЫЙ, guard отсутствует);
KW2b — finally-RESET срабатывает без условий, throw тоже
сбрасывает, результат ноги ПРОПАГИРУЕТ (проекция Result-шва:
Ok — null, Err — сообщение, welcome_ops-прецедент); KW1b —
TRUE во время ноги остаётся на стороне порт-теста
(E0502-констрейнт), wire отмечает только финальное
состояние; T4 — отсутствующий dataset (undefined) НИКОГДА
не матчится, даже пустой activeTab; T8 — Some("") против ""
матчится (=== truthiness, не falsy-skip); M7 — пустое
значение dataset сканирует вместе с undefined (truthiness-
skip); M2/M3/M5 — change-leg выбирает onShown/onHidden по
смене showing !== wasShowing; W8 — порядок animate, end,
set, get в stopSwipe (endSwipeAction-нога могла бы
мутировать isOpen — неизвестное NS-тело); R2/R3 —
isNext-truthiness в ДОМЕННОЙ области ноды (Some — before,
None — after); Q1126/Q2143 — name-only двойники onTabOpen
записаны (урок B138).

Расхождений маркеров НЕТ: все Q-маркеры слайса B совпадают
с каноном очереди (в отличие от слайса A — класс b45 здесь
не встретился); Q1362 animateProgress — NOT_STARTED, канон
тела вне слайса (call-site artifact Q1364).

Наблюдаемое: результат и legs на швах (тринадцать портов со
швами; два PURE — readySwipeOpenLibrary и toggleTabHidden —
несут результат один); финальное состояние после вызова
видно по leg-финалам (keeping_final у keepOpenWhile,
should_unfreeze_final у stopSwipe, adopted_reset у
restoreWindowButtons); поля для проекции toggleTabHidden
берутся из update-структуры (struct не Serialize — wire
строит JSON-форму вручную, lib-crate read-only). Маршрут: hand-fixture —
приватные #members за Lit-элементом; браузерная проба сюда
недостижима. Ожидаемая сторона сверена с телами ZenLibrary.mjs
(:42-48 + :157-179 + :437-453 + :604-627 + :635-646 +
:759-782 + :908-912 + :975-997 + :1026-1031 + :1089-1112) и
зеркалами портов. Свидетели: проба b323 54/54 (CL/SE/FS/OT/
KW/FU), проба b377 38/38 (R/W/T/M), ранний архив B005-B027.

Целевой прогон ДО документов — НОЛЬ дивергенций с первого
прохода (дисциплина b49 отработала: ожидаемая сторона
строилась из зеркал портов и тел оригиналов до генерации;
два компайляционных капкана пойманы до прогона — ToggleTab-
HiddenInput не Deserialize (wire парсит поля вручную) и
E0597 у &legs.borrow() в двух wires (наблюдаемое клонируется
до verdict)).

Сорок три трассы — все hand-fixture; бин 516->559.

## Срез 28 (INTEGRATION-54): SpacesSection — слайс A, шестнадцать лёгких портов

Первый слайс семьи ZenLibrarySpacesSection — шестнадцать
лёгких портов (wirings-файл library_sections.rs — девятый
слайс семьи library/sections): четыре ранних хука
(onShown Q1720 + realElementFor Q1743 + refreshStripsNow
Q1744 + onPlusButtonClick Q1767), пять вспомогательных
портов (onHidden Q1721 + onLibraryOpening Q1723 + activeCards
Q1724 + cards Q1732 + refreshStrips Q1735), пять
attribute/opener-портов (spaceOf Q1714 + renameIds Q1740 +
openThemePicker Q1749 + openActions Q1750 + list Q1756) и
два element-lifecycle порта (connectedCallback Q1717 +
disconnectedCallback Q1718 — own-module-размещение: полный
путь zen::library::sections::spaces_lifecycle — прецедент
B215/B167/B179).

Квирки записаны (НЕ починены): P1 — optional-chain guard у
onHidden (None — обе library-ноги молчат, clear-нога
БЕЗУСЛОВНО первая); P3 — strict-equality фильтр activeCards
(регистр важен: «a» не равно «A»; порядок сохраняется);
P5 — landing-guard refreshStrips молчит (ноль ног); ??-
цепочка spaceOf — прямая нога короткозамыкает closest-ногу
(P1, свидетель: ноль вызовов closest); P2 — setAttribute у
renameIds ПЕРВЫЙ, пустой id пропускает запись (falsy),
суффикс «-copy» VERBATIM; Q1718 — optional library-цепочка
в хвосте (None — обе cleanup-ноги молчат). Расхождение
маркеров (класс b45): doc-маркеры четырёх ранних хуков в
spaces.rs гласят Q1691/Q1714/Q1715/Q1736 — канон очереди
Q1720/Q1743/Q1744/Q1767 (записано, lib-crate не трогается;
Q1715/Q1736 — NOT_STARTED-строки render/fillStrips).

Наблюдаемое: результат + legs на швах (четырнадцать портов
со швами; два PURE — realElementFor и activeCards — несут
результат один); lifecycle-порты показывают полный порядок
ног (29 и 31/33 legs — списки событий :61-70/:30-44
VERBATIM живут в порту). Маршрут: hand-fixture —
приватные #members за Lit-элементом, браузерная проба сюда
недостижима; ожидание сверено с телами
ZenLibrarySpacesSection.mjs (:52-59 + :162-199 + :216-252 +
:346-348 + :398-403 + :531-538 + :705-715 + :806-818 +
:878-880 + :1114-1116) и зеркалами портов. Свидетели:
пробы P1-P5 порт-батча B210-B215 (doc-комментарии портов
несут их).

Целевой прогон ДО документов — ОДНА дивергенция первого
прохода поймана и исправлена на стороне фикстуры (НЕ
порт): трасса active_cards_case_sensitive ожидала [8] при
active «a» против uuid «b» — strict-equality не матчит
совсем; порт прав, квирк регистра записан. После правки
(cards [[7, «A»], [8, «a»]], active «A» — результат [7]) —
585/585 match (2/2).

Двадцать шесть трасс — все hand-fixture; бин 559->585.

## Срез 29 (INTEGRATION-55): SpacesSection — слайс B, пятнадцать тяжёлых портов

Вторая семья ZenLibrarySpacesSection — тяжёлая половина
кластеров B213-B216 (wirings-файл тот же library_sections.rs —
девять слайсов семьи library/sections): пара tab-landing +
хук закрытия библиотеки + key-обработчик переименования
(beginTabLanding Q1745 + copyForTab Q1746 + onLibraryClosing
Q1722 + onRenameKeyDown Q1753), семья rename/drag/metrics
(commitRename Q1752 + onPointerMove Q1757 + plusButtonWidth
Q1766 + cardsWidth Q1731 + updateScrollBorders Q1733), пара
lifecycle/drag (updated Q1719 + updateDrag Q1758) и
drag-pointer семья (onPointerDown Q1754 + autoScroll Q1759 +
shiftCards Q1760 + onPointerUp Q1762). Оставшиеся восемь
портов (width/sizing + fill-пайплайн — B217/B218) пойдут
следующим слайсом.

Квирки записаны (НЕ починены): P2 — вложенный цикл copyForTab
(внешний порядок карт, ПЕРВОЕ совпадение побеждает); P3 —
optional-chain обсервера у onLibraryClosing (None — нога
disconnect пропускается); P4 — строгая ключ-эквивалентность
у onRenameKeyDown («Enter»/«Escape» VERBATIM, любой иной
ключ — молчание обеих ног); P1 — guard-first у commitRename
(расхождение uuid → одна нога read), очистка renaming
БЕЗУСЛОВНО перед guard, truthiness пустого имени после trim
короткозамыкает, trim на стороне порта; P2 — строгий
сентинел -1 у onPointerMove (-2 и 0 и 3 — все работают);
P3 — ОБА запроса у plusButtonWidth ДО null-guard, два
truthiness-fallback (ширина 0/NaN → константа 50; gap || 0);
P4 — padding-нога у cardsWidth ДО empty-guard, порядок суммы
left(last) → width(last) → left(first) → padding; P5 —
falsy-body guard у updateScrollBorders (метрики НЕ читаются),
top-тогл ПЕРВЫЙ, составное bottom-условие; in updated —
порядок вычисления аргументов (activeCards ВНУТРИ fillStrips),
проверка has() у renaming первой, optional-цепь input (None —
ни focus, ни select); P4 — строгий счёт centerX > center у
updateDrag считает СЛОТЫ ЛЕВЕЕ центра (равенство НЕ считается),
равный индекс → ОБЕ ноги молчат, внедиапазонный индекс —
защитный пропуск translate-ноги через get(); P1 — button-guard
у onPointerDown (кнопки 1/2 — молчание), null-card STOP после
семи префиксных ног (JS бросает на bounds null — порт возвращает,
без паники), сентинел -1 пропускает ВСЕ карты в slot-centers;
P2 — edge-арифметика у autoScroll (константы 48/12 port-side),
clamp-capture: частичный clamp СТРЕЛЯЕТ updateDrag, полный
clamp молчит, хвост rAF БЕЗУСЛОВНЫЙ; P3 — строгие граничные
сравнения у shiftCards (-1/-1 → ВСЕ remove); P4 —
cancelAnimationFrame у onPointerUp БЕЗУСЛОВНЫЙ (null-хендл —
DOM no-op, но ВЫЗОВ происходит), moved = drop != drag &&
тип «pointerup» (pointercancel — не moved), две await-точки
JS линеаризованы швами.

Наблюдаемое: legs-последовательности с VERBATIM-литералами в
тексте ног (списки через «|», None — «null», f64-ноги в форме
Rust Display — целые значения без хвоста .0, угол JS toString)
+ результат (f64-ответы через json_f64-нормализацию —
plusButtonWidth / cardsWidth; Option-проекция в null —
beginTabLanding / copyForTab). Маршрут: hand-fixture —
приватные #members за Lit-элементом — браузерная
проба сюда недостижима; ожидание сверено по телам
ZenLibrarySpacesSection.mjs (:201-214 + :226-235 + :334-344 +
:356-366 + :717-737 + :833-851 + :853-880 + :882-901 +
:903-923 + :925-939 + :941-967 + :1085-1094) и зеркалами
портов. Свидетели: пробы P1-P4 порт-батча B213-B216 —
doc-комментарии портов несут их.

Целевой прогон ДО документов — ПЯТЬ дивергенций первого
прохода, ВСЕ на стороне фикстуры, НЕ порт: (1-2) трассы
left/right_edge_step ожидали молчания updateDrag — перепутана
семантика ре-чтения (сравнение after != before = «позиция
ИЗМЕНИЛАСЬ» → нога стреляет); (3-5) три трассы updateDrag
инвертировали счёт слотов (считались СЛОТЫ ПРАВЕЕ центра
вместо ЛЕВЕЕ — строгий compare centerX > center). Порт прав
во всех пяти; после правки добавлены два сценария на
исправленные углы (полный clamp — молчание + shift_left) —
641/641 match (2/2).

Пятьдесят шесть трасс — все hand-fixture; бин 585->641.

## Срез 30 (INTEGRATION-56): SpacesSection — слайс C, восемь портов (закрытие семьи)

Хвост семьи ZenLibrarySpacesSection — оставшиеся восемь
портов кластеров B217/B218 (wirings-файл тот же
library_sections.rs — девятый слайс семьи library/sections):
width/sizing-квартет (updateLibraryWidth Q1727 + markResizing
Q1728 + done Q1729 + onEnd Q1730) и fill-пайплайн (fillGroups
Q1737 + rowPositions Q1738 + animateRows Q1739 + copyFolderIcon
Q1742). Семья закрыта этим слайсом (16 + 15 + 8 = 39 портов —
spaces.rs 37 pub fn + spaces_lifecycle.rs 2).

Квирки записаны (НЕ починены): P1 — optional library-цепочка
у updateLibraryWidth (None — side-шов НЕ вызывается) + list-
запрос ДО guard + тройной guard + строгое property-равенство
(«320PX» не матчит «320px»); Q1728 — хендл инъектируется хостом,
optional-цепочки ЗДЕСЬ нет (в отличие от update-сестры),
константа SIZING_FALLBACK_MS 600 port-side; Q1729/Q1730 —
GENERIC-имена done/onEnd (camel-split-канон — одиночные слова,
коллизий нет на момент B217); строгая reference-эквивалентность
цели + литерал «width» + && -короткозамыкание (near-case
«Width» — молчание); P4 — shift-шов у fillGroups БЕЗ аргументов
— нога несёт извлечённую пару (payload дренажа наблюдаем),
copyFolderIcon-делегат ДО цикла детей, class-фильтр
«zen-tab-group-start» port-side; P1 — ||-короткозамыкание
id-цепочки у rowPositions (свой id — closest-шов НЕ вызван),
falsy-guard пропускает строку без rect-ноги; P2 — ambient-
guard gReduceMotion у animateRows (ноль ног), before.get —
MISS-домен (незаписанный id — None, falsy-guard ДО rect),
JS-truthiness dx/dy (0/-0/NaN — falsy), литералы 180/«ease-out»
port-side; P3 — realElements-get у copyFolderIcon БЕЗУСЛОВНЫЙ
(get-miss — ?.querySelector-нога НЕ вызывается), guard обоих
иконок ПОСЛЕ real-ног, пустой хвост replaceChildren в
empty-children углу.

Наблюдаемое: legs-последовательности с VERBATIM-литералами
в тексте ног (списки через «|», None — «null», f64-ноги — в
форме Rust Display: целые значения без хвоста .0, угол JS
toString) + результат ([[id, left, top], ...] у rowPositions
через json_f64-нормализацию — 10.5/20.25 сохраняют хвосты,
30/40 — нет). Маршрут: hand-fixture — юниты скрыты приватными
#members Lit-элемента (браузерная проба сюда недостижима);
ожидание сверено по телам ZenLibrarySpacesSection.mjs
(:286-302 + :309-324 + :461-471 + :480-494 + :500-522 +
:599-610) и зеркалам портов. Свидетели — пробы P1-P4
порт-батча B217/B218 (несёт doc-комментарий порта).

Целевой прогон ДО документов — ТРИ дивергенции первого
прохода, ВСЕ на стороне фикстуры, НЕ порт: legs-трассы
copy_folder_icon ожидали real_query_icon-ногу с real-icon
хендлом (40), тогда как порт (как JS — realElements.get(copy)
?.querySelector) вызывает шов с элементом из get (30); порт
прав; после правки — 669/669 match (2/2).

Двадцать восемь трасс — все hand-fixture; бин 641->669.

## Срез 31 (INTEGRATION-57): DragAndDrop — хвост семьи ZenLibraryDragAndDrop

Хвост семьи ZenLibraryDragAndDrop.mjs — два DONE-порта
очереди (остальные строки NOT_STARTED — слой 5):
_targetForDrop Q1394 (:19-21) + landingSupported Q1405
(:206-208). Wirings-файл — library.rs (семья library —
DRAG-AND-DROP слайс); MOCKED-метод target_for_drop скаффолда
(drag_and_drop.rs) — НЕ цель трассы (строка очереди
NOT_STARTED — «stub-body» R3-аннотация; мок НЕ тронут —
прецедент urlbar_close.rs).

Квирки записаны (НЕ починены): пробы T1/T3/T4 — ответ шва
побеждает при наличии, элемент форвардится VERBATIM, fallback
ШВА не ретраит (ровно одна нога); проба T6 — пин ?? vs ||:
falsy-но ПРИСУТСТВУЮЩИЙ ответ (Some(0)) проходит сквозь
(с «||» упал бы в fallback); Q1405 — строгое равенство
«macosx» (VERBATIM; near-case «MacOSX» не матчит) + NOT
reduceMotion + && -короткозамыкание (ambient-чтения
AppConstants.platform / gReduceMotion инъектированы хостом).

Наблюдаемое: результат (u64-цель / bool-landing) + legs-
последовательность у target_for_drop (нога real_element_for
несёт форварднутый элемент); PURE landingSupported — только
результат. Маршрут: hand-fixture — скаффолд-мок за section-
членом (Box<dyn ZenLibrarySection> — хоп realElementFor
путешествует инъектированным швом); свидетели: пробы
b166_probe.js T1-T7, P-T (doc-комментарии портов несут их);
landingSupported — early-batch архив (проба не записана).

Целевой прогон ДО документов: НОЛЬ дивергенций с первого
прохода (ожидаемая сторона сверена с телами JS до генерации):
678/678 match (2/2).

Девять трасс — все hand-fixture; бин 669->678.

## Срез 32 (INTEGRATION-58): add_swipe — семья ZenSpaceAddSwipe.mjs (двенадцать портов)

Семья ZenSpaceAddSwipe.mjs — двенадцать DONE-портов
очереди (Q2565/Q2567/Q2568/Q2569/Q2571/Q2572/Q2573/Q2574/
Q2575/Q2576/Q2577/Q2583; NOT_STARTED-строки Q2566/Q2570/
Q2578-Q2582 — слой 5). ТВИН-строки Q1349 libraryOnRight
(ZenLibrary.mjs:304) + Q1369 rubberBand (ZenLibrary.mjs:705) —
attribution-only: VERBATIM-идентичные тела (FUTURE-NOTE
порта; DUP-гейт запрещает ре-порт; прецедент B321 Q1555) —
отдельных трасс НЕТ. Wirings-файл — spaces.rs (ADD-SWIPE
слайс); порт-модуль НЕ glob-re-exported (коллизия имени —
урок 79): путь zen::spaces::add_swipe::*.

Квирки записаны (НЕ починены): ease_in_out — выход x=0
отрицательный ноль (EI1a) + ответ 0.49999999999999994 на
x=0.5 (НЕ ровно 0.5 — EI5a; cos(PI/2) неточен); rubber_band — -0 едет под
guard (-0 === 0 — RB1), default-константа равна explicit
0.55 ТОЧНО (RB2a), sign-нога точное отрицание (RB3a),
насыщение rb(1e6,100,0.55) = ровно 100 (RB6a — exp
underflow); swipe_reset — строгий != 0 (SR3a: -0 НЕ
срабатывает; SR4a: NaN срабатывает — не представим);
swipe_progress — -0 delta берёт ELSE-ветку (SP4a), граница
delta=1 — ELSE (SP6a), SUCCESS_THRESHOLD 0.8 /
DAMPING_DIMENSION 0.2 / RUBBER_BAND_CONSTANT 0.08 VERBATIM;
after_swipe_action — guard AF1a (ноль ног), запись состояния
ДО ног (AF2a); destroy_element — remove БЕЗ условий (DE2a:
0-хендл проходит), remove ПРЕЖДЕ nullify (DE1a).

Наблюдаемое: PURE-порты — только результат (json_f64
нормализация: целые — integer-лексическая форма); seam-порты
— результат null (B177 D2) + legs-последовательность (ноги
несут форварднутые аргументы; float-ноги в форме Rust
Display — same-machine libm bit-идентичны); state-порты —
хвостовая state-нога (TOTAL-переход — лексикон B177 D1;
in-leg visibility AF2a — проба b322). -0/NaN-выходы
непредставимы в формате трасс (прецедент format_time) —
пины в пробе b322 (57/57, Node v24; серии EI/TB/PR/LR/RB/
SR/SS/ES/SP/OE/AF/DE в doc-комментариях портов).

Целевой прогон до документов: дивергенций НОЛЬ (дисциплина
b49 — ожидаемая сторона сверена с телами JS до генерации):
711/711 match (2/2).

Тридцать три трассы — все hand-fixture; бин 678->711.

## Срез 33 (INTEGRATION-59): manager_getters — слайс 1 семьи ZenSpaceManager.mjs (B118-кластер)

Слайс 1 семьи ZenSpaceManager.mjs — B118-ядро аксессоров:
Q2643 tabboxChildren (:320-322) + Q2644
tabboxChildrenWithoutEmpty (:324-328) + Q2645
shouldAnimateEssentials (:330-332) + Q2650 spaceContainerId
(:427-431) + Q2651 getCurrentSpaceContainerId (:433-435) +
Q2653 getCurrentEssentialsContainer (:479-481). Хвост семьи
(state-геттеры, workspace-лупаки, lifecycle & session-restore
порты manager_getters.rs — 76 портов всего) — слайсы
ПОСЛЕДУЮЩИЕ. Wirings-файл — spaces.rs (MANAGER-GETTERS
слайс); путь zen::spaces::manager_getters::* (коллизия имени
с zen::library glob — урок 79).

Квирки записаны (НЕ починены): tabbox_children —
optional-цепочка strip (null → undefined children → «|| []»
пустой массив — P1a/P1b; пустая коллекция — truthy-объект —
P1d); tabbox_children_without_empty — литерал «zen-empty-tab»
ЖИВЁТ В ПОРТУ (шов получает его — нога несёт форварднутое
имя — VERBATIM-пин; P115-прецедент), фильтр — удаление БЕЗ
перестановки (P2a-P2d), вход — выход Q2643 (цепочка P7a);
should_animate_essentials — || -короткозамыкание (P3e —
второй операнд не читается при true-префе), !!-truthiness
(null / пустая строка → 0 — P3c/P3d); space_container_id — typeof-guard:
nullish/отсутствующее поле/НЕ-число (строка «5» — P4d;
Option-носитель сворачивает в None) → 0, ноль — ЧИСЛО
(P4e — путь fallback и путь значения совпадают);
get_current_space_container_id — шов поля стреляет ТОЛЬКО
при наличии workspace (and_then SKIP — отсутствие ноги —
свидетель, P5c); get_current_essentials_container — секция
СОЗДАЁТ отсутствующий элемент (результат НИКОГДА не null —
P6c), generic R инстанцирован как u64-хендл.

Наблюдаемое: результат (массив / bool / u64 / хендл секции) +
legs-последовательность у шовных портов (нога атрибута несёт
handle И имя; кэш-шов — без аргумента; field-нога несёт
хендл workspace; section-нога несёт резолвнутый id).
Маршрут: hand-fixture — свидетели: серия проб B118 (P1-P7) в
doc-комментариях портов. Прогон цели до документов —
расхождений ноль (дисциплина b49 — ожидаемая сторона сверена
с телами JS до генерации): 727/727 match (2/2).

Шестнадцать трасс — все hand-fixture; бин 711->727.

## Срез 34 (INTEGRATION-60): manager_getters — слайс 2 семьи ZenSpaceManager.mjs (B119/B122-кластер)

Слайс 2 семьи ZenSpaceManager.mjs — B119/B122-кластер
state-геттеров: Q2676 privateWindowOrDisabled (:786-788) +
Q2672 isChangingWorkspace (:755-757) + Q2675
currentWindowIsSyncing (:778-784) + Q2677 workspaceEnabled
(:790-792) + Q2640 pinnedTabsContainer (:302-307) + Q2647
workspaceElement (:338-343). Слайсы 3+ — хвост семьи
(session-restore, navigation, workspace-лупаки, element
creation и остальные).

Квирки записаны (НЕ починены): private_window_or_disabled —
ровно ОДНА false-ячейка таблицы истины (P6c; De Morgan —
P6e); is_changing_workspace — голое чтение поля БЕЗ
валидации/кэша (сторона записи владеет семантикой — P4a-P4c);
current_window_is_syncing — тройной && (атрибут «zen-unsynced-
window» VERBATIM + флаг СТРОГО !== «unsynced» (undefined
проходит — P5e; «Unsynced» проходит — case-strict P5g) +
NOT private); pinned_tabs_container — || -гейт коротко
замыкает (P1f), id «pinned-tabs-container» VERBATIM (P1e),
активный путь без ноги (?. — undefined → null, P1d);
workspace_element — typeof-guard: строка проходит, объект
даёт .uuid (?. — undefined возможен, P2c/P2d), резолвнутый
undefined входит в DOM-шов как null-аргумент.

Наблюдаемое: результат (bool / u64 / Option-хендл) + legs
(атрибут-нога несёт VERBATIM имя; field-шов босой;
getElementById-нога несёт VERBATIM id / строку / литерал
«null»; активный путь — ноль ног). Носитель workspace_element
— плоская пара workspace_id_is_string + workspace_id (wire
пересобирает enum WorkspaceIdInput — порт-модуль read-only).
Маршрут: hand-fixture — свидетели: серии проб B119/B122
(P4-P7) в doc-комментариях портов. Прогон цели до документов:
расхождений ноль (дисциплина b49) — 749/749 match (2/2).

Двадцать две трассы — все hand-fixture; бин 727->749.

## Срез 35 (INTEGRATION-61): manager_getters — слайс 3 семьи ZenSpaceManager.mjs (session-restore-кластер)

Слайс 3 семьи ZenSpaceManager.mjs — session-restore-кластер:
Q2658 canCollectSessionRestoreFragments (:548-553) + Q2659
beginSessionRestoreFragments (:555-557) + Q2660
getSessionRestoreFragment (:565-573) + Q2662 sessionRestoreContainer
(:598-611) + Q2663 sessionRestoreAnchor (:613-621). Q2661
flushSessionRestoreFragments (:579-592) — NOT_STARTED в очереди:
порта НЕТ; очередь tool-managed и в интеграции НЕ флипается —
функция вне слайса. Слайсы 4+ — хвост семьи (navigation /
workspace-лупаки / element creation).

Квирки записаны (НЕ починены): can_collect — && -короткое
замыкание (P2b — контейнер не читается при неинициализированном
стрипе), !!-truthiness optional-цепочки (P2c); begin — КАЖДЫЙ
вызов создаёт СВЕЖУЮ Map (P3b — без переиспользования; шов —
идентичность записи, результат undefined → null — void-прецедент
swipe_reset); get_fragment — falsy-нога эквивалентна промаху Map
(объект-фрагмент ВСЕГДА truthy — P3d), попадание без create и
без set (P3b/P3c — отсутствие ног свидетель), промах create +
set + return (P3a); session_restore_container — ESSENTIAL-гейт
ПЕРВЫЙ (II1c — швы элемента молчат), RAW Option userContextId
проходит неизменённо, fallback MISSING-or-FALSY проверяет
ТОЛЬКО tabsContainer (pinned-контейнер там не играет роли),
QUIRK II9 — null-активный элемент В JS БРОСАЕТ (TypeError),
порт отвечает None (TOTAL — запрет lib); anchor — essentials
получают NULL (P4a — литерал «zen-essentials-container»
VERBATIM, нога несёт имя; firstChild-нога не стреляет), прочие
секции — firstChild (P4c; пустой контейнер → null).

Наблюдаемое: результат (bool / u64-хендл / null) + legs
(class-list-нога несёт handle И имя; Map-шов — контейнер и
фрагмент; контейнер-шов — строка workspace или литерал «null»;
essentials-шов — userContextId или «null»). Носитель
SessionTabData — четыре host-extracted факта. Маршрут:
hand-fixture — свидетели: серии проб (P2-P4 / II1-II9) в
doc-комментариях портов. Прогон цели до документов:
расхождений ноль (дисциплина b49) — 765/765 match (2/2).

Шестнадцать трасс — все hand-fixture; бин 749->765.

## Срез 36 (INTEGRATION-62): manager_getters — слайс 4 семьи ZenSpaceManager.mjs (navigation/lifecycle-кластер)

Слайс 4 семьи ZenSpaceManager.mjs — navigation/lifecycle-
кластер: Q2657 getFolderRoot (:510-516) + Q2664
initializeWorkspaceNavigation (:624-627) + Q2666
_hoveringSidebar (:644-646) + Q2633 observerFunction (:183-187)
+ Q2635 log (:219-224) + Q2638 initializeEmptyTab (:276-293).
Слайсы 5+ — хвост семьи (workspace-лупаки / element creation /
остальные порты).

Квирки записаны (НЕ починены): get_folder_root — цепочный
обход group (root || tab — fallback на сам таб при falsy root;
нога несёт запрошенный хендл — последовательность пинит обход);
initialize_workspace_navigation — РОВНО две ноги в ФИКСИРОВАННОМ
порядке, БЕЗ гейтов (P4a/P4b; void → null); _hovering_sidebar —
литерал «zen-has-implicit-hover» VERBATIM живёт в порту, нога
несёт форварднутое имя (B115/B118 прецедент); observer_function
— ТРИ шага в ТОЧНОМ порядке (P1a/P1b; async/await смоделирован
как последовательная цепь — await на хосте); log — префикс
«[gZenWorkspaces]:» VERBATIM (хвостовое двоеточие) + spread в
порядке (P2a-P2e: disabled → МОЛЧАНИЕ — отсутствие ноги
свидетель; пустые аргументы — только префикс); console-нога
несёт склеенный payload (разделитель «|» — конвенция фикстур);
initialize_empty_tab — && -короткое замыкание (таб БЕЗ атрибута
никогда не читается на pinned — I6), ПЕРВОЕ совпадение побеждает
(цикл RETURNS — последующие таб-кандидаты не посещаются —
I7b), литерал лога «Found existing empty tab from session
store!» VERBATIM, creation-путь НЕ логирует (I3b), шесть
опций addTrustedTab VERBATIM (нога несёт url и все шесть
значений в порядке построения порта).

Наблюдаемое: результат (u64-хендл / bool / null) + legs
(navigation/observer-ноги босые в фиксированном порядке;
атрибут-нога несёт VERBATIM имя; console-нога — склеенный
payload; addTrustedTab-нога — url + шесть опций). Носители:
EmptyTabCandidatePair-хелпер (порт read-only — Deserialize-
derive отсутствует; отсутствующий ключ = ОШИБКА — typo guard);
таблица groups — UNRECORDED-ключ конвергирует в None (домен
промаха адаптера — прецедент library_sections). Маршрут:
hand-fixture — свидетели: серии проб (P1-P2 / I1-I7 / P4-P5) в
doc-комментариях портов; прогон цели ПЕРЕД документами —
расхождений ноль (дисциплина b49): 779/779 match (2/2).

Четырнадцать трасс — все hand-fixture; бин 765->779.

## Срез 37 (INTEGRATION-63): manager_getters — слайс 5 семьи ZenSpaceManager.mjs (workspace-лупаки + активный воркспейс + иконки, кластер Q2679-Q2704)

Слайс 5 семьи ZenSpaceManager.mjs — кластер Q2679-Q2704:
Q2679 getWorkspaceFromId (:798-804) + Q2680
resolveWorkspaceFromCLIString (:806-822) + Q2681 getWorkspaces
(:824-832) + Q2682 getWorkspacesForSessionStore (:834-846) +
Q2701 isWorkspaceActive (:1523-1525) + Q2702 getActiveWorkspace
(:1527-1529) + Q2703 workspaceHasIcon (:1531-1533) + Q2704
getWorkspaceIcon (:1535-1547). Слайсы 6+ — хвост семьи
(lifecycle / containers / остальные порты).

Квирки записаны (НЕ починены): get_workspace_from_id — loader
шов стреляет ОДИН раз в try/catch (свидетель ноги); find —
СТРОГОЕ === (P3c — регистр); no-match-нога undefined (Array.find)
и catch-нога null — обе falsy, свёрнуты в None (P3b/P3d/P3e);
resolve_workspace_from_clistring — falsy-гейт: для строки
единственное falsy — пустая строка (P4a — loader НЕ стреляет,
отсутствие ноги свидетель); lieToMe ПЕРЕДАЁТСЯ loader-шву
(P4h — нога несёт флаг); двухногий find: uuid СТРОГО (P4b) ИЛИ
name
с двухсторонним case-folding (P4c/P4d; имя без uuid падает на
uuid-ногу — P4e); «|| null» и catch — None (P4f/P4g);
get_workspaces — lieToMe путь: импорт ZenSessionStore +
getClonedSpaces (шов — нога; URL импорта на хосте), иначе
spread-копия кэша (to_vec порта — БЕЗ ноги);
get_workspaces_for_session_store — loader-шов ОДИН раз; на
каждый space spread-копия (оригинал не тронут — P5f) + lookup
элемента по uuid (нога несёт uuid) + AUGMENTATION только при
наличии элемента (None — свойство остаётся ABSENT, P5a/P5b;
факт Q2534 — P6d); порядок итераций сохранён (P5d); пустой
кэш → [] (P5e); is_workspace_active — СТРОГОЕ сравнение uuid
(undefined-uuid падает — is_some_and, поле не читается);
get_active_workspace — ЧИСТОЕ делегирование кэшу (ответ
проходит неизменённо — включая undefined/null, P2);
workspace_has_icon — && -конъюнкция: undefined falsy →
короткое замыкание; пустая строка truthy но второй операнд
падает («» = НЕТ иконки); get_workspace_icon — гейт Q2703
ПЕРВЫЙ (иконка как есть — grapheme-шов НЕ стреляет); иначе
FIRST-GRAPHEME нога (шов несёт имя воркспейса; None при
броске) и CATCH-нога Array.from(name)[0]?.toUpperCase() —
первый кодовый пункт (Rust chars(); ?. на пустом имени —
None).

Наблюдаемое: результат (pair-таблица / bool / u64 / строка /
null) + legs (loader-ноги — ОДИН выстрел на вызов; resolve-
нога несёт lieToMe; element-нога — uuid; grapheme-нога — имя;
cache-шов босой). Носители: плоские пары WorkspacePair /
CliCandidatePair / SessionStoreRowPair (порт-структуры без
serde-derive — модуль read-only; wire пересобирает;
отсутствующий ключ = ОШИБКА — typo guard). Канон Workspace —
crate::zen::spaces::Workspace (приватный re-import порта —
компиляторский пин E0603). Маршрут: hand-fixture — свидетели:
серии проб
(P2-P6 / P3 / P4 / IV1-IV12) в doc-комментариях портов;
прогон цели ПЕРЕД документами — расхождений ноль
(дисциплина b49): 806/806 match (2/2).

Двадцать семь трасс — все hand-fixture; бин 779->806.

## Срез 38 (INTEGRATION-64): manager_getters — слайс 6 семьи ZenSpaceManager.mjs (оконные гейты + анимации, кластер Q2674/Q2691/Q2705/Q2727/Q2729)

Слайс 6 семьи ZenSpaceManager.mjs — кластер оконных гейтов и
анимаций: Q2674 isPrivateWindow (:774-776) + Q2691
shouldCloseWindow (:1220-1226) + Q2705 shouldShowContainers
(:1549-1554) + Q2727 finishSwitchAnimations (:2008-2012) +
Q2729 _cancelSwipeAnimation (:2014-2016). Слайсы 7+ — хвост
семьи (lifecycle / containers / остальные порты).

Квирки записаны (НЕ починены): is_private_window — ОДИН FFI-шов
на вызов (PrivateBrowsingUtils.isWindowPrivate(window); аргумент
window на хосте — нога босая; ответ проходит неизменённо —
проба P1); should_close_window — ТРЁХНОГАЯ дизъюнкция с
коротким замыканием слева направо (проба P5: истинная нога
блокирует остаток — pref НЕ читается при скрытом тулбаре (0
чтений); compound-нога не строится при истинном pref); pref-
ключ VERBATIM — нога несёт его; compound-нога композит
Q2676/Q2674-значений (host-входы — bool-домен портов);
should_show_containers — && -конъюнкция Q2675-состояния и pref
«privacy.userContext.ui.enabled» (ключ VERBATIM в порту — нога
несёт forwarded-ключ — прецедент B115/B118);
finish_switch_animations — forEach: complete() на каждый
элемент ПОРЯДОК (последовательность ног пинит обход; пустой
список — НОЛЬ ног; метод возвращает undefined → null — void-
прецедент); _cancel_swipe_animation — ОДИН диспатч
#animateTabs(getActiveWorkspaceFromCache(), true): хендл кэша
(None — нет кэшированного воркспейса, проба P2) + VERBATIM
литерал направления отмены true (ЕДИНСТВЕННЫЙ аргумент —
безусловно; нога несёт хендл или «null» И литерал); NO return
(D2 — JS-оператор).

Наблюдаемое: результат (bool / null) + legs (pref-нога несёт
VERBATIM-ключ; FFI-нога босая; animation-нога несёт хендл;
animate-tabs-нога несёт хендл кэша (или «null») И литерал).
Канон имён портов: подчёркивание _cancel_swipe_animation
СОХРАНЕНО портом (_hovering_sidebar Q2666 — прецедент; wire-
имя без подчёркивания). Маршрут: hand-fixture — свидетели:
серии проб (P1 / P2 / P4 / P5) в doc-комментариях портов;
целевой прогон ПЕРЕД документами — ноль расхождений
(дисциплина b49): 820/820 match (2/2).

Четырнадцать трасс — все hand-fixture; бин 806->820.

## Срез 39 (INTEGRATION-65): manager_getters — слайс 6b семьи ZenSpaceManager.mjs (lifecycle-вход + перенос табов + гейты, кластер Q2718/Q2719/Q2724/Q2735/Q2744)

Слайс 6b семьи ZenSpaceManager.mjs — кластер lifecycle-входа и
переноса табов: Q2724 changeWorkspaceWithID (:1953-1956) +
Q2718 settleAdoptedTabs (:1845-1853) + Q2719 moveTabToWorkspace
(:1855-1857) + Q2744 _shouldChangeToTab (:2593-2595) + Q2735
setAnimatingBackground (:2157-2165). Слайсы 7+ — хвост семьи
(containers / остальные порты).

Квирки записаны (НЕ починены): change_workspace_with_id —
двухногий чейн lookup→switch: variadic-хвост ПЕРЕДАЁТСЯ как
есть (нога несёт значение воркспейса (или «null» —
id-not-found, P3: значение течёт СКВОЗЬ БЕЗ ИЗМЕНЕНИЙ) и
форму аргументов); async/await — как последовательная цепь
(шов синхронный — хост владеет await); settle_adopted_tabs —
snapshot-then-RESET (mem::take — одношаговая модель; итерация
по СНИМКУ — мутация поля в цикле НЕ продлевает его, P2);
предикат isConnected && !closing — два host-чтения с
коротким замыканием (отсоединённый таб НЕ читает closing,
P2); spaceId течёт БЕЗ ИЗМЕНЕНИЙ («aSpaceId = null» по
умолчанию :1822 — P2); move_tab_to_workspace — ЧИСТОЕ
делегирование с одноэлементной обёрткой (шов получает РОВНО
[tab] — свидетель длины P3; id VERBATIM; ответ течёт через
R-generic — БЕЗ допущений); _should_change_to_tab — ядро без
optional-цепей (host-резолв; && короткое замыкание —
attribute-шов НЕ стреляет при pinned falsy, P1; литерал
«pending» VERBATIM в вызове шва); setAnimatingBackground —
обход трёх элементов ПОРЯДКУ (литерал «animating-background»
VERBATIM в каждой ноге; значение ОБЩЕЕ; NO return — D2).

Наблюдаемое: результат (строка / bool / null) + legs
(lookup-нога несёт id; switch-нога — значение и форму
аргументов; settle-ноги — таб (is_connected / is_closing) и
таб+spaceId (adopt); move-нога — одноэлементный массив и id;
attribute-нога — VERBATIM «pending»; toggle-нога — элемент +
литерал + значение). Подчёркивание _should_change_to_tab
СОХРАНЕНО портом (модульный прецедент _hovering_sidebar /
_cancel_swipe_animation); wire-имя без подчёркивания.
Маршрут: hand-fixture; свидетели — серии проб (P1 / P2 / P3)
в doc-комментариях портов; целевой прогон выполнен ДО
документов — расхождений ноль (дисциплина b49): 838/838
match (2/2).

Восемнадцать трасс — все hand-fixture; бин 820->838.

## Срез 40 (INTEGRATION-66): manager_getters — слайс 7 семьи ZenSpaceManager.mjs (гейты поведения табов, кластер Q2694/Q2751/Q2764/Q2770)

Слайс 7 семьи ZenSpaceManager.mjs — кластер гейтов поведения
табов: Q2751 fixCtrlTabBehavior (:2823-2826) + Q2694
handleTabBeforeRemove (:1312-1319) + Q2764 changeToEmptyTab
(:3194-3201) + Q2770 findTabToBlur (:3314-3321). Слайсы 8+ —
хвост семьи (containers / остальные порты).

Квирки записаны (НЕ починены): fix_ctrl_tab_behavior — два
FFI-шва ambient-модуля ctrlTab: uninit ПЕРВЫЙ, readPref
ВТОРОЙ (свидетель порядка P4 — последовательность ног пинит
обход; асинхронность — дело обёртки вызова, сами вызовы-швы
синхронны); handle_tab_before_remove — гейт
«!workspaceEnabled || !_isClosingWindow»: при срабатывании
ранний выход — швы getElementById + doCommand НЕ стреляют
(свидетель P1 — ноль ног); id «cmd_closeWindow» VERBATIM в
порту (нога несёт forwarded id); null-цепь стала Option-
гейтом (None → doCommand пропускается — хост гарантирует
присутствие; документированная проводка; без паники);
change_to_empty_tab — чтение «zen-empty-tab» (VERBATIM) →
ОБЕ записи «zen-has-empty-tab» (VERBATIM x2) с ОБЩИМ
значением; порядок ног пинит обход read → sidebar-toggle →
documentElement-set; БЕЗ короткого замыкания — все три
вызова-шва стреляют; find_tab_to_blur — цепь «(!tab ||
!shouldChange || !contains) && emptyTab»: || короткое
замыкание на первом истинном звене (отсутствующий таб сам
по себе удовлетворяет — ноль ног); ложный правый операнд
сохраняет ИСХОДНЫЙ таб.

Наблюдаемое: результат (u64-хендл или null) + legs (ctrlTab-
ноги босые; element-нога несёт VERBATIM id; do_command-нога —
хендл; attribute-ноги — VERBATIM-литералы; should_change /
tabs_contains-ноги — хендл таба). Маршрут: hand-fixture;
свидетели — серии проб (P1 / P4) в doc-комментариях портов;
целевой прогон ДО документов — ноль расхождений
(дисциплина b49): 851/851 match (2/2).

Тринадцать трасс — все hand-fixture; бин 838->851.

## Срез 41 (INTEGRATION-67): manager_getters — слайс 8 семьи ZenSpaceManager.mjs (containers, кластер Q2740/Q2757/Q2758/Q2784)

Слайс 8 семьи ZenSpaceManager.mjs — кластер контейнеров:
Q2784 pinnedTabCount (:3589-3591) + Q2757
updateAllTabsContainers (:3007-3012) + Q2740 _fixIndicatorsNames
(:2336-2343) + Q2758 allPinnedContainers (:3014-3025).
Слайсы 9+ — хвост семьи (остальные порты).

Квирки записаны (НЕ починены): pinned_tab_count — арифметика
«- 1» суть порта: длина 0 → -1 (P3 — домен JS NUMBER
держит отрицательный край; i64, НЕ usize); ЧИСТО — ноль ног;
update_all_tabs_containers — шов onPinnedTabsResize получает
РЕШЕННЫЙ срез (нога несёт скобочную форму и флаг
анимации); { target }-обёртки и чтение #allPinnedContainers —
на хосте; _fix_indicators_names — на каждый воркспейс:
элемент-шов (нога несёт uuid) → «?.»-чтение индикатора
(and_then — КОРОТКОЕ ЗАМЫКАНИЕ на None: шов индикатора НЕ
стреляет при отсутствующем элементе, P2/P3) → UPDATE
БЕЗУСЛОВНО (P13 — нога несёт uuid и индикатор или «null»);
all_pinned_containers — TRUTHINESS-пропуск (отсутствующий
контейнер НЕ пушится); «?.»-чтение контейнера — and_then-
замыкание на None (P2); пустой список → БЕЗУСЛОВНЫЙ fallback
— значение поля едет VERBATIM (включая null — P6/P7).

Наблюдаемое: результат (i64 / таблица контейнеров / null) +
legs (resize-нога — срез и флаг; element-нога — uuid;
indicator / container-ноги — хендл элемента; update-нога —
uuid и индикатор). Маршрут: hand-fixture; свидетели — серии
проб (P2 / P3 / P6 / P7 / P13) в doc-комментариях портов;
целевой прогон ПЕРЕД документами — расхождений ноль
(дисциплина b49): 864/864 match (2/2).

Тринадцать трасс — все hand-fixture; бин 851->864.

## Срез 42 (INTEGRATION-68): manager_getters — слайс 9 семьи ZenSpaceManager.mjs (lifecycle воркспейсов, кластер Q2699/Q2714/Q2715/Q2716)

Кластер жизненного цикла слайса 9 — Q2714
deleteWorkspaceOwnedTabs (:1765-1776), Q2715 unloadWorkspace
(:1777-1797), Q2716 unloadAllOtherWorkspaces (:1798-1810) и
Q2699 saveWorkspace (:1472-1500). Дальнейший хвост семьи
закроют слайсы 10 и последующие.

Квирки записаны (НЕ починены): delete_workspace_owned_tabs —
«&&»-цепь замыкается на операнде (P2: чужой workspace
пропускает ОБА hasAttribute-чтения и group-чтение; P4:
essential гасит cond3); «===» строгий — None никогда не
равен идентификатору (P3); пустой таб с group остаётся (P6),
без group исключается (P5); непустой таб до group-чтения не
доходит (P7); removeTabs срабатывает РОВНО ОДИН раз
БЕЗУСЛОВНО (P9/P15); литерал опций живёт на хосте (P1b).
unload_workspace — ранний выход при пустом отфильтрованном
списке (W4: ни лога, ни FFI-ноги); лог-делегация внутренняя
(порт Q2635 — гейт can_debug внутри порта).
unload_all_other_workspaces — зеркальный «!==» (O1: таб без
атрибута проходит фильтр); FFI-шов БЕЗУСЛОВЕН (O3 — контраст
с W4); лог-ног нет. save_workspace — охранная проверка
ПЕРВАЯ (P1: private — ни мутации, ни propagate); falsy-гейт
insert-идентификаторов (P7: None и пустая строка — оба
«отсутствуют»); приоритет четырёх ветвей (P6: замена
сильнее insert-ид; P12: before сильнее after; P9: after за
последним равен добавлению в хвост); propagate последний и
РОВНО ОДИН раз (P10); состояние кэша наблюдается через
field_final-обёртку.

Наблюдаемое: результат (null у void-портов; field_final —
список пар [[uuid, entry], ...] у save_workspace) + legs
(get- и has-ноги несут хендл таба И VERBATIM-имя атрибута —
последовательность ног пинит замыкание «&&»; remove- и
explicit-unload-ноги — скобочная форма отфильтрованного
среза; console_debug-нога — тело лога через «|»-join;
propagate-нога без аргументов). Маршрут: hand-fixture;
свидетели — серии проб (пины W/O/X и P) в doc-комментариях
портов; целевой прогон ПЕРЕД документами — ноль расхождений
(дисциплина b49): 891/891 match (2/2).

Двадцать семь трасс — все hand-fixture; бин 864->891.

## Срез 43 (INTEGRATION-69): manager_getters — слайс 10 семьи ZenSpaceManager.mjs (element-генерация, кластер Q2654/Q2655/Q2689)

Кластер element-генерации слайса 10 — Q2654
createWorkspaceElement (:483-490), Q2655 createWorkspaceTabsSection
(:492-499) и Q2689 handleInitialTab (:1175-1186). Остаток
семьи покрывают слайсы 11 и далее.

Квирки записаны (НЕ починены): create_workspace_element — тег
«zen-workspace» VERBATIM (P1a); id-присвоение (P1a); active =
true ТОЛЬКО под строгим сравнением с activeWorkspace (P1b); при
несовпадении или null active атрибут остаётся ОТСУТСТВУЮЩИМ, а
не false (P1c/P1d); пара пустых строк «» === «» — это
совпадение (P1e). create_workspace_tabs_section — порядок
эффектов запинен (P2a: create → getById → append → organize →
checkPins); делегирование Q2654 (P6a — id/active-ноги
применимы); селектор принимает id БЕЗ решётки (P2b — контраст
с Q2543 querySelector); параметр tabs = [] по умолчанию
(P2c — null-нога getElementById вне скоупа — шов тотальный по
контракту). handle_initial_tab — дизъюнктивный гейт
testingEnabled || !workspaceEnabled (P5a/P5b — отсутствие ног
и есть свидетель); пустая нога помечает и хранит (P5c);
НЕпустая нога — КВИРК: поле _veryPossiblyEmpty принимает
ложное значение как есть (P5d/P5e); очистка (:1014 — отдельная
строка) удаляет оба поля позже (P6d).

Наблюдаемое: результат (хендл-обёртки у create_workspace_element;
null у двух void-портов) + legs (нога create_xul_element несёт
VERBATIM-тег; set_id — обёртку и uuid; get_arrowscrollbox —
VERBATIM-селектор; organize_tabs — uuid, обёртку и скобочную
форму табов; set_very_possibly_empty — таб и ложное значение).
Маршрут: hand-fixture; свидетели — серии проб (пины P1a-P1e /
P2a-P2c / P5a-P5e / P6a-P6c) в doc-комментариях портов;
целевой прогон ПЕРЕД документами — расхождение нулевое
(дисциплина b49): 903/903 match (2/2).

Двенадцать трасс — все hand-fixture; бин 891->903.

## Срез 44 (INTEGRATION-70): manager_getters — слайс 11 семьи ZenSpaceManager.mjs (показ табов, кластер Q2747/Q2745/Q2710/Q2780)

Кластер показа табов слайса 11 — Q2747 _shouldShowTab
(:2628-2674), Q2745 shouldShowTabInCurrentWorkspace (:2597-2605),
Q2710 unpinnedTabsInWorkspace (:1706-1720) и Q2780
tabsInContainers (:3522-3536). Остаток семьи покрывают
слайсы 12 и далее.

Квирки записаны (НЕ починены): _should_show_tab — гейт glance
ПЕРВЫЙ (P1 — true даже во время closing); closing-гейт никогда
не показывает (P2 — issue #10666); essential-нога:
!containerSpecificEssentials показывает ВСЕ (P3), гейт
containerId TRUTHY + нестрогое == (P4/P5), нога без контейнера:
короткие замыкания «» и «0» (P6/P7) + членство some()/!some
(P8/P9); нечисловой ctx → parse Err/NaN-нога → true (P10);
falsy tab-workspace-id non-essential запускает шов и true
(P11); строгое сравнение-несовпадение → false и БЕЗ шва
(P12). should_show_tab_in_current_workspace — async-обёртка:
чтение кэша HOST-сторона, ПРЯМОЙ делегат-вызов в Q2747.
unpinned_tabs_in_workspace — элемент присутствует → seam
контейнеров (порядок массива: PINNED FIRST — V1a); элемент
null → геттер allStoredTabs (NS-шов Q2779) + фильтр трёх
предикатов (СТРОГОЕ && visible && !pinned). tabs_in_containers
— CONTAINER-MAJOR вложенный обход; обход группы БЕЗ повторной
проверки isTab (TC2).

Наблюдаемое: результат (bool-решение у пары показа; таблица
выживших id у unpinned; таблица фактов у containers) + legs
(move_tab_to_workspace — хендл таба и uuid;
workspace_containers — id воркспейса; tabs_in_containers —
скобочная форма хендлов; all_stored_tabs — голоя нога;
push_tab_and_glance — id выпихнутого факта). Маршрут:
hand-fixture; свидетели — серии проб (пины P1-P12 / V1a / TC2)
в doc-комментариях портов; целевой прогон ПЕРЕД документами —
расхождение нулевое (дисциплина b49): 929/929 match (2/2).

Двадцать шесть трасс — все hand-fixture; бин 903->929.

## Срез 45 (INTEGRATION-71): manager_getters — слайс 12 семьи ZenSpaceManager.mjs (смена воркспейсов, кластер Q2726/Q2725/Q2777/Q2771/Q2786)

Кластер смены воркспейсов слайса 12 — Q2726 changeWorkspace
(:1984-2006), Q2725 changeWorkspaceFromCommandLine (:1958-1982),
Q2777 shortcutSwitchTo (:3441-3449), Q2771
changeWorkspaceShortcut (:3324-3346) и Q2786 switchIfNeeded
(:3603-3606). Остаток семьи покрывают слайсы 13 и далее.

Квирки записаны (НЕ починены): change_workspace — гейт
workspaceEnabled возвращает вход БЕЗ ИЗМЕНЕНИЙ и без ног (CW1);
inChangingWorkspace РОВНО дважды (CW8); отказ perform пропускает
ногу update (CW3); log_error несёт VERBATIM-сообщение (CW4);
вариативный срез проходит как есть (CW6 — JS деструктурирует
ТОЛЬКО первый элемент внутри perform-callee).
change_workspace_from_command_line — второй resolve стреляет
ТОЛЬКО когда early null (короткое замыкание ?? — CLI3/CLI5);
movedEarly → {alwaysChange:true} VERBATIM (CLI1/CLI6);
change_workspace_with_id стреляет ТОЛЬКО через путь re-resolve с
иным uuid (CLI3). shortcut_switch_to — гейт границ: negative-нога
проверяется ПЕРВОЙ (домашний паттерн); хвост switch-ноги
«(empty)» (SS1/SS5). change_workspace_shortcut — ghost indexOf -1 (CS9);
JS % сохраняет знак делимого — отрицательный wrap → «null»
(CS10 — КВИРК); len 0 → «null» (CS11); {whileScrolling} строится
VERBATIM; ответ проходит насквозь. switch_if_needed — null-таб
едет как есть (SI6 — гейт внутри switchTabIfNeeded); ответ
отброшен (SI7).

Наблюдаемое: результат (хендл-пара passthrough у
change_workspace; ответ switch у change_workspace_shortcut; null
у трёх void-портов) + legs (complete_animation — хендл;
set_in_changing_workspace — boolean; log/log_error — VERBATIM-
сообщение через «|»-join; perform/change_workspace — uuid и
скобочная форма опций; resolve — последовательность ×2; switch-
ноги — хвост «(empty)»). Маршрут: hand-fixture; свидетели —
серии проб (пины CW1-CW9 / CLI / SS / CS / SI) в doc-комментариях
портов; целевой прогон ПЕРЕД документами — расхождение нулевое
(дисциплина b49): 953/953 match (2/2).

Двадцать четыре трассы — все hand-fixture; бин 929->953.

## Срез 46 (INTEGRATION-72): manager_getters — слайс 13 семьи ZenSpaceManager.mjs (tab-уровень, кластер Q2732/Q2733/Q2746/Q2783)

Tab-уровень слайса 13 — Q2732 fixTabPositions (:2105-2131),
Q2733 recurseFolder (:2115-2123 — вложенная стрелка внутри
фиксатора позиций), Q2746 onBeforeTabSelect (:2607-2626) и
Q2783 allUsedBrowsers (:3575-3587 — геттер). Остаток семьи
покрывают слайсы 14 и далее.

Квирки записаны (НЕ починены): fix_tab_positions — гейт
tabContainer стреляет ДО позиций (FP1/FP2); _index получает
КАЖДЫЙ таб (FP9); _pPos — ТОЛЬКО не-empty табы (FP4/FP5);
группы потребляют pPos ДО собственного _pPos таба (FP8);
порядок назначений групп следует порядку табов (FP10).
recurse_folder — REVERSE-обход цепочки (снаружи ПЕРВЫМИ — RF1:
цепочка [10, 20, 30] назначает 30, 20, 10); побеждает первое
вхождение (RF2); состояние продолжения едет через вызов (RF3);
значение назначения — pre-increment pPos. on_before_tab_select
— значение «» space ведёт себя как FALSY (BS4 — поведение
отсутствующего атрибута); строгое сравнение (BS5); два
исключения атрибутов (BS6/BS7); триплет эффектов в JS-порядке:
glance-вызов, запись карты, fire-and-forget switch
(BS8/BS9/BS10). all_used_browsers — IDENTITY-нога геттера:
порт клонирует таблицу (контентно эквивалентно для всех
наблюдаемых потребителей — AB1); falsy-фильтр linkedBrowser
(AB3); порядок источника сохранён (AB4); новый массив (AB7).

Наблюдаемое: результат (outcome-объект у фиксатора позиций —
таблицы tabs и groups; массив назначений у recurse_folder;
bool-решение у выбора таба; таблица браузеров у геттера) + legs
(invalidate — голая нога гейта контейнера; glance — хендл таба;
remember — space и glance-ответ; switch — ТОЧНАЯ строка space).
Маршрут: hand-fixture; свидетели — серии проб (пины FP1-FP10 /
RF1-RF3 / BS1-BS10 / AB1-AB7) в doc-комментариях портов.
Первичный целевой прогон поймал ОДНУ ошибку ожидаемой стороны —
арифметика pPos фикстуры FP10 (JS-трасса подтвердила порт;
фикстура исправлена ДО документов — порт не тронут); финальный
прогон — расхождение нулевое (дисциплина b49): 974/974 match
(2/2).

Двадцать одна трасса — все hand-fixture; бин 953->974.

## Срез 47 (INTEGRATION-73): manager_getters — слайс 14 семьи ZenSpaceManager.mjs (порядок/контекст, кластер Q2768/Q2708/Q2775/Q2785)

Кластер порядок/контекст слайса 14 — Q2768 contextShareWorkspace
(:3293-3296), Q2708 reorderWorkspace (:1633-1668), Q2775
getContextIdIfNeeded (:3381-3425 — PURE) и Q2785
reorganizeTabsAfterWelcome (:3593-3600). Остаток семьи (3 порта:
закладки/подготовка) покрывают слайс 15 и далее.

Квирки записаны (НЕ починены): context_share_workspace — ||
возвращается на FALSY (None И пустая строка — НЕ ??); «0» —
TRUTHY и побеждает. reorder_workspace — гейт private
возвращает БЕЗ мутации и без propagate (P1); границы
проверяются ПРОТИВ исходной длины ДО удаления — newPosition ==
len-1 валиден и добавляет в конец (P5); no-op перемещение
(cur == new) пропускает И запись кэша, И propagate (P7/P9);
propagate стреляет РОВНО один раз ПОСЛЕ мутации (P10/P12);
ветки console.warn x3 задокументированы, НЕ смоделированы.
get_context_id_if_needed — G1 отдаёт uc КАК ПРОШЁЛ (P1); G2
отдаёт uc NULL — так решает сам гейт (P2), определённый uc
пропускает (P3); force-блок: строгий === фильтр, ровно ОДНО
совпадение (P6/P7), A1-сравнение — равный активному падает
дальше (P5), отсутствующий актив сворачивается в РАЗНОЕ (P12 —
нога крэша); G3 — строгое !== на домене Option (определённый
uc против nullish активного ctid — ВСЕГДА разное, P10); R1
отвечает АКТИВНЫМ uc (P11). reorganize_tabs_after_welcome —
фильтр isTab выполняется для каждого ребёнка ДО перемещения
(P5); каждый перемещённый таб получает ОДИНАКОВЫЙ активный
воркспейс.

Наблюдаемое: результат (null у трёх void-портов; триплет
[uc, bool, workspaceId|null] у резолвера) + legs (share —
разрешённый id; move — ребёнок и общий воркспейс; propagate —
голая нога) + field_final (финальный порядок uuid у
reorder_workspace — вызываемая сторона кэш И есть наблюдаемое
поле). Маршрут: hand-fixture; свидетели — серии проб (пины
P1-P12 на порт) в doc-комментариях портов. Целевой прогон
ПЕРЕД документами — расхождение нулевое (дисциплина b49):
1000/1000 match (2/2).

Двадцать шесть трасс — все hand-fixture; бин 974->1000.

## Срез 48 (INTEGRATION-74): manager_getters — слайс 15 семьи ZenSpaceManager.mjs (хвост семьи: закладки/подготовка, кластер Q2778/Q2683/Q2721)

Хвост семьи слайса 15 — Q2778 isBookmarkInAnotherWorkspace
(:3451-3474 — PURE), Q2683 initializeWorkspaceBookmarks
(:848-867) и Q2721 prepareNewWorkspace (:1914-1930). СЕМЬЯ
ZenSpaceManager ЗАКРЫТА после этого слайса (11/11 портов).

Квирки записаны (НЕ починены): is_bookmark_in_another_workspace
— гейт и пустой цикл ОБА возвращают false (эквивалентность
наблюдаемого B382; ARRAY-форма private-window В JS TRUTHY —
гейт там НЕ стреляет); членство в АКТИВНОМ воркспейсе ОТМЕНЯЕТ
чужое; None НИКОГДА не матчит строковый guid; nullish-актив
никогда не равен (строковый ключ === nullish — FALSE); ответ —
ФЛАГ, не счётчик. initialize_workspace_bookmarks — гейт
private ПОБЕЖДАЕТ даже при наличии кэша (III7/III7a); нога
присутствия кэша НЕ трогает швы (III2b); швы fetch стреляют в
ПОРЯДКЕ аргументов (guids ПЕРВЫМ, ts ВТОРЫМ — III4a/b);
timestamp — сырой passthrough (0 остаётся 0 — III8).
prepare_new_workspace — гейт трёх предикатов (&&-цепь); каждый
квалифицированный таб МОВИТСЯ и СЧИТАЕТСЯ; uuid VERBATIM
(VI8); selectEmptyTab стреляет ПРИ tabCount === 0 РОВНО (не
<= — VI7/VI10).

Наблюдаемое: результат (bool-ответ у проверки членства;
outcome-рендер у инициализатора — outcome несёт ЧТО записано;
null у void-порта) + legs (fetch-швы — порядок
аргументов; move-ноги — ребёнок и VERBATIM-uuid воркспейса;
select-нога голая при нулевом счётчике; PURE-проверка без
ног). Маршрут: hand-fixture; свидетели — серии проб (пины
P1-P12 / III1-III8 / VI1-VI10) в doc-комментариях портов.
Целевой прогон ПЕРЕД документами — расхождение нулевое
(дисциплина b49): 1017/1017 match (2/2).

Семнадцать трасс — все hand-fixture; бин 1000->1017.

## Срез 49 (INTEGRATION-75): manager_easing + manager_spring — слайс 1 семьи ZenGlanceManager.mjs (PURE-кластер анимационной математики, кластер Q1242/Q1243/Q1247/Q1248/Q1249)

Первый слайс новой мега-семьи ZenGlanceManager (крупнейшая
непокрытая, 86 DONE портов) — PURE-кластер анимационной
математики: Q1242 easeOutCubic (:856-858) и Q1243 springEase
(:861-863) в manager_easing; Q1247 settling (:948-954), Q1248
sampleAt (:961-965) и Q1249 calculateDistance (:984-988) в
manager_spring. Семья ОТКРЫТА — слайс 2 (швы-продюсеры
Q1244-Q1246) впереди.

Квирки записаны (НЕ починены): easeOutCubic — имя говорит
«Cubic», но НАБЛЮДЕННЫЙ показатель степени — 6 (степень
шестого порядка; имя НЕ исправлено); powi(6) и libm pow могут
расходиться в последнем ulp на неточных основаниях (записано).
springEase — выборки пружины это ВНЕДРЁННОЕ хост-состояние
(никогда не фабрикуется); Math.round = floor(x + 0.5)
(Math.round(-0.5) = -0.0 — индексно эквивалентен 0); индекс
вне диапазона или NaN дает undefined (порт моделирует None);
пустая пружина дает length - 1 = -1 БЕЗ usize underflow.
settling — сглаженная ступень t^2(3 − 2t) на рампе
[arrival − blend, arrival + blend]; JS Math.min/max
РАСПРОСТРАНЯЮТ NaN, тогда как Rust clamp ВЫЗВАЛ БЫ ПАНИКУ —
явный NaN-гейт хранит JS-семантику. sampleAt — линейная
интерполяция с JS-семантикой индексации; js-гейт (NaN /
отрицательный / вне диапазона) дает NaN — арифметический
потребитель превращает undefined в NaN. calculateDistance —
евклидово расстояние sqrt(dx^2 + dy^2); читаются ТОЛЬКО .x/.y
(hash2/px-py); КАНОНИЧЕСКОЕ имя КОНФЛИКТУЕТ с методом
downloads — канонический путь, БЕЗ плоского ре-экспорта.

Float-конвенция дома: целые f64-результаты едут как JSON INT;
дробные — полной точностью (IEEE round-trip);
NaN-результат едет null; NaN-ВХОД едет null (wire читает
Option<f64> и подставляет f64::NAN при None).

Наблюдение репозитория: порт-доки manager_easing.rs цитируют
устаревшую нумерацию очереди (Q0987/Q0988 — до аудиторской
перенумерации; текущая очередь говорит Q1242/Q1243) —
lib-crate зафиксирован каноном, записано НЕ починено; трассы
цитируют текущую очередь.

Наблюдаемое: результат (float-ответ у пяти PURE-портов;
springEase — выборка или null). Legs: НОЛЬ — все пять портов
PURE (отсутствие и есть свидетель). Маршрут: hand-fixture;
свидетели — серии проб (пины P1/P2/P3 пружинного кластера;
пины easing) в doc-комментариях портов.
Целевой прогон ПЕРЕД документами — дивергенций НОЛЬ
(дисциплина b49): 1052/1052 match (2/2).

Тридцать пять трасс — все hand-fixture; бин 1017->1052.

## Срез 50 (INTEGRATION-76): manager_spring — слайс 2 семьи ZenGlanceManager.mjs (швы-продюсеры, кластер Q1244/Q1245/Q1246)

Второй слайс семьи ZenGlanceManager — швы-продюсеры в
manager_spring: Q1244 openingVisualDuration (:907-912,
приватный геттер), Q1245 openingSpring (:919-928, приватный
метод) и Q1246 softenSettle (:938-975, приватный метод).
Шов springProgress — ВНЕДРЁННОЕ хост-состояние: выборки
пружины едут через фикстуру, никогда не фабрикуются wire-ом.

Квирки записаны (НЕ починены): openingVisualDuration —
приватный геттер над УЖЕ портированным springVisualDuration
(Q0791, spring_ops.rs) с VERBATIM GLANCE_OPEN_BOUNCE 0.2;
шов вызывается ОДИН раз с (1000, 0.2); результат — деление
animation duration на settle ratio (sample duration / 1000)
— проба P6: ratio 0.5 УДВАИВАЕТ длительность, ratio 1
оставляет неизменной; анимационная длительность — поле под
управлением pref (состояние хоста). openingSpring — шов
springProgress вызывается ДВАЖДЫ за один прогон: проба P7a
пинит последовательность [[1000, 0.2], [ovd, 0.2]] — ПЕРВЫЙ
вызов внутри геттера openingVisualDuration (адаптер
duration-only — progress первого семпла ОТБРАСЫВАЕТСЯ),
ВТОРОЙ — напрямую с результатом геттера; результат
{progress: softenSettle(spring progress), duration:
spring duration} — длительность передаётся как есть,
прогресс едет через settle-replay. softenSettle —
VERBATIM-константы внутри метода stretch 2.2 / overshoot
0.5 / blend 0.35; arrival = findIndex(value >= 1) — -1 при
отсутствии; страж раннего выхода arrival <= 0 || arrival
>= last возвращает прогресс БЕЗ ИЗМЕНЕНИЙ; blend = max(1,
arrival * 0.35); rate = 1 + (1/2.2 - 1) * settling(head)
ограничен в [0.4545, 1] — строго растёт, цикл завершается
на last; ternary overshoot value > 1 ? 1 + (value - 1) *
overshoot : value (NaN > 1 — ложь, ветка else); NaN >= 1 —
ложь (зеркало findIndex пропускает NaN — проба P8d);
softened[last] = 1 ПРИНУДИТЕЛЬНО в конце.

Float-конвенция дома та же: целые f64 едут как JSON INT;
дробные значения — полной точностью (IEEE round-trip).

Наблюдаемое: openingVisualDuration — float-ответ
(арифметика отношения; дидические длительности фикстур
точны); openingSpring — объект {progress: массив, duration:
число}; softenSettle — массив той же длины, последний
элемент принудительно 1. Legs: openingVisualDuration — ОДИН
шов-вызов; openingSpring — ДВА шов-вызова (свидетель
последовательности P7a); softenSettle — НОЛЬ (PURE —
отсутствие и есть свидетель). Маршрут: hand-fixture;
свидетели — серии проб (P6 ratio / P7a последовательность /
P4 ранние выходы / P5 точные массивы полного прогона / P8d
домен NaN) в doc-комментариях портов.
Целевой прогон до документов — без единой дивергенции
(дисциплина b49): 1069/1069 match (2/2).

Семнадцать трасс — все hand-fixture; бин 1052->1069.

## Срез 51 (INTEGRATION-77): manager_accessors — слайс 3 семьи ZenGlanceManager.mjs (стейт-аксессоры и диспетчер команд-сета, кластер Q1206/Q1213/Q1214/Q1215/Q1216/Q1229/Q1237/Q1252/Q1254/Q1255/Q1273/Q1281/Q1293/Q1297/Q1300)

Третий слайс семьи ZenGlanceManager — кластер manager_accessors:
15 портов (Q1206 detachedBrowser, Q1213 handleMainCommandSet,
Q1214/Q1215/Q1216 currentBrowser/currentTab/currentParentTab,
Q1229 get lastLinkClickData, Q1237 storeOriginalPosition,
Q1252 clearContainerStyles, Q1254 canCloseGlance,
Q1255 checkPermitUnload, Q1273 removeParentBackground,
Q1281 isValidGlanceUrl, Q1293 getFocusedTab,
Q1297 getTabOrGlanceChild, Q1300 isGlanceEnabledForSearch).
Носители (GlanceNode identity-теги, члены GlanceEntry,
DetachedGlanceHost) — ВНЕДРЁННЫЕ хост-значения; null и
undefined сворачиваются в null (модель носителей не различает
их — записано).

Квирки записаны (НЕ починены): detachedBrowser — хвост ??
сворачивает undefined в null; handleMainCommandSet — таблица
двух VERBATIM-идентификаторов, CLOSE-ветка по truthiness
detached, НЕИЗВЕСТНЫЙ идентификатор ПРОПУСКАЕТ вызов (страж
`if (handler)`); getFocusedTab — граница: aDir < 0 —
родитель, ВСЁ остальное (ноль включительно) — текущий таб;
getTabOrGlanceChild — optional chaining КОРОТКОЗАМЫКАЕТ на
nullish табе (шов поиска НЕ запускается — отсутствие ноги и
есть свидетель), || откатывается к табу; storeOriginalPosition
— ПРЯМАЯ разыменовка БЕЗ ?. стража: промах даёт TypeError;
движковое сообщение в исходнике НЕ наблюдается — харнес
рендерит typed-error-тег {"error": "store_original_position"}
(конвенция записана в js_origin трасс); ERR-сторона записи
наблюдает ПОСЛЕДНЕЕ состояние члена записи через обёртку
field_final (прецедент spaces.rs — хелпер общий, изменение
видимости); canCloseGlance — отрицание цепи || из четырёх
полей manager (currentBrowser — только наличие, значение НЕ
читается; onTabClose ПРОПУСКАЕТ две animating-ноги);
isValidGlanceUrl — «http» ПРЕФИКС «https» — первая нога уже
совпадает с https-URL (вторая нога избыточна, но верна
оригиналу — проба P5); isGlanceEnabledForSearch — VERBATIM-
имя pref + VERBATIM default true в шве (нога пинит
аргументы, резолв едет в результат).

Float-конвенция дома прежняя: целые f64 — JSON INT;
дробные значения несут полную точность (IEEE round-trip).

Наблюдаемое: носители — {"identity": N} или null;
handleMainCommandSet / clearContainerStyles /
removeParentBackground — void (null + ноги); canCloseGlance /
getFocusedTab / isValidGlanceUrl — bool либо носитель;
lastLinkClickData — объект-нолик (Initial — pinned-нули
camelCase-членами; Injected — opaque identity-тег); legs:
шов-порты пишут ноги в порядке (соглашение name:value);
PURE-порты — НОЛЬ ног (отсутствие и есть свидетель).
Маршрут: hand-fixture; свидетели — серии проб (P3 порядок
read/remove/write, P4 страж guard, P5 префикс http, P6
pref-имя) в doc-комментариях портов.
Целевой прогон до документов — без единого расхождения
(дисциплина b49): 1111/1111 match (2/2).

Сорок две трассы — все hand-fixture; бин 1069->1111.

## Срез 52 (INTEGRATION-78): manager_link_click_set + manager_lifecycle — слайс 4 семьи ZenGlanceManager.mjs (сеттер lastLinkClickData и первый lifecycle-кластер, кластер Q1204/Q1217/Q1218/Q1223/Q1228/Q1232)

Четвёртый слайс семьи ZenGlanceManager — сеттер lastLinkClickData
(Q1228, модуль manager_link_click_set) плюс ПЕРВЫЙ кластер
мега-модуля manager_lifecycle: пять портов (Q1204 init,
Q1217 onOverlayClick, Q1218 observe, Q1223 registerGlance,
Q1232 setAnimationState). Каноническое имя last_link_click_data
живёт В ДВУХ модулях (аудит-контракт B173/B169 — зафиксирован
в порт-доке сеттера): модуль-сеттер и модуль-геттер
manager_accessors; поле wire-реестра носит модульно-префиксное
имя (геттер-поле уже занято слайсом 3).

Все шесть портов — VOID (конвенция null-результата: JS
присваивающее выражение вычисляется в undefined — проба S5 для
сеттера; секвенсоры setup возвращают undefined по форме тела).
Сеттер НЕ несёт швов — его мутация наблюдается через обёртку
field_final (прецедент spaces.rs — хелпер общий).

Квирки записаны (НЕ починены): init — четыре приватных
setup-ноги в ФИКСИРОВАННОМ порядке setupEventListeners,
setupPreferences, setupObservers, insertIntoContextMenu
(пробы P1a/P1b — ровно четыре ноги на вызов, стражей нет);
onOverlayClick — АСИММЕТРИЯ чтений: первое читает event.target
строго РАВНЫМ overlay, второе — event.originalTarget строго
НЕ равным contentWrapper (проба P2c: клик НА обёртке даёт
false); observe — СТРОГОЕ равенство с VERBATIM-литералом
топика (проба P3d — регистрозависимо);
ПАРАМЕТР subject МЁРТВЫЙ — в теле НЕ читается (квирк
записан — смоделированный порт параметра subject НЕ несёт);
registerGlance — linkedBrowser читается у НОВОГО таба (проба
P4b — НЕ у текущего), map-set ПРЕДШЕСТВУЕТ записи
currentGlanceID (проба P4c); setAnimationState — ДВОЙНАЯ
запись одного и того же значения в обе анимационные ноги в
фиксированном порядке [animatingOpen, _animating] (пробы
P5c/P5d).

Резолв linked-browser — хост-сторона: шов получает хендл
нового таба и возвращает ВНЕДРЁННЫЙ хендл браузера (значения
внедрённые, не фабриковались и не пересчитывались).

Float-конвенция прежняя (целые f64 — JSON INT): в слайсе
только пинированные нули Initial-ячейки сеттера.

Наблюдаемое: void-порты — null + ноги; legs шов-портов пишутся
в порядке вызова (соглашение name:value); отсутствие ноги —
свидетель (страж на месте); сеттер — поле записи после
мутации (field_final-обёртка). Маршрут: hand-fixture;
свидетели — пробы P1a/P1b/P2c/P3d/P4b/P4c/P5c/P5d и
S1/S2/S4/S5 (doc-комментарии портов и js_origin трасс);
тела шести JS-портов сверены с оригиналом (read-only
оракул — диапазоны в js_origin трасс).
Прогон до документов — без единого расхождения (дисциплина
b49): 1123/1123 match (2/2).

Двенадцать трасс — все hand-fixture; бин 1111->1123.

## Срез 53 (INTEGRATION-79): manager_lifecycle — слайс 5 семьи ZenGlanceManager.mjs (кластер Q1278: секвенсоры состояний и фильтры событий, кластер Q1258/Q1268/Q1271/Q1277/Q1278)

Пятый слайс семьи ZenGlanceManager — кластер Q1278
мега-модуля manager_lifecycle: ПЯТЬ портов (Q1271
setGlanceStates, Q1268 resetGlanceState, Q1258
prepareGlanceForClosing, Q1277 onTabClose, Q1278
onFullscreenEntered). ВСЕ пять портов VOID — секвенсоры
возвращают undefined по форме тела; фильтры — event-
обработчики без резольвата (конвенция null-результата).

Квирки записаны (НЕ починены): setGlanceStates — СЕМЬ ног в
ФИКСИРОВАННОМ порядке: два parent-флага linkedBrowser
(zenModeActive затем docShellIsActive), два browser-флага
(та же пара), атрибут «zen-glance-selected» (VERBATIM attr +
VERBATIM true), делегат fillOverlay (B218 sibling shape —
хендл ТЕКУЩЕГО браузера), нога _visuallySelected на
РОДИТЕЛЬСКОМ табе (VERBATIM true) — проба P1;
resetGlanceState — ЧЕТЫРЕ ноги: снятие атрибута «glance-id»
(VERBATIM литерал), deleteGlance СТАРОГО id (значение ДО
записи), запись НОВОГО id, обнуление duringOpening
(VERBATIM false) — проба P2; ЕДИНСТВЕННАЯ форма —
множественная #resetGlanceStates (:1563, Q1274) ОТДЕЛЬНАЯ
строка очереди (НЕ этот порт); prepareGlanceForClosing —
ПЯТЬ ног: display-нога ПЕРВАЯ («Critical: This line must
not be touched» — комментарийная строка оригинала;
VERBATIM «none»), атрибуты «glance-closing» (таб) и
«fade-out» (оверлей), стиль pointerEvents (VERBATIM
«none»), делегат quickCloseGlance с VERBATIM парой опций
{justAnimateParent: true, clearID: false} — проба P3;
onTabClose — СТРОГОЕ равенство цели с родительским табом
(B217 on_end sibling shape), ворота открывают closeGlance с
VERBATIM {onTabClose: true} — пробы P4;
onFullscreenEntered — FALSY-страж браузера ПЕРВЫЙ (None —
НОЛЬ ног, равенство НЕ запускается; B215 optional-chain
shape), затем СТРОГОЕ равенство цели и делегат
fullyOpenGlance — пробы P5; оба PUBLIC-метода (без # — B117
event-handler shape; хост биндит их на :55 и :59).

Резолв linkedBrowser — хост-сторона (parent-ноги
секвенсора состояний получают хендл таба — шов резолвит
браузер внутренне).

Наблюдаемое: пять void-портов — null + ноги; legs
секвенсоров пишутся в фиксированном порядке (соглашение
name:value); у фильтров отсутствие ноги — свидетель (ворота
на месте); display-нога секвенсора закрытия ПЕРВАЯ
(порядок — свидетель). Маршрут: hand-fixture; тела пяти
JS-портов сверены с оригиналом (read-only оракул —
диапазоны в js_origin трасс).
Целевой прогон — ноль расхождений (дисциплина b49):
1131/1131 match (2/2).

Восемь трасс — все hand-fixture; бин 1123->1131.

## Срез 54 (INTEGRATION-80): manager_lifecycle — слайс 6 семьи ZenGlanceManager.mjs (кластер Q1295: наблюдательная обвязка, заполнение оверлея, пара пиннинга, подготовка к полному открытию; кластер Q1211/Q1224/Q1287/Q1288/Q1295)

Шестой слайс семьи ZenGlanceManager — кластер Q1295
мега-модуля manager_lifecycle: ПЯТЬ портов (Q1211
setupObservers, Q1224 fillOverlay, Q1287
handleZenFolderPinning, Q1288 prepareTabForFullOpen,
Q1295 handleZenFolderPinningForSplit). ЧЕТЫРЕ порта VOID —
конвенция null-результата; ЕДИНСТВЕННОЕ исключение —
fillOverlay, возвращающий три-кортеж трёх полей
(хост-сторона полей overlay/browserWrapper/contentWrapper).

Квирки записаны (НЕ починены): setupObservers — ДВЕ ноги в
фиксированном порядке: app-наблюдатель на VERBATIM-топике
«quit-application-requested» + window-слушатель «unload» с
VERBATIM-опцией {once: true} — проба P1; fillOverlay —
ТРИ closest-запроса с VERBATIM-селекторами
(«browserSidebarContainer»/«browserContainer»/
«browserStack»): присваивания БЕЗУСЛОВНЫЕ — null-ответ есть
значение (проба P2 null witness; ноги пишутся даже при всех
null); handleZenFolderPinning — OPTIONAL-цепь на ПОЛЕ
(currentParentTab): None — шов НЕ вызывается вовсе (B215
optional-chain shape), затем VERBATIM-преф
«zen.folders.owned-tabs-in-folder» + && left-to-right
короткое замыкание + pinTab ТЕКУЩЕГО таба (НЕ родителя —
инвариант пары): 1/2/3 ноги (проба P3);
prepareTabForFullOpen — ДЕВЯТЬ ног в фиксированном порядке
(проба P4): снятие «zen-glance-tab», clearContainerStyles
обёртки, «glance-id» ×2 (таб + родитель), selectedTab,
closest linkedBrowser родителя, снятие класса
«zen-glance-background», _visuallySelected false,
TabStateFlusher.flush linked-браузера ТЕКУЩЕГО таба (НЕ
родителя); handleZenFolderPinningForSplit — IDENTICAL-тело
пары пиннинга, источник цепи — ПАРАМЕТР parentTab (проба
P5; цель пиннинга остаётся ТЕКУЩИМ табом).

Резолв цепочки linkedBrowser.closest — хост-сторона (хост
внутренне резолвит родительский linkedBrowser).

Наблюдаемое: четыре void-порта — null + ноги; fillOverlay —
три-кортеж + три ноги; отсутствие ноги — свидетель
(короткое замыкание ворот). Маршрут: hand-fixture; тела
пяти JS-портов сверены с оригиналом (read-only оракул —
диапазоны в js_origin трасс). Целевой прогон — ноль
расхождений (дисциплина b49): 1142/1142 match (2/2).

Одиннадцать трасс — все hand-fixture; бин 1131->1142.

## Срез 55 (INTEGRATION-81): manager_lifecycle — слайс 7 семьи ZenGlanceManager.mjs (кластер B221: ленивый преф, конфигуратор нового таба, настройка элементов glance, делегат открытия таба, финиш открытия; кластер Q1210/Q1222/Q1270/Q1284/Q1285)

Седьмой слайс семьи ZenGlanceManager — кластер B221
мега-модуля manager_lifecycle: ПЯТЬ портов (Q1210
setupPreferences, Q1222 configureNewTab, Q1270
configureGlanceElements, Q1284 openGlanceForTab, Q1285
finishOpeningGlance). ВСЕ пять портов VOID — конвенция
null-результата.

Квирки записаны (НЕ починены): setupPreferences — ОДНА нога,
несущая все четыре аргумента шва (проба P1):
defineLazyPreferenceGetter с ТРЕМЯ VERBATIM-литералами
(имя константы «SHOULD_OPEN_EXTERNAL_TABS_IN_GLANCE» + путь
префа «zen.glance.open-essential-external-links» + дефолт
false); configureNewTab — 6/7 ног (проба P2): страж
hasAttribute «zenDefaultUserContextId» ПЕРВЫЙ (условная
установка; в ячейке absent нога отсутствует — свидетель),
затем querySelector «.tab-content» + appendChild +
setAttribute-трио; значения — СТРОКИ («true» и decimal id);
configureGlanceElements — ШЕСТЬ ног в фиксированном порядке
(проба P3): closest «.browserSidebarContainer» + class add
«zen-glance-background» + remove «zen-glance-overlay» + add
«deck-selected» (контейнер) + add «deck-selected» (оверлей),
add «zen-glance-overlay» (оверлей) — все VERBATIM;
openGlanceForTab — ОДНА нога (проба P4): делегат openGlance
в VERBATIM-форме {url: undefined} — None-url едет в ногу
текстом как null; квирк комментария об отсутствии
triggeringPrincipal записан (пересказ, не цитата);
finishOpeningGlance — СЕМЬ ног в фиксированном порядке
(проба P5): _invalidateCachedTabs + updateTabsContainers +
снятие «zen-glance-overlay» + clearContainerStyles +
animatingFullOpen false + closeGlance с VERBATIM-парой
{noAnimation: true, skipPermitUnload: true} + deleteGlance
ТЕКУЩЕГО id; чтение поля currentGlanceID — хост value flow,
наблюдаемой ноги НЕТ.

Резолв цепочек querySelector/linkedBrowser — хост-сторона
(хост резолвит цепи внутренне).

Наблюдаемое: все пять портов void — null + ноги; отсутствие
ноги — свидетель (страж остаётся закрытым). Маршрут:
hand-fixture; тела пяти JS-портов сверены с оригиналом
(read-only оракул — диапазоны в js_origin трасс).
Целевой прогон без расхождений (дисциплина b49):
1148/1148 match (2/2).

Шесть трасс — все hand-fixture; бин 1142->1148.

## Срез 56 (INTEGRATION-82): manager_lifecycle — слайс 8 семьи ZenGlanceManager.mjs (B222: фабрика превью, парные стражи, клонер оверлея, билдер опций таба; кластер Q1238/Q1239/Q1265/Q1225/Q1221)

Восьмой слайс той же семьи: кластер B222 мега-модуля
manager_lifecycle несёт ПЯТЬ портов (Q1238
createGlancePreviewElement, Q1239 handleElementPreview,
Q1265 addElementPreview, Q1225 createNewOverlayButtons,
Q1221 createTabOptions). ВСЕ пять портов НЕ-void — хендлы
едут в результатах (PARENT / IMAGE / CONTAINER / кортеж).

Квирки записаны (НЕ починены): фабрика превью — ПЯТЬ ног
(проба P1): createXULElement «image» + setAttribute «src» +
createElement «div» + classAdd «zen-glance-element-preview»,
затем appendChild — все VERBATIM; квирк eslint no-shadow
(затенение parent) НЕ наблюдаем — FINDINGS;
handleElementPreview — ДВЕ ячейки (проба P2): страж
!elementData ПЕРВЫЙ (absent → null + НОЛЬ ног — отсутствие
и есть свидетель), затем фабрика-делегат + prepend +
map-set elementImageData (три ноги на present-пути);
addElementPreview — JS-TRUTHINESS страж (falsy-углы
null/undefined/""/0 → None на хост-стороне — НОЛЬ ног;
урок truthiness B218) + ДВЕ ноги; БЕЗ map set — ПАРНОЕ
РАЗЛИЧИЕ против handleElementPreview (FINDINGS);
createNewOverlayButtons — ЧЕТЫРЕ ноги (проба P4):
getElementById «zen-glance-sidebar-template» +
querySelector «.zen-glance-sidebar-container» +
importNode deep=true + style.opacity 0 (f64-ноль
рендерится как «0»); createTabOptions — ОДНА нога (проба
P5): getAttribute «usercontextid» + || fallback в ПУСТУЮ
СТРОКУ (литерал принадлежит порту) + восемь-полевой
кортеж в JS-порядке полей (все литералы port-owned;
triggeringPrincipal — хост value flow).

Резолв цепей template.content и glances-map — на
хост-стороне (цепи резолвятся внутри хоста).

Наблюдаемое: хендлы в результатах; zero-leg стражи —
свидетели. Маршрут: hand-fixture; восемь JS-трасс выверены
против оригинала (оракул read-only — диапазоны едут в
js_origin трасс). Целевой прогон без расхождений
(дисциплина b49): 1156/1156 match (2/2).

Восемь трасс — все hand-fixture; бин 1148->1156.

## Срез 57 (INTEGRATION-83): manager_lifecycle — слайс 9 семьи ZenGlanceManager.mjs (B223: обвязка листнеров, страж выгрузки, допуск загрузки, подготовка анимации, позиционирование; Q1205/Q1219/Q1230/Q1234/Q1236)

Девятый слайс доводит мега-модуль manager_lifecycle
кластером B223: ПЯТЬ портов (Q1205 setupEventListeners,
Q1219 onUnload, Q1230 isGlanceLoadAllowed, Q1234
prepareGlanceAnimation, Q1236 setupGlancePositioning).
ЧЕТЫРЕ void-порта + ОДИН BOOL-результат (страж допуска
загрузки).

Квирки записаны (НЕ починены): setupEventListeners — ПЯТЬ
ног (проба P1): три window-листнера VERBATIM (двоеточие
внутри «MozDOMFullscreen:Entered» — часть литерала) +
getElementById «tabbrowser-tabpanels» + document-
листнер «click»; onUnload — страж OPTIONAL-цепочки
(проба P2, три ячейки): «unload» → removeObserver
«quit-application-requested» + clear-пара glances (две
ноги); иначе — цикл removeTab с VERBATIM {animate:
false}; событие None → ветка иначе; пустые glances → НОЛЬ
ног (свидетель); квирки комментариев (отменяемый quit-
запрос; vetoed close) — пересказ, не цитата; метод
PUBLIC; isGlanceLoadAllowed — BOOL (проба P3, три
ячейки): страж url (None/пустая строка → false + НОЛЬ
ног); principal 0 — falsy (урок truthiness B218); шов
checkLoadURIStrWithPrincipal Ok → true / Err → false (одна
нога); квирк деструктуризации data ?? {} — None-отображение
хоста (FINDINGS); prepareGlanceAnimation — ПЯТЬ ног (проба
P4): quickOpenGlance + фабрика-делегат + appendChild +
animateOverlayButtons + setupGlancePositioning;
setupGlancePositioning — ЧЕТЫРЕ ноги с f64-арифметикой
(проба P5): top = clientY + height/2 и left = clientX +
width/2 (IEEE 754-зеркало Number-операций JS) + снятие
«fade-out» + установка «animate» true + storeOriginalPosition
(вычисленная пара + сырые размеры в тексте ноги) +
overflow «visible»; квирк eslint no-shadow — FINDINGS.

Резолв цепей window/document и glances-map — хост-сторона.

Наблюдаемое — четыре void-порта (null + ноги), BOOL едет
результатом стража; zero-leg стражи — свидетели.
Маршрут: hand-fixture; тела JS сверены с оригиналом
(оракул read-only — диапазоны: :54-62, :320-332, :521-534,
:640-647, :678-689 в js_origin трасс). Целевой прогон без
расхождений (дисциплина b49): 1165/1165 match (2/2).

Девять трасс — все hand-fixture; бин 1156->1165.

## Срез 58 (INTEGRATION-84): manager_lifecycle — десятый слайс семьи ZenGlanceManager.mjs (B224: конвертер bitmap в URL, делитель glances, быстрый открыватель, открыватель по смене адреса, предикат таба; Q1260/Q1261/Q1269/Q1275/Q1282)

Десятый слайс закрывает кластер B224 мега-модуля
manager_lifecycle: ПЯТЬ портов (Q1260 imageBitmapToObjectURL,
Q1261 deleteGlance, Q1269 quickOpenGlance, Q1275
onLocationChangeOpenGlance, Q1282 shouldOpenTabInGlance) —
ТРИ void-порта + один URL-хендл + один BOOL-результат
(итого три домена результата: null, хендл, Bool).

Квирки записаны (НЕ починены): imageBitmapToObjectURL —
ШЕСТЬ ног (проба P1): OffscreenCanvas(width, height) +
getContext «2d» + drawImage(bitmap, 0, 0) VERBATIM +
ORDERED-шов await convertToBlob {type: «image/png»}
(sync-порт; хост заводит реальный await) + closeImageBitmap
ПОСЛЕ await (ORDER-квирк) + URL.createObjectURL —
результат — URL-хендл; deleteGlance — страж !entry ПЕРВЫЙ
(absent → НОЛЬ ног + null; проба P2 две ячейки) + glances
delete + ??-цепочка elementData/elementImageData (хост
резолвит) + typeof-string страж (хост отображает
нестроковый угол в None) + URL.revokeObjectURL — 1/2 ноги;
quickOpenGlance — страж !currentBrowser || duringOpening
(0 ног; во время открытия угол ведёт СЕБЯ ТАК ЖЕ —
записано) + флаг-пара с IMPORTANT-порядком (состояния
glance ДО configure элемента — зависимость задокументирована
в комментарии оригинала, пересказ, не цитата — FINDINGS) +
сброс флага — 4 ноги на пропуск-пути; метод PUBLIC;
onLocationChangeOpenGlance — страж !animatingOpen (0 ног) +
делегат quickOpenGlance + OPTIONAL-цепочка prevTab (None →
внутренние ноги SKIPPED — одноногий угол записан в
js_origin) + docShellIsActive false VERBATIM + closest
«.browserSidebarContainer» + class_remove «deck-selected» —
1/4 ноги; shouldOpenTabInGlance — BOOL (проба P5, четыре
ячейки): шесть конъюнктов && — ведущие truthy-проверки
(host value flow, БЕЗ ног) + нога hasAttribute «glance-id» +
значение lazy-pref B221 (host flow, БЕЗ ноги) + optional
цепочка linkedBrowser (хост отображает None) + нога
tabDomainsDiffer — 0/1/2 ноги с short-circuit; результат —
последний конъюнкт; метод PUBLIC.

Хост-сторона: ключ контейнера closest_sidebar_result
ОПЦИОНАЛЕН в wire (guard-ячейка его не несёт — прецедент
b82; первый целевой прогон упал на безусловном чтении —
дефект харнесса, НЕ дивергенция трасс; повторный прогон
чист).

Наблюдаемое: URL-хендл едет результатом конвертера; BOOL —
результатом предиката; три void-порта несут null + ноги;
zero-leg стражи — свидетели. Маршрут: hand-fixture; тела JS
сверены с оригиналом (оракул read-only — диапазоны:
:1237-1248, :1250-1260, :1464-1476, :1603-1613, :1761-1774
в js_origin трасс). Целевой прогон после правки wire —
дивергенций ноль (дисциплина b49): 1176/1176 match (2/2).

Трасс одиннадцать, все hand-fixture; бин 1165->1176.

## Срез 59 (INTEGRATION-85): manager_lifecycle — B225 кластер create/animate/predicate мега-модуля (фабрика detached-хоста, создатель таба, аниматор сайдбара, закрывающие данные, предикат клавиши активации; Q1207/Q1220/Q1259/Q1264/Q1291)

Одиннадцатый слайс закрывает кластер B225 мега-модуля
manager_lifecycle: ПЯТЬ портов (Q1207 createDetachedHost,
Q1220 createBrowserElement, Q1259 animateSidebarButtons,
Q1264 createClosingDataFromOriginalPosition, Q1291
isActivationKeyPressed) — два хендла результата + один
void-порт + f64-4ка + BOOL (итого пять доменов результата).

Квирки записаны (НЕ починены): createDetachedHost — ПЯТЬ ног
(проба P1): parseXULToFragment — VERBATIM-шаблон порт
собственный (константа ZEN_GLANCE_DETACHED_XUL; чтение
.firstElementChild — хост-сторона) + querySelector
«zen-glance-detached-backdrop» + addEventListener «click»
(лямбда closeDetachedGlance — хост-провод, sibling B224) +
getElementById «zen-main-app-wrapper» + appendChild(host);
результат — хендл хоста; createBrowserElement — ??-ветка
(проба P2, две ячейки): createTabOptions (делегат B222) +
generateUuidv4 + _selected = true VERBATIM + ??-ветка —
existingTab коротко замыкает ДВЕ ноги newURI/addTab (6 ног;
отсутствие — свидетель), None ведёт new_uri + add_tab (8
ног) + configureNewTab (делегат B221) + registerGlance +
gBrowser.selectedTab = newTab; результат — currentBrowser
(хост-инъекция); animateSidebarButtons — TRUTHINESS-страж
(None → НОЛЬ ног — урок B218; проба P3) + pointerEvents
«none» VERBATIM + animateSpring VERBATIM-квинтуплет
(кейфрейм {opacity: [1, 0]} + опции {duration: 120, bounce:
0.25, fill: «forwards»}) + .then (тело remove() —
хост-провод асинхронно — FINDINGS-квирк) — 0/3 ноги; void;
createClosingDataFromOriginalPosition — PURE f64, НОЛЬ ног
(проба P4): зеркало TRUTHINESS parseFloat(x) || 0 (0/-0/NaN
→ 0; угол NaN — хост-сторона — FINDINGS) + clientX = left -
width / 2 + clientY = top - height / 2 + кортеж в JS-порядке
полей; isActivationKeyPressed — PURE bool, НОЛЬ ног (проба
P5, четыре ячейки): платформенный ternary «macosx» → «meta»
/ иначе «ctrl» VERBATIM + split(+)/trim/toLowerCase +
подстановка «accel» + дедуп Set insertion-order + валидация
модификаторов (нелегальный → false) + every-match (угол
loose-equality undefined — хост-сторона — FINDINGS).

Хост-сторона: ключи resolved_uri/added_tab (создатель таба)
и spring_promise (аниматор) читаются wire через spec.call.get
— ячейки стража/повтора их не несут (урок b84 применён с
начала — прогон чист с первого запуска).

Наблюдаемое: два хендла едут результатом (хендл хоста +
currentBrowser); void несёт null + ноги; f64-4ка и BOOL —
результаты; zero-leg стражи и PURE-порта — свидетели.
Маршрут — hand-fixture; JS-тела сверены с оригиналом
(оракул read-only — диапазоны: :73-87, :343-358, :1222-1235,
:1338-1352, :1963-1976 в js_origin трасс). Целевой прогон
дивергенций не принёс (дисциплина b49): 1187/1187 match (2/2).

Одиннадцать трасс, все hand-fixture; бин 1176->1187.

## Срез 60 (INTEGRATION-86): семья ZenGlanceManager.mjs слайс 12 — manager_lifecycle, B226 command/finalizer кластер мега-модуля (вставщик контекстного меню, финишёр открытия, таймаут подтверждения, открыватель закладки, данные закладки; Q1212/Q1251/Q1256/Q1290/Q1292)

Двенадцатый слайс закрывает кластер B226 мега-модуля
manager_lifecycle: ПЯТЬ портов (Q1212 insertIntoContextMenu,
Q1251 finalizeGlanceOpening, Q1256 handleConfirmationTimeout,
Q1290 openGlanceForBookmark, Q1292
createGlanceDataFromBookmark) — ТРИ void + BOOL-результат +
6-поле кортеж (итого пять доменов результата).

Квирки записаны (НЕ починены): insertIntoContextMenu — СЕМЬ
ног (проба P1): createXULElement «menuitem» + ТРИ
setAttribute-пары VERBATIM («id» / «context-
zenOpenLinkInGlance»; «hidden» / «true» СТРОКА; «data-l10n-
id» / «zen-open-link-in-glance») + addEventListener
«command» (openGlance-лямбда хост-провод) + getElementById
«context-sep-open» + insertAdjacentElement «beforebegin»;
void; finalizeGlanceOpening — страж TRUTHINESS imageData
(None → remove нога SKIPPED — 9 ног; Some — 10; проба P2,
две ячейки) + style/attribute BATCH (комментарий-квирк:
записи идут вместе — пересказ — FINDINGS) +
_invalidateCachedTabs + setAnimationState(false) (делегат
B223) + dispatchEvent «GlanceOpen» bubbles true + resolve;
параметр browserElement МЁРТВ в JS-теле (FINDINGS — не
чинить); void; handleConfirmationTimeout — страж из ЧЕТЫРЁХ
условий (любой false → НОЛЬ ног + false; угол «existing
timeout blocks» — отдельная ячейка) + querySelector
«zen-glance-sidebar-close» + setAttribute «waitconfirmation»
true + setTimeout 3000 (лямбда + field-write хост-провод
асинхронно — FINDINGS) — 0/3 ноги; BOOL (проба P3, три
ячейки); openGlanceForBookmark — getStringPref VERBATIM-
пара («zen.glance.activation-method» / «shift») + страж-
делегат isActivationKeyPressed (B225!) false → ранний
возврат (2 ноги); true → preventDefault + stopPropagation +
createGlanceDataFromBookmark (sibling-делегат B226) +
openGlance (NS-sibling) — 2/6 ноги; void; метод PUBLIC
(проба P4); createGlanceDataFromBookmark —
getBoundsWithoutFlushing пара (seam возвращает 4-ку; FnMut
— два вызова) + NEGATIVE-NUMBER-арифметика (комментарий-
квирк — FINDINGS — не чинить) + getSystemPrincipal — ТРИ
ноги; результат — 6-поле кортеж (url, clientX = left,
clientY = top, width, height, triggeringPrincipal —
JS-порядок полей; проба P5 — отрицательная ячейка).

Хост-сторона: ключи cancel_button (таймаут) и glance_data
(открыватель закладки) читаются wire через get().map —
ячейки стража их не несут (урок b84 применён с начала);
4-ки границ подаются шву в JS-порядке вызовов (сначала
target).

Наблюдаемое — три void несут null + ноги; BOOL — результат
стража; кортеж 6 полей — результат; zero-leg стражи —
свидетели. Маршрут — hand-fixture; тела JS-функций вычитаны
из оригинала (оракул остаётся read-only; диапазоны:
:222-238, :1030-1047, :1150-1168, :1939-1954,
:1984-2002 зафиксированы в js_origin трасс). Целевой прогон —
дивергенций ноль (дисциплина b49): 1196/1196 match (2/2).

Девять трасс, все hand-fixture; бин 1187->1196.

## Срез 61 (INTEGRATION-87): семья ZenGlanceManager.mjs слайс 13 — manager_lifecycle, кластер B227 animate (аниматор оверлей-кнопок, аниматор родительского фона, аниматор закрытия, аниматор закрытия фона; Q1226/Q1235/Q1257/Q1262)

Тринадцатый слайс закрывает кластер B227 мега-модуля
manager_lifecycle: ЧЕТЫРЕ порта (Q1226 animateOverlayButtons,
Q1235 animateParentBackground, Q1257 animateGlanceClosing,
Q1262 animateParentBackgroundClose) — ТРИ void + результат
Option<u64>.

Квирки записаны (НЕ починены): animateOverlayButtons —
xOffset платформенный тернар (+20 / -20 VERBATIM — проба
P1, две ячейки) + animateSpring-квадруплет ({opacity: [0, 1]}
и {x: [xOffset, 0]} и опции {duration: 200, delay: поле -
200} — литералы порт-собственные, шов несёт их аргументами) и
регистрация .then (тело opacity-reset хост-провод асинхронно
— FINDINGS) — ДВЕ ноги; void; animateParentBackground —
closest «.browserSidebarContainer» (VERBATIM-класс) +
transform scale-шаблон (порт-собственная константа 0.97 —
строка «scale(0.97)», прецедент B225) + opacity 0.3 +
animateSpring-пружина ТРИ Пары ({scaleX: [1, 0.97]} и
{scaleY: [1, 0.97]} и {opacity: [1, 0.3]} + опции
{duration: #openingVisualDuration, bounce: 0.2}) — ЧЕТЫРЕ
ноги (проба P2); void; animateGlanceClosing — страж
closingGlance (true → НОЛЬ ног + None) + ДВЕ записи полей +
moveTabAfter + ветка openTab (onTabClose && tabs.length === 1
— STRICT — ЧЕТЫРЕ ноги + None) + ТРИ делегации
(prepareGlanceForClosing sibling B223-очереди,
animateSidebarButtons порт B225, animateParentBackgroundClose
sibling B227) + возврат executeClosingAnimation — 0/4/7 ног
(проба P3, три ячейки); результат Option<u64> (None → null);
animateParentBackgroundClose — animateSpring ПЕРЕВЕРНУТЫЕ
пары ({scaleX: [0.97, 1]} и {scaleY: [0.97, 1]} и
{opacity: [0.3, 1]} + опции {duration: поле / 1.5} — деление
в порту, IEEE 754) + регистрация .then (тело
clearContainerStyles хост-провод асинхронно — FINDINGS) +
browserWrapper.style.opacity = 1 ПОСЛЕДНИМ (синхронная запись
идёт до then-колбэка — FINDINGS-квирк) — ТРИ ноги (проба
P4); void. Порт-собственные константы:
ZEN_GLANCE_BACKGROUND_SCALE = 0.97 (:9) и ZEN_GLANCE_OPEN_BOUNCE
= 0.2 (:10) — VERBATIM (прецедент B225).

Хост-сторона: 4-ки ключей и хендлы инъектируются; ячейки
стража несут полный набор ключей (wire читает жадно).

Наблюдаемое — три void несут null и ноги; Option<u64> —
результат (ячейки стража и ветки — null, ячейка прохода —
хендл промиса); zero-leg страж — свидетель. Маршрут —
hand-fixture; JS-тела вычитаны из оригинала (оракул
read-only; диапазоны: :447-465, :652-670, :1178-1203,
:1267-1285 и константы :9-10 зафиксированы в js_origin
трасс). Целевой прогон — расхождений ноль (дисциплина
b49): 1203/1203 match (2/2).

Семь трасс, все hand-fixture; бин 1196->1203.

## Срез 62 (INTEGRATION-88): семья ZenGlanceManager.mjs слайс 14 — manager_lifecycle, кластер B228 close-flow/tab-close/domains/full-open (быстрый закрывальник, менеджер закрытия таба, предикат доменов, аниматор полного открытия; Q1272/Q1279/Q1280/Q1289)

Четырнадцатый слайс закрывает кластер B228 мега-модуля
manager_lifecycle: ЧЕТЫРЕ порта (Q1272 quickCloseGlance, Q1279
manageTabClose, Q1280 tabDomainsDiffer, Q1289 animateFullOpen)
— ДВА void + ДВА bool-результата.

Квирки записаны (НЕ починены): quickCloseGlance — closest-нога
по VERBATIM-классу «.browserSidebarContainer» + БЕДУСЛОВНАЯ
делегация removeParentBackground (страж parentHasBrowser
внутри B225 DONE порта — bool едет аргументом ноги) +
двухусловный страж (!justAnimateParent && overlay TRUTHINESS →
делегация resetGlanceStates из ЧЕТЫРЁХ аргументов) +
условная запись currentGlanceID в null — 2/3/4 ноги (проба
P1, три ячейки); void; дефолты деструктуризации JS
(true/true/false/true) резолвятся хостом — порт принимает
готовые bool. manageTabClose — страж АТРИБУТА «glance-id»
(отсутствует → 1 нога + false) + нога getAttribute + запись
поля currentGlanceID + СТРОГОЕ сравнение !== + страж
ignoreClose (запись + СБРОС + false) + делегация closeGlance
VERBATIM ({onTabClose: true, setNewID: isDifferent ? oldGlanceID
: null} — тернар в порту) + возврат !isDifferent — 1/4/4 ноги
(проба P2, четыре ячейки); bool; запись поля и чтение поля —
хост-параметры. tabDomainsDiffer — страж TRUTHINESS !tab1 (→
true, НОЛЬ ног) + префикс startsWith «about:» (→ true, НОЛЬ
ног — чистый порт) + страж-делегация isValidGlanceUrl (→
false, 1 нога) + нога Services.io.newURI(url1).host + СТРОГОЕ
сравнение !== хостов — 0/1/2 ноги (проба P3, четыре ячейки);
bool; отображение try/catch → true хост-провод (порт не может
наблюдать броски — FINDINGS-квирк). animateFullOpen — ДВЕ
РАНО стилистические записи (ширина и высота «100%» —
комментарий-квирк о предотвращении мерцания) + ORDERED-шов
elementAnimate (VERBATIM-тройка [1, 1.005, 1] + пара опций
{duration: 250, easing: «ease-in-out»} — шов несёт литералы
аргументами) + ЧЕТЫРЕ сброса стилей (пустая строка) +
делегация deactivateCurrentSplitView {removeDeckSelected:
true} — ВОСЕМЬ ног (проба P4); void; async-обёртка промиса —
хост-сторона.

Хост-сторона: ключи читаются жадно — ячейки несут полный
набор (прецедент b87); ячейка overlay несёт null для стража
TRUTHINESS; ответы валидности и разобранный хост
инъектируются (порт не может наблюдать броски и парсинг URI).

Наблюдаемое — два void несут null + ноги; два bool —
результат (ячейки стражей — false/true по пробам); zero-leg
стражи (таб отсутствует, префикс about) — свидетели.
Маршрут: hand-fixture; JS-тела прочитаны из оригинала
(оракул read-only; диапазоны: :1516-1541, :1685-1707,
:1716-1738, :1911-1932 закреплены в js_origin трасс).
Целевой прогон: расхождение нулевое (дисциплина b49) —
1215/1215 match (2/2).

Двенадцать трасс, все hand-fixture; бин 1203->1215.

## Срез 63 (INTEGRATION-89): семья ZenGlanceManager.mjs слайс 15 — manager_lifecycle, кластер B229 opening-executor + preview-data (аниматор открытия гланса, экстрактор данных предпросмотра элемента; Q1233/Q1227)

Пятнадцатый слайс закрывает кластер B229 мега-модуля
manager_lifecycle: ДВА порта (Q1233 animateGlanceOpening, Q1227
getElementPreviewData) — void + u64-результат (URL-хендл).

Квирки записаны (НЕ починены): animateGlanceOpening —
prepareGlanceAnimation-нога ДО промиса (sync; quickOpenGlance,
overlay-кнопки и positioning ВНУТРИ B213 DONE-порта) +
async-executor тело (хост навешивает реальный промис —
FIXME(cheffy) комментарий-квирк: колбэк ОБЯЗАН быть async) +
onLocationChange (gZenViewSplitter делегация — pinned-tabs
комментарий-квирк) + NUMERIC TRUTHINESS страж (data.width &&
data.height — 0 falsy, NaN TRUTHY — f64 != 0.0 зеркало;
урок B218/B225) с записью contentWrapper opacity = 0
(opacity-animation guarantee комментарий-квирк) +
getElementPreviewData ORDERED await швом + Map-get
(#glances.get(#currentGlanceID)) + запись поля elementData +
делегация executeGlanceAnimation с resolve-хендлом — 5/7
ноги (проба P1, две ячейки); void; getElementPreviewData —
getBoundingClientRect-нога (цепь gBrowser.tabpanels — rect
scroll-relative — комментарий-квирк) + in-port IEEE 754
арифметика (clientX / zoomLevel + rect.left; clientY /
zoomLevel + rect.top; width / zoomLevel; height / zoomLevel),
и DOMRect конструктор-шов, scale-произведение (zoomLevel *
devicePixelRatio — «|| 1» fallback host-side) + drawSnapshot
ПЕРВЫЙ ORDERED await («transparent» VERBATIM; undefined 4-й
аргумент host-side) + imageBitmapToObjectURL ВТОРОЙ ORDERED
await (B224 DONE-sibling делегация) + возврат URL-хендла —
4 ноги (проба P2, две ячейки: zoom 2.0 и zoom 1.0 —
IEEE-точно); u64-результат; zoomLevel + devicePixelRatio
host-resolved (цепь fullZoom || 1).

Wire читает ключи жадно — каждая ячейка несёт полный набор
(прецедент b87/b88); хендлы preview-data / glances-entry /
rect / bitmap / url и пара (rect_left, rect_top) —
инъекция.

Наблюдаемое — void несёт null + ноги; u64 — результат
(URL-хендл); zero-guard ячейка — свидетель стража (5 ног;
исходный elementData едет в запись поля). Пробы P1-P2
закреплены в доках портов и js_origin трасс. JS-тела
прочитаны в оригинале (оракул read-only; диапазоны: :614-633,
:474-495). Прогон целевой — без дивергенций (дисциплина
b49): 1219/1219 match (2/2).

Четыре трассы, все hand-fixture; бин 1215->1219.

## Срез 64 (INTEGRATION-90): семья ZenGlanceManager.mjs слайс 16 — manager_lifecycle, кластер B230 closing-finalizer + states-reset + split + search-open (финализатор закрытия гланса, сброс состояний, сплиттер, лаунчер поиска; Q1266/Q1274/Q1294/Q1301)

Шестнадцатый слайс закрывает кластер B230 мега-модуля
manager_lifecycle: ЧЕТЫРЕ порта (Q1266 finalizeGlanceClosing,
Q1274 resetGlanceStates, Q1294 splitGlance, Q1301
openGlanceForSearch) — все void (null-результат + ноги).

Квирки записаны (НЕ починены): finalizeGlanceClosing —
DUPLICATE «animate» removal (строка ноги едет ДВАЖДЫ —
browserWrapper снимает «animate» до стража и после
overlay-ног) + GUARD corner (отсутствующий parent-tab:
запись closingGlance=false + ранний возврат — 2 ноги) +
quickCloseGlance {clearID: false} VERBATIM (B228
DONE-sibling делегация) + quickOpenGlance за STRING
TRUTHINESS стражем (currentGlanceID — null или «» falsy);
resetGlanceStates — SHORT-CIRCUIT guard 1 (нога
has_attribute едет ТОЛЬКО при parentHasBrowser —
«split-view» VERBATIM) + UNCONDITIONAL zenModeActive
запись currentBrowser + closeCurrentTab THREE-write блок;
splitGlance — AWAIT fullyOpenGlance {forSplit: true}
ORDERED шов (B224 паттерн — порт sync, хост навешивает
реальный await) + ДВА in-port ternary (обмен порядка табов +
индекс 0/1 + «vsep» VERBATIM) + optional-chaining
closest «.browserSidebarContainer» + !gReduceMotion &&
container страж; openGlanceForSearch — IN-PORT fallback
арифметика (_lastClickPosition || пара /2 — IEEE 754
точно; хранёная позиция едет вербатим) + литералы,
принадлежащие порту (url undefined — None «null» форма
ноги; width 0; height 0 — FINDINGS квирк; principal
host-resolved).

Ключи call-спека читаются жадно — полный набор во всех
ячейках (прецедент b87/b88/b89); хендлы табов, браузеров и
контейнеров, квадратет границ и пара последней клика —
инъекция из трассы.

Наблюдаемое — void несёт null + ноги в фиксированном
порядке; ячейки с малым числом ног (GUARD corner — 2,
EMPTY-STRING — 0) — свидетели стражей. Пробы P1-P4
закреплены: доки портов + js_origin трасс. Тела
JS-методов сверены с оригиналом (оракул read-only;
диапазоны: :1375-1402, :1563-1596, :2017-2043,
:2165-2186). Целевой прогон — ноль дивергенций
(дисциплина b49): 1234/1234 match (2/2).

Пятнадцать трасс, все hand-fixture; бин 1219->1234.

## Срез 65 (INTEGRATION-91): семья ZenGlanceManager.mjs слайс 17 — ЗАКРЫТИЕ семьи: порт close_glance Q1253 (единственный pub fn вне кластерных маркеров; покрытие 84/84)

Семнадцатый слайс закрывает семью ZenGlanceManager.mjs
полностью: порт closeGlance (Rust-зеркало
manager_lifecycle.rs :2568, размер 39; JS-тело
:1071-1115). Результат — Option<u64> (promise-хендл
закрывающей анимации; None = JS undefined), НЕ void.

Квирки записаны (НЕ починены): THREE-GUARD cascade —
любой страж (canCloseGlance -> checkPermitUnload под
стражем skipPermitUnload -> handleConfirmationTimeout)
уводит управление до removeAttribute-ноги;
HOST-RESOLVED OPTIONAL CHAIN (параметр
browserSidebarContainer — два уровня ?. неразличимы в
сигнатуре; null-контейнер едет вербатим в
clearContainerStyles — TypeError-путь FINDINGS);
quickCloseGlance {closeCurrentTab: false} — литерал
принадлежит порту; строки «has-finished-animation» и
«animate» VERBATIM.

Восемь ячеек (пробы H2-H8; 38 ног суммарно): guard-1 —
1 нога; guard-2 — 2; skip-permitUnload SHORT-CIRCUIT
(нога check не едет — && цепь) плюс guard-3 — 3; полный
проход стражей — 4; IMMEDIATE-ветка noAnimation — 7 ног
(Some и null-контейнер); animated-делегация — 7 ног
(promise-хендл Some и undefined None). Ключей 12 на
ячейку — чтение жадное.

Свидетели стражей закреплены в доках порта и в js_origin
трасс. JS-тело сверено с оригиналом (оракул read-only).
Целевой прогон: 1242/1242 match (2/2) — первая попытка
чиста.

Восемь трасс, hand-fixture; бин 1234->1242. Покрытие
семьи: 84 pub fn из 84 — ZenGlanceManager закрыт
полностью; двенадцать семейных позиций остаются на слой
5 (очередь не тронута).

## Срез 66 (INTEGRATION-92): семья ZenSpacesSync слайс 1 — canonical/digest кластер ZenSpacesSyncModel (Q2942 syncableIconUrl + Q2943 sortedClone + Q2944 canonicalJSON + Q2945 recordDigest)

Первый слайс семьи ZenSpacesSync: ЧЕТЫРЕ pure-порта
(результаты String и Value — НЕ void) в форме ноль ног
(результат-only сравнение; пустой vec ног едет в compare).
Wire-кодинг — НОВЫЙ файл wirings/sync.rs (первый
sync-wiring — один файл на семью); четыре dispatch-арма
(422 named; серийный счётчик 421). Семья ОТКРЫТА.

Записаны квирки (НЕ починены): syncableIconUrl — простой
split по «url=» вместо URLSearchParams (percent-decoding
НЕ портирован — документированное упрощение; unencoded
вход совпадает на обеих сторонах) + LOCAL_ICON_PROTOCOLS
(data:, chrome:, about:, resource:) VERBATIM;
sortedClone — null-лист (страж value && typeof исключает
null из object-ветки — проба C4) + порядок массива
(проба C6) + undefined-домен host-resolved (Null едет —
проба C5); canonicalJSON — порядок ключей НАБЛЮДАЕМ
через строку (compact-форма serde совпадает с JS для
ASCII/integer-доменов) + QUIRK integer-like keys
(заметка C14(4)): Rust BTreeMap сортирует байты
лексикографически («10» < «2»), а JS-движок приводит
integer-like ключи к numeric-порядку при stringify —
дивергенция ЗАПИСАНА, трасса пинит RUST-значение;
recordDigest — SHA-256 + base64 STANDARD (JS-сторона
nsICryptoHash — тот же алгоритм; expected сверен
hashlib-кросс-чеком).

Семнадцать ячеек (5 icon + 4 clone + 5 canonical + 3
digest); бин 1242->1259. Целевой прогон: 1259/1259
match (2/2) — чист с первого запуска. JS-тела сверены
с оригиналом (диапазон :83-164; оракул read-only).
Свидетели — пробы C4/C5/C6 — закреплены в доках портов
и js_origin трасс. Маршрут: hand-fixture.

## Срез 67 (INTEGRATION-93): семья ZenSpacesSync слайс 2 — closure-шов кластер B333 ZenSpacesSyncModel (Q2941 syncLog + Q2946 currentStamp + Q2947 appliedStampNow + Q2977 sidebarReady)

Второй слайс семьи ZenSpacesSync: кластер B333 — ЧЕТЫРЕ
closure-шов порта (sortedClone Q2943 — пятый член кластера —
ЗАКРЫТ слайсом 1). Форма: resolved-факт входит через
call-поле трассы (чтение жадное); срабатывания швов едут
ногами — «resolve» (свидетель EXACTLY-ONCE срабатывания),
«clear» (свидетель Map-очистки skew-окна), «gen:<value>»
(письмо gen — written-state конвенция, ПОСЛЕ clear-ноги —
порядок :176-177). Wire-кодинг — в продолжение
wirings/sync.rs (файл семьи — один); новые dispatch-арма:
четыре (426 named; серийный счётчик 425). Семья ОТКРЫТА
(остаток 47 портов).

Записаны квирки (НЕ починены): syncLog — FFI-гейт
lazy.syncDebug host-resolved + VERBATIM «ZenSpacesSync: »
префикс (format! placeholder потребляет только message —
скобки/кавыки literal payload) + rest-args едут host-side в
шве лога; гейт short-circuit'ит ДО лога (L2) + пустое
message держит хвостовой пробел (L3) + unicode без
transform (L5) + формат-спецсимволы literal (L6);
currentStamp — цепь lazy.ZenSessionStore host-resolved (шов
несёт resolved Option<u64>) + «|| 0» FALSY port-side: NaN
даёт 0 (в u64-домене NaN нет — host отображает в None,
результат идентичен — S5); appliedStampNow — skew-window
reset (clear ПЕРЕД записью gen — :176-177) + gen —
caller-owned &mut state (multi-call lifecycle A3/A5
фолдится в gen-состояние, которое несёт трасса);
sidebarReady — цепь host-resolved (resolved Option<usize>) +
«!!» truthiness port-side + !!0 false (R2).

Двадцать семь ячеек (7 log + 7 stamp + 6 applied + 7
ready); бин 1259->1286. Целевой прогон: 1286/1286 match
(2/2) — чист с первой попытки. JS-тела сверены с
оригиналом (диапазоны :38-43 / :165-167 / :173-180 /
:820-822; оракул read-only). Свидетели проб L/S/A/R (проба
b333 — 42/42) закреплены в доках портов; js_origin трассы
несут их. Маршрут: hand-fixture.

## Срез 68 (INTEGRATION-94): семья ZenSpacesSync слайс 3 — pure-предикат кластер ZenSpacesSyncModel (Q2951 builtinIdForGuid + Q2956 isTabRecordMaterial + Q2957 isSyncableTab + Q2958 tabIdentity)

Третий слайс семьи ZenSpacesSync: ЧЕТЫРЕ PURE-порта над
трассовыми фактами (zero-leg форма — expected несёт только
result). Новизна слайса — ПЕРВЫЙ типизированный struct в
трассах: TabData едет ПОЛНОЙ ячейкой (serde-структа не
несёт field-defaults, lib заморожен — нейтральные заполнители
false/0/[] едут и в JS-пробу, и в трассу — оракул видит
те же факты). Модельный инстанс живёт на NON-EXISTENT пути
(данные по умолчанию — предикаты состояния модели не
читают; флаг sync_normal_tabs едет через pub-поле под
Q2957). Wire-кодинг — продолжение wirings/sync.rs; новые
dispatch-арма: четыре (430 named; серийный счётчик 429).
Семья ОТКРЫТА (остаток 43 порта).

Записаны квирки (НЕ починены): Q2951 — typeof-гейт
TYPE-SYSTEM-side (домен &str); пустой остаток Number('') = 0
ломает >0; хвостовой мусор Number('12abc') = NaN;
десятичные/переполнение ломают parse-side; Q2956 — JS читает
camel-поля нативно, port-геттеры сливают snake||camel
(dual-form accommodation — snake-only ячейка далась бы
дивергенцией: ЗАПИСАНО, исключено); null-гейт tabData
TYPE-SYSTEM-side; пустой zenSyncId falsy == !is_empty;
Q2957 — lazy.syncNormalTabs HOST-RESOLVED через pub-поле
модели; Q2958 — index 0-falsy едет через entries.length
(последняя запись); title ??= nullish против port-side
is_empty() — дивергентный край (initial-title '' при
установленном entry-title) ЗАПИСАН, исключён — ячейка
pinned_blank_initial несёт NON-nullish замороженный title
(обе стороны держат его); initial-геттер сливает три формы
поля; fallback entries[index]||entries[0]; icon-цепь
static?image:(initial?.image||image) + syncableIconUrl
(ветка moz-remote-image избежана — XPCOM).

Тридцать ячеек (8 guid + 7 material + 6 syncable + 9
identity); бин 1286->1316. Целевой прогон: 1316/1316 match
(2/2) — чисто после двух правок на этапах патча (E0594 mut
на wire и лид «+» в doc-комментарии — до прогонов). JS-тела
сверены с оригиналом (диапазоны :250-258 / :354-362 /
:364-369 / :371-404; оракул read-only). Свидетели пробы
b94 (30/30) несутся в js_origin трасс. Путь записи —
hand-fixture.

## Срез 69 (INTEGRATION-95): семья ZenSpacesSync слайс 4 — record-аксессорный кластер ZenSpacesSyncModel (Q2973 digestAll + Q2974 getAllRecordIds + Q2975 itemExists + Q2976 projectRecord)

Четвёртый слайс семьи ZenSpacesSync: ЧЕТЫРЕ pub-порта над
projections-машиной (zero-leg форма). Форма адаптера —
ИНЪЕКЦИЯ ФАКТОВ: identities-массив едет call-полем, wire
толкает их в pub-поле contextual_identity_service.identities
(mock-сервис); путь инстанса модели — NON-EXISTENT (данные
по умолчанию). MOCK-sidebar пуст (Default) —
projection-машина даёт ТОЛЬКО контейнерные записи (пути
collect_held_ids/spaces/folders/tabs/splits/layout — no-op на
пустых фактах, тела сверены); guid-ветка builtin (id <= 4 —
константы VERBATIM); Uuid-ветка (id > 4 + create)
недетерминирована — ячейки её избегают (записано).
Wire-код записан в продолжение sync.rs; новые
dispatch-арма: четыре (434 named; серийный счётчик 433).
Семья ОТКРЫТА (остаток 39 портов).

Записаны квирки (НЕ починены): mock
get_public_identity_from_id никогда не возвращает None
(fallback-ветка) — deletion-branch guid_for_context_id
(identity отсутствует + запись containers) в mock
недостижима; ячейки несут присутствующие identities;
icon/color if-empty в project_containers — no-op (обе
ветви идентичны); digestAll-кэш JS-side (identity-сравнение
карт) против port-side пересчёта — наблюдаемо идентично;
serde-имя варианта RecordKind ('Container') расходится с
as_str ('container') — wire рендерит канонную форму;
recordDigest — XPCOM-хэш в JS-пробе заменён node crypto,
кросс-чек каждого digest — независимый hashlib в
генераторе (урок слайса 1); пустое name — falsy-гейт JS
== is_empty Rust.

Восемнадцать ячеек (6 digest + 4 ids + 4 exists + 4
record); бин 1316->1334. Целевой прогон: 1334/1334 match
(2/2) — чист с первой попытки (quick-гейт тоже с первой —
патч без compile-дефектов). JS-тела сверены с оригиналом
(диапазоны :784-797 / :799-805 / :807-809 / :811-813 +
конвейер :648-675 / :220-248 / :100-143; оракул
read-only). Свидетели пробы b95 (12/12 hand + 6 digest
через hashlib-кросс-чек генератора) несутся в js_origin
трасс. Путь записи — hand-fixture.

## Срез 70 (INTEGRATION-96): семья ZenSpacesSync слайс 5 — GUID-чтение-кластер + void-свидетельства ZenSpacesSyncModel (Q2950 guidForContextId + Q2952 contextIdForGuid + Q2953 ensureBuiltinContainer + Q2954 registerContainerGuid + Q2955 forgetContainerGuid)

Пятый слайс семьи ZenSpacesSync: ТРИ read-порта (zero-leg
форма — expected несёт только result) + ДВА void-порта
(свидетельства — чтения context id до и после шага). Форма
адаптера та же, что в слайсе 4: ввод фактов (identities-
массив через call-поле в pub-поле mock-сервиса); путь
инстанса — NON-EXISTENT (данные по умолчанию); контейнерная
карта пуста (нет файла) — builtin-ветка guid (id <= 4 —
константы VERBATIM) несёт ячейки; Uuid-ветка (id > 4 +
create) недетерминирована — ячейки её избегают, проба
бросает исключение при достижении (записано).

НОВАЯ форма wire — sibling pre-state: ячейка removes для
forget несёт call-ключ pre_register_id (wire сначала
регистрает отображение соседним портом, затем читает context
id до и после — удаление засвидетельствовано парой
before/after; записано). save_data void-портов — тихий no-op
на плохом пути (записано). Create-путь ensure (состояние
отсутствующей identity) недостижим на стороне порта (mock-
fallback никогда не None) — ячейки несут identity-present
факты; проба бросает исключение при достижении create-пути.

Записаны квирки (НЕ починены): mock get_public_identity_from_id
fallback (deletion-branch недостижима); поиск identity в JS-
пробе — строгий find (семаантика реального сервиса), fallback
Rust-стороны — те же факты с двух сторон; «builtin-1x» — NaN
на JS-стороне, ошибка парсинга на Rust-стороне, обе null;
контейнерный поиск в context_id_for_guid побеждает builtin-
ветку (shadow-ячейка — карта перебивает builtin-резолв);
Void-свидетельства — единственная наблюдаемая домена через
pub-чтения, мутации data за их пределах.

Двадцать две ячейки (4 guid + 7 context + 5 ensure + 3
register + 3 forget); бин 1334->1356. Прогон целевого
теста: 1356/1356 match (2/2), запуск первый; quick-гейт
также чист — патч не дал компиляционных дефектов. Сверка
JS-тел с оригиналом: диапазоны :220-248 / :250-258 /
:260-285 / :295-320 / :328-331 / :333-349; оракул
read-only.
Свидетели пробы b96 (22/22 hand — криптографии в слайсе нет,
слоты отложенных ячеек не нужны; кросс-чек каждого expected —
независимый python в генераторе) несутся в js_origin трасс.
Путь записи — hand-fixture. Покрытие семьи: 21 из 55
DONE-портов замкнуты; остаток 34 — материал следующих
слайсов.

## Срез 71 (INTEGRATION-97): семья ZenSpacesSync слайс 6 — трекинг-кластер ZenSpacesSyncModel (Q2978 computeChangedIDs + Q2979 hasPendingChanges + Q2980 markUploaded + Q2981 noteApplied)

Шестой слайс семьи ZenSpacesSync: ДВА diff-порта
(compute_changed_ids / has_pending_changes) + ДВА void-порта
(mark_uploaded / note_applied). ЯЧЕЙКИ — семь (2 diff + 3
note), ВСЕ zero-leg форма; Q2980 markUploaded ИСКЛЮЧЁН —
дедлок Rust-стороны (записан ниже, НЕ починен — библиотека
заморожена). Конвенция раннего выхода на mock-sidebar:
#sidebarReady (spaces пуста — Default; зеркало порта
is_sidebar_ready = !spaces.is_empty()) — compute_changed_ids
всегда пустая карта, has_pending_changes всегда false;
diff-путь недостижим (проба бросает исключение при
достижении). Void-порт note_applied: мутации data.uploaded /
applied_stamp + save_data (тихий no-op на плохом пути) —
мутация НЕнаблюдаема через pub-чтения (ВСЕ читатели uploaded
и applied_stamp early-return'ят на !sidebar_ready — записано).

ДИВЕРГЕНЦИЯ Q2980 markUploaded (ЗАПИСАНА, ячейки исключены):
порт ВИСНЕТ — mark_uploaded удерживает лок data (model.rs
:500) через digest_all, а projection-путь (project_containers
:619 get_data) повторно берёт тот же лок; std Mutex
нереентерабелен — второй лок того же потока висит на futex
вечно. JS-оригинал однопоточен — аналога нет (:896-913
ZenSpacesSync.sys.mjs). Диагностика зависшего прогона: wchan
потока — futex_do_wait при нулевом CPU; процесс снят, три
ячейки mark удалены, wire удалён вместе с записью-комментарием
в sync.rs. Библиотека — канон, правка запрещена (заморозка).

Записаны квирки (НЕ починены): float-секунды Date.now() / 1000
против Rust u64 (now as u64) — недостижимы (ранний выход);
falsy-проверка JS !cleartext против Rust is_none() —
falsy-значения не-объектных типов расходятся (type-domain
край — исключён из ячеек); отсутствующий kind — unwrap_or("tab")
на Rust-стороне против undefined в digest на JS-стороне
(входы digest расходятся, мутация ненаблюдаема); syncLog
под гейтом syncDebug — выключен в standalone-контексте.

Семь ячеек (2 diff + 3 note); бин 1356->1363. Целевой прогон:
ПЕРВЫЙ прогон завис (оба теста — каждая нить упёрлась в wire
mark_uploaded; часы при нулевом CPU) — диагноз по wchan,
исключение Q2980; ВТОРОЙ прогон упал паникой (note-wire
копировал injection identities с mark-wire — порт identities
не потребляет, трасса ключ не несёт) — injection убрана;
ТРЕТИЙ прогон чист: 1363/1363 match (2/2).
Quick-гейт поймал compile-дефект патча (E0308: mark_uploaded
берёт Vec по значению — патч передал заимствование; счётчик
check не проверял exit-код, спас clippy-summary: 110 != 192) —
правка. Дивергенций в ячейках ноль (дисциплина b49); одна
дивергенция класса «порт висит» записана (Q2980). JS-тела
сверены с оригиналом (диапазоны :820-822 / :829-863 /
:865-888 / :896-913 / :924-937 + recordDigest :135-143;
оракул read-only). Свидетели пробы b97 (JS-сторона 10/10 —
digest не сравним, мутация ненаблюдаема; каждый expected
пересобран независимым python-кодом генератора) несутся в
js_origin своих трасс; запись — hand-fixture. Покрытие
семьи: 24 из 55 DONE-портов замкнуты ячейками; Q2980 записан
и исключён (дедлок библиотеки); остаток 30 — материал
следующих слайсов.

## Срез 72 (INTEGRATION-98): семья ZenSpacesSync слайс 7 — projection-видимые pub-порты ZenSpacesSyncModel (Q2962 projectionContext + Q2963 folderOf + Q2965 projections)

Седьмой слайс семьи ZenSpacesSync: ТРИ pub-порта
проекционной зоны модели. ЯЧЕЙКИ — тринадцать (4 ctx +
5 folder_of + 4 projections), ВСЕ zero-leg форма.
projection_context: наблюдаемое окно — семантическая
выборка по десяти полям ProjectionContext (id / имена /
отсортированные пары); полный serde-дамп — dual-key шум
(snake+camel дубликаты против camel-канона JS), окно
зеркалит пробу. folder_of: в JS-оригинале это closure
ВНУТРИ #projectionContext (:536-544 — отдельного метода
нет), Rust-зеркало — метод ProjectionContext (:1195-1207);
ячейки строят минимальный литерал из трёх коллекций,
которые порт читает (split_ids / split_parents /
folder_ids), остальные семь полей — default-empty.
projections: EMPTY mock-sidebar (Default) — пять
sidebar-проекторов итерируют пустые коллекции (доказуемые
no-ops, прецедент b95 digest_all); действующая цепочка —
projectionContext + collectHeldIds + projectContainers
(identities через pub-поле); нормализация kind через as_str
(PascalCase serde против строки RECORD_KINDS — мост
project_record b95).

Type-domain края ИСКЛЮЧЕНЫ из ячеек и записаны: пустые
строки parentId / zenWorkspace / zenSyncId (JS || null
против Rust Some("")), fallback || [] против serde-
обязательных Vec, guard Array.isArray(g.tabs) против
типизированного Vec, truthy-проверки f?.id / g?.groupId
против !is_empty(). Ветка пропуска synthesized-контейнеров
(JS :660) на ячейках недостижима — data на Rust-стороне
PRIVATE; Uuid-ветка guidForContextId (id больше 4 с
create) бросает — ячейки обходят её (throw-стража пробы).

Тринадцать ячеек; бин 1363->1376. Целевой прогон прошёл
без правок: 1376/1376 match (2/2); quick-гейт без правок
(120/192/2 — baseline). Свидетели пробы b98: JS-сторона
13/13; ожидаемые значения генератор пересобирает
независимым python-кодом (сверка против пробы); js_origin несут
трассы; fixture-запись сцен. JS-оригинал — только для
чтения; диапазоны :504-557 / :536-544 / :593-615 / :625-646 /
:648-673 / :220-248 / :354-369 / :47-48. Покрытие:
ячейками замкнуты 27 DONE-портов из 55; Q2980 записан и
исключён (b97); остаток 27 — engine ops Q2895-Q2914 (13) +
applier Q2917/Q2918/Q2939/Q2940 (4) + projection-
внутренности private 10 (недостижимы напрямую — только
через projections(), на пустом mock-sidebar итерируют
пустые коллекции — записано); push (Q2960) — closure без
Rust-зеркала (записано).

## Срез 73 (INTEGRATION-99): семья ZenSpacesSync слайс 8 — ops-кластер движка ZenSpacesSync (Q2900-Q2915 минус отложенные строки)

Восьмой слайс семьи ZenSpacesSync: кластер ops-переопределений
классов store/tracker/engine (ZenSpacesSync.sys.mjs :42-181;
Rust-порты — engine_ops.rs / tracker_ops.rs / store_ops.rs).
ЯЧЕЙКИ — двадцать четыре на четырнадцать портов: три
VERBATIM-константы (version / syncPriority /
allowSkippedRecord), три class-handle passthrough (_storeObj /
_trackerObj / _recordObj — host-conducted opaque u64 модель),
аксессоры трекера ignoreAll (getter identity-чтение + setter
VOID + мутационная нога), две disposition-формы
(changeItemID / trackRemainingChanges — пустые
переопределения; enum едет Debug-формой — serde-derive на enum
нет, конвенция записана), reconcile (алгебра множеств +
VERBATIM true), два seam-делегата (getChangedIDs /
_onRecordsWritten — recorder-замыкания; метод модели
mark_uploaded — дедлок-порт b97, НЕ вызывается), observe
(seam-fanout из восьми аргументов с RefCell-ногами).

Форма ног: set_ignore_all — мутационная нога (флаг читается
обратно после записи); on_records_written — нога записанного
аргумента (succeeded-список); observe — четыре ноги
(invalidate-счётчик / sync_log / log_error / score).
Остальные одиннадцать портов — zero-leg форма (константы,
handle-возврат, identity-чтение, disposition-строки,
reconcile-объект, seam-карта).

reconcile: пустой строковый id — ОБЫЧНЫЙ ключ (falsy-guard в
теле нет — Set.delete("") удаляет присутствующий пустой
ключ); множество едет отсортированным (порядок сериализации
HashSet недетерминирован — записано); порт ПОТРЕБЛЯЕТ входное
множество и возвращает НОВОЕ состояние + verdict (in-place
мутация JS host-применяется). observe: subject-параметр
МЁРТВЫЙ (никогда не читается — записано, не чинится);
invalidate срабатывает ДО try (throw-путь сохраняет её);
score += накапливает; SCORE_INCREMENT_XLARGE — ВНЕШНЯЯ
services-sync константа (host-resolved, значение не в
репозитории; ячейки инъектируют тестовое значение); сообщение
log_error VERBATIM.

Отложено с записью: mod.rs async store-стабы Q2895/Q2897/
Q2898/Q2899 (в харнессе async-прецедента нет; тела стабов
дивергируют от верного JS — println! побочные эффекты,
get_all_ids форма ids-vs-map); Q2896 itemExists — коллизия
канонического имени (строка NOT_STARTED); Q2903 onStart /
Q2904 onStop — Rust-порта нет (Services.obs host-extract —
отсутствие записано).

Покрытие семьи: 41 из 55 DONE-портов замкнуты ячейками
(27 слайсов 1-7 + 14 слайса 8); Q2980 записан и исключён
(дедлок, b97); остаток — applier-кластер 4 (Q2917/Q2918/
Q2939/Q2940), projection-внутренности private 10 (недостижимы
напрямую — только через projections(), записано), 4 async-
стаба (отложены, записано).

Оригиналы сверены (оракул-роль, read-only): :42-181 (тела
переопределений store/tracker/engine-классов); свидетели:
проба b99 (JS-сторона 24/24; ожидаемые значения перестроены
независимым python-кодом генератора — сверка против пробы).
Запись сцен — hand-fixture.

Observable: константы / handle / identity / disposition —
result; reconcile — объект {modified, verdict}; set_ignore_all
/ on_records_written / observe — legs + Null.

## Срез 74 (INTEGRATION-100): семья ZenSpacesSync слайс 9 — applier-кластер движка (Q2917 resolveContainerId + Q2918 applyBatch + Q2939 applyRelativeOrder + Q2940 applyOrdering)

Девятый слайс семьи ZenSpacesSync: applier-кластер — ЧЕТЫРЕ
pub-порта applier-класса (ZenSpacesSyncApplier.sys.mjs;
Rust-зеркало applier.rs). ЯЧЕЙКИ — восемнадцать (4 resolve,
4 batch, 5 relative, 5 ordering), ВСЕ result-only форма.

apply_batch: clean-room CORE — только categorization (тело
ячеек покрывает guard-набор: пустой id / tombstone с
layout-исключением / отсутствие cleartext / null data /
pinned false + флаг sync_normal_tabs / switch kind с
пропуском неизвестного); список failed ВСЕГДА пуст —
DOM/SessionStore side effects едут host-side (порт НЕ
фабрицирует восстановление окна; JS-ветка !win fail-ит
все записи, JS-ветка win применяет DOM — обе дивергенции
записаны, не чинятся); ASYNC — wire несёт свежий tokio
runtime (ПЕРВЫЙ async-wiring харнесса; tokio features —
полный). Record-заполнение несёт ПОЛНУЮ serde-форму
(id + deleted + cleartext; wire-local Deserialize-хелпер).

resolve_container_id: falsy-guard (None и пустая строка —
0), seam ensureBuiltinContainer (инъектированная карта
guid-to-context-id), VERBATIM-сообщение throw (Result-форма
{ok} / {error} — JS throw мапится host-side в строку
ошибки).

apply_relative_order_moves: три host-extracted булевых
массива (elements_present / same_parent / preceding —
DOM-предикаты, которые JS-тело читает через parentNode /
compareDocumentPosition) + алгебра пар; DOM-перемещение
zenHandleTabMove едет host-side; ячейки покрывают пары /
одиночный элемент / разный родитель / флаг preceding /
пропуск отсутствующего индекса (prev-трекинг).

apply_ordering_assemble: 5-tuple (ordered_lists с null-
якорем начала / ordered_spaces / essentials / changed /
propagate); folder empty-tab start и propagate side effect
едут host-side; essentials — порядок ключей BTreeMap
(алфавитный; ячейки используют ключи, где порядок
совпадает с порядком вставки — край порядка ключей
исключён и записан).

Покрытие семьи: 45 из 55 DONE-портов замкнуты ячейками
(27 + 14 + 4 слайсов 1-9); Q2980 записан и исключён
(дедлок, b97); остаток — projection-внутренности private 10
(недостижимы напрямую — доступны только через
projections(), записано), 4 async-стаба (отложены,
записано), Q2896 коллизия имени, Q2903/Q2904 без Rust-
порта.

Оригинал сверен (оракул-роль, read-only): диапазоны :46-65
/ :71-197 / :878-894 / :905-961 (тела applier-методов);
свидетель — проба b100 (JS-сторона 18/18; ожидаемые
значения пересобраны python-кодом генератора независимо —
сверка с пробой-свидетелем). Форма записи сцен — hand-fixture.

Observable: resolve — {ok} / {error}; batch — список failed
(пуст); relative — массив пар индексов; ordering —
объект 5-tuple.

## Срез 75 (INTEGRATION-102): семья ZenBoosts слайс 1 — editor-кластер редактора (Q0463 commonFonts + Q0464 resolveFontSlot + Q0492 setDotPos + Q0493 updateDot + Q0494 setSecondaryDotPos + Q0495 updateCircleRadius + Q0496 updateArcFill + Q0497 toXY + Q0517 shuffleBoost + Q0518 resetBoost)

Первый слайс крупнейшего непокрытого кластера ZenBoosts:
editor-кластер — ДЕСЯТЬ pub-портов Rust-модуля editor_ops
(оригинал ZenBoostsEditor.mjs, якоря 356-421 / 431-438 /
906-1009 / 1015-1034 / 1043-1092 / 1097-1120 / 1131-1178 /
1149-1152 / 1678-1706 / 1711-1716 — сверены по очереди и
по тексту оригинала). ЯЧЕЙКИ — двадцать восемь: 1 таблица
шрифтов, 4 resolve-слота, 4 полярных точки, 3 цвета точки,
3 радиуса круга, 3 Secondary-точки, 3 SVG-дуги, 4 позиции
основной точки, 2 перемешивания, 1 сброс.

Формат ног — wire-протокол «имя:значение» (прецедент b99
observe): set_attribute / set_property / query_selector /
follow-передача / межпортовые сиды. Порядок ног — порядок
вызова сидов в теле Rust-порта; все десять тел прочитаны и
сверены с зеркалами пробы ДО написания wire (сигнатуры,
ветвления, форматирование чисел).

Квирки (записаны, не починены): update_circle_radius —
центр cx = width / 2 без сложения с left (подтверждён
ячейкой basic); set_secondary_dot_pos — null-ветка:
текущий дельта-параметр едет как угол без пересчёта
(radians-as-degrees); update_arc_fill — второй None
svg-дескриптора прерывает выполнение (Rust early-return
зеркалит JS; бесконечная рекурсия оригинала при нулевой
размерности НЕ смоделирована — дивергенция записана в
скауте); to_xy — док-комментарий порта ссылается на Q0486
при очереди Q0497 (устаревший кросс-референс — библиотека
заморожена, не чинится); shuffle_boost — строгий тест
больше 0.5 (граничная ячейка 0.5 даёт false), округление
Math.round (полу-вверх — в генераторе floor(x + 0.5)).

f64-дисциплина: значения ячеек в умеренной зоне — Display
Rust совпадает с JS number-to-string и python repr
(прецедент порт-пробы D5); экспоненциальный край из ячеек
исключён и записан. Ноги — строки, которые форматирует
сам порт (Display); генератор пересобирает каждую ногу
независимо (js_num: целые без хвоста, дробные repr в
safe-зоне) и сверяет с пробой-свидетелем 28 из 28.

Цепление: resolve-сид внутри shuffle_boost — рекордер плюс
НАСТОЯЩАЯ делегация в реальный resolve_font_slot (сигнатура
совпадает точно — chain-witness прецедент b281); остальные
follow-сиды — рекордеры-only (сигнатуры не совпадают —
цепление невозможно).

Written-структуры SetDotPosWritten и ShuffleBoostWritten —
Clone + Debug + PartialEq без serde; wire строит json!
вручную из полей (нормализация json_f64 — целые f64 едут
integer-лексикой, равенство Value лексическое).

Observable: common_fonts — полная таблица 20 строк;
resolve_font_slot — Option-строка (fallback — последний
слот); to_xy — пара координат; update_dot — две hsl-ноги;
update_circle_radius — три DOM-ноги плюс сид дуги 5-tuple;
set_secondary_dot_pos — тройка (дельта, pos_x, pos_y) плюс
семь ног; update_arc_fill — одиннадцать ног (обход
query_selector плюс путь d); set_dot_pos — структура из
шести полей плюс до одиннадцати ног (toggle-нога
опциональна); shuffle_boost — структура из восьми полей
плюс пять ног; reset_boost — четырёхноговая
последовательность. Числа пересобраны независимо
(python-генератор плюс cross-check против пробы). Запись
сцен — hand-fixture.

## Срез 76 (INTEGRATION-103): семья ZenBoosts слайс 2 — button/observer/utility-кластер (Q0449 isDarkMode + Q0450 zenBoostsParent + Q0451 linkedBrowser + Q0455 killOtherEditorInstances + Q0459 insertCode + Q0462 onUpdateCodeButtonVisual + Q0470 onZapButtonPressed + Q0471 onFocusButtonPressed + Q0472 onPickerButtonPressed + Q0474 disableAllPickers + Q0475 onInspectorButtonPressed + Q0477 onUpdatePickerButtonVisual + Q0478 addPickerObserver + Q0479 removePickerObserver + Q0490 openAdvancedColorOptions + Q0513 onClosePressed)

Слайс 2 — button/observer/utility-кластер редактора:
ШЕСТНАДЦАТЬ pub-портов Rust-модуля editor_ops
(источник ZenBoostsEditor.mjs; якоря 66-68 / 75-81 /
86-91 / 201-203 / 299-310 / 344-348 / 603-607 /
609-614 / 616-619 / 636-639 / 641-643 / 657-664 /
666-672 / 674-680 / 867-872 / 1573-1575 — сверены с
очередью и с текстом файла). Ячеек — двадцать восемь:
2 carrier-листа, 3 ??-носителя, 1 форвардер, 5 нажатий
кнопок, 2 notify-рассылки, 4 guard-пары наблюдателя, 6
обновителей-визуалов, 1 трёхлитеральная панель, 4 вставки
кода.

Протокол ног тот же: wire-строки «имя:значение» с
выровненными аргументами. Специфика слайса: субъект
literal NULL едет как «null» (домашняя лексика);
однополевый payload запроса sendQuery выравнивается в
значение (нога фиксирует литерал порта); handle-сиды
возвращают инъектированную константу и ногу не пишут
(логика — в порту, не в сиде).

Формы портов (записаны, не починены): onInspectorButtonPressed
и onClosePressed — zero-arg замыкания в Rust-порту; JS-
литералы (ZenBoost:OpenInspector; цель закрытия окна)
живут на стороне вызывающего — решение фазы порта; нога
фиксирует факт вызова сида. Пары zap/focus/picker
объявлены async в JS, но await внутри нет — тело
синхронно, наблюдаемое от этого не меняется (квирк
async-no-await — записан).

Логика портов (ячейки-свидетели): семантика ?? у
linkedBrowser — null единственный повод подмены,
ложное-но-не-null значение (пустая строка) сохраняется;
нормализация falsy у insertCode — null и пустая строка
становятся пустой до replaceRange (пробел — истинно,
проходит как есть); trim + проверка пустоты у
onUpdateCodeButtonVisual — null, пустая и пробельная
строка дают false; guard-пары наблюдателя выбора —
зеркальные условия на общем флаге (идемпотентность у
добавления, зеркало у удаления); VERBATIM-литералы всех
ног — id элементов, топы запросов и подписок, строка
привязки панели и смещения 0/2.

f64 в слайсе НЕТ: значения ячеек — строки, булевы и
целые (дисциплина js_num из среза 75 не включается —
записано). Согласие trim у трёх языков (Rust str::trim,
JS String.prototype.trim, python strip) для ASCII-
пробелов ячеек записано. Ожидаемые значения пересобраны
python-генератором независимо и сверены с пробой-
свидетелем 28 из 28; сцены записаны как hand-fixture.

## Срез 77 (INTEGRATION-104): семья ZenBoosts слайс 3 — lifecycle/toggles/persistence-кластер (Q0460 appendCode + Q0461 onCodeEditorChange + Q0468 onShareBoostPressed + Q0473 onPickerPickedCallback + Q0480 onUpdatePickerObserver + Q0481 onUpdateZapValue + Q0487 onBoostCasePressed + Q0499 onToggleDisable + Q0500 onToggleInvert + Q0509 updateCurrentBoost + Q0510 deleteBoost + Q0514 onSaveBoostClick + Q0515 onLoadBoostClick + Q0519 handleClose + Q0520 loadBoost + Q0522 saveBoost)

Третий слайс той же семьи — кластер жизненного цикла
данных буста: ШЕСТНАДЦАТЬ pub-портов Rust-модуля
editor_ops (источник ZenBoostsEditor.mjs; якоря 315-332 /
334-339 / 549-565 / 621-631 / 682-692 / 694-705 /
802-816 / 1238-1248 / 1256-1265 / 1474-1481 /
1486-1495 / 1580-1591 / 1596-1603 / 1722-1738 /
1746-1757 / 1831-1843 — сверены с очередью и с текстом
файла). Ячеек — тридцать восемь: 3 нормализации кода,
1 пакет записи, 4 гарда отправки, 1 обратный вызов
пикера, 4 диспетчера наблюдателя, 3 счётчика value-
кнопок, 4 ветви цикла регистра, 2+2 переключателя,
1+1 порядок хранилища, 2+2 гарда async-кликов, 3 пути
закрытия, 2 домена загрузчика, 3 состояния saveBoost-
гарда.

Протокол ног прежний: wire-строки «имя:значение» с
выровненными аргументами. Новое в слайсе: босые ноги
чтений (line_count и get_text — свидетель порядка
appendCode); нога apply_boost_data_write фиксирует пакет
двух записей носителя; нога set_text_content несёт
текст valueBox (пустой текст — пустой сегмент); RAW-
члены носителей едут через «null» (домашняя лексика —
прецедент среза 76).

Формы портов (записаны, не починены): await exportBoost
и importBoost — хост-сторона (falsy-разрешения приходят
false и None — async-прецедент B205); у handleClose
ветка данных-null НЕ выполняет ни одного пути (квирк —
uninit и disableAllPickers только); переключатели
onToggleDisable/onToggleInvert и цикл onBoostCasePressed
возвращают записанную пару кортежем (serde на кортеже
нет — json!-форма).

Логика портов (ячейки-свидетели): нормализация falsy у
appendCode (null и пустая строка — пустая; шаблон
префикса перевода строки VERBATIM; строгая ветка
пустого контента); трёхсостояние-гард у onShareBoostPressed
и saveBoost (None и Some(false) — тост и возврат);
цикл четвёрного == у onBoostCasePressed (регистр
значим — «Uppercase» уходит в else-дефолт); счётчики
onUpdateZapValue (дефолт ?? для focus; порядок zap
прежде focus; ноль — пустой текст); ?? у браузера
onShareBoostPressed (fallback-сид только на None).

f64 в слайсе отсутствует: значения ячеек — строки,
булевы и целые (дисциплина js_num не включается —
записано).
Сырые переводы строк шаблонов едут внутри сегментов
ног (JSON экранирует их при записи файла). Пересборка
ожиданий python-генератором независима; сверка с
пробой-свидетелем — 38 из 38;
запись сцен — hand-fixture.

## Срез 78 (INTEGRATION-105): семья ZenBoosts слайс 4 — цвет, тема и визуалы панели (Q0457 updateColorScheme + Q0476 onUpdateZapButtonVisual + Q0482 initColorPicker + Q0483 uninitColorPicker + Q0484 onMouseMove + Q0485 onMouseDown + Q0486 onMouseUp + Q0488 onBoostSizePressed + Q0489 onColorOptionChange + Q0491 onThemePickerClick + Q0498 initArcSVG + Q0501 updateCaseButtonVisuals + Q0502 updateSizeButtonVisuals + Q0503 updateButtonToggleVisuals + Q0504 updateColorControlSliderVisuals + Q0521 updateAllVisuals)

Четвёртый слайс семейства ZenBoosts: цвет, автоматическая
тема и визуальные состояния панели буста. ШЕСТНАДЦАТЬ
публичных функций Rust-модуля editor_ops (источник —
ZenBoostsEditor.mjs; позиции 244-254 / 645-655 / 711-723 /
728-740 / 747-767 / 774-782 / 789-796 / 821-842 /
848-860 / 880-896 / 1183-1231 / 1271-1297 / 1303-1338 /
1344-1379 / 1384-1396 / 1759-1826 — сверены с файлом).
Ячеек — пятьдесят шесть: 4 темы (знак темы × гард
готовности редактора), 4 режима zap-кнопок (порядок
режимов: zap прежде focus), 1+1 связка init/uninit пикера
(четыре привязки плюс четыре регистрации), 5+3+2 мышиная
триада (граница перетаскивания, ветки цели), 5 циклов
размера (ступени 1 / 1.1 / 1.25 / 1.5 / 0.9), 2+2
слайдеры цвета (чтение и запись), 5 ветвей theme-клика
(магическая тема × drag-цель × флаг перетаскивания),
3 дерева SVG-арки (гард нулевых размеров плюс полная
сборка), 4+6+4+4 визуальный квартет (регистр, размер,
тумблеры, слайдеры), 5 финального сборщика (текст, гард
размера, нормализация, secondary без нормализации,
десерт из десяти продолжений).

Лексика ног та же: wire-строки «имя:значение», аргументы
выровнены. Новое в слайсе: пакет носителя ColorOptionWrite
(нога apply_color_option_write — прецедент BoostDataWrite
слайса 3); босые null-ноги обнуления пикера (четыре
порядка записан отдельно); нога send_query несёт топик с
двоеточием внутри (ZenBoost:ZapModeEnabled и
ZenBoost:ZapModeAny); create_element_ns несёт тег в
сегменте; px-шаблоны позиции точки едут отформатрованными
(форма Display Rust: 100.0 печатается как 100).

Формы портов (записаны, не починены): свитч
updateSizeButtonVisuals без ветки по умолчанию (значение
1.2 не совпадает ни с одной дугой — arm-ноги отсутствуют,
а хвост процента есть); fall-through цикла
onBoostSizePressed (совпадения точные — вне цикла значение
не меняется, override-ноль ног); ветка drag_target ==
secondary у onThemePickerClick не берёт setDotPos (ни
одной dot-ноги); граница minDragDistance строгая (равенство
4 — тишина); target_id == magic-theme у onMouseMove не
даёт ни одной dot-ноги; ??= и spread-циклы
updateAllVisuals — типовой no-op (вызов шва
get_empty_boost_entry закреплён ногой); secondary-позиция
нормализации не подлежит; гард initArcSVG проверяет
только ноль (размеры целые, u64).

f64 в слайсе ПРИСУТСТВУЕТ — дисциплина js_num включается
(в b104 она не включалась: это было свойство слайса, не
постоянная норма). Сегменты ног несут Display-форму;
результаты — json_f64 (целые как integer). Домен ячеек —
степени двойки (деления нацело); хвост процента —
Math.round (половина вправо, положительная область).
NaN-ячейки в JSON не представимы (serde_json не
сериализует NaN): NaN-квирки (гард размера
updateAllVisuals, fall-through цикла размера) закреплены
lib-тестами, не трассами.

Ожидания генератор пересобирает заново (python);
расхождение с пробой-свидетелем — нулевое, 56 из 56;
каждая трасса несёт js_origin; сцены — рукотворные
фикстуры (hand-fixture).

## Срез 79 (INTEGRATION-106): семья ZenBoosts слайс 5 — остаток editor: lifecycle, шрифтовый кластер и code-кнопки (Q0453 uninit + Q0456 observe + Q0465 initFonts + Q0466 fetchFontList + Q0467 onCodeButtonPressed + Q0469 onCodeBackButtonPressed + Q0505 onFontButtonClick + Q0506 onFontDropdownSelect + Q0507 onFontChange + Q0508 updateFontButtonVisuals + Q0516 windowImportAnimation)

Пятый слайс семейства ZenBoosts закрывает остаток editor-модуля:
жизненный цикл, шрифты и пару code-кнопок. ОДИННАДЦАТЬ публичных
функций модуля editor_ops (Rust; источник — ZenBoostsEditor.mjs;
позиции 188-195 / 213-239 / 453-501 / 508-514 / 519-547 /
570-601 / 1403-1406 / 1413-1416 / 1424-1434 / 1440-1468 /
1608-1673 — сверены с файлом). Порт Q0511 onNameTextClick
ОТЛОЖЕН — сложный Box-callback popupshown (решение сохранено в
указателе следующего батча). Ячеек — сорок: 2 разборки uninit
(две DONE-сестры в порядке исходника плюс шесть топиков
OBSERVERS), 9 observe (семь вербатим-топиков плюс неизвестный
топик уходит в тишину), 4 initFonts (ранний гард pref плюс
полный путь плюс принуждение undefined плюс пустой список
шрифтов), 2 fetchFontList (контрактный id плюс пустой список),
4 onCodeButtonPressed (гард плюс граница выравнивания плюс
MINUS-сдвиг), 3 onCodeBackButtonPressed (зеркало: гард плюс
синхронный display плюс PLUS-сдвиг), 3 onFontButtonClick
(принуждение к пустой строке), 2 onFontDropdownSelect (чистая
делегация), 3 onFontChange (ветка очистки против установки),
5 updateFontButtonVisuals (ловушки нестрогого равенства плюс
первое совпадение побеждает плюс NO-RESET), 3
windowImportAnimation (гард плюс EAGER reduce_motion плюс
полный путь с digest-ногами).

Форма ног прежняя — wire-строки «имя:значение» с выровненными
аргументами. Новое в слайсе: 'static-швы code-кнопок и анимации
едут через thread-scoped cell (прецедент library_sections
DL_ACT_LOG — захват по ссылке запрещён bound-ом 'static);
digest-нога animate несёт variant плюс поля кейфреймов плюс
опции (форма Display Rust; отсутствующий ключ delay едет как
«none»); then-box анимации исполняется синхронно (promise не
моделируется — шов несёт хендлы плюс then-box); нога
remove_observer несёт двухаргументную FFI-форму (хендл плюс
топик).

Квирки портов (записаны, не починены): observe без ветки по
умолчанию (неизвестный топик — ноль ног, сигнал false);
zap-list-update единственный WRITE-arm (сигнал true); две
JS-копии kill-editor и active-change — одна or-pattern нога;
у onCodeButtonPressed гард «code» нестрогое равенство (null и
пустая строка проходят), openRightAligned строгая < (равенство
— не aligned), display-ноги ВНУТРИ rAF; onCodeBackButtonPressed
зеркало (display синхронно ДО отложенного, moveTo ПЛЮС, resize
до BOOST-ширины, хвост disableAllPickers ПОСЛЕ планирования
flush); у updateFontButtonVisuals нестрогое равенство (null против
пустой строки — FALSE; пустая против пустой — TRUE), первое
совпадение option побеждает плюс break (квирк NO-RESET),
атрибут has-selection ставится лишь при строгом неравенстве к
пустой строке плюс !foundActive; у onFontChange ветка равенства
очисщает до пустой строки, иначе font, changeWasMade
безусловно true; у initFonts buttonCount 20 с min-капом, resolve
None принуждается к «undefined», generic-шрифты несут босую
семью иначе в одинарных кавычках, title-map с ?? fallback,
options всегда в кавычках; у windowImportAnimation wrapper
handle 0 — falsy-гард, reduce_motion EAGER-чтение (дивергенция
чтения B268, задокументирована), anim3 БЕЗ ключа delay.

f64 в слайсе ПРИСУТСТВУЕТ — геометрия code-кнопок (ширины и
экранные координаты — чистый диадический домен; строгая
граница < выравнивания; сдвиг плюс-минус). Сегменты ног несут
Display-форму (целые floats печатаются как integer);
результаты — null / bool / string-array / пара (string, bool) —
f64-результатов в слайсе НЕТ.

Ожидания python-генератор строит независимо; сверка с
пробой-свидетелем чистая, 40 из 40; js_origin несут все сорок
трасс (якоря Q-номера плюс диапазоны JS и Rust); сцены
рукотворные (hand-fixture).

## Срез 80 (INTEGRATION-107): семья ZenBoosts слайс 6 — менеджер entry/store кластер (Q0524 observe + Q0530 createDomainEntry + Q0531 getOrCreateDomainEntry + Q0532 getDomainEntry + Q0533 deleteDomainEntry + Q0534 getActiveBoostId + Q0536 getEmptyBoostEntry + Q0537 createNewBoost + Q0538 loadBoostsFromStore + Q0540 loadBoostFromStore + Q0541 loadActiveBoostFromStore + Q0550 notify + Q0553 storePath + Q0554 cssPath + Q0573 areTabsOnRightSide)

Шестой слайс семейства ZenBoosts открывает модуль ZenBoostsManager:
entry/store кластер — ПЯТНАДЦАТЬ публичных функций Rust-модуля
manager_ops (источник — ZenBoostsManager.sys.mjs; позиции
44-53 / 106-111 / 119-125 / 132-137 / 144-148 / 156-163 /
195-232 / 240-254 / 262-278 / 288-304 / 312-333 / 495-497 /
532-535 / 543-546 / 1048-1050 — сверены с файлом). Порт Q0523
init НЕ входит в wire-слайсы — противная строка очереди артефакт
коллизии имён (share_dialog::init), пустое тело оригинала не
несёт собственного порта (записано; очередь не тронута). Ячеек —
сорок три: 3 observe (два вербатим-топика плюс неизвестный
топик не даёт ног), 1 notify (сигнал null-субъекта), 1
createDomainEntry (чистая фабрика), 3 getOrCreateDomainEntry
(присутствие против отсутствия плюс пустая строка), 3
getDomainEntry (отсутствие — get НЕ срабатывает), 3
deleteDomainEntry (присутствие против отсутствия плюс пустая
строка), 3 getActiveBoostId (активный id плюс null против
отсутствия), 1 getEmptyBoostEntry (фабрика), 4 createNewBoost
(null-домен плюс пустая строка — гард с возвратом, happy-путь
плюс вербатим-домен со скобками), 4 loadBoostsFromStore
(null-домен с продолжением, пустая строка с присутствием,
порядок вставки Map плюс пустой Map), 5 loadBoostFromStore
(существующий плюс созданный плюс оба falsy плюс пустой id плюс
null-домен создателя), 6 loadActiveBoostFromStore (отсутствие
записи плюс пустой Map плюс has-active плюс null-active-id плюс
id вне Map плюс falsy-домен с продолжением), 2
areTabsOnRightSide (true плюс false), 2 storePath (типичный
плюс пустой каталог), 2 cssPath (типичный плюс пустой каталог).

Формат ног привычный — wire-строки вида «имя:значение»,
аргументы выровнены. Новое в слайсе: непрозрачная позиция
boost-entry несёт ФИКСИРОВАННЫЙ тег «boost-entry» (значение
проходит НЕТРОНУТЫМ — члены позиции НЕ наблюдаются; прецедент
opaque-тега из glance — записано, не сфабриковано); домен-запись
рендерится парами Map в порядке ВСТАВКИ; субъект notify —
литерал null (None — K1-дифференциал, НЕ undefined); топик
«zen-boosts-update» VERBATIM (дивергенция против топика kill
Q0455 записана); швы путей несут форму join «a/b» (пустой
каталог едет через босое двоеточие).

Квирки портов записаны, НЕ починены: гард createNewBoost
(возврат из Rust — null) РАСХОДИТСЯ с load-соседями
(продолжение после ошибки); redundant has-гард
deleteDomainEntry зеркалирован, НЕ упрощён; лишний аргумент на
позиции вызова фабрики (:247) игнорируется JS — порт зовёт без
аргумента; JSDoc :286 loadBoostFromStore НЕ упоминает null
(falsy-домен путь создателя — квирк записан); пара has→get
loadActiveBoostFromStore схлопывается в ОДИН find (семантика
Map); null activeBoostId пропускается (has(null) — false на
строечно-ключевой Map); пустая строка домена едет сырой (как
любой ключ).

f64 в слайсе ПРИСУТСТВУЕТ — фабрика getEmptyBoostEntry
(девятнадцать членов VERBATIM; дисциплина json_f64: целые
floats берут INTEGER-лексическую форму — 55 печатается как 55,
единица как 1). Результаты — null / string / bool / объект-запись
/ массив записей — f64-результатов в слайсе НЕТ (floats живут
лишь членами фабрики).

Ожидания генератор перестраивает независимо; кросс-сверка с
пробой-свидетелем чистая — 43 из 43; каждая трасса несёт
js_origin — Q-номер, диапазоны JS и Rust, запись сцен
рукотворная (hand-fixture).

## Срез 81 (INTEGRATION-108): семья ZenBoosts слайс 7 — менеджер selectors/active/update/disk кластер (Q0528 applySizeOverride + Q0529 updateBoostSizeOverride + Q0560 canBoostSite + Q0562 shareBoost + Q0542 selectorsForMode + Q0549 updateBoost + Q0559 registeredBoostForDomain + Q0563 isValidSharedDomain + Q0543 addZapSelectorToActive + Q0544 removeZapSelectorToActive + Q0556 readBoostCSS + Q0558 writeBoostCSS + Q0564 receiveBoost + Q0547 clearZapSelectorsForActive + Q0557 writeToDisk + Q0567 sanitizeSharedCSS)

Седьмой слайс семейства ZenBoosts продолжает модуль
ZenBoostsManager: selectors/active/update/disk кластер —
ШЕСТНАДЦАТЬ публичных функций Rust-модуля manager_ops
(источник — ZenBoostsManager.sys.mjs, позиции 83-91 /
93-101 / 681-686 / 809-814 / 342-348 / 482-490 /
663-672 / 816-825 / 357-370 / 379-392 / 593-608 /
642-660 / 836-852 / 454-470 / 614-640 / 928-940 —
сверены с файлом и очередью). Ячеек — восемьдесят один:
5 applySizeOverride (короткое || — falsy-домен и
отсутствующий browser возвращаются ДО registered-ноги;
registered-false — нога ОТРАБОТАЛА и отказала), 8
updateBoostSizeOverride (f64-матрица: маркеры
(nan / inf / -inf) плюс ноль плюс 0.5 и 2.5 плюс
единица с disable и без), 5 canBoostSite (отсутствие uri, отсутствие метода,
http, https, оба false), 3 shareBoost (chrome-URL
вербатим; browser null и присутствие; нулевой результат),
5 selectorsForMode (сравнение регистрозависимо — FOCUS и
пустая строка берут ветку иначе; Some([]) truthy — как
есть; отсутствие — создающая запись), 3 updateBoost
(полный, пустые, null — falsy id достижим: редактор
передаёт сырые записи), 4 registeredBoostForDomain (null-
маршрут достижим через updateBoost → syncBoostToBackend
(null) → has(null) = false; отсутствие записи — load-
нога не срабатывает НИКОГДА), 8 isValidSharedDomain
(квантор {1,253} отвергает пустую строку и 254+ символов;
«0» — хост «0.0.0.0» не равен «0» — FALSE;
«999.999.999.999» — THROW и catch-нога; dot-labels
сохранены — TRUE), 5 addZapSelectorToActive (вербатим-
сообщение гарда; дубликат не плодит; focus-режим; пустой
домен; добавление в хвост), 4 removeZapSelectorToActive
(зеркало аддера; только первое вхождение — хвост
дубликатов цел; гард; отсутствие — нога updateBoost
БЕЗОСЛОВНО), 3 readBoostCSS (шаблон {id}.css;
makeDirectory ПЕРЕД exists-проверкой; отсутствие —
null), 5 writeBoostCSS (гард-дизъюнкция: null И пустая
строка И строка из одних пробелов — путь удаления;
проверка exists ПЕРЕД remove; путь записи без exists),
4 receiveBoost (гард потребляет shared?.domain;
мутирующая нога open; not_added и added), 6
clearZapSelectorsForActive (mode-гейты пропускают ключи —
«focus» пропускает zap-ключ и наоборот; фильтр убирает
КАЖДОЕ вхождение, дубликаты включительно; undefined-
поле — ?? []; гард), 4 writeToDisk (порядок вставки;
пустая карта — БЕЗОСЛОВНЫЙ хвост; identity ?? null), 9
sanitizeSharedCSS (бэкшлиши ПЕРВЫМИ; @import — ОДИНОЧНЫЙ
пробел; \b-границы; стопор класса на ПЕРВОЙ закрывающей
скобе; опциональная скоба).

Формат ног тот же: wire-строки «имя:значение»,
аргументы на местах. Новое здесь: факты вызова типа
f64 несут МАРКЕРЫ («nan» / «inf» / «-inf») — JSON не
переносит не-конечные значения; класс -0 в trace не едет
(JSON.stringify(-0) = «0») — записано, НЕ трассировано.
Ноги несут RUST DISPLAY форму: целые floats берут
integer-лексическую форму (500 печатается как 500,
единица как 1), десятичная — для 2.5 и 0.5. Шов
set_file_data едет компактным JSON пар [[домен,
{activeBoostId, boostEntries}]] в порядке ВСТАВКИ; клон
на диске теряет customCSS (позиция рендерится как {});
оригинальный css (НЕ клон) едет в writeBoostCSS-ногу.
shareBoost наблюдает члены id и domain — boostEntry на
позиции непрозрачен (carrier минимально конструирует —
НЕ наблюдается). Пустая строка домена даёт хвостовое
босое двоеточие (прецедент join-формы слайса 6).

Квирки портов — записаны, НЕ починены: applySizeOverride —
короткое || (falsy-домен И отсутствующий browser
возвращаются ДО registered-ноги; registered-false — нога
ОТРАБОТАЛА); removeZapSelectorToActive — нога updateBoost
БЕЗОСЛОВНО даже когда селектор отсутствовал (ничего не
изменилось — нога всё равно срабатывает); writeBoostCSS —
гард-дизъюнкция (null И пустая строка И строка из одних
пробелов — путь удаления; проверка exists ПЕРЕД remove;
путь записи без exists-проверки); вызывающий :624 пишет
БЕЗ await (класс async-no-await — записано на порту);
isValidSharedDomain — «0» даёт хост «0.0.0.0» ≠ «0» —
FALSE; dot-labels сохранены — TRUE; sanitizeSharedCSS —
порядок BACKSLASHES ПЕРВЫЙ (обоснование CSS-парсера;
порядок-свидетель «url\(a)» → «none»); @import
заменяется ОДИНОЧНЫМ пробелом (НЕ пустотой); \b-границы —
«ximage-set(y)» и «@importfoo» ВЫЖИВАЮТ; класс [^)]*
стопорится на ПЕРВОЙ ) («url((a))» → «none)»);
опциональная закрывающая скоба; writeToDisk — хвост
БЕЗОСЛОВНО (пустая карта всё равно срабатывает швы
set_file_data + save_soon); клон теряет customCSS ({});
selectorsForMode — Some([]) truthy (как есть), «FOCUS» и
«» — ветка иначе (сравнение регистрозависимо).

Генератор пересобирает ожидания заново; сверка с
пробой-свидетелем чистая — 81 из 81; каждая трасса
несёт js_origin: Q-номер плюс диапазоны JS и Rust;
сцены записаны рукотворно (hand-fixture). f64-результатов
в слайсе НЕТ — floats живут лишь фактами вызова и
ногами (дисциплина маркеров).

## Срез 82 (INTEGRATION-109): семья ZenBoosts слайс 8 — менеджер sync/shared кластер (Q0568 isSafeSharedSelector + Q0526 syncAllBoostsToBackend + Q0552 readBoostsFromStore + Q0551 saveBoostToStore + Q0565 boostDataFromShared + Q0525 syncBoostToBackend + Q0545 makeBoostActiveForDomain + Q0546 toggleBoostActiveForDomain + Q0527 syncWorkspaceAccents)

Восьмой слайс ZenBoosts-семьи — sync/shared кластер
модуля ZenBoostsManager: ДЕВЯТЬ публичных функций
Rust-модуля manager_ops (источник —
ZenBoostsManager.sys.mjs, позиции 55-63 / 65-70 / 72-81 /
401-415 / 423-445 / 504-511 / 519-524 / 860-918 / 942-944 —
сверка с файлом и очередью). Ячеек — сорок шесть: 6
isSafeSharedSelector (обычный селектор; пустая строка;
строка из пробелов; открывающая скоба; закрывающая скоба;
пробелы по краям), 4 syncAllBoostsToBackend (пустой
список доменов — только remove; три домена — порядок
вставки b/a/c; один домен; пустая строка домена —
хвостовое босое двоеточие), 1 readBoostsFromStore
(последовательность read → assign → done; маркер
disk-data едет через set-ногу вербатим), 3 saveBoostToStore
(boost присутствует — update-нога с парой домен:id; boost
null — update ПРОПУЩЕН; пустые члены — update_boost с
двумя босыми двоеточиями), 9 boostDataFromShared (пустые
данные — все 19 шаблонов; полный валид; строка-в-число с
trim-стражем («2.5» / « 1e3 » / «0» / «1e999» → шаблон);
несовпадение типов (число-в-строку, строка-в-число, «abc»
→ NaN → шаблон); fallback имени (пустое имя — пост-цикловое
значение шаблона); строковый фильтр массива плюс
отбраковка isSafeSharedSelector («b{c}» выпал); слияние
объекта (частичный dotPos {x} плюс array-квирк —
индексные ключи не в шаблоне {x,y} → копия шаблона);
массив поверх объекта (то же — копия шаблона); пост-
цепочка (sanitize «url(a) @import x;» → «none» с ДВУМЯ
пробелами; font-regex провал → «»; textCase «bold» →
«none»; changeWasMade перезапись true)), 5
syncBoostToBackend (set-путь: registered плюс load плюс
set; unregistered — remove; pref off — remove
(registered-факт null); safe mode — remove (registered
null); null-домен плюс registered false), 5
makeBoostActiveForDomain (активация; entry absence —
has-факт null; has false; null-домен с null-id; пустой id
— босые двоеточия), 6 toggleBoostActiveForDomain (off —
active === id; on — active !== id; null-active — null !==
«b1» → ON; entry absence — НОЛЬ ног кроме get; has false —
ветка плюс хвосты пропущены; null-null — null === null →
OFF), 7 syncWorkspaceAccents (primary set; fallback
colors[0]; primary без c — skip; пустой энумератор —
только get_windows; смешанные окна — цикл продолжается;
более ранний c — find берёт isPrimary БЕЗ c; пустые
цвета).

Ноги слайса — wire-строки «имя:значение» (конвенция
семьи). Новое здесь: шов get_data_field несёт ключ в ноге —
19 ног в порядке ОБЪЯВЛЕНИЯ шаблона (G1 — цикл читает
поля в порядке объявления); notify_active_change —
трёхаргументная data-форма (субъект null → «null», тема
вербатим, id сырьём — null едет строкой «null»);
get_windows — литерал «navigator:browser» с двоеточиями
внутри (прецедент chrome-URL из слайса 7);
set_boost_for_domain — непрозрачный хвост «boost-entry»
(opaque-конвенция); пустая строка домена или id даёт
хвостовое босое двоеточие (прецедент слайса 7). Факты
вызова boostDataFromShared несут JSON-числа — формат не
переносит NaN/Infinity (класс не-конечных значений
недостижим фактом; строка «1e999» едет СТРОКОВЫМ фактом —
путь string→Number). Null-члены и null-элементы данных
дроп-аются при конвертации JSON в SharedValue (enum не
несёт Null-члена — записано в wire; дроп эквивалентен
наблюдательно: sameShape отвергает null для ЛЮБОГО типа
шаблона, слияние пропускает null-член).

Квирки слайса — зафиксированы, НЕ исправлены:
syncBoostToBackend — && SHORT-CIRCUIT ×2 (pref-false
пропускает ЧТЕНИЕ inSafeMode — побочный эффект не
наблюдаем; enabled-false пропускает registered-ногу
ЦЕЛИКОМ); makeBoostActiveForDomain — ЧЕТЫРЕ хвостовые
ноги БЕЗОСЛОВНО (notify-active, write, sync, notify —
независимо от гардов); toggleBoostActiveForDomain — те же
три хвоста ВНУТРИ has-гейта (дифференциал Q0545: entry
absence → НОЛЬ ног кроме get) плюс === строгое сравнение
(null===null → OFF; «b1» не равно «b2» → ON; null не
равно «b1» → ON); saveBoostToStore — truthiness boost
(falsy только null/undefined); syncWorkspaceAccents —
find берёт ПЕРВЫЙ isPrimary даже когда более ранний цвет
имел c; гард primary?.c пропускает set даже если ранний
цвет имел c; guard-skip ПРОДОЛЖАЕТ цикл;
boostDataFromShared — sameShape (null никогда не
усваивается для не-массивных шаблонов); строка→Number
только при trim-truthy; array-on-object merge-квирк (G7);
changeWasMade = true БЕЗОСЛОВНО (G12 — перезапись любой
цикловой записи); хост-дивергенции ЗАПИСАНЫ: hex-форма
(«0x1F»: JS 31 против Rust parse → NaN → шаблон) и
Unicode-классы \w/\s font-regex.

Генератор трасс пересобирает ожидания независимо
(python-зеркало — вторая реализация) и сверяет с
пробой-свидетелем ячейка-в-ячейку — чисто, 46 из 46;
самопроверка пробы поймала ручную арифметику пост-
цепочки до генератора (замена @import оставляет
исходный пробел плюс заменяющий — «none» с ДВУМЯ
пробелами). js_origin — в каждой из 46 трасс: Q-номер
плюс диапазоны JS и Rust; запись сцен — рукотворная
(hand-fixture). f64-результаты — только в
boostDataFromShared (19-мерный рендер; целые floats
берут integer-лексическую форму — дисциплина json_f64).
## Срез 83 (INTEGRATION-110): семья share-dialog слайс 1 — сигнатурный домен (Q0442 distance + Q0441 buildSmoothPath + Q0443 mouseToSignatureCoords + Q0436 signatureMouseDown + Q0437 signatureMouseUp + Q0438 signatureMouseMove + Q0440 getSignatureLength + Q0435 serializeSignature + Q0439 resetSignature + Q0434 initSignature + Q0419 drawSignature)

Первый слайс share-dialog-семьи — сигнатурный домен:
ОДИННАДЦАТЬ публичных функций Rust-модуля
share_dialog (источник — ZenBoostShareDialog.mjs,
позиции :369-378 / :384-396 / :398-414 / :416-419 /
:421-434 / :436-455 / :457-463 / :465-477 / :479-481 /
:483-494 плюс ZenBoostReceiveDialog.mjs якорь
:103-117 — сверка с файлом и очередью; Q0419 едет через
import-path-аффинити ReceiveDialog к share_dialog —
прецедент Q0418/Q0420). Ячеек — пятьдесят четыре: 6
distance (нуль; тройка-четвёрка-пятёрка; 5-12-13; ось X;
ось Y 2.5; масштаб 60-80-100), 8 buildSmoothPath (пустой
вход — канал ошибки null; одна точка — БЕЗ L-хвоста; две;
три — один Q-сегмент; четыре — два Q; дробные 0.1-0.6;
отрицательные; NaN-координата маркером), 5
mouseToSignatureCoords (обычный viewBox; отрицательный
сдвиг; дробный масштаб; экспонента 1e3; нулевой сдвиг),
5 signatureMouseDown (removing-гард — тихо; обычный;
дробный; отрицательный; NaN-координаты при нулевой
ширине rect), 2 signatureMouseUp (очистка состояния;
пустое состояние — те же POST-ноги), 7 signatureMouseMove
(null-путь — тихо; removing — тихо; первая точка; за
порогом 2; НА пороге 2 — СТРОГО больше, толчка НЕТ; ниже
порога; отрицательные), 5 getSignatureLength (ноль
путей — сид 0; отрицательная длина — зажим сидом; три
длины — max 3.7 → round 4; ties round UP 2.5 → 3;
1.5 → 2), 5 serializeSignature (нет подписи — тихо;
фильтр null и пустой строки; всё отфильтровано —
get-нога есть, результат null; null viewBox едет; один
путь), 4 resetSignature (removing-гард; обычный 4;
дробный 0.6 → round 1; нулевая длина — offset «-0»
RUST-моделью), 3 initSignature (дробный rect; целые;
нули), 4 drawSignature (два пути; пустые пути — только
viewBox-нога; null viewBox → строка «null»; один путь).

Ноги сигнатурного домена — домашняя форма (двоеточия,
выравнено). Новое здесь: compose-шов координат несёт
НОЛИ внутренних ног (mouse_down/mouse_move собирают
настоящий Q0443 без parse-ног — композиция в рамках
семьи); parse-ноги самого Q0443 witnessed, какие части
viewBox порт парсит (деструктурирующий skip: части 0/1
никогда не дают parse-ногу; ОТСУТСТВУЮЩАЯ часть ноги НЕ
даёт — путь unwrap_or(NAN)); хендлы create-шва — 7, 8,
...; отложенные тела rAF (init) и setTimeout (reset)
ВЫПОЛНЯЮТСЯ wire-ом (хост-модель — семь ног callback'а
reset едет после set_timeout-ноги); bodies листенеров
НИКОГДА не выполняются (харнес не диспатчит события —
ноги только регистрации); 'static-швы (порт заворачивает
отложенное тело в Box) несут ПРИСВОЕННЫЙ регистратор ног
(Rc-клон — заимствование &legs не переходит bound
'static).

Квирки сигнатурного домена — зафиксированы, НЕ
исправлены: buildSmoothPath — гард ОДНОЙ точки
(points.length < 2 в JS и rest.last() в Rust СОГЛАСНЫ —
хвост L только при двух и более; пустой вход — JS
dereference бросает, Rust несёт канал ошибки None);
mouseToSignatureCoords — деструктурирующий skip частей
0/1 + parseFloat-семантика parse-шов (ведущий числовой
префикс; отсутствующая часть → NaN); signatureMouseMove
— порог distance > 2 СТРОГО (равенство 2 — без толчка);
resetSignature — offset-негация по RUST to_string-модели
(«-0» при нулевой длине; JS String(-0) = «0» —
дивергенция ЗАПИСАНА); getSignatureLength — сид 0
(отрицательные зажаты) + js_max NaN-отравление + js_round
(ties round UP); serializeSignature — два гарда
(hasSignature ПЕРВЫЙ — тихо; пустые пути ВТОРОЙ — после
filter(Boolean) дропа null и пустой строки) + viewBox
читается ПОСЛЕ второго гарда + null-форма viewBox едет
(никогда не фабрикуется); drawSignature — null viewBox →
DOM ToString → строка «null»; signatureMouseUp —
БЕЗОСЛОВНЫЙ сброс (POST-ноги рендерятся из фактического
состояния — B251 конвенция); ещё одно — doc-комментарий Rust
порта signatureMouseUp несёт Q-тег «Q0436» — канон
очереди (Q0437) главенствует; опечатка ДОКУМЕНТА
ЗАПИСАНА, НЕ исправлена (структура lib заморожена).

Пересборка ожиданий — на стороне генератора:
python-зеркало (вторая реализация) строит каждую
ячейку независимо и сверяет её с пробой-свидетелем —
расхождений ноль, 54 из 54. Самопроверка пробы
поймала дефект ЗЕРКАЛА до генератора (неаккуратный
L-хвост одно-точечного пути — ручное ожидание
поймало его) плюс два дефекта самих
untraceable-самопроверок (сравнение NaN === NaN и
undefined вместо Number(undefined)). Семь
untraceable-классов записаны самопроверками пробы
(NaN-результаты координат, Infinity при нулевом
rect, короткий viewBox, двойной пробел, TypeError
пустого входа, NaN-длина, «-0»-дивергенция) — формат
трасс не-конечные результатов не переносит
(прецедент json_f64). js_origin — в каждой из 54
трасс; сцены рукотворны (hand-fixture);
дивергенций — ноль.

## Срез 84 (INTEGRATION-111): семья share-dialog слайс 2 — остаток семьи: receive-кластер + pane/screenshot/lifecycle (Q0417 init receive + Q0418/Q0424 observe + Q0420 onGetPressed + Q0421 onBoostInfoButtonPressed + Q0422 boostData + Q0423 init lifecycle + Q0425 initIcon + Q0426 initCapturedSite + Q0427 drawScreenshot + Q0428 initScreenshotFraming + Q0429 scale + Q0430/Q0431 addEventListener + Q0432 setScreenshotHidden + Q0433 onSharePressed + Q0444 onLeftPaneButtonClick + Q0445 onRightPaneButtonClick + Q0446 updatePaneButtonStyle + Q0447 describe)

Второй слайс share-dialog-семьи — остаток семьи (по решению
скаута b110): ВОСЕМНАДЦАТЬ публичных функций двух
Rust-модулей — share_dialog (двенадцать портов, якоря
ZenBoostShareDialog.mjs :49 / :110 / :231 / :321 / :372 /
:432 / :467 / :523 / :651 / :1014 / :1051 / :1127 плюс
ZenBoostReceiveDialog.mjs якоря :55 / :92 / :123 / :146) и
share_dialog_lifecycle (шесть портов, якоря
ZenBoostShareDialog.mjs :71 / :112 / :131 / :161 / :223 /
:224 / :264 / :272 / :302 — сверка с файлом и очередью;
Q0418 едет через import-path-аффинити ReceiveDialog —
прецедент b110). Ячеек — восемьдесят две: 2 boostData
(полный аксессор; пустое имя), 6 addEventListener
(mousedown primary — якорь; mousedown secondary — тихо;
mousemove без drag — тихо; mousemove пан; scale 0;
отрицательные), 4 observe (kill-топич — win_close;
регистр-различие — СТРОГО не матчит; update-топич;
пустой топич), 3 onRightPaneButtonClick (не перевёрнут —
openPopup «after_end» 0/4; перевёрнут с подписью —
reset + style; перевёрнут без подписи — только style),
6 drawScreenshot (zoom 1 точно; canvas отсутствует —
тихо; snapshot отсутствует — тихо; zoom 2 пан; кламп
в ноль; дробный zoom 1.5), 2 onBoostInfoButtonPressed
(обычный; нулевые хендлы), 3 onGetPressed (created —
полные ноги; boost null — рано только create; пустой
домен), 2 onLeftPaneButtonClick (flip on; flip off),
2 setScreenshotHidden (hidden true; false), 2 describe
(обычный; пустые строки — БЕЗ truthiness-гарда),
3 updatePaneButtonStyle (не перевёрнут — describe x2;
перевёрнут с подписью — check; перевёрнут без подписи —
back + disabled), 9 receive init (полный; icon null;
icon chrome; icon http — regex-гейт дропает; icon
пустой — regex-гейт дропает; author empty — hidden;
preview null; preview http — regex-гейт дропает;
signature null), 4 scale (обычный 2; четверный 4;
нулевая ширина 0; отрицательный -2), 4 lifecycle init
(полный private; полный public; heart null — decode
тихо; pref default пустой), 6 initIcon (без pageUri —
await пропускается; пустой spec — ?? NULLISH спасает;
ok_some; ok_none; err — log-нога; closed — iconDataUrl
пишется НЕЗАВИСИМО), 7 initCapturedSite (обычный dpr 2;
canvas null — тихо; windowGlobal null — тихо; dpr 0 —
квирк || 1; dpr nan — квирк || 1; dpr null — квирк || 1;
snapshot err — log + RETURN), 9 framing (slide; pinch
zoom in; pinch floor — unchanged; wheel up — float-пыль;
wheel down floor — unchanged; wheel zero delta — нога
1/step; ceiling — unchanged; meta pinch; mouseup —
drag_cleared), 8 onSharePressed (guard isSharing —
тихо; ok full; ok empty name — fallback; ok whitespace
name — FALSY; ok err — catch-ноги; ok elapsed over
pulse — delay 0; ok preview hide; ok author empty).

Ноги слайса — домашней формы (двоеточия,
выравнено). Новшество: compose-шов describe (inside
updatePaneButtonStyle) несёт НОЛИ внутренних ног
(композиция в рамках семьи — describe-нога update-pane
собирает настоящий Q0447 без его внутренних ног);
deferred-тела (rAF init lifecycle, setTimeout-цепочка
on_share_pressed) ВЫПОЛНЯЮТСЯ wire-ом (хост-модель —
ноги init_captured_site и pulse-цепочки едут после
request_animation_frame / set_timeout-ног); bodies
листенеров НИКОГДА не выполняются (харнес не
диспатчит события — ноги только регистрации);
'static-швы (порт заворачивает отложенное тело в Box)
несут ПРИСВОЕННЫЙ регистратор ног (Rc-клон —
заимствование &legs не переходит bound 'static).
Швы get_button несут ИМЯ кнопки порт-сторон
(«cancel» → хендл 3; «accept» → 4 — хендлы фикстуры);
on_share_pressed Err-ветка вызывает get_button seam
ДВАЖДЫ (начальный + re-enable в catch — FnMut
ре-вызов). Хендлы create-шилтов — 7, 8, ... (прецедент
b110).

Квирки слайса записаны, НЕ исправлены:
observe — СТРОГОЕ равенство топича (регистр-различающийся
топич НЕ матчит — мёртвый параметр subject B226
signature-fidelity); initIcon — ?? NULLISH семантика
(ПУСТОЙ spec ВЫЖИВАЕТ — «page-icon:#size=128»; подмена
только None/nullish) + iconDataUrl пишется НЕЗАВИСИМО
от win.closed (гейт закрывает только .src-записи);
initCapturedSite — dpr || 1 FALSY-семантика (0/NaN/
nullish → scale 1); framing — deltaY 0 при mouse-wheel
берёт НОГУ 1/step (не ветка < 0) + кламп по полу
(factor 0.8 при zoom 1 → zoom 1 → equality-guard
Unchanged) + потолок 4 → Unchanged + view при
Unchanged/MouseUp едет БЕЗ ИЗМЕНЕНИЙ; on_share_pressed
— boostName trim() || fallback (whitespace-only —
FALSY) + author trim + get_button seam ДВАЖДЫ в
Err-ветке. Float-пыль колеса: hand-значение view
wheel_up [-10.000000000000014, ...] — 100 x 1.1 =
110.00000000000001, а 100 минус 110.00000000000001
даёт -10.000000000000014 — едет ТОЧНЫМ IEEE.

Не-трассируемые классы (самопроверки пробы, НЕ трассы —
формат трассы не несёт NaN/Infinity в результатах —
прецедент json_f64): scale Infinity (client_width 0),
scale NaN (0/0), draw_screenshot NaN (snapshot_width 0 →
cover Infinity → width 0 x Infinity), framing NaN
(pinch dy NaN → exp отравление), add_event_listener
NaN-координаты, on_share_pressed NaN-elapsed (jsMax
0 NaN отравление — Rust f64::max вернул бы 0 —
диверген смоделирована прочь). Маркерные строки
(«nan»/«inf»/«-inf») едут в call-facts — конвенция
f64_from_call.

## Срез 85 (INTEGRATION-112): zap-кластер слайс 1 — семья zap-dissolve (Q0623 mix1 + Q0619 hash1 + Q0620 hash2 + Q0621 hash3 + Q0622 toNDC + Q0624 particlePixelPos + Q0625 rotate2D + Q0626 animatedPosition + Q0637 setUniform1f + Q0641 getElementById + Q0632 compileShader + Q0636 requestDraw + Q0628 initialize + Q0633 getImageData + Q0630 resizeCanvasToClientSize + Q0638 draw + Q0644 resetForNextRun + Q0645 tearDown + Q0629 initializeElements + Q0631 createProgram + Q0639 dissolve + Q0635 bindParameters)

Первый слайс zap-кластера (решение скаута b112): zap-dissolve —
единственный слайс, где единицы совпадают (22 Q-записи = 22
Rust-порта; слияний ноль). ОДИН JS-источник
ZenZapDissolve.sys.mjs (636 строк) + ОДИН Rust-файл
zap_dissolve.rs (1454 строк); пропуски Q0627 main / Q0634
loadTexture / Q0640 content / Q0642 markup / Q0643 fragment —
ВСЕ NOT_STARTED (слой 5, не трогать). Ячеек — девяносто пять:
тридцать девять чистых + пятьдесят шесть шовных + шесть
untraceable-самопроверок.

Чистый домен (39 ячеек): mix1 x6 (типичный, t0, t1,
отрицательный t, за t, float-пыль); hash1 x4 (ноль, единица,
отрицательный, pi); hash2 x4 (origin, x-ось, y-ось,
отрицательный); hash3 x4 (zero/half/negative offset +
согласие с hash2); toNDC x5 (типичный, top-left,
отрицательный, overflow, float); particlePixelPos x6
(типичный, cols-кламп, zero-index, дробный index, дробные
cols, отрицательный index); rotate2D x5 (ноль, pi_half, pi,
отрицательный, большой); animatedPosition x5 (t0, t1, mid,
zero-seed, float).

Шовный домен (56 ячеек): setUniform1f x3 (типичный,
отрицательный ноль, nan-маркер); getElementById x4 (типичный,
none, zero-ответ, пустой id); compileShader x3 (success
vertex/fragment, compile-failure); requestDraw x2 (типичный,
handle-flow); initialize x3 (guard, полный путь, fragment
forward); getImageData x3 (типичный, малые размеры, zero
размеры); resizeCanvasToClientSize x4 (width/height
mismatch, silent, no webgl); draw x6 (первый кадр, elapsed,
over duration, граница, negative start, nan elapsed);
resetForNextRun x4 (полный, no gl, минимальный, partial);
tearDown x5 (полный, no gl no window, lose ctx none, remove
throws, no content); initializeElements x4 (happy mismatch,
silent match, no webgl, program null); createProgram x5
(happy, v fail, f fail, both fail, link fail); dissolve x6
(guard not init, guard triggered, guard no element, zero
size, полный путь, negative dimension); bindParameters x4
(типичный, existing buffer, fractional, zero dimension).

Не-трассируемые классы (шесть самопроверок пробы, НЕ трассы
— формат трассы не несёт NaN/Infinity/panic — прецедент
json_f64): toNDC zero-viewport (Infinity-отношение),
animatedPosition zero-viewport (non-finite-цепочка),
getImageData null-element THROW, initializeElements
null-element THROW, dissolve null-canvas THROW, rotate2D
Infinity-angle (sin/cos Inf = NaN). Классы едут
самопроверками пробы + доками как записанные квирки.

Квирки, ЗАПИСАННЫЕ (не починены): draw read-after-write
(первый кадр elapsed ВСЕГДА 0 — guard пишет time, потом
читает); draw STRICT-равно -1 guard (-0.999 НЕ срабатывает;
NaN === -1 — false); elapsed == duration — STRICT-больше
false — continue; NaN elapsed — continue (uniform_1f:NaN
нога traceable через маркер); createProgram LEAK (успешный
шейдер НЕ удаляется на abort-пути); «initializiation» TYPO
VERBATIM; link-failure ВСЁ ЕЁ возвращает program; detach x2 +
delete x2 ПОСЛЕ link, ДО status-check; dissolve LATCH ДО
zero-check (ветка нулевого размера тоже латчит — повторный
dissolve уже НЕ пройдёт guard); negative dimension проходит
STRICT-ноль guard; particlePixelPos cols < 1 кламп в 1;
bindParameters floor-quirk (3.7 → 3, 2.2 → 2); rotate2D
mat2 COLUMN-MAJOR (m10 = -s; знак -0 при angle 0 — пин P2b;
RESULT-позиция сходится к 0 через json_f64 — JS
JSON.stringify(-0) = «0»; LEG-позиция держит знак — записано
НЕ починено); hash3 offset меняет ВЕКТОРА (12.9898 + offset,
78.233 - offset); getImageData/initializeElements/dissolve
null-element THROW (expect-контракт — untraceable);
initializeElements write-BEFORE-guard (null result пишется
ТОЖЕ); tearDown EMPTY catch (Err глотается молча) +
UNCONDITIONAL rafId/content null-writes; resetForNextRun и
tearDown асимметрии (clear только у reset; program/loseContext
только у tearDown).

Host-дивергенция libm (ЗАПИСАНА, не починена): Node-проба
Math.sin (V8 fdlibm) и Rust f64::sin (glibc) расходятся на
1-2 ulp на НЕКОТОРЫХ входах (сверено бит-в-бит: glibc ==
python math.sin на всех пяти триг-портах; дивергенция —
NODE-сторона libm). Трассы ПИНЯТ glibc/Rust-значения
(артефактная сторона — python-зеркало); Node-свидетель —
структурный кросс-чек (ноги обязаны сходиться — дельта ног
была бы реальным багом, никогда не libm-классом).
Ячейка-свидетель: zap_dissolve_hash3_negative_offset — node
0.7660027661695494 против rust 0.7660027661768254 (дельта
~7e-12).

Конвенции wire-фазы: хост-модель rAF (wire-закрытие
request_animation_frame логирует «request_animation_frame» и
НЕМЕДЛЕННО исполняет box с фиксированным RAF_T = 123 — нога
«draw_callback:123» свидетельствует passthrough); unit-карьер
(Shader/UniformLocation — unit-структуры; attach/detach/
delete-ноги несут номера вызова
«attach_shader:1/2», «delete_shader:N»; get_compile_status
отвечает fixture-значениями по порядку: vertex ПЕРВЫЙ,
fragment ВТОРОЙ); compose-порты несут НОЛИ внутренних ног от
compose-шовов (draw/dissolve — setUniform1f плюс requestDraw
forwards; initializeElements — resize плюс getElementById
forwards; createProgram — compileShader double-forward —
прецедент композиции в рамках семьи).

## Срез 86 (INTEGRATION-113): zap-кластер слайс 2 — семьи zap-overlay + zap-bar (Q0646 mode + Q0649 handleSelectComponentSelect + Q0653 cancelZap + Q0650 onZapUpdate + Q0657 endZapPreview + Q0659 tearDown + Q0661 handleEvent + Q0647 initialize + Q0648 getNextDissolveEffect + Q0656 previewZap + Q0654 updateZapList + Q0658 unzap + Q0615 onUnhover + Q0614 onHover + Q0611 willUpdate + Q0612 closeFindBar + Q0616 send + Q0617 render)

Продолжение zap-кластера (решение скаута b112) — zap-overlay
12 плюс zap-bar 6 — восемнадцать портов; единицы совпадают
(18 Q-записей против 18 Rust-портов; слияний нет). Источники —
ZenZapOverlayChild.sys.mjs (255 строк; класс ZapOverlay) плюс
ZenZapBar.mjs (127 строк; класс ZenZapBar extends MozLitElement);
Rust — zap_overlay_ops.rs (394 строки) плюс zap_bar_ops.rs
(349 строк). Пропуски NOT_STARTED (слой 5, не трогать): Q0609
connectedCallback, Q0610 disconnectedCallback, Q0613
updateTooltips (zap-bar) плюс Q0651 handleZap, Q0652 forEach,
Q0655 map, Q0660 forEach (zap-overlay). Ячеек — пятьдесят
девять: домен zap-overlay тридцать восемь плюс домен zap-bar
двадцать один; ещё две untraceable-самопроверки.

Домен zap-overlay (38 ячеек): mode x3 (дефолт «zap», focus,
пустой); handleSelectComponentSelect x3 (типичный, focus-режим,
пустой селектор); cancelZap x2 (типичный, повтор); onZapUpdate
x2 (типичный, повтор); endZapPreview x2 (типичный, повтор);
tearDown x4 (пул 0, 1, 3, 5); handleEvent x3 (диспатч с
prevent, диспатч без prevent, нет компонента); initialize x2
(гард, полный путь); getNextDissolveEffect x4 (без конструктора,
путь конструктора, граница переноса, захват до записи);
previewZap x4 (инициализирован с выделением, инициализирован с
пустым выделением, не инициализирован, пустой селектор);
updateZapList x6 (полный путь, не инициализирован, нулевые
селекторы, ложный селектор, бросок — счётчик ноль, пустой
список); unzap x3 (типичный, пустой селектор, второй селектор).

Домен zap-bar (21 ячейка): onUnhover x2 (из наведённого, из
сентинела); onHover x3 (типичный, пустой селектор, индекс минус
один); willUpdate x3 (смена entries — пусто, смена entries —
не пусто, без смены entries); closeFindBar x4 (полная цепочка,
нет браузера, нулевая вкладка, init ложен); send x4 (актёр —
нулевая дата, актёр — полезная нагрузка, нет актёра, бросок
проглочен); render x5 (типичный, пустой список, наведение
совпало, наведение вне диапазона, лишние подсказки).

Не-трассируемые классы (две самопроверки пробы — не трассы:
формат трассы panic не выражает — прецедент json_f64):
getNextDissolveEffect при pool_size 0 (JS-модуль даёт NaN, Rust-
порт паникует — записанная дивергенция); closeFindBar при
нулевом возврате getCachedFindBar (host-side TypeError, порт не
моделирует — прецедент B241). Классы едут самопроверками пробы
плюс доки как записанные квирки.

Записанные квирки (не починены): getNextDissolveEffect —
захват ПРЕЖДЕ записи индекса (нога pool_get видит ОРИГИНАЛЬНЫЙ
индекс, нога set_current видит повёрнутый); modulo (index + 1)
по pool_size; ленивая ветка конструктора (index >= pool_len).
updateZapList — шов get_zap_selectors БЕЖИТ до гарда (U1 —
порядок ног есть); ложный селектор запрос НИЧЕГО не
делает; бросок держит счётчик 0 и цикл ПРОДОЛЖАЕТСЯ; пустой
список шлёт ВСЁ РАВНО (гард не проверяет пустоту); JS-null
селектор не представим (дивергенция записана). previewZap —
ЖАДНЫЙ guard-класс (JS читает #initialized внутри тела, порт
читает жадно — прецедент B268); хост-модель rAF (тело исполняется
немедленно); выделение с фильтром по длине (пустое выделение
пропускает подсветку). initialize — предупреждение VERBATIM
порт-сайд («[ZenZapOverlayChild]: Skipping initialize because
initialized.»); после предупреждения ТИШИНА; запись флага
ПРЕЖДЕ updateZapList. unzap — compose-сёстры (endZapPreview,
cancelZap, onZapUpdate) несут НОЛИ дополнительных ног
(композиция в рамках семьи); фиксированная последовательность
из четырёх делегирований. onHover/onUnhover — порядок записи
состояния (состояние перед send) едет в доках (чтение кода
порта), НЕ в ногах. willUpdate — литералы «entries» и «empty»
VERBATIM порт-сайд; toggle ПЕРВЫЙ, затем сброс, затем
подсказки. closeFindBar — лестница && short-circuit (ложный
браузер НИКОГДА не зовёт getTabForBrowser); цепочка плюс
терминал ОДИН шов (прецедент B241). send — проглатывание ПО
Дизайну (бросок send НЕ распространяется); нулевой актёр —
тихий no-op. render — тернарный label (наведённый — знак
U+00D7, иначе index + 1); title fallback «??» в пустую строку
(короткий массив, НИКОГДА не бросает); лишние подсказки
ИГНОРИРУЮТСЯ; порядок конструкции (hover, unhover, unzapper)
плюс disable ОДИН РАЗ; селектор VERBATIM; поле count НЕ
читается. handleEvent — optional-chaining (нулевой компонент —
тихий no-op); событие — непрозрачный маркер. tearDown —
фиксированная последовательность из шести ног, без ветки и без
гарда; длина пула варьируется. cancelZap — константа
STATE_SELECTING «selecting» VERBATIM. onZapUpdate — приватная
тема «zap-list-update» VERBATIM. mode — поле едет дословно.

Соглашения wire-фазы: хост-модель rAF (закрытие previewZap
печатает «request_animation_frame» и НЕМЕДЛЕННО исполняет box —
тело без timestamp); 'static-шовы на Rc-ручке (прецедент Box —
шовы query_selector_all и show_highlight несут Rc-хендл, Box
тела — 'static); выделение — форма ЧЕРЕЗ ЗАПЯТУЮ
(show_highlight:1,2); пары zap-bar — форма selector:count через
запятую (send_zap_bar_update:#a:3,#b:0); шов count_query —
map по селектору (трасса несёт position-parallel счётчики);
compose-порт (unzap) несут НОЛИ внутренних ног от compose-
шовов; карьер render — полный объектный результат (статические
VERBATIM-литералы плюс поэлементные значения плюс тернарный
l10n подсказки); порядок записи состояния едет в доках.

## Срез 87 (INTEGRATION-114): ZenBoosts-кластер слайс 3 — семья selector (Q0574 initialize + Q0575 initializeElements + Q0576 setState + Q0578 getElementById + Q0581 handleSelect + Q0582 cancelSelect + Q0583 updateHighlight + Q0584 showHighlight + Q0585 removeHighlight + Q0586 updatePathTextField + Q0588 hideHoverDiv + Q0589 showHoverDiv + Q0590 resetHoverDiv + Q0591 hideSelectorComponent + Q0592 showSelectorComponent + Q0593 setSelectorComponentPosition + Q0594 handleEvent + Q0595 handlePageChange + Q0596 handleMouseMove + Q0597 handleClick + Q0598 clamp + Q0599 getSelection + Q0600 getSelectionPath + Q0606 build + Q0607 findBestExactSelector)

Продолжение ZenBoosts-кластера (решение скаута b113) — семья
ZenSelectorComponent: двадцать четыре Rust-порта плюс артефакт
Q0606 build; единицы совпадают (25 Q-записей против 24 портов плюс
один name-match-артефакт). Источник — ZenSelectorComponent.sys.mjs
(795 строк; класс ZenSelectorComponent; якоря — STATES :23-26,
initialize :73, initializeElements :89, getElementById :176-178,
setState :142, handleSelect :221, cancelSelect :243-245,
updateHighlight :250-253, showHighlight :260, removeHighlight :296,
updatePathTextField :309, hideHoverDiv :346, showHoverDiv :353,
resetHoverDiv :360, hideSelectorComponent :372, showSelectorComponent
:379, setSelectorComponentPosition :388, handleEvent :440,
handlePageChange :482, handleMouseMove :497, handleClick :534,
clamp :566-568, getSelection :577, getSelectionPath :598-794
(isValidNode :604-609, nthChild :615-631, getIdentification :634-644,
traverse :647-669, findBestExactSelector :676/:691-707, head
guard :733-735, switch :736-793, разделители :657/:667/:692/
:754/:762/:784, wildcard :783));
Rust — src/zen/boosts/selector_ops.rs (1757 строк). Пропуски —
NOT_STARTED (слой 5, не трогать): Q0577 content, Q0579 markup,
Q0580 fragment, Q0587 tearDown, Q0601 cssescape, Q0602 isValidNode,
Q0603 nthChild, Q0604 getIdentification, Q0605 traverse, Q0608
forEach (lambda-кластер §8 — B258-решение). Ячеек — сто три.

Домен selector (103 ячейки): clamp x5 (выше max, ниже min, граница
равенства, дегенерат MAX wins, внутри); cancel_select x1 (константа
«selecting»); update_highlight x2 (типичный, пустой); hide_hover_div
x1 + show_hover_div x1 (квирк-литерал «initial»); reset_hover_div
x1 (квартет «0px»); hide_selector_component x1 + show_selector_component
x1 («hidden»/«visible»); get_element_by_id x3 (ответ, null, Some(0)
VERBATIM); handle_page_change x3 (selected, selecting, case-
sensitivity); initialize x2 (гард тихий, полный путь); remove_highlight
x1 (пять ног); get_selection x4 (пустый путь, null, типичный, «0»
TRUTHY); update_path_text_field x4 (пустый, null, обрезка 64, типичный
— chain-witness двойного вызова); handle_select x4 (типичный, null,
пустый, «0» TRUTHY — rAF host model); set_state x4 (selected с data,
selected без data, selecting data-ignored, третий state — только
запись); handle_click x7 (identity documentElement/body, contains
false, guard2 state, guard2 zen, immediate, fallback); handle_mouse_move
x5 (identity тихий, zen stale-geometry, null-target, nonzen
selecting/nonselecting); show_highlight x5 (типичный, cap 101,
пустой, missing-rect, null-слот поглощён); handle_event x10 (click
nonzen/zen, mousemove, scroll, resize, unknown tail, closest null
→ пустой id, contextmenu/pointerdown skip-prevent, prevent false);
positioner x4 (типичный, safe-top wins, origin nonzero, дегенерат
MAX wins); initialize_elements x6 (регистрация, mousemove типичный/
unchanged-тихий/degenerate-NaN, mouseout unconditional, shared-state
два fire); find_best x7 (типичный, zero-element, invalid-parent H3,
climb U8b, nthchild-zero-quirk, body-element H2, parent-wins);
get_selection_path x21 (case 1-7 валидный/невалидный родитель,
default find_best, unknown index default, head-guards body/html/
zero, css-escape id/class, u6a last-child).

Не-трассируемые классы (два — доки, не трассы: формат трассы
panic/NaN не выражает — прецеденты json_f64 и B241): (1) clamp
NaN-результат (JS Math.min/max ПРОПАГИРУЮТ NaN, Rust f64::min/max
ИГНОРИРУЮТ — дивергенция порта записана, НЕ починена); (2)
get_selection_path tagName-undefined TypeError (оригинал :607
unguarded-read — порт-док :1494-1498; в домене недостижим —
host-контракт гарантирует tagName). mousemove-дегенерат
initialize_elements ТРЕЙСУЕМ (NaN в СТРОКОВЫХ ногах «NaN%»/«NaN» —
пин M6; факты конечны).

Записанные квирки (не починены): handle-0 = falsy/null; guard1
handle_click || short-circuit (identity НЕ зовёт contains);
handle_mouse_move zen-нога НЕ пишет lastOverElement (stale M4),
write+show ДО guard2 (M6), padding-5 TOP-first (M7) против LEFT-
first show_highlight; show_highlight counter++ ДО null-skip, cap
100 (check ДО increment), get_bounding_rect зовётся ДАЖЕ для
handle 0 (silent-адаптер ноги НЕ пишет); set_state data
игнорируется в SELECTING-ветке, третий state — только запись;
handle_select rAF: set_state(selecting, None) unconditional +
cssPath falsy-guard только для on_select («0» TRUTHY); handle_event
stop rides OUTSIDE inner if, scroll/resize → page-change + return,
closest null → «» и includes(«») вычисляется; initialize_elements
bind x2 РАЗНЫХ объектов (M3), mousemove e.TARGET / mouseout
e.currentTarget (M7), clamp min-INSIDE/max-OUTSIDE (M5), guard
сравнивает WRITTEN value (M9, NaN!=NaN TRUE); find_best built «»
FALSY → 0 без query (H2), !has-guard коллизия длины (H4), leading
« > » (H5), INVALID parent → пустой массив (H3), строгий < (H8);
get_selection_path default falls-through к case 0, case 1/5/6 null
при invalid parent (per-site x2), case 3 parent-ident spec 2,
case 6 ведёт «*», nthChild 0===0 → «:last-child» (U6a), specifity
short-circuit (U7), climb CONST tempBuild (U8b), leading-separator
(U9b); clamp degenerate min>max → MAX wins (P4c);
update_path_text_field 64 constant chars().take (ASCII/BMP-домен),
falsy path → silent (U3); get_selection getPath ДО query (G6);
positioner bounds rect ONCE (P8), distance=8/padding=10, assign
TOP-first, transformOrigin ОТДЕЛЬНАЯ запись (P9b); initialize
guard silent, mark_initialized LAST, возврат Some(content);
get_element_by_id id VERBATIM, ответ VERBATIM включая Some(0)
(E2); handle_page_change строгий !== «selected» (case-sensitive).

Соглашения wire-фазы: Design A (thin legs) для find_best — SKIP-
лямбды (traverse/get_identification/is_valid_node) хост-
материализованы на FACT-ТАБЛИЦЕ (QUESTIONS.md:467 вариант (c) —
общий lambda-provider; решение записано в entry B114), видимые
ноги = per-site get_parent_node (H6 call-count mirror) + qsa-
счётчики (falsy «» → 0 БЕЗ ноги); get_selection_path — INLINE-
режим (порт материализует кластер сам; шов-ноги per-site reads
get_tag_name/get_id/get_class_list/get_parent_node/get_children/
css_escape/query_selector_all_count); Q0606 build — хост-шов
reversed-join (name-match-артефакт, якорь check_duplicates.rs:636
— документирован в entry); FIRE SPEC initialize_elements — box'ы
ловятся швом add_event_listener и fire'ятся хостом по fire-
записям (B159 персистентность — box'ы fire'ятся ПОВТОРНО; mm
ПЕРВЫЕ, затем mo; #relatedValueIndex — state-ячейка Rc<RefCell>);
update_path_text_field — CHAIN-WITNESS: шов get_selection вайрит
РЕАЛЬНЫЙ Q0599-порт с ОДНОЙ общей get_selection_path closure
(U6 — ДВЕ ноги get_selection_path в witness); handle-0 адаптер —
null-риды ног НЕ пишут (тихий Some/None); rAF host model (закрытие
печатает «request_animation_frame» и НЕМЕДЛЕННО исполняет box);
f64-дисциплина — результат через json_f64 (конечный целой → i64
lexical), ноги через Rust Display (целые без «.0»); bind-шов —
cursor по bind_answers (x2 bind_handle_select — РАЗНЫЕ объекты);
create_element — cursor по div_handles.

## Срез 88 (INTEGRATION-115): ZenBoosts-кластер слайс 4 — семья child (Q0662 didDestroy + Q0663 handleZapEvent + Q0664 addEventListeners + Q0665 removeEventListeners + Q0667 handleZapBarMessage + Q0668 hostWithoutPort + Q0669 getZapSelectors + Q0670 toggleZapMode + Q0671 isZapModeEnabled + Q0672 hasZapEntries + Q0673 matchingFocusSelectors + Q0675 startZappingOverlay + Q0676 startPickingOverlay + Q0677 onPickerSelection + Q0678 addZapSelector + Q0679 clearZapSelectors + Q0680 removeZapSelector + Q0681 tempShowZappedElement + Q0683 tempHideZappedElement + Q0686 disableZapMode + Q0687 sendZapBarUpdate + Q0688 sendToZapBar + Q0689 disablePickerMode + Q0690 sendNotify)

Четвёртый слайс ZenBoosts-кластера (решение скаута b113) —
семья ZenBoostsChild: двадцать четыре Rust-порта актора;
единицы совпадают (24 DONE-строки очереди против 24 портов;
5 NOT_STARTED-строк остаются). Источник —
ZenBoostsChild.sys.mjs (439 строк; класс ZenBoostsChild;
якоря — STATES :22-26, OVERLAY_EVENTS :28-35, PREVENTABLE_EVENTS
:39-62, ALL_EVENTS_SET :65-68, didDestroy :72-77, handleZapEvent
:79-86, addEventListeners :92-104, removeEventListeners :109-120,
handleZapBarMessage :178-193, hostWithoutPort :195-198,
getZapSelectors :206-213, toggleZapMode :215-236, isZapModeEnabled
:242-247, hasZapEntries :254-265, matchingFocusSelectors :271-280,
startZappingOverlay :282-297, startPickingOverlay :299-316,
onPickerSelection :318-320, addZapSelector :326-334,
clearZapSelectors :340-349, removeZapSelector :355-363,
tempShowZappedElement :365-373, tempHideZappedElement :375-383,
disableZapMode :385-397, sendZapBarUpdate :404-406, sendToZapBar
:415-421, disablePickerMode :423-434, sendNotify :436-438);
Rust — src/zen/boosts/child_ops.rs (1291 строк). Пропуски —
NOT_STARTED (слой 5, не трогать): Q0666 receiveMessage, Q0674
filter (canonical-name-collision), Q0682/Q0684/Q0685 forEach
(sweep-хелперы — B303-атрибуция; хелперы едут OPAQUE-швами
внутри DONE-портов temp_show/temp_hide). Ячеек — сто шесть.

Домен child (106 ячеек): send_notify x2 (типичный, с msg);
on_picker_selection x1 (селектор как msg); send_zap_bar_update
x2 (типичный, пустой); add_zap_selector x4 (дефолт-режим,
focus, null-домен, пустой домен); host_without_port x5 (с
портом, без порта, null, пустой, ведущее двоеточие);
is_zap_mode_enabled x7 (zap без режима, zap совпадение, zap
расхождение, picker short-circuit, none, пустой режим,
case-sensitive); handle_zap_event x5 (overlay-only,
preventable, оба члена, не-член, mousemove); send_to_zap_bar
x3 (объект, строка, ноль); clear_zap_selectors x5 (null
селекторов, пустой список, список, null-домен, пустой домен);
remove_zap_selector x4 (дефолт, focus, пустой селектор,
null-домен); get_zap_selectors x3 (валид, null-домен,
пустой домен); did_destroy x4 (zap, none, picker,
case-sensitive); add_event_listeners x2 (типичный, повтор);
remove_event_listeners x2 (флаг true, флаг false);
disable_zap_mode x5 (гард none, zap с overlay, zap без
overlay, picker-состояние, case-sensitive); disable_picker_mode
x4 (гард none, zap-состояние, picker-состояние, без overlay);
handle_zap_bar_message x7 (hover, unhover, unzape, гард
состояния, гард overlay, неизвестное имя, case-sensitive);
toggle_zap_mode x10 (тот же режим, иной режим, focus
совпадение, focus пусто, none-zap, picker-гард, none-focus-
совпадение, тот же режим focus, undefined-режим, none-focus-
пусто); has_zap_entries x9 (zap-гейт, focus игнорирует zap,
fallback-or, иной режим, null-селекторы, null refetch focus,
verbatim едет, focus-гейт, zap игнорирует focus);
matching_focus_selectors x5 (порядок, все null, throw
сходится, null данные, пустой список); start_zapping_overlay
x7 (гард zap, none-zap, picker-состояние, дефолт-режим,
focus-режим, case zap, пустой режим); start_picking_overlay
x3 (гард picker, zap-состояние, none-состояние);
temp_show_zapped_element x4 (типичный, в списке, пустой
селектор, накопление); temp_hide_zapped_element x3 (полный,
одиночный, пустой).

Классы вне трассировки (два — записаны в доки, не в трассы:
формат panic/исключение не выражает — прецеденты json_f64
и B241): (1) has_zap_entries zapSelectors-missing TypeError — JS
selectors?.zapSelectors.length БРОСАЕТся на non-null
селекторах без поля (пин B406 H8; порт-док child_ops.rs
:962-980 — throw HOST-side, НЕ зеркалится; хост поставляет
well-formed факты); (2) send_to_zap_bar try-CATCH drop —
тишина уничтоженного актора (оригинал :415-421 catch {} —
пин B300 U3a-U3d; Rust-шьвы TOTAL, drop-путь host-side).

Записанные квирки (не починены): is_zap_mode_enabled &&
short-circuit (несовпадение состояния — режим НЕ
сравнивается), !mode falsy-зеркало (None/«» —
безограниченная ветка), === case-sensitive; did_destroy
disable лишь строгого === ZAP, remove UNCONDITIONAL (пол
одной ноги), порядок disable ПЕРЕД remove; disable_zap_mode
гард === STATES.NONE лишь — ЛЮБОЕ иное состояние (picker
включая) берёт FULL-путь, гард-путь НЕ пишет ничего,
overlay?.tearDown optional-chain, payload {visible:false};
disable_picker_mode та же NONE-гард-форма БЕЗ zap-bar
сообщения, notify несёт явный msg ondisable;
handle_zap_bar_message двойной гард (state!==ZAP ||
!overlay — оба обнуляют ноги), switch БЕЗ default
(неизвестное имя — NO-OP), Hover/Unzap несут селектор,
Unhover — ничего; add_event_listeners полный 28-ноговый
свип — оба цикла unconditional, capture всегда true,
written-state возврат true; remove_event_listeners флаг
гейтит ЛИШЬ второй цикл (overlay-цикл всегда — пол 6 ног),
written-state возврат false НЕЗАВИСИМ от входного флага;
temp_show sweep-нога UNCONDITIONAL (стреляет ДАЖЕ когда
push гейтнут), dedup — повторный селектор дубликата НЕ
добавляет, порядок sweep ПЕРЕД push-гейтом; temp_hide
вложенный sweep-диспатч по ПОЛНОМУ снапшоту, reset
UNCONDITIONAL, пустой список — диспатч всё равно стреляет +
reset no-op; has_zap_entries mode GATE выбирает ногу —
иное измерение IGNORED, null-селекторы доезжают до шва;
matching_focus_selectors ?? [] схлопывание (null данные И
missing-поле дают EMPTY с нулём query-ног), try/catch
сходимость (брошенный селектор становится false), порядок
PRESERVES; start_zapping_overlay гард === STATES.ZAP лишь
(picker берёт full-путь), дефолт режима «zap» резолвится ДО
гейта, гейт строгий ===, zap-bar нога стреляет лишь на zap-
режиме; start_picking_overlay гард === STATES.PICKER лишь
(zap/none берут full-путь), notify несёт явный msg onenable,
component ids [] + bound callback host-side; send_to_zap_bar
name+data VERBATIM (любой тип), data flatten'ится в COMPACT
JSON (сортировка ключей — serde_json BTreeMap);
get_zap_selectors !domain FALSY-гард → null с нулём query-
ног; clear_zap_selectors селекторов-дефолт null ([] —
DISTINCT), режим REQUIRED, домен RAW; add/remove_zap_selector
режим-дефолт «zap», селектор+домен RAW; handle_zap_event
union-гейт (28-4 дубликата дедупятся Set-семантикой —
union-проверка зеркалит), не-член типа → ноль вызовов,
event_type едет как наблюдаемый прокси OPAQUE
event-маркера; toggle_zap_mode sameMode-сравнение ДО
disable (disable стреляет ДАЖЕ на sameMode-ноге), PICKER-
состояние early-exit, focus clear-path пропускает overlay,
matching-вызов no-arg (BARE), undefined-режим passthrough;
host_without_port split(":")[0], no-colon нога едет целым,
ведущее двоеточие → пустое.

Соглашения wire-фазы: B251 WRITTEN-state конвенция
(temp_show/temp_hide порты мутируют &mut Vec state-carrier —
wire рендерит POST-state как ногу zapped_elements_temp_shown:
{COUNT} — прецедент points:{N}; содержимое едет начальными
фактами + sweep-снапшот-ногой); sweep-хелперы
(sweep_set_unhide_attribute / sweep_remove_unhide_attributes)
едут OPAQUE-швами диспатча — внутренние query/set ноги
HOST-side, отдельного wire не имеют (Q0682/Q0684/Q0685
NOT_STARTED); sibling-швы диспатча — B255 BARE-конвенция
(composed-шов внутренних ног НЕ несёт; аргументы шва едут:
clear_zap_selectors:{list}, start_zapping_overlay:{mode|«null»},
matching_focus_selectors facts-flatten — вызов has_zap_entries);
send_notify ДВЕ формы — двуаргументная «send_notify:{topic}:
{msg|null}» и одноаргументная «send_notify:{topic}» (шьвы
toggle/start_zapping); generic D едет COMPACT JSON с
сортировкой ключей; ZapBarEntry — OPAQUE-маркер, едет COUNT
(entries:{N}); f64-дисциплина — NONE (в семье child НЕТ f64-
фактов — state machine строка/bool/u64); кодировки результата
— void → null, bool → true/false, Option<&str> → строка/null,
Option<u64> → число/null, Vec<String> → JSON-массив; логи —
локальный RefCell на каждый порт.

## Срез 89 (INTEGRATION-116): ZenBoosts-кластер слайс 5 — семья parent (Q0692 didDestroy + Q0694 setZapBarVisible + Q0695 observe) — ФИНАЛ кластера

Финальный слайс ZenBoosts-кластера по решению скаута b113 —
семья ZenBoostsParent (chrome-side близнец child): три Rust-
порта; единицы совпадают (3 DONE-строки очереди против 3
портов; 3 NOT_STARTED-строки остаются). Источник —
ZenBoostsParent.sys.mjs (218 строк; класс ZenBoostsParent;
якоря — OBSERVERS :14-18, ALLOWED_NOTIFY_TOPICS :23-28,
didDestroy :46-51, setZapBarVisible :58-79, observe :88-100,
receiveMessage :108-216); Rust — src/zen/boosts/parent_ops.rs
(198 строк). Остаток очереди — NOT_STARTED (слой 5; не трогаем):
Q0691/Q0693 forEach (canonical-name-collision), Q0696
receiveMessage (109 строк — носитель parent-side швов: child-
send ноги едут поверх него HOST-side). Ячеек — двенадцать.

Домен parent (12 ячеек): did_destroy x2 (типичный handle 101,
вариация handle 7 — U1d); set_zap_bar_visible x6 (скрытие с
баром, скрытие без бара, show-noop, show null-браузер, show
родитель-present, полный show); observe x4 (update, disable-
zap, disable-picker, неизвестная тема — NO default).

Класс вне трассировки (один — записан в доки, не в трассы):
U1e ПОВТОРИМОСТЬ — второй вызов did_destroy стреляет ещё
четырьмя ногами (once-гарда нет); single-call формат трассы
повтор не несёт (порт-фаза b304 U1e запинила на уровне
юнита; прецеденты json_f64/B241).

Записанные квирки (не починены): did_destroy — БЕЗ гардов
(U1a — teardown всегда стреляет всеми тремя remove-ногами),
порядок ног = порядок объявления OBSERVERS (U1b), аргумент
диспатча СТРОГО false (U1c), handle едет VERBATIM в каждую
remove-ногу (U1d), повторимость (U1e — доки);
set_zap_bar_visible — скрытие удаляет ЛИШЬ при наличии
бара (?. optional-chain — U2a) и пишет null ВСЕГДА (host-
side), show при уже имеющемся баре — NO-OP (гард 2 — U2c),
!browser || parent SHORT-CIRCUIT (null-браузер уходит ДО
опроса родителя; parent_present подаётся авансом — U2d,
наблюдаемой разницы нет), полный show — РОВНО ЧЕТЫРЕ ноги
по порядку (create «zen-zap-bar» / assign browser / assign
actor / insert «afterend» — U2f/U2g), порядок присваиваний
browser ПЕРЕД actor (U2h), insert-шов получает BROWSER-
handle как receiver (U2i — parentNode-read резолвится
host-side внутри шва-замыкания); observe — три отображения
ТОЧНЫЕ (U3a-U3c), одна нога на известную тему, switch БЕЗ
default (неизвестная тема — NO-OP, U3d), subject МЁРТВ в
теле JS (B226 signature-fidelity — U3e), имена сообщений
VERBATIM (U3f). Соглашение ведущего-# (B171):
#setZapBarVisible → set_zap_bar_visible; записи поля #zapBar
HOST-side (B251/B287 — ноги вскрывают путь точно).

Соглашения wire-фазы: remove_observer:{handle}:{topic} —
двухаргументная FFI-форма (прецедент boosts_editor uninit
Q0453 — self-handle едет во ВСЕ ноги); set_zap_bar_visible
:{bool} — B255 BARE (аргумент диспатча едет: строго false);
show-ноги remove_zap_bar:{bar} / create_element:{tag} /
assign_browser:{bar}:{browser} / assign_actor:{bar}:{actor}
/ insert_adjacent_element:{browser}:afterend:{bar} — create-
тег едет (прецедент selector_ops create_element);
GENERATED bar-handle едет фактами (generated_bar) и
низходящими ногами (прецедент glance generated-uuid);
send_async_message:{name} — одноаргументный actor-шов (полное
имя сообщения едет); f64-дисциплина — NONE (в семье parent
НЕТ f64-фактов — state machine bool/u64); кодировка
результата — ВСЕ порты VOID → null; логи — локальный
RefCell на каждый порт.

## Срез 90 (INTEGRATION-117): семья ZenMediaController слайс 1 —
формат времени + алгебра карт (Q1917 formatSecondsToTime +
Q1936 frontCard / Q1937 orderedCards / Q1938 hasVisibleCards /
Q1939 sharingCardForBrowser / Q1940 cardForBrowser)

Первый слайс новой семьи после ZenBoosts — порт-модуль
src/zen/media/lib.rs (858 строк), оригинал
ZenMediaController.sys.mjs (830 строк; класс ZenMediaController;
якоря — formatSecondsToTime :290-305, frontCard :548-550,
orderedCards :552-555, hasVisibleCards :557-559,
sharingCardForBrowser :561-567, cardForBrowser :569-575).
Единицы совпадают: 6 DONE-строк очереди против 6 портов.
Остаток очереди — NOT_STARTED (слой 5; не трогаем): 16
уникальных имён (initListeners / setHidden / onTabSelect /
updatePosition / teardown / destroy / init / ...). Ячеек —
двадцать девять.

Домен семьи (29 ячеек): format_seconds_to_time x8 (типичный
83 → «1:23», zero-гард, NaN-гард, hours-ветка 3661 → «1:01:01»,
Math.ceil 1.2 → «0:02», отрицательный -5 → «0:00», -inf →
«0:00» — СХОЖДЕНИЕ, +inf — ЯЧЕЙКА ДИВЕРГЕНЦИИ «inf:NaN:NaN»);
front_card x5 (первая видимая, скрытая голова, все скрыты,
пусто, одиночная 77); ordered_cards x3 (типичный, пусто,
одиночная); has_visible_cards x4 (первая видимая, видимый
хвост, все скрыты, пусто); sharing_card_for_browser x5
(совпадение, первое-выигрывает, non-sharing пропускает id,
нет совпадения, пусто); card_for_browser x4 (совпадение,
первое-выигрывает, нет совпадения, пусто).

Вне трассировки — один класс (доки-запись, не трасса):
-0 ФОРМА — JSON call fact не несёт -0 (JSON.stringify(-0) =
«0»; конвенция f64_from_call).

Записанные квирки (не починены): format_seconds_to_time —
falsy/NaN-гард «0:00» (U1a), нормализация Math.ceil +
Math.max(0, ...) — отрицательный и -inf схлопываются в ноль
(U1b), hours-ветка h:mm:ss с ВЫРОВНЕНными минутами и
секундами, а m:ss-ветка — МИНУТЫ БЕЗ ВЫРАВНИВАНИЯ
(асимметрия padStart — U1c), +inf ДИВЕРГЕНЦИЯ: Rust Display
«inf:NaN:NaN» против JS «Infinity:NaN:NaN» (U1d — RECORDED,
NOT fixed — traced; прецедент «-0» / zero_length);
front_card — REVERSAL #orderedCards, новые первыми (U2a) +
find-шорткат (U2b); ordered_cards — REVERSED-КОПИЯ, Map не
трогается (U3a); has_visible_cards — INSERTION-порядок, НЕ
reversal (асимметрия с front_card: оба читают один #cards
Map — U4a — RECORDED) + some-шорткат (U4b);
sharing_card_for_browser — && SHORT-CIRCUIT: non-sharing
карта НИКОГДА не доходит до browser-id чтения (счётчики швов
пинят — U5a) + insertion-порядок (U5b); card_for_browser —
insertion-порядок (U6a).

Соглашения wire-фазы: is_hidden:{card} / is_sharing:{card} /
card_browser_id:{card} — предикат-шьвы (прецедент child_ops
query_selector_match — имя предиката + аргумент); front_card
переиспользует порт ordered_cards (reversal #orderedCards —
новые первыми); f64-дисциплина — MARKER-декод («nan» / «inf» /
«-inf»; конвенция f64_from_call, имя переиспользовано —
cp-счётчик берёт уникальные имена); кодировка результата —
String / Option<u64> (Number|Null) / Vec<u64> (Array) / Bool;
логи — локальный RefCell на каждый порт. Соглашение
ведущего-# (B171): #orderedCards → ordered_cards и далее по
приватным геттерам/методам семьи.

## Срез 91 (INTEGRATION-118): семья ZenWindowSync слайс 1 —
синк-инфраструктура (16 портов: Q2095 browserWindowsList /
Q2096 firstSyncedWindow / Q2097 init / Q2098 uninit / Q2099 log /
Q2103 newTabSyncId / Q2104 runOnAllWindows / Q2105
runOnAllWindowsAsync / Q2108 addSyncHandler / Q2109
removeSyncHandler / Q2110 handleNextEventInternal / Q2112
getItemFromWindow / Q2113 maybeSyncAttributeChange / Q2115
syncTabSubtitle / Q2119 enqueueSwap / Q2120 withTabSwapInFlight)

Семья разрезана на два батча по house-паттерну (кластеры
режутся слайсами 10-16 портов): порт-модуль
src/zen/sessionstore/zen_window_sync.rs (870 строк — 25 портов
слайсов 1+2) плюс zen_window_sync_handlers.rs (7 портов
слайса 2); оригинал ZenWindowSync.sys.mjs (1816 строк; класс
ZenWindowSync). Сверка единиц: 32 DONE-строки очереди против
32 портов семьи; слайс 1 закрывает 16 инфраструктурных портов.
Хвост очереди NOT_STARTED (слой 5) остаётся нетронутым: 38
строк. Ячеек — сорок семь.

Ячейки слайса (47): browser_windows_list x2 (типичный
[11,22,33], пусто); first_synced_window x3 (типичный → 11,
одиночная 77, пусто → null); init x2 (не-инициализирован →
true + две add_observer-ноги; уже инициализирован — guard, 0
ног); uninit x2 (зеркало); log x3 (включён → payload
["ZenWindowSync:", "alpha", "beta"] + emit-нога; выключен —
тишина; пустые args — только префикс); new_tab_sync_id x4
(типичный «1700000000000-abc-def»; len2/len1/len0 —
хвостовое дефис); run_on_all_windows x4 (первая truthy —
early return; ни одной truthy — null, все visited; identity
skip aWindow=22; closing skip); run_on_all_windows_async x3
(типичный; identity skip; closing skip); add_sync_handler x3
(falsy — 0 ног; existing — только has; new — has+add);
remove_sync_handler x2 (delete без гарда);
handle_next_event_internal x4 (существует — dispatch;
отсутствует — Err-сообщение; пустой тип; falsy-результат едет
как есть); get_item_from_window x4 (null id; пустая строка;
типичный «tab-1»; квирк «0»); maybe_sync_attribute_change x3
(present — has+get+set; present+null — set с null; absent —
has+remove); sync_tab_subtitle x4 (subLabel есть; null →
дефолт; «» → дефолт; target absent); enqueue_swap x2 (порядок
ног then→catch→setQueue, возврат — оригинальный swap-хендл);
with_tab_swap_in_flight x2 (add→callback→delete, результат
едет).

Вне трассировки — классов ноль: f64-операнд в слайсе нет
вовсе (порты несут u64-хендлы, строки и bool — MARKER-декод
не нужен).

Квирки — записаны, не починены: run_on_all_windows/async —
identity-нога шорткачит чтение _zenClosingWindow (запись
aWindow НИКОГДА не получает ногу is_closing — U1a); truthy
early return — фикстуры-коллбэки TRUTHY или отсутствуют,
модель presence равна модели truthiness (U1b);
add_sync_handler — ||-цепочка: falsy-хендл не доходит до has
(U2a); remove_sync_handler — асимметрия, гарда нет (U2b — это
JS-ова); handle_next_event_internal — шаблон on_{type}
порт-owned, сконструированное имя на обоих швах (canon #32),
throw-сообщение VERBATIM, результат dispatch едет как есть —
falsy проходит (U3a/U3b); get_item_from_window — «0»
непустая строка → TRUTHY → lookup выполняется (U4a);
maybe_sync_attribute_change — аргумент getAttribute
вычисляется раньше setAttribute (left-to-right), значение
едет как Option — null не перепроверяется (U5a);
sync_tab_subtitle — truthiness-fallback subLabel ||
«zen-default-pinned»: и null, и «» схлопываются в дефолт
(U6a); enqueue_swap — возвращается оригинальный swap-хендл, а
не catch-цепочка (U7a); with_tab_swap_in_flight — FINALLY-
delete выполняется всегда (U8a); init/uninit — флаг
ставится/снимается ДО цикла OBSERVING, топик-список VERBATIM
по порядку (U9a); log — префикс «ZenWindowSync:» VERBATIM
(хвостовое двоеточие) (U10a); new_tab_sync_id — шаблон
вычисляется слева направо (штамп первым), slice(1,-1) снимает
скобки — короткая строка схлопывается в «» (U11a).

Конвенции ног wire-фазы: оконный фильтр — is_closing:{win} /
callback:{win}; множество хендлеров — has:{h} / add:{h} /
delete:{h}; диспетчерское ядро — handler_exists:{on_type} /
dispatch:{on_type} (сконструированное имя на ОБОИХ швах);
DOM-шьвы — get_element_by_id:{win}:{id} /
has_attribute:{it}:{name} / get_attribute:{it}:{name} /
set_attribute:{it}:{name}:{value} /
remove_attribute:{it}:{name} / query_selector:{it}:{selector} /
set_l10n_args:{win}:{target}:{value} — двухаргументная
FFI-форма (прецедент parent_ops remove_observer);
наблюдатели — add_observer:{topic} / remove_observer:{topic};
очередь swap — queue_then / queue_catch:{swap} / set_queue:{q};
in-flight — add_inflight:{tab} / callback / delete_inflight:{tab}.
Кодировка Result<R, String> (Q2110) зафиксирована пробой-
свидетелем: Ok → значение как есть, Err → VERBATIM-сообщение
как строка результата (существующего wire-прецедента для
Result на уровне порта не было — Result в share_dialog живёт
на стороне швов). Имена хелперов переиспользованы (f_u64 /
f_str / f_bool / f_opt_str / f_opt_u64 / f_str_array / map_of —
cp-числитель считает уникальные имена). Ведущий-# (B171)
сброшен: #browserWindowsList → browser_windows_list и далее
по приватным методам семьи.
## Срез 92 (INTEGRATION-119): семья ZenWindowSync слайс 2 —
синк-STATE + EVENTS (16 портов: Q2118 syncItemForAllWindows /
Q2130 getActiveTabFromOtherWindows / Q2133
delegateGenericSyncEvent / Q2134 getTabEntriesFromCache /
Q2135 maybeFlushTabState / Q2137 setPinnedUrl /
Q2138 setPinnedInitialState / Q2139 propagateWorkspacesToAllWindows
/ Q2144 on_ZenTabIconChanged / Q2145 on_ZenTabLabelChanged /
Q2148 on_TabMove / Q2151 on_TabAddedToEssentials /
Q2152 on_TabRemovedFromEssentials / Q2160 on_TabGroupMoved /
Q2161 on_TabGroupUpdate / Q2162 on_TabUngrouped)

Слайс 2 семьи ZenWindowSync (слайс 1 закрыт INTEGRATION-118):
девять портов в zen_window_sync.rs (Q2118/Q2130/Q2134/Q2135/
Q2137/Q2138/Q2139/Q2151/Q2152) плюс семь портов в
zen_window_sync_handlers.rs (Q2133/Q2144/Q2145/Q2148/Q2160/
Q2161/Q2162). Хвост очереди NOT_STARTED (слой 5) остаётся
нетронутым: 38 строк. Ячеек — сорок четыре.

Ячейки слайса (44): sync_item_for_all_windows x4 (типичный —
item-then-sync ноги по окнам; closing skip; identity-only — 0
ног кроме run; flags combined); get_active_tab_from_other_windows
x5 (типичный hit → 202; первый filter-false второй true;
filter-true на отсутствующем item — undefined FALSY — цикл
продолжается; falsy-id guard — 0 DOM-ног; identity-only);
delegate_generic_sync_event x4 (флаг выключен — &&-шорткат, 0
is_pinned-ног; pinned true; pinned false — early return; flags
combined); get_tab_entries_from_cache x6 (нет браузера — 1 нога;
cache miss; нет history; entries absent; квирк пустые entries —
clone; полный clone); maybe_flush_tab_state x3 (нет браузера —
resolved; pending — resolved; flush — flushed); set_pinned_url x2
(типичный — log + делегация; нет метки — title null);
set_pinned_initial_state x4 (типичный — два окна; closing skip;
нет item — 0 write-ног; null-поля);
propagate_workspaces_to_all_windows x3 (типичный; все closing;
частичный closing); on_zen_tab_icon_changed x3 (visible — edit +
delegate ICON; not visible; target missing);
on_zen_tab_label_changed x2 (visible — delegate LABEL; not
visible); on_tab_move x2 (типичный — delegate MOVE + resolve;
void-результат); on_tab_added_to_essentials x1 +
on_tab_removed_from_essentials x1 (чистый pass-through);
on_tab_group_moved x1 (pass-through); on_tab_group_update x2
(комбинированный флаг 3); on_tab_ungrouped x1 (только resolve).

Вне трассировки — классов ноль: f64-операнд в слайсе нет вовсе
(порты несут u64-хендлы, строки, bool и u32-флаги — MARKER-декод
не требуется).

Квирки — записаны, не починены: get_tab_entries_from_cache —
условие проверяет ENTRIES (пустой массив TRUTHY), но CLONE
клонирует HISTORY — асимметрия condition/clone-target (U1a);
maybe_flush_tab_state — ||-шорткат: отсутствующий браузер не
доходит до чтения атрибута (U2a); sync_item_for_all_windows —
identity-skip PLAIN (окно aWindow НИКОГДА не получает ногу
is_closing — прецедент Q2104) (U3a); get_active_tab_from_other_windows
— filter-true на отсутствующем item возвращает undefined
(FALSY) — цикл продолжается (key edge :1135-1137) (U4a);
delegate_generic_sync_event — &&-шорткат: флаг false не доходит
до чтения pinned (U5a); on_zen_tab_icon_changed — гард есть
ОДИН truthy-bool read (отсутствующий target не читает
свойство); асимметрия с label-братом — edit-нога получает
TARGET (U6a); on_tab_move — делегат первым, результат
сбрасывается (шьв void), возвращается Promise.resolve() (U7a);
on_TabAddedToEssentials/on_TabRemovedFromEssentials/
on_TabGroupMoved — чистый pass-through, результат едет (U8a);
on_TabGroupUpdate — комбинированный флаг ICON|LABEL = 3
вычисляется внутри порта (U9a); on_TabUngrouped — комментарий-
блок: on_TabMove берёт на себя позицию, событие всё равно уходит
live-папкам; только Promise.resolve() (U10a);
set_pinned_initial_state — aWindow NULL: identity-нога никогда
не пропускает (U11a).

Конвенции ног слайса 2: делегирующие порты — run-seam нога
run_on_all_windows:{a_window|«null»} (Q2138/Q2139 несут NULL —
identity никогда не пропускает); per-window ноги
get_item_from_window:{win}:{id} /
sync_item_with_original:{a_item}:{target|«null»}:{win}:{flags} /
set_initial_state:{target}:{url}:{title|«null»}:{image|«null»} /
propagate_workspaces:{win}:{workspaces} — поля entry
вкладываются в ногу (flatten); Q2130
композирует реальный Q2112-порт (falsy-id guard — братский) +
фильтр-шьв filter:{item|«null»}; семья хендлеров —
contents_visible:{target} / maybe_edit_all_tabs_entry_image:
{target} / delegate_generic_sync_event:{event}:{flag} (флаги
VERBATIM: MOVE=4, ICON=2, LABEL=1, ICON|LABEL=3) / resolve /
on_tab_move:{event}; кэш-ноги linked_browser:{tab} /
permanent_key:{browser} / cache_get:{key} / history_of:{state} /
entries_of:{history} / clone_into:{history}; flush-ноги
linked_browser:{tab} / has_attribute:{tab}:pending /
flush:{browser}. Кодировки результата зафиксированы пробой-
свидетелем: TabEntriesFromCache Cloned(h) → {"cloned": h},
Empty → {"entries": []}; FlushTabStateOutcome Resolved →
{"resolved": true}, Flushed(h) → {"flushed": h}; void-порты →
null; pass-through-порты → значение фикстуры.
## Срез 93 (INTEGRATION-120): семья ZenSpace.mjs слайс 1 —
event-guard/attribute-getter/overflow/static-markup кластер
(16 портов: Q2523 moveTabToButtonMarkup / Q2524
inheritedAttributes / Q2526+Q2527+Q2528+Q2530 addEventListener —
ОДИН dispatch-порт на ЧЕТЫРЕ site-регистрации / Q2529
tabPinCallback / Q2531 active / Q2532 set active / Q2533
hasPinnedTabs / Q2534 hasCollapsedPinnedTabs / Q2535
#updateOverflow / Q2536 #dispatchEventFromScrollbox / Q2537
overflows / Q2538 handleEvent / Q2539 workspaceUuid / Q2543
newTabButton / Q2544 #scrollToTabButton / Q2547
followOwnOverflow)

Слайс 1 семьи ZenSpace.mjs («остаток spaces» — 45 DONE-строк
очереди нарезаны на три слайса по house-паттерну 10-16 портов;
слайсы 2-3 впереди). Все шестнадцать портов живут в
zen/spaces/space_element.rs; зеркало collapsible_pins.rs
(класс nsZenCollapsiblePins: group_container/group_start_element/
toggle) подключается в слайсе 2. Wire-файл — НОВЫЙ
wirings/space_element.rs (префикс портов space_element_*; имя =
главный mirror семьи — прецедент window_sync). Хвост очереди
(NOT_STARTED, слой 5; отложенные вопросы B128) остался целым:
Q2519/Q2520/Q2525/Q2546. Ячеек — тридцать девять.

Ячейки слайса (39): move_tab_to_button_markup x1 (pure
константа — VERBATIM-шаблон 232 символа, 0 ног);
inherited_attributes x1 (pure константа — одна пара
{".zen-workspace-tabs-section": "zen-workspace-id=id"}, 0 ног);
add_event_listener x9 (name_dblclick pinned/unpinned;
icon_dblclick pinned — EARLY-return QUIRK (None раньше
stopPropagation) / unpinned; click button=0 pinned/unpinned +
button=1 pinned — STRICT-гард кнопки; tabclose pinned/unpinned);
tab_pin_callback x1 (одна нога check_pins_existence); active x2
(присутствие/отсутствие атрибута); set_active x2 (true-нога
set_attribute:active:true / false-нога remove_attribute:active —
и update_overflow-нога на ОБЕИХ ветках); has_pinned_tabs x2 +
has_collapsed_pinned_tabs x2 (атрибутные пробы); update_overflow
x3 (нет scrollbox — 0 ног; overflow; underflow);
dispatch_event_from_scrollbox x2 (overflow/underflow);
overflows x2 (true/false); handle_event x2 (active — нога
делегации; inactive — 0 ног); workspace_uuid x2 (типичный id;
пустой id — passthrough); new_tab_button x2 (нашёл/не нашёл);
scroll_to_tab_button x3 (кэш-hit — 0 ног запроса; nullish-кэш +
запрос нашёл; nullish-кэш + запрос null — QUIRK повторного
запроса); follow_own_overflow x3 (target == scrollbox; foreign
target; альтернативные хендлы).

Вне трассировки — ноль классов: f64-операндов в слайсе нет
(порты несут строки, bool и u64-хендлы — MARKER-декод не
требуется).

Квирки — записаны, не починены: addEventListener icon_dblclick —
pinned-ветка уходит в EARLY-return (None) раньше stopPropagation
— асимметрия с name-site, где stopPropagation срабатывает (U1a);
set_active — #updateOverflow срабатывает БЕЗУСЛОВНО на обеих
ветках (запись :346) (U2a); dispatch_event_from_scrollbox —
пустой options-объект new CustomEvent(type, {}) (запись :369)
(U3a); workspace_uuid — гарда нет вовсе, пустой id едет как
есть (запись :382-384) (U4a); scroll_to_tab_button — ??=-шорткат
на non-nullish кэше, а NULL-результат запроса остаётся nullish —
следующий вызов делает повторный запрос (U5a); имена атрибутов
VERBATIM без дефисов («haspinnedtabs», «collapsedpinnedtabs») —
написание в ведении порта (U6a).

Конвенции ног слайса 1: attribute-пробы едут ногой
has_attribute:{name} — имена VERBATIM и без дефисов (нога несёт
то, что порт реально передал); set_active —
set_attribute:active:true / remove_attribute:active и ЗАТЕМ нога
update_overflow (порядок ног пинит квирк); update_overflow —
scrollbox-гард (отсутствующий scrollbox — 0 ног, early return
:358-360) + branch-нога dispatch_event:overflow /
dispatch_event:underflow; dispatch_event_from_scrollbox —
dispatch_custom_event:{type}:true (хвостовой TRUE пинит пустой
options-объект); field-reads — read_scrollbox_overflowing /
read_element_id (конвенция B122 name-after-field); queries —
query_selector:{selector}, селекторы VERBATIM
(«#tabs-newtab-button» с решёткой,
«.zen-workspace-scroll-to-tab» с точкой); handle_event —
delegate_tab_container_event:{event} только под active-гардом
(inactive-ветка не делегирует ничего); follow_own_overflow —
нога follow только под STRICT target-identity гардом
(event.target === this.scrollbox); tab_pin_callback — одна нога
check_pins_existence. Кодировки результата зафиксированы пробой-
свидетелем: pure-константы несут ЗНАЧЕНИЕ (markup-шаблон —
232 символа VERBATIM; список пар); add_event_listener —
VERBATIM-имя rust-варианта SpaceEventEffect («None»,
«StopPropagation», «StopPropagationAndChangeIcon»,
«StopPropagationAndTogglePins», «TabPinCallback»); void-порты →
null; getter-порты → bool / строка / Option<u64> (null =
отсутствует). Ведущий-# (B171) сброшен: #updateOverflow →
update_overflow и далее по приватным геттерам семьи. Имена
хелперов переиспользованы (f_u64 / f_bool / f_str / f_opt_u64 /
map_of — cp-числитель считает уникальные имена).
## Срез 94 (INTEGRATION-121): семья ZenSpace.mjs слайс 2 —
scroll-to-tab lifecycle + actions/popup + rename/pins + зеркало
collapsible-pins (16 портов = 16 DONE-строк очереди: Q2516
connectedCallback / Q2517 groupContainer / Q2518
groupStartElement / Q2521 toggle — зеркало nsZenCollapsiblePins
:12-50 / Q2540 onIndicatorRenameFinished / Q2541 onActionsCommand
/ Q2542 handlePopupHidden / Q2545 #setupScrollToSelectedTab /
Q2548 disconnectedCallback / Q2549 #watchSelectedTab / Q2550
#canOfferScrollToTab / Q2551 #onSelectedTabVisibility / Q2552
#showScrollToTab / Q2553 #anchorScrollToTab / Q2554
#hideScrollToTab / Q2562 checkPinsExistence). Wire-файл тот же
(wirings/space_element.rs — плюс шестнадцать wire-имён; хелпер
f64_from_call — копия имени (zap_dissolve / share_dialog /
media_controller / boosts_manager — cp-счётчик берёт уникальные
имена), animate_digest_leg — новый хелпер; алиас
TabObserverCallback — не fn, cp не растёт). Ячеек —
шестьдесят один.

Слайс 2 семьи («остаток spaces» — 45 DONE-строк нарезаны на три
слайса; слайс 1 закрыт b120 — 19 строк / 16 портов / 39 ячеек;
впереди слайс 3 — десять строк: paste/gradient/theme + markup
Q2522 + openMoveTabsToWorkspacePanel Q2564). Хвост очереди
(NOT_STARTED, слой 5; вопросы-отложения B128) не тронут:
Q2519/Q2520/Q2525/Q2546.

Ячейки слайса (61): setup_scroll_to_selected_tab x5 (typical —
регистрационная последовательность + финальный follow();
click_guard_pass / click_guard_fail — constructed
click-handler читает выбранный таб В МОМЕНТ КЛИКА;
observer_empty — пустой срез entries.at(-1) → null;
observer_last_entry); watch_selected_tab x6 (switch_tab —
строгое сравнение смены: старый таб отслеживается КОГДА ИСТИННО
(null-skip квирк) + сброс флага видимости; same_tab; offer_lost
— canOffer → null; no_observer — ноль эффектов; null_to_null;
old_null_change); can_offer_scroll_to_tab x7 (pass; show_false;
not_active; no_owner; owner_hidden; id_mismatch — гард
Пропускает scrollbox-шов; id_absent — getAttribute null никогда
не равен id); on_selected_tab_visibility x8 (intersecting;
cannot_offer; entry_absent — mark коротко замыкается;
glance_closing; never_was_visible; not_overflowing;
show_down_null_icon — getIcon(watchedTab) ?? "" → пустота;
show_up_equality — <= включительно, равенство едет «up»);
show_scroll_to_tab x4 (animate_down / animate_up — from = ±10 по
строгому сравнению direction === "up"; reduce_motion —
VERBATIM-пара removeProperty «transform»/«opacity»; was_shown —
ранний возврат без анимации и без removeProperty);
anchor_scroll_to_tab x5 (typical; nan; inf; negative_half_tie —
ties toward +inf (-2.5 → -2); negative_zero — diff -0.5 →
js_round → -0.0 → «0px»); hide_scroll_to_tab x5
(direction_up_matching; direction_absent — отсутствующий
атрибут берёт +10-ногу; reduce_motion; stale_seq — .then()-
гард пропущенного seq; not_shown — ноль эффектов);
on_actions_command x2 (typical; alt_handles);
handle_popup_hidden x2 (matching — строгий identity-гард
event.target !== popup → тишина; mismatch); connected_callback
x2 (typical; alt_handles — фиксированная тройка эффектов без
гарда); on_indicator_rename_finished x3 (typical; whitespace —
пробел берёт ПОЛНЫЙ путь, trim НЕТ; empty — ноль эффектов);
check_pins_existence x3 (greater — строгий >, пишет
«haspinnedtabs»/«true»; equal — РАВЕНСТВО попадает в ELSE-ногу;
less); group_container x2 + group_start_element x2 + toggle x1
(зеркала — RUST-наблюдаемое).

f64-дисциплина приехала (слайс 1 не нёс вовсе): операнды
anchor/visibility едут MARKER-строками («nan»/«inf»/«-inf» —
JSON не несёт не-конечные значения); -0 класс НЕ трассится
(JSON.stringify(-0) = «0») — пинится арифметикой (diff -0.5 →
js_round → -0.0 → «0px»); округление и рендеринг — на стороне
ПОРТА (js_round: ties toward +inf; js_px: -0 → «0px», NaN →
«NaNpx», inf → «Infinitypx»), wire лишь декодирует facts.

Квирки — записаны, не починены: зеркало nsZenCollapsiblePins —
groupContainer / groupStartElement возвращают поле spaceElement
(НЕ pinnedTabsContainer / querySelector), toggle →
set_collapsed(true) в пустое тело стаба → НОЛЬ наблюдаемого
(расхождение от JS setAttribute + super +
_invalidateCachedVisibleTabs записано — трейсы пинят
RUST-наблюдаемое); canOfferScrollToTab — owner-resolution
getTabOrGlanceParent СТРОГО ПЕРВЫЙ и безусловно (:497 квирк),
конъюнкция из шести условий коротко замыкается по порядку
(проверки полей прежде !!owner, прежде .hidden, прежде
STRICT-сравнения workspace-id); onSelectedTabVisibility —
MARK-THEN-HIDE (mark entry?.isIntersecting срабатывает, даже
когда гард сразу прячет; отсутствующий entry коротко замыкает
mark); showScrollToTab — seq POST-инкремент (СБРОШЕН —
срабатывает ДАЖЕ на wasShown-ноге); hideScrollToTab — seq
PRE-инкремент (ЗАХВАЧЕН для .then()-гарда stale-seq:
несовпадение ЗАХВАЧЕННОГО seq с ТЕКУЩЕМ полем Пропускает
button.hidden = true); checkPinsExistence — строгий > (Equality
попадает в ELSE: сначала remove атрибута, ВТОРЫМ делегат
collapsiblePins.collapsed = false); onIndicatorRenameFinished —
AWAIT save линеаризован на вызове (QUESTIONS #28 — ЗАКРЫТ),
гард newName === "" (trim НЕТ); disconnectedCallback — два
optional-chain шва в пинящем порядке (abort → disconnect),
каждое поле может быть null отдельно (B126 ?.-прецедент).

Конвенции ног слайса 2: drive-факт «setup»/«click»/«observer»
выбирает фазу ячейки — click/observer-ноги едут ПОСЛЕ
регистрационной последовательности (порт возвращает первым,
wire дёргает захваченный box — constructed-замыкания захват
через швы Option<Box>); animate-нога —
animate_scroll_to_tab:{button}:{Variant}:{opt_fields}:
{transform_from}>{transform_to}:{opacity_from}>{opacity_to}
(transform-строки AS-IS, opacity-пара Rust Display: 0.0 → «0»,
1.0 → «1»; Spring → «0.42:0.2», EaseIn → «0.12»); CSS-кастомные
свойства --zen-scroll-to-tab-top / --zen-scroll-to-tab-bottom —
VERBATIM; l10n-id тоста «zen-workspace-renamed-toast» —
VERBATIM (НЕ newName); якорь popup «after_start» VERBATIM;
attribute-пробы и remove — VERBATIM-имена без дефисов.
Итоговые кодировки: void-порты несут null; getter-порты —
булево, строку либо Option<u64> (null означает отсутствие);
connected_callback — три эффекта в пинящем порядке.
## Срез 95 (INTEGRATION-122): семья ZenSpace.mjs слайс 3 —
paste-and-search кластер + gradient/theme-стили + markup-константа
+ открывалка move-tabs popup (10 портов = 10 DONE-строк очереди:
Q2522 markup / Q2555 #setupNewTabPasteAndSearch / Q2556
#watchNewTabPasteModifier / Q2557 onKey / Q2558
#unwatchNewTabPasteModifier / Q2559 #offerNewTabPasteAndSearch /
Q2560 #previewClipboard / Q2561 onGradientCacheChanged / Q2563
clearThemeStyles / Q2564 #openMoveTabsToWorkspacePanel). Wire-файл
тот же (wirings/space_element.rs — плюс десять wire-имён; хелперы
НЕ новые: f_u64 / f_bool / f_str / f_opt_u64 существующие, map_of
не задействован). Ячеек — тридцать четыре.

Слайс 3 ЗАКРЫВАЕТ семью ZenSpace.mjs: 42/42 порта, 45/45
DONE-строк (слайс 1 — 19 строк / 16 портов / 39 ячеек; слайс 2 —
16 / 16 / 61; слайс 3 — 10 / 10 / 34). Хвост очереди (NOT_STARTED,
слой 5; вопросы-отложения B128) не тронут: Q2519/Q2520/Q2525/Q2546.

Ячейки слайса (34): markup x1 (template_constant — result несёт
2584-символьный VERBATIM-шаблон, zero legs; прецедент b120
move_tab_to_button_markup x1); setup_new_tab_paste_and_search x1
(typical — две регистрации кнопки в пинящем порядке
mouseenter/LeaveUnwatch); watch_new_tab_paste_modifier x2
(first_enter — offer ПЕРВЫЙ + контроллер + три регистрации
keydown/keyup/blur; already_watching — offer + РАНИЙ ВОЗВРАТ,
ноль контроллера/регистраций); on_key x2 (accel_down / accel_up);
unwatch_new_tab_paste_modifier x2 (abort_present — abort +
offer:false; abort_null — offer:false ONLY); offer x6
(offer_fresh — 6 ног; offer_noop_present — guard-тишина;
empty_flip_removal — QUIRK !!clipboard: true + "" -> false;
empty_flip_silence; false_present; false_absent); preview x7
(collapse_typical; leading_trailing; all_whitespace; empty;
cap_ascii_250 — 250 -> 200; cap_cyrillic_250; mixed_collapse_cap —
порядок collapse-THEN-cap); gradient x7 (no_workspace — 0 ног;
implicit_ignores_dark — ""-схема; explicit_dark; explicit_light;
cache_hit_silence — 1 нога; cache_miss_changed; order_insertion —
3 entries); clear x1 (typical — 4 ноги fixed-секвенции);
open_move x5 (closest_null — вызов ДО гарда; zero_workspaces —
7 ног; two_workspaces — 13; command_fires — +2 run-ноги;
popuphidden_fires — +remove_attribute).

f64-класса в слайсе 3 НЕТ (строки/булевы/u64-хендлы — MARKER-декод
b121 не нужен). Астрал/NEL-классы preview-капа НЕ трассируются —
новая класс-символов в репо запрещена safe-набором; пинятся на
порт-фазе (B127: P5f NEL не \s-класс, P5k астрал = 2 UTF-16 units,
обрыв пары -> U+FFFD display-equivalent FINDINGS). Прецедент -0
класса b121: documented, NOT traced. Cap-ячейки покрыты BMP:
ASCII 250 -> 200, кириллица 250 -> 200.

Квирки — записаны, не починены: watchNewTabPasteModifier —
enter-leg offer СТРОГО ПЕРВЫЙ (до abort-гарда: существующий watch
всё равно re-off-ит состояние модификатора); unwatch —
offer(false) БЕЗУСЛОВНО (даже без abort — ?.-skip только для
abort-шава); offer — shouldOffer = !!clipboard (ПУСТОЙ буфер
переворачивает offer в OFF) + STRICT-сравнение с hasAttribute
(без изменения — тишина) + preview через Q2560 в sublabel;
gradient — implicit-схема есть ПУСТОТА (isDarkMode ИГНОРИРУЕТСЯ)
+ digest-каш СТРОГО === (null-поле НИКОГДА не совпадает — первый
вызов всегда применяет) + entries в insertion order; clear —
ФИКСированная секвенция (два VERBATIM-лимала; динамические
palette-entries НЕ удаляются — собственная асимметрия оригинала);
openMoveTabsToWorkspacePanel — closest-REBINDING первым (все
поздние эффекты на closest'ed кнопке) + вызов closest ДО гарда +
command-handler'ы constructed ({once:true} на popuphidden) +
«after_start»/0/0/true VERBATIM; markup — опечатка «mantain»
сохранена VERBATIM; «Accel»-лимал живёт В порту.

Конвенции ног слайса 3: drive-факт «setup»/«command»/«popuphidden»
выбирает фазу open_move-ячейки — constructed-ноги
(run_move_command:{ws} / remove_attribute:{button}:open) едут
ПОСЛЕ возврата порта (wire дёргает захваченные box'ы в порядке
регистраций); digest-нога set_applied_palette несёт форму
JSON.stringify([scheme, palette]) БЕЗ пробелов (separators («,»,
«:»)), entries в insertion order, строки через json_escape-хелпер
ПОРТА; implicit set_color_scheme: — хвостовое двоеточие (ПУСТАЯ
схема); value-резолвы (resolve_button / get_modifier_state) ног
НЕ несут; PURE-порты (markup, preview_clipboard) несут ЗНАЧЕНИЕ
в result при zero legs; void-порты несут null.
## Срез 96 (INTEGRATION-123): семья ZenViewSplitter.mjs слайс 1 —
geometry-триада + tree-чтения + state-аксессоры + seam-порты (16
портов = 16 DONE-строк очереди: Q2808 heightInParent / Q2809
widthInParent / Q2820 _calculateDropSide / Q2831 _oppositeSide /
Q2832 calculateHoverSide / Q2835 _swapField / Q2837
#dispatchItemEvent / Q2842 tabBrowserPanel / Q2843 splitViewActive
/ Q2844 canSplit / Q2868 getSplitNodeFromTab / Q2869 styleContainer
/ Q2872 resetContainerStyle / Q2888 canOpenLinkInSplitView / Q2889
#flushStyle / Q2894 splitViewBrowsers). Wire-файл НОВЫЙ
(wirings/split_view.rs — 16 wire-имён + 6 хелперов + 2 билдера
build_arena/build_splitter); регистрации: mod + use-блок
(wirings/mod.rs), use-блок + 16 dispatch-арм (equivalence/mod.rs) —
772 → 788. Ячеек — пятьдесят пять.

Слайс 1 крупнейшей нулевой семьи (скаут b123: 38 уникальных
DONE-строк — крупнейшая семья очереди; оригинал 2702 строки;
Rust-зеркала src/zen/split_view/ — mod.rs + nodes.rs; покрытие
харнеса было НУЛЬ — проверено по dispatch-реестру). Остаток — 22
порта слайсов 2-3: хирургия (Q2812 addChild / Q2824 removeNode /
Q2833 swapNodes / Q2834 splitIntoNode / Q2853 splitTabs / Q2854
addTabToSplit / Q2858 calculateLayoutTree / Q2859 applyGridToTabs /
Q2863 applyGridLayout / Q2882 serializeNode / Q2892 createEmptySplit)
+ lifecycle (Q2815 handleTabClose / Q2816 handleTabBrowserDiscarded
/ Q2817 onTabSelect / Q2818 removeTabFromGroup / Q2836 resetTabState
/ Q2838 removeGroup / Q2886 onAfterWorkspaceSessionRestore) +
activation (Q2847 contextShareSplitView / Q2855 updateSplitView /
Q2856 deactivateCurrentSplitView / Q2857 activateSplitView).

f32-класс НОВЫЙ (первая семья, где арена несёт f32): размеры
split_view-арены — f32 (nodes.rs — MODEL-адаптация JS float64 из
порт-фазы). Прецедент b112 TRIG_PORTS: трассы ПИНЯТ f32/python-
значение (артефактная сторона); Node-проба — структурный
кросс-чек; дельта ЗАПИСАНА в entry, НЕ починена. Точные размеры
(степени двойки — 50/75/100) сохраняют f32==f64; одна dust-ячейка
(height_in_parent float_dust, size = 100/3) несёт записанную
дельту (node f64 33.333333333333336 против запиненного f32
33.33333206176758).

Класс throw-vs-total НЕ трассируется: JS-ноги без гарда бросают
TypeError (heightInParent/widthInParent без parent —
this.parent.direction на null; splitViewBrowsers при
out-of-range currentView — undefined.tabs), Rust-порты
TOTAL-by-contract (100.0 / [] — контракт запинен в доках портов).
Прецедент -0/астрал-класса: documented, NOT traced.

Квирки — записаны, не починены: calculateHoverSide — порядок
проверок left -> right -> top -> bottom -> center (x-хит важнее
y-хита) + асимметрия <= vs > (left/top INCLUSIVE, right/bottom
STRICT — точка ровно на правой границе НЕ «right») + полоса
edge/100 (edge=0 схлопывает — только точные края) + fallback
«center»; _calculateDropSide — STRICT < и на четверть-пороге, и на
min-dist (ребро ровно на пороге ИСКЛЮЧЕНО) + ties уходят ПЕРВОМУ в
порядке массива (left,right,top,bottom) + отрицательные
расстояния ПРОХОДЯТ (точка СНАРУЖИ rect считается — обход берёт
САМЫЙ отрицательный = САМЫЙ ВНЕШНИЙ край — квирк недостижим на
практике: вызывающий сторожит 10px margin); _oppositeSide — ключи
CASE-SENSITIVE («Top» -> undefined -> null; prototype-ключи вне
домена порта — записаны); canOpenLinkInSplitView — canSplit-гейт
ПЕРВЫЙ (это ПОЛЕ, не геттер — field ≠ getter) + currentView < 0 не
только -1 (-2 -> true) + ПУСТАЯ группа (0 табов) проходит
length-проверку; splitViewActive — inclusive-граница (0 активен;
инициализатор -1 неактивен); tabBrowserPanel — БЕЗ falsy-квирка
(хендл 0 проходит как есть); _swapField — четырёхшаговый порядок
(read1 -> read2 -> write1 -> write2 — свапнутое значение течёт из
read1 в write2); resetContainerStyle — attribute-нога
БЕЗУСЛОВНО (VERBATIM «zen-split») + class-нога под
default-off-гардом («deck-selected»); getSplitNodeFromTab —
ПЕРВЫЙ leaf с совпавшим табом (splitter НЕ совпадает никогда —
tab = null); dispatchItemEvent — VERBATIM-пара флагов bubbles=
true / cancelable=false.

Конвенции ног слайса 1: ambient-чтения несут get_tabpanels:
{handle} / hides_tabs_toolbar:{bool} /
get_computed_transition_property:{string} (значение шва в ноге);
field-swap несут read_field:{obj}:{field}:{value} +
write_field:{obj}:{field}:{value} (четырёхшаговый порядок);
event-dispatch несут dispatch_event:{item}:{name}:true:false (пара
флагов в ноге); listener-attach несут add_event_listener:
{container}:mousedown (VERBATIM-имя события живёт В порту);
style-reset несут remove_attribute:{container}:zen-split +
class_list_remove:{container}:deck-selected (guard-нога только
под true); browser-map несут linked_browser:{tab} (по одной на
таб, порядок сохранён). PURE-порты (opposite_side /
calculate_hover_side / calculate_drop_side / split_view_active /
can_open_link_in_split_view + tree-чтения) несут НОЛЬ ног; void-
порты (swap_field / dispatch_item_event / style_container /
reset_container_style) несут null.

Arena-схема (tree-чтения): порядок вставки = индекс (форма Rust
Vec); children ставят parent-ссылки (зеркало JS children-сеттера
:52-57); размер конвертируется в f32 (build_arena — литерал
трассы f64, поле арены f32; результат нормализует json_f64 —
целые принимают INTEGER-лексическую форму). Field-схема
(аксессоры): build_splitter — can_split / current_view / groups /
max_tabs; каждый порт читает ПОДМНОЖЕСТВО (отсутствующие
конвергируют к дефолтам порта — can_split = true / max_tabs = 4 —
порты, которые их НЕ читают, дефолт никогда не наблюдают).
## Срез 97 (INTEGRATION-124): семья ZenViewSplitter.mjs слайс 2 —
хирургия-тир (11 портов = 11 DONE-строк очереди: Q2812 addChild,
Q2824 removeNode, Q2833 swapNodes, Q2834 splitIntoNode, Q2853
splitTabs, Q2854 addTabToSplit, Q2858 calculateLayoutTree,
Q2859 applyGridToTabs, Q2863 applyGridLayout, Q2882
serializeNode, Q2892 createEmptySplit). Wire-файл РОЗШИРЕН
(wirings/split_view.rs — 11 wire-имён + 6 хелперов:
build_splitter_full / arena_snapshot / positions_snapshot /
serialized_node_to_value / serialized_group_to_value /
f_str_array; билдер слайса 1 build_splitter НЕ тронут);
регистрации: use-блок (wirings/mod.rs), use-блок + 11
dispatch-арм (equivalence/mod.rs) — 788 → 799. Ячеек —
пятьдесят две.

Слайс 2 закрывает весь хирургический тир арены: add_child /
remove_node / swap_nodes / split_into_node / apply_grid_layout —
nodes.rs; split_tabs / add_tab_to_split / calculate_layout_tree /
apply_grid_to_tabs / serialize_node (транспорт
store_data_for_session_store — Q2881 NOT_STARTED, очередь НЕ
флипается) / create_empty_split — mod.rs. Результат-формы
слайса: add_child {children, child_parent}; remove_node
{updated, nodes}; swap_nodes {nodes}; split_into_node {nodes,
layout_trees}; split_tabs {split} — БЕЗ снапшота (дерево едет в
Q2858-ячейках); add_tab_to_split {children, sizes, new_leaf};
calculate_layout_tree {root, nodes}; apply_grid_to_tabs
{marked} (порядок входа); apply_grid_layout {positions} (по всем
узлам); serialize_node {groups} — ключ groupId OMIT при None
(serde skip-форма); create_empty_split {groups} — план пинит
groupId null (:2616 — литерал data без groupId).

Записанные дивергенции — 9 ячеек (трейсы пинят RUST-сторону):
D1 (1 ячейка — split_tabs over_max_5): JS проверяет длину ПОСЛЕ
фильтра, капа в JS НЕТ (5 > MAX_TABS -> undefined/null); Rust
filter_split_tabs капаёт при max_tabs — split едет с ПЕРВЫМ 4
табами. D2 (6 ячеек — все calculateLayoutTree-деревья): размер
корня — JS `new nsSplitNode("row")` (:1675/:1685) —
sizeInParent UNDEFINED (null-фолд в Node-пробе); Rust
add_split("row"/"column", 100.0) пинит 100; остальное дерево
идентично. D3 (2 ячейки — f32-пыль, класс b112/b123):
add_tab_to_split n2_dust (reduce 2/3) + apply_grid_layout
hsep_3_dust (листья 100/3): арена-спек несёт f64 JS-выражения
(100*(2/3), 100/3), результат пинит f32 struct-pack
round-to-nearest-even на КАЖДУЮ операцию (f64-операция над
f32-операндами точна — затем round-to-f32 == Rust f32
арифметика); hand-фикстуры пробы несут f64-выражения — зеркало
и рука дают идентичные f64, генератор пинит f32.

Квирки — записаны, не починены: removeNode leftover-root
оставляет leftover В children старого родителя (splice убирает
только удалённый узел — b остаётся в parent.children при
b.parent = null); удалённый узел вообще НЕ теряет parent-ссылку
(ни в одной ветке — stale-ref); 2-табовый grid уходит в
ROW-ветку (:1674); третий аргумент конструктора nsSplitNode
IGNORE (:1688 — конструктор берёт два аргумента);
splitIntoNode unknown-side берёт column/1-ноги (side не
left/right/top -> ELSE-ветка); swapNodes — последовательное
присваивание (размеры ПЕРВЫЕ read-read-write-write, parent
ПОСЛЕДНИЙ, оба индекса до мутаций); removeNode scale
100/(100-removed) + same-dir scale parent.size/100;
addTabToSplit масштабит existing-детей ДО создания leaf (leaf
НЕ масштабируется); splitTabs — фильтр ДО len-проверки;
createEmptySplit side-маппинг top/bottom -> hsep + topOrLeft-
порядок [empty, selected]; applyGridLayout — инсеты «top right
bottom left» (CSS-порядок, DOM-строга OMIT) + positionToRoot
all-zero-identity (подстановка, наблюдаемо идентичная — {0,0,0,0}
truthy в JS).

НЕ трассируется (documented): throw-vs-panic классы (removeNode
без parent; splitIntoNode root без владельца; applyGridToTabs
без linkedBrowser; applyGridLayout leaf без DOM); removeNode
size=100-нога (Infinity/NaN — формат трассы их не несёт);
existing-split-ветка splitTabs (:1489-1531 — DOM-heavy, ядро
покрывает FRESH-путь); viewData.layoutTree-строка removeNode
(arena-порт без data-доступа); _removeNodeSplitters depth-1
(:687-696 — фикстуры несут НОЛЬ сплиттеров, рекурсия инертна);
DOM-хвосты всех портов (activateSplitView/selectedTab/
setTimeout cleanup, dispatch/style/header-ноги — порт-доки);
apply_grid_to_tabs пустой id "" (MISS-домен — Rust-ядро
пропускает, фикстуры несут НЕпустые id).

f32-класс продолжается (прецедент b123): арена-спек несёт f64
значения трассы, поля арены f32 (MODEL-адаптация); степени
двойки (50/100) сохраняют f32==f64; dust-значения (100/3, 2/3)
— записанная дельта (Node f64 против запиненного f32).

Свидетель b124 — JS-проба (52/52; bad=0, untraceable=0):
проба и python-реплика генератора сошлись на всех 52 ячейках
(9 из них — записанные диверсии формы D1/D2/D3, направление
дельты проверялось по классу). Две правки hand-фикстур по
итогам первого прогона пробы: leftover_root — children [2]
вместо [] (квирк leftover-в-children); n2_dust — порядок
sizes (leaf первый при prepend). Точка схождения форматов:
арена-спек трейса = f64-вход, результат = f32-пин.

## Срез 98 (INTEGRATION-125): семья ZenViewSplitter.mjs слайс 3 —
lifecycle + activation-тир (11 портов — все DONE-строки
очереди: Q2815 handleTabClose, Q2816 handleTabBrowserDiscarded,
Q2817 onTabSelect, Q2818 removeTabFromGroup, Q2836 resetTabState,
Q2838 removeGroup, Q2886 onAfterWorkspaceSessionRestore,
Q2847 contextShareSplitView, Q2855 updateSplitView,
Q2856 deactivateCurrentSplitView, Q2857 activateSplitView).
Wire-файл РОЗШИРЕН — wirings/split_view.rs прибавляет 11
wire-имён плюс 7 хелперов: build_lifecycle_state /
groups_to_value / opt_str_to_value / marked_to_value /
activation_to_value / deactivation_to_value / update_to_value;
билдер слайса 2 build_splitter_full НЕ тронут — lifecycle-билдер
его компонентует); регистрации — два use-блока (wirings/mod.rs и
equivalence/mod.rs) плюс 11 dispatch-арм — 799 → 810. Ячеек —
сорок пять.

Слайс 3 закрывает lifecycle + activation-тир семьи:
handle_tab_close / handle_tab_browser_discarded / on_tab_select /
remove_tab_from_group / reset_tab_state / remove_group /
on_after_workspace_session_restore — методы mod.rs;
context_share_split_view / update_split_view /
deactivate_current_split_view / activate_split_view — свободные
функции mod.rs. Результат-формы слайса: handle_tab_close
{last_opened_tab, groups}; handle_tab_browser_discarded null +
ноги unload (паттерн 1+N вызовов); on_tab_select
{last_opened_tab} + ноги [on_location_change];
remove_tab_from_group {groups}; reset_tab_state
{split_view_tabs} — отсортированный сет; remove_group
{groups, current_view}; on_after_workspace_session_restore
{current_view} + ноги; context_share_split_view null + ноги
[share_split_view:{group}]; update_split_view {update,
current_view, marked}; deactivate_current_split_view
{deactivation|null, current_view}; activate_split_view
{activation, current_view, marked, positions}. Ноги — строковая
конвенция b123 (explicit_unload_tabs:{tabs} /
on_location_change:{browser} / share_split_view:{group}).

Записанная дивергенция — 1 ячейка (трейсы пинят RUST-сторону):
D4 (activate_split_view duplicate_groups): JS `_data.indexOf` —
reference identity (вторая структурно равная группа матчится
САМА на себя, newView = 1); Rust `position` — структурное
равенство (ПЕРВАЯ равная группа матчится первой, newView = 0).
Проба (JS-identity) и python-реплика (Rust-структура) расходятся
на этой ячейке — направление дельты проверено по классу.

Квирки записаны, не починены: splice(-1,1) — removeTabFromGroup
с табом НЕ из группы (JS снимает ПОСЛЕДНИЙ таб группы; Rust —
TOTAL no-op, caller-invariant пара, фикстуры её несут); reverse()
— removeGroup разворачивает group.tabs ПЕРЕД удалением группы
(НЕНАБЛЮДАЕМО — группа удаляется целиком); can_drop — undefined
до первой записи (_canDrop без инициализатора — коллапс в false
на каждом чтении); guard deactivate — < 0 СТРОГО (currentView 0
проходит); clear-before-find — handleTabClose стирает
_lastOpenedTab ДАЖЕ когда таб отсутствует в _data (H3);
clone-identity — final-ветка updateSplitView пинит Rust-клон
структурно (JS indexOf — reference identity, ранее равная группа
матчится первой); same-view re-activation — new==old>=0 падает в
final (branch1 требует old < 0); безусловная запись —
onAfterWorkspaceSessionRestore пишет currentView=-1 ДАЖЕ когда
уже -1 (R5-идемпотентность); apply_grid_to_tabs пустой id ""
(MISS-домен — фикстуры несут непустые id).

Throw-vs-total класс, НЕ трассирован: removeTabFromGroup
out-of-range (JS undefined.tabs THROW; Rust return);
applyGridLayout(null) внутри activateSplitView (JS THROW на
null.positionToRoot; Rust skip на None). removeNode-хирургия
else-ветки removeTabFromGroup (OMIT — data core); тело
onLocationChange (Q2850 NS-шов — хост варит; едет как
нога-вызов); все DOM-ноги (resetTabState attribute/inset/header/
style/listener; removeGroup ungroup/dispatch/resetTabState;
removeTabFromGroup ungroup/dispatch/selection/cmd_zenNewEmptySplit;
activateSplitView pendingTabs/setAttribute/dispatchEvent;
восемь DOM-ног deactivateCurrentSplitView — едут как флаги;
onTabSelect DOM-ноги; gZenShareManager internals — едет как
share-нога) — задокументированы, не трассированы.

Свидетель b125 — JS-проба (45/45; bad=0, untraceable=0):
независимая python-реплика генератора и проба совпали (45/45;
1 из них — записанная диверсия формы D4, направление дельты
проверено по классу). Арена-спек несёт размеры степенями двойки (50/100) —
f32==f64 сохраняется (слайс 3 dust-класса НЕ несёт). Точка
схождения форматов: call-спек трейса = JS-identity-вход пробы,
результат = Rust-structure-пин.

## Срез 99 (INTEGRATION-126): семья ZenWelcome.mjs слайс 1 —
DOM/state/navigation-кластер (12 портов: Q3136 clearBrowserElements,
Q3137 getMotion, Q3139 parseXUL, Q3147 textContainer,
Q3148 contentContainer, Q3149 buttonsContainer, Q3150 backButton,
Q3151 currentPage, Q3152 content, Q3154 next, Q3155 back,
Q3185 skip — все в zen/welcome/welcome_ops.rs). Скаут семьи:
крупнейшая НЕТРОНУТАЯ строка очереди (26 DONE-строк Q3135-Q3199;
перепись js_origin трейсов закрыла все семьи крупнее 26). Wire-файл
НОВЫЙ — wirings/welcome.rs: 12 wire-имён плюс 6 хелперов (f_str /
f_u64 / f_i32 / f_bool / f_u64_array / f_str_array — из них
f_i32 единственное НОВОЕ уникальное имя); регистрация — use-блоки
двух файлов (wirings/mod.rs + equivalence/mod.rs) и 12 dispatch-арм
— реестр 810 → 822. Ячеек — тридцать два.

Отложено с записью (b98 stub-прецедент, ячейки НЕ несут):
Q3135 fetchAdBlocker + Q3196 unlockWindowSize + Q3199
startZenWelcome — println!-моки lib.rs (тела дивергируют от
верного JS; мок не тронут — решение P4 2026-12-16); Q3193
render — ПУСТОЕ тело :922, Rust-порта нет, атрибуция очереди —
коллизия имён (указывает на wirings/library.rs:789 — render
ДРУГОЙ семьи). Q3197 centerWindowOnScreen — в слайсе 2: верный
порт фазы портов написан (startup.rs:160/222/250), очередь
атрибутирует на мок lib.rs:78 (СТАРАЯ атрибуция — очередь
tool-managed, не чинится, записано).

Формы результата слайса: контейнер-геттеры (text/content/buttons/
back) — handle + нога get_element_by_id:{VERBATIM-id} (id РАЗНЫЕ —
квирк P5b/P5d: префикс «sidebar» РАЗЛИЧАЕТСЯ по геттерам, ids
похожие но РАЗЛИЧНЫЕ); currentPage — Option-handle (negative /
out-of-range / empty → None, P1b/P1c/P1d); content — passthrough
TOTAL (ноль flows back); next — ноги commit:{page}:{content}
(опциональная цепь: нога едет ТОЛЬКО когда страница резолвнулась
И seam вызываем, P3b/P3c) + show:{index}:{direction} (направление +1
пиннено, P3e; порядок фиксирован P3a/P3d); back — guard
ВКЛЮЧИТЕЛЬНО (index 0 тоже return, P4d) + show:{index}:-1; skip —
три-стейт (Null — единственный true); getMotion — нога read_motion
(seam без аргументов); parseXUL — нога parse_xul_to_fragment:{xul}
(строка едет VERBATIM); clearBrowserElements — ноги lookup /
children / id-read / hide в порядке ЦИКЛА (id каждого ребёнка
ЧИТАЕТ ignore-проверка до решения о hide).

Квирки записаны, не починены: guard back ВКЛЮЧИТЕЛЬНЫЙ (0 тоже
return — асимметрия пары: у next guard нет, P7a); currentPage
negative-index — plain property lookup массива JS (undefined =
None, P1c); ignore-list clearBrowserElements — host-параметр (порт
пинит СТРУКТУРУ guard-а, не содержимое — P6a/P6b: тот же список
кормит второго потребителя :402); content Q3152 — коллизия
канонического имени в очереди (Q0577/Q0640 — substantive-гарды
других семей; порт подтверждает ТОЛЬКО строку ZenWelcome —
B134 markup-прецедент); skip — Undefined и Addon домены оба
false (Null — единственный true).

Свидетель b126 — 18 port-биналей фазы портов (175 тестов,
0 fail — проба-свидетель зеркал) + генератор трейсов:
независимая python-реплика JS-семантики покрыла 12 зеркал;
проба и генератор совпали (32/32). Дивергенций слайс НЕ нёс
(0 записано). Слайс 2 (b127): engines-кластер Q3165-Q3170 +
createOption Q3143 + lifecycle-триада Q3140/Q3195/Q3197.

## Срез 100 (INTEGRATION-127): семья ZenWelcome.mjs слайс 2 —
engines-кластер, createOption и lifecycle-триада (10 портов:
getEngines Q3165, initSpecificEngine Q3166, getEngineByName
Q3167, _cloneEngine Q3168, getDefaultEngine Q3169, setDefaultEngine
Q3170 — все в zen/welcome/welcome_ops.rs; createOption Q3143 —
там же; initializeZenWelcome Q3140, lockWindowSize Q3195,
centerWindowOnScreen Q3197 — zen/welcome/startup.rs). Семья
ZenWelcome закрыта ПОЛНОСТЬЮ: 22 из 26 DONE-строк в ячейках
(слайс 1 — 12, слайс 2 — 10), четыре отложены с записью (три
println!-мока lib.rs + пустой render — b98 stub-прецедент,
Срез 99). Wire — тот же wirings/welcome.rs: плюс 10 wire-имён и
15 хелперов (f_engine_pairs / f_f64 / f_opt_str / f_opt_bool /
f_opt_u64 / f_u64_array_or_empty / engine_fields_from_value /
cloned_from_value / cloned_to_value / option_node_to_value /
option_render_to_value / initialize_result_to_value /
style_properties_to_value / center_to_value / screen_from_value);
из 15 уникальных 12 — f_f64 / f_opt_str / f_opt_u64 повторяют
имена модуль-private хелперов других wire-файлов (house-паттерн:
selector_ops.rs / child_ops.rs / parent_ops.rs / split_view.rs —
каждый модуль держит свою копию). Регистрация — те же use-блоки и
10 dispatch-арм — реестр 822 → 832. Ячеек — сорок четыре.

Формы результата слайса: getEngines — массив handles (фильтр
EXCLUDING «wikipedia»/«ebay» — подстрока, CASE-INSENSITIVE:
toLowerCase ПЕРВЫМ; порядок СОХРАНЁН; опечатка «wikipeia» KEPT;
«amazon-wikipedia-search» исключена ПОДСТРОКОЙ); initSpecificEngine
— null + ноги цикла clone:{handle} / push:{cloned} /
log_error:{message} с PER-ENGINE изоляцией try/catch (ошибка
едёт КАК ДАННЫЕ, цикл ПРОДОЛЖАЕТСЯ); getEngineByName — handle или
null (find с ТОЧНЫМ case-SENSITIVE равенством — «google» НЕ
находит «Google», «wiki» НЕ подстрока; FIRST match wins);
_cloneEngine — объект-клОН (четыре VERBATIM-ключа name/alias/
_iconURI/hidden + originalEngineback-ссылка ПОСЛЕ цикла; extra-
поля исходника НЕ копируются; отсутствующее поле ВСЁ РАВНО
создаёт ключ с undefined); getDefaultEngine — handle или null
(поле _name НЕ name; lookup ride case-sensitive соседом);
setDefaultEngine — null + нога set_default:{original_engine}
(аргумент — ОРИГИНАЛЬНЫЙ handle, НЕ клон; seam ВЫЗЫВАЕТСЯ РОВНО
ОДИН РАЗ; отсутствующее поле → handle 0 — falsy-конвенция);
createOption — дерево label (порядок APPEND [input, radio-span,
(extra), label-span]; id едет ДВАЖДЫ — for-attr label + id-prop
input; checked — !!-коерция в sibling-поле; l10n — нога
data-l10n-id когда TRUTHY (ПУСТАЯ строка FALSY), иначе textContent
(unknown → ПУСТОЙ QUIRK); extra — opaque handle когда TRUTHY);
initializeZenWelcome — восьми-полевой объект (stage-атрибут
ВСЕГДА первый; receiver-before-argument: null browser бросает
ДО parseXUL; video play с ПУСТЫМ catch; три FTL-пути VERBATIM);
lockWindowSize — четыре setProperty-строки (min/max-width из
width, min/max-height из height, все «important»; `${value}px`
строк-формат — lib.rs МОК передавал width на все четыре —
FINDINGS-баг записан, мок НЕ тронут, ВЕРНЫЙ порт едет);
centerWindowOnScreen — registration-запись (MozAfterPaint,
once) + исход handler-а (Math.min-кламп 1200/720, resizeTo,
focus, XPCOM rollup, центрированный moveTo, lockWindowSize-
исход; NaN-нога UNTRACEABLE — формат трейсов не несёт NaN,
js_min-пин несёт порт-фаза).

Квирки записаны, не починены: getEngines CASE-INSENSITIVE vs
getEngineByName case-SENSITIVE — СЕМЕЙНАЯ АСИММЕТРИЯ пары (P6a);
«wikipeia»-опечатка KEPT (фильтр не чинит); _cloneEngine
создаёт ключи с undefined для отсутствующих полей (JS-цикл
присваивает ВСЕГДА); setDefaultEngine берёт originalEngine
(клон-не-произведённый clone_engine не имеет поля → handle 0);
createOption: ПУСТАЯ строка l10n FALSY (B344 FC6-семейство),
textContent unknown → ПУСТОЙ текст (CO9), checked undefined →
false (CO2); initializeZenWelcome: TypeError-ноги JS unhandled
— recorded НЕ fixed; lockWindowSize МОК lib.rs дивергирует от
верного JS (mock untouched — P4-решение 2026-12-16);
centerWindowOnScreen — атрибуция очереди на мок lib.rs:78
СТАРАЯ (записано в Срезе 99).

Свидетель b127 — port-биналы фазы портов (zen_welcome_*_tests,
175 тестов — те же 18 бинов, proba-свидетели зеркал b330/b414
C1-C8 / D3-D6 / E1-E4 / CO1-CO10 цитируются в доках зеркал) +
генератор трейсов: независимая python-реплика JS-семантики
покрыла 10 зеркал слайса; проба и генератор совпали (44/44).
Дивергенций слайс НЕ нёс (0 записано). Очередь: метки на месте
— DONE 1469, NOT_STARTED 1364; audit md5 709b9da4 (движение —
двадцать пять новых строк: 10 wire + 15 хелперов, три имени —
повторы модуль-private; флипов ноль). cp 108.63% → 109.45%
(2906/2655 — числитель +22: десять wire-имён + двенадцать
уникальных хелперов). Целевой харнес отработал: 2771/2771
match (2/2). Полный прогон дал 11970 match / 0 fail (дельта к
b126 — нулевая: трейсы данные, а не тесты). Семья
ZenWelcome.mjs ЗАКРЫТА: следующий шаг — скаут b128 (кандидаты:
ZenSpaceRoutingManager (25), zen-about (21), ZenCompactMode /
ZenUIManager (20)).

## Срез 101 (INTEGRATION-128): семья ZenSpaceRoutingManager.sys.mjs
слайс 1 — «routing decisions»-кластер (11 портов:
takesExternalUrisWithoutWindow Q2360 — zen/space_routing/lib.rs;
isSpaceRoute Q2363, isDisplayingWorkspace Q2364,
shouldUseRouteContainer Q2365, shouldSkipProcessing Q2366 —
zen/space_routing/routing_predicates.rs; routeUri Q2369,
isRouteMatching Q2370, normalizeURL Q2371, openSpaceRoutingSettings
Q2372, getEmptyRoute Q2373, getRoute Q2375 —
zen/space_routing/routing_ops.rs). Скаут b128: крупнейшая
НЕТРОНУТАЯ семья очереди (25 DONE-строк Q2345..Q2382 — перепись
js_origin закрыла все семьи крупнее; zen-about 21 и ZenCompactMode
/ ZenUIManager 20 — следующие кандидаты). Шесть строк отложены с
записью (b98 stub-прецедент — «отложено с записью», ячейка на них
НЕ едет): getAllRoutes Q2374, updateRoute Q2376, createNewRoute
Q2377, getDefaultExternalRoute Q2379, setDefaultExternalRoute
Q2380, saveRoutes Q2382 — скаффолдинг-моки lib.rs (P4-решение
2026-12-16 space-routing: мок LEFT UNTOUCHED — устаревшая
3-полевая структура Route БЕЗ openIn; ВЕРНАЯ JS-семантика едет
как host-extracted параметры швов route_uri). Wire — НОВЫЙ
wirings/routing.rs: 11 wire-имён + 11 хелперов (f_str / f_bool /
f_opt_u64 / f_opt_str / f_opt_bool / f_opt_i64 / f_user_context_id
/ f_route_record / f_route_records / route_record_json /
legs_empty); из 22 имён 16 уникальных; f_str / f_bool / f_opt_u64
/ f_opt_str / f_opt_bool / legs_empty — копии house-паттерна:
модуль-private хелперы каждый wire-модуль держит при себе.
Регистрация
— mod-list + use-блоки wirings/mod.rs и equivalence/mod.rs + 11
dispatch-арм — реестр 832 → 843. Ячеек — пятьдесят семь.

Формы результата слайса: takesExternalUrisWithoutWindow —
константа true (getter-порт VERBATIM); isSpaceRoute — bool (ДВА
VERBATIM-константа :16-17 отвечают false; ПУСТАЯ строка — ЕСТЬ
space route); isDisplayingWorkspace — bool ШЕСТИ-операндной
&&-цепи (falsy-окно короткозамыкает ВСЁ; None-фолды
(unwrap_or(false)) и falsy-флаги отвечают ОДИНАКОВЫЙ false;
ПРЯМОЙ доступ activeWorkspace без ?. прикрыт enabled-операндом);
shouldUseRouteContainer — bool (нога 1: UNDEFINED или external
побеждает при ЛЮБОМ состоянии workspaces; !-нога сворачивает
ОТСУТСТВУЮЩИЙ объект workspaces И false-флаг в ОДИНАКОВЫЙ false;
?? 0-коалесинг: null становится 0 — и 0 === 0 МОЖЕТ совпасть с
source-контейнером); shouldSkipProcessing — СТРОКА
«none»/«skipped_tab»/«restored_tab» (CODE отвечает строку
«none», НИКОГДА null — JSDoc-утверждение есть FINDINGS-запись;
startup-нога ДЕРЖИТ external-ссылки в роутинге при NOT-ready);
routeUri — строка маршрута (FIRST-match-wins цикл; external-
default нога; VERBATIM «most-recent-space» fallback);
isRouteMatching — bool (gate-1 typeof-пара; empty-after-trim
gate; contains/equal-to ездят на lowercased uri; regex-нога
тестирует ОРИГИНАЛЬНЫЙ uriString-субъект с «i»-флагом —
gh-15835); normalizeURL — строка (falsy-пара → VERBATIM пустая
строка; trim; ДВА anchored case-insensitive replace; РОВНО ОДИН
trailing slash; остаток держит свой регистр);
openSpaceRoutingSettings — null + нога toggle:space-routing
(?.-нога срабатывает ТОЛЬКО когда элемент найден); getEmptyRoute
— объект-произведение фабрики (uuid едет со шва VERBATIM — порт
НЕ выполняет трансформаций; ТРИ VERBATIM-литерала); getRoute —
объект-клон или null (FIRST match by id; -1 guard).

Квирки записаны, не починены: isRouteMatching — regex-нога
тестирует ОРИГИНАЛЬНЫЙ uriString (contains/equal-to — lowercased
uri; АСИММЕТРИЯ арм); unknown/missing matchType падает сквозь
switch; invalid regex — VERBATIM console.error-префикс +
fall-through false; shouldSkipProcessing — CODE-строка «none»
вместо JSDoc-null; shouldUseRouteContainer — ?? 0-коалесинг
null → 0 может совпасть с source (U4/U5); normalizeURL —
TRIM-дивергенция JS/Rust (U+FEFF/U+0085 — RECORDED; сценарии
остаются ASCII), ровно ОДИН trailing slash; isDisplayingWorkspace
— ПРЯМОЙ доступ activeWorkspace без ?. (прикрыт enabled-
операндом); getEmptyRoute — генерация host-conducted (порт НЕ
трансформирует uuid).

Свидетель b128 — port-биналы фазы портов
(zen_space_routing_*_tests, 155 тестов — 19 бинов всей семьи;
пробы b315/b342/b351/b391 — в доках зеркал, в репо их нет) +
генератор: python-реплика JS-семантики, независимая, покрыла 11
зеркал слайса — реплика и харнес совпали (57/57). Дивергенций
слайс НЕ нёс (0 записано).
Очередь: метки ЦЕЛЫ (DONE 1469, NOT_STARTED 1364); audit md5
ceec92e9 (движение — двадцать две новых строки: 11 wire + 11
хелперов; шесть имён — повторы домашнего шаблона; флипов ноль). cp
109.45% → 110.06% (2922/2655 — числитель +16: одиннадцать
wire-имён + пять уникальных хелперов). Целевой харнес: 2828/2828
match (2/2). Полный прогон: 11970 match / 0 fail — дельта к b127
нулевая (трейсы суть данные, а не тест-функции). Слайс 2
(b129): callbacks-кластер Q2345/Q2346/Q2347/Q2350/Q2351/
Q2352/Q2353 + addRouteForSelected Q2381 (ВЕРНЫЙ порт —
route_for_selected.rs).

## Срез 102 (INTEGRATION-129): ZenSpaceRoutingManager.sys.mjs,
слайс 2 — callbacks-кластер + addRouteForSelected (8 портов:
updateTabCloseCountState Q2345, onAddSelectedToRouting Q2346,
onBeforeAddTab Q2347, routeStartupTab Q2350, onAfterAddTab
Q2351, shouldDeferTabSelection Q2352, shouldRedirectNavigation
Q2353 — все в zen/space_routing/routing_callbacks.rs;
addRouteForSelected Q2381 — zen/space_routing/route_for_selected.rs,
ВЕРНЫЙ порт; атрибуция очереди на частичный мок lib.rs:62 —
P4-запись, очередь tool-managed). СЕМЬЯ ЗАКРЫТА: 19 из 25
DONE-строк в ячейках (слайс 1 — 11, слайс 2 — 8), шесть отложены
с записью (b98 stub-прецедент — скаффолдинг-моки lib.rs:
getAllRoutes, updateRoute, createNewRoute,
getDefaultExternalRoute, setDefaultExternalRoute, saveRoutes —
Q2374/Q2376/Q2377/Q2379/Q2380/Q2382 — ячейка на них НЕ едет). Wire — тот же
wirings/routing.rs: плюс 8 wire-имён и 1 хелпер f_u64 (повтор
домашнего шаблона — модуль-private хелпер, уже существует в
восьми wire-модулях). Регистрация — те же use-блоки (wirings/
mod.rs + equivalence/mod.rs) и 8 dispatch-арм — реестр 843 → 851.
Ячеек — двадцать восемь.

Формы результата слайса: updateTabCloseCountState /
onAddSelectedToRouting / routeStartupTab / onAfterAddTab — null +
ноги (ALWAYS-2 у первого; ALWAYS-1 у второго; 1/2 у третьего;
0/1/2 у четвёртого); onBeforeAddTab — объект-пять-членов
(shouldEarlyExit DEAD-FALSE в ОБЕИХ возвратах; userContextId
null до находки workspace; targetRoute остаётся set при MISSING
workspace); shouldDeferTabSelection / shouldRedirectNavigation —
bool (трёх-конъюнкт short-circuit с ногой только при двух
data-конъюнктах; !!-TRUTHINESS-зеркало is_some);
addRouteForSelected — объект-шесть-полей (matchType / reference /
три флага вызовов / parent-window passthrough — МОДЕЛЬНЫЕ, шва
нет). Ноги — colon-joined конвенция слайса: get_element:{id} →
set_args:{element}:{count}; add_route_for_selected:{tabs-csv}:
{window}; log_error:{message} + get_workspace_from_id:{route};
startup_external_route:{window} / get_target_route:{handle} +
route_to_workspace:{target}:{tab}:{flag}:{window} (VERBATIM
false-литерал Q2350 едет в ноге); is_most_recent_browser_window:
{window}; get_redirect_target_workspace_id:{uri}:{current}:
{window} (null-current едет маркером «null»).

Квирки записаны, не починены: onBeforeAddTab — DEAD-FALSE
shouldEarlyExit (JSDoc :88 врёт — «can be used to stop the
tab»; probe P12); SKIP-ветка отвечает ALL-DEFAULTS ДО routeUri
(probe P1/P2/P7); switch-кейс «most-recent-space» BREAKS —
lookup НИКОГДА не fires (probe P3); matched route + MISSING
workspace держит targetRoute set (probe P5); onAfterAddTab —
DEAD PARAMETER uriString (тело JS не читает — signature
fidelity, B226-прецедент, FINDINGS); shouldRedirectNavigation —
!!-TRUTHINESS (host maps the JS empty string to None —
FINDINGS); addRouteForSelected — PINNED replaceAll(".", "\.")
NO-OP (литерал замены вычисляется в JS как «.» — точки И regex
метасимволы проходят UNESCAPED; byte-verified 2026-12-16;
пустая выборка сходится с референсом «()» — цикл не выполняется).

Свидетель b129 — те же 19 port-биналов
zen_space_routing_*_tests (155 тестов; зеркала слайса покрыты
ими же; пробы b232 PROBE_OK + B392 13/13 для callbacks — в доках
зеркал, в репо их нет) + генератор трейсов — независимая
реплика JS-семантики (python), покрыла 8 зеркал слайса;
реплика и харнес совпали (28/28). Дивергенций слайс
НЕ нёс (0 записано). Очередь — DONE 1469 / NOT_STARTED 1364, метки целы;
audit-md5 ef19b970 (движение — девять новых строк: 8 wire +
f_u64 — повтор домашнего шаблона; флипов ноль; остальной дифф —
сдвиги строк). cp 109.45% → 110.36% (2930/
2655 — числитель +8: восемь wire-имён; f_u64 — повтор, уже
считан в других модулях). Целевой харнес — 2856/2856 match (2/2); сьёт —
11970 match / 0 fail — дельта к b128 нулевая (трейсы суть
данные, не тест-функции).

## Срез 103 (INTEGRATION-130): zen-about.js,
слайс 1 — version/build-info + URL getters (7 портов:
arch Q0397, isRollingVersion Q0398, buildDate Q0399,
buildInfo Q0402, releaseNotesURL Q0404, manualUpdateURL
Q0405, updateVersion Q0411 — все в zen/about/update_ops.rs;
зеркало семьи — 21 порт; lib.rs ZenAbout-стаб — inventory-
запись, не строка очереди). СЕМЬЯ ОТКРЫТА: слайс 2 (updater-
жизненный цикл: destroy Q0396, stopUpdateChecks Q0409, update
Q0410, checkForUpdates Q0412, startDownload Q0413, openLink
Q0407) и слайс 3 (DOM-статус: initVersion Q0400,
addEventListener Q0401, copyBuildInfo Q0403, initLinks Q0406,
initUpdater Q0408, restartToUpdate Q0414, onUpdateStatus
Q0415, show Q0416) — следующие батчи. Скаут семьи —
крупнейшая UNTRACED-очередная семья после закрытия routing
(21 DONE-строка Q0396..Q0416; 21 специализированный тест-бин
на порт — пул 165 свидетелей). НОВЫЙ wire-файл wirings/about.rs
(прецедент routing.rs b128): плюс 7 wire-имён и 5 хелперов
(f_str / f_bool / f_u64 / f_opt_str / legs_empty — домашние
повторы: модуль-private хелперы, уже живущие в
wirings/routing.rs). Регистрация — через уже знакомые
use-блоки: wirings/mod.rs и equivalence/mod.rs — плюс
7 dispatch-арм — реестр 851 → 858. Ячеек — двадцать.

Формы результата слайса: ВСЕ семь портов — строка.
isRollingVersion / buildDate / buildInfo — чистые (без швов,
ноги пусты); arch — строка с ДВУМЯ чтениями (sysinfo_arch
ALWAYS :51 + is64_bit только внутри family-ветки :52-53 —
wire реконструирует VERBATIM-контроль-флоу для ноги; порт
читает bool простым параметром — host-факт, B071-прецедент);
updateVersion — строка (nullish-guard :211-213 ОТВЕЧАЕТ ДО
любых чтений — none-ячейка без display-фактов; buildID-чтение
ЛЕНИВОЕ — только rolling); releaseNotesURL — строка (ДВА
чтения: get_pref_type ALWAYS :136 + format_url_pref только
при проходе INVALID-guard; «about:blank» exact-фильтр :138);
manualUpdateURL — строка (TRY/CATCH :145-151 — нога ALWAYS,
catch-путь сворачивается в ""). Ноги — colon-joined конвенция
семьи: sysinfo_arch:{arch} + is64_bit:{bool};
update_display_version:{version} + update_build_id:{build_id};
get_pref_type:{pref} + format_url_pref:{pref} (литерал
app.releaseNotesURL.aboutDialog); format_url_pref:{pref}
(литерал app.update.url.manual).

Квирки записаны, не починены: isRollingVersion —
String.includes CASE-SENSITIVE («T» НЕ матчит — witness пинит
«TT» — только латинская «t»); buildDate — UTF-16 slice-домен:
короткий buildID даёт ПУСТЫЕ сегменты («2026» → «2026--»;
«» → «--»; порт клэмпит UTF-16-юниты — encode_utf16-зеркало);
arch — family-list case-sensitive exact match («X86» проходит
вербатим); buildInfo — template-литералы НЕ экранируются:
пустые значения оставляют висячие разделители («  ()» /
«Firefox » / «Build ID » / « »); updateVersion — nullish-guard
перед чтениями, buildID-чтение ленивое (только rolling);
releaseNotesURL — БЕЗ try/catch (асимметрия с manualUpdateURL —
запись зеркала: падающий шов пропускается наверх);
manualUpdateURL — catch-payload «e» НЕ используется (E игнор —
unwrap_or_default fold). Стаб lib.rs (new / get_version /
get_build_info — inventory-записи): стабовый get_build_info
«Build: 2026-12-05» дивергирует от настоящего buildInfo-
геттера — RECORDED, NOT fixed.

Свидетель b130 — те же 21 port-бинал zen_about_*_tests
(165 тестов; зеркала слайса покрыты ими же — семь бинов
слайса) плюс генератор трейсов — python-реплика JS-семантики,
независимая; она покрыла 7 зеркал слайса, и реплика сошлась
с харнесом (20/20). Дивергенций нет: слайс не нёс ни одной
(записей ноль). Очередь — метки целы: DONE 1469,
NOT_STARTED 1364; audit-md5 6c2d04f4: движение — двенадцать
новых строк (7 wire + 5 хелперов — домашние повторы), флипов
нет, остаток диффа — сдвиги строк по файлам. cp
110.36% → 110.62% (2937/2655 — числитель +7: семь wire-имён;
хелперы — повторы, уже учтённые в других модулях). Целевой
харнес — 2876/2876 match (2/2); сьёт — 11970 match / 0 fail:
дельта к b129 нулевая — трейсы суть данные, а не
тест-функции.

## Срез 104 (INTEGRATION-131): zen-about.js,
слайс 2 — updater-жизненный цикл (шесть портов: триггеры
checkForUpdates Q0412 и startDownload Q0413, геттер update
Q0410, teardown-пара stopUpdateChecks Q0409 и destroy Q0396,
плюс openLink Q0407 — все в zen/about/update_ops.rs).
СЕМЬЯ ОТКРЫТА: слайс 3 (DOM-статус — восемь портов:
initVersion Q0400, initUpdater Q0408, initLinks Q0406,
addEventListener Q0401, show Q0416, copyBuildInfo Q0403,
onUpdateStatus Q0415, restartToUpdate Q0414) — следующий
батч.

Формы ног слайса: check_for_updates — нога check (zero-arg
шов — прецедент tail_seams TailAction::Check; живёт ТОЛЬКО
при наличии updater — optional chaining короткое замыкание
:222); start_download — нога allow_update_download (имя
VERBATIM — allowUpdateDownload :226); stop_update_checks —
трио remove_listener + stop + clear_updater (null-assign
:202 — третья нога трио); destroy — то же трио плюс
clear_timeout (:47 window.clearTimeout — ВСЕГДА, хендл
таймера внутренний); update — нога get_update:{token},
результат — «update-of:{token}» (геттер возвращает значение
свойства, а НЕ сам updater); open_link — нога
open_trusted_link_in:{url}:tab (литерал «tab» VERBATIM —
:177).

Квирки записаны, не починены: stopUpdateChecks — guard
:197-199 отвечает ДО чтений (absent-ячейка без ног);
destroy — clear_timeout :47 срабатывает и при отсутствующем
updater (свидетель пинит); openLink — falsy-домен: JS !url
(null/undefined/"" сходятся с портовыми Option + is_empty;
пробельный url truthy в JS и непустой в порту — match-
ячейка границы домена); update — `?.` замыкает ДО чтения
свойства; checkForUpdates и startDownload — ноги живут
только при наличии updater.

Wire — расширение wirings/about.rs (файл слайса 1): шесть
wire-функций; type-алиас AboutUpdaterSeams снимает lint
type_complexity (прецедент selector_ops ListenerBox —
алиас не функция, в очередь не едет). Регистрация — через
те же use-блоки: реестр 858 → 864 named-арм (about-арм
стало тринадцать).

Свидетель b131 — шесть port-биналов zen_about_*_tests (36
тестов слайса: 7 + 7 + 7 + 4 + 4 + 7) плюс python-
генератор трейсов: реплика JS-семантики независима от
харнеса, ячейки покрыты ею — расхождение нулевое (14/14).

Дивергенций слайс не нёс: записей ноль. Числа батча —
бины 2876 → 2890 (+14); аудит-очередь md5 6c2d04f4 →
2cf66d2a: чистый прирост шесть строк (шесть wire-
функций), прочий дифф — сдвиги нумерации строк; DONE
1469 / NOT_STARTED 1364 — инвариант цел. cp — 110.62% →
110.85% (2943/2655; числитель +6: шесть wire-имён).
Целевой харнес — 2890/2890 match (2/2); сьёт полный —
11970 / 0 fail @ 1432 бинов (дельта к b130 нулевая —
трейсы суть данные, не тест-функции).

## Срез 105 (INTEGRATION-132): zen-about.js,
слайс 3a — DOM-обвязка (четыре порта: инициализаторы версии
initVersion Q0400 и ссылок initLinks Q0406, клавиатура
addEventListener Q0401, копирование copyBuildInfo Q0403 —
все в zen/about/update_ops.rs). СЕМЬЯ ОТКРЫТА: слайс 3b
(апдейтер-статус — четыре порта: initUpdater Q0408 и
restartToUpdate Q0414, onUpdateStatus Q0415 и show Q0416) —
следующий батч закрывает семью (21/21 DONE-строк).

Формы ног слайса 3a: init_version — нога is_rolling:
{app_version} (чтение :84 — ВСЕГДА) плюс build_date:
{app_build_id} (чтение :85 — ТОЛЬКО rolling-ветка), ДВЕ
attrs-строки attrs:{element}:{l10n_id} (:88-97 — id
VERBATIM: zen-about-version-text / zen-about-firefox-
version; args-носитель с isodate едет через свидетеля),
listener:{element} (:99 — ВСЕГДА) и ячейки обработчика
клика collapsed:{bool} + copy (:100-101 — fire_click
запускает); add_event_listener — регистрация ног НЕ даёт
(свидетель пинит пустой лог), результат — event_type
записи (VERBATIM «keydown» :104), хендлер едет
prevent_default:{key} + copy_build_info (:105-107 —
сначала prevent, потом copy); copy_build_info — нога
copy:{info} плюс трио hint_hidden:false / clear_timer /
arm:{ms} (:125-131 порядок; COPIED_HINT_MS 1500 VERBATIM
:24) и отложенный колбэк hint_hidden:true (факт fire_timer
— стрелка :130 отрабатывает РОВНО ОДИН раз); init_links —
ветка href_set:{url} (truthy :156-157) /
release_notes_removed (empty :159) + click_listener_added
(ВСЕГДА :163); защитные выходы обработчика едут SILENT
(:165-167 — closest None / button != 0); left-click —
prevent_default + open:{target}:{url} (:168-169 —
делегация openLink, «tab» VERBATIM).

Квирки записаны (не починены): у addEventListener клавиши
активации == EXACT, НЕ includes (near-miss «Enter » ничего
не запускает — silence-ячейка); у initLinks слушатель
регистрируется ДАЖЕ при пустом url (ветка и регистрация
независимы — форма :154-170); у init_version rolling-
ветка подменяет l10n-id И isodate-носитель (:83-87:
firefox-строка несёт ТОТ ЖЕ args), stable-ветка build_date
НИКОГДА не читает; у copy_build_info hint-таймер
перевзводится на КАЖДОМ copy (clear :128 предшествует arm
:129 — протухший таймер умирает).

Wire — расширение того же wirings/about.rs: четыре
wire-функции плюс тип события LinkClickEvent и три
type-алиаса слотов (AboutClickSlot / AboutTimerSlot /
AboutLinkClickSlot — hygiene type_complexity, прецедент
selector_ops ListenerBox; алиасы не функции, в очередь не
едут). Регистрация — через те же use-блоки, реестр вырос
864 → 868 named-арм (about-арм стало семнадцать).

Свидетель b132 — четыре port-бинала zen_about_*_tests (32
теста слайса: 11 + 7 + 7 + 7) плюс python-генератор
трейсов (реплика JS-семантики, независимая от харнеса):
расхождение нулевое (16/16).

Дивергенций слайс 3a не нёс — записей ноль. Числа батча:
бины 2890 → 2906 (+16); аудит-очередь md5 2cf66d2a →
a48c028c: чистый прирост четыре строки (четыре wire-
функции), прочий дифф — только сдвиги нумерации строк;
DONE 1469 / NOT_STARTED 1364 — метки целы. cp —
110.85% → 111.00% (2947/2655; числитель +4: четыре
wire-имени). Целевой харнес — 2906/2906 match (2/2); сьёт
полный — 11970 / 0 fail @ 1432 бинов; дельта к b131
нулевая (трейсы суть данные, не тест-функции).

## Срез 106 (INTEGRATION-133): zen-about.js,
слайс 3b-i — UI апдейтера (три порта: инициализатор
апдейтера initUpdater Q0408, перезапуск для обновления
restartToUpdate Q0414 и рисовальщик строк статуса show
Q0416 — все в zen/about/update_ops.rs). СЕМЬЯ остаётся
ОТКРЫТА: слайс 3b-ii — машина статусов onUpdateStatus
Q0415; следующий батч закрывает семью полностью (21/21
DONE-строк).

Формы ног слайса 3b-i: init_updater — guard-нога
section_hidden:true (:181-184 — !MOZ_UPDATER прячет
секцию, ответ None), иначе квинтет click_listener_added
(:185-187) + updater_created (:189) + listener_made
(:190-191) + listener_added (:192) + check (:193);
клик-хендлер читает ТЕКУЩИЙ #buttonAction в момент клика
(?.() — нога action_fired:{n} лишь при наличии действия;
nullish-действие — молчаливый no-op); результат несёт
«updater» (созданный объект) или null (guard). show —
section_hidden:false + section_state:{state} (ВСЕГДА
:389-390) + text_hidden:{bool} + text_l10n:{id}:{args} /
text_cleared (:393-399 — falsy-домен !textId: null /
undefined / «» — сходится с Option + is_empty) +
button_hidden:{bool} + button_l10n:{id} (:403-405) +
primary_toggled:{bool} (:407) + button_focused (:409 —
ONLY primary); результат несёт «action-set», когда слот
#buttonAction (:402 — buttonId ? action : null) взял
действие, иначе null. restart_to_update — guard :231-233
отвечает ДО строки show (тихая ячейка), затем
show_restarting:{section}:{text_id} (:234 — литералы
VERBATIM) + notify_quit_requested:{contract}:{topic}:
{reason} (три литерала VERBATIM :236-243) +
safe_restart:{flag} (:249) / startup_quit:{flag} (флаги
объединяются OR-ом — побитово, НЕ суммой :254) +
status:{n} (ответ READY_FOR_RESTART — :245/:257).

Квирки записаны (не починены): init_updater — клик-
хендлер читает ТЕКУЩИЙ слот в момент клика (?.() :187 —
nullish-действие молчит; повторные клики с тем же
действием дают повторные проходы); show — falsy-домен
textId (null / undefined / «» — Option + is_empty;
ячейка пустой строки пинит границу домена) и слот-
квирк :402 (buttonId при nullish-действии назначает
undefined в JS — смоделировано как None);
restart_to_update — флаги выхода объединяются OR-ом, НЕ
суммой (1 | 3 = 3, а не 4); guard состояния отвечает ДО
всего.

Wire — рост того же wirings/about.rs: три wire-функции
(новых type-алиасов не нужно — слот show это один
Option). Регистрация — через те же use-блоки; реестр
вырос 868 → 871 named-арм (about-арм стало двадцать).

Свидетель b133 — три port-бинала zen_about_*_tests (тесты
слайса: 7 + 12 + 13) плюс python-генератор трейсов —
реплика JS-семантики (независима от харнеса);
расхождение нулевое: 15/15.

Дивергенций слайс 3b-i не нёс — записей ноль. Числа
батча: бины 2906 → 2921 (+15); аудит-очередь md5 a48c028c
→ 4077eb92: чистый прирост три строки (три wire-
функции); остальной дифф — сдвиги нумерации;
DONE 1469, NOT_STARTED 1364 — метки нетронуты. cp —
111.00% → 111.11% (2950/2655; числитель +3: три
wire-имени). Целевой харнес — 2921/2921 match (2/2); сьёт
полный — 11970 match / 0 fail; пул бинов — 1432 (дельта к
b132 нулевая: трейсы суть данные, не тест-функции).

## Срез 107 (INTEGRATION-134): zen-about.js,
слайс 3b-ii — машина статусов (порт onUpdateStatus
Q0415 — zen/about/update_ops.rs). СЕМЬЯ zen-about.js
ЗАКРЫТА: слайсы 1-2-3a-3b-i-3b-ii — все 21 DONE-строка
в ячейках (87 трасс семьи; 21 порт).

Форма ног слайса 3b-ii: строка-композит
show:{state}:text:{id}:args:{args}:button:{id}:action:
{action}:primary:{bool} (форма show-строки — одна нога
на вызов; сентинелы none/{} + слова describe_action
check / download / manual-url / restart / details) +
нога version (геттер :296 едет ДО строки) +
transfer:{progress}:{max} (деструктуризация rest-аргов
:303; пустые арги — fallback progress 0 +
selectedPatch?.size ?? -1 :304-307) + delay:{ms}
(:278-280 — обещание минимальной задержки отображения) +
resolve:{delay} (отложенный .then :284) + hide:{id}
(:371-374 — общее тело NO_UPDATER и default); результат
несёт last:{status} (:269 — lastStatus присваивается
ДО switch).

Квирки записаны (не починены): отложенный up-to-date
читает lastStatus В МОМЕНТ ВЫЗОВА (.then :284-291 —
порт-колбэк получает его аргументом); null checkingDelay
бросает в JS — порт паникует (трейсы пресетят задержку);
??-коалесинг downloading: None → -1, НЕ None; одиночный
арг оставляет max undefined (fallback ?? не едет
непустой домен); falsy-домен detailsURL unsupported:
"" → кнопка null, действие несёт URL сразу (:357);
NO_UPDATER и default делят тело hide (неизвестный
статус тоже прячет секцию).

Рост wire-слоя — тот же wirings/about.rs: одна wire-
функция (wire_about_on_update_status) + один type-алиас слота
AboutDeferredSlot (не функция — в очередь не едёт;
структурный фикс type_complexity — прецедент b131/b132).
Регистрация — прежние use-блоки; реестр дорос до 872
named-арм (about-арм — двадцать один).

Свидетель b134 — port-бинал zen_about_on_update_status_tests
(22 теста) плюс python-реплика JS-семантики в роли
генератора трейсов (независима от харнеса); совпадение
полное: 22/22.

Дивергенций слайс 3b-ii не нёс — записей ноль.
Числа батча: бины 2921 → 2943 (+22); аудит-очередь md5
4077eb92 → 9f51c689: чистый прирост одна строка (wire-
имя); плюс две внутриаудитных правки чисел (хвост
run_spec 1160 → 1161 — +1 dispatch-арм; Inventory
Rust=2950 → 2951); остальной дифф — лишь сдвиги
нумерации; DONE 1469, NOT_STARTED 1364 — метки не
тронуты. cp — 111.11% → 111.15% (2951/2655;
числитель +1: wire-имя). Целевой харнес — 2943/2943
match (2/2);
сьёт полный — 11970 match при 0 fail; пул бинов — 1432
(прирост к b133 нулевой: трейсы суть данные, а не
тест-функции).

## Срез 108 (INTEGRATION-135): ZenCompactMode.mjs,
слайс 1 «состояние + сайдбар» (порты preference Q0958 +
shouldBeCompact Q0959 + sidebarIsOnRight Q0961 +
sidebar Q0962 + _updateSidebarIsOnRight Q0980 +
toggleSidebar Q0981 — zen/compact_mode/ compact_state.rs +
sidebar.rs). Семья ZenCompactMode — 20 DONE-строк, 19
witness-бинов (18 zen_compact_mode_* +
zen_compact_preference); слайс 1 покрывает 6 портов из 20
(15 трасс семьи; семья ОТКРЫТА — план: layout-visibility +
observer, mouse-actions, hover-geometry).

Форма ног слайса 1: preference — attr_read:{name}:{value}
(значение null-пин при отсутствующем атрибуте) +
результат «true»/«false»; should_be_compact —
hides_tabs_toolbar:{bool} + результат «true»/«false»;
sidebar — forward:{identity} + результат
toolbox:{identity}; sidebar_is_on_right — pref_read:{bool}
ТОЛЬКО на промахе кэша (хит не читает ничего — отсутствие
чтения и есть пин) + результат right:{bool};
update_sidebar_is_on_right — pref_read:{bool} +
cache_after:{state} (запись кэша); toggle_sidebar —
toggle_attribute:{attr}:{identity} (литерал VERBATIM
zen-user-show).

Квирки записаны (не починены): preference — строгое ===
с «true» (регистр чувствителен; литерал атрибута несёт
ДЕФИСЫ, не подчёркивания; ОТСУТСТВУЮЩИЙ атрибут → false —
отсутствие никогда не presence; «True»/«false»/«» — всё
false); should_be_compact — bool-носитель тотален (JS !
приводит; домен операнда закреплён типом геттера —
записано, НЕ выдумано); sidebar — identity-тег это
model-level носитель (прецедент B013 GlanceNode — член
элемента не читается); sidebar_is_on_right — кэшированный
false ЕСТЬ хит (свёртка в значение, НЕ в истинность);
промах кэширует false-преф как false; update — запись
кэша ПЕРЕЗАПИСЫВАЕТ (refresh observers) без чтения
обратно; toggle_sidebar — литерал атрибута разделён с
ДРУГИМИ позициями (:188 removeAttribute — NS-регион
set-preference; :1021 hasAttribute — NS-регион
isSidebarPotentiallyOpen) — const пинит один источник.

Рост wire-слоя — НОВЫЙ файл wirings/compact_mode.rs: 6
wire-функций + 4 f_*-хелпера (10 новых строк очереди —
хелперы нового файла тоже строчки); реестр дорос до 878
named-арм (compact-mode-арм — шесть).

Свидетель b135 — 6 port-бинов (37 тестов:
zen_compact_preference — 7; should_be_compact / sidebar /
sidebar_is_on_right / update_sidebar_is_on_right /
toggle_sidebar — по 6) плюс python-реплика JS-семантики —
генератор трейсов независим от харнеса;
совпадение полное: 15/15.

Дивергенций слайс 1 не нёс — записей
ноль.
Числа батча: бины 2943 → 2958 (+15); аудит-очередь md5
9f51c689 → 066e3309: чистый прирост десять строк (4
хелпера + 6 wire нового файла); плюс внутриаудитные
правки чисел (хвост run_spec 1161 → 1169 — +8: 6
dispatch-арм, один многострочный; Inventory Rust=2951 →
2957); остальной дифф — нумерационные сдвиги; DONE 1469,
NOT_STARTED 1364 — метки на месте. cp — 111.15% → 111.37%
(2957/2655; числитель +6: wire-имена). Целевой харнес —
2958/2958 match (2/2); сьёт полный — 11970 match при 0
fail; пул бинов — 1432 (прирост к b134 нулевой: трейсы
суть данные, а не тест-функции).

## Срез 109 (INTEGRATION-136): ZenCompactMode.mjs,
слайс 2 «layout-visibility + observer» (порты hideSidebar
Q0967 + hideToolbar Q0968 + hideBoth Q0969 +
_dispatchLayoutUpdate Q0971 + canHideSidebar Q0974 +
canHideToolbar Q0975 + addHasPolyfillObserver Q0963 —
zen/compact_mode/ layout_visibility.rs +
has_polyfill_observer.rs). Семья ZenCompactMode — 20
DONE-строк; слайс 2 покрывает 7 портов из 20 (14 трасс
семьи; всего 29 трасс семьи; семья ОТКРЫТА — план:
mouse-actions + hover-geometry).

Форма ног слайса 2: hide-триа — set_bool_pref:{name}:
{value} (две ноги в порядке записи) +
dispatch_layout_update (ПОСЛЕДНЯЯ нога) + результат null;
dispatch_layout_update — dispatch_event:{name} (литерал
VERBATIM ZenCompactMode:LayoutUpdate — с двоеточием) +
результат null; can_hide_sidebar / can_hide_toolbar —
pref_read:{name}:{value} + has_set_single_toolbar:{bool}
(инъектированный хост-флаг — записан как факт домена, НЕ
чтение: JS short-circuit пропускает чтение, порт получает
значение — свойство без побочных эффектов) + результат
«true»/«false»; add_has_polyfill_observer —
observe_selector_existence:sidebar:{target} +
observe_selector_existence:toolbar:{target} +
connect_observer:toolbar (порт НЕ фабрикует id) +
результат — JSON-сериализация запроса (селекторы +
атрибуты + литерал атрибута — VERBATIM-консты).

Квирки записаны (не починены): hide-триа — порядок
записи РАЗЛИЧАЕТСЯ по портам (hideSidebar: tabbar-true
ПЕРВЫМ; hideToolbar: toolbar-true ПЕРВЫМ — зеркало;
hideBoth: оба true) — dispatch ПОСЛЕДНИЙ во всех трёх;
_dispatchLayoutUpdate — конвенция ведущего подчёркивания
СБРОШЕНА для порта (прецедент update_sidebar_is_on_right);
пара canHide — цепи || и && (JS short-circuit пропускает
чтение флага — порт получает инъекцию; наблюдаемо нет);
addHasPolyfillObserver — подключается ТОЛЬКО toolbar-
обсервер (:238 — «Always connect this observer, we need
it even if compact mode is disabled»); JS getElementById
МОЖЕТ вернуть null — носитель порта ненулевой str (грань
пустого домена свидетеля — «»); два селектора РАЗЛИЧАЮТСЯ
(sidebar несёт :not(#urlbar[zen-floating-urlbar='true']):
:not(tab); toolbar несёт #urlbar:focus-within внутри
:where).

Рост wire-слоя — тот же wirings/compact_mode.rs: 7
wire-функций + возврат f_str (имя — повтор домашнего
шаблона: f_str есть в routing.rs и about.rs — модуль-
private, коллизий нет); 8 новых строк очереди. Реестр
дорос до 885 named-арм (compact-mode-арм — тринадцать).

Свидетель b136 — 7 port-бинов (58 тестов:
add_has_polyfill_observer — 12; hide_sidebar /
hide_toolbar / can_hide_sidebar / can_hide_toolbar — по 8;
hide_both / dispatch_layout_update — по 7) плюс
python-реплика JS-семантики — генератор трейсов
независим от харнеса; совпадение полное: 14/14.

Дивергенций слайс 2 не нёс (записей — ноль).
Числа батча: бины 2958 → 2972 (+14); аудит-очередь md5
066e3309 → 7726190a: чистый прирост восемь строк (7 wire +
f_str); плюс внутриаудитная правка чисел (хвост run_spec
1169 → 1178 — +9: 7 dispatch-арм (один многострочный);
Inventory Rust=2957 → 2964); остальной дифф —
нумерационные сдвиги; DONE 1469, NOT_STARTED 1364 —
метки на месте. cp — 111.37% → 111.64% (2964/2655;
числитель +7: wire-имена). Целевой харнес — 2972/2972
match (2/2); сьёт полный — 11970 match / 0 fail;
пул бинов — 1432 (дельта к b135 нулевая: трейсы
суть данные, не тест-функции).

## Срез 110 (INTEGRATION-137): ZenCompactMode.mjs,
слайс 3 «mouse-actions» (порт addMouseActions Q0988 —
регион JS :729-928 — двести строк — zen/compact_mode/
mouse_actions.rs).
В семье ZenCompactMode 20 DONE-строк;
слайс 3 покрывает 1 порт из 20 (6 трасс семьи; всего 35 трасс семьи; семья
ОТКРЫТА — план: hover-geometry).

Форма ног слайса 3: add_mouse_actions —
register:{group}:{target}:{event}:{handler}:{once} (одна
нога на регистрацию в порядке плана; группы urlbar /
hoverable / document; метки хендлеров VERBATIM —
urlbar.mouseenter / urlbar.mouseleave / onEnter / onLeave /
documentElement.mouseleave / document.mousemove) +
результат — JSON-сериализация плана (три группы; каждая
регистрация — target + event_type + handler + once). Порт
НЕ фабрикует цели.

Квирки записаны (не починены): порт ГРУППИРУЕТ регистрации
по целям, тогда как JS ЧЕРЕДУЕТ их (gURLBar.mouseenter
ПЕРВЫЙ :730; gURLBar.mouseleave ПОСЛЕДНИЙ :919 — после
documentElement.mouseleave :862) — группировка сохраняет
порядок внутри группы, межгрупповой порядок — уровень
модели; document mousemove — ЛЕНИВАЯ регистрация в JS
(внутри mouseleave-хендлера :903-914, на каждый hoverable,
после HOVER_HACK_DELAY-таймаута), тогда как план порта
фиксирует её статично с once=true (:913 — литерал
{once: true}); множественность по hoverable свёрнута в
ОДНУ регистрацию плана (JS добавляет слушатель N раз — по
одному на каждый hoverable); once=true несёт ТОЛЬКО
document mousemove — все остальные регистрации
долговечные; тела onEnter / onLeave (таймеры, гарды,
macOS window-buttons-проверка, flashElement) — ВНЕ
поверхности порта: порт хранит МЕТКИ хендлеров (тела —
отдельные NS-строки очереди: Q0989 onEnter :747, Q0990
onLeave :778 — canonical-name-miss); startup :hover-
проверка (:743-745) — без DOM в порте НЕ представлена;
цели — ДАННЫЕ (inert-литералы — «javascript:», «<script>»,
«; rm -rf /» — едут дословно).

Wire-слой растёт в том же wirings/compact_mode.rs: 1
wire-функция + f_str_vec (НОВОЕ имя хелпера — массивная
форма чтения факта, panic-дисциплина семьи); 2 новых
строк очереди. Реестр дорос до 886 named-арм
(compact-mode-арм — четырнадцать).

Свидетель b137 — 1 port-бин (6 тестов: urlbar-пара;
hoverable-события; document-once-грань; пустой домен;
эквивалентность с независимым референсом; inert-payloads)
плюс python-реплика JS-семантики —
её генератор трейсов не зависит от харнеса;
ячеек совпало 6 из 6.

Дивергенций слайс 3 не нёс — ноль записей.
Числа батча: бины 2972 → 2978 (+6); аудит-очередь md5
7726190a → 1c33a396: чистый прирост две строки (1 wire +
f_str_vec); плюс одна внутриаудитная правка чисел (хвост
run_spec 1178 → 1179 — +1: 1 dispatch-арм (fmt свернул в
одну строку); Inventory Rust=2964 → 2966); остальной дифф —
сдвиги нумерации; DONE 1469
и NOT_STARTED 1364 —
метки на месте.
cp — 111.64% → 111.71% (2966/2655;
числитель вырос на 2: wire-имя + f_str_vec — новое
уникальное имя). Целевой харнес — 2978/2978
match (2/2). Полный сьёт: 11970 match / 0 fail —
пул бинов 1432 (дельта к b136 нулевая: трейсы — данные,
а не тест-функции).

## Срез 111 (INTEGRATION-138): ZenCompactMode.mjs,
слайс 4 «hover-geometry» (шесть портов:
getCrossedEdge Q0991 + positionInBounds Q0993 +
collapseTrackedElement Q0996 +
onOutsideMouseTrackerExit Q0997 +
clearAllHoverStates Q0998 +
isSidebarPotentiallyOpen Q0999 — пять в
zen/compact_mode/hover_geometry.rs, мок-Q0997 в lib.rs:65).
СЕМЬЯ ZenCompactMode ЗАКРЫТА:
слайсы 1-2-3-4 — все 20 DONE-строк в ячейках (68 трасс
семьи: 15+14+6+33).

Форма ног слайса 4: геометрия-пара PURE — rect едет
входным 4-tuple (лев/верх/право/низ), ног НЕТ (отсутствие
и есть свидетель); collapse_tracked_element —
set_element_expand_attribute:{handle}:{value} +
clear_flash_timeout:{id} (ключ флеш-таймаута — ПЛОСКАЯ
конкатенация «has-hover» + id, разделителя нет);
on_outside_mouse_tracker_exit — ног НЕТ (мок-деелегация
в lib.rs:65 — NO-OP; ветка не наблюдаема);
clear_all_hover_states — stop_tracking_mouse_outside_
window ПЕРВАЯ нога + matches_hover:{handle}:{selector} +
has_attribute:{handle}:{attr} + пара expand/flash на
каждую квалифицированную запись; is_sidebar_potentially_
open — set_element_expand_attribute:{identity}:{value}
ПЕРВАЯ (нога _ignoreNextHover) + has_attribute:
{identity}:{attr} (короткозамкнутая ||-цепь трёх
атрибутов).

Квирки записаны (не починены): clamp несёт JS
NaN-отравление (пара js_max/js_min — Rust f64::min/max
на NaN расходятся); Y-координата кормит ПЕРВЫЕ два ребра
(corner-tie: (-5,-5) даёт «top», не «left»); сравнение
расстояния ВКЛЮЧИТЕЛЬНО (<= maxDistance); дефолт
maxDistance = 10 — порт-стороновый; домен NaN-maxDistance
через трейс недостижим (null едет дефолтом) — Some(NaN)
порта ответил бы None, как и JS (записано, не
исследуется); строгие неравенства с обеих сторон у
position_in_bounds; ТОЛЬКО точная строка «y» выбирает
y-ветку («Y»/«z»/«» — x-полоса); у collapse guard —
ОТСУТСТВУЮЩИЙ элемент (handle 0 НЕ пропускается —
контраст с falsy-пропуском clear_all); мок-Q0997: ветка
(subject == «window») не наблюдаема через швы (queue-
строка пишет «equivalence unverified», body-sim 0.94);
_ignoreNextHover только ЧИТАЕТ этим членом (сброс живёт
в другом); литерал zen-user-show — SHARED-константа
ZEN_USER_SHOW_ATTR (её док перечисляет :1021 как
позицию наблюдения).

Wire-функции слайса — в том же
wirings/compact_mode.rs: шесть wire-имён плюс два
хелпера (f_f64_nan — NaN-конвенция трейсов, f_opt_f64 —
optional-число); 8 новых строк очереди. Реестр дорос до
892 named-арм (compact-mode-арм — двадцать: семья
полностью разведена).

Свидетель b138 — 5 port-бинов (44 теста: 11 + 10 + 7 + 9
+ 7) плюс src-тест мока lib.rs; python-реплика JS-
семантики — её генератор трейсов от харнеса независим;
ячеек совпало 33 из 33.

Дивергенций слайс 4 не нёс —
записей ноль. Числа батча: бины 2978 → 3011 (+33); аудит-очередь md5
1c33a396 → 83405660: чистый прирост восемь строк (6 wire +
2 хелпера); плюс одна внутриаудитная правка
чисел: хвост run_spec 1179 → 1189 — +10: 6 dispatch-арм
(2 fmt свернул в трёхстрочные скобки); Inventory Rust=2966 → 2974;
остальной дифф — сдвиги
нумерации; DONE 1469 и NOT_STARTED 1364 — метки
на месте.
cp — 111.71% → 112.02% (2974/2655). Целевой харнес —
3011/3011 match (2/2).
Полный сьёт: 11970 match при 0 fail —
пул бинов 1432 (дельта к b137 — нулевая: трейсы суть
данные — не тест-функции).

Итог семьи: ZenCompactMode ЗАКРЫТА — слайсы 1-2-3-4, 20
портов, 68 трасс.

## Срез 112 (INTEGRATION-139): ZenFolder.mjs,
слайс 1 «traversal-getters» (семь портов: icon Q1088 +
group Q1089 + isZenFolder Q1090 + activeGroups Q1091 +
childActiveGroups Q1092 + allItemsRecursive Q1096 +
allItems Q1097 — все в zen/folders/zen_folder.rs).
Семья ZenFolder.mjs — ЭЛЕМЕНТ папки (класс nsZenFolder;
МЕНЕДЖЕР ZenFolders.mjs — другая семья, её wirings едут
в wirings/folders.rs). План семьи — ЧЕТЫРЕ слайса: этот
— 7 DONE-строк; далее слайс 2 «mutations» (rename +
createSubfolder + unpackTabs + addTabs), слайс 3
«pinned-пара + UI-геттеры» (pinned Q1098/Q1099 + iconURL
Q1100 + resetButton Q1103 + rootMostCollapsedFolder
Q1109), слайс 4 «lifecycle-события» (connectedCallback
Q1087 + unloadAllTabs Q1104 + unloadAllActiveTabs Q1105
+ on_click Q1106).

Форма ног слайса 1: icon — query_selector:{folder}:
{selector} (селектор «.tab-group-folder-icon» VERBATIM);
group — is_tab_group:{identity|null} (проба деда;
ОТСУТСТВУЮЩИЕ звенья цепи едут «null» — optional chain
сворачивает обе глубины в одну ногу); child_active_
groups — query:{scope|null}:{selector} (селектор
«zen-folder[has-active]» VERBATIM; scope — РОДИТЕЛЬ на
ветке pins, SELF на ветке папки); all_items —
class_contains:{child}:{literal} НА КАЖДУЮ ПРОБУ — ||-
КОРОТКОЕ ЗАМЫКАНИЕ наблюдаемо: старт-совпадение
ПРОПУСКАЕТ пробу сепаратора (ячейка both_dropped пинит);
all_items_recursive — пробы уровня ПЕРВЫЕ (sibling
all_items считает весь отфильтрованный список до цикла),
затем на элемент: is_zen_folder + get_children_of
(ветка папки) с вложенной рекурсией; is_zen_folder +
active_groups — ног НЕТ (константный геттер /
позиционная таблица данных — принцип space_element:
отсутствие и есть свидетель).

Квирки записаны (не починены): isZenFolder — константа
true (член получателя НЕ читается — identity-носитель
модельного уровня, прецедент B013 GlanceNode);
activeGroups — Rust-порт несёт VISITED-guard, которого в
JS нет (JS «while (currentGroup?.group)» на цикле
родителей БЕСКОНЕЧНО ЦИКЛИТ — порт РАЗРЫВАЕТ повторный
визит; домен трейсов ацикличен — ячейка цикла
нетрассируема); индексный домен порта ТОТАЛЕН (висячий
индекс родителя — 7 из таблицы на один узел —
останавливает обход вежливо); у group ОТСУТСТВУЮЩИЙ
родитель и ОТСУТСТВУЮЩИЙ дед — РАЗНЫЕ глубины,
ОДИНАКОВАЯ «null»-нога; childActiveGroups — ветка pins с
NULL parentElement есть JS TypeError (null.
querySelectorAll) — ни одна ячейка ответ не фабрикует
(None-ветка несёт пустой vec — недостижима в записанном
домене); литерал tagName «zen-workspace-collapsible-
pins» VERBATIM (:130); all_items — ДВА литерала
классов VERBATIM («zen-tab-group-start»,
«pinned-tabs-container-separator») + форма !(A || B);
all_items_recursive — папка вкладывает СЕБЯ ПЕРВОЙ,
затем свои рекурсивные элементы (пин порядка push);
рекурсия завершается на карте детей (пропуск ключа ->
пустой vec — домен листьев); циклический домен папок
(самощитованность) нетрассируем (JS RangeError против
Rust stack overflow — оба незавершаемы); НЕЧИТАЕМЫЕ
tag-позиции носителей несут литерал «zen-folder» (:331 —
записано, фолдинга нет).

Wire-функции слайса — новый wirings/zen_folder.rs: семь
wire-имён плюс девять хелперов (f_u64/f_usize/f_str/
f_bool/f_opt_u64 — стандартный набор: прецедент
одноимённых file-local хелперов одиннадцати wire-файлов;
f_u64_vec/f_class_map/f_children_map/f_group_table —
семейные домены); 16 новых строк очереди (чистый
прирост). Реестр дорос до 899 named-арм
(zen-folder-арм — семь).

Свидетель b139 — 7 бинов (47 теста: 6 + 6 + 6 + 7 + 6 +
8 + 8 — пять dedicated-бинов zen_folder_* плюс два
zen_folders_* бина для all_items/all_items_recursive);
JS-семантика репликована на python — генератор трейсов
от харнеса независим; ячеек совпало 29 из 29.

Дивергенций в слайсе 1 — НОЛЬ (записанных нет).
Числа батча: бины 3011 → 3040 (+29); аудит-очередь md5
83405660 → 3ad06b48: чистый прирост шестнадцать строк
(7 wire + 9 хелперов); плюс одна внутриаудитная
коррекция чисел: хвост run_spec 1189 → 1196 (семь
dispatch-арм — fmt свернул все в однострочные);
Inventory Rust=2974 → 2986 — уникальный
прирост ДВЕНАДЦАТЬ (7 wire + 5 семейных хелперов;
имена f_u64/f_str/f_bool/f_opt_u64 — дубли уже
существующих уникальных); остальной дифф — сдвиги
нумерации; метки очереди
на месте: DONE 1469, NOT_STARTED 1364.
cp — 112.02% → 112.47% (2986/2655). Целевой харнес —
3040/3040 match (2/2). Полный сьёт: 11970 match при
0 fail — пул бинов 1432 (дельта к b138 нулевая: 29
трейсов — сценарии данных, не тест-функции).

Итог слайса: 7 портов семьи ZenFolder.mjs — в ячейках;
семья ОТКРЫТА (план: слайсы 2-3-4).

## Срез 113 (INTEGRATION-140): ZenFolder.mjs,
слайс 2 «mutations» (ЧЕТЫРЕ порта-мутации семьи:
rename, createSubfolder, unpackTabs, addTabs —
Q1093/Q1094/Q1095/Q1107; все в
zen/folders/zen_folder.rs). Семья ZenFolder.mjs —
ЭЛЕМЕНТ папки; план ЧЕТЫРЕ слайса: этот — 4 DONE-строки
(итого семьи 11 из 20); впереди слайс 3 — pinned-пара
Q1098/Q1099, iconURL Q1100, resetButton Q1103,
rootMostCollapsedFolder Q1109 (ПЯТЬ строк), затем слайс
4 — connectedCallback Q1087, unloadAllTabs Q1104,
unloadAllActiveTabs Q1105, on_click Q1106 (ЧЕТЫРЕ
строки).

Форма ног слайса 2: rename — has_attribute:{literal}
(гвард-атрибут «zen-sidebar-expanded» — documentElement
AMBIENT, хендла у шва НЕТ) + start_renamer:{label}:
{explicit} (опции как ДВА шва-аргумента — identity лейбла
+ VERBATIM true); провал гварда = НОЛЬ дальнейших ног
(лейбл НЕ читается — ZERO-effect пин). create_subfolder —
set_collapsed:{current}:false + group_of:{current} НА
КАЖДУЮ ИТЕРАЦИЮ обхода (тело do-WHILE минимум ОДИН раз —
первая set_collapsed fires безусловно) + create_folder:
[]:{rename_folder}:Subfolder:{insert_after} (ЧЕТЫРЕ шва-
аргумента: структурный пустой срез + INVERSION
renameFolder + VERBATIM-лейбл + handle insertAfter);
ЧТЕНИЯ testing / last-child ног НЕТ (их результаты
едут в ноге create_folder). unpack_tabs — set_collapsed:
{folder}:false ПЕРВАЯ + legs фильтра sibling all_items
(class_contains — ПРЯМОЙ порядок, ||-КОРОТКОЕ ЗАМЫКАНИЕ)
+ ПО ЭЛЕМЕНТУ В ОБРАТНОМ ПОРЯДКЕ: group_of:{tab} +
has_attribute:{group}:split-view-group + has_attribute:
{mapped}:zen-empty-tab + remove_tab:{mapped} ИЛИ
ungroup_tab:{mapped}. add_tabs — ПО ТАБУ: has_attribute:
{tab}:zen-essential + (essential-ветка) remove_essentials:
{tab}:false + group_of:{tab}; затем super_add_tabs:{list}
(ПОЛНЫЙ список через запятую — child-ops прецедент; []
пустая форма); затем guard-ноги collapsed:{folder} +
session_restoring (AMBIENT — хендла нет) + is_live_folder:
{folder} (&&-КОРОТКОЕ ЗАМЫКАНИЕ: каждая нога fires ТОЛЬКО
когда предыдущее условие прошло); затем outside-армы
set_attribute:{tab}:folder-active:true ПОРЯДОК +
animate_collapse:{folder} ПОСЛЕДНЯЯ. Все четыре порта
возвращают НИЧЕГО — observable результата есть JSON null
(unit-прецедент compact-mode).

Квирки записаны (не починены): rename — гвард-атрибут
живёт на documentElement (AMBIENT-цель — сигнатура шва
несёт литерал alone, без хендла); failure-путь лейбл НЕ
читает (ZERO-effect пин); опция explicit:true VERBATIM
(:144); create_subfolder — обход БЕЗ visited-гарда (В
ОТЛИЧИЕ от active_groups: циклическая цепь групп
бесконечна В ОБЕИХ языках — домен цикла НЕТРАССИРУЕМ);
лейбл «Subfolder» VERBATIM (:157); renameFolder INVERSION
(!testingEnabled — false-литерал переворачивается в true-
rename); первый аргумент createFolder — структурный
пустой срез ([] — едет в ноге литеральной формой);
unpack_tabs — ОБРАТНАЯ итерация (свежий отфильтрованный
массив reverse — пин порядка); ОТСУТСТВУЮЩАЯ группа таба —
JS TypeError (null.hasAttribute) — смоделировано как
MID-LOOP PREFIX (обработанные элементы остаются,
проблемный бросает, последующие НЕ достигаются —
прецедент tabs_popup initTabsPopup); split-view-
отображение переносит действие на ГРУППУ («split-view-
group» литерал VERBATIM :165); ветка «zen-empty-tab»
VERBATIM (:166); add_tabs — ДВА НЕЗАВИСИМЫХ if на таб
(проверка «zen-essential» ПЕРВАЯ с FALSE-литералом
removeEssentials(tab, false) VERBATIM :293; затем
проверка group !== this — таб БЕЗ группы (null) !== this
→ OUTSIDE); super.addTabs берёт ПОЛНЫЙ список табов (НЕ
outside-подмножество); 4-условный &&-гард с коротким
замыканием (collapsed ПЕРВЫЙ; _sessionRestoring читается
ТОЛЬКО если collapsed; isLiveFolder ТОЛЬКО если collapsed
&& !sessionRestoring; length-проверка ПОСЛЕДНЯЯ — БЕЗ
своей ноги: forEach по ПУСТУМУ outside-множеству не
fires, ПОЭТОМУ ОТСУТСТВИЕ ноги animate_collapse есть
свидетель length-проверки); литералы «folder-active» /
«true» VERBATIM (:307).

Wire-функции слайса — в тот же wirings/zen_folder.rs
(family-append): четыре wire-имени плюс ДВА хелпера
(f_attr_table — атриб-триплеты [handle, literal, answer]
с MISS-конвергенцией в false; f_group_lookup — таблица
.group identity -> parent|null с конвергенцией пропуска
ключа в None — домен листьев/конца обхода); 6 новых строк
очереди (чистый прирост). Реестр дорос до 903
named-арм (zen-folder-арм — ОДИННАДЦАТЬ).

Свидетель b140 — 4 бина (33 теста: 7 + 7 + 9 + 10 —
zen_folders_* бины семьи для портов элемента; пробы
b154 P1-P12 + b157 A1-A11/P20-P21); генератор трейсов
реплицирует JS-семантику на python — от харнеса
независим; ячеек совпало 17 из 17. Двойная защита пина
СРАБОТАЛА: python-реплика поймала ДВЕ ошибки пина в
черновике (проба «zen-empty-tab» идёт на MAPPED-элемент,
а не на группу — mixed/typeerror ячейки) — исправлены
ДО записи; в трейсы попала только выверенная форма.

Записанных дивергенций — НОЛЬ. Числа батча:
бины 3040 → 3057 (+17); аудит-очередь md5 3ad06b48 →
f23f4f5c: чистый прирост шести строк (4 wire + 2 хелпера);
плюс одна внутриаудитная коррекция чисел: хвост run_spec
1196 → 1200 (четыре dispatch-арм — fmt свернул все в
однострочные); Inventory Rust=2986 → 2992 — уникальный
прирост ШЕСТЬ (4 wire + 2 хелпера — все имена новые);
остальной дифф — сдвиги нумерации; метки очереди на месте: DONE 1469,
NOT_STARTED 1364. cp — 112.47% → 112.69% (2992/2655).
Целевой харнес — 3057/3057 match (2/2). Полный сьёт:
11970 match при 0 fail — пул бинов 1432 (дельта к b139
нулевая: 17 новых файлов суть сценарии данных (не
тест-функции)).

Итог: ЧЕТЫРЕ порта слайса — в ячейках; семья
ZenFolder.mjs ОТКРЫТА (итого 11/20; впереди слайсы 3-4).

## Срез 114 (INTEGRATION-141): ZenFolder.mjs,
слайс 3 «pinned-пара + UI-геттеры» (ПЯТЬ портов:
pinned Q1098, set-pinned Q1099, iconURL Q1100,
resetButton Q1103, rootMostCollapsedFolder Q1109 —
zen/folders/zen_folder.rs + zen_folder_pinned.rs).
ЭЛЕМЕНТ папки — семья ZenFolder.mjs; план ЧЕТЫРЕ слайса:
этот — 5 DONE-строк (итого семьи 16 из 20); впереди
слайс 4 — lifecycle-события: connectedCallback Q1087,
unloadAllTabs Q1104, unloadAllActiveTabs Q1105, on_click
Q1106 (ЧЕТЫРЕ строки — семья ЗАКРОЕТСЯ на 20/20).

Форма ног слайса 3: pinned — НОЛЬ ног (чтение члена
приёмника И есть данные — флаг едет в вызове; результат —
is_zen_folder-флаг VERBATIM); set-pinned — НОЛЬ ног
(намеренный no-op НИЧЕГО не читает — результат —
диспозиция «Ignored» НЕЗАВИСИМО от попробованного
значения); icon_url — query_selector:{icon}:image +
get_attribute:{image}:href (OPTIONAL CHAINING: пропавший
«image» ПРОПУСКАЕТ чтение атрибута — нога НЕ fires;
результат — href ИЛИ ""-fallback); reset_button —
parent_of:{label} + query_selector:{parent}:
.tab-reset-button (чтение лейбла ноги НЕНЕТ — его
identity едет аргументом parent_of — пин: аргумент ЛЕЙБЛ
77, а не папка 9; ПРОПУСК родителя ПРОПУСКАЕТ запрос —
?-короткое замыкание); root_most_collapsed_folder —
collapsed:{current} + group_of:{current} НА КАЖДЫЙ ШАГ
обхода — тело do-WHILE исполняется минимум ОДИН раз;
КАЖДЫЙ collapsed-предок ПЕРЕЗАПИСЫВАЕТ rootMost —
ПОСЛЕДНЯЯ запись побеждает.

Квирки записаны (не починены): pinned — в РЕАЛЬНОМ JS
флаг ЕСТЬ КОНСТАНТА true (Q1090 isZenFolder-геттер —
член приёмника НИКОГДА не читается), поэтому JS-оригинал
pinned-геттера constant-true; FALSE-ячейка пишет
ПОЛНЫЙ домен стороны порта (флаг едет verbatim — БЕЗ
сворачивания; прецедент carrier B013 GlanceNode);
set-pinned — НАМЕРЕННЫЙ no-op (:218 — doc-comment
:211-217: состояние pinned задано ТИПОМ (isZenFolder),
внешнее присваивание НЕ может его изменить; наблюдаемое —
диспозиция «Ignored»); icon_url — OPTIONAL CHAINING
(пропавший «image» → ""-fallback, атрибут НИКОГДА не
читается); атрибут NULL → ""-fallback; ПУСТОЙ href →
""-fallback (JS || на falsy ""); литералы «image»/«href»
VERBATIM (:220-222); reset_button — ?-короткое замыкание
(ПРОПУСК родителя → querySelector НИКОГДА не запускается
→ null; querySelector NULL → ?? null fallback — null в
любом случае); литерал «.tab-reset-button» VERBATIM
(:254-259); root_most_collapsed_folder — тело do-WHILE
минимум ОДИН раз (приёмник всегда truthy); КАЖДЫЙ
collapsed-предок ПЕРЕЗАПИСЫВАЕТ rootMost (ПОСЛЕДНЯЯ
запись побеждает — ВНЕШНИЙ collapsed); конец цепи (null)
останавливает обход; ничто не collapsed → null;
циклическая цепь зациклится навсегда (как в JS-оригинале
— ответственность термина хост-модель; записанный домен
ацикличен).

Wire-код слайса — тот же wirings/zen_folder.rs
family-append: пять wire-имён плюс ДВА хелпера
(f_opt_str — file-local конвенция восьми соседних wire-
модулей: null ИЛИ отсутствие → None; f_collapsed_table —
пары [handle, answer] с MISS-конвергенцией в false —
конвенция attr-table); 7 новых строк очереди — чистый
прирост; реестр дорос до 908 named-арм (zen-folder-арм —
ШЕСТНАДЦАТЬ).

Свидетель b141 — 4 бина (27 теста: 4 + 8 + 7 + 8 —
zen_folders_{pinned,icon_url,reset_button,
root_most_collapsed_folder}; пробы b154 P20-P24 + b156
P1-P4, P16-P19); генератор трейсов реплицирует JS-
семантику на python — от харнеса независим; ячеек
совпало 18 из 18 (двойной пин: python-реплика против
рукописного expected каждой ячейки).

Дивергенций записанных — НОЛЬ. Числа батча:
бины 3057 → 3075 (+18); аудит-очередь md5 f23f4f5c →
5c97468a: чистый прирост семи строк (5 wire + 2 хелпера);
плюс внутриаудитная правка чисел: хвост run_spec
1200 → 1205 (пять dispatch-арм); Inventory Rust=2992 →
2998 — уникальный прирост ШЕСТЬ (f_opt_str — дубль
имени: восемь file-local копий уже посчитаны; новые
имена: 5 wire + f_collapsed_table); остальной дифф —
сдвиги нумерации; метки очереди НА МЕСТЕ: DONE 1469,
NOT_STARTED 1364 (wire/хелпер-строки — секция харнесов
без статуса). cp — 112.69% → 112.92% (2998/2655).
Целевой харнес — 3075/3075 match (2/2); сьёт полный:
11970 match / 0 fail — пул бинов 1432 (дельта к b140
нулевая: 18 новых файлов суть СЦЕНАРИИ данных
(не тест-функции)).

Итог слайса: ПЯТЬ портов — в ячейках; семья
ZenFolder.mjs — ОТКРЫТА (итого 16/20; впереди слайс 4 —
lifecycle-события, ЧЕТЫРЕ строки — семья закроется
20/20).

## Срез 115 (INTEGRATION-142): ZenFolder.mjs,
слайс 4 «lifecycle-события» (ЧЕТЫРЕ порта —
connectedCallback (Q1087), unloadAllTabs (Q1104),
unloadAllActiveTabs (Q1105) и on_click (Q1106) —
zen/folders/zen_folder.rs). ЭТОТ СРЕЗ ЗАКРЫВАЕТ СЕМЬЮ:
ZenFolder.mjs — ЭЛЕМЕНТ папки; план ЧЕТЫРЕ слайса
пройден ПОЛНОСТЬЮ — 20 из 20 DONE-строк в ячейках
(семейные трассы 29 + 17 + 18 + 12 = 76).

Форма ног слайса 4: unload_all_tabs — ОДНА нога
unload_all_active_tabs:{folder}:{event}:true (нога
передаёт noClose ЛИТЕРАЛ true — инлайн-комментарий
:262; приёмник/событие — модельные carrier-ы).
unload_all_active_tabs — close_tab_shortcut:{event}:
{tabs}:{no_close}:true:{folder} (объект опций как
ШОВ-аргументы: noClose ПАРАМЕТР + VERBATIM alwaysUnload
true + handle folderToUnload; табы через запятую, []
пустая форма) + set_active_tabs:{folder}:[] (ПУСТОЙ
массив verbatim) + set_collapsed:{folder}:true
ПОСЛЕДНЯЯ (после await). on_click — reset_button_of:
{folder} (SIBLING-чтение БЕЗУСЛОВНО — сравнение нужно
ему даже на mismatch) + stop_propagation:{event} +
has_attribute:{target}:live-folder-action (VERBATIM
литерал) + live_folder_handle_event:{event} ИЛИ
unload_all_tabs:{folder}:{event}; mismatch-ветка —
super_on_click:{event} (stopPropagation там НЕ
запускается). connected_callback — super_connected_
callback:{folder} ПЕРВАЯ + set_pinned:{label}:true
(ОБЕ БЕЗУСЛОВНЫ — гард ПОСЛЕ них) + initialized:
{folder} (чтение гарда); полный путь: set_initialized:
{folder}:true + set_active_tabs:{folder}:[] +
clone_raw_icon:true (DEEP-флаг VERBATIM) +
append_child:{icon}:{clone} + set_attribute:{parent}:
context:zenFolderActions (литералы VERBATIM; ПРОПУСК
родителя ПРОПУСКАЕТ запись — if-let) +
set_rename_finished:{label} (ПРИСВАИВАНИЕ — тело
замыкания host-composed) + collapsed:{folder} (чтение
гарда) + (collapsed) set_attribute:{container}:
hidden:true (bool → «true»-коэрсия, прецедент B153).
Чтения label / icon / container ног НЕНЕСУТ (их
identity едут аргументами); connected_callback едет
через MODULE-PATH импорт (имя коллидирует с flat
ре-экспортом spaces через zen-glob). Все четыре порта —
unit (результат null).

Квирки записаны (не починены): unload_all_tabs —
noClose ЛИТЕРАЛ true с инлайн-комментарием (:262);
unload_all_active_tabs — объект опций {noClose,
alwaysUnload: true, folderToUnload: this} как
ШОВ-аргументы (VERBATIM alwaysUnload НЕЗАВИСИМ от
noClose); ПОСЛЕ await — ПУСТОЙ массив activeTabs
verbatim + collapsed true; on_click — IDENTITY-гард
event.target === this.resetButton (СТРОГОЕ сравнение;
чтение resetButton БЕЗУСЛОВНО — mismatch-путь тоже
сравнивает с ним); match-ветка — stopPropagation
ПЕРВЫЙ, затем ветка атрибута «live-folder-action»
(VERBATIM: match → lazy.ZenLiveFoldersManager.handleEvent;
иначе → this.unloadAllTabs — sibling Q1104) + return
(super там НИКОГДА не запускается); mismatch-ветка —
super.on_click (stopPropagation НЕ запускается);
connected_callback — super + запись pinned ОБЕ
БЕЗУСЛОВНЫ (гард #initialized ПОСЛЕ них — даже
уже-инициализированная папка исполняет обе); гард —
УЖЕ ИНИЦИАЛИЗИРОВАН → RETURN (остальные эффекты
НУЛЕВЫ); #initialized = true записывается ДО остального;
_activeTabs = [] (ПУСТОЙ массив); конкатенация иконки —
cloneNode(true) (DEEP-флаг VERBATIM); атрибут контекста
родителя («context» / «zenFolderActions» литералы
VERBATIM; порт моделирует parentElement как Option —
ПРОПУСК родителя ПРОПУСКАЕТ запись); ПРИСВАИВАНИЕ
onRenameFinished (тело замыкания — trim || "Folder" +
CustomEvent «ZenFolderRenamed» {bubbles: true} +
dispatchEvent — host-composed; шов здесь только
ПРИСВАИВАЕТ); collapsed → setAttribute("hidden", true)
— булев аргумент → коэрсия в строку «true» (прецедент
B153).

Wire-часть слайса — family-append того же
wirings/zen_folder.rs: ЧЕТЫРЕ wire-имени (хелперы НЕ
новые — f_u64 / f_bool / f_opt_u64 / f_u64_vec
домашние); ЧЕТЫРЕ строки очереди — чистый прирост;
реестр вырос до 912 named-арм (zen-folder-арм —
ДВАДЦАТЬ).

Свидетель b142 — 4 бина (33 теста: 10 + 6 + 8 + 9 —
zen_folders_{connected_callback,unload_all_tabs,
unload_all_active_tabs,on_click}; пробы b156 P5-P15 +
b157 C1-C11, плюс P20-P21); генератор — python-
реплика JS-семантики (от харнеса независима);
рукописное expected совпало 12 из 12 (двойной пин —
реплика против рукописных значений).

Дивергенции НЕ записано (НОЛЬ). Числа батча: бины
3075 → 3087 (+12); аудит-очередь md5 5c97468a →
f59e6e67 — прирост ЧЕТЫРЁХ строк (4 wire; хелперы
домашние); плюс внутриаудитная правка чисел: хвост
run_spec 1205 → 1209 (ЧЕТЫРЕ dispatch-арм) и Inventory
Rust=2998 → 3002 (уникальный прирост +4 — все имена
новые); остальной дифф — ТОЛЬКО сдвиги нумерации;
метки очереди НА МЕСТЕ: DONE 1469, NOT_STARTED
1364. cp — 112.92% → 113.07% (3002/2655). Целевой харнес —
3087/3087 (2/2 харнес-теста). Полный прогон: 11970
match / 0 fail; бинов 1432 — дельта к b141 НУЛЕВАЯ
(12 новых файлов суть СЦЕНАРИИ — данные, а не
тестовые функции).

Итогом слайса — ЧЕТЫРЕ порта в ячейках; СЕМЬЯ
ZenFolder.mjs ЗАКРЫТА: слайсы 1-2-3-4, 20 портов, 76
семейных трасс (план четырёх слайсов выполнен
полностью).

## Срез 116 (INTEGRATION-143): ZenUIManager.mjs,
слайс 1 «spring-кластер» (ЧЕТЫРЕ порта —
springProgress (Q0792), springVisualDuration
(Q0791), map (Q0790) и animateSpring (Q0789) —
common/spring_ops.rs). СЕМЬЯ ZenUIManager —
ДВАДЦАТЬ DONE-строк в ШЕСТИ Rust-файлах (spring_ops
4 — ЭТОТ слайс; urlbar_delegates 10; toast_delegates
2; popup_tracking 2; tabs_toolbar 1; ui_text 1);
план ТРИ слайса (этот — spring; слайс 2 —
urlbar-кластер; слайс 3 — остаток); семья закроется
на 20/20.

Форма ног слайса 1: spring_progress — ЧИСТАЯ
математика, ног НЕТ; результат — ПОЛНАЯ форма
семпла {progress, duration} (json_f64-нормализация:
принудительный последний семпл 1 и progress[0] 0 —
ЦЕЛЫЕ лексемы). spring_visual_duration — шов
spring_progress несёт пару (1000, resolved bounce)
(JS-дефолт bounce = 0 — unwrap_or на стороне
порта); результат — ОДНО деление duration /
(answer / 1000). map — ЧИСТЫЙ lerp from + (to -
from) * p (VERBATIM) + ветка clamp (флаг
property === «opacity» резолвится на стороне
хоста). animate_spring — ВНУТРЕННЯЯ делегация
DONE-порту spring_progress (прецедент B367) + шов
elementAnimate: нога несёт params-кортеж {settle,
delay, fill, «linear»} ПЕРВЫМ, затем сэмплированный
map по свойствам, СОРТИРОВАННЫЕ ключи
(детерминированная сериализация — HashMap порта
last-wins faithful); carrier AnimatedElement —
НЕПРОЗРАЧНАЯ юнит-модель (forward засвидетельствован
вызовом шва, не сравнением значений — порт-док
фиксирует ограничение); результат null (JS-promise
едет на стороне хоста — прецедент B366 settle).

Квирки записаны (не починены): spring_progress —
damping-кламп floor 0.05 (VERBATIM :250) + zeta=1
branch DISCONTINUITY (проба P8 — прыжок более 2×
между bounce 0 и 4e-10 — НЕ трассируется: leg-форма
4e-10 Display python-репликой точно не
воспроизводима — witness-бин пинит квирк);
принудительный последний семпл (:288); 120Hz floor
(:271); f64-счётчик inclusive-цикла (NaN/inf-домен —
порт-док). map — границы clamp 0/1 VERBATIM, НЕ
масштабируются с from/to (квирк — ячейка
clamp_bounds_scale_quirk). animate_spring —
clamp-флаг per-property (VERBATIM «opacity»);
HashMap last-wins (дубли свойств перезаписываются —
faithful); easing «linear» фиксирован call-site.
f64-класс (B091 — ЗАПИСАН, не починен): математика
спринга трансцендентна (exp/log/cos/sin); генератор
реплицирует JS-семантику на python (двойной пин),
зеркаля IEEE-выборы порта (x * x для ** 2,
упорядоченный clamp); харнес-прогон — финальный
арбитр (дельта была бы ЗАПИСАНА как host-дивергенция,
expected запинен на RUST-значение).

Wire-часть слайса — НОВЫЙ wirings/ui_manager.rs:
ЧЕТЫРЕ wire-имени (хелперы НЕ новые — compare_legs /
compare_result / json_f64 / merge_details / verdict
домашние; map НЕ вошёл в flat ре-экспорт zen-glob —
порты едут через MODULE-PATH импорт spring_ops);
ЧЕТЫРЕ строки очереди — чистый прирост; реестр
вырос до 916 named-арм (ui-manager-арм — ЧЕТЫРЕ).

Свидетель b143 — портовые бины фазы портов (B307 /
B369): 32 теста (11 + 7 + 10 + 4 —
zen_common_spring_progress + zen_spring_ops_map +
zen_spring_ops_animate_spring + svd-тесты
src/zen/common/tests.rs); пробы b307 (38/38) + b369
(17/17 — pins A1-A8, W1-W2); генератор — python-
реплика JS-семантики (тот же системный libm, что и
Rust-порт на этом хосте — бит-идентичность
операций); JS ground truth witness-бинов (P1/P2/
P5/P6, M3/M5/M6, A1-A4) сверены с репликой (двойной
пин — рукописные факты против реплики: длины,
durations, endpoints, spot-пины 1e-12, структура
ног) — 15 из 15 ячеек.

Дивергенции НЕ записано (НОЛЬ).
Числа батча: трейсы 3087 → 3102 (+15);
аудит-очередь md5 f59e6e67 → 206bfdab — прирост
ЧЕТЫРЁХ строк (4 wire; хелперы домашние); плюс
внутриаудитная правка чисел: хвост
run_spec 1209 → 1213 (ЧЕТЫРЕ dispatch-арм) и
Inventory Rust=3002 → 3006 (уникальный
прирост +4 — все имена новые); остальной дифф —
ТОЛЬКО сдвиги нумерации;
метки очереди НА МЕСТЕ: DONE 1469,
NOT_STARTED 1364. cp — 113.07% → 113.22%
(3006/2655). Целевой харнес — 3102/3102 (2/2
харнес-теста). Полный прогон: 11970 match /
0 fail; бинов 1432 — дельта к b142 НУЛЕВАЯ —
15 новых файлов суть СЦЕНАРИИ (данные, а не
тестовые функции); пул бинов не пополнялся.

Итогом слайса — ЧЕТЫРЕ порта в ячейках;
СЕМЬЯ ZenUIManager продолжена: spring-кластер
закрыт (4 из 20); дальше — слайс 2 (urlbar-
кластер, 10 портов) и слайс 3 (остаток, 6 портов).

## Срез 117 (INTEGRATION-144): ZenUIManager.mjs,
слайс 2 «urlbar-кластер» (ДЕСЯТЬ портов —
handleNewTab (Q0808), matchesCloseToken
(Q0811), _isOwner (Q0812), revertUrlbar
(Q0813), onUrlbarOpen (Q0814), onUrlbarClose
(Q0815), enableCommandsMode (Q0816),
getOpenUILinkWhere (Q0817), generateUuidv4
(Q0819) и update (Q0823) —
common/urlbar_delegates.rs). СЕМЬЯ
ZenUIManager — ДВАДЦАТЬ DONE-строк в ШЕСТИ
Rust-файлах; план ТРИ слайса; этот слайс
закрыл urlbar-кластер (10 из 20); впереди
слайс 3 (остаток — ШЕСТЬ портов: toast 2 +
popup-tracking 2 + toolbar 1 + text 1).

Форма ног слайса 2: ВСЕ ДЕСЯТЬ юнитов —
ТОНКИЕ делегации над состоянием хоста
#urlbar (ZenUIManager.mjs :576-578 /
:618-644 / :653-655 / :694-696); экземпляр
nsZenUrlbarController — состояние хоста, НЕ
фабрикуется; каждая делегация смоделирована
инъекцией замыкания (прецедент send_notify
B006). Форма ног: handle_new_tab — ОДИН
диспатч «urlbar:handleNewTab» ( носитель
NewTabArgs OPAQUE — счётчик вызовов суть
пин, проба H1); matches_close_token —
«urlbar:matchesCloseToken» (ДВА носителя
OPAQUE); is_owner — «urlbar:isOwner(seq)»
(u32 forwards VERBATIM, границы 0 и
u32::MAX — проба I2); revert_urlbar — нога
несёт имя JS-ЦЕЛИ «urlbar:revert» (делегация
зовёт this.#urlbar.revert(), :627);
on_urlbar_open / on_urlbar_close —
безаргументные диспатчи с именами целей;
enable_commands_mode — «urlbar:enableCommandsMode»
(носитель event OPAQUE); get_open_uilink_where
— «urlbar:getOpenUILinkWhere(url,where)»
(url и where VERBATIM в ноге — скобочная
форма; носитель browser OPAQUE; ответ-строка
verbatim); generate_uuidv4 — ДВА ШАГА:
«uuid:generateUUID()» ПЕРВЫЙ, затем
«uuid:toString(handle)» ВТОРОЙ (проба G1;
handle форвардится ТОЧНО — G2; порт НЕ
фабрикует uuid-строку — G3); update —
«doc:toggleAttribute(zen-has-bookmarks,visible)»
(литерал PORT-OWNED VERBATIM — дефисы НЕ
подчёркивания, U1; visible обе полярности —
U2; результат null — U3). Результаты:
bool/строка VERBATIM; null (JS undefined) —
для юнитов без возврата.

Квирки записаны (не починены): _isOwner —
ведущее подчёркивание DROPPED портом
(прецедент _initImportExport); имя цели
revert ОТЛИЧАЕТСЯ от имени юнита
revertUrlbar; update НЕ ре-экспортируется
на уровне common (коллизия about-модуля —
B167/B171 — wire достигает его через FULL
module path); фикстуры getOpenUILinkWhere
выбраны БЕЗ скобок и запятых (нога
однозначна); методы контроллера
(ZenUrlbarController.mjs) — ОТДЕЛЬНЫЕ
позиции очереди (Q3123-Q3134) и на позициях
делегаций НЕ моделируются; протухшие Q-ссылки
в порт-доках urlbar_delegates.rs (Q0790 /
Q0792 / Q0793 / Q0794 — в очереди актуальны
Q0813 / Q0815 / Q0816 / Q0817) — ЗАПИСАНО,
НЕ починено (src/zen заморожен).

Wire-часть слайса — ТОТ ЖЕ wirings/ui_manager.rs
(family-append — файл рождён в b143): ДЕСЯТЬ
wire-имён (хелперы НЕ новые — compare_legs /
compare_result / json_f64 /
merge_details / verdict домашние; Rc-RefCell
для ДВУХ швов generate_uuidv4 — прецедент
about.rs); ДЕСЯТЬ
строк очереди — чистый прирост (numstat
33/23; md5 206bfdab → cc81e2ab); реестр вырос
до 926 named-арм (ui-manager-арм — ДЕСЯТЬ);
хвост run_spec 1213 → 1223; Inventory
Rust=3006 → 3016 (уникальный прирост +10 —
все имена новые).

Свидетель b144 — ДЕСЯТЬ портовых бинов
(65 тестов: 6 + 6 + 6 + 6 + 6 + 6 + 7 + 7 +
8 + 7 — zen_common_{handle_new_tab,
matches_close_token,is_owner,revert_urlbar,
on_urlbar_open,on_urlbar_close,
enable_commands_mode,get_open_uilink_where,
generate_uuidv4,update}_tests); пробы b171
(I1-I4, G1-G4, U1-U4; P-I / P-G / P-U) +
b172 (H1-H4; P-H). Генератор — python-реплика
JS-семантики делегаций (одношаговый
passthrough + конвенция тегов свидетелей);
двойной пин — НЕЗАВИСИМАЯ таблица из
свидетельских проб против реплики — 17 из
17 ячеек.

Дивергенций НЕ записано — НОЛЬ.
Числа батча: трейсы 3102 → 3119 (+17);
аудит-очередь md5 206bfdab → cc81e2ab —
прирост ДЕСЯТИ строк (10 wire; хелперы
домашние; numstat 33/23; остальной дифф —
ТОЛЬКО сдвиги нумерации); метки очереди НА
МЕСТЕ: DONE 1469, NOT_STARTED 1364; cp —
113.22% → 113.60% (3016/2655). Целевой
харнес — 3119/3119 (2/2 харнес-теста).
Полный прогон: 11970 match при 0 fail;
бинов 1432 — дельта к b143 НУЛЕВАЯ —
17 новых файлов суть СЦЕНАРИИ (данные, а
не тестовые функции).

Итогом слайса — ДЕСЯТЬ портов в ячейках;
СЕМЬЯ ZenUIManager продолжена: urlbar-кластер
закрыт (10 из 20); впереди — слайс 3
(остаток, ШЕСТЬ портов: showToast Q0794 +
hideToast Q0795 + updateTabsToolbar Q0798 +
addPopupTrackingAttribute Q0801 +
removePopupTrackingAttribute Q0802 +
createValidXULText Q0820) и ЗАКРЫТИЕ семьи 20/20.

## Срез 118 (INTEGRATION-145): ZenUIManager.mjs,
слайс 3 «остаток» (ШЕСТЬ портов — showToast
(Q0794), hideToast (Q0795), updateTabsToolbar
(Q0798), addPopupTrackingAttribute (Q0801),
removePopupTrackingAttribute (Q0802) и
createValidXULText (Q0820) — ЧЕТЫРЕ файла:
toast_delegates.rs / tabs_toolbar.rs /
popup_tracking.rs / ui_text.rs). СЕМЬЯ
ZenUIManager — 20 DONE-строк в ШЕСТИ
Rust-файлах; слайс 3 ЗАКРЫЛ семью: 20/20
(spring-кластер 4, urlbar-кластер 10,
остаток 6).

Форма ног слайса 3: пара toast — ТОНКИЕ
делегации над состоянием хоста #toasts
(ZenUIManager.mjs :312-314 / :322-324 —
экземпляр nsZenToastManager :40 — состояние
хоста, НЕ фабрикуется); messageId едет в ногу
VERBATIM (ноги «toast:show({messageId})» и
«toast:hide({messageId})» — фикстуры БЕЗ
скобок и запятых); show: носители options и
promise-хендла OPAQUE — результат null (хендл
НЕ имеет наблюдаемого значения на этой
позиции — прецедент promise marketplace.rs
:77-108, без then/await-механики; identity-пин
живёт в witness-бине); hide: цель
синхронна без возврата — null есть JS
undefined. Пара popup — делегации над Set
#popupTrackingElements (:427-429 / :431-433 —
сам Set :45 состояние хоста); носитель
element OPAQUE (DOM-члены не наблюдаются —
fabricated DOM нет); ноги — ГОЛЫЕ имена Set-
операций «popup:Set.add» / «popup:Set.delete»
(носитель не несёт наблюдаемого значения);
результаты null. updateTabsToolbar — ЧИСТЫЙ
данные-вход/данные-выход: НИ инъекций, НИ ног
(полная запись из восьми полей едет в
результат);
константы 333/750 PORT-OWNED VERBATIM;
js_max/js_min/js_px — IEEE-моделирование
порт-сайд (NaN-отравление, формы «NaNpx» /
«Infinitypx» / «-Infinitypx», -0 → «0px»);
входы NaN/
Infinity НЕ ПРЕДСТАВИМЫ в формате трасс
(прецедент json_f64) — witness-бин
security_no_panic_over_extremes пинит IEEE-
квирки; страж scheduled = !prevent &&
!from_resize, 0-мс таймер всегда срабатывает
и пути отмены нет — called РАВЕН scheduled
(шов Q2756 записан); хвостовой сброс
БЕЗУСЛОВНЫЙ. createValidXULText — ЧИСТЫЙ
экран: нуль зависимостей / нуль состояния /
нуль швов — ног НЕТ; порядок &-ПЕРВЫЙ
критичен (E5 — «<&» → «&lt;&amp;»; порядок
<-первым перепэкранировал бы & внутри &lt;);
зеркало /g — str::replace всех вхождений;
кавычки НЕ экранируются (E11 — text-content,
НЕ attribute); НЕ идемпотентен (E8 — «&amp;»
→ «&amp;amp;»); unicode едет VERBATIM (E12).

Квирки записаны (не починены): хендл show —
OPAQUE (результат null — наблюдаемого
значения на позиции нет, identity-пин в
witness-бине); ноги popup без аргументов
(носитель OPAQUE); toolbar — called РАВЕН
scheduled (таймер 0 мс всегда срабатывает);
сброс _preventToolbarRebuild безусловный в
каждой комбинации стража; NAMING QUIRK
канонического имени — create_valid_xultext НЕ
ломает акроним-границу XUL+Text (L и T ОБЕ
верхние — сплит ([a-z0-9])([A-Z]) границу не
рвёт) — wire-имя зеркалит CANONICAL-форму, а
не prettier-разбивку.

Wire — ТОТ ЖЕ файл wirings/ui_manager.rs
(family-append; рождён в b143): ШЕСТЬ
wire-имён; хелперы НЕ новые (compare_legs,
compare_result, json_f64, merge_details,
verdict — домашние); ШЕСТЬ строк очереди —
чистый прирост (numstat 39/33; md5 cc81e2ab
→ 52d35ae3); реестр вырос до 932 named-арм
(слайс-3-арм — ШЕСТЬ); хвост run_spec
1223 → 1233 (ШЕСТЬ dispatch-арм плюс
fmt-перенос двух длинных арм); Inventory
Rust=3016 → 3022 (прирост +6 — шесть
имён, все уникальны).

Свидетель b145 — ШЕСТЬ портовых бинов (51
тест: 6 + 6 + 13 + 6 + 6 + 14 —
zen_common_{show_toast, hide_toast,
update_tabs_toolbar,
add_popup_tracking_attribute,
remove_popup_tracking_attribute,
create_valid_xultext}_tests); генератор —
python-реплика JS-семантики (passthrough
делегаций + &-ПЕРВЫЙ чейн экрана + запись
toolbar с лексической конвенцией Rust
Display для px-строк); двойной пин —
НЕЗАВИСИМАЯ таблица из witness-бинов (включая
ссылки на пробы E1-E12) против реплики — 18
из 18 ячеек.

Ни одной дивергенции — НОЛЬ.
Числа батча: трейсы 3119 → 3137 (+18);
аудит-очередь md5 cc81e2ab → 52d35ae3 —
прирост ШЕСТИ строк (6 wire; хелперы
домашние; numstat 39/33; остальной дифф —
только перенумерация); метки очереди на
месте: DONE 1469, NOT_STARTED 1364; cp —
113.60% → 113.82% (3022/2655). Целевой
харнес — 3137/3137 (2/2 харнес-теста).
Полный прогон — 11970 match, 0 fail;
бинов 1432 — дельта к b144 нулевая — 18
новых файлов суть СЦЕНАРИИ (данные,
не тест-функции).

Итогом слайса — ШЕСТЬ портов в ячейках;
СЕМЬЯ ZenUIManager ЗАКРЫТА — 20/20 (слайс 1
spring-кластер 4, слайс 2 urlbar-кластер 10,
слайс 3 остаток 6); дальше — семья
ZenGradientGenerator.mjs (b146 — 88 DONE-
строк, ядро цвета заведён ранее, 18
witness-бинов на диске).

## Срез 119 (INTEGRATION-146): ZenGradientGenerator.mjs,
слайс 1 «texture-кластер» (ШЕСТЬ портов —
onTextureWrapperClick (Q2411),
onTextureWrapperWheel (Q2412),
cycleTexture (Q2413),
onTextureHandlerMouseDown (Q2414),
onTextureMouseMove (Q2415),
onTextureMouseUp (Q2416) — ОДИН файл:
gradient_generator.rs; JS :552-643 +
константы :28-30). СЕМЬЯ ZenGradientGenerator
— 88 DONE-строк (цветовое ядро заведено
ранее); texture-кластер — 6 из 18
witness-бинов семьи (55 тестов).

Форма ног слайса: КЛАСТЕРНАЯ СВЯЗНОСТЬ —
click/wheel-обработчики ДИСПАЧУТ hub
cycleTexture (внутрисемейное ребро через
шов: шаг VERBATIM 1 у click; у wheel —
Math.sign(delta) ±1); нога «cycle_texture:
{step}» (step едет VERBATIM — фикстуры БЕЗ
скобок и запятых). Hub — ротация таблицы
K_TEXTURES (indexOf NOT-FOUND = -1 — квирк;
wraparound (index + step + len) % len с JS %
— знак ДЕЛИМОГО; чтение вне диапазона =
UNDEFINED — Option-запись; -0-КВЕРК: JS
ToPropertyKey(-0) = «0» — чтение нулевого
элемента, Rust i64-остаток 0 — элементы
СОВПАДАЮТ); none-сброс в 0 (чтение
ТОЛЬКО-ЧТО записанного члена — ПРИОРИТЕТ
над fill); falsy-fill kGrainDefault 10/16 =
0.625 (0/-0/NaN falsy; truthy — КЕЕП); legs
ВСЕГДА — haptic FIRST + update SECOND.
Wheel: idle-reset STRICT > 200, запись
last-event НА КАЖДОМ вызове, накопление
delta ((delta ?? 0) + deltaX), guard
ДВУХЧАСТНЫЙ (BOTH STRICT < 40 / < 350) с
ранним возвратом (delta ЗАПИСАНА, hub
молчит), затем hub-диспатч + reset +
запись last-cycle; часы Date.now() — INPUT
(f64 мс, IEEE). Mouse-триада: DOWN —
TOTAL-фли false + preventDefault + ДВЕ
VERBATIM-регистрации («mousemove» FIRST,
«mouseup» SECOND); UP — preventDefault
FIRST + ДВЕ VERBATIM-снятия (симметричное
add/remove ребро), БЕЗ состояния (результат
null — pure leg runner); MOVE — payload
между ними: moved = true НА КАЖДОМ вызове +
ANGLE-конвейер (Math.atan2 y-FIRST, degrees
(rotation * 180) / PI + 90, STRICT-
отрицательный wrap += 360, /360,
16-button js_round-квантование — домашний
хелпер, Math.round bit-for-bit; === 1 → 0
wrap; STRICT > 0 && «none» → kDefaultTexture
gate — wrapped 0 gate ПРОПУСКАЕТ) +
CHANGE-legs при ИЗМЕНЕНИИ — UPDATE FIRST +
HAPTIC SECOND (REVERSE порядка hub;
NaN !== NaN — legs СРАБАТЫВАЮТ; +0/-0
равны).

HOST-SIDE (no port trace): bind-идентичности
(:596-597 / :641-642), getElementById-
wrapper + windowUtils-чтение (DOMRect
4-tuple едет в call — split_view B308
прецедент), eslint-комментарии. Входы NaN/Infinity
НЕ ПРЕДСТАВИМЫ в ФОРМАТЕ трасс (прецедент
json_f64/format_time) — witness-бины
cycle_nan_fill + move_nan_input_legs_fire
пинят IEEE-квирки.
Leading-# приватность DROPPED (B171
прецедент). State-карриеры — PURE-переходы
(входящий слот НЕ мутируется — B177 D1):
TextureMovedState (click/down — ОДИН
член), TextureWheelState (wheel — THREE
Option-f64, None = undefined-член),
TextureCycleState (hub — пара),
TexturePointerState (move — DISTINCT от
пары hub, B037 member-selection).
Leg-теги snake_case-конвенции spaces.rs:
«cycle_texture:{step}», голые
prevent_default / play_haptic_feedback /
update_current_workspace, пары
add_document_listener:{event} /
remove_document_listener:{event}.

Двойной пин: python-реплика JS-семантики
(55/55 witness-пинов — реплика пинится и
на NaN-домене) × НЕЗАВИСИМЫЙ пин по
witness-таблице проб — 31/31 ячейки;
лексемы результатов — json_f64-конвенция
(целые — INTEGER-лексемы: serde_json
Number equality representation-STRICT).

Числа батча: трейсы 3137 → 3168 (+31);
аудит-очередь md5 52d35ae3 → c488b5b4 —
прирост ШЕСТИ строк чистым (+6 wire;
хелперов НЕТ новых — запись wheel-слайса
ИНЛАЙН; numstat 180/174 — остальной дифф
перенумерация строк spaces.rs); метки
очереди на месте: DONE 1469, NOT_STARTED
1364; cp — 113.82% → 114.05% (3028/2655).
Целевой харнес — 3168/3168 (2/2
харнес-теста). Полный прогон — 11970
match, 0 fail; бинов 1432 — дельта к b145
НУЛЕВАЯ — 31 новых файлов суть СЦЕНАРИИ
(данные, не тест-функции). Форматная
правка: РАЗОБЛАЧЕНА склейка строк
compact_mode_position_in_bounds_
y_inside + compact_mode_preference_absent
(наследие b135 — отсутствовал перевод
строки); таблица доков — 3168 строк =
числу трейсов.

Итог слайса — ШЕСТЬ портов в ячейках;
texture-кластер ЗАКРЫТ (6/6 witness-бинов,
55 тестов); семья ZenGradientGenerator
продолжена — на диске остаются 12
witness-бинов (color-list 3, dark-mode 2,
elements 2, geometry 2, accent 1,
workspace-gradient 2); дальше — слайс 2
color-list.

## Срез 120 (INTEGRATION-147): ZenGradientGenerator.mjs,
слайс 2 «color-list» (ТРИ порта —
addColorToCustomList (Q2427), addCustomColor
(Q2428), resetCustomColorList (Q2500) — ОДИН
файл: gradient_generator.rs; JS :877-899 /
:901-945 / :2364-2366). СЕМЬЯ
ZenGradientGenerator — 88 DONE-строк
(цветовое ядро заведено ранее);
color-list — 3 из 18 witness-бинов семьи
(25 тестов: 5 + 12 + 8).

Форма ног слайса: СВЯЗНОСТЬ ТРИО —
ADD-сторона регистратор пушит MODELLED
карриер (XUL-парс фрагмента + data-color /
label / dot-записи + command-бин — несёт
поля карриера: remove_command_requested:
true; ног НЕТ — appendChild едет
мутацией карриера; результат — ФИНАЛЬНЫЙ
список: порядок + дубликаты СОХРАНЯЮТСЯ);
INPUT-нормализатор — тело async
addCustomColor БЕЗ await (промис резолвится
немедленно — порт ЕСТЬ весь observable):
guard пустого входа (falsy-домен — null,
НИ одной ноги), opacity hex-append на
STRICT < 1 (JS-конвейер round +
padStart(2, "0") + toUpperCase: 0.5 →
127.5 → 128 = 0x80; -1 → -255 → «-ff» →
padStart NO-OP (длина 3) → «-FF»;
tiny: -0.001 → -0.255 → -0 → POSITIVE
arm «00»; 0.4999 → 127.4745 → 127 =
0x7F; 1.0 — STRICT-граница ПРОПУСКАЕТ
блок), #-префикс-добор
на regex 3-to-6 ASCII-hex (ячейка
«123456» + 0.5 — opacity-блок ПРОПУСКАЕТ
(нет «#»), префикс-добор ВСЁ РАВНО
fires); DOM-side effects несёт РЕЗУЛЬТАТ
— ФЛАГИ (input clear / opacity reset /
dot prepend / workspace update — ВСЕ true
после guard; ног НЕТ); RESET-сторона —
innerHTML-очистка: VERBATIM пустая строка
на шве (нога set_inner_html:{handle}: —
голой запятой на хвосте; handle
HOST-RESOLVED; поток 0 / 42 / u64::MAX —
проба P4 бины b204).

HOST-SIDE (no port trace): чтения
customColorInput / getElementById /
panel / customColorList. Leading-#
приватность DROPPED (B171 прецедент).
ДИВЕРГЕНЦИЯ (записана, НЕ починена):
is_finite-guard порта против JS —
NEG_INFINITY: JS (-inf).toString(16)
бросает RangeError, порт ПРОПУСКАЕТ
append («#123456» нетронутое) — UI
opacity-вход НЕпорождающий не-конечные
значения; witness-бин
branch_non_finite_negative_opacity_skips_append
пинит. Входы NaN/Infinity НЕ
ПРЕДСТАВИМЫ в формате трасс (прецедент
json_f64) — только witness-пины.

Двойной пин: реплика JS-семантики на
python (35/35 witness-пинов — реплика
пинится на witness-граунд-троых:
карриер-пуш + opacity-конвейер +
hex-лексер + regex префикса) ×
НЕЗАВИСИМЫЙ пин по witness-таблице проб —
19/19 ячейки; лексемы результатов
следуют json_f64-конвенции (целые —
INTEGER-лексемы: 0 / 1 / -1; дробные —
float: 0.5 / 0.4999 / -0.001).

Числа батча: трейсы 3168 → 3187 (+19);
аудит-очередь md5 c488b5b4 → 738a7026;
прирост ТРЁХ строк чистым (+3 wire;
хелперов НЕТ новых (json_f64,
compare_legs, merge_details, compare_result,
verdict — ВСЕ домашние; numstat 183/180);
метки очереди на месте: DONE 1469,
NOT_STARTED 1364; cp — 114.05% → 114.16%
(3031/2655). Целевой харнес — 3187/3187
(2/2 харнес-теста). Полный прогон —
11970 match, 0 fail; бинов 1432 —
дельта к b146 НУЛЕВАЯ — 19 новых файлов
суть СЦЕНАРИИ (данные, не тест-функции).

Итог слайса — ТРИ порта в ячейках;
color-list ЗАКРЫТ (3/3 witness-бина, 25
тестов); семья ZenGradientGenerator
продолжена — на диске остаются 9
witness-бинов (dark-mode 2, elements 2,
geometry 2, accent 1, workspace-gradient
2); дальше — слайс 3 dark-mode.

## Срез 121 (INTEGRATION-148): ZenGradientGenerator.mjs,
слайс 3 «dark-mode» (ДВА порта —
handleDarkModeChange (Q2397), shouldBeDarkMode
(Q2479) — ОДИН файл: gradient_generator.rs;
JS :285-289 / :1844-1865). СЕМЬЯ
ZenGradientGenerator по-прежнему 88
DONE-строк (цветовое ядро заведено
ранее — вне этого слайса);
dark-mode — 2 из 18 witness-бинов семьи
(16 тестов: 8 + 8).

Форма ног слайса: СВЯЗНОСТЬ ПАРЫ —
CHANGE-handler несёт ДВУНОГУЮ
ПОСЛЕДОВАТЕЛЬНОСТЬ (update ПЕРВЫМ,
notify ВТОРЫМ — probe P3 бина b204) +
VERBATIM-топик observer-уведомления
«zen-theme-change» (null-субъект едет
домашней лексикой «null» — boosts_editor
прецедент; нога notify_observers:null:{topic});
сброс кэша #nativeAccentColorCache = null —
HOST-SIDE поле (треса НЕТ); bare-нога
update_current_workspace. DECISION —
use-system-colors pref EARLY-RETURN
(probe C1 — игнорирует ВСЕ остальные
поля), выбор прозрачного/composited
фона (C2/C3 — composite-нога fires
DIRECTLY: one-arg alpha default поверх
layer_intensity + underlay-getter: li
0.5 → alpha 0.37 → bg [59,59,59] поверх
тёмного underlay), text-blend dark-mode-bias
с `|| 0` falsy-схлопыванием поверх
parseFloat префикс-домена (C4: «2px» → 2;
«abc» → None → 0; «-0» → 0; «Infinity»
остаётся truthy; C6: non-transparent →
bias→0, поэтому «5» и «0» дают ОДИНАКОВЫЙ
ответ; C7: transparent → bias 0.89
ПЕРЕВОРАЧИВАЕТ решение), STRICT
darkContrast > lightContrast (C5 —
равные контрасты → false).

HOST-SIDE (no port trace): isDarkMode
getter композит isPrivateWindow /
windowSchemeType / media. Leading-#
приватность DROPPED — прецедент B171.
ДИВЕРГЕНЦИЙ слайса НЕТ — все ноги
портированы VERBATIM; parseFloat-домен
реплики зеркалит JS.

Двойной пин: JS-реплика на python
(16/16 witness-пинов — реплика
пинится на witness-граунд: ДВУНОГАЯ
последовательность + топик + C1-C7
таблица + parseFloat префикс + title
цвета) × НЕЗАВИСИМЫЙ пин по witness-
таблице проб — 12/12 ячейки; результат
решения — bool; операнды call следуют
json_f64-конвенции (целые —
INTEGER-лексемы: 0 / 1 / 128; дробные —
float: 0.5 / 0.3 / 0.89).

Числа батча: трейсы 3187 → 3199 (+12);
аудит-очередь md5 738a7026 → 88e60604;
прирост ДВУХ строк чистым (+2 wire;
новых хелперов НЕТ: json_f64,
compare_result, merge_details,
compare_legs, verdict — ВСЕ домашние;
numstat 176/174);
метки очереди — НА МЕСТЕ: DONE 1469,
NOT_STARTED 1364; cp — 114.16% → 114.24%
(3033/2655). Целевой харнес — 3199/3199
(2/2 харнес-теста).
Полный прогон: 11970 match / 0 fail;
пул бинов 1432 — дельта к b147 НУЛЕВАЯ
— 12 новых файлов суть СЦЕНАРИИ: данные,
а не тест-функции.

Итог слайса — ДВА порта в ячейках;
dark-mode ЗАКРЫТ (2/2 witness-бина, 16
тестов). Семья ZenGradientGenerator
продолжена — на диске остаются 7
witness-бинов (elements 2, geometry 2,
accent 1, workspace-gradient 2); дальше —
слайс 4 elements.

## Срез 122 (INTEGRATION-149): ZenGradientGenerator.mjs,
слайс 4 «elements» (ДВА порта —
browserBackgroundElement (Q2490),
toolbarBackgroundElement (Q2491) — ОДИН
файл: gradient_generator.rs; JS :1990-1992 /
:1994-1996). Семья ZenGradientGenerator
держит 88 DONE-строк (цветовое ядро —
вне этого слайса); elements — 2 из 18
witness-бинов семьи (16 тестов: 8 + 8).

Форма ног слайса: СВЯЗНОСТЬ ЗЕРКАЛА —
lazy-разрешение модуля HOST-SIDE (шов —
ES resolved-хендл элемента — форма
форвардинга B201 check_permit_unload —
glance.rs Q1255; witness-пробы P1/P2 —
ДВА lazy-имени РАЗЛИЧНЫ, формы
СОВПАДАЮТ); порт форвардит хендл БЕЗ
ИЗМЕНЕНИЙ — БЕЗ валидации (0 едет как
есть — фолши-квирки НЕТ; u64::MAX
проходит чисто — security-пин); голое
имя ноги едет вместе с lazy-чтением —
змейка JS-свойства (прецедент
«permit_unload»); список ног —
доказательство EXACTLY-ONCE
(compare_legs строг к списку: один
вызов внутрь — одно lazy-чтение
наружу, без кэша, без дублей). Хендл
HOST-RESOLVED — поток 42 / 0 / u64::MAX /
7 / 200.

HOST-SIDE (no port trace): разрешение
lazy-модуля (ChromeUtils.defineLazyGetter
— определения :154 / :158). ДИВЕРГЕНЦИЙ
в слайсе НЕТ — ноги ВСЕ портированы
VERBATIM.

Двойной пин: реплика на python
(10/10 witness-пинов — реплика пинится
на witness-граунд: форвард 42 / 0 / MAX /
7 / 200, exactly-once нога, зеркальная
различность 11 против 22, повторная
независимость, чистота x1000) ×
НЕЗАВИСИМЫЙ пин по witness-таблице
проб — 8/8 ячейки; лексемы результата —
INTEGER (u64 PosInt — включая
18446744073709551615).

Числа батча: трейсы 3199 → 3207 (+8);
аудит-очередь md5 88e60604 → 2ab4821d;
прирост ДВУХ wire-строк чистым
(+2; хелперы ВСЕ домашние — json_f64,
compare_result, compare_legs,
merge_details, verdict — ВСЕ домашние;
numstat 30/28);
метки очереди НА МЕСТЕ — DONE 1469,
NOT_STARTED 1364; cp — 114.24% → 114.31%
(3035/2655). Целевой харнес — 3207/3207
(2/2 харнес-теста). Прогон полный —
11970 match / 0 fail;
дельта пула бинов (1432) к b148 НУЛЕВАЯ
— 8 новых файлов суть СЦЕНАРИИ: это
данные, а НЕ тест-функции.

Итог слайса: ДВА порта в ячейках;
elements ЗАКРЫТ (2/2 witness-бина, 16
тестов). Семья ZenGradientGenerator —
ПРОДОЛЖАЕТ: на диске остаются 5
witness-бинов (geometry 2, accent 1,
workspace-gradient 2); дальше — слайс 5
geometry.

## Срез 123 (INTEGRATION-150): ZenGradientGenerator.mjs,
слайс 5 «geometry» (ДВА порта —
calculateInitialPosition (Q2422),
getColorFromPosition (Q2423) — ОДИН
файл: gradient_generator.rs; JS :738-758 /
:759-804). В семье 88 DONE-строк
(цветовое ядро — заведено ранее);
geometry — 2 из 18 witness-бинов
(18 тестов: 8 + 10).

Форма ног слайса: ОБРАТНАЯ ГЕОМЕТРИЯ
пикера — CIP кладёт точку по HARD-CODED
прямоугольнику 364 (padding 0 —
комментарий :739-740: вызов ДО рендера
пикера; литералы VERBATIM) поверх
DONE-якоря rgb_to_hsl (Q2420 — тройка
(h*60, s, l), элемент LIGHTNESS НЕ
ЧИТАЕТСЯ — пин CI7) с radians-переводом
и QUIRK /100 насыщения (s якоря уже в
[0, 1] — комментарий :751 «Convert to
[0, 1]» несовпадает с выражением —
точка ложится в пределах 1% радиуса —
пины CI1/CI2). GCFP — обратная задача:
скорректированный прямоугольник
(padding 30 + dotHalfSize 29 — сдвиг
входа), фолши -0.2 расстояния, СТРОГОЕ
заворачивание угла (< 0 → +360;
ровно +180 остаётся), type-гейты
EXPLICIT_* поверх DONE-якорей hsb_to_rgb /
hsl_to_rgb, запись члена
#currentLightness и зажим js_min/js_max.
Пара querySelector +
getBoundsWithoutFlushing HOST-SIDE
(литерал селектора резолвится во вход
DOMRect-четвёрки — прецедент split_view
B308; left/top НЕ ЧИТАЮТСЯ). DONE-ноги
бьют ПРЯМО (швы-ног НЕТ); ответы —
кортежи: записанное состояние ПЕРВЫМ.

HOST-SIDE (no port trace): резолв
прямоугольника пикера (селектор +
getBoundsWithoutFlushing → 4-tuple).
ДИВЕРГЕНЦИЙ в слайсе НЕТ — обе ноги
портированы VERBATIM.

Двойной пин: python-реплика
(18/18 witness-пинов — реплика пинится
на witness-граунд: special-углы точные
(cos(0) = 1, sin(0) = 0), ахроматический
центр, негативная hue-ветка,
коллапс -0-члена, строгий заворот на 180,
инвариантность прямоугольника, ДВА
домена округления) × НЕЗАВИСИМЫЙ пин
по witness-таблице проб — 16 ячеек;
лексемы результата — INTEGER (зеркало
json_f64: целые f64 → INTEGER-лексема;
коллапс -0 в 0 — witness -0 остаётся в
бине); NaN-ячейка GC5 — WITNESS-ONLY
(NaN/Inf непредставимы в формате трасс).

Числа батча: трейсы 3207 → 3223 (+16);
аудит-очередь md5 2ab4821d → c139694c;
очередь +2 строки чистым приростом
(ДВА wire-имени; хелперы ВСЕ домашние:
json_f64, compare_result, compare_legs,
merge_details, verdict; numstat
189/187 — основной вклад сдвиги
нумерации: правки use-блоков легли в
верх файлов); метки очереди не
сдвинуты: DONE 1469, NOT_STARTED 1364;
run_spec 1246 → 1248 (ДВА dispatch-
арма); Inventory Rust 3035 → 3037
(уникальный прирост +2); cp —
114.31% → 114.39% (3037/2655).
Целевой харнес — 3223/3223 (2/2
харнес-теста). Прогон полный — 11970
match / 0 fail; дельта пула бинов
(1432) к b149 НУЛЕВАЯ — 16 новых
файлов суть СЦЕНАРИИ: данные, а НЕ
новые тест-функции.

Слайс подведён: ДВА порта в ячейках;
geometry ЗАКРЫТ (2/2 witness-бина, 18
тестов). Семья ПРОДОЛЖАЕТ: на диске
остаются 3 witness-бина (accent 1,
workspace-gradient 2); дальше —
слайс 6 workspace-gradient.
## Срез 124 (INTEGRATION-151): ZenGradientGenerator.mjs,
слайс 6 «workspace-gradient» (ДВА порта —
gradientSignature (Q2514),
getGradientForWorkspace (Q2515) — ОДИН
файл: gradient_generator.rs; JS :2550-2557 /
:2559-2615). В семье 88 DONE-строк
(ядро цветовое заведено ранее);
workspace-gradient — 2 из 18 witness-бинов
(20 тестов: 8 + 12).

Форма ног слайса: ПАРА «подпись → кэш».
Q2514: JSON.stringify-массив из тройки
[theme, isDarkMode, accent-or-null] БЕЗ
пробелов-разделителей (строки T1-T7 —
REAL V8 output); theme — НЕПРОЗРАЧНАЯ
host-сериализация (порядок ключей
host-ов — пин T6; порт передаёт
theme_json ПРЯМО); accent-нога срабатывает
ТОЛЬКО при colors_len == 0 (ленивость —
пины T1/T2: счётчик вызовов в legs);
accent-тройка — через js_number_to_string
(пины T5: floats). Q2515 — оркестратор
per-workspace кэша градиентов:
signature-check (:2562-2569: совпадение
подписи + JS-truthiness градиента в
кэше), save/set/restore тройки состояния
(currentOpacity / #currentLightness /
useAlgo — :2570-2576 / :2611-2613),
dominant/native-accent fallback
(:2583-2587), explicit dark-mode ветка
(!isDefaultTheme && !isLegacyVersion —
:2588-2594), palette-сборка (:2596-2599),
cache-write (:2600-2610).

QUIRK (записан, НЕ починен): D13 — JS
identity (кэш отдаёт ТОТ ЖЕ объект при
повторе) vs Rust value-clone; :2595 —
DONE-нога get_accent_color_for_ui живёт
в домене [u8; 3]: fractional dominant-
тройки округляются js_round на входе
ноги, оригинал передаёт floats AS-IS в
rgb()-template (расхождение зафиксировано
probe-пином integer-пути).

Ячейки слайса — flag=false + seeded-hit:
pipeline-пересчёт (Q2476 get_gradient)
ОТЛОЖЕН до gradient-батча (значения
пайплайна непредставимы в формате трасс,
пока порт не трассирован); структурные
пины witness-бинов (кэш / save-restore /
ветки / palette) flag-независимы и
зеркалятся полностью; D2/D12 — seeded
hits (truthy / None gradient в кэше).
DONE-ноги бьют ПРЯМО (швы-ног НЕТ):
signature, native-accent (hex-ветка),
primary/dominant, should_be_dark,
accent-for-UI, toolbar-text-styles.

HOST-SIDE (no port trace) — резолв
workspace-theme (querySelector +
host-сериализация → raw_json + facts
шестёрка); host-resolved gen-facts
(pref-риды, AppConstants.platform,
layer_intensity, dark_mode_bias).
ДИВЕРГЕНЦИЙ СЛАЙСА НЕТ — обе ноги
портированы VERBATIM (квирки D13 и :2595
записаны выше, НЕ починены).

Двойной пин: python-реплика (24/24
witness-пина — реплика сверена с
witness-граундом: строки T1-T7, ленивость
accent-ноги, D-структура оркестратора,
hex-пробы B087, два домена округления,
title-blend) × НЕЗАВИСИМЫЙ пин по
witness-таблице проб — 20 ячеек;
лексема результата — INTEGER (зеркало
json_f64: f64 целое → INTEGER-лексема;
дробные — float-лексема); legs-observable:
accent_calls (Q2514) и accent_cache +
cache_hit/cache_write + restore-триплет
(Q2515 — откат состояния ПИНЯТ legs).

Числа батча: трейсы 3223 → 3243 (+20);
аудит-очередь md5 c139694c → ff40b4a2;
очередь +5 имён чистым приростом (ДВА
wire-имени + три wire-хелпера:
map_trace_gradient, map_cache_seed,
gradient_value_json; numstat 194/189 —
сдвиги нумерации строк: правки use-блоков
легли в верх файлов); метки очереди не
сдвинуты: DONE 1469 / NOT_STARTED 1364;
run_spec 1248 → 1250 (ДВА dispatch-арма);
Inventory Rust 3037 → 3042 (уникальный
прирост +5; имена ВСЕ новые); реестр
947 → 949 named-арм (wire_ grep
800 → 802); cp — 114.39% → 114.58%
(3042/2655). Целевой харнес —
3243/3243 (2/2 харнес-теста). Прогон
полный — 11970 match / 0 fail; дельта
пула бинов (1431 Running / 1435 result-
строк) к b150 НУЛЕВАЯ — 20 новых файлов
суть СЦЕНАРИИ: данные, а НЕ новые тест-
функции.

Слайс подведён — ДВА порта в ячейках;
workspace-gradient ЗАКРЫТ (2/2 witness-
бина, 20 тестов). Семья ПРОДОЛЖАЕТ: на
диске остаётся 1 witness-бин (accent —
get_accent_color_for_ui, 6 тестов);
дальше — слайс 7 accent (финал семьи
18/18).
## Срез 125 (INTEGRATION-152): ZenGradientGenerator.mjs,
слайс 7 «accent» (ОДИН порт —
getAccentColorForUI (Q2486) — файл
gradient_generator.rs; JS :1949-1964).
В семье 88 DONE-строк (ядро цветовое
заведено ранее); accent — 1 из 18
witness-бинов (6 тестов: unit / edge /
behavioral-grid / security — бин ЖИЛ на
диске с initial import cd31b99 — слайс
добавил К ЭТАЛОНУ трассы). ФИНАЛ СЕМЬИ:
18/18 witness-бинов.

Форма ног слайса: ПАРА «параметр →
геттер» — JS getAccentColorForUI(accentColor,
isDarkMode): ПАРАМЕТР isDarkMode
короткозамыкает ДО геттера (пин A1);
grayscale gh-15142 ранний возврат едет
с instance=true НЕ читая геттер (пин A2);
targetLightness = this.isDarkMode ? 0.62 :
0.42 — ГЕТТЕР (instance-флаг) против
ПАРАМЕТРА — та же нога is_dark=false,
РАЗНЫЕ выходы (пины A3/A4 — сплит
запинен); saturation min(1, s + 0.3) —
кап на чистом красном (пин A5);
NEGATIVE-hue ветка ((g - b) / d % 6 —
знак JS % СЛЕДУЕТ за делимым) заворачивается
через hueToRgb (пин A6); near-black
ячейка пинит край js_round (пин A7);
инертные байты <sc едут тёмным ранним
возвратом (пин A8 — witness security-пин).
Порт ЧИСТЫЙ: вызовы rgbToHsl / hslToRgb /
hueToRgb — внутренние вычисления, список
ног ПУСТ (прецедент should_be_dark_mode).

HOST-SIDE: операнд instance_is_dark_mode —
это геттер this.isDarkMode, резолв
HOST-SIDE (прецедент геттера b148);
accent_color — входной операнд (u8-тройка).
ДИВЕРГЕНЦИЙ СЛАЙСА НЕТ — нога
портирована VERBATIM (квирк: параметр
и геттер — РАЗНЫЕ источники isDarkMode —
записан в пинах A1-A4, НЕ починен).

Ячейки — 8 (A1-A8): ранние возвраты
(параметр / grayscale), оба бленда
(0.42 / 0.62), кап насыщения, negative-hue
заворот, край js_round, инертные байты.
Двойной пин: python-реплика (JS-семантика:
fmod-знак %, floor(x + 0.5) round, кап,
заворот) × НЕЗАВИСИМЫЙ witness-пин (17
ground-truth ячеек бина: тёмный ранний
возврат, grayscale-цикл 6×2, edge 0/255,
security) — 17/17 + сплит A3 != A4;
лексемы результата — СТРОКА rgb(r, g, b)
(целые u8).

Числа батча: трейсы 3243 → 3251 (+8);
аудит-очередь md5 ff40b4a2 → 75d821ff;
очередь +1 имя чистым приростом
(wire_get_accent_color_for_ui; хелперов
НЕТ — плоские скаляры; numstat 186/185 —
основной вклад в дифф — нумерация строк
(use-правки легли в верх файлов)); метки
очереди стоят: DONE 1469, NOT_STARTED
1364; run_spec 1250 → 1251 (+1 dispatch-
арм);
Inventory Rust 3042 → 3043 (уникальный
прирост +1; имя ВСЕ новое); реестр
949 → 950 named-арм; cp — 114.58% →
114.61% (3043/2655). Целевой харнес —
3251/3251 (2/2 харнес-теста).
Прогон полный: 11970 match / 0 fail;
дельта пула бинов (1431 Running / 1435
result-строк) к b151 НУЛЕВАЯ — восемь
новых файлов суть СЦЕНАРИИ: данные, а
НЕ тест-функции. Свидетель — witness-бин с
initial import (6 тестов — 6/6 ок).

Слайс подведён — ОДИН порт в ячейках;
accent ЗАКРЫТ (1/1 witness-бин, 6
тестов). СЕМЬЯ ZenGradientGenerator
ЗАКРЫТА — ФИНАЛ: 18/18 witness-бинов
(texture-кластер 6 + color-list 3 +
dark-mode 2 + elements 2 + geometry 2 +
workspace-gradient 2 + accent 1).
## Срез 126 (INTEGRATION-153): ZenSessionManager.sys.mjs,
слайс 1 «accessor cluster» (ВОСЕМЬ портов —
data Q2055 / dataWithoutCloning Q2056 /
sidebar Q2071 / sidebarWithoutCloning Q2072 /
storeFilePath Q2060 / backupFolderPath Q2061 /
debounceRegeneration Q2080 / log Q2059 — ядро
zen_session_manager.rs; JS :68-81, :123-136,
:467-473, :651-653). В семье 19 DONE-строк —
слайс 1 из 3 (слайс 2 — tab-trio + restore-
решения; слайс 3 — restore-flow + save/collect).
Witness-бины на диске: 6 (эпоха initial
import + B055: data 6 / dataWithoutCloning 6 /
sidebarWithoutCloning 6 / storeFilePath 7 /
backupFolderPath 7 / debounce 7 тестов); у
log (Q2059) бина НЕТ — опора на probe-
контракты в доках порта (b328: 47/47) +
структурный кросс-чек против wired-трейсов
window_sync log (та же форма Q2099).

Форма ног слайса: ЧЕТЫРЕ ШВА-ЦЕЛИ (все
host-side): clone-шов Cu.cloneInto (Q2055 /
делегация Q2071) — трейс пишет ответ цели как
clone_offset (wrapping-add по тегу слота —
конвенция offset_clone бина) или
clone_constant (фолд `{}`-fresh-target —
constant-target пин бина); join-шов
PathUtils.join (Q2060/Q2061) — юнит не
добавляет свой separator, пустой profile dir
уходит в шов пустой строкой (край бина);
arm-шов #deferredBackupTask.arm() (Q2080) —
ровно один вызов на invocation (пин бина);
emit-шов console.debug (Q2059) — флаг
gShouldLog ГЛУШИТ emit полностью (OFF-ячейка
без ноги — прецедент window_sync_log).

ПОДПИСЬ СЛАЙСА — ДЕЛЕГАЦИИ: Q2071 #sidebar
есть ЧИСТАЯ делегация к Q2055 (тело JS :468 —
возврат #sidebarObject.data; wire едет на
data-порт) и Q2072 — к Q2056 (тело :472; wire
едет на РЕАЛЬНЫЙ порт sidebar_without_cloning,
чьё тело и есть делегация): ОДИН и тот же
слот — РАЗНЫЕ ответы (клон против as-is —
пин 11 -> 12 против 11). Port-location Q2071
в очереди (compact_mode/sidebar.rs:37) —
canonical-name-match артефакт (ZenCompactMode
Q0962 identity-форвардер — иной JS origin,
wired в b135-138); записано, НЕ тронуто.

Результат-кодировки: ZenSidebarState едет
ГОЛЫМ identity-тегом (u64 — единственный
наблюдаемый carrier; прецедент модельного
carrier B013); path-геттеры — выводом шва
STRING (пин бина: юнит отвечает ровно тем,
что отвечает PathUtils.join); log — payload-
массивом или null (прецедент window_sync_log);
void-порты — null. Ноги: «clone» (ровно
раз — пин бина), «join», «arm», «emit» (только
при включённом флаге).

Ячейки — 22: clone-контракт 4 (passthrough /
offset / wrapping-край / constant-target),
as-is 3 (типичный / ноль / максимум),
делегации 2+2 (клон-путь против as-is-пути —
те же теги, разные ответы), path-join 3+3
(типичный / глубокий / пустой dir — литералы
VERBATIM: 20 и 19 символов), arm 1, log 4
(off / empty / order / no-join — spread
держит каждый аргумент отдельным элементом,
префикс «ZenSessionManager:» с хвостовым
двоеточием БЕЗ пробела).

ДИВЕРГЕНЦИЙ СЛАЙСА НЕТ. Квирки (записаны,
НЕ починены): цель clone и join — host-side
(трейс пишет форму ответа цели); префикс log
хвостовым двоеточием без пробела; spread без
склейки; юнит debounce не коалесцирует вызовы
(кластеризация — работа host DeferredTask).

Числа батча: трейсы 3251 -> 3273 (+22);
аудит-очередь md5 75d821ff -> 51b7a2ed;
очередь +8 имён чистым приростом
(wire_session_manager_*; хелперы f_* — имена
как в window_sync, уникальных имён не
добавили; numstat 32/19 — основной вклад
нумерация строк); метки очереди стоят:
DONE 1469, NOT_STARTED 1364; run_spec
1251 -> 1259 (+8 dispatch-арм); реестр
950 -> 958 named-арм; Inventory Rust
3043 -> 3051 (уникальный прирост +8 —
wire-имена ВСЕ новые; occ +13 — пять
хелпер-переопределений); cp — 114.61% ->
114.92% (3051/2655). Целевой харнес —
3273/3273 (2/2 харнес-теста). Прогон
полный: 11970 match / 0 fail; дельта пула
(1431 Running / 1435 result-строк) к b152
НУЛЕВАЯ — 22 новых файла суть СЦЕНАРИИ:
данные, а не тест-функции. Свидетели —
6 witness-бинов на диске (39 тестов: 39/39);
двойной пин генератора — python-реплика
JS-семантики против НЕЗАВИСИМОЙ бин-таблицы
(offset_clone grid, as-is grid, delegation
split, join-пины, длины литералов, arm-
ровно-раз, log-кросс-чек) — все пины ok.

Слайс подведён — ВОСЕМЬ портов в ячейках;
accessor cluster ЗАКРЫТ. Семья
ZenSessionManager ПРОДОЛЖАЕТСЯ: остаток
11 DONE-портов (слайс 2 — tab-trio Q2085/
Q2086/Q2087 + restore-решения Q2066/Q2067;
слайс 3 — restore-flow Q2075/Q2076 +
save/collect Q2077/Q2088/Q2089 + Q2079
getSidebarData — делегация к Q2072).
## Срез 127 (INTEGRATION-154): ZenSessionManager.sys.mjs,
слайс 2 «tab-trio + restore» (ПЯТЬ портов —
shouldCollectTab Q2085 / isBlankTabData Q2086 /
isBetterTabData Q2087 / shouldRestoreOnlyPinned
Q2066 / shouldRestoreFromCrash Q2067 — ядро
zen_session_manager.rs; JS :766-772, :780-796,
:805-812, :318-340, :342-347). В семье 19
DONE-строк — слайс 2 из 3 (слайс 3 —
restore-flow + save/collect + Q2079).
Witness-бины на диске: ТРИО (эпоха B326:
shouldCollectTab 7 / isBlankTabData 10 /
isBetterTabData 7 тестов); у restore-пары
(Q2066/Q2067) бинов НЕТ — опора на
b328-probe контракты (47/47, запинены в
доках портов: полная truth-таблица;
build-id ветка ДОМИНИРУЕТ).

Форма ног слайса 2: ТРИО — БЕЗ НОГ (вызов
isBlankTabData внутри shouldCollectTab /
isBetterTabData — intra-module композиция
(name-only, урок B348 — внутренний вызов
принадлежит порту)); restore-пара — шовная
декомпозиция: log-шов несёт
«log:{message}|key:value...» (прецедент
spaces.rs log:{message}|... — пары payload
держат VERBATIM-порядок порта buildId /
lastBuildId), pref-write шов несёт
«write_last_build_id:{key}:{value}»
(прецедент library_sections
write_last_pointer_x:{value} — имя ноги =
имя шва). Флаг gShouldLog остаётся доменом
Q2059 (порт зовёт шов безусловно —
контракт вызова шва; гейт едет на log-wire
слайса 1).

ПОДПИСЬ СЛАЙСА — ДОМИНАНТЫ ПОРЯДКА:
(1) guard «!tabData || (zenIsEmpty &&
!groupId)» ПРЕДУЩЕСТВУЕТ строке gh-12152 —
пустая вкладка без группы не спасается
sync-id; (2) build-id сравнение (STRICT
!==) ДОМИНИРУЕТ в Q2066: log ПЕРВЫЙ,
затем pref-ЗАПИСЬ НОВОГО id, затем false —
startup-преф и ppb-флаг на этой ветке НЕ
ЧИТАЮТСЯ; (3) blankness-mismatch ДОМИНИРУЕТ
в Q2087 — не-blank побеждает, при равенстве
решает ТОЛЬКО флаг кандидата (флаг kept
никогда не читается); (4) STRICT-гейт
одного entry в Q2086 — два и более entry
никогда не blank; split-view гейтит ТОЛЬКО
about:home / about:newtab. Короткое
замыкание || (Q2066: startup !== 3 прячет
второе чтение) и && (Q2067: ложный первый
операнд прячет pref-чтение) — оба чтения
чистые, не наблюдаемые.

Результат-кодировки: все ПЯТЬ портов —
bool-ответы; leg-массивы — пустые для
трио, шовные для changed-ветки Q2066 (две
ноги: log + write_last_build_id — РОВНО в
этом порядке). Извлечение трио (b326 probe
32/32): четыре bool — JS truthiness
zenIsEmpty / groupId / zenSyncId /
splitViewId; entry_urls зеркалирует .url
полей entries ПОРЯДОК (ветка «|| []» —
host-side); url None проваливает всякое
равенство-сравнение.

Ячейки — 32: collect 7 (missing / guard-
край / group+blank / group+syncid / gh-12152
short-circuit / blank / real), blank 9
(empty-entries / two-entries / stand-in url
+ split-гейты / url-undef / real), better 7
(mismatch-стороны обе + equal-blankness и
equal-nonblank по паре active/inactive —
флаг kept не читается ни на одной), srop 5
(changed / changed+empty-last / equal+
startup-other / equal+resume+ppb /
equal+resume+noppb), crash 4 (полная
truth-таблица 2x2).

ДИВЕРГЕНЦИЙ в слайсе 2 НЕТ. Квирки — записаны,
НЕ починены: guard ПРЕДУЩЕСТВУЕТ sync-id
(gh-12152 спасает только не-пустые);
STRICT «=== 1» (не «>= 1») в blank-
проверке; порядок ног (log ПЕРЕД write);
префикс «ZenSessionManager:» хвостовым
двоеточием (домен Q2059). Пин-ловушка
генератора СРАБОТАЛА на первом прогоне:
руками перепутанные ожидания srop-
truth-table (resume+ppb = TRUE, не false —
формула «!== 3 || ppb») — реплика была
ПРАВА, пины исправлены под формулу порта
(двойной пин отработал по назначению).

Числа батча: трейсы 3273 -> 3305 (+32);
аудит-очередь md5 51b7a2ed -> ae61e60f;
очередь +6 имён (5 wire_session_manager_* +
f_tab_data — ЕДИНСТВЕННОЕ новое имя
хелпера, сборка TabDataParts-каррера;
f_i64 едет на существующем имени
selector_ops); numstat 39/32; метки очереди
стоят: DONE 1469, NOT_STARTED 1364;
run_spec 1259 -> 1264 (+5 dispatch-арм);
реестр 958 -> 963 named-арм; Inventory Rust
3051 -> 3057 (уникальный прирост +6; occ
3617 -> 3624 — семь переопределений: пять
wire + f_i64 + f_tab_data); cp — 114.92% ->
115.14% (3057/2655). Целевой харнес —
3305/3305 (2/2 харнес-теста). Прогон
полный — 11970 совпадений, 0 провалов;
пул бинов к b153 стабилен НУЛЕВОЙ дельтой
(1431 Running / 1435 result-строк) — 32
новых файла суть СЦЕНАРИИ.
Свидетели — ТРИО-бины на диске (24 теста:
7 + 10 + 7; 24/24) + регрессия шести бинов
слайса 1 (39 тестов: 39/39); двойной пин
генератора — python-реплика JS-семантики
против НЕЗАВИСИМОЙ бин-таблицы (25 пинов:
трио 20 + restore-truth 5) — все пины ok.

Слайс подведён — ПЯТЬ портов в ячейках;
tab-trio + restore-решения ЗАКРЫТЫ. Семья
ZenSessionManager ПРОДОЛЖАЕТСЯ: остаток 6
DONE-портов (слайс 3 — restore-flow Q2075
onRestoringClosedWindow / Q2076
filterUnpinnedTabs + save/collect Q2077
isWindowSaveable / Q2088
collectUsedTabsFromWindows / Q2089
collectTabsData + Q2079 getSidebarData —
делегация к Q2072).
## Срез 128 (INTEGRATION-155): ZenSessionManager.sys.mjs,
слайс 3 «restore-flow + save/collect» (ШЕСТЬ портов —
onRestoringClosedWindow Q2075 / filterUnpinnedTabs
Q2076 / isWindowSaveable Q2077 /
collectUsedTabsFromWindows Q2088 / collectTabsData
Q2089 / getSidebarData Q2079 — ядро zen_session_manager.rs;
JS :560-567, :574-577, :585-592, :814-831, :840-848,
:642-644). В семье 19 DONE-строк — слайс 3 из 3;
СЕМЬЯ ЗАКРЫТА (19/19: слайс 1 — b153, 8 портов; слайс 2 —
b154, 5 портов; слайс 3 — b155, 6 портов). Witness-бины на
диске: isWindowSaveable 8 / collectUsedTabsFromWindows 15 /
collectTabsData 9 тестов (конвенция mk_tab: parts.zen_sync_id
= truthiness сырого id; пустая строка — отдельный Map-ключ).
У Q2075/Q2076/Q2079 бинов НЕТ — опора на b328 probe-контракты
(47/47, пробы ocw:*) и делегационный пин (Q2079 едет на
Q2072 as-is — конвенция делегирования b153; порт-локация в
очереди sync/model.rs:1095 — canonical-name-match-артефакт,
записан, НЕ тронут).

Кодировки слайса 3: наблюдаемое мутаций OCW/FUT едет на
POST-STATE (pinned-флаги tabs/groups после фильтра; OCW при
win_data=null — result null; undefined-tabs-нога маппится в
пустой vec HOST-side — проба ocw:undef-tabs); collect-flow
едет на списке collected-табов (zen_sync_id + url —
видимость победителя; сырой zen_sync_id — Map-ключ: None
undefined-ключ, "" отдельный ключ по SameValueZero); Q2089
едет на конверте {err, sidebar} (partial-write: присваивание
tabs ПЕРЕД throw'ом firstWindow — проба T2b). Ноги: OCW —
log-шов «log:{message}» (сообщение :564 VERBATIM; фильтр —
in-module вызов, B348); у остальных пяти портов НОГ НЕТ
(FUT — чистая мутация; saveable — чистое чтение; collect —
решения ТРИО intra-module-композиция; ctd — конверт несёт
наблюдаемое; Q2079 — делегация). ДОМИНАНТЫ порядка слайса:
guard читает SROP-флаг ПЕРВЫМ, затем aWinData?.tabs?.length;
log ПЕРЕД фильтром; порядок значений Map = порядок
первой-вставки (замена держит позицию — проба C7);
undefined-ключ коллидирует со ВСЕМИ другими undefined-
ключами (SameValueZero — проба C9); только ПЕРВОЕ окно кормит
четыре поля (T5). Квирки (записаны, НЕ починены): tabs-
фильтр Q2076 БЕЗ «?.» (оригинал бросает на undefined — оба
call-site гарантируют presence); пустая строка — отдельный
Map-ключ от undefined. ДИВЕРГЕНЦИЙ — НЕТ.

Wire — тот же семейный файл wirings/session_manager.rs
(family-append слайсов 1-2): +6 wire-имён
(wire_session_manager_*), восемь хелперов (f_win_data /
f_collected_tab / f_state_window / f_state_windows /
f_sidebar_prev + энкодеры win_state_json / collected_json /
sidebar_json — ВСЕ новые уникальные имена); очередь +14 имён
(md5 ae61e60f -> 6c6988d9; numstat 53/39); run_spec 1264 ->
1270 (+6 dispatch-арм); реестр 963 -> 969 named-арм;
Inventory Rust=3057 -> 3071 (уникальный прирост +14; occ
3624 -> 3638); cp — 115.14% -> 115.67% (3071/2655).
Целевой харнес — 3347/3347 (2/2 харнес-теста). Прогон
полный — 11970 совпадений, 0 провалов; дельта пула к b154
НУЛЕВАЯ (1431 Running / 1435 result-строк) — 42 новых
файла суть СЦЕНАРИИ. Свидетели — бины слайса 3 (32 теста:
8 + 15 + 9; 32/32); двойной пин генератора — python-реплика
JS-семантики против НЕЗАВИСИМОЙ бин-таблицы (38 пинов:
saveable 10 + collect 14 + ctd 6 + b328-ocw/fut 8) — все
пины ok.

Слайс подведён — ШЕСТЬ портов в ячейках; семья
ZenSessionManager ЗАКРЫТА — 19/19 DONE-портов.
## Срез 129 (INTEGRATION-156): ZenPinnedTabManager.mjs,
слайс 1 «B234 handler-кластер» (ШЕСТЬ портов —
onTabIconChanged Q2991 / _onTabClick Q2998 /
resetPinChangedUrl Q3025 /
removeTabContainersDragoverClass Q3027 / dragIndicator
Q3028 / onTabLabelChanged Q3032 — ядро
pinned_tab_handlers.rs; JS :104-111, :171-180, :988-995,
:1025-1031, :1033-1040, :1196-1200). В семье 19 DONE-
строк — слайс 1 из 2; слайс 2 (b157) везёт свободные
функции менеджера + listener Q2988 + событийную пару
Q2996/Q3007. Witness-бины ЕСТЬ (эпоха B234 — ground
truth reference_* шести handler-бинов; проба b234_probe.js
P1-P6, PROBE_OK). DEFERRED WITH RECORD (прецедент b98
стабов): Q2992 setEssentialTabIcon (println-стаб), Q3005
resetPinnedTab (observer.emit-стаб), Q3006
replacePinnedUrlWithCurrent (println-стаб), Q3030
canEssentialBeAdded (placeholder container_tab_id +
атрибут-источник дивергенция) — едут entry-ем, НЕ
трассами.

Кодировки слайса 1: наблюдаемое — список ног (порядок
вызовов швов); result null (ПЯТЬ void-портов),
dragIndicator несёт handle элемента (u64 — кэш возвращает
UNCHANGED, свежая лестница — новый handle). Ноги:
«dispatch:{tab}:{EVENT}» (VERBATIM-имена ZenTabIconChanged
/ ZenTabLabelChanged), «hasAttr / removeAttr / removeProp:
{tab}:{KEY}», «setIcon:{tab}:{url|null}» (Q2992-шов —
null-url — литерал «null»), «getBoolPref:{KEY}» (VERBATIM-
ключ zen.pinned-tab-manager.wheel-close-if-pending),
«closeTabShortcut:{event}:{tab}:{pref}» (Q3010-шов —
options сплющен), «removeIndicator / createElement /
setId / appendChild». ДОМИНАНТЫ порядка слайса: dispatch
ПЕРВЫМ (иконка), затем guard «zen-essential»; STRICT
button === 1 + element TRUTHINESS; кэшированный
dragIndicator — НОЛЬ ног (лестница не запускается);
имя label-события ОТЛИЧАЕТСЯ от имени icon-события.
Квирки (записаны, НЕ починены): сброс состояния
_dragIndicator = null — host-side (порт не несёт
состояния); async Promise-обёртка _onTabClick — host-side
(B224). ДИВЕРГЕНЦИЙ — НЕТ.

Wire — НОВЫЙ семейный файл wirings/pinned_tab_manager.rs
(семья не wired — ПЕРВЫЙ wire семьи): +6 wire-имён
(wire_pinned_tab_manager_*), четыре хелпера (f_u64 /
f_bool / f_opt_u64 / f_opt_str — имена-дубли домашнего
шаблона, прецеденты b139/b141, модуль-приватные,
коллизий нет); новый файл 327 строк; очередь +10 имён
(md5 6c6988d9 -> c67b588e; numstat 70/25 tracked);
run_spec 1270 -> 1276 (+6 dispatch-арм); реестр 969 ->
975 named-арм; Inventory Rust=3071 -> 3077 (уникальный
прирост +6 — ВСЕ wire-имена новые; occ 3638 -> 3648); cp —
115.67% -> 115.89% (3077/2655). Целевой харнес —
3371/3371 (2/2 харнес-теста). Прогон полный — 11970
совпадений, 0 провалов; дельта пула к b155 НУЛЕВАЯ
(1431 Running / 1435 result-строк) — 24 новых файла суть
СЦЕНАРИИ. Свидетели — ground truth reference_* шести
handler-бинов (эпоха B234); двойной пин генератора —
python-реплика JS-семантики против НЕЗАВИСИМОЙ бин-
таблицы (17 пинов: otic 3 + otc 5 + rpcu 2 + rtcd 3 +
di 2 + otlc 2) — все пины ok.

Слайс подведён — ШЕСТЬ портов в ячейках;
ZenPinnedTabManager — слайс 1 из 2 (слайс 2 — b157:
ДЕВЯТЬ реальных портов + ЧЕТЫРЕ записанных стаба).
## Срез 130 (INTEGRATION-157): ZenPinnedTabManager.mjs,
слайс 2 «менеджер-фриформы + listener + события» (ДЕВЯТЬ
портов — log Q2990 / maxEssentialTabs Q2995 / getTabState
Q2997 / onResetPinButtonMouseOver Q3003 /
onResetPinButtonMouseOut Q3004 / expandedSidebarMode
Q3029 — ядро pinned_tab_manager.rs; addPinnedTabListener
Q2988 — pinned_tab_listener.rs; _onPinnedTabEvent Q2996 /
editPinnedUrl Q3007 — pinned_tab_events.rs; JS :97-102,
:139-141, :167-169, :213-216, :218-221, :1042-1046, :61-63,
:143-165, :246-294). СЕМЬЯ ЗАКРЫТА — 19/19 DONE-строк
(ПЯТНАДЦАТЬ wired: слайс 1 — b156 ШЕСТЬ + слайс 2 ДЕВЯТЬ;
ЧЕТЫРЕ отложенных строки WITH RECORD — прецедент b98 стабов
b156: Q2992 setEssentialTabIcon / Q3005 resetPinnedTab /
Q3006 replacePinnedUrlWithCurrent / Q3030
canEssentialBeAdded — едут entry-ем, НЕ трассами).
Witness-бины ЕСТЬ (эпоха B198/B234 — менеджер-бины +
событийные бины; доменные сетки
behavioral_independent_reference_over_domain).

Кодировки слайса 2: log несёт массив emitted-payload
(прецедент window_sync_log) + ногу «emit» (РОВНО один раз;
guard-off — null + НОЛЬ ног); maxEssentialTabs — чистый
passthrough lazy-pref (ноль ног); getTabState — порядок
«get» -> «parse» (probe P3 get-before-parse); mouse-пара —
ноги «accel:{event}» / «sublabel:{tab}:false» (VERBATIM
false literal, probe P5) + post-state поля hovered (null —
поле удалено); expandedSidebarMode — нога
«getAttribute:{KEY}» + STRICT === «true» (probe P6:
null/«TRUE»/«false» — false); listener — POST-список
(порядок + дубликаты сохранены, пустой handler НЕ
фильтруется); событийная пара — ЧИСТО ДАТОВАЯ (результат-
зеркало 7 bool / 11 полей, ноги пусты). ДОМИНАНТЫ порядка
слайса: hovered-set ПЕРЕД accel-ногой; sublabel ПЕРЕД
delete поля; enabled-guard ПЕРЕД switch; ??=-fallback
ПЕРЕД pinned-guard; initial-url ||-цепочка (пустой state-url
падает на browser spec); prompt-guard ПЕРЕД fixup;
unchanged-skip ПЕРЕД image-цепочкой. Квирки (записаны, НЕ
починены): stale-комментарий [Fall through] после
TabPinned-break НЕ воспроизведён (порт); l10n-резолв
значений — host-side (VERBATIM-иды — константы wire).
ДИВЕРГЕНЦИЙ слайса 2 — НЕТ.

Двойной пин генератора: python-реплика JS-семантики против
НЕЗАВИСИМОЙ бин-таблицы (17 пинов: 15 одиночных + 2 доменные
сетки 16+12 комбинаций) — все пины ok; пин-ловушка НЕ
сработала (первый прогон).

Слайс подведён — ДЕВЯТЬ портов в ячейках;
ZenPinnedTabManager — семья ЗАКРЫТА: 19/19 (ПЯТНАДЦАТЬ
wired + ЧЕТЫРЕ записанных стаба).
## Срез 131 (INTEGRATION-158): ZenMigrationUtils.sys.mjs,
слайс 1 «arc-readers кластер» (ВОСЕМЬ портов —
arcProfileId Q1960 / arcSpaceTitle Q1961 / arcSpaceIcon
Q1962 / arcColor Q1963 / arcSpaceTheme Q1964 /
colorBrightness Q1966 / spaceThemeFromArc Q1967 / clamp
Q1968 — ядро arc_readers.rs; JS :112-117, :119-124,
:126-137, :144-158, :168-219, :221-223, :230-255, :231;
73 ячейки трасс). В семье 16 DONE-строк — слайс 1 из 2
(слайс 2 — b159: pairs Q1958 / normalizeUrl Q1959 /
childrenOf Q1971 / convert Q1972 / filterArcPlan Q1973 /
ofProfile Q1974 / bookmarkChildrenToItems Q1979 /
flattenTabs Q1981 — семья закроется 16/16). Witness-бины
ЕСТЬ (СЕМЬ бинов — zen_migration_arc_* x5 +
color_brightness + space_theme_from_arc; оракул-таблицы;
пробы P1-P19 записаны в doc-комментариях arc_readers.rs).

Кодировки слайса 1: ВСЕ ВОСЕМЬ портов ЧИСТО ДАТОВЫЕ —
ZERO LEGS (вход = plain data на injected carrier; ни DOM,
ни FFI, ни host-state). Энкодеры зеркалят RUST-структуры
snake_case (прецедент b157 event_result_json /
edit_result_json): ArcThemeResult {colors, intensity,
noise, overlay} (ключи совпадают в JS и Rust);
ArcSpaceTheme {kind, gradient_colors, opacity, texture,
texture_type} (JS type/gradientColors/textureType); entry
{c, is_custom, algorithm, is_primary, lightness, kind};
u8-яркость — INT, [f64;3]-каналы — FLOAT (255.0 не 255).
Carrier arcProfileId несёт JS 3-уровневую форму
(custom._0.directoryBasename; Rust-carrier сворачивает _0
slot — observationally-identical позиция);
min_space_opacity — HOST-EXTRACTED константа
(kMinSpaceOpacity :43 — macosx 0.3 / иначе 0.25).
Квирки (записаны, НЕ починены): colorBrightness
NaN-дивергенция (Rust f64::max игнорирует NaN -> 0; JS
Math.max пропагирует -> NaN) — ИСКЛЮЧЕНА из пина;
visit-fallback BTreeMap-порядок Rust vs JS insertion —
ячейки его избегают; lone-surrogate code points —
representation limit (Rust String не может нести);
±Inf/NaN/usize::MAX кейсы — только в пин-таблицах
(не JSON-представимы). clamp Q1968 — INLINE-стрелка
внутри spaceThemeFromArc (JS :231): overflow-ячейки
биновые (P15: intensity 2.0 -> 0.8, noise 5 -> 0.9375),
underflow-ячейки HAND-DERIVED из VERBATIM-формулы
(intensity -1 -> 0.25, noise -3 -> 0). ДИВЕРГЕНЦИЙ
поведения слайса 1 — НЕТ.

Двойной пин генератора: python-реплика JS-семантики
против НЕЗАВИСИМОЙ бин-таблицы (1132 пин-проверки: 8
портовых пинов + доменная сетка яркости 256x4 = 1024
против точно-рационального оракула бина (40v + 51) /
102) — все пины ok; emitted-ячейки кросс-чекают реплику
против bin-sourced ожиданий.

Слайс подведён — ВОСЕМЬ портов arc-readers в ячейках;
ZenMigrationUtils — слайс 1 из 2 (слайс 2 — b159;
семья закроется на 16/16).
## Срез 132 (INTEGRATION-159): ZenMigrationUtils.sys.mjs,
слайс 2 «family finale» (ВОСЕМЬ портов —
pairs Q1958 / normalizeUrl Q1959 / childrenOf Q1971 /
convert Q1972 / filterArcPlan Q1973 / ofProfile Q1974 /
bookmarkChildrenToItems Q1979 / flattenTabs Q1981 —
ядро src/zen/migration/: lib.rs (pairs :150 + of_profile
:175 + impl filter_arc_plan :109 / flatten_tabs :30) +
utils.rs (normalize_url :62 + convert :191 +
bookmark_children_to_items :354); JS :73-82, :89-102,
:318-329, :330-364, :403-413, :407-408, :543-568,
:593-597; 78 ячеек трасс). Семья 16 DONE-строк ЗАКРЫТА —
16/16 (слайс 1 «arc-readers кластер» был b158).
Witness-бины ЕСТЬ (ШЕСТЬ бинов — zen_migration_pairs /
normalize_url / convert / filter_arc_plan / of_profile /
bookmark_children_to_items — оракул-таблицы; +
host_migration_items_tests — B6-адаптер childrenOf;
flattenTabs Q1981 — THIN WITNESS: единственный
inline-test test_flatten_tabs в src/zen/migration/tests.rs
— якорная ячейка + реплика-расширения).

Кодировки слайса 2: ДВА parse-дабла (каждый wire везёт
СВОЙ witness-дабл) — normalizeUrl PARSED (fake_parse-
контракт бина: «scheme://rest» -> (scheme+":",
"PARSED(scheme://rest)"), ASCII-домен схемы); convert /
bookmarkChildrenToItems AS-IS (parse_seam-контракт: href
= вход). childrenOf Q1971 — B6 host-side (решение B6:
порт остаётся непортированным — items-Map + parentID-
fallback обход живут в src/host/migration_items.rs;
wire везёт РЕАЛЬНЫЙ адаптер MigrationItems::from_pairs_array
+ children_of; legs childrenOf/convert едут raw pairs-array
формой). TYPE_FOLDER/TYPE_BOOKMARK (TF=2/TB=1) — HOST-
EXTRACT константы Gecko (решение B6; wire-константы по
конвенции бинов). normalizeUrl — NOT-flat доступ
zen::migration::utils::normalize_url (NAME-ONLY коллизия
с DONE space_routing normalize_url Q2369 — прецедент B355).
Кодировки записей: convert/bcm — JS-порядок ключей
(type, url, title[, renamed] — renamed ТОЛЬКО как true,
ключ ОТСУТСТВУЕТ при false); carrier-деревья — snake_case
Rust-структурные ключи (прецедент b157/b158); flatten-
pass-through сохраняет объект как есть (wire-энкодер =
4 ключа Rust-структуры). Квирки (записаны, НЕ починены):
pointer-equality falsy-guard filterArcPlan (не JSON-
наблюдаема); URL.isInstance нога normalizeUrl :90-92
host-side; P12 seam-once + purity-тесты не JSON-наблюдаемы;
null-child bcm — carrier subsumes. ДИВЕРГЕНЦИЙ поведения
слайса 2 — НЕТ.

Двойной пин слайса 2: python-реплика JS-семантики
против НЕЗАВИСИМОЙ бин-таблицы (70 пин-проверок — восемь
портовых witness-таблиц); emitted-ячейки кросс-чекают
реплику против bin-sourced ожиданий. Пин-ловушка
СРАБОТАЛА на первом прогоне — 5 расхождений (ошибочная
форма witness-таблиц: ЧЕТЫРЕ CHILDREN_BIN-записи во
вложенной парной форме вместо плоского pairs-array + одна
корневая ссылка depth_boundary_32_no_push); исправлены
в ТАБЛИЦАХ генератора, реплика не тронута — второй
прогон 70/70 ok.

Слайс 2 подведён — ВОСЕМЬ портов в ячейках; семья
ZenMigrationUtils ЗАКРЫТА — 16/16 (arc-readers + family
finale).
## Срез 133 (INTEGRATION-160): ZenShareManager.mjs,
слайс 1 «serialize кластер» (ВОСЕМЬ портов —
serializeSplitGroup Q2308 / serializeItems Q2313 /
serializeFolder Q2314 / serializeTab Q2315 /
serializeIcon Q2316 / serializeTheme Q2317 /
serializeGradientColor Q2318 / parseCssColor Q2319 —
ядро src/zen/share/: serialize_ops.rs (serialize_split_group
:109 + serialize_folder :149 + serialize_tab :190 +
serialize_icon :241 + serialize_theme :276 +
serialize_items :365 + serialize_gradient_color :557) +
style_ops.rs (parse_css_color :32); JS :102-110, :194-231,
:233-239, :241-259, :261-272, :274-285, :287-321,
:323-335; 79 ячеек трасс). В семье 16 DONE-строк — слайс
1 из 2 (слайс 2 — b161: восемь оставшихся портов, семья
закроется на 16/16).
Witness-бинов НЕТ (прецедент b156/b157): оракул —
python-РЕПЛИКА JS-семантики + PROBE-КОНТРАКТЫ,
транскрибированные из doc-комментариев портов (b233 P1-P5
/ b332 62/62 S+G-серии / b235 P1-P2 + purity); генератор
пинит реплику против контрактной таблицы (88 проверок),
emitted-ячейки кросс-чекают реплику против ДВУХ
наблюдаемых — результата И последовательности ног. Wire
зовёт НАСТОЯЩИЕ порты со seam-колбэками, пишущими ноги в
порядке вызова порта (B223+ паттерн); ноги —
query-sequence свидетели (|| short-circuit S5, ternary
short-circuit S10, continue-after-split S8). JS eager
filter-then-map chain против interleaved-цикла порта в
serializeSplitGroup — переплетение вызовов
семантически незначимо (результаты идентичны —
записано в заметках ячейки, НЕ починено). Карриеры несут
snake_case Rust-struct ключи (прецедент b157/b158);
JS-shape ответы (tab/folder/splitView/gradient-color)
несут JS-порядок ключей — serde_json Map-равенство
независимо от порядка.

## Срез 134 (INTEGRATION-161): ZenShareManager.mjs,
слайс 2 «share/style кластер» (ВОСЕМЬ портов —
enabled Q2304 / shareFolder Q2306 / shareSplitView Q2307 /
showCreateError Q2312 / ensureStyles Q2320 /
setHostTabSubtitle Q2321 / clearHostTabSubtitle Q2322 /
importGradientColor Q2338 — ядро src/zen/share/: lib.rs
enabled :43 + share_ops.rs четыре порта (:49/:86/:142/
:183) + style_ops.rs три хелпера (:141/:166/:204); JS
:52-54, :83-88, :90-100, :176-190, :342-351, :353-362,
:364-373, :783-789; 32 ячейки трасс). СЕМЬЯ ЗАКРЫТА —
16/16 (слайс 1 «serialize кластер» — b160).
Witness-бинов НЕТ (прецедент b156/b157/b160): оракул —
python-реплика JS-семантики и probe-контракты,
транскрибированные из doc-комментариев портов (b376
F1-F6 / S1-S7 / E1-E7 / G1-G5 + b235 P3/P4/P5 + purity);
генератор пинит реплику против контрактной таблицы (35
проверок), emitted-ячейки кросс-чекают реплику против
ДВУХ наблюдаемых — результата И последовательности ног
(32). Unit-порты (результат null) несут payload-ноги
createAndCopyLink (прецедент about_copy_build_info —
компактный JSON, порядок ключей BTreeMap serde_json);
shareSplitView error-нога едет ЧЕРЕЗ НАСТОЯЩИЙ порт
Q2312 showCreateError (the B373 same-batch delegation —
ноги newShareError + consoleError + showToast); ноги
interleaved-цикла serializeSplitGroup — в порядке вызова
порта (JS eager filter-then-map — семантически
незначимое переплетение, прецедент b160). Квирки
(записаны, НЕ починены): querySelector-результат
setHostTabSubtitle течёт в l10n.setArgs БЕЗ null-check;
короткий массив importGradientColor -> «undefined»
(деструктуризация); undefined-code showCreateError ->
server-description fallback.

## Срез 135 (INTEGRATION-162): ZenDragAndDrop.js,
слайс 1 «drag-and-drop семья» (ПЯТНАДЦАТЬ портов —
isTab Q1022 / isTabGroupLabel Q1023 / isEssentialsPromo
Q1024 / greatestOverlap Q1036 / isMovingTab Q1038 /
clearSpaceSwitchTimer Q1042 / _splitDropReady Q1051 /
handle_windowDragEnter Q1055 / _placeOf Q1061 /
landDragImage Q1062 / clearDragOverVisuals Q1073 /
_moveTogetherSelectedTabs Q1075 / getDragImageOffset
Q1077 / countEssentialColumns Q1078 /
makeDragImageNonEssential Q1086 — ядро
src/zen/drag_and_drop/: zen_drag_and_drop.rs
тринадцать портов (:38/:63/:78/:106/:123/:155/:183/
:222/:250/:286/:316/:345/:375) + drag_image.rs
make_drag_image_non_essential :173 + browser/base.rs
Browser::is_tab :25; JS :11-14, :456-475, :673-675,
:737-742, :909-911, :1043-1053, :1192-1194, :1205-1212,
:1568-1574, :1597-1599, :1772-1784, :1801-1814,
:2211-2250; 48 ячеек трасс). НОВАЯ семья — wire-файл
wirings/zen_drag_and_drop.rs (hand-fixture
drag_and_drop_* трассы едут library.rs-wiring для
ДРУГИХ портов). DONE-тир семьи ЗАКРЫТ — 15/15 (остаток
50 NS-строк — слой 5, отдельная цель).
Witness-бинов НЕТ (прецедент b156/b157/b160/b161):
оракул — python-реплика JS-семантики и probe-контракты,
транскрибированные из doc-комментариев портов (b164
C1-C10 / P20/P22 + b324 74/74 G/T/W/L/V/O/C-серии +
B014 fold + R2 empty-original-mirror + drag_image.rs
module-docs); генератор пинит реплику против контрактной
таблицы (99 проверок — все пины ok; пин-ловушка
СРАБОТАЛА на первом прогоне — кодировка legs пустого
elements-домена: landOnElements:[]| против
landOnElements:| — исправлено на стороне генератора,
реплика не тронута); emitted-ячейки кросс-чекают реплику
против ДВУХ наблюдаемых — результата И последовательности
ног (48), плюс field_final-состояние для state-портов.
Кодировка: wire зовёт НАСТОЯЩИЕ порты через seam-колбэки,
пишущие ноги в порядке вызова порта (B223+ паттерн).
isTab wire едет R2 empty-original-mirror стабом
(записанный TRUE-домен — base.rs:25, НЕ починено).
isMovingTab carrier — fn-pointer shape (без capture —
thread-ячейки DND_FT_MOVING/DND_LOG, прецедент
library_sections.rs DL_FT_NAME). State-порты
(clearSpaceSwitchTimer + handle_windowDragEnter) несут
field_final observable (прецедент spaces.rs
field_final_delta — сброс таймера + out-of-window флаг).
makeDragImageNonEssential — чистая data-in/out модель
(MakeDragImageUpdate кодируется snake_case struct-ключами;
NaN/Infinity-ячейки не representable в трейс-формате —
только конечные значения). Квирки (записаны, НЕ
починены): timer id 0 FALSY (пропуск clear И reset);
offsetTop 0 валиден (гард моделирует ELEMENT);
getDragImageOffset порог СТРОГО > 1, литеральная пара
(18, 18), width/height не читаются; landDragImage
чистит visuals БЕЗУСЛОВНО до gReduceMotion-гарда;
handle_windowDragEnter — `?? []` nullish
итеерирует ничего; countEssentialColumns `columns||null`
zero-fold; absent-element isEssentialsPromo шорткатит
БЕЗ seam-вызова; 50ms-таймер makeDragImageNonEssential
всегда срабатывает (нет cancel-пути).

## Срез 136 (INTEGRATION-163): ZenLiveFoldersManager.sys.mjs,
слайс 1 «live-folders семья» (ПЯТНАДЦАТЬ портов —
observe Q1842 / handleEvent Q1843 / onCommand Q1844 /
onActionButtonClick Q1846 / onTabGroupRemoved Q1847 /
getFolder Q1848 / getSyncableFolderData Q1849 /
adoptSyncedFolder Q1850 / deleteFolder Q1853 /
applyDefaultStateValues Q1857 / makeCompositeId Q1860 /
storePath Q1861 / readStateFromDisk Q1862 /
writeStateToDisk Q1863 / saveState Q1864 — ядро
src/zen/live_folders/: lib.rs шесть портов (:66/:75/
:82/:131/:164/:195) + manager_ops.rs девять портов
(:37/:90/:141/:261/:435/:478/:514/:549/:607); JS 723
строки (:101-112, :114-135, :136-157, :185-190,
:192-199, :201-203, :212-228, :230-247, :401-428,
:564-570, :606-608, :612-614, :616-624, :626-633,
:635-680); 54 ячейки трасс). ПЕРВАЯ wire-семья модуля
— wire-файл wirings/zen_live_folders.rs (950 строк).
DONE-тир семьи ЗАКРЫТ — 15/15 (остаток 13 NS-строк —
слой 5, отдельная цель). Witness-бинов НЕТ (прецедент
b156/b157/b160/b161/b162): оракул — python-реплика
JS-семантики и probe-контракты, транскрибированные из
doc-комментариев портов (B331 state-trio probe 30/30 +
B401 manager-триада + df1-df10 / oc1-oc10 / he1-he10 /
ss1-ss12 / ac/ob/sy/ad-серии); генератор пинит реплику
против контрактной таблицы (113 проверок — все пины
ok); emitted-ячейки кросс-чекают реплику против
наблюдаемых — результата, последовательности ног и
field_final-состояния для state-портов (54). Кодировка:
wire зовёт НАСТОЯЩИЕ порты через seam-колбэки,
пишущие ноги в порядке вызова порта (B223+ паттерн);
MAP-riding порты несут таблицу папок в call free-JSON
(b162 call-riding конвенция — facts:{} пустой).
ДЕТЕРМИНИЗМ-ПРАВИЛО (записанный квирк — прецедент
split_view/search/sync «the probe sorts too»): Rust-ядро
итерирует HashMap/HashSet (рандомизированный порядок —
JS Map хранит INSERTION-порядок); wire проектирует
SORTED — рекорды save_state сортируются по id ВСЕГДА;
ноги сортируются при размере карты >= 2 (однопапочные
ячейки держат НАТУРАЛЬНЫЙ порядок вызова — полный
фазовый witness); ноги observe сортируются по (id, kind)
при размере >= 2 (stop ранжируется перед start —
соседство внутри папки выживает); dismissed/map-
проекции сортируются ВСЕГДА (домены множеств).
Квирки (записаны, НЕ починены): `||=` — FALSY-
присваивание (interval 0 ЗАМЕНЯЕТСЯ на 1800000, не ??=);
lastFetched ||= 0 value-wise no-op для 0; пустой объект
options TRUTHY — сохраняется; writeStateToDisk — data
присваивается БЕЗУСЛОВНО до ветки, ветки mutually
exclusive, литерал _save VERBATIM (подчёркивание — wire
data); readStateFromDisk — ctor один раз на вызов,
«lz4» VERBATIM, data-чтение ПОСЛЕ load; deleteFolder —
префикс-фильтр ТОЧНЫЙ `${id}:` («ab:x» выживает от
«a:»), JS назначает НОВЫЙ Set (identity swap), Rust
retains in place — value-equivalent, ASYNC folder.delete()
промис плавает (не awaited — B205/B257); saveState —
#isInitialized-гейт, folder None прерывает ВСЁ сохранение
ДО tabs-loops («browser is quitting»), пустой item-id
FALSY → skip + sublabel НЕ читается, label null
сохраняется (SS7), write-back — прямой запись поля (NO
seam — значение через рекорд); handleEvent — регистр
чувствителен, TabUngrouped/TabClose or-pattern, default
SILENT; onCommand — target-гейт + l10n-триплет,
неизвестные id SILENT; getSyncableFolderData — JS delete
стирает ключи, Rust carrier несут None (2-ключевой
carrier-домен — A10-конвенция; остальные ключи state
carrier не представляет — записанная carrier-симуляция);
adoptSyncedFolder — duplicate-гейт ПЕРВЫЙ (registry не
запрашивается), undefined-тип едет «undefined», defaults
применяются к spread-копии ctor-state, stateRestored-
промис host-resolved; observe — wake_notification
регистр-чувствителен, stop-before-start соседство;
onActionButtonClick — отсутствующий атрибут
короткозамыкает, l10n null сохраняется (<null> маркер).
Инциденты: (1) выдуманная нога tabsStateWriteback — у
порта НЕТ seam'а (прямая запись поля); удалена из
генератора/пинов/ячеек ДО харнес-прогона (харнес поймал
бы — реплика не тронута); (2) пять ошибок компиляции
(Ref-serialize, sort_by_key-сигнатура, replace-deref) —
исправлены; (3) js_origin не-ASCII (em-dash/«») —
нормализован в ASCII при эмиссии (прецедент трейсов
b162). Wire-side фиксов НЕ потребовалось — порты
поведенчески совпали с оракулом с первого прогона.

## Срез 137 (INTEGRATION-164): ZenKeyboardShortcuts.sys.mjs,
слайс 1 «kbs семья» (ЧЕТЫРНАДЦАТЬ портов —
normalizeModifiers Q1302 / bindingFrom Q1303 /
bindingFromLegacy Q1304 / bindingFromAttributes Q1305 /
sameBinding Q1306 / defaultBindingOf Q1307 /
legacyFilePath Q1308 / conflictsEnabled Q1313 /
getConflict Q1314 / getDefaultConflict Q1315 /
setConflict Q1316 / applyDefaultConflicts Q1317 /
addKeys Q1319 / getShortcut Q1321 — ядро src/zen/kbs/:
shortcuts.rs тринадцать портов (:131/:147/:154/:181/
:229/:264/:291/:322/:359/:401/:442/:509/:557) +
add_keys.rs один порт (:28); JS 643 строки (:162-189,
:199-212, :213-218, :220-222, :224-232, :240-262,
:268-270, :339-344, :350-355, :361-363, :365-373,
:380-387, :406-440, :507-509); 51 ячейка трасс).
ПЕРВАЯ wire-семья модуля — wire-файл wirings/zen_kbs.rs
(667 строк). DONE-тир семьи ЗАКРЫТ — 14/14 (остаток
13 NS-строк — слой 5, отдельная цель). Witness-бинов
НЕТ (прецедент b156/b157/b160/b161/b162/b163): оракул —
python-реплика JS-семантики, а также probe-контракты,
транскрибированные из doc-комментариев портов (b182
BF/BL/CE/GS-серии + b183 GC/SC/AD-серии + T0 + b184
NM/SB-серии + b186 D-серии); генератор пинит реплику
против контрактной таблицы (88 проверок — все пины ok);
emitted-ячейки кросс-чекают реплику против наблюдаемых
— результата и последовательности ног (51; TOTAL 139
проверок). Кодировка: wire зовёт НАСТОЯЩИЕ порты через
seam-колбэки, пишущие ноги в порядке вызова порта
(B223+ паттерн); DELEGATE-цепи несут структурную
общность (B178/B182/B183/B184 прецеденты):
bindingFromAttributes и defaultBindingOf принимают
binding_from-шов — wire-seam closure пишет delegate-ногу
и зовёт НАСТОЯЩИЙ binding_from со своим normalize-
closure, ноги фиксируют ПОЛНУЮ цепь; table-lookup порты
(getConflict/getDefaultConflict/setConflict) кормят
conflict_of-шов из port-owned таблицы
CONFLICT_DEFAULT_BY_ID (B181 KEPT-table прецедент —
таблица есть DATA порта, НЕ шов). ДЕТЕРМИНИЗМ-КВИРКОВ
НЕТ: normalize_modifiers сортирует+дедуплицирует внутри
(JS Set-порядок не наблюдаем — sorted-unique значения
идентичны); BTreeMap key-категорий SORTED by
construction; таблица конфликтов — фиксированный массив
(порядок вставки = порядок таблицы: 17 zen id ПЕРВЫЕ,
затем 27 website). Квирки (записаны, НЕ починены):
normalize — platform EXACT == (регистр/trim неважны к
значению), meta на win DROPPED, unknown DROPPED,
trim+lower, sort+dedup, ALWAYS-STRING («» нет хитов);
binding_from — non-empty keycode ПОГЛОЩАЕТ key (else-
if), «»-гейты на keycode И key, uppercase ASCII-
идентичен; binding_from_legacy — filter по truthiness
сохраняет insertion order, ?? {} → пустой срез,
key/keycode RAW; same_binding — null ≡ «» коалесинг,
&& short-circuit (чистые — не наблюдаемо), platform
ОДИН снимок; default_binding_of — гейт BOTH-falsy (null
И «»; пробел TRUTHY), l10n truthy, LAST-WINS, unknown
ignored, throw → console.error-as-data (НЕ rethrow) +
продолжение с исходными falsy, modifiers ЧИТАЕТСЯ
ПОСЛЕДНИМ, formatMessages SYNC-seam; legacy_file_path —
результат = ответ шва VERBATIM; conflicts_enabled —
dotted pref key VERBATIM (точки, не подчёркивания),
default true; get_conflict — membership ПЕРЕД таблицей,
stored-member VERBATIM даже при absent id, иначе
fallback → ask; set_conflict — гейт THROWS точным
шаблоном «Unknown shortcut conflict choice: <value>»,
set НЕ зовётся на throw-пути, equal-to-default →
хранится NULL; apply_default_conflicts — missing
element SILENTLY skipped (?.), атрибут DASHES «zen-
website-conflict-default», порядок таблицы (17 zen
ПЕРВЫЕ, 27 website), multi-use seams; add_keys
duplicate-id — JS spread { ...a, ...b } last-wins vs
Rust Vec extend ОБА элемента — carrier-дивергенция
ЗАПИСАНА НЕ починена (ячейка ak_duplicate_ids_carrier
пинит Rust-поведение); не-duplicate сценарии
JS-faithful. Инциденты: (1) первая версия build_pins —
паттерн [1:] возвращал кортеж (result, legs) вместо
legs-списка — секция пинов переписана (хелпер
with_legs) ДО первого прогона; (2) legs-аргумент в 9
прямых пинах (TypeError — реплика вызвана без legs);
(3) delegate-вызов в rep_binding_from_legacy (TypeError
— rep_binding_from вместо rep_binding_from_core);
(4) ?? {}-колллапс modifiers None — краш пина BL2;
(5) presence-folded форма expected — 7 пинов (BL4 + шесть
D-пинов; encode_binding роняет None-поля). ВСЕ инциденты —
генератор-сторона, ДО харнес-прогона. Wire-side фиксов
НЕ потребовалось — cargo check/clippy чисты с первой
попытки, харнес 2/2 (3828/3828) с первого прогона.

## Срез 138 (INTEGRATION-165): ZenMods.mjs,
слайс 1 «mods семья» (ТРИНАДЦАТЬ pub free-function портов —
styleSheetPath Q2002 / updatePref Q2020 / handleDisableMods
Q2003 / getStylesheetPathForMod Q2004 / modsRootPath Q2021 /
modsDataFile Q2022 / compareVersions Q2014 / composeModApiUrl
Q2015 / sanitizeModName Q2019 / enableMod Q2033 / disableMod
Q2034 / updateMods Q2035 / isModInstalled Q2040 — ядро
src/zen/mods/: lib.rs девять портов (:91/:101/:107/:114/:124/
:131/:248/:305/:330) + lifecycle.rs четыре порта (:43/:72/
:106/:138); JS 716 строк (:52-54, :56-58, :60-62, :292-319,
:321-324, :407-410, :412-414, :416-418, :420-422, :598-607,
:609-618, :620-627, :708-711); 51 ячейка трасс. getModFolder
Q2023 (lib.rs:83, JS :424-426) — приватный скаффолд-метод
(fn не pub, МЁРТВЫЙ в Rust-коде — 0 вызовов; потребляется
host-side как mod_folder-аргумент getStylesheetPathForMod);
wire-слой зовёт только ПУБЛИЧНЫЕ порты («wires call the REAL
ports») — getModFolder ЗАПИСАН, НЕ wire-ится (прецедент
отложения скаффолд-портов: ZenWelcome println!-моки /
ZenSpaceRoutingManager «LEFT UNTOUCHED» / target_for_drop);
квирк записан: PathBuf::join("") → хвостовой разделитель
(замерено «/profile/chrome/zen-themes/»). ПЕРВАЯ wire-семья
модуля — wire-файл wirings/zen_mods.rs (418 строк). DONE-тир
семьи ЗАКРЫТ — 14/14 (13 wire-портов + getModFolder записан;
остаток 26 NS-строк — слой 5, отдельная цель). Witness-бинов
НЕТ (прецедент b156/b157/b160/b161/b162/b163/b164): оракул —
python-реплика JS-семантики + probe-контракты,
транскрибированные из doc-комментариев портов (b388 P1-P15
compareVersions + b349 SN1-SN11 sanitizeModName / CA1-CA7
composeModApiUrl + b242 P1-P4 lifecycle-квартет + B052-B054
path-join контракты); генератор пинит реплику против
контрактной таблицы (43 проверки — все пины ok); emitted-
ячейки кросс-чекают реплику против наблюдаемых — результата
и последовательности ног (51; TOTAL 94 проверки). Кодировка:
wire зовёт НАСТОЯЩИЕ порты через seam-колбэки, пишущие ноги
в порядке вызова порта (B223+ паттерн); PathUtils.join-швы
записывают пару/триплет VERBATIM (прецедент zen_kbs
legacy_file_path); lifecycle-ноги записывают OPAQUE u64
mods-handle операции в порядке порта (прецедент B240 w-seam);
enable_mod/disable_mod twins НЕ реэкспортируются на уровне
mods (twin-коллизия с gZenMarketplaceManager в marketplace.rs
— модульная заметка lifecycle.rs B242), wire импортирует
полный путь zen::mods::lifecycle::*; facts:{} ПУСТОЙ
(b162 call-riding конвенция). ДЕТЕРМИНИЗМ-КВИРКОВ НЕТ (порты
PURE или leg-детерминированы). Квирки (записаны, НЕ починены):
compareVersions — «v1 STRICTLY LESS v2» (НЕ three-way —
дивергенция имени/семантики ЗАПИСАНА; caller :546 композует
!compareVersions(new, cur ?? "0.0.0") && new != cur); только
STRING-нога (object/number-ветки — записанные дивергенции,
недостижимы от caller :546); numeric-< нога ПЕРВЫЙ true →
break; LOOSE != между двумя строками = строковое сравнение
(«01» ≠ «1» — probe P14); undefined → число 0 (padding-0
РАВНО «0» — P6; «» ≠ «0» — P7); NaN < x = false (P8);
«1.0.» РАВНО «1.0» (P13); равные → false (P1);
version_segment_number —
пустой = 0, форма [-]digits(.digits?) иначе NaN, overflow →
±Inf; composeModApiUrl — mod_id RAW (БЕЗ encodeURIComponent —
CA2), пустой id → double-slash (CA3), «theme» трижды
(интенциональная CI-константа в оригинальном комментарии);
sanitizeModName — None → «theme-undefined» (optional-
chaining short-circuit, SN4), префикс «theme-» (НЕ «mod-» —
backwards compatibility), CASE сохранён (SN1), ЦИФРЫ
стрипятся (NON_NAME_RE исключает 0-9 — SN2/SN11), дефис +
подчёркивание выживают (SN3), run спецсимволов → одно
удаление (+ квантификатор, SN8); updatePref — PURE
константа VERBATIM (31 символ); handleDisableMods — одиночная
zero-аргументная делегация (Q2007 host-side target);
path-геттеры — литералы PORT-OWNED (chrome/zen-themes БЕЗ
.css у modsRootPath; zen-themes.json 15 символов у
modsDataFile), результат = ответ шва VERBATIM;
enableMod/disableMod — 4 ноги: getMods (OPAQUE u64, plain
bracket — null-результет крашит host-side, ЗАПИСАНО) →
console.warn VERBATIM «[ZenMods]: Enabling/Disabling mod
${name}» → set_enabled (true/false) → writeJSON (data_file
PLAIN); updateMods — !mods guard (EMPTY map TRUTHY → skip
fallback — B238 truthiness family), legs write +
checkForModChanges (Q2038 DEFERRED seam); isModInstalled —
null mods → false БЕЗ lookup-ноги (?. short-circuit),
Boolean-truthiness mirror (is_some()). Инциденты: (1) CELLS
первая версия — гуиллеметы «» в notes (не-ASCII в js_origin)
— нормализованы в ASCII-кавычки ДО эмиссии (pure-ASCII
правило b162-b164; кириллица SN10/CA4 запинена в генераторе,
НЕ эмисится — покрыта witness-бинами); (2) остаток мусорного
кода в пине is_mod_installed_P4_null_legs (условное
выражение) — ужат до простого with_legs ДО первого прогона.
ОБА инцидента — генератор-сторона, ДО харнес-прогона (ASCII-
гард генератора поймал (1) до записи файлов). Wire-side
фиксов НЕ потребовалось — cargo check/clippy чисты с первой
попытки, харнес 2/2 (3879/3879) с первого прогона.

## Срез 139 (INTEGRATION-166): zen-settings.js,
слайс 1 «marketplace семья» (ЧЕТЫРНАДЦАТЬ pub free-function
портов — observe Q0005 / removeMod Q0009 / disableMod Q0010 /
enableMod Q0011 / checkForUpdateClick Q0002 /
_checkForThemeUpdates Q0006 / modsList Q0007 / _initImportExport
Q0003 / _importThemes Q0012 / _initDisableAll Q0004 /
_exportThemes Q0014 / init Q0001 / _buildModsList Q0015 /
Promise Q0013 — ядро src/zen/mods/marketplace.rs (:13/:19/:30/
:42/:54/:68/:79/:96/:116/:202/:256/:313/:472/:1129); JS 728
строк (:12-94, :47-53, :96-107, :109-142, :144-146, :148-153,
:155-160, :167-171, :173-177, :179-183, :185-257, :206-221,
:259-306, :308-713); 43 ячейка трасс. Q0008
_triggerBuildUpdateWithoutRebuild (settings/mods_update.rs:9,
JS :162-165) — остаток слайса 2 (порт потребляется ВНУТРИ
disable/enable marketplace-портов :37/:49 —
trigger_build_update_without_rebuild); DONE-тир семьи 15.
НОВАЯ wire-семья — wire-файл wirings/zen_settings.rs (1358
строк). Witness-бинов для ячеек НЕТ (прецедент b156/b157/
b160-b165): оракул — python-реплика JS-семантики +
probe-контракты, транскрибированные из reference_*-моделей
14 port-phase witness-бинов (tests/zen_mods_*_tests.rs — они
И ЕСТЬ контрактная таблица); генератор пинит реплику против
контрактной таблицы (32 проверки — все пины ok); emitted-
ячейки подтверждают реплику по наблюдаемым — результату
и порядку ног (43; TOTAL 75 проверок). Кодировка:
wire вызывает НАСТОЯЩИЕ порты через seam-колбэки; ноги пишутся
в порядке вызова порта (B223+ паттерн); listener-регистрации
отбрасывают свои колбэки (init_disable_all toggle-listener —
исключение: слот Rc<RefCell<Option>>, fired из call-фактов
fire/pressed — witness-bin fire path); швы, НЕ срабатывающие
в записанных сценариях, пишут «unexpected:»-маркер (stray hit
→ лишняя нога → harness failure); build_mods_list element-
counter ОБЩИЙ для трёх creator-швов (create / xul /
fragment — последовательность e-токенов); query_selector
возвращает «q:{sel}»-токен; facts:{} ПУСТОЙ (b162
call-riding конвенция). ДЕТЕРМИНИЗМ-КВИРКОВ НЕТ. Квирки
(записаны, НЕ починены): _importThemes — сброс боксов
REVERSED (SUCCESS первым, потом ERROR); TimeoutReached/
Cancelled abort ДО input.remove() (утечка input — early-
return квирк :234-236; cancel-листенер чистит таймер, но
НИКОГДА не resolve — pending-квирк :223-226); import timeout
60000 мс (IMPORT_TIMEOUT_MS VERBATIM); _exportThemes — guard
result==returnOK||returnReplace AND file truthiness; catch →
error + бокс; indent 2 VERBATIM; default_string «zen-mods-
export» / default_extension «json» / append_filter «JSON
Files»+«*.json» VERBATIM; init — combined falsy guard (:18-20)
+ latch guard (:22-24) + awaited build Err stops the sequence
(:45); _buildModsList — dnrb guard сбрасывает флаг в false
(:313-316); sanitize ИНЛАЙН (name.replace(' ',"-") —
witness-bin модель, отдельной ноги НЕТ); sort-компаратор без
ноги (один mod — 0 вызовов); warn invalid option type
(boolean) + unknown pref type (slider) VERBATIM; checkbox
getBoolPref (default ?? false) + host-ответ; string pref
debounce(500) DEBOUNCE_DELAY_MS VERBATIM; dotted property →
dash-sanitized id; toggle listener 400 мс
(TOGGLE_REENABLE_TIMEOUT_MS — в ячейках НЕ fired).
Метрики: трассы 3879 -> 3922 (+43); cp 122.11% -> 122.86%
(rust 3242 -> 3262, +20: 14 wires + 6 helper-имён); occ
3849 -> 3875 (+26: 14 wires + 12 хелперов); mine 3353 ->
3373 (+20 — wire-имена уникальны, хелпер-имена
дедуплицируются: f_str/f_opt_str/f_str_raw/f_bool/f_opt_bool/
new_legs); реестр 1073 -> 1087 named-арм (+14); run_spec
1424 -> 1438 строк (+14); очередь md5 112e1768 -> 2715dd3a
(audit-регенерация — tool-managed); DONE 1469 / NS 1364
инвариантны. Инциденты: (1) генератор-сторона, ДО харнес-
прогона — синтаксическая ошибка invalid-option ячейки
(пропущена закрывающая скобка prefs-списка) + name_label
токен e17 → e16 (warn-путь НЕ инкрементит counter — бин
:836-838 контракт); пины result-портов (ML/IDA/ET)
возвращали только результат, НЕ кортеж (result, legs) —
добавлен rl()-хелпер; checkbox/string-ячейки унаследовали
нумерацию dropdown (e18/e19-e21 → e11/e12-e13 — counter
per-run); _skeleton_legs markup — configure/homepage-кнопки
вычисляются из мода (MOD_BETA fragment). Всё поймано
пин-кросс-чеками генератора ДО эмиссии файлов (43 трассы,
pure-ASCII гард); (2) wire-сторона — 4 варнинга (dead_code
f_u64 — удалён; type_complexity listener_slot — ToggleSlot
алиас; 2 x doc_lazy_continuation — строка с ведущим «+» в
доке переформулирована) — структурные фиксы, гейты чисты с
первого прогона после фиксов; харнес 2/2 (3922/3922) с
первого прогона.

## Срез 140 (INTEGRATION-167): zen-settings.js,
слайс 2 «marketplace семья» — ОДИН pub free-function порт
Q0008 _triggerBuildUpdateWithoutRebuild
(settings/mods_update.rs:9 — trigger_build_update_without_
rebuild (:9-15); JS :162-165; 4 строки, easy). ЗАКРЫТИЕ
DONE-тира семьи 15/15 (слайс 1 — ЧЕТЫРНАДЦАТЬ портов b166;
Q0008 ехал ВНУТРИ disable/enable :37/:49 — b167 пишет порт
ОТДЕЛЬНО). 1 ячейка трасс. Witness-контракт — INLINE
lib-crate пара (settings/tests.rs: TU1 order+literal — флаг
ПЕРЕД триггером (:163 затем :164), литерал ровно true; TU2
each_dispatch_once — каждый шов ровно один вызов).
Генератор пинит реплику против контракта (3 пина — все ok);
emitted-ячейка кросс-чекает (1; TOTAL 4 проверки).
Wire-токены ног — семейная конвенция b166 («flag_true» +
«update»); witness-лог-слова — порт-side имена контракта.
Кодировка: seam-колбэки, ноги в порядке вызова порта (B223+
паттерн); facts:{} пустой (b162 call-riding конвенция).
ДЕТЕРМИНИЗМ-КВИРКОВ НЕТ (порт — две прямые строки, ноль
веток). Наблюдение (записано, НЕ починено — lib-crate
заморожен): doc-комментарий mods_update.rs:7 указывает
«(Q0007)» — устаревший Q-номер (очередь: Q0007 = modsList
:155). Метрики: трассы 3922 -> 3923 (+1); cp 122.86% ->
122.9% (rust 3262 -> 3263, +1: wire-имя; хелперы
переиспользованы); occ 3875 -> 3876; mine 3373 -> 3374;
реестр 1087 -> 1088 named-арм (+1); run_spec 1438 -> 1441
строк (+3 — длинное имя арма развернуто fmt в блок); очередь
md5 2715dd3a -> c667e7d7 (audit-регенерация — tool-managed);
DONE 1469 / NS 1364 инвариантны. Инцидентов НЕТ —
quick-гейты чисты с первого прогона (check 120 / clippy 192
/ eq_op 2 — baseline без дрейфа); харнес 2/2 (3923/3923) с
первого захода.

## Срез 141 (INTEGRATION-168): ZenPGOTraining.sys.mjs,
семья (pgo) — СЛАЙС 1 «pgo семья» — ДВЕНАДЦАТЬ pub
free-function портов (log Q0876 / trainingPages Q0878 / accent
Q0879 / now Q0887 / command Q0895 / page Q0897 /
toggleCompactMode Q0898 / enterCompactMode Q0899 /
leaveCompactMode Q0900 / topBrowsingContext Q0910 / boost Q0912 /
clearBoost Q0913; ядро src/zen/common/pgo_training.rs —
:26/:300/:10/:53/:66/:33/:88/:105/:121/:138/:236/:188; JS 542
строки; DONE-тир семьи 12 — СЛАЙС 1 ЗАКРЫВАЕТ тир 12/12). 31
ячейка трасс. Witness-контракт — ОДИННАДЦАТЬ port-phase бинов
(9 zen_pgo_training_*_tests.rs + zen_common_log_tests.rs +
zen_common_training_pages_tests.rs — они И ЕСТЬ контрактная
таблица; у page-порта БИНА НЕТ — порт-тело + JS-цитата).
Генератор пинит реплику против бинов (37 пинов); emitted-ячейки
кросс-чекают (31 — результат + порядок ног; TOTAL 68 проверок).
Конвенции ног: имена швов (dump / performance_now / top_chain /
get_element_by_id:{id} / do_command:{handle} / event:{topic} /
toggle / settle:{ms} — VERBATIM 6 на :513/:515); boost/clear
MIRROR-наблюдаемые — final-state токен final:{data}:
{rotation}:{inverted} (прецедент library.rs keeping_final;
guard-кейсы пишут НЕТРОНУТЫЙ mirror — B1/C1). boost/clear
RESULT — written-state return (прецедент B361 step;
transient-значения CLEARED делегацией :514 ПЕРЕД финальным
settle — проба B6, ЗАПИСАНО, НЕ починено). Ключи state-JSON —
имена RUST-полей структуры (ZenBoostsState без serde — json!
сборка вручную, прецедент boosts_editor SetDotPosWritten). log
RESULT — dumped-шаблон (префикс + сообщение + завершающий
newline). now — json_f64-нормализация (целые лексемы INTEGER-
формой; ячейка 0.0 несёт 0). accent — u32-честность (packed
nscolor превышает i32::MAX — C7). page — ветка негативного
индекса (idx < 0 -> None; согласие с JS undefined).
training_pages — квирк T11 trim-дивергенции (FEFF/NEL —
ЗАПИСАН в бине, НЕ трассирован — ASCII-формат трасс).
Метрики: трассы 3922 -> 3923 было b167; теперь 3923 -> 3954
(+31); cp 122.9% -> 123.6% (rust 3263 -> 3281, +18 уникальных
имён: 12 wire + 6 хелперов — f_u32 / f_u32_raw / f_i32_at /
state_from_call / state_value / final_leg; cp дедупит 9
совпадающих имён хелперов; occ 3876 -> 3903 (+27); mine 3374 ->
3392 (+18); реестр 1088 -> 1100 named-арм (+12); run_spec 1441
-> 1453 строк (+12); очередь md5 c667e7d7 -> 5313e400
(audit-регенерация — tool-managed, x2 стабилен); DONE 1469 /
NS 1364 инвариантны; остаток 1217 инвариантен. NEW wire-файл
wirings/pgo_training.rs — 531 строка (12 wire-функций + 15
хелперов; twin-имена log/page/command — полный путь
crate::zen::common, прецедент B121/B172). Инциденты: (1) пин
PG2 поймал реальную грань — при len=1 негативный индекс
(-1 % 1 = 0 -> pages[0]; Rust и JS согласны); ячейка
исправлена, порт НЕ тронут (lib frozen); (2) borrow-ошибка
log-wire (E0597/E0382 — замыкание move-забирает RefCell) —
структурный фикс Rc-clone + локальный clone (НЕ #[allow]);
(3) эм-тире в note-текстах — ASCII-нормализация в генераторе
(трассы pure ASCII). Quick-гейты чисты: check 120 / clippy 192
/ eq_op 2 — baseline без дрейфа; харнес 2/2 (3954/3954) —
первый заход, без повторных запусков.

## Срез 142 (INTEGRATION-169): ZenLittleWindow.sys.mjs +
ZenLittleWindowChrome.mjs, семья (little_window) — СЛАЙС 1
«little_window семья» — ДЕСЯТЬ pub free-function портов
(windowSize Q1771 / stored Q1772 / rememberWindowSize Q1773 /
positionAtCenter Q1776 / baseWindow Q1783 / failureText Q1789 /
isUrlbarOnly Q1793 / userContextId Q1794 / onViewClose Q1800 /
shortenSpaceName Q1817; ядро src/zen/little_window/chrome.rs —
:89/:117/:150/:337/:181/:232/:9/:201/:15/:276; JS 1205 строк
(sys 331 + Chrome 874); DONE-тир семьи 12 строк — слайс 1
покрывает 10: ДВЕ clamp-строки (Q1770/Q1812) — ТОТ ЖЕ
физический порт boosts selector_ops.rs:62 (Q0598 уже wired;
записано, НЕ переподключать)). 31 ячейка трасс. Witness-
контракт — ДЕСЯТЬ port-phase бинов (zen_little_window_*:
base_window / failure_text / is_urlbar_only / on_view_close /
position_at_center / remember_window_size / shorten_space_name /
stored / user_context_id / window_size — они И ЕСТЬ контрактная
таблица). Генератор пинит реплику против бинов (36 пинов);
emitted-ячейки кросс-чекают (31 — результат + порядок ног;
TOTAL 67 проверок). Конвенции ног: xulStore-швы — ПОЛНЫЙ
пересылаемый набор аргументов через пайпы (прецедент
add_data_flavor / bindingFrom — P-T2 security-witness едет на
ноге: дефисный store-id «zen-little-window» и URL
«chrome://browser/» пинятся механически, вариант с
подчёркиванием ушёл бы в ДРУГОЙ store): get_value:{url}|
{store}|{name} и set_value:{url}|{store}|{name}|{value};
base-window нога query_base_window:{window} (окно едет как
DATA — BW4/security); download_string:{id} (VERBATIM
l10n-ids — F10); on_view_close делегация close_unless_navigating
(без аргумента); шов-безпортовые (чистые computed +
identity-геттеры) ног НЕ пишут (прецедент b168 accent —
пустой вектор ног). failure_text RESULT — closure-ответ
wire-owned детерминированный формат L({id}) (ид едет И на ноге
И в результате — F2/F10); blocked-нога — НОЛЬ вызовов closure
(F1/F8). shorten RESULT несёт U+2026 эллипсис (порт-влада —
JSON \u2026 escape держит трейс PURE ASCII). user_context_id —
json_f64-нормализация (целые лексемы INTEGER-формой; домен
только JSON-представимый — NaN/Infinity НЕ
JSON-представимы, бины пинят Rust-сторону). Квирки (записаны,
НЕ починены): stored — Number.isFinite-гейт редуцируется к
parse-success (parseInt даёт finite или NaN — никогда
+/-Infinity; порт-док :106-110); parseInt PREFIX (42abc -> 42 —
S5); position -0.5 -> 0 (JS Math.round = floor(x + 0.5), НЕ
half-away-from-zero — C3; i64-носитель прячет signed zero);
shorten passthrough возвращает ОРИГИНАЛ, НЕ join (S6);
remember round half-up асимметрия (-2.5 -> -2 — R2).
Метрики: трассы 3954 -> 3985 (+31); cp 123.6% -> 124.0% (rust
3281 -> 3293, +12 уникальных имён: 10 wire + 2 хелпера —
xul_leg / f_f64_at; cp дедупит 7 совпадающих имён хелперов —
new_legs / f_str / f_bool / f_i64 / f_f64 / f_opt_str /
f_str_array; occ 3903 -> 3922 (+19); mine 3392 -> 3404 (+12);
реестр 1100 -> 1110 named-арм (+10); run_spec 1453 -> 1463
строк (+10); очередь md5 5313e400 -> d8e3882a (audit-
регенерация — tool-managed, x2 стабилен); DONE 1469 / NS 1364
инвариантны; остаток 1217 инвариантен. NEW wire-файл
wirings/little_window.rs — 446 строк (10 wire-функций + 9
хелперов; импорт полного пути crate::zen::little_window::
chrome::* — twin-коллизий НЕТ). Инциденты: (1) УСТАРЕВШИЕ
Q-НОМЕРА — doc-комментарии chrome.rs :7/:13 и два ранне-
батчевых бина (is_urlbar_only :88 / on_view_close :82)
цитируют ПРЕ-РЕГЕНЕРАЦИОННЫЕ номера Q1762/Q1769; АКТУЛЬНЫЕ
строки очереди Q1793/Q1800 (очередь канонична, tool-managed;
трейс js_origin цитирует АКТУЛЬНЫЕ) — ЗАПИСАНО, НЕ починено
(ранне-батчевые файлы FROZEN); (2) clamp-дубли Q1770/Q1812 ->
Q0598 уже wired — записано, НЕ переподключать; (3) U+2026 —
порт-влада, JSON-escape держит трейсы PURE ASCII. Quick-гейты
чисты: check 120 / clippy 192 / eq_op 2 — baseline без дрейфа;
харнес 2/2 (3985/3985) с первого прогона; полный сьёт
11970/0 @ 1432 бинов (дельта НУЛЕВАЯ — новые трейсы суть
СЦЕНАРИИ, число тест-функций не меняется).

## Срез 143 (INTEGRATION-170): ZenEmojiPicker.mjs, семья
(emoji_ops) — СЛАЙС 1 «emoji семья» — СЕМЬ pub free-function
портов (emojiList Q0713 / svgList Q0714 / searchInput Q0715 /
clearEmojis Q0717 / setAllowNone Q0718 / selectEmoji Q0724 /
getSVGURL Q0726; ядро src/zen/common/emoji_ops.rs —
:65/:79/:92/:35/:148/:202/:13; JS 306 строк). DONE-тир семьи —
7 строк: слайс 1 ЗАКРЫВАЕТ тир 7/7; NS-остаток семьи 10 строк
(init / handleEvent / emojis / changePage / onSearchInput /
filter / onPopupShowing / onPopupShown / onPopupHidden / open) —
слой 5 (порт filter Q0720 — NS, НЕ wired). 22 ячейки трасс.
Witness-контракт — ЧЕТЫРЕ port-phase бина
(zen_common_emoji_list_tests.rs покрывает ВСЕ ТРИ element-
геттера через family-independence pin;
zen_common_clear_emojis_tests.rs;
zen_emoji_ops_set_allow_none_tests.rs;
zen_emoji_ops_select_emoji_tests.rs — они И ЕСТЬ контрактная
таблица); у get_svgurl БИНА НЕТ — порт-тело + JS-цитата несут
контракт (прецедент b168 page). Генератор пинит реплику против
бинов (35 пинов); emitted-ячейки кросс-чекают (22 — результат +
порядок ног; TOTAL 57 проверок). Конвенции ног: element-геттер
шов get_element_by_id:{id} (прецедент b168 pgo — PORT-OWNED
VERBATIM литералы «PanelUI-zen-emojis-picker-list/-svgs/-search»
едут на ноге КАК ПОЛУЧЕННЫЕ: три суффикса pairwise-distinct —
опечатка ушла бы в ДРУГОЙ литерал, пинится механически);
attribute-швы remove_attribute:{attr} и set_attribute:{attr}|
{value} (VERBATIM «hide-none-option» + ЗНАЧЕНИЕ «true» — S6
пин); base64-шов emoji_to_base64:{input} (до-конверсионный
emoji едет на ноге); опциональные коллбэки on_select:{resolved}
/ promise_resolve:{resolved} (RESOLVED post-conversion значение
— None рендерится null, пустая строка — ПУСТЫМ хвостом — E2
edge); hide_popup делегация hide_popup (без аргумента);
шов-безпортовые (чистые computed + state-переход) ног НЕ пишут
(прецедент b168/b169 — пустой вектор ног). Base64-stand-in —
wire-owned детерминированный формат B64({input}) (прецедент
b169 L({id}): цепочка btoa — JS-global FFI, промежуточная UTF-8
binary-строка НЕ представима как Rust &str — порт-док
:184-189; шаблон data-URI — VERBATIM порта, едет в РЕЗУЛЬТАТЕ).
select_emoji RESULT — written-state carrier {has_selection,
last_selected_emoji} — RESOLVED значение (прецедент b168
written-state). get_svgurl RESULT — VERBATIM-префикс
«chrome://browser/skin/zen-icons/selectable/» + иконка (иконка
едёт как DATA — injection-shaped вход НИКОГДА не вычисляется —
прецедент BW4/security). clear_emojis RESULT — post-delete
carrier {emojis: null} — поле ОТСУТСТВУЕТ вне зависимости от
предыдущего opaque handle (0/1/u64::MAX — type-level инертность).
Квирки (записаны, НЕ починены): (1) select_emoji — JS различает
null и undefined в #lastSelectedEmoji; Rust Option хлопает оба
в None (прецедент B161 falsy-collapse — порт-док :121-125);
(2) пустая строка — falsy ТАКЖЕ (JS truthiness — :255
Boolean(emoji) роутит её на SET-путь) но state ДЕРЖИТ «» (НЕ
None — E2 пин); (3) SVG-гейт SHORT-CIRCUIT (falsy emoji НИКОГДА
не достигает startsWith — chrome://-нога НЕ конвертируется —
E6 пин). Метрики: трассы 3985 -> 4007 (+22); cp 124.0% ->
124.3% (rust 3293 -> 3301, +8 уникальных имён: 7 wire +
callback_leg — cp дедупит 4 совпадающих хелпера — new_legs /
f_str / f_bool / f_opt_u64; type-alias EmojiCb именем не
считается); occ 3922 -> 3934 (+12: 7 wire + 5 хелперов); mine
3404 -> 3412 (+8); реестр 1110 -> 1117 named-арм (+7); run_spec
1463 -> 1470 строк (+7); очередь md5 d8e3882a -> 07988bfe
(audit-регенерация — tool-managed, x2 стабилен; +12 строк);
DONE 1469 / NS 1364 инвариантны; остаток 1217 инвариантен.
NEW wire-файл wirings/emoji_ops.rs — 381 строк (7 wire-функций
+ 5 хелперов + 1 type-alias; импорт полного пути
crate::zen::common::* — BARE-имена портов, twin-коллизий НЕТ —
проверено по реестру: все семь имён свободны). Инциденты:
(1) clippy type_complexity x2 на Option<&dyn Fn(Option<&str>)> —
поправлено ЛОКАЛЬНЫМ type-alias EmojiCb<'a> (порт-прецедент
emoji_ops.rs:173 — структурный фикс, БЕЗ #[allow]); (2)
needless_option_as_deref — emoji передаётся ПРЯМО (Option<&str>
уже); (3) гильеметы в js_origin — ASCII-нормализация в
генераторе (трейсы PURE ASCII — эм-тире -> дефис, « » ->
латинские кавычки). Quick-гейты чисты: check 120 / clippy 192 /
eq_op 2 — baseline без дрейфа; харнес 2/2 (4007/4007) с
первого прогона; witness-бины 33/33 (8+5+7+13); полный сьёт —
дельта НУЛЕВАЯ ожидаема (новые трейсы суть СЦЕНАРИИ, число
тест-функций не меняется).

## Срез 144 (INTEGRATION-171): ZenLibraryDownloadsSection.mjs,
семья (downloads-section remainder) — СЛАЙС 1 — ДЕСЯТЬ pub
free-function портов из ОДИННАДЦАТИ анонсированных
(disconnectedCallback Q1530 / onDownloadAdded Q1539 /
onDownloadRemoved Q1541 / updated Q1543 / onShown Q1544 /
fileName Q1545 / matchesQuery Q1549 / computeVisible Q1553 /
iconUrl Q1554 / isActionShown Q1570; ядра —
src/zen/library/sections/downloads_lifecycle.rs
:54/:106/:151/:198/:241/:271/:303/:331 + sections/downloads.rs
:489/:591; JS 835 строк — :95/:156/:170/:187/:199/:207/:238/
:259/:281/:488). DONE-тир семьи — 43 строки очереди: 32 уже
wired + 10 новых wires — тир ЗАКРЫТ 42/43; ОДНА строка
(previewUrl Q1555, JS :295) — SHARED PORT: JS-тело
VERBATIM-идентично widget Q1497 #previewUrl
(ZenLibraryWidget.sys.mjs:580), физический порт widget.rs:362
УЖЕ wired (ключ widget_preview_url, 4 трейса) — строка
ЗАПИСАНА, НЕ переподключена (прецедент clamp Q1770/Q1812 ->
Q0598 — b169; сама очередь указывает Q1555 на widget.rs:362;
module-док downloads_lifecycle.rs явно фиксирует shared-port
решение). NS-остаток семьи — 15 строк — слой 5 (не тронут).
42 ячейки трасс. Witness-контракт — ДЕСЯТЬ port-phase бинов
(они И ЕСТЬ контрактная таблица; compute_visible-бин БЕЗ
downloads infix): 7+7+7+8+7+10+7+15+7+7 = 82 теста.
Генератор пинит реплику против бинов (69 пинов);
emitted-ячейки кросс-чекают (42 — результат + порядок ног;
TOTAL 111 проверок). Конвенции ног: lifecycle super-ноги
super_disconnected / super_updated:{carrier} / super_shown;
data/menu-цепочки remove_view:{h} / hide_popup:{h} /
remove_menu:{h}; БЕЗУСЛОВНЫЕ nullify-ноги nullify_data /
nullify_menu (прецедент Q1698/Q1683 — стреляют ДАЖЕ при
absent handle); list-опы push_download:{d} /
splice_download:{i}:{d} (added) / splice_download:{i}
(removed); in-family schedule-нога schedule_update (Q1542
DONE порт через шов); refreshed-set запись add_refreshed:{d}
ПЕРЕД refresh:{d} (UP3 — membership ВЫЖИВАЕТ при failed
refresh); console-error нога log_error:{msg} (.catch-ветка —
B309); shown-ноги rebuild_refreshed / request_update;
PathUtils stand-in path_utils_filename:{path} (прецедент
b169 L({id}) — ambient global инъектируется как шов);
matches_query name-нога file_name:{d}; compute_visible
bare-швы active_types / when_cutoff (РОВНО ОДИН вызов даже
на EMPTY списке — CV13) + per-row file_type:{h} /
end_time:{h} ноги В REVERSE ORDER + the CHAINED matches_query
file_name:{h} ноги (in-family Q1549 порт едет как шов —
consumer-ports-take-seams); is_blocked нога is_blocked:{d}
(ТОЛЬКО unblock-ветка — IA5). f64-домен: trace JSON НЕ несёт
NaN/Infinity — undefined endTime маппится в null (wire
маппит null -> NaN — документированный хост-маппинг);
Infinity-пробы остаются BIN-ONLY (генератор пинит). Квирки
(записаны, НЕ починены): (1) onDownloadAdded — insertBefore 0
FALSY (JS truthiness — push-путь даже если список ДЕРЖИТ 0 —
DA4); not-found и falsy cases CONVERGE на push (-1 sentinel);
(2) onDownloadRemoved — null menuDownload НИКОГДА не матчит
handle (JS null === number — DR5: 0 handle НЕ матчит null);
(3) updated — add_refreshed-запись ПЕРЕД refresh
(membership выживает при failure — UP6: нет retry на поздних
хук-ранах); (4) fileName — space-путь « » TRUTHY (JS string
truthiness — шов получает « » VERBATIM — FN4); (5)
matchesQuery — пустой query матчит ВСЁ (contains("") — MQ4);
OR SHORT-CIRCUITS (name-нога hits -> url-нога SKIPS);
(6) computeVisible — REVERSE итерация (newest first — CV1);
&& SHORT-CIRCUIT (types empty -> file_type NEVER runs;
cutoff falsy -> end_time NEVER runs); query guard (empty ->
matches_query NEVER runs — CV9); limit PUSH-THEN-CHECK
(limit 0 отвечает ОДИН элемент — CV11 QUIRK; VERBATIM >=);
NaN endTime -> comparison false -> SKIP; bare-швы РОВНО 1
вызов даже на пустом списке (CV13); (7) iconUrl — пустой И
null путь оба отвечают unknown-иконкой (succeeded-флаг НЕ
влияет на guard — IC1/IC2); «/» TRUTHY (IC6); шаблон
VERBATIM; (8) isActionShown — switch-ветки CASE-SENSITIVE
(«Pause» -> DEFAULT true, НЕ pause-ветка); resume-конъюнкция
требует ОБОИХ полей (IA2); default покрывает пустую action
(IA4); isBlocked-шов стреляет ТОЛЬКО на unblock (IA5).
Метрики: трассы 4007 -> 4049 (+42); cp 124.3% -> 124.71%
(rust 3301 -> 3311, +10 уникальных wire-имён — дедупликации
НЕТ, все десять уникальны; type-struct DownloadsCvRow именем
не считается — прецедент b170 EmojiCb); occ 3934 -> 3944
(+10); mine 3412 -> 3422 (+10); реестр 1117 -> 1127
named-арм (+10); run_spec 1470 -> 1480 строк (+10); очередь
md5 07988bfe -> 2113712b (audit-регенерация — tool-managed,
x2 стабилен; Inventory-числа 3934->3944 / 3412->3422 /
Rust=3301->3311 + сдвиги нумерации; DONE/NS-метки не
тронуты); DONE 1469 / NS 1364 инвариантны; остаток 1217
инвариантен. Wire — семейный файл wirings/library_sections.rs
(+10 wire-функций ДОПИСАНО в хвост — перед тест-модулем;
импорт полного пути
crate::zen::library::sections::downloads_lifecycle в
алфавитной позиции после downloads; DownloadsCvRow —
host-side opaque-row struct (B172 opaque-конвенция —
пресуществующие ссылки :1996/:2052); compute_visible —
цепочка РЕАЛЬНОГО in-family matches_query-порта как шва
(consumer-ports-take-seams); end_time null -> NaN —
документированный хост-маппинг). Все 10 wire-имён + 10
dispatch-ключей свободны (проверено по реестру: коллизий
НЕТ). Инциденты: (1) compute_visible bare-швы — первые 6
сценариев diverged (замыкания || types / || cutoff не пушали
ноги active_types / when_cutoff) — поправлено (структурный
фикс); (2) ложный PASS witness-гейта с несуществующим именем
бина (zen_library_sections_file_name_tests — без downloads
infix; grep-логика гейта ошибку cargo не поймала) —
ПЕРЕЗАПУЩЕН с правильными именами всех 10 бинов — PASS
(наблюдение за тулой — НЕ чинил: тулы вручную не трогаю);
(3) гильеметы в js_origin — ASCII-нормализация генератора
(трейсы PURE ASCII: эм-тире -> дефис, « » -> латинские
кавычки). Quick-гейты чисты: check 120 / clippy 192 / eq_op
2 — baseline без дрейфа; харнес 2/2 (4049/4049) — после
фикса bare-швов; witness-бины 82/82 (10 бинов); полный
сьёт — дельта НУЛЕВАЯ ожидаема (новые трейсы суть СЦЕНАРИИ,
число тест-функций не меняется).

## Срез 145 (INTEGRATION-172): ZenUIMigration.sys.mjs,
семья (common/sys) — СЛАЙС 1 — ДЕСЯТЬ pub free-function портов
(_migrationVersion Q0916 getter + Q0917 setter / clearVariables
Q0919 / _migrateV2 Q0922 / _migrateV3 Q0923 / _migrateV4 Q0924 /
_migrateV5 Q0925 / _migrateV7 Q0927 / _migrateV8 Q0928 /
_migrateV9 Q0929; ядра — src/zen/common/ui_migration.rs
:26/:55/:76/:104/:135/:161/:183/:221/:262 + ui_migration_set.rs
:32; JS ZenUIMigration.sys.mjs — 237 строк — :37/:41/:53/:128/
:134/:144/:152/:194/:208/:220). Пары аксессоров носут ОДИН
канонический токен `migration_version` В ДВУХ модулях (B169
colliding-name прецедент — родительский уровень НЕ ре-экспортирует
ни одно направление; wire-файл достигает обоих через ПОЛНЫЕ
пути модулей); общий dotted-ключ «zen.ui.migration.version» —
ЕДИНСТВЕННЫЙ литерал (setter-модуль ИМПОРТИРУЕТ PREF_NAME из
getter-модуля — M4 pin). Семья — 15 строк очереди: 10 DONE
(слайс ЗАКРЫВАЕТ тир 10/10) + 5 NS (init Q0915 / _migrate Q0918 /
migrateLibraryButton Q0920 / _migrateV1 Q0921 / _migrateV6 Q0926
— слой 5, не тронуты). 32 ячейки трасс. Witness-контракт —
ДЕСЯТЬ port-phase бинов (они И ЕСТЬ контрактная таблица):
7+7+6+7+7+7+7+7+7+7 = 69 тестов. Генератор пинит реплику против
бинов (39 пинов); emitted-ячейки кросс-чекают (32 — результат +
порядок ног; TOTAL 71 проверок). Конвенции ног (прецедент
compact_mode pref-швов): get_int_pref:{name}:{default} /
set_int_pref:{name}:{value} (PREF_NAME VERBATIM — точки НЕ
подчёркивания); get_string_pref:{name}:{default} (EMPTY default
едет как trailing-empty payload) / set_string_pref:{name}:{value}
/ get_bool_pref:{name}:{default} (V4 — false default; V9 — true
default) / get_bool_pref:{name} (V7 — шов принимает ТОЛЬКО ключ,
default-аргумента НЕТ) / set_bool_pref:{name}:{value} /
pref_has_user_value:{name} (проба — без value-аргумента) /
clear_user_pref:{name}; clear_variables — SEAM-LESS порт
(typed i32-слот И ЕСТЬ поверхность — legs массив ПУСТ, результат
пинит записанный ceiling 9). Квирки (записаны, НЕ починены):
(1) аксессоры отвечают значение VERBATIM (no coercion, no
clamping — границы 0 / -1 / -3 / i32::MAX едут через); (2) V2 —
сравнение платформы EXACT (case-sensitive): «Linux» FIRES
запись; пустая платформа тоже; (3) V3 — startsWith это PREFIX-
тест, НЕ равенство: «systemAccent» FIRES; «xsystem» / «System» /
«SYSTEM» молчат; MISSING-ключ читает "" -> молчит; записанное
ЗНАЧЕНИЕ port-owned (read-значение НЕ течёт в запись); (4) V4 —
read-ключ несёт ОРИГИНАЛЬНУЮ опечатку «sysyem» (y ПЕРЕД e —
записано, НЕ починено); запись UNCONDITIONAL (MISSING read —
false default — всё равно WRITES false); read ПЕРВЫЙ, write
ВТОРОЙ (порядок аргументов JS — пинит порядок ног); (5) V5 —
порт FULLY CLOSED (data-параметра НЕТ — пустой call пинит
отсутствие поверхности); (6) V7 — сравнение платформы EXACT
(«Macosx» молчит) + && -цепочка SHORT-CIRCUIT (has-miss НЕ
читает; get-true отвечает SILENT после двух reads); (7) V8 — ДВЕ
очистки ИДУТ ПОРЯДОК (base ПЕРВЫЙ, «.failureid» companion
ВТОРЫЙ) + restart-флаг НИКОГДА не флипается в false (pre-set
true выживает в обе стороны); (8) V9 — enabled-false гейт
ПЕРЕЗАПИСЫВАЕТ «alt» seed на ТОМ ЖЕ ключе («alt» затем «none»;
last wins) + обе очистки UNCONDITIONAL и ORDERED (glance.enabled
ПЕРВЫЙ, little-window.enabled ВТОРОЙ). Метрики: трассы
4049 -> 4081 (+32); cp 124.71% -> 125.08% (rust 3311 -> 3321,
+10 уникальных wire-имён — дедупликации НЕТ, все десять
уникальны); occ 3944 -> 3954 (+10); mine 3422 -> 3432 (+10);
реестр 1127 -> 1137 named-арм (+10); run_spec 1480 -> 1490 строк
(+10); очередь md5 2113712b -> 7bd08c5b (audit-регенерация —
tool-managed, x2 стабилен; Inventory-числа 3944->3954 /
3422->3432 / Rust=3311->3321 + сдвиги нумерации; DONE/NS-метки
не тронуты); DONE 1469 / NS 1364 инвариантны; остаток 1217
инвариантен. Wire — НОВЫЙ семейный файл wirings/ui_migration.rs
(+10 wire-функций; импорты crate::zen::common::{clear_variables,
ui_migration, ui_migration_set} — оба направления пары
аксессоров через ПОЛНЫЕ пути модулей (B169 прецедент —
родительский уровень НЕ ре-экспортирует ни одно направление));
register: wirings/mod.rs (mod + ре-экспорт 10 имён) +
equivalence/mod.rs (use-имена алфавитно + 10 dispatch-арм после
«downloads_is_action_shown»). Все 10 wire-имён + 10
dispatch-ключей свободны (проверено по реестру: коллизий НЕТ —
существующие migration_utils_* ключи НЕ пересекаются).
Инциденты: (1) cargo fmt НЕ принимает --offline (help-error —
выполнен plain cargo fmt; fmt МЕНЯЕТ строки use-блока — числа в
доках замерены ПОСЛЕ fmt); (2) правка use-блока mod.rs — первая
попытка не сматчила перенос строк (точный текст — повторная
правка). Quick-гейты чисты: check 120 = baseline, clippy 192 =
baseline (192 warnings emitted — футер авторитетен), eq_op 2 —
варнинг-бейслайны НЕ дрейфуют; харнес 2/2 (4081/4081) — С
ПЕРВОГО прогона все 32 сценария MATCH (bare-швов НЕТ — замыкания
ног пушат лег-токены); witness-бины 69/69 (10 бинов — имена
сверены с ls tests/ ДО прогона — урок ложного PASS b171); dup —
вызов ОТДЕЛЬНЫЙ, после доковых правок (дисциплина гейтов);
полный сьёт — дельта к b171 НУЛЕВАЯ ожидаема (32 новых
трейса суть СЦЕНАРИИ — тест-функции не прибавляются).

## Срез 146 (INTEGRATION-173): ZenCommonUtils.mjs,
семья (common/modules) — СЛАЙС 1 — СЕМЬ pub-портов
(currentOperatingSystem Q0727 / browsers Q0728 / currentBrowser
Q0729 / isActiveWindow Q0730 / windowIsActive Q0731 /
foreachWindowAsActive Q0732 / forEachWindowSync Q0734; ядра —
src/zen/common/multi_window.rs :230/:107/:130/:29/:34/:39/:184
(246 строк); JS ZenCommonUtils.mjs — 229 строк — :12/:31/:35/
:39/:43/:47/:67). Семья — 16 строк очереди: 7 DONE (слайс
ЗАКРЫВАЕТ тир 7/7) + 9 NS (forEachWindow Q0733 / getCurrentURLs
Q0735 / titleOf Q0736 / exposableURIOf Q0737 / uriOf Q0738 /
copyCurrentURLToClipboard Q0739 /
copyCurrentURLAsMarkdownToClipboard Q0740 / throttle Q0741 /
shouldCloseTabOnBack Q0742 — слой 5, не тронуты). ЧЕТЫРЕ seam-
порта + ТРИ scaffold struct-метода. Scaffold-трио
(Q0730/Q0731/Q0732 — :29/:34/:39) несёт queue-evidence
«canonical-name-match; equivalence unverified» — прецедент Q0997
_onOutsideMouseTrackerExit (compact_mode.rs — DONE +
equivalence-unverified + WIRED, mock-делегирование RECORDED):
scaffold-методы И ЕСТЬ цели атрибуции очереди; фикстуры пинят
их ДЕТЕРМИНИРОВАННОЕ mock-поведение (квирки записаны, НЕ
починены).

ДВА window-manager геттера (Q0728/Q0729) ДЕЛЯТ ОДИН aURL-
литерал «navigator:browser» (B4 shared-literal pin —
colon-scheme aURL едет VERBATIM внутри ноги). NULLABILITY-
дифференциал: Q0728 отвечает u64 (enumerator-хендл ВСЕГДА
присутствует) vs Q0729 отвечает Option<u64> (окно МОЖЕТ быть
null — порт НИКОГДА не фабрикует; Some(0) — ПРИСУТСТВУЮЩИЙ).
Каноническое имя Q0729 Коллидирует с current_browser модуля
glance (ДРУГАЯ юнита — B170: НЕ ре-экспортируется на уровне
common — ПОЛНЫЙ путь модуля, как у тест-бинов и audit-
атрибуции).

Witness-контракт — ЧЕТЫРЕ port-phase бина (они И ЕСТЬ
контрактная таблица): current_operating_system 8 / browsers 8 /
current_browser 8 / for_each_window_sync 12 — TOTAL 36 тестов;
scaffold-трио НЕ имеет отдельного бина (queue-evidence
«canonical-name-match» — прецедент Q0997). Генератор пинит
реплику против бинов (33 пина — все ok); emitted-ячейки
кросс-чекают (35 — результат + порядок ног; TOTAL 68 проверок).
Конвенции ног: get_enumerator:{aurl} / get_most_recent_
window:{aurl} (aURL VERBATIM — внутренний colon едет); OS-карта
+ scaffold-пары сравнений SEAM-LESS (ноги ПУСТЫЕ — typed
результат И ЕСТЬ поверхность); итерация едет callback:
{invocation-index} + console_error:{value} (invocation-индекс
считает ВЫЗОВЫ callback — closed-окно до callback не доходит,
индексы континуальны по OPEN-носителям). Q0732 — ASYNC: wire
едет на свежем tokio-runtime (прецедент sync_applier — ПЕРВЫЙ
async-wiring харнеса; это ВТОРОЙ). Квирки (записаны, НЕ
починены): (1) OS-lookup CASE-SENSITIVE (exact object-key
match) + guard порта OWN-KEYS (JS-prototype-chain lookup —
дивергенция O7 RECORDED); (2) OS-ответы IDENTITY (no
transform); (3) enumerator-ответ НИКОГДА не null (u64 NOT
Option); (4) window-ответ МОЖЕТ null (Some(0) — ПРИСУТСТВУЮЩИЙ,
never confused with None); (5) scaffold-сравнение STRICT (JS
=== — case-sensitive); (6) scaffold currentBrowser — ФИКСИРОВАН-
ный mock «browser_1» (JS читает ЖИВОЙ static getter — host
state); (7) гейт Q0732 — ТАВТОЛОГИЯ в порту (is_active_window
ОДНОГО И ТОГО ЖЕ фикс-строки — всегда true) + mock-список
ФИКСИРОВАН («closed» skip НИКОГДА не fires) + тело
делегировит forEachWindow scaffold (Q0733 — NS-строка, НЕ
тронута); (8) Q0734 try — PER-ITERATION (throw ловится,
console.error логирует VERBATIM, цикл CONTINUES); (9) closed-
чтение ДО callback (throwing callback UNREACHABLE для closed-
окна); (10) return-value callback ИГНОРИРУЕТСЯ (наблюдается
только throw); console.error НИКОГДА не fires на нормальных
итерациях. Метрики: трассы 4081 -> 4116 (+35); cp 125.08% ->
125.35% (rust 3321 -> 3328, +7 уникальных wire-имён —
дедупликации НЕТ); occ 3954 -> 3961 (+7); mine 3432 -> 3439
(+7); реестр 1137 -> 1144 named-арм (+7); run_spec 1490 -> 1497
строк (+7); очередь md5 7bd08c5b -> 2e463f5a (audit-
регенерация — tool-managed, x2 стабилен; Inventory-числа
3954->3961 / 3432->3439 / Rust=3321->3328 + сдвиги нумерации;
DONE/NS-метки не тронуты); DONE 1469 / NS 1364 инвариантны;
остаток 1217 инвариантен. Wire — НОВЫЙ семейный файл
wirings/common_utils.rs (+7 wire-функций; импорт
crate::zen::common::multi_window::{...} — ПОЛНЫЙ путь модуля
для всех семи (current_browser — B170: без re-export));
register: wirings/mod.rs (mod + ре-экспорт 7 имён) +
equivalence/mod.rs (use-имена + 7 dispatch-арм после
«ui_migration_migrate_v9»). Все 7 wire-имён + 7 dispatch-
ключей свободны (проверено по реестру: коллизий НЕТ — glance-
ключ current_browser НЕ пересекается; префикс common_utils_*
уникален). Инциденты: (1) док-комментарий ПЕРВОЙ wire-
функции — ОДИННАДЦАТЬ строк были «//!» вместо «///» (E0753 x11
— починено sed-диапазоном); (2) clippy doc_lazy_continuation
x3 — строка 25 module-дока начиналась с «+» (CommonMark-
буллет — строки продолжения стали lazy); ПЕРЕФОРМУЛИРОВАНО
(структурный фикс — БЕЗ #[allow]; бейслайны НЕ дрейфуют);
(3) cargo fmt НЕ принимает --offline (урок b172 — выполнен
plain fmt). Quick-гейты чисты: check 120 = baseline, clippy
192 = baseline (футер «192 warnings emitted» авторитетен),
eq_op 2 — бейслайны НЕ дрейфуют; харнес 2/2 (4116/4116) — С
ПЕРВОГО прогона все 35 MATCH (bare-швов НЕТ — замыкания ног
пушат лег-токены; async Q0732 — tokio-runtime строится);
witness-бины 36/36 (4 бина — имена сверены с ls tests/ ДО
прогона); dup — вызов ОТДЕЛЬНЫЙ, после доковых правок
(дисциплина гейтов); полный сьёт — дельта к b172 НУЛЕВАЯ
ожидаема (35 новых файлов суть СЦЕНАРИИ — тест-функции не
прибавляются).

## Срез 147 (INTEGRATION-174): ZenContentHandlerChild.sys.mjs,
семья (common/actors) — СЛАЙС 1 — СЕМЬ pub-портов
(modifiersMatch Q0698 / actionForEvent Q0700 /
sendClickDataToParent Q0701 / getTargetFromEvent Q0702 /
on_mousedown Q0704 / on_keydown Q0706; ядра —
src/zen/common/content_handler.rs :100/:153/:272/:334/:358/:382
(400 строк — ОБЩИЙ core с parent-стороной); JS
ZenContentHandlerChild.sys.mjs — 198 строк — :43/:67/:76/:110/
:141/:188). Семья — 9 строк очереди: 6 DONE (слайс ЗАКРЫВАЕТ
тир 6/6) + 3 NS (handleEvent Q0699 — queue-evidence
«canonical-name-collision; body-sim=0.34» / checkSecurity Q0703
/ on_click Q0705 — слой 5, не тронуты).

ОБЩИЙ core: content_handler.rs hosting BOTH actor sides —
parent-сторона (linkData Q0708 — ZenContentHandlerParent.sys.mjs
:59; carrier ContentHandlerLink + порт link_data :26) belongs to
the PARENT family and stays OUT of this slice (unwired — the
parent-family batch). Child-слайс пинит ШЕСТЬ child-портов;
parent-порт НЕ тронут.

Witness-контракт — ПЯТЬ port-phase бинов (они И ЕСТЬ
контрактная таблица): child 17 (modifiersMatch P1-P15a +
actionForEvent P11-P15b — probe b308 45/45) / get_target 7 (T1-T7)
/ on_keydown 8 (K1-K8) / on_mousedown 8 (D1-D8) /
send_click_data 10 (C1-C10) — TOTAL 50 тестов (probe b408
семейство; имена сверены с ls tests/ ДО прогона — урок ложного
PASS b171 применён). Генератор пинит реплику против бинов (63
пина — все ok); emitted-ячейки кросс-чекают (50 — результат +
порядок ног; TOTAL 113 проверок — кросс-чек поймал ЖИВУЮ
дельту: Python int-арифметика vs Rust f64 IEEE -0.0 — пин был
прав, путь вывода починен float-приведением zoom). Конвенции
ног: get_pref:{index}:{modifiers_pref}:{default} (индекс
считает ВЫЗОВЫ seam — find SHORT-CIRCUITS; "" default
VERBATIM — нога кончается двоеточием); dispatch:{message}:
{payload-fields} (RecordLinkClickData — ЧЕТЫРЕ f64-поля в Rust
Display-форме: целое БЕЗ .0-хвоста, -0.0 печатается -0;
CloseGlance — один hasFocused bool); modifiers_match +
get_target — SEAM-LESS (ноги ПУСТЫЕ — typed результат И ЕСТЬ
поверхность); on_mousedown RESULT = ФИНАЛЬНОЕ состояние {x, y}
(state-запись UNCONDITIONAL — json_f64-нормализация: целые
float берут INTEGER lexical form — boosts_manager-прецедент).
Q0700 seam — HashMap pref-ответов едет В ТРЕЙСЕ как DATA
(дефолт "" — VERBATIM на call-site). Квирки (записаны, НЕ
починены): (1) нормализация префа — trim + lowercase PER-TOKEN
ДО accel-подстановки; (2) accel-подстановка читает HOST-параметр
(JS ACCEL — платформенное состояние macosx meta / other ctrl);
(3) wanted-set — SET (повтор члена схлопывается); (4) гейт
!wanted.size МЁРТВ (split даёт >= 1 токен — пустой преф падает
на валидации MODIFIERS); (5) равенство event-key STRICT и
BOTH-directional (event-key true ВНЕ wanted — fail; wanted-член
false в событии — fail); (6) find SHORT-CIRCUITS — seam
вызывается ровно first-match-index + 1 раз, либо 3 раза при
полном промахе; порядок ТАБЛИЦЫ решает ничьи (glance BEFORE
split BEFORE little-window); (7) falsy node ПАДАЕТ на
originalTarget, гейт применяется к EFFECTIVE node; (8)
сравнение площадей STRICT > (равные — держат node-rect); (9)
zoom масштабирует ВСЕ четыре поля — zoom 0 даёт нули
(отрицательный left — -0); (10) :87 unconditional
originalTarget-чтение при nullish target в JS THROW TypeError
(host-контракт: event.target — Element; UNREACHABLE; порт
return early — RECORDED); (11) state-запись on_mousedown
UNCONDITIONAL (следует за possibly-early-returning callee);
(12) keydown-гейт STRICT (case-sensitive: «escape»/«ESCAPE»
НЕ fire) + hasFocused едет VERBATIM (B303 identity-прецедент —
queue dom=yes флаг систематически лжёт). Метрики: трассы
4116 -> 4166 (+50); cp 125.35% -> 125.69% (rust 3328 -> 3337,
+9 — ШЕСТЬ wire-имён + ТРИ fact-reader хелпера (rect_from_value
/ click_target_from_value / event_from_value) — дедупликации
НЕТ); occ 3961 -> 3970 (+9); mine 3439 -> 3448 (+9); реестр
1144 -> 1150 named-арм (+6); run_spec строка 600 -> 603 /
размер 1497 -> 1505 (audit re-extraction — dispatch-армы +
use-имена); очередь md5 2e463f5a -> 25cee8fd (audit-регенерация
— tool-managed, x2 стабилен; Inventory-числа 3961->3970 /
3439->3448 / Rust=3328->3337 + сдвиги нумерации; DONE/NS-метки
не тронуты); счётчики DONE 1469 / NS 1364 — инвариантны;
остаток 1217 инвариантен. Wire — НОВЫЙ семейный файл wirings/
content_handler_child.rs (+6 wire-функций + 3 fact-reader
хелпера; импорт crate::zen::common::{...} — ре-экспорт
подтверждён на zen::common :35; префикс content_handler_child_*
СВОБОДЕН — child_ops_* ДРУГАЯ семья); register: wirings/mod.rs
(mod + ре-экспорт 6 имён между compact_mode/emoji_ops) +
equivalence/mod.rs (use-имена между composite/contrast + 6
dispatch-арм после «common_utils_for_each_window_sync»). Все 6
wire-имён + 6 dispatch-ключей свободны (коллизий НЕТ —
проверено по реестру). Инциденты: (1) RefCell::clone —
ГЛУБОКОЕ копирование (не sharing): ПЕРВЫЙ прогон харнеса дал
18 дивергенций (ноги ПУСТЫЕ — замыкания пушили в КЛОНе);
починено прямым захватом legs (b173 browsers-прецедент) —
второй прогон 2/2; (2) кросс-чек генератора поймал Python
int-vs-Rust f64 IEEE -0.0 дельту (zoom_zero: Python -5*0 (int)
= 0 vs Rust -5.0*0.0 = -0.0 -> нога «-0») — пин был прав,
путь вывода починен; (3) cargo fmt НЕ принимает --offline
(урок b172/b173 — выполнен plain fmt). Quick-гейты чисты:
check 120 = baseline, clippy 192 = baseline (футер «192
warnings emitted» авторитетен), eq_op 2 — бейслайны НЕ
дрейфуют; харнес 2/2 (4166/4166) — после RefCell-фикса все 50
MATCH (bare-швов НЕТ — замыкания ног пушат лег-токены;
RecordLinkClickData-ноги несут Rust Display-форму f64);
witness-бины 50/50 (5 бинов); dup — вызов ОТДЕЛЬНЫЙ, после
доковых правок (дисциплина гейтов); полный сьёт — дельта к
b173 НУЛЕВАЯ ожидаема (50 новых файлов суть СЦЕНАРИИ —
тест-функции не прибавляются; пул бинов 1432 инвариантен).

## Срез 148 (INTEGRATION-175): ZenLiveFolder.sys.mjs
(СИНГУЛЯРНАЯ семья, live-folders) — СЛАЙС 1 — СЕМЬ pub-портов
(refresh Q1827 / stop Q1829 / fetchLiveFolder Q1830 /
onActionButtonClick Q1833 / requestSave Q1834 / sniffCharset
Q1836 / normalizeAndValidateEncodingLabel Q1837; ядра —
src/zen/live_folders/live_folder.rs :95/:125/:155/:203/:49/:298/
:231 (367 строк — item-сторона базового класса провайдера);
JS ZenLiveFolder.sys.mjs — 344 строки — :29/:67/:73/:112/:121/
:266/:331). Семья — 13 строк очереди: 7 DONE (слайс ЗАКРЫВАЕТ
тир 7/7) + 6 NS (fetchItems Q1825 / getMetadata Q1826 —
абстрактные стабы / start Q1828 / options Q1831 /
onOptionTrigger Q1832 / fetch Q1835 — слой 5, не тронуты).

СЕМЕЙСТВЕННЫЙ КОНТЕКСТ: MANAGER-сторона (ZenLiveFoldersManager
— b163, ПЯТНАДЦАТЬ портов wired под zen_live_folders_* ключами);
witness-бины item-стороны Делят bin-префикс zen_live_folders_*
(бин onActionButtonClick помечен _item-суффиксом). Wire-
префикс live_folder_* СВОБОДЕН (сверено с реестром — коллизий
НЕТ). Witness-контракт — СЕМЬ port-phase бинов (они И ЕСТЬ
контрактная таблица): refresh 8 (R1-R5) / stop 7 (S1-S3) /
fetch_live_folder 9 (F1-F6) / on_action_button_click_item 7
(A1-A3) / request_save 7 / sniff_charset 16 (C1-C13) /
normalize_and_validate_encoding_label 9 (N1-N7) — TOTAL 63
тестов (probe b411). Генератор пинит реплику против бинов (76
пин-проверок, транскрибированных из 63 bin-тестов); emitted-
ячейки кросс-чекают (52 — результат + порядок ног; TOTAL 128
проверок). Конвенции ног: refresh — disarm/fetch/arm НА КАЖДЫЙ
вызов (arm срабатывает EVEN при null-результате — R3); stop —
disarm на каждый Some-тег (null-ГЕЙТ — S2); fetch — fetch-
items затем (ok) save + dispatch:{id}:{last_fetched} (dispatch-
шов ВИДИТ мутировавшее состояние) / (err) НИЧЕГО; click —
refresh на каждый EXACT-вызов; request_save — ноги ПУСТЫЕ
(mocked-callee — observable есть само завершение); sniff —
decode-head:{len} + validate:{label} на каждый normalize-
вызов; normalize — validate:{trimmed} при непустом лейбле.
Конвенции RESULT: refresh — "items"/null; stop — null; fetch —
{result, last_fetched} (state-observable); click — null;
request_save — "done"; sniff — charset-строка; normalize —
лейбл / "" / null. HOST-стенды: KNOWN-labels validate-карта
(probe-таблица utf-8/UTF-8/utf-16/iso-8859-1 + запись "weird"
-> "" пинит N7/C8 truthy-gate split); windows-1252 decode-
стенд (String::from_utf8_lossy — идентична для ASCII-пинов);
DeferredTask-хендл HOST-SIDE (disarm/arm — функциональные
швы); async-барьеры HOST-RESOLVED (B406). Квирки (записаны,
НЕ починены): (1) refresh R4 — JS throw-escape (fetch-шов
THROW -> arm ПРОПУСКАЕТСЯ) host-resolved (Rust-шов TOTAL);
R5 — #task стартует null, refresh() ДО start() THROW
TypeError (ungated dereference — host-contract violation);
(2) асимметрия stop-ГЕЙТ vs refresh UNGATED — записана, НЕ
унифицирована; (3) fetch catch{} ГЛОТАЕТ любой throw -> null
(тип ошибки НЕПРОСЛЕЖУЕМ); base-стаб ВСЕГДА Err (Q1825 — wire
вызывает НАСТОЯЩИЙ fetch_items порт для base_stub ячейки);
JS catch также оборачивает post-fetch тело (Rust-шов TOTAL —
записано); (4) click — ЕДИНСТВЕННЫЙ VERBATIM кейс
"zen-live-folder-failed-fetch", case-sensitive, БЕЗ default
(nullish/иные id проходят молча); (5) request_save —
делегация в MOCKED save_state (форма делегации И ЕСТЬ весь
контракт — территория прецедента Q0997); (6) sniff — BOM-
таблица VERBATIM (гейты длины >= 3 / >= 2; BE перед LE),
meta-скан ПЕРЕД header (эвристика некорректно-настроенных
серверов), truthy-гейты ("" FALSY — пропуск), граница 8KB
(Math.min(len, 8192)), JS catch-fall-through host-resolved;
(7) normalize — trim ПЕРЕД гейтом; результат шва едет
VERBATIM (N7 — Some("") остаётся Some(""); truthy-гейт
вызывающей стороны — ДЕЛО ЭТОЙ ноги); JS <WS> trim включает
U+200B/U+FEFF vs Rust trim исключает — только патологические
лейблы, записано. Метрики: трассы 4166 -> 4218 (+52); cp
125.69% -> 126.10% (rust 3337 -> 3348, +11 — СЕМЬ wire-имён +
ЧЕТЫРЕ fact-reader хелпера (known_charset / decode_head_lossy
/ bytes_from_hex / folder_from_facts) — дедупликации НЕТ);
occ 3970 -> 3981 (+11); mine 3448 -> 3459 (+11); реестр 1150
-> 1157 named-арм (+7); run_spec строка 603 -> 607 / размер
1505 -> 1514 (audit re-extraction — dispatch-армы + use-
имена); очередь md5 25cee8fd -> 072956ca (audit-регенерация —
tool-managed, x2 стабилен; Inventory-числа 3970->3981 /
3448->3459 / Rust=3337->3348 + сдвиги нумерации; DONE/NS-
метки не тронуты); счётчики DONE 1469 / NS 1364 — без
движений; остаток 1217 — без движений. Wire — НОВЫЙ семейный
файл wirings/live_folder.rs (+7 wire-функций + 4 хелпера;
импорт crate::zen::live_folders::{...} — flat ре-экспорт +
NON-FLAT on_action_button_click через модульный путь
zen::live_folders::live_folder — flat-имя ПРИНАДЛЕЖИТ B410
manager-side порту; префикс live_folder_* СВОБОДЕН — сверено
с реестром). Register: wirings/mod.rs (mod + ре-экспорт 7
имён между little_window/media_controller) + equivalence/mod.rs
(use-имена между little_window/luminance + 7 dispatch-арм
после zen_live_folders_adopt_synced_folder). Инциденты: (1)
move-захват в refresh-замыкании — E0505/E0382 (move переносит
legs + перенос на каждой итерации); починено снятием move
(урок b174 RefCell — прямой захват non-move замыканием); (2)
первая генерация: em-dash/«» в js_origin + layout-расхождения
add()-ячеек (10 ячеек без патча + двойные запятые) —
починено робастным regex-патчем; (3) cargo fmt НЕ принимает
--offline (урок b172/b173 — выполнен plain fmt). Quick-гейты
чисты: check 120 = baseline, clippy 192 = baseline (футер
«192 warnings emitted» авторитетен), eq_op 2 — бейслайны НЕ
дрейфуют; харнес 2/2 (4218/4218) — все 52 MATCH (bare-швов
НЕТ — замыкания ног пушат лег-токены); witness-бины 63/63 (7
бинов); dup — вызов ОТДЕЛЬНЫЙ, после доковых правок
(дисциплина гейтов); полный сьёт — дельта к b174 НУЛЕВАЯ
ожидаема (52 новых файла суть СЦЕНАРИИ — тест-функции не
прибавляются; пул бинов 1432 инвариантен).

## Срез 149 (INTEGRATION-176): RssLiveFolder.sys.mjs
(RSS-сторона, live-folders/providers) — слайс 1 — СЕМЬ pub-портов
(fetchItems Q1885 / _buildRadioOption Q1888 / _buildItemLimitOptions
Q1889 / _buildTimeRangeOptions Q1891 / options Q1893 / getMetadata
Q1894 / serialize Q1898; порты — src/zen/live_folders/rss_provider.rs
:96/:134/:173/:248/:284 (288 строк — квинтет options RSS-провайдера)
+ ДВЕ BASE-STUB позиции (src/zen/live_folders/live_folder.rs :31/:37
— queue-строки fetchItems/getMetadata атрибутятся BY NAME базовым
стабам); JS RssLiveFolder.sys.mjs — 316 строк — :29/:109/:120/:132/
:166/:186/:311). Семья — 14 строк очереди: 7 DONE (слайс ЗАКРЫВАЕТ
тир 7/7) + 7 NS (map Q1886/Q1890/Q1892 — ТРИ строки с коллизией имён
/ filter Q1887 / promptForFeedUrl Q1895 / getMetadata Q1896 —
instance-делегат / onOptionTrigger Q1897 — слой 5, не тронуты).

СЕМЕЙСТВЕННЫЙ КОНТЕКСТ: базовый класс (ZenLiveFolder — b175, СЕМЬ
портов под live_folder_* ключами) + MANAGER-сторона
(ZenLiveFoldersManager — b163, ПЯТНАДЦАТЬ портов под zen_live_
folders_* ключами); witness-бины делят bin-префикс zen_live_folders_*.
Wire-префикс rss_provider_* СВОБОДЕН (сверено с реестром — коллизий
НЕТ). Witness-контракт — СЕМЬ семейных бинов (они И ЕСТЬ контрактная
таблица): fetch_items 7 / get_metadata 7 / build_radio_option 10
(R1-R10) / build_item_limit_options 9 (L1-L9) /
build_time_range_options 13 (T1-T11 + два branch-sweep) /
rss_options 8 (O1-O8) / serialize 7 (S1-S7) — TOTAL 61 тестов (probe
b355). Генератор пинит реплику против бинов (61 пин-проверка,
транскрибированных из 61 bin-теста); emitted-ячейки кросс-чекают
(42 — observable: результат + порядок ног; ноги — ПУСТЫЕ у ВСЕХ
СЕМИ портов: pure-builders + стабы, швов нет — прецедент request_save
b175; TOTAL 103 проверки). Конвенции RESULT: fetch_items/
get_metadata — {"error": message} (Err-сторона — message едет
VERBATIM, 13 байт; Ok-сторона UNREACHABLE на stub-позициях);
build_radio_option — рекорд {type, key, value, l10n_id, l10n_args,
checked}; build_item_limit_options/build_time_range_options — массив
записей (separator-рекорд {type: "separator"}); options — 3-entry
settings-массив (feedURL-нога options: null); serialize — {"state":
N} (конверт). HOST-стенды: state-значения едут HOST-EXTRACTED
фактами (None = undefined-нога — constructor-дефолты ?? 10 / ?? 0
host-side); нога `checked` — STRICT === (state-read host-side, ===
port-side); территория DOMParser/Services.io/PlacesUtils/l10n/
Services.prompt НАСТОЯЩИХ тел провайдера (fetchItems :29-107 /
static getMetadata :186-235 / promptForFeedUrl :237-266 /
onOptionTrigger :275-309) — host-side, НЕ портирована (stub-позиции
фиксируют; bin family-pins держат имена сестёр). Квирки (записаны,
НЕ починены): (1) CANONICAL-NAME COLLISION — fetchItems Q1885 /
getMetadata Q1894 атрибутятся BY NAME BASE-STUB портам (live_folder.rs
:31/:37 — позиции Q1825/Q1826); настоящее поведение провайдера (XML-
разбор / fetch-and-meta конвейер) — host-территория, записано НЕ
фабрикуется — контракт стаба есть unconditional Err "Unimplemented"
(13 байт, zero-sized ошибка); (2) build_radio_option — нога `checked`
есть STRICT === (Some(v)==v true / None false / Some(0)==0 true —
zero-edge НЕ приводится, в отличие от falsy-проверки); type-нога
PORT-OWNED VERBATIM "radio"; (3) build_item_limit_options — entries
[5,10,25,50] PORT-OWNED VERBATIM + композиция с radio-братом IN-PORT
(B175-аффинити); (4) build_time_range_options — константы HOUR_MS/
DAY_MS VERBATIM; ALL-TIME-запись ПЕРВАЯ (value 0, БЕЗ args-ноги);
SEPARATOR на индексе 1; isDays-ветка ("days" in entry) — days-id +
{days} args vs hours-id + {hours} args; JS-множитель `1 * HOUR_MS`
no-op несётся как HOUR_MS (clippy no-effect lint — ЗНАЧЕНИЕ
идентично); entries строго возрастают (порядок списка И ЕСТЬ порядок
отображения); (5) options — NON-FLAT: flat-имя `options` ПРИНАДЛЕЖИТ
базовому стабу Q1831 + github-трио B398 Q1881 (glob-collision trio)
— доступ через rss_provider::options; feedURL-запись НИКОГДА не
несёт options-ногу (disjoint-форма); (6) serialize — flat-имя
уникально crate-wide (Github-сестра Q1884 :425 — ДРУГОЕ тело —
держит будущее flat-право; B190-гард); state едет OPAQUE host-
хендлом (identity pass-through — порт WRAPS, никогда не inspect-ит;
zero-хендл всё равно оборачивается); (7) static getMetadata (url,
window) подпись ПРИНАДЛЕЖИТ Q1894 (записано, не портировано — base
stub-позиция владеет именем); instance-делегат Q1896 — NS слой 5.
Метрики: трассы 4218 -> 4260 (+42); cp 126.10% -> 126.52% (rust
3348 -> 3359, +11 — СЕМЬ wire-имён + ЧЕТЫРЕ fact-reader хелпера
(args_to_json / radio_to_json / option_to_json / settings_to_json) —
дедупликации НЕТ); occ 3981 -> 3992 (+11); mine 3459 -> 3470 (+11);
реестр 1157 -> 1164 named-арм (+7); run_spec строка 607 -> 610 /
размер 1514 -> 1521 (audit re-extraction — dispatch-армы + use-
имена); очередь md5 072956ca -> 0dc544fa (audit-регенерация — tool-
managed, x2 стабилен; Inventory-числа 3981->3992 / 3459->3470 /
Rust=3348->3359 + сдвиги нумерации; DONE/NS-метки не тронуты);
счётчики DONE 1469 / NS 1364 — без движений; остаток 1217 — без
движений. Wire — НОВЫЙ семейный файл wirings/rss_provider.rs (+7
wire-функций + 4 хелпера; импорт crate::zen::live_folders::{шесть
flat + carriers} + NON-FLAT options через модульный путь
rss_provider::options — flat-имя ПРИНАДЛЕЖИТ базовому стабу Q1831 +
трио B398; префикс rss_provider_* СВОБОДЕН — сверено с реестром).
Register: wirings/mod.rs (mod + ре-экспорт 7 имён между routing/
search) + equivalence/mod.rs (use-имена между routing/search + 7
dispatch-арм после live_folder_normalize, перед zen_kbs). Инциденты:
(1) misread литерала реплики — time-range settings l10n_id:
truncated-чтение rss_provider.rs :264 показало "zen-live-folder-time-
range", а фактический литерал порта "zen-live-folder-rss-option-time-
range" (сверено: ПОРТ + бин O5 + JS :178 — тройное согласие);
реплика была неверна — 7 options-ячеек diverged на первом харнес-прогоне;
починено реплика + пин o-5, трейсы перегенерированы, харнес 2/2
(урок: литералы реплик сверяются ПОРТ+BIN+JS тройным согласием,
truncated-чтения НЕ авторитет); (2) clippy single_match x2 (stub-
wire match с пустой Ok-ветвью) — 194 != 192; починено структурно
if-let (бейслайн 192 НЕ изменён, #[allow] НЕТ); (3) генератор
прошёл с первого раза (61 пин + 42 ячейки = 103 проверки — уроки
b175 применены: add()-сигнатура с rs_file-параметром, ASCII desc).
Quick-гейты чисты: check 120 = baseline, clippy 192 = baseline
(футер «192 warnings emitted» авторитетен), eq_op 2 — варнинг-
бейслайны НЕ дрейфуют; харнес 2/2 (4260/4260) — все 42 MATCH;
witness-бины 61/61 (7 бинов); dup — вызов ОТДЕЛЬНЫЙ, после доковых
правок (дисциплина гейтов); полный сьёт — дельта к b175 ОЖИДАЕТСЯ
НУЛЕВАЯ (42 новых файла суть СЦЕНАРИИ — тест-функции не прибавляются;
пул бинов 1432 инвариантен).

## Срез 150 (INTEGRATION-177): GithubLiveFolder.sys.mjs
(GitHub-сторона, live-folders/providers) — слайс 1 — ТРИ pub-порта
(fetchItems Q1876 / buildSearchOptions Q1880 / options Q1881;
порты — src/zen/live_folders/github_provider.rs :65/:231 (381
строка — квинтет B394+B398) + ОДНА BASE-STUB позиция
(src/zen/live_folders/live_folder.rs :31 — queue-строка fetchItems
атрибутится BY NAME базовому стабу); JS GithubLiveFolder.sys.mjs —
437 строк — :33/:261/:318). Семья — 9 строк очереди: 3 DONE
(слайс ЗАКРЫВАЕТ тир 3/3) + 6 NS (map Q1877 — инлайн-стрелка
внутри fetchItems / parsePullRequests Q1878 / parseIssues Q1879 /
onOptionTrigger Q1882 / onActionButtonClick Q1883 / serialize Q1884
— слой 5, не тронуты).

СЕМЕЙСТВЕННЫЙ КОНТЕКСТ: базовый класс — ZenLiveFolder (b175, СЕМЬ
портов под live_folder_* ключами) и MANAGER-сторона
(ZenLiveFoldersManager — b163, ПЯТНАДЦАТЬ портов под
zen_live_folders_* ключами) + RSS-сестра (RssLiveFolder — b176,
СЕМЬ портов под rss_provider_* ключами); witness-бины делят
bin-префикс zen_live_folders_*. Wire-префикс github_provider_*
СВОБОДЕН (сверено с реестром — коллизий НЕТ). Witness-контракт —
ДВА семейных бина (они И ЕСТЬ контрактная таблица):
build_search_options 9 (P1-P13 пины) + github_options 10 (OP1-OP14
пины) — 19 тестов; fetchItems stub-позиция ДЕЛИТ семейный
fetch_items-бин (canonical-name collision — общий бин пинит
контракт стаба). Генератор пинит реплику против бинов (82
пин-проверки, транскрибированных из bin-тестов); emitted-ячейки
кросс-чекают (23 — observable: результат + порядок ног; нога
options фиксирует ШОВ-юнион «sort_input:<юнион>» — Set-union
INSERTION-порядок (receiver-first + contains-dedup — probe OP1;
шов РОВНО ОДИН раз — порт НИКОГДА не сортирует сам); ноги
fetch_items/build_search_options ПУСТЫЕ — стаб + pure-builder;
TOTAL 105 проверок). Конвенции RESULT: fetch_items — {"error":
message} (Err-сторона — message едет VERBATIM, 13 байт; Ok-сторона
UNREACHABLE); build_search_options — массив query-строк (PR+
!isJsonApi нога: ОДИН параметр на query; issues/json-api нога:
ОДИНОЧНАЯ строка с OR-join); options — 6-entry settings-меню (4
checkbox-записи + top-level separator + repo-filter запись; filter
options = checkbox-записи + LENGTH-GUARD separator + note; порог
< 4). HOST-стенды: state-значения едут HOST-EXTRACTED фактами
(None = undefined-нога — ?? дефолты false/TRUE/false/TRUE
PORT-side); localeCompare — host-side (шов-стенд = детерминированный
codepoint sort — ASCII-репо: code-unit order = codepoint order);
территория GitHub API (fetchItems :33-122 / parsePullRequests
:124 / parseIssues :213 / onOptionTrigger :376 /
onActionButtonClick :407 / serialize :425) — host-side, НЕ
портирована (NS-строки). Квирки (записаны, НЕ починены): (1)
CANONICAL-NAME COLLISION — fetchItems Q1876 атрибутируется BY NAME
BASE-STUB порту (live_folder.rs :31 — позиция Q1825); настоящее
поведение провайдера (GitHub API fetch + parse-конвейер) —
host-территория, записано НЕ фабрикуется — контракт стаба есть
unconditional Err «Unimplemented» (13 байт, zero-sized ошибка);
map-строка Q1877 (JS :75) — инлайн-стрелка внутри fetchItems
( name-collision семья); (2) ARGUMENT-ORDER differential —
build_search_options принимает include_drafts ДО
author/assigned/review ног; options — ПОСЛЕ (сигнатуры портов —
trace call-объекты зеркалят каждую сигнатуру); (3)
build_search_options — EMPTY-OR-JOIN quirk (non-PR нога с нулём
enabled queries — одиночная строка с пустыми скобками; PR+
!isJsonApi нога — ПУСТОЙ массив); draft:false-нога пушется ПОСЛЕ
sort:updated-desc но ДО -repo: токенов; repo-excludes truthiness
нога (repo && repo.trim(): empty/whitespace-only skip; TRIM
внутри токена); type TERNARY (всё кроме «pull-requests» ->
is:issue); (4) options — NON-FLAT (github_provider::options —
glob-collision trio: base Q1831 стаб + rss_provider Q1893 +
github Q1881); Set-union INSERTION-порядок (receiver-first +
contains-dedup — probe OP1); checked-нога читает ОРИГИНАЛЬНЫЙ
excluded slice (НЕ юнион — probe OP2/OP11); LENGTH-GUARD
separator (пустой юнион — БЕЗ separator — probe OP4); VERBATIM
порог < 4 (probe OP5 — JS-комментарий :370: 1 repo + separator +
note = 3 < 4); key-presence differential (author/assigned НЕ
несут hidden key — probe OP7); hidden-ноги TERNARY-направления
РАЗНЫЕ (review === «issues»; drafts !== «pull-requests»); Map
key order — ALPHABETIC (BTreeMap — без preserve_order; JS
construction order НЕ observable через Value carrier —
записано). Метрики: трассы 4260 -> 4283 (+23); cp 126.52% ->
126.63% (rust 3359 -> 3362, +3 — ТРИ wire-имени, хелперов НЕТ —
дедупликация не потребовалась); occ 3992 -> 3995 (+3); mine
3470 -> 3473 (+3); реестр 1164 -> 1167 named-арм (+3); run_spec
строка 610 -> 611 / размер 1521 -> 1524 (audit re-extraction —
dispatch-армы + use-имена); очередь md5 0dc544fa -> 616feb54
(audit-регенерация — tool-managed, x2 стабилен; Inventory-числа
3992->3995 / 3470->3473 / Rust=3359->3362 + сдвиги нумерации;
DONE/NS-метки не тронуты); счётчики DONE 1469 / NS 1364 — без
движений; остаток 1217 — без движений; Wire — НОВЫЙ семейный
файл wirings/github_provider.rs (+3 wire-функции, хелперов НЕТ —
дедупликация не потребовалась; импорт
crate::zen::live_folders::{build_search_options, fetch_items}
flat + NON-FLAT options через модульный путь github_provider::
options — flat-имя ПРИНАДЛЕЖИТ базовому стабу Q1831 + RSS-сестре
Q1893; префикс github_provider_* СВОБОДЕН — сверено с реестром).
Register: wirings/mod.rs (mod + ре-экспорт 3 имён между folders/
glance) + equivalence/mod.rs (use-имена между wire_get_svgurl /
wire_gradient_signature + 3 dispatch-армы после
rss_provider_serialize, перед zen_kbs). Инциденты: НЕТ —
генератор прошёл с первого раза (82 пина + 23 ячейки = 105
проверок — уроки b175/b176 применены: if-let в stub-wire (a
priori без clippy single_match), ASCII desc); quick-гейты чисты:
check 120 = baseline, clippy 192 = baseline (футер «192 warnings
emitted» авторитетен), eq_op 2 — варнинг-бейслайны НЕ дрейфуют;
харнес 2/2 (4283/4283) — все 23 MATCH с первого прогона;
witness-бины 19/19 (2 бина) + общий fetch_items-бин; dup —
вызов — ОТДЕЛЬНЫЙ, после доковых правок (дисциплина гейтов);
полный сьёт — дельта к b176 ОЖИДАЕТСЯ НУЛЕВАЯ (23 новых файла
суть СЦЕНАРИИ — тест-функции не прибавляются; пул бинов 1432
инвариантен).

## Срез 151 (INTEGRATION-178): ZenUIComponent.sys.mjs
(common/sys/ui — дом регистрации листенеров) — слайс 1 — ДВА
pub-порта (listenBrowserTabsProgress Q943 / listenBrowserProgress
Q944 — single-seam пара, size 3 каждый; порты —
src/toolkit/components/ui_component.rs :46/:67 (74 строки —
scaffolding-trait KEPT UNTOUCHED — chrome.rs B178 прецедент); JS —
85 строк — :71-73/:75-77). Q0939 create — ЗАПИСАННАЯ
name-collision misattribution: очередь-строка ведёт на
sync/model.rs:117 (ContextualIdentityService домен — территория
sync-семьи; срез НЕ трогает). Семья — 7 строк очереди: 3 DONE +
4 NS (window Q0940 / document Q0941 / addEventListener Q0942 /
handleEvent Q945 — не тронуты, отдельная цель).

Witness-контракт — ДВА бина (они И ЕСТЬ контрактная таблица):
tabs 7 + progress 8 = 15 тестов (b187 probe-семья L1-L6/P-L/
P-T2; УТОЧНЕНИЕ ЧИСЕЛ: в анонсе b177 числа tabs/progress были
перепутаны (8+7) — фактически tabs=7 / progress=8 — сумма 15 не
меняется). Генератор: 21 пин из bin-тестов + 12 emitted-ячеек =
33 проверки; отработал с первого раза. Конвенция ног: ОБА порта
VOID (JS отвечает undefined) — результат сверяется с
Value::Null; observable = seam-ноги «seam:<window>|<component>» —
ОДНА на invocation; шов РОВНО ОДИН раз на порт-вызов (L1/L5);
invocations-счётчик (purity-нога); window+component форвардятся
VERBATIM (W/C ?Sized — урок B182 E0277 — fat references; порт их
НЕ инспектирует — no member surface — L4); pair homogeneity (L6 —
имя registration-метода ЕДИНСТВЕННОЕ отличие — host-side в выборе
шва; legs tabs/progress идентичны). Single-seam моделирование:
цепь this.#window.gBrowser.addXListener(this) — host plumbing без
observable-данных — смоделирована ОДНИМ шов-вызовом (startup.rs
:205 XPCOM-chain / base_window B185 прецедент — записано, НЕ
моделируется). Внешние call-сайты (ZenSpaceRoutingNavigation /
ZenProgressBar) — method dispatch, multiplicity 1 (B185
конвенция). Wire — НОВЫЙ семейный файл wirings/ui_component.rs
(136 строк; +2 wire-функции, хелперов НЕТ — дедупликация не
потребовалась); импорт
crate::toolkit::components::ui_component::{listen_browser_progress,
listen_browser_tabs_progress} — flat; префикс ui_component_*
СВОБОДЕН (сверено с реестром — коллизий НЕТ). Register:
wirings/mod.rs (mod + ре-экспорт между sync_ops/ui_manager) +
equivalence/mod.rs (use-имена между wire_toolbar_modified_base_raw
/ wire_ui_manager_add_popup_tracking_attribute + 2 dispatch-армы
после pgo_training_clear_boost, перед little_window_window_size —
соседство с common/sys-семьёй pgo_training (ZenPGOTraining.
sys.mjs) — b177 sibling-adjacency прецедент). Метрики: трассы
4283 -> 4295 (+12); cp 126.63% -> 126.70% (rust 3362 -> 3364, +2
— два wire-имени, хелперов НЕТ); occ 3995 -> 3997 (+2); mine
3473 -> 3475 (+2); реестр 1167 -> 1169 named-арм (+2); run_spec
строка 611 -> 612 / размер 1524 -> 1528 (+1 use-строка перед
функцией; +4 dispatch-arm-строки); очередь md5 616feb54 ->
06a0df43 (audit-регенерация — tool-managed, x2 стабилен;
Inventory-числа 3995->3997 / 3473->3475 / Rust=3362->3364 +
сдвиги нумерации; DONE/NS-метки не тронуты); счётчики DONE 1469 /
NS 1364 — без движений; остаток 1217 — без движений.
Происшествий нет — quick-гейты чисты: check 120 = baseline,
clippy 192 = baseline (футер «192 warnings emitted» авторитетен),
eq_op 2 — варнинг-бейслайны НЕ дрейфуют; харнес 2/2 (4295/
4295) — все 12 MATCH с первого прогона; witness-бины 15/15 (2
бина); dup-гейт — отдельным вызовом ПОСЛЕ доковых правок
(дисциплина гейтов); полный сьёт — ожидаемая дельта к b177
НУЛЕВАЯ: 12 новых файлов суть СЦЕНАРИИ (тест-функции не
растут; пул из 1432 бинов инвариантен).

## Срез 152 (INTEGRATION-179): ZenSpaceCreation.mjs (spaces —
nsZenWorkspaceCreation, custom element zen-workspace-creation) —
слайс 1 — ВОСЕМЬ pub-порта (elementsToDisable Q2593 /
workspaceId Q2595 / previousWorkspaceId Q2596 /
connectedMoveCallback Q2601 / currentProfile setter Q2609 +
getter Q2610 / onProfileCommand Q2611 / onProfilePopupCommand
Q2613; порты — src/zen/spaces/space_creation.rs
:26/:62/:75/:99/:127/:144/:171 (196 строк — B362 + B373) +
src/zen/spaces/workspace_creation.rs :17 (19 строк —
ElementMoveDisposition пустой контракт); JS — 470 строк —
:27/:79/:83/:154/:329/:334/:338/:358). Семья — 24 строки
очереди: 8 DONE (слайс wired 8/8) + 16 NS (markup Q2594 /
elementsToAnimate Q2597 / spaceSwitchDuration Q2598 /
dimUrlbar Q2599 / restoreUrlbar Q2600 / connectedCallback
Q2602 / addEventListener Q2603 + Q2604 / disconnectedCallback
Q2605 / onCreateButtonCommand Q2606 / onCancelButtonCommand
Q2607 / onIconCommand Q2608 / onProfilePopupShowing Q2612 /
finishSetup Q2614 / handleZenWorkspacesChange Q2615 / cleanup
Q2616 — не тронуты, отдельная цель).

Witness-контракт — ПЯТЬ бинов (они И ЕСТЬ контрактная
таблица): accessors 14 + profile 15 + popup 16 +
elements_to_disable 9 + connected_move_callback 4 = 58 тестов
(бины делят zen_spaces_* префикс с spaces-семьёй — b177
прецедент; probe-семьи b362 + b373). Генератор: 58 пинов из
bin-тестов + 32 emitted-ячейки = 90 проверок. Конвенции ног:
«get:<name>» — аксессоры workspaceId / previousWorkspaceId
(имя шва отдаёт ПОРТ — VERBATIM-капча: чужое имя ПРОМАХИВАЕТ;
шов fire-ится РОВНО ОДИН раз — A5-shape); «label:<name>» —
сеттер currentProfile; «open-popup:<anchor>|after_start» —
onProfileCommand (якоря 42 / 0 / u64::MAX); цепочка
«get:data-usercontextid» -> «parse:<raw>» -> «label:<item>» —
popup-flow onProfilePopupCommand (порядок C11; absent -> parse
НЕ fire-ится; empty или не-число -> parse fire-ится, label НЕ
fire-ится — NaN-guard); «disposition:no-base-behavior» —
connectedMoveCallback; legs ПУСТЫ у elements_to_disable +
current_profile (результат сам есть observable). RESULT:
value-порты отвечают Rust-возвратом; VOID-порты
(onProfileCommand / connectedMoveCallback — JS undefined) ->
Value::Null.

Особенности (записаны, НЕ починены): (1) шесть VERBATIM
command ID в elements_to_disable — оригинальный порядок +
fresh Vec per call (pure builder, side-effect-free); (2)
знаковые границы швов РАЗНЫЕ: id_large = i64::MAX,
anchor_large = u64::MAX; (3) ElementMoveDisposition::
NoBaseBehavior — пустой enum-контракт (ветвления НЕТ —
контракт записан); (4) workspaceId и previousWorkspaceId
НЕЗАВИСИМЫ (independence-ячейка — аксессоры не пересекаются);
(5) хелпер js_parse_int_seam — имя УНИКАЛЬНО (js_parse_int
уже занят в tab_switch.rs:240 — dup-гейт per-file, коллизий
НЕТ); (6) 16 NS-строк семьи — слой 5.

Wire — НОВЫЙ семейный файл wirings/space_creation.rs (восемь
wire-функций + хелпер js_parse_int_seam; doc-комментарий несёт
leg-конвенции попорта; префикс space_creation_* СВОБОДЕН —
сверено ДВАЖДЫ: реестр + dispatch-таблица, 0 ключей).
Register: wirings/mod.rs (mod + ре-экспорт между
share_manager / space_element) + equivalence/mod.rs
(use-имена между wire_should_be_dark_mode и
wire_space_element_active + 8 dispatch-арм после
window_sync_with_tab_swap_in_flight, перед
space_element_active — соседство spaces-домена). Метрики:
трассы 4295 -> 4327 (+32); cp 126.70% -> 127.04% (rust
3364 -> 3373, +9 — восемь wire-имён плюс хелпер; пул 2655
инвариантен — он описывает оригинальную сторону); occ
3997 -> 4006 (+9); mine 3475 -> 3484 (+9); реестр 1169 ->
1177 named-арм (+8); run_spec строка 612 -> 617 / размер
1528 -> 1540 (audit re-extraction); очередь md5 06a0df43 ->
1778ca4a (audit-регенерация — tool-managed, x2 стабилен;
DONE / NS-метки не тронуты); счётчики DONE 1469 / NS 1364 —
без движений; остаток 1217 — без движений.
Происшествия: компиляция — E0631 / E0599 (Value::String от
&str-итератора -> map с to_string()) + E0597 (инлайн
legs.borrow().clone() -> биндинг observed_legs заранее — b178
прецедент); генератор — одна правка elements-ячейки (реплика
возвращала список вместо кортежа), после чего 58 / 58 пинов и
32 / 32 ячейки. Quick-гейты чисты: check 120 = baseline,
clippy 192 = baseline (футер «192 warnings emitted»
авторитетен), eq_op 2 — варнинг-бейслайны НЕ дрейфуют;
харнес 2 / 2 (4327 / 4327) — все 32 MATCH с первого прогона;
witness-бины 58 / 58 (5 бинов); dup-гейт — отдельным вызовом
ПОСЛЕ доковых правок (дисциплина гейтов); полный сьёт —
дельта к b178 ОЖИДАЕТСЯ НУЛЕВАЯ: 11970 / 0 @ 1432 (32 новых
файла суть СЦЕНАРИИ — тест-функции не прибавляются; witness-
58 тестов уже жили в существующих бинах).

## Срез 153 (INTEGRATION-180): ZenSettingsShortcuts.mjs (settings/sections —
панель шорткатов настроек) — слайс 1 — ШЕСТЬ pub-порта
(shortcutsWindow Q2264 / refreshShortcutRow Q2273 / shortcutKeys
Q2276 / removeShortcut Q2285 / resetShortcut Q2286 /
openExtensionShortcuts Q2288; порты — src/zen/settings/
shortcuts_ops.rs :35/:64/:87/:129/:185 (221 строка — B375 +
B381) + src/zen/settings/lib.rs :161 (shortcuts_window —
window-tracker getter; файл 202 строки); JS — 655 строк —
:179/:354/:410/:611/:618/:648; таблица kModifierSymbols :24 —
VERBATIM (четыре глифа U+2303 U+2325 U+21E7 U+2318 — в
исходнике \u-эскейпы, ASCII-байты). Семья — 33 строки
очереди: 6 DONE (слайс wired 6/6) + 27 NS (initLittleWindow
Q2256 / updateLittleWindow Q2257 / initConflicts Q2258 /
updateConflict Q2259 / onPaneShown Q2260 / shortcutsList
Q2261 / shortcutRows Q2262 / selectedShortcutRow Q2263 /
initShortcuts Q2265 / addEventListener Q2266 + Q2267 /
setShortcutsMessage Q2268 / buildShortcuts Q2269 /
isShortcutInView Q2270 / createShortcutRow Q2271 /
updateShortcutRow Q2272 / filterShortcuts Q2274 /
selectShortcut Q2275 / followPointer Q2277 / snap Q2278 /
updateShortcutDetails Q2279 / startRecording Q2280 /
stopRecording Q2281 / showRecordedText Q2282 / onRecordedKey
Q2283 / resolveShortcutConflict Q2284 / resetAllShortcuts
Q2287 — не тронуты, отдельная цель).

Witness-контракт — ТРИ бина (они И ЕСТЬ контрактная таблица):
zen_settings_shortcuts_ops 29 + zen_settings_shortcuts_
shortcut_keys 15 + zen_settings_shortcuts_window 7 = 51
тестов (бины делят zen_settings_shortcuts_* префикс; ground
truth: probe b375_probe.js 23/23 — пины R1-R5 / M1-M5 / X1-X7
/ O1-O5 + probe b381_probe.js 14/14 — пины P1-P14 +
константа C1). Генератор: 51 пинов из bin-тестов + 32
emitted-ячейки = 83 проверки. Конвенции ног: «get-top-window»
— window-getter (РОВНО ОДИН шов на вызов — no-state pin);
«get-shortcut:<win>|<row>» -> «update-shortcut-row:<row>|<sc>»
— refresh-цепь (порядок C11; null window ПРОПУСКАЕТ обе ноги —
R1; update fire-ится БЕЗУСЛОВНО внутри гарда даже при None-
ответе — None едет как «none» — about.rs none-leg прецедент —
R3 faithfulness; row_id и win токен rides byte-identical —
R4/R5); «clear-key:<id>» -> «build-shortcuts» — remove
(порядок statement-ов M4; await едет на шве — B366/B369
прецедент; пустой id ПРОПУСКАЕТ обе ноги — M2);
«get-default-shortcut:<win>|<id>» -> «resolve-shortcut-conflict:
<id>|<sc>» -> «reset-key:<id>» -> «build-shortcuts» — reset
(win-guard EARLY-return БЕЗ ног — X1; resolve fire-ится ТОЛЬКО
на Some-ветке — || short-circuit X2; build БЕЗУСЛОВНО после
win-guard, ВНЕ if — X5; полный порядок get -> resolve ->
reset -> build — X7); «focus:<win>» -> «open-addons-mgr:<win>|
addons://shortcuts/shortcuts» — open (focus ПЕРЕД
openAddonsMgr — O2; литерал VERBATIM живёт В ПОРТУ — O3
capture; ОБЕ ноги получают ОДИН И ТОТ ЖЕ win — O7); legs ПУСТЫ
у shortcut_keys (PURE splitter — результат сам есть
observable). RESULT: value-порты отвечают Rust-возвратом
(window Option<String> / keys массив); VOID-порты (refresh /
remove / reset / open — JS undefined) -> Value::Null.

Особенности (записаны, НЕ починены): (1) shortcut_keys
TRAILING-PLUS LOSS — часть ПЕРЕД хвостовым "+" ВСЕГДА
теряется ("a+" -> ["+"], "ctrl+delete+" -> ["ctrl","+"];
splice двухэлементного массива стартует с 0 и съедает ОБА —
пины P5/P11/P12); (2) "+" ОДИНОЧНЫЙ берёт no-plus путь
(длина 1 не проходит гейт) -> ["+"] (P3); (3) length-гейты:
JS считает UTF-16 юниты, Rust — chars — ЭКВИВАЛЕНТНЫ на
данном домене (astral-первый символ никогда не матчит BMP-
глиф-набор — P10/P11); (4) refresh: update-шов fire-ится
БЕЗУСЛОВНО внутри гарда даже при None (R3 — direct arg-pass
faithfulness); (5) reset: build вне if — fire-ится в ОБЕИХ
ветках resolve (X5); (6) K_MODIFIER_SYMBOLS — VERBATIM
кодпоинты (U+2303 U+2325 U+21E7 U+2318 — BMP; JS UTF-16
индексация и Rust char-индексация совпадают на этом наборе);
(7) 27 NS-строк семьи — слой 5.

Wire — НОВЫЙ семейный файл wirings/settings_shortcuts.rs
(шесть wire-функций; doc-комментарий несёт leg-конвенции
попорта; префикс settings_shortcuts_* СВОБОДЕН — сверено
ДВАЖДЫ: реестр + dispatch-таблица, 0 ключей; Zen-removal
нейминг — ZenUIComponent -> ui_component, ZenSpaceCreation ->
space_creation). Register: wirings/mod.rs (mod + ре-экспорт
между session_manager / share_dialog) + equivalence/mod.rs
(use-имена между wire_set_allow_none и
wire_share_dialog_add_event_listener + 6 dispatch-арм после
zen_settings_trigger_build_update_without_rebuild, перед
manager_link_click — соседство settings-домена). Метрики:
трассы 4327 -> 4359 (+32); cp 127.04% -> 127.27% (rust
3373 -> 3379, +6 — шесть wire-имён; пул 2655 инвариантен —
он описывает оригинальную сторону); occ 4006 -> 4012 (+6);
mine 3484 -> 3490 (+6); реестр 1177 -> 1183 named-арм (+6);
run_spec строка 617 -> 620 / размер 1540 -> 1546 (audit
re-extraction); очередь md5 1778ca4a -> 7a76851b (audit-
регенерация — tool-managed, x2 стабилен; DONE / NS-метки не
тронуты); счётчики DONE 1469 / NS 1364 — без движений;
остаток 1217 — без движений.
Происшествия: компиляция — E0382 x6 (несколько move-клоужных
крадут ОДИН Rc<RefCell> — по клоу на клаужу: l / l2 / l3 /
l4 — b179 l/l2/l3 прецедент); clippy — doc_lazy_continuation
x1 (строка, НАЧИНАЮЩАЯСЯ с "+", внутри doc-списка
парсится как вложенный list-item и её продолжение получает
варнинг — переупаковано союзом «and», FIRST quick-прогон
поймал 193, после фикса 192 = baseline); генератор — 83 / 83
проверок с первого прогона (51 пинов + 32 ячейки), трейсы
PURE ASCII (глифы \u-эскейпами, astral суррогат-парой).
Quick-гейты чисты после фикса: check 120 = baseline, clippy
192 = baseline (футер «192 warnings emitted»
авторитетен), eq_op 2 — варнинг-бейслайны НЕ дрейфуют; харнес 2 / 2
(4359 / 4359) — все 32 MATCH с первого прогона; witness-бины
51 / 51 (3 бина); dup-гейт — отдельным вызовом ПОСЛЕ доковых
правок (дисциплина гейтов); полный сьёт — дельта к b179
ОЖИДАЕТСЯ НУЛЕВАЯ: 11970 / 0 @ 1432 (32 новых файла суть
СЦЕНАРИИ — тест-функции не прибавляются; witness-51 тест уже
жили в существующих бинах).

## Срез 154 (INTEGRATION-181): кластер settings-примитивов —
ПЯТЬ JS-файлов settings-домена — ДЕСЯТЬ pub-портов (windowURL
Q2165 / windowType Q2166 — ZenSettings.sys.mjs :16/:20 — чистые
константные геттеры, URL 73 символа / токен «Zen:Settings» 12
символов — VERBATIM; isToggle Q2171 — ZenSettingsWindow.mjs
:38 — байт-точная сверка «moz-toggle»; commit Q2175 —
ZenSettingsWindow.mjs :93 — трёхветочный селектор значения +
CommittedValue-enum :20 (Text/Flag/Undefined); words Q2212 /
matches Q2219 / isHiddenWithin Q2221 — ZenSettingsFilter.mjs
:52/:154/:165; setDisabled Q2238 — ZenSettingsGeneral.mjs :346
— write-forward клоужа; onPaneShown Q2244 / triggerDisplay
Q2246 — ZenSettingsLinks.mjs :45/:67; порты — src/zen/settings/
lib.rs :75/:84/:91/:137/:148/:154/:185 + window_ops.rs commit
:59 + links_ops.rs :43/:123). update Q2224 (ZenSettingsGeneral.mjs
:71) — ОТЛОЖЕН (бина НЕТ — записано).

Witness-контракт — ДЕСЯТЬ бинов (они И ЕСТЬ контрактная
таблица): window_url 7 + window_type 7 + is_toggle 7 + commit
10 + words 7 + matches 7 + is_hidden_within 9 + set_disabled 7
+ on_pane_shown 9 + trigger_display 15 = 85 тестов (ground
truth: probe b360_probe.js 27/27 — пины T1-T14 + probe
b361_probe.js 21/21 — пины M1-M10 + probe b363_probe.js 18/18 —
пины P1-P8 + probe b364_probe.js 21/21 — пины H1-H9 + B058-era
FINDINGS). Генератор: 86 пинов из bin-тестов (words family-pin
— ДВЕ проверки: consumer-shape + closure-contract) + 59
emitted-ячеек = 145 проверок. Конвенции ног: «lower:<raw>» —
words (lower-шов вызывается РОВНО ОДИН раз с СЫРЫМ значением);
«set-list-disabled:<true|false>» — set_disabled (passthrough —
РОВНО ОДИН раз; формы :349 initial-lock и :357 render-tail);
«update-links» — on_pane_shown (ТОЛЬКО VERBATIM-панель
«links»); legs ПУСТЫ у семи портов (PURE — результат сам есть
observable). RESULT: value-порты выдают Rust-возврат
(константный &str / bool / Vec<String> / Option<String>);
commit — CommittedValue, отображённый в JSON-домен (Text ->
строка, Flag -> bool, Undefined -> Value::Null — нога JS
undefined); VOID-порты (set_disabled / on_pane_shown — JS
undefined) -> Value::Null.

Особенности (записаны, НЕ починены): (1) commit M4 — prefOn
присутствует + prefOff ОТСУТСТВУЕТ -> JS undefined (порт —
Undefined-вариант, None-шов, НЕ починено); (2) commit M8 —
EMPTY prefOn есть Text("") — пустая строка и отсутствующий
ключ — РАЗНЫЕ ноги; (3) words — U+0085 (NEL) и U+200B (ZWSP)
НЕ входят в \s-набор ES (Rust char::is_whitespace ДИВЕРГИРУЕТ
на U+0085 — записано, НЕ последовано); U+FEFF (ZWNBSP) ВХОДИТ
в \s (дивергенция в обратную сторону — записано); spec-набор
— 25 членов (witness node v24.22.1); (4) trigger_display — JS
`in`-гард включает ПРОТОТИП-цепь («constructor»/«toString»
прошли бы гард и ответили ПУСТЫМ join "") — порт own-keys —
дивергенция ЗАПИСАНА, НЕ зеркалена (T13); (5) trigger_display
— одиночный «shift» отвечает «Shift» ЛАТИНЕЙШЕ на ОБЕИХ
платформах (НЕ Mac-глиф — VERBATIM); Mac-сепаратор join ПУСТОЙ
(глифы конкатенируются); Mac-глифы U+2303/U+2325/U+21E7/U+2318
едут \u-эскейпами в коде порта (урок deepscan — литералы
никогда не появляются в исходнике); (6) on_pane_shown — EXACT
== (case-SENSITIVE, NO trim, NO contains — пины P4/P5/P6); (7)
is_hidden_within — гард (node && node != ancestor) БЕЖИТ ПЕРЕД
телом: скрытость самого ancestor НИКОГДА не читается (пины
H3/H4/H7); пустая цепь -> false (H5).

Wire — НОВЫЙ семейный файл wirings/settings_primitives.rs
(десять wire-функций; doc-комментарий несёт leg-конвенции
попорта; префикс settings_* СВОБОДЕН для ДЕСЯТИ ключей —
сверено ДВАЖДЫ: реестр + dispatch-таблица, 0 коллизий;
занятые соседи: settings_shortcuts_* (6, INTEGRATION-180) +
zen_settings_* (13, INTEGRATION-178) +
routing_open_space_routing_settings). Register: wirings/mod.rs
(mod + ре-экспорт между session_manager / settings_shortcuts) +
equivalence/mod.rs (use-имена + 10 dispatch-арм после
settings_shortcuts_window, перед manager_link_click —
соседство settings-домена). Метрики: трассы 4359 -> 4418
(+59); cp 127.27% -> 127.65% (rust 3379 -> 3389, +10 — десять
wire-имён; пул 2655 инвариантен — он описывает оригинальную
сторону); occ 4012 -> 4022 (+10); mine 3490 -> 3500 (+10);
реестр 1183 -> 1193 named-арм (+10); run_spec строка 620 ->
623 / размер 1546 -> 1556 (audit re-extraction); очередь md5
7a76851b -> f290e04a (audit-регенерация — tool-managed, x2
стабилен; DONE / NS-метки не тронуты); счётчики DONE 1469 /
NS 1364 — без движений; остаток 1217 — инвариантен.
Инциденты: clippy — doc_lazy_continuation x5 (абзац, СЛЕДУЮЩИЙ
сразу за doc-списком БЕЗ пустой строки-разделителя, парсится
как lazy continuation list-item — фикс структурный: пустая
строка-разделитель; FIRST quick-прогон поймал 197, после фикса
192 = baseline); генератор — 145 / 145 проверок с первого
прогона (86 пинов + 59 ячейки), трейсы PURE ASCII (Mac-глифы
\u-эскейпами). Quick-гейты чисты после фикса: check 120 =
baseline, clippy 192 = baseline (футер «192 warnings emitted»
авторитетен), eq_op 2 — бейслайны варнингов НЕ дрейфуют;
харнес 2 / 2 (4418 / 4418) — все 59 MATCH с первого прогона;
witness-бины 85 / 85 (10 бинов); dup-гейт — отдельным вызовом
ПОСЛЕ доковых правок (гейтовая дисциплина); полный сьёт —
дельта к b180 ОЖИДАЕТСЯ НУЛЕВАЯ: 11970 / 0 @ 1432 (59 новых
файлов суть СЦЕНАРИИ — тест-функции не прибавляются;
witness-85 тестов уже жили в существующих бинах).

## Срез 155 (INTEGRATION-182): urlbar-семья —
СЕМЬ JS-файлов urlbar-домена — ПЯТНАДЦАТЬ pub free-function
портов: canCopyUrl Q3064 / updateCopyUrlButton Q3051 —
ZenSiteDataPanel.sys.mjs :430/:176 — site_data_panel.rs :25/:62
(гард-before-scheme предикат + делегирующий апдейтер;
startsWith «http» PREFIX-not-word и CASE-SENSITIVE — квирки
записаны); database Q3104 / shouldPrioritize Q3107 /
getDeprioritizeIndex Q3108 / sortCommandsByPriority Q3109 —
ZenUBResultsLearner.sys.mjs :51/:86/:94/:112 —
results_learner.rs :46/:65/:96/:135 (priority-READ семья:
VERBATIM pass-through состояния, falsy-гарды (None И ""),
!!v && v > 0 / Math.abs / DESCENDING-stable, «||» falsy→0);
registerZenUrlbarProviders Q3102 — ZenUBProvider.sys.mjs :15 —
urlbar_providers.rs :46 (getInstanceForSap("urlbar") ПЕРВЫЙ
БЕЗУСЛОВНО — литерал port-owned; aligned (name, ctor) пары;
get -> guard -> new -> register; lazy материализация ОДИН раз);
addDataToLazy Q3103 — ZenUBResultsLearner.sys.mjs :15 —
urlbar_providers.rs :95 (присваивание ПОСЛЕ parse INSIDE try —
parse failure его ПРОПУСКАЕТ; EMPTY catch; data VERBATIM; ЛЮБОЙ
JSON — схема есть CONVENTION); name Q3082 /
calculateFuzzyScore Q3090 / getPriority Q3093 —
ZenUBActionsProvider.sys.mjs :143/:293/:443 —
urlbar_providers.rs :146/:195/:300 (30-символьный VERBATIM
литерал — sidebar-твин цитируется NAME-ONLY (урок B348); fuzzy
scorer: index-0 consecutive collision, word-boundary +15,
cumulative 20×n, penalty cap min(d-1, 10), exact-before-prefix;
числовой ноль); formatValueSync Q3099 / labelFor Q3100 —
ZenUBGlobalActions.sys.mjs :347/:359 — urlbar_providers.rs
:319/:349 (однохоповый l10n шов — id и результат VERBATIM, ""
едет; кэшированный label — truthy-only кэш, "" RETRY-квирк);
getViewUpdate Q3117 — ZenUBSidebarProvider.sys.mjs :166 —
urlbar_providers.rs :452 (PURE literal-builder: четыре части в
JS key-order; icon src-only; format-результат едет даже EMPTY;
hidden = !string TRUTHINESS); handleUrlbarClose Q3127 —
ZenUrlbarController.mjs :208-300 — urlbar_close.rs :174
(93-строчный close-handler: leading null-guard; owner-блок с
5-условным lastTab-гардом; onSwitch immediate-clear vs else
deferred clear; label-driven first setURI — onSwitch-ветка
нулит label ПЕРЕД проверкой (записанный FIDELITY-квирк);
nested timer с owner re-check (интерференция); три 0 ms
таймера ВСЕГДА fire).

DEFER-триада (ЗАПИСАНО, НЕ wired): Q3068 Set — built-in
«new Set(...)» EXPRESSION — ложная host-атрибуция
(migration_items.rs:211); Q3126 revert — реального порта НЕТ
(только println-мок lib.rs:122; семантика едет частично как
revert_called-флаг Q3127); Q3132 trimURL — порт
mock-зависим И гард ИНВЕРТИРОВАН относительно оригинала (Rust
!has_attribute early-return vs JS hasAttribute — дивергенция
ЗАПИСАНА, witness-бина нет).

Witness-контракт — ПЯТНАДЦАТЬ бинов (они И ЕСТЬ контрактная
таблица): 141 тест (can_copy 9 + update_copy 8 + database 7 +
should_prioritize 7 + deprioritize 7 + sort 8 + register 12 +
add_data 10 + name 8 + fuzzy 15 + priority 7 + format_value 8
+ label_for 8 + view_update 11 + close 16). Генератор: 145
пинов из bin-тестов (сплиты: shouldPrioritize falsy SP7 едет
ОТДЕЛЬНО, getDeprioritizeIndex GD1/GD1b — ДВЕ проверки,
handleUrlbarClose security — ТРИ) + 81 emitted-ячейка = 226
проверок. Конвенции ног: «get-instance-for-sap:<sap>» /
«lazy-materialized» / «get-provider:<name>» / «new:<ctor>» /
«register-provider:<provider>» — register (порядок вызова;
литерал «urlbar» пинит C1/C5; «new» НИКОГДА для present-
провайдера — C3/C6); «parse:<data>» / «assign:<parsed>» —
add_data (parse РОВНО ОДИН раз — D6; assign ТОЛЬКО на success-
пути — D2); «l10n-format:<id>» — format_value_sync (РОВНО ОДИН
— FV3) / label_for (ТОЛЬКО miss — LF2) / get_view_update
(РОВНО ОДИН — VU3); legs ПУСТЫ у ДЕСЯТИ PURE-портов. RESULT:
value-порты выдают Rust-возврат (bool / &str / i64 /
Vec<String> / CopyUrlButtonEffects -> {set_disabled,
remove_disabled}); handle_urlbar_close — UrlbarCloseUpdate
28-польный объект (clear_timeout_delay едет json_f64-
нормализацией); label_for — {label, cache} (отсортированные
пары); get_view_update — четырёхчастный объект (AttrValue-тег:
Text -> строка, Bool -> boolean); VOID-порты (register /
add_data — JS undefined) -> Value::Null.

Особенности (записаны, НЕ починены): (1) canCopyUrl —
startsWith «http» PREFIX-not-word («httpsfoo» TRUE — N8) и
CASE-SENSITIVE («HTTP://x» FALSE — N9); гард НЕ читает scheme
(N4); (2) shouldPrioritize / getDeprioritizeIndex — falsy-гард
покрывает None И "" (SP1/SP2, GD1) БЕЗ db-чтения; missing-ключ
читает undefined; 0 — falsy; отрицательный — truthy но не
проходит «> 0» (SP) и «< 0» (GD); (3) sort — DESCENDING,
«||» мапит undefined И 0 в 0, STABLE (ES2019 == Rust sort_by),
порт ПОТРЕБЛЯЕТ вход; (4) handleUrlbarClose — onSwitch-ветка
clearSessionData НУЛИТ label ПЕРЕД проверкой (первый setURI
требует else-ветку И Some label — FIDELITY-квирк); check 1 и 3
— ОДИН тик, check 2 — вложенный (интерференция может
перевернуть owner — is_owner_nested ОТДЕЛЬный input); три
таймера ВСЕГДА fire; (5) register — getInstanceForSap("urlbar")
ПЕРВЫЙ БЕЗУСЛОВНО (даже с EMPTY entries); lazy-материализация
РОВНО ОДИН раз (P21); гард спрашивает NAME, instantiation
берёт CTOR (C7 — handles РАЗНЫЕ); (6) addData — parse failure
ПРОПУСКАЕТ присваивание (D2); EMPTY catch (D4); data VERBATIM
(D3); ЛЮБОЙ JSON (D5 — схема есть CONVENTION, не гард);
(7) fuzzy — index-0 consecutive collision («abc»/«ac» -> 54 НЕ
34 — P9); word-boundary +15 (P10/P11); cumulative 20×n (P7);
penalty cap min(d-1, 10) (P12); exact-before-prefix (P6);
dead queryLen===0 ветка RECORDED (P2); case-insensitive
(P4/P13); (8) labelFor — truthy-only кэш: "" НЕ кэшируется —
следующий вызов заново гоняет format-ногу (LF3 RETRY-квирк);
hit пропускает format (LF2); caller-owned map (B089/B040
конвенция); (9) getViewUpdate — icon src-only БЕЗ textContent
(VU2/VU7); format-результат едет VERBATIM даже EMPTY (VU9);
hidden = !string TRUTHINESS — "" FALSY (VU6/VU8 — семья B236);
части строятся НЕЗАВИСИМО.

Wire — НОВЫЙ семейный файл wirings/urlbar.rs (пятнадцать
wire-функций + два хелпера отображения AttrValue/ViewPart;
doc-комментарий несёт leg-конвенции попорта; префикс urlbar_*
СВОБОДЕН для ПЯТНАДЦАТИ ключей — сверено: реестр +
dispatch-таблица, 0 коллизий; занятые соседи: ui_manager_*
urlbar-ключи (Q3124/Q3134 делегаты — INTEGRATION-143-145
CLOSED — повторный wire был бы ДВОЙНЫМ), little_window_is_urlbar_only,
compact_mode_add_mouse_actions_urlbar_pair). Register:
wirings/mod.rs (mod + ре-экспорт между ui_migration / welcome) +
equivalence/mod.rs (use-имена + 15 dispatch-арм после
settings_words, перед manager_link_click). Метрики: трассы
4418 -> 4499 (+81); cp 127.65% -> 128.29% (rust 3389 -> 3406,
+17 — пятнадцать wire-имён + два хелпера; пул 2655 инвариантен
— он описывает оригинальную сторону); occ 4022 -> 4039 (+17);
mine 3500 -> 3517 (+17); реестр 1193 -> 1208 named-арм (+15);
run_spec строка 623 -> 629 / размер 1556 -> 1571 (audit re-
extraction); очередь md5 f290e04a -> e90cc010 — audit-
регенерация под tool-управлением (x2 стабилен), DONE /
NS-метки не тронуты; счётчики DONE 1469 / NS 1364 — без
движений; остаток
1217 — инвариантен. Инциденты: clippy — doc_lazy_continuation
x1 (строка дока, НАЧИНАЮЩАЯСЯ с «+ » — markdown plus-bullet,
следующая строка парсится как lazy continuation — фикс
структурный: переупаковка союзом «and»; FIRST quick поймал
193, после фикса 192 = baseline); генератор — три итерации до
чистоты (формат ног add_data «parse(...)» -> конвенция
«parse:...»; cache label_for кортежи -> списки), 226/226
проверок, трейсы PURE ASCII (юникод \u-эскейпами); quick чист
после фикса: check 120 = baseline, clippy 192 = baseline
(футер «192 warnings emitted» авторитетен), eq_op 2 —
бейслайны варнингов НЕ дрейфуют; харнес 2 / 2 (4499 / 4499) —
все 81 MATCH с первого прогона; witness-бины 141 / 141
(15 бинов); dup-гейт — отдельным вызовом ПОСЛЕ доковых
правок; полный сьёт — дельта к b181 ОЖИДАЕТСЯ НУЛЕВАЯ: 11970
/ 0 @ 1432 (81 новых файлов суть СЦЕНАРИИ — тест-функции не
прибавляются; witness-141 тест уже жили в существующих бинах).

## Срез 156 (INTEGRATION-183): spaces-theme кластер —
gradient core
Слайс 1 — СЕМНАДЦАТЬ pub free-function портов градиентного
ядра ZenGradientGenerator.mjs: canBeTransparent Q2450 /
layerIntensity Q2451 / layerAlpha Q2452 / translucentLayerAlpha
Q2453 / windowAlpha Q2454 / mixInLinear Q2458 / mixInOklab
Q2461 — gradient_alpha.rs :40/:76/:85/:94/:110/:137;
compositeExact Q2457 — color_compositing.rs :132 (PRIVATE
#compositeExact, ставшая public — имя зафиксировано очередью;
hand-fixture слайс — его ПЕРВЫЙ wire); mixBase Q2459 /
baseMixAt Q2467 / solveOverlayStop Q2469 / overlayLayers
Q2468 — overlay_math.rs :185/:139/:266/:341; isTranslucent
Q2463 / paint Q2464 / paintAlpha Q2465 / colorStop Q2466 /
paintedStop Q2470 — paint_pipeline.rs :143/:186/:162/:216/
:273. JS-диапазон оригинала :1501-1741. ВСЕ порты PURE (полный
fan-out операндов едет с вызовом — seam-free shape).

Witness-контракт — СЕМНАДЦАТЬ бинов (они И ЕСТЬ контрактная
таблица): 119 тестов (по 7 на бин). Генератор: 250 пинов из
bin-тестов + 60 emitted-ячеек = 310 проверок. Legs ПУСТЫ у
ВСЕХ СЕМНАДЦАТИ PURE-портов. RESULT: bool -> json!(bool);
[f64; 3] -> json_f64_array; скаляры -> json_f64; строки ->
Value::String; solve_overlay_stop -> {color, alpha}-объект;
overlay_layers -> массив из 64 строк.

Особенности (записаны, НЕ починены): (1) layerAlpha(1) =
0.87999999999999989 — ONE ULP BELOW 0.88 (0.88-0.2 =
0.67999999999999994), тогда как translucentLayerAlpha(1) =
0.88 ТОЧНО и windowAlpha(1) = 1.0 ТОЧНО; (2) layerIntensity —
JS falsy-range-гард (!range ловит 0, -0 И NaN) возвращает 1
БЕЗ деления; отрицательный range ДЕЛИТ (truthy); -0 current
нормализуется в +0 через Math.max(0, -0); (3) t=0/t=1
round-trip: mixInLinear t=1 white->white = 254.99999999999997
(to_gamma(1) хвост — НЕ 255), t=0 НЕ идентичность (255 ->
254.99999999999997); mixInOklab t=1 white -> [255,
254.99999779033007, 254.99997071162727] (B081-асимметрия —
каналы 2-3 теряют ulps); (4) mixInOklab СВЯЗЫВАЕТ каналы
(LMS-матрица: middle-channel 83.033274600884283 на
red/blue-середине НЕ нулевой); (5) mixBase — при SHIPPED-
нулевых весах (kGradientHueEase/kGradientChroma = 0) выход
ДЕГЕНЕРИРУЕТ в plain LAB-лерп: via-механика РАБОТАЕТ (жёлтый/
зелёный/нулевой/NaN via — все четыре варианта идентичны), но
сдвинуть выход НЕ может; (6) js_to_fixed: 200.125 — EXACT
tie, округляет ВВЕРХ к +Inf; 100.005 — binary-МЕНЬШЕ,
округляет ВНИЗ; 0.25625 — НЕ точный tie, округляет ВНИЗ
через toFixed(4); отрицательный ноль знак ПОТЕРЯВает;
(7) colorStop — rgb() ТОЛЬКО при STRICT alphaScale === 1;
Number->String (shortest round-trip 0.43562499999999993), НЕ
fixed-width; NaN-scale -> строка "NaN"; (8) solveOverlayStop —
alpha=0: un-composite делит на ноль (IEEE 0/0 = NaN — t=0
equal -> NaN x3); при t=1 alpha остаётся на инициальной 0.9;
NaN-строгое сравнение проваливает ОБЕ ветки; (9) overlayLayers
— width-токен VERBATIM «round(up, var(--zen-gradient-width) /
64, 1px)»; позиционные токены 9.1...100.0; NaN-каналы травят
ТОЛЬКО COLOR, не alpha-разрешение; (10) paintAlpha — toolbar-
pref БЕЗУСЛОВНО beat-ит canBeTransparent ((T,F,T) -> opaque).

HOST-дивергенция (записана, НЕ починена): Rust f64::cbrt
РАСХОДИТСЯ с glibc cbrt на 1 ulp — Rust статически линкует
compiler_builtins::math::libm_math::cbrt::cbrt (порт
Sibidanova), НЕ libm (nm: бинарник БЕЗ libm-зависимости для
cbrt); probe: cbrt(0.46103710781989659662) glibc ...25a vs
Rust ...25b. Python-реплика транскрибирует алгоритм
compiler-builtins ПОБИТОВО (fuzz: 2034 кейса —
random/subnormal/границы/special-azz — 0 расхождений); fma
едет аппаратный FMA (CPU имеет FMA — correctly rounded,
точное Fraction-округление совпадает побитово); powf/hypot/
atan2/sqrt едут glibc (побитово идентичны Python — dynamic
import из libm). V8-пробы могут расходиться на ulp (правило
B081 LIBM) — пины пинят RUST-сторону.

Wire — СЕМНАДЦАТЬ wire-функций в семейном файле
wirings/spaces.rs (прецедент gradient-generator-слайса —
wire_get_accent_color_for_ui); префиксы сценариев
spaces_<port>_* СВОБОДНЫ для всех СЕМНАДЦАТИ портов (сверено:
реестр + dispatch, 0 коллизий среди 1208 ключей). Register:
pub(super) use в wirings/mod.rs + use-имена в
equivalence/mod.rs + 17 dispatch-арм после
get_accent_color_for_ui, перед boosts_on_search_changed.
Локальное затенение импортов легально (прецедент
wire_should_be_dark_mode — локалы can_be_transparent /
layer_intensity не конфликтуют с вызовами). Метрики: трассы
4499 -> 4559 (+60); cp 128.29% -> 128.93% (rust 3406 -> 3423,
+17 — семнадцать wire-имён; пул 2655 инвариантен — он описывает
оригинальную сторону); occ 4039 -> 4056, mine 3517 -> 3534
(+17); реестр 1208 -> 1225 named-арм (+17); run_spec строка
629 -> 634 / размер 1571 -> 1588 (audit re-extraction);
очередь md5 e90cc010 -> d713f527 — audit-регенерация под
tool-управлением (x2 стабилен), DONE / NS-метки не тронуты;
счётчики DONE 1469 / NS 1364 — без движений; остаток 1217 —
инвариантен.

Инциденты: генератор — две итерации до чистоты (percent-
экранирование внутри %-строк: «0%,» -> «0%%,» и «100.0%» ->
«100.0%%» — конкатенация литералов выполняется ДО оператора
%), затем MO3-пин — дивергенция cbrt (HOST-анализ выше:
compiler-builtins vs glibc; реплика дополнена побитовой
транскрипцией + fuzz 2034/0), 310/310 проверок, трейсы PURE
ASCII; quick чист (check 120, clippy 192 — футер авторитетен,
eq_op 2 — бейслайны НЕ дрейфуют); харнес 2/2 (4559/4559) —
все 60 MATCH с первого прогона; witness 119/119 (17 бинов);
dup — отдельным вызовом ПОСЛЕ доков; полный сьёт — дельта к
b182 ОЖИДАЕТСЯ НУЛЕВАЯ: 11970 / 0 @ 1432 (60 новых файлов —
СЦЕНАРИИ, тест-функции не прибавляются).

Слайс подведён — семнадцать портов в 60 ячейках; compositeExact
впервые wired hand-fixture-слайсом (DEFER-пометка в шапке
spaces.rs — ИСТОРИЧЕСКАЯ: порт DONE в color_compositing.rs).

## Срез 157 (INTEGRATION-184): spaces-theme кластер — слайс 2a —
geometry / wave_path / theme_structure / color_outputs
Слайс 2a — ЧЕТЫРНАДЦАТЬ pub free-function портов
theme/geometry/output-поверхности ZenGradientGenerator.mjs.
geometry.rs: getJSONPos Q2425 :822-824 / getAngleFromPosition
Q2433 :1065-1070 / getDistanceFromCenter Q2434 :1072-1076 /
wrap Q2460 :1583-1591 — Rust :31/:63/:77/:99. wave_path.rs:
parseSinePath Q2395 :101-137 / interpolateWavePath Q2511
:2508-2542 — Rust :206/:88. theme_structure.rs: getTheme
Q2480 :1867-1880 / fixTheme Q2495 :2302-2312 / getPrimaryColor
Q2502 :2384-2394 / getMostDominantColor Q2489 :1981-1989 /
getSingleRGBColor Q2471 :1741-1747 — Rust :104/:132/:151/
:176/:208. color_outputs.rs: titleColors Q2487 :1966-1971 /
toolbarTextStyles Q2488 :1975-1978 / getBrowserBg Q2477
:1782-1795 — Rust :206/:240/:270.

DEFER-триада зафиксирована (прецедент b182): hslToRgb Q2419 /
rgbToHsl Q2420 / hueToRgb Q2421 — MODULE-PRIVATE fn в
gradient_generator.rs :51/:77/:100 — wire-вызов невозможен
без правки src/zen/ (запрещённая lib-crate поверхность);
покрыты zen_gradient_generator_* бинами.

Слайс 2b (INTEGRATION-185) — четыре seam/pipeline порта:
getGradient Q2476 (gradient_pipeline), updateNoise Q2481 /
setGrainLayer Q2482 / strength Q2483 (noise/grain).

Witness-контракт — ЧЕТЫРНАДЦАТЬ бинов (они И ЕСТЬ контрактная
таблица): 104 теста (parse_sine_path — 13, остальные — по 7).
Генератор: 151 пинов из bin-тестов + 73 emitted-ячейки = 224
проверки. Legs ПУСТЫ у всех ЧЕТЫРНАДЦАТИ; у слайса ДВА шва:
get_most_dominant_color — native-accent резолвер (NativeAccent
host-адаптер; hex-ветка выводится заново, AccentColor/facts-ветка
кросс-пинится трейсами b145/native_accent family),
get_single_rgbcolor — color_to_rgb facts (ColorFacts-адаптер).

RESULT-формы: get_jsonpos / interpolate_wave_path /
toolbar_text_styles / get_browser_bg — СТРОКИ (собственная
сериализация порта, VERBATIM-шаблоны); get_angle_from_position
/ get_distance_from_center / wrap — json_f64-скаляры;
parse_sine_path — массив объектов {type, x, y} / {type, x1,
y1, x2, y2, x, y} (JS-форма); get_theme / fix_theme — Theme-
объект с Rust-именами полей (kind/gradient_colors/opacity/
texture/texture_type — прецедент migration_utils; kind —
OUTPUT-константа порта "gradient" — getTheme :1873; fix_theme-
вызов несёт только mutable-домен); get_primary_color — c-union
(строка/массив) или null; get_most_dominant_color — [f64; 3]
или null; get_single_rgbcolor — c-union (non-custom-путь
ВСЕГДА Css); title_colors — {light, dark}.

Особенности (записаны, НЕ починены): (1) NaN-ноги
UNREPRESENTABLE в трейсах — JSON не несёт NaN (serde_json
отвергает NaN-литералы даже в call — прецедент format_time);
NaN-пины остаются в бинах (грамматики "1.2.3" и "-" в
parse_sine_path; NaN-позиции в angle); (2) лимит домена
экспонент — JS String(1e-7) = "1e-7" vs Rust Display =
"0.0000001" (FINDINGS B093); трейсы держат совпадающий домен
(ячейка N2 пинит RUST-значение); (3) native-accent — hex-
ветка: "#ff8800" light -> [255, 136, 0]; dark blend([137, 73,
41], [0, 0, 0], 40) = [55, 29, 16]; "#a5552d" dark -> [66,
34, 18]; (4) facts — unrecorded имя -> [0, 0, 0] fallback
(P4); non-custom ВСЕГДА colorStop(to_rgb, alpha_scale = 1.0);
(5) toolbar_text_styles — Rust-шов сворачивает style MAP
--toolbox-textcolor в строку значения (документированный шов
порта); (6) get_browser_bg — platform-сравнение CASE-
SENSITIVE (=== "linux": "LINUX" и "Linux " -> transparent);
(7) interpolate_wave_path — L-кейс печатает RAW y (без
интерполяции — квирк I1); пороги 0.001/0.999 INCLUSIVE;
финальный trim схлопывает хвостовые пробелы; (8)
parse_sine_path — голое M без class run ("ML3,4" -> один L —
квирк R6); пустой токен -> Number("") = 0 (квирк R3); C-guard
len >= 6 && len % 6 === 0; (9) fix_theme — мутация трогает
ТОЛЬКО is_primary; JS мутирует на месте и возвращает тот же
объект — трейс несёт value-форму; (10) get_theme —
truthiness-фильтр дропает None (undefined/null-эквивалент);
all-null -> [].

Метрики: трейсы 4559 -> 4632 (+73); cp 129.68%; DONE 1469 /
NS 1364; остаток 1217 — инвариантен. Инциденты: генератор —
три итерации до чистоты (литерал texture_type вне домена
kTextures — "noise" -> "sand"; форма fix_theme-вызова — kind
есть OUTPUT-константа порта; диспетчер раннеров —
унифицированная сигнатура (call, facts)), 224/224 проверки,
трейсы PURE ASCII; wire-код — одна коллизия имён:
render_gradient_color уже определён в :818 (Action::CreateDot
батч) — дубликат удалён, render_gradient_value сохранён (нужен
get_primary_color / get_single_rgbcolor); quick чист (check
120 = baseline, clippy 192 = baseline — футер «192 warnings
emitted» авторитетен, eq_op 2 — бейслайны НЕ дрейфуют);
харнес 2/2 (4632/4632) — все 73 новых MATCH; witness 104/104
(14 бинов); dup — отдельным вызовом ПОСЛЕ доков; полный сьёт
— дельта к b183 ОЖИДАЕТСЯ НУЛЕВАЯ: 11970 / 0 @ 1432 (73
новых файлов — СЦЕНАРИИ, тест-функции не прибавляются).

Слайс подведён — четырнадцать портов в 73 ячейках; DEFER-
триада зафиксирована (hsl/rgb/hue — module-private, покрыты
бинами); слайс 2b (b185) — четыре seam-порта.

## Срез 158 (INTEGRATION-185): ZenProfileMigrators.sys.mjs —
DiaProfileMigrator identity-constants (profile_migrators)
Первый батч плана консолидации непокрытых семей (слой 4 —
19 семей / 46 DONE-портов): ТРИ pub free-function порта —
статические identity-геттеры класса DiaProfileMigrator (:194,
наследник ChromeProfileMigrator через withAllProfiles).
profile_migrators.rs: key Q1998 :195-197 / displayNameL10nID
Q1999 :199-201 / brandImage Q2000 :203-205 — Rust :16/:23/:30.

Конвенция SINGLE-POINT / ZERO-LEG: геттеры СТАТИЧЕСКИЕ — без
receiver-state, без аргументов; домен — одна точка, результат
— VERBATIM-литеральная строка (registry-key "dia" — 3
символа / l10n-id — 42 символа / chrome://-URI — 53 символа).
Трейсы hand-written (3 ячейки, по одной на порт:
одноточечный домен — генератор не добавил бы пин-ценности
сверх литерала; legs [] везде). Witness: ТРИ семейных бина
(21 тест — unit + domain + edge + purity + family-oracle +
security на порт); ячейки пинают литералы против oracle-строк
бинов (TOTAL 3 проверки).

Особенности (записаны, НЕ починены): (1) Q1998-триплеты в
doc-заголовках портов — заголовок displayNameL10nID несёт
(Q1998,Q1999), brandImage — (Q1998,Q2000) — очередь
атрибутирует каждому геттеру свой Q-id; (2) наследование
класса withAllProfiles(ChromeProfileMigrator) НЕ портировано —
геттеры статические константы, поверхность наследования вне
среза; (3) незакрытые скобки в doc-строках портов — артефакт
авторства портов (lib-поверхность src/zen/ — правка запрещена).

Метрики: трейсы 4632 -> 4635 (+3); реестр 1239 -> 1242
named-арм; cp 129.68% -> 129.79%; DONE 1469 / NS 1364 — без
движений; остаток 1217 — инвариантен. Очередь регенерирована
audit: md5 0d441519 -> 24be0ca5 (inventory «4076 -> 4079
rewritten» — мои три wire-функции — + сдвиги строк в
wirings-реестре — tool-managed, коммитится с батчем;
прецедент b184: equivalence-батчи Q-строки не трогают).
Инцидент ОДИН — dup поймал ДВЕ строки Срез 158,
байт-совпадающие с frozen-историей (бейслайновый текст
Срез 157); переупакованы ПЕРЕД повторным прогоном — dup
чист (0). Остальные гейты — с первого прогона: check
120 = baseline, clippy 192 = baseline (футер «192 warnings
emitted» — авторитет), eq_op 2 — бейслайны не дрейфуют.
харнес 2/2 (4635/4635) — все 3 новых MATCH; witness 21/21
(3 бина); dup — отдельным вызовом ПОСЛЕ доков; полный сьёт —
дельта к b184 ОЖИДАЕТСЯ НУЛЕВАЯ: 11970 / 0 @ 1432 (3 новых
файла — СЦЕНАРИИ, тест-функции не прибавляются).

Слайс подведён — три порта в 3 ячейках; план консолидации:
далее initialized_promise (батч 2: init Q0754 +
promiseInitialized Q0755/Q0764 — два Rust-порта) +
startup_delegates (батч 3: playWindowSweepAnimation Q0775/
Q0828 — один Rust-порт; батчи 2/3 сливаемы).
## Таблица отчёта (порядок — load_traces сортировка)

| about_add_event_listener_enter | about_add_event_listener | hand-fixture | match |
| about_add_event_listener_near_miss | about_add_event_listener | hand-fixture | match |
| about_add_event_listener_registration | about_add_event_listener | hand-fixture | match |
| about_add_event_listener_space | about_add_event_listener | hand-fixture | match |
| about_arch_aarch64_passthrough | about_arch | hand-fixture | match |
| about_arch_case_sensitive_x86_upper | about_arch | hand-fixture | match |
| about_arch_x86_32bit | about_arch | hand-fixture | match |
| about_arch_x86_64_64bit | about_arch | hand-fixture | match |
| about_build_date_empty | about_build_date | hand-fixture | match |
| about_build_date_full | about_build_date | hand-fixture | match |
| about_build_date_short | about_build_date | hand-fixture | match |
| about_build_info_empty_values | about_build_info | hand-fixture | match |
| about_build_info_full | about_build_info | hand-fixture | match |
| about_check_for_updates_null | about_check_for_updates | hand-fixture | match |
| about_check_for_updates_present | about_check_for_updates | hand-fixture | match |
| about_copy_build_info_empty_payload | about_copy_build_info | hand-fixture | match |
| about_copy_build_info_full_sequence | about_copy_build_info | hand-fixture | match |
| about_copy_build_info_timer_callback | about_copy_build_info | hand-fixture | match |
| about_destroy_absent | about_destroy | hand-fixture | match |
| about_destroy_present | about_destroy | hand-fixture | match |
| about_init_links_click_left_opens | about_init_links | hand-fixture | match |
| about_init_links_click_right_button | about_init_links | hand-fixture | match |
| about_init_links_click_without_link | about_init_links | hand-fixture | match |
| about_init_links_empty_url | about_init_links | hand-fixture | match |
| about_init_links_truthy_url | about_init_links | hand-fixture | match |
| about_init_updater_click_fires_action | about_init_updater | hand-fixture | match |
| about_init_updater_click_without_action | about_init_updater | hand-fixture | match |
| about_init_updater_full_registration | about_init_updater | hand-fixture | match |
| about_init_updater_guard_no_moz_updater | about_init_updater | hand-fixture | match |
| about_init_updater_listener_fires | about_init_updater | hand-fixture | match |
| about_init_version_click_collapsed | about_init_version | hand-fixture | match |
| about_init_version_click_not_collapsed | about_init_version | hand-fixture | match |
| about_init_version_rolling_twilight | about_init_version | hand-fixture | match |
| about_init_version_stable_not_rolling | about_init_version | hand-fixture | match |
| about_is_rolling_version_stable | about_is_rolling_version | hand-fixture | match |
| about_is_rolling_version_twilight | about_is_rolling_version | hand-fixture | match |
| about_is_rolling_version_uppercase_t | about_is_rolling_version | hand-fixture | match |
| about_manual_update_url_ok | about_manual_update_url | hand-fixture | match |
| about_manual_update_url_throws | about_manual_update_url | hand-fixture | match |
| about_on_update_status_checking | about_on_update_status | hand-fixture | match |
| about_on_update_status_checking_failed | about_on_update_status | hand-fixture | match |
| about_on_update_status_deferred_guard_blocks | about_on_update_status | hand-fixture | match |
| about_on_update_status_deferred_guard_passes | about_on_update_status | hand-fixture | match |
| about_on_update_status_download_and_install | about_on_update_status | hand-fixture | match |
| about_on_update_status_download_failed | about_on_update_status | hand-fixture | match |
| about_on_update_status_downloading_empty_no_patch | about_on_update_status | hand-fixture | match |
| about_on_update_status_downloading_empty_patch | about_on_update_status | hand-fixture | match |
| about_on_update_status_downloading_full_args | about_on_update_status | hand-fixture | match |
| about_on_update_status_downloading_single_arg | about_on_update_status | hand-fixture | match |
| about_on_update_status_internal_error | about_on_update_status | hand-fixture | match |
| about_on_update_status_manual_update | about_on_update_status | hand-fixture | match |
| about_on_update_status_never_checked | about_on_update_status | hand-fixture | match |
| about_on_update_status_no_updater_hides | about_on_update_status | hand-fixture | match |
| about_on_update_status_other_instance_handling_updates | about_on_update_status | hand-fixture | match |
| about_on_update_status_policy_disabled | about_on_update_status | hand-fixture | match |
| about_on_update_status_ready_for_restart | about_on_update_status | hand-fixture | match |
| about_on_update_status_staging | about_on_update_status | hand-fixture | match |
| about_on_update_status_unknown_default_hides | about_on_update_status | hand-fixture | match |
| about_on_update_status_unsupported_details_empty | about_on_update_status | hand-fixture | match |
| about_on_update_status_unsupported_details_null | about_on_update_status | hand-fixture | match |
| about_on_update_status_unsupported_details_truthy | about_on_update_status | hand-fixture | match |
| about_open_link_empty_url | about_open_link | hand-fixture | match |
| about_open_link_nonempty_url | about_open_link | hand-fixture | match |
| about_open_link_null_url | about_open_link | hand-fixture | match |
| about_open_link_whitespace_url | about_open_link | hand-fixture | match |
| about_release_notes_url_about_blank | about_release_notes_url | hand-fixture | match |
| about_release_notes_url_pref_invalid | about_release_notes_url | hand-fixture | match |
| about_release_notes_url_pref_valid | about_release_notes_url | hand-fixture | match |
| about_restart_to_update_cancel_data_ready | about_restart_to_update | hand-fixture | match |
| about_restart_to_update_failed_quit_ready | about_restart_to_update | hand-fixture | match |
| about_restart_to_update_guard_not_pending | about_restart_to_update | hand-fixture | match |
| about_restart_to_update_happy_quit_succeeds | about_restart_to_update | hand-fixture | match |
| about_restart_to_update_safe_mode_restart | about_restart_to_update | hand-fixture | match |
| about_show_button_absent_nulls_slot | about_show | hand-fixture | match |
| about_show_empty_button_id_absent | about_show | hand-fixture | match |
| about_show_full_row_all_present | about_show | hand-fixture | match |
| about_show_primary_focus_full | about_show | hand-fixture | match |
| about_show_text_absent_cleared | about_show | hand-fixture | match |
| about_start_download_null | about_start_download | hand-fixture | match |
| about_start_download_present | about_start_download | hand-fixture | match |
| about_stop_update_checks_absent | about_stop_update_checks | hand-fixture | match |
| about_stop_update_checks_present | about_stop_update_checks | hand-fixture | match |
| about_update_null | about_update | hand-fixture | match |
| about_update_present | about_update | hand-fixture | match |
| about_update_version_none | about_update_version | hand-fixture | match |
| about_update_version_rolling | about_update_version | hand-fixture | match |
| about_update_version_stable | about_update_version | hand-fixture | match |
| add_swipe_after_swipe_action_guard_off | add_swipe_after_swipe_action | hand-fixture | match |
| add_swipe_after_swipe_action_ongoing | add_swipe_after_swipe_action | hand-fixture | match |
| add_swipe_destroy_element_normal | add_swipe_destroy_element | hand-fixture | match |
| add_swipe_destroy_element_zero_handles | add_swipe_destroy_element | hand-fixture | match |
| add_swipe_ease_in_out_above | add_swipe_ease_in_out | hand-fixture | match |
| add_swipe_ease_in_out_below | add_swipe_ease_in_out | hand-fixture | match |
| add_swipe_ease_in_out_half | add_swipe_ease_in_out | hand-fixture | match |
| add_swipe_ease_in_out_one | add_swipe_ease_in_out | hand-fixture | match |
| add_swipe_ease_in_out_zero | add_swipe_ease_in_out | hand-fixture | match |
| add_swipe_end_swipe_legs | add_swipe_end_swipe | hand-fixture | match |
| add_swipe_library_on_right_false | add_swipe_library_on_right | hand-fixture | match |
| add_swipe_library_on_right_true | add_swipe_library_on_right | hand-fixture | match |
| add_swipe_on_swipe_animation_end_legs | add_swipe_on_swipe_animation_end | hand-fixture | match |
| add_swipe_progress_negative | add_swipe_progress | hand-fixture | match |
| add_swipe_progress_passthrough | add_swipe_progress | hand-fixture | match |
| add_swipe_rubber_band_default_constant | add_swipe_rubber_band | hand-fixture | match |
| add_swipe_rubber_band_dimension_guard | add_swipe_rubber_band | hand-fixture | match |
| add_swipe_rubber_band_explicit_constant | add_swipe_rubber_band | hand-fixture | match |
| add_swipe_rubber_band_negative_offset | add_swipe_rubber_band | hand-fixture | match |
| add_swipe_rubber_band_saturation | add_swipe_rubber_band | hand-fixture | match |
| add_swipe_rubber_band_zero_guard | add_swipe_rubber_band | hand-fixture | match |
| add_swipe_rubber_band_zero_negative | add_swipe_rubber_band | hand-fixture | match |
| add_swipe_start_swipe_legs | add_swipe_start_swipe | hand-fixture | match |
| add_swipe_swipe_progress_above | add_swipe_swipe_progress | hand-fixture | match |
| add_swipe_swipe_progress_below | add_swipe_swipe_progress | hand-fixture | match |
| add_swipe_swipe_progress_else_one | add_swipe_swipe_progress | hand-fixture | match |
| add_swipe_swipe_progress_flip | add_swipe_swipe_progress | hand-fixture | match |
| add_swipe_swipe_progress_negative_zero | add_swipe_swipe_progress | hand-fixture | match |
| add_swipe_swipe_reset_negative_zero_guard | add_swipe_swipe_reset | hand-fixture | match |
| add_swipe_swipe_reset_nonzero | add_swipe_swipe_reset | hand-fixture | match |
| add_swipe_swipe_reset_zero_guard | add_swipe_swipe_reset | hand-fixture | match |
| add_swipe_tabs_on_right_false | add_swipe_tabs_on_right | hand-fixture | match |
| add_swipe_tabs_on_right_true | add_swipe_tabs_on_right | hand-fixture | match |
| boosts_editor_add_picker_observer_guard_silent | boosts_editor_add_picker_observer | hand-fixture | match |
| boosts_editor_add_picker_observer_installs | boosts_editor_add_picker_observer | hand-fixture | match |
| boosts_editor_append_code_empty_content_raw | boosts_editor_append_code | hand-fixture | match |
| boosts_editor_append_code_null_empty | boosts_editor_append_code | hand-fixture | match |
| boosts_editor_append_code_text_newline_prefix | boosts_editor_append_code | hand-fixture | match |
| boosts_editor_common_fonts_table | boosts_editor_common_fonts | hand-fixture | match |
| boosts_editor_delete_boost_four_legs | boosts_editor_delete_boost | hand-fixture | match |
| boosts_editor_disable_all_pickers_two_topics | boosts_editor_disable_all_pickers | hand-fixture | match |
| boosts_editor_fetch_font_list_empty | boosts_editor_fetch_font_list | hand-fixture | match |
| boosts_editor_fetch_font_list_three_fonts | boosts_editor_fetch_font_list | hand-fixture | match |
| boosts_editor_handle_close_load_delete_path | boosts_editor_handle_close | hand-fixture | match |
| boosts_editor_handle_close_none_path | boosts_editor_handle_close | hand-fixture | match |
| boosts_editor_handle_close_save_path | boosts_editor_handle_close | hand-fixture | match |
| boosts_editor_init_arc_svg_full_tree | boosts_editor_init_arc_svg | hand-fixture | match |
| boosts_editor_init_arc_svg_zero_height_silent | boosts_editor_init_arc_svg | hand-fixture | match |
| boosts_editor_init_arc_svg_zero_width_silent | boosts_editor_init_arc_svg | hand-fixture | match |
| boosts_editor_init_color_picker_binds_and_registers | boosts_editor_init_color_picker | hand-fixture | match |
| boosts_editor_init_fonts_full_path | boosts_editor_init_fonts | hand-fixture | match |
| boosts_editor_init_fonts_pref_off_early_return | boosts_editor_init_fonts | hand-fixture | match |
| boosts_editor_init_fonts_resolve_none_undefined | boosts_editor_init_fonts | hand-fixture | match |
| boosts_editor_init_fonts_zero_fonts | boosts_editor_init_fonts | hand-fixture | match |
| boosts_editor_insert_code_empty_string | boosts_editor_insert_code | hand-fixture | match |
| boosts_editor_insert_code_null_empty | boosts_editor_insert_code | hand-fixture | match |
| boosts_editor_insert_code_text_passthrough | boosts_editor_insert_code | hand-fixture | match |
| boosts_editor_insert_code_whitespace_kept | boosts_editor_insert_code | hand-fixture | match |
| boosts_editor_is_dark_mode_false | boosts_editor_is_dark_mode | hand-fixture | match |
| boosts_editor_is_dark_mode_true | boosts_editor_is_dark_mode | hand-fixture | match |
| boosts_editor_kill_other_editor_instances_null_subject | boosts_editor_kill_other_editor_instances | hand-fixture | match |
| boosts_editor_linked_browser_editor_first | boosts_editor_linked_browser | hand-fixture | match |
| boosts_editor_linked_browser_fallback | boosts_editor_linked_browser | hand-fixture | match |
| boosts_editor_linked_browser_falsy_kept | boosts_editor_linked_browser | hand-fixture | match |
| boosts_editor_load_boost_domain_null | boosts_editor_load_boost | hand-fixture | match |
| boosts_editor_load_boost_domain_present | boosts_editor_load_boost | hand-fixture | match |
| boosts_editor_observe_active_change | boosts_editor_observe | hand-fixture | match |
| boosts_editor_observe_kill_editor | boosts_editor_observe | hand-fixture | match |
| boosts_editor_observe_picker_picked | boosts_editor_observe | hand-fixture | match |
| boosts_editor_observe_picker_state_update_no_data | boosts_editor_observe | hand-fixture | match |
| boosts_editor_observe_picker_state_update_with_data | boosts_editor_observe | hand-fixture | match |
| boosts_editor_observe_theme_change | boosts_editor_observe | hand-fixture | match |
| boosts_editor_observe_unknown_topic_silent | boosts_editor_observe | hand-fixture | match |
| boosts_editor_observe_zap_list_update_write | boosts_editor_observe | hand-fixture | match |
| boosts_editor_observe_zap_state_update | boosts_editor_observe | hand-fixture | match |
| boosts_editor_on_boost_case_pressed_capitalize | boosts_editor_on_boost_case_pressed | hand-fixture | match |
| boosts_editor_on_boost_case_pressed_lowercase | boosts_editor_on_boost_case_pressed | hand-fixture | match |
| boosts_editor_on_boost_case_pressed_other | boosts_editor_on_boost_case_pressed | hand-fixture | match |
| boosts_editor_on_boost_case_pressed_uppercase | boosts_editor_on_boost_case_pressed | hand-fixture | match |
| boosts_editor_on_boost_size_pressed_from_nine_tenths_wrap | boosts_editor_on_boost_size_pressed | hand-fixture | match |
| boosts_editor_on_boost_size_pressed_from_one | boosts_editor_on_boost_size_pressed | hand-fixture | match |
| boosts_editor_on_boost_size_pressed_from_one_half | boosts_editor_on_boost_size_pressed | hand-fixture | match |
| boosts_editor_on_boost_size_pressed_from_one_one | boosts_editor_on_boost_size_pressed | hand-fixture | match |
| boosts_editor_on_boost_size_pressed_from_one_twenty_five | boosts_editor_on_boost_size_pressed | hand-fixture | match |
| boosts_editor_on_close_pressed_single_leg | boosts_editor_on_close_pressed | hand-fixture | match |
| boosts_editor_on_code_back_button_pressed_aligned | boosts_editor_on_code_back_button_pressed | hand-fixture | match |
| boosts_editor_on_code_back_button_pressed_guard_boost | boosts_editor_on_code_back_button_pressed | hand-fixture | match |
| boosts_editor_on_code_back_button_pressed_not_aligned | boosts_editor_on_code_back_button_pressed | hand-fixture | match |
| boosts_editor_on_code_button_pressed_aligned | boosts_editor_on_code_button_pressed | hand-fixture | match |
| boosts_editor_on_code_button_pressed_boundary_equal | boosts_editor_on_code_button_pressed | hand-fixture | match |
| boosts_editor_on_code_button_pressed_guard_code | boosts_editor_on_code_button_pressed | hand-fixture | match |
| boosts_editor_on_code_button_pressed_not_aligned | boosts_editor_on_code_button_pressed | hand-fixture | match |
| boosts_editor_on_code_editor_change_text_write | boosts_editor_on_code_editor_change | hand-fixture | match |
| boosts_editor_on_color_option_change_basic_values | boosts_editor_on_color_option_change | hand-fixture | match |
| boosts_editor_on_color_option_change_empty_values | boosts_editor_on_color_option_change | hand-fixture | match |
| boosts_editor_on_focus_button_pressed_payload | boosts_editor_on_focus_button_pressed | hand-fixture | match |
| boosts_editor_on_font_button_click_empty_string | boosts_editor_on_font_button_click | hand-fixture | match |
| boosts_editor_on_font_button_click_font_data | boosts_editor_on_font_button_click | hand-fixture | match |
| boosts_editor_on_font_button_click_no_data | boosts_editor_on_font_button_click | hand-fixture | match |
| boosts_editor_on_font_change_both_empty | boosts_editor_on_font_change | hand-fixture | match |
| boosts_editor_on_font_change_different_font_sets | boosts_editor_on_font_change | hand-fixture | match |
| boosts_editor_on_font_change_same_font_clears | boosts_editor_on_font_change | hand-fixture | match |
| boosts_editor_on_font_dropdown_select_empty | boosts_editor_on_font_dropdown_select | hand-fixture | match |
| boosts_editor_on_font_dropdown_select_value | boosts_editor_on_font_dropdown_select | hand-fixture | match |
| boosts_editor_on_inspector_button_pressed_single_leg | boosts_editor_on_inspector_button_pressed | hand-fixture | match |
| boosts_editor_on_load_boost_click_none_silent | boosts_editor_on_load_boost_click | hand-fixture | match |
| boosts_editor_on_load_boost_click_some_three_legs | boosts_editor_on_load_boost_click | hand-fixture | match |
| boosts_editor_on_mouse_down_button_one | boosts_editor_on_mouse_down | hand-fixture | match |
| boosts_editor_on_mouse_down_button_two_silent | boosts_editor_on_mouse_down | hand-fixture | match |
| boosts_editor_on_mouse_down_button_zero | boosts_editor_on_mouse_down | hand-fixture | match |
| boosts_editor_on_mouse_move_boundary_eq_four_silent | boosts_editor_on_mouse_move | hand-fixture | match |
| boosts_editor_on_mouse_move_drag_magic_theme_no_dot | boosts_editor_on_mouse_move | hand-fixture | match |
| boosts_editor_on_mouse_move_drag_primary | boosts_editor_on_mouse_move | hand-fixture | match |
| boosts_editor_on_mouse_move_drag_secondary | boosts_editor_on_mouse_move | hand-fixture | match |
| boosts_editor_on_mouse_move_guard_off_silent | boosts_editor_on_mouse_move | hand-fixture | match |
| boosts_editor_on_mouse_up_button_two_silent | boosts_editor_on_mouse_up | hand-fixture | match |
| boosts_editor_on_mouse_up_button_zero | boosts_editor_on_mouse_up | hand-fixture | match |
| boosts_editor_on_picker_button_pressed_query_then_focus | boosts_editor_on_picker_button_pressed | hand-fixture | match |
| boosts_editor_on_picker_picked_callback_selector | boosts_editor_on_picker_picked_callback | hand-fixture | match |
| boosts_editor_on_save_boost_click_failure | boosts_editor_on_save_boost_click | hand-fixture | match |
| boosts_editor_on_save_boost_click_success | boosts_editor_on_save_boost_click | hand-fixture | match |
| boosts_editor_on_share_boost_pressed_guard_false | boosts_editor_on_share_boost_pressed | hand-fixture | match |
| boosts_editor_on_share_boost_pressed_guard_null | boosts_editor_on_share_boost_pressed | hand-fixture | match |
| boosts_editor_on_share_boost_pressed_proceed_browser | boosts_editor_on_share_boost_pressed | hand-fixture | match |
| boosts_editor_on_share_boost_pressed_proceed_fallback | boosts_editor_on_share_boost_pressed | hand-fixture | match |
| boosts_editor_on_theme_picker_click_dot_fresh | boosts_editor_on_theme_picker_click | hand-fixture | match |
| boosts_editor_on_theme_picker_click_dot_was_dragging | boosts_editor_on_theme_picker_click | hand-fixture | match |
| boosts_editor_on_theme_picker_click_drag_secondary_no_dot | boosts_editor_on_theme_picker_click | hand-fixture | match |
| boosts_editor_on_theme_picker_click_magic_off | boosts_editor_on_theme_picker_click | hand-fixture | match |
| boosts_editor_on_theme_picker_click_magic_on | boosts_editor_on_theme_picker_click | hand-fixture | match |
| boosts_editor_on_toggle_disable_default_action | boosts_editor_on_toggle_disable | hand-fixture | match |
| boosts_editor_on_toggle_disable_explicit_false | boosts_editor_on_toggle_disable | hand-fixture | match |
| boosts_editor_on_toggle_invert_default_action | boosts_editor_on_toggle_invert | hand-fixture | match |
| boosts_editor_on_toggle_invert_explicit_false | boosts_editor_on_toggle_invert | hand-fixture | match |
| boosts_editor_on_update_code_button_visual_code_true | boosts_editor_on_update_code_button_visual | hand-fixture | match |
| boosts_editor_on_update_code_button_visual_empty_false | boosts_editor_on_update_code_button_visual | hand-fixture | match |
| boosts_editor_on_update_code_button_visual_null_false | boosts_editor_on_update_code_button_visual | hand-fixture | match |
| boosts_editor_on_update_code_button_visual_whitespace_false | boosts_editor_on_update_code_button_visual | hand-fixture | match |
| boosts_editor_on_update_picker_button_visual_enabled_false | boosts_editor_on_update_picker_button_visual | hand-fixture | match |
| boosts_editor_on_update_picker_button_visual_enabled_true | boosts_editor_on_update_picker_button_visual | hand-fixture | match |
| boosts_editor_on_update_picker_observer_empty_silent | boosts_editor_on_update_picker_observer | hand-fixture | match |
| boosts_editor_on_update_picker_observer_null_silent | boosts_editor_on_update_picker_observer | hand-fixture | match |
| boosts_editor_on_update_picker_observer_ondisable | boosts_editor_on_update_picker_observer | hand-fixture | match |
| boosts_editor_on_update_picker_observer_onenable | boosts_editor_on_update_picker_observer | hand-fixture | match |
| boosts_editor_on_update_zap_button_visual_all_false | boosts_editor_on_update_zap_button_visual | hand-fixture | match |
| boosts_editor_on_update_zap_button_visual_all_true | boosts_editor_on_update_zap_button_visual | hand-fixture | match |
| boosts_editor_on_update_zap_button_visual_zap_any_focus_any | boosts_editor_on_update_zap_button_visual | hand-fixture | match |
| boosts_editor_on_update_zap_button_visual_zap_enabled_focus_disabled | boosts_editor_on_update_zap_button_visual | hand-fixture | match |
| boosts_editor_on_update_zap_value_counts_both | boosts_editor_on_update_zap_value | hand-fixture | match |
| boosts_editor_on_update_zap_value_zap_only | boosts_editor_on_update_zap_value | hand-fixture | match |
| boosts_editor_on_update_zap_value_zeros_both | boosts_editor_on_update_zap_value | hand-fixture | match |
| boosts_editor_on_zap_button_pressed_payload | boosts_editor_on_zap_button_pressed | hand-fixture | match |
| boosts_editor_open_advanced_color_options_three_literals | boosts_editor_open_advanced_color_options | hand-fixture | match |
| boosts_editor_remove_picker_observer_guard_silent | boosts_editor_remove_picker_observer | hand-fixture | match |
| boosts_editor_remove_picker_observer_removes | boosts_editor_remove_picker_observer | hand-fixture | match |
| boosts_editor_reset_order | boosts_editor_reset_boost | hand-fixture | match |
| boosts_editor_resolve_empty_slot | boosts_editor_resolve_font_slot | hand-fixture | match |
| boosts_editor_resolve_fallback_last | boosts_editor_resolve_font_slot | hand-fixture | match |
| boosts_editor_resolve_generic_first | boosts_editor_resolve_font_slot | hand-fixture | match |
| boosts_editor_resolve_installed_mid | boosts_editor_resolve_font_slot | hand-fixture | match |
| boosts_editor_save_boost_guard_false | boosts_editor_save_boost | hand-fixture | match |
| boosts_editor_save_boost_guard_null | boosts_editor_save_boost | hand-fixture | match |
| boosts_editor_save_boost_proceed | boosts_editor_save_boost | hand-fixture | match |
| boosts_editor_set_dot_far_last | boosts_editor_set_dot_pos | hand-fixture | match |
| boosts_editor_set_dot_near_toggle | boosts_editor_set_dot_pos | hand-fixture | match |
| boosts_editor_set_dot_null | boosts_editor_set_dot_pos | hand-fixture | match |
| boosts_editor_set_dot_pixel | boosts_editor_set_dot_pos | hand-fixture | match |
| boosts_editor_set_secondary_negative_wrap | boosts_editor_set_secondary_dot_pos | hand-fixture | match |
| boosts_editor_set_secondary_null_quirk | boosts_editor_set_secondary_dot_pos | hand-fixture | match |
| boosts_editor_set_secondary_pixel | boosts_editor_set_secondary_dot_pos | hand-fixture | match |
| boosts_editor_shuffle_basic | boosts_editor_shuffle_boost | hand-fixture | match |
| boosts_editor_shuffle_boundary | boosts_editor_shuffle_boost | hand-fixture | match |
| boosts_editor_to_xy_fractional | boosts_editor_to_xy | hand-fixture | match |
| boosts_editor_to_xy_ninety_deg | boosts_editor_to_xy | hand-fixture | match |
| boosts_editor_to_xy_one_eighty_deg | boosts_editor_to_xy | hand-fixture | match |
| boosts_editor_to_xy_zero_deg | boosts_editor_to_xy | hand-fixture | match |
| boosts_editor_uninit_color_picker_removes_and_nulls | boosts_editor_uninit_color_picker | hand-fixture | match |
| boosts_editor_uninit_full_teardown | boosts_editor_uninit | hand-fixture | match |
| boosts_editor_uninit_second_handle | boosts_editor_uninit | hand-fixture | match |
| boosts_editor_update_all_visuals_differ_css_sets_text | boosts_editor_update_all_visuals | hand-fixture | match |
| boosts_editor_update_all_visuals_equal_css_in_range | boosts_editor_update_all_visuals | hand-fixture | match |
| boosts_editor_update_all_visuals_falsy_size_zero | boosts_editor_update_all_visuals | hand-fixture | match |
| boosts_editor_update_all_visuals_normalize_primary | boosts_editor_update_all_visuals | hand-fixture | match |
| boosts_editor_update_all_visuals_secondary_not_normalized | boosts_editor_update_all_visuals | hand-fixture | match |
| boosts_editor_update_arc_basic | boosts_editor_update_arc_fill | hand-fixture | match |
| boosts_editor_update_arc_inner_clamp | boosts_editor_update_arc_fill | hand-fixture | match |
| boosts_editor_update_arc_large | boosts_editor_update_arc_fill | hand-fixture | match |
| boosts_editor_update_button_toggle_visuals_all_false | boosts_editor_update_button_toggle_visuals | hand-fixture | match |
| boosts_editor_update_button_toggle_visuals_all_true | boosts_editor_update_button_toggle_visuals | hand-fixture | match |
| boosts_editor_update_button_toggle_visuals_mixed_auto_only | boosts_editor_update_button_toggle_visuals | hand-fixture | match |
| boosts_editor_update_button_toggle_visuals_mixed_inverted_disable | boosts_editor_update_button_toggle_visuals | hand-fixture | match |
| boosts_editor_update_case_button_visuals_capitalize | boosts_editor_update_case_button_visuals | hand-fixture | match |
| boosts_editor_update_case_button_visuals_lowercase | boosts_editor_update_case_button_visuals | hand-fixture | match |
| boosts_editor_update_case_button_visuals_other_default | boosts_editor_update_case_button_visuals | hand-fixture | match |
| boosts_editor_update_case_button_visuals_uppercase | boosts_editor_update_case_button_visuals | hand-fixture | match |
| boosts_editor_update_circle_basic | boosts_editor_update_circle_radius | hand-fixture | match |
| boosts_editor_update_circle_fractional | boosts_editor_update_circle_radius | hand-fixture | match |
| boosts_editor_update_circle_some_delta | boosts_editor_update_circle_radius | hand-fixture | match |
| boosts_editor_update_color_control_slider_visuals_basic_values | boosts_editor_update_color_control_slider_visuals | hand-fixture | match |
| boosts_editor_update_color_control_slider_visuals_empty_values | boosts_editor_update_color_control_slider_visuals | hand-fixture | match |
| boosts_editor_update_color_scheme_dark_not_ready | boosts_editor_update_color_scheme | hand-fixture | match |
| boosts_editor_update_color_scheme_dark_ready | boosts_editor_update_color_scheme | hand-fixture | match |
| boosts_editor_update_color_scheme_light_not_ready | boosts_editor_update_color_scheme | hand-fixture | match |
| boosts_editor_update_color_scheme_light_ready | boosts_editor_update_color_scheme | hand-fixture | match |
| boosts_editor_update_current_boost_three_legs | boosts_editor_update_current_boost | hand-fixture | match |
| boosts_editor_update_dot_basic | boosts_editor_update_dot | hand-fixture | match |
| boosts_editor_update_dot_fractional | boosts_editor_update_dot | hand-fixture | match |
| boosts_editor_update_dot_none_delta | boosts_editor_update_dot | hand-fixture | match |
| boosts_editor_update_font_button_visuals_absent_attribute | boosts_editor_update_font_button_visuals | hand-fixture | match |
| boosts_editor_update_font_button_visuals_empty_family_found_active | boosts_editor_update_font_button_visuals | hand-fixture | match |
| boosts_editor_update_font_button_visuals_first_option_wins | boosts_editor_update_font_button_visuals | hand-fixture | match |
| boosts_editor_update_font_button_visuals_match_found | boosts_editor_update_font_button_visuals | hand-fixture | match |
| boosts_editor_update_font_button_visuals_no_match_sets_selection | boosts_editor_update_font_button_visuals | hand-fixture | match |
| boosts_editor_update_size_button_visuals_fallthrough_one_two | boosts_editor_update_size_button_visuals | hand-fixture | match |
| boosts_editor_update_size_button_visuals_size_nine_tenths | boosts_editor_update_size_button_visuals | hand-fixture | match |
| boosts_editor_update_size_button_visuals_size_one | boosts_editor_update_size_button_visuals | hand-fixture | match |
| boosts_editor_update_size_button_visuals_size_one_half | boosts_editor_update_size_button_visuals | hand-fixture | match |
| boosts_editor_update_size_button_visuals_size_one_one | boosts_editor_update_size_button_visuals | hand-fixture | match |
| boosts_editor_update_size_button_visuals_size_one_twenty_five | boosts_editor_update_size_button_visuals | hand-fixture | match |
| boosts_editor_window_import_animation_full_path | boosts_editor_window_import_animation | hand-fixture | match |
| boosts_editor_window_import_animation_null_wrapper | boosts_editor_window_import_animation | hand-fixture | match |
| boosts_editor_window_import_animation_reduce_motion | boosts_editor_window_import_animation | hand-fixture | match |
| boosts_editor_zen_boosts_parent_forward | boosts_editor_zen_boosts_parent | hand-fixture | match |
| boosts_manager_add_zap_selector_to_active_duplicate | boosts_manager_add_zap_selector_to_active | hand-fixture | match |
| boosts_manager_add_zap_selector_to_active_empty_domain | boosts_manager_add_zap_selector_to_active | hand-fixture | match |
| boosts_manager_add_zap_selector_to_active_focus_mode | boosts_manager_add_zap_selector_to_active | hand-fixture | match |
| boosts_manager_add_zap_selector_to_active_guard | boosts_manager_add_zap_selector_to_active | hand-fixture | match |
| boosts_manager_add_zap_selector_to_active_push | boosts_manager_add_zap_selector_to_active | hand-fixture | match |
| boosts_manager_apply_size_override_browser_none | boosts_manager_apply_size_override | hand-fixture | match |
| boosts_manager_apply_size_override_empty_domain | boosts_manager_apply_size_override | hand-fixture | match |
| boosts_manager_apply_size_override_happy | boosts_manager_apply_size_override | hand-fixture | match |
| boosts_manager_apply_size_override_integral_size | boosts_manager_apply_size_override | hand-fixture | match |
| boosts_manager_apply_size_override_registered_refuses | boosts_manager_apply_size_override | hand-fixture | match |
| boosts_manager_are_tabs_right_false | boosts_manager_are_tabs_on_right_side | hand-fixture | match |
| boosts_manager_are_tabs_right_true | boosts_manager_are_tabs_on_right_side | hand-fixture | match |
| boosts_manager_boost_data_from_shared_array_filter | boosts_manager_boost_data_from_shared | hand-fixture | match |
| boosts_manager_boost_data_from_shared_array_on_object | boosts_manager_boost_data_from_shared | hand-fixture | match |
| boosts_manager_boost_data_from_shared_empty_data | boosts_manager_boost_data_from_shared | hand-fixture | match |
| boosts_manager_boost_data_from_shared_full_valid | boosts_manager_boost_data_from_shared | hand-fixture | match |
| boosts_manager_boost_data_from_shared_name_fallback | boosts_manager_boost_data_from_shared | hand-fixture | match |
| boosts_manager_boost_data_from_shared_object_merge | boosts_manager_boost_data_from_shared | hand-fixture | match |
| boosts_manager_boost_data_from_shared_post_chain | boosts_manager_boost_data_from_shared | hand-fixture | match |
| boosts_manager_boost_data_from_shared_string_to_number | boosts_manager_boost_data_from_shared | hand-fixture | match |
| boosts_manager_boost_data_from_shared_type_mismatch | boosts_manager_boost_data_from_shared | hand-fixture | match |
| boosts_manager_can_boost_site_both_false | boosts_manager_can_boost_site | hand-fixture | match |
| boosts_manager_can_boost_site_http | boosts_manager_can_boost_site | hand-fixture | match |
| boosts_manager_can_boost_site_https | boosts_manager_can_boost_site | hand-fixture | match |
| boosts_manager_can_boost_site_method_absent | boosts_manager_can_boost_site | hand-fixture | match |
| boosts_manager_can_boost_site_uri_absent | boosts_manager_can_boost_site | hand-fixture | match |
| boosts_manager_clear_zap_selectors_for_active_both_cleared | boosts_manager_clear_zap_selectors_for_active | hand-fixture | match |
| boosts_manager_clear_zap_selectors_for_active_focus_skips_zap | boosts_manager_clear_zap_selectors_for_active | hand-fixture | match |
| boosts_manager_clear_zap_selectors_for_active_guard | boosts_manager_clear_zap_selectors_for_active | hand-fixture | match |
| boosts_manager_clear_zap_selectors_for_active_membership | boosts_manager_clear_zap_selectors_for_active | hand-fixture | match |
| boosts_manager_clear_zap_selectors_for_active_undefined_current | boosts_manager_clear_zap_selectors_for_active | hand-fixture | match |
| boosts_manager_clear_zap_selectors_for_active_zap_skips_focus | boosts_manager_clear_zap_selectors_for_active | hand-fixture | match |
| boosts_manager_create_domain_entry_fresh | boosts_manager_create_domain_entry | hand-fixture | match |
| boosts_manager_create_new_boost_empty_string_domain | boosts_manager_create_new_boost | hand-fixture | match |
| boosts_manager_create_new_boost_happy | boosts_manager_create_new_boost | hand-fixture | match |
| boosts_manager_create_new_boost_null_domain | boosts_manager_create_new_boost | hand-fixture | match |
| boosts_manager_create_new_boost_verbatim_domain | boosts_manager_create_new_boost | hand-fixture | match |
| boosts_manager_css_path_empty_dir | boosts_manager_css_path | hand-fixture | match |
| boosts_manager_css_path_typical | boosts_manager_css_path | hand-fixture | match |
| boosts_manager_delete_domain_absent | boosts_manager_delete_domain_entry | hand-fixture | match |
| boosts_manager_delete_domain_empty_string | boosts_manager_delete_domain_entry | hand-fixture | match |
| boosts_manager_delete_domain_present | boosts_manager_delete_domain_entry | hand-fixture | match |
| boosts_manager_get_active_boost_id_absent | boosts_manager_get_active_boost_id | hand-fixture | match |
| boosts_manager_get_active_boost_id_active | boosts_manager_get_active_boost_id | hand-fixture | match |
| boosts_manager_get_active_boost_id_null_active | boosts_manager_get_active_boost_id | hand-fixture | match |
| boosts_manager_get_domain_entry_absent | boosts_manager_get_domain_entry | hand-fixture | match |
| boosts_manager_get_domain_entry_empty_string | boosts_manager_get_domain_entry | hand-fixture | match |
| boosts_manager_get_domain_entry_present | boosts_manager_get_domain_entry | hand-fixture | match |
| boosts_manager_get_empty_boost_entry_factory | boosts_manager_get_empty_boost_entry | hand-fixture | match |
| boosts_manager_get_or_create_absent | boosts_manager_get_or_create_domain_entry | hand-fixture | match |
| boosts_manager_get_or_create_empty_string_domain | boosts_manager_get_or_create_domain_entry | hand-fixture | match |
| boosts_manager_get_or_create_present | boosts_manager_get_or_create_domain_entry | hand-fixture | match |
| boosts_manager_is_safe_shared_selector_close_brace | boosts_manager_is_safe_shared_selector | hand-fixture | match |
| boosts_manager_is_safe_shared_selector_empty | boosts_manager_is_safe_shared_selector | hand-fixture | match |
| boosts_manager_is_safe_shared_selector_open_brace | boosts_manager_is_safe_shared_selector | hand-fixture | match |
| boosts_manager_is_safe_shared_selector_padded | boosts_manager_is_safe_shared_selector | hand-fixture | match |
| boosts_manager_is_safe_shared_selector_plain | boosts_manager_is_safe_shared_selector | hand-fixture | match |
| boosts_manager_is_safe_shared_selector_whitespace | boosts_manager_is_safe_shared_selector | hand-fixture | match |
| boosts_manager_is_valid_shared_domain_254 | boosts_manager_is_valid_shared_domain | hand-fixture | match |
| boosts_manager_is_valid_shared_domain_dot_label | boosts_manager_is_valid_shared_domain | hand-fixture | match |
| boosts_manager_is_valid_shared_domain_empty | boosts_manager_is_valid_shared_domain | hand-fixture | match |
| boosts_manager_is_valid_shared_domain_ipv4_shorthand | boosts_manager_is_valid_shared_domain | hand-fixture | match |
| boosts_manager_is_valid_shared_domain_null | boosts_manager_is_valid_shared_domain | hand-fixture | match |
| boosts_manager_is_valid_shared_domain_plain | boosts_manager_is_valid_shared_domain | hand-fixture | match |
| boosts_manager_is_valid_shared_domain_throws | boosts_manager_is_valid_shared_domain | hand-fixture | match |
| boosts_manager_is_valid_shared_domain_uppercase | boosts_manager_is_valid_shared_domain | hand-fixture | match |
| boosts_manager_load_active_absent_entry | boosts_manager_load_active_boost_from_store | hand-fixture | match |
| boosts_manager_load_active_empty_map_created | boosts_manager_load_active_boost_from_store | hand-fixture | match |
| boosts_manager_load_active_falsy_domain_continues | boosts_manager_load_active_boost_from_store | hand-fixture | match |
| boosts_manager_load_active_has_active | boosts_manager_load_active_boost_from_store | hand-fixture | match |
| boosts_manager_load_active_id_not_in_map | boosts_manager_load_active_boost_from_store | hand-fixture | match |
| boosts_manager_load_active_null_active_id | boosts_manager_load_active_boost_from_store | hand-fixture | match |
| boosts_manager_load_boost_both_falsy | boosts_manager_load_boost_from_store | hand-fixture | match |
| boosts_manager_load_boost_created | boosts_manager_load_boost_from_store | hand-fixture | match |
| boosts_manager_load_boost_empty_id_created | boosts_manager_load_boost_from_store | hand-fixture | match |
| boosts_manager_load_boost_existing | boosts_manager_load_boost_from_store | hand-fixture | match |
| boosts_manager_load_boost_null_domain_created_null | boosts_manager_load_boost_from_store | hand-fixture | match |
| boosts_manager_load_boosts_empty_map | boosts_manager_load_boosts_from_store | hand-fixture | match |
| boosts_manager_load_boosts_empty_string_present | boosts_manager_load_boosts_from_store | hand-fixture | match |
| boosts_manager_load_boosts_insertion_order | boosts_manager_load_boosts_from_store | hand-fixture | match |
| boosts_manager_load_boosts_null_domain_absent | boosts_manager_load_boosts_from_store | hand-fixture | match |
| boosts_manager_make_boost_active_for_domain_activate | boosts_manager_make_boost_active_for_domain | hand-fixture | match |
| boosts_manager_make_boost_active_for_domain_empty_id | boosts_manager_make_boost_active_for_domain | hand-fixture | match |
| boosts_manager_make_boost_active_for_domain_entry_absent | boosts_manager_make_boost_active_for_domain | hand-fixture | match |
| boosts_manager_make_boost_active_for_domain_has_false | boosts_manager_make_boost_active_for_domain | hand-fixture | match |
| boosts_manager_make_boost_active_for_domain_null_domain_null_id | boosts_manager_make_boost_active_for_domain | hand-fixture | match |
| boosts_manager_notify_zen_boosts_update | boosts_manager_notify | hand-fixture | match |
| boosts_manager_observe_space_gradient_update | boosts_manager_observe | hand-fixture | match |
| boosts_manager_observe_unknown_topic | boosts_manager_observe | hand-fixture | match |
| boosts_manager_observe_zen_boost_applied | boosts_manager_observe | hand-fixture | match |
| boosts_manager_read_boost_css_absent | boosts_manager_read_boost_css | hand-fixture | match |
| boosts_manager_read_boost_css_exists | boosts_manager_read_boost_css | hand-fixture | match |
| boosts_manager_read_boost_css_template_dot_id | boosts_manager_read_boost_css | hand-fixture | match |
| boosts_manager_read_boosts_from_store_sequence | boosts_manager_read_boosts_from_store | hand-fixture | match |
| boosts_manager_receive_boost_added | boosts_manager_receive_boost | hand-fixture | match |
| boosts_manager_receive_boost_domain_null | boosts_manager_receive_boost | hand-fixture | match |
| boosts_manager_receive_boost_invalid | boosts_manager_receive_boost | hand-fixture | match |
| boosts_manager_receive_boost_not_added | boosts_manager_receive_boost | hand-fixture | match |
| boosts_manager_registered_boost_for_domain_absent | boosts_manager_registered_boost_for_domain | hand-fixture | match |
| boosts_manager_registered_boost_for_domain_false | boosts_manager_registered_boost_for_domain | hand-fixture | match |
| boosts_manager_registered_boost_for_domain_null | boosts_manager_registered_boost_for_domain | hand-fixture | match |
| boosts_manager_registered_boost_for_domain_true | boosts_manager_registered_boost_for_domain | hand-fixture | match |
| boosts_manager_remove_zap_selector_to_active_absent_unconditional | boosts_manager_remove_zap_selector_to_active | hand-fixture | match |
| boosts_manager_remove_zap_selector_to_active_first_only | boosts_manager_remove_zap_selector_to_active | hand-fixture | match |
| boosts_manager_remove_zap_selector_to_active_guard | boosts_manager_remove_zap_selector_to_active | hand-fixture | match |
| boosts_manager_remove_zap_selector_to_active_removes | boosts_manager_remove_zap_selector_to_active | hand-fixture | match |
| boosts_manager_sanitize_shared_css_backslash_first | boosts_manager_sanitize_shared_css | hand-fixture | match |
| boosts_manager_sanitize_shared_css_first_paren | boosts_manager_sanitize_shared_css | hand-fixture | match |
| boosts_manager_sanitize_shared_css_import | boosts_manager_sanitize_shared_css | hand-fixture | match |
| boosts_manager_sanitize_shared_css_importfoo_survives | boosts_manager_sanitize_shared_css | hand-fixture | match |
| boosts_manager_sanitize_shared_css_null | boosts_manager_sanitize_shared_css | hand-fixture | match |
| boosts_manager_sanitize_shared_css_order_witness | boosts_manager_sanitize_shared_css | hand-fixture | match |
| boosts_manager_sanitize_shared_css_unclosed | boosts_manager_sanitize_shared_css | hand-fixture | match |
| boosts_manager_sanitize_shared_css_url | boosts_manager_sanitize_shared_css | hand-fixture | match |
| boosts_manager_sanitize_shared_css_ximage_survives | boosts_manager_sanitize_shared_css | hand-fixture | match |
| boosts_manager_save_boost_to_store_blank_members | boosts_manager_save_boost_to_store | hand-fixture | match |
| boosts_manager_save_boost_to_store_boost_null | boosts_manager_save_boost_to_store | hand-fixture | match |
| boosts_manager_save_boost_to_store_boost_present | boosts_manager_save_boost_to_store | hand-fixture | match |
| boosts_manager_selectors_for_mode_empty_mode | boosts_manager_selectors_for_mode | hand-fixture | match |
| boosts_manager_selectors_for_mode_focus_present | boosts_manager_selectors_for_mode | hand-fixture | match |
| boosts_manager_selectors_for_mode_uppercase_focus | boosts_manager_selectors_for_mode | hand-fixture | match |
| boosts_manager_selectors_for_mode_zap_absent_creates | boosts_manager_selectors_for_mode | hand-fixture | match |
| boosts_manager_selectors_for_mode_zap_present_empty | boosts_manager_selectors_for_mode | hand-fixture | match |
| boosts_manager_share_boost_browser_null | boosts_manager_share_boost | hand-fixture | match |
| boosts_manager_share_boost_browser_present | boosts_manager_share_boost | hand-fixture | match |
| boosts_manager_share_boost_zero_result | boosts_manager_share_boost | hand-fixture | match |
| boosts_manager_store_path_empty_dir | boosts_manager_store_path | hand-fixture | match |
| boosts_manager_store_path_typical | boosts_manager_store_path | hand-fixture | match |
| boosts_manager_sync_all_boosts_to_backend_empty | boosts_manager_sync_all_boosts_to_backend | hand-fixture | match |
| boosts_manager_sync_all_boosts_to_backend_empty_string_domain | boosts_manager_sync_all_boosts_to_backend | hand-fixture | match |
| boosts_manager_sync_all_boosts_to_backend_one_domain | boosts_manager_sync_all_boosts_to_backend | hand-fixture | match |
| boosts_manager_sync_all_boosts_to_backend_three_domains | boosts_manager_sync_all_boosts_to_backend | hand-fixture | match |
| boosts_manager_sync_boost_to_backend_null_domain | boosts_manager_sync_boost_to_backend | hand-fixture | match |
| boosts_manager_sync_boost_to_backend_pref_off | boosts_manager_sync_boost_to_backend | hand-fixture | match |
| boosts_manager_sync_boost_to_backend_remove_unregistered | boosts_manager_sync_boost_to_backend | hand-fixture | match |
| boosts_manager_sync_boost_to_backend_safe_mode | boosts_manager_sync_boost_to_backend | hand-fixture | match |
| boosts_manager_sync_boost_to_backend_set_path | boosts_manager_sync_boost_to_backend | hand-fixture | match |
| boosts_manager_sync_workspace_accents_earlier_c | boosts_manager_sync_workspace_accents | hand-fixture | match |
| boosts_manager_sync_workspace_accents_empty_colors | boosts_manager_sync_workspace_accents | hand-fixture | match |
| boosts_manager_sync_workspace_accents_empty_enumerator | boosts_manager_sync_workspace_accents | hand-fixture | match |
| boosts_manager_sync_workspace_accents_fallback_first | boosts_manager_sync_workspace_accents | hand-fixture | match |
| boosts_manager_sync_workspace_accents_mixed_windows | boosts_manager_sync_workspace_accents | hand-fixture | match |
| boosts_manager_sync_workspace_accents_primary_no_c | boosts_manager_sync_workspace_accents | hand-fixture | match |
| boosts_manager_sync_workspace_accents_primary_set | boosts_manager_sync_workspace_accents | hand-fixture | match |
| boosts_manager_toggle_boost_active_for_domain_entry_absent | boosts_manager_toggle_boost_active_for_domain | hand-fixture | match |
| boosts_manager_toggle_boost_active_for_domain_has_false | boosts_manager_toggle_boost_active_for_domain | hand-fixture | match |
| boosts_manager_toggle_boost_active_for_domain_null_active | boosts_manager_toggle_boost_active_for_domain | hand-fixture | match |
| boosts_manager_toggle_boost_active_for_domain_null_null | boosts_manager_toggle_boost_active_for_domain | hand-fixture | match |
| boosts_manager_toggle_boost_active_for_domain_off | boosts_manager_toggle_boost_active_for_domain | hand-fixture | match |
| boosts_manager_toggle_boost_active_for_domain_on | boosts_manager_toggle_boost_active_for_domain | hand-fixture | match |
| boosts_manager_update_boost_empties | boosts_manager_update_boost | hand-fixture | match |
| boosts_manager_update_boost_full | boosts_manager_update_boost | hand-fixture | match |
| boosts_manager_update_boost_nulls | boosts_manager_update_boost | hand-fixture | match |
| boosts_manager_update_boost_size_override_half | boosts_manager_update_boost_size_override | hand-fixture | match |
| boosts_manager_update_boost_size_override_inf | boosts_manager_update_boost_size_override | hand-fixture | match |
| boosts_manager_update_boost_size_override_nan | boosts_manager_update_boost_size_override | hand-fixture | match |
| boosts_manager_update_boost_size_override_neg_inf | boosts_manager_update_boost_size_override | hand-fixture | match |
| boosts_manager_update_boost_size_override_one_disabled | boosts_manager_update_boost_size_override | hand-fixture | match |
| boosts_manager_update_boost_size_override_one_plain | boosts_manager_update_boost_size_override | hand-fixture | match |
| boosts_manager_update_boost_size_override_two_five | boosts_manager_update_boost_size_override | hand-fixture | match |
| boosts_manager_update_boost_size_override_zero | boosts_manager_update_boost_size_override | hand-fixture | match |
| boosts_manager_write_boost_css_absent_silent | boosts_manager_write_boost_css | hand-fixture | match |
| boosts_manager_write_boost_css_empty_deletes | boosts_manager_write_boost_css | hand-fixture | match |
| boosts_manager_write_boost_css_null_deletes | boosts_manager_write_boost_css | hand-fixture | match |
| boosts_manager_write_boost_css_whitespace_deletes | boosts_manager_write_boost_css | hand-fixture | match |
| boosts_manager_write_boost_css_write | boosts_manager_write_boost_css | hand-fixture | match |
| boosts_manager_write_to_disk_active_null_identity | boosts_manager_write_to_disk | hand-fixture | match |
| boosts_manager_write_to_disk_empty_map | boosts_manager_write_to_disk | hand-fixture | match |
| boosts_manager_write_to_disk_multi_order | boosts_manager_write_to_disk | hand-fixture | match |
| boosts_manager_write_to_disk_single | boosts_manager_write_to_disk | hand-fixture | match |
| child_ops_add_event_listeners_repeat | child_ops_add_event_listeners | hand-fixture | match |
| child_ops_add_event_listeners_typical | child_ops_add_event_listeners | hand-fixture | match |
| child_ops_add_zap_selector_default_mode | child_ops_add_zap_selector | hand-fixture | match |
| child_ops_add_zap_selector_empty_domain | child_ops_add_zap_selector | hand-fixture | match |
| child_ops_add_zap_selector_focus | child_ops_add_zap_selector | hand-fixture | match |
| child_ops_add_zap_selector_null_domain | child_ops_add_zap_selector | hand-fixture | match |
| child_ops_clear_zap_selectors_empty_domain | child_ops_clear_zap_selectors | hand-fixture | match |
| child_ops_clear_zap_selectors_empty_list | child_ops_clear_zap_selectors | hand-fixture | match |
| child_ops_clear_zap_selectors_null_domain | child_ops_clear_zap_selectors | hand-fixture | match |
| child_ops_clear_zap_selectors_null_selectors | child_ops_clear_zap_selectors | hand-fixture | match |
| child_ops_clear_zap_selectors_with_list | child_ops_clear_zap_selectors | hand-fixture | match |
| child_ops_did_destroy_case_sensitive | child_ops_did_destroy | hand-fixture | match |
| child_ops_did_destroy_none_state | child_ops_did_destroy | hand-fixture | match |
| child_ops_did_destroy_picker_state | child_ops_did_destroy | hand-fixture | match |
| child_ops_did_destroy_zap_state | child_ops_did_destroy | hand-fixture | match |
| child_ops_disable_picker_mode_guard_none | child_ops_disable_picker_mode | hand-fixture | match |
| child_ops_disable_picker_mode_no_overlay | child_ops_disable_picker_mode | hand-fixture | match |
| child_ops_disable_picker_mode_picker_state | child_ops_disable_picker_mode | hand-fixture | match |
| child_ops_disable_picker_mode_zap_state | child_ops_disable_picker_mode | hand-fixture | match |
| child_ops_disable_zap_mode_case_sensitive | child_ops_disable_zap_mode | hand-fixture | match |
| child_ops_disable_zap_mode_guard_none | child_ops_disable_zap_mode | hand-fixture | match |
| child_ops_disable_zap_mode_picker_state | child_ops_disable_zap_mode | hand-fixture | match |
| child_ops_disable_zap_mode_zap_no_overlay | child_ops_disable_zap_mode | hand-fixture | match |
| child_ops_disable_zap_mode_zap_with_overlay | child_ops_disable_zap_mode | hand-fixture | match |
| child_ops_get_zap_selectors_empty_domain | child_ops_get_zap_selectors | hand-fixture | match |
| child_ops_get_zap_selectors_null_domain | child_ops_get_zap_selectors | hand-fixture | match |
| child_ops_get_zap_selectors_valid | child_ops_get_zap_selectors | hand-fixture | match |
| child_ops_handle_zap_bar_message_case_sensitive | child_ops_handle_zap_bar_message | hand-fixture | match |
| child_ops_handle_zap_bar_message_hover | child_ops_handle_zap_bar_message | hand-fixture | match |
| child_ops_handle_zap_bar_message_overlay_guard | child_ops_handle_zap_bar_message | hand-fixture | match |
| child_ops_handle_zap_bar_message_state_guard | child_ops_handle_zap_bar_message | hand-fixture | match |
| child_ops_handle_zap_bar_message_unhover | child_ops_handle_zap_bar_message | hand-fixture | match |
| child_ops_handle_zap_bar_message_unknown_name | child_ops_handle_zap_bar_message | hand-fixture | match |
| child_ops_handle_zap_bar_message_unzap | child_ops_handle_zap_bar_message | hand-fixture | match |
| child_ops_handle_zap_event_both_members | child_ops_handle_zap_event | hand-fixture | match |
| child_ops_handle_zap_event_mousemove | child_ops_handle_zap_event | hand-fixture | match |
| child_ops_handle_zap_event_non_member | child_ops_handle_zap_event | hand-fixture | match |
| child_ops_handle_zap_event_overlay_only | child_ops_handle_zap_event | hand-fixture | match |
| child_ops_handle_zap_event_preventable | child_ops_handle_zap_event | hand-fixture | match |
| child_ops_has_zap_entries_fallback_or | child_ops_has_zap_entries | hand-fixture | match |
| child_ops_has_zap_entries_focus_gate | child_ops_has_zap_entries | hand-fixture | match |
| child_ops_has_zap_entries_focus_ignores_zap | child_ops_has_zap_entries | hand-fixture | match |
| child_ops_has_zap_entries_null_refetch_focus | child_ops_has_zap_entries | hand-fixture | match |
| child_ops_has_zap_entries_null_selectors | child_ops_has_zap_entries | hand-fixture | match |
| child_ops_has_zap_entries_other_mode | child_ops_has_zap_entries | hand-fixture | match |
| child_ops_has_zap_entries_verbatim_rides | child_ops_has_zap_entries | hand-fixture | match |
| child_ops_has_zap_entries_zap_gate | child_ops_has_zap_entries | hand-fixture | match |
| child_ops_has_zap_entries_zap_ignores_focus | child_ops_has_zap_entries | hand-fixture | match |
| child_ops_host_without_port_empty | child_ops_host_without_port | hand-fixture | match |
| child_ops_host_without_port_leading_colon | child_ops_host_without_port | hand-fixture | match |
| child_ops_host_without_port_no_port | child_ops_host_without_port | hand-fixture | match |
| child_ops_host_without_port_null | child_ops_host_without_port | hand-fixture | match |
| child_ops_host_without_port_with_port | child_ops_host_without_port | hand-fixture | match |
| child_ops_is_zap_mode_enabled_case_sensitive | child_ops_is_zap_mode_enabled | hand-fixture | match |
| child_ops_is_zap_mode_enabled_empty_mode | child_ops_is_zap_mode_enabled | hand-fixture | match |
| child_ops_is_zap_mode_enabled_none | child_ops_is_zap_mode_enabled | hand-fixture | match |
| child_ops_is_zap_mode_enabled_picker_shortcircuit | child_ops_is_zap_mode_enabled | hand-fixture | match |
| child_ops_is_zap_mode_enabled_zap_matching | child_ops_is_zap_mode_enabled | hand-fixture | match |
| child_ops_is_zap_mode_enabled_zap_mismatch | child_ops_is_zap_mode_enabled | hand-fixture | match |
| child_ops_is_zap_mode_enabled_zap_no_mode | child_ops_is_zap_mode_enabled | hand-fixture | match |
| child_ops_matching_focus_selectors_all_null | child_ops_matching_focus_selectors | hand-fixture | match |
| child_ops_matching_focus_selectors_empty_list | child_ops_matching_focus_selectors | hand-fixture | match |
| child_ops_matching_focus_selectors_null_data | child_ops_matching_focus_selectors | hand-fixture | match |
| child_ops_matching_focus_selectors_order | child_ops_matching_focus_selectors | hand-fixture | match |
| child_ops_matching_focus_selectors_throw_converges | child_ops_matching_focus_selectors | hand-fixture | match |
| child_ops_on_picker_selection_typical | child_ops_on_picker_selection | hand-fixture | match |
| child_ops_remove_event_listeners_flag_false | child_ops_remove_event_listeners | hand-fixture | match |
| child_ops_remove_event_listeners_flag_true | child_ops_remove_event_listeners | hand-fixture | match |
| child_ops_remove_zap_selector_default_mode | child_ops_remove_zap_selector | hand-fixture | match |
| child_ops_remove_zap_selector_empty_selector | child_ops_remove_zap_selector | hand-fixture | match |
| child_ops_remove_zap_selector_focus | child_ops_remove_zap_selector | hand-fixture | match |
| child_ops_remove_zap_selector_null_domain | child_ops_remove_zap_selector | hand-fixture | match |
| child_ops_send_notify_typical | child_ops_send_notify | hand-fixture | match |
| child_ops_send_notify_with_msg | child_ops_send_notify | hand-fixture | match |
| child_ops_send_to_zap_bar_object | child_ops_send_to_zap_bar | hand-fixture | match |
| child_ops_send_to_zap_bar_string | child_ops_send_to_zap_bar | hand-fixture | match |
| child_ops_send_to_zap_bar_zero_number | child_ops_send_to_zap_bar | hand-fixture | match |
| child_ops_send_zap_bar_update_empty | child_ops_send_zap_bar_update | hand-fixture | match |
| child_ops_send_zap_bar_update_typical | child_ops_send_zap_bar_update | hand-fixture | match |
| child_ops_start_picking_overlay_guard_picker | child_ops_start_picking_overlay | hand-fixture | match |
| child_ops_start_picking_overlay_none_state | child_ops_start_picking_overlay | hand-fixture | match |
| child_ops_start_picking_overlay_zap_state | child_ops_start_picking_overlay | hand-fixture | match |
| child_ops_start_zapping_overlay_case_zap | child_ops_start_zapping_overlay | hand-fixture | match |
| child_ops_start_zapping_overlay_default_mode | child_ops_start_zapping_overlay | hand-fixture | match |
| child_ops_start_zapping_overlay_empty_mode | child_ops_start_zapping_overlay | hand-fixture | match |
| child_ops_start_zapping_overlay_focus_mode | child_ops_start_zapping_overlay | hand-fixture | match |
| child_ops_start_zapping_overlay_guard_zap | child_ops_start_zapping_overlay | hand-fixture | match |
| child_ops_start_zapping_overlay_none_zap | child_ops_start_zapping_overlay | hand-fixture | match |
| child_ops_start_zapping_overlay_picker_state | child_ops_start_zapping_overlay | hand-fixture | match |
| child_ops_temp_hide_zapped_element_empty | child_ops_temp_hide_zapped_element | hand-fixture | match |
| child_ops_temp_hide_zapped_element_full | child_ops_temp_hide_zapped_element | hand-fixture | match |
| child_ops_temp_hide_zapped_element_single | child_ops_temp_hide_zapped_element | hand-fixture | match |
| child_ops_temp_show_zapped_element_accumulate | child_ops_temp_show_zapped_element | hand-fixture | match |
| child_ops_temp_show_zapped_element_empty_selector | child_ops_temp_show_zapped_element | hand-fixture | match |
| child_ops_temp_show_zapped_element_in_list | child_ops_temp_show_zapped_element | hand-fixture | match |
| child_ops_temp_show_zapped_element_typical | child_ops_temp_show_zapped_element | hand-fixture | match |
| child_ops_toggle_zap_mode_diff_mode | child_ops_toggle_zap_mode | hand-fixture | match |
| child_ops_toggle_zap_mode_focus_empty | child_ops_toggle_zap_mode | hand-fixture | match |
| child_ops_toggle_zap_mode_focus_matching | child_ops_toggle_zap_mode | hand-fixture | match |
| child_ops_toggle_zap_mode_none_focus_empty | child_ops_toggle_zap_mode | hand-fixture | match |
| child_ops_toggle_zap_mode_none_focus_matching | child_ops_toggle_zap_mode | hand-fixture | match |
| child_ops_toggle_zap_mode_none_zap | child_ops_toggle_zap_mode | hand-fixture | match |
| child_ops_toggle_zap_mode_picker_guard | child_ops_toggle_zap_mode | hand-fixture | match |
| child_ops_toggle_zap_mode_same_mode | child_ops_toggle_zap_mode | hand-fixture | match |
| child_ops_toggle_zap_mode_same_mode_focus | child_ops_toggle_zap_mode | hand-fixture | match |
| child_ops_toggle_zap_mode_undefined_mode | child_ops_toggle_zap_mode | hand-fixture | match |
| clear_emojis_absent | clear_emojis | hand-fixture | match |
| clear_emojis_extreme | clear_emojis | hand-fixture | match |
| clear_emojis_present | clear_emojis | hand-fixture | match |
| common_utils_browsers_answer_51 | common_utils_browsers | hand-fixture | match |
| common_utils_browsers_answer_u64_max | common_utils_browsers | hand-fixture | match |
| common_utils_browsers_answer_zero | common_utils_browsers | hand-fixture | match |
| common_utils_current_browser_null_answer | common_utils_current_browser | hand-fixture | match |
| common_utils_current_browser_present_62 | common_utils_current_browser | hand-fixture | match |
| common_utils_current_browser_present_u64_max | common_utils_current_browser | hand-fixture | match |
| common_utils_current_browser_present_zero | common_utils_current_browser | hand-fixture | match |
| common_utils_current_operating_system_darwin | common_utils_current_operating_system | hand-fixture | match |
| common_utils_current_operating_system_empty_string | common_utils_current_operating_system | hand-fixture | match |
| common_utils_current_operating_system_linux | common_utils_current_operating_system | hand-fixture | match |
| common_utils_current_operating_system_lowercase_winnt | common_utils_current_operating_system | hand-fixture | match |
| common_utils_current_operating_system_proto_constructor | common_utils_current_operating_system | hand-fixture | match |
| common_utils_current_operating_system_proto_dunder_proto | common_utils_current_operating_system | hand-fixture | match |
| common_utils_current_operating_system_proto_tostring | common_utils_current_operating_system | hand-fixture | match |
| common_utils_current_operating_system_unknown_sunos | common_utils_current_operating_system | hand-fixture | match |
| common_utils_current_operating_system_winnt | common_utils_current_operating_system | hand-fixture | match |
| common_utils_for_each_window_sync_all_closed | common_utils_for_each_window_sync | hand-fixture | match |
| common_utils_for_each_window_sync_all_open | common_utils_for_each_window_sync | hand-fixture | match |
| common_utils_for_each_window_sync_closed_skip | common_utils_for_each_window_sync | hand-fixture | match |
| common_utils_for_each_window_sync_closed_throw_unreachable | common_utils_for_each_window_sync | hand-fixture | match |
| common_utils_for_each_window_sync_empty_list | common_utils_for_each_window_sync | hand-fixture | match |
| common_utils_for_each_window_sync_interleaving | common_utils_for_each_window_sync | hand-fixture | match |
| common_utils_for_each_window_sync_single_window_throw | common_utils_for_each_window_sync | hand-fixture | match |
| common_utils_for_each_window_sync_throw_first_continues | common_utils_for_each_window_sync | hand-fixture | match |
| common_utils_for_each_window_sync_throw_middle | common_utils_for_each_window_sync | hand-fixture | match |
| common_utils_for_each_window_sync_throw_verbatim | common_utils_for_each_window_sync | hand-fixture | match |
| common_utils_for_each_window_sync_two_throws | common_utils_for_each_window_sync | hand-fixture | match |
| common_utils_foreach_window_as_active_fixed_order | common_utils_foreach_window_as_active | hand-fixture | match |
| common_utils_is_active_window_case_variant | common_utils_is_active_window | hand-fixture | match |
| common_utils_is_active_window_empty_string | common_utils_is_active_window | hand-fixture | match |
| common_utils_is_active_window_match_mock_id | common_utils_is_active_window | hand-fixture | match |
| common_utils_is_active_window_other_id | common_utils_is_active_window | hand-fixture | match |
| common_utils_window_is_active_case_variant | common_utils_window_is_active | hand-fixture | match |
| common_utils_window_is_active_match_mock_id | common_utils_window_is_active | hand-fixture | match |
| common_utils_window_is_active_other_id | common_utils_window_is_active | hand-fixture | match |
| compact_mode_add_has_polyfill_observer_empty_targets | compact_mode_add_has_polyfill_observer | hand-fixture | match |
| compact_mode_add_has_polyfill_observer_standard_targets | compact_mode_add_has_polyfill_observer | hand-fixture | match |
| compact_mode_add_mouse_actions_document_edge | compact_mode_add_mouse_actions | hand-fixture | match |
| compact_mode_add_mouse_actions_empty_domain | compact_mode_add_mouse_actions | hand-fixture | match |
| compact_mode_add_mouse_actions_hoverable_single | compact_mode_add_mouse_actions | hand-fixture | match |
| compact_mode_add_mouse_actions_inert_payloads | compact_mode_add_mouse_actions | hand-fixture | match |
| compact_mode_add_mouse_actions_two_hoverables | compact_mode_add_mouse_actions | hand-fixture | match |
| compact_mode_add_mouse_actions_urlbar_pair | compact_mode_add_mouse_actions | hand-fixture | match |
| compact_mode_can_hide_sidebar_pref_false_flag_false | compact_mode_can_hide_sidebar | hand-fixture | match |
| compact_mode_can_hide_sidebar_pref_false_flag_true | compact_mode_can_hide_sidebar | hand-fixture | match |
| compact_mode_can_hide_sidebar_pref_true_flag_false | compact_mode_can_hide_sidebar | hand-fixture | match |
| compact_mode_can_hide_sidebar_pref_true_flag_true | compact_mode_can_hide_sidebar | hand-fixture | match |
| compact_mode_can_hide_toolbar_pref_false_flag_false | compact_mode_can_hide_toolbar | hand-fixture | match |
| compact_mode_can_hide_toolbar_pref_false_flag_true | compact_mode_can_hide_toolbar | hand-fixture | match |
| compact_mode_can_hide_toolbar_pref_true_flag_false | compact_mode_can_hide_toolbar | hand-fixture | match |
| compact_mode_can_hide_toolbar_pref_true_flag_true | compact_mode_can_hide_toolbar | hand-fixture | match |
| compact_mode_clear_all_hover_states_empty_list | compact_mode_clear_all_hover_states | hand-fixture | match |
| compact_mode_clear_all_hover_states_falsy_target | compact_mode_clear_all_hover_states | hand-fixture | match |
| compact_mode_clear_all_hover_states_full_sequence | compact_mode_clear_all_hover_states | hand-fixture | match |
| compact_mode_clear_all_hover_states_hovered_skipped | compact_mode_clear_all_hover_states | hand-fixture | match |
| compact_mode_clear_all_hover_states_missing_attribute | compact_mode_clear_all_hover_states | hand-fixture | match |
| compact_mode_clear_all_hover_states_mixed_order | compact_mode_clear_all_hover_states | hand-fixture | match |
| compact_mode_collapse_tracked_element_empty_id | compact_mode_collapse_tracked_element | hand-fixture | match |
| compact_mode_collapse_tracked_element_guard_missing | compact_mode_collapse_tracked_element | hand-fixture | match |
| compact_mode_collapse_tracked_element_special_id | compact_mode_collapse_tracked_element | hand-fixture | match |
| compact_mode_collapse_tracked_element_tracked | compact_mode_collapse_tracked_element | hand-fixture | match |
| compact_mode_collapse_tracked_element_zero_handle | compact_mode_collapse_tracked_element | hand-fixture | match |
| compact_mode_dispatch_layout_update_event_literal | compact_mode_dispatch_layout_update | hand-fixture | match |
| compact_mode_get_crossed_edge_bottom_edge | compact_mode_get_crossed_edge | hand-fixture | match |
| compact_mode_get_crossed_edge_corner_tie | compact_mode_get_crossed_edge | hand-fixture | match |
| compact_mode_get_crossed_edge_default_distance | compact_mode_get_crossed_edge | hand-fixture | match |
| compact_mode_get_crossed_edge_distance_inclusive | compact_mode_get_crossed_edge | hand-fixture | match |
| compact_mode_get_crossed_edge_inside_none | compact_mode_get_crossed_edge | hand-fixture | match |
| compact_mode_get_crossed_edge_left_edge | compact_mode_get_crossed_edge | hand-fixture | match |
| compact_mode_get_crossed_edge_nan_poisoning | compact_mode_get_crossed_edge | hand-fixture | match |
| compact_mode_get_crossed_edge_right_edge | compact_mode_get_crossed_edge | hand-fixture | match |
| compact_mode_get_crossed_edge_top_edge | compact_mode_get_crossed_edge | hand-fixture | match |
| compact_mode_hide_both_full_sequence | compact_mode_hide_both | hand-fixture | match |
| compact_mode_hide_sidebar_full_sequence | compact_mode_hide_sidebar | hand-fixture | match |
| compact_mode_hide_toolbar_full_sequence | compact_mode_hide_toolbar | hand-fixture | match |
| compact_mode_is_sidebar_potentially_open_all_three_read | compact_mode_is_sidebar_potentially_open | hand-fixture | match |
| compact_mode_is_sidebar_potentially_open_ignore_all_false | compact_mode_is_sidebar_potentially_open | hand-fixture | match |
| compact_mode_is_sidebar_potentially_open_ignore_write_first | compact_mode_is_sidebar_potentially_open | hand-fixture | match |
| compact_mode_is_sidebar_potentially_open_short_circuit_has_hover | compact_mode_is_sidebar_potentially_open | hand-fixture | match |
| compact_mode_is_sidebar_potentially_open_short_circuit_user_show | compact_mode_is_sidebar_potentially_open | hand-fixture | match |
| compact_mode_on_outside_mouse_tracker_exit_other_subject | compact_mode_on_outside_mouse_tracker_exit | hand-fixture | match |
| compact_mode_on_outside_mouse_tracker_exit_window | compact_mode_on_outside_mouse_tracker_exit | hand-fixture | match |
| compact_mode_position_in_bounds_axis_exact_only | compact_mode_position_in_bounds | hand-fixture | match |
| compact_mode_position_in_bounds_defaults | compact_mode_position_in_bounds | hand-fixture | match |
| compact_mode_position_in_bounds_error_band | compact_mode_position_in_bounds | hand-fixture | match |
| compact_mode_position_in_bounds_nan_coordinate | compact_mode_position_in_bounds | hand-fixture | match |
| compact_mode_position_in_bounds_x_strict_boundary | compact_mode_position_in_bounds | hand-fixture | match |
| compact_mode_position_in_bounds_y_inside | compact_mode_position_in_bounds | hand-fixture | match |
| compact_mode_preference_absent | compact_mode_preference | hand-fixture | match |
| compact_mode_preference_case_sensitive | compact_mode_preference | hand-fixture | match |
| compact_mode_preference_empty_string | compact_mode_preference | hand-fixture | match |
| compact_mode_preference_exact_true | compact_mode_preference | hand-fixture | match |
| compact_mode_preference_literal_false | compact_mode_preference | hand-fixture | match |
| compact_mode_should_be_compact_injected_false | compact_mode_should_be_compact | hand-fixture | match |
| compact_mode_should_be_compact_injected_true | compact_mode_should_be_compact | hand-fixture | match |
| compact_mode_sidebar_identity_forward | compact_mode_sidebar | hand-fixture | match |
| compact_mode_sidebar_is_on_right_cache_hit_false | compact_mode_sidebar_is_on_right | hand-fixture | match |
| compact_mode_sidebar_is_on_right_cache_hit_true | compact_mode_sidebar_is_on_right | hand-fixture | match |
| compact_mode_sidebar_is_on_right_cache_miss | compact_mode_sidebar_is_on_right | hand-fixture | match |
| compact_mode_sidebar_is_on_right_miss_false | compact_mode_sidebar_is_on_right | hand-fixture | match |
| compact_mode_toggle_sidebar_attr_literal | compact_mode_toggle_sidebar | hand-fixture | match |
| compact_mode_update_sidebar_is_on_right_fresh | compact_mode_update_sidebar_is_on_right | hand-fixture | match |
| compact_mode_update_sidebar_is_on_right_overwrite | compact_mode_update_sidebar_is_on_right | hand-fixture | match |
| content_handler_child_action_for_event_first_match_shortcircuit | content_handler_child_action_for_event | hand-fixture | match |
| content_handler_child_action_for_event_little_window_third | content_handler_child_action_for_event | hand-fixture | match |
| content_handler_child_action_for_event_no_match_empty_defaults_none | content_handler_child_action_for_event | hand-fixture | match |
| content_handler_child_action_for_event_second_match_two_calls | content_handler_child_action_for_event | hand-fixture | match |
| content_handler_child_action_for_event_table_order_glance_first | content_handler_child_action_for_event | hand-fixture | match |
| content_handler_child_get_target_handles_roundtrip_untouched | content_handler_child_get_target | hand-fixture | match |
| content_handler_child_get_target_null_node_passthrough | content_handler_child_get_target | hand-fixture | match |
| content_handler_child_get_target_opaque_handles_max_zero | content_handler_child_get_target | hand-fixture | match |
| content_handler_child_get_target_opaque_handles_zero_max | content_handler_child_get_target | hand-fixture | match |
| content_handler_child_get_target_rect_fields_preserved | content_handler_child_get_target | hand-fixture | match |
| content_handler_child_get_target_typical_repack_preserves_triple | content_handler_child_get_target | hand-fixture | match |
| content_handler_child_modifiers_match_accel_absent_param_ignored | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_accel_ctrl_hit | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_accel_ctrl_miss | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_accel_in_combination | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_accel_meta_hit | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_accel_uppercase | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_all_four_order_irrelevant | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_dead_guard_empty_pref | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_exact_match_true | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_extra_event_key_false | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_invalid_double_plus | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_invalid_trailing_plus | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_invalid_unknown_name | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_invalid_unknown_token | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_mixed_case_combination | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_set_dedup_combo | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_single_ctrl_false | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_single_ctrl_true | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_trim_lowercase | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_modifiers_match_wanted_false_false | content_handler_child_modifiers_match | hand-fixture | match |
| content_handler_child_on_keydown_case_strict_zero_dispatch | content_handler_child_on_keydown | hand-fixture | match |
| content_handler_child_on_keydown_default_prevented_zero_dispatch | content_handler_child_on_keydown | hand-fixture | match |
| content_handler_child_on_keydown_escape_dispatches_focused_true | content_handler_child_on_keydown | hand-fixture | match |
| content_handler_child_on_keydown_escape_focused_false_rides_verbatim | content_handler_child_on_keydown | hand-fixture | match |
| content_handler_child_on_keydown_other_key_zero_dispatch | content_handler_child_on_keydown | hand-fixture | match |
| content_handler_child_on_mousedown_null_node_falls_back | content_handler_child_on_mousedown | hand-fixture | match |
| content_handler_child_on_mousedown_null_target_early_return_state_written | content_handler_child_on_mousedown | hand-fixture | match |
| content_handler_child_on_mousedown_state_overwritten_repeated_call | content_handler_child_on_mousedown | hand-fixture | match |
| content_handler_child_on_mousedown_typical_state_and_dispatch | content_handler_child_on_mousedown | hand-fixture | match |
| content_handler_child_on_mousedown_zoom_passthrough_scaling | content_handler_child_on_mousedown | hand-fixture | match |
| content_handler_child_send_click_data_both_null_zero_dispatch | content_handler_child_send_click_data | hand-fixture | match |
| content_handler_child_send_click_data_equal_area_strict_keeps_node | content_handler_child_send_click_data | hand-fixture | match |
| content_handler_child_send_click_data_negative_left_top_scaled | content_handler_child_send_click_data | hand-fixture | match |
| content_handler_child_send_click_data_node_area_larger_wins | content_handler_child_send_click_data | hand-fixture | match |
| content_handler_child_send_click_data_null_node_falls_back_to_target | content_handler_child_send_click_data | hand-fixture | match |
| content_handler_child_send_click_data_null_target_early_return | content_handler_child_send_click_data | hand-fixture | match |
| content_handler_child_send_click_data_target_area_larger_wins | content_handler_child_send_click_data | hand-fixture | match |
| content_handler_child_send_click_data_zoom_scales_all_fields | content_handler_child_send_click_data | hand-fixture | match |
| content_handler_child_send_click_data_zoom_zero_yields_zeros | content_handler_child_send_click_data | hand-fixture | match |
| drag_and_drop_landing_supported_empty_platform | drag_and_drop_landing_supported | hand-fixture | match |
| drag_and_drop_landing_supported_macosx_motion_ok | drag_and_drop_landing_supported | hand-fixture | match |
| drag_and_drop_landing_supported_macosx_reduce_motion | drag_and_drop_landing_supported | hand-fixture | match |
| drag_and_drop_landing_supported_near_case | drag_and_drop_landing_supported | hand-fixture | match |
| drag_and_drop_landing_supported_other_platform | drag_and_drop_landing_supported | hand-fixture | match |
| drag_and_drop_target_for_drop_element_forwarded | drag_and_drop_target_for_drop | hand-fixture | match |
| drag_and_drop_target_for_drop_falsy_zero_passes | drag_and_drop_target_for_drop | hand-fixture | match |
| drag_and_drop_target_for_drop_null_fallback | drag_and_drop_target_for_drop | hand-fixture | match |
| drag_and_drop_target_for_drop_seam_answer_wins | drag_and_drop_target_for_drop | hand-fixture | match |
| emoji_list_absent | emoji_list | hand-fixture | match |
| emoji_list_present | emoji_list | hand-fixture | match |
| emoji_list_zero | emoji_list | hand-fixture | match |
| folders_can_drop_absent_element | can_drop_element | oracle | match |
| folders_can_drop_absent_target_quirk | can_drop_element | oracle | match |
| folders_can_drop_folder_allow | can_drop_element | oracle | match |
| folders_can_drop_folder_block | can_drop_element | oracle | match |
| folders_can_drop_tab_allow | can_drop_element | oracle | match |
| folders_depth_absent_owner | depth | hand-fixture | match |
| folders_depth_chain | depth | hand-fixture | match |
| folders_depth_non_zen_break | depth | hand-fixture | match |
| folders_depth_undefined_flag | depth | hand-fixture | match |
| folders_format_boundary_59s | format_relative_time | oracle | match |
| folders_format_boundary_60s | format_relative_time | oracle | match |
| folders_format_day_singular_24h | format_relative_time | oracle | match |
| folders_format_days_5 | format_relative_time | oracle | match |
| folders_format_future_just_now | format_relative_time | oracle | match |
| folders_format_hours_3 | format_relative_time | oracle | match |
| folders_format_just_now_30s | format_relative_time | oracle | match |
| folders_format_minutes_5 | format_relative_time | oracle | match |
| folders_format_months_2 | format_relative_time | oracle | match |
| folders_format_months_no_bound | format_relative_time | oracle | match |
| folders_is_inside_absent_group | is_inside_collapsed_subfolder | hand-fixture | match |
| folders_is_inside_early_true | is_inside_collapsed_subfolder | hand-fixture | match |
| folders_is_inside_full_walk | is_inside_collapsed_subfolder | hand-fixture | match |
| folders_is_inside_split_view_mapping | is_inside_collapsed_subfolder | hand-fixture | match |
| folders_is_inside_target_guard | is_inside_collapsed_subfolder | hand-fixture | match |
| folders_normalize_group_items | normalize_group_items | hand-fixture | match |
| folders_style_cleanup_order | style_cleanup | oracle | match |
| folders_update_icon_auto_collapsed | update_folder_icon | oracle | match |
| folders_update_icon_auto_open | update_folder_icon | oracle | match |
| folders_update_icon_collapsed_active | update_folder_icon | oracle | match |
| folders_update_icon_explicit_state | update_folder_icon | oracle | match |
| folders_update_icon_no_svg | update_folder_icon | oracle | match |
| get_svgurl_basic | get_svgurl | hand-fixture | match |
| get_svgurl_empty | get_svgurl | hand-fixture | match |
| get_svgurl_opaque | get_svgurl | hand-fixture | match |
| github_provider_build_search_options_draft_leg | github_provider_build_search_options | hand-fixture | match |
| github_provider_build_search_options_empty_issues_parens | github_provider_build_search_options | hand-fixture | match |
| github_provider_build_search_options_empty_pr_array | github_provider_build_search_options | hand-fixture | match |
| github_provider_build_search_options_enabled_order | github_provider_build_search_options | hand-fixture | match |
| github_provider_build_search_options_issues_defaults | github_provider_build_search_options | hand-fixture | match |
| github_provider_build_search_options_pr_json_api_or_join | github_provider_build_search_options | hand-fixture | match |
| github_provider_build_search_options_pr_one_param | github_provider_build_search_options | hand-fixture | match |
| github_provider_build_search_options_repo_excludes | github_provider_build_search_options | hand-fixture | match |
| github_provider_build_search_options_type_ternary_order | github_provider_build_search_options | hand-fixture | match |
| github_provider_fetch_items_repeated_stable | github_provider_fetch_items | hand-fixture | match |
| github_provider_fetch_items_single_err | github_provider_fetch_items | hand-fixture | match |
| github_provider_fetch_items_sweep_no_side_effects | github_provider_fetch_items | hand-fixture | match |
| github_provider_options_boundary_one_disabled | github_provider_options | hand-fixture | match |
| github_provider_options_boundary_two_enabled | github_provider_options | hand-fixture | match |
| github_provider_options_checked_legs | github_provider_options | hand-fixture | match |
| github_provider_options_empty_union_note_only | github_provider_options | hand-fixture | match |
| github_provider_options_entry_shapes | github_provider_options | hand-fixture | match |
| github_provider_options_hidden_issues | github_provider_options | hand-fixture | match |
| github_provider_options_hidden_other | github_provider_options | hand-fixture | match |
| github_provider_options_hidden_pr | github_provider_options | hand-fixture | match |
| github_provider_options_nullish_defaults | github_provider_options | hand-fixture | match |
| github_provider_options_toplevel_order | github_provider_options | hand-fixture | match |
| github_provider_options_union_order | github_provider_options | hand-fixture | match |
| lazy_getter_app_content_found | lazy_getter_app_content | hand-fixture | match |
| lazy_getter_app_content_missing | lazy_getter_app_content | hand-fixture | match |
| lazy_getter_toast_container_found | lazy_getter_toast_container | hand-fixture | match |
| lazy_getter_toast_container_missing | lazy_getter_toast_container | hand-fixture | match |
| library_ops_restore_is_next | library_ops_restore_window_buttons | hand-fixture | match |
| library_ops_restore_is_null | library_ops_restore_window_buttons | hand-fixture | match |
| library_ops_restore_no_adopted | library_ops_restore_window_buttons | hand-fixture | match |
| library_ops_stop_swipe_left | library_ops_stop_swipe | hand-fixture | match |
| library_ops_stop_swipe_negative | library_ops_stop_swipe | hand-fixture | match |
| library_ops_stop_swipe_right | library_ops_stop_swipe | hand-fixture | match |
| library_ops_tell_empty_children | library_ops_tell_section | hand-fixture | match |
| library_ops_tell_match | library_ops_tell_section | hand-fixture | match |
| library_ops_tell_mismatch | library_ops_tell_section | hand-fixture | match |
| library_ops_tell_none_silent | library_ops_tell_section | hand-fixture | match |
| library_ops_update_hide_flip | library_ops_update_mounted_sections | hand-fixture | match |
| library_ops_update_no_change | library_ops_update_mounted_sections | hand-fixture | match |
| library_ops_update_show_flip | library_ops_update_mounted_sections | hand-fixture | match |
| library_ops_update_skip_empty | library_ops_update_mounted_sections | hand-fixture | match |
| library_utils_blocked_text_null_verdict | utils_blocked_text | hand-fixture | match |
| library_utils_blocked_text_order | utils_blocked_text | hand-fixture | match |
| library_utils_blocked_text_unwanted | utils_blocked_text | hand-fixture | match |
| library_utils_can_draw_thumbnail_png | utils_can_draw_thumbnail | hand-fixture | match |
| library_utils_can_draw_thumbnail_svg | utils_can_draw_thumbnail | hand-fixture | match |
| library_utils_can_retry_blocked | utils_can_retry | hand-fixture | match |
| library_utils_can_retry_not_stopped | utils_can_retry | hand-fixture | match |
| library_utils_can_retry_presence | utils_can_retry | hand-fixture | match |
| library_utils_content_type_of_no_ext | utils_content_type_of | hand-fixture | match |
| library_utils_content_type_of_pdf | utils_content_type_of | hand-fixture | match |
| library_utils_download_string_args | utils_download_string | hand-fixture | match |
| library_utils_download_string_no_args | utils_download_string | hand-fixture | match |
| library_utils_extension_of_backslash | utils_extension_of | hand-fixture | match |
| library_utils_extension_of_dotfile | utils_extension_of | hand-fixture | match |
| library_utils_file_group_of_documents | utils_file_group_of | hand-fixture | match |
| library_utils_file_group_of_kind_beats_group | utils_file_group_of | hand-fixture | match |
| library_utils_is_blocked_because | utils_is_blocked | hand-fixture | match |
| library_utils_is_blocked_error_null | utils_is_blocked | hand-fixture | match |
| library_utils_is_library_copy_method_true | utils_is_library_copy | hand-fixture | match |
| library_utils_is_library_copy_null_target | utils_is_library_copy | hand-fixture | match |
| library_utils_join_all_empty | utils_join_download_status | hand-fixture | match |
| library_utils_join_filter_fold | utils_join_download_status | hand-fixture | match |
| library_utils_join_single_part | utils_join_download_status | hand-fixture | match |
| library_utils_media_kind_of_fallback | utils_media_kind_of | hand-fixture | match |
| library_utils_media_kind_of_image_before_video | utils_media_kind_of | hand-fixture | match |
| library_utils_speed_text_normal | utils_speed_text | hand-fixture | match |
| library_utils_speed_text_stopped | utils_speed_text | hand-fixture | match |
| library_utils_speed_text_zero | utils_speed_text | hand-fixture | match |
| library_utils_transfer_text_no_progress_nospeed | utils_transfer_text | hand-fixture | match |
| library_utils_transfer_text_no_progress_speed | utils_transfer_text | hand-fixture | match |
| library_utils_transfer_text_progress_same_unit | utils_transfer_text | hand-fixture | match |
| library_utils_transfer_text_progress_split_unit | utils_transfer_text | hand-fixture | match |
| little_window_base_window_answer | little_window_base_window | hand-fixture | match |
| little_window_base_window_opaque | little_window_base_window | hand-fixture | match |
| little_window_failure_text_blocked_leg | little_window_failure_text | hand-fixture | match |
| little_window_failure_text_canceled | little_window_failure_text | hand-fixture | match |
| little_window_failure_text_failed | little_window_failure_text | hand-fixture | match |
| little_window_failure_text_parental | little_window_failure_text | hand-fixture | match |
| little_window_is_urlbar_only_false | little_window_is_urlbar_only | hand-fixture | match |
| little_window_is_urlbar_only_true | little_window_is_urlbar_only | hand-fixture | match |
| little_window_on_view_close_single_delegation | little_window_on_view_close | hand-fixture | match |
| little_window_position_at_center_basic | little_window_position_at_center | hand-fixture | match |
| little_window_position_at_center_half_up | little_window_position_at_center | hand-fixture | match |
| little_window_position_at_center_negative_half_quirk | little_window_position_at_center | hand-fixture | match |
| little_window_position_at_center_null_screen | little_window_position_at_center | hand-fixture | match |
| little_window_remember_half_up_asymmetry | little_window_remember_window_size | hand-fixture | match |
| little_window_remember_two_writes_order | little_window_remember_window_size | hand-fixture | match |
| little_window_remember_zero_edges | little_window_remember_window_size | hand-fixture | match |
| little_window_shorten_space_name_empty_units | little_window_shorten_space_name | hand-fixture | match |
| little_window_shorten_space_name_passthrough_16 | little_window_shorten_space_name | hand-fixture | match |
| little_window_shorten_space_name_truncate_17 | little_window_shorten_space_name | hand-fixture | match |
| little_window_shorten_space_name_truncate_20 | little_window_shorten_space_name | hand-fixture | match |
| little_window_stored_clamp_up | little_window_stored | hand-fixture | match |
| little_window_stored_fallback_non_numeric | little_window_stored | hand-fixture | match |
| little_window_stored_prefix_quirk | little_window_stored | hand-fixture | match |
| little_window_stored_verbatim | little_window_stored | hand-fixture | match |
| little_window_user_context_id_extreme | little_window_user_context_id | hand-fixture | match |
| little_window_user_context_id_fractional | little_window_user_context_id | hand-fixture | match |
| little_window_user_context_id_zero | little_window_user_context_id | hand-fixture | match |
| little_window_window_size_above_min | little_window_window_size | hand-fixture | match |
| little_window_window_size_both_missing | little_window_window_size | hand-fixture | match |
| little_window_window_size_clamp_up | little_window_window_size | hand-fixture | match |
| little_window_window_size_width_first | little_window_window_size | hand-fixture | match |
| live_folder_click_case_variant_silent | live_folder_on_action_button_click | hand-fixture | match |
| live_folder_click_exact_case_dispatches | live_folder_on_action_button_click | hand-fixture | match |
| live_folder_click_null_id_silent | live_folder_on_action_button_click | hand-fixture | match |
| live_folder_click_repeated_exact_double | live_folder_on_action_button_click | hand-fixture | match |
| live_folder_click_space_prefix_silent | live_folder_on_action_button_click | hand-fixture | match |
| live_folder_click_space_suffix_silent | live_folder_on_action_button_click | hand-fixture | match |
| live_folder_click_superstring_silent | live_folder_on_action_button_click | hand-fixture | match |
| live_folder_fetch_base_stub_always_null | live_folder_fetch_live_folder | hand-fixture | match |
| live_folder_fetch_err_leg_untouched | live_folder_fetch_live_folder | hand-fixture | match |
| live_folder_fetch_error_unobservable | live_folder_fetch_live_folder | hand-fixture | match |
| live_folder_fetch_folder_identity_dispatch | live_folder_fetch_live_folder | hand-fixture | match |
| live_folder_fetch_now_ms_verbatim | live_folder_fetch_live_folder | hand-fixture | match |
| live_folder_fetch_ok_full_sequence | live_folder_fetch_live_folder | hand-fixture | match |
| live_folder_fetch_ok_seam_counts | live_folder_fetch_live_folder | hand-fixture | match |
| live_folder_fetch_second_call_reruns | live_folder_fetch_live_folder | hand-fixture | match |
| live_folder_fetch_state_before_save | live_folder_fetch_live_folder | hand-fixture | match |
| live_folder_normalize_bogus_null | live_folder_normalize_and_validate_encoding_label | hand-fixture | match |
| live_folder_normalize_empty_label_null | live_folder_normalize_and_validate_encoding_label | hand-fixture | match |
| live_folder_normalize_empty_seam_result_verbatim | live_folder_normalize_and_validate_encoding_label | hand-fixture | match |
| live_folder_normalize_mixed_terminators_null | live_folder_normalize_and_validate_encoding_label | hand-fixture | match |
| live_folder_normalize_trimmed_before_seam | live_folder_normalize_and_validate_encoding_label | hand-fixture | match |
| live_folder_normalize_valid_label | live_folder_normalize_and_validate_encoding_label | hand-fixture | match |
| live_folder_normalize_whitespace_only_null | live_folder_normalize_and_validate_encoding_label | hand-fixture | match |
| live_folder_refresh_null_result_still_arms | live_folder_refresh | hand-fixture | match |
| live_folder_refresh_repeated_double | live_folder_refresh | hand-fixture | match |
| live_folder_refresh_repeated_triple_none | live_folder_refresh | hand-fixture | match |
| live_folder_refresh_some_result_order | live_folder_refresh | hand-fixture | match |
| live_folder_refresh_total_domain_silent | live_folder_refresh | hand-fixture | match |
| live_folder_request_save_many_delegations | live_folder_request_save | hand-fixture | match |
| live_folder_request_save_repeated_quintuple | live_folder_request_save | hand-fixture | match |
| live_folder_request_save_single_delegation | live_folder_request_save | hand-fixture | match |
| live_folder_sniff_8kb_scan_boundary | live_folder_sniff_charset | hand-fixture | match |
| live_folder_sniff_empty_bytes_default | live_folder_sniff_charset | hand-fixture | match |
| live_folder_sniff_header_empty_default | live_folder_sniff_charset | hand-fixture | match |
| live_folder_sniff_header_invalid_default | live_folder_sniff_charset | hand-fixture | match |
| live_folder_sniff_header_valid | live_folder_sniff_charset | hand-fixture | match |
| live_folder_sniff_header_weird_gated | live_folder_sniff_charset | hand-fixture | match |
| live_folder_sniff_http_equiv_form | live_folder_sniff_charset | hand-fixture | match |
| live_folder_sniff_meta_bogus_falls_to_header | live_folder_sniff_charset | hand-fixture | match |
| live_folder_sniff_meta_charset_quoted | live_folder_sniff_charset | hand-fixture | match |
| live_folder_sniff_meta_charset_unquoted | live_folder_sniff_charset | hand-fixture | match |
| live_folder_sniff_meta_priority_over_header | live_folder_sniff_charset | hand-fixture | match |
| live_folder_sniff_meta_uppercase_verbatim | live_folder_sniff_charset | hand-fixture | match |
| live_folder_sniff_short_bom_falls_through | live_folder_sniff_charset | hand-fixture | match |
| live_folder_sniff_utf16be_bom | live_folder_sniff_charset | hand-fixture | match |
| live_folder_sniff_utf16le_bom | live_folder_sniff_charset | hand-fixture | match |
| live_folder_sniff_utf8_bom_wins_over_header | live_folder_sniff_charset | hand-fixture | match |
| live_folder_stop_mixed_sequence | live_folder_stop | hand-fixture | match |
| live_folder_stop_none_task_gated_silent | live_folder_stop | hand-fixture | match |
| live_folder_stop_repeated_none_quintuple | live_folder_stop | hand-fixture | match |
| live_folder_stop_repeated_some_triple | live_folder_stop | hand-fixture | match |
| live_folder_stop_some_task_disarms_once | live_folder_stop | hand-fixture | match |
| manager_accessors_can_close_glance_animating_blocks | manager_accessors_can_close_glance | hand-fixture | match |
| manager_accessors_can_close_glance_animating_on_tab_close | manager_accessors_can_close_glance | hand-fixture | match |
| manager_accessors_can_close_glance_animating_open_blocks | manager_accessors_can_close_glance | hand-fixture | match |
| manager_accessors_can_close_glance_clear | manager_accessors_can_close_glance | hand-fixture | match |
| manager_accessors_can_close_glance_during_opening | manager_accessors_can_close_glance | hand-fixture | match |
| manager_accessors_can_close_glance_no_browser | manager_accessors_can_close_glance | hand-fixture | match |
| manager_accessors_check_permit_unload_denied | manager_accessors_check_permit_unload | hand-fixture | match |
| manager_accessors_check_permit_unload_permitted | manager_accessors_check_permit_unload | hand-fixture | match |
| manager_accessors_clear_container_styles_inset_10px | manager_accessors_clear_container_styles | hand-fixture | match |
| manager_accessors_clear_container_styles_inset_empty | manager_accessors_clear_container_styles | hand-fixture | match |
| manager_accessors_current_browser_absent | manager_accessors_current_browser | hand-fixture | match |
| manager_accessors_current_browser_present | manager_accessors_current_browser | hand-fixture | match |
| manager_accessors_current_parent_tab_absent | manager_accessors_current_parent_tab | hand-fixture | match |
| manager_accessors_current_parent_tab_present | manager_accessors_current_parent_tab | hand-fixture | match |
| manager_accessors_current_tab_absent | manager_accessors_current_tab | hand-fixture | match |
| manager_accessors_current_tab_present | manager_accessors_current_tab | hand-fixture | match |
| manager_accessors_detached_browser_absent | manager_accessors_detached_browser | hand-fixture | match |
| manager_accessors_detached_browser_present | manager_accessors_detached_browser | hand-fixture | match |
| manager_accessors_get_focused_tab_absent_entry | manager_accessors_get_focused_tab | hand-fixture | match |
| manager_accessors_get_focused_tab_negative_dir | manager_accessors_get_focused_tab | hand-fixture | match |
| manager_accessors_get_focused_tab_positive_dir | manager_accessors_get_focused_tab | hand-fixture | match |
| manager_accessors_get_focused_tab_zero_dir | manager_accessors_get_focused_tab | hand-fixture | match |
| manager_accessors_get_tab_or_glance_child_glance_absent | manager_accessors_get_tab_or_glance_child | hand-fixture | match |
| manager_accessors_get_tab_or_glance_child_glance_wins | manager_accessors_get_tab_or_glance_child | hand-fixture | match |
| manager_accessors_get_tab_or_glance_child_tab_absent | manager_accessors_get_tab_or_glance_child | hand-fixture | match |
| manager_accessors_handle_main_command_set_close_detached | manager_accessors_handle_main_command_set | hand-fixture | match |
| manager_accessors_handle_main_command_set_close_glance | manager_accessors_handle_main_command_set | hand-fixture | match |
| manager_accessors_handle_main_command_set_split | manager_accessors_handle_main_command_set | hand-fixture | match |
| manager_accessors_handle_main_command_set_unknown_id | manager_accessors_handle_main_command_set | hand-fixture | match |
| manager_accessors_is_glance_enabled_for_search_disabled | manager_accessors_is_glance_enabled_for_search | hand-fixture | match |
| manager_accessors_is_glance_enabled_for_search_enabled | manager_accessors_is_glance_enabled_for_search | hand-fixture | match |
| manager_accessors_is_valid_glance_url_empty | manager_accessors_is_valid_glance_url | hand-fixture | match |
| manager_accessors_is_valid_glance_url_file | manager_accessors_is_valid_glance_url | hand-fixture | match |
| manager_accessors_is_valid_glance_url_ftp | manager_accessors_is_valid_glance_url | hand-fixture | match |
| manager_accessors_is_valid_glance_url_http | manager_accessors_is_valid_glance_url | hand-fixture | match |
| manager_accessors_is_valid_glance_url_https | manager_accessors_is_valid_glance_url | hand-fixture | match |
| manager_accessors_last_link_click_data_initial | manager_accessors_last_link_click_data | hand-fixture | match |
| manager_accessors_last_link_click_data_injected | manager_accessors_last_link_click_data | hand-fixture | match |
| manager_accessors_remove_parent_background_guard_off | manager_accessors_remove_parent_background | hand-fixture | match |
| manager_accessors_remove_parent_background_guard_on | manager_accessors_remove_parent_background | hand-fixture | match |
| manager_accessors_store_original_position_miss_throws | manager_accessors_store_original_position | hand-fixture | match |
| manager_accessors_store_original_position_write | manager_accessors_store_original_position | hand-fixture | match |
| manager_easing_ease_out_cubic_t_half | manager_easing_ease_out_cubic | hand-fixture | match |
| manager_easing_ease_out_cubic_t_one | manager_easing_ease_out_cubic | hand-fixture | match |
| manager_easing_ease_out_cubic_t_quarter | manager_easing_ease_out_cubic | hand-fixture | match |
| manager_easing_ease_out_cubic_t_three_quarters | manager_easing_ease_out_cubic | hand-fixture | match |
| manager_easing_ease_out_cubic_t_zero | manager_easing_ease_out_cubic | hand-fixture | match |
| manager_easing_spring_ease_empty_spring | manager_easing_spring_ease | hand-fixture | match |
| manager_easing_spring_ease_midpoint | manager_easing_spring_ease | hand-fixture | match |
| manager_easing_spring_ease_nan_x | manager_easing_spring_ease | hand-fixture | match |
| manager_easing_spring_ease_negative_half_edge | manager_easing_spring_ease | hand-fixture | match |
| manager_easing_spring_ease_negative_x | manager_easing_spring_ease | hand-fixture | match |
| manager_easing_spring_ease_out_of_range | manager_easing_spring_ease | hand-fixture | match |
| manager_easing_spring_ease_rounds_down | manager_easing_spring_ease | hand-fixture | match |
| manager_easing_spring_ease_single_sample | manager_easing_spring_ease | hand-fixture | match |
| manager_easing_spring_ease_x_one | manager_easing_spring_ease | hand-fixture | match |
| manager_easing_spring_ease_x_zero | manager_easing_spring_ease | hand-fixture | match |
| manager_getters_all_pinned_containers_all_missing_fallback | manager_getters_all_pinned_containers | hand-fixture | match |
| manager_getters_all_pinned_containers_both_present | manager_getters_all_pinned_containers | hand-fixture | match |
| manager_getters_all_pinned_containers_element_absent_skips_container | manager_getters_all_pinned_containers | hand-fixture | match |
| manager_getters_all_pinned_containers_empty_workspaces_null_fallback | manager_getters_all_pinned_containers | hand-fixture | match |
| manager_getters_all_used_browsers_initialized_empty | manager_getters_all_used_browsers | hand-fixture | match |
| manager_getters_all_used_browsers_source_order_preserved | manager_getters_all_used_browsers | hand-fixture | match |
| manager_getters_all_used_browsers_truthy_filter_order | manager_getters_all_used_browsers | hand-fixture | match |
| manager_getters_all_used_browsers_uninitialized_identity | manager_getters_all_used_browsers | hand-fixture | match |
| manager_getters_begin_session_restore_fragments_fresh_map | manager_getters_begin_session_restore_fragments | hand-fixture | match |
| manager_getters_can_collect_session_restore_fragments_both_good | manager_getters_can_collect_session_restore_fragments | hand-fixture | match |
| manager_getters_can_collect_session_restore_fragments_container_absent | manager_getters_can_collect_session_restore_fragments | hand-fixture | match |
| manager_getters_can_collect_session_restore_fragments_strip_uninitialized | manager_getters_can_collect_session_restore_fragments | hand-fixture | match |
| manager_getters_cancel_swipe_animation_cache_hit | manager_getters_cancel_swipe_animation | hand-fixture | match |
| manager_getters_cancel_swipe_animation_cache_miss | manager_getters_cancel_swipe_animation | hand-fixture | match |
| manager_getters_change_to_empty_tab_empty_absent | manager_getters_change_to_empty_tab | hand-fixture | match |
| manager_getters_change_to_empty_tab_empty_present | manager_getters_change_to_empty_tab | hand-fixture | match |
| manager_getters_change_workspace_enabled_happy_path | manager_getters_change_workspace | hand-fixture | match |
| manager_getters_change_workspace_from_command_line_double_null_gate | manager_getters_change_workspace_from_command_line | hand-fixture | match |
| manager_getters_change_workspace_from_command_line_early_equals_active_no_call | manager_getters_change_workspace_from_command_line | hand-fixture | match |
| manager_getters_change_workspace_from_command_line_moved_early_always_change | manager_getters_change_workspace_from_command_line | hand-fixture | match |
| manager_getters_change_workspace_from_command_line_re_resolve_equals_active_no_call | manager_getters_change_workspace_from_command_line | hand-fixture | match |
| manager_getters_change_workspace_from_command_line_re_resolve_with_id | manager_getters_change_workspace_from_command_line | hand-fixture | match |
| manager_getters_change_workspace_gate_disabled_passthrough | manager_getters_change_workspace | hand-fixture | match |
| manager_getters_change_workspace_null_workspace_logs_null_uuid | manager_getters_change_workspace | hand-fixture | match |
| manager_getters_change_workspace_perform_rejection_skips_update | manager_getters_change_workspace | hand-fixture | match |
| manager_getters_change_workspace_shortcut_clamp_tail | manager_getters_change_workspace_shortcut | hand-fixture | match |
| manager_getters_change_workspace_shortcut_disable_wrap_forces_clamp | manager_getters_change_workspace_shortcut | hand-fixture | match |
| manager_getters_change_workspace_shortcut_empty_list_null | manager_getters_change_workspace_shortcut | hand-fixture | match |
| manager_getters_change_workspace_shortcut_ghost_active_index_minus_one | manager_getters_change_workspace_shortcut | hand-fixture | match |
| manager_getters_change_workspace_shortcut_negative_wrap_stays_negative | manager_getters_change_workspace_shortcut | hand-fixture | match |
| manager_getters_change_workspace_shortcut_wrap_forward | manager_getters_change_workspace_shortcut | hand-fixture | match |
| manager_getters_change_workspace_update_rejection_logs_error | manager_getters_change_workspace | hand-fixture | match |
| manager_getters_change_workspace_variadic_args_pass_through | manager_getters_change_workspace | hand-fixture | match |
| manager_getters_change_workspace_with_id_hit_no_args | manager_getters_change_workspace_with_id | hand-fixture | match |
| manager_getters_change_workspace_with_id_hit_with_args | manager_getters_change_workspace_with_id | hand-fixture | match |
| manager_getters_change_workspace_with_id_miss_pass_through | manager_getters_change_workspace_with_id | hand-fixture | match |
| manager_getters_context_share_workspace_empty_string_falls_back | manager_getters_context_share_workspace | hand-fixture | match |
| manager_getters_context_share_workspace_menu_id_wins | manager_getters_context_share_workspace | hand-fixture | match |
| manager_getters_context_share_workspace_none_falls_back_to_active | manager_getters_context_share_workspace | hand-fixture | match |
| manager_getters_context_share_workspace_zero_string_truthy_wins | manager_getters_context_share_workspace | hand-fixture | match |
| manager_getters_create_workspace_element_active_match | manager_getters_create_workspace_element | hand-fixture | match |
| manager_getters_create_workspace_element_active_mismatch | manager_getters_create_workspace_element | hand-fixture | match |
| manager_getters_create_workspace_element_active_null | manager_getters_create_workspace_element | hand-fixture | match |
| manager_getters_create_workspace_element_empty_string_match | manager_getters_create_workspace_element | hand-fixture | match |
| manager_getters_create_workspace_tabs_section_active_match_with_tabs | manager_getters_create_workspace_tabs_section | hand-fixture | match |
| manager_getters_create_workspace_tabs_section_active_mismatch | manager_getters_create_workspace_tabs_section | hand-fixture | match |
| manager_getters_create_workspace_tabs_section_active_null | manager_getters_create_workspace_tabs_section | hand-fixture | match |
| manager_getters_create_workspace_tabs_section_tabs_null_default | manager_getters_create_workspace_tabs_section | hand-fixture | match |
| manager_getters_current_window_is_syncing_all_good | manager_getters_current_window_is_syncing | hand-fixture | match |
| manager_getters_current_window_is_syncing_flag_case_strict | manager_getters_current_window_is_syncing | hand-fixture | match |
| manager_getters_current_window_is_syncing_flag_unsynced | manager_getters_current_window_is_syncing | hand-fixture | match |
| manager_getters_current_window_is_syncing_private | manager_getters_current_window_is_syncing | hand-fixture | match |
| manager_getters_current_window_is_syncing_unsynced_attr | manager_getters_current_window_is_syncing | hand-fixture | match |
| manager_getters_delete_workspace_owned_tabs_empty_input_unconditional_call | manager_getters_delete_workspace_owned_tabs | hand-fixture | match |
| manager_getters_delete_workspace_owned_tabs_empty_tab_with_group_kept | manager_getters_delete_workspace_owned_tabs | hand-fixture | match |
| manager_getters_delete_workspace_owned_tabs_empty_tab_without_group_excluded | manager_getters_delete_workspace_owned_tabs | hand-fixture | match |
| manager_getters_delete_workspace_owned_tabs_essential_skips_empty_read | manager_getters_delete_workspace_owned_tabs | hand-fixture | match |
| manager_getters_delete_workspace_owned_tabs_iteration_order_pinned | manager_getters_delete_workspace_owned_tabs | hand-fixture | match |
| manager_getters_delete_workspace_owned_tabs_keeps_regular_tab | manager_getters_delete_workspace_owned_tabs | hand-fixture | match |
| manager_getters_delete_workspace_owned_tabs_missing_attribute_never_matches | manager_getters_delete_workspace_owned_tabs | hand-fixture | match |
| manager_getters_delete_workspace_owned_tabs_workspace_mismatch_skips_attribute_reads | manager_getters_delete_workspace_owned_tabs | hand-fixture | match |
| manager_getters_find_tab_to_blur_absent_tab_with_empty | manager_getters_find_tab_to_blur | hand-fixture | match |
| manager_getters_find_tab_to_blur_absent_tab_without_empty | manager_getters_find_tab_to_blur | hand-fixture | match |
| manager_getters_find_tab_to_blur_should_change_false | manager_getters_find_tab_to_blur | hand-fixture | match |
| manager_getters_find_tab_to_blur_should_change_false_no_empty | manager_getters_find_tab_to_blur | hand-fixture | match |
| manager_getters_find_tab_to_blur_tab_in_tabs | manager_getters_find_tab_to_blur | hand-fixture | match |
| manager_getters_find_tab_to_blur_tab_not_in_tabs | manager_getters_find_tab_to_blur | hand-fixture | match |
| manager_getters_finish_switch_animations_empty | manager_getters_finish_switch_animations | hand-fixture | match |
| manager_getters_finish_switch_animations_two | manager_getters_finish_switch_animations | hand-fixture | match |
| manager_getters_fix_ctrl_tab_behavior_order | manager_getters_fix_ctrl_tab_behavior | hand-fixture | match |
| manager_getters_fix_indicators_names_element_absent | manager_getters_fix_indicators_names | hand-fixture | match |
| manager_getters_fix_indicators_names_empty_workspaces | manager_getters_fix_indicators_names | hand-fixture | match |
| manager_getters_fix_indicators_names_indicator_absent | manager_getters_fix_indicators_names | hand-fixture | match |
| manager_getters_fix_indicators_names_with_indicator | manager_getters_fix_indicators_names | hand-fixture | match |
| manager_getters_fix_tab_positions_container_gate_absent_silent | manager_getters_fix_tab_positions | hand-fixture | match |
| manager_getters_fix_tab_positions_container_gate_fires_invalidate | manager_getters_fix_tab_positions | hand-fixture | match |
| manager_getters_fix_tab_positions_empty_tab_skips_ppos | manager_getters_fix_tab_positions | hand-fixture | match |
| manager_getters_fix_tab_positions_group_interleave_before_tab | manager_getters_fix_tab_positions | hand-fixture | match |
| manager_getters_fix_tab_positions_index_always_assigned | manager_getters_fix_tab_positions | hand-fixture | match |
| manager_getters_fix_tab_positions_multi_tab_mixed_order | manager_getters_fix_tab_positions | hand-fixture | match |
| manager_getters_get_active_workspace_cache_hit | manager_getters_get_active_workspace | hand-fixture | match |
| manager_getters_get_active_workspace_cache_null | manager_getters_get_active_workspace | hand-fixture | match |
| manager_getters_get_context_id_if_needed_addon_gate_defined_uc_skips | manager_getters_get_context_id_if_needed | hand-fixture | match |
| manager_getters_get_context_id_if_needed_addon_gate_null_uc | manager_getters_get_context_id_if_needed | hand-fixture | match |
| manager_getters_get_context_id_if_needed_disabled_gate_passthrough | manager_getters_get_context_id_if_needed | hand-fixture | match |
| manager_getters_get_context_id_if_needed_force_none_active_folds_different | manager_getters_get_context_id_if_needed | hand-fixture | match |
| manager_getters_get_context_id_if_needed_force_two_matches_skip | manager_getters_get_context_id_if_needed | hand-fixture | match |
| manager_getters_get_context_id_if_needed_force_unique_but_equal_active | manager_getters_get_context_id_if_needed | hand-fixture | match |
| manager_getters_get_context_id_if_needed_force_unique_match_differs | manager_getters_get_context_id_if_needed | hand-fixture | match |
| manager_getters_get_context_id_if_needed_force_zero_matches_skip | manager_getters_get_context_id_if_needed | hand-fixture | match |
| manager_getters_get_context_id_if_needed_from_external_skips_both | manager_getters_get_context_id_if_needed | hand-fixture | match |
| manager_getters_get_context_id_if_needed_third_gate_equal_active | manager_getters_get_context_id_if_needed | hand-fixture | match |
| manager_getters_get_context_id_if_needed_third_gate_nullish_active_differs | manager_getters_get_context_id_if_needed | hand-fixture | match |
| manager_getters_get_current_essentials_container_full_chain | manager_getters_get_current_essentials_container | hand-fixture | match |
| manager_getters_get_current_essentials_container_null_container | manager_getters_get_current_essentials_container | hand-fixture | match |
| manager_getters_get_current_space_container_id_cache_miss | manager_getters_get_current_space_container_id | hand-fixture | match |
| manager_getters_get_current_space_container_id_field_miss | manager_getters_get_current_space_container_id | hand-fixture | match |
| manager_getters_get_current_space_container_id_full_chain | manager_getters_get_current_space_container_id | hand-fixture | match |
| manager_getters_get_folder_root_group_hop | manager_getters_get_folder_root | hand-fixture | match |
| manager_getters_get_folder_root_nested_chain | manager_getters_get_folder_root | hand-fixture | match |
| manager_getters_get_folder_root_no_group | manager_getters_get_folder_root | hand-fixture | match |
| manager_getters_get_session_restore_fragment_hit | manager_getters_get_session_restore_fragment | hand-fixture | match |
| manager_getters_get_session_restore_fragment_miss | manager_getters_get_session_restore_fragment | hand-fixture | match |
| manager_getters_get_workspace_from_id_case_strict | manager_getters_get_workspace_from_id | hand-fixture | match |
| manager_getters_get_workspace_from_id_catch_leg | manager_getters_get_workspace_from_id | hand-fixture | match |
| manager_getters_get_workspace_from_id_match | manager_getters_get_workspace_from_id | hand-fixture | match |
| manager_getters_get_workspace_from_id_no_match | manager_getters_get_workspace_from_id | hand-fixture | match |
| manager_getters_get_workspace_icon_empty_name_no_icon | manager_getters_get_workspace_icon | hand-fixture | match |
| manager_getters_get_workspace_icon_grapheme_leg | manager_getters_get_workspace_icon | hand-fixture | match |
| manager_getters_get_workspace_icon_has_icon | manager_getters_get_workspace_icon | hand-fixture | match |
| manager_getters_get_workspace_icon_thrown_grapheme_leg | manager_getters_get_workspace_icon | hand-fixture | match |
| manager_getters_get_workspaces_cache_copy | manager_getters_get_workspaces | hand-fixture | match |
| manager_getters_get_workspaces_for_session_store_augmented | manager_getters_get_workspaces_for_session_store | hand-fixture | match |
| manager_getters_get_workspaces_for_session_store_element_absent | manager_getters_get_workspaces_for_session_store | hand-fixture | match |
| manager_getters_get_workspaces_for_session_store_empty_cache | manager_getters_get_workspaces_for_session_store | hand-fixture | match |
| manager_getters_get_workspaces_lie_to_me | manager_getters_get_workspaces | hand-fixture | match |
| manager_getters_handle_initial_tab_disabled_guard_early_return | manager_getters_handle_initial_tab | hand-fixture | match |
| manager_getters_handle_initial_tab_empty_leg_marks | manager_getters_handle_initial_tab | hand-fixture | match |
| manager_getters_handle_initial_tab_nonempty_leg_stores_false | manager_getters_handle_initial_tab | hand-fixture | match |
| manager_getters_handle_initial_tab_testing_guard_early_return | manager_getters_handle_initial_tab | hand-fixture | match |
| manager_getters_handle_tab_before_remove_element_absent | manager_getters_handle_tab_before_remove | hand-fixture | match |
| manager_getters_handle_tab_before_remove_guard_closing | manager_getters_handle_tab_before_remove | hand-fixture | match |
| manager_getters_handle_tab_before_remove_guard_enabled | manager_getters_handle_tab_before_remove | hand-fixture | match |
| manager_getters_handle_tab_before_remove_pass | manager_getters_handle_tab_before_remove | hand-fixture | match |
| manager_getters_hovering_sidebar_attribute_absent | manager_getters_hovering_sidebar | hand-fixture | match |
| manager_getters_hovering_sidebar_attribute_present | manager_getters_hovering_sidebar | hand-fixture | match |
| manager_getters_initialize_empty_tab_creation_fallback | manager_getters_initialize_empty_tab | hand-fixture | match |
| manager_getters_initialize_empty_tab_first_match_wins | manager_getters_initialize_empty_tab | hand-fixture | match |
| manager_getters_initialize_empty_tab_no_match_scan | manager_getters_initialize_empty_tab | hand-fixture | match |
| manager_getters_initialize_empty_tab_pinned_skipped | manager_getters_initialize_empty_tab | hand-fixture | match |
| manager_getters_initialize_workspace_bookmarks_already_cached_no_seams | manager_getters_initialize_workspace_bookmarks | hand-fixture | match |
| manager_getters_initialize_workspace_bookmarks_fetch_argument_order | manager_getters_initialize_workspace_bookmarks | hand-fixture | match |
| manager_getters_initialize_workspace_bookmarks_fetch_empty_zero_timestamp | manager_getters_initialize_workspace_bookmarks | hand-fixture | match |
| manager_getters_initialize_workspace_bookmarks_private_gate_wins_over_cache | manager_getters_initialize_workspace_bookmarks | hand-fixture | match |
| manager_getters_initialize_workspace_navigation_two_legs | manager_getters_initialize_workspace_navigation | hand-fixture | match |
| manager_getters_is_bookmark_in_another_workspace_active_only_false | manager_getters_is_bookmark_in_another_workspace | hand-fixture | match |
| manager_getters_is_bookmark_in_another_workspace_both_cancels | manager_getters_is_bookmark_in_another_workspace | hand-fixture | match |
| manager_getters_is_bookmark_in_another_workspace_duplicated_guid_once | manager_getters_is_bookmark_in_another_workspace | hand-fixture | match |
| manager_getters_is_bookmark_in_another_workspace_empty_entries_false | manager_getters_is_bookmark_in_another_workspace | hand-fixture | match |
| manager_getters_is_bookmark_in_another_workspace_no_match_false | manager_getters_is_bookmark_in_another_workspace | hand-fixture | match |
| manager_getters_is_bookmark_in_another_workspace_none_guid_never_matches | manager_getters_is_bookmark_in_another_workspace | hand-fixture | match |
| manager_getters_is_bookmark_in_another_workspace_nullish_active_counts_other | manager_getters_is_bookmark_in_another_workspace | hand-fixture | match |
| manager_getters_is_bookmark_in_another_workspace_other_only_true | manager_getters_is_bookmark_in_another_workspace | hand-fixture | match |
| manager_getters_is_changing_workspace_false | manager_getters_is_changing_workspace | hand-fixture | match |
| manager_getters_is_changing_workspace_true | manager_getters_is_changing_workspace | hand-fixture | match |
| manager_getters_is_private_window_false | manager_getters_is_private_window | hand-fixture | match |
| manager_getters_is_private_window_true | manager_getters_is_private_window | hand-fixture | match |
| manager_getters_is_workspace_active_match | manager_getters_is_workspace_active | hand-fixture | match |
| manager_getters_is_workspace_active_mismatch | manager_getters_is_workspace_active | hand-fixture | match |
| manager_getters_is_workspace_active_undefined_uuid | manager_getters_is_workspace_active | hand-fixture | match |
| manager_getters_log_disabled_silence | manager_getters_log | hand-fixture | match |
| manager_getters_log_enabled_empty_args | manager_getters_log | hand-fixture | match |
| manager_getters_log_enabled_with_args | manager_getters_log | hand-fixture | match |
| manager_getters_move_tab_to_workspace_delegation | manager_getters_move_tab_to_workspace | hand-fixture | match |
| manager_getters_move_tab_to_workspace_pass_through | manager_getters_move_tab_to_workspace | hand-fixture | match |
| manager_getters_observer_function_chain_order | manager_getters_observer_function | hand-fixture | match |
| manager_getters_on_before_tab_select_empty_space_falsy | manager_getters_on_before_tab_select | hand-fixture | match |
| manager_getters_on_before_tab_select_empty_tab_excluded | manager_getters_on_before_tab_select | hand-fixture | match |
| manager_getters_on_before_tab_select_essential_excluded | manager_getters_on_before_tab_select | hand-fixture | match |
| manager_getters_on_before_tab_select_happy_path_triple | manager_getters_on_before_tab_select | hand-fixture | match |
| manager_getters_on_before_tab_select_in_changing_guard | manager_getters_on_before_tab_select | hand-fixture | match |
| manager_getters_on_before_tab_select_null_tab_guard | manager_getters_on_before_tab_select | hand-fixture | match |
| manager_getters_on_before_tab_select_same_workspace_no_call | manager_getters_on_before_tab_select | hand-fixture | match |
| manager_getters_pinned_tab_count_empty_container | manager_getters_pinned_tab_count | hand-fixture | match |
| manager_getters_pinned_tab_count_single_child | manager_getters_pinned_tab_count | hand-fixture | match |
| manager_getters_pinned_tab_count_three_children | manager_getters_pinned_tab_count | hand-fixture | match |
| manager_getters_pinned_tabs_container_active | manager_getters_pinned_tabs_container | hand-fixture | match |
| manager_getters_pinned_tabs_container_active_null | manager_getters_pinned_tabs_container | hand-fixture | match |
| manager_getters_pinned_tabs_container_fallback_disabled | manager_getters_pinned_tabs_container | hand-fixture | match |
| manager_getters_pinned_tabs_container_fallback_uninitialized | manager_getters_pinned_tabs_container | hand-fixture | match |
| manager_getters_prepare_new_workspace_all_excluded_select_fires | manager_getters_prepare_new_workspace | hand-fixture | match |
| manager_getters_prepare_new_workspace_all_tabs_move | manager_getters_prepare_new_workspace | hand-fixture | match |
| manager_getters_prepare_new_workspace_empty_table_select_fires | manager_getters_prepare_new_workspace | hand-fixture | match |
| manager_getters_prepare_new_workspace_mixed_exclusions | manager_getters_prepare_new_workspace | hand-fixture | match |
| manager_getters_prepare_new_workspace_uuid_verbatim_single_move | manager_getters_prepare_new_workspace | hand-fixture | match |
| manager_getters_private_window_or_disabled_both_bad | manager_getters_private_window_or_disabled | hand-fixture | match |
| manager_getters_private_window_or_disabled_both_good | manager_getters_private_window_or_disabled | hand-fixture | match |
| manager_getters_private_window_or_disabled_disabled | manager_getters_private_window_or_disabled | hand-fixture | match |
| manager_getters_private_window_or_disabled_syncing | manager_getters_private_window_or_disabled | hand-fixture | match |
| manager_getters_recurse_folder_continuation_state | manager_getters_recurse_folder | hand-fixture | match |
| manager_getters_recurse_folder_empty_chain_no_assignments | manager_getters_recurse_folder | hand-fixture | match |
| manager_getters_recurse_folder_outermost_first_chain | manager_getters_recurse_folder | hand-fixture | match |
| manager_getters_recurse_folder_used_group_skipped | manager_getters_recurse_folder | hand-fixture | match |
| manager_getters_reorder_workspace_append_at_last_position | manager_getters_reorder_workspace | hand-fixture | match |
| manager_getters_reorder_workspace_bounds_at_length_rejected | manager_getters_reorder_workspace | hand-fixture | match |
| manager_getters_reorder_workspace_move_forward_propagates | manager_getters_reorder_workspace | hand-fixture | match |
| manager_getters_reorder_workspace_negative_position_rejected | manager_getters_reorder_workspace | hand-fixture | match |
| manager_getters_reorder_workspace_noop_move_skips_propagate | manager_getters_reorder_workspace | hand-fixture | match |
| manager_getters_reorder_workspace_private_gate_no_mutation | manager_getters_reorder_workspace | hand-fixture | match |
| manager_getters_reorder_workspace_unknown_id_no_mutation | manager_getters_reorder_workspace | hand-fixture | match |
| manager_getters_reorganize_tabs_after_welcome_all_tabs_move_in_order | manager_getters_reorganize_tabs_after_welcome | hand-fixture | match |
| manager_getters_reorganize_tabs_after_welcome_empty_children_zero_moves | manager_getters_reorganize_tabs_after_welcome | hand-fixture | match |
| manager_getters_reorganize_tabs_after_welcome_leading_non_tab_skipped | manager_getters_reorganize_tabs_after_welcome | hand-fixture | match |
| manager_getters_reorganize_tabs_after_welcome_middle_non_tab_skipped | manager_getters_reorganize_tabs_after_welcome | hand-fixture | match |
| manager_getters_resolve_workspace_from_clistring_catch_leg | manager_getters_resolve_workspace_from_clistring | hand-fixture | match |
| manager_getters_resolve_workspace_from_clistring_empty_value | manager_getters_resolve_workspace_from_clistring | hand-fixture | match |
| manager_getters_resolve_workspace_from_clistring_name_case_folded | manager_getters_resolve_workspace_from_clistring | hand-fixture | match |
| manager_getters_resolve_workspace_from_clistring_nameless_uuid_leg | manager_getters_resolve_workspace_from_clistring | hand-fixture | match |
| manager_getters_resolve_workspace_from_clistring_no_match | manager_getters_resolve_workspace_from_clistring | hand-fixture | match |
| manager_getters_resolve_workspace_from_clistring_uuid_strict | manager_getters_resolve_workspace_from_clistring | hand-fixture | match |
| manager_getters_save_workspace_falsy_insert_ids_model_absent | manager_getters_save_workspace | hand-fixture | match |
| manager_getters_save_workspace_guard_skips_mutation_and_propagate | manager_getters_save_workspace | hand-fixture | match |
| manager_getters_save_workspace_insert_after_last_appends | manager_getters_save_workspace | hand-fixture | match |
| manager_getters_save_workspace_insert_before_beats_insert_after | manager_getters_save_workspace | hand-fixture | match |
| manager_getters_save_workspace_insert_before_found_index | manager_getters_save_workspace | hand-fixture | match |
| manager_getters_save_workspace_push_when_no_ids | manager_getters_save_workspace | hand-fixture | match |
| manager_getters_save_workspace_replace_beats_insert_ids | manager_getters_save_workspace | hand-fixture | match |
| manager_getters_save_workspace_replace_in_place | manager_getters_save_workspace | hand-fixture | match |
| manager_getters_session_restore_anchor_empty_container | manager_getters_session_restore_anchor | hand-fixture | match |
| manager_getters_session_restore_anchor_essentials_null | manager_getters_session_restore_anchor | hand-fixture | match |
| manager_getters_session_restore_anchor_normal_first_child | manager_getters_session_restore_anchor | hand-fixture | match |
| manager_getters_session_restore_container_essential_null_ucid | manager_getters_session_restore_container | hand-fixture | match |
| manager_getters_session_restore_container_essential_section | manager_getters_session_restore_container | hand-fixture | match |
| manager_getters_session_restore_container_falsy_tabs_fallback | manager_getters_session_restore_container | hand-fixture | match |
| manager_getters_session_restore_container_missing_workspace | manager_getters_session_restore_container | hand-fixture | match |
| manager_getters_session_restore_container_null_active_quirk | manager_getters_session_restore_container | hand-fixture | match |
| manager_getters_session_restore_container_pinned_path | manager_getters_session_restore_container | hand-fixture | match |
| manager_getters_session_restore_container_tabs_path | manager_getters_session_restore_container | hand-fixture | match |
| manager_getters_set_animating_background_animating_false | manager_getters_set_animating_background | hand-fixture | match |
| manager_getters_set_animating_background_animating_true | manager_getters_set_animating_background | hand-fixture | match |
| manager_getters_set_animating_background_empty_elements | manager_getters_set_animating_background | hand-fixture | match |
| manager_getters_settle_adopted_tabs_closing_no_adopt | manager_getters_settle_adopted_tabs | hand-fixture | match |
| manager_getters_settle_adopted_tabs_disconnected_short_circuit | manager_getters_settle_adopted_tabs | hand-fixture | match |
| manager_getters_settle_adopted_tabs_empty | manager_getters_settle_adopted_tabs | hand-fixture | match |
| manager_getters_settle_adopted_tabs_settleable_null_space | manager_getters_settle_adopted_tabs | hand-fixture | match |
| manager_getters_settle_adopted_tabs_settleable_with_space | manager_getters_settle_adopted_tabs | hand-fixture | match |
| manager_getters_shortcut_switch_to_first_element | manager_getters_shortcut_switch_to | hand-fixture | match |
| manager_getters_shortcut_switch_to_in_range_empty_tail | manager_getters_shortcut_switch_to | hand-fixture | match |
| manager_getters_shortcut_switch_to_index_past_end_guard | manager_getters_shortcut_switch_to | hand-fixture | match |
| manager_getters_shortcut_switch_to_negative_index_guard | manager_getters_shortcut_switch_to | hand-fixture | match |
| manager_getters_should_animate_essentials_both_false | manager_getters_should_animate_essentials | hand-fixture | match |
| manager_getters_should_animate_essentials_id_truthy | manager_getters_should_animate_essentials | hand-fixture | match |
| manager_getters_should_animate_essentials_pref_true | manager_getters_should_animate_essentials | hand-fixture | match |
| manager_getters_should_change_to_tab_not_pinned_closing | manager_getters_should_change_to_tab | hand-fixture | match |
| manager_getters_should_change_to_tab_not_pinned_not_closing | manager_getters_should_change_to_tab | hand-fixture | match |
| manager_getters_should_change_to_tab_pinned_not_pending | manager_getters_should_change_to_tab | hand-fixture | match |
| manager_getters_should_change_to_tab_pinned_pending | manager_getters_should_change_to_tab | hand-fixture | match |
| manager_getters_should_change_to_tab_pinned_pending_closing | manager_getters_should_change_to_tab | hand-fixture | match |
| manager_getters_should_close_window_all_good | manager_getters_should_close_window | hand-fixture | match |
| manager_getters_should_close_window_compound_leg | manager_getters_should_close_window | hand-fixture | match |
| manager_getters_should_close_window_compound_pwo_false | manager_getters_should_close_window | hand-fixture | match |
| manager_getters_should_close_window_pref_true | manager_getters_should_close_window | hand-fixture | match |
| manager_getters_should_close_window_toolbar_hidden | manager_getters_should_close_window | hand-fixture | match |
| manager_getters_should_show_containers_both_good | manager_getters_should_show_containers | hand-fixture | match |
| manager_getters_should_show_containers_pref_false | manager_getters_should_show_containers | hand-fixture | match |
| manager_getters_should_show_containers_syncing_false | manager_getters_should_show_containers | hand-fixture | match |
| manager_getters_should_show_tab_closing_never_shows | manager_getters_should_show_tab | hand-fixture | match |
| manager_getters_should_show_tab_essential_container_match | manager_getters_should_show_tab | hand-fixture | match |
| manager_getters_should_show_tab_essential_container_mismatch | manager_getters_should_show_tab | hand-fixture | match |
| manager_getters_should_show_tab_essential_no_container_empty_ctx | manager_getters_should_show_tab | hand-fixture | match |
| manager_getters_should_show_tab_essential_no_container_membership_hit | manager_getters_should_show_tab | hand-fixture | match |
| manager_getters_should_show_tab_essential_no_container_membership_miss | manager_getters_should_show_tab | hand-fixture | match |
| manager_getters_should_show_tab_essential_no_container_zero_ctx | manager_getters_should_show_tab | hand-fixture | match |
| manager_getters_should_show_tab_essential_shows_all_when_not_specific | manager_getters_should_show_tab | hand-fixture | match |
| manager_getters_should_show_tab_glance_gate_first_while_closing | manager_getters_should_show_tab | hand-fixture | match |
| manager_getters_should_show_tab_in_current_workspace_delegates_early_glance_gate | manager_getters_should_show_tab_in_current_workspace | hand-fixture | match |
| manager_getters_should_show_tab_in_current_workspace_delegates_match | manager_getters_should_show_tab_in_current_workspace | hand-fixture | match |
| manager_getters_should_show_tab_in_current_workspace_delegates_mismatch | manager_getters_should_show_tab_in_current_workspace | hand-fixture | match |
| manager_getters_should_show_tab_in_current_workspace_delegates_seam_cell | manager_getters_should_show_tab_in_current_workspace | hand-fixture | match |
| manager_getters_should_show_tab_non_essential_falsy_ws_id_fires_seam | manager_getters_should_show_tab | hand-fixture | match |
| manager_getters_should_show_tab_non_essential_match | manager_getters_should_show_tab | hand-fixture | match |
| manager_getters_should_show_tab_non_essential_strict_mismatch | manager_getters_should_show_tab | hand-fixture | match |
| manager_getters_should_show_tab_non_numeric_ctx_parse_err_true | manager_getters_should_show_tab | hand-fixture | match |
| manager_getters_should_show_tab_null_ctx_defaults_to_zero | manager_getters_should_show_tab | hand-fixture | match |
| manager_getters_space_container_id_none | manager_getters_space_container_id | hand-fixture | match |
| manager_getters_space_container_id_number | manager_getters_space_container_id | hand-fixture | match |
| manager_getters_space_container_id_zero | manager_getters_space_container_id | hand-fixture | match |
| manager_getters_switch_if_needed_null_tab_forwarded_as_is | manager_getters_switch_if_needed | hand-fixture | match |
| manager_getters_switch_if_needed_second_handles | manager_getters_switch_if_needed | hand-fixture | match |
| manager_getters_switch_if_needed_tab_present | manager_getters_switch_if_needed | hand-fixture | match |
| manager_getters_tabbox_children_empty_collection | manager_getters_tabbox_children | hand-fixture | match |
| manager_getters_tabbox_children_normal | manager_getters_tabbox_children | hand-fixture | match |
| manager_getters_tabbox_children_null_strip | manager_getters_tabbox_children | hand-fixture | match |
| manager_getters_tabbox_children_without_empty_empty | manager_getters_tabbox_children_without_empty | hand-fixture | match |
| manager_getters_tabbox_children_without_empty_mixed | manager_getters_tabbox_children_without_empty | hand-fixture | match |
| manager_getters_tabs_in_containers_container_major_order | manager_getters_tabs_in_containers | hand-fixture | match |
| manager_getters_tabs_in_containers_neither_tab_nor_group_skipped | manager_getters_tabs_in_containers | hand-fixture | match |
| manager_getters_tabs_in_containers_single_tab_child_pushed | manager_getters_tabs_in_containers | hand-fixture | match |
| manager_getters_tabs_in_containers_tab_group_walk_without_recheck | manager_getters_tabs_in_containers | hand-fixture | match |
| manager_getters_unload_all_other_workspaces_empty_input_still_calls | manager_getters_unload_all_other_workspaces | hand-fixture | match |
| manager_getters_unload_all_other_workspaces_essential_short_circuits_pending | manager_getters_unload_all_other_workspaces | hand-fixture | match |
| manager_getters_unload_all_other_workspaces_missing_attribute_passes_mirror | manager_getters_unload_all_other_workspaces | hand-fixture | match |
| manager_getters_unload_all_other_workspaces_other_workspace_tab_kept | manager_getters_unload_all_other_workspaces | hand-fixture | match |
| manager_getters_unload_all_other_workspaces_own_workspace_tab_dropped_unconditional_call | manager_getters_unload_all_other_workspaces | hand-fixture | match |
| manager_getters_unload_workspace_all_essential_early_return | manager_getters_unload_workspace | hand-fixture | match |
| manager_getters_unload_workspace_can_debug_false_no_log | manager_getters_unload_workspace | hand-fixture | match |
| manager_getters_unload_workspace_empty_tab_short_circuits_and_early_returns | manager_getters_unload_workspace | hand-fixture | match |
| manager_getters_unload_workspace_logs_and_unloads_with_debug | manager_getters_unload_workspace | hand-fixture | match |
| manager_getters_unload_workspace_mixed_drops_empty_keeps_regular | manager_getters_unload_workspace | hand-fixture | match |
| manager_getters_unload_workspace_pending_drops_with_full_chain | manager_getters_unload_workspace | hand-fixture | match |
| manager_getters_unpinned_tabs_in_workspace_element_absent_falls_back_all_stored | manager_getters_unpinned_tabs_in_workspace | hand-fixture | match |
| manager_getters_unpinned_tabs_in_workspace_element_present_containers_pinned_first | manager_getters_unpinned_tabs_in_workspace | hand-fixture | match |
| manager_getters_unpinned_tabs_in_workspace_element_present_null_pinned_handle | manager_getters_unpinned_tabs_in_workspace | hand-fixture | match |
| manager_getters_unpinned_tabs_in_workspace_empty_source_empty_result | manager_getters_unpinned_tabs_in_workspace | hand-fixture | match |
| manager_getters_update_all_tabs_containers_animated | manager_getters_update_all_tabs_containers | hand-fixture | match |
| manager_getters_update_all_tabs_containers_empty_plain | manager_getters_update_all_tabs_containers | hand-fixture | match |
| manager_getters_workspace_element_object_uuid | manager_getters_workspace_element | hand-fixture | match |
| manager_getters_workspace_element_object_uuid_none | manager_getters_workspace_element | hand-fixture | match |
| manager_getters_workspace_element_string_id | manager_getters_workspace_element | hand-fixture | match |
| manager_getters_workspace_enabled_disabled | manager_getters_workspace_enabled | hand-fixture | match |
| manager_getters_workspace_enabled_disabled_and_closed | manager_getters_workspace_enabled | hand-fixture | match |
| manager_getters_workspace_enabled_enabled_open | manager_getters_workspace_enabled | hand-fixture | match |
| manager_getters_workspace_enabled_window_closed | manager_getters_workspace_enabled | hand-fixture | match |
| manager_getters_workspace_has_icon_empty_string | manager_getters_workspace_has_icon | hand-fixture | match |
| manager_getters_workspace_has_icon_none | manager_getters_workspace_has_icon | hand-fixture | match |
| manager_getters_workspace_has_icon_present | manager_getters_workspace_has_icon | hand-fixture | match |
| manager_lifecycle_add_element_preview_falsy | manager_lifecycle_add_element_preview | hand-fixture | match |
| manager_lifecycle_add_element_preview_truthy | manager_lifecycle_add_element_preview | hand-fixture | match |
| manager_lifecycle_animate_full_open_pass | manager_lifecycle_animate_full_open | hand-fixture | match |
| manager_lifecycle_animate_glance_closing_guard | manager_lifecycle_animate_glance_closing | hand-fixture | match |
| manager_lifecycle_animate_glance_closing_open_tab_branch | manager_lifecycle_animate_glance_closing | hand-fixture | match |
| manager_lifecycle_animate_glance_closing_pass | manager_lifecycle_animate_glance_closing | hand-fixture | match |
| manager_lifecycle_animate_glance_opening_preview_pass | manager_lifecycle_animate_glance_opening | hand-fixture | match |
| manager_lifecycle_animate_glance_opening_zero_guard | manager_lifecycle_animate_glance_opening | hand-fixture | match |
| manager_lifecycle_animate_overlay_buttons_left_side | manager_lifecycle_animate_overlay_buttons | hand-fixture | match |
| manager_lifecycle_animate_overlay_buttons_right_side | manager_lifecycle_animate_overlay_buttons | hand-fixture | match |
| manager_lifecycle_animate_parent_background_close_pass | manager_lifecycle_animate_parent_background_close | hand-fixture | match |
| manager_lifecycle_animate_parent_background_pass | manager_lifecycle_animate_parent_background | hand-fixture | match |
| manager_lifecycle_animate_sidebar_buttons_guard | manager_lifecycle_animate_sidebar_buttons | hand-fixture | match |
| manager_lifecycle_animate_sidebar_buttons_pass | manager_lifecycle_animate_sidebar_buttons | hand-fixture | match |
| manager_lifecycle_close_glance_animated_null_return | manager_lifecycle_close_glance | hand-fixture | match |
| manager_lifecycle_close_glance_animated_path | manager_lifecycle_close_glance | hand-fixture | match |
| manager_lifecycle_close_glance_guard1_reject | manager_lifecycle_close_glance | hand-fixture | match |
| manager_lifecycle_close_glance_guard2_reject | manager_lifecycle_close_glance | hand-fixture | match |
| manager_lifecycle_close_glance_guard3_reject | manager_lifecycle_close_glance | hand-fixture | match |
| manager_lifecycle_close_glance_no_animation | manager_lifecycle_close_glance | hand-fixture | match |
| manager_lifecycle_close_glance_no_animation_null_container | manager_lifecycle_close_glance | hand-fixture | match |
| manager_lifecycle_close_glance_skip_short_circuit | manager_lifecycle_close_glance | hand-fixture | match |
| manager_lifecycle_configure_glance_elements_sequence | manager_lifecycle_configure_glance_elements | hand-fixture | match |
| manager_lifecycle_configure_new_tab_guard_absent | manager_lifecycle_configure_new_tab | hand-fixture | match |
| manager_lifecycle_configure_new_tab_guard_present | manager_lifecycle_configure_new_tab | hand-fixture | match |
| manager_lifecycle_create_browser_element_existing_tab | manager_lifecycle_create_browser_element | hand-fixture | match |
| manager_lifecycle_create_browser_element_new_tab | manager_lifecycle_create_browser_element | hand-fixture | match |
| manager_lifecycle_create_closing_data_from_original_position_pass | manager_lifecycle_create_closing_data_from_original_position | hand-fixture | match |
| manager_lifecycle_create_closing_data_from_original_position_zero | manager_lifecycle_create_closing_data_from_original_position | hand-fixture | match |
| manager_lifecycle_create_detached_host_sequence | manager_lifecycle_create_detached_host | hand-fixture | match |
| manager_lifecycle_create_glance_data_from_bookmark_tuple | manager_lifecycle_create_glance_data_from_bookmark | hand-fixture | match |
| manager_lifecycle_create_glance_preview_element_sequence | manager_lifecycle_create_glance_preview_element | hand-fixture | match |
| manager_lifecycle_create_new_overlay_buttons_sequence | manager_lifecycle_create_new_overlay_buttons | hand-fixture | match |
| manager_lifecycle_create_tab_options_attribute_absent | manager_lifecycle_create_tab_options | hand-fixture | match |
| manager_lifecycle_create_tab_options_attribute_present | manager_lifecycle_create_tab_options | hand-fixture | match |
| manager_lifecycle_delete_glance_absent | manager_lifecycle_delete_glance | hand-fixture | match |
| manager_lifecycle_delete_glance_present_with_url | manager_lifecycle_delete_glance | hand-fixture | match |
| manager_lifecycle_fill_overlay_all_present | manager_lifecycle_fill_overlay | hand-fixture | match |
| manager_lifecycle_fill_overlay_mixed | manager_lifecycle_fill_overlay | hand-fixture | match |
| manager_lifecycle_fill_overlay_null_witness | manager_lifecycle_fill_overlay | hand-fixture | match |
| manager_lifecycle_finalize_glance_closing_guard_corner | manager_lifecycle_finalize_glance_closing | hand-fixture | match |
| manager_lifecycle_finalize_glance_closing_quick_close_with_id | manager_lifecycle_finalize_glance_closing | hand-fixture | match |
| manager_lifecycle_finalize_glance_closing_tab_close_no_id | manager_lifecycle_finalize_glance_closing | hand-fixture | match |
| manager_lifecycle_finalize_glance_closing_tab_close_with_id | manager_lifecycle_finalize_glance_closing | hand-fixture | match |
| manager_lifecycle_finalize_glance_opening_image_data_absent | manager_lifecycle_finalize_glance_opening | hand-fixture | match |
| manager_lifecycle_finalize_glance_opening_image_data_present | manager_lifecycle_finalize_glance_opening | hand-fixture | match |
| manager_lifecycle_finish_opening_glance_sequence | manager_lifecycle_finish_opening_glance | hand-fixture | match |
| manager_lifecycle_get_element_preview_data_zoom_one | manager_lifecycle_get_element_preview_data | hand-fixture | match |
| manager_lifecycle_get_element_preview_data_zoom_two | manager_lifecycle_get_element_preview_data | hand-fixture | match |
| manager_lifecycle_handle_confirmation_timeout_existing_timeout | manager_lifecycle_handle_confirmation_timeout | hand-fixture | match |
| manager_lifecycle_handle_confirmation_timeout_guard_false | manager_lifecycle_handle_confirmation_timeout | hand-fixture | match |
| manager_lifecycle_handle_confirmation_timeout_pass | manager_lifecycle_handle_confirmation_timeout | hand-fixture | match |
| manager_lifecycle_handle_element_preview_guard_absent | manager_lifecycle_handle_element_preview | hand-fixture | match |
| manager_lifecycle_handle_element_preview_present | manager_lifecycle_handle_element_preview | hand-fixture | match |
| manager_lifecycle_handle_zen_folder_pinning_for_split_match | manager_lifecycle_handle_zen_folder_pinning_for_split | hand-fixture | match |
| manager_lifecycle_handle_zen_folder_pinning_for_split_null_parent | manager_lifecycle_handle_zen_folder_pinning_for_split | hand-fixture | match |
| manager_lifecycle_handle_zen_folder_pinning_for_split_pref_false | manager_lifecycle_handle_zen_folder_pinning_for_split | hand-fixture | match |
| manager_lifecycle_handle_zen_folder_pinning_match | manager_lifecycle_handle_zen_folder_pinning | hand-fixture | match |
| manager_lifecycle_handle_zen_folder_pinning_null_parent | manager_lifecycle_handle_zen_folder_pinning | hand-fixture | match |
| manager_lifecycle_handle_zen_folder_pinning_pref_false | manager_lifecycle_handle_zen_folder_pinning | hand-fixture | match |
| manager_lifecycle_image_bitmap_to_object_url_sequence | manager_lifecycle_image_bitmap_to_object_url | hand-fixture | match |
| manager_lifecycle_init_sequence | manager_lifecycle_init | hand-fixture | match |
| manager_lifecycle_insert_into_context_menu_sequence | manager_lifecycle_insert_into_context_menu | hand-fixture | match |
| manager_lifecycle_is_activation_key_pressed_invalid_key | manager_lifecycle_is_activation_key_pressed | hand-fixture | match |
| manager_lifecycle_is_activation_key_pressed_linux_accel | manager_lifecycle_is_activation_key_pressed | hand-fixture | match |
| manager_lifecycle_is_activation_key_pressed_macosx_accel | manager_lifecycle_is_activation_key_pressed | hand-fixture | match |
| manager_lifecycle_is_activation_key_pressed_trim_case_dedup | manager_lifecycle_is_activation_key_pressed | hand-fixture | match |
| manager_lifecycle_is_glance_load_allowed_err | manager_lifecycle_is_glance_load_allowed | hand-fixture | match |
| manager_lifecycle_is_glance_load_allowed_guard_absent | manager_lifecycle_is_glance_load_allowed | hand-fixture | match |
| manager_lifecycle_is_glance_load_allowed_ok | manager_lifecycle_is_glance_load_allowed | hand-fixture | match |
| manager_lifecycle_manage_tab_close_attribute_absent | manager_lifecycle_manage_tab_close | hand-fixture | match |
| manager_lifecycle_manage_tab_close_different_id | manager_lifecycle_manage_tab_close | hand-fixture | match |
| manager_lifecycle_manage_tab_close_ignore_close | manager_lifecycle_manage_tab_close | hand-fixture | match |
| manager_lifecycle_manage_tab_close_same_id | manager_lifecycle_manage_tab_close | hand-fixture | match |
| manager_lifecycle_observe_case_sensitivity | manager_lifecycle_observe | hand-fixture | match |
| manager_lifecycle_observe_other_topic | manager_lifecycle_observe | hand-fixture | match |
| manager_lifecycle_observe_quit_topic | manager_lifecycle_observe | hand-fixture | match |
| manager_lifecycle_on_fullscreen_entered_browser_absent | manager_lifecycle_on_fullscreen_entered | hand-fixture | match |
| manager_lifecycle_on_fullscreen_entered_target_match | manager_lifecycle_on_fullscreen_entered | hand-fixture | match |
| manager_lifecycle_on_fullscreen_entered_target_mismatch | manager_lifecycle_on_fullscreen_entered | hand-fixture | match |
| manager_lifecycle_on_location_change_open_glance_animating | manager_lifecycle_on_location_change_open_glance | hand-fixture | match |
| manager_lifecycle_on_location_change_open_glance_prev_present | manager_lifecycle_on_location_change_open_glance | hand-fixture | match |
| manager_lifecycle_on_overlay_click_both_true | manager_lifecycle_on_overlay_click | hand-fixture | match |
| manager_lifecycle_on_overlay_click_not_overlay | manager_lifecycle_on_overlay_click | hand-fixture | match |
| manager_lifecycle_on_overlay_click_wrapper_click | manager_lifecycle_on_overlay_click | hand-fixture | match |
| manager_lifecycle_on_tab_close_target_match | manager_lifecycle_on_tab_close | hand-fixture | match |
| manager_lifecycle_on_tab_close_target_mismatch | manager_lifecycle_on_tab_close | hand-fixture | match |
| manager_lifecycle_on_unload_else_cell | manager_lifecycle_on_unload | hand-fixture | match |
| manager_lifecycle_on_unload_empty_glances | manager_lifecycle_on_unload | hand-fixture | match |
| manager_lifecycle_on_unload_unload_cell | manager_lifecycle_on_unload | hand-fixture | match |
| manager_lifecycle_open_glance_for_bookmark_guard | manager_lifecycle_open_glance_for_bookmark | hand-fixture | match |
| manager_lifecycle_open_glance_for_bookmark_pass | manager_lifecycle_open_glance_for_bookmark | hand-fixture | match |
| manager_lifecycle_open_glance_for_search_fallback_half | manager_lifecycle_open_glance_for_search | hand-fixture | match |
| manager_lifecycle_open_glance_for_search_stored_position | manager_lifecycle_open_glance_for_search | hand-fixture | match |
| manager_lifecycle_open_glance_for_tab_sequence | manager_lifecycle_open_glance_for_tab | hand-fixture | match |
| manager_lifecycle_prepare_glance_animation_sequence | manager_lifecycle_prepare_glance_animation | hand-fixture | match |
| manager_lifecycle_prepare_glance_for_closing_sequence | manager_lifecycle_prepare_glance_for_closing | hand-fixture | match |
| manager_lifecycle_prepare_tab_for_full_open_sequence | manager_lifecycle_prepare_tab_for_full_open | hand-fixture | match |
| manager_lifecycle_quick_close_glance_full_pass | manager_lifecycle_quick_close_glance | hand-fixture | match |
| manager_lifecycle_quick_close_glance_just_animate | manager_lifecycle_quick_close_glance | hand-fixture | match |
| manager_lifecycle_quick_close_glance_overlay_absent | manager_lifecycle_quick_close_glance | hand-fixture | match |
| manager_lifecycle_quick_open_glance_guard | manager_lifecycle_quick_open_glance | hand-fixture | match |
| manager_lifecycle_quick_open_glance_pass | manager_lifecycle_quick_open_glance | hand-fixture | match |
| manager_lifecycle_register_glance_sequence | manager_lifecycle_register_glance | hand-fixture | match |
| manager_lifecycle_reset_glance_state_sequence | manager_lifecycle_reset_glance_state | hand-fixture | match |
| manager_lifecycle_reset_glance_states_full_pass | manager_lifecycle_reset_glance_states | hand-fixture | match |
| manager_lifecycle_reset_glance_states_guard_entered | manager_lifecycle_reset_glance_states | hand-fixture | match |
| manager_lifecycle_reset_glance_states_minimal | manager_lifecycle_reset_glance_states | hand-fixture | match |
| manager_lifecycle_reset_glance_states_parent_close_current | manager_lifecycle_reset_glance_states | hand-fixture | match |
| manager_lifecycle_reset_glance_states_split_view_present | manager_lifecycle_reset_glance_states | hand-fixture | match |
| manager_lifecycle_set_animation_state_false | manager_lifecycle_set_animation_state | hand-fixture | match |
| manager_lifecycle_set_animation_state_true | manager_lifecycle_set_animation_state | hand-fixture | match |
| manager_lifecycle_set_glance_states_sequence | manager_lifecycle_set_glance_states | hand-fixture | match |
| manager_lifecycle_setup_event_listeners_sequence | manager_lifecycle_setup_event_listeners | hand-fixture | match |
| manager_lifecycle_setup_glance_positioning_arithmetic | manager_lifecycle_setup_glance_positioning | hand-fixture | match |
| manager_lifecycle_setup_observers_sequence | manager_lifecycle_setup_observers | hand-fixture | match |
| manager_lifecycle_setup_preferences_sequence | manager_lifecycle_setup_preferences | hand-fixture | match |
| manager_lifecycle_should_open_tab_in_glance_full_pass_false | manager_lifecycle_should_open_tab_in_glance | hand-fixture | match |
| manager_lifecycle_should_open_tab_in_glance_full_pass_true | manager_lifecycle_should_open_tab_in_glance | hand-fixture | match |
| manager_lifecycle_should_open_tab_in_glance_glance_id | manager_lifecycle_should_open_tab_in_glance | hand-fixture | match |
| manager_lifecycle_should_open_tab_in_glance_owner_absent | manager_lifecycle_should_open_tab_in_glance | hand-fixture | match |
| manager_lifecycle_split_glance_empty_id_guard | manager_lifecycle_split_glance | hand-fixture | match |
| manager_lifecycle_split_glance_full_pass | manager_lifecycle_split_glance | hand-fixture | match |
| manager_lifecycle_split_glance_left_sidebar_no_browser | manager_lifecycle_split_glance | hand-fixture | match |
| manager_lifecycle_split_glance_right_sidebar_reduce_motion | manager_lifecycle_split_glance | hand-fixture | match |
| manager_lifecycle_tab_domains_differ_about_prefix | manager_lifecycle_tab_domains_differ | hand-fixture | match |
| manager_lifecycle_tab_domains_differ_hosts_differ | manager_lifecycle_tab_domains_differ | hand-fixture | match |
| manager_lifecycle_tab_domains_differ_invalid_url | manager_lifecycle_tab_domains_differ | hand-fixture | match |
| manager_lifecycle_tab_domains_differ_tab_absent | manager_lifecycle_tab_domains_differ | hand-fixture | match |
| manager_link_click_set_last_link_click_data_initial | manager_link_click_set_last_link_click_data | hand-fixture | match |
| manager_link_click_set_last_link_click_data_injected | manager_link_click_set_last_link_click_data | hand-fixture | match |
| manager_spring_calculate_distance_345 | manager_spring_calculate_distance | hand-fixture | match |
| manager_spring_calculate_distance_fractional | manager_spring_calculate_distance | hand-fixture | match |
| manager_spring_calculate_distance_negative_symmetry | manager_spring_calculate_distance | hand-fixture | match |
| manager_spring_calculate_distance_offset | manager_spring_calculate_distance | hand-fixture | match |
| manager_spring_calculate_distance_sqrt_two | manager_spring_calculate_distance | hand-fixture | match |
| manager_spring_calculate_distance_zero | manager_spring_calculate_distance | hand-fixture | match |
| manager_spring_opening_spring_identity_at_last | manager_spring_opening_spring | hand-fixture | match |
| manager_spring_opening_spring_identity_zero_arrival | manager_spring_opening_spring | hand-fixture | match |
| manager_spring_opening_spring_no_arrival_identity | manager_spring_opening_spring | hand-fixture | match |
| manager_spring_opening_spring_overshoot_full_run | manager_spring_opening_spring | hand-fixture | match |
| manager_spring_opening_visual_duration_ratio_half | manager_spring_opening_visual_duration | hand-fixture | match |
| manager_spring_opening_visual_duration_ratio_one | manager_spring_opening_visual_duration | hand-fixture | match |
| manager_spring_opening_visual_duration_ratio_one_eighth | manager_spring_opening_visual_duration | hand-fixture | match |
| manager_spring_opening_visual_duration_ratio_one_quarter | manager_spring_opening_visual_duration | hand-fixture | match |
| manager_spring_opening_visual_duration_ratio_three_quarters | manager_spring_opening_visual_duration | hand-fixture | match |
| manager_spring_sample_at_beyond_last | manager_spring_sample_at | hand-fixture | match |
| manager_spring_sample_at_exact_index | manager_spring_sample_at | hand-fixture | match |
| manager_spring_sample_at_last_index | manager_spring_sample_at | hand-fixture | match |
| manager_spring_sample_at_midpoint | manager_spring_sample_at | hand-fixture | match |
| manager_spring_sample_at_nan_index | manager_spring_sample_at | hand-fixture | match |
| manager_spring_sample_at_negative_index | manager_spring_sample_at | hand-fixture | match |
| manager_spring_sample_at_out_of_range | manager_spring_sample_at | hand-fixture | match |
| manager_spring_settling_above_ramp | manager_spring_settling | hand-fixture | match |
| manager_spring_settling_at_arrival | manager_spring_settling | hand-fixture | match |
| manager_spring_settling_at_ramp_end | manager_spring_settling | hand-fixture | match |
| manager_spring_settling_at_ramp_start | manager_spring_settling | hand-fixture | match |
| manager_spring_settling_below_ramp | manager_spring_settling | hand-fixture | match |
| manager_spring_settling_nan_position | manager_spring_settling | hand-fixture | match |
| manager_spring_settling_quarter_ramp | manager_spring_settling | hand-fixture | match |
| manager_spring_soften_settle_empty | manager_spring_soften_settle | hand-fixture | match |
| manager_spring_soften_settle_full_run | manager_spring_soften_settle | hand-fixture | match |
| manager_spring_soften_settle_full_run_overshoot | manager_spring_soften_settle | hand-fixture | match |
| manager_spring_soften_settle_identity_at_last | manager_spring_soften_settle | hand-fixture | match |
| manager_spring_soften_settle_identity_no_arrival | manager_spring_soften_settle | hand-fixture | match |
| manager_spring_soften_settle_identity_single | manager_spring_soften_settle | hand-fixture | match |
| manager_spring_soften_settle_identity_zero_arrival | manager_spring_soften_settle | hand-fixture | match |
| manager_spring_soften_settle_long_arrival | manager_spring_soften_settle | hand-fixture | match |
| media_controller_card_for_browser_empty | media_controller_card_for_browser | hand-fixture | match |
| media_controller_card_for_browser_first_wins | media_controller_card_for_browser | hand-fixture | match |
| media_controller_card_for_browser_match | media_controller_card_for_browser | hand-fixture | match |
| media_controller_card_for_browser_no_match | media_controller_card_for_browser | hand-fixture | match |
| media_controller_format_seconds_to_time_ceil | media_controller_format_seconds_to_time | hand-fixture | match |
| media_controller_format_seconds_to_time_hours_branch | media_controller_format_seconds_to_time | hand-fixture | match |
| media_controller_format_seconds_to_time_nan_guard | media_controller_format_seconds_to_time | hand-fixture | match |
| media_controller_format_seconds_to_time_neg_inf | media_controller_format_seconds_to_time | hand-fixture | match |
| media_controller_format_seconds_to_time_negative | media_controller_format_seconds_to_time | hand-fixture | match |
| media_controller_format_seconds_to_time_pos_inf_divergence | media_controller_format_seconds_to_time | hand-fixture | match |
| media_controller_format_seconds_to_time_typical | media_controller_format_seconds_to_time | hand-fixture | match |
| media_controller_format_seconds_to_time_zero_guard | media_controller_format_seconds_to_time | hand-fixture | match |
| media_controller_front_card_all_hidden | media_controller_front_card | hand-fixture | match |
| media_controller_front_card_empty | media_controller_front_card | hand-fixture | match |
| media_controller_front_card_first_visible | media_controller_front_card | hand-fixture | match |
| media_controller_front_card_hidden_head | media_controller_front_card | hand-fixture | match |
| media_controller_front_card_single | media_controller_front_card | hand-fixture | match |
| media_controller_has_visible_cards_all_hidden | media_controller_has_visible_cards | hand-fixture | match |
| media_controller_has_visible_cards_empty | media_controller_has_visible_cards | hand-fixture | match |
| media_controller_has_visible_cards_first_visible | media_controller_has_visible_cards | hand-fixture | match |
| media_controller_has_visible_cards_visible_tail | media_controller_has_visible_cards | hand-fixture | match |
| media_controller_ordered_cards_empty | media_controller_ordered_cards | hand-fixture | match |
| media_controller_ordered_cards_single | media_controller_ordered_cards | hand-fixture | match |
| media_controller_ordered_cards_typical | media_controller_ordered_cards | hand-fixture | match |
| media_controller_sharing_card_for_browser_empty | media_controller_sharing_card_for_browser | hand-fixture | match |
| media_controller_sharing_card_for_browser_first_match_wins | media_controller_sharing_card_for_browser | hand-fixture | match |
| media_controller_sharing_card_for_browser_match | media_controller_sharing_card_for_browser | hand-fixture | match |
| media_controller_sharing_card_for_browser_no_match | media_controller_sharing_card_for_browser | hand-fixture | match |
| media_controller_sharing_card_for_browser_non_sharing_skips_id | media_controller_sharing_card_for_browser | hand-fixture | match |
| media_preview_is_open_absent_root | media_preview_is_open | hand-fixture | match |
| media_preview_is_open_disconnected | media_preview_is_open | hand-fixture | match |
| media_preview_is_open_connected | media_preview_is_open | hand-fixture | match |
| media_preview_item_hit | media_preview_item | hand-fixture | match |
| media_preview_item_out_of_range | media_preview_item | hand-fixture | match |
| media_preview_item_negative_index | media_preview_item | hand-fixture | match |
| media_preview_fade_out_opening_passthrough | media_preview_fade_out | hand-fixture | match |
| media_preview_fade_out_closing_two | media_preview_fade_out | hand-fixture | match |
| media_preview_fade_out_closing_single | media_preview_fade_out | hand-fixture | match |
| media_preview_fade_out_closing_empty | media_preview_fade_out | hand-fixture | match |
| media_preview_step_accept_positive | media_preview_step | hand-fixture | match |
| media_preview_step_accept_negative | media_preview_step | hand-fixture | match |
| media_preview_step_reject_below | media_preview_step | hand-fixture | match |
| media_preview_step_reject_above | media_preview_step | hand-fixture | match |
| media_preview_step_reject_boundary | media_preview_step | hand-fixture | match |
| media_preview_relative_date_week_future | media_preview_relative_date | hand-fixture | match |
| media_preview_relative_date_week_past | media_preview_relative_date | hand-fixture | match |
| media_preview_relative_date_day_small | media_preview_relative_date | hand-fixture | match |
| media_preview_relative_date_ties_up_threshold | media_preview_relative_date | hand-fixture | match |
| media_preview_relative_date_day_edge | media_preview_relative_date | hand-fixture | match |
| migration_utils_arc_color_alpha_negative_null | migration_utils_arc_color | hand-fixture | match |
| migration_utils_arc_color_alpha_one_passes | migration_utils_arc_color | hand-fixture | match |
| migration_utils_arc_color_alpha_zero_null | migration_utils_arc_color | hand-fixture | match |
| migration_utils_arc_color_half_rounds_up | migration_utils_arc_color | hand-fixture | match |
| migration_utils_arc_color_input_null | migration_utils_arc_color | hand-fixture | match |
| migration_utils_arc_color_missing_blue_null | migration_utils_arc_color | hand-fixture | match |
| migration_utils_arc_color_missing_red_null | migration_utils_arc_color | hand-fixture | match |
| migration_utils_arc_color_quarter_steps | migration_utils_arc_color | hand-fixture | match |
| migration_utils_arc_profile_id_custom_basename_verbatim | migration_utils_arc_profile_id | hand-fixture | match |
| migration_utils_arc_profile_id_empty_basename_default | migration_utils_arc_profile_id | hand-fixture | match |
| migration_utils_arc_profile_id_empty_slot_default | migration_utils_arc_profile_id | hand-fixture | match |
| migration_utils_arc_profile_id_inert_payload_verbatim | migration_utils_arc_profile_id | hand-fixture | match |
| migration_utils_arc_profile_id_no_custom_default | migration_utils_arc_profile_id | hand-fixture | match |
| migration_utils_arc_profile_id_null_basename_default | migration_utils_arc_profile_id | hand-fixture | match |
| migration_utils_arc_profile_id_whitespace_not_trimmed | migration_utils_arc_profile_id | hand-fixture | match |
| migration_utils_arc_space_icon_codepoint_max | migration_utils_arc_space_icon | hand-fixture | match |
| migration_utils_arc_space_icon_codepoint_negative_range_error | migration_utils_arc_space_icon | hand-fixture | match |
| migration_utils_arc_space_icon_codepoint_overflow_range_error | migration_utils_arc_space_icon | hand-fixture | match |
| migration_utils_arc_space_icon_codepoint_zero | migration_utils_arc_space_icon | hand-fixture | match |
| migration_utils_arc_space_icon_empty_v2_falls_through | migration_utils_arc_space_icon | hand-fixture | match |
| migration_utils_arc_space_icon_inert_payload_verbatim | migration_utils_arc_space_icon | hand-fixture | match |
| migration_utils_arc_space_icon_missing_custom_info | migration_utils_arc_space_icon | hand-fixture | match |
| migration_utils_arc_space_icon_missing_icon_type | migration_utils_arc_space_icon | hand-fixture | match |
| migration_utils_arc_space_icon_surrogate_range_recorded | migration_utils_arc_space_icon | hand-fixture | match |
| migration_utils_arc_space_icon_v2_missing_emoji_rides | migration_utils_arc_space_icon | hand-fixture | match |
| migration_utils_arc_space_icon_v2_non_empty_wins | migration_utils_arc_space_icon | hand-fixture | match |
| migration_utils_arc_space_theme_alpha_zero_null_color | migration_utils_arc_space_theme | hand-fixture | match |
| migration_utils_arc_space_theme_array_style_walks | migration_utils_arc_space_theme | hand-fixture | match |
| migration_utils_arc_space_theme_blended_gradient_order | migration_utils_arc_space_theme | hand-fixture | match |
| migration_utils_arc_space_theme_blended_single_leg_full | migration_utils_arc_space_theme | hand-fixture | match |
| migration_utils_arc_space_theme_cap_three_first | migration_utils_arc_space_theme | hand-fixture | match |
| migration_utils_arc_space_theme_dedup_identical_nodes | migration_utils_arc_space_theme | hand-fixture | match |
| migration_utils_arc_space_theme_depth_cap_32_found | migration_utils_arc_space_theme | hand-fixture | match |
| migration_utils_arc_space_theme_depth_cap_33_missed | migration_utils_arc_space_theme | hand-fixture | match |
| migration_utils_arc_space_theme_in_presence_typeof_split | migration_utils_arc_space_theme | hand-fixture | match |
| migration_utils_arc_space_theme_mid_hop_break_default | migration_utils_arc_space_theme | hand-fixture | match |
| migration_utils_arc_space_theme_no_custom_info_default | migration_utils_arc_space_theme | hand-fixture | match |
| migration_utils_arc_space_theme_null_style_default | migration_utils_arc_space_theme | hand-fixture | match |
| migration_utils_arc_space_theme_sand_overlay_in_map | migration_utils_arc_space_theme | hand-fixture | match |
| migration_utils_arc_space_theme_string_factor_unknown_overlay_null | migration_utils_arc_space_theme | hand-fixture | match |
| migration_utils_arc_space_theme_string_style_default | migration_utils_arc_space_theme | hand-fixture | match |
| migration_utils_arc_space_theme_visit_fallback_nested | migration_utils_arc_space_theme | hand-fixture | match |
| migration_utils_arc_space_title_empty_default_id_personal | migration_utils_arc_space_title | hand-fixture | match |
| migration_utils_arc_space_title_inert_payload_verbatim | migration_utils_arc_space_title | hand-fixture | match |
| migration_utils_arc_space_title_missing_default_id_personal | migration_utils_arc_space_title | hand-fixture | match |
| migration_utils_arc_space_title_missing_other_id_numbered | migration_utils_arc_space_title | hand-fixture | match |
| migration_utils_arc_space_title_near_miss_id_numbered | migration_utils_arc_space_title | hand-fixture | match |
| migration_utils_arc_space_title_tab_trimmed | migration_utils_arc_space_title | hand-fixture | match |
| migration_utils_arc_space_title_trimmed_wins | migration_utils_arc_space_title | hand-fixture | match |
| migration_utils_arc_space_title_whitespace_default_id_personal | migration_utils_arc_space_title | hand-fixture | match |
| migration_utils_arc_space_title_whitespace_other_id_numbered | migration_utils_arc_space_title | hand-fixture | match |
| migration_utils_bookmark_children_to_items_depth_32_processes | migration_utils_bookmark_children_to_items | hand-fixture | match |
| migration_utils_bookmark_children_to_items_depth_guard_33 | migration_utils_bookmark_children_to_items | hand-fixture | match |
| migration_utils_bookmark_children_to_items_folder_length_guard_empty | migration_utils_bookmark_children_to_items | hand-fixture | match |
| migration_utils_bookmark_children_to_items_folder_length_guard_nonempty | migration_utils_bookmark_children_to_items | hand-fixture | match |
| migration_utils_bookmark_children_to_items_nested_recursion | migration_utils_bookmark_children_to_items | hand-fixture | match |
| migration_utils_bookmark_children_to_items_title_fallback_identity | migration_utils_bookmark_children_to_items | hand-fixture | match |
| migration_utils_bookmark_children_to_items_type_bookmark_tab_leg | migration_utils_bookmark_children_to_items | hand-fixture | match |
| migration_utils_bookmark_children_to_items_type_other_skips | migration_utils_bookmark_children_to_items | hand-fixture | match |
| migration_utils_bookmark_children_to_items_type_undefined_tab_leg | migration_utils_bookmark_children_to_items | hand-fixture | match |
| migration_utils_bookmark_children_to_items_url_empty_no_push | migration_utils_bookmark_children_to_items | hand-fixture | match |
| migration_utils_bookmark_children_to_items_url_null_no_push | migration_utils_bookmark_children_to_items | hand-fixture | match |
| migration_utils_children_of_duplicate_last_wins | migration_utils_children_of | hand-fixture | match |
| migration_utils_children_of_fallback_insertion_order | migration_utils_children_of | hand-fixture | match |
| migration_utils_children_of_fixture_root_leg1 | migration_utils_children_of | hand-fixture | match |
| migration_utils_children_of_ingest_filter_string_id | migration_utils_children_of | hand-fixture | match |
| migration_utils_children_of_leg1_order_ghost_filter | migration_utils_children_of | hand-fixture | match |
| migration_utils_children_of_leg1_priority | migration_utils_children_of | hand-fixture | match |
| migration_utils_children_of_non_array_null | migration_utils_children_of | hand-fixture | match |
| migration_utils_children_of_non_array_object | migration_utils_children_of | hand-fixture | match |
| migration_utils_clamp_intensity_overflow_to_cap | migration_utils_clamp | hand-fixture | match |
| migration_utils_clamp_intensity_underflow_to_floor | migration_utils_clamp | hand-fixture | match |
| migration_utils_clamp_noise_overflow_to_cap | migration_utils_clamp | hand-fixture | match |
| migration_utils_clamp_noise_underflow_to_zero | migration_utils_clamp | hand-fixture | match |
| migration_utils_color_brightness_full_channel_100 | migration_utils_color_brightness | hand-fixture | match |
| migration_utils_color_brightness_mixed_78 | migration_utils_color_brightness | hand-fixture | match |
| migration_utils_color_brightness_nineties_35 | migration_utils_color_brightness | hand-fixture | match |
| migration_utils_color_brightness_one_step_down | migration_utils_color_brightness | hand-fixture | match |
| migration_utils_color_brightness_permutation_insensitive | migration_utils_color_brightness | hand-fixture | match |
| migration_utils_color_brightness_small_triple | migration_utils_color_brightness | hand-fixture | match |
| migration_utils_color_brightness_sub_unit_zero | migration_utils_color_brightness | hand-fixture | match |
| migration_utils_color_brightness_two_fifty_four_100 | migration_utils_color_brightness | hand-fixture | match |
| migration_utils_color_brightness_zero_all_black | migration_utils_color_brightness | hand-fixture | match |
| migration_utils_convert_data_absent_skips | migration_utils_convert | hand-fixture | match |
| migration_utils_convert_depth_32_processes | migration_utils_convert | hand-fixture | match |
| migration_utils_convert_depth_boundary_31_folder_pushed | migration_utils_convert | hand-fixture | match |
| migration_utils_convert_depth_boundary_32_no_push | migration_utils_convert | hand-fixture | match |
| migration_utils_convert_depth_guard_33 | migration_utils_convert | hand-fixture | match |
| migration_utils_convert_list_branch_empty | migration_utils_convert | hand-fixture | match |
| migration_utils_convert_list_branch_nonempty | migration_utils_convert | hand-fixture | match |
| migration_utils_convert_priority_tab_first | migration_utils_convert | hand-fixture | match |
| migration_utils_convert_renamed_equal_absent | migration_utils_convert | hand-fixture | match |
| migration_utils_convert_renamed_saved_none_true | migration_utils_convert | hand-fixture | match |
| migration_utils_convert_splitview_empty | migration_utils_convert | hand-fixture | match |
| migration_utils_convert_splitview_inline | migration_utils_convert | hand-fixture | match |
| migration_utils_convert_tab_construction | migration_utils_convert | hand-fixture | match |
| migration_utils_convert_title_chain_empty_saved_empty | migration_utils_convert | hand-fixture | match |
| migration_utils_convert_title_chain_saved_none | migration_utils_convert | hand-fixture | match |
| migration_utils_convert_title_chain_x | migration_utils_convert | hand-fixture | match |
| migration_utils_convert_url_null_no_push | migration_utils_convert | hand-fixture | match |
| migration_utils_filter_arc_plan_default_substitution | migration_utils_filter_arc_plan | hand-fixture | match |
| migration_utils_filter_arc_plan_empty_plan | migration_utils_filter_arc_plan | hand-fixture | match |
| migration_utils_filter_arc_plan_falsy_guard_empty | migration_utils_filter_arc_plan | hand-fixture | match |
| migration_utils_filter_arc_plan_falsy_guard_null | migration_utils_filter_arc_plan | hand-fixture | match |
| migration_utils_filter_arc_plan_multi_slot_independent | migration_utils_filter_arc_plan | hand-fixture | match |
| migration_utils_filter_arc_plan_no_match | migration_utils_filter_arc_plan | hand-fixture | match |
| migration_utils_filter_arc_plan_nullish_spaces_default | migration_utils_filter_arc_plan | hand-fixture | match |
| migration_utils_filter_arc_plan_profile_p1 | migration_utils_filter_arc_plan | hand-fixture | match |
| migration_utils_flatten_tabs_all_folders_empty | migration_utils_flatten_tabs | hand-fixture | match |
| migration_utils_flatten_tabs_anchor_inline_witness | migration_utils_flatten_tabs | hand-fixture | match |
| migration_utils_flatten_tabs_deep_three_levels | migration_utils_flatten_tabs | hand-fixture | match |
| migration_utils_flatten_tabs_empty_folder_dropped | migration_utils_flatten_tabs | hand-fixture | match |
| migration_utils_flatten_tabs_flat_passthrough | migration_utils_flatten_tabs | hand-fixture | match |
| migration_utils_flatten_tabs_mixed_order_passthrough | migration_utils_flatten_tabs | hand-fixture | match |
| migration_utils_flatten_tabs_nested_folders | migration_utils_flatten_tabs | hand-fixture | match |
| migration_utils_normalize_url_chrome_non_importable | migration_utils_normalize_url | hand-fixture | match |
| migration_utils_normalize_url_empty_string | migration_utils_normalize_url | hand-fixture | match |
| migration_utils_normalize_url_file_scheme | migration_utils_normalize_url | hand-fixture | match |
| migration_utils_normalize_url_ftp_scheme | migration_utils_normalize_url | hand-fixture | match |
| migration_utils_normalize_url_href_passthrough | migration_utils_normalize_url | hand-fixture | match |
| migration_utils_normalize_url_http_scheme | migration_utils_normalize_url | hand-fixture | match |
| migration_utils_normalize_url_https_scheme | migration_utils_normalize_url | hand-fixture | match |
| migration_utils_normalize_url_null_input | migration_utils_normalize_url | hand-fixture | match |
| migration_utils_normalize_url_throw_fold_none | migration_utils_normalize_url | hand-fixture | match |
| migration_utils_normalize_url_trim_leg | migration_utils_normalize_url | hand-fixture | match |
| migration_utils_normalize_url_whitespace_only | migration_utils_normalize_url | hand-fixture | match |
| migration_utils_of_profile_contrast_concrete_vs_default | migration_utils_of_profile | hand-fixture | match |
| migration_utils_of_profile_empty_matches_empty | migration_utils_of_profile | hand-fixture | match |
| migration_utils_of_profile_empty_not_replaced | migration_utils_of_profile | hand-fixture | match |
| migration_utils_of_profile_match_concrete | migration_utils_of_profile | hand-fixture | match |
| migration_utils_of_profile_match_default | migration_utils_of_profile | hand-fixture | match |
| migration_utils_of_profile_mismatch_concrete | migration_utils_of_profile | hand-fixture | match |
| migration_utils_of_profile_nullish_default | migration_utils_of_profile | hand-fixture | match |
| migration_utils_of_profile_nullish_other | migration_utils_of_profile | hand-fixture | match |
| migration_utils_pairs_empty_list | migration_utils_pairs | hand-fixture | match |
| migration_utils_pairs_even_pairs | migration_utils_pairs | hand-fixture | match |
| migration_utils_pairs_falsy_null_empty | migration_utils_pairs | hand-fixture | match |
| migration_utils_pairs_generic_numbers | migration_utils_pairs | hand-fixture | match |
| migration_utils_pairs_heterogeneous_values | migration_utils_pairs | hand-fixture | match |
| migration_utils_pairs_odd_tail_dropped | migration_utils_pairs | hand-fixture | match |
| migration_utils_pairs_single_dropped | migration_utils_pairs | hand-fixture | match |
| migration_utils_pairs_two_one_pair | migration_utils_pairs | hand-fixture | match |
| migration_utils_space_theme_from_arc_basic_shape_full | migration_utils_space_theme_from_arc | hand-fixture | match |
| migration_utils_space_theme_from_arc_empty_colors_fold | migration_utils_space_theme_from_arc | hand-fixture | match |
| migration_utils_space_theme_from_arc_entries_primary_index | migration_utils_space_theme_from_arc | hand-fixture | match |
| migration_utils_space_theme_from_arc_null_legs_hardcoded | migration_utils_space_theme_from_arc | hand-fixture | match |
| migration_utils_space_theme_from_arc_platform_macosx | migration_utils_space_theme_from_arc | hand-fixture | match |
| migration_utils_space_theme_from_arc_shared_lightness_first_color | migration_utils_space_theme_from_arc | hand-fixture | match |
| migration_utils_space_theme_from_arc_texture_type_known_overlay | migration_utils_space_theme_from_arc | hand-fixture | match |
| migration_utils_space_theme_from_arc_texture_type_null_overlay | migration_utils_space_theme_from_arc | hand-fixture | match |
| migration_utils_space_theme_from_arc_texture_type_unknown_overlay | migration_utils_space_theme_from_arc | hand-fixture | match |
| parent_ops_did_destroy_handle_varies | parent_ops_did_destroy | hand-fixture | match |
| parent_ops_did_destroy_typical | parent_ops_did_destroy | hand-fixture | match |
| parent_ops_observe_disable_picker | parent_ops_observe | hand-fixture | match |
| parent_ops_observe_disable_zap | parent_ops_observe | hand-fixture | match |
| parent_ops_observe_unknown_topic | parent_ops_observe | hand-fixture | match |
| parent_ops_observe_update | parent_ops_observe | hand-fixture | match |
| parent_ops_set_zap_bar_visible_full_show | parent_ops_set_zap_bar_visible | hand-fixture | match |
| parent_ops_set_zap_bar_visible_hide_with_bar | parent_ops_set_zap_bar_visible | hand-fixture | match |
| parent_ops_set_zap_bar_visible_hide_without_bar | parent_ops_set_zap_bar_visible | hand-fixture | match |
| parent_ops_set_zap_bar_visible_show_noop | parent_ops_set_zap_bar_visible | hand-fixture | match |
| parent_ops_set_zap_bar_visible_show_null_browser | parent_ops_set_zap_bar_visible | hand-fixture | match |
| parent_ops_set_zap_bar_visible_show_parent_present | parent_ops_set_zap_bar_visible | hand-fixture | match |
| pgo_training_accent_basic | pgo_training_accent | hand-fixture | match |
| pgo_training_accent_boost_accents | pgo_training_accent | hand-fixture | match |
| pgo_training_accent_edge_shift | pgo_training_accent | hand-fixture | match |
| pgo_training_boost_formula | pgo_training_boost | hand-fixture | match |
| pgo_training_boost_guard_skip | pgo_training_boost | hand-fixture | match |
| pgo_training_boost_one | pgo_training_boost | hand-fixture | match |
| pgo_training_boost_wrap | pgo_training_boost | hand-fixture | match |
| pgo_training_boost_zero | pgo_training_boost | hand-fixture | match |
| pgo_training_clear_boost_guard_pass | pgo_training_clear_boost | hand-fixture | match |
| pgo_training_clear_boost_guard_skip | pgo_training_clear_boost | hand-fixture | match |
| pgo_training_command_absent | pgo_training_command | hand-fixture | match |
| pgo_training_command_present | pgo_training_command | hand-fixture | match |
| pgo_training_enter_compact_mode_preference_false | pgo_training_enter_compact_mode | hand-fixture | match |
| pgo_training_enter_compact_mode_preference_true | pgo_training_enter_compact_mode | hand-fixture | match |
| pgo_training_leave_compact_mode_preference_off | pgo_training_leave_compact_mode | hand-fixture | match |
| pgo_training_leave_compact_mode_preference_on | pgo_training_leave_compact_mode | hand-fixture | match |
| pgo_training_log_basic | pgo_training_log | hand-fixture | match |
| pgo_training_log_edge_empty | pgo_training_log | hand-fixture | match |
| pgo_training_now_basic | pgo_training_now | hand-fixture | match |
| pgo_training_now_edge_zero | pgo_training_now | hand-fixture | match |
| pgo_training_page_basic | pgo_training_page | hand-fixture | match |
| pgo_training_page_edge_empty | pgo_training_page | hand-fixture | match |
| pgo_training_page_negative | pgo_training_page | hand-fixture | match |
| pgo_training_page_wrap | pgo_training_page | hand-fixture | match |
| pgo_training_toggle_compact_mode_basic | pgo_training_toggle_compact_mode | hand-fixture | match |
| pgo_training_top_browsing_context_none | pgo_training_top_browsing_context | hand-fixture | match |
| pgo_training_top_browsing_context_some | pgo_training_top_browsing_context | hand-fixture | match |
| pgo_training_training_pages_basic | pgo_training_training_pages | hand-fixture | match |
| pgo_training_training_pages_edge_empty_segments | pgo_training_training_pages | hand-fixture | match |
| pgo_training_training_pages_trim | pgo_training_training_pages | hand-fixture | match |
| pgo_training_training_pages_zero_truthy | pgo_training_training_pages | hand-fixture | match |
| pinned_tab_manager_add_pinned_tab_listener_empty_handler_kept | pinned_tab_manager_add_pinned_tab_listener | hand-fixture | match |
| pinned_tab_manager_add_pinned_tab_listener_first_push | pinned_tab_manager_add_pinned_tab_listener | hand-fixture | match |
| pinned_tab_manager_add_pinned_tab_listener_order_duplicates | pinned_tab_manager_add_pinned_tab_listener | hand-fixture | match |
| pinned_tab_manager_drag_indicator_cached_max_handle | pinned_tab_manager_drag_indicator | hand-fixture | match |
| pinned_tab_manager_drag_indicator_cached_shortcircuit | pinned_tab_manager_drag_indicator | hand-fixture | match |
| pinned_tab_manager_drag_indicator_fresh_ladder | pinned_tab_manager_drag_indicator | hand-fixture | match |
| pinned_tab_manager_edit_pinned_url_argument_wins_over_context | pinned_tab_manager_edit_pinned_url | hand-fixture | match |
| pinned_tab_manager_edit_pinned_url_context_fallback | pinned_tab_manager_edit_pinned_url | hand-fixture | match |
| pinned_tab_manager_edit_pinned_url_empty_spec_skips | pinned_tab_manager_edit_pinned_url | hand-fixture | match |
| pinned_tab_manager_edit_pinned_url_happy_path_full | pinned_tab_manager_edit_pinned_url | hand-fixture | match |
| pinned_tab_manager_edit_pinned_url_missing_tab_guard | pinned_tab_manager_edit_pinned_url | hand-fixture | match |
| pinned_tab_manager_edit_pinned_url_not_pinned_guard | pinned_tab_manager_edit_pinned_url | hand-fixture | match |
| pinned_tab_manager_edit_pinned_url_prompt_cancelled | pinned_tab_manager_edit_pinned_url | hand-fixture | match |
| pinned_tab_manager_edit_pinned_url_static_icon_wins | pinned_tab_manager_edit_pinned_url | hand-fixture | match |
| pinned_tab_manager_edit_pinned_url_unchanged_spec_skips | pinned_tab_manager_edit_pinned_url | hand-fixture | match |
| pinned_tab_manager_edit_pinned_url_uri_invalid_toasts | pinned_tab_manager_edit_pinned_url | hand-fixture | match |
| pinned_tab_manager_expanded_sidebar_mode_false_value | pinned_tab_manager_expanded_sidebar_mode | hand-fixture | match |
| pinned_tab_manager_expanded_sidebar_mode_null_absent | pinned_tab_manager_expanded_sidebar_mode | hand-fixture | match |
| pinned_tab_manager_expanded_sidebar_mode_true_exact | pinned_tab_manager_expanded_sidebar_mode | hand-fixture | match |
| pinned_tab_manager_expanded_sidebar_mode_true_upper_strict | pinned_tab_manager_expanded_sidebar_mode | hand-fixture | match |
| pinned_tab_manager_get_tab_state_empty_raw | pinned_tab_manager_get_tab_state | hand-fixture | match |
| pinned_tab_manager_get_tab_state_json_like_raw | pinned_tab_manager_get_tab_state | hand-fixture | match |
| pinned_tab_manager_get_tab_state_order_witness | pinned_tab_manager_get_tab_state | hand-fixture | match |
| pinned_tab_manager_get_tab_state_unicode_raw | pinned_tab_manager_get_tab_state | hand-fixture | match |
| pinned_tab_manager_log_emit_leg_single | pinned_tab_manager_log | hand-fixture | match |
| pinned_tab_manager_log_empty_message_prefix_only | pinned_tab_manager_log | hand-fixture | match |
| pinned_tab_manager_log_guard_off_silence | pinned_tab_manager_log | hand-fixture | match |
| pinned_tab_manager_log_guard_on_prefix_verbatim | pinned_tab_manager_log | hand-fixture | match |
| pinned_tab_manager_log_interpolation_unicode | pinned_tab_manager_log | hand-fixture | match |
| pinned_tab_manager_max_essential_tabs_default_twelve | pinned_tab_manager_max_essential_tabs | hand-fixture | match |
| pinned_tab_manager_max_essential_tabs_extreme_i32 | pinned_tab_manager_max_essential_tabs | hand-fixture | match |
| pinned_tab_manager_max_essential_tabs_negative_value | pinned_tab_manager_max_essential_tabs | hand-fixture | match |
| pinned_tab_manager_max_essential_tabs_passthrough_zero | pinned_tab_manager_max_essential_tabs | hand-fixture | match |
| pinned_tab_manager_on_pinned_tab_event_case_sensitive_arms | pinned_tab_manager_on_pinned_tab_event | hand-fixture | match |
| pinned_tab_manager_on_pinned_tab_event_default_warns | pinned_tab_manager_on_pinned_tab_event | hand-fixture | match |
| pinned_tab_manager_on_pinned_tab_event_disabled_guard | pinned_tab_manager_on_pinned_tab_event | hand-fixture | match |
| pinned_tab_manager_on_pinned_tab_event_tab_pinned_attaches | pinned_tab_manager_on_pinned_tab_event | hand-fixture | match |
| pinned_tab_manager_on_pinned_tab_event_tab_unpinned_with_listener | pinned_tab_manager_on_pinned_tab_event | hand-fixture | match |
| pinned_tab_manager_on_pinned_tab_event_tab_unpinned_without_listener | pinned_tab_manager_on_pinned_tab_event | hand-fixture | match |
| pinned_tab_manager_on_reset_pin_button_mouse_out_delete_from_none | pinned_tab_manager_on_reset_pin_button_mouse_out | hand-fixture | match |
| pinned_tab_manager_on_reset_pin_button_mouse_out_delete_from_set | pinned_tab_manager_on_reset_pin_button_mouse_out | hand-fixture | match |
| pinned_tab_manager_on_reset_pin_button_mouse_out_sublabel_false_verbatim | pinned_tab_manager_on_reset_pin_button_mouse_out | hand-fixture | match |
| pinned_tab_manager_on_reset_pin_button_mouse_over_accel_receives_event | pinned_tab_manager_on_reset_pin_button_mouse_over | hand-fixture | match |
| pinned_tab_manager_on_reset_pin_button_mouse_over_overwrite_previous | pinned_tab_manager_on_reset_pin_button_mouse_over | hand-fixture | match |
| pinned_tab_manager_on_reset_pin_button_mouse_over_set_from_none | pinned_tab_manager_on_reset_pin_button_mouse_over | hand-fixture | match |
| pinned_tab_manager_on_tab_click_button_two_zero | pinned_tab_manager_on_tab_click | hand-fixture | match |
| pinned_tab_manager_on_tab_click_delegation_flow_handles | pinned_tab_manager_on_tab_click | hand-fixture | match |
| pinned_tab_manager_on_tab_click_full_path_false | pinned_tab_manager_on_tab_click | hand-fixture | match |
| pinned_tab_manager_on_tab_click_full_path_true | pinned_tab_manager_on_tab_click | hand-fixture | match |
| pinned_tab_manager_on_tab_click_no_tab_zero | pinned_tab_manager_on_tab_click | hand-fixture | match |
| pinned_tab_manager_on_tab_click_wrong_button_zero | pinned_tab_manager_on_tab_click | hand-fixture | match |
| pinned_tab_manager_on_tab_icon_changed_essential_empty_url | pinned_tab_manager_on_tab_icon_changed | hand-fixture | match |
| pinned_tab_manager_on_tab_icon_changed_essential_null_url | pinned_tab_manager_on_tab_icon_changed | hand-fixture | match |
| pinned_tab_manager_on_tab_icon_changed_essential_url_unicode | pinned_tab_manager_on_tab_icon_changed | hand-fixture | match |
| pinned_tab_manager_on_tab_icon_changed_essential_with_url | pinned_tab_manager_on_tab_icon_changed | hand-fixture | match |
| pinned_tab_manager_on_tab_icon_changed_non_essential | pinned_tab_manager_on_tab_icon_changed | hand-fixture | match |
| pinned_tab_manager_on_tab_label_changed_family_pin_distinct | pinned_tab_manager_on_tab_label_changed | hand-fixture | match |
| pinned_tab_manager_on_tab_label_changed_handle_flow_max | pinned_tab_manager_on_tab_label_changed | hand-fixture | match |
| pinned_tab_manager_on_tab_label_changed_typical | pinned_tab_manager_on_tab_label_changed | hand-fixture | match |
| pinned_tab_manager_remove_tab_containers_dragover_class_absent_indicator | pinned_tab_manager_remove_tab_containers_dragover_class | hand-fixture | match |
| pinned_tab_manager_remove_tab_containers_dragover_class_full_arm | pinned_tab_manager_remove_tab_containers_dragover_class | hand-fixture | match |
| pinned_tab_manager_remove_tab_containers_dragover_class_hidden_guard | pinned_tab_manager_remove_tab_containers_dragover_class | hand-fixture | match |
| pinned_tab_manager_remove_tab_containers_dragover_class_hidden_guard_absent | pinned_tab_manager_remove_tab_containers_dragover_class | hand-fixture | match |
| pinned_tab_manager_reset_pin_changed_url_guard_short_circuit | pinned_tab_manager_reset_pin_changed_url | hand-fixture | match |
| pinned_tab_manager_reset_pin_changed_url_handle_flow_zero | pinned_tab_manager_reset_pin_changed_url | hand-fixture | match |
| pinned_tab_manager_reset_pin_changed_url_trio_full | pinned_tab_manager_reset_pin_changed_url | hand-fixture | match |
| profile_migrators_brand_image_literal | profile_migrators_brand_image | hand-fixture | match |
| profile_migrators_display_name_l10n_id_literal | profile_migrators_display_name_l10n_id | hand-fixture | match |
| profile_migrators_key_literal | profile_migrators_key | hand-fixture | match |
| routing_add_route_for_selected_empty_selection | routing_add_route_for_selected | hand-fixture | match |
| routing_add_route_for_selected_metachar_passthrough | routing_add_route_for_selected | hand-fixture | match |
| routing_add_route_for_selected_single_tab | routing_add_route_for_selected | hand-fixture | match |
| routing_add_route_for_selected_three_tabs | routing_add_route_for_selected | hand-fixture | match |
| routing_add_route_for_selected_two_tabs | routing_add_route_for_selected | hand-fixture | match |
| routing_get_empty_route_factory | routing_get_empty_route | hand-fixture | match |
| routing_get_empty_route_second_uuid | routing_get_empty_route | hand-fixture | match |
| routing_get_route_empty_list | routing_get_route | hand-fixture | match |
| routing_get_route_found | routing_get_route | hand-fixture | match |
| routing_get_route_missing | routing_get_route | hand-fixture | match |
| routing_is_displaying_workspace_active_mismatch | routing_is_displaying_workspace | hand-fixture | match |
| routing_is_displaying_workspace_active_null | routing_is_displaying_workspace | hand-fixture | match |
| routing_is_displaying_workspace_closed | routing_is_displaying_workspace | hand-fixture | match |
| routing_is_displaying_workspace_full_match | routing_is_displaying_workspace | hand-fixture | match |
| routing_is_displaying_workspace_startup_not_ready | routing_is_displaying_workspace | hand-fixture | match |
| routing_is_displaying_workspace_toolbar_absent | routing_is_displaying_workspace | hand-fixture | match |
| routing_is_displaying_workspace_win_null | routing_is_displaying_workspace | hand-fixture | match |
| routing_is_displaying_workspace_workspaces_disabled | routing_is_displaying_workspace | hand-fixture | match |
| routing_is_route_matching_contains | routing_is_route_matching | hand-fixture | match |
| routing_is_route_matching_contains_miss | routing_is_route_matching | hand-fixture | match |
| routing_is_route_matching_empty_reference | routing_is_route_matching | hand-fixture | match |
| routing_is_route_matching_equal_to | routing_is_route_matching | hand-fixture | match |
| routing_is_route_matching_equal_to_miss | routing_is_route_matching | hand-fixture | match |
| routing_is_route_matching_regex_invalid | routing_is_route_matching | hand-fixture | match |
| routing_is_route_matching_regex_original_subject | routing_is_route_matching | hand-fixture | match |
| routing_is_route_matching_route_null | routing_is_route_matching | hand-fixture | match |
| routing_is_route_matching_unknown_type | routing_is_route_matching | hand-fixture | match |
| routing_is_route_matching_uri_null | routing_is_route_matching | hand-fixture | match |
| routing_is_space_route_empty_string | routing_is_space_route | hand-fixture | match |
| routing_is_space_route_little_window | routing_is_space_route | hand-fixture | match |
| routing_is_space_route_most_recent | routing_is_space_route | hand-fixture | match |
| routing_is_space_route_uuid | routing_is_space_route | hand-fixture | match |
| routing_normalize_url_double_slash_tail | routing_normalize_url | hand-fixture | match |
| routing_normalize_url_empty | routing_normalize_url | hand-fixture | match |
| routing_normalize_url_http_www | routing_normalize_url | hand-fixture | match |
| routing_normalize_url_https | routing_normalize_url | hand-fixture | match |
| routing_normalize_url_no_protocol | routing_normalize_url | hand-fixture | match |
| routing_normalize_url_none | routing_normalize_url | hand-fixture | match |
| routing_normalize_url_trim | routing_normalize_url | hand-fixture | match |
| routing_normalize_url_upper_protocol | routing_normalize_url | hand-fixture | match |
| routing_on_add_selected_to_routing_empty_selection | routing_on_add_selected_to_routing | hand-fixture | match |
| routing_on_add_selected_to_routing_multiselected | routing_on_add_selected_to_routing | hand-fixture | match |
| routing_on_add_selected_to_routing_single_context | routing_on_add_selected_to_routing | hand-fixture | match |
| routing_on_after_add_tab_before_without_route | routing_on_after_add_tab | hand-fixture | match |
| routing_on_after_add_tab_full_chain | routing_on_after_add_tab | hand-fixture | match |
| routing_on_after_add_tab_no_before | routing_on_after_add_tab | hand-fixture | match |
| routing_on_before_add_tab_external_default | routing_on_before_add_tab | hand-fixture | match |
| routing_on_before_add_tab_invalid_regex_continues | routing_on_before_add_tab | hand-fixture | match |
| routing_on_before_add_tab_most_recent_break | routing_on_before_add_tab | hand-fixture | match |
| routing_on_before_add_tab_skip_branch | routing_on_before_add_tab | hand-fixture | match |
| routing_on_before_add_tab_workspace_found | routing_on_before_add_tab | hand-fixture | match |
| routing_on_before_add_tab_workspace_missing | routing_on_before_add_tab | hand-fixture | match |
| routing_open_space_routing_settings_absent | routing_open_space_routing_settings | hand-fixture | match |
| routing_open_space_routing_settings_fires | routing_open_space_routing_settings | hand-fixture | match |
| routing_route_startup_tab_absent | routing_route_startup_tab | hand-fixture | match |
| routing_route_startup_tab_found | routing_route_startup_tab | hand-fixture | match |
| routing_route_uri_external_default | routing_route_uri | hand-fixture | match |
| routing_route_uri_first_match | routing_route_uri | hand-fixture | match |
| routing_route_uri_invalid_regex_continues | routing_route_uri | hand-fixture | match |
| routing_route_uri_most_recent_fallback | routing_route_uri | hand-fixture | match |
| routing_route_uri_second_match | routing_route_uri | hand-fixture | match |
| routing_route_uri_uri_null_external | routing_route_uri | hand-fixture | match |
| routing_should_defer_tab_selection_defer | routing_should_defer_tab_selection | hand-fixture | match |
| routing_should_defer_tab_selection_not_found | routing_should_defer_tab_selection | hand-fixture | match |
| routing_should_defer_tab_selection_not_recent | routing_should_defer_tab_selection | hand-fixture | match |
| routing_should_defer_tab_selection_same_workspace | routing_should_defer_tab_selection | hand-fixture | match |
| routing_should_redirect_navigation_no_target | routing_should_redirect_navigation | hand-fixture | match |
| routing_should_redirect_navigation_null_current | routing_should_redirect_navigation | hand-fixture | match |
| routing_should_redirect_navigation_target_found | routing_should_redirect_navigation | hand-fixture | match |
| routing_should_skip_processing_none | routing_should_skip_processing | hand-fixture | match |
| routing_should_skip_processing_pinned | routing_should_skip_processing | hand-fixture | match |
| routing_should_skip_processing_restored | routing_should_skip_processing | hand-fixture | match |
| routing_should_skip_processing_restored_external | routing_should_skip_processing | hand-fixture | match |
| routing_should_skip_processing_skip_route | routing_should_skip_processing | hand-fixture | match |
| routing_should_skip_processing_tab_group | routing_should_skip_processing | hand-fixture | match |
| routing_should_use_route_container_external_wins | routing_should_use_route_container | hand-fixture | match |
| routing_should_use_route_container_null_coalesces_zero | routing_should_use_route_container | hand-fixture | match |
| routing_should_use_route_container_null_vs_source | routing_should_use_route_container | hand-fixture | match |
| routing_should_use_route_container_number_match | routing_should_use_route_container | hand-fixture | match |
| routing_should_use_route_container_number_mismatch | routing_should_use_route_container | hand-fixture | match |
| routing_should_use_route_container_undefined | routing_should_use_route_container | hand-fixture | match |
| routing_should_use_route_container_workspaces_absent | routing_should_use_route_container | hand-fixture | match |
| routing_takes_external_constant_true | routing_takes_external | hand-fixture | match |
| routing_update_tab_close_count_state_typical | routing_update_tab_close_count_state | hand-fixture | match |
| routing_update_tab_close_count_state_zero | routing_update_tab_close_count_state | hand-fixture | match |
| rss_provider_build_item_limit_options_all_unchecked_none | rss_provider_build_item_limit_options | hand-fixture | match |
| rss_provider_build_item_limit_options_args_per_entry | rss_provider_build_item_limit_options | hand-fixture | match |
| rss_provider_build_item_limit_options_boundary_last | rss_provider_build_item_limit_options | hand-fixture | match |
| rss_provider_build_item_limit_options_checked_ten | rss_provider_build_item_limit_options | hand-fixture | match |
| rss_provider_build_item_limit_options_composition | rss_provider_build_item_limit_options | hand-fixture | match |
| rss_provider_build_item_limit_options_entries_order | rss_provider_build_item_limit_options | hand-fixture | match |
| rss_provider_build_item_limit_options_l10n_verbatim | rss_provider_build_item_limit_options | hand-fixture | match |
| rss_provider_build_radio_option_args_none | rss_provider_build_radio_option | hand-fixture | match |
| rss_provider_build_radio_option_checked_none_false | rss_provider_build_radio_option | hand-fixture | match |
| rss_provider_build_radio_option_checked_true | rss_provider_build_radio_option | hand-fixture | match |
| rss_provider_build_radio_option_checked_zero_true | rss_provider_build_radio_option | hand-fixture | match |
| rss_provider_build_radio_option_key_verbatim | rss_provider_build_radio_option | hand-fixture | match |
| rss_provider_build_radio_option_mismatch_false | rss_provider_build_radio_option | hand-fixture | match |
| rss_provider_build_radio_option_record_shape | rss_provider_build_radio_option | hand-fixture | match |
| rss_provider_build_radio_option_type_verbatim | rss_provider_build_radio_option | hand-fixture | match |
| rss_provider_build_time_range_options_all_time_checked_zero | rss_provider_build_time_range_options | hand-fixture | match |
| rss_provider_build_time_range_options_all_time_first | rss_provider_build_time_range_options | hand-fixture | match |
| rss_provider_build_time_range_options_checked_per_entry | rss_provider_build_time_range_options | hand-fixture | match |
| rss_provider_build_time_range_options_count_seven | rss_provider_build_time_range_options | hand-fixture | match |
| rss_provider_build_time_range_options_days_branch | rss_provider_build_time_range_options | hand-fixture | match |
| rss_provider_build_time_range_options_entries_strictly_increasing | rss_provider_build_time_range_options | hand-fixture | match |
| rss_provider_build_time_range_options_entry_ms_values | rss_provider_build_time_range_options | hand-fixture | match |
| rss_provider_build_time_range_options_hours_branch | rss_provider_build_time_range_options | hand-fixture | match |
| rss_provider_build_time_range_options_separator_index_one | rss_provider_build_time_range_options | hand-fixture | match |
| rss_provider_fetch_items_repeated_stable | rss_provider_fetch_items | hand-fixture | match |
| rss_provider_fetch_items_single_err | rss_provider_fetch_items | hand-fixture | match |
| rss_provider_fetch_items_sweep_no_side_effects | rss_provider_fetch_items | hand-fixture | match |
| rss_provider_get_metadata_repeated_stable | rss_provider_get_metadata | hand-fixture | match |
| rss_provider_get_metadata_single_err | rss_provider_get_metadata | hand-fixture | match |
| rss_provider_get_metadata_sweep_no_side_effects | rss_provider_get_metadata | hand-fixture | match |
| rss_provider_options_feedurl_no_options_leg | rss_provider_options | hand-fixture | match |
| rss_provider_options_feedurl_shape | rss_provider_options | hand-fixture | match |
| rss_provider_options_ids_verbatim | rss_provider_options | hand-fixture | match |
| rss_provider_options_item_limit_nested | rss_provider_options | hand-fixture | match |
| rss_provider_options_keys | rss_provider_options | hand-fixture | match |
| rss_provider_options_three_entries | rss_provider_options | hand-fixture | match |
| rss_provider_options_time_range_nested | rss_provider_options | hand-fixture | match |
| rss_provider_serialize_distinct_states | rss_provider_serialize | hand-fixture | match |
| rss_provider_serialize_identity_passthrough | rss_provider_serialize | hand-fixture | match |
| rss_provider_serialize_untouched_roundtrip | rss_provider_serialize | hand-fixture | match |
| rss_provider_serialize_wrapper_shape | rss_provider_serialize | hand-fixture | match |
| rss_provider_serialize_zero_and_max | rss_provider_serialize | hand-fixture | match |
| search_input_absent | search_input | hand-fixture | match |
| search_input_present | search_input | hand-fixture | match |
| sections_boosts_boost_key | boosts_boost_key | hand-fixture | match |
| sections_boosts_boost_key_empty_id | boosts_boost_key | hand-fixture | match |
| sections_boosts_dispatch | boosts_on_search_changed | hand-fixture | match |
| sections_boosts_row_click_disabled | boosts_on_row_click | hand-fixture | match |
| sections_boosts_row_click_enabled | boosts_on_row_click | hand-fixture | match |
| sections_boosts_search_placeholder_l10n | boosts_search_placeholder_l10n_id | hand-fixture | match |
| sections_downloads_active_types_empty_groups | downloads_active_types | hand-fixture | match |
| sections_downloads_active_types_mixed | downloads_active_types | hand-fixture | match |
| sections_downloads_batch_ended_flips | downloads_on_download_batch_ended | hand-fixture | match |
| sections_downloads_batch_ended_idempotent | downloads_on_download_batch_ended | hand-fixture | match |
| sections_downloads_batch_starting_flip | downloads_on_download_batch_starting | hand-fixture | match |
| sections_downloads_batch_starting_idempotent | downloads_on_download_batch_starting | hand-fixture | match |
| sections_downloads_changed_dispatch | downloads_on_download_changed | hand-fixture | match |
| sections_downloads_file_empty_path | downloads_file | hand-fixture | match |
| sections_downloads_file_normal_path | downloads_file | hand-fixture | match |
| sections_downloads_file_type_null_group | downloads_file_type | hand-fixture | match |
| sections_downloads_file_type_string_group | downloads_file_type | hand-fixture | match |
| sections_downloads_filter_title_l10n | downloads_filter_title_l10n_id | hand-fixture | match |
| sections_downloads_filters_reset_incremented | downloads_on_filters_changed | hand-fixture | match |
| sections_downloads_filters_reset_twin | downloads_on_filters_changed | hand-fixture | match |
| sections_downloads_has_file_deleted | downloads_has_file | hand-fixture | match |
| sections_downloads_has_file_true | downloads_has_file | hand-fixture | match |
| sections_downloads_is_missing_clean | downloads_is_missing | hand-fixture | match |
| sections_downloads_is_missing_conjunction | downloads_is_missing | hand-fixture | match |
| sections_downloads_is_pending_canceled_partial | downloads_is_pending | hand-fixture | match |
| sections_downloads_is_pending_running | downloads_is_pending | hand-fixture | match |
| sections_downloads_is_pending_stopped | downloads_is_pending | hand-fixture | match |
| sections_downloads_join_status_single_part | downloads_join_status | hand-fixture | match |
| sections_downloads_join_status_two_parts | downloads_join_status | hand-fixture | match |
| sections_downloads_on_list_scrolled_to_end_at_limit | downloads_on_list_scrolled_to_end | hand-fixture | match |
| sections_downloads_on_list_scrolled_to_end_below_limit | downloads_on_list_scrolled_to_end | hand-fixture | match |
| sections_downloads_on_list_scrolled_to_end_saturating | downloads_on_list_scrolled_to_end | hand-fixture | match |
| sections_downloads_opens_when_done_both_true | downloads_opens_when_done | hand-fixture | match |
| sections_downloads_opens_when_done_no_launch | downloads_opens_when_done | hand-fixture | match |
| sections_downloads_opens_when_done_stopped | downloads_opens_when_done | hand-fixture | match |
| sections_downloads_render_cancel_button | downloads_render_cancel_button | hand-fixture | match |
| sections_downloads_render_progress_ring_default | downloads_render_progress_ring | hand-fixture | match |
| sections_downloads_render_progress_ring_exact | downloads_render_progress_ring | hand-fixture | match |
| sections_downloads_render_progress_ring_rounded | downloads_render_progress_ring | hand-fixture | match |
| sections_downloads_render_show_button_macos | downloads_render_show_button | hand-fixture | match |
| sections_downloads_render_show_button_other | downloads_render_show_button | hand-fixture | match |
| sections_downloads_render_subtitle_open_when_done | downloads_render_subtitle | hand-fixture | match |
| sections_downloads_render_subtitle_status_text | downloads_render_subtitle | hand-fixture | match |
| sections_downloads_schedule_allowed | downloads_schedule_update | hand-fixture | match |
| sections_downloads_schedule_suppressed | downloads_schedule_update | hand-fixture | match |
| sections_downloads_search_placeholder_l10n | downloads_search_placeholder_l10n_id | hand-fixture | match |
| sections_downloads_search_reset_from_50 | downloads_on_search_changed | hand-fixture | match |
| sections_downloads_search_reset_incremented | downloads_on_search_changed | hand-fixture | match |
| sections_downloads_show_in_folder_guard_false | downloads_show_in_folder | hand-fixture | match |
| sections_downloads_show_in_folder_happy | downloads_show_in_folder | hand-fixture | match |
| sections_downloads_tab_menu_static | downloads_tab_menu | hand-fixture | match |
| sections_downloads_toggle_read_true | downloads_toggle_open_when_done | hand-fixture | match |
| sections_downloads_toggle_read_false | downloads_toggle_open_when_done | hand-fixture | match |
| sections_downloads_cancel_full_chain | downloads_cancel_download | hand-fixture | match |
| sections_downloads_open_guard_false | downloads_open_download | hand-fixture | match |
| sections_downloads_open_happy | downloads_open_download | hand-fixture | match |
| sections_downloads_delete_flag_true | downloads_delete_download_file | hand-fixture | match |
| sections_downloads_delete_flag_false | downloads_delete_download_file | hand-fixture | match |
| sections_downloads_hide_ok_variant | downloads_hide_download | hand-fixture | match |
| sections_downloads_hide_err_discarded | downloads_hide_download | hand-fixture | match |
| sections_downloads_enabled_pause | downloads_is_action_enabled | hand-fixture | match |
| sections_downloads_enabled_resume | downloads_is_action_enabled | hand-fixture | match |
| sections_downloads_enabled_open | downloads_is_action_enabled | hand-fixture | match |
| sections_downloads_enabled_copy_link | downloads_is_action_enabled | hand-fixture | match |
| sections_downloads_enabled_unblock | downloads_is_action_enabled | hand-fixture | match |
| sections_downloads_enabled_delete_short_circuit | downloads_is_action_enabled | hand-fixture | match |
| sections_downloads_enabled_delete_false_chain | downloads_is_action_enabled | hand-fixture | match |
| sections_downloads_enabled_default_unknown | downloads_is_action_enabled | hand-fixture | match |
| sections_downloads_action_open | downloads_do_action | hand-fixture | match |
| sections_downloads_action_copy | downloads_do_action | hand-fixture | match |
| sections_downloads_action_copy_link | downloads_do_action | hand-fixture | match |
| sections_downloads_action_show | downloads_do_action | hand-fixture | match |
| sections_downloads_action_pause | downloads_do_action | hand-fixture | match |
| sections_downloads_action_resume | downloads_do_action | hand-fixture | match |
| sections_downloads_action_unblock | downloads_do_action | hand-fixture | match |
| sections_downloads_action_hide | downloads_do_action | hand-fixture | match |
| sections_downloads_action_delete | downloads_do_action | hand-fixture | match |
| sections_downloads_action_unknown_noop | downloads_do_action | hand-fixture | match |
| sections_downloads_copy_file_guard_false | downloads_copy_file | hand-fixture | match |
| sections_downloads_copy_file_happy | downloads_copy_file | hand-fixture | match |
| sections_downloads_copy_file_alt_handles | downloads_copy_file | hand-fixture | match |
| sections_downloads_when_cutoff_negative_days | downloads_when_cutoff | hand-fixture | match |
| sections_downloads_when_cutoff_null_days | downloads_when_cutoff | hand-fixture | match |
| sections_downloads_when_cutoff_seven_days | downloads_when_cutoff | hand-fixture | match |
| sections_downloads_when_cutoff_zero_days | downloads_when_cutoff | hand-fixture | match |
| sections_downloads_action_shown_case_sensitive | downloads_is_action_shown | hand-fixture | match |
| sections_downloads_action_shown_default_empty | downloads_is_action_shown | hand-fixture | match |
| sections_downloads_action_shown_pause_open | downloads_is_action_shown | hand-fixture | match |
| sections_downloads_action_shown_pause_stopped | downloads_is_action_shown | hand-fixture | match |
| sections_downloads_action_shown_resume_both | downloads_is_action_shown | hand-fixture | match |
| sections_downloads_action_shown_resume_no_partial | downloads_is_action_shown | hand-fixture | match |
| sections_downloads_action_shown_unblock_blocked | downloads_is_action_shown | hand-fixture | match |
| sections_downloads_added_absent_insert_pushes | downloads_on_download_added | hand-fixture | match |
| sections_downloads_added_found_splices | downloads_on_download_added | hand-fixture | match |
| sections_downloads_added_not_found_pushes | downloads_on_download_added | hand-fixture | match |
| sections_downloads_added_zero_falsy_pushes | downloads_on_download_added | hand-fixture | match |
| sections_downloads_compute_visible_cutoff_skip | downloads_compute_visible | hand-fixture | match |
| sections_downloads_compute_visible_empty_list | downloads_compute_visible | hand-fixture | match |
| sections_downloads_compute_visible_push_then_check | downloads_compute_visible | hand-fixture | match |
| sections_downloads_compute_visible_query_gate | downloads_compute_visible | hand-fixture | match |
| sections_downloads_compute_visible_reverse | downloads_compute_visible | hand-fixture | match |
| sections_downloads_compute_visible_types_filter | downloads_compute_visible | hand-fixture | match |
| sections_downloads_disconnected_both_absent | downloads_disconnected_callback | hand-fixture | match |
| sections_downloads_disconnected_data_only | downloads_disconnected_callback | hand-fixture | match |
| sections_downloads_disconnected_full_order | downloads_disconnected_callback | hand-fixture | match |
| sections_downloads_disconnected_menu_only | downloads_disconnected_callback | hand-fixture | match |
| sections_downloads_file_name_empty_path_url | downloads_file_name | hand-fixture | match |
| sections_downloads_file_name_path_seam | downloads_file_name | hand-fixture | match |
| sections_downloads_file_name_space_path_truthy | downloads_file_name | hand-fixture | match |
| sections_downloads_icon_slash_truthy | downloads_icon_url | hand-fixture | match |
| sections_downloads_icon_template_failed | downloads_icon_url | hand-fixture | match |
| sections_downloads_icon_template_succeeded | downloads_icon_url | hand-fixture | match |
| sections_downloads_icon_unknown_empty | downloads_icon_url | hand-fixture | match |
| sections_downloads_matches_both_miss | downloads_matches_query | hand-fixture | match |
| sections_downloads_matches_empty_query | downloads_matches_query | hand-fixture | match |
| sections_downloads_matches_name_hit | downloads_matches_query | hand-fixture | match |
| sections_downloads_matches_url_hit | downloads_matches_query | hand-fixture | match |
| sections_downloads_removed_found_splices | downloads_on_download_removed | hand-fixture | match |
| sections_downloads_removed_match_hides_menu | downloads_on_download_removed | hand-fixture | match |
| sections_downloads_removed_match_null_menu_skips | downloads_on_download_removed | hand-fixture | match |
| sections_downloads_removed_not_found | downloads_on_download_removed | hand-fixture | match |
| sections_downloads_removed_null_never_matches_zero | downloads_on_download_removed | hand-fixture | match |
| sections_downloads_shown_three_legs | downloads_on_shown | hand-fixture | match |
| sections_downloads_updated_double_gate_order | downloads_updated | hand-fixture | match |
| sections_downloads_updated_err_logs | downloads_updated | hand-fixture | match |
| sections_downloads_updated_gate_filters | downloads_updated | hand-fixture | match |
| sections_downloads_updated_super_first | downloads_updated | hand-fixture | match |
| sections_history_active_days_default | history_active_days_old | hand-fixture | match |
| sections_history_active_days_set | history_active_days_old | hand-fixture | match |
| sections_history_active_sort_fallback | history_active_sort | hand-fixture | match |
| sections_history_active_sort_hit | history_active_sort | hand-fixture | match |
| sections_history_count_flat | history_count_visits | hand-fixture | match |
| sections_history_count_grouped | history_count_visits | hand-fixture | match |
| sections_history_delegation | history_on_search_changed | hand-fixture | match |
| sections_history_filter_title_l10n | history_filter_title_l10n_id | hand-fixture | match |
| sections_history_format_day_absolute | history_format_day | hand-fixture | match |
| sections_history_format_day_relative | history_format_day | hand-fixture | match |
| sections_history_format_url_plain | history_format_url | hand-fixture | match |
| sections_history_format_url_scheme_only | history_format_url | hand-fixture | match |
| sections_history_format_url_scheme_trailing | history_format_url | hand-fixture | match |
| sections_history_render_empty_closed | history_render_empty | hand-fixture | match |
| sections_history_render_empty_plain | history_render_empty | hand-fixture | match |
| sections_history_render_group_header_day | history_render_group_header | hand-fixture | match |
| sections_history_render_group_header_day_zero | history_render_group_header | hand-fixture | match |
| sections_history_render_group_header_site | history_render_group_header | hand-fixture | match |
| sections_history_render_group_header_site_empty | history_render_group_header | hand-fixture | match |
| sections_history_render_items_flat_empty | history_render_items | hand-fixture | match |
| sections_history_render_items_flat_group | history_render_items | hand-fixture | match |
| sections_history_render_items_grouped_empty_group | history_render_items | hand-fixture | match |
| sections_history_render_items_grouped_two | history_render_items | hand-fixture | match |
| sections_history_render_items_null | history_render_items | hand-fixture | match |
| sections_history_render_visits_empty | history_render_visits | hand-fixture | match |
| sections_history_render_visits_flat_two | history_render_visits | hand-fixture | match |
| sections_history_render_visits_single | history_render_visits | hand-fixture | match |
| sections_history_reset_fetch | history_reset_and_fetch | hand-fixture | match |
| sections_history_reset_idempotent | history_reset_and_fetch | hand-fixture | match |
| sections_history_scrolled_exhausted | history_on_list_scrolled_to_end | hand-fixture | match |
| sections_history_scrolled_increment | history_on_list_scrolled_to_end | hand-fixture | match |
| sections_history_scrolled_no_query | history_on_list_scrolled_to_end | hand-fixture | match |
| sections_history_search_placeholder_l10n | history_search_placeholder_l10n_id | hand-fixture | match |
| sections_history_showing_closed_false | history_showing_closed | hand-fixture | match |
| sections_history_showing_closed_true | history_showing_closed | hand-fixture | match |
| sections_history_tabs_by_day_order | history_tabs_by_day | hand-fixture | match |
| sections_history_tabs_by_day_single | history_tabs_by_day | hand-fixture | match |
| sections_history_visit_key | history_visit_key | hand-fixture | match |
| sections_history_without_closed_id_drop | history_without_closed_id | hand-fixture | match |
| sections_history_without_closed_id_keep_all | history_without_closed_id | hand-fixture | match |
| sections_history_without_url_flat | history_without_url | hand-fixture | match |
| sections_history_without_url_grouped | history_without_url | hand-fixture | match |
| sections_media_dispatch | media_on_filters_changed | hand-fixture | match |
| sections_media_enable | media_enable | hand-fixture | match |
| sections_media_enabled_false | media_enabled | hand-fixture | match |
| sections_media_enabled_true | media_enabled | hand-fixture | match |
| sections_media_filter_groups_disabled | media_filter_groups | hand-fixture | match |
| sections_media_filter_groups_full | media_filter_groups | hand-fixture | match |
| sections_media_filter_groups_single_folder | media_filter_groups | hand-fixture | match |
| sections_media_filter_title_l10n | media_filter_title_l10n_id | hand-fixture | match |
| sections_media_kind_for_audio_dropped | media_kind_for | hand-fixture | match |
| sections_media_kind_for_image | media_kind_for | hand-fixture | match |
| sections_media_kind_for_no_extension | media_kind_for | hand-fixture | match |
| sections_media_kind_for_not_drawn | media_kind_for | hand-fixture | match |
| sections_media_kind_for_video | media_kind_for | hand-fixture | match |
| sections_media_render | media_render | hand-fixture | match |
| sections_media_render_items_empty | media_render_items | hand-fixture | match |
| sections_media_render_items_grid | media_render_items | hand-fixture | match |
| sections_media_render_items_loading | media_render_items | hand-fixture | match |
| sections_media_render_items_opt_in | media_render_items | hand-fixture | match |
| sections_media_search_placeholder_l10n | media_search_placeholder_l10n_id | hand-fixture | match |
| sections_media_shown_folder_leg | media_shown | hand-fixture | match |
| sections_media_shown_inert_folder | media_shown | hand-fixture | match |
| sections_media_shown_inert_query | media_shown | hand-fixture | match |
| sections_media_shown_query_leg | media_shown | hand-fixture | match |
| sections_search_active_when_days_month | search_active_when_days | hand-fixture | match |
| sections_search_active_when_days_none | search_active_when_days | hand-fixture | match |
| sections_search_active_when_days_today | search_active_when_days | hand-fixture | match |
| sections_search_active_when_days_week | search_active_when_days | hand-fixture | match |
| sections_search_chip_falsy_icon | search_render_filter_option | hand-fixture | match |
| sections_search_chip_full | search_render_filter_option | hand-fixture | match |
| sections_search_chip_label_only | search_render_filter_option | hand-fixture | match |
| sections_search_chip_no_label | search_render_filter_option | hand-fixture | match |
| sections_search_filter_groups_empty | search_filter_groups | hand-fixture | match |
| sections_search_filter_title_l10n | search_filter_title_l10n_id | hand-fixture | match |
| sections_search_footer_null | search_render_footer | hand-fixture | match |
| sections_search_is_filter_active_empty | search_is_filter_active | hand-fixture | match |
| sections_search_is_filter_active_hit | search_is_filter_active | hand-fixture | match |
| sections_search_is_filter_active_miss | search_is_filter_active | hand-fixture | match |
| sections_search_on_filters_changed | search_on_filters_changed | hand-fixture | match |
| sections_search_on_list_scrolled_to_end | search_on_list_scrolled_to_end | hand-fixture | match |
| sections_search_on_search_changed | search_on_search_changed | hand-fixture | match |
| sections_search_panel_empty | search_render_panel | hand-fixture | match |
| sections_search_panel_forward | search_render_panel | hand-fixture | match |
| sections_search_placeholder_l10n | search_placeholder_l10n_id | hand-fixture | match |
| sections_search_render_items_null | search_render_items | hand-fixture | match |
| sections_search_toggle_add | search_toggle_filter | hand-fixture | match |
| sections_search_toggle_exclusive_clear_quirk | search_toggle_filter | hand-fixture | match |
| sections_search_toggle_exclusive_first_add | search_toggle_filter | hand-fixture | match |
| sections_search_toggle_exclusive_switch | search_toggle_filter | hand-fixture | match |
| sections_search_toggle_remove | search_toggle_filter | hand-fixture | match |
| sections_search_top_button_full | search_render_top_button | hand-fixture | match |
| sections_search_top_button_null | search_render_top_button | hand-fixture | match |
| sections_search_when_filter_group_inert | search_when_filter_group | hand-fixture | match |
| sections_search_when_filter_group_title | search_when_filter_group | hand-fixture | match |
| sections_space_routing_cancel_draft_timer_handle | space_routing_cancel_draft_timer | hand-fixture | match |
| sections_space_routing_cancel_draft_timer_null | space_routing_cancel_draft_timer | hand-fixture | match |
| sections_space_routing_close_form | space_routing_close_form | hand-fixture | match |
| sections_space_routing_dispatch | space_routing_on_search_changed | hand-fixture | match |
| sections_space_routing_draft_is_valid_empty | space_routing_draft_is_valid | hand-fixture | match |
| sections_space_routing_draft_is_valid_non_regex | space_routing_draft_is_valid | hand-fixture | match |
| sections_space_routing_draft_is_valid_null | space_routing_draft_is_valid | hand-fixture | match |
| sections_space_routing_draft_is_valid_regex_err | space_routing_draft_is_valid | hand-fixture | match |
| sections_space_routing_draft_is_valid_regex_ok | space_routing_draft_is_valid | hand-fixture | match |
| sections_space_routing_draft_is_valid_whitespace | space_routing_draft_is_valid | hand-fixture | match |
| sections_space_routing_edit_route | space_routing_edit_route | hand-fixture | match |
| sections_space_routing_on_escape_closed | space_routing_on_escape | hand-fixture | match |
| sections_space_routing_on_escape_open | space_routing_on_escape | hand-fixture | match |
| sections_space_routing_remove_route_match | space_routing_remove_route | hand-fixture | match |
| sections_space_routing_remove_route_undefined_guard | space_routing_remove_route | hand-fixture | match |
| sections_space_routing_save_draft_invalid | space_routing_save_draft | hand-fixture | match |
| sections_space_routing_save_draft_null_id | space_routing_save_draft | hand-fixture | match |
| sections_space_routing_save_draft_present_id | space_routing_save_draft | hand-fixture | match |
| sections_space_routing_search_placeholder_l10n | space_routing_search_placeholder_l10n_id | hand-fixture | match |
| sections_space_routing_set_default_external | space_routing_set_default_external | hand-fixture | match |
| sections_space_routing_space_hit | space_routing_space | hand-fixture | match |
| sections_space_routing_space_miss | space_routing_space | hand-fixture | match |
| sections_space_routing_space_name_hit | space_routing_space_name | hand-fixture | match |
| sections_space_routing_space_name_miss | space_routing_space_name | hand-fixture | match |
| sections_space_routing_space_name_null | space_routing_space_name | hand-fixture | match |
| sections_space_routing_start_new_route | space_routing_start_new_route | hand-fixture | match |
| sections_spaces_active_cards_case_sensitive | spaces_section_active_cards | hand-fixture | match |
| sections_spaces_active_cards_matches | spaces_section_active_cards | hand-fixture | match |
| sections_spaces_active_cards_no_match | spaces_section_active_cards | hand-fixture | match |
| sections_spaces_animate_rows_before_miss | spaces_section_animate_rows | hand-fixture | match |
| sections_spaces_animate_rows_moved_x | spaces_section_animate_rows | hand-fixture | match |
| sections_spaces_animate_rows_no_id | spaces_section_animate_rows | hand-fixture | match |
| sections_spaces_animate_rows_no_move | spaces_section_animate_rows | hand-fixture | match |
| sections_spaces_animate_rows_reduce_motion | spaces_section_animate_rows | hand-fixture | match |
| sections_spaces_auto_scroll_center_no_step | spaces_section_auto_scroll | hand-fixture | match |
| sections_spaces_auto_scroll_full_clamp_silent | spaces_section_auto_scroll | hand-fixture | match |
| sections_spaces_auto_scroll_left_edge_clamped | spaces_section_auto_scroll | hand-fixture | match |
| sections_spaces_auto_scroll_left_edge_step | spaces_section_auto_scroll | hand-fixture | match |
| sections_spaces_auto_scroll_right_edge_step | spaces_section_auto_scroll | hand-fixture | match |
| sections_spaces_auto_scroll_sentinel_silent | spaces_section_auto_scroll | hand-fixture | match |
| sections_spaces_begin_tab_landing_copy_miss | spaces_section_begin_tab_landing | hand-fixture | match |
| sections_spaces_begin_tab_landing_full | spaces_section_begin_tab_landing | hand-fixture | match |
| sections_spaces_begin_tab_landing_not_connected | spaces_section_begin_tab_landing | hand-fixture | match |
| sections_spaces_begin_tab_landing_zero_rect | spaces_section_begin_tab_landing | hand-fixture | match |
| sections_spaces_cards_selector_witness | spaces_section_cards | hand-fixture | match |
| sections_spaces_cards_width_empty | spaces_section_cards_width | hand-fixture | match |
| sections_spaces_cards_width_multi | spaces_section_cards_width | hand-fixture | match |
| sections_spaces_cards_width_single | spaces_section_cards_width | hand-fixture | match |
| sections_spaces_commit_rename_changed | spaces_section_commit_rename | hand-fixture | match |
| sections_spaces_commit_rename_empty_trim | spaces_section_commit_rename | hand-fixture | match |
| sections_spaces_commit_rename_equal | spaces_section_commit_rename | hand-fixture | match |
| sections_spaces_commit_rename_guard_mismatch | spaces_section_commit_rename | hand-fixture | match |
| sections_spaces_connected_callback_registers | spaces_section_connected_callback | hand-fixture | match |
| sections_spaces_copy_folder_icon_empty_children | spaces_section_copy_folder_icon | hand-fixture | match |
| sections_spaces_copy_folder_icon_full | spaces_section_copy_folder_icon | hand-fixture | match |
| sections_spaces_copy_folder_icon_no_icon | spaces_section_copy_folder_icon | hand-fixture | match |
| sections_spaces_copy_folder_icon_no_real | spaces_section_copy_folder_icon | hand-fixture | match |
| sections_spaces_copy_for_tab_first_card | spaces_section_copy_for_tab | hand-fixture | match |
| sections_spaces_copy_for_tab_no_match | spaces_section_copy_for_tab | hand-fixture | match |
| sections_spaces_copy_for_tab_second_card | spaces_section_copy_for_tab | hand-fixture | match |
| sections_spaces_disconnected_callback_with_library | spaces_section_disconnected_callback | hand-fixture | match |
| sections_spaces_disconnected_callback_without_library | spaces_section_disconnected_callback | hand-fixture | match |
| sections_spaces_done_full | spaces_section_done | hand-fixture | match |
| sections_spaces_fill_groups_empty | spaces_section_fill_groups | hand-fixture | match |
| sections_spaces_fill_groups_single_group_mixed | spaces_section_fill_groups | hand-fixture | match |
| sections_spaces_fill_groups_two_groups | spaces_section_fill_groups | hand-fixture | match |
| sections_spaces_list_selector_witness | spaces_section_list | hand-fixture | match |
| sections_spaces_mark_resizing_full | spaces_section_mark_resizing | hand-fixture | match |
| sections_spaces_on_end_match | spaces_section_on_end | hand-fixture | match |
| sections_spaces_on_end_near_case | spaces_section_on_end | hand-fixture | match |
| sections_spaces_on_end_property_mismatch | spaces_section_on_end | hand-fixture | match |
| sections_spaces_on_end_target_mismatch | spaces_section_on_end | hand-fixture | match |
| sections_spaces_on_hidden_with_library | spaces_section_on_hidden | hand-fixture | match |
| sections_spaces_on_hidden_without_library | spaces_section_on_hidden | hand-fixture | match |
| sections_spaces_on_library_closing_with_observer | spaces_section_on_library_closing | hand-fixture | match |
| sections_spaces_on_library_closing_without_observer | spaces_section_on_library_closing | hand-fixture | match |
| sections_spaces_on_library_closing_zero_cards | spaces_section_on_library_closing | hand-fixture | match |
| sections_spaces_on_library_opening_fills_and_watches | spaces_section_on_library_opening | hand-fixture | match |
| sections_spaces_on_plus_button_click_opens | spaces_section_on_plus_button_click | hand-fixture | match |
| sections_spaces_on_pointer_down_button_guard | spaces_section_on_pointer_down | hand-fixture | match |
| sections_spaces_on_pointer_down_card_null | spaces_section_on_pointer_down | hand-fixture | match |
| sections_spaces_on_pointer_down_full_path | spaces_section_on_pointer_down | hand-fixture | match |
| sections_spaces_on_pointer_down_index_miss | spaces_section_on_pointer_down | hand-fixture | match |
| sections_spaces_on_pointer_move_minus_two_runs | spaces_section_on_pointer_move | hand-fixture | match |
| sections_spaces_on_pointer_move_runs | spaces_section_on_pointer_move | hand-fixture | match |
| sections_spaces_on_pointer_move_sentinel_silent | spaces_section_on_pointer_move | hand-fixture | match |
| sections_spaces_on_pointer_up_cancel_type | spaces_section_on_pointer_up | hand-fixture | match |
| sections_spaces_on_pointer_up_moved | spaces_section_on_pointer_up | hand-fixture | match |
| sections_spaces_on_pointer_up_null_frame_not_moved | spaces_section_on_pointer_up | hand-fixture | match |
| sections_spaces_on_pointer_up_sentinel_silent | spaces_section_on_pointer_up | hand-fixture | match |
| sections_spaces_on_rename_key_down_enter | spaces_section_on_rename_key_down | hand-fixture | match |
| sections_spaces_on_rename_key_down_escape | spaces_section_on_rename_key_down | hand-fixture | match |
| sections_spaces_on_rename_key_down_other_silent | spaces_section_on_rename_key_down | hand-fixture | match |
| sections_spaces_on_shown_delegates | spaces_section_on_shown | hand-fixture | match |
| sections_spaces_open_actions_seven_args | spaces_section_open_actions | hand-fixture | match |
| sections_spaces_open_theme_picker_forwards | spaces_section_open_theme_picker | hand-fixture | match |
| sections_spaces_plus_button_width_button_null | spaces_section_plus_button_width | hand-fixture | match |
| sections_spaces_plus_button_width_full | spaces_section_plus_button_width | hand-fixture | match |
| sections_spaces_plus_button_width_list_null | spaces_section_plus_button_width | hand-fixture | match |
| sections_spaces_plus_button_width_zero_width | spaces_section_plus_button_width | hand-fixture | match |
| sections_spaces_real_element_for_hit | spaces_section_real_element_for | hand-fixture | match |
| sections_spaces_real_element_for_miss | spaces_section_real_element_for | hand-fixture | match |
| sections_spaces_refresh_strips_default_uuids | spaces_section_refresh_strips | hand-fixture | match |
| sections_spaces_refresh_strips_landing_silent | spaces_section_refresh_strips | hand-fixture | match |
| sections_spaces_refresh_strips_now_rebuilds | spaces_section_refresh_strips_now | hand-fixture | match |
| sections_spaces_refresh_strips_with_uuids | spaces_section_refresh_strips | hand-fixture | match |
| sections_spaces_rename_ids_copy_only | spaces_section_rename_ids | hand-fixture | match |
| sections_spaces_rename_ids_full_path | spaces_section_rename_ids | hand-fixture | match |
| sections_spaces_row_positions_all_via_closest | spaces_section_row_positions | hand-fixture | match |
| sections_spaces_row_positions_empty | spaces_section_row_positions | hand-fixture | match |
| sections_spaces_row_positions_mixed | spaces_section_row_positions | hand-fixture | match |
| sections_spaces_shift_cards_all_remove | spaces_section_shift_cards | hand-fixture | match |
| sections_spaces_shift_cards_drag_left | spaces_section_shift_cards | hand-fixture | match |
| sections_spaces_shift_cards_drag_right | spaces_section_shift_cards | hand-fixture | match |
| sections_spaces_space_of_both_null | spaces_section_space_of | hand-fixture | match |
| sections_spaces_space_of_closest_fallback | spaces_section_space_of | hand-fixture | match |
| sections_spaces_space_of_direct_wins | spaces_section_space_of | hand-fixture | match |
| sections_spaces_update_drag_no_shift | spaces_section_update_drag | hand-fixture | match |
| sections_spaces_update_drag_out_of_range | spaces_section_update_drag | hand-fixture | match |
| sections_spaces_update_drag_shift_left | spaces_section_update_drag | hand-fixture | match |
| sections_spaces_update_drag_shift_right | spaces_section_update_drag | hand-fixture | match |
| sections_spaces_update_library_width_full_path | spaces_section_update_library_width | hand-fixture | match |
| sections_spaces_update_library_width_hidden | spaces_section_update_library_width | hand-fixture | match |
| sections_spaces_update_library_width_null_library | spaces_section_update_library_width | hand-fixture | match |
| sections_spaces_update_library_width_null_list | spaces_section_update_library_width | hand-fixture | match |
| sections_spaces_update_library_width_null_side | spaces_section_update_library_width | hand-fixture | match |
| sections_spaces_update_library_width_property_equal | spaces_section_update_library_width | hand-fixture | match |
| sections_spaces_update_library_width_property_near_miss | spaces_section_update_library_width | hand-fixture | match |
| sections_spaces_update_scroll_borders_mid_scroll | spaces_section_update_scroll_borders | hand-fixture | match |
| sections_spaces_update_scroll_borders_no_overflow | spaces_section_update_scroll_borders | hand-fixture | match |
| sections_spaces_update_scroll_borders_null_body | spaces_section_update_scroll_borders | hand-fixture | match |
| sections_spaces_update_scroll_borders_top_edge | spaces_section_update_scroll_borders | hand-fixture | match |
| sections_spaces_updated_body_null | spaces_section_updated | hand-fixture | match |
| sections_spaces_updated_full_renaming | spaces_section_updated | hand-fixture | match |
| sections_spaces_updated_input_null | spaces_section_updated | hand-fixture | match |
| sections_spaces_updated_renaming_not_changed | spaces_section_updated | hand-fixture | match |
| select_emoji_chrome_guard | select_emoji | hand-fixture | match |
| select_emoji_early_return | select_emoji | hand-fixture | match |
| select_emoji_empty_string | select_emoji | hand-fixture | match |
| select_emoji_no_svg | select_emoji | hand-fixture | match |
| select_emoji_null_input | select_emoji | hand-fixture | match |
| select_emoji_svg_converted | select_emoji | hand-fixture | match |
| select_emoji_svg_null | select_emoji | hand-fixture | match |
| selector_ops_cancel_select_typical | selector_ops_cancel_select | hand-fixture | match |
| selector_ops_clamp_above_max | selector_ops_clamp | hand-fixture | match |
| selector_ops_clamp_below_min | selector_ops_clamp | hand-fixture | match |
| selector_ops_clamp_boundary_equal | selector_ops_clamp | hand-fixture | match |
| selector_ops_clamp_degenerate_max_wins | selector_ops_clamp | hand-fixture | match |
| selector_ops_clamp_inside | selector_ops_clamp | hand-fixture | match |
| selector_ops_find_best_body_element_h2 | selector_ops_find_best_exact_selector | hand-fixture | match |
| selector_ops_find_best_climb_u8b | selector_ops_find_best_exact_selector | hand-fixture | match |
| selector_ops_find_best_invalid_parent_h3 | selector_ops_find_best_exact_selector | hand-fixture | match |
| selector_ops_find_best_nthchild_zero_quirk | selector_ops_find_best_exact_selector | hand-fixture | match |
| selector_ops_find_best_parent_wins | selector_ops_find_best_exact_selector | hand-fixture | match |
| selector_ops_find_best_typical | selector_ops_find_best_exact_selector | hand-fixture | match |
| selector_ops_find_best_zero_element | selector_ops_find_best_exact_selector | hand-fixture | match |
| selector_ops_get_element_by_id_answer | selector_ops_get_element_by_id | hand-fixture | match |
| selector_ops_get_element_by_id_null | selector_ops_get_element_by_id | hand-fixture | match |
| selector_ops_get_element_by_id_zero | selector_ops_get_element_by_id | hand-fixture | match |
| selector_ops_get_selection_empty_path | selector_ops_get_selection | hand-fixture | match |
| selector_ops_get_selection_null_path | selector_ops_get_selection | hand-fixture | match |
| selector_ops_get_selection_path_case1_invalid_parent_null | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_case1_traverse_parent | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_case2_invalid_parent | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_case2_valid_parent | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_case3_parent_specifity2 | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_case4_span | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_case4_type_only | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_case5_invalid_parent_null | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_case5_valid_parent | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_case6_invalid_parent_null | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_case6_wildcard | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_case7_span | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_case7_specifity1 | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_class_css_escape | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_default_find_best | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_head_guard_body | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_head_guard_html | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_head_guard_zero | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_id_css_escape | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_u6a_last_child | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_path_unknown_index_default | selector_ops_get_selection_path | hand-fixture | match |
| selector_ops_get_selection_typical | selector_ops_get_selection | hand-fixture | match |
| selector_ops_get_selection_zero_truthy | selector_ops_get_selection | hand-fixture | match |
| selector_ops_handle_click_body_identity | selector_ops_handle_click | hand-fixture | match |
| selector_ops_handle_click_contains_false | selector_ops_handle_click | hand-fixture | match |
| selector_ops_handle_click_document_element_identity | selector_ops_handle_click | hand-fixture | match |
| selector_ops_handle_click_fallback_set_state | selector_ops_handle_click | hand-fixture | match |
| selector_ops_handle_click_guard2_state | selector_ops_handle_click | hand-fixture | match |
| selector_ops_handle_click_guard2_zen | selector_ops_handle_click | hand-fixture | match |
| selector_ops_handle_click_immediate | selector_ops_handle_click | hand-fixture | match |
| selector_ops_handle_event_click_nonzen | selector_ops_handle_event | hand-fixture | match |
| selector_ops_handle_event_click_zen_passthrough | selector_ops_handle_event | hand-fixture | match |
| selector_ops_handle_event_closest_null_empty_id | selector_ops_handle_event | hand-fixture | match |
| selector_ops_handle_event_contextmenu_skip_prevent | selector_ops_handle_event | hand-fixture | match |
| selector_ops_handle_event_no_closest | selector_ops_handle_event | hand-fixture | match |
| selector_ops_handle_event_pointerdown_skip_prevent | selector_ops_handle_event | hand-fixture | match |
| selector_ops_handle_event_prevent_false_no_tail | selector_ops_handle_event | hand-fixture | match |
| selector_ops_handle_event_resize | selector_ops_handle_event | hand-fixture | match |
| selector_ops_handle_event_scroll | selector_ops_handle_event | hand-fixture | match |
| selector_ops_handle_event_unknown_type_tail | selector_ops_handle_event | hand-fixture | match |
| selector_ops_handle_mouse_move_identity_silent | selector_ops_handle_mouse_move | hand-fixture | match |
| selector_ops_handle_mouse_move_nonzen_nonselecting | selector_ops_handle_mouse_move | hand-fixture | match |
| selector_ops_handle_mouse_move_nonzen_selecting | selector_ops_handle_mouse_move | hand-fixture | match |
| selector_ops_handle_mouse_move_null_target | selector_ops_handle_mouse_move | hand-fixture | match |
| selector_ops_handle_mouse_move_zen_stale_geometry | selector_ops_handle_mouse_move | hand-fixture | match |
| selector_ops_handle_page_change_case_sensitive | selector_ops_handle_page_change | hand-fixture | match |
| selector_ops_handle_page_change_selected | selector_ops_handle_page_change | hand-fixture | match |
| selector_ops_handle_page_change_selecting | selector_ops_handle_page_change | hand-fixture | match |
| selector_ops_handle_select_empty_path | selector_ops_handle_select | hand-fixture | match |
| selector_ops_handle_select_null_path | selector_ops_handle_select | hand-fixture | match |
| selector_ops_handle_select_typical | selector_ops_handle_select | hand-fixture | match |
| selector_ops_handle_select_zero_truthy | selector_ops_handle_select | hand-fixture | match |
| selector_ops_hide_hover_div_typical | selector_ops_hide_hover_div | hand-fixture | match |
| selector_ops_hide_selector_component_typical | selector_ops_hide_selector_component | hand-fixture | match |
| selector_ops_initialize_elements_mousemove_degenerate_nan | selector_ops_initialize_elements | hand-fixture | match |
| selector_ops_initialize_elements_mousemove_typical | selector_ops_initialize_elements | hand-fixture | match |
| selector_ops_initialize_elements_mousemove_unchanged_silent | selector_ops_initialize_elements | hand-fixture | match |
| selector_ops_initialize_elements_mouseout_unconditional | selector_ops_initialize_elements | hand-fixture | match |
| selector_ops_initialize_elements_registration | selector_ops_initialize_elements | hand-fixture | match |
| selector_ops_initialize_elements_shared_state_two_fires | selector_ops_initialize_elements | hand-fixture | match |
| selector_ops_initialize_full | selector_ops_initialize | hand-fixture | match |
| selector_ops_initialize_guard | selector_ops_initialize | hand-fixture | match |
| selector_ops_remove_highlight_typical | selector_ops_remove_highlight | hand-fixture | match |
| selector_ops_reset_hover_div_typical | selector_ops_reset_hover_div | hand-fixture | match |
| selector_ops_set_selector_component_position_degenerate_max | selector_ops_set_selector_component_position | hand-fixture | match |
| selector_ops_set_selector_component_position_origin_nonzero | selector_ops_set_selector_component_position | hand-fixture | match |
| selector_ops_set_selector_component_position_safe_top_wins | selector_ops_set_selector_component_position | hand-fixture | match |
| selector_ops_set_selector_component_position_typical | selector_ops_set_selector_component_position | hand-fixture | match |
| selector_ops_set_state_selected_null_data | selector_ops_set_state | hand-fixture | match |
| selector_ops_set_state_selected_with_data | selector_ops_set_state | hand-fixture | match |
| selector_ops_set_state_selecting_data_ignored | selector_ops_set_state | hand-fixture | match |
| selector_ops_set_state_third_state_write_only | selector_ops_set_state | hand-fixture | match |
| selector_ops_show_highlight_cap_101 | selector_ops_show_highlight | hand-fixture | match |
| selector_ops_show_highlight_empty_selection | selector_ops_show_highlight | hand-fixture | match |
| selector_ops_show_highlight_missing_rect_nonzero | selector_ops_show_highlight | hand-fixture | match |
| selector_ops_show_highlight_null_slot_consumed | selector_ops_show_highlight | hand-fixture | match |
| selector_ops_show_highlight_typical | selector_ops_show_highlight | hand-fixture | match |
| selector_ops_show_hover_div_typical | selector_ops_show_hover_div | hand-fixture | match |
| selector_ops_show_selector_component_typical | selector_ops_show_selector_component | hand-fixture | match |
| selector_ops_update_highlight_empty | selector_ops_update_highlight | hand-fixture | match |
| selector_ops_update_highlight_typical | selector_ops_update_highlight | hand-fixture | match |
| selector_ops_update_path_text_field_empty_path | selector_ops_update_path_text_field | hand-fixture | match |
| selector_ops_update_path_text_field_null_path | selector_ops_update_path_text_field | hand-fixture | match |
| selector_ops_update_path_text_field_truncation | selector_ops_update_path_text_field | hand-fixture | match |
| selector_ops_update_path_text_field_typical | selector_ops_update_path_text_field | hand-fixture | match |
| session_manager_backup_folder_path_deep | session_manager_backup_folder_path | hand-fixture | match |
| session_manager_backup_folder_path_empty_dir | session_manager_backup_folder_path | hand-fixture | match |
| session_manager_backup_folder_path_typical | session_manager_backup_folder_path | hand-fixture | match |
| session_manager_collect_tabs_data_absent_fields_none | session_manager_collect_tabs_data | hand-fixture | match |
| session_manager_collect_tabs_data_composition_dedup | session_manager_collect_tabs_data | hand-fixture | match |
| session_manager_collect_tabs_data_empty_windows_err | session_manager_collect_tabs_data | hand-fixture | match |
| session_manager_collect_tabs_data_falsy_tabs_first_window | session_manager_collect_tabs_data | hand-fixture | match |
| session_manager_collect_tabs_data_first_window_only | session_manager_collect_tabs_data | hand-fixture | match |
| session_manager_collect_tabs_data_full_wiring | session_manager_collect_tabs_data | hand-fixture | match |
| session_manager_collect_tabs_data_no_carry_over | session_manager_collect_tabs_data | hand-fixture | match |
| session_manager_collect_used_tabs_from_windows_both_blank_active | session_manager_collect_used_tabs_from_windows | hand-fixture | match |
| session_manager_collect_used_tabs_from_windows_cross_window_dedup | session_manager_collect_used_tabs_from_windows | hand-fixture | match |
| session_manager_collect_used_tabs_from_windows_empty_string_key | session_manager_collect_used_tabs_from_windows | hand-fixture | match |
| session_manager_collect_used_tabs_from_windows_empty_window_skipped | session_manager_collect_used_tabs_from_windows | hand-fixture | match |
| session_manager_collect_used_tabs_from_windows_empty_windows | session_manager_collect_used_tabs_from_windows | hand-fixture | match |
| session_manager_collect_used_tabs_from_windows_falsy_tabs | session_manager_collect_used_tabs_from_windows | hand-fixture | match |
| session_manager_collect_used_tabs_from_windows_groupid_pass | session_manager_collect_used_tabs_from_windows | hand-fixture | match |
| session_manager_collect_used_tabs_from_windows_guard_skips | session_manager_collect_used_tabs_from_windows | hand-fixture | match |
| session_manager_collect_used_tabs_from_windows_insertion_order | session_manager_collect_used_tabs_from_windows | hand-fixture | match |
| session_manager_collect_used_tabs_from_windows_missing_element | session_manager_collect_used_tabs_from_windows | hand-fixture | match |
| session_manager_collect_used_tabs_from_windows_replace_blank_by_nonblank | session_manager_collect_used_tabs_from_windows | hand-fixture | match |
| session_manager_collect_used_tabs_from_windows_sync_id_passes | session_manager_collect_used_tabs_from_windows | hand-fixture | match |
| session_manager_collect_used_tabs_from_windows_undef_blank_skipped | session_manager_collect_used_tabs_from_windows | hand-fixture | match |
| session_manager_collect_used_tabs_from_windows_undef_key | session_manager_collect_used_tabs_from_windows | hand-fixture | match |
| session_manager_collect_used_tabs_from_windows_undef_key_collision | session_manager_collect_used_tabs_from_windows | hand-fixture | match |
| session_manager_data_clone_constant | session_manager_data | hand-fixture | match |
| session_manager_data_clone_offset | session_manager_data | hand-fixture | match |
| session_manager_data_clone_passthrough | session_manager_data | hand-fixture | match |
| session_manager_data_clone_wrapping | session_manager_data | hand-fixture | match |
| session_manager_data_without_cloning_as_is | session_manager_data_without_cloning | hand-fixture | match |
| session_manager_data_without_cloning_max | session_manager_data_without_cloning | hand-fixture | match |
| session_manager_data_without_cloning_zero | session_manager_data_without_cloning | hand-fixture | match |
| session_manager_debounce_regeneration_arm | session_manager_debounce_regeneration | hand-fixture | match |
| session_manager_filter_unpinned_tabs_all_pinned | session_manager_filter_unpinned_tabs | hand-fixture | match |
| session_manager_filter_unpinned_tabs_groups_empty | session_manager_filter_unpinned_tabs | hand-fixture | match |
| session_manager_filter_unpinned_tabs_groups_undef | session_manager_filter_unpinned_tabs | hand-fixture | match |
| session_manager_filter_unpinned_tabs_mixed | session_manager_filter_unpinned_tabs | hand-fixture | match |
| session_manager_filter_unpinned_tabs_tabs_empty | session_manager_filter_unpinned_tabs | hand-fixture | match |
| session_manager_get_sidebar_data_typical | session_manager_get_sidebar_data | hand-fixture | match |
| session_manager_get_sidebar_data_zero | session_manager_get_sidebar_data | hand-fixture | match |
| session_manager_is_better_tab_data_both_blank_candidate_active | session_manager_is_better_tab_data | hand-fixture | match |
| session_manager_is_better_tab_data_both_blank_candidate_inactive | session_manager_is_better_tab_data | hand-fixture | match |
| session_manager_is_better_tab_data_both_nonblank_candidate_active | session_manager_is_better_tab_data | hand-fixture | match |
| session_manager_is_better_tab_data_both_nonblank_candidate_inactive | session_manager_is_better_tab_data | hand-fixture | match |
| session_manager_is_better_tab_data_candidate_blank_kept_nonblank | session_manager_is_better_tab_data | hand-fixture | match |
| session_manager_is_better_tab_data_candidate_nonblank_kept_blank | session_manager_is_better_tab_data | hand-fixture | match |
| session_manager_is_better_tab_data_mismatch_kept_active_cand_inactive | session_manager_is_better_tab_data | hand-fixture | match |
| session_manager_is_blank_tab_data_about_blank_split | session_manager_is_blank_tab_data | hand-fixture | match |
| session_manager_is_blank_tab_data_about_home_nosplit | session_manager_is_blank_tab_data | hand-fixture | match |
| session_manager_is_blank_tab_data_about_home_split | session_manager_is_blank_tab_data | hand-fixture | match |
| session_manager_is_blank_tab_data_about_newtab_nosplit | session_manager_is_blank_tab_data | hand-fixture | match |
| session_manager_is_blank_tab_data_empty_entries | session_manager_is_blank_tab_data | hand-fixture | match |
| session_manager_is_blank_tab_data_privatebrowsing_split | session_manager_is_blank_tab_data | hand-fixture | match |
| session_manager_is_blank_tab_data_real_url | session_manager_is_blank_tab_data | hand-fixture | match |
| session_manager_is_blank_tab_data_two_entries_standin | session_manager_is_blank_tab_data | hand-fixture | match |
| session_manager_is_blank_tab_data_url_missing | session_manager_is_blank_tab_data | hand-fixture | match |
| session_manager_is_window_saveable_all_false | session_manager_is_window_saveable | hand-fixture | match |
| session_manager_is_window_saveable_all_flags_none | session_manager_is_window_saveable | hand-fixture | match |
| session_manager_is_window_saveable_popup | session_manager_is_window_saveable | hand-fixture | match |
| session_manager_is_window_saveable_spaces_nullish | session_manager_is_window_saveable | hand-fixture | match |
| session_manager_is_window_saveable_spaces_three | session_manager_is_window_saveable | hand-fixture | match |
| session_manager_is_window_saveable_spaces_zero | session_manager_is_window_saveable | hand-fixture | match |
| session_manager_is_window_saveable_taskbar | session_manager_is_window_saveable | hand-fixture | match |
| session_manager_is_window_saveable_zen_unsynced | session_manager_is_window_saveable | hand-fixture | match |
| session_manager_log_empty | session_manager_log | hand-fixture | match |
| session_manager_log_no_join | session_manager_log | hand-fixture | match |
| session_manager_log_off | session_manager_log | hand-fixture | match |
| session_manager_log_order | session_manager_log | hand-fixture | match |
| session_manager_on_restoring_closed_window_empty_tabs | session_manager_on_restoring_closed_window | hand-fixture | match |
| session_manager_on_restoring_closed_window_guard_off | session_manager_on_restoring_closed_window | hand-fixture | match |
| session_manager_on_restoring_closed_window_pass_seq | session_manager_on_restoring_closed_window | hand-fixture | match |
| session_manager_on_restoring_closed_window_undef_tabs | session_manager_on_restoring_closed_window | hand-fixture | match |
| session_manager_on_restoring_closed_window_undef_win | session_manager_on_restoring_closed_window | hand-fixture | match |
| session_manager_should_collect_tab_empty_no_group_syncid | session_manager_should_collect_tab | hand-fixture | match |
| session_manager_should_collect_tab_empty_with_group_blank | session_manager_should_collect_tab | hand-fixture | match |
| session_manager_should_collect_tab_empty_with_group_syncid | session_manager_should_collect_tab | hand-fixture | match |
| session_manager_should_collect_tab_missing | session_manager_should_collect_tab | hand-fixture | match |
| session_manager_should_collect_tab_notempty_nosync_blank | session_manager_should_collect_tab | hand-fixture | match |
| session_manager_should_collect_tab_notempty_nosync_real | session_manager_should_collect_tab | hand-fixture | match |
| session_manager_should_collect_tab_notempty_syncid | session_manager_should_collect_tab | hand-fixture | match |
| session_manager_should_restore_from_crash_both_false | session_manager_should_restore_from_crash | hand-fixture | match |
| session_manager_should_restore_from_crash_both_true | session_manager_should_restore_from_crash | hand-fixture | match |
| session_manager_should_restore_from_crash_crashed_false | session_manager_should_restore_from_crash | hand-fixture | match |
| session_manager_should_restore_from_crash_pref_false | session_manager_should_restore_from_crash | hand-fixture | match |
| session_manager_should_restore_only_pinned_changed | session_manager_should_restore_only_pinned | hand-fixture | match |
| session_manager_should_restore_only_pinned_changed_empty_last | session_manager_should_restore_only_pinned | hand-fixture | match |
| session_manager_should_restore_only_pinned_equal_resume_noppb | session_manager_should_restore_only_pinned | hand-fixture | match |
| session_manager_should_restore_only_pinned_equal_resume_ppb | session_manager_should_restore_only_pinned | hand-fixture | match |
| session_manager_should_restore_only_pinned_equal_startup_other | session_manager_should_restore_only_pinned | hand-fixture | match |
| session_manager_sidebar_delegation_clones | session_manager_sidebar | hand-fixture | match |
| session_manager_sidebar_delegation_offset | session_manager_sidebar | hand-fixture | match |
| session_manager_sidebar_without_cloning_as_is | session_manager_sidebar_without_cloning | hand-fixture | match |
| session_manager_sidebar_without_cloning_max | session_manager_sidebar_without_cloning | hand-fixture | match |
| session_manager_store_file_path_deep | session_manager_store_file_path | hand-fixture | match |
| session_manager_store_file_path_empty_dir | session_manager_store_file_path | hand-fixture | match |
| session_manager_store_file_path_typical | session_manager_store_file_path | hand-fixture | match |
| set_allow_none_false | set_allow_none | hand-fixture | match |
| set_allow_none_true | set_allow_none | hand-fixture | match |
| settings_commit_empty_element_value | settings_commit | hand-fixture | match |
| settings_commit_empty_pref_on_is_text | settings_commit | hand-fixture | match |
| settings_commit_flag_false | settings_commit | hand-fixture | match |
| settings_commit_flag_true | settings_commit | hand-fixture | match |
| settings_commit_missing_pref_off_undefined | settings_commit | hand-fixture | match |
| settings_commit_non_toggle_text | settings_commit | hand-fixture | match |
| settings_commit_toggle_idle_pref_off | settings_commit | hand-fixture | match |
| settings_commit_toggle_pressed_pref_on | settings_commit | hand-fixture | match |
| settings_is_hidden_within_ancestor_hidden_ignored | settings_is_hidden_within | hand-fixture | match |
| settings_is_hidden_within_clean_walk | settings_is_hidden_within | hand-fixture | match |
| settings_is_hidden_within_deep_hidden | settings_is_hidden_within | hand-fixture | match |
| settings_is_hidden_within_element_hidden | settings_is_hidden_within | hand-fixture | match |
| settings_is_hidden_within_empty_chain | settings_is_hidden_within | hand-fixture | match |
| settings_is_hidden_within_no_ancestor_clean | settings_is_hidden_within | hand-fixture | match |
| settings_is_hidden_within_self_ancestor | settings_is_hidden_within | hand-fixture | match |
| settings_is_hidden_within_unreachable_hidden | settings_is_hidden_within | hand-fixture | match |
| settings_is_toggle_case_variant_false | settings_is_toggle | hand-fixture | match |
| settings_is_toggle_empty_false | settings_is_toggle | hand-fixture | match |
| settings_is_toggle_moz_button_false | settings_is_toggle | hand-fixture | match |
| settings_is_toggle_moz_toggle_true | settings_is_toggle | hand-fixture | match |
| settings_is_toggle_padded_false | settings_is_toggle | hand-fixture | match |
| settings_matches_all_present | settings_matches | hand-fixture | match |
| settings_matches_case_sensitive | settings_matches | hand-fixture | match |
| settings_matches_empty_word_in_text | settings_matches | hand-fixture | match |
| settings_matches_metachar_literal | settings_matches | hand-fixture | match |
| settings_matches_missing_word | settings_matches | hand-fixture | match |
| settings_matches_vacuous_empty_words | settings_matches | hand-fixture | match |
| settings_on_pane_shown_case_variant_silent | settings_on_pane_shown | hand-fixture | match |
| settings_on_pane_shown_empty_silent | settings_on_pane_shown | hand-fixture | match |
| settings_on_pane_shown_links_fires | settings_on_pane_shown | hand-fixture | match |
| settings_on_pane_shown_other_silent | settings_on_pane_shown | hand-fixture | match |
| settings_on_pane_shown_padded_silent | settings_on_pane_shown | hand-fixture | match |
| settings_on_pane_shown_superstring_silent | settings_on_pane_shown | hand-fixture | match |
| settings_set_disabled_false_rides | settings_set_disabled | hand-fixture | match |
| settings_set_disabled_true_rides | settings_set_disabled | hand-fixture | match |
| settings_shortcuts_keys_a_plus_loss | settings_shortcuts_keys | hand-fixture | match |
| settings_shortcuts_keys_astral | settings_shortcuts_keys | hand-fixture | match |
| settings_shortcuts_keys_astral_plus_loss | settings_shortcuts_keys | hand-fixture | match |
| settings_shortcuts_keys_double_plus | settings_shortcuts_keys | hand-fixture | match |
| settings_shortcuts_keys_empty | settings_shortcuts_keys | hand-fixture | match |
| settings_shortcuts_keys_modifier_peel | settings_shortcuts_keys | hand-fixture | match |
| settings_shortcuts_keys_no_prefix | settings_shortcuts_keys | hand-fixture | match |
| settings_shortcuts_keys_plain_plus | settings_shortcuts_keys | hand-fixture | match |
| settings_shortcuts_keys_plus_alone | settings_shortcuts_keys | hand-fixture | match |
| settings_shortcuts_keys_repeated_glyph | settings_shortcuts_keys | hand-fixture | match |
| settings_shortcuts_keys_single_char | settings_shortcuts_keys | hand-fixture | match |
| settings_shortcuts_keys_single_glyph | settings_shortcuts_keys | hand-fixture | match |
| settings_shortcuts_keys_trailing_plus_loss | settings_shortcuts_keys | hand-fixture | match |
| settings_shortcuts_keys_triple_plus | settings_shortcuts_keys | hand-fixture | match |
| settings_shortcuts_open_extension_basic | settings_shortcuts_open_extension | hand-fixture | match |
| settings_shortcuts_open_extension_null_window_no_legs | settings_shortcuts_open_extension | hand-fixture | match |
| settings_shortcuts_open_extension_special_win | settings_shortcuts_open_extension | hand-fixture | match |
| settings_shortcuts_refresh_row_basic | settings_shortcuts_refresh_row | hand-fixture | match |
| settings_shortcuts_refresh_row_null_result_still_updates | settings_shortcuts_refresh_row | hand-fixture | match |
| settings_shortcuts_refresh_row_null_window | settings_shortcuts_refresh_row | hand-fixture | match |
| settings_shortcuts_refresh_row_special_rides | settings_shortcuts_refresh_row | hand-fixture | match |
| settings_shortcuts_remove_basic | settings_shortcuts_remove | hand-fixture | match |
| settings_shortcuts_remove_empty_id_skips | settings_shortcuts_remove | hand-fixture | match |
| settings_shortcuts_remove_single_char_id | settings_shortcuts_remove | hand-fixture | match |
| settings_shortcuts_reset_conflict_false_no_reset_builds | settings_shortcuts_reset | hand-fixture | match |
| settings_shortcuts_reset_conflict_true_resets | settings_shortcuts_reset | hand-fixture | match |
| settings_shortcuts_reset_null_shortcut_resets_no_resolve | settings_shortcuts_reset | hand-fixture | match |
| settings_shortcuts_reset_null_window_early_return | settings_shortcuts_reset | hand-fixture | match |
| settings_shortcuts_reset_special_rides | settings_shortcuts_reset | hand-fixture | match |
| settings_shortcuts_window_absent | settings_shortcuts_window | hand-fixture | match |
| settings_shortcuts_window_basic | settings_shortcuts_window | hand-fixture | match |
| settings_shortcuts_window_special_rides | settings_shortcuts_window | hand-fixture | match |
| settings_trigger_display_accel_mac | settings_trigger_display | hand-fixture | match |
| settings_trigger_display_accel_non_mac | settings_trigger_display | hand-fixture | match |
| settings_trigger_display_case_insensitive | settings_trigger_display | hand-fixture | match |
| settings_trigger_display_combo | settings_trigger_display | hand-fixture | match |
| settings_trigger_display_combo_mac | settings_trigger_display | hand-fixture | match |
| settings_trigger_display_double_shift | settings_trigger_display | hand-fixture | match |
| settings_trigger_display_duplicates_collapse | settings_trigger_display | hand-fixture | match |
| settings_trigger_display_empty_value | settings_trigger_display | hand-fixture | match |
| settings_trigger_display_map_order | settings_trigger_display | hand-fixture | match |
| settings_trigger_display_prototype_guard_null | settings_trigger_display | hand-fixture | match |
| settings_trigger_display_single_shift | settings_trigger_display | hand-fixture | match |
| settings_trigger_display_single_shift_mac | settings_trigger_display | hand-fixture | match |
| settings_trigger_display_trim | settings_trigger_display | hand-fixture | match |
| settings_trigger_display_unknown_null | settings_trigger_display | hand-fixture | match |
| settings_window_type_basic | settings_window_type | hand-fixture | match |
| settings_window_url_basic | settings_window_url | hand-fixture | match |
| settings_words_basic_lower | settings_words | hand-fixture | match |
| settings_words_empty_input | settings_words | hand-fixture | match |
| settings_words_feff_splits | settings_words | hand-fixture | match |
| settings_words_nbsp_splits | settings_words | hand-fixture | match |
| settings_words_nel_glues | settings_words | hand-fixture | match |
| settings_words_runs_leading_trailing | settings_words | hand-fixture | match |
| settings_words_ws_only | settings_words | hand-fixture | match |
| settings_words_zwsp_glues | settings_words | hand-fixture | match |
| share_dialog_boost_data_empty_name | share_dialog_boost_data | hand-fixture | match |
| share_dialog_boost_data_full | share_dialog_boost_data | hand-fixture | match |
| share_dialog_boost_info_normal | share_dialog_on_boost_info_button_pressed | hand-fixture | match |
| share_dialog_boost_info_zero_handles | share_dialog_on_boost_info_button_pressed | hand-fixture | match |
| share_dialog_build_smooth_path_empty | share_dialog_build_smooth_path | hand-fixture | match |
| share_dialog_build_smooth_path_float | share_dialog_build_smooth_path | hand-fixture | match |
| share_dialog_build_smooth_path_four | share_dialog_build_smooth_path | hand-fixture | match |
| share_dialog_build_smooth_path_nan_coord | share_dialog_build_smooth_path | hand-fixture | match |
| share_dialog_build_smooth_path_negative | share_dialog_build_smooth_path | hand-fixture | match |
| share_dialog_build_smooth_path_one | share_dialog_build_smooth_path | hand-fixture | match |
| share_dialog_build_smooth_path_three | share_dialog_build_smooth_path | hand-fixture | match |
| share_dialog_build_smooth_path_two | share_dialog_build_smooth_path | hand-fixture | match |
| share_dialog_describe_empty_strings | share_dialog_describe | hand-fixture | match |
| share_dialog_describe_normal | share_dialog_describe | hand-fixture | match |
| share_dialog_distance_345 | share_dialog_distance | hand-fixture | match |
| share_dialog_distance_5_12 | share_dialog_distance | hand-fixture | match |
| share_dialog_distance_axis_x | share_dialog_distance | hand-fixture | match |
| share_dialog_distance_axis_y | share_dialog_distance | hand-fixture | match |
| share_dialog_distance_scaled | share_dialog_distance | hand-fixture | match |
| share_dialog_distance_zero | share_dialog_distance | hand-fixture | match |
| share_dialog_draw_signature_empty_paths | share_dialog_draw_signature | hand-fixture | match |
| share_dialog_draw_signature_null_viewbox | share_dialog_draw_signature | hand-fixture | match |
| share_dialog_draw_signature_single | share_dialog_draw_signature | hand-fixture | match |
| share_dialog_draw_signature_two_paths | share_dialog_draw_signature | hand-fixture | match |
| share_dialog_get_boost_null | share_dialog_on_get_pressed | hand-fixture | match |
| share_dialog_get_created | share_dialog_on_get_pressed | hand-fixture | match |
| share_dialog_get_empty_domain | share_dialog_on_get_pressed | hand-fixture | match |
| share_dialog_get_signature_length_negative_clamped | share_dialog_get_signature_length | hand-fixture | match |
| share_dialog_get_signature_length_round_half | share_dialog_get_signature_length | hand-fixture | match |
| share_dialog_get_signature_length_round_tie | share_dialog_get_signature_length | hand-fixture | match |
| share_dialog_get_signature_length_simple | share_dialog_get_signature_length | hand-fixture | match |
| share_dialog_get_signature_length_zero_paths | share_dialog_get_signature_length | hand-fixture | match |
| share_dialog_init_signature_integral | share_dialog_init_signature | hand-fixture | match |
| share_dialog_init_signature_normal | share_dialog_init_signature | hand-fixture | match |
| share_dialog_init_signature_zero | share_dialog_init_signature | hand-fixture | match |
| share_dialog_left_pane_flip_off | share_dialog_on_left_pane_button_click | hand-fixture | match |
| share_dialog_left_pane_flip_on | share_dialog_on_left_pane_button_click | hand-fixture | match |
| share_dialog_lifecycle_framing_ceiling_unchanged | share_dialog_lifecycle_init_screenshot_framing | hand-fixture | match |
| share_dialog_lifecycle_framing_meta_pinch | share_dialog_lifecycle_init_screenshot_framing | hand-fixture | match |
| share_dialog_lifecycle_framing_mouseup | share_dialog_lifecycle_init_screenshot_framing | hand-fixture | match |
| share_dialog_lifecycle_framing_pinch_floor_unchanged | share_dialog_lifecycle_init_screenshot_framing | hand-fixture | match |
| share_dialog_lifecycle_framing_pinch_zoom_in | share_dialog_lifecycle_init_screenshot_framing | hand-fixture | match |
| share_dialog_lifecycle_framing_slide | share_dialog_lifecycle_init_screenshot_framing | hand-fixture | match |
| share_dialog_lifecycle_framing_wheel_down_floor | share_dialog_lifecycle_init_screenshot_framing | hand-fixture | match |
| share_dialog_lifecycle_framing_wheel_up | share_dialog_lifecycle_init_screenshot_framing | hand-fixture | match |
| share_dialog_lifecycle_framing_wheel_zero_delta | share_dialog_lifecycle_init_screenshot_framing | hand-fixture | match |
| share_dialog_lifecycle_init_captured_site_canvas_null | share_dialog_lifecycle_init_captured_site | hand-fixture | match |
| share_dialog_lifecycle_init_captured_site_dpr_nan | share_dialog_lifecycle_init_captured_site | hand-fixture | match |
| share_dialog_lifecycle_init_captured_site_dpr_null | share_dialog_lifecycle_init_captured_site | hand-fixture | match |
| share_dialog_lifecycle_init_captured_site_dpr_zero | share_dialog_lifecycle_init_captured_site | hand-fixture | match |
| share_dialog_lifecycle_init_captured_site_normal | share_dialog_lifecycle_init_captured_site | hand-fixture | match |
| share_dialog_lifecycle_init_captured_site_snapshot_err | share_dialog_lifecycle_init_captured_site | hand-fixture | match |
| share_dialog_lifecycle_init_captured_site_window_global_null | share_dialog_lifecycle_init_captured_site | hand-fixture | match |
| share_dialog_lifecycle_init_full_private | share_dialog_lifecycle_init | hand-fixture | match |
| share_dialog_lifecycle_init_full_public | share_dialog_lifecycle_init | hand-fixture | match |
| share_dialog_lifecycle_init_heart_null | share_dialog_lifecycle_init | hand-fixture | match |
| share_dialog_lifecycle_init_icon_closed | share_dialog_lifecycle_init_icon | hand-fixture | match |
| share_dialog_lifecycle_init_icon_empty_spec | share_dialog_lifecycle_init_icon | hand-fixture | match |
| share_dialog_lifecycle_init_icon_err | share_dialog_lifecycle_init_icon | hand-fixture | match |
| share_dialog_lifecycle_init_icon_no_page_uri | share_dialog_lifecycle_init_icon | hand-fixture | match |
| share_dialog_lifecycle_init_icon_ok_none | share_dialog_lifecycle_init_icon | hand-fixture | match |
| share_dialog_lifecycle_init_icon_ok_some | share_dialog_lifecycle_init_icon | hand-fixture | match |
| share_dialog_lifecycle_init_pref_default | share_dialog_lifecycle_init | hand-fixture | match |
| share_dialog_lifecycle_scale_negative | share_dialog_lifecycle_scale | hand-fixture | match |
| share_dialog_lifecycle_scale_normal | share_dialog_lifecycle_scale | hand-fixture | match |
| share_dialog_lifecycle_scale_quadruple | share_dialog_lifecycle_scale | hand-fixture | match |
| share_dialog_lifecycle_scale_zero_width | share_dialog_lifecycle_scale | hand-fixture | match |
| share_dialog_lifecycle_share_guard | share_dialog_lifecycle_on_share_pressed | hand-fixture | match |
| share_dialog_lifecycle_share_ok_author_empty | share_dialog_lifecycle_on_share_pressed | hand-fixture | match |
| share_dialog_lifecycle_share_ok_elapsed_over_pulse | share_dialog_lifecycle_on_share_pressed | hand-fixture | match |
| share_dialog_lifecycle_share_ok_empty_name_fallback | share_dialog_lifecycle_on_share_pressed | hand-fixture | match |
| share_dialog_lifecycle_share_ok_err | share_dialog_lifecycle_on_share_pressed | hand-fixture | match |
| share_dialog_lifecycle_share_ok_full | share_dialog_lifecycle_on_share_pressed | hand-fixture | match |
| share_dialog_lifecycle_share_ok_preview_hide | share_dialog_lifecycle_on_share_pressed | hand-fixture | match |
| share_dialog_lifecycle_share_ok_whitespace_name | share_dialog_lifecycle_on_share_pressed | hand-fixture | match |
| share_dialog_mouse_to_signature_coords_exponent | share_dialog_mouse_to_signature_coords | hand-fixture | match |
| share_dialog_mouse_to_signature_coords_fractional | share_dialog_mouse_to_signature_coords | hand-fixture | match |
| share_dialog_mouse_to_signature_coords_negative | share_dialog_mouse_to_signature_coords | hand-fixture | match |
| share_dialog_mouse_to_signature_coords_normal | share_dialog_mouse_to_signature_coords | hand-fixture | match |
| share_dialog_mouse_to_signature_coords_zero_offset | share_dialog_mouse_to_signature_coords | hand-fixture | match |
| share_dialog_observe_case_difference | share_dialog_observe | hand-fixture | match |
| share_dialog_observe_empty_topic | share_dialog_observe | hand-fixture | match |
| share_dialog_observe_kill_topic | share_dialog_observe | hand-fixture | match |
| share_dialog_observe_update_topic | share_dialog_observe | hand-fixture | match |
| share_dialog_pan_mousedown_primary | share_dialog_add_event_listener | hand-fixture | match |
| share_dialog_pan_mousedown_secondary | share_dialog_add_event_listener | hand-fixture | match |
| share_dialog_pan_mousemove_negative | share_dialog_add_event_listener | hand-fixture | match |
| share_dialog_pan_mousemove_pan | share_dialog_add_event_listener | hand-fixture | match |
| share_dialog_pan_mousemove_scale_zero | share_dialog_add_event_listener | hand-fixture | match |
| share_dialog_pan_mousemove_without_drag | share_dialog_add_event_listener | hand-fixture | match |
| share_dialog_pane_style_flipped_with_signature | share_dialog_update_pane_button_style | hand-fixture | match |
| share_dialog_pane_style_flipped_without_signature | share_dialog_update_pane_button_style | hand-fixture | match |
| share_dialog_pane_style_not_flipped | share_dialog_update_pane_button_style | hand-fixture | match |
| share_dialog_receive_init_author_empty | share_dialog_receive_init | hand-fixture | match |
| share_dialog_receive_init_full | share_dialog_receive_init | hand-fixture | match |
| share_dialog_receive_init_icon_chrome | share_dialog_receive_init | hand-fixture | match |
| share_dialog_receive_init_icon_empty | share_dialog_receive_init | hand-fixture | match |
| share_dialog_receive_init_icon_http | share_dialog_receive_init | hand-fixture | match |
| share_dialog_receive_init_icon_null | share_dialog_receive_init | hand-fixture | match |
| share_dialog_receive_init_preview_http | share_dialog_receive_init | hand-fixture | match |
| share_dialog_receive_init_preview_null | share_dialog_receive_init | hand-fixture | match |
| share_dialog_receive_init_signature_null | share_dialog_receive_init | hand-fixture | match |
| share_dialog_reset_signature_fractional | share_dialog_reset_signature | hand-fixture | match |
| share_dialog_reset_signature_guard | share_dialog_reset_signature | hand-fixture | match |
| share_dialog_reset_signature_normal | share_dialog_reset_signature | hand-fixture | match |
| share_dialog_reset_signature_zero_length | share_dialog_reset_signature | hand-fixture | match |
| share_dialog_right_pane_flipped_with_signature | share_dialog_on_right_pane_button_click | hand-fixture | match |
| share_dialog_right_pane_flipped_without_signature | share_dialog_on_right_pane_button_click | hand-fixture | match |
| share_dialog_right_pane_not_flipped | share_dialog_on_right_pane_button_click | hand-fixture | match |
| share_dialog_screenshot_canvas_missing | share_dialog_draw_screenshot | hand-fixture | match |
| share_dialog_screenshot_clamp_to_zero | share_dialog_draw_screenshot | hand-fixture | match |
| share_dialog_screenshot_fractional_zoom | share_dialog_draw_screenshot | hand-fixture | match |
| share_dialog_screenshot_hidden_false | share_dialog_set_screenshot_hidden | hand-fixture | match |
| share_dialog_screenshot_hidden_true | share_dialog_set_screenshot_hidden | hand-fixture | match |
| share_dialog_screenshot_snapshot_missing | share_dialog_draw_screenshot | hand-fixture | match |
| share_dialog_screenshot_zoom1_exact | share_dialog_draw_screenshot | hand-fixture | match |
| share_dialog_screenshot_zoom2_panned | share_dialog_draw_screenshot | hand-fixture | match |
| share_dialog_serialize_signature_all_filtered | share_dialog_serialize_signature | hand-fixture | match |
| share_dialog_serialize_signature_filtered | share_dialog_serialize_signature | hand-fixture | match |
| share_dialog_serialize_signature_no_signature | share_dialog_serialize_signature | hand-fixture | match |
| share_dialog_serialize_signature_single | share_dialog_serialize_signature | hand-fixture | match |
| share_dialog_serialize_signature_viewbox_null | share_dialog_serialize_signature | hand-fixture | match |
| share_dialog_signature_mouse_down_fractional | share_dialog_signature_mouse_down | hand-fixture | match |
| share_dialog_signature_mouse_down_nan_coords | share_dialog_signature_mouse_down | hand-fixture | match |
| share_dialog_signature_mouse_down_negative | share_dialog_signature_mouse_down | hand-fixture | match |
| share_dialog_signature_mouse_down_normal | share_dialog_signature_mouse_down | hand-fixture | match |
| share_dialog_signature_mouse_down_removing_guard | share_dialog_signature_mouse_down | hand-fixture | match |
| share_dialog_signature_mouse_move_at_threshold | share_dialog_signature_mouse_move | hand-fixture | match |
| share_dialog_signature_mouse_move_below_threshold | share_dialog_signature_mouse_move | hand-fixture | match |
| share_dialog_signature_mouse_move_beyond_threshold | share_dialog_signature_mouse_move | hand-fixture | match |
| share_dialog_signature_mouse_move_first_point | share_dialog_signature_mouse_move | hand-fixture | match |
| share_dialog_signature_mouse_move_negative | share_dialog_signature_mouse_move | hand-fixture | match |
| share_dialog_signature_mouse_move_null_path | share_dialog_signature_mouse_move | hand-fixture | match |
| share_dialog_signature_mouse_move_removing | share_dialog_signature_mouse_move | hand-fixture | match |
| share_dialog_signature_mouse_up_cleared | share_dialog_signature_mouse_up | hand-fixture | match |
| share_dialog_signature_mouse_up_empty_state | share_dialog_signature_mouse_up | hand-fixture | match |
| share_manager_clear_host_tab_subtitle_no_attribute | share_manager_clear_host_tab_subtitle | hand-fixture | match |
| share_manager_clear_host_tab_subtitle_no_tab | share_manager_clear_host_tab_subtitle | hand-fixture | match |
| share_manager_clear_host_tab_subtitle_rides | share_manager_clear_host_tab_subtitle | hand-fixture | match |
| share_manager_enabled_private_window | share_manager_enabled | hand-fixture | match |
| share_manager_enabled_public_window | share_manager_enabled | hand-fixture | match |
| share_manager_ensure_styles_already_loaded | share_manager_ensure_styles | hand-fixture | match |
| share_manager_ensure_styles_loads | share_manager_ensure_styles | hand-fixture | match |
| share_manager_folder_empty_items | share_manager_folder | hand-fixture | match |
| share_manager_folder_empty_label_fallback | share_manager_folder | hand-fixture | match |
| share_manager_folder_label_rides | share_manager_folder | hand-fixture | match |
| share_manager_folder_nested_items | share_manager_folder | hand-fixture | match |
| share_manager_folder_null_label_fallback | share_manager_folder | hand-fixture | match |
| share_manager_gradient_color_all_default_nullish | share_manager_gradient_color | hand-fixture | match |
| share_manager_gradient_color_css_parse_once | share_manager_gradient_color | hand-fixture | match |
| share_manager_gradient_color_elements_three_base | share_manager_gradient_color | hand-fixture | match |
| share_manager_gradient_color_full_field_set | share_manager_gradient_color | hand-fixture | match |
| share_manager_gradient_color_lightness_fraction | share_manager_gradient_color | hand-fixture | match |
| share_manager_gradient_color_lightness_zero_string | share_manager_gradient_color | hand-fixture | match |
| share_manager_gradient_color_long_array_slices | share_manager_gradient_color | hand-fixture | match |
| share_manager_gradient_color_non_boolean_fields_absent | share_manager_gradient_color | hand-fixture | match |
| share_manager_gradient_color_other_domain_rejects | share_manager_gradient_color | hand-fixture | match |
| share_manager_gradient_color_parse_null_rejects | share_manager_gradient_color | hand-fixture | match |
| share_manager_gradient_color_position_absent | share_manager_gradient_color | hand-fixture | match |
| share_manager_gradient_color_position_both_finite | share_manager_gradient_color | hand-fixture | match |
| share_manager_gradient_color_short_array_rejects | share_manager_gradient_color | hand-fixture | match |
| share_manager_gradient_color_type_fallback_empty | share_manager_gradient_color | hand-fixture | match |
| share_manager_icon_chrome_prefix_passes | share_manager_icon | hand-fixture | match |
| share_manager_icon_data_prefix_passes | share_manager_icon | hand-fixture | match |
| share_manager_icon_moz_remote_catch_empty | share_manager_icon | hand-fixture | match |
| share_manager_icon_moz_remote_unwrap_empty | share_manager_icon | hand-fixture | match |
| share_manager_icon_moz_remote_unwrap_ok | share_manager_icon | hand-fixture | match |
| share_manager_icon_null_attr_fallback | share_manager_icon | hand-fixture | match |
| share_manager_icon_null_attr_no_unwrap_query | share_manager_icon | hand-fixture | match |
| share_manager_icon_other_prefix_fails | share_manager_icon | hand-fixture | match |
| share_manager_import_gradient_color_custom_floats | share_manager_import_gradient_color | hand-fixture | match |
| share_manager_import_gradient_color_custom_numeric | share_manager_import_gradient_color | hand-fixture | match |
| share_manager_import_gradient_color_custom_strings | share_manager_import_gradient_color | hand-fixture | match |
| share_manager_import_gradient_color_identity | share_manager_import_gradient_color | hand-fixture | match |
| share_manager_import_gradient_color_short_array | share_manager_import_gradient_color | hand-fixture | match |
| share_manager_import_gradient_color_spread_keeps_fields | share_manager_import_gradient_color | hand-fixture | match |
| share_manager_items_branch_order_preserved | share_manager_items | hand-fixture | match |
| share_manager_items_empty_attr_skips_seam | share_manager_items | hand-fixture | match |
| share_manager_items_empty_children | share_manager_items | hand-fixture | match |
| share_manager_items_folder_pushes_unconditionally | share_manager_items | hand-fixture | match |
| share_manager_items_glance_attr_skips_seam | share_manager_items | hand-fixture | match |
| share_manager_items_member_glance_ignored | share_manager_items | hand-fixture | match |
| share_manager_items_member_null_drops | share_manager_items | hand-fixture | match |
| share_manager_items_mixed_all_branches | share_manager_items | hand-fixture | match |
| share_manager_items_null_tab_answer_drops | share_manager_items | hand-fixture | match |
| share_manager_items_pinned_propagates_both_sites | share_manager_items | hand-fixture | match |
| share_manager_items_short_circuit_no_glance_query | share_manager_items | hand-fixture | match |
| share_manager_items_split_attr_missing_no_seam | share_manager_items | hand-fixture | match |
| share_manager_items_split_degenerate_falls_through | share_manager_items | hand-fixture | match |
| share_manager_items_split_success_continues | share_manager_items | hand-fixture | match |
| share_manager_items_tab_pushed | share_manager_items | hand-fixture | match |
| share_manager_parse_css_color_case_insensitive_upper | share_manager_parse_css_color | hand-fixture | match |
| share_manager_parse_css_color_decimal_run | share_manager_parse_css_color | hand-fixture | match |
| share_manager_parse_css_color_dot_needs_trailing_digit | share_manager_parse_css_color | hand-fixture | match |
| share_manager_parse_css_color_fewer_runs_null | share_manager_parse_css_color | hand-fixture | match |
| share_manager_parse_css_color_five_hex_digits_null | share_manager_parse_css_color | hand-fixture | match |
| share_manager_parse_css_color_more_runs_slice | share_manager_parse_css_color | hand-fixture | match |
| share_manager_parse_css_color_rgb_form | share_manager_parse_css_color | hand-fixture | match |
| share_manager_parse_css_color_rgba_alpha_dropped | share_manager_parse_css_color | hand-fixture | match |
| share_manager_parse_css_color_six_digit | share_manager_parse_css_color | hand-fixture | match |
| share_manager_parse_css_color_space_form | share_manager_parse_css_color | hand-fixture | match |
| share_manager_parse_css_color_three_digit_expand | share_manager_parse_css_color | hand-fixture | match |
| share_manager_parse_css_color_trim_and_case | share_manager_parse_css_color | hand-fixture | match |
| share_manager_set_host_tab_subtitle_no_tab | share_manager_set_host_tab_subtitle | hand-fixture | match |
| share_manager_set_host_tab_subtitle_rides | share_manager_set_host_tab_subtitle | hand-fixture | match |
| share_manager_set_host_tab_subtitle_sublabel_null | share_manager_set_host_tab_subtitle | hand-fixture | match |
| share_manager_share_folder_guard_not_zen | share_manager_share_folder | hand-fixture | match |
| share_manager_share_folder_guard_null_folder | share_manager_share_folder | hand-fixture | match |
| share_manager_share_folder_label_fallback | share_manager_share_folder | hand-fixture | match |
| share_manager_share_folder_rides | share_manager_share_folder | hand-fixture | match |
| share_manager_share_split_view_empty_error | share_manager_share_split_view | hand-fixture | match |
| share_manager_share_split_view_filter_empty_tab | share_manager_share_split_view | hand-fixture | match |
| share_manager_share_split_view_guard_no_attribute | share_manager_share_split_view | hand-fixture | match |
| share_manager_share_split_view_guard_null_group | share_manager_share_split_view | hand-fixture | match |
| share_manager_share_split_view_rides | share_manager_share_split_view | hand-fixture | match |
| share_manager_show_create_error_auth | share_manager_show_create_error | hand-fixture | match |
| share_manager_show_create_error_empty | share_manager_show_create_error | hand-fixture | match |
| share_manager_show_create_error_network | share_manager_show_create_error | hand-fixture | match |
| share_manager_show_create_error_rate_limited | share_manager_show_create_error | hand-fixture | match |
| share_manager_show_create_error_too_large | share_manager_show_create_error | hand-fixture | match |
| share_manager_show_create_error_undefined_code | share_manager_show_create_error | hand-fixture | match |
| share_manager_show_create_error_unknown_code | share_manager_show_create_error | hand-fixture | match |
| share_manager_split_group_all_empty_null | share_manager_split_group | hand-fixture | match |
| share_manager_split_group_empty_filtered_before_serialize | share_manager_split_group | hand-fixture | match |
| share_manager_split_group_max_tabs_slice | share_manager_split_group | hand-fixture | match |
| share_manager_split_group_max_tabs_zero_empty_slice | share_manager_split_group | hand-fixture | match |
| share_manager_split_group_null_answer_drops | share_manager_split_group | hand-fixture | match |
| share_manager_split_group_one_tab_null | share_manager_split_group | hand-fixture | match |
| share_manager_split_group_pinned_flag_rides_leg | share_manager_split_group | hand-fixture | match |
| share_manager_split_group_two_kept | share_manager_split_group | hand-fixture | match |
| share_manager_tab_basic_with_label | share_manager_tab | hand-fixture | match |
| share_manager_tab_case_insensitive_url | share_manager_tab | hand-fixture | match |
| share_manager_tab_empty_icon_answer_absent | share_manager_tab | hand-fixture | match |
| share_manager_tab_empty_label_absent | share_manager_tab | hand-fixture | match |
| share_manager_tab_empty_url_rejects | share_manager_tab | hand-fixture | match |
| share_manager_tab_ftp_url_rejects | share_manager_tab | hand-fixture | match |
| share_manager_tab_http_scheme_passes | share_manager_tab | hand-fixture | match |
| share_manager_tab_image_key | share_manager_tab | hand-fixture | match |
| share_manager_tab_null_url_rejects | share_manager_tab | hand-fixture | match |
| share_manager_tab_pinned_flag | share_manager_tab | hand-fixture | match |
| share_manager_theme_all_null_colors | share_manager_theme | hand-fixture | match |
| share_manager_theme_empty_colors_null | share_manager_theme | hand-fixture | match |
| share_manager_theme_gradient_two_colors | share_manager_theme | hand-fixture | match |
| share_manager_theme_non_array_colors | share_manager_theme | hand-fixture | match |
| share_manager_theme_non_gradient_null | share_manager_theme | hand-fixture | match |
| share_manager_theme_null_theme_type | share_manager_theme | hand-fixture | match |
| share_manager_theme_partial_filter | share_manager_theme | hand-fixture | match |
| space_creation_connected_move_callback_basic | space_creation_connected_move_callback | hand-fixture | match |
| space_creation_connected_move_callback_repeated | space_creation_connected_move_callback | hand-fixture | match |
| space_creation_current_profile_large | space_creation_current_profile | hand-fixture | match |
| space_creation_current_profile_negative | space_creation_current_profile | hand-fixture | match |
| space_creation_current_profile_undefined | space_creation_current_profile | hand-fixture | match |
| space_creation_current_profile_value | space_creation_current_profile | hand-fixture | match |
| space_creation_current_profile_zero | space_creation_current_profile | hand-fixture | match |
| space_creation_elements_to_disable_basic | space_creation_elements_to_disable | hand-fixture | match |
| space_creation_on_profile_command_anchor_large | space_creation_on_profile_command | hand-fixture | match |
| space_creation_on_profile_command_anchor_zero | space_creation_on_profile_command | hand-fixture | match |
| space_creation_on_profile_command_basic | space_creation_on_profile_command | hand-fixture | match |
| space_creation_on_profile_popup_command_absent_early | space_creation_on_profile_popup_command | hand-fixture | match |
| space_creation_on_profile_popup_command_empty_parse_fires | space_creation_on_profile_popup_command | hand-fixture | match |
| space_creation_on_profile_popup_command_happy_path | space_creation_on_profile_popup_command | hand-fixture | match |
| space_creation_on_profile_popup_command_leg_order | space_creation_on_profile_popup_command | hand-fixture | match |
| space_creation_on_profile_popup_command_nan_early | space_creation_on_profile_popup_command | hand-fixture | match |
| space_creation_on_profile_popup_command_negative_fires | space_creation_on_profile_popup_command | hand-fixture | match |
| space_creation_on_profile_popup_command_zero_fires | space_creation_on_profile_popup_command | hand-fixture | match |
| space_creation_previous_workspace_id_absent | space_creation_previous_workspace_id | hand-fixture | match |
| space_creation_previous_workspace_id_basic | space_creation_previous_workspace_id | hand-fixture | match |
| space_creation_previous_workspace_id_empty_value | space_creation_previous_workspace_id | hand-fixture | match |
| space_creation_previous_workspace_id_independence | space_creation_previous_workspace_id | hand-fixture | match |
| space_creation_set_current_profile_basic | space_creation_set_current_profile | hand-fixture | match |
| space_creation_set_current_profile_empty_name | space_creation_set_current_profile | hand-fixture | match |
| space_creation_set_current_profile_id_large | space_creation_set_current_profile | hand-fixture | match |
| space_creation_set_current_profile_id_negative | space_creation_set_current_profile | hand-fixture | match |
| space_creation_set_current_profile_id_zero | space_creation_set_current_profile | hand-fixture | match |
| space_creation_set_current_profile_name_verbatim | space_creation_set_current_profile | hand-fixture | match |
| space_creation_workspace_id_absent | space_creation_workspace_id | hand-fixture | match |
| space_creation_workspace_id_basic | space_creation_workspace_id | hand-fixture | match |
| space_creation_workspace_id_empty_value | space_creation_workspace_id | hand-fixture | match |
| space_creation_workspace_id_special_value | space_creation_workspace_id | hand-fixture | match |
| space_element_active_absent | space_element_active | hand-fixture | match |
| space_element_active_present | space_element_active | hand-fixture | match |
| space_element_add_event_listener_click_button0_pinned | space_element_add_event_listener | hand-fixture | match |
| space_element_add_event_listener_click_button0_unpinned | space_element_add_event_listener | hand-fixture | match |
| space_element_add_event_listener_click_button1_pinned | space_element_add_event_listener | hand-fixture | match |
| space_element_add_event_listener_icon_dblclick_pinned | space_element_add_event_listener | hand-fixture | match |
| space_element_add_event_listener_icon_dblclick_unpinned | space_element_add_event_listener | hand-fixture | match |
| space_element_add_event_listener_name_dblclick_pinned | space_element_add_event_listener | hand-fixture | match |
| space_element_add_event_listener_name_dblclick_unpinned | space_element_add_event_listener | hand-fixture | match |
| space_element_add_event_listener_tabclose_pinned | space_element_add_event_listener | hand-fixture | match |
| space_element_add_event_listener_tabclose_unpinned | space_element_add_event_listener | hand-fixture | match |
| space_element_anchor_scroll_to_tab_inf | space_element_anchor_scroll_to_tab | hand-fixture | match |
| space_element_anchor_scroll_to_tab_nan | space_element_anchor_scroll_to_tab | hand-fixture | match |
| space_element_anchor_scroll_to_tab_negative_half_tie | space_element_anchor_scroll_to_tab | hand-fixture | match |
| space_element_anchor_scroll_to_tab_negative_zero | space_element_anchor_scroll_to_tab | hand-fixture | match |
| space_element_anchor_scroll_to_tab_typical | space_element_anchor_scroll_to_tab | hand-fixture | match |
| space_element_can_offer_scroll_to_tab_id_absent | space_element_can_offer_scroll_to_tab | hand-fixture | match |
| space_element_can_offer_scroll_to_tab_id_mismatch | space_element_can_offer_scroll_to_tab | hand-fixture | match |
| space_element_can_offer_scroll_to_tab_no_owner | space_element_can_offer_scroll_to_tab | hand-fixture | match |
| space_element_can_offer_scroll_to_tab_not_active | space_element_can_offer_scroll_to_tab | hand-fixture | match |
| space_element_can_offer_scroll_to_tab_owner_hidden | space_element_can_offer_scroll_to_tab | hand-fixture | match |
| space_element_can_offer_scroll_to_tab_pass | space_element_can_offer_scroll_to_tab | hand-fixture | match |
| space_element_can_offer_scroll_to_tab_show_false | space_element_can_offer_scroll_to_tab | hand-fixture | match |
| space_element_check_pins_existence_equal | space_element_check_pins_existence | hand-fixture | match |
| space_element_check_pins_existence_greater | space_element_check_pins_existence | hand-fixture | match |
| space_element_check_pins_existence_less | space_element_check_pins_existence | hand-fixture | match |
| space_element_clear_theme_styles_typical | space_element_clear_theme_styles | hand-fixture | match |
| space_element_connected_callback_alt_handles | space_element_connected_callback | hand-fixture | match |
| space_element_connected_callback_typical | space_element_connected_callback | hand-fixture | match |
| space_element_disconnected_callback_abort_only | space_element_disconnected_callback | hand-fixture | match |
| space_element_disconnected_callback_both | space_element_disconnected_callback | hand-fixture | match |
| space_element_disconnected_callback_disconnect_only | space_element_disconnected_callback | hand-fixture | match |
| space_element_disconnected_callback_none | space_element_disconnected_callback | hand-fixture | match |
| space_element_dispatch_event_from_scrollbox_overflow | space_element_dispatch_event_from_scrollbox | hand-fixture | match |
| space_element_dispatch_event_from_scrollbox_underflow | space_element_dispatch_event_from_scrollbox | hand-fixture | match |
| space_element_follow_own_overflow_foreign_target | space_element_follow_own_overflow | hand-fixture | match |
| space_element_follow_own_overflow_same_target | space_element_follow_own_overflow | hand-fixture | match |
| space_element_follow_own_overflow_same_target_alt_handles | space_element_follow_own_overflow | hand-fixture | match |
| space_element_group_container_set | space_element_group_container | hand-fixture | match |
| space_element_group_container_unset | space_element_group_container | hand-fixture | match |
| space_element_group_start_element_set | space_element_group_start_element | hand-fixture | match |
| space_element_group_start_element_unset | space_element_group_start_element | hand-fixture | match |
| space_element_handle_event_active | space_element_handle_event | hand-fixture | match |
| space_element_handle_event_inactive | space_element_handle_event | hand-fixture | match |
| space_element_handle_popup_hidden_matching | space_element_handle_popup_hidden | hand-fixture | match |
| space_element_handle_popup_hidden_mismatch | space_element_handle_popup_hidden | hand-fixture | match |
| space_element_has_collapsed_pinned_tabs_absent | space_element_has_collapsed_pinned_tabs | hand-fixture | match |
| space_element_has_collapsed_pinned_tabs_present | space_element_has_collapsed_pinned_tabs | hand-fixture | match |
| space_element_has_pinned_tabs_absent | space_element_has_pinned_tabs | hand-fixture | match |
| space_element_has_pinned_tabs_present | space_element_has_pinned_tabs | hand-fixture | match |
| space_element_hide_scroll_to_tab_direction_absent | space_element_hide_scroll_to_tab | hand-fixture | match |
| space_element_hide_scroll_to_tab_direction_up_matching | space_element_hide_scroll_to_tab | hand-fixture | match |
| space_element_hide_scroll_to_tab_not_shown | space_element_hide_scroll_to_tab | hand-fixture | match |
| space_element_hide_scroll_to_tab_reduce_motion | space_element_hide_scroll_to_tab | hand-fixture | match |
| space_element_hide_scroll_to_tab_stale_seq | space_element_hide_scroll_to_tab | hand-fixture | match |
| space_element_inherited_attributes_typical | space_element_inherited_attributes | hand-fixture | match |
| space_element_markup_template_constant | space_element_markup | hand-fixture | match |
| space_element_move_tab_to_button_markup_typical | space_element_move_tab_to_button_markup | hand-fixture | match |
| space_element_new_tab_button_found | space_element_new_tab_button | hand-fixture | match |
| space_element_new_tab_button_missing | space_element_new_tab_button | hand-fixture | match |
| space_element_offer_new_tab_paste_and_search_empty_flip_removal | space_element_offer_new_tab_paste_and_search | hand-fixture | match |
| space_element_offer_new_tab_paste_and_search_empty_flip_silence | space_element_offer_new_tab_paste_and_search | hand-fixture | match |
| space_element_offer_new_tab_paste_and_search_false_absent | space_element_offer_new_tab_paste_and_search | hand-fixture | match |
| space_element_offer_new_tab_paste_and_search_false_present | space_element_offer_new_tab_paste_and_search | hand-fixture | match |
| space_element_offer_new_tab_paste_and_search_offer_fresh | space_element_offer_new_tab_paste_and_search | hand-fixture | match |
| space_element_offer_new_tab_paste_and_search_offer_noop_present | space_element_offer_new_tab_paste_and_search | hand-fixture | match |
| space_element_on_actions_command_alt_handles | space_element_on_actions_command | hand-fixture | match |
| space_element_on_actions_command_typical | space_element_on_actions_command | hand-fixture | match |
| space_element_on_gradient_cache_changed_cache_hit_silence | space_element_on_gradient_cache_changed | hand-fixture | match |
| space_element_on_gradient_cache_changed_cache_miss_changed | space_element_on_gradient_cache_changed | hand-fixture | match |
| space_element_on_gradient_cache_changed_explicit_dark | space_element_on_gradient_cache_changed | hand-fixture | match |
| space_element_on_gradient_cache_changed_explicit_light | space_element_on_gradient_cache_changed | hand-fixture | match |
| space_element_on_gradient_cache_changed_implicit_ignores_dark | space_element_on_gradient_cache_changed | hand-fixture | match |
| space_element_on_gradient_cache_changed_no_workspace | space_element_on_gradient_cache_changed | hand-fixture | match |
| space_element_on_gradient_cache_changed_order_insertion | space_element_on_gradient_cache_changed | hand-fixture | match |
| space_element_on_indicator_rename_finished_empty | space_element_on_indicator_rename_finished | hand-fixture | match |
| space_element_on_indicator_rename_finished_typical | space_element_on_indicator_rename_finished | hand-fixture | match |
| space_element_on_indicator_rename_finished_whitespace | space_element_on_indicator_rename_finished | hand-fixture | match |
| space_element_on_key_accel_down | space_element_on_key | hand-fixture | match |
| space_element_on_key_accel_up | space_element_on_key | hand-fixture | match |
| space_element_on_selected_tab_visibility_cannot_offer | space_element_on_selected_tab_visibility | hand-fixture | match |
| space_element_on_selected_tab_visibility_entry_absent | space_element_on_selected_tab_visibility | hand-fixture | match |
| space_element_on_selected_tab_visibility_glance_closing | space_element_on_selected_tab_visibility | hand-fixture | match |
| space_element_on_selected_tab_visibility_intersecting | space_element_on_selected_tab_visibility | hand-fixture | match |
| space_element_on_selected_tab_visibility_never_was_visible | space_element_on_selected_tab_visibility | hand-fixture | match |
| space_element_on_selected_tab_visibility_not_overflowing | space_element_on_selected_tab_visibility | hand-fixture | match |
| space_element_on_selected_tab_visibility_show_down_null_icon | space_element_on_selected_tab_visibility | hand-fixture | match |
| space_element_on_selected_tab_visibility_show_up_equality | space_element_on_selected_tab_visibility | hand-fixture | match |
| space_element_open_move_tabs_to_workspace_panel_closest_null | space_element_open_move_tabs_to_workspace_panel | hand-fixture | match |
| space_element_open_move_tabs_to_workspace_panel_command_fires | space_element_open_move_tabs_to_workspace_panel | hand-fixture | match |
| space_element_open_move_tabs_to_workspace_panel_popuphidden_fires | space_element_open_move_tabs_to_workspace_panel | hand-fixture | match |
| space_element_open_move_tabs_to_workspace_panel_two_workspaces | space_element_open_move_tabs_to_workspace_panel | hand-fixture | match |
| space_element_open_move_tabs_to_workspace_panel_zero_workspaces | space_element_open_move_tabs_to_workspace_panel | hand-fixture | match |
| space_element_overflows_false | space_element_overflows | hand-fixture | match |
| space_element_overflows_true | space_element_overflows | hand-fixture | match |
| space_element_preview_clipboard_all_whitespace | space_element_preview_clipboard | hand-fixture | match |
| space_element_preview_clipboard_cap_ascii_250 | space_element_preview_clipboard | hand-fixture | match |
| space_element_preview_clipboard_cap_cyrillic_250 | space_element_preview_clipboard | hand-fixture | match |
| space_element_preview_clipboard_collapse_typical | space_element_preview_clipboard | hand-fixture | match |
| space_element_preview_clipboard_empty | space_element_preview_clipboard | hand-fixture | match |
| space_element_preview_clipboard_leading_trailing | space_element_preview_clipboard | hand-fixture | match |
| space_element_preview_clipboard_mixed_collapse_cap | space_element_preview_clipboard | hand-fixture | match |
| space_element_scroll_to_tab_button_cache_hit | space_element_scroll_to_tab_button | hand-fixture | match |
| space_element_scroll_to_tab_button_requery_found | space_element_scroll_to_tab_button | hand-fixture | match |
| space_element_scroll_to_tab_button_requery_null | space_element_scroll_to_tab_button | hand-fixture | match |
| space_element_set_active_false | space_element_set_active | hand-fixture | match |
| space_element_set_active_true | space_element_set_active | hand-fixture | match |
| space_element_setup_new_tab_paste_and_search_typical | space_element_setup_new_tab_paste_and_search | hand-fixture | match |
| space_element_setup_scroll_to_selected_tab_click_guard_fail | space_element_setup_scroll_to_selected_tab | hand-fixture | match |
| space_element_setup_scroll_to_selected_tab_click_guard_pass | space_element_setup_scroll_to_selected_tab | hand-fixture | match |
| space_element_setup_scroll_to_selected_tab_observer_empty | space_element_setup_scroll_to_selected_tab | hand-fixture | match |
| space_element_setup_scroll_to_selected_tab_observer_last_entry | space_element_setup_scroll_to_selected_tab | hand-fixture | match |
| space_element_setup_scroll_to_selected_tab_typical | space_element_setup_scroll_to_selected_tab | hand-fixture | match |
| space_element_show_scroll_to_tab_animate_down | space_element_show_scroll_to_tab | hand-fixture | match |
| space_element_show_scroll_to_tab_animate_up | space_element_show_scroll_to_tab | hand-fixture | match |
| space_element_show_scroll_to_tab_reduce_motion | space_element_show_scroll_to_tab | hand-fixture | match |
| space_element_show_scroll_to_tab_was_shown | space_element_show_scroll_to_tab | hand-fixture | match |
| space_element_tab_pin_callback_typical | space_element_tab_pin_callback | hand-fixture | match |
| space_element_toggle_zero_observable | space_element_toggle | hand-fixture | match |
| space_element_unwatch_new_tab_paste_modifier_abort_null | space_element_unwatch_new_tab_paste_modifier | hand-fixture | match |
| space_element_unwatch_new_tab_paste_modifier_abort_present | space_element_unwatch_new_tab_paste_modifier | hand-fixture | match |
| space_element_update_overflow_no_scrollbox | space_element_update_overflow | hand-fixture | match |
| space_element_update_overflow_overflowing | space_element_update_overflow | hand-fixture | match |
| space_element_update_overflow_underflowing | space_element_update_overflow | hand-fixture | match |
| space_element_watch_new_tab_paste_modifier_already_watching | space_element_watch_new_tab_paste_modifier | hand-fixture | match |
| space_element_watch_new_tab_paste_modifier_first_enter | space_element_watch_new_tab_paste_modifier | hand-fixture | match |
| space_element_watch_selected_tab_no_observer | space_element_watch_selected_tab | hand-fixture | match |
| space_element_watch_selected_tab_null_to_null | space_element_watch_selected_tab | hand-fixture | match |
| space_element_watch_selected_tab_offer_lost | space_element_watch_selected_tab | hand-fixture | match |
| space_element_watch_selected_tab_old_null_change | space_element_watch_selected_tab | hand-fixture | match |
| space_element_watch_selected_tab_same_tab | space_element_watch_selected_tab | hand-fixture | match |
| space_element_watch_selected_tab_switch_tab | space_element_watch_selected_tab | hand-fixture | match |
| space_element_workspace_uuid_empty_id | space_element_workspace_uuid | hand-fixture | match |
| space_element_workspace_uuid_typical | space_element_workspace_uuid | hand-fixture | match |
| spaces_add_color_to_custom_list_empty_color_inert | add_color_to_custom_list | hand-fixture | match |
| spaces_add_color_to_custom_list_empty_list_appends | add_color_to_custom_list | hand-fixture | match |
| spaces_add_color_to_custom_list_inert_payload_verbatim | add_color_to_custom_list | hand-fixture | match |
| spaces_add_color_to_custom_list_preserves_order_and_duplicates | add_color_to_custom_list | hand-fixture | match |
| spaces_add_custom_color_empty_input_returns_null | add_custom_color | hand-fixture | match |
| spaces_add_custom_color_hash_added_ascii_hex3 | add_custom_color | hand-fixture | match |
| spaces_add_custom_color_hash_added_hex6_upper | add_custom_color | hand-fixture | match |
| spaces_add_custom_color_hex_prefix_after_opacity_skip | add_custom_color | hand-fixture | match |
| spaces_add_custom_color_long_hash_no_append | add_custom_color | hand-fixture | match |
| spaces_add_custom_color_named_color_no_hash | add_custom_color | hand-fixture | match |
| spaces_add_custom_color_negative_opacity_dash_ff | add_custom_color | hand-fixture | match |
| spaces_add_custom_color_opacity_boundary_rounds_7f | add_custom_color | hand-fixture | match |
| spaces_add_custom_color_opacity_half_appends_80 | add_custom_color | hand-fixture | match |
| spaces_add_custom_color_opacity_none_default_no_append | add_custom_color | hand-fixture | match |
| spaces_add_custom_color_opacity_one_strict_no_append | add_custom_color | hand-fixture | match |
| spaces_add_custom_color_opacity_zero_appends_00 | add_custom_color | hand-fixture | match |
| spaces_add_custom_color_tiny_negative_rounds_to_00 | add_custom_color | hand-fixture | match |
| spaces_base_mix_at_center_ramp | base_mix_at | hand-fixture | match |
| spaces_base_mix_at_corner_u | base_mix_at | hand-fixture | match |
| spaces_base_mix_at_corner_v | base_mix_at | hand-fixture | match |
| spaces_base_mix_at_mid | base_mix_at | hand-fixture | match |
| spaces_blend_half | blend_colors | oracle | match |
| spaces_blend_hundred | blend_colors | oracle | match |
| spaces_blend_quarter | blend_colors | oracle | match |
| spaces_blend_zero | blend_colors | oracle | match |
| spaces_browser_background_element_forwards_handle_42 | browser_background_element | hand-fixture | match |
| spaces_browser_background_element_max_handle | browser_background_element | hand-fixture | match |
| spaces_browser_background_element_side_effect_value | browser_background_element | hand-fixture | match |
| spaces_browser_background_element_zero_handle | browser_background_element | hand-fixture | match |
| spaces_calculate_initial_position_achromatic_centre | calculate_initial_position | hand-fixture | match |
| spaces_calculate_initial_position_blue_branch | calculate_initial_position | hand-fixture | match |
| spaces_calculate_initial_position_green_branch | calculate_initial_position | hand-fixture | match |
| spaces_calculate_initial_position_green_mixed | calculate_initial_position | hand-fixture | match |
| spaces_calculate_initial_position_lightness_unread | calculate_initial_position | hand-fixture | match |
| spaces_calculate_initial_position_r_branch_first | calculate_initial_position | hand-fixture | match |
| spaces_calculate_initial_position_red_exact | calculate_initial_position | hand-fixture | match |
| spaces_calculate_initial_position_white_centre | calculate_initial_position | hand-fixture | match |
| spaces_can_be_transparent_mica_true | can_be_transparent | hand-fixture | match |
| spaces_can_be_transparent_neither_false | can_be_transparent | hand-fixture | match |
| spaces_can_be_transparent_platform_true | can_be_transparent | hand-fixture | match |
| spaces_color_harmonies_table | color_harmonies | hand-fixture | match |
| spaces_color_stop_opaque_sc1 | color_stop | hand-fixture | match |
| spaces_color_stop_opaque_sc_half | color_stop | hand-fixture | match |
| spaces_color_stop_translucent_sc1 | color_stop | hand-fixture | match |
| spaces_color_stop_translucent_sc_085 | color_stop | hand-fixture | match |
| spaces_color_to_rgb_css_falsy | color_to_rgb | hand-fixture | match |
| spaces_color_to_rgb_css_hit | color_to_rgb | hand-fixture | match |
| spaces_color_to_rgb_custom_irrelevant | color_to_rgb | hand-fixture | match |
| spaces_color_to_rgb_triple_passthrough | color_to_rgb | hand-fixture | match |
| spaces_color_to_rgb_truthy_zero | color_to_rgb | hand-fixture | match |
| spaces_composite_alpha_one | composite_over_underlay | oracle | match |
| spaces_composite_alpha_zero | composite_over_underlay | oracle | match |
| spaces_composite_default_alpha | composite_over_underlay | oracle | match |
| spaces_composite_exact_alpha_zero | composite_exact | hand-fixture | match |
| spaces_composite_exact_fractional | composite_exact | hand-fixture | match |
| spaces_composite_exact_mid_alpha | composite_exact | hand-fixture | match |
| spaces_composite_explicit_alpha | composite_over_underlay | oracle | match |
| spaces_contrast_black_black | contrast_ratio | oracle | match |
| spaces_contrast_red_green | contrast_ratio | oracle | match |
| spaces_contrast_white_black | contrast_ratio | oracle | match |
| spaces_contrast_white_white | contrast_ratio | oracle | match |
| spaces_cycle_texture_end_wraparound | cycle_texture | hand-fixture | match |
| spaces_cycle_texture_index_minus_one | cycle_texture | hand-fixture | match |
| spaces_cycle_texture_negative_kept | cycle_texture | hand-fixture | match |
| spaces_cycle_texture_next_entry | cycle_texture | hand-fixture | match |
| spaces_cycle_texture_none_reset_excludes_fill | cycle_texture | hand-fixture | match |
| spaces_cycle_texture_out_of_range_undefined | cycle_texture | hand-fixture | match |
| spaces_cycle_texture_start_wraparound | cycle_texture | hand-fixture | match |
| spaces_cycle_texture_zero_fill | cycle_texture | hand-fixture | match |
| spaces_cycle_texture_zero_step | cycle_texture | hand-fixture | match |
| spaces_editing_workspace_id_empty | editing_workspace_id | hand-fixture | match |
| spaces_editing_workspace_id_null | editing_workspace_id | oracle | match |
| spaces_editing_workspace_id_uuid | editing_workspace_id | hand-fixture | match |
| spaces_fix_theme_empty_no_crash | fix_theme | hand-fixture | match |
| spaces_fix_theme_existing_primary_untouched | fix_theme | hand-fixture | match |
| spaces_fix_theme_no_primary_sets_first | fix_theme | hand-fixture | match |
| spaces_fix_theme_scope_only_is_primary | fix_theme | hand-fixture | match |
| spaces_fix_theme_single_entry | fix_theme | hand-fixture | match |
| spaces_get_accent_color_for_ui_a1_dark_early_return | get_accent_color_for_ui | hand-fixture | match |
| spaces_get_accent_color_for_ui_a2_grayscale_early_return | get_accent_color_for_ui | hand-fixture | match |
| spaces_get_accent_color_for_ui_a3_light_blend_042 | get_accent_color_for_ui | hand-fixture | match |
| spaces_get_accent_color_for_ui_a4_instance_dark_062 | get_accent_color_for_ui | hand-fixture | match |
| spaces_get_accent_color_for_ui_a5_saturation_cap_red | get_accent_color_for_ui | hand-fixture | match |
| spaces_get_accent_color_for_ui_a6_negative_hue_wrap | get_accent_color_for_ui | hand-fixture | match |
| spaces_get_accent_color_for_ui_a7_near_black_round_edge | get_accent_color_for_ui | hand-fixture | match |
| spaces_get_accent_color_for_ui_a8_inert_bytes_dark | get_accent_color_for_ui | hand-fixture | match |
| spaces_get_angle_from_position_cardinal_east | get_angle_from_position | hand-fixture | match |
| spaces_get_angle_from_position_cardinal_north | get_angle_from_position | hand-fixture | match |
| spaces_get_angle_from_position_cardinal_south | get_angle_from_position | hand-fixture | match |
| spaces_get_angle_from_position_diagonal_ne | get_angle_from_position | hand-fixture | match |
| spaces_get_angle_from_position_offset_centre | get_angle_from_position | hand-fixture | match |
| spaces_get_browser_bg_case_sensitive | get_browser_bg | hand-fixture | match |
| spaces_get_browser_bg_opaque_dark | get_browser_bg | hand-fixture | match |
| spaces_get_browser_bg_opaque_light | get_browser_bg | hand-fixture | match |
| spaces_get_browser_bg_transparent_dark | get_browser_bg | hand-fixture | match |
| spaces_get_browser_bg_transparent_light_linux | get_browser_bg | hand-fixture | match |
| spaces_get_browser_bg_transparent_light_other | get_browser_bg | hand-fixture | match |
| spaces_get_color_from_position_angle_wrap_negative | get_color_from_position | hand-fixture | match |
| spaces_get_color_from_position_blackwhite_member_written | get_color_from_position | hand-fixture | match |
| spaces_get_color_from_position_center_negative_distance | get_color_from_position | hand-fixture | match |
| spaces_get_color_from_position_explicit_lightness_keeps_member | get_color_from_position | hand-fixture | match |
| spaces_get_color_from_position_hsb_member_kept_73 | get_color_from_position | hand-fixture | match |
| spaces_get_color_from_position_no_wrap_at_180 | get_color_from_position | hand-fixture | match |
| spaces_get_color_from_position_rect_left_top_unread | get_color_from_position | hand-fixture | match |
| spaces_get_color_from_position_white_boundary | get_color_from_position | hand-fixture | match |
| spaces_get_distance_from_center_family | get_distance_from_center | hand-fixture | match |
| spaces_get_distance_from_center_offset_centre | get_distance_from_center | hand-fixture | match |
| spaces_get_distance_from_center_origin | get_distance_from_center | hand-fixture | match |
| spaces_get_distance_from_center_pythagorean | get_distance_from_center | hand-fixture | match |
| spaces_get_gradient_for_workspace_d10_absent_theme | get_gradient_for_workspace | hand-fixture | match |
| spaces_get_gradient_for_workspace_d12_hit_false_flag | get_gradient_for_workspace | hand-fixture | match |
| spaces_get_gradient_for_workspace_d14_palette_dark | get_gradient_for_workspace | hand-fixture | match |
| spaces_get_gradient_for_workspace_d1_explicit_full_run | get_gradient_for_workspace | hand-fixture | match |
| spaces_get_gradient_for_workspace_d2_hit_truthy_flag | get_gradient_for_workspace | hand-fixture | match |
| spaces_get_gradient_for_workspace_d3_signature_diff_recompute | get_gradient_for_workspace | hand-fixture | match |
| spaces_get_gradient_for_workspace_d4_false_arm_none | get_gradient_for_workspace | hand-fixture | match |
| spaces_get_gradient_for_workspace_d5_should_be_dark_leg | get_gradient_for_workspace | hand-fixture | match |
| spaces_get_gradient_for_workspace_d6_default_theme_dark | get_gradient_for_workspace | hand-fixture | match |
| spaces_get_gradient_for_workspace_d7_legacy_skip | get_gradient_for_workspace | hand-fixture | match |
| spaces_get_gradient_for_workspace_d8_save_restore | get_gradient_for_workspace | hand-fixture | match |
| spaces_get_gradient_for_workspace_d9_grain_textured | get_gradient_for_workspace | hand-fixture | match |
| spaces_get_jsonpos_anchor_round | get_jsonpos | hand-fixture | match |
| spaces_get_jsonpos_large_digits | get_jsonpos | hand-fixture | match |
| spaces_get_jsonpos_negative_large | get_jsonpos | hand-fixture | match |
| spaces_get_jsonpos_negative_zero | get_jsonpos | hand-fixture | match |
| spaces_get_jsonpos_ties_toward_pos_inf | get_jsonpos | hand-fixture | match |
| spaces_get_most_dominant_color_empty | get_most_dominant_color | hand-fixture | match |
| spaces_get_most_dominant_color_middle_css_native_dark | get_most_dominant_color | hand-fixture | match |
| spaces_get_most_dominant_color_middle_rgb_passthrough | get_most_dominant_color | hand-fixture | match |
| spaces_get_most_dominant_color_primary_css_native_light | get_most_dominant_color | hand-fixture | match |
| spaces_get_most_dominant_color_primary_rgb_passthrough | get_most_dominant_color | hand-fixture | match |
| spaces_get_primary_color_empty | get_primary_color | hand-fixture | match |
| spaces_get_primary_color_middle_len3 | get_primary_color | hand-fixture | match |
| spaces_get_primary_color_middle_len4 | get_primary_color | hand-fixture | match |
| spaces_get_primary_color_primary_found | get_primary_color | hand-fixture | match |
| spaces_get_primary_color_primary_wins_over_middle | get_primary_color | hand-fixture | match |
| spaces_get_single_rgbcolor_custom_css_passthrough | get_single_rgbcolor | hand-fixture | match |
| spaces_get_single_rgbcolor_custom_rgb_passthrough | get_single_rgbcolor | hand-fixture | match |
| spaces_get_single_rgbcolor_facts_hit_nontranslucent | get_single_rgbcolor | hand-fixture | match |
| spaces_get_single_rgbcolor_facts_miss_fallback | get_single_rgbcolor | hand-fixture | match |
| spaces_get_single_rgbcolor_rgb_no_clamp | get_single_rgbcolor | hand-fixture | match |
| spaces_get_single_rgbcolor_translucent_toolbar | get_single_rgbcolor | hand-fixture | match |
| spaces_get_theme_all_null | get_theme | hand-fixture | match |
| spaces_get_theme_defaults | get_theme | hand-fixture | match |
| spaces_get_theme_entry_preservation | get_theme | hand-fixture | match |
| spaces_get_theme_filter_nulls | get_theme | hand-fixture | match |
| spaces_get_theme_parameter_passthrough | get_theme | hand-fixture | match |
| spaces_gradient_signature_literal_dark_false | gradient_signature | hand-fixture | match |
| spaces_gradient_signature_t1_empty_accent | gradient_signature | hand-fixture | match |
| spaces_gradient_signature_t2_lazy_null | gradient_signature | hand-fixture | match |
| spaces_gradient_signature_t3_empty_array | gradient_signature | hand-fixture | match |
| spaces_gradient_signature_t4_null_colors | gradient_signature | hand-fixture | match |
| spaces_gradient_signature_t5_float_accent | gradient_signature | hand-fixture | match |
| spaces_gradient_signature_t6_key_order_opaque | gradient_signature | hand-fixture | match |
| spaces_gradient_signature_t7_nested_theme | gradient_signature | hand-fixture | match |
| spaces_handle_dark_mode_change_two_leg_order | handle_dark_mode_change | hand-fixture | match |
| spaces_handle_panel_close_defaults | handle_panel_close | oracle | match |
| spaces_handle_panel_close_empty_field | handle_panel_close | oracle | match |
| spaces_handle_panel_close_updated | handle_panel_close | oracle | match |
| spaces_handle_panel_close_whitespace_field | handle_panel_close | oracle | match |
| spaces_handle_panel_open_sequence | handle_panel_open | oracle | match |
| spaces_harmony_type_add_gate_one | get_color_harmony_type | hand-fixture | match |
| spaces_harmony_type_final_null | get_color_harmony_type | hand-fixture | match |
| spaces_harmony_type_gate2_add | get_color_harmony_type | hand-fixture | match |
| spaces_harmony_type_gate2_remove_crash_fold | get_color_harmony_type | hand-fixture | match |
| spaces_harmony_type_gate2_remove_dead_leg | get_color_harmony_type | hand-fixture | match |
| spaces_harmony_type_gate2_update_identical_arm | get_color_harmony_type | hand-fixture | match |
| spaces_harmony_type_remove_minus_one_target | get_color_harmony_type | hand-fixture | match |
| spaces_harmony_type_remove_negative_leg_null | get_color_harmony_type | hand-fixture | match |
| spaces_harmony_type_remove_zero_dots_fresh_literal | get_color_harmony_type | hand-fixture | match |
| spaces_harmony_type_unknown_action_fallthrough | get_color_harmony_type | hand-fixture | match |
| spaces_harmony_type_unknown_harmony_gate_two | get_color_harmony_type | hand-fixture | match |
| spaces_harmony_type_update_gate_one | get_color_harmony_type | hand-fixture | match |
| spaces_hex_mixed_case | hex_to_rgb | oracle | match |
| spaces_hex_no_prefix | hex_to_rgb | oracle | match |
| spaces_hex_odd_five | hex_to_rgb | oracle | match |
| spaces_hex_prefix_quirk | hex_to_rgb | oracle | match |
| spaces_hex_six | hex_to_rgb | oracle | match |
| spaces_hex_three_upper | hex_to_rgb | oracle | match |
| spaces_hsb_huge_fmod | hsb_to_rgb | oracle | match |
| spaces_hsb_negative_hue | hsb_to_rgb | oracle | match |
| spaces_hsb_negative_tie | hsb_to_rgb | oracle | match |
| spaces_hsb_overflow_brightness | hsb_to_rgb | oracle | match |
| spaces_hsb_overflow_saturation | hsb_to_rgb | oracle | match |
| spaces_hsb_red | hsb_to_rgb | oracle | match |
| spaces_hsb_round_tie | hsb_to_rgb | oracle | match |
| spaces_hsb_sector_one | hsb_to_rgb | oracle | match |
| spaces_hsb_tiny_negative | hsb_to_rgb | oracle | match |
| spaces_hsb_wrap_360 | hsb_to_rgb | oracle | match |
| spaces_hsb_wrap_450 | hsb_to_rgb | oracle | match |
| spaces_interpolate_wave_path_blend_half | interpolate_wave_path | hand-fixture | match |
| spaces_interpolate_wave_path_blend_quarter | interpolate_wave_path | hand-fixture | match |
| spaces_interpolate_wave_path_empty_above_half | interpolate_wave_path | hand-fixture | match |
| spaces_interpolate_wave_path_empty_below_half | interpolate_wave_path | hand-fixture | match |
| spaces_interpolate_wave_path_threshold_high | interpolate_wave_path | hand-fixture | match |
| spaces_interpolate_wave_path_threshold_low | interpolate_wave_path | hand-fixture | match |
| spaces_interpolate_wave_path_trim_two_m | interpolate_wave_path | hand-fixture | match |
| spaces_invalidate_gradient_cache_absent_key | invalidate_gradient_cache | hand-fixture | match |
| spaces_invalidate_gradient_cache_existing_key | invalidate_gradient_cache | hand-fixture | match |
| spaces_invalidate_gradient_cache_notify | invalidate_gradient_cache | oracle | match |
| spaces_invalidate_idempotent | invalidate | hand-fixture | match |
| spaces_invalidate_refetch | invalidate | oracle | match |
| spaces_is_dark_mode_case_one | is_dark_mode | hand-fixture | match |
| spaces_is_dark_mode_case_zero | is_dark_mode | hand-fixture | match |
| spaces_is_dark_mode_default_match | is_dark_mode | hand-fixture | match |
| spaces_is_dark_mode_default_nomatch | is_dark_mode | hand-fixture | match |
| spaces_is_dark_mode_private_guard | is_dark_mode | hand-fixture | match |
| spaces_is_mica_false_cold | is_mica | oracle | match |
| spaces_is_mica_hit | is_mica | oracle | match |
| spaces_is_mica_true_cold | is_mica | oracle | match |
| spaces_is_translucent_toolbar_pref_false | is_translucent | hand-fixture | match |
| spaces_is_translucent_toolbar_pref_true | is_translucent | hand-fixture | match |
| spaces_is_translucent_window_cbt_false | is_translucent | hand-fixture | match |
| spaces_is_translucent_window_cbt_true | is_translucent | hand-fixture | match |
| spaces_layer_alpha_li_half | layer_alpha | hand-fixture | match |
| spaces_layer_alpha_li_one_quirk | layer_alpha | hand-fixture | match |
| spaces_layer_alpha_li_zero | layer_alpha | hand-fixture | match |
| spaces_layer_intensity_clamped_high | layer_intensity | hand-fixture | match |
| spaces_layer_intensity_falsy_range | layer_intensity | hand-fixture | match |
| spaces_layer_intensity_mid_range | layer_intensity | hand-fixture | match |
| spaces_layer_intensity_shifted_range | layer_intensity | hand-fixture | match |
| spaces_linear_to_srgb_half | linear_to_srgb | oracle | match |
| spaces_linear_to_srgb_one | linear_to_srgb | oracle | match |
| spaces_linear_to_srgb_zero | linear_to_srgb | oracle | match |
| spaces_luminance_black | luminance | oracle | match |
| spaces_luminance_gray128 | luminance | oracle | match |
| spaces_luminance_red | luminance | oracle | match |
| spaces_luminance_white | luminance | oracle | match |
| spaces_media_query_cold_miss | media_query | hand-fixture | match |
| spaces_media_query_empty_query | media_query | hand-fixture | match |
| spaces_media_query_hit | media_query | hand-fixture | match |
| spaces_media_query_rehit_after_other | media_query | hand-fixture | match |
| spaces_mix_base_pq_half | mix_base | hand-fixture | match |
| spaces_mix_base_t0_roundtrip | mix_base | hand-fixture | match |
| spaces_mix_base_t2_extrapolation | mix_base | hand-fixture | match |
| spaces_mix_base_via_mechanics | mix_base | hand-fixture | match |
| spaces_mix_in_linear_black_white_half | mix_in_linear | hand-fixture | match |
| spaces_mix_in_linear_t0_not_identity | mix_in_linear | hand-fixture | match |
| spaces_mix_in_linear_ulp_asymmetry | mix_in_linear | hand-fixture | match |
| spaces_mix_in_linear_white_roundtrip | mix_in_linear | hand-fixture | match |
| spaces_mix_in_oklab_channel_binding | mix_in_oklab | hand-fixture | match |
| spaces_mix_in_oklab_t0_not_identity | mix_in_oklab | hand-fixture | match |
| spaces_mix_in_oklab_white_t1 | mix_in_oklab | hand-fixture | match |
| spaces_native_accent_allow_transparency | get_native_accent_color | oracle | match |
| spaces_native_accent_cache_hit_light | get_native_accent_color | oracle | match |
| spaces_native_accent_dark_cold | get_native_accent_color | oracle | match |
| spaces_native_accent_falsy_resolve | get_native_accent_color | oracle | match |
| spaces_native_accent_hex_cold | get_native_accent_color | oracle | match |
| spaces_native_accent_light_cold | get_native_accent_color | oracle | match |
| spaces_oklab_to_rgb_black | oklab_to_rgb | oracle | match |
| spaces_oklab_to_rgb_pure_l | oklab_to_rgb | oracle | match |
| spaces_oklab_to_rgb_white | oklab_to_rgb | oracle | match |
| spaces_on_texture_handler_mouse_down_idempotent_shape | on_texture_handler_mouse_down | hand-fixture | match |
| spaces_on_texture_handler_mouse_down_reset_registers | on_texture_handler_mouse_down | hand-fixture | match |
| spaces_on_texture_mouse_move_equal_final_silent | on_texture_mouse_move | hand-fixture | match |
| spaces_on_texture_mouse_move_negative_wrap | on_texture_mouse_move | hand-fixture | match |
| spaces_on_texture_mouse_move_none_gate_fills | on_texture_mouse_move | hand-fixture | match |
| spaces_on_texture_mouse_move_one_wraps_to_zero | on_texture_mouse_move | hand-fixture | match |
| spaces_on_texture_mouse_move_right_angle | on_texture_mouse_move | hand-fixture | match |
| spaces_on_texture_mouse_move_undefined_type_kept | on_texture_mouse_move | hand-fixture | match |
| spaces_on_texture_mouse_move_zero_final_gate_skips | on_texture_mouse_move | hand-fixture | match |
| spaces_on_texture_mouse_up_unregisters_verbatim | on_texture_mouse_up | hand-fixture | match |
| spaces_on_texture_wrapper_click_guard_moved_reset | on_texture_wrapper_click | hand-fixture | match |
| spaces_on_texture_wrapper_click_guard_priority | on_texture_wrapper_click | hand-fixture | match |
| spaces_on_texture_wrapper_click_guard_target_reset | on_texture_wrapper_click | hand-fixture | match |
| spaces_on_texture_wrapper_click_unguarded_dispatch | on_texture_wrapper_click | hand-fixture | match |
| spaces_on_texture_wrapper_wheel_accumulates_within_window_silent | on_texture_wrapper_wheel | hand-fixture | match |
| spaces_on_texture_wrapper_wheel_boundary_200_no_reset | on_texture_wrapper_wheel | hand-fixture | match |
| spaces_on_texture_wrapper_wheel_boundary_350_cycles | on_texture_wrapper_wheel | hand-fixture | match |
| spaces_on_texture_wrapper_wheel_first_call_cycles | on_texture_wrapper_wheel | hand-fixture | match |
| spaces_on_texture_wrapper_wheel_negative_cycle | on_texture_wrapper_wheel | hand-fixture | match |
| spaces_on_texture_wrapper_wheel_positive_cycle | on_texture_wrapper_wheel | hand-fixture | match |
| spaces_on_texture_wrapper_wheel_recent_cycle_silent | on_texture_wrapper_wheel | hand-fixture | match |
| spaces_on_texture_wrapper_wheel_small_delta_silent | on_texture_wrapper_wheel | hand-fixture | match |
| spaces_open_theme_picker_empty_uuid | open_theme_picker_for_workspace | oracle | match |
| spaces_open_theme_picker_sequence | open_theme_picker_for_workspace | oracle | match |
| spaces_overlay_layers_seam_a_full | overlay_layers | hand-fixture | match |
| spaces_overlay_layers_translucent_seam | overlay_layers | hand-fixture | match |
| spaces_paint_alpha_opaque_half | paint_alpha | hand-fixture | match |
| spaces_paint_alpha_toolbar_cbt_ignored | paint_alpha | hand-fixture | match |
| spaces_paint_alpha_toolbar_pref | paint_alpha | hand-fixture | match |
| spaces_paint_alpha_translucent_half | paint_alpha | hand-fixture | match |
| spaces_paint_li_zero_dark | paint | hand-fixture | match |
| spaces_paint_opaque_li_one | paint | hand-fixture | match |
| spaces_paint_toolbar_li_one | paint | hand-fixture | match |
| spaces_paint_translucent_li_half | paint | hand-fixture | match |
| spaces_painted_stop_fixed_width | painted_stop | hand-fixture | match |
| spaces_painted_stop_opaque_li_one | painted_stop | hand-fixture | match |
| spaces_painted_stop_tie_pins | painted_stop | hand-fixture | match |
| spaces_painted_stop_translucent_li_half | painted_stop | hand-fixture | match |
| spaces_parse_sine_path_c_length_guard | parse_sine_path | hand-fixture | match |
| spaces_parse_sine_path_c_valid | parse_sine_path | hand-fixture | match |
| spaces_parse_sine_path_empty_tokens_zeros | parse_sine_path | hand-fixture | match |
| spaces_parse_sine_path_junk_stop | parse_sine_path | hand-fixture | match |
| spaces_parse_sine_path_l_then_m_order | parse_sine_path | hand-fixture | match |
| spaces_parse_sine_path_letter_run_quirk | parse_sine_path | hand-fixture | match |
| spaces_parse_sine_path_m_basic | parse_sine_path | hand-fixture | match |
| spaces_recalculate_dots_empty | recalculate_dots | oracle | match |
| spaces_recalculate_dots_two | recalculate_dots | oracle | match |
| spaces_reset_custom_color_list_handle_7_verbatim_empty | reset_custom_color_list | hand-fixture | match |
| spaces_reset_custom_color_list_handle_max_flows | reset_custom_color_list | hand-fixture | match |
| spaces_resolve_system_accent_falsy | resolve_system_accent_color | hand-fixture | match |
| spaces_resolve_system_accent_passthrough | resolve_system_accent_color | hand-fixture | match |
| spaces_resolve_system_accent_truthy_zero | resolve_system_accent_color | hand-fixture | match |
| spaces_rgb_to_oklab_black | rgb_to_oklab | oracle | match |
| spaces_rgb_to_oklab_red | rgb_to_oklab | oracle | match |
| spaces_rgb_to_oklab_white | rgb_to_oklab | oracle | match |
| spaces_should_be_dark_mode_black_accent_pref_false | should_be_dark_mode | hand-fixture | match |
| spaces_should_be_dark_mode_c1a_pref_early_return_true | should_be_dark_mode | hand-fixture | match |
| spaces_should_be_dark_mode_c1b_pref_early_return_false | should_be_dark_mode | hand-fixture | match |
| spaces_should_be_dark_mode_c2_transparent_pipeline | should_be_dark_mode | hand-fixture | match |
| spaces_should_be_dark_mode_c3_composited_underlay | should_be_dark_mode | hand-fixture | match |
| spaces_should_be_dark_mode_c5_strict_comparison | should_be_dark_mode | hand-fixture | match |
| spaces_should_be_dark_mode_c6_non_transparent_bias_ignored | should_be_dark_mode | hand-fixture | match |
| spaces_should_be_dark_mode_c7a_transparent_bias_matters | should_be_dark_mode | hand-fixture | match |
| spaces_should_be_dark_mode_c7b_transparent_bias_zero | should_be_dark_mode | hand-fixture | match |
| spaces_should_be_dark_mode_red_accent_nan_bias | should_be_dark_mode | hand-fixture | match |
| spaces_should_be_dark_mode_white_accent_transparent | should_be_dark_mode | hand-fixture | match |
| spaces_solve_overlay_stop_li_zero | solve_overlay_stop | hand-fixture | match |
| spaces_solve_overlay_stop_seam_a_v1 | solve_overlay_stop | hand-fixture | match |
| spaces_solve_overlay_stop_t1 | solve_overlay_stop | hand-fixture | match |
| spaces_solve_overlay_stop_translucent | solve_overlay_stop | hand-fixture | match |
| spaces_srgb_to_linear_128 | srgb_to_linear | oracle | match |
| spaces_srgb_to_linear_255 | srgb_to_linear | oracle | match |
| spaces_srgb_to_linear_zero | srgb_to_linear | oracle | match |
| spaces_themed_colors_copy | themed_colors | hand-fixture | match |
| spaces_title_colors_black | title_colors | hand-fixture | match |
| spaces_title_colors_orange | title_colors | hand-fixture | match |
| spaces_title_colors_probe | title_colors | hand-fixture | match |
| spaces_title_colors_white | title_colors | hand-fixture | match |
| spaces_to_gamma_half | to_gamma | oracle | match |
| spaces_to_gamma_linear_seg | to_gamma | oracle | match |
| spaces_to_gamma_one | to_gamma | oracle | match |
| spaces_to_gamma_zero | to_gamma | oracle | match |
| spaces_to_linear_half | to_linear | oracle | match |
| spaces_to_linear_low_boundary | to_linear | oracle | match |
| spaces_to_linear_negative | to_linear | oracle | match |
| spaces_to_linear_one | to_linear | oracle | match |
| spaces_to_linear_zero | to_linear | oracle | match |
| spaces_toolbar_background_element_forwards_handle_42 | toolbar_background_element | hand-fixture | match |
| spaces_toolbar_background_element_max_handle | toolbar_background_element | hand-fixture | match |
| spaces_toolbar_background_element_mirror_distinct_value | toolbar_background_element | hand-fixture | match |
| spaces_toolbar_background_element_zero_handle | toolbar_background_element | hand-fixture | match |
| spaces_toolbar_base_dark_transparent | get_toolbar_modified_base | hand-fixture | match |
| spaces_toolbar_base_light_opaque | get_toolbar_modified_base | hand-fixture | match |
| spaces_toolbar_raw_dark_opaque | get_toolbar_modified_base_raw | hand-fixture | match |
| spaces_toolbar_raw_dark_transparent | get_toolbar_modified_base_raw | hand-fixture | match |
| spaces_toolbar_raw_light_opaque | get_toolbar_modified_base_raw | hand-fixture | match |
| spaces_toolbar_raw_light_transparent | get_toolbar_modified_base_raw | hand-fixture | match |
| spaces_toolbar_text_styles_dark_orange | toolbar_text_styles | hand-fixture | match |
| spaces_toolbar_text_styles_light_orange | toolbar_text_styles | hand-fixture | match |
| spaces_toolbar_text_styles_white_dark | toolbar_text_styles | hand-fixture | match |
| spaces_toolbar_text_styles_zero_rendering | toolbar_text_styles | hand-fixture | match |
| spaces_translucent_layer_alpha_crossing | translucent_layer_alpha | hand-fixture | match |
| spaces_translucent_layer_alpha_li_half | translucent_layer_alpha | hand-fixture | match |
| spaces_translucent_layer_alpha_li_one | translucent_layer_alpha | hand-fixture | match |
| spaces_underlay_dark | underlay | hand-fixture | match |
| spaces_underlay_light | underlay | hand-fixture | match |
| spaces_window_alpha_li_half | window_alpha | hand-fixture | match |
| spaces_window_alpha_li_one | window_alpha | hand-fixture | match |
| spaces_window_alpha_li_zero | window_alpha | hand-fixture | match |
| spaces_workspace_being_edited_both_null | workspace_being_edited | oracle | match |
| spaces_workspace_being_edited_fallback | workspace_being_edited | oracle | match |
| spaces_workspace_being_edited_hit_lazy | workspace_being_edited | hand-fixture | match |
| spaces_workspace_being_edited_miss_fallback | workspace_being_edited | hand-fixture | match |
| spaces_wrap_boundary_neighbourhood | wrap | hand-fixture | match |
| spaces_wrap_large_hundred | wrap | hand-fixture | match |
| spaces_wrap_negative_ten | wrap | hand-fixture | match |
| spaces_wrap_positive_ten | wrap | hand-fixture | match |
| spaces_wrap_zero | wrap | hand-fixture | match |
| split_view_activate_split_view_duplicate_groups | split_view_activate_split_view | hand-fixture | match |
| split_view_activate_split_view_fresh | split_view_activate_split_view | hand-fixture | match |
| split_view_activate_split_view_layout_tree_none | split_view_activate_split_view | hand-fixture | match |
| split_view_activate_split_view_layout_tree_some | split_view_activate_split_view | hand-fixture | match |
| split_view_activate_split_view_reset_true | split_view_activate_split_view | hand-fixture | match |
| split_view_activate_split_view_switch_view | split_view_activate_split_view | hand-fixture | match |
| split_view_activate_split_view_unknown_data | split_view_activate_split_view | hand-fixture | match |
| split_view_add_child_empty_splitter | split_view_add_child | hand-fixture | match |
| split_view_add_child_nested_splitter | split_view_add_child | hand-fixture | match |
| split_view_add_child_prepend_false | split_view_add_child | hand-fixture | match |
| split_view_add_child_prepend_true | split_view_add_child | hand-fixture | match |
| split_view_add_tab_to_split_n0 | split_view_add_tab_to_split | hand-fixture | match |
| split_view_add_tab_to_split_n1_prepend | split_view_add_tab_to_split | hand-fixture | match |
| split_view_add_tab_to_split_n2_dust | split_view_add_tab_to_split | hand-fixture | match |
| split_view_add_tab_to_split_n3_append | split_view_add_tab_to_split | hand-fixture | match |
| split_view_apply_grid_layout_column_2 | split_view_apply_grid_layout | hand-fixture | match |
| split_view_apply_grid_layout_hsep_3_dust | split_view_apply_grid_layout | hand-fixture | match |
| split_view_apply_grid_layout_leaf_alone | split_view_apply_grid_layout | hand-fixture | match |
| split_view_apply_grid_layout_nested | split_view_apply_grid_layout | hand-fixture | match |
| split_view_apply_grid_layout_row_2 | split_view_apply_grid_layout | hand-fixture | match |
| split_view_apply_grid_to_tabs_single | split_view_apply_grid_to_tabs | hand-fixture | match |
| split_view_apply_grid_to_tabs_typical_2 | split_view_apply_grid_to_tabs | hand-fixture | match |
| split_view_apply_grid_to_tabs_typical_3 | split_view_apply_grid_to_tabs | hand-fixture | match |
| split_view_calculate_drop_side_left_win | split_view_calculate_drop_side | hand-fixture | match |
| split_view_calculate_drop_side_null_all_far | split_view_calculate_drop_side | hand-fixture | match |
| split_view_calculate_drop_side_on_threshold_excluded | split_view_calculate_drop_side | hand-fixture | match |
| split_view_calculate_drop_side_outside_furthest | split_view_calculate_drop_side | hand-fixture | match |
| split_view_calculate_drop_side_right_win | split_view_calculate_drop_side | hand-fixture | match |
| split_view_calculate_drop_side_tie_first_edge | split_view_calculate_drop_side | hand-fixture | match |
| split_view_calculate_hover_side_band_zero | split_view_calculate_hover_side | hand-fixture | match |
| split_view_calculate_hover_side_bottom_hit | split_view_calculate_hover_side | hand-fixture | match |
| split_view_calculate_hover_side_center | split_view_calculate_hover_side | hand-fixture | match |
| split_view_calculate_hover_side_left_inclusive | split_view_calculate_hover_side | hand-fixture | match |
| split_view_calculate_hover_side_right_boundary_excluded | split_view_calculate_hover_side | hand-fixture | match |
| split_view_calculate_hover_side_top_inclusive | split_view_calculate_hover_side | hand-fixture | match |
| split_view_calculate_hover_side_x_wins_y | split_view_calculate_hover_side | hand-fixture | match |
| split_view_calculate_layout_tree_empty_vsep | split_view_calculate_layout_tree | hand-fixture | match |
| split_view_calculate_layout_tree_grid_2_quirk | split_view_calculate_layout_tree | hand-fixture | match |
| split_view_calculate_layout_tree_grid_3_odd | split_view_calculate_layout_tree | hand-fixture | match |
| split_view_calculate_layout_tree_grid_4 | split_view_calculate_layout_tree | hand-fixture | match |
| split_view_calculate_layout_tree_hsep_2 | split_view_calculate_layout_tree | hand-fixture | match |
| split_view_calculate_layout_tree_unknown_type | split_view_calculate_layout_tree | hand-fixture | match |
| split_view_calculate_layout_tree_vsep_2 | split_view_calculate_layout_tree | hand-fixture | match |
| split_view_can_open_link_in_split_view_can_split_false | split_view_can_open_link_in_split_view | hand-fixture | match |
| split_view_can_open_link_in_split_view_deep_negative | split_view_can_open_link_in_split_view | hand-fixture | match |
| split_view_can_open_link_in_split_view_empty_group | split_view_can_open_link_in_split_view | hand-fixture | match |
| split_view_can_open_link_in_split_view_group_at_max | split_view_can_open_link_in_split_view | hand-fixture | match |
| split_view_can_open_link_in_split_view_group_under_max | split_view_can_open_link_in_split_view | hand-fixture | match |
| split_view_can_open_link_in_split_view_negative | split_view_can_open_link_in_split_view | hand-fixture | match |
| split_view_can_open_link_in_split_view_out_of_bounds | split_view_can_open_link_in_split_view | hand-fixture | match |
| split_view_can_split_hides_false | split_view_can_split | hand-fixture | match |
| split_view_can_split_hides_true | split_view_can_split | hand-fixture | match |
| split_view_context_share_split_view_attribute_false | split_view_context_share_split_view | hand-fixture | match |
| split_view_context_share_split_view_no_group | split_view_context_share_split_view | hand-fixture | match |
| split_view_context_share_split_view_share_called | split_view_context_share_split_view | hand-fixture | match |
| split_view_create_empty_split_bottom | split_view_create_empty_split | hand-fixture | match |
| split_view_create_empty_split_can_split_false | split_view_create_empty_split | hand-fixture | match |
| split_view_create_empty_split_left | split_view_create_empty_split | hand-fixture | match |
| split_view_create_empty_split_right | split_view_create_empty_split | hand-fixture | match |
| split_view_create_empty_split_top | split_view_create_empty_split | hand-fixture | match |
| split_view_deactivate_current_split_view_deck_selected_true | split_view_deactivate_current_split_view | hand-fixture | match |
| split_view_deactivate_current_split_view_guard_minus_one | split_view_deactivate_current_split_view | hand-fixture | match |
| split_view_deactivate_current_split_view_guard_zero_passes | split_view_deactivate_current_split_view | hand-fixture | match |
| split_view_dispatch_item_event_empty_event_name | split_view_dispatch_item_event | hand-fixture | match |
| split_view_dispatch_item_event_typical | split_view_dispatch_item_event | hand-fixture | match |
| split_view_flush_style_empty | split_view_flush_style | hand-fixture | match |
| split_view_flush_style_typical | split_view_flush_style | hand-fixture | match |
| split_view_get_split_node_from_tab_first_match | split_view_get_split_node_from_tab | hand-fixture | match |
| split_view_get_split_node_from_tab_found | split_view_get_split_node_from_tab | hand-fixture | match |
| split_view_get_split_node_from_tab_not_found | split_view_get_split_node_from_tab | hand-fixture | match |
| split_view_get_split_node_from_tab_split_node_ignored | split_view_get_split_node_from_tab | hand-fixture | match |
| split_view_handle_tab_browser_discarded_no_glance | split_view_handle_tab_browser_discarded | hand-fixture | match |
| split_view_handle_tab_browser_discarded_no_group | split_view_handle_tab_browser_discarded | hand-fixture | match |
| split_view_handle_tab_browser_discarded_one_glance | split_view_handle_tab_browser_discarded | hand-fixture | match |
| split_view_handle_tab_browser_discarded_two_glance | split_view_handle_tab_browser_discarded | hand-fixture | match |
| split_view_handle_tab_close_2tab_group | split_view_handle_tab_close | hand-fixture | match |
| split_view_handle_tab_close_3tab_group | split_view_handle_tab_close | hand-fixture | match |
| split_view_handle_tab_close_last_opened_found | split_view_handle_tab_close | hand-fixture | match |
| split_view_handle_tab_close_unknown_tab | split_view_handle_tab_close | hand-fixture | match |
| split_view_height_in_parent_column_parent | split_view_height_in_parent | hand-fixture | match |
| split_view_height_in_parent_float_dust | split_view_height_in_parent | hand-fixture | match |
| split_view_height_in_parent_row_parent | split_view_height_in_parent | hand-fixture | match |
| split_view_on_after_workspace_session_restore_already_minus_one | split_view_on_after_workspace_session_restore | hand-fixture | match |
| split_view_on_after_workspace_session_restore_guard_true | split_view_on_after_workspace_session_restore | hand-fixture | match |
| split_view_on_after_workspace_session_restore_no_group | split_view_on_after_workspace_session_restore | hand-fixture | match |
| split_view_on_after_workspace_session_restore_pinned | split_view_on_after_workspace_session_restore | hand-fixture | match |
| split_view_on_tab_select_early_guard_can_drop_false | split_view_on_tab_select | hand-fixture | match |
| split_view_on_tab_select_early_same_selected_can_drop | split_view_on_tab_select | hand-fixture | match |
| split_view_on_tab_select_no_previous | split_view_on_tab_select | hand-fixture | match |
| split_view_on_tab_select_skip_write_zen_empty | split_view_on_tab_select | hand-fixture | match |
| split_view_on_tab_select_write_previous | split_view_on_tab_select | hand-fixture | match |
| split_view_opposite_side_bottom | split_view_opposite_side | hand-fixture | match |
| split_view_opposite_side_case_sensitive | split_view_opposite_side | hand-fixture | match |
| split_view_opposite_side_top | split_view_opposite_side | hand-fixture | match |
| split_view_opposite_side_unknown_center | split_view_opposite_side | hand-fixture | match |
| split_view_remove_group_current_eq | split_view_remove_group | hand-fixture | match |
| split_view_remove_group_current_gt | split_view_remove_group | hand-fixture | match |
| split_view_remove_group_current_lt | split_view_remove_group | hand-fixture | match |
| split_view_remove_group_out_of_range | split_view_remove_group | hand-fixture | match |
| split_view_remove_node_leftover_root | split_view_remove_node | hand-fixture | match |
| split_view_remove_node_promote_diff_dir | split_view_remove_node | hand-fixture | match |
| split_view_remove_node_promote_same_dir | split_view_remove_node | hand-fixture | match |
| split_view_remove_node_scale_branch | split_view_remove_node | hand-fixture | match |
| split_view_remove_tab_from_group_index_out_of_range | split_view_remove_tab_from_group | hand-fixture | match |
| split_view_remove_tab_from_group_three_tabs | split_view_remove_tab_from_group | hand-fixture | match |
| split_view_remove_tab_from_group_two_tabs | split_view_remove_tab_from_group | hand-fixture | match |
| split_view_remove_tab_from_group_unknown_tab_none_index | split_view_remove_tab_from_group | hand-fixture | match |
| split_view_reset_container_style_flag_off | split_view_reset_container_style | hand-fixture | match |
| split_view_reset_container_style_flag_on | split_view_reset_container_style | hand-fixture | match |
| split_view_reset_container_style_zero_container | split_view_reset_container_style | hand-fixture | match |
| split_view_reset_tab_state_for_unsplit_true_invariant | split_view_reset_tab_state | hand-fixture | match |
| split_view_reset_tab_state_marked_tab | split_view_reset_tab_state | hand-fixture | match |
| split_view_reset_tab_state_unmarked_tab | split_view_reset_tab_state | hand-fixture | match |
| split_view_serialize_node_grid_like | split_view_serialize_node | hand-fixture | match |
| split_view_serialize_node_leaf_solo | split_view_serialize_node | hand-fixture | match |
| split_view_serialize_node_nested_3 | split_view_serialize_node | hand-fixture | match |
| split_view_serialize_node_splitter_2 | split_view_serialize_node | hand-fixture | match |
| split_view_split_into_node_new_split | split_view_split_into_node | hand-fixture | match |
| split_view_split_into_node_root_owned | split_view_split_into_node | hand-fixture | match |
| split_view_split_into_node_same_dir_left | split_view_split_into_node | hand-fixture | match |
| split_view_split_into_node_same_dir_right | split_view_split_into_node | hand-fixture | match |
| split_view_split_into_node_unknown_side | split_view_split_into_node | hand-fixture | match |
| split_view_split_tabs_can_split_false | split_view_split_tabs | hand-fixture | match |
| split_view_split_tabs_default_grid_2 | split_view_split_tabs | hand-fixture | match |
| split_view_split_tabs_dup_dedup | split_view_split_tabs | hand-fixture | match |
| split_view_split_tabs_grid_4 | split_view_split_tabs | hand-fixture | match |
| split_view_split_tabs_hsep_2 | split_view_split_tabs | hand-fixture | match |
| split_view_split_tabs_over_max_5 | split_view_split_tabs | hand-fixture | match |
| split_view_split_tabs_too_few_1 | split_view_split_tabs | hand-fixture | match |
| split_view_split_tabs_verbatim_empty_skip | split_view_split_tabs | hand-fixture | match |
| split_view_split_tabs_vsep_2 | split_view_split_tabs | hand-fixture | match |
| split_view_split_view_active_negative | split_view_split_view_active | hand-fixture | match |
| split_view_split_view_active_positive | split_view_split_view_active | hand-fixture | match |
| split_view_split_view_active_zero_inclusive | split_view_split_view_active | hand-fixture | match |
| split_view_split_view_browsers_empty_group | split_view_split_view_browsers | hand-fixture | match |
| split_view_split_view_browsers_guard_negative | split_view_split_view_browsers | hand-fixture | match |
| split_view_split_view_browsers_typical | split_view_split_view_browsers | hand-fixture | match |
| split_view_style_container_typical | split_view_style_container | hand-fixture | match |
| split_view_style_container_zero_container | split_view_style_container | hand-fixture | match |
| split_view_swap_field_different_field | split_view_swap_field | hand-fixture | match |
| split_view_swap_field_same_value | split_view_swap_field | hand-fixture | match |
| split_view_swap_field_typical | split_view_swap_field | hand-fixture | match |
| split_view_swap_nodes_cross_parent | split_view_swap_nodes | hand-fixture | match |
| split_view_swap_nodes_same_parent | split_view_swap_nodes | hand-fixture | match |
| split_view_tab_browser_panel_typical | split_view_tab_browser_panel | hand-fixture | match |
| split_view_tab_browser_panel_zero_handle | split_view_tab_browser_panel | hand-fixture | match |
| split_view_update_split_view_branch1_empty_noop | split_view_update_split_view | hand-fixture | match |
| split_view_update_split_view_branch2_deactivate | split_view_update_split_view | hand-fixture | match |
| split_view_update_split_view_branch3_activate | split_view_update_split_view | hand-fixture | match |
| split_view_update_split_view_same_view_fallthrough | split_view_update_split_view | hand-fixture | match |
| split_view_width_in_parent_column_parent | split_view_width_in_parent | hand-fixture | match |
| split_view_width_in_parent_row_parent | split_view_width_in_parent | hand-fixture | match |
| svg_list_absent | svg_list | hand-fixture | match |
| svg_list_present | svg_list | hand-fixture | match |
| sync_applier_apply_batch_empty | sync_applier_apply_batch | hand-fixture | match |
| sync_applier_apply_batch_mixed | sync_applier_apply_batch | hand-fixture | match |
| sync_applier_apply_batch_pinned_off | sync_applier_apply_batch | hand-fixture | match |
| sync_applier_apply_batch_pinned_on | sync_applier_apply_batch | hand-fixture | match |
| sync_applier_ordering_empty | sync_applier_apply_ordering | hand-fixture | match |
| sync_applier_ordering_folder_children | sync_applier_apply_ordering | hand-fixture | match |
| sync_applier_ordering_layout_essentials | sync_applier_apply_ordering | hand-fixture | match |
| sync_applier_ordering_layout_spaces | sync_applier_apply_ordering | hand-fixture | match |
| sync_applier_ordering_space_children | sync_applier_apply_ordering | hand-fixture | match |
| sync_applier_relative_absent_gap | sync_applier_apply_relative_order | hand-fixture | match |
| sync_applier_relative_diff_parent | sync_applier_apply_relative_order | hand-fixture | match |
| sync_applier_relative_not_preceding | sync_applier_apply_relative_order | hand-fixture | match |
| sync_applier_relative_pairs | sync_applier_apply_relative_order | hand-fixture | match |
| sync_applier_relative_single | sync_applier_apply_relative_order | hand-fixture | match |
| sync_applier_resolve_empty_string | sync_applier_resolve_container_id | hand-fixture | match |
| sync_applier_resolve_known_guid | sync_applier_resolve_container_id | hand-fixture | match |
| sync_applier_resolve_none | sync_applier_resolve_container_id | hand-fixture | match |
| sync_applier_resolve_unknown_guid | sync_applier_resolve_container_id | hand-fixture | match |
| sync_model_applied_stamp_now_equal | sync_model_applied_stamp_now | hand-fixture | match |
| sync_model_applied_stamp_now_large | sync_model_applied_stamp_now | hand-fixture | match |
| sync_model_applied_stamp_now_resolver_once | sync_model_applied_stamp_now | hand-fixture | match |
| sync_model_applied_stamp_now_skew | sync_model_applied_stamp_now | hand-fixture | match |
| sync_model_applied_stamp_now_window_closed | sync_model_applied_stamp_now | hand-fixture | match |
| sync_model_applied_stamp_now_zero_gen | sync_model_applied_stamp_now | hand-fixture | match |
| sync_model_builtin_id_for_guid_empty | sync_model_builtin_id_for_guid | hand-fixture | match |
| sync_model_builtin_id_for_guid_empty_rest | sync_model_builtin_id_for_guid | hand-fixture | match |
| sync_model_builtin_id_for_guid_max | sync_model_builtin_id_for_guid | hand-fixture | match |
| sync_model_builtin_id_for_guid_no_prefix | sync_model_builtin_id_for_guid | hand-fixture | match |
| sync_model_builtin_id_for_guid_one | sync_model_builtin_id_for_guid | hand-fixture | match |
| sync_model_builtin_id_for_guid_over_max | sync_model_builtin_id_for_guid | hand-fixture | match |
| sync_model_builtin_id_for_guid_trailing_garbage | sync_model_builtin_id_for_guid | hand-fixture | match |
| sync_model_builtin_id_for_guid_zero | sync_model_builtin_id_for_guid | hand-fixture | match |
| sync_model_canonical_json_array_order | sync_model_canonical_json | hand-fixture | match |
| sync_model_canonical_json_empty_object | sync_model_canonical_json | hand-fixture | match |
| sync_model_canonical_json_integer_like_keys | sync_model_canonical_json | hand-fixture | match |
| sync_model_canonical_json_nested | sync_model_canonical_json | hand-fixture | match |
| sync_model_canonical_json_sorted_keys | sync_model_canonical_json | hand-fixture | match |
| sync_model_compute_changed_ids_empty | sync_model_compute_changed_ids | hand-fixture | match |
| sync_model_compute_changed_ids_with_identities | sync_model_compute_changed_ids | hand-fixture | match |
| sync_model_context_id_for_guid_bad_suffix | sync_model_context_id_for_guid | hand-fixture | match |
| sync_model_context_id_for_guid_builtin_five | sync_model_context_id_for_guid | hand-fixture | match |
| sync_model_context_id_for_guid_builtin_four | sync_model_context_id_for_guid | hand-fixture | match |
| sync_model_context_id_for_guid_builtin_one | sync_model_context_id_for_guid | hand-fixture | match |
| sync_model_context_id_for_guid_builtin_zero | sync_model_context_id_for_guid | hand-fixture | match |
| sync_model_context_id_for_guid_empty | sync_model_context_id_for_guid | hand-fixture | match |
| sync_model_context_id_for_guid_random | sync_model_context_id_for_guid | hand-fixture | match |
| sync_model_current_stamp_absent_chain | sync_model_current_stamp | hand-fixture | match |
| sync_model_current_stamp_large | sync_model_current_stamp | hand-fixture | match |
| sync_model_current_stamp_one | sync_model_current_stamp | hand-fixture | match |
| sync_model_current_stamp_resolver_once | sync_model_current_stamp | hand-fixture | match |
| sync_model_current_stamp_resolver_once_none | sync_model_current_stamp | hand-fixture | match |
| sync_model_current_stamp_value | sync_model_current_stamp | hand-fixture | match |
| sync_model_current_stamp_zero | sync_model_current_stamp | hand-fixture | match |
| sync_model_digest_all_empty | sync_model_digest_all | hand-fixture | match |
| sync_model_digest_all_empty_name_skipped | sync_model_digest_all | hand-fixture | match |
| sync_model_digest_all_falsy_icon_color | sync_model_digest_all | hand-fixture | match |
| sync_model_digest_all_multi | sync_model_digest_all | hand-fixture | match |
| sync_model_digest_all_one_builtin | sync_model_digest_all | hand-fixture | match |
| sync_model_digest_all_zero_id_skipped | sync_model_digest_all | hand-fixture | match |
| sync_model_ensure_builtin_container_five | sync_model_ensure_builtin_container | hand-fixture | match |
| sync_model_ensure_builtin_container_one | sync_model_ensure_builtin_container | hand-fixture | match |
| sync_model_ensure_builtin_container_random | sync_model_ensure_builtin_container | hand-fixture | match |
| sync_model_ensure_builtin_container_three | sync_model_ensure_builtin_container | hand-fixture | match |
| sync_model_ensure_builtin_container_zero | sync_model_ensure_builtin_container | hand-fixture | match |
| sync_model_folder_of_empty_id | sync_model_folder_of | hand-fixture | match |
| sync_model_folder_of_folder_id | sync_model_folder_of | hand-fixture | match |
| sync_model_folder_of_split_no_parent | sync_model_folder_of | hand-fixture | match |
| sync_model_folder_of_split_parent | sync_model_folder_of | hand-fixture | match |
| sync_model_folder_of_unknown | sync_model_folder_of | hand-fixture | match |
| sync_model_forget_container_guid_noop_builtin | sync_model_forget_container_guid | hand-fixture | match |
| sync_model_forget_container_guid_noop_unknown | sync_model_forget_container_guid | hand-fixture | match |
| sync_model_forget_container_guid_removes_registered | sync_model_forget_container_guid | hand-fixture | match |
| sync_model_get_all_record_ids_empty | sync_model_get_all_record_ids | hand-fixture | match |
| sync_model_get_all_record_ids_mixed_skips | sync_model_get_all_record_ids | hand-fixture | match |
| sync_model_get_all_record_ids_multi | sync_model_get_all_record_ids | hand-fixture | match |
| sync_model_get_all_record_ids_one | sync_model_get_all_record_ids | hand-fixture | match |
| sync_model_guid_for_context_id_five_no_create | sync_model_guid_for_context_id | hand-fixture | match |
| sync_model_guid_for_context_id_four_create_builtin | sync_model_guid_for_context_id | hand-fixture | match |
| sync_model_guid_for_context_id_one_builtin | sync_model_guid_for_context_id | hand-fixture | match |
| sync_model_guid_for_context_id_zero_id | sync_model_guid_for_context_id | hand-fixture | match |
| sync_model_has_pending_changes_empty | sync_model_has_pending_changes | hand-fixture | match |
| sync_model_has_pending_changes_with_identities | sync_model_has_pending_changes | hand-fixture | match |
| sync_model_is_syncable_tab_essential | sync_model_is_syncable_tab | hand-fixture | match |
| sync_model_is_syncable_tab_material_gate | sync_model_is_syncable_tab | hand-fixture | match |
| sync_model_is_syncable_tab_normal_tabs_flag | sync_model_is_syncable_tab | hand-fixture | match |
| sync_model_is_syncable_tab_pinned | sync_model_is_syncable_tab | hand-fixture | match |
| sync_model_is_syncable_tab_pinned_and_essential | sync_model_is_syncable_tab | hand-fixture | match |
| sync_model_is_syncable_tab_plain_rejected | sync_model_is_syncable_tab | hand-fixture | match |
| sync_model_is_tab_record_material_dual_forms | sync_model_is_tab_record_material | hand-fixture | match |
| sync_model_is_tab_record_material_full | sync_model_is_tab_record_material | hand-fixture | match |
| sync_model_is_tab_record_material_id_absent | sync_model_is_tab_record_material | hand-fixture | match |
| sync_model_is_tab_record_material_id_empty | sync_model_is_tab_record_material | hand-fixture | match |
| sync_model_is_tab_record_material_is_empty | sync_model_is_tab_record_material | hand-fixture | match |
| sync_model_is_tab_record_material_is_glance | sync_model_is_tab_record_material | hand-fixture | match |
| sync_model_is_tab_record_material_live_folder | sync_model_is_tab_record_material | hand-fixture | match |
| sync_model_item_exists_absent_false | sync_model_item_exists | hand-fixture | match |
| sync_model_item_exists_empty_false | sync_model_item_exists | hand-fixture | match |
| sync_model_item_exists_non_guid_false | sync_model_item_exists | hand-fixture | match |
| sync_model_item_exists_present_true | sync_model_item_exists | hand-fixture | match |
| sync_model_note_applied_no_kind | sync_model_note_applied | hand-fixture | match |
| sync_model_note_applied_tombstone | sync_model_note_applied | hand-fixture | match |
| sync_model_note_applied_with_kind | sync_model_note_applied | hand-fixture | match |
| sync_model_project_record_absent_null | sync_model_project_record | hand-fixture | match |
| sync_model_project_record_empty_name_null | sync_model_project_record | hand-fixture | match |
| sync_model_project_record_falsy_icon_color | sync_model_project_record | hand-fixture | match |
| sync_model_project_record_present | sync_model_project_record | hand-fixture | match |
| sync_model_projection_context_empty | sync_model_projection_context | hand-fixture | match |
| sync_model_projection_context_folders_splits | sync_model_projection_context | hand-fixture | match |
| sync_model_projection_context_sync_normal | sync_model_projection_context | hand-fixture | match |
| sync_model_projection_context_tabs | sync_model_projection_context | hand-fixture | match |
| sync_model_projections_empty | sync_model_projections | hand-fixture | match |
| sync_model_projections_empty_name | sync_model_projections | hand-fixture | match |
| sync_model_projections_multi | sync_model_projections | hand-fixture | match |
| sync_model_projections_zero_id | sync_model_projections | hand-fixture | match |
| sync_model_record_digest_layout_null | sync_model_record_digest | hand-fixture | match |
| sync_model_record_digest_space | sync_model_record_digest | hand-fixture | match |
| sync_model_record_digest_tab_empty | sync_model_record_digest | hand-fixture | match |
| sync_model_register_container_guid_custom | sync_model_register_container_guid | hand-fixture | match |
| sync_model_register_container_guid_empty_guid | sync_model_register_container_guid | hand-fixture | match |
| sync_model_register_container_guid_shadow_builtin | sync_model_register_container_guid | hand-fixture | match |
| sync_model_sidebar_ready_absent_chain | sync_model_sidebar_ready | hand-fixture | match |
| sync_model_sidebar_ready_large | sync_model_sidebar_ready | hand-fixture | match |
| sync_model_sidebar_ready_one | sync_model_sidebar_ready | hand-fixture | match |
| sync_model_sidebar_ready_positive | sync_model_sidebar_ready | hand-fixture | match |
| sync_model_sidebar_ready_resolver_once | sync_model_sidebar_ready | hand-fixture | match |
| sync_model_sidebar_ready_resolver_once_none | sync_model_sidebar_ready | hand-fixture | match |
| sync_model_sidebar_ready_zero | sync_model_sidebar_ready | hand-fixture | match |
| sync_model_sorted_clone_array_order | sync_model_sorted_clone | hand-fixture | match |
| sync_model_sorted_clone_nested_object | sync_model_sorted_clone | hand-fixture | match |
| sync_model_sorted_clone_null_leaf | sync_model_sorted_clone | hand-fixture | match |
| sync_model_sorted_clone_scalar | sync_model_sorted_clone | hand-fixture | match |
| sync_model_sync_log_debug_off | sync_model_sync_log | hand-fixture | match |
| sync_model_sync_log_debug_on | sync_model_sync_log | hand-fixture | match |
| sync_model_sync_log_empty_message | sync_model_sync_log | hand-fixture | match |
| sync_model_sync_log_seam_once | sync_model_sync_log | hand-fixture | match |
| sync_model_sync_log_special_chars | sync_model_sync_log | hand-fixture | match |
| sync_model_sync_log_unicode | sync_model_sync_log | hand-fixture | match |
| sync_model_sync_log_verbatim | sync_model_sync_log | hand-fixture | match |
| sync_model_syncable_icon_url_chrome_local | sync_model_syncable_icon_url | hand-fixture | match |
| sync_model_syncable_icon_url_empty | sync_model_syncable_icon_url | hand-fixture | match |
| sync_model_syncable_icon_url_moz_remote_data | sync_model_syncable_icon_url | hand-fixture | match |
| sync_model_syncable_icon_url_moz_remote_https | sync_model_syncable_icon_url | hand-fixture | match |
| sync_model_syncable_icon_url_no_url_param | sync_model_syncable_icon_url | hand-fixture | match |
| sync_model_tab_identity_all_blank_null | sync_model_tab_identity | hand-fixture | match |
| sync_model_tab_identity_entries_fallback | sync_model_tab_identity | hand-fixture | match |
| sync_model_tab_identity_essential_frozen_resource | sync_model_tab_identity | hand-fixture | match |
| sync_model_tab_identity_index_zero_last | sync_model_tab_identity | hand-fixture | match |
| sync_model_tab_identity_initial_image_fallback | sync_model_tab_identity | hand-fixture | match |
| sync_model_tab_identity_pinned_blank_initial | sync_model_tab_identity | hand-fixture | match |
| sync_model_tab_identity_pinned_frozen | sync_model_tab_identity | hand-fixture | match |
| sync_model_tab_identity_remote_icon_dropped | sync_model_tab_identity | hand-fixture | match |
| sync_model_tab_identity_static_icon | sync_model_tab_identity | hand-fixture | match |
| sync_ops_allow_skipped_record | sync_ops_allow_skipped_record | hand-fixture | match |
| sync_ops_change_item_id | sync_ops_change_item_id | hand-fixture | match |
| sync_ops_get_changed_ids_empty | sync_ops_get_changed_ids | hand-fixture | match |
| sync_ops_get_changed_ids_entries | sync_ops_get_changed_ids | hand-fixture | match |
| sync_ops_ignore_all_false | sync_ops_ignore_all | hand-fixture | match |
| sync_ops_ignore_all_true | sync_ops_ignore_all | hand-fixture | match |
| sync_ops_observe_error | sync_ops_observe | hand-fixture | match |
| sync_ops_observe_ignore_all | sync_ops_observe | hand-fixture | match |
| sync_ops_observe_other_no_pending | sync_ops_observe | hand-fixture | match |
| sync_ops_observe_other_pending | sync_ops_observe | hand-fixture | match |
| sync_ops_observe_sidebar_pending | sync_ops_observe | hand-fixture | match |
| sync_ops_on_records_written_empty | sync_ops_on_records_written | hand-fixture | match |
| sync_ops_on_records_written_ids | sync_ops_on_records_written | hand-fixture | match |
| sync_ops_reconcile_absent | sync_ops_reconcile | hand-fixture | match |
| sync_ops_reconcile_empty_string | sync_ops_reconcile | hand-fixture | match |
| sync_ops_reconcile_present | sync_ops_reconcile | hand-fixture | match |
| sync_ops_record_obj_handle | sync_ops_record_obj | hand-fixture | match |
| sync_ops_set_ignore_all_false | sync_ops_set_ignore_all | hand-fixture | match |
| sync_ops_set_ignore_all_true | sync_ops_set_ignore_all | hand-fixture | match |
| sync_ops_store_obj_handle | sync_ops_store_obj | hand-fixture | match |
| sync_ops_sync_priority_constant | sync_ops_sync_priority | hand-fixture | match |
| sync_ops_track_remaining_changes | sync_ops_track_remaining_changes | hand-fixture | match |
| sync_ops_tracker_obj_handle | sync_ops_tracker_obj | hand-fixture | match |
| sync_ops_version_constant | sync_ops_version | hand-fixture | match |
| toggle_tab_hidden_fixup | toggle_tab_hidden | hand-fixture | match |
| toggle_tab_hidden_guard | toggle_tab_hidden | hand-fixture | match |
| toggle_tab_hidden_hide | toggle_tab_hidden | hand-fixture | match |
| toggle_tab_hidden_show | toggle_tab_hidden | hand-fixture | match |
| ui_component_listen_browser_progress_basic | ui_component_listen_browser_progress | hand-fixture | match |
| ui_component_listen_browser_progress_component_forwarded | ui_component_listen_browser_progress | hand-fixture | match |
| ui_component_listen_browser_progress_empty_strings | ui_component_listen_browser_progress | hand-fixture | match |
| ui_component_listen_browser_progress_injection_payload | ui_component_listen_browser_progress | hand-fixture | match |
| ui_component_listen_browser_progress_repeated_invocations | ui_component_listen_browser_progress | hand-fixture | match |
| ui_component_listen_browser_progress_window_forwarded | ui_component_listen_browser_progress | hand-fixture | match |
| ui_component_listen_browser_tabs_progress_basic | ui_component_listen_browser_tabs_progress | hand-fixture | match |
| ui_component_listen_browser_tabs_progress_component_forwarded | ui_component_listen_browser_tabs_progress | hand-fixture | match |
| ui_component_listen_browser_tabs_progress_empty_strings | ui_component_listen_browser_tabs_progress | hand-fixture | match |
| ui_component_listen_browser_tabs_progress_injection_payload | ui_component_listen_browser_tabs_progress | hand-fixture | match |
| ui_component_listen_browser_tabs_progress_repeated_invocations | ui_component_listen_browser_tabs_progress | hand-fixture | match |
| ui_component_listen_browser_tabs_progress_window_forwarded | ui_component_listen_browser_tabs_progress | hand-fixture | match |
| ui_manager_add_popup_tracking_single_dispatch | ui_manager_add_popup_tracking_attribute | hand-fixture | match |
| ui_manager_animate_spring_empty_keyframes | ui_manager_animate_spring | hand-fixture | match |
| ui_manager_animate_spring_multi_property | ui_manager_animate_spring | hand-fixture | match |
| ui_manager_animate_spring_opacity_only | ui_manager_animate_spring | hand-fixture | match |
| ui_manager_animate_spring_x_no_clamp | ui_manager_animate_spring | hand-fixture | match |
| ui_manager_create_valid_xultext_all_three_mixed | ui_manager_create_valid_xultext | hand-fixture | match |
| ui_manager_create_valid_xultext_amp_first_order | ui_manager_create_valid_xultext | hand-fixture | match |
| ui_manager_create_valid_xultext_empty_string | ui_manager_create_valid_xultext | hand-fixture | match |
| ui_manager_create_valid_xultext_not_idempotent | ui_manager_create_valid_xultext | hand-fixture | match |
| ui_manager_create_valid_xultext_quotes_not_escaped | ui_manager_create_valid_xultext | hand-fixture | match |
| ui_manager_create_valid_xultext_unicode_rides | ui_manager_create_valid_xultext | hand-fixture | match |
| ui_manager_enable_commands_mode_single_dispatch | ui_manager_enable_commands_mode | hand-fixture | match |
| ui_manager_generate_uuidv4_canonical_string | ui_manager_generate_uuidv4 | hand-fixture | match |
| ui_manager_generate_uuidv4_empty_string | ui_manager_generate_uuidv4 | hand-fixture | match |
| ui_manager_get_open_uilink_where_tab_answer | ui_manager_get_open_uilink_where | hand-fixture | match |
| ui_manager_get_open_uilink_where_window_answer | ui_manager_get_open_uilink_where | hand-fixture | match |
| ui_manager_handle_new_tab_false_answer | ui_manager_handle_new_tab | hand-fixture | match |
| ui_manager_handle_new_tab_true_answer | ui_manager_handle_new_tab | hand-fixture | match |
| ui_manager_hide_toast_message_id_rides | ui_manager_hide_toast | hand-fixture | match |
| ui_manager_hide_toast_single_dispatch | ui_manager_hide_toast | hand-fixture | match |
| ui_manager_is_owner_max_close_seq | ui_manager_is_owner | hand-fixture | match |
| ui_manager_is_owner_typical_seq | ui_manager_is_owner | hand-fixture | match |
| ui_manager_is_owner_zero_close_seq | ui_manager_is_owner | hand-fixture | match |
| ui_manager_map_clamp_bounds_scale_quirk | ui_manager_map | hand-fixture | match |
| ui_manager_map_floor_clamp | ui_manager_map | hand-fixture | match |
| ui_manager_map_midpoint_no_clamp | ui_manager_map | hand-fixture | match |
| ui_manager_map_overshoot_ceiling_clamp | ui_manager_map | hand-fixture | match |
| ui_manager_matches_close_token_false_answer | ui_manager_matches_close_token | hand-fixture | match |
| ui_manager_matches_close_token_true_answer | ui_manager_matches_close_token | hand-fixture | match |
| ui_manager_on_urlbar_close_single_dispatch | ui_manager_on_urlbar_close | hand-fixture | match |
| ui_manager_on_urlbar_open_single_dispatch | ui_manager_on_urlbar_open | hand-fixture | match |
| ui_manager_remove_popup_tracking_single_dispatch | ui_manager_remove_popup_tracking_attribute | hand-fixture | match |
| ui_manager_revert_urlbar_single_dispatch | ui_manager_revert_urlbar | hand-fixture | match |
| ui_manager_show_toast_message_id_rides | ui_manager_show_toast | hand-fixture | match |
| ui_manager_show_toast_single_dispatch | ui_manager_show_toast | hand-fixture | match |
| ui_manager_spring_progress_critical_1000_zero | ui_manager_spring_progress | hand-fixture | match |
| ui_manager_spring_progress_floor_1ms | ui_manager_spring_progress | hand-fixture | match |
| ui_manager_spring_progress_half_duration_500 | ui_manager_spring_progress | hand-fixture | match |
| ui_manager_spring_progress_underdamped_1000_half | ui_manager_spring_progress | hand-fixture | match |
| ui_manager_spring_visual_duration_default_bounce | ui_manager_spring_visual_duration | hand-fixture | match |
| ui_manager_spring_visual_duration_half_bounce | ui_manager_spring_visual_duration | hand-fixture | match |
| ui_manager_spring_visual_duration_third_bounce | ui_manager_spring_visual_duration | hand-fixture | match |
| ui_manager_update_tabs_toolbar_default_call | ui_manager_update_tabs_toolbar | hand-fixture | match |
| ui_manager_update_tabs_toolbar_height_clamps_to_min | ui_manager_update_tabs_toolbar | hand-fixture | match |
| ui_manager_update_tabs_toolbar_prevent_flag_blocks | ui_manager_update_tabs_toolbar | hand-fixture | match |
| ui_manager_update_tabs_toolbar_resize_flag_blocks | ui_manager_update_tabs_toolbar | hand-fixture | match |
| ui_manager_update_tabs_toolbar_width_at_max_boundary | ui_manager_update_tabs_toolbar | hand-fixture | match |
| ui_manager_update_tabs_toolbar_width_repeating_decimal | ui_manager_update_tabs_toolbar | hand-fixture | match |
| ui_manager_update_visible_false | ui_manager_update | hand-fixture | match |
| ui_manager_update_visible_true | ui_manager_update | hand-fixture | match |
| ui_migration_clear_variables_extreme_initial | ui_migration_clear_variables | hand-fixture | match |
| ui_migration_clear_variables_from_seven | ui_migration_clear_variables | hand-fixture | match |
| ui_migration_clear_variables_from_zero | ui_migration_clear_variables | hand-fixture | match |
| ui_migration_migrate_v2_case_quirk_fires | ui_migration_migrate_v2 | hand-fixture | match |
| ui_migration_migrate_v2_linux_silent | ui_migration_migrate_v2 | hand-fixture | match |
| ui_migration_migrate_v2_win_fires | ui_migration_migrate_v2 | hand-fixture | match |
| ui_migration_migrate_v3_custom_silent | ui_migration_migrate_v3 | hand-fixture | match |
| ui_migration_migrate_v3_missing_silent | ui_migration_migrate_v3 | hand-fixture | match |
| ui_migration_migrate_v3_prefix_quirk_fires | ui_migration_migrate_v3 | hand-fixture | match |
| ui_migration_migrate_v3_system_fires | ui_migration_migrate_v3 | hand-fixture | match |
| ui_migration_migrate_v4_missing_writes_false | ui_migration_migrate_v4 | hand-fixture | match |
| ui_migration_migrate_v4_stored_false_writes_false | ui_migration_migrate_v4 | hand-fixture | match |
| ui_migration_migrate_v4_true_flows | ui_migration_migrate_v4 | hand-fixture | match |
| ui_migration_migrate_v5_closed_write | ui_migration_migrate_v5 | hand-fixture | match |
| ui_migration_migrate_v7_full_gate_fires | ui_migration_migrate_v7 | hand-fixture | match |
| ui_migration_migrate_v7_get_true_silent | ui_migration_migrate_v7 | hand-fixture | match |
| ui_migration_migrate_v7_has_miss_short_circuits | ui_migration_migrate_v7 | hand-fixture | match |
| ui_migration_migrate_v7_platform_case_silent | ui_migration_migrate_v7 | hand-fixture | match |
| ui_migration_migrate_v8_hit_two_clears_restart | ui_migration_migrate_v8 | hand-fixture | match |
| ui_migration_migrate_v8_miss_silent | ui_migration_migrate_v8 | hand-fixture | match |
| ui_migration_migrate_v8_restart_never_false | ui_migration_migrate_v8 | hand-fixture | match |
| ui_migration_migrate_v9_absent_seeds_alt | ui_migration_migrate_v9 | hand-fixture | match |
| ui_migration_migrate_v9_enabled_false_alt_then_none | ui_migration_migrate_v9 | hand-fixture | match |
| ui_migration_migrate_v9_present_silent | ui_migration_migrate_v9 | hand-fixture | match |
| ui_migration_version_get_i32_max | ui_migration_version_get | hand-fixture | match |
| ui_migration_version_get_negative | ui_migration_version_get | hand-fixture | match |
| ui_migration_version_get_verbatim_nine | ui_migration_version_get | hand-fixture | match |
| ui_migration_version_get_zero | ui_migration_version_get | hand-fixture | match |
| ui_migration_version_set_five | ui_migration_version_set | hand-fixture | match |
| ui_migration_version_set_i32_max | ui_migration_version_set | hand-fixture | match |
| ui_migration_version_set_negative | ui_migration_version_set | hand-fixture | match |
| ui_migration_version_set_zero | ui_migration_version_set | hand-fixture | match |
| urlbar_add_data_to_lazy_any_json | urlbar_add_data_to_lazy | hand-fixture | match |
| urlbar_add_data_to_lazy_inert | urlbar_add_data_to_lazy | hand-fixture | match |
| urlbar_add_data_to_lazy_invalid | urlbar_add_data_to_lazy | hand-fixture | match |
| urlbar_add_data_to_lazy_valid | urlbar_add_data_to_lazy | hand-fixture | match |
| urlbar_add_data_to_lazy_verbatim_ws | urlbar_add_data_to_lazy | hand-fixture | match |
| urlbar_calculate_fuzzy_score_empty_query | urlbar_calculate_fuzzy_score | hand-fixture | match |
| urlbar_calculate_fuzzy_score_exact | urlbar_calculate_fuzzy_score | hand-fixture | match |
| urlbar_calculate_fuzzy_score_exact_before_prefix | urlbar_calculate_fuzzy_score | hand-fixture | match |
| urlbar_calculate_fuzzy_score_index0_quirk | urlbar_calculate_fuzzy_score | hand-fixture | match |
| urlbar_calculate_fuzzy_score_null_target | urlbar_calculate_fuzzy_score | hand-fixture | match |
| urlbar_calculate_fuzzy_score_partial_zero | urlbar_calculate_fuzzy_score | hand-fixture | match |
| urlbar_calculate_fuzzy_score_penalty_cap | urlbar_calculate_fuzzy_score | hand-fixture | match |
| urlbar_calculate_fuzzy_score_prefix | urlbar_calculate_fuzzy_score | hand-fixture | match |
| urlbar_calculate_fuzzy_score_query_longer | urlbar_calculate_fuzzy_score | hand-fixture | match |
| urlbar_calculate_fuzzy_score_simple_fuzzy | urlbar_calculate_fuzzy_score | hand-fixture | match |
| urlbar_calculate_fuzzy_score_word_boundary_space | urlbar_calculate_fuzzy_score | hand-fixture | match |
| urlbar_can_copy_url_case_sensitive | urlbar_can_copy_url | hand-fixture | match |
| urlbar_can_copy_url_empty_scheme_false | urlbar_can_copy_url | hand-fixture | match |
| urlbar_can_copy_url_ftp_false | urlbar_can_copy_url | hand-fixture | match |
| urlbar_can_copy_url_http_true | urlbar_can_copy_url | hand-fixture | match |
| urlbar_can_copy_url_https_true | urlbar_can_copy_url | hand-fixture | match |
| urlbar_can_copy_url_missing_guard | urlbar_can_copy_url | hand-fixture | match |
| urlbar_can_copy_url_prefix_not_word | urlbar_can_copy_url | hand-fixture | match |
| urlbar_database_empty | urlbar_database | hand-fixture | match |
| urlbar_database_json_verbatim | urlbar_database | hand-fixture | match |
| urlbar_database_schema_shapes | urlbar_database | hand-fixture | match |
| urlbar_database_unicode_state | urlbar_database | hand-fixture | match |
| urlbar_format_value_sync_empty_answer | urlbar_format_value_sync | hand-fixture | match |
| urlbar_format_value_sync_punctuation | urlbar_format_value_sync | hand-fixture | match |
| urlbar_format_value_sync_unicode | urlbar_format_value_sync | hand-fixture | match |
| urlbar_format_value_sync_verbatim_id | urlbar_format_value_sync | hand-fixture | match |
| urlbar_get_deprioritize_index_empty_one | urlbar_get_deprioritize_index | hand-fixture | match |
| urlbar_get_deprioritize_index_missing_one | urlbar_get_deprioritize_index | hand-fixture | match |
| urlbar_get_deprioritize_index_negative_abs | urlbar_get_deprioritize_index | hand-fixture | match |
| urlbar_get_deprioritize_index_none_one | urlbar_get_deprioritize_index | hand-fixture | match |
| urlbar_get_deprioritize_index_positive_one | urlbar_get_deprioritize_index | hand-fixture | match |
| urlbar_get_deprioritize_index_zero_one | urlbar_get_deprioritize_index | hand-fixture | match |
| urlbar_get_priority_zero | urlbar_get_priority | hand-fixture | match |
| urlbar_get_view_update_empty_format_rides | urlbar_get_view_update | hand-fixture | match |
| urlbar_get_view_update_empty_path_hidden | urlbar_get_view_update | hand-fixture | match |
| urlbar_get_view_update_empty_user_icon | urlbar_get_view_update | hand-fixture | match |
| urlbar_get_view_update_full | urlbar_get_view_update | hand-fixture | match |
| urlbar_get_view_update_icon_shape | urlbar_get_view_update | hand-fixture | match |
| urlbar_handle_urlbar_close_both_flags | urlbar_handle_urlbar_close | hand-fixture | match |
| urlbar_handle_urlbar_close_guard_only | urlbar_handle_urlbar_close | hand-fixture | match |
| urlbar_handle_urlbar_close_happy | urlbar_handle_urlbar_close | hand-fixture | match |
| urlbar_handle_urlbar_close_interference | urlbar_handle_urlbar_close | hand-fixture | match |
| urlbar_handle_urlbar_close_last_tab_closing | urlbar_handle_urlbar_close | hand-fixture | match |
| urlbar_handle_urlbar_close_no_label_no_timeout | urlbar_handle_urlbar_close | hand-fixture | match |
| urlbar_handle_urlbar_close_non_owner_unfocused | urlbar_handle_urlbar_close | hand-fixture | match |
| urlbar_handle_urlbar_close_on_switch_arm | urlbar_handle_urlbar_close | hand-fixture | match |
| urlbar_handle_urlbar_close_selected_tab_guard_pass | urlbar_handle_urlbar_close | hand-fixture | match |
| urlbar_handle_urlbar_close_unfocused_owner | urlbar_handle_urlbar_close | hand-fixture | match |
| urlbar_label_for_falsy_not_cached | urlbar_label_for | hand-fixture | match |
| urlbar_label_for_hit_skips_format | urlbar_label_for | hand-fixture | match |
| urlbar_label_for_key_independence | urlbar_label_for | hand-fixture | match |
| urlbar_label_for_miss_formats | urlbar_label_for | hand-fixture | match |
| urlbar_label_for_prepopulated_hit | urlbar_label_for | hand-fixture | match |
| urlbar_name_verbatim | urlbar_name | hand-fixture | match |
| urlbar_register_zen_urlbar_providers_all_absent | urlbar_register_zen_urlbar_providers | hand-fixture | match |
| urlbar_register_zen_urlbar_providers_all_present | urlbar_register_zen_urlbar_providers | hand-fixture | match |
| urlbar_register_zen_urlbar_providers_ctor_distinct | urlbar_register_zen_urlbar_providers | hand-fixture | match |
| urlbar_register_zen_urlbar_providers_empty_entries | urlbar_register_zen_urlbar_providers | hand-fixture | match |
| urlbar_register_zen_urlbar_providers_mixed | urlbar_register_zen_urlbar_providers | hand-fixture | match |
| urlbar_should_prioritize_empty_falsy | urlbar_should_prioritize | hand-fixture | match |
| urlbar_should_prioritize_missing_false | urlbar_should_prioritize | hand-fixture | match |
| urlbar_should_prioritize_negative_false | urlbar_should_prioritize | hand-fixture | match |
| urlbar_should_prioritize_none_false | urlbar_should_prioritize | hand-fixture | match |
| urlbar_should_prioritize_positive | urlbar_should_prioritize | hand-fixture | match |
| urlbar_should_prioritize_zero_false | urlbar_should_prioritize | hand-fixture | match |
| urlbar_sort_commands_by_priority_descending | urlbar_sort_commands_by_priority | hand-fixture | match |
| urlbar_sort_commands_by_priority_empty | urlbar_sort_commands_by_priority | hand-fixture | match |
| urlbar_sort_commands_by_priority_falsy_group | urlbar_sort_commands_by_priority | hand-fixture | match |
| urlbar_sort_commands_by_priority_mixed | urlbar_sort_commands_by_priority | hand-fixture | match |
| urlbar_sort_commands_by_priority_stable | urlbar_sort_commands_by_priority | hand-fixture | match |
| urlbar_update_copy_url_button_case_quirk | urlbar_update_copy_url_button | hand-fixture | match |
| urlbar_update_copy_url_button_delegation_mirror | urlbar_update_copy_url_button | hand-fixture | match |
| urlbar_update_copy_url_button_eligible | urlbar_update_copy_url_button | hand-fixture | match |
| urlbar_update_copy_url_button_exclusive_empty | urlbar_update_copy_url_button | hand-fixture | match |
| urlbar_update_copy_url_button_ineligible | urlbar_update_copy_url_button | hand-fixture | match |
| urlbar_update_copy_url_button_missing_uri | urlbar_update_copy_url_button | hand-fixture | match |
| welcome_back_button_alt_handle | welcome_back_button | hand-fixture | match |
| welcome_back_button_back | welcome_back_button | hand-fixture | match |
| welcome_back_guard_negative | welcome_back | hand-fixture | match |
| welcome_back_guard_zero_inclusive | welcome_back | hand-fixture | match |
| welcome_back_normal | welcome_back | hand-fixture | match |
| welcome_buttons_container_alt_handle | welcome_buttons_container | hand-fixture | match |
| welcome_buttons_container_sidebar_buttons | welcome_buttons_container | hand-fixture | match |
| welcome_center_window_on_screen_halves_screen | welcome_center_window_on_screen | hand-fixture | match |
| welcome_center_window_on_screen_large_screen | welcome_center_window_on_screen | hand-fixture | match |
| welcome_center_window_on_screen_offset_screen | welcome_center_window_on_screen | hand-fixture | match |
| welcome_center_window_on_screen_small_screen | welcome_center_window_on_screen | hand-fixture | match |
| welcome_clear_browser_elements_empty_children | welcome_clear_browser_elements | hand-fixture | match |
| welcome_clear_browser_elements_empty_ignore | welcome_clear_browser_elements | hand-fixture | match |
| welcome_clear_browser_elements_mixed | welcome_clear_browser_elements | hand-fixture | match |
| welcome_clear_browser_elements_single_hidden | welcome_clear_browser_elements | hand-fixture | match |
| welcome_clone_engine_full_fields | welcome_clone_engine | hand-fixture | match |
| welcome_clone_engine_hidden_false | welcome_clone_engine | hand-fixture | match |
| welcome_clone_engine_hidden_true | welcome_clone_engine | hand-fixture | match |
| welcome_clone_engine_missing_fields | welcome_clone_engine | hand-fixture | match |
| welcome_content_container_alt_handle | welcome_content_container | hand-fixture | match |
| welcome_content_container_page_content | welcome_content_container | hand-fixture | match |
| welcome_content_passthrough | welcome_content | hand-fixture | match |
| welcome_content_passthrough_zero | welcome_content | hand-fixture | match |
| welcome_create_option_checked_null_false | welcome_create_option | hand-fixture | match |
| welcome_create_option_empty_l10n_falsy | welcome_create_option | hand-fixture | match |
| welcome_create_option_extra_child | welcome_create_option | hand-fixture | match |
| welcome_create_option_full_l10n | welcome_create_option | hand-fixture | match |
| welcome_create_option_label_attrs | welcome_create_option | hand-fixture | match |
| welcome_create_option_no_extra | welcome_create_option | hand-fixture | match |
| welcome_create_option_text_leg | welcome_create_option | hand-fixture | match |
| welcome_current_page_empty_pages | welcome_current_page | hand-fixture | match |
| welcome_current_page_in_range | welcome_current_page | hand-fixture | match |
| welcome_current_page_negative_index | welcome_current_page | hand-fixture | match |
| welcome_current_page_out_of_range | welcome_current_page | hand-fixture | match |
| welcome_get_default_engine_case_strict | welcome_get_default_engine | hand-fixture | match |
| welcome_get_default_engine_name_found | welcome_get_default_engine | hand-fixture | match |
| welcome_get_default_engine_name_missing | welcome_get_default_engine | hand-fixture | match |
| welcome_get_engine_by_name_case_mismatch | welcome_get_engine_by_name | hand-fixture | match |
| welcome_get_engine_by_name_exact_match | welcome_get_engine_by_name | hand-fixture | match |
| welcome_get_engine_by_name_first_wins | welcome_get_engine_by_name | hand-fixture | match |
| welcome_get_engine_by_name_no_match | welcome_get_engine_by_name | hand-fixture | match |
| welcome_get_engine_by_name_substring_no_match | welcome_get_engine_by_name | hand-fixture | match |
| welcome_get_engines_amazon_wikipedia_search | welcome_get_engines | hand-fixture | match |
| welcome_get_engines_clean | welcome_get_engines | hand-fixture | match |
| welcome_get_engines_ebay_substring | welcome_get_engines | hand-fixture | match |
| welcome_get_engines_empty | welcome_get_engines | hand-fixture | match |
| welcome_get_engines_mixed_order | welcome_get_engines | hand-fixture | match |
| welcome_get_engines_typo_kept | welcome_get_engines | hand-fixture | match |
| welcome_get_engines_wikipedia_case_insensitive | welcome_get_engines | hand-fixture | match |
| welcome_get_motion_handle | welcome_get_motion | hand-fixture | match |
| welcome_get_motion_handle_alt | welcome_get_motion | hand-fixture | match |
| welcome_init_specific_engine_all_fail | welcome_init_specific_engine | hand-fixture | match |
| welcome_init_specific_engine_all_ok | welcome_init_specific_engine | hand-fixture | match |
| welcome_init_specific_engine_empty | welcome_init_specific_engine | hand-fixture | match |
| welcome_init_specific_engine_error_continues | welcome_init_specific_engine | hand-fixture | match |
| welcome_initialize_zen_welcome_all_present | welcome_initialize_zen_welcome | hand-fixture | match |
| welcome_initialize_zen_welcome_missing_browser | welcome_initialize_zen_welcome | hand-fixture | match |
| welcome_initialize_zen_welcome_missing_video | welcome_initialize_zen_welcome | hand-fixture | match |
| welcome_initialize_zen_welcome_play_rejects | welcome_initialize_zen_welcome | hand-fixture | match |
| welcome_lock_window_size_halves | welcome_lock_window_size | hand-fixture | match |
| welcome_lock_window_size_typical | welcome_lock_window_size | hand-fixture | match |
| welcome_lock_window_size_width_height_swap | welcome_lock_window_size | hand-fixture | match |
| welcome_next_commit_fires | welcome_next | hand-fixture | match |
| welcome_next_index_two | welcome_next | hand-fixture | match |
| welcome_next_no_commit_seam | welcome_next | hand-fixture | match |
| welcome_next_no_page_skips_commit | welcome_next | hand-fixture | match |
| welcome_parse_xul_simple | welcome_parse_xul | hand-fixture | match |
| welcome_parse_xul_video_fragment | welcome_parse_xul | hand-fixture | match |
| welcome_set_default_engine_called_once | welcome_set_default_engine | hand-fixture | match |
| welcome_set_default_engine_missing_original_zero | welcome_set_default_engine | hand-fixture | match |
| welcome_set_default_engine_original_handle | welcome_set_default_engine | hand-fixture | match |
| welcome_skip_addon_domain | welcome_skip | hand-fixture | match |
| welcome_skip_null_domain | welcome_skip | hand-fixture | match |
| welcome_skip_undefined_domain | welcome_skip | hand-fixture | match |
| welcome_text_container_alt_handle | welcome_text_container | hand-fixture | match |
| welcome_text_container_sidebar_content | welcome_text_container | hand-fixture | match |
| widget_on_created_stack | widget_on_created | hand-fixture | match |
| widget_on_created_other_node | widget_on_created | hand-fixture | match |
| widget_on_destroyed_present | widget_on_destroyed | hand-fixture | match |
| widget_on_destroyed_absent | widget_on_destroyed | hand-fixture | match |
| widget_attach_library_stack_present | widget_attach_library | hand-fixture | match |
| widget_attach_library_stack_absent | widget_attach_library | hand-fixture | match |
| widget_detach_library_stack_present | widget_detach_library | hand-fixture | match |
| widget_detach_library_stack_absent | widget_detach_library | hand-fixture | match |
| widget_on_download_changed_update | widget_on_download_changed | hand-fixture | match |
| widget_on_download_removed_hit | widget_on_download_removed | hand-fixture | match |
| widget_on_download_removed_miss | widget_on_download_removed | hand-fixture | match |
| widget_on_download_removed_empty_after | widget_on_download_removed | hand-fixture | match |
| widget_on_download_added_guard | widget_on_download_added | hand-fixture | match |
| widget_on_download_added_push | widget_on_download_added | hand-fixture | match |
| widget_on_download_added_insert_hit | widget_on_download_added | hand-fixture | match |
| widget_on_download_added_falsy_insert | widget_on_download_added | hand-fixture | match |
| widget_update_badge_showing_hidden | widget_update_badge_showing | hand-fixture | match |
| widget_update_badge_showing_pending | widget_update_badge_showing | hand-fixture | match |
| widget_update_badge_showing_recent | widget_update_badge_showing | hand-fixture | match |
| widget_toggle_open_when_done_from_false | widget_toggle_open_when_done | hand-fixture | match |
| widget_toggle_open_when_done_from_true | widget_toggle_open_when_done | hand-fixture | match |
| widget_preview_url_not_succeeded | widget_preview_url | hand-fixture | match |
| widget_preview_url_empty_path | widget_preview_url | hand-fixture | match |
| widget_preview_url_no_thumb | widget_preview_url | hand-fixture | match |
| widget_preview_url_hit | widget_preview_url | hand-fixture | match |
| widget_is_from_little_window_weakset_hit | widget_is_from_little_window | hand-fixture | match |
| widget_is_from_little_window_no_context | widget_is_from_little_window | hand-fixture | match |
| widget_is_from_little_window_little | widget_is_from_little_window | hand-fixture | match |
| widget_is_from_little_window_not_little | widget_is_from_little_window | hand-fixture | match |
| widget_cancel_download_zero_guard | widget_cancel_download | hand-fixture | match |
| widget_cancel_download_stopped_guard | widget_cancel_download | hand-fixture | match |
| widget_cancel_download_full_chain | widget_cancel_download | hand-fixture | match |
| widget_on_download_batch_ended_flip | widget_on_download_batch_ended | hand-fixture | match |
| widget_on_download_batch_ended_idempotent | widget_on_download_batch_ended | hand-fixture | match |
| widget_window_passthrough | widget_window | hand-fixture | match |
| widget_foot_buttons_passthrough | widget_foot_buttons | hand-fixture | match |
| widget_is_private_true | widget_is_private | hand-fixture | match |
| widget_is_private_false | widget_is_private | hand-fixture | match |
| widget_downloads_list_wrapper_hit | widget_downloads_list_wrapper | hand-fixture | match |
| widget_downloads_list_wrapper_miss | widget_downloads_list_wrapper | hand-fixture | match |
| widget_parse_fragment | widget_parse | hand-fixture | match |
| widget_parse_empty_markup | widget_parse | hand-fixture | match |
| widget_opens_when_done_running | widget_opens_when_done | hand-fixture | match |
| widget_opens_when_done_stopped | widget_opens_when_done | hand-fixture | match |
| widget_opens_when_done_no_request | widget_opens_when_done | hand-fixture | match |
| widget_join_status_single | widget_join_status | hand-fixture | match |
| widget_join_status_multi | widget_join_status | hand-fixture | match |
| widget_join_status_empty | widget_join_status | hand-fixture | match |
| widget_icon_url_unknown | widget_icon_url | hand-fixture | match |
| widget_icon_url_normal | widget_icon_url | hand-fixture | match |
| widget_icon_url_progress | widget_icon_url | hand-fixture | match |
| widget_file_name_path | widget_file_name | hand-fixture | match |
| widget_file_name_empty_path | widget_file_name | hand-fixture | match |
| widget_file_name_both_empty | widget_file_name | hand-fixture | match |
| widget_badge_download_last_pending | widget_badge_download | hand-fixture | match |
| widget_badge_download_middle_pending | widget_badge_download | hand-fixture | match |
| widget_badge_download_none_pending | widget_badge_download | hand-fixture | match |
| widget_badge_download_empty | widget_badge_download | hand-fixture | match |
| widget_schedule_close_once | widget_schedule_close | hand-fixture | match |
| widget_on_download_batch_starting_flip | widget_on_download_batch_starting | hand-fixture | match |
| widget_on_download_batch_starting_idempotent | widget_on_download_batch_starting | hand-fixture | match |
| window_sync_add_sync_handler_existing | window_sync_add_sync_handler | hand-fixture | match |
| window_sync_add_sync_handler_falsy | window_sync_add_sync_handler | hand-fixture | match |
| window_sync_add_sync_handler_new | window_sync_add_sync_handler | hand-fixture | match |
| window_sync_browser_windows_list_empty | window_sync_browser_windows_list | hand-fixture | match |
| window_sync_browser_windows_list_typical | window_sync_browser_windows_list | hand-fixture | match |
| window_sync_delegate_generic_sync_event_flag_off | window_sync_delegate_generic_sync_event | hand-fixture | match |
| window_sync_delegate_generic_sync_event_flags_combined | window_sync_delegate_generic_sync_event | hand-fixture | match |
| window_sync_delegate_generic_sync_event_pinned_false | window_sync_delegate_generic_sync_event | hand-fixture | match |
| window_sync_delegate_generic_sync_event_pinned_true | window_sync_delegate_generic_sync_event | hand-fixture | match |
| window_sync_enqueue_swap_alt_handles | window_sync_enqueue_swap | hand-fixture | match |
| window_sync_enqueue_swap_typical | window_sync_enqueue_swap | hand-fixture | match |
| window_sync_first_synced_window_empty | window_sync_first_synced_window | hand-fixture | match |
| window_sync_first_synced_window_single | window_sync_first_synced_window | hand-fixture | match |
| window_sync_first_synced_window_typical | window_sync_first_synced_window | hand-fixture | match |
| window_sync_get_active_tab_from_other_windows_falsy_id_guard | window_sync_get_active_tab_from_other_windows | hand-fixture | match |
| window_sync_get_active_tab_from_other_windows_filter_true_on_missing_continue | window_sync_get_active_tab_from_other_windows | hand-fixture | match |
| window_sync_get_active_tab_from_other_windows_first_filter_false_second_true | window_sync_get_active_tab_from_other_windows | hand-fixture | match |
| window_sync_get_active_tab_from_other_windows_identity_only | window_sync_get_active_tab_from_other_windows | hand-fixture | match |
| window_sync_get_active_tab_from_other_windows_typical_hit | window_sync_get_active_tab_from_other_windows | hand-fixture | match |
| window_sync_get_item_from_window_empty_id | window_sync_get_item_from_window | hand-fixture | match |
| window_sync_get_item_from_window_null_id | window_sync_get_item_from_window | hand-fixture | match |
| window_sync_get_item_from_window_typical | window_sync_get_item_from_window | hand-fixture | match |
| window_sync_get_item_from_window_zero_id | window_sync_get_item_from_window | hand-fixture | match |
| window_sync_get_tab_entries_from_cache_cache_miss | window_sync_get_tab_entries_from_cache | hand-fixture | match |
| window_sync_get_tab_entries_from_cache_entries_absent | window_sync_get_tab_entries_from_cache | hand-fixture | match |
| window_sync_get_tab_entries_from_cache_full_clone | window_sync_get_tab_entries_from_cache | hand-fixture | match |
| window_sync_get_tab_entries_from_cache_no_browser | window_sync_get_tab_entries_from_cache | hand-fixture | match |
| window_sync_get_tab_entries_from_cache_no_history | window_sync_get_tab_entries_from_cache | hand-fixture | match |
| window_sync_get_tab_entries_from_cache_quirk_empty_entries | window_sync_get_tab_entries_from_cache | hand-fixture | match |
| window_sync_handle_next_event_internal_empty_type | window_sync_handle_next_event_internal | hand-fixture | match |
| window_sync_handle_next_event_internal_exists | window_sync_handle_next_event_internal | hand-fixture | match |
| window_sync_handle_next_event_internal_falsy_result | window_sync_handle_next_event_internal | hand-fixture | match |
| window_sync_handle_next_event_internal_missing | window_sync_handle_next_event_internal | hand-fixture | match |
| window_sync_init_already_initialized | window_sync_init | hand-fixture | match |
| window_sync_init_uninitialized | window_sync_init | hand-fixture | match |
| window_sync_log_disabled | window_sync_log | hand-fixture | match |
| window_sync_log_enabled | window_sync_log | hand-fixture | match |
| window_sync_log_enabled_empty_args | window_sync_log | hand-fixture | match |
| window_sync_maybe_flush_tab_state_flush | window_sync_maybe_flush_tab_state | hand-fixture | match |
| window_sync_maybe_flush_tab_state_no_browser | window_sync_maybe_flush_tab_state | hand-fixture | match |
| window_sync_maybe_flush_tab_state_pending | window_sync_maybe_flush_tab_state | hand-fixture | match |
| window_sync_maybe_sync_attribute_change_absent | window_sync_maybe_sync_attribute_change | hand-fixture | match |
| window_sync_maybe_sync_attribute_change_present | window_sync_maybe_sync_attribute_change | hand-fixture | match |
| window_sync_maybe_sync_attribute_change_present_null | window_sync_maybe_sync_attribute_change | hand-fixture | match |
| window_sync_new_tab_sync_id_len0 | window_sync_new_tab_sync_id | hand-fixture | match |
| window_sync_new_tab_sync_id_len1 | window_sync_new_tab_sync_id | hand-fixture | match |
| window_sync_new_tab_sync_id_len2 | window_sync_new_tab_sync_id | hand-fixture | match |
| window_sync_new_tab_sync_id_typical | window_sync_new_tab_sync_id | hand-fixture | match |
| window_sync_on_tab_added_to_essentials_pass_through | window_sync_on_tab_added_to_essentials | hand-fixture | match |
| window_sync_on_tab_group_moved_pass_through | window_sync_on_tab_group_moved | hand-fixture | match |
| window_sync_on_tab_group_update_alt_event | window_sync_on_tab_group_update | hand-fixture | match |
| window_sync_on_tab_group_update_typical | window_sync_on_tab_group_update | hand-fixture | match |
| window_sync_on_tab_move_typical | window_sync_on_tab_move | hand-fixture | match |
| window_sync_on_tab_move_void_result | window_sync_on_tab_move | hand-fixture | match |
| window_sync_on_tab_removed_from_essentials_pass_through | window_sync_on_tab_removed_from_essentials | hand-fixture | match |
| window_sync_on_tab_ungrouped_resolve | window_sync_on_tab_ungrouped | hand-fixture | match |
| window_sync_on_zen_tab_icon_changed_not_visible | window_sync_on_zen_tab_icon_changed | hand-fixture | match |
| window_sync_on_zen_tab_icon_changed_target_missing | window_sync_on_zen_tab_icon_changed | hand-fixture | match |
| window_sync_on_zen_tab_icon_changed_visible | window_sync_on_zen_tab_icon_changed | hand-fixture | match |
| window_sync_on_zen_tab_label_changed_not_visible | window_sync_on_zen_tab_label_changed | hand-fixture | match |
| window_sync_on_zen_tab_label_changed_visible | window_sync_on_zen_tab_label_changed | hand-fixture | match |
| window_sync_propagate_workspaces_to_all_windows_all_closing | window_sync_propagate_workspaces_to_all_windows | hand-fixture | match |
| window_sync_propagate_workspaces_to_all_windows_partial_closing | window_sync_propagate_workspaces_to_all_windows | hand-fixture | match |
| window_sync_propagate_workspaces_to_all_windows_typical | window_sync_propagate_workspaces_to_all_windows | hand-fixture | match |
| window_sync_remove_sync_handler_other | window_sync_remove_sync_handler | hand-fixture | match |
| window_sync_remove_sync_handler_typical | window_sync_remove_sync_handler | hand-fixture | match |
| window_sync_run_on_all_windows_async_closing_skip | window_sync_run_on_all_windows_async | hand-fixture | match |
| window_sync_run_on_all_windows_async_identity_skip | window_sync_run_on_all_windows_async | hand-fixture | match |
| window_sync_run_on_all_windows_async_typical | window_sync_run_on_all_windows_async | hand-fixture | match |
| window_sync_run_on_all_windows_closing_skip | window_sync_run_on_all_windows | hand-fixture | match |
| window_sync_run_on_all_windows_first_truthy | window_sync_run_on_all_windows | hand-fixture | match |
| window_sync_run_on_all_windows_identity_skip | window_sync_run_on_all_windows | hand-fixture | match |
| window_sync_run_on_all_windows_no_truthy | window_sync_run_on_all_windows | hand-fixture | match |
| window_sync_set_pinned_initial_state_closing_skip | window_sync_set_pinned_initial_state | hand-fixture | match |
| window_sync_set_pinned_initial_state_no_item | window_sync_set_pinned_initial_state | hand-fixture | match |
| window_sync_set_pinned_initial_state_null_fields | window_sync_set_pinned_initial_state | hand-fixture | match |
| window_sync_set_pinned_initial_state_typical | window_sync_set_pinned_initial_state | hand-fixture | match |
| window_sync_set_pinned_url_no_label | window_sync_set_pinned_url | hand-fixture | match |
| window_sync_set_pinned_url_typical | window_sync_set_pinned_url | hand-fixture | match |
| window_sync_sync_item_for_all_windows_closing_skip | window_sync_sync_item_for_all_windows | hand-fixture | match |
| window_sync_sync_item_for_all_windows_flags_combined | window_sync_sync_item_for_all_windows | hand-fixture | match |
| window_sync_sync_item_for_all_windows_identity_only | window_sync_sync_item_for_all_windows | hand-fixture | match |
| window_sync_sync_item_for_all_windows_typical | window_sync_sync_item_for_all_windows | hand-fixture | match |
| window_sync_sync_tab_subtitle_sublabel_empty | window_sync_sync_tab_subtitle | hand-fixture | match |
| window_sync_sync_tab_subtitle_sublabel_null | window_sync_sync_tab_subtitle | hand-fixture | match |
| window_sync_sync_tab_subtitle_sublabel_present | window_sync_sync_tab_subtitle | hand-fixture | match |
| window_sync_sync_tab_subtitle_target_absent | window_sync_sync_tab_subtitle | hand-fixture | match |
| window_sync_uninit_initialized | window_sync_uninit | hand-fixture | match |
| window_sync_uninit_uninitialized | window_sync_uninit | hand-fixture | match |
| window_sync_with_tab_swap_in_flight_null_result | window_sync_with_tab_swap_in_flight | hand-fixture | match |
| window_sync_with_tab_swap_in_flight_typical | window_sync_with_tab_swap_in_flight | hand-fixture | match |
| zen_drag_and_drop_clear_drag_over_visuals_default_domain | zen_drag_and_drop_clear_drag_over_visuals | hand-fixture | match |
| zen_drag_and_drop_clear_drag_over_visuals_false_domain | zen_drag_and_drop_clear_drag_over_visuals | hand-fixture | match |
| zen_drag_and_drop_clear_space_switch_timer_timer_absent | zen_drag_and_drop_clear_space_switch_timer | hand-fixture | match |
| zen_drag_and_drop_clear_space_switch_timer_timer_set | zen_drag_and_drop_clear_space_switch_timer | hand-fixture | match |
| zen_drag_and_drop_clear_space_switch_timer_timer_zero_falsy | zen_drag_and_drop_clear_space_switch_timer | hand-fixture | match |
| zen_drag_and_drop_count_essential_columns_absent_first | zen_drag_and_drop_count_essential_columns | hand-fixture | match |
| zen_drag_and_drop_count_essential_columns_break_at_mismatch | zen_drag_and_drop_count_essential_columns | hand-fixture | match |
| zen_drag_and_drop_count_essential_columns_empty_children_null | zen_drag_and_drop_count_essential_columns | hand-fixture | match |
| zen_drag_and_drop_count_essential_columns_first_mismatch_null | zen_drag_and_drop_count_essential_columns | hand-fixture | match |
| zen_drag_and_drop_count_essential_columns_zero_offset_valid | zen_drag_and_drop_count_essential_columns | hand-fixture | match |
| zen_drag_and_drop_get_drag_image_offset_negative_offsets | zen_drag_and_drop_get_drag_image_offset | hand-fixture | match |
| zen_drag_and_drop_get_drag_image_offset_single_tab | zen_drag_and_drop_get_drag_image_offset | hand-fixture | match |
| zen_drag_and_drop_get_drag_image_offset_two_tabs_fixed_pair | zen_drag_and_drop_get_drag_image_offset | hand-fixture | match |
| zen_drag_and_drop_get_drag_image_offset_zero_tabs | zen_drag_and_drop_get_drag_image_offset | hand-fixture | match |
| zen_drag_and_drop_greatest_overlap_containment_saturates | zen_drag_and_drop_greatest_overlap | hand-fixture | match |
| zen_drag_and_drop_greatest_overlap_equal_positions_else_arm | zen_drag_and_drop_greatest_overlap | hand-fixture | match |
| zen_drag_and_drop_greatest_overlap_half_overlap | zen_drag_and_drop_greatest_overlap | hand-fixture | match |
| zen_drag_and_drop_greatest_overlap_no_overlap | zen_drag_and_drop_greatest_overlap | hand-fixture | match |
| zen_drag_and_drop_greatest_overlap_touching_edges | zen_drag_and_drop_greatest_overlap | hand-fixture | match |
| zen_drag_and_drop_greatest_overlap_zero_size_infinity | zen_drag_and_drop_greatest_overlap | hand-fixture | match |
| zen_drag_and_drop_handle_window_drag_enter_guard_in_window | zen_drag_and_drop_handle_window_drag_enter | hand-fixture | match |
| zen_drag_and_drop_handle_window_drag_enter_guard_not_moving | zen_drag_and_drop_handle_window_drag_enter | hand-fixture | match |
| zen_drag_and_drop_handle_window_drag_enter_pass_no_extras | zen_drag_and_drop_handle_window_drag_enter | hand-fixture | match |
| zen_drag_and_drop_handle_window_drag_enter_pass_three_extras | zen_drag_and_drop_handle_window_drag_enter | hand-fixture | match |
| zen_drag_and_drop_is_essentials_promo_absent_short_circuit | zen_drag_and_drop_is_essentials_promo | hand-fixture | match |
| zen_drag_and_drop_is_essentials_promo_lowercase_matches | zen_drag_and_drop_is_essentials_promo | hand-fixture | match |
| zen_drag_and_drop_is_essentials_promo_mixed_case | zen_drag_and_drop_is_essentials_promo | hand-fixture | match |
| zen_drag_and_drop_is_essentials_promo_near_miss_underscore | zen_drag_and_drop_is_essentials_promo | hand-fixture | match |
| zen_drag_and_drop_is_moving_tab_answer_false | zen_drag_and_drop_is_moving_tab | hand-fixture | match |
| zen_drag_and_drop_is_moving_tab_answer_true | zen_drag_and_drop_is_moving_tab | hand-fixture | match |
| zen_drag_and_drop_is_tab_group_label_answer_false | zen_drag_and_drop_is_tab_group_label | hand-fixture | match |
| zen_drag_and_drop_is_tab_group_label_answer_true | zen_drag_and_drop_is_tab_group_label | hand-fixture | match |
| zen_drag_and_drop_is_tab_group_label_handle_zero | zen_drag_and_drop_is_tab_group_label | hand-fixture | match |
| zen_drag_and_drop_is_tab_tab_handle | zen_drag_and_drop_is_tab | hand-fixture | match |
| zen_drag_and_drop_is_tab_zero_handle | zen_drag_and_drop_is_tab | hand-fixture | match |
| zen_drag_and_drop_land_drag_image_empty_elements | zen_drag_and_drop_land_drag_image | hand-fixture | match |
| zen_drag_and_drop_land_drag_image_motion_ok | zen_drag_and_drop_land_drag_image | hand-fixture | match |
| zen_drag_and_drop_land_drag_image_reduce_motion | zen_drag_and_drop_land_drag_image | hand-fixture | match |
| zen_drag_and_drop_make_drag_image_non_essential_early_guard | zen_drag_and_drop_make_drag_image_non_essential | hand-fixture | match |
| zen_drag_and_drop_make_drag_image_non_essential_essential_source_truncation | zen_drag_and_drop_make_drag_image_non_essential | hand-fixture | match |
| zen_drag_and_drop_make_drag_image_non_essential_normal_clones | zen_drag_and_drop_make_drag_image_non_essential | hand-fixture | match |
| zen_drag_and_drop_make_drag_image_non_essential_zero_size_empty | zen_drag_and_drop_make_drag_image_non_essential | hand-fixture | match |
| zen_drag_and_drop_move_together_selected_tabs_empty_override | zen_drag_and_drop_move_together_selected_tabs | hand-fixture | match |
| zen_drag_and_drop_place_of_i32_extremes | zen_drag_and_drop_place_of | hand-fixture | match |
| zen_drag_and_drop_place_of_negative | zen_drag_and_drop_place_of | hand-fixture | match |
| zen_drag_and_drop_place_of_positive | zen_drag_and_drop_place_of | hand-fixture | match |
| zen_drag_and_drop_split_drop_ready_can_drop_false | zen_drag_and_drop_split_drop_ready | hand-fixture | match |
| zen_drag_and_drop_split_drop_ready_can_drop_true | zen_drag_and_drop_split_drop_ready | hand-fixture | match |
| zen_folder_active_groups_chain_pair | zen_folder_active_groups | hand-fixture | match |
| zen_folder_active_groups_chain_partial | zen_folder_active_groups | hand-fixture | match |
| zen_folder_active_groups_dangling_parent | zen_folder_active_groups | hand-fixture | match |
| zen_folder_active_groups_deep_chain | zen_folder_active_groups | hand-fixture | match |
| zen_folder_active_groups_self_active | zen_folder_active_groups | hand-fixture | match |
| zen_folder_active_groups_self_inactive | zen_folder_active_groups | hand-fixture | match |
| zen_folder_add_tabs_all_inside | zen_folder_add_tabs | hand-fixture | match |
| zen_folder_add_tabs_groupless_collapsed | zen_folder_add_tabs | hand-fixture | match |
| zen_folder_add_tabs_not_live | zen_folder_add_tabs | hand-fixture | match |
| zen_folder_add_tabs_outside_activated | zen_folder_add_tabs | hand-fixture | match |
| zen_folder_add_tabs_session_restoring | zen_folder_add_tabs | hand-fixture | match |
| zen_folder_all_items_all_kept | zen_folder_all_items | hand-fixture | match |
| zen_folder_all_items_both_dropped | zen_folder_all_items | hand-fixture | match |
| zen_folder_all_items_empty | zen_folder_all_items | hand-fixture | match |
| zen_folder_all_items_recursive_flat | zen_folder_all_items_recursive | hand-fixture | match |
| zen_folder_all_items_recursive_folder_empty | zen_folder_all_items_recursive | hand-fixture | match |
| zen_folder_all_items_recursive_mixed_order | zen_folder_all_items_recursive | hand-fixture | match |
| zen_folder_all_items_recursive_nested | zen_folder_all_items_recursive | hand-fixture | match |
| zen_folder_all_items_recursive_single_folder | zen_folder_all_items_recursive | hand-fixture | match |
| zen_folder_all_items_separator_dropped | zen_folder_all_items | hand-fixture | match |
| zen_folder_all_items_start_dropped | zen_folder_all_items | hand-fixture | match |
| zen_folder_child_active_groups_empty_answer | zen_folder_child_active_groups | hand-fixture | match |
| zen_folder_child_active_groups_folder_tag | zen_folder_child_active_groups | hand-fixture | match |
| zen_folder_child_active_groups_pins_tag | zen_folder_child_active_groups | hand-fixture | match |
| zen_folder_connected_callback_early_beats_collapsed | zen_folder_connected_callback | hand-fixture | match |
| zen_folder_connected_callback_early_return | zen_folder_connected_callback | hand-fixture | match |
| zen_folder_connected_callback_full_collapsed | zen_folder_connected_callback | hand-fixture | match |
| zen_folder_connected_callback_full_no_parent | zen_folder_connected_callback | hand-fixture | match |
| zen_folder_connected_callback_full_uncollapsed | zen_folder_connected_callback | hand-fixture | match |
| zen_folder_create_subfolder_deep_chain | zen_folder_create_subfolder | hand-fixture | match |
| zen_folder_create_subfolder_root_chain | zen_folder_create_subfolder | hand-fixture | match |
| zen_folder_create_subfolder_testing | zen_folder_create_subfolder | hand-fixture | match |
| zen_folder_create_subfolder_zero | zen_folder_create_subfolder | hand-fixture | match |
| zen_folder_group_found | zen_folder_group | hand-fixture | match |
| zen_folder_group_missing_grandparent | zen_folder_group | hand-fixture | match |
| zen_folder_group_missing_parent | zen_folder_group | hand-fixture | match |
| zen_folder_group_not_tab_group | zen_folder_group | hand-fixture | match |
| zen_folder_icon_found | zen_folder_icon | hand-fixture | match |
| zen_folder_icon_missing | zen_folder_icon | hand-fixture | match |
| zen_folder_icon_url_empty_href | zen_folder_icon_url | hand-fixture | match |
| zen_folder_icon_url_href | zen_folder_icon_url | hand-fixture | match |
| zen_folder_icon_url_no_image | zen_folder_icon_url | hand-fixture | match |
| zen_folder_icon_url_null_attribute | zen_folder_icon_url | hand-fixture | match |
| zen_folder_icon_zero_identity | zen_folder_icon | hand-fixture | match |
| zen_folder_is_zen_folder_extreme_identity | zen_folder_is_zen_folder | hand-fixture | match |
| zen_folder_is_zen_folder_mid_domain | zen_folder_is_zen_folder | hand-fixture | match |
| zen_folder_is_zen_folder_zero_identity | zen_folder_is_zen_folder | hand-fixture | match |
| zen_folder_on_click_mismatch_super | zen_folder_on_click | hand-fixture | match |
| zen_folder_on_click_reset_button_live_folder | zen_folder_on_click | hand-fixture | match |
| zen_folder_on_click_reset_button_unload | zen_folder_on_click | hand-fixture | match |
| zen_folder_pinned_flag_false | zen_folder_pinned | hand-fixture | match |
| zen_folder_pinned_flag_true | zen_folder_pinned | hand-fixture | match |
| zen_folder_pinned_set_ignored_false | zen_folder_set_pinned | hand-fixture | match |
| zen_folder_pinned_set_ignored_true | zen_folder_set_pinned | hand-fixture | match |
| zen_folder_rename_sidebar_collapsed | zen_folder_rename | hand-fixture | match |
| zen_folder_rename_sidebar_expanded | zen_folder_rename | hand-fixture | match |
| zen_folder_rename_zero_label | zen_folder_rename | hand-fixture | match |
| zen_folder_reset_button_absent | zen_folder_reset_button | hand-fixture | match |
| zen_folder_reset_button_found | zen_folder_reset_button | hand-fixture | match |
| zen_folder_reset_button_no_parent | zen_folder_reset_button | hand-fixture | match |
| zen_folder_root_most_collapsed_inner_outer_gap | zen_folder_root_most_collapsed_folder | hand-fixture | match |
| zen_folder_root_most_collapsed_last_in_chain | zen_folder_root_most_collapsed_folder | hand-fixture | match |
| zen_folder_root_most_collapsed_middle_gap | zen_folder_root_most_collapsed_folder | hand-fixture | match |
| zen_folder_root_most_collapsed_none | zen_folder_root_most_collapsed_folder | hand-fixture | match |
| zen_folder_root_most_collapsed_outermost_three | zen_folder_root_most_collapsed_folder | hand-fixture | match |
| zen_folder_root_most_collapsed_receiver | zen_folder_root_most_collapsed_folder | hand-fixture | match |
| zen_folder_root_most_collapsed_two_chain | zen_folder_root_most_collapsed_folder | hand-fixture | match |
| zen_folder_unload_all_active_tabs_default_empty | zen_folder_unload_all_active_tabs | hand-fixture | match |
| zen_folder_unload_all_active_tabs_no_close_true | zen_folder_unload_all_active_tabs | hand-fixture | match |
| zen_folder_unload_all_tabs_forwards | zen_folder_unload_all_tabs | hand-fixture | match |
| zen_folder_unload_all_tabs_zero_event | zen_folder_unload_all_tabs | hand-fixture | match |
| zen_folder_unpack_tabs_empty | zen_folder_unpack_tabs | hand-fixture | match |
| zen_folder_unpack_tabs_mixed | zen_folder_unpack_tabs | hand-fixture | match |
| zen_folder_unpack_tabs_split_view_maps | zen_folder_unpack_tabs | hand-fixture | match |
| zen_folder_unpack_tabs_start_dropped | zen_folder_unpack_tabs | hand-fixture | match |
| zen_folder_unpack_tabs_typeerror_prefix | zen_folder_unpack_tabs | hand-fixture | match |
| zen_kbs_add_keys_duplicate_ids_carrier | zen_kbs_add_keys | hand-fixture | match |
| zen_kbs_add_keys_empty | zen_kbs_add_keys | hand-fixture | match |
| zen_kbs_add_keys_keys_only | zen_kbs_add_keys | hand-fixture | match |
| zen_kbs_add_keys_merge | zen_kbs_add_keys | hand-fixture | match |
| zen_kbs_add_keys_zen_only | zen_kbs_add_keys | hand-fixture | match |
| zen_kbs_apply_default_conflicts_all_present | zen_kbs_apply_default_conflicts | hand-fixture | match |
| zen_kbs_apply_default_conflicts_attribute_dashes | zen_kbs_apply_default_conflicts | hand-fixture | match |
| zen_kbs_apply_default_conflicts_missing_skipped | zen_kbs_apply_default_conflicts | hand-fixture | match |
| zen_kbs_binding_from_all_absent | zen_kbs_binding_from | hand-fixture | match |
| zen_kbs_binding_from_attributes_empty_string | zen_kbs_binding_from_attributes | hand-fixture | match |
| zen_kbs_binding_from_attributes_null_modifiers | zen_kbs_binding_from_attributes | hand-fixture | match |
| zen_kbs_binding_from_attributes_split_comma | zen_kbs_binding_from_attributes | hand-fixture | match |
| zen_kbs_binding_from_empty_keycode_falls_through | zen_kbs_binding_from | hand-fixture | match |
| zen_kbs_binding_from_keycode_swallows_key | zen_kbs_binding_from | hand-fixture | match |
| zen_kbs_binding_from_legacy_absent_modifiers | zen_kbs_binding_from_legacy | hand-fixture | match |
| zen_kbs_binding_from_legacy_filter_truthiness | zen_kbs_binding_from_legacy | hand-fixture | match |
| zen_kbs_binding_from_legacy_raw_precedence | zen_kbs_binding_from_legacy | hand-fixture | match |
| zen_kbs_binding_from_uppercase | zen_kbs_binding_from | hand-fixture | match |
| zen_kbs_conflicts_enabled_false | zen_kbs_conflicts_enabled | hand-fixture | match |
| zen_kbs_conflicts_enabled_true | zen_kbs_conflicts_enabled | hand-fixture | match |
| zen_kbs_default_binding_of_key_present_gate | zen_kbs_default_binding_of | hand-fixture | match |
| zen_kbs_default_binding_of_last_wins | zen_kbs_default_binding_of | hand-fixture | match |
| zen_kbs_default_binding_of_modifiers_read_last | zen_kbs_default_binding_of | hand-fixture | match |
| zen_kbs_default_binding_of_space_truthy | zen_kbs_default_binding_of | hand-fixture | match |
| zen_kbs_default_binding_of_throw_continues | zen_kbs_default_binding_of | hand-fixture | match |
| zen_kbs_get_conflict_member_verbatim | zen_kbs_get_conflict | hand-fixture | match |
| zen_kbs_get_conflict_null_absent_ask | zen_kbs_get_conflict | hand-fixture | match |
| zen_kbs_get_conflict_stored_zen_absent | zen_kbs_get_conflict | hand-fixture | match |
| zen_kbs_get_conflict_unknown_fallback | zen_kbs_get_conflict | hand-fixture | match |
| zen_kbs_get_default_conflict_absent_ask | zen_kbs_get_default_conflict | hand-fixture | match |
| zen_kbs_get_default_conflict_website_id | zen_kbs_get_default_conflict | hand-fixture | match |
| zen_kbs_get_default_conflict_zen_id | zen_kbs_get_default_conflict | hand-fixture | match |
| zen_kbs_get_shortcut_null | zen_kbs_get_shortcut | hand-fixture | match |
| zen_kbs_get_shortcut_one_call | zen_kbs_get_shortcut | hand-fixture | match |
| zen_kbs_get_shortcut_verbatim | zen_kbs_get_shortcut | hand-fixture | match |
| zen_kbs_legacy_file_path_happy | zen_kbs_legacy_file_path | hand-fixture | match |
| zen_kbs_legacy_file_path_seam_verbatim | zen_kbs_legacy_file_path | hand-fixture | match |
| zen_kbs_normalize_modifiers_linux_fold | zen_kbs_normalize_modifiers | hand-fixture | match |
| zen_kbs_normalize_modifiers_mac_ctrl | zen_kbs_normalize_modifiers | hand-fixture | match |
| zen_kbs_normalize_modifiers_meta_linux | zen_kbs_normalize_modifiers | hand-fixture | match |
| zen_kbs_normalize_modifiers_meta_mac | zen_kbs_normalize_modifiers | hand-fixture | match |
| zen_kbs_normalize_modifiers_meta_win_drop | zen_kbs_normalize_modifiers | hand-fixture | match |
| zen_kbs_normalize_modifiers_trim_sort_dedup | zen_kbs_normalize_modifiers | hand-fixture | match |
| zen_kbs_normalize_modifiers_unknown_empty | zen_kbs_normalize_modifiers | hand-fixture | match |
| zen_kbs_same_binding_identical | zen_kbs_same_binding | hand-fixture | match |
| zen_kbs_same_binding_modifiers_differ | zen_kbs_same_binding | hand-fixture | match |
| zen_kbs_same_binding_null_empty_key | zen_kbs_same_binding | hand-fixture | match |
| zen_kbs_set_conflict_ask_absent_null | zen_kbs_set_conflict | hand-fixture | match |
| zen_kbs_set_conflict_equal_default_null | zen_kbs_set_conflict | hand-fixture | match |
| zen_kbs_set_conflict_unknown_throw | zen_kbs_set_conflict | hand-fixture | match |
| zen_kbs_set_conflict_valid_set | zen_kbs_set_conflict | hand-fixture | match |
| zen_library_active_section_hit | zen_library_active_section | hand-fixture | match |
| zen_library_active_section_miss | zen_library_active_section | hand-fixture | match |
| zen_library_active_tab_downloads | zen_library_active_tab | hand-fixture | match |
| zen_library_active_tab_empty | zen_library_active_tab | hand-fixture | match |
| zen_library_animate_to_one | zen_library_animate | hand-fixture | match |
| zen_library_animate_to_zero | zen_library_animate | hand-fixture | match |
| zen_library_close_fires | zen_library_close | hand-fixture | match |
| zen_library_close_null | zen_library_close | hand-fixture | match |
| zen_library_close_zero_handle | zen_library_close | hand-fixture | match |
| zen_library_covers_window_buttons_not_styled_left | zen_library_covers_window_buttons | hand-fixture | match |
| zen_library_covers_window_buttons_not_styled_right | zen_library_covers_window_buttons | hand-fixture | match |
| zen_library_covers_window_buttons_styled_left | zen_library_covers_window_buttons | hand-fixture | match |
| zen_library_covers_window_buttons_styled_right_compact | zen_library_covers_window_buttons | hand-fixture | match |
| zen_library_covers_window_buttons_styled_right_not_compact | zen_library_covers_window_buttons | hand-fixture | match |
| zen_library_create_render_root_custom | zen_library_create_render_root | hand-fixture | match |
| zen_library_create_render_root_default | zen_library_create_render_root | hand-fixture | match |
| zen_library_first_updated_with_super | zen_library_first_updated | hand-fixture | match |
| zen_library_first_updated_without_super | zen_library_first_updated | hand-fixture | match |
| zen_library_focus_updates_then_tells | zen_library_focus_active_section | hand-fixture | match |
| zen_library_has_adopted_buttons_false | zen_library_has_adopted_buttons | hand-fixture | match |
| zen_library_has_adopted_buttons_true | zen_library_has_adopted_buttons | hand-fixture | match |
| zen_library_hidden_tabs_dedup | zen_library_hidden_tabs | hand-fixture | match |
| zen_library_hidden_tabs_empty | zen_library_hidden_tabs | hand-fixture | match |
| zen_library_hidden_tabs_plain | zen_library_hidden_tabs | hand-fixture | match |
| zen_library_hidden_tabs_trim_filter | zen_library_hidden_tabs | hand-fixture | match |
| zen_library_is_compact_mode_hide_tabbar | zen_library_is_compact_mode | hand-fixture | match |
| zen_library_is_compact_mode_no_preference | zen_library_is_compact_mode | hand-fixture | match |
| zen_library_is_compact_mode_none | zen_library_is_compact_mode | hand-fixture | match |
| zen_library_is_compact_mode_single_toolbar | zen_library_is_compact_mode | hand-fixture | match |
| zen_library_is_hidden_hide | zen_library_is_hidden | hand-fixture | match |
| zen_library_is_hidden_show | zen_library_is_hidden | hand-fixture | match |
| zen_library_is_library_open_absent | zen_library_is_library_open | hand-fixture | match |
| zen_library_is_library_open_false | zen_library_is_library_open | hand-fixture | match |
| zen_library_is_library_open_true | zen_library_is_library_open | hand-fixture | match |
| zen_library_is_library_slightly_open_above | zen_library_is_library_slightly_open | hand-fixture | match |
| zen_library_is_library_slightly_open_absent | zen_library_is_library_slightly_open | hand-fixture | match |
| zen_library_is_library_slightly_open_threshold | zen_library_is_library_slightly_open | hand-fixture | match |
| zen_library_is_library_slightly_open_zero | zen_library_is_library_slightly_open | hand-fixture | match |
| zen_library_keep_open_success | zen_library_keep_open_while | hand-fixture | match |
| zen_library_keep_open_throw | zen_library_keep_open_while | hand-fixture | match |
| zen_library_library_on_right_absent | zen_library_library_on_right | hand-fixture | match |
| zen_library_library_on_right_present | zen_library_library_on_right | hand-fixture | match |
| zen_library_library_progress_absent | zen_library_library_progress | hand-fixture | match |
| zen_library_library_progress_present | zen_library_library_progress | hand-fixture | match |
| zen_library_on_tab_open_closed | zen_library_on_tab_open | hand-fixture | match |
| zen_library_on_tab_open_fires | zen_library_on_tab_open | hand-fixture | match |
| zen_library_on_tab_open_keeping_open | zen_library_on_tab_open | hand-fixture | match |
| zen_library_open_progress_half | zen_library_open_progress | hand-fixture | match |
| zen_library_open_progress_zero | zen_library_open_progress | hand-fixture | match |
| zen_library_rail_sections_all_hidden | zen_library_rail_sections | hand-fixture | match |
| zen_library_rail_sections_customizing | zen_library_rail_sections | hand-fixture | match |
| zen_library_rail_sections_empty | zen_library_rail_sections | hand-fixture | match |
| zen_library_rail_sections_filter | zen_library_rail_sections | hand-fixture | match |
| zen_library_ready_swipe_absent_mismatch | zen_library_ready_swipe | hand-fixture | match |
| zen_library_ready_swipe_disabled | zen_library_ready_swipe | hand-fixture | match |
| zen_library_ready_swipe_left_match | zen_library_ready_swipe | hand-fixture | match |
| zen_library_ready_swipe_right_empty_quirk | zen_library_ready_swipe | hand-fixture | match |
| zen_library_ready_swipe_right_match | zen_library_ready_swipe | hand-fixture | match |
| zen_library_ready_swipe_right_mismatch | zen_library_ready_swipe | hand-fixture | match |
| zen_library_swipe_end_fires | zen_library_swipe_animation_end | hand-fixture | match |
| zen_library_swipe_end_zero_handle | zen_library_swipe_animation_end | hand-fixture | match |
| zen_library_toggle_customizing_no_button | zen_library_toggle_customizing | hand-fixture | match |
| zen_library_toggle_customizing_off_button | zen_library_toggle_customizing | hand-fixture | match |
| zen_library_toggle_customizing_on_button | zen_library_toggle_customizing | hand-fixture | match |
| zen_live_folders_adopt_synced_folder_gate_early_return | zen_live_folders_adopt_synced_folder | hand-fixture | match |
| zen_live_folders_adopt_synced_folder_happy_defaults | zen_live_folders_adopt_synced_folder | hand-fixture | match |
| zen_live_folders_adopt_synced_folder_id_verbatim | zen_live_folders_adopt_synced_folder | hand-fixture | match |
| zen_live_folders_adopt_synced_folder_registry_missing | zen_live_folders_adopt_synced_folder | hand-fixture | match |
| zen_live_folders_adopt_synced_folder_state_none | zen_live_folders_adopt_synced_folder | hand-fixture | match |
| zen_live_folders_apply_default_state_values_empty_state | zen_live_folders_apply_default_state_values | hand-fixture | match |
| zen_live_folders_apply_default_state_values_options_empty_truthy | zen_live_folders_apply_default_state_values | hand-fixture | match |
| zen_live_folders_apply_default_state_values_truthy_kept | zen_live_folders_apply_default_state_values | hand-fixture | match |
| zen_live_folders_apply_default_state_values_zero_interval_replaced | zen_live_folders_apply_default_state_values | hand-fixture | match |
| zen_live_folders_delete_folder_false_skips_folder_legs | zen_live_folders_delete_folder | hand-fixture | match |
| zen_live_folders_delete_folder_folder_none_skips_delete | zen_live_folders_delete_folder | hand-fixture | match |
| zen_live_folders_delete_folder_happy_path | zen_live_folders_delete_folder | hand-fixture | match |
| zen_live_folders_delete_folder_missing_id_silent | zen_live_folders_delete_folder | hand-fixture | match |
| zen_live_folders_delete_folder_prefix_exact | zen_live_folders_delete_folder | hand-fixture | match |
| zen_live_folders_get_folder_hit | zen_live_folders_get_folder | hand-fixture | match |
| zen_live_folders_get_folder_miss_separator | zen_live_folders_get_folder | hand-fixture | match |
| zen_live_folders_get_folder_raw_key_hit | zen_live_folders_get_folder | hand-fixture | match |
| zen_live_folders_get_syncable_folder_data_absent | zen_live_folders_get_syncable_folder_data | hand-fixture | match |
| zen_live_folders_get_syncable_folder_data_found | zen_live_folders_get_syncable_folder_data | hand-fixture | match |
| zen_live_folders_get_syncable_folder_data_seam_none | zen_live_folders_get_syncable_folder_data | hand-fixture | match |
| zen_live_folders_handle_event_click | zen_live_folders_handle_event | hand-fixture | match |
| zen_live_folders_handle_event_command | zen_live_folders_handle_event | hand-fixture | match |
| zen_live_folders_handle_event_tab_group_removed | zen_live_folders_handle_event | hand-fixture | match |
| zen_live_folders_handle_event_tab_ungrouped | zen_live_folders_handle_event | hand-fixture | match |
| zen_live_folders_handle_event_unknown_silent | zen_live_folders_handle_event | hand-fixture | match |
| zen_live_folders_make_composite_id_empty_parts | zen_live_folders_make_composite_id | hand-fixture | match |
| zen_live_folders_make_composite_id_join_colon | zen_live_folders_make_composite_id | hand-fixture | match |
| zen_live_folders_make_composite_id_non_injective | zen_live_folders_make_composite_id | hand-fixture | match |
| zen_live_folders_observe_unknown_topic_silent | zen_live_folders_observe | hand-fixture | match |
| zen_live_folders_observe_wake_multi_sorted | zen_live_folders_observe | hand-fixture | match |
| zen_live_folders_observe_wake_single | zen_live_folders_observe | hand-fixture | match |
| zen_live_folders_on_action_button_click_absent_attr | zen_live_folders_on_action_button_click | hand-fixture | match |
| zen_live_folders_on_action_button_click_found | zen_live_folders_on_action_button_click | hand-fixture | match |
| zen_live_folders_on_action_button_click_ghost_id | zen_live_folders_on_action_button_click | hand-fixture | match |
| zen_live_folders_on_action_button_click_l10n_null | zen_live_folders_on_action_button_click | hand-fixture | match |
| zen_live_folders_on_command_github_pull_requests | zen_live_folders_on_command | hand-fixture | match |
| zen_live_folders_on_command_null_l10n_silent | zen_live_folders_on_command | hand-fixture | match |
| zen_live_folders_on_command_rss | zen_live_folders_on_command | hand-fixture | match |
| zen_live_folders_on_command_unknown_target_silent | zen_live_folders_on_command | hand-fixture | match |
| zen_live_folders_on_tab_group_removed_empty_id | zen_live_folders_on_tab_group_removed | hand-fixture | match |
| zen_live_folders_on_tab_group_removed_false | zen_live_folders_on_tab_group_removed | hand-fixture | match |
| zen_live_folders_on_tab_group_removed_true | zen_live_folders_on_tab_group_removed | hand-fixture | match |
| zen_live_folders_read_state_from_disk_ctor_order_result | zen_live_folders_read_state_from_disk | hand-fixture | match |
| zen_live_folders_read_state_from_disk_empty_path_verbatim | zen_live_folders_read_state_from_disk | hand-fixture | match |
| zen_live_folders_save_state_empty_item_id_skip | zen_live_folders_save_state | hand-fixture | match |
| zen_live_folders_save_state_empty_map_writes | zen_live_folders_save_state | hand-fixture | match |
| zen_live_folders_save_state_folder_none_aborts | zen_live_folders_save_state | hand-fixture | match |
| zen_live_folders_save_state_happy_single | zen_live_folders_save_state | hand-fixture | match |
| zen_live_folders_save_state_multi_folder_sorted | zen_live_folders_save_state | hand-fixture | match |
| zen_live_folders_save_state_not_initialized | zen_live_folders_save_state | hand-fixture | match |
| zen_live_folders_store_path_join_recorded | zen_live_folders_store_path | hand-fixture | match |
| zen_live_folders_store_path_seam_result_verbatim | zen_live_folders_store_path | hand-fixture | match |
| zen_live_folders_write_state_to_disk_soon_false | zen_live_folders_write_state_to_disk | hand-fixture | match |
| zen_live_folders_write_state_to_disk_soon_true | zen_live_folders_write_state_to_disk | hand-fixture | match |
| zen_mods_compare_versions_empty_both | zen_mods_compare_versions | hand-fixture | match |
| zen_mods_compare_versions_empty_vs_zero | zen_mods_compare_versions | hand-fixture | match |
| zen_mods_compare_versions_equal | zen_mods_compare_versions | hand-fixture | match |
| zen_mods_compare_versions_first_difference_lose | zen_mods_compare_versions | hand-fixture | match |
| zen_mods_compare_versions_first_difference_wins | zen_mods_compare_versions | hand-fixture | match |
| zen_mods_compare_versions_greater | zen_mods_compare_versions | hand-fixture | match |
| zen_mods_compare_versions_less_at_last | zen_mods_compare_versions | hand-fixture | match |
| zen_mods_compare_versions_nan_equal | zen_mods_compare_versions | hand-fixture | match |
| zen_mods_compare_versions_nan_segment | zen_mods_compare_versions | hand-fixture | match |
| zen_mods_compare_versions_negative_segment | zen_mods_compare_versions | hand-fixture | match |
| zen_mods_compare_versions_numeric_not_lexicographic | zen_mods_compare_versions | hand-fixture | match |
| zen_mods_compare_versions_padding_greater | zen_mods_compare_versions | hand-fixture | match |
| zen_mods_compare_versions_padding_less | zen_mods_compare_versions | hand-fixture | match |
| zen_mods_compare_versions_padding_vs_zero_string | zen_mods_compare_versions | hand-fixture | match |
| zen_mods_compare_versions_trailing_dot | zen_mods_compare_versions | hand-fixture | match |
| zen_mods_compose_mod_api_url_case_preserved | zen_mods_compose_mod_api_url | hand-fixture | match |
| zen_mods_compose_mod_api_url_empty_id | zen_mods_compose_mod_api_url | hand-fixture | match |
| zen_mods_compose_mod_api_url_raw_ride | zen_mods_compose_mod_api_url | hand-fixture | match |
| zen_mods_compose_mod_api_url_simple | zen_mods_compose_mod_api_url | hand-fixture | match |
| zen_mods_disable_mod_alt | zen_mods_disable_mod | hand-fixture | match |
| zen_mods_disable_mod_basic | zen_mods_disable_mod | hand-fixture | match |
| zen_mods_disable_mod_empty_name | zen_mods_disable_mod | hand-fixture | match |
| zen_mods_enable_mod_alt | zen_mods_enable_mod | hand-fixture | match |
| zen_mods_enable_mod_basic | zen_mods_enable_mod | hand-fixture | match |
| zen_mods_enable_mod_empty_name | zen_mods_enable_mod | hand-fixture | match |
| zen_mods_get_stylesheet_path_for_mod_alt_folder | zen_mods_get_stylesheet_path_for_mod | hand-fixture | match |
| zen_mods_get_stylesheet_path_for_mod_basic | zen_mods_get_stylesheet_path_for_mod | hand-fixture | match |
| zen_mods_handle_disable_mods_delegates_once | zen_mods_handle_disable_mods | hand-fixture | match |
| zen_mods_is_mod_installed_null_mods | zen_mods_is_mod_installed | hand-fixture | match |
| zen_mods_is_mod_installed_present_absent | zen_mods_is_mod_installed | hand-fixture | match |
| zen_mods_is_mod_installed_present_truthy | zen_mods_is_mod_installed | hand-fixture | match |
| zen_mods_is_mod_installed_zero_handle | zen_mods_is_mod_installed | hand-fixture | match |
| zen_mods_mods_data_file_alt_profile | zen_mods_mods_data_file | hand-fixture | match |
| zen_mods_mods_data_file_basic | zen_mods_mods_data_file | hand-fixture | match |
| zen_mods_mods_root_path_alt_profile | zen_mods_mods_root_path | hand-fixture | match |
| zen_mods_mods_root_path_basic | zen_mods_mods_root_path | hand-fixture | match |
| zen_mods_sanitize_mod_name_all_whitespace | zen_mods_sanitize_mod_name | hand-fixture | match |
| zen_mods_sanitize_mod_name_basic | zen_mods_sanitize_mod_name | hand-fixture | match |
| zen_mods_sanitize_mod_name_digits_stripped | zen_mods_sanitize_mod_name | hand-fixture | match |
| zen_mods_sanitize_mod_name_empty | zen_mods_sanitize_mod_name | hand-fixture | match |
| zen_mods_sanitize_mod_name_hyphen_underscore | zen_mods_sanitize_mod_name | hand-fixture | match |
| zen_mods_sanitize_mod_name_mixed_tail | zen_mods_sanitize_mod_name | hand-fixture | match |
| zen_mods_sanitize_mod_name_none | zen_mods_sanitize_mod_name | hand-fixture | match |
| zen_mods_sanitize_mod_name_punctuation | zen_mods_sanitize_mod_name | hand-fixture | match |
| zen_mods_sanitize_mod_name_run_collapse | zen_mods_sanitize_mod_name | hand-fixture | match |
| zen_mods_style_sheet_path_alt_profile | zen_mods_style_sheet_path | hand-fixture | match |
| zen_mods_style_sheet_path_basic | zen_mods_style_sheet_path | hand-fixture | match |
| zen_mods_update_mods_falsy_arm | zen_mods_update_mods | hand-fixture | match |
| zen_mods_update_mods_truthy_arm | zen_mods_update_mods | hand-fixture | match |
| zen_mods_update_mods_zero_handle | zen_mods_update_mods | hand-fixture | match |
| zen_mods_update_pref_constant | zen_mods_update_pref | hand-fixture | match |
| zen_settings_build_mods_list_disabled_mod | zen_settings_build_mods_list | hand-fixture | match |
| zen_settings_build_mods_list_full_skeleton | zen_settings_build_mods_list | hand-fixture | match |
| zen_settings_build_mods_list_guard_do_not_rebuild | zen_settings_build_mods_list | hand-fixture | match |
| zen_settings_build_mods_list_guard_get_mods_err | zen_settings_build_mods_list | hand-fixture | match |
| zen_settings_build_mods_list_guard_mods_list_missing | zen_settings_build_mods_list | hand-fixture | match |
| zen_settings_build_mods_list_invalid_option_type | zen_settings_build_mods_list | hand-fixture | match |
| zen_settings_build_mods_list_unknown_pref_type | zen_settings_build_mods_list | hand-fixture | match |
| zen_settings_build_mods_list_with_checkbox_pref | zen_settings_build_mods_list | hand-fixture | match |
| zen_settings_build_mods_list_with_dropdown_pref | zen_settings_build_mods_list | hand-fixture | match |
| zen_settings_build_mods_list_with_string_pref | zen_settings_build_mods_list | hand-fixture | match |
| zen_settings_check_for_theme_updates_basic | zen_settings_check_for_theme_updates | hand-fixture | match |
| zen_settings_check_for_theme_updates_verbatim_event | zen_settings_check_for_theme_updates | hand-fixture | match |
| zen_settings_check_for_update_click_guard_false | zen_settings_check_for_update_click | hand-fixture | match |
| zen_settings_check_for_update_click_guard_true | zen_settings_check_for_update_click | hand-fixture | match |
| zen_settings_disable_mod_basic | zen_settings_disable_mod | hand-fixture | match |
| zen_settings_disable_mod_verbatim_id | zen_settings_disable_mod | hand-fixture | match |
| zen_settings_enable_mod_basic | zen_settings_enable_mod | hand-fixture | match |
| zen_settings_enable_mod_verbatim_id | zen_settings_enable_mod | hand-fixture | match |
| zen_settings_export_themes_guard_short_circuit | zen_settings_export_themes | hand-fixture | match |
| zen_settings_export_themes_happy | zen_settings_export_themes | hand-fixture | match |
| zen_settings_export_themes_write_err | zen_settings_export_themes | hand-fixture | match |
| zen_settings_import_themes_cancel_abort | zen_settings_import_themes | hand-fixture | match |
| zen_settings_import_themes_file_selected_err | zen_settings_import_themes | hand-fixture | match |
| zen_settings_import_themes_file_selected_ok | zen_settings_import_themes | hand-fixture | match |
| zen_settings_import_themes_timeout_abort | zen_settings_import_themes | hand-fixture | match |
| zen_settings_init_build_err_stops | zen_settings_init | hand-fixture | match |
| zen_settings_init_disable_all_disabled | zen_settings_init_disable_all | hand-fixture | match |
| zen_settings_init_disable_all_listener_fire | zen_settings_init_disable_all | hand-fixture | match |
| zen_settings_init_disable_all_not_disabled | zen_settings_init_disable_all | hand-fixture | match |
| zen_settings_init_full_skeleton | zen_settings_init | hand-fixture | match |
| zen_settings_init_guard_check_missing | zen_settings_init | hand-fixture | match |
| zen_settings_init_guard_latch | zen_settings_init | hand-fixture | match |
| zen_settings_init_import_export_both | zen_settings_init_import_export | hand-fixture | match |
| zen_settings_init_import_export_import_only | zen_settings_init_import_export | hand-fixture | match |
| zen_settings_mods_list_cache_hit | zen_settings_mods_list | hand-fixture | match |
| zen_settings_mods_list_miss_found | zen_settings_mods_list | hand-fixture | match |
| zen_settings_mods_list_miss_not_found | zen_settings_mods_list | hand-fixture | match |
| zen_settings_observe_delegates_once | zen_settings_observe | hand-fixture | match |
| zen_settings_promise_cancelled | zen_settings_promise | hand-fixture | match |
| zen_settings_promise_file_selected | zen_settings_promise | hand-fixture | match |
| zen_settings_promise_timeout_reached | zen_settings_promise | hand-fixture | match |
| zen_settings_remove_mod_basic | zen_settings_remove_mod | hand-fixture | match |
| zen_settings_remove_mod_verbatim_id | zen_settings_remove_mod | hand-fixture | match |
| zen_settings_trigger_build_update_without_rebuild_basic | zen_settings_trigger_build_update_without_rebuild | hand-fixture | match |
| zap_dissolve_animated_position_float | zap_dissolve_animated_position | hand-fixture | match |
| zap_dissolve_animated_position_mid | zap_dissolve_animated_position | hand-fixture | match |
| zap_dissolve_animated_position_t0 | zap_dissolve_animated_position | hand-fixture | match |
| zap_dissolve_animated_position_t1 | zap_dissolve_animated_position | hand-fixture | match |
| zap_dissolve_animated_position_zero_seed | zap_dissolve_animated_position | hand-fixture | match |
| zap_dissolve_bind_parameters_existing_buffer | zap_dissolve_bind_parameters | hand-fixture | match |
| zap_dissolve_bind_parameters_fractional | zap_dissolve_bind_parameters | hand-fixture | match |
| zap_dissolve_bind_parameters_typical | zap_dissolve_bind_parameters | hand-fixture | match |
| zap_dissolve_bind_parameters_zero_dimension | zap_dissolve_bind_parameters | hand-fixture | match |
| zap_dissolve_compile_shader_failure | zap_dissolve_compile_shader | hand-fixture | match |
| zap_dissolve_compile_shader_success_fragment | zap_dissolve_compile_shader | hand-fixture | match |
| zap_dissolve_compile_shader_success_vertex | zap_dissolve_compile_shader | hand-fixture | match |
| zap_dissolve_create_program_both_fail | zap_dissolve_create_program | hand-fixture | match |
| zap_dissolve_create_program_f_fail | zap_dissolve_create_program | hand-fixture | match |
| zap_dissolve_create_program_happy | zap_dissolve_create_program | hand-fixture | match |
| zap_dissolve_create_program_link_fail | zap_dissolve_create_program | hand-fixture | match |
| zap_dissolve_create_program_v_fail | zap_dissolve_create_program | hand-fixture | match |
| zap_dissolve_dissolve_guard_no_element | zap_dissolve_dissolve | hand-fixture | match |
| zap_dissolve_dissolve_guard_not_init | zap_dissolve_dissolve | hand-fixture | match |
| zap_dissolve_dissolve_guard_triggered | zap_dissolve_dissolve | hand-fixture | match |
| zap_dissolve_dissolve_happy | zap_dissolve_dissolve | hand-fixture | match |
| zap_dissolve_dissolve_negative_dimension | zap_dissolve_dissolve | hand-fixture | match |
| zap_dissolve_dissolve_zero_size | zap_dissolve_dissolve | hand-fixture | match |
| zap_dissolve_draw_boundary | zap_dissolve_draw | hand-fixture | match |
| zap_dissolve_draw_elapsed | zap_dissolve_draw | hand-fixture | match |
| zap_dissolve_draw_first_frame | zap_dissolve_draw | hand-fixture | match |
| zap_dissolve_draw_nan_elapsed | zap_dissolve_draw | hand-fixture | match |
| zap_dissolve_draw_negative_start | zap_dissolve_draw | hand-fixture | match |
| zap_dissolve_draw_over_duration | zap_dissolve_draw | hand-fixture | match |
| zap_dissolve_get_element_by_id_empty | zap_dissolve_get_element_by_id | hand-fixture | match |
| zap_dissolve_get_element_by_id_none | zap_dissolve_get_element_by_id | hand-fixture | match |
| zap_dissolve_get_element_by_id_typical | zap_dissolve_get_element_by_id | hand-fixture | match |
| zap_dissolve_get_element_by_id_zero | zap_dissolve_get_element_by_id | hand-fixture | match |
| zap_dissolve_get_image_data_small | zap_dissolve_get_image_data | hand-fixture | match |
| zap_dissolve_get_image_data_typical | zap_dissolve_get_image_data | hand-fixture | match |
| zap_dissolve_get_image_data_zero_dims | zap_dissolve_get_image_data | hand-fixture | match |
| zap_dissolve_hash1_negative | zap_dissolve_hash1 | hand-fixture | match |
| zap_dissolve_hash1_one | zap_dissolve_hash1 | hand-fixture | match |
| zap_dissolve_hash1_pi | zap_dissolve_hash1 | hand-fixture | match |
| zap_dissolve_hash1_zero | zap_dissolve_hash1 | hand-fixture | match |
| zap_dissolve_hash2_negative | zap_dissolve_hash2 | hand-fixture | match |
| zap_dissolve_hash2_origin | zap_dissolve_hash2 | hand-fixture | match |
| zap_dissolve_hash2_x_axis | zap_dissolve_hash2 | hand-fixture | match |
| zap_dissolve_hash2_y_axis | zap_dissolve_hash2 | hand-fixture | match |
| zap_dissolve_hash3_half_offset | zap_dissolve_hash3 | hand-fixture | match |
| zap_dissolve_hash3_hash2_agreement | zap_dissolve_hash3 | hand-fixture | match |
| zap_dissolve_hash3_negative_offset | zap_dissolve_hash3 | hand-fixture | match |
| zap_dissolve_hash3_zero_offset | zap_dissolve_hash3 | hand-fixture | match |
| zap_dissolve_initialize_elements_happy | zap_dissolve_initialize_elements | hand-fixture | match |
| zap_dissolve_initialize_elements_no_webgl | zap_dissolve_initialize_elements | hand-fixture | match |
| zap_dissolve_initialize_elements_program_null | zap_dissolve_initialize_elements | hand-fixture | match |
| zap_dissolve_initialize_elements_silent_match | zap_dissolve_initialize_elements | hand-fixture | match |
| zap_dissolve_initialize_fragment_forward | zap_dissolve_initialize | hand-fixture | match |
| zap_dissolve_initialize_guard | zap_dissolve_initialize | hand-fixture | match |
| zap_dissolve_initialize_happy | zap_dissolve_initialize | hand-fixture | match |
| zap_dissolve_mix1_float_dust | zap_dissolve_mix1 | hand-fixture | match |
| zap_dissolve_mix1_negative_t | zap_dissolve_mix1 | hand-fixture | match |
| zap_dissolve_mix1_over_t | zap_dissolve_mix1 | hand-fixture | match |
| zap_dissolve_mix1_t0 | zap_dissolve_mix1 | hand-fixture | match |
| zap_dissolve_mix1_t1 | zap_dissolve_mix1 | hand-fixture | match |
| zap_dissolve_mix1_typical | zap_dissolve_mix1 | hand-fixture | match |
| zap_dissolve_particle_pixel_pos_cols_clamp | zap_dissolve_particle_pixel_pos | hand-fixture | match |
| zap_dissolve_particle_pixel_pos_fractional_cols | zap_dissolve_particle_pixel_pos | hand-fixture | match |
| zap_dissolve_particle_pixel_pos_fractional_index | zap_dissolve_particle_pixel_pos | hand-fixture | match |
| zap_dissolve_particle_pixel_pos_index_zero | zap_dissolve_particle_pixel_pos | hand-fixture | match |
| zap_dissolve_particle_pixel_pos_negative_index | zap_dissolve_particle_pixel_pos | hand-fixture | match |
| zap_dissolve_particle_pixel_pos_typical | zap_dissolve_particle_pixel_pos | hand-fixture | match |
| zap_dissolve_request_draw_handle_flow | zap_dissolve_request_draw | hand-fixture | match |
| zap_dissolve_request_draw_typical | zap_dissolve_request_draw | hand-fixture | match |
| zap_dissolve_reset_for_next_run_full | zap_dissolve_reset_for_next_run | hand-fixture | match |
| zap_dissolve_reset_for_next_run_minimal | zap_dissolve_reset_for_next_run | hand-fixture | match |
| zap_dissolve_reset_for_next_run_no_gl | zap_dissolve_reset_for_next_run | hand-fixture | match |
| zap_dissolve_reset_for_next_run_partial | zap_dissolve_reset_for_next_run | hand-fixture | match |
| zap_dissolve_resize_height_mismatch | zap_dissolve_resize_canvas_to_client_size | hand-fixture | match |
| zap_dissolve_resize_no_webgl | zap_dissolve_resize_canvas_to_client_size | hand-fixture | match |
| zap_dissolve_resize_silent | zap_dissolve_resize_canvas_to_client_size | hand-fixture | match |
| zap_dissolve_resize_width_mismatch | zap_dissolve_resize_canvas_to_client_size | hand-fixture | match |
| zap_dissolve_rotate2_d_large | zap_dissolve_rotate2_d | hand-fixture | match |
| zap_dissolve_rotate2_d_negative | zap_dissolve_rotate2_d | hand-fixture | match |
| zap_dissolve_rotate2_d_pi | zap_dissolve_rotate2_d | hand-fixture | match |
| zap_dissolve_rotate2_d_pi_half | zap_dissolve_rotate2_d | hand-fixture | match |
| zap_dissolve_rotate2_d_zero | zap_dissolve_rotate2_d | hand-fixture | match |
| zap_dissolve_set_uniform1f_nan | zap_dissolve_set_uniform1f | hand-fixture | match |
| zap_dissolve_set_uniform1f_typical | zap_dissolve_set_uniform1f | hand-fixture | match |
| zap_dissolve_set_uniform1f_zero | zap_dissolve_set_uniform1f | hand-fixture | match |
| zap_dissolve_tear_down_full | zap_dissolve_tear_down | hand-fixture | match |
| zap_dissolve_tear_down_lose_none | zap_dissolve_tear_down | hand-fixture | match |
| zap_dissolve_tear_down_no_content | zap_dissolve_tear_down | hand-fixture | match |
| zap_dissolve_tear_down_no_gl_no_window | zap_dissolve_tear_down | hand-fixture | match |
| zap_dissolve_tear_down_remove_throws | zap_dissolve_tear_down | hand-fixture | match |
| zap_dissolve_to_ndc_float | zap_dissolve_to_ndc | hand-fixture | match |
| zap_dissolve_to_ndc_negative | zap_dissolve_to_ndc | hand-fixture | match |
| zap_dissolve_to_ndc_overflow | zap_dissolve_to_ndc | hand-fixture | match |
| zap_dissolve_to_ndc_top_left | zap_dissolve_to_ndc | hand-fixture | match |
| zap_dissolve_to_ndc_typical | zap_dissolve_to_ndc | hand-fixture | match |
| zap_bar_close_find_bar_full_chain | zap_bar_close_find_bar | hand-fixture | match |
| zap_bar_close_find_bar_init_false | zap_bar_close_find_bar | hand-fixture | match |
| zap_bar_close_find_bar_no_browser | zap_bar_close_find_bar | hand-fixture | match |
| zap_bar_close_find_bar_tab_null | zap_bar_close_find_bar | hand-fixture | match |
| zap_bar_on_hover_empty_selector | zap_bar_on_hover | hand-fixture | match |
| zap_bar_on_hover_index_minus_one | zap_bar_on_hover | hand-fixture | match |
| zap_bar_on_hover_typical | zap_bar_on_hover | hand-fixture | match |
| zap_bar_on_unhover_from_hovered | zap_bar_on_unhover | hand-fixture | match |
| zap_bar_on_unhover_from_sentinel | zap_bar_on_unhover | hand-fixture | match |
| zap_bar_render_empty_list | zap_bar_render | hand-fixture | match |
| zap_bar_render_extra_tooltips | zap_bar_render | hand-fixture | match |
| zap_bar_render_hovered_match | zap_bar_render | hand-fixture | match |
| zap_bar_render_hovered_out_of_range | zap_bar_render | hand-fixture | match |
| zap_bar_render_typical | zap_bar_render | hand-fixture | match |
| zap_bar_send_actor_null_data | zap_bar_send | hand-fixture | match |
| zap_bar_send_actor_payload | zap_bar_send | hand-fixture | match |
| zap_bar_send_no_actor | zap_bar_send | hand-fixture | match |
| zap_bar_send_throw_swallowed | zap_bar_send | hand-fixture | match |
| zap_bar_will_update_entries_changed_empty | zap_bar_will_update | hand-fixture | match |
| zap_bar_will_update_entries_changed_nonempty | zap_bar_will_update | hand-fixture | match |
| zap_bar_will_update_no_entries_change | zap_bar_will_update | hand-fixture | match |
| zap_overlay_cancel_zap_repeat | zap_overlay_cancel_zap | hand-fixture | match |
| zap_overlay_cancel_zap_typical | zap_overlay_cancel_zap | hand-fixture | match |
| zap_overlay_end_zap_preview_repeat | zap_overlay_end_zap_preview | hand-fixture | match |
| zap_overlay_end_zap_preview_typical | zap_overlay_end_zap_preview | hand-fixture | match |
| zap_overlay_get_next_dissolve_effect_capture_before_write | zap_overlay_get_next_dissolve_effect | hand-fixture | match |
| zap_overlay_get_next_dissolve_effect_ctor_path | zap_overlay_get_next_dissolve_effect | hand-fixture | match |
| zap_overlay_get_next_dissolve_effect_no_ctor | zap_overlay_get_next_dissolve_effect | hand-fixture | match |
| zap_overlay_get_next_dissolve_effect_wrap_boundary | zap_overlay_get_next_dissolve_effect | hand-fixture | match |
| zap_overlay_handle_event_dispatch_no_prevent | zap_overlay_handle_event | hand-fixture | match |
| zap_overlay_handle_event_dispatch_prevent | zap_overlay_handle_event | hand-fixture | match |
| zap_overlay_handle_event_no_component | zap_overlay_handle_event | hand-fixture | match |
| zap_overlay_handle_select_component_select_empty_selector | zap_overlay_handle_select_component_select | hand-fixture | match |
| zap_overlay_handle_select_component_select_focus_mode | zap_overlay_handle_select_component_select | hand-fixture | match |
| zap_overlay_handle_select_component_select_typical | zap_overlay_handle_select_component_select | hand-fixture | match |
| zap_overlay_initialize_full_path | zap_overlay_initialize | hand-fixture | match |
| zap_overlay_initialize_guard | zap_overlay_initialize | hand-fixture | match |
| zap_overlay_mode_default | zap_overlay_mode | hand-fixture | match |
| zap_overlay_mode_empty | zap_overlay_mode | hand-fixture | match |
| zap_overlay_mode_focus | zap_overlay_mode | hand-fixture | match |
| zap_overlay_on_zap_update_repeat | zap_overlay_on_zap_update | hand-fixture | match |
| zap_overlay_on_zap_update_typical | zap_overlay_on_zap_update | hand-fixture | match |
| zap_overlay_preview_zap_empty_selector | zap_overlay_preview_zap | hand-fixture | match |
| zap_overlay_preview_zap_initialized_empty_selection | zap_overlay_preview_zap | hand-fixture | match |
| zap_overlay_preview_zap_initialized_with_selection | zap_overlay_preview_zap | hand-fixture | match |
| zap_overlay_preview_zap_not_initialized | zap_overlay_preview_zap | hand-fixture | match |
| zap_overlay_tear_down_pool_five | zap_overlay_tear_down | hand-fixture | match |
| zap_overlay_tear_down_pool_one | zap_overlay_tear_down | hand-fixture | match |
| zap_overlay_tear_down_pool_three | zap_overlay_tear_down | hand-fixture | match |
| zap_overlay_tear_down_pool_zero | zap_overlay_tear_down | hand-fixture | match |
| zap_overlay_unzap_empty_selector | zap_overlay_unzap | hand-fixture | match |
| zap_overlay_unzap_second_selector | zap_overlay_unzap | hand-fixture | match |
| zap_overlay_unzap_typical | zap_overlay_unzap | hand-fixture | match |
| zap_overlay_update_zap_list_empty_list | zap_overlay_update_zap_list | hand-fixture | match |
| zap_overlay_update_zap_list_falsy_selector | zap_overlay_update_zap_list | hand-fixture | match |
| zap_overlay_update_zap_list_full_path | zap_overlay_update_zap_list | hand-fixture | match |
| zap_overlay_update_zap_list_not_initialized | zap_overlay_update_zap_list | hand-fixture | match |
| zap_overlay_update_zap_list_null_selectors | zap_overlay_update_zap_list | hand-fixture | match |
| zap_overlay_update_zap_list_throw_count_zero | zap_overlay_update_zap_list | hand-fixture | match |

summary: match 4635; divergence 0; unsupported 0; total 4635
