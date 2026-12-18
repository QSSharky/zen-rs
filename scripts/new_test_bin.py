#!/usr/bin/env python3
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at http://mozilla.org/MPL/2.0/.
#
# Changed: clean-room tooling; no original code copied.
"""Генератор скелета тест-бина (R11; закрывает класс «порядок аргументов хелпера» — B270).

Извлекает сигнатуру `pub fn <имя>(...)` из модуля и печатает скелет тест-бина:
MPL-шапка + forbid(unsafe) + use + хелпер `run_<fn>`, ПОВТОРЯЮЩИЙ сигнатуру
порта аргумент-в-аргумент (порядок гарантирован структурно), + commented-
заготовка ≥7 имён тестов (CONVENTIONS §4). Тела тестов и логи швов дописывает
агент — скелет НЕ содержит заведомо проходящих тестов.

Depth-aware split понимает вложенность <...> и (...), НО стрелки `->` и `=>`
не считаются дженерик-скобками (иначе параметры склеиваются — баг первого
прогона зафиксирован здесь же).

Usage:
  new_test_bin.py <модуль.rs> <имя_порта> [--out tests/<бин>.rs] [--flat] [--harness]
    --flat     use через плоский re-export (имя модуля-листа отбрасывается)
    --harness  общие примитивы tests/common/mod.rs (архи C4): mod harness +
               use + подсказка про примитивы в заготовке
"""
import argparse
import pathlib
import re
import sys

REPO = pathlib.Path(__file__).resolve().parent.parent

TEST_NAME_TEMPLATE = [
    "unit_main_behavior",
    "unit_order_or_secondary",
    "behavioral_domain_reference",
    "edge_guard_boundaries",
    "edge_falsy_empty",
    "family_contrast",
    "purity_1000_calls",
]


def extract_signature(src: str, fn: str):
    m = re.search(rf"^pub fn {re.escape(fn)}\s*\(", src, re.M)
    if not m:
        return None
    i = src.index("(", m.start())
    depth = 0
    for j in range(i, len(src)):
        if src[j] == "(":
            depth += 1
        elif src[j] == ")":
            depth -= 1
            if depth == 0:
                return src[m.start(): j + 1]
    return None


def split_params(sig: str):
    """Топ-уровневый split по запятым; глубина по () и <>, стрелки исключены."""
    body = sig[sig.index("(") + 1: sig.rindex(")")]
    params, depth, cur, prev = [], 0, "", ""
    for ch in body:
        if ch in "(<":
            depth += 1
        elif ch == ">" and prev not in "-=":
            depth -= 1
        elif ch == ")":
            depth -= 1
        if ch == "," and depth == 0:
            params.append(cur.strip())
            cur = ""
        else:
            cur += ch
        prev = ch
    if cur.strip():
        params.append(cur.strip())
    return params


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("module")
    ap.add_argument("fn")
    ap.add_argument("--out", default=None)
    ap.add_argument("--flat", action="store_true")
    ap.add_argument("--harness", action="store_true",
                    help="общие примитивы tests/common/mod.rs (архи C4)")
    args = ap.parse_args()

    mod_path = pathlib.Path(args.module)
    if not mod_path.is_absolute():
        cand = REPO / mod_path
        mod_path = cand if cand.exists() else mod_path.resolve()
    src = mod_path.read_text(encoding="utf-8")
    sig = extract_signature(src, args.fn)
    if sig is None:
        print(f"ОШИБКА: `pub fn {args.fn}` не найден в {mod_path} "
              "(ожидается top-level `pub fn`; методы impl-блоков не поддерживаются)")
        return 1
    params = split_params(sig)

    # Модульный путь: src/zen/boosts/zap_overlay_ops.rs -> zen::boosts::zap_overlay_ops
    try:
        rel = mod_path.relative_to(REPO).with_suffix("")
    except ValueError:
        print(f"ОШИБКА: модуль вне репозитория {REPO}: {mod_path}")
        return 1
    parts = list(rel.parts)
    if parts and parts[0] == "src":
        parts = parts[1:]
    if args.flat and len(parts) > 1:
        use_path = "::".join(parts[:-1])  # flat re-export у модуля-родителя
    else:
        use_path = "::".join(parts)

    # Хелпер: параметры порта один-в-один (mut-квалификатор снят — передача по значению).
    helper_params = [re.sub(r"^mut\s+", "", p) for p in params]

    out_lines = [
        "// This Source Code Form is subject to the terms of the Mozilla Public",
        "// License, v. 2.0. If a copy of the MPL was not distributed with this",
        "// file, You can obtain one at http://mozilla.org/MPL/2.0/.",
        "//",
        "// Changed: clean-room tests; no original code copied.",
        "#![forbid(unsafe_code)]",
        "",
        f"// Clean-room unit under test: `{args.fn}` — {mod_path.name}.",
        "// Скелет: scripts/new_test_bin.py; порядок аргументов run_-хелпера",
        "// структурно повторяет сигнатуру порта (класс B270 закрыт).",
        "// Имена тестов-заготовок переименовать под поведение (≥7/fn, CONVENTIONS §4).",
        f"use rewritten_rust::{use_path}::{args.fn};",
        "use std::cell::RefCell;",
    ]
    if args.harness:
        out_lines += [
            "",
            "// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног + чистоты.",
            "#[path = \"common/mod.rs\"]",
            "mod harness;",
            "use harness::{assert_legs, new_leg_log, purity_twice, purity_x1000};",
        ]
    out_lines += [
        "",
        f"fn run_{args.fn}(",
    ]
    for i, p in enumerate(helper_params):
        comma = "," if i < len(helper_params) - 1 else ""
        out_lines.append(f"    {p}{comma}")
    out_lines.append(") {")
    out_lines.append(f"    {args.fn}(")
    for i, p in enumerate(helper_params):
        comma = "," if i < len(helper_params) - 1 else ""
        out_lines.append(f"        {p.split(':', 1)[0].strip()}{comma}")
    out_lines.append("    )")
    out_lines.append("}")
    out_lines.append("")
    out_lines.append("// Тестовая заготовка (≥7/fn — CONVENTIONS §4; тела дописать):")
    out_lines.append("// CHAIN-WITNESS тест — обязателен, если порт закрывает шов DONE-соседа.")
    if args.harness:
        out_lines.append("// С --harness: let log = new_leg_log(); ...; assert_legs(&log, &[...]).")
    for t in TEST_NAME_TEMPLATE:
        out_lines.append(f"// #[test]")
        out_lines.append(f"// fn {t}() {{")
        out_lines.append("//     let log = RefCell::new(Vec::<String>::new());")
        out_lines.append("//     /* аргументы по сигнатуре run_-хелпера выше */")
        out_lines.append("// }")
        out_lines.append("")

    out = "\n".join(out_lines)
    if args.out:
        dest = pathlib.Path(args.out)
        if not dest.is_absolute():
            dest = REPO / dest
        if dest.exists():
            print(f"ОШИБКА: {dest} уже существует — отказ перезаписи")
            return 1
        dest.write_text(out, encoding="utf-8")
        print(f"ЗАПИСАНО: {dest} (параметров в сигнатуре: {len(params)})")
    else:
        print(out)
    return 0


if __name__ == "__main__":
    sys.exit(main())