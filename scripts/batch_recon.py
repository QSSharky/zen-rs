#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# Changed: clean-room (workflow helper, not part of the shipped product)
"""batch_recon.py — recon-паковщик по строке очереди (рычаг G).

По имени функции (camel/snake) или Q-id собирает в один вызов всё, что нужно
для дизайна порта:_js-исходник_, _коллсайты_, _camel→snake-прецеденты в
rewritten-rust_, _тест-конвенции модуля_. Экономит 3–5 ручных grep/read-циклов.

Запуск:
    python3 rewritten-rust/scripts/batch_recon.py selectorsForMode
    python3 rewritten-rust/scripts/batch_recon.py Q0542
    python3 rewritten-rust/scripts/batch_recon.py update_boost --ctx 25

Опции:
    --ctx N   строк контекста вокруг строки определения (по умолчанию 18).

snake-форма = канон mission_lib.canonical_name (CONVENTIONS §1; C2-консолидация
2026-12-19): прежняя локальная camel_to_snake была 4-й реализацией с иным
алгоритмом (класс инцидентов B269/B123 — ренейм); дубли запрещены (§11).
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mission_lib  # noqa: E402


def find_root() -> Path:
    here = Path(__file__).resolve().parent
    return here.parent.parent


def find_queue_row(root: Path, key: str) -> dict | None:
    q = root / "rewritten-rust" / "agent-docs" / "FUNCTION_QUEUE.md"
    if not q.exists():
        return None
    for line in q.read_text(encoding="utf-8", errors="replace").splitlines():
        if not line.startswith("| Q"):
            continue
        cols = [c.strip() for c in line.split("|")]
        # cols: ['', 'Q0542', 'name', 'status', 'srcpath', 'line', 'ext', ...]
        if len(cols) < 7:
            continue
        qid, name, status, src, lineno = cols[1], cols[2], cols[3], cols[4], cols[5]
        if key.upper() == qid.upper() or key == name or key == mission_lib.canonical_name(name):
            return {"qid": qid, "name": name, "status": status, "src": src,
                    "line": lineno, "ext": cols[6] if len(cols) > 6 else ""}
    return None


def js_excerpt(root: Path, src: str, line: str, ctx: int) -> str:
    f = root / src
    if not f.exists():
        return f"  <исходник не найден: {src}>"
    try:
        lines = f.read_text(encoding="utf-8", errors="replace").splitlines()
    except OSError as e:
        return f"  <ошибка чтения: {e}>"
    try:
        ln = int(line)
    except ValueError:
        return f"  <номер строки не число: {line}>"
    lo = max(0, ln - 1 - ctx)
    hi = min(len(lines), ln + ctx)
    out = []
    for i in range(lo, hi):
        marker = ">" if i == ln - 1 else " "
        out.append(f"  {marker}{i+1:5} {lines[i]}")
    return "\n".join(out)


def call_sites(root: Path, name: str, src: str, line: str) -> list[str]:
    src_dir = root / "src"
    if not src_dir.exists():
        return []
    hits = []
    for f in src_dir.rglob("*"):
        if not f.is_file() or f.suffix not in (".js", ".mjs", ".sys.mjs", ".ts"):
            continue
        try:
            text = f.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        for i, l in enumerate(text.splitlines(), 1):
            if name in l:
                rel = f.relative_to(root)
                # пропустить само определение (тот же файл:строка)
                if str(rel) == src and str(i) == line:
                    continue
                hits.append(f"  {rel}:{i}: {l.strip()[:100]}")
    return hits[:25]


def rust_precedents(root: Path, snake: str) -> list[str]:
    rs_dir = root / "rewritten-rust" / "src"
    if not rs_dir.exists():
        return []
    hits = []
    for f in rs_dir.rglob("*.rs"):
        try:
            text = f.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        for i, l in enumerate(text.splitlines(), 1):
            if snake in l:
                rel = f.relative_to(root)
                hits.append(f"  {rel}:{i}: {l.strip()[:100]}")
    return hits[:25]


def test_conventions(root: Path, snake: str) -> list[str]:
    t_dir = root / "rewritten-rust" / "tests"
    if not t_dir.exists():
        return []
    # модуль по snake-префиксу: zen_boosts_* и т.п.
    prefix = snake.split("_")[0] if "_" in snake else snake
    hits = []
    for f in sorted(t_dir.glob("*_tests.rs")):
        if prefix in f.name or snake in f.name:
            hits.append(f"  {f.relative_to(root)}")
    return hits[:15]


def main() -> int:
    ap = argparse.ArgumentParser(description="Recon-паковщик по строке очереди")
    ap.add_argument("key", help="имя функции (camel/snake) или Q-id")
    ap.add_argument("--ctx", type=int, default=18, help="контекст вокруг определения")
    args = ap.parse_args()

    root = find_root()
    row = find_queue_row(root, args.key)
    if not row:
        print(f"строка очереди не найдена для key={args.key!r}")
        return 1

    snake = mission_lib.canonical_name(row["name"])
    print(f"=== recon: {row['name']} ({row['qid']}, {row['status']}) ===")
    print(f"orig:   {row['src']}:{row['line']}  ({row['ext']})")
    print(f"snake:  {snake}")
    print(f"\n--- JS-исходник (±{args.ctx} строк, '>' = строка очереди) ---")
    print(js_excerpt(root, row["src"], row["line"], args.ctx))
    print(f"\n--- коллсайты в src/ (кроме определения) ---")
    cs = call_sites(root, row["name"], row["src"], row["line"])
    print("\n".join(cs) if cs else "  <нет>")
    print(f"\n--- camel→snake прецеденты в rewritten-rust/src ---")
    rp = rust_precedents(root, snake)
    print("\n".join(rp) if rp else "  <нет — чистый miss>")
    print(f"\n--- тест-конвенции модуля (tests/*_tests.rs) ---")
    tc = test_conventions(root, snake)
    print("\n".join(tc) if tc else "  <нет похожих>")
    return 0


if __name__ == "__main__":
    sys.exit(main())