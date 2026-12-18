#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# Changed: clean-room (workflow helper, not part of the shipped product)
"""batch_metrics.py — сборщик цифр гейтов для доковой фазы батча (рычаг G).

Запускает метрики one-shot и печатает сводную таблицу + скелет baseline-строки
GOAL §6 (:32). Экономит ручные grep-циклы по ~8 командам.

Запуск (из любого каталога; находит корень репо по себе):
    python3 rewritten-rust/scripts/batch_metrics.py [--fast] [--json]

  --fast   пропустить полный тест-сьют и compare-progress (самые дорогие);
           собрать только дешёвые/детерминированные метрики.
  --json   машиночитаемый вывод (JSON) вместо таблицы.

Метрики:
  fmt        cargo fmt --check (exit-код)
  check      cargo check --offline  -> warning-строки
  clippy     cargo clippy --offline -> warning-строки + error-строки (lib-only)
  tests      cargo test --offline   -> total passed + число бинов  [--fast: skip]
  cp         cargo run -- compare-progress -> remaining + ratio    [--fast: skip]
  queue      FUNCTION_QUEUE.md -> DONE / NOT_STARTED / total + md5

Замечания:
  * cargo-команды гоняются с --manifest-path из корня репо (единый набор
    rustflags: .cargo/config.toml в корне виден и отсюда — см. FINDINGS
    «Build infra»).
  * baseline-строка GOAL §6 (:32) — часть SITE-КОНТРАКТА (парсер
    generate_site.py:84): формат «Тесты N/M (…); clippy N (…); check N (…)»
    БЕЗ точек-с-запятой внутри сегментов. Скрипт печатает скелет; prose-дельту
    (квирки батча) пишет человек.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path


def find_root() -> Path:
    # scripts/ -> rewritten-rust/ -> repo root
    here = Path(__file__).resolve().parent
    return here.parent.parent


def run(cmd: list[str], cwd: Path, timeout: int = 900) -> tuple[int, str]:
    try:
        p = subprocess.run(cmd, cwd=str(cwd), capture_output=True, text=True,
                           timeout=timeout)
        return p.returncode, (p.stdout or "") + (p.stderr or "")
    except subprocess.TimeoutExpired:
        return -1, "<timeout>"


def grep_count(text: str, pattern: str) -> int:
    return len(re.findall(pattern, text, flags=re.MULTILINE))


def metric_fmt(root: Path) -> dict:
    rc, _ = run(["cargo", "fmt", "--manifest-path", "rewritten-rust/Cargo.toml",
                 "--check"], root)
    return {"name": "fmt", "ok": rc == 0, "value": "clean" if rc == 0 else "DIRTY"}


def metric_check(root: Path) -> dict:
    rc, out = run(["cargo", "check", "--manifest-path",
                   "rewritten-rust/Cargo.toml", "--offline"], root)
    n = grep_count(out, r"^warning")
    return {"name": "check", "ok": True, "value": n,
            "note": "warning-строки (вкл. summary)"}


def metric_clippy(root: Path) -> dict:
    rc, out = run(["cargo", "clippy", "--manifest-path",
                   "rewritten-rust/Cargo.toml", "--offline"], root)
    w = grep_count(out, r"^warning")
    e = grep_count(out, r"^error")
    return {"name": "clippy", "ok": True, "value": f"{w} warn / {e} error",
            "warn": w, "error": e, "note": "lib-only (НЕ --all-targets)"}


def metric_tests(root: Path) -> dict:
    rc, out = run(["cargo", "test", "--manifest-path",
                   "rewritten-rust/Cargo.toml", "--offline", "--quiet"], root,
                  timeout=1800)
    passed = re.findall(r"(\d+) passed", out)
    bins = len(re.findall(r"^test result", out, flags=re.MULTILINE))
    failed = sum(int(x) for x in re.findall(r"(\d+) failed", out))
    total = sum(int(x) for x in passed)
    return {"name": "tests", "ok": rc == 0, "value": f"{total}/{failed}",
            "total": total, "failed": failed, "bins": bins}


def metric_cp(root: Path) -> dict:
    rc, out = run(["cargo", "run", "--manifest-path",
                   "rewritten-rust/Cargo.toml", "--offline", "--quiet", "--",
                   "compare-progress"], root)
    res: dict = {"name": "cp", "ok": rc == 0}

    def grab(pattern: str, key: str, caster=int):
        m = re.search(pattern, out)
        if m:
            res[key] = caster(m.group(1))

    grab(r"Общее количество функций в оригинале:\s*(\d+)", "unique")
    grab(r"Количество функций в Rust:\s*(\d+)", "rust_count")
    grab(r"Прогресс:\s*([\d.]+)%", "progress", float)
    grab(r"Прямых совпадений имен:\s*(\d+)", "direct")
    grab(r"Совпадений \(нормализация имён\):\s*(\d+)", "norm")
    grab(r"Осталось переписать:\s*(\d+)", "remaining")
    m_done = re.search(
        r"DONE=(\d+)\s*/\s*NOT_STARTED=(\d+)\s*\(всего строк:\s*(\d+)\)", out)
    if m_done:
        res["done"] = int(m_done.group(1))
        res["not_started"] = int(m_done.group(2))
        res["queue_total"] = int(m_done.group(3))
    return res


def metric_queue(root: Path) -> dict:
    q = root / "rewritten-rust" / "agent-docs" / "FUNCTION_QUEUE.md"
    text = q.read_text(encoding="utf-8", errors="replace")
    done = len(re.findall(r"\|\s*DONE\s*\|", text))
    ns = len(re.findall(r"\|\s*NOT_STARTED\s*\|", text))
    md5 = hashlib.md5(q.read_bytes()).hexdigest()[:8]
    return {"name": "queue", "ok": True, "done": done, "not_started": ns,
            "total": done + ns, "md5": md5}


def baseline_skeleton(m: dict) -> str:
    """Скелет GOAL §6 (:32). Prose-сегменты (clippy delta, check drift) — человек."""
    tests = m.get("tests", {})
    cp = m.get("cp", {})
    q = m.get("queue", {})
    chk = m.get("check", {})
    clip = m.get("clippy", {})
    parts = []
    if tests:
        parts.append(f"Тесты {tests.get('total','?')}/{tests.get('failed','?')} "
                     f"({tests.get('bins','?')} ok-бина)")
    if clip:
        parts.append(f"clippy {clip.get('warn','?')}")
    if chk:
        parts.append(f"check {chk.get('value','?')}")
    if cp:
        uniq = cp.get("unique", "?"); rust = cp.get("rust_count", "?")
        direct = cp.get("direct", "?"); norm = cp.get("norm", "?")
        rem = cp.get("remaining", "?"); prog = cp.get("progress", "?")
        parts.append(f"compare-progress: {uniq}/{rust}/{direct}/{norm}/{rem} ({prog}%)")
    if q:
        parts.append(f"очередь: DONE={q.get('done','?')}/NOT_STARTED={q.get('not_started','?')}")
    return "; ".join(parts)


def main() -> int:
    ap = argparse.ArgumentParser(description="Сборщик цифр гейтов для доковой фазы")
    ap.add_argument("--fast", action="store_true",
                    help="пропустить тест-сьют и compare-progress")
    ap.add_argument("--json", action="store_true", help="JSON-вывод")
    args = ap.parse_args()

    root = find_root()
    results: dict = {}
    results["fmt"] = metric_fmt(root)
    results["check"] = metric_check(root)
    results["clippy"] = metric_clippy(root)
    if not args.fast:
        results["tests"] = metric_tests(root)
        results["cp"] = metric_cp(root)
    results["queue"] = metric_queue(root)

    if args.json:
        print(json.dumps(results, ensure_ascii=False, indent=2))
        return 0

    print("=== batch_metrics: сводка гейтов ===")
    for key in ("fmt", "check", "clippy", "tests", "cp", "queue"):
        r = results.get(key)
        if not r:
            continue
        note = r.get("note", "")
        val = r.get("value", "")
        extra = ""
        if key == "queue":
            extra = f" DONE={r['done']} NS={r['not_started']} total={r['total']} md5={r['md5']}"
        if key == "cp":
            extra = (f" unique={r.get('unique','?')} rust={r.get('rust_count','?')}"
                     f" direct={r.get('direct','?')} norm={r.get('norm','?')}"
                     f" remaining={r.get('remaining','?')} prog={r.get('progress','?')}%")
        print(f"  {key:8} {str(val):22}{extra}  {note}".rstrip())
    print("\n=== скелет baseline-строки GOAL §6 (:32) ===")
    print("  " + baseline_skeleton(results))
    print("\n  (prose-сегменты: clippy delta-0 против baseline, check drift 119→120 — человек)")
    return 0


if __name__ == "__main__":
    sys.exit(main())