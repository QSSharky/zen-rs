#!/usr/bin/env python3
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at http://mozilla.org/MPL/2.0/.
#
# Changed: clean-room tooling; no original code copied.
"""Канон-пре-чек имён порта (GOAL §3 правило R3, CONVENTIONS.md §1).

Точная реплика canonical_name (rewritten-rust/src/tools/mod.rs:184):
  re1 ([a-z0-9])([A-Z]) -> $1_$2 ; re2 [^a-zA-Z0-9_] -> _ ; lower ; trim '_'.
Акронимы НЕ делятся (последовательные capitals не матчат re1) — слияние.

Usage:
  canonical_precheck.py "<оригинал>" [имя-порта...]
  без имён — печатает канон-форму; с именами — сверяет (OK/MISS, exit 1 при MISS).

Примеры:
  canonical_precheck.py handleMouseMove handle_mouse_move
    canonical_name('handleMouseMove') = 'handle_mouse_move'
      'handle_mouse_move' OK
"""
import re
import sys


def canonical_name(name: str) -> str:
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", name)
    s = re.sub(r"[^a-zA-Z0-9_]", "_", s)
    return s.lower().strip("_")


def main(argv: list) -> int:
    if not argv:
        print("usage: canonical_precheck.py <original-name> [port-name...]")
        return 2
    canon = canonical_name(argv[0])
    print(f"canonical_name({argv[0]!r}) = {canon!r}")
    rc = 0
    for port in argv[1:]:
        if port == canon:
            print(f"  {port!r} OK")
        else:
            print(f"  {port!r} MISS — имя порта должно быть {canon!r}")
            rc = 1
    return rc


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))