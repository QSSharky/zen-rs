#!/usr/bin/env python3
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at http://mozilla.org/MPL/2.0/.
#
# Changed: clean-room tooling; no original code copied.
"""Скан голов очереди с учётом реестров CONVENTIONS §8/§9 (GOAL §3 R7).

Читает FUNCTION_QUEUE.md (главная таблица + Sorted queue) и CONVENTIONS.md
(SKIP-реестр §8 + открытые швы §9), печатает топ-N non-skip голов с флагами:
  seam:<текст> — голова закрывает открытый шов (сильнейший аргумент композиции);
  skip         — голова в SKIP-реестре (показывается только с --all).
Колонки: ранг, Q-id, имя, исходный файл:строка, size, dom, ffi.

Usage:
  head_scan.py [--top N] [--all] [--conventions <путь>] [--queue <путь>]
"""
import argparse
import pathlib
import re
import sys

REPO = pathlib.Path(__file__).resolve().parent.parent
QUEUE = REPO / "agent-docs" / "FUNCTION_QUEUE.md"
CONV = REPO / "agent-docs" / "CONVENTIONS.md"


def parse_queue(queue_path: pathlib.Path):
    text = queue_path.read_text(encoding="utf-8")
    status = {}
    for l in text.splitlines():
        m = re.match(r"^\|\s*(Q\d+)\s*\|\s*([^|]+?)\s*\|\s*(NOT_STARTED|DONE)\s*\|", l)
        if m:
            status[m.group(1)] = (m.group(2).strip(), m.group(3))
    heads = []
    in_sorted = False
    for l in text.splitlines():
        if l.startswith("## Sorted queue"):
            in_sorted = True
            continue
        if in_sorted and l.startswith("## ") and "Sorted" not in l:
            break
        if not in_sorted:
            continue
        m = re.match(
            r"^\|\s*(\d+)\s*\|\s*(Q\d+)\s*\|\s*([^|]+?)\s*\|\s*([^|]+?)\s*\|\s*(\d+)\s*\|\s*([^|]+?)\s*\|\s*([^|]+?)\s*\|",
            l,
        )
        if m:
            heads.append({
                "rank": int(m.group(1)),
                "q": m.group(2),
                "name": m.group(3).strip(),
                "orig": m.group(4).strip(),
                "size": int(m.group(5)),
                "dom": m.group(6).strip(),
                "ffi": m.group(7).strip(),
            })
    return status, heads


def parse_conventions(conv_path: pathlib.Path):
    if not conv_path.exists():
        return set(), {}
    text = conv_path.read_text(encoding="utf-8")
    skips = set()
    seams = {}
    section = None
    for l in text.splitlines():
        if l.startswith("## "):
            if "SKIP-РЕЕСТР" in l:
                section = "skip"
            elif "РЕЕСТР ОТКРЫТЫХ ШВОВ" in l:
                section = "seams"
            else:
                section = None
            continue
        if l.startswith("Закрытые"):
            section = "closed"
            continue
        if section == "skip":
            m = re.match(r"^\|\s*(Q\d+)\s*\|", l)
            if m:
                skips.add(m.group(1))
        elif section == "seams":
            m = re.match(r"^\|\s*(Q\d+)\s*\|\s*([^|]+?)\s*\|", l)
            if m and m.group(1) not in seams:
                seams[m.group(1)] = m.group(2).strip()
    return skips, seams


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--top", type=int, default=12)
    ap.add_argument("--all", action="store_true", help="показывать и skip-головы")
    ap.add_argument("--conventions", default=str(CONV))
    ap.add_argument("--queue", default=str(QUEUE))
    args = ap.parse_args()

    status, heads = parse_queue(pathlib.Path(args.queue))
    skips, seams = parse_conventions(pathlib.Path(args.conventions))
    ns_total = sum(1 for _, st in status.values() if st == "NOT_STARTED")
    print(f"очередь: NS {ns_total}; skip-реестр: {len(skips)}; открытых швов: {len(seams)}")
    shown = 0
    for h in heads:
        st = status.get(h["q"], ("?", "DONE"))[1]
        if st != "NOT_STARTED":
            continue
        is_skip = h["q"] in skips
        if is_skip and not args.all:
            continue
        flags = []
        if is_skip:
            flags.append("skip")
        if h["q"] in seams:
            flags.append(f"seam:{seams[h['q']][:28]}")
        # Разделение файл:строка ДО усечения — иначе хвост «:723» рвётся на
        # границе ширины (инцидент QA-раунда 4: «...mjs:7 :723»).
        if ":" in h["orig"]:
            orig_file, orig_line = h["orig"].rsplit(":", 1)
        else:
            orig_file, orig_line = h["orig"], "?"
        print(f"#{h['rank']:>3} {h['q']} {h['name'][:26]:<26} {orig_file[-30:]:<30} "
              f":{orig_line:<5} s{h['size']:<3} {' '.join(flags)}")
        shown += 1
        if shown >= args.top:
            break
    if shown == 0:
        print("non-skip голов не найдено (или все выше --top)")
    return 0


if __name__ == "__main__":
    sys.exit(main())