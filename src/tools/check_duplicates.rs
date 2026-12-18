// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
#![forbid(unsafe_code)]
//! Port of `rewritten-rust/scripts/check_duplicates.py`: the read-only
//! duplicate / no-op-alias / similar-name gate.
//!
//! Output contracts (verbatim):
//! - full scan stdout `[DUP] {name} {rel}:{line}` per duplicate, stderr
//!   `Total duplicates: {n}`, exit 1 when duplicates exist else 0;
//! - `--check-function NAME` stdout `[{tag}] {raw}{ where} kind={kind}
//!   canonical={can} {reason}` per hit, stderr `Checked function: {name};
//!   hits={n}`, exit 1 when any `DUP`/`NOOP` hit;
//! - `--self-test` stderr `self-test: ok` / `self-test: failed ({rc})`,
//!   exit 0/2; usage errors exit 2 (dispatcher).
//!
//! CLI extensions beyond the Python surface (documented, additive only):
//! - `--root PATH` overrides the scan root (Python resolved ROOT from the
//!   script location; a missing root yields an explicit usage error instead);
//! - `--check-functions N1,N2,...` checks several names from ONE shared scan
//!   (K names cost one walk, not K walks — the Python tool re-walked per name
//!   via `similar_functions` -> `iter_functions` + `collect_duplicates`).
//!
//! Structural deviation (documented): the Python tool walks the tree twice in
//! `similar_functions` (`iter_functions` + `collect_duplicates`); the port
//! builds ONE [`CheckIndex`] per run (one walk, one read per file) that feeds
//! both the full scan and every `--check-function*` query. `--check-functions`
//! reuses the same index.
//!
//! Faithfulness notes:
//! - `canonical` here is the check_duplicates normalizer (extra capitals rule,
//!   backtick/paren handling), NOT `compare_progress::canonical_name`; both
//!   live side by side on purpose.
//! - `FN_RE` accepts generic parameters (`(?:<[^;{()]*>)?`); compare_progress'
//!   `RS_FUNC_RE` was aligned to the same shape (FIX approved — goal §5);
//!   the literal contains `unsafe\s+`, a
//!   known forbidden-scan hit (ported pattern, not a code use).
//! - `RUST_COMMENT_OR_STRING_RE`'s line-comment arm `//.*?(?=\n|$)` is ported
//!   as `//[^\n]*` — identical match spans (lazy `.` + lookahead stop at the
//!   first newline; the Rust regex crate has no lookarounds).
//! - The dead-code benign-name check in the Python `iter_functions` `.rs`
//!   branch (`if ...: pass`) is a no-op there; it is omitted here.
//! - `iter_functions` rejoins `splitlines()` with `\n` (normalising exotic
//!   breaks) while `scan_rs` uses the raw text; both views are preserved.
//! - FIX (approved): when `--check-function*` results would exceed the 20-hit
//!   limit, exact canonical hits (`other_can == can`) are stable-partitioned
//!   to the front before truncation, so a `[DONE]` exact-name entry is never
//!   hidden by 20+ similar-name entries. Without truncation the output is
//!   byte-identical to Python.
//!
//! Pending items (listed, not silently fixed): none new in this module.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use regex::Regex;

use super::{
    canonical, decode_utf8_sig_replace, list_dir_level, print_err, print_out, py_splitlines,
    read_file_bytes, resolve_rewritten_rust_root, seq_ratio, ToolError, ToolResult,
};

/// Similar-name hit cap (Python `limit: int = 20`).
pub const LIMIT: usize = 20;

/// Directories pruned at every level (verbatim `EXCLUDE_DIRS`).
pub const EXCLUDE_DIRS: [&str; 8] = [
    ".git",
    "target",
    "build",
    "node_modules",
    "__pycache__",
    ".venv",
    "dist",
    ".cache",
];

/// Names whose repetition across modules/impls is benign (verbatim
/// `BENIGN_NAMES`; matched against the CANONICAL form in `scan_rs`).
pub const BENIGN_NAMES: [&str; 7] = [
    "new",
    "default",
    "init",
    "render",
    "trim_url",
    "get_markup",
    "builtin_id_for_guid",
];

/// Markdown lines that never count as content duplicates (verbatim
/// `STRUCTURAL_MD`).
pub const STRUCTURAL_MD: [&str; 13] = [
    "",
    "---",
    "***",
    "___",
    "```",
    "```text",
    "```rust",
    "```python",
    "```sh",
    "### функции",
    "### функции:",
    "### functions",
    "### functions:",
];

