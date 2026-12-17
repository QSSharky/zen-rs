// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
#![forbid(unsafe_code)]
//! Port of `rewritten-rust/scripts/audit_functions.py`: the full sequential
//! audit (STEP 2) + sorted queue (STEP 3) that regenerates
//! `rewritten-rust/agent-docs/FUNCTION_QUEUE.md`.
//!
//! Read-only over original `src/` + `engine/` and `rewritten-rust/src`;
//! writes ONLY the queue file. Never edits `TODO.md`, sources, or original
//! files. Idempotent: reruns regenerate the same tables.
//!
//! CLI: `audit-functions [--root PATH] [--serial]`. The `--root` override is
//! an additive extension (the Python script derived ROOT from its own file
//! location and accepted no arguments); with no `--root` the repo root is
//! discovered the same way (walk-up from the executable, cwd fallback), so
//! the Python-form invocation behaves identically. `--serial` forces the
//! single-threaded reference execution (A/B determinism checks).
//!
//! Faithfulness notes:
//! - Extraction reuses `compare_progress`' single source of truth: the same
//!   `JS_FUNC_RE`/`RS_FUNC_RE` literals, `JS_STANDARD`/`JS_RESERVED` filters,
//!   `clean_js_text` tokenizer and comment-line markers (`is_js_comment` for
//!   JS, `is_comment` with the `#` marker for Rust), exactly like the Python
//!   `import compare_progress as cp`.
//! - `clean_text` blanks (not removes) comment lines and rejoins with `\n`;
//!   `splitlines` uses Python's exotic-break semantics (`py_splitlines`).
//! - `scan_body` is the brace/paren/bracket matcher: depth-0 `{` brace-matches
//!   the body (size = newlines in span + 1), depth-0 `;` yields -1 (JS) / -2
//!   (Rust trait declaration, remapped to 0 by the caller), unbalanced `{`
//!   yields (-1, rest). Strings are NOT blanked (compare_progress parity);
//!   sizes may be off inside strings (heuristic, as in Python).
//! - Performance (documented deviation, behaviour-identical): line numbers use
//!   per-file precomputed `\n` offsets with binary search instead of Python's
//!   quadratic `count("\n", 0, pos)`; the single walk per tree feeds every
//!   consumer (rows, rewritten inventory, engine count is its own raw walk,
//!   exactly as in Python).
//! - Performance (multithreading, user decision 2026-12-16, behaviour-identical):
//!   the six independent scan/assert phases (original extraction, rewritten
//!   extraction, the two `compare_progress` assertion scans, test citations,
//!   engine count) run concurrently via `std::thread::scope`; the per-row
//!   audit cascade runs on a dynamic work queue over
//!   `available_parallelism()` threads; the engine walk chunks its top-level
//!   directories. Determinism is by construction: every task is a pure
//!   function of immutable shared inputs, results are re-collected in walk/
//!   index order, the cascade counters are re-derived by tallying row tags,
//!   and pass 2 / sorting / batching / rendering stay sequential, so stdout
//!   and the regenerated queue are byte-identical to the sequential run
//!   (verified via `--serial`, which forces inline single-threaded execution;
//!   error precedence inside a phase follows the historical sequential order).
//! - Assertions mirror the Python `assert`s: the original name set must equal
//!   `compare_progress.get_functions("src")` and the audit Rust set must be a
//!   superset of `get_functions("rewritten-rust/src")`; a failure returns
//!   `ToolError::Assert` (exit code 1, like an uncaught Python assert). The
//!   compared paths are passed as absolute paths derived from the repo root;
//!   `get_functions`' `/tests/` substring test yields the same name set for
//!   absolute and relative paths unless the repository path itself contains
//!   `/tests/` (it does not here; recorded as the only behavioural difference
//!   from the cwd-relative Python call).
//! - The Rust attribute strip `(?m)^\s*#\[[^\n]*$` is line-preserving in the
//!   literal itself, but `\s*` can consume preceding blank lines before an
//!   attribute (Python `\s` matches `\n`); both languages behave identically
//!   here because the same pattern is used. Recorded pending item: the
//!   compare_progress attribute strip `#[^\n]*\n` newline-eating hazard and
//!   its `is_comment('#')` doc-comment interaction are NOT fixed here (listed
//!   separately, not silently changed).
//! - The queue rendering keeps the historical method-reference string
//!   `rewritten-rust/scripts/audit_functions.py` and every static bullet
//!   (including the literal `re.sub(r'#[^\n]*\n','')` text and the
//!   `cargo-deny 0.22.3 installed` bullet) verbatim, so regenerated queues
//!   are byte-comparable with the Python-generated ones.
//! - `engine_files` uses a raw walk with NO exclusions (verbatim
//!   `os.walk(ROOT / "engine")`); the parity anchor is 554987.
//! - Python `str.strip()`/`\s` treat 0x1c-0x1e as whitespace while Rust's
//!   `trim()`/`\s` follow the Unicode White_Space property; the difference is
//!   unreachable for the bodies/markers used here (recorded, not fixed).
//! - The ported `TODO_RE`/`PRINTLN_RE` literals keep their trailing `\b`
//!   after `!` exactly as in Python (a recorded quirk of the original
//!   patterns; ported verbatim, not corrected).
//! - Collision guard (intentional deviation, post-B060, user criterion
//!   «DONE только подтверждённые»): Python marks a row DONE whenever ANY
//!   rewrite shares its canonical name, so a name duplicated across original
//!   occurrences (e.g. `forEach` x43) flips ALL of them to DONE although at
//!   most one port can exist. Here a row is confirmed DONE only when its
//!   canonical name is UNIQUE on the original side and matches a rewrite;
//!   colliding names stay NOT_STARTED with a `canonical-name-collision`
//!   reason. The name-match equivalence premise is unchanged; only the
//!   false attribution is fixed.
//! - Confirmation cascade (intentional deviation, post-B060, user decisions
//!   «DONE только подтверждённые» + T=0.6): a name match alone no longer
//!   flips a row to DONE. R1: ambient `.d.ts` rows never DONE (not
//!   implementation units). R2: empty-original (comment-only body) rows with
//!   a name match mirror DONE (nothing to compare). R3: a real original whose
//!   counterparts are ALL stubs demotes — stub signals: `// Mocked` line
//!   marker in the raw rewrite body, no-op pattern, micro body (<= 3 tokens
//!   with similarity < 0.2 against an original of >= 4 tokens), declaration-
//!   only (trait declaration without impl). The micro-body signal is waived
//!   per candidate only when BOTH hold (B175): a test-origin citation
//!   confirms the row, AND the candidate's OWN doc comment claims this
//!   row's file:line — the citation is direct evidence while the micro
//!   rule is lexical-only (a faithful one-line mirror scores ~0 on
//!   vocabulary alone — the Q1228/Q1229 lesson), and the doc claim keeps
//!   cross-module name collisions from confirming a row through another
//!   file's port (the Q1803/Q1881/Q1893 lesson); every other signal
//!   demotes unconditionally. R4: a test-file origin citation
//!   (comment-line `file:line[-line]` + the canonical name as a full segment
//!   of the test's `use rewritten_rust::...` imports) confirms; colliding
//!   names otherwise confirm via a UNIQUE body-similarity winner >= 0.60
//!   (ties at the max confirm nothing). R4 path selection (post-B109):
//!   when several real counterparts share the canonical name, the citing
//!   test's import segments pick the candidate path (most segment matches
//!   in the rel path, unique max; ties fall back to body similarity, then
//!   scan order) — the blind first-match could attribute a row to another
//!   module's same-named port. Similarity = token-normalized
//!   (camelCase-aware) difflib ratio WITHOUT autojunk (`seq_ratio_nojunk`);
//!   autojunk collapses long token soup and was observed to zero genuine
//!   ports during the pilot.
//!
//! Pending items (listed, not silently fixed):
//! - `RS_FUNC_RE` generic-blindness (`fn name<T>(` does not match) — shared
//!   with compare_progress; FIXED there (approved — goal §5): generic
//!   parameter lists now match; this module picks the pattern up via
//!   `compare_progress::rs_func_regex()`.
//! - `JS_FUNC_RE` call-site alternative 3 (`name(...) {`) can match method
//!   calls; FIXED there (approved — goal §5): a fourth alternative now
//!   captures brace-bodied higher-order-call callbacks (filter/map/forEach/…
//!   — arrow or function, optional async) under the HOF method name, so
//!   callbacks with a nested call in their parameter area are no longer
//!   missed; alt-3 artifacts remain by design (real handler bodies under
//!   the method name) and are listed in FINDINGS. This module picks the
//!   pattern up via `compare_progress::js_func_regex()`; the name-capture
//!   group range here follows it (`1..=4`).
//! - `scan_body` string braces (heuristic size inside strings); listed.
//! - compare_progress attr-strip newline-eating hazard; listed.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;
use std::thread::ScopedJoinHandle;

use regex::Regex;

use super::check_duplicates::resolve_path_arg;
use super::compare_progress::{
    clean_js_text, get_functions, is_comment, is_js_comment, JS_RESERVED, JS_STANDARD,
};
use super::{
    canonical_name, decode_utf8_ignore, list_dir_level, print_out, py_list_repr, py_splitlines,
    read_file_bytes, resolve_repo_root, seq_ratio_nojunk, ToolError, ToolResult,
};

/// Regeneration checkpoint stamp (verbatim `CHECKPOINT`).
pub const CHECKPOINT: &str = "FQ-audit-2026-12-07";

/// Directory exclusions for the original `src` walk (verbatim
/// `JS_DIRS_EXCLUDE`, 11 entries).
pub const JS_DIRS_EXCLUDE: [&str; 11] = [
    ".git",
    "node_modules",
    "dist",
    "build",
    "__pycache__",
    "target",
    "tests",
    "test",
    "__tests__",
    "agent-docs",
    "engine",
];

/// Directory exclusions for the rewritten-rust `src` walk (verbatim
/// `RS_DIRS_EXCLUDE`; same 11 entries as the JS side).
pub const RS_DIRS_EXCLUDE: [&str; 11] = [
    ".git",
    "node_modules",
    "dist",
    "build",
    "__pycache__",
    "target",
    "tests",
    "test",
    "__tests__",
    "agent-docs",
    "engine",
];

/// Marker for a size key standing in for unknown/negative sizes in the sort
/// (verbatim `10**6`).
const SIZE_UNKNOWN_KEY: i64 = 1_000_000;

struct AuditRegexes {
    dom: Regex,
    ffi: Regex,
    ss: Regex,
    cis: Regex,
    todo: Regex,
    println: Regex,
    line_comment: Regex,
    ws_punct: Regex,
    attr_strip: Regex,
    camel_split: Regex,
    alnum_run: Regex,
    stub_marker: Regex,
    cite: Regex,
    use_stmt: Regex,
    non_seg: Regex,
}

