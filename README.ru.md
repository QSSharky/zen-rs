# zen-rs

🌐 Read in English: [English](README.md)

[![Status board](assets/dashboard.svg)](https://qssharky.github.io/zen-rs/)

**zen-rs** — clean-room переписывание логики фронтенда браузера Zen Browser на
Rust. Оригинал написан на JavaScript (XPCOM/chrome-код, Firefox/Gecko); цель
проекта — доказуемое соответствие поведения оригинала функция-за-функцией.

Проект ведётся как часть воркспейса ZenBrowserOnRust: оригинальные исходники
(`src/`, `engine/`) никогда не запускаются и не копируются — только наблюдение
кода и перенос семантики.

## Методология

- **Clean-room**: без копирования оригинала; каждая функция переносится по
  наблюдению за исходным кодом, с MPL-2.0-заголовками и пометкой
  `Changed: clean-room`.
- **Эквивалентность функций**: каждая функция сопровождается семью тестами
  (unit, исчерпывающий домен/независимый оракул, edge, чистота, семейный пин,
  security, шов).
- **Батчи**: работа идёт батчами по 2–3 головы pending-очереди (см.
  `agent-docs/`).
- **Девять врат** перед закрытием каждого батча: compare-progress, fmt, check,
  test, clippy, audit-functions (×2, байт-идентично), cargo audit + cargo deny,
  check-duplicates, чистота оригиналов.

## Статус-борд

Живой борд проекта публикуется через GitHub Pages:
<https://qssharky.github.io/zen-rs/>

- **Dashboard** — treemap-график очереди функций (зелёный = DONE, штриховка =
  NOT_STARTED), доли готовности по модулям и суммарные метрики;
- **Functions registry** — полная таблица всех найденных функций со статусом,
  модулем, строкой оригинала и сложностью;
- **History** — снимки прогресса по дням и график роста DONE.

Всё генерируется кодом, без внешних зависимостей: `python3
scripts/generate_site.py` читает `agent-docs/FUNCTION_QUEUE.md` и
`agent-docs/GOAL.md` и пересобирает `index.html`, `functions.html`,
`history.html`, `assets/dashboard.svg` и `history.json`. GitHub-workflow
пересобирает борд автоматически на каждый пуш в `main`; ручная команда
остаётся доступна.

## Структура репозитория

```
src/          — перенесённые Rust-модули
tests/        — тесты (по 7 на функцию)
scripts/      — инструменты верификации (audit_functions.py,
                check_duplicates.py, compare_progress.py)
agent-docs/   — рабочие документы: GOAL, TODO, FINDINGS, FUNCTIONS,
                FUNCTION_QUEUE, архивы батчей
```

## Сборка и тесты

```bash
cargo build --offline
cargo test --offline
cargo clippy --offline
```

## Инструменты верификации

- `compare-progress` — сравнение количества функций оригинала и порта;
- `audit-functions` — аудит очереди функций и их статусов;
- `check-duplicates` — поиск дублирующихся функций в порте.

## Документация

Каталог `agent-docs/` содержит полную историю порта: цель, очередь задач,
заметки по батчам, описания перенесённых модулей и архивы.

## Лицензия

MPL-2.0 — см. [LICENSE](LICENSE).