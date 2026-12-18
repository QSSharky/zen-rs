# verify-all — единый пайплайн четырёх поверхностей

Пользователь получает quick-smoke всех основных поверхностей одной командой.
Порядок шагов (usage-текст src/tools/mod.rs:510; реализация
pipeline::run_pipeline): compare-progress → audit/queue-регенерация →
check-duplicates → check-network (check-network — 4-й/последний шаг, GOAL §4).

## Sub-features

- `pipeline`: последовательный прогон 4 подкоманд с общим exit-кодом.
- `root`: выбор корня (`--root PATH`).

## How to get to it (user POV)

- Из `REPO` или `OUTER`: `./target/debug/rewritten-rust verify-all [--root PATH]`.
- Единый exit-код: `0` = все шаги ок.

## Driving it with shell

Preconditions:
- Бин собран (Doctor); дерево чистое (audit-шаг пересоздаёт очередь).

Действия:

1. `./target/debug/rewritten-rust verify-all > "$RUN/verify-all.stdout.txt" 2>&1; echo "exit: $?" >> "$RUN/verify-all.stdout.txt"`
   → Ожидаемо: exit `0`; в выводе маркеры всех четырёх шагов.
2. При провале: открыть соответствующую фичу-рецепт (cli-audit /
   cli-duplicates / cli-network / cli-progress) и повторить шаг изолированно —
   verify-all не даёт детализации по шагам.

## Gotchas

- verify-all = QUICK-SMOKE, НЕ замена гейтам батча: GOAL §4 (fmt/clippy/тесты/
  originals/deepscan/commit) в пайплайн не входят; закрытие батча — только
  полная цепочка (scripts/gates.sh + Manual-гейты).
- Порядок шагов внутри пайплайна зафиксирован в `src/tools/mod.rs` (единый
  автопайплайн); при расхождении с документацией — верить коду и обновить
  этот файл фичи в том же коммите.
- На грязном дереве audit-шаг смешает чужие правки с доказательством
  (см. cli-audit Gotchas).