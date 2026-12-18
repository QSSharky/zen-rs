# check-network — zero-transmission постатус

Пользователь доказывает, что портированный код не несёт сетевых передач
(post-state анализ): скан `src/**/*.rs` + `Cargo.toml` на сетевые примитивы,
плюс встроенный self-test на фикстурах-нарушителях.

## Sub-features

- `default`: скан root по умолчанию; exit `0` = нарушений нет.
- `self-test`: фикстуры-нарушители должны быть найдены; последняя строка
  содержит `ok`; exit `0`.
- `violations`: счётчик нарушений в выводе (ожидалось `violations: 0`).

## How to get to it (user POV)

- Из `REPO`: `./target/debug/rewritten-rust check-network`.
- `./target/debug/rewritten-rust check-network --self-test`.
- Опции: `--root PATH`.

## Driving it with shell

Preconditions:
- Бин собран (Doctor).

Действия (рецепт gates.sh run_net, :72-75):

1. Default:
   `./target/debug/rewritten-rust check-network > "$RUN/net-default.stdout.txt" 2>&1; echo "exit: $?" >> "$RUN/net-default.stdout.txt"`
   → Ожидаемо: exit `0`.
2. Self-test:
   `./target/debug/rewritten-rust check-network --self-test 2>&1 | tail -1 | grep -q ok`
   → exit `0`.

## Gotchas

- Скан НЕ покрывает доки (только src/**/*.rs + Cargo.toml) — поэтому в
  автопайплайне check-network стоит ПЕРЕД доко-чувствительным
  check-duplicates (GOAL §4); в verify-all он 4-й/последний шаг.
- exit `2` = usage или провал self-test (не «нарушения»); exit `1` в этом
  подкоманде не ожидается по рецепту.
- Сетевые примитивы в ТЕСТАХ и тулинге допустимы по миссии — скан целится в
  портированный src; «нарушение» в тестах = смотреть, что именно флагится,
  прежде чем чинить.
- GOAL §8 (zero-transmission постатус) — источник правила, не выводить
  заново.