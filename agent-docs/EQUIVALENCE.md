# EQUIVALENCE — отчёт эквивалентности (слой 4)

Канон: INTEGRATION.md §1 решение 2 — оригинальный JS запускается на
headless Firefox ИСКЛЮЧИТЕЛЬНО как оракул эквивалентности (запись
трасс/фактов); код портов не копируется. Дивергенции ЗАПИСЫВАЮТСЯ,
НЕ чинятся (прецедент B415 libm-atan2 ulp; тесты пинят RUST-значения).

## Движок

`src/host/equivalence.rs` (INTEGRATION-25) — trace-driven прогон
портированных ядер: трасса (`harness/traces/*.json`, один сценарий
на файл) заполняет fact-таблицы адаптеров слоя 2/3; wiring-реестр
вызывает порт с декомпозициями швов, проверенными в call-site
(урок INTEGRATION-6); движок сравнивает порт-side observable
(результат + последовательность seam-read) с expected-стороной
трассы. Вердикты: Match / Divergence (деталь expected-vs-actual —
записывается, прогон НЕ валится) / Unsupported (wiring-реестр ещё
покрывает порт — authoring-gap, не дивергенция).

Форма трассы: scenario / port (Q-id имя) / source (hand-fixture
или oracle) / js_origin (цитата файла оригинала) / facts (домены
чтений) / call (аргументы — VERBATIM литералы едут в трассе) /
expected (result + reads).

## Срез 1 (INTEGRATION-25): folders-семья, fixture-источник

Десять сценариев — e2e-свидетели INTEGRATION-23 как источник
expected-стороны (пинненые RUST-значения): depth Q1135 (4 ноги:
chain walk / absent owner / non-zen break / undefined flag),
normalize_group_items Q1169 (three arms + filter-pass order),
is_inside_collapsed_subfolder Q1192 (5 ног: early true / target
guard P14 / split-view mapping / absent group / full walk).

| scenario | port | source | verdict |
|---|---|---|---|
| folders_depth_absent_owner | depth | hand-fixture | match |
| folders_depth_chain | depth | hand-fixture | match |
| folders_depth_non_zen_break | depth | hand-fixture | match |
| folders_depth_undefined_flag | depth | hand-fixture | match |
| folders_is_inside_absent_group | is_inside_collapsed_subfolder | hand-fixture | match |
| folders_is_inside_early_true | is_inside_collapsed_subfolder | hand-fixture | match |
| folders_is_inside_full_walk | is_inside_collapsed_subfolder | hand-fixture | match |
| folders_is_inside_split_view_mapping | is_inside_collapsed_subfolder | hand-fixture | match |
| folders_is_inside_target_guard | is_inside_collapsed_subfolder | hand-fixture | match |
| folders_normalize_group_items | normalize_group_items | hand-fixture | match |

summary: match 10; divergence 0; unsupported 0; total 10

## Срез 2 (предстоит): oracle-трассы

Инструменты установлены (2026-12-21, решение пользователя):
playwright-cli 0.1.27 (npm -g, nvm-prefix) + playwright firefox
build (firefox-1589, ~/.cache/ms-playwright). Запись oracle-трасс
оригиналов (`src/zen/` — Firefox chrome JS, chrome://-импорты +
ChromeUtils): маршрутизация chrome:// → локальные файлы,
init-script шимы, запись фактов. Oracle-сценарии войдут в тот же
реестр wiring и ту же таблицу отчёта (source = oracle).