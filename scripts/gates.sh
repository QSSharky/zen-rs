#!/usr/bin/env bash
# gates.sh — механическая цепочка гейтов GOAL §4 (решение пользователя 2026-12-18, R8).
# Прогоняет МЕХАНИЧЕСКУЮ часть врат и печатает PASS/FAIL-таблицу против baseline'ов.
# Сужденческие гейты (композиция, квирки, проба) остаются Manual.
#
# Usage:
#   gates.sh quick            fmt --check + check + clippy (счётчики против baseline)
#   gates.sh audit            аудит ×2 byte-identical + DONE/NS + md5 очереди
#   gates.sh net              check-network + --self-test
#   gates.sh dup [имена...]   check-duplicates default + --self-test + --check-function
#   gates.sh originals        чистота оригиналов (porcelain tracked + diff)
#   gates.sh tests [бин...]   cargo test --offline по ИМЕНАМ новых бинов (практика C)
#   gates.sh deps             cargo audit --no-fetch + cargo deny check
#   gates.sh progress         compare-progress (exit 0 + сводка покрытия)
#   gates.sh full             quick + audit + net + dup + originals
# Baseline-переменные (env): BASE_CHECK=124 BASE_CLIPPY=196 BASE_EQOP=2
# (B266 raise +4: ambiguous-glob re-exports — канон-имена shown/render_panel/
#  render_top_button/render_footer коллидируют с glob-экспортами media/search;
#  достижимы модульным путём zen::library::sections::space_routing::<name>, B317.)
set -uo pipefail
cd "$(dirname "$0")/.."
REPO="$(pwd)"
OUTER="$(cd .. && pwd)"
BIN="$REPO/target/debug/rewritten-rust"
MODE="${1:?usage: gates.sh quick|audit|net|dup|originals|tests|deps|progress|full [args]}"
shift || true
BASE_CHECK="${BASE_CHECK:-124}"
BASE_CLIPPY="${BASE_CLIPPY:-196}"
BASE_EQOP="${BASE_EQOP:-2}"
FAILS=0
pass() { echo "PASS $1"; }
fail() { echo "FAIL $1"; FAILS=$((FAILS+1)); }

run_quick() {
  if cargo fmt --check >/dev/null 2>&1; then pass "fmt --check"; else fail "fmt --check (запустить cargo fmt)"; fi
  local n; n=$(cargo check --offline 2>&1 | grep -cE "^warning")
  [ "$n" = "$BASE_CHECK" ] && pass "check warnings $n = baseline $BASE_CHECK" || fail "check warnings $n != $BASE_CHECK"
  # clippy один раз (раньше три прогона — медленно); счётчики из кэша вывода.
  local clippy_out; clippy_out=$(cargo clippy --offline 2>&1)
  local summ; summ=$(echo "$clippy_out" | grep -oE "generated [0-9]+ warnings" | grep -oE "[0-9]+" | head -1)
  local eqop; eqop=$(echo "$clippy_out" | grep -cE "^error: equal expressions")
  if [ "${summ:-0}" = "$BASE_CLIPPY" ] && [ "$eqop" = "$BASE_EQOP" ]; then
    pass "clippy lib-summary $summ = $BASE_CLIPPY; eq_op $eqop = $BASE_EQOP"
  else
    fail "clippy summary ${summ:-?} != $BASE_CLIPPY; eq_op $eqop != $BASE_EQOP"
  fi
}

run_audit() {
  command -v cargo >/dev/null || { fail "cargo отсутствует"; return; }
  # Build-фейл => аудит по устаревшему бину — прерываем режим.
  cargo build --offline >/dev/null 2>&1 && pass "build --offline" || { fail "build --offline"; return; }
  local A=/tmp/opencode/gates_audit_A.txt B=/tmp/opencode/gates_audit_B.txt
  local QA=/tmp/opencode/gates_queue_A.md QB=/tmp/opencode/gates_queue_B.md
  ( cd "$OUTER" && "$BIN" audit-functions --root . ) > "$A" 2>&1; local ra=$?
  cp agent-docs/FUNCTION_QUEUE.md "$QA"
  ( "$BIN" audit-functions --root .. ) > "$B" 2>&1; local rb=$?
  cp agent-docs/FUNCTION_QUEUE.md "$QB"
  [ $ra -eq 0 ] && pass "audit A exit 0" || fail "audit A exit $ra"
  [ $rb -eq 0 ] && pass "audit B exit 0" || fail "audit B exit $rb"
  cmp -s "$A" "$B" && pass "audit stdout A==B" || fail "audit stdout A!=B"
  cmp -s "$QA" "$QB" && pass "queue A==B" || fail "queue A!=B"
  local dline; dline=$(grep -oE "DONE=[0-9]+ NOT_STARTED=[0-9]+" "$A" | head -1)
  echo "$dline"
  # Опциональная сверка счётчиков (env BASE_DONE/BASE_NS) — по умолчанию info.
  if [ -n "${BASE_DONE:-}" ]; then
    echo "$dline" | grep -q "DONE=$BASE_DONE " && pass "DONE=$BASE_DONE" || fail "DONE != $BASE_DONE ($dline)"
  fi
  if [ -n "${BASE_NS:-}" ]; then
    echo "$dline" | grep -q "NOT_STARTED=$BASE_NS" && pass "NS=$BASE_NS" || fail "NS != $BASE_NS ($dline)"
  fi
  echo "queue md5: $(md5sum agent-docs/FUNCTION_QUEUE.md | cut -c1-8)"
}

