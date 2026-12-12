#!/usr/bin/env python3
"""Full read-only duplicate scan for rewritten-rust project + `.md`.

- Outputs every repeated function/entry as `[DUP] name file:line`.
- `exit 1` if duplicates, `0` if clean. `exit 2` on self-test failure.
- canonical `applyOrdering` == `apply_ordering` == `apply-ordering`.
- `applyOrdering` original + `apply_ordering` Rust = same canonical name when in one scanned scope.
- Similar names with different actions remain (`apply_ordering_core`, `apply_ordering_domless`, ...).
- No file is edited. No original `src/` + `engine/` scan. No generated `target` scan.
- `.md`: exact duplicate non-structural lines, duplicate `[DONE]/[IN PROGRESS]/[NOT STARTED]`,
  `[NOT STARTED]` when `[DONE]`, `FUNCTIONS.md` one bullet, `FINDINGS.md` duplicate headings.
- `.rs`: accidental per-file `fn NAME` redefinition; trait+impl and `new/default/init` are not false duplicates.
- `--self-test`: 10 in-memory cases, no project mutation.
"""
from __future__ import annotations

import difflib
import os
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent  # rewritten-rust
EXCLUDE_DIRS = {".git", "target", "build", "node_modules", "__pycache__", ".venv", "dist", ".cache"}

# Same name in different `impl`s/modules or trait+impl is not accidental duplicate action.
BENIGN_NAMES = {"new", "default", "init", "render", "trim_url", "get_markup", "builtin_id_for_guid"}

STRUCTURAL_MD = {
    "", "---", "***", "___", "```", "```text", "```rust", "```python", "```sh",
    "### функции", "### функции:", "### functions", "### functions:",
}
STATUS_RE = re.compile(r"^\s*(?:[-*+]\s*)?\[(DONE|IN PROGRESS|NOT STARTED)\]\s*(.*)$", re.IGNORECASE)
IMPLEMENT_RE = re.compile(r"^(?:Реализовать|Реализовано|Реализован|Implement|Implemented)\s+", re.IGNORECASE)
SIMPLE_NAME_RE = re.compile(r"^[A-Za-z0-9_:.\-]+$")
FN_RE = re.compile(
    r"\b(?:pub(?:\([^)]*\))?\s+)?"
    r"(?:async\s+|const\s+|unsafe\s+|extern\s+\"[^\"]*\"\s+)*"
    r"fn\s+([A-Za-z0-9_]+)\s*(?:<[^;{()]*>)?\s*\("
)
RUST_COMMENT_OR_STRING_RE = re.compile(
    r"//.*?(?=\n|$)|/\*.*?\*/|\"(?:\\.|[^\"\\])*\"",
    re.DOTALL,
)

Duplicate = tuple[str, str, int, str]


def canonical(name: str) -> str:
    """Normalize `applyOrdering` / `apply_ordering` / `apply-ordering`; not similar names."""
    s = name.strip().strip("`").strip()
    s = s.split("(")[0].strip()
    s = s.replace("`", "").strip()
    # `applyOrdering` -> `apply_ordering`, `apply-ordering` -> `apply_ordering`.
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", s)
    s = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", s)
    s = re.sub(r"[^a-zA-Z0-9_]+", "_", s)
    s = s.lower().strip("_")
    return s


def _clean_status_rest(rest: str) -> str:
    rest = IMPLEMENT_RE.sub("", rest.strip()).strip()
    rest = rest.rstrip(".").strip()
    return rest


def status_target(line: str) -> tuple[str, str] | None:
    """Return `(status, name)` only for `[STATUS] name` entries, not prose mentions."""
    m = STATUS_RE.match(line)
    if not m:
        return None
    status = m.group(1).upper().replace("_", " ")
    rest = _clean_status_rest(m.group(2))
    # `[DONE] `name`` or `[DONE] Реализовать `name`.`
    if rest.startswith("`") and rest.endswith("`") and rest.count("`") == 2:
        name = rest[1:-1].strip()
        return status, name
    # plain `[DONE] name` / `[NOT STARTED] name`; not `[DONE] text `name`` prose.
    if SIMPLE_NAME_RE.match(rest):
        return status, rest.strip()
    return None


