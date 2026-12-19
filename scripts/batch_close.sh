#!/usr/bin/env bash
# batch_close.sh — механический хвост ЗАКРЫТИЯ батча (рычаг D, решение пользователя 2026-12-19).
# Usage: batch_close.sh BNNN <commit_msg_file>
#
# Шаги (жёсткий порядок):
#   1. символ-пречек commit-msg (batch_docs.py check --docs) — ДО git add;
#      нарушение = exit 1, НИЧЕГО не коммитится (жёсткое правило scriptcheck);
#   2. git add -A + git commit -F <msg>;
#   3. git fetch + rebase origin/main (origin уходит вперёд сайт-ботом);
#      конфликт = rebase --abort + exit 1 (локальный коммит сохранён);
#   4. git push (redact ghp_-токена в выводе);
#   5. сверка HEAD == origin/main (СВОЙ коммит; сайт-бот НЕ ждать — рычаг D);
#   6. generate_site.py --self-test + итоговый porcelain.
# Гейты (gates.sh, deepscan дифф, тесты) — ОТДЕЛЬНО и ДО этого скрипта.
set -uo pipefail
cd "$(dirname "$0")/.."
BATCH="${1:?usage: batch_close.sh BNNN <commit_msg_file>}"
MSG="${2:?usage: batch_close.sh BNNN <commit_msg_file>}"
if [ ! -f "$MSG" ]; then echo "FAIL: msg-файл не найден: $MSG"; exit 1; fi

echo "== $BATCH close 1/6: символ-пречек msg (ДО add) =="
python3 scripts/batch_docs.py check --docs "$MSG" || { echo "FAIL: символы; НИЧЕГО не закоммичено"; exit 1; }

echo "== $BATCH close 2/6: add + commit =="
git add -A
if ! git commit -F "$MSG" >/dev/null 2>&1; then echo "FAIL: commit"; exit 1; fi
git log -1 --format="commit %h: %s" | cut -c1-100

echo "== $BATCH close 3/6: fetch + rebase =="
git fetch origin 2>&1 | sed 's/ghp_[A-Za-z0-9]*/REDACTED/g' | tail -1
if ! git rebase origin/main >/dev/null 2>&1; then
  git rebase --abort >/dev/null 2>&1
  echo "FAIL: rebase-конфликт — разрулено вручную (коммит сохранён локально)"; exit 1
fi

echo "== $BATCH close 4/6: push (redact) =="
git push origin main 2>&1 | sed 's/ghp_[A-Za-z0-9]*/REDACTED/g' | tail -2

echo "== $BATCH close 5/6: HEAD==origin =="
H="$(git rev-parse HEAD)"; O="$(git rev-parse origin/main)"
if [ "$H" = "$O" ]; then echo "OK HEAD==origin: $H"; else echo "FAIL HEAD $H != origin $O"; exit 1; fi

echo "== $BATCH close 6/6: сайт-борд self-test =="
python3 scripts/generate_site.py --self-test 2>&1 | tail -1
echo "porcelain: $(git status --porcelain | wc -l)"
echo "== close $BATCH: OK =="