# Архив FINDINGS — заметки батчей B177-B201 (25 секций; ротация 2026-12-18 infra/registries-2; живой файл: B241+).
# Исходные строки в FINDINGS.md на момент ротации: B177:1998-2042; B178:2043-2096; B179:2097-2133; B180:2134-2183; B181:2184-2230; B182:2231-2305; B183:2306-2369; B184:2370-2418; B185:2419-2461; B186:2462-2512; B187:2513-2555; B188:2556-2601; B189:2602-2686; B190:2687-2781; B191:2782-2849; B192:2850-2914; B193:2915-2987; B194:2988-3054; B195:3055-3163; B196:3164-3225; B197:3226-3289; B198:3290-3343; B199:3344-3399; B200:3400-3456; B201:3457-3512.

## B177 (2026-12-17): downloads-семья Q1537+Q1540+Q1547 + citation-gap фикс Q1487 — 3 порта + 1 фикс / 6 файлов (ПЕРВЫЙ citation-gap фикс сутолоки: цитата добавлена в СУЩЕСТВУЮЮ бину)
- **Кластер**: downloads-section семья (ZenLibraryDownloadsSection.mjs) — onDownloadBatchStarting
  (:146 — total flip #inBatch), onDownloadChanged (:166 — один schedule-dispatch, без возврата),
  #file (:217 — FileUtils.File-конструктор, path VERBATIM; medium/complex — optional-chain-нет,
  seam-инъекция). + Q1487 (onDownloadBatchStarting@ZenLibraryWidget.sys.mjs:484 — порт СУЩЕСТВОВАЛ
  с early-batch (widget.rs:73), но строка висела NOT_STARTED). Scout-отсечено: onSearchChanged ×3
  (тела РАЗНЫЕ — requestUpdate vs #resetAndFetch — негомогенный кластер), ZenLibraryWidget
  #parse/handleEvent/onDownloadBatchEnded (empty-body).
- **Порты**: `on_download_batch_starting` (downloads.rs:233) — carrier DownloadsBatchState
  (секционный #inBatch — ОТДЕЛЬНЫЙ от widget-канон-носа; total flip D1, вход не мутируется);
  `on_download_changed` (downloads.rs:251) — &dyn Fn() шов (widget-прецедент), один dispatch,
  возврата НЕТ (undefined → ()); `file` (downloads.rs:292) — ГЕНЕРИК H (opaque handle — FFI-сторона,
  B172 прецедент), closure-injection FileUtils.File-конструктор (lazy ImportKeeper), path VERBATIM
  (D3: пустой/странные символы), ровно ОДНА конструкция на вызов, handle passes back; ведущий #
  СНЯТ (B171). #[must_use] на геттерах-возвратах.
- **Q1487 CITATION-GAP (ГЛАВНОЕ)**: диагноз — R3 micro-demotion без waiver: тест-бин цитировал
  ТОЛЬКО :526 (sibling-строка гейта `update` — off-by-one от Q1492 update@525, инертна) + bare
  «:484-486» БЕЗ basename (не цитата по CITE_RE). ФИКС: (1) формальная header-цитата
  «ZenLibraryWidget.sys.mjs:484» (own line, exact, no range) в существующий бин; (2) :526-ссылки →
  name-only ×2 (B175 citation-separation); (3) widget.rs док: устаревшее «queue Q1121»→«Q1487» и
  «queue Q1124»→«Q1490» (early-batch доки ссылались на СТАРУЮ нумерацию Q — Q1121 сейчас
  handleEvent@ZenFolders:313!, Q1124 = on_FolderUngrouped; док fileType «(Q1387,Q1482,Q1487)»
  тоже устарел — fileType = Q1550 NOW; вне скоупа, записано). Waiver сработал: тест цитит :484 +
  док порта цитит :484-486 → Q1487 флипнул.
- **АУДИТ**: ×3 byte-identical (md5 e0c259b1); DIFF — РОВНО 4 флипа (Q1487/Q1537/Q1540/Q1547),
  НОЛЬ побочных (Q1490/Q1492/Q1550 и семьи B174/B176 не тронуты). НАБЛЮДЕНИЕ: Q1487-атрибуция →
  downloads.rs:233 (аудит спарил ОБЕ одноимённые строки с downloads-портом; widget-порт + его
  :484-цитированный бин существуют НЕЗАВИСИМО — ложный DONE НЕТ: семантика обеих строк портирована
  и протестирована; миспэр — недоскональность эвристики, стабильна ×3, записано).
- **Процесс-инцидент**: первая запись Q1547-дока содержит НЕВЕРНЫЙ диапазон :166-168 (диапазон
  Q1540!) + блок «correction» — поймано ДО врат, исправлено на :217-219 (урок: верифицировать
  appended-цитаты сразу после heredoc).
- **Probe**: /tmp/opencode/b177_probe.js D1/D2/D3+P-L+P-T2 — PROBE_OK с первого запуска (чисто).
- **Tests**: +21 в 3 НОВЫХ бинах (689→692) ×7 каждый: batch-starting (flip/idempotent/untouched-
  input/reference/purity ×1000/interleaving/security-inert) + changed (one-dispatch/no-return/
  tracks-calls/reference/purity ×1000/interleaving/security-no-data) + file (verbatim-matrix/one-
  construction/passes-back/reference/purity ×1000/interleaving/security-immutable). Тест-сайд фикс:
  by-value carrier MOVE после вызова — сравнение невозможно → type-level immutability pin (by-value
  surface, no &mut — сам signature есть пин).
- **Queue**: DONE 734→**738**, NS 2479→**2475** (ровно +4/−4, ложный DONE=0); md5
  b2532387→e0c259b1; 3213 continuous.
- **cp**: 2655/**988**/**83**/**783**/**1860** (37.18%→**37.21%**) — Rust +1 (`file` — новое имя;
  on_download_batch_starting/on_download_changed дедуп через существующие widget-имена).
- **Бэкап**: pre_b177_20261217_1903 (7 файлов + RESTORE_HEAD 21878c0).

## B178 (2026-12-17): little-window xulStore-трио Q1771+Q1772+Q1773 — 3 порта / 4 файла (ПЕРВЫЙ nested-closure unit: очередь сканирует вложенную closure как ОТДЕЛЬНУЮ единицу)
- **Кластер**: трио из одного файла (ZenLittleWindow.sys.mjs) — get windowSize (:34-50 — пара
  (width,height) из xulStore с fallback 1200/800 и min 400/300), stored (:35-45 — ВЛОЖЕННАЯ
  closure-читалка — ОТДЕЛЬНАЯ строка очереди Q1772!, parseInt+finite-gate+clamp),
  rememberWindowSize (:56-68 — запись ОБЕИХ размерностей через String(Math.round), порядок
  width→height). Scout-отсечено: defineLazyGetter-пара Q1329/Q1330 (module-split + ambient
  Q0086 .d.ts мультипликативность — отложена на B179+), Q1048 _targetForDrop (multiplicity 2
  с Q1394 — citation-путь тяжелее), options ×3 (семья B175 ложных DONE — осторожность).
- **Дом**: chrome.rs — established home реальных портов этого файла (lib.rs struct несёт
  early-batch mocks — НЕ ТРОНУТЫ). Порты: `window_size` (chrome.rs:89) — пара (width,height),
  width FIRST (key-order), fallbacks/mins port-owned литералы, ДВА вызова `stored` (SINGLE
  SOURCE — structural sharing); `stored` (chrome.rs:117) — parseInt-эмуляция + finite-gate →
  parse-success модель; `remember_window_size` (chrome.rs:150) — &dyn Fn шов, порядок
  width→height, String(Math.round) half-up.
- **КВАРКИ (записаны, не исправлены)**: (1) `Number.isFinite` ВСЕГДА true для результата
  parseInt (конечное число или NaN — никогда ±Infinity) — gate редуцируется к parse-success,
  порт так и моделирует; (2) parseInt base-10 PREFIX-семантика воспроизведена (trim_start +
  знак + longest digit run — «42abc»→42, « 42 »→42, «+7»→7; «abc42»→NaN→fallback); (3)
  Math.round half-up АСИММЕТРИЧЕН (-2.5→-2, 42.5→43; -0.5→String(-0)="0"); (4) i64-домен:
  overflow → fallback vs JS float 1e20-магнитуды (пиксельная область не достигает);
  (5) String(1e21): Rust «1000000000000000000000» vs JS «1e+21» (пиксельная область — не
  достигает).
- **Порт-owned литералы**: STORE_URL «chrome://browser/» (AppConstants.BROWSER_CHROME_URL —
  Gecko-константа через IMPORT — значение port-owned, binding FFI-side, B173 прецедент) +
  STORE_ID «zen-little-window» (DASHED — P-T2: underscore-вариант адресирует ДРУГОЙ store) —
  ОДИН источник для ридера и райтера (B173 PREF_NAME-прецедент).
- **Хелперы**: `parse_int_10` (prefix-эмуляция) + `js_math_round` ((v+0.5).floor() — half-up).
- **MOCK-HAZARD (записано)**: ZenLittleWindow::remember_window_size impl-метод (lib.rs:40 —
  early-batch mock «// Mocked») — name-match-угроза для Q1773; атрибуция корректно разрешилась
  на chrome.rs:150 (citation+affinity победили mock) — mock НЕ тронут.
- **HRTB тест-урок (ГЛАВНОЕ для будущих батчей)**: три компиляторных барьера: (1) E0700 — host-функция
  с impl FnOnce-return, захватывающая Option<&str> — анонимный lifetime не в bounds; (2)
  «implementation of Fn is not general enough» — closure, ВЫЗЫВАЮЩИЙ 3-&str-метод со своими
  параметрами, — неуниверсальный вывод; (3) RefCell.clone() — НЕЗАВИСИМЫЙ слот (родственное
  B176-семейство) — записи уходили в слепую копию (6/7 провалов bin 3). ФИКС: Rc-разделяемое
  состояние + owned-захваты (Option<String>, Rc<RefCell<…>>) + явные аннотации параметров
  closure. Только тест-сайд; сигнатуры портов НЕ менялись.
- **АУДИТ**: ×3 byte-identical (md5 aa446fa1); DIFF — РОВНО 3 флипа (Q1771/Q1772/Q1773), НОЛЬ
  побочных (семьи B174/B176/B177 не тронуты); все 3 → chrome.rs ✓ (Q1771→:89, Q1772→:117,
  Q1773→:150).
- **Probe**: /tmp/opencode/b178_probe.js S1-S6/W1-W5/R1-R5+P-L+P-T2 — PROBE_OK с первого
  запуска (чисто; native parseInt/Math.round = reference-семантика).
- **Tests**: +21 в 3 НОВЫХ бинах (692→695) ×7 каждый: window_size (fallbacks/verbatim/clamp/
  independence+order/reference/purity ×1000/seam-args-recorded) + stored (verbatim/clamp-
  direction/fallbacks/prefix-quirk/reference/purity/name-as-data) + remember (two-writes+order/
  round-exact-literals/no-return/seam-literals/roundtrip-family/purity-idempotent/
  names-port-owned).
- **Queue**: DONE 738→**741**, NS 2475→**2472** (ровно +3/−3, ложный DONE=0); md5
  e0c259b1→aa446fa1; 3213 continuous.
- **cp**: 2655/**992**/**84**/**785**/**1858** (37.21%→**37.36%**) — Rust +4 (window_size/
  stored — новые pub-имена; remember_window_size уже в сете через impl-метод; +2 приватных
  хелпера).
- **Бэкап**: pre_b178_20261217_1918 (5 файлов + RESTORE_HEAD 8fb7287).

## B179 (2026-12-17): defineLazyGetter-пара Q1329+Q1330 — 2 порта / 5 файла (ВТОРОЙ module-split: canon-имя на ДВА модуля; ПЕРВЫЙ rc-захват-урок применён ПРОФИЛАКТИЧЕСКИ)
- **Кластер**: defineLazyGetter-пара из ZenLibrary.mjs — Q1329 «appContentWrapper» (:42-44) +
  Q1330 «toastContainer» (:46-48); medium×2, dom=yes. Оба юнита — РЕГИСТРАЦИЯ lazy-геттера:
  тело = `return document.getElementById(ID);` (size 3 = return+вызов+строка). Scout-отсечено:
  Q1048 _targetForDrop (multiplicity 2), options ×3 (семья B175), Q0925 _migrateV5
  (medium/complex сингл — кандидат B180+).
- **MODULE-SPLIT (ГЛАВНОЕ — ВТОРОЙ случай после B173/B175)**: оба юнита несут ОДНО canon-имя
  `defineLazyGetter` → Rust-имена ОБОИХ портов = `define_lazy_getter` → РАЗНЫЕ модули
  (lazy_getter_app_content.rs + lazy_getter_toast_container.rs); родительский уровень НЕ
  реэкспортирует (NOTE в mod.rs — B175-прецедент): full-path достижим, glob-коллизий нет
  (119 Δ0 эмпирически). Аудит name-match находит ОБА порта для обеих строк — citation
  (:42/:46 точные свои строки) + doc-claims (:42-44/:46-48 неперекрёстные диапазоны)
  разрешили атрибуцию корректно.
- **Порты**: `define_lazy_getter<E>` ×2 — ГЕНЕРИК E (opaque element — member surface DOM/FFI-
  стороны, B172/B177 прецедент); ID-литералы port-owned VERBATIM («zen-appcontent-wrapper»/
  «zen-toast-container» — P-T2 точные под давлением ×100); None = null-контракт
  getElementById (N1); identity pass-back (N2); ровно ОДИН seam-вызов на инвокацию (N3).
  REGISTERED-имена («appContentWrapper»/«toastContainer» — lazy-map KEY) + ONE-TIME
  caching = ChromeUtils FFI-side — RECORDED, не модельются (B173 Services-FFI прецедент).
  Консьюмеры (lazy.*.style.* :262/:266/:397/:398) — записаны.
- **Q0086 ambient** (lib.gecko.dom.d.ts:34834, size=-1 — исключённый класс): НЕ флипнул —
  аудит корректно игнорирует (ноль побочных эффектов подтверждён DIFF).
- **АУДИТ**: ×3 byte-identical (md5 eda83089); DIFF — РОВНО 2 флипа, НОЛЬ побочных;
  Q1329→lazy_getter_app_content.rs:32 ✓, Q1330→lazy_getter_toast_container.rs:32 ✓.
- **Probe**: /tmp/opencode/b179_probe.js L1-L3/N1-N3/P-L/P-T2 — PROBE_OK с первого запуска
  (чисто; native getElementById-модель).
- **Tests**: +14 в 2 НОВЫХ бинах (695→697) ×7 каждый (id-verbatim/missing-none/identity/
  one-seam-call/reference-fragment/purity ×1000/security-port-owned; toast-бин + distinctness
  ×2 full-path sibling). ТЕСТ-САЙД УРОК ПРИМЕНЁН ПРОФИЛАКТИЧЕСКИ: Cell::clone()/
  RefCell::clone() = НЕЗАВИСИМЫЙ слот (B176/B178 семейство) — записи ушли бы в слепую копию;
  ФИКС с самого начала: Rc-shared record (Rc<RefCell<String>>) — провалов ноль.
- **Queue**: DONE 741→**743**, NS 2472→**2470** (ровно +2/−2, ложный DONE=0); md5
  aa446fa1→eda83089; 3213 continuous.
- **cp**: 2655/**993**/**84**/**786**/**1857** (37.36%→**37.40%**) — Rust +1
  (define_lazy_getter — ОДНО имя на два модуля, дедуп).
- **Бэкап**: pre_b179_20261217_1924 (6 файлов + RESTORE_HEAD 50e3e9d).

## B180 (2026-12-17): migration-семья Q0922+Q0923+Q0924+Q0925 — 4 порта / 5 файла (easy-кластер 4 fn; TYPO-кварк воспроизведён ВЕРНОСТИБНО)
- **Кластер**: steps V2-V5 из ZenUIMigration.sys.mjs — :128 platform-gate (size 5) + :134
  accent-color-gate (9) + :144 spelling-fix (7) + :152 closed-callout-write (3). Полная семья
  Q0921-Q0929 (9 шагов): V1 (:93, size 34 — profileDir.clone/append файловые операции +
  console.warn + shouldRestart — medium, отложен), V6 (:156, 37 — async-диалог SessionStore
  promise + confirmEx — отложен), V7/V8/V9 (13/11/15 — кандидаты B181+). Имена _migrateV2..V5
  УНИКАЛЬНЫ (multiplicity 1) → Rust migrate_v2..v5 (leading-underscore DROPPED — B171/B173
  прецедент); коллизий нет (имена свободны — проверено grep).
- **Дом**: ui_migration.rs — established home (Q0774 clear_variables + Q0916 getter уже там;
  B173 module-split ui_migration_set.rs НЕ тронут). mod.rs НЕ менялся — V2-V5 не get/set-пара,
  реэкспорт не нужен (тесты full-path).
- **КВАРКИ (записаны, не исправлены)**: (1) V2 — EXACT case-sensitive сравнение платформ
  («Linux»/«LINUX»/«linux » FIRES — !== строгое); AppConstants.platform = bare chrome global
  (FFI-side, как Services — module-header наблюдение) → инъекция как data-параметр; (2) V3 —
  startsWith = PREFIX не равенство («systemAccent» FIRES; «xsystem»/«System» silent); ОДИН
  ключ читается И пишется (SINGLE SOURCE const ACCENT_COLOR_PREF — B178 STORE_URL прецедент);
  (3) V4 — TYPO «zen.theme.use-SYSYEM-colors» в ОРИГИНАЛЕ (read-адрес старой опечатки) —
  воспроизведён ВЕРНОСТИБНО (порт ЧИТАЕТ опечатанный адрес — recorded not fixed); UNCONDITIONAL
  write (missing-read default false → всё равно пишет false); порядок evaluation get→set
  (JS argument order = Rust argument order); (4) V5 — ПОЛНОСТЬЮ ЗАКРЫТ (нет data-параметра —
  инъекция не выразима).
- **Порты**: seam-сигнатуры по house-стилю (share::enabled / migration_version прецеденты):
  migrate_v2(platform: &str, set_int_pref: impl FnOnce(&str, i32)); migrate_v3(get_string_pref
  + set_string_pref); migrate_v4(get_bool_pref + set_bool_pref); migrate_v5(set_bool_pref).
  Все — NO return (JS undefined → ()). Литералы port-owned: «zen.theme.gradient-legacy-
  version»/0; «zen.theme.accent-color»/«AccentColor»; «zen.theme.use-sysyem-colors» (TYPO)/
  «zen.theme.use-system-colors»; «zen.site-data-panel.show-callout»/true.
- **АУДИТ**: ×3 byte-identical (md5 29c91ffe); DIFF — РОВНО 4 флипа, НОЛЬ побочных (V1/V6-V9
  не тронуты — family name-варианты не кросс-матчатся); атрибуция: все 4 → ui_migration.rs
  (:76/:104/:135/:161) ✓.
- **Probe**: /tmp/opencode/b180_probe.js G1-G3/S1-S4/T1-T3/C1-C2+P-L+P-T2 — PROBE_OK с
  первого запуска. УРОК P-L: V3-конвергенция — персистящая host-модель: после первого fire
  значение «AccentColor» не имеет префикса «system» → 1000 чтений + 1 запись (не 2000); сам
  порт stateless (шов инжектится на каждый вызов) — тест-пурита использует фикс-ответ.
- **Tests**: +28 в 4 НОВЫХ бинах (697→701) ×7 каждый: V2 (linux-silent/verbatim/case-quirk/
  reference-match/purity ×1000/seam-literals/security-platform-as-data) + V3 (fires/prefix-
  not-equality/silents/read-literals/reference-fragment/purity/security-write-value-port-
  owned) + V4 (true-writes/unconditional-false/typo-key+order/corrected-distinct/reference/
  purity/security-bool-surface) + V5 (one-write/literal-verbatim/no-return/reference/purity/
  family-distinct-fullpath/security-seam-only).
- **ТЕСТ-САЙД УРОКИ**: (1) host()-tuple-return с OWNED-захватами (Option<String>) — E0700 нет
  (B178 урок применён: owned не borrowed); (2) use-after-move в assert-сообщении (v.clone());
  (3) fragment-reference JOINER-баг («zen.theme»+«-»+«accent-color» → неверный ключ) — пойман
  sanity-assert'ом ДО сравнения — урок: fragment-референс обязан ассертить склейку.
- **Queue**: DONE 743→**747**, NS 2470→**2466** (ровно +4/−4, ложный DONE=0); md5
  eda83089→29c91ffe; 3213 continuous.
- **cp**: 2655/**997**/**84**/**790**/**1853** (37.40%→**37.55%**) — Rust +4 (все четыре
  новых pub-имена).
- **Бэкап**: pre_b180_20261217_1935 (6 файлов + RESTORE_HEAD 878d1a5).

## B181 (2026-12-17): migration-семья Q0927+Q0928+Q0929 — 3 порта / 5 файла (продолжение B180; FnOnce/Fn-урок + run-хелперы)
- **Кластер**: steps V7/V8/V9 из ZenUIMigration.sys.mjs — :194 macOS vibrancy-gate (size 13) +
  :208 gfx blocklist clear (11) + :220 glance migration (15). Продолжение семьи B180 (V2-V5):
  полная семья Q0921-Q0929 теперь — NOT_STARTED только V1 (:93, size 34 — profileDir файловые
  операции + console.warn + shouldRestart) и V6 (:156, size 37 — async-диалог SessionStore
  promise + l10n.formatMessages + confirmEx) — оба отложены (тяжёлый FFI/async). Имена
  _migrateV7..V9 УНИКАЛЬНЫ (multiplicity 1) → Rust migrate_v7..v9 (leading-underscore DROPPED
  — B171/B173 прецедент).
- **Дом**: ui_migration.rs (тот же established home, что B180; mod.rs без изменений).
- **КВАРКИ (записаны, не исправлены)**: (1) V7 — EXACT «macosx»-сравнение («Macosx»/«macosx »
  silent — === строгое); && SHORT-CIRCUIT (has-miss → get НЕ вызывается — W3); read-ключ
  адресируется ДВАЖДЫ (has + get — SINGLE SOURCE const SIDEBAR_BLEND_PREF); (2) V8 —
  carrier-STATE shouldRestart (&mut bool — B177 DownloadsBatchState total-flip прецедент):
  флап ТОЛЬКО в true (miss-путь не трогает — C3); ДВА clear (base + «.failureid» suffix —
  C4 distinct-адреса); (3) V9 — kept-table loop (JS Object.entries ONE-entry map — порядок
  итерации = порядок таблицы; KEPT const [(&str,&str);1]); ИНТЕРАКЦИЯ «alt»→«none» — ОДИН
  ключ пишется ДВАЖДЫ (last wins — K3); enabled-read default true; ДВА unconditional clear
  (порядок: glance.enabled ПЕРВЫЙ — K4).
- **Порты**: migrate_v7(platform, has, get, set) — все FnOnce (каждый шов ≤1 вызов);
  migrate_v8(has: FnOnce, clear: Fn, &mut bool) — clear ×2; migrate_v9(has: Fn, set: Fn,
  getBool: FnOnce, clear: Fn) — loop+gate. Литералы port-owned: «macosx»/
  «widget.macos.sidebar-blend-mode.behind-window»/«zen.widget.macos.window-vibrancy»/false;
  «gfx.blacklist.video-overlay»(+.failureid); «zen.glance.activation-method»/«alt»/«none»/
  «zen.glance.enabled»(default true)/«zen.little-window.enabled».
- **ГЛАВНЫЙ УРОК (FnOnce/Fn + tuple)**: (1) E0382 — FnOnce НЕЛЬЗЯ вызвать дважды (V8 clear
  ×2, V9 loop+gate) → многоразовые швы = `impl Fn` (house-стиль B177 &dyn Fn —Fn-замыкание
  удовлетворяет и Fn и FnOnce — наивысшая перметтивность для вызывающей стороны); одноразовые
  = FnOnce; (2) E0596 — FnMut-параметр требует `mut`-биндинга → решено переходом на impl Fn
  (mut не нужен); (3) Rust НЕ splat-ит кортежи в аргументы — host()-возврат раскрывается
  run()-хелпером на месте вызова; (4) host()-сигнатура обязана объявлять ТОЧНЫЕ bounds
  (opaque impl FnMut не пройдёт в параметр impl Fn).
- **АУДИТ**: ×3 byte-identical (md5 297e3e79); DIFF — РОВНО 3 флипа, НОЛЬ побочных (V1/V6 не
  тронуты); атрибуция: все 3 → ui_migration.rs (:183/:221/:262) ✓.
- **Probe**: /tmp/opencode/b181_probe.js W1-W5/C1-C4/K1-K5+P-L+P-T2 — PROBE_OK после
  ПРАВКИ ЗОНДА (K1/K2/K4/P-L — я забыл getBool(enabled)-вызов в общих счётчиках: 5 вызовов
  не 4 — арифметика зонда, НЕ семантика).
- **Tests**: +21 в 3 НОВЫХ бинах (701→704) ×7 каждый: V7 (full-gate/platform-exact/has-miss-
  short-circuit/get-true-silent/reference-triple-match/purity ×1000/security-platform-as-data)
  + V8 (hit-two-clears+restart/miss-silent/restart-never-false/literals-verbatim/reference-
  fragment/purity/security-no-string-surface) + V9 (absent-alt/present-silent/alt-then-none-
  interaction/clear-order/reference-fragment/purity/security-keys-values-port-owned).
- **Queue**: DONE 747→**750**, NS 2466→**2463** (ровно +3/−3, ложный DONE=0); md5
  29c91ffe→297e3e79; 3213 continuous.
- **cp**: 2655/**1000**/**84**/**793**/**1850** (37.55%→**37.66%**) — Rust +3 (все три новых
  pub-имена; круглое 1000!).
- **Бэкап**: pre_b181_20261217_1943 (5 файлов + RESTORE_HEAD 34e05e9).

## B182 (2026-12-17): kbs-семья Q1303+Q1304+Q1313+Q1321 — 4 порта / 1 файл (binding-цепь завершена; ГЛАВНОЕ: аудит-тулза — Rust, НЕ Python-скрипт)
- **Кластер**: kbs easy-кластер — bindingFrom (ZenKeyboardShortcuts.sys.mjs:199, size 13) +
  bindingFromLegacy (:213, size 6) + conflictsEnabled (:339, size 6) + getShortcut (:507, size 3)
  — 4 порта / 1 файл. Отложены при выборе: sameBinding (зависит от normalizeModifiers :162 —
  отдельная юнит-семья), initWindow (вложенный callback + applyDefaultConflicts). Альтернативы
  (little-window chrome Q1783/Q1794, options-Q1831/Q1893) не взяты — kbs-кластер выиграл по
  непрерывности семьи: bindingFromAttributes (Q1015, DONE — ранняя партия) уже цитировал
  binding_from-шим → B182 замыкает цепь builder-семьи.
- **Имена**: все 4 уникальны (multiplicity 1 — проверено grep по очереди) → Rust
  binding_from / binding_from_legacy / conflicts_enabled / get_shortcut (leading-underscore нет —
  канон-имена JS camelCase); дом shortcuts.rs (established: binding_from_attributes/
  legacy_file_path/get_default_conflict уже там — структурный шеринг семьи).
- **КВАРКИ (записаны, не исправлены)**: (1) bindingFrom — PRECEDENCE-кварк: НЕПУСТОЙ keycode
  ГЛОТАЕТ key (JS else-if — probe BF2); truthy-гейты во ВСЕХ трёх полях ("" falsy: normalize-
  ""→modifiers ABSENT — BF5; keycode ""→FALL-THROUGH на key-leg — BF6; key ""→ABSENT — BF7);
  toUpperCase ASCII-идентичен Rust to_uppercase; normalizeModifiers-шим = ALWAYS-STRING контракт
  ("" при нуле хитов — гейт редуцируется к non-empty check); (2) bindingFromLegacy — filter
  СОХРАНЯЕТ insertion order (Object.entries — probe BL1: [shift,alt] не сортируется до normalize);
  `?? {}`-collapse = пустой слайс (BL2); key/keycode проходят RAW — гейты принадлежат
  binding_from (BL4); ДЕЛЕГИРУЕТ напрямую в binding_from-порт (структурный шеринг — B178
  window_size→stored прецедент); (3) conflictsEnabled — DOTTED-ключ (точки НЕ подчёркивания —
  B173 M4 прецедент; underscore-вариант адресирует ДРУГОЙ pref); default TRUE; ответ проходит
  вербатим обе стороны (CE2); Services = bare chrome global (FFI-side — ui_migration module-
  header прецедент); method-getter → free function (migration_version прецедент); (4) getShortcut
  — TWO-HOP делегация #customKeysFor(window).getKeyData(id); carrier-конструкция (:451-455
  Object.create CustomKeysParent) = host plumbing — RECORDED, not modelled (#-private методы НЕ
  queue-юниты — нулевые строки; B173 Services-FFI прецедент); id форвардится вербатим (GS1);
  ответ Option<E> (JSDoc |null — GS2); E OPAQUE (member surface host-side — B172/B177 прецедент);
  ровно ОДИН вызов на hop (GS3).
- **УРОКИ компиляции (тесты)**: (1) E0277 — W=str unsized при window: &W → `W: ?Sized` на
  window-дженерике (жирные ссылки); (2) E0597 — borrowed `id` (параметр замыкания, higher-ranked)
  НЕЛЬЗЯ вернуть как E (E фиксирован на вызов) → тесты возвращают `id.to_string()` + as_deref
  ассерт (вербатим-пин сохраняется через hops-запись); (3) E0382 — move-замыкание в цикле
  перемещает Rc каждую итерацию → клон ВНУТРИ цикла; два move-замыкания на один Rc → h0/h1-сплит
  (Rc-клон делит ОДИН RefCell — B178 урок); (4) house: одноразовые швы = FnOnce (все 4 порта —
  швы ≤1 вызов; B181 FnOnce/Fn-конвенция).
- **ПРОЦЕДУРНЫЙ ИНЦИДЕНТ (ГЛАВНОЕ) — аудит-тулза**: первая попытка аудита использовала
  `scripts/audit_functions.py` (Python) — ЛЕГАСИ-версия initial-import (cd31b99): (а) даёт
  НАИВНУЮ модель DONE=1163 (name-match) вместо каскадной DONE=750 (R1-R4: unique-name-match +
  R2 empty-original mirrors + R3 stub-demotions + R4 test-citations/body-similarity ≥0.60);
  (б) НЕ идемпотентна — баг рендера: сохранённые секции (intro/Required fields/Sorting)
  переиздаются с лишним "" → +2 пустых строки ЗАК RUN (замерено: run2-run1 diff); (в) из каталога
  rewritten-rust падает exit=1 («Путь rewritten-rust/src не найден») — тривиальный no-op.
  Очередь была загрязнена 6 запусками → восстановлена git checkout (md5 297e3e79 сверен).
  НАСТОЯЩИЙ аудит — RUST-тулчейн: `cargo run --offline -- audit-functions` (src/tools/
  audit_functions.rs + pipeline.rs; субкоманды compare-progress/check-duplicates/check-network/
  verify-all; main.rs = bin rewritten-rust). Реальный аудит ×3 exit=0 byte-identical
  (md5 4daf4b76). Python-скрипт — stale legacy: НЕ исправлен (не используется; Rust-тулза —
  единый источник истины; запись вместо фикса). Урок для батчей: аудит = Rust-тулза;
  scripts/audit_functions.py — только справка по эволюции метода.
- **Probe**: b182_probe.js BF1-BF7/BL1-BL4/GS1-GS3/CE1-CE2/P-L/P-T2 — PROBE_OK с первого
  запуска (Node v24 host-language реимплементация; НЕ запуск оригинала).
- **Тесты**: +28 в 4 НОВЫХ бинах (704→**708**) ×7 каждый: binding_from (verbatim-names-recorded/
  keycode-precedence-quirk/truthy-gates/uppercase-exact/reference-early-return/purity ×1000/
  security-inputs-are-data); binding_from_legacy (filter-order-preserved/empty-modifiers-
  collapse/delegation-equals-direct/precedence-forwarded-raw/reference-explicit-loop/purity
  ×1000/security-names-are-data); conflicts_enabled (seam-args-recorded/answer-verbatim-both-
  ways/dots-not-underscores/no-data-parameters/reference-fragment-join/purity ×1000/security-
  seam-only); get_shortcut (two-hop-verbatim/id-forwarded-verbatim/null-contract/one-call-per-
  hop/reference-table-lookup/purity ×1000/security-opaque-window). Тест-сайд фиксы: stub-
  closure→fn item (use-after-move при двойном вызове — B181 урок E0382 в действии).
- **Аудит-DIFF** (реальный, Rust): РОВНО 4 status-флипа (Q1303/Q1304/Q1313/Q1321 → DONE;
  атрибуция shortcuts.rs:95/:143/:178/:205 — grep -n сверен ✓), НОЛЬ побочных status-изменений;
  механика: 3 сдвига номеров строк внутри shortcuts.rs (bindingFromAttributes :39→:45,
  legacyFilePath :55→:61, getDefaultConflict :62→:68 — header-правка добавила 6 строк) +
  sort/batch-сдвиги 1840/1457 строк (каскад удаления 4 NS-строк с НИЗКИХ sort-позиций — sizes
  3/6/6/13) + col-0 «diff-маркер»-артефакт (1843 — '-'/'+' префикс, не контент).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (house-команда БЕЗ --all-targets; с
  --all-targets 319 — пресуществующие test-target lints, файлы B182 чисты grep-проверено);
  тесты 5460→**5488**/0 (**708** бинов); DONE 750→**754**/NS 2463→**2459** (ровно +4/−4,
  ложный DONE=0); queue md5 297e3e79→**4daf4b76**; 3213 continuous (оригинал не тронут);
  cp 2655/**1000→1004**/84→84/**793→797**/1850→**1846** (37.66%→**37.82%**) — Rust +4 (все
  новые pub-имена; нормализация +4: bindingFrom→binding_from и др.). originals 0/0.
- **Бэкап**: pre_b182_20261217_1959 (shortcuts.rs + 4 бина + RESTORE_HEAD 832a92d).

## B183 (2026-12-17): kbs conflict-трио Q1314+Q1316+Q1317 — 3 порта / 1 файл (таблица 44 записей port-owned; equal-to-default-NULL кварк)
- **Кластер**: kbs conflict-трио — getConflict (ZenKeyboardShortcuts.sys.mjs:350, size 6) +
  setConflict (:365, size 9) + applyDefaultConflicts (:380, size 7) — 3 порта / 1 файл.
  Гомогенность: общая семья CONFLICT_VALUES/CONFLICT_DEFAULT_BY_ID + структурный шеринг с
  УЖЕ портированным get_default_conflict (Q1024 — fallback-цель get/set-конфликта вызывается
  НАПРЯМУЮ — B182 binding_from_legacy→binding_from прецедент). Отложены при выборе: Q1302
  normalizeModifiers (size 28 — medium, следующая итерация с Q1306 sameBinding — естественная
  пара), Q1310 initWindow (вложенный callback), Q1048 _targetForDrop (multiplicity 2 —
  коллизия-риск, отложен до drag-and-drop батча), little-window пара Q1783/Q1794 (кандидат
  B184).
- **Имена**: все 3 уникальны (multiplicity 1 — grep по очереди проверен) → Rust
  get_conflict / set_conflict / apply_default_conflicts; дом shortcuts.rs (та же семья —
  B182 уже расширил файл; mod.rs НЕ менялся — pub use shortcuts::* покрывает).
- **ПОРТ-OWNED ТАБЛИЦА (ГЛАВНОЕ)**: CONFLICT_DEFAULT_BY_ID — `new Map(Object.entries({zen:
  [17 ids], website: [27 ids]}).flatMap(([value, ids]) => ids.map(id => [id, value])))`
  (:48-99) → Rust `pub const CONFLICT_DEFAULT_BY_ID: [(&str,&str); 44]` — 44 записи, порядок
  = JS Map INSERTION order (17 zen ПЕРВЫЕ, затем 27 website — B181 KEPT-table прецедент:
  порядок итерации = порядок таблицы); дубликатов id НЕТ (probe T0: 44/44 — last-wins-кварк
  Map'ов не активируется); CONFLICT_VALUES = [zen, website, ask] (:46 — SameValueZero =
  string equality → contains); CONFLICT_ZEN/CONFLICT_WEBSITE — pub const (оригинал экспортит
  :43-44; константы НЕ считаются cp-именами — B181/B182 прецедент); CONFLICT_DEFAULT_ATTRIBUTE
  = "zen-website-conflict-default" (:384 — дефисы, не подчёркивания).
- **КВАРКИ (записаны, не исправлены)**: (1) getConflict — membership check ПЕРЕД таблицей
  (stored «zen» на отсутствующем id всё равно «zen» — GC5); любой не-член (unknown string —
  GC2; null unset — GC3) → fallback getDefaultConflict; absent id + unset → «ask»
  (`?? CONFLICT_ASK` — GC4); (2) setConflict — throw → Result<(), String> с ТОЧНЫМ
  template-literal сообщением «Unknown shortcut conflict choice: <value>» (fragment-reference
  урок — склейка ассертится); set НЕ вызывается на throw-пути (SC2b); ГЛАВНЫЙ КВАРК —
  `value == getDefaultConflict(id) ? null : value`: значение, РАВНОЕ ДЕФОЛТУ, хранится как
  NULL (SC3: «website» на key_find → null); КВАРК РАСПРОСТРАНЯЕТСЯ на fallback (SC5: «ask» на
  ОТСУТСТВУЮЩЕМ id — дефолт И ЕСТЬ «ask» → null); (3) applyDefaultConflicts — OPTIONAL
  CHAINING `getElementById(id)?.setAttribute(...)` — ПРОПУЩЕННЫЙ элемент МОЛЧАЛИВО
  пропускается (нет вызова, нет паники — AD2; port: if let Some); #private-метод → free
  function (migration_version прецедент); window.document = host plumbing (шим get_element);
  E OPAQUE (B172/B177 прецедент); W: ?Sized (B182 урок); многоразовые швы = impl Fn (B181
  конвенция: get ×44, set ≤44).
- **УРОКИ компиляции (тесты)**: (1) E0597 (ВТОРОЙ раз — B182 прецедент подтверждён) —
  borrowed id (параметр замыкания) НЕЛЬЗЯ вернуть как E → элемент-имя = String (E = String);
  (2) E0106 — `fn present(ids: &[&str]) -> HashSet<&str>` → явный `<'a>` на входе И выходе
  (два lifetime-параметра слайса — компилятор просит указать источник); (3) windows(44) vs
  chunks(44) — windows СКОЛЬЗИТ по всем смещениям (хвостовое окно не выровнено по границам
  блоков) → блочные проверки только через chunks; (4) closure-с-захватом НЕ коэрцитится в
  fn-pointer (security-тест — убран избыточный _g-пин).
- **Probe**: b183_probe.js T0/GC1-GC5/SC1-SC5/AD1-AD4/P-L/P-T2 — PROBE_OK после правки
  ДАТСЕТА ЗОНДА (AD1: present-множество не содержало первого zen-id —.calls[0] ожидал
  «zen-copy-url», фактически «key_close» — арифметика датасета, НЕ семантика; B181 K1/K2-класс).
- **Тесты**: +21 в 3 НОВЫХ бинах (708→**711**) ×7 каждый: get_conflict (known-verbatim/
  membership-before-table/fallback-unknown-and-null/absent-unset-is-ask/reference+sibling-
  equivalence (кросс-сылка на get_default_conflict!)/purity ×1000/security-inputs-are-data);
  set_conflict (known-stored/throw-exact-message/equal-to-default-null/ask-on-absent-null/
  reference-equivalence/purity ×1000/security-value-is-data); apply_default_conflicts (table-
  order-zen-first/missing-silent/attribute-exact/one-call-per-present/reference-index-loop/
  purity ×1000 (chunks!)/security-opaque-window).
- **Аудит-DIFF** (Rust-тулза, B182-прецедент): ×3 exit=0 byte-identical (md5 4daf4b76→
  **435e672a**); РОВНО 3 status-флипа (Q1314/Q1316/Q1317 → DONE; атрибуция shortcuts.rs:
  :319/:356/:398 — grep -n сверен ✓), НОЛЬ побочных; механика: 7 сдвигов строк (константы
  вставлены ДО существующих функций) + sort/batch-сдвиги 1836/1455 строк + col-0 diff-
  маркер-артефакт.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5488→**5509**/0 (**711** бинов);
  DONE 754→**757**/NS 2459→**2456** (ровно +3/−3, ложный DONE=0); queue md5 4daf4b76→
  **435e672a**; 3213 continuous; cp 2655/**1004→1007**/84→84/**797→800**/1846→**1843**
  (37.82%→**37.93%**) — Rust +3 (все новые pub-имена). originals 0/0.
- **Бэкап**: pre_b183_20261217_2012 (shortcuts.rs + 3 бина + RESTORE_HEAD 00ee0b2).

## B184 (2026-12-17): kbs compare-пара Q1302+Q1306 — 2 порта / 1 файл (normalizeModifiers-нормализатор + sameBinding-компаратор; платформенная Exact==-каварка B180-класса)
- **Кластер**: kbs compare-пара — normalizeModifiers (ZenKeyboardShortcuts.sys.mjs:162,
  size 28 — medium-итерация по пасу) + sameBinding (:224, size 8) — 2 порта / 1 файл.
  Структурный шеринг: sameBinding вызывает УЖЕ портированный normalize_modifiers
  НАПРЯМУЮ (B182 binding_from_legacy→binding_from / B183 get/setConflict→
  get_default_conflict прецедент). Отложены при выборе: Q1048 _targetForDrop
  (multiplicity 2 — drag-and-drop батч), little-window пара Q1783/Q1794 (кандидат
  B185), Q1310 initWindow (вложенный callback), Q1307 defaultBindingOf (22 — следующая
  medium-итерация).
- **Имена**: оба уникальны (multiplicity 1 — grep проверен) → Rust normalize_modifiers /
  same_binding; дом shortcuts.rs (kbs-моментум B182/B183; mod.rs не тронут — pub use
  shortcuts::* покрывает). Приватный хелпер split_modifiers (модель `modifiers?.split(",")
  ?? []`) — НЕ pub (служебный; cp-счётчик тем не менее считает любое fn-определение —
  см. cp-строку).
- **КВАРКИ (записаны, не исправлены)**: (1) normalizeModifiers — AppConstants.platform
  ЧИТАЕТСЯ ДВАЖДЫ (:163 isMac + :176 win-check) — bare chrome global; порт берёт ОДИН
  snapshot `platform: &str` (B180 migrate_v7 data-parameter прецедент — инъекция как data;
  host-мутация между чтениями разошлась бы, но глобал константа); (2) платформенные сравнения
  EXACT == (case-sensitive, без trim — «Macosx»/«macosx » ЧИТАЮТСЯ как non-mac — probe P-T2;
  B180 V2-класс); (3) `meta` на `win` ДРОПАЕТСЯ (ни одна нога не добавляет — NM3a); (4) JS Set
  дедуплицирует при вставке — порт собирает, SORT'ит, дедупит (итоговый `[...out].sort()`
  делает insertion-order нерелевантным — sorted-unique ИДЕНТИЧНЫ); (5) trim+toLowerCase на
  имя (ASCII-идентичный класс — B182 to_uppercase заметка); unknown-имена ДРОПАЮТСЯ (switch
  без default — NM6); ответ ВСЕГДА строка ("" при нуле хитов — NM7); (6) sameBinding —
  THREE-WAY AND с JS && SHORT-CIRCUIT (modifiers-нога решает первой — key/keycode не
  выполняются при mismatch — записано; ноги чистые — наблюдаемой разницы нет); `(key ?? "")`
  null-coalescing → None ≡ "" (SB6: absent ≡ Some("")); toUpperCase на обеих сторонах
  (case-insensitive key/keycode — SB3).
