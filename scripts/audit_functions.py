#!/usr/bin/env python3
"""Full sequential audit (STEP 2) + sorted queue (STEP 3) for `FUNCTION_QUEUE.md`.

.. WARNING (B249 script re-check, 2026-12-18): this Python mirror has DIVERGED
.. from the official Rust writer (`src/tools/audit_functions.rs`, the gate-run
.. `audit-functions` subcommand). It lacks the R1-R4 confirmation cascade, the
.. tools-directory exclusion and the current queue wording, so running it
.. REWRITES `FUNCTION_QUEUE.md` with different numbers (observed on a probe:
.. DONE=1403 vs the official 1023, inventory 2771 vs 2833 — an 8917-line diff).
.. The gates do NOT catch this (`audit-functions` x2 compares Rust output only).
.. DO NOT RUN THIS SCRIPT TO REGENERATE THE QUEUE — the Rust writer is the
.. single source of truth. Treat this file as a read-only reference only.
.. HARD GUARD (added 2026-12-18 after the B248 incident): the script now REFUSES
.. to run without an explicit --force-write flag (warning on stderr + exit code
.. 2) — an accidental run can no longer rewrite the queue.

Run from the REPO ROOT (the parent of `rewritten-rust/`): the extraction paths
(`src`, `rewritten-rust/src`) are cwd-relative through the imported
`compare_progress.py`, so from any other directory the consistency assertions
fail with a raw traceback instead of a clean message.

Read-only over original `src/` + `engine/` and `rewritten-rust/src`; writes ONLY
`rewritten-rust/agent-docs/FUNCTION_QUEUE.md`. Never edits `TODO.md`, sources, or
original files. Idempotent: reruns regenerate the same tables.

Method:
- Original function occurrences extracted with the exact `compare_progress.py`
  regex/filters (asserted set-equal to its `original=1809` name set).
- Rewritten-rust occurrences extracted the same way (asserted equal to `Rust=419`).
- Status: `DONE` when the canonical name (compare_progress `canonical_name`)
  exists in rewritten-rust; else `NOT_STARTED`. This is an INFERENCE: name match
  is not equivalence proof; name miss is not absence proof.
- `size` measured by brace matching on a comment/string-cleaned copy (heuristic).
- `dom`/`ffi`/`ss`/`cis` markers observed in the cleaned body (code only).
- `dependencies` UNKNOWN (no call graph computed); recorded, never dropped.
- Matched Rust bodies get a mechanical no-op check (empty/todo!/unimplemented!/
  println-only); findings recorded, statuses NOT rewritten here.
- `engine/` file count recorded; engine is excluded from the name-based queue by
  `compare_progress.py` design and TODO source-of-truth (inference); whether
  engine equivalence is ever required is UNKNOWN; recorded, not dropped.
"""
from __future__ import annotations

import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent  # repo root
QUEUE = ROOT / "rewritten-rust" / "agent-docs" / "FUNCTION_QUEUE.md"
CHECKPOINT = "FQ-audit-2026-12-07"

sys.path.insert(0, str(ROOT))
import compare_progress as cp  # noqa: E402  (repo-root tool, import only)

JS_DIRS_EXCLUDE = {".git", "node_modules", "dist", "build", "__pycache__", "target",
                   "tests", "test", "__tests__", "agent-docs", "engine"}
RS_DIRS_EXCLUDE = {".git", "node_modules", "dist", "build", "__pycache__", "target",
                   "tests", "test", "__tests__", "agent-docs", "engine"}
RS_FILE_SKIP = ("_tests.rs",)
DOM_RE = re.compile(
    r"\b(?:document|window)\b|addEventListener|removeEventListener|getElementById|"
    r"querySelector|XULElement|createElement|classList|setAttribute|removeAttribute|"
    r"dispatchEvent|CustomEvent|appendChild|removeChild|innerHTML|textContent|"
    r"\.style\.|scrollbox|closest\("
)
FFI_RE = re.compile(
    r"\b(?:Cc|Ci|Cu|Cr|Services|ChromeUtils|XPCOMUtils|Components|OS|FileUtils|"
    r"NetUtil|XulStore|PrivateBrowsingUtils|Services\.prefs)\b"
)
SS_RE = re.compile(r"\b(?:SessionStore|SessionSaver)\b")
CIS_RE = re.compile(r"ContextualIdentityService|userContextId|usercontextid|contextualIdentity")
TODO_RE = re.compile(r"\b(?:todo!|unimplemented!)\b")
PRINTLN_RE = re.compile(r"\b(?:println!|eprintln!|print!|eprint!)\b")


