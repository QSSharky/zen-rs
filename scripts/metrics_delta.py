#!/usr/bin/env python3
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at http://mozilla.org/MPL/2.0/.
#
# Changed: clean-room tooling; no original code copied.
"""Авто-транскрипция чисел дельты GOAL из выводов гейтов (GOAL §3 правило R4).

Usage: metrics_delta.py BNNN [--audit <file>] [--fulltest <file>]
                       [--gates <file>] [--dir <dir>]
  BNNN        — номер батча (271 или b271)
  --audit     — явный путь к артефакту аудита (приоритет над фикс. именем)
  --fulltest  — явный путь к лог-файлу полного сьют (приоритет над фикс. именем)
  --gates     — (опц.) вывод compare-progress + check + clippy (явный путь)
  --dir       — каталог артефактов с фикс. именами (по умолчанию /tmp/opencode):
    bNNN_audit_A.txt   — аудит ×2 (DONE/NS/rows/unique_names/cp/batch_plan)
    bNNN_fulltest.log  — полный сьют (passed/failed/bins/EXIT)
  Неизвестный аргумент — ОШИБКА в stderr + exit 2 (молчаливый пропуск запрещён).
  Печатает численный блок: ТЕКУЩИЕ значения + baseline-строку GOAL.md (старые)
  для сборки дельты «old→new». Недостающие источники анонсируются в stderr
  (ПРЕДУПРЕЖДЕНИЕ) и помечаются «???» в выводе — деградация видимая (C6).
"""
import hashlib
import pathlib
import re
import sys

REPO = pathlib.Path(__file__).resolve().parent.parent


def read(path: pathlib.Path, label: str) -> str:
    if not path.exists():
        print(f"ПРЕДУПРЕЖДЕНИЕ ({label}): источник не найден: {path}", file=sys.stderr)
        return ""
    try:
        return path.read_text(encoding="utf-8", errors="replace")
    except OSError as e:
        print(f"ПРЕДУПРЕЖДЕНИЕ ({label}): ошибка чтения {path}: {e}", file=sys.stderr)
        return ""


def main(argv: list) -> int:
    if not argv:
        print(__doc__)
        return 2
    batch = argv[0].lower().lstrip("b")
    gates_file = None
    audit_file = None
    fulltest_file = None
    directory = pathlib.Path("/tmp/opencode")
    args = argv[1:]
    i = 0
    while i < len(args):
        if args[i] in ("--gates", "--audit", "--fulltest", "--dir") and i + 1 < len(args):
            if args[i] == "--gates":
                gates_file = args[i + 1]
            elif args[i] == "--audit":
                audit_file = args[i + 1]
            elif args[i] == "--fulltest":
                fulltest_file = args[i + 1]
            else:
                directory = pathlib.Path(args[i + 1])
            i += 2
        else:
            print(f"ОШИБКА: неизвестный или незавершённый аргумент: {args[i]!r}", file=sys.stderr)
            print(__doc__)
            return 2

    audit_path = pathlib.Path(audit_file) if audit_file else directory / f"b{batch}_audit_A.txt"
    fulltest_path = (pathlib.Path(fulltest_file) if fulltest_file
                     else directory / f"b{batch}_fulltest.log")
    audit = read(audit_path, "audit")
    fulltest = read(fulltest_path, "fulltest")
    gates = read(pathlib.Path(gates_file), "gates") if gates_file else ""

    print(f"=== МЕТРИКИ B{batch} (авто-транскрипция) ===")

    # Очередь: md5 + DONE/NS + batch_plan.
    queue = REPO / "agent-docs" / "FUNCTION_QUEUE.md"
    qtext = read(queue, "queue")
    md5 = hashlib.md5(qtext.encode("utf-8")).hexdigest()[:8] if qtext else "???"
    print(f"queue md5 (8): {md5}")
    m = re.search(r"DONE=(\d+) NOT_STARTED=(\d+)", audit)
    print(f"DONE/NS (audit): {m.group(1) if m else '???'}/{m.group(2) if m else '???'}")
    m = re.search(r"unique_names=(\d+).*rewritten_names_cp=(\d+)", audit)
    if m:
        print(f"cp-квинтет (total/cp): {m.group(1)}/{m.group(2)}")
    m = re.search(r"batch_plan=.*easy_tiny=(\d+) easy_small=(\d+) medium=(\d+) complex=(\d+)", audit)
    if m:
        easy = int(m.group(1)) + int(m.group(2))
        print(f"batch_plan: easy={easy} medium={m.group(3)} complex={m.group(4)}")

    # Полный сьют.
    passed = sum(int(x) for x in re.findall(r"test result: ok\. (\d+) passed", fulltest))
    failed = sum(int(x) for x in re.findall(r"test result: ok\. \d+ passed; (\d+) failed", fulltest))
    bins = len(re.findall(r"test result:", fulltest))
    exit_line = re.search(r"SUITE EXIT: (\d+)", fulltest)
    print(f"тесты: {passed}/{failed} ({bins} бинов; SUITE EXIT {exit_line.group(1) if exit_line else '???'})")

    # compare-progress (если сохранён в gates-файл).
    m = re.search(r"Прямых совпадений имен:\s*(\d+)", gates)
    direct = m.group(1) if m else "???"
    m = re.search(r"Совпадений \(нормализация имён\):\s*(\d+)", gates)
    norm = m.group(1) if m else "???"
    m = re.search(r"Осталось переписать:\s*(\d+)", gates)
    rest = m.group(1) if m else "???"
    m = re.search(r"Прогресс:\s*([\d.]+%)", gates)
    pct = m.group(1) if m else "???"
    m = re.search(r"rewritten_names_cp=(\d+)", audit)
    cp = m.group(1) if m else "???"
    m = re.search(r"unique_names=(\d+)", audit)
    total = m.group(1) if m else "???"
    print(f"cp-квинтет: {total}/{cp}/{direct}/{norm}/{rest} ({pct})")

    # Baseline-строка GOAL.md (старые значения для дельты old→new).
    goal = read(REPO / "agent-docs" / "GOAL.md", "goal")
    m = re.search(r"^Тесты .*", goal, re.M)
    print(f"baseline GOAL (старое): {m.group(0) if m else '???' }")

    # Дельта-подсказка.
    print("=== СБОРКА ДЕЛЬТЫ: подставить ТЕКУЩИЕ значения в шаблон 'old→new' ===")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))