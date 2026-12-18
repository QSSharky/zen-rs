# check-duplicates — скан дублей имён

Пользователь проверяет, что в крейте нет дублирующихся имён портов: режим по
умолчанию (весь root), self-test (встроенные фикстуры) и поимённая проверка
конкретных имён (новые порты батча).

## Sub-features

- `default`: скан всего root; последняя строка `Total duplicates: 0`.
- `self-test`: встроенные фикстуры; последняя строка содержит `ok`.
- `named`: `--check-function NAME` на каждое новое имя батча; hits-строка
  (INFO-уровень: `[DUP]=0` при similar-name < 1.00 — дублём НЕ считается).

## How to get to it (user POV)

- Из `REPO`: `./target/debug/rewritten-rust check-duplicates` (default root).
- `./target/debug/rewritten-rust check-duplicates --self-test`
- `./target/debug/rewritten-rust check-duplicates --check-function <имя>`
- Опции: `--root PATH`, `--check-functions N1,N2,...`.

## Driving it with shell

Preconditions:
- Бин собран (Doctor); дерево чистое (для достоверности hits-вывода).
- Имена новых портов батча известны (из дельты GOAL / FINDINGS).

Действия (рецепт gates.sh run_dup, :77-84):

1. Default:
   `./target/debug/rewritten-rust check-duplicates > "$RUN/dup-default.stdout.txt" 2>&1; echo "exit: $?" >> "$RUN/dup-default.stdout.txt"`
   → Ожидаемо: exit `0`; `tail -1` содержит `Total duplicates: 0`.
2. Self-test:
   `./target/debug/rewritten-rust check-duplicates --self-test 2>&1 | tail -1 | grep -q ok`
   → exit `0` (иначе self-test сломан).
3. Named (на каждое имя):
   `./target/debug/rewritten-rust check-duplicates --check-function <имя> 2>&1 | tail -1 > "$RUN/dup-<имя>.hits.txt"`
   → Ожидаемо: `[DUP]=0` (hits > 0 при similar-name < 1.00 — INFO, не провал).

## Gotchas

- GATE-ПОРЯДОК: check-duplicates запускается ПОСЛЕДНИМ (GOAL §4) — после всех
  правок доков и после check-network (тот сканирует только src/**/*.rs +
  Cargo.toml, не доки).
- `Total duplicates: 0` — именно последняя строка; grep по всему выводу может
  поймать промежуточные строки self-test-фикстур.
- Имя порта для `--check-function` — КАНОН (snake, mission_lib.canonical_name /
  tools/mod.rs:184); неверная форма даст 0 hits и ложный «чистый» вердикт
  (класс инцидентов B269/B123 — ренейм).
- Пример интерпретации hits (B270): `update_zap_list` hits=7 — порт +
  ПРЕЩЕСТВУЮЩАя строка status в TODO.md:2214 + similar-name < 1.00 — это НЕ
  дубли; [DUP]=0 означает чистоту.