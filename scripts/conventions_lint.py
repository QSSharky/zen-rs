#!/usr/bin/env python3
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at http://mozilla.org/MPL/2.0/.
#
# Changed: clean-room tooling; no original code copied.
"""Линт согласованности реестров CONVENTIONS.md с FUNCTION_QUEUE.md (R10).

Проверяет:
  §8 SKIP-реестр: каждый Q-id существует в очереди; статус — NOT_STARTED
    (DONE = устаревшая запись: функцию уже портировали — запись нужно обновить);
    имя в реестре совпадает с именем очереди (расхождение = WARN).
  §9 открытые швы: каждый Q-id существует; статус NOT_STARTED (DONE = «двигать
    в хронику»).

Usage: conventions_lint.py [--conventions <путь>] [--queue <путь>]
Exit: 0 чисто (WARN допустимы); 1 есть STALE-записи.
"""
import argparse
import pathlib
import re
import sys

REPO = pathlib.Path(__file__).resolve().parent.parent


def parse_queue(path: pathlib.Path):
    out = {}
    for l in path.read_text(encoding="utf-8").splitlines():
        m = re.match(r"^\|\s*(Q\d+)\s*\|\s*([^|]+?)\s*\|\s*(NOT_STARTED|DONE)\s*\|", l)
        if m:
            out[m.group(1)] = (m.group(2).strip(), m.group(3))
    return out


def parse_registry(text: str, section_marker: str, stop_prefix: str = None):
    """Возвращает [(q, name_or_seam)] из таблицы секции до следующего ## .
    stop_prefix — досрочная остановка (подсекция «Закрытые (хроника)»)."""
    rows = []
    inside = False
    for l in text.splitlines():
        if l.startswith("## "):
            inside = section_marker in l
            continue
        if stop_prefix and l.startswith(stop_prefix):
            inside = False
            continue
        if inside and l.startswith("|"):
            m = re.match(r"^\|\s*(Q\d+)\s*\|\s*([^|]+?)\s*\|", l)
            if m:
                rows.append((m.group(1), m.group(2).strip()))
    return rows


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--conventions", default=str(REPO / "agent-docs" / "CONVENTIONS.md"))
    ap.add_argument("--queue", default=str(REPO / "agent-docs" / "FUNCTION_QUEUE.md"))
    args = ap.parse_args()
    conv = pathlib.Path(args.conventions).read_text(encoding="utf-8")
    queue = parse_queue(pathlib.Path(args.queue))

    errs, warns = [], []

    skip_rows = parse_registry(conv, "SKIP-РЕЕСТР")
    seen = set()
    for q, name in skip_rows:
        if q in seen:
            warns.append(f"§8: {q} дублируется")
            continue
        seen.add(q)
        if q not in queue:
            errs.append(f"§8: {q} ОТСУТСТВУЕТ в очереди")
            continue
        qname, st = queue[q]
        if st == "DONE":
            errs.append(f"§8: {q} {name} — уже DONE (устаревшая skip-запись)")
        elif qname != name and not qname.startswith(name[:8]):
            warns.append(f"§8: {q} имя «{name}» != очередь «{qname}»")
    print(f"§8 SKIP: проверено {len(seen)} записей")

    seam_rows = parse_registry(conv, "РЕЕСТР ОТКРЫТЫХ ШВОВ", stop_prefix="Закрытые")
    seam_seen = set()
    for q, seam in seam_rows:
        if q in seam_seen:
            warns.append(f"§9: {q} дублируется")
            continue
        seam_seen.add(q)
        if q not in queue:
            errs.append(f"§9: {q} ОТСУТСТВУЕТ в очереди")
            continue
        qname, st = queue[q]
        if st == "DONE":
            errs.append(f"§9: {q} {seam[:30]} — уже DONE (двигать строку в хронику)")
    print(f"§9 швы: проверено {len(seam_seen)} записей")

    for w in warns:
        print("WARN", w)
    for e in errs:
        print("STALE", e)
    if errs:
        print(f"LINT FAIL: {len(errs)} устаревших записей, {len(warns)} warn")
        return 1
    print(f"LINT OK: {len(warns)} warn, stale 0")
    return 0


if __name__ == "__main__":
    sys.exit(main())