def _structural_md(key: str) -> bool:
    k = key.strip().lower()
    if k in STRUCTURAL_MD:
        return True
    if set(k) <= set("-*_ ") and k:
        return True
    if re.match(r"^\|?\s*:?-{3,}:?\s*(\|\s*:?-{3,}:?\s*)*\|?$", k):
        return True
    return False


def scan_md(path: str, dups: list[Duplicate]) -> None:
    """Read-only `.md` scan. Never removes positions."""
    try:
        lines = Path(path).read_text(encoding="utf-8-sig", errors="replace").splitlines()
    except OSError:
        return
    is_functions = Path(path).name == "FUNCTIONS.md"
    is_findings = Path(path).name == "FINDINGS.md"
    seen_line: dict[str, int] = {}
    seen_status: dict[tuple[str, str], int] = {}
    seen_funcs: dict[str, int] = {}
    seen_heading: dict[str, int] = {}

    targets = [status_target(line) for line in lines]
    done = {
        canonical(name)
        for target in targets
        if target is not None
        for status, name in [target]
        if status == "DONE" and canonical(name)
    }

    for i, line in enumerate(lines, 1):
        key = line.strip()
        if key and not _structural_md(key):
            if key in seen_line:
                dups.append((key, path, i, "md-line"))
            else:
                seen_line[key] = i

        target = targets[i - 1]
        if target is not None:
            status, name = target
            can = canonical(name)
            if can:
                if status == "NOT STARTED" and can in done:
                    dups.append((name, path, i, "not-started-after-done"))
                sk = (status, can)
                if sk in seen_status:
                    dups.append((name, path, i, "status-duplicate"))
                else:
                    seen_status[sk] = i

        if is_functions:
            mf = re.match(r"\s*[-*+]\s+`([^`]+)`", line)
            if mf:
                raw_name = mf.group(1).strip()
                can = canonical(raw_name)
                # `new()`/`init()` in different modules and trait+impl have different actions.
                if can and can not in BENIGN_NAMES:
                    if can in seen_funcs:
                        dups.append((raw_name, path, i, "function-duplicate"))
                    else:
                        seen_funcs[can] = i

        if is_findings:
            mh = re.match(r"^\s*##\s+`?([^`\n]+?)`?\s*$", line)
            if mh:
                heading = mh.group(1).strip().rstrip(":").strip()
                can = canonical(heading)
                if can:
                    if can in seen_heading:
                        dups.append((heading, path, i, "heading-duplicate"))
                    else:
                        seen_heading[can] = i


def _strip_rust_noise(content: str) -> str:
    """Blank comments/strings while preserving newlines for line numbers."""
    def repl(m: re.Match[str]) -> str:
        s = m.group(0)
        return "".join("\n" if ch == "\n" else " " for ch in s)
    return RUST_COMMENT_OR_STRING_RE.sub(repl, content)


def scan_rs(path: str, dups: list[Duplicate]) -> None:
    """Read-only accidental per-file `fn NAME` duplicate scan."""
    try:
        raw = Path(path).read_text(encoding="utf-8-sig", errors="replace")
    except OSError:
        return
    content = _strip_rust_noise(raw)
    seen: dict[str, int] = {}
    for m in FN_RE.finditer(content):
        name = m.group(1)
        # trait method declarations (`fn name(...);`) are not duplicate implementations.
        if content[m.end():].lstrip().startswith(";"):
            continue
        can = canonical(name)
        if can in BENIGN_NAMES:
            continue
        line = content.count("\n", 0, m.start()) + 1
        if can in seen:
            dups.append((name, path, line, "rust-fn-duplicate"))
        else:
            seen[can] = line


def iter_project_files(root: Path):
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if d not in EXCLUDE_DIRS)
        for filename in sorted(filenames):
            p = Path(dirpath) / filename
            rel_parts = p.relative_to(root).parts
            # never scan original `src/` + `engine/`; scan rewritten-rust only.
            if len(rel_parts) >= 1 and rel_parts[0] in {"src", "engine"} and root.name != "rewritten-rust":
                continue
            yield p


