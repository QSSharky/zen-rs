#!/usr/bin/env python3
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at http://mozilla.org/MPL/2.0/.
#
# Changed: clean-room tooling; no original code copied.
"""batch_docs.py — single-source рендер доковой фазы батча (рычаг A, решение 2026-12-19).

Из ОДНОГО мета-файла (JSON) рендерит ТРИ текста об одних и тех же фактах:
  1. запись FINDINGS.md (секция «## BNNN ...», append в конец);
  2. дельту GOAL.md (одна строка «Дельта BNNN ...», вставка ПЕРЕД строкой
     максимального существующего номера — хвост дельт в обратном порядке);
  3. commit-msg (тема + 5 абзацев, файл на выбор);
+ обновляет метку §1 GOAL («B001–BNNN завершены», ПЕРВОЕ вхождение = §1).

Плюс режим check (рычаг G — символ-пречек ДО записи/коммита):
  - fusion: склейка кириллицы с латиницей в одном слове (adjacency-regex);
  - нотация: вызов deepscan.py (CODE-набор по умолчанию, --docs для доков).
ЖЁСТКОЕ правило: check запускается ДО git add (batch_close.sh); нарушение =
exit 1, ничего не коммитится.

Usage:
  batch_docs.py render --meta <file.json> [--msg-out <file>] [--dry-run]
  batch_docs.py check [--docs] <file>...

Схема мета-JSON (поля):
  batch, date, title, mode (опц., деф. «continuous-режим /goal»),
  functions: [{qid, name, line, size}],
  done: [old, new], ns: [old, new], queue_md5: [old, new],
  probe (строка-заголовок квирков), cluster, reuse (опц.), ports,
  quirks: [строки], tests, rejected (опц.),
  gates: {quick, tests: [old, new], audit, deps_net, deepscan, fusion,
          dup, originals, cp, cp_note, backup, process},
  questions, marker (опц. override; деф. «B001–BNNN завершены»).

Пример мета — scripts/batch_meta.example.json (данные закрытого батча B337).
"""
from __future__ import annotations

import argparse
import json
import pathlib
import re
import subprocess
import sys

REPO = pathlib.Path(__file__).resolve().parent.parent
GOAL = REPO / "agent-docs" / "GOAL.md"
FINDINGS = REPO / "agent-docs" / "FINDINGS.md"

FUSION_RE = re.compile(r"[а-яА-ЯёЁ][a-zA-Z]|[a-zA-Z][а-яА-ЯёЁ]")
MARKER_RE = re.compile(r"B001–B\d{3} завершены")
DELTA_RE = re.compile(r"^Дельта B(\d{3}) ")

REQUIRED = ("batch", "date", "title", "functions", "done", "ns", "queue_md5",
            "probe", "cluster", "ports", "quirks", "tests", "gates", "questions")
GATES_REQUIRED = ("quick", "tests", "audit", "deps_net", "deepscan", "fusion",
                  "dup", "originals", "cp", "cp_note", "backup", "process")


def load_meta(path: pathlib.Path) -> dict:
    meta = json.loads(path.read_text(encoding="utf-8"))
    missing = [k for k in REQUIRED if k not in meta]
    gates = meta.get("gates", {})
    missing += [f"gates.{k}" for k in GATES_REQUIRED if k not in gates]
    if missing:
        print(f"ОШИБКА мета: отсутствуют поля: {', '.join(missing)}")
        sys.exit(2)
    if not meta["functions"]:
        print("ОШИБКА мета: functions пуст")
        sys.exit(2)
    for key in ("done", "ns", "queue_md5"):
        if len(meta[key]) != 2:
            print(f"ОШИБКА мета: {key} должен быть парой [old, new]")
            sys.exit(2)
    if len(gates["tests"]) != 2:
        print("ОШИБКА мета: gates.tests должен быть парой [old, new]")
        sys.exit(2)
    return meta