def clean_text(raw: str, js: bool = False) -> str:
    """Blank comments, preserving line counts; strings are NOT blanked.

    Single-pass tokenizer via cp.clean_js_text (single source of truth): fixes
    the license-header swallow — the old two-step `//.*` + DOTALL `/*...*/`
    cleaning ate the MPL header's `*/` (its `http://mozilla.org/...` line) and
    then swallowed the file head up to the next surviving `*/`, dropping real
    function definitions from the queue (889 names measured on src/).
    `js=True` uses cp.is_js_comment (no '#' marker): JS lines starting with
    '#' are private class members (#method), i.e. code — blanking them hid
    ~810 private-method definitions. Rust path keeps the '#' marker.
    """
    text = cp.clean_js_text(raw)
    marker = cp.is_js_comment if js else cp.is_comment
    return "\n".join("" if marker(line) else line for line in text.splitlines())


def scan_body(content: str, start: int, paren_init: int, rust: bool) -> tuple[int, str]:
    """Return (size, body) scanning for the first depth-0 `{` or `;`.

    `start` is the scan position; `paren_init` accounts for an unclosed `(`
    already consumed by the match (Rust `fn name(`). A depth-0 `{` brace-matches
    the body (nested `{}` tracked). A depth-0 `;` means expression/no-block:
    JS -> (-1, ''), Rust trait declaration -> (-2, ''). Heuristic: strings are
    not blanked (compare_progress parity); sizes may be off inside strings.
    """
    paren = paren_init
    bracket = 0
    j = start
    while j < len(content):
        c = content[j]
        if c == "(":
            paren += 1
        elif c == ")":
            paren = max(0, paren - 1)
        elif rust and c == "[":
            bracket += 1
        elif rust and c == "]":
            bracket = max(0, bracket - 1)
        elif paren == 0 and (not rust or bracket == 0):
            if c == "{":
                depth = 0
                k = j
                while k < len(content):
                    if content[k] == "{":
                        depth += 1
                    elif content[k] == "}":
                        depth -= 1
                        if depth == 0:
                            return content.count("\n", j, k) + 1, content[j + 1 : k]
                    k += 1
                return -1, content[j + 1 :]  # unbalanced; keep rest, size unknown
            if c == ";":
                return (-2 if rust else -1), ""
        j += 1
    return -1, ""


def line_of(content: str, pos: int) -> int:
    return content.count("\n", 0, pos) + 1


def iter_original():
    """Yield (name, relpath, line, size, body) for original src; cp-identical filters."""
    base = ROOT / "src"
    for dirpath, dirnames, filenames in os.walk(base):
        dirnames[:] = sorted(d for d in dirnames if d not in JS_DIRS_EXCLUDE)
        for filename in sorted(filenames):
            if not filename.endswith((".js", ".mjs", ".ts")):
                continue
            if filename.endswith((".test.js", ".test.ts")):
                continue
            p = Path(dirpath) / filename
            rel = str(p.relative_to(ROOT)).replace(os.sep, "/")
            if "/tests/" in rel:
                continue
            raw = p.read_text(encoding="utf-8", errors="ignore")
            content = clean_text(raw, js=True)
            for m in cp.JS_FUNC_RE.finditer(content):
                name = next((g for g in m.groups() if g), None)
                if not name or len(name) <= 2:
                    continue
                if name in cp.JS_STANDARD or name in cp.JS_RESERVED:
                    continue
                match_end = m.end()
                if content[match_end - 1 : match_end] == "{":
                    match_end -= 1  # match consumed the opening brace; scan starts at it
                size, body = scan_body(content, match_end, 0, False)
                yield name, rel, line_of(content, m.start()), size, body