- **УРОКИ компиляции (тесты)**: (1) E0597 (ТРЕТИЙ раз — B182/B183 подтверждены) — closure
  `|m: Option<&str>| -> Vec<&str>` НЕ связывает вход/выход lifetimes → fn item `ref_split`
  (элазия работает); (2) windows-vs-chunks (B183) не повторился — блочных проверок здесь нет.
- **Probe**: b184_probe.js NM1-NM9/SB1-SB6/P-L/P-T2 — PROBE_OK с первого запуска (чисто).
- **Тесты**: +14 в 2 НОВЫХ бинах (711→**713**) ×7 каждый: normalize_modifiers (platform-
  branches/trim-lowercase-exact-platform/dedup-and-sort/unknown-and-empty-dropped/reference-
  BTreeSet-equivalence (5 платформ × 8 кейсов)/purity ×1000/security-names-are-data);
  same_binding (identical-and-order-insensitive/case-insensitive-key-keycode/differing-legs-
  false/absent-modifiers-collapse/reference-single-pass/purity ×1000/security-bindings-
  are-data).
- **Аудит-DIFF** (Rust-тулза): ×3 exit=0 byte-identical (md5 435e672a→**3f796837**); РОВНО
  2 status-флипа (Q1302/Q1306 → DONE; атрибуция shortcuts.rs:441/:508 — grep -n сверен ✓),
  НОЛЬ побочных; механика: 10 сдвигов строк + sort/batch 1833/1443 + col-0 diff-маркер.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5509→**5523**/0 (**713** бинов);
  DONE 757→**759**/NS 2456→**2454** (ровно +2/−2, ложный DONE=0); queue md5 435e672a→
  **3f796837**; 3213 continuous; cp 2655/**1007→1010**/84→84/**800→802**/1843→**1841**
  (37.93%→**38.04%**) — Rust +3 (2 pub-порта + приватный split_modifiers — cp-счётчик
  считает ЛЮБОЕ fn-определение; нормализация +2: normalizeModifiers→normalize_modifiers,
  sameBinding→same_binding). originals 0/0.
