#!/usr/bin/env python3
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at http://mozilla.org/MPL/2.0/.
#
# Changed: clean-room tooling; no original code copied.
"""Deepscan нотации (GOAL §4 гейт; CONVENTIONS §7).

Сканирует ТОЛЬКО ADDED-строки (git diff +) либо целые файлы (--files) на:
  - CJK (включая Hangul) — ЗАПРЕЩЕНЫ всегда;
  - Greek block (U+0370–U+03FF) — запрещены; исключение: устоявшаяся дельта
    в DOCS-наборе; исторические pi/lambda/alpha в legacy-доках флагуются
    как informational-шум (гейт — ADDED-строки diff-режима);
  - combining marks — запрещены;
  - не-ASCII символы вне устоявшегося набора (CODE-набор строгий, DOCS-набор
    шире — текущая инвентаризация HEAD-доков).

Usage:
  deepscan.py [--docs] [--paths <p>...] [--files <f>...] [--ref <git-ref>]
    --docs   использовать DOCS-набор (для agent-docs/); по умолчанию CODE-набор
    --paths  пути для git diff (по умолчанию: все изменения HEAD)
    --files  файлы сканировать целиком (не диффом)
    --ref    базовый ref диффа (по умолчанию HEAD)
Exit: 0 чисто; 1 найдены запрещённые/новые символы.
"""
import argparse
import collections
import pathlib
import subprocess
import sys
import unicodedata

REPO = pathlib.Path(__file__).resolve().parent.parent

# Устоявшийся набор КОДА (источник — инциденты/дельты B081–B270).
CODE_ESTABLISHED = set("—–→←∞×±≥≤«»−éü§") | {chr(c) for c in range(0x400, 0x500)}
# Дополнительно устоявшееся в ДОКАХ HEAD (полная инвентаризация 2026-12-18:
# GOAL.md/CONVENTIONS.md/FINDINGS.md + все архивы batch-заметок). Все литералы
# заданы \u-escape'ами, чтобы сам файл проходил CODE-скан (иначе deepscan
# флажит собственную таблицу наборов). Классы CJK/Hangul/combining и Greek
# (кроме устоявшейся дельты x319) остаются ЗАПРЕЩЕНЫ и в DOCS-режиме —
# инцидентный класс; исторические Greek-символы в legacy-доках флагуются
# нарочно: whole-file скан legacy = informational, гейт = ADDED-строки.
DOCS_EXTRA = {
    "\u2026",  # многоточие
    "\u2116",  # номер
    "\u2194", "\u21d2", "\u21d4", "\u27fa",  # стрелки
    "\u220c", "\u222a", "\u2248", "\u2261", "\u2260", "\u2208", "\u2286", "\u2287",
    "\u2259", "\u221a", "\u2218", "\u2213",  # математические операторы
    "\u0394",  # дельта (инциденты commit-msg/CONVENTIONS — устоявшаяся)
    "\u00b7", "\u00b0", "\u00b2", "\u00b3", "\u00bd", "\u00ac", "\u00df", "\u00e1",
    "\u2713", "\u2022",  # галочка, буллит
    "\U0001f600", "\U0001f389",  # эмодзи (исторические аномалии batch-заметок)
}


def is_cjk(ch: str) -> bool:
    o = ord(ch)
    return (0x3000 <= o <= 0x9FFF) or (0xAC00 <= o <= 0xD7AF) or (0x1100 <= o <= 0x11FF) \
        or (0x3040 <= o <= 0x30FF) or (0xF900 <= o <= 0xFAFF)


def is_greek(ch: str) -> bool:
    return 0x370 <= ord(ch) <= 0x3FF


def scan_text(label: str, text: str, established: set, errs: list) -> None:
    cps = collections.Counter(ch for ch in text if ord(ch) > 127)
    if not cps:
        print(f"{label}: ASCII-чисто")
        return
    cjk = [ch for ch in cps if is_cjk(ch)]
    greek_all = [ch for ch in cps if is_greek(ch)]
    # Greek из established (DOCS_EXTRA) — устоявшийся контекст HEAD, не запрещён;
    # в CODE-режиме Greek-символов в наборе нет, поэтому там запрещены все.
    greek = [ch for ch in greek_all if ch not in established]
    greek_est = [ch for ch in greek_all if ch in established]
    comb = [ch for ch in cps if unicodedata.combining(ch)]
    # Комбинирующие не попадают в NEW (иначе двойной репорт одного символа).
    unknown = [ch for ch in cps if ch not in established and not is_cjk(ch)
               and not is_greek(ch) and not unicodedata.combining(ch)]
    print(f"{label}: не-ASCII {sum(cps.values())} ({len(cps)} уникальных); "
          f"CJK {len(cjk)}; Greek {len(greek)}; combining {len(comb)}; новых {len(unknown)}")
    if greek_est:
        print("  Greek established (контекст HEAD): "
              + ", ".join(f"U+{ord(ch):04X} x{cps[ch]}" for ch in greek_est))
    for name, group in (("CJK", cjk), ("GREEK", greek), ("COMBINING", comb), ("NEW", unknown)):
        for ch in group:
            o = ord(ch)
            print(f"  ЗАПРЕТ {name}: U+{o:04X} {unicodedata.name(ch, '?')} ×{cps[ch]}")
            errs.append(f"{label}: {name} U+{o:04X}")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--docs", action="store_true")
    ap.add_argument("--paths", nargs="*", default=None)
    ap.add_argument("--files", nargs="*", default=None)
    ap.add_argument("--ref", default="HEAD")
    args = ap.parse_args()

    established = CODE_ESTABLISHED | (DOCS_EXTRA if args.docs else set())
    errs: list = []

    if args.files:
        for f in args.files:
            p = pathlib.Path(f)
            if not p.is_file():
                print(f"ОШИБКА: файл не найден: {f}")
                errs.append(f"missing file {f}")
                continue
            scan_text(f, p.read_text(encoding="utf-8", errors="replace"), established, errs)
    if args.paths is not None or not args.files:
        cmd = ["git", "diff", args.ref, "--"] + (args.paths or [])
        proc = subprocess.run(cmd, capture_output=True, text=True, cwd=REPO)
        if proc.returncode != 0:
            # Иначе опечатка в --ref молча давала бы «ADDED-строк нет» + exit 0.
            print(f"ОШИБКА: git diff failed (ref={args.ref}): {proc.stderr.strip()[:200]}")
            errs.append(f"git diff ref {args.ref}")
        diff = proc.stdout
        added = "\n".join(
            l[1:] for l in diff.splitlines()
            if l.startswith("+") and not l.startswith("+++")
        )
        if added.strip():
            scan_text(f"diff {args.ref} ADDED ({' '.join(args.paths) if args.paths else 'all'})",
                      added, established, errs)
        else:
            print(f"diff {args.ref}: ADDED-строк нет")

    if errs:
        print(f"DEEPSCAN FAIL: {len(errs)} нарушений")
        return 1
    print("DEEPSCAN OK: CJK 0; Greek 0; combining 0; новых символов нет")
    return 0


if __name__ == "__main__":
    sys.exit(main())