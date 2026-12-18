# compare-progress — покрытие миссии из корня проекта

Пользователь снимает метрику прогресса: доля портированных функций, остаток,
подтверждённый DONE-счётчик. Запускается ТОЛЬКО бинарной подкомандой из
workspace-корня (GOAL §2/§4).

## Sub-features

- `coverage`: строка `Прогресс:` с процентом и квинтетом счётчиков.
- `remaining`: строка `Осталось`.
- `confirmed`: строка `Подтверждено DONE=<n>`.
- `json`: машинально-читаемый формат (`--json`).
- `top`: срез самых крупных остатков (`--top N`).

## How to get to it (user POV)

- Из `OUTER` (workspace-корень): `rewritten-rust/target/debug/rewritten-rust compare-progress`.
- Опции: `--original PATH`, `--rewritten PATH`, `--top N`, `--json`.
- БЕЗ флага `--root` (иной контракт, чем у audit/check-*).

## Driving it with shell

Preconditions:
- Бин собран (Doctor); cwd = `OUTER`.

Действия (рецепт gates.sh run_progress, :113-120):

1. `cd "$OUTER" && rewritten-rust/target/debug/rewritten-rust compare-progress > "$RUN/progress.stdout.txt" 2>&1; echo "exit: $?" >> "$RUN/progress.stdout.txt"`
   → Ожидаемо: exit `0`; в выводе строки `Прогресс:`, `Осталось`, `Подтверждено`.
2. Сверка с baseline GOAL §6 на момент прогона (процент и квинтет
   счётчиков; текущий baseline: 2655/1342/97/1126/1517 = 50.55%,
   DONE=1108 — цифры устаревают после батчей, сверяйся с актуальной дельтой).
3. Опционально машинальный срез: `--json` в отдельный файл `$RUN/progress.json`.

## Gotchas

- ЗАПУСК НЕ ИЗ КОРНЯ даёт другие/нулевые числа (пути cwd-относительны) —
  инцидент QA-раунда 1: python-скрипт `compare_progress.py` в прогресс-режиме
  гейта дал 0/0. Гейт = ТОЛЬКО бинарная подкоманда из `OUTER`.
- `scripts/compare_progress.py` — legacy python-аналог (CONVENTIONS §11);
  другим инструментом не заменять, но и не смешивать: цифры могут расходиться.
- После батча метрика изменяется законно (порт +N) — «расхождение с прошлым
  прогоном» не баг; сверяйся с дельтой GOAL, а не с памятью.