- **Бэкап**: pre_b184_20261217_2022 (shortcuts.rs + 2 бина + RESTORE_HEAD 368d2a7).

## B185 (2026-12-17): little-window chrome-пара Q1783+Q1794 — 2 порта / 1 файл (baseWindow XPCOM-цепь = host plumbing + userContextId identity-геттер; дом chrome.rs established)
- **Кластер**: little-window chrome-пара — baseWindow (ZenLittleWindowChrome.mjs:91,
  size 3) + userContextId (:336, size 3) — 2 порта / 1 файл; оба multiplicity 1 (grep
  проверен). Отложены при выборе: Q1307 defaultBindingOf (22 — следующая medium-итерация),
  Q1048 _targetForDrop (multiplicity 2 — drag-and-drop батч), Q1310 initWindow (вложенный
  callback), Q1797 addEventListener (multiplicity 36 — высокий риск атрибуции).
- **Имена**: оба уникальны → Rust base_window / user_context_id; дом chrome.rs (established
  дом портов этого файла — is_urlbar_only/on_view_close/xulStore-трио (B178) выше; mod.rs не
  тронут — pub use покрывает). Приватных хелперов нет (cp +2 = 2 pub-порта).
- **КВАРКИ (записаны, не исправлены)**: (1) baseWindow — XPCOM-цепь
  `window.docShell.treeOwner.QueryInterface(Ci.nsIBaseWindow)` без наблюдаемых данных —
  смоделирована ОДНИМ seam-вызовом (прецедент startup.rs:205 — «single call, recorded not
  modelled»); throw внутри цепочки в JS-геттере не обрабатывается — recorded, not modelled;
  window форвардится VERBATIM; ответ B OPAQUE (member-поверхность — вызывающие пишут
  `.visibility` — host-side, B172/B177 прецедент); W `?Sized` (урок B182 E0277); `#`-приватный
  геттер → free-функция (прецедент migration_version); seam исполняется РОВНО ОДИН раз
  (probe BW3). (2) userContextId — поле `#userContextId` инициализируется 0 (:44) и
  ЗАМЕНЯЕТСЯ `window._zenStartupUnsyncedUserContextId` ТОЛЬКО под `typeof == "number"`
  гейтом (:64-66) — поле ВСЕГДА JS number; порт типизирован f64 (JS number-домен — БЕЗ
  сужения: гейт проверяет ТИП, не диапазон — negative/fractional/NaN/Infinity проходят —
  probe UC2/UC2b); IDENTITY passthrough (прецедент-класс is_urlbar_only); жизненный цикл
  поля — host-side состояние — recorded, not modelled.
- **УРОК (тесты)**: E0382 в purity-цикле — move-замыкание с захватом Rc ВНУТРИ `for`
  перемещает клон каждую итерацию → клон ВНУТРИ цикла (урок B183 — подтверждение ×4).
- **Probe**: b185_probe.js BW1-BW4/UC1-UC3/P-L/P-T2 — PROBE_OK с первого запуска (чисто).
- **Тесты**: +14 в 2 НОВЫХ бинах (713→**715**) ×7 каждый: base_window (answer-verbatim/
  window-forwarded-verbatim/exactly-one-call/opaque-window/reference-equivalence
  (three-stage chain model)/purity ×1000/security-window-opaque-is-data); user_context_id
  (identity-zero/identity-full-domain/lifecycle-guard-reference/family-sibling-identity/
  reference-equivalence/purity ×1000/security-value-is-data).
- **Аудит-DIFF** (Rust-тулза): ×3 exit=0 byte-identical (md5 3f796837→**9c182571**); РОВНО
  2 status-флипа (Q1783/Q1794 → DONE; атрибуция chrome.rs:181/:201 — grep -n сверен ✓),
  НОЛЬ побочных; механика: col-0 diff-маркер + sort/batch перенумерация (col 0: 1424,
  col 17: 1044, col 18: 1424); col 19/20/22/27 = 2 (линии флипов только).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5523→**5537**/0 (**715** бинов —
  suite перезапущен после рестарта сервера, foreground); DONE 759→**761**/NS 2454→**2452**
  (ровно +2/−2, ложный DONE=0); queue md5 3f796837→**9c182571**; 3213 continuous (Q1..Q3213
  unique+sorted ✓); cp 2655/**1010→1012**/84→84/**802→804**/1841→**1839** (38.04%→**38.12%**)
  — Rust +2 (2 pub-порта; приватных хелперов нет). dup 0/net 0/deny ok; originals 0/0;
  deepscan до коммита: UNIQ==baseline8 True (Δ-нотация == B181-B184); CJK 0 (скан диффа +
  бинов); non-ascii в added = только 0x2014/0x2192 (baseline-множество).
- **Бэкап**: pre_b185_20261217_2032 (chrome.rs + 2 бина + RESTORE_HEAD c85c5af).

## B186 (2026-12-17): kbs l10n-резолвер Q1307 — 1 порт / 1 файл (defaultBindingOf: async-хов = sync-шов + throw→console.error + делегация в портированный bindingFromAttributes)
- **Кластер**: kbs l10n-резолвер — defaultBindingOf (ZenKeyboardShortcuts.sys.mjs:240,
  size 22 — medium-итерация по пасу) — 1 порт / 1 файл. Multiplicity 2 = определение
  (:240) + вызов (:592 — чужая строка, own-row цитата только :240). Отложены при выборе:
  easy-кандидаты size-3 с высокой multiplicity (forEach/addEventListener ×N — риск
  атрибуции), Q1048 _targetForDrop (drag-and-drop батч), Q1310 initWindow (вложенный
  callback), Q1797 addEventListener (multiplicity 36).
- **Имена**: уникально → Rust default_binding_of; дом shortcuts.rs (kbs-моментум
  B182-B184; header-индекс пополнен). СТРУКТУРНЫЙ ШЕРИНГ: финальная строка делегирует
  УЖЕ портированному binding_from_attributes (Q1305 — B184 прецедент), его binding_from-шов
  проброшен. Приватных хелперов нет (cp +1 = 1 pub-порт; const L10N_ERROR_PREFIX не fn).
- **ПРЕЦЕДЕНТЫ формы**: async-хов = SYNC-шов (add_keys — caller-supplied l10n; event loop
  НЕ фабрикается); `[{id}]`-request shape + `[message]`-деструктуризация +
  `message?.attributes ?? []`-collapse = host-side (шов даёт список пар — probe D8 пинит
  эквивалентность collapse по матрице); console.error = Err→шов (welcome_ops — ошибка AS
  DATA, никогда не rethrow); keyEl = host-side data (preference()-шов — замыкание на
  элемент); get_attribute = impl Fn (×4 вызовов), format_messages/log_error/binding_from =
  FnOnce (×≤1 — конвенция швов).
- **КВАРКИ (записаны, не исправлены)**: (1) гейт `!key && !keycode && l10nId` — JS
  TRUTHINESS: null И "" ложны, ОДИН ПРОБЕЛ ИСТИНЕН (D10/D10b — не whitespace-emptiness);
  (2) итерация LAST-WINS (assignment-семантика — D5; unknown-имена IGNORED — D6; пустой
  список ≡ unknown); (3) throw внутри try-ноги (rejection ИЛИ property-access
  `ownerDocument.l10n`) → console.error-шов (префикс VERBATIM + id + ошибка как data) +
  binding ПРОДОЛЖАЕТСЯ с исходными falsy-значениями (D7 — никогда не rethrow); (4)
  modifiers ЧИТАЕТСЯ ПОСЛЕДНИМ (строка return — после l10n-ноги — D9); (5) значения
  атрибутов: l10n-контракт = строки (undefined-value в оригинале возможен — seam-контракт,
  recorded); (6) порядок чтений key→keycode→data-l10n-id→modifiers фиксирован обеими
  ветками (D9/D9b).
- **УРОКИ**: (1) clippy `unnecessary_map_or` ×2 — `map_or(true, f)` → `is_none_or(f)`
  (первый Δ+2 за долгие батчи; фикс → 192 Δ0 — ДО финального аудита); (2) probe-harness
  баг (НЕ семантика): P-L передавал message-форму шва в collapsed-модель B →
  не-итерируемый объект → catch; харнесс починен (форма шва = массив).
- **Probe**: b186_probe.js D1-D11/P-L/P-T2 (двойная модель: оригинальный flow + collapsed
  seam + D8-эквивалентность) — PROBE_OK после harness-фикса.