def warn_qids(meta: dict) -> None:
    """Мягкая валидация: QID присутствует в очереди (mission_lib — единый источник)."""
    try:
        sys.path.insert(0, str(REPO / "scripts"))
        import mission_lib
        queue = mission_lib.parse_queue(REPO / "agent-docs" / "FUNCTION_QUEUE.md")
    except Exception as exc:  # валидация мягкая — не блокируем рендер
        print(f"ПРЕДУПРЕЖДЕНИЕ: очередь не прочитана ({exc})")
        return
    rows = queue.get("rows", queue) if isinstance(queue, dict) else queue
    known = set()
    if isinstance(rows, dict):
        known = {str(k) for k in rows}
    elif isinstance(rows, list):
        for r in rows:
            if isinstance(r, dict) and "qid" in r:
                known.add(str(r["qid"]))
    if not known:
        return
    for f in meta["functions"]:
        if str(f["qid"]) not in known:
            print(f"ПРЕДУПРЕЖДЕНИЕ: {f['qid']} не найден в очереди")


def fn_list(meta: dict, sep: str = " + ") -> str:
    return sep.join(f"{f['qid']} {f['name']}" for f in meta["functions"])


def marker_of(meta: dict) -> str:
    return meta.get("marker") or f"B001–{meta['batch']} завершены"


def render_findings(meta: dict) -> str:
    g = meta["gates"]
    lines = [
        f"## {meta['batch']} ({meta['date']}): {fn_list(meta)} — "
        f"{meta['title']}, DONE {meta['done'][0]}→{meta['done'][1]}",
        f"- **Порты**: {meta['ports']}",
    ]
    if meta.get("reuse"):
        lines.append(f"- **REUSE**: {meta['reuse']}")
    lines += [
        f"- **Квирки** (проба {meta['probe']}): " + "; ".join(meta["quirks"]),
        f"- **Аудит**: {g['audit']}; {g['deps_net']}; {g['deepscan']}; "
        f"{g['fusion']}; {g['dup']}; {g['originals']}.",
        f"- **cp-дельта**: {g['cp']} — {g['cp_note']}",
        f"- **Бэкап**: {g['backup']}",
        f"- **Процесс**: {g['process']}",
        f"- **Метка GOAL §1**: обновлена на «{marker_of(meta)}» (порт-батч).",
    ]
    if meta.get("rejected"):
        lines.append(f"- **ОТКЛОНЕНЫ в файле**: {meta['rejected']}")
    lines.append(f"- **QUESTIONS**: {meta['questions']}")
    return "\n".join(lines) + "\n"


def render_delta(meta: dict) -> str:
    g = meta["gates"]
    mode = meta.get("mode", "continuous-режим /goal")
    parts = [
        f"Дельта {meta['batch']} ({meta['date']} — {fn_list(meta)}, {mode}): ",
        meta["cluster"], " ", meta["ports"],
        f" Квирки (проба {meta['probe']}): " + "; ".join(meta["quirks"]),
        f"; аудит: {g['audit']}",
        f"; врата: {g['quick']}",
        f"; тесты {g['tests'][0]}→{g['tests'][1]}/0",
        f"; {g['deps_net']}; {g['deepscan']}; {g['fusion']}; {g['dup']}; {g['originals']}",
        f"; cp {g['cp']} — {g['cp_note']}",
        f"; бэкап {g['backup']}",
        f"; {g['process']}",
    ]
    if meta.get("rejected"):
        parts.append(f" ОТКЛОНЕНЫ: {meta['rejected']}")
    parts.append(f" QUESTIONS: {meta['questions']}")
    parts.append(f" Метка §1 -> «{marker_of(meta)}».")
    return "".join(parts)


def render_commit(meta: dict) -> str:
    g = meta["gates"]
    paras = [
        f"{meta['batch']}: {fn_list(meta)} — {meta['title']} — "
        f"DONE {meta['done'][0]}→{meta['done'][1]}",
        "",
        meta["cluster"],
        "",
        meta["ports"],
        "",
        f"Квирки (проба {meta['probe']}): " + "; ".join(meta["quirks"]),
        "",
        meta["tests"],
        "",
        f"Врата: {g['quick']}; {g['audit']}; тесты {g['tests'][0]}→{g['tests'][1]}/0; "
        f"{g['deps_net']}; {g['deepscan']}; {g['fusion']}; {g['dup']}; {g['originals']}; "
        f"cp {g['cp']} — {g['cp_note']}; бэкап {g['backup']}; {g['process']} "
        f"Метка §1 → «{marker_of(meta)}». Детали — FINDINGS «{meta['batch']}».",
    ]
    return "\n".join(paras) + "\n"


