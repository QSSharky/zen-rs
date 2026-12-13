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
//! CLI: `audit-functions [--root PATH]`. The `--root` override is an additive
//! extension (the Python script derived ROOT from its own file location and
//! accepted no arguments); with no `--root` the repo root is discovered the
//! same way (walk-up from the executable, cwd fallback), so the Python-form
//! invocation behaves identically.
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
use std::sync::OnceLock;

use regex::Regex;

use super::check_duplicates::resolve_path_arg;
use super::compare_progress::{
    clean_js_text, get_functions, is_comment, is_js_comment, JS_RESERVED, JS_STANDARD,
};
use super::{
    canonical_name, decode_utf8_ignore, list_dir_level, print_out, py_list_repr, py_splitlines,
    read_file_bytes, resolve_repo_root, ToolError, ToolResult,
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
            out.push(Occ {
                name: name.to_string(),
                rel: rel.clone(),
                line: line_at(&starts, full.start()),
                size,
                body,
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
    pub reason: &'static str,
    pub test_status: &'static str,
    pub can: String,
    pub ambient: bool,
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

/// Parse `--root PATH` (additive extension; the Python script took no
/// arguments). Any other argument is a usage error.
fn parse_root_arg(argv: &[String]) -> ToolResult<Option<String>> {
    let mut root: Option<String> = None;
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
            other => {
                return Err(ToolError::Usage(format!(
                    "audit-functions takes no arguments (got `{other}`); options: --root PATH"
                )));
            }
        }
    }
    Ok(root)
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

pub fn run_audit_functions(argv: &[String]) -> ToolResult<u8> {
    let root_override = parse_root_arg(argv)?;
    let repo_root = match root_override.as_deref() {
        Some(r) => resolve_path_arg(r),
        None => resolve_repo_root()?,
    };
    let rx = regexes()?;

    let original = iter_original(&repo_root)?;
    let rewritten = iter_rewritten(&repo_root)?;

    // Consistency assertions vs compare_progress (same name sets the Python
    // tool asserts; paths are absolute here, see module docs).
    let cp_original = get_functions(&repo_root.join("src").to_string_lossy(), false)?;
    let cp_rewritten = get_functions(
        &repo_root
            .join("rewritten-rust")
            .join("src")
            .to_string_lossy(),
        true,
    )?;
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
    let mut rows: Vec<Row> = Vec::with_capacity(original.len());
    // Rows whose DONE would be revoked by the collision guard (counted for
    // the status summary bullet + stdout).
    let mut collision_revoked = 0usize;
    for (idx0, &oi) in order.iter().enumerate() {
        let idx = idx0 + 1;
        let o = &original[oi];
        let can = canonical_name(&o.name)?;
        let matches: Vec<usize> = rust_by_canon.get(&can).cloned().unwrap_or_default();
        let (dom, ffi, ss, cis) = flags(rx, &o.body);
        let cx = complexity(o.size, dom, ffi, ss, cis);
        let easy = if cx == "easy" { "yes" } else { "no" };
        let orig_multiplicity = orig_canon_counts.get(&can).copied().unwrap_or(0);
        let (status, rewritten_path, noop, reason, test_status) = if matches.is_empty() {
            (
                "NOT_STARTED",
                "-".to_string(),
                "-".to_string(),
                "canonical-name-miss; absence not proven",
                "-",
            )
        } else if orig_multiplicity > 1 {
            // Collision guard: N original occurrences share this canonical
            // name; a name-only match cannot say which (if any) was ported,
            // and at most one row per name can be true. Confirming any of
            // them risks a false DONE, so all stay NOT_STARTED.
            collision_revoked += 1;
            (
                "NOT_STARTED",
                "-".to_string(),
                "-".to_string(),
                "canonical-name-collision; multiple originals share the name; attribution unconfirmed",
                "-",
            )
        } else {
            // size==0 occurrences are trait declarations (no body by design);
            // the no-op check applies to impl bodies only.
            let impl_matches: Vec<usize> = matches
                .iter()
                .copied()
                .filter(|&i| rewritten[i].size != 0)
                .collect();
            let chosen = if !impl_matches.is_empty() {
                impl_matches[0]
            } else {
                matches[0]
            };
            let rewritten_path = format!("{}:{}", rewritten[chosen].rel, rewritten[chosen].line);
            let noop = if !impl_matches.is_empty() {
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
            } else {
                "declarations-only (trait; no impl body)".to_string()
            };
            let mut noop = noop;
            if cp_invisible_canon.contains(&can) {
                noop.push_str("; rust-name-cp-invisible");
            }
            (
                "DONE",
                rewritten_path,
                noop,
                "canonical-name-match; equivalence unverified",
                "unknown",
            )
        };
        let ambient = o.rel.ends_with(".d.ts");
        rows.push(Row {
            id: format!("Q{idx:04}"),
            name: o.name.clone(),
            status,
            path: o.rel.clone(),
            line: o.line,
            lang: lang_of(&o.rel),
            size: o.size,
            dom,
            ffi,
            ss,
            cis,
            easy,
            cx,
            rewritten: rewritten_path,
            noop,
            reason,
            test_status,
            can,
            ambient,
            sort: None,
            batch: None,
        });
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
    // Sort keys per FUNCTION_QUEUE: ambient last, size -> complexity ->
    // dependencies (unknown, stable) -> testability (uniform) -> no_op_risk
    // -> DOM/FFI -> original location (stable sort, as Python).
    ns_idx.sort_by(|&a, &b| {
        let ra = &rows[a];
        let rb = &rows[b];
        (
            u8::from(ra.ambient),
            if ra.size >= 0 {
                ra.size
            } else {
                SIZE_UNKNOWN_KEY
            },
            cx_rank(ra.cx),
            risk_rank(ra.dom, ra.ffi, ra.ss, ra.cis),
            ra.dom != "no",
            ra.ffi != "no",
            &ra.path,
            ra.line,
            &ra.name,
        )
            .cmp(&(
                u8::from(rb.ambient),
                if rb.size >= 0 {
                    rb.size
                } else {
                    SIZE_UNKNOWN_KEY
                },
                cx_rank(rb.cx),
                risk_rank(rb.dom, rb.ffi, rb.ss, rb.cis),
                rb.dom != "no",
                rb.ffi != "no",
                &rb.path,
                rb.line,
                &rb.name,
            ))
    });

    // Easy-batch assignment: batches of 5 in sorted order, non-ambient only.
    let mut batch_no = 0usize;
    let mut easy_seen = 0usize;
    for (pos, &i) in ns_idx.iter().enumerate() {
        rows[i].sort = Some(pos + 1);
        if rows[i].easy == "yes" && !rows[i].ambient {
            if easy_seen.is_multiple_of(5) {
                batch_no += 1;
            }
            rows[i].batch = Some(format!("B{batch_no:03}"));
            easy_seen += 1;
        } else {
            rows[i].batch = Some("-".to_string());
        }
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

    // engine file count: raw walk, NO exclusions (verbatim).
    let engine_files = count_files_raw(&repo_root.join("engine"));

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

    let invisible_rendered: String = cp_invisible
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
    out.push(format!("- `compare_progress.py` Rust-name bug (observation): `re.sub(r'#[^\\n]*\\n','')` eats doc-comment lines containing `#` and joins+deletes the next line; {} real Rust names invisible: {}. Audit uses the corrected line-preserving extraction (superset asserted).", cp_invisible.len(), invisible_rendered));
    out.push(format!("- Status occurrences: `DONE={done_count}` (canonical-name match AND the name unique among original occurrences; equivalence NOT verified), `NOT_STARTED={ns_count}` (of which {collision_revoked} name-collision revocations: a name shared by several originals cannot be attributed to one port, so such rows stay unconfirmed); unique-name remaining: `compare_progress` says {remaining_canon}, corrected audit says {remaining_accurate}; both recorded, neither is equivalence proof."));
    out.push(format!("- Mechanical no-op check on matched Rust bodies: {} rows truly flagged (`noop:empty-body`/`noop:todo!/unimplemented!`/`noop:println-only`), {} rows `clean (mixed impls; others flagged)`; statuses NOT rewritten here; see `## Audited inventory` `notes`.", truly_flagged.len(), mixed_clean.len()));
    out.push(format!("- `engine/`: {engine_files} files (observation); full Gecko tree; excluded from the name-based queue by `compare_progress.py` design and TODO source-of-truth (inference); whether engine equivalence is required is UNKNOWN; recorded, not dropped."));
    out.push("- `cargo-deny` 0.22.3 installed (`which cargo-deny` non-empty; observation, user-approved install); `deny.toml` fail-closed license allowlist (Apache-2.0/MIT/MPL-2.0/Unicode-3.0); Stop gate `cargo deny check` runs clean each batch. `cargo-audit` installed; `rea` CLI installed but REA MCP not in session toolset; ordinary complete-source analysis uses normal read-only tools (skill rule).".to_string());
    out.push(format!("- Ambient `.d.ts` declarations among NOT STARTED: {ambient_ns} occurrences (observation; no body); kept with positions, sorted last, no easy batch assigned; whether they count as rewrite units is UNKNOWN (scope decision pending; user may override)."));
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
    out.push("- Inference: `DONE` = canonical-name match in rewritten-rust AND the canonical name unique among original occurrences (collision guard: a name shared by several originals cannot be attributed to one port; such rows stay NOT_STARTED; NOT equivalence proof); `NOT_STARTED` = name miss or name collision (absence NOT proven); `size`/`complexity` heuristics; engine scope exclusion; ambient `.d.ts` declarations (no body) are not implementation units: kept with positions, placed last in the sorted queue, no easy batch assigned, scope decision pending (user may override).".to_string());
    out.push("- Unknown: `dependencies` (no call graph computed), true behavioral equivalence, test status of `[DONE]` units, engine equivalence requirement, whether `.d.ts` ambient declarations count as rewrite units, REA evidence need (none for complete source).".to_string());
    out.push("- No `[DONE]` rewritten here; no positions lost; no fabricated entries; `Total duplicates=0` required after write.".to_string());
    out.push(String::new());
    out.push("## Audited inventory".to_string());
    out.push(String::new());
    out.push("| id | name | status | original_path | line | lang | size | dom | ffi | ss | cis | deps | testability | no_op_risk | complexity | easy | batch | sort | rewritten_path | current_rust | observation | inference | unknown | evidence | notes | checkpoint | test_status |".to_string());
    out.push("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|".to_string());
    for r in &rows {
        let mut notes = if r.status == "DONE" && r.noop != "clean" {
            r.noop.clone()
        } else {
            "-".to_string()
        };
        if r.ambient {
            notes = (if notes != "-" {
                format!("{notes}; ")
            } else {
                String::new()
            }) + "ambient .d.ts declaration (no body)";
        }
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
    out.push(format!("NOT STARTED sorted by keys `size→rewrite_complexity→dependencies(unknown,stable)→testability(uniform)→no_op_risk→DOM/FFI→original_location`; smallest/easiest first; ambient `.d.ts` declarations (no body) placed last, no batch; easy batches of 5 in sorted order (non-ambient only); complex/medium sequential one-by-one. {ns_count} entries."));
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
        "DONE={done_count} NOT_STARTED={ns_count} name_collision_revoked={collision_revoked} remaining_names_cp={remaining_canon} remaining_accurate={remaining_accurate} noop_truly_flagged={} noop_mixed={} engine_files={engine_files}",
        truly_flagged.len(),
        mixed_clean.len()
    ));
    print_out(&format!("cp_invisible={}", py_list_repr(&cp_invisible)));
    print_out(&format!(
        "easy={easy_seen} batches={batch_no} medium={medium_count} complex={complex_count}"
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
/// swallowed like `os.walk(onerror=None)`.
fn count_files_raw(dir: &Path) -> usize {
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
