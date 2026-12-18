#!/usr/bin/env python3
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at http://mozilla.org/MPL/2.0/.
#
# Changed: clean-room tooling; no original code copied.
"""Ротация FINDINGS.md в архив (GOAL §3.4 практика; решение пользователя 2026-12-18).

Переносит СЕКЦИИ БАТЧЕЙ (заголовки `## BNNN...`) младше границы в архивные файлы
`archive/FINDINGS_batches_BXXX-BYYY.md` (чанки по M номеров батчей), НЕ ТРОГАЯ
non-batch секции (остаются в живом файле на своих позициях), и дописывает записи
в секцию «Индекс архива батчей».

Безопасность (проверки встроенные; --verify прогоняет их против диска):
  (a) каждый перенесённый блок присутствует в своём архивном файле ДОСЛОВНО;
  (b) число non-batch секций и их текст не изменились;
  (c) в живом файле не осталось batch-секций младше границы;
  (d) суммарное число секций (живые + перенесённые) сохранено.

Usage:
  rotate_findings.py [--keep-last N] [--chunk-size M] [--apply] [--verify]
    --keep-last N   последних батчей оставить в живом файле (по умолчанию 30)
    --chunk-size M  размер чанка по номерам батчей (по умолчанию 25)
    --apply          записать изменения (по умолчанию dry-run)
    --verify         проверить состояние на диске (после --apply)
"""
import argparse
import pathlib
import re
import sys

REPO = pathlib.Path(__file__).resolve().parent.parent
LIVE = REPO / "agent-docs" / "FINDINGS.md"
ARCHIVE = REPO / "agent-docs" / "archive"
HEADER_RE = re.compile(r"^## B(\d{3})")


def parse_sections(text: str):
    """(pre, sections): pre — текст до первого `## `; sections — [{kind, num,
    header, start, end, text}], где text — блок от заголовка до следующего
    заголовка (или EOF) ВКЛЮЧАЯ хвостовые пустые строки."""
    lines = text.splitlines(keepends=True)
    idx = [i for i, l in enumerate(lines) if l.startswith("## ")]
    pre = "".join(lines[: idx[0]]) if idx else text
    sections = []
    for k, i in enumerate(idx):
        end = idx[k + 1] if k + 1 < len(idx) else len(lines)
        m = HEADER_RE.match(lines[i])
        sections.append({
            "kind": "batch" if m else "nonbatch",
            "num": int(m.group(1)) if m else None,
            "header": lines[i].rstrip("\n"),
            "start": i + 1,
            "end": end,
            "text": "".join(lines[i:end]),
        })
    return pre, sections


