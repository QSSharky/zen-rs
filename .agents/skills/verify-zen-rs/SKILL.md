---
name: verify-zen-rs
description: Драйв и доказательство поведения zen-rs (rewritten-rust): CLI-инструмент audit-functions/check-duplicates/check-network/compare-progress/verify-all, тест-сьют портов и сайт-борд. Применять, когда нужны доказательства работоспособности инструментов — после батча, при сомнениях в целостности очереди/дублей/сети, перед интеграционной фазой.
---

# verify-zen-rs — верификация поверхностей zen-rs

Репозиторий: `rewritten-rust` (crate `rewritten_rust`) в workspace ZenBrowserOnRust.
Миссия и правила: `agent-docs/GOAL.md`, реестр — `agent-docs/CONVENTIONS.md`.
Карта фич: `features/README.md` (индекс) + один файл на фичу — рецепты дословные.

## Поверхности (интервью репо, 2026-12-19)

- **ПЕРВИЧНАЯ — CLI-инструмент** `target/debug/rewritten-rust` (реестр подкоманд:
  `src/tools/mod.rs:488-491`): `check-duplicates`, `check-network`,
  `audit-functions`, `compare-progress`, `verify-all`.
  Exit-коды: `0` ok / `1` дубли или assertion / `2` usage или self-test.
- **ВТОРИЧНАЯ — тест-сьют** (1064 бина, `cargo test --offline`): доказательство
  портов (≥7 тестов/fn, CONVENTIONS §4); именованные бины — практика C (GOAL §3).
- **ВТОРИЧНАЯ — сайт-борд**: `python3 scripts/generate_site.py`
  (index.html/functions.html/history.html/assets/dashboard.svg/history.json),
  `--self-test` — детерминированная пересборка.
- **ПОКА НЕТ — браузер**: Rust front+back интеграция = будущая фаза (когда
  появится запускаемое приложение, этот скилл расширяется новой фичей).
  Оригинал (`../src/`, `../engine/`) НЕ запускается и НЕ правится (GOAL §2).

## Launch

CLI одноразового типа: демонов, портов и data-dir нет. «Запуск» = собрать
бин один раз:

```sh
cd rewritten-rust && cargo build --offline
```

Ready = бин существует и отвечает: `./target/debug/rewritten-rust --help`
печатает 5 подкоманд. Каждый драйв = отдельный одноразовый вызов; параллельных
экземпляров не бывает, поэтому изоляция инстансов не требуется — но два
одновременных `audit-functions` на РАЗНОМ состоянии дерева недопустимы
(см. Gotchas фичи cli-audit).

## Doctor

Один read-only вопрос: «стоит ли драйвить этот инстанс?» — бин свежий, дерево
чистое, очередь на месте:

```sh
cd rewritten-rust
cargo build --offline >/dev/null 2>&1        # идемпотентен; обновляет бин
ls -la target/debug/rewritten-rust >/dev/null && ./target/debug/rewritten-rust --help | head -2
git status --porcelain | wc -l               # ожидалось бы 0 (чистое дерево = достоверные доказательства)
md5sum agent-docs/FUNCTION_QUEUE.md | cut -c1-8
```

Если дерево грязное — аудит/борд-доказательства недостоверны (см. cli-audit
Gotchas); сначала разберись с состоянием, не «чинь» его внутри верификации.

## Drive

Харнесс — **shell** (bash). Все рецепты — дословные команды в
`features/<фича>.md`; каждая команда логируется с exit-кодом. Базовые
предусловия и конвенции доказательств — `features/README.md`.

## Evidence

Каталог прогона: `/tmp/opencode/verify_proof_<YYYYMMDD_HHMM>/`.
Стандарты доказательства (полностью — features/README.md):

- CLI-доказательство = команда + stdout + stderr + exit-код (файлы в каталоге).
- audit: stdout A и B + копии очереди до/после + результат `cmp` (byte-identity).
- Фиксация feature-id и точки входа рядом с каждым артефактом (имя файла).
- Сторонние эффекты проверять наблюдаемо: audit пересоздаёт FUNCTION_QUEUE.md —
  сверяй md5 ДО и ПОСЛЕ (идемпотентность), а не верь имени подкоманды.
- Доказательства ПЕРЕЖИВАЮТ cleanup и хранятся в каталоге прогона.

## Cleanup

Процессов нет (одноразовые вызовы) — убивать нечего и НЕЧЕГО: никогда не убивай
по имени процесса. Scratch-состояния нет; `target/` и борд-файлы — нормальное
состояние репо. После cleanup подтверди, что каталог evidence существует
(`ls /tmp/opencode/verify_proof_<ts>/` непуст) — cleanup, съедающий
доказательство, проваливает верификацию.

## Helpers

Скилл не несёт собственных скриптов — драйвит бин репо и shell-команды.
Родственный, но ОТЛИЧНЫЙ инструмент: `scripts/gates.sh` — механическая цепочка
гейтов ЗАКРЫТИЯ БАТЧА (GOAL §4, baseline-пины clippy/check). Этот скилл —
доказательство surfaces для произвольного агента; рецепты согласованы, но
назначения разные, не подменяй одно другим.

## Поддерживаемая карта

`features/` — поддерживаемый источник истины верификации: при изменении
подкоманд/exit-кодов/формата вывода обновляй соответствующий файл фичи в том
же коммите (практика: доковая фаза батча).