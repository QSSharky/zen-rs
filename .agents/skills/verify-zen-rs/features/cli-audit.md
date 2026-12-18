# audit-functions — аудит очереди + сортированная регенерация

Пользователь (агент) запускает полный аудит `FUNCTION_QUEUE.md` из двух разных
корней; доказательство — байт-идентичный stdout и очереди, корректные счётчики
DONE/NOT_STARTED и неизменный md5 (идемпотентность пересоздания).

## Sub-features

- `A-run`: аудит из workspace-корня (`--root .`).
- `B-run`: аудит из rewritten-rust (`--root ..`).
- `identity`: stdout A==B и FUNCTION_QUEUE.md A==B (cmp, byte).
- `counters`: строка `DONE=<n> NOT_STARTED=<m>` из stdout.
- `idempotence`: md5 очереди не изменился после обоих прогонов.

## How to get to it (user POV)

- Из `OUTER` (workspace-корень): `rewritten-rust/target/debug/rewritten-rust audit-functions --root .`
- Из `REPO` (rewritten-rust): `./target/debug/rewritten-rust audit-functions --root ..`
- Опции: `--root PATH`. Опциональная сверка счётчиков: env `BASE_DONE`/`BASE_NS`
  (пишутся в GOAL §6 на момент прогона).

## Driving it with shell

Preconditions:
- Дерево `REPO` чистое: `git -C "$REPO" status --porcelain | wc -l` → `0`.
- Бин собран (Doctor из SKILL.md); md5 очереди зафиксирован ДО:
  `md5sum "$REPO/agent-docs/FUNCTION_QUEUE.md" | cut -c1-8` → `$RUN/audit-md5-before.txt`.

Действия (буквы = шаги рецепта gates.sh run_audit, :46-70):

1. A-run:
   `cd "$OUTER" && rewritten-rust/target/debug/rewritten-rust audit-functions --root . > "$RUN/audit-A.stdout.txt" 2>&1; echo "A exit: $?" >> "$RUN/audit-A.stdout.txt"`
   → Ожидаемо: exit `0`; в stdout строка вида `DONE=1108 NOT_STARTED=1725`.
2. Копия очереди: `cp "$REPO/agent-docs/FUNCTION_QUEUE.md" "$RUN/audit-queue-A.md"`.
3. B-run:
   `cd "$REPO" && ./target/debug/rewritten-rust audit-functions --root .. > "$RUN/audit-B.stdout.txt" 2>&1; echo "B exit: $?" >> "$RUN/audit-B.stdout.txt"`
   → Ожидаемо: exit `0`.
4. Копия очереди: `cp "$REPO/agent-docs/FUNCTION_QUEUE.md" "$RUN/audit-queue-B.md"`.
5. Identity: `cmp "$RUN/audit-A.stdout.txt" "$RUN/audit-B.stdout.txt"` и
   `cmp "$RUN/audit-queue-A.md" "$RUN/audit-queue-B.md"` → оба молча (exit 0).
6. Idempotence: `md5sum "$REPO/agent-docs/FUNCTION_QUEUE.md" | cut -c1-8`
   сравнить с `$RUN/audit-md5-before.txt` → совпадает.
7. Counters: `grep -oE "DONE=[0-9]+ NOT_STARTED=[0-9]+" "$RUN/audit-A.stdout.txt" | head -1`
   → сверить с GOAL §6 baseline на момент прогона (или с `BASE_DONE`/`BASE_NS`).

## Gotchas

- ГРЯЗНОЕ дерево недопустимо: audit пересоздаёт FUNCTION_QUEUE.md — чужие
  незакоммиченные правки смешаются с доказательством, md5-сверка даст ложный
  вердикт. Сначала добейся porcelain=0.
- Между A и B дерево НЕ должно меняться (иначе cmp честно покажет расхождение).
- Python-зеркало `scripts/audit_functions.py` — DIVERGED от Rust writer
  (WARNING B249 в `scripts/audit_functions.py:5-9` и CONVENTIONS §11): канон =
  Rust-подкоманда; python-скрипт доказательством НЕ является.
- `--root .` и `--root ..` — РАЗНЫЕ cwd при ОДИНАКОВОМ корне проекта; путать
  нельзя (рецепт gates.sh это уже развёл).
- Sort-порядок очереди (1..N без пропусков) — часть stdout; при провале
  audit чинить очередь, а не «принимать как есть».