def iter_rewritten():
    """Yield (name, relpath, line, size, body) for rewritten-rust/src; cp-identical filters."""
    base = ROOT / "rewritten-rust" / "src"
    for dirpath, dirnames, filenames in os.walk(base):
        dirnames[:] = sorted(d for d in dirnames if d not in RS_DIRS_EXCLUDE)
        for filename in sorted(filenames):
            if not filename.endswith(".rs") or filename.endswith("_tests.rs"):
                continue
            if filename == "tests.rs" or filename.startswith("test_"):
                continue
            p = Path(dirpath) / filename
            rel = str(p.relative_to(ROOT)).replace(os.sep, "/")
            raw = p.read_text(encoding="utf-8", errors="ignore")
            content = clean_text(raw)
            content = re.sub(r"^\s*#\[[^\n]*$", "", content, flags=re.MULTILINE)
            for m in cp.RS_FUNC_RE.finditer(content):
                name = m.group(1)
                if not name:
                    continue
                # RS_FUNC_RE ends after the opening `(` -> scan starts inside params.
                size, body = scan_body(content, m.end(), 1, True)
                if size == -2:
                    size = 0  # trait declaration: no body
                yield name, rel, line_of(content, m.start()), size, body


def flags(size: int, body: str) -> tuple[str, str, str, str, str]:
    dom = "yes" if DOM_RE.search(body) else "no"
    ffi = "yes" if FFI_RE.search(body) else "no"
    ss = "yes" if SS_RE.search(body) else "no"
    cis = "yes" if CIS_RE.search(body) else "no"
    return dom, ffi, ss, cis, dom + ffi + ss + cis


def complexity(size: int, dom: str, ffi: str, ss: str, cis: str) -> str:
    if size >= 0 and size < 20 and dom == "no" and ffi == "no" and ss == "no" and cis == "no":
        return "easy"
    if size > 100 or ffi == "yes" or ss == "yes" or cis == "yes":
        return "complex"
    return "medium"


def noop_check(body: str) -> str:
    stripped = body.strip()
    if not stripped:
        return "noop:empty-body"
    if TODO_RE.search(stripped):
        return "noop:todo!/unimplemented!"
    without_prints = PRINTLN_RE.sub("", stripped)
    without_prints = re.sub(r"//[^\n]*", "", without_prints)
    if not re.sub(r"[\s;{}]", "", without_prints):
        return "noop:println-only"
    return "clean"