- **Тесты**: +9 в 1 НОВОМ бине (715→**716**): gate-matrix/truthiness-boundaries/l10n-
  sets-and-last-wins/unknown-and-empty-attributes/throw-error-sink-continues/call-order-
  and-exactly-once/reference-equivalence (reverse-find перемодель ×9 кейсов —
  структурно отличная)/purity ×1000/security-seam-data-is-injection-shaped.
- **Аудит-DIFF** (Rust-тулза): ×3 exit=0 byte-identical (md5 9c182571→**63174066**;
  промежуточный pre-clippy-fix прогон 5a7cb4c1 записан — ×3 внутри своего прогона
  стабильны); РОВНО 1 status-флип (Q1307 → DONE; атрибуция shortcuts.rs:557 — grep -n
  сверен ✓), НОЛЬ побочных; механика: col-0 diff-маркер (1834) + sort/batch перенумерация
  (17: 1442, 18: 1822) + col 19/20 = 13 (+1-сдвиг 12 существующих kbs-атрибуций из-за
  header-строки + новый флип); col 22/27 = 1 (только флип-строка).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (после is_none_or-фикса); тесты
  5537→**5546**/0 (**716** бинов — suite foreground); DONE 761→**762**/NS 2452→**2451**
  (ровно +1/−1, ложный DONE=0); queue md5 9c182571→**63174066**; 3213 continuous; cp
  2655/**1012→1013**/84→84/**804→805**/1839→**1838** (38.12%→**38.15%**) — Rust +1
  (1 pub-порт). dup 0/net 0/deny ok; originals 0/0; deepscan до коммита: UNIQ==baseline8 True; CJK 0.
- **Бэкап**: pre_b186_20261217_2048 (shortcuts.rs + 1 бин + RESTORE_HEAD 62a7560).

## B187 (2026-12-17): ZenUIComponent listener-пара Q0943+Q0944 — 2 порта / 1 файл (однородная пара size-3; дом toolkit/components/ui_component.rs — скаффолд не тронут)
- **Кластер**: ZenUIComponent listener-пара — listenBrowserTabsProgress
  (ZenUIComponent.sys.mjs:71, size 3) + listenBrowserProgress (:75, size 3) — 2 порта /
  1 файл; ОДНОРОДНАЯ пара (identical shape — единственное различие имя метода
  регистрации). Отложены при выборе: Q720 filter / Q1108 forEach (generic-имена — риск
  кросс-файловой коллизии), Q1001 init (generic), Q1377 createRenderRoot (Lit DOM),
  Q1513 onSearchChanged, Q940 window / Q941 document (generic-имена).
- **Имена**: Compound-имена уникальны cross-file как ОПРЕДЕЛЕНИЯ (внешние вхождения —
  только `this.`-вызовы ZenSpaceRoutingNavigation/ZenProgressBar — method dispatch, НЕ
  определения — multiplicity 1 по конвенции B185) → Rust listen_browser_tabs_progress /
  listen_browser_progress; дом toolkit/components/ui_component.rs — name-match дом класса
  (скаффолд trait+DefaultUIComponent KEPT UNTOUCHED — chrome.rs B178 прецедент). ЗАПИСАНО:
  ранний Q0939 create — name-collision MISATTRIBUTION (→ sync/model.rs
  ContextualIdentityService — чужой домен; B177/B178 класс).
- **Форма**: window (`#window` — constructor-injected поле, host-side) + component
  (`this` — аргумент регистрации listener-а, nsIDOMEventListener-паттерн) = data-параметры
  `?Sized` ×2 (B182 E0277 урок); шов FnOnce(&W, &C) — ОДИН seam-вызов (цепь
  `this.#window.gBrowser.addXListener(this)` = host plumbing — startup.rs:205 / base_window
  B185 прецедент — recorded, not modelled); ответ undefined → ().
- **КВАРКИ (записаны, не исправлены)**: (1) цепь gBrowser.addXListener без наблюдаемых
  данных — recorded, not modelled; (2) `this` форвардится как аргумент регистрации (порт
  не инспектирует ни window, ни component); (3) однородность пары — различие ТОЛЬКО в имени
  метода регистрации (host-side — probe L6 пинит); (4) lifecycle `#window` — host-side.
- **УРОКИ (тесты)**: (1) E0382 — ref-хелпер move-ится в rec2 ДО assert → clone ПЕРЕД
  move; (2) dead_code ref_progress — progress-бин содержал homogeneity-тест ВМЕСТО
  reference-equivalence → добавлен 8-й тест (ref использован; 7→8).
- **Probe**: b187_probe.js L1-L6/P-L/P-T2 — PROBE_OK с первого запуска (чисто).
- **Тесты**: +15 в 2 НОВЫХ бинах (716→**718**): tabs ×7 (seam-exactly-once/window-
  forwarded-verbatim/component-forwarded-verbatim/opaque-window-component/reference-
  equivalence (three-stage chain model)/purity ×1000/security); progress ×8 (те же 7 +
  pair-homogeneity L6).
- **Аудит-DIFF** (Rust-тулза): ×3 exit=0 byte-identical (md5 63174066→**f043a728**); РОВНО
  2 status-флипа (Q0943/Q0944 → DONE; атрибуция ui_component.rs:46/:67 — grep -n сверен ✓),
  НОЛЬ побочных; механика: col-0 diff-маркер (2048) + col 18 sort-перенумерация (2048) +
  col 17 batch = 2 (только флип-строки — сдвигов атрибуций НЕТ: добавление после
  скаффолда, чужие файлы не тронуты); col 19/20/22/27 = 2 (только флипы).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5546→**5561**/0 (**718** бинов
  — suite foreground); DONE 762→**764**/NS 2451→**2449** (ровно +2/−2, ложный DONE=0);
  queue md5 63174066→**f043a728**; 3213 continuous; cp 2655/**1013→1015**/84→84/**805→807**/
  1838→**1836** (38.15%→**38.23%**) — Rust +2 (2 pub-порта). dup 0/net 0/deny ok;
  originals 0/0; deepscan до коммита: UNIQ==baseline8 True; CJK 0.
- **Бэкап**: pre_b187_20261217_2104 (ui_component.rs + 2 бина + RESTORE_HEAD 2126590).

## B188 (2026-12-17): ZenLibrary static open-state пара Q1336+Q1337 — 2 порта / 1 файл (однородная пара s4; family-шаблон instance-Option + field-reader seam; АСИММЕТРИЯ None-vs-false — подпись семьи)
- **Кластер**: ZenLibrary static open-state пара — isLibraryOpen (ZenLibrary.mjs:181,
  size 4) + isLibrarySlightlyOpen (:186, size 4) — 2 порта / 1 файл; СТАТИКЕТТЕР-КЛАСТЕР
  (сёстры Q1338 libraryProgress / Q1339 libraryOnRight уже DONE — family template).
  Отложен при выборе: Q1331 getInstance (18 определений cross-file — высокий риск
  атрибуции, B184 addEventListener/forEach логика), Q1344 activeTab / Q1343 (generic-имена).
- **Имена**: уникальны (1 def каждое) → Rust is_library_open / is_library_slightly_open;
  дом zen_library.rs (family template: `instance: Option<&ZenLibrary>` + field-reader
  seam + `instance.map` — JS optional chaining ≡ map); mod.rs re-export-список дополнен
  (явный список — не glob). Структура ZenLibrary БЕЗ is_open-поля — early-batch struct
  KEPT UNTOUCHED → seam-стиль (шаблон сестёр library_on_right).
- **АСИММЕТРИЯ (подпись семьи — AS1-пин)**: ОТСУТСТВУЮЩИЙ instance → isLibraryOpen даёт
  None (`?.` ПРОПАГИРУЕТ undefined — поле НЕ изобретается), isLibrarySlightlyOpen — false
  (компарация `> 0.001` КОЭРСЦИТ undefined>number → false — NaN-класс).
- **КВАРКИ (записаны, не исправлены)**: (1) порог 0.001 — СТРОГИЙ `>` (ровно 0.001 →
  false — P-T2); (2) #isOpen = BOOL-домен (init false :71; присваивания true/false
  :575/:577; `=== (target === 1)` strict-bool :553); (3) #progress = f64-домен (init 0
  :70; NaN → false через компарацию); (4) getInstance-хоп = host-side (синглтон + `??=`
  querySelector — plumbing; instance приходит как Option-данные); (5) static get →
  free-функция (migration_version прецедент); (6) Infinity/-Infinity проходят компарацию
  (true/false).
- **УРОКИ (тесты)**: (1) E0618 — локальный `seams` ЗАТЕНЯЕТ fn `seams()` → переименовал
  локалы (log1/log2); (2) clippy `unnecessary_map_or` (map_or(false,…) → `is_some_and`) —
  ВТОРОЙ раз класс после B186 (фикс → 192 Δ0; аудит ×3 до и после фикса — md5 стабилен
  e5cbba96 — в отличие от B186 queue не изменился).
- **Probe**: b188_probe.js IO1-IO3/SO1-SO4/AS1/P-L/P-T2 — PROBE_OK с первого запуска
  (чисто).
- **Тесты**: +15 в 2 НОВЫХ бинах (718→**720**): open ×7 (present-value-verbatim/absent-
  propagates-none/seam-invocation-count/reference-equivalence (optional-field carrier)/
  purity ×1000/family-sibling-shape (cluster-пин)/security-field-value-is-data); slightly
  ×8 (above-threshold/at-or-below-threshold STRICT/absent-coerces-false/nan-false/
  asymmetry-with-pair-sibling (AS1 cross-ref)/reference-equivalence (progress-carrier)/
  purity+threshold ×1000/security-value-is-data).
- **Аудит-DIFF** (Rust-тулза): ×3 exit=0 byte-identical (md5 f043a728→**e5cbba96**); РОВНО
  2 status-флипа (Q1336/Q1337 → DONE; атрибуция zen_library.rs:186/:210 — grep -n сверен ✓),
  НОЛЬ побочных; механика: col-0 diff-маркер (1810) + col 18 sort-перенумерация (1810) +
  col 17 batch = 4 (флипы + соседи группы); col 19/20/22/27 = 2 (только флипы — сдвигов
  атрибуций НЕТ: добавление в КОНЦЕ файла, early-batch порты :92-160 не тронуты).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (после is_some_and-фикса); тесты
  5561→**5576**/0 (**720** бинов — suite foreground); DONE 764→**766**/NS 2449→**2447**
  (ровно +2/−2, ложный DONE=0); queue md5 f043a728→**e5cbba96**; 3213 continuous; cp
  2655/**1015→1017**/84→84/**807→809**/1836→**1834** (38.23%→**38.31%**) — Rust +2
  (2 pub-порта). dup 0/net 0/deny ok; originals 0/0; deepscan до коммита: UNIQ==baseline8 True; CJK 0.
- **Бэкап**: pre_b188_20261217_2120 (zen_library.rs + mod.rs + 2 бина + RESTORE_HEAD
  905d6eb).