def collect_duplicates(root: Path = ROOT) -> list[Duplicate]:
    dups: list[Duplicate] = []
    for p in iter_project_files(root):
        suffix = p.suffix.lower()
        if suffix == ".md":
            scan_md(str(p), dups)
        elif suffix == ".rs":
            scan_rs(str(p), dups)
    # Deterministic output; do not print same `[DUP]` twice for one location.
    seen: set[tuple[str, int, str, str]] = set()
    uniq: list[Duplicate] = []
    for name, path, line, kind in sorted(dups, key=lambda x: (x[1], x[2], canonical(x[0]), x[3])):
        rel = os.path.relpath(path, root)
        key = (rel, line, canonical(name), kind)
        if key in seen:
            continue
        seen.add(key)
        uniq.append((name, rel, line, kind))
    return uniq


NOOP_NAME_PATTERNS = [
    re.compile(p, re.IGNORECASE)
    for p in (
        r"(?:^|_)noop(?:_|$)",
        r"(?:^|_)no_op(?:_|$)",
        r"(?:^|_)unimplemented(?:_|$|\d)",
        r"(?:^|_)not_implemented(?:_|$)",
        r"(?:^|_)domless(?:_|$|\d)",
        r"(?:^|_)dom_noop(?:_|$)",
        r"(?:^|_)dom_unimplemented(?:_|$|\d)",
        r"(?:^|_)no_dom(?:_|$|\d)",
        r"(?:^|_)no_dom_core(?:_|$)",
        r"(?:^|_)dom_free(?:_|$)",
        r"(?:^|_)without_dom(?:_|$)",
        r"(?:^|_)no_alias(?:_|$|\d)",
        r"apply_ordering_apply_relative_order",
        r"apply_tabs_(?:no_ordering|failed_empty|failed_is_empty|failed_vec|failed_count|core_note|failed_note|noop)(?:_|$)",
        r"apply_tabs_(?:core_failed|failed)_apply_tabs",
        r"apply_tabs_(?:core_failed_with_fail|with_fail|failed)(?:_note|_noop)?$",
        r"apply_folders_(?:domless|no_dom)",
        r"apply_folder_create_(?:dom_unimplemented|domless_unimplemented|noop|unimplemented)",
        r"apply_grid_(?:layout|to_tabs)_(?:domless|noop|dom_noop|no_dom)",
        r"apply_grid_layout_domless_actual",
        r"remove_node_splitters_noop",
    )
]

# `applyOrdering` `applyRelativeOrder` real bases; no no-op aliases.
REAL_APPLY_BASES = {
    "apply_ordering", "apply_ordering_core", "apply_ordering_assemble", "apply_ordering_failed",
    "apply_ordering_failed_with_inputs", "apply_relative_order", "apply_relative_order_moves",
    "apply_folders", "apply_folders_core", "apply_tabs", "apply_tabs_core", "apply_tabs_core_with_fail",
    "apply_grid_layout", "apply_grid_to_tabs",
}

FunctionHit = tuple[str, str, int, str]  # name, relative-path, line, kind


def is_noop_alias_name(name: str) -> bool:
    can = canonical(name)
    if can in REAL_APPLY_BASES:
        return False
    return any(p.search(can) for p in NOOP_NAME_PATTERNS)


def _function_names_from_md(path: Path, lines: list[str]):
    for i, line in enumerate(lines, 1):
        target = status_target(line)
        if target is not None:
            yield canonical(target[1]), target[1], i, "md-status"
        mf = re.match(r"\s*[-*+]\s+`([^`]+)`", line)
        if mf:
            yield canonical(mf.group(1)), mf.group(1).strip(), i, "md-bullet"
        mh = re.match(r"^\s*##\s+`?([^`\n]+?)`?\s*$", line)
        if mh:
            yield canonical(mh.group(1).strip().rstrip(":").strip()), mh.group(1).strip(), i, "md-heading"


def iter_functions(root: Path = ROOT):
    """Yield every `.rs fn` + `.md` function/status/heading; no mutation."""
    for p in iter_project_files(root):
        try:
            lines = p.read_text(encoding="utf-8-sig", errors="replace").splitlines()
        except OSError:
            continue
        rel = os.path.relpath(p, root)
        if p.suffix.lower() == ".rs":
            content = _strip_rust_noise("\n".join(lines))
            for m in FN_RE.finditer(content):
                name = m.group(1)
                if canonical(name) in BENIGN_NAMES and canonical(name) != name.lower():
                    pass
                line = content.count("\n", 0, m.start()) + 1
                kind = "rust-trait-declaration" if content[m.end():].lstrip().startswith(";") else "rust-fn"
                yield canonical(name), name, line, kind, rel
        elif p.suffix.lower() == ".md":
            for can, raw, line, kind in _function_names_from_md(p, lines):
                if can:
                    yield can, raw, line, kind, rel