/// DOM marker pattern (verbatim `DOM_RE`).
const DOM_RE: &str = r"\b(?:document|window)\b|addEventListener|removeEventListener|getElementById|querySelector|XULElement|createElement|classList|setAttribute|removeAttribute|dispatchEvent|CustomEvent|appendChild|removeChild|innerHTML|textContent|\.style\.|scrollbox|closest\(";
/// FFI marker pattern (verbatim `FFI_RE`).
const FFI_RE: &str = r"\b(?:Cc|Ci|Cu|Cr|Services|ChromeUtils|XPCOMUtils|Components|OS|FileUtils|NetUtil|XulStore|PrivateBrowsingUtils|Services\.prefs)\b";
/// SessionStore marker pattern (verbatim `SS_RE`).
const SS_RE: &str = r"\b(?:SessionStore|SessionSaver)\b";
/// ContextualIdentityService marker pattern (verbatim `CIS_RE`).
const CIS_RE: &str = r"ContextualIdentityService|userContextId|usercontextid|contextualIdentity";
/// No-op macro pattern (verbatim `TODO_RE`; trailing `\b` quirk ported as-is).
const TODO_RE: &str = r"\b(?:todo!|unimplemented!)\b";
/// Print macro pattern (verbatim `PRINTLN_RE`; trailing `\b` quirk as-is).
const PRINTLN_RE: &str = r"\b(?:println!|eprintln!|print!|eprint!)\b";
/// Line-comment stripper for the println-only check (verbatim).
const LINE_COMMENT_RE: &str = r"//[^\n]*";
/// Whitespace/`;`/`{`/`}` residue class (verbatim `[\s;{}]`).
const WS_PUNCT_RE: &str = r"[\s;{}]";
/// Rust attribute line strip, line-preserving (verbatim
/// `re.sub(r"^\s*#\[[^\n]*$", "", content, flags=re.MULTILINE)`).
const ATTR_STRIP_RE: &str = r"(?m)^\s*#\[[^\n]*$";
/// camelCase boundary split for body-similarity token normalization (the
/// pilot-validated `([a-z0-9])([A-Z])` -> `\1_\2` step).
const CAMEL_SPLIT_RE: &str = r"([a-z0-9])([A-Z])";
/// Alphanumeric run extractor for body-similarity token normalization.
const ALNUM_RUN_RE: &str = r"[A-Za-z0-9]+";
/// Stub marker: a line comment starting with `Mocked` (case-sensitive) marks
/// the enclosing rewrite function as a mock placeholder, not a port. Matched
/// per raw line (no `(?m)`: `[ \t]*` instead of `\s*` so the anchor cannot
/// cross newlines).
const STUB_MARKER_RE: &str = r"^[ \t]*(?://+|\*+|/\*)[ \t]*Mocked\b";
/// Test-origin citation in a comment line: `basename.(sys.)mjs|js|ts:LINE`
/// or `:LINE-LINE`.
const CITE_RE: &str = r"([A-Za-z0-9_.-]+\.(?:sys\.mjs|mjs|js|ts)):(\d+)(?:-(\d+))?";
/// `use rewritten_rust::...;` import statement (whole file, multi-line
/// brace blocks included: `[^;]` spans newlines).
const USE_STMT_RE: &str = r"use\s+rewritten_rust::([^;]+);";
/// Segment separator for import-token extraction.
const NON_SEG_RE: &str = r"[^A-Za-z0-9_]+";

/// Body-similarity threshold for confirming a colliding-name row (user
/// decision T=0.60 in the post-B060 cascade design; unique-winner rule).
const SIM_CONFIRM_THRESHOLD: f64 = 0.60;
/// Micro-body stub guards: rewrite body tokens <= 3 AND similarity < 0.2 AND
/// original substance >= 4 tokens (calibrated on the DONE-375 + revoked-472
/// pilot; includes the Q2080 borderline).
const STUB_MICRO_RW_TOKENS: usize = 3;
const STUB_MICRO_SIM: f64 = 0.2;
const STUB_MIN_ORIG_TOKENS: usize = 4;
/// Medium-similarity clustering (batching): anchor similarity threshold and
/// maximum cluster size (user decision: clusters of 2-4 similar, dissimilar
/// one-by-one; module-local).
const MEDIUM_CLUSTER_SIM: f64 = 0.5;
const MEDIUM_CLUSTER_MAX: usize = 4;
/// Easy batch sizes (user decision): size <= 5 lines -> up to 10 per
/// module-local batch; size 6-19 -> 3 per batch.
const EASY_TINY_MAX_SIZE: i64 = 5;
const EASY_TINY_BATCH: usize = 10;
const EASY_SMALL_BATCH: usize = 3;
/// Batch numbering continues the historical work-package sequence: B001-B060
/// are closed packages (git/FINDINGS), so the queue's planning labels start
/// at B061 to stay unambiguous.
const BATCH_NO_START: usize = 60;

fn regexes() -> ToolResult<&'static AuditRegexes> {
    static CACHE: OnceLock<Result<AuditRegexes, String>> = OnceLock::new();
    let built = CACHE.get_or_init(|| {
        let mk = |p: &str| Regex::new(p).map_err(|e| e.to_string());
        Ok(AuditRegexes {
            dom: mk(DOM_RE)?,
            ffi: mk(FFI_RE)?,
            ss: mk(SS_RE)?,
            cis: mk(CIS_RE)?,
            todo: mk(TODO_RE)?,
            println: mk(PRINTLN_RE)?,
            line_comment: mk(LINE_COMMENT_RE)?,
            ws_punct: mk(WS_PUNCT_RE)?,
            attr_strip: mk(ATTR_STRIP_RE)?,
            camel_split: mk(CAMEL_SPLIT_RE)?,
            alnum_run: mk(ALNUM_RUN_RE)?,
            stub_marker: mk(STUB_MARKER_RE)?,
            cite: mk(CITE_RE)?,
            use_stmt: mk(USE_STMT_RE)?,
            non_seg: mk(NON_SEG_RE)?,
        })
    });
    built.as_ref().map_err(|m| ToolError::Regex(m.clone()))
}

/// Byte offsets of every `\n` in `content` (precomputed once per file; line
/// numbers come from a binary search instead of Python's quadratic
/// `count("\n", 0, pos)`).
fn line_starts(content: &str) -> Vec<usize> {
    content
        .bytes()
        .enumerate()
        .filter(|(_, b)| *b == b'\n')
        .map(|(i, _)| i)
        .collect()
}

/// Python `content.count("\n", 0, pos) + 1`.
fn line_at(starts: &[usize], pos: usize) -> usize {
    starts.partition_point(|&p| p < pos) + 1
}

/// Python `content.count("\n", j, k)` via precomputed offsets.
fn newlines_between(starts: &[usize], j: usize, k: usize) -> i64 {
    let hi = starts.partition_point(|&p| p < k);
    let lo = starts.partition_point(|&p| p < j);
    (hi - lo) as i64
}

/// One extracted function occurrence: `(name, relpath, line, size, body)`.
#[derive(Debug, Clone)]
pub struct Occ {
    pub name: String,
    pub rel: String,
    pub line: usize,
    pub size: i64,
    pub body: String,
    /// R3 stub signal: a `// Mocked` line marker falls inside this
    /// occurrence's line range in the RAW file (comment-blanked bodies hide
    /// the marker, so the scan runs over the raw text). Rewrite side only;
    /// always `false` for original occurrences.
    pub stub_marked: bool,
    /// B175 port-side origin claim: the original `basename:LINE[-LINE]`
    /// citations found in the contiguous comment/attribute block directly
    /// above this occurrence (the doc comment). Rewrite side only; always
    /// empty for original occurrences. Feeds the refined R3 micro-body
    /// waiver (a cited row whose candidate port's own doc claims THIS
    /// row's line keeps the micro signal waived).
    pub doc_cites: Vec<(String, usize, usize)>,
}

/// Comment-line blanking over the `clean_js_text` output (verbatim
/// `clean_text`: comment lines become empty strings, line count preserved,
/// strings are NOT blanked; `js` selects the JS marker set without `#`).
fn clean_text(raw: &str, js: bool) -> String {
    let text = clean_js_text(raw);
    let marker: fn(&str) -> bool = if js { is_js_comment } else { is_comment };
    let lines = py_splitlines(&text);
    let mut out: Vec<&str> = Vec::with_capacity(lines.len());
    for line in lines {
        out.push(if marker(line) { "" } else { line });
    }
    out.join("\n")
}

/// Brace/paren/bracket body matcher (verbatim `scan_body`). Returns
/// `(size, body)`: a depth-0 `{` brace-matches the body (size = newlines in
/// the span + 1); a depth-0 `;` means expression/no-block: JS -> `(-1, "")`,
/// Rust trait declaration -> `(-2, "")`; an unbalanced `{` yields
/// `(-1, rest)`; running off the end yields `(-1, "")`. `start` is a byte
/// offset (Python char offsets are order-equivalent here: every delimiter is
/// ASCII and positions are always character boundaries).
pub fn scan_body(
    content: &str,
    starts: &[usize],
    start: usize,
    paren_init: i64,
    rust: bool,
) -> (i64, String) {
    let mut paren = paren_init;
    let mut bracket: i64 = 0;
    let mut j = start;
    while j < content.len() {
        let Some(c) = content[j..].chars().next() else {
            break;
        };
        let len_utf8 = c.len_utf8();
        let mut handled = false;
        if c == '(' {
            paren += 1;
            handled = true;
        } else if c == ')' {
            paren = std::cmp::max(0, paren - 1);
            handled = true;
        } else if rust && c == '[' {
            bracket += 1;
            handled = true;
        } else if rust && c == ']' {
            bracket = std::cmp::max(0, bracket - 1);
            handled = true;
        }
        if !handled && paren == 0 && (!rust || bracket == 0) {
            if c == '{' {
                let mut depth: i64 = 0;
                let mut k = j;
                while k < content.len() {
                    let Some(ck) = content[k..].chars().next() else {
                        break;
                    };
                    if ck == '{' {
                        depth += 1;
                    } else if ck == '}' {
                        depth -= 1;
                        if depth == 0 {
                            let size = newlines_between(starts, j, k) + 1;
                            return (size, content[j + 1..k].to_string());
                        }
                    }
                    k += ck.len_utf8();
                }
                // unbalanced; keep rest, size unknown
                return (-1, content[j + 1..].to_string());
            }
            if c == ';' {
                return (if rust { -2 } else { -1 }, String::new());
            }
        }
        j += len_utf8;
    }
    (-1, String::new())
}

/// Relative path with forward slashes (verbatim
/// `str(p.relative_to(ROOT)).replace(os.sep, "/")`; the fallback keeps the
/// full path should `strip_prefix` ever fail, which is unreachable for walks
/// rooted under the repo root).
fn rel_of(repo_root: &Path, path: &Path) -> String {
    let rel = path.strip_prefix(repo_root).unwrap_or(path);
    rel.to_string_lossy().replace('\\', "/")
}

/// Walk `base` in `os.walk(topdown=True)` DFS-preorder with the given
/// directory-name exclusions applied at every level below `base` (the base
/// itself is never filtered), files sorted, dirs sorted, directory errors
/// swallowed (verbatim `onerror=None`).
fn walk_files_dfs(base: &Path, exclude: &[&str]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let mut stack = vec![base.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let (files, dirs) = match list_dir_level(&dir) {
            Ok(v) => v,
            Err(_) => continue,
        };
        out.extend(files);
        let mut sub: Vec<PathBuf> = dirs
            .into_iter()
            .filter(|d| {
                let n = d
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                !exclude.contains(&n.as_str())
            })
            .collect();
        // Reverse so the first (sorted) dir is processed next: DFS preorder.
        sub.reverse();
        stack.extend(sub);
    }
    out
}