run_net() {
  "$BIN" check-network >/dev/null 2>&1 && pass "check-network exit 0" || fail "check-network"
  "$BIN" check-network --self-test 2>&1 | tail -1 | grep -q "ok" && pass "network self-test" || fail "network self-test"
}

run_dup() {
  "$BIN" check-duplicates 2>&1 | tail -1 | grep -q "Total duplicates: 0" && pass "dup default 0" || fail "dup default"
  "$BIN" check-duplicates --self-test 2>&1 | tail -1 | grep -q "ok" && pass "dup self-test" || fail "dup self-test"
  for n in "$@"; do
    local hits; hits=$("$BIN" check-duplicates --check-function "$n" 2>&1 | tail -1)
    echo "INFO dup --check-function $n: $hits"
  done
}

run_originals() {
  local t d
  t=$( cd "$OUTER" && git status --porcelain | grep -v '^??' | wc -l )
  d=$( cd "$OUTER" && git diff --stat | wc -l )
  [ "$t" = "0" ] && [ "$d" = "0" ] && pass "originals 0/0 (tracked $t, diff $d)" || fail "originals tracked $t diff $d"
}

run_tests() {
  if [ $# -eq 0 ]; then fail "tests: укажите имена бинов (практика C)"; return; fi
  local args=(); for b in "$@"; do args+=(--test "$b"); done
  # Кэш вывода + проверка FAILED: иначе при нескольких мишенях «ok» одной
  # мишены маскировал бы «FAILED» другой (ложный PASS).
  local out; out=$(cargo test --offline "${args[@]}" 2>&1)
  if echo "$out" | grep -qE "test result: ok" && ! echo "$out" | grep -qE "test result: FAILED"; then
    pass "tests поимённо (${*})"
  else
    fail "tests поимённо (${*})"
    echo "$out" | grep -E "test result:|error" | head -5
  fi
}

run_deps() {
  # GOAL §4: cargo audit --no-fetch + cargo deny (исключения из --offline).
  if cargo audit --no-fetch >/dev/null 2>&1; then pass "cargo audit --no-fetch"; else fail "cargo audit --no-fetch"; fi
  if cargo deny check >/dev/null 2>&1; then pass "cargo deny check"; else fail "cargo deny check"; fi
}

run_progress() {
  # compare-progress = БИНАРНАЯ подкоманда, из КОРНЯ проекта, БЕЗ --root
  # (конвенция GOAL §4; legacy python-зеркало архивировано — scripts/archive/compare_progress.py).
  local out; out=$( cd "$OUTER" && "$REPO/target/debug/rewritten-rust" compare-progress 2>&1 )
  local rc=$?
  echo "$out" | grep -E "Прогресс:|Осталось|Подтверждено" | head -4
  [ $rc -eq 0 ] && pass "compare-progress exit 0" || fail "compare-progress exit $rc"
  if [ -n "${BASE_DONE:-}" ]; then
    echo "$out" | grep -q "DONE=$BASE_DONE " && pass "DONE=$BASE_DONE" || fail "DONE != $BASE_DONE"
  fi
}

case "$MODE" in
  quick) run_quick ;;
  audit) run_audit ;;
  net) run_net ;;
  dup) run_dup "$@" ;;
  originals) run_originals ;;
  tests) run_tests "$@" ;;
  deps) run_deps ;;
  progress) run_progress ;;
  full) run_quick; run_audit; run_net; run_dup "$@"; run_originals ;;
  *) echo "unknown mode: $MODE"; exit 2 ;;
esac
echo "== gates $MODE: FAILS=$FAILS =="
[ "$FAILS" -eq 0 ]