def similar_functions(name: str, root: Path = ROOT, limit: int = 20):
    """Permanent check after adding a function. `[DUP]`, `[SIMILAR]`, `[NOOP]`; no file edits."""
    can = canonical(name)
    if not can:
        return []
    hits: list[tuple[str, str, str, str, int, str, str]] = []
    seen: set[tuple[str, str, int, str, str]] = set()
    all_hits = list(iter_functions(root))
    # A function + `[DONE]` + `FUNCTIONS` + `FINDINGS` + `.rs` is not itself a repeated name.
    duplicate_keys = {(rel, line, canonical(name)) for name, rel, line, _kind in collect_duplicates(root)}
    for other_can, raw, line, kind, rel in all_hits:
        if not other_can or other_can == can and kind == "rust-trait-declaration":
            continue
        score = difflib.SequenceMatcher(None, can, other_can).ratio()
        # `applyOrdering` == `apply_ordering` == `apply-ordering`; similar stays `[SIMILAR]`, not `[DUP]`.
        similar = (
            other_can == can
            or (len(can) >= 4 and len(other_can) >= 4 and (other_can.startswith(can + "_") or can.startswith(other_can + "_")))
            or score >= 0.82
        )
        if not similar:
            continue
        if (rel, line, other_can) in duplicate_keys:
            tag = "DUP"
            reason = "actual repeated canonical name reported by full scan"
        elif is_noop_alias_name(raw) or is_noop_alias_name(other_can):
            tag = "NOOP"
            reason = "no-op/unimplemented/domless/no_dom/noop alias"
        else:
            tag = "SIMILAR"
            reason = f"similar name score={score:.2f}; verify action is not repeated"
        key = (tag, rel, line, other_can, raw)
        if key in seen:
            continue
        seen.add(key)
        hits.append((tag, raw, rel, str(line), kind, reason, other_can))
    if is_noop_alias_name(name) and not any(h[0] == "NOOP" and canonical(h[1]) == can for h in hits):
        hits.append(("NOOP", name, "", "0", "input", "no-op alias name; use one real base function", can))
    hits.sort(key=lambda h: ({"DUP": 0, "NOOP": 1, "SIMILAR": 2}.get(h[0], 3), h[2], int(h[3]), h[1]))
    return hits[:limit]


def check_function(name: str, root: Path = ROOT) -> int:
    hits = similar_functions(name, root)
    for tag, raw, rel, line, kind, reason, can in hits:
        where = f" {rel}:{line}" if rel else ""
        print(f"[{tag}] {raw}{where} kind={kind} canonical={can} {reason}")
    print(f"Checked function: {name}; hits={len(hits)}", file=sys.stderr)
    return 1 if any(h[0] in {"DUP", "NOOP"} for h in hits) else 0