/// Original `src` occurrences (verbatim `iter_original`: cp-identical filters,
/// `errors='ignore'` decoding, first-non-empty-group naming, the opening-brace
/// back-off, `paren_init=0`, `rust=false`).
fn iter_original(repo_root: &Path) -> ToolResult<Vec<Occ>> {
    let js_rx = super::compare_progress::js_func_regex()?;
    let base = repo_root.join("src");
    let mut out: Vec<Occ> = Vec::new();
    for path in walk_files_dfs(&base, &JS_DIRS_EXCLUDE) {
        let fname = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if !(fname.ends_with(".js") || fname.ends_with(".mjs") || fname.ends_with(".ts")) {
            continue;
        }
        if fname.ends_with(".test.js") || fname.ends_with(".test.ts") {
            continue;
        }
        let rel = rel_of(repo_root, &path);
        if rel.contains("/tests/") {
            continue;
        }
        let bytes = read_file_bytes(&path)?;
        let raw = decode_utf8_ignore(&bytes);
        let content = clean_text(&raw, true);
        let starts = line_starts(&content);
        for caps in js_rx.captures_iter(&content) {
            let Some(full) = caps.get(0) else { continue };
            // First non-empty group wins (Python `next((g for g in m.groups()
            // if g), None)`).
            let name = (1..=4)
                .filter_map(|g| caps.get(g).map(|m| m.as_str()))
                .find(|g| !g.is_empty());
            let Some(name) = name else { continue };
            if name.chars().count() <= 2 {
                continue;
            }
            if JS_STANDARD.contains(&name) || JS_RESERVED.contains(&name) {
                continue;
            }
            let mut match_end = full.end();
            if match_end >= 1 && content.as_bytes()[match_end - 1] == b'{' {
                // match consumed the opening brace; scan starts at it
                match_end -= 1;
            }
            let (size, body) = scan_body(&content, &starts, match_end, 0, false);
            out.push(Occ {
                name: name.to_string(),
                rel: rel.clone(),
                line: line_at(&starts, full.start()),
                size,
                body,
                stub_marked: false,
                doc_cites: Vec::new(),
            });
        }
    }
    Ok(out)
}

/// Rewritten-rust `src` occurrences (verbatim `iter_rewritten`: the `_tests.rs`
/// / `tests.rs` / `test_*` skips, `errors='ignore'`, the line-preserving
/// attribute strip, `paren_init=1`, `rust=true`, `-2` remapped to `0`).
fn iter_rewritten(repo_root: &Path) -> ToolResult<Vec<Occ>> {
    let rx = regexes()?;
    let rs_rx = super::compare_progress::rs_func_regex()?;
    let base = repo_root.join("rewritten-rust").join("src");
    let mut out: Vec<Occ> = Vec::new();
    for path in walk_files_dfs(&base, &RS_DIRS_EXCLUDE) {
        let fname = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if !fname.ends_with(".rs") || fname.ends_with("_tests.rs") {
            continue;
        }
        if fname == "tests.rs" || fname.starts_with("test_") {
            continue;
        }
        let rel = rel_of(repo_root, &path);
        let bytes = read_file_bytes(&path)?;
        let raw = decode_utf8_ignore(&bytes);
        // R3 stub-marker scan over the RAW text: comment blanking hides
        // `// Mocked` markers, so the marker lines are collected from the
        // raw lines (1-based) before cleaning.
        let marker_lines: HashSet<usize> = py_splitlines(&raw)
            .iter()
            .enumerate()
            .filter(|(_, line)| rx.stub_marker.is_match(line))
            .map(|(i, _)| i + 1)
            .collect();
        let cleaned = clean_text(&raw, false);
        let content = rx.attr_strip.replace_all(&cleaned, "").into_owned();
        let starts = line_starts(&content);
        for caps in rs_rx.captures_iter(&content) {
            let Some(g1) = caps.get(1) else { continue };
            let name = g1.as_str();
            if name.is_empty() {
                continue;
            }
            let Some(full) = caps.get(0) else { continue };
            // RS_FUNC_RE ends after the opening `(` -> scan starts inside params.
            let (mut size, body) = scan_body(&content, &starts, full.end(), 1, true);
            if size == -2 {
                size = 0; // trait declaration: no body
            }
            let line = line_at(&starts, full.start());
            // Marker inside the occurrence's line range: fn line .. fn line +
            // size + 4 slack for multi-line signatures; an unbalanced size
            // (-1) runs to end of file. Declaration-only occurrences (size 0)
            // skip the check: the R3 declaration rule already excludes them.
            let stub_marked = size != 0 && {
                let hi = if size >= 0 {
                    line + size as usize + 4
                } else {
                    usize::MAX
                };
                marker_lines.iter().any(|&m| line <= m && m <= hi)
            };
            // B175 port-side origin claim: the contiguous comment block
            // directly above the fn line (attribute lines are skipped —
            // they sit between the doc and the signature), scanned for
            // original `basename:LINE[-LINE]` citations over the RAW text.
            let raw_lines = py_splitlines(&raw);
            let mut doc_cites: Vec<(String, usize, usize)> = Vec::new();
            let mut up = line as i64 - 2; // 0-based index of the line above
            while up >= 0 {
                let l = raw_lines[up as usize].trim_start();
                if l.starts_with('#') {
                    up -= 1;
                    continue;
                }
                if l.starts_with("//") || l.starts_with('*') || l.starts_with("/*") {
                    for caps in rx.cite.captures_iter(l) {
                        let (Some(b), Some(n1)) = (caps.get(1), caps.get(2)) else {
                            continue;
                        };
                        let Ok(l1) = n1.as_str().parse::<usize>() else {
                            continue;
                        };
                        let l2 = caps
                            .get(3)
                            .and_then(|m| m.as_str().parse::<usize>().ok())
                            .unwrap_or(l1);
                        doc_cites.push((b.as_str().to_string(), l1, l2));
                    }
                    up -= 1;
                } else {
                    break;
                }
            }
            out.push(Occ {
                name: name.to_string(),
                rel: rel.clone(),
                line,
                size,
                body,
                stub_marked,
                doc_cites,
            });
        }
    }
    Ok(out)
}

/// DOM/FFI/SessionStore/CIS markers over the cleaned body (verbatim `flags`;
/// the 5th return value `dom + ffi + ss + cis` is unused by callers).
fn flags(
    rx: &AuditRegexes,
    body: &str,
) -> (&'static str, &'static str, &'static str, &'static str) {
    let dom = if rx.dom.is_match(body) { "yes" } else { "no" };
    let ffi = if rx.ffi.is_match(body) { "yes" } else { "no" };
    let ss = if rx.ss.is_match(body) { "yes" } else { "no" };
    let cis = if rx.cis.is_match(body) { "yes" } else { "no" };
    (dom, ffi, ss, cis)
}

/// Rewrite complexity (verbatim `complexity`).
fn complexity(size: i64, dom: &str, ffi: &str, ss: &str, cis: &str) -> &'static str {
    if (0..20).contains(&size) && dom == "no" && ffi == "no" && ss == "no" && cis == "no" {
        return "easy";
    }
    if size > 100 || ffi == "yes" || ss == "yes" || cis == "yes" {
        return "complex";
    }
    "medium"
}

/// Mechanical no-op check on a matched Rust body (verbatim `noop_check`;
/// statuses are NOT rewritten by the audit).
fn noop_check(rx: &AuditRegexes, body: &str) -> String {
    let stripped = body.trim();
    if stripped.is_empty() {
        return "noop:empty-body".to_string();
    }
    if rx.todo.is_match(stripped) {
        return "noop:todo!/unimplemented!".to_string();
    }
    let without_prints = rx.println.replace_all(stripped, "");
    let without_comments = rx.line_comment.replace_all(&without_prints, "");
    let residue = rx.ws_punct.replace_all(&without_comments, "");
    if residue.is_empty() {
        return "noop:println-only".to_string();
    }
    "clean".to_string()
}

/// Body-similarity token normalization (pilot-validated): camelCase boundary
/// split, alphanumeric runs, lowercase, space-joined. The result feeds
/// [`seq_ratio_nojunk`]; empty bodies normalize to the empty string.
fn norm_tokens(rx: &AuditRegexes, body: &str) -> String {
    let split = rx.camel_split.replace_all(body, "${1}_${2}");
    rx.alnum_run
        .find_iter(&split)
        .map(|m| m.as_str().to_lowercase())
        .collect::<Vec<String>>()
        .join(" ")
}

/// Token count of a normalized body string (empty -> 0).
fn token_count(norm: &str) -> usize {
    norm.split(' ').filter(|s| !s.is_empty()).count()
}

/// Module key for the sorted queue (sort variant C): the directory of the
/// original file under `src/` (`src/zen/share/X.mjs` -> `zen/share`; a
/// top-level `src/X.mjs` -> the empty string). Alphabetical module order is
/// the reported safe default.
fn module_of(rel: &str) -> String {
    let rest = rel.strip_prefix("src/").unwrap_or(rel);
    match rest.rsplit_once('/') {
        Some((dir, _file)) => dir.to_string(),
        None => String::new(),
    }
}

/// One test-origin citation edge: a comment-line `basename:LINE[-LINE]`
/// citation plus the test file's `use rewritten_rust::...` import segments
/// (full underscore-delimited tokens, lowercased).
struct Citation {
    basename: String,
    l1: usize,
    l2: usize,
    use_segments: HashSet<String>,
}

/// Collect test-origin citations from `rewritten-rust/tests/*.rs` (flat
/// listing, files sorted). Citations live in comment lines only; the import
/// segments are scanned over the whole file (a `use` inside a string or
/// comment is a theoretical false positive, recorded, not fixed).
fn collect_test_citations(repo_root: &Path, rx: &AuditRegexes) -> ToolResult<Vec<Citation>> {
    let tests_dir = repo_root.join("rewritten-rust").join("tests");
    let mut out: Vec<Citation> = Vec::new();
    let (files, _dirs) = match list_dir_level(&tests_dir) {
        Ok(v) => v,
        Err(_) => return Ok(out), // no tests dir: no citations
    };
    let mut rs_files: Vec<PathBuf> = files
        .into_iter()
        .filter(|p| p.extension().map(|e| e == "rs").unwrap_or(false))
        .collect();
    rs_files.sort();
    for path in rs_files {
        let bytes = read_file_bytes(&path)?;
        let raw = decode_utf8_ignore(&bytes);
        let use_text: String = rx
            .use_stmt
            .captures_iter(&raw)
            .map(|c| c[1].to_string())
            .collect::<Vec<String>>()
            .join(" ")
            .to_lowercase();
        let use_segments: HashSet<String> = rx
            .non_seg
            .split(&use_text)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();
        for line in py_splitlines(&raw) {
            let ls = line.trim_start();
            if !(ls.starts_with("//") || ls.starts_with('*') || ls.starts_with("/*")) {
                continue;
            }
            for caps in rx.cite.captures_iter(line) {
                let (Some(b), Some(n1)) = (caps.get(1), caps.get(2)) else {
                    continue;
                };
                let Ok(l1) = n1.as_str().parse::<usize>() else {
                    continue;
                };
                let l2 = caps
                    .get(3)
                    .and_then(|m| m.as_str().parse::<usize>().ok())
                    .unwrap_or(l1);
                out.push(Citation {
                    basename: b.as_str().to_string(),
                    l1,
                    l2,
                    use_segments: use_segments.clone(),
                });
            }
        }
    }
    Ok(out)
}