/// Status-entry pattern (verbatim `STATUS_RE`, case-insensitive).
const STATUS_RE: &str = r"(?i)^\s*(?:[-*+]\s*)?\[(DONE|IN PROGRESS|NOT STARTED)\]\s*(.*)$";
/// Implementation-prefix stripper (verbatim `IMPLEMENT_RE`).
const IMPLEMENT_RE: &str = r"(?i)^(?:Реализовать|Реализовано|Реализован|Implement|Implemented)\s+";
/// Plain-name test for status targets (verbatim `SIMPLE_NAME_RE`).
const SIMPLE_NAME_RE: &str = r"^[A-Za-z0-9_:.\-]+$";
/// Rust function-definition pattern (verbatim `FN_RE`; note the generic
/// parameter arm and the `unsafe\s+` literal — documented forbidden-scan hit).
const FN_RE: &str = r#"\b(?:pub(?:\([^)]*\))?\s+)?(?:async\s+|const\s+|unsafe\s+|extern\s+"[^"]*"\s+)*fn\s+([A-Za-z0-9_]+)\s*(?:<[^;{()]*>)?\s*\("#;
/// Comment/string noise pattern (verbatim `RUST_COMMENT_OR_STRING_RE` with
/// `re.DOTALL`; the line-comment arm is the equivalent `//[^\n]*` port).
const RUST_NOISE_RE: &str = r#"(?s)//[^\n]*|/\*.*?\*/|"(?:\\.|[^"\\])*""#;
/// FUNCTIONS.md bullet pattern. Python uses `re.match` (implicitly anchored at
/// the start of the line); the Rust `regex` crate's `captures` searches from any
/// position, so the pattern is anchored with `^` to faithfully reproduce
/// `re.match`. Without `^`, prose such as "... packing + `log` (B017)." would
/// match (`+` read as a bullet char) and yield a spurious `function-duplicate`
/// (observed: FUNCTIONS.md `log(message, dump)` flagged against a prose line).
/// Shared by the full-scan `function-duplicate` path and the `--check-function`
/// `md-bullet` path; Python's `check_function` md scan also uses `re.match`.
const BULLET_RE: &str = r"^\s*[-*+]\s+`([^`]+)`";
/// FINDINGS.md heading pattern (verbatim; note the lazy group + optional
/// backticks).
const HEADING_RE: &str = r"^\s*##\s+`?([^`\n]+?)`?\s*$";
/// Markdown table separator rule (verbatim from `_structural_md`).
const TABLE_RULE_RE: &str = r"^\|?\s*:?-{3,}:?\s*(\|\s*:?-{3,}:?\s*)*\|?$";

/// No-op alias patterns (verbatim `NOOP_NAME_PATTERNS`, 21 entries, matched
/// with `search` semantics against the canonical form).
const NOOP_PATTERNS: [&str; 21] = [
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
];

/// Real `applyOrdering`/`applyRelativeOrder` bases (verbatim
/// `REAL_APPLY_BASES`, 14 entries); never treated as no-op aliases.
pub const REAL_APPLY_BASES: [&str; 14] = [
    "apply_ordering",
    "apply_ordering_core",
    "apply_ordering_assemble",
    "apply_ordering_failed",
    "apply_ordering_failed_with_inputs",
    "apply_relative_order",
    "apply_relative_order_moves",
    "apply_folders",
    "apply_folders_core",
    "apply_tabs",
    "apply_tabs_core",
    "apply_tabs_core_with_fail",
    "apply_grid_layout",
    "apply_grid_to_tabs",
];

struct DupRegexes {
    status: Regex,
    implement: Regex,
    simple_name: Regex,
    fn_re: Regex,
    noise: Regex,
    bullet: Regex,
    heading: Regex,
    table_rule: Regex,
    noop: Vec<Regex>,
}

fn regexes() -> ToolResult<&'static DupRegexes> {
    static CACHE: OnceLock<Result<DupRegexes, String>> = OnceLock::new();
    let built = CACHE.get_or_init(|| {
        let mk = |p: &str| Regex::new(p).map_err(|e| e.to_string());
        let mut set = DupRegexes {
            status: mk(STATUS_RE)?,
            implement: mk(IMPLEMENT_RE)?,
            simple_name: mk(SIMPLE_NAME_RE)?,
            fn_re: mk(FN_RE)?,
            noise: mk(RUST_NOISE_RE)?,
            bullet: mk(BULLET_RE)?,
            heading: mk(HEADING_RE)?,
            table_rule: mk(TABLE_RULE_RE)?,
            noop: Vec::new(),
        };
        for p in NOOP_PATTERNS {
            set.noop.push(mk(p)?);
        }
        Ok(set)
    });
    built.as_ref().map_err(|m| ToolError::Regex(m.clone()))
}

/// One duplicate entry: `(name, rel, line, kind)` plus the precomputed
/// canonical form used for sorting/dedup keys (Python recomputes it per
/// comparison; the value is identical).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dup {
    pub name: String,
    pub can: String,
    pub rel: String,
    pub line: usize,
    pub kind: &'static str,
}

/// One scanned function/name occurrence (the `iter_functions` stream).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Occurrence {
    pub can: String,
    pub raw: String,
    pub line: usize,
    pub kind: &'static str,
    pub rel: String,
}

/// One `--check-function*` hit (the 7-tuple of Python `similar_functions`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub tag: &'static str,
    pub raw: String,
    pub rel: String,
    pub line: usize,
    pub kind: &'static str,
    pub reason: String,
    pub other_can: String,
}

/// The single-scan index: every occurrence plus the finalized duplicate list.
#[derive(Debug, Default)]
pub struct CheckIndex {
    pub occurrences: Vec<Occurrence>,
    pub dups: Vec<Dup>,
}

/// Python `str.isspace()` semantics: Unicode whitespace PLUS the file/group
/// separators 0x1c-0x1e (Python treats them as space; Rust's `is_whitespace`
/// does not). Used for the `lstrip()`-style semicolon test after a match.
fn py_is_space(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{1c}' | '\u{1d}' | '\u{1e}')
}

/// Whether the first non-(Python-)space character at/after `end` in `content`
/// is `;` — the Python `content[m.end():].lstrip().startswith(";")` test that
/// marks trait-style declarations.
fn tail_startswith_semicolon(content: &str, end: usize) -> bool {
    let tail = &content[end..];
    let mut iter = tail.chars().skip_while(|c| py_is_space(*c));
    matches!(iter.next(), Some(';'))
}

