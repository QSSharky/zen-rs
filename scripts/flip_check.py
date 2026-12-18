#!/usr/bin/env python3
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at http://mozilla.org/MPL/2.0/.
#
# Changed: clean-room tooling; no original code copied.
"""Верификация флипов очереди против имён портов батча (гейт «ложный DONE=0»).

Сравнивает СТАРУЮ и НОВУЮ версию FUNCTION_QUEUE.md (статусы по Q-id), печатает
список флипов; для каждого NS→DONE проверяет, что имя порта батча (в snake-форме,
canonical_name от JS-имени) присутствует в списке --names либо в ADDED-строках
git diff --diff-ref. DOWN-флипы (DONE→NS) — отдельный список (регрессия).

Usage:
  flip_check.py <old_queue.md> <new_queue.md> (--names n1 n2... | --diff-ref <ref>)
Exit: 0 все флипы верифицированы; 1 есть непрошедшие.
"""
import argparse
import pathlib
import re
import subprocess
import sys

REPO = pathlib.Path(__file__).resolve().parent.parent


def canonical_name(name: str) -> str:
    """Точная реплика canonical_name (src/tools/mod.rs:184) — см. CONVENTIONS §1."""
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", name)
    s = re.sub(r"[^a-zA-Z0-9_]", "_", s)
    return s.lower().strip("_")


def parse_statuses(path: pathlib.Path):
    """{q: (name, status)} по главной таблице очереди."""
    out = {}
    for l in path.read_text(encoding="utf-8").splitlines():
        m = re.match(r"^\|\s*(Q\d+)\s*\|\s*([^|]+?)\s*\|\s*(NOT_STARTED|DONE)\s*\|", l)
        if m:
            out[m.group(1)] = (m.group(2).strip(), m.group(3))
    return out


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("old_queue")
    ap.add_argument("new_queue")
    ap.add_argument("--names", nargs="*", default=None, help="snake-имена портов батча")
    ap.add_argument("--diff-ref", default=None, help="git ref для извлечения ADDED pub fn имён")
    args = ap.parse_args()

    old = parse_statuses(pathlib.Path(args.old_queue))
    new = parse_statuses(pathlib.Path(args.new_queue))
    if not old or not new:
        print(f"FAIL: очереди пусты (old {len(old)}, new {len(new)})")
        return 1

    flips = []
    for q in sorted(set(old) & set(new)):
        if old[q][1] != new[q][1]:
            flips.append((q, new[q][0], old[q][1], new[q][1]))
    up = [f for f in flips if f[3] == "DONE"]
    down = [f for f in flips if f[3] == "NOT_STARTED"]

    # Имена портов батча.
    names = set(args.names or [])
    if not names and not args.diff_ref:
        print("ПРЕДУПРЕЖДЕНИЕ: не задан ни --names, ни --diff-ref — все up-флипы будут MISS")
    if args.diff_ref:
        diff = subprocess.run(
            ["git", "diff", args.diff_ref, "--", "src/"],
            capture_output=True, text=True, cwd=REPO,
        ).stdout
        for l in diff.splitlines():
            if l.startswith("+") and not l.startswith("+++"):
                m = re.search(r"pub fn (\w+)\s*\(", l)
                if m:
                    names.add(m.group(1))

    print(f"флипы: {len(flips)} (up {len(up)}, down {len(down)}); имён портов: {len(names)}")
    errs = []
    for q, name, o, n in up:
        snake = canonical_name(name)
        ok = snake in names or name in names
        print(f"  UP   {q} {name} -> {snake}: {'OK' if ok else 'MISS (имена нет в батче)'}")
        if not ok:
            errs.append(f"{q}: DONE-флип без порта {snake}")
    for q, name, o, n in down:
        print(f"  DOWN {q} {name}: {o} -> {n} (РЕГРЕССИЯ — проверить)")
        errs.append(f"{q}: down-флип")
    only_old = sorted(set(old) - set(new))
    only_new = sorted(set(new) - set(old))
    if only_old:
        print(f"  строки исчезли из новой очереди: {only_old}")
        errs.append(f"исчезли Q-id: {only_old}")
    if only_new:
        print(f"  новые строки: {only_new} (INFO)")

    if errs:
        print(f"FLIP CHECK FAIL: {len(errs)}")
        return 1
    print(f"FLIP CHECK OK: {len(up)} up-флипов верифицированы, down 0, ложный DONE=0")
    return 0


if __name__ == "__main__":
    sys.exit(main())