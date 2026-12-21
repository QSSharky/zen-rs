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

## Таблица отчёта (порядок — load_traces сортировка)

| scenario | port | source | verdict |
|---|---|---|---|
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
| spaces_blend_half | blend_colors | oracle | match |
| spaces_blend_hundred | blend_colors | oracle | match |
| spaces_blend_quarter | blend_colors | oracle | match |
| spaces_blend_zero | blend_colors | oracle | match |
| spaces_composite_alpha_one | composite_over_underlay | oracle | match |
| spaces_composite_alpha_zero | composite_over_underlay | oracle | match |
| spaces_composite_default_alpha | composite_over_underlay | oracle | match |
| spaces_composite_explicit_alpha | composite_over_underlay | oracle | match |
| spaces_contrast_black_black | contrast_ratio | oracle | match |
| spaces_contrast_red_green | contrast_ratio | oracle | match |
| spaces_contrast_white_black | contrast_ratio | oracle | match |
| spaces_contrast_white_white | contrast_ratio | oracle | match |
| spaces_luminance_black | luminance | oracle | match |
| spaces_luminance_gray128 | luminance | oracle | match |
| spaces_luminance_red | luminance | oracle | match |
| spaces_luminance_white | luminance | oracle | match |

summary: match 47; divergence 0; unsupported 0; total 47