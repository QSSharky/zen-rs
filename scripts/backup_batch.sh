#!/usr/bin/env bash
# backup_batch.sh — снапшот ДО первой правки батча (GOAL §3 правило R1).
# Usage: backup_batch.sh BNNN <path/to/module.rs>
# Копирует: 3 доковых файла + CONVENTIONS.md + модуль + его mod.rs (если есть).
set -euo pipefail
BATCH="${1:?usage: backup_batch.sh BNNN <module.rs>}"
MODULE="${2:?usage: backup_batch.sh BNNN <module.rs>}"
cd "$(dirname "$0")/.."
BK="/tmp/opencode/pre_${BATCH}_$(date +%Y%m%d_%H%M)"
mkdir -p "$BK"
for f in agent-docs/FUNCTION_QUEUE.md agent-docs/GOAL.md agent-docs/FINDINGS.md agent-docs/CONVENTIONS.md; do
  [ -f "$f" ] && cp "$f" "$BK/"
done
cp "$MODULE" "$BK/"
MODDIR="$(dirname "$MODULE")"
[ -f "$MODDIR/mod.rs" ] && cp "$MODDIR/mod.rs" "$BK/"
echo "BK: $BK ($(ls "$BK" | wc -l) files)"