/// Prefix test `s.starts_with(prefix + "_")` without allocating (canonical
/// names are ASCII, so byte comparison is exact).
fn prefixed_with_underscore(prefix: &str, s: &str) -> bool {
    s.len() > prefix.len()
        && s.as_bytes().starts_with(prefix.as_bytes())
        && s.as_bytes()[prefix.len()] == b'_'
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

/// Strip comments/strings while preserving newlines (verbatim
/// `_strip_rust_noise`: every matched char becomes a space, `\n` stays).
fn strip_rust_noise(content: &str) -> ToolResult<String> {
    let rx = regexes()?;
    let out = rx.noise.replace_all(content, |caps: &regex::Captures| {
        caps[0]
            .chars()
            .map(|c| if c == '\n' { '\n' } else { ' ' })
            .collect::<String>()
    });
    Ok(out.into_owned())
}

/// Strip the `Реализовать`/`Implement` prefix and trailing dots (verbatim
/// `_clean_status_rest`).
fn clean_status_rest(rest: &str) -> ToolResult<String> {
    let rx = regexes()?;
    let s = rx.implement.replace(rest.trim(), "");
    let s = s.trim().trim_end_matches('.').trim();
    Ok(s.to_string())
}

/// `(status, name)` for `[STATUS] name` entries only, not prose mentions
/// (verbatim `status_target`).
pub fn status_target(line: &str) -> ToolResult<Option<(String, String)>> {
    let rx = regexes()?;
    let Some(caps) = rx.status.captures(line) else {
        return Ok(None);
    };
    let status = caps
        .get(1)
        .map(|m| m.as_str().to_uppercase().replace('_', " "))
        .unwrap_or_default();
    let rest = clean_status_rest(caps.get(2).map(|m| m.as_str()).unwrap_or_default())?;
    // `[DONE] `name`` or `[DONE] Реализовать `name`.`
    if rest.starts_with('`') && rest.ends_with('`') && rest.matches('`').count() == 2 {
        let inner = &rest[1..rest.len() - 1];
        return Ok(Some((status, inner.trim().to_string())));
    }
    // plain `[DONE] name`; not `[DONE] text `name`` prose.
    if rx.simple_name.is_match(&rest) {
        return Ok(Some((status, rest.trim().to_string())));
    }
    Ok(None)
}

/// Structural (non-content) markdown test (verbatim `_structural_md`).
pub fn structural_md(key: &str) -> ToolResult<bool> {
    let k = key.trim().to_lowercase();
    if STRUCTURAL_MD.contains(&k.as_str()) {
        return Ok(true);
    }
    if !k.is_empty() && k.chars().all(|c| matches!(c, '-' | '*' | '_' | ' ')) {
        return Ok(true);
    }
    let rx = regexes()?;
    Ok(rx.table_rule.is_match(&k))
}

/// Read-only `.md` duplicate scan over pre-split lines (verbatim `scan_md`;
/// the Python function re-reads the file, the port receives the decoded lines
/// from the single shared read).
fn scan_md_into(
    lines: &[&str],
    rel: &str,
    is_functions: bool,
    is_findings: bool,
    dups: &mut Vec<Dup>,
) -> ToolResult<()> {
    let rx = regexes()?;
    let targets: Vec<Option<(String, String)>> = lines
        .iter()
        .map(|line| status_target(line))
        .collect::<ToolResult<Vec<_>>>()?;
    // `done` = canonical names of every DONE target (non-empty canonical only).
    let mut done: HashSet<String> = HashSet::new();
    for (status, name) in targets.iter().flatten() {
        if status == "DONE" {
            let can = canonical(name)?;
            if !can.is_empty() {
                done.insert(can);
            }
        }
    }

    let mut seen_line: HashMap<&str, usize> = HashMap::new();
    let mut seen_status: HashSet<(String, String)> = HashSet::new();
    let mut seen_funcs: HashMap<String, usize> = HashMap::new();
    let mut seen_heading: HashMap<String, usize> = HashMap::new();

    for (idx, line) in lines.iter().enumerate() {
        let i = idx + 1;
        let key = line.trim();
        if !key.is_empty() && !structural_md(key)? {
            if seen_line.contains_key(key) {
                dups.push(Dup {
                    name: key.to_string(),
                    can: canonical(key)?,
                    rel: rel.to_string(),
                    line: i,
                    kind: "md-line",
                });
            } else {
                seen_line.insert(key, i);
            }
        }

        if let Some((status, name)) = &targets[idx] {
            let can = canonical(name)?;
            if !can.is_empty() {
                if status == "NOT STARTED" && done.contains(&can) {
                    dups.push(Dup {
                        name: name.clone(),
                        can: can.clone(),
                        rel: rel.to_string(),
                        line: i,
                        kind: "not-started-after-done",
                    });
                }
                if !seen_status.insert((status.clone(), can.clone())) {
                    dups.push(Dup {
                        name: name.clone(),
                        can: can.clone(),
                        rel: rel.to_string(),
                        line: i,
                        kind: "status-duplicate",
                    });
                }
            }
        }

        if is_functions {
            if let Some(caps) = rx.bullet.captures(line) {
                if let Some(g1) = caps.get(1) {
                    let raw_group = g1.as_str();
                    let raw_name = raw_group.trim();
                    let can = canonical(raw_group)?;
                    // `new()`/`init()` in different modules and trait+impl have
                    // different actions.
                    if !can.is_empty() && !BENIGN_NAMES.contains(&can.as_str()) {
                        // Map values are never read (presence only), so
                        // insert-and-test is observationally identical to
                        // Python's `can in seen_funcs` / `seen_funcs[can] = i`.
                        if seen_funcs.insert(can.clone(), i).is_some() {
                            dups.push(Dup {
                                name: raw_name.to_string(),
                                can,
                                rel: rel.to_string(),
                                line: i,
                                kind: "function-duplicate",
                            });
                        }
                    }
                }
            }
        }

        if is_findings {
            if let Some(caps) = rx.heading.captures(line) {
                if let Some(g1) = caps.get(1) {
                    let heading = g1.as_str().trim().trim_end_matches(':').trim();
                    let can = canonical(heading)?;
                    if !can.is_empty() {
                        // Values never read (presence only); insert-and-test
                        // matches Python's dict membership + assignment.
                        if seen_heading.insert(can.clone(), i).is_some() {
                            dups.push(Dup {
                                name: heading.to_string(),
                                can,
                                rel: rel.to_string(),
                                line: i,
                                kind: "heading-duplicate",
                            });
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

/// Read-only accidental per-file `fn NAME` duplicate scan (verbatim
/// `scan_rs`; `content` is the decoded raw text, noise-stripped here).
fn scan_rs_into(content: &str, rel: &str, dups: &mut Vec<Dup>) -> ToolResult<()> {
    let stripped = strip_rust_noise(content)?;
    let rx = regexes()?;
    let starts = line_starts(&stripped);
    let mut seen: HashMap<String, usize> = HashMap::new();
    for caps in rx.fn_re.captures_iter(&stripped) {
        // `captures.get(0)` always exists for a match; modeled without unwrap.
        let Some(full) = caps.get(0) else {
            continue;
        };
        let Some(g1) = caps.get(1) else {
            continue;
        };
        let name = g1.as_str();
        // trait method declarations (`fn name(...);`) are not duplicate
        // implementations.
        if tail_startswith_semicolon(&stripped, full.end()) {
            continue;
        }
        let can = canonical(name)?;
        if BENIGN_NAMES.contains(&can.as_str()) {
            continue;
        }
        let line = line_at(&starts, full.start());
        // Values never read (presence only); insert-and-test matches Python.
        if seen.insert(can.clone(), line).is_some() {
            dups.push(Dup {
                name: name.to_string(),
                can,
                rel: rel.to_string(),
                line,
                kind: "rust-fn-duplicate",
            });
        }
    }
    Ok(())
}

/// `.rs` occurrence stream (verbatim `iter_functions` `.rs` branch: the
/// splitlines-join normalisation, the trait-declaration kind, and NO benign
/// skip — the Python benign check there is dead code).
fn rs_occurrences(content: &str, rel: &str, out: &mut Vec<Occurrence>) -> ToolResult<()> {
    let rejoined = py_splitlines(content).join("\n");
    let stripped = strip_rust_noise(&rejoined)?;
    let rx = regexes()?;
    let starts = line_starts(&stripped);
    for caps in rx.fn_re.captures_iter(&stripped) {
        let Some(full) = caps.get(0) else {
            continue;
        };
        let Some(g1) = caps.get(1) else {
            continue;
        };
        let name = g1.as_str();
        let kind = if tail_startswith_semicolon(&stripped, full.end()) {
            "rust-trait-declaration"
        } else {
            "rust-fn"
        };
        let line = line_at(&starts, full.start());
        let can = canonical(name)?;
        out.push(Occurrence {
            can,
            raw: name.to_string(),
            line,
            kind,
            rel: rel.to_string(),
        });
    }
    Ok(())
}

/// `.md` name stream (verbatim `_function_names_from_md`; note the heading
/// asymmetry: `can` uses the rstrip-ed heading, `raw` does NOT).
fn md_occurrences(lines: &[&str], rel: &str, out: &mut Vec<Occurrence>) -> ToolResult<()> {
    let rx = regexes()?;
    for (idx, line) in lines.iter().enumerate() {
        let i = idx + 1;
        // The md-occurrence generator yields regardless of status (Python
        // `yield canonical(target[1]), target[1], i, "md-status"` ignores it).
        if let Some((_status, name)) = status_target(line)? {
            let can = canonical(&name)?;
            if !can.is_empty() {
                out.push(Occurrence {
                    can,
                    raw: name,
                    line: i,
                    kind: "md-status",
                    rel: rel.to_string(),
                });
            }
        }
        if let Some(caps) = rx.bullet.captures(line) {
            if let Some(g1) = caps.get(1) {
                let raw_group = g1.as_str();
                out.push(Occurrence {
                    can: canonical(raw_group)?,
                    raw: raw_group.trim().to_string(),
                    line: i,
                    kind: "md-bullet",
                    rel: rel.to_string(),
                });
            }
        }
        if let Some(caps) = rx.heading.captures(line) {
            if let Some(g1) = caps.get(1) {
                let g1s = g1.as_str();
                out.push(Occurrence {
                    can: canonical(g1s.trim().trim_end_matches(':').trim())?,
                    raw: g1s.trim().to_string(),
                    line: i,
                    kind: "md-heading",
                    rel: rel.to_string(),
                });
            }
        }
    }
    Ok(())
}

/// Sort + dedup the raw per-file duplicates (verbatim `collect_duplicates`
/// tail: sort by `(path, line, canonical(name), kind)` — sorting by `rel` is
/// equivalent because every path shares the root prefix — then drop repeated
/// `(rel, line, canonical, kind)` keys, keeping the first).
fn finalize_duplicates(raw: Vec<Dup>) -> ToolResult<Vec<Dup>> {
    let mut keyed: Vec<((String, usize, String, String), Dup)> = Vec::with_capacity(raw.len());
    for d in raw {
        keyed.push((
            (d.rel.clone(), d.line, d.can.clone(), d.kind.to_string()),
            d,
        ));
    }
    keyed.sort_by(|a, b| {
        (&a.0 .0, &a.0 .1, &a.0 .2, &a.0 .3).cmp(&(&b.0 .0, &b.0 .1, &b.0 .2, &b.0 .3))
    });
    let mut seen: HashSet<(String, usize, String, String)> = HashSet::new();
    let mut out: Vec<Dup> = Vec::with_capacity(keyed.len());
    for (_, d) in keyed {
        if seen.insert((d.rel.clone(), d.line, d.can.clone(), d.kind.to_string())) {
            out.push(d);
        }
    }
    Ok(out)
}

/// One directory level with `os.walk` semantics is provided by
/// [`super::list_dir_level`]; the project walk prunes `EXCLUDE_DIRS`, applies
/// the top-level `src`/`engine` skip rule (only when the root is NOT named
/// `rewritten-rust`), and yields DFS-preorder (sorted dirs, sorted files)
/// exactly like `os.walk(topdown=True)`.
impl CheckIndex {
    /// Build the single-scan index for `root` (one walk, one read per file).
    pub fn build(root: &Path) -> ToolResult<CheckIndex> {
        let root_name = root
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let skip_top = root_name != "rewritten-rust";
        let mut occurrences: Vec<Occurrence> = Vec::new();
        let mut raw_dups: Vec<Dup> = Vec::new();
        // DFS with an explicit stack: pushing dirs reversed makes pops come
        // out in sorted order, matching os.walk's recursion order.
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            let (files, dirs) = match list_dir_level(&dir) {
                Ok(v) => v,
                // os.walk(onerror=None) swallows directory errors.
                Err(_) => continue,
            };
            for f in &files {
                let Ok(rel_path) = f.strip_prefix(root) else {
                    continue;
                };
                let Some(first) = rel_path.components().next() else {
                    continue;
                };
                let rel = rel_path.to_string_lossy().into_owned();
                // never scan original `src/` + `engine/`; scan rewritten-rust
                // only (unless the root IS rewritten-rust).
                if skip_top {
                    let first_str = first.as_os_str().to_string_lossy();
                    if first_str == "src" || first_str == "engine" {
                        continue;
                    }
                }
                let bytes = match read_file_bytes(f) {
                    Ok(b) => b,
                    Err(_) => continue, // per-file skip, like Python's excepts
                };
                let decoded = decode_utf8_sig_replace(&bytes);
                let ext = f
                    .extension()
                    .map(|e| e.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                match ext.as_str() {
                    "md" => {
                        let lines = py_splitlines(&decoded);
                        let fname = f
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        let is_functions = fname == "FUNCTIONS.md";
                        let is_findings = fname == "FINDINGS.md";
                        scan_md_into(&lines, &rel, is_functions, is_findings, &mut raw_dups)?;
                        md_occurrences(&lines, &rel, &mut occurrences)?;
                    }
                    "rs" => {
                        scan_rs_into(&decoded, &rel, &mut raw_dups)?;
                        rs_occurrences(&decoded, &rel, &mut occurrences)?;
                    }
                    _ => {}
                }
            }
            // Prune excluded dirs (already sorted by list_dir_level), then
            // push reversed so the first dir is processed next (DFS preorder).
            let mut kept: Vec<PathBuf> = dirs
                .into_iter()
                .filter(|d| {
                    let n = d
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    !EXCLUDE_DIRS.contains(&n.as_str())
                })
                .collect();
            kept.reverse();
            stack.extend(kept);
        }
        let dups = finalize_duplicates(raw_dups)?;
        Ok(CheckIndex { occurrences, dups })
    }
}

/// No-op alias test (verbatim `is_noop_alias_name`: canonical form, real
/// apply bases exempt, any of the 21 patterns searched).
pub fn is_noop_alias_name(name: &str) -> ToolResult<bool> {
    let can = canonical(name)?;
    if REAL_APPLY_BASES.contains(&can.as_str()) {
        return Ok(false);
    }
    let rx = regexes()?;
    Ok(rx.noop.iter().any(|p| p.is_match(&can)))
}

/// Similar-name query over the shared index (port of `similar_functions`,
/// including the approved truncation fix; see the module docs).
pub fn similar_functions(name: &str, index: &CheckIndex, limit: usize) -> ToolResult<Vec<Hit>> {
    let can = canonical(name)?;
    if can.is_empty() {
        return Ok(Vec::new());
    }
    // duplicate_keys = {(rel, line, canonical(name))} of the full scan.
    let dup_keys: HashSet<(&str, usize, &str)> = index
        .dups
        .iter()
        .map(|d| (d.rel.as_str(), d.line, d.can.as_str()))
        .collect();
    let mut seen: HashSet<(&str, &str, usize, &str, &str)> = HashSet::new();
    let mut hits: Vec<Hit> = Vec::new();
    for occ in &index.occurrences {
        // `not other_can or (other_can == can and kind == trait-decl)` —
        // Python operator precedence preserved.
        if occ.can.is_empty() || (occ.can == can && occ.kind == "rust-trait-declaration") {
            continue;
        }
        let score = seq_ratio(&can, &occ.can);
        // `applyOrdering` == `apply_ordering`; similar stays `[SIMILAR]`.
        let similar = occ.can == can
            || (can.len() >= 4
                && occ.can.len() >= 4
                && (prefixed_with_underscore(&can, &occ.can)
                    || prefixed_with_underscore(&occ.can, &can)))
            || score >= 0.82;
        if !similar {
            continue;
        }
        let (tag, reason) = if dup_keys.contains(&(occ.rel.as_str(), occ.line, occ.can.as_str())) {
            (
                "DUP",
                "actual repeated canonical name reported by full scan".to_string(),
            )
        } else if is_noop_alias_name(&occ.raw)? || is_noop_alias_name(&occ.can)? {
            (
                "NOOP",
                "no-op/unimplemented/domless/no_dom/noop alias".to_string(),
            )
        } else {
            (
                "SIMILAR",
                format!("similar name score={score:.2}; verify action is not repeated"),
            )
        };
        let key = (
            tag,
            occ.rel.as_str(),
            occ.line,
            occ.can.as_str(),
            occ.raw.as_str(),
        );
        if !seen.insert(key) {
            continue;
        }
        hits.push(Hit {
            tag,
            raw: occ.raw.clone(),
            rel: occ.rel.clone(),
            line: occ.line,
            kind: occ.kind,
            reason,
            other_can: occ.can.clone(),
        });
    }
    // Synthetic NOOP for a no-op input name with no matching NOOP hit.
    let noop_raws: ToolResult<Vec<String>> = hits
        .iter()
        .filter(|h| h.tag == "NOOP")
        .map(|h| canonical(&h.raw))
        .collect();
    let noop_raws = noop_raws?;
    if is_noop_alias_name(name)? && !noop_raws.iter().any(|c| c == &can) {
        hits.push(Hit {
            tag: "NOOP",
            raw: name.to_string(),
            rel: String::new(),
            line: 0,
            kind: "input",
            reason: "no-op alias name; use one real base function".to_string(),
            other_can: can.clone(),
        });
    }
    // Order hits the way Python does — `(tag_rank, rel, line, raw)` — with ONE
    // approved refinement (B249): within the SAME tag class, exact canonical
    // hits (`other_can == can`) sort ahead of the rest so `[DONE]` exact names
    // survive the 20-cap. The refinement is tag-aware on purpose: DUP/NOOP are
    // the gate's signal (tag_rank 0/1) and must NEVER be displaced by SIMILAR
    // exact hits, or `--check-function` would return 0 where Python returns 1.
    // (`other_can != can` is `false` for exact hits, so exact sorts first
    // inside each tag class.) Regression pin: check_dup_truncation_tests.
    hits.sort_by(|a, b| {
        (tag_rank(a.tag), a.other_can != can, &a.rel, a.line, &a.raw).cmp(&(
            tag_rank(b.tag),
            b.other_can != can,
            &b.rel,
            b.line,
            &b.raw,
        ))
    });
    hits.truncate(limit);
    Ok(hits)
}

fn tag_rank(tag: &str) -> u8 {
    match tag {
        "DUP" => 0,
        "NOOP" => 1,
        "SIMILAR" => 2,
        _ => 3,
    }
}

/// Print hits in the Python layout: `[{tag}] {raw}{ where} kind={kind}
/// canonical={can} {reason}` (`where` = ` {rel}:{line}` or empty).
fn print_hits(hits: &[Hit]) {
    for h in hits {
        let where_ = if h.rel.is_empty() {
            String::new()
        } else {
            format!(" {}:{}", h.rel, h.line)
        };
        print_out(&format!(
            "[{}] {}{} kind={} canonical={} {}",
            h.tag, h.raw, where_, h.kind, h.other_can, h.reason
        ));
    }
}

/// `--check-function NAME` against a built index (verbatim `check_function`).
pub fn check_function(name: &str, index: &CheckIndex) -> ToolResult<u8> {
    let hits = similar_functions(name, index, LIMIT)?;
    print_hits(&hits);
    print_err(&format!("Checked function: {name}; hits={}", hits.len()));
    Ok(if hits.iter().any(|h| h.tag == "DUP" || h.tag == "NOOP") {
        1
    } else {
        0
    })
}

/// What the run should do (Python `main` positional logic + extensions).
#[derive(Debug, PartialEq, Eq)]
pub enum Plan {
    /// `--self-test` as the only positional argument.
    SelfTest,
    /// Check these names (one shared scan); optional positional root.
    Check(Vec<String>, Option<String>),
    /// Full duplicate scan; optional positional root (non `-`-prefixed only).
    Scan(Option<String>),
}

/// Parse arguments: extension flags (`--root`, `--check-functions`) are
/// consumed anywhere; the REMAINING positional arguments follow the Python
/// `main()` logic exactly, so Python-form invocations behave identically.
pub fn parse_args(argv: &[String]) -> ToolResult<(Plan, Option<String>)> {
    let mut root_override: Option<String> = None;
    let mut check_list: Option<Vec<String>> = None;
    let mut positional: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < argv.len() {
        match argv[i].as_str() {
            "--root" => {
                let value = argv
                    .get(i + 1)
                    .cloned()
                    .ok_or_else(|| ToolError::Usage("--root requires a value".to_string()))?;
                root_override = Some(value);
                i += 2;
            }
            "--check-functions" => {
                let value = argv.get(i + 1).cloned().ok_or_else(|| {
                    ToolError::Usage("--check-functions requires a value".to_string())
                })?;
                check_list = Some(value.split(',').map(|s| s.to_string()).collect());
                i += 2;
            }
            other => {
                positional.push(other.to_string());
                i += 1;
            }
        }
    }
    let mode = if positional == ["--self-test"] {
        Plan::SelfTest
    } else if positional.len() >= 2 && positional[0] == "--check-function" {
        Plan::Check(vec![positional[1].clone()], positional.get(2).cloned())
    } else if let Some(names) = check_list {
        Plan::Check(names, positional.first().cloned())
    } else {
        Plan::Scan(positional.first().filter(|a| !a.starts_with('-')).cloned())
    };
    Ok((mode, root_override))
}

/// Lexically normalise a path (drop `.` components, resolve `..` against the
/// parent) — the fallback for `Path.resolve()` on missing paths.
fn lexical_normalize(p: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for comp in p.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(c) => out.push(c),
            Component::RootDir => {
                out.push("/");
            }
            Component::Prefix(_) => {}
        }
    }
    out
}

/// Resolve a root argument like Python `Path(arg).resolve()`: canonicalise
/// when the path exists; otherwise fall back to an absolute, lexically
/// normalised path (the walk yields nothing either way, matching `os.walk` on
/// a missing root).
pub fn resolve_path_arg(s: &str) -> PathBuf {
    match std::fs::canonicalize(s) {
        Ok(p) => p,
        Err(_) => {
            let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            let candidate = if Path::new(s).is_absolute() {
                PathBuf::from(s)
            } else {
                cwd.join(s)
            };
            lexical_normalize(&candidate)
        }
    }
}

/// Removes the self-test temp tree on every exit path (Drop cannot fail).
struct TempRootGuard(PathBuf);

impl Drop for TempRootGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// 10 in-memory-style cases against a temp project (port of `_self_test`;
/// fixtures are built with `format!` placeholders so no literal `fn NAME(`
/// text lands in this source file, which would flip queue statuses when the
/// audit/compare tools scan `src/tools/`).
fn self_test() -> ToolResult<u8> {
    let dir = std::env::temp_dir().join(format!("check-dup-selftest-{}", uuid::Uuid::new_v4()));
    let _guard = TempRootGuard(dir.clone());
    let root = dir.join("rewritten-rust");
    let ad = root.join("agent-docs");
    let src = root.join("src");
    std::fs::create_dir_all(&ad).map_err(ToolError::Io)?;
    std::fs::create_dir_all(&src).map_err(ToolError::Io)?;

    let apply_ordering = "apply_ordering";
    let todo = ad.join("TODO.md");
    let funcs = ad.join("FUNCTIONS.md");
    let findings = ad.join("FINDINGS.md");
    let lib_rs = src.join("lib.rs");
    let todo_text = "- [DONE] Реализовать `applyOrdering`\n- [NOT STARTED] `apply_ordering`\n";
    let funcs_text = "- `applyOrdering`: x\n- `apply_ordering`: y\n";
    let findings_text = "## `applyOrdering`\nx\n## apply_ordering\ny\n";
    let lib_text = format!(
        "pub fn {}() {{}}\nfn {}() {{}}\n",
        "applyOrdering", apply_ordering
    );
    std::fs::write(&todo, todo_text).map_err(ToolError::Io)?;
    std::fs::write(&funcs, funcs_text).map_err(ToolError::Io)?;
    std::fs::write(&findings, findings_text).map_err(ToolError::Io)?;
    std::fs::write(&lib_rs, &lib_text).map_err(ToolError::Io)?;
    let mut snapshots: Vec<(PathBuf, Vec<u8>)> = vec![
        (todo.clone(), todo_text.as_bytes().to_vec()),
        (funcs.clone(), funcs_text.as_bytes().to_vec()),
        (findings.clone(), findings_text.as_bytes().to_vec()),
        (lib_rs.clone(), lib_text.clone().into_bytes()),
    ];

    // 1 exact `.md` duplicate
    let exact = ad.join("EXACT.md");
    std::fs::write(&exact, "x\nx\n").map_err(ToolError::Io)?;
    snapshots.push((exact.clone(), b"x\nx\n".to_vec()));
    // 2 no false `new()` across modules
    let newf = ad.join("NEW.md");
    let new_text = "## a\n- `new()`: a\n## b\n- `new()`: b\n";
    std::fs::write(&newf, new_text).map_err(ToolError::Io)?;
    snapshots.push((newf.clone(), new_text.as_bytes().to_vec()));
    // 3 no false `init()` across modules
    let initf = ad.join("INIT.md");
    let init_text = "## a\n- `init()`: a\n## b\n- `init()`: b\n";
    std::fs::write(&initf, init_text).map_err(ToolError::Io)?;
    snapshots.push((initf.clone(), init_text.as_bytes().to_vec()));
    // 4 no false trait+impl `new`
    let traitrs = src.join("trait.rs");
    let trait_text = format!(
        "trait T {{ fn {}(); }}\nstruct X;\nimpl T for X {{ fn {}() {{}} }}\nimpl X {{ fn {}() {{}} }}\n",
        "new", "new", "new"
    );
    std::fs::write(&traitrs, &trait_text).map_err(ToolError::Io)?;
    snapshots.push((traitrs.clone(), trait_text.clone().into_bytes()));
    // 5 no false similar name
    let sim = src.join("similar.rs");
    let sim_text = format!(
        "fn {}() {{}}\nfn {}_domless() {{}}\n",
        apply_ordering, apply_ordering
    );
    std::fs::write(&sim, &sim_text).map_err(ToolError::Io)?;
    snapshots.push((sim.clone(), sim_text.clone().into_bytes()));
    // 6 no false prose `browser`
    let prose = ad.join("PROSE.md");
    let prose_text = "- [DONE] Analyze `browser`\n- [DONE] Analyze `toolkit`\n";
    std::fs::write(&prose, prose_text).map_err(ToolError::Io)?;
    snapshots.push((prose.clone(), prose_text.as_bytes().to_vec()));
    // 7 no false structural `---` / code fences
    let structural = ad.join("STRUCTURAL.md");
    let structural_text = "---\n```\nx\n```\n---\n```\ny\n```\n";
    std::fs::write(&structural, structural_text).map_err(ToolError::Io)?;
    snapshots.push((structural.clone(), structural_text.as_bytes().to_vec()));
    // 8 no original `src/` + `engine/` scan when root is original
    let orig = dir.join("orig");
    std::fs::create_dir_all(orig.join("src")).map_err(ToolError::Io)?;
    std::fs::create_dir_all(orig.join("engine")).map_err(ToolError::Io)?;
    std::fs::write(orig.join("src").join("a.md"), "x\nx\n").map_err(ToolError::Io)?;
    std::fs::write(orig.join("engine").join("a.md"), "x\nx\n").map_err(ToolError::Io)?;
    // 9 no generated target scan
    std::fs::create_dir_all(root.join("target")).map_err(ToolError::Io)?;
    std::fs::write(root.join("target").join("x.md"), "x\nx\n").map_err(ToolError::Io)?;
    // 10 Rust comments/strings containing `fn` are not functions
    let commentrs = src.join("comments.rs");
    let comment_text = format!(
        "// fn {}() {{}}\nfn {}() {{}}\nlet s = \"fn {}() {{}}\";\n",
        apply_ordering, apply_ordering, apply_ordering
    );
    std::fs::write(&commentrs, &comment_text).map_err(ToolError::Io)?;
    snapshots.push((commentrs.clone(), comment_text.clone().into_bytes()));

    // Run the duplicate scan over the crafted project.
    let dups = CheckIndex::build(&root)?.dups;
    let pairs: HashSet<(String, String)> = dups
        .iter()
        .map(|d| (d.can.clone(), d.kind.to_string()))
        .collect();
    let mut ok = pairs.contains(&(
        "apply_ordering".to_string(),
        "not-started-after-done".to_string(),
    )) && pairs.contains(&(
        "apply_ordering".to_string(),
        "function-duplicate".to_string(),
    )) && pairs.contains(&(
        "apply_ordering".to_string(),
        "heading-duplicate".to_string(),
    )) && pairs.contains(&(
        "apply_ordering".to_string(),
        "rust-fn-duplicate".to_string(),
    ));
    if dups
        .iter()
        .any(|d| d.name == "new" || d.name == "init" || d.name == "browser")
    {
        ok = false;
    }
    if dups.iter().any(|d| d.name == "apply_ordering_domless") {
        ok = false;
    }
    if dups.iter().any(|d| {
        Path::new(&d.rel)
            .file_name()
            .map(|n| n == "STRUCTURAL.md")
            .unwrap_or(false)
    }) {
        ok = false;
    }
    if dups
        .iter()
        .any(|d| d.rel == "target" || d.rel.split('/').any(|part| part == "target"))
    {
        ok = false;
    }
    let orig_dups = CheckIndex::build(&orig)?.dups;
    if !orig_dups.is_empty() {
        ok = false;
    }
    // no mutation of any test project file
    for (path, data) in &snapshots {
        match read_file_bytes(path) {
            Ok(current) => {
                if current != *data {
                    ok = false;
                }
            }
            Err(_) => ok = false,
        }
    }
    Ok(if ok { 0 } else { 2 })
}

/// Run the check-duplicates gate (dispatcher entry). Exit codes: 0 clean,
/// 1 duplicates / DUP-NOOP hits, 2 self-test failure (usage errors exit 2 via
/// the dispatcher).
pub fn run_check_duplicates(argv: &[String]) -> ToolResult<u8> {
    let (plan, root_override) = parse_args(argv)?;
    match plan {
        Plan::SelfTest => {
            let rc = self_test()?;
            let msg = if rc == 0 {
                "self-test: ok".to_string()
            } else {
                format!("self-test: failed ({rc})")
            };
            print_err(&msg);
            Ok(rc)
        }
        Plan::Check(names, root_arg) => {
            let root = match root_override.as_deref().or(root_arg.as_deref()) {
                Some(r) => resolve_path_arg(r),
                None => resolve_rewritten_rust_root()?,
            };
            let index = CheckIndex::build(&root)?;
            let mut code = 0u8;
            for name in &names {
                let hits = similar_functions(name, &index, LIMIT)?;
                print_hits(&hits);
                print_err(&format!("Checked function: {name}; hits={}", hits.len()));
                if hits.iter().any(|h| h.tag == "DUP" || h.tag == "NOOP") {
                    code = 1;
                }
            }
            Ok(code)
        }
        Plan::Scan(root_arg) => {
            let root = match root_override.as_deref().or(root_arg.as_deref()) {
                Some(r) => resolve_path_arg(r),
                None => resolve_rewritten_rust_root()?,
            };
            let index = CheckIndex::build(&root)?;
            for d in &index.dups {
                print_out(&format!("[DUP] {} {}:{}]", d.name, d.rel, d.line));
            }
            print_err(&format!("Total duplicates: {}", index.dups.len()));
            Ok(if index.dups.is_empty() { 0 } else { 1 })
        }
    }
}

#[cfg(test)]
#[path = "check_dup_truncation_tests.rs"]
mod check_dup_truncation_tests;
