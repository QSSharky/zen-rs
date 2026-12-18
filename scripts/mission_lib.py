#!/usr/bin/env python3
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at http://mozilla.org/MPL/2.0/.
#
# Changed: clean-room tooling; no original code copied.
"""Общие примитивы скриптов миссии — единый источник истины (QA-раунд 5).

  canonical_name — точная реплика canonical_name (src/tools/mod.rs:184;
    CONVENTIONS §1): camel-split lower/digit→upper, АКРОНИМ-слияние,
    порядок слов. Копии в скриптах — класс инцидентов B269/B123 (ренейм);
    дублировать запрещено: импортировать отсюда.
  parse_queue — главная таблица FUNCTION_QUEUE.md: {Q-id: (имя, статус)}.

Импорт из скриптов: sys.path-бутстрап по __file__ (работает при запуске
из любого cwd и через симлинк):
  sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
  import mission_lib
"""
import pathlib
import re


def canonical_name(name: str) -> str:
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", name)
    s = re.sub(r"[^a-zA-Z0-9_]", "_", s)
    return s.lower().strip("_")


def parse_queue(queue_path) -> dict:
    """{Q-id: (имя, статус)} по главной таблице очереди (не Sorted)."""
    out = {}
    for l in pathlib.Path(queue_path).read_text(encoding="utf-8").splitlines():
        m = re.match(r"^\|\s*(Q\d+)\s*\|\s*([^|]+?)\s*\|\s*(NOT_STARTED|DONE)\s*\|", l)
        if m:
            out[m.group(1)] = (m.group(2).strip(), m.group(3))
    return out