def apply_docs(meta: dict, msg_out: pathlib.Path, dry_run: bool) -> int:
    warn_qids(meta)
    findings = render_findings(meta)
    delta = render_delta(meta)
    commit = render_commit(meta)

    # Проверка символов ВСЕХ трёх текстов ДО записи (рычаг G).
    for name, text in (("FINDINGS", findings), ("GOAL-дельта", delta), ("commit-msg", commit)):
        fusion = FUSION_RE.findall(text)
        if fusion:
            print(f"ОШИБКА символов: {name} fusion x{len(fusion)}: {fusion[:8]}")
            return 1

    goal_text = GOAL.read_text(encoding="utf-8")
    marker = marker_of(meta)
    if not MARKER_RE.search(goal_text):
        print("ОШИБКА: метка §1 не найдена в GOAL.md")
        return 1
    goal_new = MARKER_RE.sub(marker, goal_text, count=1)
    # Вставка дельты ПЕРЕД строкой максимального номера (хвост в обратном порядке).
    lines = goal_new.splitlines(keepends=True)
    best_idx, best_num = None, -1
    for i, line in enumerate(lines):
        m = DELTA_RE.match(line)
        if m and int(m.group(1)) > best_num:
            best_num, best_idx = int(m.group(1)), i
    if best_idx is None:
        print("ОШИБКА: ни одной строки «Дельта BNNN» в GOAL.md")
        return 1
    lines.insert(best_idx, delta + "\n\n")
    goal_new = "".join(lines)

    if dry_run:
        print("=== DRY-RUN: FINDINGS ===")
        print(findings)
        print("=== DRY-RUN: GOAL-дельта ===")
        print(delta)
        print("=== DRY-RUN: commit-msg ===")
        print(commit)
        print(f"=== DRY-RUN: метка §1 -> «{marker}»; вставка ПЕРЕД «Дельта B{best_num:03d}» ===")
        return 0

    with open(FINDINGS, "a", encoding="utf-8") as fh:
        fh.write(findings)
    GOAL.write_text(goal_new, encoding="utf-8")
    msg_out.write_text(commit, encoding="utf-8")
    print(f"OK: FINDINGS append ({len(findings.splitlines())} строк); "
          f"GOAL дельта ПЕРЕД «Дельта B{best_num:03d}» + метка «{marker}»; "
          f"commit-msg: {msg_out}")
    return 0


def check_files(files: list, docs: bool) -> int:
    errs = 0
    for f in files:
        p = pathlib.Path(f)
        if not p.is_file():
            print(f"ОШИБКА: файл не найден: {f}")
            errs += 1
            continue
        text = p.read_text(encoding="utf-8", errors="replace")
        fusion = FUSION_RE.findall(text)
        if fusion:
            print(f"ОШИБКА fusion {f}: x{len(fusion)}: {fusion[:8]}")
            errs += 1
        else:
            print(f"fusion {f}: 0")
        deepscan = [sys.executable, str(REPO / "scripts" / "deepscan.py"), "--files", f]
        if docs:
            deepscan.insert(2, "--docs")
        rc = subprocess.run(deepscan, capture_output=True, text=True).returncode
        if rc != 0:
            print(f"ОШИБКА deepscan {f}: exit {rc}")
            errs += 1
    if errs:
        print(f"CHECK FAIL: {errs} нарушений")
        return 1
    print("CHECK OK: fusion 0; deepscan чисто")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("render", help="рендер трёх текстов из мета-JSON")
    r.add_argument("--meta", required=True)
    r.add_argument("--msg-out", default=None)
    r.add_argument("--dry-run", action="store_true")
    c = sub.add_parser("check", help="символ-пречек (fusion + deepscan) ДО git add")
    c.add_argument("--docs", action="store_true", help="DOCS-набор deepscan")
    c.add_argument("files", nargs="+")
    args = ap.parse_args()

    if args.cmd == "render":
        meta = load_meta(pathlib.Path(args.meta))
        batch = str(meta["batch"]).lower()
        msg_out = pathlib.Path(args.msg_out) if args.msg_out \
            else pathlib.Path(f"/tmp/opencode/{batch}_commit_msg.txt")
        return apply_docs(meta, msg_out, args.dry_run)
    return check_files(args.files, args.docs)


if __name__ == "__main__":
    sys.exit(main())