def verify_on_disk(keep_last: int) -> int:
    """Независимая проверка СОСТОЯНИЯ НА ДИСКЕ (работает всегда, в т.ч. когда
    переносить уже нечего — старый вариант verify стоял ПОСЛЕ раннего выхода
    и после --apply ничего не проверял; дефект найден QA-раундом 1):
    (1) все архивы, упомянутые в индексе, существуют и непусты;
    (2) сиротских архивов FINDINGS_batches_B*.md вне индекса нет;
    (3) в живом файле нет batch-секций младше границы (max - keep_last + 1);
    (4) номера секций живого файла не дублируются номерами в архивах."""
    text = LIVE.read_text(encoding="utf-8")
    _, sections = parse_sections(text)
    live_batches = [s for s in sections if s["kind"] == "batch"]
    errs = []
    refs = re.findall(r"`archive/(FINDINGS_batches_[^`]+\.md)`", text)
    missing = [r for r in refs if not (ARCHIVE / r).is_file() or (ARCHIVE / r).stat().st_size == 0]
    if missing:
        errs.append(f"индекс ссылается на отсутствующие/пустые архивы: {missing}")
    on_disk = {p.name for p in ARCHIVE.glob("FINDINGS_batches_B*.md")}
    orphans = sorted(on_disk - set(refs))
    if orphans:
        errs.append(f"архивы вне индекса (сироты): {orphans}")
    boundary = None
    if live_batches:
        max_num = max(s["num"] for s in live_batches)
        boundary = max_num - keep_last + 1
        stale = [s["num"] for s in live_batches if s["num"] < boundary]
        if stale:
            errs.append(f"живой файл содержит младше границы B{boundary:03d} секции: {stale}")
    live_nums = {s["num"] for s in live_batches}
    for r in sorted(set(refs)):
        p = ARCHIVE / r
        if p.is_file():
            arch_nums = {int(m) for m in re.findall(r"^## B(\d{3})", p.read_text(encoding="utf-8"), re.M)}
            dup = live_nums & arch_nums
            if dup:
                errs.append(f"{r}: номера дублируются с живым файлом: {sorted(dup)}")
    if errs:
        print("VERIFY FAIL:")
        for e in errs:
            print("  -", e)
        return 1
    print(f"VERIFY OK: индексных архивов {len(set(refs))} (все есть, сирот 0); "
          f"живых batch-секций {len(live_batches)}"
          + (f" (граница B{boundary:03d})" if boundary else "")
          + "; дублей с архивами нет")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--keep-last", type=int, default=30)
    ap.add_argument("--chunk-size", type=int, default=25)
    ap.add_argument("--apply", action="store_true")
    ap.add_argument("--verify", action="store_true")
    args = ap.parse_args()

    if args.verify and not args.apply:
        return verify_on_disk(args.keep_last)

    text = LIVE.read_text(encoding="utf-8")
    pre, sections = parse_sections(text)
    batches = [s for s in sections if s["kind"] == "batch"]
    nonbatch = [s for s in sections if s["kind"] == "nonbatch"]
    if not batches:
        print("batch-секций нет — нечего ротировать")
        return 0
    max_num = max(s["num"] for s in batches)
    boundary = max_num - args.keep_last + 1
    move = [s for s in batches if s["num"] < boundary]
    print(f"секций: {len(sections)} (batch {len(batches)}, non-batch {len(nonbatch)}); "
          f"максимум B{max_num:03d}; граница B{boundary:03d} (keep-last {args.keep_last})")
    if not move:
        print("переносить нечего — всё выше границы")
        return 0
    print(f"перенести: {len(move)} секций (B{move[0]['num']:03d}–B{move[-1]['num']:03d})")

    # Чанки по диапазонам номеров (min/max, а НЕ порядок в файле — иначе
    # при неубывающем порядке секций терялись бы диапазоны; QA-раунд 4).
    ranges = []
    lo = min(s["num"] for s in move)
    hi = max(s["num"] for s in move)
    while lo <= hi:
        ranges.append((lo, lo + args.chunk_size))
        lo += args.chunk_size
    payloads = {}
    for rlo, rhi in ranges:
        grp = [s for s in move if rlo <= s["num"] < rhi]
        if not grp:
            continue
        fname = f"FINDINGS_batches_B{grp[0]['num']:03d}-B{grp[-1]['num']:03d}.md"
        src_map = "; ".join(f"B{s['num']:03d}:{s['start']}-{s['end']}" for s in grp)
        head = (
            f"# Архив FINDINGS — заметки батчей B{grp[0]['num']:03d}-B{grp[-1]['num']:03d} "
            f"({len(grp)} секций; ротация 2026-12-18 infra/registries-2; живой файл: B{boundary:03d}+).\n"
            f"# Исходные строки в FINDINGS.md на момент ротации: {src_map}.\n\n"
        )
        payloads[fname] = head + "".join(s["text"] for s in grp)

    # Живой файл: исходный порядок секций минус перенесённые.
    move_ids = {id(s) for s in move}
    remaining = [s for s in sections if id(s) not in move_ids]
    live_out = pre + "".join(s["text"] for s in remaining)

    # Записи в индекс архива.
    idx_m = re.search(r"^## Индекс архива батчей[^\n]*\n", live_out, re.M)
    if idx_m:
        entries = []
        for fname in payloads:
            m = re.match(r"FINDINGS_batches_B(\d{3})-B(\d{3})\.md", fname)
            entries.append(
                f"- Заметки батчей B{m.group(1)}-B{m.group(2)} "
                f"(исходные строки — в шапке файла; ротация 2026-12-18): `archive/{fname}`"
            )
        pos = idx_m.end()
        live_out = live_out[:pos] + "".join(e + "\n" for e in entries) + live_out[pos:]
    else:
        print("ПРЕДУПРЕЖДЕНИЕ: «Индекс архива батчей» не найден — записи не вставлены")

    # Проверки (a)-(d).
    errs = []
    for s in move:
        if not any(s["text"] in payload for payload in payloads.values()):
            errs.append(f"B{s['num']:03d}: блок НЕ найден дословно в архивах")
    _, nb_out = parse_sections(live_out)
    nb_out = [s for s in nb_out if s["kind"] == "nonbatch"]
    # Секция «Индекс архива батчей» ИЗМЕНЯЕТСЯ НАМЕРЕННО (вставка записей) —
    # её идентичность не проверяем; проверяем отдельно, что записи встали.
    nb_a = [s for s in nonbatch if "Индекс архива батчей" not in s["header"]]
    nb_b = [s for s in nb_out if "Индекс архива батчей" not in s["header"]]
    if len(nb_b) != len(nb_a):
        errs.append(f"non-batch (кроме индекса): было {len(nb_a)}, стало {len(nb_b)}")
    for a, b in zip(nb_a, nb_b):
        if a["text"] != b["text"]:
            errs.append(f"non-batch «{a['header'][:40]}» изменился")
    idx_out = [s for s in nb_out if "Индекс архива батчей" in s["header"]]
    if idx_out:
        for fname in payloads:
            if f"archive/{fname}" not in idx_out[0]["text"]:
                errs.append(f"индекс: запись для {fname} НЕ вставлена")
    else:
        errs.append("индекс: секция пропала из живого файла")
    _, left_check = parse_sections(live_out)
    stale = [s["num"] for s in left_check if s["kind"] == "batch" and s["num"] < boundary]
    if stale:
        errs.append(f"в живом остались младшие: {stale}")
    if len(left_check) + len(move) != len(sections):
        errs.append(f"сумма секций: {len(left_check) + len(move)} != {len(sections)}")

    if errs:
        print("ПРОВЕРКИ ПРОВАЛЕНЫ:")
        for e in errs:
            print("  -", e)
        return 1
    print(f"проверки (a)-(d): OK — дословность, non-batch {len(nonbatch)}/{len(nb_out)}, "
          f"граница, сумма {len(sections)}")
    print(f"живой файл: {len(text.splitlines())} -> {len(live_out.splitlines())} строк; "
          f"архивов: {len(payloads)}")

    if not args.apply:
        print("DRY-RUN (запись: --apply)")
        return 0

    existing = [f for f in payloads if (ARCHIVE / f).exists()]
    if existing:
        print(f"ОШИБКА: архивы уже существуют {existing} — отказ записи")
        return 1
    for fname, payload in payloads.items():
        (ARCHIVE / fname).write_text(payload, encoding="utf-8")
    LIVE.write_text(live_out, encoding="utf-8")
    print(f"ЗАПИСАНО: {len(payloads)} архивных файлов + живой FINDINGS.md")
    if args.verify:
        return verify_on_disk(args.keep_last)
    return 0


if __name__ == "__main__":
    sys.exit(main())