def _self_test() -> int:
    """10 passes/cases; verifies no project mutation and no false positives."""
    with tempfile.TemporaryDirectory() as td:
        root = Path(td) / "rewritten-rust"
        ad = root / "agent-docs"
        src = root / "src"
        ad.mkdir(parents=True)
        src.mkdir(parents=True)
        todo = ad / "TODO.md"
        funcs = ad / "FUNCTIONS.md"
        findings = ad / "FINDINGS.md"
        rs = src / "lib.rs"
        original = {
            todo: "- [DONE] Реализовать `applyOrdering`\n- [NOT STARTED] `apply_ordering`\n",
            funcs: "- `applyOrdering`: x\n- `apply_ordering`: y\n",
            findings: "## `applyOrdering`\nx\n## apply_ordering\ny\n",
            rs: "pub fn applyOrdering() {}\nfn apply_ordering() {}\n",
        }
        for p, text in original.items():
            p.write_text(text, encoding="utf-8")
        before = {str(p): p.read_bytes() for p in original}

        # 1 exact `.md` duplicate
        exact = ad / "EXACT.md"; exact.write_text("x\nx\n", encoding="utf-8"); before[str(exact)] = exact.read_bytes()
        # 2 no false `new()` across modules
        newf = ad / "NEW.md"; newf.write_text("## a\n- `new()`: a\n## b\n- `new()`: b\n", encoding="utf-8"); before[str(newf)] = newf.read_bytes()
        # 3 no false `init()` across modules
        initf = ad / "INIT.md"; initf.write_text("## a\n- `init()`: a\n## b\n- `init()`: b\n", encoding="utf-8"); before[str(initf)] = initf.read_bytes()
        # 4 no false trait+impl `new`
        traitrs = src / "trait.rs"; traitrs.write_text("trait T { fn new(); }\nstruct X;\nimpl T for X { fn new() {} }\nimpl X { fn new() {} }\n", encoding="utf-8"); before[str(traitrs)] = traitrs.read_bytes()
        # 5 no false similar name
        sim = src / "similar.rs"; sim.write_text("fn apply_ordering() {}\nfn apply_ordering_domless() {}\n", encoding="utf-8"); before[str(sim)] = sim.read_bytes()
        # 6 no false prose `browser`
        prose = ad / "PROSE.md"; prose.write_text("- [DONE] Analyze `browser`\n- [DONE] Analyze `toolkit`\n", encoding="utf-8"); before[str(prose)] = prose.read_bytes()
        # 7 no false structural `---` / code fences
        structural = ad / "STRUCTURAL.md"; structural.write_text("---\n```\nx\n```\n---\n```\ny\n```\n", encoding="utf-8"); before[str(structural)] = structural.read_bytes()
        # 8 no original `src/` + `engine/` scan when root is original
        orig = Path(td) / "orig"; (orig / "src").mkdir(parents=True); (orig / "engine").mkdir()
        (orig / "src" / "a.md").write_text("x\nx\n", encoding="utf-8"); (orig / "engine" / "a.md").write_text("x\nx\n", encoding="utf-8")
        # 9 no generated target scan
        (root / "target").mkdir(); (root / "target" / "x.md").write_text("x\nx\n", encoding="utf-8")
        # 10 Rust comments/strings containing `fn` are not functions
        commentrs = src / "comments.rs"; commentrs.write_text("// fn apply_ordering() {}\nfn apply_ordering() {}\nlet s = \"fn apply_ordering() {}\";\n", encoding="utf-8"); before[str(commentrs)] = commentrs.read_bytes()

        dups = collect_duplicates(root)
        # We expect canonical duplicates in crafted cases, but no false positives/mutation.
        canonical_pairs = {(canonical(name), kind) for name, _, _, kind in dups}
        if ("apply_ordering", "not-started-after-done") not in canonical_pairs: return 2
        if ("apply_ordering", "function-duplicate") not in canonical_pairs: return 2
        if ("apply_ordering", "heading-duplicate") not in canonical_pairs: return 2
        if ("apply_ordering", "rust-fn-duplicate") not in canonical_pairs: return 2
        if any(name == "new" or name == "init" or name == "browser" for name, _, _, _ in dups): return 2
        if any(name == "apply_ordering_domless" for name, _, _, _ in dups): return 2
        if any(Path(p).name == "STRUCTURAL.md" for _, p, _, _ in dups): return 2
        if any(Path(p).name == "target" or "target" in Path(p).parts for _, p, _, _ in dups): return 2
        if collect_duplicates(orig): return 2
        # no mutation of any test project file
        for p, data in before.items():
            if Path(p).read_bytes() != data: return 2
    return 0


def main(argv: list[str] | None = None) -> int:
    argv = list(sys.argv[1:] if argv is None else argv)
    if argv == ["--self-test"]:
        rc = _self_test()
        print("self-test: ok" if rc == 0 else f"self-test: failed ({rc})", file=sys.stderr)
        return rc
    if len(argv) >= 2 and argv[0] == "--check-function":
        name = argv[1]
        root = Path(argv[2]).resolve() if len(argv) >= 3 else ROOT
        return check_function(name, root)
    root = Path(argv[0]).resolve() if argv and not argv[0].startswith("-") else ROOT
    dups = collect_duplicates(root)
    for name, rel, line, _kind in dups:
        print(f"[DUP] {name} {rel}:{line}")
    print(f"Total duplicates: {len(dups)}", file=sys.stderr)
    return 1 if dups else 0


if __name__ == "__main__":
    raise SystemExit(main())