/// R4 citation lookup: the FIRST citation edge that names this row's
/// original basename, covers the row's line, and whose importing test has
/// the row's canonical name as a FULL segment of its `use rewritten_rust::...`
/// tokens (a substring match would confirm unrelated names sharing a
/// prefix). Returns the edge so the R4a path selection can use its
/// import segments (the post-B109 affinity fix — the old `cited_by`
/// boolean forced a blind first-candidate pick).
fn find_citation<'a>(
    citations: &'a [Citation],
    path: &str,
    line: usize,
    can: &str,
) -> Option<&'a Citation> {
    let basename = path.rsplit('/').next().unwrap_or(path);
    citations.iter().find(|c| {
        c.basename == basename && c.l1 <= line && line <= c.l2 && c.use_segments.contains(can)
    })
}

/// Does a rewrite `rel` path contain the import `seg` as a path
/// component (a directory name or the file stem)? Used by the R4a
/// import-affinity path selection (post-B109).
fn rel_has_segment(rel: &str, seg: &str) -> bool {
    rel.split('/')
        .any(|part| part == seg || part.trim_end_matches(".rs") == seg)
}

/// No-op annotation over the impl-bearing matches (the pre-cascade DONE-path
/// logic, kept for confirmed rows): any clean check -> `clean`; a mix of
/// clean/flagged impls is annotated; declaration-only matches render the
/// declaration note; the cp-invisibility suffix applies on top.
fn noop_annotation(
    rx: &AuditRegexes,
    matches: &[usize],
    rewritten: &[Occ],
    can: &str,
    cp_invisible_canon: &HashSet<String>,
) -> String {
    let impl_matches: Vec<usize> = matches
        .iter()
        .copied()
        .filter(|&i| rewritten[i].size != 0)
        .collect();
    let mut noop = if impl_matches.is_empty() {
        "declarations-only (trait; no impl body)".to_string()
    } else {
        let checks: Vec<String> = impl_matches
            .iter()
            .map(|&i| noop_check(rx, &rewritten[i].body))
            .collect();
        let mut noop = if checks.iter().any(|c| c == "clean") {
            "clean".to_string()
        } else {
            checks[0].clone()
        };
        let unique: HashSet<&str> = checks.iter().map(|s| s.as_str()).collect();
        if unique.len() > 1 && checks.iter().any(|c| c == "clean") {
            noop = "clean (mixed impls; others flagged)".to_string();
        }
        noop
    };
    if cp_invisible_canon.contains(can) {
        noop.push_str("; rust-name-cp-invisible");
    }
    noop
}

/// One audited inventory row (the Python row dict).
#[derive(Debug, Clone)]
pub struct Row {
    pub id: String,
    pub name: String,
    pub status: &'static str,
    pub path: String,
    pub line: usize,
    pub lang: String,
    pub size: i64,
    pub dom: &'static str,
    pub ffi: &'static str,
    pub ss: &'static str,
    pub cis: &'static str,
    pub easy: &'static str,
    pub cx: &'static str,
    pub rewritten: String,
    pub noop: String,
    /// Cascade reason (dynamic: sim values interpolate into it).
    pub reason: String,
    pub test_status: &'static str,
    pub can: String,
    pub ambient: bool,
    /// Confirmation detail for the notes column (e.g. `body-sim=0.72`);
    /// empty renders nothing.
    pub sim_note: String,
    /// Queue position (NOT STARTED rows only; `None` renders as `-`).
    pub sort: Option<usize>,
    /// Easy-batch label (NOT STARTED rows only; `None` renders as `-`).
    pub batch: Option<String>,
}

fn cx_rank(cx: &str) -> u8 {
    match cx {
        "easy" => 0,
        "medium" => 1,
        _ => 2,
    }
}

fn risk_rank(dom: &str, ffi: &str, ss: &str, cis: &str) -> u8 {
    if ss == "yes" || cis == "yes" {
        return 2;
    }
    if dom == "yes" || ffi == "yes" {
        return 1;
    }
    0
}

/// Python `rel.rsplit(".", 1)[-1]`.
fn lang_of(rel: &str) -> String {
    match rel.rsplit_once('.') {
        Some((_, ext)) => ext.to_string(),
        None => rel.to_string(),
    }
}

/// Parse `--root PATH` / `--serial` (both additive extensions; the Python
/// script took no arguments). Any other argument is a usage error.
fn parse_root_arg(argv: &[String]) -> ToolResult<(Option<String>, bool)> {
    let mut root: Option<String> = None;
    let mut serial = false;
    let mut i = 0usize;
    while i < argv.len() {
        match argv[i].as_str() {
            "--root" => {
                let value = argv
                    .get(i + 1)
                    .cloned()
                    .ok_or_else(|| ToolError::Usage("--root requires a value".to_string()))?;
                root = Some(value);
                i += 2;
            }
            "--serial" => {
                serial = true;
                i += 1;
            }
            other => {
                return Err(ToolError::Usage(format!(
                    "audit-functions takes no arguments (got `{other}`); options: --root PATH, --serial"
                )));
            }
        }
    }
    Ok((root, serial))
}

/// Run the audit + queue regeneration (dispatcher entry). Exit codes: 0 ok,
/// 1 assertion failure or IO error (like an uncaught Python exception),
/// 2 usage errors (via the dispatcher).
/// Split an existing `FUNCTION_QUEUE.md` into its intro lines and named
/// `## `-sections (the verbatim dict semantics the regenerator preserves).
///
/// Lines before the first `## ` heading form the intro (kept verbatim, no
/// normalization); each `## <name>` heading starts a section collecting every
/// following line until the next heading; a repeated heading resets its
/// section (last one wins).
///
/// Idempotency (B026 regression, observed and fixed): the renderer pushes
/// exactly one blank line after each preserved section's content, so trailing
/// blank lines carried over from the old file accumulated one per run — the
/// `Required fields`/`Sorting` tails grew 44 -> 47 blank lines over the three
/// B026 regeneration runs (and had been accumulating silently across earlier
/// batches). Trimming trailing blank lines here makes parse -> render ->
/// parse a fixed point: the canonical rendered form (content + exactly one
/// blank line) loses that blank line again on the next run, so reruns are
/// byte-identical as the module header claims.
pub fn split_queue_sections(old: &str) -> (Vec<String>, HashMap<String, Vec<String>>) {
    let mut intro: Vec<String> = Vec::new();
    let mut sections: HashMap<String, Vec<String>> = HashMap::new();
    let mut current: Option<String> = None;
    for line in py_splitlines(old) {
        if let Some(rest) = line.strip_prefix("## ") {
            let name = rest.trim().to_string();
            current = Some(name.clone());
            sections.insert(name, Vec::new());
        } else if current.is_none() {
            intro.push(line.to_string());
        } else if let Some(cur) = &current {
            if let Some(sec) = sections.get_mut(cur) {
                sec.push(line.to_string());
            }
        }
    }
    for sec in sections.values_mut() {
        while sec.last().is_some_and(|l| l.trim().is_empty()) {
            sec.pop();
        }
    }
    (intro, sections)
}

/// Per-row cascade tag: which counter the sequential loop incremented for
/// this row. The parallel driver re-derives every counter by tallying tags,
/// so tally order cannot affect the result.
enum CounterTag {
    AmbientR1,
    StubR3,
    Collision,
    DoneUnique,
    DoneMirror,
    DoneCitation,
    None,
}

/// Owned, order-independent result of the per-row audit computation:
/// everything the sequential loop pushed into `rows`, `sim_candidates` and
/// the counters.
struct RowPart {
    can: String,
    dom: &'static str,
    ffi: &'static str,
    ss: &'static str,
    cis: &'static str,
    cx: &'static str,
    easy: &'static str,
    ambient: bool,
    status: &'static str,
    rewritten_path: String,
    noop: String,
    reason: String,
    test_status: &'static str,
    sim_note: String,
    orig_tok_str: String,
    counter: CounterTag,
    /// Collision rows only: `(best_sim, best_match)` for pass 2.
    sim_cand: Option<(f64, usize)>,
}

/// Join a scoped worker handle: a panic (unreachable — every worker body is
/// total over its inputs) maps to the assertion error channel.
fn join_worker<T>(h: ScopedJoinHandle<'_, ToolResult<T>>) -> ToolResult<T> {
    h.join()
        .map_err(|_| ToolError::Assert("audit worker thread panicked".to_string()))?
}