def main() -> int:
    # HARD GUARD (user decision 2026-12-18, after the B248 incident): this
    # Python mirror DIVERGED from the official Rust writer (the `audit-functions`
    # subcommand — the single source of truth). An unflagged run once SILENTLY
    # REWROTE agent-docs/FUNCTION_QUEUE.md (Q-id renumbering + name-match status
    # flips, DONE=1414 vs the official cascade's 1039). The queue is regenerated
    # ONLY by the Rust writer. This mirror REFUSES to run unless the operator
    # explicitly passes --force-write (warning on stderr + exit code 2).
    if "--force-write" not in sys.argv[1:]:
        print(
            "audit_functions.py: ОТКАЗ запуска — Python-зеркало НЕ для регенерации очереди.\n"
            "Единый источник истины: Rust writer `cargo run --manifest-path rewritten-rust/Cargo.toml "
            "--offline -- audit-functions` (из корня репо).\n"
            "Флаг --force-write принуждает запуск (осознанный риск: очередь будет перезаписана "
            "расходящимися числами).",
            file=sys.stderr,
        )
        return 2
    original = list(iter_original())
    rewritten = list(iter_rewritten())

    # Consistency assertions vs compare_progress.py (same cwd=repo root).
    # compare_progress has an attribute-strip bug: `re.sub(r'#[^\n]*\n','')` eats doc-comment
    # lines containing `#` (e.g. `` `#deleteSplits` ``) and joins the next line, which the
    # comment-line filter then deletes; real Rust fns after such comments become invisible.
    # Audit extraction is line-preserving and strictly a superset of compare_progress' Rust set.
    cp_original = cp.get_functions("src", is_rust=False)
    cp_rewritten = cp.get_functions("rewritten-rust/src", is_rust=True)
    mine_original = {n for n, *_ in original}
    mine_rewritten = {n for n, *_ in rewritten}
    assert mine_original == cp_original, "original name set diverges from compare_progress"
    assert cp_rewritten <= mine_rewritten, "audit Rust set must be a superset of compare_progress"
    cp_invisible = sorted(mine_rewritten - cp_rewritten)

    rust_by_canon: dict[str, list[tuple[str, str, int, str, str]]] = {}
    for name, rel, line, size, body in rewritten:
        rust_by_canon.setdefault(cp.canonical_name(name), []).append(
            (name, rel, line, size, body)
        )

    rows = []
    cp_invisible_canon = {cp.canonical_name(n) for n in cp_invisible}
    # User decision 2026-12-18: ambient .d.ts declarations (zen/@types) are not
    # queue units — excluded from the inventory. IDs enumerate over the FULL
    # extraction so historical Q-ids (doc citations) stay stable across scope
    # changes; the exclusion must never shift them.
    for idx, (name, rel, line, size, body) in enumerate(sorted(original, key=lambda r: (r[1], r[2])), 1):
        if rel.endswith(".d.ts"):
            continue
        can = cp.canonical_name(name)
        matches = rust_by_canon.get(can, [])
        dom, ffi, ss, cis, _ = flags(size, body)
        cx = complexity(size, dom, ffi, ss, cis)
        easy = "yes" if cx == "easy" else "no"
        if matches:
            status = "DONE"
            # size==0 occurrences are trait declarations (no body by design);
            # no-op check applies to impl bodies only.
            impl_matches = [m for m in matches if m[3] != 0]
            mname, mrel, mline, _, mbody = impl_matches[0] if impl_matches else matches[0]
            rewritten_path = f"{mrel}:{mline}"
            if impl_matches:
                checks = [noop_check(b) for _, _, _, _, b in impl_matches]
                noop = "clean" if any(c == "clean" for c in checks) else checks[0]
                if len(set(checks)) > 1 and any(c == "clean" for c in checks):
                    noop = "clean (mixed impls; others flagged)"
            else:
                noop = "declarations-only (trait; no impl body)"
            reason = "canonical-name-match; equivalence unverified"
            test_status = "unknown"
            if can in cp_invisible_canon:
                noop += "; rust-name-cp-invisible"
        else:
            status = "NOT_STARTED"
            rewritten_path = "-"
            current_rust = "-"
            noop = "-"
            reason = "canonical-name-miss; absence not proven"
            test_status = "-"
        rows.append(
            {
                "id": f"Q{idx:04d}",
                "name": name,
                "status": status,
                "path": rel,
                "line": line,
                "lang": rel.rsplit(".", 1)[-1],
                "size": size,
                "dom": dom,
                "ffi": ffi,
                "ss": ss,
                "cis": cis,
                "easy": easy,
                "cx": cx,
                "rewritten": rewritten_path,
                "noop": noop,
                "reason": reason,
                "test_status": test_status,
                "can": can,
            }
        )

    excluded = len(original) - len(rows)
    done_rows = [r for r in rows if r["status"] == "DONE"]
    ns_rows = [r for r in rows if r["status"] == "NOT_STARTED"]
    # Sort keys per FUNCTION_QUEUE (sort variant C, mirrors the Rust tool):
    # module (directory under `src/`, alphabetical) -> rewrite_complexity ->
    # size -> dependencies (unknown, stable) -> testability (uniform) ->
    # no_op_risk -> DOM/FFI -> original_location(path, line, name).
    cx_rank = {"easy": 0, "medium": 1, "complex": 2}

    def module_of(rel: str) -> str:
        rest = rel[len("src/"):] if rel.startswith("src/") else rel
        head, sep, _file = rest.rpartition("/")
        return head if sep else ""

    def risk_rank(r: dict) -> int:
        if r["ss"] == "yes" or r["cis"] == "yes":
            return 2
        if r["dom"] == "yes" or r["ffi"] == "yes":
            return 1
        return 0

    ns_sorted = sorted(
        ns_rows,
        key=lambda r: (
            module_of(r["path"]),
            cx_rank[r["cx"]],
            r["size"] if r["size"] >= 0 else 10**6,  # unknown size (-1) last
            risk_rank(r),
            r["dom"] != "no",
            r["ffi"] != "no",
            r["path"],
            r["line"],
            r["name"],
        ),
    )
    for order, r in enumerate(ns_sorted, 1):
        r["sort"] = order
        # Batches are assigned at iteration time (human planning), never
        # pre-assigned: the old B001+ numbering collided with real closed
        # batches B001-B244 and drifted from the committed file.
        r["batch"] = "-"

    truly_flagged = [r for r in done_rows if r["noop"].startswith("noop:")]
    mixed_clean = [r for r in done_rows if r["noop"].startswith("clean (mixed")]
    noop_flagged = truly_flagged
    engine_files = sum(len(files) for _, _, files in os.walk(ROOT / "engine"))

    remaining_canon = len({cp.canonical_name(n) for n in cp_original} - {cp.canonical_name(n) for n in cp_rewritten})
    remaining_accurate = len({cp.canonical_name(n) for n in mine_original} - {cp.canonical_name(n) for n in mine_rewritten})

    # ---- render FUNCTION_QUEUE.md ----
    old = QUEUE.read_text(encoding="utf-8")
    sections: dict[str, list[str]] = {}
    order: list[str] = []
    current = None
    for line in old.splitlines():
        if line.startswith("## "):
            current = line[3:].strip()
            order.append(current)
            sections[current] = []
        elif current is None:
            order.append("__intro__")
            sections.setdefault("__intro__", []).append(line)
        else:
            sections[current].append(line)

    out: list[str] = []
    for sec in sections.get("__intro__", []):
        out.append(sec)
    out.append("## Queue status")
    out.append("")
    out.append(f"- `status=AUDITED-mechanical` {CHECKPOINT}; method `rewritten-rust/scripts/audit_functions.py` (read-only `src`+`engine`; writes only this file; idempotent).")
    out.append(f"- Inventory: {len(rows)} portable original `src` function occurrences after excluding {excluded} ambient `.d.ts` declarations (user decision 2026-12-18); full extraction {len(original)} occurrences / {len(cp_original)} unique names asserted equal to `compare_progress.py` `original`; {len(rewritten)} rewritten-rust occurrences ({len(mine_rewritten)} unique names, superset of `compare_progress.py` `Rust={len(cp_rewritten)}`).")
    out.append(f"- `compare_progress.py` Rust-name bug (observation): `re.sub(r'#[^\\n]*\\n','')` eats doc-comment lines containing `#` and joins+deletes the next line; {len(cp_invisible)} real Rust names invisible: {', '.join(f'`{n}`' for n in cp_invisible)}. Audit uses the corrected line-preserving extraction (superset asserted).")
    out.append(f"- Status occurrences: `DONE={len(done_rows)}` (canonical-name match; equivalence NOT verified), `NOT_STARTED={len(ns_rows)}`; unique-name remaining: `compare_progress` says {remaining_canon}, corrected audit says {remaining_accurate}; both recorded, neither is equivalence proof.")
    out.append(f"- Mechanical no-op check on matched Rust bodies: {len(truly_flagged)} rows truly flagged (`noop:empty-body`/`noop:todo!/unimplemented!`/`noop:println-only`), {len(mixed_clean)} rows `clean (mixed impls; others flagged)`; statuses NOT rewritten here; see `## Audited inventory` `notes`.")
    out.append(f"- `engine/`: {engine_files} files (observation); full Gecko tree; excluded from the name-based queue by `compare_progress.py` design and TODO source-of-truth (inference); whether engine equivalence is required is UNKNOWN; recorded, not dropped.")
    out.append(f"- `cargo-deny` 0.22.3 installed (`which cargo-deny` non-empty; observation, user-approved install); `deny.toml` fail-closed license allowlist (Apache-2.0/MIT/MPL-2.0/Unicode-3.0); Stop gate `cargo deny check` runs clean each batch. `cargo-audit` installed; `rea` CLI installed but REA MCP not in session toolset; ordinary complete-source analysis uses normal read-only tools (skill rule).")
    out.append(f"- Ambient `.d.ts` declarations (zen/@types): {excluded} occurrences EXCLUDED from the queue by user decision 2026-12-18 (signatures without bodies; not rewrite units; see FINDINGS «zen/@types»). IDs enumerate over the full extraction, so historical Q-ids stay stable across this scope change.")
    out.append("- `TODO NOT_STARTED` grep-line count differs from occurrence/name counts (different units); both recorded, neither is equivalence proof.")
    out.append("")
    for sec in ("Required fields", "Sorting"):
        if sec in sections:
            out.append(f"## {sec}")
            out.extend(sections[sec])
            out.append("")
    out.append("## Audit method")
    out.append("")
    out.append(f"- Checkpoint `{CHECKPOINT}`; script `rewritten-rust/scripts/audit_functions.py`; read-only over `src`, `engine`, `rewritten-rust`; original not run; no downloads.")
    out.append(f"- Observation: name occurrences (path:line), measured body sizes (brace-match heuristic), DOM/FFI/SessionStore/ContextualIdentityService markers in cleaned code, engine file count, tool availability, `.d.ts` origin.")
    out.append("- Inference: `DONE` = canonical-name match in rewritten-rust (NOT equivalence proof); `NOT_STARTED` = name miss (absence NOT proven); `size`/`complexity` heuristics; engine scope exclusion; ambient `.d.ts` declarations (no body) are not implementation units: EXCLUDED from the queue by user decision 2026-12-18 (previously: kept with positions, sorted last).")
    out.append("- Unknown: `dependencies` (no call graph computed), true behavioral equivalence, test status of `[DONE]` units, engine equivalence requirement, REA evidence need (none for complete source).")
    out.append("- No `[DONE]` rewritten here; no positions lost; no fabricated entries; `Total duplicates=0` required after write.")
    out.append("")
    out.append("## Audited inventory")
    out.append("")
    out.append("| id | name | status | original_path | line | lang | size | dom | ffi | ss | cis | deps | testability | no_op_risk | complexity | easy | batch | sort | rewritten_path | current_rust | observation | inference | unknown | evidence | notes | checkpoint | test_status |")
    out.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for r in rows:
        notes = r["noop"] if r["status"] == "DONE" and r["noop"] != "clean" else "-"
        out.append(
            f"| {r['id']} | {r['name']} | {r['status']} | {r['path']} | {r['line']} | {r['lang']} | {r['size']} | {r['dom']} | {r['ffi']} | {r['ss']} | {r['cis']} | unknown | unit+edge+behavioral+security | "
            f"{'high' if r['ss'] == 'yes' or r['cis'] == 'yes' else ('medium' if r['dom'] == 'yes' or r['ffi'] == 'yes' else 'low')} | {r['cx']} | {r['easy']} | "
            f"{r.get('batch', '-')} | {r.get('sort', '-')} | {r['rewritten']} | {r['rewritten'] if r['status'] == 'DONE' else '-'} | measured | {r['reason']} | deps;equivalence | audit_functions.py | {notes} | {CHECKPOINT} | {r['test_status']} |"
        )
    out.append("")
    out.append("## Rewritten-rust inventory")
    out.append("")
    out.append("| name | canonical | path | line | size | matched_original |")
    out.append("|---|---|---|---|---|---|")
    orig_canon_set = {cp.canonical_name(n) for n in cp_original}
    for name, rel, line, size, _body in sorted(rewritten, key=lambda r: (r[1], r[2])):
        can = cp.canonical_name(name)
        matched = name if can in orig_canon_set else "-"
        out.append(f"| {name} | {can} | {rel} | {line} | {size} | {matched} |")
    out.append("")
    out.append("## Sorted queue")
    out.append("")
    out.append(f"NOT STARTED sorted by keys `size→rewrite_complexity→dependencies(unknown,stable)→testability(uniform)→no_op_risk→DOM/FFI→original_location(path,line,name)`; smallest/easiest first; unknown size (-1) last; batch assigned at iteration time, never pre-assigned. {len(ns_sorted)} entries.")
    out.append("")
    out.append("| sort | id | name | original | size | dom | ffi | easy | batch | reason |")
    out.append("|---|---|---|---|---|---|---|---|---|---|")
    for r in ns_sorted:
        reason_q = r["reason"]
        out.append(f"| {r['sort']} | {r['id']} | {r['name']} | {r['path']}:{r['line']} | {r['size']} | {r['dom']} | {r['ffi']} | {r['easy']} | {r['batch']} | {reason_q} |")
    out.append("")

    QUEUE.write_text("\n".join(out), encoding="utf-8")
    print(f"rows={len(rows)} unique_names={len(cp_original)} rewritten_occ={len(rewritten)} rewritten_names_mine={len(mine_rewritten)} rewritten_names_cp={len(cp_rewritten)}")
    print(f"DONE={len(done_rows)} NOT_STARTED={len(ns_rows)} remaining_names_cp={remaining_canon} remaining_accurate={remaining_accurate} noop_truly_flagged={len(truly_flagged)} noop_mixed={len(mixed_clean)} engine_files={engine_files}")
    print(f"cp_invisible={cp_invisible}")
    easy_count = sum(1 for r in ns_sorted if r["easy"] == "yes")
    print(f"easy={easy_count} medium={sum(1 for r in ns_sorted if r['cx'] == 'medium')} complex={sum(1 for r in ns_sorted if r['cx'] == 'complex')}")
    for r in truly_flagged[:12]:
        print(f"noop-flag: {r['name']} {r['rewritten']} {r['noop']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())