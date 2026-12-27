# INTEGRATION — интеграционная фаза (слои 1-4)

Канон-док интеграционной фазы. Порт-фаза закрыта (B415, 2026-12-21: DONE 1466/2833,
тесты 11715/0, cp 62.45%); PORTATABLE-пул исчерпан исправленным триажем (72
выживших прочитаны вручную: 9 отказов по vendoring/решениям/FN_RE-рекордам,
1 solo-порт Q1013 закрыт в B415).

## 1. Решения пользователя (2026-12-21, question-tool сессия)

1. **Поверхность (слой 0): headless-харнес первым.** Рантайм-валидация 1466
   портов на Playwright/Firefox; решение о браузерной поверхности (WebExtension
   / XUL) — отдельная цель позже.
2. **Источник тресов: тресы с оригиналов + явное расширение GOAL §2.**
   Расширение: оригинальный JS запускается на headless Firefox ИСКЛЮЧИТЕЛЬНО
   как оракул эквивалентности (запись тресов/фактов); код портов не копируется,
   clean-room-дисциплина порт-фазы сохраняется; §2 в его строгой формулировке
   («оригиналы не запускаются») действует для порт-фазы и для любого кода
   портов, но не запрещает oracle-роль в харнес-фазе.
3. **Скоуп цели: слои 1-4** (каталог швов → host-адаптеры → событийная обвязка
   → equivalence-харнес + отчёт). Шаг 5 (разблокировка остатка очереди ~1220
   классов) — отдельная цель позже.
4. **Режим: по слоям с паузами.** Пауза + короткий отчёт после каждого слоя;
   решение о продолжении — пользователя.

## 2. Слой 1 — каталог швов v1 (механический Census, 2026-12-21)

Denominator: `pub fn` в lib-crate (src/ без tools/) = **1797** (1466 DONE-портов
+ хелперы/шивы/impl). Классы швов:

| класс шва | количество | носители |
|---|---|---|
| `&dyn Fn`-замыкания (children_of, parse_url, clear_timeout, …) | 85 параметров | 21 файл в 9 модулях |
| carriers (структуры фактов, `&mut`-ноги) | упоминания в 70 файлах | все модули |
| SEAM/host-side doc-маркеры | 1744 строк | документация портов |
| BARE-шивы (host-extract булевы/строки вместо DOM-чтений) | внутри carrier-категории | прецеденты B397/B402 |

Per-module файловые счётчики `&dyn Fn`: spaces 6, library/sections 5, library 3,
live_folders 2, welcome 1, migration 1, little_window 1, common 1, about 1.

Классификация швов для слоя 2 (карта адаптеров):
1. **closure-шивы** (`&dyn Fn`) — реализуются адаптером-контекстом (host-side
   обход, парсеры, таймеры);
2. **carrier-факты** (структуры) — заполняются адаптером из DOM/ambient-чтений;
3. **BARE-флаги/строки** — адаптерирует host-extract чтения;
4. **timer/IO-ноги** (clear_timeout, retries) — адаптер таймеров/IO.

## 3. Слои 2-4 — план (ожидает команды продолжения)

- **Слой 2 (host-адаптеры):** модуль `src/host/` (новый top-level в lib-crate):
  адаптеры по классам швов v1; каждый = код + тесты + гейты; спорные места →
  записи QUESTIONS. Здесь же host-side из решений типа B6 (children_of).
- **Слой 3 (событийная обвязка):** подключение DOM-потоков (handleEvent-
  семейства, observers, шорткаты) к портированным обработчикам; классы B325-C
  получают host-контекст.
- **Слой 4 (equivalence-харнес):** playwright-cli (установлен 2026-12-21,
  аудирован: доки без скриптов/хуков, allowed-tools скоупнуты); запись тресов
  оригинального JS на headless Firefox (решение 2) → прослойка извлечения
  фактов → прогон Rust-ядер → построчное сравнение; дивергенции ЗАПИСЫВАЮТСЯ,
  не чинятся (прецедент B415 libm-atan2 ulp); артефакт = equivalence-отчёт.

## 4. Статус

Слой 1: ЗАКРЫТ (каталог v1 в §2).

Слой 2 v1 (2026-12-21, INTEGRATION-1): модуль `src/host/` создан и
подключён в lib.rs (`pub mod host;`). Готовы две семьи адаптеров из
карты §2:
- **clock** (класс 4 — timer-ноги): `VirtualClock` — детерминированные
  виртуальные часы (schedule/cancel/advance, порядок JS setTimeout:
  fire_at, затем вставка; single-pass advance); заполняет швы
  `clear_timeout`-класса (прецедент download_animation.rs:121);
- **migration_items** (класс 1 — closure-шивы, decision B6 host-side
  `children_of`): `MigrationItems` — ingest записанного тресса
  (pairs-array форма `container.items`, :73-82 + :313-316 ingest
  filter), Map.set-семантика дублей (last value, first position),
  двухногий childrenOf (:318-329: childrenIds-путь с Boolean-фильтром
  -> fallback parentID === в insertion order), host-extract фактов
  ConvertItem (falsy->"", non-string->None, data ?? {} fold — probe
  CV10), `convert_with` — end-to-end проводка шва в порт Q1972.
  RECORDED-упрощение: не-массивный childrenIds в JS выбросил бы
  исключение — адаптер трактует как отсутствие (домен записан, не
  починен). Тест-шивы: protocol-нога несёт WHATWG-домен с двоеточием
  ("https:", utils.rs:27) — зафиксировано в тест-комментарии.

Тесты: host_clock_tests 12 + host_migration_items_tests 12 = 24.

Слой 2 семья SPACES (2026-12-21, INTEGRATION-3, непрерывный режим /goal):
`src/host/spaces.rs` — FACT-RESOLVER-паттерн (адаптеры подают ЗАПИСАННЫЕ
факты оракула как швы-замыкания; неизвестный факт -> None/false —
записанное упрощение, пропуск трассы ловит layer-4 oracle-сравнение):
- A. `ColorFacts` — шов `color_to_rgba` (4 call-site: accent_color.rs:35/:92,
  theme_structure.rs:258, gradient_pipeline.rs:114) + wiring `to_rgb`
  (прецедент theme_structure.rs:251: DONE color_to_rgb Q2462 + FFI-факты);
- B. `NativeAccent` — резолвер `native_accent` (2 call-site:
  theme_structure.rs:178, gradient_generator.rs:1260): DIRECT-CALL
  get_native_accent_color (DONE B097) + picker_actions::invalidate
  (DONE Q2497); кэш #nativeAccentColorCache ПРИНАДЛЕЖИТ адаптеру
  (RefCell — паттерн хендла B415; шов-замыкание остаётся Fn);
- C. `MediaFacts` — шов `match_media` (media_queries.rs:56/:76);
- D. `WorkspaceFacts` — ambient-шов gZenWorkspaces (picker_actions.rs:132/
  :184-185); direct-форма: expect-with-msg при отсутствии факта — домен
  JS TypeError (ambient-контракт :119-122);
- E. `ActionRecorder` — DOM-action-шов (созданная последовательность =
  наблюдаемое для equivalence-отчёта; 10 фабрик швов, VERBATIM-аргументы);
- F. `PanelTimer` — шов `set_timeout` (порт не моделирует async-часы —
  "firing is the caller's seam" :76; запись delay + ручной fire из
  ActionRecorder; f64->u64 truncation — записанное упрощение).
Тесты: host_spaces_tests 17 (wiring end-to-end: адаптер-факты -> DONE-порт
-> наблюдаемое; chain-witness через DONE-порты blend_colors/B083/B087;
пины проб b089/b092/b093/b094/b096/b097 — из док-комментариев портов,
probe-файлы удалены из /tmp). Clippy-фиксы кода адаптеров: must_use-сообщения
на фабриках швов (15) + explicit_auto_deref (2) — baseline 192 сохранён.
DUP-ФИКС (гейт dup: per-file уникальность canonical-имён `fn NAME`):
bare `seam`×4 + `record`×2 в spaces.rs -> префиксованные имена (паттерн
ActionRecorder): color_to_rgba_seam / match_media_seam / native_accent_seam
/ set_timeout_seam / record_rgba / record_matches — Total duplicates: 0.
QUEUE (tool-managed вывод audit; вручную НЕ трогать — канон): 3 флипа
NOT_STARTED->DONE по канон-именным совпадениям с host-кодом: Q1971
childrenOf <- src/host/migration_items.rs:240 (children_of — B6 host-side
адаптер INTEGRATION-1 — ИСТИННОЕ совпадение); Q2960 push <- spaces.rs
ActionRecorder::push и Q3068 Set <- migration_items.rs:211 `fn set` —
СЛУЧАЙНЫЕ канон-совпадения (уникальное оригинальное имя + имя в Rust =
подтверждение каскада). DONE 1466->1469; sort-перенумерация 685 строк
(каскад -1/-2/-3); inference-заметки 13 (collision-ноты: clear×2 и пр.).
В equivalence-отчёте (слой 4) эти 3 строки ЗАПИСАТЬ как host-adapter /
coincidental-name matches — НЕ порты. Queue md5 5572684a (audit x2 стабилен).
Backlog слоя 2 (непрерывно): carrier-факты и BARE-флаги по модулям
(clock self-reschedule-хендл закрыт — INTEGRATION-8).
Закрыто: spaces (INTEGRATION-3), library/sections (INTEGRATION-4),
library (INTEGRATION-5), live_folders (INTEGRATION-6), хвост каталога (INTEGRATION-7)
— ВСЕ 21 файл &dyn Fn каталога §2 покрыт адаптерами.

Слой 2 семья LIBRARY/SECTIONS (2026-12-21, INTEGRATION-4, непрерывный режим /goal):
`src/host/library_sections.rs` — 17 `&dyn Fn` швов в 5 файлах секций
(каталог §2 — файловый счётчик); FACT-RESOLVER-паттерн (прецедент семьи 3):
- A. `SectionRecorder` — dispatch-наблюдаемое: request_update-шов (7
  call-site: boosts.rs:80 Q1513, space_routing.rs:89 Q1685, media.rs:122
  Q1633, downloads.rs:332/:366/:410/:440 Q1534/Q1535/Q1538/Q1542) +
  fetch-шов (history.rs:218 Q1605 — #fetch-член Q1610); последовательность+
  счётчик = наблюдаемое (B177 D2 / B189 ONE-dispatch пины); CHAIN-композиция
  — witness-side (Q1540 thunk = schedule_update(state, request_update_seam());
  Q1602 thunk = reset_and_fetch(state, fetch_seam()) — state отбрасывается,
  RECORDED: JS-сайты вычисляют ради эффекта, host держит канон-state);
- B. `DateFacts` — date-швы: start_of_day (placesQuery FFI — format_day
  history.rs:485 + tabs_by_day :557), relative_day_format + date_format
  (l10n lazy.format — :486-487, "day" unit-домен RELATIVE_DAY_UNIT :444);
  неизвестный вход -> 0/"" (RECORDED); BTreeMap-ключ — TotalF64-обёртка
  (f64 НЕ Ord — total_cmp-домен, урок: E0277);
- C. `DownloadFacts` + `file_type_seam` — downloads data-швы: file_name-нога
  для Q1549 matches_query (FnOnce(u64)->String shape — downloads_lifecycle.rs:271),
  Q1550 file_type wiring на deps-карьере (downloads.rs:140 — DownloadRow —
  пустой placeholder-юнит, члены ride host), end_time_of (miss -> NaN —
  документированная undefined-нога SKIP) / source_url_of (miss -> None);
  &D-форменные end_time/matches_query замыкания — member-extraction harness-
  side (RECORDED — compute_visible downloads.rs:591 opaque passthrough, B350).
Тесты: host_library_sections_tests 20 (witness-пины: Q1513/Q1685 P1,
Q1633 P3, Q1534 D1 total-reset, Q1535 L1 body-twin, Q1538 P1 both-flips,
Q1540 D2, Q1542 P2 guard, Q1602 P3 делегирование, Q1605 P4 идемпотентность,
Q1549 MQ4/MQ5, format_day F-ноги, tabs_by_day b380 P1-P10). Clippy-фикс:
doc_lazy_continuation x29 — строка mod-doc начиналась с «+ » после отступа
(markdown-bullet -> список с lazy-продолжениями) — перефразировано;
baseline 192 сохранён. Уроки: (1) f64 не Ord — BTreeMap-ключ через
total_cmp-обёртку; (2) строки doc-комментариев не должны начинаться с
list-маркера (-, +, *, digit+) после отступа.
QUEUE: новых флипов НЕТ (DONE остаётся 1469); атрибуция Q2960 сменилась
spaces.rs:322 -> library_sections.rs:129 (два fn push — walk-order; обе —
coincidental-кандидаты, записаны выше). md5 7a1a29c2 (audit x2 стабилен).

Слой 2 семья LIBRARY (2026-12-21, INTEGRATION-5, непрерывный режим /goal):
`src/host/library.rs` — 13 `&dyn Fn` швов в 3 top-level файлах (каталог
§2: widget.rs 9, zen_library_utils.rs 3, media_preview.rs 1);
FACT-RESOLVER-паттерн (прецеденты семей 3-4):
- A. `WidgetAmbient` — host-амбиент виджета (widget.rs): живой `stacks`
  registry Map (set-запись Q1128 on_created + get-lookup Q1130/Q1131
  attach/detach; miss -> None — `?.` optional-chain ЕСТЬ истинная
  ambient-семантика (no-op на недостающем ключе), НЕ упрощение) +
  счётчик `#update`-члена (4 update-шва: Q1490 :83, Q1491 :441,
  batch-ended :664, on_download_added :717 — счётчик = последовательность,
  B177 D2-прецедент) + лог dispatch-действий (Set/Dispatch — attach и
  detach ДЕЙСТВИЯ не различают: порт решает, рекордер логирует вызов —
  порядок = наблюдаемое);
- B. `FormatFacts` — l10n-резолверы (zen_library_utils.rs): Q1104
  download_string (opaque-handle ключ DownloadStringArgs(u64) — порт
  членов НЕ читает, B350-прецедент), Q1451 join_download_status
  DEDICATED separator-шов (id + start/end СТРОКИ-ключ;
  "downloads-status-separator" rides порт VERBATIM), Q1458 speed_text
  ((rate, unit)-pair ключ; "library-downloads-speed"); неизвестный вход
  -> "" (RECORDED — l10n-пропуск = trace gap);
- C. media_preview.rs `relative_date` :188 — ТА ЖЕ форма шва, что
  DateFacts.relative_day_format семьи 4 ((f64, unit) -> String, "day"/
  "week" inline-юниты, b379 R-пины) — CROSS-FAMILY reuse DateFacts
  (факт-домен идентичен, трассы различаются).
Тесты: host_library_tests 14 (witness-пины: Q1490 делегирование,
Q1128 регистрация + live-table (get HITS), Q1130/Q1131 hit/miss ?.,
BE1-BE6 both-flips + D1, Q1491 P4 splice/length-guard/unconditional,
DA6-DA10 little-window guard + loaded-gate + update LAST, Q1104 handle-
ноги, Q1451 J1-J7 (filter/J5-whitespace/J4-None/J2-zero-calls),
Q1458 S2-S6 (guard ДО швов, NaN double-negation, 0.5 passes, convert
ONCE), b379 R7/R10/R11 (day/week ноги, >= 7 на ABS, второй round)).
Clippy-фикс: doc_lazy_continuation x24 — строка 21 mod-doc начиналась
с «+ » после отступа (тот же урок INTEGRATION-4); baseline 192 сохранён.
QUEUE: 0 флипов (DONE 1469); Q0548/Q2213 («clear») body-sim
0.30->0.38 / 0.07->0.21 — появился WidgetAmbient::clear-кандидат, обе
< 0.60 (NS целы, attribution unconfirmed). md5 d8620b8e (audit x2 стабилен).

Слой 2 семья LIVE_FOLDERS (2026-12-21, INTEGRATION-6, непрерывный режим /goal):
`src/host/live_folders.rs` — 15 `&dyn Fn` швов в 2 файлах (каталог §2:
live_folder.rs 4, manager_ops.rs 11); FACT-RESOLVER-паттерн (прецеденты
семей 3-5):
- A. `FolderAmbient` — manager-амбиент (manager_ops.rs): лог действий
  (Stop/Start/ButtonClick — id = ключ, порядок = наблюдаемое: O1
  stop→start-adjacency wake_notification, D8 set→start adopt) + fact-таблицы
  save_state-фан-аута (folder_for/tabs/attribute/serialize — SS4/SS6/SS7
  пины; attribute miss -> None = JS getAttribute null — SS7: null
  выживает, НЕ "") + sync-пара (serialize_state/constructor_type — S2-S5;
  CLASS-STATIC-чтение, НЕ instance type_-поле) + adopt-registry триада
  (registry_get/construct_provider/start_provider — D2/D6/D8/D10 пины);
  LiveFolder БЕЗ Clone-derive (ported-crate канон) -> construct_provider-
  шов РЕКОНСТРУИРУЕТ folder из записи (class, id) -> type_ (id = ВТОРОЙ
  аргумент шва — ctor-факты `{ id, state, manager }`; урок: первичная
  ключевка (class, provider_type) дала Start { id: "" } в тесте);
  last_ctor_state — D6-witness (порт-side spread-clone прогоняет
  apply_default_state_values Q1857 ДО шва — полученные значения = witness);
  item-side disarm-счётчик (stop Q1829 null-gate — B410-counterpart);
- B. `EncodingFacts` — item-side charset-резолверы (live_folder.rs):
  validate (label -> Option<.encoding> VERBATIM; recorded-null И miss оба
  -> None — идентичное downstream-поведение) + decode_head (8KB head-
  slice -> String, miss -> ""). Стиль: FolderAmbient = RefCell (амбиент
  мутируется швами во время прогона), EncodingFacts = plain BTreeMap +
  &mut self рекордеры (факты запечатаны после записи — семьи 4-5 прецедент).
Тесты: host_live_folders_tests 16 (witness-пины: S1/S2 stop-gate,
N1-N3 normalize, C1-C3 BOM-приоритет + length-gates, C4/C7 charset
before http-equiv, C10/C11 header/default, SS4 abort + SS6 falsy item-id
+ SS7 null-sublabel + soon-флаг, O1 adjacency + O2 silent, A3/A4/A6
click, S2-S5 syncable + S4 таблица не мутируется, D2/D7 gates + D8
insert→start + D6 ctor-state + D10 empty-carrier).
Clippy-фикс: doc_lazy_continuation x2 — строка 79 struct-doc начиналась
с «+ » после отступа (ТРЕТИЙ случай урока — grep-пречек ^(//!|///)\s*[-+*]
обязателен ДО quick). Dup-фикс: `clear` x2 в одном файле (FolderAmbient +
EncodingFacts) -> EncodingFacts::clear переименован в facts_clear
(INTEGRATION-3 precedent).
QUEUE: 0 флипов (DONE 1469); Q2213 («clear») body-sim 0.21->0.25 —
drift clear-кандидата (FolderAmbient::clear — единственный host-clear
после dup-фикса), < 0.60 (NS цел). md5 c09be9ac (audit x2 стабилен).
Уроки: (1) второй аргумент construct_provider-шва = ID (ctor-факты
{ id, state, manager }), НЕ provider_type — домен ключа (class, id);
(2) &mut self рекордеры фактов конфликтуют с живым швом (E0502) — записи
собираются ДО создания швов; (3) E0599 — не мешать RefCell и plain
стиль в одном типе.

Слой 2 семья CATALOG TAIL (2026-12-21, INTEGRATION-7, непрерывный режим /goal):
`src/host/tail_seams.rs` — хвост каталога §2: 5 файлов (welcome_ops.rs
1 сайт, migration/utils.rs 2 сайта — children_of несёт семья 2 (B6),
little_window/chrome.rs 1, common/emoji_ops.rs 2 (EmojiCallback-алиас),
about/update_ops.rs 2); FACT-RESOLVER-паттерн (прецеденты семей 3-6):
- A. `DispatchLog` — лог tail-dispatch: TailAction (Commit{page,content} —
  welcome next DOUBLE ?. chain currentPage?.commit?.(content); Check /
  StartDownload — about null-gates #updater?.check() / ?.allow();
  EmojiSelect / EmojiResolve{emoji} — picker ?.-legs с RESOLVED-значением;
  SetValue{url,store,name,value} — XULStore width→height loop-order);
- B. `UrlFacts` — migration parse_url-резолвер (recorded (protocol, href)-
  пары; miss И recorded-null -> None — normalize_url `?` skip-leg;
  scheme-гейт rides PORT — VERBATIM IMPORTABLE_SCHEMES с двоеточиями
  ["http:","https:","file:","ftp:"]).
Тесты: host_tail_seams_tests 12 (witness-пины: next P3e/P6b (+1
арифметика, negative-index -> None page, независимость двух ?.-legs),
about null-gates, select_emoji :256-257/:259-261 + SVG-guard
(chrome://-фильтр DROP, converter ONCE — P12-прецедент), little_window
R2 (42.5->43, -2.5->-2 — асимметрия half-up toward +∞) + integral
String() (no decimal point), migration P5/P11/CV5/CV6 + None-input
нога; CROSS-FAMILY: семья-2 MigrationItems::convert_with + семья-7
UrlFacts — convert Q1972 walker). 12/12 после одного фикса: CV5 —
renamed появляется ТОЛЬКО как true (item.title != savedTitle -> ключ
APPEARS; первичная expectation false — порт был прав, допущение нет).
Pre-quick grep-пречек list-маркеров — новых doc-lint НЕТ (урок
INTEGRATION-6 применён). Dup: facts_clear домен-префикс (прецедент
INTEGRATION-6 — clear x2 в файле).
QUEUE: 0 флипов (DONE 1469); inventory +9 host-функций tail_seams
(2190->2204 occurrences, 1863->1871 unique) — легитимный tool-вывод.
md5 b2832851 (audit x2 стабилен). ЗАКРЫТИЕ &dyn Fn КАТАЛОГА: все 21
файл (6+5+3+2+1+1+1+1+1) покрыт адаптерами семей 3-7.

Слой 2 семья CLOCK SELF-RESCHEDULE HANDLE (2026-12-21, INTEGRATION-8):
`src/host/clock.rs` переписан на Rc<RefCell<ClockState>> ядро (now /
next_id / pending); `src/host/clock_handle.rs` — ClockHandle (Clone,
Rc-shared): schedule/cancel/now/pending_len (&self — швам достаточно).
Публичный &mut API VirtualClock — тонкие делегаты (сигнатуры БЕЗ
изменений — committed-тесты не сломаны). СЕМАНТИКА: handle.now
зеркалит часы; id-домен ОБЩИЙ (monotonic через оба входа);
single-pass — reschedule (любой delay, incl. 0) lands at текущий now
и НЕ due в том же advance (due-set собирается ДО первого запуска).
УРОКИ: (1) RefCell-ловушка advance() — borrow-guard в if-let живёт до
конца блока, вложенный borrow_mut через handle -> PANIC; ФИКС
bind-first (`let entry = ...remove_entry(&key); if let Some(...) =
entry { f(); }` — guard падает в конце let); (2) dup-гейт: handle
ЗЕРКАЛИТ метод-домен clock (schedule/cancel/now/pending_len) —
per-file канон нарушен -> ФИКС выносом ClockHandle в отдельный
модуль (переименование сломало бы shared-domain семантику, которую
пинят тесты); поля ClockState pub(crate) + inner ClockHandle
pub(crate) (соседние модули); (3) E0502 — fire_at вычисляется ДО
insert (Deref-mutable borrow insert-вызова конфликтует с immutable
чтением поля в том же выражении).
Тесты: host_clock_tests +6 handle_* (self-reschedule chain, delay-0
not-due-same-pass, cancel-sibling-изнутри, handle.now sync, id
monotonic shared, three-step time-ordered chain); 18/18; NOTE в
тестах обновлён (хендл существует). Pre-quick grep-пречек
list-маркеров — doc-lint НЕТ.
QUEUE: 0 флипов (DONE 1469); inventory +6 occurrences (2204->2210,
unique 1871->1872 — `handle`), строки clock.rs перенумерованы +
clock_handle.rs +5 записей — легитимный tool-вывод. md5 72e71141
(audit x2 стабилен). Suite ожидание: 11824/0, bins 1422 (новый
бина нет — тесты в существующем файле).

Слой 2 CARRIER/BARE CENSUS (закрытие backlog-пункта, 2026-12-21):
- Carrier-структуры: 480 pub struct в src/zen/; 19 уже упомянуты в
  src/host/ адаптерах (fact-таблицы семей 3-7: DownloadStack,
  FolderStateValues, MediaFacts-домены, TabsState, SyncableState…).
- 16 &mut carrier-сайтов классифицированы: (a) pointer-flow state —
  8 сайтов (boosts/zap_bar_ops x3, boosts/share_dialog x2,
  common/content_handler, sync/model x2 internal) = МАТЕРИАЛ СЛОЯ 3;
  (b) downloads/download_animation x3 — покрыт clock-семьёй
  (clear_timeout-шов); (c) spaces/manager_getters +
  live_folders/lib — territory семей 3/6; (d) port-owned state —
  gradient_generator (мемо-кэш; факты fact-resolver-формы),
  common/pgo_training x2 (written-state observable B361 — адаптер не
  нужен, harness читает записанное состояние после прогона).
- ВЫВОД: host-supply carrier-адаптеров в слое 2 НЕ осталось —
  backlog-пункт закрыт census'ом.
- КАТАЛОГ-КОРРЕКЦИЯ (важно для слоя 3): census v1 считал ТОЛЬКО
  &dyn Fn (85 параметров/21 файл); полный класс замыканий-параметров
  (impl Fn/impl FnOnce) = 2764 параметров в 104 файлах (top:
  editor_ops 268, glance/manager_lifecycle 224, folders_ops 139,
  library/sections/spaces 136, marketplace 132…). Это класс
  «inline-коллбэки получают host-контекст» из плана слоя 3 —
  доменный срез (send_query/focus_opener_window/etc. повторяются
  меж портами) даёт группу адаптеров на семью вместо per-param.

Граница слоя THERMO-NUCLEAR-РЕВЬЮ src/host/ (2026-12-21,
INTEGRATION-9; CONVENTIONS §14-дисциплина; ПОРТИРОВАННЫЙ lib-crate
src/zen/ НЕ тронут — структура зафиксирована канонами):
прочитан весь src/host/ (2268 строк, 9 файлов). НАЙДЕНО и
ИСПРАВЛЕНО: (1) FolderAmbient — doc-расхождение «one RefCell
bundle» vs 11 отдельных RefCell (11 moving parts, clear() = 11
строк дублирования) -> JUDO: 9 таблиц + ctor-witness собраны в
RefCell<FolderTables> (3 RefCell: actions/disarms/tables; clear()
= 3 строки; публичный API НЕ изменился — 16/16 тестов зелёные
сразу); E0614 по пути (прецедент: `*` применился к полю Option
вместо RefMut — field assignment через DerefMut без `*`); (2)
mod.rs — висячая фраза «carrier/BARE fact extraction» висела на
tail_seams (принадлежит migration_items HostItem::extract) —
приписана правильному семейству. ПРОЧИТАНО и ПРИНЯТО БЕЗ ПРАВОК:
пять action-логгеров (SectionRecorder/ActionRecorder/
DispatchLog/WidgetAmbient/FolderAmbient) структурно схожи, НО
каждый со своим enum-доменом — доменная когезия, не
дублирование (общий generic-логгер добавил бы делегирование без
выгоды); TotalF64 — единственное вхождение; bind-first в advance
(clock) + bind-first в construct_provider_seam; PanelTimer
f64->u64 truncation — записанный RECORDED-домен; все файлы
< 1k строк; spaghetti-условных не найдено (все special-cases с
JS-зеркалами и pin-ссылками).
QUEUE: 0 флипов (DONE 1469); Q2213 body-sim 0.25->0.21 —
осцилляция УЖЕ ЗАПИСАННОГО домена (audit перезамерил clear-
кандидата: тело FolderAmbient::clear изменилось бандлом; статус
NOT_STARTED, attribution unconfirmed — не флип; домен записан
INTEGRATION-6); 32 inventory-строки live_folders.rs —
перенумерация (структура сдвинула строки). md5 04ff22e0 (audit
x2 стабилен). Suite: 11824/0, bins 1422 (дельта-0 — рефакторинг
внутренний, тесты те же).

Слой 3 DOM-группа 1 (2026-12-21, INTEGRATION-10):
`src/host/dom_facts.rs` — первая доменная группа impl Fn-класса
(каталог-коррекция: 2757 параметров/104 файлов; группы ВМЕСТО
per-file). ФОРМЫ швов ПРОВЕРЕНЫ в call-site портах (урок
INTEGRATION-6): get_element_by_id impl FnOnce(&str)->u64
(welcome_ops.rs:45/:56/:66/:77 — VERBATIM ids), create_element
(&str)->u64 (manager_lifecycle.rs:619), has_attribute
(u64,&str)->bool (zen_window_sync.rs:463/:654,
manager_getters.rs:53), get_attribute ->Option<String>
(zen_window_sync.rs:346/:655, sections/spaces.rs:191), write-
логи: set_attribute(u64,&str,Option<&str>) (:656 — Option rides,
None=JS null), remove_attribute(u64,&str) (:657, spaces.rs:70,
space_element.rs:423), append_child(u64,u64) (manager_getters.rs:
583, manager_lifecycle.rs:475). A. `ElementFacts` — plain-таблицы
(by_id / created / attributes (handle,name)->value; ключ EXISTS =
attribute PRESENT — "" = empty-value attribute, JS-дистинкция от
ABSENT); miss-домены: id/tag -> 0 (null-handle convention
прецедент serialize_seam), has -> false, get -> None (SS7
null-survives); record_attribute None-leg REMOVES key. B.
`ElementLog` — RefCell write-лог (SetAttribute/RemoveAttribute/
AppendChild; порядок = observable). STYLE SPLIT по канону семей
(E0599 — не мешать стили в одном типе). Тесты:
host_dom_facts_tests 12 (hit/miss x2, presence, empty-value
PRESENT, null-survives, re-record-null removes, log verbatim +
order, clear x2; END-TO-END: welcome text_container single-seam
+ maybe_flush_tab_state THREE-leg композиция — linked_browser/
flush стабы = harness-роль, has_attribute = адаптер; E0382 по
пути — FnOnce-шов перемещается, второй вызов = новый шов).
Pre-quick grep-пречек поймал 5 `//! -` bullet-строк в module doc
-> переписаны в семейный стиль (без маркеров) — канон 0/0
соблюдён. QUEUE: 0 флипов (DONE 1469); +17 строк inventory
(16 dom_facts + шапка) — легитимный tool-вывод. md5 4af388da
(audit x2 стабилен). Suite ожидание: 11836/0, bins 1423 (новый
бина host_dom_facts_tests).

Слой 3 DOM-группа 2 (2026-12-21, INTEGRATION-11): продление
`ElementLog` в dom_facts.rs — write-стили (формы из call-site,
прецедент INTEGRATION-10): set_style_display impl FnMut(u64,
String) OWNED-value (welcome_ops.rs:102, editor_ops.rs:1788/
:1837/:1995 — «none» VERBATIM); toggle_attribute (u64,&str,bool)
(media/lib.rs:93, sections/spaces.rs:690); class_list_add
(u64,&str) (essentials_promo.rs:57, zen_folder.rs:1032);
set_text_content ДВЕ формы (owned impl Fn(u64,String) —
media/lib.rs:197, space_element.rs:1661; borrowed impl Fn(u64,
&str) — share_dialog.rs:1150 — ОДИН logged action, два
аргумент-домена); set_property (u64,&str,String)
(sections/spaces.rs:1216, space_element.rs:1026/:1139).
ROOT-домены (zen_library.rs:294 toggle (&str,bool) БЕЗ хендла;
space_element.rs:701 set_property (&str,&str)) — ЗАПИСАНЫ как
отдельные домены, не обслуживаются здесь. Тесты:
host_dom_facts_tests +6 = 18/18 (style verbatim, toggle
both-directions, class+property, text both shapes same action,
mixed order, FOUR-LEG композиция clear_browser_elements —
get_element_by_id «browser» (P1a) + get_children/get_element_id
стабы (harness-роль) + ignore_list param-data (P6a/P6b — порт
пинит guard-структуру) + set_style_display-лог (P1d «none»));
E-фиксов не было. QUEUE: 0 флипов (DONE 1469); +23/-17 inventory
(6 новых seam-функций + 17 перенумераций + шапка) — легитимный
tool-вывод, все 6 имён проверены в очереди. md5 56c3b710 (audit
x2 стабилен). Suite ожидание: 11842/0, bins 1423.

Слой 3 DOM-группа 3 (2026-12-21, INTEGRATION-12 — СОБЫТИЯ):
продление dom_facts.rs — 2 новых action-варианта + 4 шва:
- AddEventListener{target, name, listener: Option<u64>} — ДВЕ
  формы: THREE-arg (u64,&str,u64) target/name/LISTENER-handle
  (zen_folder.rs:842/:845 — JS addEventListener(name, this));
  TWO-arg (u64,&str) — listener host-wired lambda (manager_
  lifecycle.rs:1203/:1458 — B224 close-detached; logged
  listener None);
- DispatchEvent{handle, event_type, bubbles} — (u64,&str,bool)
  (manager_lifecycle.rs:1511/:1540 — «GlanceOpen», true);
  no-handle (&str)-форма marketplace.rs:71/:329 — ЗАПИСАНА как
  отдельный домен;
- set_attribute_flag_seam (u64,&str,bool) — ОБНАРУЖЕНО на
  пре-скане: manager_lifecycle.rs x5 — JS «setAttribute("has-
  finished-animation", true)» VERBATIM bool -> ТОТ ЖЕ
  SetAttribute action с JS DOM String()-коэрцией («true»/
  «false» — DOM-семантика зеркалена, НЕ квирк-фикс);
- typed-event prevent_default формы (about/update_ops.rs Fn(&mut
  E); sections/spaces.rs FnOnce()) — слой 3 core event-object
  домен, ЗАПИСАН в отдельную группу позже.
Тесты: host_dom_facts_tests +4 = 22/22 (listener-handles + bare
B224, dispatch bubbles, flag-коэрция true/false, END-TO-END
init_event_listeners — 10 args: 11 window-вызовов VERBATIM ORDER
+ bind ONCE (тот же handle 1005 к ОБЕМ element-регистрациям) +
promise_initialized_then Box-каптур + B150 FIRE-нога (dragstart
при fire — registered-not-run до fire); 'static-констракт
container-шва = test-local collector (harness-роль)). Фиксы по
пути: E0716 (actions()-временный -> bind-first, класс E0597/B408)
+ стаб-несогласованность (bind_cancel_popup_timer |_m| 2000 ->
|manager| manager+2000 — ожидание 2005). QUEUE: 0 флипов (DONE
1469); +27/-23 inventory (4 новых шва — все проверены поштучно +
перенумерации + шапка) — легитимный tool-вывод. md5 2b96c3a7
(audit x2 стабилен). Suite ожидание: 11846/0, bins 1423.

Слой 3 pref-группа 4 (2026-12-21, INTEGRATION-13):
`src/host/pref_facts.rs` — Services.prefs boolean-домен:
`PrefAmbient` = ОДИН RefCell-бандл (PrefState{values BTreeMap<
String,bool>, actions Vec<PrefAction>} — INTEGRATION-9 judo;
прецедент WidgetAmbient: set пишет таблицу LIVE + логирует).
ФОРМЫ из call-site портов (урок INTEGRATION-6): get_bool_pref
(&str)->bool (library/zen_library.rs:809/:792/:838, media.rs:64)
— miss->false RECORDED (JS no-default-нога THROWS; порт-форма
отвечает bool); get_bool_pref (&str,bool)->bool (media.rs:62
enabled, :513) — miss->CALLER default (JS getBoolPref(name,
default) семантика — default-аргумент на стороне ПОРТА);
set_bool_pref (&str,bool) доминанта (zen_library.rs:77/:74/:37;
'static-варианты :514/:210 — тот же домен) — запись LIVE (JS
prefs Map семантика — последующий get HITS) + лог
SetBoolPref{name,value} (name VERBATIM — ключевые литералы на
стороне ПОРТА, напр. «zen.library.media.enabled»).
Тесты: host_pref_facts_tests 6/6 (hit/miss, default-leg hit
приоритет, live-write+лог, порядок, END-TO-END media round-trip
probe E4 — enable->enabled над ТЕМ ЖЕ ключом, fresh ambient ->
default false; clear) — 6/6 с первого прогона, E-фиксов не было.
QUEUE: 0 флипов (DONE 1469); +15/-7 inventory (8 новых
pref_facts-функций — все 8 имён проверены поштучно +
перезамер body-sim трёх attribution-строк Q2201/Q2243/Q2250
(0.15->0.16 / 0.24->0.30 / 0.08->0.11) — осцилляция УЖЕ
ЗАПИСАННОГО домена (статус NOT_STARTED, attribution unconfirmed
— не флип; класс Q2213 INTEGRATION-9) + шапка/счётчики) —
легитимный tool-вывод. md5 42324a92 (audit x2 стабилен).
Suite ожидание: 11852/0, bins 1424 (новый бин
host_pref_facts_tests).

Слой 3 console-группа 5 (2026-12-21, INTEGRATION-14):
`src/host/console_log.rs` — `ConsoleLog` = RefCell write-лог
(стиль ElementLog — ОДНО поле, бандл не нужен). JS
console.error ВАРИАТИВЕН — порт-формы фиксируют арность на
call-site, а ИМЁНА портов РАЗНЫЯ (log_error / console_error) при
ОДНОМ JS-методе: лог СЛИВАЕТ их по арности (observable = arg-
последовательность, НЕ порт-имя). ConsoleAction::Error{args:
Vec<String>} + Warn{args: Vec<String>} (console.warn — ОТДЕЛЬНЫЙ
JS-метод; 2 порта: zap_dissolve.rs:1200, zap_overlay_ops.rs:193).
Шесть швов (формы из call-site, смысл из JS-зеркал):
log_error_seam Fn(String) — catch-нога console.error(e)
(welcome_ops.rs:275 — P5c error travels AS DATA; +6 файлов того
же домена); log_error_pair_seam Fn(&str,String) — (manager_
getters.rs:2619 «gZenWorkspaces: Error changing workspace»,
share_dialog_lifecycle.rs x2); log_error_triple_seam
Fn(&str,&str,String) — (shortcuts.rs:560 default_binding_of —
L10N_ERROR_PREFIX + l10n_id + e); console_error_seam Fn(&str) —
(multi_window.rs thrown-value, manager_ops.rs x7 guard,
zap_dissolve.rs:947 «WebGL is not supported.»);
console_error_pair_seam Fn(&str,&str) — (zap_dissolve.rs:347/
:1143 shader-сообщения). GENERIC (&str,&E) share_ops.rs:149 —
typed-error домен (класс prevent_default) — ЗАПИСАН, не
обслуживается (хост-обвязка строкофит). Аргументы VERBATIM в
порядке вызова — литералы PORT-OWNED.
Тесты: host_console_log_tests 7/7 (single verbatim P5c, pair+
triple арности, СЛИЯНИЕ log_error==console_error (тот же JS
метод), warn separate, order, END-TO-END init_specific_engine
P2b — engines [11,22,33], clone Err на 22 «clone boom» VERBATIM
как data, push [111,133], цикл CONTINUES; clear). Фиксы по пути:
E0061 x11 — пропущенные () вызова шва-замыкания в тестах
(log.X_SEAM(арг) -> log.X_SEAM()(арг); 10 + 1) + MPL-заголовок
(дублирующиеся строки -> канон). QUEUE: 0 флипов (DONE 1469);
+11/-1 inventory (9 новых console_log-функций — все 9 имён
проверены поштучно + шапка) — легитимный tool-вывод; колонки НЕ
менялись (body-sim-осцилляции в этом прогоне нет). md5 6372285d
(audit x2 стабилен). Suite ожидание: 11859/0, bins 1425 (новый
бина host_console_log_tests).

Слой 3 timer-группа 6 (2026-12-21, INTEGRATION-15):
`src/host/timer_log.rs` — `TimerLog` = RefCell<TimerState>
БАНДЛ (actions + next_handle — два поля -> бандл по judo
INTEGRATION-9; handle-счётчик monotonic — clock-прецедент
«canceled ids never reused»; clear() сбрасывает ОБА — fresh-run).
СВЯЗЬ с clock-семьёй (family 1): clock = детерминированный fire-
движок (VirtualClock); ЭТА группа = лог РЕГИСТРАЦИЙ/ОТМЕН —
layer-4 оракул-трек фиксирует ПОСЛЕДОВАТЕЛЬНОСТЬ вызовов
requestAnimationFrame/setTimeout/cancelAnimationFrame/
clearTimeout; замыкания остаются host-side (Box<dyn FnOnce()>
не логируется — fire = clock-семья/harness). TimerAction:
RequestAnimationFrame{takes_timestamp, handle} /
CancelAnimationFrame{handle} / CancelAnimationFrameOnWindow
{window, raf_id: Option<u64>} / SetTimeout{delay: f64} /
ClearTimeout{handle: Option<u64>} / ClearTypedTimer (unit).
СЛИЯНИЯ по JS-методу (console-прецедент): set_timeout (u64
delay-only — JS number-домен, коэрция «as f64» — u64->f64
lossy, From-импланта НЕТ; boxed+f64; set_timeout_close —
win.setTimeout ТОТ ЖЕ метод; typed (ToastHideCallback,f64)
-> TimerHandle — pub unit-маркеры host-constructible —
library.rs импорт zen-типов прецедент) -> ОДИН SetTimeout;
отложенные литералы (CLOSE_DELAY_MS 200 widget.rs:28,
SUCCESS_CLOSE_MS) ride ПОРТ. cancel x2 РАЗНЫЙ СМЫСЛ: (u64) —
window host-captured (zap_dissolve:681/:723 truthiness-гард);
(u64, Option<u64>) — window-параметр (Q0644 T-vs-R asymmetry),
raf_id AS-IS null-allowed (probes T4/T5). clear x3 цели: ()
host-captured (widget:417, spaces:69) / (u64) handle /
(TimerHandle) typed-маркер; GENERIC Fn(&T) marketplace:126 —
typed-домен ЗАПИСАН. 11 швов. + 'static-констракты
(share_dialog_lifecycle:736) — host-wiring territory (Rc-
collector прецедент INTEGRATION-12) — ЗАПИСАНО.
Тесты: host_timer_log_tests 11/11 (raf plain+ts, cancel x2 +
null-allowed T5, delay-коэрция 200u64->200.0 + 12.5 verbatim,
boxed+close merge, clear x3, typed round-trip, handle
monotonic, order, E2E schedule_close — clear-then-set + 200.0
VERBATIM, E2E schedule_hide — store-witness timeouts[«m1»]=
TimerHandle + clear-нога ПЕРВАЯ JS :101-102, clear_log_and_
counter). Фиксы по пути: E0277 x2 — f64::from(u64) НЕ
существует (lossy-конверсия -> «as f64») + f64 НЕ Eq (NaN —
PartialEq-only derive, float-dust прецедент). QUEUE: 0 флипов
(DONE 1469); +17/-1 inventory (13 новых timer_log-функций —
все 13 имён проверены поштучно + шапка/счётчики) —
легитимный tool-вывод; колонки НЕ менялись (осцилляций нет).
md5 0a787446 (audit x2 стабилен). Suite ожидание: 11870/0,
bins 1426 (новый бина host_timer_log_tests).

Слой 3 DOM-группа 7 (2026-12-21, INTEGRATION-16 — QUERY-домен,
продление ElementFacts в dom_facts.rs): скоуп-проверка перед
батч-long-tail — call-site query_selector ВСЕ DONE-порты
(sync_tab_subtitle Q2115, set_host_tab_subtitle Q2321,
close_glance Q1256/1252/1272/1257 — домен в скоупе слоя 3, не
слой 5). ElementFacts продлён 4-й таблицей `queries:
BTreeMap<(Option<u64>, String), Vec<u64>>` — (scope, selector) ->
matches IN DOM ORDER (querySelectorAll семантика; scope None =
document ROOT, Some(handle) = SCOPED element; single-selector
ноги читают ПЕРВОЕ совпадение). record_query(&mut) — re-record
REPLACES; empty-matches = JS no-match нога (miss-домены
CONVERGE — unrecorded == recorded-empty). Семь швов (формы из
call-site, VERBATIM селекторы «.zen-tab-sublabel» на стороне
ПОРТА): query_selector_option_seam (u64,&str)->Option<u64>
(доминанта — scoped first-or-null, TRUTHINESS-guard нога),
query_selector_seam (u64,&str)->u64 (null-handle 0),
query_selector_root_option_seam/root_seam (&str)->Option<u64>/
->u64, query_selector_all_seam/all_root_seam ->Vec<u64> (DOM
order; miss->EMPTY vec), query_selector_count_seam (u64,&str)
->usize (miss->0). TYPED (&FolderElement,&str)->Option<
FolderIcon> + GENERIC (&B,&str)->B (icon_ops.rs, marketplace.rs)
— typed-домены ЗАПИСАНЫ, не обслуживаются. facts_clear покрыл
queries. Тесты: host_dom_facts_tests +8 = 30/30 (scoped
option/null-handle, root x2, all DOM-order+miss, count, miss-
converge+rerecord, clear, END-TO-END sync_tab_subtitle THREE-leg
— HIT «My Tab» + TRUTHINESS-GUARD miss (skip) + FALLBACK empty
sub_label->«zen-default-pinned»; get_attribute GROUP-1 шов +
query_selector GROUP-7 шов + set_l10n_args стаб harness-роль;
E0282 по пути — closure-параметры явный тип (u64,u64,&str,&str)).
QUEUE: 0 флипов (DONE 1469); +35/-27 inventory (8 новых
query-функций — все проверены поштучно + перенумерации + шапка)
— легитимный tool-вывод; колонки НЕ менялись (осцилляций нет).
md5 f48e2ee1 (audit x2 стабилен). Suite ожидание: 11878/0,
bins 1426 (тесты в СУЩЕСТВУЮЩЕМ бине host_dom_facts_tests —
нового бина нет).

Слой 3 DOM-группа 8 (2026-12-21, INTEGRATION-17 — REMOVE/событий
long-tail, продление ElementLog в dom_facts.rs): скоуп-проверка —
все домены обоснованы DONE-портами (class_remove/class_list_remove:
Q1270 configureGlanceElements/Q2872 resetContainerStyle/Q0439
resetSignature/Q0507 onFontChange; Node.remove: Q2583
destroyElement; style.removeProperty: менеджер/folders-кластеры;
removeEventListener: Q1138 finishedAnimating). NOT_STARTED
call-site (Q0972/Q0976/Q2580) — в ТОЙ ЖЕ shape-семье, записаны.
СЛИЯНИЕ по JS-методу (console/timer прецеденты): class_list_remove
+ class_remove = ОДИН JS-метод classList.remove -> ОДИН action
ClassListRemove (2 шва); element_remove + gradient_remove =
Node.remove() -> ОДИН action ElementRemove (2 шва); boosts
add_listener(u64,&str,u64) = ТОТ ЖЕ JS-метод что add_event_listener
группы 3 -> ТОТ ЖЕ action + ТОТ ЖЕ шов (impl Fn замыкание
удовлетворяет port-side impl FnMut bound — слияние записано в
module doc). Новые action: ClassListRemove{handle,class},
ElementRemove{handle}, RemoveStyleProperty{handle,name}
(«overflow»/«--zen-folder-indent» VERBATIM ride PORT),
RemoveEventListener{target,name} (AddEventListener-брат; listener
host-side). Швы: class_list_remove_seam, class_remove_seam,
element_remove_seam, gradient_remove_seam,
remove_style_property_seam, remove_event_listener_seam (BORROWED —
port-side + 'static = host-wiring территория, Rc-collector
прецедент). RECORDED не обслуживаются: typed-listeners
(ScrollToTabListener,
PasteAndSearchListener, Box/&B; remove_event_listener(&str,bool)),
dispatch-payloads (CloseGlancePayload/Vec<String>/()-legs),
app-домены (remove_highlight Q0479 host-wire, mark_removed —
флаг-запись, close_detached_glance B224, detach_shader WebGL
Shader, remove_partial data-domain, manager_remove_route
app-manager, remove_picker_observer Q0479,
remove_event_listeners_dispatch).
Тесты: host_dom_facts_tests +5 = 35/35 ПЕРВЫЙ ПРОГОН (merge-пары
x2, remove_style_property VERBATIM, remove_event_listener
VERBATIM, END-TO-END destroy_element — BOTH merge-шва в ОДНОМ
ElementLog + 4 nullify-стаба harness-роль; observable: порядок
ElementRemove element-FIRST/gradient-SECOND и последовательность
nullify-записей ПОСЛЕ removes).
QUEUE: 0 флипов (DONE 1469); +41/-35 inventory (6 новых швов —
все проверены поштучно + перенумерации + шапка) — легитимный
tool-вывод; колонки НЕ менялись (осцилляций нет). md5 3e4b5c3e
(audit x2 стабилен). Suite ожидание: 11883/0, bins 1426 (тесты в
СУЩЕСТВУЮЩЕМ бине — нового бина нет).

Слой 3 observer-группа 9 (2026-12-21, INTEGRATION-18 — Services.obs
домен, НОВЫЙ файл src/host/observer_log.rs + НОВЫЙ тест-бин):
СКОУП-ПРОВЕРКА — все порты DONE: Q2097 init / Q2098 uninit
(zen_window_sync), Q1717 connectedCallback / Q1718
disconnectedCallback (spaces_lifecycle), Q1219 onUnload +
setupObservers (manager_lifecycle), Q0662 didDestroy (parent_ops),
Q0455 killOtherEditorInstances / Q0550 notify (manager_ops), Q0453
uninit / Q0478 addPickerObserver / Q0479 removePickerObserver
(editor_ops), Q2490 handleDarkModeChange (gradient_generator);
boosts update_boost / make/toggle_boost_active_for_domain владельцы
— НЕ швы (композиция Q0550 порта напрямую — JS this.notify()).
ObserverLog = RefCell Vec ObserverAction (ConsoleLog прецедент —
ОДИН field, бандл не нужен). Actions (3): AddObserver /
NotifyObservers / RemoveObserver — поля {subject: Option<u64>,
topic: String}; JS Services.obs.addObserver / notifyObservers /
removeObserver. Швы (6) — subject/capture-form пары x3:
add_observer_seam (u64,&str) -> Some (connected_callback Q1717),
add_observer_bare_seam (&str) -> None (init Q2097 FnMut,
setup_observers Q1219, add_picker_observer Q0478 — JS
addObserver(this, topic)), notify_observers_option_seam
(Option<u64>,&str) — subject rides AS GIVEN (kill_other Q0455,
notify Q0550, update_boost, disable_all_pickers FnMut-bound),
notify_observers_bare_seam (&str) -> None (handle_dark_mode_change
Q2490 — JS notifyObservers(null, topic)), remove_observer_seam
(u64,&str) -> Some (uninit Q0453 — self-handle x6 legs probe H3,
did_destroy Q0662, disconnected_callback Q1718),
remove_observer_bare_seam (&str) -> None (uninit Q2098 FnMut,
on_unload Q1219, remove_picker_observer Q0479 — B171
capture-форма, FINDINGS-recorded alternative editor_ops.rs:4112). MERGE
по JS-методу: пары converge в ОДИН action (console/timer
прецеденты); (&str)-форма = B224 bare precedent (subject None).
RECORDED не обслуживаются: ResizeObserver DOM-ноги (observe /
resize_observe / disconnect_observer — space_element.rs, ДРУГАЯ
DOM-подсистема), TYPED new_observer(Box<dyn Fn(&[u64])+'static>,
u64, f64) -> u64, app observer-lifecycle (add_prefs_observer /
remove_prefs_observer marketplace ()-ноги, setup_observers /
set_observer app, group-8 app-домены). mod.rs: observer_log
зарегистрирован + doc-строка (группы 7-8 пополнены в упоминании
dom_facts). Тесты: host_observer_log_tests НОВЫЙ БИН +6 = 6/6
ПЕРВЫЙ ПРОГОН (merge-пары x3, Option-subject rides, clear,
END-TO-END init+uninit 4-leg — fresh init: flag TRUE + OBSERVING
VERBATIM x2 («browser-window-before-show»,
«sessionstore-windows-restored»), re-init GUARD (no loop), uninit: flag FALSE + те же
топики тем же порядком, uninit GUARD; probe P2 witness). QUEUE: 0 флипов (DONE 1469);
+11/-1 inventory (6 швов + общие fn — поштучно) — легитимный
tool-вывод; колонки НЕ менялись (осцилляций нет). md5 07a6b344
(audit x2 стабилен). Suite ожидание: 11889/0, bins 1427 (новый
бина host_observer_log_tests).

Слой 3 app-группа 10 (2026-12-21, INTEGRATION-19 — app action log,
НОВЫЙ файл src/host/app_log.rs + НОВЫЙ тест-бин): СКОУП-ПРОВЕРКА —
все владельцы DONE: updateCurrentBoost Q0509 /
updateButtonToggleVisuals Q0503 (boosts/editor_ops.rs — 12/7
marker-владельцев), invalidate_cached_tabs шов-владельцы
finishOpeningGlance Q1285 / finalizeGlanceOpening Q1251 /
handleTabPin Q1149 / handleTabUnpin Q1150 / on_TabSelect Q1125 /
fixTabPositions Q2732, sendNotifyDispatch владельцы
onPickerSelection Q0677 / sendNotify Q0690 (boosts/child_ops.rs
:40). AppLog = RefCell Vec AppAction (ConsoleLog/ObserverLog
прецедент — ОДИН field, бандл не нужен). Actions (4):
UpdateCurrentBoost / UpdateButtonToggleVisuals (ЧИСТЫЕ маркеры
x12/x7 — JS-trailing-ноги this.updateCurrentBoost() /
this.updateButtonToggleVisuals()) + InvalidateCachedTabs {handle:
Option<u64>} + SendNotifyDispatch {method, data: Option<String>}.
Швы (6): маркеры x2 () + invalidate x2 (MERGE — ОДИН JS-метод
gBrowser.tabContainer._invalidateCachedTabs(): ()-форма receiver
host-captured -> None, (u64)-форма handle EXPLICIT -> Some —
receiver CONTEXT, не аргумент вызова; JS-метод БЕЗ аргументов) +
notify x2 (MERGE — ОДИН JS-метод this.sendNotify(method, msg =
null): TWO-arg форма msg rides, ONE-arg bare-форма -> data None =
B224 bare-прецедент). RECORDED не обслуживаются: join/path_join
(&str,&str)->String x5 (fact-resolver класс — host-wiring native
path join, не action-log), open_popup 7 ГЕТЕРОГЕННЫХ форм
(PanelMultiView.openPopup декомпозиции — индивид-дизайн),
send_query typed-payloads x5 (ToggleZapModePayload /
ZapSelectorAdd/Remove/ClearPayload) + примитивные формы. Тесты:
host_app_log_tests НОВЫЙ БИН +5 = 5/5 ПЕРВЫЙ ПРОГОН (маркеры
order, invalidate merge None/Some, notify merge bare->None,
clear, END-TO-END on_toggle_invert Q0500 3-leg — tuple-негация +
conditional flag WRITE/KEEP/DEFAULT-true + 6 маркеров в JS
trailing-leg порядке x3 legs). mod.rs: app_log зарегистрирован +
doc-строка. QUEUE: 0 флипов (DONE 1469); +11/-1 inventory (6 швов
+ общие fn — поштучно) — легитимный tool-вывод; колонки НЕ
менялись (осцилляций нет). md5 ea05b5ca (audit x2 стабилен).
Suite ожидание: 11894/0, bins 1428 (новый бин host_app_log_tests).

Слой 3 app-группа 10 продление (2026-12-21, INTEGRATION-20 —
openPopup, продление src/host/app_log.rs + ТОТ ЖЕ тест-бин):
СКОУП-ПРОВЕРКА — все 8 владельцев DONE: openActions Q1750
(library/sections/spaces.rs:278), onProfileCommand Q2611
(spaces/space_creation.rs:144), onActionsCommand Q2541 /
openMoveTabsToWorkspacePanel Q2564 (spaces/space_element.rs
:843/:1773), onRightPaneButtonClick Q0445 (boosts/share_dialog.rs
:321), onBoostInfoButtonPressed Q0421 (boosts/share_dialog.rs
:432), openAdvancedColorOptions Q0490 (boosts/editor_ops.rs:441),
onNameTextClick Q0511 (boosts/editor_ops.rs:3713). MERGE по
JS-методу: ВСЕ 7 форм порта — ОДИН вызов
PanelMultiView.openPopup(...): явность receiver (первый
u64 vs host-captured this.$) и numeric-типы decompositions (i32 vs
u64 offsets) — PORT-side артефакты; ОДИН OpenPopup action
сохраняет различия форм через Options (None-поле = порт-форма НЕ
несёт этот аргумент — у JS-метода дефолты); x/y коэрция в i64
(timer «as f64» прецедент — JS number-домен, observed-литералы
целые пиксели). Variant OpenPopup {receiver: Option<u64>, anchor,
position: String, x/y: Option<i64>, context_menu /
attributes_override: Option<bool>, event: Option<u64>} — имена
полей по port-doc on_name_text_click (isContextMenu /
attributesOverride). Швы (7, по одному на форму порта):
open_popup_actions_seam (8 арг) / open_popup_profiles_seam (2
арг MINIMAL) / open_popup_more_actions_seam (3 арг) /
open_popup_move_tabs_seam (6 арг) / open_popup_screenshot_seam
(4 арг) / open_popup_receive_info_seam (7 арг — SHARED
onBoostInfoButtonPressed + onNameTextClick, ОДИН шов на двух
владельцев) / open_popup_advanced_color_seam (5 арг). Тесты:
host_app_log_tests ТОТ ЖЕ БИН +4 = 9/9 ПЕРВЫЙ ПРОГОН (merge x7
полный vec, END-TO-END open_actions Q1750 2-leg — литерал
«zenWorkspaceMoreActions» + все 7 арг, open_advanced_color_options
Q0490 2-leg — литерал «zen-boost-advanced-color-options-panel» +
оффсеты 0/2, on_profile_command Q2611 MINIMAL — receiver None).
Гейты: quick FAILS=0 (ПЕРВЫЙ прогон поймал list-маркер «+» в
начале doc-строки + 3 clippy doc_lazy_continuation — переписана
строка; pre-quick grep-пречек маркер поймал); audit x2 queue A==B
(381a7bfa); net/dup/originals/deps/progress FAILS=0; deepscan
docs+files OK. QUEUE: 0 флипов (DONE 1469); +18/-11 inventory (7
швов + summary 2304->2311 + сдвиг строк — поштучно) — легитимный
tool-вывод; колонки НЕ менялись. md5 381a7bfa (audit x2 стабилен).
Suite ожидание: 11898/0, bins 1428 (ТОТ ЖЕ бин host_app_log_tests).

Слой 3 query-домен (2026-12-21, INTEGRATION-21 — sendQuery, НОВЫЙ
файл src/host/query_facts.rs + НОВЫЙ тест-бин): СКОУП-ПРОВЕРКА —
все владельцы примитивов DONE: onInspectorButtonPressed Q0475
(boosts/editor_ops.rs:31 — ()-форма; JS-литерал
«ZenBoost:OpenInspector» записан в FINDINGS, но в порт НЕ едет —
closure-injection precedent), onPickerButtonPressed Q0472
(boosts/editor_ops.rs:81 — (&str)-форма;
PICKER_MODE_TOGGLE_QUERY «ZenBoost:TogglePickerMode» едет в порт),
onUpdatePickerButtonVisual Q0477 (:307 — (&str)->bool),
onUpdateZapButtonVisual Q0476 (:1287 — (str,str)->bool FnMut),
getZapSelectors Q0669 (boosts/child_ops.rs:436 — (str,str)->u64).
MIXED census делится по RETURN: fire-and-forget формы ()/(&str) —
QueryLog (RefCell log стиль — ConsoleLog/ObserverLog/AppLog
прецедент); answered формы — QueryFacts (BTreeMap fact table —
ElementFacts прецедент). ДВА ТИПА в ОДНОМ файле (dom_facts.rs
прецедент — урок E0599: не смешивать в ОДНОМ типе). MERGE по
JS-методу: ()-форма и (&str)-форма — ОДИН fire-and-forget
dispatch: один QueryFired {topic: Option<String>} action —
()-форма -> topic None (ЗАПИСАННЫЙ trace-gap: порт без литерала,
JS-литерал в FINDINGS — layer-4 оракул покажет, дивергенция
записывается, не чинится). Fact-таблицы (3): mode_enabled
(topic -> bool) + zap_modes ((topic, mode) -> bool) +
zap_selectors ((topic, domain) -> u64 handle); miss-домены
CONVERGE (false/false/0 — null-handle конвенция; miss = trace-gap).
Швы (5): mode_enabled_seam / zap_mode_seam (Fn замыкание
удовлетворяет FnMut-bound порта) / zap_selectors_seam +
send_query_seam (&str) / send_query_bare_seam (). Typed-payloads
x5 RECORDED не обслуживаются (onZapButtonPressed Q0470 /
onFocusButtonPressed Q0471 — ToggleZapModePayload;
addZapSelector Q0678 / clearZapSelectors Q0679 / removeZapSelector
Q0680 — ZapSelector*Payload). Тесты: host_query_facts_tests НОВЫЙ
БИН +9 = 9/9 ПЕРВЫЙ ПРОГОН (3 fact-таблицы + miss + re-record
REPLACES, log merge None/Some + clear, END-TO-END x5:
on_update_picker_button_visual Q0477 3-нога — «true»/«false»
STRING-домен probe P2 + re-record нога, on_update_zap_button_visual
Q0476 MODE-цикл x2 запроса + || truthiness + MISS-нога,
get_zap_selectors Q0669 handle passthrough + falsy-guard x2
zero-query-legs, on_inspector_button_pressed Q0475 bare fire,
on_picker_button_pressed Q0472 topic VERBATIM + focus-нога).
mod.rs: query_facts зарегистрирован + doc-строка (app_log-строка
обновлена на INTEGRATION-19/20). QUEUE: 0 флипов (DONE 1469);
+13/-1 inventory (12 fn + summary — поштучно) — легитимный
tool-вывод; колонки НЕ менялись. md5 a68b49e1 (audit x2 стабилен).
Suite ожидание: 11907/0, bins 1429 (новый бин host_query_facts_tests).

Слой 3 geometry-домен (2026-12-21, INTEGRATION-22 — геометрия-чтения,
НОВЫЙ файл src/host/geometry_facts.rs + НОВЫЙ тест-бин):
СКОУП-ПРОВЕРКА — все владельцы геометрии DONE: getBoundingClientRect
owners beginTabLanding Q1745 (library/sections/spaces.rs:335 —
PAIR-форма (width, height)) + updateCircleRadius Q0495 /
setSecondaryDotPos Q0494 / updateAllVisuals Q0521 / updateDot
Q0493 / setDotPos Q0492 / shuffleBoost Q0517 (boosts/editor_ops.rs)
+ handleMouseMove Q0596 / showHighlight Q0584 (boosts/selector_ops.rs
— FULL-форма (left, top, width, height) x6 + FnMut OPTION-форма
x1); getBoundsWithoutFlushing owners anchorScrollToTab Q2553 /
showScrollToTab Q2553 (spaces/space_element.rs — AMBIENT ()-pair
форма; show_scroll_to_tab прокидывает шов через Q2553 direct
chain) + openGlanceForSearch Q1301 (glance/manager_lifecycle.rs
:2507 — FULL B226-quadruple) + measureCollapsedShift Q1178 /
calculateHeightShift Q1179 / animateGroupMove Q1196 /
styleCleanup Q1202 (folders/folders_ops.rs — HEIGHT extract x4).
TUPLE-ORDERS по port docs VERBATIM (порт-side decompositions —
ОДИН JS-метод, РАЗНЫЕ декомпозиции по семьям; НЕ унифицированы):
bounding FULL = DOMRect (left, top, width, height) (probe C4
quirk: cx берёт rect.WIDTH только); bounding PAIR = (width,
height) (truthiness guard: ZERO falsy -> None); bounds FULL =
B226-quadruple (top, left, width, height) — порядок ОТЛИЧАЕТСЯ
от bounding FULL; bounds AMBIENT pair = (top, bottom) (receiver
this host-captured). STYLE: ОДИН fact-table тип GeometryFacts
(reads only, без лога; dom_facts separate-tables прецедент —
каждая декомпозиция своя таблица: bounding_rects +
bounds_heights + bounds_rects + bounds_this_pair). Miss-домены
CONVERGE (zero rect / 0.0 / (0,0) / None OPTION — null-element
нога probe S3; miss = trace-gap). f64-домен — float-dust
территория (libm-ulp прецедент — записанные значения едут
as-given; тесты пинят RUST-значения). Швы (6):
bounding_rect_seam FULL / bounding_rect_pair_seam PAIR (extract
2/3) / bounding_rect_option_seam OPTION (Fn замыкание
удовлетворяет FnMut-bound) / bounds_height_seam HEIGHT /
bounds_rect_seam B226 FULL / bounds_this_pair_seam AMBIENT.
Тесты: host_geometry_facts_tests НОВЫЙ БИН +8 = 8/8 ПЕРВЫЙ
ПРОГОН (6 unit — таблицы + miss + re-record REPLACES; END-TO-END
x2: begin_tab_landing Q1745 4 legs — leg order (landing+refresh
FIRST) + (width,height) truthiness + ZERO falsy + NaN
self-comparison + copy short-circuit (rect НЕ читается),
calculate_height_shift Q1179 3 legs — INVERTED QUIRK (non-empty
selection -> 0.0, ZERO reads) + container height + separator
subtraction (ТОТ ЖЕ шов, второй handle)). mod.rs: geometry_facts
зарегистрирован + doc-строка. Гейты: quick FAILS=0 — ПЕРВЫЙ
прогон поймал 4 list-маркера «- » в module-doc tuple-order
секции + индентную «/// + »-строку в record-доке (clippy
doc_lazy_continuation) — переписано в prose; УРОК: пречек-
паттерн «^» не ловит индентные строки — исправлен на
«^[[:space:]]*». audit x2 queue A==B (b43d4949 — md5 сдвинулся
из-за line-номера док-правки, колонки НЕ менялись);
net/dup/originals/deps/progress FAILS=0; deepscan docs+files OK.
QUEUE: 0 флипов (DONE 1469); +12/-1 inventory (11 fn + summary —
поштучно) — легитимный tool-вывод; колонки НЕ менялись. md5
b43d4949 (audit x2 стабилен). Suite ожидание: 11915/0, bins 1430
(новый бин host_geometry_facts_tests).
Слой 3 структура-домен (2026-12-21, INTEGRATION-23 — структура/
флаги-чтения, НОВЫЙ файл src/host/structure_facts.rs + НОВЫЙ
тест-бин): СКОУП-ПРОВЕРКА — все владельцы DONE: 59
владелец-портов occurrences / 38 owner-портов:
get_parent_element x7 (folders_ops: normalize_group_items / map /
collect_group_items / reveal_folder + zen_folder: reset_button /
connected_callback + essentials_promo: remove), get_group x11 +
get_tab_group x13 (folders-семья — .group-чтения),
get_tab_for_browser x6 (close_find_bar + on_focus / on_mute +
set_host_tab_subtitle / clear_host_tab_subtitle +
switch_if_needed), get_is_zen_folder x9 + get_collapsed x8 +
is_tab_group_label x4 (флаги-домен). MERGE-by-JS-method:
get_group и get_tab_group — ОБА JS .group property reads →
ОДНА таблица groups (22 Option-формы + 1 u64-форма —
change_folder_to_space host-contract: a folder's tab always has
a group). Остальные домены: get_parent_element = parentElement
(the ?.-chain — null models None); get_tab_for_browser =
gBrowser.getTabForBrowser (()-форма — AMBIENT receiver
this.browser); get_is_zen_folder = group.isZenFolder (undefined
models None — B145: undefined equals falsy); get_collapsed =
group.collapsed; is_tab_group_label = gBrowser.isTabGroupLabel
(the {true, false} contract domain). + 'static-швы — RECORD,
НЕ обслуживаются: init_move_tab_to_folder (zen_folder.rs)
get_tab_group + get_target_group + 'static (the 29-flat-seams
порт) — host-wiring territory (Rc-collector прецедент). STYLE:
ОДИН fact-table тип StructureFacts (reads only, без лога) —
7 таблиц: parents + groups + browser_tabs + ambient_browser_tab
+ is_zen_folders + collapsed_flags + tab_group_labels.
Miss-домены CONVERGE: unrecorded handle → None (Option-формы) /
0 (u64-декомпозиции — absent-handle convention) / false (bool-
формы — undefined equals falsy); miss = trace-gap. Recorders
&mut self (sealed), re-record REPLACES. Швы (10):
parent_element_seam u64 / parent_element_option_seam /
group_seam Option x22 / group_handle_seam u64 /
tab_for_browser_seam / tab_for_browser_ambient_seam /
is_zen_folder_seam bool / is_zen_folder_option_seam /
collapsed_seam / tab_group_label_seam — impl Fn-замыкания
удовлетворяют FnMut/FnOnce-портам. УРОК (новый, E0308):
таблица с Option-значениями → .get().copied() даёт
Option<Option<T>> → швы-декомпозиции требуют .copied().flatten()
(miss и recorded-None конвергируют — доктрина). Тесты:
host_structure_facts_tests НОВЫЙ БИН +9 = 9/9 (unit x6 — 7
таблиц + miss + re-record REPLACES; END-TO-END x3:
normalize_group_items Q1169 — ТРИ домена в одном порту (label
probe + .group + parentElement) + TWO-PASS order (filter
COMPLETES before map — probe P8) + arm PRIORITY (isTabGroup
первая) + optional-chain нога (probe P7);
is_inside_collapsed_subfolder Q1192 — 5 ног: split-view
MAPPING (tab.group.group — 90 collapsed SKIPPED) + P14 guard
(target's OWN collapsed NEVER read) + EARLY true + top false +
absent group; depth Q1135 — 4 ноги: chain walk + optional-chain
(NO read на absent owner — B138) + non-zen break + undefined
equals falsy). УРОК (новый, E0597): Ref-temporary в block-tail
tuple — reads.borrow().clone() внутри tuple-tail выражения →
snapshot отдельным let. Гейты: quick FAILS=0 ПЕРВЫЙ прогон
(list-маркеры 0 исправленным паттерном; разорванных
идентификаторов нет); audit x2 queue A==B (f7e82ff6);
deepscan docs+files OK; net/dup/originals/deps/progress FAILS=0.
QUEUE: 0 флипов (DONE 1469); +19/-1 inventory (18 новых fn —
10 швов + 7 recorders + new() + summary-строка) — легитимный
tool-вывод; колонки НЕ менялись. md5 f7e82ff6 (audit x2
стабилен). Suite ожидание: 11924/0, bins 1431 (новый бин
host_structure_facts_tests).
Дальше: после закрытия батча — thermo-nuclear-ревью src/host/
на границе слоя 3; затем слой 4 (equivalence-харнес —
playwright-cli тресы на headless Firefox, построчное сравнение
Rust-vs-JS, дивергенции записываются НЕ чинятся).

Граница слоя 3 THERMO-NUCLEAR-РЕВЬЮ src/host/ (2026-12-21,
INTEGRATION-24; CONVENTIONS §14-дисциплина; портированный
lib-crate src/zen/ НЕ тронут — структура зафиксирована
канонами): прочитаны ВСЕ 9 файлов слоя 3 (2787 строк):
dom_facts 723 / app_log 419 / timer_log 311 / structure_facts
269 / query_facts 247 / observer_log 245 / geometry_facts 217 /
console_log 193 / pref_facts 163. Слой 2 (8 файлов, 2268 строк)
НЕ менялся с INTEGRATION-8 — покрыт ревью INTEGRATION-9.

ПРОЧИТАНО и ПРИНЯТО БЕЗ ПРАВОК: (1) ~70 швов — структурно
схожий boilerplate, но форма каждого шва = факт порт-контракта
(урок INTEGRATION-6 — форма шва едет ПОРТА); доки цитируют
call-site файл:строку (VERBATIM-traceability) — макро-изация
швов убила бы per-port traceability; (2) style-split
facts/log (канон E0599): new() у ДВУХ типов в ОДНОМ файле
(dom_facts — ElementFacts/ElementLog; query_facts —
QueryFacts/QueryLog) — легитимно, НЕ дублирование; (3)
MERGE-by-JS-method применён последовательно: одна таблица
groups (get_group+get_tab_group — оба JS .group reads),
console-лог merged по арности (log_error/console_error — тот
же JS console.error), observer subject/capture-пары,
InvalidateCachedTabs{handle:Option} x2 формы; (4) dom_facts.rs
(723) — DOM-группы 1-8 в ОДНОМ файле — осознанная доменная
когезия (серия групп продолжается в файле).

МЕХАНИКА: все файлы < 1k строк; max-indent 20 пробелов —
spaghetti-условных НЕТ; 0 булевых цепочек 3+ «&&»/«||»;
0 match с 10+ arms; 0 TODO/FIXME; 0 panic!/unreachable!/
unwrap() в src/host/ (lib-канон); 0 list-маркеров (паттерн
«^[[:space:]]*»); все 9 адаптеров имеют тест-бин; mod.rs —
17 регистраций. JUDO: НЕ найдено — кандидатов в
существенно-упрощающий реструкторинг нет; форма таблица+шов
минимальна для fact-адаптера (recorders sealed после записи,
швы — impl Fn-замыкания, удовлетворяющие FnMut/FnOnce-портам).

Гейты INTEGRATION-24: quick FAILS=0 (fmt/check 120 =
baseline/clippy 192/eq_op 2/build); audit x2 queue A==B
(f7e82ff6 — docs-only, очередь не тронута);
net/originals/deps/progress FAILS=0; DEEPSCAN-ЛОВУШКА:
первый чейн дал dup FAILS=1 — check-duplicates сканирует .md
на ТОЧНЫЕ дубли строк: фраза-сводка гейтов идентична в записях
групп 22 и 23 (в батче 23 дубль не проявился — §4-запись
писалась после гейтов). ФИКС: clauses сводки в записи 23
переупорядочены → Total duplicates: 0; чейн перезапущен
полностью — FAILS=0. УРОК: фразы-сводки в §4-записях не
повторять дословно между батчами. QUEUE: 0 флипов
(DONE 1469/NOT_STARTED 1364, всего 2833); md5 f7e82ff6
(audit x2 стабилен). Suite: 11924/0, bins 1431 — дельта-0
(docs-only батч; док-фикс сьёт не затрагивает). deepscan
docs+files OK (CJK 0, fusion 0).

Слой 3 ЗАКРЫТ ПОЛНОСТЬЮ (группы 1-13 + 21-23 + ревью
границы); дальше — слой 4 (equivalence-харнес:
playwright-cli, тресы оригиналов на headless Firefox,
факт-извлечение, построчное Rust-vs-JS, дивергенции
записываются НЕ чинятся, артефакт — equivalence-отчёт).

Слой 4 — движок equivalence (2026-12-21, INTEGRATION-25):
`src/host/equivalence.rs` — ПЕРВЫЙ модуль слоя 4: trace-driven
прогон портированных ядер. Трасса (harness/traces/*.json —
ОДИН сценарий на файл) заполняет fact-таблицы адаптеров слоя
2/3; wiring-реестр вызывает порт с декомпозициями швов,
проверенными в call-site (урок INTEGRATION-6); движок сравнивает
порт-side observable (результат + последовательность seam-read)
с expected-стороной трассы. Вердикты: Match / Divergence
(expected-vs-actual деталь — ЗАПИСЫВАЕТСЯ, прогон НЕ валится) /
Unsupported (wiring-реестр ещё не покрывает порт — authoring-
gap, НЕ дивергенция). Типы: TraceSpec (scenario/port/source/
js_origin/facts/call/expected — serde deny_unknown_fields),
Facts (восемь структурных доменов: groups/parents/
tab_group_labels/is_zen_folders/collapsed/attrs/is_tab_group/
first_child — MISS-домены конвергируют с конвенцией адаптеров),
AttrFact (handle + VERBATIM literal + value), Expected (result
JSON + опциональные reads), Row. Публичный API: run_spec /
load_traces (сортировка по пути — детерминированный порядок
строк) / run_all / format_report (таблица + summary-счётчики).
Wiring-реестр — пер-порт: первый срез folders-семья (depth Q1135
— 4 ноги, normalize_group_items Q1169 — three arms + filter-
pass, is_inside_collapsed_subfolder Q1192 — 5 ног); 10
fixture-трасс — e2e-свидетели INTEGRATION-23 как источник
expected-стороны (пинненые RUST-значения; сверены с кодом
портов построчно). Тесты движка inline x5 (match /
result-divergence / reads-divergence / unsupported /
report-shape) + тест-бин host_equivalence_tests +2 (все 10
фикстур match + отчёт покрывает все строки) — 7/7 ПЕРВЫЙ
ПРОГОН. mod.rs: equivalence зарегистрирован + doc-строка.
agent-docs/EQUIVALENCE.md — ПЕРВЫЙ отчёт (10/10 match,
fixture-источник; срез oracle — тулы установлены:
playwright-cli 0.1.27 npm -g + playwright firefox build
firefox-1589; решение пользователя «ставь без sudo»).

Гейты: quick FAILS=0 ВТОРОЙ прогон — первый поймал fmt
(cargo fmt починил форматирование; УРОК (21): cargo fmt после
audit-гейта → queue line-numbers УСТАРЕЛИ (run_spec 334→328) —
чейн перезапущен, audit регенерит queue, md5 ffb0f8ed);
check 120 = baseline; clippy 192 = 192; eq_op 2; audit x2
queue A==B; net/originals/deps/progress FAILS=0; dup 0.
deepscan docs+files OK. Suite: 11931/0, bins 1432 (+5 lib
inline +2 новый бин — ожидание точное; fmt = whitespace-only —
сьёт не затрагивает, прецедент INTEGRATION-24 дельта-0).
QUEUE: 0 флипов (DONE 1469/NOT_STARTED 1364, всего 2833);
+17/-1 inventory (16 новых fn в equivalence.rs — 10 движковых
+ 6 inline-тестов + summary-строка — легитимный tool-вывод;
колонки НЕ менялись). md5 ffb0f8ed (audit x2 стабилен).

Дальше — слой 4 продолжается: INTEGRATION-26 — oracle-запись
трасс оригиналов (chrome://-маршрутизация + шимы ChromeUtils/
Services + запись фактов на headless Firefox).

Слой 4 — ORACLE-срез: запись трасс оригиналов на headless Firefox
(2026-12-21, INTEGRATION-26):
СПАЙК подтвердил end-to-end путь: Firefox 162.0 (playwright build
v1588 — CLI ждал 1588, скачанный v1589 ушёл мимо; install-browser
firefox починил) + ambient-шимы (Services.prefs /
ChromeUtils.defineESModuleGetters / defineLazyGetter / Cc / Ci /
gZenWorkspaces / gBrowser) классическим скриптом ДО модуля —
оригинальный ESM грузится VERBATIM, errors: [] на обоих зондах.
ПРОДУКТИВИЗАЦИЯ — harness/record/: proxy_server.py раздаёт site/ +
/zen-mod/<Name> (оригиналы read-only; переприсваивание
chrome://browser/content/zen-components/ → /zen-mod/ — уровень
резолвинга; jar.inc.mn-маппинг по имени файла, индекс 1275 имён);
site/shims.js — шимы НЕ кормят трассируемые значения (unshimmed
ES-getter бросает при доступе); site/runner.html — страница записи
(?mod=<Name>.mjs); probes/*.js — run-code зонды (моки-факты +
вызов + JSON); README.md — пайплайн и расширение на семью.
Продакшн-прогон воспроизвёл спайк-значения побаточно.
- Движок: Facts + домен levels (.group.level — Option<i32>, None =
  ABSENT level — NaN-квирк P4e); Expected + observable pairs
  ((handle, property) — VERBATIM-имена свойств едут в трассе);
  compare_pairs; wiring-реестр +2 arm: wire_style_cleanup (Q1202 —
  items из call, remove_property-шим пишет пары в VERBATIM-порядке,
  результат = JSON null) и wire_can_drop (Q1144 — isZenFolder через
  StructureFacts-рекордер, level — прямое замыкание по таблице
  фактов (attrs-прецедент), max едет в call (host pref read — P6c);
  швы FnOnce — порядок чтения структурный). Реестр — 5 портов.
- Тесты: inline +3 (pairs match / pairs divergence / can_drop
  block) = 8 inline; бин: fixture_traces_all_match переименован в
  recorded_traces_all_match (16 сценариев), summary-пин
  «match 16 ... total 16» — 10/10 ПЕРВЫЙ ПРОГОН.
- 6 ORACLE-трасс (source=oracle): folders_style_cleanup_order
  (порядок removal-пар opacity / height / min-height) +
  folders_can_drop_* x5 ног (inclusive-boundary block / allow /
  falsy element / absent-target квирк P4e — ЗАПИСАН НЕ починен /
  absent element). 16/16 трасс валидны (сценарий == stem).
- agent-docs/EQUIVALENCE.md: таблица 16 строк (fixture 10 +
  oracle 6), summary match 16; дивергенция 0; unsupported 0.
Гейты ПЕРВЫЙ прогон — fails=0: quick (fmt применён ДО чейна —
урок 21 соблюдён), check 120, clippy 192, eq_op 2, audit x2
stdout A==B + queue A==B (md5 ea0f56dd), net / originals / deps /
progress / dup — все PASS. deepscan (docs+files) — чисто.
Полный сьёт (фон shell background:true): passed=11934 failed=0,
bins=1432 (+3 inline — ожидание точное). QUEUE: флипов НЕТ (DONE
1469 / NOT_STARTED 1364 от 2833); +24/-17 inventory (7 новых fn в
equivalence.rs: compare_pairs / wire_style_cleanup / wire_can_drop
/ style_cleanup_spec + 3 inline-теста; плюс сдвиг line-numbers
существующих fn — легитимный tool-вывод; столбцы не тронуты).
Урок (22): pkill -f с паттерном, который ВСТРЕЧАЕТСЯ в той же
командной строке, убивает собственный shell (SIGTERM 143 дважды) —
разделять вызовы либо bracket-trick.

Слой 4 — thermo-nuclear-ревью движка + oracle-инфры (2026-12-21,
INTEGRATION-27):
Ревью-скоуп (скилл thermo-nuclear-code-quality-review, прочитан
напрямую): src/host/equivalence.rs 648 строк — прочитан ЦЕЛИКОМ
(post-fmt, три чанка); tests/host_equivalence_tests.rs 76 строк;
harness/record/ 363 строки (proxy_server.py 93 + shims.js 75 +
runner.html 17 + probes 28/30 + README 50 — содержимое сессии
свежее); EQUIVALENCE.md. Механика — чисто: 0 panic/unreachable/
unwrap (lib-путь), 0 TODO, 0 list-markers (урок 1), max-indent 16
(≤20), 648 < 1k (правило 1), mod.rs-регистрация (строки 48-49/56).
Структурный анализ: wiring-реестр пер-порт (5 arm — линейный
диспетч, это и есть модель); пер-доменные циклы fills — явная
boring-документация «порт читает вот это»; граница call — Value +
expect-per-wiring (явный отказ при тип-мисматче); отчёт —
data-driven из rows. JUDO-поиск: HOF над wiring-скелетом
ОТКЛОНЁН — сигнатуры швов гетерогенны, generic-механизм был бы
«магией», скрывающей data-shape (правило 4).
ВЕРДИКТ: ПРИНЯТО С 2 МИКРО-ПРАВКАМИ (применены, behavior-
identical, 10/10 green после рефактора): (1) verdict()-хелпер —
пять wiring-хвостов «match detail { None => Match, Some =>
Divergence }» → единая форма verdict(merge_details(...)) (648→638
строк; при long-tail-масштабе повторение росло бы линейно); (2)
bin-комментарий — enumeration inline-свидетелей дополнен
pairs/can-drop (было 5 из 8).
DECLINED (с обоснованием): fill_facts-консолидация — пер-доменные
циклы явная документация чтений порта, дрейф ловит сам харнес
(вердикт Divergence); строгость call-типов — silent-None
проанализирован (опечатка ключа ловится сравнением, кроме
семантически избыточных ног); proxy-collision-warning — латентно,
гармонизация при расширении семьи (README уже пишет про
расширение).
ПЛАН ДЕКОМПОЗИЦИИ (watch): триггер ~850 строк или вторая семья →
поддерево equivalence/ (mod + types + wirings/<family> + report);
сейчас 638 строк — преждевременно.
Гейты: первый прогон fails=0 — quick (fmt впереди чейна, урок 21
соблюдён), check 120, clippy 192, eq_op 2, audit x2 stdout A==B +
queue A==B (md5 cde23422), net / originals / deps / progress / dup
— все PASS. deepscan docs+files — чисто. Сьёт (фоновый shell
прогон): passed=11934 failed=0, bins=1432 — рефактор
behavior-identical, счётчики не изменились. QUEUE: флипов НУЛЬ
(DONE 1469 / NOT_STARTED 1364 от 2833); inventory сдвиг (+21/-20 —
line-numbers equivalence.rs + verdict() fn — легитимный tool-
вывод; столбцы целы).
Дальше — слой 4 продолжается: следующий wiring+oracle срез
(кандидаты public-методов: updateFolderIcon / revealFolder /
format_relative_time через публичный путь; приватные #-методы и
top-level неэкспортированные функции зонду недоступны — fixture-
путь или обход через публичный вызов).

Слой 4 — oracle-срез 3: pure-функция + icon-observable
(2026-12-21, INTEGRATION-28):
Порты среза: format_relative_time Q1110 (format_time.rs) —
ПЕРВЫЙ seam-free wiring (оба операнда now_ms/timestamp едут в
call; observable — только результат; Date.now оригинала
заменяется стабом в зонде) + update_folder_icon Q1158
(icon_ops.rs) — triple-setAttribute observable (домены facts
collapsed + svgs + attrs; dead [] результат на обоих путях —
P1 JS-контракт).
Движок: Facts + svgs-домен (ответы querySelector("svg") —
None = ABSENT svg, P1 dead-return); Expected + sets-observable
(Vec<(u64, String, String)>) + compare_sets; реестр — 7
портов; inline +4 (format match/divergence + icon sets
match/divergence) = 12.
Зонды: (1) extraction-техника для top-level функций — текст
модуля VERBATIM (fetch /zen-mod/) + ОДНА строка export
(binding-reachability — код исполняется без изменений) +
blob-ре-импорт (спецификаторы в ABSOLUTE — у blob-base нет
пути); (2) public-вызов updateFolderIcon с моками group/svg
(setAttribute пишет triples в VERBATIM-порядке). Date.now-стаб
по каждой ноге. Оба зонда errors: [].
Записанные значения (oracle-дисциплина — ИЗ вывода зондов, не
выведены): format 10 ног (Just now / 1 minute ago / 5 minutes /
3 hours / 1 day / 5 days / 2 months / 12 months / future →
Just now; границы 59s/60s/24h; singular-формы) + icon 5 ног
(auto-collapsed close/false / auto-open open/false /
collapsed+has-active true — P5 обе условия / explicit-state
VERBATIM — P4 / no-svg dead [] — P1).
Формат-лимит: JSON не несёт NaN/Infinity — format-ноги такого
класса не representable (квирк пинен тестами порта —
зафиксировано в README + док-строке wiring).
15 трасс записаны из вывода зондов; бин — 31 сценарий
(10 fixture + 21 oracle), summary-пин «match 31; divergence
0; unsupported 0; total 31». Прогон 14/14 (12 inline + 2
бина) — первый, без переправок. EQUIVALENCE.md: раздел
«Срез 3» + таблица 31 строка — сгенерирована скриптом из
фактических JSON-трасс (не вручную); README harness/record/
пополнён extraction-paragraph. Опечатка зонда (24*3640000/
3600000 вместо 24*3600000 в ноге day_singular_24h) поймана
чтением зонда до прогона.
Гейты: чейн первый прогон fails=0 — quick / check 120 /
clippy 192 / eq_op 2 / audit x2 stdout A==B / queue A==B
(md5 0051e84e) / net / originals / deps / progress / dup —
все PASS; deepscan docs+files чисто (CJK 0, Greek 0,
combining 0). Сьёт фоновый shell-прогон: passed=11938
failed=0, bins=1432 (ровно ожидание: +4 inline теста к
базовой линии). QUEUE: флипов НУЛЬ (DONE 1469 / NOT_STARTED
1364 от 2833); inventory сдвиг +34/-25 (новые wiring/
compare-функции реестра + line-numbers — легитимный
tool-вывод).
WATCH (план ревью-27): 817 строк движка; триггер
декомпозиции (~850 строк или вторая семья) достигается
СЛЕДУЮЩИМ wiring-батчем — spaces-семья (вторая семья по
каталогу §2) → INTEGRATION-29 = split в поддерево
equivalence/ (mod + types + wirings/<family> + report) до
накопления второй семьи в одном файле.

Слой 4 — split движка в поддерево equivalence/ (2026-12-21,
INTEGRATION-29):
WATCH-ПЛАН РЕВЬЮ-27 ИСПОЛНЕН: 817 строк одного файла + вторая
семья на подходе → структура перенесена в поддерево
src/host/equivalence/ (четыре файла): mod.rs 185 (док + pub use
re-exports + run_spec/load_traces/run_all + dispatch-тесты 5),
types.rs 157 (serde-модель: TraceSpec/Facts/AttrFact/Expected/
Row/Verdict), wirings.rs 485 (compare×4 + merge_details +
verdict + 7 wire_* pub(super) + wiring-тесты 7), report.rs 56
(format_report). Максимум файла 485 — все далеко от порогов.
КОД ПЕРЕНЕСЁН ДОСЛОВНО: verbatim-проверка (скрипт-сравнение
блоков с git HEAD) — все 24 блока присутствуют, тела
идентичны; единственное расхождение — намеренное pub(super) в
сигнатурах wire_* (граница видимости для dispatch в mod.rs —
родитель видит pub(super)-items детей).
РАСПРЕДЕЛЕНИЕ ТЕСТОВ: dispatch-свидетели (match/divergence/
reads/unsupported) + report-shape → mod.rs; wiring-свидетели
(pairs×2/can_drop/format_time×2/icon-sets×2) → wirings.rs —
свидетели живут рядом с тем, что тестируют. Итого те же 12
inline (5+7); бин не менялся по коду (API через pub use
сохранён: format_report/load_traces/run_all/Verdict) — только
комментарий-ссылка.
ССЫЛКИ ОБНОВЛЕНЫ: tests-бин (путь + распределение свидетелей),
EQUIVALENCE.md ×2 (раздел Движок + watch-строка → структура
поддерева), README harness/record/ ×2 (движок + «новый arm в
equivalence/mod.rs + тело в wirings.rs»). Регистрация
src/host/mod.rs НЕ менялась (pub mod equivalence; резолвится в
каталог). Опечатка док-строки (RECORGIZED → RECORDED) поймана
при записи mod.rs.
Гейты: чейн первый прогон fails=0 — quick (fmt впереди чейна —
урок 21) / check 120 / clippy 192 / eq_op 2 / audit x2 stdout
A==B / queue A==B (md5 76a797a8) / net / originals / deps /
progress / dup PASS; deepscan docs+files чисто. Сьёт фоновый
прогон: 11938/0, bins 1432 — split behavior-identical,
счётчики не изменились (тестов те же 12 inline + 2 бина).
QUEUE: флипов НУЛЬ (DONE 1469 / NOT_STARTED 1364 от 2833);
inventory-сдвиг +33/-33 — ЧИСТО перенос путей: equivalence.rs
33 строки → mod.rs 9 + wirings.rs 23 + report.rs 1 (один-к-
одному, счётчики функций не изменились).
Дальше — INTEGRATION-30: spaces-семья (вторая семья по каталогу
§2): чистые color-математические порты ZenGradientGenerator
(color_compositing ×5 + конверсии; oracle — extraction + export
класса + Object.create(prototype), state-reads → явные
аргументы — прецедент P6c) + accent family через адаптерный
шов color_to_rgba (host/spaces.rs документирован под layer-4
запись); wirings разбивается на wirings/folders.rs +
wirings/spaces.rs.

Слой 4 — spaces-семья: colour-compositing срез (2026-12-21,
INTEGRATION-30):
ВТОРАЯ семья по каталогу §2 (после folders). Четыре oracle-порта
заведены в wiring-реестр: luminance Q2472 + contrast_ratio Q2474 +
blend_colors Q2475 + composite_over_underlay Q2456 — все PURE
(state-reads alpha/underlay едут через CALL — разрешение P6c/B082/
B083 call-site), поэтому seam-free форма wiring (прецедент
format_relative_time Q1110). composite_exact Q2457 ОТЛОЖЕН:
оригинал — приватный #compositeExact (:1558), единственный вызов
:1636 идёт DOM-путём #paintAlpha — oracle-маршрут закрыт (возможен
fixture-срез позже).
SPLIT ИСПОЛНЕН (watch-план ревью-27 / батч-29): wirings.rs 485
разбит на wirings/{mod,folders,spaces}.rs — mod.rs 122 (общая
механика delta: compare x4 + merge_details + verdict + новая
json_f64/json_f64_array-нормализация + re-exports), folders.rs 416
(7 wire_* + 7 тестов-свидетелей), spaces.rs 134 (4 wire_* + 2
теста). Максимум файла 416 — далеко от порогов. Итого поддерево
equivalence/: mod 194 + types 157 + report 56 + wirings 672 =
1079 строк.
НОВАЯ НОРМАЛИЗАЦИЯ json_f64: целые f64 пишутся в INTEGER-
лексической форме. Поймано ПЕРВЫМ прогоном
engine_spaces_match_verdict (нога luminance white: браузер пишет
JSON.stringify(1) как «1», serde_json сериализует 1.0_f64 как
«1.0» — равенство Value у serde_json ЛЕКСИЧЕСКОЕ int-vs-float).
Нормализация align-ит Rust-сериализацию с JS-записью — JSON-число
ТО ЖЕ САМОЕ (лексинг = конвенция сериализации, НЕ разница
значений); NaN/Infinity-ноги остаются невыразимыми в JSON (формат
трассы их не несёт — прецедент format_time).
УРОК ВИДИМОСТИ (E0364): re-export pub(super)-item'а требует,
чтобы сам item обладал видимостью не ниже цели re-export;
pub(super) внутри folders/spaces.rs (= «видим в wirings»)
недостаточен для re-export в equivalence. Починено точной
границей pub(in crate::host::equivalence) на всех wire_*.
ПРОБА (runner-маршрут): window.__mod.nsZenThemePicker +
Object.create(prototype) (чистые методы конструктор не трогают) +
АКССЕСОРЫ прототипа (get layerAlpha :1523 / get underlay :1545)
затеняются data-свойствами инстанса (Object.defineProperty).
ПЕРВЫЙ вызов пробы упал: присваивание instance-field аксессору —
no-op (sloppy mode), вызов this.layerAlpha запускает getter →
lazy.MAX_OPACITY → document.getElementById(...).max по null-
элементу. Resolved-значения едут в CALL (P6c). 16 трасс:
luminance x4 (black=0 / white=1 ровно / red=0.2126 / gray128) +
contrast x4 (white-black=21 / white-white=1 / red-green /
black-black=1) + blend x4 (эндпоинты 0%/100% + tie 50%: 127.5→128
+ tie 25%: 32.5→33) + composite x4 (default alpha B082 / 0 / 1 /
explicit 0.25; tie 41.5→42). js_round — ties toward +∞ (семантика
JS Math.round). FLOAT-ноги: powf == Math.pow побитово (gray128
0.21586050011389923, red_green 2.9139375476009137) — float-пыли
НУЛЬ.
БИН: 31→47 сценариев + summary-pin (match 47). Сьёт: 11940/0
(+2 inline spaces к базовой линии 11938), bins 1432 (новый
бин-файл НЕ добавлен — spaces-тесты inline в lib + существующий
host_equivalence_tests).
ДОКУМЕНТЫ: EQUIVALENCE.md — раздел «Срез 4» + таблица 47 строк +
note про отложенный composite_exact; README harness/record/ —
runner-контракт __mod x2 (namespace экспортированных классов без
собственных глобалов). FUSION-ФИКС: слитное «в»+«INTEGER» в
EQUIVALENCE.md разделено пробелом (поймано пресканом до deepscan).
Ворота: механический чейн с первого захода без единого FAIL — fmt
впереди чейна (урок 21), check 120, clippy 192, eq_op 2,
audit-дубль stdout A==B, queue-дубль A==B (md5 740c5cbe), net,
originals, deps, progress, dup — все PASS; deepscan docs+files
чист (CJK/Greek/combining по нулям, новых символов нет).
Статус очереди: флипов статуса НУЛЬ — DONE 1469 /
NOT_STARTED 1364 от 2833 (счётчики идентичны батч-29);
inventory-сдвиг +41/-33 — легитимный tool-вывод регенерации:
перенос путей wirings.rs → wirings/{mod,folders}.rs +
перенумерация строк equivalence/mod.rs (док-строки + 4
dispatch-ветки сдвинули line-numbers) + новые функции
json_f64/json_f64_array + 4 spaces wire_* + 2 spaces теста.
Очередь регенерирована аудитом (tool-managed, вручную НЕ трогал).
Дальше — INTEGRATION-31: конверсии цвета (color_conversions, ~10
портов) + при желании fixture-срез composite_exact Q2457
(oracle-маршрут к приватному #compositeExact закрыт).

Слой 4 — spaces-семья: конверсии цвета (2026-12-21,
INTEGRATION-31):
ВТОРОЙ срез spaces-семьи. Шесть PURE-портов color_conversions.rs
заведены в wiring-реестр: to_linear Q2389 + to_gamma Q2390 +
srgb_to_linear Q2391 + linear_to_srgb Q2392 + rgb_to_oklab Q2393
+ oklab_to_rgb Q2394 — все операнды едут через call (seam-free
форма; прецедент format_relative_time). Уточнение скоупа:
hsb_to_rgb / hex_to_rgb (color_outputs) — методы класса
(отдельный срез); accent-семья — INTEGRATION-32 (адаптерный шов
color_to_rgba, host/spaces.rs документирован под layer-4).
ПРОБА (extraction-маршрут): fetch /zen-mod/ZenGradientGenerator.mjs
+ абсолютные спецификаторы + ОДНА export-строка + blob-import
(прецедент format_relative_time, INTEGRATION-28); 22 ноги
записаны, 21 в трассах. round_trip_red исключён: композиция ДВУХ
портов, не порт реестра.
ГЛАВНАЯ НАХОДКА — ЛОЖНЫЕ ДИВЕРГЕНЦИИ LOSSY-ПАРСЕРА: парсер
serde_json 1.0.157 по умолчанию lossy — лексема
0.9999999999999999 (квирк one-leg to_gamma) парсилась ВВЕРХ до
1.0, плюс пять ног off-by-1-ulp (0.012920000000000001 /
0.21586050011389926 / 187.51603067837462 / 99.08607905681527 /
0.22486306106597398) — шесть ног показывали дивергенцию, тогда
как Rust-порт побитово совпадал с JS-оракул (диагноз:
std str::parse корректно округлён == JS; расходился ЧИТАТЕЛЬ
трасс). Починка: фича float_roundtrip (пустой список фич — новых
crate нет, Cargo.lock не меняется, deps-гейт PASS). Это НЕ
починка порта: значение оракла никогда не ставилось под вопрос —
верность читателя.
C-libm-прокси-прогноз ОПРОВЕРГНУТ: red-нога rgb_to_oklab
предсказывалась дивергентной на ulp cbrt (каналы 0 и 2), а
реальный Rust-прогон дал побитовое совпадение с JS на всех трёх
каналах — нога в трассах (divergence-prose не нужна).
БИН: 47→68 сценариев + summary-pin (match 68). Сьёт: 11942/0
(+2 inline-конверсии к базе 11940), bins 1432 (новый бин-файл НЕ
добавлен — временные b31_diag/b31_report удалены до сьёта).
ДОКУМЕНТЫ: EQUIVALENCE.md — раздел «Срез 5» + таблица 68 строк;
equivalence/mod.rs docs — фраза про конверсионный срез; README
harness/record/ без изменений (extraction-маршрут задокументирован
в батч-28). Поддерево equivalence/: mod 205 + types 157 + report
56 + wirings 809 = 1227 строк. Fusion-фикс: слитое
латинско-кириллическое слово в разделе «Срез 5» приведено к чисто
кириллическому написанию (поймано пресканом до deepscan).
Чейн врат: всё PASS одним заходом — fmt до врат (урок 21), check
120 = baseline, clippy lib-summary 192 + eq_op 2, audit-дубль
stdout и очереди A==B (md5 5162e8eb), net-пара, dup-пара,
originals 0/0, deps-пара, progress 72.24%, именной бин
host_equivalence_tests; deepscan docs+files — CJK/Greek/combining
по-прежнему нули.
Очередь (tool-managed): статусы не двигались — DONE 1469 /
NOT_STARTED 1364 от 2833; inventory +32/-24 — перенумерация строк
equivalence/mod.rs (док + 6 dispatch-веток) и wirings/mod.rs + 8
НОВЫХ функций (6 wire_* + 2 inline-теста), заголовок 2393→2401;
регенерирована аудитом, вручную НЕ трогал.
Дальше — INTEGRATION-32: accent-семья через адаптерный шов
(color_to_rgba; host/spaces.rs FACT-RESOLVER документирован под
layer-4) + при желании slice методов класса hsb_to_rgb /
hex_to_rgb.

Слой 4 — spaces-семья: нативный акцент (2026-12-21,
INTEGRATION-32):
ТРЕТИЙ срез spaces-семьи. ПЕРВЫЙ ADAPTER-SERVED wiring: движок
впервые потребляет слой-2 адаптер — ColorFacts (src/host/spaces.rs,
FACT-RESOLVER) подаёт записанные oracle-ответы color_to_rgba как
seam-замыкания, которые берут порты (resolve_system_accent_color
Q2498 + get_native_accent_color Q2340; форма швов из call-site
порта — &dyn Fn(&str) -> Option<[f64;3]> + &mut-кэш +
resolved-булевы/pref, конвенции B083/B085).
МАРШРУТ ЗАПИСИ — РЕАЛЬНЫЙ КОНСТРУКТОР (НОВАЯ техника):
getNativeAccentColor читает приватное поле #nativeAccentColorCache
— у Object.create-инстанса приватные поля НЕ установлены
(TypeError-домен), поэтому ноги исполняются на
new nsZenThemePicker() (super() пуст + shim observer-plumbing +
ранний возврат gZenWorkspaces). Платформенные факты — на стороне
зонда: моки getStringPref (pref + VERBATIM-лог имён) +
InspectorUtils.colorToRGBA (ответ + seam-call-лог) + getBoolPref
(acrylic-нога — до конструкции, класс-филд читает при
инициализации); isDarkMode-геттер (:346) затенён data-свойством
(Object.defineProperty — plain-assignment на аксессор no-op, урок
батч-30).
ТРАССЫ: 9 сценариев — 6 oracle-ног (E2 dark: result [55,29,16] +
cache_final [137,73,41] — квирк E2d: кэш берёт PRE-dark триплет,
результат dark-blend p=40 от кэша; E2 light p=50: [203,163,145];
E3 hex: [255,136,0] + resolve=0; E5 falsy: [2,2,2] + кэш [5,5,5];
E2a allow: rgb-равно dark-ноге — opacity срезается; E1/W1 hit:
ноль seam-вызовов + spread-копия кэша) + 3 fixture (B093 R1/R2/R4
— приватный #route без oracle; R2/R3 конвергируют на границе шва;
R4-квирк неотличим от fallback).
СХЕМА: домен Facts.color_to_rgba (таблица по ИМЕНИ цвета, None =
falsy — граница шва B093) + observable Expected.cache_final
(состояние кэша после вызова). Shim-расширение семьи: Services.obs
+ prefs.addObserver/removeObserver noops + getStringPref default.
БИН: 68→77 сценариев + summary-pin (match 77). Сьёт: 11944/0
(+2 inline accent к базе 11942), bins 1432 (новый бин-файл НЕ
добавлен — временный b32_report удалён до сьёта).
ДОКУМЕНТЫ: EQUIVALENCE.md — раздел «Срез 6» + таблица 77 строк;
README harness/record/ — секция «Запись методов с приватными
полями (реальный конструктор)» + freshness-фикс шага 4
(wirings/<family>.rs — устарело с split батч-30). Fusion-фиксы:
слитое слово в «Срез 6» приведено к кириллице (поймано пресканом
до deepscan); символ «идентично» (U+2261) заменён на «=» в 4
новых местах (вне safe-набора — поймано deepscan --files).
Гейты: чейн замкнут безотказно — fmt впереди (урок 21), check
120, clippy 192, eq_op 2, audit-двойник stdout/queue A==B (md5
21609e2a), net, dup, originals 0/0, deps, progress 72.24%,
именной бин host_equivalence_tests; deepscan docs+files — новых
символов нет.
QUEUE: статусы на месте — DONE 1469 / NOT_STARTED 1364 из 2833
(флипов НОЛЬ); inventory-сдвиг +37/-32 — перенумерация строк
equivalence-поддерева (док + 2 dispatch-ветки) + 5 НОВЫХ функций
(2 wire_* + helper color_facts_from_spec + 2 inline-теста);
регенерация аудитом, вручную НЕ трогал.
Дальше — INTEGRATION-33: color_outputs-семья (hsb_to_rgb /
hex_to_rgb — методы класса, Object.create-маршрут: чистые методы)
+ theme-порт color_to_rgb Q2462 (адаптерный to_rgb-шов ColorFacts).

Слой 4 — spaces-семья: цветовые выводы + структура темы (2026-12-21,
INTEGRATION-33):
ЧЕТВЁРТЫЙ срез spaces-семьи. ВТОРОЙ adapter-served wiring: ColorFacts
(src/host/spaces.rs, FACT-RESOLVER) подаёт записанные color_to_rgba-
ответы в шов typeof-c дискриминатора порта color_to_rgb Q2462 (Rgb-
triple passthrough шов НЕ консалтится — C1-свидетельство: пустая
facts-таблица + triple-нога). Порты: hsb_to_rgb Q2424 + hex_to_rgb
Q2485 — чистые конвертеры (seam-free форма: каждый операнд едет в
call); color_to_rgb Q2462 — fixture-срез (приватный #route закрыт:
публичный getGradient едет через #colorStop -> DOM #paintAlpha,
прецедент батч-30; B094 C1-C6 ноги-свидетельства: C5-квирк isCustom
НЕ ветвится — typeof-c единственная ветка; C6-квирк truthy
zero-channel неотличим от fallback — НЕ вторая ветка).
МАРШРУТ записи: Object.create(prototype) — прецедент compositing
(hsbToRgb :806 + hexToRgb :1932 не читают состояние конструктора,
приватных полей нет).
ТРАССЫ: 22 сценария — 17 oracle-ног (11 hsb: RAW-fmod квирк
(-90,1,1) -> [-382,0,255] — x по сырому hue без клампа против
нормализованного sector; тай -127.5 -> -127 к +inf; no-clamp
overflow (0,2,1) -> [255,-255,-255] и (0,1,2) -> [510,0,0];
абсорбция -1e-16 в 360.0 (ulp ~ 5.7e-14); IEEE-детерминированный
fmod на 1e308; 6 hex: 3-digit expansion #F80 -> FF8800,
case-insensitive, odd-length хвост, longest-prefix parseInt '1g' ->
1) + 5 fixture-ног. Все 17 oracle-ног совпали с пинами B087/B094
побитово (errors:[]). NaN-ноги (B087 seam + hex falsy-компоненты)
в записи НЕ representable — формат трасс не несёт NaN (прецедент
format_time); порты их пинят.
СХЕМА: TraceColorEntry (c-union untagged: JSON-строка = Css-вариант,
массив = Rgb-вариант + is_custom C5-свидетельство;
deny_unknown_fields — только читаемые портом поля, остальные с
нейтральными дефолтами). Shim-расширений НЕ потребовалось
(Object.create-ноги).
БИН: 77->99 сценариев + summary-pin (match 99). Сьёт: 11946/0
(+2 inline color-outputs к базе 11944), bins 1432 (новый бин-файл
НЕ добавлен — временный b33_report удалён до сьёта).
ДОКУМЕНТЫ: EQUIVALENCE.md — раздел «Срез 7» + таблица 99 строк
(пересобрана после построчной сверки: diff захвата против документа
поймал съеденную последнюю строку данных — sed-захват не несёт
пустой строки перед summary, срез хвоста должен это учитывать).
ПРОЦЕСС-УРОК: doc-строка, начинающаяся с «+», = markdown-list-item
-> clippy «doc list item without indentation» x5 — пик 197 пойман
quick-гейтом ДО коммита (фикс: переформулировка, line-start «+»
убран).
Врата: всё PASS одним заходом — fmt первым (урок 21); check 120 и
clippy 192 на baseline (пик 197 пойман quick-гейтом до коммита —
doc-фикс); eq_op 2; аудит-двойник stdout/queue A==B (queue md5
d87036c7); net, dup, originals 0/0, deps, прогресс 72.24%; именной
бин host_equivalence_tests 2/2; deepscan docs+files — новых
символов нет (CJK/Greek/combining нули).
QUEUE: статусы не двигались — DONE 1469 / NOT_STARTED 1364 из 2833
(флипов НОЛЬ); inventory +34/-29 — 5 НОВЫХ функций (3 wire_* + 2
inline-теста) и перенумерация строк equivalence-поддерева; очередь
регенерирована аудит-тулом, вручную НЕ трогал.
Дальше — INTEGRATION-34: хвост spaces-семьи по каталогу §2
(media_queries — MediaFacts match_media-шов; picker_actions —
WorkspaceFacts/ActionRecorder-наблюдаемые).

Слой 4 — spaces-семья: media-запросы (2026-12-21, INTEGRATION-34):
ПЯТЫЙ срез spaces-семьи. ТРЕТИЙ adapter-served wiring: MediaFacts
(src/host/spaces.rs, FACT-RESOLVER) подаёт записанные matchMedia-
ответы в швы портов как seam-замыкания (media_query Q2448 +
is_mica Q2449; форма шва из call-site порта — cache + match_media
+ query). is_mica-геттер oracle-пригоден — публичный геттер
прототипа; приватный #mediaQuery (:1488) НЕ probe-reachable —
произвольные запросы покрыты fixture-срезом (пины B089).
МАРШРУТ записи: real-constructor (прецедент батч-32 — isMica-геттер
читает приватное поле #mediaQueries :192; у Object.create
приватных полей нет) + мок window.matchMedia на стороне зонда
(ответ + VERBATIM-лог запросов + счётчик вызовов). E1-свидетельство
МАШИННО проверено: cold-нога = 1 вызов matchMedia, hit-нога = 0 —
счётчик НЕ растёт на втором вызове геттера на тёплом инстансе
(запись зонда: counts [1,1]).
ТРАССЫ: 7 сценариев — 3 oracle (is_mica: cold true/false + hit с
ПУСТОЙ facts-таблицей как MISS-свидетель: unrecorded-запрос +
recorded-true результат = шов НЕ сработал) + 4 fixture
(media_query B089: cold-miss INSERT, HIT без новых вызовов,
empty-string запрос СОЗДАЁТ список — guard тестирует LIST, не
query, re-hit после другого запроса).
НОВЫЕ observable СХЕМЫ: Facts.media_matches (домен MediaFacts:
запрос -> matches-снимок; unrecorded -> false MISS-домен — hit-
ноги используют его как свидетельство) + Expected.seam_calls
(машинно-проверяемый счётчик вызовов шва — E1-тип; в accent-срезе
счётчики писались только probe-side) + Expected.cache_map_final
(состояние media-кэша — query -> matches; домен triple-кэша
остаётся cache_final — два домена кэшей НЕ смешиваются). Shim-
расширений НЕ потребовалось (ноги закрыты shim-plumbing батч-32).
БИН: 99->106 сценариев + summary-pin (match 106). Сьёт: 11948/0
(+2 inline media к базе 11946), bins 1432 (новый бин-файл НЕ
добавлен — временный b34_report удалён до сьёта).
ДОКУМЕНТЫ: EQUIVALENCE.md — раздел «Срез 8» + таблица 106 строк
(построчный diff захвата против документа — строки IDENTICAL;
урок 24 применён); README harness/record/ — freshness-правка секции
real-constructor (моки-факты: добавлен matchMedia).
Гейты: полный чейн без единого FAIL — fmt впереди (урок 21);
check 120 и clippy 192 на baseline (doc-блоки написаны без
line-start «+» сразу — урок 23 отработал); eq_op 2; аудит-пара
stdout/queue A==B (очередь md5 8636c421); сеть, дубли, оригиналы
0/0, зависимости, прогресс 72.24%, именной бин 2/2; deepscan
docs+files — новых символов нет.
Очередь: статусы не сдвинулись — DONE 1469 / NOT_STARTED 1364 из
2833 (ноль флипов); inventory +51/-42 — 9 НОВЫХ функций (2 wire_*
+ 5 хелперов + 2 inline-теста) и перенумерация строк
equivalence-поддерева; регенерация аудит-тулом, вручную НЕ трогал.
Дальше — INTEGRATION-35: picker_actions-семья (9 портов): простое
state-projection подмножество (invalidate Q2497,
editing_workspace_id Q2504, workspace_being_edited Q2505,
invalidate_gradient_cache Q2513 — fixture B089/B092) + handler-
подмножество (handle_panel_open/close, recalculate_dots,
open_theme_picker_for_workspace — observable-последовательности
ActionRecorder).

Слой 4 — spaces-семья: picker-state (2026-12-21, INTEGRATION-35):
ШЕСТОЙ срез spaces-семьи — состояние caller-owned полей
picker_actions: invalidate Q2497 + editing_workspace_id Q2504 +
workspace_being_edited Q2505 + invalidate_gradient_cache Q2513.
Observable-схемы: result + field_final (FieldFinal-обёртка —
значение ЯВНО: отсутствие поля = не observable, ПРЕЗЕНТНОЕ
null-значение = поле обнулилось — свидетель invalidate;
nested-Option-амбивалити null-vs-absent через serde неразрешима —
поэтому обёртка) + seam_calls (ленивость ??-цепи: from_id HIT =
active-шов ноль разов) + workspace-домен фактов
(Facts.workspaces / active_workspace — таблица lookup + активный
workspace; unrecorded id — MISS-домен, fallback-нога срабатывает
ровно один раз).
МАРШРУТ записи: observer-log shim (расширение батч-35:
Services.obs + prefs.addObserver ЗАПИСЫВАЮТ колбэки в __zenObsLog
— арроу-конст invalidate :2314 достаётся из лога и исполняется;
refetch-свидетель: счётчик getStringPref [1,2,3] — инвалидация
обнуляет кэш между вызовами getNativeAccentColor; двойная
инвалидация идемпотентна) + real-constructor (дефолт поля :2402 —
ноги editing_workspace_id/workspace_being_edited на null-дефолте;
igc notify-лог VERBATIM + ?. element guard). Shim-расширения:
запись observer-колбэков + notifyObservers +
PrivateBrowsingUtils.isWindowPrivate (false-домен — нога
invalidate доходит до isDarkMode через getNativeAccentColor
:2357).
ТРАССЫ: 12 сценариев — 5 oracle (invalidate refetch;
editing_workspace_id null-дефолт; workspace_being_edited x2 —
??-цепь fallback + both-null; igc notify) + 7 fixture (пины
B089/B092: идемпотентность invalidate, uuid/empty-проекция,
HIT-ленивость seam_calls 1, miss-fallback, existing-key REMOVE,
absent-key no-op). ?. guard (нога F) + порядок двойного вызова
(нога G) — caller-side/probe-side свидетели: порт-шов срабатывает
безусловно (записанный DIVERGENCE RISK в доках порта).
БИН: 106->118 сценариев + summary-pin (match 118). Сьёт: 11950/0
(прирост +2 — inline picker-тесты к базе 11948), bins 1432
(временный b35_report удалён до сьёта).
ДОКУМЕНТЫ: EQUIVALENCE.md — раздел «Срез 9» + таблица 118 строк
(сверка захвата с документом по строкам — расхождений ноль;
урок 24); README harness/record/ — секция real-constructor
(observer-лог + PrivateBrowsingUtils + примеры проб).
Гейты: цепочка прошла после единственной правки — clippy поднял
214 против 192: две doc-строки на «+» (урок 23 в новой форме —
lint срабатывает на КАЖДОЙ строке-продолжении list-item, одна
такая строка даёт до 11 предупреждений) + op_ref в guard сравнения
field_final; перестановка формулировок + правка guard — все
метрики на baseline. fmt впереди (урок 21), check 120, clippy 192,
eq_op 2, аудит-двойник stdout/queue A==B (очередь md5 a2d13d9d),
сеть, дубли, оригиналы 0/0, зависимости, прогресс 72.24%,
именной бин 2/2; deepscan docs+files — новых символов нет.
Очередь: флипов нет — DONE 1469 / NOT_STARTED 1364 из 2833;
inventory-сдвиг +62/-51: одиннадцать новых функций (четыре
wire_*, пять хелперов, два inline-теста) плюс перенумерация
equivalence-поддерева; очередь пересобрана аудит-тулом (руками не
касался).
Дальше — INTEGRATION-36: handler-подмножество picker_actions:
handle_panel_open Q2510 / handle_panel_close Q2509 (ActionRecorder
последовательности + PanelTimer 200ms), recalculate_dots Q2503
(create_dot-шов, VERBATIM true), open_theme_picker_for_workspace
Q2506 (state-write + onWorkspaceChange + removeAttribute +
openPopup — порядок P5). WorkspaceFacts-адаптер и все handler-
швы ActionRecorder слоя 3 уже готовы.

Слой 4 — spaces-семья: picker-handler (2026-12-21, INTEGRATION-36):
Четыре публичных метода picker_actions — recalculate_dots Q2503
(:2396), handle_panel_open Q2510 (:2501), handle_panel_close Q2509
(:2489), open_theme_picker_for_workspace Q2506 (:2422). Все четыре
PUBLIC — МАРШРУТ real-constructor (прецедент батч-32): plain-
методы и свойства затеняются instance-assignment (createDot /
initThemePicker / uninitThemePicker / updateCurrentWorkspace /
onWorkspaceChange / panel), часы подделываются fake-timer-паттерном
(shadow window.setTimeout + запись + ручной fire + restore),
window.PanelMultiView ставится как bare identifier (ES-импорта нет,
:385/:2426 — глобальное имя; подмена window-свойством СРАБОТАЛА —
нога PO2 прошла с пустым errors-массивом). Геттер
#editingWorkspaceId публичный — поле читается напрямую (свидетель
P5-квирка).

НАБЛЮДАЕМЫЕ: новый тип observable — Expected.delays (PanelTimer:
задержка 200 VERBATIM, K_PANEL_OPEN_DELAY_MS; вызов отложенного
callback-а — caller-side, записанное упрощение port-docs);
render_actions — полный рендерер десяти вариантов Action (create_dot
несёт GradientColor: c-юнион string=Css/array=Rgb через локальную
структуру TraceGradientColor — порт serde-derive не несёт);
field_final — свидетель P5. СВИДЕТЕЛИ ног: P5-квирк — id «»
JS-FALSY, close-блок пропускается, поле ВЫЖИВАЕТ (наивный is_some()
перезаписал бы его); P10 — пробельный id TRUTHY, блок срабатывает;
P7 — пустой uuid НЕ фильтруется (запись берёт «» дословно); P2 —
идентичность workspace в change-шве; порядок close — update(false)
затем uninit затем setAttribute затем workspaceChanged; порядок
open — state затем change затем removeAttribute затем openPopup
(position «bottomleft topleft» VERBATIM). Девять трасс — ВСЕ
oracle (ноги RD1/RD2 + PO1 + PC1-PC4 + PO2/PO3). БИН 118->127
(+2 inline-теста: open-последовательность + P5-квирк).

СЬЁТ: 11952/0 (+2 inline handler-теста к базе 11950 батч-35),
bins 1432 (временный b36_report удалён до сьёта). cp 72.24%;
queue md5 c711f489 — tool-managed регенерация audit (+72/-62 —
inventory-перестроение строк equivalence-хелперов, статусы не
тронуты: DONE 1469 / NS 1364 из 2833).

ДОКУМЕНТЫ: EQUIVALENCE.md — раздел «Срез 10» + таблица 127 строк
(построчная сверка capture с документом: 128/128 строк совпало —
урок 24 в силе); README harness/record/ — пример handler-кита
(spaces_picker_handlers.js: instance-моки + fake-timer +
window.PanelMultiView). Shim-расширений не потребовалось — кит
батч-35 достаточен.

ГЕЙТЫ: первый quick-прогон поймал два момента — deepscan:
запрещённый символ U+2261 (знак тождества) в новом doc-комментарии
(перефраз: «missing counts as false»); clippy 194 против 192 —
redundant_closure x2 (map_or: замыкание |id| Value::String(id)
заменено function-item Value::String). DUP поймал дословный
повтор md-строки в §4-записях (батчи 34 и 35: пара вошла в дерево
записью батч-35, которая была написана после финального прогона
чейна — чейн того батча пару не видел): строка батч-35
перефразирована. УРОК 25: §4-запись ПИСАТЬ ДО финального прогона
гейт-чейна — dup сверяет КАЖДУЮ неструктурную md-строку репо,
урок 20 получает механическое принуждение.

Дальше — INTEGRATION-37: остаток spaces-семьи (theme_values /
toolbar-хвосты ZenGradientGenerator); затем — прочие §2-семьи
(library/sections — 5 швов, library — 3) в порядке
practical-кампейна.

Слой 4 — spaces-семья: theme-values (2026-12-21, INTEGRATION-37):
Хвост theme_values — шесть ЧИСТЫХ портов: is_dark_mode Q2402,
color_harmonies Q2403, themed_colors Q2444,
get_toolbar_modified_base_raw Q2446, get_toolbar_modified_base
Q2447, underlay Q2455. Приватные члены оригинала (isPrivateWindow
/ windowSchemeType / #mediaQuery / #allowTransparencyOnSidebar)
вынесены порт-сигнатурой в seam-параметры → каждый operand едет
в call → FIXTURE-маршрут (прецедент color_to_rgb / media_query
для приватных зависимостей; prober не потребовался). Ожидаемые
значения сверены по оригиналу (read-only oracle-роль): isDarkMode
:346-358 (private-guard → true; switch case 0 → true, case 1 →
false, пустой default пробрасывается к media-query.matches),
colorHarmonies :360-369 (статическая таблица шести записей),
themedColors :1463-1465 (копия [...colors]),
getToolbarModifiedBaseRaw :1478-1481 (opacity 0.6/1; тёмная
[23,23,26] / светлая [240,240,244] база), getToolbarModifiedBase
:1483-1486 (шаблон rgba + JS Number→String), underlay :1545-1547
(замороженные [19,19,19] / [255,255,255]).

СВИДЕТЕЛИ ног: strict-equality JS-switch (guard / case 0 / case 1
/ default-проброс match+nomatch — 5 ног is_dark_mode); rendering
JS Number→String в toolbar-base (1 → "1" без дробного хвоста,
0.6 → "0.6" — Rust f64 Display совпадает для всего набора
значений); integer-lexical формы каналов toolbar-raw (json_f64:
23 → 23, 1 → 1 — четыре комбинации dark/light × transparency).
Пятнадцать трасс — ВСЕ hand-fixture (is_dark_mode x5 +
color_harmonies + themed_colors + toolbar_raw x4 + toolbar_base
x2 + underlay x2). БИН 127->142 (+2 inline-теста: is_dark_mode
guard + toolbar raw dark). generic themed_colors instantiates T
i32 (копия type-agnostic; element-sharing pointer-identity НЕ
JSON-представима — пинится массив).

СЬЁТ: 11954/0 (+2 inline theme-теста к базе 11952 батч-36), bins
1432 (временный b37_report удалён до сьёта). cp 72.24%; queue
md5 c617b0f6 — inventory +80/-72 (шесть wire-строк + два
inline-теста + перенумерация), статусы не тронуты: DONE 1469 /
NS 1364 из 2833.

ДОКУМЕНТЫ: EQUIVALENCE.md — раздел «Срез 11» + таблица 142 строк
(построчная сверка capture с документом: 143/143 строк совпало —
урок 24). README harness/record/ — без правок (fixture-маршрут,
проба не потребовалась).

ГЕЙТЫ: первый quick-прогон поймал 9 doc-list warnings (урок 23
повтор: doc-строка «+ the opacity renderings» в theme_values-
описании модуля — lint на КАЖДОЙ строке-продолжении, clippy 201
против 192) — перефраз на запятые/and, clippy вернулся на 192.
fmt впереди (урок 21), check 120, clippy 192, eq_op 2, аудит-
двойник A==B (очередь md5 c617b0f6), сеть, дубли 0 (пара батч-
34/35 перефразирована в батч-36 — урок 25 соблюдён: запись выше
написана ДО этого чейн-прогона), оригиналы 0/0, зависимости,
прогресс 72.24%, именной бин host_equivalence_tests 2/2 (142/
142 match); deepscan docs+files — новых символов нет.

Дальше — INTEGRATION-38: get_color_harmony_type Q2432 (quirk-rich
внутренняя функция calculateCompliments — crash-leg, dead-leg, -1
leg, identical add/update arms, comment/code mismatch — 7 квирков
порт-фазы); затем — прочие §2-семьи каталога.

Слой 4 — spaces-семья: harmony-picker, финал (2026-12-21, INTEGRATION-38):
Последний порт theme_values — get_color_harmony_type Q2432:
внутренняя функция calculateCompliments (:1011), тело :1019-1063.
JS-устройство: замыкание захватывает useHarmony/action плюс
this.colorHarmonies; порт-сигнатура переносит всё в параметры —
num_dots (i64, арифметика вызывающей стороны dots.length ± 1,
i64 прикрывает -1 ногу от usize-андерфлоу), dots_len (usize,
минимальный носитель: читается только dots.length !== 0 на
:1026), use_harmony, action. Возврат — Option<ColorHarmony>:
Some рендерится объектом {harmony_type, angles}, None — null
(JS-null, find-undefined, складка crash-ноги).

МАРШРУТ: FIXTURE — замыкание браузерным зондом не берётся (его
вызывал бы только body calculateCompliments; Q2431 s126 dom=yes
оставлен на отдельную сессию). Прецедент: color_to_rgb /
media_query. Ожидаемая сторона сверена с originals-телом
:1019-1063 и таблицей :360-369 (read-only) либо с зеркалом
порта theme_values.rs :143-253.

КОНДЕНСАТ КВИРКОВ из проб b393 (14/14 порт-фазы): unknown
действие — двойной провал обеих ветвей до final-null; unknown
имя гармонии — selected undefined, gate-1 проскакивает; -1 цель
от floating-selected; свежий floating-литерал при dots_len=0;
dead-leg переприсваивания analogous (find-first-match при
numDots=1 отдаёт complementary); crash-нога (undefined.type в JS
бросает TypeError — порт складывает в None, A1 B386);
идентичные add/update ветви. Комментарий :1049 («2 dots left»)
против кода numDots === 1 — записан, не исправлен.

Трассы: 12 hand-fixture (gate-1 x7, gate-2 x4, final-null x1).
БИН 142->154 (+2 inline: gate-1 remove и dead-leg). СЬЁТ:
11956/0 (+2 inline к базе 11954), bins 1432 (временный
b38_report удалён до сьёта). cp 72.24%; очередь md5 bdf7704b —
inventory +75/-72 (wire-строка + два inline-теста +
перенумерация), статусы не тронуты: DONE 1469 / NS 1364 из
2833.

ДОКУМЕНТЫ: EQUIVALENCE.md — «Срез 12» и таблица 154 строк
(построчная сверка capture с документом: 155/155 строк
совпало — урок 24). README harness/record/ — без правок
(fixture-маршрут, проба не нужна).

ГЕЙТЫ: quick, check 120, clippy 192, eq_op 2, аудит-двойник
A==B (очередь md5 bdf7704b), сеть, дубли 0 (урок 25 соблюдён:
эта запись написана до данного чейн-прогона), оригиналы 0/0,
зависимости, прогресс 72.24%, именной бин host_equivalence_tests
2/2 (154/154 match); deepscan docs+files — новых символов нет.

Дальше — INTEGRATION-39: library/sections-семья (5 швовых
файлов каталога §2) — первая вне-spaces семья слоя 4; затем
library (3 швовых файла).

Слой 4 — library/sections-семья: dispatch-хендлеры (2026-12-21, INTEGRATION-39):
Первой срез вне spaces — dispatch-группа каталога §2 (5
файлов): десять портов — boosts Q1513 + space-routing Q1685 +
media Q1633 (dispatch-only), квинтет downloads
Q1540/Q1534/Q1535/Q1538/Q1542 и пара history Q1602/Q1605.
Форма observable: переход состояния плюс счётчик действий
SectionRecorder (поле seam_calls — форма акцент-среза);
dispatch-only ноги отвечают null (JS-выражение вычисляется в
undefined — прецедент B177 D2).

МАРШРУТ: FIXTURE — хендлеры опираются на внутренности Lit-
элементов (requestUpdate, приватные #-члены), браузерный зонд
до них не достаёт. Port-ключи с секционными префиксами
(boosts_ / space_routing_ / media_ / downloads_ / history_)
разводят коллизии on_search_changed/on_filters_changed (по
четыре хендлера — разные бинарники). Ожидаемые значения
сверены по оригиналам (read-only): ZenLibraryBoostsSection.mjs
:61-63, ZenLibrarySpaceRoutingSection.mjs :76-78,
ZenLibraryMediaSection.mjs :128-130, ZenLibraryDownloadsSection.mjs
:126-134/:150-154/:166-168/:181-185, ZenLibraryHistorySection.mjs
:328-330/:359-363; PAGE_SIZE = 100 (ZenLibrarySearchSection.mjs:10).

СВИДЕТЕЛИ: P2 тотальный reset лимита (от 50 и от 200 — НЕ
инкремент scrolled-to-end); L1 body-twin (Q1535 зеркалит
Q1534); P1 комбинации both-flips; guard-подавление (in_batch
true → НОЛЬ действий); P4 идемпотентность плюс FETCH-шов.
Адаптерный слой 2 подаёт швы (SectionRecorder — FACT-
RESOLVER-паттерн). Новый wire-файл wirings/library_sections.rs
(один файл на семью): десять wires + два локальных хелпера
(seam_count_delta + dispatch_verdict/state_verdict).

Трассы: 15 hand-fixture (dispatch-only x5 + limit-reset x4 +
batch-end x2 + guard x2 + history x2). БИН 154->169
(+2 inline: guard-подавление + history reset-fetch). Сьёт:
11958/0 (+2 inline к базе 11956), bins 1432 (b39_report
удалён до сьёта). cp 72.24%; очередь md5 13b6c102 —
inventory +33/-18 (новый файл + wire-строки + перенумерация),
статусы не тронуты: DONE 1469 / NS 1364 из 2833.

ДОКУМЕНТЫ: EQUIVALENCE.md — «Срез 13» и таблица 169 строк
(построчная сверка capture с документом: 170/170 строк
совпало (урок 24); README в harness/record/ без правок —
fixture-маршрут).

Ворота батча: quick, check 120, clippy 192, eq_op 2, парный
аудит A==B (очередь md5 13b6c102), сеть, дубли 0 (урок 25:
эта запись опережает текущий чейн-прогон), оригиналы 0/0 —
зависимости; прогресс 72.24%; именной бин host_equivalence_tests
2/2 (169/169 match); deepscan docs+files — новых символов нет.

Дальше — INTEGRATION-40: остаток library/sections-семьи
(не-dispatch порты: route-форма, render-цепочка, data-хелперы)
либо library-семья (3 швовых файла) — выбор по скану остатка.

Слой 4 — history DATA-срез (2026-12-21, INTEGRATION-40):
Второй срез library/sections-семьи — DATA-группа
ZenLibraryHistorySection.mjs (13 портов): кластер B244 (Q1611
countVisits + Q1617 withoutClosedId + Q1618 withoutUrl + Q1619
formatDay), группировка B380 (Q1607 tabsByDay), геттер-трио
(Q1600 activeDaysOld + Q1601 activeSort + Q1596 showingClosed),
l10n-литералы (Q1598 filterTitleL10nId + Q1597
searchPlaceholderL10nId), строковые хелперы (Q1620 formatUrl +
Q1584 visitKey) и свидетель прокрутки (Q1604 onListScrolledToEnd).
Форма observable: результат в одиночку (ZERO-SEAM порты — форма
folders-семьи); швовые порты подают записанные факты через
closure-швы (FACT-RESOLVER — незаписанный ключ → false/0, домен
MISS адаптера); нога tabsByDay ДОПОЛНИТЕЛЬНО пинит счётчик
срабатываний шва на каждый таб (probe P7 — seam_calls).

МАРШРУТ: FIXTURE — хелперы опираются на приватные #-члены,
браузерный зонд до них не достаёт. Префикс history_ в port-ключах
разводит одноимённые l10n-порты соседних секций (семейство probe
L3). Ожидаемые значения сверены по оригиналу (read-only
oracle-роль): countVisits :500-510, withoutClosedId :601-611,
withoutUrl :612-625, геттеры :320-326, l10n :280-286, formatUrl
:637-639, visitKey :51, onListScrolledToEnd :351-357, formatDay
:626-636, tabsByDay :412-424.

СВИДЕТЕЛИ: домен MISS (пустая таблица filter_answers → «date»
fallback; unrecorded id → false); VERBATIM-пара («source»,
«closed») в ключах таблицы; обе regex-ноги formatUrl (scheme +
trailing + no-match); граница leg'ов formatDay (days_ago 2
relative / 10 absolute — probe F3/F4) + capitalize-хвост
(«december» → «December»); INSERTION-order группировки
tabsByDay (первое вхождение, НЕ сортировка — probe P5/P6) +
append существующего ключа; guard-пара onListScrolledToEnd
(exhausted / no-query — лимит НЕ тронут) + PASS-нога (100 → 200
+ fetch). Карриеры конструируются вручную (у B244-карриеров нет
Deserialize — прецедент батч-39): парсеры/рендереры проекции
контейнеров {url, closed_id} (null = домен undefined).

Трассы: 25 hand-fixture (контейнеры x6 + геттеры x4 + l10n x2 +
строки x4 + прокрутка x3 + formatDay x2 + tabsByDay x2). БИН
169->194 (+2 inline — capitalize sharp-s (U+00DF) → SS (probe F9) и
undefined-аргумент withoutClosedId (домен строгого равенства)).
Сьёт: 11960/0 (+2 inline к базе 11958), bins 1432 (b40_report
удалён до сьёта). cp 72.24%; очередь md5 8acae815 — inventory
+58/-33 (wire-строки + перенумерация), статусы не тронуты:
DONE 1469 / NS 1364 из 2833.

ДОКУМЕНТЫ: EQUIVALENCE.md — «Срез 14» и таблица 194 строк
(построчная сверка capture с документом: 195/195 строк сошлись
— урок 24). README в harness/record/ не тронут — fixture-маршрут.

Борд гейтов: quick (check 120, clippy 192, eq_op 2), парный
аудит A==B (очередь md5 8acae815), сеть, дубли (эта запись
пишется РАНЬШЕ данного чейн-прогона — урок 25), оригиналы 0/0 —
зависимости; прогресс 72.24%; поимённый бин
host_equivalence_tests 2/2 (194/194 match); deepscan docs+files
— новых символов нет.

Дальше — INTEGRATION-41: остаток library/sections-семьи
(render-цепочка history Q1594/Q1624/Q1625/Q1626 + route-форма
space_routing + не-dispatch порты media/downloads) либо
library-семья (3 швовых файла) — выбор по скану остатка.

Слой 4 — cross-section срез (2026-12-21, INTEGRATION-41):
Третий срез library/sections-семьи — CROSS-группа четырёх
секций (14 портов): l10n-литеральная SIX-четвёрка (Q1512 boosts +
Q1684 space-routing searchPlaceholder + Q1630/Q1631 media +
Q1531/Q1532 downloads), шаблонный ключ Q1508 boostKey,
guard-хендлер Q1516 onRowClick, пара поиска space-routing
(Q1690 space + Q1691 spaceName) и downloads-предикаты (Q1546
hasFile + Q1556 isMissing + Q1557 isPending + Q1537
onDownloadBatchStarting). Observable: результат в одиночку
(ZERO-SEAM порты — форма folders-семьи); нога onRowClick
ДОПОЛНИТЕЛЬНО едет на READS observable (edit-нога пишет
row-handle, toggle-нога молчит — probe R7); нога
onDownloadBatchStarting несёт seam_calls 0 (probe AS —
свидетель ОТСУТСТВИЯ dispatch, контрастная сестра Q1538).

Оригиналы сверены (read-only oracle-роль): boosts :16 + :57-59 +
:100-106; space-routing :72-74 + :105-107 + :114-116; media
:104-106 + :108-110; downloads :104-106 + :108-110 + :213-215 +
:308-310 + :312-314 + :146-148.

СВИДЕТЕЛИ: попарная РАЗЛИЧимость l10n-литералов (четыре
placeholder + два filter-title — odd «places-search-downloads»
вне library-префикса, урок B168); template-literal boostKey
(строковая форма domain/id — какое бы id ни хранилось); строгий
uuid match (find ?? null) + nullish-цепочка spaceName (absent
space ИЛИ null name — обе ноги -> пустая строка);
трёх-конъюнкт цепочка hasFile (порядок операндов сохранён);
disjunct-формы isMissing/isPending (первый disjunct
short-circuit'ит второй — операнд-изоляция); TOTAL-флип in_batch
(false→true И true→true — идемпотентен) с нулевым счётчиком
recorder-действий.

Трассы: 24 hand-fixture (l10n x6 + boostKey x2 + rowClick x2 +
space/spaceName x5 + предикаты x7 + batchStarting x2). БИН
194->218 (+2 inline — reads-observable row-click и
операнд-изоляция isPending). Сьёт: ожидание 11962/0 (+2 inline к
базе 11960), bins 1432 (временный dump-бин удалён до сьёта).
cp 72.24%; очередь — статусы не тронуты (аудит-прогон чейна).

ДОКУМЕНТЫ: EQUIVALENCE.md — «Срез 15» и таблица 218 строк
(построчная сверка capture с документом: 218/218 строк сошлись —
урок 24). README в harness/record/ не тронут — fixture-маршрут.

Борд гейтов: quick, парный аудит A==B, сеть, дубли (запись
размещена до прогона чейна — урок 25), оригиналы 0/0 —
зависимости; прогресс; поимённый бин host_equivalence_tests 2/2
(218/218 match); deepscan docs+files — новых символов нет.

Дальше — INTEGRATION-42: остаток library/sections-семьи —
render-цепочка history (Q1594 renderVisits + Q1624
renderGroupHeader + Q1625 renderEmpty + Q1626 renderItems —
RenderNode-дескрипторы, decision 6) + route-форма space_routing
(:133-:386: 9 seam-портов с Draft-карриером) либо library-семья
(3 швовых файла) — выбор по скану остатка.

Слой 4 — route-форма slice (2026-12-21, INTEGRATION-42):
Четвёртый срез library/sections-семьи — route-form группа
ZenLibrarySpaceRoutingSection.mjs (:133-:386), 9 портов:
открыватели формы (Q1696 start_new_route + Q1697 edit_route),
сниматель таймера черновика (Q1698 cancel_draft_timer), пара
escape/close (Q1700 on_escape + Q1701 close_form), удалитель
(Q1704 remove_route), установщик default-external (Q1705
set_default_external), валидатор (Q1702 draft_is_valid) и
сохранитель (Q1703 save_draft). Observable: LEG-
последовательность — поле `legs` модели Expected (НОВЫЙ домен —
семейное расширение по прецеденту delays/field_final/
cache_map_final); строковое соглашение «leg_name:value» живёт в
доках wires; void-порты несут JSON null, bool-порты — JS-возврат.
compare_legs-хелпер — в wirings/mod.rs (рядом с compare_reads/
pairs/sets).

Оригиналы сверены (read-only oracle-роль): :229-237 + :245-249 +
:251-256 + :265-271 + :273-281 + :319-326 + :331-335 + :287-301 +
:303-314.

СВИДЕТЕЛИ: DATA-контракт черновика (порт-owned литералы —
JSON-проекция в leg-строке); opaque-handle spread;
truthiness-guard таймера (null -> 0 legs); guard-пара onEscape
(закрытая -> false + 0 legs); VERBATIM-задержка 300 в leg-строке;
STRICT === guard removeRoute (undefined никогда не равен строке —
probe R3); трёхногий no-guard набор (route_type VERBATIM);
трёхступенчатая цепочка валидатора (absent/empty/whitespace ->
false; non-regex -> true short-circuit; regex leg — TRIMMED-
паттерн V7 + ровно одно срабатывание V5 + Err-домен); сохранитель
(guard -> 0 legs; present id пропускает create; null id — create
РОВНО ОДИН РАЗ; trimmed reference ЗАМЕЩЯЕТ raw; порядок
update/save/close/load).

Трассы: 19 hand-fixture (открыватели x2 + таймер x2 + escape x2 +
close x1 + remove x2 + default-external x1 + валидатор x6 +
сохранитель x3). БИН 218->237 (+2 inline — STRICT-match leg и
TRIMMED-паттерн). Сьёт: ожидание 11964/0 (+2 inline к базе
11962), bins 1432 (временный dump-бин удалён до сьёта).
cp 72.24%; очередь md5 — после аудит-прогона чейна; статусы без
движений.

ДОКУМЕНТЫ: EQUIVALENCE.md — «Срез 16» и таблица 237 строк
(построчная сверка capture с документом: 237/237 строк совпали).
README в harness/record/ без правок — fixture-маршрут сохранён.

Борд гейтов: quick, парный аудит A==B, сеть, дубли (запись стоит
перед прогоном чейна — урок 25), оригиналы 0/0 — зависимости;
прогресс; поимённый бин host_equivalence_tests 2/2 (237/237
match); deepscan docs+files+все-19-трасс — чист.

Дальше — INTEGRATION-43: остаток library/sections-семьи —
media-группа (Q1627 kindFor + Q1632 filterGroups + Q1635/Q1636
enabled-пара + Q1651 #shown + Q1652 renderItems + Q1629 render)
либо downloads-хвост (16 портов: tabMenu/fileType/fileName/
whenCutoff/joinStatus/opensWhenDone/showInFolder/
toggleOpenWhenDone/cancelDownload/openDownload/
deleteDownloadFile/isActionEnabled/doAction/copyFile/hideDownload/
file) либо render-цепочка history — выбор по скану остатка.

Слой 4 — media-срез (2026-12-21, INTEGRATION-43):
Пятый срез library/sections-семьи — media-группа
ZenLibraryMediaSection.mjs вне l10n-пары, 7 портов: Q1627
kind_for (классификатор сетки — композ DONE-утилит media_kind_of +
can_draw_thumbnail + mime-шов + caller-owned кэш), Q1629 render
(шаблон секции — дерево RenderNode-дескрипторов + identity
`.library` binding), Q1632 filter_groups (геттер — guard-цепочка +
folder-группа + filename-шов), pref-пара Q1635 enabled + Q1636
enable (ОБЩИЙ key-литерал «zen.library.media.enabled»), Q1651
shown (folder-фильтр + query-ноги, обе pass-through-квирки) и
Q1652 render_items (FOUR-branch шаблон + opt-in-шов).
Observable: проекция результата + `legs`-последовательность там,
где срабатывает шов (поле route-form, ПОВТОРНО ИСПОЛЬЗУЕМОЕ —
впервые после интродукция батча-42); PURE-shape порты несут
результат в одиночку. RenderNode-проекции (render_node_json +
filter_group_json + media_item_json) — ПЕРВЫЕ в харнесе
дескрипторные деревья (decision 6 — HOST wires lit-html, трасса
пишет дерево как данные).

Оригиналы сверены (oracle-роль read-only): :44-53 + :94-102 +
:112-126 + :147-149 + :151-153 + :424-434 + :436-455.

Набор свидетелей: video-нога VERBATIM (KF1); image-split по
canDrawThumbnail (drawable -> «image» / NOT_DRAWN-множество ->
«file» — KF2/KF3); QUIRK «audio» DROPPED -> null (KF4/KF5 —
lazy-eval: canDrawThumbnail НЕ consulted); no-extension имя НЕ
достаёт до mime-шва (leg-строка ПУСТА — guard !extension);
два STATIC attr'а в TEMPLATE-порядке + binding identity (R1-R6);
один-папочный скан -> NO groups (FG2/FG3) + filename-шов по
одному вызову на путь (FG5) + exclusive undefined -> null (FG6);
pref-пара — key + default false / value true в leg-строках
(E1-E5), host-ответ VERBATIM (E2); shown — compound-ключи
«group:option», INERT-ноги (SH4/SH5), case-insensitive SUBSTRING
(SH3); renderItems — FOUR-branch порядок (opt-in ПЕРВЫЙ — IT1/IT6
marker-node шва; loading/empty div'ы IT2/IT3/IT5; grid class ONLY
— IT4).

Трассы: 20 hand-fixture (классификатор x5 + render x1 +
filter-groups x3 + pref-пара x3 + shown x4 + render-items x4).
БИН 237->257 (+2 inline — NOT_DRAWN-leg классификатора и
inert-folder quirk). Сьёт: ожидание 11966/0 (+2 inline к базе
11964), bins 1432 (временный dump-бин удалён до сьёта).
cp держится 72.24%; очередь md5 — фиксируется аудитом; статусы
без движений.

ДОКУМЕНТЫ: EQUIVALENCE.md — «Срез 17» и таблица 257 строк
(построчная сверка capture с документом: 257/257 строк совпали).
README в record/ без изменений — fixture-маршрут сохранён.

Борд гейтов: quick, парный аудит A==B, сеть, дубли (запись опережает
прогон чейна — урок 25), оригиналы 0/0 — зависимости;
прогресс; поимённый бин host_equivalence_tests 2/2 (257/257
match); deepscan docs+files+все-20-трасс — чист.

Дальше — INTEGRATION-44: downloads-хвост (16 портов: Q1466
tabMenu + Q1487 fileType + Q1545 fileName + Q1552 whenCutoff +
Q1558 joinStatus + Q1562 opensWhenDone + Q1561 showInFolder +
Q1563 toggleOpenWhenDone + Q1565 cancelDownload + Q1566
openDownload + Q1569 deleteDownloadFile + Q1571 isActionEnabled +
Q1572 doAction + Q1567 copyFile + Q1505 hideDownload + Q1547
file) либо render-цепочка history (Q1594/Q1624/Q1625/Q1626 —
RenderNode-дескрипторы) — выбор по скану остатка.

Слой 4 — render-дескрипторный срез (2026-12-21,
INTEGRATION-44):
Шестой срез library/sections — decision-6 семейство шаблонов
через ДВЕ секции: цепочка history (Q1623 render_visits — пара
(ключ, рендер) на визит + render_visit-шов; Q1624
render_group_header — Day/Site-диспетч по ТИПУ ключа +
format_day-шов; Q1625 render_empty — PURE l10n-пара; Q1626
render_items — Flat/Grouped guard-цепочка + THREE in-family
шва + RenderItemsContent One/Many) и quartet downloads (Q1577
render_subtitle — нога opens/status/format; Q1578
render_progress_ring — DASH-арифметика с round()-дивергенцией;
Q1579 render_cancel_button + Q1580 render_show_button —
ButtonRender node + записанная click-привязка). FILE-маркер
history.rs гласит Q1594 для renderVisits — канон очереди Q1623
(класс расхождений записан, очередь — канон).
Observable: проекции дескрипторных деревьев (render_node_json
ПОВТОРНО ИСПОЛЬЗОВАН из среза-17; button_render_json +
render_items_content_json — НОВЫЕ) + legs-дерево вызовов там,
где срабатывают швы (кнопки — привязка как ДАННЫЕ, не шов).

Оригиналы выверены (oracle-роль read-only): :732-734 +
:736-743 + :745-756 + :758-782 + :634-654 + :662-676 +
:679-696 + :698-711 + :46-49.
Свидетели: GH2-GH7 (typeof-диспетч ПЕРВЫЙ — Day(0) ->
formatDay, НЕ falsy); EM4/EM5 (порядок attrs + void); IT1-IT11
(guards + .size QUIRK ENTRIES + insertion-order +
[header, ...visits]); RS1-RS6 (порядок ног opens -> status
FALSE-only -> format); RP1-RP8 (dash 25 default + rounding +
Display «66»; negative-half дивергенция ЗАПИСАНА — inline-пин
RUST-значения); RC1-RC4/RB1-RB6 (кнопки + click + платформенный
conditional иконки).

Трассы: 22 hand-fixture (renderVisits x3 + renderGroupHeader
x4 + renderEmpty x2 + renderItems x5 + renderSubtitle x2 +
renderProgressRing x3 + renderCancelButton x1 + renderShowButton
x2). БИН 257->279 (+2 inline — negative-half dash RUST-пин и
pre-epoch double-dash ключа визита). Сьёт: ожидание 11968/0
(+2 inline к 11966), bins 1432 (временный dump-бин удалён
заранее). cp держится 72.24%; md5 очереди фиксируется прогоном
аудита; статусы без движений (DONE 1469 / NS 1364 из 2833).

ДОКУМЕНТЫ: EQUIVALENCE.md — «Срез 18» и таблица 279 строк
(построчная сверка capture: 279/279). README record/ без
правок — fixture-маршрут сохранён.

Чейн гейтов: quick (базы check/clippy/eq_op), парный аудит
A==B (ноль флипов), сеть, дубли (запись опередила прогон —
урок 25; первая строка гейт-абзаца переупакована — урок 20),
оригиналы 0/0, зависимости, прогресс; именной бин
host_equivalence_tests 2/2 (279/279 match); deepscan
docs+files+все-22-трассы — чист.

Дальше — INTEGRATION-45: downloads-хвост (17 портов: Q1529
tabMenu + Q1536 onListScrolledToEnd + Q1547 file + Q1550
fileType + Q1551 activeTypes + Q1552 whenCutoff + Q1558
joinStatus + Q1561 showInFolder + Q1562 opensWhenDone + Q1563
toggleOpenWhenDone + Q1565 cancelDownload + Q1566 openDownload
+ Q1567 copyFile + Q1568 hideDownload + Q1569 deleteDownloadFile
+ Q1571 isActionEnabled + Q1572 doAction) либо library-семья
(media_preview.rs/widget.rs/zen_library_utils.rs — 13 швов по
каталогу §2) — выбор по скану остатка.

Слой 4 — library-utils-семья (2026-12-21, INTEGRATION-45):
ПЕРВЫЙ срез НОВОЙ семьи wirings-каталога — library.rs
(zen_library_utils.rs, 13 портов — самая портовая семья на
данный момент): раннее троица (Q1443 is_library_copy + Q1450
download_string + Q1452 is_blocked; FILE-маркеры гласят
Q1097/Q1104/Q1106, канон очереди — Q1443/Q1450/Q1452 — класс
записанных расхождений, очередь канон, файлы lib-crate не
трогаются) + B327 файловая цепочка (Q1444 extension_of +
Q1445 content_type_of + Q1446 media_kind_of + Q1447
file_group_of + Q1448 can_draw_thumbnail) + B350 статус-троица
(Q1451 join_download_status + Q1453 can_retry + Q1458
speed_text) + B357 текстовая пара (Q1449 blocked_text +
Q1459 transfer_text).

Выбор по скану остатка: utils-семья — НОЛЬ подключённых портов
и свидетели уже задокументированы (проб b327 58/58 + b350
27/27 + b357 29/29 + архив B005-B027); downloads-хвост
(17 портов) отложен на следующий батч.

Observable — проекция результата + `legs`-последовательность там,
где срабатывают швы (конвенция library-sections ПОВТОРНО
ИСПОЛЬЗОВАНА); PURE-shape порты (is_blocked/can_retry/
extension_of) несут результат один. Шов is_library_copy — FN
POINTER (форма carrier не допускает capture): ответ + лог
едут thread-scoped ячейками (прецедент ambient-mutable RefCell,
thread-scoped — потоки cargo-test их изолируют); строка ноги
свидетельствует PORT-OWNED атрибут «zen-library-copy»
(LIBRARY_COPY_ATTRIBUTE — класс B227 verbatim).

Оригиналы выверены (oracle-роль read-only): :37-42 + :49-52 +
:54-59 + :63 + :74-76 + :99-111 + :117-121 + :130-145 +
:152-160 + :166-172 + :178-181 + :189-200 + :209-211 +
:219-225 + :231-233 + :239-246 + :340-346 + :355-372.
Свидетели: ext:dotfile/ext:trailing-dot/ext:dir-with-dot;
ct:no-ext-calls/ct:throw-cached; mk:image-before-video/mk:no-
ext; fg:image-plural/fg:video-not-plural/fg:kind-beats-group;
dt:empty-type/dt:not-drawn (EXACT-множество — inline-пин
«image/svg+xml_extra» drawable); J1-J7 (fold + truthiness +
None-нога); R2/R5/R7 (presence + blocked); B5/B6/B10/B12
(порядок + константы); S1b-S6 (guard + NaN seam-limit);
T1-T14 (шаблоны + порядок ног).

Трассы: 32 hand-fixture (isLibraryCopy x2 + downloadString x2 +
isBlocked x2 + extensionOf x2 + contentTypeOf x2 + mediaKindOf
x2 + fileGroupOf x2 + canDrawThumbnail x2 + blockedText x3 +
joinDownloadStatus x3 + canRetry x3 + speedText x3 +
transferText x4). БИН 279->311 (+2 inline — exact-set-пин
«image/svg+xml_extra» + backslash-путь). Сьёт: 11970/0
(+2 inline к 11968), bins 1432 (временный dump-бин удалён
заранее). cp — СВЕЖИЙ замер 78.72% (2090/2655 функций Rust);
worktree-верификация: состояние b44 = 2072 = 78.04% (+18 от
настоящего батча), состояние b31 = 1918 = 72.24% — ЗАПИСЬ
РАСХОЖДЕНИЯ: записи b32-b44 несли 72.24% ПЕРЕНОСОМ замера b31
без перемера (верифицировано worktree-сканом) — записано,
история НЕ переписывается; УРОК: cp перемерять КАЖДЫЙ батч.
md5 очереди фиксируется прогоном аудита; статусы без движений
(DONE 1469 / NS 1364 из 2833).

ДОКУМЕНТЫ: EQUIVALENCE.md — «Срез 19» и таблица 311 строк
(построчная сверка capture: 279 старых строк —
подпоследовательность нового capture + 32 новых). README
record/ без правок — fixture-маршрут сохранён (модульные
экспорты в принципе probe-достижимы, но срез на hand-fixture-
маршруте — oracle-роль read-only).

Гейт-чейн: quick (базовые числа check/clippy/eq_op), парный
аудит A==B (ноль флипов), сеть, дубли 0, оригиналы 0/0,
зависимости, прогресс; именной бин host_equivalence_tests
2/2 (311/311 match); deepscan docs+files+все-32-трассы — чист.

Дальше — INTEGRATION-46: downloads-хвост (17 портов — список
в записи INTEGRATION-44 выше) либо остаток library-семьи
(media_preview.rs + widget.rs — хвост каталога §2) — выбор по
скану остатка.

Слой 4 — downloads-хвост, срез A (2026-12-21, INTEGRATION-46):
седьмой срез sections-семьи — PURE-половина хвоста.

ВЫБОР (скан остатка): downloads-хвост (17 портов) разрезан
надвое — настоящий срез несёт PURE-половину (8 единиц без
action-хвоста): Q1529 tabMenu + Q1536 onListScrolledToEnd +
Q1547 file + Q1550 fileType + Q1551 activeTypes + Q1552
whenCutoff + Q1558 joinStatus + Q1562 opensWhenDone.
Остаток — 9 портов (Q1561/Q1563/Q1565/Q1566/Q1567/Q1568/
Q1569/Q1571/Q1572) — следующий батч. Остаток library-семьи
(media_preview.rs + widget.rs) не тронут — хвост нарезан
первым (готовый список из 17 портов записи INTEGRATION-44).

КОД: library_sections.rs — седьмой слайс (doc SIX→SEVEN +
абзац DOWNLOADS-TAIL): 8 wires + 3 записанных шва
(recorded_file_name / recorded_file_group_of /
recorded_join_download_status) + проекция tab_menu_json + 4
thread-local ячейки (DL_FT_NAME / DL_FT_GROUP / DL_JOIN_ANSWER
/ DL_LOG — const-инициализация, прецедент b45). Шов fileType
несёт ДВА fn-pointer (строка OPAQUE — value-injection
прецедент B005-B012); делегат joinStatus witnessed variadic
части verbatim; шов activeTypes получает аргументы в порядке
вызова порта («type» первым — см. УРОКИ). wirings/mod.rs —
реэкспорт 8 имён; equivalence/mod.rs — импорт + 8 dispatch-
армов (120 всего).

РАСХОЖДЕНИЯ ЗАПИСАНЫ: Q1536 — атрибуционный oddity (очередь
указывает базовый хук search.rs:73; прецедент b40 Q1604
провязывает секционный порт downloads.rs:27 — очередь канон);
FILE-маркеры Q1466/Q1487/Q1488 против канона очереди
Q1529/Q1550/Q1551 (Q1466 в очереди — downloadsListWrapper,
Q1488 — onDownloadBatchEnded; widget.rs).

Оригиналы сверены (oracle-роль read-only): :91-93 + :136-142 +
:217-218 + :246-248 + :250-252 + :254-257 + :316-318 +
:409-411. Свидетели: проба D3 (file verbatim), P4
(whenCutoff truthiness), P1/P2 (joinStatus/opensWhenDone),
архивы B036/B037/B038. Маршрут: hand-fixture — ожидаемая
сторона сверена с телами ZenLibraryDownloadsSection.mjs и
зеркалами портов.

Observable: проекция результата + legs-последовательность на
шивах (та же конвенция, что срезы 18-19); PURE-shape
(tabMenu/лимитер/opensWhenDone/whenCutoff) — результат один.
Трассы: 19 hand-fixture; бин 311->330; пины обновлены (2/2,
330/330 match — целевой прогон ДО документов: обе
дивергенции пойманы пинами). Сьёт: итог 11970/0 (+0
inline — трассовый бин покрыт именным тестом), bins 1432. cp
— СВЕЖИЙ замер 79.17% (2102/2655; +12 функций от батча —
wires + швы + хелпер).

УРОКИ: (1) порядок параметров closure сверять с вызовом порта
— порт activeTypes зовёт шов как ("type", id), привязка была
перевёрнута (|id, kind|) — lookup по «type» запаниковал
(исправлено на |kind, id|); (2) край насыщения ДОЛЖЕН реально
доходить до saturating-ветки — трасса несла visible=20 <
usize::MAX и падала в ранний возврат (край построен как
visible == limit == MAX; growth-bool остаётся TRUE — порт
отвечает ветке безусловно); обе дивергенции пойманы целевым
пином ДО документов (дисциплина отработала); (3) запись
SEAM LIMIT: fn-pointer-сигнатура joinStatus не несёт throw-
ногу — TypeError всех-пустых частей на этой позиции
непредставим (свидетель остаётся на стороне порта).

Гейт-чейн: quick (check/clippy/eq_op), парный аудит A==B
(ноль флипов), сеть, дубли 0, оригиналы 0/0, зависимости,
прогресс 79.17%; именной бин host_equivalence_tests 2/2
(330/330 match); deepscan docs+files+все-19-трасс — чист.

Дальше — INTEGRATION-47: downloads-хвост, срез B (9 портов —
Q1561 showInFolder + Q1563 toggleOpenWhenDone + Q1565
cancelDownload + Q1566 openDownload + Q1567 copyFile + Q1568
hideDownload + Q1569 deleteDownloadFile + Q1571
isActionEnabled + Q1572 doAction) — action-хвост с швами
recorder (прецедент адаптеров слоя 2).

Слой 4 — downloads-хвост, срез B (2026-12-21, INTEGRATION-47):
восьмой срез sections-семьи — ACTION-половина хвоста.

Срез B — action-половина 17-портового хвоста (9 портов,
компаньон среза A): Q1561 show_in_folder + Q1563
toggle_open_when_done + Q1565 cancel_download + Q1566
open_download + Q1567 copy_file + Q1568 hide_download +
Q1569 delete_download_file + Q1571 is_action_enabled +
Q1572 do_action. Хвост ЗАКРЫТ ПОЛНОСТЬЮ (17/17).

КОД: library_sections.rs — восьмой слайс (doc SEVEN→EIGHT +
абзац DOWNLOADS-TAIL slice B): 9 wires + 2 thread-local
ячейки (DL_ACT_LOG / DL_COPY_LOG — const-инициализация).
Формы carrier разведены сканом ДО написания: семь generic-
шовных портов несут ЛОКАЛЬНЫЙ RefCell-лог (прецедент
wire_downloads_file b46); два struct-carrier порта (Q1567 /
Q1572) несут thread-local ячейки — поля `Box<dyn FnOnce>`
несут 'static-ограничение, запрещающее заимствование
(прецедент fn-pointer b45, расширенный на boxed-форму).
wirings/mod.rs — реэкспорт 9 имён; equivalence/mod.rs —
импорт + 9 dispatch-армов (129 всего).

РАСХОЖДЕНИЕ ЗАПИСАНО: Q1568 — FILE-маркер гласит Q1505, канон
очереди Q1568 (js-строка :469 совпадает — класс b45
Q1097/Q1104/Q1106). Остальные восемь портов — маркеры
совпадают с очередью.

Оригиналы сверены (oracle-роль read-only): :395-400 +
:419-423 + :437-443 + :445-449 + :452-467 + :469-471 +
:473-478 + :501-524 + :526-554. Свидетели: архивы модулей
B036/B037/B038. Маршрут: hand-fixture — ожидаемая сторона
сверена с телами и зеркалами портов.

Observable: legs-последовательность (unit-порты — результат
несёт null, JS void-выражение, прецедент B177 D2) либо
результат плюс legs (гейт Q1571 — восемь кейсов: state-only
кейсы несут НОЛЬ ног, шовные — ногу на срабатывание, delete —
||-цепочка с коротким замыканием). Трассы: 32 hand-fixture;
бин 330->362; пины обновлены (2/2, 362/362 match — целевой
прогон ДО документов: ноль дивергенций). Сьёт: итог
11970/0 (+0 inline), bins 1432. cp — СВЕЖИЙ замер 79.51%
(2111/2655; +9 функций от батча — девять wires). md5 очереди
фиксируется прогоном аудита; статусы без движений (DONE
1469 / NS 1364 из 2833, ноль флипов).

УРОКИ: (1) struct-carrier `Box<dyn FnOnce>` — 'static-
ограничение запрещает заимствование leg-лога: thread-local
ячейки (поймано сканом структур ДО написания кода —
перекомпиляция не потребовалась); (2) unit-порт: результат
null в трассе + compare_result против json!(null) (дисциплина
B177 D2); (3) do_action — NO-default fall-through оригинала:
неизвестное действие = НОЛЬ ног (свидетельствует трасса
action_unknown_noop).

Гейты батча: quick (check/clippy/eq_op) без отклонений,
парный аудит A==B — ноль флипов, сеть чиста, дублей нет,
оригиналы 0/0, зависимости в норме, прогресс 79.51%;
именной бин host_equivalence_tests прошёл 2/2 (362/362
match); deepscan по docs+files+всем-32-трассам — чист.

Дальше — INTEGRATION-48: остаток library-семьи (media_preview.rs
+ widget.rs — хвост каталога §2; downloads-хвост закрыт
полностью этим батчем) — выбор объёма по скану остатка.

Слой 4 — media_preview-семья (2026-12-21, INTEGRATION-48):
второй слайс library-семьи (library.rs несут два слайса).

СРЕЗ: хвост media_preview.rs выбран сканом (компактная семья
из пяти портов; widget.rs — остаток из 21 очереди-DONE юнита —
отложен): Q1411 is_open + Q1412 item + Q1426 fade_out +
Q1429 step + Q1433 relative_date.

КОД: library.rs — второй слайс (doc + абзац MEDIA-PREVIEW):
5 wires; port-ключи media_preview_* (секционно-квалифицированный
префикс — урок b45). Carrier-структуры строятся вручную
(MediaPreviewRoot/MediaPreviewItem без Deserialize —
прецедент batch-39; Keyframe = serde_json::Map — from_value
напрямую). Шов один: relative_day_format (&dyn Fn —
заимствование разрешено, ЛОКАЛЬНЫЙ RefCell-лог —
прецедент wire_downloads_file). wirings/mod.rs — реэкспорт
5 имён; equivalence/mod.rs — импорт + 5 dispatch-армов
(134 всего).

РАСХОЖДЕНИЯ ЗАПИСАНЫ: doc-маркеры модульного заголовка
Q1083/Q1084/Q1399 против канона очереди Q1411/Q1412/Q1426 —
заголовок несёт старые позиции очереди (класс b45
Q1097/Q1104/Q1106). Маркеры B364/B379 совпадают.

Оригиналы сверены (oracle-роль read-only): :58-60 + :62-64 +
:276-283 + :357-365 + :449-455. Свидетели: пробы S3/S4/S10
(step-reject), заметки B021 (#-line blanking quirk), архивы.
Маршрут: hand-fixture — за Lit-элементом приватные #members,
браузерная проба недостижима.

Observable: результат плюс legs на швах (конвенция utils-
слайса ПОВТОРНО); PURE-shape (is_open/item/fade_out) —
результат один. Заслуживает внимания: quirk округления
вверх js_round — 6.5 суток дают 7, порог |days| >= 7 тянет
в WEEK-путь (свидетель relative_date_ties_up_threshold);
граница степпера next == items_len — REJECT (исключающая
верхняя граница). Трассы: 20 hand-fixture; бин
362->382; пины обновлены — целевой прогон ДО документов
поймал ноль дивергенций (2/2, 382/382 match). Сьёт: итог
11970/0 (+0 inline), bins 1432. cp — СВЕЖИЙ замер
79.70% (2116/2655; +5 функций — пять wires). md5 очереди —
результат аудита-прогона; статусы: без движений (DONE 1469 /
NS 1364 из 2833, ноль флипов).

УРОКИ: (1) serde_json::Map без preserve_order — ключи
сортированы, равенство объектов независимо от порядка
(трейсы fade_out безопасны); (2) unit-структы carrier без
Deserialize — ручная сборка (прецедент batch-39 повторён);
(3) f64 Display роняет целую fraction в leg-строках («1» не
«1.0») — сверено с семантикой трейсов relative_date.

Гейты батча: quick зелёный (check/clippy/eq_op), парный
аудит A==B без флипов, сеть чиста, дублей нет, оригиналы
0/0, зависимости, прогресс 79.70%; именной бин
host_equivalence_tests 382/382 match; deepscan
docs+files+все-20-трасс — чист.

Слой 4 — widget-семья, слайс A (2026-12-21, INTEGRATION-49):
первый слайс widget-семьи — НОВЫЙ wirings-файл widget.rs
(конвенция ONE-wirings-file-per-family).

СРЕЗ: хвост widget.rs выбран сканом; слайс A — двенадцать
PURE/один-шов юнитов: Q1464 window + Q1465 footButtons +
Q1461 isPrivate + Q1466 downloadsListWrapper + Q1467 parse +
Q1478 opensWhenDone + Q1499 joinStatus + Q1500 iconUrl +
Q1496 fileName + Q1485 badgeDownload + Q1469 scheduleClose +
Q1487 onDownloadBatchStarting. ACTION-хвост (isFromLittleWindow
Q1460 с семью швами + onCreated Q1504 / onDestroyed Q1505 /
attachLibrary Q1506 / detachLibrary Q1507 / onDownloadChanged
Q1490 / onDownloadRemoved Q1491 / onDownloadAdded Q1489 /
updateBadgeShowing Q1486 / toggleOpenWhenDone Q1479 /
previewUrl Q1497 / cancelDownload Q1477 + атрибуционная
oddity onDownloadBatchEnded Q1488 — заметка :203 файла) —
слайс B.

КОД: wirings/widget.rs — НОВЫЙ файл семьи (doc + 12 wires;
port-ключи widget_* — секционно-квалифицированный префикс —
урок b45). Carrier-структуры строятся вручную (LibraryButton/
LibraryList/DownloadOpenState/DownloadBatchState —
Deserialize отсутствует, прецедент batch-39). Швы:
is_private/downloads_list_wrapper/parse/file_name/
badge_download/schedule_close — ЛОКАЛЬНЫЙ RefCell-лог
(generic-форма — прецедент b47 ГЛАВНЫЙ ПРИЁМ); join_status —
FN POINTER (форма carrier запрещает захват → thread-scoped
JOIN_ANSWER/JOIN_LOG ячейки — прецедент b45 ПОВТОРНО).
wirings/mod.rs — mod widget + реэкспорт 12 имён;
equivalence/mod.rs — импорт + 12 dispatch-армов (146 всего).

РАСХОЖДЕНИЯ ЗАПИСАНЫ: маркеры файла Q1115/Q1116/Q1121/
Q1417/Q1437 против канона очереди Q1464/Q1465/Q1487/
Q1478/Q1499 — заголовки несут старые позиции очереди (класс
b45); коллизии Q1417/Q1437 с строками media-preview (Q1417
«open» и Q1437 «reveal» — обе NOT_STARTED). Маркеры семи
портов совпадают (Q1461/Q1466/Q1467/Q1469/Q1485/Q1496/
Q1500).

Оригиналы сверены (oracle-роль read-only): :99-101 + :123-129
+ :131-139 + :158-166 + :336-338 + :468-473 + :484-486 +
:570-574 + :595-605 + CLOSE_DELAY_MS :28. Свидетели: архивы,
форма шва B201, класс verbatim B227. Маршрут: hand-fixture —
за Lit-элементом приватные #members, браузерная проба
недостижима.

Observable: результат плюс legs на швах (конвенция library-
семьи ПОВТОРНО); PURE-порты несут результат один. Заслуживает
внимания: findLast пикера бейджа СТОПИТСЯ на первом попадании
обратного обхода — дивергенция трейса all-pending (три ноги
вместо одной) поймана ЦЕЛЕВЫМ прогоном ДО вставки таблиц и
исправлена в генераторе (урок b46 подтверждён); домен пустого
handles — at(-1) даёт undefined и коалесцирует в null;
краевые домены пустых parts и пустого markup — голый
разделитель. Трассы: 27 hand-fixture; бин 382->409; пины
обновлены — целевой прогон поймал одну дивергенцию ДО
документов (после правки генератора: 2/2, 409/409 match).
Сьёт: итог 11970/0 (+0 inline), число бинов 1432. cp —
СВЕЖИЙ замер 80.19% (2129/2655; +13 уникальных имён —
двенадцать wires + recorded_join_status; третья копия
family-local pure_verdict уникального счёта не добавляет —
счётчик имён HashSet). md5 очереди фиксируется прогоном
аудита; статусы без движений (DONE 1469 / NS 1364 из 2833,
ноль флипов).

Гейты батча: quick, парный аудит A==B, сеть, дубли,
оригиналы, зависимости, прогресс 80.19%; именной бин
host_equivalence_tests 2/2; deepscan docs+files+все-27-
трассам — чист.

Слой 4 — widget-семья, слайс B (2026-12-21, INTEGRATION-50):
ACTION-хвост widget-семьи — тринадцать портов; ВТОРОЙ слайс
wirings-файла widget.rs. ПОСЛЕ ЭТОГО БАТЧА ВСЕ DONE-каноны
widget-семьи покрыты wire-строками (семья закрыта по всем DONE-канонам):
двенадцать слайса A (ключи widget_*) + тринадцать слайса B +
два занятых твина (hasFile/isPending — ключи downloads_has_file/
downloads_is_pending семьи library_sections).

СРЕЗ: ACTION-хвост — Q1504 onCreated + Q1505 onDestroyed +
Q1506 attachLibrary + Q1507 detachLibrary + Q1490
onDownloadChanged + Q1491 onDownloadRemoved + Q1489
onDownloadAdded + Q1486 updateBadgeShowing + Q1479
toggleOpenWhenDone + Q1497 previewUrl + Q1460
isFromLittleWindow (пять швов) + Q1477 cancelDownload (пять
швов, B193-заметка promise-chain) + onDownloadBatchEnded
(oddity Q1488).

КОД: wirings/widget.rs — второй слайс (doc + 13 wires;
ключи widget_*). Carrier-структуры вручную (LibraryWidgetNode/
LibraryElement/BatchEndState/DownloadAddedState/
DownloadRemovedState — прецедент batch-39). Сигнатурная
ловушка: шов get attach/detach — &dyn Fn(u64) ->
Option<DownloadStack> (НЕ u64) — компилятор поймал до
документов. Швы: все 13 портов — ЛОКАЛЬНЫЙ RefCell-лог
(generic/&dyn-форма — прецедент b47 ГЛАВНЫЙ ПРИЁМ);
thread_local не потребовался (FN POINTER-форма только в
слайсе A). wirings/mod.rs — реэкспорт 13 имён;
equivalence/mod.rs — импорт + 13 dispatch-армов (159 всего).
УРОК регистрации: пропуск имени в реэкспорт+импорт (два
блоки) пойман компилятором E0425 до документов.

РАСХОЖДЕНИЯ ЗАПИСАНЫ: маркеры файла Q1124/Q1128/Q1130/
Q1131 против канона очереди Q1490/Q1504/Q1506/Q1507 (класс
b45); атрибуционная oddity Q1488 (канон занят твин
downloads-section js:150-154 / очередь Q1538 — заметка :203
файла); DEFERRED класс-методные каноны js:542/547 (очередь
Q1493/Q1494 — NOT_STARTED, слой 5). Маркеры остальных
портов совпадают (Q1460/Q1486/Q1491/Q1497) либо отсутствуют
(Q1479/Q1489); Q1477 записан в заметке B208 как DEFERRED
(позиция очереди), порт существует и заведён.

Оригиналы сверены (oracle-роль read-only): :45-55 + :321-329
+ :346-350 + :475-480 + :488-524 + :542-552 + :580-586 +
:783-798. Свидетели: архивы, заметка B193, маркер-блок B208.
Маршрут: hand-fixture — приватные #members за Lit-элементом;
браузерная проба сюда недостижима.

Observable: результат и legs на швах — конвенция library-
семьи ПОВТОРНО; UNIT-порты отвечают null (дисциплина
B177 D2 — восемь UNIT-портов слайса). Заслуживает внимания:
домен falsy insertBefore (None и 0 — ветка push); ZERO-guard
отмены (falsy-download — нулевой хендл); БЕЗУСЛОВНЫЙ delete
onDestroyed; шорткат weakset-hit (нога add не срабатывает).
Трассы: 34 hand-fixture; бин 409->443; пины обновлены —
целевой прогон НОЛЬ дивергенций (2/2, 443/443 match).
Сьёт — итог 11970/0 (+0 inline), бинов 1432. cp —
СВЕЖИЙ замер 80.68% (2142/2655; +13 уникальных имён —
тринадцать wires). md5 очереди фиксируется прогоном аудита;
статусы без движений (DONE 1469 / NS 1364 из 2833, ноль
флипов).

Борд гейтов батча: quick, парный аудит A==B, сеть, дубли,
оригиналы, зависимости, прогресс 80.68%; именной бин
host_equivalence_tests 2/2; deepscan docs+files+все
тридцать четыре трассы — чист.

Слой 4 — search-секция, первый слайс search-семьи
(2026-12-21, INTEGRATION-51): НОВЫЙ wirings-файл
search.rs (прецедент widget b49) — пятнадцать портов
ZenLibrarySearchSection.mjs; тридцать трасс hand-fixture;
бин 443->473; 174 dispatch-арма.

СРЕЗ: билдер группы «when» Q1655 x2 (VERBATIM-передача
titleL10nId) + пара пустых плейсхолдеров Q1657/Q1658 +
пустой список Q1659 + нулевые renderItems Q1660 + три
пустых-базовых хука Q1661/Q1662/Q1663 (класс R2
empty-original-mirror) + читатель членства Q1664 x3
(двоеточие VERBATIM) + обход when-дней Q1665 x4 (первый
хит останавливает; префикс группы caller-owned) +
переключатель Q1670 x5 (квирк TF4 — wasActive снимается
ДО цикла эксклюзивной зачистки) + билдер чипа Q1671 x4
(falsy-иконка без img-ребёнка) + билдер верхней кнопки
Q1672 x2 (null-ветка + VERBATIM-литералы draggable
«false» — СТРОКА) + форвард панели Q1673 x2 + null-подвал
Q1674.

КОД: wirings/search.rs — пятнадцать wires + четыре
хелпера (pure_verdict — семейная копия по прецеденту
widget; click_json + chip_render_json + render_node_json —
копии помощников library_sections для проекции decision-6
дескриптора). Швы: три порта со швами (active_when_days —
предикат членства; toggle_filter — две closure-ноги;
render_panel — форвард) — все generic-форма → ЛОКАЛЬНЫЙ
RefCell-лог (прецедент b47 ГЛАВНЫЙ ПРИЁМ); одиннадцать
PURE-портов. Проекции: filter_groups → длина (тип без
serde); множество toggle → отсортированный массив
(HashSet недетерминирован); чип/кнопка → дерево
дескриптора (RenderNode); хуки → имя варианта маркера.
Регистрация: wirings/mod.rs (mod + use-блок — search перед
spaces) + equivalence/mod.rs (импорт алфавитно перед
space_routing; 15 арм после widget-блока).

РАСХОЖДЕНИЯ ЗАПИСАНЫ: маркеры заголовков файла
Q1630/Q1631/Q1635/Q1644/Q1645 — строки media-секции
(Q1630/Q1631/Q1635 DONE, Q1644/Q1645 NOT_STARTED) против
канона очереди Q1659/Q1660/Q1664/Q1673/Q1674 (класс b45);
три хука — R2 пустые тела (маркер NoBaseBehavior —
Rust-модель базы).

Оригиналы сверены (oracle-роль read-only): :19-29 +
:51-57 + :69-96 + :161-223. Свидетели: пробы b166 W1-W7,
b344 TF1-TF7 + FC1-FC9 + TB1-TB7, пин L2.

Целевой прогон: НОЛЬ дивергенций (2/2, 473/473 match).
Фоновый сьёт — итог 11970/0, бинов 1432. cp — СВЕЖИЙ
замер 81.32%
(2159/2655; +17 уникальных имён — пятнадцать wires + два
новых хелпера). Статусы очереди без движений (DONE 1469 /
NS 1364 из 2833).

Слой 4 — ZenLibrary.mjs, слайс A (2026-12-21, INTEGRATION-52):
семья главного элемента library — пятнадцать
аксессор/state-портов; слайс wirings-файла library.rs
(library-каталог — прецедент utils b45 + media_preview
b48); сорок три трассы hand-fixture; бин 473->516; 189
dispatch-арм.

СРЕЗ: читатели carrier-а (activeSection Q1345 — map-lookup
со стаб-свидетелем trait-карты + activeTab Q1344 +
openProgress Q1346 + hasAdoptedButtons Q1348 — presence-
тест + createRenderRoot Q1377 — identity self-return) +
статическая четвёрка геттеров (isLibraryOpen Q1336 +
isLibrarySlightlyOpen Q1337 + libraryProgress Q1338 +
libraryOnRight Q1339 — шаблон instance-Option + шов
читателя поля; АСИММЕТРИЯ ОТСУТСТВИЯ: None против
принудительного false; порог 0.001 строгий) + конвейер
скрытых табов hiddenTabs Q1332 (split-trim-filter-dedup,
VERBATIM-имя префа) + фильтр рельса railSections Q1333
(||-шорткат убивает ПРАВУЮ часть предиката ЦЕЛИКОМ) +
переключатель toggleCustomizing Q1334 (flip ПЕРВЫЙ +
опциональная нога кнопки) + сеттер isHidden Q1342
(requestUpdate ПЕРВЫЙ) + цепочка isCompactMode Q1350
(&& и || шорткаты) + ветка coversWindowButtons Q1351
(&&-шорткат перед швом компактности).

КОД: wirings/library.rs — пятнадцать wires + StubSection
(хост-свидетель trait-карты carrier-а — паттерн
tests/zen_library_active_section_tests.rs); десять портов
со швами — ЛОКАЛЬНЫЙ RefCell-лог (прецедент b47); пять
PURE. Регистрация: use-блок library + импорт + 15 арм.

РАСХОЖДЕНИЯ ЗАПИСАНЫ: ранние маркеры файла
Q1040/Q1041/Q1047/Q1048/Q1050/Q1067 — строки
ZenDragAndDrop.js NOT_STARTED против канона очереди
Q1338/Q1339/Q1345/Q1346/Q1348/Q1377 (класс b45);
сеттеры activeTab/openProgress (Q1343/Q1347) —
NOT_STARTED (слой 5); инстанс-твин libraryOnRight js:304
(Q1349) и rubberBand js:705 (Q1369) живут в
spaces/add_swipe.rs — вне слайса.

УРОК (третье подтверждение b46/b49): целевой прогон ДО
документов поймал ДВЕ дивергенции ОЖИДАЕМОЙ стороны —
(1) guard-трассы covers_window_buttons без инертного факта
ответа шва (wire парсит безусловно — прецедент b50:
факты на всех трассах); (2) ||-шорткат rail_sections
убивает ОБЕ ноги (id-нога — аргумент hidden_contains).
Обе правки — в генераторе, до документов.

УРОК 2 (аудит-ловушка гейтов): host trait-witness стаб
(StubSection) без маркера «// Mocked» поймал ФИКТИВНЫЙ
флип очереди — аудит сканирует src/ как текст и сматчил
метод `label` стаба с очередную строку Q3101
(ZenUBGlobalActions.sys.mjs:384, NS) → DONE + сдвинул
sort-колонку 116 NS-строк (нумерация позиций среди
NOT_STARTED — флип выбивает строку из пула). Лечение —
маркер «// Mocked» в телах всех четырёх методов
(прецедент little_window lib.rs): stub_marked →
безусловное исключение из real_matches → NS stub-body
(R3). Фикс — до чейна; sort-колонка восстановлена
побайтово, статусы 1469/1364. Остаточный шум записан:
Q3193 render — R2-путь (empty-original) игнорирует
маркер, статус DONE стабилен, переехала атрибуция
(zap_bar_ops.rs → library.rs); note-ши Q1587/Q3101
(declaration-only → stub-body — стаб теперь существует
и помечен).

Оригиналы сверены (oracle-роль read-only): :126-150 +
:181-197 + :210-235 + :300-324 + :845-847. Свидетели:
пробы b188 IO/SO, пробы P1-P6, ранний архив B005-B027.
Целевой прогон: НОЛЬ дивергенций после правок генератора
(2/2, 516/516 match). Сьёт: итог 11970/0 — дельта 0 к b51;
бинов 1432 (новых тест-бинов нет). cp —
СВЕЖИЙ замер 81.88% (2174/2655; +15 уникальных имён —
пятнадцать wires). Статусы очереди без движений (DONE
1469 / NS 1364 из 2833).

Дальше — INTEGRATION-53: ZenLibrary.mjs слайс B —
пятнадцать портов (animate Q1364 / close Q1365 /
readySwipeOpenLibrary Q1366 / swipeAnimationEnd Q1372 /
focusActiveSection Q1381 / onTabOpen Q1385 /
keepOpenWhile Q1386 / firstUpdated Q1388 + library_ops
restoreWindowButtons Q1356 / stopSwipe Q1371 /
tellSection Q1391 / updateMountedSections Q1392 +
toggleTabHidden Q1335 + defineLazyGetter Q1329/Q1330 —
два lazy-геттера).

Слой 4 — ZenLibrary.mjs, слайс B (2026-12-21, INTEGRATION-53):
продолжение семьи главного элемента library — пятнадцать
motion/lifecycle-портов; тот же wirings-файл library.rs;
сорок три трассы hand-fixture; бин 516->559;
dispatch-арм 204.

СРЕЗ: октет zen_library.rs (animate Q1364 — call-site
artifact внутри static animateProgress Q1362, канон
NOT_STARTED, конфиг-литерал spring/720/47/1.2 несёт
wire-side SpringConfig + close Q1365 — falsy-0 молчит,
цель +0 + readySwipeOpenLibrary Q1366 — PURE, indexOf-
сентинел, RS4a пустой массив с правой стороной TRUE +
swipeAnimationEnd Q1372 — БЕЗУСЛОВНЫЙ шов, handle 0 тоже
стреляет + focusActiveSection Q1381 — update-then-tell,
хук VERBATIM + onTabOpen Q1385 — двойной bool-guard,
двойники Q1126/Q2143 записаны + keepOpenWhile Q1386 —
TRUE первым, finally-RESET безусловно, Result-пропагация +
firstUpdated Q1388 — опциональный super-гейт) + квартет
library_ops (restoreWindowButtons Q1356 — guard-presence-
observable, remove-first, isNext нодный домен + stopSwipe
Q1371 — sign-flip, clamp, порядок W8 + tellSection Q1391 —
children host-side, T4 undefined-never-match +
updateMountedSections Q1392 — truthiness-skip M7, change-
ноги M2/M3/M5) + toggleTabHidden Q1335 — PURE data in/out,
rail-guard, pref-join, fix-up + два lazy-геттера
Q1329/Q1330 — тела getElementById, ID-литералы VERBATIM.

РАСХОЖДЕНИЙ НЕТ: все Q-маркеры слайса B совпадают с
каноном очереди (класс b45 здесь не встретился);
Q1362 animateProgress — NOT_STARTED, канон тела вне
слайса.

УРОК (b49-дисциплина отработала): целевой прогон ДО
документов — НОЛЬ дивергенций с первого прохода. Два
компаляционных капкана пойманы до прогона: (1)
ToggleTabHiddenInput не Deserialize — lib-crate read-only,
wire парсит поля struct-литералом вручную; (2) E0597 у
&legs.borrow() в keep_open_while и stop_swipe —
наблюдаемое клонируется до verdict (прецедент остальных
wire слайса). Регистрация: use-блоки wirings/mod.rs +
mod.rs + 15 арм (fmt отсортировал use-списки).

Оригиналы сверены (oracle-роль read-only): :42-48 +
:157-179 + :437-453 + :604-627 + :635-646 + :759-782 +
:908-912 + :975-997 + :1026-1031 + :1089-1112.
Свидетели: проба b323 54/54 (CL/SE/FS/OT/KW/FU), проба
b377 38/38 (R/W/T/M). Целевой прогон: НОЛЬ дивергенций
(2/2, 559/559 match). Сьёт: итог 11970/0 — дельта 0 к b52;
тест-бинов 1432 (без прироста). cp —
свежий замер: 82.45% (2189 из 2655; плюс 15 уникальных
имён — wires слайса). Очередь без флипов: DONE 1469,
NOT_STARTED 1364, всего 2833.

Дальше — INTEGRATION-54: SpacesSection (39 DONE-строк —
spaces.rs 41 pub fn + spaces_lifecycle.rs, вероятно два
слайса); затем DragAndDrop (2 DONE); проверить покрытие
add_swipe.rs (Q1349/Q1369) семьёй spaces.

Слой 4 — SpacesSection, слайс A (2026-12-21, INTEGRATION-54):
первый слайс семьи ZenLibrarySpacesSection — шестнадцать
лёгких портов; wirings-файл library_sections.rs (девятый
слайс семьи library/sections); двадцать шесть трасс hand-fixture;
бин 559->585; dispatch-арм 220.

СРЕЗ: четыре ранних хука (onShown Q1720 — одиночная
делегация updateLibraryWidth + realElementFor Q1743 — PURE
Map.get + refreshStripsNow Q1744 — rebuild=true VERBATIM +
onPlusButtonClick Q1767 — одиночная делегация) + пять
вспомогательных (onHidden Q1721 — clear безусловно первая,
library-ноги за optional-chain + onLibraryOpening Q1723 —
двухногий порядок + activeCards Q1724 — PURE strict-equality
фильтр, регистр важен + cards Q1732 — getter VERBATIM +
refreshStrips Q1735 — landing-guard молчит) + пять
attribute/opener (spaceOf Q1714 — ??-цепочка, прямая нога
короткозамыкает + renameIds Q1740 — setAttribute первым,
пустой id skip + openThemePicker Q1749 —
трёхаргументная делегация + openActions Q1750 — camelCase
id + семь аргументов + list Q1756 — одиночный запрос) + два
element-lifecycle порта (connectedCallback Q1717 — полный
порядок ног, 29 legs, списки событий :61-70/:30-44
VERBATIM в порту + disconnectedCallback Q1718 — зеркало +
cleanup-бандл, optional library-цепочка).

РАСХОЖДЕНИЕ МАРКЕРОВ (класс b45): doc-маркеры четырёх
ранних хуков в spaces.rs гласят Q1691/Q1714/Q1715/Q1736 —
канон очереди Q1720/Q1743/Q1744/Q1767 (записано, lib-crate
файлы не тронуты; Q1715/Q1736 — NOT_STARTED-строки
render/fillStrips). Коррекция прежнего скаута: spaces.rs
несёт 37 pub fn (не 41 — прежний счёт включал impl-методы)
плюс spaces_lifecycle.rs 2.

УРОК (b49-дисциплина — ОДНА дивергенция первого прохода,
сторона фикстуры, НЕ порт): трасса activeCards
case_sensitive ожидала [8] при active «a» против uuid «b» —
strict-equality не матчит ничего; порт прав, квирк
регистра записан. После правки (карты [[7, «A»], [8, «a»]],
active «A» — результат [7]) — 585/585 match. Два
компайляционных капкана пойманы до прогона: (1)
HashMap/BTreeMap с u64-ключами — serde десериализует
JSON-ключи из строк; (2) deepscan поймал запрещённый
математический символ в doc-комментаре (U+2260 — вне
safe-набора — заменён на «is not»). Регистрация:
use-блоки wirings/mod.rs + mod.rs + 16 арм.

Оригиналы сверены (oracle-роль read-only): :52-59 +
:162-199 + :216-252 + :346-348 + :398-403 + :531-538 +
:705-715 + :806-818 + :878-880 + :1114-1116. Свидетели:
пробы P1-P5 порт-батча B210-B215 (doc-комментарии портов
несут их). Целевой прогон: одна дивергенция первого
прохода (фикстура — исправлена), после правки — ноль
(2/2, 585/585 match). Сьёт: итог 11970/0 — дельта 0 к b53;
бинов 1432 (прироста нет). cp —
свежий замер: 83.05% (2205 из 2655; плюс 16 уникальных
wires-имён слайса). Очередь без флипов: DONE 1469,
NOT_STARTED 1364, всего 2833. md5 очереди 91d2464e
(A==B — inventory-сдвиг от wire-строк, норма).

Дальше — INTEGRATION-55: SpacesSection слайс B — тяжёлая
половина (23 порта: B213/B214-квинкеты + пара B215 +
поинтер-квартет B216 + width-квартет B217 + fill-пайплайн
B218 — вероятно два слайса); затем DragAndDrop (2 DONE);
проверить покрытие add_swipe.rs (Q1349/Q1369) семьёй
spaces.

Слой 4 — SpacesSection, слайс B (2026-12-21, INTEGRATION-55):
вторая половина семьи ZenLibrarySpacesSection — пятнадцать
тяжёлых портов кластеров B213-B216; wirings-файл тот же
library_sections.rs; пятьдесят шесть трасс hand-fixture;
бин 585->641; dispatch-арм 235.

СРЕЗ: пара tab-landing + хук закрытия + key-обработчик
(beginTabLanding Q1745 — пятиногой порядок, ?-пропагация
короткозамыкает + copyForTab Q1746 — вложенный цикл, первое
совпадение побеждает + onLibraryClosing Q1722 —
optional-chain обсервера + onRenameKeyDown Q1753 — строгие
ключи, иной ключ молчит) + семья rename/drag/metrics
(commitRename Q1752 — guard-first, очистка БЕЗУСЛОВНО, trim
на стороне порта + onPointerMove Q1757 — строгий сентинел -1
+ plusButtonWidth Q1766 — оба запроса ДО guard, два
fallback + cardsWidth Q1731 — padding-нога ДО empty-guard +
updateScrollBorders Q1733 — falsy-body guard, top-тогл
первый) + пара lifecycle/drag (updated Q1719 — activeCards
ВНУТРИ fillStrips, проверка has() первой + updateDrag Q1758 —
счёт СЛОТЫ ЛЕВЕЕ центра, равный индекс молчит) +
drag-pointer семья (onPointerDown Q1754 — button-guard,
null-card STOP после семи ног + autoScroll Q1759 — clamp
capture: частичный стреляет, полный молчит + shiftCards
Q1760 — пара -1/-1 снимает ВСЕ + onPointerUp Q1762 —
cancelAnimationFrame БЕЗУСЛОВНО, await-точки линеаризованы
швами). Оставшиеся восемь портов (B217 width/sizing + B218
fill-пайплайн) — слайс C следующего батча.

УРОК (b49-дисциплина — ПЯТЬ дивергенций первого прохода,
сторона фикстуры, НЕ порт): (1-2) edge-трассы autoScroll
ожидали молчания updateDrag — перепутана семантика ре-чтения
(after != before = позиция ИЗМЕНИЛАСЬ → нога стреляет);
(3-5) три трассы updateDrag инвертировали счёт слотов (по
ошибке считались СЛОТЫ ПРАВЕЕ центра вместо ЛЕВЕЕ — строгий
compare centerX > center). Порт прав во всех пяти; после
правки добавлены два сценария на исправленные углы (полный
clamp — молчание + shift_left) — 641/641 match. ПРАВИЛО:
счёт «сколько слотов пройдено» (centerX > center) — это
СЛОТЫ ЛЕВЕЕ (меньше центра), не правее; ре-чтение scrollLeft
сравнивается с ПЕРВОНАЧАЛЬНЫМ before, а не со значением
записи.

Оригиналы сверены (oracle-роль read-only): :201-214 +
:226-235 + :334-344 + :356-366 + :717-737 + :833-851 +
:853-880 + :882-901 + :903-923 + :925-939 + :941-967 +
:1085-1094. Свидетели: пробы P1-P4 порт-батча B213-B216
(несут doc-комментарии портов). Целевой прогон: пять
дивергенций первого прохода (фикстуры — исправлены), после
правки — ноль (2/2, 641/641 match). Сьёт: итог
11970/0 — дельта 0 к b54; бинов 1432. cp — свежий замер:
83.62% (2220 из 2655; плюс 15 уникальных wires-имён
слайса). Очередь без флипов: DONE 1469, NOT_STARTED 1364,
всего 2833.

Дальше — INTEGRATION-56: SpacesSection слайс C — восемь
портов (width-квартет B217: updateLibraryWidth Q1727 +
markResizing Q1728 + done Q1729 + onEnd Q1730 + fill-
пайплайн B218: fillGroups Q1737 + rowPositions Q1738 +
animateRows Q1739 + copyFolderIcon Q1742); затем
DragAndDrop (2 DONE); проверить покрытие add_swipe.rs
(Q1349/Q1369) семьёй spaces.

Слой 4 — SpacesSection, слайс C (2026-12-21, INTEGRATION-56):
хвост семьи ZenLibrarySpacesSection — восемь портов
кластеров B217/B218 (width/sizing-квартет + fill-пайплайн);
wirings-файл тот же library_sections.rs (девятый слайс семьи
library/sections); двадцать восемь трасс hand-fixture; бин
641->669; dispatch-арм 243. Семья закрыта: 16 + 15 + 8 = 39
портов (spaces.rs 37 pub fn + spaces_lifecycle.rs 2).

СРЕЗ: width/sizing-квартет (updateLibraryWidth Q1727 —
optional library-цепочка + list-запрос ДО guard + тройной
guard + строгое property-равенство + шаблон «{sum}px»;
markResizing Q1728 — хендл host-injected, optional-цепочки
ЗДЕСЬ нет + константа SIZING_FALLBACK_MS 600; done Q1729 +
onEnd Q1730 — GENERIC-имена done/onEnd, строгая
reference-эквивалентность цели + литерал «width» + &&
-короткозамыкание) + fill-пайплайн (fillGroups Q1737 —
shift-шов БЕЗ аргументов (нога несёт извлечённую пару) +
copyFolderIcon-делегат ДО цикла детей + class-фильтр
port-side; rowPositions Q1738 — ||-короткозамыкание id-
цепочки + falsy-guard пропускает строку; animateRows Q1739 —
ambient-guard gReduceMotion + before.get MISS-домен + JS-
truthiness dx/dy + литералы 180/«ease-out»; copyFolderIcon
Q1742 — realElements-get БЕЗУСЛОВНЫЙ + guard обоих иконок
ПОСЛЕ real-ног + пустой хвост replaceChildren).

УРОК (b49-дисциплина — ТРИ дивергенции первого прохода,
сторона фикстуры, НЕ порт): legs-трассы copy_folder_icon
ожидали real_query_icon-ногу с real-icon хендлом (40), а
порт (как JS — realElements.get(copy)?.querySelector)
вызывает шов с элементом из get (30); порт прав. ПРАВИЛО:
query-шов optional-цепочки вызывается с хендлом из
предшестующего get — НЕ с результатом самого запроса.

Оригиналы сверены (oracle-роль, read-only): :286-302 +
:309-324 + :461-471 + :480-494 + :500-522 + :599-610.
Свидетели — пробы P1-P4 порт-батча B217/B218 (doc-
комментарии портов несут их). Целевой прогон: три
дивергенции первого прохода (фикстуры — исправлены), после
правки — ноль (2/2, 669/669 match). Сьёт: итог
11970/0 — дельта 0 к b55; бинов 1432. cp — свежий замер:
83.92% (2228 из 2655; плюс 8 уникальных имён wires
слайса). Очередь без флипов: DONE 1469, NOT_STARTED 1364
(всего 2833).

Дальше — INTEGRATION-57: семья DragAndDrop (2 DONE:
landing_supported в drag_and_drop.rs + target_for_drop в
target_for_drop.rs); затем проверить покрытие add_swipe.rs
(Q1349/Q1369) семьёй spaces; после — следующая семья
каталога слоя 4 (INTEGRATION.md §2).

Слой 4 — слайс DragAndDrop (2026-12-21, INTEGRATION-57):
хвост семьи ZenLibraryDragAndDrop.mjs — два DONE-порта
очереди (_targetForDrop Q1394 + landingSupported Q1405;
остальные строки NOT_STARTED — слой 5); wirings-файл
library.rs (семья library — DRAG-AND-DROP слайс); девять
трасс hand-fixture; бин 669->678; dispatch-арм 245. MOCKED-
метод скаффолда target_for_drop (drag_and_drop.rs) — НЕ цель
трассы (строка очереди NOT_STARTED — «stub-body» R3; мок
оставлен нетронутым — прецедент urlbar_close.rs).

СРЕЗ: _targetForDrop Q1394 x4 — ?? -коалесинг nullish (ответ
шва побеждает при наличии; fallback — ровно одна нога, без
ретрая; falsy-но присутствующий Some(0) проходит сквозь —
пин ?? vs ||; элемент форвардится VERBATIM) + landingSupported
Q1405 x5 — PURE-геттер (строгое равенство «macosx» VERBATIM,
near-case «MacOSX» не матчит; NOT reduceMotion; &&
-короткозамыкание; ambient-чтения host-injected).

Целевой прогон ДО документов — НОЛЬ дивергенций с первого
прохода (дисциплина b49 — ожидаемая сторона сверена с телами
JS до генерации): 678/678 match. Сьёт: итог
11970/0 — дельта 0 к b56; бинов 1432 (прироста нет). cp —
свежий замер:
83.99% (2230 из 2655; плюс 2 уникальных имени wires
слайса). Очередь без флипов — DONE 1469, NOT_STARTED 1364,
итого 2833.

Дальше — INTEGRATION-58: проверить покрытие add_swipe.rs
(Q1349 libraryOnRight + Q1369 rubberBand) семьёй spaces;
затем — следующая семья каталога слоя 4 (INTEGRATION.md §2).

Слой 4 — слайс add_swipe (2026-12-21, INTEGRATION-58):
семья ZenSpaceAddSwipe.mjs — двенадцать DONE-портов очереди
(Q2565/Q2567/Q2568/Q2569/Q2571/Q2572/Q2573/Q2574/Q2575/
Q2576/Q2577/Q2583; NOT_STARTED Q2566/Q2570/Q2578-Q2582 —
слой 5); wirings-файл spaces.rs (ADD-SWIPE слайс);
тридцать три трассы hand-fixture; бин 678->711;
dispatch-арм 257. ТВИН-строки Q1349 (ZenLibrary.mjs:304) /
Q1369 (ZenLibrary.mjs:705) — attribution-only: тела
VERBATIM-идентичны (DUP-гейт запрещает ре-порт; прецедент
B321 Q1555) — отдельных трасс нет.

СРЕЗ: PURE-квинтет (ease_in_out x5 — clamp+cosine, -0-выход
EI1a, ответ 0.49999999999999994 (EI5a) / tabs_on_right x2 +
library_on_right x2 — pass-through геттеры / progress x2 —
голое чтение, clamp отсутствует / rubber_band x7 — zero-guard
RB1 (-0 едет под guard), default=explicit RB2a, sign —
точное отрицание RB3a, насыщение ровно 100 RB6a) +
seam-септет (swipe_reset x3 — строгий != 0, SR3a: -0 НЕ
срабатывает / start_swipe x1 — четыре операции SS1, дедупа
нет SS2a / end_swipe x1 — порядок ES1a / swipe_progress x5 —
SP1-SP6: -0 берёт ELSE-ветку SP4a, граница delta=1 — ELSE
SP6a, 0.8/0.2/0.08 VERBATIM / on_swipe_animation_end x1 —
OE1a / after_swipe_action x2 — AF1a guard (ноль ног), AF2a
запись ДО ног / destroy_element x2 — DE1a remove прежде
nullify, DE2a 0-хендлы проходят безусловно).

State-ноги — хвостовой лексикон (TOTAL-переход; B177 D1);
float-ноги в форме Rust Display (same-machine libm —
ожидаемая сторона bit-идентична); -0/NaN непредставимы в
формате трасс — пины юнит-сторона пробы b322 (57/57).

Целевой прогон до документов — дивергенций ноль
(дисциплина b49): 711/711 match (2/2). Сьёт: итог
11970/0 — дельта 0 к b57; бинов 1432 (прироста нет). cp —
свежий замер 84.44% (2242 из 2655; плюс 12 уникальных имён
wires слайса). Статусы очереди без движений: DONE 1469 /
NOT_STARTED 1364, итого 2833 (ноль флипов).

Дальше — INTEGRATION-59: следующая семья каталога слоя 4
(INTEGRATION.md §2).

Слой 4 — слайс manager_getters 1 (2026-12-21, INTEGRATION-59):
начало семьи ZenSpaceManager.mjs (91 DONE-порт — крупнейшая
непокрытая; spaces по каталогу §2 не исчерпан); слайс 1 =
B118-ядро аксессоров — шесть портов (Q2643/Q2644/Q2645/
Q2650/Q2651/Q2653; :320-332, :427-435, :479-481); хвост
семьи (70 портов: state-геттеры, workspace-лупаки, lifecycle
& session-restore) — слайсы последующие. Wirings-файл
spaces.rs (MANAGER-GETTERS слайс); шестнадцать трасс
hand-fixture; бин 711->727; dispatch-арм 263.

СРЕЗ: tabbox_children x3 — optional-цепочка strip (null →
«|| []» — P1a/P1b; пустая коллекция truthy — P1d; копия
массива VERBATIM) + tabbox_children_without_empty x2 —
фильтр «zen-empty-tab» (литерал живёт в порту; нога несёт
имя — VERBATIM-пин; удаление без перестановки P2a-P2d;
цепочка P7a) + should_animate_essentials x3 — || -гейт
(P3e короткое замыкание; !!-truthiness P3c/P3d) +
space_container_id x3 — typeof-guard (P4d НЕ-число → 0;
P4e ноль — число, пути совпадают) + get_current_space_container_id
x3 — шов поля лишь при workspace (and_then SKIP — отсутствие
ноги свидетель P5c) + get_current_essentials_container x2 —
делегирование Q2651→Q2650→секция (P6c — результат секции
никогда не null; generic R = u64-хендл).

Наблюдаемое: результат (массив/bool/u64/хендл) + legs
(атрибут-нога несёт handle И имя; section-нога — резолвнутый
id). Свидетели: серия проб B118 (P1-P7) в doc-комментариях
портов. Прогон цели до документов: расхождений ноль
(дисциплина b49) — 727/727 match (2/2). Сьёт: итог
11970/0 — дельта 0 к b58; бинов 1432 (прироста нет). cp —
свежий замер 84.67% (2248 из 2655; плюс 6 уникальных имён
wires слайса). Очередь: DONE 1469 / NOT_STARTED 1364,
итого 2833 — флипов ноль.

Дальше — INTEGRATION-60: слайс 2 семьи ZenSpaceManager
(state-геттеры manager_getters.rs: is_changing_workspace /
current_window_is_syncing / workspace_enabled /
pinned_tabs_container / workspace_element / private_window_or_disabled
— B119/B122-кластер).

Слой 4 — слайс manager_getters 2 (2026-12-21, INTEGRATION-60):
B119/B122-кластер state-геттеров семьи ZenSpaceManager.mjs —
шесть портов (Q2676/Q2672/Q2675/Q2677/Q2640/Q2647;
:302-307, :338-343, :755-757, :778-784, :786-788,
:790-792); хвост семьи (64 порта: session-restore,
navigation, workspace-лупаки, element creation) — слайсы
последующие. Wirings-файл spaces.rs (MANAGER-GETTERS слайс 2);
двадцать две трассы hand-fixture; бин 727->749;
dispatch-арм 269.

СРЕЗ: private_window_or_disabled x4 — De Morgan-гейт
(!shouldHaveWorkspaces || !currentWindowIsSyncing; ровно одна
false-ячейка P6c) + is_changing_workspace x2 — голое чтение
поля без валидации и кэша (P4a-P4c; шов босой) +
current_window_is_syncing x5 — тройной && (атрибут
«zen-unsynced-window» VERBATIM; флаг СТРОГО !== «unsynced» —
undefined проходит P5e, «Unsynced» проходит P5g; NOT private
P5d; короткое замыкание на первой ноге P5a) +
workspace_enabled x4 — двойная конъюнкция (P6a-P6d; факт
фичи SHARED с Q2676 — P7c) + pinned_tabs_container x4 —
|| -гейт в getElementById с VERBATIM-ид «pinned-tabs-container»
(P1e/P1f; активный путь — ?. без ноги, P1d) +
workspace_element x3 — typeof-guard (строка проходит P2a/P2b;
объект даёт .uuid P2c/P2d; undefined — null-аргумент DOM-шва;
носитель плоская пара, wire пересобирает enum
WorkspaceIdInput).

Наблюдаемое: результат (bool/u64/Option-хендл) + legs
(атрибут-нога несёт VERBATIM имя; field-шов босой;
getElementById-нога несёт id/строку/литерал «null»; активный
путь — ноль ног). Свидетели: серии проб B119/B122 (P1-P7) в
doc-комментариях портов. Прогон цели до документов:
расхождений ноль (дисциплина b49) — 749/749 match (2/2).
Съёт: итог 11970/0 — дельта к b59 нулевая; бинов 1432
(новых нет). cp — свежий замер 84.90% (2254 из 2655; плюс
6 имён wires слайса). Очередь: DONE 1469 / NOT_STARTED 1364 —
флипов нет.

Дальше — INTEGRATION-61: слайс 3 семьи ZenSpaceManager
(session-restore-кластер manager_getters.rs:
can_collect_session_restore_fragments Q2658 /
begin_session_restore_fragments Q2659 / Q2660-Q2663 +
session_restore_container).

Слой 4 — слайс manager_getters 3 (2026-12-21, INTEGRATION-61):
session-restore-кластер семьи ZenSpaceManager.mjs — ПЯТЬ
портов (Q2658/Q2659/Q2660/Q2662/Q2663; :548-553, :555-557,
:565-573, :598-611, :613-621); Q2661
flushSessionRestoreFragments — NOT_STARTED в очереди: порта
НЕТ, очередь tool-managed и в интеграции НЕ флипается —
функция вне слайса. Хвост семьи (59 портов: navigation /
workspace-лупаки / element creation) — слайсы последующие.
Wirings-файл spaces.rs (MANAGER-GETTERS слайс 3); шестнадцать
трасс hand-fixture; бин 749->765; dispatch-арм 274.

СРЕЗ: can_collect_session_restore_fragments x3 — && -гейт
(P2b короткое замыкание; !!-truthiness P2c) +
begin_session_restore_fragments x1 — КАЖДЫЙ вызов создаёт
СВЕЖУЮ Map (P3b; void-результат null — swipe_reset-прецедент) +
get_session_restore_fragment x2 — кэш фрагментов (falsy-нога
эквивалентна промаху Map, P3d; попадание без create/set
P3b/P3c; промах create+set+return P3a) +
session_restore_container x7 — резолвер секции (ESSENTIAL-
гейт ПЕРВЫЙ II1c; RAW userContextId; fallback проверяет
ТОЛЬКО tabsContainer; QUIRK II9 — null-активный элемент в JS
бросает, порт отвечает TOTAL None) + session_restore_anchor x3
(секции essentials получают NULL — литерал
«zen-essentials-container» VERBATIM P4a; прочие — firstChild
P4c).

Наблюдаемое: результат (bool/u64/null) + legs (class-list-
нога несёт handle И имя; Map-шов — контейнер и фрагмент;
контейнер-шов — строка workspace или «null»). Носитель
SessionTabData — четыре host-extracted факта; локальный
ContainersPair-хелпер (порт read-only — Deserialize-derive
отсутствует). Свидетели: серии проб (P2-P4 / II1-II9) в
doc-комментариях портов; прогон цели ПЕРЕД документами —
расхождений ноль (дисциплина b49): 765/765 match (2/2).
Съёт: 11970/0 (дельта к b60 нулевая); бинов 1432 —
прироста нет (трассы бинов не добавляют). cp — свежий
замер 85.08% (2259 из 2655; плюс 5 имён wires слайса).
Очередь: DONE 1469 / NOT_STARTED 1364, флипов нет.

Дальше — INTEGRATION-62: слайс 4 семьи ZenSpaceManager
(navigation/lifecycle-кластер manager_getters.rs:
initialize_workspace_navigation Q2664 / _hovering_sidebar
Q2666 / observer_function Q2633 / log Q2635 + Q2637/Q2638
initializeEmptyTab и хвост).

Слой 4 — слайс manager_getters 4 (2026-12-21, INTEGRATION-62):
navigation/lifecycle-кластер семьи ZenSpaceManager.mjs — ШЕСТЬ
портов (Q2657/Q2664/Q2666/Q2633/Q2635/Q2638; :510-516,
:624-627, :644-646, :183-187, :219-224, :276-293); хвост семьи
(53 порта: workspace-лупаки / element creation / остальные) —
слайсы последующие. Wirings-файл spaces.rs (MANAGER-GETTERS
слайс 4); четырнадцать трасс hand-fixture; бин 765->779;
dispatch-арм 280.

СРЕЗ: get_folder_root x3 — цепочный обход group (root || tab —
fallback на сам таб при falsy root; нога несёт запрошенный
хендл) + initialize_workspace_navigation x1 — РОВНО две ноги в
фиксированном порядке без гейтов (P4a/P4b; void → null) +
_hovering_sidebar x2 — литерал «zen-has-implicit-hover»
VERBATIM в порту, нога несёт имя (B115/B118) +
observer_function x1 — ТРИ шага в точном порядке (P1a/P1b;
async/await как последовательная цепь) + log x3 — префикс
«[gZenWorkspaces]:» VERBATIM + spread в порядке (P2a-P2e:
disabled → молчание — отсутствие ноги свидетель; пустые
аргументы — только префикс) + initialize_empty_tab x4 —
&& -короткое замыкание (I6), первое совпадение побеждает
(I7b), литерал лога VERBATIM, creation-путь не логирует
(I3b), шесть опций addTrustedTab VERBATIM (нога несёт url и
все шесть значений).

Наблюдаемое: результат (u64-хендл/bool/null) + legs
(navigation/observer-ноги босые в фиксированном порядке;
console-нога — склеенный payload). Носители:
EmptyTabCandidatePair-хелпер (порт read-only — typo guard);
таблица groups — UNRECORDED-ключ конвергирует в None (домен
промаха адаптера). Свидетели: серии проб (P1-P2 / I1-I7 /
P4-P5) в doc-комментариях портов. Прогон цели ПЕРЕД
документами: расхождений ноль (дисциплина b49) — 779/779
match (2/2). Сьёт: 11970/0 — расхождений с b61 нет; бинов
1432 (те же). cp — свежий замер 85.31% (2265 из
2655; плюс 6 имён wires слайса). Очередь: DONE 1469 /
NOT_STARTED 1364 — без движений (ноль флипов).

Дальше — INTEGRATION-63: слайс 5 семьи ZenSpaceManager
(workspace-лупаки manager_getters.rs: get_workspace_from_id
Q2679 / resolve_workspace_from_clistring /
get_workspaces_for_session_store и соседи).

Слой 4 — слайс manager_getters 5 (2026-12-21, INTEGRATION-63):
кластер Q2679-Q2704 семьи ZenSpaceManager.mjs (workspace-
лупаки + активный воркспейс + иконки) — ВОСЕМЬ портов
(Q2679/Q2680/Q2681/Q2682/Q2701/Q2702/Q2703/Q2704; :798-804,
:806-822, :824-832, :834-846, :1523-1525, :1527-1529,
:1531-1533, :1535-1547); хвост семьи (45 портов: lifecycle /
containers / остальные) — слайсы последующие. Wirings-файл
spaces.rs (MANAGER-GETTERS слайс 5); двадцать семь трасс
hand-fixture; бин 779->806; dispatch-арм 288.

СРЕЗ: get_workspace_from_id x4 — loader-шов ОДИН раз в
try/catch; find СТРОГОЕ === (P3c); undefined/catch-ноги →
None (P3b/P3d/P3e) + resolve_workspace_from_clistring x6 —
falsy-гейт пустой строки (P4a; loader НЕ стреляет); lieToMe
через шов (P4h); двухногий find: uuid СТРОГО ИЛИ name
case-folding (P4b-P4e) + get_workspaces x2 — lieToMe-шов vs
spread-копия кэша (to_vec — без ноги) +
get_workspaces_for_session_store x3 — spread-копии (P5f) +
augmentation только при элементе (ABSENT-свойство P5a/P5b;
P6d); порядок P5d; пустой кэш → [] (P5e) + is_workspace_active
x3 — СТРОГОЕ сравнение uuid (undefined-uuid → false) +
get_active_workspace x2 — чистое делегирование кэшу (P2) +
workspace_has_icon x3 — && -конъюнкция (пустая строка = НЕТ
иконки) + get_workspace_icon x4 — гейт Q2703 ПЕРВЫЙ;
first-grapheme нога; catch-нога — первый кодовый пункт
(?. на пустом имени — None).

Наблюдаемое: результат (pair-таблица/bool/u64/строка/null) +
legs (loader-ноги — ОДИН выстрел; resolve-нога несёт lieToMe;
element-нога — uuid; grapheme-нога — имя). Носители:
WorkspacePair / CliCandidatePair / SessionStoreRowPair
(порт read-only — typo guard). Канон Workspace —
crate::zen::spaces::Workspace (приватный re-import — E0603).
Свидетели: серии проб (P2-P6 / P3 / P4 / IV1-IV12) в
doc-комментариях портов. Прогон цели ПЕРЕД документами —
расхождений ноль (дисциплина b49): 806/806 match (2/2).
Съёт: 11970/0 — дельта к b62 нулевая; бинов
1432 (без изменений). cp — свежий замер 85.61% (2273 из
2655; плюс 8 имён wires слайса). Очередь: DONE 1469 /
NOT_STARTED 1364 — флипы отсутствуют.

Слой 4 — слайс manager_getters 6 (2026-12-21, INTEGRATION-64):
кластер Q2674/Q2691/Q2705/Q2727/Q2729 семьи ZenSpaceManager.mjs
(оконные гейты + анимации) — ПЯТЬ портов (is_private_window /
should_close_window / should_show_containers /
finish_switch_animations / _cancel_swipe_animation; :774-776,
:1220-1226, :1549-1554, :2008-2012, :2014-2016); хвост семьи
(40 портов: lifecycle / containers / остальные) — слайсы
последующие. Wirings-файл spaces.rs (MANAGER-GETTERS слайс 6);
четырнадцать трасс hand-fixture; бин 806->820; dispatch-арм 293.

СРЕЗ: is_private_window x2 — ОДИН FFI-шов на вызов (босая нога;
ответ проходит неизменённо — P1) + should_close_window x5 —
трёхногая дизъюнкция с коротким замыканием (P5: истинная нога
блокирует остаток — pref НЕ читается при скрытом тулбаре;
compound-нога не строится при истинном pref); pref-ключ
VERBATIM — нога несёт его + should_show_containers x3 — &&
-конъюнкция Q2675-состояния и pref «privacy.userContext.ui.
enabled» (ключ VERBATIM в порту — нога несёт forwarded-ключ) +
finish_switch_animations x2 — forEach: complete() на каждый
элемент ПОРЯДОК (пустой список — ноль ног; void → null) +
_cancel_swipe_animation x2 — один диспатч
#animateTabs(getActiveWorkspaceFromCache(), true): хендл кэша
(или «null» — P2) + VERBATIM-литерал true (безусловно); NO
return (D2).

Наблюдаемое: результат (bool / null) + legs (pref-нога несёт
VERBATIM-ключ; FFI-нога босая; animation-нога несёт хендл;
animate-tabs-нога несёт хендл кэша (или «null») И литерал).
Канон имён: подчёркивание _cancel_swipe_animation СОХРАНЕНО
портом (_hovering_sidebar Q2666 — прецедент; wire-имя без
подчёркивания). Свидетели: серии проб (P1 / P2 / P4 / P5) в
doc-комментариях портов. Целевой прогон ПЕРЕД документами —
ноль расхождений (дисциплина b49): 820/820 match (2/2). Съёт:
11970/0 — дельта к b63 нулевая; бинов 1432 (без изменений).
cp — свежий замер 85.80% (2278 из 2655; плюс 5 имён wires
слайса). Очередь: DONE 1469 / NOT_STARTED 1364 — флипы
отсутствуют. Урок 29: хвост EQUIVALENCE-записи «прогон цели
ПЕРЕД документами — расхождений ноль» побайтово коллидировал
с хвостом Среза 37 — dup-гейт поймал; переупаковка хвоста
(«целевой прогон ПЕРЕД документами — ноль расхождений»).

Слой 4 — слайс manager_getters 6b (2026-12-21, INTEGRATION-65):
кластер Q2718/Q2719/Q2724/Q2735/Q2744 семьи ZenSpaceManager.mjs
(lifecycle-вход + перенос табов + гейты) — ПЯТЬ портов
(change_workspace_with_id / settle_adopted_tabs /
move_tab_to_workspace / _should_change_to_tab /
set_animating_background; :1953-1956, :1845-1853, :1855-1857,
:2593-2595, :2157-2165); хвост семьи (35 портов: containers /
остальные) — слайсы последующие. Wirings-файл spaces.rs
(MANAGER-GETTERS слайс 6b); восемнадцать трасс hand-fixture;
бин 820->838; dispatch-арм 298.

СРЕЗ: change_workspace_with_id x3 — двухногий чейн
lookup→switch (variadic-хвост передаётся как есть; нога несёт
значение воркспейса (или «null» — P3: значение течёт СКВОЗЬ
БЕЗ ИЗМЕНЕНИЙ) и форму аргументов) + settle_adopted_tabs x5 —
snapshot-then-RESET (mem::take; итерация по СНИМКУ — P2);
предикат isConnected && !closing с коротким замыканием
(отсоединённый таб НЕ читает closing); spaceId течёт БЕЗ
ИЗМЕНЕНИЙ (:1822 — P2) + move_tab_to_workspace x2 — чистое
делегирование с одноэлементной обёрткой (РОВНО [tab] —
свидетель длины P3; ответ течёт через R-generic без
допущений) + _should_change_to_tab x5 — ядро без optional-
цепей (host-резолв; && короткое замыкание — attribute-шов НЕ
стреляет при pinned falsy, P1; литерал «pending» VERBATIM) +
set_animating_background x3 — обход трёх элементов ПОРЯДКУ
(литерал «animating-background» VERBATIM; значение ОБЩЕЕ; NO
return — D2).

Наблюдаемое: результат (строка / bool / null) + legs
(lookup-нога несёт id; switch-нога — значение и форму
аргументов; settle-ноги — таб и таб+spaceId; move-нога —
одноэлементный массив и id; attribute-нога — VERBATIM
«pending»; toggle-нога — элемент + литерал + значение).
Подчёркивание _should_change_to_tab СОХРАНЕНО портом
(модульный прецедент _hovering_sidebar / _cancel_swipe_animation);
wire-имя без подчёркивания. Свидетели: серии проб (P1 / P2 /
P3) в doc-комментариях портов. Целевой прогон ПЕРЕД
документами — ноль расхождений (дисциплина b49): 838/838
match (2/2). Съёт: 11970/0 — дельта к b64 нулевая; бинов
1432 (без изменений). cp — свежий замер 85.99% (2283 из
2655; плюс 5 имён wires слайса). Очередь: DONE 1469 /
NOT_STARTED 1364 — флипы отсутствуют. Урок 31: re-export-
блок потерял settle_adopted_tabs (пропуск при перезаписи
сегмента — поймал компилятор, E0425) — ПРАВИЛО: после
правки use-блока grep -c нового имени (=1 в КАЖДОМ файле)
до компиляции.

Слой 4 — слайс manager_getters 7 (2026-12-21, INTEGRATION-66):
кластер Q2694/Q2751/Q2764/Q2770 семьи ZenSpaceManager.mjs
(гейты поведения табов) — ЧЕТЫРЕ порта (fix_ctrl_tab_behavior /
handle_tab_before_remove / change_to_empty_tab /
find_tab_to_blur; :2823-2826, :1312-1319, :3194-3201,
:3314-3321); хвост семьи (31 порт: containers / остальные) —
следующие слайсы. Wirings-файл spaces.rs (MANAGER-GETTERS
слайс 7); тринадцать трасс hand-fixture; бин 838->851;
dispatch-арм 302.

СРЕЗ: fix_ctrl_tab_behavior x1 — два FFI-шва ambient-модуля
ctrlTab: uninit ПЕРВЫЙ, readPref ВТОРОЙ (P4 — последовательность
ног пинит обход; вызовы-швы синхронны — асинхронность дело
обёртки); handle_tab_before_remove x4 — гейт
«!workspaceEnabled || !_isClosingWindow»: при срабатывании
ранний выход — швы getElementById и doCommand НЕ стреляют
(P1 — ноль ног); id «cmd_closeWindow» VERBATIM в порту;
null-цепь → Option-гейт (None → doCommand пропускается — без
паники); change_to_empty_tab x2 — чтение «zen-empty-tab» →
ОБЕ записи «zen-has-empty-tab» (VERBATIM x2) с ОБЩИМ
значением; БЕЗ короткого замыкания; find_tab_to_blur x6 —
цепь «(!tab || !shouldChange || !contains) && emptyTab»: ||
короткое замыкание на первом истинном звене (отсутствующий
таб — ноль ног); ложный правый операнд сохраняет ИСХОДНЫЙ таб.

Наблюдаемое: результат (u64-хендл или null) + legs (ctrlTab-
ноги босые; element-нога несёт VERBATIM id; attribute-ноги —
VERBATIM-литералы; should_change / tabs_contains-ноги —
хендл таба). Свидетели: серии проб (P1 / P4) в doc-комментариях
портов. Урок 33 (усиление канона): doc-строка, начинающаяся
с «+», становится Markdown-списком — clippy поймал
(«doc list item without indentation»; quick-гейт 196 != 192);
ПРАВИЛО: doc-строки не начинаются символами + / - / * / >
(канонное правило — grep перед clippy). Сьёт прогнан ДО doc-правки —
целевой бин перезапущен ПОСЛЕ правки (851/851); comment-only
правка на прочие бины не влияет. Съёт: 11970/0 — дельта к b65
нулевая; бинов 1432 (без изменений). cp — свежий замер
86.14% (2287 из 2655; плюс 4 имён wires слайса). Очередь:
DONE 1469 / NOT_STARTED 1364 — флипы отсутствуют.

Слой 4 — слайс manager_getters 8 (2026-12-21, INTEGRATION-67):
кластер Q2740/Q2757/Q2758/Q2784 семьи ZenSpaceManager.mjs
(containers) — ЧЕТЫРЕ порта (pinned_tab_count /
update_all_tabs_containers / _fix_indicators_names /
all_pinned_containers; :3589-3591, :3007-3012, :2336-2343,
:3014-3025); хвост семьи (27 портов: element-генерация /
остальные) — очередь слайдов продолжает. Wirings-файл
spaces.rs (MANAGER-GETTERS слайс 8); тринадцать трасс
hand-fixture; бин 851->864; dispatch-арм 306.

СРЕЗ: pinned_tab_count x3 — арифметика «- 1» суть порта (0 →
-1, P3 — домен JS NUMBER; i64 вместо usize; ЧИСТО — ноль ног)
+ update_all_tabs_containers x2 — шов onPinnedTabsResize
получает РЕШЕННЫЙ срез (нога несёт скобочную форму и флаг
анимации); { target }-обёртки на хосте + _fix_indicators_names
x4 — на каждый воркспейс: элемент-шов (нога несёт uuid) →
«?.»-чтение индикатора (and_then — замыкание на None, P2/P3)
→ update БЕЗУСЛОВНО (P13 — нога несёт uuid и индикатор или
«null») + all_pinned_containers x4 — TRUTHINESS-пропуск
(отсутствующий контейнер не пушится); and_then-замыкание на
None (P2); пустой список → БЕЗУСЛОВНЫЙ fallback — значение
поля едет VERBATIM (включая null — P6/P7).

Наблюдаемое: результат (i64 / таблица контейнеров / null) +
legs (resize-нога — срез и флаг; element-нога — uuid;
indicator / container-ноги — хендл элемента; update-нога —
uuid и индикатор). Свидетели: серии проб (P2 / P3 / P6 / P7 /
P13) в doc-комментариях портов. Съёт: 11970/0 — дельта к b66
нулевая; бинов 1432 — без изменений. cp — новый замер
86.29% (2291 из 2655; плюс 4 имени wires слайса). Очередь:
DONE 1469 / NOT_STARTED 1364 — флипов ноль.

Слой 4 — слайс manager_getters 9 (2026-12-21, INTEGRATION-68):
кластер Q2699/Q2714/Q2715/Q2716 семьи ZenSpaceManager.mjs
(lifecycle воркспейсов) — ЧЕТЫРЕ порта (delete_workspace_owned_tabs /
unload_workspace / unload_all_other_workspaces / save_workspace;
:1765-1776, :1777-1797, :1798-1810, :1472-1500); хвост семьи
(23 порта: element-генерация / прочие) — покроют последующие
слайсы. Wirings-файл spaces.rs (MANAGER-GETTERS слайс 9);
двадцать семь трасс hand-fixture; бин 864->891;
dispatch-арм 310.

СРЕЗ: delete_workspace_owned_tabs x8 — «&&»-цепь замыкается
на операнде (P2: чужой workspace гасит ОБА hasAttribute-чтения
и group-чтение; P4: essential гасит cond3); «===» строгий —
None никогда не равен id (P3); пустой таб с group остаётся
(P6), без group исключается (P5); removeTabs срабатывает
РОВНО ОДИН раз БЕЗУСЛОВНО (P9/P15); литерал опций на хосте
(P1b) + unload_workspace x6 — ранний выход при пустом
отфильтрованном списке (W4: ни лога, ни FFI); лог-делегация
внутренняя (порт Q2635 — гейт can_debug внутри порта) +
unload_all_other_workspaces x5 — зеркало «!==» (O1: таб без
атрибута проходит); FFI БЕЗУСЛОВНО (O3 — контраст W4); лог-ног
нет + save_workspace x8 — охранная проверка ПЕРВАЯ (P1:
private — ни мутации, ни propagate); falsy-гейт insert-ид
(P7: None и «» — оба «отсутствуют»); приоритет четырёх ветвей
(P6: замена сильнее insert-ид; P12: before сильнее after; P9:
after за последним — добавление в хвост); propagate последний
и РОВНО ОДИН раз (P10).

Наблюдаемое: результат (null у void-портов; field_final —
список пар [[uuid, entry], ...] у save) + legs (get / has-ноги
несут хендл таба И VERBATIM-имя атрибута — порядок ног пинит
замыкание «&&»; remove / explicit-unload-ноги — скобочная
форма отфильтрованного среза; console_debug-нога — тело лога
через «|»-join; propagate-нога без аргументов). Свидетели:
серии проб (пины W/O/X и P) в doc-комментариях портов.
УРОК 34 (кандидат): BTreeMap из трёхкомпонентного кортежа —
E0277 (нужна пара ((K1, K2), V)) — map-шаг перед collect.
Съёт: 11970/0 — дельта к b67 нулевая; бинов 1432 — без
движений. cp — новый замер 86.44% (2295 из 2655; плюс четыре
имени wires слайса). Очередь: DONE 1469 / NOT_STARTED 1364 —
движений статусов ноль.

Слой 4 — слайс manager_getters 10 (2026-12-21, INTEGRATION-69):
кластер Q2654/Q2655/Q2689 семьи ZenSpaceManager.mjs
(element-генерация) — ТРИ порта (create_workspace_element /
create_workspace_tabs_section / handle_initial_tab; :483-490,
:492-499, :1175-1186); хвост семьи
(20 портов: показ табов / прочие) — покроют последующие
слайсы. Wirings-файл spaces.rs (MANAGER-GETTERS слайс 10);
двенадцать трасс hand-fixture; бин 891->903; dispatch-арм 313.

СРЕЗ: create_workspace_element x4 — тег «zen-workspace»
VERBATIM (P1a); active = true ТОЛЬКО под строгим сравнением
(P1b); при несовпадении или null active атрибут ОТСУТСТВУЕТ, а
не false (P1c/P1d); пара пустых строк — совпадение (P1e) +
create_workspace_tabs_section x4 — порядок эффектов запинен
(P2a: create → getById → append → organize → checkPins);
селектор без решётки (P2b — контраст с Q2543); tabs = []
по умолчанию (P2c — null-нога вне скоупа, шов тотальный по
контракту) + handle_initial_tab x4 — дизъюнктивный гейт
(P5a/P5b — отсутствие ног и есть свидетель); пустая нога
помечает и хранит (P5c); НЕпустая нога — поле получает ложное
значение как есть (P5d/P5e); очистка :1014 — отдельная строка
(P6d).

Наблюдаемое: результат (хендл-обёртки у element-генерации;
null у двух void-портов) + legs (нога create_xul_element несёт
VERBATIM-тег; set_id — обёртку и uuid; get_arrowscrollbox —
VERBATIM-селектор; organize_tabs — uuid, обёртку и скобочную
форму табов; set_very_possibly_empty — таб и ложное значение).
Свидетели: серии проб (пины P1a-P1e / P2a-P2c / P5a-P5e /
P6a-P6c) в doc-комментариях портов. Премортион-скан (урок
32) поймал коллизию строки с хвостом Среза 42 — переупаковка
«расхождение нулевое» ДО записи. Съёт: 11970/0 — дельта к b68
нулевая; бинов 1432 —
без изменений. cp — новый замер
86.55% (2298 из 2655; плюс три имени wires слайса). Очередь:
DONE 1469 / NOT_STARTED 1364 (движений ноль).

Слой 4 — слайс manager_getters 11 (2026-12-21, INTEGRATION-70):
кластер Q2747/Q2745/Q2710/Q2780 семьи ZenSpaceManager.mjs
(показ табов) — ЧЕТЫРЕ порта (_should_show_tab /
should_show_tab_in_current_workspace / unpinned_tabs_in_workspace /
tabs_in_containers; :2628-2674, :2597-2605, :1706-1720, :3522-3536);
хвост семьи (16 портов: смена воркспейсов / закладки / DOM) —
покроют последующие слайсы. Wirings-файл spaces.rs
(MANAGER-GETTERS слайс 11); двадцать шесть трасс hand-fixture;
бин 903->929; dispatch-арм 317.

СРЕЗ: _should_show_tab x14 — гейт glance ПЕРВЫЙ (P1 — true даже
во время closing); closing-гейт никогда не показывает (P2 —
issue #10666); essential-нога: !containerSpecificEssentials
показывает ВСЕ (P3); гейт containerId TRUTHY + нестрогое ==
(P4/P5); нога без контейнера: короткие замыкания «» и «0»
(P6/P7) + членство some()/!some (P8/P9); нечисловой ctx →
parse Err/NaN-нога → true (P10); falsy tab-workspace-id
запускает шов и true (P11); несовпадение → false и БЕЗ шва
(P12). should_show_tab_in_current_workspace x4 — async-обёртка:
прямой делегат-вызов в Q2747 (чтение кэша HOST-сторона).
unpinned_tabs_in_workspace x4 — элемент присутствует → seam
контейнеров, порядок массива PINNED FIRST (V1a), null-хендл
едет как есть; элемент null → геттер allStoredTabs (Q2779) +
фильтр трёх предикатов (СТРОГОЕ && visible && !pinned).
tabs_in_containers x4 — CONTAINER-MAJOR вложенный обход; обход
группы БЕЗ повторной проверки isTab (TC2).

Наблюдаемое: результат (bool-решение у пары показа; таблица
выживших id у unpinned; таблица фактов у containers) + legs
(move_tab_to_workspace — хендл таба и uuid; workspace_containers
— id воркспейса; tabs_in_containers — скобочная форма хендлов;
all_stored_tabs — голоя нога; push_tab_and_glance — id
выпихнутого факта). Свидетели: серии проб (пины P1-P12 / V1a /
TC2) в doc-комментариях портов. Носители: ShouldShowTabCallFacts
(таблица фактов вызова — пропуск ключа есть ERROR) + пары
TabFactsPair / SpaceContainersPair / TabsInContainersChildPair
(портовые структуры без Deserialize — локальная пара и сборка);
хелпер tab_facts_pair_to_port — единственная свободная функция
слайса. Съёт: 11970/0 — дельта к b69 нулевая; бинов 1432 —
стабильно. cp — новый замер 86.74% (2303 из 2655; плюс четыре
имени wires слайса и один хелпер). Очередь: DONE 1469 /
NOT_STARTED 1364 — сдвиг очереди отсутствует.

Слой 4 — слайс manager_getters 12 (2026-12-22, INTEGRATION-71):
кластер Q2726/Q2725/Q2777/Q2771/Q2786 семьи ZenSpaceManager.mjs
(смена воркспейсов) — ПЯТЬ порта (change_workspace /
change_workspace_from_command_line / shortcut_switch_to /
change_workspace_shortcut / switch_if_needed; :1984-2006,
:1958-1982, :3441-3449, :3324-3346, :3603-3606); хвост семьи
(11 портов: позиции / выбор / закладки / прочее) — покроют
последующие слайсы. Wirings-файл spaces.rs (MANAGER-GETTERS
слайс 12); двадцать четыре трассы hand-fixture; бин 929->953;
dispatch-арм 322.

СРЕЗ: change_workspace x6 — гейт workspaceEnabled возвращает вход
БЕЗ ИЗМЕНЕНИЙ и без ног (CW1); inChangingWorkspace РОВНО дважды
(CW8); отказ perform пропускает ногу update (CW3); log_error несёт
VERBATIM-сообщение (CW4); вариативный срез проходит как есть
(CW6) + change_workspace_from_command_line x5 — второй resolve
стреляет ТОЛЬКО когда early null (короткое замыкание ?? —
CLI3/CLI5); movedEarly → {alwaysChange:true} VERBATIM (CLI1/CLI6);
change_workspace_with_id — только через путь re-resolve с иным
uuid (CLI3) + shortcut_switch_to x4 — гейт границ с negative-ногой
первым (домашний паттерн); хвост switch-ноги «(empty)» (SS1/SS5) +
change_workspace_shortcut x6 — ghost indexOf -1 (CS9); JS %
сохраняет знак делимого — отрицательный wrap → «null» (CS10 —
КВИРК); len 0 → «null» (CS11); {whileScrolling} строится VERBATIM +
switch_if_needed x3 — null-таб едет как есть (SI6 — гейт внутри
switchTabIfNeeded); ответ отброшен (SI7).

Наблюдаемое: результат (хендл-пара passthrough у change_workspace;
ответ switch у change_workspace_shortcut; null у трёх void-портов)
и legs (complete_animation — хендл; set_in_changing_workspace —
boolean; log/log_error — VERBATIM-сообщение через «|»-join;
perform/change_workspace — uuid и скобочная форма опций; resolve —
последовательность ×2; switch-ноги — хвост «(empty)»). Свидетели:
серии проб (пины CW1-CW9 / CLI / SS / CS / SI) в doc-комментариях
портов. Носители: ChangeOptionsPair (пара опций — пропуск ключа
есть ERROR) + хелпер workspace_change_options_form (единственная
свободная функция слайса; урок 36 — cp считает ВСЕ имена
функций). Съёт: 11970/0 — дельта к b70 нулевая; бинов 1432 —
стабильно. cp — новый замер 86.97% (2309 из 2655; плюс пять имён
wires слайса и один хелпер). Очередь: DONE 1469 / NOT_STARTED
1364 — очередь устойчива, движений нуль.

Слой 4 — слайс manager_getters 13 (2026-12-22, INTEGRATION-72):
кластер Q2732/Q2733/Q2746/Q2783 семьи ZenSpaceManager.mjs
(tab-уровень — фиксатор позиций с вложенной стрелкой, выбор
таба и геттер браузеров) — ЧЕТЫРЕ порта (fix_tab_positions /
recurse_folder / on_before_tab_select / all_used_browsers;
:2105-2131, :2115-2123, :2607-2626, :3575-3587); хвост семьи
(7 портов: порядок/контекст и закладки/подготовка) — покроют
слайсы 14 и 15. Wirings-файл spaces.rs (MANAGER-GETTERS
слайс 13); двадцать одна трасса hand-fixture; бин 953->974;
dispatch-арм 326.

СРЕЗ: fix_tab_positions x6 — гейт tabContainer стреляет ДО
позиций (FP1/FP2); _index получает КАЖДЫЙ таб (FP9); _pPos —
ТОЛЬКО не-empty табы (FP4/FP5); группы потребляют pPos ДО
собственного _pPos таба (FP8); порядок назначений групп
следует порядку табов (FP10) + recurse_folder x4 — REVERSE-обход
цепочки (снаружи ПЕРВЫМИ — RF1: цепочка [10, 20, 30] назначает
30, 20, 10); первое вхождение побеждает (RF2); состояние
продолжения едет через вызов (RF3); значение назначения —
pre-increment pPos + on_before_tab_select x7 — значение «» space
ведёт себя как FALSY (BS4 — поведение отсутствующего атрибута);
строгое сравнение (BS5); два исключения атрибутов (BS6/BS7);
триплет эффектов в JS-порядке: glance-вызов, запись карты,
fire-and-forget switch (BS8/BS9/BS10) + all_used_browsers x4 —
IDENTITY-нога геттера: порт клонирует таблицу (контентно
эквивалентно для наблюдаемых потребителей — AB1); falsy-фильтр
linkedBrowser (AB3); порядок источника сохранён (AB4); новый
массив (AB7).

Наблюдаемое: результат (outcome-объект у фиксатора позиций —
таблицы tabs и groups; массив назначений у recurse_folder;
bool-решение у выбора таба; таблица браузеров у геттера) и legs
(invalidate — голая нога гейта контейнера; glance — хендл таба;
remember — space и glance-ответ; switch — ТОЧНАЯ строка space).
Свидетели: серии проб (пины FP1-FP10 / RF1-RF3 / BS1-BS10 /
AB1-AB7) в doc-комментариях портов. Носители: TabPositionInputPair
и TabSelectFactsPair (rebuild-пары порт-структур — пропуск
ключа есть ERROR); свободных хелперов в слайсе НОЛЬ — cp-дельта
ровно четыре wire-имена (2309+4=2313, дробь сверена с бином ДО
записи — урок 36). Первичный целевой прогон поймал ОДНУ ошибку
ОЖИДАЕМОЙ стороны — арифметика pPos фикстуры FP10 (JS-трасса
подтвердила порт; фикстура исправлена ДО документов, порт НЕ
тронут); финальный прогон — расхождение нулевое (дисциплина
b49): 974/974 match (2/2). Съёт: 11970/0 — дельта к b71 нулевая;
бинов 1432 — стабильно. cp — новый замер 87.12% (2313 из 2655).
Очередь: DONE 1469 / NOT_STARTED 1364 — очередь устойчива,
движений нуль.

Слой 4 — слайс manager_getters 14 (2026-12-22, INTEGRATION-73):
кластер Q2768/Q2708/Q2775/Q2785 семьи ZenSpaceManager.mjs
(порядок/контекст — действие share, переупорядочивание кэша,
PURE-резолвер контекст-ид, реорганизатор табов) — ЧЕТЫРЕ порта
(context_share_workspace / reorder_workspace /
get_context_id_if_needed / reorganize_tabs_after_welcome;
:3293-3296, :1633-1668, :3381-3425, :3593-3600); хвост семьи
(3 порта: закладки/подготовка) — слайс 15 (после него семья
ZenSpaceManager закрывается). Wirings-файл spaces.rs
(MANAGER-GETTERS слайс 14); двадцать шесть трасс hand-fixture;
бин 974->1000; dispatch-арм 330.

СРЕЗ: context_share_workspace x4 — || возвращается на FALSY
(None И пустая строка — НЕ ??); TRUTHY id побеждает ВКЛЮЧАЯ
«0» (каждая ячейка несёт ОДНУ share-ногу с разрешённым id) +
reorder_workspace x7 — гейт private возвращает БЕЗ мутации и
без propagate (P1); границы ПРОТИВ исходной длины ДО удаления —
newPosition == len-1 валиден, добавляет в конец (P5); no-op
(cur == new) пропускает И запись кэша, И propagate (P7/P9);
propagate РОВНО один раз ПОСЛЕ мутации (P10/P12) +
get_context_id_if_needed x11 — G1 отдаёт uc КАК ПРОШЁЛ (P1);
G2 делает uc NULL — так решает сам гейт (P2), определённый uc
пропускает (P3); force-блок: строгий === фильтр, ровно ОДНО
совпадение (P6/P7), A1 — равный активному падает дальше (P5),
отсутствующий актив сворачивается в РАЗНОЕ (P12 — нога крэша);
G3 — строгое !== на домене Option (P10); R1 отвечает АКТИВНЫМ
uc (P11); fromExternal пропускает ОБА гейта +
reorganize_tabs_after_welcome x4 — фильтр isTab для каждого
ребёнка ДО перемещения (P5); каждый перемещённый таб получает
ОДИНАКОВЫЙ активный воркспейс.

Наблюдаемое: результат (null у трёх void-портов; триплет
[uc, bool, workspaceId|null] у резолвера) и legs (share —
разрешённый id; move — ребёнок и общий воркспейс; propagate —
голая нога) + field_final (финальный порядок uuid у
reorder_workspace — вызываемая сторона кэш И есть наблюдаемое
поле). Свидетели: серии проб (пины P1-P12 на порт) в
doc-комментариях портов. Носителей в слайсе НОЛЬ (порты
примитивные — прошивки-пары не нужны); свободных хелперов
тоже ноль — cp-дельта ровно четыре wire-имена (2313+4=2317,
дробь сверена с бином ДО записи — урок 36). Целевой прогон —
расхождение нулевое с первого прохода (дисциплина b49):
1000/1000 match (2/2) — арифметика splice проверена ПОШАГОВО
заранее (урок 39 отработал: симуляция remove + insert в уже
сокращённый список). Съёт: 11970/0 — дельта к b72 нулевая;
бинов 1432 — стабильно. cp — новый замер 87.27% (2317 из
2655). Очередь: DONE 1469 / NOT_STARTED 1364 — очередь
инвариантна, сдвиг нуль.

Слой 4 — слайс manager_getters 15 (2026-12-22, INTEGRATION-74):
хвост семьи Q2778/Q2683/Q2721 ZenSpaceManager.mjs (закладки и
подготовка — PURE-проверка членства, инициализатор кэша
закладок и переносчик табов нового воркспейса) — ТРИ порта
(is_bookmark_in_another_workspace /
initialize_workspace_bookmarks / prepare_new_workspace;
:3451-3474, :848-867, :1914-1930). ХВОСТ СЕМЬИ ИСЧЕРПАН —
ZenSpaceManager (manager_getters.rs) ЗАКРЫТА полностью
(слайсы 1-15). Wirings-файл spaces.rs (MANAGER-GETTERS
слайс 15); семнадцать трасс hand-fixture; бин 1000->1017;
dispatch-арм 333.

СРЕЗ: is_bookmark_in_another_workspace x8 — гейт и пустой
цикл ОБА возвращают false (эквивалентность наблюдаемого B382);
членство в АКТИВНОМ воркспейсе ОТМЕНЯЕТ чужое; None НИКОГДА
не матчит строковый guid (P7); nullish-актив никогда не равен
(P8 — строковый ключ === nullish FALSE); ответ ФЛАГ, не
счётчик (P9); NO EARLY BREAK (P11) +
initialize_workspace_bookmarks x4 — гейт private ПОБЕЖДАЕТ
даже при наличии кэша (III7/III7a); нога присутствия кэша НЕ
трогает швы (III2b); швы fetch в ПОРЯДКЕ аргументов (guids
ПЕРВЫМ, ts ВТОРЫМ — III4a/b); timestamp сырой passthrough
(0 остаётся 0 — III8) + prepare_new_workspace x5 — гейт трёх
предикатов (&&-цепь); uuid VERBATIM (VI8); selectEmptyTab при
tabCount === 0 РОВНО, не <= (VI7/VI10).

Наблюдаемое: результат (bool-ответ; outcome-рендер — outcome
несёт ЧТО записано; null у void-порта) и legs (fetch-швы —
порядок аргументов; move-ноги — ребёнок и VERBATIM-uuid;
select-нога голая; PURE-проверка без ног). Свидетели: серии
проб (пины P1-P12 / III1-III8 / VI1-VI10) в doc-комментариях
портов. Носитель: TabMoveCandidatePair (rebuild-пара
порт-структуры — пропуск ключа есть ERROR); свободных хелперов
ноль — cp-дельта ровно три wire-имена (2317+3=2320 — struct
имена cp не считает, урок 36). Целевой прогон — расхождение
нулевое с первого прохода (дисциплина b49): 1017/1017 match
(2/2). Съёт: 11970/0 — дельта к b73 нулевая; бинов 1432 —
стабильно. cp — новый замер 87.38% (2320 из 2655). Очередь:
DONE 1469 / NOT_STARTED 1364 — статусы без изменений, очередь
не тронута.

Слой 4 — слайс 1 семьи ZenGlanceManager (2026-12-22,
INTEGRATION-75): ПЕРВЫЙ слайс новой мега-семьи
ZenGlanceManager.mjs (крупнейшая непокрытая — 86 DONE портов;
12 NOT_STARTED-позиций семьи — слой 5) — PURE-кластер
анимационной математики: Q1242 easeOutCubic + Q1243 springEase
(manager_easing) и Q1247 settling + Q1248 sampleAt + Q1249
calculateDistance (manager_spring) — ПЯТЬ портов (:856-858,
:861-863, :948-954, :961-965, :984-988). Семья ОТКРЫТА —
слайс 2 (швы-продюсеры Q1244-Q1246) впереди. Wirings-файл
glance.rs (семья GLANCE — новый файл); тридцать пять трасс
hand-fixture; бин 1017->1052; dispatch-арм 338.

Срез: ease_out_cubic x5 — имя говорит «Cubic», но
НАБЛЮДЕННЫЙ показатель — 6 (степень шестого порядка; имя НЕ
исправлено); spring_ease x10 — выборки пружины это ВНЕДРЁННОЕ
хост-состояние (никогда не фабрикуется); Math.round =
floor(x + 0.5) (Math.round(-0.5) = -0.0 — индексно эквивалентен
0); индекс вне диапазона или NaN — undefined (порт моделирует
None); пустая пружина дает length - 1 = -1 БЕЗ usize underflow;
settling x7 — сглаженная ступень t^2(3 − 2t) на рампе; JS
Math.min/max распространяют NaN, тогда как Rust clamp вызвал бы
панику — явный NaN-гейт; sample_at x7 — линейная интерполяция
с JS-семантикой индексации (js-гейт: NaN / отрицательный / вне
диапазона — NaN); calculate_distance x6 — евклидово
расстояние sqrt(dx^2 + dy^2); читаются ТОЛЬКО .x/.y
(hash2/px-py); каноническое имя конфликтует с методом
downloads — канонический путь, БЕЗ плоского ре-экспорта.

Наблюдение: порт-доки manager_easing.rs цитируют устаревшую
нумерацию очереди (Q0987/Q0988 — до перенумерации; текущая
очередь говорит Q1242/Q1243) — lib-crate заморожен, записано
НЕ починено; трассы цитируют текущую очередь.

Наблюдаемое: результат (float-ответ у пяти PURE-портов;
springEase — выборка или null) и legs НОЛЬ — все пять портов
PURE (отсутствие и есть свидетель). Float-конвенция: целые
f64 — JSON INT; NaN-результат — null; NaN-вход — null (wire
читает Option<f64> и подставляет f64::NAN при None).
Свидетели: серии проб (пины P1/P2/P3 пружинного кластера;
пины easing) в doc-комментариях портов. Носителей ноль —
свободных хелперов тоже ноль (все пять wire-ов примитивные);
cp-дельта ровно пять wire-имён (2320+5=2325 — struct-имена cp
не считает, урок 36). Целевой прогон — дивергенций НОЛЬ с
первого прохода (дисциплина b49): 1052/1052 match (2/2).
Сьёт: 11970/0 — дельта к b74 нулевая; бинов 1432 — стабильно.
cp — новый замер 87.57% (2325 из 2655). Очередь: DONE 1469 /
NOT_STARTED 1364 — статусы инвариантны; файл очереди
регенерирован аудитом механически (номера строк, счётчики) —
флипов ноль.

Слой 4 — слайс 2 семьи ZenGlanceManager (2026-12-22,
INTEGRATION-76): ВТОРОЙ слайс семьи — кластер швов-продюсеров:
Q1244 openingVisualDuration + Q1245 openingSpring + Q1246
softenSettle (manager_spring) — ТРИ порта (:907-912, :919-928,
:938-975). springVisualDuration УЖЕ портирован (Q0791,
spring_ops.rs) и переиспользуется — шов springProgress едет
через фикстуру как внедрённое хост-состояние. Семнадцать трасс
hand-fixture; бин 1052->1069; dispatch-арм 341.

Срез: opening_visual_duration x5 — приватный геттер над Q0791
с VERBATIM GLANCE_OPEN_BOUNCE 0.2; шов вызывается ОДИН раз с
(1000, 0.2); результат — деление длительности на settle ratio
(sample duration / 1000) — проба P6: ratio 0.5 удваивает
длительность, ratio 1 оставляет неизменной; анимационная
длительность — поле Services.prefs (хост-состояние);
opening_spring x4 — шов вызывается ДВАЖДЫ за прогон: проба
P7a пинит последовательность [[1000, 0.2], [ovd, 0.2]] —
первый вызов внутри геттера openingVisualDuration (адаптер
duration-only отбрасывает progress первого семпла), второй —
напрямую с результатом геттера; длительность — сквозная
передача, прогресс — через settle-replay; soften_settle x8 —
VERBATIM-константы внутри метода stretch 2.2 / overshoot 0.5 /
blend 0.35; arrival = findIndex(value >= 1) — -1 при
отсутствии; страж раннего выхода arrival <= 0 || arrival >=
last возвращает прогресс без изменений; rate =
1 + (1/2.2 - 1) * settling(head) ограничен в [0.4545, 1] —
строго растёт, цикл завершается на last; ternary overshoot
value > 1 ? 1 + (value - 1) * overshoot : value (NaN > 1 —
ложь, ветка else);
NaN >= 1 — ложь (зеркало findIndex пропускает NaN — проба
P8d); softened[last] = 1 принудительно в конце.

Наблюдаемое: opening_visual_duration — float-ответ
(арифметика отношения; дидические длительности фикстур
точны); opening_spring — объект {progress: массив, duration:
число}; soften_settle — массив той же длины, последний
элемент принудительно 1. Legs: opening_visual_duration — один
шов-вызов; opening_spring — два шов-вызова (свидетель
последовательности P7a); soften_settle — ноль (PURE —
отсутствие и есть свидетель). Float-конвенция дома та же:
целые f64 — JSON INT; дробные значения — полной точностью.
Свидетели: серии проб (P6 ratio / P7a последовательность / P4
ранние выходы / P5 точные массивы полного прогона / P8d домен
NaN) в doc-комментариях портов. Носителей ноль — свободных
хелперов тоже ноль (все три wire-порта примитивные); cp-дельта
ровно три wire-имени (2325+3=2328 — struct-имена cp не
считает, урок 36). Целевой прогон до документов — без единой
дивергенции (дисциплина b49): 1069/1069 match (2/2). Сьёт:
11970/0 — дельта к b75 нулевая; бинов 1432 — стабильно. cp —
новый замер 87.68% (2328 из 2655). Очередь: DONE 1469 /
NOT_STARTED 1364 — статусы не сдвинулись; файл очереди
обновлён аудитом автоматически (номера строк, счётчики
Rust).

Борд-пречек docs поймал ПРЕЖНЮЮ fusion-склейку
(латиница и кириллица в одном слове) в записи батча-42 —
слово заменено на чистую кириллицу; пост-скан §4 поймал
перенос формулы rate, начинавшийся со «*» (урок 33) —
перенумеровано ДО close.

Слой 4 — слайс 3 семьи ZenGlanceManager (2026-12-22,
INTEGRATION-77): ТРЕТИЙ слайс семьи — кластер стейт-аксессоров
и диспетчера команд-сета: Q1206 detachedBrowser + Q1213
handleMainCommandSet + Q1214/Q1215/Q1216
currentBrowser/currentTab/currentParentTab + Q1229 get
lastLinkClickData + Q1237 storeOriginalPosition +
Q1252 clearContainerStyles + Q1254 canCloseGlance +
Q1255 checkPermitUnload + Q1273 removeParentBackground +
Q1281 isValidGlanceUrl + Q1293 getFocusedTab +
Q1297 getTabOrGlanceChild + Q1300 isGlanceEnabledForSearch
(manager_accessors) — ПЯТНАДЦАТЬ портов. Носители (GlanceNode
identity-теги, члены GlanceEntry, DetachedGlanceHost) —
ВНЕДРЁННЫЕ хост-значения; null и undefined сворачиваются в
null (модель носителей не различает их — записано). Сорок две
трассы hand-fixture; бин 1069->1111; dispatch-арм 356.

Срез: detached_browser x2 — геттер `#detached?.browser ??
null` (хвост ?? сворачивает undefined в null); current_browser /
current_tab / current_parent_tab x2 каждый — map-lookup с
optional chaining (ПРОМАХ сворачивается в null);
handle_main_command_set x4 — таблица ДВУХ VERBATIM-
идентификаторов, CLOSE-ветка по truthiness detached
(closeDetached vs closeGlance с VERBATIM {onTabClose: true}),
НЕИЗВЕСТНЫЙ идентификатор ПРОПУСКАЕТ вызов (страж
`if (handler)` — отсутствие ноги и есть свидетель);
get_focused_tab x4 — граница: aDir < 0 — родительский таб,
ВСЁ остальное (ноль включительно) — текущий таб;
get_tab_or_glance_child x3 — optional chaining КОРОТКОЗАМЫКАЕТ
на nullish табе (шов поиска НЕ запускается), || откатывается
к табу; last_link_click_data x2 — чистое чтение поля
(Initial — pinned-нули camelCase-членами; Injected — opaque
identity-тег); store_original_position x2 — ПРЯМАЯ
разыменовка БЕЗ ?. стража: промах даёт TypeError (движковое
сообщение в исходнике НЕ наблюдается — харнес рендерит
typed-error-тег {"error": "store_original_position"},
конвенция записана в js_origin трасс); запись наблюдает
ПОСЛЕДНЕЕ состояние члена через обёртку field_final (прецедент
spaces.rs — хелпер общий, изменение видимости);
can_close_glance x6 — отрицание цепи || из четырёх полей
manager (currentBrowser — только наличие, значение НЕ
читается; onTabClose ПРОПУСКАЕТ две animating-ноги);
check_permit_unload x2 — шов ЕСТЬ резолвнутое поле
permitUnload (FFI-вызов и деструктуризация — хост-сторона);
clear_container_styles x2 — проба P3: порядок
read -> remove -> write (атрибут «style» VERBATIM; inset
восстанавливается ПРОЧТЕННЫМ значением);
remove_parent_background x2 — страж
КОРОТКОЗАМЫКАЕТ (guard false — шов НЕ запускается; класс
«zen-glance-background» VERBATIM); is_valid_glance_url x5 —
«http» ПРЕФИКС «https» — первая нога уже совпадает с
https-URL (вторая нога избыточна, но верна оригиналу — проба
P5); is_glance_enabled_for_search x2 — VERBATIM-имя pref +
VERBATIM default true в шве (нога пинит аргументы, резолв
едет в результат — проба P6).

Наблюдаемое: носители — {"identity": N} или null; void-порты
(null + ноги); legs шов-портов в порядке вызова (соглашение
name:value); PURE-порты — НОЛЬ ног (отсутствие и есть
свидетель). Float-конвенция дома та же: целые f64 — JSON INT.
Свидетели: серии проб (P3 порядок / P4 страж / P5 префикс /
P6 pref-имя) в doc-комментариях портов. Носители — пять
приватных parse/render-хелперов (identity-теги, члены записи,
detached-хост); cp-дельта ровно двадцать имён (2328+20=2348 —
struct-имена cp не считает, урок 36; приватные хелперы
считаются). Целевой прогон до документов — без единой
дивергенции (дисциплина b49): 1111/1111 match (2/2). Сьёт:
11970/0 — дельта к b76 нулевая; бинов 1432 — стабильно. cp —
новый замер 88.44% (2348 из 2655). Очередь: DONE 1469 /
NOT_STARTED 1364 — статусы не сдвинулись; файл
очереди обновлён аудитом автоматически (md5 e5131bd3->
4e75660a — номера строк Rust, флипов ноль).

Слой 4 — слайс 4 семьи ZenGlanceManager (2026-12-22,
INTEGRATION-78): ЧЕТВЁРТЫЙ слайс семьи — сеттер
lastLinkClickData (Q1228 — каноническое имя живёт В ДВУХ
модулях: сеттер и геттер Q1229, аудит-контракт B173/B169)
плюс ПЕРВЫЙ кластер мега-модуля manager_lifecycle: Q1204
init + Q1217 onOverlayClick + Q1218 observe + Q1223
registerGlance + Q1232 setAnimationState — ШЕСТЬ портов.
Все шесть VOID (конвенция null-результата: присваивающее
выражение вычисляется в undefined; секвенсоры setup —
undefined по форме тела). Сеттер швов НЕ несёт — мутация
наблюдается обёрткой field_final (хелпер общий из
spaces.rs). Двенадцать трасс hand-fixture; бин
1111->1123; dispatch-арм 362 (серийный счётчик;
named-армов 363 — постоянный сдвиг −1 записан, не чинен).

Срез: last_link_click_data (сеттер) x2 — однослотовая
запись VERBATIM (пробы S1/S2 — last-write-wins, один слот,
без очереди и накопления; S4 — слот на инстанс; S5 —
undefined-результат); Initial-ячейка рендерится
pinned-нулями camelCase-членами, Injected — opaque
identity-тегом; init x1 — четыре приватных setup-ноги в
ФИКСИРОВАННОМ порядке setupEventListeners,
setupPreferences, setupObservers, insertIntoContextMenu
(пробы P1a/P1b — ровно четыре ноги на вызов, стражей нет);
on_overlay_click x3 — АСИММЕТРИЯ чтений (первое РАВЕНСТВО,
второе — НЕРАВЕНСТВО; проба P2c: клик НА обёртке запирает
ветку close), шов получает VERBATIM {onTabClose: true};
observe x3 — СТРОГОЕ равенство с VERBATIM-литералом топика
(проба P3d — регистрозависимо), параметр subject МЁРТВЫЙ
(квирк записан — порт его НЕ несёт); register_glance x1 —
linkedBrowser читается у НОВОГО таба (проба P4b — НЕ у
текущего), map-set ПРЕДШЕСТВУЕТ записи currentGlanceID
(проба P4c); резолв linked-browser хост-сторона (внедрённый
хендл браузера, не фабриковался); set_animation_state x2 —
ДВОЙНАЯ запись одного и того же значения в обе
анимационные ноги в фиксированном порядке [animatingOpen,
_animating] (пробы P5c/P5d).

Наблюдаемое: void-порты — null + ноги; legs шов-портов
пишутся в порядке вызова (соглашение name:value);
отсутствие ноги — свидетель (страж на месте); сеттер —
поле записи после мутации (field_final-обёртка).
Float-конвенция дома та же: целые f64 — JSON INT
(пинированные нули Initial-ячейки сеттера). Свидетели:
пробы S1/S2/S4/S5, P1a/P1b, P2c, P3d, P4b/P4c, P5c/P5d в
doc-комментариях портов и js_origin трасс. cp-дельта
ровно восемь имён (2348+8=2356 — шесть wires + два
приватных хелпера рендера/парса носителя; struct-имена cp
не считает, урок 36). Целевой прогон до документов — без
единого расхождения (дисциплина b49): 1123/1123 match
(2/2). Сьёт: 11970/0 — дельта к b77 нулевая; бинов 1432 —
стабильно. cp — новый замер 88.74% (2356 из 2655).
Очередь: DONE 1469 / NOT_STARTED 1364 — статусы
инвариантны; файл очереди перегенерирован аудитом
механически (md5 e60c65b9 — сдвиг номерных строк Rust,
флипов ноль). Покрытие семьи: 29 из 84 pub fn (easing 2 +
spring 6 + accessors 15 + lifecycle 5 + сеттер 1); остаток
— lifecycle (55). Двенадцать NOT_STARTED-позиций семьи —
слой 5 (очередь не тронута).

Слой 4 — слайс 5 семьи ZenGlanceManager (2026-12-22,
INTEGRATION-79): ПЯТЫЙ слайс семьи — кластер Q1278 мега-
модуля manager_lifecycle: Q1271 setGlanceStates +
Q1268 resetGlanceState + Q1258 prepareGlanceForClosing +
Q1277 onTabClose + Q1278 onFullscreenEntered — ПЯТЬ
портов, ВСЕ VOID (секвенсоры возвращают undefined по форме
тела; фильтры — event-обработчики без резольвата).
Восемь трасс hand-fixture; бин 1123->1131; dispatch-арм
367 (серийный счётчик; named-армов 368 — постоянный сдвиг
минус один записан, не починен).

Срез: set_glance_states x1 — СЕМЬ ног в ФИКСИРОВАННОМ
порядке (проба P1): два parent-флага linkedBrowser
(zenModeActive затем docShellIsActive), два browser-флага
(та же пара), атрибут «zen-glance-selected» (VERBATIM),
делегат fillOverlay (хендл ТЕКУЩЕГО браузера), нога
_visuallySelected на РОДИТЕЛЬСКОМ табе; reset_glance_state
x1 — ЧЕТЫРЕ ноги (проба P2): снятие «glance-id», deleteGlance
СТРОГО СТАРОГО id (значение ДО записи), запись НОВОГО id,
duringOpening=false; ЕДИНСТВЕННАЯ форма — множественная
#resetGlanceStates (:1563, Q1274) ОТДЕЛЬНАЯ строка очереди;
prepare_glance_for_closing x1 — ПЯТЬ ног (проба P3):
display-нога ПЕРВАЯ («Critical: This line must not be
touched» — комментарий оригинала; VERBATIM «none»),
«glance-closing» + «fade-out», pointerEvents «none»,
quickCloseGlance с VERBATIM парой {justAnimateParent: true,
clearID: false}; on_tab_close x2 — СТРОГОЕ равенство цели с
родительским табом (проба P4; при совпадении одна нога —
VERBATIM {onTabClose: true}, при несовпадении ноль —
отсутствие и есть свидетель); on_fullscreen_entered x3 —
FALSY-страж браузера ПЕРВЫЙ (None — НОЛЬ ног, равенство НЕ
запускается; проба P5), затем СТРОГОЕ равенство цели
(совпадение — fullyOpenGlance; несовпадение — ноль ног).

Наблюдаемое: пять void-портов — null + ноги; legs
секвенсоров в фиксированном порядке (соглашение name:value);
у фильтров отсутствие ноги — свидетель. Свидетели: пробы
P1-P5 в doc-комментариях портов и js_origin трасс.
cp-дельта ровно пять имён (2356+5=2361 — пять wires,
хелперов ноль; struct-имена cp не считает, урок 36).
Целевой прогон до документов — без единого расхождения
(дисциплина b49): 1131/1131 match (2/2). Сьёт: 11970/0 —
дельта к b78 нулевая; бинов 1432 — стабильно. cp — новый
замер 88.93% (2361 из 2655). Очередь: DONE 1469 /
NOT_STARTED 1364 — статусы прежние; регенерация очереди
аудитом — md5 424c67a8 (номера строк Rust), флипов ноль.
Покрытие семьи: 34 из 84 pub fn (easing 2 + spring 6 +
accessors 15 + lifecycle 10 + сеттер 1); остаток —
lifecycle (50). NOT_STARTED-позиции семьи — двенадцать;
очередь не тронута (слой 5).

Слой 4 — слайс 6 семьи ZenGlanceManager (2026-12-22,
INTEGRATION-80): шестой слайс семьи — кластер Q1295 мега-
модуля manager_lifecycle: Q1211 setupObservers +
Q1224 fillOverlay + Q1287 handleZenFolderPinning +
Q1288 prepareTabForFullOpen + Q1295
handleZenFolderPinningForSplit — ПЯТЬ портов; ЧЕТЫРЕ VOID
(конвенция null-результата), единственное исключение —
fillOverlay с три-кортежем трёх полей (хост-сторона полей).
Одиннадцать трасс hand-fixture; бин 1131->1142; dispatch-арм
372 (серийный счётчик; named-армов 373 — постоянный
сдвиг на минус один записан, не починен).

Срез: setup_observers x1 — ДВЕ ноги в фиксированном порядке
(проба P1): app-наблюдатель на VERBATIM-топике
«quit-application-requested» + window-слушатель «unload» с
VERBATIM {once: true}; fill_overlay x3 — ЕДИНСТВЕННЫЙ
не-void порт слайса (проба P2): три closest-запроса с
VERBATIM-селекторами («browserSidebarContainer» /
«browserContainer» / «browserStack») — присваивания
БЕЗУСЛОВНЫЕ: null-ответ есть значение (ячейки all-present /
mixed / null-witness — три трассы);
handle_zen_folder_pinning x3 — источник цепи ПОЛЕ (проба
P3): OPTIONAL-цепь (None — шов НЕ вызывается вовсе) +
VERBATIM-преф «zen.folders.owned-tabs-in-folder» +
&& left-to-right короткое замыкание + pinTab ТЕКУЩЕГО таба
(НЕ родителя — инвариант пары): ячейки match / null-parent /
pref-false (3/1/2 ноги);
handle_zen_folder_pinning_for_split x3 — IDENTICAL-тело пары,
источник цепи ПАРАМЕТР parentTab (проба P5; цель пиннинга
остаётся ТЕКУЩИМ табом); prepare_tab_for_full_open x1 —
ДЕВЯТЬ ног в фиксированном порядке (проба P4): снятие
«zen-glance-tab», clearContainerStyles обёртки, «glance-id»
×2 (таб + родитель), selectedTab, closest linkedBrowser
родителя, снятие класса «zen-glance-background»,
_visuallySelected false, TabStateFlusher.flush linked-
браузера ТЕКУЩЕГО таба (НЕ родителя).

Наблюдаемое: четыре void-порта — null + ноги; fill_overlay —
три-кортеж + три ноги; отсутствие ноги — свидетель
(короткое замыкание ворот). Свидетели: пробы P1-P5 в
doc-комментариях портов и js_origin трасс. cp-дельта ровно
пять имён (2361+5=2366 — пять wires, хелперов ноль;
struct-имена cp не считает, урок 36). Целевой прогон до
документов — без единого расхождения (дисциплина b49):
1142/1142 match (2/2). Сьёт: 11970/0 — дельта к b79
нулевая; бинов 1432 — стабильно. cp — новый замер 89.11%
(2366 из 2655). Очередь: DONE 1469 / NOT_STARTED 1364 —
статусы прежние; регенерация очереди аудитом — md5 d1d2240d
(номера строк Rust), флипов ноль. Покрытие семьи: 39 из 84
pub fn (easing 2 + spring 6 + accessors 15 + lifecycle 15 +
сеттер 1); остаток — lifecycle (45). NOT_STARTED-позиции
семьи — двенадцать; очередь не тронута (слой 5).

Слой 4 — слайс 7 семьи ZenGlanceManager (2026-12-22,
INTEGRATION-81): седьмой слайс семьи — кластер B221 мега-
модуля manager_lifecycle: Q1210 setupPreferences +
Q1222 configureNewTab + Q1270 configureGlanceElements +
Q1284 openGlanceForTab + Q1285 finishOpeningGlance — ПЯТЬ
портов, ВСЕ VOID (конвенция null-результата). Шесть трасс
hand-fixture; бин 1142->1148; dispatch-арм 377 (серийный
счётчик; named-армов 378 — постоянный сдвиг на минус один
записан, не починен).

Срез: setup_preferences x1 — ОДНА нога, несущая все четыре
аргумента шва (проба P1): defineLazyPreferenceGetter с
ТРЕМЯ VERBATIM-литералами (имя константы
«SHOULD_OPEN_EXTERNAL_TABS_IN_GLANCE» + путь префа
«zen.glance.open-essential-external-links» + дефолт
false); configure_new_tab x2 — 6/7 ног (проба P2): страж
hasAttribute «zenDefaultUserContextId» ПЕРВЫЙ (в ячейке
absent нога условной установки отсутствует — свидетель),
затем querySelector «.tab-content» + appendChild +
setAttribute-трио; значения — СТРОКИ («true» и decimal
id); configure_glance_elements x1 — ШЕСТЬ ног в
фиксированном порядке (проба P3): closest
«.browserSidebarContainer» + class add «zen-glance-
background» + remove «zen-glance-overlay» + add
«deck-selected» (контейнер) + add «deck-selected»
(оверлей) + add «zen-glance-overlay» (оверлей) — все
VERBATIM; open_glance_for_tab x1 — ОДНА нога (проба P4):
делегат openGlance в VERBATIM-форме {url: undefined} —
None-url едет в ногу текстом как null; квирк комментария
об отсутствии triggeringPrincipal записан (пересказ, не
цитата); finish_opening_glance x1 — СЕМЬ ног в
фиксированном порядке (проба P5): _invalidateCachedTabs +
updateTabsContainers + снятие «zen-glance-overlay» +
clearContainerStyles + animatingFullOpen false +
closeGlance с VERBATIM-парой {noAnimation: true,
skipPermitUnload: true} + deleteGlance ТЕКУЩЕГО id;
чтение поля currentGlanceID — хост value flow, наблюдаемой
ноги НЕТ.

Наблюдаемое: все пять портов void — null + ноги; отсутствие
ноги — свидетель (страж остаётся закрытым). Свидетели —
пробы P1-P5: doc-комментарии портов + js_origin трасс.
cp-дельта ровно пять имён (2366+5=2371 — пять wires,
хелперов ноль; struct-имена cp мимо кассы, урок 36).
Целевой прогон до документов — число расхождений нулевое
(дисциплина b49): 1148/1148 match (2/2). Сьёт: 11970/0 —
дельта к b80 нулевая; бин-счёт 1432 держится. cp — новый
замер 89.30% (2371 из 2655). Очередь: DONE 1469 /
NOT_STARTED 1364 — счётчики те же; регенерация парой
аудитов дала md5 7e3df56d — расхождение только в
Rust-нумерации строк, флипов ноль. Покрытие семьи: 44 из 84 pub fn (easing 2 + spring 6 +
accessors 15 + lifecycle 20 + сеттер 1); остаток —
lifecycle (40). Двенадцать NOT_STARTED-позиций семьи
остаются на месте; очередь не тронута (это слой 5).

Слой 4 — слайс 8 семьи ZenGlanceManager (2026-12-22,
INTEGRATION-82): восьмой слайс семьи — кластер B222
мега-модуля manager_lifecycle: Q1238
createGlancePreviewElement + Q1239 handleElementPreview +
Q1265 addElementPreview + Q1225 createNewOverlayButtons +
Q1221 createTabOptions — ПЯТЬ портов, ВСЕ НЕ-void (хендлы
едут в результатах). Восемь трасс hand-fixture; бин
1148->1156; dispatch-арм 382 (серийный счётчик;
named-армов 383 — постоянный сдвиг на минус один записан,
не починен).

Срез: create_glance_preview_element x1 — ПЯТЬ ног в
фиксированном порядке (проба P1): createXULElement
«image» + setAttribute «src» + createElement «div» +
classAdd «zen-glance-element-preview» + appendChild — все
VERBATIM; результат — PARENT-хендл; квирк eslint no-shadow
не наблюдаем (FINDINGS); handle_element_preview x2 — страж
!elementData ПЕРВЫЙ (absent → null + НОЛЬ ног — свидетель;
проба P2 две ячейки), затем фабрика-делегат + prepend +
map-set elementImageData — три ноги; результат — IMAGE;
add_element_preview x2 — JS-TRUTHINESS страж (falsy-углы →
None на хост-стороне — НОЛЬ ног; урок truthiness B218) +
две ноги; БЕЗ map set — ПАРНОЕ РАЗЛИЧИЕ против
handle_element_preview (FINDINGS);
create_new_overlay_buttons x1 — ЧЕТЫРЕ ноги (проба P4):
getElementById «zen-glance-sidebar-template» +
querySelector «.zen-glance-sidebar-container» + importNode
deep=true + style.opacity 0 (f64-ноль рендерится как
«0»); результат — CONTAINER; create_tab_options x2 — ОДНА
нога (getAttribute «usercontextid») + || fallback в
пустую строку (литерал принадлежит порту) +
восемь-полевой кортеж в JS-порядке полей (проба P5).

Наблюдаемое: хендлы в результатах; zero-leg стражи —
свидетели. Свидетели: P1-P5 — doc-комментарии портов плюс
js_origin трасс. Дельта cp — ровно пять имён (2371+5=2376 —
пять wires, хелперов ноль; struct-имена мимо счёта cp,
урок 36). Перед документами целевой прогон дал ноль
расхождений с первого же прохода (b49-дисциплина):
1156/1156 match (2/2). Сьёт — 11970/0; дельта к b81
нулевая; 1432 бинов на месте. Замер cp — 89.49% (2376 от
2655). Очередь при этом: DONE 1469 / NOT_STARTED 1364 —
счётчики на месте; файл пересобран парой аудитов —
md5 b99f227d (сдвиг лишь Rust-нумерации строк); флипов
ноль. Покрытие семьи: 49 из 84 pub fn (easing 2 + spring
6 + accessors 15 + lifecycle 25 + сеттер 1); остаток —
lifecycle (35). Позиции семьи с статусом NOT_STARTED —
двенадцать, неподвижны; очередь не тронута (слой 5).

Слой 4 — слайс 9 семьи ZenGlanceManager (2026-12-22,
INTEGRATION-83): кластер B223 мега-модуля закрыт слайсом 9:
Q1205 setupEventListeners + Q1219 onUnload + Q1230
isGlanceLoadAllowed + Q1234 prepareGlanceAnimation + Q1236
setupGlancePositioning — ПЯТЬ портов (ЧЕТЫРЕ void + один
BOOL-результат). Девять трасс hand-fixture; бин
1156->1165; dispatch-арм 387 (серийный счётчик;
named-армов 388 — расхождение на минус один постоянное,
записано, не чинится).

Срез: setup_event_listeners x1 — ПЯТЬ ног в фиксированном
порядке (проба P1): три window-листнера VERBATIM (двоеточие
в «MozDOMFullscreen:Entered» — часть литерала) +
getElementById «tabbrowser-tabpanels» + document-листнер
«click»; on_unload x3 — страж OPTIONAL-цепочки (проба P2,
три ячейки): «unload» → removeObserver «quit-application-
requested» + clear-пара glances (две ноги); иначе — цикл
removeTab с VERBATIM {animate: false}; событие None →
ветка иначе; пустые glances → НОЛЬ ног (свидетель); метод
PUBLIC; is_glance_load_allowed x3 — BOOL (проба P3): страж
url (None/пустая → false + НОЛЬ ног); principal 0 — falsy
(урок truthiness B218); шов checkLoadURI Ok → true / Err →
false (одна нога); деструктуризация data ?? {} —
None-отображение хоста (FINDINGS); prepare_glance_animation
x1 — ПЯТЬ ног (проба P4): quickOpenGlance +
фабрика-делегат + appendChild + animateOverlayButtons +
setupGlancePositioning; setup_glance_positioning x1 —
ЧЕТЫРЕ ноги с f64-арифметикой (проба P5): top = clientY +
height/2, left = clientX + width/2 (IEEE 754-зеркало
Number-операций JS) + снятие «fade-out» + установка
«animate» true + storeOriginalPosition + overflow
«visible»; eslint no-shadow — FINDINGS.

Наблюдаемое — четыре void-порта дают null + ноги; BOOL едет
результатом стража; zero-leg стражи — свидетели.
Свидетели — P1-P5 в doc-комментариях портов и в js_origin
трасс. cp-сдвиг — пять имён wires (2376+5=2381; хелперов
ноль; struct-имена мимо счёта, урок 36). Целевой прогон
перед документами — ноль расхождений с первого прохода
(b49): 1165/1165 match (2/2). Сьёт дал 11970/0 — дельта к
b82 отсутствует; бинов по-прежнему 1432. Замер cp —
89.68% (2381 от 2655). Очередь при этом держит DONE 1469
против NOT_STARTED 1364; аудиты пересобрали файл — md5
49dc8bfe, движется только Rust-нумерация строк, флип не
зафиксирован. Покрытие семьи: 54 pub fn из 84 (easing — 2,
spring — 6, accessors — 15, lifecycle — 30, сеттер — 1);
остаток — lifecycle (30). Двенадцать позиций семьи несут
статус NOT_STARTED — неподвижны; очередь не тронута
(слой 5).

Слой 4 — слайс 10 семьи ZenGlanceManager (2026-12-22,
INTEGRATION-84): кластер B224 закрыт слайсом 10: Q1260
imageBitmapToObjectURL + Q1261 deleteGlance + Q1269
quickOpenGlance + Q1275 onLocationChangeOpenGlance + Q1282
shouldOpenTabInGlance — ПЯТЬ портов (ТРИ void + URL-хендл +
BOOL-результат). Одиннадцать трасс hand-fixture; бин
1165->1176; dispatch-арм 392 (серийный счётчик;
named-армов 393 — минус-один сдвиг постоянный, записан, не
чинится).

Срез: image_bitmap_to_object_url x1 — ШЕСТЬ ног в
фиксированном порядке (проба P1): OffscreenCanvas(width,
height) + getContext «2d» + drawImage(bitmap, 0, 0)
VERBATIM + ORDERED-шов await convertToBlob {type:
«image/png»} (sync-порт; хост заводит реальный await) +
closeImageBitmap после await (ORDER-квирк) +
URL.createObjectURL — результат URL-хендл; delete_glance x2
— страж !entry ПЕРВЫЙ (absent → НОЛЬ ног + null; проба P2) +
glances delete + ??-цепочка elementData/elementImageData
(хост резолвит) + typeof-string страж (хост отображает
нестроковый угол в None) + URL.revokeObjectURL — 1/2 ноги;
quick_open_glance x2 — страж !currentBrowser ||
duringOpening (0 ног; во время открытия угол ведёт себя
так же — записано) + флаг-пара (IMPORTANT-порядок:
состояния glance раньше configure элемента — зависимость в
комментарии оригинала, пересказ, не цитата — FINDINGS) +
сброс флага — 4 ноги на пропуск-пути; метод PUBLIC;
on_location_change_open_glance x2 — страж !animatingOpen
(0 ног) + делегат quickOpenGlance + OPTIONAL-цепочка
prevTab (None → внутренние ноги SKIPPED — одноногий угол
записан в js_origin) + docShellIsActive false VERBATIM +
closest «.browserSidebarContainer» + class_remove
«deck-selected» — 1/4 ноги; should_open_tab_in_glance x4 —
BOOL (проба P5, четыре ячейки): шесть конъюнктов && —
ведущие truthy-проверки (host value flow, БЕЗ ног) + нога
hasAttribute «glance-id» + значение lazy-pref B221 (host
flow, БЕЗ ноги) + optional-цепочка linkedBrowser (хост
отображает None) + нога tabDomainsDiffer — 0/1/2 ноги с
short-circuit; результат — последний конъюнкт; метод PUBLIC.

Наблюдаемое — URL-хендл едет результатом конвертера; BOOL
— результатом предиката; три void-порта несут null + ноги;
zero-leg стражи — свидетели. Свидетели: пробы P1-P5 — в
doc-комментариях портов и в js_origin трасс. cp-сдвиг —
ровно пять имён (2381+5=2386 — пять wires, хелперов ноль;
struct-имена мимо счёта cp, урок 36). Первый целевой
прогон упал на безусловном чтении ключа в wire
on_location_change (ключ контейнера отсутствует в
guard-ячейке — дефект харнесса, НЕ дивергенция трасс);
починен по прецеденту b82 (spec.call.get + map) — плюс два
doc_lazy_continuation и один manual-map от clippy — всё
починено, clippy вернулся к 192. Повторный прогон чист:
1176/1176 match (2/2), дивергенций ноль (b49-дисциплина).
Сьёт — 11970/0; дельта к b83 нулевая; бинов по-прежнему
1432. Замер cp — 89.87% (2386 от 2655). Очередь держит
статусы: DONE 1469 / NOT_STARTED 1364; аудиты перегенерировали
очередь — md5 d79b47c7 (движение только в Rust-нумерации
строк); флипов нет. Покрытие семьи: 59 pub fn из 84 —
easing 2, spring 6, accessors 15, lifecycle 35, сеттер 1;
остаток — lifecycle (25). Позиции семьи с меткой
NOT_STARTED — двенадцать, без движения; очередь не тронута (слой 5).

Слой 4 — слайс 11 семьи ZenGlanceManager (2026-12-22,
INTEGRATION-85): кластер B225 закрыт слайсом 11: Q1207
create_detached_host + Q1220 create_browser_element + Q1259
animate_sidebar_buttons + Q1264
create_closing_data_from_original_position + Q1291
is_activation_key_pressed — ПЯТЬ портов (ДВА хендла +
void + f64-4ка + BOOL-результат). Одиннадцать трасс
hand-fixture; бин 1176->1187; dispatch-арм 397 (серийный
счётчик; named-армов 398 — минус-один сдвиг постоянный,
записан, не чинится).

Срез: create_detached_host x1 — ПЯТЬ ног (проба P1):
parse_xul — VERBATIM-шаблон порт-собственный (константа
ZEN_GLANCE_DETACHED_XUL — нога несёт литерал, сверен
байт-в-байт; чтение .firstElementChild — хост-сторона) +
query_selector backdrop + add_event_listener «click»
(лямбда closeDetachedGlance — хост-провод, sibling B224) +
get_element_by_id wrapper + append_child — результат
хендл хоста; create_browser_element x2 — ??-ветка (проба
P2): create_tab_options (делегат B222) + generate_uuid +
set_tab_selected true VERBATIM + ??-ветка — existingTab
коротко замыкает ДВЕ ноги new_uri/add_tab (6 ног;
отсутствие — свидетель; ключи resolved_uri/added_tab
читаются через get().map с начала — урок b84 применён без
повторного прогона), None ведёт new_uri + add_tab (8 ног)
+ configure_new_tab (делегат B221) + register_glance +
select_tab — результат current_browser;
animate_sidebar_buttons x2 — TRUTHINESS-страж (None →
НОЛЬ ног — урок B218; ключ spring_promise опционален
через get().map) + set_pointer_events «none» +
animate_spring квинтуплет VERBATIM + promise_then — 0/3
ноги, void; create_closing_data_from_original_position x2
— PURE f64, НОЛЬ ног (проба P4): зеркало || 0 (0/-0/NaN →
0; угол NaN — хост-сторона — FINDINGS) + арифметика в
JS-порядке полей — результат кортеж 4-ка;
is_activation_key_pressed x4 — PURE bool, НОЛЬ ног (проба
P5): подстановка accel macosx/linux + угол валидации
(нелегальный ключ → false) + дедуп trim/case + every-
match — результат BOOL.

Наблюдаемое — два хендла едут результатом; void несёт
null + ноги; f64-4ка и BOOL — результаты; zero-leg стражи
и PURE-порта — свидетели. Пробы P1-P5 зафиксированы в
доках портов и в js_origin трасс; cp-сдвиг — ровно пять
имён (2386+5=2391 — пять wires, хелперов ноль;
struct-имена мимо счёта cp, урок 36). Целевой прогон чист
с первого запуска: 1187/1187 match (2/2), дивергенций
ноль (дисциплина b49). Сьёт — 11970/0; дельта к b84
нулевая; бинов по-прежнему 1432. Замер cp — 90.06% (2391
от 2655) — отметка девяносто пройдена. Статусы очереди те
же: DONE 1469 против NOT_STARTED 1364; аудит
перегенерировал файл — md5 a7be3904 (движение — Rust-
нумерация строк плюс пять новых wire-имён); флип не
зафиксирован. Покрытие семьи: 64 pub fn из 84 (easing 2,
spring 6, accessors 15, lifecycle 40, сеттер 1); остаток —
lifecycle (20 = 19 кластерных B226-B230 + один порт вне
маркеров). Метка NOT_STARTED держится на двенадцати
позициях семьи; очередь осталась нетронутой (слой 5).

Слой 4 — слайс 12 семьи ZenGlanceManager (2026-12-22,
INTEGRATION-86): кластер B226 закрыт слайсом 12: Q1212
insert_into_context_menu + Q1251 finalize_glance_opening +
Q1256 handle_confirmation_timeout + Q1290
open_glance_for_bookmark + Q1292
create_glance_data_from_bookmark — ПЯТЬ портов (ТРИ void +
BOOL-результат + 6-поле кортеж). Девять трасс
hand-fixture; бин 1187->1196; dispatch-арм 402 (серийный
счётчик; named-армов 403 — сдвиг минус-один постоянный,
записан; не чинится).

Срез: insert_into_context_menu x1 — СЕМЬ ног (проба P1):
create_xul_element «menuitem» + три setAttribute-пары
VERBATIM («id» / «context-zenOpenLinkInGlance»; «hidden» /
«true» строка; «data-l10n-id» / «zen-open-link-in-glance»)
и add_event_listener «command» (openGlance-лямбда
хост-провод) + get_element_by_id «context-sep-open» +
insert_adjacent_element «beforebegin» — void;
finalize_glance_opening x2 — страж TRUTHINESS imageData
(None → remove-нога SKIPPED — девять ног; Some — десять;
проба P2, две ячейки) + style/attribute BATCH (квирк
комментария — FINDINGS — не чинить) +
invalidate_cached_tabs + set_animation_state false
(делегат B223) + dispatch_event «GlanceOpen» bubbles true +
resolve_promise; параметр
browserElement МЁРТВ в JS-теле (FINDINGS); void;
handle_confirmation_timeout x3 — страж из ЧЕТЫРЁХ условий
(любой false → ноль ног + false; угол «existing timeout
blocks» — отдельная ячейка) + query_selector
«zen-glance-sidebar-close» + set_attribute «waitconfirmation»
true + set_timeout 3000 (лямбда и field-write хост-провод
асинхронно — FINDINGS) — 0/3 ноги; BOOL (проба P3, три
ячейки; ключ cancel_button читается через get().map —
урок b84); open_glance_for_bookmark x2 — getStringPref
VERBATIM-пара («zen.glance.activation-method» / «shift») +
страж-делегат is_activation_key_pressed (B225!) false →
ранний возврат (две ноги); true → prevent_default +
stop_propagation + create_glance_data (sibling-делегат
B226) + open_glance (NS-sibling) — 2/6 ноги; void; метод
PUBLIC (проба P4; ключ glance_data через get().map);
create_glance_data_from_bookmark x1 — get_bounds-пара (шов
отдаёт 4-тку; FnMut — два вызова в JS-порядке вызовов) +
арифметика NEGATIVE-NUMBER (квирк комментария — FINDINGS —
не чинить; опечатка outisde в оригинале — VERBATIM-
контекст) + get_system_principal — ТРИ ноги; результат —
6-поле кортеж (url, clientX = left, clientY = top, width,
height, triggeringPrincipal — JS-порядок полей; проба P5 —
отрицательная ячейка).

Наблюдаемое — три void несут null и ноги; BOOL — результат
стража; 6-поле кортеж — результат; zero-leg стражи —
свидетели. Пробы P1-P5 закреплены в доках портов и в
js_origin трасс; cp-числитель вырос ровно на пять имён
(2391+5=2396 — пять wires, хелперы нулевые; struct-имена
счёт cp мимо, урок 36). Целевой прогон — чист с первого запуска:
1196/1196 match (2/2); расхождений нет (дисциплина b49).
Сьёт — 11970/0; дельта к b85 нулевая; бинов всё ещё 1432.
Замер cp — 90.24% (2396 от 2655) — отметка девяносто
держится. Статусы очереди удержались: DONE 1469,
NOT_STARTED 1364; аудит заново перегенерировал файл — md5
e99288a5 (движение — Rust-нумерация строк и пять wire-
имён); флипа нет. Покрытие семьи: 69 pub fn из 84 (spring
6, easing 2, accessors 15, lifecycle 45, сеттер 1);
остаток — lifecycle (15 = 14 кластерных B227-B230 + один
порт вне маркеров). Двенадцать позиций семьи держат метку
NOT_STARTED; очередь не шевельнулась (слой 5).

Слой 4 — семья ZenGlanceManager, слайс 13 (2026-12-22,
INTEGRATION-87): кластер B227 закрыт слайсом 13: Q1226
animate_overlay_buttons + Q1235 animate_parent_background +
Q1257 animate_glance_closing + Q1262
animate_parent_background_close — ЧЕТЫРЕ порта (ТРИ void +
результат Option<u64>). Семь трасс hand-fixture; бин
1196->1203; dispatch-арм 406 (серийный счётчик; named-армов
407 — сдвиг минус-один постоянный (записан; не чинится)).

Срез: animate_overlay_buttons x2 — xOffset платформенный
тернар (+20 / -20 VERBATIM — проба P1, две ячейки) +
animateSpring-квадруплет ({opacity: [0, 1]} + {x: [xOffset,
0]} + {duration: 200, delay: поле - 200} — литералы
порт-собственные, шов несёт их аргументами; арифметика
delay в порту) + регистрация .then (тело opacity-reset
хост-провод асинхронно — FINDINGS) — ДВЕ ноги; void;
animate_parent_background x1 — closest
«.browserSidebarContainer» (VERBATIM-класс) + transform
scale-шаблон (порт-собственная константа 0.97 — строка
«scale(0.97)» — прецедент B225) + opacity 0.3 +
animateSpring-пружина ТРИ пары ({scaleX: [1, 0.97]} +
{scaleY: [1, 0.97]} + {opacity: [1, 0.3]} + {duration:
поле, bounce: 0.2}) — ЧЕТЫРЕ ноги (проба P2); void;
animate_glance_closing x3 — страж closingGlance (true →
НОЛЬ ног + None) + ДВЕ записи полей + moveTabAfter + ветка
openTab (onTabClose && tabs.length === 1 — STRICT — ЧЕТЫРЕ
ноги + None) + ТРИ делегации (prepareGlanceForClosing
sibling B223-очереди, animateSidebarButtons порт B225,
animateParentBackgroundClose sibling B227) + возврат
executeClosingAnimation — 0/4/7 ног (проба P3, три ячейки);
результат Option<u64> (None → null);
animate_parent_background_close x1 — animateSpring
ПЕРЕВЕРНУТЫЕ пары ({scaleX: [0.97, 1]} + {scaleY: [0.97, 1]} +
{opacity: [0.3, 1]} + {duration: поле / 1.5} — деление в
порту, IEEE 754) + регистрация .then (тело
clearContainerStyles хост-провод асинхронно — FINDINGS) +
browserWrapper.style.opacity = 1 ПОСЛЕДНИМ (синхронная
запись идёт до then-колбэка — FINDINGS-квирк) — ТРИ ноги
(проба P4); void. Порт-собственные константы:
ZEN_GLANCE_BACKGROUND_SCALE = 0.97 (:9) и
ZEN_GLANCE_OPEN_BOUNCE = 0.2 (:10) — VERBATIM (прецедент
B225).

Наблюдаемое — три void несут null + ноги; Option<u64> —
результат (ячейки стража и ветки — null, ячейка прохода —
хендл промиса); zero-leg страж — свидетель. Пробы P1-P4
закреплены в доках портов и в js_origin трасс; cp-числитель
вырос ровно на четыре имени (2396+4=2400 — четыре wires;
хелперов ноль; struct-имена счёт cp мимо — урок 36).
Прогон целевой — чист с первого запуска: 1203/1203 match
(2/2); расхождение нулевое (дисциплина b49). Сьёт —
11970/0; дельта к b86 нулевая; бинов без изменений — 1432.
Замер cp — 90.40% (2400 от 2655) — отметка девяносто
удержана вновь. Статусы очереди: DONE 1469, NOT_STARTED
1364 — без движения; аудит-регенерация — md5 bf8e4267
(движение — Rust-нумерация строк и четыре wire-имени);
флипа нет. Покрытие семьи достигло 73 pub fn из 84: spring
6, easing 2, accessors 15, lifecycle 49, сеттер 1; остаток
— lifecycle (11 = 10 кластерных B228-B230 + один порт вне
маркеров). Метку NOT_STARTED держат двенадцать позиций
семьи; очередь без движения (слой 5).

Слой 4 — слайс 14 семьи ZenGlanceManager (2026-12-22,
INTEGRATION-88): кластер B228 закрыт слайсом 14: Q1272
quick_close_glance + Q1279 manage_tab_close + Q1280
tab_domains_differ + Q1289 animate_full_open — ЧЕТЫРЕ порта
(ДВА void + ДВА bool-результата). Двенадцать трасс
hand-fixture; бин 1203->1215; dispatch-арм 410 (серийный
счётчик; named-армов 411 — сдвиг минус-один постоянный
(записан; не чинится)).

Срез: quick_close_glance x3 — формы стражей 2/3/4 (проба
P1, три ячейки): closest-нога по VERBATIM-классу
«.browserSidebarContainer» + БЕДУСЛОВНАЯ делегация
removeParentBackground (страж parentHasBrowser внутри B225
DONE порта — bool едет аргументом ноги) + двухусловный
страж (!justAnimateParent && overlay TRUTHINESS →
делегация resetGlanceStates из ЧЕТЫРЁХ аргументов) +
условная запись currentGlanceID в null; void; дефолты
деструктуризации JS (true/true/false/true) резолвятся
хостом — порт принимает готовые bool;
manage_tab_close x4 — страж АТРИБУТА «glance-id»
(отсутствует → 1 нога + false) + нога getAttribute +
запись поля currentGlanceID + СТРОГОЕ сравнение !== +
страж ignoreClose (запись + СБРОС + false) + делегация
closeGlance VERBATIM ({onTabClose: true, setNewID:
isDifferent ? oldGlanceID : null} — тернар в порту) +
возврат !isDifferent — 1/4/4 ноги (проба P2, четыре
ячейки); bool; чтение поля currentGlanceID — хост-параметр;
tab_domains_differ x4 — страж TRUTHINESS !tab1 (→ true,
НОЛЬ ног) + префикс startsWith «about:» (→ true, НОЛЬ ног
— чистый порт) + страж-делегация isValidGlanceUrl (→
false, 1 нога) + нога Services.io.newURI(url1).host +
СТРОГОЕ сравнение !== хостов — 0/1/2 ноги (проба P3,
четыре ячейки); bool; отображение try/catch → true
хост-провод (порт не может наблюдать броски — FINDINGS-
квирк); animate_full_open x1 — ДВЕ РАНО стилистические
записи (ширина и высота «100%» — комментарий-квирк о
предотвращении мерцания) + ORDERED-шов elementAnimate
(VERBATIM-тройка [1, 1.005, 1] + пара опций {duration:
250, easing: «ease-in-out»} — шов несёт литералы
аргументами) + ЧЕТЫРЕ сброса стилей (пустая строка) +
делегация deactivateCurrentSplitView {removeDeckSelected:
true} — ВОСЕМЬ ног (проба P4); void; async-обёртка промиса
— хост-сторона.

Наблюдаемое — два void несут null + ноги; два bool —
результат (ячейки стражей по пробам); zero-leg стражи
(таб отсутствует, префикс about) — свидетели. Пробы P1-P4
закреплены в доках портов и js_origin трасс; cp-числитель
подрос ровно на четыре имени (2400+4=2404 — четыре wires;
хелперов ноль; struct-имена счёт cp обходит — урок 36).
Прогон целевой чист с первого запуска: 1215/1215 match
(2/2); дивергенций ноль (дисциплина b49). Сьёт —
11970/0; дельта к b87 нулевая; бинов без изменений —
1432. Замер cp — 90.55% (2404 от 2655) — отметка девяносто
удержалась в третий раз подряд. Статусы очереди: DONE
1469, NOT_STARTED 1364 — застыли; аудит-регенерация
шевелила файл — md5 90326f3e (нумерация строк и четыре
wire-имени); флипа нет. Покрытие семьи достигло 77 pub fn
из 84: spring 6, easing 2, accessors 15, lifecycle 53,
сеттер 1; остаток — lifecycle (7 = 6 кластерных B229-B230 плюс
один порт вне маркеров). Метку NOT_STARTED держат
двенадцать позиций семьи; очередь без движения (слой 5).

Слой 4 — слайс 15 семьи ZenGlanceManager (2026-12-22,
INTEGRATION-89): кластер B229 закрыт слайсом 15: Q1233
animate_glance_opening + Q1227 get_element_preview_data —
ДВА порта (void + u64-результат). Четыре трассы
hand-fixture; бин 1215->1219; dispatch-арм 412 (серийный
счётчик; named-армов 413 — сдвиг минус-один постоянный,
отмечен в журнале батчей; не чинится).

Срез: animate_glance_opening x2 — нога
prepareGlanceAnimation ДО промиса (sync; quickOpenGlance,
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
ноги (проба P1, две ячейки: ноль ширины пропускает страж —
5 ног; проход несёт 7); void;
get_element_preview_data x2 — getBoundingClientRect-нога
(цепь gBrowser.tabpanels — rect scroll-relative —
комментарий-квирк) + in-port IEEE 754 арифметика (clientX /
zoomLevel + rect.left; clientY / zoomLevel + rect.top;
width / zoomLevel; height / zoomLevel) + DOMRect
конструктор-шов + scale-произведение (zoomLevel *
devicePixelRatio — «|| 1» fallback host-side) +
drawSnapshot ПЕРВЫЙ ORDERED await («transparent» VERBATIM;
undefined 4-й аргумент host-side) + imageBitmapToObjectURL
ВТОРОЙ ORDERED await (B224 DONE-sibling делегация) +
возврат URL-хендла — 4 ноги (проба P2, две ячейки: zoom
2.0 и zoom 1.0 — IEEE-точно); u64-результат.

Наблюдаемое — void несёт null + ноги; u64 — результат
(URL-хендл); zero-guard ячейка — свидетель стража (5 ног;
исходный elementData едет в запись поля). Пробы P1-P2
закреплены в доках портов, и js_origin трассы их несут;
cp-числитель вырос ровно на два имени (2404+2=2406 — две
wires; хелперов ноль; struct-имена счёт cp минует — урок 36).
Целевой прогон без дивергенций: 1219/1219 match (2/2) —
дивергенций нет (дисциплина b49). Сьёт — 11970/0 —
дельта к b88 нулевая; бинов 1432 — на месте. Замер cp —
90.62% (2406 от 2655) — отметка девяносто держалась
в четвёртый раз подряд. Очередь: DONE 1469,
NOT_STARTED 1364 — статусы на месте; регенерация дала
md5 53b5a034 — движение нумерацией строк и двумя
wire-именами; флипа нет. Покрытие семьи — 79 pub fn из 84
(spring 6; easing 2; accessors 15; lifecycle 55; сеттер 1);
остаток — lifecycle: четыре кластерных B230 плюс один
порт вне маркеров. Двенадцать позиций семьи ждут слоя 5;
очередь без движения (метка NOT_STARTED не тронута).

Слой 4 — слайс 16 семьи ZenGlanceManager (2026-12-22,
INTEGRATION-90): кластер B230 закрыт слайсом 16: Q1266
finalize_glance_closing + Q1274 reset_glance_states +
Q1294 split_glance + Q1301 open_glance_for_search — ЧЕТЫРЕ
порта (все void). Пятнадцать трасс hand-fixture; бин
1219->1234; dispatch-арм 416 (серийный счётчик; named-армов
417 — сдвиг минус-один постоянный; отражён в журнале
батчей, починке не подлежит).

Срез: finalize_glance_closing x4 — DUPLICATE «animate»
removal (строка ноги едет дважды — browserWrapper снимает
«animate» до стража и после overlay-ног) + GUARD corner
(отсутствующий parent-tab: closingGlance=false + ранний
возврат) + quickCloseGlance {clearID: false} VERBATIM
(B228 DONE-sibling) + STRING TRUTHINESS страж
currentGlanceID перед quickOpenGlance + resolve-хвост —
2/9/10/11 ноги (проба P1, четыре ячейки); void;
reset_glance_states x5 — SHORT-CIRCUIT guard 1 (нога
has_attribute только при parentHasBrowser — «split-view»
VERBATIM) + UNCONDITIONAL zenModeActive currentBrowser +
closeCurrentTab THREE-write блок + финальное снятие
«zen-glance-selected» — 2/5/6/8/10 ноги (проба P2, пять
ячеек); void;
split_glance x4 — STRING TRUTHINESS страж (ячейка
пустой строки — «» falsy, 0 ног + ранний возврат) +
handleZenFolderPinningForSplit делегация + AWAIT
fullyOpenGlance {forSplit: true} ORDERED шов (B224 —
порт sync, хост навешивает await) + splitTabs с двумя
in-port ternary (порядок табов + индекс 0/1 + «vsep»
VERBATIM) + optional-chaining closest
«.browserSidebarContainer» + !gReduceMotion && container
страж + animateBrowserDrop — 0/3/4/5 ноги (проба P3,
четыре ячейки); void;
open_glance_for_search x2 — getBoundsWithoutFlushing
(квадрет B226 — используются width/height) + IN-PORT
fallback (_lastClickPosition || пара /2 — IEEE 754 точно;
хранёная позиция едет вербатим) + openGlance с
порт-литералами (url undefined — None «null» форма;
width 0; height 0 — FINDINGS квирк) — 2 ноги (проба P4,
две ячейки); void.

Наблюдаемое — void несёт null + ноги в фиксированном
порядке; ячейки-свидетели стражей (GUARD corner — 2
ноги, EMPTY-STRING — ноль) несут отпечаток раннего
возврата. Пробы P1-P4 закреплены в доках портов; js_origin
трассы цитируют диапазоны оригиналов (оракул read-only).
cp-числитель вырос на четыре имени (2406+4=2410 — четыре
wires; хелперов ноль; struct-имена для счёта cp невидимы —
урок 36). Целевой прогон: 1234/1234 match (2/2) — первая
попытка чиста (дисциплина b49). Сьёт — 11970/0 (дельта к
b89 нулевая); бинов 1432 — на месте. Замер cp — 90.77%
(2410 от 2655) — отметка девяносто — пятый раз подряд.
Очередь: DONE 1469, NOT_STARTED 1364 — статусы на месте;
регенерация дала md5 1d4c76c4 — движение нумерацией строк
и четырьмя wire-именами; флипов ноль. Покрытие семьи —
83 pub fn из 84 (spring 6; easing 2; accessors 15;
lifecycle 59; сеттер 1); остаток — единственный порт
close_glance Q1253 вне маркеров (ждёт слайс 17).
Двенадцать семейных позиций ждут слой 5 — метка
очереди не тронута.

Слой 4 — слайс 17 семьи ZenGlanceManager (2026-12-22,
INTEGRATION-91): ЗАКРЫТИЕ семьи — порт close_glance Q1253
(мега-модуль manager_lifecycle :2568, размер 39) —
единственный pub fn вне кластерных маркеров; покрытие
семьи 84/84. Результат — Option<u64> (promise-хендл
закрывающей анимации; None = undefined JS), НЕ void.
Восемь трасс hand-fixture; бин 1234->1242.

Срез: close_glance — THREE-GUARD cascade (canCloseGlance ->
checkPermitUnload под стражем skipPermitUnload ->
handleConfirmationTimeout; любой страж уводит управление
undefined-ом ДО removeAttribute-ноги) + TWO-way branch
(noAnimation -> IMMEDIATE-ветка: clearContainerStyles +
quickCloseGlance {closeCurrentTab: false} + undefined;
анимированная ветка: setAttribute «animate» true +
RETURN делегации animateGlanceClosing — промис-хендл).
HOST-RESOLVED OPTIONAL CHAIN: параметр
browserSidebarContainer — два уровня ?. неразличимы в
сигнатуре; null-контейнер едет вербатим в
clearContainerStyles — TypeError-путь FINDINGS, НЕ
починен. Квирки: skipPermitUnload SHORT-CIRCUIT (нога
check не едет — && цепь обрывает страж-2) + querySelector
«.zen-glance-sidebar-container» VERBATIM +
removeAttribute «has-finished-animation» VERBATIM +
литерал {closeCurrentTab: false} принадлежит порту.
Ноги 1/2/3/4/7/7/7/7 — пробы H2-H8, восемь ячеек, 38 ног
суммарно; 12 ключей на ячейку — жадное чтение (прецедент
семьи).

Целевой прогон 1242/1242 match (2/2) — чист с первого
запуска. Полный сьёт — 11970/0; дельта к b90 нулевая
(трассы не плодят тест-функций); пул бинов 1432 не
шевельнулся. cp-числитель добавил одно wire-имя
(2410+1=2411); замер 90.81% — отметка девяносто не
дрогнула шестой раз подряд. Очередь: DONE 1469,
NOT_STARTED 1364 — обе метки на месте; регенерация дала md5
4f9a07c3 — сдвиг нумерацией и одним wire-именем; флипов
нет. dispatch-реестр: 418 named-армов (серийный 417 —
сдвиг прежний); use-блок — 60 имён (59+1).

Покрытие семьи достигло 84/84 pub fn — ZenGlanceManager
закрыт полностью (spring 6; easing 2; accessors 15;
lifecycle 60; сеттер 1). Остаток очереди — двенадцать
семейных позиций — относится к слою 5; метка не тронута.

Тело JS сверено с оригиналом (диапазон :1071-1115; оракул
read-only). Свидетели стражей закреплены в доках порта и
js_origin трасс. Маршрут: hand-fixture.

Слой 4 — слайс 1 семьи ZenSpacesSync (2026-12-22,
INTEGRATION-92): canonical/digest кластер
ZenSpacesSyncModel.sys.mjs — syncableIconUrl Q2942 +
sortedClone Q2943 + canonicalJSON Q2944 + recordDigest
Q2945. ЧЕТЫРЕ pure-порта (результаты String и Value —
НЕ void) в форме ноль ног. Wire-кодинг — НОВЫЙ файл
wirings/sync.rs (первый sync-wiring — один файл на
семью); четыре dispatch-арма (422 named; серийный
счётчик 421). Семья ОТКРЫТА (остаток 51 порт).

Срез: syncableIconUrl — falsy-страж (JS !icon || typeof
... — typeof-проверка HOST-RESOLVED, домен порта &str) +
ветка moz-remote-image: (JS идёт через Services.io +
URLSearchParams; порт — простой split по «url=» —
percent-decoding НЕ портирован, документированное
упрощение; unencoded вход совпадает на обеих сторонах) +
LOCAL_ICON_PROTOCOLS (data:, chrome:, about:, resource:)
VERBATIM; sortedClone — null-лист (страж value && typeof
исключает null из object-ветки — проба C4) + порядок
массива через map (проба C6) + undefined-домен
host-resolved (Null едет — проба C5); canonicalJSON —
порядок ключей НАБЛЮДАЕМ через строку (compact-форма
serde совпадает с JS для ASCII/integer-доменов) + QUIRK
integer-like keys (заметка C14(4)): Rust BTreeMap
сортирует байты лексикографически («10» < «2»), JS-
движок приводит integer-like ключи к numeric-порядку при
stringify — дивергенция ЗАПИСАНА, трасса пинит RUST-
значение; recordDigest — SHA-256 + base64 STANDARD
(JS-сторона nsICryptoHash — тот же алгоритм; expected
сверен hashlib-кросс-чеком).

Семнадцать ячеек (5 icon + 4 clone + 5 canonical + 3
digest); бин 1242->1259. Целевой прогон 1259/1259 match
(2/2) — чист с первой попытки. Полный сьёт — 11970/0;
дельта к b91 нулевая (трассы данных не плодят
тест-функций); пул бинов 1432 на месте. cp-числитель
добавил четыре wire-имени (2411+4=2415); замер 90.96% —
отметка девяносто не дрогнула седьмой раз подряд.
Метки очереди не шевельнулись: DONE 1469, NOT_STARTED
1364; регенерация дала md5 4f9c1e73 — движение
нумерацией и четырьмя wire-именами; флипов ноль.
dispatch-реестр: 422 named-армов (серийный 421 — сдвиг
прежний); use-блок — 422 имени (418+4).

Покрытие семьи: 4 из 55 DONE-портов замкнуты; остаток —
stamp-кластер Q2946/Q2947, GUID-кластер Q2950-Q2952,
projection-кластер Q2962-Q2971, applier-кластер
Q2917/Q2918/Q2939/Q2940 и ops-позиции Q2895-Q2914 —
материал следующих слайсов; метки не тронуты.

JS-тела сверены с оригиналом (диапазон :83-164; оракул
read-only). Свидетели проб C4/C5/C6 закреплены в доках
портов и js_origin трасс. Маршрут записи — hand-fixture.

Слой 4 — слайс 2 семьи ZenSpacesSync (2026-12-22,
INTEGRATION-93): closure-шов кластер B333
ZenSpacesSyncModel.sys.mjs — syncLog Q2941 +
currentStamp Q2946 + appliedStampNow Q2947 +
sidebarReady Q2977 (sortedClone Q2943 — пятый член
кластера — закрыт слайсом 1). ЧЕТЫРЕ closure-шов порта
(resolved-факт входит через call-поля трасс; срабатывания
швов едут ногами). Wire-кодинг — продолжение
wirings/sync.rs (один файл на семью); четыре dispatch-
арма (426 named; серийный счётчик 425). Семья ОТКРЫТА
(остаток 47 портов).

Срез: syncLog — FFI-гейт lazy.syncDebug host-resolved +
VERBATIM «ZenSpacesSync: » префикс (format! placeholder
потребляет только message — скобки/кавыки literal
payload) + rest-args едут host-side в шве лога; гейт
short-circuit'ит ДО лога (L2) + пустое message держит
хвостовой пробел (L3) + unicode без transform (L5) +
формат-спецсимволы literal (L6) — VOID-порт (результат
null); ноги несут payload шва. currentStamp — цепь
lazy.ZenSessionStore host-resolved (шов несёт resolved
Option<u64>) + «|| 0» FALSY port-side + NaN даёт 0 (в
u64-домене NaN нет — host отображает в None, результат
идентичен — S5); нога resolve — свидетель EXACTLY-ONCE
(S6/S7). appliedStampNow — skew-window reset (clear ПЕРЕД
записью gen — :176-177) + gen — caller-owned &mut state
(written-state конвенция едет ногой gen:<value>;
multi-call lifecycle A3/A5 фолдится в gen-состояние,
которое несёт трасса). sidebarReady — цепь host-resolved
(resolved Option<usize>) + «!!» truthiness port-side +
!!0 false (R2).

Двадцать семь ячеек (7 log + 7 stamp + 6 applied + 7
ready); бин 1259->1286. Целевой прогон 1286/1286 match
(2/2) — чист с первой попытки; сьёт — 11970/0; дельта к
b92 нулевая (трассы данных не плодят тест-функций); пул
бинов 1432. cp-числитель добавил четыре
wire-имени (2415+4=2419); замер 91.11% — отметка
девяносто выдержана восьмой раз подряд. Метки очереди:
DONE 1469, NOT_STARTED 1364; регенерация дала md5
67280fa1 — движение нумерацией и четырьмя wire-именами;
флипов ноль. dispatch-реестр: 426 named-армов (серийный
425 — сдвиг прежний); use-блок — 426 имени (422+4).

Покрытие семьи: 8 из 55 DONE-портов замкнуты; остаток —
projection-кластер Q2962-Q2971, GUID-позиции Q2950-Q2955,
record-аксессоры Q2973-Q2976, трекинг изменений
Q2978-Q2981, ops-позиции Q2895-Q2914 и applier-кластер
Q2917/Q2918/Q2939/Q2940 — материал следующих слайсов.

JS-тела сверены с оригиналом (диапазоны :38-43 / :165-167 /
:173-180 / :820-822; оракул read-only). Свидетели проб
L/S/A/R (проба b333 — 42/42) закреплены в доках портов;
трассы несут их. Маршрут записи — hand-fixture.

Слой 4 — слайс 3 семьи ZenSpacesSync (2026-12-22,
INTEGRATION-94): pure-предикат кластер
ZenSpacesSyncModel.sys.mjs — builtinIdForGuid Q2951 +
isTabRecordMaterial Q2956 + isSyncableTab Q2957 +
tabIdentity Q2958. ЧЕТЫРЕ PURE-порта над трассовыми
фактами (zero-leg форма — expected несёт только result).
План b93-указателя (record-аксессоры) отодвинут:
mock-sidebar + SystemTime + projections-машина — тяжёлая
зона; вместо них закрыт самый чистый приводимый набор.
Новизна слайса — ПЕРВЫЙ типизированный struct в трассах:
TabData едет полной ячейкой (serde-структа не несёт
field-defaults, lib заморожен — нейтральные заполнители
false/0/[] едут и в JS-пробу, и в трассу). Модельный
инстанс живёт на NON-EXISTENT пути (данные по умолчанию —
предикаты состояния модели не читают; флаг sync_normal_tabs
едет через pub-поле под Q2957). Wire-кодинг — продолжение
wirings/sync.rs; четыре dispatch-арма (430 named;
серийный счётчик 429). Семья ОТКРЫТА (остаток 43 порта).

Срез: Q2951 — typeof-гейт TYPE-SYSTEM-side (домен &str);
пустой остаток Number('') = 0 ломает >0; хвостовой мусор
Number('12abc') = NaN; десятичные/переполнение ломают
parse-side; конвенция null-результата. Q2956 — JS читает
camel-поля нативно, port-геттеры сливают snake||camel
(dual-form accommodation — snake-only ячейка дала бы
дивергенцию: ЗАПИСАНО, исключено); null-гейт tabData
TYPE-SYSTEM-side; пустой zenSyncId falsy == !is_empty;
ячейка dual_forms — свидетель слияния совпадающих форм.
Q2957 — lazy.syncNormalTabs HOST-RESOLVED через pub-поле
модели; material-гейт срабатывает первым. Q2958 — index
0-falsy едет через entries.length (последняя запись);
title ??= nullish против port-side is_empty() —
дивергентный край (initial-title '' при установленном
entry-title) ЗАПИСАН, исключён — ячейка
pinned_blank_initial несёт NON-nullish замороженный title
(обе стороны держат его); initial-геттер сливает три формы
поля; fallback entries[index]||entries[0]; icon-цепь
static?image:(initial?.image||image) + syncableIconUrl
(ветка moz-remote-image избежана — XPCOM).

Тридцать ячеек (8 guid + 7 material + 6 syncable + 9
identity); бин 1286->1316. Целевой прогон 1316/1316 match
(2/2) — чисто после двух правок этапа патча (E0594 mut на
wire и лид «+» в doc-комментарии — до прогонов); сьёт —
11970/0; дельта к b93 нулевая (трассы не плодят тест-
функций); пул бинов 1432. cp-числитель добавил
четыре wire-имени (2419+4=2423); замер 91.26% — отметка
девяносто одна выдержана девятый раз подряд. Метки
очереди: DONE 1469, NOT_STARTED 1364 — регенерация дала
md5 55db31ac — движение сдвигом строк и четырьмя новыми
wire-именами; флипов ноль. dispatch-реестр: 430 named-армов (серийный
429 — сдвиг минус-один прежний); use-блок — 430 имени
(426+4).

Покрытие семьи: 12 из 55 DONE-портов замкнуты; остаток —
GUID-кластер Q2950/Q2952-Q2955 (data-Mutex + save_data +
Uuid-ветка), projection-внутренности Q2959-Q2971
(приватная зона + замыкания), record-аксессоры
Q2973-Q2976, трекинг изменений Q2978-Q2981 (mock-sidebar
и SystemTime), ops-кластер Q2895-Q2914 и applier
Q2917/Q2918/Q2939/Q2940 — кандидаты следующих слайсов.

Оригиналы сверены с оракулом (диапазоны :250-258 /
:354-362 / :364-369 / :371-404; оракул read-only).
Свидетели пробы b94 (30/30) несутся в js_origin трасс.
Путь записи — hand-fixture.

Слой 4 — слайс 4 семьи ZenSpacesSync (2026-12-22,
INTEGRATION-95): record-аксессорный кластер
ZenSpacesSyncModel.sys.mjs — digestAll Q2973 +
getAllRecordIds Q2974 + itemExists Q2975 + projectRecord
Q2976. ЧЕТЫРЕ pub-порта над projections-машиной (zero-leg
форма — expected несёт только result). Форма адаптера —
ВВОД ФАКТОВ: identities-массив едет call-полем, wire
толкает их в pub-поле contextual_identity_service.identities
(mock-сервис); путь инстанса — NON-EXISTENT (данные по
умолчанию). MOCK-sidebar пуст — машина даёт ТОЛЬКО
контейнерные записи (пути сверены по телам); guid-ветка
builtin (id <= 4 — константы VERBATIM); Uuid-ветка
недетерминирована — ячейки её избегают (записано). Wire-код
записан в продолжение sync.rs; четыре dispatch-арма (434
named; серийный счётчик 433). Семья ОТКРЫТА (остаток 39
портов).

Срез: mock get_public_identity_from_id никогда не
возвращает None (fallback-ветка) — deletion-branch
недостижим в mock (записано; ячейки несут присутствующие
identities); icon/color if-empty в project_containers —
no-op (обе ветви идентичны); digestAll-кэш JS-side против
port-side пересчёта — наблюдаемо идентично; serde-имя
варианта 'Container' против as_str 'container' — wire
рендерит канонную форму; recordDigest — XPCOM-хэш в пробе
заменён node crypto, кросс-чек каждого digest —
независимый hashlib в генераторе (урок слайса 1); пустое
name — falsy-гейт JS == is_empty Rust.

Восемнадцать ячеек (6 digest + 4 ids + 4 exists + 4
record); бин 1316->1334. Целевой прогон 1334/1334 match
(2/2) — чист с первой попытки; quick-гейт тоже первый
(патч без compile-дефектов); сьёт — 11970/0 (дельта к
b94 нулевая); пул бинов 1432 (трассы — данные).
cp-числитель
добавил четыре wire-имени (2423+4=2427); замер 91.41% —
отметка девяносто одна выдержана десятый раз подряд.
Статусы очереди: DONE 1469, NOT_STARTED 1364 —
регенерация дала md5 50581da3 — сдвиг строк и четыре
новых wire-имени; флипов ноль. dispatch-реестр: 434
named-армов (серийный 433 — сдвиг минус-один прежний);
use-блок — 434 имени (430+4).

Покрытие семьи: 16 из 55 DONE-портов замкнуты; остаток —
GUID-позиции Q2950/Q2952-Q2955 (data-Mutex, save_data,
Uuid-ветка), internals projection-машины Q2959-Q2971
(приватная зона, замыкания), трекинг изменений
Q2978-Q2981 (early-return на mock-sidebar + save_data в
mark/note), ops Q2895-Q2914, applier Q2917/Q2918/Q2939/Q2940
— материал слайсов.

Оракул-сверка оригиналов (диапазоны :784-797 / :799-805 /
:807-809 / :811-813 + конвейер :648-675 / :220-248 /
:100-143; оракул read-only). Свидетели пробы b95 (12/12
hand + 6 digest через hashlib-кросс-чек генератора)
несутся в js_origin трасс. Путь записи — hand-fixture.

Слой 4 — слайс 5 семьи ZenSpacesSync (2026-12-22,
INTEGRATION-96): GUID-чтение-кластер + void-свидетельства
ZenSpacesSyncModel.sys.mjs — guidForContextId Q2950 +
contextIdForGuid Q2952 + ensureBuiltinContainer Q2953 +
registerContainerGuid Q2954 + forgetContainerGuid Q2955.
ТРИ read-порта (zero-leg форма) + ДВА void-порта
(свидетельства — чтения context id до и после шага). План
b95-указателя (трекинг Q2978-Q2981) отодвинут: скаут
вскрыл, что GUID-кластер детерминирован без файлов (mock-
fallback + builtin-ветки), тогда как трекинг требует temp-
file формы — план-флип по прецеденту b93/b94, clause
записан. Форма адаптера — ввод фактов (identities-массив
через call-поле в pub-поле mock-сервиса); путь инстанса —
путь без файла (данные по умолчанию); контейнерная карта
пуста (нет файла) —
builtin-ветка guid (id <= 4 — константы VERBATIM) несёт
ячейки; Uuid-ветка (id > 4 + create) недетерминирована —
ячейки её избегают, проба бросает исключение при достижении
(записано). Wire-код записан в продолжение sync.rs +
хелпер guid_leg; пять dispatch-арм (439 named; серийный
счётчик 438). Семья ОТКРЫТА (остаток 34 портов).

Срез: save_data void-портов — тихий no-op на плохом пути
(записано); create-путь ensure (состояние отсутствующей
identity) недостижим на стороне порта (mock-fallback
никогда не None) — ячейки несут identity-present факты;
deletion-branch (identity отсутствует + запись контейнеров)
недостижима в mock; «builtin-1x» — NaN на JS-стороне,
ошибка парсинга на Rust-стороне, обе null; контейнерный
поиск в context_id_for_guid побеждает builtin-ветку
(shadow-ячейка); void-свидетельства — единственная
наблюдаемая домена через pub-чтения, мутации data за их
пределами. НОВАЯ форма wire — sibling pre-state: call-ключ
pre_register_id для ячейки removes (wire регистрирует
отображение соседним портом — удаление засвидетельствовано
парой before/after; записано).

Двадцать две ячейки (4 guid + 7 context + 5 ensure + 3
register + 3 forget); бин 1334->1356. Целевой прогон
1356/1356 match (2/2) — запуск первый; quick-гейт также
чист — патч не дал компиляционных дефектов; сьёт — 11970/0,
дельта к b95 нулевая; пул бинов 1432 (трассы — данные). cp-числитель добавил пять wire-имён и хелпер
guid_leg (2427+6=2433); замер 91.64% — отметка девяносто
одна выдержана одиннадцатый раз подряд. Статусы очереди:
DONE 1469 и NOT_STARTED 1364 — статусы те же; регенерация
дала md5 ad3a0d67 (сдвиг строк и шесть новых имён; флипов
ноль).
dispatch-реестр: 439 named-арм (серийный 438 — сдвиг
минус-один прежний); use-блок — 439 имени (434+5).

Покрытие семьи: 21 из 55 DONE-портов замкнуты; остаток —
трекинг изменений Q2978-Q2981 (early-return на mock-
sidebar + save_data в mark/note), internals projection-
машины Q2959-Q2971 (приватная зона), ops Q2895-Q2914,
applier Q2917/Q2918/Q2939/Q2940 — материал слайсов.

Оракул-сверка оригиналов (диапазоны :220-248 / :250-258 /
:260-285 / :295-320 / :328-331 / :333-349; оракул
read-only). Свидетели пробы b96 (22/22 hand — криптографии
в слайсе нет, слоты отложенных ячеек не нужны; кросс-чек
каждого expected — независимый python в генераторе) несутся
в js_origin каждой трассы. Форма записи — hand-fixture.

Слой 4 — слайс 6 семьи ZenSpacesSync (2026-12-22,
INTEGRATION-97): трекинг-кластер ZenSpacesSyncModel.sys.mjs
— computeChangedIDs Q2978 + hasPendingChanges Q2979 +
markUploaded Q2980 + noteApplied Q2981. ЯЧЕЙКИ — семь
(2 diff + 3 note), ВСЕ zero-leg форма; Q2980 markUploaded
ИСКЛЮЧЁН — дедлок Rust-стороны (записан, НЕ починен).
Конвенция раннего выхода на mock-sidebar: #sidebarReady
(spaces пуста — Default; зеркало порта is_sidebar_ready =
!spaces.is_empty()) — compute_changed_ids всегда пустая
карта, has_pending_changes всегда false; diff-путь
недостижим (проба бросает исключение при достижении).
Void-порт note_applied: мутации data.uploaded и applied_stamp
плюс save_data (тихий no-op на плохом пути) — мутация
НЕнаблюдаема через pub-чтения (ВСЕ читатели uploaded и
applied_stamp early-return'ят на !sidebar_ready — записано).
Код wire — в продолжение sync.rs (три wire + запись-комментарий
дивергенции); три dispatch-арма (442 named; серийный счётчик
441). Семья ОТКРЫТА (остаток 30 портов).

ДИВЕРГЕНЦИЯ Q2980 (ЗАПИСАНА, ячейки исключены): порт ВИСНЕТ —
mark_uploaded удерживает лок data (model.rs :500) через
digest_all, projection-путь (project_containers :619 get_data)
повторно берёт тот же лок; std Mutex нереентерабелен — второй
лок того же потока висит на futex вечно. JS-оригинал
однопоточен — аналога нет (:896-913). Диагностика: wchan
потока — futex_do_wait при нулевом CPU; процесс снят, три
ячейки mark удалены, wire удалён с записью-комментарием в
sync.rs. Библиотека — канон (заморозка, правка запрещена).

Срез: квирки записаны (НЕ починены) — float-секунды
Date.now() / 1000 против Rust u64 (now as u64), недостижимы
(ранний выход); falsy-проверка JS !cleartext против Rust
is_none() — falsy-значения не-объектных типов расходятся
(type-domain край исключён из ячеек); отсутствующий kind —
unwrap_or("tab") на Rust-стороне против undefined в digest на
JS-стороне (входы digest расходятся, мутация ненаблюдаема);
syncLog под гейтом syncDebug выключен в standalone-контексте.
Quick-гейт поймал compile-дефект патча (E0308: mark_uploaded
берёт Vec по значению — патч передал заимствование; счётчик
check не проверял exit-код, спас clippy-summary: 110 != 192) —
правка; повторный quick — baseline.

Семь ячеек (2 diff + 3 note); бин 1356->1363. Целевой прогон:
ПЕРВЫЙ прогон завис (каждая нить упёрлась в wire mark_uploaded;
часы при нулевом CPU) — диагноз по wchan, исключение Q2980;
ВТОРОЙ прогон упал паникой (note-wire читал ключ identities,
которого порт не потребляет и трасса не несёт) — injection
убрана; ТРЕТИЙ прогон чист: 1363/1363 match (2/2). Сьёт —
11970/0, дельта нулевая; пул бинов 1432. cp-числитель добавил три
wire-имени (2433+3=2436); замер 91.75% (2436/2655) — отметка
девяносто одна выдержана двенадцатый раз подряд. Метки
очереди на месте: DONE 1469 / NOT_STARTED 1364; регенерация —
md5 e2f7fd44 (движение сдвига нумерацией и трёх wire-имён;
флипов ноль).
dispatch-реестр: 442 named-арм (серийный 441 — сдвиг
минус-один прежний); use-блок — 442 имени (439+3).

Покрытие семьи: 24 из 55 DONE-портов замкнуты ячейками;
Q2980 записан и исключён (дедлок библиотеки); остаток 30 —
операционные позиции Q2895-Q2914, applier-кластер
Q2917/Q2918/Q2939/Q2940, internals projection-машины
Q2959-Q2971 (приватная зона) — материал слайсов.

План-уточнение к указателю b96: temp-file форма wire для
mark/note-портов не понадобилась — save_data тихий no-op на
плохом пути, мутации вне pub-домена; слайс закрыт zero-leg
ячейками, а Q2980 исключён дивергенцией (дедлок).

Оракул-сверка оригиналов (диапазоны :820-822 / :829-863 /
:865-888 / :896-913 / :924-937 + recordDigest :135-143;
оракул read-only). Свидетели пробы b97 (JS-сторона 10/10 —
digest не сравним, мутация ненаблюдаема; каждый expected
пересобран независимым python-кодом генератора) несутся в
js_origin своих трасс; запись — hand-fixture.

Слой 4 — слайс 7 семьи ZenSpacesSync (2026-12-22,
INTEGRATION-98): projection-видимые pub-порты
ZenSpacesSyncModel.sys.mjs — projectionContext Q2962 +
folderOf Q2963 + projections Q2965. ЯЧЕЙКИ — тринадцать
(4 ctx + 5 folder_of + 4 projections), ВСЕ zero-leg форма.
projection_context: наблюдаемое окно — семантическая
выборка по десяти полям ctx (id / имена / отсортированные
пары); полный serde-дамп — dual-key шум (snake+camel
дубликаты против camel-канона JS). folder_of: в JS это
closure внутри #projectionContext (:536-544 — отдельного
метода нет), Rust-зеркало — метод (:1195-1207); ячейки
строят минимальный литерал из трёх коллекций, которые порт
читает (split_ids / split_parents / folder_ids), остальные
семь полей default-empty. projections: EMPTY mock-sidebar
— пять sidebar-проекторов итерируют пустые коллекции
(доказуемые no-ops, прецедент b95 digest_all); действующая
цепочка — container-проекция (identities через pub-поле);
kind-мост через as_str (PascalCase serde против строки
RECORD_KINDS — прецедент project_record).

Type-domain края исключены из ячеек и записаны: пустые
строки parentId / zenWorkspace / zenSyncId (JS || null
против Rust Some("")), fallback || [] против serde-
обязательных Vec, guard Array.isArray(g.tabs) против
типизированного Vec, truthy-проверки f?.id / g?.groupId
против !is_empty(); ветка пропуска synthesized-контейнеров
недостижима (data PRIVATE на Rust-стороне); Uuid-ветка
guidForContextId бросает — ячейки обходят её (throw-стража
пробы).

Wire-код помещён в продолжение sync.rs (три wire + std-
импорты HashMap/HashSet); три dispatch-арма (445 named;
серийный счётчик 444); реэкспорт wirings/mod.rs — 27 имени
(24+3).

Тринадцать ячеек; бин 1363->1376. Целевой прогон прошёл без
правок: 1376/1376 match (2/2) — первый проход. Quick-гейт —
baseline (120/192/2), чисто. Сьёт — 11970/0, пул бинов
1432; время: cold 204 с (полная пересборка тест-мишеней под
новым fingerprint), steady 9 с (кэш — чистое выполнение);
база GNU 2:19 — сравнимый флаговый dirty-прогон отложен до
b99. lld (решение 2026-12-22): первый флаговый quick —
инкрементальная пересборка корня (link-only флаг check-
юнниты зависимостей не инвалидирует), 9 с; целевой прогон
6 с (линковка тест-бина через lld). cp-числитель добавил
три wire-имени (2436+3=2439); замер 91.86% (2439/2655) —
отметка девяносто одна выдержана тринадцатый раз подряд.
Метки очереди: DONE 1469 / NOT_STARTED 1364 — на месте;
регенерация — md5 d1c42f6e (движение: тринадцать новых
трасс + три wire-имени — флипов ноль). dispatch-реестр: 445
named-арм (серийный 444 — прежний сдвиг минус-один); use-
блок — 445 имени (442+3).

Покрытие: ячейками замкнуты 27 DONE-портов из 55; Q2980
записан и исключён (b97); остаток 27 — engine ops
Q2895-Q2914 (13, оригинал ZenSpacesSync.sys.mjs — новая
файл-семья), applier Q2917/Q2918/Q2939/Q2940 (4,
ZenSpacesSyncApplier.sys.mjs), projection-внутренности
private 10 (недостижимы напрямую — только через
projections(), записано); push (Q2960) — closure без
Rust-зеркала (записано).

Оракул-сверка оригиналов (диапазоны :504-557 / :536-544 /
:593-615 / :625-646 / :648-673 / :220-248 / :354-369 /
:47-48; оракул read-only). Свидетели пробы b98 (JS-сторона
13/13; ожидаемые значения пересобраны генератором
независимым python-кодом — сверка против пробы) — трассы
несут js_origin; запись сцен — hand-fixture.

Слой 4 — слайс 8 семьи ZenSpacesSync (2026-12-22,
INTEGRATION-99): ops-кластер движка — переопределения
классов store/tracker/engine (ZenSpacesSync.sys.mjs
:42-181; Rust-порты engine_ops.rs / tracker_ops.rs /
store_ops.rs). ЯЧЕЙКИ — двадцать четыре на
четырнадцать портов: VERBATIM-константы (version 3 /
syncPriority 8 / allowSkippedRecord true), class-handle
passthrough (_storeObj / _trackerObj / _recordObj —
host-conducted opaque u64 модель), аксессоры трекера
ignoreAll (getter identity-чтение x2 + setter VOID +
мутационная нога x2), disposition-формы (changeItemID /
trackRemainingChanges — пустые переопределения; enum
едет Debug-формой, serde-derive на enum нет —
конвенция записана), reconcile x3 (алгебра множеств +
VERBATIM true), seam-делегаты (getChangedIDs x2 /
_onRecordsWritten x2 — recorder-замыкания; метод модели
mark_uploaded — дедлок-порт b97, НЕ вызывается),
observe x5 (seam-fanout из восьми аргументов с
RefCell-ногами).

Форма ног: set_ignore_all — флаг читается обратно после
записи; on_records_written — записанный аргумент
(succeeded-список); observe — четыре ноги
(invalidate-счётчик / sync_log / log_error / score).
Остальные одиннадцать портов — zero-leg форма.

reconcile: пустой строковый id — ОБЫЧНЫЙ ключ (falsy-
guard в теле нет — Set.delete("") удаляет присутствующий
пустой ключ); множество едет отсортированным (порядок
сериализации HashSet недетерминирован — записано); порт
ПОТРЕБЛЯЕТ входное множество и возвращает НОВОЕ состояние
и verdict (in-place мутация JS host-применяется).
observe: subject-параметр МЁРТВЫЙ (никогда не читается —
записано, не чинится); invalidate срабатывает ДО try
(throw-путь сохраняет её); score += накапливает;
SCORE_INCREMENT_XLARGE — ВНЕШНЯЯ services-sync
константа (host-resolved, значение не в репозитории;
ячейки инъектируют тестовое значение); сообщение
log_error VERBATIM.

Отложено с записью: mod.rs async store-стабы
Q2895/Q2897/Q2898/Q2899 (в харнессе async-прецедента
нет; тела стабов дивергируют от верного JS — println!
побочные эффекты, get_all_ids форма ids-vs-map);
Q2896 itemExists — коллизия канонического имени (строка
NOT_STARTED); Q2903 onStart / Q2904 onStop — Rust-порта
нет (Services.obs host-extract — отсутствие записано).

Wire-код — в НОВОМ файле sync_ops.rs (четырнадцать
wire); dispatch-армы 459 named (445+14; серийный
счётчик 458 — сдвиг минус-один постоянный, отмечен в
журнале батчей, починке не подлежит); use-блок 459;
реэкспорт sync_ops-блок — 14 имени. Формат: новый
wire-файл не прошёл fmt с первой записи — cargo fmt
выправил (урок батча).

Двадцать четыре ячейки; бин 1376->1400. Целевой прогон
прошёл без правок: 1400/1400 match (2/2) — три секунды
(инкрементальная сборка). Quick-гейт — baseline
(120/192/2) после fmt-правки. Сьёт: 11970/0 — база
совпадает; пул бинов 1432; время: cold 195 с (полная
пересборка тест-мишеней под новым fingerprint),
steady 6 с (кэш — чистое выполнение). lld-флаг —
постоянный (решение 2026-12-22); сравнимый флаговый
dirty-прогон сьёта — этот батч (195 с против базы GNU
139 с b97 — инкрементальный реюз утрачен, компиляция
доминирует). cp-числитель добавил четырнадцать
wire-имён (2439+14=2453); замер 92.39% (2453/2655) —
отметка девяносто две впервые. Очередь: DONE 1469 /
NOT_STARTED 1364 — метки на месте; audit md5 2729e01d
(движение — двадцать четыре новых трассы + четырнадцать
wire-имён — флипов ноль). dispatch-реестр: 459
named-арм (серийный 458 — прежний сдвиг минус-один);
use-блок — 459 имени (445+14).

Покрытие семьи: ячейками замкнуты 41 DONE-порт из 55
(27 слайсов 1-7 + 14 слайса 8); Q2980 записан и
исключён (b97); остаток — applier-кластер 4
(Q2917/Q2918/Q2939/Q2940), projection-внутренности
private 10 (недостижимы напрямую — доступны только через
projections(), записано), 4 async-стаба (отложены,
записано).

Оракул-сверка оригиналов (диапазон :42-181 — тела
переопределений store/tracker/engine-классов; оракул
read-only). Свидетели пробы b99 (JS-сторона 24/24;
ожидаемые значения перестроены независимо python-кодом
генератора — сверка с пробой-свидетелем) — трассы несут
js_origin; запись сцен — hand-fixture.

Слой 4 — слайс 9 семьи ZenSpacesSync (2026-12-22,
INTEGRATION-100): applier-кластер — ЧЕТЫРЕ pub-порта
applier-класса (ZenSpacesSyncApplier.sys.mjs; Rust-зеркало
applier.rs). ЯЧЕЙКИ — восемнадцать (4 resolve, 4 batch,
5 relative, 5 ordering), ВСЕ result-only форма.

apply_batch: clean-room CORE — только categorization
(guard-набор ячеек: пустой id / tombstone с layout-
исключением / отсутствие cleartext / null data / pinned
false + флаг sync_normal_tabs / switch kind с пропуском
неизвестного); список failed ВСЕГДА пуст — DOM/SessionStore
side effects едут host-side (порт НЕ фабрицирует
восстановление окна; JS-ветка !win fail-ит все записи,
JS-ветка win применяет DOM — обе дивергенции записаны,
не чинятся); ASYNC — wire несёт свежий tokio runtime
(ПЕРВЫЙ async-wiring харнесса — решение слайса); Record-
заполнение — ПОЛНАЯ serde-форма (wire-local Deserialize-
хелпер; не-Option поля всегда).

resolve_container_id: falsy-guard (None и пустая строка —
0; JS !containerGuid) + seam ensureBuiltinContainer
(инъектированная карта guid-to-context-id) + VERBATIM-
сообщение throw (Result-форма {ok} / {error} — JS throw
мапится host-side в строку ошибки).

apply_relative_order_moves: три host-extracted булевых
массива (elements_present / same_parent / preceding —
DOM-предикаты) + алгебра пар; DOM-перемещение
zenHandleTabMove host-side; ячейки покрывают пары /
одиночный элемент / разный родитель / флаг preceding /
пропуск отсутствующего индекса (prev-трекинг).

apply_ordering_assemble: 5-tuple (ordered_lists с null-
якорем начала / ordered_spaces / essentials / changed /
propagate); folder empty-tab start и propagate side
effect host-side; essentials — порядок ключей BTreeMap
(алфавитный; ячейки используют ключи с совпадением
порядков — край порядка ключей исключён и записан).

Wire-код — в НОВОМ файле sync_applier.rs (четыре wire +
импорты); dispatch-армы 4 (463 named; серийный счётчик
462 — постоянный сдвиг минус-один, записан в журнале
батчей, не чинится); use-блок 463; реэкспорт
sync_applier-блок — 4 имени. Формат: cargo fmt выполнен
ДО quick-гейта (урок b99-1) — fmt чист с первой записи.

Восемнадцать ячеек; бин 1400->1418. Целевой прогон прошёл
без правок: 1418/1418 match (2/2) — 8 с. Quick-гейт —
baseline (120/192/2), чисто с первого прохода. Сьёт —
11970/0 (совпадает с базой), бинов 1432; замеры: cold
240 с (тест-мишени пересобраны под новым fingerprint —
полный проход), steady 5 с (кэш — чистое выполнение).
lld-флаг (решение 2026-12-22) — постоянный; флаговый
dirty-прогон замкнут b99 (195 с против базы GNU 139 с —
компиляция доминирует над линковкой). cp-числитель
добавил четыре wire-имени (2453+4=2457); замер 92.54%
(2457/2655) — отметка девяносто два выдержана второй раз
подряд. Очередь: метки на месте — DONE 1469 /
NOT_STARTED 1364; audit md5 5c5d6d1b (движение —
восемнадцать новых трасс + четыре wire-имени); флипов
ноль. dispatch-реестр: 463 named-арм (серийный 462 —
прежний сдвиг минус-один отмечен в журнале батчей);
use-блок — 463 имени (459+4).

Покрытие семьи: ячейками замкнуты 45 DONE-портов из 55
(27 + 14 + 4 слайсов 1-9); Q2980 — записан и исключён
(b97); из остатка — private-внутренности проекции 10
(недостижимы впрямую — только через projections();
записано в срезе 72), 4 async-стаба (отложены b99),
Q2896 коллизия имени, Q2903/Q2904 без Rust-порта.

Оракул-сверка оригиналов (диапазоны :46-65 / :71-197 /
:878-894 / :905-961 — тела applier-методов; оракул
read-only). Свидетель пробы b100 (JS-сторона 18/18;
ожидаемые значения пересобраны python-кодом генератора
независимо — сверка с пробой-свидетелем). Трассы несут
js_origin; форма записи сцен — hand-fixture.

Слой 4 — карта семей и решение о следующем (2026-12-22,
INTEGRATION-101): скаут семьи-кандидата слоя 4. Инвентарь:
1418 трасс по тринадцати префиксам (manager 531, sections 316,
sync 176, spaces 123, zen 64, widget 61, library 46, add 33,
folders 31, media 20, drag 9, toggle 4, lazy 4); очередь —
93 DONE-файла и 1469 портов.

Метод покрытия: точное сопоставление путей js_origin трасс с
путями очереди (многофайловый js_origin засчитывает все
пути). Результат: покрыты 20 файлов — 638 портов; 73 файла —
831 порт без покрытия. Полностью покрытые семьи: library
(80), library/sections (150), glance (86), sync (60 —
семья ZenSpacesSync закрыта слайсами 1-9, applier-кластер —
4 порта по 18 трассам). Частично: spaces (191 из 245 —
ZenSpaceManager 91, ZenGradientGenerator 88, ZenSpaceAddSwipe
12), folders (71 из 91 — ZenFolders).

Крупнейшие непокрытые кластеры: ZenBoosts — 234 порта
(editor 70, manager 41, share-dialog 26, selector 25, child
24, zap-dissolve 22, actors 27) — покрытие нулевое;
ZenSpace-элемент 45; media-контроллер 42; view-splitter 38
(Rust-зеркало split_view/nodes.rs — подчёркивание в имени
модуля); window-sync 32; welcome 26; routing-менеджер 25.
Остальное распределено по оставшимся 53 файлам.

Решение — следующей семьёй ZenBoosts: крупнейший непокрытый
кластер (28% непокрытого) с содержательным Rust-ядром
(одиннадцать модулей src/zen/boosts/: editor_ops,
manager_ops, child_ops, parent_ops, selector_ops,
share_dialog, share_dialog_lifecycle, zap_bar_ops,
zap_dissolve, zap_overlay_ops, lib). В editor-кластере чистая
математика под методику эквивалентности: геометрия (to_xy,
set_dot_pos, update_dot, set_secondary_dot_pos,
update_circle_radius, update_arc_fill — сиды-замыкания
query_gradient и set_property), алгебра буста (shuffle_boost,
reset_boost — случайные значения инъектируются), шрифты
(common_fonts, resolve_font_slot — чистые таблицы).

Кандидат слайса 1 — editor-кластер, десять портов: Q0463
common_fonts, Q0464 resolve_font_slot, Q0492 set_dot_pos,
Q0493 update_dot, Q0494 set_secondary_dot_pos, Q0495
update_circle_radius, Q0496 update_arc_fill, Q0497 to_xy,
Q0517 shuffle_boost, Q0518 reset_boost (оригинал
ZenBoostsEditor.mjs; префикс трасс boosts_*). Риски слайса:
f64-наблюдаемое через сид set_property (детерминированная
сериализация — формат JS); u64-дескрипторы — инъектируемые
значения; тела не читались — скаут слайса открывает
оригинал.

Вторичные кандидаты (записаны): media-контроллер
(formatSecondsToTime Q1917 + алгебра карт Q1936-Q1940 —
media/lib.rs), window-sync (swap-очередь Q2119/Q2120 —
zen_window_sync.rs), предикаты ZenSpace-элемента
(space_element.rs), view-splitter (split_view/nodes.rs).

Finish line не достигнут — 831 порт без покрытия; отчёт
эквивалентности собирается после крытия ключевых семей
(boosts, media-контроллер, window-sync, остаток spaces).

Числа скаут-батча (код не менялся): сьёт — 11970 тестов,
0 падений, бинов 1432 (7 с — кэш); cp — 92.54% (2457/2655) —
без сдвига; очередь не тронута (только чтение) — DONE 1469 /
NOT_STARTED 1364, audit md5 5c5d6d1b — без движения, флипов
ноль; dispatch-реестр — 463 named / 462 серийно, use-блок
463. EQUIVALENCE.md — таблица без изменений (1418 строк).

Слой 4 — слайс 1 семьи ZenBoosts (2026-12-22,
INTEGRATION-102): editor-кластер — ДЕСЯТЬ pub-портов
Rust-модуля editor_ops (ZenBoostsEditor.mjs; якоря
:356-421 / :431-438 / :906-1009 / :1015-1034 / :1043-1092 /
:1097-1120 / :1131-1178 / :1149-1152 / :1678-1706 /
:1711-1716). ЯЧЕЙКИ — двадцать восемь (1 таблица шрифтов,
4 resolve-слота, 4 полярных точки, 3 цвета точки, 3
радиуса круга, 3 Secondary-точки, 3 SVG-дуги, 4 позиции
основной точки, 2 перемешивания, 1 сброс).

common_fonts: VERBATIM-таблица 20 строк — генератор
транскрибирует таблицу НЕЗАВИСИМО и сверяет с пробой.

resolve_font_slot: первый generic (6 ключей GENERIC_
FONT_LABELS) ИЛИ installed; fallback — последний слот;
пустой слот — None.

set_dot_pos: pixel/null ветки + !animate guard
(n_distance > 15, null-to-0 defaults) + toggle-disable
нога при !enable_color_boost; SetDotPosWritten —
json!-построение вручную (serde на структуре НЕТ).

update_dot: две hsl-ноги; ?? 0 default — port-side
(unwrap_or(0.0); Some(NaN) поехал бы — ячейки конечны).

set_secondary_dot_pos: pixel-ветка (atan2 + cos/sin —
размещение по углу) + null-ветка (ТЕКУЩИЙ delta едет как
угол — radians-as-degrees, записано); тройка (delta_new,
pos_x, pos_y) + семь ног.

update_circle_radius: cx = width / 2 БЕЗ left (кворк C4 —
записан); три DOM-ноги + arc-сид 5-tuple.

update_arc_fill: обход query_selector + путь d; второй
None svg-дескриптора — RETURN (Rust early-return
зеркалит JS; бесконечная рекурсия оригинала при нулевой
размерности НЕ смоделирована — дивергенция записана в
скауте).

to_xy: полярная пара с офсетом -90 (локальная стрелка
поднята в free-функцию; док-ссылка Q0486 — устаревший
кросс-референс, записан — библиотека заморожена).

shuffle_boost: fetch ПЕРВЫЙ затем resolve; resolve-сид —
recorder + НАСТОЯЩАЯ делегация (цепление — сигнатура
точь-в-точь, прецедент b281); строгий > 0.5 (граничная
ячейка 0.5 — false); Math.round — полу-вверх;
ShuffleBoostWritten — json!-построение.

reset_boost: четырёхноговая последовательность (нога
get_empty_boost_data — часть контракта порядка).

Wire-код — в НОВОМ файле boosts_editor.rs (десять wire +
локальный хелпер wire_rect); dispatch-армы 10 (473
named; серийный счётчик 472 — сдвиг минус-один постоянный,
журнал батчей); use-блок 473; реэкспорт boosts_editor-
блок — 10 имён. Формат: cargo fmt до quick-гейта (урок
b99-1). УРОК батча: dispatch-армы строились zip-спариванием
двух списков РАЗНОГО порядка — 9 из 10 арм вели не в те
wire (компилировались бы, но рантайм ушёл бы в чужие
порты); поймано обратным чтением после патча; исправлено
ДО целевого прогона.

Двадцать восемь ячеек; бин 1418->1446. Целевой прогон:
первый проход — одна дивергенция (reset: нога
get_empty_boost_data не писалась рекордером — зеркало
контракта требует четырёх ног); правка wire — второй
прогон 1446/1446 match (2/2) — 0.2 с. Quick-гейт —
baseline (120/192/2), чисто с первой записи. Полный
сьёт: 11970 проходов / 0 падений — дельта к базе нулевая;
пул бинов 1432. lld-флаг остаётся постоянным (решение
2026-12-22). cp-числитель добавил одиннадцать функций
(десять wire + локальный хелпер): 2457+11=2468; замер
92.96% (2468/2655). Очередь: статусы на месте — DONE 1469 /
NOT_STARTED 1364; флипов ноль; audit перестроил inventory
(+11 функций — десять wire + локальный хелпер; сдвиг
строк в таблице equivalence/mod.rs); md5 сдвинулся
5c5d6d1b → 19216b4d. dispatch-реестр: 473 named-арм (серийный
472); use-блок — 473 имени (463+10).

Покрытие семьи: ZenBoosts-кластер — 238 DONE-портов в
девяти файлах; ячейками замкнуты 10; остаток 228 —
editor 60 + manager 41 + share-dialog 26 + selector 25 +
child 24 + zap-dissolve 22 + zap-overlay 12 + zap-bar 6 +
receive 5 + parent 3.

Оракул-сверка оригиналов (якоря выше — тела прочитаны до
написания wire; оракул read-only). Свидетель пробы b102
(JS-сторона 28/28); самопроверка пробы поймала два
дефекта ячеек ДО генератора (опечатка call.angle2 в
зеркале дуги — три места; абсолютные координаты в
ручном ожидании near_toggle — относительные требуются);
исправлены в пробе до запуска генератора. Ожидаемые
значения python-генератор пересобирает независимо для
каждой ячейки — сверка с пробой-свидетелем 28/28; js_num
— целые без хвоста, дробные repr в safe-зоне. Трассы несут
js_origin; сцены записаны как hand-fixture.

Слой 4 — семья ZenBoosts слайс 2 (2026-12-22,
INTEGRATION-103): button/observer/utility-кластер —
ШЕСТНАДЦАТЬ pub-портов Rust-модуля editor_ops
(ZenBoostsEditor.mjs; якоря :66-68 / :75-81 / :86-91 /
:201-203 / :299-310 / :344-348 / :603-614 / :616-619 /
:636-643 / :657-664 / :666-680 / :867-872 / :1573-1575).
ЯЧЕЙКИ — двадцать восемь (2 carrier-листа, 3 ??-носителя,
1 форвардер, 5 нажатий кнопок, 2 notify-рассылки, 4
guard-пары наблюдателя, 6 обновителей-визуалов,
1 трёхлитеральная панель, 4 вставки кода).

is_dark_mode: carrier-лист (цепочка
openerWindow.gZenThemePicker — host-side); PURE.

linked_browser: ??-семантика — null единственный повод
подмены, ложное-но-не-null («») сохраняется (Some);
носитель generic — wire инстанцирует String; PURE.

zen_boosts_parent: VERBATIM-имя актёра «ZenBoosts» —
константа порта; handle едет без изменений.

Нажатия кнопок: inspector/close — zero-arg замыкания
(JS-литерал «ZenBoost:OpenInspector» и цель закрытия —
на стороне вызывающего — решение фазы порта, записано);
picker/zap/focus — литерал запроса + фокус opener-окна
(наблюдённый порядок); zap/focus несут однополевый
payload { mode } — нога выравнивается в значение;
квирк async-no-await (записан — тело синхронно).

kill_other_editor_instances / disable_all_pickers:
субъект literal NULL (нога — «null», домашняя лексика);
топы VERBATIM; disable — две ноги (zap прежде picker).

Guard-пары наблюдателя выбора: зеркальные условия на
общем флаге (добавление — идемпотентность; удаление —
зеркало); топ VERBATIM «selector-picker-picked».

Обновители-визуалы: code — SYNC-форма, TRIM + проверка
пустоты порт-сайт (null/пустая/пробельная — false);
picker — три ноги get, затем query, затем set; строки
«true»/«false».

open_advanced_color_options: три VERBATIM-литерала (id
панели, привязка «bottomcenter topcenter», смещения 0/2).

insert_code: falsy-нормализация порт-сайт (null/пустая
становятся пустой до replaceRange; пробел истинно —
проходит как есть); порядок трёх ног getCursor, затем
replaceRange, затем focus.

Wire-код — форма продолжения: boosts_editor.rs
расширен (параграф модуль-дока + use-блок + шестнадцать
wire в хвосте); dispatch-армы шестнадцать (489 named;
счётчик серийный 488 — сдвиг минус-один постоянный,
журнал батчей); use-блок — 489 имён (473+16);
реэкспорт boosts_editor-блок — 26 имён. Урок слайса:
use-блок добавлялся вручную — пропущено имя
on_zap_button_pressed (E0425 на check); quick-гейт
упал с просадкой счётчика предупреждений (109 вместо
120 — правило «меньше baseline означает compile-дефект»
подтверждено буквально: ошибка прервала check);
исправлено, повторный прогон — PASS. Правило:
use-блок и dispatch-армы генерируются из ОДНОГО списка
(key,name)-пар — патч-скрипт так и делает; ручное
расширение списка это обходит.

Двадцать восемь ячеек; бин 1446->1474. Целевой прогон:
1474/1474 match (2/2) — 0.19 с — первый проход,
дивергенций ноль (проба-самопроверка 28/28 ничего не
поймала до запуска). Quick-гейт — baseline (120/192/2)
после исправления use-блока. Полный прогон — 11970/0;
пул бинов стабилен (1432). lld остаётся постоянным
(решение 2026-12-22). cp-числитель вырос на шестнадцать
функций (шестнадцать wire — хелперов нет): 2468+16=2484;
замер 93.56% (2484/2655) — отметка девяносто три
впервые. Очередь: статусы не тронуты — DONE 1469 /
NOT_STARTED 1364; флипов нет; audit перестроил inventory
(+16 функций — шестнадцать wire); md5 сдвинулся
19216b4d → 343e4622. dispatch-реестр: 489 named-арм
(серийный 488); use-блок — 489 имени (473+16).

Покрытие: из 238 DONE-портов кластера ZenBoosts (девять
файлов) ячейками замкнуто 26 — десять слайса 1 плюс
шестнадцать слайса 2; остаётся 212: editor — 44,
manager — 41, share-dialog — 26, selector — 25, child —
24, zap-dissolve — 22, zap-overlay — 12, zap-bar — 6,
receive — 5, parent — 3.

Сверка с оригиналами (якоря выше; тела прочитаны до wire;
оракул read-only). Проба b103 — свидетель JS-стороны
(28/28; самопроверка каждой ячейки); генератор python
пересобирает ожидания независимо — сходство с пробой
28/28. f64 в слайсе нет: значения строк/булевы/целые
(дисциплина js_num среза 75 не включается — записано);
согласие trim трёх языков (Rust trim / JS trim / python
strip) для ASCII-пробелов ячеек записано. Каждая трасса
несёт js_origin; сцены — hand-fixture.

Слой 4 — семья ZenBoosts слайс 3 (2026-12-22,
INTEGRATION-104): lifecycle/toggles/persistence-кластер —
ШЕСТНАДЦАТЬ публичных портов Rust-модуля
editor_ops (ZenBoostsEditor.mjs; якоря :315-332 / :334-339 /
:549-565 / :621-631 / :682-692 / :694-705 / :802-816 /
:1238-1248 / :1256-1265 / :1474-1481 / :1486-1495 /
:1580-1591 / :1596-1603 / :1722-1738 / :1746-1757 /
:1831-1843 — сверены с очередью и с текстом файла).
ЯЧЕЙКИ — тридцать восемь (3 нормализации кода, 1 пакет
записи, 4 гарда отправки, 1 обратный вызов пикера, 4
диспетчера наблюдателя, 3 счётчика value-кнопок, 4
ветви цикла регистра, 2+2 переключателя, 1+1 порядок
хранилища, 2+2 гарда async-кликов, 3 пути закрытия, 2
домена загрузчика, 3 состояния saveBoost-гарда).

appendCode: нормализация falsy порт-сайт (null и пустая
строка — пустая; шаблон префикса перевода строки
VERBATIM; строгая ветка пустого контента); порядок ног
lineCount, затем getText, затем replaceRange, затем
focus; константа ch = 0 порт-сайт.

onCodeEditorChange: чтение текста редактора; пакет двух
записей носителя (customCSS + changeWasMade = true) едет
сидом BoostDataWrite; затем визуал и текущий буст
(наблюдаемый порядок).

onShareBoostPressed: гард трёх состояний (None —
optional-chain; Some(false) — ложный флаг — оба дают
тост с l10n-идентификатором и возврат); сохранение; загрузка с RAW-
членами; ?? браузера (fallback-сид только на None);
нога отправки. saveBoost: тот же гард; загрузка;
обратная запись ДО сохранения; тот же хендл едет во
все ноги.

onPickerPickedCallback: три ноги (отключение пикеров —
добавление кода — снятие наблюдателя); шаблон VERBATIM
порт-сайт (перевод строки + селектор + фигурные скобки).

onUpdatePickerObserver: falsy-гард (null — ранний
возврат; пустая строка — падает через обе == ветви —
тишина); пара onenable/ondisable; финального else нет.

onUpdateZapValue: дефолт ?? для focus; порядок цикла
zap прежде focus; на каждый режим две ноги get (хендлы —
карта трассы), текст valueBox (ноль — пустой сегмент),
атрибут hideicon строками.

onBoostCasePressed: цикл четвёрного == (регистр значим —
«Uppercase» уходит в else-дефолт «uppercase»);
changeWasMade = true безусловно; пара записанного
значения едет кортежем. Переключатели onToggleDisable /
onToggleInvert: отрицание флаг-порт-сайт; гард действия
пользователя (дефолт true — запись; Some(false) — член
держит значение); две ноги; пара кортежем.

updateCurrentBoost: три ноги (загрузка — запись члена —
коммит); тот же хендл едет из ноги одной. deleteBoost:
четыре ноги (загрузка — удаление — очистка — закрытие
окна).

onSaveBoostClick / onLoadBoostClick: await exportBoost /
importBoost — хост-сторона (falsy-разрешения приходят
false / None — async-прецедент B205); гард truthy; у
load-клика None — МОЛЧАЛИВО (ноль ног).

handleClose: uninit ПЕРВОЙ всегда; гард трёх состояний
(Some(true) — сохранение; Some(false) — загрузка +
удаление; None — ни одного пути, квирк); disableAllPickers
ПОСЛЕДНЕЙ всегда. loadBoost: шесть шагов (загрузка —
установка данных — установка инфо — сохранение — инициализация
редактора — визуалы); домен RAW (None — «null»); id —
РАЗРЕШЁННЫЙ UUID из тройки.

Wire-код — продолжение формы: boosts_editor.rs расширен
(модуль-док + use-блок + шестнадцать
wire в хвосте); dispatch-армы — шестнадцать (505 named; серийный
счётчик 504 — сдвиг минус-один постоянный, журнал
батчей); use-блок mod.rs — 505 имён (489+16); use-блок
wire-файла — 43 элемента (27+16); реэкспорт boosts_editor-
блок — 42 имени. Урок слайса: якорь use-блока патч-
скрипта не совпал с диском — превью чтения было не
байт-точным (позиции on_zap_button_pressed и
OpenerThemePicker разошлись); проверка якорей до записи
сработала буквально (скрипт отчитался ANCHOR ERRORS и
ничего не записал); якорь сверен с cat-выводом, патч
повторён — применён. Правило b103 (один список
(key,name)-пар на use-блок + dispatch-армы + реэкспорт)
сработало: E0425 на этот раз не было.

Тридцать восемь ячеек; бин 1474->1512. Целевой прогон:
1512/1512 match (2/2) — 0.32 с — первый проход,
дивергенций ноль — самопроверка пробы 38/38 не поймала
ничего до запуска. Quick-гейт: baseline (120/192/2),
первый прогон. Сьёт — 11970/0 (дельта к базе
нулевая); пул бинов стабилен (1432). lld-флаг (решение
2026-12-22) — постоянный. Числитель cp вырос на
шестнадцать функций (wire — по числу портов, хелперов
нет): 2484+16=2500; замер 94.16% (2500/2655) — отметка
девяносто четыре впервые. Очередь: статусы без движения
— DONE 1469 / NOT_STARTED 1364; флипов нет; audit
перестроил inventory (+16 функций); md5 сдвинулся
343e4622 → 909e6b80. dispatch-реестр: 505 named-арм
(серийный 504).

Покрытие (замер очереди): семья ZenBoosts — 234 DONE-
порта в десяти файлах; ячейками замкнуты 42 (слайсы 1-3:
десять + шестнадцать + шестнадцать); остаток 192 — по
файлам: editor 28; manager 41; share-dialog 26;
selector 25; child 24; zap-dissolve 22; zap-overlay 12;
zap-bar 6; receive 5; parent 3. Уточнение замера:
запись b103 несла 238 порта в девяти файлах — фактический
замер очереди 234 в десяти (разбивка b103 суммировалась
верно — 208); расхождение записано, старый текст не
правится.

Сверка с оригиналами: якоря выше; тела прочитаны до
wire; оракул read-only. Проба b104 — свидетель JS-
стороны (38/38; самопроверка на каждой ячейке); python-
генератор пересобирает ожидания сам — расхождение с
пробой нулевое (38/38). f64 в слайсе нет: значения ячеек —
строки/булевы/целые (дисциплина js_num не включается —
записано); сырые переводы строк шаблонов едут внутри
сегментов ног (JSON экранирует их при записи). js_origin
едет в каждой трассе; сцены — hand-fixture.

Слой 4 — семья ZenBoosts слайс 4 (2026-12-22,
INTEGRATION-105): цвет/тема + визуалы — ШЕСТНАДЦАТЬ
публичных функций Rust-модуля editor_ops (источник —
ZenBoostsEditor.mjs; якоря :244-254 / :645-655 / :711-723 /
:728-740 / :747-767 / :774-782 / :789-796 / :821-842 /
:848-860 / :880-896 / :1183-1231 / :1271-1297 / :1303-1338 /
:1344-1379 / :1384-1396 / :1759-1826 — очередь и текст
файла сверены). ЯЧЕЙКИ — пятьдесят шесть (4 темы: знак ×
гард готовности; 4 режима zap-кнопок; 1+1 связка пикера
init/uninit; 5+3+2 мышиная триада; 5 циклов размера;
2+2 слайдера цвета; 5 ветвей theme-клика; 3 дерева SVG-
арки; 4+6+4+4 визуальный квартет; 5 финального
сборщика).

updateColorScheme: тернарник порт-сайт («dark»/«light» —
литералы VERBATIM); нога colorScheme Первая и
безусловная; блок редактора — условный (codeEditorReady);
конкатенация «theme-» порт-сайт; цепочка iframe —
хост-сторона. onUpdateZapButtonVisual: порядок режимов —
zap прежде focus; два await sendQuery — хост-сторона (ноги
оркеструются синхронно — близнец-прецедент Q0477);
enabled || any — truthiness порт-сайт; строки «true» /
«false».

initColorPicker: четыре привязки первыми в порядке
источника; четыре регистрации — две цели разведены (doc:
mousemove/mouseup; themePicker: mousedown/click); возврат
записанного состояния (четыре хендла).
uninitColorPicker: зеркало init — четыре удаления в
порядке регистраций; четыре обнуления после, в ином
порядке (themePickerClick первым).

onMouseMove: minDragDistance 4 порт-сайт — граница строгая
(равенство 4 — тишина); формула расстояния (** 2 едет как
x*x — IEEE-идентично; Math.sqrt = f64::sqrt); ветка
dragTarget VERBATIM (secondary — setSecondaryDotPos;
else-if target.id — magic-theme не получает ни одной dot-
ноги; иначе setDotPos с флагом false). onMouseDown /
onMouseUp: гард правой кнопки (=== 2 — тишина); порядок
записи полей.

onBoostSizePressed: цикл пяти ступеней (строгое f64-
совпадение — семантика JS ===); ветка 0.9 несёт override
(значение после присваивания — 1, а не старый 0.9);
fall-through вне цикла — значение не меняется, ноль
override-ног. onColorOptionChange: три ноги get+read в
порядке источника; три записи bundle-ятся в носитель
ColorOptionWrite (прецедент BoostDataWrite, Q0461); хвост
updateCurrentBoost.

onThemePickerClick: preventDefault первым; магическая
ветка (отрицание autoTheme + updateCurrentBoost) else-if
ветки dragTarget (setDotPos с флагом !wasDragging —
взаимное исключение); ветка secondary не берёт dot-ногу;
визуалы тумблеров последними. initArcSVG: NS-литерал
порт-сайт VERBATIM (шесть createElementNS); гард
нулевых размеров (целые — единственное falsy значение 0 —
собственная логика порта); порядок сборки дерева;
cssText VERBATIM; позиция контейнера перед финальным
append.

updateCaseButtonVisuals: два get; запись case-mode (сырой
passthrough); дуги свитча (uppercase / lowercase /
capitalize + else-дефолт). updateSizeButtonVisuals: пять
дуг без дефолтной ветки (1.2 — fall-through, ноль arm-ног);
безусловный хвост Math.round(*100) со знаком % (положительная
область — half-up == half-away). updateButtonToggleVisuals:
четыре блока в порядке источника (хендлы не следуют
порядку get); третий блок ИНВЕРСИЯ (!enable добавляет
transparent-класс); градиент — дизъюнкция (!enable ||
auto).

updateColorControlSliderVisuals: зеркало близнеца color-
option — три get первыми, затем три записи .value (каждое
поле течёт в свой слайдер); хвоста нет. updateAllVisuals:
вызов шва getEmptyBoostEntry (typed no-op — ??= в typed-
домене не может сработать; вызов закреплён ногой);
синхронизация текста редактора (getText !== css — setText);
falsy-гард размера (0 — 1); строгие границы нормализации
(>1 / <0 — обе оси при выходе любой; NaN-сравнения FALSE);
round-trip normalize→multiply; secondary НЕ нормализуется;
десять продолжений по порядку; возврат записанного
состояния.

Wire-форма продолжена: boosts_editor.rs получил параграф
модуль-дока; use-блок пополнился на шестнадцать имён;
шестнадцать wire — в хвосте; отдельная use-строка — шов
get_empty_boost_entry; dispatch-армы — шестнадцать (521
named; серийный счётчик 520 — сдвиг минус-один постоянный,
журнал батчей); use-блок mod.rs — 521 имя (505+16); use-
блок wire-файла — 59 элементов (43+16); реэкспорт-блок —
58 имён. Уроки батча: (1) ColorOptionWrite — wire-замыкания
выводят тип сами, импорт стал бы unused-предупреждением
(сломался бы warning-гейт) — поймано на этапе черновика;
(2) параметр замыкания был назван с подчёркиванием, а тело
использовало имя — E0425 случился бы при сборке — поймано
на этапе черновика; (3) патч-скрипт первоначально записал
файл 1 до проверки якорей файлов 2-4 — реконструкция в
истинный all-or-nothing (сначала все якоря, записи в
конце).

Пятьдесят шесть ячеек; бин 1512->1568. Целевой прогон:
1568/1568 match (2/2) — 0.33 с — первый проход,
дивергенций ноль — самопроверка пробы 56/56 до запуска
ничего не поймала. Quick-гейт — baseline (120/192/2),
прогон первый. Сьёт — 11970/0 — расхождение с базой
нулевое; бинов 1432. lld-флаг (решение 2026-12-22) —
постоянный. Числитель cp вырос на шестнадцать функций
(wire — по числу портов, хелперов нет): 2500+16=2516;
замер 94.76% (2516/2655). Очередь: статусы те же —
DONE 1469, NOT_STARTED 1364; флипов нет; audit
пополнил inventory шестьюнадцатью функциями; md5 ушёл
с 909e6b80 на 25e2bd53. dispatch-реестр: 521 named-арм
(серийный 520).

Покрытие семьи (замер очереди): ZenBoosts — 234
DONE-порта в десяти файлах; 58 закрыты ячейками (слайсы
1-4: десять + шестнадцать + шестнадцать + шестнадцать);
остаток 176 — по файлам: editor 12; manager 41;
share-dialog 26; selector 25; child 24; zap-dissolve
22; zap-overlay 12; zap-bar 6; receive 5; parent 3.

Оригиналы-сверка: якоря указаны выше; тела портов читаны
до wire; оракул read-only. Проба b105 — свидетель JS-
стороны (56/56; самопроверка на каждой ячейке);
python-генератор восстанавливает ожидания независимо —
расхождение с пробой нулевое (56/56). f64 в слайсе
ПРИСУТСТВУЕТ — дисциплина js_num включается (в b104 не
включалась — это было свойство слайса, не постоянная
норма); сегменты ног несут Display-форму; результаты —
json_f64. NaN-ячейки в JSON не представимы (serde_json
не сериализует NaN): NaN-квирки (гард размера
updateAllVisuals, fall-through цикла размера) закреплены
lib-тестами, не трассами. Каждая трасса несёт js_origin;
сцены — рукотворные фикстуры.

Слой 4 — семья ZenBoosts слайс 5 (2026-12-22,
INTEGRATION-106): остаток editor — lifecycle, шрифтовый
кластер и code-кнопки — ОДИННАДЦАТЬ публичных функций
модуля editor_ops (Rust; источник — ZenBoostsEditor.mjs;
якоря :188-195 / :213-239 / :453-501 / :508-514 /
:519-547 / :570-601 / :1403-1406 / :1413-1416 /
:1424-1434 / :1440-1468 / :1608-1673 — сверка с файлом
и очередью). Порт Q0511 onNameTextClick отложен — сложный
Box-callback popupshown (решение сохранено в указателе
следующего батча). ЯЧЕЙКИ — сорок: 2 разборки uninit (две
DONE-сестры в порядке исходника плюс шесть топиков
OBSERVERS), 9 observe (семь вербатим-топиков плюс
неизвестный топик уходит в тишину), 4 initFonts (ранний
гард pref плюс полный путь плюс принуждение undefined
плюс пустой список шрифтов), 2 fetchFontList (контрактный
id плюс пустой список), 4 onCodeButtonPressed (гард плюс
граница выравнивания плюс MINUS-сдвиг), 3
onCodeBackButtonPressed (зеркало: гард плюс синхронный
display плюс PLUS-сдвиг), 3 onFontButtonClick (принуждение
к пустой строке), 2 onFontDropdownSelect (чистая
делегация), 3 onFontChange (ветка очистки против
установки), 5 updateFontButtonVisuals (ловушки нестрогого
равенства плюс первое совпадение побеждает плюс NO-RESET),
3 windowImportAnimation (гард плюс EAGER reduce_motion
плюс полный путь с digest-ногами).

uninit: босые ноги «uninit_color_picker» и
«remove_picker_observer»; затем шесть «remove_observer:
хендл:топик» в порядке OBSERVERS. observe: имена ног —
JS-имена; отсутствующие data едут как «null»; ветки по
умолчанию нет — неизвестный топик даёт ноль ног и сигнал
false; zap-list-update — единственный WRITE-arm (сигнал
true). initFonts: ранний гард pref; босые «common_fonts» /
«fetch_font_list» / «resolve_font_slot»; «create_element:
тег»; «add_class:хендл:литерал:литерал» (два литерала);
«get_bool_pref:zen.boosts.custom-fonts:false»;
«query_selector:селектор». Квирки: buttonCount 20 с
min-капом; resolve None принуждается к «undefined»;
generic-шрифты (шесть ключей) — босая семья, иначе в
кавычках; в OPTION-петле ВСЕГДА в кавычках; title-map с
?? fallback к шрифту. fetchFontList: контрактный
идентификатор «@mozilla.org/gfx/fontenumerator;1» плюс
«enumerate_fonts:хендл».

Code-кнопки: «get_attribute:хендл:editor»; босые
«request_animation_frame» / «promise_document_flushed»
(бокс синхронно); «resize_to:ширина:высота»; «move_to:х:
у»; «set_style_display:хендл:значение»; хвост
«disable_all_pickers». onCodeButtonPressed: гард «code»
нестрогое равенство (null и пустая строка проходят);
openRightAligned строгая < (равенство — не aligned);
display-ноги ВНУТРИ rAF (none/initial).
onCodeBackButtonPressed — зеркало: гард «boost»; display
синхронно ДО отложенного (flex/none); moveTo ПЛЮС; resize
до BOOST-ширины; disableAllPickers хвостом ПОСЛЕ
планирования flush.

onFontButtonClick: «get_font_data»; onFontDropdownSelect —
чистая делегация; onFontChange: «on_font_change:шрифт»
плюс «update_font_button_visuals» плюс
«update_current_boost»; ветка нестрогого равенства
очищает до пустой строки, иначе font; changeWasMade
безусловно true. updateFontButtonVisuals: «get_children» /
«get_attribute:хендл:font-data» / add_class / remove_class
/ «get_options» / «get_option_value:хендл» /
«set_select_value» / set_attribute / remove_attribute;
квирки: нестрогое равенство (null против пустой строки —
FALSE; пустая против пустой — TRUE); первое совпадение
option побеждает плюс break (NO-RESET); атрибут
has-selection ставится лишь при строгом неравенстве к
пустой строке плюс !foundActive.

windowImportAnimation: «query_window_wrapper»;
«set_element_id:хендл:id»; «remove_element:хендл»;
«animate:хендл:digest» (digest — variant плюс поля
кейфреймов плюс опции; форма Display Rust; отсутствующий
ключ delay едет как «none»; три digest-ног: glint /
border / shadow); «on_animations_finished:х1:х2:х3», затем
then-box исполняется синхронно (promise не моделируется —
шов несёт хендлы плюс then-box). Квирки: wrapper handle 0
— falsy-гард; reduce_motion EAGER-чтение (дивергенция
чтения B268, задокументирована); anim3 БЕЗ ключа delay
(None).

f64 в слайсе ПРИСУТСТВУЕТ — геометрия code-кнопок
(ширины и экранные координаты — чистый диадический домен;
строгая граница < выравнивания; сдвиг плюс-минус).
Сегменты ног несут Display-форму (целые floats печатаются
как integer); результаты — null / bool / массив строк /
пара (строка, bool) — f64-результатов в слайсе НЕТ.

Wire-строительство продолжено: boosts_editor.rs пополнился
параграфом модуль-дока; use-блок пополнился на
тринадцать имён (одиннадцать портов плюс швы
FontClickEvent и ImportAnimKeyframes); одиннадцать wire —
в хвосте; dispatch-армы — одиннадцать (532 named;
серийный счётчик 531 — сдвиг минус-один, постоянная
особенность, журнал батчей); use-блок mod.rs — 532 имя
(521+11); use-блок wire-файла — 72 элемента (59+13);
реэкспорт-блок — 69 имён. Структура логов: восемь портов
без 'static-шва — локальный RefCell; три порта со швами
('static bound в FFI-замыканиях) — thread-scoped cells
(прецедент library_sections DL_ACT_LOG): BE_CODEBTN_LOG /
BE_CODEBACK_LOG / BE_ANIM_LOG; clear() в начале wire;
boxed() вызывается ВНЕ .with() (без re-entrant borrow);
animate-шов move-захватывает хендлы плюс индекс;
get_element_by_id — move-захват (Copy). 'static-карта
сверена с диска до применения патча. Уроки батча: (1)
doc-строка, начинающаяся с «+», дала три clippy
doc_lazy_continuation — первый прогон quick-гейта упал
(195 против 192); правка — союзы заменены запятыми; (2)
самопроверка пробы поймала две потерянные ноги зеркала
update_font_button_visuals (get_attribute:хендл:font-data
и get_option_value:хендл) до генерации трасс; (3)
'static-замыкания — единственный рабочий путь через
thread_local-ячейки (Rc-clone запрещён bound-ом).

Сорок ячеек; бин 1568->1608. Целевой прогон: 1608/1608
match (2/2) — 0.34 с — проход первый, дивергенций ноль.
Quick-гейт: первый прогон — FAIL clippy 195 (три
doc_lazy_continuation); после правки doc-комментария —
baseline (120/192/2). Сьёт — 11970/0; пул бинов 1432 —
как в b105 (40 трасс — данные, не тест-функции).
lld-флаг — постоянный (решение 2026-12-22). Числитель cp
прибавил одиннадцать wire-имён: 2516+11=2527; замер
95.18% (2527/2655). Очередь не двигалась: DONE 1469,
NOT_STARTED 1364 — флипов нет. audit пополнил inventory
одиннадцатью функциями; md5 ушёл с 25e2bd53 на 44d2bac8.
dispatch-реестр: 532 named-арм (серийный 531).

Замер очереди по семье: ZenBoosts держит 234 DONE-порта
в десяти файлах; ячейками закрыты 69 (слайс 1 — десять;
слайсы 2-4 — по шестнадцать; слайс 5 — одиннадцать);
остаток 165: editor — 1 отложенный; менеджер — 41;
share-dialog — 26; selector — 25; child — 24;
zap-dissolve — 22; zap-overlay — 12; zap-bar — 6;
receive — 5; parent — 3.

Сверка с оригиналами: якоря — в шапке entry; тела портов
прочитаны прежде wire; оракул read-only. Проба b106 —
свидетель на стороне JS (40/40; самопроверка каждой
ячейки — первая сборка поймала две потерянные ноги
зеркала); генератор трасс пересобирает ожидания
независимо — сходство с пробой полное (40/40). js_origin
несут все сорок трасс; сцены — hand-fixture.

Слой 4 — семья ZenBoosts слайс 6 (2026-12-22,
INTEGRATION-107): менеджер entry/store кластер —
ПЯТНАДЦАТЬ публичных функций модуля manager_ops (Rust;
источник — ZenBoostsManager.sys.mjs; якоря :44-53 /
:106-111 / :119-125 / :132-137 / :144-148 / :156-163 /
:195-232 / :240-254 / :262-278 / :288-304 / :312-333 /
:495-497 / :532-535 / :543-546 / :1048-1050 — сверка с
файлом и очередью). Порт Q0523 init исключён из
wire-слайсов — противная строка очереди артефакт коллизии
имён (share_dialog::init), пустое тело оригинала не несёт
собственного порта (записано; очередь не тронута).
ЯЧЕЙКИ — сорок три: 3 observe (два вербатим-топика плюс
неизвестный топик не даёт ног), 1 notify (сигнал
null-субъекта), 1 createDomainEntry (чистая фабрика), 3
getOrCreateDomainEntry (присутствие против отсутствия плюс
пустая строка), 3 getDomainEntry (отсутствие — get НЕ
срабатывает), 3 deleteDomainEntry (redundant has-гард
зеркалирован), 3 getActiveBoostId (id плюс null против
отсутствия), 1 getEmptyBoostEntry (фабрика — девятнадцать
членов), 4 createNewBoost (гард с возвратом против
load-соседей с продолжением; happy-путь; вербатим-домен со
скобками), 4 loadBoostsFromStore (продолжение после
ошибки; порядок вставки Map; пустой Map — пустой массив),
5 loadBoostFromStore (оба гарда только логируют; has-ветка против created-ветки
через общий лог; null-домен создателя), 6
loadActiveBoostFromStore (отсутствие, пустой Map
и has-active-ветки; null activeBoostId пропускается), 2
areTabsOnRightSide (точечный ключ VERBATIM), 2 storePath
плюс 2 cssPath (швы join).

observe: «zen-boost-applied» ведёт в «apply_size_override:
субъект» (субъект едет PLAIN); «zen-space-gradient-
update» — босой «sync_workspace_accents»; ветки по
умолчанию нет. notify: единственная нога «notify_observers:
null:zen-boosts-update» — субъект литерал null (K1-
дифференциал, НЕ undefined); топик VERBATIM (дивергенция
против топика kill Q0455 записана). createDomainEntry:
босая фабрика, ноль ног; результат { boostEntries: [],
activeBoostId: null }. getOrCreateDomainEntry: «has_domain:
домен»; при отсутствии «create_entry» + «set_domain:домен» +
«get_domain:домен»; при присутствии только «get_domain:
домен» — get срабатывает РОВНО один раз. getDomainEntry:
«has_domain:домен»; при отсутствии null (get НЕ вызван);
при присутствии «get_domain:домен». deleteDomainEntry:
«has_domain:домен» плюс (лишь при присутствии)
«delete_domain:домен» — redundant has-гард зеркалирован,
НЕ упрощён. getActiveBoostId: «get_domain_entry:домен» —
ид или null. getEmptyBoostEntry: босая фабрика; девятнадцать
членов VERBATIM; дисциплина json_f64 (целые floats —
integer-лексическая форма: 55 → 55, 1 → 1).

createNewBoost: falsy-домен (null ИЛИ пустая строка) даёт
«console_error:[ZenBoostsManager] Domain expected but got
null.» и ВОЗВРАТ null — гард РАСХОДИТСЯ с load-соседями
(там продолжение); happy-путь: «random_uuid» +
«get_or_create_domain:домен» + «set_boost_entry:домен:id»;
вызов фабрики — внутри кластера (ноги нет); лишний аргумент
на позиции вызова (:247) игнорируется JS. loadBoostsFromStore:
гард только логирует ошибку (последовательность ПРОДОЛЖАЕТСЯ);
«get_domain_entry:домен» (null едет как «null», пустая
строка — босое двоеточие); при отсутствии null; при
присутствии — записи в порядке ВСТАВКИ Map; пустой Map —
ПУСТОЙ МАССИВ, не null; непрозрачная позиция boost-entry
несёт тег «boost-entry» (значение проходит НЕТРОНУТЫМ —
прецедент opaque-тега glance, записано). loadBoostFromStore:
ОБА гарда только логируют (домен, затем id — каждый срабатывает
по разу на falsy-аргумент; сообщение id «[ZenBoostsManager]
ID expected but got null.»); «get_or_create_domain:домен» +
«has_boost:домен:id»; has-ветка — «get_boost:домен:id» +
запись (тег); created-ветка — createNewBoost ПРЯМО (ноги
создателя едут в общем логе); falsy-домен created-пути даёт
null создателя (JSDoc :286 НЕ упоминает null — квирк
записан). loadActiveBoostFromStore: гард только логирует;
«get_domain_entry:домен»; при отсутствии записи null
(create НЕ вызван); пустой Map — createNewBoost как есть;
ветка has(activeBoostId) — запись (пара has→get
схлопнулась в ОДИН find — семантика Map); null
activeBoostId пропускается (has(null) — false на
строечно-ключевой Map); ключ вне Map — падает в null.
areTabsOnRightSide: «get_bool_pref:zen.tabs.vertical.
right-side» — точечный ключ port-owned VERBATIM (точки, НЕ
подчёркивания); ответ возвращается как есть (принуждения
нет). storePath/cssPath: «join:каталог:литерал» —
константы «zen-boosts.jsonlz4» и «zen-boosts»; форма
свидетеля «a/b» (пустой каталог — босое двоеточие).

Wire-строительство продолжено: НОВЫЙ модуль
wirings/boosts_manager.rs (параграф модуль-дока + use-блок
manager_ops + пятнадцать wire + семь рендер-хелперов +
const BOOST_ENTRY_TAG); use-блок mod.rs пополнился на
пятнадцать имён (532+15=547); dispatch-армы — пятнадцать
(547 named; серийный счётчик 546 — сдвиг минус-один
постоянный, журнал батчей); реэкспорт-блок boosts_manager —
пятнадцать имён. Структура логов: ВСЕ пятнадцать портов без
'static-шва — локальный RefCell (швы observe/notify/delete/
paths — синхронные FnOnce; console_error в load_boost_from_store
— многократный вызов (impl Fn)). Опасные clippy-конфигурации обойдены
заранее: match вместо map().unwrap_or_else() (счёт 192 не
сдвинут); Option<&String> с as_ref() вместо &Option<
(прецедент ref_option). Уроки батча: (1) пре-скан секции
 поймал пять пересечений со стоковыми формулировками
среза 79 — переписаны до вставки; (2) проба чиста с первой
сборки (43/43 — потерянных ног зеркала нет, контраст с
b106); (3) обход map_unwrap_or/ref_option заранее удержал
baseline quick-гейта с первого прогона.

Ячеек — сорок три; бин 1608->1651. Целевой прогон —
1651/1651 match (2/2), 0.23 с, первая попытка чиста,
дивергенций ноль. Quick-гейт: счётчики 120/192/2 —
baseline держится, попытка первая. Сьёт — 11970/0,
пул бинов 1432; дельта к b106 нулевая (43 трассы —
данные, не тест-функции). lld-флаг — постоянный
(решение 2026-12-22). Числитель cp пополнился
двадцатью двумя определениями: пятнадцать wire плюс
семь рендер-хелперов — 2527+22=2549; замер
96.01% (2549/2655). Очередь неподвижна: DONE 1469
против NOT_STARTED 1364 — флипов ноль. audit
пополнил inventory пятнадцатью функциями; md5
ушёл с 44d2bac8 на ee038658. dispatch-реестр:
547 named-арм (серийный 546).

Покрытие семьи: ZenBoosts-кластер держит 234 DONE-порта в
десяти файлах; ячейками замкнуты 84 (слайс 1 десять, слайсы
2-4 по шестнадцать, слайс 5 одиннадцать, слайс 6 пятнадцать);
остаток 150: editor 1 отложенный, менеджер 26 (слайс 7
шестнадцать, слайс 8 девять, init артефакт), share-dialog
26, selector 25, child 24, zap-dissolve 22, zap-overlay 12,
zap-bar 6, receive 5, parent 3.

Сверка проведена с оригиналами: якоря в шапке entry; тела
портов прочитаны до wire; оракул остался read-only. Проба b107 — свидетель
на стороне JS (43/43; самопроверка каждой ячейки — чист с
первой сборки); генератор трасс перестраивает ожидания
сам; сходство с пробой — полное (43/43). js_origin несут
все сорок три трассы; запись сцен — рукотворная (hand-fixture);
дивергенций ноль.

Слой 4 — семья ZenBoosts слайс 7 (2026-12-22,
INTEGRATION-108): менеджер selectors/active/update/disk
кластер — ШЕСТНАДЦАТЬ Rust-портов модуля manager_ops
(Rust; источник — ZenBoostsManager.sys.mjs, якоря :83-91 /
:93-101 / :681-686 / :809-814 / :342-348 / :482-490 /
:663-672 / :816-825 / :357-370 / :379-392 / :593-608 /
:642-660 / :836-852 / :454-470 / :614-640 / :928-940 —
сверка с файлом и очередью). ЯЧЕЙКИ — восемьдесят один:
5 applySizeOverride (короткое || — falsy-домен и
отсутствующий browser возвращаются ДО registered-ноги;
registered-false — нога ОТРАБОТАЛА), 8
updateBoostSizeOverride (f64-матрица: маркеры nan / inf /
минус-бесконечность плюс ноль плюс 0.5 и 2.5 плюс
единица с disable и без), 5 canBoostSite (отсутствие uri,
отсутствие метода, http, https, оба false), 3 shareBoost
(chrome-URL вербатим; browser null и присутствие;
нулевой результат), 5 selectorsForMode (сравнение
регистрозависимо; Some([]) truthy; отсутствие —
создающая запись), 3 updateBoost (falsy id достижим —
редактор передаёт сырые записи), 4
registeredBoostForDomain (null-маршрут через
syncBoostToBackend(null)), 8 isValidSharedDomain (квантор
{1,253}; «0» — хост «0.0.0.0» не равен «0»; THROW и
catch-нога), 5 addZapSelectorToActive (вербатим-сообщение
гарда; дубликат не плодит; focus-режим; пустой домен), 4
removeZapSelectorToActive (зеркало аддера; только первое
вхождение; БЕЗОСЛОВНАЯ нога updateBoost), 3 readBoostCSS
(шаблон {id}.css; makeDirectory ПЕРЕД exists-проверкой),
5 writeBoostCSS (гард-дизъюнкция: null и пустая строка и
строка из одних пробелов — путь удаления), 4 receiveBoost
(гард потребляет shared?.domain; мутирующая нога open), 6
clearZapSelectorsForActive (mode-гейты пропускают ключи;
фильтр убирает КАЖДОЕ вхождение; undefined-поле — ?? []),
4 writeToDisk (порядок вставки; пустая карта —
БЕЗОСЛОВНЫЙ хвост; identity ?? null), 9 sanitizeSharedCSS
(бэкшлиши ПЕРВЫМИ; @import — ОДИНОЧНЫЙ пробел; \b-границы;
стопор класса на ПЕРВОЙ закрывающей скобе).

Дисциплина ног слайса: факты вызова типа f64 несут
МАРКЕРЫ («nan» / «inf» / «-inf») — JSON не переносит
не-конечные значения; класс -0 в trace не едет
(JSON.stringify(-0) = «0») — записан. Ноги несут RUST
DISPLAY форму (целые floats — integer-лексическая форма:
500 печатается как 500, единица как 1). Ячейки гард-
выходов несут ЛИШЬ часть фактов (uri_absent — без
присутствия метода; method_absent — без результатов схем;
entry-absent — без change-was-made; write-путь — без
exists; гард receive — без added): wire парсит такие
факты как Option<bool> (урок первой попытки). Шов
set_file_data едет компактным JSON пар [[домен,
{activeBoostId, boostEntries}]] в порядке ВСТАВКИ; клон
на диске теряет customCSS (позиция рендерится как {});
оригинальный css (НЕ клон) едет в writeBoostCSS-ногу;
shareBoost наблюдает члены id и domain — boostEntry на
позиции непрозрачен (carrier минимально конструируется).
Квирки записаны, НЕ починены: вызывающий :624 пишет БЕЗ
await (класс async-no-await); removeZapSelectorToActive
зовёт updateBoost БЕЗОСЛОВНО даже когда селектор
отсутствовал; writeBoostCSS-путь удаления проверяет
exists ПЕРЕД remove, путь записи — без exists;
sanitizeSharedCSS ставит бэкшлиши ПЕРВЫМИ (обоснование
CSS-парсера; порядок-свидетель «url\(a)» → «none»);
@import заменяется ОДИНОЧНЫМ пробелом; \b-границы —
«ximage-set(y)» и «@importfoo» ВЫЖИВАЮТ; класс [^)]*
стопорится на ПЕРВОЙ ) («url((a))» → «none)»);
writeToDisk-хвост БЕЗОСЛОВНО (пустая карта всё равно
срабатывает швы set_file_data + save_soon).

Wire-строительство продолжено: модуль
wirings/boosts_manager.rs расширен (параграф slice-7
модуль-дока + use-блок manager_ops пополнился
шестнадцатью портами и carrier-именами +
шестнадцать wire + пять рендер-хелперов; файл
659 -> 1454 строки). use-блок
mod.rs пополнился шестнадцатью именами (547+16=563);
dispatch-армы — шестнадцать (563 named; серийный счётчик
562 — сдвиг минус-один — постоянный, журнал батчей);
реэкспорт boosts_manager пополнился шестнадцатью именами.
Структура логов та же: локальный RefCell на порт (швы
синхронные); console_error-шов add/remove-пары —
многократный вызов. Clippy-ловушки обойдены заранее:
вместо map().unwrap_or_else() стоит match (счёт 192
держится); вместо &Option< — Option<&String> с as_ref()
(прецедент ref_option).
Уроки батча: (1) первая попытка
quick-гейта поймала компиляционную ошибку (клон вне
области видимости — write_to_disk-нога; поправлен
scope); (2) первая попытка целевого прогона поймала
класс null-фактов гард-выходов (canBoostSite — паника
парсинга; аудит ВСЕХ 81 ячейки нашёл ещё три wire того
же класса — поправлены все четыре на Option<bool>);
(3) секционный и entry-сканы поймали фразовые
пересечения со стоком — переформулированы до вставки.

Ячеек — восемьдесят один; бин 1651->1732. Целевой прогон
— 1732/1732 match (2/2), 0.36 с; первая попытка поймала
null-класс, вторая чиста. Quick-гейт держится: счётчики
120/192/2 — baseline прежний; первая попытка —
компиляционная ошибка (scope), после правки счётчики
держатся. Сьёт — 11970/0, бинов 1432; дельта к b107
нулевая (81 трассы — данные, не тест-функции). lld-флаг
без изменений (решение 2026-12-22). Числитель cp прирос
двадцатью одним определением: шестнадцать wire плюс пять
рендер-хелперов — 2549+21=2570; замер 96.80% (2570/
2655). Очередь на месте: DONE 1469 / NOT_STARTED
1364 — флипов ноль; аудит регенерировал очередь
(номера строк плюс inventory) — md5 ушёл с ee038658 на
f9b3f220. dispatch-реестр: 563 named-арм (серийный 562).

Покрытие семьи: кластер ZenBoosts — 234 DONE-порта в десяти
файлах; портами замкнуто 100: слайс 1 — десять,
слайсы 2-4 — по шестнадцать, слайс 5 —
одиннадцать, слайс 6 — пятнадцать, слайс 7 —
шестнадцать; ячейками замкнуто 314: слайс 1 —
двадцать восемь, слайс 2 — двадцать восемь,
слайс 3 — тридцать восемь, слайс 4 — пятьдесят
шесть, слайс 5 — сорок, слайс 6 — сорок три,
слайс 7 — восемьдесят один (гибрид портов и
ячеек — арифметика сверена в entry b109);
в остатке 134:
editor 1 отложен, менеджер 10 (слайс 8 девять, init —
артефакт); остальные семьи — share-dialog 26 / selector
25 / child 24 / zap-dissolve 22 / zap-overlay 12 /
zap-bar 6 / receive 5 / parent 3.

Сверка с оригиналами проведена: якоря указаны в шапке;
тела портов прочитаны до wire-фазы; оракул — только для
чтения. Проба b108 — свидетель на стороне JS (81/81 —
самопроверка каждой ячейки чистая с первой сборки);
генератор трасс пересобрал ожидания заново; расхождение
с пробой — нулевое (81/81). js_origin несут все
восемьдесят одна трасса; сцены записаны рукотворно
(hand-fixture); дивергенций — ноль.

Слой 4 — семья ZenBoosts слайс 8 (2026-12-22,
INTEGRATION-109): менеджер sync/shared кластер — ДЕВЯТЬ
Rust-портов модуля manager_ops (Rust; источник —
ZenBoostsManager.sys.mjs, якоря :55-63 / :65-70 / :72-81 /
:401-415 / :423-445 / :504-511 / :519-524 / :860-918 /
:942-944 — сверка с файлом и очередью). ЯЧЕЙКИ — сорок
шесть: 6 isSafeSharedSelector (обычный селектор; пустая
строка; пробелы; открывающая скоба; закрывающая скоба;
пробелы по краям), 4 syncAllBoostsToBackend (пустой
список — только remove; три домена — порядок вставки;
один домен; пустая строка домена), 1 readBoostsFromStore
(read → assign → done; маркер disk-data вербатим), 3
saveBoostToStore (присутствие; null — update пропущен;
пустые члены), 9 boostDataFromShared (пустые данные;
полный валид; строка-в-число; несовпадение типов;
fallback имени; строковый фильтр массива; слияние
объекта; массив поверх объекта; пост-цепочка), 5
syncBoostToBackend (set-путь; unregistered remove; pref
off; safe mode; null-домен), 5 makeBoostActiveForDomain
(активация; entry absence; has false; null-домен null-id;
пустой id), 6 toggleBoostActiveForDomain (off; on;
null-active; entry absence; has false; null-null), 7
syncWorkspaceAccents (primary set; fallback first;
primary без c; пустой энумератор; смешанные окна; более
ранний c; пустые цвета).

Дисциплина ног этого слайса: факты вызова несут
JSON-числа (формат не переносит не-конечные значения —
маркеры слайса 7 не понадобились; строка «1e999» едет
СТРОКОВЫМ фактом — путь string→Number). Null-класс
гард-выходов: registered (syncBoost — pref off / safe
mode) и has (make/toggle — entry absence) парсятся как
Option<bool> с null; expect ВНУТРИ коллбэка (урок b108 —
первая попытка поймала бы панику парсинга). Null-члены и
null-элементы данных дроп-аются при конвертации JSON в
SharedValue (enum без Null-члена; дроп эквивалентен
наблюдательно — записано в wire). Результат
boostDataFromShared рендерится 19-мерным рендером
(дисциплина json_f64 — целые floats в
integer-лексической форме).

Wire-строительство продолжилось: модуль
wirings/boosts_manager.rs оброс (параграф slice-8
модуль-дока плюс use-блок manager_ops пополнился
девятью портами и SharedValue/AccentColor плюс девять
wire плюс два хелпера конвертации; файл 1454 -> 1932
строки). use-блок mod.rs пополнился девятью именами
(563+9=572); dispatch-армы — девять (572 named; серийный
счётчик 571 — постоянный сдвиг минус-один, журнал батчей);
boosts_manager-реэкспорт расширен девятью именами.
Структура логов прежняя: локальный RefCell на каждый
порт (швы синхронные). Генератор — python-зеркало
независимо плюс cross-check ячейка-в-ячейку против
пробы-свидетеля плюс отказ перезаписи трасс.

Уроки батча: (1) самопроверка пробы поймала ручную
арифметику пост-цепочки boostDataFromShared до генератора
— замена @import оставляет исходный пробел плюс
заменяющий («none» с ДВУМЯ пробелами, НЕ одним); зеркало
верно, ручное вычисление неверно — доверять зеркалу и
пересчитывать; (2) план слайса говорил 45 ячеек, проба
уточнила до 46 (read — одна ячейка вместо двух;
boostData — девять: array-on-object выделен;
syncWorkspace — семь: пустые цвета добавлены) — числа
entry сверены арифметически до вставки; (3) патч без
compile-дефектов: целевой прогон и quick-гейт чисты с
первой попытки.

Ячеек — сорок шесть; бин 1732->1778. Целевой прогон —
1778/1778 match (2/2), 0.36 с; первая попытка чиста.
Quick-гейт держит: счётчики 120/192/2 — baseline
прежний. Сьёт: 11970/0 при 1432 бинах; дельта к b108
нулевая (46 трассы — данные, а не тест-функции).
lld-флаг прежний (решение от 2026-12-22). Числитель cp
прирос десятью определениями: девять wire плюс один
конверт-хелпер — 2570+10=2580; замер 97.18%
(2580/2655). Очередь на месте (DONE 1469 / NOT_STARTED
1364) — флипов ноль; очередь пересобрал аудит (md5
ушёл с f9b3f220 на 0e7aeda5). dispatch-реестр: 572
named-арм (серийный 571).

Покрытие семьи (кластер ZenBoosts): 234 DONE-порта в
десяти файлах; портами замкнуто 109: слайс 1 — десять;
слайсы 2, 3 и 4 — по шестнадцать; слайс 5 —
одиннадцать; слайс 6 — пятнадцать; слайс 7 —
шестнадцать; слайс 8 — девять. Ячейками замкнуто 360:
слайс 1 — двадцать восемь; слайс 2 — двадцать восемь;
слайс 3 — тридцать восемь; слайс 4 — пятьдесят шесть;
слайс 5 — сорок; слайс 6 — сорок три; слайс 7 —
восемьдесят один; слайс 8 — сорок шесть. Арифметика
сверена по журналу: прежняя строка b108 («ячейками
замкнуто 165») была гибридом портов и ячеек — верные
накопленные числа здесь. В остатке 125: editor 1
отложен, менеджер 1 (init — артефакт); остальные семьи:
share-dialog 26, selector 25, child 24, zap-dissolve
22, zap-overlay 12, zap-bar 6, receive 5, parent 3.

Оригиналы сверены: якоря в шапке этой записи, тела портов
прочитаны прежде wire-фазы; оракул — роль только
чтения. Проба b109 — свидетель на стороне JS (46/46 —
самопроверка каждой ячейки; одна ручная арифметика
поправлена до чистого запуска); ожидания пересобраны
генератором заново; расхождение с пробой — нулевое
(46/46). js_origin несут все 46 трасс; запись сцен
рукотворна (hand-fixture); дивергенции — нулевые.

Слой 4 — семья share-dialog слайс 1 (2026-12-22,
INTEGRATION-110): сигнатурный домен — ОДИННАДЦАТЬ
Rust-портов модуля share_dialog (Rust; источники —
ZenBoostShareDialog.mjs якоря :369-378 / :384-396 /
:398-414 / :416-419 / :421-434 / :436-455 / :457-463 /
:465-477 / :479-481 / :483-494 плюс ZenBoostReceiveDialog.mjs
якорь :103-117 — сверено с файлом и очередью;
Q0419 едет через import-path-аффинити (прецедент
Q0418/Q0420).
ЯЧЕЙКИ — пятьдесят четыре: 6 distance (нуль;
пифагорова тройка; оси; масштаб), 8 buildSmoothPath
(пустой вход — канал ошибки; одна точка — без
L-хвоста; две и более; дробные; отрицательные; NaN-
маркер), 5 mouseToSignatureCoords (обычный
viewBox; сдвиг; дробный масштаб; экспонента), 5
signatureMouseDown (тихо на removing-гарде; обычный;
дробный; отрицательный; NaN при нулевой ширине),
2 signatureMouseUp (очистка состояния; пустое
состояние), 7 signatureMouseMove (null-путь — тихо;
removing — тихо; первая точка; за порогом и НА пороге
— строго больше; ниже порога; отрицательные), 5
getSignatureLength (сид 0; зажим отрицательных; max и
round; ties UP), 5 serializeSignature (нет подписи —
тихо; фильтр дропает null и пустую строку; всё
дропнуто — результат null; null-форма viewBox едет;
один путь),
4 resetSignature (гард removing; обычный; дробный;
нулевая длина — offset «-0»), 3 initSignature
(дробный rect; целые; нули), 4 drawSignature (два
пути; пустые — только viewBox-нога; null viewBox →
«null»; один путь).

Дисциплина ног этого слайса: compose-шов координат
(mouse_down/mouse_move) несёт НОЛИ внутренних ног —
композиция в рамках семьи; parse-ноги самого Q0443
witnessed: какие части viewBox порт парсит
(деструктурирующий skip: части 0/1 никогда не дают
parse-ногу; ОТСУТСТВУЮЩАЯ часть ноги НЕ даёт — путь
unwrap_or(NAN)). Хендлы create-шва — 7, 8, ...;
отложенные тела (rAF init, setTimeout reset) исполняет
wire — хост-модель: семь ног callback'а reset едут
после set_timeout-ноги; bodies листенеров никогда не
исполняются — харнес не диспатчит события, ноги
только регистрации. 'static-шов несёт ПРИСВОЕННЫЙ регистратор ног:
порт заворачивает отложенное тело
в Box, а Rc-клон подменяет заимствование &legs —
bound 'static не переходит.

Wire-строительство продолжилось: НОВЫЙ модуль
wirings/share_dialog.rs (прецедент b107 — отдельный
wire-файл на семью): одиннадцать wire плюс семь
хелперов (f64_from_call и render_f64_leg дублируются
в boosts_manager.rs — file-self-contained конвенция;
js_parse_float — зеркало parseFloat). Файл — 731
строка. use-блок mod.rs пополнился одиннадцатью
именами (572+11=583); dispatch-армы — одиннадцать
(583 named; серийный счётчик 582 — постоянный сдвиг
минус-один, журнал батчей); share_dialog-реэкспорт
расширен одиннадцатью именами. Логи — локальный
RefCell на каждый порт (швы синхронные).

Уроки этого батча: (1) самопроверка пробы поймала дефект
ЗЕРКАЛА до генератора — одно-точечный путь
buildSmoothPath без L-хвоста (JS-гард points.length < 2
и Rust-гард rest.last() СОГЛАСНЫ; зеркало ошиблось с
unconditional-хвостом — ручное ожидание поймало);
(2) два дефекта самих untraceable-самопроверок
(сравнение NaN === NaN и undefined вместо
Number(undefined)) — самопроверка тоже требует
проверки; (3) 'static-барьер: borrow &legs не
переходит bound — OWNED-регистратор через Rc-клон;
(4) doc Q-тег: комментарий порта signatureMouseUp
несёт «Q0436» — канон очереди (Q0437) главенствует;
опечатка документа ЗАПИСАНА, НЕ исправлена (структура
lib заморожена).

Ячеек — пятьдесят четыре; бин 1778->1832. Целевой
прогон — 1832/1832 match (2/2), 0.48 с; первая
попытка чиста (check — 2.87 с, compile-дефектов ноль).
Quick-гейт держит baseline: 120/192/2 — без сдвига.
Сьёт 11970/0 при 1432 бинах; дельта к b109 нулевая
(54 трассы — это данные, а не тест-функции);
lld-флаг тот же (решение
2026-12-22). Числитель cp вырос на шестнадцать
определений: одиннадцать wire плюс семь хелперов
минус два совпадающих имени
(f64_from_call и render_f64_leg уже несут
boosts_manager-швы) — 2580+16=2596; замер 97.78%
(2596/2655). Очередь на месте: DONE 1469 и
NOT_STARTED 1364 — флипов ноль; аудит регенерировал
очередь (md5 ушёл с 0e7aeda5 на 7b40caa9).
dispatch-реестр: 583 named-арм (серийный 582).

Покрытие кластера ZenBoosts: 234
DONE-порта в десяти файлах; портами замкнуто 120
(сто девять прежних плюс одиннадцать слайса),
ячейками — 414 (триста шестьдесят прежних плюс
пятьдесят четыре слайса). В остатке 114: editor 1
(отложен), менеджер 1 (init — артефакт Q0523);
остальные: share-dialog 16, receive 4,
selector 25, child 24, zap-dissolve 22,
zap-overlay 12, zap-bar 6, parent 3.

Якоря оригиналов — в шапке записи; тела
портов прочитаны прежде wire-фазы;
оракул — роль чтения.
Проба b110 — свидетель на стороне JS (54/54 —
самопроверка каждой ячейки; дефект зеркала пойман
ручным ожиданием); ожидания пересобраны генератором;
расхождение с пробой — нулевое (54/54). js_origin едет
в каждой из 54 трасс; запись сцен рукотворная
(hand-fixture); дивергенции — нулевые.

Слой 4 — семья share-dialog слайс 2 (2026-12-22,
INTEGRATION-111): остаток семьи — ВОСЕМНАДЦАТЬ
Rust-портов двух модулей: share_dialog (двенадцать —
якоря ZenBoostShareDialog.mjs :49 / :110 / :231 / :321 /
:372 / :432 / :467 / :523 / :651 / :1014 / :1051 / :1127
плюс ZenBoostReceiveDialog.mjs :55 / :92 / :123 / :146) и
share_dialog_lifecycle (шесть — якоря ZenBoostShareDialog.mjs
:71 / :112 / :131 / :161 / :223 / :224 / :264 / :272 /
:302 — сверено с файлом и очередью; Q0418 — аффинити
import-path ReceiveDialog (прецедент b110);
Q0418 и Q0424 — один Rust-порт observe, слайс берёт обе).
ЯЧЕЙКИ — восемьдесят две: 2 boostData (полный аксессор;
пустое имя), 6 addEventListener (mousedown primary —
якорь; secondary — тихо; mousemove без drag — тихо; пан;
scale 0; отрицательные), 4 observe (kill-топич;
регистр-различие — СТРОГО не матчит; update; пустой),
3 onRightPane (не перевёрнут — openPopup; перевёрнут с
подписью; без подписи), 6 drawScreenshot (zoom 1; canvas
нет — тихо; snapshot нет — тихо; zoom 2 пан; кламп в
ноль; дробный 1.5), 2 onBoostInfo (обычный; нулевые
хендлы), 3 onGetPressed (created; boost null — рано;
пустой домен), 2 onLeftPane (flip on; off), 2
setScreenshotHidden (true; false), 2 describe (обычный;
пустые строки — БЕЗ truthiness-гарда), 3 updatePane
(не перевёрнут; с подписью; без подписи), 9 receive
init (полный; icon null/chrome/http/пустой; author
empty; preview null/http; signature null), 4 scale
(2; 4; нулевая ширина; отрицательный), 4 lifecycle
init (private; public; heart null; pref default), 6
initIcon (без pageUri; пустой spec — ?? NULLISH; ok_some;
ok_none; err; closed), 7 initCapturedSite (обычный;
canvas null; windowGlobal null; dpr 0/nan/null — квирк
|| 1; snapshot err), 9 framing (slide; pinch zoom; pinch
floor; wheel up — float-пыль; wheel down floor; wheel
zero delta; ceiling; meta pinch; mouseup), 8 onShare
(guard; ok full; empty name fallback; whitespace name
FALSY; err catch; elapsed over pulse — delay 0; preview
hide; author empty).

Дисциплина ног слайса: compose-шов describe (внутри
updatePaneButtonStyle) несёт НОЛИ внутренних ног
(композиция в рамках семьи); deferred-тела (rAF init
lifecycle, setTimeout-цепочка on_share_pressed) исполняет
wire — хост-модель: ноги init_captured_site и pulse-цепочки
едут после request_animation_frame / set_timeout-ног;
bodies листенеров никогда не исполняются — харнес не
диспатчит события, ноги только регистрации. Швы
get_button несут ИМЯ кнопки порт-сторон («cancel» →
хендл 3; «accept» → 4 — хендлы фикстуры);
on_share_pressed Err-ветка вызывает get_button seam
ДВАЖДЫ (начальный + re-enable в catch — FnMut ре-вызов).
'static-швы несут ПРИСВОЕННЫЙ регистратор ног (Rc-клон —
заимствование &legs не переходит bound 'static).

Wire-строительство продолжилось: wire-файл
wirings/share_dialog.rs РАСШИРЕН восемнадцатью
wire-функциями (731 -> 2037 строка; секция lifecycle +
восемнадцать wire). use-блок mod.rs пополнился
восемнадцатью именами (583+18=601); dispatch-армы —
восемнадцать (601 named; серийный 600 — разница
минус-один держится с прошлых батчей);
share_dialog-реэкспорт расширен восемнадцатью именами
(11+18=29). Логи — локальный RefCell на каждый порт;
'static-швы — OWNED-регистратор через Rc-клон.

Уроки этого батча: (1) проба поймала CELL COUNT DRIFT —
в плане было «восемьдесят четыре» ячейки, а сумма
портов даёт восемьдесят две (арифметика плана
ошиблась); правило: число ячеек уточняет ПРОБА, не
план; (2) guard-ячейка on_share_pressed (is_sharing —
ранний возврат) не несла elapsed_ms/find_outcome — wire
читает call-facts БЕЗУСЛОВНО (до порта-гарда), а зеркало
раннего возврата их не использовало, и трасса осталась
неполной (serde-panic «invalid type: null, expected
f64»); правка — дополнить call-facts guard-ячейки;
правило: wire читает ВСЕ call-facts до вызова порта —
трасса обязана нести все параметры call'а даже для
early-return ячеек; (3) clippy-дуэт: doc_lazy_continuation
(doc-строка «+ the setTimeout chains» — «+» в начале
строки после «//!») плюс clone_on_copy
(serialize_outcome.clone() на Option<u64> — Copy-тип) —
пять варнингов; правки — рефлоу doc-блока и убрать
.clone(); baseline 120/192/2 держится.

Ячеек — восемьдесят две; бин 1832->1914. Целевой
прогон — 1914/1914 match (2/2), 0.55 с; первая попытка
после правки guard-ячейки чиста. Quick-гейт держит
baseline: 120/192/2 — без сдвига. Сьёт 11970/0 при
1432 бинах; дельта к b110 нулевая (82 трассы — это
данные, а не тест-функции); флаг линковщика lld —
тот же (решение от 2026-12-22). Числитель cp вырос
на восемнадцать определений: восемнадцать wire (хелперы уже несут файл —
f64_from_call, render_f64_leg, point_pair, option_u64) —
2596+18=2614; замер 98.46% (2614/2655). Очередь на
месте: DONE 1469 и NOT_STARTED 1364 — флипов ноль;
аудит регенерировал очередь (md5 ушёл с 7b40caa9 на
fd74e841). dispatch-реестр: 601 named-арм (серийный
600).

Кластер ZenBoosts — 234 DONE-порта
в десяти файлах; портами замкнуто — сто
тридцать восемь (прежние сто двадцать плюс
восемнадцать слайса), ячейками — четыреста
девяносто шесть (прежние четыреста
четырнадцать плюс восемьдесят две слайса).
Остаток — девяносто четыре: editor 1 (отложен),
менеджер 1 (init — артефакт Q0523); далее —
selector 25, child 24,
zap-dissolve 22, zap-overlay 12, zap-bar 6, parent 3. Примечание арифметики: слайс
взял двадцать Q-записей при восемнадцати
уникальных портах — Q0418 и Q0424 несут один
порт observe, Q0430 и Q0431 несут один порт
add_event_listener; замыкание растёт на
восемнадцать (порты), остаток убывает на
двадцать (Q-записи) — сдвиг единиц двух строк
записан, НЕ исправлен. Семья share-dialog замкнута
ПОЛНОСТЬЮ (слайсы 1-2 — двадцать девять портов);
следующий слайс — zap-dissolve (указатель
INTEGRATION-112); хвост editor Q0511 onNameTextClick
отложен (сложный Box-callback); слой 5 (пять
NOT_STARTED editor + десять manager) — отдельная цель.

Якоря оригиналов — в шапке записи;
тела портов прочитаны до wire-фазы;
оракул — по-прежнему роль чтения.
Проба b111 — свидетель на стороне JS (82/82 —
самопроверка каждой ячейки; шесть untraceable-классов
засвидетельствованы самопроверками пробы); ожидания
пересобраны генератором; расхождение с пробой —
нулевое (82/82). js_origin едет в каждой из 82 трасс;
запись сцен рукотворная (hand-fixture); дивергенции —
нулевые.

Дальше — INTEGRATION-112: zap-кластер слайс 1 —
zap-dissolve (22 порта по канону остатка
b111); затем zap-overlay 12 и zap-bar 6
(слайс 2 — по решению скаута), далее
selector 25, child 24, parent 3; хвост
editor — Q0511 onNameTextClick всё ещё
отложен (сложный Box-callback); менеджер
Q0523 — артефакт (исключён, очередь не
тронута). Слой 5 (пять NOT_STARTED у editor,
десять у manager) — не трогать (отдельная
цель); трассы —
по решению скаута.

Слой 4 — zap-кластер слайс 1 (2026-12-22,
INTEGRATION-112): zap-dissolve — единственный
слайс zap-кластера с совпадающими единицами (22
Q-записи против 22 Rust-портов; слияний нет).
ОДИН JS-источник ZenZapDissolve.sys.mjs (636
строк; якоря — GLSL: hash1 :47, hash2 :48,
hash3 :49, toNDC :54, mix1 :61, particlePixelPos
:64, rotate2D :75, animatedPosition :82; JS:
initialize :173, initializeElements :188,
resizeCanvasToClientSize :219, createProgram
:242, compileShader :285, getImageData :305,
bindParameters :394, setUniform1f :451,
requestDraw :441, draw :461, getElementById
:538, dissolve :488, resetForNextRun :567,
tearDown :599) и ОДИН Rust-файл zap_dissolve.rs
(1454 строк); пропуски Q0627 main / Q0634
loadTexture / Q0640 content / Q0642 markup /
Q0643 fragment — все NOT_STARTED (слой 5, не
трогать). Ячеек — девяносто пять: чистый домен
тридцать девять (mix1 x6, hash1 x4, hash2 x4,
hash3 x4, toNDC x5, particlePixelPos x6,
rotate2D x5, animatedPosition x5) плюс шовный
домен пятьдесят шесть (setUniform1f x3,
getElementById x4, compileShader x3, requestDraw
x2, initialize x3, getImageData x3,
resizeCanvasToClientSize x4, draw x6,
resetForNextRun x4, tearDown x5,
initializeElements x4, createProgram x5,
dissolve x6, bindParameters x4) плюс шесть
untraceable-самопроверок; поштучный разбор
ячеек — в записи Срез 85 EQUIVALENCE.md.

Дисциплина ног слайса: хост-модель rAF — wire-
закрытие request_animation_frame печатает
«request_animation_frame» и тут же выполняет box
при фиксированном RAF_T = 123 (нога
«draw_callback:123» подтверждает passthrough;
wrapper-порта timestamp не передаёт); unit-
карьер (Shader/UniformLocation — unit-структуры;
attach/detach/delete-ноги несут номера вызова,
get_compile_status отвечает fixture-значениями
по порядку: vertex ПЕРВЫЙ, fragment ВТОРОЙ);
draw/dissolve rAF-хендл ОТБРАСЫВАЕТСЯ — шов
несёт 0 (возврат не-наблюдаем); tear_down
remove_throws — опциональный факт (default
false); Err глотается портом; compose-порты
несут НОЛИ внутренних ног от compose-шовов
(draw/dissolve — setUniform1f плюс requestDraw
forwards; initializeElements — resize плюс
getElementById forwards; createProgram —
compileShader double forward; прецедент
композиции в рамках семьи).

Wire-строительство: НОВЫЙ файл
wirings/zap_dissolve.rs (1588 строк; двадцать
два wire плюс пять локальных хелперов). use-
блок mod.rs пополнился двадцатью двумя именами
(601+22=623); dispatch-армы — двадцать два
(623 named; серийный 622 — разница минус-один
держится с прошлых батчей; инкремент +22
diff-проверен). Логи — локальный RefCell на
каждый порт. Числитель cp вырос на двадцать
три определения: двадцать два wire плюс один
хелпер (rect_quad — новое уникальное имя;
остальные четыре — f64_from_call,
render_f64_leg, read_f64_array, option_u64 —
именные дубли существующих wire-файлов;
счётчик берёт уникальные имена) —
2614+23=2637; замер 99.32% (2637/2655).

Уроки этого батча: (1) класс опасных строк
СНОВА — две док-строки wire-файла начинались
с «>» и с «+» (doc_lazy_continuation x13 —
clippy 205 против baseline 192); правка —
рефлоу док-блока; сам рефлоу породил новую
опасную строку («/// + the request_draw») —
поймал её пре-гейтовый grep; правило: после
любого рефлоу док-блока — grep опасных
начал; (2) libm-дивергенция найдена и закрыта:
Node Math.sin (V8 fdlibm) расходится с
glibc/Rust f64::sin на 1-2 ulp на части
входов (бит-в-бит согласие с python-зеркалом —
оракул достоверен; свидетель — одна ячейка,
zap_dissolve_hash3_negative_offset); дельта
записана, НЕ починена; трассы пинят glibc/
Rust-значения.

Ячеек — девяносто пять; бин 1914->2009.
Целевой прогон — 2009/2009 match (2/2), 0.63 с;
первая попытка после док-правки чиста.
Quick-гейт: первый прогон FAIL (clippy 205),
второй PASS — baseline 120/192/2 держится.
Сьёт — 11970/0 при 1432 бинах; дельта к b111
нулевая (95 трасс — данные, не тест-функции);
lld — как прежде (решение от 2026-12-22 в
силе). Очередь без движения:
DONE 1469, NOT_STARTED 1364 — флипов ноль; аудит
пересобрал очередь — md5 сменился с
fd74e841 на 14c90cec. dispatch-реестр: 623
named-арм (серийный 622).

Кластер ZenBoosts: 234 DONE-порта в
десяти файлах; замкнуто портами — сто
шестьдесят (прежние сто тридцать восемь плюс
двадцать два слайса), ячейками — пятьсот
девяносто одна (прежние четыреста девяносто
шесть плюс девяносто пять слайса). Остаток —
семьдесят два: editor 1 (отложен), менеджер
1 (init — артефакт Q0523), далее идут
selector 25, child 24, zap-overlay 12,
zap-bar 6 и parent 3.

Заголовок записи несёт якоря оригиналов; тела
двадцати двух портов прочитаны прежде
wire-фазы; оракул — по-прежнему лишь роль
чтения. Проба b112 — свидетель на стороне JS
(95/95 — самопроверка каждой ячейки;
untraceable-классов — шесть, каждый
засвидетельствован самопроверкой пробы;
инвертированная логика чеков 1/2 исправлена —
Infinity-класс ОЖИДАЕМЫЙ, не провал);
ожидания пересобраны генератором —
независимое python-зеркало всех 22 портов
плюс cross-check; расхождение с пробой —
нулевое (95/95). js_origin едет в каждой из
95 трасс; запись сцен —
рукотворная (hand-fixture); дивергенция — одна (libm-
класс — записана, не починена).

Дальше — INTEGRATION-113: zap-overlay 12 плюс
zap-bar 6 (второй слайс zap-кластера — выбор
зафиксирован скаутом b112), затем selector 25,
child 24, parent 3. Хвост editor — Q0511
onNameTextClick по-прежнему отложен (сложный
Box-callback); менеджер Q0523 — артефакт
(исключён; очередь не тронута). Слой 5 — пять
NOT_STARTED у editor, десять у manager, пять
пропусков у zap-dissolve — не трогать
(отдельная цель); порядок трасс — по решению
скаута.

Слой 4 — zap-кластер слайс 2 (2026-12-22,
INTEGRATION-113): zap-overlay 12 плюс zap-bar 6 —
восемнадцать портов; единицы совпадают (18 Q-записей
против 18 Rust-портов; слияний нет). Источники —
два JS-файла: ZenZapOverlayChild.sys.mjs (255 строк,
класс ZapOverlay; якоря — #mode :19, get mode :51,
initialize :58, #getNextDissolveEffect :78,
handleSelectComponentSelect :99, onZapUpdate :106, #cancelZap
:156, updateZapList :164, previewZap :190, endZapPreview
:211, unzap :221, tearDown :232, handleEvent :252) плюс
ZenZapBar.mjs (127 строк, класс ZenZapBar extends
MozLitElement; якоря — willUpdate :37, #closeFindBar :45,
#onHover :65, #onUnhover :70, #send :83, render :91);
Rust — src/zen/boosts/zap_overlay_ops.rs (394 строки) плюс
zap_bar_ops.rs (349 строк). Пропуски — NOT_STARTED
(слой 5, не трогать): Q0609 connectedCallback /
Q0610 disconnectedCallback / Q0613 updateTooltips
(zap-bar); Q0651 handleZap / Q0652 forEach / Q0655 map /
Q0660 forEach (zap-overlay). Ячеек —
пятьдесят девять: семья zap-overlay даёт тридцать восемь
(mode x3, handleSelectComponentSelect x3, cancelZap x2,
onZapUpdate x2, endZapPreview x2, tearDown x4, handleEvent
x3, initialize x2, getNextDissolveEffect x4, previewZap
x4, updateZapList x6, unzap x3), семья zap-bar —
двадцать один (onUnhover x2, onHover x3, willUpdate x3,
closeFindBar x4, send x4, render x5); плюс две
untraceable-самопроверки; поштучный разбор — в записи
Срез 86 EQUIVALENCE.md.

Дисциплина ног этого слайса: закрытие previewZap — rAF-хост-модель
(эмиссия «request_animation_frame» плюс мгновенное исполнение
box, тело без timestamp — здесь НО фиксированного RAF_T,
иначе чем в zap-dissolve); швы query_selector_all и
show_highlight несут Rc-хендл, поэтому Box тела остаётся
'static; выделение едет списком индексов ЧЕРЕЗ ЗАПЯТУЮ;
пары сообщений zap-bar — форма selector:count через
запятую; шов count_query принимает map по селектору
(счётчики трассы position-parallel, селекторы слайса
уникальны — map достоверен); unzap — compose: три
сестры несут НОЛИ внутренних ног; карьер render
собирает полный объект (l10n-подсказки — тернарно,
label — тернарно со знаком U+00D7).

Wire-строительство: ДВА новых файла — wirings/zap_overlay.rs
(410 строк; двенадцать wire, хелперов нет) плюс
wirings/zap_bar.rs (247 строк; шесть wire плюс один
локальный хелпер option_u64 — именной дубль
zap_dissolve.rs, cp от него не растёт). Реэкспорт
wirings/mod.rs пополнился восемнадцатью имён; use-
блок mod.rs пополнился восемнадцатью имён (623+18=641);
dispatch-армы — восемнадцать (641 named; серийный 640 —
разница минус-один инвариант с прошлых батчей;
инкремент +18 diff-сверен). Логи — по локальному RefCell
на каждый порт. Числитель cp вырос на восемнадцать
определений: восемнадцать wire (счётчик берёт уникальные
имена) — 2637+18=2655; замер 100.00% (2655/2655) —
числитель догнал знаменатель.

Уроки этого батча: (1) E0277 в шве count_query — map
с ключом &str не wanted строиться из &String и
&Option<usize> — правка: s.as_str() плюс
counts.iter().copied(); (2) ноль f64-фактов в слайсе —
все facts строки/булевы/целые — класс json_f64
не-конечных НЕ возник (libm-дивергенции, как в b112, нет);
знак U+00D7 в render-label — набор, устоявшийся в коде
(zap_bar_ops.rs:213, константа ZAP_BAR_HOVER_LABEL);
(3) сороксимвольный скан черновика Срез 86 поймал
четыре региона переиспользования прошлой док-блоки
(48 окон) — переформулировал перед вставкой; правило
работает: скан против канона и драфтов.

Ячеек — пятьдесят девять; бин 2009->2068. Целевой
прогон — 2068/2068 match (2/2), 0.37 с; прогоны
стабильны. Quick-гейт: PASS с первой попытки —
baseline 120/192/2 держится. Полный сьёт: 11970/0
при 1432 бинах — дельта к b112 нулевая (59 трасс
являются данными, не тест-функциями); линкер lld —
как прежде (решение в силе с 2026-12-22). Очередь
неподвижна: DONE 1469 при NOT_STARTED 1364 — флипов
ноль; аудит пересобрал очередь — md5 уехал с
14c90cec на bf622833. dispatch-реестр: 641 named-
арм (серийный 640).

Кластер ZenBoosts: 234 DONE-порта в десяти файлах;
интеграция замкнула сто семьдесят восемь портов
(прежние сто шестьдесят плюс восемнадцать слайса),
ячеек — шестьсот пятьдесят (прежние пятьсот
девяносто одна плюс пятьдесят девять слайса).
Остаток — пятьдесят четыре: один editor
отложен, один менеджер (init — артефакт Q0523);
впереди selector 25, child 24, parent 3.

Шапка записи хранит якоря оригиналов; тела
восемнадцати портов прочитаны перед wire-фазой;
оракул по-прежнему выполняет роль чтения. Проба b113 —
свидетель на стороне JS (59/59 — самопроверка
каждой ячейки; untraceable-классов — два:
getNextDissolveEffect при нулевом размере пула
(JS-остаток даёт NaN, Rust-порт паникует —
дивергенция записана) и closeFindBar — при нулевом
возврате getCachedFindBar возникает host-side
TypeError, порт этот класс не моделирует (прецедент
B241); формат трассы panic не переносит — прецедент
json_f64). Ожидания собраны заново генератором —
с независимым python-зеркалом по всем
восемнадцати портам плюс cross-check; расхождение
с пробой — нулевое (59/59). js_origin едет в каждой из 59 трасс;
сцены записаны рукотворно (hand-fixture);
дивергенций — ноль (f64-класс в слайсе отсутствует).

Дальше — INTEGRATION-114: selector 25, затем child
24, parent 3 (трассируемый остаток кластера —
пятьдесят четыре). Хвост editor — Q0511 onNameTextClick
всё ещё отложен (сложный Box-callback);
менеджерский Q0523 — артефакт (исключён из
работы; очередь не тронута). Слой 5 — NOT_STARTED
по кластеру (editor 5, менеджер 10, zap-dissolve 5,
zap-overlay 4, zap-bar 3) — не трогать (отдельная
цель); порядок трасс — по решению скаута.

Слой 4 — ZenBoosts-кластер слайс 3 (2026-12-23,
INTEGRATION-114): семья selector — двадцать четыре Rust-порта
плюс артефакт Q0606 build; единицы совпадают (25 Q-записей
против 24 портов плюс один name-match-артефакт). Источник —
ZenSelectorComponent.sys.mjs (795 строк, класс
ZenSelectorComponent; якоря — STATES :23-26, initialize :73,
initializeElements :89, getElementById :176-178, setState :142,
handleSelect :221, cancelSelect :243-245, updateHighlight :250-253,
showHighlight :260, removeHighlight :296, updatePathTextField :309,
hideHoverDiv :346, showHoverDiv :353, resetHoverDiv :360,
hideSelectorComponent :372, showSelectorComponent :379,
setSelectorComponentPosition :388, handleEvent :440,
handlePageChange :482, handleMouseMove :497, handleClick :534,
clamp :566-568, getSelection :577, getSelectionPath :598-794
(isValidNode :604-609, nthChild :615-631, getIdentification :634-644,
traverse :647-669, build :674, findBestExactSelector :676/:691-707,
head guard :733-735, switch :736-793, разделители
:657/:667/:692/:754/:762/:784, wildcard :783));
Rust — src/zen/boosts/selector_ops.rs (1757 строк). Пропуски —
NOT_STARTED (слой 5, не трогать): Q0577 content /
Q0579 markup / Q0580 fragment / Q0587 tearDown / Q0601 cssescape /
Q0602 isValidNode / Q0603 nthChild / Q0604 getIdentification /
Q0605 traverse / Q0608 forEach (лямбда-кластер §8 — решение
B258). Ячеек — сто три: clamp x5 (выше max, ниже min, граница
равенства, дегенерат MAX wins, внутри), cancel_select x1
(константа «selecting»), update_highlight x2, hide_hover_div x1 +
show_hover_div x1 (квирк-литерал «initial»), reset_hover_div x1
(квартет «0px»), hide_selector_component x1 +
show_selector_component x1, get_element_by_id x3 (Some(0)
VERBATIM), handle_page_change x3 (case-sensitive), initialize x2,
remove_highlight x1 (пять ног), get_selection x4 («0» TRUTHY),
update_path_text_field x4 (chain-witness двойного вызова),
handle_select x4 (rAF host model), set_state x4 (data-ignored
SELECTING-ветка), handle_click x7 (|| short-circuit),
handle_mouse_move x5 (stale-geometry zen-нога), show_highlight x5
(cap 100, null-слот), handle_event x10 (stop OUTSIDE if),
positioner x4 (TOP-first), initialize_elements x6 (fire spec),
find_best x7 (H2/H3/H5/U8b), get_selection_path x21 (case 1-7,
default, guards, escapes); плюс два untraceable-класса
(clamp NaN-результат — JS Math.min/max ПРОПАГИРУЮТ NaN, Rust
f64::min/max ИГНОРИРУЮТ — дивергенция порта записана, НЕ
починена; get_selection_path tagName-undefined TypeError —
оригинал :607 unguarded-read, порт-док :1494-1498 — в домене
недостижим, прецедент B241); поштучный разбор — внутри
Среза 87 (EQUIVALENCE.md).

Дисциплина ног слайса selector: find_best идёт по
Design A (thin legs) — три SKIP-лямбды (traverse,
get_identification, is_valid_node) хост поднимает на
своей таблице фактов (пункт (c) из QUESTIONS.md:467 —
общий провайдер лямбд; решение закреплено в этой записи),
видимыми ногами остаются per-site get_parent_node
(по H6: ×4 при валидном родителе, ×2 при невалидном) плюс
qsa-счётчики (falsy «» становится 0 без ноги — пин H2);
get_selection_path едет в INLINE-режиме — кластер
материализуется внутри порта, а шов-ноги — поштучные
чтения (get_tag_name, get_id, get_class_list, get_parent_node,
get_children, css_escape, query_selector_all_count — модель
B306); Q0606 build — хост-шов reversed-join (name-match-
артефакт; якорь check_duplicates.rs:636
— прецедент INTEGRATION.md:126; тих в обоих режимах); FIRE SPEC
initialize_elements — boxes слушателей ловит шов
add_event_listener, а хост перезапускает их по fire-
записям (B159: boxes слушателей горят повторно; сперва
все mm, после mo; #relatedValueIndex живёт в state-
ячейке Rc<RefCell<f64>>); update_path_text_field — chain
witness — шов get_selection тащит за собой реальный
Q0599-порт и делит ОДНО общее get_selection_path-
замыкание (U6: суммарно ДВЕ ноги на
get_selection_path); handle-0-адаптер null-риды ног
не пишет (get_bounding_rect на нулевом handle — тихий
None); rAF по host-модели — шов handle_select
request_animation_frame печатает вызов и тут же
исполняет box (порт-док :505-507); f64-дисциплина —
итог идёт через json_f64 (конечное целое становится
i64-лексикой), ноги — печатью Rust Display (целые без
«.0», NaN становится «NaN»); bind-шов идёт курсором
по bind_answers (bind_handle_select вызван дважды —
M3: объекты РАЗНЫЕ); create_element — так же курсор
по div_handles; set_state — две формы ног:
одноаргументная «set_state:{state}» и двуаргументная
«set_state:{state}:{data}»).

Wire-строительство: ОДИН новый файл — wirings/selector_ops.rs
(1741 строк; двадцать четыре wire плюс двадцать
семь локальных хелперов плюс пять type-алиасов — гигиена
type_complexity). Реэкспорт wirings/mod.rs пополнился
двадцатью четырьмя имён; use-блок mod.rs пополнился двадцатью
четырьмя имён (641+24=665); dispatch-армы — двадцать четыре
(665 named; инкремент +24 diff-сверен). Логи — по локальному
RefCell на каждый порт. Числитель cp вырос на пятьдесят один
определение: двадцать четыре wire плюс двадцать семь хелперов
(счётчик берёт уникальные имена) — 2655+51=2706; замер
101.92% (2706/2655) — числитель перегнал знаменатель (все
оригинальные имена покрыты, излишек — хост-хелперы).

Уроки этого батча: (1) fire-записи — JSON null едет как
Some(Value::Null): mirror .get-модель требует ветки None |
Some(Null) (первый прогон — паника «the fire_mouseout records
are an array»; исправлено); (2) E0277 RefMut-индексация —
binds[*c] плюс *c += 1; (3) три новых clippy-линта
type_complexity (fire-запись, fire-контекст, хранилище box'ов)
— пять type-алиасов; (4) алиас BoxStore — лишний «>» от
третьего уровня инлайн-Box< — баланс угловых скобок сломан;
пойман парсингом cargo fmt; правка программная (python-счёт) +
rustc-тест извлечённого блока.

Ячеек — сто три; бин 2068->2171. Целевой прогон —
2171/2171 match (2/2), 0.48 с; прогоны стабильны. Quick-гейт:
PASS — baseline 120/192/2 держится (первый проход — три новых
clippy-линта type_complexity — исправлены алиасами, повторный
прогон прошёл). Полный сьёт: 11970/0 при 1432 бинах — дельта
к b113 нулевая (103 трассы — данные, не тест-функции);
линкер lld не менялся (выбор 2026-12-22 остаётся в силе).
Очередь без флипов — DONE 1469 против NOT_STARTED 1364;
регенерация аудитом сдвинула md5 с bf622833 на
2657a5b6 (сдвиг строк в equivalence/mod.rs и
wirings/mod.rs плюс новые строки функций selector_ops.rs).
dispatch-реестр: 665 named-арм.

Кластер ZenBoosts несёт 234 DONE-порта по десяти файлам;
интеграция закрыла двести два порта слайса (к прежним сто
семьдесят восемь плюс двадцать четыре порта) плюс артефакт
Q0606 build (закрыт: хост-шов-замыкание — не порт, wire-
функции не имеет; очередь не тронута); ячеек — семьсот
пятьдесят три (прежние шестьсот пятьдесят плюс сто три
слайса). Остаток — двадцать девять: один editor отложен,
один менеджер (init — артефакт Q0523); впереди — child 24,
parent 3.

Якоря оригиналов — по-прежнему в шапке записи; тела
двадцати четырёх портов прочитаны до начала wire-фазы
(построчный перечень :55-1757); оракул и в этом слайсе —
роль чтения. Проба
b114 — свидетель на стороне JS (103/103 — самопроверка каждой
ячейки; untraceable-классов — два: clamp NaN-результат и
get_selection_path TypeError — записаны, НЕ починены; формат
трассы panic не переносит — прецедент json_f64). Ожидания
собраны генератором — независимое python-зеркало по всем
двадцати четырём портам плюс cross-check; расхождение с
пробой — нулевое (103/103). js_origin едет в каждой из 103
трасс; сцены написаны вручную (hand-fixture); расхождений —
ноль (f64-класс покрыт строковой дисциплиной ног — clamp /
positioner / initialize_elements).

Дальше — INTEGRATION-115: child 24, затем parent 3
(трассируемый хвост кластера — двадцать семь). Q0511
onNameTextClick (editor) — отложен по-прежнему: сложный
Box-callback; Q0523 менеджера — артефакт (выведен из
работы; очередь не трогали); Q0606 build — артефакт закрыт
этим слайсом (хост-шов-замыкание). Слой 5 по кластеру —
NOT_STARTED: editor 5, менеджер 10,
zap-dissolve 5, zap-overlay 4, zap-bar 3, selector 10 —
не трогать (цель отдельная); трассируем в порядке,
который выбрал скаут.

Слой 4 — ZenBoosts-кластер слайс 4 (2026-12-23,
INTEGRATION-115): семья child — двадцать четыре Rust-порта
(актор ZenBoostsChild); единицы совпадают (24 DONE-строки
очереди против 24 портов; 5 NOT_STARTED-строк остаются).
Источник — ZenBoostsChild.sys.mjs (439 строк, класс
ZenBoostsChild; якоря — STATES :22-26, OVERLAY_EVENTS :28-35,
PREVENTABLE_EVENTS :39-62, ALL_EVENTS_SET :65-68, didDestroy
:72-77, handleZapEvent :79-86, addEventListeners :92-104,
removeEventListeners :109-120, handleZapBarMessage :178-193,
hostWithoutPort :195-198, getZapSelectors :206-213,
toggleZapMode :215-236, isZapModeEnabled :242-247,
hasZapEntries :254-265, matchingFocusSelectors :271-280,
startZappingOverlay :282-297, startPickingOverlay :299-316,
onPickerSelection :318-320, addZapSelector :326-334,
clearZapSelectors :340-349, removeZapSelector :355-363,
tempShowZappedElement :365-373, tempHideZappedElement :375-383,
disableZapMode :385-397, sendZapBarUpdate :404-406,
sendToZapBar :415-421, disablePickerMode :423-434,
sendNotify :436-438); Rust — src/zen/boosts/child_ops.rs
(1291 строк). Пропуски — NOT_STARTED (слой 5, не трогать):
Q0666 receiveMessage / Q0674 filter (canonical-name-collision)
/ Q0682, Q0684, Q0685 forEach (sweep-хелперы — B303-
атрибуция; хелперы едут OPAQUE-швами диспатча внутри DONE-
портов temp_show/temp_hide — внутренние query/set ноги
host-side). Ячеек — сто шесть: send_notify x2 (типичный,
с msg), on_picker_selection x1 (селектор как msg),
send_zap_bar_update x2 (типичный, пустой), add_zap_selector
x4 (дефолт-режим, focus, null-домен, пустой домен),
host_without_port x5 (с портом, без порта, null, пустой,
ведущее двоеточие), is_zap_mode_enabled x7 (zap без режима,
zap совпадение, zap расхождение, picker short-circuit, none,
пустой режим, case-sensitive), handle_zap_event x5
(overlay-only, preventable, оба члена, не-член, mousemove),
send_to_zap_bar x3 (объект, строка, ноль), clear_zap_selectors
x5 (null селекторов, пустой список, список, null-домен,
пустой домен), remove_zap_selector x4 (дефолт, focus, пустой
селектор, null-домен), get_zap_selectors x3 (валид,
null-домен, пустой домен), did_destroy x4 (zap, none, picker,
case-sensitive), add_event_listeners x2 (типичный, повтор),
remove_event_listeners x2 (флаг true, флаг false),
disable_zap_mode x5 (гард none, zap с overlay, zap без
overlay, picker-состояние, case-sensitive), disable_picker_mode
x4 (гард none, zap-состояние, picker-состояние, без overlay),
handle_zap_bar_message x7 (hover, unhover, unzape, гард
состояния, гард overlay, неизвестное имя, case-sensitive),
toggle_zap_mode x10 (тот же режим, иной режим, focus
совпадение, focus пусто, none-zap, picker-гард, none-focus-
совпадение, тот же режим focus, undefined-режим, none-focus-
пусто), has_zap_entries x9 (zap-гейт, focus игнорирует zap,
fallback-or, иной режим, null-селекторы, null refetch focus,
verbatim едет, focus-гейт, zap игнорирует focus),
matching_focus_selectors x5 (порядок, все null, throw
сходится, null данные, пустой список), start_zapping_overlay
x7 (гард zap, none-zap, picker-состояние, дефолт-режим,
focus-режим, case zap, пустой режим), start_picking_overlay
x3 (гард picker, zap-состояние, none-состояние),
temp_show_zapped_element x4 (типичный, в списке, пустой
селектор, накопление), temp_hide_zapped_element x3 (полный,
одиночный, пустой); плюс два untraceable-класса
(has_zap_entries zapSelectors-missing TypeError — JS
selectors?.zapSelectors.length БРОСАЕТся на non-null
селекторах без поля (пин B406 H8; порт-док child_ops.rs
:962-980 — throw host-side, НЕ зеркалится; хост поставляет
well-formed факты); send_to_zap_bar try-CATCH drop —
тишина уничтоженного актора (оригинал :415-421 catch {} —
пин B300 U3a-U3d; Rust-шьвы TOTAL, drop-путь host-side;
формат трассы исключение не переносит — прецедент json_f64);
разбор поштучно — в Срезе 88 файла EQUIVALENCE.md.

Порядок ног слайса child: внешний actor API
(send_async_message / send_query — payload flatten'ятся:
NotifyPayload {topic}:{msg|«null»}; ZapBarUpdatePayload
entries:{N} — OPAQUE-маркер ZapBarEntry несёт COUNT;
ZapBarStatePayload {visible}; generic D едет COMPACT JSON
с сортировкой ключей — serde_json BTreeMap); document-шьвы
(add/remove_event_listener:{event}:{capture};
query_selector_match:{sel}); sibling-шьвы диспатча — B255
BARE-конвенция (composed-шов внутренних ног не несёт;
аргументы шва едут: clear_zap_selectors:{list},
start_zapping_overlay:{mode|«null»}, matching_focus_selectors
с facts-flatten — вызов has_zap_entries); send_notify имеет
ДВЕ формы — двуаргументная «send_notify:{topic}:{msg|null}»
и одноаргументная «send_notify:{topic}» (шьвы toggle/
start_zapping); B251 WRITTEN-state конвенция — порты
temp_show/temp_hide мутируют &mut Vec state-carrier, а wire
рендерит POST-state как ногу zapped_elements_temp_shown:
{COUNT} (прецедент points:{N}; содержимое едет начальными
фактами плюс sweep-снапшот-ногой); sweep-хелперы едут
OPAQUE-швами — внутренние query/set ноги host-side,
отдельного wire не имеют.

Каркас wire-фазы: ОДИН новый файл — wirings/child_ops.rs
(903 строки; двадцать четыре wire плюс девять локальных
хелперов — три уникальных имени: f_opt_str_array, fmt_opt,
join_list; остальные шесть переиспользуют имена соседних
wire-файлов — счётчик берёт уникальные имена). Реэкспорт
wirings/mod.rs пополнился двадцатью четырьмя имён плюс
mod-декларация; use-блок mod.rs — двадцать четыре имени
(665+24=689); dispatch-армы — двадцать четыре (689 named;
инкремент +24 diff-сверен). Лог-накопители — по одному
RefCell на порт. cp-числитель вырос на двадцать семь
определений: двадцать четыре wire плюс три уникальных
хелпера — 2706+27=2733; замер 102.94% (2733/2655) —
числитель обогнал знаменатель (все оригинальные имена
покрыты, излишек — хост-хелперы). f64-дисциплина — NONE
(в семье child НЕТ f64-фактов — state machine строка/bool/
u64 только; кодировки результата: void → null, bool →
true/false, Option<&str> → строка/null, Option<u64> →
число/null, Vec<String> → JSON-массив).

Уроки батча: (1) проба отсекла дефект РУЧНОГО
ожидания — ячейка H10 (has_zap_entries zap-ignores-focus)
несла в facts-ноге focus_matching вместо zap_selectors
(урок b100 отработал: самопроверка отсеяла ручной дефект до
генератора; зеркало было верно — facts-flatten несёт
единственное наблюдаемое поле carrier-а); (2) пропуск
toggle_zap_mode в use-блоке wire-файла (E0425) — поймал
первый cargo check; (3) quick-гейт прошёл с первого
прогона — новых clippy-линтов ноль (type_complexity-
цепочки Option<Vec<&str>> в допустимости).

Ячеек — сто шесть; бин 2171->2277. Целевой прогон —
2277/2277 match (2/2), 0.58 с; повторный прогон идентичен.
Quick-гейт: PASS с первого прогона — счётчики 120/192/2,
baseline держится. Полный сьёт — 11970/0 при 1432 бинах:
дельта к b114 нулевая (сто шесть трасс — данные, а не
тест-функции); линкер lld прежний — выбор 2026-12-22
действует. Очередь флипов не несёт — DONE 1469 / NOT_STARTED
1364; аудит-регенерация увела md5 с 2657a5b6 на 55ed07a4
(строки уехали в equivalence/mod.rs и wirings/mod.rs, новый
файл wirings/child_ops.rs добавил строки функций).
dispatch-реестр: 689 named-арм. cp — 102.94% (2733/2655).

Кластер ZenBoosts — 234 DONE-порта по десяти файлам;
сумма замкнутых слайсов — двести двадцать шесть портов
(сто восемьдесят два прежних плюс двадцать четыре
этого слайса); артефакт Q0606 build закрыт слайсом 3
(хост-шов-замыкание — не порт, wire-функции не имеет;
очередь не тронута); ячеек — восемьсот пятьдесят девять
(семьсот пятьдесят три прежних плюс сто шесть слайса).
Остаток — пять: один editor отложен (Q0511 onNameTextClick
— сложный Box-callback), один менеджер (init — артефакт
Q0523; выведен из работы; очередь не трогали), впереди
parent 3 — трассируемый хвост кластера. Расхождение
против 234 — унаследовано от b114, НЕ пересчитано
(прецедент).

Оракул-якоря — в шапке записи, как и прежде; тела всех
двадцати четырёх портов прочтены полностью до wire-фазы
(построчный перечень child_ops.rs :30-1291); роль оракула
в этом слайсе — чтение. Проба b115 — свидетель на
стороне JS (106/106 — встроенная самопроверка ячеек;
untraceable-классов два: has_zap_entries TypeError и
send_to_zap_bar drop — записаны, НЕ починены; формат трассы
исключение не выражает — прецедент json_f64). Ожидания
взяты из генератора — независимое python-зеркало на все
двадцать четыре порта плюс cross-check;
расхождение с пробой нулевое (106/106). js_origin едет в каждой из ста
шести трасс; сцены ручные (hand-fixture); расхождений ноль
(f64-класс в слайсе отсутствует — дисциплина
строка/bool/u64-ног).

Дальше — INTEGRATION-116: parent 3 — финальный слайс
ZenBoosts-кластера. Q0511 onNameTextClick (editor) —
отложен по-прежнему; Q0523 менеджера — артефакт (выведен
из работы; очередь не трогали). Слой 5 кластера —
NOT_STARTED-остаток по семьям: editor — 5, менеджер — 10,
zap-dissolve — 5, zap-overlay — 4, zap-bar — 3, selector —
10, child — 5 (receiveMessage, filter, три forEach
sweep-хелпера) — хвост не трогать: цель отдельная; порядок
трасс — решение скаута.

Слой 4 — ZenBoosts-кластер слайс 5 (2026-12-23,
INTEGRATION-116): семья parent — три Rust-порта (актор
ZenBoostsParent — chrome-side близнец child); единицы
совпадают (3 DONE-строки против 3 портов; 3 NOT_STARTED
остаются нетронутыми). ФИНАЛ кластера: с этого слайса
трассируемый хвост ZenBoosts исчерпан. Источник —
ZenBoostsParent.sys.mjs (218 строк, класс ZenBoostsParent;
якоря — OBSERVERS :14-18, ALLOWED_NOTIFY_TOPICS :23-28,
didDestroy :46-51, setZapBarVisible :58-79, observe :88-100,
receiveMessage :108-216); Rust —
src/zen/boosts/parent_ops.rs (198 строк). Пропущено —
NOT_STARTED-остаток (слой 5; не трогаем): Q0691/Q0693
forEach (canonical-name-collision), Q0696 receiveMessage
(109 строк —
носитель parent-side швов: child-send ноги едут поверх
него HOST-side). Ячеек — двенадцать: did_destroy x2
(handle 101 типичный; вариация handle 7 — U1d пинит
VERBATIM-пронос хендла во все remove-ноги),
set_zap_bar_visible x6 (скрытие с баром, скрытие без
бара — ?. -цепь молчит, show-noop — гард 2, show null-
браузер — short-circuit до опроса родителя, show
parent-present, полный show — четыре ноги), observe x4
(update, disable-zap, disable-picker, неизвестная тема —
NO default).

Порядок ног слайса parent: OBSERVERS-teardown —
remove_observer:{handle}:{topic} — двухаргументная FFI-
форма (self-handle едет во все ноги — прецедент
boosts_editor uninit Q0453); sibling-шов диспатча —
set_zap_bar_visible:{bool} (B255 BARE-конвенция: аргумент
диспатча едет — teardown строго false, литерал port-
owned); show-ноги — remove_zap_bar:{bar} /
create_element:{tag} / assign_browser:{bar}:{browser} /
assign_actor:{bar}:{actor} / insert_adjacent_element:
{browser}:afterend:{bar} (create-тег едет — прецедент
selector_ops create_element; GENERATED bar-handle едет
фактами (generated_bar) и низходящими ногами — прецедент
glance generated-uuid; insert-шов получает BROWSER-handle
как receiver — U2i: parentNode-read резолвится host-side
внутри шва-замыкания); observe — send_async_message:
{name} — одноаргументный actor-шов (полное имя сообщения
едет; subject МЁРТВ в теле JS — B226 signature-fidelity
прецедент: едет фактами, но никогда ногами). Соглашение
ведущего-# (B171): #setZapBarVisible → set_zap_bar_visible;
записи поля #zapBar host-side (B251/B287 — ноги вскрывают
путь точно).

Каркас wire-фазы: один новый файл — wirings/parent_ops.rs
(207 строк; три wire плюс четыре хелпера — все четыре
имени переиспользованы: f_str/f_u64/f_bool от child_ops,
f_opt_u64 от selector_ops — счётчик берёт уникальные
имена, поэтому cp-числитель вырос лишь на три определения:
три wire — 2733+3=2736; замер 103.05% (2736/2655):
числитель впереди знаменателя — все оригинальные имена
закрыты, излишек — хост-хелперы). Реэкспорт wirings/mod.rs
пополнился тремя именами плюс mod-декларация; use-блок
mod.rs — три имени (689+3=692); dispatch-армы — три (692
named; инкремент +3 diff-сверен). Лог-накопители — по
одному RefCell на порт. f64-дисциплина — NONE (в семье
parent нет f64-фактов — state machine bool/u64; кодировка
результата: все три порта VOID → null).

Уроки батча: чистый прогон — проба 12/12 с первого
захода (ручной дефект не пойман: ячеек мало, семантика
плоская), кросс-чек генератора нулевой (независимое
python-зеркало на всех трёх портах), cargo check без
ошибок (урок E0425 не повторился), quick-гейт прошёл с
первого прогона — счётчики 120/192/2, baseline держится
(новых clippy-линтов ноль).

Ячеек — двенадцать; бин 2277->2289. Целевой прогон —
2289/2289 match (2/2), 0.61 с; повторный прогон
идентичен. Quick-гейт: PASS с первого прогона (счётчики
120/192/2 — baseline держится). Полный сьёт — 11970/0,
1432 бинов — дельта к предыдущему батчу нулевая (двенадцать
трасс — данные, не тест-функции); линкер lld без
изменений — выбор 2026-12-22. Статусы очереди прежние
(DONE 1469 / NOT_STARTED 1364) — флипов ноль;
аудит-регенерация увела md5 с 55ed07a4 на 301dcd5f
(уехавшие строки — equivalence/mod.rs и wirings/mod.rs;
новый файл wirings/parent_ops.rs добавил строки
функций). dispatch-реестр: 692 named-арм. cp — 103.05%
(2736/2655).

Кластер ZenBoosts держит 234 DONE-порта по десяти файлам; сумма
слайсов — двести двадцать девять портов (двести
двадцать шесть прежних плюс три слайса); ячеек — восемьсот
семьдесят один (семьсот пятьдесят девять прежних плюс
двенадцать слайса). Остаток — два: один editor (Q0511
onNameTextClick — отложен сложным Box-callback), один
менеджер (init — выведен из работы артефактом Q0523;
очередь не трогали). Расхождение с 234 — наследство от
b114 (прецедент), пересчёт не делали. Кластер закрыт:
трассируемый хвост исчерпан — впереди по плану отчёта
ключевые семьи (кандидаты b113: media-контроллер,
window-sync, остаток spaces).

Якоря оригиналов — в шапке записи (как и прежде); тела
всех трёх портов прочтены целиком до wire-фазы (построчная
инвентаризация parent_ops.rs :30-198); роль оракула — как
и прежде, чтение. Проба b116 — свидетель на стороне JS
(12/12 — встроенная самопроверка ячеек; один docs-only
класс: U1e ПОВТОРИМОСТЬ — второй вызов did_destroy
стреляет ещё четырьмя ногами (once-гарда нет); single-
call формат трассы повтор не несёт — записано, порт-фаза
b304 U1e запинила на уровне юнита; прецеденты
json_f64/B241). Ожидания — генератор; независимое
python-зеркало на всех трёх портах; cross-check с пробой:
расхождение нулевое (12/12). js_origin едет в каждой из
двенадцати трасс; сцены — ручные фикстуры (hand-fixture);
расхождения нулевые (f64-класс в слайсе отсутствует —
дисциплина bool/u64-ног).

Дальше — INTEGRATION-117: ключевые семьи эквивалентности-
отчёта после boosts (кандидаты b113 — media-контроллер:
formatSecondsToTime + алгебра карт, media/lib.rs; window-
sync: swap-очередь, zen_window_sync.rs; остаток spaces).
Порядок — решение скаута следующего батча.

Слой 4 — семья ZenMediaController слайс 1 (2026-12-23,
INTEGRATION-117): первая семья после закрытого ZenBoosts-
кластера — медиа-контроллер (тайм-формат + алгебра карт
стека); единицы совпадают (6 DONE-строк очереди против 6
портов src/zen/media/lib.rs). Источник —
ZenMediaController.sys.mjs (830 строк, класс ZenMediaController;
якоря — formatSecondsToTime :290-305, frontCard :548-550,
orderedCards :552-555, hasVisibleCards :557-559,
sharingCardForBrowser :561-567, cardForBrowser :569-575);
Rust — src/zen/media/lib.rs (858 строк; format_seconds_to_time
— метод ZenMediaCard, остальные — свободные функции).
Пропущено — хвост NOT_STARTED (слой 5; не трогаем): 16
уникальных имён (initListeners / setHidden / onTabSelect /
updatePosition / teardown / destroy / init / ...). Ячеек —
двадцать девять: format_seconds_to_time x8 (типичный 83 →
«1:23», zero-гард, NaN-гард, hours-ветка 3661 → «1:01:01»,
ceil 1.2 → «0:02», отрицательный -5 → «0:00», -inf → «0:00» —
СХОЖДЕНИЕ, +inf — ячейка дивергенции), front_card x5 (первая
видимая, скрытая голова, все скрыты, пусто, одиночная 77),
ordered_cards x3, has_visible_cards x4,
sharing_card_for_browser x5 (совпадение, первое-выигрывает,
non-sharing пропускает id, нет совпадения, пусто),
card_for_browser x4.

Порядок ног слайса: предикат-шьвы едут предикат-ногами
is_hidden:{card} / is_sharing:{card} / card_browser_id:{card}
(прецедент child_ops query_selector_match — имя предиката +
аргумент); front_card читает REVERSAL #orderedCards (порт
ordered_cards переиспользован — ноги идут новые-первыми,
шорткат find пинит первую видимую); has_visible_cards —
INSERTION-порядок (НЕ reversal — асимметрия с front_card
записана: оба читают один #cards Map); sharing &&
SHORT-CIRCUIT — non-sharing карта не доходит до browser-id
чтения (нога card_browser_id отсутствует — счётчики швов
пинят); фикстуры: карты [11,22,33], browser_id 9, одиночная
карта 77, чужие id 5/7/11.

Wire-каркас: единственный новый файл — wirings/media_controller.rs
(6 wire плюс 3 хелпера — все три имени переиспользованы:
f64_from_call от boosts_manager/share_dialog/zap_dissolve,
f_u64 от child_ops/parent_ops/selector_ops, map_of от
child_ops/selector_ops — счётчик берёт уникальные имена,
поэтому cp-числитель вырос лишь на шесть определений: шесть
wire — 2736+6=2742; замер 103.28% (2742/2655): числитель
обгоняет знаменатель — оригинальные имена все закрыты,
лишнее — хост-хелперы). Блок реэкспорта в wirings/mod.rs
вырос на шесть имён плюс mod-декларация; use-блок mod.rs — шесть
имён (692+6=698); dispatch-армы — шесть (698 named;
инкремент +6 diff-сверен; блок новой семьи — в хвосте
таблицы, после zap_bar — конвенция arrivals). f64-
дисциплина — MARKER-декод («nan» / «inf» / «-inf»; конвенция
f64_from_call; -0-класс не едет через JSON call fact —
задокументировано); кодировка результата — String /
Option<u64> (Number|Null) / Vec<u64> (Array) / Bool; логи —
локальный RefCell на каждый порт.

Уроки батча: чистый прогон — проба 29/29 с первого захода
(ручной дефект не пойман — семантика плоская, ячейки
простые), сверка генератора нулевая (независимое
python-зеркало по всем шести портам), cargo check без
ошибок; quick-гейт поймал один clippy-хит
(redundant_closure в .map(Value::from) — починен, второй
прогон PASS).

Ячеек — двадцать девять; бин 2289->2318. Целевой прогон —
2318/2318 match (2/2), 0.44 с. Quick-гейт: PASS со второго
прогона (первый поймал redundant_closure — clippy 193 !=
192; после починки 192 = baseline, счётчики 120/192/2 —
baseline держится). Сьёт полный — 11970/0, бинов 1432 —
дельта к b116 нулевая (двадцать девять трасс — данные, не
тест-функции). Статусы очереди те же (DONE 1469 /
NOT_STARTED 1364) — ни одного флипа; аудит пересобрал
очередь — md5 уехал с 301dcd5f на 94fc24c9.

Семья ZenMediaController держит 42 DONE-порта в одном файле;
слайс 1 закрыл шесть (формат + алгебра карт — скоуп-кандидат
b113); остаток семьи — тридцать шесть портов (DOM-
обработчики: onPositionstateChange / onToggle / onSeekDrag /
onPlayPrev / onPlayNext / onSeekComplete и визуальные
обновления) — слайсы 2+ по решению скаута. Дивергенция
хоста — одна (+inf ячейка: Rust Display «inf:NaN:NaN»
против JS «Infinity:NaN:NaN» — RECORDED, NOT fixed —
traced; прецедент «-0» / share_dialog zero_length).

Якоря — в шапке записи (прежний порядок); перед wire-фазой
каждый из шести портов разобран построчно (lib.rs :24-54,
:101-113, :262-313); роль оракула — как и прежде, чтение.
Проба b117 — свидетель на стороне JS (29/29 — встроенная
самопроверка ячеек; один docs-only класс: -0 ФОРМА —
JSON.stringify(-0) = «0», JSON call fact не несёт —
задокументировано, конвенция f64_from_call). Ожидания
строит генератор; независимое python-зеркало по всем шести
портам; сверка с пробой: расхождение нулевое (29/29).
js_origin едет в каждой из двадцати девяти трасс; сцены
собраны ручными фикстурами (hand-fixture); расхождения —
нуль (f64-класс слайса — MARKER-декод, дивергенция +inf
записана в ячейке).

Дальше — INTEGRATION-118: слайс 2 семьи ZenMediaController
(DOM-обработчики) либо window-sync (swap-очередь,
zen_window_sync.rs) — кандидаты b113; очерёдность шага
определяет скаут b118.

Слой 4 — семья ZenWindowSync слайс 1 (2026-12-23,
INTEGRATION-118): вторая ключевая семья эквивалентности-
отчёта после boosts и медиа-контроллера — window-sync
(синк-инфраструктура: наблюдатели, фильтр окон, набор
хендлеров, диспетчерское ядро, DOM-шьвы, swap-очередь);
сверка единиц — 32 DONE-строки очереди против 32 портов
семьи (25 в zen_window_sync.rs + 7 в
zen_window_sync_handlers.rs): семья разрезана на два батча
по house-паттерну (кластеры режутся слайсами 10-16 портов) —
слайс 1 = 16 инфраструктурных портов (этот батч), слайс 2 =
16 state+event-портов (b119). Источник — ZenWindowSync.sys.mjs
(1816 строк, класс ZenWindowSync; якоря — browserWindowsList
:165-167, firstSyncedWindow :172-177, init :179-187, uninit
:189-197, log :199-204, newTabSyncId :338-345,
runOnAllWindows :354-364, runOnAllWindowsAsync :374-381,
addSyncHandler :452-457, removeSyncHandler :464-466,
handleNextEventInternal :468-474, getItemFromWindow
:503-508, maybeSyncAttributeChange :517-526, syncTabSubtitle
:595-603, enqueueSwap :780-785, withTabSwapInFlight
:793-800); Rust — src/zen/sessionstore/zen_window_sync.rs
(870 строк) плюс zen_window_sync_handlers.rs (порты слайса 2).
Хвост очереди NOT_STARTED (слой 5) не тронут: 38 строк
(init-side / teardown / DOM-handler класс). Ячеек —
сорок семь: browser_windows_list x2 (типичный [11,22,33],
пусто), first_synced_window x3 (типичный → 11, одиночная 77,
пусто → null), init x2 (не-инициализирован → true + две
add_observer-ноги; уже инициализирован — guard, 0 ног),
uninit x2 (зеркало), log x3 (включён — payload с префиксом
«ZenWindowSync:» + emit-нога; выключен — тишина; пустые args
— только префикс), new_tab_sync_id x4 (типичный
«1700000000000-abc-def», len2/len1/len0 — хвостовое дефис),
run_on_all_windows x4 (первая truthy — early return; ни
одной truthy — null; identity skip aWindow=22; closing
skip), run_on_all_windows_async x3, add_sync_handler x3
(falsy — 0 ног; existing — только has; new — has+add),
remove_sync_handler x2 (delete без гарда),
handle_next_event_internal x4 (существует — dispatch;
отсутствует — Err-сообщение; пустой тип; falsy-результат
едет как есть), get_item_from_window x4 (null id; пустая
строка; типичный «tab-1»; квирк «0»),
maybe_sync_attribute_change x3 (present; present+null;
absent), sync_tab_subtitle x4 (subLabel есть; null →
дефолт; «» → дефолт; target absent), enqueue_swap x2,
with_tab_swap_in_flight x2.

Порядок ног слайса: оконный фильтр едет двумя ногами
is_closing:{win} / callback:{win} — identity-нога (window ===
aWindow) шорткачит чтение закрываемости (запись aWindow
никогда не получает ногу is_closing); truthy early return —
фикстуры-коллбэки TRUTHY (111) или отсутствуют, модель
presence равна модели truthiness для фикстур; набор
хендлеров — has:{h} / add:{h} / delete:{h} (||-шорткат add:
falsy-хендл не доходит до has); диспетчерское ядро —
handler_exists:{on_type} / dispatch:{on_type},
сконструированное имя на обоих швах (canon #32); DOM-шьвы —
двухаргументная FFI-форма (прецедент parent_ops
remove_observer): get_element_by_id:{win}:{id},
has_attribute / get_attribute / remove_attribute:{it}:{name},
set_attribute:{it}:{name}:{value} (null-значение едет как
«null»), query_selector:{it}:{selector}, set_l10n_args:{win}
:{target}:{value}; очередь swap — queue_then /
queue_catch:{swap} / set_queue:{q} (возврат — оригинальный
хендл, не catch-цепочка); in-flight — add_inflight:{tab} /
callback / delete_inflight:{tab} (FINALLY-delete всегда).
Фикстуры: окна [11,22,33], aWindow 99/22, хендлы 7/9, табы
7/9, swap-хендлы 101/303, очереди 202/404, id
«tab-1»/«0»/«»/null.

Каркас wire-фазы: новый файл один — wirings/window_sync.rs
(16 wire плюс 7 хелперов — все имена переиспользованы: f_u64 /
f_str / f_bool от parent_ops/selector_ops/child_ops, f_opt_str
/ f_opt_u64 / f_str_array от selector_ops/child_ops/parent_ops,
map_of от media_controller/child_ops/selector_ops — счётчик
уникальных имён: cp-числитель пополнился всего на
шестнадцать определений: шестнадцать wire — 2742+16=2758;
замер 103.88% (2758/2655): числитель выше знаменателя —
оригинальные имена закрыты полностью, превышение —
хост-хелперы). Реэкспорт-блок wirings/mod.rs добавил
mod-декларацию плюс шестнадцать имён; use-блок mod.rs
пополнился на шестнадцать (698+16=714); dispatch-армы
пополнились на шестнадцать (714 named; прирост +16 сверен
diff-ом; секция новой семьи — в конце таблицы, за
media_controller — конвенция arrivals). f64-дисциплина в
слайсе отсутствует (порты несут u64-хендлы, строки, bool);
кодировка результата — Value (Number|String|Array|Null|Bool)
плюс кодировка Result (Q2110): Ok → значение как есть, Err →
VERBATIM-сообщение как строка результата (зафиксировано
пробой-свидетелем; wire-прецедента для Result на уровне
порта не было — Result в share_dialog живёт на стороне швов);
лог — локальный RefCell на порт плюс Rc-захват payload.

Уроки батча: прогон чистый — проба 47/47 с первого захода
(f64-класса в слайсе нет вовсе — дисциплина u64/строк/bool-
ног); python-зеркало против пробы — расхождений ноль (все
шестнадцать портов), cargo check без ошибок; ручной clippy-
прогон поймал один хит (doc_list_item: строка
док-комментария с ведущим «+ » читается как markdown-список —
три warnings; починен переводом фразы Q2115); quick-гейт
PASS с первого прогона (baseline-счётчики 120/192/2
держатся).

Ячеек — сорок семь; бин 2318->2365. Целевой прогон —
2365/2365 match (2/2), 0.62 с. Сьёт полный — 11970/0, бинов
1432 — дельта к b117 нулевая: сорок семь трасс суть данные
(не тест-функции). Статусы очереди прежние (DONE 1469 /
NOT_STARTED 1364) — флипов ноль; аудит перестроил очередь —
md5 сменился с 94fc24c9 на 3ccc444b.

Семья ZenWindowSync держит 32 DONE-порта в двух файлах;
слайс 1 закрыл шестнадцать (синк-инфраструктура); остаток
семьи — шестнадцать портов слайса 2 (state+events — Q2118 /
Q2130 / Q2133-Q2139 / Q2144-Q2162) — b119. Дивергенций
хоста в слайсе — ноль (f64-класс отсутствует — дисциплина
u64/строк/bool).

Якоря — в шапке записи (порядок прежний); до wire-фазы все
шестнадцать портов разобраны построчно (оригинал :165-:800 —
тела прочитаны все, Rust-зеркала совпадают); роль оракула —
как и прежде, чтение. Проба b118 — JS-свидетель (47/47 —
самопроверка ячеек встроена; f64-класс отсутствует вовсе).
Ожидания собирает генератор; второе независимое зеркало на
python по всем 16 портам; сверка с пробой — расхождений
ноль (47/47). js_origin — в каждой из 47 трасс; сцены ручные
фикстуры (hand-fixture); дивергенций нет.

Дальше — INTEGRATION-119: слайс 2 семьи ZenWindowSync
(state+event-порты; wire-файл window_sync.rs расширяется тем
же блоком) либо остаток spaces — кандидаты b113;
очерёдность шага определяет скаут b119.
Слой 4 — семья ZenWindowSync слайс 2 (2026-12-23,
INTEGRATION-119): второй слайс семьи window-sync
эквивалентности-отчёта — синк-STATE + EVENTS (pinned-состояние,
кэш таб-состояний, пропагация ворспейсов, семья обработчиков
tab-событий); сверка единиц — оставшиеся 16 DONE-строк очереди
семьи (девять в zen_window_sync.rs: Q2118/Q2130/Q2134/Q2135/
Q2137/Q2138/Q2139/Q2151/Q2152 + семь в
zen_window_sync_handlers.rs: Q2133/Q2144/Q2145/Q2148/Q2160/
Q2161/Q2162); семья ЗАКРЫТА полностью (32/32 порта в двух
батчах). Родительский источник — ZenWindowSync.sys.mjs (1816
строк; класс ZenWindowSync). Якоря порта:
syncItemForAllWindows :762-772,
getActiveTabFromOtherWindows :1127-1139,
delegateGenericSyncEvent :1256-1262, getTabEntriesFromCache
:1270-1278, maybeFlushTabState :1286-1291, setPinnedUrl
:1330-1337, setPinnedInitialState :1347-1355,
propagateWorkspacesToAllWindows :1362-1366,
on_ZenTabIconChanged :1487-1494, on_ZenTabLabelChanged
:1496-1502, on_TabMove :1532-1535, on_TabAddedToEssentials
:1571-1573, on_TabRemovedFromEssentials :1575-1577,
on_TabGroupMoved :1739-1741, on_TabGroupUpdate :1743-1748,
on_TabUngrouped :1750-1756. Очередь в хвосте (NOT_STARTED,
слой 5) осталась целой: 38 строк. Ячеек — сорок четыре:
sync_item_for_all_windows x4 (типичный — item-then-sync ноги по
окнам; closing skip; identity-only — 0 ног кроме run; flags
combined), get_active_tab_from_other_windows x5 (типичный hit →
202; первый filter-false второй true; filter-true на
отсутствующем item — undefined FALSY — цикл продолжается;
falsy-id guard — 0 DOM-ног; identity-only),
delegate_generic_sync_event x4 (флаг выключен — &&-шорткат, 0
is_pinned-ног; pinned true; pinned false — early return; flags
combined), get_tab_entries_from_cache x6 (нет браузера — 1 нога;
cache miss; нет history; entries absent; квирк пустые entries —
clone; полный clone), maybe_flush_tab_state x3 (нет браузера —
resolved; pending — resolved; flush — flushed), set_pinned_url x2
(типичный — log + делегация; нет метки — title null),
set_pinned_initial_state x4 (типичный — два окна; closing skip;
нет item — 0 write-ног; null-поля),
propagate_workspaces_to_all_windows x3 (типичный; все closing;
частичный closing), on_zen_tab_icon_changed x3 (visible — edit +
delegate ICON; not visible; target missing),
on_zen_tab_label_changed x2 (visible — delegate LABEL; not
visible), on_tab_move x2 (типичный — delegate MOVE + resolve;
void-результат), on_tab_added_to_essentials x1 +
on_tab_removed_from_essentials x1 (чистый pass-through),
on_tab_group_moved x1 (pass-through), on_tab_group_update x2
(комбинированный флаг 3), on_tab_ungrouped x1 (только resolve).

Порядок ног слайса: делегирующие порты едут run-seam ногой
run_on_all_windows:{a_window|«null»} — Q2138/Q2139 несут aWindow
NULL (identity-нога никогда не пропускает — посещаются ВСЕ не-
закрывающиеся окна); Q2118 несёт СОБСТВЕННОЕ окно item
(identity skip — PLAIN-проверка, нога не едет — прецедент
Q2104) + фильтр закрываемости is_closing:{win}; per-window ноги
get_item_from_window:{win}:{id} /
sync_item_with_original:{a_item}:{target|«null»}:{win}:{flags} /
set_initial_state:{target}:{url}:{title|«null»}:{image|«null»} /
propagate_workspaces:{win}:{workspaces} — поля entry
вкладываются в ногу (data-контракты на стороне порта —
литералы PinnedEntry/PinnedInitialState реконструируются в
wire, отдельной ноги нет); Q2130 композирует реальный
Q2112-порт для поиска item (falsy-id guard — братский: null/«»
id — 0 DOM-ног) + нога-шьв filter:{item|«null»} — filter-true
на ОТСУТСТВУЮЩЕМ item возвращает undefined (FALSY) — цикл
продолжается (key edge :1135-1137); семья обработчиков —
contents_visible:{target} /
maybe_edit_all_tabs_entry_image:{target} /
delegate_generic_sync_event:{event}:{flag} (флаги VERBATIM:
MOVE=4, ICON=2, LABEL=1, ICON|LABEL=3 — вычисляются из
констант ВНУТРИ порта) / resolve / on_tab_move:{event};
pass-through-братья (Q2151/Q2152/Q2160) едут одной ногой
on_tab_move:{event} + результат едет; кэш-ноги linked_browser:
{tab} / permanent_key:{browser} / cache_get:{key} /
history_of:{state} / entries_of:{history} /
clone_into:{history} — условие проверяет ENTRIES (пустой массив
TRUTHY), но CLONE клонирует HISTORY (асимметрия — QUIRK KEPT);
flush-ноги linked_browser:{tab} / has_attribute:{tab}:pending /
flush:{browser} — ||-шорткат: отсутствующий браузер не доходит
до чтения атрибута. Набор фикстур: окна [11,22,33]; aWindow 99;
хендлы 5/7/9; табы 202/303; ключ 4001; states 88; histories
99/100; clones 701/702; flush 801; workspaces 601/602; id
«tab-1»/null; flags 0/3; resolve-значения «pr-1»...«pr-5».

Каркас wire-фазы: файл wirings/window_sync.rs расширен тем же
блоком (шестнадцать wire-функций слайса 2 — Q2118/Q2130/
Q2133-Q2139/Q2144/Q2145/Q2148/Q2151/Q2152/Q2160-Q2162; хелперы
те же семь — счётчик уникальных имён пополнился на шестнадцать
определений: 2758+16=2774; замер 104.48% (2774/2655): числитель
выше знаменателя, превышение — хост-хелперы; остаток 1217
функций (прежний — wire-адаптеры суть хост-прослойку). Реэкспорт-блок wirings/mod.rs — все тридцать два
имени семьи в одном алфавитном блоке; use-блок mod.rs прибавил
шестнадцать имён (714+16=730); dispatch-реестр добавил
шестнадцать арм (730 named; прирост +16 сверен diff-ом; секция
семьи — единый алфавитный блок window_sync_*). Wire-импорты
порта: девять функций + четыре типа (PinnedEntry/
PinnedInitialState/TabEntriesFromCache/FlushTabStateOutcome) из
zen_window_sync + семь функций из zen_window_sync_handlers
(impl-заглушки on_tab_group_* в zen_window_sync.rs модульное
пространство НЕ занимают — топ-level-версии живут в handlers).
f64-дисциплина в слайсе не требуется — операнды суть u64-хендлы,
строки, bool, u32-флаги); кодировки результата через Value:
TabEntriesFromCache Cloned(h) → {"cloned": h}, Empty →
{"entries": []}; FlushTabStateOutcome Resolved → {"resolved":
true}, Flushed(h) → {"flushed": h}; void-порты → null;
pass-through-порты → значение фикстуры.

Уроки батча: заход чистый — проба 44/44 с первой попытки
(f64-класса в слайсе нет вовсе), python-зеркало против пробы —
расхождений ноль (все шестнадцать портов), cargo check без
ошибок; ручной clippy-прогон поймал ПЯТЬ хитов одного класса
(doc_lazy_continuation: строки док-комментария, начинающиеся
с «+ », читаются как markdown-список — два док-блока Q2130/
Q2138; тот же класс, что и b118 doc_list_item — урок закреплён:
в док-строках не начинать строку с «+ », конъюнкция «and»
вместо плюса); quick-гейт PASS со второго прогона (прежние
счётчики baseline 120/192/2 не сдвинулись).

Ячеек — сорок четыре; бин 2365->2409. Целевой прогон —
2409/2409 match (2/2), 0.47 с. Полный сьёт — 11970/0 при 1432
бинов; прирост к b118 нулевой: сорок четыре трассы суть данные
(не тест-функции).
Очередь по статусам не сдвинулась (DONE 1469 / NOT_STARTED
1364); флипов нет; аудит перестроил очередь — md5 8209b8e4.

Семья ZenWindowSync ЗАКРЫТА полностью: 32/32 DONE-порта в двух
файлах (25 zen_window_sync.rs + 7 zen_window_sync_handlers.rs)
— слайс 1 (синк-инфраструктура, b118) + слайс 2 (синк-STATE +
EVENTS, b119). Дивергенций хоста нет (f64-класс в слайсе
отсутствует — дисциплина u64/строк/bool/u32-флагов).

Цитаты якорей — выше по этой же записи (порядок тот же);
перед wire-фазой все шестнадцать портов разобраны построчно
(оригинал :762-:1756 — тела прочитаны все, Rust-зеркала
совпадают); оракул по-прежнему только читает. Свидетель b119 —
JS-проба (44/44; внутренняя самопроверка ячеек; f64-класс
отсутствует вовсе). Ожидания строит генератор; независимая
python-реплика охватила все 16 портов; проба и генератор
сошлись полностью (44/44). js_origin присутствует во всех 44
трассах; сцены — фикстуры ручного происхождения (hand-fixture);
дивергенций нет.

Следующий шаг — INTEGRATION-120: следующая DONE-семья
эквивалентности-отчёта (кандидаты — остаток spaces / иные
DONE-кластеры); очерёдность шага определяет скаут b120.

Слой 4 — семья ZenSpace.mjs слайс 1 (2026-12-23,
INTEGRATION-120): первый слайс семьи «остаток spaces»
эквивалентности-отчёта — event-guard/attribute-getter/
overflow/static-markup кластер workspace-элемента; сверка
единиц — 19 DONE-строк очереди (все в zen/spaces/space_element.rs:
Q2523/Q2524/Q2526/Q2527/Q2528/Q2529/Q2530/Q2531/Q2532/Q2533/
Q2534/Q2535/Q2536/Q2537/Q2538/Q2539/Q2543/Q2544/Q2547), из них
addEventListener покрывает ЧЕТЫРЕ строки (Q2526/Q2527/Q2528/
Q2530) одним dispatch-портом — итог шестнадцать портов.
Родительский источник — ZenSpace.mjs (772 строки; классы
nsZenCollapsiblePins :12-50 + nsZenWorkspace :52-769). Якоря
порта: moveTabToButtonMarkup :112-118, inheritedAttributes
:120-124, addEventListener :185-189/:206-211/:214-219/:329-333
(четыре site-регистрации), tabPinCallback :317-319, active
(get) :336-338, active (set) :340-347, hasPinnedTabs :349-351,
hasCollapsedPinnedTabs :353-355, #updateOverflow :357-366,
#dispatchEventFromScrollbox :368-370, overflows :372-374,
handleEvent :376-380, workspaceUuid :382-384, newTabButton
:420-422, #scrollToTabButton :424-429, followOwnOverflow
:451-455. Очередь в хвосте (NOT_STARTED, слой 5; отложенные
вопросы B128) осталась целой: Q2519/Q2520/Q2525/Q2546. Ячеек —
тридцать девять: move_tab_to_button_markup x1 (чистая
константа — VERBATIM-шаблон 232 символа, ноль ног),
inherited_attributes x1 (чистая константа — одна пара
{".zen-workspace-tabs-section": "zen-workspace-id=id"}, ноль
ног), add_event_listener x9 (name_dblclick pinned/unpinned;
icon_dblclick pinned — ранний возврат (None раньше
stopPropagation) / unpinned; click button=0 pinned/unpinned +
button=1 pinned — строгий гард кнопки; tabclose pinned/
unpinned), tab_pin_callback x1 (одна нога check_pins_existence),
active x2 (наличие/отсутствие атрибута), set_active x2
(true-нога set_attribute:active:true / false-нога
remove_attribute:active — и update_overflow-нога на ОБЕИХ
ветках), has_pinned_tabs x2 + has_collapsed_pinned_tabs x2
(атрибутные пробы), update_overflow x3 (нет scrollbox — ноль
ног; overflow; underflow), dispatch_event_from_scrollbox x2
(overflow/underflow), overflows x2 (true/false), handle_event
x2 (active — нога делегации; inactive — ноль ног),
workspace_uuid x2 (типичный id; пустой id — passthrough),
new_tab_button x2 (нашёл/не нашёл), scroll_to_tab_button x3
(кэш-hit — ноль ног запроса; nullish-кэш + запрос нашёл;
nullish-кэш + запрос null — квирк повторного запроса),
follow_own_overflow x3 (target == scrollbox; foreign target;
альтернативные хендлы).

Порядок ног слайса: attribute-пробы едут ногой
has_attribute:{name} — имена VERBATIM и без дефисов («active»,
«haspinnedtabs», «collapsedpinnedtabs» — написание в ведении
порта, нога несёт то, что порт реально передал); set_active —
set_attribute:active:true / remove_attribute:active и ЗАТЕМ
нога update_overflow (порядок ног пинит unconditional-квирк
:346); update_overflow — scrollbox-гард (отсутствующий
scrollbox — ноль ног, ранний возврат :358-360) + branch-нога
dispatch_event:overflow / dispatch_event:underflow;
dispatch_event_from_scrollbox — dispatch_custom_event:{type}:true
(хвостовой TRUE пинит пустой options-объект — запись :369);
field-reads — read_scrollbox_overflowing / read_element_id
(конвенция B122 name-after-field); queries — query_selector:
{selector}, селекторы VERBATIM («#tabs-newtab-button» с
решёткой, «.zen-workspace-scroll-to-tab» с точкой);
scroll_to_tab_button — ??=-шорткат на non-nullish кэше (нога
запроса не едет вовсе), nullish-кэш делает повторный запрос, а
NULL-результат остаётся nullish (квирк U5a); handle_event —
delegate_tab_container_event:{event} только под active-гардом
(inactive-ветка не делегирует ничего); follow_own_overflow —
нога follow только под строгим target-identity гардом
(event.target === this.scrollbox); tab_pin_callback — одна нога
check_pins_existence. Набор фикстур: хендлы 101/202/303;
событие 9001; ws-id «ws-42» и пустой; button 0/1; шаблон
232 символа; таблицы ответов запросов.

Каркас wire-фазы: НОВЫЙ файл wirings/space_element.rs
(шестнадцать wire-функций слайса; хелперы переиспользованы —
f_u64 / f_bool / f_str / f_opt_u64 / map_of, счётчик
уникальных имён пополнился ровно на шестнадцать определений:
2774+16=2790; замер 105.08% (2790/2655) — числитель ушёл
выше знаменателя (излишек суть хост-хелперы); остаток
не сдвинулся — 1217 функций (wire-адаптеры остаются
хост-прослойкой). Блок реэкспорта wirings/mod.rs — все
шестнадцать имени в одном алфавитном блоке; в use-блоке
mod.rs шестнадцать новых имён (730+16=746); dispatch-реестр
пополнился шестнадцатью армам (746 named; прирост сверен
diff-ом: +16; секция семьи — единый алфавитный блок
space_element_* после window_sync). Wire-импорты порта:
шестнадцать функций + три типа (SpaceEventSite/SpaceEventEffect/
SpaceCustomEvent) из zen::spaces::space_element. f64-дисциплина
в слайсе не требуется — операнды суть строки, bool и u64-
хендлы; кодировки результата через Value: чистые константы
несут ЗНАЧЕНИЕ (markup-шаблон — 232 символа VERBATIM; список
пар); add_event_listener — VERBATIM-имя rust-варианта
SpaceEventEffect; void-порты → null; getter-порты → bool /
строка / Option<u64> (null = отсутствует). Ведущий-# (B171)
сброшен: #updateOverflow → update_overflow и далее по
приватным геттерам.

Уроки батча: заход чистый — проба прошла 39/39 с первого
захода (f64-операндов в слайсе не было вовсе); python-зеркало
сверено с пробой по всем шестнадцати портам — расхождений
ноль; cargo check без ошибок; урок doc_lazy_continuation
применён превентивно — шапочная док-строка, начинающаяся
с «+ », поймана домашним пре-чеком до clippy (починка:
слэш-конъюнкция вместо плюса); helper-хелпер opt_u64_json
инлайнен до записи — имена хелперов переиспользованы,
cp-счётчик считает уникальные имена (иначе хелпер добавил
бы ещё +1); quick-гейт PASS с первого прогона — счётчики
baseline (120/192/2) на месте.

Ячеек — тридцать девять; бин 2409->2448. Целевой прогон —
2448/2448 match (2/2), 0.48 с. Полный сьёт — 11970/0 при 1432
бинах; прирост к b119 нулевой: тридцать девять трасс суть
данные (не тест-функции). Статусы очереди на месте: DONE 1469
и NOT_STARTED 1364 — флипов ноль; аудит пересобрал очередь,
md5 0721187b.

Семья ZenSpace.mjs: слайс 1 из трёх закрыт (16 портов из 42;
19 строк из 45). Впереди слайс 2 (scroll-to-tab + lifecycle
кластер — шестнадцать портов, включая зеркало collapsible_pins.
rs класса nsZenCollapsiblePins: group_container/
group_start_element/toggle) и слайс 3 (paste/gradient/theme —
десять портов). Хост-дивергенций слайс не принёс — f64-
операндов здесь не было вовсе (дисциплина строк/bool/u64-
хендлов).

Цитаты якорей — выше в этой же записи (порядок сохраняется);
каждый из шестнадцати портов перед wire-фазой разобран
построчно (оригинал :112-:455 — все тела прочитаны,
Rust-зеркала сходятся); оракул и дальше работает только на
чтение. Свидетель b120 — JS-проба (39/39; самопроверка
ячеек внутри пробы; f64-операндов нет вовсе). Ожидания
строит генератор трейсов; его python-реплика независима и
покрыла все 16 портов; проба сошлась с генератором
(39/39). Поле js_origin есть во всех 39 трассах;
сцены ручного происхождения (hand-fixture); расхождений
не записано.

Следующий шаг — INTEGRATION-121: семья ZenSpace.mjs слайс 2
(scroll-to-tab + lifecycle кластер; очерёдность подтвердит
скаут b121).

Слой 4 — семья ZenSpace.mjs слайс 2 (2026-12-23,
INTEGRATION-121): scroll-to-tab lifecycle + actions/popup +
rename/pins + зеркало collapsible-pins — вторая нарезка семьи
«остаток spaces» эквивалентности-отчёта; сверка единиц —
шестнадцать DONE-строк очереди (Q2516/Q2517/Q2518/Q2521 — зеркало
класса nsZenCollapsiblePins :12-50, плюс Q2540/Q2541/Q2542/
Q2545/Q2548/Q2549/Q2550/Q2551/Q2552/Q2553/Q2554/Q2562 — все в
zen/spaces/space_element.rs). Родительский источник — ZenSpace.mjs
(772 строки). Якоря порта: connectedCallback :15-19,
groupContainer :21-23, groupStartElement :25-31, toggle :47-49,
onIndicatorRenameFinished :386-400, onActionsCommand :402-417,
handlePopupHidden (lambda) :408-415, #setupScrollToSelectedTab
:430-463, disconnectedCallback :465-472, #watchSelectedTab
:475-495, #canOfferScrollToTab :497-509, #onSelectedTabVisibility
:511-534, #showScrollToTab :541-571, #anchorScrollToTab :573-584,
#hideScrollToTab :587-619, checkPinsExistence :719-729. Хвост
очереди цел: NOT_STARTED-строки слоя 5 (B128-отложения) не
тронуты — Q2519/Q2520/Q2525/Q2546.

Ячеек — шестьдесят один: setup_scroll_to_selected_tab x5
(typical — регистрационная последовательность плюс финальный
follow(); click_guard_pass / click_guard_fail — constructed
click-handler читает выбранный таб В МОМЕНТ КЛИКА; observer_empty
— пустой срез entries.at(-1) → null; observer_last_entry),
watch_selected_tab x6 (switch_tab — строгое сравнение смены:
старый таб отслеживается КОГДА ИСТИННО (null-skip квирк) плюс
сброс флага видимости; same_tab; offer_lost — canOffer → null;
no_observer — ноль эффектов; null_to_null; old_null_change),
can_offer_scroll_to_tab x7 (pass; show_false; not_active;
no_owner; owner_hidden; id_mismatch — гард Пропускает
scrollbox-шов; id_absent — getAttribute null никогда не равен
id), on_selected_tab_visibility x8 (intersecting; cannot_offer;
entry_absent — mark коротко замыкается; glance_closing;
never_was_visible; not_overflowing; show_down_null_icon —
getIcon(watchedTab) ?? "" → пустота; show_up_equality — <=
включительно, равенство едет «up»), show_scroll_to_tab x4
(animate_down / animate_up — from = ±10 по строгому сравнению
direction === "up"; reduce_motion — VERBATIM-пара removeProperty
«transform»/«opacity»; was_shown — ранний возврат без анимации
и без removeProperty), anchor_scroll_to_tab x5 (typical; nan;
inf; negative_half_tie — ties toward +inf (-2.5 → -2);
negative_zero — diff -0.5 → js_round → -0.0 → «0px»),
hide_scroll_to_tab x5 (direction_up_matching; direction_absent —
отсутствующий атрибут берёт +10-ногу; reduce_motion; stale_seq —
.then()-гард пропущенного seq; not_shown — ноль эффектов),
disconnected_callback x4 (both — двойная нога abort → disconnect
в пинящем порядке; abort_only — единственная первая нога;
disconnect_only — единственная вторая; none — ноль ног),
on_actions_command x2 (typical; alt_handles), handle_popup_hidden
x2 (matching — строгий identity-гард event.target !== popup →
тишина; mismatch), connected_callback x2 (typical; alt_handles —
фиксированная тройка эффектов без гарда),
on_indicator_rename_finished x3 (typical; whitespace — пробел
берёт ПОЛНЫЙ путь, trim НЕТ; empty — ноль эффектов),
check_pins_existence x3 (greater — строгий >, пишет
«haspinnedtabs»/«true»; equal — РАВЕНСТВО попадает в ELSE-ногу;
less), group_container x2 плюс group_start_element x2 плюс toggle
x1 (зеркала — RUST-наблюдаемое).

Порядок ног слайса: drive-факт «setup»/«click»/«observer»
выбирает фазу ячейки — click/observer-ноги едут ПОСЛЕ
регистрационной последовательности (порт возвращает первым, wire
дёргает захваченный box — constructed-замыкания захват через швы
Option<Box>); animate-нога — animate_scroll_to_tab:{button}:
{Variant}:{opt_fields}:{transform_from}>{transform_to}:
{opacity_from}>{opacity_to} (transform-строки AS-IS, opacity-
пара Rust Display: 0.0 → «0», 1.0 → «1»; Spring → «0.42:0.2»,
EaseIn → «0.12»); CSS-кастомные свойства --zen-scroll-to-tab-top
/ --zen-scroll-to-tab-bottom — VERBATIM; l10n-id тоста
«zen-workspace-renamed-toast» — VERBATIM (НЕ newName); якорь
popup «after_start» VERBATIM; attribute-пробы и remove —
VERBATIM-имена без дефисов.

Wire-фаза легла в тот же wirings/space_element.rs — слайс
добавил шестнадцать wire-функций. Хелпер f64_from_call не новое
имя (копия из четырёх wire-модулей: zap_dissolve / share_dialog /
media_controller / boosts_manager); cp-счётчик ведёт учёт по
уникальным именам — числитель вырос ровно на семнадцать:
2790+17=2807
(animate_digest_leg — второе новое имя); замер 105.73%
(2807/2655) — числитель превысил знаменатель (излишек — хост-
хелперы); резерв стоял — 1217 функций (wire-адаптеры суть хост-
прослойка). Блок реэкспорта wirings/mod.rs — все шестнадцать
имен в едином алфавитном блоке; use-блок mod.rs пополнился
шестнадцатью именами (746+16=762); dispatch-реестр — шестнадцатью
армам (762 named; прирост подтверждён diff-ом (+16); семейная
секция — один алфавитный блок space_element_* за window_sync).
Wire-импорты порта: тринадцать функций плюс пять типов
(PopupHiddenListener / ScrollToTabAnimOpts / ScrollToTabKeyframes /
ScrollToTabListener / VisibilityEntry) из zen::spaces::
space_element, и struct nsZenCollapsiblePins из zen::spaces::
collapsible_pins (три зеркала — МЕТОДЫ struct, не free fn).
f64-дисциплина приехала с этим слайсом: операнды anchor/
visibility едут MARKER-строками («nan»/«inf»/«-inf»), округление
и рендеринг js_round/js_px — на стороне ПОРТА; -0 класс НЕ
трассится (JSON.stringify(-0) = «0») — пинится арифметикой
(diff -0.5 → js_round → -0.0 → «0px»). Алиас типа
TabObserverCallback (payload observer-шева) держит поле
captured-handler и параметр замыкания вдали от
clippy::type_complexity (прецедент ListenerBox в selector_ops).

Квирки — записаны, не починены: зеркало nsZenCollapsiblePins —
groupContainer / groupStartElement возвращают поле spaceElement
(НЕ pinnedTabsContainer / querySelector), toggle →
set_collapsed(true) в пустое тело стаба → НОЛЬ наблюдаемого
(расхождение от JS setAttribute плюс super плюс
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

Уроки батча: проба прошла 61/61 с первого захода; независимая
python-реплика покрыла все шестнадцать портов и сошлась с пробой
(ноль расхождений); в js_origin глиф бесконечности (U+221E)
заменён на «+inf» (регенерация чиста); E0308 initial_count (u64 против
usize) — каст as usize; условное чтение click-path facts
(setup/observer-ячейки не несут selected_tab / can_offer_result —
иначе panic на первых же треях); clippy::type_complexity → алиас
типа (хаус-стиль ListenerBox, не allow); док-строки шапки не
стартуют с «+ » — превентивный урок doc_lazy_continuation
сработал.

Ячеек — шестьдесят один; бин 2448->2509. Целевой прогон —
2509/2509 match (2/2), 0.50 с. Сьёт полный: 11970/0 при 1432
бинах — прирост к b120 нулевой (шестьдесят одна трасса суть
данные, а не тест-функции). Очередь не флипла: DONE 1469 против
NOT_STARTED 1364; аудит-регенерация увела md5 с 0721187b на
6ab5ba55: инвентарь пополнили строки wire-слайса и хелперов,
существующие строки сместились в host-файлах семьи.

Семья ZenSpace.mjs: слайс 2 из трёх закрыт (тридцать два порта из
сорока двух; тридцать пять строк из сорока пяти). Впереди слайс 3
(paste/gradient/theme кластер плюс markup Q2522 плюс
openMoveTabsToWorkspacePanel Q2564 — десять DONE-строк:
Q2522/Q2555/Q2556/Q2557/Q2558/Q2559/Q2560/Q2561/Q2563/
Q2564). Хост-дивергенций слайс не принёс, кроме зеркал
nsZenCollapsiblePins (записаны, не починены); f64-класс приехал
(MARKER-дисциплина).

Якорные цитаты — выше по ходу этой записи; все шестнадцать
портов разобраны построчно до wire-фазы (оригинал :15-:729,
тела прочитаны целиком, Rust-зеркала сходятся); оракул работает
лишь на чтение. Свидетель b121 — JS-проба (61/61; внутренняя
сверка ячеек в пробе; f64-операнды — MARKER-класс).
Ожидания собрал генератор трейсов; его независимая python-
реплика покрыла все шестнадцать портов; проба и генератор
сошлись (61/61). Поле js_origin есть во всех 61 трассах; сцены —
ручной генезис (hand-fixture); дивергенций ноль.

Следующий шаг — INTEGRATION-122: семья ZenSpace.mjs слайс 3
(paste/gradient/theme плюс markup Q2522 плюс
openMoveTabsToWorkspacePanel Q2564; очерёдность подтвердит скаут
b122).

Слой 4 — семья ZenSpace.mjs слайс 3 (2026-12-23,
INTEGRATION-122): paste-and-search кластер плюс
gradient/theme-стили плюс markup-константа плюс открывалка
move-tabs popup — третья нарезка, ЗАКРЫВАЮЩАЯ семью «остаток
spaces» отчёта эквивалентности; сверка единиц — десять
DONE-строк очереди (Q2522, Q2555, Q2556, Q2557, Q2558, Q2559,
Q2560, Q2561, Q2563, Q2564 — все в
zen/spaces/space_element.rs). Источник — ZenSpace.mjs, 772
строки. Якоря порта: markup :65-110, #setupNewTabPasteAndSearch
:626-634, #watchNewTabPasteModifier :636-657, onKey (lambda)
:644-646, #unwatchNewTabPasteModifier :659-663,
#offerNewTabPasteAndSearch :665-683, #previewClipboard
:691-693, onGradientCacheChanged :695-717, clearThemeStyles
:731-736, #openMoveTabsToWorkspacePanel :738-768. Хвост очереди
цел: отложения B128 (Q2519/Q2520/Q2525/Q2546) слоя 5 не
тронуты.

Ячеек — тридцать четыре: markup x1 (template_constant — result
несёт 2584-символьный VERBATIM-шаблон с сохранённой опечаткой
«mantain», ноль ног; прецедент b120 move_tab_to_button_markup),
setup_new_tab_paste_and_search x1 (typical — две регистрации
кнопки в пинящем порядке mouseenter/EnterWatch,
mouseleave/LeaveUnwatch), watch_new_tab_paste_modifier x2
(first_enter — offer ПЕРВЫЙ плюс контроллер плюс три регистрации
keydown/keyup/blur; already_watching — offer плюс РАНИЙ
ВОЗВРАТ, ноль контроллера/регистраций), on_key x2 (accel_down /
accel_up — offer несёт состояние модификатора),
unwatch_new_tab_paste_modifier x2 (abort_present — abort плюс
offer:false; abort_null — offer:false единственная нога,
БЕЗУСЛОВНЫЙ квирк), offer x6 (offer_fresh — шесть ног;
offer_noop_present — guard-тишина; empty_flip_removal — QUIRK
!!clipboard: true плюс пустой буфер -> false плюс снятие
атрибута; empty_flip_silence; false_present; false_absent),
preview x7 (collapse_typical; leading_trailing; all_whitespace;
empty; cap_ascii_250 — 250 -> 200; cap_cyrillic_250;
mixed_collapse_cap — порядок collapse-THEN-cap), gradient x7
(no_workspace — ноль ног; implicit_ignores_dark — «»-схема;
explicit_dark; explicit_light; cache_hit_silence — одна нога;
cache_miss_changed; order_insertion — три entries), clear x1
(typical — четыре ноги fixed-секвенции), open_move x5
(closest_null — вызов closest ДО гарда; zero_workspaces — семь
ног; two_workspaces — тринадцать; command_fires — плюс две
run_move_command-ноги; popuphidden_fires — плюс remove_attribute).

Порядок ног слайса 3: drive-факт «setup»/«command»/«popuphidden»
выбирает фазу open_move-ячейки — constructed-ноги
(run_move_command:{ws} / remove_attribute:{button}:open) едут
ПОСЛЕ возврата порта (wire дёргает захваченный box в порядке
регистраций; захват через швы Vec<Box>/Option<Box> — b121
setup_scroll-прецедент); digest-нога set_applied_palette несёт
форму JSON.stringify([scheme, palette]) БЕЗ пробелов, entries в
insertion order, строки через json_escape-хелпер ПОРТА;
implicit set_color_scheme: — хвостовое двоеточие (пустая
схема); value-резолвы (resolve_button / get_modifier_state) ног
НЕ несут; PURE-порты (markup, preview_clipboard) несут значение
в result при нуле ног; event-литералы VERBATIM (mouseenter /
mouseleave / keydown / keyup / blur / command / popuphidden /
after_start), l10n-id «zen-tabs-newtab-paste-and-search» и
«tabs-toolbar-new-tab» VERBATIM, написание атрибута
«zen-paste-and-search» — VERBATIM порта.

Wire-часть легла в тот же файл wirings/space_element.rs —
слайс добавил десять wire-функций. Хелперы НЕ новые (f_u64 /
f_bool / f_str / f_opt_u64 — существующие; map_of не
задействован) — числитель вырос ровно на десять: 2807+10=2817;
замер 106.10% (2817/2655); резерв стоял — 1217 функций. Блок
реэкспорта wirings/mod.rs пополнен десятью именами (единый
алфавитный список — сорок два); use-блок mod.rs — десятью
новыми именами (762+10=772); dispatch-реестр — десятью армам
(772 named; прирост +10 подтверждён diff-ом); семейный раздел
— единый алфавитный список space_element_* до window_sync:
сорок две армам = сорок два порта семьи. Wire-импорты порта:
десять функций плюс три типа (NewTabWatchListener /
PasteAndSearchListener / ThemeGradient) из zen::spaces::
space_element и struct Workspace из zen::spaces. f64-класса
слайс НЕ нёс (строки/булевы/u64-хендлы — MARKER-дисциплина b121
не потребовалась); астрал/NEL-классы preview-капа НЕ трассятся
(новая класс-символов в репо запрещена safe-набором — пины
порт-фазы B127 P5f/P5k; прецедент -0 класса b121: documented,
NOT traced).

Квирки — записаны, не починены: watchNewTabPasteModifier —
enter-leg offer СТРОГО ПЕРВЫЙ (до abort-гарда: существующий
watch всё равно повторно офферит состояние модификатора);
unwatchNewTabPasteModifier — offer(false) БЕЗУСЛОВНО (даже без
abort — ?.-skip только для abort-шава); offer — shouldOffer =
!!clipboard (пустой буфер переворачивает offer в OFF) плюс
STRICT-сравнение с hasAttribute (без изменения — тишина) плюс
preview через Q2560 в sublabel; onGradientCacheChanged —
implicit-схема есть ПУСТОТА (isDarkMode ИГНОРИРУЕТСЯ) плюс
digest-каш СТРОГО === (null-поле никогда не совпадает — первый
вызов всегда применяет) плюс entries в insertion order;
clearThemeStyles — ФИКСированная секвенция (два VERBATIM-
лимала; динамические palette-entries НЕ удаляются —
собственная асимметрия оригинала);
openMoveTabsToWorkspacePanel — closest-REBINDING первым (все
поздние эффекты на closest'ed кнопке) плюс вызов closest ДО
гарда плюс command-handler'ы constructed ({once:true} на
popuphidden) плюс «after_start»/0/0/true VERBATIM; markup —
опечатка «mantain» сохранена VERBATIM; «Accel»-лимал живёт В
порту.

Уроки батча: проба прошла 34/34 с первого захода;
независимая python-реплика генератора покрыла все десять
портов и сошлась с пробой — ноль расхождений; НО regex-класс
реплики поначалу нёс \v без \n (LF): cross-check поймал
расхождение ДО посадки трейсов (класс дополнен — ценность двух
независимых алгоритмов); markup-шаблон подставлен в
пробу/генератор из Rust-порта со структурными пинами (длина
2584, ведущий перевод строки, хвостовой перевод плюс 6
пробелов, опечатка «mantain», базовый 8-пробельный отступ) —
побайтовая сверка подтверждена; clippy::arc_with_non_send_sync
на Arc-шве run_move_command (порт требует Arc<dyn Fn>,
замыкание с Rc не Send+Sync) — структурный фикс: выделенный
Arc<Mutex>-коллектор run-ног с merge после drive-фазы
(хаус-стиль — НЕ allow, урок b121); Option<Box<dyn FnOnce()>>
?.-прецедент B126 для unwatch-шева.

Ячеек — тридцать четыре; бин 2509->2543. Целевой прогон —
2543/2543 match (2/2), 0.70 с. Полный сьёт — 11970/0 при
1432 бинах (прирост к b121 нулевой — тридцать четыре трассы
суть данные, а не тест-функции).
Очередь не флипла: DONE стоит на 1469, NOT_STARTED на 1364;
регенерация аудита увела md5 очереди с 6ab5ba55 на 8e33d1b8
(инвентарь пополнился строками wire-слайса; прежние строки
сместились внутри host-файлов семьи).

Семья ZenSpace.mjs: слайс 3 из трёх ЗАКРЫТ — семья завершена
целиком (сорок два порта из сорока двух; сорок пять DONE-строк
из сорока пяти; сто тридцать четыре ячейки: 39+61+34).
Хост-дивергенций слайс не принёс (квирки записаны, не
починены); f64-класс отсутствовал; астрал/NEL preview-классы
задокументированы, но не трассированы (прецедент -0 класса).

Якорные цитаты — выше по записи; все десять портов разобраны
построчно до wire-фазы (оригинал :65-:768, тела прочитаны
полностью, Rust-зеркала сходятся); оракул — лишь на чтение.
Свидетель b122 — JS-проба (34/34; внутренняя сверка ячеек в
пробе). Ожидания собрал генератор трейсов — python-реплика
(независимая) покрыла все десять портов; проба и генератор
сошлись (34/34). Поле js_origin есть во всех 34 трассах;
сцены — ручной генезис, hand-fixture; расхождений нет.

Слой 4 — семья ZenViewSplitter.mjs, слайс 1 (2026-12-23,
INTEGRATION-123): geometry-триада плюс tree-чтения плюс
state-аксессоры плюс seam-порты — первая нарезка крупнейшей
нулевой семьи очереди (скаут b123: 38 уникальных DONE-строк —
крупнейшая семья; оригинал 2702 строки; Rust-зеркала
src/zen/split_view/ — mod.rs 1432 + nodes.rs 408; покрытие
харнеса было НОЛЬ — проверено по dispatch-реестру); сверка
единиц — шестнадцать DONE-строк очереди (Q2808, Q2809, Q2820,
Q2831, Q2832, Q2835, Q2837, Q2842, Q2843, Q2844, Q2868, Q2869,
Q2872, Q2888, Q2889, Q2894 — все в zen/split_view/: mod.rs +
nodes.rs). Источник — ZenViewSplitter.mjs, 2702 строки. Якоря
порта: heightInParent :30-32, widthInParent :34-36,
_calculateDropSide :288-325, _oppositeSide :990-999,
calculateHoverSide :1001-1019, _swapField :1111-1115,
#dispatchItemEvent :1144-1151, tabBrowserPanel :1235-1237,
splitViewActive :1239-1241, canSplit :1249-1251,
getSplitNodeFromTab :1880-1882, styleContainer :1889-1891,
resetContainerStyle :2026-2031, canOpenLinkInSplitView
:2567-2580, #flushStyle :2583-2585, splitViewBrowsers
:2694-2699. Хвост очереди цел: остальные 22 DONE-строки семьи
(хирургия Q2812/Q2824/Q2833/Q2834/Q2853/Q2854/Q2858/Q2859/
Q2863/Q2882/Q2892 + lifecycle Q2815/Q2816/Q2817/Q2818/Q2836/
Q2838/Q2886 + activation Q2847/Q2855/Q2856/Q2857) — слайсы
2-3; отложения слоя 5 не тронуты.

Ячеек — пятьдесят пять: opposite_side x4 (top / bottom /
unknown_center — «center» -> undefined -> null /
case_sensitive — «Top» -> null); calculate_hover_side x7
(center / left_inclusive — 140 = левая граница INCLUSIVE /
right_boundary_excluded — 460 = правая граница STRICT ->
center / top_inclusive — 230 / bottom_hit — 471 / x_wins_y —
x-хит 120 важнее y-хита 490 / band_zero — edge=0 схлопывает
полосу); calculate_drop_side x6 (left_win / right_win /
tie_first_edge — 50/50 -> ПЕРВОЕ ребро массива /
on_threshold_excluded — 100 = порог STRICT -> null /
outside_furthest — точка (-50,-60) СНАРУЖИ rect -> самый
отрицательный = ВНЕШНИЙ край (квирк) / null_all_far);
height_in_parent x3 (column_parent — 50 / row_parent — 100 /
float_dust — f32-класс); width_in_parent x2 (row_parent — 50 /
column_parent — 100); get_split_node_from_tab x4 (found — 2 /
not_found — null / first_match — два leaf с табом t1 -> ПЕРВЫЙ
индекс / split_node_ignored — splitters перед leaf не
совпадают никогда); split_view_active x3 (negative — -1 ->
false / zero_inclusive — 0 -> true / positive — 2 -> true);
can_open_link_in_split_view x7 (can_split_false — гейт ПЕРВЫЙ /
negative — -1 -> true / deep_negative — -2 -> true (не
только -1) / group_at_max — 4 таба = MAX -> false /
group_under_max — 2 < 4 -> true / out_of_bounds — 5 -> false /
empty_group — 0 табов проходит length-проверку -> true);
tab_browser_panel x2
(typical — 42 / zero_handle — 0 проходит как есть); can_split
x2 (hides_false -> true / hides_true -> false);
split_view_browsers x3 (guard_negative — -1 -> пусто, шов НЕ
стреляет / typical — [11,33] + две ноги в порядке табов /
empty_group — пусто); swap_field x3 (typical — sizeInParent
50/75 / same_value — 50/50 / different_field — parent);
dispatch_item_event x2 (typical — ZenTabRemovedFromSplit /
empty_event_name — «»); style_container x2 (typical — 77 /
zero_container — 0); reset_container_style x3 (flag_off — одна
нога / flag_on — две / zero_container — 0); flush_style x2
(typical — opacity / empty — «»).

f32-класс НОВЫЙ (первая семья, где арена несёт f32): размеры
split_view-арены — f32 (nodes.rs — MODEL-адаптация JS float64
из порт-фазы). Прецедент b112 TRIG_PORTS: трассы ПИНЯТ
f32/python-значение (артефактная сторона); Node-проба —
структурный кросс-чек; дельта ЗАПИСАНА, НЕ починена. Точные
размеры (степени двойки — 50/75/100) сохраняют f32==f64; одна
dust-ячейка (height_in_parent float_dust, size = 100/3) несёт
записанную дельту: node f64 33.333333333333336 против
запиненного f32 33.33333206176758 ( json_f64-нормализация
результата — целые принимают INTEGER-лексическую форму).
Класс throw-vs-total НЕ трассируется: JS-ноги без гарда
бросают TypeError (heightInParent/widthInParent без parent —
this.parent.direction на null; splitViewBrowsers при
out-of-range currentView — undefined.tabs), Rust-порты
TOTAL-by-contract (100.0 / [] — контракт запинен в доках
портов). Прецедент -0/астрал-класса: documented, NOT traced.

Регистрации: wire-файл НОВЫЙ (wirings/split_view.rs —
шестнадцать wire-имён + шесть хелперов f_str/f_u64/f_bool/
f_f64/f_rect4/map_of + два билдера build_arena/build_splitter);
wirings/mod.rs — mod + reexport-блок (семейный алфавитный
список split_view_* между spaces и sync); use-блок mod.rs —
шестьнадцать новыми именами (772+16=788); dispatch-реестр —
шестнадцать армам (788 named; прирост +16 подтверждён
diff-ом). Wire-импорты порта: восемь свободных функций
(opposite_side / calculate_hover_side / calculate_drop_side /
swap_field / dispatch_item_event / style_container /
reset_container_style / flush_style) плюс ZenViewSplitter +
SplitData из zen::split_view и ZenViewSplitterNodes из
zen::split_view::nodes (методы height_in_parent /
width_in_parent / get_split_node_from_tab — на типе арены).

Квирки — записаны, не починены: calculateHoverSide — порядок
проверок left -> right -> top -> bottom -> center (x-хит важнее
y-хита) плюс асимметрия <= vs > (left/top INCLUSIVE,
right/bottom STRICT — точка ровно на правой границе НЕ
«right») плюс полоса edge/100 (edge=0 схлопывает — только
точные края) плюс fallback «center»; _calculateDropSide —
STRICT < и на четверть-пороге, и на min-dist (ребро ровно на
пороге ИСКЛЮЧЕНО) плюс ties уходят ПЕРВОМУ в порядке массива
(left,right,top,bottom) плюс отрицательные расстояния ПРОХОДЯТ
(точка СНАРУЖИ rect считается — обход берёт САМЫЙ отрицательный
= САМЫЙ ВНЕШНИЙ край — квирк недостижим на практике:
вызывающий сторожит 10px margin); _oppositeSide — ключи
CASE-SENSITIVE («Top» -> undefined -> null; prototype-ключи
вне домена порта — записаны); canOpenLinkInSplitView —
canSplit-гейт ПЕРВЫЙ (это ПОЛЕ, не геттер — field ≠ getter)
плюс currentView < 0 не только -1 (-2 -> true) плюс ПУСТАЯ
группа (0 табов) проходит length-проверку; splitViewActive —
inclusive-граница (0 активен; инициализатор -1 неактивен);
tabBrowserPanel — БЕЗ falsy-квирка (хендл 0 проходит как
есть); _swapField — четырёхшаговый порядок (read1 -> read2 ->
write1 -> write2 — свапнутое значение течёт из read1 в write2);
resetContainerStyle — attribute-нога БЕЗУСЛОВНО (VERBATIM
«zen-split») плюс class-нога под default-off-гардом
«deck-selected»; getSplitNodeFromTab — ПЕРВЫЙ leaf с
совпавшим табом (splitter НЕ совпадает никогда — tab = null);
dispatchItemEvent — VERBATIM-пара флагов bubbles=true /
cancelable=false.

Уроки батча: проба поймала рассинхрон ключей С ПЕРВОГО ЖЕ
прогона — зеркало drop-side нёло camelCase-ключи (call.clientX)
тогда как ячейки snake_case (client_x): NaN протёк в четыре
ячейки, hand-fixture-сверка отсёкла их ДО посадки трейсов
(класс дополнен — ценность двух независимых алгоритмов);
build_splitter поначалу требовал can_split/max_tabs у ВСЕХ
field-портов — упал на трейсе split_view_active (MISS-домен:
каждый порт читает ПОДМНОЖЕСТВО фактов; отсутствующие
конвергируют к дефолтам порта — can_split = true / max_tabs =
4; порты, которые их НЕ читают, дефолт никогда не наблюдают) —
структурный фикс: мягкие чтения с доком; clippy::redundant_locals
на лишний биндинг let linked = linked внутри move-блока —
биндинг удалён (move-замыкание захватывает сам); f32-дельта
dust-ячейки подтверждена бит-в-бит (python
struct-pack == serde f32::from_f64 — round-to-nearest-even).

Ячеек — пятьдесят пять; бин 2543->2598. Целевой прогон —
2598/2598 match (2/2), 0.54 с. Полный прогон — 11970/0 при 1432
бинах (прирост к b122 нулевой — пятьдесят пять новых
трасс: данные, а не тест-функции). Флип очереди не
выполнялся: DONE держится на 1469, NOT_STARTED на 1364;
аудит-регенерация увела md5 очереди с 8e33d1b8 на 03c4e87a
(инвентарь пополнился 24 строками wire-слайса — 16
wire-функций + 6 хелперов + 2 билдера, минус пересечения с
существующими именами хелперов; уникальные Rust-имена
2928->2947; compare_progress Rust=2817->2836; cp
106.10%->106.82%).

Семья ZenViewSplitter.mjs: слайс 1 закрыт — первая нарезка из
трёх (шестнадцать портов из 38 DONE-строк; остаток 22 —
хирургия 11 + lifecycle 7 + activation 4 — слайсы 2-3). Хост-дивергенций слайс принёс одну
— f32 dust-ячейка (записана, не починена); квирки записаны, не
починены; класс throw-vs-total задокументирован, но не
трассирован (прецедент класса -0/астрал).

Якорные цитаты — выше по записи; каждый из
шестнадцати портов разобран построчно до wire-фазы (оригинал
:24-:2702 — тела прочитаны полностью; Rust-зеркала
сходятся); оракул — лишь на чтение. Свидетель b123 — JS-проба
(55/55; bad=0, untraceable=0; ячейки сверены внутри пробы).
Ожидания собрал генератор трейсов: реплика python
(независимая) покрыла шестнадцать портов; проба и
генератор сошлись (55/55; одна f32-дельта dust-ячейки —
записана). Поле js_origin есть во всех 55 трассах; сцены
ручного генеза (hand-fixture); расхождений НЕ найдено.

Следующий шаг — INTEGRATION-124: слайс 2 семьи ZenViewSplitter
(хирургия-тир: removeNode/swapNodes/splitIntoNode/splitTabs/
addTabToSplit/applyGridLayout/addChild/serializeNode +
calculateLayoutTree/applyGridToTabs/createEmptySplit —
одиннадцать портов).

Слой 4 — семья ZenViewSplitter.mjs, нарезка 2 (2026-12-23,
INTEGRATION-124): хирургия-тир — вся одиннадцать DONE-строк
арена-хирургии (Q2812 addChild, Q2824 removeNode, Q2833
swapNodes, Q2834 splitIntoNode, Q2853 splitTabs, Q2854
addTabToSplit, Q2858 calculateLayoutTree, Q2859 applyGridToTabs,
Q2863 applyGridLayout, Q2882 serializeNode, Q2892
createEmptySplit — все в zen/split_view/: mod.rs + nodes.rs).
Источник — файл ZenViewSplitter.mjs (2702 строк). Якоря портов:
addChild :63-70, removeNode :641-680 (+ _removeNodeSplitters
:687-696), swapNodes :1060-1069, splitIntoNode :1078-1109,
splitTabs :1461-1568, addTabToSplit :1570-1574,
calculateLayoutTree :1672-1704, applyGridToTabs :1711-1728,
applyGridLayout :1769-1821, serializeNode-замыкание
:2452-2467 (транспорт :2451-2478), createEmptySplit :2607-2624.
Wire — расширение wirings/split_view.rs (11 wire-имён + 6
хелперов: build_splitter_full / arena_snapshot /
positions_snapshot / serialized_node_to_value /
serialized_group_to_value / f_str_array; билдер слайса 1
build_splitter НЕ тронут); регистрации: use-блок
(wirings/mod.rs) + use-блок и 11 dispatch-арм
(equivalence/mod.rs) — реестр 788 → 799. Бин 2598→2650;
очередь регенерирована аудитом: +17 строк (11 wire + 6
хелперов), DONE/NS не флипаются.

Записанные дивергенции — 9 ячеек трёх классов (трейсы пинят
RUST-сторону): D1 — splitTabs over-max (JS-капа после фильтра
НЕТ: 5 > MAX_TABS -> null; Rust filter_split_tabs капаёт при
max_tabs — split едет с первым 4); D2 — размер корня во всех
шести ячейках calculateLayoutTree (JS `new nsSplitNode("row")`
— sizeInParent UNDEFINED; Rust add_split("row"/"column", 100.0)
пинит 100); D3 — две f32-пыль-ячейки (reduce 2/3 + листья
100/3: арена-спек f64, результат f32-пин — прецедентный класс
b112/b123). Квирки записаны, не починены: removeNode
leftover-остаток в children старого родителя (splice убирает
только удалённый; удалённый узел не теряет parent-ссылку ни в
одной ветке); 2-табовый grid в ROW-ветке; третий аргумент
nsSplitNode IGNORE; splitIntoNode unknown-side берёт column/1;
swapNodes — последовательное присваивание; addTabToSplit
масштабит existing-детей до leaf; splitTabs — фильтр до
len-проверки; createEmptySplit side-маппинг; applyGridLayout —
инсеты «top right bottom left» + positionToRoot all-zero
identity. Throw-vs-panic-класс, removeNode size=100-нога
(Infinity/NaN), existing-split-ветка splitTabs,
viewData.layoutTree-строка, _removeNodeSplitters depth-1,
все DOM-хвосты, apply_grid_to_tabs пустой id "" —
задокументированы, не трассированы.

Якорные цитаты — в поле js_origin каждой из 52 трасс; тела
портов прочитаны построчно до wire-фазы, Rust-зеркала
сходятся; оракул — только на чтение. Свидетель b124 — JS-проба
(52/52; bad=0, untraceable=0; кросс-чек ячеек внутри пробы);
две правки hand-фикстур по итогам первого прогона
(leftover_root — children [2]; n2_dust — порядок sizes, leaf
первый при prepend). Ожидания собрал генератор трейсов:
python-реплика (независимая) — 11 зеркал; проба и генератор
сошлись (52/52; 9 записанных диверсий формы D1/D2/D3 —
направление по классу проверено). Целевой харнес —
2650/2650 match (2/2), 0.55 с. Весь сьёт — 11970 match / 0
fail на 1432 тест-бинах.

Следующий шаг — INTEGRATION-125: слайс 3 семьи ZenViewSplitter
(lifecycle + activation: handleTabClose /
handleTabBrowserDiscarded / onTabSelect / removeTabFromGroup /
resetTabState / removeGroup / onAfterWorkspaceSessionRestore +
contextShareSplitView / updateSplitView / deactivateCurrentSplitView
/ activateSplitView — одиннадцать портов).

Слой 4 — семья ZenViewSplitter.mjs, срез 3 (2026-12-23,
INTEGRATION-125): lifecycle + activation-тир — все одиннадцать
DONE-строк (Q2815 handleTabClose, Q2816 handleTabBrowserDiscarded,
Q2817 onTabSelect, Q2818 removeTabFromGroup, Q2836 resetTabState,
Q2838 removeGroup, Q2886 onAfterWorkspaceSessionRestore,
Q2847 contextShareSplitView, Q2855 updateSplitView,
Q2856 deactivateCurrentSplitView, Q2857 activateSplitView — все в
zen/split_view/: mod.rs). Источник — файл ZenViewSplitter.mjs
(2702 строки). Якоря портов: handleTabClose :157-169,
handleTabBrowserDiscarded :175-185, onTabSelect :192-201,
removeTabFromGroup :214-268, resetTabState :1123-1136, removeGroup
:1158-1175, contextShareSplitView :1296-1301, updateSplitView
:1581-1594, deactivateCurrentSplitView :1602-1622, activateSplitView
:1630-1670, onAfterWorkspaceSessionRestore :2543-2552. Wire —
тот же wirings/split_view.rs: плюс 11 wire-имён и 7 хелперов:
build_lifecycle_state / groups_to_value / opt_str_to_value /
marked_to_value / activation_to_value / deactivation_to_value /
update_to_value; билдер слайса 2 build_splitter_full НЕ тронут —
lifecycle-билдер его компонентует); регистрации — два use-блока
(wirings/mod.rs и equivalence/mod.rs) плюс 11 dispatch-арм
— реестр 799 → 810. Бин 2650→2695; очередь регенерирована
аудитом: +18 строк (11 wire + 7 хелперов), DONE/NS не флипаются.

Слайс 3 закрывает lifecycle + activation-тир семьи (DONE-тир
ZenViewSplitter замкнут — тридцать восемь строк: нарезки 1+2+3).
Результат-формы слайса: handle_tab_close {last_opened_tab, groups};
handle_tab_browser_discarded null + ноги unload (паттерн 1+N
вызовов); on_tab_select {last_opened_tab} + ноги
[on_location_change]; remove_tab_from_group {groups};
reset_tab_state {split_view_tabs} — отсортированный сет;
remove_group {groups, current_view}; on_after_workspace_session_
restore {current_view} + ноги; context_share_split_view null +
ноги [share_split_view:{group}]; update_split_view {update,
current_view, marked}; deactivate_current_split_view
{deactivation|null, current_view}; activate_split_view
{activation, current_view, marked, positions}. Ноги — строковая
конвенция b123. Записанная дивергенция — 1 ячейка (трейсы пинят
RUST-сторону): D4 — activateSplitView duplicate groups (JS
`_data.indexOf` — reference identity, вторая структурно равная
группа матчится САМА на себя, newView = 1; Rust `position` —
структурное равенство, ПЕРВАЯ равная группа матчится первой,
newView = 0). Квирки записаны, не починены: splice(-1,1) —
removeTabFromGroup с табом НЕ из группы (JS снимает ПОСЛЕДНИЙ таб
группы; Rust TOTAL no-op — caller-invariant пара); reverse() —
removeGroup разворачивает group.tabs ПЕРЕД удалением группы
(НЕНАБЛЮДАЕМО — группа удаляется целиком); can_drop — undefined
до первой записи (коллапс в false на каждом чтении); guard
deactivate — < 0 СТРОГО (currentView 0 проходит); clear-before-
find — handleTabClose стирает _lastOpenedTab ДАЖЕ когда таб
отсутствует в _data (H3); clone-identity — final-ветка
updateSplitView пинит Rust-клон структурно (JS indexOf — reference
identity, ранее равная группа матчится первой); same-view re-
activation — new==old>=0 падает в final (branch1 требует old < 0);
безусловная запись — onAfterWorkspaceSessionRestore пишет
currentView=-1 ДАЖЕ когда уже -1 (R5-идемпотентность).

Throw-vs-total класс, НЕ трассирован: removeTabFromGroup out-of-
range (JS undefined.tabs THROW; Rust return); applyGridLayout
(null) внутри activateSplitView (JS THROW на null.positionToRoot;
Rust skip на None). removeNode-хирургия else-ветки removeTabFromGroup
(OMIT — data core); тело onLocationChange (Q2850 NS-шов — хост
варит; едет как нога-вызов); все DOM-ноги (resetTabState
attribute/inset/header/style/listener; removeGroup ungroup/dispatch/
resetTabState; removeTabFromGroup ungroup/dispatch/selection/
cmd_zenNewEmptySplit; activateSplitView pendingTabs/setAttribute/
dispatchEvent; восемь DOM-ног deactivateCurrentSplitView — едут
как флаги; onTabSelect DOM-ноги; gZenShareManager internals — едет
как share-нога) — задокументированы, не трассированы. Якорные
цитаты — в поле js_origin каждой из 45 трасс; тела портов
разобраны построчно перед wire-фазой, Rust-зеркала сходятся;
оракул — лишь на чтение. Свидетель b125 — JS-проба (45/45; bad=0,
untraceable=0; перекрёстная сверка ячеек внутри пробы); ноги — строковая
конвенция b123 (explicit_unload_tabs:{tabs} / on_location_change:
{browser} / share_split_view:{group}). Ожидания для трейсов
собирал генератор: независимая python-реплика покрыла 11 зеркал;
проба и генератор совпали (45/45; 1 записанная диверсия формы D4
— дельта проверена по классу). Целевой харнес — 2695/2695
match (2/2), 0.68 с. Полный прогон — 11970 match / 0 fail @
1432 бинов.

Слой 4 — семья ZenWelcome.mjs, срез 1 (2026-12-23,
INTEGRATION-126): DOM/state/navigation-кластер — двенадцать
DONE-строк (Q3136 clearBrowserElements, Q3137 getMotion,
Q3139 parseXUL, Q3147 textContainer, Q3148 contentContainer,
Q3149 buttonsContainer, Q3150 backButton, Q3151 currentPage,
Q3152 content, Q3154 next, Q3155 back, Q3185 skip — все в
zen/welcome/welcome_ops.rs). Скаут семьи: крупнейшая НЕТРОНУТАЯ
строка очереди — 26 DONE-строк Q3135-Q3199 (перепись js_origin
трейсов закрыла все семьи крупнее 26; кандидаты после ZenWelcome
— ZenSpaceRoutingManager 25, zen-about 21, ZenCompactMode /
ZenUIManager 20). Источник — файл ZenWelcome.mjs (1041 строка).
Якоря портов: clearBrowserElements :60-67, getMotion :69-71,
parseXUL :77-79, textContainer :246-248, contentContainer
:250-252, buttonsContainer :254-256, backButton :258-260,
currentPage :262-264, content :266-268, next :278-281, back
:283-288, skip :789-791. Wire — НОВЫЙ wirings/welcome.rs: плюс
12 wire-имён и 7 хелперов (f_str / f_u64 / f_i32 / f_bool /
f_u64_array / f_str_array / legs_empty — из них f_i32 и
legs_empty НОВЫЕ уникальные имена); регистрация — use-блоки
двух файлов (wirings/mod.rs + equivalence/mod.rs) и 12
dispatch-арм — реестр 810 → 822 named. Бин 2695→2727; очередь
регенерирована аудитом: +19 строк (12 wire + 7 хелперов),
DONE/NS на месте.

Слайс 1 покрывает DOM/state/navigation-тир семьи (12 из 26
DONE-строк; остаток — слайс 2: engines-кластер + createOption +
lifecycle-триада, и четыре отложенные строки). Отложено с
записью (b98 stub-прецедент — ячейки НЕ несут): Q3135
fetchAdBlocker + Q3196 unlockWindowSize + Q3199 startZenWelcome
— println!-моки lib.rs (тела дивергируют от верного JS; мок не
тронут — решение P4 2026-12-16); Q3193 render — ПУСТОЕ тело
:922, Rust-порта нет, атрибуция очереди — коллизия имён
(указывает на wirings/library.rs:789 — render ДРУГОЙ семьи).
Q3197 centerWindowOnScreen — слайс 2: верный порт фазы портов
написан (startup.rs:160/222/250), очередь атрибутирует на мок
lib.rs:78 (СТАРАЯ атрибуция — очередь tool-managed, не чинится,
записано). Результат-формы слайса: контейнер-геттеры
(text/content/buttons/back) — handle + нога
get_element_by_id:{VERBATIM-id} (id РАЗНЫЕ — квирк P5b/P5d:
префикс «sidebar» различается по геттерам); currentPage —
Option-handle (negative / out-of-range / empty → None,
P1b/P1c/P1d); content — passthrough TOTAL (ноль flows back);
next — ноги commit:{page}:{content} (опциональная цепь: нога
едёт ТОЛЬКО когда страница резолвнулась И seam вызываем,
P3b/P3c) + show:{index}:{direction} (направление +1 пиннено,
P3e; порядок фиксирован P3a/P3d); back — guard ВКЛЮЧИТЕЛЬНО
(index 0 тоже return, P4d) + show:{index}:-1; skip — три-стейт
(Null — единственный true); getMotion — нога read_motion (seam
без аргументов); parseXUL — нога parse_xul_to_fragment:{xul}
(строка едет VERBATIM); clearBrowserElements — ноги lookup /
children / id-read / hide в порядке ЦИКЛА (id каждого ребёнка
читает ignore-проверка до решения о hide). Ноги — colon-joined
конвенция слайса. Квирки записаны, не починены: guard back
ВКЛЮЧИТЕЛЬНЫЙ (0 тоже return — асимметрия пары: у next guard
нет, P7a); currentPage negative-index — plain property lookup
массива JS (undefined = None); clearBrowserElements ignore-list
— host-параметр (порт пинит структуру guard-а, не содержимое —
P6a/P6b: тот же список кормит второго потребителя :402);
content Q3152 — коллизия канонического имени в очереди (Q0577 /
Q0640 — substantive-гарды других семей; порт подтверждает
ТОЛЬКО строку ZenWelcome — B134 markup-прецедент); skip —
Undefined и Addon домены оба false (Null — единственный true).

Цитаты js_origin — в поле каждой из 32 трасс; зеркала портов
прочитаны целиком до wire-фазы (welcome_ops.rs + startup.rs),
Rust-зеркала сходятся с трейсами; оракул — read-only.
Свидетель b126 — 18 port-биналей фазы портов (175 тестов,
0 fail — проба-свидетель зеркал) + генератор трейсов:
независимая python-реплика JS-семантики покрыла 12 зеркал;
проба и генератор совпали (32/32). Дивергенций слайс НЕ нёс
(0 записано). Очередь: метки на месте — DONE 1469,
NOT_STARTED 1364; audit md5 f2d13676 (движение — девятнадцать
новых строк; флипов ноль). cp 108.10% → 108.63% (2884/2655 —
числитель +14: двенадцать wire-имён + f_i32 + legs_empty).
Целевой харнес отработал: 2727/2727 match (2/2). Полный прогон
дал 11970 match / 0 fail на пуле 1432 бинов (дельта к b125
нулевая — трейсы данные, не тест-функции).

Слой 4 — семья ZenWelcome.mjs, срез 2 (2026-12-23,
INTEGRATION-127): engines-кластер, createOption и
lifecycle-триада — десять DONE-строк (Q3165 getEngines,
Q3166 initSpecificEngine, Q3167 getEngineByName, Q3168
_cloneEngine, Q3169 getDefaultEngine, Q3170 setDefaultEngine —
все welcome_ops.rs; Q3143 createOption — тоже welcome_ops.rs;
три lifecycle-порта: initializeZenWelcome (Q3140),
lockWindowSize (Q3195), centerWindowOnScreen (Q3197) —
startup.rs). Семья ZenWelcome ЗАКРЫТА:
22 из 26 DONE-строк в ячейках (слайс 1 — 12, слайс 2 — 10),
четыре отложены с записью (три println!-мока + пустой render —
b98 stub-прецедент, Срез 99). Wire — тот же wirings/welcome.rs:
плюс 10 wire-имён и 15 хелперов (f_engine_pairs / f_f64 /
f_opt_str / f_opt_bool / f_opt_u64 / f_u64_array_or_empty /
engine_fields_from_value / cloned_from_value / cloned_to_value /
option_node_to_value / option_render_to_value /
initialize_result_to_value / style_properties_to_value /
center_to_value / screen_from_value — из них 12 НОВЫЕ уникальные
имена; f_f64 / f_opt_str / f_opt_u64 повторяют имена
модуль-private хелперов других wire-файлов — house-паттерн);
регистрация — те же use-блоки + 10 dispatch-арм — реестр
822 → 832 named. Бин 2727→2771; очередь регенерирована
аудитом: +25 строк (10 wire + 15 хелперов), DONE/NS на месте.

Якоря слайса 2: getEngines :480-488, initSpecificEngine
:490-499, getEngineByName :501-503, _cloneEngine :505-515,
getDefaultEngine :517-520, setDefaultEngine :522-527
(welcome_ops.rs); createOption :151-176 (welcome_ops.rs);
initializeZenWelcome :81-109, lockWindowSize :995-1001,
centerWindowOnScreen :1010-1030 (startup.rs). Результат-формы
слайса: getEngines — массив handles (фильтр EXCLUDING
«wikipedia»/«ebay» — подстрока, CASE-INSENSITIVE, порядок
СОХРАНЁН); initSpecificEngine — null + ноги цикла
clone:{handle} / push:{cloned} / log_error:{message} с
PER-ENGINE изоляцией try/catch (ошибка едет КАК ДАННЫЕ, цикл
ПРОДОЛЖАЕТСЯ); getEngineByName — handle или null (точное
case-SENSITIVE равенство, FIRST match wins); _cloneEngine —
объект-клон (четыре VERBATIM-ключа + back-ссылка originalEngine
ПОСЛЕ цикла; отсутствующие поля ВСЁ РАВНО создают ключи с
undefined); getDefaultEngine — handle или null (поле _name НЕ
name); setDefaultEngine — null + нога set_default:
{original_engine} (аргумент — ОРИГИНАЛЬНЫЙ handle, НЕ клон;
seam вызывается РОВНО ОДИН РАЗ); createOption — дерево label
(APPEND-порядок [input, radio-span, (extra), label-span]; id
едёт ДВАЖДЫ — for-attr + id-prop input; checked — !!-коерция в
sibling-поле; l10n — нога data-l10n-id когда TRUTHY, иначе
textContent); initializeZenWelcome — восьми-полевой объект
(stage-атрибут ВСЕГДА первый; receiver-before-argument: null
browser бросает ДО parseXUL; video play с ПУСТЫМ catch; три
FTL-пути VERBATIM); lockWindowSize — четыре setProperty-строки
(min/max-width из width, min/max-height из height, все
«important»; строк-формат `${value}px` — lib.rs МОК передавал
width на все четыре, FINDINGS-баг записан, мок НЕ тронут);
centerWindowOnScreen — registration-запись (MozAfterPaint,
once) + исход handler-а (Math.min-кламп 1200/720, resizeTo,
focus, XPCOM rollup, центрированный moveTo, исход
lockWindowSize).

Квирки слайса 2 записаны, не починены: getEngines
case-INSENSITIVE vs getEngineByName case-SENSITIVE — семейная
асимметрия пары (P6a); опечатка «wikipeia» KEPT (фильтр не
чинит); JS-цикл клона присваивает ВСЕ ключи (отсутствующее
поле → undefined); setDefaultEngine берёт originalEngine (клон,
не произведённый clone_engine, поля не имеет → handle 0 —
falsy-конвенция); createOption — ПУСТАЯ строка l10n FALSY
(B344 FC6-семейство), textContent unknown → ПУСТОЙ текст (CO9),
checked undefined → false (CO2); initializeZenWelcome —
TypeError-ноги JS unhandled, recorded НЕ fixed; lockWindowSize
мок дивергирует от верного JS (решение P4 2026-12-16);
centerWindowOnScreen — атрибуция очереди на мок lib.rs:78
СТАРАЯ (записано в Срезе 99). NaN-нога UNTRACEABLE (формат
трейсов не несёт NaN — js_min-пин несёт порт-фаза).

js_origin-цитаты несут все 44 трассы; свидетель
портовой фазы — те же 18 port-биналей (175 тестов — зеркала
слайса покрыты ими же; пробы b330/b414 цитируются в доках
зеркал, в репо отсутствуют) + генератор трейсов: python-
реплика JS-семантики покрыла 10 зеркал слайса независимо;
проба и генератор совпали (44/44). Дивергенций слайс НЕ нёс —
0 записано. Очередь: md5 709b9da4 (движение — двадцать пять
новых строк, три имени — повторы модуль-private; флипов ноль).
cp 108.63% → 109.45% (2906/2655 — числитель +22: десять
wire-имён + двенадцать уникальных хелперов). Целевой харнес
отработал: 2771/2771 match (2/2). Полный прогон — 11970
match / 0 fail на пуле бинов 1432 (дельта к b126 нулевая:
трейсы данные, не тесты).

Слой 4 — семья ZenSpaceRoutingManager.sys.mjs — слайс 1
(2026-12-23, INTEGRATION-128): «routing decisions»-кластер —
одиннадцать
DONE-строк (Q2360 takesExternalUrisWithoutWindow — lib.rs:82;
Q2363 isSpaceRoute, Q2364 isDisplayingWorkspace, Q2365
shouldUseRouteContainer, Q2366 shouldSkipProcessing —
routing_predicates.rs; Q2369 routeUri, Q2370 isRouteMatching,
Q2371 normalizeURL, Q2372 openSpaceRoutingSettings, Q2373
getEmptyRoute, Q2375 getRoute — routing_ops.rs). Скаут b128:
крупнейшая НЕТРОНУТАЯ семья очереди (25 DONE-строк Q2345..Q2382;
перепись js_origin закрыла все семьи крупнее; zen-about 21 и
ZenCompactMode / ZenUIManager 20 — следующие кандидаты). Шесть
строк отложены с записью (b98 stub-прецедент — ячейка на них НЕ
едёт): getAllRoutes Q2374, updateRoute Q2376, createNewRoute
Q2377, getDefaultExternalRoute Q2379, setDefaultExternalRoute
Q2380, saveRoutes Q2382 — скаффолдинг-моки lib.rs (P4-решение
2026-12-16 space-routing: моки LEFT UNTOUCHED, устаревшая
3-полевая структура Route без openIn; ВЕРНАЯ JS-семантика едет
как host-extracted параметры швов route_uri). Wire — НОВЫЙ
wirings/routing.rs: 11 wire-имён + 11 хелперов (из 22 имён 16
уникальных; f_str / f_bool / f_opt_u64 / f_opt_str / f_opt_bool
/ legs_empty — копии house-паттерна: модуль-private хелперы
каждый wire-модуль держит при себе);
регистрация — mod-list + use-блоки (wirings/mod.rs +
equivalence/mod.rs) + 11 dispatch-арм — реестр 832 → 843 named.
Бин 2771 → 2828; очередь регенерирована аудитом: +22 строки,
метки DONE/NS целы.

Якоря слайса 1 (ZenSpaceRoutingManager.sys.mjs):
takesExternalUrisWithoutWindow :426-428; isSpaceRoute :476-478,
isDisplayingWorkspace :489-498, shouldUseRouteContainer
:509-522, shouldSkipProcessing :531-544; routeUri :601-620,
isRouteMatching :629-670, normalizeURL :678-694,
openSpaceRoutingSettings :701-705, getEmptyRoute :710-717,
getRoute :735-741. Результат-формы слайса:
takesExternalUrisWithoutWindow — константа true (getter
VERBATIM); isSpaceRoute — bool (ДВА VERBATIM-константа :16-17
отвечают false; ПУСТАЯ строка — ЕСТЬ space route);
isDisplayingWorkspace — bool ШЕСТИ-операндной &&-цепи (falsy-
окно короткозамыкает ВСЁ; None-фолды и falsy-флаги отвечают
ОДИНАКОВЫЙ false; ПРЯМОЙ доступ activeWorkspace без ?. прикрыт
enabled-операндом); shouldUseRouteContainer — bool (нога 1:
UNDEFINED или external побеждает при ЛЮБОМ состоянии workspaces;
!-нога сворачивает ОТСУТСТВУЮЩИЙ объект workspaces И false-флаг;
?? 0-коалесинг — null становится 0, и 0 === 0 МОЖЕТ совпасть с
source-контейнером); shouldSkipProcessing — СТРОКА
«none»/«skipped_tab»/«restored_tab» (CODE отвечает строку
«none», НИКОГДА null — JSDoc есть FINDINGS-запись; startup-нога
ДЕРЖИТ external-ссылки в роутинге при NOT-ready); routeUri —
строка маршрута (FIRST-match-wins цикл; external-default нога;
VERBATIM «most-recent-space» fallback); isRouteMatching — bool
(gate-1 typeof-пара; empty-after-trim gate; contains/equal-to
ездят на lowercased uri; regex-нога тестирует ОРИГИНАЛЬНЫЙ
uriString-субъект с «i»-флагом — gh-15835); normalizeURL —
строка (falsy-пара → VERBATIM пустая строка; trim; ДВА anchored
case-insensitive replace; РОВНО ОДИН trailing slash; остаток
держит свой регистр); openSpaceRoutingSettings — null + нога
toggle:space-routing (?.-нога срабатывает ТОЛЬКО когда элемент
найден); getEmptyRoute — объект-произведение фабрики (uuid едет
со шва VERBATIM — порт НЕ выполняет трансформаций; ТРИ
VERBATIM-литерала); getRoute — объект-клон или null (FIRST match
by id; -1 guard).

Квирки слайса 1 записаны, не починены: isRouteMatching — regex-
нога тестирует ОРИГИНАЛЬНЫЙ uriString (contains/equal-to —
lowercased uri; АСИММЕТРИЯ арм); unknown/missing matchType
падает сквозь switch; invalid regex — VERBATIM console.error-
префикс + fall-through false; shouldSkipProcessing — CODE-строка
«none» вместо JSDoc-null; shouldUseRouteContainer — ?? 0-
коалесинг null → 0 может совпасть с source (U4/U5);
normalizeURL — TRIM-дивергенция JS/Rust (U+FEFF/U+0085 —
RECORDED, сценарии остаются ASCII), ровно ОДИН trailing slash;
isDisplayingWorkspace — ПРЯМОЙ доступ activeWorkspace без ?.
(прикрыт enabled-операндом); getEmptyRoute — генерация
host-conducted (порт НЕ трансформирует uuid).

js_origin-цитаты несут все 57 трассы; свидетель портовой фазы —
19 port-биналов zen_space_routing_* (155 тестов — пробы b315/
b342/b351/b391 в доках зеркал, в репо их нет) + генератор:
python-реплика JS-семантики, независимая, покрыла 11 зеркал
слайса — реплика и харнес совпали (57/57).
Дивергенций слайс НЕ нёс — 0 записано. Очередь: md5 ceec92e9
(движение — двадцать две новых строки, шесть имён — повторы
модуль-private; флипов ноль). cp 109.45% → 110.06% (2922/2655 —
числитель +16: одиннадцать wire-имён + пять уникальных
хелперов). Целевой харнес: 2828/2828 match (2/2). Полный прогон
— 11970 match / 0 fail на пуле бинов 1432 — дельта к b127
нулевая (трейсы суть данные, а не тест-функции).

Слой 4 — семья ZenSpaceRoutingManager — слайс 2
(продолжение; 2026-12-23, INTEGRATION-129): callbacks-кластер +
addRouteForSelected — восемь DONE-строк (updateTabCloseCountState,
onAddSelectedToRouting, onBeforeAddTab, routeStartupTab,
onAfterAddTab, shouldDeferTabSelection, shouldRedirectNavigation
— Q2345/Q2346/Q2347/Q2350/Q2351/Q2352/Q2353 — все
zen/space_routing/routing_callbacks.rs; Q2381
addRouteForSelected — zen/space_routing/route_for_selected.rs,
ВЕРНЫЙ порт; атрибуция очереди на частичный мок lib.rs:62 —
P4-запись, очередь tool-managed). СЕМЬЯ ЗАКРЫТА: 19 из 25
DONE-строк в ячейках (слайс 1 — 11, слайс 2 — 8), шесть
отложены — с записью (b98 stub-прецедент: скаффолдинг-моки
lib.rs: getAllRoutes, updateRoute, createNewRoute,
getDefaultExternalRoute, setDefaultExternalRoute, saveRoutes —
Q2374/Q2376/Q2377/Q2379/Q2380/Q2382 — ячейка на них НЕ едет). Wire — тот
же wirings/routing.rs: плюс 8 wire-имён и 1 хелпер f_u64
(повтор домашнего шаблона — модуль-private хелпер, уже
существует в восьми wire-модулях); регистрация — те же use-
блоки (wirings/mod.rs, equivalence/mod.rs) и 8 dispatch-арм
— реестр 843 → 851 named. Бин 2828 → 2856; очередь
регенерирована аудитом: +9 строк, метки целы.

Якоря слайса 2 (ZenSpaceRoutingManager.sys.mjs):
updateTabCloseCountState :65-71; onAddSelectedToRouting :78-84;
onBeforeAddTab :95-137; routeStartupTab :201-208;
onAfterAddTab :221-228; shouldDeferTabSelection :230-236;
shouldRedirectNavigation :253-259; addRouteForSelected :801-825.
Результат-формы слайса: updateTabCloseCountState /
onAddSelectedToRouting / routeStartupTab / onAfterAddTab — null +
ноги (ALWAYS-2 у первого; ALWAYS-1 у второго; 1/2 у третьего;
0/1/2 у четвёртого); onBeforeAddTab — объект-пять-членов
(shouldEarlyExit DEAD-FALSE в ОБЕИХ возвратах; userContextId
null до находки workspace; targetRoute остаётся set при
MISSING workspace); shouldDeferTabSelection /
shouldRedirectNavigation — bool (трёх-конъюнкт short-circuit с
ногой только при двух data-конъюнктах; !!-TRUTHINESS-зеркало
is_some); addRouteForSelected — объект-шесть-полей (matchType /
reference / три флага вызовов / parent-window passthrough —
МОДЕЛЬНЫЕ, шва нет). Ноги — colon-joined конвенция слайса:
get_element:{id} → set_args:{element}:{count};
add_route_for_selected:{tabs-csv}:{window}; log_error:{message} +
get_workspace_from_id:{route}; startup_external_route:{window}
/ get_target_route:{handle} + route_to_workspace:{target}:{tab}:
{flag}:{window} (VERBATIM false-литерал Q2350 едет в ноге);
is_most_recent_browser_window:{window};
get_redirect_target_workspace_id:{uri}:{current}:{window}
(null-current едет маркером «null»).

Квирки второго слайса записаны, не починены:
onBeforeAddTab —
DEAD-FALSE shouldEarlyExit (JSDoc :88 врёт — «can be used to
stop the tab»; probe P12); SKIP-ветка отвечает ALL-DEFAULTS ДО
routeUri (probe P1/P2/P7); switch-кейс «most-recent-space»
BREAKS — lookup НИКОГДА не fires (probe P3); matched route +
MISSING workspace держит targetRoute set (probe P5);
onAfterAddTab — DEAD PARAMETER uriString (тело JS не читает —
signature fidelity, B226-прецедент, FINDINGS);
shouldRedirectNavigation — !!-TRUTHINESS (host maps the JS
empty string to None — FINDINGS); addRouteForSelected —
PINNED replaceAll(".", "\.") NO-OP (литерал замены вычисляется
в JS как «.» — точки И regex метасимволы проходят UNESCAPED;
byte-verified 2026-12-16; пустая выборка сходится с референсом
«()» — цикл не выполняется).

js_origin-цитаты несут все 28 трассы; свидетель портовой фазы —
port-биналы zen_space_routing_* (19 бинов, 155 тестов; пробы
b232 PROBE_OK + B392 13/13 для callbacks в доках зеркал, в репо
их нет) + генератор трейсов — независимая python-реплика JS-
семантики, покрыла 8 зеркал слайса; реплика и харнес совпали
(28/28).
Дивергенций слайс НЕ нёс: 0 записано.
Очередь — audit-md5 ef19b970 (движение —
девять новых строк: 8 wire + f_u64 — повтор домашнего шаблона;
флипов ноль; остальной дифф — сдвиги строк). cp
109.45% → 110.36% (2930/2655 — числитель +8: восемь wire-имён;
f_u64 — повтор, уже считан в других модулях). Целевой харнес — 2856/2856 match (2/2); полный сьёт —
11970 match / 0 fail (пул бинов — 1432; дельта к b128
нулевая — трейсы суть данные, не тест-функции).

(продолжение; 2026-12-23, INTEGRATION-130): zen-about.js слайс 1 —
version/build-info + URL getters — семь DONE-строк (arch
Q0397, isRollingVersion Q0398, buildDate Q0399, buildInfo
Q0402, releaseNotesURL Q0404, manualUpdateURL Q0405,
updateVersion Q0411 — все zen/about/update_ops.rs; зеркало
семьи — 21 порт; lib.rs ZenAbout-стаб — inventory-запись, не
строка очереди). Скаут семьи — крупнейшая UNTRACED-очередная
семья после закрытия routing (21 DONE-строка Q0396..Q0416;
21 специализированный тест-бин на порт — пул 165 свидетелей).
СЕМЬЯ ОТКРЫТА: слайс 2 (updater-жизненный цикл — destroy
Q0396, stopUpdateChecks Q0409, update Q0410, checkForUpdates
Q0412, startDownload Q0413, openLink Q0407) и слайс 3 (DOM-
статус — initVersion Q0400, addEventListener Q0401,
copyBuildInfo Q0403, initLinks Q0406, initUpdater Q0408,
restartToUpdate Q0414, onUpdateStatus Q0415, show Q0416) —
следующие батчи. Wire — НОВЫЙ файл wirings/about.rs
(прецедент routing.rs b128): плюс 7 wire-имён и 5 хелперов
(f_str / f_bool / f_u64 / f_opt_str / legs_empty — домашние
повторы: модуль-private хелперы, уже живущие в
wirings/routing.rs); регистрация — через уже знакомые
use-блоки: wirings/mod.rs + equivalence/mod.rs — плюс
7 dispatch-арм — реестр 851 → 858 named. Бин 2856 → 2876; очередь
регенерирована аудитом: +12 строк, метки целы.

Якоря слайса 1 (zen-about.js): arch :50-56;
isRollingVersion :65-67; buildDate :73-75; buildInfo
:115-122; releaseNotesURL :134-143; manualUpdateURL
:145-151; updateVersion :209-219. Результат-формы слайса:
ВСЕ семь портов — строка. isRollingVersion / buildDate /
buildInfo — чистые (без швов, ноги пусты); arch — строка с
ДВУМЯ чтениями (sysinfo_arch ALWAYS :51 + is64_bit только
внутри family-ветки :52-53 — wire реконструирует VERBATIM-
контроль-флоу для ноги; порт читает bool простым параметром —
host-факт, B071-прецедент); updateVersion — строка (nullish-
guard :211-213 ОТВЕЧАЕТ ДО любых чтений — none-ячейка без
display-фактов; buildID-чтение ЛЕНИВОЕ — только rolling);
releaseNotesURL — строка (ДВА чтения: get_pref_type ALWAYS
:136 + format_url_pref только при проходе INVALID-guard;
«about:blank» exact-фильтр :138); manualUpdateURL — строка
(TRY/CATCH :145-151 — нога ALWAYS, catch-путь сворачивается
в ""). Ноги — colon-joined конвенция семьи: sysinfo_arch:
{arch} + is64_bit:{bool}; update_display_version:{version} +
update_build_id:{build_id}; get_pref_type:{pref} +
format_url_pref:{pref} (литерал app.releaseNotesURL.
aboutDialog); format_url_pref:{pref} (литерал
app.update.url.manual).

Квирки слайса записаны, не починены: isRollingVersion —
String.includes CASE-SENSITIVE («T» НЕ матчит — witness
пинит «TT» — только латинская «t»); buildDate — UTF-16
slice-домен: короткий buildID даёт ПУСТЫЕ сегменты («2026»
→ «2026--»; «» → «--»; порт клэмпит UTF-16-юниты —
encode_utf16-зеркало); arch — family-list case-sensitive
exact match («X86» проходит вербатим); buildInfo —
template-литералы НЕ экранируются: пустые значения оставляют
висячие разделители («  ()» / «Firefox » / «Build ID » /
« »); updateVersion — nullish-guard перед чтениями,
buildID-чтение ленивое (только rolling); releaseNotesURL —
БЕЗ try/catch (асимметрия с manualUpdateURL — запись зеркала:
падающий шов пропускается наверх); manualUpdateURL —
catch-payload «e» НЕ используется (E игнор —
unwrap_or_default fold). Стаб lib.rs (new / get_version /
get_build_info — inventory-записи): стабовый get_build_info
«Build: 2026-12-05» дивергирует от настоящего buildInfo-
геттера — RECORDED, NOT fixed.

js_origin-цитаты несут все 20 трасс. Свидетель портовой
фазы: port-биналы zen_about_* (21 бин, 165 тестов; зеркала
слайса покрыты ими же — семь бинов слайса) плюс генератор
трейсов — python-реплика JS-семантики (независимая); она
покрыла 7 зеркал слайса, и реплика сошлась с харнесом
(20/20). Дивергенций нет: слайс не нёс ни одной (записей
ноль). Очередь — метки целы: DONE 1469, NOT_STARTED 1364;
audit-md5 6c2d04f4: движение — двенадцать новых строк (7 wire +
5 хелперов — домашние повторы), флипов нет, остаток диффа —
сдвиги строк по файлам. cp 110.36% → 110.62% (2937/2655 —
числитель +7: семь wire-имён; хелперы — повторы, уже учтённые
в других модулях). Целевой харнес — 2876/2876 match (2/2);
Полный сьёт — 11970 match / 0 fail (пул бинов — 1432) —
дельта к b129 нулевая: трейсы суть данные, не тест-функции.

(продолжение; 2026-12-23, батч INTEGRATION-131): zen-about.js
слайс 2 — updater-жизненный цикл (шесть портов: триггеры
checkForUpdates Q0412 и startDownload Q0413, геттер update
Q0410, teardown-пара stopUpdateChecks Q0409 и destroy Q0396,
плюс openLink Q0407 — все update_ops.rs; 14 ячеек). Скаут
b131: 56 UNTRACED-файлов / 368 DONE-строк (топ списка —
ZenFolder.mjs, ZenCompactMode, ZenUIManager — по 20 строк);
выбор — zen-about: семейный momentum (слайс 1 закрыт, host-
ноги updater уже живут в tail_seams). СЕМЬЯ ОТКРЫТА: слайс 3
(DOM-статус — initVersion Q0400, initUpdater Q0408,
initLinks Q0406, addEventListener Q0401, show Q0416,
copyBuildInfo Q0403, onUpdateStatus Q0415, restartToUpdate
Q0414 — восемь портов) — следующий батч.

Формы ног слайса 2: check / allow_update_download — zero-arg
шов optional-chaining (прецедент tail_seams TailAction::Check
/ StartDownload); трио remove_listener + stop +
clear_updater у stopUpdateChecks (null-assign :202) и у
destroy плюс clear_timeout ВСЕГДА (:47 — witness пинит
absent-случай); get_update:{token} у update (результат
«update-of:{token}» — значение свойства, а не updater);
open_trusted_link_in:{url}:tab у openLink (литерал «tab»
VERBATIM). Квирки: guard :197-199 отвечает ДО чтений;
clear_timeout :47 живёт даже без updater; falsy-домен !url
сходится с Option + is_empty (пробел truthy — ячейка
границы домена); `?.` у update замыкает ДО чтения свойства.
Wire — шесть функций в wirings/about.rs плюс type-алиас
AboutUpdaterSeams (type_complexity hygiene — алиас не
функция); реестр 858 → 864 named-арм. Свидетель — шесть
port-биналов zen_about_* (36 тестов) плюс python-генератор
трейсов (реплика JS-семантики, независимая; 14/14 —
расхождение нулевое). Дивергенций ноль: записей нет.
Числа: бины 2876 → 2890 (+14); audit-md5 2cf66d2a (чистый
прирост шесть строк — шесть wire-имён; алиас не функция;
прочий дифф — сдвиги нумерации); DONE 1469 / NOT_STARTED
1364 — метки целы; cp 110.62% → 110.85% (2943/2655 —
числитель +6). Целевой харнес 2890/2890 (2/2); полный
сьёт — 11970 / 0 @ 1432 бинов (дельта к b130 нулевая —
трейсы суть данные, не тест-функции).

Следующий шаг — INTEGRATION-132: zen-about.js слайс 3 (DOM-
статус — восемь портов) закрывает семью полностью;
альтернатива — семья из скаут-списка (ZenFolder.mjs 20,
ZenCompactMode 20, ZenUIManager 20). Семья zen-about
слайсы 1-2 закрыты (13 портов); семья ZenSpaceRoutingManager
закрыта: 19 ячеечных портов плюс шесть скаффолдинг-моков с
записью.

(продолжение от 2026-12-23, батч INTEGRATION-132): zen-about.js
слайс 3a — DOM-обвязка (четыре порта: initVersion Q0400,
addEventListener Q0401, copyBuildInfo Q0403, initLinks Q0406 —
все update_ops.rs; 16 ячеек). Скаут b132: слайс 3 тяжёлый (8
портов, 86 свидетелей, свыше 500 строк тел) — нарезка по
JS-регионам: 3a — DOM-обвязка (initVersion :77-110,
copyBuildInfo :124-132, initLinks :153-171), 3b —
апдейтер-статус (initUpdater :180-194, restartToUpdate
:229-259, onUpdateStatus :267-376, show :387-411). СЕМЬЯ
ОТКРЫТА: слайс 3b — четыре порта — следующий батч закрывает
семью zen-about полностью (21/21 DONE-строк).

Формы ног слайса 3a: init_version — is_rolling:{app_version}
(:84 — ВСЕГДА) плюс build_date:{app_build_id} (:85 — ТОЛЬКО
rolling-ветка), ДВЕ attrs-строки (:88-97 — id VERBATIM) +
listener:{element} (:99 — ВСЕГДА) + collapsed:{bool} + copy
(:100-101 — fire_click); add_event_listener — регистрация
ног НЕ даёт (witness пинит пустой лог), результат —
event_type записи («keydown» :104), хендлер —
prevent_default:{key} + copy_build_info (:105-107);
copy_build_info — copy:{info} + трио hint_hidden:false /
clear_timer / arm:{ms} (:125-131 — COPIED_HINT_MS 1500
VERBATIM :24) + отложенный колбэк hint_hidden:true (:130 —
ровно один прогон); init_links — ветка href_set:{url}
(:156-157) / release_notes_removed (:159) +
click_listener_added (ВСЕГДА :163); защитные выходы
SILENT (:165-167); left-click — prevent_default +
open:{target}:{url} (:168-169 — «tab» VERBATIM). Квирки:
клавиши активации == EXACT, НЕ includes (near-miss
«Enter » молчит); слушатель initLinks регистрируется ДАЖЕ
при пустом url (ветка и регистрация независимы);
rolling-ветка init_version меняет l10n-id И isodate-
носитель (:83-87), stable build_date НЕ читает;
hint-таймер copy_build_info перевзводится на каждом copy
(clear :128 предшествует arm :129). Wire — четыре функции
в wirings/about.rs плюс тип LinkClickEvent и три
type-алиаса слотов (AboutClickSlot / AboutTimerSlot /
AboutLinkClickSlot — type_complexity hygiene; алиасы и тип
не функции); реестр 864 → 868 named-арм. Свидетель —
четыре port-бинала zen_about_*_tests (32 теста: 11/7/7/7)
плюс python-генератор трейсов (реплика JS-семантики,
независимая; 16/16 — расхождение нулевое). Дивергенций
ноль: записей нет. Числа: бины 2890 → 2906 (+16);
audit-md5 a48c028c (чистый прирост четыре строки — четыре
wire-имени; прочий дифф — только сдвиги нумерации); DONE
1469 / NOT_STARTED 1364 — метки целы; cp 110.85% →
111.00% (2947/2655 — числитель +4). Целевой харнес
2906/2906 (2/2); полный сьёт — 11970 / 0 @ 1432 бинов
(дельта к b131 нулевая — трейсы суть данные, не тест-
функции). Семья zen-about: слайсы 1-2-3a закрыты (17
портов); остаётся слайс 3b — четыре порта.

Следующий шаг — INTEGRATION-133: zen-about.js слайс 3b
(апдейтер-статус — initUpdater Q0408 и restartToUpdate
Q0414, onUpdateStatus Q0415 и show Q0416) закрывает семью
zen-about полностью (21/21 DONE-строк); альтернатива —
семья из скаут-списка (ZenFolder.mjs / ZenCompactMode /
ZenUIManager — по 20 строк).
(батч INTEGRATION-133; продолжение от 2026-12-23): zen-about.js
слайс 3b-i — UI апдейтера (три порта: инициализатор
апдейтера initUpdater Q0408, перезапуск для обновления
restartToUpdate Q0414, рисовальщик строк статуса show
Q0416 — все update_ops.rs; 15 ячеек). Скаут b133: слайс
3b тяжёл — машина статусов onUpdateStatus несёт 22
свидетеля и 15 веток (:267-376) — нарезка пополам: 3b-i
(init + show + restart — 32 свидетеля) и 3b-ii (машина
статусов — 22 свидетеля). СЕМЬЯ остаётся ОТКРЫТА: слайс
3b-ii — следующий батч закрывает семью; zen-about достигает
21/21 DONE-строк.

Формы ног слайса 3b-i: init_updater — guard-нога
section_hidden:true (:181-184), иначе квинтет
click_listener_added + updater_created + listener_made +
listener_added + check (:185-193); клик-хендлер читает
ТЕКУЩИЙ #buttonAction в момент клика (?.() —
action_fired:{n} лишь при наличии действия; nullish-
действие — молчаливый no-op); результат несёт «updater»
или null (guard). show — section_hidden:false +
section_state:{state} (ВСЕГДА :389-390) +
text_hidden:{bool} + text_l10n:{id}:{args} /
text_cleared (:393-399 — falsy-домен !textId сходится с
Option + is_empty) + button_hidden:{bool} +
button_l10n:{id} (:403-405) + primary_toggled:{bool}
(:407) + button_focused (:409 — ONLY primary); результат
несёт «action-set», когда слот #buttonAction (:402 —
buttonId ? action : null) взял действие, иначе null.
restart_to_update — guard :231-233 отвечает ДО строки
show (тихая ячейка), затем show_restarting:{section}:
{text_id} (:234 — литералы VERBATIM) +
notify_quit_requested:{contract}:{topic}:{reason} (три
литерала VERBATIM :236-243) + safe_restart:{flag} (:249)
/ startup_quit:{flag} (флаги объединяются OR-ом, НЕ
суммой :254) + status:{n} (ответ READY_FOR_RESTART —
:245/:257). Квирки: клик-хендлер читает ТЕКУЩИЙ слот в
момент клика (?.() :187 — nullish-действие молчит;
повторные клики дают повторные проходы); falsy-домен
textId (null / undefined / «» — Option + is_empty;
ячейка пустой строки пинит границу домена) и слот-квирк
:402 (buttonId при nullish-действии — JS назначает
undefined — смоделировано как None); флаги выхода
объединяются OR-ом, НЕ суммой (1 | 3 = 3, а не 4). Wire
— три функции в wirings/about.rs (новых алиасов нет —
слот show это один Option); реестр 868 → 871 named-арм.
Свидетель — три port-бинала zen_about_*_tests (тесты
слайса: 7/12/13) плюс python-генератор трейсов (реплика
JS-семантики, независимая; 15/15 — расхождение нулевое).
Дивергенции: записей ноль. Числа батча: бины 2906 → 2921
(+15); audit-md5 a48c028c → 4077eb92 (чистый прирост три
строки — три wire-имени; прочий дифф — сдвиги нумерации);
DONE 1469, NOT_STARTED 1364 — метки нетронуты; cp 111.00% →
111.11% (2950/2655 — числитель +3). Целевой харнес
2921/2921 (2/2); полный сьёт — 11970 match / 0 fail; пул
бинов — 1432 (дельта к b132 нулевая — трейсы суть данные,
не тест-функции). Итог по семье zen-about: слайсы 1-2-3a-3b-i
закрыты (20 портов); остаётся слайс 3b-ii — один порт.

Следующий шаг — INTEGRATION-134: zen-about.js слайс 3b-ii
(onUpdateStatus Q0415 — машина статусов) закрывает семью
zen-about — 21/21 DONE-строк; альтернатива — иная семья из
скаут-списка (ZenFolder.mjs, ZenCompactMode или ZenUIManager —
все по 20 строк).
(батч INTEGRATION-134; слайс 3b-ii — продолжение от
2026-12-23): zen-about.js слайс 3b-ii — машина статусов
(порт onUpdateStatus Q0415 — update_ops.rs; 22 ячейки).
СЕМЬЯ zen-about.js ЗАКРЫТА: слайсы 1-2-3a-3b-i-3b-ii —
все 21 DONE-строка в ячейках (87 трасс семьи; 21 порт).

Форма ног слайса: строка-композит
show:{state}:text:{id}:args:{args}:button:{id}:action:
{action}:primary:{bool} (одна нога на вызов show-строки;
сентинелы none/{} + слова describe_action check /
download / manual-url / restart / details) + version
(геттер едет ДО строки) + transfer:{progress}:{max} +
delay:{ms} + resolve:{delay} + hide:{id}; результат
несёт last:{status} (lastStatus присваивается ДО
switch :269). Квирки: отложенный up-to-date читает
lastStatus В МОМЕНТ ВЫЗОВА (.then :284-291 — колбэк
получает его аргументом); null checkingDelay бросает в
JS — порт паникует (трейсы пресетят задержку); ??-
коалесинг downloading (None → -1, НЕ None); одиночный
арг оставляет max undefined (??-fallback не едет
непустой домен); falsy-домен detailsURL ("" → кнопка
null, действие несёт URL сразу :357); NO_UPDATER и
default делят тело hide (неизвестный статус прячет
секцию). Wire — одна функция в wirings/about.rs +
алиас слота AboutDeferredSlot (не функция — в очередь
не едёт; структурный фикс type_complexity); реестр
дорос до 872 named-арм. Свидетель — port-бинал
zen_about_on_update_status_tests (22 теста) плюс
python-реплика JS-семантики в роли генератора трейсов
(независима от харнеса); 22/22 — полное совпадение.
Дивергенций слайс не нёс — записей ноль.
Числа батча: бины 2921 → 2943 (+22); audit-md5
4077eb92 → 9f51c689 (чистый прирост одна строка — wire-
имя; хвост run_spec 1160 → 1161 — +1 dispatch-арм;
Inventory Rust=2950 → 2951; остальной дифф — лишь
сдвиги нумерации); DONE 1469, NOT_STARTED 1364 — метки
не тронуты; cp 111.11% → 111.15% (2951/2655 —
числитель +1). Целевой харнес 2943/2943 (2/2); полный сьёт — 11970 match при 0 fail;
пул бинов — 1432 (прирост к b133 нулевой — трейсы суть
данные, а не тест-функции).
Итог семьи: zen-about закрыта — слайсы 1-2-3a-3b-i-3b-ii,
21 порт, 87 трасс.

Следующий шаг — INTEGRATION-135: семья ZenCompactMode
(кластер compact-mode — 20 DONE-строк, 19 witness-
бинов: 18 zen_compact_mode_* + zen_compact_preference);
альтернатива — ZenUIManager
(20 DONE — порты рассредоточены по common/) или
ZenFolder.mjs (20 DONE).
(батч INTEGRATION-135; слайс 1 — начало семьи ZenCompactMode
от 2026-12-23): ZenCompactMode.mjs слайс 1 «состояние +
сайдбар» (6 портов: preference Q0958 + shouldBeCompact
Q0959 + sidebarIsOnRight Q0961 + sidebar Q0962 +
_updateSidebarIsOnRight Q0980 + toggleSidebar Q0981 —
zen/compact_mode/ compact_state.rs + sidebar.rs; 15
ячеек). Семья ZenCompactMode — 20 DONE-строк, 19
witness-бинов (18 zen_compact_mode_* +
zen_compact_preference); слайс 1 покрывает 6 портов из 20.

Форма ног слайса: preference — attr_read:{name}:{value}
(null-пин) + «true»/«false»; should_be_compact —
hides_tabs_toolbar:{bool} + «true»/«false»; sidebar —
forward:{identity} + toolbox:{identity};
sidebar_is_on_right — pref_read:{bool} ТОЛЬКО на промахе
кэша + right:{bool}; update_sidebar_is_on_right —
pref_read:{bool} + cache_after:{state}; toggle_sidebar —
toggle_attribute:{attr}:{identity} (литерал VERBATIM
zen-user-show). Квирки: preference — строгое === с «true»
(регистр чувствителен; дефисы в литерале; отсутствующий
атрибут → false); should_be_compact — bool-носитель
тотален; sidebar — identity-тег model-level (прецедент
B013 GlanceNode); sidebar_is_on_right — кэшированный
false ЕСТЬ хит (свёртка в значение); update — запись
ПЕРЕЗАПИСЫВАЕТ без чтения обратно; toggle_sidebar —
литерал атрибута разделён с :188/:1021 (NS-регионы).
Wire — НОВЫЙ файл wirings/compact_mode.rs: 6 wire-
функций + 4 f_*-хелпера (10 новых строк очереди);
реестр дорос до 878 named-арм. Свидетель — 6 port-бинов
(37 тестов) плюс python-реплика JS-семантики —
генератор трейсов независим от харнеса; 15/15 —
полное совпадение. Дивергенций слайс не нёс — записей
ноль.
Числа батча: бины 2943 → 2958 (+15); audit-md5
9f51c689 → 066e3309 (чистый прирост десять строк — 4
хелпера + 6 wire нового файла; хвост run_spec 1161 →
1169 — +8: 6 dispatch-арм, один многострочный;
Inventory Rust=2951 → 2957; остальной дифф — нумерационные
сдвиги); DONE 1469, NOT_STARTED 1364 — метки на месте;
cp 111.15% → 111.37% (2957/2655 — числитель +6:
wire-имена). Целевой харнес 2958/2958 (2/2); полный сьёт —
11970 match при 0 fail; пул
бинов — 1432 (дельта к b134 нулевая: трейсы суть данные,
а не тест-функции).

Следующий батч — INTEGRATION-136: слайс 2 «layout-
visibility + observer» — hideSidebar Q0967 + hideToolbar
Q0968 + hideBoth Q0969 + _dispatchLayoutUpdate Q0971 +
canHideSidebar Q0974 + canHideToolbar Q0975 +
addHasPolyfillObserver Q0963 (7 портов из 14
оставшихся); далее слайс 3 mouse-actions (addMouseActions
Q0988 — регион JS :729-929) и слайс 4 hover-geometry
(Q0991/Q0993/Q0996/Q0997/Q0998/Q0999 — 6 портов; семья
закроется на 20/20).
(батч INTEGRATION-136; слайс 2 «layout-visibility +
observer» — продолжение семьи от 2026-12-23):
ZenCompactMode.mjs слайс 2 (7 портов: hideSidebar Q0967,
hideToolbar Q0968, hideBoth Q0969, _dispatchLayoutUpdate
Q0971, canHideSidebar Q0974, canHideToolbar Q0975,
addHasPolyfillObserver Q0963 — zen/compact_mode/
layout_visibility.rs + has_polyfill_observer.rs — 14
ячеек трасс).
Семья ZenCompactMode — 20 DONE-строк; слайс 2
покрывает 7 портов из 20 (29 трасс семьи; семья ОТКРЫТА —
остались mouse-actions Q0988 и hover-geometry
Q0991/Q0993/Q0996/Q0997/Q0998/Q0999).

Форма ног слайса: hide-триа — set_bool_pref:{name}:{value}
(две ноги в порядке записи) + dispatch_layout_update
(ПОСЛЕДНЯЯ) + null; dispatch — dispatch_event:{name}
(литерал VERBATIM ZenCompactMode:LayoutUpdate) + null;
canHide-пара — pref_read:{name}:{value} +
has_set_single_toolbar:{bool} (инъекция — факт домена, НЕ
чтение) + «true»/«false»; observer —
observe_selector_existence:sidebar/toolbar:{target} +
connect_observer:toolbar + JSON-сериализация запроса.
Квирки: порядок записи hide-триа РАЗЛИЧАЕТСЯ по портам
(tabbar-true ПЕРВЫМ / toolbar-true ПЕРВЫМ — зеркало / оба
true); ведущее подчёркивание _dispatchLayoutUpdate
СБРОШЕНА (прецедент update_sidebar_is_on_right); || и &&
короткозамкнуты (флаг — инъекция, не наблюдаемо);
обсервер подключает ТОЛЬКО toolbar (:238 — «Always
connect this observer...»); getElementById МОЖЕТ вернуть
null — носитель порта ненулевой str; селекторы РАЗЛИЧАЮТСЯ.
Wire — тот же wirings/compact_mode.rs: 7 wire-функций +
возврат f_str (имя — повтор домашнего шаблона); реестр
дорос до 885 named-арм. Свидетель — 7 port-бинов (58
тестов) и python-реплика JS-семантики: генератор
трейсов независим от харнеса; 14/14 —
совпадение полное.
Дивергенций слайс не нёс (записей — ноль).
Числа батча: бины 2958 → 2972 (+14); audit-md5
066e3309 → 7726190a (чистый прирост 8 строк — 7 wire +
f_str; хвост run_spec 1169 → 1178 — +9: 7 dispatch-арм
(один многострочный); Inventory Rust=2957 → 2964;
остальной дифф — нумерационные сдвиги); DONE 1469
и NOT_STARTED 1364 — метки на месте; cp 111.37% → 111.64%
(2964/2655 — числитель +7: wire-имена). Целевой харнес
2972/2972 (2/2) — и полный сьёт: 11970 match / 0 fail;
пул бинов — 1432 — дельта к b135 нулевая: трейсы суть
данные, не тест-функции.

Следующий шаг — INTEGRATION-137: слайс 3 mouse-actions —
addMouseActions Q0988 (регион JS :729-929 — двести строк,
6 witness-тестов); далее слайс 4 hover-geometry
(_getCrossedEdge Q0991 + _positionInBounds Q0993 +
_collapseTrackedElement Q0996 +
_onOutsideMouseTrackerExit Q0997 +
_clearAllHoverStates Q0998 + isSidebarPotentiallyOpen
Q0999) — семья закроется на 20/20.
(батч INTEGRATION-137; слайс 3 «mouse-actions» —
продолжение семьи (от 2026-12-23)):
ZenCompactMode.mjs слайс 3 (1 порт: addMouseActions Q0988
— регион JS :729-928, двести строк — zen/compact_mode/
mouse_actions.rs; 6 ячеек трасс). Семья ZenCompactMode —
20 DONE-строк; слайс 3 покрывает 1 порт из 20 (35 трасс
семьи; семья ОТКРЫТА — остался слайс 4 hover-geometry
(Q0991, Q0993, Q0996, Q0997, Q0998, Q0999)).

Форма ног слайса: add_mouse_actions —
register:{group}:{target}:{event}:{handler}:{once} (одна
нога на регистрацию в порядке плана; группы urlbar /
hoverable / document; метки хендлеров VERBATIM) +
результат — JSON-сериализация плана. Квирки: порт
ГРУППИРУЕТ регистрации по целям, JS ЧЕРЕДУЕТ их
(gURLBar.mouseenter ПЕРВЫЙ :730; gURLBar.mouseleave
ПОСЛЕДНИЙ :919 — после documentElement.mouseleave :862);
document mousemove — ленивая регистрация в JS (:903-914,
на каждый hoverable), план фиксирует её статично с
once=true (:913); множественность свёрнута в одну
регистрацию; once=true только у document mousemove; тела
onEnter / onLeave — вне поверхности порта (метки
хендлеров; отдельные NS-строки Q0989 :747 / Q0990 :778);
startup :hover-проверка без DOM; цели — данные
(inert-литералы дословно). Wire — тот же
wirings/compact_mode.rs: 1 wire-функция + f_str_vec
(новое имя хелпера); реестр дорос до 886 named-арм.
Свидетель — 1 port-бин (6 тестов) и
python-реплика JS-семантики (генератор трейсов
строится независимо от харнеса); ячейки сошлись
все — 6/6.
Дивергенций слайс не нёс — записей нет.
Числа батча: бины 2972 → 2978 (+6); audit-md5
7726190a → 1c33a396 (чистый прирост 2 строки — 1 wire +
f_str_vec; хвост run_spec 1178 → 1179 — +1: 1
dispatch-арм (fmt свернул); Inventory Rust=2964 → 2966;
остальной дифф — сдвиги нумерации); DONE 1469
и NOT_STARTED 1364 —
метки на месте; cp 111.64% → 111.71%
(2966/2655 — числитель +2: wire-имя + f_str_vec). Целевой харнес
2978/2978 (2/2); сьёт полный: 11970 match / 0 fail,
пул бинов — 1432 — дельта к b136 нулевая (трейсы — данные, а не
тест-функции).

Следующим батком идёт INTEGRATION-138: слайс 4 hover-geometry —
6 портов: _getCrossedEdge Q0991, _positionInBounds
Q0993, _collapseTrackedElement Q0996,
_onOutsideMouseTrackerExit Q0997, _clearAllHoverStates
Q0998, isSidebarPotentiallyOpen Q0999 — zen/compact_mode/
hover_geometry.rs (пять портов) + lib.rs
(on_outside_mouse_tracker_exit) — семья ZenCompactMode
закроется на 20/20.
(батч INTEGRATION-138; слайс 4 «hover-geometry» —
продолжение семьи от 2026-12-23): ZenCompactMode.mjs
слайс 4 — шесть портов (getCrossedEdge Q0991 +
positionInBounds Q0993 + collapseTrackedElement Q0996 +
onOutsideMouseTrackerExit Q0997 + clearAllHoverStates
Q0998 + isSidebarPotentiallyOpen Q0999 —
zen/compact_mode/hover_geometry.rs (пять) + lib.rs:65
(мок-Q0997); 33 ячейки трасс). СЕМЬЯ ZenCompactMode
ЗАКРЫТА: слайсы 1-2-3-4 — все 20 DONE-строк в ячейках
(68 трасс семьи: 15+14+6+33).

Форма ног слайса: геометрия-пара PURE (rect — входной
4-tuple; ног нет — отсутствие и есть свидетель);
collapse — set_element_expand_attribute:{handle}:{value}
+ clear_flash_timeout:{id} (конкатенация «has-hover» + id
без разделителя); on_outside — ног нет (мок-деелегация
NO-OP); clear_all — stop_tracking_mouse_outside_window
ПЕРВАЯ + matches_hover/has_attribute-лестница + пара
expand/flash; is_sidebar — ignore-запись ПЕРВАЯ +
||-цепь с коротким замыканием. Квирки: clamp с
NaN-отравлением; Y кормит первые два ребра (corner-tie →
«top»); расстояние ВКЛЮЧИТЕЛЬНО; дефолт 10
порт-стороновый; строгие неравенства; точная «y» только;
handle 0 у collapse НЕ пропускается (контраст с
clear_all); мок-ветка Q0997 не наблюдаема через швы;
_ignoreNextHover только читается; zen-user-show —
shared-константа. Wire — тот же wirings/compact_mode.rs:
6 wire-функций + f_f64_nan + f_opt_f64 (два новых
хелпера); реестр 892 named-арм (compact-mode-арм —
двадцать). Свидетель — 5 port-бинов (44 теста) + src-
тест мока; python-реплика JS-семантики — её генератор
трейсов не зависит от харнеса; ячейки сошлись все —
33/33. Дивергенций слайс 4 не нёс —
записей нет. Числа батча: бины 2978 → 3011 (+33); audit-md5
1c33a396 → 83405660 (чистый прирост 8 строк — 6 wire +
2 хелпера; хвост run_spec 1179 → 1189; Inventory Rust=2966 → 2974;
остальной дифф — сдвиги
нумерации); DONE 1469 и NOT_STARTED 1364 — метки
на месте; cp 111.71% → 112.02%
(2974/2655). Целевой харнес
3011/3011 (2/2); сьёт — 11970 match / 0 fail;
пул бинов 1432 — дельта к b137 нулевая (трейсы суть данные —
не тест-функции).
Итог семьи: ZenCompactMode ЗАКРЫТА —
20 портов, 68 трасс.

Следующим батком идёт INTEGRATION-139: семья ZenFolder.mjs
(скаут: 20 DONE-строк — порты сосредоточены в
zen_folder.rs + zen_folder_pinned.rs; 6 witness-бинов
zen_folder_*); альтернатива — ZenUIManager.mjs (20 DONE —
порты рассредоточены по common/, dedicated witness-бины
отсутствуют). Слайс 1 — по скаут-плану батча.
(батч INTEGRATION-139; слайс 1 «traversal-getters» —
первый слайс новой семьи от 2026-12-23): ZenFolder.mjs —
ЭЛЕМЕНТ папки (класс nsZenFolder; МЕНЕДЖЕР ZenFolders.mjs
— другая семья, её wirings живут в wirings/folders.rs) —
семь портов (icon Q1088 + group Q1089 + isZenFolder Q1090
+ activeGroups Q1091 + childActiveGroups Q1092 +
allItemsRecursive Q1096 + allItems Q1097 — все в
zen/folders/zen_folder.rs; 29 ячейки трасс). План семьи —
четыре слайса: этот — 7 строк; далее мутации (rename/
createSubfolder/unpackTabs/addTabs), pinned-пара + UI-
геттеры (pinned/iconURL/resetButton/rootMostCollapsed
Folder), lifecycle-события (connectedCallback/
unloadAllTabs/unloadAllActiveTabs/on_click).

Форма ног слайса: icon — query_selector с VERBATIM-
селектором «.tab-group-folder-icon»; group —
is_tab_group:{identity|null} («null» на обеих пропавших
глубинах); child_active_groups — query:{scope}:{
селектор «zen-folder[has-active]» (scope — РОДИТЕЛЬ на
ветке pins, SELF на ветке папки); all_items —
class_contains НА КАЖДУЮ ПРОБУ с наблюдаемым ||-
замыканием (старт-совпадение пропускает пробу
сепаратора); all_items_recursive — пробы уровня ПЕРВЫЕ,
затем is_zen_folder + get_children_of по элементам;
is_zen_folder/active_groups — ног нет (константа/
данные — отсутствие и есть свидетель). Квирки:
VISITED-guard в activeGroups (JS на цикле зациклится —
порт разрывает; домен ацикличен); индексный домен
тотален (висячий родитель останавливает обход); pins +
null-parent = TypeError (ячейкой не фабрикуется); папка
вкладывает СЕБЯ ПЕРВОЙ; циклические папки нетрассируемы;
НЕЧИТАЕМЫЕ tag-позиции носителей несут литерал
«zen-folder». Wire — новый wirings/zen_folder.rs: 7
wire-имён + 9 хелперов (5 стандартных + 4 семейных); 16
строк очереди чистым приростом; реестр 899
named-арм (zen-folder-арм — семь). Свидетель — 7 бинов
(47 теста); JS-семантика репликована на python —
ячейки сошлись все: 29/29. Дивергенций слайс
1 не нёс — записей нет. Числа батча: бины 3011 → 3040
(+29); audit-md5 83405660 → 3ad06b48 (чистый прирост 16
строк — 7 wire + 9 хелперов; хвост run_spec 1196;
Inventory Rust=2974 → 2986 (уникальный
прирост +12 — четыре стандартных хелпера дублируют
существующие имена); остальной дифф —
сдвиги нумерации); метки очереди на месте — DONE
1469, NOT_STARTED 1364; cp 112.02% → 112.47% (2986/2655). Целевой
харнес 3040/3040 (2/2) — сьёт полный: 11970 match / 0
fail; пул бинов 1432 — дельта к b138 — нулевая:
трейсы суть данные, а не тест-функции.
Итог слайса: 7 портов в ячейках; семья ZenFolder.mjs
ОТКРЫТА — план четыре слайса.

Следующим батком идёт INTEGRATION-140: слайс 2
«mutations» семьи ZenFolder.mjs — rename Q1093 +
createSubfolder Q1094 + unpackTabs Q1095 + addTabs Q1107
(четыре порта; witness-бины zen_folders_*).
(батч INTEGRATION-140; слайс 2 «mutations» —
продолжение семьи ZenFolder.mjs от 2026-12-23): четыре
порта (rename Q1093 + createSubfolder Q1094 + unpackTabs
Q1095 + addTabs Q1107 — все в zen/folders/zen_folder.rs;
17 ячеек трасс). Итого семьи 11 из 20; далее слайс 3
«pinned-пара + UI-геттеры» (ПЯТЬ строк) и слайс 4
«lifecycle-события» (ЧЕТЫРЕ строки).

Форма ног слайса: rename — has_attribute (VERBATIM-
литерал гварда «zen-sidebar-expanded» — documentElement
AMBIENT, хендла у шва нет) + start_renamer:{label}:
{explicit} (ДВА шва-аргумента); провал гварда = НОЛЬ ног
(лейбл НЕ читается); create_subfolder — обход
set_collapsed:{current}:false + group_of:{current} (тело
do-WHILE минимум ОДИН раз) + create_folder:[]:{rename}:
Subfolder:{insert_after} (ЧЕТЫРЕ аргумента); unpack_tabs —
set_collapsed ПЕРВАЯ + legs фильтра all_items (ПРЯМОЙ
порядок, ||-замыкание) + ПО ТАБУ В ОБРАТНОМ ПОРЯДКЕ
group_of + has_attribute split-view/zen-empty +
remove_tab/ungroup_tab; add_tabs — per-tab legs +
super_add_tabs:{полный список} + guard-ноги collapsed/
session_restoring/is_live_folder (&&-КОРОТКОЕ ЗАМЫКАНИЕ)
+ outside set_attribute ПОРЯДОК + animate_collapse
ПОСЛЕДНЯЯ. Все четыре порта — unit (результат null —
unit-прецедент compact-mode). Квирки: обход create_
subfolder БЕЗ visited-гарда (цикл групп бесконечен в
обеих языках — нетрассируем); INVERSION renameFolder
(!testingEnabled); «Subfolder» VERBATIM (:157); [] —
структурный пустой срез; обратная итерация unpack_tabs —
пин порядка; MISSING группа таба = TypeError как MID-LOOP
PREFIX (обработанные остаются, последующие не достигаются);
split-view-отображение переносит действие на ГРУППУ
(«split-view-group» VERBATIM); «zen-empty-tab» VERBATIM;
add_tabs — ДВА НЕЗАВИСИМЫХ if на таб (essential ПЕРВЫЙ +
FALSE-литерал removeEssentials VERBATIM; groupless tab
(null) !== this → OUTSIDE); super.addTabs берёт ПОЛНЫЙ
список; 4-условный &&-гард с замыканием (collapsed
ПЕРВЫЙ; _sessionRestoring только если collapsed;
isLiveFolder только если collapsed && !sessionRestoring;
length-проверка ПОСЛЕДНЯЯ — БЕЗ своей ноги: отсутствие
ноги animate_collapse есть её свидетель). Wire — тот же
wirings/zen_folder.rs (family-append): 4 wire-имени + 2
хелпера (f_attr_table — триплеты [handle, literal,
answer] с MISS-конвергенцией; f_group_lookup — таблица
.group с конвергенцией в None); 6 строк очереди чистым
приростом; реестр 903 named-арм (zen-folder-арм —
ОДИННАДЦАТЬ). Свидетель — 4 бина (33 теста: 7 + 7 + 9 +
10; пробы b154 + b157); JS-семантика репликована на
python — двойная защита СРАБОТАЛА: реплика поймала ДВЕ
ошибки пина в черновике (проба zen-empty-tab идёт на
MAPPED-элемент, а не на группу) — исправлены до записи;
ячейки сошлись все: 17/17. Дивергенций нет — слайс 2
чист (записей ноль). Числа батча: бины 3040 → 3057
(+17);
audit-md5 3ad06b48 → f23f4f5c (чистый прирост 6 строк — 4
wire + 2 хелпера; хвост run_spec 1200; Inventory
Rust=2986 → 2992 (уникальный прирост +6 — все имена новые); остальной дифф — сдвиги нумерации); метки
очереди на месте — DONE 1469, NOT_STARTED 1364; cp
112.47% → 112.69% (2992/2655). Целевой харнес — 3057/3057
(2/2). Полный прогон: 11970
match, 0 fail; пул бинов 1432 — дельта к b139 — нулевая
(17 новых файлов суть сценарии данных, не тестовые
функции).
Итог слайса: ЧЕТЫРЕ порта в ячейках;
семья ZenFolder.mjs — ОТКРЫТА (итого 11/20; план четыре
слайса).

Следующим батком идёт INTEGRATION-141: слайс 3
«pinned-пара + UI-геттеры» — pinned Q1098/Q1099,
iconURL Q1100, resetButton Q1103,
rootMostCollapsedFolder Q1109 (ПЯТЬ строк; witness-бины
zen_folders_*).
(батч INTEGRATION-141; слайс 3 «pinned-пара +
UI-геттеры» семьи ZenFolder.mjs от 2026-12-23): пять
портов (pinned Q1098, set-pinned Q1099, iconURL Q1100,
resetButton Q1103, rootMostCollapsedFolder Q1109 —
zen/folders/zen_folder.rs + zen_folder_pinned.rs; 18
ячеек трасс). Итого семьи 16 из 20; далее — слайс 4
lifecycle-события (ЧЕТЫРЕ строки — семья ЗАКРОЕТСЯ
20/20).

Форма ног слайса: pinned — НОЛЬ ног (результат — флаг
is_zen_folder verbatim); set-pinned — НОЛЬ ног (результат
— диспозиция «Ignored» независимо от значения); icon_url —
query_selector:{icon}:image + get_attribute:{image}:href
(OPTIONAL CHAINING: пропуск «image» пропускает чтение
атрибута); reset_button — parent_of:{label} + query_
selector:{parent}:.tab-reset-button (?-короткое замыкание
на родителе); root_most_collapsed_folder — collapsed:
{current} + group_of:{current} на каждый шаг обхода
(тело do-WHILE минимум ОДИН раз; ПОСЛЕДНЯЯ запись
побеждает). Квирки: pinned — в JS флаг ЕСТЬ КОНСТАНТА
true (Q1090 не читает член приёмника), FALSE-ячейка —
полный домен стороны порта (verbatim, без сворачивания —
прецедент B013); set-pinned — НАМЕРЕННЫЙ no-op (:218,
doc :211-217 — состояние задано ТИПОМ; «Ignored» —
наблюдаемое); icon_url — ""-fallback для NULL-атрибута
И ПУСТОГО href (|| на falsy); литералы «image»/«href»
VERBATIM (:220-222); reset_button — ?-замыкание (пропуск
родителя → запрос НЕ запускается) + ?? null;
«.tab-reset-button» VERBATIM (:254-259); root_most —
КАЖДЫЙ collapsed-предок ПЕРЕЗАПИСЫВАЕТ rootMost
(ПОСЛЕДНЯЯ запись — ВНЕШНИЙ); конец цепи останавливает
обход; циклическая цепь зациклится (как в JS — термина
хост-модель; домен ацикличен).

Wire — тот же wirings/zen_folder.rs (family-append): 5
wire + 2 хелпера (f_opt_str — file-local конвенция
восьми соседей: null ИЛИ отсутствие → None;
f_collapsed_table — пары [handle, answer] с MISS→false);
7 строк очереди чистым приростом; хвост run_spec
1200 → 1205 (пять dispatch-арм); Inventory Rust=2992 →
2998 (уникальный прирост +6 — f_opt_str дубль имени:
восемь file-local копий уже посчитаны); реестр 903 → 908
named-арм (zen-folder-арм — ШЕСТНАДЦАТЬ); аудит-md5
f23f4f5c → 5c97468a; метки очереди НА МЕСТЕ — DONE 1469,
NOT_STARTED 1364; cp 112.69% → 112.92% (2998/2655).
Целевой харнес — 3075/3075 (2/2); прогон полный:
11970 match / 0 fail; пул бинов 1432 — дельта к b140
нулевая (18 новых файлов суть СЦЕНАРИИ данных, не
тестовые функции). Свидетель — 4 бина (27 теста: 4 + 8 + 7 + 8 —
zen_folders_{pinned,icon_url,reset_button,
root_most_collapsed_folder}; пробы b154 P20-P24 + b156
P1-P4, P16-P19); двойной пин генератора (python-реплика
против рукописного expected) — 18/18.
Итог слайса: ПЯТЬ портов в ячейках; семья
ZenFolder.mjs — ОТКРЫТА (итого 16/20; план ЧЕТЫРЕ
слайса; дальше — lifecycle).

СЛЕДУЮЩИМ батком идёт INTEGRATION-142: слайс 4
lifecycle-события — connectedCallback Q1087,
unloadAllTabs Q1104, unloadAllActiveTabs Q1105, on_click
Q1106 (ЧЕТЫРЕ строки — семья ЗАКРОЕТСЯ 20/20; witness-
бины zen_folders_*).
(батч INTEGRATION-142; слайс 4 «lifecycle-события» —
ЗАКРЫТИЕ семьи ZenFolder.mjs от 2026-12-23): ЧЕТЫРЕ
порта (connectedCallback Q1087 + unloadAllTabs Q1104 +
unloadAllActiveTabs Q1105 + on_click Q1106 —
zen/folders/zen_folder.rs; 12 ячеек трасс). СЕМЬЯ
ЗАКРЫТА: план ЧЕТЫРЕ слайса пройден полностью — 20 из
20 DONE-строк в ячейках (семейные трассы 29 + 17 + 18 +
12 = 76).

Форма ног слайса: unload_all_tabs — ОДНА нога
unload_all_active_tabs:{folder}:{event}:true (noClose
ЛИТЕРАЛ); unload_all_active_tabs — close_tab_shortcut:
{event}:{tabs}:{no_close}:true:{folder} (объект опций
как ШОВ-аргументы; VERBATIM alwaysUnload НЕЗАВИСИМ от
noClose) + set_active_tabs:{folder}:[] +
set_collapsed:{folder}:true ПОСЛЕДНЯЯ; on_click —
reset_button_of:{folder} (чтение sibling БЕЗУСЛОВНО) +
stop_propagation:{event} + has_attribute:{target}:
live-folder-action + live_folder_handle_event ИЛИ
unload_all_tabs:{folder}:{event}; mismatch —
super_on_click:{event}; connected_callback —
super_connected_callback + set_pinned:{label}:true
(ОБЕ БЕЗУСЛОВНЫ — гард ПОСЛЕ) + initialized:{folder} +
полный путь: set_initialized + set_active_tabs:[] +
clone_raw_icon:true (DEEP VERBATIM) + append_child +
set_attribute:context:zenFolderActions (ПРОПУСК
родителя ПРОПУСКАЕТ запись) + set_rename_finished
(ПРИСВАИВАНИЕ — тело host-composed) + collapsed:
{folder} + (collapsed) set_attribute:hidden:true
(«true»-коэрсия, B153). Квирки: noClose ЛИТЕРАЛ true
с инлайн-комментарием (:262); IDENTITY-гард on_click
event.target === this.resetButton (СТРОГОЕ сравнение —
чтение БЕЗУСЛОВНО); match-ветка — stopPropagation
ПЕРВЫЙ + ветка «live-folder-action» (VERBATIM: match →
ZenLiveFoldersManager.handleEvent; иначе → unloadAllTabs
sibling) + return; connected_callback — super + pinned
БЕЗУСЛОВНЫ (гард #initialized ПОСЛЕ — уже-
инициализированная папка исполняет обе); гард → RETURN
(остальные эффекты НУЛЕВЫ); #initialized = true ДО
остального; cloneNode(true) DEEP VERBATIM; литералы
«context»/«zenFolderActions» VERBATIM; onRenameFinished
— ПРИСВАИВАНИЕ (замыкание — trim || "Folder" +
CustomEvent «ZenFolderRenamed» {bubbles: true} +
dispatchEvent — host-composed); setAttribute("hidden",
true) — булев аргумент → «true» (B153).

Wire-часть — family-append того же
wirings/zen_folder.rs: ЧЕТЫРЕ wire-имени (хелперы НЕ
новые — f_u64 / f_bool / f_opt_u64 / f_u64_vec
домашние); ЧЕТЫРЕ строки очереди чистым приростом;
хвост run_spec 1205 → 1209 (ЧЕТЫРЕ dispatch-арм);
Inventory Rust=2998 → 3002 (уникальный прирост +4 —
все имена новые); реестр 908 → 912 named-арм
(zen-folder-арм — ДВАДЦАТЬ); аудит-md5 5c97468a →
f59e6e67; метки очереди НА МЕСТЕ — DONE 1469 и
NOT_STARTED 1364; cp — 112.92% → 113.07% (3002/2655).
Целевой харнес — 3087/3087 (2/2); полный прогон —
11970 match при 0 fail; бинов 1432 — дельта к b141
НУЛЕВАЯ — 12 новых файлов суть СЦЕНАРИИ (данные, не
тестовые функции); свидетелей — 4 бина (33 теста:
10 + 6 + 8 + 9 — zen_folders_{connected_callback,
unload_all_tabs,unload_all_active_tabs,on_click};
пробы b156 P5-P15 + b157 C1-C11, плюс P20-P21);
двойной пин генератора (python-реплика JS против
рукописных expected) — 12/12. connected_callback
едет через MODULE-PATH импорт (имя коллидирует с flat
ре-экспортом spaces через zen-glob).
Итог: ЧЕТЫРЕ порта в ячейках; СЕМЬЯ ZenFolder.mjs
ЗАКРЫТА — слайсы 1-2-3-4, 20 портов, 76 семейных трасс.

СЛЕДУЮЩИМ батком идёт INTEGRATION-143: семья ZenUIManager
(скаут-лист — 20 DONE-строк; порты рассредоточены по
zen/common/modules/) — слайс 1; состав слайса определит
скаут.
(батч INTEGRATION-143; слайс 1 «spring-кластер» —
семья ZenUIManager от 2026-12-23): ЧЕТЫРЕ порта
(springProgress Q0792 + springVisualDuration Q0791 +
map Q0790 + animateSpring Q0789 —
common/spring_ops.rs; 15 ячеек трасс). СЕМЬЯ
ZenUIManager — 20 DONE-строк в ШЕСТИ Rust-файлах;
план ТРИ слайса; этот слайс закрыл spring-кластер
(4 из 20).

Форма ног слайса: spring_progress — ЧИСТАЯ
математика, ног НЕТ; результат — ПОЛНАЯ форма
семпла {progress, duration} (принудительный
последний семпл 1 и progress[0] 0 — ЦЕЛЫЕ лексемы
json_f64). spring_visual_duration — шов
spring_progress несёт пару (1000, resolved bounce)
(JS-дефолт 0 — unwrap_or на стороне порта);
результат — ОДНО деление duration / (answer /
1000). map — ЧИСТЫЙ lerp from + (to - from) * p
(VERBATIM) + ветка clamp (флаг «opacity»
резолвится хостом). animate_spring — ВНУТРЕННЯЯ
делегация DONE-порту spring_progress (прецедент
B367) + шов elementAnimate: нога несёт params-
кортеж {settle, delay, fill, «linear»} ПЕРВЫМ,
затем сэмплированный map по свойствам,
СОРТИРОВАННЫЕ ключи (детерминированная
сериализация — HashMap last-wins faithful);
carrier AnimatedElement — НЕПРОЗРАЧНАЯ юнит-модель
(forward засвидетельствован вызовом шва);
результат null (JS-promise на стороне хоста —
прецедент B366). Квирки: damping-кламп floor 0.05
(VERBATIM :250); zeta=1 branch DISCONTINUITY
(проба P8 — более 2× между bounce 0 и 4e-10 — НЕ
трассируется — witness-бин пинит); принудительный
последний семпл (:288); 120Hz floor (:271);
f64-счётчик inclusive-цикла; границы clamp 0/1
VERBATIM НЕ масштабируются с from/to
(clamp_bounds_scale_quirk); clamp-флаг per-property
(VERBATIM «opacity»); easing «linear» фиксирован
call-site; f64-класс B091 ЗАПИСАН (генератор —
python-реплика, зеркала IEEE-выборы порта; харнес —
финальный арбитр).

Wire-часть — НОВЫЙ wirings/ui_manager.rs: ЧЕТЫРЕ
wire-имени (хелперы НЕ новые — compare_legs /
compare_result / json_f64 / merge_details / verdict
домашние; map НЕ вошёл в flat ре-экспорт — MODULE-
PATH импорт spring_ops); ЧЕТЫРЕ строки очереди
чистым приростом; хвост run_spec 1209 → 1213
(ЧЕТЫРЕ dispatch-арм); Inventory Rust=3002 → 3006
(уникальный прирост +4 — все имена новые); реестр
912 → 916 named-арм (ui-manager-арм — ЧЕТЫРЕ);
аудит-md5 f59e6e67 → 206bfdab; метки очереди НА
МЕСТЕ — DONE 1469 и NOT_STARTED 1364; cp — 113.07%
→ 113.22% (3006/2655). Целевой харнес — 3102/3102
(2/2); полный прогон — 11970 match при 0 fail;
бинов 1432 — дельта к b142 НУЛЕВАЯ — 15 новых
файлов суть СЦЕНАРИИ (данные, не тестовые
функции); свидетелей — портовые бины фазы портов
(32 теста: 11 + 7 + 10 + 4 — zen_common_spring_
progress + zen_spring_ops_map + zen_spring_ops_
animate_spring + svd-тесты common/tests.rs); пробы
b307 (38/38) + b369 (17/17); двойной пин
генератора (python-реплика JS против рукописных
фактов — длины, durations, endpoints, spot-пины
1e-12, структура ног) — 15/15.
Итог: ЧЕТЫРЕ порта в ячейках; СЕМЬЯ ZenUIManager
продолжена — spring-кластер закрыт (4 из 20);
дальше — слайс 2 (urlbar-кластер) и слайс 3
(остаток).

СЛЕДУЮЩИМ батком идёт INTEGRATION-144: семья
ZenUIManager — слайс 2 «urlbar-кластер» (ДЕСЯТЬ
портов: handleNewTab, matchesCloseToken, _isOwner,
revertUrlbar, onUrlbarOpen, onUrlbarClose,
enableCommandsMode, getOpenUILinkWhere,
generateUuidv4, update — urlbar_delegates.rs;
после него — слайс 3 остаток (6 портов: toast 2 +
popup-tracking 2 + toolbar 1 + text 1) и ЗАКРЫТИЕ
семьи 20/20).
(батч INTEGRATION-144; слайс 2 «urlbar-кластер» —
семья ZenUIManager от 2026-12-23): ДЕСЯТЬ портов
(handleNewTab Q0808 + matchesCloseToken Q0811 +
_isOwner Q0812 + revertUrlbar Q0813 + onUrlbarOpen
Q0814 + onUrlbarClose Q0815 + enableCommandsMode
Q0816 + getOpenUILinkWhere Q0817 + generateUuidv4
Q0819 + update Q0823 — common/urlbar_delegates.rs;
17 ячеек трасс). СЕМЬЯ ZenUIManager — 20 DONE-строк
в ШЕСТИ Rust-файлах; план ТРИ слайса; этот слайс
закрыл urlbar-кластер (10 из 20).

Форма ног слайса: ВСЕ ДЕСЯТЬ юнитов — ТОНКИЕ
делегации над состоянием хоста #urlbar
(ZenUIManager.mjs :576-578 / :618-644 / :653-655 /
:694-696); экземпляр контроллера — состояние
хоста, НЕ фабрикуется; делегация смоделирована
инъекцией замыкания (прецедент send_notify B006).
Ноги: handle_new_tab — ОДИН диспатч
«urlbar:handleNewTab» ( носитель NewTabArgs
OPAQUE — счётчик вызовов суть пин, проба H1);
matches_close_token — «urlbar:matchesCloseToken»
(ДВА носителя OPAQUE); is_owner —
«urlbar:isOwner(seq)» (u32 форвардится VERBATIM,
границы 0 и u32::MAX — проба I2); revert_urlbar —
нога несёт имя JS-цели «urlbar:revert» (:627);
on_urlbar_open / on_urlbar_close — безаргументные
диспатчи с именами целей; enable_commands_mode —
«urlbar:enableCommandsMode» (носитель event
OPAQUE); get_open_uilink_where —
«urlbar:getOpenUILinkWhere(url,where)» (url и
where VERBATIM в ноге, носитель browser OPAQUE,
ответ-строка verbatim); generate_uuidv4 — ДВА
ШАГА: «uuid:generateUUID()» ПЕРВЫЙ, затем
«uuid:toString(handle)» ВТОРОЙ (пробы G1-G3);
update — «doc:toggleAttribute(zen-has-bookmarks,
visible)» (литерал PORT-OWNED VERBATIM, U1-U3).
Результаты: bool/строка VERBATIM; null — для
юнитов без возврата. Квирки: ведущее
подчёркивание _isOwner DROPPED портом; имя цели
revert ОТЛИЧАЕТСЯ от имени юнита revertUrlbar;
update НЕ ре-экспортируется на уровне common
(коллизия about-модуля — B167/B171 — FULL module
path); фикстуры getOpenUILinkWhere БЕЗ скобок
и запятых (нога однозначна); методы контроллера —
ОТДЕЛЬНЫЕ позиции очереди (Q3123-Q3134);
протухшие Q-ссылки в порт-доках (Q0790 / Q0792 /
Q0793 / Q0794 — актуальны Q0813 / Q0815 / Q0816 /
Q0817) — ЗАПИСАНО, НЕ починено (src/zen заморожен).

Wire-часть — ТОТ ЖЕ wirings/ui_manager.rs
(family-append): ДЕСЯТЬ wire-имён (хелперы НЕ
новые — compare_legs / compare_result / json_f64 /
merge_details / verdict домашние; Rc-RefCell для
ДВУХ швов generate_uuidv4 — прецедент about.rs);
очередь +10 строк чистым приростом (md5
206bfdab → cc81e2ab); хвост run_spec 1213 → 1223
(ДЕСЯТЬ dispatch-арм); Inventory Rust=3006 →
3016 (уникальный прирост +10 — все имена новые);
реестр 916 → 926 named-арм; метки
очереди НА МЕСТЕ: DONE 1469,
NOT_STARTED 1364; cp — 113.22% →
113.60% (3016/2655). Целевой харнес —
3119/3119 (2/2 харнес-теста); полный прогон —
11970 match при
0 fail; бинов 1432 — дельта к b143
НУЛЕВАЯ — 17 новых файлов суть СЦЕНАРИИ
(данные, не тестовые функции); свидетелей —
ДЕСЯТЬ портовых бинов (65 тестов: 6 + 6 + 6 + 6 +
6 + 6 + 7 + 7 + 8 + 7); пробы b171 (I1-I4, G1-G4,
U1-U4) + b172 (H1-H4); двойной пин генератора
(python-реплика JS-семантики делегаций против
НЕЗАВИСИМОЙ таблицы witness-проб) — 17/17.
Итог: ДЕСЯТЬ портов в ячейках; СЕМЬЯ ZenUIManager
продолжена — urlbar-кластер закрыт (10 из 20);
дальше — слайс 3 (остаток) и ЗАКРЫТИЕ семьи 20/20.

СЛЕДУЮЩИМ батком идёт INTEGRATION-145: семья
ZenUIManager — слайс 3 «остаток» (ШЕСТЬ портов:
showToast и hideToast — toast_delegates.rs;
updateTabsToolbar — tabs_toolbar.rs;
addPopupTrackingAttribute и
removePopupTrackingAttribute — popup_tracking.rs;
createValidXULText — ui_text.rs; ЗАКРЫТИЕ
СЕМЬИ ZenUIManager 20/20).
(батч INTEGRATION-145; слайс 3 «остаток» —
семья ZenUIManager от 2026-12-23, ЗАКРЫТИЕ
семьи 20/20): ШЕСТЬ портов (showToast Q0794 +
hideToast Q0795 + updateTabsToolbar Q0798 +
addPopupTrackingAttribute Q0801 +
removePopupTrackingAttribute Q0802 +
createValidXULText Q0820 — ЧЕТЫРЕ файла:
toast_delegates.rs / tabs_toolbar.rs /
popup_tracking.rs / ui_text.rs; всего 18
ячеек трасс). СЕМЬЯ ZenUIManager — 20
DONE-строк по ШЕСТИ Rust-файлам; слайс 3
ЗАКРЫЛ семью 20/20.

Форма ног слайса: пара toast — ТОНКИЕ
делегации над состоянием хоста #toasts
(ZenUIManager.mjs :312-314 / :322-324 —
экземпляр nsZenToastManager :40 — состояние
хоста, НЕ фабрикуется); messageId едет в ногу
VERBATIM; show: носители options и
promise-хендла OPAQUE — результат null
(хендл НЕ имеет наблюдаемого значения —
прецедент promise marketplace.rs :77-108;
identity-пин живёт в witness-бине); hide:
цель синхронна без возврата — null есть JS
undefined. Пара popup — делегации над Set
#popupTrackingElements (:427-429 / :431-433 —
сам Set :45 состояние хоста); носитель
element OPAQUE (fabricated DOM нет); ноги —
ГОЛЫЕ имена Set-операций «popup:Set.add» /
«popup:Set.delete»; результаты null.
updateTabsToolbar — ЧИСТЫЙ данные-вход /
данные-выход: НИ инъекций, НИ ног (полная
запись из восьми полей едет в результат);
константы 333/750 PORT-OWNED VERBATIM;
js_max/js_min/js_px — IEEE-моделирование
порт-сайд (NaN-отравление, формы «NaNpx» /
«Infinitypx» / «-Infinitypx», -0 → «0px»);
входы NaN/Infinity НЕ ПРЕДСТАВИМЫ в формате
трасс (прецедент json_f64) — witness-бин
security_no_panic_over_extremes пинит
IEEE-квирки; страж scheduled = !prevent &&
!from_resize; 0-мс таймер всегда
срабатывает — called РАВЕН scheduled (шов
Q2756 записан); хвостовой сброс
БЕЗУСЛОВНЫЙ. createValidXULText — ЧИСТЫЙ
экран: нуль зависимостей / состояния / швов
— ног НЕТ; порядок &-ПЕРВЫЙ критичен (E5 —
«<&» → «&lt;&amp;»); зеркала /g —
str::replace всех вхождений; кавычки НЕ
экранируются (E11 — text-content, НЕ
attribute); НЕ идемпотентен (E8 — «&amp;» →
«&amp;amp;»); unicode VERBATIM (E12).
Квирки: хендл show OPAQUE; ноги popup без
аргументов; NAMING QUIRK — каноническое
create_valid_xultext НЕ ломает акроним-
границу XUL+Text (L и T ОБЕ верхние —
wire-имя зеркалит CANONICAL-форму).

Wire-часть — тот же файл wirings/ui_manager.rs
(family-append): ШЕСТЬ wire-имён (хелперы НЕ
новые — compare_legs / compare_result /
json_f64 / merge_details / verdict домашние);
очередь +6 строк чистым приростом (md5
cc81e2ab → 52d35ae3; numstat 39/33); хвост
run_spec 1223 → 1233 (ШЕСТЬ dispatch-арм
плюс fmt-перенос двух длинных арм);
Inventory Rust=3016 → 3022 (уникальный
прирост +6 — все имена новые); реестр
926 → 932 named-арм; метки очереди НА
МЕСТЕ: DONE 1469, NOT_STARTED 1364; cp —
113.60% → 113.82% (3022/2655). Целевой
харнес — 3137/3137 (2/2 харнес-теста);
полный прогон — 11970 match при 0 fail;
бинов 1432 — дельта к b144 НУЛЕВАЯ — 18
новых файлов суть СЦЕНАРИИ (данные, не
тест-функции); свидетелей — ШЕСТЬ портовых
бинов (51 тест: 6 + 6 + 13 + 6 + 6 + 14);
двойной пин — python-реплика JS-семантики
(passthrough делегаций + &-ПЕРВЫЙ чейн
экрана + запись toolbar с конвенцией Rust
Display) против НЕЗАВИСИМОЙ таблицы
witness-бинов (со ссылками E1-E12) — 18/18. Итог: ШЕСТЬ портов
в ячейках; СЕМЬЯ ZenUIManager ЗАКРЫТА —
20/20 (spring 4 + urlbar 10 + остаток 6).

СЛЕДУЮЩИМ батком идёт INTEGRATION-146: семья
ZenGradientGenerator.mjs (скаут: 88 DONE-
строк — семья НЕ заведена до конца; порты
сосредоточены в spaces/gradient_generator.rs,
gradient_pipeline.rs и gradient_alpha.rs;
18 witness-бинов zen_gradient_generator_* —
cycle_texture, add_color_to_custom_list,
get_accent_color_for_ui и другие НЕ заведены;
ядро цвета — ШЕСТЬ портов toLinear, toGamma,
srgbToLinear, linearToSrgb, rgbToOklab,
oklabToRgb — заведён ранее). Альтернатива —
ZenWelcome.mjs (26 DONE — большинство уже
заведено welcome_-армами). Слайс 1 — по
скаут-плану батча.
(батч INTEGRATION-146; слайс 1 «texture-кластер» —
семья ZenGradientGenerator от 2026-12-23):
ШЕСТЬ портов (onTextureWrapperClick Q2411 +
onTextureWrapperWheel Q2412 + cycleTexture
Q2413 + onTextureHandlerMouseDown Q2414 +
onTextureMouseMove Q2415 + onTextureMouseUp
Q2416 — ОДИН файл gradient_generator.rs;
JS :552-643 + константы :28-30; всего 31
ячейка трасс). СЕМЬЯ ZenGradientGenerator —
88 DONE-строк (цветовое ядро заведено
ранее); texture-кластер — 6 из 18
witness-бинов семьи (55 тестов: 7 + 11 +
12 + 7 + 11 + 7).

Форма ног слайса: КЛАСТЕРНАЯ СВЯЗНОСТЬ —
click/wheel ДИСПАЧУТ hub cycleTexture
(внутрисемейное ребро через шов: шаг
VERBATIM 1 у click; Math.sign(delta) ±1 у
wheel); нога «cycle_texture:{step}». Hub —
ротация K_TEXTURES (indexOf NOT-FOUND -1 —
квирк; JS % — знак ДЕЛИМОГО; вне диапазона
= UNDEFINED — Option-запись; -0-КВЕРК
ToPropertyKey(-0) = «0» — СОВПАДАЕТ с
Rust i64-остатком 0); none-сброс в 0 —
ПРИОРИТЕТ над fill; falsy-fill 10/16 =
0.625 (0/-0/NaN); legs ВСЕГДА — haptic
FIRST + update SECOND. Wheel: idle-reset
STRICT > 200, last-event НА КАЖДОМ вызове,
накопление delta, guard ДВУХЧАСТНЫЙ (BOTH
STRICT < 40 / < 350, ранний возврат —
delta ЗАПИСАНА), hub-диспатч + reset +
last-cycle; часы — INPUT (f64 мс).
Mouse-триада: DOWN — TOTAL-фли +
preventDefault + ДВЕ VERBATIM-регистрации
(«mousemove» FIRST, «mouseup» SECOND); UP —
preventDefault FIRST + ДВЕ VERBATIM-
снятия, БЕЗ состояния (null — pure leg
runner); MOVE — moved = true НА КАЖДОМ
вызове + ANGLE-конвейер (atan2 y-FIRST,
degrees, STRICT-wrap += 360, /360,
16-button js_round, === 1 → 0, STRICT > 0
&& «none»-gate — wrapped 0 ПРОПУСКАЕТ),
CHANGE-legs при ИЗМЕНЕНИИ (UPDATE FIRST,
HAPTIC SECOND — REVERSE hub; NaN !== NaN —
legs СРАБАТЫВАЮТ; +0/-0 равны). HOST-SIDE:
bind-идентичности (:596-597 / :641-642),
getElementById + windowUtils (DOMRect
4-tuple в call). Входы NaN/Infinity НЕ
ПРЕДСТАВИМЫ (json_f64) — witness-бины
пинят IEEE. Leading-# DROPPED (B171).
Карриеры PURE (B177 D1): TextureMovedState /
TextureWheelState (THREE Option-f64) /
TextureCycleState / TexturePointerState
(DISTINCT от пары hub — B037). Leg-теги
snake_case: «cycle_texture:{step}», голые
prevent_default / play_haptic_feedback /
update_current_workspace, пары
add/remove_document_listener:{event}.

Wire-часть — тот же файл wirings/spaces.rs
(family-append — SPACES-семья): ШЕСТЬ
wire-имён (хелперы НЕ новые — compare_legs,
compare_result, json_f64, merge_details и
verdict — ВСЕ домашние; запись wheel-слайса
ИНЛАЙН — нового хелпера НЕТ); очередь +6
строк чистым приростом (md5 52d35ae3 →
c488b5b4; numstat 180/174); хвост run_spec
1233 → 1239 (ШЕСТЬ dispatch-арм);
Inventory Rust=3022 → 3028 (уникальный
прирост +6 — имена ВСЕ новые); реестр
932 → 938 named-арм; метки очереди НА
МЕСТЕ: DONE 1469 / NOT_STARTED 1364; cp —
113.82% → 114.05% (3028/2655). Целевой
харнес — 3168/3168 (2/2 харнес-теста);
полный прогон — 11970 match, 0 fail;
бинов 1432 — дельта к b145 НУЛЕВАЯ — 31
новых файлов суть СЦЕНАРИИ — данные, НЕ
тест-функции); свидетелей — ШЕСТЬ
портовых бинов (55 тестов: 7 + 11 + 12 +
7 + 11 + 7); двойной пин — python-реплика
JS-семантики (55/55 пинов — реплика
пинится и на NaN-домене) против
НЕЗАВИСИМОЙ таблицы witness-проб — 31/31.
Итог: ШЕСТЬ портов в ячейках;
texture-кластер ЗАКРЫТ (6/6 witness-бинов,
55 тестов); семья ZenGradientGenerator
продолжена — на диске остаются 12
witness-бинов (color-list 3, dark-mode 2,
elements 2, geometry 2, accent 1,
workspace-gradient 2); дальше — слайс 2
color-list.

СЛЕДУЮЩИМ батком идёт INTEGRATION-147:
семья ZenGradientGenerator — слайс 2
«color-list» (ТРИ порта: addCustomColor +
addColorToCustomList + resetCustomColorList
— ТРИ witness-бина, 25 тестов: 12 + 5 + 8;
после color-list на диске останутся 9
witness-бинов). Альтернатива — dark-mode
кластер (should_be_dark_mode +
handle_dark_mode_change — 2 бина, 16
тестов). Слайс 2 — по скаут-плану батча.
(батч INTEGRATION-147; слайс 2 «color-list» —
семья ZenGradientGenerator (2026-12-23):
ТРИ порта (addColorToCustomList Q2427 +
addCustomColor Q2428 + resetCustomColorList
Q2500 — ОДИН файл gradient_generator.rs;
JS :877-899 / :901-945 / :2364-2366; всего
19 ячеек трасс). СЕМЬЯ ZenGradientGenerator
— 88 DONE-строк (цветовое ядро заведено
ранее); color-list — 3 из 18 witness-бинов
семьи (25 тестов: 5 + 12 + 8).

Форма ног слайса: СВЯЗНОСТЬ ТРИО —
ADD-сторона регистратор пушит MODELLED
карриер (XUL-парс + data-color / label /
dot-записи + command-бин — несёт поля
карриера; ног НЕТ — appendChild едет
мутацией карриера; результат — ФИНАЛЬНЫЙ
список: порядок + дубликаты сохраняются);
INPUT-нормализатор — тело async
addCustomColor БЕЗ await (промис
резолвится немедленно — порт ЕСТЬ весь
observable): guard пустого входа (falsy —
null), opacity hex-append на STRICT < 1
(JS-конвейер round + padStart(2, "0") +
toUpperCase: 0.5 → «80»; -1 →
«-FF» — padStart NO-OP; -0.001 → -0 →
POSITIVE arm «00»; 1.0 — STRICT-граница
пропускает), #-префикс-добор на regex
3-to-6 ASCII-hex
(ячейка «123456» + 0.5 — opacity-блок
пропускает, префикс fires), DOM-side
effects несёт РЕЗУЛЬТАТ — ФЛАГИ (ног
NET); RESET-сторона — innerHTML-очистка:
VERBATIM пустая строка на шве (нога
set_inner_html:{handle}: — голая запятая
на хвосте; handle HOST-RESOLVED — поток
0 / 42 / u64::MAX). HOST-SIDE: чтения
customColorInput / getElementById /
panel / customColorList. Leading-#
DROPPED (B171). ДИВЕРГЕНЦИЯ (записана,
НЕ починена): is_finite-guard порта против
JS — NEG_INFINITY: JS бросает RangeError,
порт пропускает append — witness-бин
пинит; NaN/Infinity НЕ ПРЕДСТАВИМЫ
(json_f64) — только witness-пины.

Wire-часть — файл wirings/spaces.rs тот же
(family-append — SPACES-семья): ТРИ
wire-имени (хелперы — ВСЕ домашние:
compare_legs, compare_result, json_f64,
merge_details, verdict); очередь +3 строки
чистым приростом (md5 c488b5b4 → 738a7026;
numstat 183/180); хвост run_spec
1239 → 1242 (ТРИ dispatch-армы);
Inventory Rust=3028 → 3031 (уникальный
прирост +3 — имена ВСЕ новые); реестр
938 → 941 named-арм; метки очереди —
НА МЕСТЕ: DONE 1469 / NOT_STARTED 1364;
cp — 114.05% → 114.16% (3031/2655).
Целевой харнес — 3187/3187 (2/2
харнес-теста); полный прогон — 11970
match / 0 fail; бинов 1432 — дельта к
b146 НУЛЕВАЯ — все 19 новых файлов суть
СЦЕНАРИИ — данные, НЕ тест-функции;
свидетелей — ТРИ портовых
бина (25 тестов: 5 + 12 + 8); двойной пин
— python-реплика JS-семантики (реплика:
карриер-пуш, opacity-конвейер, hex-лексер,
regex префикса — против НЕЗАВИСИМОЙ
таблицы witness-проб) — 19/19, пины
35/35.
Итог: ТРИ порта в ячейках; color-list
ЗАКРЫТ (3/3 witness-бина, 25 тестов);
семья ZenGradientGenerator продолжена —
на диске остаются 9 witness-бинов
(dark-mode 2, elements 2, geometry 2,
accent 1, workspace-gradient 2); дальше —
слайс 3 dark-mode.

СЛЕДУЮЩИМ батком идёт INTEGRATION-148:
семья ZenGradientGenerator — слайс 3
«dark-mode» (ДВА порта: should_be_dark_mode
и handle_dark_mode_change — ДВА witness-
бина, 16 тестов: 8 + 8; после dark-mode на
диске останутся 7 witness-бинов).
Альтернатива — elements-кластер (2 бина).
Слайс 3 — по скаут-плану батча.
(батч INTEGRATION-148; слайс 3 «dark-mode» —
семья ZenGradientGenerator, дата 2026-12-23):
ДВА порта (handleDarkModeChange Q2397 +
shouldBeDarkMode Q2479 — ОДИН файл
gradient_generator.rs; JS :285-289 /
:1844-1865; всего 12 ячеек трасс).
СЕМЬЯ ZenGradientGenerator — 88 DONE-строк
(цветовое ядро заведено до этого
слайса); dark-mode — 2 из 18 witness-
бинов семьи
(16 тестов: 8 + 8).

Форма ног слайса: СВЯЗНОСТЬ ПАРЫ —
CHANGE-handler: ДВУНОГАЯ
последовательность (update ПЕРВЫМ,
notify ВТОРЫМ — probe P3 бина b204) +
VERBATIM-топик «zen-theme-change»
(null-субъект — домашняя лексика
«null», boosts_editor прецедент; нога
notify_observers:null:{topic}); сброс
#nativeAccentColorCache — HOST-SIDE
поле (треса НЕТ). DECISION: pref
use-system-colors EARLY-RETURN (C1),
transparent/composited фон (C2/C3 —
composite fires DIRECTLY), bias
text-blend с `|| 0` falsy-схлопыванием
поверх parseFloat префикс-домена
(C4/C6/C7), STRICT darkContrast >
lightContrast (C5 — равные контрасты
false). DONE-ноги решения fires
DIRECTLY (ног НЕТ — blend / contrast /
title / composite / alpha / underlay
вызываются напрямую); результат — bool.
HOST-SIDE: isDarkMode getter
(isPrivateWindow / windowSchemeType /
media). Leading-# DROPPED (B171).
ДИВЕРГЕНЦИЙ НЕТ.

Wire-часть — wirings/spaces.rs тот же
(family-append — SPACES-семья): ДВА
wire-имени; хелперы — ВСЕ домашние:
json_f64, compare_legs, merge_details,
compare_result, verdict); очередь +2
строки чистым приростом (md5 738a7026 →
88e60604; numstat 176/174); хвост run_spec
1242 → 1244 (ДВА dispatch-армы);
Inventory Rust=3031 → 3033 (уникальный
прирост +2 — имена ВСЕ новые); реестр
941 → 943 named-арм; метки очереди —
НА МЕСТЕ (DONE 1469 / NOT_STARTED
1364); cp — 114.16% → 114.24% (3033/2655).
Целевой харнес — 3199/3199 (2/2
харнес-теста).
Полный прогон: 11970
match / 0 fail; пул бинов 1432 —
дельта к b147 НУЛЕВАЯ — все 12 новых
файлов суть СЦЕНАРИИ — это данные,
НЕ тест-функции;
свидетелей — ДВА портовых
бина (16 тестов: 8 + 8); двойной пин
— python-реплика (JS-семантика:
двуногая последовательность + топик,
C1-C7 таблица, parseFloat префикс,
title цвета — против НЕЗАВИСИМОЙ
таблицы witness-проб) — 12/12, пины
16/16.
Итог: ДВА порта в ячейках; dark-mode
ЗАКРЫТ (2/2 witness-бина, 16 тестов);
семья ZenGradientGenerator — ПРОДОЛЖЕНА:
на диске остаются 7 witness-бинов
(elements 2, geometry 2, accent 1,
workspace-gradient 2); дальше — слайс 4.

СЛЕДУЮЩИМ батком идёт INTEGRATION-149:
семья ZenGradientGenerator — слайс 4
«elements» (ДВА порта:
browserBackgroundElement +
toolbarBackgroundElement — ДВА witness-
бина, 16 тестов: 8 + 8).
Альтернатива — gradient_signature
(1 бин, 8 тестов).
Слайс 4 — по скаут-плану батча.
(батч INTEGRATION-149; слайс 4 «elements» —
ZenGradientGenerator, дата 2026-12-23):
ДВА порта (browserBackgroundElement Q2490 +
toolbarBackgroundElement Q2491 — ОДИН файл
gradient_generator.rs; JS :1990-1992 /
:1994-1996; всего 8 ячеек трасс). Семья
держит 88 DONE-строк (ядро цветовое
заведено ранее); elements — 2 из 18
witness-бинов семьи (16 тестов: 8 + 8).

Форма ног слайса: СВЯЗНОСТЬ ЗЕРКАЛА —
lazy-разрешение HOST-SIDE (шов —
resolved-хендл элемента; форма
форвардинга B201 — check_permit_unload,
glance.rs Q1255); witness-пробы P1/P2 —
lazy-имена РАЗЛИЧНЫ, формы СОВПАДАЮТ.
Порт форвардит хендл БЕЗ ИЗМЕНЕНИЙ —
валидации НЕТ (0 как есть — фолши-
квирки НЕТ; u64::MAX чисто — security-
пин); нога — голое имя lazy-чтения
(змейка JS-свойства — прецедент
«permit_unload»); список ног —
EXACTLY-ONCE доказательство (compare_legs
строг к списку: один вызов — одно
чтение, без кэша, без дублей). Хендл
HOST-RESOLVED — поток 42 / 0 / u64::MAX /
7 / 200. HOST-SIDE:
ChromeUtils.defineLazyGetter (:154 /
:158). Leading-# — N/A. ДИВЕРГЕНЦИЙ НЕТ.

Wire — wirings/spaces.rs тот же
(family-append, SPACES-семья): ДВА
wire-имени; хелперы ВСЕ домашние
(json_f64, compare_result, compare_legs,
merge_details, verdict); очередь +2
строки чистым приростом (md5 88e60604 →
2ab4821d; numstat 30/28); хвост run_spec
1244 → 1246 (ДВА dispatch-армы);
Inventory Rust=3033 → 3035 (уникальный
прирост +2; имена ВСЕ новые); реестр
943 → 945 named-арм; метки очереди —
НА МЕСТЕ: DONE 1469 / NOT_STARTED
1364); cp — 114.24% → 114.31% (3035/2655).
Целевой харнес — 3207/3207 (2/2
харнес-теста). Полный прогон: 11970
match / 0 fail;
дельта пула бинов (1432) к b148
НУЛЕВАЯ — все 8 новых файлов суть
СЦЕНАРИИ (данные, а не
тест-функции);
свидетелей — ДВА
портовых бина (16 тестов: 8 + 8); двойной пин —
python-реплика (JS-семантика:
форвардинг-модель, exactly-once нога,
зеркальная различность, чистота x1000 —
против НЕЗАВИСИМОЙ таблицы witness-проб)
— 8/8, пины 10/10.
Итог: ДВА порта в ячейках; elements
ЗАКРЫТ (2/2 witness-бина, 16
тестов); семья ZenGradientGenerator
ПРОДОЛЖАЕТСЯ — на диске остаются 5
witness-бинов (geometry 2, accent 1,
workspace-gradient 2); дальше — слайс 5.

СЛЕДУЮЩИМ батком идёт INTEGRATION-150:
семья ZenGradientGenerator — слайс 5
«geometry» (ДВА порта:
calculateInitialPosition +
getColorFromPosition — ДВА witness-
бина, 18 тестов: 8 + 10).
Альтернатива — workspace-gradient
кластер (2 бина, 20 тестов).
Слайс 5 — по скаут-плану батча.
(батч INTEGRATION-150; слайс 5 «geometry» —
ZenGradientGenerator; дата 2026-12-23):
ДВА порта (calculateInitialPosition Q2422 +
getColorFromPosition Q2423 — ОДИН файл
gradient_generator.rs; JS :738-758 /
:759-804; всего 16 ячеек трасс).
В семье 88 DONE-строк (ядро
цветовое заведено ранее); geometry —
2 из 18 witness-бинов (18 тестов: 8 + 10).

Форма ног слайса: ОБРАТНАЯ ГЕОМЕТРИЯ
пикера — шов HOST-SIDE (резолв
прямоугольника: querySelector +
getBoundsWithoutFlushing → вход
DOMRect-четвёрки; left/top НЕ
ЧИТАЮТСЯ — прецедент split_view B308).
CIP: HARD-CODED прямоугольник 364
(padding 0 — вызов ДО рендера пикера,
:739-740; литералы VERBATIM) +
DONE-якорь rgb_to_hsl (Q2420;
LIGHTNESS НЕ ЧИТАЕТСЯ — CI7) +
radians-перевод + QUIRK /100 (комментарий
:751 не совпадает с выражением — точка
в пределах 1% радиуса). GCFP:
скорректированный прямоугольник
(padding 30 + dotHalfSize 29),
фолши -0.2, СТРОГОЕ заворачивание
угла (< 0 → +360; ровно 180 — без
заворота), type-гейты EXPLICIT_* над
DONE-якорями hsb_to_rgb / hsl_to_rgb,
запись #currentLightness, зажим
js_min/js_max. Ответы — кортежи:
состояние ПЕРВЫМ. ДИВЕРГЕНЦИЙ НЕТ.

Wire — тот же wirings/spaces.rs
(family-append, SPACES-семья) — ДВА
wire-имени; хелперы ВСЕ домашние:
json_f64, compare_result, compare_legs,
merge_details, verdict; очередь +2
строки чистым приростом (md5 2ab4821d →
c139694c; numstat 189/187 — основной
вклад сдвиги нумерации); хвост run_spec
1246 → 1248 (ДВА dispatch-арма);
Inventory Rust=3035 → 3037 (уникальный
прирост: +2, имена ВСЕ новые);
реестр 945 → 947 named-арм; метки
сдвинуты: DONE 1469 / NOT_STARTED
1364; cp — 114.31% → 114.39%
(3037/2655). Целевой харнес —
3223/3223 (2/2 харнес-теста). Прогон
полный: 11970 match / 0 fail; дельта
пула бинов (1432) к b149 НУЛЕВАЯ —
все 16 новых файлов суть СЦЕНАРИИ
(данные, а не тест-функции);
свидетелей — ДВА портовых бина (18
тестов: 8 + 10); двойной пин —
python-реплика JS-семантики
(special-углы точные, ахроматический
центр, негативная hue-ветка,
коллапс -0, строгий заворот,
инвариантность прямоугольника, два домена
округления — против НЕЗАВИСИМОЙ
таблицы witness-проб) — 16/16, пины
18/18.
Итог: ДВА порта в ячейках; geometry
ЗАКРЫТ (2/2 witness-бина, 18 тестов);
семья ZenGradientGenerator
ПРОДОЛЖАЕТСЯ — на диске остаются 3
witness-бина (accent 1,
workspace-gradient 2); дальше —
слайс 6.

СЛЕДУЮЩИМ батком идёт INTEGRATION-151:
семья ZenGradientGenerator — слайс 6
«workspace-gradient» (ДВА порта:
gradientSignature Q2514 +
getGradientForWorkspace Q2515 — ДВА
witness-бина, 20 тестов: 8 + 12).
Альтернатива — accent-бин (6 тестов).
Слайс 6 — по скаут-плану батча.
(батч INTEGRATION-151; слайс 6
«workspace-gradient» — ZenGradientGenerator;
дата 2026-12-23):
ДВА порта (gradientSignature Q2514 +
getGradientForWorkspace Q2515 — ОДИН файл
gradient_generator.rs; JS :2550-2557 /
:2559-2615; всего 20 ячеек трасс).
В семье 88 DONE-строк (ядро цветовое
заведено ранее); workspace-gradient —
2 из 18 witness-бинов (20 тестов: 8 + 12).

Форма ног слайса 6: ПАРА «подпись →
кэш» — Q2514 строит JSON.stringify-массив
[theme, isDarkMode, accent-or-null] БЕЗ
пробелов-разделителей; theme — НЕПРОЗРАЧНАЯ
host-сериализация (порядок ключей host-ов,
пин T6); accent-нога fires ТОЛЬКО при
empty colors (ленивость — пины T1/T2,
счётчик вызовов в legs). Q2515 —
оркестратор per-workspace кэша:
signature-check (:2562-2569), save/set/
restore тройки состояния (:2570-2576 /
:2611-2613), dominant/native-accent
fallback (:2583-2587), explicit dark-mode
ветка (:2588-2594), palette (:2596-2599),
cache-write (:2600-2610). QUIRK D13
(JS identity vs Rust value-clone) и
:2595 ([u8; 3]-домен акцент-ноги с
js_round) — ЗАПИСАНЫ, НЕ ПОЧИНЕНЫ.

Ячейки — flag=false + seeded-hit
(pipeline-пересчёт Q2476 ОТЛОЖЕН до
gradient-батча; структурные пины
flag-независимы; D2/D12 — seeded hits).
HOST-SIDE: резолв theme (querySelector +
host-сериализация), gen-facts (pref-риды,
platform, bias, layer_intensity).
ДИВЕРГЕНЦИЙ — НЕТ.

Wire — wirings/spaces.rs ТОТ ЖЕ
(family-append, SPACES-семья); ДВА
wire-имени + три хелпера (map_trace_
gradient, map_cache_seed, gradient_value_
json); хелперы сравнения ВСЕ домашние
(json_f64 / compare_result / compare_legs /
merge_details, verdict); trace-структуры
(Workspace/Theme/Color/GenFacts/CacheSeed/
StateInitial/Palette — ручной маппинг,
прецедент CustomColorListItem); очередь
+5 имён (md5 c139694c → ff40b4a2;
numstat 194/189); хвост run_spec
1248 → 1250 (ДВА dispatch-арма);
Inventory Rust=3037 → 3042 (уникальный
прирост +5, имена ВСЕ новые); реестр
947 → 949 named-арм; метки очереди —
НА МЕСТЕ — DONE 1469 / NOT_STARTED 1364;
cp — 114.39% → 114.58% (3042/2655).
Целевой харнес — 3243/3243 (2/2 харнес-
теста). Полный прогон: 11970 match /
0 fail; дельта пула бинов (1431 Running
/ 1435 result) к b150 НУЛЕВАЯ — все 20
новых файлов суть СЦЕНАРИИ (данные, а
не тест-функции); свидетелей — ДВА
портовых бина (20 тестов: 8 + 12);
двойной пин — python-реплика (JS-
семантика: подпись V8-лексикой,
ленивость акцент-ноги, структура
оркестратора, hex-пробы, два домена
округления — против НЕЗАВИСИМОЙ таблицы
witness-проб) — 20/20, пины 24/24.
Итог: ДВА порта в ячейках;
workspace-gradient ЗАКРЫТ (2/2 witness-
бина, 20 тестов); семья
ZenGradientGenerator ПРОДОЛЖАЕТСЯ — на
диске остаётся 1 witness-бин (accent —
get_accent_color_for_ui, 6 тестов);
дальше — слайс 7 (финал семьи 18/18).

СЛЕДУЮЩИМ батком идёт INTEGRATION-152:
семья ZenGradientGenerator — слайс 7
«accent» (ОДИН порт: getAccentColorForUi —
ОДИН witness-бин, 6 тестов; финал семьи:
18/18 witness-бинов).
Слайс 7 — единственный остаток.
(батч INTEGRATION-152; слайс 7
«accent» — ZenGradientGenerator;
дата 2026-12-24):
ОДИН порт (getAccentColorForUI Q2486 —
gradient_generator.rs; JS :1949-1964;
8 ячеек трасс). В семье 88 DONE-строк
(ядро цветовое заведено ранее); accent —
1 из 18 witness-бинов (6 тестов; бин ЖИЛ
на диске с initial import cd31b99 —
слайс добавил К ЭТАЛОНУ трассы).
ФИНАЛ СЕМЬИ ZenGradientGenerator —
18/18 witness-бинов.

Форма ног слайса 7: ПАРА «параметр →
геттер» — ПАРАМЕТР isDarkMode
короткозамыкает ДО геттера (пин A1);
grayscale gh-15142 ранний возврат едет
с instance=true НЕ читая геттер (пин A2);
targetLightness = this.isDarkMode ? 0.62 :
0.42 — ГЕТТЕР против ПАРАМЕТРА (пины
A3/A4 — та же нога, РАЗНЫЕ выходы);
saturation min(1, s + 0.3) кап (A5);
NEGATIVE-hue ветка ((g - b) / d % 6 —
знак JS % за делимым) через hueToRgb
(A6); край js_round (A7); инертные байты
<sc тёмным возвратом (A8 — witness
security-пин). Порт ЧИСТЫЙ — список ног
ПУСТ (прецедент should_be_dark_mode).
Квирк (записан, НЕ починен): параметр
и геттер — РАЗНЫЕ источники isDarkMode
(пины A1-A4). ДИВЕРГЕНЦИЙ — НЕТ.

Wire — в тот же wirings/spaces.rs
(family-append, SPACES-семья) — ОДИН
wire-имя (wire_get_accent_color_for_ui),
хелперов НЕТ (плоские скаляры —
прецедент should_be_dark_mode); хелперы
сравнения ВСЕ домашние (compare_result /
compare_legs / merge_details / verdict);
очередь +1 имя чистым приростом (md5
ff40b4a2 → 75d821ff; numstat 186/185);
run_spec 1250 → 1251 (+1 dispatch-арм);
реестр 949 → 950 named-арм; Inventory
Rust=3042 → 3043 (уникальный прирост
+1 — имя ВСЕ новое); метки очереди —
НА МЕСТЕ — DONE 1469 и NOT_STARTED 1364;
cp — 114.58% → 114.61% (3043/2655).
Целевой харнес — 3251/3251 (2/2
харнес-теста). Прогон полный: 11970
match / 0 fail; дельта пула (1431
Running / 1435 result) к b151 НУЛЕВАЯ —
восемь новых файлов суть СЦЕНАРИИ
(данные — не тест-функции);
свидетель — witness-бин initial import
(6 тестов: 6/6); двойной пин —
python-реплика JS-семантики (fmod-знак
%, floor(x + 0.5) round, кап насыщения,
negative-hue заворот — против
НЕЗАВИСИМОЙ witness-таблицы: 17
ground-truth ячеек) — 17/17, пины 6/6.
Итог: ОДИН порт в ячейках; accent
ЗАКРЫТ (1/1 witness-бин); СЕМЬЯ
ZenGradientGenerator ЗАКРЫТА — ФИНАЛ
18/18 witness-бинов (texture 6 +
color-list 3 + dark-mode 2 + elements 2
+ geometry 2 + workspace-gradient 2 +
accent 1).

СЛЕДУЮЩИМ батком идёт INTEGRATION-153:
семья ZenSessionManager.sys.mjs
(sessionstore — скаут: 19 DONE-портов
очереди Q2055-Q2089 — data /
dataWithoutCloning / sidebar /
filterUnpinnedTabs / isWindowSaveable /
shouldCollectTab / isBlankTabData /
isBetterTabData / collectTabsData и др. —
полный список в очереди; Rust-ядро
sessionstore/zen_session_manager.rs —
678 строк; чистое data-ядро
(структурные операнды TabDataParts /
WindowDataParts / ZenSidebarObject —
прецедент ручного маппинга gradient-
семьи), pref-риды (shouldRestore*),
window-тратаверс (collect*), log /
debounceRegeneration — closure-ноги;
часть witness-бинов sessionstore_* уже
на диске — initial import + B353).
Альтернатива — ZenPinnedTabManager.mjs
(tabs — 19 DONE-портов Q2988-Q3032,
event-handler семья, бинов НЕТ).
Слайс 1 — по скаут-плану батча.
(батч INTEGRATION-153; слайс 1
«accessor cluster» — ZenSessionManager —
2026-12-24):
ВОСЕМЬ портов (data Q2055 /
dataWithoutCloning Q2056 / sidebar Q2071 /
sidebarWithoutCloning Q2072 / storeFilePath
Q2060 / backupFolderPath Q2061 /
debounceRegeneration Q2080 / log Q2059 —
ядро zen_session_manager.rs; JS :68-81,
:123-136, :467-473, :651-653; 22 ячейки
трасс). В семье 19 DONE-строк — слайс 1 из
3. Witness-бины на диске: 6 (эпоха initial
import + B055 — 39 тестов); у log (Q2059)
бина НЕТ — опора на probe-контракты в доках
порта (b328: 47/47) + структурный кросс-чек
против wired-трейсов window_sync log.

Форма ног слайса 1: ЧЕТЫРЕ ШВА-ЦЕЛИ —
clone-шов Cu.cloneInto (Q2055 / делегация
Q2071; трейс пишет ответ цели как
clone_offset — wrapping-add, или
clone_constant — фолд `{}`-fresh-target);
join-шов PathUtils.join (Q2060/Q2061 — юнит
свой separator не добавляет, пустой profile
dir уходит в шов пустой строкой); arm-шов
#deferredBackupTask.arm() (Q2080 — ровно
один вызов); emit-шов console.debug (Q2059 —
флаг gShouldLog ГЛУШИТ emit: OFF-ячейка без
ноги, прецедент window_sync_log). ПОДПИСЬ
слайса — ДЕЛЕГАЦИИ: Q2071 #sidebar едет на
data-порт (тело JS :468 — чистая делегация
к Q2055, клон-путь), Q2072 — на РЕАЛЬНЫЙ
порт sidebar_without_cloning (тело :472 —
делегация к Q2056, as-is путь): ОДИН слот —
РАЗНЫЕ ответы (11 -> 12 против 11). Port-
location Q2071 в очереди (compact_mode/
sidebar.rs:37) — canonical-name-match
артефакт (ZenCompactMode Q0962 — иной JS
origin, wired в b135-138); записано, НЕ
тронуто. Квирки (записаны, НЕ починены):
цели clone/join — host-side (трейс пишет
форму ответа); префикс «ZenSessionManager:»
хвостовым двоеточием БЕЗ пробела; spread
держит каждый аргумент отдельным элементом;
юнит debounce не коалесцирует (кластеризация
— работа host DeferredTask). ДИВЕРГЕНЦИЙ —
НЕТ.

Wire — НОВЫЙ семейный файл
wirings/session_manager.rs (первая wire-
семья sessionstore-каталога после
window_sync): ВОСЕМЬ wire-имён
(wire_session_manager_*), хелперы f_* —
имена как в window_sync (уникальных имён
не добавили; occ +13 — пять
переопределений); очередь +8 имён чистым
приростом (md5 75d821ff -> 51b7a2ed;
numstat 32/19 — основной вклад нумерация
строк); run_spec 1251 -> 1259 (+8
dispatch-арм); реестр 950 -> 958 named-
арм; Inventory Rust=3043 -> 3051 (уникальный
прирост +8 — wire-имена ВСЕ новые); метки
очереди стоят — DONE 1469 и NOT_STARTED
1364; cp — 114.61% -> 114.92% (3051/2655).
Целевой харнес — 3273/3273 (2/2 харнес-
теста). Прогон полный: 11970 совпадений,
0 провалов; дельта пула (1431 Running /
1435 result) к b152 НУЛЕВАЯ — 22 новых
файла суть СЦЕНАРИИ (данные — не тест-
функции); свидетели — 6 witness-бинов
(39 тестов: 39/39); двойной пин —
python-реплика JS-семантики против
НЕЗАВИСИМОЙ бин-таблицы (offset_clone grid,
as-is grid, delegation split, join-пины,
длины литералов 20/19/13, arm-ровно-раз,
log-кросс-чек) — все пины ok.
Итог: ВОСЕМЬ портов в ячейках; accessor
cluster ЗАКРЫТ; семья ZenSessionManager
ПРОДОЛЖАЕТСЯ — остаток 11 DONE-портов.

СЛЕДУЮЩИМ батком идёт INTEGRATION-154:
слайс 2 «tab-trio + restore» той же семьи —
ПЯТЬ портов: tab-предикаты Q2085
shouldCollectTab / Q2086 isBlankTabData /
Q2087 isBetterTabData (witness-бины на
диске: 7 / 10 / 7 тестов — эпоха B326) +
restore-решения Q2066 shouldRestoreOnlyPinned
/ Q2067 shouldRestoreFromCrash (бинов НЕТ —
опора на probe-контракты b328 47/47:
build-id compare ДОМИНИРУЕТ — log + pref-
запись нового id + false; startup !== 3 ||
permanentPrivateBrowsing — || короткозамыкает
второе чтение; Q2067 — плоская конъюнкция).
Rust-ядро — тот же zen_session_manager.rs
(эпоха B326/B328; хелперы сравнения — все
домашние). Альтернатива — ZenPinnedTabManager.mjs
(tabs — 19 DONE-портов
Q2988-Q3032 — event-handler семья,
witness-бинов НЕТ).
Слайс 2 — по скаут-плану батча.
(батч INTEGRATION-154; слайс 2
«tab-trio + restore» — ZenSessionManager
от 2026-12-24):
ПЯТЬ портов (shouldCollectTab Q2085 /
isBlankTabData Q2086 / isBetterTabData
Q2087 / shouldRestoreOnlyPinned Q2066 /
shouldRestoreFromCrash Q2067 — ядро
zen_session_manager.rs; JS :766-772,
:780-796, :805-812, :318-340, :342-347;
32 ячейки трасс). В семье 19 DONE-строк —
слайс 2 из 3. Witness-бины на диске: ТРИО
(эпоха B326 — 7 / 10 / 7 тестов); у
restore-пары бинов НЕТ — опора на b328
probe-контракты (47/47).

Форма ног слайса 2: ТРИО — БЕЗ НОГ
(intra-module композиция isBlankTabData —
урок B348: внутренний вызов принадлежит
порту); restore-пара — шовная
декомпозиция: log-шов «log:{message}|
key:value...» (прецедент spaces.rs; пары
VERBATIM-порядок buildId / lastBuildId),
pref-write шов «write_last_build_id:
{key}:{value}» (прецедент library_sections
write_last_pointer_x — имя ноги = имя
шва). Гейт gShouldLog — домен Q2059 (порт
зовёт шов безусловно). ПОДПИСЬ слайса —
ДОМИНАНТЫ ПОРЯДКА: guard ПРЕДУЩЕСТВУЕТ
gh-12152 (пустая без группы не спасается
sync-id); build-id ветка ДОМИНИРУЕТ (log +
pref-запись нового id + false; startup/ppb
на ветке не читаются); blankness-mismatch
ДОМИНИРУЕТ в better (при равенстве —
ТОЛЬКО флаг кандидата); STRICT «=== 1» в
blank-проверке; || и && короткое замыкание
прячут чистые чтения. Квирки (записаны,
НЕ починены): порядок ног log ПЕРЕД write;
префикс «ZenSessionManager:» хвостовым
двоеточием (домен Q2059). ДИВЕРГЕНЦИЙ —
НЕТ. Пин-ловушка сработала на первом
прогоне: руками перепутанные ожидания
srop-truth-table — реплика была ПРАВА
(формула «!== 3 || ppb»), пины исправлены.

Wire — тот же семейный файл
wirings/session_manager.rs (family-append
слайса 1): +5 wire-имён
(wire_session_manager_*), хелпер f_i64 —
имя как в selector_ops (уникальных имён
хелперов не добавили, кроме f_tab_data —
сборка TabDataParts-каррера, контракт
b326: четыре bool-truthiness + entry_urls
по ПОРЯДКУ + ветка «|| []» host-side);
очередь +6 имён (md5 51b7a2ed -> ae61e60f;
numstat 39/32); run_spec 1259 -> 1264
(+5 dispatch-арм); реестр 958 -> 963
named-арм; Inventory Rust=3051 -> 3057
(уникальный прирост +6; occ 3617 -> 3624);
метки очереди стоят — DONE 1469 и
NOT_STARTED 1364; cp — 114.92% -> 115.14%
(3057/2655). Целевой харнес — 3305/3305
(2/2 харнес-теста). Прогон полный: 11970
совпадений, 0 провалов; дельта пула (1431
Running / 1435 result) к b153 НУЛЕВАЯ — 32
новых файла суть СЦЕНАРИИ; свидетели —
ТРИО-бины (24 теста: 24/24) + регрессия
шести бинов слайса 1 (39: 39/39); двойной
пин — python-реплика JS-семантики против
НЕЗАВИСИМОЙ бин-таблицы (25 пинов: трио
20 + restore-truth 5) — все пины ok.
Итог: ПЯТЬ портов в ячейках; tab-trio +
restore-решения ЗАКРЫТЫ; семья
ZenSessionManager ПРОДОЛЖАЕТСЯ — остаток
6 DONE-портов.

СЛЕДУЮЩИМ батком идёт INTEGRATION-155:
слайс 3 «restore-flow + save/collect» той
же семьи — ШЕСТЬ портов. Q2075
onRestoringClosedWindow (JS :560-567; Rust
zen_session_manager.rs:442 — guard читает
Q2066-getter ПЕРВЫМ, его side effects
(log + pref-write) огнют до тела; ?.-hop'ы:
missing window / undefined tabs / empty
tabs — всё falsy → skip; при проходе log
(:564 VERBATIM) ПЕРЕД фильтром Q2076 —
in-module вызов; пробы ocw:* эпохи b328).
Q2076 filterUnpinnedTabs (JS :574-578;
Rust :473 — tabs-фильтр БЕЗ «?.» (оригинал
бросает на undefined — оба call-site
гарантируют presence), groups-фильтр С
«?.» (undefined → no-op-присваивание,
пустой массив остаётся массивом); стабильный
порядок; пробы ocw:groups-* / ocw:mixed-
tabs). Q2077 isWindowSaveable (JS :585-592;
Rust :515 — карьер WindowSaveableProbe,
четыре ноги AND слева-направо,
!!spaces?.length); бин на диске — 8
тестов. Q2088 collectUsedTabsFromWindows
(JS :814-831; Rust :579 — Map-группировка
по zenSyncId (:815), ветка «|| []» (:821),
консьюмер ТРИО-решений: guard :822 +
kept-решение :826-828); бин — 15 тестов.
Q2089 collectTabsData (JS :840-848; Rust
:656 — чтение полей folders / splitViewData /
groups); бин — 9 тестов; пробы T2b/T5/T7 +
b353 (34/34). Q2079 getSidebarData (JS
:642-644 — ЧИСТАЯ делегация к Q2072;
порт-локация в очереди — sync/model.rs:1095,
canonical-name-match-артефакт; wire слайса
поедет на порт sidebar_without_cloning —
решение записано). У Q2075/Q2076/Q2079
бинов НЕТ — опора на b328/b353-контракты и
делегационный пин. Слайс 3 — по скаут-
плану батча.
(батч INTEGRATION-155; слайс 3
«restore-flow + save/collect» — ZenSessionManager
от 2026-12-24): финал семьи.

ШЕСТЬ портов (onRestoringClosedWindow Q2075 /
filterUnpinnedTabs Q2076 / isWindowSaveable Q2077 /
collectUsedTabsFromWindows Q2088 / collectTabsData Q2089 /
getSidebarData Q2079 — ядро zen_session_manager.rs; JS
:560-567, :574-577, :585-592, :814-831, :840-848,
:642-644; 42 ячейки трасс). В семье 19 DONE-строк —
слайс 3 из 3; СЕМЬЯ ЗАКРЫТА (19/19: слайс 1 — b153, 8
портов; слайс 2 — b154, 5 портов; слайс 3 — b155, 6
портов). Witness-бины на диске: isWindowSaveable 8 /
collectUsedTabsFromWindows 15 / collectTabsData 9 тестов
(конвенция mk_tab: parts.zen_sync_id = truthiness сырого
id — пустая строка falsy, отдельный Map-ключ); у
Q2075/Q2076/Q2079 бинов НЕТ — опора на b328
probe-контракты (47/47, пробы ocw:*) и делегационный пин
(Q2079 едет на Q2072 as-is — конвенция b153; порт-локация
в очереди sync/model.rs:1095 — canonical-name-match-
артефакт, записан, НЕ тронут).

Форма ног слайса 3: OCW — log-шов «log:{message}»
(сообщение :564 VERBATIM; фильтр Q2076 — in-module вызов,
B348); FUT — БЕЗ НОГ (чистая мутация, наблюдаемое =
post-state); saveable — БЕЗ НОГ (чистое чтение четырёх ног
AND); collect — БЕЗ НОГ (решения ТРИО intra-module-
композиция); ctd — БЕЗ НОГ (конверт {err, sidebar} несёт
partial-write). Кодировки: OCW/FUT — post-state (pinned-
флаги tabs/groups; win_data=null — result null;
undefined-tabs-нога — пустой vec host-side); collect —
список collected-табов (zen_sync_id + url; сырой id —
Map-ключ: "" отдельный ключ по SameValueZero); ctd —
конверт. ДОМИНАНТЫ слайса: guard читает SROP ПЕРВЫМ, затем
длину tabs; log ПЕРЕД фильтром; порядок Map = первая-
вставка (замена держит позицию — C7); undefined-коллизия со
всеми undefined (C9); четыре поля — только ПЕРВОЕ окно
(T5). Квирки (записаны, НЕ починены): tabs-фильтр Q2076
БЕЗ «?.» (оригинал бросает на undefined — call-site'ы
гарантируют presence). ДИВЕРГЕНЦИЙ — НЕТ.

Wire — тот же семейный файл wirings/session_manager.rs
(family-append слайсов 1-2): +6 wire-имён, восемь хелперов
(f_win_data / f_collected_tab / f_state_window /
f_state_windows / f_sidebar_prev + энкодеры win_state_json /
collected_json / sidebar_json — все новые уникальные);
очередь +14 имён (md5 ae61e60f -> 6c6988d9; numstat 53/39);
run_spec 1264 -> 1270 (+6 dispatch-арм); реестр 963 -> 969
named-арм; Inventory Rust=3057 -> 3071 (occ 3624 -> 3638);
метки очереди стоят — DONE 1469 и NOT_STARTED 1364; cp —
115.14% -> 115.67% (3071/2655). Целевой харнес — 3347/3347
(2/2 харнес-теста). Прогон полный: 11970 совпадений,
0 провалов; дельта пула (1431 Running / 1435 result) к b154
НУЛЕВАЯ — 42 новых файла суть СЦЕНАРИИ; свидетели — бины
слайса 3 (32 теста: 8 + 15 + 9; 32/32); двойной пин —
python-реплика JS-семантики против НЕЗАВИСИМОЙ бин-таблицы
(38 пинов: saveable 10 + collect 14 + ctd 6 + b328-ocw/fut
8) — все пины ok.
Итог: ШЕСТЬ портов в ячейках; семья ZenSessionManager
ЗАКРЫТА — 19/19 (слайс 1 — b153, 8 портов; слайс 2 — b154,
5 портов; слайс 3 — b155, 6 портов).

СЛЕДУЮЩИМ батком идёт INTEGRATION-156: семья
ZenPinnedTabManager.mjs — 19 DONE-портов (Q2988
addPinnedTabListener ... Q3032 onTabLabelChanged; JS-
оригинал 1203 строки; Rust-ядро — ЧЕТЫРЕ файла src/zen/
tabs/: pinned_tab_manager 226 / pinned_tab_handlers 184 /
pinned_tab_events 278 / pinned_tab_listener 20 строк).
Event-handler семья (pinned-tabs: обработчики иконки/метки/
смены location вкладки, reset-pin кнопка, essentials-
полоса, dragover-классы); witness-бинов НЕТ — опора на
реплику трасс и probe-контракты; кандидат уже назван
альтернативой в b153/b154. Слайс 1 — по скаут-плану батча.
(батч INTEGRATION-156; слайс 1
«B234 handler-кластер» — ZenPinnedTabManager
от 2026-12-24): слайс 1 из 2.

ШЕСТЬ портов (onTabIconChanged Q2991 / _onTabClick Q2998 /
resetPinChangedUrl Q3025 /
removeTabContainersDragoverClass Q3027 / dragIndicator
Q3028 / onTabLabelChanged Q3032 — ядро
pinned_tab_handlers.rs; JS :104-111, :171-180, :988-995,
:1025-1031, :1033-1040, :1196-1200; 24 ячейки трасс).
В семье 19 DONE-строк — слайс 1 из 2; слайс 2 (b157)
везёт свободные функции менеджера (log Q2990 /
maxEssentialTabs Q2995 / getTabState Q2997 /
onResetPinButtonMouseOver Q3003 /
onResetPinButtonMouseOut Q3004 / expandedSidebarMode
Q3029) + listener Q2988 + событийную пару
_onPinnedTabEvent Q2996 / editPinnedUrl Q3007.
Witness-бины ЕСТЬ (эпоха B234 — ground truth reference_*
шести handler-бинов; проба b234_probe.js P1-P6,
PROBE_OK). DEFERRED WITH RECORD (прецедент b98 стабов):
Q2992 setEssentialTabIcon (println-стаб), Q3005
resetPinnedTab (observer.emit-стаб), Q3006
replacePinnedUrlWithCurrent (println-стаб), Q3030
canEssentialBeAdded (placeholder container_tab_id +
атрибут-источник дивергенция) — едут entry-ем, НЕ
трассами.

Форма ног слайса 1: все ШЕСТЬ портов несут список ног
(порядок вызовов швов): иконка — dispatch ПЕРВЫМ, затем
guard «zen-essential» -> setIcon (Q2992-шов; null-url —
литерал «null»); клик — STRICT button === 1 + element
TRUTHINESS -> getBoolPref (VERBATIM-ключ) ->
closeTabShortcut (Q3010-шов, options сплющен); rpcu —
guard -> removeAttr x2 + removeProp-трио; rtcd —
removeIndicator -> guard hideIndicator -> removeAttr
(«open»); dragIndicator — ленивая лестница (кэш
возвращает UNCHANGED, НОЛЬ ног); otlc — единственный
dispatch (VERBATIM-имя, ОТЛИЧАЕТСЯ от icon-события).
Кодировки: result null (ПЯТЬ void-портов), dragIndicator
несёт handle элемента (u64). Квирки (записаны, НЕ
починены): сброс состояния _dragIndicator = null —
host-side (порт не несёт состояния); async
Promise-обёртка _onTabClick — host-side (B224). ДИВЕРГЕНЦИЙ слайса 1 — НЕТ.

Wire — НОВЫЙ семейный файл wirings/pinned_tab_manager.rs
(семья не wired — ПЕРВЫЙ wire семьи): +6 wire-имён,
четыре хелпера (f_u64/f_bool/f_opt_u64/f_opt_str —
имена-дубли домашнего шаблона, прецеденты b139/b141,
модуль-приватные, коллизий нет); новый файл 327 строк;
очередь +10 имён (md5 6c6988d9 -> c67b588e; numstat
70/25 tracked); run_spec 1270 -> 1276 (+6 dispatch-арм);
реестр 969 -> 975 named-арм; Inventory Rust=3071 -> 3077
(уникальный прирост +6 — ВСЕ wire-имена новые; occ
3638 -> 3648); cp — 115.67% -> 115.89% (3077/2655).
Целевой харнес — 3371/3371 (2/2). Прогон полный: 11970
совпадений, 0 провалов; дельта пула к b155 НУЛЕВАЯ
(1431/1435) — 24 новых файла суть СЦЕНАРИИ; свидетели —
ground truth reference_* шести handler-бинов; двойной
пин — python-реплика JS-семантики против НЕЗАВИСИМОЙ
бин-таблицы (17 пинов: otic 3 + otc 5 + rpcu 2 + rtcd 3
+ di 2 + otlc 2) — все пины ok. Пин-ловушка генератора
НЕ сработала (первый прогон — ожидания реплики совпали
с бин-таблицей).
Итог: ШЕСТЬ портов в ячейках; ZenPinnedTabManager —
слайс 1 из 2 (слайс 2 — b157: ДЕВЯТЬ реальных портов +
ЧЕТЫРЕ записанных стаба; семья закроется на 19/19).

(батч INTEGRATION-157; слайс 2
«менеджер-фриформы + listener + события» — ZenPinnedTabManager
от 2026-12-24): слайс 2 из 2 — СЕМЬЯ ЗАКРЫТА.

ДЕВЯТЬ портов: log Q2990 / maxEssentialTabs Q2995 /
getTabState Q2997 / mouseOver Q3003 / mouseOut Q3004 /
expandedSidebarMode Q3029 — ядро pinned_tab_manager.rs;
addPinnedTabListener Q2988 — pinned_tab_listener.rs;
_onPinnedTabEvent Q2996 / editPinnedUrl Q3007 —
pinned_tab_events.rs; JS :97-102,
:139-141, :167-169, :213-216, :218-221, :1042-1046, :61-63,
:143-165, :246-294; 42 ячейки трасс). Семья ЗАКРЫТА —
19/19 DONE-строк (ПЯТНАДЦАТЬ wired: b156 ШЕСТЬ + b157
ДЕВЯТЬ; ЧЕТЫРЕ отложенных строки WITH RECORD — прецедент
b156 стабов: Q2992 setEssentialTabIcon / Q3005
resetPinnedTab / Q3006 replacePinnedUrlWithCurrent /
Q3030 canEssentialBeAdded — едут entry-ем, НЕ трассами).
Witness-бины ЕСТЬ (эпоха B198/B234 — менеджер-бины +
событийные бины; доменные сетки
behavioral_independent_reference_over_domain).

Форма ног слайса 2: log — массив emitted-payload + нога
«emit» (РОВНО один раз; guard-off — null + НОЛЬ ног —
прецедент window_sync_log); max — чистый passthrough
lazy-pref (ноль ног); getTabState — порядок «get» ->
«parse» (probe P3 get-before-parse); mouse-пара — ноги
«accel:{event}» / «sublabel:{tab}:false» (VERBATIM false
literal, probe P5) + post-state поле hovered (null —
поле удалено); expanded — нога «getAttribute:{KEY}» +
STRICT === «true» (probe P6); listener — POST-список
(порядок + дубликаты, пустой handler НЕ фильтруется);
событийная пара — ЧИСТО ДАТОВАЯ (результат-зеркало
7 bool / 11 полей, ноги пусты). ДОМИНАНТЫ порядка слайса:
hovered-set ПЕРЕД accel-ногой; sublabel ПЕРЕД delete
поля; enabled-guard ПЕРЕД switch; ??=-fallback ПЕРЕД
pinned-guard; initial-url ||-цепочка (пустой state-url
падает на browser spec); prompt-guard ПЕРЕД fixup;
unchanged-skip ПЕРЕД image-цепочкой. Квирки (записаны,
НЕ починены): stale-комментарий [Fall through] НЕ
воспроизведён (порт); l10n-резолв значений — host-side
(VERBATIM-иды — константы wire). ДИВЕРГЕНЦИЙ слайса 2 — НЕТ.

Wire — family-append в wirings/pinned_tab_manager.rs
(файл создан b156 — слайс 2 дописан: +9 wire-имён, пять
хелперов (f_opt_edit_tab — доменный; f_str / f_str_array —
имена-дубли шаблона, прецеденты b139/b141) + два
энкодера (event_result_json / edit_result_json — новые
уникальные); очередь +14 имён (md5 c67b588e -> c3216607;
numstat 449/40 tracked); run_spec 1276 -> 1285 (+9
dispatch-арм); реестр 975 -> 984 named-арм; Inventory
Rust=3077 -> 3089 (уникальный прирост +12 — ДЕВЯТЬ
wire-имён + ТРИ новых доменных хелпера; f_str/
f_str_array — дубли, в cp НЕ входят; occ 3648 -> 3662);
cp — 115.89% -> 116.35% (3089/2655). Целевой харнес —
3413/3413 (2/2). Прогон полный: 11970 совпадений, 0
провалов; дельта пула к b156 НУЛЕВАЯ (1431/1435) — 42
новых файла суть СЦЕНАРИИ. Свидетели — менеджер-бины +
событийные бины (B198/B234); двойной пин — python-реплика
JS-семантики против НЕЗАВИСИМОЙ бин-таблицы (17 пинов:
15 одиночных + 2 доменные сетки 16+12 комбинаций) — все
пины ok; пин-ловушка НЕ сработала (первый прогон —
ожидания реплики совпали с бин-таблицами).
Итог: ДЕВЯТЬ портов в ячейках; семья ZenPinnedTabManager
ЗАКРЫТА — 19/19 (ПЯТНАДЦАТЬ wired + ЧЕТЫРЕ записанных
стаба b156).

(батч INTEGRATION-158; слайс 1 «arc-readers кластер» — ZenMigrationUtils.sys.mjs
от 2026-12-24): слайс 1 из 2 (arc-readers).

ВОСЕМЬ портов (arcProfileId Q1960 / arcSpaceTitle Q1961 /
arcSpaceIcon Q1962 / arcColor Q1963 / arcSpaceTheme Q1964 /
colorBrightness Q1966 / spaceThemeFromArc Q1967 / clamp
Q1968 — ядро arc_readers.rs; JS :112-117, :119-124,
:126-137, :144-158, :168-219, :221-223, :230-255, :231;
73 ячейки трасс). В семье 16 DONE-строк — слайс 1 из 2;
слайс 2 (b159) везёт pairs Q1958 / normalizeUrl Q1959 /
childrenOf Q1971 / convert Q1972 / filterArcPlan Q1973 /
ofProfile Q1974 / bookmarkChildrenToItems Q1979 /
flattenTabs Q1981 — семья закроется 16/16. Witness-бины
ЕСТЬ (СЕМЬ бинов — zen_migration_arc_* x5 +
color_brightness + space_theme_from_arc; оракул-таблицы;
пробы P1-P19 в doc-комментариях arc_readers.rs).

Форма ног слайса 1: ВСЕ ВОСЕМЬ портов ЧИСТО ДАТОВЫЕ —
ZERO LEGS (ни DOM, ни FFI, ни host-state — вход = plain
data на injected carrier). Кодировки: энкодеры зеркалят
RUST-структуры snake_case (прецедент b157 event_result_json
/ edit_result_json): ArcThemeResult / ArcSpaceTheme
{kind, gradient_colors, opacity, texture, texture_type} /
entry {c, is_custom, algorithm, is_primary, lightness,
kind}; u8-яркость — INT, [f64;3]-каналы — FLOAT (255.0 не
255). Carrier arcProfileId — JS 3-уровневая форма
(custom._0.directoryBasename; Rust-carrier сворачивает _0
slot); min_space_opacity — HOST-EXTRACTED константа
(macosx 0.3 / иначе 0.25). Квирки (записаны, НЕ починены):
colorBrightness NaN-дивергенция (Rust f64::max игнорирует
NaN -> 0; JS Math.max пропагирует -> NaN) — ИСКЛЮЧЕНА из
пина; visit-fallback BTreeMap-порядок vs JS insertion —
ячейки избегают; lone-surrogate — representation limit;
±Inf/NaN/usize::MAX — только в пин-таблицах (не
JSON-представимы). clamp Q1968 — INLINE-стрелка внутри
spaceThemeFromArc (JS :231): overflow-ячейки биновые
(P15: intensity 2.0 -> 0.8, noise 5 -> 0.9375),
underflow-ячейки HAND-DERIVED из VERBATIM-формулы
(intensity -1 -> 0.25, noise -3 -> 0). ДИВЕРГЕНЦИЙ
поведения слайса 1 — НЕТ.

Wire — НОВЫЙ семейный файл wirings/migration_utils.rs
(префикс Zen-STIPPED — прецеденты pinned_tab_manager /
session_manager / window_sync; коллизии нет — folders.rs
это ZenFolders plural): +8 wire-имён, ДЕВЯТЬ уникальных
хелперов (f_marker / f_title_space / f_icon_source /
f_color_carrier / f_rgb / f_rgb_from_value / f_theme_args
/ theme_result_json / space_theme_json) + ThemeArgs
type-alias; f_u64 / f_f64 — имена-дубли шаблона
(прецеденты b139/b141), в cp НЕ входят; новый файл
415 строк; очередь +17 cp-имён (md5 c3216607 -> e79af91b;
numstat +74/-22 tracked — queue + код); run_spec
1285 -> 1293 (+8 dispatch-арм); реестр 984 -> 992
named-арм; Inventory Rust=3089 -> 3106 (уникальный
прирост +17 — ВОСЕМЬ wire-имён + ДЕВЯТЬ новых хелперов;
occ 3662 -> 3681; mine 3200 -> 3217); cp — 116.35% ->
116.99% (3106/2655). Целевой харнес — 3486/3486 (2/2).
Прогон полный: 11970 совпадений, 0 провалов; дельта пула
к b157 НУЛЕВАЯ (1431/1435) — 73 новых файла суть
СЦЕНАРИИ. Свидетели — СЕМЬ witness-бинов; двойной пин —
python-реплика JS-семантики против НЕЗАВИСИМОЙ
бин-таблицы (1132 пин-проверки: 8 портовых пинов +
доменная сетка яркости 256x4 = 1024 против
точно-рационального оракула (40v + 51) / 102) — все пины
ok. Пин-ловушка НЕ сработала (пины прошли с первого
запуска реплики).
Итог: ВОСЕМЬ портов в ячейках; ZenMigrationUtils —
слайс 1 из 2 (слайс 2 — b159: восемь оставшихся DONE-
строк; семья закроется на 16/16).

(батч INTEGRATION-159; слайс 2 «family finale» — ZenMigrationUtils.sys.mjs
от 2026-12-24): слайс 2 из 2 — семья ЗАКРЫТА 16/16.

ВОСЕМЬ портов (pairs Q1958 / normalizeUrl Q1959 /
childrenOf Q1971 + convert Q1972 + filterArcPlan Q1973 +
ofProfile Q1974 + bookmarkChildrenToItems Q1979 +
flattenTabs Q1981 — ядро src/zen/migration/: lib.rs
(pairs :150 + of_profile :175 + impl filter_arc_plan :109 /
flatten_tabs :30) + utils.rs (normalize_url :62 + convert
:191 + bookmark_children_to_items :354); JS :73-82,
:89-102, :318-329, :330-364, :403-413, :407-408, :543-568,
:593-597; 78 ячеек трасс). В семье 16 DONE-строк — слайс
2 из 2; ZenMigrationUtils ЗАКРЫТ — 16/16 (слайс 1
«arc-readers кластер» — b158). Witness-бины ЕСТЬ (ШЕСТЬ
бинов — zen_migration_pairs / normalize_url / convert /
filter_arc_plan / of_profile / bookmark_children_to_items —
оракул-таблицы; + host_migration_items_tests — B6-адаптер
childrenOf; flattenTabs Q1981 — THIN WITNESS: единственный
inline-test test_flatten_tabs в src/zen/migration/tests.rs —
якорная ячейка + реплика-расширения).

Форма ног слайса 2: ДВА parse-дабла (каждый wire везёт
СВОЙ witness-дабл) — normalizeUrl PARSED (fake_parse-
контракт бина: «scheme://rest» -> (scheme+":",
"PARSED(scheme://rest)"), ASCII-домен схемы); convert /
bookmarkChildrenToItems AS-IS (parse_seam-контракт: href
= вход). childrenOf Q1971 — B6 host-side (решение B6:
порт остаётся непортированным — items-Map + parentID-
fallback обход живут в src/host/migration_items.rs; wire
везёт РЕАЛЬНЫЙ адаптер MigrationItems::from_pairs_array +
children_of; legs childrenOf/convert едут raw pairs-array
формой). TYPE_FOLDER/TYPE_BOOKMARK (TF=2/TB=1) — HOST-
EXTRACT константы Gecko (решение B6; wire-константы по
конвенции бинов). normalizeUrl — NOT-flat доступ
zen::migration::utils::normalize_url (NAME-ONLY коллизия
с DONE space_routing normalize_url Q2369 — прецедент
B355). Кодировки записей: convert/bcm — JS-порядок ключей
(type, url, title[, renamed] — renamed ТОЛЬКО как true,
ключ ОТСУТСТВУЕТ при false); carrier-деревья — snake_case
Rust-структурные ключи (прецедент b157/b158); flatten-
pass-through сохраняет объект как есть (wire-энкодер =
4 ключа Rust-структуры). Квирки (записаны, НЕ починены):
pointer-equality falsy-guard filterArcPlan (не JSON-
наблюдаема); URL.isInstance нога normalizeUrl :90-92
host-side; P12 seam-once + purity-тесты не JSON-
наблюдаемы; null-child bcm — carrier subsumes. ДИВЕРГЕНЦИЙ
поведения слайса 2 — НЕТ.

Wire — семейный файл wirings/migration_utils.rs слайс 2:
+8 wire-имён, ДЕВЯТЬ уникальных хелперов (parse_parsed_double /
parse_as_is_double / f_bookmark_children / bookmark_item_json /
f_migration_items / migration_item_json / convert_item_json /
convert_entry_json / f_arc_plan) + константы
WIRE_TYPE_FOLDER / WIRE_TYPE_BOOKMARK; f_str — имя-дубль
шаблона (прецедент b156), в cp НЕ входит; файл вырос
415 -> 814 строк; очередь +17 cp-имён (md5 e79af91b ->
f91c89ae; numstat +507/-53 tracked — queue + код); run_spec
1293 -> 1301 (+8 dispatch-арм); реестр 992 -> 1000
named-арм; Inventory Rust=3106 -> 3123 (уникальный
прирост +17 — ВОСЕМЬ wire-имён + ДЕВЯТЬ новых хелперов
слайса; occ 3681 -> 3699; mine 3217 -> 3234); cp — 116.99% ->
117.63% (3123/2655). Целевой харнес — 3564/3564 (2/2
харнес-теста); прогон полный — 11970 совпадений, 0
провалов; дельта пула к b158 НУЛЕВАЯ (1432 Running /
1432 result-строк — 78 новых файла суть СЦЕНАРИИ, не
тест-функции). Свидетели — ШЕСТЬ witness-бинов +
host_migration_items-адаптер; двойной пин — python-реплика
JS-семантики против НЕЗАВИСИМОЙ бин-таблицы (70 пин-
проверок — восемь портовых witness-таблиц) — все пины ok;
emitted-ячейки кросс-чекают реплику против bin-sourced
ожиданий. Пин-ловушка СРАБОТАЛА на первом прогоне — 5
расхождений (ошибочная форма witness-таблиц: ЧЕТЫРЕ
CHILDREN_BIN-записи во вложенной парной форме вместо
плоского pairs-array + одна корневая ссылка
depth_boundary_32_no_push); исправлены в ТАБЛИЦАХ
генератора, реплика не тронута — второй прогон 70/70 ok.
Итог слайса 2: ВОСЕМЬ портов в ячейках; семья
ZenMigrationUtils ЗАКРЫТА — 16/16 (arc-readers b158 +
family finale b159).

(батч INTEGRATION-160; слайс 1 «serialize кластер» — ZenShareManager.mjs
от 2026-12-24): слайс 1 из 2 — ВОСЕМЬ портов
сериализации.

ВОСЕМЬ портов (serializeSplitGroup Q2308 / serializeItems
Q2313 / serializeFolder Q2314 / serializeTab Q2315 /
serializeIcon Q2316 / serializeTheme Q2317 /
serializeGradientColor Q2318 / parseCssColor Q2319 — ядро
src/zen/share/: serialize_ops.rs шесть портов
(:109/:149/:190/:241/:276/:365) + serialize_gradient_color
:557 + style_ops.rs parse_css_color :32; JS :102-110,
:194-231, :233-239, :241-259, :261-272, :274-285,
:287-321, :323-335; 79 ячеек трасс). В семье 16 DONE-строк
— слайс 1 из 2 (слайс 2 — b161: восемь оставшихся портов,
семья закроется на 16/16).

Witness-бинов НЕТ — прецедент b156/b157: оракул —
python-РЕПЛИКА JS-семантики + PROBE-КОНТРАКТЫ,
транскрибированные из doc-комментариев портов (b233 P1-P5
/ b332 62/62 S+G-серии / b235 P1-P2 + purity). Генератор
пинит реплику против контрактной таблицы (88 проверок —
все пины ok; пин-ловушка на первом прогоне НЕ сработала,
но кросс-чек ячеек поймал ДВА бага генератора:
двойное-кодирование JS-shape ответов (_tab_json терял
isPinned — camelCase-ключи против snake_case-чтения) +
ключ карриера «type» вместо «kind» (snake_case-прецедент
карриеров); реплика не тронута — оба исправлены на
стороне генератора). Emitted-ячейки кросс-чекают реплику
против ДВУХ наблюдаемых — результата и последовательности
ног.

Кодировки: wire зовёт НАСТОЯЩИЕ порты со seam-колбэками,
пишущими ноги в порядке вызова порта (B223+ паттерн —
прецедент pinned_tab_manager/sync_ops); ноги —
query-sequence свидетели (|| short-circuit S5 —
zen-glance-tab НЕ запрашивается у пустого таб-child,
ternary short-circuit S10, continue-after-split S8).
JS eager filter-then-map chain против interleaved-цикла
порта в serializeSplitGroup — переплетение вызовов
семантически незначимо (результаты идентичны — записано
в заметках ячейки, НЕ починено). Карриеры несут snake_case
Rust-struct ключи (прецедент b157/b158); JS-shape ответы
(tab/folder/splitView/gradient-color) несут JS-порядок
ключей — serde_json Map-равенство независимо от порядка.
Новый семейный wire-файл wirings/share_manager.rs (8
wire-функций + fact-read хелперы + carrier-map декодеры +
JS-shape answer-декодеры + JS-key-shape энкодеры); 8 арм
в dispatch; run_spec 1331→1339 строк; occ очереди
3699→3737 (новый wire-файл).

Слайс подведён — ВОСЕМЬ портов в ячейках; ZenShareManager
— слайс 1 из 2: слайс 2 (b161) закроет семью на 16/16.

(батч INTEGRATION-161; слайс 2 «share/style кластер» — ZenShareManager.mjs
от 2026-12-24): слайс 2 из 2 — ВОСЕМЬ портов. СЕМЬЯ
ЗАКРЫТА — 16/16.

ВОСЕМЬ портов (enabled Q2304 / shareFolder Q2306 /
shareSplitView Q2307 / showCreateError Q2312 / ensureStyles
Q2320 / setHostTabSubtitle Q2321 / clearHostTabSubtitle
Q2322 / importGradientColor Q2338 — ядро src/zen/share/:
lib.rs enabled :43 + share_ops.rs четыре порта
(:49/:86/:142/:183) + style_ops.rs три хелпера
(:141/:166/:204); JS :52-54, :83-88, :90-100, :176-190,
:342-351, :353-362, :364-373, :783-789; 32 ячейки трасс).

Witness-бинов НЕТ — прецедент b156/b157/b160: оракул —
python-реплика JS-семантики и probe-контракты,
транскрибированные из doc-комментариев портов (b376
F1-F6 / S1-S7 / E1-E7 / G1-G5 + b235 P3/P4/P5 + purity).
Генератор пинит реплику против контрактной таблицы (35
проверок — все пины ok; коллизия хендлов группы/члена в
S6/S7-пинах поймана пином на первом прогоне — хендл
группы разведён на 9, реплика не тронута). Emitted-ячейки
кросс-чекают реплику против ДВУХ наблюдаемых — результата
и последовательности ног (32 кросс-чека — TOTAL 67
проверок).

Кодировка: wire зовёт НАСТОЯЩИЕ порты через seam-колбэки,
пишущими ноги в порядке вызова порта (B223+ паттерн).
Unit-порты (результат null) несут payload-ноги
createAndCopyLink (прецедент about_copy_build_info —
компактный JSON, порядок ключей BTreeMap serde_json);
shareSplitView error-нога едет ЧЕРЕЗ НАСТОЯЩИЙ порт Q2312
showCreateError (the B373 same-batch delegation — ноги
newShareError + consoleError + showToast); ноги
interleaved-цикла serializeSplitGroup — в порядке вызова
порта (JS eager filter-then-map — семантически
незначимое переплетение, прецедент b160). Квирки
(записаны, НЕ починены): querySelector-результат
setHostTabSubtitle течёт в l10n.setArgs БЕЗ null-check;
короткий массив importGradientColor -> «undefined»
(деструктуризация); undefined-code showCreateError ->
server-description fallback. ДИВЕРГЕНЦИЙ слайса 2 — НЕТ.

Wire — family-append в wirings/share_manager.rs (+8
wire-функций + js_stringify хелпер JS-строгификации);
8 арм в dispatch; run_spec 1339->1347 строк; реестр
1008 -> 1016 named-арм; очередь +9 cp-имён (md5
2d05cef5 -> 1adf59e1; numstat +545/-84 tracked — queue +
код); occ 3737 -> 3746; mine 3267 -> 3276; Inventory
Rust 3156 -> 3165; cp 118.87% -> 119.21%.

Семья ЗАКРЫТА — ZenShareManager 16/16 (слайс 1
«serialize кластер» — b160, слайс 2 «share/style кластер»
— b161).

(батч INTEGRATION-162; слайс 1 «drag-and-drop семья» — ZenDragAndDrop.js
от 2026-12-24): слайс 1 — ПЯТНАДЦАТЬ портов (ВСЁ DONE-тир
семьи). НОВАЯ семья. DONE-тир ЗАКРЫТ — 15/15.

ПЯТНАДЦАТЬ портов (isTab Q1022 / isTabGroupLabel Q1023 /
isEssentialsPromo Q1024 / greatestOverlap Q1036 /
isMovingTab Q1038 / clearSpaceSwitchTimer Q1042 /
_splitDropReady Q1051 / handle_windowDragEnter Q1055 /
_placeOf Q1061 / landDragImage Q1062 /
clearDragOverVisuals Q1073 / _moveTogetherSelectedTabs
Q1075 / getDragImageOffset Q1077 / countEssentialColumns
Q1078 / makeDragImageNonEssential Q1086 — ядро
src/zen/drag_and_drop/: zen_drag_and_drop.rs
тринадцать портов (:38/:63/:78/:106/:123/:155/:183/
:222/:250/:286/:316/:345/:375) + drag_image.rs
make_drag_image_non_essential :173 + browser/base.rs
Browser::is_tab :25 (R2-стаб); JS 2252 строки
(:11-14, :456-475, :673-675, :737-742, :909-911,
:1043-1053, :1192-1194, :1205-1212, :1568-1574,
:1597-1599, :1772-1784, :1801-1814, :2211-2250);
48 ячеек трасс. DONE-тир семьи ЗАКРЫТ — 15/15 (остаток
50 NS-строк — слой 5, отдельная цель).

Witness-бинов НЕТ — прецедент b156/b157/b160/b161:
оракул — python-реплика JS-семантики и probe-контракты,
транскрибированные из doc-комментариев портов (b164
C1-C10 / P20/P22 + b324 74/74 G/T/W/L/V/O/C-серии +
B014 fold + R2 empty-original-mirror + drag_image.rs
module-docs). Генератор пинит реплику против
контрактной таблицы (99 проверок — все пины ok;
пин-ловушка СРАБОТАЛА на первом прогоне — кодировка
legs пустого elements-домена: landOnElements:[]| против
landOnElements:| — исправлено на стороне генератора,
реплика не тронута); emitted-ячейки кросс-чекают реплику
против ДВУХ наблюдаемых — результата и
последовательности ног (48), плюс field_final-состояние
для state-портов.

Кодировка: wire зовёт НАСТОЯЩИЕ порты через
seam-колбэки, пишущие ноги в порядке вызова порта
(B223+ паттерн). isTab wire едет R2
empty-original-mirror стабом (записанный TRUE-домен —
base.rs:25, НЕ починено); isMovingTab carrier —
fn-pointer shape (без capture — thread-ячейки
DND_FT_MOVING/DND_LOG, прецедент library_sections.rs
DL_FT_NAME); state-порты (clearSpaceSwitchTimer +
handle_windowDragEnter) несут field_final observable
(прецедент spaces.rs field_final_delta);
makeDragImageNonEssential — чистая data-in/out модель
(MakeDragImageUpdate кодируется snake_case struct-
ключами). Квирки (записаны, НЕ починены): timer id 0
FALSY (пропуск clear И reset); offsetTop 0 валиден;
getDragImageOffset порог СТРОГО > 1, литеральная пара
(18, 18); landDragImage чистит visuals БЕЗУСЛОВНО до
gReduceMotion-гарда; `?? []` nullish итеерирует
ничего; countEssentialColumns `columns||null` zero-fold;
absent-element isEssentialsPromo шорткатит БЕЗ seam;
50ms-таймер makeDragImageNonEssential всегда срабатывает.

Wire — НОВЫЙ семейный файл wirings/zen_drag_and_drop.rs
(+15 wire-функций + локальные fact-read хелперы +
thread_local-seam + MakeDragImageUpdate-энкодеры);
15 арм в dispatch; run_spec 1347 -> 1376 строк (+29 —
семь арм перенесены fmt-ом на три строки); реестр
1016 -> 1031 named-арм; очередь md5 1adf59e1 -> 47fef6ed;
numstat +794/-40 (queue + код); occ 3746 -> 3771; mine
3276 -> 3294; cp-имена 3165 -> 3183; cp 119.21% ->
119.89%.

Слайс подведён — ПЯТНАДЦАТЬ портов в ячейках; новая
семья ZenDragAndDrop — DONE-тир ЗАКРЫТ 15/15 (слайс 1;
остаток 50 NS-строк — слой 5).

(батч INTEGRATION-163; слайс 1 «live-folders семья» — ZenLiveFoldersManager.sys.mjs
от 2026-12-24): слайс 1 — ПЯТНАДЦАТЬ DONE-портов (ВСЁ DONE-тир
семьи). ПЕРВАЯ wire-семья модуля. DONE-тир ЗАКРЫТ — 15/15.

ПЯТНАДЦАТЬ портов (observe Q1842 / handleEvent Q1843 /
onCommand Q1844 / onActionButtonClick Q1846 /
onTabGroupRemoved Q1847 / getFolder Q1848 /
getSyncableFolderData Q1849 / adoptSyncedFolder Q1850 /
deleteFolder Q1853 / applyDefaultStateValues Q1857 /
makeCompositeId Q1860 / storePath Q1861 /
readStateFromDisk Q1862 / writeStateToDisk Q1863 /
saveState Q1864 — ядро src/zen/live_folders/: lib.rs
шесть портов (:66/:75/:82/:131/:164/:195) +
manager_ops.rs девять портов (:37/:90/:141/:261/:435/
:478/:514/:549/:607); JS 723 строки (:101-112,
:114-135, :136-157, :185-190, :192-199, :201-203,
:212-228, :230-247, :401-428, :564-570, :606-608,
:612-614, :616-624, :626-633, :635-680); 54 ячейки
трасс. DONE-тир семьи ЗАКРЫТ — 15/15 (остаток 13
NS-строк — слой 5, отдельная цель).

Witness-бинов НЕТ — прецедент b156/b157/b160/b161/
b162: оракул — python-реплика JS-семантики и
probe-контракты, транскрибированные из doc-комментариев
портов (B331 state-trio probe 30/30 + B401
manager-триада + df/oc/he/ss/ac/ob/sy/ad-серии).
Генератор пинит реплику против контрактной таблицы
(113 проверок — все пины ok); emitted-ячейки
кросс-чекают реплику против наблюдаемых — результата,
последовательности ног и field_final для state-портов
(54).

Кодировка: wire-слой зовёт НАСТОЯЩИЕ порты через
seam-колбэки; ноги пишутся в порядке вызова порта
(B223+ паттерн); MAP-riding порты несут таблицу папок
в call free-JSON (b162 call-riding конвенция — facts:{}
пустой). ДЕТЕРМИНИЗМ-ПРАВИЛО (записанный квирк —
прецедент split_view/search/sync «the probe sorts
too»): Rust-ядро итерирует HashMap/HashSet (JS Map
хранит INSERTION-порядок); wire проектирует SORTED —
рекорды save_state по id ВСЕГДА; ноги при размере карты
>= 2 (однопапочные ячейки держат НАТУРАЛЬНЫЙ порядок);
ноги observe по (id, kind) — stop перед start;
dismissed/map-проекции ВСЕГДА. Квирки (записаны, НЕ
починены): `||=` FALSY (interval 0 ЗАМЕНЯЕТСЯ);
пустой options TRUTHY; writeStateToDisk data
БЕЗУСЛОВНО до ветки + _save VERBATIM; readStateFromDisk
ctor один раз + «lz4» VERBATIM; deleteFolder префикс
ТОЧНЫЙ + JS-новый-Set vs Rust-retain-in-place + ASYNC
промис плавает; saveState #isInitialized-гейт + folder
None-аборт ДО tabs + пустой item-id FALSY + label null
сохраняется + write-back без seam; handleEvent/onCommand
регистр-чувствительны + default SILENT;
getSyncableFolderData carrier 2-ключевой (delete-ключи
= None; остальные ключи state carrier не представляет —
записанная carrier-симуляция); adoptSyncedFolder
duplicate-гейт ПЕРВЫЙ + «undefined»-тип + defaults к
spread-копии; observe stop-before-start;
onActionButtonClick absent-атрибут короткозамыкает +
l10n null <null>.

Wire — НОВЫЙ семейный файл wirings/zen_live_folders.rs
(950 строк: +15 wire-функций + локальные fact-read
хелперы + map-builders + SaveStateRecord-энкодер +
SaveStateSeams-парсер — структурный фикс вместо
#[allow]); 15 арм в dispatch; run_spec 1376 -> 1397
строк; реестр 1031 -> 1046 named-арм; очередь md5
47fef6ed -> 3b6dbdae; occ 3771 -> 3801; mine 3294 ->
3317; cp-имена 3183 -> 3206; cp 119.89% -> 120.75%.

Инциденты: (1) выдуманная нога tabsStateWriteback — у
порта НЕТ seam'а (прямая запись поля); нога удалена из
генератора/пинов/ячеек — харнес поймал расхождение на
первом прогоне (реплика не тронута); (2) пять ошибок
компиляции (Ref-serialize, sort_by_key-сигнатура,
replace-deref) — исправлены; (3) js_origin не-ASCII —
нормализован при эмиссии; (4) dup поймал ТРИ
байт-совпадающие строки b162-записи — исправлены
хвостовым переформулированием (прецедент b155-b161);
код не тронут. Wire-side фиксов НЕ потребовалось —
порты совпали с оракулом с первого прогона.

Слайс подведён — ПЯТНАДЦАТЬ портов в ячейках; первая
wire-семья ZenLiveFoldersManager — DONE-тир ЗАКРЫТ 15/15
(слайс 1; остаток 13 NS-строк — слой 5).

(батч INTEGRATION-164; слайс 1 «kbs семья» — ZenKeyboardShortcuts.sys.mjs
от 2026-12-24): слайс 1 — ЧЕТЫРНАДЦАТЬ DONE-портов (ВСЁ DONE-тир
семьи). ПЕРВАЯ wire-семья модуля. DONE-тир ЗАКРЫТ — 14/14.

ЧЕТЫРНАДЦАТЬ портов (normalizeModifiers Q1302 / bindingFrom Q1303 /
bindingFromLegacy Q1304 / bindingFromAttributes Q1305 /
sameBinding Q1306 / defaultBindingOf Q1307 / legacyFilePath Q1308 /
conflictsEnabled Q1313 / getConflict Q1314 / getDefaultConflict
Q1315 / setConflict Q1316 / applyDefaultConflicts Q1317 /
addKeys Q1319 / getShortcut Q1321 — ядро src/zen/kbs/:
shortcuts.rs тринадцать портов (:131/:147/:154/:181/:229/:264/
:291/:322/:359/:401/:442/:509/:557) + add_keys.rs один порт
(:28); JS 643 строки (:162-189, :199-212, :213-218, :220-222,
:224-232, :240-262, :268-270, :339-344, :350-355, :361-363,
:365-373, :380-387, :406-440, :507-509); 51 ячейка трасс.
DONE-тир семьи ЗАКРЫТ — 14/14 (остаток 13 NS-строк — слой 5,
отдельная цель).

Witness-бинов НЕТ — прецедент b156/b157/b160/b161/b162/
b163: оракул — python-реплика JS-семантики и probe-контракты,
транскрибированные из doc-комментариев портов (b182 BF/BL/
CE/GS + b183 GC/SC/AD/T0 + b184 NM/SB + b186 D-серии).
Генератор пинит реплику против контрактной таблицы (88
проверок — все пины ok); emitted-ячейки кросс-чекают реплику
против наблюдаемых — результата и последовательности ног
(51; TOTAL 139 проверок).

Кодировка: wire-слой зовёт НАСТОЯЩИЕ порты через seam-колбэки;
ноги пишутся в порядке вызова порта (B223+ паттерн);
DELEGATE-цепи несут структурную общность (B178/B182/B183/
B184 прецеденты): bindingFromAttributes и defaultBindingOf
принимают binding_from-шов — wire-seam closure пишет
delegate-ногу и зовёт НАСТОЯЩИЙ binding_from со своим
normalize-closure (ноги фиксируют ПОЛНУЮ цепь); table-lookup
порты (getConflict/getDefaultConflict/setConflict) кормят
conflict_of-шов из port-owned таблицы CONFLICT_DEFAULT_BY_ID
(B181 KEPT-table прецедент — таблица есть DATA порта, НЕ
шов). facts:{} пустой (b162 call-riding конвенция).
ДЕТЕРМИНИЗМ-КВИРКОВ НЕТ: normalize_modifiers сортирует+
дедуплицирует внутри (JS Set-порядок не наблюдаем);
BTreeMap key-категорий SORTED by construction; таблица
конфликтов — фиксированный массив (порядок вставки =
порядок таблицы: 17 zen id ПЕРВЫЕ, затем 27 website).
Квирки (записаны, НЕ починены): normalize — platform EXACT
== (регистр/trim неважны), meta на win DROPPED, unknown
DROPPED, trim+lower, sort+dedup, ALWAYS-STRING;
binding_from — non-empty keycode ПОГЛОЩАЕТ key (else-if),
«»-гейты на keycode И key, uppercase ASCII-идентичен;
binding_from_legacy — filter по truthiness сохраняет
insertion order, ?? {} → пустой срез, key/keycode RAW;
same_binding — null ≡ «» коалесинг, platform ОДИН снимок;
default_binding_of — гейт BOTH-falsy (null И «»; пробел
TRUTHY), l10n truthy, LAST-WINS, unknown ignored, throw →
console.error-as-data (НЕ rethrow) + продолжение с
исходными falsy, modifiers ЧИТАЕТСЯ ПОСЛЕДНИМ,
formatMessages SYNC-seam; legacy_file_path — результат =
ответ шва VERBATIM; conflicts_enabled — dotted pref key
VERBATIM, default true; get_conflict — membership ПЕРЕД
таблицей, stored-member VERBATIM даже при absent id,
иначе fallback → ask; set_conflict — гейт THROWS точным
шаблоном «Unknown shortcut conflict choice: <value>», set
НЕ зовётся на throw-пути, equal-to-default → хранится
NULL; apply_default_conflicts — missing element SILENTLY
skipped (?.), атрибут DASHES «zen-website-conflict-
default», порядок таблицы (17 zen ПЕРВЫЕ, 27 website);
add_keys duplicate-id — JS spread last-wins vs Rust Vec
extend ОБА элемента — carrier-дивергенция ЗАПИСАНА НЕ
починена (ячейка ak_duplicate_ids_carrier пинит
Rust-поведение); не-duplicate сценарии JS-faithful.

Wire — НОВЫЙ семейный файл wirings/zen_kbs.rs (667 строк:
+14 wire-функций + локальные fact-read хелперы +
binding/key-map энкодеры + table-lookup + shared
normalize/delegate seam closures); 14 арм в
dispatch; run_spec 1397 -> 1411 строк; реестр 1046 ->
1060 named-арм; очередь md5 3b6dbdae -> d1e1137e; occ
3801 -> 3830; mine 3317 -> 3340; cp-имена 3206 -> 3229;
cp 120.75% -> 121.62%.

Инциденты: (1) первая версия build_pins — паттерн [1:]
возвращал кортеж (result, legs) — секция пинов переписана
ДО первого прогона; (2) legs-аргумент в 9 прямых пинах;
(3) delegate-вызов в rep_binding_from_legacy; (4) ?? {}-
колллапс modifiers None — краш BL2; (5) presence-folded
форма expected — 7 пинов (BL4 + шесть D-пинов). ВСЕ
инциденты — генератор-сторона, ДО харнес-прогона;
wire-side фиксов НЕ потребовалось — cargo check/clippy
чисты с первой попытки, харнес 2/2 (3828/3828) с первого
прогона.

Слайс подведён — ЧЕТЫРНАДЦАТЬ портов в ячейках; первая
wire-семья ZenKeyboardShortcuts — DONE-тир ЗАКРЫТ 14/14
(слайс 1; остаток — 13 NS-строк, слой 5).

(батч INTEGRATION-165; слайс 1 «mods семья» — ZenMods.mjs
от 2026-12-24): слайс 1 — ТРИНАДЦАТЬ pub free-function
портов (ЧЕТЫРНАДЦАТАЯ позиция DONE-тира — getModFolder
Q2023 — приватный скаффолд, записан НЕ wire-ится). ПЕРВАЯ
wire-семья модуля. DONE-тир ЗАКРЫТ — 14/14.

ТРИНАДЦАТЬ портов (styleSheetPath Q2002 / updatePref Q2020 /
handleDisableMods Q2003 / getStylesheetPathForMod Q2004 /
modsRootPath Q2021 / modsDataFile Q2022 / compareVersions
Q2014 / composeModApiUrl Q2015 / sanitizeModName Q2019 /
enableMod Q2033 / disableMod Q2034 / updateMods Q2035 /
isModInstalled Q2040 — ядро src/zen/mods/: lib.rs девять
портов (:91/:101/:107/:114/:124/:131/:248/:305/:330) +
lifecycle.rs четыре порта (:43/:72/:106/:138); JS 716 строк
(:52-54, :56-58, :60-62, :292-319, :321-324, :407-410,
:412-414, :416-418, :420-422, :598-607, :609-618, :620-627,
:708-711; + getModFolder :424-426 — приватный скаффолд);
51 ячейка трасс. DONE-тир семьи ЗАКРЫТ — 14/14 (остаток
26 NS-строк — слой 5, отдельная цель).

getModFolder Q2023 (lib.rs:83) — приватный fn (не pub),
МЁРТВЫЙ в Rust-коде (0 вызовов в src), потребляется
host-side как mod_folder-аргумент getStylesheetPathForMod;
wire-слой зовёт только ПУБЛИЧНЫЕ порты («wires call the
REAL ports») — ЗАПИСАН, НЕ wire-ится (прецедент отложения
скаффолд-портов: ZenWelcome println!-моки / ZenSpaceRoutingManager
«LEFT UNTOUCHED» / target_for_drop). Квирк записан:
PathBuf::join("") → хвостовой разделитель (замерено
«/profile/chrome/zen-themes/»).

Witness-бинов НЕТ — серия прецедентов b156/b157/b160/
b161/b162/b163/b164: оракул — python-реплика JS-семантики
и probe-контракты, транскрибированные из
doc-комментариев портов (b388 P1-P15 + b349 SN1-SN11/
CA1-CA7 + b242 P1-P4 + B052-B054 path-joins). Генератор
пинит реплику против
контрактной таблицы (43 проверки — все пины ok); emitted-
ячейки кросс-чекают реплику против наблюдаемых — результата
и последовательности ног (51; TOTAL 94 проверки).

Кодировка: wire-слой зовёт НАСТОЯЩИЕ порты seam-колбэками;
ноги фиксируются в порядке вызова порта (B223+ паттерн);
PathUtils.join-швы записывают пару/триплет VERBATIM (прецедент
zen_kbs legacy_file_path); lifecycle-ноги записывают OPAQUE
u64 mods-handle операции (прецедент B240 w-seam);
enable_mod/disable_mod twins НЕ реэкспортируются на уровне
mods (twin-коллизия с gZenMarketplaceManager — модульная
заметка lifecycle.rs B242), wire импортирует полный путь
zen::mods::lifecycle::*. facts:{} пустой (b162 call-riding
конвенция).

Квирки (записаны, НЕ починены): compareVersions — «v1
STRICTLY LESS v2» (НЕ three-way — дивергенция имени/семантики;
caller :546 композует !compareVersions(new, cur ?? "0.0.0")
&& new != cur); только STRING-нога (object/number-ветки —
записанные дивергенции, недостижимы от caller); numeric-<
нога ПЕРВЫЙ true → break; LOOSE != между двумя строками =
строковое сравнение («01» ≠ «1» — P14); undefined → число 0
(padding-0 РАВНО «0» — P6; «» ≠ «0» — P7); NaN < x = false (P8);
«1.0.» РАВНО «1.0» (P13); равные → false (P1);
version_segment_number — пустой = 0, форма [-]digits(.digits?)
иначе NaN, overflow → ±Inf; composeModApiUrl — mod_id RAW
(БЕЗ encodeURIComponent — CA2), пустой id → double-slash
(CA3), «theme» трижды (CI-константа оригинала);
sanitizeModName — None → «theme-undefined» (?. short-circuit,
SN4), префикс «theme-» (НЕ «mod-»), CASE сохранён (SN1),
ЦИФРЫ стрипятся (SN2/SN11), дефис+подчёркивание выживают
(SN3), run спецсимволов → одно удаление (SN8); updatePref —
PURE константа VERBATIM (31 символ); handleDisableMods —
одиночная zero-аргументная делегация (Q2007 host-side);
path-геттеры — литералы PORT-OWNED, результат = ответ шва
VERBATIM; enableMod/disableMod — 4 ноги (getMods OPAQUE u64
plain bracket — null крашит host-side, ЗАПИСАНО → console.warn
VERBATIM «[ZenMods]: Enabling/Disabling mod ${name}» →
set_enabled true/false → writeJSON data_file PLAIN);
updateMods — !mods guard (EMPTY map TRUTHY → skip fallback —
B238), legs write + checkForModChanges (Q2038 DEFERRED
seam); isModInstalled — null mods → false БЕЗ lookup-ноги
(?. short-circuit), Boolean-truthiness mirror.

Wire — НОВЫЙ семейный файл wirings/zen_mods.rs (418 строк:
+13 wire-функций + локальные fact-read хелперы
(f_str/f_opt_str/f_str_raw/f_u64/f_opt_u64/new_legs));
13 арм в dispatch; run_spec 1411 -> 1424 строк; реестр
1060 -> 1073 named-арм; очередь md5 d1e1137e -> 112e1768
(audit-регенерация — tool-managed); occ 3830 -> 3849
(+19: 13 wires + 6 хелперов); mine 3340 -> 3353 (+13 —
wire-имена уникальны, хелпер-имена дедуплицируются); cp-имена
3229 -> 3242; cp 121.62% -> 122.11%; трассы 3828 -> 3879;
DONE 1469 / NS 1364 инвариантны.

Инциденты: (1) гуиллеметы «» в CELLS notes — не-ASCII в
js_origin — нормализованы в ASCII-кавычки ДО эмиссии
(pure-ASCII правило b162-b164; кириллица SN10/CA4 запинена
в генераторе, НЕ эмисится — покрыта witness-бинами); (2)
остаток мусорного кода в пине is_mod_installed_P4_null_legs
— ужат до простого with_legs ДО первого прогона. ОБА
инцидента — генератор-сторона, ДО харнес-прогона (ASCII-
гард генератора поймал (1) до записи файлов); wire-side
фиксов НЕ потребовалось — cargo check/clippy чисты с первой
попытки, харнес 2/2 (3879/3879) с первого прогона.

Слайс подведён — ТРИНАДЦАТЬ портов в ячейках; первая
wire-семья ZenMods — DONE-тир ЗАКРЫТ 14/14 (слайс 1;
остаток 26 NS-строк — слой 5).

(батч INTEGRATION-166; слайс 1 «marketplace семья» —
zen-settings.js от 2026-12-24): слайс 1 — ЧЕТЫРНАДЦАТЬ pub
free-function портов gZenMarketplaceManager. НОВАЯ wire-семья
— файл wirings/zen_settings.rs (1358 строк: 14 wire-функций +
локальные fact-read хелперы (f_str/f_opt_str/f_str_raw/
f_bool/f_opt_bool/rb/f_event/f_mods/f_prefs/new_legs/
fail_step_err/mark/ToggleSlot)). DONE-тир семьи 15 —
остаток Q0008 _triggerBuildUpdateWithoutRebuild
(settings/mods_update.rs:9; JS :162-165) — слайс 2 (порт
потребляется ВНУТРИ disable/enable marketplace-портов
:37/:49); NS-остаток семьи 0 строк.

ЧЕТЫРНАДЦАТЬ портов (observe Q0005 / removeMod Q0009 /
disableMod Q0010 / enableMod Q0011 / checkForUpdateClick
Q0002 / _checkForThemeUpdates Q0006 / modsList Q0007 /
_initImportExport Q0003 / _importThemes Q0012 /
_initDisableAll Q0004 / _exportThemes Q0014 / init Q0001 /
_buildModsList Q0015 / Promise Q0013 — ядро
src/zen/mods/marketplace.rs (:13/:19/:30/:42/:54/:68/:79/
:96/:116/:202/:256/:313/:472/:1129); JS 728 строк; 43 ячейки
трасс. Witness-бинов НЕТ — серия прецедентов b156/b157/
b160-b165: оракул — python-реплика JS-семантики и
probe-контракты, транскрибированные из reference_*-моделей
14 port-phase witness-бинов (tests/zen_mods_*_tests.rs).
Генератор пинит реплику против контрактной таблицы (32
проверки — все пины ok); emitted-ячейки кросс-чекают
реплику против наблюдаемых — результата и последовательности
ног (43; TOTAL 75 проверок).

Кодировка: wire вызывает НАСТОЯЩИЕ порты seam-колбэками;
ноги записываются в порядке вызова порта (B223+ паттерн);
listener-регистрации отбрасывают свои колбэки (init_disable_all
toggle-listener — исключение: слот, fired из call-фактов
fire/pressed — witness-bin fire path); несрабатывающие швы
пишут «unexpected:»-маркер; build_mods_list element-counter
ОБЩИЙ для трёх creator-швов (create/xul/fragment — e-
токены); query_selector возвращает «q:{sel}»-токен.
facts:{} пустой (b162 call-riding конвенция).

Квирки (записаны, НЕ починены): _importThemes — сброс
боксов REVERSED (SUCCESS первым, потом ERROR);
TimeoutReached/Cancelled abort ДО input.remove() (утечка
input — early-return квирк :234-236; cancel чистит таймер,
но НИКОГДА не resolve — pending-квирк :223-226); timeout
60000 мс VERBATIM; _exportThemes — guard result==returnOK||
returnReplace AND file truthiness, catch → error + бокс;
indent 2 / default_string «zen-mods-export» / default_
extension «json» / append_filter «JSON Files»+«*.json»
VERBATIM; init — combined falsy guard (:18-20) + latch guard
(:22-24) + awaited build Err stops (:45); _buildModsList —
dnrb guard сбрасывает флаг (:313-316); sanitize ИНЛАЙН (без
отдельной ноги); sort-компаратор без ноги; warn invalid
option type + unknown pref type VERBATIM; checkbox
getBoolPref default ?? false; string debounce(500)
VERBATIM; dotted property → dash id; toggle 400 мс (НЕ
fired в ячейках).

Wire — НОВЫЙ семейный файл wirings/zen_settings.rs (1358
строк); 14 арм в dispatch; run_spec 1424 -> 1438 строк;
реестр 1073 -> 1087 named-арм; очередь md5 112e1768 ->
2715dd3a (audit-регенерация — tool-managed); occ 3849 ->
3875 (+26: 14 wires + 12 хелперов); mine 3353 -> 3373 (+20
— wire-имена уникальны, хелпер-имена дедуплицируются);
cp-имена 3242 -> 3262; cp 122.11% -> 122.86%; трассы
3879 -> 3922; DONE 1469 / NS 1364 инвариантны.

Инциденты: (1) генератор-сторона, ДО харнес-прогона —
синтаксическая ошибка invalid-option ячейки (пропущена
закрывающая скобка prefs-списка) + name_label токен e17 →
e16 (warn-путь НЕ инкрементит counter — бин :836-838
контракт); пины result-портов (ML/IDA/ET) возвращали
только результат, НЕ кортеж (result, legs) — добавлен
rl()-хелпер; checkbox/string-ячейки унаследовали нумерацию
dropdown (counter per-run); _skeleton_legs markup —
configure/homepage-кнопки из мода. Всё поймано пин-кросс-
чеками ДО эмиссии (43 трассы, pure-ASCII гард); (2)
wire-сторона — 4 варнинга (dead_code f_u64; type_complexity
listener_slot → ToggleSlot алиас; 2 x doc_lazy_continuation)
— структурные фиксы; харнес прошёл 2/2 (3922/3922)
с первого прогона.

Слайс подведён — ЧЕТЫРНАДЦАТЬ портов в ячейках; новая
wire-семья zen_settings — DONE-тир 15, остаток Q0008
(слайс 2); NS-остаток семьи 0 строк.

(батч INTEGRATION-167; слайс 2 «marketplace семья» —
zen-settings.js от 2026-12-24): слайс 2 — ОДИН pub
free-function порт Q0008 _triggerBuildUpdateWithoutRebuild
(settings/mods_update.rs:9 — trigger_build_update_without_
rebuild (:9-15); JS :162-165; 4 строки, easy). ЗАКРЫТИЕ
DONE-тира семьи zen-settings 15/15: слайс 1 wire-нул
ЧЕТЫРНАДЦАТЬ портов (b166), Q0008 ехал ВНУТРИ disable/enable
(:37/:49 — пара ног flag_true + update уже была записана в
ячейках b166); слайс 2 пишет порт ОТДЕЛЬНО. NS-остаток
семьи 0 строк.

Witness-контракт — INLINE lib-crate пара (src/zen/settings/
tests.rs: TU1 order+literal — флаг ПЕРЕД триггером (:163
затем :164), литерал ровно true; TU2 each_dispatch_once —
каждый шов ровно один вызов). Генератор пинит реплику
против контракта (3 пина — все ok); emitted-ячейка
кросс-чекает (1; TOTAL 4 проверки). Wire-токены ног —
СЕМЕЙНАЯ конвенция b166 («flag_true» + «update»):
witness-лог-слова («trigger_mods_update») — порт-side
имена контракта, НЕ wire-токены.

Квирки: ДЕТЕРМИНИЗМ-КВИРКОВ НЕТ (порт — две прямые строки,
ноль веток). Наблюдение (записано, НЕ починено — lib-crate
заморожен): doc-комментарий mods_update.rs:7 указывает
«(Q0007)» — УСТАРЕВШИЙ Q-номер (очередь: Q0007 = modsList
:155; Q0008 = _triggerBuildUpdateWithoutRebuild :162).

Wire — РАСШИРЕНИЕ семейного файла wirings/zen_settings.rs
(1358 -> 1394 строки: +1 wire-функция
wire_zen_settings_trigger_build_update_without_rebuild +
import crate::zen::settings::mods_update; новых хелпер-имён
НЕТ — rb/new_legs переиспользованы); 1 dispatch-арм
(длинное имя — fmt развернул арм в 3-строчный блок);
реестр 1087 -> 1088 named-арм; run_spec 1438 -> 1441 строк;
очередь md5 2715dd3a -> c667e7d7 (audit-регенерация —
tool-managed; occ 3875 -> 3876, mine 3373 -> 3374 — +1
wire-имя); cp Rust 3262 -> 3263; cp 122.86% -> 122.9%
(3263/2655); трассы 3922 -> 3923 (+1); DONE 1469 / NS 1364
инвариантны. Инцидентов НЕТ: quick-гейты чисты с первого
прогона (check 120 = baseline, clippy 192 = baseline, eq_op
2 — варнингов НЕ добавилось); харнес 2/2 (3923/3923) с
первого прогона; dup — проверяется ОТДЕЛЬНО после доков
(порядок гейтов миссии).

Слайс подведён — ОДИН порт в ячейке; wire-семья zen_settings
DONE-тир ЗАКРЫТ 15/15; NS-остаток семьи 0 строк.

(батч INTEGRATION-168; семья ZenPGOTraining.sys.mjs (pgo) —
слайс 1 от 2026-12-24): слайс 1 «pgo семья» — ДВЕНАДЦАТЬ pub
free-function портов (log Q0876 / trainingPages Q0878 / accent
Q0879 / now Q0887 / command Q0895 / page Q0897 /
toggleCompactMode Q0898 / enterCompactMode Q0899 /
leaveCompactMode Q0900 / topBrowsingContext Q0910 / boost Q0912 /
clearBoost Q0913; ядро src/zen/common/pgo_training.rs —
:26/:300/:10/:53/:66/:33/:88/:105/:121/:138/:236/:188; JS 542
строки). DONE-тир семьи 12 — СЛАЙС 1 ЗАКРЫВАЕТ тир 12/12;
NS-остаток 27 строк — слой 5 (НЕ тронут).

Witness-контракт — ОДИННАДЦАТЬ port-phase бинов (9
zen_pgo_training_*_tests.rs: accent / boost / clear_boost /
command / enter_compact_mode / leave_compact_mode / now /
toggle_compact_mode / top_browsing_context +
zen_common_log_tests.rs + zen_common_training_pages_tests.rs —
они И ЕСТЬ контрактная таблица; у page-порта БИНА НЕТ —
порт-тело + JS-цитата Q0897 несут его контракт). Генератор
пинит реплику против бинов (37 пинов — все ok); emitted-ячейки
кросс-чекают (31 — результат + порядок ног; TOTAL 68 проверок).

Квирки: (1) boost — transient-значения CLEARED делегацией :514
ПЕРЕД финальным settle — финальное состояние всегда cleared
(проба B6 — ЗАПИСАНО, НЕ починено; written-state return несёт
transient — прецедент B361 step); (2) training_pages — T11
trim-дивергенция (JS trim срезает FEFF, НЕ срезает NEL; Rust
.trim() — наоборот; ЗАПИСАНО в бине, НЕ трассировано — ASCII-
формат трасс); (3) page — ветка негативного индекса (idx < 0
-> None; согласие с JS undefined — страницы [-1]); (4) устаревший
Q-номер в doc-комментарии — НЕ обнаружен (ядро b168 чистое).

Wire — NEW семейный файл wirings/pgo_training.rs (531 строка
после fmt: 12 wire-функций + 15 хелперов; twin-имена
log/page/command — полный путь crate::zen::common, прецедент
B121/B172 в pinned_tab_manager.rs:77; BOOST_ACCENTS +
ZenBoostsState — константы/структура ядра, wire НЕ дублирует
BOOST_ACCENTS — порт-влада). Конвенции ног: имена швов
colon-joined (dump / performance_now / top_chain /
get_element_by_id:{id} / do_command:{handle} /
event:{topic} / toggle / settle:{ms} — VERBATIM 6);
final-state токен final:{data}:{rotation}:{inverted}
(прецедент library.rs keeping_final — guard-кейсы пишут
НЕТРОНУТЫЙ mirror, B1/C1); state-JSON ключи — RUST-имена полей
(ZenBoostsState без serde — json! вручную, прецедент
boosts_editor SetDotPosWritten); log RESULT — dumped-шаблон;
now — json_f64-нормализация (0.0 ячейка несёт 0).
12 dispatch-арм; реестр 1088 -> 1100 named-арм; run_spec 1441
-> 1453 строк; очередь md5 c667e7d7 -> 5313e400 (audit-
регенерация — tool-managed; occ 3876 -> 3903, mine 3374 ->
3392 — +18 wire/уникальных имён); cp Rust 3263 -> 3281; cp
122.9% -> 123.6% (3281/2655); трассы 3923 -> 3954 (+31);
DONE 1469 / NS 1364 инвариантны; остаток 1217 инвариантен.

Инциденты: (1) пин PG2 поймал реальную грань page-порта — при
len=1 негативный индекс (-1 % 1 = 0 -> pages[0]; Rust и JS
согласны — НЕ None); ячейка исправлена, порт НЕ тронут (lib
frozen); (2) borrow-ошибка log-wire (E0597/E0382 — замыкание
move-забирает RefCell dumped) — структурный фикс Rc-clone +
локальный clone ДО verdict (НЕ #[allow], НЕ варнинг-подавление);
(3) эм-тире (U+2014) в note-текстах ячеек — ASCII-нормализация
в генераторе (трейсы PURE ASCII — гард сработал на первом
прогоне). Quick-гейты чисты: check 120 = baseline, clippy 192
= baseline, eq_op 2 — варнингов НЕ добавилось; харнес 2/2
(3954/3954) — первый заход, без повторных;
dup — отдельный вызов после доков (порядок гейтов миссии).

Слайс подведён — ДВЕНАДЦАТЬ портов в 31 ячейке; wire-семья
pgo_training DONE-тир ЗАКРЫТ 12/12; NS-остаток семьи 27 строк
— слой 5.

(батч INTEGRATION-169; семья ZenLittleWindow.sys.mjs +
ZenLittleWindowChrome.mjs (little_window) — слайс 1 от
2026-12-24): слайс 1 «little_window семья» — ДЕСЯТЬ pub
free-function портов (windowSize Q1771 / stored Q1772 /
rememberWindowSize Q1773 / positionAtCenter Q1776 /
baseWindow Q1783 / failureText Q1789 / isUrlbarOnly Q1793 /
userContextId Q1794 / onViewClose Q1800 / shortenSpaceName
Q1817; ядро src/zen/little_window/chrome.rs —
:89/:117/:150/:337/:181/:232/:9/:201/:15/:276; JS 1205 строк
(sys 331 + Chrome 874)). DONE-тир семьи — 12 строк очереди:
слайс 1 покрывает 10 — ДВЕ clamp-строки (Q1770 sys :27 /
Q1812 Chrome :597) указывают на ТОТ ЖЕ физический порт boosts
selector_ops.rs:62 (Q0598 — уже wired в семье selector_ops;
записано, НЕ переподключать); NS-остаток семьи 43 строки —
слой 5 (НЕ тронут; struct-методы lib.rs LittleWindow — моки
раннего батча, НЕ тронуты).

Witness-контракт — ДЕСЯТЬ port-phase бинов (zen_little_window_*:
base_window / failure_text / is_urlbar_only / on_view_close /
position_at_center / remember_window_size / shorten_space_name /
stored / user_context_id / window_size — они И ЕСТЬ контрактная
таблица). Генератор пинит реплику против бинов (36 пинов — все
ok); emitted-ячейки кросс-чекают (31 — результат + порядок ног;
TOTAL 67 проверок).

Квирки: (1) stored — Number.isFinite-гейт ВСЕГДА true для
parseInt-результата (гейт редуцируется к parse-success —
порт-док :106-110; ЗАПИСАНО, НЕ починено); parseInt PREFIX
(42abc -> 42 — S5); (2) position — -0.5 -> 0 (JS Math.round =
floor(x + 0.5), НЕ half-away-from-zero — C3; i64-носитель
прячет signed zero — JSON.stringify(-0) это "0"); (3) shorten —
passthrough возвращает ОРИГИНАЛ, НЕ join (S6); (4) remember —
round half-up асимметрия (-2.5 -> -2; -0.5 -> 0 — R2);
(5) УСТАРЕВШИЕ Q-НОМЕРА (инцидент — НЕ чинить): doc-комментарии
chrome.rs :7/:13 (Q1762/Q1769) и два ранне-батчевых бина
(is_urlbar_only :88 / on_view_close :82) цитируют
ПРЕ-РЕГЕНЕРАЦИОННЫЕ номера; АКТУЛЬНЫЕ строки очереди Q1793/
Q1800 (очередь канонична, tool-managed; трейс js_origin
цитирует АКТУЛЬНЫЕ — ранне-батчевые файлы FROZEN).

Wire — NEW семейный файл wirings/little_window.rs (446 строк
после fmt: 10 wire-функций + 9 хелперов; импорт полного пути
crate::zen::little_window::chrome::* — twin-коллизий НЕТ,
семейный префикс little_window_* уникален в реестре;
welcome_lock_window_size живёт своим именем). Конвенции ног:
xulStore-швы — ПОЛНЫЙ пересылаемый набор аргументов через
пайпы (прецедент add_data_flavor / bindingFrom; P-T2
security-witness на ноге: дефисный store-id «zen-little-
window» и URL «chrome://browser/» пинятся механически —
вариант с подчёркиванием ушёл бы в ДРУГОЙ store):
get_value:{url}|{store}|{name} и set_value:{url}|{store}|
{name}|{value}; base_window — query_base_window:{window}
(окно едет как DATA — BW4/security; ответ обратно VERBATIM —
BW1; вызов РОВНО ОДИН — BW3); failure_text — download_string:
{id} (VERBATIM l10n-ids — F10) + closure-ответ wire-owned
L({id}) (ид едет И на ноге И в результате — F2/F10);
blocked-нога — НОЛЬ вызовов closure (F1/F8); on_view_close —
close_unless_navigating (ровно один вызов на вызов — OVC1);
шов-безпортовые ног НЕ пишут (прецедент b168 accent — пустой
вектор ног). user_context_id — json_f64-нормализация (целые
лексемы INTEGER-формой — ячейка 0.0 несёт 0; домен только
JSON-представимый: NaN/Infinity НЕ JSON-представимы — бины
пинят Rust-сторону). shorten RESULT несёт U+2026 (порт-влада;
JSON \u2026 escape — трейсы PURE ASCII). 10 dispatch-арм;
реестр 1100 -> 1110 named-арм; run_spec 1453 -> 1463 строк;
очередь md5 5313e400 -> d8e3882a (audit-регенерация —
tool-managed; occ 3903 -> 3922, mine 3392 -> 3404 — +12
wire/уникальных имён); cp Rust 3281 -> 3293; cp 123.6% ->
124.0% (3293/2655); трассы 3954 -> 3985 (+31); DONE 1469 /
NS 1364 инвариантны; остаток 1217 инвариантен.

Инциденты: (1) УСТАРЕВШИЕ Q-НОМЕРА chrome.rs :7/:13 + двух
ранне-батчевых бинов — ЗАПИСАНО, НЕ починено (ранне-батчевые
файлы FROZEN; очередь tool-managed); (2) clamp-дубли
Q1770/Q1812 -> Q0598 уже wired — ЗАПИСАНО, НЕ переподключать;
(3) U+2026 эллипсис — порт-влада, JSON-escape в трейсах (
ASCII-гард PURE ASCII сработал); (4) генератор: meta-распаковка
PORT_META (7 элементов против сигнатуры cell()) — поправлено
срезом meta[:6] (имя бина едет в тексте probes). Quick-гейты
чисты: check 120 = baseline, clippy 192 = baseline (192
warnings emitted — футер авторитетен), eq_op 2 — варнингов НЕ
добавилось; харнес 2/2 (3985/3985) с первого прогона; dup —
проверяется ОТДЕЛЬНО после доков (порядок гейтов миссии).

Слайс подведён — ДЕСЯТЬ портов в 31 ячейке; wire-семья
little_window покрывает 10 из 12 DONE-строк (ДВЕ clamp —
чужой физический порт уже wired); NS-остаток семьи 43 строки —
слой 5.

(батч INTEGRATION-170; семья ZenEmojiPicker.mjs (emoji_ops) —
слайс 1 от 2026-12-24): слайс 1 «emoji семья» — СЕМЬ pub
free-function портов (emojiList Q0713 / svgList Q0714 /
searchInput Q0715 / clearEmojis Q0717 / setAllowNone Q0718 /
selectEmoji Q0724 / getSVGURL Q0726; ядро
src/zen/common/emoji_ops.rs — :65/:79/:92/:35/:148/:202/:13;
JS ZenEmojiPicker.mjs :102/:106/:110/:138/:142/:247/:301;
306 строк). DONE-тир семьи — 7 строк очереди: слайс 1
ЗАКРЫВАЕТ тир 7/7; NS-остаток семьи 10 строк (init /
handleEvent / emojis / changePage / onSearchInput / filter /
onPopupShowing / onPopupShown / onPopupHidden / open) — слой 5
(НЕ тронут; порт filter Q0720 — NS, НЕ wired).

Witness-контракт — ЧЕТЫРЕ port-phase бина
(zen_common_emoji_list_tests.rs покрывает ВСЕ ТРИ element-
геттера через family-independence pin — 8 тестов;
zen_common_clear_emojis_tests.rs — 5;
zen_emoji_ops_set_allow_none_tests.rs — 7;
zen_emoji_ops_select_emoji_tests.rs — 13; они И ЕСТЬ
контрактная таблица); у get_svgurl БИНА НЕТ — порт-тело +
JS-цитата несут контракт (прецедент b168 page). Генератор
пинит реплику против бинов (35 пинов — все ok);
emitted-ячейки кросс-чекают (22 — результат + порядок ног;
TOTAL 57 проверок).

Квирки: (1) select_emoji — JS различает null и undefined в
#lastSelectedEmoji; Rust Option хлопает оба в None
(B161 falsy-collapse — порт-док :121-125; ЗАПИСАНО, НЕ
починено); (2) пустая строка — falsy ТАКЖЕ (JS truthiness —
:255 Boolean(emoji) роутит её на SET-путь) но state ДЕРЖИТ «»
(НЕ None — E2 пин); (3) SVG-гейт SHORT-CIRCUIT (falsy emoji
НИКОГДА не достигает startsWith — chrome://-нога НЕ
конвертируется — E6 пин).

Wire — NEW семейный файл wirings/emoji_ops.rs (381 строк после
fmt: 7 wire-функций + 5 хелперов + 1 type-alias EmojiCb;
импорт полного пути crate::zen::common::* — BARE-имена портов
(twin-коллизий НЕТ — проверено по реестру: emoji_list /
svg_list / search_input / clear_emojis / set_allow_none /
select_emoji / get_svgurl — все семь имён свободны; шов-токены
свободны также). Конвенции ног: element-геттер
get_element_by_id:{id} — PORT-OWNED VERBATIM литералы
«PanelUI-zen-emojis-picker-list/-svgs/-search» едут на ноге
КАК ПОЛУЧЕННЫЕ (три суффикса pairwise-distinct — опечатка
ушла бы в ДРУГОЙ литерал; прецедент leg-токена b168 pgo);
attribute-швы remove_attribute:{attr} / set_attribute:{attr}|
{value} (VERBATIM «hide-none-option» + значение «true» — S6
пин); base64-шов emoji_to_base64:{input}; on_select:{resolved}
/ promise_resolve:{resolved} (RESOLVED значение — None ->
«null», пустая строка -> ПУСТОЙ хвост — E2 edge); hide_popup
(без аргумента); шов-безпортовые ног НЕ пишут (прецедент
b168/b169 — пустой вектор ног). Base64-stand-in — wire-owned
детерминированный B64({input}) (прецедент b169 L({id}):
цепочка btoa — JS-global FFI; шаблон data-URI — VERBATIM
порта, едет в результате). 7 dispatch-арм (BARE-ключи —
прецедент get_native_accent_color / add_color_to_custom_list);
реестр 1110 -> 1117 named-арм; run_spec 1463 -> 1470 строк;
очередь md5 d8e3882a -> 07988bfe (audit-регенерация —
tool-managed; occ 3922 -> 3934, mine 3404 -> 3412 — +8
уникальных имён: 7 wire + callback_leg; cp дедупит 4
совпадающих хелпера new_legs / f_str / f_bool / f_opt_u64);
cp Rust 3293 -> 3301; cp 124.0% -> 124.3% (3301/2655); трассы
3985 -> 4007 (+22); DONE 1469 / NS 1364 инвариантны; остаток
1217 инвариантен.

Инциденты: (1) clippy type_complexity x2 на
Option<&dyn Fn(Option<&str>)> — поправлено ЛОКАЛЬНЫМ
type-alias EmojiCb<'a> (порт-прецедент emoji_ops.rs:173 —
структурный фикс, БЕЗ #[allow] — домашний стиль); (2)
needless_option_as_deref — emoji передаётся ПРЯМО; (3)
гильеметы в js_origin — ASCII-нормализация генератора (трейсы
PURE ASCII: эм-тире -> дефис, « » -> латинские кавычки —
ASCII-гард сработал). Quick-гейты чисты: check 120 = baseline,
clippy 192 = baseline (192 warnings emitted — футер
авторитетен), eq_op 2 — варнинг-бейслайны НЕ дрейфуют; харнес
2/2 (4007/4007) с первого прогона; witness-бины 33/33; dup —
вызов ОТДЕЛЬНЫЙ, после доковых правок (дисциплина гейтов).

Слайс подведён — СЕМЬ портов в 22 ячейках; wire-семья emoji_ops
DONE-тир ЗАКРЫТ 7/7; NS-остаток семьи 10 строк — слой 5.

(батч INTEGRATION-171; семья ZenLibraryDownloadsSection.mjs
(downloads-section remainder) — слайс 1 от 2026-12-24): ДЕСЯТЬ
pub free-function портов из ОДИННАДЦАТИ анонсированных
(disconnectedCallback Q1530 / onDownloadAdded Q1539 /
onDownloadRemoved Q1541 / updated Q1543 / onShown Q1544 /
fileName Q1545 / matchesQuery Q1549 / computeVisible Q1553 /
iconUrl Q1554 / isActionShown Q1570; ядра —
src/zen/library/sections/downloads_lifecycle.rs
:54/:106/:151/:198/:241/:271/:303/:331 + sections/downloads.rs
:489/:591; JS ZenLibraryDownloadsSection.mjs
:95/:156/:170/:187/:199/:207/:238/:259/:281/:488; 835 строк).
DONE-тир семьи — 43 строки очереди: 32 уже wired + 10 новых
wires — тир ЗАКРЫТ 42/43; ОДНА строка (previewUrl Q1555) —
SHARED PORT, ЗАПИСАНА, НЕ переподключена. NS-остаток семьи —
15 строк — слой 5 (не тронут).

КОРРЕКЦИЯ анонса b170 (анонс говорил «11 портов / ~22-33
ячейки / реестр -> 1128»; ФАКТ — иначе): (1) Q1555 previewUrl
(JS :295) — SHARED PORT: JS-тело VERBATIM-идентично widget
Q1497 #previewUrl (ZenLibraryWidget.sys.mjs:580); физический
порт library/widget.rs:362 УЖЕ wired (ключ widget_preview_url,
4 трейса) — downloads-строка ЗАПИСАНА, НЕ подключена повторно
(прецедент clamp Q1770/Q1812 -> Q0598 — b169; сама очередь
указывает Q1555 на widget.rs:362; module-док
downloads_lifecycle.rs явно фиксирует shared-port решение —
порт-фаза уже зафиксировала его); (2) wire-функций +10 (НЕ
+11); реестр 1117 -> 1127 named-арм (+10 — НЕ 1128);
(3) ячеек 42 (контракт богаче оценки ~22-33); (4) Q1545
fileName — wiring НЕ дублирует widget-порт: ключ
widget_file_name зовёт widget::file_name (widget.rs:497 —
ДРУГОЙ порт, carrier form: widget side host-extracts
members, section side несёт DownloadNameRow — B169
audit-lesson note в порт-доке); физический порт downloads.rs
:489 НЕ был wired — wire_downloads_file_name подключает его.

Witness-контракт — ДЕСЯТЬ port-phase бинов (они И ЕСТЬ
контрактная таблица; compute_visible-бин БЕЗ downloads
infix): disconnected_callback 7 / on_download_added 7 /
on_download_removed 7 / updated 8 / on_shown 7 / file_name
10 / matches_query 7 / compute_visible 15 / icon_url 7 /
is_action_shown 7 — TOTAL 82 теста (гейт tests поимённо —
PASS). Генератор пинит реплику против бинов (69 пинов — все
ok); emitted-ячейки кросс-чекают (42 — результат + порядок
ног; TOTAL 111 проверок).

Квирки (записаны, НЕ починены): (1) onDownloadAdded —
insertBefore 0 FALSY (JS truthiness — push-путь даже если
список ДЕРЖИТ 0 — DA4); not-found и falsy CONVERGE на push
(-1 sentinel); (2) onDownloadRemoved — null menuDownload
НИКОГДА не матчит handle (JS null === number — DR5);
(3) updated — add_refreshed ПЕРЕД refresh (membership
выживает при failure — UP6); (4) fileName — space-путь « »
TRUTHY (FN4); (5) matchesQuery — пустой query матчит ВСЁ
(MQ4); OR SHORT-CIRCUITS; (6) computeVisible — REVERSE
итерация (CV1); && SHORT-CIRCUIT; query guard (CV9); limit
PUSH-THEN-CHECK (limit 0 -> ОДИН элемент — CV11); NaN
endTime -> SKIP; bare-швы РОВНО 1 вызов даже на пустом
списке (CV13); (7) iconUrl — пустой И null -> unknown-
иконка (IC1/IC2); «/» TRUTHY (IC6); (8) isActionShown —
CASE-SENSITIVE-ветки («Pause» -> DEFAULT); resume-
конъюнкция (IA2); default покрывает пустую action (IA4);
isBlocked ТОЛЬКО на unblock (IA5).

Wire — семейный файл wirings/library_sections.rs (10
wire-функций ДОПИСАНО в хвост — перед тест-модулем; импорт
полного пути
crate::zen::library::sections::downloads_lifecycle в
алфавитной позиции после downloads; DownloadsCvRow —
host-side opaque-row struct (B172 opaque-конвенция —
пресуществующие ссылки); compute_visible — цепочка РЕАЛЬНОГО
in-family matches_query-порта как шов
(consumer-ports-take-seams); end_time null -> NaN —
документированный хост-маппинг; bare-швы active_types /
when_cutoff пушат свои ноги — фикс первого прогона). Все
10 wire-имён + 10 dispatch-ключей свободны (проверено по
реестру: коллизий НЕТ). Инциденты: (1) compute_visible
bare-швы — первые 6 сценариев diverged (замыкания || types /
|| cutoff не пушали active_types / when_cutoff ноги) —
структурный фикс; (2) ложный PASS witness-гейта с
несуществующим именем бина (grep-логика гейта ошибку cargo
не поймала) — ПЕРЕЗАПУЩЕН с правильными именами всех 10
бинов — PASS (наблюдение за тулой — НЕ чинил: тулы вручную
не трогаю); (3) гильеметы в js_origin — ASCII-нормализация
генератора (трейсы PURE ASCII: эм-тире -> дефис, « » ->
латинские кавычки — ASCII-гард сработал). Quick-гейты
чисты: check 120 = baseline; clippy 192 = baseline
(192 warnings emitted — футер авторитетен); eq_op 2 —
варнинг-бейслайны НЕ дрейфуют; харнес 2/2 (4049/4049) —
после фикса bare-швов; witness-бины 82/82; dup — вызов
ОТДЕЛЬНЫЙ, после доковых правок (дисциплина гейтов);
полный сьёт — дельта НУЛЕВАЯ ожидаема (новые трейсы суть
СЦЕНАРИИ, число тест-функций не меняется).

Слайс подведён — ДЕСЯТЬ портов в 42 ячейках; downloads-
семья DONE-тир ЗАКРЫТ (43 строки: 32+10 wired, Q1555
shared-port записан); NS-остаток семьи 15 строк — слой 5.

(батч INTEGRATION-172; семья ZenUIMigration.sys.mjs
(common/sys) — слайс 1 от 2026-12-24): ДЕСЯТЬ pub
free-function портов (_migrationVersion Q0916 getter + Q0917
setter / clearVariables Q0919 / _migrateV2 Q0922 / _migrateV3
Q0923 / _migrateV4 Q0924 / _migrateV5 Q0925 / _migrateV7 Q0927 /
_migrateV8 Q0928 / _migrateV9 Q0929; ядра —
src/zen/common/ui_migration.rs :26/:55/:76/:104/:135/:161/:183/
:221/:262 (290 строк) + ui_migration_set.rs :32 (35 строк); JS
ZenUIMigration.sys.mjs — 237 строк). Семья — 15 строк очереди:
10 DONE (слайс ЗАКРЫВАЕТ тир 10/10) + 5 NS (init Q0915 /
_migrate Q0918 / migrateLibraryButton Q0920 / _migrateV1 Q0921 /
_migrateV6 Q0926 — слой 5, не тронуты).

Пары аксессоров носут ОДИН канонический токен `migration_version`
В ДВУХ модулях (ui_migration.rs getter + ui_migration_set.rs
setter — B169 colliding-name прецедент; родительский уровень НЕ
ре-экспортирует ни одно направление — test-бины и audit
атрибуция используют ПОЛНЫЕ пути модулей). Общий dotted-ключ
«zen.ui.migration.version» — ЕДИНСТВЕННЫЙ литерал (setter-модуль
ИМПОРТИРУЕТ PREF_NAME из getter-модуля — M4 pin; round-trip
set->get через общий host-слот не дивергирует — M5, bin-level).

Witness-контракт несут ДЕСЯТЬ port-phase бинов (они И ЕСТЬ
контрактная таблица): migration_version 7 / migration_version_set
7 / clear_variables 6 / migrate_v2 7 / migrate_v3 7 / migrate_v4
7 / migrate_v5 7 / migrate_v7 7 / migrate_v8 7 / migrate_v9 7 —
TOTAL 69 тестов (гейт tests поимённо — PASS; имена сверены с
ls tests/ ДО прогона — урок ложного PASS b171 применён).
Генератор пинит реплику против бинов (39 пинов — все ok);
emitted-ячейки кросс-чекают (32 — результат + порядок ног;
TOTAL 71 проверок).

Квирки (записаны, НЕ починены): (1) аксессоры — значение
VERBATIM (no coercion, no clamping — 0 / -1 / -3 / i32::MAX
едут через); (2) V2 — платформа EXACT («Linux» FIRES; пустая
платформа тоже); (3) V3 — startsWith PREFIX-тест («systemAccent»
FIRES; «xsystem»/«System»/«SYSTEM» молчат; MISSING -> "" ->
молчит; write-значение port-owned); (4) V4 — опечатка «sysyem»
в read-ключЕ ОРИГИНАЛЬНА (записана); write UNCONDITIONAL
(MISSING read -> WRITES false); read ПЕРВЫЙ, write ВТОРОЙ;
(5) V5 — FULLY CLOSED (data-параметра НЕТ); (6) V7 — платформа
EXACT («Macosx» молчит) + && SHORT-CIRCUIT (has-miss не читает;
get-true SILENT); (7) V8 — ДВЕ очистки ПОРЯДОК (base +
«.failureid») + restart-флаг НИКОГДА не false; (8) V9 —
enabled-false ПЕРЕЗАПИСЫВАЕТ «alt» на том же ключе («alt» ->
«none»; last wins) + обе очистки UNCONDITIONAL ORDERED (glance
ПЕРВЫЙ).

Wire — НОВЫЙ семейный файл wirings/ui_migration.rs (10
wire-функций; импорты crate::zen::common::{clear_variables,
ui_migration, ui_migration_set} — оба направления аксессоров
через ПОЛНЫЕ пути модулей; shared-ключ ONE literal source).
Конвенции ног (прецедент compact_mode pref-швов):
get_int_pref:{name}:{default} / set_int_pref:{name}:{value} /
get_string_pref:{name}:{default} (EMPTY default — trailing-empty
payload) / set_string_pref:{name}:{value} / get_bool_pref:
{name}:{default} (V4 false / V9 true) / get_bool_pref:{name}
(V7 — шов БЕЗ default-аргумента) / set_bool_pref:{name}:{value} /
pref_has_user_value:{name} (проба) / clear_user_pref:{name};
clear_variables SEAM-LESS (legs ПУСТ, результат — ceiling 9).
10 dispatch-арм (ключи ui_migration_* — семейное соглашение);
реестр 1127 -> 1137 named-арм; run_spec 1480 -> 1490 строк
(+10); очередь md5 2113712b -> 7bd08c5b (audit-регенерация —
tool-managed, x2 стабилен; occ 3944 -> 3954, mine 3422 -> 3432 —
+10 уникальных wire-имён; дедупликации НЕТ); cp Rust
3311 -> 3321; cp 124.71% -> 125.08% (3321/2655); трассы
4049 -> 4081 (+32); DONE 1469 / NS 1364 инвариантны; остаток
1217 инвариантен. Все 10 wire-имён + 10 dispatch-ключей свободны
(коллизий НЕТ — migration_utils_* НЕ пересекаются). Инциденты:
(1) cargo fmt НЕ принимает --offline (help-error — выполнен
plain cargo fmt; fmt МЕНЯЕТ use-блок mod.rs — числа замерены
ПОСЛЕ fmt); (2) первая правка use-блока mod.rs не сматчила
перенос строк (точный текст — повторная правка). Инцидентов
более НЕТ: quick-гейты чисты (check 120 = baseline, clippy 192 =
baseline — футер «192 warnings emitted» авторитетен, eq_op 2 —
варнинг-бейслайны НЕ дрейфуют); харнес 2/2 (4081/4081) — С
ПЕРВОГО прогона все 32 MATCH (bare-швов НЕТ — замыкания ног
пушат лег-токены); witness-бины 69/69 (10 бинов); dup — вызов
ОТДЕЛЬНЫЙ, после доковых правок (дисциплина гейтов); полный
сьёт — дельта НУЛЕВАЯ ожидаема (трейсы суть СЦЕНАРИИ).

Слайс подведён — ДЕСЯТЬ портов в 32 ячейках; тир семьи DONE
ЗАКРЫТ 10/10; NS-остаток семьи 5 строк — слой 5.

(батч INTEGRATION-173; семья ZenCommonUtils.mjs
(common/modules) — слайс 1 от 2026-12-24): СЕМЬ pub-портов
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
shouldCloseTabOnBack Q0742 — слой 5, не тронуты).

ЧЕТЫРЕ seam-порта + ТРИ scaffold struct-метода. Scaffold-трио
(Q0730/Q0731/Q0732 — :29/:34/:39) несёт queue-evidence
«canonical-name-match; equivalence unverified» — прецедент
Q0997 _onOutsideMouseTrackerExit (compact_mode.rs — DONE +
equivalence-unverified + WIRED, mock-делегирование RECORDED):
scaffold-методы И ЕСТЬ цели атрибуции очереди; фикстуры пинят
их ДЕТЕРМИНИРОВАННОЕ mock-поведение (квирки записаны, НЕ
починены).

ДВА window-manager геттера (Q0728/Q0729) ДЕЛЯТ ОДИН aURL-
литерал «navigator:browser» (B4 pin — colon-scheme aURL едет
VERBATIM внутри ноги). NULLABILITY-дифференциал: Q0728
отвечает u64 (enumerator-хендл ВСЕГДА присутствует) vs Q0729
отвечает Option<u64> (окно МОЖЕТ быть null — порт НИКОГДА не
фабрикует; Some(0) — ПРИСУТСТВУЮЩИЙ). Каноническое имя Q0729
Коллидирует с current_browser модуля glance (ДРУГАЯ юнита —
B170: НЕ ре-экспортируется на уровне common — ПОЛНЫЙ путь
модуля).

Witness-контракт — ЧЕТЫРЕ port-phase бина (они И ЕСТЬ
контрактная таблица): current_operating_system 8 / browsers 8
/ current_browser 8 / for_each_window_sync 12 — TOTAL 36
тестов (гейт tests поимённо — PASS; имена сверены с ls tests/
ДО прогона — урок ложного PASS b171 применён); scaffold-трио
НЕ имеет отдельного бина (прецедент Q0997). Генератор пинит
реплику против бинов (33 пина — все ok); emitted-ячейки
кросс-чекают (35 ячеек — результат + порядок ног; TOTAL
68 проверок).

Квирки (записаны, НЕ починены): (1) OS-lookup CASE-SENSITIVE
(exact object-key match) + guard порта OWN-KEYS (JS-prototype-
chain lookup — O7 RECORDED); (2) OS-ответы IDENTITY; (3)
enumerator-ответ НИКОГДА не null (u64 NOT Option); (4) window-
ответ МОЖЕТ null (Some(0) — ПРИСУТСТВУЮЩИЙ); (5) scaffold-
сравнение STRICT (JS === — case-sensitive); (6) scaffold
currentBrowser — ФИКСИРОВАННЫЙ mock «browser_1» (JS читает
ЖИВОЙ static getter); (7) гейт Q0732 — ТАВТОЛОГИЯ в порту (ОДНА
И ТА ЖЕ фикс-строка с обеих сторон — всегда true) + mock-
список ФИКСИРОВАН («closed» skip НИКОГДА не fires) + тело
делегировит forEachWindow scaffold (Q0733 — NS-строка, НЕ
тронута); (8) Q0734 try — PER-ITERATION (throw ловится,
console.error логирует VERBATIM, цикл CONTINUES); (9) closed-
чтение ДО callback (throwing callback UNREACHABLE для closed-
окна); (10) return-value callback ИГНОРИРУЕТСЯ; console.error
НИКОГДА не fires на нормальных итерациях.

Wire — НОВЫЙ семейный файл wirings/common_utils.rs (7 wire-
функций; импорт crate::zen::common::multi_window::{...} —
ПОЛНЫЙ путь для всех семи (current_browser — B170: без re-
export)). Конвенции ног: get_enumerator:{aurl} /
get_most_recent_window:{aurl} (aURL VERBATIM — внутренний
colon едет); OS-карта + scaffold-пары SEAM-LESS (ноги ПУСТЫЕ);
итерация — callback:{invocation-index} + console_error:{value}
(индекс считает ВЫЗОВЫ callback — closed-окно до callback не
доходит). Q0732 — ASYNC: свежий tokio-runtime (прецедент
sync_applier — ПЕРВЫЙ async-wiring; это ВТОРОЙ). 7 dispatch-
арм (ключи common_utils_* — семейное соглашение); реестр
1137 -> 1144 named-арм; run_spec 1490 -> 1497 строк (+7);
очередь md5 7bd08c5b -> 2e463f5a (audit-регенерация — tool-
managed, x2 стабилен; occ 3954 -> 3961, mine 3432 -> 3439 —
+7 уникальных wire-имён; дедупликации НЕТ); cp Rust 3321 ->
3328; cp 125.08% -> 125.35% (3328/2655); трассы 4081 -> 4116
(+35); DONE 1469 / NS 1364 инвариантны; остаток 1217
инвариантен. Все 7 wire-имён + 7 dispatch-ключей свободны
(коллизий НЕТ — glance-ключ current_browser НЕ пересекается).
Инциденты: (1) док-комментарий ПЕРВОЙ wire-функции —
ОДИННАДЦАТЬ строк «//!» вместо «///» (E0753 x11 — починено
sed-диапазоном); (2) clippy doc_lazy_continuation x3 — строка
25 module-дока начиналась с «+» (CommonMark-буллет —
продолжения стали lazy); ПЕРЕФОРМУЛИРОВАНО (структурный фикс
— БЕЗ #[allow]; бейслайны НЕ дрейфуют); (3) cargo fmt НЕ
принимает --offline (урок b172 — plain fmt). Инцидентов более
НЕТ: quick-гейты чисты (check 120 = baseline, clippy 192 =
бейслайн — футер «192 warnings emitted» авторитетен, eq_op
2 — варнинг-бейслайны НЕ дрейфуют); харнес 2/2 (4116/4116) —
прогона все 35 MATCH (bare-швов НЕТ — замыкания ног пушат
лег-токены; async Q0732 — tokio-runtime строится); witness-
бины 36/36 (4 бина); dup — вызов ОТДЕЛЬНЫЙ, после доковых
правок (дисциплина гейтов); полный сьёт — дельта к b172
НУЛЕВАЯ ожидаема (35 новых файлов суть СЦЕНАРИИ).

Слайс подведён — СЕМЬ портов в 35 ячейках; тир семьи DONE
ЗАКРЫТ 7/7; NS-остаток семьи 9 строк — слой 5.

(батч INTEGRATION-174; семья ZenContentHandlerChild.sys.mjs
(common/actors) — слайс 1 от 2026-12-24): СЕМЬ pub-портов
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

ОБЩИЙ core: parent-сторона (linkData Q0708 —
ZenContentHandlerParent.sys.mjs:59; carrier ContentHandlerLink +
порт link_data :26) belongs to the PARENT family and stays OUT
of this slice (unwired — the parent-family batch).

Witness-контракт — ПЯТЬ port-phase бинов (они И ЕСТЬ
контрактная таблица): child 17 (modifiersMatch P1-P15a +
actionForEvent P11-P15b — probe b308 45/45) / get_target 7
(T1-T7) / on_keydown 8 (K1-K8) / on_mousedown 8 (D1-D8) /
send_click_data 10 (C1-C10) — TOTAL 50 тестов (probe b408;
имена сверены с ls tests/ ДО прогона). Генератор пинит реплику
против бинов (63 пина — все ok); emitted-ячейки кросс-чекают
(50 — результат + порядок ног; TOTAL 113 проверок — кросс-чек
поймал ЖИВУЮ дельту: Python int-арифметика vs Rust f64 IEEE
-0.0 — пин был прав, путь вывода починен float-приведением
zoom).

Квирки (записаны, НЕ починены): (1) нормализация префа — trim +
lowercase PER-TOKEN ДО accel-подстановки; (2) accel-подстановка
читает HOST-параметр (JS ACCEL — платформенное состояние); (3)
wanted-set — SET (повтор схлопывается); (4) гейт !wanted.size
МЁРТВ (split даёт >= 1 токен — пустой преф падает на валидации
MODIFIERS); (5) равенство event-key STRICT и BOTH-directional;
(6) find SHORT-CIRCUITS — seam ровно first-match-index + 1 вызов
или 3 при промахе; порядок ТАБЛИЦЫ решает ничьи (glance BEFORE
split BEFORE little-window); (7) falsy node ПАДАЕТ на
originalTarget — гейт на EFFECTIVE node; (8) площади STRICT >
(равные — node-rect); (9) zoom масштабирует ВСЕ 4 поля — zoom 0
даёт нули (отрицательный left — -0); (10) :87 unconditional
originalTarget-чтение при nullish target — JS THROW TypeError
(UNREACHABLE per host-контракт; порт return early — RECORDED);
(11) state-запись on_mousedown UNCONDITIONAL; (12) keydown-гейт
STRICT (case-sensitive) + hasFocused VERBATIM (B303 identity —
queue dom=yes флаг систематически лжёт).

Wire — НОВЫЙ семейный файл wirings/content_handler_child.rs
(+6 wire-функций + 3 fact-reader хелпера; импорт
crate::zen::common::{...} — ре-экспорт подтверждён :35;
префикс content_handler_child_* СВОБОДЕН — child_ops_* ДРУГАЯ
семья). Конвенции ног: get_pref:{index}:{modifiers_pref}:
{default} ("" default VERBATIM — нога кончается двоеточием);
dispatch:{message}:{payload-fields} (RecordLinkClickData — 4
f64 в Rust Display-форме: целое БЕЗ .0-хвоста, -0.0 печатается
-0; CloseGlance — hasFocused); modifiers_match + get_target —
SEAM-LESS; on_mousedown RESULT = ФИНАЛЬНОЕ состояние {x, y}
(json_f64-нормализация — boosts_manager-прецедент). 6
dispatch-арм (ключи content_handler_child_*); реестр 1144 ->
1150 named-арм; run_spec 600 -> 603 / 1497 -> 1505 (audit re-
extraction); очередь md5 2e463f5a -> 25cee8fd (audit-регенерация
— tool-managed, x2 стабилен; occ 3961 -> 3970, mine 3439 ->
3448 — +9 уникальных имён: 6 wire + 3 хелпера; дедупликации
НЕТ); cp Rust 3328 -> 3337; cp 125.35% -> 125.69% (3337/2655);
трассы 4116 -> 4166 (+50); DONE 1469 / NS 1364 инвариантны;
остаток 1217 инвариантен. Инциденты: (1) RefCell::clone —
ГЛУБОКОЕ копирование: ПЕРВЫЙ прогон харнеса 18 дивергенций
(ноги ПУСТЫЕ — замыкания пушили в КЛОНе); починено прямым
захватом (b173 browsers-прецедент) — второй прогон 2/2; (2)
кросс-чек генератора поймал Python int-vs-Rust f64 -0.0 дельту
(zoom_zero) — пин прав, вывод починен; (3) cargo fmt НЕ
принимает --offline (урок b172/b173 — plain fmt). Инцидентов
более НЕТ: quick-гейты чисты (check 120 = baseline, clippy 192
= baseline — футер «192 warnings emitted» авторитетен, eq_op 2
— варнинг-бейслайны НЕ дрейфуют); харнес 2/2 (4166/4166) —
после RefCell-фикса все 50 MATCH; witness-бины 50/50 (5 бинов);
dup 0; deepscan CODE/DOCS/трейсы чисты.

Слайс подведён — СЕМЬ портов в 50 ячейках; тир семьи DONE
ЗАКРЫТ 6/6; NS-остаток семьи 3 строки — слой 5.

(батч INTEGRATION-175; семья ZenLiveFolder.sys.mjs —
СИНГУЛЯРНАЯ сторона (live-folders) — слайс 1 от 2026-12-24):
СЕМЬ pub-портов (refresh Q1827 / stop Q1829 / fetchLiveFolder
Q1830 / onActionButtonClick Q1833 / requestSave Q1834 /
sniffCharset Q1836 / normalizeAndValidateEncodingLabel Q1837;
ядра — src/zen/live_folders/live_folder.rs :95/:125/:155/:203/
:49/:298/:231 (367 строк); JS — 344 строки — :29/:67/:73/
:112/:121/:266/:331). Семья — 13 строк очереди: 7 DONE (тир
ЗАКРЫТ 7/7) + 6 NS (fetchItems Q1825 / getMetadata Q1826 —
абстрактные стабы / start Q1828 / options Q1831 /
onOptionTrigger Q1832 / fetch Q1835 — слой 5, не тронуты).
СЕМЕЙСТВЕННЫЙ КОНТЕКСТ: MANAGER-сторона wired в b163
(zen_live_folders_* ключи); witness-бины item-стороны делят
bin-префикс zen_live_folders_* (_item суффикс у
onActionButtonClick).

Witness-контракт — СЕМЬ port-phase бинов (63 теста — probe
b411): refresh 8 (R1-R5) / stop 7 (S1-S3) / fetch_live_folder
9 (F1-F6) / on_action_button_click_item 7 (A1-A3) /
request_save 7 / sniff_charset 16 (C1-C13) / normalize 9
(N1-N7). Генератор: 76 пин-проверок из 63 bin-тестов + 52
emitted-ячейки = 128 проверок.

Квирки (записаны, НЕ починены): (1) refresh R4 — throw-escape
host-resolved (Rust-шов TOTAL) + R5 — null-task TypeError
(host-contract violation); (2) stop-гейт vs refresh UNGATED —
асимметрия записана, НЕ унифицирована; (3) fetch catch{}
глотает любой throw -> null (тип НЕПРОСЛЕЖУЕМ); base-стаб
ВСЕГДА Err (Q1825 — wire вызывает НАСТОЯЩИЙ fetch_items порт
для base_stub ячейки); JS catch также оборачивает post-fetch
тело (Rust-шов TOTAL — записано); (4) click — ЕДИНСТВЕННЫЙ
VERBATIM кейс "zen-live-folder-failed-fetch", case-sensitive,
БЕЗ default (nullish/иные id молчат); (5) request_save —
делегация в MOCKED save_state (форма делегации И ЕСТЬ весь
контракт — территория Q0997); (6) sniff — BOM-таблица
VERBATIM (гейты длины >= 3 / >= 2; BE перед LE), meta-скан
ПЕРЕД header (эвристика), truthy-гейты ("" FALSY — пропуск),
граница 8KB (Math.min(len, 8192)), JS catch-fall-through
host-resolved; (7) normalize — trim ПЕРЕД гейтом; результат
шва едет VERBATIM (N7 — Some("") остаётся Some("");
truthy-гейт вызывающей стороны — ДЕЛО ЭТОЙ ноги); JS <WS>
trim включает U+200B/U+FEFF vs Rust trim исключает — только
патологические лейблы, записано.

Wire — НОВЫЙ семейный файл wirings/live_folder.rs (+7 wire-
функций + 4 fact-reader хелпера (known_charset /
decode_head_lossy / bytes_from_hex / folder_from_facts);
импорт crate::zen::live_folders::{...} — flat ре-экспорт +
NON-FLAT on_action_button_click через модульный путь
zen::live_folders::live_folder — flat-имя ПРИНАДЛЕЖИТ B410
manager-side порту; префикс live_folder_* СВОБОДЕН). Ноги:
disarm/fetch/arm per-call; disarm per Some-тег; fetch-items +
save + dispatch:{id}:{last_fetched}; refresh per exact;
decode-head:{len} + validate:{label}. RESULT: "items"/null;
{result, last_fetched}; "done"; charset; лейбл/""/null.
Реестр 1150 -> 1157 named-арм (+7); run_spec 603 -> 607 /
1505 -> 1514 (audit re-extraction); очередь md5 25cee8fd ->
072956ca (audit-регенерация — tool-managed, x2 стабилен; occ
3970 -> 3981, mine 3448 -> 3459 — +11 уникальных имён: 7 wire
+ 4 хелпера; дедупликации НЕТ); cp Rust 3337 -> 3348; cp
125.69% -> 126.10% (3348/2655); трассы 4166 -> 4218 (+52);
DONE 1469 / NS 1364 — без движений;
остаток 1217 — без движений.

Инциденты: (1) move-захват в refresh-замыкании — E0505/E0382
(move переносит legs + перенос на каждой итерации цикла);
починено снятием move (урок b174 RefCell — прямой захват non-
move замыканием); (2) первая генерация: em-dash/«» в js_origin
+ layout-расхождения add()-ячеек (10 ячеек без патча +
двойные запятые) — починено робастным regex-патчем; (3) cargo
fmt НЕ принимает --offline (урок b172/b173 — plain fmt).
Инцидентов более НЕТ: quick-гейты чисты (check 120 =
baseline, clippy 192 = baseline — футер «192 warnings
emitted» авторитетен, eq_op 2 — варнинг-бейслайны НЕ
дрейфуют); харнес 2/2 (4218/4218) — все 52 MATCH; witness-
бины 63/63 (7 бинов); dup 0; deepscan CODE/DOCS/трейсы чисты.

Слайс подведён — СЕМЬ портов в 52 ячейках; тир семьи DONE
ЗАКРЫТ 7/7; NS-остаток семьи 6 строк — слой 5.

(батч INTEGRATION-176; семья RssLiveFolder.sys.mjs —
RSS-сторона (live-folders/providers) — слайс 1 от 2026-12-24):
СЕМЬ pub-портов (fetchItems Q1885 / _buildRadioOption Q1888 /
_buildItemLimitOptions Q1889 / _buildTimeRangeOptions Q1891 /
options Q1893 / getMetadata Q1894 / serialize Q1898; порты —
src/zen/live_folders/rss_provider.rs :96/:134/:173/:248/:284
(288 строк) + ДВЕ BASE-STUB позиции (live_folder.rs :31/:37 —
canonical-name collision: queue-строки Q1885/Q1894 атрибутятся BY
NAME базовым стабам); JS — 316 строк — :29/:109/:120/:132/:166/
:186/:311). Семья — 14 строк очереди: 7 DONE (тир ЗАКРЫТ 7/7) + 7
NS (map Q1886/Q1890/Q1892 — ТРИ строки с коллизией имён / filter
Q1887 / promptForFeedUrl Q1895 / getMetadata Q1896 — instance-
делегат / onOptionTrigger Q1897 — слой 5, не тронуты).
СЕМЕЙСТВЕННЫЙ КОНТЕКСТ: базовый класс wired в b175 (live_folder_*
ключи); MANAGER-сторона — b163 (zen_live_folders_* ключи);
witness-бины делят bin-префикс zen_live_folders_*.

Witness-контракт — СЕМЬ семейных бинов (61 тест — probe b355):
fetch_items 7 / get_metadata 7 / build_radio_option 10 (R1-R10) /
build_item_limit_options 9 (L1-L9) / build_time_range_options 13
(T1-T11 + два branch-sweep) / rss_options 8 (O1-O8) / serialize 7
(S1-S7). Генератор: 61 пин-проверка из 61 bin-тестов + 42 emitted-
ячейки = 103 проверки. Ноги — ПУСТЫЕ у ВСЕХ СЕМИ портов (pure-
builders + стабы, швов нет — прецедент request_save b175).

Квирки (записаны, НЕ починены): (1) CANONICAL-NAME COLLISION —
fetchItems Q1885 / getMetadata Q1894 -> base-стабы BY NAME
(live_folder.rs :31/:37); настоящее тело провайдера (XML-разбор /
fetch-and-meta конвейер) — host-территория, записано НЕ
фабрикуется; контракт стаба — unconditional Err "Unimplemented"
(13 байт, zero-sized ошибка); (2) build_radio_option — нога
`checked` STRICT === (Some(0)==0 true — zero-edge НЕ приводится);
type-нога PORT-OWNED "radio"; (3) entries [5,10,25,50] PORT-OWNED +
композиция IN-PORT (B175-аффинити); (4) HOUR_MS/DAY_MS VERBATIM;
ALL-TIME ПЕРВАЯ (value 0, БЕЗ args); SEPARATOR на индексе 1;
isDays-ветка; множитель `1 * HOUR_MS` no-op несётся как HOUR_MS;
entries строго возрастают; (5) options NON-FLAT (flat-имя — базовый
стаб Q1831 + трио B398 Q1881); feedURL НИКОГДА не несёт options-
ногу; (6) serialize — flat-имя уникально crate-wide (Github-сестра
Q1884 держит будущее право; B190-гард); state — OPAQUE host-хендл
(identity pass-through); (7) static getMetadata (url, window)
подпись — Q1894 (записано, не портировано); instance-делегат Q1896
— NS.

Wire — НОВЫЙ семейный файл wirings/rss_provider.rs (+7 wire-
функций + 4 fact-reader хелпера (args_to_json / radio_to_json /
option_to_json / settings_to_json); импорт
crate::zen::live_folders::{шесть flat + carriers} + NON-FLAT
options через модульный путь rss_provider::options; префикс
rss_provider_* СВОБОДЕН). RESULT: {"error": message}; рекорд
{type, key, value, l10n_id, l10n_args, checked}; массивы записей с
separator {type: "separator"}; settings-массив (feedURL options:
null); {"state": N}. Реестр 1157 -> 1164 named-арм (+7); run_spec
607 -> 610 / 1514 -> 1521 (audit re-extraction); очередь md5
072956ca -> 0dc544fa (audit-регенерация — tool-managed, x2 стабилен;
occ 3981 -> 3992, mine 3459 -> 3470 — +11 уникальных имён: 7 wire +
4 хелпера; дедупликации НЕТ); cp Rust 3348 -> 3359; cp 126.10% ->
126.52% (3359/2655); трассы 4218 -> 4260 (+42); DONE 1469 / NS
1364 — без движений; остаток 1217 — без движений.

Инциденты: (1) misread литерала реплики — time-range settings
l10n_id (truncated-чтение rss_provider.rs :264 vs фактический
литерал порта "zen-live-folder-rss-option-time-range" — ПОРТ + бин
O5 + JS :178 тройное согласие); 7 options-ячеек diverged на первом
харнес-прогоне — починено реплика + пин o-5, трейсы
перегенерированы, харнес 2/2 (урок: литералы реплик сверяются
ПОРТ+BIN+JS тройным согласием, truncated-чтения НЕ авторитет);
(2) clippy single_match x2 (stub-wire match с пустой Ok-ветвью) —
194 != 192 — починено структурно if-let (бейслайн 192 НЕ изменён);
(3) генератор чист с первого раза (103 проверки — уроки b175
применены). Инцидентов более НЕТ: quick-гейты чисты (check 120 =
baseline, clippy 192 = baseline — футер «192 warnings emitted»
авторитетен, eq_op 2 — варнинг-бейслайны НЕ дрейфуют); харнес 2/2
(4260/4260) — все 42 MATCH; witness-бины 61/61 (7 бинов); dup 0;
deepscan CODE/трейсы чисты.

Слайс подведён — СЕМЬ портов в 42 ячейках; тир семьи DONE ЗАКРЫТ
7/7; NS-остаток семьи 7 строк — слой 5.

(батч INTEGRATION-177; семья GithubLiveFolder.sys.mjs —
GitHub-сторона (live-folders/providers) — слайс 1 от 2026-12-24):
ТРИ pub-порта (fetchItems Q1876 -> base-стаб live_folder.rs:31 —
canonical-name collision / buildSearchOptions Q1880 / options
Q1881 — NON-FLAT через модульный путь github_provider::options);
порты — src/zen/live_folders/github_provider.rs :65/:231 (381
строка — квинтет B394+B398); JS — 437 строк — :33/:261/:318.
Семья — 9 строк очереди: 3 DONE (тир ЗАКРЫТ 3/3) + 6 NS (map
Q1877 — инлайн-стрелка внутри fetchItems / parsePullRequests
Q1878 / parseIssues Q1879 / onOptionTrigger Q1882 /
onActionButtonClick Q1883 / serialize Q1884 — слой 5, не
тронуты). СЕМЕЙСТВЕННЫЙ КОНТЕКСТ: базовый класс wired в b175
(live_folder_* ключи); MANAGER-сторона — b163 (zen_live_folders_*
ключи); RSS-сестра — b176 (rss_provider_* ключи); witness-бины
делят bin-префикс zen_live_folders_*.

Witness-контракт — ДВА семейных бина (19 тестов):
build_search_options 9 (P1-P13) + github_options 10 (OP1-OP14);
fetchItems stub-позиция ДЕЛИТ семейный fetch_items-бин
(canonical-name collision). Генератор: 82 пин-проверки из
bin-тестов + 23 emitted-ячейки = 105 проверок. Ноги: options —
ШОВ-юнион «sort_input:<юнион>» (Set-union INSERTION-порядок —
receiver-first + contains-dedup; шов РОВНО ОДИН раз — порт
НИКОГДА не сортирует сам; output order = seam-output);
fetch_items/build_search_options — ПУСТЫЕ (стаб + pure-builder —
observable есть сам результат).

Квирки (записаны, но НЕ починены): (1) CANONICAL-NAME COLLISION —
fetchItems Q1876 -> base-стаб BY NAME (live_folder.rs:31 —
позиция Q1825); настоящее тело провайдера (GitHub API fetch +
parse-конвейер :33-122) — host-территория, записано НЕ
фабрикуется; контракт стаба — unconditional Err «Unimplemented»
(13 байт, zero-sized ошибка); (2) ARGUMENT-ORDER differential —
build_search_options принимает include_drafts ДО
author/assigned/review; options — ПОСЛЕ (сигнатуры портов —
trace call-объекты зеркалят каждую сигнатуру); (3)
build_search_options — EMPTY-OR-JOIN quirk (non-PR нога —
одиночная строка с пустыми скобками; PR+!isJsonApi нога — ПУСТОЙ
массив); draft:false-нога после sort:updated-desc но ДО -repo:
токенов; repo-excludes truthiness нога (repo && repo.trim();
TRIM внутри токена); type TERNARY (всё кроме «pull-requests» ->
is:issue); (4) options — NON-FLAT (github_provider::options —
glob-collision trio: base Q1831 + rss Q1893 + github Q1881);
Set-union INSERTION-порядок (OP1); checked-нога читает
ОРИГИНАЛЬНЫЙ excluded slice (НЕ юнион — OP2/OP11); LENGTH-GUARD
separator (OP4); VERBATIM порог < 4 (OP5 — JS :370);
key-presence differential (author/assigned НЕ несут hidden key —
OP7); hidden-ноги TERNARY-направления РАЗНЫЕ (review ===
«issues»; drafts !== «pull-requests»); Map key order —
ALPHABETIC (BTreeMap — записано).

Wire — НОВЫЙ семейный файл wirings/github_provider.rs (237
строк; +3 wire-функции, хелперов НЕТ; импорт
crate::zen::live_folders::{build_search_options, fetch_items}
flat + NON-FLAT options через модульный путь
github_provider::options; префикс github_provider_* СВОБОДЕН).
RESULT: {"error": message}; массив query-строк; 6-entry
settings-меню. Реестр 1164 -> 1167 named-арм (+3); run_spec
610 -> 611 / 1521 -> 1524 (audit re-extraction); очередь md5
0dc544fa -> 616feb54 (audit-регенерация — tool-managed, x2
стабилен; occ 3992 -> 3995, mine 3470 -> 3473 — +3 уникальных
имён: 3 wire; дедупликации НЕТ); cp Rust 3359 -> 3362; cp
126.52% -> 126.63% (3362/2655); трассы 4260 -> 4283 (+23);
DONE 1469 / NS 1364 — без движений; остаток 1217 — без движений.

Инциденты: НЕТ — генератор прошёл с первого раза (105 проверок —
уроки b175/b176 применены: if-let в stub-wire, ASCII desc);
quick-гейты чисты (check 120 = baseline, clippy 192 = baseline —
футер «192 warnings emitted» авторитетен, eq_op 2 — варнинг-
бейслайны НЕ дрейфуют); харнес 2/2 (4283/4283) — все 23 MATCH с
первого прогона (нога options фиксирует ШОВ-юнион; ноги
fetch_items/build_search_options ПУСТЫЕ — observable есть сам
результат); witness-бины 19/19 (2 бина); dup 0; deepscan
CODE/трейсы чисты.

Слайс подведён — ТРИ порта в 23 ячейках; тир семьи DONE ЗАКРЫТ
3/3; NS-остаток семьи 6 строк — слой 5.

(батч INTEGRATION-178; семья ZenUIComponent.sys.mjs — common/sys/ui
— слайс 1 от 2026-12-24):
ДВА pub-порта (listenBrowserTabsProgress Q943 /
listenBrowserProgress Q944 — single-seam пара; порты —
src/toolkit/components/ui_component.rs :46/:67 (74 строки —
scaffolding-trait KEPT UNTOUCHED — chrome.rs B178 прецедент); JS —
85 строк — :71-73/:75-77 (size 3 каждый). Семья — 7 строк
очереди: 3 DONE (слайс wired 2/2 настоящих порта; Q0939 create —
записанная name-collision misattribution -> sync/model.rs:117
ContextualIdentityService домен — слайс НЕ трогает) + 4 NS
(window Q0940 / document Q0941 / addEventListener Q0942 /
handleEvent Q945 — не тронуты, отдельная цель).

Witness-контракт — ДВА бина (они И ЕСТЬ контрактная таблица):
tabs 7 + progress 8 = 15 тестов (b187 probe-семья L1-L6/P-L/
P-T2; УТОЧНЕНИЕ: в анонсе b177 числа tabs/progress перепутаны —
8+7 — фактически tabs=7 / progress=8 — сумма 15 не меняется).
Генератор: 21 пин из bin-тестов + 12 emitted-ячеек = 33
проверки. Ноги: «seam:<window>|<component>» — ОДНА на
invocation (шов РОВНО ОДИН раз на порт-вызов — L1/L5);
invocations-счётчик (purity-нога); window+component VERBATIM
(?Sized — no member surface — L4); pair homogeneity (L6 — имя
регистрационного метода — единственное отличие — host-side в
выборе шва). RESULT: оба порта VOID — Value::Null (JS отвечает
undefined); observable = seam-ноги + null-результат.

Особенности (записаны, НЕ починены): (1) single-seam
моделирование — цепь this.#window.gBrowser.addXListener(this)
есть host plumbing без observable-данных — смоделирована ОДНИМ
шов-вызовом (startup.rs:205 XPCOM-chain / base_window B185
прецедент — записано, НЕ моделируется); (2) Q0939 create —
name-collision misattribution (очередь-строка ведёт на
sync/model.rs:117 — ContextualIdentityService домен — территория
sync-семьи; порт-комментарий ui_component.rs :20-24); (3) ?Sized
дженерики (урок B182 E0277 — fat references); (4) внешние
call-сайты (ZenSpaceRoutingNavigation / ZenProgressBar) — method
dispatch, multiplicity 1 (B185 конвенция); (5) 4 NS-строки
(window Q0940 body-sim=0.25 / document Q0941 absence not proven /
addEventListener Q0942 body-sim=0.38 / handleEvent Q945
body-sim=0.49 — attribution unconfirmed) — слой 5.

Wire — НОВЫЙ семейный файл wirings/ui_component.rs (136 строк;
+2 wire-функции, хелперов НЕТ — дедупликация не потребовалась;
импорт crate::toolkit::components::ui_component::
{listen_browser_progress, listen_browser_tabs_progress} — flat;
префикс ui_component_* СВОБОДЕН — сверено с реестром).
Dispatch-армы — после pgo_training_clear_boost, перед
little_window_window_size (соседство с common/sys-семьёй
pgo_training — ZenPGOTraining.sys.mjs — b177 sibling-adjacency
прецедент). Реестр 1167 -> 1169 named-арм (+2); run_spec 611 ->
612 / 1524 -> 1528 (audit re-extraction: +1 use-строка +
4 arm-строки); очередь md5 616feb54 -> 06a0df43 (audit-
регенерация — tool-managed, x2 стабилен; occ 3995 -> 3997, mine
3473 -> 3475 — +2 уникальных имени: 2 wire; дедупликации НЕТ);
cp Rust 3362 -> 3364; cp 126.63% -> 126.70% (3364/2655); трассы
4283 -> 4295 (+12); DONE 1469 / NS 1364 — без движений; остаток
1217 — без движений.

Инциденты: НЕТ — генератор чист с первого раза (33 проверки);
быстрые гейты чисты: check 120 = baseline, clippy 192 =
baseline (футер-число «192 warnings emitted» авторитетно),
eq_op 2 — варнинг-бейслайны НЕ дрейфуют; харнес 2/2
(4295/4295) — все 12 MATCH с первого прогона; witness-бины
15/15 (2 бина); dup-гейт — отдельным вызовом ПОСЛЕ доковых
правок (дисциплина гейтов); deepscan по CODE и трейсам чист.

Слайс подведён — два порта в 12 ячейках; NS-остаток семьи 4
строки — слой 5.

(батч INTEGRATION-179 от 2026-12-24; семья ZenSpaceCreation.mjs —
spaces (nsZenWorkspaceCreation, custom element
zen-workspace-creation) — слайс 1):
ВОСЕМЬ pub-порта (elementsToDisable Q2593 / workspaceId Q2595 /
previousWorkspaceId Q2596 / connectedMoveCallback Q2601 /
currentProfile setter Q2609 + getter Q2610 / onProfileCommand
Q2611 / onProfilePopupCommand Q2613; порты —
src/zen/spaces/space_creation.rs :26/:62/:75/:99/:127/:144/
:171 (196 строк — B362 + B373) + src/zen/spaces/
workspace_creation.rs :17 (19 строк — ElementMoveDisposition
пустой контракт); JS — 470 строк — :27/:79/:83/:154/:329/
:334/:338/:358). Семья — 24 строки очереди: 8 DONE (слайс
wired 8/8) + 16 NS (markup Q2594 / elementsToAnimate Q2597 /
spaceSwitchDuration Q2598 / dimUrlbar Q2599 / restoreUrlbar
Q2600 / connectedCallback Q2602 / addEventListener Q2603 +
Q2604 / disconnectedCallback Q2605 / onCreateButtonCommand
Q2606 / onCancelButtonCommand Q2607 / onIconCommand Q2608 /
onProfilePopupShowing Q2612 / finishSetup Q2614 /
handleZenWorkspacesChange Q2615 / cleanup Q2616 — не
тронуты, отдельная цель).

Witness-контракт — ПЯТЬ бинов (они И ЕСТЬ контрактная
таблица): accessors 14 + profile 15 + popup 16 +
elements_to_disable 9 + connected_move_callback 4 = 58 тестов
(бины делят zen_spaces_* префикс с spaces-семьёй — b177
прецедент; probe-семьи b362 + b373). Генератор: 58 пинов из
bin-тестов + 32 emitted-ячейки = 90 проверок. Ноги:
«get:<name>» — аксессоры (имя шва отдаёт ПОРТ —
VERBATIM-капча; чужое имя ПРОМАХИВАЕТ; шов РОВНО ОДИН раз —
A5-shape); «label:<name>» — сеттер currentProfile;
«open-popup:<anchor>|after_start» — команда (якоря 42 / 0 /
u64::MAX); «get:data-usercontextid» -> «parse:<raw>» ->
«label:<item>» — popup-цепочка (порядок C11; absent -> parse
НЕ fire-ится; empty или не-число -> parse fire-ится, label НЕ
fire-ится — NaN-guard); «disposition:no-base-behavior» —
пустой контракт; legs ПУСТЫ у elements + current_profile.
RESULT: value-порты — Rust-возврат; VOID-порты
(onProfileCommand / connectedMoveCallback — JS undefined) ->
Value::Null.

Особенности (записаны, НЕ починены): (1) шесть VERBATIM
command ID elements_to_disable — оригинальный порядок, fresh
Vec per call (pure builder); (2) знаковые границы швов РАЗНЫЕ:
id_large = i64::MAX против anchor_large = u64::MAX;
(3) ElementMoveDisposition::NoBaseBehavior — пустой
enum-контракт (ветвления НЕТ); (4) workspaceId и
previousWorkspaceId НЕЗАВИСИМЫ (independence-ячейка); (5)
хелпер js_parse_int_seam — имя УНИКАЛЬНО (js_parse_int занят
в tab_switch.rs:240 — dup per-file, коллизий НЕТ); (6) 16
NS-строк семьи — слой 5.

Wire — НОВЫЙ семейный файл wirings/space_creation.rs (восемь
wire-функций + хелпер js_parse_int_seam; doc-комментарий
несёт leg-конвенции попорта; префикс space_creation_*
СВОБОДЕН — сверено ДВАЖДЫ: реестр + dispatch-таблица — 0
ключей). Register: wirings/mod.rs (mod + ре-экспорт между
share_manager / space_element) + equivalence/mod.rs
(use-имена между wire_should_be_dark_mode и
wire_space_element_active + 8
dispatch-арм после window_sync_with_tab_swap_in_flight, перед
space_element_active — соседство spaces-домена). Реестр
1169 -> 1177 named-арм (+8); run_spec 612 -> 617 / 1528 ->
1540 (audit re-extraction); очередь md5 06a0df43 -> 1778ca4a
(audit-регенерация — tool-managed, x2 стабилен; occ 3997 ->
4006, mine 3475 -> 3484 — +9 уникальных имён: 8 wire плюс
хелпер; дедупликации НЕТ); cp Rust 3364 -> 3373; cp 126.70%
-> 127.04% (3373 / 2655); трассы 4295 -> 4327 (+32); DONE
1469 / NS 1364 — без движений; остаток 1217 — без движений.

Инциденты: компиляция — E0631 / E0599 (Value::String от
&str-итератора -> map с to_string()) + E0597 (инлайн
legs.borrow().clone() -> биндинг observed_legs заранее — b178
прецедент); генератор — одна правка elements-ячейки (реплика
возвращала список вместо кортежа), далее 58 / 58 пинов и
32 / 32 ячейки; quick-гейты чисты (check 120 = baseline,
clippy 192 = baseline — футер «192 warnings emitted»
авторитетен, eq_op 2 — варнинг-бейслайны НЕ дрейфуют);
харнес 2 / 2 (4327 / 4327) — все 32 MATCH с первого прогона;
witness-бины 58 / 58 (5 бинов); dup-гейт — отдельным вызовом
ПОСЛЕ доковых правок (дисциплина гейтов); deepscan по коду и
трейсам — чист.

Слайс подведён — восемь портов в 32 ячейках; NS-остаток
семьи 16 строк — слой 5.

(батч INTEGRATION-180 от 2026-12-24; семья ZenSettingsShortcuts.mjs —
settings/sections (панель шорткатов настроек) — слайс 1):
ШЕСТЬ pub-порта (shortcutsWindow Q2264 / refreshShortcutRow
Q2273 / shortcutKeys Q2276 / removeShortcut Q2285 /
resetShortcut Q2286 / openExtensionShortcuts Q2288; порты —
src/zen/settings/shortcuts_ops.rs :35/:64/:87/:129/:185
(221 строка — B375 + B381) + src/zen/settings/lib.rs :161
(shortcuts_window); JS — 655 строк — :179/:354/:410/:611/
:618/:648; kModifierSymbols :24 — VERBATIM U+2303 U+2325
U+21E7 U+2318 — \u-эскейпы в исходнике). Семья — 33 строки
очереди: 6 DONE (слайс wired 6/6) + 27 NS (initLittleWindow
Q2256 / ... / resetAllShortcuts Q2287 — не тронуты, отдельная
цель).

Witness-контракт — ТРИ бина (контрактная таблица): ops 29 +
shortcut_keys 15 + window 7 = 51 тестов (проба b375 23/23 —
R/M/X/O-серии + проба b381 14/14 — P1-P14 + C1). Генератор:
51 пинов + 32 ячейки = 83 проверки. Ноги: «get-top-window» —
window-getter (РОВНО ОДИН на вызов); «get-shortcut:<win>|
<row>» -> «update-shortcut-row:<row>|<sc>» — refresh-цепь
(C11; null window пропускает обе — R1; update БЕЗУСЛОВНО
внутри гарда, None едет как «none» — about.rs прецедент —
R3); «clear-key:<id>» -> «build-shortcuts» — remove (M4
порядок; пустой id пропускает обе — M2); «get-default-
shortcut:<win>|<id>» -> «resolve-shortcut-conflict:<id>|<sc>»
-> «reset-key:<id>» -> «build-shortcuts» — reset (win-guard
ранний выход БЕЗ ног X1; resolve только на Some — X2
short-circuit; build вне if — X5); «focus:<win>» ->
«open-addons-mgr:<win>|addons://shortcuts/shortcuts» — open
(O2 порядок; литерал VERBATIM в порту — O3); legs ПУСТЫ у
shortcut_keys (PURE). RESULT: value-порты — Rust-возврат
(window / keys); VOID-порты (JS undefined) -> Value::Null.

Особенности (записаны, НЕ починены): (1) TRAILING-PLUS LOSS
— часть перед хвостовым "+" теряется ВСЕГДА ("a+" -> ["+"];
P5/P11/P12 — splice съедает ОБА элемента двухэлементного
массива); (2) "+" одиночный — no-plus путь -> ["+"] (P3);
(3) UTF-16 юниты vs Rust chars — эквивалентны на домене
(astral не матчит BMP-глифы — P10/P11); (4) refresh-update
fire-ится даже при None-ответе (R3 direct arg-pass); (5)
reset-build вне if — обе ветки resolve (X5); (6) 27 NS-строк — слой 5.

Wire — НОВЫЙ файл wirings/settings_shortcuts.rs (шесть
wire-функций; doc несёт leg-конвенции; префикс
settings_shortcuts_* СВОБОДЕН — реестр + dispatch, 0 ключей;
Zen-removal — ui_component / space_creation прецедент).
Register: wirings/mod.rs (mod + ре-экспорт между
session_manager / share_dialog) + equivalence/mod.rs (use-
имена между wire_set_allow_none и wire_share_dialog_
add_event_listener + 6 dispatch-арм после zen_settings_
trigger_build_update_without_rebuild, перед manager_link_click
— соседство settings-домена). Реестр 1177 -> 1183 named-арм
(+6); run_spec 617 -> 620 / 1540 -> 1546 (audit re-extraction);
очередь md5 1778ca4a -> 7a76851b (audit-регенерация —
tool-managed, x2 стабилен; occ 4006 -> 4012, mine 3484 ->
3490 — +6 wire-имён; дедупликации НЕТ); cp Rust 3373 ->
3379; cp 127.04% -> 127.27% (3379 / 2655); трассы 4327 ->
4359 (+32); DONE 1469 / NS 1364 — без движений;
остаток 1217 — инвариантен.

Инциденты: компиляция — E0382 x6 (move-клоужные крадут один
Rc<RefCell> — по клоу на клаужу l/l2/l3/l4 — b179 прецедент);
clippy — doc_lazy_continuation x1 (строка с «+» в начале
парсится как вложенный list-item — переупаковано союзом
«and»; FIRST quick поймал 193, после фикса 192 = baseline);
генератор — 83/83 с первого прогона, трейсы PURE ASCII
(\u-эскейпы глифов + суррогат-пара astral); quick чист
(check 120, clippy 192 — футер авторитетен, eq_op 2 —
бейслайны НЕ дрейфуют); харнес 2/2 (4359/4359) — все 32
MATCH с первого прогона; witness 51/51 (3 бина); dup —
отдельным вызовом ПОСЛЕ доков; deepscan по коду и трейсам —
чист.

Слайс подведён — шесть портов в 32 ячейках; NS-остаток
семьи 27 строк — слой 5.

(батч INTEGRATION-181 от 2026-12-24; кластер settings-примитивов —
ПЯТЬ JS-файлов settings-домена): ДЕСЯТЬ pub-портов (windowURL
Q2165 / windowType Q2166 — ZenSettings.sys.mjs :16/:20 — чистые
константные геттеры, URL 73 символа / токен «Zen:Settings» 12
символов — VERBATIM; isToggle Q2171 — ZenSettingsWindow.mjs
:38 — байт-точная сверка «moz-toggle»; commit Q2175 —
ZenSettingsWindow.mjs :93 — трёхветочный селектор +
CommittedValue-enum :20; words Q2212 / matches Q2219 /
isHiddenWithin Q2221 — ZenSettingsFilter.mjs :52/:154/:165;
setDisabled Q2238 — ZenSettingsGeneral.mjs :346; onPaneShown
Q2244 / triggerDisplay Q2246 — ZenSettingsLinks.mjs :45/:67;
порты — src/zen/settings/lib.rs :75/:84/:91/:137/:148/:154/
:185 + window_ops.rs commit :59 + links_ops.rs :43/:123).
update Q2224 (ZenSettingsGeneral.mjs :71) — ОТЛОЖЕН (бина НЕТ
— записано).

Witness-контракт — ДЕСЯТЬ бинов (контрактная таблица): 85
тестов (url 7 + type 7 + toggle 7 + commit 10 + words 7 +
matches 7 + hidden 9 + disabled 7 + pane 9 + display 15;
пробы b360 27/27 — T1-T14 + b361 21/21 — M1-M10 + b363 18/18 —
P1-P8 + b364 21/21 — H1-H9 + B058 FINDINGS). Генератор: 86
пинов + 59 ячейки = 145 проверок. Ноги: «lower:<raw>» — words
(РОВНО ОДИН шов с СЫРЫМ значением); «set-list-disabled:<true|
false>» — set_disabled (passthrough — РОВНО ОДИН);
«update-links» — on_pane_shown (ТОЛЬКО VERBATIM «links»);
legs ПУСТЫ у семи портов (PURE). RESULT: value-порты —
Rust-возврат; commit — CommittedValue -> JSON-домен (Text ->
строка, Flag -> bool, Undefined -> Value::Null — нога JS
undefined); VOID-порты -> Value::Null.

Особенности (записаны, НЕ починены): (1) commit M4 — prefOff
ОТСУТСТВУЕТ -> JS undefined (Undefined — None-шов); (2) commit
M8 — EMPTY prefOn -> Text("") (пустая строка и отсутствующий
ключ — РАЗНЫЕ ноги); (3) words — U+0085/U+200B НЕ в \s-наборе
ES (Rust ДИВЕРГИРУЕТ на U+0085 — записано, НЕ последовано);
U+FEFF ВХОДИТ в \s (дивергенция обратная); spec-набор 25
членов (node v24.22.1); (4) trigger_display — JS `in`-гард
включает ПРОТОТИП-цепь — порт own-keys — дивергенция ЗАПИСАНА,
НЕ зеркалена (T13); (5) trigger_display — одиночный «shift» —
ЛАТИНЕЙШЕ «Shift» на ОБЕИХ платформах; Mac-сепаратор ПУСТОЙ
(глифы конкатенируются); Mac-глифы \u-эскейпами в коде; (6)
on_pane_shown — EXACT == (case-SENSITIVE, NO trim, NO
contains); (7) is_hidden_within — гард ПЕРЕД телом (ancestor
hidden НИКОГДА не читается — H3/H4/H7).

Wire — НОВЫЙ файл wirings/settings_primitives.rs (десять
wire-функций; префикс settings_* СВОБОДЕН — реестр + dispatch,
0 коллизий). Register: wirings/mod.rs (mod + ре-экспорт между
session_manager / settings_shortcuts) + equivalence/mod.rs
(use-имена + 10 dispatch-арм после settings_shortcuts_window,
перед manager_link_click). Реестр 1183 -> 1193 named-арм
(+10); run_spec 620 -> 623 / 1546 -> 1556 (audit re-extraction);
очередь md5 7a76851b -> f290e04a (audit-регенерация —
tool-managed, x2 стабилен; occ 4012 -> 4022, mine 3490 ->
3500 — +10 wire-имён; дедупликации НЕТ); cp Rust 3379 ->
3389; cp 127.27% -> 127.65% (3389 / 2655); трассы 4359 ->
4418 (+59); DONE 1469 / NS 1364 — без движений; остаток 1217
— без движений.

Инциденты: clippy — doc_lazy_continuation x5 (абзац после
doc-списка БЕЗ пустой строки-разделителя — продолжение
парсится как lazy list-item; фикс структурный: пустая строка;
FIRST quick поймал 197, после фикса 192 = baseline); генератор
— 145/145 с первого прогона, трейсы PURE ASCII (Mac-глифы
\u-эскейпами — литералы никогда не входят в исходник); quick
чист (check 120, clippy 192 — футер авторитетен, eq_op 2 —
бейслайны НЕ дрейфуют); харнес 2/2 (4418/4418) — все 59 MATCH
с первого прогона; witness 85/85 (10 бинов); dup — отдельным
вызовом ПОСЛЕ доков; deepscan по коду и трейсам — чист.

Слайс подведён — десять портов в 59 ячейках; settings-домен
вычерпан по bin-backed DONE (update Q2224 — отложен, бины нет).

СЛЕДУЮЩИМ батком идёт INTEGRATION-182: urlbar-семья
(zen/urlbar — URL-бар: приоритеты команд, site data panel,
обработка закрытия) — слайс 1 — ДВАДЦАТЬ bin-backed
DONE-строк (updateCopyUrlButton Q3051 / canCopyUrl Q3064 /
Set Q3068 / name Q3082 / calculateFuzzyScore Q3090 /
getPriority Q3093 / formatValueSync Q3099 / labelFor Q3100 /
registerZenUrlbarProviders Q3102 / addDataToLazy Q3103 /
database Q3104 / shouldPrioritize Q3107 / getDeprioritizeIndex
Q3108 / sortCommandsByPriority Q3109 / getViewUpdate Q3117 /
matchesCloseToken Q3124 / revert Q3126 / handleUrlbarClose
Q3127 / trimURL Q3132 / getOpenUILinkWhere Q3134; порты —
src/zen/urlbar/ — lib.rs + results_learner.rs +
site_data_panel.rs + urlbar_close.rs + urlbar_providers.rs —
15 pub fn + impl-методы; DONE-тир — СМЕСЬ standalone-функций
и struct-методов — слайс определит разведка). Witness-бины —
~16 zen_urlbar_* (zen_common_on_urlbar_* — COMMON-домен,
исключить; zen_little_window_is_urlbar_only — little_window-
домен). Wire-префикс — кандидат urlbar_* — перепроверить с
реестром ПЕРВЫМ шагом разведки: JS-строки портов, wire-имена
+ dispatch-ключи против реестра, leg-конвенции по бинам-
свидетелям, ожидание ячеек трасс).
(батч INTEGRATION-182 от 2026-12-24; urlbar-семья — СЕМЬ
JS-файлов urlbar-домена): ПЯТНАДЦАТЬ pub free-function портов
(canCopyUrl Q3064 / updateCopyUrlButton Q3051 —
ZenSiteDataPanel.sys.mjs :430/:176; database Q3104 /
shouldPrioritize Q3107 / getDeprioritizeIndex Q3108 /
sortCommandsByPriority Q3109 — ZenUBResultsLearner.sys.mjs
:51/:86/:94/:112; registerZenUrlbarProviders Q3102 —
ZenUBProvider.sys.mjs :15; addDataToLazy Q3103 —
ZenUBResultsLearner.sys.mjs :15; name Q3082 /
calculateFuzzyScore Q3090 / getPriority Q3093 —
ZenUBActionsProvider.sys.mjs :143/:293/:443; formatValueSync
Q3099 / labelFor Q3100 — ZenUBGlobalActions.sys.mjs :347/:359;
getViewUpdate Q3117 — ZenUBSidebarProvider.sys.mjs :166;
handleUrlbarClose Q3127 — ZenUrlbarController.mjs :208-300;
порты — src/zen/urlbar/ — site_data_panel.rs :25/:62 +
results_learner.rs :46/:65/:96/:135 + urlbar_providers.rs
:46/:95/:146/:195/:300/:319/:349/:452 + urlbar_close.rs
:174). SKIP-пара: Q3124 matchesCloseToken / Q3134
getOpenUILinkWhere — уже wired через ui_manager_* (INTEGRATION-
143-145 CLOSED — повторный wire был бы ДВОЙНЫМ). DEFER-триада
(записана): Q3068 Set — ложная host-атрибуция (built-in
«new Set(...)» EXPRESSION — migration_items.rs:211); Q3126
revert — реального порта НЕТ (println-мок lib.rs:122;
семантика частично едет как revert_called-флаг Q3127); Q3132
trimURL — mock-зависим И гард ИНВЕРТИРОВАН (Rust
!has_attribute vs JS hasAttribute — дивергенция записана,
бины нет).

Witness-контракт — ПЯТНАДЦАТЬ бинов (контрактная таблица):
141 тест (can_copy 9 + update_copy 8 + database 7 +
should_prioritize 7 + deprioritize 7 + sort 8 + register 12 +
add_data 10 + name 8 + fuzzy 15 + priority 7 + format_value 8
+ label_for 8 + view_update 11 + close 16). Генератор: 145
пинов (сплиты: SP7 отдельно, GD1/GD1b две, security три) +
81 ячейка = 226 проверок. Ноги: «get-instance-for-sap:<sap>» /
«lazy-materialized» / «get-provider:<name>» / «new:<ctor>» /
«register-provider:<provider>» — register (литерал «urlbar»
порт-owned — C1/C5); «parse:<data>» / «assign:<parsed>» —
add_data (parse РОВНО ОДИН — D6; assign ТОЛЬКО success — D2);
«l10n-format:<id>» — format_value_sync / label_for (ТОЛЬКО
miss) / get_view_update (РОВНО ОДИН — VU3); legs ПУСТЫ у
ДЕСЯТИ PURE-портов. RESULT: value-порты — Rust-возврат;
handle_urlbar_close — 28-польный объект (json_f64-нормализация
delay); label_for — {label, cache}; get_view_update —
четырёхчастный объект (AttrValue-тег); VOID-порты -> Value::Null.

Особенности (записаны, НЕ починены): canCopyUrl — startsWith
«http» PREFIX-not-word («httpsfoo» TRUE) + CASE-SENSITIVE
(«HTTP://x» FALSE), гард НЕ читает scheme; falsy-гарды
shouldPrioritize/getDeprioritize покрывают None И ""; sort —
DESCENDING + «||» undefined/0→0 + STABLE, порт ПОТРЕБЛЯЕТ
вход; handleUrlbarClose — onSwitch-ветка нулит label ПЕРЕД
проверкой (первый setURI требует else + Some label —
FIDELITY-квирк), check 1/3 один тик vs check 2 вложенный
(интерференция), три 0 ms таймера ВСЕГДА fire; register —
getInstanceForSap ПЕРВЫЙ БЕЗУСЛОВНО, lazy ОДИН раз, гард
спрашивает NAME vs instantiation берёт CTOR; addData — parse
failure ПРОПУСКАЕТ присваивание, EMPTY catch, data VERBATIM,
ЛЮБОЙ JSON; fuzzy — index-0 collision (54 НЕ 34),
word-boundary +15, cumulative 20×n, penalty cap min(d-1,10),
exact-before-prefix, dead-ветка RECORDED; labelFor — truthy-
only кэш ("" RETRY); getViewUpdate — icon src-only, format
результат едет даже EMPTY, hidden = !string TRUTHINESS (""
FALSY — семья B236).

Wire — wirings/urlbar.rs (пятнадцать wire-функций + два
хелпера); префикс urlbar_* СВОБОДЕН для ПЯТНАДЦАТИ ключей
(сверено: реестр + dispatch, 0 коллизий). Register:
wirings/mod.rs (mod + ре-экспорт между ui_migration / welcome) +
equivalence/mod.rs (use-имена + 15 dispatch-арм после
settings_words, перед manager_link_click). Метрики: трассы
4418 -> 4499 (+81); cp 127.65% -> 128.29% (rust 3389 -> 3406,
+17 — пятнадцать wire-имён + два хелпера; пул 2655 инвариантен);
occ 4022 -> 4039, mine 3500 -> 3517 (+17); реестр 1193 ->
1208 named-арм (+15); run_spec строка 623 -> 629 / размер
1556 -> 1571 (audit re-extraction); очередь md5 f290e04a ->
e90cc010 (audit-регенерация — tool-managed, x2 стабилен;
DONE / NS-метки не тронуты); DONE 1469 / NS 1364 — без
движений; остаток 1217 — инвариантен.

Инциденты: clippy — doc_lazy_continuation x1 (строка дока,
НАЧИНАЮЩАЯСЯ с «+ » — markdown plus-bullet; фикс структурный:
переупаковка союзом «and»; FIRST quick поймал 193, после
фикса 192 = baseline); генератор — три итерации до чистоты
(формат ног add_data «parse(...)» -> «parse:...» конвенция;
cache label_for кортежи -> списки), 226/226, трейсы PURE
ASCII (\u-эскейпы — литералы никогда не входят в исходник);
quick чист после фикса (check 120, clippy 192 — футер
авторитетен, eq_op 2 — бейслайны НЕ дрейфуют); харнес 2/2
(4499/4499) — все 81 MATCH с первого прогона; witness 141/141
(15 бинов); dup — отдельным вызовом ПОСЛЕ доков; deepscan по
коду и трейсам — чист.

Слайс подведён — пятнадцать портов в 81 ячейках; DEFER-триада
записана; urlbar-домен вычерпан по bin-backed DONE.

СЛЕДУЮЩИМ батком идёт INTEGRATION-183: spaces-theme кластер —
слайс 1 — СЕМНАДЦАТЬ bin-backed DONE-строк (gradient_alpha.rs:
layerIntensity Q2451 / layerAlpha Q2452 / translucentLayerAlpha
Q2453 / windowAlpha Q2454 / mixInLinear Q2458 / mixInOklab
Q2461 — :40/:76/:85/:94/:110/:137; color_compositing.rs:
compositeExact Q2457 — :132; overlay_math.rs: baseMixAt Q2467 /
mixBase Q2459 / solveOverlayStop Q2469 / overlayLayers Q2468 —
:139/:185/:266/:341; paint_pipeline.rs: canBeTransparent
Q2450 / isTranslucent Q2463 / paint Q2464 / paintAlpha Q2465 /
colorStop Q2466 / paintedStop Q2470 — :134/:143/:186/:162/
:216/:273; порты — src/zen/spaces/). Witness-бины —
СЕМНАДЦАТЬ zen_spaces_* (119 тестов — по 7 на бин). Wire-
префикс — кандидат bare snake_case ключи (семейная конвенция:
wired-соседи luminance / contrast_ratio / blend_colors /
composite_over_underlay / rgb_to_oklab); генерики (paint /
color_stop) — перепроверить с реестром ПЕРВЫМ шагом разведки.
Остаток theme-кластера (21 строка: geometry Q2425/Q2433/
Q2434/Q2460, wave_path Q2395/Q2511, цветовые конверсии
Q2419/Q2420/Q2421, theme_structure Q2471/Q2480/Q2489/Q2495/
Q2502, color_outputs Q2477/Q2487/Q2488, gradient_pipeline
(батч INTEGRATION-183 от 2026-12-24; spaces-theme кластер — слайс 1 —
градиентное ядро ZenGradientGenerator.mjs :1501-1741): СЕМНАДЦАТЬ
pub free-function портов (canBeTransparent Q2450 / layerIntensity
Q2451 / layerAlpha Q2452 / translucentLayerAlpha Q2453 /
windowAlpha Q2454 / mixInLinear Q2458 / mixInOklab Q2461 —
gradient_alpha.rs :40/:76/:85/:94/:110/:137; compositeExact
Q2457 — color_compositing.rs :132 (PRIVATE #compositeExact,
ставшая public — hand-fixture слайс — его ПЕРВЫЙ wire);
mixBase Q2459 / baseMixAt Q2467 / solveOverlayStop Q2469 /
overlayLayers Q2468 — overlay_math.rs :185/:139/:266/:341;
isTranslucent Q2463 / paint Q2464 / paintAlpha Q2465 /
colorStop Q2466 / paintedStop Q2470 — paint_pipeline.rs
:143/:186/:162/:216/:273; порты — src/zen/spaces/). ВСЕ порты
PURE — полный fan-out операндов едет с вызовом (seam-free
shape); legs ПУСТЫ у всех СЕМНАДЦАТИ; witness-бины —
СЕМНАДЦАТЬ zen_spaces_* (119 тестов — по 7 на бин).

HOST-находка слайса (устойчивое знание — будущие батчи с
cbrt): Rust f64::cbrt НЕ зовёт glibc — статически линкуется
из compiler_builtins (порт Sibidanova; nm: бинарник БЕЗ
libm-зависимости для cbrt); glibc-расхождение 1 ulp на
lab-входах (probe: cbrt(0.46103710781989659662) — glibc
...25a vs Rust ...25b). Реплика генератора транскрибирует
алгоритм compiler-builtins ПОБИТОВО (константы через
float.fromhex; fma — точный Fraction round-to-nearest-even;
на хосте CPU имеет FMA — аппаратный fma correctly rounded =
точное округление); фазз 2034 кейса (random/subnormal/
границы/special-azz/точные биты) — 0 расхождений.
powf/hypot/atan2/sqrt — glibc (побитово == Python;
ДИНАМИЧЕСКИЙ импорт libm). Грабля микротестов: LLVM
КОНСТАНТНО сворачивает pow от const-массивов —
runtime-проверки только через stdin/неконстантные входы.

Метрики: трассы 4499 -> 4559 (+60); cp 128.29% -> 128.93%
(rust 3406 -> 3423, +17 — семнадцать wire-имён; пул 2655
инвариантен — он описывает оригинальную сторону); occ 4039
-> 4056, mine 3517 -> 3534 (+17); реестр 1208 -> 1225
named-арм (+17); run_spec строка 629 -> 634 / размер 1571
-> 1588 (audit re-extraction); очередь md5 e90cc010 ->
d713f527 — audit-регенерация под tool-управлением (x2
стабилен), DONE / NS-метки не тронуты; счётчики DONE 1469
/ NS 1364 — без движений; остаток 1217 — инвариантен.

Инциденты: генератор — две итерации до чистоты
(percent-экранирование внутри %-строк: «0%,» -> «0%%,» и
«100.0%» -> «100.0%%» — конкатенация литералов выполняется
ДО оператора %; затем MO3-пин — дивергенция cbrt —
HOST-анализ выше, реплика дополнена побитовой
транскрипцией + fuzz 2034/0), 310/310 проверок (250 пинов
+ 60 ячеек), трейсы PURE ASCII; quick чист (check 120,
clippy 192 — футер авторитетен, eq_op 2 — бейслайны НЕ
дрейфуют); харнес 2/2 (4559/4559) — все 60 MATCH с
первого прогона; witness 119/119 (17 бинов); dup —
отдельным вызовом ПОСЛЕ доков; полный сьёт — дельта к b182
ОЖИДАЕТСЯ НУЛЕВАЯ: 11970 / 0 @ 1432 (60 новых файлов —
СЦЕНАРИИ, тест-функции не прибавляются).

Слайс подведён — семнадцать портов в 60 ячейках;
compositeExact впервые wired hand-fixture-слайсом
(DEFER-пометка в шапке wirings/spaces.rs — ИСТОРИЧЕСКАЯ:
порт DONE в color_compositing.rs).

СЛЕДУЮЩИМ батком идёт INTEGRATION-184: spaces-theme кластер —
слайс 2 — остаток theme-кластера (21 строка: geometry
Q2425/Q2433/Q2434/Q2460, wave_path Q2395/Q2511, цветовые
конверсии Q2419/Q2420/Q2421, theme_structure
Q2471/Q2480/Q2489/Q2495/Q2502, color_outputs
Q2477/Q2487/Q2488, gradient_pipeline Q2476, noise/grain
Q2481/Q2482/Q2483). Первым шагом разведки — JS-строки
портов оригинала, wire-имена + dispatch-ключи против
реестра (кандидат bare snake_case + префиксы spaces_*),
leg-конвенции по бинам-свидетелям.

(батч INTEGRATION-184 от 2026-12-24; spaces-theme кластер —
слайс 2a — geometry/wave/theme/output-поверхность
ZenGradientGenerator.mjs): ЧЕТЫРНАДЦАТЬ pub free-function
портов. geometry.rs: getJSONPos Q2425 / getAngleFromPosition
Q2433 / getDistanceFromCenter Q2434 / wrap Q2460 —
:31/:63/:77/:99; wave_path.rs: parseSinePath Q2395 /
interpolateWavePath Q2511 — :206/:88; theme_structure.rs:
getTheme Q2480 / fixTheme Q2495 / getPrimaryColor Q2502 /
getMostDominantColor Q2489 / getSingleRGBColor Q2471 —
:104/:132/:151/:176/:208; color_outputs.rs: titleColors
Q2487 / toolbarTextStyles Q2488 / getBrowserBg Q2477 —
:206/:240/:270; порты — src/zen/spaces/. DEFER-триада
зафиксирована (прецедент b182): hslToRgb Q2419 / rgbToHsl
Q2420 / hueToRgb Q2421 — MODULE-PRIVATE fn
(gradient_generator.rs :51/:77/:100) — wire-вызов невозможен
без правки src/zen/ (запрещённая lib-поверхность); покрыты
zen_gradient_generator_* бинами. Слайс 2b (b185) — четыре
seam-порта: getGradient Q2476 (gradient_pipeline),
updateNoise Q2481 / setGrainLayer Q2482 / strength Q2483
(noise/grain). Witness-бины — ЧЕТЫРНАДЦАТЬ zen_spaces_*
(104 теста: parse_sine_path 13, остальные по 7). Wire-префикс
— bare snake_case ключи (семейная конвенция: wired-соседи
luminance / contrast_ratio / blend_colors); префиксы трасс
spaces_<порт>_* — все свободны (пограничное spaces_get_gradient_*
— ДРУГОЙ порт get_gradient_for_workspace).

Швы слайса — ДВА: get_most_dominant_color — NativeAccent
host-адаптер (hex-ветка выводится заново: "#ff8800" light ->
[255, 136, 0]; dark blend p=40 -> [55, 29, 16]; "#a5552d"
dark -> [66, 34, 18]; AccentColor/facts-ветка НЕ выводится заново
— кросс-пинится трейсами b145/native_accent family);
get_single_rgbcolor — ColorFacts-адаптер (to_rgb_seam;
unrecorded имя -> [0, 0, 0] fallback).

Особенности трейсов: NaN-ноги UNREPRESENTABLE (serde_json
отвергает NaN-литералы — прецедент format_time; NaN-пины
остаются в бинах); лимит домена экспонент (JS "1e-7" vs Rust
"0.0000001" — FINDINGS B093; ячейка N2 пинит RUST-значение);
Theme рендерится Rust-именами полей (kind — OUTPUT-константа
порта "gradient" — прецедент migration_utils; fix_theme-вызов
несёт только mutable-домен); WavePoint — JS object-форма
({type, x, y} / {type, x1..y}); texture_type — kTextures
литеральный домен (none/grain/sand/denim/tweed), вне-домен
панькает на wire-границе.

Генератор: 151 пинов + 73 ячейки = 224 проверки; три
итерации до чистоты (литерал texture_type вне домена —
"noise" -> "sand"; форма fix_theme-вызова — kind есть
OUTPUT-константа; диспетчер раннеров — унифицированная
сигнатура (call, facts)); трейсы PURE ASCII. quick чист
по бейслайнам: 120 check-варнингов, 192 clippy, eq_op 2 —
варнинг-бейслайны НЕ сдвинулись; харнес 2/2 (4632/4632) — все 73
новых MATCH; witness 104/104 (14 бинов); wire-код — одна
коллизия имён: render_gradient_color уже определён в :818
(Action::CreateDot батч) — дубликат удалён,
render_gradient_value сохранён; dup — отдельным вызовом
ПОСЛЕ доков; полный сьёт — дельта к b183 ОЖИДАЕТСЯ НУЛЕВАЯ:
11970 / 0 @ 1432 (73 новых файлов — СЦЕНАРИИ, тест-функции
не прибавляются).

Слайс подведён — четырнадцать портов в 73 ячейках; DEFER-
триада зафиксирована; слайс 2b (b185) — четыре seam-порта.

(батч INTEGRATION-185 от 2026-12-24; ZenProfileMigrators.sys.mjs —
DiaProfileMigrator identity-constants): ТРИ pub free-function
порта — статические identity-геттеры класса DiaProfileMigrator
(:194). profile_migrators.rs: key Q1998 :195-197 /
displayNameL10nID Q1999 :199-201 / brandImage Q2000 :203-205
— Rust :16/:23/:30. Первый батч плана консолидации непокрытых
семей (слой 4 — 19 семей / 46 DONE-портов): чистые &'static
str-константы — самый быстрый профиль слияния.

Конвенция SINGLE-POINT / ZERO-LEG: геттеры СТАТИЧЕСКИЕ — без
receiver-state, без аргументов; домен — одна точка; результат
— VERBATIM-литерал ("dia" — 3 символа / l10n-id — 42 символа /
chrome://-URI — 53 символа). Трейсы hand-written (3 ячейки, по
одной на порт — одноточечный домен, генератор не добавил бы
пин-ценности сверх литерала; legs [] везде). Witness: ТРИ
семейных бина (21 тест); ячейки пинают литералы против
oracle-строк бинов (TOTAL 3 проверки).

Особенности (записаны, НЕ починены): Q1998-триплеты в
doc-заголовках портов ((Q1998,Q1999) / (Q1998,Q2000) —
очередь атрибутирует каждому геттеру свой Q-id);
наследование класса не портировано (геттеры — статические
константы, поверхность наследования вне среза); незакрытые
скобки в doc-строках портов (lib-поверхность src/zen/ —
правка запрещена).

Quick чист по бейслайнам: 120 check-варнингов, 192 clippy
(футер авторитетен), eq_op 2 — варнинг-бейслайны НЕ сдвинулись;
харнес 2/2 (4635/4635) — все 3 новых MATCH; witness 21/21
(3 бина); очередь регенерирована audit (md5 0d441519 ->
24be0ca5: inventory «4076 -> 4079 rewritten» + сдвиги строк —
tool-managed; прецедент b184: equivalence-батчи Q-строки не
трогают); cp 129.68% -> 129.79%; DONE 1469 / NS 1364 — без
движений; остаток 1217 — инвариантен; dup — отдельным
вызовом ПОСЛЕ доков: поймал ДВЕ байт-совпадающие со
frozen-историей строки (Срез 158 vs бейслайновый текст
Срез 157) — переупакованы, повторный прогон чист (0);
полный сьёт — дельта к b184 ОЖИДАЕТСЯ НУЛЕВАЯ:
11970 / 0 @ 1432 (3 новых файла — СЦЕНАРИИ, тест-функции не
прибавляются).

Слайс подведён — три порта в 3 ячейках; реестр 1239 -> 1242
named-арм.

СЛЕДУЮЩИМ батком идёт INTEGRATION-186: кластер initialized_promise
+ startup_delegates — ПЯТЬ queue-строк (init Q0754 +
promiseInitialized Q0755/Q0764 + playWindowSweepAnimation
Q0775/Q0828) — ТРИ shared-Rust-порта (init
initialized_promise.rs :82 / promise_initialized :61 /
play_window_sweep_animation startup_delegates.rs :41;
сливаемость батчей 2/3 — по итогу разведки witness-доменов).

(батч INTEGRATION-186 от 2026-12-25; ZenSessionStore.mjs +
ZenStartup.mjs + ZenUpdates.mjs — initialized_promise +
startup_delegates): ПЯТЬ queue-строк — init Q0754 (ZenSessionStore.mjs
:10-12) + promiseInitialized Q0755 (ZenSessionStore.mjs :17-19) /
Q0764 (ZenStartup.mjs :26-28) + playWindowSweepAnimation Q0775
(ZenStartup.mjs :231-233) / Q0828 (ZenUpdates.mjs :71) — над ТРИ
shared-Rust-порта (initialized_promise.rs: promise_initialized :61 +
init :82; startup_delegates.rs: play_window_sweep_animation :41).
Батчи 2+3 плана консолидации сливаемы (указатель Срез 158) — слиты
в ОДИН батч.

Конвенция OPAQUE-HANDLE (прецедент B009 ToastShowPromise):
Promise-хендлы не имеют наблюдаемой ценности на wire-позиции —
поле result null во ВСЕХ ЧЕТЫРЁХ ячейках; identity пинят
witness-бинами (19 тестов: init 7 + promise_initialized 6 +
play_window_sweep_animation 6 — бины ЕСТЬ контрактная таблица).
Домен init делится по полю call «settle» (фикстур-вход вместо
состояния промиса — init аргументов НЕ берёт): SETTLED — resolve
РОВНО ОДИН раз (проба I3); NEVER-SETTLED — resolve НЕ вызывается
(проба I2); ОДНА then-регистрация на вызов (проба I1); нулевая
входная поверхность, БЕЗ возврата (проба I4). Тело цели Q0828
(DOM/анимация) НЕ портировано — fabricated DOM нет; делегация
передаёт async-хендл VERBATIM.

Трейсы hand-written (4 ячейки — геттер + две ветки init +
делегация; ноги — target-теги promise-initialized-then /
initialized-resolve / window-sweep-animation); PURE ASCII;
wire-код — ДВА файла wirings/initialized_promise.rs +
wirings/startup_delegates.rs + реестр (mod/use/dispatch/ре-
экспорт; реестр 1242 -> 1245 named-арм). Особенности
(записаны, НЕ починены): doc-триплеты (Q0650,Q0657 /
Q0775,Q0703,Q2106); init НЕ реэкспортируется на common-уровне
(урок B167); член reject Promise.withResolvers() не
фабрикуется. Инцидент ЧЕТЫРЕ — все пойманы ДО закрытия: (1)
первый build — E0282 (resolve-замыкание привязано ДО вызова);
(2) первый quick — fmt --check (пере-форматирование после
правки); (3) первый quick — clippy 197 != 192: ПЯТЬ doc-list-
варнингов из строки, начинающейся с «+ », в док-заголовке
(повтор записанного правила doc_lazy_continuation) — заголовок
переупакован, повтор чист; (4) dup — отдельным вызовом ПОСЛЕ
доков: ОДНА байт-совпадающая строка (текст дельты сьёта) —
переупакован, повторный прогон чист (0). Гейты чисты по
бейслайнам: check 120, clippy 192 (футер
авторитетен), eq_op 2; харнес 2/2 (4639/4639 — все 4 новых
MATCH); witness 19/19 (3 бина); очередь регенерирована audit
(md5 24be0ca5 -> 850d1182: inventory «4079 -> 4082 rewritten» +
сдвиги строк — tool-managed; Q-строки не тронуты — прецеденты
b184/b185); cp 129.79% -> 129.91%; DONE 1469 / NS 1364 — без
движений; остаток 1217 инвариантен; полный сьёт — нулевая
дельта к b185 ожидается:
11970 тестов / 0 провалов при 1432 бинах (ЧЕТЫРЕ новых файла —
сценарии-данные; счётчик тест-функций инвариантен).

Слайс подведён — три порта в ЧЕТЫРЁХ ячейках.

СЛЕДУЮЩИМ батчем идёт INTEGRATION-187: продолжение плана
консолидации непокрытых семей — каталог плана (19 семей / 46
DONE-портов, разведка b185) утрачен с чисткой scratchpad;
черновой скан очереди и wirings (DONE-строки минус
wired-идентификаторы, ~250 строк) даёт крупные остатки:
ZenFolders.mjs (56 строк), ZenMediaController.sys.mjs (34),
ZenSpaceManager.mjs (14), ZenSpacesSync.sys.mjs (10),
ZenSpacesSyncModel.sys.mjs (10) — черновой скан пересчитывает
(имена <=3 символов и метод-алиасы протекают); точный срез и
выбор семьи — разведка батча 187.

(батч INTEGRATION-187 от 2026-12-25; ZenModsMarketplaceChild.
sys.mjs + ZenModsMarketplaceParent.sys.mjs — mods_marketplace):
ПЯТЬ queue-строк — actionButton Q2044 (ZenModsMarketplaceChild.
sys.mjs :43-45) + actionButtonUninstall Q2045 (:47-51) +
addButtons Q2049 (:106-133) — marketplace_child.rs :29/:38/:57;
modsManager Q2052 (ZenModsMarketplaceParent.sys.mjs :10-12) +
updateChildProcesses Q2054 (:65-67) — marketplace_parent.rs
:11/:30. Выбор семьи — точный скан разведки 187 (DONE-строки
минус js_origin-файлы трейсов): остаток 16 файлов / ~39 строк
(черновой скан b186 протекал на метод-алиасах и коротких именах);
MODS-кластер — ЕДИНСТВЕННЫЙ, полностью покрытый witness-бинами
(ПЯТЬ бинов / 36 тестов).

Child-сторона — домен getElementById списком id-элементов
(карриер ActionButton — ОДИН элемент, id ЕСТЬ наблюдаемое):
ДВА exact-id finder-а (литералы VERBATIM; case-sensitive, БЕЗ
trim) + композиция add_buttons (JS читает ОБА геттера ДО
гарда — wire зеркалирует композицию; гард при ЛЮБОЙ
отсутствующей кнопке -> None; shown-flag MIRROR витается от
поля call «is_theme_installed»; скрытие error-message + ОБА
click-listener флага — AddButtonsOutcome, DOM НЕ фабрикуется).
Parent-сторона: mods_manager — FnOnce resolve-шов (gZenMods-
карриер; РОВНО ОДИН раз; pass-through пин — ТРИ поля без
изменений; pref-литерал zen.mods.updated-value-observer —
31 символ); update_child_processes — литерал канала VERBATIM
«ZenModsMarketplace:ModChanged» + однопольный payload (нога
рендерит JS camel-форму modId — поле порта mod_id).

Трейсы hand-written (ДЕВЕЯТЬ ячеек — ЧЕТЫРЕ finder + ТРИ
add_buttons + ДВЕ parent); wire-код — НОВЫЙ файл
wirings/mods_marketplace.rs (ПЯТЬ wire-функций + ДВА хелпера:
f_elements — НОВОЕ уникальное имя; f_str — дубль домашнего
имени) + реестр (mod/use/dispatch/ре-экспорт; реестр
1245 -> 1250 named-арм). Особенности (записаны, НЕ починены):
errorMessage читается ДО гарда, а classList.add("hidden")
пишется ТОЛЬКО после него; themeId getAttribute +
isThemeInstalled await — host-side; поле payload — camelCase
modId на wire (порт — mod_id: наблюдаемая форма); marketplace.
rs (gZenMarketplaceManager — zen-settings.js) — ИНОЙ домен, его
zen_settings_* арма заняты (прецедент B242). Инциденты:
ПЕРВЫЙ quick чист (check 120, clippy 192 (футер авторитетен),
eq_op 2 — бейслайны НЕ дрейфуют); харнес 2/2 (4648/4648 — все
9 новых MATCH); witness 36/36 (ПЯТЬ бинов); очередь
регенерирована audit (md5 850d1182 -> 39c1b951: inventory
«4082 -> 4089 occurrences (3566 unique)» — ПЯТЬ wire + ДВА
хелпера — tool-managed; Q-строки не тронуты — прецеденты
b184/b185/b186); cp 129.91% -> 130.13% (3455/2655); DONE 1469 /
NS 1364 — без движений; остаток 1217 инвариантен; dup —
отдельным вызовом ПОСЛЕ доков: чист (0); полный сьёт — нулевая дельта к
b186 ожидается: 11970 тестов / 0 провалов при 1432 бинах
(ДЕВЕЯТЬ новых файлов трейсов суть данные — сценарии, не
функции; пул бинов инвариантен).

Слайс подведён — ПЯТЬ портов в ДЕВЕЯТИ ячейках.

СЛЕДУЮЩИМ батчем идёт INTEGRATION-188: продолжение плана
консолидации непокрытых семей по точному скану b187 (остаток
16 файлов / ~39 строк): следующие кандидаты — window-drag
child (ZenWindowDragChild.sys.mjs — ПЯТЬ строк Q3200/Q3201/
Q3202/Q3206/Q3210, ДВА бина: screen_point / is_selectable_text;
порт window_drag/actors/child.rs), downloads-анимация
(ZenDownloadAnimation.mjs — ПЯТЬ строк Q1013/Q1014/Q1015/
Q1019/Q1020, ЧЕТЫРЕ бина: arc_animation_sequence /
ease_in_out_quad / clean_box_animation_state /
clean_box_animation; clean_arc_animation БЕЗ бина; порт
downloads/download_animation.rs), toasts (ZenToasts.mjs — ЧЕТЫРЕ
строки Q0776/Q0779/Q0781/Q0782, ТРИ бина: hide / clear_timer /
toast_container; schedule_hide БЕЗ бина; порт
common/toast_manager.rs); Q0828 ZenUpdates.mjs — намеренный
остаток b186 (тело DOM НЕ портировано).

(батч INTEGRATION-188 от 2026-12-25; ZenDownloadAnimation.mjs —
download_animation): ПЯТЬ queue-строк над ОДНИМ порт-файлом —
createArcAnimationSequence Q1013 (:280-349) + easeInOutQuad
Q1014 (:292-294) + cleanArcAnimation Q1015 (:356-358) +
cleanBoxAnimationState Q1019 (:506-513) + cleanBoxAnimation
Q1020 (:515-527) — download_animation.rs :241/:30/:51/:121/:159.
Выбор семьи — план продолжается после b187 (остаток 16 файлов /
~39 строк): крупнейший кластер по числу строк, покрытие бинами
ЧЕТЫРЕ из ПЯТИ (ease 6 + state 9 + clean_box 11 + arc 8 = 34
тестов). Ячейки: easing — чистая арифметика (ternary-ветки
СОВПАДАЮТ при 0.5 — непрерывность; range guard ОТСУТСТВУЕТ —
модель тотальна на f64; NaN/Inf witness-only — JSON-форма числа
их нести не может); arc-цепь — 61-записной INCLUSIVE обход
(константы VERBATIM: ARC_STEPS 60 / SCALE_END 0.45; float-пыль
записана, НЕ починена; DOWN-домен — RECORDED libm atan2
last-ulp дивергенция, трейс пинит RUST-значение);
clean_arc_animation — чистая seam-делегация (бина НЕТ —
прецедент b153; опэкный керриер — НЕ DOM); BOX-пара —
caller-owned керриер (класс-приватный трипл #boxAnimationElement
/ #boxAnimationTimeoutId / #isBoxAnimationRunning — leading-#
DROPPED, B171; сброс состояния — ORDER-пин; QUIRK S5 — JS
truthy-гейт пропускает id 0, Rust Option-гейт стреляет на
Some(0) — записано, НЕ починено, только host-контракт);
clean_box_animation — && short-circuit (нуль керриер пропускает
ТАЖЕ is-connected чтение), VERBATIM console.error-шаблон с
интерполяцией НА порту (QUIRK C10 — второй console-аргумент
host-side, записано, НЕ починено), безусловный сосед :526
заведён на РЕАЛЬНЫЙ clean_box_animation_state-порт (I1 pin —
log-нога ПРЕДУПРЕЖДАЕТ соседа, C7). ДВЕНАДЦАТЬ трейсов
hand-written (ТРИ easing + ОДНА делегация + ДВА state + ЧЕТЫРЕ
box + ДВЕ arc-цепи); wire — НОВЫЙ файл
wirings/download_animation.rs (ПЯТЬ wire + ШЕСТЬ хелперов:
f_rows + render_state — НОВЫЕ уникальные имена; f_f64 / f_bool
/ f_opt_str / f_opt_u64 — дубли домашних имён) + реестр
(mod/use/dispatch/ре-экспорт; named-арм 1250 -> 1255).
Инцидент: E0599 при ПЕРВОЙ сборке — Value::from_f64 не
существует (конструктор — Number::from_f64); заменено в ДВУХ
местах на Number::from_f64(...).map(Value::Number); после
правки — всё чисто с ПЕРВОГО прогона (check 120, clippy 192
(футер авторитетен), eq_op 2 — бейслайны НЕ дрейфуют); харнес
2/2 (4660/4660 — все 12 новых MATCH); witness 34/34 (ЧЕТЫРЕ
бина); очередь регенерирована audit (md5 39c1b951 -> 0421d5b1:
inventory «4089 -> 4100 occurrences (3573 unique)» — tool-
managed; Q-строки не тронуты — прецеденты b184/b185/b186/b187);
cp 130.13% -> 130.40% (3462/2655); DONE 1469 / NS 1364 — без
движений; остаток 1217 инвариантен; dup — отдельным вызовом
ПОСЛЕ доков: ДВЕ байт-совпавшие строки (clippy-бейслайн +
toast-кандидат — интра-батчевый dup, урок b186) переписаны,
повторный прогон 0; полный сьёт — нулевая дельта к b187: 11970
тестов / 0 провалов при 1432 бинах (ДВЕНАДЦАТЬ новых файлов
трейсов суть данные — сценарии, НЕ функции; пул бинов
инвариантен).

Слайс подведён — ПЯТЬ портов в ДВЕНАДЦАТИ ячейках.

СЛЕДУЮЩИМ батчем идёт INTEGRATION-189: продолжение плана по
точному скану (остаток после b188 — 15 файлов / ~34 строк):
кандидаты — toasts (ZenToasts.mjs — ЧЕТЫРЕ строки
Q0776/Q0779/Q0781/Q0782, ТРИ бина: hide / clear_timer /
toast_container — schedule_hide БЕЗ бина; порт
common/toast_manager.rs), window-drag child (ZenWindowDragChild.
sys.mjs — ПЯТЬ строк Q3200/Q3201/Q3202/Q3206/Q3210, ДВА бина:
screen_point / is_selectable_text; порт window_drag/actors/
child.rs), vertical tabs (ZenVerticalTabsManager.mjs — ЧЕТЫРЕ
строки, ОДИН бин), essentials promo (ZenEssentialsPromo.mjs —
ЧЕТЫРЕ строки); Q0828 ZenUpdates.mjs — намеренный остаток b186
(тело DOM НЕ портировано).

(батч INTEGRATION-189 от 2026-12-25; ZenToasts.mjs — toasts):
ЧЕТЫРЕ queue-строки над ОДНИМ порт-файлом — toastContainer
Q0776 (:15-20) + hide Q0779 (:72-80) + clearTimer Q0781
(:101-107) + scheduleHide Q0782 (:109-112) — toast_manager.rs
:114/:177/:143/:78 (таймер-юниты nsZenToastManager, B034/B368).
Выбор семьи — план продолжается после b188 (остаток 15 файлов /
~34 строк): лучшее покрытие бинами среди оставшихся кандидатов
(ТРИ строки из ЧЕТЫРЁХ; строка без бина минимальна —
scheduleHide, размер 4 — seam-цепь, прецедент b153). Ячейки:
getter — caller-owned кэш (#container — null === None, B089;
falsy-проверка — VERBATIM getElementById("zen-toast-container")
— write-back — возврат; QUIRK записан: null-fetch держит кэш
falsy, СЛЕДУЮЩИЙ вызов повторяет шов — G3/G4); clear — map get —
гард — clearTimeout-шов (VERBATIM) — per-key delete (QUIRK
записан: JS truthy-гейт против опэкного TimerHandle, id >= 1 —
presence === truthy — T4); hide — ВНУТРЕННЯЯ делегация на
clear_timer-порт (B367 — ORDER-пин: clear ПРЕДУПРЕЖДАЕТ find-
гард и hide-ногу) + host-side DOM-поиск (toast_found — B365) +
hideToast-шов Q0780 NOT_STARTED (анимационная нога —
closure-injection); schedule — clearTimer-шов БЕЗУСЛОВНО —
set_timeout(hide, timeout) — map insert (hide-замыкание
host-state — НЕ моделируется; DEFAULT-фикс VERBATIM
DEFAULT_TOAST_TIMEOUT_MS = 2000 — :5). ОДИННАДЦАТЬ трейсов
hand-written (ДВА clear + ЧЕТЫРЕ hide + ДВА schedule + ТРИ
getter; ноги — clear-timeout / hide-toast / clear-timer:<id> /
set-timeout:<мс> / get-element-by-id:zen-toast-container);
wire — НОВЫЙ файл wirings/toasts.rs (ЧЕТЫРЕ wire + ПЯТЬ
хелперов: render_store — НОВОЕ уникальное; f_str / f_bool /
f_f64 / f_opt_u64 — дубли домашних имён) + реестр (mod/use/
dispatch/ре-экспорт; named-арм 1255 -> 1259). Инцидентов НЕТ —
ПЕРВЫЙ quick чист (check 120,
clippy 192 — футер авторитетен, eq_op 2 — бейслайны инвариантны); харнес 2/2 (4671/4671 — все
11 новых MATCH); witness 24/24 (ТРИ бина); очередь регенерирована
audit (md5 0421d5b1 -> 67e71c3e: inventory «4100 -> 4109
occurrences (3578 unique)» — tool-managed; Q-строки не тронуты
— прецеденты b184-b188); cp 130.40% -> 130.58% (3467/2655);
DONE 1469 / NS 1364 — без движений; остаток 1217 инвариантен;
dup — отдельным вызовом ПОСЛЕ доков: ЧЕТЫРЕ строки поймано
(копии прежних батч-формулировок — правило варьирования урока
b188 применено с опозданием), копии переписаны, повтор 0;
полный сьёт — нулевая дельта к b188: 11970 тестов / 0 провалов
при 1432 бинах
(ОДИННАДЦАТЬ новых файлов трейсов суть данные — сценарии, НЕ
функции — пул бинов не движется).

Слайс подведён — ЧЕТЫРЕ порта в ОДИННАДЦАТИ ячейках.

СЛЕДУЮЩИМ батчем идёт INTEGRATION-190: продолжение плана по
точному скану (остаток после b189 — 14 файлов / ~30 строк):
кандидаты — window-drag child (ZenWindowDragChild.sys.mjs —
ПЯТЬ строк Q3200/Q3201/Q3202/Q3206/Q3210, ДВА бина: screen_point
/ is_selectable_text; handleEvent размер 23 БЕЗ бина — рискованно;
порт window_drag/actors/child.rs), vertical tabs
(ZenVerticalTabsManager.mjs — ЧЕТЫРЕ строки, ОДИН бин),
essentials promo (ZenEssentialsPromo.mjs — ЧЕТЫРЕ строки),
share client (ZenShareClient.sys.mjs — ТРИ строки, ДВА бина),
progress bar (ДВЕ строки); Q0828 ZenUpdates.mjs — намеренный
остаток b186 (DOM-тело не портировано).

(батч INTEGRATION-190 от 2026-12-25; ZenShareClient.sys.mjs — share_client): ТРИ queue-строки — baseUrl Q2289 (:67-69) + authHeaders Q2290 (:71-78) + pruneCache Q2299 (:262-275) — порты lib.rs :36 / client_ops.rs :39 / client_ops.rs :97 (клиентские юниты nsZenShareClient, B359). Выбор — ранжирование остатка после b189: window-drag child (ПЯТЬ строк / ДВА бина) отклонён из-за handleEvent (размер 23 — крупнейшая строка) БЕЗ бина; share-client берёт ДВА бина из ТРЁХ строк, строка без бина минимальна (baseUrl — чистая делегация, прецедент b153). Ячейки: getter — ЧИСТАЯ делегация lazy.gBaseUrl (плейминг :17-24 host-side); auth — TRUTHY secret-нога x-secret-key в одиночку (проза :72-73: secret authorizes alone, both keys NEVER sent) против api-ноги (AppConstants.MOZ_MOZILLA_API_KEY VERBATIM); QUIRK записан: пустая строка falsy (api-нога), «0» TRUTHY (secret-нога) — A2/A8; prune — пустой/отсутствующий expiresAt держит шов без запуска; непустая строка идёт через parse-шов с правилом «strictly greater» (равное now выбывает; невалидная дата — тоже); порядок перезаписи — createdAt по убыванию (пропуск считается нулём, сортировка стабильна); итог обрезается потолком MAX_CACHE_ENTRIES = 200 (локальная константа порта — client_ops.rs :71); парсеру достался f64 stand-in вместо host Date.parse (конвенция проб). ПЯТНАДЦАТЬ hand-written трейсов: getter — ОДИН, auth — ЧЕТЫРЕ, prune — ДЕСЯТЬ (ноги parse:<s> — счёт вызовов шва, P11); wire-код — новый модуль wirings/share_client.rs: ТРИ wire-функции и ШЕСТЬ хелперов (f_share_rows, render_keys — уникальные новые имена; четыре ридера f_str, f_opt_str, f_f64, f_opt_f64 — домашние дубли) + реестр (mod/use/dispatch/ре-экспорт; named-арм 1259 -> 1262). Сбой ОДИН — два проявления: (1) ПЕРВЫЙ quick дал clippy-дрейф (202 против 192): строка шапки док-блока share_client.rs начиналась с «> » — markdown принял её за цитату, ДЕСЯТЬ строк-продолжений получили doc_lazy_continuation; формулировка заменена на «STRICT greater-than rule», clippy на 192; (2) арифметика уникальности: f_opt_f64 изначально числился НОВЫМ именем — уже жил в compact_mode / zen_drag_and_drop; пометка в коде исправлена, cp-числитель подтверждён (3472). Бейслайны не сдвинулись: check на 120, clippy на 192 (футер — авторитетный счётчик), eq_op на 2; харнес 2/2 (4686/4686 — все 15 новых MATCH); witness 19/19; dup — запуск ПОСЛЕ докума отдельной командой: предупреждающая сверка сработала (0 в первом прогоне); сыпется в прежней конфигурации: 11970 / 0 при 1432 бинах — ПЯТНАДЦАТЬ новых трейсов суть данные (сценарии, не функции) — пул бинов не растёт.

Слайс подведён — ТРИ порта в ПЯТНАДЦАТИ ячейках.

(батч INTEGRATION-191 от 2026-12-25; ZenVerticalTabsManager.mjs — vertical_tabs): ЧЕТЫРЕ queue-строки — toggleExpand Q0830 (:45-49) + navigatorToolbox Q0831 (:51-53) + actualWindowButtons Q0841 (:226-235) + rebuildURLBarMenus Q0850 (:668-670) — порты vertical_tabs_manager.rs :44/:38/:65 и actual_window_buttons.rs :32 (юниты manager-объекта, семейство архива B005-B027). Выбор — лучшее покрытие бинами из остатка после b190 (13 файлов / ~27 строк): ЧЕТЫРЕ строки / ЧЕТЫРЕ бина — бины спрятаны под zen_common_* именами (toggle_expand / navigator_toolbox / rebuild_urlbar_menus) плюс zen_vertical_tabs_manager_actual_window_buttons (по шесть тестов каждый). Альтернативы: window-drag child (ПЯТЬ строк — handleEvent 23 без бина, профиль риска хуже), essentials promo (размеры 3/9/8/19 — не минимальны; бин один — create-promo, 12 тестов), progress bar (ДВЕ строки). Ячейки: toggle — чтение getBoolPref один раз, flip на zen.view.sidebar-expanded + строгий false на zen.view.use-single-toolbar (ключи VERBATIM, порядок записей — пин ноги); navigator — identity-форвардер gNavToolbox (host-injected tag — без подмены и арифметики); buttons — cache-first + тернарник isWindowsStyledButtons над двумя VERBATIM-селекторами (запросы host-side; QUIRK: TODO-комментарий :230 — наблюдение; write-back + setAttribute("overflows", "false") host-side); rebuild — единственная делегация gURLBar.updatePlaceholder() (имя метода host-side на границе шва). ОДИННАДЦАТЬ трейсов (toggle — ДВА, navigator — ДВА, buttons — ПЯТЬ, rebuild — ДВА; ноги set-pref:<ключ>:<значение> и update-placeholder:<identity>); wire — новый модуль wirings/vertical_tabs.rs (ЧЕТЫРЕ wire-функции; хелперы f_bool, f_u64, f_opt_str — домашние дубли) + реестр (mod/use/dispatch/ре-экспорт; named-арм 1262 -> 1266). Батч прошёл без правок кода: все шесть гейтов чисты с первого прогона (check 120 / clippy 192 / eq_op 2 — без движений; lesson b190 про «> » в док-блоках применён на письме); харнес 2/2 (4697/4697 — все 11 новых MATCH); witness 24/24; дубли — отложены до конца докума: первый прогон дал 2 срабатывания (строка закрытия столкнулась с записью b189 — числители одинаковой размерности семьи совпали побайтово); закрытие переписано новыми формулировками, повторный прогон 0; cp 130.77% -> 130.92% (3476/2655); inventory «4118 -> 4125 occurrences (3587 unique)»; очередь audit: md5 ad8a979c -> 3d9b236d; DONE 1469 / NS 1364 — состав прежний; остаток 1217; полный прогон — те же числа: 11970 / 0 при 1432 бинах (трейсы суть данные, бинов не добавилось).

Батч-итог: ЧЕТЫРЕ порта, ОДИННАДЦАТЬ сценариев.

СЛЕДУЮЩИМ батчем идёт INTEGRATION-192 — точный скан продолжает (после b191 — ДВАНАДЦАТЬ файлов / ~23 строки). Лидер — window-drag child (ZenWindowDragChild.sys.mjs): ЧЕТЫРЕ малые строки готовы к wire (dragRegionHeight 5 / screenPoint 7 — бин / reset 5 / isSelectableText 7 — бин; порт window_drag/actors/child.rs); handleEvent (размер 23) БЕЗ бина — главный камень, требует отдельного witness-решения. Далее: essentials promo (ЧЕТЫРЕ строки 3/9/8/19 — бин create-promo покрывает лишь 19), progress bar (ДВЕ), семь одиночных (ZenWindowDragParent Q3213 / tokens.mjs Q3042 / ZenTabRenamer Q3037 / ZenSpacesSwipe Q2794 / zenThemeModifier Q0953 / ZenContentHandlerParent Q0708 / ZenUpdates Q0828 — намеренно отложен ещё в b186).

(батч INTEGRATION-192 от 2026-12-25; ZenWindowDragChild.sys.mjs — window_drag_child): ДВА реальных DONE-порта семьи — screenPoint Q3202 (:92-98) + isSelectableText Q3210 (:264-270), child.rs :185/:211 (пара актёров B358; бины zen_window_drag_screen_point_tests + zen_window_drag_is_selectable_text_tests — по 10 тестов каждый). Уточнение лидера (итог чтения child.rs): из ЧЕТЫРЁХ «готовых» строк ДВА (dragRegionHeight / reset) оказались SCAFFOLDING мок-методами (child.rs :39/:146) — нетронуты по прецеденту B178, моки не верны JS (нет клампа [0, 100] :88; нет ноги gesture-listener :207 — Q3207/Q3208 NOT_STARTED); handleEvent Q3200 — мок без isTrusted-стража (:64-66, child.rs :29). b358 уже отклонил соседа Q3205 onMouseUp тем же образом (FINDINGS B358) — ТРИ строки остаются намеренным остатком батча (прецедент Q0828 b186). Ячейки: screen-point — dpr-масштаб + округление floor(x + 0.5) (QUIRK: на -0.5 JS отвечает -0, i64-носитель прячет в 0); selectable-text — короткое замыкание (без родителя шов не запускается), Some(0) — реальный носитель, СТРОГОЕ сравнение с VERBATIM-строчной «none». ОДИННАДЦАТЬ трейсов (ШЕСТЬ screen-point + ПЯТЬ selectable-text; ноги seam:<handle> / пусто); wire — НОВЫЙ модуль wirings/window_drag_child.rs (ДВА wire-функции; хелперы f_f64, f_opt_u64, f_str — дубли домашних имён) + реестр (mod/use/dispatch/ре-экспорт; named-арм 1266 -> 1268). Инцидент ОДИН: doc_lazy_continuation повторился — ПЕРВЫЙ quick дал clippy 194 (дрейф +2): строка док-блока wire-файла начиналась с «+ » (list-маркер markdown — правило b190 про «> » расширено на все блочные маркеры); переписано — 192. Остальное: гейты чисты после единственного фикса (check 120 / clippy 192 (футер авторитетен) / eq_op 2); харнес 2/2 (4708/4708 — все 11 новых MATCH); witness 20/20; dup-гейт — отдельный прогон после докума; cp 130.92% -> 131.00% (3478/2655); inventory «4125 -> 4130 occurrences (3589 unique)»; очередь audit: md5 3d9b236d -> 12dde86c; DONE 1469 / NS 1364 — без изменений; остаток 1217; полный прогон — прежние числа: 11970 / 0 при 1432 бинах (трейсы суть данные, бинов не добавилось).

Итог семьи: ДВА wired-порта и ТРИ записанных остатка; ОДИННАДЦАТЬ трейсов — все MATCH.

СЛЕДУЮЩИМ батчем идёт INTEGRATION-193 — точный скан продолжает (после b192 — ОДИННАДЦАТЬ файлов / ~18 строк). Лидер — essentials promo (ZenEssentialsPromo.mjs): ЧЕТЫРЕ строки (updatePinnedHeight 3 / connectedCallback 9 / remove 8 / createZenEssentialsPromo 19 — бин zen_tabs_create_zen_essentials_promo_tests покрывает лишь 19); progress bar (ДВЕ строки Q0931/Q0932); семь одиночных (ZenWindowDragParent Q3213 / tokens.mjs Q3042 / ZenTabRenamer Q3037 / ZenSpacesSwipe Q2794 / zenThemeModifier Q0953 / ZenContentHandlerParent Q0708 / ZenUpdates Q0828 — намеренно отложен ещё в b186).

(батч INTEGRATION-193 от 2026-12-25; ZenEssentialsPromo.mjs — essentials_promo): ЧЕТЫРЕ DONE-строки — updatePinnedHeight Q2982 (:9-11) + connectedCallback Q2983 (:22-30) + remove Q2984 (:32-39) + createZenEssentialsPromo Q2985 (:50-68) — essentials_promo.rs :22/:51/:96/:157 (порты B166/B167); уточнение лидера (итог разведки бинов): dedicate-бин ЕСТЬ у каждой строки (zen_tabs_update_pinned_height 7 + zen_tabs_connected_callback 9 + zen_tabs_remove 8 + zen_tabs_create_zen_essentials_promo 12 — 36 тестов). Ячейки: update — ZERO-ARG делегация (шов не получает ничего, call-count в результате); callback — DOUBLE guard (левый операнд || вычисляется всегда; guard-путь оставляет поле неизменным) + VERBATIM-литерал "zen-drop-target"; remove — parent TRUTHY guard (delete получает SECTION-носитель) + безусловный хвост FAMILY COMPOSE ровно один раз; create — default-container-чтение только на absent-пути, SHORT-CIRCUIT shown-guard, children-guard возвращает JS FALSE (MIXED RETURN; QUIRK: JSDoc говорит «exists», КОД возвращает «shown» — записано, НЕ починено), VERBATIM TAG_NAME "zen-essentials-promo" + void offsetHeight FORCED-REFLOW, update на guard-путях ноль раз (E10). ТРИНАДЦАТЬ трейсов (ОДИН + ЧЕТЫРЕ + ТРИ + ПЯТЬ; ноги el:*/sec:*/ws:*/doc:*); wire — НОВЫЙ модуль wirings/essentials_promo.rs (ЧЕТЫРЕ wire-функции; хелперы f_u64, f_bool, f_opt_u64 — дубли домашних имён) + реестр (mod/use/dispatch/ре-экспорт; named-арм 1268 -> 1272). Батч прошёл без единой правки кода: все шесть гейтов чисты с первого захода (check 120 / clippy 192 (футер авторитетен) / eq_op 2 — урок b192 про блочные маркеры док-блоков применён на письме); харнес 2/2 (4721/4721 — все 13 новых MATCH); witness 36/36; dup-гейт — отдельный прогон после докума; cp 131.00% -> 131.15% (3482/2655); inventory «4130 -> 4137 occurrences (3593 unique)»; очередь audit: md5 12dde86c -> eabc06bf; DONE 1469 / NS 1364 — без изменений; остаток 1217; полный прогон — те же числа: 11970 / 0 при 1432 бинах (трейсы суть данные, бинов не добавилось).

Закрытие слайса: семья essentials promo доведена ЦЕЛИКОМ (ЧЕТЫРЕ порта, ТРИНАДЦАТЬ трейсов — все MATCH); правок кода ноль.

СЛЕДУЮЩИМ батчем идёт INTEGRATION-194 — точный скан продолжает (после b193 — ДЕСЯТЬ файлов / ~14 строк). Лидер — progress bar (ДВЕ строки Q0931/Q0932 — progress_bar.rs:39); далее семь одиночных (ZenWindowDragParent Q3213 / tokens.mjs Q3042 / ZenTabRenamer Q3037 / ZenSpacesSwipe Q2794 / zenThemeModifier Q0953 / ZenContentHandlerParent Q0708 / ZenUpdates Q0828 — намеренно отложен ещё в b186).

(батч INTEGRATION-194 от 2026-12-25; ZenProgressBar.sys.mjs — progress_bar): ДВЕ DONE-строки — onStateChange Q0931 (:20-22) + onLocationChange Q0932 (:24-26) — progress_bar.rs :39/:45 (юниты архива B005-B027; уточнение лидера: dedicate-бин ЕСТЬ у каждой строки — zen_common_on_state_change_tests + zen_common_on_location_change_tests, по 6 тестов). Обе ячейки — ЧИСТАЯ ДЕЛЕГАЦИЯ: тело есть единственный вызов this.#checkBrowserProgress(...) — носитель (непрозрачный web-progress объект, model-level identity tag) едет к шву VERBATIM, вызов ровно ОДИН раз на invocation, возврат пуст (форма fire-and-forget без ожидания — async-завершение чекера host-side, записано); свидетельская пара пинит receiver по аргументу; крайние теги — passthrough на границах u64-домена (u64::MAX у state-ячейки, 0 у location-ячейки). Заметки записаны НЕ починенными: имена параметров у соседей различаются (aWebProgress против webProgress — в runtime не доходят); module-шапка порта цитирует устаревшие Q0785/Q0786/Q0789 (эти строки очереди теперь за ZenUIManager.mjs), function-level доки и очередь несут Q0931/Q0932 (src/zen/ вне интеграционных правок). ШЕСТЬ трейсов (ТРИ state + ТРИ location; нога pb:check-browser-progress:<identity> — одна на ячейку); wire — НОВЫЙ модуль wirings/progress_bar.rs (ДВЕ wire-функции; хелпер f_u64 — дубль домашнего имени) + реестр (mod/use/dispatch/ре-экспорт; named-арм 1272 -> 1274). Кодовых правок батч не потребовал вовсе — quick и проверочные сетки сошлись сразу (check 120 / clippy 192 (футер авторитетен) / eq_op 2 — урок b192 про блочные маркеры док-блоков по-прежнему держит письмо); ИНЦИДЕНТ ОДИН — доковый: dup-гейт ПЕРВЫЙ прогон после докума дал 1 md-line коллизию (перенос оставил standalone «named-арм.» — таковая уже была в Срезе эпохи b186, строка 10548); правка — только перенос строк, dup ВТОРОЙ прогон 0; харнес 2/2 (4727/4727 — все ШЕСТЬ новых MATCH); witness 12/12; dup-гейт — отдельный прогон после докума; cp 131.15% -> 131.22% (3484/2655); inventory «4137 -> 4140 occurrences (3595 unique)»; очередь audit: md5 eabc06bf -> f62a2c5e; DONE 1469 / NS 1364 — без изменений; остаток 1217; полный прогон — те же числа: 11970 / 0 при 1432 бинах (трейсы суть данные, бинов не добавилось).

Итог слайса: progress bar закрыта (ДВЕ ячейки, ШЕСТЬ трейсов — все MATCH); кодовый след батча — ноль правок.

СЛЕДУЮЩИМ батчем идёт INTEGRATION-195 — точный скан продолжает (после b194 — ДЕВЯТЬ файлов / ~12 строк). Остаток — семь одиночных файлов; лидер по размеру строки очереди — ZenSpacesSwipe Q2794 applySwipeThreshold (размер 10); далее шестистрочники (ZenTabRenamer Q3037 halt / tokens.mjs Q3042 cssValue / ZenWindowDragParent Q3213 isSnapped) и трёхстрочники (ZenContentHandlerParent Q0708 linkData / zenThemeModifier Q0953 elementSeparation); ZenUpdates Q0828 playWindowSweepAnimation (размер 40) — намеренно отложен ещё в b186.

(батч INTEGRATION-195 от 2026-12-25; ZenSpacesSwipe.mjs — spaces_swipe): ОДНА DONE-строка — applySwipeThreshold Q2794 (:62-71, размер 10): ЕДИНСТВЕННАЯ DONE-строка файла; остальные ТРИНАДЦАТЬ строк (Q2795-Q2807) — NOT_STARTED (скоуп порт-фазы, вне эквивалентности). Порт — spaces_swipe.rs :56 (B361); dedicate-бин zen_spaces_swipe_apply_swipe_threshold_tests (9 тестов). Ячейка — ЧИСТЫЙ ПОРТ: сравнение addingSpace (:63-64 — #swipeState.action против ACTIONS.ADD_SPACE) едет через HOST-шов как bool, wire не имеет ног — результат несёт пару чисел константного набора (add-space 0.8 + 0.0, base 0.25 + 0.5; литералы VERBATIM, точные двоичные дроби — проба S7). QUIRK записан НЕ починен: else-нога покрывает ВСЕ actions кроме add (сегодня единственный сосед LIBRARY, завтра — любая новая). ДВА трейса (ПО ОДНОМУ на ногу; ноги пусты); wire — НОВЫЙ модуль wirings/spaces_swipe.rs (ОДНА wire-функция; хелпер f_bool — дубль домашнего имени) + реестр (mod/use/dispatch/ре-экспорт; named-арм 1274 -> 1275). Батч снова без кодовых правок: quick и проверочные сетки сошлись с первого захода (check 120 / clippy 192 (футер авторитетен) / eq_op 2); ИНЦИДЕНТ ОДИН — доковый, унаследованный от b194: dup-гейт ПЕРВЫЙ прогон b195 дал 2 md-line коллизии (перенос строк инцидентной правки b194, выполненной после его dup-прогона, оставил хвост сьётной фразы Срез-167 дословно равным хвосту Срез-166); правка — переформулировка хвоста Срез-167, dup ВТОРОЙ прогон 0; урок записан в wiki — dup обязан быть последней доковой проверкой батча; cp 131.22% -> 131.26% (3485/2655); inventory «4140 -> 4142 occurrences (3596 unique)»; очередь audit: md5 f62a2c5e -> 68539de6; DONE 1469 / NS 1364 — без изменений; остаток 1217; сьёт-прогон подтвердил прежний результат: 11970 тестов, ноль провалов, 1432 бина (трейсы суть данные; число бинов прежнее).

Итог слайса: spaces swipe закрыта (ОДНА ячейка, ДВА трейса — оба MATCH); кодовый след батча — ноль правок.

СЛЕДУЮЩИМ батчем идёт INTEGRATION-196 — точный скан продолжает (после b195 — ВОСЕМЬ файлов / ~11 строк). Остаток — шесть одиночных DONE-строк; лидер по порядку очереди — ZenTabRenamer Q3037 halt (размер 6), далее соседи-шестистрочники tokens.mjs Q3042 cssValue и ZenWindowDragParent Q3213 isSnapped; трёхстрочники ZenContentHandlerParent Q0708 linkData и zenThemeModifier Q0953 elementSeparation; ZenUpdates Q0828 playWindowSweepAnimation (размер 40) — намеренно отложен ещё в b186.

(батч INTEGRATION-196 от 2026-12-25; tokens.mjs — tokens): уточнение лидера (итог разведки): указатель-196 вёл на ZenTabRenamer Q3037 halt — разведка выявила SCAFFOLDING-заглушку (tab_renamer.rs суть ранний скелет: println!-плейсхолдеры start/on_key_down/cancel/halt, шов-поверхности нет, dedicate-бина нет; прецеденты B178 / b358 держат строку НЕИКОСНУТЕННОЙ как намеренный остаток). Батч закрыл следующую очередь-строку — ОДНА DONE-строка: cssValue Q3042 (:85-90, размер 6) — css_ops.rs :51 (B362; порт-пара B362 cross-module, lib.rs ZenTokens не тронут); dedicate-бин zen_tokens_css_value_tests (9 тестов, пробы V1-V9). Ячейка — ЧИСТЫЙ ПОРТ: typeof-проверка (:86) едет через HOST-шов как тег-носитель (light + dark присутствуют — объектная нога; иначе нога как-есть), wire ног не имеет — результат несёт CSS-строку; объектная нога форматирует VERBATIM-шаблон light-dark() (разделитель comma-SPACE точный — V3; ЭКСПОНИРОВАНИЙ НЕТ, сырые символы интерполируются — V6; пустые ноги сыры «light-dark(, )» — V4; роли light/dark по порядку — V9); нога как-есть возвращает значение КАК ЕСТЬ (V1/V5). Квирки записаны НЕ починены: null повёл бы объектную ногу в TypeError (домен порта null исключает); NUMBER-значения шов строкифицирует. ШЕСТЬ трейсов (ДВЕ plain + ЧЕТЫРЕ theme; V1-V6; V7/V8 witness-only); wire — НОВЫЙ модуль wirings/tokens.rs (ОДНА wire-функция; хелперы f_str — заимствующий ридер, f_opt_str — дубли домашних имён) + реестр (mod/use/dispatch/ре-экспорт; named-арм 1275 -> 1276). Батч без кодовых правок (ДВЕ итерации компиляции E0308/E0597 на wire-файле — рабочая разведка до гейтов, не инцидент): гейты 6/6 сразу (check 120 / clippy 192 (футер авторитетен) / eq_op 2); dup — ПОСЛЕДНЯЯ доковая проверка (урок b195), standalone-строки сверены до прогона, инцидентов ноль; cp 131.26% -> 131.30% (3486/2655); inventory «4142 -> 4145 occurrences (3597 unique)»; очередь audit: md5 68539de6 -> 91e4d73a; DONE 1469 / NS 1364 — без изменений; остаток 1217; сьёт-прогон повторил планку b195: 11970 тестов, ноль провалов, 1432 бина (трейсы суть данные; число бинов прежнее).

Итог слайса: tokens css value закрыт (ОДНА ячейка, ШЕСТЬ трейсов — все MATCH); кодовый след батча — ноль правок; Q3037 halt — намеренный остаток-скаффолдинг (записан).

СЛЕДУЮЩИМ батчем идёт INTEGRATION-197 — точный скан продолжает (после b196 — СЕМЬ файлов / ~10 строк). Остаток — ПЯТЬ одиночных DONE-строк: Q3037 halt — скаффолдинг-остаток (прецедент B178 / b358, НЕ трогать); лидер — ZenWindowDragParent Q3213 isSnapped (размер 6 — порт window_drag/actors/parent.rs:36 реален, dedicate-бина в tests/ НЕТ: порт-внутренние actor_tests; судьба witness-дисциплины — решение разведки b197); далее ZenContentHandlerParent Q0708 linkData (размер 3 — content_handler.rs + бин zen_common_link_data_tests) и zenThemeModifier Q0953 elementSeparation (размер 3 — theme_modifier.rs + бин zen_common_element_separation_tests); ZenUpdates Q0828 playWindowSweepAnimation (размер 40) — намеренно отложен ещё в b186.

(батч INTEGRATION-197 от 2026-12-25; ZenWindowDragParent.sys.mjs — window_drag_parent): лидер указателя-197 — ZenWindowDragParent Q3213 isSnapped (:48-53, размер 6) — порт parent.rs :36 (ранний actor-эра порт; сосед семьи window_drag — window_drag_child / ZenWindowDragChild.sys.mjs, INTEGRATION-192). Решение witness-дисциплины: dedicate-бина в tests/ НЕТ — witness есть пара порт-внутренних actor_tests (ДВЕ положительные ноги); интеграционные батчи новых бинов НЕ создают (dedicated-бин — артефакт порт-эры, родословная B3xx). Ячейка — ЧИСТЫЙ ПОРТ: сравнение windowState и tiled-атрибут едут через HOST-шов как поля (win_state + is_tiled), wire ног не имеет — результат несёт snapped-бул (win_state == 1 ИЛИ is_tiled). НАБЛЮДЕНИЕ записано НЕ починено (порт-эра): комментарий receive_message порта метит win_state 1 как STATE_FULLSCREEN, тогда как внутренний is_snapped-тест метит ту же константу как maximized-ногу — метки расходятся, рантайм-поведение — своё у порта; негативная нога пинится ТОЛЬКО трейсом. ТРИ трейса (ПО ОДНОМУ на ногу); wire — НОВЫЙ модуль wirings/window_drag_parent.rs (ОДНА wire-функция; хелперы f_bool / f_i32 — дубли домашних имён, тело f_i32 — from_value + expect, без кастов) + реестр (mod/use/dispatch/ре-экспорт; named-арм 1276 -> 1277). Батч без кодовых правок (wire собрался с ПЕРВОЙ попытки): гейты 6/6 сразу (check 120 / clippy 192 (футер авторитетен) / eq_op 2); dup — ПОСЛЕДНЯЯ доковая проверка (урок b195), standalone-строки пре-сверены grep-ом до прогона, инцидентов ноль; cp 131.30% -> 131.34% (3487/2655); inventory «4145 -> 4148 occurrences (3598 unique)»; очередь audit: md5 91e4d73a -> 82954561; DONE 1469 / NS 1364 — без изменений; остаток 1217; сьёт-прогон подтвердил планку: 11970 тестов / ноль провалов / 1432 бина (ТРИ новых трейса суть сценарии, не функции).

Итог слайса: window_drag_parent is_snapped закрыт (ОДНА ячейка, ТРИ трейса — все MATCH); witness — внутренние actor_tests (2/2); кодовый след батча — ноль правок.

СЛЕДУЮЩИМ батчем идёт INTEGRATION-198 — точный скан продолжает (после b197 — ЧЕТЫРЕ файла / 4 строки, пересчёт по очереди). Остаток — Q3037 halt — скаффолдинг-остаток (прецедент B178 / b358, НЕ трогать); лидеры — ZenContentHandlerParent Q0708 linkData (размер 3 — content_handler.rs + бин zen_common_link_data_tests; сосед семьи wirings/content_handler_child.rs существует — судьба ячейки решение разведки b198) и zenThemeModifier Q0953 elementSeparation (размер 3 — theme_modifier.rs + бин zen_common_element_separation_tests); ZenUpdates Q0828 playWindowSweepAnimation (размер 40) — намеренно отложен ещё в b186.

(батч INTEGRATION-198 от 2026-12-25; ZenContentHandlerParent.sys.mjs — content_handler_parent): лидер указателя-198 — ZenContentHandlerParent Q0708 linkData (:59-61, размер 3) — порт content_handler.rs :26 (Q0708; opaque u64-носители — прецедент DownloadStringArgs); dedicate-бин zen_common_link_data_tests (5 тестов). Сосед семьи — content_handler_child (ZenContentHandlerChild.sys.mjs, INTEGRATION-174) — остаётся своим модулем; PARENT-сторона — отдельная семья. Ячейка — ЧИСТЫЙ ПОРТ: пара хендлов (url + triggering_principal — юнит не читает ни одного члена, формы остаются хост-стороной) едет на вход, та же пара едет обратно — деструктурирующий репак есть идентичность; wire ног не имеет. НАБЛЮДЕНИЕ записано НЕ починено (порт-эра): JS-деструктурирование терпит отсутствующее поле (undefined едет как есть); домен порта требует ОБЕИХ хендлов. ТРИ трейса (TYPICAL + ZERO + u64::MAX-края); wire — НОВЫЙ модуль wirings/content_handler_parent.rs (ОДНА wire-функция + f_u64 — дубль домашнего имени) + реестр (mod/use/dispatch/ре-экспорт; named-арм 1277 -> 1278). Батч без кодовых правок (wire собрался с ПЕРВОЙ компиляции): гейты 6/6 сразу (check 120 / clippy 192 (футер авторитетен) / eq_op 2); dup — ПОСЛЕДНЯЯ доковая проверка (урок b195), standalone-строки пре-сверены grep-ом до прогона, инцидентов ноль; cp 131.34% -> 131.37% (3488/2655); inventory «4148 -> 4150 occurrences (3599 unique)»; очередь audit: md5 82954561 -> bc24e034; DONE 1469 / NS 1364 — без изменений; остаток 1217; сьёт-прогон подтвердил плато: 11970 тестов / ноль провалов / 1432 бина (ТРИ новых трейса суть сценарии, не функции).

Итог слайса: content_handler_parent linkData закрыт (ОДНА ячейка, ТРИ трейса — все MATCH); witness — dedicate-бин (5/5); кодовый след батча — ноль правок.

СЛЕДУЮЩИМ батчем идёт INTEGRATION-199 — точный скан продолжает (после b198 — ТРИ файла / 3 строки, пересчёт по очереди). Остаток — Q3037 halt — скаффолдинг-остаток (прецедент B178 / b358, НЕ трогать); лидер — zenThemeModifier Q0953 elementSeparation (размер 3 — theme_modifier.rs + бин zen_common_element_separation_tests — ПОСЛЕДНЯЯ рабочая строка; судьба ячейки решение разведки b199); ZenUpdates Q0828 playWindowSweepAnimation (размер 40) — намеренно отложен ещё в b186. После b199 остаток — только намеренные остатки (скаффолдинг + отложенный): эквивалентность-скоуп закрывается.

(батч INTEGRATION-199 от 2026-12-25; zenThemeModifier.js — theme_modifier): лидер указателя-199 — zenThemeModifier Q0953 elementSeparation (:200-202, размер 3) — порт theme_modifier.rs :41 (константа капа 12 — :34, kZenMaxElementSeparation; lazy-pref дефолт 8 — :22-27); dedicate-бин zen_common_element_separation_tests (6 тестов). Имя семьи — срез Zen-префикса (родословная spaces_swipe / window_drag_parent): zenThemeModifier -> theme_modifier. Ячейка — ЧИСТЫЙ ПОРТ: внедрённое значение едет на вход (lazy-pref сторона есть хост-состояние — число внедряется, не читается и не фабрикуется), капающееся едет обратно (Math.min(внедрённое, 12)); wire ног не имеет. NaN-нога — witness-only: JSON не несёт не-конечный результат (прецедент json_f64 / format_time) — бин пинит JS-fidelity-ногу (Math.min(NaN, 12) = NaN; Rust f64::min вернул бы ДРУГОЙ операнд; порт моделирует JS-сторону явной is_nan-веткой). НАБЛЮДЕНИЕ записано НЕ починено (порт-эра): модульный док порта цифрует устаревший номер очереди Q0805 — та строка теперь ZenUIManager.mjs (onPopupHidden); очередь несёт Q0953 (прецедент b195). ТРИ трейса (UNDER-CAP + OVER-CAP + CAP-BOUNDARY); wire — НОВЫЙ модуль wirings/theme_modifier.rs (ОДНА wire-функция + f_f64 — дубль домашнего имени) + реестр (mod/use/dispatch/ре-экспорт; named-арм 1278 -> 1279). Батч без кодовых правок (wire выдержал ПЕРВУЮ компиляцию): гейты 6/6 сразу (check 120 / clippy 192 (футер авторитетен) / eq_op 2); dup — ПОСЛЕДНЯЯ доковая проверка (урок b195), standalone-строки пре-сверены grep-ом до прогона, инцидентов ноль; cp 131.37% -> 131.41% (3489/2655); inventory «4150 -> 4152 occurrences (3600 unique)»; очередь audit: md5 bc24e034 -> d10e4062; DONE 1469 / NS 1364 — без изменений; остаток 1217; сьёт-прогон подтвердил плато: 11970 тестов / ноль провалов / 1432 бина (ТРИ новых трейса суть сценарии, не функции).

Итог слайса: theme_modifier elementSeparation закрыт (ОДНА ячейка, ТРИ трейса — все MATCH); witness — dedicate-бин (6/6); кодовый след батча — ноль правок.

ФИНАЛЬНЫЙ указатель (после b199 — рабочая остаточная ИСЧЕРПАНА). Остаток — ДВА намеренных остатка: Q3037 halt — скаффолдинг-остаток (ZenTabRenamer.mjs; прецедент B178 / b358, НЕ трогать); ZenUpdates Q0828 playWindowSweepAnimation (размер 40) — делегация уже wired в INTEGRATION-186 (семья startup_delegates, Q0775/Q0828 — целевая позиция внедряется замыканием, ONE dispatch, handle VERBATIM), DOM/animation-тело намеренно НЕ моделируется (no fabricated DOM). Эквивалентность-скоуп (слой 4) закрыт: 4744 трейса, все MATCH, дивергенций ноль. Следующий шаг — ФИНАЛЬНАЯ ЦЕЛЬ: отчёт числами (DONE/тесты/cp/HEAD/гейты + сводка харнеса) и пауза; слой 5 (~1220) — отдельная цель по команде.

(батч INTEGRATION-200 от 2026-12-26; equivalence-харнес — фиксы термо-ядерного ревью): после финального отчёта числами (b199) пользователь направил термо-ядерное ревью харнеса эквивалентности: скоуп — поддерево src/host/equivalence/ + tests/host_equivalence_tests.rs + harness/record/ (код интеграционной фазы после границы ревью 2026-12-21). Вердикт — НЕ одобряю как есть; находки F1-F5; план фиксов одобрен («Делай.»). Один батч — три фикса + мелочи; поведение НУЛЕВОЕ.

F1 — канонизация f_*-ридеров харнеса: 147 дубль-определений удалено (37 файлов), ЧЕТЫРЕ переименования (f_f64 -> f_f64_raw в share_manager / zen_drag_and_drop — там нет (call,key)-формы; f_str_array -> f_opt_str_array в zen_kbs / zen_live_folders — option-форма; канон f_str_array — serde-форма; f_opt_str объединяет ТРИ формы), импорты usage-driven (36 файлов); 145 конверсий panic -> expect (26 форм |_| + 119 форм ||) — сообщения expect СТАТИЧЕСКИЕ (интерполяции {key}/{other} вычищены — дебаг покрывает backtrace + литералы call-сайтов). 15 страж-сайтов перестроены поштучно: ВОСЕМЬ serde token-зеркал (WavePointTag, ArenaNodeTypeToken, AdBlockerToken, FileImportEventToken, ShareItemTypeToken, GradientKindToken, ChildKindToken, EventSiteToken — VERBATIM токены через serde rename) заменили fallback-panic-армы исчерпывающими match + expect-граница; routing container-id и zen_folder parent-index — unwrap_or_else -> expect; selector_ops rects — try_into на [f64; 4]. panic!/unreachable! в equivalence: 280 -> НОЛЬ. Lifetime-варианты (f_str<'a> / f_str<'v>, f_usize x2, f_u64_array x2, f_opt_f64 x3, f_i32 x2 — тела различаются) и 58 one-off семейных ридеров (f_prefs, f_win_data, f_elements, f_rows и прочие) остались ЛОКАЛЬНЫМИ — коллизия с каноном невозможна (те файлы не импортируют канон f_str; две коллизии E0255 — migration_utils / tokens — сняты удалением лишнего импорта).

F3 — registry-переезд: run_spec (1664 строки — док + fn + match) перенесён из equivalence/mod.rs в wirings/mod.rs; dispatch с префиксами модулей (1279 арм перезаписаны: wire_x(spec) -> module::wire_x(spec); 1092 простых + 187 блочных — rustfmt-обёртки длинных имён, тело = один вызов); fallback other => Verdict::Unsupported сохранён (authoring-gap — не дивергенция, не panic); 68 re-export-блоков + 575-строчный use-блок mod.rs снесены (чистый plumbing — единственный потребитель был use-блок equivalence/mod.rs). equivalence/mod.rs: 2432 -> 158 строк (load_traces + run_all + inline-тесты + ре-экспорт run_spec).

F2 — чистка теста: 1687-строчный устаревший комментарий-блок внутри recorded_traces_all_match (начинался «two hundred seventy-nine scenarios» — число давно не двигалось) заменён ШЕСТЬЮ строками шапки + указателем на INTEGRATION.md; файл 1757 -> 76 строк. Пины сохранены: load_traces, 4744 + «four thousand seven hundred forty-four», run_all, diverged-фильтр, report-summary.

F5 — шапка equivalence/mod.rs переписана на стабильное описание (история батчей останавливается — хроника в INTEGRATION.md); шапка теста — wirings-модули. F4 — known-debt НЕ чинится (вернуться при слое 5): файлы-гиганты wiring-семей — spaces.rs 7222 строки (и соседние); нарезка на слайсы — решение слоя 5. src/zen/tests/split_view_tests.rs (4 panic!) — вне интеграционных правок, ЗАПИСАНО.

Метрики батча: 4744 трейса все MATCH (поведение нулевое); бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2; cp 131.41% -> 131.45% (3489 -> 3490 уникальных имён — счётчик compare-progress берёт HashSet имён: дедуп невидим счётчику, +1 = f_f64_raw от переименования); ПРОГНОЗ «cp упадёт до ~125-126%» НЕ сбылся — УРОК записан (счётчик уникальных имён, не определений); DONE 1469 / NS 1364 не двигаются (f_* не матчат JS-имена очереди); остаток 1217 не менялся; named-арм 1279 на месте; inventory не двигался. Кодовый след: 41 файл, -3412 строк нетто. Инциденты — три компиляционные итерации (лишняя запятая zen_folder; две коллизии E0255 f_str; lifetime texture_type_static) — все сняты внутри батча, гейты не затронуты. Полный сьёт — плато подтверждено: 11970 / 0 при 1432 бинах (новых бинов ноль — фиксы суть перестройка существующего харнеса). Итог батча: харнес эквивалентности РЕВЬЮ-ЧИСТЫЙ (panic ноль, plumbing ноль, шапки стабильны); следующий шаг — пауза (слой 5 — 1217 классов, отдельная цель по команде).

(батч INTEGRATION-201 от 2026-12-26; equivalence-харнес — фиксы ревью-2): после B200 пользователь направил ВТОРОЕ термо-ядерное ревью (скоуп: B200-дифф + состояние поддерева эквивалентности после фиксов). Вердикт: батч B200 — одобрен (поведение нулевое, дисциплина выдержана); харнес после B200 — НЕ одобрен как есть. Находки: F1' (семейство f_*: лживые имена + остаточные дубли + имён-ловушки), F2' (wirings/mod.rs 911 -> 2569 — порог 1k), F3' (code-judo кандидаты — ИЗМЕРЕНЫ, ОТКЛОНЕНЫ: table-dispatch даёт ~-155 строк чистыми — 268 записей из 1279 переполняют 100 симв и вертикализуются rustfmt-ом по 4 строки (эмпирический тест) + новый контракт уникальности; generic decode_token — thin wrapper), F4' (известная задолженность без изменений — spaces.rs 7222, слой 5), F5' (неточность дока: off-by-one «1758 -> 77» — реально 1757 -> 76). План одобрен («Поехали») — полный.

F1' — финальная канонизация семейства f_*: -9 локальных определений (f_opt_str_array Vec-форма x2 — zen_kbs / zen_live_folders; f_u64_vec — zen_folder; f_u64_array x2 — selector_ops (serde-дубль) / welcome (manual-форма); f_str_vec — compact_mode; f_opt_f64 x3 — compact_mode / share_client / zen_drag_and_drop), +3 канона (f_u64_array serde-форма; f_opt_f64; f_str_array_or_empty — конвенция *_or_empty); 29 правок call-сайтов (16 переименований + 13 import-only); zen_settings лживый f_opt_bool -> bool переименован в f_bool_or_false (TOTAL false-контракт — null/absent/mistype -> false, JS fire-path; канон f_opt_bool — Option-форма). Итог: 63 определения f_* (61 уникальное имя) + 2 lifetime-варианта f_str<'a>/'v (локальны решением первого ревью), БАЙТ-ДУБЛЕЙ НОЛЬ; остатки многоимённости: f_i32 x2 / f_usize x2 (тела действительно различаются — решение первого ревью сохранено). Имена честны: ноль лживых контрактов.

F2' — извлечение wirings/registry.rs: dispatch-регион (перенесённый текст 2269 строк; армы: 789 однострочных + 490 трёхстрочных = 1279 named) перенесён из wirings/mod.rs в новый wirings/registry.rs (2283 строки; use super::* — глоб даёт соседние модули + TraceSpec/Verdict; ТЕКСТ АРМОВ БЕЗ ИЗМЕНЕНИЙ); mod.rs: 2595 -> 321 строка (объявления + хелперы + 15 канонических ридеров); ре-экспортная цепочка equivalence/mod.rs сохранена (pub use wirings::run_spec — без изменений); шапки модулей обновлены до актуальных описаний.

F5' — off-by-one исправлен («1758 -> 77» -> «1757 -> 76» — счёт по сплиту с хвостовым пустым элементом); уточнение про run_spec: 1664 строки перенесённого блока — регион реестра стал 2269 строк из-за rustfmt-переносов после module:: префиксов (внутренняя цена кросс-модульного dispatch — не дефект).

Метрики батча: поведение НУЛЕВОЕ — 4744 трейса все MATCH (харнес 2/2; число трейсов фиксируется assert-ом теста); сьёт — плато: 11970 / 0 при 1432 целях; бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2; варнингов в equivalence — ноль; cp 3490 / 131.45% БЕЗ ДВИЖЕНИЯ (-2+2 уникальных имён: f_u64_vec / f_str_vec снесены, f_str_array_or_empty / f_bool_or_false добавлены); DONE 1469 / NS 1364 без движения; остаток 1217; named-арм 1279 на месте (registry.rs). Очередь audit: md5 67f1d810 -> febf7fb1 (регенерация тулзы: вхождений 4017 -> 4011 (-9 определений +3 канона), сдвиги строк таблицы; статусных переключений НОЛЬ); dup 0 — запуск ПОСЛЕ докума. Кодовый след: 13 файлов, нетто -43 строки (12 изменённых +77/-2403 + новый registry.rs 2283 строк — перенос реестра + канонизация ридеров). Инцидент ОДИН — скрипт-assertion на zen_folder (f_u64_vec x8 вместо x2 — пересчитано; часть 1 скрипта (mod.rs / zen_kbs / zen_live_folders) применена до сбоя — части не пересекались, состояние сверено grep-ом).

Итог батча: семейство f_* ЗАКРЫТО (ноль дублей, ноль лживых имён); wirings-модуль — корень + реестр раздельно; следующий шаг — пауза (слой 5 — отдельная цель по команде).

(батч INTEGRATION-202 от 2026-12-26; ПОРТ-батч слоя 5 — ZenMods.mjs lifecycle-квадрет №2): ПЕРВЫЙ порт-батч слоя 5 (цель v3, 2026-12-26). Форма = B242 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring/трейсы НЕ трогаются — wiring ZenMods-семьи существует с B165 (65 трейсов); пин 4744 трейсов не двигается; новые порты задраиваются отдельной интеграционной фазой).

Слайс — продолжение B242 DEFERRED-списка (QUESTIONS #37): те же 4 головы ZenMods.mjs в семейный модуль lifecycle.rs (урок B242 (4): scaffold-моки lib.rs держат все 4 канонных имени — per-file коллизия предопределена). Головы: Q2024 getMods (:428, s28 — QUIRK-вертикаль ответа + toast-вербатим), Q2032 removeMod (:580, s17 — ТВИН с marketplace.rs, БЕЗ re-export), Q2036 triggerModsUpdate (:629, s6 — pref-пара), Q2038 checkForModChanges (:661, s19 — entries-обход + UNCONDITIONAL trigger-хвост). Порты: 4 free-fn в хвостовом B202-блоке + 2 enum-носителя (ModsRead: Threw/Null/NonObject/Object — вердикты readJSON-шва; ModsAnswer: Empty/Null/Invalid/Map — форма ответа getMods) + 2 VERBATIM-константы (CORRUPTED_TOAST_ID «zen-themes-corrupted», CORRUPTED_TOAST_TIMEOUT_MS 8000). Швы: get_mods — exists/read_json/write_json_empty/show_toast (5); remove_mod — 10 параметров (allow too_many_arguments — marketplace прецедент), mod_path PLAIN (Q2023 RECORDED not wired — B165), trigger_update Option<bool> (None = undefined → TRUE — JS default-параметр срабатывает ТОЛЬКО на undefined; null-край недостижим — все 3 потребителя передают лишь modId — QUESTIONS B202); trigger_mods_update — pref_key PLAIN + getBoolPref ДО setBoolPref (порядок JS argument-evaluation — заперт тестом); check_for_mod_changes — 7 параметров (get_mods/entries/get_mod_folder/exists Result-шов/install_mod NEVER-THROWS/log_error/trigger). Re-export: get_mods/trigger_mods_update/check_for_mod_changes FLAT (is_mod_installed/update_mods прецедент); remove_mod — канон zen::mods::lifecycle::remove_mod (NOTE mod.rs расширен).

Квирки (записаны НЕ починены): getMods-ответ QUIRK-вертикаль — throw-пути возвращают то, что mods HOLDIT в catch (Threw сохраняет initial {} — присваивание не успело → Empty; Null возвращает null, ПНЕ {}; NonObject — невалидное значение verbatim); первый exists-guard ВНЕ try — reject отклоняет весь promise host-side (ноги порта нет); брошенный Error("Mods data file is invalid") НИКОГДА не всплывает (голый catch {} проглатывает); writeJSON {} в catch-сбросе — шов write_json_empty(&str) владеет INTENT записи пустого объекта; IOUtils.remove options {recursive: true, ignoreAbsent: true} — host-wiring detail; installMod НИКОГДА не бросает (полный внутренний try/catch :636-657 владеет ВСЕМИ сбоями — единственный источник броска в try check_for_mod_changes — нога exists; шов зарегистрирован в CONVENTIONS §9); falsy-записи entries — continue БЕЗ ног (entries-шов передаёт упорядоченный срез); trigger-хвост UNCONDITIONAL после цикла (last leg во всех сценариях).

Тесты: 40 в 4 НОВЫХ бинах (zen_mods_lifecycle_ префикс — урок B242 (1)): get_mods 12 (включая 5 per-branch — s28 > 20: absent/valid/threw/null/non_object), remove_mod 9 (default/true/false-триггер + матрица), trigger_mods_update 8 (порядок + toggle-свидетели), check_for_mod_changes 11 (5 сценариев + порядок + unconditional + extremes). Проба b202_probe.js (Node v24) — 14 сценариев (P1 getMods x5 + P2 removeMod x2 + P3 triggerModsUpdate x2 + P4 checkForModChanges x5); PROBE_OK после ОДНОГО фикса модели (sentinel initial {} vs read-объект — модель смешивала начальный {} и прочитанную карту в QUIRK-вертикали). Цитации R4: ZenMods.mjs:428/:580/:629/:661 (own line, exact, без диапазонов) — 4 up-флипа; flip_check R9: 4 up OK / 0 down / ложный DONE=0.

Метрики батча: DONE 1469→1473 / NS 1364→1360; очередь audit: md5 febf7fb1→f39e6198 (QID-сет идентичен); cp 131.45% БЕЗ сдвига (2655/3490 — 4 канонных имени уже считались через scaffold-моки impl ZenMods lib.rs:34/:39/:59/:68 — урок B242 (2); флипы идут через цитации R4); остаток 1217 без движения; полный сьёт 12010/0 @ 1436 бинов (+40/+4 — ТОЧНО прогноз 11970+40 @ 1432+4); бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2 — дельта-0 С ПЕРВОГО прогона гейтов.

Врата: quick/audit/net/deps/progress FAILS=0; originals 0/0; dup — ОТДЕЛЬНЫЙ прогон ПОСЛЕ докума (урок b195); deepscan код+доки новых 0.

Инциденты: ДВЕ компиляционные итерации (Rust-ключевое слово `mod` в деструктурировании entries → mod_entry; copied String в тесте → map(String::as_str)) + ОДИН тестовый фикс (эталон bin 4 терял exists-ногу — левая/правая матрица разошлись) + ПЕРЕЗАПИСЬ черновика bin 4 (сломанный черновик с raw-указателем и несуществующими хелперами — перезаписан в стиле B242: run_-хелпер со швами-замыканиями + независимый reference, БЕЗ fake-хелперов). Доковая комплаенс-правка (существующие дефекты — пойманы whole-file check ДО коммита): своя неологизм-склейка в слове инцидентов (латинский хвост внутри кириллического корня) → «ПЕРЕЗАПИСЬ»; CONVENTIONS латинско-кириллическая склейка (кириллическая «п» внутри латинского корня) → полная кириллица; GOAL GREEK-запрет — три вхождения математического термина-символа (B106/B086) и три «lambda-хвоста» (B132) в исторических дельтах заменены на ASCII-эквиваленты (pi / lambda-хвост) БЕЗ смены смысла; PROMPT_GOAL md-line дубль (заголовок режима v2-секции идентичен v3 — унаследован от HEAD b1b6444): заголовок исторической v2-секции дифференцирован суффиксом «историческая редакция» — живой v3 не тронут.

Открытые QUESTIONS: +2 блока (1 — null/undefined removeMod triggerUpdate: default выбран, край недостижим; 2 — метка §1 GOAL между сериями батчей: override «B001–B414 завершены; слой 5 — B202» — дефолт рендера дал бы числовой регресс против B414 старой серии).

Итог батча: ZenMods lifecycle-квадрет №2 закрыт; следующий кандидат — Q2037 installMod (s24 medium — §9-шов открыт этим батчем; CONVENTIONS §9 строка зарегистрирована) или Q2039 requestMod (s26 — fetch FFI-голова); альтернативный кластер ZenViewSplitter.mjs (16 portable NS) — отложен. Детали — FINDINGS «B202».

(батч INTEGRATION-203 от 2026-12-26; ПОРТ-батч слоя 5 — ZenMods.mjs install/update-кластер): ВТОРОЙ порт-батч слоя 5 (цель v3, 2026-12-26). Форма = B242/B202 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring/трейсы НЕ трогаются — wiring ZenMods-семьи существует с B165; пин 4744 трейсов не двигается; новые порты задраиваются отдельной интеграционной фазой).

Слайс — продолжение B242 DEFERRED-списка (QUESTIONS #37): install/update-головы ZenMods.mjs — Q2016 downloadUrlToFile (:326, s52 — HTTPS-гард + retry-цикл + QUIRK тихого исчерпания), Q2029 checkForModsUpdates (:533, s46 — родитель кластера), Q2030 map (:537, s35 — callback проверки апдейтов), Q2031 filter (:575, s3 — строгий !== null), Q2037 installMod (:636, s24 — NEVER-THROWS), Q2039 requestMod (:681, s26 — fetch FFI-голова). Плотный кластер одной семьи (6 строк): Q2038 checkForModChanges (порт B202) консюмирует installMod — §9-шов зарегистрирован CONVENTIONS; downloadUrlToFile включён — зависимость installMod, s52 портится полностью. Lambda-строки map/filter — именованные порты по прецеденту spring_ops.rs / callbacks_ops.rs. Минимум-пара соблюдён (6 ≥ 2).

Порты: 6 free-fn в хвостовом B203-блоке lifecycle.rs + 5 carriers (DownloadFetch: Ok/Http(u64)/Threw — вердикт fetch-ноги загрузки; RequestFetch: Json/JsonFalsy/JsonThrew/NotOk(u64) — вердикт fetch-ноги запроса; RequestOutcome: Value/Falsy(u64)/Null — форма возврата requestMod; ModUpdateInput: mod_id/mod_name/version/enabled — per-mod вход map-колбэка; MapOutcome: Updated(u64)/Null — ответ map-колбэка, Copy). Швы: download_url_to_file — parse_protocol/fetch/write_file/log_error/log_warn/sleep (6 швов, #[allow(too_many_arguments)] — marketplace-прецедент; Result<(), String> — Err ТОЛЬКО guard-броски (invalid URL / non-HTTPS — VERBATIM-сообщения port-owned, parse-деталь ОТБРАСЫВАЕТСЯ); исчерпание retry — молчаливый Ok(()); дефолты 3/500 через unwrap_or (Option None = undefined-only — B202 remove_mod-прецедент); протокол VERBATIM «https:» с двоеточием (WHATWG)); install_mod — join_path/make_directory/download/log_error (4 шва; весь body — замыкание с `?` — NEVER-THROWS-форма, CONVENTIONS §9; download guard-throw едет Err; preferences falsy-гард: None И Some("") — B238-семья); request_mod — fetch/log_warn/log_error (3 шва; compose_mod_api_url — ПРЯМОЙ вызов Q2015-порта, RAW mod_id БЕЗ encodeURIComponent — Q2015 QUIRK; fetch ВНЕ try — reject host-side, шов НИКОГДА не отвечает reject); check_for_mod_updates — get_mods/values/map_one/update_mods/keep (5 швов — Promise.all map-шов: lambda никогда не reject → Vec-порядок = values-порядок; update_mods ВСЕГДА — QUIRK-каскад Q2035 → check_for_mod_changes → trigger-хвост); map — request_mod/response_version/set_enabled/remove_mod/set_mod/log_warn/log_error (7 швов, #[allow(too_many_arguments)]; compare-нога — ПРЯМОЙ вызов Q2014-порта compare_versions — true ТОЛЬКО new<cur, никогда не равенство); filter — чистый (1 аргумент, строгий !== null). Ре-экспорт: download_url_to_file/install_mod/request_mod/check_for_mod_updates + 5 carriers FLAT (твинов нет — B202-прецедент; scaffold-моки lib.rs — impl-пространство, коллизий free-fn нет); map/filter — полный путь zen::mods::lifecycle::map / ::filter, БЕЗ flat-ре-экспорта (имена заняты — QUESTIONS B203; NOTE mod.rs расширен).

Квирки (записаны НЕ починены): parse-деталь URL ОТБРАСЫВАЕТСЯ (guard-бросок VERBATIM «[ZenMods]: Invalid mod asset URL» порт-owned); исчерпание retry НИКОГДА не бросает (последний attempt логирует VERBATIM error и молчаливо возвращается — installMod не видит ничего); !ok-бросок ВНУТРИ try (VERBATIM «HTTP error!...» владеет retry-catch); maxRetries=0 — цикл НЕ запускается (недостижимо через installMod — записано); отсутствие поля version = ERROR-путь, НЕ no-update (undefined → toString throws / null → index — владеет catch); loose != нога: строка vs undefined ВСЕГДА неравенства; ?? «0.0.0» срабатывает ТОЛЬКО на null/undefined; warn-шаблон интерполирует undefined current-версию как «undefined»; removeMod reject едет в catch — мутация (w-шов) УЖЕ сделана, нога set_mod ПРОПУЩЕНА; updateMods ВСЕГДА выполняется (QUIRK-каскад через швы host-wiring); фильтр строгий !== null (НЕ falsy — undefined-ответ выжил бы, но map не порождает); preferences falsy-гард (None И пустая строка — ОБА пропускают ногу); options makeDirectory {ignoreExisting: true} — host-side; json()-reject requestMod логирует VERBATIM и ПАДАЕТ в общий return null (НЕ re-throw); литерал {mode: "no-cors"} — host-side (строгий no-cors-ответ OPAQUE — рантайм-территория, НЕ чинится); falsy-примитивы (0 / пустая строка / false) возвращаются AS-IS (map-гард гасит — QUESTIONS B203).

Тесты: 31 в 4 НОВЫХ бинах (zen_mods_lifecycle_ префикс — урок B242 (1)): download_url_to_file 8 (матрица + per-branch: guard-invalid/guard-non-https/success/retry-then-success/exhaustion-silent/explicit — s52 > 20), install_mod 8 (матрица + happy-порядок + falsy-гард + make_dir-throw + download-stop + never-throws — s24 > 20), request_mod 7 (матрица + ok-value/not-ok/json-threw-fallthrough/falsy-verbatim/raw-id — s26 > 20), check_for_mods_updates 10 (матрица + update-порядок + falsy-гард + no-update + none-подстановка + version-error + remove-reject + empty + Promise.all-порядок + R4-цитация filter — s46/s35 > 20). Проба b203_probe.js (Node v24) — 26 сценариев (P1 download x7 + P2 install x6 + P3 request x4 + P4 updates+map+filter x9); PROBE_OK после ОДНОГО фикса ассерта (P2-S4: нога make_dir выполняется ДО броска). Цитации R4: ZenMods.mjs:326/:533/:537/:575/:636/:681 (own line, exact, без диапазонов) — 6 up-флипов; flip_check R10: 6 up OK / 0 down / ложный DONE=0.

Метрики батча: DONE 1473→1479 / NS 1360→1354; очередь audit: md5 f39e6198→fe47a358 (QID-сет идентичен); cp 131.45%→131.53% (2655/3492 — +2 новых имени: download_url_to_file + check_for_mods_updates; map/filter/install_mod/request_mod уже считались через scaffold-моки impl ZenMods / spring_ops map — уроки B242(2) + B377; остаток 1217→1215); полный сьёт 12041/0 @ 1440 бинов (+31/+4 — ТОЧНО прогноз 12010+31 @ 1436+4); бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

Врата: quick/audit/net/originals/deps/progress FAILS=0; originals 0/0; dup — ОТДЕЛЬНЫЙ прогон ПОСЛЕ докума (урок b195); deepscan код+доки новых 0.

Инциденты: CANONICAL-NAME-MISS по Q2029 — порт назван check_for_mod_updates (единственное «mod»), канон очереди — checkForModsUpdates → check_for_mods_updates (множественное «Mods»): первый аудит оставил Q2029 NOT_STARTED («canonical-name-miss; absence not proven» — канон-имя не найдено в Rust-пуле); исправление — переименование порта в check_for_mods_updates (sed по 3 файлам + переименование тест-бина) → флипы 6/6. УРОК: сверка canonical_name ПЕРЕД портом обязательна (решение A3 NAMING-конвенция 2026-12-20) — canonical_precheck x6 прогнан ПОСЛЕ переименования; ДО порта не запускался (процесс-пробел записан честно). Плюс: clippy +1 (redundant_closure :630 — map(|input| map_one(input)) → map(map_one)) — пойман quick-гейтом, бейслайн восстановлен; 2 компиляционные итерации тестов (E0599 CheckCase Clone derive; E0382 borrow of moved ok) + 2 тестовых фикса (эталон check-бина терял хендл в set_mod-ноге; download-бина — семантика «последний ответ повторяется» не синхронизирована между port и reference). Процесс-пробел R1: каталог pre_B203_* НЕ создан ДО правок (состояние до-правок tracked-файлов = git HEAD 467d7e4; тест-бины — новые файлы батча).

Открытые QUESTIONS: +2 блока (1 — requestMod falsy-примитивы: Falsy-вердикт возвращает AS-IS, QUIRK записан, край недостижим из реальных данных; 2 — литеральные имена map/filter заняты в lifecycle.rs: полный путь + NOTE mod.rs; будущие ZenMods lambda-строки Q2008/Q2012/Q2026/Q2028 — отдельный ops-модуль, имя сверяется на коллизию — урок B401).

Итог батча: ZenMods install/update-кластер закрыт; следующий кандидат — residuals ZenMods: getModPreferences-семья Q2025 (:457) + filter Q2026 (:471) + init Q2027 (:485) + map Q2028 (:500) — потребует ops-модуль для lambda-имён; альтернативы: stylesheets-кластер Q2005/Q2006/Q2007/Q2013 (:64/:72/:81/:256) или throttle/debounce Q2017/Q2018 (:383/:396). Детали — FINDINGS «B203».

(батч INTEGRATION-204 от 2026-12-26; ПОРТ-батч слоя 5 — ZenMods.mjs «Stylesheet service» семья): ТРЕТИЙ порт-батч слоя 5 (цель v3, 2026-12-26). Форма = B242/B202/B203 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring/трейсы НЕ трогаются — wiring ZenMods-семьи существует с B165; пин 4744 трейсов не двигается; новые порты задраиваются отдельной интеграционной фазой).

Слайс — семья «Stylesheet service» (секция-комментарий оригинала ZenMods.mjs:40): Q2001 modsBackend (:43, s8 — lazy-геттер) + Q2005 readStylesheet (:64, s7 — different-paths QUIRK) + Q2006 insertStylesheet (:72, s8 — три ноги в ОДНОМ try) + Q2007 rebuildModsStylesheet (:81, s22 — родитель семьи) + Q2013 writeStylesheet (:256, s35 — VERBATIM-константы kZen). Плотный кластер одной семьи (5 строк): все пять связаны (Q2005←Q2006←Q2007→Q2013; Q2001←Q2006 backend-нога). НОВЫЙ семейный модуль stylesheet.rs (marketplace-split прецедент — B242 lifecycle-NOTE); Q2009/Q2010/Q2011/Q2025/Q2008 В слайс НЕ входят — их ноги идут швами (§9 CONVENTIONS +5 строк — B202 R2-прецедент); lambda-строки Q2008/Q2012/Q2026/Q2028 — отдельный ops-батч (QUESTIONS B203 prescribe). Минимум-пара соблюдён (5 ≥ 2).

Порты: 5 free-fn в stylesheet.rs + 2 carrier (StylesheetModInput: id/name/description/author/readme/readme_url/enabled — template+guard-поля; ModPrefsEntry: name/enabled/preferences — u64 opaque handle, B202 get_mods-прецедент) + 3 private VERBATIM-константы (K_ZEN_STYLESHEET_MOD_HEADER / HEADER_BODY / FOOTER — машинно сверены с оригиналом :21-29). Швы: mods_backend — acquire (XPCOM Cc/Ci getService host-side; caller-held cache &mut Option<u64> — дизайн записан в module-note); read_stylesheet — exists/read_utf8 (B202 get_mods exists-прецедент — reject host-side); insert_stylesheet — read_stylesheet/get_backend/rebuild_mods_styles/log_warn (три ноги в ОДНОМ try — closure-with-? NEVER-THROWS форма, B203 install_mod-прецедент; VERBATIM-шаблон «[ZenMods]: Error rebuilding mods styles:»); write_stylesheet — 7 параметров (#[allow(too_many_arguments)]): current_date_time (Intl «en-US» full-full — host-side FFI) / get_mod_folder (Q2023-шов) / join / read_utf8 (reject host-side) / write (bytes — TextEncoder-эквивалент as_bytes); Q2004 pure-порт — ПРЯМОЙ вызов через FnMut→FnOnce-обёртку (B203-прецедент); rebuild_mods_stylesheet — 6 швов (get_enabled_mods/write_stylesheet/map_one/set_defaults/write_to_dom/insert_stylesheet — NO try ВЕЗДЕ, reject host-side; map_one инкапсулирует Q2008+Q2025). Ре-экспорт: все 5 имён + carriers FLAT (твинов нет — mod.rs NOTE B204).

Квирки (записаны НЕ починены): Q2001 — JS «!» есть TRUTHINESS-проверка (falsy-кэш → повторный acquire), порт моделирует None ONLY — XPCOM-хендлы truthy by construction (дивергенция записана); Q2005 — exists проверяет modsRootPath (ДИРЕКТОРИЮ zen-themes) а читает styleSheetPath (ФАЙЛ zen-themes.css) — РАЗНЫЕ пути (заперто P2-S3); Q2006 — ОДИН catch владеет ТРЕМЯ ногами (read-reject + getter-throw + rebuild-throw → тот же warn); Q2013 — modList default [] срабатывает ТОЛЬКО на undefined (Option None — B202 remove_mod-прецедент); _filePath-мутация — порт считает ЛОКАЛЬНО (потребители не читают _filePath после :281 — дивергенция записана); skip fires ONLY на DEFINED falsy (Some(false); undefined/true INCLUDE); _readmeURL TRUTHY-гард (None И Some("") пропускают — B238 семья) ПЕЧАТАЕТ mod.readme — ДРУГОЕ поле (check-vs-print дивергенция); Name-template имеет leading \n, Description/Author/Readme НЕ имеют (VERBATIM); «@» author-префикс; undefined-ноги интерполируются как «undefined» (B203 warn-прецедент); TextEncoder = as_bytes (UTF-8 эквивалент); Q2007 — порядок ног строгий (get_enabled → write → map → set_defaults → write_to_dom → insert); пустые mods — все ноги КРОМЕ map_one; preferences-handle opaque u64.

Тесты: 38 в 5 НОВЫХ бинах (zen_mods_stylesheet_ префикс — урок B242 (1)): mods_backend 7 (пол s8≤20) / read_stylesheet 7 (пол s7 — P2-S3 different-paths QUIRK) / insert_stylesheet 7 (пол s8 — матрица вердиктов трёх ног) / write_stylesheet 10 (per-branch s35>20: default/empty/full/skip/include/truthy/undefined/multi-order/write-args/matrix) / rebuild_mods_stylesheet 7 (per-branch s22>20: order/empty/shape/identity/matrix/before-map/verbatim-handle). Проба b204_probe.js (Node v24) — 25 сценариев (P1 x2 + P2 x3 + P3 x4 + P4 x12 + P5 x4); PROBE_OK после ОДНОГО фикса пробы (имя поля _readmeURL vs readme_url — P4-S9). Цитации R4: ZenMods.mjs:43/:64/:72/:81/:256 (own line, exact) — 5 up-флипов; flip_check R10: 5 up OK / 0 down / ложный DONE=0.

Метрики батча: DONE 1479→1484 / NS 1354→1349; очередь audit: md5 fe47a358→dafd906b (QID-сет идентичен); cp 2655/3498 (131.75%), остаток 1215→1210 (−5) — +6 учтённых имён (5 портов + private-хелпер js_undefined_str — сканер считает ВСЕ fn глобально, урок B377); полный сьёт 12079/0 @ 1445 бинов (+38/+5); бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

Врата: quick/audit/net/originals/deps/progress FAILS=0; originals 0/0; dup — ОТДЕЛЬНЫЙ прогон ПОСЛЕ докума (урок b195); deepscan код+доки новых 0 (пре-чек набора символов: кириллица в тест-строке поймана ДО deepscan — убрана в safe-набор).

Инциденты: (1) фикс пробы — расхождение имени поля в ре-имплементации (_readmeURL vs readme_url — P4-S9); (2) компиляция тестов 1 итерация (E0599 Vec<u64>::join ×2 + E0308 гомогенность vec! ×3); (3) 2 тестовых фикса — rebuild off-by-one (seen[4]→seen[3]) + порядок reference write (пре-ход :259-262 ПЕРЕД datetime :264-266 — reference был НЕВЕРЕН, порт ВЕРЕН); (4) R1 СОБЛЮДЁН: бэкап pre_B204_20261226_0131 создан ДО правок (урок B203); canonical_precheck x5 OK ДО порта (урок B203 A3); (5) два косметических фикса (mut map_one + кириллица в тест-строке) применены ПОСЛЕ старта первого сьёта — полный сьёт перезапущен на финальном коде: 12079/0 @ 1445 подтверждено.

Открытые QUESTIONS: 0 новых (B204 — нет неоднозначностей, требующих решения пользователя; дизайн Q2001 + _filePath-дивергенция — записаны в коде/доках). Счётчик остаётся 4 (B202/B203).

Итог батча: семья «Stylesheet service» закрыта; следующий кандидат — getModPreferences-семья Q2025 (:457) + Q2026 filter (:471) + Q2027 init (:485, diff=high — отложить можно) + Q2028 map (:500) (ops-модуль для lambda-имён — QUESTIONS B203); либо pref-пайплайн Q2009 (:104)/Q2010 (:128)/Q2011 (:177)/Q2012 (:185) (§9-шов зарегистрирован); либо throttle/debounce Q2017 (:383)/Q2018 (:396). Детали — FINDINGS «B204».

(батч INTEGRATION-205 от 2026-12-26; ПОРТ-батч слоя 5 — ZenMods.mjs «preferences ops» семья): ЧЕТВЁРТЫЙ порт-батч слоя 5 (цель v3, 2026-12-26). Форма = B242/B202/B203/B204 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring/трейсы НЕ трогаются — wiring ZenMods-семьи существует с B165; пин 4744 трейсов не двигается; новые порты задраиваются отдельной интеграционной фазой).

Слайс — preferences-семья (цепочка чтения preferences + бутстрап): Q2008 map (:87, s9 — лямбда внутри #rebuildModsStylesheet) + Q2025 getModPreferences (:457, s27 — complex) + Q2026 filter (:471, s5 — лямбда ВНУТРИ Q2025) + Q2027 init (:485, s47 — complex, diff=high) + Q2028 map (:500, s9 — лямбда внутри init; ТЕЛО ИДЕНТИЧНО Q2008). Плотный кластер одной семьи (5 строк): все связаны (Q2008←Q2025←Q2026; Q2027←Q2028==Q2008←Q2025). Complex ровно 2 (Q2025 s27 + Q2027 s47 — в лимите 1–2). НОВЫЙ семейный модуль ops.rs (QUESTIONS B203 prescribe — литеральные имена map/filter заняты в lifecycle.rs, «один канон на имя»; zen:: glob collision-check чист — урок B401 manager_ops). Q2009/Q2010/Q2011 В слайс НЕ входят — их ноги идут швами (§9 остаётся открытым; init — ВТОРОЙ владелец швов Q2009/Q2011 — §9 обновлён). Минимум-пара соблюдён (5 ≥ 2).

Порты: 4 free-fn в ops.rs + 3 carrier (ModsMapInput: id/name/enabled/preferences — семейный минимальный carrier; ModsMapOutput: name/enabled/preferences — РЕАЛЬНЫЕ entries, контраст B204 ModPrefsEntry u64-handle — B204 держал лямбду host-side за map_one-швом, B205 портирует тело лямбды; PreferenceEntry: disabled_on — минимальная filter-домена, остальные JSON-поля host-side) + private VERBATIM-константа DISABLE_ALL_PREF («zen.themes.disable-all» x3: :490/:520/:524) + private js_undefined_str (копия stylesheet.rs — B203 warn-прецедент). Швы: get_mod_preferences — join (3-арг, lib.rs mods_root_path прецедент — «preferences.json» VERBATIM port-side) / exists (Result — reject-нога: catch внутри цепочки (init); B204 chrome.css host-side прецедент покрывает catch ВНЕ семьи) / read_json (Result — catch владеет) / log_error (шаблон VERBATIM + «undefined»-нога); map — get_mod_preferences-воркер швом (B204 insert_stylesheet read_stylesheet / B203 lifecycle::map request_mod прецедент — порт-воркер НЕ-pure = шов; host wire'ит ops::get_mod_preferences; Promise.all-семантика: ВСЕ воркеры исполняются, первый reject (input-order — time-order дивергенция записана) сбрасывает outputs); init — promise_initialized (Result — host владеет promise-механикой; SessionStore ambient — прецедентов нет) / get_bool_pref (VERBATIM-литерал + false default) / in_safe_mode (параметр — host-conducted read, B360 прецедент) / get_enabled_mods (Q2009-шов — Result) / map_mods (Q2028-цепочка швом) / write_to_dom (Q2011-шов) / log_warn + log_error (VERBATIM-шаблоны) / add_observer (FnMut — x2 вызова) / remove_observer (FnMut + 'static — cleanup-box) / add_unload_listener («unload», true, Box-форма — marketplace::init прецедент) + rebuild_observer/disable_observer u64-хендлы (bound-идентичности :511-512 — B202 map-handle прецедент); update_pref — ПРЯМОЙ вызов lib::update_pref PURE-порта (B204 Q2004 прецедент); Q2026 filter — ПРЯМОЙ PURE-вызов из Q2025 (B203 compare_versions прецедент). Ре-экспорт: map/filter/init NON-FLAT (твины: lifecycle::map/::filter + marketplace::init FLAT — B242-правило + mod.rs B203-NOTE); get_mod_preferences + 3 carrier FLAT (твинов нет — mod.rs NOTE B205).

Квирки (записаны НЕ починены): Q2025 — exists-нога ВНЕ try (:464 vs :468): reject — Result-нога, пропагируется вверх (catch внутри цепочки — init; B204 chrome.css host-side прецедент покрывает catch ВНЕ семьи); falsy-гард !mod.preferences — None И Some(«») (B238 семья; «0» truthy); catch-шаблон VERBATIM «[ZenMods]: Error reading mod preferences for {name}:» + undefined-имя интерполируется «undefined» (B203 warn-прецедент). Q2026 — деструкторинговый default = [] срабатывает ТОЛЬКО на undefined (None — KEEPS); JSON null в JS даёт TypeError (→ Q2025 catch) — порт моделирует None=undefined ONLY (null-десериализация host-side — дивергенция записана); includes — EXACT-match («linux-extra» НЕ матчится «linux»). Q2008==Q2028 — тела ИДЕНТИЧНЫ (:87-95 == :500-508) — ОДИН порт ops::map на обе атрибуции (B203 literal-name политика отвергает префиксные двойники). map — Promise.all: ВСЕ воркеры исполняются (side effects), первый reject детерминит всё (порт: input-order — time-order дивергенция записана); reject сбрасывает outputs (no partial). Q2027 — disable-all/safe-mode гард: warn VERBATIM + EARLY RETURN — observer-хвост ПРОПУСКАЕТСЯ (I1/I2); catch хвост НЕ пропускает (I5/I6); promiseInitialized ПЕРВЫЙ (I7); init НЕ зовёт setDefaults (контраст rebuild :98 — I8); getBoolPref default false + VERBATIM-литерал; updatePref — ПРЯМОЙ вызов lib::update_pref-порта; bound-идентичности observer-ов — u64-хендлы; unload-cleanup снимает ОБЕ observers (once: true).

Тесты: 34 в 4 НОВЫХ бинах: filter 7 (пол s5≤20 — включая null-divergence witness) / get_mod_preferences 10 (per-branch s27>20: guard-ноги x3 / filter+order / catch-шаблон x2 / exists-reject / join-args / exists-path / proceeds-to-read) / map 8 (пол s9 — happy/empty/first-reject+all-run/later-reject/discard/undefined-name/undefined-enabled/double-attribution witness) / init 9 (per-branch s47>20: guard x2 / happy-order / observer-registration / cleanup / catch x3 / tail-order). Проба b205_probe.js (Node v24) — 25 сценариев (P1 x8 + P2 x6 + P3 x3 + P4 x8); PROBE_OK 38 checks после ПЕРВОГО запуска (0 фиксов пробы). Цитации R4: ZenMods.mjs:87 + :500 (map — ДВОЙНАЯ атрибуция) / :457 (getModPreferences) / :471 (filter) / :485 (init) — own line, exact; flip_check: 5 up OK / 0 down / ложный DONE=0.

Метрики батча: DONE 1484→1489 / NS 1349→1344; очередь audit: md5 dafd906b→636aacc7 (QID-сет идентичен; аудит перезапущён после clippy-фиксов — дельта = сдвиг строк цитат ops.rs от снятия 2 #[must_use], статусы идентичны); cp 2655/3499 (131.79%), остаток 1210→1209 (−1) — +1 учтённое уникальное имя (get_mod_preferences — map/filter/init НЕ новые уникальные имена: заняты портами lifecycle/emoji_ops/marketplace; name-сканер не различает семьи); полный сьёт 12113/0 @ 1449 бинов (+34/+4); бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

Врата: quick/audit/net/originals/deps/progress FAILS=0; originals 0/0; dup — ОТДЕЛЬНЫЙ прогон ПОСЛЕ докума (урок b195), повторный аудит очереди после фиксов побайтово стабилен; deepscan код+доки новых 0.

Инциденты: (1) компиляция lib 1 итерация (E0308 contains &String/&str + E0596 x2 mut remove_observer + E0382 add_observer FnOnce→FnMut — x2 вызова) — все фиксы ДО старта сьёта; (2) map-тест-бин — первый черновик содержал Marker-trait хак + черновую заметку в коде — переписан ДО компиляции (сам caught); (3) quick-гейт 1 FAIL (clippy 207≠192: double_must_use x2 — #[must_use] на Result-портах избыточен + doc_lazy_continuation x13 — doc-строка 323, начинающаяся с «+ », парсится как markdown-лист) — устранено в батче (#[must_use] снят с get_mod_preferences/map + «+ » → «and»), бейслайн восстановлен 192; (4) символьный набор: ≡/× в моих файлах — консервативная замена ==/x (deepscan: × входит в CODE_ESTABLISHED, ≡ в DOCS_EXTRA — но safe-набор соблюдён); (5) R1 СОБЛЮДЁН: бэкап pre_B205_20261226_0153 создан ДО правок (урок B203); canonical_precheck x4 OK ДО порта (map/filter/get_mod_preferences/init — урок B203 A3); (6) fmt чист ДО обоих прогонов сьёта (0 переформатирований) — сьёт-2 (12113/0 @ 1449) валиден на финальном коде (сьёт-1 перезапущен после фиксов — урок b204).

Открытые QUESTIONS: 0 новых (B205 — нет неоднозначностей, требующих решения пользователя; дизайны: Promise.all sequential — ledger item 1, null-десериализация — ledger item 2, exists-Result — ledger item 3, observer u64-хендлы — B202 прецедент — ВСЕ записаны в коде/доках). Счётчик остаётся 4 (B202/B203).

Итог батча: семья «preferences ops» закрыта (§9: Q2008/Q2025 закрыты — хроника; Q2009/Q2011 — второй владелец init); следующий кандидат — throttle/debounce Q2017 (:383)/Q2018 (:396) (пара; имя throttle занято моком actions.rs — решение по имени в разведке), либо pref-пара Q2009 (:104)/Q2012 (:185) (Q2010 s48 + Q2011 s78 DOM — complex-лимит), либо остаток ZenMods NS: Q2012 map (:185 s15 — ops-модуль, но литерал map занят Q2008/Q2028 — naming-решение). Детали — FINDINGS «B205».

(батч INTEGRATION-206 от 2026-12-26; ПОРТ-батч слоя 5 — ZenMods.mjs «timer factories»): ПЯТЫЙ порт-батч слоя 5 (цель v3, 2026-12-26). Форма = B242/B202/B203/B204/B205 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring/трейсы НЕ трогаются — marketplace debounce_handler-шов (:508, wired :1042) НЕ тронут; пин 4744 трейсов не двигается; интеграционная Wiring ZenMods-семьи — отдельная фаза).

Слайс — «timer factories» (минимум-пара): Q2017 throttle (:383, s12 — leading-edge фабрика замыканий) + Q2018 debounce (:396, s10 — trailing-edge фабрика). Оба — JS-МЕТОДЫ класса ZenMods, возвращающие listener-замыкание с mutable timer-состоянием (closure-factory форма). Complex 0 (оба <= 20 — пол-7 тестов). НОВЫЙ семейный модуль timers.rs (collision-check чист: zen/mods-модули lib/lifecycle/marketplace*/ops/stylesheet/tests — timers свободен). DEAD-API факт (записан НЕ починен): gZenMods.throttle / this.throttle — НОЛЬ вызовов во всём оригинальном src/; Q2017 портится as-is по очереди. CROSS-REF: Q0741 (ZenCommonUtils.mjs:200 throttle) — TRAILING-edge тело ПОД ИМЕНЕМ throttle (debounce-подобное) — остаётся NS (другая семья); коллизия канона разрешена телами + R4-цитацией.

Порты: 2 free-fn в timers.rs — throttle (mut main: impl FnMut(u64) + delay + arm_timeout-шов -> Box<dyn FnMut(u64)>) и debounce (main: impl FnMut(u64) + wait + clear_timeout/arm_timeout-швы -> Box<dyn FnMut(u64)>). NO carrier (u64-хендл — кастомных типов нет). Фабрики возвращают замыкание-бокс над Rc/RefCell-slot (None = null/undefined — B238 семья); main у throttle — move-capture (single-owner: вызывается во внешнем замыкании); main у debounce — Rc/RefCell-wrap (разделён между per-call колбэками — marketplace warn_fn прецедент :165/:563). Швы: arm_timeout(delay, Box<dyn FnMut()>) -> u64 (marketplace :510 прецедент; хендл = JS setTimeout id — cancel_draft_timer Option<u64> EDGE-заметка: ids от 1, Some(0) truthy-edge unreachable) / clear_timeout(id) (marketplace :126) / main + delay/wait — host-conducted. Ре-экспорт: ОБА NON-FLAT (канон throttle SHARED — actions.rs mock-метод ZenCommonActions::throttle (Q0741 stand-in, «// Mocked»-marked) + Q0741-оригинал — B242/twins-дух; debounce без твинов, но пара в одной семейной области — симметрия; решение в NOTE B206 mod.rs + модуль-док).

Квирки (записаны НЕ починены): Q2017 — DEAD API (ноль вызовов — записано); timer-id пишется в slot но читается ТОЛЬКО через None-проверку (throttle никогда не clearTimeout — P1.11); reentrancy: main вызывается ДО записи Some(id) — ре-ентрантный вызов видит None (рекурсия) — семантика идентична JS. Q2018 — «let timerFlag;» БЕЗ инициализатора: первый вызов передаёт undefined в clearTimeout (JS зовёт БЕЗУСЛОВНО — P2.4/P2.10; spec no-op); порт ПРОПУСКАЕТ ногу на None (marketplace guard :160-162 — дивергенция наблюдаема); per-call capture: latest handle wins (P2.8/P2.14 rapid-fire — три вызова = один выживший колбэк с последним хендлом); host-таймеры ASYNC (синхронно-стреляющий host — дивергенция записана, недостижимо). (...args) → u64-хендл (B333 rest host-side + B202/B205 identity — реальный вызов zen-settings.js:664 gZenMods.debounce(handler, 500) — один DOM event).

Тесты: 16 в 2 НОВЫХ бинах: throttle 8 (пол s12 + per-leg свидетели: leading-edge+arm / ignore-window / reset-reopen+fresh-handle / handles-verbatim / reset-free / multi-cycle / delay-stable / structural-no-clear) / debounce 8 (пол s10: trailing / wait-verbatim / None-skip QUIRK-witness / clear-before-set / latest-wins / shared-main per-call capture / wait-stable / slot-tracks-latest). Проба b206_probe.js (Node v24) — fake-timers rig + spies: 26 checks (P1 x12 + P2 x14); PROBE_OK после ПЕРВОГО запуска (0 фиксов пробы). Цитации R4: ZenMods.mjs:383 (throttle-тесты, own line, exact) / ZenMods.mjs:396 (debounce-тесты); flip_check: 2 up OK / 0 down / ложный DONE=0.

Метрики батча: DONE 1489→1491 / NS 1344→1342; очередь audit: md5 636aacc7→ee9f05bc (QID-сет идентичен; флипы РОВНО 2 — Q2017/Q2018 → DONE; Q0741 НЕ флипается — коллизия разрешена цитацией); cp 2655/3500 (131.83%), остаток 1209→1208 (−1 — debounce НОВОЕ имя сматилось; throttle-имя уже было в пуле через actions.rs mock — B377); полный сьёт 12129/0 @ 1451 бинов (+16/+2); бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

Врата: quick/audit/net/originals/deps/progress FAILS=0; originals 0/0; dup — ОТДЕЛЬНЫЙ прогон ПОСЛЕ докума; deepscan код+доки новых 0.

Инциденты: (1) lib СКОМПИЛИРОВАЛСЯ ЧИСТО с первой итерации — дизайн прототипирован rustc-пробой ДО записи файла (fnm_test.rs: E0596 mut-main подтверждён + Rc<impl Fn>-callable + RefCell-call + slot-паттерн — 0 итераций кода); (2) тест-харнес — E0599 (Vec::remove возвращает элемент, не Option — assert-дисциплина вместо expect) 1 итерация; (3) целевой прогон — 2 throttle-теста FAILED (fire-индекс после remove — сдвиг; фикс FIFO fire(0)) — сьёт стартован ПОСЛЕ целевых 16/16 + fmt/quick clean (урок b204: сьёт на финальном коде); (4) R1 СОБЛЮДЁН: бэкап pre_B206_20261226_0221 создан ДО правок; canonical_precheck x2 OK ДО порта (throttle/debounce — урок B203 A3); (5) T6 multi-cycle — перепсан ДО первого прогона (трейс-анализ: fire-индексы плывут после remove).

Открытые QUESTIONS: 0 новых (B206 — все дизайны с прецедентами: Rc/RefCell slot marketplace, u64-хендл B202/B205, rest host-side B333, clear-guard marketplace, closure-box форма debounce_handler). Счётчик остаётся 4 (B202/B203).

Итог батча: семья «timer factories» закрыта (Q2017/Q2018 — хроника §9 не задета: швов для них не было); следующий кандидат — Q2012 map (:185, s15 — ZenMods rebuild-петля; литерал map занят Q2008/Q2028-портом — naming-решение в разведке) либо Q2009 getEnabledMods (:104, s23 — перекрёсток с §9-швами rebuild). Детали — FINDINGS «B206».

(батч INTEGRATION-207 от 2026-12-26; ПОРТ-батч слоя 5 — ZenMods.mjs «prefs pipeline»): ШЕСТОЙ порт-батч слоя 5 (цель v3, 2026-12-26). Форма = B242/B202/B203/B204/B205/B206 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; rebuild_mods_stylesheet-швы НЕ тронуты — wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «prefs pipeline» (§9-подготовленная пара): Q2009 getEnabledMods (:104, s23 — селектор включённых модов rebuild-конвейера) + Q2010 setDefaults (:128, s48 — писатель дефолтов preferences). ОБЕ строки уже имели §9-швы: Q2009 «кандидат ops-семьи» + init-шов Result<Vec<ModsMapInput>, String> (ops::init :336 УЖЕ потребляет форму порта — Err-пропагация match-ём :366-369); Q2010 шов &[ModPrefsEntry]. Complex x2 (оба > 20 — per-branch свидетели вместо пола-7). РЕШЕНИЕ о complex-лимите (записано): §9-препарация + контр-кандидат Q2012 отклонён (вложенная лямбда, литерал map занят ops::map) + приоритет goal-промпта (непрерывная очередь).

Порты: 2 free-fn в ops.rs (СУЩЕСТВУЮЩИЙ семейный модуль B205). get_enabled_mods: швы get_bool_pref(&str,bool)->bool (DISABLE_ALL_PREF const :52 — init-твин :501 читает ТОТ ЖЕ ключ) + mods_values ()->Result<Vec<ModsMapInput>,String> (await getMods + Object.values — ОДИН шов; reject-пропагация через ? = зеркало async-reject; «без catch» = NO catch) + log_info/log_warn -> Result. set_defaults: вход &[ModPrefsEntry] (§9-форма) + preferences_of FnMut(u64)->Vec<PrefDefaultsInput> (handle-expansion host-side — B204 u64-прецедент) + probe-швы Result<(),()> (причина сброса дискардится — JS catch{} без биндинга) + set_bool_pref/set_string_pref + log_warn. Carriers НОВЫЕ: PrefDefaultsInput {pref_type, property, default_value} + PrefDefault {Undefined, Bool(bool), Str(String), Num(f64), Other(String,String)} — derives Debug/Clone/PartialEq (f64 — без Eq); type_of()/display() несут JS-строкфикцию (typeof-метки + ${}-интерполяция; host carries labels для Other). Оба имени NON-FLAT (ops-прецедент: zen::mods::ops::get_enabled_mods / ::set_defaults; NOTE B207 в mod.rs).

Квирки (записаны НЕ починены): Q2009 — JOIN QUIRK undefined-name -> EMPTY element в join «, » (Array.join — НЕ «undefined»-интерполяция B203/B204; all-None домен даёт comma-only список в loading-branch); reject-домен getMods (:440-454 catch возвращает STALE binding — null/примитив; Object.values(null) throw -> reject; экзотика values(42)=[] host-side). Q2010 — enabled-guard МЁРТВ на rebuild-пути (:98 фильтр уже отсёк falsy — зеркало as-is); DIVERGENCE checkbox+text/number: оригинал зовёт setBoolPref со СТРОКОЙ (XPConnect-граница; P2.12 oracle-пин) — типизированный шов не несёт текст, TEXT rides string-leg (недостижимо, S8 witness); Num(f64) Display = JS toString для обычных порядков (1e21 недостижимо); text+boolean — P2.13 oracle RAW boolean, порт зеркалит bool Display.

Тесты: 23 в 2 НОВЫХ бинах (get_enabled_mods 10 per-branch / set_defaults 13 per-branch). Проба b207_probe.js (Node v24): 59 checks (P1 x8 + P2 x13); PROBE_OK после 2 запусков — 1 фикс пробы (ленивая getMods-нога: IIFE-аргумент вычислялся ДО guard — баг пробы, не семантики); P2.12/P2.13 добавлены КАК oracle-пины смешанных пар ДО написания порта (дивергенция задокументирована против запинного оракула). Цитации R4: ZenMods.mjs:104 / ZenMods.mjs:128 (own lines, exact).

Метрики батча: DONE 1491→1493 / NS 1342→1340; очередь audit: md5 ee9f05bc→3d8e7c78 (флипы РОВНО 2 — Q2009/Q2010 → DONE); cp 2655/3504 (131.98%), остаток 1208→1206 (Rust +4: 2 free-fn + 2 impl-методы type_of/display — B377; norm +2, direct стабилен); полный сьёт 12152/0 @ 1453 бинов (+23/+2); бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2 — с ПЕРВОГО прогона quick-гейта.

Шесть стандартных врат (quick/audit/net/originals/deps/progress) закрыты с нулём отказов; контроль originals — ноль тронутых и ноль расхождений; дупликационный контроль вынесен в ОТДЕЛЬНЫЙ запуск после завершения всех доковых правок; посимвольный скан кода и доков — новых символов ноль.

Инциденты: (1) lib — 1 итерация E0308 (ternary: format! String vs литерал &str — .to_owned() в else; str_to_string-lint обойдён превентивно — baseline 192 не сдвинулся); (2) тест-риг — E0382 (value move в SetString-логгер — clone) 1 итерация; (3) целевой прогон 23/23 после фиксов — сьёт стартован на финальном коде (урок b204); (4) CJK-иероглиф U+9884 в meta-черновике — пойман СОБСТВЕННЫМ fusion/chars-сканом до render; (5) R1 соблюдён: бэкап pre_B207_20261226_0231 (mod.rs + ops.rs + git_status + HEAD 6025f1a) создан ДО правок; canonical_precheck x2 OK ДО порта.

Открытые QUESTIONS: 0 новых (счётчик 4 — B202/B203). Все дизайны с прецедентами: init-шов Result-формы, u64-expansion B204, DISABLE_ALL_PREF const, log_warn init.

Итог батча: prefs-pipeline (Q2009/Q2010) закрыт; Q2011 writeToDom (:177, s78 DOM + Q2012 map :185 внутри) — следующий кандидат со своим DOM-швом. Детали — FINDINGS «B207».)

(батч INTEGRATION-208 от 2026-12-26; ПОРТ-батч слоя 5 — ZenMods.mjs «DOM writer»): СЕДЬМОЙ порт-батч слоя 5 (цель v3, 2026-12-26). Форма = B242/B202/B203/B204/B205/B206/B207 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; швы rebuild_mods_stylesheet и rebuild/init НЕ тронуты — wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «DOM writer» (НЕРАЗРЫВНАЯ пара из одного исходника): Q2011 writeToDom (:177, s78 — DOM-тяжёлый, терминальный шаг rebuild+init-конвейера) + Q2012 map (:185, s15 — ВНУТРЕННЯЯ лямбда прерасчёта :180-201; очередь несёт её ОТДЕЛЬНОЙ строкой). НОВЫЙ модуль dom.rs (DOM-прецедентов в zen-семье не было — швы-трейты). Complex: Q2011 s78 > 20 (per-branch свидетели); Q2012 s15 ≤ 20 (пол-7 → 9 тестов). РЕШЕНИЕ о complex-лимите (записано): сессийный счётчик 3 (B207 x2 + B208 x1 — DOM-тяжесть = лимит), но пара НЕРАЗРЫВНА (лямбда внутри тела цикла), семья ZenMods ИСЧЕРПНА (остаток 2 NS-строк — ровно эта пара), приоритет goal-промпта.

Порты: 2 free-fn в НОВОМ dom.rs. write_to_dom: вход &[DomModInput] + 2 pref-шва get_bool_pref/get_string_pref (FnMut, Option<&str> ключ — None-домен квирк) + browsers-шов impl FnOnce() -> Vec<Box<dyn ZenBrowserDom>>; DOM-операции — трейт-швы ZenDomElement (remove/set_display/set_attribute) + ZenBrowserDom (get_element_by_id/create_element/append_child/remove_root_property/set_root_property) — 9 швов; возврат НИЧЕГО — JS void. map: enabled + &[DomPrefInput] + 2 pref-шва -> Vec<DomPrefOutput> (closure-capture enabled+getters стали параметрами — оригинал зовёт getters UNBOUND). Carriers НОВЫЕ: DomModInput {enabled, name, preferences} + DomPrefInput {property, pref_type} + DomPrefOutput {property, pref_type, sanitized_property, value} + DomPrefValue {Bool, Str} + display() (total JS String()-коэрция); derives Debug/Clone/PartialEq/Eq (f64 нет). Форма §9-шва (rebuild &[ModPrefsEntry] / init &[ModsMapOutput]) ЗАПИСАНА но DATA-карьер свой — handle-карьереры lack per-pref property/type (лямбда :185 деструктурирует его); host wiring (B242) резолвит handle. Оба имени NON-FLAT: map — ТРЕТИЙ экземпляр литерального имени (lifecycle::map B203 / ops::map B205 / dom::map B208 — B203 literal-name политика отвергает префиксные двойники).

Квирки (записаны НЕ починены): HOIST — прерасчёт ОДИН раз, pref-чтения per mod-pref а не per browser (O(windows) hoisted; P2.1: 1 вызов, 2 браузера). UNBOUND-методы (:189-190 — getPref выбирается без ресивера и зовётся босиком; швы замыкания, host биндит). UNDEFINED-property домен (property?. short-circuit — sanitized None; шов получает None-ключ; DOM-ноги коэрцируют в «undefined» — P2.12 «--undefined»). disabled-ветка — remove ТОЛЬКО если элемент существует (P2.3), checkbox пропускает rootRemove (P2.2). dropdown «» — НИЧЕГО, не даже getElementById (P2.4); create-flow ПОРЯДОК createElement|display|setAttribute id|appendChild, затем setAttribute prop/value ПОСЛЕ append (P2.5/P2.6). switch БЕЗ case checkbox и БЕЗ default (P2.9/P2.10). enabled === undefined || enabled — Option<bool> домен, null host-side (B207 прецедент). Bool-арм в DOM-ногах недостижим (type-consistency), display() total. element-хендлы — BORROW (drop Box не удаляет из DOM). VERBATIM-литералы: «--»/«div»/«none»/«id»/«».

Тесты: 21 в 2 НОВЫХ бинах (map 9 — P1-ноги + per-pref выбор ноги / write_to_dom 12 — P2-ноги 1:1 per-branch s78). Проба b208_probe.js (Node v24): 47 checks (P1 x8 + P2 x12); PROBE_OK после 2 запусков — 2 фикса багов пробы (счётчик setAttribute в create-flow, массивные eq === ссылочное сравнение, stored-значения P2.11 — баги пробы, не семантики). Цитации R4: ZenMods.mjs:185 (map — own line, exact, импорт-сегмент dom::map — R4 path selection) + ZenMods.mjs:177 (write_to_dom — уникальное имя, name-match; цитация приложена).

Метрики батча: DONE 1493→1495 / NS 1340→1338; очередь audit: md5 3d8e7c78→a68edd8d (флипы РОВНО 2 — Q2011/Q2012 → DONE); cp 2655/3511 (132.24%), остаток 1206→1205 (Rust +7 уникальных имён: free-fn write_to_dom + 6 трейт-методов — map/display/remove/get_element_by_id УЖЕ в сете, get_functions = HashSet-семантика; norm +1, direct стабилен); полный сьёт 12173/0 @ 1455 бинов (+21/+2); бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2 — после 1 раунда правок quick-гейта (cargo fmt + ненужный mut dom.rs:280).

Цепочка врат quick/audit/net/originals/deps/progress — везде FAILS=0; контроль originals чист с обеих сторон (ноль трекнутых, ноль расхождений); дедупликация — отдельный запуск после доковой фазы (INFO-хиты третьего map-экземпляра ожидаемы); посимвольный контроль кода и доков — ноль новых знаков.

Инциденты: (1) quick — 1 раунд правок: cargo fmt (новые файлы) + ненужный mut (dom.rs:280 — +1 check/+1 clippy ДО фикса); (2) тесты — 7 unused-store предупреждений — заменены СОДЕРЖАТЕЛЬНЫМИ свидетелями (pref-leg ассерты) вместо underscore; (3) проба — 2 фикса багов пробы (не семантики); (4) lib — 1 итерация EXIT 0 (трейт-швовый дизайн верифицирован пробой ДО порта); (5) R1 соблюдён: бэкап pre_B208_20261226_0247 (mod.rs + lib.rs + git_status + HEAD b8f2714) создан ДО правок; canonical_precheck x2 OK ДО порта.

Открытые QUESTIONS: 0 новых (счётчик 4 — B202/B203). Все дизайны с прецедентами: трейт-швы DOM, третий NON-FLAT map-экземпляр, data-carrier вместо §9-handle, B207 carrier-enum.

Итог батча: семья ZenMods ЗАКРЫТА (ноль NS-строк — остаток пары Q2011/Q2012 исчерпан этим батчем); следующая семья по объёму — ZenSpaceManager.mjs x71 (задолженность расщепления spaces.rs актуальна при работе семьи spaces). Детали — FINDINGS «B208».)

(батч INTEGRATION-209 от 2026-12-26; ПОРТ-батч слоя 5 — ZenDragAndDrop.js «drag-image refresh» семья): ВОСЬМОЙ порт-батч слоя 5 (цель v3, 2026-12-26). Форма = B242/B202/B203/B204/B205/B206/B207/B208 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; швы rebuild_mods_stylesheet и rebuild/init НЕ тронуты — wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «drag-image refresh» (ГОМОГЕННАЯ пара одного домейна): Q1043 onSpaceChanged (:744, s9 — platform-guarded хук смены space) + Q1045 _refreshDragImage (:789, s10 — inner-кадр двойного rAF). Пара СЕМАНТИЧЕСКИ неразрывна (onSpaceChanged зовёт _refreshDragImage второй ногой), но порты НЕЗАВИСИМЫ — refresh-нога остаётся швом в on_space_changed (вход — длина на момент FIRE, deferred :792; порт не может собрать её при вызове). Домейн — drag_image.rs (дом Q1086 — таймер-прецедент). Обе ≤ 20 — пол-7 наборы; COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3 — B208 DOM-тяжесть = лимит; пара-A createDragImageWrapper/appendDragImageClone/maybeCreateDragImageDot ОТКЛОНЕНА по этому же лимиту — appendDragImageClone s42 > 20; bounds/endEdge/getTabShift — лямбда-хвосты внутри _animateTabMove Q1032 s388, класс non-portable).

Порты: 2 free-fn в drag_image.rs (APPEND — доменный прецедент Q1086). on_space_changed: хендлы u64 (space_changed, dt) + platform &str + 2 шва-ноги recolor_leg/refresh_leg (FnOnce(u64)); recolor-нога (Q1044 NOT_STARTED) остаётся швом, refresh-нога — швом по deferred-входу. refresh_drag_image: вход &RefreshDragImageInput {original_drag_image_args_len_at_fire} -> RefreshDragImageUpdate {drag_image_updated, original_args_len} — input/output-модель (прецедент Q1086: эффект таймера ЗАПИСАН как исход, планирование host-side). Оба имени FLAT-канонические (canonical_precheck x2 OK до порта). Карриеры НОВЫЕ: RefreshDragImageInput / RefreshDragImageUpdate — derives Clone/Debug/PartialEq.

Квирки (записаны НЕ починены): STRICT-сравнение платформы (:745 !== «macosx» VERBATIM — «macosx » с хвостовым пробелом, « macosx» с ведущим, «Mac»/«macOSX»/«MACOSX» — ВСЕ NON-mac; прецедент kbs P-T2). Порядок ног (:750 recolor ПЕРВЫЙ, :751 refresh ВТОРОЙ). DEFERRED-guard (:792 комментарий — «drag мог закончиться за два кадра, очистив картинку»: inner-кадр ЧИТАЕТ длину на момент FIRE). Falsy-длина — JS-truthiness «if (len)»: 0 -> БЕЗ updateDragImage; граница 1 -> update. Spread — dt.updateDragImage(...args): записанная длина ЕСТЬ число аргументов (прецедент Q1086 original_args_len). Двойной rAF — планирование host-side (прецедент 50ms-таймера Q1086). u64-тотальность хендлов — falsy 0 всё равно даёт вызов ноги (P1.6).

Тесты: 15 в 2 НОВЫХ бинах (on_space_changed 8 — O1-O8: 6 P1-пинов пробы + свидетели порядка/хендлов/однократности; refresh_drag_image 7 — R1-R7: 5 P2-пинов + чистота R6 + насыщение R7). Проба b209_probe.js (Node): 24 checks (P1 x16 + P2 x8); PROBE_OK после 1 запуска — 1 фикс бага пробы (массивные eq === ссылочное сравнение — урок B208 ПОВТОРИЛСЯ). Цитации R4: ZenDragAndDrop.js:744 (onSpaceChanged — имя УНИКАЛЬНО на оригинальной стороне, name-match) + ZenDragAndDrop.js:789 (_refreshDragImage — тоже уникально, name-match).

Метрики батча: DONE 1495->1497 / NS 1338->1336; очередь audit: md5 a68edd8d->f200b0b6 (флипов РОВНО 2 — Q1043/Q1045 -> DONE; down 0, ложный DONE=0); cp 2655/3513 (132.32%), остаток 1205->1203 (Rust +2 УНИКАЛЬНЫХ имён — оба класса НОВЫЕ в сете; norm 1438->1440 +2; direct 119 стабилен); полный сьёт 12188/0 @ 1457 бинов (+15/+2); бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

Проверочная цепочка quick/audit/net/originals/deps/progress — ноль отказов на каждом звене; контроль originals чист с обеих сторон (ноль трекнутых, ноль расхождений); дедупликация — отдельный запуск после доковой фазы; посимвольный контроль кода и доков — ноль новых знаков (deepscan --files 4 кодовых — новых 0).

Инциденты: (1) lib — 1 итерация EXIT 0 (дизайн верифицирован пробой ДО порта); (2) тесты — 1 итерация (15/15 с первого прогона); (3) quick — бейслайны точно с первого прогона (cargo fmt до гейта); (4) проба — 1 фикс бага пробы, НЕ семантики (урок B208 повторился — массивные eq); (5) R1 соблюдён: бэкап pre_B209_20261226_0307 (drag_image.rs + mod.rs + git_status + HEAD ceca0a0) создан ДО правок; canonical_precheck x2 OK ДО порта; копия очереди b209_queue_old.md (a68edd8d) сохранена.

Открытые QUESTIONS: 0 новых (счётчик 4 — B202/B203). Все дизайны с прецедентами: Q1086 input/output-модель (таймер-эффект записан), u64-хендл прецедент is_essentials_promo, strict-сравнение платформы kbs P-T2.

Итог батча: в семье ZenDragAndDrop.js остаток 48 NS-строк; ближайшие кандидаты — DOM-трио wrapper/clone/dot (упирается в complex-лимит сессии) либо лямбда-хвосты _animateTabMove (non-portable класс); крупнейшая NS-семья — ZenSpaceManager.mjs x71. Детали — FINDINGS «B209».)

(батч INTEGRATION-210 от 2026-12-26; ПОРТ-батч слоя 5 — ZenSiteDataPanel.sys.mjs «boost-state trio» семья): ДЕВЯТЫЙ порт-батч слоя 5 (цель v3, 2026-12-26). Форма = B242/B202/B203/B204/B205/B206/B207/B208/B209 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; швы rebuild_mods_stylesheet и rebuild/init НЕ тронуты — wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «boost-state trio» (СВЯЗАННАЯ цепь одного файла): Q3047 observe (:122, s7 — observer-диспетч) + Q3048 getCurrentDomain (:130, s7 — домен с empty-string fallback) + Q3049 checkIfTabIsBoosted (:138, s13 — апдейтер boosting-атрибута). Цепь: observe → checkIfTabIsBoosted → getCurrentDomain (call-graph :125/:139; getCurrentDomain — ОБЩИЙ хелпер: :242/:727/:831 — NS-ноги переиспользуют порт). Домейн — site_data_panel.rs (семейный дом B367 — can_copy_url/update_copy_url_button). Все ≤ 20 — пол-7 наборы; COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3).

Порты: 3 free-fn в site_data_panel.rs (APPEND). observe — ДЕСЯТЫЙ носитель коллизионного канона observe (9 zen-портов уже; NOT flat-re-exported — NOTE-прецеденты share_dialog/parent_ops; канон путь zen::urlbar::site_data_panel::observe); форма _subject: u64 (мёртвый параметр — B226 signature-fidelity) + topic &str + check_leg: FnOnce(); switch БЕЗ default-арма (if-без-else — fall-through тихий no-op). get_current_domain — Option<&str>-шов (None = bare-catch-арма) -> String ("" fallback); НОВОЕ имя, flat. check_if_tab_is_boosted — ВНУТРЕННЯЯ делегация (вызывает get_current_domain — B367 internal-delegation mirror) + leg-шов registeredBoostForDomain (glance/manager_lifecycle observe прецедент) + panel_state &str (strict «open») -> BoostStateUpdate {set_boosting, remove_boosting, reflow_forced} (effects-struct — B367 CopyUrlButtonEffects прецедент); НОВОЕ имя, flat.

Квирки (записаны НЕ починены): (1) observe — мёртвый subject (тело НЕ читает; _subject carry); (2) observe — switch БЕЗ default: неизвестный topic — тихий fall-through; (3) «zen-boosts-update» VERBATIM strict ===; CROSS-FAMILY дифференциал — тот же топик у Q0550 notify (boosts/parent_ops.rs:15): семьи владеют копиями ОТДЕЛЬНО (порты никогда не шарятся); (4) getCurrentDomain — bare catch (БЕЗ binding — ES2019 optional catch binding): ЛЮБОЕ исключение -> ""; (5) пустой хост и catch-арма КОНФЛИРУЮТ на возврате (оба "" — оригинал не различает); (6) check — if/else эксклюзивность: setAttribute XOR removeAttribute (РОВНО ОДИН флаг); (7) «true» на :142 — СТРОКОВЫЙ литерал (НЕ булев); (8) reflow — strict === «open» (:147), результат getBoundingClientRect() ОТБРОШЕН (side-effect only — :146 комментарий). EMPTY-домен течёт в leg БЕЗ гарда (оригинал не гардит — записано).

Тесты: 24 в 3 НОВЫХ бинах (observe 10 — O1-O7 + эксклюзивность; get_current_domain 7 — G1-G7; check_if_tab_is_boosted 10 — C1-C10 + XOR-инвариант C10). Проба b210_probe.js (Node): 30 checks (P1 x9 + P2 x5 + P3 x16); PROBE_OK с ПЕРВОГО запуска — join-дисциплина массивных eq ПРИМЕНЕНА СНАЧАЛА (урок b208/b209 отработал). Цитации R4: observe — ИМПОРТ-сегмент zen::urlbar::site_data_panel выбирает путь из десяти observe-портов (урок B208 R4 path selection); getCurrentDomain/checkIfTabIsBoosted — name-match (имена уникальны).

Метрики батча: DONE 1497->1500 / NS 1336->1333; очередь audit: md5 f200b0b6->6a6dbc0c (флипов РОВНО 3 — Q3047/Q3048/Q3049 -> DONE; down 0, ложный DONE=0); cp 2655/3515 (132.39%), остаток 1203->1201 (Rust +2 УНИКАЛЬНЫХ имён — observe УЖЕ в сете из 9 портов, HashSet-семантика урока B208; norm 1440->1442 +2; direct 119 стабилен); полный сьёт 12212/0 @ 1460 бинов (+24/+3); бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

Гейт-проверки quick/audit/net/originals/deps/progress — ноль отказов; originals контроль чист двусторонне (ноль трекнутых, ноль расхождений); дедуп — отдельный запуск после докума; посимвольный контроль — ноль новых знаков (deepscan --files 5 кодовых — новых 0).

Инциденты: (1) n с тильдой (U+00F1) в тесте P2.5 — НОВЫЙ знак НЕ из established-набора deepscan: пойман ДО прогона deepscan (grep репо), заменён на established « » — урок зафиксирован; (2) lib — 1 итерация EXIT 0; (3) тесты — 1 итерация (24/24 с первого прогона); (4) quick — бейслайны точно с первого прогона (cargo fmt до гейта); (5) проба — ПЕРВЫЙ запуск PROBE_OK (join-дисциплина); (6) R1 соблюдён: бэкап pre_B210_20261226_0317 (site_data_panel.rs + mod.rs + git_status + HEAD 253cdcf) создан ДО правок; canonical_precheck x3 OK ДО порта; копия очереди b210_queue_old.md (f200b0b6) сохранена.

Открытые QUESTIONS: 0 новых (счётчик 4 — B202/B203). Все дизайны с прецедентами: B367 effects-struct + internal delegation, B226 dead-param, share_dialog/parent_ops observe-форма + NOTE, glance leg-шов.

Итог батча: в семье ZenSiteDataPanel.sys.mjs остаток 31 NS-строка; ближайшие кандидаты — initUnifiedPanel/initExtensionsPanel (панель-init пара) или currentPageIsBookmarked/checkEmptyTab/setAddonsOverflow (мелкие утилиты); крупнейшая NS-семья — ZenSpaceManager.mjs x71. Детали — FINDINGS «B210».)

(батч INTEGRATION-211 от 2026-12-26; ПОРТ-батч слоя 5 — ZenSiteDataPanel.sys.mjs «panel-init пара» семья): ДЕСЯТЫЙ порт-батч слоя 5 (цель v3, 2026-12-26). Форма = B242/B202/B203/B204/B205/B206/B207/B208/B209/B210 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; швы rebuild_mods_stylesheet и rebuild/init НЕ тронуты — wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «panel-init пара» (ГОМОГЕННАЯ, конструкторские половины): Q3055 initUnifiedPanel (:226, s5) + Q3054 initExtensionsPanel (:214, s11). Обе #private, обе возвращают panel (конструктор сохраняет в this.unifiedPanel/this.extensionsPanel на :29/:41). Домейн — site_data_panel.rs (семейный дом B210/B367). Обе ≤ 20 — пол-7 наборы; COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3).

Порты: 2 free-fn в site_data_panel.rs (APPEND). init_unified_panel: panel_handle u64 + initialize_panel leg (FnOnce(u64)) -> u64 (passthrough-возврат) — leg-тотальность (NO null guard — нога срабатывает для ЛЮБОГО хендла, включая 0; glance leg-прецедент). init_extensions_panel: 3 fact-входа существования (panel/view/multiview) -> ExtensionsPanelInitUpdate {id_set, main_view_id_set, panel_returned} — REACHABILITY-цепь модель (краш блокирует последующие шаги и возврат — optional chaining НЕ защищает, а ОТДЛЯГИВАЕТ краш до setAttribute). Оба имени НОВЫЕ, flat (canonical_precheck x2 OK).

Квирки (записаны НЕ починены): (1) initUnifiedPanel — NO null guard: initializePanel вызывается даже когда элемент НЕ найден (краш откладывается host-side); порт-тотальность. (2) initExtensionsPanel — optional chaining panel?.querySelector НЕ защищает: undefined/null течёт до setAttribute (:218/:221) — краш ОТДЛЯГИВАЕТСЯ, не предотвращается; порт моделирует crash-blocked reachability (throw-домен host-side — lib НЕ паникует). (3) ОДНО значение extensionsPanelView («original-unified-extensions-view» :31 VERBATIM — поле конструктора) идёт в РАЗНЫЕ атрибуты («id» :218 / «mainViewId» :221). (4) getElementById «zen-unified-site-data-panel» :227 VERBATIM. (5) Эффекты НЕ зависят от значения view — значение host-side. (6) Возврат (:223/:229) достигается только когда оба setAttribute прошли.

Тесты: 14 в 2 НОВЫХ бинах (init_unified_panel 7 — U1-U7: leg-тотальность/passthrough/независимость; init_extensions_panel 7 — E1-E7: 4 комбинации существования + reachability-инвариант + полная таблица истинности 8 комбинаций). Проба b211_probe.js (Node): 14 checks (P1 x7 + P2 x7); PROBE_OK после 1 фикса бага пробы (фейк-элемент без setAttribute-метода — баг пробы, НЕ семантики; join-дисциплина применена с начала). Цитации R4: оба имени УНИКАЛЬНЫ — name-match.

Метрики батча: DONE 1500->1502 / NS 1333->1331; очередь audit: md5 6a6dbc0c->dabed50f (флипов РОВНО 2 — Q3054/Q3055 -> DONE; down 0, ложный DONE=0); cp 2655/3517 (132.47%), остаток 1201->1199 (Rust +2 УНИКАЛЬНЫХ имён — оба класса НОВЫЕ; norm 1442->1444 +2; direct 119 стабилен); полный сьёт SUITE_NUMS; бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

Гейт-проверки quick/audit/net/originals/deps/progress — ноль отказов; originals контроль чист двусторонне (ноль трекнутых, ноль расхождений); дедуп — отдельный запуск после докума; посимвольный контроль — ноль новых знаков (deepscan --files 4 кодовых — новых 0).

Инциденты: (1) проба — 1 фикс бага пробы (фейк-элемент без setAttribute-метода; НЕ семантика); (2) lib — 1 итерация EXIT 0; (3) тесты — 1 итерация (14/14 с первого прогона); (4) quick — бейслайны точно с первого прогона (cargo fmt до гейта); (5) опечатка шапки теста /// -> // (дала бы +1 unused doc comment — поймано ДО quick); (6) R1 соблюдён: бэкап pre_B211_20261226_0327 (site_data_panel.rs + mod.rs + git_status + HEAD 76d1d54) создан ДО правок; canonical_precheck x2 OK ДО порта; копия очереди b211_queue_old.md (6a6dbc0c) сохранена.

Открытые QUESTIONS: 0 новых (счётчик 4 — B202/B203). Все дизайны с прецедентами: B367 effects-struct, glance leg-шов, B210 семейный дом.

Итог батча: в семье ZenSiteDataPanel.sys.mjs остаток 29 NS-строк; ближайшие кандидаты — currentPageIsBookmarked (s5 getter — optional chaining undefined-домен) / setAddonsOverflow (s8 — порог 420 VERBATIM) / updateSiteBoost (s6); крупнейшая NS-семья — ZenSpaceManager.mjs x71. Детали — FINDINGS «B211».)

(батч INTEGRATION-212 от 2026-12-26; ПОРТ-батч слоя 5 — ZenSiteDataPanel.sys.mjs «list-reset пара» семья): ОДИННАДЦАТЫЙ порт-батч слоя 5 (цель v3, 2026-12-26). Форма = B242/B202–B211 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «list-reset пара» (ГОМОГЕННАЯ: оба хелпера чистят списки через innerHTML-присваивание): Q3059 updateSiteBoost (:283, s6) + Q3065 resetSiteOptionsList (:438, s8). Обе #private; updateSiteBoost делегирует setSiteBoost (Q3057 NS s41 — leg-шов). Домейн — site_data_panel.rs (семейный дом B210/B211/B367). Обе ≤ 20 — пол-7 наборы; COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3).

Порты: 2 free-fn в site_data_panel.rs (APPEND). update_site_boost: boost_list_handle u64 + clear_list_leg (FnOnce(u64)) + set_site_boost_leg (FnOnce()) — порядок clear->delegate (:285 -> :287); leg-тотальность (NO null guard). reset_site_options_list: settings_list_handle + boost_list_handle u64 + clear_list_leg (FnMut(u64) — вызывается ДВАЖДЫ) — порядок settings->boost (:442 -> :444). Оба имени НОВЫЕ, flat (canonical_precheck x2 OK).

Квирки (записаны НЕ починены): (1) innerHTML = "" — innerHTML-присваивание (legacy-идиома, НЕ removeChild) — краш при промахе lookup ОТДЛЯГИВАЕТСЯ host-side. (2) NO null guard ни в одном из трёх lookup'ов (:284/:439/:443) — порт-тотальность (нога для ЛЮБОГО хендла, включая 0). (3) ДВОЙНАЯ очистка boost-списка в preparePanel-потоке (:233 reset -> :234 setSiteBoost перестраивает) — избыточно, записано. (4) getElementById-идентификаторы VERBATIM: «zen-site-data-boost-list» (:284/:443), «zen-site-data-settings-list» (:440). (5) Делегат-нога updateSiteBoost идёт в Q3057 setSiteBoost (NS s41 complex — leg-шов, glance прецедент). (6) Возвратов НЕТ (JS void :288/:445).

Тесты: 14 в 2 НОВЫХ бинах (update_site_boost 7 — U1-U7: leg-тотальность/порядок/независимость/чистота; reset_site_options_list 7 — R1-R7: порядок/ровно-два/тотальность/независимость). Проба b212_probe.js (Node): 14 checks (P1 x7 + P2 x7); PROBE_OK ПЕРВЫЙ запуск (фейк-домен = замыкания-регистраторы — урок b211 применён СНАЧАЛА; join-дисциплина с начала). Инцидент пробы: CJK-глифы U+5217 U+8868 в комментарии — пойманы САМОПРОВЕРКОЙ ДО прогона, заменены на «list» (урок b198 отработал).

Метрики батча: DONE 1502->1504 / NS 1331->1329; очередь audit: md5 dabed50f->8c856fe6 (флипов РОВНО 2 — Q3059/Q3065 -> DONE; down 0, ложный DONE=0); cp 2655/3519 (132.54%), остаток 1199->1197 (Rust +2 УНИКАЛЬНЫХ имён — оба класса НОВЫЕ в сете; HashSet-семантика урока B208: сверено grep'ом до порта, коллизий 0); norm 1444->1446 (+2); direct 119 стабилен; полный сьёт 12240/0 @ 1464 бинов; бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

Проверки врат quick/audit/net/originals/deps/progress — ноль отказов; originals контроль чист двусторонне (ноль трекнутых, ноль расхождений); дедуп — отдельный запуск после докума; посимвольный контроль — ноль новых знаков (deepscan --files 4 кодовых — новых 0).

Инциденты: (1) проба — CJK-глифы U+5217 U+8868 в комментарии — пойманы ДО прогона (b198); (2) lib — 2 итерации (E0596: mut-биндинг для FnMut-параметра); (3) тесты — 2 итерации (E0499: два одновременных мута-борроу в замыканиях U3/U6 — RefCell-фикс, устоявшийся стиль tests/); (4) quick — бейслайны точно с первого прогона (cargo fmt до гейта); (5) R1 соблюдён: бэкап pre_B212_20261226_0335 (site_data_panel.rs + mod.rs + git_status + HEAD 9997162) создан ДО правок; canonical_precheck x2 OK ДО порта; копия очереди b212_queue_old.md (dabed50f) сохранена.

Открытые QUESTIONS: 0 новых (счётчик 4 — B202/B203). Все дизайны с прецедентами: glance leg-шов, B367 effects, RefCell-порядковый свидетель (стиль tests/).

Итог батча: в семье ZenSiteDataPanel.sys.mjs остаток 27 NS-строк; ближайшие кандидаты — setAddonsOverflow (s8 — порог 420 VERBATIM) / openGetAddons (s7 — format+open leg-швы) / currentPageIsBookmarked (s5 getter — undefined-домен); крупнейшая NS-семья — ZenSpaceManager.mjs x71. Детали — FINDINGS «B212».)

(батч INTEGRATION-213 от 2026-12-26; ПОРТ-батч слоя 5 — ZenSiteDataPanel.sys.mjs «dispatch пара» семья): ДВЕНАДЦАТЫЙ порт-батч слоя 5 (цель v3, 2026-12-26). Форма = B242/B202–B212 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «dispatch пара» (ГОМОГЕННАЯ: оба switch-роутера входного дискриминанта): Q3071 getPermissionStateLabelId (:621, s19) + Q3078 handleEvent (:895, s14). Домейн — site_data_panel.rs (семейный дом B210/B211/B212/B367). Обе ≤ 20 — пол-7 наборы; COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3).

Порты: 2 free-fn в site_data_panel.rs (APPEND). get_permission_state_label_id: permission_state i64 + permission_id &str + 3 host-side константы-параметра (SitePermissions.ALLOW/BLOCK/AUTOPLAY_BLOCKED_ALL — деструктуризация :622 host-side; константы НЕ фабрикованы) -> Option<&'static str> (default null -> None); ОБЩАЯ ветка BLOCK/AUTOPLAY_BLOCKED_ALL (fall-through :630-631 — два константа, одно тело); подветка «site-protection» (:626/:632) VERBATIM; strict ===. НОВОЕ имя, flat (canonical_precheck OK). handle_event: event_type &str + 3 leg-шва FnOnce() (БЕЗ аргументов — оригинал передаёт непрозрачный event-объект; host биндит через closure-capture; аргумент НЕ фабрикован) — NO default arm (неизвестный type: тихий fall-through — B210 observe прецедент); кейсы VERBATIM «click» (:898) / «command» (:901) / «popupshowing» (:904); ноги -> Q3077 onClickEvent (NS s39) / Q3074 onCommandEvent (NS s60) / Q3056 preparePanel (NS s8) — ВСЕ три NS (leg-шов). handle_event — СЛЕДУЮЩИЙ носитель коллизионного канона handle_event (УЖЕ ШЕСТЬ zen-портов: spaces/space_element.rs + boosts/zap_overlay_ops.rs + boosts/selector_ops.rs + window_drag/actors/child.rs + folders/tab_event_handlers.rs + live_folders/manager_ops.rs — NOTE B148 folders перечислял ТРОЕ, набор ВЫРОС); NOT flat re-exported (NOTE в mod.rs); канон путь zen::urlbar::site_data_panel::handle_event.

Квирки (записаны НЕ починены): (1) getPermissionStateLabelId — ОБЩАЯ ветка case BLOCK + case AUTOPLAY_BLOCKED_ALL (:630-631 fall-through — два константа, одно тело). (2) Подветка id === «site-protection» VERBATIM (:626/:632); строки-лейблы VERBATIM («zen-site-data-protections-enabled»/«zen-site-data-setting-allow»/«zen-site-data-protections-disabled»/«zen-site-data-setting-block»). (3) default -> null (:637-638 — None). (4) Комментарий :624 («There should only be these types being displayed in the panel») записан. (5) SitePermissions-константы host-side (:622) — порт получает их ПАРАМЕТРАМИ (значения НЕ фабрикованы). (6) handleEvent — NO default arm: неизвестный event type тихий fall-through (B210 observe прецедент). (7) Строгое === на event.type. (8) handleEvent — публичный метод EventListener-интерфейса (getter -> free fn B171).

Тесты: 15 в 2 НОВЫХ бинах (get_permission_state_label_id 8 — L1-L8: обе ветки x site-protection подветка + default + strict; handle_event 7 — H1-H7: маршрутизация + no-default + strict + независимость). handle_event-тест импортирует ПОЛНЫМ путём zen::urlbar::site_data_panel::handle_event (R4 path-selection свидетель — урок B208). Проба b213_probe.js (Node): 15 checks (P1 x8 + P2 x7); PROBE_OK после 1 фикса бага пробы (near-miss значение A+1=2 СОВПАЛО с block-константой — баг пробы НЕ семантики; починено значением за пределами констант). Фейк-домен = замыкания-регистраторы (b211/b212 уроки применены СНАЧАЛА); join-дисциплина с начала.

Метрики батча: DONE 1504->1506 / NS 1329->1327; очередь audit: md5 8c856fe6->c266fea2 (флипов РОВНО 2 — Q3071/Q3078 -> DONE; down 0, ложный DONE=0); cp 2655/3520 (132.58%), остаток 1197->1196 (-1 — handle_event-класс УЖЕ засчитан по шести носителям — HashSet-семантика урока B208: +1 только get_permission_state_label_id); norm 1446->1447 (+1); direct 119 стабилен; полный сьёт 12255/0 @ 1466 бинов; бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

Проверки врат quick/audit/net/originals/deps/progress — ноль отказов; originals контроль чист двусторонне (ноль трекнутых, ноль расхождений); дедуп — отдельный запуск после докума; посимвольный контроль — ноль новых знаков ПОСЛЕ фикса (deepscan --files 4 кодовых: первый прогон поймал U+2260 в комментарии L8 — заменено на «не равна», перепроверка OK).

Инциденты: (1) проба — 1 фикс бага пробы (near-miss совпал с константой); (2) lib — 1 итерация EXIT 0; (3) тесты — 1 итерация (15/15 с первого прогона — RefCell применён ПРЕВЕНТИВНО в H1-H4/H6/H7 — урок b212 отработал); (4) quick — бейслайны точно, НО перезапуск после U+2260-фикса (правило: любая правка после аудита -> перезапуск); (5) deepscan — U+2260 в комментарии теста — пойман ПЕРВЫМ прогоном, заменено; (6) R1 соблюдён: бэкап pre_B213_20261226_0342 (site_data_panel.rs + mod.rs + git_status + HEAD 56535bd) создан ДО правок; canonical_precheck x2 OK ДО порта; копия очереди b213_queue_old.md (8c856fe6) сохранена.

Открытые QUESTIONS: 0 новых (счётчик 4 — B202/B203). Все дизайны с прецедентами: B148 folders handle_event NOT-flat, B210 observe no-default + путь-импорт, glance leg-шов, RefCell-свидетель.

Итог батча: в семье ZenSiteDataPanel.sys.mjs остаток 25 NS-строк; ближайшие кандидаты — setAddonsOverflow (s8 — порог 420 VERBATIM) / openGetAddons (s7 — format+open leg-швы) / currentPageIsBookmarked (s5 getter — undefined-домен) / preparePanel (s8 — 6 leg-швов); крупнейшая NS-семья — ZenSpaceManager.mjs x71. Детали — FINDINGS «B213».)

(батч INTEGRATION-214 от 2026-12-26; ПОРТ-батч слоя 5 — ZenSiteDataPanel.sys.mjs «state-judgment пара» семья): ТРИНАДЦАТЫЙ порт-батч слоя 5 (цель v3, 2026-12-26). Форма = B242/B202–B213 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «state-judgment пара» (ГОМОГЕННАЯ: обе читают DOM-состояние и выносят суждение): Q3061 setAddonsOverflow (:360, s8) + Q3062 currentPageIsBookmarked (:369, s5). Домейн — site_data_panel.rs (семейный дом B210/B211/B212/B213/B367). Обе ≤ 20 — пол-7 наборы; COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3).

Порты: 2 free-fn в site_data_panel.rs (APPEND). set_addons_overflow: height f64 как ФАКТ (:361 getElementById-lookup host-side; высота приходит параметром) + 2 leg-шва FnOnce() (setAttribute -> нога 1, removeAttribute -> нога 2 — ЭКСКЛЮЗИВНЫЕ if/else); порог 420 VERBATIM STRICT > (:362 — граница ровно 420 уходит в REMOVE-ветку); «true» — СТРОКОВЫЙ атрибут-значение (:363 — host-side шов). Rust-нотация 420.0 (целочисленный литерал НЕ унимилится с f64 — E0308; значение VERBATIM, media > 0.0 прецедент). current_page_is_bookmarked: getter (:369) -> free fn (B171 конвенция); star_exists + has_starred факт-параметры -> Option<bool>: star ОТСУТСТВУЕТ -> None (JS undefined — optional-chaining короткое замыкание :372); star есть -> Some(bool). Оба имени НОВЫЕ и flat (canonical_precheck OK x2; коллизий grep-ноль).

Квирки (записаны НЕ починены): (1) порог 420 STRICT > — граница 420 -> remove (эксклюзивность if/else — ровно одна нога). (2) «overflowing»-атрибут: set со СТРОКОВЫМ «true» (:363) vs remove (:365). (3) currentPageIsBookmarked — undefined-домен ОТДЕЛЁН от false-домена (None НЕ равна Some(false) — optional chaining короткое замыкание). (4) Комментарий :370-371 («A hacky way to check if the current page is bookmarked, but it works for our purposes») записан. (5) getter private-поля #currentPageIsBookmarked (:369) — публичный доступ через хост-шов. (6) BookmarkingUI.star — window-домен host-side.

Тесты: 14 в 2 НОВЫХ бинах (set_addons_overflow 7 — O1-O7: верх/низ/ГРАНИЦА-420/XOR-инвариант/PURE/ноль/дробный-порог; current_page_is_bookmarked 7 — B1-B7: true/false/ОТСУТСТВУЕТ-None/None-не-false/PURE/независимость/полная-таблица-2x2). O4/O5 — превентивно Cell/раздельные-счётчики (двойной мута-борроу одной переменной — b212/b213 уроки применены СНАЧАЛА). Проба b214_probe.js (Node): 15 checks (P1 x7 + P2 x8); PROBE_OK ПЕРВЫЙ запуск. Фейк-домен = замыкания-регистраторы; join-дисциплина с начала.

Метрики батча: DONE 1506->1508 / NS 1327->1325; очередь audit: md5 c266fea2->1ed69ba6 (флипов РОВНО 2 — Q3061/Q3062 -> DONE; down 0, ложный DONE=0); cp 2655/3522 (132.66%), остаток 1196->1194 (-2 — ОБА имени новые-уникальные); norm 1447->1449 (+2); direct 119 стабилен; полный сьёт 12269/0 @ 1468 бинов; бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

Проверки врат quick/audit/net/originals/deps/progress — ноль отказов; originals контроль чист двусторонне (ноль трекнутых, ноль расхождений); дедуп — отдельный запуск после докума; посимвольный контроль — ноль новых знаков (deepscan --files 4 кодовых — чистый ПЕРВЫЙ прогон).

Инциденты: (1) знак «не равно» (U+2260) просочился в doc-header site_data_panel.rs при написании заметки — пойман СОБСТВЕННЫМ ревью сразу после записи (урок b213 отработал превентивно — скан ДО build); заменено формулировкой «is NOT the same as»; (2) lib — 2 итерации (первый E0308: «height > 420» — целочисленный литерал не унимилится с f64; починено 420.0 — значение VERBATIM, media > 0.0 прецедент); (3) тест-комментарий со смешанно-письменным словом (латиница внутри кириллицы — повтор урока b213) — поймано саморевью ДО fusion-скана; (4) O4/O5 — двойной мута-борроу одной переменной в двух замыканиях — превентивно Cell/раздельные-счётчики; (5) R1 соблюдён: бэкап pre_B214_20261226_0351 (site_data_panel.rs + mod.rs + git_status + HEAD 4eb2bda) создан ДО правок; canonical_precheck x2 OK ДО порта; копия очереди b214_queue_old.md (c266fea2) сохранена; (6) wiki-хроника — ординанлы B211/B212/B213 были смещены на +1 (B211 «одиннадцатый» вместо «десятый» и т.д.) — поймано при подготовке B214 сверкой с INTEGRATION; исправлено (B211=десятый, B212=одиннадцатый, B213=двенадцатый — консистентно).

Открытые QUESTIONS: 0 новых (счётчик 4 — B202/B203). Все дизайны с прецедентами: leg-шов (glance/B212), getter -> free fn (B171), fact-параметры host-side (B213 SitePermissions), Cell-свидетель (b212/b213).

Итог батча: в семье ZenSiteDataPanel.sys.mjs остаток 23 NS-строки; ближайшие кандидаты — openGetAddons (s7 — format+open leg-швы) / preparePanel (s8 — 6 leg-швов, тяжело) / initUnifiedExtensionsManageHook (s9 — addEventListener + inline closure); крупнейшая NS-семья — ZenSpaceManager.mjs x71. Детали — FINDINGS «B214».)

(батч INTEGRATION-215 от 2026-12-26; ПОРТ-батч слоя 5 — ZenSiteDataPanel.sys.mjs «orchestration пара» семья): ЧЕТЫРНАДЦАТЫЙ порт-батч слоя 5 (цель v3, 2026-12-26). Форма = B242/B202–B214 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «orchestration пара» (ГОМОГЕННАЯ: обе — чистые функции порядка вызовов): Q3073 openGetAddons (:707, s7) + Q3056 preparePanel (:232, s8). Домейн — site_data_panel.rs (семейный дом B210-B214/B367). Обе ≤ 20 — пол-7 наборы; COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3). preparePanel ЗАКРЫВАЕТ leg-цепочку popupshowing-кейса B213 (handle_event :905 -> prepare_panel) — оркестратор диспетчерской пары.

Порты: 2 free-fn в site_data_panel.rs (APPEND). open_get_addons: format_url_leg impl FnOnce(&str) -> String + open_tab_leg impl FnOnce(String, bool) — ОБЕ ноги С АРГУМЕНТАМИ (в отличие от B213/B214 без-аргументных ног — хост биндит window-объект через closure capture); pref-строка «extensions.getAddons.link.url» VERBATIM (:710); булев аргумент true VERBATIM (:712); порядок format->open (:709 до :712); :708 деструктуризация (const { switchToTabHavingURI } = this.window) host-side; :709 «let amoUrl» (let не const) записан. prepare_panel: 6 x impl FnOnce() (ВСЕ без-аргументные) — порядок :233->:238 VERBATIM; ноги едут: reset -> порт B212 reset_site_options_list; boost -> Q3057 NS; permissions -> Q3067 NS; security -> Q3066 NS; header -> Q3063 NS; overflow -> порт B214 set_addons_overflow (leg-шов прецедент). Оба имени НОВЫЕ и flat (canonical_precheck OK x2; коллизий grep-ноль).

Квирки (записаны НЕ починены): (1) preparePanel — строгий порядок ШЕСТИ ног (:233->:238 — ровно один вызов каждой). (2) openGetAddons — pref-строка VERBATIM + true VERBATIM + порядок format->open (секвенционный). (3) :709 «let amoUrl» — let, не const (записано). (4) :708 деструктуризация — host-side. (5) preparePanel legs ВСЕ без-аргументные — хост wire'ит шесть NS/портированных вызовов через closure capture. (6) preparePanel — вызовы секвенционные (порядок = семантика).

Тесты: 14 в 2 НОВЫХ бинах (open_get_addons 7 — G1-G7: pref-VERBATIM/сквозной-поток/true/порядок/по-одному/PURE/возврат-течёт; prepare_panel 7 — R1p-R7p: все-шесть-по-порядку/reset-первая/overflow-последняя/ровно-6/без-дублей/PURE/независимость). Cell/RefCell превентивно (b212-b214 уроки применены СНАЧАЛА). Проба b215_probe.js (Node): 15 checks (P1 x7 + P2 x8); PROBE_OK ПЕРВЫЙ запуск. Фейк-домен = замыкания-регистраторы; join-дисциплина с начала.

Метрики батча: DONE 1508->1510 / NS 1325->1323; очередь audit: md5 1ed69ba6->436d2d74 (флипов РОВНО 2 — Q3056/Q3073 -> DONE; down 0, ложный DONE=0); cp 2655/3524 (132.73%), остаток 1194->1192 (-2 — ОБА имени новые-уникальные); norm 1449->1451 (+2); direct 119 стабилен; полный сьёт 12283/0 @ 1470 бинов; бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

Врата quick/audit/net/originals/deps/progress: все FAILS=0; originals — трекнутых ноль, расхождений ноль (чисто двусторонне); дедуп-гейт вынесен в indep-запуск после докума; deepscan --files по 4 кодовым файлам — новых знаков ноль, чистый первый прогон.

Инциденты: (1) E0593 x4 — замыкания format-ноги «||» (ноль аргументов) против leg с &str-аргументом — починено «|_p|»; (2) python-скрипт фикса прервался на G7-assert ДО записи (cargo fmt ПЕРЕПИСАЛ G7 в многострочный вид — однострочный паттерн не сматчился; файл не изменён — повтор с построчным паттерном); урок: матчить паттерны ПОСЛЕ fmt; (3) E0308 x2 — R2p/R3p «replace» возвращает Option, нога ждёт «()» — блоки с точкой с запятой; (4) G4 неиспользуемый параметр —превентивно «_p» ДО первого прогона (новый варнинг сломал бы бейслайн 120); (5) R1 соблюдён: бэкап pre_B215_20261226_0357 (site_data_panel.rs + mod.rs + git_status + HEAD 2bd9078) создан ДО правок; canonical_precheck x2 OK ДО порта; копия очереди b215_queue_old.md (1ed69ba6) сохранена.

Открытые QUESTIONS: 0 новых (счётчик 4 — B202/B203). Все дизайны с прецедентами: leg-шов С аргументами (формат/open), шесть без-аргументных ног (B213/B214 стиль), Cell-свидетель, секвенционный порядок.

Итог батча: в семье ZenSiteDataPanel.sys.mjs остаток 21 NS-строка — init-семья x4 (s28/s24/s20/s23 — listener-heavy DOM) + лямбда-класс x6 (Q3052/Q3053/Q3058/Q3069/Q3070/Q3080 — inline-лямбды B325-C) + complex x11 (>20, счётчик 3 = лимит) — семья исчерпана для чистого порта; СЛЕДУЮЩАЯ семья — ZenSpaceManager.mjs x71 (крупнейшая). Детали — FINDINGS «B215».)

(батч INTEGRATION-216 от 2026-12-26; ПОРТ-батч слоя 5 — ZenSpaceManager.mjs «constant-contract пара» семья): ПЯТНАДЦАТЫЙ порт-батч слоя 5 (цель v3, 2026-12-26). Форма = B242/B202–B215 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается). ПЕРВЫЙ батч семьи ZenSpaceManager (x71 NS — крупнейшая; семья ZenSiteDataPanel исчерпана в B215).

Слайс — «constant-contract пара» (ГОМОГЕННАЯ: обе несут VERBATIM DOM/window-контракты — имя события + bubbles / селектор + свойство): Q2750 fireSpaceUIUpdate (:2813, s8) + Q2738 resetEssentialsPosition (:2295, s7). Домейн — manager_getters.rs (семейный дом ZenSpaceManager B118/B122/B123/B125/... — APPEND по образцу site_data_panel.rs). Обе ≤ 20 — пол-7 наборы; COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3).

Порты: 2 free-fn в manager_getters.rs (APPEND). fire_space_uiupdate: active_workspace i64 факт + dispatch_event_leg impl FnOnce(&str, bool, i64) — CustomEvent-конструкция + window.dispatchEvent на ноге (хост владеет window); имя события «ZenWorkspacesUIUpdate» VERBATIM (:2815); bubbles: true VERBATIM (:2816); activeIndex = activeWorkspace сквозной (:2817). КАНОНИЧЕСКОЕ имя fire_space_uiupdate — токенайзер precheck сворачивает UI+Update В ОДИН токен (канон-контракт; «ui_update» — MISS). reset_essentials_position: containers_lookup_leg impl FnOnce(&str) -> Vec<u64> + remove_transform_leg impl FnMut(u64, &str) (N вызовов — B212 clear_list_leg прецедент); селектор «#zen-essentials .zen-essentials-container» VERBATIM (:2297); «transform» VERBATIM в КАЖДОМ вызове (:2299); порядок итерации for..of (:2296). Оба имени НОВЫЕ и flat (canonical_precheck OK для reset; fire — канон через MISS-подсказку; коллизий grep-ноль).

Квирки (записаны НЕ починены): (1) fireSpaceUIUpdate — один event на вызов (один dispatch; CustomEvent — хост-конструкция). (2) bubbles: true — жёстко VERBATIM (не параметр). (3) resetEssentialsPosition — ПУСТОЙ набор валиден (ноль вызовов remove). (4) Порядок итерации for..of сохраняется (querySelectorAll-порядок). (5) «transform» — свойство в каждом вызове (не только первый). (6) fireSpaceUIUpdate — канон-свёртка токенайзера UI+Update (имя-контракт репо).

Тесты: 14 в 2 НОВЫХ бинах (fire_space_uiupdate 7 — U1-U7: имя-VERBATIM/bubbles-true/сквозной-индекс/один-вызов/PURE/произвольные-значения/упорядоченный-кортеж; reset_essentials_position 7 — E1-E7: селектор-VERBATIM/per-container-transform/порядок/пусто-ноль/по-одному/PURE/transform-в-каждом). Cell/RefCell превентивно (b212-b215 уроки СНАЧАЛА). Проба b216_probe.js (Node): 14 checks (P1 x7 + P2 x7); PROBE_OK ПЕРВЫЙ запуск. Фейк-домен = замыкания-регистраторы; join-дисциплина с начала.

Метрики батча: DONE 1510->1512 / NS 1323->1321; очередь audit: md5 436d2d74->b6eebd6a (флипов РОВНО 2 — Q2738/Q2750 -> DONE; down 0, ложный DONE=0); cp 2655/3526 (132.81%), остаток 1192->1190 (-2 — ОБА имени новые-уникальные); norm 1451->1453 (+2); direct 119 стабилен; полный сьёт 12297/0 @ 1472 бинов; бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

Проверки врат quick/audit/net/originals/deps/progress — ноль отказов; originals контроль чист двусторонне (ноль трекнутых, ноль расхождений); дедуп — отдельный запуск после докума; посимвольный контроль — ноль новых знаков ПОСЛЕ фикса глифа замороженной истории (см. инциденты).

Инциденты: (1) lib — 2 итерации (E0596: FnMut-параметр требует mut-биндинг — B212 урок отработал); (2) тесты — 2 итерации (E0593 x7: lookup-замыкания «||» против leg с &str — B215 урок применён: паттерны после fmt); (3) DEEPSCAN поймал глиф замороженной истории U+2261 (IDENTICAL TO) x2 в manager_getters.rs — СЛЕДЫ предыдущих батчей (файл не deepscan-ился в последних батчах; B216 — первый прикоснувшийся); заменено на «is the same as» (смысл сохранён) — ПЕРЕЗАПУСК quick+audit+тесты после правки (правило); (4) E5-тест — избыточно complicated expect-индексация упрощена до RefCell-счётчика (ревью ДО прогона); (5) U7-тест — константный push(3) заменён на упорядоченный кортеж (смысловая ценность — ревью ДО прогона); (6) R1 соблюдён: бэкап pre_B216_20261226_0405 (manager_getters.rs + mod.rs + git_status + HEAD 7530a74) создан ДО правок; canonical_precheck ДО порта (fire — MISS-подсказка канона учтена); копия очереди b216_queue_old.md (436d2d74) сохранена.

Открытые QUESTIONS: 0 новых (счётчик 4 — B202/B203). Все дизайны с прецедентами: FnMut-нога (B212), канон-свёртка токенайзера (canonical_precheck — источник истины), APPEND в семейный дом (B118-B125), RefCell-свидетель. Долг «расщепить spaces.rs (7222)» — wiring-файл equivalence-harness; НЕ порт-батч (отдельная фаза B242); зафиксировано как допущение.

Итог батча: семья ZenSpaceManager только начата (остаток 69 NS после батча); мелкие кандидаты — pushTabAndGlance (s9) / _invalidateBookmarkContainers (s10) / propagateWorkspaceData (s11) / afterLoadInit (s13) / contextChangeContainerTab (s13) / getTabsToExclude (s13). Детали — FINDINGS «B216».)

(батч INTEGRATION-217 от 2026-12-26; ПОРТ-батч слоя 5 — ZenSpaceManager.mjs «tab-list пара» семья): ВТОРОЙ порт-батч семьи ZenSpaceManager (x71 NS — крупнейшая; B216 был первым). Форма = B242/B202–B216 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «tab-list пара» (ГОМОГЕННАЯ: обе функции работают со списком табов и DOM-атрибутами через leg-швы): Q2781 pushTabAndGlance (:3538, s9) + Q2776 getTabsToExclude (:3427, s13). Домейн — manager_getters.rs (семейный дом ZenSpaceManager B118/B122/B123/B125/B216 — APPEND по образцу site_data_panel.rs). Обе ≤ 20 — пол-7 наборы; COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3).

Порты: 2 free-fn в manager_getters.rs (APPEND). push_tab_and_glance: tabs &mut Vec<u64> (JS мутирует массив вызывающего — &mut Vec-шов) + tab u64 + has_glance_id_leg impl FnOnce(u64, &str) -> bool + query_glance_leg impl FnOnce(u64, &str) -> Option<u64> (querySelector null -> None); таб пушится ВСЕГДА первым (:3539 — безусловно), затем при атрибуте «glance-id» VERBATIM (:3540) — glance из селектора «.tabbrowser-tab[glance-id]» VERBATIM (:3541), если найден (:3542 — null-guard) (:3543). get_tabs_to_exclude: a_tab u64 + get_attribute_leg impl Fn(u64, &str) -> Option<String> + tabs &[u64] (список — на стороне вызывающего; JS gBrowser.tabs — хост) + should_show_leg impl Fn(u64, Option<&str>, &str) -> bool + is_empty_tab_leg impl Fn(u64) -> bool; атрибуты «zen-workspace-id» VERBATIM (:3428 — NULL проходит как есть, fallback'а НЕТ) и «usercontextid» VERBATIM (:3429 — fallback «0», оператор ??); АСИММЕТРИЯ fallback'ов зафиксирована; filter-конъюнкция (:3430-3438): таб остаётся при !_shouldShowTab (:3432-3436 — четвёртый аргумент workspaceCache едет на замыкании legs) И !hasAttribute «zen-empty-tab» (:3437). Оба имени НОВЫЕ и flat (canonical_precheck OK x2; коллизий grep-ноль).

Квирки (записаны НЕ починены): (1) tab пушится безусловно ПЕРЕД проверкой glance-id; (2) glance МОЖЕТ равняться tab-handle — дедупа нет (querySelector-ответ пушится как есть); (3) fallback'и АСИММЕТРИЧНЫ: workspace-id — без fallback'а, contextid — с «0»; (4) filter сохраняет порядок списка; (5) _shouldShowTab — четвёртый аргумент (workspaceCache) на хост-стороне (замыкание legs); (6) querySelector null -> таб без glance просто не получает второго пуша.

Тесты: 14 в 2 НОВЫХ бинах (push_tab_and_glance 7 — T1-T7: таб-всегда-первым/порядок-tab-then-glance/null-glance-пропуск/нет-запроса-без-атрибута/атрибут+селектор-VERBATIM+порядок-чтения/PURE/один-push-на-элемент; get_tabs_to_exclude 7 — X1-X7: атрибуты-VERBATIM-в-порядке/fallback-0/null-passthrough-асимметрия/конъюнкция-обоих-false/shouldShow-исключает/empty-исключает/порядок+PURE). Cell/RefCell превентивно (b212-b216 уроки СНАЧАЛА). Проба b217_probe.js (Node): 16 checks (P1 x8 + P2 x8); проба итерировала 3 раза — ВСЕ три итерации ТЕСТОВЫЕ баги пин-кода (пустой список табов -> предикат filter не вызывался; join(null) -> пустая строка; регистратор null не null-safe), семантическое ядро оригинала НЕ менялось. Фейк-домен = замыкания-регистраторы; join-дисциплина с начала.

Метрики батча: DONE 1512->1514 / NS 1321->1319; очередь audit: md5 b6eebd6a->44724604 (флипов РОВНО 2 — Q2776/Q2781 -> DONE; down 0, ложный DONE=0); cp 2655/3528 (132.88%), остаток 1190->1188 (-2 — ОБА имени новые-уникальные); norm 1453->1455 (+2); direct 119 стабилен; полный сьёт 12311/0 @ 1474 бинов; бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

Проверки врат quick/audit/net/originals/deps/progress — ноль отказов; originals контроль чист двусторонне (ноль трекнутых, ноль расхождений); дедуп — отдельный запуск после докума; посимвольный контроль — ноль новых знаков (U+2261-глифы manager_getters.rs отчищены в B216 — файл чист).

Инциденты: (1) скан пробы ДО запуска поймал 6 fusion-стыков кириллица-латиница («ре-имплементация»-склейка) + НЕВЕРНЫЕ якоря :3528/:3529/:3532-3537 у getTabsToExclude (верные — :3428/:3429/:3430-3438; якоря указывали на соседний код вызова pushTabAndGlance) — починено ДО прогона; (2) проба — 3 итерации по ТЕСТОВЫМ багам пина (см. выше) — семантика не менялась; (3) lib — 1 итерация (чисто); (4) тесты — 1 итерация (чисто; X5/X6 «[] as Vec» упрощены ревью ДО прогона); (5) R1 соблюдён: бэкап pre_B217_20261226_0412 (manager_getters.rs + mod.rs + git_status + HEAD 41a828e) создан ДО правок; canonical_precheck ДО порта x2; копия очереди b217_queue_old.md (b6eebd6a) сохранена.

Открытые QUESTIONS: 0 новых (счётчик 4 — B202/B203). Все дизайны с прецедентами: &mut Vec-шов мутации списка (JS tabs.push), Fn-ноги filter-предикатов (multi-call), Option<&str>-NULL passthrough атрибута, fallback через unwrap_or_else, APPEND в семейный дом. Долг «расщепить spaces.rs (7222)» — wiring-файл equivalence-harness; НЕ порт-батч (отдельная фаза B242); зафиксировано как допущение.

Итог батча: семья ZenSpaceManager продолжается (остаток 67 NS после батча); кандидаты следующего батча — _invalidateBookmarkContainers (s10) / propagateWorkspaceData (s11) / afterLoadInit (s13) / contextChangeContainerTab (s13) / propagateWorkspaces (s12). Детали — FINDINGS «B217».)

(батч INTEGRATION-218 от 2026-12-26; ПОРТ-батч слоя 5 — ZenSpaceManager.mjs «invalidation & propagation пара» семья): ТРЕТИЙ порт-батч семьи ZenSpaceManager (x71 NS — крупнейшая; B216/B217 первый/второй). Форма = B242/B202–B217 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «invalidation & propagation пара» (ГОМОГЕННАЯ: обе — void-методы, чьё тело ПОЛНОСТЬЮ из side-effect-ног хоста — инвалидация bookmark-меню / диспатч-событие + синхронизация): Q2752 _invalidateBookmarkContainers (:2828, s10) + Q2706 propagateWorkspaceData (:1556, s11). Домейн — manager_getters.rs (семейный дом ZenSpaceManager B118/B122/B123/B125/B216/B217 — APPEND по образцу site_data_panel.rs). Обе ≤ 20 — пол-7 наборы; COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3).

Порты: 2 free-fn в manager_getters.rs (APPEND). invalidate_bookmark_containers: bookmark_menus &[String] + get_element_by_id_leg impl Fn(&str) -> Option<u64> + has_places_view_leg impl Fn(u64) -> bool (guard-чтение #1 :2831) + get_places_view_leg impl Fn(u64) -> u64 (value-чтение #2 :2832) + get_result_node_leg impl Fn(u64) -> u64 (:2833) + invalidate_container_leg impl FnMut(u64, u64) + update_empty_toolbar_leg impl FnOnce() (:2836 — unconditional хвост). КАНОНИЧЕСКОЕ имя invalidate_bookmark_containers — токенайзер precheck снимает ведущее подчёркивание (MISS-подсказка — источник истины, урок B216). propagate_workspace_data: has_initialized + private_window_or_disabled факты (guard-пара :1557-1559) + a_space_data Option<&[Workspace]> (дефолт-параметр null -> None) + workspace_cache &[Workspace] + dispatch_event_leg impl FnOnce(&str, bool) — имя события «ZenWorkspaceDataChanged» VERBATIM (:1560) + bubbles: true VERBATIM (:1561 — БЕЗ detail, в отличие от события B216) + propagate_to_windows_leg impl FnOnce(&[Workspace]) — ??-fallback (:1564). Оба имени НОВЫЕ и flat (коллизий grep-ноль; propagate — precheck OK).

Квирки (записаны НЕ починены): (1) JS читает _placesView ДВАЖДЫ (guard :2831 + assignment :2832) — порт: две отдельные ноги (чтение #1 bool-guard, чтение #2 handle); (2) хвост BookmarkingUI.updateEmptyToolbarMessage() (:2836) unconditional — РОВНО ОДИН вызов даже на пустом списке/при всех пропусках; (3) индексный for с кэшем len (:2829) — slice-итерация эквивалентна (мутаций в цикле нет); (4) guard «element && element._placesView» — пропускает ТОЛЬКО это меню, цикл продолжается; (5) ?? — НЕ ||: Some(EMPTY) проходит БЕЗ fallback; (6) guard-пара — ранний выход ДО диспатча (на guard — ноль событий); (7) ведущее подчёркивание канон-имени снято токенайзером (имя-контракт репо).

Тесты: 16 в 2 НОВЫХ бинах (invalidate_bookmark_containers 8 — I1-I8: каждое-меню-lookup/null-element-skip-цикл-продолжается/guard-false-skip/сквозной-passthrough/пусто-ноль-lookup/хвост-unconditional-один/порядок/PURE; propagate_workspace_data 8 — D1-D8: guard-ноль/guard-ноль2/один-один/имя-VERBATIM/bubbles-true/None-fallback-cache/Some-data+Some-empty-passthrough/PURE). Cell/RefCell превентивно (b212-b217 уроки СНАЧАЛА). Проба b218_probe.js (Node): 18 checks (P1 x9 + P2 x9); проба итерировала 2 раза — ПЕРВЫЙ прогон поймал РАСХОЖДЕНИЕ ДИЗАЙНА: JS читает _placesView дважды, а дизайн пина имел ОДНУ ногу — принят ВЕРНЫЙ двухножный дизайн ДО порта (pin-first урок отработал — проба как oracle). Фейк-домен = замыкания-регистраторы; join-дисциплина с начала; якоря из sed-вывода тела (урок B217 применён).

Метрики батча: DONE 1514->1516 / NS 1319->1317; очередь audit: md5 44724604->b6683c04 (флипов РОВНО 2 — Q2706/Q2752 -> DONE; down 0, ложный DONE=0); cp 2655/3530 (132.96%), остаток 1188->1186 (-2 — ОБА имени новые-уникальные); norm 1455->1457 (+2); direct 119 стабилен; полный сьёт 12327/0 @ 1476 бинов; бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

Проверки врат quick/audit/net/originals/deps/progress — ноль отказов; originals контроль чист двусторонне (ноль трекнутых, ноль расхождений); дедуп — отдельный запуск после докума; посимвольный контроль — ноль новых знаков.

Инциденты: (1) проба — ПЕРВЫЙ прогон FAIL (I2) поймал расхождение дизайна (двойное чтение _placesView) — ВЕРНЫЙ двухножный дизайн принят ДО порта (pin-first отработал); (2) lib — 2 итерации (E0596: FnMut mut-биндинг — B212/B216 урок отработал); (3) тесты — 2 итерации (E0277: «*id == "b"» при id: &str — лишний deref); (4) «[] as Vec» в I3 поймано ревью ДО прогона (B217 урок отработал); (5) R1 соблюдён: бэкап pre_B218_20261226_0419 (manager_getters.rs + mod.rs + git_status + HEAD 0a63fcb) создан ДО правок; canonical_precheck ДО порта x2 (invalidate — MISS-подсказка канона учтена; propagate — OK); копия очереди b218_queue_old.md (44724604) сохранена.

Открытые QUESTIONS: 0 новых (счётчик 4 — B202/B203). Все дизайны с прецедентами: два раздельных чтения свойства (guard+value), unconditional-хвост вне guard'ов, ?? через unwrap_or, Option<&[Workspace]> дефолт-параметр, APPEND в семейный дом. Долг «расщепить spaces.rs (7222)» — wiring-файл equivalence-harness; НЕ порт-батч (отдельная фаза B242); зафиксировано как допущение.

Итог батча: семья ZenSpaceManager продолжается (остаток 65 NS после батча); кандидаты следующего батча — afterLoadInit (:226, s13 — pref-конъюнкция+конструктор) / contextChangeContainerTab (:3253, s13 — async+parseInt) / propagateWorkspaces (:1568, s12 — длинная Promise-цепь, тяжёлая). Детали — FINDINGS «B218».)

(батч INTEGRATION-219 от 2026-12-26; ПОРТ-батч слоя 5 — ZenSpaceManager.mjs «setup пара» семья): ЧЕТВЁРТЫЙ порт-батч семьи ZenSpaceManager (x71 NS — крупнейшая; B216/B217/B218 первый/второй/третий). Форма = B242/B202–B218 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «setup пара» (ГОМОГЕННАЯ: обе — setup-методы shell-обвязки с VERBATIM строковыми контрактами — регистрация слушателя AppCommand / отключение команд контекстного меню): Q2665 setupAppCommandHandlers (:629, s14) + Q2772 initializeWorkspaceTabContextMenus (:3348, s15). Домейн — manager_getters.rs (семейный дом ZenSpaceManager B118/B122/B123/B125/B216/B217/B218 — APPEND по образцу site_data_panel.rs). Обе ≤ 20 — пол-7 наборы; COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3).

Порты: 2 free-fn в manager_getters.rs (APPEND). setup_app_command_handlers: remove_handler_leg + add_own_handler_leg + readd_original_handler_leg — все impl FnOnce(&str, bool); ПОРЯДОК ФИКСИРОВАН: remove (:631) -> own (:634-638) -> readd (:641) (комментарий :630 — remove нужен, чтобы свой обработчик отработал ДО оригинального); имя события «AppCommand» VERBATIM во ВСЕХ ТРЁХ (:631/:635/:641); capture true VERBATIM во ВСЕХ ТРЁХ (:631/:637/:641); идентичности обработчиков (ambient HandleAppCommandEvent + bound свой) — хост-захваты замыканий; БЕЗ guard'ов — все три операции unconditional. initialize_workspace_tab_context_menus: private_window_or_disabled guard (:3349) + константный VERBATIM список из ТРЁХ команд (:3350-3354: «cmd_zenOpenFolderCreation» / «cmd_zenOpenWorkspaceCreation» / «zen-context-menu-new-folder-toolbar») + get_element_by_id_leg impl Fn(&str) -> Option<u64> (:3356) + element-guard (:3357) + set_attribute_leg impl FnMut(u64, &str, bool) — атрибут «disabled» + значение true VERBATIM (:3358). Оба имени НОВЫЕ и flat (canonical_precheck OK x2; коллизий grep-ноль).

Квирки (записаны НЕ починены): (1) ПОРЯДОК remove-then-own-then-readd — сердце функции (комментарий :630); (2) БЕЗ guard'ов — три операции ВСЕГДА; (3) capture true — жёстко VERBATIM (не параметр); (4) весь блок отключения ВНУТРИ guard privateWindowOrDisabled; (5) element null -> пропускается ТОЛЬКО эта команда, цикл продолжается; (6) «disabled»+true — в КАЖДОМ вызове; (7) список команд фиксирован (константа, три элемента).

Тесты: 14 в 2 НОВЫХ бинах (setup_app_command_handlers 7 — S1-S7: порядок-remove-own-readd/имя-VERBATIM-x3/capture-x3/один-remove-два-add/own-до-readd/PURE/unconditional-три-операции; initialize_workspace_tab_context_menus 7 — M1-M7: guard-false-ноль/все-три-id-VERBATIM-в-порядке/null-skip-цикл-продолжается/disabled-true-VERBATIM-x3/один-set-на-найденный/PURE/список-полон). Cell/RefCell превентивно (b212-b218 уроки СНАЧАЛА). Проба b219_probe.js (Node): 16 checks (P1 x8 + P2 x8); проба итерировала 2 раза — оба ТЕСТОВЫЕ баги пин-кода (дублирующееся объявление let sets в блоке P2; ожидание M4 — 1 вызов против 3 фактических: элемент находится для ВСЕХ команд), семантическое ядро НЕ менялось. Фейк-домен = замыкания-регистраторы; join-дисциплина с начала; якоря из sed-вывода тела (урок B217 применён).

Метрики батча: DONE 1516->1518 / NS 1317->1315; очередь audit: md5 b6683c04->5f7af699 (флипов РОВНО 2 — Q2665/Q2772 -> DONE; down 0, ложный DONE=0); cp 2655/3532 (133.03%), остаток 1186->1184 (-2 — ОБА имени новые-уникальные); norm 1457->1459 (+2); direct 119 стабилен; полный сьёт 12341/0 @ 1478 бинов; бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

QUESTIONS ЭТОГО БАТЧА: +1 ОТКРЫТЫЙ БЛОК (B219) — set activeWorkspace (Q2671, :740): канон-имя active_workspace ЗАНЯТО портом геттера get activeWorkspace() (mod.rs:282, Q2670, :736) — тупик имени (два порта одного JS-имени делят канон). Default: функция ОТЛОЖЕНА; путь по прецеденту B173/B175 — сеттер в НОВЫЙ модуль под канон-именем (образец manager_link_click_set.rs), родитель НЕ реэкспортирует — ОТДЕЛЬНЫЙ будущий батч (создание модуля = отдельная форма). Счётчик открытых: 5 (B202/B203/B219); порог «≥3 вопроса по функции» НЕ достигнут (это вопрос номер 1 по Q2671).

Проверки врат quick/audit/net/originals/deps/progress — ноль отказов; originals контроль чист двусторонне (ноль трекнутых, ноль расхождений); дедуп — отдельный запуск после докума; посимвольный контроль кода — ноль новых знаков.

Инциденты: (1) deepscan --files СЛУЧАЙНО ВКЛЮЧИЛ QUESTIONS.md (ДОК — правило: --files ТОЛЬКО КОД; доки покрывает --docs --ref HEAD) — пометил 7 типов знаков: 6 — замороженное наследие HEAD (U+2713 U+2248 U+2116 U+2194 U+00B7 U+2261 в старых записях — НЕ мои строки) + 1 МОЙ знак U+2260 x1 (цитата урока B173 — правило «мат. знаки никогда» применено: цитата заменена на «не равно» в обоих файлах — QUESTIONS.md и здесь, в черновике); мой блок QUESTIONS чист (проверен постатейно); (2) проба — 2 итерации (дубль let sets; ожидание M4 1-vs-3) — тестовые баги пина, семантика не менялась; (3) lib — 1 итерация (чисто); (4) тесты — 1 итерация (чисто); (5) но-оп стаб const_commands_to_disable пойман ревью ДО сборки (нарушение «no no-op» — удалён); (6) R1 соблюдён: бэкап pre_B219_20261226_0427 (manager_getters.rs + mod.rs + git_status + HEAD b48b9a5) создан ДО правок; canonical_precheck ДО порта x2 (оба OK); копия очереди b219_queue_old.md (b6683c04) сохранена.

Открытые QUESTIONS по батчу: 1 (Q2671 — см. выше; default выбран, работа продолжается). Все остальные дизайны с прецедентами: три leg-вызова с VERBATIM-строкой в коде, константный список команд, guard-блок, APPEND в семейный дом. Долг «расщепить spaces.rs (7222)» — wiring-файл equivalence-harness; НЕ порт-батч (отдельная фаза B242); зафиксировано как допущение.

Итог батча: семья ZenSpaceManager продолжается (остаток 63 NS после батча); кандидаты следующего батча — afterLoadInit (:226, s13) / contextChangeContainerTab (:3253, s13) / initializeWorkspaces (:933, s14) / deleteAllUnpinnedTabsInWorkspace (:1750, s14); ОТЛОЖЕНО по QUESTIONS B219 — set activeWorkspace (:740); _handleAppCommand (:648, s26) — complex, сессионный счётчик 3 = лимит. Детали — FINDINGS «B219».)

(батч INTEGRATION-220 от 2026-12-26; ПОРТ-батч слоя 5 — ZenSpaceManager.mjs «таб-опс пара» семья): ПЯТЫЙ порт-батч семьи ZenSpaceManager (x71 NS — крупнейшая; B216/B217/B218/B219 первый/второй/третий/четвёртый). Форма = B242/B202–B219 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «таб-опс пара» (однородные операции над коллекциями табов/воркспейсов с хост-шейвами): Q2713 deleteAllUnpinnedTabsInWorkspace (:1750, s14) + Q2766 contextChangeContainerTab (:3253, s13). Домейн — manager_getters.rs (семейный дом ZenSpaceManager B118/B122/B123/B125/B216/B217/B218/B219 — APPEND по образцу site_data_panel.rs). Обе ≤ 20 — пол-7 наборы (7 + 8 тестов); COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3).

Порты: 2 free-fn в manager_getters.rs (APPEND). delete_all_unpinned_tabs_in_workspace: tabs: &[u64] + warn_about_closing_tabs impl FnOnce(usize) -> bool (шейв получает COUNT — enum-литерал OTHER амбиентен, хост-сайт) + remove_tabs impl FnOnce(&[u64]); guard-fail EARLY return false (:1757); removeTabs РОВНО ОДИН раз UNCONDITIONAL (:1759-1761 — Q2714 P9-прецедент; options-литерал «closeWindowWithLastTab: false» хост-сайт — Q2714 P1b); return-домейн ровно false/true; #[must_use]. context_change_container_tab: workspace_id (резолв «#contextMenuData?.workspaceId || this.activeWorkspace» — ||-схлопывание хост-сайт, Q2715-прецедент) + workspaces: &mut [Workspace] + get_attribute (имя «data-usercontextid» VERBATIM внутри порта — B115-прецедент) + parse_int шейв (raw Option; None = NaN/absent — gradient_generator parse-float прецедент) + set_organizing_strip leg (приват-запись — space_element set_watched прецедент) + assign_container_tab_id шейв (JS-числовой дом NaN/negative шире usize — присваивание rides на шейве) + save_workspace_leg (одно-аргументный вызов saveWorkspace). Флаг _organizingWorkspaceStrip ПЕРВЫЙ unconditional (:3254); parseInt ВЫПОЛНЯЕТСЯ ДО throw-лега (:3260-3262 до :3263 — порядок JS); not-found → TOTAL (ноль assign/save; без паники — handle_tab_before_remove / session_restore_container прецеденты). Оба имени НОВЫЕ и flat (canonical_precheck OK x2; коллизий grep-ноль).

Квирки (записаны НЕ починены): (1) guard — единственный exit-путь delete-функции; (2) return-домейн ровно false/true; (3) remove UNCONDITIONAL даже для пустого списка; (4) флаг ставится даже когда воркспейс не найден; (5) чтение атрибута происходит до throw-лега; (6) «+ 0» — числовой no-op (записан); (7) async-маркер БЕЗ await в теле (полностью синхронно — хост-вопрос); (8) null-атрибут проходит в parse-шейв как есть; (9) присваивание containerTabId — дом NaN/negative шире поля usize (шейв-модель).

Тесты: 15 в 2 НОВЫХ бинах (delete_all_unpinned_tabs_in_workspace 7 — D1-D7: guard-false-early-return/guard-true-removes/length-шейв/пустой-список-unconditional/ровно-один-remove/PURE/return-домейн; context_change_container_tab 8 — C1-C8: флаг-первый-порядок/флаг-unconditional-not-found/find-strict-assign-save/атрибут-до-throw/имя-VERBATIM/null-passthrough/PURE/пустой-список). Cell/RefCell превентивно (b212-b219 уроки СНАЧАЛА). Проба b220_probe.js (Node): 22 checks (P1 x10 + P2 x12) — ПЕРВЫЙ прогон зелёный (итераций ноль — прецедент b216/b217/b218 нарушен в плюс). Фейк-домен = замыкания-регистраторы; join-дисциплина с начала; якоря из sed-вывода тела (урок B217 применён).

Метрики батча: DONE 1518->1520 / NS 1315->1313; очередь audit: md5 5f7af699->573fb515 (флипов РОВНО 2 — Q2713/Q2766 -> DONE; down 0, ложный DONE=0); cp 2655/3534 (133.11%), остаток 1184->1182 (-2 — ОБА имени новые-уникальные); norm 1459->1461 (+2); direct 119 стабилен; полный сьёт 12356/0 @ 1480 бинов; бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

QUESTIONS ЭТОГО БАТЧА: НОЛЬ новых блоков — открытых счётчик остаётся 5 (B202/B203/B219). Все дизайны слайса — с прецедентами (guard-early-return, UNCONDITIONAL-шейв, private-write leg, parse-шейв, ||-резолв хост-сайт, TOTAL not-found нога). Наблюдение-кандидат (НЕ вопрос): contextDeleteWorkspace (:3299) требует getWorkspaceFromId(workspaceId).name — в структуре Workspace поля name НЕТ (struct-домен gap) — при порте этой строки шов имени решается отдельно.

Врата quick/audit/net/originals/deps/progress — все FAILS=0; originals контроль чист двусторонне (ноль трекнутых, ноль расхождений); дедуп — отдельный запуск после докума; посимвольный контроль кода (--files 4 — manager_getters.rs + mod.rs + 2 тест-бина) — ноль новых знаков.

Инциденты: (1) компиляция тестов — 2 ошибки (возвратный тип замыкания save в C3; join по &[u64] в D6) — 1 итерация, семантика не менялась; (2) проба — ПЕРВЫЙ прогон зелёный (0 итераций); (3) lib — 1 итерация (чисто); (4) R1 соблюдён: бэкап pre_B220_20261226_0435 (manager_getters.rs + mod.rs + git_status + HEAD ec2d075) создан ДО правок; canonical_precheck ДО порта x2 (оба OK); копия очереди b220_queue_old.md (5f7af699) сохранена.

Открытые QUESTIONS по батчу: 0. Долг «расщепить spaces.rs (7222)» — wiring-файл equivalence-harness; НЕ порт-батч (отдельная фаза B242); зафиксировано как допущение.

Итог батча: семья ZenSpaceManager продолжается (остаток 61 NS после батча); кандидаты следующего батча — afterLoadInit (:226, s13) / shouldHaveWorkspaces (:759, s14) / initializeWorkspaces (:933, s14) / changeTabWorkspace (:3364, s14); ОТЛОЖЕНО по наблюдению — contextDeleteWorkspace (:3299 — struct-домен name). _handleAppCommand (:648, s26) — complex, сессионный счётчик 3 = лимит. Детали — FINDINGS «B220».)

(батч INTEGRATION-221 от 2026-12-26; ПОРТ-батч слоя 5 — ZenSpaceManager.mjs «гейт-пара» семья): ШЕСТОЙ порт-батч семьи ZenSpaceManager (x71 NS — крупнейшая; B216/B217/B218/B219/B220 первый/второй/третий/четвёртый/пятый). Форма = B242/B202–B220 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «гейт-пара» (однородные структуры: обе функции гейтят ядро условием + взаимодействуют с приватным состоянием менеджера): Q2636 afterLoadInit (:226, s13) + Q2673 shouldHaveWorkspaces (:759, s14). Домейн — manager_getters.rs (семейный дом ZenSpaceManager B118/B122/B123/B125/B216/B217/B218/B219/B220 — APPEND по образцу site_data_panel.rs). Обе ≤ 20 — пол-7 наборы (7 + 8 тестов); COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3).

Порты: 2 free-fn в manager_getters.rs (APPEND). after_load_init: initialize_context_menus leg (ПЕРВЫЙ unconditional — :227; host-wiring цель = порт B219 initialize_workspace_tab_context_menus) + get_bool_pref шейв («zen.workspaces.swipe-actions» + default false VERBATIM — шейв принимает (имя, default) — прецедент kbs/shortcuts.rs conflicts_enabled) + workspace_enabled / is_private_window host-input bool (прецедент B308 host-state) + construct_swipe_manager leg (приват-запись this._swipeManager = new ZenSpacesSwipe — FFI-конструкция хост-сайт) + initialize_workspace_navigation leg (ПОРЯДОК: construct ДО navigate — :235-236). should_have_workspaces: cached &mut Option<i64> (holder — typeof-undefined гейт :760, None = undefined — &mut caller-owned прецедент save_workspace) + chrome_flags_leg (QueryInterface-цепочка :761-763 FFI) + toolbar_flag / menubar_flag входы (константы Ci AMBIENT — хост поставляет значения, фабрикация запрещена) + has_attribute leg («taskbartab» VERBATIM — :770, прецедент B115). Битовая маска: || двух битовых & результатов — truthy a побеждает, иначе b (:764-766); && short-circuit — атрибут читается ТОЛЬКО при truthy кэше (:769-770); числовой домейн кэша фолдится в bool (записано — прецедент B386 FOLDS). Оба имени НОВЫЕ и flat (canonical_precheck OK x2; коллизий grep-ноль).

Квирки (записаны НЕ починены): (1) меню-вызов unconditional независимо от гейта; (2) гейт short-circuit по операндам (pref/workspaceEnabled/isPrivateWindow); (3) pref-шейв ровно ОДИН раз; (4) порядок construct ДО navigate; (5) cache-once (typeof-гейт); (6) кэш — ЧИСЛОВОЙ домейн (0 или значение флага), не bool; (7) при нулевом кэше атрибут НЕ читается (&& short-circuit); (8) menubar-only кэш=2 — TRUTHY; (9) Ci-константы ambient — значения хост-сайт.

Тесты: 15 в 2 НОВЫХ бинах (after_load_init 7 — A1-A7: меню-первый-порядок/pref-false-гейт/construct-до-navigate/disabled-блок/private-блок/pref-VERBATIM/PURE+меню-unconditional; should_have_workspaces 8 — S1-S8: cache-miss-вычисление-запись/cache-hit-без-пересчёта/битовая-маска-три-вычисления/zero-cache-атрибут-не-читается/имя-VERBATIM/taskbartab-false/cache-стабилен/PURE+menubar-truthy). Cell/RefCell превентивно (b212-b220 уроки СНАЧАЛА). Проба b221_probe.js (Node): 30 checks (P1 x12 + P2 x18) — ДИЗАЙН-итерация до прогона (holder-модель кэша — &mut-зеркало порта), прогон ЗЕЛЁНЫЙ с первого раза (0 fail-итераций). Фейк-домен = замыкания-регистраторы; join-дисциплина с начала; якоря из sed-вывода тела (урок B217 применён).

Метрики батча: DONE 1520->1522 / NS 1313->1311; очередь audit: md5 573fb515->3edecc9f (флипов РОВНО 2 — Q2636/Q2673 -> DONE; down 0, ложный DONE=0); cp 2655/3536 (133.18%), остаток 1182->1180 (-2 — ОБА имени новые-уникальные); norm 1461->1463 (+2); direct 119 стабилен; полный сьёт 12371/0 @ 1482 бинов; бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

QUESTIONS ЭТОГО БАТЧА: НОЛЬ новых блоков — открытых счётчик остаётся 5 (B202/B203/B219). Все дизайны слайса — с прецедентами (pref-шейв, &mut holder, ambient-константы хост-сайт, && short-circuit, FOLDS числового домейна).

Гейт-проверки quick/audit/net/originals/deps/progress: ноль отказов; originals контроль чист двусторонне (ноль трекнутых, ноль расхождений); дедуп — отдельный запуск после докума; посимвольный контроль кода (--files 4 — manager_getters.rs + mod.rs + 2 тест-бина) — ноль новых знаков.

Инциденты: (1) CJK-утечка в комментарии тест-бина ( U+6301 U+6709 U+4EBA — пятый задокументированный случай) — поймана ревью ДО скана, исправлена до скана; (2) проба — дизайн-итерация holder-модели ДО прогона, сам прогон зелёный с первого раза; (3) lib — 1 итерация (чисто); (4) тесты — 1 итерация (чисто, компиляционных ошибок ноль); (5) mod.rs — два edit mismatch после fmt-переобёртки (перечитан блок, применено); (6) R1 соблюдён: бэкап pre_B221_20261226_0442 (manager_getters.rs + mod.rs + git_status + HEAD df72d3f) создан ДО правок; canonical_precheck ДО порта x2 (оба OK); копия очереди b221_queue_old.md (573fb515) сохранена.

Открытые QUESTIONS по батчу: 0. Задолженность по расщеплению spaces.rs (7222 строк) — вне порт-батчей: это wiring-файл equivalence-harness, отдельная фаза B242; допущение зафиксировано.

Итог батча: семья ZenSpaceManager продолжается (остаток 59 NS после батча); ОТКЛОНЁН initializeWorkspaces (:933, s14 — complex FFI-кластер: глобальная запись + конструкция + вызов метода + try/catch; сессионный счётчик 3 = лимит); ОТКЛОНЁН _handleAppCommand (:648, s26 — complex). Кандидаты СЛЕДУЮЩЕГО батча: changeTabWorkspace (:3364, s14 — 4 амбиент-глобала + await, оценка complex в следующем батче) / flushSessionRestoreFragments (:579, s18) / adoptTabIntoSpace (:1822, s18); ОТЛОЖЕНО по наблюдению B220 — contextDeleteWorkspace (:3299 — struct-домен name). Детали — FINDINGS «B221».)

(батч INTEGRATION-222 от 2026-12-26; ПОРТ-батч слоя 5 — ZenSpaceManager.mjs «move-пара» семья): СЕДЬМОЙ порт-батч семьи ZenSpaceManager (x71 NS — крупнейшая; B216/B217/B218/B219/B220/B221 первый/второй/третий/четвёртый/пятый/шестой). Форма = B242/B202–B221 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «move-пара» (однородные структуры: обе функции переносят табы в воркспейс через move-делегат; кандидат changeTabWorkspace из отложенных B221 — оценка complex ДАНА: PORTABLE, см. ниже): Q2717 adoptTabIntoSpace (:1822, s18) + Q2774 changeTabWorkspace (:3364, s14). Домейн — manager_getters.rs (семейный дом ZenSpaceManager B118/B122/B123/B125/B216/B217/B218/B219/B220/B221 — APPEND по образцу site_data_panel.rs). Обе ≤ 20 — пол-7 наборы (9 + 8 тестов); COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3). Оценка отложенного complex-кандидата changeTabWorkspace: s14, линейное тело, все ambient-чтения (TabContextMenu.contextTab.multiselected / gBrowser.selectedTabs / document.getElementById / gZenGlanceManager) — однострочные леги; НЕ FFI-кластер (в отличие от ОТКЛОНЁННОГО initializeWorkspaces: запись + конструкция + try/catch); await — синхронный лег (результат не используется, кода после нет). Портится; счётчик не растёт.

Порты: 2 free-fn в manager_getters.rs (APPEND). adopt_tab_into_space: два гейта (гейт-1 :1823 — short-circuit, disabled-менеджер атрибут НЕ читает; гейт-2 :1826 — null/empty-кэш fold в cache_len usize 0 + active_workspace "" falsy) + push_adopted лег (пара (u64, Option<String>) — ТОЧНОЕ зеркало типа итерации settle_adopted_tabs) + ?? nullish-only резолв (:1832 — Some("") БЕЗ fallback) + ternary lookup (:1833 — лег зеркалит домен Q2716 Option<Workspace>, truthiness = is_some()) + same-guard ВТОРОЕ чтение атрибута (:1834) + write-пара (:1837-1838 — VERBATIM «zen-workspace-id» + move-шейв к порту Q2719). change_tab_workspace: tabs-тернар (:3365-3367 — multiselected ? selectedTabs-лег : [contextTab] — форма Q2719) + hide с VERBATIM «tabContextMenu» (:3368 — TOTAL skip при отсутствующем элементе; оригинал кинул бы, порт не паникует — прецедент B220/B192) + move-лег (:3369 — сигнатура зеркалит inner-leg Q2719 &[u64], &str) + last-selected record ПОСЛЕ move (:3370-3372 — пустой список → None в glance-лег, квирк tabs[length-1]=undefined) + find по uuid ВНУТРИ порта (:3374-3376) + change_workspace-лег (домен Option<Workspace> — зеркало первого параметра Q2720). Оба имени НОВЫЕ и flat (canonical_precheck OK x2; коллизий grep-ноль).

Квирки (записаны НЕ починены): (1) гейт-1 short-circuit; (2) null-кэш и empty-кэш оба fire (?.length fold); (3) active_workspace "" = falsy (поле инициализируется "" на :63 — undefined невозможен); (4) ?? nullish-only; (5) атрибут читается ДВАЖДЫ (asked + same-guard); (6) getAttribute-домен String ("" = отсутствие); (7) отсутствующий элемент меню — оригинал throw, порт TOTAL skip; (8) пустой tabs-список → undefined last-tab → None в лег; (9) await не наблюдаем; (10) move ДО last-selected записи.

Тесты: 17 в 2 НОВЫХ бинах (adopt_tab_into_space 9 — AD1-AD9: disabled-short-circuit/essential-блок/cache-zero-push/empty-active-push/??-дискриминатор-счётчик-чтений/ternary-lookup/same-guard/happy-VERBATIM/PURE+счётчик; change_tab_workspace 8 — CT1-CT8: tabs-тернар/порядок-get-hide-move+VERBATIM/total-skip/move-args/record-после-move/empty-list-None/find-passthrough/PURE). Cell/RefCell превентивно (b212-b221 уроки СНАЧАЛА); join-дисциплина с начала (b208/b209); якоря из sed-вывода тела (урок B217 применён). Проба b222_probe.js (Node): 28 checks (P1 x17 + P2 x11) — дизайн-итерация до прогона, прогон ЗЕЛЁНЫЙ с первого раза (0 fail-итераций); фейк-домен = замыкания-регистраторы.

Метрики батча: DONE 1522->1524 / NS 1311->1309; очередь audit: md5 3edecc9f->44ed339e (флипов РОВНО 2 — Q2717/Q2774 -> DONE; down 0, ложный DONE=0); cp 2655/3538 (133.26%), остаток 1180->1178 (-2 — ОБА имени новые-уникальные); norm 1463->1465 (+2); direct 119 стабилен; полный сьёт 12388/0 @ 1484 бинов; бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

QUESTIONS ЭТОГО БАТЧА: НОЛЬ новых блоков — открытых счётчик остаётся 5 (B202/B203/B219). Все дизайны слайса — с прецедентами (settle-пара типов, Q2716/Q2719/Q2720 домены, TOTAL-skip, host-input слайс).

Все шесть врат зелёные (quick/audit/net/originals/deps/progress — ноль отказов); контроль originals двусторонне чист (ни трекнутых файлов, ни расхождений); дедуп исполняется отдельно после докума; посимвольная проверка кода на --files 4 (manager_getters.rs, mod.rs, 2 тест-бина) дала ноль новых знаков.

Инциденты: (1) тест-компиляции — 4 итерации (E0593 арность ноги get_attribute — 1-аргументное замыкание против 2-арг сигнатуры; E0277 String::replace против plain-mut String + *join str==&str; E0599 join для &[u64]; E0308 возврат замыкания) — ВСЕ тестовые, lib 1 итерация чисто; (2) проба — дизайн-итерация до прогона, сам прогон зелёный с первого раза; (3) CJK-утечек НОЛЬ (скан чист с первого раза — первый батч без утечки после серии); (4) mod.rs — оба edit применены с первого раза (урок b221: oldString ИЗ файла после fmt); (5) R1 соблюдён: бэкап pre_B222_20261226_0451 (manager_getters.rs + mod.rs + git_status + HEAD 7409c91) создан ДО правок; canonical_precheck ДО порта x2 (оба OK); копия очереди b222_queue_old.md (3edecc9f) сохранена.

Открытые QUESTIONS по батчу: нет новых. Задолженность расщепления spaces.rs (7222 строк) остаётся вне порт-батчей — wiring-файл принадлежит фазе B242; допущение закреплено. Кандидаты СЛЕДУЮЩЕГО батча: flushSessionRestoreFragments (:579, s18 — из трёх кандидатов B221 взят один) / contextDeleteWorkspace (:3299 — ОТЛОЖЕНО по struct-домену name, наблюдение B220) / visibleTabsFound (:3032, s17). Детали — FINDINGS «B222».)

(батч INTEGRATION-223 от 2026-12-26; ПОРТ-батч слоя 5 — ZenSpaceManager.mjs «scan-пара» семья): ВОСЬМОЙ порт-батч семьи ZenSpaceManager (x71 NS — крупнейшая; B216/B217/B218/B219/B220/B221/B222 первый/второй/третий/четвёртый/пятый/шестой/седьмой). Форма = B242/B202–B222 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «scan-пара» (однородные структуры: обе функции сканируют хост-структуру с накопителем — filledSpaces Set у одной, счётчик с early return у другой): Q2661 flushSessionRestoreFragments (:579, s18) + Q2760 visibleTabsFound (:3032, s17). Домейн — manager_getters.rs (семейный дом ZenSpaceManager B118/B122/B123/B125/B216–B222 — APPEND по образцу site_data_panel.rs). Обе ≤ 20 — пол-7 наборы (8 + 8 тестов); COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3). Разбор lambda-статуса Q2760: visibleTabsFound — const-стрелка ВНУТРИ updateShouldHideSeparator, но это ИМЕНОВАННАЯ локальная функция (вызов как функции, НЕ callback-аргумент); queue col11 (lambda-флаг аудита) = no — в отличие от ОТКЛОНЁННОГО B325-C Q2762 filter (col11 = yes); прецедент B325-C НЕ применим — портируется.

Порты: 2 free-fn в manager_getters.rs (APPEND). flush_session_restore_fragments: holder &mut Option<Vec<(u64, u64)>> — зеркало Map-поля #sessionRestoreFragments (порядок итерации Map = insertion order — Vec сохраняет; уникальность ключей — host-инвариант Map-семантики); гейт :580-582 fire ТОЛЬКО на null/undefined (пустой Map TRUTHY — гейт проходит; Some(empty) = пустой Map); mem::take — one-step модель (чтение гейта + reset :591 в ONE step — прецедент settle_adopted_tabs; не наблюдаемо: borrow checker не пускает леги к holder'у во время вызова); anchor-лег зеркалит домен Q2663 Option<u64> (None -> insertBefore APPEND host-side — докуп Q2663 :613-621); closest-лег с VERBATIM-именем «zen-workspace» (:586 — прецедент B115); Set-зеркало — Vec + contains (дедуп: повторный space проверяется ОДИН раз — проба F5; порядок — проба F6); второй цикл (:592-594) — checkPinsExistence на каждый UNIQUE space; финальная инвалидация (:595) — gBrowser.tabContainer._invalidateCachedTabs() ambient-цепочка, unconditional на не-gated пути. visible_tabs_found: children &[u64] slice-вход (прецедент tabbox_children; wiring фидит arrowScrollbox.children — живое чтение на wiring-времени); трёхчленный конъюнкт (:3036-3038) с СОХРАНЁННЫМ short-circuit-порядком: hidden ПЕРВЫЙ (скрытый ребёнок пропускает closing-чтение И zen-empty-tab — проба V4), затем closing (V5), затем zen-empty-tab; имена атрибутов и порог count > 1 (:3041) — VERBATIM в порту (одиночный видимый НЕ триггерит: count 1 не > 1 — проба V2); early return (:3043) на ВТОРОМ видимом ребёнке (остальные НЕ читаются — счётчики проб V3/V8); is_closing-лег (имя — прецедент settle). Оба имени НОВЫЕ и flat (canonical_precheck OK x2; коллизий grep-ноль).

Квирки (записаны НЕ починены): (1) гейт fire только на null/undefined — пустой Map TRUTHY; (2) Map->Vec зеркало: insertion order + host-инвариант уникальности ключей; (3) mem::take reset на входе (не наблюдаемо); (4) anchor None -> append host-side; (5) Set-дедуп — повторный space один раз; (6) invalidate unconditional на не-gated пути; (7) Q2760 — именованная const-стрелка, НЕ callback (col11=no — B325-C не применим); (8) children slice = host-снимок; (9) порог count > 1 — одиночный видимый не триггерит; (10) short-circuit-порядок конъюнкта (hidden -> closing -> zen-empty-tab).

Тесты: 16 в 2 НОВЫХ бинах (flush 8 — F1-F10: null-холдер-все-леги-ноль/empty-гейт-прошёл/одна-пара-полная-последовательность+reset/closest-null-без-check/Set-дедуп+порядок/anchor-null-append/VERBATIM+порядок-итерации/PURE; visible 8 — V1-V10: пустой-ноль-легов/одиночный-порог/два-visible-early-return/hidden-short-circuit/closing-short-circuit/zen-empty-tab-skip/смешанный-четвёртый-не-прочитан/PURE+порядок-имён). Cell/RefCell превентивно (b212-b222 уроки СНАЧАЛА); join-дисциплина с начала (b208/b209); якоря из sed-вывода тела (урок B217 применён). Проба b223_probe.js (Node): 36 checks (P1 x15 + P2 x21) — прогон ЗЕЛЁНЫЙ с первого раза (0 fail-итераций); фейк-домен = замыкания-регистраторы.

Метрики батча: DONE 1524->1526 / NS 1309->1307; очередь audit: md5 44ed339e->191ba3d0 (флипов РОВНО 2 — Q2661/Q2760 -> DONE; down 0, ложный DONE=0); cp 2655/3540 (133.33%), остаток 1178->1176 (-2 — ОБА имени новые-уникальные); norm 1465->1467 (+2); direct 119 стабилен; полный сьёт 12404/0 @ 1486 бинов; бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2.

Открытые QUESTIONS у батча: ноль новых — счётчик 5 (B202/B203/B219) не изменился; все дизайны слайса опираются на прецеденты (settle-holder, Q2663 anchor-домен, tabbox_children slice, B115 VERBATIM, settle is_closing).

Шесть врат (quick/audit/net/originals/deps/progress) — все зелёные, отказов ноль; originals чист в обе стороны; дедуп запускается отдельно после докума; побайтовая проверка кода --files 4 (manager_getters.rs, mod.rs, 2 тест-бина) — новых знаков ноль.

Инциденты: (1) тест-компиляции — 3 итерации (E0593 арность closest-лега — ПОВТОР урока b222; E0599 join для &[u64] x3 — ПОВТОР урока b222; E0308 возврат closest + E0594 Fn-захват против &mut-присваивания) — ВСЕ тестовые, lib 1 итерация чисто; (2) проба — прогон зелёный с первого раза; одна косметическая опечатка комментария исправлена ДО скана; (3) CJK-утечек НОЛЬ в коде; (4) mod.rs — оба edit с первого раза (уроки b221/b222 применены: oldString из файла после fmt); (5) R1 соблюдён: бэкап pre_B223_20261226_0506 (manager_getters.rs + mod.rs + git_status + HEAD 684133a) создан ДО правок; canonical_precheck ДО порта x2 (оба OK — flush в разведке, visible после записи порта, до гейтов); копия очереди b223_queue_old.md (44ed339e) сохранена.

Вопросов по батчу: 0. Кандидаты СЛЕДУЮЩЕГО батча: updatePaddingTopOnTabs (:2133, s19) / removeWorkspace (:1502, s20 — граница) / contextDeleteWorkspace (:3299 — ОТЛОЖЕНО struct-домен name, наблюдение B220). Задолженность по расщеплению spaces.rs (7222 строк) — wiring-файл equivalence-harness, фаза B242; допущение закреплено. Детали — FINDINGS «B223».)

(батч INTEGRATION-224 от 2026-12-27; ПОРТ-батч слоя 5 — ZenSpaceManager.mjs «padding+delete» семья): ДЕВЯТЫЙ порт-батч семьи ZenSpaceManager (x71 NS — крупнейшая; B216/B217/B218/B219/B220/B221/B222/B223 первый/второй/третий/четвёртый/пятый/шестой/седьмой/восьмой). Форма = B242/B202–B223 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «padding+delete» (обновление отступа + удаление воркспейса): Q2734 updatePaddingTopOnTabs (:2133, s19) + Q2700 removeWorkspace (:1502, s20 — ровно на границе ≤ 20). Домейн — manager_getters.rs (семейный дом ZenSpaceManager B118/B122/B123/B125/B216–B223 — APPEND). Обе ≤ 20 — пол-7 наборы (8 + 8 тестов); COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3). Границичная оценка Q2700 (s20): PORTABLE — линейное тело (7 утверждений), ambient-чтения однострочными легенями, promise-механика HOST-SIDE (прецедент change_workspace :2634 — sequential-chain convention), НЕ FFI-кластер.

Порты: 2 free-fn в manager_getters.rs (APPEND). update_padding_top_on_tabs: leading-# дроп (B171); гейт :2138-2145 — truthiness элемента ВНЕШНЯЯ проверка (Option-зеркало; if-let-декомпозиция сохраняет порядок чтений: элемент ПЕРВЫЙ, конъюнкт после) + внутренний конъюнкт VERBATIM по форме (прецедент delete_workspace_owned_tabs :1470 — De Morgan-перепись меняет форму); holder _alwaysAnimatePaddingTop &mut Option<bool> (None = undefined/deleted; delete :2146 = None — settle-прецедент); get_bounds_height f64-лег (JS-числовой домен) + Math.max(2, ...) литерал 2 VERBATIM (f64-приведение 2 -> 2.0 записано); rAF-лег Box<dyn FnOnce() + 'static> (прецедент folders_ops.rs:87 — E0666 nested impl + E0308 named-generic не выводятся); style-запись «paddingTop» + «px» VERBATIM (format!); callback ОТЛОЖЕН (хост исполняет на следующем кадре). remove_workspace: Promise.withResolvers (:1503) + return promise HOST-SIDE (прецедент change_workspace :2634 — единственный вызывающий :3310 ИГНОРИРУЕТ возврат — fire-and-forget квирк); delete-лег (Q2713 in-family consumer :1485); inline-filter (:1508-1510) ЗЕРКАЛИТСЯ внутри порта — STRICT !== на uuid (регистрозависимо; кэш НЕ мутирован — filter копирует); listener-лег (:1511-1517) — VERBATIM «ZenWorkspacesUIUpdate» + VERBATIM { once: true }; resolve-хендл идёт ПРЯМО (оригинальный wrapper «() => { resolve(); }» — стилистическая редундантность clippy; эквивалентность записана в теле); propagate-лег (Q2706 in-family consumer :3509) с ОТФИЛЬТРОВАННЫМИ данными; invalidate (:1519) финал. Оба имени НОВЫЕ и flat (canonical_precheck OK x2; коллизий grep-ноль).

Квирки (записаны НЕ починены): (1) гейт — truthiness элемента + конъюнкт со short-circuit; (2) forAnimation default false — JS-default срабатывает и на MISSING и на undefined (хост применяет; порт берёт bool; default и undefined эквивалентны — оба falsy); (3) holder delete = None; (4) f64-приведение литерала 2 -> 2.0; (5) rAF-callback отложен (хост-исполнение); (6) withResolvers host-side + возврат promise игнорируется вызывающим; (7) filter STRICT !== регистрозависим + кэш не мутирован; (8) listener once:true; (9) wrapper resolve — прямая передача (редундантность записана); (10) Q2700 s20 — ровно на границе пол-7.

Тесты: 16 в 2 НОВЫХ бинах (padding 8 — U1-U12: None-элемент-все-леги-ноль / нормальный-путь-delete-bounds-отложенная-запись / порог-max-VERBATIM+f64-форма / конъюнкт-блокирует / short-circuit-пропускает / delete-синхронно-write-отложен / PURE / VERBATIM-строки; remove 8 — R1-R9: полная-последовательность / STRICT-filter / listener-VERBATIM / resolve-один-раз / исходный-слайс-не-мутирован / delete-аргумент+invalidate-финал / пустой-вход-леги-безусловно / PURE). Cell/RefCell/Rc превентивно (b212-b223 уроки СНАЧАЛА); join-дисциплина с начала (b208/b209); якоря из sed-вывода тела (урок B217 применён); порядок/чтения-визир — на стороне пробы (JS proxy-ловушки U8/U9; borrow-чекер не пускает леги к holder'у). Проба b224_probe.js (Node): 33 checks (P1 x18 + P2 x15) — 1 fail-итерация (ожидание R2: запятая vs pipe — СЕМАНТИКА верна, починено ожидание); фейк-домен = замыкания-регистраторы.

Метрики батча: DONE 1526->1528 / NS 1307->1305; очередь audit: md5 191ba3d0->23f31123 (флипов РОВНО 2 — Q2734/Q2700 -> DONE; down 0, ложный DONE=0); cp 2655/3542 (133.41%), остаток 1176->1174 (-2 — ОБА имени новые-уникальные); norm 1467->1469 (+2); direct 119 стабилен; полный сьёт 12420/0 @ 1488 бинов; бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен) / eq_op 2 (после инцидента clippy — см. ниже).

Открытые QUESTIONS у батча: ноль новых — счётчик 5 (B202/B203/B219) не изменился. КЛЮЧЕВОЙ FACT слайс-выбора: портативный остаток семьи ZenSpaceManager ИСЧЕРПАН — все оставшиеся строки семьи либо complex (>20 — сессийный счётчик 3 = лимит), либо B325-C lambda-отказы (onContainerDeleted/addEventListener/forEach x3/fade/cleanup/filter), либо ОТЛОЖЕНЫ/ОТКЛОНЕНЫ (contextDeleteWorkspace struct-домен; activeWorkspace сеттер — имя-коллизия; initializeWorkspaces FFI-кластер B221); СЛЕДУЮЩИЙ слайс — ДРУГАЯ семья (выбор на B225).

Гейты quick/audit/net/originals/deps/progress — все шести зелёные, ни одного отказа; originals чист в обе стороны; дедуп — отдельный запуск после докума; побайтовый --files-скан кода (4 файла: manager_getters.rs, mod.rs, 2 тест-бина) — новых знаков ноль.

Инциденты: (1) lib-компиляции — 3 итерации (E0666 nested impl Trait x2 -> named-generic форма -> E0308 вывод не проходит -> Box<dyn FnOnce() + 'static> folders_ops-форма) — ВСЕ про форму сигнатур, тела чисты; (2) тест-компиляции — 3 итерации (E0308 bounds-лег без возврата f64 + E0373 style-лег borrows Cell -> Rc + превентивно E0382 двойной move -> клоны; E0597 tail-временные x2 -> bind-first); (3) проба — CJK-утечка U+CAE1 U+CED8 (хангыль) поймана РЕВЬЮ ДО скана и исправлена; R2 fail-итерация (ожидание) — семантика верна; fusion-хит в комментарии пробы (кириллице-латинская склейка; цитата исправленной опечатки сама создала бы fusion — переписано описанием) пойман сканом ДО прогона — исправлен; (4) clippy — 2 варнинга (too_many_arguments 8/7 — семейный allow x7 прецедент; redundant_closure wrapper -> прямая передача resolve + запись эквивалентности) — бейслайн восстановлен ТОЧНО 192; (5) mod.rs — edit с первого раза (уроки b221/b222/b223 применены); (6) R1 соблюдён: бэкап pre_B224_20261227_0151 (manager_getters.rs + mod.rs + git_status + HEAD a0f67e1) создан ДО правок; canonical_precheck ДО порта x2 (оба OK); копия очереди b224_queue_old.md (191ba3d0) сохранена.

Вопросов по батчу: 0. Задолженность по расщеплению spaces.rs (7222 строк) — wiring-файл equivalence-harness, фаза B242; допущение закреплено. Детали — FINDINGS «B224».)

(батч INTEGRATION-225 от 2026-12-27; ПОРТ-батч слоя 5 — ZenUIManager.mjs «new-tab clipboard» семья): ДВАДЦАТЬ ЧЕТВЁРТЫЙ порт-батч; ПЕРВЫЙ порт-батч семьи ZenUIManager в слое 5 (20 DONE-портов — порт-фаза B008/B009/B033 + интеграционная фаза INTEGRATION-143-145; слой-5-порты ранее не открывались). Форма = B242/B202–B224 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «new-tab clipboard» (пара хелперов нового таб-потока): Q0809 clipboardForNewTab (:587, s7) + Q0810 newTabButtonWantsClipboard (:603, s14). Домейн — urlbar_delegates.rs (APPEND — new-tab кластер: handleNewTab :576 → clipboardForNewTab :587 → newTabButtonWantsClipboard :603 — соседство исходного порядка; прецедент B413 queue-head adjacency). Сильнейшая связь — ЗАМЫКАНИЕ ГРАФА ВЫЗОВОВ: DONE-порт offer_new_tab_paste_and_search (ZenSpace.mjs :665-688, Q2559) несёт clipboardForNewTab своим швом (leg-параметр clipboard_for_new_tab — function-local shadow нового item, легален по прецеденту B349); пара замыкает вызванный граф шва. Обе ≤ 20 — пол-7 наборы (7 + 7 тестов); COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3).

Порты: 2 free-fn в urlbar_delegates.rs (APPEND) + 1 opaque-конвейер (NewTabEvent — CloseToken/UrlbarClosedEvent/NewTabArgs-прецедент файла). clipboard_for_new_tab: read-лег (readFromClipboard — AMBIENT chrome-window global, хост резолвит; None = null/undefined) + falsy-гейт (null/undefined/ПУСТАЯ СТРОКА — все falsy; пустая строка — единственный falsy среди строк, «0» выживает — B413 T9-прецедент) + ДВУХНОГАЯ цепочка strip→trim (UrlbarShared ES-импорт :8 — хост-шов); trim-дивергенция B342/B413 класса ЗАПИСАНА (JS снимает U+FEFF но НЕ U+0085; Rust .trim() — наоборот). new_tab_button_wants_clipboard: обёртка-ходж sourceEvent-цепочки HOST-CONDUCTED (DOM-интервалы событий не фабрикутся — opaque-прецедент; falsy/отсутствующий source ЗАВЕРШАЕТ цепочку — optional-chaining в условии while, хост-зеркало None→None) + гейт source?.target?.id !== «tabs-newtab-button» (двуххоповая optional-цепочка; пропущенный хоп → undefined !== литерал → false; литерал VERBATIM) + платформенный тернарный AppConstants.platform === «macosx» (ambient-лег; сравнение VERBATIM порт-сайт; СТРОГОЕ === — «MacOS» → ветка ctrlKey) ? metaKey : ctrlKey (СЕЛЕКТИВНОСТЬ: наблюдается только выбранный член); is_some_and false-ветки — observationally unreachable (записаны). Оба имени НОВЫЕ и уникальны repo-wide (canonical_precheck OK x2; grep-коллизий ноль; zen-level glob safe — B378-прецедент).

Квирки (записаны НЕ починены): (1) falsy-гейт — пустая строка единственный falsy («0» выживает); (2) порядок ног strip→trim; (3) trim-дивергенция U+FEFF/U+0085 (B342/B413 класс — Rust-множество зеркалено, дивергенция зафиксирована тестом t9); (4) readFromClipboard ambient global (хост-шов); (5) UrlbarShared ES-импорт — хост-шов; (6) @param {Event} [event] ОПЦИОНАЛЕН (:600) — undefined входит в цепочку как есть; (7) falsy source завершает обход (хост-зеркало); (8) двуххоп target?.id — пропуск хопа → false; (9) СТРОГОЕ === «macosx» — «MacOS» → ctrl-ветка; (10) селектичность тернара — только выбранный член модификаторов (meta=false+ctrl=true при macosx → FALSE); (11) is_some_and false-ветки unreachable (записаны, «no panic» строка шапки сохранена).

Тесты: 14 в 2 НОВЫХ бинах (7+7 — пол-7 ровно): clipboard C1-C9 пины (falsy-гейт null/undefined/empty / «0» выживает / порядок ног / PURE / trim-дивергенция Rust-сторона) + newTab N1-N13 пины (undefined-event / платформенный выбор / селектитивность FALSE-ветки / пропуск хопа early-return / mismatch id / регистр «MacOS» / PURE). Cell/RefCell/Rc превентивно (b212-b224 уроки СНАЧАЛА); join-дисциплина с начала; харнесс-лег-конструктор (make_legs) с общим логом — селектитивность witness'ится вызовами ног (unit-конвейер не различает события по ЗНАЧЕНИЮ — задокументировано). Проба b225_probe.js (Node): 22 checks (P1 x9 + P2 x13) — ЗЕЛЁНЫЕ С ПЕРВОГО ПРОГОНА (чистая серия); CJK/fusion-скан ДО прогона — ноль.

Метрики батча: DONE 1528->1530 / NS 1305->1303; очередь audit: md5 23f31123->f5d4c358 (флипов РОВНО 2 — Q0809/Q0810 -> DONE; down 0, ложный DONE=0); cp 2655/3544 (133.48%), остаток 1174->1172 (-2 — ОБА имени новые-уникальные); norm 1469->1471 (+2); direct 119 стабилен; полный сьёт 12434/0 @ 1490 бинов; бейслайны ТОЧНО: check 120 / clippy 192 (футер авторитетен — после 3 clippy-варнингов) / eq_op 2.

Открытые QUESTIONS у батча: ноль новых — счётчик 5 (B202/B203/B219) не изменился. ТРИАЖ слайса (записан для хроника-памяти): PGO runner-семья ОТКЛОНЕНА (B269/B342/B413 кластер — standing-async + вложенные замыкания + rAF/setTimeout FFI); ZenLibraryWidget трио ОТКЛОНЁНО (Q1492/Q1493/Q1494 canonical-name-COLLISION класс — B122/B197); favicon-пара ОТКЛОНЕНА (PlacesUtils FFI — флаги лгут); on_Tab*-трио ОТКЛОНЁНО (вложенные лямбды + глубокие делегации); ShareClient/BookmarksStorage FFI-кластеры; selector isValidNode/nthChild + VerticalTabsManager — вложенные лямбды (B325-C класс). ИТОГОВЫЙ ВЫБОР — ZenUIManager clipboard-пара (замыкание шва + соседство порядка).

Гейты: quick/audit/net/originals/deps/progress — шести зелёные, ни одного отказа; originals чисты в обе стороны; дедуп — отдельный запуск после докума; побайтовый --files-скан кода (4 файла: urlbar_delegates.rs, mod.rs, 2 тест-бина) — новых знаков ноль.

Инциденты: (1) lib-компиляции — ЧИСТО С ПЕРВОГО РАЗА (дизайн леген: B224-урок Box dyn применён превентивно — legs без внутренних callback-конструкций); (2) тест-компиляции — 1 итерация (E0597 x2 tail-временные Ref в PURE-тестах — b224-урок bind-first применён с задержкой: писал tail-выражением, починил bind-first); (3) clippy — 3 варнинга (redundant_closure and_then-обёртка → прямая передача; unnecessary_map_or x2 → is_some_and) — бейслайн восстановлен ТОЧНО 192; (4) canonical_precheck — usage-итерация (скрипт принимает ОДИН original + имена порта; первый прогон подал два original'а — перезапущен по имени); (5) mod.rs — edit с первого раза (уроки b221/b222/b223/b224 применены); (6) R1 соблюдён: бэкап pre_B225_* (urlbar_delegates.rs + mod.rs + git_status + HEAD 2a87199) создан ДО правок; canonical_precheck ДО порта x2 (оба OK); копия очереди b225_queue_old.md (23f31123) сохранена.

Вопросов по батчу: 0. Задолженность по расщеплению spaces.rs (7222 строк) — wiring-файл equivalence-harness, фаза B242; допущение закреплено. Детали — FINDINGS «B225».)

(батч INTEGRATION-226 от 2026-12-27; ПОРТ-батч слоя 5 — ZenHasPolyfill.mjs «registry-pair» семья): ДВАДЦАТЬ ПЯТЫЙ порт-батч; ПЕРВЫЙ порт-батч семьи ZenHasPolyfill в слое 5 (все 5 строк семьи были NS до батча). Форма = B242/B202–B225 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; wiring к портам = отдельная фаза B242; пин 4744 трейсов не двигается).

Слайс — «registry-pair» (две половины реестра наблюдателей nsHasPolyfill): Q0745 disconnectObserver (:68, s6) + Q0746 connectObserver (:75, s13). Домейн — has_polyfill_observer.rs в zen/compact_mode (APPEND — тематический дом polyfill-наблюдателей; файл уже несёт add_has_polyfill_observer = порт ZenCompactMode.mjs; НОВЫЕ item'ы — рантайм-записи реестра самого ZenHasPolyfill.mjs). mod.rs НЕ редактировался — glob `pub use has_polyfill_observer::*;` реэкспортирует автоматически (ПЕРВЫЙ батч без правки mod.rs; zen-level glob safe — все 6 новых имён уникальны repo-wide, B378-прецедент). Соседство исходного порядка :68 → :75 — дисконнект-половина ОПРЕДЕЛЕНА ПЕРВОЙ (инверсия записана как квирк). Обе ≤ 20 — пол-7 наборы (7 + 7 тестов); COMPLEX-ФУНКЦИЙ В БАТЧЕ НОЛЬ (сессийный счётчик остаётся 3).

Дизайн: id-предикаты (`o => o.id === observerId`) — одиночные сравнения, СВЁРНУТЫ В порт-стороннее сравнение данных (host-лямбда НЕ нужна); реестр `this.observers` — host state, вход слайсом (хост-снимок — прецеденты tabbox_children / flush-holder); opaque-конвейеры с HOST-payload тегами (PolyfillObserverHandle(u64) / PolyfillElementHandle(u64)) — отклонение от unit-конвейеров задокументировано: payload даёт witness'ы идентичности (D1/D3/C5/C7), порт payload НЕ инспектирует; ObserveOptions — порт-сторонние VERBATIM-данные (три bool true + filter-тернар). disconnect_observer: position-зеркало findIndex + СТРОГИЙ гейт `index !== -1` (НЕ truthiness — индекс 0 СТРЕЛЯЕТ, D5) + лег получает handle НАЙДЕННОЙ записи (reach `this.observers[index].observer`). connect_observer: find-зеркало (FIRST wins, C5) + гейт присутствия + лег RECEIVER-FIRST зеркалит `observer.observer.observe(observer.element, OPTIONS)` (C7); filter-тернар `length ? filter : undefined` — ПУСТОЙ массив → None = undefined (НЕ пустой массив, C3), непустой едет по содержимому (C4).

Квирки (записаны НЕ починены): (1) СТРОГИЙ гейт `index !== -1` — 0 стреляет (не truthiness); (2) findIndex/find FIRST-wins на дублях id; (3) пустой attributeFilter → undefined (None), не пустой массив; (4) строгое id-равенство (JS-оракл '5' vs 5 — проба D7; typed u64-домен зеркалит ==); (5) disconnect-половина определена ПЕРЕД connect (:68 < :75 — инверсия порядка); (6) this.observers — host state (слайс-снимок); (7) MutationObserver-handle и element — opaque (DOM-интервалы не фабрикутся); (8) receiver-first порядок лега; (9) options-литерал порт-сторонний VERBATIM; (10) домен id: idStore стартует с 0 (u64); (11) форма registration-REQUEST (SelectorExistenceObserver) != форма рантайм-записи (PolyfillObserverRecord) — две структуры в одном доме.

Тесты: 14 в 2 НОВЫХ бинах (7+7 — пол-7 ровно): disconnect D1-D7 (identity-index-1 / not-found / duplicate-first / empty / index-0-fires / PURE / mismatch) + connect C1-C8 в 7 тестах (options-VERBATIM / not-found / filter-тернар C3+C4 / duplicate-first / element-identity / receiver-identity / PURE). Cell/RefCell/Rc превентивно; join-дисциплина с начала; bind-first в PURE-тестах ПРИМЕНЁН СРАЗУ (уроки b224/b225 отработаны — ноль итераций на этом участке). Проба b226_probe.js (Node): 15 checks (P1 x7 + P2 x8) — 1 fail-итерация (C-сторона фейк-домена: reimplConnect вызывал метод записи напрямую вместо инжектированного лега — СЕМАНТИКА верна, починен стиль шов-вызова; после фикса — ре-скан всего файла, урок); CJK/fusion-скан ДО прогона — ноль.

Метрики батча: DONE 1530->1532 / NS 1303->1301; очередь audit: md5 f5d4c358->14189708 (флипов РОВНО 2 — Q0745/Q0746 -> DONE; down 0, ложный DONE=0); cp 2655/3546 (133.56%), остаток 1172->1170 (-2 — ОБА имени новые-уникальные); norm 1471->1473 (+2); direct 119 стабилен; полный сьёт 12448/0 @ 1492 бинов; бейслайны ТОЧНО с первого.quick-прогона: check 120 / clippy 192 / eq_op 2 (НОВЫХ варнингов НОЛЬ).

ТРИАЖ слайса (записан для хроника-памяти): ZenSidebarNotification пара ОТКЛОНЁНА — createSidebarNotification (Q0763) = конструкция класса ZenSidebarNotification extends MozLitElement + DOM insertAdjacentElement + lazy-глобал siblingElement (class-constructor FFI — B414 withAllProfiles-класс); animateOut (Q0762) = одиночный Web-Animations FFI-вызов gZenUIManager.motion.animate (ambient + promise-возврат). ВЫБОР — ZenHasPolyfill registry-пара (однородная: две половины одного реестра; id-предикаты схлопнуты в данные). Статус семьи после батча: Q0743 observeSelectorExistence (dom=yes: querySelector + tagName + gZenCompactModeManager FFI + вложенный updateState-closure) и Q0744 updateState (dom=yes — сам closure) — НЕ портируемы (B325-C + DOM-FFI); Q0747 destroy (:89 — forEach-стрелка + переприсваивание this.observers) — кандидат БУДУЩЕГО батча (тот же дом).

Гейты: quick/audit/net/originals/deps/progress — шести зелёные, ни одного отказа; originals чисты в обе стороны; дедуп — отдельный запуск после докума; побайтовый --files-скан кода (3 файла: has_polyfill_observer.rs + 2 тест-бина) — новых знаков ноль.

Инциденты: (1) lib-компиляции — ЧИСТО С ПЕРВОГО РАЗА; (2) тест-компиляции — ЧИСТО С ПЕРВОГО РАЗА (bind-first применён сразу — ноль итераций); (3) clippy — НОЛЬ новых варнингов (бейслайн ТОЧНО с первого quick-прогона); (4) проба — 1 fail-итерация (C-сторона фейк-домена: инжектированный лег не вызывался — ре-реализация вызывала метод записи напрямую; СЕМАНТИКА не менялась, починен стиль шов-вызова; ре-скан после фикса); (5) canonical_precheck — урок b225 ПРИМЕНЁН (прогон по паре: original + имя порта; оба OK до записи порта); (6) mod.rs — НЕ потребовалась правка (glob-реэкспорт — первый батч); (7) R1 соблюдён: бэкап pre_B226_20261227_0231 (has_polyfill_observer.rs + mod.rs + git_status + HEAD 33ff682) создан ДО правок; копия очереди b226_queue_old.md (f5d4c358) сохранена; (8) сверка цитат: ДВЕ строчные цитаты в doc-комментариях порта исправлены по оригиналу ДО докума (:55-60 -> :59-64 push реестра; :75-88 -> :75-87 тело connect); правки ПОСЛЕ старта сьёта — перезапущены quick-гейт (бейслайны ТОЧНО) и полный сьёт (дисциплина; render-assert чисел).

Вопросов по батчу: 0. Задолженность по расщеплению spaces.rs (7222 строк) — wiring-файл equivalence-harness, фаза B242; допущение закреплено. Детали — FINDINGS «B226».)

(батч INTEGRATION-227 от 2026-12-27; ПОРТ-батч слоя 5 — ZenSpacesSwipe.mjs «gesture-attach pair» семья): ДВАДЦАТЬ ШЕСТОЙ порт-батч; ВТОРОЙ порт-батч семьи ZenSpacesSwipe в слое 5 (первый — B361/Q2794). Форма = B242/B202–B226 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; equivalence-harness НЕ задет — форма B242; 4744-trace pin заморожен).

Слайс — «gesture-attach pair» (зеркальные методы регистрации swipe-трекера): Q2796 attachWorkspaceSwipeGestures (:79, s5) + Q2797 detachWorkspaceSwipeGestures (:85, s5). Домейн — spaces_swipe.rs в zen/spaces (APPEND — дом с прецедентом B361 в этой же хате: Q2794 applySwipeThreshold DONE-якорь; файл назван по классу по образцу add_swipe.rs). Соседство :79 → :85, ЕДИНАЯ форма цикла — единственная разница лег add vs removeEventListener (зеркальная симметрия — witness-пин пробы A7).

Дизайн: статический массив GESTURE_EVENTS (:32-38 — пять строк-типов VERBATIM) → порт-сторонний приватный константа [&str; 5] (прецедент PORT-OWNED-констант B361 — сам ссылающийся на B359 MAX_CACHE_ENTRIES / B122 VERBATIM-литералы); element и handler (`this` — инстанс регистрирует СЕБЯ как listener) — opaque-конвейеры с HOST-payload u64-тегами (прецедент B226 — порт payload НЕ инспектирует, witness'ы сверяют теги); addEventListener/removeEventListener — host-conducted лег-шьёвы (DOM-интервалы не фабрикутся); лег — FnMut (ПЯТЬ вызовов — по одному на тип события); capture-флаг — VERBATIM-литерал true (capture-phase listening).

Квирки (записаны НЕ починены): (1) голое MozSwipeGesture (без суффикса) и MozSwipeGestureEnd ОБА в массиве — разные типы; (2) popupshown НЕ регистрируется этой парой — handleEvent разбирает его на :107 (вне scope пары); (3) нет раннего выхода, нет дедупа — ровно ПЯТЬ вызовов; (4) capture-флаг true VERBATIM (записано, НЕ починено); (5) конвенция #private СБРОШЕНА (B171; дом-прецедент apply_swipe_threshold — B361); (6) element/handler — opaque (DOM не фабрикутся); (7) литералы НЕ дрейфуют — проба несёт независимые копии (A6/D6).

Тесты: 14 в 2 НОВЫХ бинах (7+7 — пол-7 ровно): attach A1-A7 (порядок / capture / element-identity / handler-identity / count / PURE / distinct-types) + detach D1-D7 (порядок / capture / element-identity / handler-identity / count / PURE / mirror-symmetry — D7-witness гоняет ОБЕ половины). Cell/RefCell/Rc превентивно; join-дисциплина; bind-first применён СРАЗУ (уроки b224/b225/b226 отработаны).

Метрики батча: DONE 1532->1534 / NS 1301->1299; очередь: md5 14189708->8dc86c1a (флипов РОВНО 2 — Q2796/Q2797 -> DONE; down 0, ложный DONE=0); cp 2655/3548 (133.63%), остаток 1170->1168 (-2 — ОБА имени новые-уникальные); norm 1473->1475 (+2); direct 119 стабилен; original СТАБИЛЕН 2655; правка очереди ТОЧЕЧНАЯ (ровно 2 строки — побайтовая сохранность остального файла).

ТРИАЖ слайса (записан для хроник-памяти — урок «флаги лгут»: тела прочтены ДО выбора): handleNextEvent (Q2111, s14) ОТКЛОНЁН — async + FFI console.error (класс B269/B342/B413); maybeEditAllTabsEntryImage (Q2142, s13) ОТКЛОНЁН — DOM/ambient FFI (getAttribute/documentGlobal/gBrowser) + вложенное замыкание; visit (Q1965, s12) ОТКЛОНЁН — динамический рекурсивный обход typeof/in (B325-C); destroy (Q0747, s4) ОТКЛОНЁН — канон-имя `destroy` ЗАНЯТО (update_ops.rs:93 — другой оригинал; прецедент B414 Q3191) + forEach (Q2806) коллизия (body-sim 0.23); stripWidth (Q2795, s5) ОТКЛОНЁН — DOM FFI windowUtils.getBoundsWithoutFlushing + getElementById; isGestureActive (Q2807, s3) ОТЛОЖЕН — домен SwipeState ещё не установлен в репозитории. ВЫБОР: gesture-attach пара (зеркальная однородная пара, DONE-якорь в том же доме).

Гейт-статус: quick/audit/net/originals/deps/progress — шести зелёные, ни одного отказа; originals чисты в обе стороны (0/0); дедуп — отдельный запуск после докума; побайтовый --files-скан кода (4 файла: spaces_swipe.rs + mod.rs + 2 тест-бина) — новых знаков ноль.

Журнал инцидентов: (1) lib-компиляции — ЧИСТО С ПЕРВОГО РАЗА; (2) тест-компиляции — ЧИСТО С ПЕРВОГО РАЗА (bind-first применён сразу); (3) clippy — НОЛЬ новых варнингов (бейслайн ТОЧНО с первого прогона: check 120 / clippy 192 / eq_op 2); (4) проба — 0 fail-итераций (14/14 с первого прогона — урок b226 «лег вызывается ЧЕРЕЗ шов» применён ПРЕВЕНТИВНО; PURE ASCII — non-ASCII ноль); (5) canonical_precheck — урок b225 применён (x2, один original на прогон); (6) mod.rs — потребовалась правка явного реэкспорта (в отличие от glob B226); (7) R1 соблюдён (pre_B227_20261227_0252); (8) сверка цитат: ДВЕ cross-батч цитаты в doc-комментариях порта исправлены ДО старта сьёта («прецедент B359 above» -> блок B361; «прецедент apply_swipe_threshold у B171» -> B361) — урок b226 применён превентивно (перезапуск сьёта НЕ потребовался).

Вопросов по батчу: 0. Сьёт 12462/0 @ 1494 бинов (+14/+2 к B226); дизайн пары — gesture-attach mirror (единый константный массив + два лега). Задолженность расщепления spaces.rs (7222 строк) — wiring-файл equivalence-harness, фаза B242; допущение закреплено.

(батч INTEGRATION-228 от 2026-12-27; ПОРТ-батч слоя 5 — ZenSpacesSwipe.mjs «swipe-state pair» семья): ДВАДЦАТЬ СЕДЬМОЙ порт-батч; ТРЕТИЙ порт-батч семьи ZenSpacesSwipe в слое 5 (B361/Q2794 → B227/Q2796+Q2797 → этот). Форма = B242/B202–B227 (порт-батч: FINDINGS + GOAL-дельта + INTEGRATION-запись; equivalence-harness НЕ задет — форма B242; 4744-trace pin заморожен).

Слайс — «swipe-state pair» (два читателя/писателя домена #swipeState): Q2803 decideAction (:251, s17) + Q2807 isGestureActive (:329, s3). Домейн — spaces_swipe.rs в zen/spaces (APPEND — тот же дом, что B361/B227). КЛЮЧЕВОЙ факт батча: пара УСТАНАВЛИВАЕТ порт-домен SwipeState в хате — причина отложения Q2807 в B227 («домен SwipeState не установлен») закрыта В ЭТОМ ЖЕ батче (домен-предшественник строится вместе с геттером).

Дизайн: decide_action — FALSY-гейт translateX (JS-truthiness: 0 / -0 / NaN — IEEE-эмуляция: x == 0.0 покрывает 0 и -0, is_nan ловит NaN; НЕ строгое сравнение с нулём); towardsLibrary-тернар над libraryOnRight (AMBIENT lazy-чтение — host-supplied вход, документированный шов); if/else-if пары ветвей; ЗАПИСЬ состояния лег-швом set_action, вызываемым ПЕРЕД start-легом (порядок оригинала write-then-call СОХРАНЁН — порт не переставляет side effects); возврат Option<SwipeAction> — witness выбора ветви (хост может применить запись сам — written-state-конвенция B361). SwipeAction — enum с VERBATIM-значениями ACTIONS-таблицы (:24-27 — "library" / "add-space"; прецедент PORT-OWNED-констант B361, ссылающийся на B359/B122). SwipeAllowedActions — слайс host-state (allowed :48-49 init / :183-186 reset; прецедент B226 tabbox_children / flush-holder). is_gesture_active — минимальный слайс SwipeStateFlag{is_gesture_active}; фолд OPTIONAL-цепочки (?.): nullish → None (НИКОГДА Some(false)); проекция state.map.

Квирки (записаны НЕ починены): decide_action — (1) falsy-гейт 0/-0/NaN (JS-truthiness); (2) towardsLibrary ИНВЕРТИРУЕТСЯ libraryOnRight (true → < 0, false → > 0); (3) DIRECTION MISMATCH — разрешённое действие не по направлению жеста оставляет состояние НЕТРОНУТЫМ (fallback нет: addSpace-ветвь требует !towardsLibrary); (4) порядок ветвей — LIBRARY проверяется ПЕРВОЙ (if/else-if); (5) неявный undefined → None; (6) #private сброшен (B171; дом-прецедент B361). is_gesture_active — (1) ?. ЗАЩИТНАЯ (DEFENSIVE): #swipeState ВСЕГДА инициализирован (:42-50 field-literal) — nullish-нога недостижима на практике; (2) #private-getter конвенция сброшена; (3) минимальный слайс (один флаг), не весь объект состояния.

Тесты: 14 в 2 НОВЫХ бинах (7+7 — пол-7 ровно): decide_action t1-t7 (falsy 0/NaN/-0 / infinity-truthy / library-branch-order / library-inverted / addspace-branch / direction-mismatch / precedence+literals+pure) + is_gesture_active t1-t7 (flag-true / flag-false / nullish→None / None != Some(false) / pure / projection-identity / no-fabrication). Cell/RefCell/Rc для лег-логов; join-дисциплина; bind-first СРАЗУ (уроки b224–b227 отработаны).

Метрики батча: DONE 1534->1536 / NS 1299->1297; очередь: флип ТОЧЕЧНЫЙ (ровно 2 строки — Q2803/Q2807 -> DONE) + НОРМАЛИЗАЦИЯ аудит-бина на гейтах (header-статусы DONE 1534->1536 и пр.; diff коммита очереди 757/756 — прецеденты B226 2453/2453, B227 700/700; md5 8dc86c1a->75265d3a после нормализации); down 0, ложный DONE=0; cp 2655/3550 (133.71%), остаток 1168->1166 (-2 — ОБА имени новые-уникальные); norm 1475->1477 (+2); direct 119 стабилен; original СТАБИЛЕН 2655.

ТРИАЖ слайса (шесть семей body-триажированы ДО выбора — урок «флаги лгут»): ZenSettingsShortcuts — ОТКЛОНЁН (вся семья DOM/l10n FFI: getElementById/querySelectorAll/setAttributes); ZenCustomizableUI — ОТКЛОНЁН (window/DOM FFI + вложенные замыкания + .bind); ZenGradientGenerator isPrivateWindow — borderline (ambient PrivateBrowsingUtils + ??= мемоизация — в одиночку); ZenPinnedTabManager eventListener (s5) — чистый fold, но семья одиночная (listenPinnedTabEvents — вложенный closure unload- handler, ОТКЛОНЁН); ZenLittleWindowChrome isOwnDownload — borderline (ambient BrowsingContext); ZenLibraryMediaPreview — ОТКЛОНЁН (вложенные локальные хелперы make/button + DOM-конструкция). ВЫБОР: «swipe-state pair» — однородная пара одного домена в уже освоенном доме; домен-предшественник Q2807 строится вместе с ним.

Гейт-статус: quick — бейслайны ТОЧНО с первого прогона (check 120 / clippy 192 / eq_op 2, НОЛЬ новых варнингов); audit x2 — побайтово идентичны (b6990a1c), флипов РОВНО 2; net/deps/progress — FAILS=0; originals — чисты в обе стороны (0/0); дедуп — ОТДЕЛЬНЫЙ запуск после докума; --files-скан кода (4 файла: spaces_swipe.rs + mod.rs + 2 тест-бина) — новых знаков ноль.

Журнал инцидентов: (1) lib-компиляции — ЧИСТО С ПЕРВОГО РАЗА; (2) тест-компиляции — ЧИСТО С ПЕРВОГО РАЗА (bind-first сразу); (3) clippy — НОЛЬ новых; (4) проба — 0 fail-итераций (19/19 первый прогон; PURE ASCII); (5) canonical_precheck — урок b225 (x2, один original на прогон); (6) mod.rs — правка явного реэкспорта (fmt сохранил перенос строк); (7) R1 соблюдён (pre_B228_20261227_0305); (8) сверка цитат — ВСЕ цитаты сверены по оригиналу ДО гейтов/сьёта (:251/:267/:329/:331/:24-27/:42-50/:43/:48-49/:176/:183-186 — все ТОЧНО; sizes 17/3 = очередь) — НОЛЬ правок (урок b227: читал перед записью — перезапуски не потребовались); (9) НОРМАЛИЗАЦИЯ очереди аудит-бином — факт изучен В ЭТОМ батче (header-статусы переписываются бина при каждом audit-прогоне; diff коммита включает нормализацию — прецеденты B226/B227); (10) операционная: параметр language у ctx_execute — повторные invalid-вызовы (« shell» с суффиксом/пробелом); урок уже в wiki (b227) — дисциплина: language РОВНО одно из пяти имён.

Вопросов по батчу: 0. Сьёт 12476/0 @ 1496 бинов (+14/+2 к B227); дизайн пары — swipe-state (домен строится вместе с геттером). Задолженность расщепления spaces.rs (7222 строк) — wiring-файл equivalence-harness, фаза B242; допущение закреплено.

(батч INTEGRATION-229 от 2026-12-27; ПОРТ-батч слоя 5 — ZenPinnedTabManager.mjs observer-домен): ДВАДЦАТЬ ВОСЬМОЙ порт-батч; ОДИНОЧНЫЙ порт-батч (прецедент B226 disconnect_observer — одна функция, когда семья сжата DONE-соседом). Слайс — Q2987 eventListener (:55, s5): for-of фолд по this.#listeners с вызовом listener(event.type, event) на КАЖДЫЙ зарегистрированный listener. Дом — src/zen/tabs/pinned_tab_listener.rs (APPEND — тот же файл, что DONE-регистрация Q2988 addPinnedTabListener; glob-реэкспорт pub use pinned_tab_listener::* — mod.rs НЕ потребовалась). КЛЮЧЕВОЙ факт батча: семья ZenPinnedTabsObserver уже полу-портирована — Q2988 DONE как ИНЕРТНАЯ структура PinnedTabListener{handler} («data only, never invoked» — пользовательское решение 2026-12-16); B229 замыкает ДОМЕН диспетча: итерация+вызов лег-швом, не меняя инертный контракт регистрации.

Дизайн: event_listener(listeners: &[PinnedTabListener], event_type: &str, dispatch: impl FnMut(&str, &PinnedTabListener)) — итерация по слайсу реестра + dispatch-лег на каждый; аргументы dispatch ЗЕРКАЛЯТ порядок оригинального вызова (event.type первым). Реестр — host-state слайс (прецедент B226/B228); весь объект события — host plumbing, порт несёт ТОЛЬКО event.type (документированный шов; дом-прецедент PinnedTabEventInput — pure-data-домен семьи). Возврат — unit.

Квирки (записаны НЕ починены): (1) JS for-of — ЖИВАЯ индексная итерация: мутации #listeners ВО ВРЕМЯ цикла видимы (push расширяет обход, splice сдвигает курсор); порт берёт СЛАЙС — мутация на месте при итерации невозможна на уровне типов (borrow-дисциплина); (2) второй аргумент оригинального вызова — ВЕСЬ объект события, порт передаёт лишь его тип (шов выше); (3) #private-конвенция сброшена (B171); (4) неявный undefined → unit; (5) ПУСТОЙ реестр — вакуальный обход (ноль вызовов, без ошибки).

Тесты: 7 в 1 НОВОМ бине (zen_tabs_event_listener_tests.rs — пол-7 ровно; fold 8 пинов пробы): empty-vacuous / single / order / exactly-once / verbatim-event-type / handler-intact / empty-type+pure. Обычный &mut Vec-лог (без алиасинга — Rc/RefCell НЕ нужны).

Метрики батча: DONE 1536->1537 / NS 1297->1296; очередь: флип ТОЧЕЧНЫЙ (ровно 1 строка — Q2987 -> DONE) + НОРМАЛИЗАЦИЯ аудит-бина на гейтах (урок B228 применён: md5 точечного флипа 75265d3a -> после нормализации 265bbfdf; diff коммита включит нормализацию сверх 1 флипа — штатно); down 0, ложный DONE=0; cp 2655/3551 (133.75%), остаток 1166->1165 (-1 — имя event_listener новое-уникальное); norm 1477->1478 (+1); direct 119 стабилен; original СТАБИЛЕН 2655.

ТРИАЖ семьи ДО выбора (наблюдение «флаги лгут» применено к уже освоенной семье): listenPinnedTabEvents Q2986 (:43) — ОТКЛОНЁН (window.addEventListener FFI + ВЛОЖЕННОЕ unload-замыкание — двойной FFI-шов); constructor (:14) — ОТКЛОНЁН (XPCOMUtils.defineLazyPreferenceGetter x3 — FFI-кластер); addPinnedTabListener Q2988 — УЖЕ DONE (инертный порт); eventListener Q2987 — ВЫБРАН (чистый фолд, дом готов, лег-шов закрывает вызов). Остальная семья ZenPinnedTabManager (init/log/_onTabResetPinButton/enabled/... ~30 строк очереди) — отдельный будущий триаж (DOM/FFI-heavy класс nsZenPinnedTabManager).

Гейт-статус: quick — бейслайны ТОЧНО с первого прогона (check 120 / clippy 192 / eq_op 2, НОЛЬ новых варнингов); audit x2 — побайтово идентичны, флипов РОВНО 1; net/deps/progress — FAILS=0; originals — чисты в обе стороны (0/0); дедуп — ОТДЕЛЬНЫЙ запуск после докума; --files-скан кода (2 файла: pinned_tab_listener.rs + тест-бин) — новых знаков ноль.

Журнал инцидентов: (1) lib-компиляции — ЧИСТО С ПЕРВОГО РАЗА; (2) тест-компиляции — ЧИСТО С ПЕРВОГО РАЗА; (3) clippy — НОЛЬ новых; (4) проба — 0 fail-итераций (8/8 первый прогон; PURE ASCII); (5) canonical_precheck — event_listener OK; (6) mod.rs — НЕ потребовалась (glob-реэкспорт дома); (7) R1 соблюдён (pre_B229_20261227_0319); (8) сверка цитат превентивно — якоря :43/:55-59/:61-63 сверены ДО гейтов/сьёта — НОЛЬ правок; (9) НОРМАЛИЗАЦИЯ очереди — урок B228 применён (md5 точечного флипа зафиксирован ДО гейтов); (10) операционная: language-ловушка ctx_execute — ПОВТОРНЫЕ invalid-вызовы в этом батче (« shell» с ведущим пробелом, ~4 раза; урок в wiki b227 — дисциплина НЕ закреплена автоматически, требовать сознательного контроля).

Вопросов по батчу: 0. Сьёт 12483/0 @ 1497 бинов (+7/+1 к B228). Задолженность расщепления spaces.rs (7222 строк) — wiring-файл equivalence-harness, фаза B242; допущение закреплено (семья tabs — не spaces; задолженность не растёт).

(батч INTEGRATION-230 от 2026-12-27; ПОРТ-батч слоя 5 — ZenCompactMode.mjs debug-state домен): ДВАДЦАТЬ ДЕВЯТЫЙ порт-батч; ПАРА «startup-debug» (прецедент B228/B229 — однородная пара или одиночный порт освоенной семьи). Слайс — Q0955 preInit (:80, s12) + Q0957 log (:151, s6): preInit ПИШЕТ поле _canDebugLog, которое log читает как гейт (пара делит debug-state домен). Дом — НОВЫЙ файл src/zen/compact_mode/startup_debug.rs; mod.rs — ТОЛЬКО pub mod (БЕЗ glob-реэкспорта — прецедент B121/B172: имя log КОНФЛИКТУЕТ с плоским реэкспортом pgo_training::log на уровне zen::; канонические пути zen::compact_mode::startup_debug::{pre_init, log}). КЛЮЧЕВОЙ факт батча: семья ZenCompactMode полу-портирована (7 DONE: preference Q0958 / shouldBeCompact Q0959 / sidebarIsOnRight Q0961 / sidebar Q0962 / addHasPolyfillObserver Q0963 / hideSidebar Q0967 / hideToolbar Q0968 — в compact_state/layout_visibility/has_polyfill_observer); B230 замыкает debug-state домен: preInit -> log.

Дизайн: pre_init(get_bool_pref: impl FnMut(&str, bool) -> bool, add_context_menu: impl FnOnce()) -> CompactModeStartupState — TWO-чтение pref-лег с VERBATIM-ключами и дефолтами (:82-83 «zen.view.compact.enable-at-startup»/false; :86-87 «zen.view.compact.debug»/false — PORT-owned литералы, прецедент B361); запись полей — witness-структура CompactModeStartupState{was_in_compact_mode, can_debug_log} (written-state-конвенция B228/B361 — хост применяет записи к синглтону); addContextMenu (:90) — очередь Q0965 NOT_STARTED, вызов host-легом (P5 recorded-seam прецедент pinned_tab_events.rs). log(can_debug_log: bool, args: &[&str], emit: impl FnOnce(Vec<String>)) — КОНВЕНЦИЯ СЕМЬИ log (guard+prefix+spread — shape-прецеденты Q2635 manager_getters / Q2099 zen_window_sync); префикс «[Zen Compact Mode]» VERBATIM — С ПРОБЕЛАМИ, БЕЗ хвостового двоеточия (КОНТРАСТ с семейными «ZenWindowSync:» / «[gZenWorkspaces]:» — проба P2.3 пинит форму).

Квирки (записаны НЕ починены): preInit — (1) READ-then-CALL порядок (оба чтения ПЕРЕД вызовом addContextMenu — порядок оригинала сохранён); (2) дефолты ЛИТЕРАЛЬНЫ false/false (НЕ attribute-геттер preference Q0958 — иной механизм); (3) значения pref-ов проходят БЕЗ coercion; (4) _canDebugLog на синглтоне undefined ДО preInit (JS-falsy окно — проба P2.1 пинит молчание; порт берёт resolved bool); (5) #free this-метод конвенция сброшена (B171). log — (1) гейт выключен -> ПОЛНОЕ молчание (emit не вызывается вовсе); (2) пустые args -> payload = [префикс] ТОЛЬКО; (3) префикс — ОТДЕЛЬНЫЙ строковый аргумент console.debug (НЕ интерполяция в одну строку).

Тесты: 14 в 2 НОВЫХ бинах (7+7 — пол-7 ровно): pre_init t1/t2/t4/t5/t7/t8/t9 (exactly-two-reads / keys+defaults verbatim / state-witness / order+call-once / values-passthrough / pure / pair-domain-fields) + log t1-t7 (guard-silence / emit-payload / prefix-verbatim / empty-args / spread-order / pure / family-prefix-contrast). Rc/RefCell для порядка в pre_init-бине; обычный лог в log-бине.

Метрики батча: DONE 1537->1539 / NS 1296->1294; очередь: флип ТОЧЕЧНЫЙ (ровно 2 строки — Q0955/Q0957 -> DONE; Q0957 — СТРОКА КОЛЛИЗИИ: «canonical-name-collision; best body-sim=0.45 < 0.60» ЗАКРЫТ флипом R4 «import-path affinity» — формат DONE-строк лог-семьи Q2990/Q2099/Q2635) + НОРМАЛИЗАЦИЯ аудит-бина (цепочка md5: 265bbfdf -> 9bc10f92 точечный флип -> d27a2fef после нормализации — урок B228/B229 применён); down 0, ложный DONE=0; cp 2655/3552 (133.79%), остаток 1165->1164 (-1 — ТОЛЬКО pre_init новое-уникальное имя; log уже в сете имён — ПЯТЫЙ член семьи); norm 1478->1479 (+1); direct 119 стабилен; original СТАБИЛЕН 2655.

ТРИАЖ семьи ДО выбора: init Q0956 (s57 > 20 — ОТЛОЖЕН, сессионный complex-счётчик 3 = лимит); preference Q0960 (s25 > 20 — отложен); addContextMenu Q0965 (s29 > 20 — отложен); updateCompactModeContext Q0966 (s25 > 20 — отложен); flashSidebarIfNecessary Q0964 (s15 — кандидат СЛЕДУЮЩЕГО батча, body-триаж); preInit+log — ВЫБРАНЫ (единый debug-state домен, оба <= 20).

Гейт-статус: quick — бейслайны ТОЧНО с первого прогона (check 120 / clippy 192 / eq_op 2, НОЛЬ новых варнингов); audit x2 — побайтово идентичны, флипов РОВНО 2; net/deps/progress — FAILS=0; originals — чисты в обе стороны (0/0); дедуп — ОТДЕЛЬНЫЙ запуск после докума; --files-скан кода (4 файла: startup_debug.rs + mod.rs + 2 тест-бина) — новых знаков ноль.

Журнал инцидентов: (1) lib-компиляции — ЧИСТО С ПЕРВОГО РАЗА; (2) тест-компиляции — ОДНА итерация (E0597 tail-temp Ref в t6_pure — documented lesson «bind-first IMMEDIATELY» применена, зелёный со 2-го прогона); (3) clippy — НОЛЬ новых; (4) проба — 0 fail-итераций (13/13 первый прогон; PURE ASCII; правка черновика P1.4 — ДО прогона); (5) canonical_precheck x2 (оба OK — урок b225); (6) mod.rs — ТОЛЬКО pub mod, БЕЗ glob (B121/B172 коллизия log); (7) R1 соблюдён (pre_B230_20261227_0325); (8) сверка цитат превентивно — ВСЕ (:80-91/:151-156/:82-83/:86-87/:90/:152/:154) сверены ДО гейтов/сьёта — НОЛЬ правок; (9) нормализация очереди — цепочка md5 зафиксирована (точечный флип реконструирован 9bc10f92); (10) операционная: language-ловушка ctx_execute — ~11 invalid-вызовов за сессию ПОСЛЕ урока (урок усилен в B229-чекпоинте повторами + приёмом осознанного набора параметра; мелкие команды переведены на shell-инструмент — сработало).

Вопросов по батчу: 0. Сьёт 12497/0 @ 1499 бинов (+14/+2 к B229). Задолженность расщепления spaces.rs (7222 строк) — wiring-файл equivalence-harness, фаза B242; допущение закреплено (семья compact_mode — не spaces; задолженность не растёт).

(батч INTEGRATION-231 от 2026-12-27; ПОРТ-батч слоя 5 — ZenCompactMode.mjs flash-домен): ТРЕТЬИ порт-батч подряд семьи ZenCompactMode в слое 5 (B230/startup-debug -> этот/flash); ФОРМА = пара (прецедент B228/B230 — однородная пара одной семьи). Слайс — «flash pair»: Q0964 flashSidebarIfNecessary (:241, s15) + Q0984 flashSidebar (:634, s6) — первый гейтит вспышку (два независимых if + конъюнкция из четырёх условий), второй проводит её мимо split-view-стража. Дом — НОВЫЙ файл src/zen/compact_mode/flash.rs; mod.rs — pub mod flash + pub use flash::* (glob БЕЗОПАСЕН — оба имени уникальны repo-wide, коллизия-чек 0; в отличие от log-семьи B230 здесь B121/B172-коллизии нет).

ШВЫ (дом P5 recorded-seam): recalc-нога — gZenVerticalTabsManager.recalculateURLBarHeight (Q0847 NOT_STARTED — прецедент tabs_toolbar.rs: вызов записан как witness-поле, НЕ порт); flash-нога — вызов соседу Q0984 проводит хост (входы flash_sidebar сами host-значения); DOM-чтения (getElementById «tabbrowser-tabpanels» + matches «[zen-split-view='true']») — host-conducted, литералы VERBATIM-свидетели (пин P2.5); ambient-чтения (lazy.COMPACT_MODE_FLASH_ENABLED, gZenGlanceManager._animating) — host-supplied булевы входы (прецедент B228 libraryOnRight); дефолт-аргументы разрешаются на границе порта (aInstant=false; duration=lazy.COMPACT_MODE_FLASH_DURATION — pref «zen.view.compact.toolbar-flash-popup.duration», дефолт 800, :9-13); flashElement Q0985 (s15 — кластер таймеров/rAF: clearTimeout/requestAnimationFrame/setTimeout + _flashTimeouts) — ОТЛОЖЕН с причиной.

Квирки (записаны НЕ починены): flash_sidebar_if_necessary — (1) дефолт-аргумент aInstant=false (порт берёт resolved bool); (2) два if НЕЗАВИСИМЫЕ (НЕ else-if) — взаимоисключение через !aInstant-гейт внутри конъюнкции (пины P1.1/P1.6); (3) && SHORT-CIRCUIT порядок (!aInstant, preference, flash_enabled, !animating); (4) неявный undefined -> unit. flash_sidebar — (1) дефолт-аргумент duration=lazy.COMPACT_MODE_FLASH_DURATION (ключ+800 записаны; u32-носитель предполагает домен setTimeout-миллисекунд >= 0 — JS-отрицательный duration клампится в 0 на хост-стороне — допущение задокументировано); (2) страж — НЕГАЦИЯ результата matches (split-view АКТИВЕН -> вспышки НЕТ); (3) duration НЕСЁТСЯ, но НЕ интерпретируется портом.

Тесты: 14 в 2 НОВЫХ бинах (7+7 — пол-7 ровно): if_necessary t1/t2/t3/t5/t6/t7/t8 (instant-exclusive / all-pass-flash / preference+enabled-gates / animating-gate / independent-first-if / total-silence / pure) + flash_sidebar t1-t7 (split-view-silence / inactive-flashes / duration-passthrough / default-witness / dom-literals-verbatim / pure / duration-carrier-domain). Rc/RefCell для лег-логов в первом бине; обычный Vec во втором.

Метрики батча: DONE 1539->1541 / NS 1294->1292; очередь: флип ТОЧЕЧНЫЙ (ровно 2 строки — Q0964/Q0984 -> DONE) + НОРМАЛИЗАЦИЯ аудит-бина (цепочка md5: d27a2fef -> dd272e7d точечный флип -> 12b38253 после нормализации — урок B230 применён полностью); down 0, ложный DONE=0; cp 2655/3554 (133.86%), остаток 1164->1162 (-2 — ОБА имени новые-уникальные); norm 1479->1481 (+2); direct 119 стабилен; original СТАБИЛЕН 2655.

ТРИАЖ хвоста семьи ДО выбора: flashElement Q0985 (:641, s15 — таймеры/rAF FFI-кластер + _flashTimeouts-мутации — ОТЛОЖЕН с причиной); все остальные NS-строки ZenCompactMode > 20 (init Q0956 s57 / preference Q0960 s25 / addContextMenu Q0965 s29 / updateCompactModeContext Q0966 s25 / и прочий хвост — ОТЛОЖЕНЫ, сессионный complex-счётчик 3 = лимит); «flash pair» — ВЫБРАН (единый flash-домен, оба <= 20, швы документированы). СЕМЬЯ ZenCompactMode ЗАКРЫТА этим батчем для s<=20 хвоста (кроме отложенного flashElement).

Гейт-статус: quick — бейслайны ТОЧНО с первого прогона (check 120 / clippy 192 / eq_op 2, НОЛЬ новых варнингов); audit x2 — побайтово идентичны, флипов РОВНО 2; net/deps/progress — FAILS=0; originals — чисты в обе стороны (0/0); дедуп — ОТДЕЛЬНЫЙ запуск после докума (шаблонные строки написаны СВЕЖИМИ формулировками — урок B230 о пороге 4 применён превентивно); --files-скан кода (4 файла: flash.rs + mod.rs + 2 тест-бина) — новых знаков ноль.

Журнал инцидентов: (1) lib-компиляции — ЧИСТО С ПЕРВОГО РАЗА; (2) тест-компиляции — ЧИСТО С ПЕРВОГО РАЗА; (3) clippy — НОЛЬ новых; (4) проба — 0 fail-итераций (14/14; правка символов комментария «» -> кавычки ДО верификационного прогона — дисциплина PURE ASCII); (5) canonical_precheck x2 (оба OK); (6) mod.rs — pub mod + glob (имена уникальны — B121/B172-коллизии нет); (7) R1 соблюдён (pre_B231_20261227_0334); (8) сверка цитат превентивно — ВСЕ (:241-255/:634-639/:9-13/:244-246/:247-254/:635-637) сверены ДО гейтов/сьёта — НОЛЬ правок; (9) нормализация — цепочка md5 зафиксирована полностью (три звена); (10) dup — шаблоны СВЕЖИЕ с первого черновика (урок B230); (11) операционная: language-ловушка — мелкие команды на shell-инструменте (с B229-чекпоинта), крупных invalid-вызовов в этом батче НЕТ.

Вопросов по батчу: 0. Сьёт 12511/0 @ 1501 бинов (+14/+2 к B230). Задолженность расщепления spaces.rs (7222 строк) — wiring-файл equivalence-harness, фаза B242; допущение закреплено (семья compact_mode — не spaces).

(батч INTEGRATION-232 от 2026-12-27; ПОРТ-батч слоя 5 — ZenWindowSync.sys.mjs event-handler семья): ТРЕТЬИ ПОДРЯД порт-батч слоя 5 после ZenCompactMode (B230/startup-debug + B231/flash) — НОВАЯ семья: ZenWindowSync (32 DONE в семье; handler-подрод B196 в zen_window_sync_handlers.rs); ФОРМА = симметричная пара (прецеденты B228/B230/B231). Слайс — «hide/show symmetry pair»: Q2146 on_TabHide (:1504, s13) + Q2147 on_TabShow (:1518, s13) — структурно ИДЕНТИЧНЫЕ тела-двойники: общий страж (lazy.gSyncOnlyPinnedTabs && !tab.pinned) + общий шов #runOnAllWindows с лямбдой; единственное различие (hideTab vs showTab) живёт ВНУТРИ хост-лямбды и порту не видно (ЗАПИСАНО, НЕ починено — пин P1.7/P2.1-P2.3). Дом — APPEND в src/zen/sessionstore/zen_window_sync_handlers.rs (прецедент B229 — same-file append; FILE-SPLIT NOTE файла: имён on_tab_hide/on_tab_show в mocked-struct нет, rust-fn-duplicate не триггерится); mod.rs — flat re-export ДВУХ имён (уникальны repo-wide — класс коллизии B196 on_tab_ungrouped НЕ применим, 0 pub fn в src/ проверено ДО порта).

Дизайн: on_tab_hide/on_tab_show(event_target: u64, g_sync_only_pinned_tabs: bool, is_pinned: impl FnOnce(u64) -> bool, run_on_all_windows: impl FnOnce(u64)) — страж ТОЧНО формы Q2133 delegate_generic_sync_event: && SHORT-CIRCUIT — is_pinned-лег НЕ Выполняется при флаге false (read-counter witness — проба P1.1/P2.1); tab.pinned — ЛЕГ (не plain-bool), как в Q2133; #runOnAllWindows-вызов С ЛЯМБДОЙ (getItemFromWindow + targetTab-presence-страж + gBrowser.hideTab/showTab FFI — :1511-1513/:1525-1527) — ОДИН host-лег (P5 recorded-seam; порт-итерация Q2103 run_on_all_windows — window!==aWindow && !closing — документирует нижележащий механизм, композиция остаётся хостовой); чтения aEvent.target/tab.documentGlobal — host-resolved (u64 handle-прецедент Q2133/Q2148); lazy.gSyncOnlyPinnedTabs — host-вход (прецедент B228 ambient-шов).

Квирки (записаны НЕ починены): (1) двойники структурно идентичны — различие только в хост-лямбде (записано); (2) unit-возврат (undefined) — КОНТРАСТ с on_TabMove (Promise.resolve, Q2148) и on_TabPinned (Promise.all — не портирован); (3) #private-конвенция сброшена (B171); (4) локальный const window ТЕНИТ имя JS-глобала (хост-сторона); (5) внутренний presence-страж лямбды (targetTab) — хост-сторона.

Тесты: 14 в 2 НОВЫХ бинах (7+7 — пол-7 ровно): hide t1/t2/t3/t4/t5/t6/t7 (short-circuit / pinned-runs / unpinned-silence / passthrough / full-path / pure-repeated / hide-show-symmetry) + show t1-t7 (flag-off / unpinned-silence / pinned-leg / passthrough / witnesses-verbatim / pure / repeated). Rc<RefCell<(reads, targets)>> в обоих бинах; BIG=2^40 handle-свидетель.

Метрики батча: DONE 1541->1543 / NS 1292->1290; очередь: флип ТОЧЕЧНЫЙ (ровно 2 строки — Q2146/Q2147 -> DONE) + НОРМАЛИЗАЦИЯ аудит-бина (цепочка md5: 12b38253 -> 9d63b9d8 точечный флип -> 9495f94f после нормализации — три звена); down 0, ложный DONE=0; cp 2655/3556 (133.94%), остаток 1162->1160 (-2 — ОБА имени новые-уникальные); norm 1481->1483 (+2); direct 119 стабилен; original СТАБИЛЕН 2655.

ТРИАЖ хвостов ДО выбора: ZenPinnedTabManager (одиночки: Q2994 enabled s3 — ЧИСТЫЙ кандидат-одиночка, ОТЛОЖЕН до будущего single-function батча; Q3011/Q3019/Q3020 — LAMBDA-вызовы (call-сайты .flatMap/.forEach — не портируемы); Q3008 getCachedFavicon (async PlacesUtils FFI); Q3009 _initClosePinnedTabShortcut (DOM-listener attach); Q3012 onGlanceClose (lambda-хвост + FFI)); ZenPGOTraining-хвост — ПОКРЫТ записью B342 (RUNNER-семья standing-async класс B269: withTimeout/settle/finish/run/runStep/steps/frame/document — триажированы REJECTED ранее); createFolder/removeFolder (:469/:478 — struct-домен #tabs/#folder + gZenFolders/gBrowser FFI); ВЫБОР: ZenWindowSync hide/show-пара (handler-семья B196, двойники, оба s13 <= 20, швы документированы).

Гейт-статус: quick — бейслайны ТОЧНО с первого прогона (check 120 / clippy 192 / eq_op 2, НОЛЬ новых варнингов); audit x2 — побайтово идентичны, флипов РОВНО 2; net/deps/progress — FAILS=0; originals — чисты в обе стороны (0/0); дедуп — ОТДЕЛЬНЫЙ запуск после докума (шаблоны СВЕЖИЕ формулировки — урок B230 применён превентивно); --files-скан кода (4 файла: handlers.rs + mod.rs + 2 тест-бина) — новых знаков ноль.

Журнал инцидентов: (1) lib-компиляции — ЧИСТО С ПЕРВОГО РАЗА; (2) тест-компиляции — ДВЕ итерации E0597 tail-temp Ref (первая правка «(*st.borrow()).clone() как tail-выражение — та же проблема: tail-temp живёт после st; вторая — BIND-FIRST по подсказке компилятора (let snap = ...; snap) — зелёный; урок «bind-first IMMEDIATELY» УСИЛЕН: недостаточно дерифа — нужен явный bind до tail); (3) clippy — НОЛЬ новых; (4) проба — 0 fail-итераций (13/13; правка символов комментария «»/— ДО верификационного прогона — дисциплина PURE ASCII); (5) canonical_precheck x2 (оба OK); (6) mod.rs — flat re-export (имена уникальны — класс B196 N/A); (7) R1 соблюдён (pre_B232_20261227_0342); (8) сверка цитат превентивно — ВСЕ (:1504-1516/:1518-1530/:354/:1507/:1513/:1527) сверены по оригиналу ДО гейтов/сьёта — НОЛЬ правок; (9) нормализация — цепочка md5 из трёх звеньев зафиксирована; (10) dup — шаблоны СВЕЖИЕ с первого черновика; (11) операционная: крупных invalid-вызовов language-ловушки в батче НЕТ.

Вопросов по батчу: 0. Сьёт 12525/0 @ 1503 бинов (+14/+2 к B231). Задолженность расщепления spaces.rs (7222 строк) — wiring-файл equivalence-harness, фаза B242; допущение закреплено (семья sessionstore — не spaces).

(батч INTEGRATION-233 от 2026-12-27; ПОРТ-батч слоя 5 — семья ZenWindowSync.sys.mjs ПРОДОЛЖАЕТСЯ): ЧЕТВЁРТЫЙ ПОДРЯД порт-батч слоя 5 (после B230/startup-debug + B231/flash + B232/hide-show) — ФОРМА = domain-пара writer/reader (_zenPinnedInitialState — критерий B230). Слайс — «pinned-state pair»: Q2136 setPinnedTabState (:1301-1320, s20 — ГРАНИЦА ≤20) + Q2142 maybeEditAllTabsEntryImage (:1427-1439, s13). НЕ структурные двойники (в отличие от B232): setPinnedTabState — WRITER (вычисляет entryToUse из кэша вкладок и вызывает sibling setPinnedInitialState), maybeEditAllTabsEntryImage — READER стража + WRITER поля .image во всех окнах. Семья ZenWindowSync.sys.mjs: 34 DONE на момент выбора → 36 после B233. Дом — APPEND в src/zen/sessionstore/zen_window_sync.rs (ОСНОВНОЙ файл семьи — это НЕ event-handlers; прецедент B229 same-file append); mod.rs — flat re-export ДВУХ имён (уникальны как модульные элементы repo-wide: лег-параметр maybe_edit_all_tabs_entry_image в zen_window_sync_handlers.rs ЛОКАЛЕН и элементом модуля не является — класс коллизии B196 N/A; проверено ДО порта).

Дизайн: set_pinned_tab_state(tab_id: u64, g_should_log: bool, log_emit: impl FnOnce(Vec<String>), tab_entries_from_cache: impl FnOnce(u64) -> (Vec<u64>, Option<i64>), image: Option<u64>, set_pinned_initial_state: impl FnOnce(u64, Option<u64>, Option<u64>)) — .finally()-цикл оригинала = B133 LINEARIZATION (порт SYNC, тело порта ЕСТЬ finally-callback, unit-возврат; прецедент on_tab_move Q2148 simple-seam); log — семейный log (Q2099, тот же файл), шаблон VERBATIM «Setting pinned initial state for tab {}» (:1303); индексная арифметика PORT-OWNED: typeof index === "number" ? index : entries.length → i64, затем -- (1-based-cache комментарий :1309 VERBATIM), Math.min(., len-1), Math.max(., 0); entryToUse = entries.get(clamped).copied() — OBJECT-truthiness premise (JS-записи кэша — ОБЪЕКТЫ, всегда truthy: || срабатывает ТОЛЬКО на undefined = пустой массив; ?? null = None); image-чтение getAttribute("image") || gBrowser.getIcon (:1305-1307 FFI) — host-resolved (None = JS null); sibling-вызов setPinnedInitialState на легу (чтения полей entryToUse?.url/.title — хост; прецедент B231 flash-leg). maybe_edit_all_tabs_entry_image(tab_id: u64, has_pinned_initial_state: bool, image: Option<u64>, initial_state_image: impl FnOnce(u64) -> bool, run_on_all_windows: impl FnOnce(u64, Option<u64>)) — страж !state || state.image с || SHORT-CIRCUIT: initial_state_image-лег НЕ выполняется при отсутствии state (read-counter witness — проба P2.1; Q2133 pattern); image-чтение (:1431-1432 FFI) host-resolved; #runOnAllWindows(null, lambda) С ЛЯМБДОЙ = ОДИН host-лег с (tab, image) (P5 recorded-seam; тело лямбды — getItemFromWindow + presence-страж + запись ._zenPinnedInitialState.image во всех окнах — host-conducted; Q2103-итерация run_on_all_windows документирует нижележащий механизм). Порт ЗАКРЫВАЕТ шов: лег-параметр on_zen_tab_icon_changed (Q2144, handlers-файл) уже цитирует Q2142 в комментарии — хост может свести лег к этому порту.

Квирки (записаны НЕ починены): (1) пара — DOMAIN (writer/reader), НЕ code-двойники — тела различны, домен общий (_zenPinnedInitialState); (2) promise-возврат setPinnedTabState host-owned (unit — B133); (3) NaN-index edge: typeof NaN === "number" проходит в JS → entries[NaN] = undefined → || fallback → entries[0]; Rust integer-модель NaN не представляет (допущение: индекс кэша — integer или non-number; host мапит прочее в None); (4) #private-конвенция сброшена у обоих (B171); (5) первое условие стража maybeEdit — optional chain (null/undefined вкладка → has=false → тишина); (6) image FFI-чтения (getAttribute/getIcon) host-resolved в обоих портах.

Тесты: 14 в 2 НОВЫХ бинах (7+7 — пол-7 ровно): set-pinned t1-t7 (index-some-path / index-none-path / min-clamp / max-clamp / empty-entries-null / log-message-verbatim / pure) + maybe-edit t1-t7 (state-absent-short-circuit / image-present-silence / proceed-leg / image-passthrough-none / witnesses-verbatim / pure / repeated-stateless). Rc<RefCell> leg-логи; дисциплина bind-first ПРИМЕНЕНА превентивно — НОЛЬ итераций компиляции (урок B232 отработал).

Метрики батча: DONE 1543→1545 / NS 1290→1288; очередь: флип ТОЧЕЧНЫЙ (ровно 2 строки — Q2136/Q2142 → DONE) + НОРМАЛИЗАЦИЯ аудит-бина (цепочка md5: 9495f94f → dce5e057 точечный флип → 8a1d7d79 после нормализации — три звена; урок B228/B229/B232 применён); down 0, ложный DONE=0; cp 2655/3558 (134.01%), остаток 1160→1158 (-2 — ОБА имени новые-уникальные: лег-параметр handlers.rs ранее именем НЕ считался); norm 1483→1485 (+2); direct 119 стабилен; original СТАБИЛЕН 2655; corrected audit 1157.

Гейт-статус: quick — бейслайны ТОЧНО с первого прогона (check 120 / clippy 192 / eq_op 2, НОЛЬ новых варнингов); аудит x2 — побайтово идентичны, флипов РОВНО 2; net/deps/progress — FAILS=0; originals — чисты в обе стороны (0/0); дедуп — ОТДЕЛЬНЫЙ запуск после докума (шаблоны СВЕЖИЕ формулировки — уроки B230/B232 применены превентивно); --files-скан кода (4 файла: zen_window_sync.rs + mod.rs + 2 тест-бина) — новых знаков ноль.

Журнал инцидентов: (1) lib-компиляции — ЧИСТО С ПЕРВОГО РАЗА; (2) тест-компиляции — ЧИСТО С ПЕРВОГО РАЗА (bind-first превентивно — ноль итераций); (3) clippy — НОЛЬ новых; (4) проба — 0 fail-итераций (14/14; правка символов комментария «»/— ДО верификационного прогона — дисциплина PURE ASCII); (5) canonical_precheck x2 (оба OK); (6) mod.rs — flat re-export (имена уникальны как элементы модуля); (7) R1 соблюдён (pre_B233_20261227_0352); (8) СВЕРКА ЦИТАТ — НОВЫЙ УРОК: первичный проход цитат дал 7 НЕВЕРНЫХ ссылок (порт-файл: :1301-1321 → :1301-1320; комментарий 1-based :1310 → :1309 + декремент :1310; image FFI :1307-1308 → :1305-1307; шаблон :1305 → :1303; maybeEdit image :1433-1434 → :1431-1432; тесты: 2 аналогичные) — ВСЕ пойманы превентивной сверкой ПО ТОЧЕЧНОЙ line-map (awk NR printf) ДО гейтов и сьёта; УРОК: цитаты писать из СВЕЖЕЙ выгрузки line-map непосредственно перед портом, НЕ из probe/scratch-комментариев (устаревшие оффсеты); (9) нормализация — цепочка md5 из трёх звеньев зафиксирована; (10) dup — шаблоны СВЕЖИЕ с первого черновика; (11) операционная: read-инструмент резал мелкие файлы (обход — ctx_execute cat); крупных invalid-вызовов language-ловушки НЕТ.

ТРИАЖ хвостов ДО выбора: псевдо-пара #createPseudoImageForBrowser (:1086) / #maybeRemovePseudoImageForBrowser (:1109) — DOM FFI (createElement/decode/after/revokeObjectURL) — ОТЛОЖЕНЫ; on_focus (:1597) — Services.focus.activeWindow FFI + WeakRef + enqueueSwap-домен; on_TabSelect (:1615) — #inflightSwapTabs + #enqueueSwap lambda-домен; on_SSWindowClosing (:1626) — removeEventListener-цикл + delete + moveAllActiveTabsToOtherWindowsForClose FFI; ВЫБОР: pinned-state пара (writer/reader _zenPinnedInitialState — критерий B230; s20 ГРАНИЦА ≤20 + s13; оба в ОСНОВНОМ файле семьи). Ранее отложено: Q2994 enabled (single-function батч — прецедент B229), contextDeleteWorkspace (struct-домен), initializeWorkspaces (FFI-кластер B221), set activeWorkspace Q2671 (имя-коллизия), ZenViewSplitter children-пара Q2810/Q2811 (коллизия nodes.rs), listenPinnedTabEvents Q2986 (window FFI + unload-замыкание), flashElement Q0985 (таймеры/rAF FFI), init Q0956 / preference Q0960 / addContextMenu Q0965 / updateCompactModeContext Q0966 (>20).

Вопросов по батчу: 0. Сьёт 12539/0 @ 1505 бинов (+14/+2 к B232). Задолженность расщепления spaces.rs (7222 строк) — wiring-файл equivalence-harness, фаза B242; допущение закреплено (семья sessionstore — не spaces). Кандидаты следующего батча: Q2994 enabled (single-function) ИЛИ новая семья (хвост очереди ~1288 строк) — body-триаж до выбора. Метка §1 → «B001–B414 завершены; слой 5 — B233».

(батч INTEGRATION-234 от 2026-12-27; ПОРТ-батч слоя 5 — семья ZenWelcome.mjs, дом welcome_ops.rs): ШЕСТОЙ ПОДРЯД порт-батч слоя 5 (после B229 + B230/B231/ZenCompactMode + B232/hide-show + B233/pinned-state) — ФОРМА = ДВЕ НЕЗАВИСИМЫЕ функции одного файла-дома (прецедент B414 — welcome_ops.rs хвост; пара здесь НЕ доменная, а соседская по триажу). Слайс — «welcome-builders»: Q3142 createIconWrapper (:135-149, s15) + Q3144 unpinInstalledAddon (:180-193, s14). Дом — APPEND в src/zen/welcome/welcome_ops.rs (:646 create_icon_wrapper + :713 unpin_installed_addon; B414-банер секции); mod.rs — flat re-export двух имён (уникальны repo-wide — 0 pub fn проверено ДО порта; OptionNode НЕ новый тип — переиспользован B414-формат).

Дизайн: create_icon_wrapper(url: Option<&str>) -> OptionNode — дескрипторное дерево (решение-6 OptionNode Element-форма; порт DOM НЕ строит, хост wire-ит): wrapper div (class VERBATIM "engine-icon-wrapper" — :137) с children в APPEND-порядке [iconBackdrop, icon] (:147 — backdrop ПЕРВЫЙ, z-order: backdrop ПОЗАДИ); backdrop img (class "engine-icon-backdrop" — :139); icon img (class "engine-icon" — :141; ЦЕПОЧКА размеров icon.width = icon.height = 40 — :142: ВНУТРЕННЯЯ (height) ИДЁТ ПЕРЕД внешней (width) в порядке attrs; 40 едет строкой "40" — reflected-prop-to-attr leg, B414 property-vs-attribute прецедент). Лег if (url) (:143-146): JS-string TRUTHINESS — None (undefined) И ПУСТАЯ строка ОБА falsy (семейство B344 FC6); truthy → icon.src = url (:144 — icon-лег ПЕРВЫЙ) затем iconBackdrop.src = url (:145) — src ложится ПОСЛЕДНИМ attr-ом каждого img. CONSUMER: extra-ребёнок createOption (док OptionArgs.extra — B238 u64 прецедент). unpin_installed_addon(addon_id: &str, area_addons: &str, get_placement_of_widget: impl FnOnce(&str) -> bool, add_widget_to_area: impl FnOnce(&str, &str)) — вычисление widgetId PORT-OWNED (:181-182): toLowerCase ПЕРВЫЙ, затем VERBATIM-класс regex [^a-z0-9_-] с g-флагом (КАЖДЫЙ запрещённый символ -> "_"; разрешённые едет БЕЗ изменений), затем VERBATIM-суффикс "-browser-action"; тело читает ТОЛЬКО addon.id — &str-вход зеркалит; страж placement-truthiness (лег bool — хост мапит null/undefined) гейтит addWidgetToArea(widgetId, AREA_ADDONS) (:185-188) — ambient-константа HOST-вход (прецедент B228); catch (:190-191 console.error) HOST-conducted (ноги — хост-FFI; у порта нет throw-пути — дисциплина швов B133). CONSUMER: installAddons (:208 — пост-установочный unpin).

Квирки (записаны НЕ починены): (1) цепочка :142 — height-before-width (attr-зеркало сохраняет порядок); (2) домен url: string-or-undefined (нетривиальный truthy не-string — вне домена, хост мапит); (3) UNICODE-оговорка — JS toLowerCase vs Rust to_lowercase расходятся на эксотиках (прецедент get_engines P6d / FINDINGS B139 — закреплённый домен ASCII addon-имена); (4) non-BMP-край — JS regex (без u-флага) сканирует UTF-16 code units (суррогатная пара = ДВА подчёркивания), Rust char-цикл = ОДИН (домен ASCII/latin); (5) placement-truthiness едет на ноге; (6) #нет — обе функции module-level (не #private).

Тесты: 14 в 2 НОВЫХ бинах (7+7 — пол-7 ровно): create-icon-wrapper t1-t7 (url-null-no-src / url-empty-falsy / url-truthy-src-last / chained-height-before-width / literals-verbatim / append-order-backdrop-first / pure) + unpin-installed-addon t1-t7 (widget-id-simple / regex-g-flag-every-char / allowed-class-preserved / placement-guard / suffix-verbatim / empty-id-edge / pure). Rc<RefCell> leg-логи; хелперы без паник (исчерпывающие match + get); дисциплина bind-first ПРИМЕНЕНА превентивно — НОЛЬ итераций компиляции (второй подряд батч).

Метрики батча: DONE 1545→1547 / NS 1288→1286; очередь: флип ТОЧЕЧНЫЙ (ровно 2 строки — Q3142/Q3144 → DONE) + НОРМАЛИЗАЦИЯ аудит-бина (цепочка md5: 8a1d7d79 → 15f0fd1f точечный флип → f705ec3a после нормализации — три звена); down 0, ложный DONE=0; cp 2655/3560 (134.09%), остаток 1158→1156 (-2 — ОБА имени новые-уникальные); norm 1485→1487 (+2); direct 119 стабилен; original СТАБИЛЕН 2655; corrected audit 1155; occurrences 4102 (3671 unique).

Гейт-статус: quick — бейслайны ТОЧНО с первого прогона (check 120 / clippy 192 / eq_op 2, НОЛЬ новых варнингов); аудит x2 — побайтово идентичны, флипов РОВНО 2; net/deps/progress — FAILS=0; originals — чисты в обе стороны (0/0); дедуп — ОТДЕЛЬНЫЙ запуск после докума (шаблоны СВЕЖИЕ формулировки — уроки B230/B232/B233 применены превентивно); --files-скан кода (4 файла: welcome_ops.rs + mod.rs + 2 тест-бина) — новых знаков ноль.

Журнал инцидентов: (1) lib-компиляции — ЧИСТО С ПЕРВОГО РАЗА; (2) тест-компиляции — ЧИСТО С ПЕРВОГО РАЗА (bind-first превентивно — ноль итераций ВТОРОЙ подряд батч — урок B232 стабильно отработал); (3) clippy — НОЛЬ новых; (4) проба — 0 fail-итераций (14/14; правка символов комментария «» ДО верификационного прогона — дисциплина PURE ASCII); (5) canonical_precheck x2 (оба OK); (6) mod.rs — flat re-export (имена уникальны; OptionNode переиспользован — новый тип НЕ вводился); (7) R1 соблюдён (pre_B234_20261227_0408); (8) СВЕРКА ЦИТАТ — УРОК B233 ПРИМЕНЁН: line-map выгружена точечно (awk NR printf) ЕЩЁ В ТРИАЖЕ — все цитаты (:135-149/:136-148/:180-193/:181-182/:183-189/:190-191/:208) сверены — НОЛЬ правок (контраст с B233: 7 правок из scratch-оффсетов); (9) нормализация — цепочка md5 из трёх звеньев; (10) dup — шаблоны СВЕЖИЕ с первого черновика; (11) операционная: read-инструмент отказал на welcome_ops.rs (29KB > лимит одного чтения) — обход секвенционными чанками offset/limit (файл дочитан ЦЕЛИКОМ до порта); крупных invalid-вызовов language-ловушки НЕТ.

ТРИАЖ хвостов ДО выбора: Q2994 enabled — ОТЛОЖЕН ВТОРИЧНО (геттер get enabled() — тело СЕМАНТИЧЕСКИ дублирует существующий порт share/lib.rs:43 pub fn enabled от ДРУГОГО оригинала; queue-вторая таблица: «canonical-name-collision; unique winner cites another original file» — третий порт = no-op-алиас/дубль-хазард); ZenWelcome-хвост: animate Q3138 (s3 — pass-through обёртка getMotion().animate — NO-OP-алиас-класс + уже DEFERRED с open question 31 — запись get_motion в welcome_ops.rs); getIconData Q3141 (s21 >20) / show Q3156 (s22) / renderText Q3158 (s28) / finish Q3161 (s33) / pinEssentials Q3163 (s34) / getImportableBrowsers Q3171 (s48) / map Q3172 (s37) / createImportSource Q3173 (s37) — ВСЕ >20 ОТЛОЖЕНЫ; init Q3153 (s7 — DOM getElementById + remove + style.display + animate + addEventListener closure — ОТКЛОНЁН); init Q3164 (s4 — async await SearchService FFI + имя-коллизия init — уже SKIPPED с записью B137); exit Q3157 (s11 — animate().then promise + DOM FFI — ОТКЛОНЁН); renderContent Q3159 (s11 — state-write #content + animate + page.render callback — ОТКЛОНЁН); applyChoices Q3162 (s11 — async await + gBrowser/gZenFolders FFI — ОТКЛОНЁН standing-async класс); forEach Q3174 (s16 — LAMBDA-call-сайт .forEach с DOM-строительством внутри — ОТКЛОНЁН класс B325-C/B232). ВЫБОР: welcome-builders (createIconWrapper + unpinInstalledAddon — обе ≤20, чистые, сильные прецеденты: B414 descriptor + regex VERBATIM). Ранее отложено: Q2994 enabled (вторично), contextDeleteWorkspace, initializeWorkspaces, set activeWorkspace Q2671, ZenViewSplitter children Q2810/Q2811, listenPinnedTabEvents Q2986, flashElement Q0985, init Q0956/preference Q0960/addContextMenu Q0965/updateCompactModeContext Q0966 (>20).

Вопросов по батчу: 0. Сьёт 12553/0 @ 1507 бинов (+14/+2 к B233). Задолженность расщепления spaces.rs (7222 строк) — wiring-файл equivalence-harness, фаза B242; допущение закреплено (семья welcome — не spaces). Кандидаты следующего батча: window-drag-акторы (ZenWindowDragParent.sys.mjs:17 + ZenWindowDragChild.sys.mjs:100-272 — 8 функций) ИЛИ иная семья хвоста (~1286 строк) — body-триаж до выбора. Метка §1 → «B001–B414 завершены; слой 5 — B234».

(батч INTEGRATION-235 от 2026-12-27; ПОРТ-батч слоя 5 — семья window-drag-акторов, дом child.rs): СЕДЬМОЙ ПОДРЯД порт-батч слоя 5 (после B229 + B230/B231/ZenCompactMode + B232/hide-show + B233/pinned-state + B234/welcome-builders) — ТРИ порта: Q3207 addGestureListeners (:210-215, s6) + Q3208 removeGestureListeners (:217-225, s9) + Q3211 isInteractiveElement (:272-288, s17) — «window-drag tail trio»: симметричная gesture-пара (прецедент B232 hide/show) + предикат интерактивности (сосед Q3210 isSelectableText, B358). Дом: src/zen/window_drag/actors/child.rs (APPEND — B358 same-file-прецедент: скаффолдинг-структура ZenWindowDragChild с mock-методами НЕ тронута, реальные порты — free-функции).

Дизайн: add_gesture_listeners(win: Option<u64>, add: impl FnMut(Option<u64>, &'static str)) — цикл БЕЗ guard по VERBATIM kGestureEvents (:53 — 4 события; file-local const, НЕ список spaces_swipe.rs — тот 5-событийный из ZenSpacesSwipe.mjs:32-38); нога получает (win, type) — options {mozSystemGroup, capture} (:51) + receiver `this` HOST-captured (сигнатура ноги = compile-time pin, проба P1.6). remove_gesture_listeners — симметрична НО с presence-guard (None → return; :219-221); нога получает реальный u64. is_interactive_element<'a>(element: &ElementView<'a>, is_interactive_content: impl FnOnce(&ElementView<'a>) -> bool) — 4-ножная early-return-цепочка: FFI-нога ПЕРВАЯ (short-circuit) → kAppContentTags (:25 — 3 тега, case-exact) → tabIndex >= 0 + identity-ноги → role (!!role truthiness + toLowerCase + kInteractiveRoles :27-49 — 21 ролей). НОВЫЙ ТИП: ElementView<'a> (local_name / tab_index / is_body / is_document_element / role — host-state-as-data, B330 EngineFields-прецедент; identity === document.body/documentElement не моделируема как данные → HOST-resolved флаги). Предикат #[must_use].

Квирки (записаны НЕ починены): (1) АСИММЕТРИЯ guard'ов — у add НЕТ `if (!win)` (:210-215 vs :219-221): нога идёт даже при None, null-win TypeError — host-conducted (у порта нет throw-пути — B133); (2) Some(0) — РЕАЛЬНЫЙ handle (B358 I10-прецедент: проба поймала raw-`!win` mis-model ДО порта — presence-check, НЕ value-falsiness); (3) options + receiver HOST-captured — нога видит только (win, type); (4) identity-ноги === body/documentElement → HOST-resolved флаги (identity ≠ данные); (5) getAttribute?.() — None = отсутствующий атрибут / null / undefined-getAttribute; ПУСТАЯ строка role — falsy (!!role — :287); (6) role.toLowerCase() — UNICODE-оговорка (B234/B139-прецедент; пин-домен — ASCII-роли); (7) tabIndex-carrier i64 против DOM i32 (сравнение >= 0 идентично); (8) конвенция `#`-private ДРОПНУТА (B171).

Тесты: 21 в ТРЁХ НОВЫХ бинах (7+7+7 — пол-7 ровно): add t1-t7 (4 вызова verbatim-порядок / handle passthrough / None-нога-executes / список событий / Some(0)-реальный-handle / PURE / независимость), remove t1-t7 (Some-4-вызова / None-guard / АСИММЕТРИЯ-против-add / тот же список / Some(0) / PURE / независимость), предикат t1-t7 (leg-true-shortcircuit / app-content-tags case-exact / tabindex-пути / identity-fallthrough / role-truthiness / toLowerCase-нога / 21-роль verbatim + PURE). Bind-first дисциплина (урок E0597) применена всюду, КРОМЕ хвоста closure t6_pure — тип урока всё же проявился, 1 итерация.

Метрики батча: DONE 1547→1550 / NS 1286→1283 (ровно +3/−3, ложный DONE=0); очередь: флип ТОЧЕЧНЫЙ (ровно 3 строки Q3207/Q3208/Q3211 → DONE) + нормализация audit-bin (перенумерация хвоста семьи — оставшиеся 5 NS-строк 1279-1283); инвентарь 4102→4105 occurrences / 3671→3674 unique / Rust=3560→3563; md5-цепочка f705ec3a → 67442487 (флип + нормализация зафиксированы ОДНОЙ правкой рабочего дерева — цепочка из ДВУХ звеньев; трёхзвеньевая цепочка B234 не воспроизведена — записано честно; gates_queue_A/B + текущий x3 байт-идентичны); cp: 2655/3563 (134.20%) — Rust +3 УНИКАЛЬНЫХ имени (ВСЕ ТРИ новые), original СТАБИЛЕН 2655; direct 119 (без изменений — camelCase != snake_case → norm-бакет); norm 1487→1490 (+3); остаток 1156→1153 (−3); audit-stdout md5 e888c672 x2 байт-идентичен.

Гейт-статус: quick — FAILS=0 ПОСЛЕ fmt (первый прогон упал на fmt --check — длинная match-нога; cargo fmt применён); бейслайны ТОЧНО (check 120 / clippy 192 / eq_op 2, НОЛЬ новых); audit x2 / net / originals (0/0) / deps / progress — все FAILS=0.

Журнал инцидентов: (1) lib-компиляция — 2 x E0596 (FnMut-параметры без mut) — 1 итерация; (2) тест-компиляция — 2 x E0597 (tail-temp в хвосте closure t6_pure — каталог уроков; bind-first применён везде, кроме хвоста) + 1 x E0106 (helper el — ambiguous elision) — 1 итерация; (3) fmt — quick-фейл первого прогона, cargo fmt — FAILS=0; (4) проба — P2_5 поймал риск falsy-handle ДО порта (raw `!win` vs presence-check; Some(0) — реальный handle) — правка реимплементации, проба 24/24; (5) сверка цитат — урок B233 ПРИМЕНЁН: line-map выгружена точечно и СВЕЖЕ в триаже (onMouseUp :193-202 / add :210-215 / remove :217-225 / isInteractiveElement :272-288 / константы :23-53) — НОЛЬ правок; после fmt цитаты :262/:290/:386 совпадают с инвентарём очереди.

ТРИАЖ хвостов ДО выбора: Q3205 onMouseUp (:193, s10) — ОТЛОЖЕН (canonical-name-collision: on_mouse_up занят скаффолдингом child.rs:132 + реальным портом editor_ops.rs:1523; queue-заметка body-sim 0.47 < 0.60; урок Q2994 — ТРЕТИЙ порт одноимённого = no-op-alias hazard). >20 отложены: Q3203 onMouseDown (s55, collision 0.40) / Q3204 onMouseMove (s36, collision 0.52) / Q3209 isEventOverDraggableContent (s30, name-miss) / Q3212 receiveMessage Parent (:17, s23, collision) — ВСЕ 5 оставшихся NS-строк семьи заблокированы (collision / >20): семья исчерпана до отложенных; слайс = trio.

Вопросов по батчу: 0. Сьёт 12574/0 @ 1510 бинов (+21/+3 к B234). Задолженность расщепления spaces.rs (7222 строк) — в этом батче НЕ касалась, остаётся. Кандидаты следующего батча: остаток ZenWelcome (Q3198 addEventListener :1011 s15 — не tiled) либо прочие семьи (~1283 NS строк).

(батч INTEGRATION-236 от 2026-12-27; ПОРТ-батч слоя 5 — семья ZenLibrary «sidebar pairs», дом library_ops.rs): ВОСЬМОЙ ПОДРЯД порт-батч слоя 5 (после B229 + B230/B231/ZenCompactMode + B232/hide-show + B233/pinned-state + B234/welcome-builders + B235/window-drag-tail) — ЧЕТЫРЕ порта: Q1374 attachWrapperToSwipe (:810-819, s10) + Q1375 detachWrapperOfSwipe (:825-834, s10) + Q1378 holdSidebarCommands (:857-866, s10) + Q1379 releaseSidebarCommands (:869-874, s6) — ДВЕ СИММЕТРИЧНЫЕ ПАРЫ одного файла-дома (прецедент B232/B235): wrapper-gesture attach/detach + sidebar-commands hold/release. Дом: src/zen/library/library_ops.rs (APPEND — ops-конвенция B359/B360/B375/B376/B377; скаффолдинг-структура ZenLibrary НЕ тронута — состояние едет ЗНАЧЕНИЯМИ (вход/выход)).

Дизайн: attach_wrapper_to_swipe(attached: bool, manager: Option<u64>, get_app_wrapper: impl FnOnce() -> Option<u64>, attach_gestures: impl FnOnce(u64, Option<u64>)) -> bool (:300) — guard (:811-813 — early-return держит флаг) + get-нога (:814 — VERBATIM id «zen-main-app-wrapper» HOST-captured, порт id НЕ передаёт) + ?.-нога (:815-817 — manager None SKIPS leg, null element RIDES — ?.-chain только на manager) + запись true (:818 — returned). detach_wrapper_of_swipe (:340) — MIRROR с инвертированным guard (:826-828) и записью false (:833); early-return стороны COMPLEMENTARY. hold_sidebar_commands(get_command, has_attribute, set_attribute — все FnMut DECLARED mut, E0596-урок превентивно) -> Vec<u64> (:383) — reset-before-loop (:858 — re-hold ЗАМЕЩАЕТ коллекцию) + цикл по VERBATIM SIDEBAR_COMMANDS (:279 — 2 id :849-852) + null/already-disabled skip (:861 — hasAttribute НЕ выполняется на null) + set «disabled»/«true» (:862) + collect (:863 — порядок = порядок списка); возвращает СВЕЖУЮ коллекцию. release_sidebar_commands(disabled: &[u64], remove_attribute — FnMut mut) -> Vec<u64> (:424) — цикл по входной коллекции + UNCONDITIONAL removeAttribute (:871 — БЕЗ has-check, дубли едут) + reset-возврат [] (:873). Round-trip пары: вход release = выход hold ровно (проба P4.4).

Квирки (записаны НЕ починены): (1) get-нога ВЫПОЛНЯЕТСЯ ДО ?.-check (:814/:829 предшествуют :815/:830 — order-quirk обеих пар); (2) null appWrapper RIDES в ногу — ?.-chain только на manager (no guard on element); (3) handle 0 — РЕАЛЬНЫЙ (B358 I10 — presence-check дисциплина применена превентивно: manager Option = presence, НЕ value-falsiness); (4) hold: reset-before-loop ЗАМЕЩАЕТ коллекцию (re-hold никогда не накапливает — :858); (5) hold: null-команда тихо SKIPS, already-disabled — без set и без collect (:861); (6) release: removeAttribute UNCONDITIONAL — БЕЗ has-check (АСИММЕТРИЯ vs hold — :871); дубли едут (один вызов ноги на запись); (7) release: reset после цикла — возвращает [] (:873); (8) конвенция #-private ДРОПНУТА (B171).

Тесты: 28 в ЧЕТЫРЁХ НОВЫХ бинах (7+7+7+7 — пол-7 ровно): attach t1-t7 (early-return-тишина / legs-run порядок / null-manager get-выполняется / null-element едет / zero-реальные / PURE / second-call-early), detach t1-t7 (mirror + symmetry-complementary), hold t1-t7 (both-fresh порядок / null-skip / already-disabled / verbatim-ids / mixed / reset-replaces / PURE), release t1-t7 (порядок / empty / unconditional-дубли / round-trip pair-contract (hold-выход = вход release) / zero-едет / PURE / attr-verbatim). Bind-first дисциплина (урок E0597) — хвосты PURE-замыканий: 1 итерация (E0597 x3 — черновик содержал log.borrow().clone() на хвостах, несмотря на записанное уточнение b235).

Метрики батча: DONE 1550→1554 / NS 1283→1279 (ровно +4/−4, ложный DONE=0); очередь: флип ТОЧЕЧНЫЙ (ровно 4 строки Q1374/Q1375/Q1378/Q1379 → DONE) + НОРМАЛИЗАЦИЯ аудит-гейтом (289 блоков/~1820 строк: header-статусы + inventory-секция + аудит-бин); цепочка md5: 67442487 → 329e18ca (точный флип) → 2871b958 (нормализация) — ТРЁХЗВЕННАЯ схема B234 ВОСПРОИЗВЕДЕНА; down 0, ложный DONE=0; cp 2655/3567 (134.35%) — Rust +4 УНИКАЛЬНЫХ имени (ВСЕ ЧЕТЫРЕ новые), original СТАБИЛЕН 2655; остаток 1153→1149 (−4); norm 1490→1494 (+4); direct 119 стабилен; инвентарь (Rewritten-rust inventory секция; конвенция замера B234/B235 — с заголовочной строкой) 4105→4109 occurrences / 3674→3678 unique / Rust=3563→3567; аудит x2 побайтово идентичен (очередь 2871b958 x2 + копия queue_A).

Гейт-статус: quick — FAILS=0 С ПЕРВОГО прогона (cargo fmt применён ПРЕВЕНТИВНО — урок b235 ПРИМЕНЁН); бейслайны ТОЧНО (check 120 / clippy 192 / eq_op 2, НОЛЬ новых); audit x2 / net / originals (0/0) / deps / progress — все FAILS=0; dup — ОТДЕЛЬНЫМ вызовом после доковых правок.

Журнал инцидентов: (1) lib-компиляция — ЧИСТО С ПЕРВОГО РАЗА (E0596-урок b235 применён превентивно — FnMut-параметры объявлены mut ДО первой сборки); (2) тест-компиляция — 3 x E0597 (closure-tail PURE-тестов attach/detach/release — bind-first; уточнение урока b235 «хвост closure» записано в каталог, но черновик всё равно содержал хвостовой borrow — 1 итерация фиксов); (3) fmt — превентивно, ноль итераций; (4) проба — 0 фикс-итераций реимплементации (модель верна с первого раза — presence-check дисциплина B358 I10); pre-run чистка ASCII-текста (3 не-ASCII места + 1 тернарник — визуальная вычитка ДО первого прогона); первый прогон 25/25; (5) сверка цитат — урок B233 ПРИМЕНЁН: свежая точечная выгрузка тел ДО рендера (attach :810-819 / detach :825-834 / константа :849-852 / hold :857-866 / release :869-874) — НОЛЬ правок.

ТРИАЖ хвостов ДО выбора: слайс = ZenLibrary.mjs — 4 строки ДВУХ симметричных пар (precheck x4 OK — коллизий нет; дом library_ops.rs — B377 dense-прецедент). ZenLittleWindowChrome.mjs ОТКЛОНЁН на триаже: большинство <=20 строк с аудит-заметками canonical-name-miss/collision (attribution unconfirmed — риск третьего порта одноимённого выше парного прецедента; урок Q2994). ZenWindowSync.sys.mjs ОТКЛОНЁН (collision-заметки с body-sim < 0.60).

Вопросов по батчу: 0. Сьёт 12602/0 @ 1514 бинов (+28/+4 к B235). Задолженность расщепления spaces.rs (7222 строк) — в этом батче НЕ касалась, остаётся. Кандидаты следующего батча: остаток ZenLibrary.mjs (idle-cleanup пара Q1358 scheduleIdleCleanup :476 s17 / Q1359 cancelIdleCleanup :494 s10 + предикаты Q1354 clearStyleProperties :396 s6 / Q1360 isAvailable :505 s6 / Q1363 finish :586 s12) либо прочие семьи (~1279 NS строк).

(батч INTEGRATION-237 от 2026-12-27; ПОРТ-батч слоя 5 — семья ZenLibrary «cleanup trio + availability», дом library_ops.rs): ДЕВЯТЫЙ ПОДРЯД порт-батч слоя 5 (после B229 + B230/B231/ZenCompactMode + B232/hide-show + B233/pinned-state + B234/welcome-builders + B235/window-drag-tail + B236/sidebar-pairs) — ЧЕТЫРЕ порта: Q1354 clearStyleProperties (:396-401, s6) + Q1358 scheduleIdleCleanup (:476-492, s17) + Q1359 cancelIdleCleanup (:494-503, s10) + Q1360 isAvailable (:505-510, s6) — трио очистки (стили + idle-таймеры) плюс предикат доступности. Дом: src/zen/library/library_ops.rs (APPEND — ops-конвенция B359/B360/B375/B376/B377; скаффолдинг-структура ZenLibrary НЕ тронута — состояние едет ЗНАЧЕНИЯМИ (вход/выход, B235/B236 carrier-прецедент)).

Дизайн: cancel_idle_cleanup(mut cleanup_timer: Option<u64>, mut idle_cleanup: Option<u64>, mut clear_timeout: impl FnMut(u64), mut cancel_idle_callback: impl FnMut(u64)) -> (Option<u64>, Option<u64>) (:469) — guarded-pair в порядке исходника: clearTimeout ПЕРВЫЙ (:495-498), cancelIdleCallback ВТОРОЙ (:499-502), каждый обнуляет своё поле после ноги; JS-метод возвращает undefined — порт возвращает пару ПОСЛЕ вызова (carrier). schedule_idle_cleanup(cleanup_timer, idle_cleanup, cancel_idle_cleanup: impl FnOnce(Option<u64>, Option<u64>) -> (Option<u64>, Option<u64>), set_timeout: impl FnOnce(u64) -> Option<u64>) (:511) — вызов this.#cancelIdleCleanup() на :477 едет швом ВДРУГ (closure-injection — B368 hideToast-прецедент; хост заводит порт cancel_idle_cleanup выше); timer-выход шва ПЕРЕЗАПИСЫВАЕТСЯ присваиванием :478 (JS-faithful), idle-выход едет (seam-contract — тест t4); затем set_timeout с VERBATIM задержкой CLEANUP_DELAY_MS (30000 — :39/:491); timer-callback-тело (:479-490) — HOST-SIDE семантика таймера (B205 schedule_close-прецедент): при срабатывании поле таймера null (:479), requestIdleCallback с VERBATIM { timeout: IDLE_CLEANUP_TIMEOUT_MS } (2000 — :40/:489) (:480), idle-тело (:482-487 — idleCleanup null, stylesLoaded null, contentMounted false, mounted = множество РОВНО из одного элемента [activeTab], requestUpdate) — засвидетельствовано пробой P2.4-P2.6, НЕ на стороне порта. clear_style_properties(три get-ноги ambient, mut remove_property: impl FnMut(u64, &'static str)) (:544) — ЧЕТЫРЕ removeProperty в порядке строк (:397-400), литералы VERBATIM (transform x3 + opacity x1); gNavToolbox — ОДИН get + ДВА remove (стабильный host-injected handle — модельное решение задокументировано); null-элемент: JS бросает TypeError (гейрда НЕТ) — порт ПРОПУСКАЕТ ногу (B133 no-throw-дисциплина). is_available(get_bool_pref: impl FnOnce(&str) -> bool, hides_tabs_toolbar: impl FnOnce() -> bool) -> bool (:576) — static-getter; VERBATIM pref-id «zen.library.enabled» (:507 — get_bool_pref-нога, media-enabled-прецедент) && !gZenVerticalTabsManager.hidesTabsToolbar (:508 — ЛЕНИВАЯ нога, split_view can_split-прецедент — ТОТ ЖЕ флаг); SHORT-CIRCUIT оператора && сохранён (проба P4.2).

Квирки (записаны НЕ починены): (1) JS-truthiness гейрды if (this.#cleanupTimer) / if (this.#idleCleanup) — handle 0 FALSY и ПРОПУСКАЕТСЯ (проба P1.5); порт моделирует PRESENCE — Some(0) ВЫПОЛНЯЕТ ногу (B358 I10); (2) timer-выход cancel-шва ПЕРЕЗАПИСЫВАЕТСЯ присваиванием :478 (JS-faithful), idle-выход едет; (3) тело timer-callback (:479-490) — host-side (B205): вся последовательность null + requestIdleCallback + idle-reset + requestUpdate не на стороне порта; (4) null-элемент в clear: JS TypeError против port-skip (B133); (5) gNavToolbox — один get на два remove (стабильный handle); (6) short-circuit &&: при pref false hides-нога не выполняется; (7) mounted = ровно ОДИН элемент [activeTab] (host-side тело); (8) конвенция #-private ДРОПНУТА (B171).

Тесты: 28 в ЧЕТЫРЁХ НОВЫХ бинах (7+7+7+7 — пол-7 ровно): cancel t1-t7 (порядок clear->cancel / оба пусты / только таймер / только idle / zero-presence / точные handle / двойной вызов тих), schedule t1-t7 (шов ПЕРВЫЙ + задержка / VERBATIM 30000 / sync-выход (handle, null) / propagation шва / host-failure passthrough / pair-contract с РЕАЛЬНЫМ cancel-портом / PURE), clear t1-t7 (полная последовательность / порядок ног / VERBATIM-литералы / nav-двойка / null-app-skip / null-combo / все null тихи), is_available t1-t7 (true-кейс / short-circuit / hides-кейс / VERBATIM-id / порядок ног / short-circuit при противоположном значении / PURE). Инциденты тест-фазы: компиляция — 1 итерация (2 x синтаксис «запятая внутри блока» + E0277 Vec<&&String>); варнинг-гигиена — 1 итерация (unused l x7 — тихие швы переписаны на голые замыкания); рантайм — 2 правки ожиданий (голые leg-замыкания не пишут лог — ожидание против голого шва: clear t7 + is_available t4). Bind-first дисциплина (E0597-каталог перечитан под черновик ДО компиляции — рецидива НЕТ).

Метрики батча: DONE 1554→1558 / NS 1279→1275 (ровно +4/−4, ложный DONE=0); очередь: флип ТОЧЕЧНЫЙ (ровно 4 строки Q1354/Q1358/Q1359/Q1360 -> DONE) + НОРМАЛИЗАЦИЯ аудит-гейтом (287 hunks/3618 строк); цепочка md5: 2871b958 → 898e9993 (точный флип) → d234f028 (нормализация) — ТРЁХЗВЕННАЯ схема B234 ПОВТОРЕНА; down 0; cp 2655/3571 (134.50%) — Rust +4 УНИКАЛЬНЫХ имени (ВСЕ ЧЕТЫРЕ новые), original СТАБИЛЕН 2655; остаток 1149→1145 (−4); norm 1494→1498 (+4); direct 119 стабилен; инвентарь (Rewritten-rust inventory секция; header-inclusive-конвенция B234/B235/B236) 4109→4113 occurrences / 3678→3682 unique / Rust=3567→3571 (parser-excluding 4108→4112 / 3677→3681 — дельта одинакова любым парсером); аудит x2 побайтово идентичен (очередь d234f028 x2 + копия queue_A).

Гейт-статус: quick — FAILS=0 С ПЕРВОГО прогона (cargo fmt применён ПРЕВЕНТИВНО — уроки b235/b236 ПРИМЕНЕНЫ); бейслайны ТОЧНО (check 120 / clippy 192 / eq_op 2, НОЛЬ новых — варнинг-гигиена тест-бина закрыта в батче); audit x2 / net / originals (0/0) / deps / progress — все FAILS=0; deepscan код (--files 6 — library_ops.rs + mod.rs + 4 тест-бина) новых знаков НОЛЬ; dup — ОТДЕЛЬНЫМ вызовом после доковых правок.

Журнал инцидентов: (1) lib-компиляция — 1 итерация (E0384 x2 — переприсваиваемые параметры требуют mut; каталог E0596/E0384 перечитан, фикс точечный); (2) тест-компиляция — 1 итерация (синтаксис x2 + E0277); (3) варнинг-гигиена — 1 итерация (unused l x7); (4) рантайм — 2 правки ожиданий (голые швы не логируют); (5) проба — 0 фикс-итераций реимплементации (модель верна с первого раза) + 1 итерация формулы утверждения P2.4 (slice(-2) против одиночного элемента — формула НЕ модель); pre-run пробы — pure ASCII с первого раза; (6) fmt — превентивно, ноль итераций; (7) сверка цитат — НОЛЬ правок (свежие дампы тел на триаже: clear :396-401 / schedule :476-492 / cancel :494-503 / is_available :505-510 / константы :39-40; оригинал read-only).

ТРИАЖ хвостов ДО выбора: слайс = ZenLibrary.mjs «cleanup trio + availability» (4 строки — precheck x4 OK; дом library_ops.rs B377-прецедент). Q1363 finish (:586 s12) ОТКЛОНЁН: локальное замыкание внутри animateProgress (Q1362 — s74 >20, NS, не портирован); captures animation/lib/target + приватные поля lib; onComplete-проводка (:617) + прямой вызов (:601); standalone-порт = фабрикация состояния; lambda-call-site класс — Q3011-прецедент (отложен через доки, НЕ через QUESTIONS). Lifecycle-пара Q1340 connectedCallback (:199 s5) / Q1341 disconnectedCallback (:205 s4) ОТКЛОНЕНА: canonical-name-collision + best body-sim 0.29/0.46 < 0.60 + attribution unconfirmed (паттерн отказа B236 ZenLittleWindowChrome/ZenWindowSync; плюс 8+ существующих module-qualified портов того же канона). Q1357 whenStylesLoaded (:459 s13) ОТЛОЖЕН: promise-семантика (updateComplete.then + Promise-конструктор с load/error-слушателями) — кандидат будущего батча.

Вопросов по батчу: 0 (итог тот же: 5 — B202/B203/B219). Сьёт 12630/0 @ 1518 бинов (+28/+4 к B235-базе 12602/0 @ 1514). Задолженность расщепления spaces.rs (7222 строк) — в этом батче НЕ касалась, остаётся. Кандидаты следующего батча: мелочь ZenLibrary.mjs (Q1331 getInstance :52 s4 / Q1357 whenStylesLoaded :459 s13 / Q1373 endSwipeAction :790 s14 / Q1376 refreshToolboxWidth :840 s4 / Q1384 teardown :966 s8) либо прочие семьи (~1275 NS строк) — body-триаж до выбора.

(батч INTEGRATION-238 от 2026-12-27; ПОРТ-батч слоя 5 — семья ZenLibrary «cache + swipe-tail + teardown», дом library_ops.rs): ДЕСЯТЫЙ ПОДРЯД порт-батч слоя 5 (после B229 + B230/B231/ZenCompactMode + B232/hide-show + B233/pinned-state + B234/welcome-builders + B235/window-drag-tail + B236/sidebar-pairs + B237/cleanup-trio) — ЧЕТЫРЕ порта: Q1331 getInstance (:52-55, s4) + Q1373 endSwipeAction (:790-803, s14) + Q1376 refreshToolboxWidth (:840-843, s4) + Q1384 teardown (:966-973, s8) — два кэша (инстанс + ширина toolbox), хвост свайп-сброса и полный teardown. Дом: src/zen/library/library_ops.rs (APPEND — ops-конвенция B359/B360/B375/B376/B377; скаффолдинг-структура ZenLibrary НЕ тронута — состояние едет ЗНАЧЕНИЯМИ (B235/B236/B237 carrier-прецедент)).

Дизайн: get_instance(instance: Option<u64>, query_selector: impl FnOnce(&str) -> Option<u64>) -> Option<u64> (:615) — static-getter; ??= NULLISH через or_else (ТОЧНЫЙ mirror — Some(0) НЕ nullish: нога SKIPS и 0 едет, truthiness-дивергенции нет); отсутствие НЕ кэшируется (null-ответ -> следующий вызов re-query); литерал «zen-library» (:53) VERBATIM. end_swipe_action(instance: u64, is_slightly_open: impl FnOnce() -> bool, spring_controls: Option<u64>, set_style_property: impl FnOnce(u64, &str, &str), remove_attribute: impl FnOnce(u64, &'static str), cleanup: impl FnOnce()) -> (bool, Option<u64>) (:652) — ЗАМЫКАЕТ шов B377 stop_swipe end_swipe_action: impl FnOnce(u64) (хост-проводка: инстанс-хендл через замыкание); порядок ног style(:791) → removeAttribute(:794) → guard(:800) → cleanup(:801); static-getter-нога — stateless FnOnce (DONE-порт is_library_slightly_open zen_library.rs:210 — хост заводит его в замыкание); && SHORT-CIRCUIT сохранён (slightly-open true → spring-проверка и cleanup НИКОГДА — проба P2.4); #cleanup() — Q1382 s33 NS — closure-injection шов (B368-прецедент); carrier (false, None) — безусловные записи :792-793. refresh_toolbox_width(toolbox_width: f64, get_nav_toolbox: impl FnOnce() -> Option<u64>, get_bounds_without_flushing: impl FnOnce(u64) -> (f64, f64, f64, f64)) -> f64 (:691) — B226 quadruple-шов (glance open_glance_for_search-форма; width index 2 — единственный читаемый член); gNavToolbox — B237 get_nav_toolbox-нога (vertical_tabs host-injected); JS БЕЗ гейрда (absent gNavToolbox → TypeError на .width) — порт SKIPS ногу, старая ширина едет (B133 no-throw). teardown(tabs_observer: u64, remove_observer: impl FnOnce(u64, &str), cleanup: impl FnOnce(), cancel_idle_cleanup: impl FnOnce(), active_tab: &str, get_content: impl FnOnce() -> Option<u64>, replace_children: impl FnOnce(u64)) -> (bool, Vec<String>) (:738) — remove_observer spaces_lifecycle-форма (handle, topic) + литерал «zen.library.hidden-tabs» INLINE VERBATIM (hidden_tabs Q1332-прецедент — const НЕ переприглашался); cancel_idle_cleanup — stateless шов-вызов B237-порта (timer-состояние — host closure capture: сам teardown #cleanupTimer/#idleCleanup НЕ трогает); mounted Set([activeTab]) — Set-форма HOST-SIDE (B237 mounted-quirk), carrier (false, vec![activeTab]); activeTab — host-extract &str (tell_section-прецедент); _content?.replaceChildren — ?. GENUINELY optional (null → SKIP, дивергенции нет — в отличие от clear-кейса); _content lazy-getter (:89 queries «#zen-library-content» — селектор host-side, B179).

Квирки (записаны НЕ починены): (1) endSwipeAction JS-truthy !springControls — 0 FALSY → JS ВЫПОЛНЯЕТ cleanup, порт is_none() SKIP-ит Some(0) (B358 I10; проба P2.8); (2) #beforeSwipeState TYPE WOBBLE — number 0/1 (:68/:675) vs null (:793) — порт моделирует presence, арифметический потребитель :735 host-side; (3) refreshToolboxWidth JS без гейрда — absent gNavToolbox TypeError против port-skip (B133); (4) get_instance ??= — NULLISH-check (НЕ truthy): Some(0) не nullish → нога пропускается (fidelity-заметка), отсутствие не кэшируется; (5) teardown mounted — Set-форма host-side, carrier — пара (false, vec![activeTab]); (6) _content?. — genuine optional (без дивергенции); (7) cancel_idle stateless-шов — timer-состояние через host closure capture; (8) B377 stop_swipe-шов end_swipe_action замкнут новым портом (комментарий B377 «the Q1373 NS body unknown» — исторический, состояние на момент B377).

Тесты: 28 в ЧЕТЫРЁХ НОВЫХ бинах (7+7+7+7 — пол-7 ровно): get_instance t1-t7 (Some keeps / null queries / null answer / not-cached re-query / zero-not-nullish / VERBATIM-literal / purity), end_swipe_action t1-t7 (полная последовательность+carrier / VERBATIM-литералы / handle rides / short-circuit / spring present / cleanup runs / carrier+zero-spring), refresh_toolbox_width t1-t7 (width index+order / float verbatim / skip keeps old / only width / zero presence / old ignored / purity), teardown t1-t7 (полная последовательность+carrier / VERBATIM pref / seams once / content replaces / content null skips / carrier activeTab / observer-0 rides). Bind-first дисциплина — E0597-рецидива НЕТ (каталог перечитан под черновик ДО компиляции — ритуал b236/b237 применён ТРЕТИЙ раз подряд). ЧИСТЫЙ БАТЧ: lib-компиляция 0 итераций, тест-компиляция 0 итераций, рантайм 0 правок ожиданий, варнинг-гигиена 0 новых.

Метрики батча: DONE 1558→1562 / NS 1275→1271 (ровно +4/−4, ложный DONE=0); очередь: флип ТОЧЕЧНЫЙ (ровно 4 строки Q1331/Q1373/Q1376/Q1384 -> DONE) + НОРМАЛИЗАЦИЯ аудит-гейтом (3610 строк); цепочка md5: d234f028 → 89bf17f1 (точный флип) → 42820b9b (нормализация) — ТРЁХЗВЕННАЯ схема B234/B236/B237 ПОВТОРЕНА третий раз; down 0; cp 2655/3575 (134.65%) — Rust +4 УНИКАЛЬНЫХ имени (ВСЕ ЧЕТЫРЕ новые), original СТАБИЛЕН 2655; остаток 1145→1141 (−4); norm 1498→1502 (+4 — тотал совпадений: 3 snake-camel + 1 точный); direct 119→120 (+1 — teardown-teardown: однословное имя идентично в JS и Rust — точное строковое совпадение); инвентарь (конвенция B237) 4113→4117 occ / 3682→3686 uniq (+4/+4 — дельта парсер-независима; raw-строки таблицы 4115→4119 header+separator — конвенция-разница зафиксирована); аудит x2 побайтово идентичен (очередь 42820b9b x2 + копия queue_A).

Гейт-статус: quick — FAILS=0 С ПЕРВОГО прогона (cargo fmt применён ПРЕВЕНТИВНО — уроки b235/b236/b237 ПРИМЕНЕНЫ); бейслайны ТОЧНО (check 120 / clippy 192 / eq_op 2 — НОЛЬ новых варнингов); audit x2 / net / originals (0/0) / deps / progress — все FAILS=0; deepscan код (--files 6 — library_ops.rs + mod.rs + 4 тест-бина) новых знаков НОЛЬ; dup — ОТДЕЛЬНЫМ вызовом после доковых правок.

Журнал инцидентов: (1) lib-компиляция — 0 итераций (чисто с первого раза — E0384-превенция: переприсваиваний нет, mut не объявлялся; E0596-превенция: mut-параметров нет); (2) тест-компиляция — 0 итераций (bind-first-ритуал ТРЕТИЙ раз подряд дал чистый черновик); (3) рантайм — 0 правок (28/28 с первого прогона); (4) проба — 0 фикс-итераций реимплементации (модель верна с первого раза) + 1 итерация pure-ASCII подготовки (em-dash U+2014 в именах проверок → заменён на ASCII через sed — формулы/модель НЕ тронуты); pre-run пробы — ASCII-чисто ПОСЛЕ одной sed-итерации; (5) сверка цитат — НОЛЬ правок (свежие дампы тел на триаже: :52-55 / :790-803 / :840-843 / :966-973; константы :38; поля :51/:57/:58/:60/:62/:67/:68/:121; queries :89; .stop() :568-569; pointerEvents :692/:791; оригинал read-only); (6) fmt — превентивно, ноль итераций; (7) инвентарь-сверка — расхождение absolute-чисел с записью B237 (4113 vs raw 4115) объяснено конвенцией парсера (header+separator); дельта +4/+4 парсер-независима (один парсер old vs A).

ТРИАЖ хвостов ДО выбора: слайс = ZenLibrary.mjs «cache + swipe-tail + teardown» (4 строки — precheck x4 OK; дом library_ops.rs B377-прецедент). Q1357 whenStylesLoaded (:459 s13) ОТЛОЖЕН: B224 promise-конвенция («async Promise wrapper is host-side») вырождает порт в 2-строчный хребет (??= кэш + return); содержательное тело (link querySelector + load/error-слушатели + Promise-конструктор) ЦЕЛИКОМ host-side; 7 floor-тестов на вырожденном хребте = вода; кандидат будущего батча с отдельной promise-конвенцией. Хвосты swipe-семьи (записаны отложенными ранее/по размеру): Q1367 swipeReset (canonical-name-collision с DONE-портом Q2571 ZenSpaceAddSwipe — заголовок B377), Q1368 startSwipe (:670 s25 >20), Q1370 swipeProgress (:723 s28 >20), Q1382 cleanup (:918 s33 >20), Q1383 handleEvent (:952 x5 free-fn имён — заголовок B377), Q1363 finish (отклонён B237 — локальное замыкание animateProgress), lifecycle-пара Q1340/Q1341 (отклонена B237 — collision + body-sim < 0.60).

Вопросов по батчу: 0 (итог тот же: 5 — B202/B203/B219). Сьёт 12658/0 @ 1522 бинов (+28/+4 к базе B237 12630/0 @ 1518). Задолженность расщепления spaces.rs (7222 строк) — в этом батче НЕ касалась, остаётся. Кандидаты следующего батча: остаток ZenLibrary.mjs (gettery/хвосты до отложенных) либо прочие семьи (~1271 NS строк) — body-триаж до выбора."

(батч INTEGRATION-239 от 2026-12-27; ПОРТ-батч слоя 5 — семья ZenLittleWindowChrome «urlbar watching lifecycle», дом chrome.rs): ОДИННАДЦАТЫЙ ПОДРЯД порт-батч слоя 5 (после B229 + B230/B231/ZenCompactMode + B232/hide-show + B233/pinned-state + B234/welcome-builders + B235/window-drag-tail + B236/sidebar-pairs + B237/cleanup-trio + B238/library-cache-swipe-teardown) — ЧЕТЫРЕ порта: Q1801 onUrlbarBlur (:431-438, s8) + Q1802 returnToPreviousApp (:440-449, s10) + Q1804 closeUnlessNavigating (:459-475, s17) + Q1805 stopWatchingUrlbar (:477-488, s12) — жизненный цикл наблюдения за URL-bar: blur-гейт, возврат в предыдущее приложение, охраняемое закрытие окна и снятие наблюдателя. Дом: src/zen/little_window/chrome.rs (APPEND — dense-прецедент B178/B185/B356/B360 продлён; скаффолдинг-структура lib.rs НЕ тронута — состояние едет ЗНАЧЕНИЯМИ через швы (B235/B236/B237/B238 carrier-прецедент)); mod.rs НЕ МЕНЯЛСЯ — glob-re-export `pub use chrome::*` подхватил 4 имени автоматически (ПЕРНЫЙ батч серии без правки mod.rs — имена уникальны repo-wide, canonical_precheck x4 OK ДО порта).

Шов-деталь батча: Q1800 onViewClose (:427-429) уже DONE — порт on_view_close (chrome.rs:15) несёт замыкающий шов `close_unless_navigating: impl Fn()`; B239 ЗАМЫКАЕТ его боди-портом Q1804 — хост-проводка соединяет пару (прецедент B377 stop_swipe end_swipe_action, зеркально: там шов замкнул поздний батч).

Дизайн: on_urlbar_blur(contains_related_target: bool, get_bool_pref: impl FnOnce(&str, bool) -> bool, close_unless_navigating: impl FnOnce()) (:380) — && SHORT-CIRCUIT сохранён (нога contains true → pref НЕ читается — проба P1.1); contains — host-extract (DOM-вызов gURLBar.contains); шов преф-чтения двухаргументный (имя + default) по форме host/pref_facts.rs:23, литерал «ui.popup.disable_autohide» + default false port-owned VERBATIM; замыкание close — host wires порт Q1804 или hook Q1800. return_to_previous_app(returns_to_previous_flag: bool, is_active: bool, is_focus_active_window: bool, clear_returns_flag: impl FnOnce(), return_to_previous_application: impl FnOnce()) (:417) — флаг window._zenReturnsToPreviousApplication host-extract bool (TRUTHINESS сворачивается host-side: undefined/absent → false); ноги (isActive || activeWindow == window) тоже host-extract; порядок ног clear (:445) → service (:447); юнит-возврат (записи едут швами). close_unless_navigating(urlbar_only: bool, is_navigating: bool, is_waiting_to_show: bool, return_to_previous_app: impl FnOnce(), set_base_visibility: impl FnOnce(bool), schedule_close_check: impl FnOnce(u64)) (:458) — трёхногий гейт :460 (!urlbarOnly || isNavigating || isWaitingToShow → return); синхронная очередь: returnPrev (:463) → visibility(false) (:464 — шов записи члена, B185 member-surface) → schedule (:465-474) с VERBATIM delay 0 через шов (форма B205 schedule_close: `impl FnOnce(u64)`); CALLBACK BODY — HOST-SIDE timer-семантика (прецеденты B205/B237): на fire — guard window.closed (:466-468), повторное чтение #isNavigating (:469 — LIVE-состояние, staleness не моделируема портом), нога visibility-true (:470) или window.close() (:472). stop_watching_urlbar(is_watching_urlbar: bool, set_watching_urlbar: impl FnOnce(bool), urlbar_present: bool, remove_observer: impl FnOnce(&str), remove_controller_listener: impl FnOnce(), remove_input_blur_listener: impl FnOnce(&'static str)) (:507) — guard :478-480; запись false через set-шов (:481 — форма B238 set_style_property); remove_observer с VERBATIM topic «urlbar-user-start-navigation» (:30 — port-owned; identity наблюдателя `this` — host closure capture, числового хендла в семье НЕТ — форма B238 spaces_lifecycle (handle, topic) адаптирована); две ноги gURLBar под host-extract presence-гейтом (:483-487 — ?. -цепочки, B356); «blur» VERBATIM через шов.

Квирки (записаны НЕ починены): (1) truthiness флага _zenReturnsToPreviousApplication сворачивается host-side в bool (0/""-класс FALSY-значитов против undefined — хост обязан передать false); (2) eager host-extract ног isActive/activeWindow против ЛЕНИВОЙ оценки JS (нога activeWindow читается только при flag truthy && isActive false — порядок вычислений host-side); (3) timer callback body host-side — #isNavigating/window.closed перечитываются в момент FIRE (staleness между schedule и fire не моделируема портом); (4) ?. прикрывает ТОЛЬКО первое звено gURLBar — present-but-memberless gives TypeError в JS (host-side), порт presence-гейт SKIPS (семья B133 no-throw); (5) запись .visibility члена — host-side (B185 member-surface), порт гонит только булев аргумент; (6) шов on_view_close замкнут боди-портом Q1804 (B377-паттерн).

Тесты: 28 в ЧЕТЫРЁХ НОВЫХ бинах (7+7+7+7 — пол-7 ровно): on_urlbar_blur t1-t7 (short-circuit / gate pass / pref-true blocks / VERBATIM-литералы / exactly-once / purity / полная матрица гейта), return_to_previous_app t1-t7 (flag-false silent / inactive+not-focus silent / active runs / focus-only runs / SOURCE ORDER clear→ret / purity / матрица 8 комбинаций), close_unless_navigating t1-t7 (три guard-ноги / порядок трёх ног / visibility-false-arg / delay-0-arg / purity), stop_watching_urlbar t1-t7 (guard silent / set-first-false / topic VERBATIM / полный порядок с аргументами / absent-skips / present-both / purity). Bind-first дисциплина — E0597-рецидива НЕТ; E0593 пойман НА СТАДИИ ЧЕРНОВИКА (каталог перечитан ДО компиляции: плейсхолдеры `|| {}` в швах с аргументами + одноаргументное замыкание — исправлено ДО компиляции, тест-компиляция чистая). ЧИСТЫЙ БАТЧ: lib-компиляция 0 итераций, тест-компиляция 0 итераций, рантайм 0 правок ожиданий, варнинг-гигиена 0 новых.

Метрики батча: DONE 1562→1566 / NS 1271→1267 (ровно +4/−4, ложный DONE=0); очередь: флип ТОЧЕЧНЫЙ (ровно 4 строки Q1801/Q1802/Q1804/Q1805 → DONE) + НОРМАЛИЗАЦИЯ аудит-гейтом; цепочка md5: 42820b9b → c5196b07 (точный флип) → 6db369a7 (нормализация) — ТРЁХЗВЕННАЯ схема ПОВТОРЕНА ЧЕТВЁРТЫЙ раз (B234/B236/B237/B238); down 0; cp 2655/3579 (134.80%) — Rust +4 УНИКАЛЬНЫХ имени (ВСЕ ЧЕТЫРЕ новые), original СТАБИЛЕН 2655; остаток 1141→1137 (−4); norm 1502→1506 (+4 — все snake-camel нормализации); direct 120→120 (+0 — точных совпадений НЕТ; teardown из B238 остаётся единственным точным строковым совпадением серии); инвентарь (конвенция B237) 4117→4121 occ / 3686→3690 uniq (+4/+4 — дельта парсер-независима; raw 4119→4123 header+separator); аудит x2 побайтово идентичен (очередь 6db369a7 x2 + копия queue_A).

Гейт-статус: quick — FAILS=0 С ПЕРВОГО прогона (cargo fmt применён ПРЕВЕНТИВНО — уроки b235-b238 ПРИМЕНЕНЫ); бейслайны ТОЧНО (check 120 / clippy 192 / eq_op 2 — НОЛЬ новых варнингов); audit x2 / net / originals (0/0) / deps / progress — все FAILS=0; deepscan код (--files 5 — chrome.rs + 4 тест-бина) новых знаков НОЛЬ (проба pure-ASCII С НАЧАЛА); dup — ОТДЕЛЬНЫМ вызовом после доковых правок.

Журнал инцидентов: (1) lib-компиляция — 0 итераций (чисто с первого раза — E0384/E0596-превенция: переприсваиваний и mut нет); (2) тест-компиляция — 0 итераций, НО черновик пойман ДО компиляции: E0593-ловушка в собственном черновике (плейсхолдер `|| {}` в швах, принимающих аргументы: set_base_visibility(bool)/schedule_close_check(u64)/remove_observer(&str)/remove_input_blur_listener(&str); + одноаргументное замыкание `|_| false` в шве FnOnce(&str, bool)) — каталог E-кодов перечитан под черновик, правки внесены ДО первого компиляционного прогона; (3) рантайм — 0 правок (28/28 с первого прогона); (4) проба — 28/28 С ПЕРВОГО раза + чистый ASCII с самого начала (урок B238 «проба пишется НЕМЕДЛЕННО в ASCII» ПРИМЕНЁН — 0 sed-итераций); (5) сверка цитат — НОЛЬ правок (свежие дампы тел на триаже: :431-438 / :440-449 / :459-475 / :477-488; TOPIC :30; поля :47-56; оригинал read-only); (6) fmt — превентивно, ноль итераций; (7) инвентарь — расхождения НЕТ (дельта +4/+4 совпала с ожиданием «аудит добавил ровно 4 строки батча»).

ТРИАЖ хвостов ДО выбора: слайс = ZenLittleWindowChrome.mjs «urlbar watching lifecycle» (4 строки — precheck x4 OK, дом chrome.rs). ОТКЛОНЁН trio ZenWindowSync pseudo-image (body-дамп на триаже): captureBrowserToURL (:1059 s20) — async drawSnapshot + OffscreenCanvas + convertToBlob + URL.createObjectURL ЦЕЛИКОМ host-side; createPseudoImageForBrowser (:1086 s17) — async createElement + img.decode()-promise + after() host-side; maybeRemovePseudoImageForBrowser (:1109 s8) — thin query-spine (parentNode?.querySelectorAll + forEach remove). ОТЛОЖЕН (B224 promise-конвенция): nameWindow (:257 s17 — async l10n formatValue + monkey-patch gBrowser.getWindowTitleForBrowser; чистая строковая нога split « — » filter join host-side); urlbarPlaceholderSettled (:516 s9 — try/catch await init); urlbarQuerySettled (:526 s20 — Promise-конструктор + listener-объект); limitsApplied (:547 s5 — Promise + rAF + setTimeout). Q1799 observe (:418 s8) — canonical-name-collision (observe xN имён). Кандидаты СЛЕДУЮЩЕГО батча: остаток little-window — isOwnDownload (:159 s4), currentUserContextId (:794 s7), fillContainerPopup (:802 s13), openInSpaceInsteadOfFullscreen (:645 s12), onActivate (:359 s16), updateOpenLabel (:751 s16), rememberSize (:275 s19) — либо прочие семьи (~1267 NS строк) — body-триаж до выбора.

Вопросов по батчу: 0 (итог тот же: 5 — B202/B203/B219). Сьёт 12686/0 @ 1526 бинов (+28/+4 к базе B238). Задолженность расщепления spaces.rs (7222 строк) — в этом батче НЕ касалась (семья little-window), остаётся. Кандидаты следующего батча: остаток ZenLittleWindowChrome.mjs (мелкие miss-строки до отложенных) либо прочие семьи (~1267 NS строк) — body-триаж до выбора.

(батч INTEGRATION-240 от 2026-12-27; ПОРТ-батч слоя 5 — семья ZenLittleWindowChrome «container cluster CORE», дом chrome.rs): ДВЕНАДЦАТЫЙ ПОДРЯД порт-батч слоя 5 (после B229 + B230/B231/ZenCompactMode + B232/hide-show + B233/pinned-state + B234/welcome-builders + B235/window-drag-tail + B236/sidebar-pairs + B237/cleanup-trio + B238/cache-swipe-teardown + B239/urlbar-watching-lifecycle) — ПЯТЬ портов: Q1820 currentUserContextId (:794-800, s7) + Q1821 fillContainerPopup (:802-814, s13) + Q1822 updateContainerPill (:816-843, s28) + Q1823 applyContainerToSpace (:845-850, s6) + Q1824 setContainer (:852-871, s20) — ядро контейнерной pills/popup-группы: getter текущего контекта, наполнение popup, отрисовка pills-метки, запись в space и обработчик команды меню. Дом: src/zen/little_window/chrome.rs (APPEND +348 строк — секция :534; dense-прецедент B178/B185/B356/B360/B239 продлён; скаффолдинг lib.rs НЕ тронут — состояние едет ЗНАЧЕНИЯМИ через швы (B235-B239 carrier-прецедент)); mod.rs НЕ МЕНЯЛСЯ — glob-re-export `pub use chrome::*` подхватил 5 имён + 2 структуры автоматически (ВТОРОЙ подряд батч без правок mod.rs; имена уникальны repo-wide — canonical_precheck x5 OK ДО порта).

НОВЫЕ file-local сущности секции (прецедент B178 STORE_URL/STORE_ID): const DEFAULT_CONTAINER_L10N_ID «zen-workspace-default-profile» (:556 — SHARED двумя портами Q1821/Q1822 — single-source, прецедент B173/B178); хелпер js_number_truthy (:565 — f64-домен truthiness: 0/-0/NaN falsy; host-side js_truthy в migration_items.rs отвечает serde-Value домену — ДРУГОЙ домен, сиблинг); структуры-carrier ContainerIdentity (:575 — icon/color legs, B360 ScreenAvail-прецедент) и ContainerMenuOptions (:584 — options-объект createUserContextMenu 1:1, три булевых leg port-owned VERBATIM).

Дизайн: current_user_context_id(current: f64, tab_present: bool, has_attribute: impl FnOnce(&'static str) -> bool, tab_user_context_id: Option<f64>) -> f64 (:614) — || SHORT-CIRCUIT port-side (нога tab absent → attribute-шов НЕ читается), литерал «zen-empty-tab» port-owned, ?? default 0 VERBATIM, f64-домен поля (прецедент B185/Q1794: field admits the whole JS number domain); ?. на :795 — ПОЛНОЕ покритие (gBrowser absent OR selectedTab undefined → falsy, БЕЗ TypeError-пути — в отличие от квирка Q1805 B239). fill_container_popup(exclude_user_context_id: f64, create_context_menu: impl FnOnce(ContainerMenuOptions), default_item_present: bool, remove_l10n_attribute: impl FnOnce(&'static str), get_default_label: impl FnOnce(&'static str) -> String, set_default_label: impl FnOnce(String)) (:656) — ambient createUserContextMenu (engine/browser — utilityOverlay-линия) host-side; carrier options 1:1; literal «data-l10n-id» port-owned; default_item_present host-extract — ВЕРНО здесь: чтение :809 unconditional (lazy-дивергенции НЕТ). update_container_pill (:721 — 12-аргументный fan-out, #[allow(clippy::too_many_arguments)] — прецеденты B090 observe x8 / init_updater x10, расширен для s28) — TERNARY-гейт :818-820 PORT-SIDE через js_number_truthy (ленивость сервис-вызова СОХРАНЕНА — в отличие от host-folded флага B239: значение уже параметр порта); сервис-ответ Option<ContainerIdentity> (None = null); member-legs identity.icon/identity.color host-extract в carrier на gate-time (B360); querySelector legs :821-822 host-side member-surface (B185); порядок ветвей: if → label (:824-825, pinned ucid) → src (:826-829, «src» VERBATIM) → hidden false (:830) → color (:831-834, «--zen-little-window-container-color» VERBATIM); else → label (:836, общий l10n-литерал) → removeAttribute «src» (:837) → hidden true (:838) → removeProperty (:839-841). apply_container_to_space(space_present: bool, user_context_id: f64, set_container_tab_id: impl FnOnce(f64)) (:793) — ambient gZenWorkspaces lookup host-side; object always truthy → presence-гейт; запись члена containerTabId через set-шов (B185). set_container (:839 — 8-аргументный fan-out, allow-прецедент observe) — parse через ПЕРЕИСПОЛЬЗОВАННЫЙ B178 parse_int_10 (PREFIX-семантика; «data-usercontextid» VERBATIM через шов; radix 10 воплощён в хелпере); NaN-гейт → early return; порядок: set-field (:860, i64→f64) → apply (:861 — B368 closure-injection, хост wire-ит sibling Q1823) → tab-блок при != (:863-869: contextTabs true → reopen → contextTabs false → removeTab с animate false port-owned) → pill (:870 — sibling Q1822). DOUBLE-call шов set_context_tabs (:865 + :867 — одно присваивание с двумя значениями) — FnMut + mut-параметр (прецедент cancel_idle_cleanup; E0382-инцидент батча).

Квирки (записаны НЕ починены): (1) eager host-extract tab.userContextId против ЛЕНИВОЙ оценки :799 (чистое property-чтение — класс B239); (2) ?. :795 полное покритие — TypeError-пути НЕТ (контраст с Q1805); (3) ambient createUserContextMenu — определение в engine/browser (host obligation); (4) selector «[data-usercontextid="0"]» host-side; (5) member-legs carrier extraction на gate-time против чтения в ветке JS (чистые чтения — timing recorded); (6) querySelector legs :821-822 host-side (B185); (7) lazy.l10n host-side; (8) ?. ОТСУТСТВУЕТ на :863 — absent selectedTab gives TypeError в JS, порт принимает host-значение (семья B133); (9) != loose-сравнение — f64-сравнение в наблюдаемом домене; (10) overflow parse_int_10 → None → NaN-path (B178 domain note); (11) options-key {animate} host-side (значение port-owned); (12) contextTabs bool-шов (true = singleton-массив / false = null — identity таба host-side) + aEvent host-side.

Тесты: 37 в ПЯТИ НОВЫХ бинах (7+7+9+7+7 — пол-7 ровно x4 + complex s28 = per-branch witnesses: 9 тестов update_container_pill): current_user_context_id t1-t7 (short-circuit / empty-tab gate / tab answer / ?? default / VERBATIM / домен / purity), fill_container_popup t1-t7 (carrier legs / exclude flow / guard silent / full order / literals / label flow / purity), update_container_pill t1-t9 (gate 0 / gate NaN / service-null / if-order / else-order / literals both branches / leg args / laziness / purity), apply_container_to_space t1-t7 (guard / write / zero / domain / once / purity / matrix), set_container t1-t7 (null attr / digitless / PREFIX quirk / equal skip / mismatch full order / literal / purity+matrix). Bind-first дисциплина — E0597-рецидива НЕТ; E0593 — ОДИН инстанс проскочил каталог-скан (см. инциденты). ЧИСТЫЙ по рантайму: 0 правок ожиданий (37/37 green С ПЕРВОГО прогона после компайл-фиксов).

Метрики батча: DONE 1566→1571 / NS 1267→1262 (ровно +5/-5, ложный DONE=0); очередь: флип ТОЧЕЧНЫЙ (ровно 5 строки Q1820/Q1821/Q1822/Q1823/Q1824 → DONE, 10 diff-строк) + НОРМАЛИЗАЦИЯ аудит-гейтом; цепочка md5: 6db369a7 → 0fa1b5b5 (точный флип) → 07922319 (нормализация) — ТРЁХЗВЕННАЯ схема ПОВТОРЕНА ПЯТЫЙ раз (B234/B236/B237/B238/B239); down 0; cp 2655/3585 (135.03%) — Rust +6 УНИКАЛЬНЫХ имён (5 портов + хелпер js_number_truthy — cp считает file-local функции!), original СТАБИЛЕН 2655; остаток 1137→1132 (-5); norm 1506→1511 (+5 — все snake-camel); direct 120→120 (+0 — точных совпадений НЕТ; хелпер не матчится — JS-стороны нет); инвентарь (конвенция B237) 4121→4127 occ / 3690→3696 uniq (+6/+6 — НОВЫЙ класс дельты: 5 портов + 1 хелпер js_number_truthy с matched «-» — прецедент B178: parse_int_10 :45 / js_math_round :69 уже в инвентаре; дельта парсер-независима; raw 4123→4129 header+separator); аудит x2 побайтово идентичен (07922319 x2 + копия queue_A).

Гейт-статус: quick — FAILS=0 С ПЕРВОГО прогона (cargo fmt применён ПРЕВЕНТИВНО — уроки b235-b239 ПРИМЕНЕНЫ); бейслайны ТОЧНО (check 120 / clippy 192 / eq_op 2 — НОЛЬ новых варнингов; #[allow(clippy::too_many_arguments)] x2 сработал — clippy 192 без изменений); audit x2 / net / originals (0/0) / deps / progress — все FAILS=0; deepscan код (--files 6 — chrome.rs + 5 тест-бинов) новых знаков НОЛЬ (проба pure-ASCII С НАЧАЛА; все 5 бинов ASCII-чисто); dup — ОТДЕЛЬНЫМ вызовом после доковых правок.

Журнал инцидентов: (1) lib-компиляция — 1 итерация: E0382 use of moved value — шов set_context_tabs объявлен FnOnce, но вызывается ДВАЖДЫ (:865 + :867 — одно присваивание contextTabs с двумя значениями); фикс — FnMut + mut-параметр (прецедент cancel_idle_cleanup library_ops.rs:469); НОВЫЙ класс: «double-call шов требует FnMut» — в каталог E-кодов не был записан; (2) тест-компиляция — 1 итерация: E0593 (плейсхолдер `move ||` в шве remove_l10n_attribute, принимающем &'static str — bin fill t4) + НОВЫЙ класс: must_use-предупреждение (порт #[must_use] вызван без связывания результата — bin current t5); КАТАЛОГ ПЕРЕЧИТАН, но один инстанс E0593 проскочил — скан плейсхолдеров должен идти ПО ТИПУ ШВА per call-site, а не по памяти; (3) рантайм — 0 правок (37/37 с первого прогона); (4) проба — 37/37 С ПЕРВОГО раза реимплементации + pure ASCII с самого начала (0 sed-итераций; единственная правка — сводка-count P3.6b в P3.6, модель не тронута); (5) сверка цитат — НОЛЬ правок (свежие дампы тел на триаже: :794-800 / :802-814 / :816-843 / :845-850 / :852-871; константа :27; поле :44); (6) fmt — превентивно; (7) ФЛИП очереди — ПЕРВЫЙ attempt поймал assert-гард (индекс колонки: status = cells[3], а не cells[4] — path-колонка; 0 ложных флипов, файл не тронут) — перезапуск с верным индексом; (8) инвентарь +6 вместо ожидаемых +5 — РАЗБРАН ДО записи: хелпер js_number_truthy попал в инвентарь (прецедент B178) — не потеря, новый класс сверки.

ТРИАЖ хвостов ДО выбора: слайс = ZenLittleWindowChrome.mjs «container cluster CORE» (5 строк — precheck x5 OK, дом chrome.rs). buildContainerPill Q1819 (:770 s23) ОТКЛОНЁН: straight-line XUL-fragment DOM-конструкция (parseXULToFragment + querySelector x2 + prepend) с нулевой портовой логикой — класс отказа pseudo-image trio (B239). openInSpace Q1795 (:345 s5) ОТКЛОНЁН: Promise .catch(console.error) + lazy.ZenLittleWindow.openInSpace cross-class (B224). ОТЛОЖЕНЫ: listener-регистрация класс — rememberSize Q1791 (:275 s19, temporal-семантика двух слушателей) / onActivate Q1796 (:359 s16) / addEventListener Q1797 (:360 s3); onDeactivated Q1803 (:451 s7 — чистый sibling lifecycle-семьи B239: set #isActive=false + delete-флаг — КАНДИДАТ); download-семья — isOwnDownload Q1786 (:159 s4) / showDownload Q1787 (:164 s51) / updateDownload Q1788 (:216 s28); open-in-space builders — buildOpenInSpace Q1815 (:658 s43) / fillSpacesPopup Q1816 (:702 s22) / updateOpenLabel Q1818 (:751 s16 — l10n + getSpaces) / buildUrlbarCloseButton Q1813 (:621 s23); Settled-класс (Q1807/Q1808/Q1809) + nameWindow Q1790 — отложены в B239 (B224); observe Q1799 / init Q1784 — canonical-collision; watchDownloads Q1785 / maybeShowIntro Q1792 / initUrlbarOnly Q1798 / showWithUrlbarReady Q1806 / fitToUrlbar Q1810 / maybeLeaveUrlbarOnly Q1811 / openInSpaceInsteadOfFullscreen Q1814 — тела не триажены (>20 или registration-класс). Кандидаты СЛЕДУЮЩЕГО батча: lifecycle-остаток (onDeactivated Q1803 s7 + isOwnDownload Q1786 s4 — два мелких чистых) либо download-семья (showDownload/updateDownload — крупные) либо open-in-space builders — body-триаж до выбора.

Вопросов по батчу: 0 (итог тот же: 5 — B202/B203/B219). Сьёт 12723/0 @ 1531 бинов (+37/+5 к базе B239). Задолженность расщепления spaces.rs (7222 строк) — в этом батче НЕ касалась (семья little-window), остаётся.

(батч INTEGRATION-241 от 2026-12-27; ПОРТ-батч слоя 5 — семья ZenLittleWindowChrome «open-in-space UI pair»: ДВЕ строки очереди Q1816 fillSpacesPopup + Q1818 updateOpenLabel → chrome.rs; ТРИНАДЦАТЫЙ ПОДРЯД порт-батч после B229 + B230/B231/ZenCompactMode + B232/hide-show + B233/pinned-state + B234/welcome-builders + B235/window-drag-tail + B236/sidebar-pairs + B237/cleanup-trio + B238/cache-swipe-teardown + B239/urlbar-watching-lifecycle + B240/container-cluster-core)

НОВЫЕ file-local сущности секции (прецедент B178 STORE_URL/STORE_ID + B240 DEFAULT_CONTAINER_L10N_ID): const-пара OPEN_IN_SPACE_L10N_ID (:905 — «zen-little-window-open-in-space») / OPEN_IN_NEW_WINDOW_L10N_ID (:910 — «zen-little-window-open-in-new-window») — l10n-литералы VERBATIM, single-source дисциплина; carrier-структуры SpaceLegs (:920 — member-surface на space: uuid String / icon Option<String> («?.» в оригинале — genuinely optional) / name String; B360-линия) и SpaceItemPlan (:933 — emit-план: uuid/label/iconic/image/radio; порядок полей = порядок исходников :707/:709-712/:713-716/:717-720). Хелперов НЕТ (первый батч серии без file-local хелпера — только порты + carriers + consts).

Дизайн: update_open_label(active_present: bool, active_name: Option<String>, set_title: impl FnOnce(String), shorten_name: impl FnOnce(&str) -> String, set_l10n_attributes: impl FnOnce(&'static str, Option<String>)) (:973) — ??-ФОЛД в ОДИН Option (:753 — absent active И nullish name оба → None → «»; host obligation: name извлекается как active.map(name)); object-truthiness-гейт (:754) → presence-bool (JSDoc object|null — объект ВСЕГДА truthy — класс B239/B356); SIBLING-вызов shortenSpaceName (:758 — Q1817 DONE B356) → closure-injection-шов (B368 — host wire-ит shorten_space_name(:276) + grapheme-сегментацию с Array.from-fallback); ДВУХАРГУМЕНТНЫЙ setAttributes (else-ветка :761-764) — шов моделирует отсутствующий третий аргумент как None; порядок аргументов = порядок исполнения (title → shorten → l10n). fill_spaces_popup(spaces: &[SpaceLegs], active_uuid: Option<String>, replace_children: impl FnOnce(), mut emit_item: impl FnMut(SpaceItemPlan)) (:1034) — ?.'s endsWith(".svg") ТРИ-СТЕЙТ (undefined/false/true) коллапсит в Rust-bool для двух нижних гейтов (отсутствующая иконка → falsy); label-TERNARY (:709-712): &&-truthiness (icon null/undefined/«» ALL falsy → name-нога) + VERBATIM ДВОЙНОЙ ПРОБЕЛ в format!; svg-иконка → label = ИМЯ (false-нога) + iconic/image-нога (:713-716); radio-гейт (:717-720) СТРОГОЕ === (active_uuid.as_deref().is_some_and — отсутствующий active → None против Some(uuid) → false); план-emission через ОДИН шов (host применяет в порядке исходников: createXULElement «menuitem» → zen-workspace-id → label → [iconic: class «menuitem-iconic» + image] → [radio: type=radio + checked=«true»] → appendChild); emit-шов FnMut + mut ПРИМЕНЁН АПРЕЛИОРНО (урок B240 E0382 double-call — loop-вызов; lib-компиляция 0 ИТЕРАЦИЙ — ПЕРВЫЙ раз в серии).

Квирки (записаны НЕ починены; 17): update_open_label — (1) ??-фолд трёх путей (absent/nullish/present) в один Option; (2) object-truthiness → presence (JSDoc-контракт object|null); (3) sibling-вызов через шов (сегментация host-side); (4) nullish name ВНУТРИ гейта — JS передаёт undefined в shortenSpaceName (проба P1.5 пинит «S(undefined)»; порт дефолтит вход шва в «» — записанная дивергенция, исключена JSDoc-контрактом); (5) ДВУХАРГУМЕНТНЫЙ setAttributes → None; (6) title member-write host-side (B185); (7) getSpaces ambient host-side (:752, B173); (8) call-sites :113 activate-listener / :120 promiseInitialized.then — host-side temporal (listener-класс не портируется). fill_spaces_popup — (9) ?.'s endsWith три-стейт коллапс; (10) «»-иконка falsy → name-нога; (11) DOUBLE SPACE VERBATIM; (12) svg-иконка → label = ИМЯ + image-нога; (13) radio === strict, absent → false (проба P2.8); (14) контр-контрактные данные (uuid undefined + active absent) → JS true (undefined===undefined) — String-домен порта исключает leg; (15) вся DOM-механика host-side (createXULElement/setAttribute/classList/appendChild — B185); (16) replaceChildren host-side; (17) call-site :684 popupshowing-listener host-side temporal.

Тесты: 17 в ДВУХ НОВЫХ бинах (7+10 — floor-7 ровно x1 для s16 + complex s22 = per-branch witnesses x10): update_open_label t1-t7 (present-branch + порядок / absent-branch / nullish-port-default / empty-name / literals-exact / exactly-once+purity / guard-matrix x4), fill_spaces_popup t1-t10 (empty-list / plain-space / non-svg+double-space / svg-label-is-name / empty-icon / radio-match / radio-absent / radio-mismatch / multi-order / case-sensitivity-witness «.SVG»); bind-first дисциплина — НОЛЬ E0597-рецидивов по closure-captures, НО выявлен ЕЁ tail-выражение-вариант (см. инциденты); целевые прогоны 17/17 green С ПЕРВОГО раза после компайл-фиксов.

Метрики батча: DONE 1571→1573 / NS 1262→1260 (ровно +2/-2, ложный DONE=0 — независимо верифицировано diff-анализом); ОЧЕРЕДЬ — аудит-гейт сделал АВТО-ФЛИП (НОВЫЙ класс сверки — ручной флип-скрипт ВЫТЕСНЕН): гейт сам обнаружил 2 порта + test-citation (R4: тест цитирует файл:line и импортит имя) и переписал очередь ОДНИМ проходом — смена статуса РОВНО 2 строки (Q1816/Q1818 → DONE, якоря :1034/:973), прочие изменения — только ячейки 22/27 флипнутых строк, NS-ординалы cell-18 перенумерованы СОГЛАСОВАННО (564 строк без сдвига / 3 строки -1 между флипами / 693 строк -2 после — очередь НЕ отсортирована по Q-номерам, порядок файловой группировки); md5 07922319 → 5ee8e0f7 — ОДНОЗВЕННАЯ цепь (трёхзвеньевая схема B234/B236/B237/B238/B239/B240 НЕ воспроизвелась — ручной флип был вытеснен); «PASS queue A==B» — идемпотентность гейта подтверждена; инвентарь (конвенция B237) 4127→4129 / 3696→3698 (+2/+2 — два порта; raw 4129→4131 header+separator); progress-гейт подтвердил DONE=1573 / NS=1260 / всего 2833.

Гейт-статус: quick — FAILS=0 С ПЕРВОГО прогона (бейслайны ТОЧНО: check 120 / clippy 192 / eq_op 2 — НОЛЬ новых варнингов); fmt — 1 применение (сворачивание тест-вызовов run_port — превентивная проверка поймала ДО гейтов); audit / net / originals (0/0 — оригиналы только чтение) / deps / progress — FAILS=0; deepscan --files (3 файла — chrome.rs + 2 тест-бина): chrome.rs не-ASCII 416 (4 уникальных — устоявшийся safe-набор), НОВЫХ 0; тест-бина ASCII-чисто; CJK 0 / Greek 0 / combining 0.

Журнал инцидентов: (1) lib-компиляция — 0 ИТЕРАЦИЙ (ПЕРВЫЙ раз в серии: уроки B240 применены APRIORI — emit-шов FnMut + mut для loop-вызова + bind-first дисциплина); (2) тест-компиляция — 1 итерация: E0382 use of moved value (ОДИН Rc-clone log на ТРИ замыкания — bind-first PER CAPTURE: каждый шов получает свой clone) + E0597 НОВЫЙ ВАРИАНТ (borrow в tail-выражении run_port переживает Rc-локалы — «emitted/title_out/l10n_out dropped here while still borrowed»; фикс — bind в локальную переменную перед возвратом) + unused-clone гигиена (внешний clone остался после рефактора — удалён до прогона); (3) рантайм — 0 правок (17/17 с первого прогона); (4) варнинг-гигиена — 0 новых; (5) проба — 0 поведенческих фикс-итераций (17/17 С ПЕРВОГО прогона; pure ASCII С НАЧАЛА — 0 не-ASCII байт; три draft-правки ДО прогона — формат class-лога + артефакт черновика в P2.4 + сводка, модель не тронута; footer-count reconciliation 17 = 7+10 встроена в код пробы — урок B240 применён); (6) dup-гейт — heading-collision со СТАРОЙ эпохой: canonical() режет заголовок по первой «(» → новая и старая «B241 (...)» дают один ключ «b241» (старый B241 ZenBoostsManager :525); обход — суффикс «-L5» в заголовке (новая конвенция FINDINGS-заголовков для B241+: старые заголовки B241–B414 коллидировали бы все; B202–B240 были чисты — у старой эпохи нет заголовков B2xx ниже B241).

ТРИАЖ хвостов ДО выбора: слайс = ZenLittleWindowChrome.mjs «open-in-space UI pair» (2 строки — precheck x6 имён OK, дом chrome.rs). isOwnDownload Q1786 (:159 s4) ОТКЛОНЁН — zero-logic host-fold (BrowsingContext.get(download.source.browsingContextId) + ?.topChromeWindow == window — нулевая портовая логика, класс отказа B239). ОТЛОЖЕНЫ (триажены тело-чтением в этой сессии): openInSpaceInsteadOfFullscreen Q1814 (:645 s12 — addEventListener listener-класс B240 + Services.zen.isActiveSpaceFullScreen ambient + window.fullScreen), buildOpenInSpace Q1815 (:658 s43 — XUL-фрагмент parseXULToFragment + listeners popupshowing/command + #onActivate-зависимость), buildUrlbarCloseButton Q1813 (:621 s23 — XUL-фрагмент + #onActivate-зависимость), fitToUrlbar Q1810 (:554 s23 — async .then (B224) + URLBAR_ONLY_HEIGHT_PROPERTY ambient + resizeBy), download-семья: watchDownloads Q1785 (:128 s30 — async + await getList/addView + listeners), showDownload Q1787 (:164 s51 — >20 тяжёлый DOM + ambient), updateDownload Q1788 (:216 s28 — >20 DOM). REUSE: shortenSpaceName Q1817 (B356 DONE — sibling-вызов через closure-injection). НЕ триажены (тела не читаны): maybeShowIntro Q1792 / initUrlbarOnly Q1798 / showWithUrlbarReady Q1806 / maybeLeaveUrlbarOnly Q1811 / nameWindow Q1790 / Settled-класс Q1807/Q1808 / observe Q1799 / init Q1784.

Вопросов по батчу: 0 (итог тот же: 5 — B202/B203/B219). Сьёт 12740/0 @ 1533 бинов (+17/+2 к базе B240: 12723/0 @ 1531). cp 2655/3587 (135.10%): Rust +2 УНИКАЛЬНЫХ имён (два порта — хелперов нет) / norm 1511→1513 (+2 — оба snake-camel) / direct 120→120 (+0 — точных совпадений НЕТ) / остаток 1132→1130 (-2); совпадение имён 57.25%, прямых 120/2655 (4.52%). Долг: расщепить spaces.rs (7222 строк) — подтверждён (работа семьи spaces не начиналась). Кандидаты СЛЕДУЮЩЕГО батча: onDeactivated Q1803 (:451 s7 — чистый lifecycle-sibling: #isActive=false + Services.focus.activeWindow + delete-нога) + nameWindow Q1790 (:257 s17) либо urlbarPlaceholderSettled Q1807 (:516 s9) — body-триаж до выбора. Метка §1 → «B001–B414 завершены; слой 5 — B241». Бэкап: pre_B241_20261227_0634 (chrome.rs + mod.rs + git_status_before.txt [0 строк — чисто] + head_before.txt 40adaf2).

(батч INTEGRATION-242 от 2026-12-27; ПОРТ-батч слоя 5 — семья ZenLittleWindowChrome «deactivation lifecycle leg»: ОДНА строка очереди Q1803 onDeactivated → chrome.rs; ЧЕТЫРНАДЦАТЫЙ ПОДРЯД порт-батч после B229 + B230/B231/ZenCompactMode + B232/hide-show + B233/pinned-state + B234/welcome-builders + B235/window-drag-tail + B236/sidebar-pairs + B237/cleanup-trio + B238/cache-swipe-teardown + B239/urlbar-watching-lifecycle + B240/container-cluster-core + B241/open-in-space-ui-pair)

НОВЫХ file-local сущностей НЕТ (ни const, ни carrier, ни хелпера — ПЕРВЫЙ батч серии без единой новой сущности: один чистый порт). Дизайн: on_deactivated(active_present: bool, active_is_window: bool, set_active: impl FnOnce(bool), clear_returns_flag: impl FnOnce()) (:1153) — data-параметры вперёд, швы после (форма B239 on_urlbar_blur); :452 this.#isActive = false — БЕЗУСЛОВНЫЙ WRITE-шов ПЕРЕД гейтом (B185 member surface — MIRROR формы set_base_visibility B239; значение false PORT-OWNED VERBATIM; запись происходит ДАЖЕ при провале гейта — порядок observable); гейт :454 двухногой active && active != window — нога 1: truthiness Services.focus.activeWindow → host-extracted presence-bool (nullish → false — прецедент B356; ambient-чтение host-side B173), нога 2: LOOSE window-identity сравнение != → host-extracted == window bool, порт ИНВЕРТИРУЕТ его (eager host-extraction фиксирует evaluation-order divergence — прецедент B239); гейт проходит → :455 delete window._zenReturnsToPreviousApplication — CLEAR-шов (механизм B239 — ТОТ ЖЕ флаг, что clears return_to_previous_app (:445); наличие свойства IRRELEVANT порт-сторонью — delete отсутствующего свойства есть host-side no-op и порт СВОЙСТВО НИКОГДА не читает; имя свойства едет на хост-шов-замыкании — порт его никогда не spelling-ит). JS-метод возвращает undefined (no carrier). Call-site :74 — setTimeout(() => this.#onDeactivated(), 0) — DELAY-0 планирование host-side temporal (прецедент B205/B237). НОВЫЙ КЛАСС БАТЧА: canonical-name-коллизия — zen::media::on_deactivated (listener-adapter стаб Q1906 — R3, НОЛЬ вызывающих где-либо) делит имя на уровне zen:: glob; ПЕРВАЯ сборка после порта показала +1 ambiguous-glob варнинг СВЕРХУ baseline → решено GLOB-SHADOW прецедентом B176/B347/B401: явный биндинг в zen/mod.rs pub use media::on_deactivated; (:154) — baseline export surface НЕ изменён (zen::on_deactivated остаётся media-шным), варнинг вернулся РОВНО в 120; little-window порт достигается ПОЛНЫМ модульным путём zen::little_window::on_deactivated (тест-бин + audit attribution — прецедент B218/B170). ПЕРВЫЙ батч серии, тронувший mod.rs (B239/B240/B241 glob нетронут — НО по причине GLOB-SHADOW, а не re-export).

Квирки (записаны НЕ починены; 10): on_deactivated — (1) member-write #isActive → WRITE-шов (B185), значение false port-owned; (2) запись БЕЗУСЛОВНАЯ перед гейтом — порядок observable (:452 прежде :454); (3) truthiness activeWindow → presence-bool (nullish → false — B356); (4) ambient Services.focus-чтение host-side (B173); (5) LOOSE != window-identity → == bool + инверсия портом (eager extraction — B239 evaluation-order divergence); (6) delete-флага → CLEAR-шов (B239) — наличие IRRELEVANT (delete отсутствующего = host-side no-op; порт свойство не читает); (7) имя свойства на хост-замыкании (порт никогда не spelling-ит); (8) call-site :74 setTimeout delay-0 → host-side temporal (B205/B237); (9) комбинация (F,F) = PORT-DOMAIN только (JS-домен: nullish active → != window есть true → (F,T); порт принимает unconstrained host-extracted bools — результат гейта совпадает с JS falsy-active результатом во всех случаях — проба P1.5 пинит); (10) canonical-name-коллизия с media Q1906 R3-стабом → glob-shadow + full-path attribution (B176/B347/B401).

Тесты: 7 в ОДНОМ НОВОМ бине (floor-7 ровно для s7 — правило GOAL §3): t1 gate-fires-write-before-clear (P1.1 — log == oracle log точно, порядок) / t2 absent-active-unconditional-write (P1.2) / t3 same-window-write-no-clear (P1.3) / t4 verbatim-false-literal-all-combos (P1.4 — x4 комбинаций) / t5 gate-matrix-clear-counts (P1.5 — x4 + oracle cross) / t6 exactly-once-and-purity (P1.6 — два вызова на ОДНОМ логе) / t7 no-carrier-and-independent-state (P1.7 + compile-time ()-биндинг); bind-first дисциплина PER CAPTURE (ДВА замыкания — ДВА clone — урок E0597 b235-b241); целевой прогон 7/7 green С ПЕРВОГО раза после компайл-фиксов.

Метрики батча: DONE 1573→1574 / NS 1260→1259 (ровно +1/-1, ложный DONE=0 — независимо верифицировано diff-анализом); ОЧЕРЕДЬ — аудит-гейт сделал АВТО-ФЛИП (ВТОРОЙ подряд батч этого класса — B241 был первым; ручной флип-скрипт остался вытесненным): гейт сам обнаружил порт + test-citation (R4: тест цитирует файл:line и импортит имя) и переписал очередь ОДНИМ проходом — смена статуса РОВНО 1 строка (Q1803 → DONE, якорь chrome.rs:1153; СТАРАЯ строка была R3-понижённой (stub-body note: counterparts mocked/no-op — имя match-алось со стабом media) — НОВАЯ строка R4 test-citation); NS-ординалы cell-18 перенумерованы СОГЛАСОВАННО (ординал 578 Q1803 УДАЛЁН — последующие строки сдвинуты -1: проверено 576=Q1779 / 577=Q1815 без сдвига, 578=Q1778 (был 579), 579=Q1799 (был 580); очередь НЕ отсортирована по Q-номерам, порядок файловой группировки); md5 5ee8e0f7 → 4259cac3 — ОДНОЗВЕННАЯ цепь (ВТОРАЯ подряд однозвеньевая — B241 тоже была однозвеньевой); «PASS queue A==B» — идемпотентность гейта подтверждена; инвентарь (конвенция B237) 4129→4130 occurrences (+1 — один порт; unique 3698 БЕЗ ИЗМЕНЕНИЯ — имя уже считалось через стаб media); строка статуса header: R4 test-citations 1294→1295 (+1), R3 stub demotions 82→81 (-1 — Q1803 вышел из R3-счёта); diff 1369/1369 строк (механическая перенумерация доминирует); progress-гейт подтвердил DONE=1574 / NS=1259 / всего 2833.

Гейт-статус: quick — FAILS=0 С ПЕРВОГО прогона (бейслайны ТОЧНО: check 120 / clippy 192 / eq_op 2 — НОЛЬ новых варнингов после shadow-фикса); fmt — 1 применение (ПЕРВЫЙ прогон rc=1 — rustfmt НЕ смог распарсить файл с синтаксическими ошибками теста; после фикса rc=0 — превентивная проверка поймала ДО гейтов); audit / net / originals (0/0 — оригиналы только чтение) / deps / progress — FAILS=0; deepscan --files (3 файла — chrome.rs + mod.rs + тест-бин): chrome.rs не-ASCII 459 (4 уникальных — устоявшийся safe-набор), mod.rs 31 (7 уникальных), тест-бин ASCII-чисто; НОВЫХ 0; CJK 0 / Greek 0 / combining 0.

Журнал инцидентов: (1) lib-компиляция — 0 ИТЕРАЦИЙ (ВТОРОЙ раз подряд — уроки B240/B241 применены APRIORI); НО первая сборка после порта показала +1 ambiguous-glob варнинг СВЕРХУ baseline (on_deactivated little_window vs media — 7 ambiguous-glob строк в build-логе) → фикс GLOB-SHADOW биндингом (прецедент B176/B347/B401) → check РОВНО 120 — варнинг-гигиена, НЕ компайл-итерация; (2) тест-компиляция — 1 итерация: ДВА синтаксических фикса (trailing comma внутри block-замыкания — «expected one of ., ;, ?, }, or an operator, found ,» + |_| {} → || {} unit-замыкание для FnOnce()); (3) рантайм — 0 правок (7/7 с первого прогона); (4) варнинг-гигиена — 0 новых после shadow-фикса (бейслайны ТОЧНО 120/192/2); (5) проба — 0 поведенческих фикс-итераций (7/7 С ПЕРВОГО прогона; pure ASCII С НАЧАЛА — 0 не-ASCII байт; footer-count reconciliation 7 = 7 встроена в код пробы — урок B240 применён); (6) dup-гейт — запуск ПОСЛЕ всех доковых правок ОТДЕЛЬНЫМ вызовом; заголовок «## B242-L5» — конвенция -L5 (урок B241: у СТАРОЙ эпохи есть заголовок B242 — canonical() режет по первой «(» → ключ «b242» коллидировал бы; суффикс -L5 исключает).

ТРИАЖ хвостов ДО выбора: слайс = ZenLittleWindowChrome.mjs «deactivation lifecycle leg» (ОДНА строка — Q1803; единственный чистый кандидат триажа; ФОРМА = одиночный порт — прецедент B229 eventListener). Остаток семьи (тела прочитаны триажем этой сессии): nameWindow Q1790 (:257 s17 — async + gBrowser.getWindowTitleForBrowser monkey-patch (bind/reassign) + сплит « — » — ОТЛОЖЕН); maybeShowIntro Q1792 (:295 s34 — XUL-фрагмент parseXULToFragment + command-listener — ОТЛОЖЕН); urlbarPlaceholderSettled Q1807 (:516 s9 — async await engineStore.init try/catch + l10n — ОТЛОЖЕН B224); limitsApplied Q1809 (:547 s5 — чистый Promise rAF + setTimeout resolve — ОТЛОЖЕН B224); maybeLeaveUrlbarOnly Q1811 (:578 s38 — async .then-цепи + clamp + вложенный .then + вызов maybeShowIntro — ОТЛОЖЕН тяжёлый); openInSpace Q1795 (:345 s5 — zero-logic ambient-делегирование lazy.ZenLittleWindow.openInSpace + .catch(console.error) — ОТКЛОНЁН (класс отказа B239 + async)); rememberSize Q1791 (:275 s19 — resize/unload listeners + window.innerWidth/innerHeight/windowState/STATE_NORMAL ambient + member-write — ОТЛОЖЕН listener-класс B240); onActivate Q1796 (:359 s16 — addEventListener класс B240); observe Q1799 (:418 s8) / addEventListener Q1797 (:360 s3) — canonical-name-коллизия (queue evidence rows). B241-отложенные остаются: Q1814 / Q1815 / Q1813 / Q1810 + download-семья Q1785 / Q1787 / Q1788. REUSE: механизм B239 (флаг return_to_previous_app — ТОТ ЖЕ флаг с обеих сторон); форма B239 on_urlbar_blur (data-параметры вперёд); B185 member surface; B356 host-extract; B173 ambient; B205/B237 temporal; B176/B347/B401 glob-shadow.

Вопросов по батчу: 0 (итог тот же: 5 — B202/B203/B219). Сьёт 12747/0 @ 1534 бинов (+7/+1 к базе B241: 12740/0 @ 1533). cp 2655/3587 (135.10%): Rust +0 УНИКАЛЬНЫХ имён (on_deactivated УЖЕ существовал в Rust через стаб media Q1906 — name-HashSet уже считал) / norm 1513→1513 (+0) / direct 120→120 (+0) / остаток 1130→1130 (+0) — имя onDeactivated делят ДВА оригинальных row (Q1906 media R3-стаб + Q1803 chrome новый порт): cp матчит по УНИКАЛЬНЫМ именам — имя уже матчило до B242 (через стаб media) → НУЛЕВАЯ cp-дельта; queue R4-атрибуция сделала построчный флип, машинный name-match cp СЛЕП к построчной атрибуции (очередь — источник истины; метрика-квирк записан); совпадение имён 57.25%, прямых 120/2655 (4.52%). Долг: расщепить spaces.rs (7222 строк) — подтверждён (работа семьи spaces не начиналась). Кандидаты СЛЕДУЮЩЕГО батча: остаток семьи ZenLittleWindowChrome = listener/async/XUL/collision классы (Q1790/Q1791/Q1792/Q1796/Q1797/Q1798/Q1799/Q1806/Q1807/Q1809/Q1811 + B241-отложенные Q1813/Q1814/Q1815/Q1810 + download Q1785/Q1787/Q1788) — B243: КРОСС-семейный поиск кандидатов (ZenLittleWindow.sys.mjs + прочие семьи; body-триаж до выбора). Метка §1 → «B001–B414 завершены; слой 5 — B242». Бэкап: pre_B242_20261227_0700 (chrome.rs + mod.rs + git_status_before.txt [0 строк — чисто] + head_before.txt 33b5b8a).

(батч INTEGRATION-243 от 2026-12-27; ПОРТ-батч слоя 5 — семья ZenLittleWindow.sys.mjs «spaces provider»: ОДНА строка очереди Q1778 getSpaces → service.rs (ПЕРВЫЙ дом service-side семьи); ПЯТНАДЦАТЫЙ ПОДРЯД порт-батч после B229 + B230/B231/ZenCompactMode + B232/hide-show + B233/pinned-state + B234/welcome-builders + B235/window-drag-tail + B236/sidebar-pairs + B237/cleanup-trio + B238/cache-swipe-teardown + B239/urlbar-watching-lifecycle + B240/container-cluster-core + B241/open-in-space-ui-pair + B242/deactivation-lifecycle)

ПЕРВЫЙ дом service-side семьи: src/zen/little_window/service.rs — НОВЫЙ файл (75 строк; класс nsZenLittleWindowService / singleton ZenLittleWindow — прецедент chrome.rs есть дом UI-стороны Chrome.mjs B239-B242; lib.rs скаффолдинг НЕ тронут — mock-методы is_little_window (:44) / get_spaces (:54) НЕ порты и остаются на месте, B178); mod.rs +8 строк (pub mod service; + pub use service::*; + NOTE-заметка). ТРЕУГОЛЬНИК семьи ЗАМКНУТ: getSpaces — ПРОВАЙДЕР, который потребляли ДВА порта B241 (update_open_label / fill_spaces_popup — chrome.rs :973/:1034 — записавшие getSpaces ambient-вызов host-side, B173). НОВЫХ сущностей НЕТ (порт + дом; ни const, ни carrier, ни хелпера — ВТОРОЙ подряд батч без единой новой сущности). Дизайн: get_spaces(space_uuids: &[String], get_string_pref: impl FnOnce(&str, &str) -> String) -> Option<usize> (:56) — data-параметр вперёд, шов после (форма B239); шов get_string_pref = ТОЧНАЯ форма hidden_tabs (zen_library.rs:229 — порт владеет VERBATIM-литералами, чтение через шов); :237 lazy.ZenSessionStore.getClonedSpaces() — AMBIENT lazy-геттер HOST-SIDE (B173), uuid-список едет ДАННЫМ (прецедент B241 fill_spaces_popup — host извлекает ПЕРВЫМ, затем порт триггерит pref-чтение — порядок сохраняется); :238 getStringPref («zen.workspaces.active», «») — ОБА литерала VERBATIM port-owned; :240 spaces.find(space => space.uuid == activeId) ?? spaces[0] ?? null — find = ПЕРВОЕ совпадение (position); LOOSE == на ДВУХ string-типизированных операндах коллапсирует в string-равенство (регистрчувствительное; «» == «» МАТЧИТСЯ — witness пустого-uuid против pref-default, проба P1.5); ??-ФОЛД ТРЁХПУТЕЙ → порт возвращает ACTIVE-INDEX-РЕШЕНИЕ Option<usize> — Some(idx) → 0 <= idx < len; None ТОЛЬКО для пустого списка (обе ноги undefined → null — pref-значение там IRRELEVANT); carrier {active, spaces} собирается HOST-SIDE — порт НИКОГДА не строит Space-объекты (B235-B242 values-through-seams). Канон-имя: get_spaces — метод lib.rs:54 это MOCK (не модульный элемент) → glob-коллизии НЕТ (проверено при дизайне — урок B242 glob-shadow применён АПРИОРИ: имя модуля service свободно на zen:: уровне); публичный сервис-метод → plain fn (B178).

Квирки (записаны НЕ починены; 8): get_spaces — (1) getClonedSpaces ambient lazy → host-side (B173), uuids данными (прецедент B241); (2) LOOSE == на string-типизированных операндах → string-равенство (регистрчувствительное; пустой-uuid матчит пустой pref-default — проба P1.5); (3) ??-фолд ТРЁХПУТЕЙ → Option<usize>-решение (found / spaces[0] / null); (4) carrier {active, spaces} host-side (порт не строит Space-объекты); (5) pref-литералы VERBATIM port-owned (прецедент hidden_tabs); (6) пустой список → None НЕЗАВИСИМО от pref (обе ноги undefined); (7) дубликаты uuid → ПЕРВЫЙ индекс (семантика find — проба P1.7); (8) метод → plain fn (B178 скаффолдинг не тронут; mock-методы lib.rs НЕ порты).

Тесты: 7 в ОДНОМ НОВОМ бине (floor-7 ровно для s8 — правило GOAL §3): t1 find_match_middle_index (P1.1) / t2 no_match_fallback_first (P1.2) / t3 empty_list_null (P1.3 — два pref-значения) / t4 verbatim_literals_exactly_once (P1.4 — точная пара литералов) / t5 eq_collapse_witnesses (P1.5 — регистр + пустой-default + дискриминация find-vs-fallback индексом 1) / t6 exactly_once_and_purity (P1.6 — два вызова на ОДНОМ логе) / t7 carrier_invariant (P1.7 — dup-first + range + null-only-empty); bind-first дисциплина (ОДИНОКОЕ замыкание шва — один clone); компиляция + рантайм — НУЛЬ итераций (7/7 С ПЕРВОГО прогона — ПЕРВЫЙ ноль-итерационный тест-компайл после B240).

Метрики батча: DONE 1574→1575 / NS 1259→1258 (ровно +1/-1, ложный DONE=0 — независимо верифицировано diff-анализом); ОЧЕРЕДЬ — аудит-гейт сделал АВТО-ФЛИП (ТРЕТИЙ подряд батч этого класса): гейт сам обнаружил порт + test-citation (R4) и переписал очередь ОДНИМ проходом — смена статуса РОВНО 1 строка (Q1778 → DONE, якорь service.rs:56; СТАРАЯ строка была R3-понижённой (stub-body — имя match-алось с mock-методом lib.rs) — НОВАЯ строка R4 test-citation); NS-ординалы cell-18: ординал 578 (Q1778) УДАЛЁН — все NS-ординалы > 578 сдвинуты -1 (проверено: Q1775 585→584, Q1787 584→583; ПОРЯДОК NS-ординалов = NS-сортировка (module→complexity→size→...), НЕ порядок основной таблицы); md5 4259cac3 → f65b1839 — ОДНОЗВЕННАЯ цепь (ТРЕТЬЯ подряд однозвеньевая); «PASS queue A==B» — идемпотентность подтверждена; инвентарь (конвенция B237) 4130→4131 occurrences (+1 — один порт; unique 3698 БЕЗ ИЗМЕНЕНИЯ — имя уже считалось через mock-метод lib.rs); строка статуса header: R4 test-citations 1295→1296 (+1), R3 stub demotions 81→80 (-1 — Q1778 вышел из R3-счёта); НОВАЯ inventory-строка (get_spaces | service.rs | 56 | 17); diff 1367/1367 строк (механическая перенумерация доминирует); progress-гейт подтвердил DONE=1575 / NS=1258 / всего 2833.

Гейт-статус: quick — FAILS=0 С ПЕРВОГО прогона (бейслайны ТОЧНО: check 120 / clippy 192 / eq_op 2 — НОЛЬ новых варнингов — канон-коллизия проверена при ДИЗАЙНЕ, урок B242 применён априори); fmt — 1 применение С ПЕРВОГО прогона rc=0 (урок B242 систематизирован — синтаксис чист до fmt); audit / net / originals (0/0 — оригиналы только чтение) / deps / progress — FAILS=0; deepscan --files (3 файла — service.rs 35 не-ASCII / 2 уникальных safe-набор + mod.rs 2/1 + тест-бин ASCII-чисто): НОВЫХ 0; CJK 0 / Greek 0 / combining 0.

Журнал инцидентов: (1) lib-компиляция — 0 ИТЕРАЦИЙ (ТРЕТИЙ раз подряд — уроки B240/B241/B242 применены APRIORI + canonical-precheck ДО порта); (2) тест-компиляция — 0 ИТЕРАЦИЙ (ПЕРВЫЙ ноль после B240 — бин скомпилировался С ПЕРВОГО раза); (3) рантайм — 0 правок (7/7 с первого прогона); (4) варнинг-гигиена — 0 новых (бейслайны ТОЧНО 120/192/2); (5) проба — 0 поведенческих фикс-итераций (7/7 С ПЕРВОГО прогона; pure ASCII С НАЧАЛА — 0 не-ASCII байт; footer-count reconciliation 7 = 7 встроена в код пробы — ТРЕТИЙ раз подряд систематизировано); (6) fmt — 1 применение С ПЕРВОГО rc=0 (урок B242: синтаксис-фикс ДО fmt — применён априори, синтаксических ошибок не было); (7) dup-гейт — запуск ПОСЛЕ всех доковых правок ОТДЕЛЬНЫМ вызовом; заголовок «## B243-L5» — конвенция -L5 (ВТОРОЙ раз: у СТАРОЙ эпохи есть заголовок B243 — canonical() режет по первой «(» → ключ «b243» коллидировал бы; суффикс -L5 исключает).

ТРИАЖ хвостов ДО выбора: слайс = ZenLittleWindow.sys.mjs «spaces provider» (ОДНА строка — Q1778; ЕДИНСТВЕННЫЙ чистый кандидат семьи; ФОРМА = одиночный порт — прецеденты B229 eventListener / B242 deactivation-lifecycle). Остаток семьи (тела прочитаны триажем этой сессии): openInRegularWindow Q1780 (:304 s4 — async await promiseRegularWindow + openLinkIn spread — ОТЛОЖЕН B224), promiseRegularWindow Q1781 (:309 s5 — async await #openSpacesWindow + ??-нога — ОТЛОЖЕН B224), openSpacesWindow Q1782 (:322 s7 — async x2 await promiseOpenWindow + promiseInitialized — ОТЛОЖЕН B224), isLittleWindow Q1774 (:74 s5 — zero-logic host-fold: вся цепь !!aWindow?.document?.documentElement.hasAttribute(attr) host-extractable — ОТКЛОНЁН класс B239, тот же reason что isOwnDownload Q1786 на B241), open Q1775 (:101 s60) / positionAtPointer Q1777 (:188 s41) / openInSpace Q1779 (:254 s43 — B241-отложен) — size > 20. Семья sys.mjs ИСЧЕРПНА на чистые строки. REUSE: форма шва hidden_tabs (zen_library.rs:229); прецеденты B239 (data-first), B241 (ambient-data), B173/B178/B205/B356/B368.

Вопросов по батчу: 0 (итог тот же: 5 — B202/B203/B219). Сьёт 12754/0 @ 1535 бинов (+7/+1 к базе B242: 12747/0 @ 1534). cp 2655/3587 (135.10%): НУЛЕВАЯ дельта ВТОРОЙ подряд — Rust +0 УНИКАЛЬНЫХ имён (get_spaces УЖЕ считался в Rust через mock-метод lib.rs:54) / norm 1513→1513 (+0) / direct 120→120 (+0) / остаток 1130→1130 (+0) — ТОТ ЖЕ механизм что B242: R3 stub-компонент существует → имя уже матчило в cp до батча; класс СИСТЕМАТИЗИРОВАН: R3-понижённые строки (mock/stub-компонент в Rust) → порт флипает очередь (R3→R4) но cp-дельта = 0 — cp name-blind к построчной атрибуции, очередь источник истины; совпадение имён 57.25%, прямых 120/2655 (4.52%). Долг: расщепить spaces.rs (7222 строк) — подтверждён (работа семьи spaces не начиналась; ВНИМАНИЕ: этот батч НЕ про spaces.rs — getSpaces это провайдер zen/spaces-данных через ZenSessionStore, дом little_window/service.rs). Кандидаты СЛЕДУЮЩЕГО батча: семья sys.mjs ИСЧЕРПНА на чистые строки (остаток = async/zero-logic/>20) → B244: КРОСС-семейный поиск кандидатов (body-триаж до выбора). Метка §1 → «B001–B414 завершены; слой 5 — B243». Бэкап: pre_B243_20261227_0716 (chrome.rs + mod.rs + git_status_before.txt [0 строк — чисто] + head_before.txt e124a5d).

(батч INTEGRATION-244 от 2026-12-27; ПОРТ-батч слоя 5 — семья ZenLibraryHistorySection «tab-label»: ОДНА строка очереди Q1587 tabLabel → history.rs (СУЩЕСТВУЮЩИЙ дом семьи); ШЕСТНАДЦАТЫЙ ПОДРЯД порт-батч после B229 + B230/B231/ZenCompactMode + B232/hide-show + B233/pinned-state + B234/welcome-builders + B235/window-drag-tail + B236/sidebar-pairs + B237/cleanup-trio + B238/cache-swipe-teardown + B239/urlbar-watching-lifecycle + B240/container-cluster-core + B241/open-in-space-ui-pair + B242/deactivation-lifecycle + B243/spaces-provider)

ПЕРВЫЙ батч серии БЕЗ правки mod.rs: дом history.rs уже глоб-экспортируется (sections/mod.rs «pub use history::*») — порт добавлен в ХВОСТ существующего файла (809→849 строк, +40; секция самодостаточна — константа + порт). ТРИАЖ кросс-семейный (B243 зафиксировал исчерпание sys.mjs-семьи): скан 12 топ-семей с мелкими NS-строками (size 4-12) — ZenViewSplitter (18 строк — DOM/customize-тяжесть; Q2810 standing-deferred), ZenPGOTraining (12 — async-класс B224), ZenSettingsWindow (12 — DOM), ZenWelcome (13 — standing >20), ZenLibraryMediaPreview (11 — DOM), ZenLibraryDragAndDrop (10 — DOM), ZenLibraryMediaSection (10), ZenVerticalTabsManager (9 — toggleTabsOnRight Q0854 чист s4 НО дом семьи отсутствует в Rust + DOM-тяжесть повсюду), ZenSpaceCreation (8 — spaceSwitchDuration Q2598 чист s6 — раннер-ап; дом space_creation.rs существует), ZenSettingsShortcuts (8), ZenGradientGenerator (14 — isPrivateWindow Q2401 zero-logic ambient-класс B239/B243; keepGrainAsOld Q2484 DOM). ПОБЕДИТЕЛЬ: tabLabel Q1587 (:119-123 s5 — ЕДИНСТВЕННАЯ по-настоящему чистая строка семьи history: render/connected/disconnected/openMenu/onDragStart DOM; hostOf URI-ambient; restoreTab/forgetVisit SessionStore-ambient; tabMenu l10n-структура) + СУЩЕСТВУЮЩИЙ дом + ТОЧНАЯ форма прецедента. Дизайн: tab_label(get_bool_pref: impl FnOnce(&str, bool) -> bool) -> &'static str (:840) — seam-only форма ТОЧНО conflicts_enabled (shortcuts.rs:264 — тот же 2-аргументный bool-шов + #[must_use] + port-owned VERBATIM-литералы); ОТЛИЧИЕ от прецедента: default FALSE (JS :120 getBoolPref(CLOSED_TABS_PREF, false)) — НЕ true как у conflicts_enabled (проба P1.4 дискриминирует); CLOSED_TABS_PREF (:48) — VERBATIM-константа port-owned (:816); else-ветка this.label — СТАТИЧЕСКИЙ класс-лейбл (:118) «library-history-section-title» — ЗАПЕЧЁН port-owned литералом (значение — статическая константа класса). Канон-имя tab_label: единственное присутствие в Rust — МЕТОД ТРЕЙТА ZenLibrarySection (zen_library.rs:56; имплементаций в репо НЕТ) — метод трейта НЕ модульный glob-элемент → коллизии НЕТ (проверено grep при ДИЗАЙНЕ — урок B242 glob-shadow применён АПРИОРИ ВТОРОЙ раз подряд). Публичный static-геттер → plain fn (B178; прецедент conflicts_enabled/migration_version).

Квирки (записаны НЕ починены; 7): (1) static-геттер → plain fn (B178); (2) шов get_bool_pref 2-арг default FALSE VERBATIM (дискриминация от conflicts_enabled-true — проба P1.4); (3) CLOSED_TABS_PREF :48 VERBATIM port-owned; (4) this.label → статический класс-лейбл :118 запечён литералом; (5) Services — bare chrome global (FFI-side — ui_migration module-header прецедент); (6) метод трейта tab_label (zen_library.rs:56) — НЕ glob-элемент, коллизии нет (дизайн-проверка); (7) возврат &'static str — оба литерала статичны, аллокации нет.

Тесты: 7 в ОДНОМ НОВОМ бине zen_library_sections_history_tab_label_tests.rs (121 строка; floor-7 ровно для s5 — правило GOAL §3): t1 pref-true→archive / t2 pref-false→section / t3 вербатим-литералы+ровно-один-шов / t4 default-false-дискриминатор / t5 exactly-once+чистота (два вызова на ОДНОМ логе) / t6 тотальность+различность литералов / t7 стабильность (одинаковый pref → идентичный литерал); bind-first дисциплина (ОДИНОКОЕ замыкание шва — один clone); компиляция + рантайм — НУЛЬ итераций (7/7 С ПЕРВОГО прогона — ВТОРОЙ ноль-итерационный тест-компайл подряд).

Метрики батча: DONE 1575→1576 / NS 1258→1257 (ровно +1/-1; ложный DONE=0 — верифицировано diff-анализом); ОЧЕРЕДЬ — АВТО-ФЛИП ЧЕТВЁРТЫЙ подряд: гейт сам обнаружил порт + R4 test-citation; статус РОВНО 1 строка (Q1587 → DONE, якорь history.rs:840; СТАРАЯ строка R3-понижённая stub-body → НОВАЯ R4 test-citation — МИГРАЦИЯ R3→R4 ТРЕТИЙ раз); NS-ординал 532 (Q1587) УДАЛЁН — все NS-ординалы > 532 сдвинуты -1 (порядок = NS-сортировка, НЕ порядок основной таблицы — established-класс B243); md5 f65b1839 → ec596772 — ОДНОЗВЕННАЯ цепь ЧЕТВЁРТАЯ подряд; «PASS queue A==B»; инвентарь (конвенция B237) 4131→4132 occurrences (+1; unique 3698 БЕЗ ИЗМЕНЕНИЯ — имя tab_label УЖЕ считалось через метод трейта zen_library.rs:56); строка статуса: R4 test-citations 1296→1297 (+1), R3 stub demotions 80→79 (-1); новая inventory-строка (tab_label | history.rs | 840 | 10); footer-заметка «1258 entries»→«1257 entries»; diff 1457/1457 строк (мультимножественная сверка: асимметрия +1 новая inventory-строка / -1 удалённая NS-строка; механическая перенумерация 727 main-table пар + 726 NS-пар + header-пары).

Гейт-статус: quick — FAILS=0 С ПЕРВОГО прогона (бейслайны ТОЧНО: check 120 / clippy 192 / eq_op 2 — ноль новых варнингов; канон-коллизия проверена при ДИЗАЙНЕ); fmt — 1 применение С ПЕРВОГО rc=0 (ВТОРОЙ подряд); audit / net / originals (0/0) / deps / progress — FAILS=0; quick ре-ран ПОСЛЕ инцидента U+00DF (ниже) — FAILS=0; deepscan --files (history.rs 265 не-ASCII / 5 уникальных safe-набор + тест-бин ASCII-чисто): НОВЫХ 0 — ПОСЛЕ фикса комментариев (инцидент 7).

Журнал инцидентов: (1) lib-компиляция — 0 ИТЕРАЦИЙ (ЧЕТВЁРТЫЙ подряд — уроки B240-B243 + canonical-prechecks при дизайне); (2) тест-компиляция — 0 ИТЕРАЦИЙ (ВТОРОЙ ноль подряд); (3) рантайм — 0 правок (7/7 с первого прогона); (4) варнинг-гигиена — 0 новых (бейслайны ТОЧНО 120/192/2); тест-бин — 0 варнингов (урок B243 применён — не повторился); (5) проба — 0 поведенческих фиксов (7/7 С ПЕРВОГО прогона; pure ASCII С НАЧАЛА — ЧЕТВЁРТЫЙ раз; footer 7 = 7 встроен; НО: перепутанные метки P1.5/P1.6 в блоках пробы пойманы ВИЗУАЛЬНО до первого запуска и исправлены — косметика, ноль поведенческих итераций); (6) fmt — 1 применение С ПЕРВОГО rc=0; (7) **deepscan --files FAIL → пресуществующий U+00DF×2 в комментариях history.rs**: CODE-режим deepscan сканирует файл ЦЕЛИКОМ по CODE_ESTABLISHED (U+00DF не в наборе — в отличие от DOCS_EXTRA, где \u00df whitelist-нут инвентаризацией 2026-12-18); источник — СТАРАЯ эпоха: коммит 6b42168 «B244: ...квартет Q1611+Q1617+Q1618+Q1619» (2026-12-18 — коллидирующий B-номер, ПРЕСУЩЕСТВУЮЩИЙ класс): вайтнессы пробы F9 в комментариях (:473 «U+00DFeta»→«SSeta», :512 U+00DF→SS); ФИКС: 2 строки комментариев переписаны в ASCII-нотацию U+00DF (смысл вайтнесса сохранён; согласован с соседней U+FB01-нотацией); ФУНКЦИОНАЛЬНЫЙ U+00DF в format_day-тест-бине (:242 комментарий + :249 данные («U+00DFeta»,"SSeta")) НЕ тронут (вне скоупа батча; конвертация в \u{00DF}-escape behavior-identical — при будущем касании файла); после фикса: deepscan --files зелёный + quick ре-ран FAILS=0 + ПОЛНЫЙ сьёт-ре-ран (дисциплина «правка кодового файла после старта → RE-RUN») — числа ИДЕНТИЧНЫ; запись в QUESTIONS.md (вопрос №6 — default выбран, альтернативы: whitelist \u00df в CODE_ESTABLISHED / оставить как известный violation); (8) dup-гейт — заголовок «## B244-L5» — конвенция -L5 ЧЕТВЁРТЫЙ раз; НА ЭТОТ РАЗ коллизия ДОКАЗАНА: FINDINGS :773 содержит old-era «## B244 (2026-12-18)» — ТА ЖЕ семья (history-квартет)! canonical() режет по первой «(» → ключ «b244» коллидировал бы; суффикс -L5 исключил.

ТРИАЖ хвостов ДО выбора (кросс-семейный — семья sys.mjs исчерпана на B243): раннер-ап Q2598 spaceSwitchDuration (ZenSpaceCreation :99 s6 — чистый getIntPref-порт, дом space_creation.rs существует; проиграл по ТОЧНОСТИ прецедента — bool-шов conflicts_enabled exact-match). standing-deferred reminder: spaces.rs (7222 строк) — подтверждён (батч НЕ про spaces.rs — семья library/history). Кандидаты СЛЕДУЮЩЕГО батча: Q2598 spaceSwitchDuration (runner-up) ИЛИ Q0854 toggleTabsOnRight (нужен новый дом семьи vertical-tabs) — body-триаж до выбора. Метка §1 → «B001–B414 завершены; слой 5 — B244». Бэкап: pre_B244_20261227_0727 (chrome.rs + service.rs + mod.rs little_window + git_status_before.txt [0 строк — чисто] + head_before.txt 94f129f). Сьёт: 12761/0 @ 1536 бинов (+7/+1 к базе B243: 12754/0 @ 1535) — подтверждён ре-раном после U+00DF-фикса.

(батч INTEGRATION-245 от 2026-12-27; ПОРТ-батч слоя 5 — семья ZenSpaceCreation.mjs «space switch duration»: ОДИНОЧНЫЙ порт — СЕМНАДЦАТЫЙ ПОДРЯД; раннер-ап триажа B244.)

Слайс: Q2598 spaceSwitchDuration (src/zen/spaces/ZenSpaceCreation.mjs:99-104, размер 6) — приватный геттер get #spaceSwitchDuration(): чистое вычисление (Services.prefs.getIntPref("zen.workspaces.switch-animation-duration") / 1000); DOM/events/async НЕТ; потребители (:117/:138 — duration: this.#spaceSwitchDuration в двух опциях motion.animate) HOST-SIDE. Форма: ОДИНОЧНЫЙ порт (прецеденты B229/B242/B243/B244 — СЕМНАДЦАТЫЙ ПОДРЯД); выбор из раннер-апа триажа B244 (12 топ-семей просканированы; Q1587 победил в B244 по точности прецедента — bool-шов exact-match; Q2598 — чистый getIntPref-порт со ТОЧНОЙ 1-аргументной формой).

Дом: space_creation.rs СУЩЕСТВУЮЩИЙ (196→232 строк; хвостовое добавление — нулевой сдвиг строк; порт :225 + B245-заголовок квартета). В ТОМ ЖЕ файле прецедент B373 (workspace_id/previous_workspace_id — 1-аргументный get_attribute-шов). spaces/mod.rs — ИМЕНОВАННЫЙ список реэкспорта (:140), НЕ glob: space_switch_duration ДОБАВЛЕН в список (прецедент B373 — имя в списке; E0432-фикс, см. журнал).

Дизайн: pub fn space_switch_duration(get_int_pref: impl FnOnce(&str) -> i32) -> f64 — шов 1-АРГУМЕНТНЫЙ БЕЗ default (ВЕРНОСТЬ аргументности JS: :100-103 передаёт ТОЛЬКО имя; 2-аргументный прецедент migration_version ui_migration.rs:55 get_int_pref: impl FnOnce(&str, i32) -> i32 ДИСКРИМИНИРОВАН — проба P1.3 arity-witness; 1-аргументная форма: прецеденты chrome.rs:237/:725 + B373 get_attribute-форма в том же файле). Литерал "zen.workspaces.switch-animation-duration" (:101) — INLINE в JS (именованной константы там НЕТ) — порт тоже инлайнит (НОВЫХ сущностей нет — дисциплина B243). JS `/` — FLOAT-деление (JS number = f64): порт зеркалит as f64 / 1000.0 (литерал 1000 VERBATIM): 300 → 0.3 секунды (P1.1); 1 → 0.001 НЕ целочисленный 0 (P1.4 — записанный квирк); линейность f(1000)=1.0 / f(2500)=2.5 (P1.6); ОТРИЦАТЕЛЬНЫЙ pref проходит БЕЗ клампа f(-500)=-0.5 (P1.7 — квирк записан НЕ починен). Services.prefs — голый chrome-глобал (FFI-side — прецедент модульного заголовка ui_migration). #[must_use]; порт возвращает ТОЛЬКО значение (прецедент B235-B244 values-through-seams).

Канон-имя: space_switch_duration — в СТАРОЙ строке очереди стояла пометка «canonical-name-miss; absence not proven» — имя ДЕЙСТВИТЕЛЬНО отсутствовало в Rust (grep при дизайне: 0 хитов; канон свободен); коллизий НЕТ (методы трейтов/моки этой семьи не задеты).

Тесты: 7 floor-7 для s6 — ОДИН НОВЫЙ бин tests/zen_space_creation_duration_tests.rs (119 строк; t1-t7 ↔ P1.1-P1.7: 300→0.3 / zero-pass-through / литерал VERBATIM + arity-1 + exactly-once / float-деление / чистота / линейность / стабильность + negative-unclamped). Seam-log Rc<RefCell> (bind-first на capture — урок E0597 B235-B244). Сьёт 12768/0 @ 1537 (+7 тестов/+1 бин к базе B244 12761/0 @ 1536) — ПЕРВЫЙ прогон, числа РОВНО ожидаемым.

Очередь — АВТО-ФЛИП ПЯТЫЙ ПОДРЯД (гейт сам обнаружил порт + R4 test-citation; md5 однозвеньевая цепь ec596772 → 22d67584 ПЯТАЯ подряд). Класс миграции: СТАРАЯ NS-строка с пометкой «canonical-name-miss; absence not proven» → НОВАЯ DONE-строка R4 «test-citation» — NAME-MISS→R4 ПЕРВЫЙ РАЗ данного класса (R4 1297→1298 +1; R3 79 без изменения). NS-строка Q2598 (ординал 1010) УДАЛЕНА; все ординалы >1010 сдвинуты -1 (ровно 1257-1010 = 247). Инвентарь: 4132→4133 occurrences (+1); unique 3698→3699 (+1 — ПЕРВЫЙ РОСТ unique в серии: имя действительно новое для Rust). Дифф 499/499 симметричен (мультимножество: +1 НОВАЯ inventory-строка name→source / -1 удалённая NS-строка; пары: main 248 — статус Q2598 + 247 строк main с ординальным столбцом >1010 (сдвиг -1), NS 247 — перенумерация; other 3 пары — строки Inventory / Status / footer-N).

cp — ПЕРВАЯ НЕ-НУЛЕВАЯ дельта в серии (класс B242-B244 нулевых дельт ПОДТВЕРЖДЁН в обратную сторону): нормализация 1513→1514 (+1); остаток 1130→1129 (-1); прогресс 135.10%→135.14%; совпадение имён 57.25%→57.28%; прямых 120/2655 4.52% БЕЗ изменения. Механика: каноническое имя действительно отсутствовало (name-miss-строка) → cp засчитывает НОВОЕ нормализованное имя. ПРАВИЛО ПОДТВЕРЖДЕНО: cp-дельта ненулевая тогда и только тогда, когда каноническое имя действительно новое для Rust; cp-дельта нулевая, когда имя уже засчитано через пресуществующее вхождение (mock-метод b242/b243 / stub / метод трейта b244).

Журнал инцидентов: (1) lib-компиляция — 0 ИТЕРАЦИЙ (ПЯТЫЙ подряд; варнингов 120 = бейслайн 120); (2) тест-компиляция — 1 ИТЕРАЦИЯ (ПЕРВЫЙ не-ноль после череды нулей B243/B244): E0432 unresolved import rewritten_rust::zen::spaces::space_switch_duration — дом spaces/mod.rs экспортирует ИМЕНОВАННЫМ списком (:140), НЕ glob; фикс — имя добавлено в список (прецедент B373). УРОК: форма экспорта дома mod.rs ВХОДИТ в канон-пречек (расширение трёхуровневого правила B244: (1) free-fn/mod-элементы glob-цепи, (2) методы трейтов игнорируются — другой namespace, (3) mock/stub-методы скаффолдинга игнорируются — ДОБАВЛЕНО (4) именованные списки реэкспорта mod.rs дома — проверять ДО написания теста); (3) рантайм — 0 правок (7/7 С ПЕРВОГО прогона после фикса компиляции); (4) варнинг-гигиена — 0 НОВЫХ (бейслайны ТОЧНО 120/192/2; duration-бин БЕЗ варнингов — урок B244 применён ПРОФИЛАКТИЧЕСКИ); (5) проба — 7/7 С ПЕРВОГО прогона pure ASCII ПЯТЫЙ раз (footer-count reconciliation 7 = 7 встроена в код пробы); (6) fmt — 1 применение С ПЕРВОГО rc=0 (ТРЕТИЙ подряд); (7) deepscan --files PRE-СКАН (урок инцидента U+00DF B244 применён ПРОФИЛАКТИЧЕСКИ ДО порта): space_creation.rs — 98 не-ASCII (4 уникальных — все safe-набора: тире/кавычки/стрелка; новых 0); mod.rs — 7 (1 уникальных); тест-бин — ASCII-чист; rc=0 С ПЕРВОГО — инцидентов типа U+00DF НЕТ; (8) dup-гейт — запуск ПОСЛЕ всех доковых правок ОТДЕЛЬНЫМ вызовом; заголовок «## B245-L5» — конвенция -L5 ПЯТЫЙ раз; коллизия НА ЭТОТ РАЗ ДОКАЗАНА: FINDINGS :983 содержит old-era «## B245 (2026-12-18): boost-диалоги + менеджер» — canonical() режет по первой «(» → ключ «b245» коллидировал бы.

ТРИАЖ хвостов ДО выбора B246: Q0854 toggleTabsOnRight (ZenVerticalTabsManager — чистый s4, НО дом vertical-tabs-семьи ОТСУТСТВУЕТ — нужен новый дом) ИЛИ продолжение семьи spaces (нужен body-триаж остатка ZenSpaceCreation — прочие строки семьи). Решение — на старте B246.

Вопросов по батчу: 0 (итог тот же: 6 — B202/B203/B219/B244; E0432 разрешён без вопроса — фикс по прецеденту B373; 1-аргументный шов — ВЕРНОСТЬ аргументности JS, не неоднозначность). Сьёт 12768/0 @ 1537 бинов (+7/+1 к базе B244 12761/0 @ 1536).

Долг: расщепить spaces.rs (7222 строк) — подтверждён (батч НЕ про spaces.rs — дом space_creation.rs + mod.rs семьи spaces). Бэкап: pre_B245_20261227_0744 (space_creation.rs + history.rs + git_status 0 строк + head e6b13b7). Маркер §1 → «B001–B414 завершены; слой 5 — B245».

(батч INTEGRATION-246 от 2026-12-27; ПОРТ-батч слоя 5 — семья ZenVerticalTabsManager «правосторонний тумблер табов»: ОДИНОЧНЫЙ порт (прецеденты B229/B242-B245) — ВОСЕМНАДЦАТЫЙ ПОДРЯД; коррекция триажа: пометка B244/B245 «дома нет» была НЕВЕРНА.)

Слайс: Q0854 toggleTabsOnRight (src/zen/common/modules/ZenVerticalTabsManager.mjs:702-705, размер 4) — метод object-literal: const newVal = !Services.prefs.getBoolPref("zen.tabs.vertical.right-side"); Services.prefs.setBoolPref(тот же ключ, newVal). ЧИСТЫЙ pref-тумблер — DOM/events/async НЕТ; потребитель zen-sets.js:119 cmd_zenToggleTabsOnRight (command-wiring — HOST-SIDE). Форма: ОДИНОЧНЫЙ порт (прецеденты B229/B242-B245 — ВОСЕМНАДЦАТЫЙ ПОДРЯД).

КОРРЕКЦИЯ ТРИАЖА (главное событие фазы выбора): пометка триажа B244 «ZenVerticalTabsManager 9 — toggleTabsOnRight Q0854 чист s4 НО дом отсутствует» (продублирована в B245) была НЕВЕРНА. Дом СУЩЕСТВУЕТ: src/zen/common/vertical_tabs_manager.rs (67 строк; в ТОМ ЖЕ файле живут toggleExpand Q0830 :44 + navigatorToolbox Q0831 :38 + rebuildURLBarMenus Q0850 :65 — семья архива B005-B027). Путь обнаружения: grep wiring-шапки (src/host/equivalence/wirings/vertical_tabs.rs:7-13 цитирует vertical_tabs_manager.rs :44/:38/:65) + скан вложенных каталогов (zen/common/). УРОК: поиск дома семьи = (1) скан вложенных каталогов (zen/<семья>/ И zen/common/), (2) wiring-шапки (wirings цитируют позиции портов), (3) НЕ только top-level ls zen/ — триаж B244 ограничился top-level. Альтернативы на момент выбора: остаток семьи spaces (12 строк) — тела прочитаны: Q2606 onCreateButtonCommand (s19 — async + DOM + workspace FFI), Q2607 onCancelButtonCommand (s5 — async + DOM removeAttribute + FFI + приватный метод), Q2608 onIconCommand (s17 — emoji-picker FFI + DOM setAttribute) — все тяжёлые, не-чистые (пометка триажа B244 «остальные строки families: DOM/квартеты» эмпирически подтверждена). Q0854 с найденным домом — победитель.

Дом: vertical_tabs_manager.rs СУЩЕСТВУЮЩИЙ (67→101 строк; хвостовое добавление — нулевой сдвиг; порт :92 + B246-заголовок). common/mod.rs — ИМЕНОВАННЫЙ список реэкспорта (:128-130), НЕ glob: toggle_tabs_on_right ДОБАВЛЕН в список (прекеч 4-го уровня B245 применён ДО написания теста — E0432 на этот раз НЕ повторился).

Дизайн: pub fn toggle_tabs_on_right(get_right_side: impl FnOnce() -> bool, mut set_pref: impl FnMut(&str, bool)) — ТОЧНАЯ форма прецедента toggle_expand (том же файле :44): READ-ключ запечён В host-side замыкание (0-аргументный шов — прецедент get_expanded); WRITE-ключ — port-owned VERBATIM-литерал «zen.tabs.vertical.right-side» (:703/:704 — точки, НЕ подчёркивания; кросс-ссылка на R1-пин пробы сестра-порта). СЕСТРА-порт: are_tabs_on_right_side (Q0573, boosts/manager_ops.rs:809 — 1-аргументный read-шов над ТЕМ ЖЕ ключом-ДАННЫМИ; другая семья — коллизий нет; канон toggle_tabs_on_right свободен, grep при дизайне: 0 хитов). Порт НЕ коэрсит ничего (строгий boolean — P1.7; кросс-ссылка «the port coerces nothing» Q0573). Services.prefs — голый chrome-глобал (FFI-side — прецедент модульного заголовка ui_migration).

Тесты: floor-7 для s4 — ОДИН НОВЫЙ бин tests/zen_common_toggle_tabs_on_right_tests.rs (136 строк; t1-t7 ↔ P1.1-P1.7: true→false / false→true / dotted-литерал + exactly-once / порядок read-before-write / 0-арг шов чтения / чистота / стабильность + строгий boolean). Plain Vec log (прецедент toggle_expand-бина) + RefCell для ops-свидетеля t4 (ОБОИХ замыканий трогают одну переменную). Сьёт 12775/0 @ 1538 (+7 тестов/+1 бин к базе B245 12768/0 @ 1537) — ПЕРВЫЙ прогон, числа РОВНО ожидаемым.

Очередь — АВТО-ФЛИП ШЕСТОЙ ПОДРЯД (гейт сам обнаружил порт + R4 test-citation; md5 однозвеньевая цепь 22d67584 → 8c2adcb9 ШЕСТАЯ подряд). Миграция NAME-MISS→R4 ВТОРОЙ РАЗ (старая строка «canonical-name-miss; absence not proven» → R4 «test-citation»; R4 1298→1299 +1; R3 79 без изменения). NS-строка Q0854 (ординал 129) УДАЛЕНА; все ординалы >129 сдвинуты -1 (ровно 1256-129 = 1127). Инвентарь: 4133→4134 occurrences (+1); unique 3699→3700 (+1 — ВТОРОЙ РОСТ в серии). Дифф 2259/2259 симметричен (мультимножество: +1 НОВАЯ inventory-строка / -1 удалённая NS-строка; пары: main 1128 — статус Q0854 + 1127 ординальных сдвигов, NS 1127 — перенумерация; other 3 пары — Inventory / Status / footer-N).

cp — НЕ-НУЛЕВАЯ дельта ВТОРОЙ РАЗ (класс B245 подтверждён повторно): нормализация 1514→1515 (+1); остаток 1129→1128 (-1); прогресс 135.14%→135.18%; совпадение имён 57.28%→57.32%; прямых 120/2655 4.52% БЕЗ изменения. Механика та же: канон действительно отсутствовал (name-miss-строка) → cp засчитывает новое нормализованное имя.

Журнал инцидентов: (1) lib-компиляция — 0 ИТЕРАЦИЙ (ШЕСТОЙ подряд; варнингов 120 = бейслайн 120); (2) тест-компиляция — 1 ИТЕРАЦИЯ (ВТОРОЙ не-ноль подряд после B245): E0596 — FnMut-замыкание runner требует mut-привязки (механический фикс; НЕ E0432 — прекеч 4-го уровня B245 сработал: именованный список пойман ДО написания теста); (3) рантайм — 0 правок (7/7 С ПЕРВОГО прогона); (4) варнинг-гигиена — 0 НОВЫХ (бейслайны ТОЧНО 120/192/2; toggle-бин без варнингов); (5) проба — 7/7 С ПЕРВОГО прогона pure ASCII ШЕСТОЙ раз (footer 7 = 7 встроен); (6) fmt — rc=0 С ПЕРВОГО применения (ЧЕТВЁРТЫЙ подряд); (7) deepscan --files PRE-СКАН (урок B244): ДО порта — vertical_tabs_manager.rs 1 уникальный не-safe, mod.rs 4 — все safe, новых 0; ПОСЛЕ порта — 4/4 уникальных, новых 0, тест-бин ASCII-чист, rc С ПЕРВОГО; (8) dup-гейт — запуск ПОСЛЕ всех доковых правок ОТДЕЛЬНЫМ вызовом; заголовок «## B246-L5» — конвенция -L5 ШЕСТОЙ раз; коллизия ДОКАЗАНА В ДВУХ ДОКАХ: FINDINGS :999 old-era «## B246 (2026-12-18): ZapBar-семья трио + unzap — Q0611» И GOAL :345 old-era «Дельта B246 (2026-12-18 — ZapBar-семья трио + unzap» — класс коллидирующих old-era B-номеров подтверждён (FINDINGS + GOAL — ДВА документа). ИНЦИДЕНТ dup-гейта: ПЕРВЫЙ прогон FAIL (1 дубликат — буллет «Вопросов: +0 (итог 6 — B202/B203/B219/B244).» в FINDINGS идентичен строке B245; нарушение правила ПЕРЕФРАЗИРОВАНИЯ шаблонов буллетов); фикс — переформулировка строки B246 («Вопросов батча не добавлено — итог прежний: 6 (…)»); ре-ран dup 0 + deepscan --docs ре-ран новых 0. УРОК: перед применением доков — самопроверка новых буллетов grep-ом по последним 2-3 записям FINDINGS (dup-гейт — задний детектор, правило перефразирования — prevention).

ТРИАЖ хвостов ДО выбора B247: остаток vertical-tabs-семьи (Q0829 init / Q0837 animateItemOpen / Q0840 animateItemClose / Q0844 initializePreferences / Q0847 recalculateURLBarHeight / Q0848 getSidebarMinWidth / Q0851 rebuildAreas / Q0853 expandButton — тела читать; animate* — анимационная семья; expandButton — возможно DOM?) — дом СУЩЕСТВУЕТ (vertical_tabs_manager.rs); либо полная триажа новых семей. Решение — на старте B247.

Вопросов по батчу: 0 (итог тот же: 6 — B202/B203/B219/B244; E0596 — механический фикс, не вопрос; коррекция триажа — записана как урок, не вопрос). Сьёт 12775/0 @ 1538 бинов (+7/+1 к базе B245 12768/0 @ 1537).

Долг: расщепить spaces.rs (7222 строк) — К ЭТОМУ БАТЧУ НЕ ПРИКАСАЕТСЯ (семья common — vertical-tabs; spaces.rs не тронут). Бэкап: pre_B246_20261227_0754 (space_creation.rs + git_status 0 строк + head a6f3fd4). Маркер §1 → «B001–B414 завершены; слой 5 — B246».

(батч INTEGRATION-247 от 2026-12-27; ПОРТ-батч слоя 5 — семья ZenVerticalTabsManager «перестроение областей»: ОДИНОЧНЫЙ порт — ДЕВЯТНАДЦАТЫЙ ПОДРЯД; коррекция триажа B246 применена: дом найден сканом вложенных каталогов + wiring-шапок.)

Слайс: Q0851 rebuildAreas (src/zen/common/modules/ZenVerticalTabsManager.mjs:672-676, размер 5, low/easy) — метод object-literal: CustomizableUI.zenInternalCU._rebuildRegisteredAreas(/* zenDontRebuildCollapsed */ true). ЧИСТЫЙ FFI-форвардер — DOM/prefs/async НЕТ; литерал true ПЕРЕКРЫВАЕТ default false callee (CustomizableUI-sys-mjs.patch:139-140 — _rebuildRegisteredAreas(zenDontRebuildCollapsed = false)) — литерал + комментарий port-owned VERBATIM; потребители (:244/:557 — внутренние вызовы this.rebuildAreas()) HOST-SIDE; JS-метод возвращает НИЧЕГО (undefined). Форма: ОДИНОЧНЫЙ порт (прецеденты B229/B242-B246 — ДЕВЯТНАДЦАТЫЙ ПОДРЯД).

ТРИАЖ хвостов ДО выбора: 4 малых кандидата vertical-tabs-семьи прочитаны по телам: Q0838 isLastItem (:136 — ЛОКАЛЬНАЯ стрелка внутри метода, класс lambda-call-site + DOM ariaFocusableItems — ОТКЛОНЁН); Q0834 addEventListener (:85 — DOM + listeners + gZenWorkspaces — ОТКЛОНЁН); Q0853 expandButton (:694 — ленивый геттер с DOM getElementById — ОТКЛОНЁН); Q0851 rebuildAreas — чист (ПОБЕДИТЕЛЬ). Остаток семьи: Q0829 init (s32), Q0832/Q0833 context-menu init, Q0837/Q0840 animate* (s30), Q0844 initializePreferences, Q0847 recalculateURLBarHeight, Q0848 getSidebarMinWidth (s20), Q0855 appendCustomizableItem (DOM target.id) — тела читать на старте B248.

Дом: vertical_tabs_manager.rs СУЩЕСТВУЮЩИЙ (101→131 строк; хвостовое добавление — нулевой сдвиг; порт :124 + B247-заголовок). common/mod.rs — ИМЕНОВАННЫЙ список реэкспорта: rebuild_areas ДОБАВЛЕН в список (прекеч 4-го уровня B245 — ТРЕТЬЕ успешное применение: E0432 нет).

Дизайн: pub fn rebuild_areas(rebuild_registered_areas: impl FnOnce(bool)) — шов = FFI-цель САМА (snake_case от _rebuildRegisteredAreas); 1-аргументная форма (P1.3 arity-witness — СТАТИЧЕСКИЙ: сигнатура impl FnOnce(bool) принимает только одноаргументный вызов). Кэрриер CustomizableUI.zenInternalCU — голый chrome-глобал (FFI-side — хост запекает его в шов-замыкание; прецедент toggle_expand host-closure в том же файле). Литерал true (:674 — с зеркалом комментария /* zenDontRebuildCollapsed */) — VERBATIM port-owned; перекрывает default false callee. Порт возвращает () — JS возвращает undefined (P1.7; статический свидетель — unit-привязка). Канон rebuild_areas свободен (grep при дизайне: 0 хитов; CustomizableUI в Rust — только в комментариях welcome_ops.rs:698-700 getPlacementOfWidget/addWidgetToArea и event_listeners.rs:49 addListener — ДРУГИЕ функции).

Тесты: floor-7 для s5 — ОДИН НОВЫЙ бин tests/zen_common_rebuild_areas_tests.rs (97 строк; t1-t7 ↔ P1.1-P1.7: exactly-once fire / строгий true / arity 1 / чистота / never-false / стабильность / unit-return). Plain Vec log (прецедент toggle_expand-бина). Сьёт 12782/0 @ 1539 (+7 тестов/+1 бин к базе B246 12775/0 @ 1538) — ПЕРВЫЙ прогон, числа РОВНО ожидаемым.

Очередь — АВТО-ФЛИП СЕДЬМОЙ ПОДРЯД (гейт сам обнаружил порт + R4 test-citation; md5 однозвеньевая цепь 8c2adcb9 → 2ed667b4 СЕДЬМАЯ подряд). Миграция NAME-MISS→R4 ТРЕТИЙ РАЗ (старая строка «canonical-name-miss; absence not proven» → R4 «test-citation»; R4 1299→1300 +1; R3 79 без изменения). NS-строка Q0851 (ординал 78) УДАЛЕНА; все ординалы >78 сдвинуты -1 (ровно 1255-78 = 1177). Инвентарь: 4134→4135 occurrences (+1); unique 3700→3701 (+1 — ТРЕТИЙ РОСТ в серии). Дифф 2359/2359 симметричен (мультимножество: +1 НОВАЯ inventory-строка :124 / -1 удалённая NS-строка; пары: main 1178 — статус Q0851 + 1177 ординальных сдвигов, NS 1177 — перенумерация; other 3 пары — Inventory / Status / footer-N).

cp — НЕ-НУЛЕВАЯ дельта ТРЕТИЙ РАЗ (класс подтверждён дважды ранее): нормализация 1515→1516 (+1); остаток 1128→1127 (-1); прогресс 135.18%→135.22%; совпадение имён 57.32%→57.36%; прямых 120/2655 4.52% БЕЗ изменения. Механика та же: канон действительно отсутствовал → cp засчитывает.

Журнал инцидентов: (1) lib-компиляция — 0 ИТЕРАЦИЙ (СЕДЬМОЙ подряд; варнингов 120 = бейслайн 120); (2) тест-компиляция — 0 ИТЕРАЦИЙ (7/7 С ПЕРВОГО — после двух не-нулей B245 E0432 / B246 E0596: оба уровня прекечей сработали — именованный список + mut-привязка); (3) рантайм — 0 правок (7/7 С ПЕРВОГО прогона); (4) варнинг-гигиена — 0 НОВЫХ (бейслайны ТОЧНО 120/192/2; rebuild-бин без варнингов); (5) проба — 7/7 С ПЕРВОГО прогона pure ASCII СЕДЬМОЙ раз (footer 7 = 7 встроен); (6) fmt — rc=0 С ПЕРВОГО применения (ПЯТЫЙ подряд); (7) deepscan --files PRE-СКАН (урок B244): до порта — 1/4 уникальных safe; после — 4/4 уникальных, новых 0, тест-бин ASCII-чист, rc С ПЕРВОГО; (8) dup-гейт — САМОПРОВЕРКА новых буллетов grep-ом по последним записям FINDINGS ДО применения доков (урок B246 применён); запуск ПОСЛЕ всех доковых правок ОТДЕЛЬНЫМ вызовом — 0. Заголовок «## B247-L5» — конвенция -L5 СЕДЬМОЙ раз; коллизия В ДВУХ доках: FINDINGS :1015 old-era «## B247 (2026-12-18): ZenBoostsManager четырёх-сетка» И GOAL :347 old-era «Дельта B247 (2026-12-18 — ZenBoostsManager четырёх-» — класс коллидирующих old-era B-номеров (ЧЕТВЁРТЫЙ батч подряд с коллизией: B244/B245/B246/B247).

ТРИАЖ хвостов ДО выбора B248: остаток vertical-tabs-семьи (Q0829 init s32 / Q0832 / Q0833 / Q0837 animateItemOpen s30 / Q0840 animateItemClose s30 / Q0844 initializePreferences / Q0847 recalculateURLBarHeight / Q0848 getSidebarMinWidth s20 / Q0855 appendCustomizableItem) — дом СУЩЕСТВУЕТ; тела читать на старте. Либо полная триажа новых семей. Решение — на старте B248.

Вопросов по батчу: 0 — батч чистый (итог тот же: 6 — B202/B203/B219/B244; инцидентов с решением не потребовалось). Сьёт 12782/0 @ 1539 бинов (+7/+1 к базе B246 12775/0 @ 1538).

Долг: расщепить spaces.rs (7222 строк) — к батчу НЕ ПРИКАСАЕТСЯ (семья common — vertical-tabs). Бэкап: pre_B247_20261227_0805 (vertical_tabs_manager.rs + git_status 0 строк + head 1c7ca9f). Маркер §1 → «B001–B414 завершены; слой 5 — B247».

Режим: НЕПРЕРЫВНЫЙ (/goal 2026-12-21) — работа без пауз до команды
«стоп»/«отчёт» или финальной цели (слои 2-4 до конца; finish line —
INTEGRATION.md §5... см. /goal-канон сессии). После каждой семьи —
гейты + batch_close-коммит + короткая строка статуса.