/// The per-row audit computation — the body of the sequential row loop,
/// extracted verbatim into a pure function over shared immutable inputs so
/// the driver can run rows on a dynamic work queue. `orig_tok_str` is the
/// row's normalized token string (the sequential loop computed it inline and
/// pushed a clone into `row_tok_strs`).
#[allow(clippy::too_many_arguments)]
fn audit_row(
    rx: &AuditRegexes,
    o: &Occ,
    rust_by_canon: &HashMap<String, Vec<usize>>,
    orig_canon_counts: &HashMap<String, usize>,
    rewritten: &[Occ],
    rw_tokens: &[String],
    rw_tok_counts: &[usize],
    citations: &[Citation],
    cp_invisible_canon: &HashSet<String>,
) -> ToolResult<RowPart> {
    let can = canonical_name(&o.name)?;
    let matches: Vec<usize> = rust_by_canon.get(&can).cloned().unwrap_or_default();
    let (dom, ffi, ss, cis) = flags(rx, &o.body);
    let cx = complexity(o.size, dom, ffi, ss, cis);
    let easy = if cx == "easy" { "yes" } else { "no" };
    let orig_multiplicity = orig_canon_counts.get(&can).copied().unwrap_or(0);
    let ambient = o.rel.ends_with(".d.ts");
    let orig_tok_str = norm_tokens(rx, &o.body);
    let orig_tok_count = token_count(&orig_tok_str);

    let (status, rewritten_path, noop, reason, test_status, sim_note, counter, sim_cand) =
        if ambient && !matches.is_empty() {
            // R1: ambient .d.ts declarations are not implementation
            // units; a name match never confirms them.
            (
                "NOT_STARTED",
                "-".to_string(),
                "-".to_string(),
                "ambient-dts; .d.ts declaration is not an implementation unit (R1)".to_string(),
                "-",
                String::new(),
                CounterTag::AmbientR1,
                None,
            )
        } else if matches.is_empty() {
            (
                "NOT_STARTED",
                "-".to_string(),
                "-".to_string(),
                "canonical-name-miss; absence not proven".to_string(),
                "-",
                String::new(),
                CounterTag::None,
                None,
            )
        } else if orig_tok_count == 0 {
            // R2: empty (comment-only) original + name match = a
            // legitimate mirror; similarity is meaningless (no tokens to
            // compare), so the stub filters do not apply.
            let impl_matches: Vec<usize> = matches
                .iter()
                .copied()
                .filter(|&i| rewritten[i].size != 0)
                .collect();
            // B189: citation-aware path selection. When SEVERAL ports
            // share the canonical name, walk-order first-wins
            // misattributes this R2 mirror row to ANOTHER file's port
            // (the Q1661-search.rs vs Q1513-boosts.rs lesson — the
            // same cross-module collision class the R3 micro-body
            // waiver (B175) already guards). Prefer the port(s) whose
            // OWN doc comment cites THIS row's original file + line
            // (basename + range — the R3/B175 signal); fall back to
            // walk-order first-wins when no port claims this row
            // (recorded, not fabricated).
            let row_basename = o.rel.rsplit('/').next().unwrap_or(&o.rel).to_string();
            let cited_matches: Vec<usize> = impl_matches
                .iter()
                .copied()
                .filter(|&i| {
                    rewritten[i]
                        .doc_cites
                        .iter()
                        .any(|(b, l1, l2)| *b == row_basename && *l1 <= o.line && o.line <= *l2)
                })
                .collect();
            let chosen = if !cited_matches.is_empty() {
                cited_matches[0]
            } else if !impl_matches.is_empty() {
                impl_matches[0]
            } else {
                matches[0]
            };
            let rewritten_path = format!("{}:{}", rewritten[chosen].rel, rewritten[chosen].line);
            let noop = noop_annotation(rx, &matches, rewritten, &can, cp_invisible_canon);
            (
                "DONE",
                rewritten_path,
                noop,
                "empty-original-mirror; name match; original body carries no tokens (R2)"
                    .to_string(),
                "unknown",
                String::new(),
                CounterTag::DoneMirror,
                None,
            )
        } else {
            // Substance row: keep only real (non-stub) counterparts.
            // R3 stub signals per match: declaration-only (size 0), mock
            // marker, no-op pattern, micro body (<= 3 tokens with
            // similarity < 0.2 against an original of >= 4 tokens).
            // B175: the micro-body signal is the WEAKEST one (lexical
            // only) — it is waived for a candidate port only when BOTH
            // hold: (1) a test-origin citation confirms this row (exact
            // original file:line + the canonical name as a full segment),
            // and (2) the candidate's OWN doc comment claims THIS row's
            // line (basename + range — the port-side origin claim). A
            // faithful one-line mirror scores ~0 on vocabulary alone (the
            // Q1228/Q1229 false-demotion lesson), while condition (2)
            // keeps cross-module name collisions from confirming a row
            // through ANOTHER file's port (the Q1803/Q1881/Q1893
            // false-DONE lesson). The structural signals still demote
            // unconditionally.
            let cited = find_citation(citations, &o.rel, o.line, &can).is_some();
            let row_basename = o.rel.rsplit('/').next().unwrap_or(&o.rel).to_string();
            let real_matches: Vec<usize> = matches
                .iter()
                .copied()
                .filter(|&i| {
                    let r = &rewritten[i];
                    if r.size == 0 || r.stub_marked {
                        return false;
                    }
                    if noop_check(rx, &r.body) != "clean" {
                        return false;
                    }
                    let waived = cited
                        && r.doc_cites.iter().any(|(b, l1, l2)| {
                            *b == row_basename && *l1 <= o.line && o.line <= *l2
                        });
                    if !waived
                        && orig_tok_count >= STUB_MIN_ORIG_TOKENS
                        && rw_tok_counts[i] <= STUB_MICRO_RW_TOKENS
                        && seq_ratio_nojunk(&orig_tok_str, &rw_tokens[i]) < STUB_MICRO_SIM
                    {
                        return false;
                    }
                    true
                })
                .collect();
            if real_matches.is_empty() {
                let decl_only = matches.iter().all(|&i| rewritten[i].size == 0);
                let reason = if decl_only {
                    "declaration-only; trait declaration without impl body (R3)"
                } else {
                    "stub-body; counterparts are mocked/no-op/trivial stubs (R3)"
                };
                (
                    "NOT_STARTED",
                    "-".to_string(),
                    "-".to_string(),
                    reason.to_string(),
                    "-",
                    String::new(),
                    CounterTag::StubR3,
                    None,
                )
            } else if let Some(cite) = find_citation(citations, &o.rel, o.line, &can) {
                // R4a: a test cites this exact original file:line and
                // imports the canonical name as a full segment.
                // Path selection (post-B109 affinity fix): when SEVERAL
                // real counterparts share the canonical name, the citing
                // test's use-import segments disambiguate — the candidate
                // whose rel path carries the most import segments (len >=
                // 4; directory names or the file stem) wins when that max
                // is unique; ties or zero affinity fall back to the
                // highest body similarity, then to scan order (the legacy
                // blind first-match). A single candidate is unchanged.
                let chosen = if real_matches.len() == 1 {
                    real_matches[0]
                } else {
                    let scored: Vec<(usize, usize, f64)> = real_matches
                        .iter()
                        .map(|&i| {
                            let aff = cite
                                .use_segments
                                .iter()
                                .filter(|s| s.len() >= 4)
                                .filter(|s| rel_has_segment(&rewritten[i].rel, s))
                                .count();
                            let sim = seq_ratio_nojunk(&orig_tok_str, &rw_tokens[i]);
                            (i, aff, sim)
                        })
                        .collect();
                    let max_aff = scored.iter().map(|&(_, a, _)| a).max().unwrap_or(0);
                    let affinity_winners: Vec<usize> = scored
                        .iter()
                        .filter(|&&(_, a, _)| a == max_aff && max_aff > 0)
                        .map(|&(i, _, _)| i)
                        .collect();
                    if affinity_winners.len() == 1 {
                        affinity_winners[0]
                    } else {
                        scored
                            .iter()
                            .max_by(|x, y| {
                                x.2.partial_cmp(&y.2).unwrap_or(std::cmp::Ordering::Equal)
                            })
                            .map(|&(i, _, _)| i)
                            .unwrap_or(real_matches[0])
                    }
                };
                let rewritten_path =
                    format!("{}:{}", rewritten[chosen].rel, rewritten[chosen].line);
                let noop = noop_annotation(rx, &matches, rewritten, &can, cp_invisible_canon);
                let reason = if real_matches.len() > 1 {
                    "test-citation; test cites this file:line and imports the name (R4; import-path affinity)"
                        .to_string()
                } else {
                    "test-citation; test cites this file:line and imports the name (R4)".to_string()
                };
                (
                    "DONE",
                    rewritten_path,
                    noop,
                    reason,
                    "unknown",
                    String::new(),
                    CounterTag::DoneCitation,
                    None,
                )
            } else if orig_multiplicity == 1 {
                // Unique-name premise: name match + real counterpart.
                let chosen = real_matches[0];
                let rewritten_path =
                    format!("{}:{}", rewritten[chosen].rel, rewritten[chosen].line);
                let noop = noop_annotation(rx, &matches, rewritten, &can, cp_invisible_canon);
                let sim = real_matches
                    .iter()
                    .map(|&i| seq_ratio_nojunk(&orig_tok_str, &rw_tokens[i]))
                    .fold(f64::MIN, f64::max);
                (
                    "DONE",
                    rewritten_path,
                    noop,
                    "canonical-name-match; equivalence unverified".to_string(),
                    "unknown",
                    format!("body-sim={sim:.2}"),
                    CounterTag::DoneUnique,
                    None,
                )
            } else {
                // Collision: deferred to the similarity-winner pass (2).
                let (best_sim, best_match) = real_matches
                    .iter()
                    .map(|&i| {
                        let s = seq_ratio_nojunk(&orig_tok_str, &rw_tokens[i]);
                        (s, i)
                    })
                    .max_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal))
                    .unwrap_or((f64::MIN, 0));
                (
                    "NOT_STARTED",
                    "-".to_string(),
                    "-".to_string(),
                    "canonical-name-collision; attribution unconfirmed".to_string(),
                    "-",
                    String::new(),
                    CounterTag::Collision,
                    Some((best_sim, best_match)),
                )
            }
        };

    Ok(RowPart {
        can,
        dom,
        ffi,
        ss,
        cis,
        cx,
        easy,
        ambient,
        status,
        rewritten_path,
        noop,
        reason,
        test_status,
        sim_note,
        orig_tok_str,
        counter,
        sim_cand,
    })
}

/// B190 cross-file guard predicate (R4 pass-2 winner side — the
/// B189 R2 citation-aware lesson, same `doc_cites` signal): TRUE
/// when the candidate port POSITIVELY CLAIMS ANOTHER original
/// file — it cites some basename different from the row's, AND it
/// does NOT cite the row's own file at the row's line (basename +
/// range covering the line — the R3/B175 range discipline). The
/// hijack class this guards (B190, found LIVE): a downloads.rs
/// port (citing `ZenLibraryDownloadsSection.mjs`) flipping a
/// `ZenLibraryWidget.sys.mjs` row through the unique body-sim
/// winner (Q1488/Q1496 — same canonical name, DIFFERENT original
/// file; the widget units are NOT ported — false DONEs). A port
/// with NO origin claims is NEVER excluded (absence not
/// fabricated — the B189 fallback lesson); a port citing the
/// row's file at the row's line is ALWAYS allowed (a sibling
/// mention in the FAMILY note does not disqualify it).
fn cites_other_original(
    doc_cites: &[(String, usize, usize)],
    row_basename: &str,
    row_line: usize,
) -> bool {
    let cited_here = doc_cites
        .iter()
        .any(|(b, l1, l2)| b == row_basename && *l1 <= row_line && row_line <= *l2);
    if cited_here {
        return false;
    }
    doc_cites.iter().any(|(b, _, _)| b != row_basename)
}