## B189 (2026-12-18): library-sections onSearchChanged-кластер Q1513+Q1534+Q1602+Q1685 + resetAndFetch Q1605 — 5 портов / 4 файла + ФИКС аудит-инструмента (R2 citation-aware path selection)
- **Кластер**: library-sections search-lifecycle семья — onSearchChanged-оверрайды
  Q1513 boosts (:61, s3 — только requestUpdate) + Q1685 space_routing (:76, s3 —
  ИДЕНТИЧНЫЙ твин) + Q1534 downloads (:126, s4 — #limit=PAGE_SIZE + requestUpdate) +
  Q1602 history (:328, s3 — делегирование в #resetAndFetch) + прямой callee
  Q1605 resetAndFetch (history :359, s5 — #limit=PAGE_SIZE + #exhausted=false +
  #fetch). B177 отсекал onSearchChanged×3 как «негомогенный кластер» (тела РАЗНЫЕ —
  единый шаблон не ложится); B189 взял их как СЕМЕЙНЫЙ кластер с индивидуальными
  швами: base-hook Q1661 (search.rs:48) уже DONE (family template), каждое тело
  1-2 выражения, цепочка зависимостей Q1602→Q1605 замыкается внутри батча.
- **Имена**: 4 порта on_search_changed (канон camel-split; cross-file коллизия —
  пятое одноимённое уже в search.rs) + reset_and_fetch (уникален, 1 def).
  mod.rs — B174 explicit-shadow конвенция: `pub use search::on_search_changed;`
  (shadow-источник = search — ПРЕЩЕСТВУЮЩЕЕ разрешение, которое импортирует бин
  zen_library_on_search_changed_tests.rs; baseline export surface UNCHANGED);
  оверрайды достигаются ПОЛНЫМИ путями модулей. library/mod.rs `pub use
  sections::*` — тень гасит propagation двупрямости на уровень выше.
- **Форма/швы**: boosts/space_routing — ONE render-schedule dispatch
  (`requestUpdate` — MozLitElement-база, host-side; B177 on_download_changed
  прецедент — ONE dispatch, no return → ()); downloads — carrier
  DownloadsLimitState {limit} (Copy; D1 — вход НЕ мутируется, ответ — НОВОЕ
  состояние) + TOTAL reset к search::PAGE_SIZE (cross-module reuse константы —
  оригинал импортирует её, :8) + seam ×1; history Q1602 — ONE delegation
  dispatch (шов = Q1605, injection point); Q1605 — carrier HistoryResetState
  {limit, exhausted} (member-selection B037: #placesQuery/#fetch НЕ несутся) +
  TOTAL reset (идемпотентен: true→false И false→false) + #fetch seam ×1
  (Q1610 — s41, own unit — recorded). Вызов-сайт Q1603 onFiltersChanged (:348)
  recorded (not modelled).
- **ФИКС аудит-инструмента (принцип GOAL §5 — исправлять баги, улучшать скрипты)**:
  первый аудит-прогон вскрыл MISATTRIBUTION — R2-ветка (empty original + name
  match) выбирала `impl_matches[0]` в walk-order → уже-DONE строка Q1661
  (search.rs:48) переназначилась на boosts.rs:80 (чужой порт соседа — 5
  одноимённых, first-wins). ЖИВОЙ баг (каждый прогон портит очередь). Фикс:
  citation-aware path selection — среди impl_matches приоритет у порта, чей
  СОБСТВЕННЫЙ doc-comment цитирует оригинал-строку (basename+range — сигнал
  R3/B175); fallback = walk-order (recorded, not fabricated). Регрессия: 6
  тестов в НОВОМ src/tools/audit_row_tests.rs (_tests.rs sibling — исключён из
  self-scan; объявлен через #[path] — E0583: mod внутри file-модуля ищет
  подкаталог). После фикса: Q1661 восстановлен (search.rs:48 — byte-identical
  baseline), 5 флипов сохранены. Запись Q0939 create (B187) остаётся историей
  (early-batch артефакт — класс записан, не исправлен).
- **Тесты**: +42 в 5 НОВЫХ бинах (720→725): boosts ×7 (one-dispatch/no-value/
  tracks-calls/reference-equivalence/purity ×1000/family-twin-space-routing/
  security-no-data-surface); downloads ×9 (reset-target-literal/total-reset-from-
  incremented/init+zero-edges/one-dispatch/reference-equivalence/purity ×1000/
  input-untouched (D1)/family-interleaving/security); history-osc ×8 (one-
  delegation/no-value/tracks/reference/purity ×1000/integration-with-Q1605 (IO
  цепочка)/family-shape-one-dispatch/security); space-routing ×7 (mirror boosts —
  twin-пин в обратную сторону); reset-and-fetch ×11 (literal/limit-total-reset/
  exhausted-total-reset/idempotent/fetch-once/reference-equivalence/purity ×1000/
  D1/integration osc→raf→fetch/family-interleaving/security). Suite:
  5576→5624/0 (lib 229→235 — +6 тул-регрессий; 725 бинов).
- **Аудит-DIFF** (b189_diffcheck.py — прямое сравнение по Qid, не парсинг diff-
  текста): ×3 exit=0 byte-identical (md5 e5cbba96→9f70b3a3); РОВНО 5 status-флипов
  (Q1513/Q1534/Q1602/Q1605/Q1685→DONE; атрибуция boosts.rs:80/downloads.rs:330/
  history.rs:179+history.rs:217/space_routing.rs:89 — grep -n сверен); НОЛЬ
  побочных: col19/20/22/27 = 5 (только флипы — сдвигов атрибуций НЕТ: добавление
  в КОНЦЕ файлов), col17 = 12 (флипы + соседи группы), col18 = 1663 (sort
  перенумерация — механика инструмента). ПЕРВЫЙ (до-фиксовый) прогон имел
  побочный Q1661 path-change — вскрыт анализатором и закрыт тул-фиксом (выше).
- **compare-progress** (из корня репо): 2655/1018/84/810/1833 (38.34%) — Rust +1
  (счётчик НА ИМЕНАХ: 4 одноимённых порта = 1 уникальное имя + reset_and_fetch);
  DONE 766→771 / NS 2447→2442 (ровно +5/−5, ложный DONE=0); queue md5
  e5cbba96→9f70b3a3; cp-колонки 1017→1018/809→810/1834→1833.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5624/0 (725 бинов —
  suite foreground); cargo audit --no-fetch + deny ok; network 0 + self-test 0;
  dup 0 + self-test 0 + --check-function reset_and_fetch/on_search_changed
  (exit 0 — SIMILAR-записи информационны; cross-module одноимённые допустимы —
  B174-конвенция); originals 0/0; deepscan до коммита: UNIQ==baseline8 True;
  CJK 0. Стабы не тронуты.
- **УРОКИ**: (1) E0583 — `mod x;` внутри file-модуля ищет подкаталог x/ →
  #[path = "x.rs"]; (2) grep-фильтр 'test result' ловит тест
  `result_never_carries_css` (подстрока «test result») — точный фильтр
  'test result:' (с двоеточием); мистерия 726-vs-725 бинов; (3) capture сюита —
  `2>&1 > file` отправляет stderr в терминал (Running-строки теряются); верно
  `> file 2>&1`; (4) R2 first-wins — живой класс MISATTRIBUTION для DONE-строк
  при одноимённых портах (закрыт сигналом R3/B175 + регрессия); (5) cp-счётчик
  «функций в Rust» — НА УНИКАЛЬНЫХ ИМЕНАХ: одноимённые порты не увеличивают
  счётчик (+5 портов → +1).
- **Проба**: b189_probe.js (Node v24) — L1/P1×2-twin/P2×3 (init/incremented/zero)/
  P3/P4×3 (true/idempotent/zero)/IO-цепочка/purity ×1000/AS-contrast (reset vs
  increment) — PROBE_OK с первого запуска (чисто).
- **Бэкап**: pre_b189_20261218_0014 (boosts/downloads/history/space_routing/mod.rs
  + RESTORE_HEAD 4dd33d6).

## B190 (2026-12-18): library-sections downloads-семья Q1535+Q1538+Q1542+Q1545+Q1552 — 5 портов / 3 файла + ФИКС №2 аудит-инструмента (R4 sim-winner cross-file guard) — 7 ИСТОРИЧЕСКИХ ложных DONE исправлены
- **Кластер**: downloads-семья — onFiltersChanged Q1535 (:131, s4 — ТОЧНЫЙ body-твин
  Q1534: #limit=PAGE_SIZE + requestUpdate) + onDownloadBatchEnded Q1538 (:150, s5 —
  твин Q1537 + #loaded) + #scheduleUpdate Q1542 (:181, s5 — guard !#inBatch →
  dispatch) + #fileName Q1545 (:207, s5 — ternary target.path ? PathUtils.filename :
  source.url) + #whenCutoff Q1552 (:254, s4 — days ? Date.now() − days×MS_PER_DAY : 0).
  Q1539/Q1541 (add/remove — list-идентичность + menu-шов) отложены (следующий батч).
- **Имена**: on_filters_changed — ВТОРОЙ порт (канон-коллизия с base-hook search.rs —
  B679); mod.rs — B174/B189 shadow-конвенция: `pub use search::on_filters_changed;`
  (ПРЕЩЕСТВУЮЩЕЕ разрешение UNCHANGED — бин zen_library_on_filters_changed_tests.rs;
  оверрайд полным путём). on_download_batch_ended/schedule_update/file_name/
  when_cutoff — уникальны (file_name: widget-твин Q1496 ещё не портирован;
  scheduleUpdate: engine-дефы lit.all/net-error-card — без очередь-строк).
- **Форма/швы**: Q1535 — reuse DownloadsLimitState + requestUpdate seam ×1 (твин-пин
  с Q1534 в оба конца); Q1538 — НОВЫЙ carrier DownloadsBatchEndState {in_batch,
  loaded} (member-selection B037: Q1537-carrier несёт #inBatch один) + BOTH TOTAL
  flips + seam ×1; Q1542 — reuse DownloadsBatchState (reads #inBatch), guard →
  NO return (D2 — B177), CALLED BY Q1540 (шов этой позиции — recorded); Q1545 —
  ternary: non-empty path → seam VERBATIM (PathUtils — AMBIENT global, файл его
  ниоткуда не импортирует — recorded; seam-инъекция, Q1547 FileUtils прецедент,
  impl FnOnce), empty → source.url VERBATIM; carriers DownloadNameRow {target:
  DownloadTargetPath (reuse Q1547), source: DownloadSourceState {url}}; JS string
  truthiness = non-empty (""→falsy, " "→truthy); Q1552 — f64-модель часов (B110
  format_time прецедент: now_ms параметр, IEEE): null/0/−0/NaN → FALSY → 0;
  ±Infinity/negative/fractional → TRUTHY → arithmetic; MS_PER_DAY — НОВЫЙ const в
  search.rs (f64 86_400_000.0 — оригинал экспортирует :11, downloads импортирует
  :7; PAGE_SIZE-прецедент); activeWhenDays — наследуемый геттер (SearchSection:89 —
  host-side value, вход).
- **ФИКС тула №2 (принцип GOAL §5)**: первый прогон вскрыл РОВНО 2 ложных DONE —
  мои ports перехватили widget-строки Q1488 (onDownloadBatchEnded, sim 0.65) и
  Q1496 (fileName — byte-identical твин, sim 0.85) через R4 sim-winner: UNIQUE
  body-sim winner НЕ ИМЕЛ файлового ограничения. Глубже: тот же класс уже портил
  очередь ИСТОРИЧЕСКИ — guard откатил ЕЩЁ 7 установившихся ложных DONE (проверены
  поштучно — все cross-file): Q1011 calculateDistance (glance-твин-порт →
  downloads-animation строка), Q1558 joinStatus + Q1562 opensWhenDone (widget-
  твин-порты → downloads-section строки), Q1597 searchPlaceholderL10nId (boosts
  placeholder → history строка), Q1631 filterTitleL10nId (downloads filter-title →
  media строка), Q2994 enabled (share-порт → pinned-tab строка), Q3122 isOwner
  (urlbar-delegates → controller строка). Фикс: `cites_other_original` predicate
  (порт, цитирующий ДРУГОЙ basename и НЕ цитирующий строку-файл на её линии →
  winner исключён; НОЛЬ цитат — никогда не исключать — absence not fabricated,
  B189 fallback-урок; цитата строка-файла+диапазон — всегда разрешена; sibling-
  упоминание в FAMILY-заметке не дисквалифицирует) + pass-2 wiring + отдельный
  reason ("unique winner cites another original file"). Fallback на next-best НЕ
  сделан (unique-winner семантика; для всех 9 строк next-best не цитировал
  строка-файл — исход не изменился бы). Регрессия: 7 тестов predicate
  (audit_row_tests.rs — B189-мод + #[path]). LIVE-проверка: Q1249 (glance twin —
  цитирует СВОЙ файл) остался DONE; Q1661/Q1662 (B189/B174 hooks) целы.
- **Итог очереди ЧЕСТНЫЙ**: DONE 771→769 (−7 исторических ложных +5 новых), NS
  2442→2444; ложный DONE = 0 достигнут (ранее baseline 766 содержал 7 ложных
  simwinner-строк из 22).
- **Тесты**: +47 в 5 НОВЫХ бинах (725→730): on_filters_changed ×8 (total-reset/
  one-dispatch/reference/D1/literal-100/twin-Q1534/purity ×1000/security);
  batch_ended ×9 (all-combos/one-dispatch/D1/reference/AS-contrast-Q1537/IO-chain
  /literal-loaded/purity/security); schedule_update ×9 (suppressed/dispatched/
  no-return/reference/state-untouched/family-Q1540-integration/IO-chain/purity/
  security); file_name ×10 (path-verbatim/empty→url/space-truthy/odd-chars/
  seam-once/url-passthrough/reference/carrier-reuse-Q1547/purity/security-no-
  normalization); when_cutoff ×11 (null/zero-falsy/NaN-falsy/WHEN_DAYS-literals/
  MS_PER_DAY-literal/±Inf-edges/negative-fractional/reference/clock-input/
  purity/security). lib 235→242 (+7 тул-регрессий); suite 5624→5678/0.
- **Аудит-DIFF** (b190_diffcheck.py — прямое сравнение по Qid): ×3 exit=0
  byte-identical (md5 17e3ba93 pre-guard → bf9fcb7c post-guard); РОВНО 5 up-флипов
  (атрибуция downloads.rs:364/408/440/489/522 — grep -n сверен; test-citation
  inference) + 7 down-флипов (guard-коррекция); col22 +4 без флипов (Q1488/Q1496
  reason miss→collision+guard; Q1603 sim 0.06→0.12, Q1633 0.20→0.40 — новые
  кандидаты, ниже T=0.60, NS целы); col19/20=23 (12 статусных + 11 search.rs
  line-shift +7 — вставка MS_PER_DAY — аудит перенумеровал пути — механика);
  col17=142 (batch-пересплит), col18=926 (sort-перенумерация), col25=7 (sim_note
  очищен у откатанных), col27=12.
- **compare-progress** (из корня репо): 2655/1022/84/814/1829 (38.49%) — Rust +4
  (счётчик НА ИМЕНАХ: on_filters_changed — существующее имя; +4 новых:
  batch_ended/schedule_update/file_name/when_cutoff); Подтверждено DONE=769.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5678/0 (730 бинов);
  cargo audit --no-fetch + deny ok; network 0 + self-test 0; dup 0 + self-test 0 +
  --check-function ×5 (on_filters_changed/on_download_batch_ended/schedule_update/
  file_name/when_cutoff — exit 0, SIMILAR информационны); originals 0/0; deepscan
  UNIQ==baseline8 True, DEEP_SCAN_BAD EMPTY (новый CPS 0xb1 ± — math-символ в
  доке when_cutoff, не CJK); стабы не тронуты.
- **УРОКИ**: (1) R4 sim-winner — БЕЗ файлового ограничения: cross-file перехват
  одноимённых строк (второй живой тул-баг после B189 R2 first-wins; оба закрыты
  citation-aware дисциплиной — doc_cites сигнал R3/B175); (2) Rust unicode escapes
  — только \u{...} (E0610-класс: \u0000 не парсится); (3) Cell::get требует Copy —
  для String-аккумулятора RefCell; (4) вставка const в середину search.rs →
  +7 line-shift всех последующих портов — аудит честно перенумеровал пути (11
  строк col19/20); (5) tool-fn self-scan: новый приватный fn в audit_functions.rs
  считается в rewritten_occ (+1 дрейф — существующая конвенция, безвреден: имени
  нет в оригинале); (6) 7 исторических ложных DONE существовали в baseline —
  guard вскрыл; честная очередь МЕНЬШЕ, но ИСТИННА.
- **Проба**: b190_probe.js (Node v24) — L1/L1-twin/P1×4-combos/P2/P3×6-edges/
  P4×14-edges/AS-contrast/IO-chain/purity ×1000 — PROBE_OK с первого запуска.
- **Бэкап**: pre_b190_20261218_0033 (downloads/search/mod.rs + RESTORE_HEAD
  eb13d37); тул-файлы git-tracked (audit_functions.rs/audit_row_tests.rs —
  pre-guard состояние = HEAD eb13d37).

## B191 (2026-12-18): library-sections семья Q1558+Q1562+Q1597+Q1631+Q1633 — 5 портов / 3 файла (size-3 однородный кластер)
- **Кластер**: ZenLibrarySections size-3 семья — joinStatus Q1558 (downloads:316 —
  variadic lazy-delegate) + opensWhenDone Q1562 (downloads:409 — булев
  предикат) + searchPlaceholderL10nId Q1597 (history:280 — литерал-геттер) +
  filterTitleL10nId Q1631 (media:108 — литерал-геттер) + onFiltersChanged Q1633
  (media:128 — dispatch-only). Все с=3, без DOM; голова — не lambda/ambient.
- **Имена**: ВСЕ 5 — существующие уникальные имена (search_placeholder_l10n_id /
  filter_title_l10n_id / on_filters_changed / join_status / opens_when_done уже
  живут в other-модулях) → mod.rs НЕ тронут (shadow не нужен — новых имён нет;
  B174/B189 конвенция: тесты полным путём). compare-progress: Rust-счётчик
  1022 без изменений (имена не новые).
- **Форма/швы**: Q1597/Q1631 — ZERO-SEAM литерал-геттеры (тело = литерал,
  port-owned VERBATIM); FAMILY-пины: six-placeholder set (B168 — odd literal
  «places-search-downloads» downloads Q1531) + filter-title set (downloads Q1469
  «library-downloads-filter-title», history Q1598, search — КВИРК «» пустой
  литерал ZenLibrarySearchSection.mjs:55-57 — запин в family-тесте, НЕ чинить).
  Q1633 — requestUpdate seam (&dyn Fn(), MozLitElement base), D2 → (); SHAPE-TWIN
  boosts Q1513 (twin-пин в обе стороны); FAMILY on_filters_changed: base-hook
  (Q1662 search), downloads-variant (Q1535 B190), media (этот), history Q1603
  (recorded, не моделлен — sim 0.12 < T). Q1558 — carrier LazyDownloadsJoinStatus
  {join_download_status: fn(&[&str]) -> String} (DISTINCT от widget-карьер
  Q1437 — separate lazy-объекты); variadic parts → ОДИН slice hand-off VERBATIM
  (пустой массив тоже; delegate — свой юнит Q1391); leading-# DROPPED (B171).
  Q1562 — carrier DownloadsOpenState {stopped, launch_when_succeeded} (DISTINCT
  от widget DownloadOpenState B035 — separate file); !!-проекция на observed
  bool = identity (B014); stopped доминирует; twin-пин widget Q1417.
- **Аудит-DIFF** (b191_diffcheck.py): ×3 exit=0 byte-identical (md5 8e6bc835);
  РОВНО 5 up-флипов NS→DONE (атрибуция downloads.rs:563/600 + history.rs:245 +
  media.rs:99/122 — grep -n сверен; test-citation), 0 down-флипов (R4-guard не
  сработал — новые порты цитируют СВОИ строки). col22 +2 БЕЗ флипов — B109
  import-path affinity (задокументированный механизм :1182-1189): Q1478
  (widget:336 opensWhenDone) — цитата widget-теста, affinity 1/1 tie (сегменты
  `zen::library::{...}` не несут sections/downloads), тела портов идентичны →
  tie-break scan-order сместил атрибут widget.rs:173 → downloads.rs:600;
  BENIGN — строка была DONE ДО (widget-порт реально покрывает), статус не
  флипался, ложный DONE = 0; Q1499 (widget:595 joinStatus) — путь НЕ сменился
  (widget wins по similarity), только reason-text «(R4; import-path affinity)».
  Наблюдение зафиксировано (tie-break scan-order — косметика атрибуции, не
  баг статуса). col17=1269 (batch-пересплит), col18=1657 (sort-перенумерация
  −5 + 5 флипов → «-»), col19/20=6, col27=5 (difficulty флипнутых), col25=0.
- **Тесты**: +40 в 5 НОВЫХ бинах (730→735): history_search_placeholder ×9
  (literal/zero-seam/reference/family-distinctness ×5/purity ×1000/security);
  media_filter_title ×8 (+ search empty-literal quirk-пин); media_on_filters_
  changed ×8 (one-dispatch/D2/tracks-calls/reference/boosts-twin/purity ×1000/
  security); downloads_open_when_done ×8 (truth-table 4-combo/stopped-dominates/
  projection-identity/D1/reference/widget-twin-4-combo/purity/security);
  downloads_join_status ×7 (passthrough N:len|content/empty/single/exactly-once/
  answer-passthrough/reference/widget-twin/purity ×1000/security). Suite
  5678→5718/0.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5718/0 (735 бинов);
  cargo audit --no-fetch + deny ok; network 0 + self-test 0; dup 0 + self-test 0 + --check-function ×5 (exit 0 — SIMILAR информационны: существующие
  siblings); originals 0/0; deepscan UNIQ==baseline8, DEEP_SCAN_BAD EMPTY
  (новые CPS «» — кавычки-ёлочки в комментах, не CJK); compare-progress из
  корня: 2655/1022/84/814/1829 (38.49%) + DONE=774/NS=2439.
- **УРОКИ**: (1) B109 import-path affinity tie-break = scan-order — при
  идентичных телах и равном affinity атрибут смещается на первый отсканированный
  модуль (benign: статус не меняется; зафиксировано — не чинить, косметика);
  (2) fn-pointer поле карьера НЕ принимает захватывающие замыкания — счётчики
  вызовов в тестах через thread_local (каждый тест в своём потоке);
  (3) family-тесты литералов обязаны пинить КВИРКИ соседей (search «» —
  пустой filter-title literal), иначе family-distinctness assert падает ложно.
- **Проба**: b191_probe.js (Node v24) — L1/L2 literals, L3 family ×6
  pairwise-distinct, L4 zero-seam ×200, P1 variadic ×3+empty, P2 truth-table
  ×4+untouched, P3 dispatch, AS twin-пины widget/downloads, purity ×1000 —
  PROBE_OK с первого запуска.
- **Бэкап**: pre_b191_20261218_0053 (downloads/history/media.rs + RESTORE_HEAD
  2f8a8e8); git-tracked файлы — pre-состояние = HEAD.

## B192 (2026-12-18): spaces workspace-state-query family Q2701+Q2702+Q2703+Q2705 — 4 порта / 1 файл (ZenSpaceManager :1523-1554)
- **Кластер**: ZenSpaceManager.mjs workspace-state-queries — isWorkspaceActive
  Q2701 (:1523, s=3 — `workspace.uuid === this.activeWorkspace`) +
  getActiveWorkspace Q2702 (:1527, s=3 — pure delegation к Q2678 cache
  lookup DONE) + workspaceHasIcon Q2703 (:1531, s=3 — `icon && icon !== ""`)
  + shouldShowContainers Q2705 (:1549, s=6 — `currentWindowIsSyncing &&
  getBoolPref("privacy.userContext.ui.enabled")`). Q2704 getWorkspaceIcon
  (:1535, s=13 — consumer Q2703) отложен (medium).
- **Имена**: ВСЕ 4 — НОВЫЕ уникальные имена (is_workspace_active/
  get_active_workspace/workspace_has_icon/should_show_containers — коллизий
  нет; multiplicity 1 defs каждое) → mod.rs pub use список +4 (alphabetical;
  +1 строка — line-shift 8 DONE-атрибуций в mod.rs :174-321 — аудит честно
  перенумеровал, тот же механизм что B190 lesson 4). compare-progress: Rust
  1022→1026 (+4), нормализация 814→818, 30.80%→30.95%, 38.49%→38.64%.
- **Форма/швы**: Q2701 — `Option<&str>` uuid (None = null/undefined) vs
  `&str` active — СТРОГОЕ равенство: КЛЮЧЕВОЙ пин null-vs-"" → FALSE
  (`null === ""` false — fold-to-bool ловушка); "" vs "" → TRUE (:63 init);
  activeWorkspace ВСЕГДА строка — сеттер (:740-752) коэрцитит в
  `spaces[0]?.uuid || ""` (записано в доке); consumer-mirror :486 (=== 
  симметрична — AS-пин). Q2702 — seam `impl FnOnce() -> Option<u64>` (конвенция
  Q2651/Q2653 — тот же shape); EXACTLY ONE call; family-пин: выход питает
  space_container_id (Q2650 цепь). Q2703 — КВИРК: RAW JS-ответ = сам falsy
  операнд (null→null, ""→""), non-empty → true; consumer getWorkspaceIcon
  (:1536) читает ТОЛЬКО boolean-контекст → fold к `bool` (truthiness-
  эквивалентен для ВСЕХ JS-значений; модульный fold-прецедент B118
  string|null→u64 null/empty→0); " " TRUTHY (≠ trim); Q2705 — bool-операнд
  Q2675 (DONE) + pref-seam `impl FnOnce(&str)->bool` с VERBATIM-литералом
  «privacy.userContext.ui.enabled» (B115/B118 literal + media enable
  прецеденты); SHORT-CIRCUIT — pref НЕ читается при syncing=false.
- **Аудит-DIFF** (b192_diffcheck.py): ×3 exit=0 byte-identical (md5 91f623ef);
  РОВНО 4 up-флипов NS→DONE (атрибуция manager_getters.rs:738/753/774/790 —
  grep -n сверен; test-citation R4 — БЕЗ affinity-хвоста: каждый тест
  импортирует ровно своё имя), 0 down-флипов; col22=0 (аффинити-побочек нет);
  col19/20=12 (4 флипа + 8 mod.rs line-shift +1); col17=360 (batch-пересплит),
  col18=930 (sort-перенумерация −4 + флипы → «-»), col27=4, col25=0.
  Счётчики: DONE 774→778 (+4), NS 2439→2435; done_citation_r4 548→552;
  rewritten_occ 1352→1356; names_mine 1140→1144; names_cp 1022→1026.
- **Тесты**: +34 в 4 НОВЫХ бинах (735→739): is_workspace_active ×10
  (exact/mismatch/null-vs-empty-KEY-PIN/null-vs-uuid/empty-vs-empty-TRUE/
  uuid-vs-empty/mirror-symmetry-×12-combos/reference/purity ×1000/security
  case-strict); get_active_workspace ×8 (passthrough Some/None/exactly-once/
  zero-handle B118/family-Q2651-composition/reference/purity ×1000/security);
  workspace_has_icon ×8 (nonempty/empty-QUIRK/none-QUIRK/whitespace-truthy/
  raw-fold-equivalence ×5-значений/reference/purity/security); should_show_
  containers ×8 (t-t/p-f/f-t-shortcircuit-0-reads/literal-VERBATIM-capture/
  family-Q2675-operand-композиция/reference/purity-×1000-reads-exact/
  security). Suite 5718→5752/0.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5752/0 (739 бинов);
  cargo audit --no-fetch + deny ok; network 0 + self-test 0; dup 0 + self-test 0 + --check-function ×4 (exit 0 — SIMILAR информационны: get_active_workspace
  ↔ active_workspace 0.89 sibling Q2670-порт); originals 0/0; deepscan
  UNIQ==baseline8, DEEP_SCAN_BAD EMPTY (CPS те же что B191 — «»/—/→).
- **УРОКИ**: (1) строгое `===` равенство string|null операндов НЕ fold-ится в
  bool до сравнения (null === "" → false — Option<&str> модель сохраняет
  различие; в отличие от truthiness-контекста Q2703, где fold законен);
  (2) сеттер-коэрцитция (:740-752) — легитимное основание для &str-тотальности
  входного значения (записано в доке порта); (3) append в конец файла + правка
  pub use списка → +1 строка mod.rs → 8 атрибуционных сдвигов (механика
  известна с B190 — перенумерация честная).
- **Проба**: b192_probe.js (Node v24) — P1 ×8 strict-equality edges (null/
  undefined/empty/exact/mismatch), AS mirror, P2 delegation ×4, P3 raw-
  truthiness ×6 + fold-эквивалентность, P4 short-circuit reads ×4, purity
  ×1000 (reads-exact) — PROBE_OK с первого запуска.
- **Бэкап**: pre_b192_20261218_0104 (manager_getters.rs + mod.rs + RESTORE_HEAD
  3f4822c); git-tracked файлы — pre-состояние = HEAD.

## B193 (2026-12-18): spaces lifecycle family Q2674+Q2691+Q2724+Q2727+Q2729 — 5 портов / 1 файл (ZenSpaceManager :774/:1220/:1953/:2008/:2014)
- **Кластер**: ZenSpaceManager lifecycle-операции — isPrivateWindow Q2674
  (:774, s=3 — ambient FFI-делегирование) + shouldCloseWindow Q2691 (:1220,
  s=7 — тройная дизъюнкция + pref-литерал) + changeWorkspaceWithID Q2724
  (:1953, s=4 — async двухногая цепь) + finishSwitchAnimations Q2727 (:2008,
  s=5 — forEach complete) + _cancelSwipeAnimation Q2729 (:2014, s=3 —
  делегирование + литерал true). Q2728 forEach (:2009 — стрелка ВНУТРИ
  finishSwitchAnimations) — ИСКЛЮЧЕНА (lambda-голова, easy-cluster чек-лист)
  — записана для non-portable прохода.
- **Имена**: ВСЕ 5 — НОВЫЕ уникальные имена → mod.rs pub use +5 (+2 строки →
  8 mod.rs line-shift — механика B190 lesson 4). compare-progress: Rust
  1026→1031 (+5), нормализация 818→823, 31.14%, 38.49%→38.83%.
- **Форма/швы**: Q2674 — seam `impl FnOnce()->bool` (PrivateBrowsingUtils —
  ambient global; window host-side); EXACTLY ONE call. Q2691 — SHORT-CIRCUIT
  || слева-направо (toolbar hidden → 0 pref reads; pref true → compound не
  строится); VERBATIM «browser.tabs.closeWindowWithLastTab» (B115/B118);
  compound-нога композит Q2676/Q2674 ЗНАЧЕНИЯ (host-side inputs); consumer
  :1288 ternary — boolean-контекст → bool-fold точен. Q2724 — async→
  sequential (observer_function прецедент: seam синхронен, host owns await);
  R/W generics (get_current_essentials_container<R> прецедент); id=&str uuid
  (Q2679 прецедент; ВСЕ call sites :1398/:308/:1431/:1980 — uuid); variadic
  хвост — opaque `&[u64]` slice (manager_getters конвенция; ни один call site
  не передаёт доп. аргументы — пустой slice, recorded). Q2727 — forEach
  one-dispatch-per-element + ПОРЯДОК списка (empty → 0 calls; duplicates —
  свои вызовы); consumer Q2726 :1988 (NS). Q2729 — Option<u64> handle
  (Q2678-цепь) + VERBATIM literal `true`; leading-`_` СОХРАНЁН портом
  (_hovering_sidebar Q2666 прецедент); #animateTabs (Q2743 s=190 complex) —
  seam.
- **Аудит-DIFF** (b193_diffcheck.py): ×3 exit=0 byte-identical (md5 ab1094af);
  РОВНО 5 up-флипов, 0 down; атрибуция manager_getters.rs:815/836/870/896/918
  — sed сверен. 4× test-citation R4 (Q2674/Q2691/Q2724/Q2727) + Q2729 —
  **done_unique** (canonical-name-match; equivalence unverified; col25 sim
  0.91): ЦИТАТА не сработала — citation-путь не активируется для
  underscore-префиксных имён (канон нормализует ведущее _); ПРЕЦЕДЕНТ Q2666
  _hoveringSidebar (done_unique с ранних батчей) — строка ЧЕСТНО DONE
  (уникальное имя + единственный real-match + сим 0.91; 9 тестов
  верифицируют эквивалентность сверх reason-text); тул НЕ менял (косметика —
  решение как B191 affinity-tie). Q2401 isPrivateWindow (ZenGradientGenerator
  :341 — ДРУГОЙ файл) — collision recorded (sim 0.29 < 0.60 — мой порт
  кандидат, но ниже порога; NS цел — guard работает, cross-file перехвата
  нет). col22=1 (Q2401 miss→collision), col25=1, col17=360 (batch-пересплит),
  col18=924 (sort-перенумерация), col19/20=13 (5 флипов + 8 mod.rs shift),
  col27=5. Счётчики: DONE 778→783; done_unique 192→193; done_citation_r4
  552→556; collision_unconfirmed 337→338; occ 1356→1361; names_mine
  1144→1149; names_cp 1026→1031.
- **Тесты**: +40 в 5 НОВЫХ бинах (739→744): is_private_window ×9
  (passthrough t/f/exactly-once/reference/Q2675+Q2691-family-operands/purity
  ×1000/security); should_close_window ×8 (leg1-0-reads/leg2-compound-not-
  built/truth-table-4/literal-capture/Q2676+Q2674-composition/reference-16-
  combos/purity-reads-exact/security-shortcircuit-witness); change_workspace_
  with_id ×8 (chain-order-LOG/id-passthrough/None-passthrough/tail-empty+full/
  answer-passthrough-R-generic/reference-LOG/purity-1000-lookups/security);
  finish_switch_animations ×7 (order/empty-zero/single/duplicates/reference/
  Q2726-consumer/purity/security); cancel_swipe_animation ×9 (Some/None
  handle/literal-true/exactly-once-each/no-return-D2/reference/Q2678-chain/
  purity/security). Suite 5752→5792/0.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5792/0 (744 бинов);
  cargo audit --no-fetch + deny ok; network 0 + self-test 0; dup 0 + self-test 0 + --check-function ×5 (exit 0 — SIMILAR информационны); originals 0/0;
  deepscan UNIQ==baseline8, DEEP_SCAN_BAD EMPTY (CPS те же — «»/—/→).
- **УРОКИ**: (1) `impl Fn(args)` БЕЗ явного `->` — замыкание-аргумент
  обязано возвращать () (E0308 «expected unit type») — в тестах блоки c
  `;`-хвостом; (2) generic-шейвы (W/R) требуют явных `None::<T>`-аннотаций в
  тест-замыканиях (E0282); (3) underscore-префиксные имена: citation-путь НЕ
  активируется (канон нормализует ведущее _) → строку несёт unique-name путь
  (Q2666/Q2729 прецедент — честный DONE; equivalence-вердикдикат в тестах);
  (4) flip-set assert diffcheck — safety-net: ЛОВЧУЮ мою путаницу Qid
  (_cancelSwipeAnimation = Q2729, НЕ Q2719 = moveTabToWorkspace) — цитаты
  поправлены до коммита; discipline: сверять Qid по очереди, не по памяти.
- **Проба**: b193_probe.js (Node v24) — P1 ×3, P2 ×5, P3 order-LOG ×5, P4
  ×4, P5 short-circuit reads ×8, purity ×1000 — PROBE_OK с первого запуска.
- **Бэкап**: pre_b193_20261218_0112 (manager_getters.rs + mod.rs + RESTORE_HEAD
  e6d64ed); git-tracked файлы — pre-состояние = HEAD.

## B194 (2026-12-18): spaces workspace-access family Q2681+Q2718+Q2719+Q2723 — 4 порта / 2 файла (ZenSpaceManager :824/:1845/:1855 + change_listeners :1944)
- **Кластер**: workspace-access операции — getWorkspaces Q2681 (:824, s=9 —
  two-leg lie/cache) + #settleAdoptedTabs Q2718 (:1845, s=9 — snapshot+reset
  loop) + moveTabToWorkspace Q2719 (:1855, s=3 — pure delegation wrap) +
  removeChangeListeners Q2723 (:1944, s=8 — falsy-guard filter; дом
  change_listeners.rs — семья add_change_listeners Q2722 DONE).
- **Имена**: ВСЕ 4 — НОВЫЕ уникальные → mod.rs pub use +3 (manager_getters:
  get_workspaces/settle_adopted_tabs/move_tab_to_workspace) +1
  (change_listeners: remove_change_listeners). compare-progress: Rust
  1031→1035 (+4), нормализация 823→827, 31.29%, 38.83%→38.98%.
- **Форма/швы**: Q2681 — lie-нога = ЦЕПАЯ ambient importESModule +
  getClonedSpaces ОДНИМ host-chained швом (space_element
  open_move_tabs_to_workspace_panel прецедент: import+call chain host-side;
  VERBATIM ресурс-путь «resource:///modules/zen/ZenSessionManager.sys.mjs» —
  в доке); cache-нога = spread-копия (_workspaceCache — ARRAY :65) → to_vec
  (mutation-isolated); default lieToMe=false — BOOL ТОТАЛЕН (21 call site без
  аргумента — B192 lesson-4). Q2718 — mem::take = snapshot+reset ОДНИМ шагом
  (wave_path прецедент; сброс ДО цикла; итерация по snapshot — JS mid-loop
  мутация поля в Rust статически невозможна: &mut-аргумент + borrow checker);
  предикат tab.isConnected && !tab.closing — ДВА host-side read +
  short-circuit В порту (disconnected → closing НЕ читается — probe P2);
  spaceId Option<String> (null → None — default :1822); leading-# DROPPED
  (B171); per-item швы FnMut (space_element прецедент). Q2719 — wrap [tab]
  (длина 1 — probe P3); workspace_id &str ТОТАЛЕН (ВСЕ call sites uuid ИЛИ
  :3599 this.activeWorkspace — поле = "" init :63, getter прозрачен →
  undefined невозможен — B192 lesson-4); R-generic (Q2724 прецедент; callee
  Q2720 NS s=54 — seam). Q2723 — Option<Vec<ChangeListener<T>>> ВЕРНАЯ форма
  (поле UNDEFINED-init; empty-Vec-модель ОБСЕРВАБЕЛЬНО дала бы [] после
  вызова — guard early-return оставляет undefined); retain == filter +
  reassign (contents equal; identity unobservable); T: PartialEq строгое !=;
  [] — TRUTHY (guard passes, probe P4).
- **Аудит-DIFF** (b194_diffcheck.py): ×3 exit=0 byte-identical (md5 9102a50e);
  РОВНО 4 up-флипов, 0 down; атрибуция manager_getters.rs:947/982/1015 +
  change_listeners.rs:57 — sed сверен. ВСЕ 4 через test-citation R4
  (Q2681/Q2718/Q2719/Q2723) — underscore-проблема B193 не повторилась (имена
  без ведущего _; Q2718 settleAdoptedTabs — camel-split с # stripped в
  очереди сработал). col17=374 (batch-пересплит), col18=921 (sort),
  col19/20=12 (4 флипа + mod.rs shift), col27=4. Счётчики: DONE 783→787;
  NS 2430→2426; done_citation_r4 556→560.
- **Тесты**: +35 в 4 НОВЫХ бинах (744→748): get_workspaces ×9 (lie-passthrough/
  lie-cache-never-read/cache-copy/mutation-isolated/seam-once/reference/
  Q2679+Q2682-family/purity ×1000/security); settle_adopted_tabs ×9
  (reset-before-loop+snapshot-once/field-empty/short-circuit-reads/closing-
  not-settled/spaceId-null-passthrough/empty-zero/reference/purity/security);
  move_tab_to_workspace ×8 (wrap-len-1/id-passthrough-включая-" "/answer-R/
  once/reference/Q2720-callee-true+Q2717-consumer/purity/security);
  remove_change_listeners ×9 (undefined-early/matching-removed-order/
  duplicates-all/opts-preserved/empty-truthy/reference/Q2722-roundtrip/
  purity/security). Suite 5792→5827/0.
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0; тесты 5827/0 (748 бинов);
  cargo audit --no-fetch + deny ok; network 0 + self-test 0; dup 0 + self-test 0 + --check-function ×4 (exit 0 — SIMILAR информационны); originals 0/0
  (porcelain — только untracked-инфра); deepscan UNIQ==baseline8,
  DEEP_SCAN_BAD EMPTY.
- **Уроки**: (1) `impl FnMut`-параметр ТРЕБУЕТ `mut`-binding (E0596 — calling
  through non-mut binding); (2) per-item швы с захватом mut-состояния → FnMut
  (impl Fn отвергает capture-mut closures — E0596; Fn-премиум для test-счётчиков
  через Cell/RefCell — interior mutability); (3) borrow checker СТАТИЧЕСКИ
  обеспечивает snapshot-свойство Q2718 — JS mid-loop-мутация-в witness
  невыразима (задокументировано в тесте — усиление, не потеря); (4) probe-
  дисциплина: отдельные массивы на recorder (P3 shared-seen баг) и сброс
  длины после reset (P2 4→1) — PROBE_OK после фикса ДВУХ БАГОВ САМОГО пробника.
- **Проба**: b194_probe.js (Node v24) — P1 ×7, P2 ×7, P3 ×5, P4 ×5, purity
  ×1000 — PROBE_OK.
- **Бэкап**: pre_b194_20261218_0128 (manager_getters.rs + mod.rs +
  change_listeners.rs + RESTORE_HEAD 976813e-era); git-tracked файлы —
  pre-состояние = HEAD.

## B195 (2026-12-18): ZenWindowSync sync-infrastructure family Q2096+Q2097+Q2098+Q2099+Q2103+Q2105+Q2108 — 7 портов / 1 файл (ZenWindowSync.sys.mjs :172/:179/:189/:199/:338/:374/:452) + FIX compare-progress attr-strip (скрытые fn) + FINDINGS dedup

- **Семья**: все 7 fn ≤10 строк, без DOM; дом zen_window_sync.rs (legacy
  mocked-struct файл — generic-T порты уже живут там: browser_windows_list/
  remove_sync_handler/on_Tab*Essentials B056/B057). Исключены: Q2110
  handleNextEventInternal (reflection this[handler]+throw — сложнее easy),
  Q2112 getItemFromWindow/Q2113 maybeSyncAttributeChange (DOM — no-DOM
  правило кластера).
- **Порты/швы**: Q2096 firstSyncedWindow — for-return-first =
  next-or-none; slice.first() точная модель; #browserWindows-генератор
  (:148 — BrowserWindowTracker.orderedWindows + getWindowId/!closed/
  !privateWindowOrDisabled filter) HOST-side, порт получает yielded срез;
  T-generic (Q2095 family-прецедент). Q2097 init — guard+set+OBSERVING
  цикл; OBSERVING (:46-49) VERBATIM список В порту (B115/B118
  прецедент); флаг ставится ДО цикла (шов юрлично не может прочитать флаг
  пока init держит &mut — borrow checker статически гарантирует порядок;
  witness живёт в reference-модели); Services.obs + `this` — host-швы.
  Q2098 uninit — зеркало guard+clear+loop. Q2099 log — flag-guard +
  VERBATIM префикс «ZenWindowSync:» (trailing colon) + spread-порядок;
  форма = Q2635 manager_getters::log; НЕ flat re-export (B121/B172 —
  коллизия с common::log на zen:: glob-уровне; canonical-путь
  zen::sessionstore::zen_window_sync::log). Q2103 newTabSyncId —
  шаблон LEFT-TO-RIGHT (stamp FIRST — order-witness); Date.now/
  Services.uuid.generateUUID — FFI-швы; slice(1,-1) char-based: JS-
  семантика, len<2 → "" (без паник — len2/len1/len0 edges); leading-#
  DROPPED (B171). Q2105 runOnAllWindowsAsync — TWO-LEG filter (window
  !== aWindow && !window._zenClosingWindow), identity-нога
  SHORT-CIRCUIT'ит closing-чтение (witness: счётчик reads — aWindow
  никогда не читает closing); !== → T: PartialEq; async/await →
  sequential loop (observer_function прецедент — шов синхронен, await
  хоста). Q2108 addSyncHandler — `||`-циепь SHORT-CIRCUIT: falsy
  (None≡null/undefined — handlers суть функции) NEVER reaches has;
  #syncHandlers Set (:114 new Set()) = has/add host-швы; асимметрия с
  Q2109 removeSyncHandler (там БЕЗ guard — delete unconditional) —
  асимметрия самого JS.
- **Имена**: 4 НОВЫХ уникальных → mod.rs pub use +4 (add_sync_handler/
  first_synced_window/new_tab_sync_id/run_on_all_windows_async);
  init/uninit/log — НЕ flat (коллизия-заметки в mod.rs: zen::glance
  init/zen::media uninit/zen::common log). compare-progress (после
  FIX): Rust 1035→1046 (+11: +4 B195-уника +7 раскрыто FIX'ом),
  нормализация 827→834 (+7: все 4 уникальных сматчились с JS-именами +
  new_tab_sync_id/css_path/get_browser_bg/remove_tab_from_group),
  31.40%→31.56%, 38.98%→39.40%.
- **FIX compare-progress attr-strip (§5)**: ATTR_STRIP_RE
  `"#[^\n]*\n"` — mid-line `#` (док-комментарии с `#field`/`` `#` `` —
  постоянные спутники портов) съедал остаток строки ВМЕСТЕ С newline →
  фрагмент `/// ` склеивался со следующей строкой; если следующей шла
  `#[must_use]` (тоже съедалась) — `pub fn name(` сигнатура попадала в
  `///`-строку и фильтровалась как комментарий: реальные функции
  НЕВИДИМЫ в headline. Proven: newTabSyncId zen_window_sync.rs:206;
  repo-wide 1038→1046 (+8: apply_spaces_resolve/apply_tabs_core_with_
  fail/css_path/delete_splits_core/get_browser_bg/new_tab_sync_id/
  remove_tab_from_group/sharing_card_key_for_browser; −0). FIX =
  line-anchored `#[...]`-форма — в audit_functions::ATTR_STRIP_RE она
  УЖЕ ЖИЛА (аудит сам отслеживал баг: шапка очереди дословно
  перечисляла эти 8 имён — после фикса шапка показывает «0 invisible»).
  Сам аудит не затронут (его конвейер: clean_text гасит комментарии ДО
  strip — join-хазард невозможен); queue md5 d64b4d9c→5e29b85b, диф
  54 строки: шапка (Rust=1046, «0 invisible», remaining 1809) + col25
  notes («rust-name-cp-invisible» ×4 сняты: Q0554/Q2103/Q2477/Q2818) +
  tools-строки compare_progress сдвиг (+14 строк комментария);
  status/name-флипы = 0 (paste-awk сверка). Регрессия:
  unit_attr_strip_mid_line_hash_does_not_hide_functions
  (tools_compare_progress_tests 15→16/16).
- **DUP-гейт находка**: check-duplicates default — 4 md-line дубликата
  в FINDINGS.md: 3× идентичная wrapped-строка гейт-сводок (секции
  B191/B192/B193/B194) + «True; CJK 0.» ×2 (B186/B188). Семантика
  scan_md_into (идентичный trimmed-line ≥2 → flag) живёт с cd31b99 →
  записи «dup 0» B193/B194 НЕТОЧНЫ (на момент их гейтов деревья уже
  имели 2–3 вхождения — 1–2 дубликата должны были флагнуться;
  ретроспективно не верифицируется — честная запись). FIX: 6 слияний
  переносов строк в FINDINGS.md (вся информация сохранена —
  continuation-строки уникальны: ×5/×4 + скобочные пояснения) →
  default 0/exit 0; self-test ok; --check-function ×7 exit 0
  ([SIMILAR] информационны: self-1.00 ×4; init↔init_captured_site
  (TODO.md) 0.36; uninit↔run_init (test) 0.86; log↔log (test-файл)
  1.00).
- **Аудит**: ×3 5e29b85b byte-identical — РОВНО 7 up-флипов
  (атрибуция zen_window_sync.rs:95/117/146/180/206/240/269 — sed
  сверена), 0 down; ВСЕ 7 test-citation R4 (init/uninit/log —
  import-path affinity: «test cites this file:line and imports the
  name»; underscore-проблема B193 не повторилась — citation-путь
  разрешает дубли). DONE 787→794; NS 2426→2419; citation_r4
  560→567.
- **Тесты**: +54/7 НОВЫХ бинов (748→755): 7–8 на функцию (in-test
  независимый эталон + точные литералы + чистота ×1000 + security +
  family-пины: Q2095 generator-shape, Q2098 uninit-mirror, Q2097
  init-roundtrip, Q2635 same-shape log, Q2109 remove-asymmetry,
  real-uuid-shape, repeated-guard); suite 5827→5881/0. Проба
  b195_probe.js (Node v24) PROBE_OK — после ДВУХ багов пробника: P4
  slice от неверного литерала (без фигурных скоб), P5 счётчик reads
  в неверном месте цикла (не на closing-ноге).
- **Врата**: fmt clean; check 119 Δ0; clippy 192 Δ0 (первый прогон
  201: +9 doc_lazy_continuation — «+» в начале ///-строки = markdown-
  список; перефразировано); audit/deny ok (3 allowed warnings —
  baseline); network 0+self-test; dup 0+self-test+×7 (exit 0 — после
  FINDINGS dedup); originals 0/0; deepscan UNIQ==baseline8, DEEP_SCAN_BAD EMPTY.
- **Уроки**: (1) mid-line `#` в док-комментарии — хазард
  compare-progress (FIX'нут — дисциплина: `#` в доках теперь безопасен
  для обоих инструментов); (2) clippy doc_lazy_continuation —
  списочные символы в начале ///-строк; (3) дублирующиеся имена
  (init/uninit/log) — citation R4 с import-path affinity работает,
  flat re-export не нужен; (4) B193/B194 dup-записи — проверять ВЫВОД
  гейта, а не только exit-code (переносы строк в доках накапливали
  идентичные строки).
- **Бэкап**: pre_b195_20261218_0140 (zen_window_sync.rs + mod.rs +
  compare_progress.rs + tools_compare_progress_tests.rs + FINDINGS.md
  + RESTORE_HEAD 6ce43e5); git-tracked файлы — pre-состояние = HEAD.

## B196 (2026-12-18): ZenWindowSync on_*-handler family Q2133+Q2144+Q2145+Q2148+Q2160+Q2161+Q2162 — 7 портов / 1 НОВЫЙ файл (zen_window_sync_handlers.rs; ZenWindowSync.sys.mjs :1256/:1487/:1496/:1532/:1739/:1743/:1750) + 3 SYNC_FLAG-константы
- **Порты**: delegate_generic_sync_event (:1256, s=7 — target host-resolved +
  `lazy.gSyncOnlyPinnedTabs && !pinned` guard с && SHORT-CIRCUIT (pinned-read
  witness) + #syncItemForAllWindows-шов Q2118); on_tab_move (:1532, s=4 —
  delegate(MOVE) затем Promise.resolve()-шов, порядок del-then-res, результат
  resolve-шовного значения наружу); on_tab_group_moved (:1739, s=3 — чистый
  pass-through в on_TabMove, флагов на этом уровне нет); on_tab_group_update
  (:1743, s=6 — комбинированный флаг SYNC_FLAG_ICON | SYNC_FLAG_LABEL = 3
  вычисляется из констант В порту); on_tab_ungrouped (:1750, s=7 — только
  resolve(), БЕЗ параметра события — JS-сигнатура on_TabUngrouped() пуста;
  B138 name-only:folders-парный Q1127 on_tab_ungrouped — ДРУГАЯ функция,
  имя НЕ flat re-exported (zen:: glob-коллизия), canonical-путь
  zen::sessionstore::zen_window_sync_handlers::on_tab_ungrouped);
  on_zen_tab_icon_changed (:1487, s=8 — `?._zenContentsVisible` guard
  (host-модель всей optional-цепи одним truthy-bool; absent target → falsy) +
  maybeEditAllTabsEntryImage-шов Q2142 получает TARGET + delegate ICON=2;
  порядок guard→edit→delegate) и on_zen_tab_label_changed (:1496, s=7 — тот
  же guard, delegate LABEL=1, БЕЗ edit-ноги — асимметрия JS). Константы
  SYNC_FLAG_LABEL/ICON/MOVE (:81-83) VERBATIM `1 << 0`/`1 << 1`/`1 << 2`
  (B115/B118-прецедент литералов).
- **FILE-SPLIT (ключевое решение итерации)**: scan_rs check-duplicates —
  per-file ТЕКСТОВОЙ скан, его FN_RE матчит и impl-методы; top-level порт с
  именем impl-стаба (on_tab_group_moved/on_tab_group_update/
  on_tab_ungrouped — legacy mocked-ZenWindowSync-стабы в
  zen_window_sync.rs) в том же файле дал бы rust-fn-duplicate → exit 1.
  Rust-path-wise имена свободны (impl-методы НЕ занимают module-namespace),
  поэтому семья вынесена в отдельный файл zen_window_sync_handlers.rs;
  стабы не тронуты. mod.rs: +pub mod, +6 flat pub use (уникальны repo-wide),
  NOTE о коллизии on_tab_ungrouped.
- **Аудит**: ×3 byte-identical (md5 queue 5e29b85b→6b5bc51b); РОВНО 7
  up-флипов (Q2133/Q2144/Q2145/Q2148/Q2160/Q2161/Q2162), 0 down, 0
  name-change — позиционный git-диф 2461/2461 = каскад перенумерации
  remaining-таблицы, семантика сверена paste-awk по Qid (status-колонка).
  DONE 794→801; NS 2419→2412.
- **compare-progress из корня**: 2655/1050-84-838/1805 (39.55%) +
  DONE=801/NS=2412. Rust +4, а НЕ +7: on_tab_group_moved/on_tab_group_update
  уже считались в 1046 через impl-стабы (cp-скан матчит любой `pub fn`),
  on_tab_ungrouped — через folders Q1127; прирост = 4 действительно новых
  уникальных имён (delegate_generic_sync_event/on_tab_move/
  on_zen_tab_icon_changed/on_zen_tab_label_changed).
- **Тесты**: +49/7 НОВЫХ бинов (755→762; suite 5881→5930/0): по 7 на
  функцию — in-test независимый эталон + точные литералы (1/2/3/4,
  u32::MAX/u64::MAX edge) + чистота ×1000 + security + family-пины
  (pair on_tab_group_moved↔on_tab_move end-to-end; asymmetry icon-edit vs
  label-no-edit; four-seam signature pin; collision-witness folders Q1127
  через inert-шовный вызов).
- **Врата**: fmt clean + fmt --check; check 119 Δ0; clippy 192 Δ0 (default
  invocation, `grep -c '^warning:'`); cargo audit --no-fetch (3 allowed —
  baseline) + deny ok; check-network violations 0 + self-test ok; originals
  porcelain+diff 0/0; deepscan UNIQ==baseline8 True, DEEP_SCAN_BAD EMPTY.
- **Проба**: b196_probe.js (Node v24) PROBE_OK — после одного бага пробника
  (P2 передавал order-массив как seen-параметр refOnTabMove).
- **Уроки**: (1) E0597 — tail-выражение с `ref.borrow()` внутри: borrow
  живёт до конца блока, нужно предварительное binding (`let log =
  order.borrow().to_vec();`) — 3 места; (2) `Cell<Vec<..>>` не работает
  (get требует Copy) — RefCell; (3) impl-методы + FN_RE = текстовый
  dup-риск → file-split; (4) cp считает и impl-стабы — дельта имён может
  быть меньше числа портов.
- **Бэкап**: pre_b196_20261218_0206 (zen_window_sync.rs + mod.rs +
  FINDINGS.md + GOAL.md + FUNCTION_QUEUE.md + RESTORE_HEAD 6a8253c);
  git-tracked файлы — pre-состояние = HEAD.

## B197 (2026-12-18): ZenLibrary.mjs layout/prefs family Q1332+Q1333+Q1334+Q1342+Q1350+Q1351 — 6 портов / 1 файл (zen_library.rs хвост; :126/:137/:144/:210/:308/:319)
- **Порты**: hidden_tabs (:126, s=9 — getStringPref-шов с VERBATIM
  литералом «zen.library.hidden-tabs» + дефолт "" (константа :38);
  пайплайн split(",")→trim→filter(Boolean)→Set-семантика (уникальность +
  insertion-order — первая встреча побеждает)); rail_sections (:137, s=6 —
  Object.values-yield срез (прецедент B195 first_synced_window) + фильтр
  customizing || !hidden.has(id) с && SHORT-CIRCUIT (customizing true →
  hidden-нога НЕ выполняется, witness-счётчик); Q1332-результат host-wired
  в hidden_contains-шов); toggle_customizing (:144, s=7 — flip ПЕРВЫМ
  (порядковый witness), затем toggleAttribute("customizing", NEW) с
  VERBATIM-литералом, затем опциональная нога кнопки (None → шов НЕ
  запускается) с VERBATIM "checked"; обе ноги видят НОВОЕ значение);
  is_hidden (:210, s=4 — set isHidden: requestUpdate-шов ПЕРВЫМ, затем
  присваивание поля; SETTER-ONLY в оригинале — get-пары нет; потребители
  :884/:948); is_compact_mode (:308, s=7 — manager.preference && (hide-
  tabbar || single-toolbar): && и || SHORT-CIRCUIT цепочкой (двойной
  witness-счётчик), ОБА pref-литерала VERBATIM в порту);
  covers_window_buttons (:319, s=6 — ветка !isWindowsStyledButtons →
  !libraryOnRight; вторая нога onRight && !isCompactMode с &&
  SHORT-CIRCUIT (onRight false → Q1350-шов НЕ запускается)).
- **Исключения кластера (QUESTIONS.md, открытый вопрос #1)**: Q1343
  set activeTab (:215) + Q1344 get activeTab (:225) — get/set-пара одного
  канона active_tab; ранний порт active_tab (zen_library.rs:105, pre-queue
  эпоха) уже существует; аудит обе строки держит «canonical-name-
  collision; best body-sim=0.25/0.55 < 0.60; attribution unconfirmed».
  Q1349 get #libraryOnRight (:304) — коллизия с DONE Q1339 static
  libraryOnRight (:195 → library_on_right :122). Default: отложить все
  три (B138 name-only: две функции — одно имя); попытка механизма B195
  (второй файл + canonical-путь + citation R4) — следующий шаг по решению
  пользователя. Также отложены ранее: Q1331 getInstance, Q1340/Q1341
  connectedCallback/disconnectedCallback (DOM-lifecycle).
- **Аудит**: ×3 byte-identical; РОВНО 6 up-флипов (Q1332/Q1333/Q1334/
  Q1342/Q1350/Q1351), 0 down; DONE 801→807; NS 2412→2406; citation_r4
  574→580; simwinner/mirror/unique НЕ изменились (15/19/193) — дельта
  чисто цитационная. Атрибуция zen_library.rs:229/261/292/319/336/359.
- **compare-progress из корня**: 2655/1056-84-844/1799 (39.77%) — Rust
  +6 (все имена действительно новые уникальные; импли-стаб-ловушки B196
  здесь нет: zen_library.rs не содержит impl-блока с этими именами).
- **Тесты**: +42/6 НОВЫХ бинов (762→768; suite 5930→5972/0): по 7 на
  функцию — in-test эталон + точные литералы (pref-имена, "customizing"/
  "checked", "" дефолт) + чистота ×1000 + security + family-пины
  (hidden_tabs→rail_sections пайплайн-пара; toggle↔is_hidden
  flip-vs-assign асимметрия; is_compact↔covers seam-пара).
- **Врата**: fmt clean; check 119 (дельта-0); clippy 192 (дельта-0); cargo audit (3
  allowed — baseline) + deny ok; check-network 0 + self-test ok;
  originals 0/0; deepscan UNIQ==baseline8 True + DEEP_SCAN_BAD EMPTY.
- **Проба**: b197_probe.js (Node v24) PROBE_OK с первого прогона.
- **Уроки**: (1) E0308 Cell::new("") выводит Cell<&str> — нужен
  Cell::new(String::new()); (2) E0521 «borrowed data escapes» в
  RefCell<Vec> внутри FnMut-шовного замыкания — явный Vec::<String> +
  to_string(); (3) общий счётчик в эталон+порт вызовах purity удваивается
  — раздельные Cell; (4) tail-expression с RefCell::borrow() — снова
  E0597 (второй случай после B196 — правило: предварительный binding);
  (5) DEEP_SCAN_BAD поймал запрещённый CPS 0x394 (греческую заглавную
  дельту) в СВОИХ ЖЕ новых доковых строках (конструкция «check 119 +
  дельта-ноль» ×4 — заменена на «дельта-0»): deepscan в B195/B196
  выполнялся ДО доковых правок, поэтому их закоммиченные дельты содержат
  ту же конструкцию (UNIQ-гейт терпит 0x394 как baseline8-ключ; post-hoc
  правка коммитов не нужна) — ПРАВИЛО: deepscan перезапускать ПОСЛЕ всех
  доковых правок, наравне с dup-гейтом; (6) арифметику family-тестов
  сверять с truth-таблицей до прогона (covers: && !compact).
- **Бэкап**: pre_b197_20261218_0220 (zen_library.rs + mod.rs + доки +
  RESTORE_HEAD 9409245); git-tracked файлы — pre-состояние = HEAD.

## B198 (2026-12-18): ZenPinnedTabManager.mjs handler/getter family Q2990+Q2995+Q2997+Q3003+Q3004+Q3029 — 6 портов / 1 файл (pinned_tab_manager.rs хвост; :97/:139/:167/:213/:218/:1042)
- **Порты**: log (:97, s=6 — флаг-guard _canLog + VERBATIM-префикс
  «[ZenPinnedTabManager] » (пробел в хвосте перед интерполяцией) +
  template-интерполяция; НЕ flat — коллизия с common-ре-экспортом log
  (pgo_training) на уровне zen:: glob (прецедент B121/B172); канон
  zen::tabs::pinned_tab_manager::log); max_essential_tabs (:139, s=3 —
  чистый passthrough lazy-рида; определение геттера :29-33 (pref
  «zen.tabs.essentials.max», дефолт 12) — host-side, в порту СТРОКОВЫХ
  литералов нет); get_tab_state (:167, s=3 — SessionStore FFI-рид
  ПЕРВЫМ (порядковый witness), затем JSON.parse-шов; leading-# частность
  сброшена (B171)); on_reset_pin_button_mouse_over (:213, s=4 — поле
  _tabWithResetPinButtonHovered = Some(tab) ПЕРВЫМ, затем accel-нога
  получает EVENT (не tab!)); on_reset_pin_button_mouse_out (:218, s=4 —
  sublabel-нога (tab, false) ПЕРВЫМ (VERBATIM false), затем delete
  поля → None); expanded_sidebar_mode (:1042, s=5 — getAttribute
  «zen-sidebar-expanded» === «true» СТРОГОЕ сравнение (VERBATIM-литерал
  в порту; null/undefined/«TRUE»/«true » → false)).
- **Исключение кластера (QUESTIONS.md, открытый вопрос #2)**: Q2994
  get enabled (:135, s=3) — канон enabled занят ДВУМЯ портами
  (share/lib.rs:43 — тело-близнец ambient-рида; library/sections/
  media.rs:62 — иная форма); в оригинале 45 мест get enabled() —
  имя-масса. Default: отложен (третий top-level enabled усугубил бы
  zen:: glob-амбивалити — прецедент B167 NOTE).
- **Аудит**: ×3 byte-identical; РОВНО 6 up-флипов (Q2990/Q2995/
  Q2997/Q3003/Q3004/Q3029), 0 down; DONE 807→813; NS 2406→2400;
  citation_r4 580→586; simwinner/mirror/unique НЕ изменились
  (15/19/193). Атрибуция pinned_tab_manager.rs:122/141/154/176/198/221.
- **compare-progress из корня**: 2655/1060-84-848/1795 (39.92%) —
  Rust +4 (НЕ +6): log уже в множестве имён (pgo_training::log),
  expanded_sidebar_mode уже посчитан (impl-стаб mocks.rs:30 — cp
  считает pub fn везде, урок B196); действительно новые имена:
  max_essential_tabs/get_tab_state/on_reset_pin_button_mouse_over/
  on_reset_pin_button_mouse_out.
- **Тесты**: +43/6 НОВЫХ бинов (768→774; suite 5972→6015/0): 7-8 на
  функцию — in-test эталон + точные литералы (префикс-массив,
  «zen-sidebar-expanded», «true», false-литерал) + чистота ×1000 +
  security + family-пины (log↔zen_window_sync::log префикс-пара;
  mouse-over↔mouse-out round-trip поля; get_tab_state↔FFI-семейство).
- **Врата**: fmt clean; check 119 (дельта-0); clippy 192 (дельта-0);
  cargo audit (3 allowed — baseline) + deny ok; check-network 0 +
  self-test ok; originals 0/0; deepscan UNIQ==baseline8 +
  DEEP_SCAN_BAD EMPTY (после доковых правок — правило B197).
- **Проба**: b198_probe.js (Node v24) PROBE_OK с первого прогона.
- **Уроки**: (1) E0502 — замыкание не может читать поле под &mut
  borrow (порядок «set-first» Structural-гарантирован, прецедент
  B195/B197 — witness через эталонную модель); (2) Cell::get требует
  Copy — Cell<String>/Cell<Option<String>> → RefCell (третий случай
  после B197); (3) &Option<T> не имеет .copied() — *hovered_at;
  (4) purity-ассерты mouse-пары: порт и эталон видят разные точки
  (конечное состояние vs состояние на шве) — не сравнивать их
  напрямую; (5) E0689 ambiguous numeric — (i as i32).wrapping_mul(7).
- **Бэкап**: pre_b198_20261218_0231 (pinned_tab_manager.rs + mod.rs +
  доки + RESTORE_HEAD 44a6312); git-tracked файлы — pre-состояние = HEAD.

## B199 (2026-12-18): ZenSpaceManager.mjs small-logic family Q2744+Q2735+Q2784+Q2751+Q2768 — 5 портов / 1 файл (manager_getters.rs хвост; :2593/:2157/:3589/:2823/:3293)
- **Порты**: _should_change_to_tab (:2593, s=3 — leading-underscore
  СОХРАНЁН (конвенция модуля: _hovering_sidebar Q2666 /
  _cancel_swipe_animation Q2729 — DONE с подчёркиванием);
  !(pinned && hasAttribute("pending")) && !closing — && SHORT-CIRCUIT
  (pinned false → шов НЕ запускается, witness-счётчик) + VERBATIM
  «pending» в шове; optional-цепи host-side); set_animating_background
  (:2157, s=9 — leading-# сброшен (B171); три ambient-элемента
  host-side (слайс-вход); порядок итерации (witness), VERBATIM
  «animating-background», одно значение animating на все; пустой
  слайс → 0 вызовов); pinned_tab_count (:3589, s=3 — children.length
  host-side; порт несёт арифметику -1 в домене JS NUMBER (0 → -1 —
  НЕ usize); выход i64); fix_ctrl_tab_behavior (:2823, s=4 — leading-#
  сброшен; ctrlTab.uninit() ПЕРВЫМ + ctrlTab.readPref() ВТОРЫМ
  (порядковый witness); «Intentionally keep it as async!» —
  asyncness call-site wrapper'а, ноги синхронны); context_share_
  workspace (:3293, s=5 — || TRUTHINESS fallback (None/"" →
  activeWorkspace; «0» — truthy в JS и побеждает); gZenShareManager
  .shareSpace-нога host-side).
- **Кластер чист**: исключений нет (0 отложено); все 5 имён уникальны
  repo-wide (коллизии 0); flat re-export ×5 в spaces/mod.rs
  (underscore-префикс уже established: _cancel_swipe_animation /
  _hovering_sidebar).
- **Аудит**: ×3 byte-identical; РОВНО 5 up-флипов (Q2744/Q2735/
  Q2784/Q2751/Q2768), 0 down; DONE 813→818; NS 2400→2395;
  citation_r4 586→590 (+4) + done_unique 193→194 (+1 — одно имя
  прошло через unique-путь атрибуции); simwinner/mirror НЕ изменились
  (15/19). Атрибуция manager_getters.rs:1035/1060/1083/1098/1115.
- **compare-progress из корня**: 2655/1065-84-853/1790 (40.11%) —
  Rust +5 (все пять имён действительно новые уникальные —
  impl-стаб-ловушки нет); совпадения +5 (все пять JS-имен
  нормализуются в rust-имена).
- **Тесты**: +38/5 НОВЫХ бинов (774→779; suite 6015→6053/0): 7-8 на
  функцию — in-test эталон + точные литералы («pending»,
  «animating-background») + чистота ×1000 + security + family-пины
  (gate-семейство manager_getters; toggle-shape↔B197 toggle_customizing;
  container↔count пара; two-leg order↔B198 get_tab_state;
  share-модуль↔zen::share::enabled).
- **Врата**: fmt clean; check 119 (дельта-0); clippy 192 (дельта-0 —
  ПОСЛЕ исправления doc_lazy_continuation ×3: строка «/// - 1;»
  начиналась с дефиса → list-item (урок B197 повторён)); cargo audit
  (3 allowed — baseline) + deny ok; check-network 0 + self-test ok;
  originals 0/0; deepscan UNIQ==baseline8 + DEEP_SCAN_BAD EMPTY
  (после доковых правок — правило B197).
- **Проба**: b199_probe.js (Node v24) PROBE_OK с первого прогона
  (исправлена формула purity до прогона: (!pinned || !pending) &&
  !closing).
- **Уроки**: (1) doc_lazy_continuation — строка /// НЕ должна
  начинаться с «- » (list-item) — третий случай после B197/B198
  (правило: переносить код-фрагмент так, чтобы дефис не был первым
  символом строки); (2) E0596 — FnMut в цикле требует mut параметра;
  (3) should_close_window — 4-параметровая сигнатура (сверять перед
  family-вызовом).
- **Бэкап**: pre_b199_20261218_0241 (manager_getters.rs + mod.rs +
  доки + RESTORE_HEAD 6699825); git-tracked файлы — pre-состояние = HEAD.

## B200 (2026-12-18): ZenSpaceManager.mjs handlers/family Q2694+Q2757+Q2764+Q2770+Q2785 — 5 портов / 1 файл (manager_getters.rs хвост; :1312/:3007/:3194/:3314/:3593)
- **Порты**: handle_tab_before_remove (:1312, s=9 — guard
  !workspaceEnabled || !_isClosingWindow → return (оба — поля,
  host-входы; guard tripped → швы МОЛЧАТ, witness); VERBATIM
  «cmd_closeWindow»; JS null-chain → Option (None → doCommand
  пропущен, без паники — документированный host-wiring));
  update_all_tabs_containers (:3007, s=6 — leading-# сброшен (B171);
  #allPinnedContainers-рид + map({target})-конструкции host-side
  (слайс-вход); ONE-CALL композиция: шов получает ВСЕ хэндлы + флаг
  (даже пустой слайс — 1 вызов)); change_to_empty_tab (:3194, s=8 —
  leading-# сброшен; read ПЕРВЫМ (порядковый witness has → toggle →
  set), ОБА write несут ОДИН И ТОТ ЖЕ isEmpty; VERBATIM-литералы
  «zen-empty-tab» (read) + «zen-has-empty-tab» (write ×2));
  find_tab_to_blur (:3314, s=9 — ||-ЦЕПОЧКА short-circuit (witness:
  absent tab → 0 швов; shouldChange false → includes-шов НЕ
  запускается); && правая нога (_emptyTab — поле, falsy → исходная
  таба); family-пара с B199 _should_change_to_tab (real-порт как
  источник шва в тесте)); reorganize_tabs_after_welcome (:3593, s=9
  — children-рид host-side (слайс); FILTER-семантика в порту
  (isTab false → НЕ перемещается, witness) в порядке слайса;
  move_tab_to_workspace-lege — established-форма (sibling-порт);
  active_workspace ОДИН НА ВСЕ перемещения).
- **Кластер чист**: исключений нет; lambda-определения (Q2634
  onContainerDeleted, Q2688 cleanup — observer-callback форма)
  СОЗНАТЕЛЬНО вне кластера (head — const-arrow, не определение
  метода); все 5 имён уникальны repo-wide; flat re-export ×5.
- **Аудит**: ×3 byte-identical; РОВНО 5 up-флипов (Q2694/Q2757/
  Q2764/Q2770/Q2785), 0 down; DONE 818→823; NS 2395→2390;
  citation_r4 590→595 (+5 — чисто цитационная дельта);
  done_unique/mirror/simwinner НЕ изменились (194/19/15).
  Атрибуция manager_getters.rs:1142/1171/1192/1216/1255.
- **compare-progress из корня**: 2655/1070-84-858/1785 (40.30%) —
  Rust +5 (все новые уникальные); совпадения +5.
- **Тесты**: +40/5 НОВЫХ бинов (779→784; suite 6053→6093/0): 7-9 на
  функцию — in-test эталон + точные литералы («cmd_closeWindow»,
  «zen-empty-tab», «zen-has-empty-tab») + чистота ×1000 + security +
  family-пины (getElementById-литералы↔pinned_tabs_container;
  container-семейство; attribute-toggle↔B197/B199; should_change
  real-порт как шов; move-shape↔move_tab_to_workspace).
- **Врата (B200)**: fmt clean; check 119 (дельта-0); clippy 192
  (дельта-0, первый прогон чист); cargo audit (3 allowed — baseline)
  + deny ok; check-network violations 0 + self-test ok; originals
  porcelain+diff 0/0; deepscan UNIQ==baseline8 + DEEP_SCAN_BAD EMPTY
  (правило B197 — после доковых правок).
- **Проба**: b200_probe.js (Node v24) PROBE_OK с первого прогона.
- **Уроки**: (1) purity-модель должна включать None-ветку порта ИЛИ
  тест обязан идти по happy-path (handle_tab_before_remove: эталон
  ожидал doCommand, а None-шов его пропускал — исправлено швом
  Some(7)); (2) ||-short-circuit witness-счётчики — надёжный способ
  доказать порядок швов в Rust-порте; (3) check-duplicates поймал 4
  дубля СВОИХ ЖЕ строк доков — блок «Врата» B200 был дословной
  копией блока B198 (детектор работает по нормализованным строкам;
  ПРАВИЛО: шаблонные блоки доков уникализировать в каждой секции
  batch-специфичными деталями — переписано + перепроверено 0).
- **Бэкап**: pre_b200_20261218_0248 (manager_getters.rs + mod.rs +
  доки + RESTORE_HEAD 9663d4c); git-tracked файлы — pre-состояние = HEAD.

## B201 (2026-12-18): ZenGlanceManager.mjs predicate/util family Q1254+Q1255+Q1252+Q1273+Q1281+Q1300 — 6 портов / 1 файл (manager_accessors.rs хвост; :1123/:1137/:1054/:1549/:1746/:2152)
- **Порты**: can_close_glance (:1123, s=8 — leading-# сброшен (B171);
  !((animating && !onTabClose) || !currentBrowser || (animatingOpen &&
  !onTabClose) || duringOpening) — ||-цепочка blocked-ног над ЧЕТЫРЬЯМИ
  полями менеджера (host-входы, без швов); порт несёт НЕГАЦИЮ
  (witness: animating/animatingOpen/duringOpening блокируют кроме
  onTabClose; отсутствующий currentBrowser блокирует безусловно));
  check_permit_unload (:1137, s=4 — leading-# сброшен; FFI-вызов +
  деструктурирование { permitUnload } host-side; порт —
  документированная форвардинг-нога (SIDE-EFFECTING шов));
  clear_container_styles (:1054, s=5 — leading-# сброшен; read
  style.inset ПЕРВЫМ (порядковый witness read → remove → write),
  VERBATIM «style» (removeAttribute), inset ВОЗВРАЩАЕТСЯ к прочитанному
  значению (тот же String)); remove_parent_background (:1549, s=5 —
  leading-# сброшен; guard parentHasBrowser short-circuit (witness:
  guard false → шов МОЛЧАТ) + VERBATIM «zen-glance-background»);
  is_valid_glance_url (:1746, s=7 — leading-# сброшен; ||-цепочка
  ТРЁХ startsWith с VERBATIM-литералами «http»/«https»/«file»; NOTE:
  «http» — ПРЕФИКС «https» (вторая нога избыточна, но верна исходнику);
  чистый строковый предикат, без швов); is_glance_enabled_for_search
  (:2152, s=6 — leading-# сброшен; Services.prefs.getBoolPref-шов с
  VERBATIM «zen.glance.enable-contextmenu-search» + VERBATIM дефолт
  true в порту).
- **Кластер чист**: исключений нет; все 6 имён уникальны repo-wide;
  manager_accessors.rs БЕЗ impl-блоков (все pub fn top-level —
  FN_RE-риск B196 отсутствует); flat re-export ×6 в glance/mod.rs.
- **Аудит**: ×3 byte-identical; РОВНО 6 up-флипов (Q1254/Q1255/
  Q1252/Q1273/Q1281/Q1300), 0 down; DONE 823→829; NS 2390→2384;
  citation_r4 595→601 (+6 — чисто цитационная дельта);
  done_unique 194 / mirror_r2 19 / simwinner_r4 15 — все три
  СТАЦИОНАРНЫ (без дрейфа атрибуции).
  Атрибуция manager_accessors.rs:318/343/359/382/404/417.
- **compare-progress из корня**: 2655/1076-84-864/1779 (40.53%) —
  Rust +6 (все новые уникальные); совпадения +6.
- **Тесты**: +49/6 НОВЫХ бинов (784→790; suite 6093→6142/0): 8-9 на
  функцию — in-test эталон + точные литералы («style»,
  «zen-glance-background», «http»/«https»/«file»,
  «zen.glance.enable-contextmenu-search» + дефолт true) + чистота
  ×1000 + security + family-пины (gate-форма↔B199; FFI-forwarding↔
  B198 max_essential_tabs; attribute-seam↔B200; classList-guard↔B200;
  pref-seam↔B197 is_compact_mode (разные литералы)).
- **Врата (B201)**: fmt clean; check 119 (дельта-0); clippy 192
  (дельта-0; ловушку doc_lazy_continuation предвидел — ни одна ///
  строка не начинается с дефиса); cargo audit (3 allowed —
  baseline) + deny ok; check-network: 0 violations + self-test ok;
  originals porcelain+diff 0/0; deepscan: UNIQ==baseline8,
  DEEP_SCAN_BAD EMPTY (доки правлены ДО прогона — правило B197).
- **Проба**: b201_probe.js (Node v24) PROBE_OK (формула purity url
  исправлена до прогона: i % 5 < 3).
- **Уроки**: (1) security-тест startsWith-префикса: «h».repeat(N) НЕ
  начинается с «http» (нужен явный префикс «http» в длинной строке);
  (2) purity-формулы url-массива сверять с индексной арифметикой
  (пустая строка → false).
- **Бэкап**: pre_b201_20261218_0257 (manager_accessors.rs + mod.rs +
  доки + RESTORE_HEAD 226015e); git-tracked файлы — pre-состояние = HEAD.