pub fn run_audit_functions(argv: &[String]) -> ToolResult<u8> {
    let (root_override, serial) = parse_root_arg(argv)?;
    let repo_root = match root_override.as_deref() {
        Some(r) => resolve_path_arg(r),
        None => resolve_repo_root()?,
    };
    let rx = regexes()?;
    let threads = if serial {
        1
    } else {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    };

    // Phase 1: six independent scans. `--serial` runs them inline in the
    // historical order; otherwise they overlap on scoped threads. The join
    // order preserves the historical error precedence (original, rewritten,
    // cp-original, cp-rewritten, citations, engine); a citations/engine
    // failure therefore surfaces after the assertion scans complete, which
    // only differs from the sequential run when both fail at once.
    let src_arg = repo_root.join("src").to_string_lossy().into_owned();
    let rs_arg = repo_root
        .join("rewritten-rust")
        .join("src")
        .to_string_lossy()
        .into_owned();
    let engine_dir = repo_root.join("engine");
    let (original, rewritten, cp_original, cp_rewritten, citations, engine_files) = if serial {
        (
            iter_original(&repo_root)?,
            iter_rewritten(&repo_root)?,
            get_functions(&src_arg, false)?,
            get_functions(&rs_arg, true)?,
            collect_test_citations(&repo_root, rx)?,
            count_files_raw(&engine_dir, 1),
        )
    } else {
        std::thread::scope(|s| -> ToolResult<_> {
            let h_original = s.spawn(|| iter_original(&repo_root));
            let h_rewritten = s.spawn(|| iter_rewritten(&repo_root));
            let h_cp_original = s.spawn(|| get_functions(&src_arg, false));
            let h_cp_rewritten = s.spawn(|| get_functions(&rs_arg, true));
            let h_citations = s.spawn(|| collect_test_citations(&repo_root, rx));
            let h_engine = s.spawn(|| Ok(count_files_raw(&engine_dir, threads)));
            Ok((
                join_worker(h_original)?,
                join_worker(h_rewritten)?,
                join_worker(h_cp_original)?,
                join_worker(h_cp_rewritten)?,
                join_worker(h_citations)?,
                join_worker(h_engine)?,
            ))
        })?
    };

    // Consistency assertions vs compare_progress (same name sets the Python
    // tool asserts; paths are absolute here, see module docs).
    let mine_original: HashSet<String> = original.iter().map(|o| o.name.clone()).collect();
    let mine_rewritten: HashSet<String> = rewritten.iter().map(|o| o.name.clone()).collect();
    if mine_original != cp_original {
        return Err(ToolError::Assert(
            "original name set diverges from compare_progress".to_string(),
        ));
    }
    if !cp_rewritten.is_subset(&mine_rewritten) {
        return Err(ToolError::Assert(
            "audit Rust set must be a superset of compare_progress".to_string(),
        ));
    }
    let mut cp_invisible: Vec<String> = mine_rewritten.difference(&cp_rewritten).cloned().collect();
    cp_invisible.sort();
    // FIX (user decision 2026-12-15): the cp Rust-side scan now prunes
    // directories named `tools` (infrastructure, not ports), so
    // `cp_invisible` mixes two causes: the attribute-strip bug on the
    // port side and the intentional tools exclusion. Split them so the
    // queue header keeps attributing invisible names correctly.
    let tools_rewritten: HashSet<String> = rewritten
        .iter()
        .filter(|o| o.rel.contains("src/tools/"))
        .map(|o| o.name.clone())
        .collect();
    let cp_invisible_bug: Vec<String> = cp_invisible
        .iter()
        .filter(|n| !tools_rewritten.contains(*n))
        .cloned()
        .collect();
    let cp_invisible_tools = cp_invisible.len() - cp_invisible_bug.len();

    // canonical name -> rewritten occurrence indices (walk order preserved).
    let mut rust_by_canon: HashMap<String, Vec<usize>> = HashMap::new();
    for (idx, o) in rewritten.iter().enumerate() {
        rust_by_canon
            .entry(canonical_name(&o.name)?)
            .or_default()
            .push(idx);
    }

    // Original-side canonical-name multiplicity (collision guard): a
    // canonical name shared by several original occurrences cannot be
    // attributed to one specific rewrite port, so a name match only
    // CONFIRMS a row as DONE when the name is unique on this side.
    let mut orig_canon_counts: HashMap<String, usize> = HashMap::new();
    for o in &original {
        *orig_canon_counts
            .entry(canonical_name(&o.name)?)
            .or_insert(0) += 1;
    }

    // Rows in (path, line) order, 1-based Q-ids (stable sort, as Python).
    let mut order: Vec<usize> = (0..original.len()).collect();
    order.sort_by(|&a, &b| {
        (&original[a].rel, original[a].line).cmp(&(&original[b].rel, original[b].line))
    });
    let mut cp_invisible_canon: HashSet<String> = HashSet::new();
    for n in &cp_invisible {
        cp_invisible_canon.insert(canonical_name(n)?);
    }
    // Body similarity runs repeatedly per match; normalize each rewritten
    // occurrence once. Test-origin citations (R4 confirmation) come from
    // phase 1 (an independent scan).
    let rw_tokens: Vec<String> = rewritten.iter().map(|o| norm_tokens(rx, &o.body)).collect();
    let rw_tok_counts: Vec<usize> = rw_tokens.iter().map(|t| token_count(t)).collect();

    // Per-row cascade on a dynamic work queue: every row is a pure function
    // of the shared immutable inputs, results are re-collected in row order
    // (`order`), so pass 2, sorting, batching and rendering see exactly the
    // sequential sequence. `--serial` (threads == 1) runs the same
    // `audit_row` inline.
    let row_parts: Vec<RowPart> = if threads <= 1 {
        let mut parts = Vec::with_capacity(order.len());
        for &oi in &order {
            parts.push(audit_row(
                rx,
                &original[oi],
                &rust_by_canon,
                &orig_canon_counts,
                &rewritten,
                &rw_tokens,
                &rw_tok_counts,
                &citations,
                &cp_invisible_canon,
            )?);
        }
        parts
    } else {
        let next = AtomicUsize::new(0);
        let nt = threads.min(order.len().max(1));
        let mut flat: Vec<(usize, ToolResult<RowPart>)> =
            std::thread::scope(|s| -> ToolResult<_> {
                let mut handles = Vec::with_capacity(nt);
                for _ in 0..nt {
                    handles.push(s.spawn(|| {
                        let mut local: Vec<(usize, ToolResult<RowPart>)> = Vec::new();
                        loop {
                            let k = next.fetch_add(1, Ordering::Relaxed);
                            if k >= order.len() {
                                break;
                            }
                            let part = audit_row(
                                rx,
                                &original[order[k]],
                                &rust_by_canon,
                                &orig_canon_counts,
                                &rewritten,
                                &rw_tokens,
                                &rw_tok_counts,
                                &citations,
                                &cp_invisible_canon,
                            );
                            local.push((k, part));
                        }
                        local
                    }));
                }
                let mut flat = Vec::with_capacity(order.len());
                for h in handles {
                    flat.extend(h.join().map_err(|_| {
                        ToolError::Assert("audit worker thread panicked".to_string())
                    })?);
                }
                Ok(flat)
            })?;
        // Re-collect in row order; the first error in order propagates (the
        // sequential loop stopped at the first failing row).
        flat.sort_by_key(|(k, _)| *k);
        if flat.len() != order.len() {
            return Err(ToolError::Assert("audit row coverage mismatch".to_string()));
        }
        let mut parts = Vec::with_capacity(order.len());
        for (_, part) in flat {
            parts.push(part?);
        }
        parts
    };

    // Cascade counters (status summary bullet + stdout): re-derived by
    // tallying the per-row tags, identical to the sequential increments
    // regardless of worker scheduling.
    let mut ambient_demoted = 0usize; // R1
    let mut stub_demoted = 0usize; // R3
    let mut collision_unconfirmed = 0usize; // tentative; pass 2 resolves
    let mut done_unique = 0usize;
    let mut done_mirror = 0usize; // R2
    let mut done_citation = 0usize; // R4a
    let mut done_sim_winner = 0usize; // R4b (pass 2 increments)
    for p in &row_parts {
        match p.counter {
            CounterTag::AmbientR1 => ambient_demoted += 1,
            CounterTag::StubR3 => stub_demoted += 1,
            CounterTag::Collision => collision_unconfirmed += 1,
            CounterTag::DoneUnique => done_unique += 1,
            CounterTag::DoneMirror => done_mirror += 1,
            CounterTag::DoneCitation => done_citation += 1,
            CounterTag::None => {}
        }
    }

    // Pending collision rows for the similarity-winner pass (pass 2):
    // (row position, canonical name, best sim, best match idx) — in row
    // order, exactly the sequential push order.
    let mut sim_candidates: Vec<(usize, String, f64, usize)> = Vec::new();
    for (pos, p) in row_parts.iter().enumerate() {
        if let Some((best_sim, best_match)) = p.sim_cand {
            sim_candidates.push((pos, p.can.clone(), best_sim, best_match));
        }
    }

    // Normalized tokens per original row (parallel to `rows`; used by the
    // medium-similarity clustering in the batch pass).
    let row_tok_strs: Vec<String> = row_parts.iter().map(|p| p.orig_tok_str.clone()).collect();

    // Rows in (path, line) order, 1-based Q-ids.
    let mut rows: Vec<Row> = Vec::with_capacity(order.len());
    for (pos, (p, oi)) in row_parts.into_iter().zip(order.iter().copied()).enumerate() {
        let o = &original[oi];
        let idx = pos + 1;
        rows.push(Row {
            id: format!("Q{idx:04}"),
            name: o.name.clone(),
            status: p.status,
            path: o.rel.clone(),
            line: o.line,
            lang: lang_of(&o.rel),
            size: o.size,
            dom: p.dom,
            ffi: p.ffi,
            ss: p.ss,
            cis: p.cis,
            easy: p.easy,
            cx: p.cx,
            rewritten: p.rewritten_path,
            noop: p.noop,
            reason: p.reason,
            test_status: p.test_status,
            can: p.can,
            ambient: p.ambient,
            sim_note: p.sim_note,
            sort: None,
            batch: None,
        });
    }

    // Pass 2: similarity-winner resolution for colliding names. Per name the
    // candidate with the strictly highest body similarity confirms as DONE
    // when it reaches T=0.60; ties at the max confirm nothing (attribution
    // unclear). Non-winners carry the sim detail in their reason.
    let mut sim_by_name: HashMap<String, Vec<usize>> = HashMap::new();
    for (ci, (_, can, _, _)) in sim_candidates.iter().enumerate() {
        sim_by_name.entry(can.clone()).or_default().push(ci);
    }
    for (_, mut cis) in sim_by_name {
        cis.sort_unstable();
        let max_sim = cis
            .iter()
            .map(|&ci| sim_candidates[ci].2)
            .fold(f64::MIN, f64::max);
        let at_max: Vec<usize> = cis
            .iter()
            .copied()
            .filter(|&ci| sim_candidates[ci].2 == max_sim)
            .collect();
        // B190 cross-file guard (the B189 R2 citation-aware lesson,
        // R4 side): the unique winner's port must NOT positively
        // claim ANOTHER original file — the Q1488/Q1496 hijack
        // class (a downloads.rs port flipping widget rows through
        // the unique body-sim winner; see `cites_other_original`).
        let cross_file_claim = if max_sim >= SIM_CONFIRM_THRESHOLD && at_max.len() == 1 {
            let (row_pos, _, _, best_match) = sim_candidates[at_max[0]];
            let row_path: &str = &rows[row_pos].path;
            let row_basename = row_path.rsplit('/').next().unwrap_or(row_path);
            cites_other_original(
                &rewritten[best_match].doc_cites,
                row_basename,
                rows[row_pos].line,
            )
        } else {
            false
        };
        let winner = if max_sim >= SIM_CONFIRM_THRESHOLD && at_max.len() == 1 && !cross_file_claim {
            Some(at_max[0])
        } else {
            None
        };
        if let Some(ci) = winner {
            let (row_pos, _, _, best_match) = sim_candidates[ci];
            let r = &mut rows[row_pos];
            r.status = "DONE";
            r.rewritten = format!(
                "{}:{}",
                rewritten[best_match].rel, rewritten[best_match].line
            );
            r.reason = format!(
                "canonical-name-collision-resolved; unique body-sim winner {max_sim:.2} >= {SIM_CONFIRM_THRESHOLD:.2} (R4)"
            );
            r.sim_note = format!("body-sim={max_sim:.2}");
            r.test_status = "unknown";
            let m: Vec<usize> = rust_by_canon.get(&r.can).cloned().unwrap_or_default();
            r.noop = noop_annotation(rx, &m, &rewritten, &r.can, &cp_invisible_canon);
            done_sim_winner += 1;
            collision_unconfirmed -= 1;
        }
        // Non-winners (and every row of a tie/below-threshold group) carry
        // the sim detail in their reason for the future re-review.
        for &ci in &cis {
            if Some(ci) == winner {
                continue;
            }
            let (row_pos, _, sim, _) = sim_candidates[ci];
            let r = &mut rows[row_pos];
            r.reason = if cross_file_claim && ci == at_max[0] {
                format!(
                    "canonical-name-collision; body-sim={sim:.2} >= {SIM_CONFIRM_THRESHOLD:.2}; unique winner cites another original file; attribution unconfirmed (R4 cross-file guard, B190)"
                )
            } else if at_max.len() > 1 && sim == max_sim {
                format!(
                    "canonical-name-collision; tied max body-sim={sim:.2}; attribution unconfirmed"
                )
            } else if max_sim >= SIM_CONFIRM_THRESHOLD {
                format!(
                    "canonical-name-collision; body-sim={sim:.2}; unique winner is another original; attribution unconfirmed"
                )
            } else {
                format!(
                    "canonical-name-collision; best body-sim={sim:.2} < {SIM_CONFIRM_THRESHOLD:.2}; attribution unconfirmed"
                )
            };
        }
    }

    let done_idx: Vec<usize> = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| r.status == "DONE")
        .map(|(i, _)| i)
        .collect();
    let mut ns_idx: Vec<usize> = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| r.status == "NOT_STARTED")
        .map(|(i, _)| i)
        .collect();
    // Sort keys per FUNCTION_QUEUE (sort variant C, user decision): module
    // (directory under `src/`, alphabetical — the reported safe default) ->
    // complexity (easy->medium->complex) -> size -> dependencies (unknown,
    // stable) -> testability (uniform) -> no_op_risk -> DOM/FFI -> original
    // location; ambient `.d.ts` declarations placed last (stable sort, as
    // Python). Module grouping surfaces complex functions next to their
    // module peers instead of hiding them in a global size-ascending tail.
    ns_idx.sort_by(|&a, &b| {
        let ra = &rows[a];
        let rb = &rows[b];
        (
            u8::from(ra.ambient),
            module_of(&ra.path),
            cx_rank(ra.cx),
            if ra.size >= 0 {
                ra.size
            } else {
                SIZE_UNKNOWN_KEY
            },
            risk_rank(ra.dom, ra.ffi, ra.ss, ra.cis),
            ra.dom != "no",
            ra.ffi != "no",
            &ra.path,
            ra.line,
            &ra.name,
        )
            .cmp(&(
                u8::from(rb.ambient),
                module_of(&rb.path),
                cx_rank(rb.cx),
                if rb.size >= 0 {
                    rb.size
                } else {
                    SIZE_UNKNOWN_KEY
                },
                risk_rank(rb.dom, rb.ffi, rb.ss, rb.cis),
                rb.dom != "no",
                rb.ffi != "no",
                &rb.path,
                rb.line,
                &rb.name,
            ))
    });

    // Batch assignment (user decision): module-local groups in sorted order,
    // numbering continuing the historical work-package sequence (B001-B060
    // are closed packages, so labels start at B061): easy size <= 5 -> up to
    // 10 per batch; easy size 6-19 -> 3 per batch; medium -> body-similarity
    // clusters (anchor sim >= 0.50, max 4 members, dissimilar one-by-one);
    // complex -> one per batch; ambient -> no batch.
    let mut batch_no = BATCH_NO_START;
    let mut cur_batch: Option<String> = None;
    let mut cur_group = String::new();
    let mut cur_batch_size = 0usize;
    let mut cur_cap = 0usize;
    let mut cluster_anchor: Option<usize> = None;
    let mut easy_tiny_seen = 0usize;
    let mut easy_small_seen = 0usize;
    let mut medium_clusters = 0usize;
    let mut complex_batches = 0usize;
    for (pos, &i) in ns_idx.iter().enumerate() {
        rows[i].sort = Some(pos + 1);
        let r = &rows[i];
        if r.ambient {
            rows[i].batch = Some("-".to_string());
            cur_batch = None;
            cur_group.clear();
            cluster_anchor = None;
            continue;
        }
        let module = module_of(&r.path);
        let (group, cap) = if r.cx == "easy" {
            if r.size <= EASY_TINY_MAX_SIZE {
                (format!("easy-tiny:{module}"), EASY_TINY_BATCH)
            } else {
                (format!("easy-small:{module}"), EASY_SMALL_BATCH)
            }
        } else if r.cx == "medium" {
            (format!("medium:{module}"), MEDIUM_CLUSTER_MAX)
        } else {
            (String::new(), 1) // complex: every row is its own batch
        };
        let join = if r.cx == "complex" {
            false
        } else if r.cx == "medium" {
            match cluster_anchor {
                Some(anchor) => {
                    let a = &row_tok_strs[anchor];
                    let b = &row_tok_strs[i];
                    // Cheap upper bound before the full ratio: ratio <=
                    // 2*min(len)/(lenA+lenB) for difflib-style matching.
                    let bound = 2.0 * (a.len().min(b.len())) as f64 / (a.len() + b.len()) as f64;
                    cur_group == group
                        && cur_batch_size < cur_cap
                        && bound >= MEDIUM_CLUSTER_SIM
                        && seq_ratio_nojunk(a, b) >= MEDIUM_CLUSTER_SIM
                }
                None => false,
            }
        } else {
            cur_group == group && cur_batch_size < cur_cap
        };
        if !join {
            batch_no += 1;
            cur_batch = Some(format!("B{batch_no:03}"));
            cur_group = group;
            cur_batch_size = 0;
            cur_cap = cap;
            match r.cx {
                "medium" => {
                    cluster_anchor = Some(i);
                    medium_clusters += 1;
                }
                "complex" => complex_batches += 1,
                _ => {}
            }
        }
        if r.cx == "easy" {
            if r.size <= EASY_TINY_MAX_SIZE {
                easy_tiny_seen += 1;
            } else {
                easy_small_seen += 1;
            }
        }
        cur_batch_size += 1;
        rows[i].batch = cur_batch.clone();
    }

    let truly_flagged: Vec<usize> = done_idx
        .iter()
        .copied()
        .filter(|&i| rows[i].noop.starts_with("noop:"))
        .collect();
    let mixed_clean: Vec<usize> = done_idx
        .iter()
        .copied()
        .filter(|&i| rows[i].noop.starts_with("clean (mixed"))
        .collect();

    // engine file count: raw walk, NO exclusions (verbatim); computed in
    // phase 1 (independent scan, chunked across threads).

    let orig_canon: HashSet<String> = cp_original
        .iter()
        .map(|n| canonical_name(n))
        .collect::<ToolResult<HashSet<String>>>()?;
    let cp_rewritten_canon: HashSet<String> = cp_rewritten
        .iter()
        .map(|n| canonical_name(n))
        .collect::<ToolResult<HashSet<String>>>()?;
    let remaining_canon = orig_canon.difference(&cp_rewritten_canon).count();
    let mine_orig_canon: HashSet<String> = mine_original
        .iter()
        .map(|n| canonical_name(n))
        .collect::<ToolResult<HashSet<String>>>()?;
    let mine_rewritten_canon: HashSet<String> = mine_rewritten
        .iter()
        .map(|n| canonical_name(n))
        .collect::<ToolResult<HashSet<String>>>()?;
    let remaining_accurate = mine_orig_canon.difference(&mine_rewritten_canon).count();

    // ---- render FUNCTION_QUEUE.md ----
    let queue_path = repo_root
        .join("rewritten-rust")
        .join("agent-docs")
        .join("FUNCTION_QUEUE.md");
    let old_bytes = read_file_bytes(&queue_path)?;
    let old = String::from_utf8(old_bytes)
        .map_err(|e| ToolError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, e)))?;
    // Section split via the shared helper (B026: the trailing-blank trim
    // keeps regeneration idempotent; see `split_queue_sections`).
    let (intro, sections) = split_queue_sections(&old);

    let invisible_bug_rendered: String = cp_invisible_bug
        .iter()
        .map(|n| format!("`{n}`"))
        .collect::<Vec<String>>()
        .join(", ");
    let ambient_ns = rows
        .iter()
        .filter(|r| r.status == "NOT_STARTED" && r.ambient)
        .count();
    let done_count = done_idx.len();
    let ns_count = ns_idx.len();

    let mut out: Vec<String> = Vec::new();
    for sec in &intro {
        out.push(sec.clone());
    }
    out.push("## Queue status".to_string());
    out.push(String::new());
    out.push(format!("- `status=AUDITED-mechanical` {CHECKPOINT}; method `rewritten-rust/scripts/audit_functions.py` (read-only `src`+`engine`; writes only this file; idempotent)."));
    out.push(format!("- Inventory: {} original `src` function occurrences ({} unique names, asserted equal to `compare_progress.py` `original`); {} rewritten-rust occurrences ({} unique names, superset of `compare_progress.py` `Rust={}`).", rows.len(), cp_original.len(), rewritten.len(), mine_rewritten.len(), cp_rewritten.len()));
    out.push(format!("- `compare_progress.py` Rust-name bug (observation): `re.sub(r'#[^\\n]*\\n','')` eats doc-comment lines containing `#` and joins+deletes the next line; {} real port-side Rust names invisible: {}. Audit uses the corrected line-preserving extraction (superset asserted).", cp_invisible_bug.len(), invisible_bug_rendered));
    out.push(format!("- Tools exclusion (user decision 2026-12-15): the `compare_progress` Rust-side scan prunes directories named `tools` (rewriting infrastructure, not ports); {} names there are absent from the `Rust=N` count above and stay listed in the `## Rewritten-rust inventory` table (rows matched into `tools/` carry the `rust-name-cp-invisible` note).", cp_invisible_tools));
    out.push(format!("- Status occurrences: `DONE={done_count}` (confirmed ports: unique canonical-name match {done_unique}, R2 empty-original mirrors {done_mirror}, R4 test citations {done_citation}, R4 body-similarity winners {done_sim_winner}; equivalence NOT verified), `NOT_STARTED={ns_count}` (name miss, R1 ambient demotions {ambient_demoted}, R3 stub demotions {stub_demoted}, unconfirmed collisions {collision_unconfirmed}: a name shared by several originals cannot be attributed to one port without citation/similarity evidence); unique-name remaining: `compare_progress` says {remaining_canon}, corrected audit says {remaining_accurate}; both recorded, neither is equivalence proof."));
    out.push(format!("- Mechanical no-op check on matched Rust bodies: {} rows truly flagged (`noop:empty-body`/`noop:todo!/unimplemented!`/`noop:println-only`), {} rows `clean (mixed impls; others flagged)`; the confirmation cascade rewrites statuses (R3 demotes rows whose counterparts are all stubs; R1 demotes ambient name matches); see `## Audited inventory` `notes`.", truly_flagged.len(), mixed_clean.len()));
    out.push(format!("- `engine/`: {engine_files} files (observation); full Gecko tree; excluded from the name-based queue by `compare_progress.py` design and TODO source-of-truth (inference); whether engine equivalence is required is UNKNOWN; recorded, not dropped."));
    out.push("- `cargo-deny` 0.22.3 installed (`which cargo-deny` non-empty; observation, user-approved install); `deny.toml` fail-closed license allowlist (Apache-2.0/MIT/MPL-2.0/Unicode-3.0); Stop gate `cargo deny check` runs clean each batch. `cargo-audit` installed; `rea` CLI installed but REA MCP not in session toolset; ordinary complete-source analysis uses normal read-only tools (skill rule).".to_string());
    out.push(format!("- Ambient `.d.ts` declarations among NOT STARTED: {ambient_ns} occurrences (observation; no body); kept with positions, sorted last, no batch assigned; R1: ambient declarations never become DONE (not implementation units — name matches demote with reason `ambient-dts`); whether they count as rewrite units is UNKNOWN (scope decision pending; user may override)."));
    out.push("- `TODO NOT_STARTED` grep-line count differs from occurrence/name counts (different units); both recorded, neither is equivalence proof.".to_string());
    out.push(String::new());
    for sec in ["Required fields", "Sorting"] {
        if let Some(content) = sections.get(sec) {
            out.push(format!("## {sec}"));
            out.extend(content.iter().cloned());
            out.push(String::new());
        }
    }
    out.push("## Audit method".to_string());
    out.push(String::new());
    out.push(format!("- Checkpoint `{CHECKPOINT}`; script `rewritten-rust/scripts/audit_functions.py`; read-only over `src`, `engine`, `rewritten-rust`; original not run; no downloads."));
    out.push("- Observation: name occurrences (path:line), measured body sizes (brace-match heuristic), DOM/FFI/SessionStore/ContextualIdentityService markers in cleaned code, engine file count, tool availability, `.d.ts` origin.".to_string());
    out.push("- Inference: `DONE` = confirmed port via the cascade — unique canonical-name match with a real (non-stub) counterpart, R2 empty-original mirror, R4 test-origin citation, or R4 unique body-similarity winner >= 0.60 for colliding names (NOT equivalence proof); `NOT_STARTED` = name miss, R1 ambient declaration, R3 all-stub counterparts (mocked-marker/no-op/micro/declaration-only), or unconfirmed collision (absence NOT proven); `size`/`complexity` heuristics; engine scope exclusion; ambient `.d.ts` declarations (no body) are not implementation units: kept with positions, placed last in the sorted queue, no batch assigned, scope decision pending (user may override).".to_string());
    out.push("- Unknown: `dependencies` (no call graph computed), true behavioral equivalence, test status of `[DONE]` units, engine equivalence requirement, whether `.d.ts` ambient declarations count as rewrite units, REA evidence need (none for complete source).".to_string());
    out.push("- No `[DONE]` rewritten here; no positions lost; no fabricated entries; `Total duplicates=0` required after write.".to_string());
    out.push(String::new());
    out.push("## Audited inventory".to_string());
    out.push(String::new());
    out.push("| id | name | status | original_path | line | lang | size | dom | ffi | ss | cis | deps | testability | no_op_risk | complexity | easy | batch | sort | rewritten_path | current_rust | observation | inference | unknown | evidence | notes | checkpoint | test_status |".to_string());
    out.push("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|".to_string());
    for r in &rows {
        let mut notes_parts: Vec<String> = Vec::new();
        if r.status == "DONE" && r.noop != "clean" {
            notes_parts.push(r.noop.clone());
        }
        if r.ambient {
            notes_parts.push("ambient .d.ts declaration (no body)".to_string());
        }
        if !r.sim_note.is_empty() {
            notes_parts.push(r.sim_note.clone());
        }
        let notes = if notes_parts.is_empty() {
            "-".to_string()
        } else {
            notes_parts.join("; ")
        };
        let risk = if r.ss == "yes" || r.cis == "yes" {
            "high"
        } else if r.dom == "yes" || r.ffi == "yes" {
            "medium"
        } else {
            "low"
        };
        let batch = r.batch.as_deref().unwrap_or("-");
        let sort = match r.sort {
            Some(s) => s.to_string(),
            None => "-".to_string(),
        };
        let current_rust = if r.status == "DONE" {
            r.rewritten.clone()
        } else {
            "-".to_string()
        };
        out.push(format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | unknown | unit+edge+behavioral+security | {} | {} | {} | {} | {} | {} | {} | measured | {} | deps;equivalence | audit_functions.py | {} | {} | {} |",
            r.id, r.name, r.status, r.path, r.line, r.lang, r.size, r.dom, r.ffi, r.ss, r.cis,
            risk, r.cx, r.easy, batch, sort, r.rewritten, current_rust, r.reason, notes,
            CHECKPOINT, r.test_status
        ));
    }
    out.push(String::new());
    out.push("## Rewritten-rust inventory".to_string());
    out.push(String::new());
    out.push("| name | canonical | path | line | size | matched_original |".to_string());
    out.push("|---|---|---|---|---|---|".to_string());
    let mut rew_order: Vec<usize> = (0..rewritten.len()).collect();
    rew_order.sort_by(|&a, &b| {
        (&rewritten[a].rel, rewritten[a].line).cmp(&(&rewritten[b].rel, rewritten[b].line))
    });
    for &i in &rew_order {
        let o = &rewritten[i];
        let can = canonical_name(&o.name)?;
        let matched = if orig_canon.contains(&can) {
            o.name.clone()
        } else {
            "-".to_string()
        };
        out.push(format!(
            "| {} | {} | {} | {} | {} | {} |",
            o.name, can, o.rel, o.line, o.size, matched
        ));
    }
    out.push(String::new());
    out.push("## Sorted queue".to_string());
    out.push(String::new());
    out.push(format!("NOT STARTED sorted by keys `module(directory under src/, alphabetical)→rewrite_complexity(easy→medium→complex)→size→dependencies(unknown,stable)→testability(uniform)→no_op_risk→DOM/FFI→original_location`; ambient `.d.ts` declarations (no body) placed last, no batch; batches (module-local, numbering continues the historical work-package sequence from B061): easy size<=5 → up to 10 per batch, easy size 6-19 → 3 per batch, medium → body-similarity clusters (anchor sim >= 0.50, max 4 members; dissimilar one-by-one), complex → one per batch. {ns_count} entries."));
    out.push(String::new());
    out.push(
        "| sort | id | name | original | size | dom | ffi | easy | batch | reason |".to_string(),
    );
    out.push("|---|---|---|---|---|---|---|---|---|---|".to_string());
    for &i in &ns_idx {
        let r = &rows[i];
        let mut reason_q = r.reason.to_string();
        if r.ambient {
            reason_q += "; ambient .d.ts declaration; no body; not an implementation unit; scope decision pending";
        }
        let batch = r.batch.as_deref().unwrap_or("-");
        let sort = r
            .sort
            .map(|s| s.to_string())
            .unwrap_or_else(|| "-".to_string());
        out.push(format!(
            "| {sort} | {} | {} | {}:{} | {} | {} | {} | {} | {} | {} |",
            r.id, r.name, r.path, r.line, r.size, r.dom, r.ffi, r.easy, batch, reason_q
        ));
    }
    out.push(String::new());

    let joined = out.join("\n");
    std::fs::write(&queue_path, joined).map_err(ToolError::Io)?;

    print_out(&format!(
        "rows={} unique_names={} rewritten_occ={} rewritten_names_mine={} rewritten_names_cp={}",
        rows.len(),
        cp_original.len(),
        rewritten.len(),
        mine_rewritten.len(),
        cp_rewritten.len()
    ));
    let medium_count = ns_idx.iter().filter(|&&i| rows[i].cx == "medium").count();
    let complex_count = ns_idx.iter().filter(|&&i| rows[i].cx == "complex").count();
    print_out(&format!(
        "DONE={done_count} NOT_STARTED={ns_count} done_unique={done_unique} done_mirror_r2={done_mirror} done_citation_r4={done_citation} done_simwinner_r4={done_sim_winner} ambient_demoted_r1={ambient_demoted} stub_demoted_r3={stub_demoted} collision_unconfirmed={collision_unconfirmed} remaining_names_cp={remaining_canon} remaining_accurate={remaining_accurate} noop_truly_flagged={} noop_mixed={} engine_files={engine_files}",
        truly_flagged.len(),
        mixed_clean.len(),
        engine_files = engine_files
    ));
    print_out(&format!("cp_invisible={}", py_list_repr(&cp_invisible)));
    print_out(&format!(
        "batches={} easy_tiny={} easy_small={} medium_clusters={} complex_singles={} medium={medium_count} complex={complex_count}",
        batch_no - BATCH_NO_START,
        easy_tiny_seen,
        easy_small_seen,
        medium_clusters,
        complex_batches,
        medium_count = medium_count,
        complex_count = complex_count
    ));
    for &i in truly_flagged.iter().take(12) {
        print_out(&format!(
            "noop-flag: {} {} {}",
            rows[i].name, rows[i].rewritten, rows[i].noop
        ));
    }
    Ok(0)
}

/// Raw recursive file count with NO exclusions (verbatim
/// `sum(len(files) for _, _, files in os.walk(...))`); directory errors are
/// swallowed like `os.walk(onerror=None)`. With `threads > 1` the top-level
/// subdirectories are chunked across scoped workers — the count is an
/// integer sum, order-independent and deterministic; `threads <= 1`
/// (`--serial`) keeps the single stack walk.
fn count_files_raw(dir: &Path, threads: usize) -> usize {
    if threads <= 1 {
        return count_files_raw_seq(dir);
    }
    let (files, dirs) = match list_dir_level(dir) {
        Ok(v) => v,
        Err(_) => return 0,
    };
    if dirs.is_empty() {
        return files.len();
    }
    let nt = threads.min(dirs.len());
    let chunk = dirs.len().div_ceil(nt);
    std::thread::scope(|s| {
        let mut handles = Vec::new();
        for group in dirs.chunks(chunk) {
            handles
                .push(s.spawn(move || group.iter().map(|d| count_files_raw_seq(d)).sum::<usize>()));
        }
        let mut sub = 0usize;
        for h in handles {
            // The worker body is total (directory errors are swallowed in
            // `count_files_raw_seq`), so a join failure is unreachable;
            // count it as zero rather than aborting the walk.
            sub += h.join().unwrap_or(0);
        }
        files.len() + sub
    })
}

/// Single-stack sequential variant of [`count_files_raw`].
fn count_files_raw_seq(dir: &Path) -> usize {
    let mut count = 0usize;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let (files, dirs) = match list_dir_level(&d) {
            Ok(v) => v,
            Err(_) => continue,
        };
        count += files.len();
        stack.extend(dirs);
    }
    count
}

#[cfg(test)]
#[path = "audit_row_tests.rs"]
mod audit_row_tests;
