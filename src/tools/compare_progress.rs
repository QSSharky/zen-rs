// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
//! Port of the repo-root `compare_progress.py` gate: function-name extraction
//! over the original `src/` tree and `rewritten-rust/src`, plus the progress
//! report (`--original`, `--rewritten`, `--top`, `--json`).
//!
//! Behavioral parity notes:
//! - `clean_js_text` is the single-pass tokenizer ported verbatim (block
//!   comments consumed before line comments can damage them; strings incl.
//!   template literals shield `//` and `/*`; line counts preserved).
//! - `is_js_comment` has NO `#` marker (JS `#method` lines are code); the
//!   Rust-side line filter keeps `#` (`is_comment`), matching Python.
//! - The Rust branch keeps the known attribute-strip hazard
//!   (`#[^\n]*\n` removal joins the following line) — recorded pending
//!   item, not silently fixed here. `RS_FUNC_RE` generic-blindness was
//!   FIXED (approved — goal §5): the name may now be followed by a generic
//!   parameter list, matching `check_duplicates::FN_RE`'s shape.
//! - FIX (approved): `--json` now prints ONLY the JSON object (previously it
//!   printed the full human report first, then the JSON — the header was
//!   skipped but every other text line leaked into "JSON mode").
//! - Deviation (recorded): option parsing accepts `--opt value` pairs only;
//!   Python argparse additionally accepts `--opt=value` and unique-prefix
//!   abbreviations. Usage errors still exit 2.
//! - ADDENDUM (user directive 2026-12-15): in text mode the report appends a
//!   queue-confirmed section (`Подтверждено (FUNCTION_QUEUE.md): DONE=… /
//!   NOT_STARTED=…`) read from `<rewritten>/../agent-docs/FUNCTION_QUEUE.md`.
//!   It surfaces the audit's confirmed done count (the site's "done" number)
//!   beside the name-based heuristic, because the raw Rust-name count
//!   (`Количество функций в Rust`) includes glue code and is NOT the
//!   ported-function total (the `src/tools/` infrastructure part is removed
//!   by the FIX below). Purely additive: every
//!   existing line/number is unchanged (baselines preserved); `--json` stays
//!   pure; an absent/unreadable queue or zero status rows => section skipped.
//!   Deviation from the Python port recorded (Python is not run by the gates).
//! - FIX (user decision 2026-12-15): the RUST-side walk prunes directories
//!   named `tools` — rewriting infrastructure, not ports of the original JS;
//!   they counted ~106 unique names into the headline (781 with them). The
//!   original `src/tools` (JS side) is still scanned; `total_orig` (2655)
//!   untouched. Deviation from the Python walk (which scans everything);
//!   Python is not run by the gates. The audit references this extraction
//!   for its `Rust=N` header number and regenerates consistently (its own
//!   inventory still lists tools rows; the superset assertion holds).

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::OnceLock;

use regex::Regex;

use super::{
    canonical_name, decode_utf8_ignore, list_dir_level, print_out, py_splitlines, ToolError,
    ToolResult,
};

/// Default original tree (relative to cwd, like the Python tool).
pub const ORIGINAL_SRC: &str = "src";
/// Default rewritten tree (relative to cwd, like the Python tool).
pub const REWRITTEN_SRC: &str = "rewritten-rust/src";
/// Text-mode header (printed first, before extraction can print `Ошибка:`).
pub const HEADER: &str = "--- Анализ прогресса переписывания ---";

/// JS function-definition patterns (four alternatives, first non-empty
/// capture group wins). FIX (approved — goal §5: fix script bugs, improve
/// scripts): the fourth alternative captures brace-bodied higher-order-call
/// callbacks under the HOF method name — `.filter(item => {`,
/// `.forEach((a, b) => {`, `.filter(function (key) {`, optional `async`,
/// bare or parenthesized arrow params. The old three alternatives missed
/// callbacks whose parameter area contains a nested call closing the paren
/// before any `{` (ZenLiveFoldersManager `filter` :501 — `makeCompositeId`
/// did; alt 3 needed `{` right after the first `)`), and mis-scoped arrow
/// callbacks whose body opens with an if-block (Rss `filter` :68 — size 3
/// artifact). Alt 3 is kept unchanged on purpose: its method-call artifacts
/// (addEventListener etc.) capture real handler bodies under the method
/// name. Deviation from the Python `JS_FUNC_RE` port (FIX approved — goal
/// §5): the arrow alternative also accepts a bare single-identifier
/// parameter list, so parenthesis-less arrow consts (`const visitKey =
/// visit => ...`) match; the old pattern required `\(.*\)` and
/// systematically missed them (`visitKey`, `boostKey`, … — discovered via
/// the renderVisits dependency chain). Anonymous function expressions
/// (`const name = function() {}`) remain missed, and the name charset
/// stays `[a-zA-Z0-9_]+` (no `$`); both recorded, not fixed. The alt-4 fix
/// is lockstep in both languages; Python keeps alt 2 in its old form
/// (Python is not run by the gates; deviation recorded).
pub const JS_FUNC_RE: &str = r"(?:(?:async\s+)?function\s*\*?\s+([a-zA-Z0-9_]+)|(?:const|let|var)\s+([a-zA-Z0-9_]+)\s*=\s*(?:async\s*)?(?:\(.*\)|[a-zA-Z0-9_]+)\s*=>|\b(?:async\s+)?([a-zA-Z0-9_]+)\s*\([^)]*\)\s*\{|\.\s*(filter|map|forEach|some|every|find|findIndex|findLast|findLastIndex|reduce|reduceRight|flatMap|sort)\s*\(\s*(?:(?:async\s+)?function\s*[a-zA-Z0-9_]*\s*\([^()]*\)|(?:async\s+)?\([^()]*\)\s*=>|(?:async\s+)?[a-zA-Z0-9_$]+\s*=>)\s*\{)";
/// Rust function pattern. Deviation from the Python `RS_FUNC_RE` port
/// (FIX approved — goal §5: fix script bugs, improve scripts): a generic
/// parameter list `(?:<[^;{()]*>)?` is accepted between the name and the
/// opening paren, so `fn name<T>(` and `fn name<'a>(` now match (the
/// `check_duplicates::FN_RE` precedent — same shape, already used there).
/// Nested generics are handled by greedy backtracking up to the first `>`;
/// a `;`, `{` or `(` inside the parameter list still defeats the match
/// (recorded). The Python original under `src/`-adjacent tooling keeps the
/// old generic-blind pattern (not run by the gates; deviation recorded).
pub const RS_FUNC_RE: &str = r#"\b(?:pub(?:\([^)]*\))?\s+)?(?:async\s+|const\s+|unsafe\s+|extern\s+"[^"]*"\s+)*fn\s+([a-zA-Z0-9_]+)\s*(?:<[^;{()]*>)?\s*\("#;
/// Attribute strip used by the Rust branch. FIX (B195, 2026-12-18): the
/// old pattern `"#[^\\n]*\\n"` matched ANY mid-line `#` (doc comments
/// mention `#browserWindows`, `` `#` `` etc. constantly): it ate the rest
/// of the line INCLUDING the newline, so the leftover `/// ` fragment
/// JOINED with the following line — when that was an attribute (`#[must_use]`,
/// itself stripped) the join swallowed the `pub fn name(` signature into a
/// `///`-prefixed line that the comment filter then dropped: real functions
/// went invisible in the headline (proven on B195: `new_tab_sync_id`
/// zen_window_sync.rs:206 hidden; repo-wide quantification 1038 → 1046,
/// 8 functions revealed, 0 lost). The new pattern is the LINE-ANCHORED
/// attribute form already proven in `audit_functions::ATTR_STRIP_RE`
/// (`(?m)^\s*#\[[^\n]*$` — whole-line `#[...]` only); mid-line `#` in
/// comments/strings is left for the per-line `is_comment` filter, which
/// cannot join lines. Regression: tools_compare_progress_tests
/// `unit_attr_strip_mid_line_hash_does_not_hide_functions`.
const ATTR_STRIP_RE: &str = r"(?m)^\s*#\[[^\n]*$";

/// Directories pruned on both sides (verbatim EXCLUDE tuple).
const WALK_EXCLUDE: [&str; 11] = [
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

/// Names that look like functions but are standard methods (verbatim; 7
/// entries — `finally` is in BOTH this set and `JS_RESERVED` in the Python
/// source, exactly as here).
pub const JS_STANDARD: [&str; 7] = [
    "toString",
    "valueOf",
    "hasOwnProperty",
    "__proto__",
    "then",
    "catch",
    "finally",
];
/// Reserved words that can look like calls (verbatim; 27 entries).
pub const JS_RESERVED: [&str; 27] = [
    "if",
    "for",
    "while",
    "switch",
    "catch",
    "with",
    "do",
    "else",
    "return",
    "throw",
    "function",
    "async",
    "await",
    "class",
    "constructor",
    "super",
    "new",
    "typeof",
    "instanceof",
    "in",
    "of",
    "try",
    "finally",
    "yield",
    "delete",
    "void",
    "case",
];

struct CpRegexes {
    js_func: Regex,
    rs_func: Regex,
    attr_strip: Regex,
}

fn regexes() -> ToolResult<&'static CpRegexes> {
    static CACHE: OnceLock<Result<CpRegexes, String>> = OnceLock::new();
    let built = CACHE.get_or_init(|| {
        let js_func = Regex::new(JS_FUNC_RE).map_err(|e| e.to_string())?;
        let rs_func = Regex::new(RS_FUNC_RE).map_err(|e| e.to_string())?;
        let attr_strip = Regex::new(ATTR_STRIP_RE).map_err(|e| e.to_string())?;
        Ok(CpRegexes {
            js_func,
            rs_func,
            attr_strip,
        })
    });
    built.as_ref().map_err(|m| ToolError::Regex(m.clone()))
}

/// Shared accessor for the JS function pattern (the audit port imports the
/// same single source of truth, like Python's `cp.JS_FUNC_RE`).
pub fn js_func_regex() -> ToolResult<&'static Regex> {
    Ok(&regexes()?.js_func)
}

/// Shared accessor for the Rust function pattern (Python's `cp.RS_FUNC_RE`).
pub fn rs_func_regex() -> ToolResult<&'static Regex> {
    Ok(&regexes()?.rs_func)
}

/// Single-pass JS comment/string tokenizer; preserves line counts.
///
/// Verbatim port of `clean_js_text`: block comments are consumed in one pass
/// (fixing the license-header swallow), strings incl. template literals shield
/// `//` and `/*` inside themselves, `\` escapes copy the next char verbatim.
pub fn clean_js_text(raw: &str) -> String {
    let chars: Vec<char> = raw.chars().collect();
    let n = chars.len();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0usize;
    let mut in_block = false;
    let mut in_line = false;
    let mut quote: Option<char> = None;
    while i < n {
        let c = chars[i];
        if in_line {
            if c == '\n' {
                out.push('\n');
                in_line = false;
            }
            i += 1;
            continue;
        }
        if in_block {
            if c == '*' && i + 1 < n && chars[i + 1] == '/' {
                in_block = false;
                i += 2;
                continue;
            }
            if c == '\n' {
                out.push('\n');
            }
            i += 1;
            continue;
        }
        if let Some(q) = quote {
            out.push(c);
            if c == '\\' && i + 1 < n {
                out.push(chars[i + 1]);
                i += 2;
                continue;
            }
            if c == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        if c == '/' && i + 1 < n && chars[i + 1] == '/' {
            in_line = true;
            i += 2;
            continue;
        }
        if c == '/' && i + 1 < n && chars[i + 1] == '*' {
            in_block = true;
            i += 2;
            continue;
        }
        if c == '"' || c == '\'' || c == '`' {
            quote = Some(c);
            out.push(c);
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

/// Comment-line test used by the Rust branch (WITH the `#` marker).
pub fn is_comment(line: &str) -> bool {
    let t = line.trim();
    t.starts_with('#')
        || t.starts_with("//")
        || t.starts_with("/*")
        || t.starts_with("*/")
        || t.starts_with("---")
        || t.starts_with("===")
        || t.starts_with(">>>")
}

/// Comment-line test used by the JS branch (NO `#` marker: JS lines starting
/// with `#` are private class members, i.e. code).
pub fn is_js_comment(line: &str) -> bool {
    let t = line.trim();
    t.starts_with("//")
        || t.starts_with("/*")
        || t.starts_with("*/")
        || t.starts_with("---")
        || t.starts_with("===")
        || t.starts_with(">>>")
}

fn is_standard(name: &str) -> bool {
    JS_STANDARD.contains(&name)
}

fn is_reserved(name: &str) -> bool {
    JS_RESERVED.contains(&name)
}

/// Extract function names from one JS file content (port of the JS branch of
/// `get_functions`' per-file body).
fn extract_js_names_from_content(content: &str) -> ToolResult<Vec<String>> {
    let rx = regexes()?;
    let cleaned = clean_js_text(content);
    let filtered: Vec<&str> = py_splitlines(&cleaned)
        .into_iter()
        .filter(|line| !is_js_comment(line))
        .collect();
    let filtered = filtered.join("\n");
    let mut names = Vec::new();
    for caps in rx.js_func.captures_iter(&filtered) {
        // First non-empty group wins (Python `next((g for g in m if g), None)`).
        let name = (1..=4)
            .filter_map(|g| caps.get(g).map(|m| m.as_str()))
            .find(|g| !g.is_empty());
        if let Some(name) = name {
            if name.chars().count() > 2 && !is_standard(name) && !is_reserved(name) {
                names.push(name.to_string());
            }
        }
    }
    Ok(names)
}

/// Extract function names from one Rust file content (Rust branch: attribute
/// strip with the known newline hazard, then the `#`-marker comment filter).
fn extract_rs_names_from_content(content: &str) -> ToolResult<Vec<String>> {
    let rx = regexes()?;
    let stripped = rx.attr_strip.replace_all(content, "");
    let filtered: Vec<&str> = py_splitlines(&stripped)
        .into_iter()
        .filter(|line| !is_comment(line))
        .collect();
    let filtered = filtered.join("\n");
    let mut names = Vec::new();
    for caps in rx.rs_func.captures_iter(&filtered) {
        if let Some(m) = caps.get(1) {
            names.push(m.as_str().to_string());
        }
    }
    Ok(names)
}

fn file_matches(name: &str, is_rust: bool, path_with_forward_slashes: &str) -> bool {
    if is_rust {
        name.ends_with(".rs")
            && !name.ends_with("_tests.rs")
            && name != "tests.rs"
            && !name.starts_with("test_")
    } else {
        (name.ends_with(".js") || name.ends_with(".mjs") || name.ends_with(".ts"))
            && !name.ends_with(".test.js")
            && !name.ends_with(".test.ts")
            && !path_with_forward_slashes.contains("/tests/")
    }
}

/// Walk `root` and collect function names (port of `get_functions`).
///
/// Per-file read errors are skipped (Python `except Exception: pass`); a
/// missing root prints the Python error line and yields an empty set.
/// Rust-side walks prune `tools` directories (user decision 2026-12-15 —
/// see the FIX note in the header).
pub fn get_functions(root_arg: &str, is_rust: bool) -> ToolResult<HashSet<String>> {
    let root = PathBuf::from(root_arg);
    let mut functions: HashSet<String> = HashSet::new();
    if !root.exists() {
        print_out(&format!("Ошибка: Путь {root_arg} не найден."));
        return Ok(functions);
    }
    let mut stack = vec![root];
    while let Some(dir) = stack.pop() {
        let (files, dirs) = match list_dir_level(&dir) {
            Ok(v) => v,
            // os.walk(onerror=None) swallows directory errors.
            Err(_) => continue,
        };
        for sub in dirs {
            let name = sub
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            if WALK_EXCLUDE.contains(&name.as_str()) {
                continue;
            }
            // FIX (user decision 2026-12-15): the RUST side prunes every
            // directory named `tools` — rewriting infrastructure (compare
            // progress, audit, check-network, pipeline), not ports of the
            // original JS; those names inflated the "functions in Rust"
            // headline (~106 unique of 781). Rust-side only: the original
            // `src/tools` (JS side) stays scanned and `total_orig` (2655)
            // untouched. Deviation from the Python walk in the header.
            if is_rust && name == "tools" {
                continue;
            }
            stack.push(sub);
        }
        for path in files {
            let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else {
                continue;
            };
            let path_slashes = path.to_string_lossy().replace('\\', "/");
            if !file_matches(&name, is_rust, &path_slashes) {
                continue;
            }
            let bytes = match std::fs::read(&path) {
                Ok(b) => b,
                Err(_) => continue, // per-file skip, like Python
            };
            let content = decode_utf8_ignore(&bytes);
            let names = if is_rust {
                extract_rs_names_from_content(&content)
            } else {
                extract_js_names_from_content(&content)
            };
            if let Ok(names) = names {
                functions.extend(names);
            }
        }
    }
    Ok(functions)
}

/// Which progress branch the report takes (Python if/elif/else).
#[derive(Debug, PartialEq, Eq)]
pub enum Branch {
    /// `total_rew == 0 && total_orig > 0` — no Rust functions found.
    Warning,
    /// `progress == 100` — every original name present.
    Congrats,
    /// Otherwise — remaining count line.
    Remaining,
}

/// Everything the report needs, computed once (shared by text and JSON modes).
#[derive(Debug)]
pub struct CompareReport {
    pub total_orig: usize,
    pub total_rew: usize,
    pub progress: f64,
    pub progress_names: f64,
    pub common: usize,
    pub common_canon: usize,
    pub remaining: usize,
    pub missing_count: usize,
    pub missing_sorted: Vec<String>,
    pub branch: Branch,
}

/// Compute report fields from the two extracted name sets.
pub fn build_report(
    original: &HashSet<String>,
    rewritten: &HashSet<String>,
) -> ToolResult<CompareReport> {
    let total_orig = original.len();
    let total_rew = rewritten.len();
    let progress = if total_orig > 0 {
        total_rew as f64 / total_orig as f64 * 100.0
    } else {
        0.0
    };

    let common: HashSet<&String> = original.intersection(rewritten).collect();

    let mut original_canon: HashSet<String> = HashSet::with_capacity(total_orig);
    for name in original {
        original_canon.insert(canonical_name(name)?);
    }
    let mut rewritten_canon: HashSet<String> = HashSet::with_capacity(total_rew);
    for name in rewritten {
        rewritten_canon.insert(canonical_name(name)?);
    }
    let common_canon: HashSet<&String> = original_canon.intersection(&rewritten_canon).collect();

    // Python denominator guard: `len(original_canon) or 1`.
    let denom = if original_canon.is_empty() {
        1.0
    } else {
        original_canon.len() as f64
    };
    let progress_names = if total_orig > 0 {
        common_canon.len() as f64 / denom * 100.0
    } else {
        0.0
    };

    let remaining = original_canon.len().saturating_sub(common_canon.len());
    let missing: Vec<String> = original_canon
        .difference(&rewritten_canon)
        .cloned()
        .collect();
    let missing_count = missing.len();
    let mut missing_sorted = missing;
    missing_sorted.sort();

    let branch = if total_rew == 0 && total_orig > 0 {
        Branch::Warning
    } else if progress == 100.0 {
        Branch::Congrats
    } else {
        Branch::Remaining
    };

    Ok(CompareReport {
        total_orig,
        total_rew,
        progress,
        progress_names,
        common: common.len(),
        common_canon: common_canon.len(),
        remaining,
        missing_count,
        missing_sorted,
        branch,
    })
}

/// Render the report body (exact Python line layout, alignment preserved;
/// the header is printed separately by `run_compare_progress` so that a
/// missing-path `Ошибка:` line keeps its Python position between header and
/// body).
pub fn render_text_report(report: &CompareReport, top: usize) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "Общее количество функций в оригинале: {}\n",
        report.total_orig
    ));
    out.push_str(&format!(
        "Количество функций в Rust:           {}\n",
        report.total_rew
    ));
    out.push_str(&format!(
        "Прогресс:                            {:.2}%\n",
        report.progress
    ));
    out.push_str(&"-".repeat(40));
    out.push('\n');
    out.push_str(&format!(
        "Прогресс по совпадению имён:          {:.2}%\n",
        report.progress_names
    ));
    out.push_str(&format!(
        "Прямых совпадений имен:              {}\n",
        report.common
    ));
    out.push_str(&format!(
        "Совпадений (нормализация имён):     {}\n",
        report.common_canon
    ));
    match report.branch {
        Branch::Warning => out
            .push_str("\nВНИМАНИЕ: В Rust-проекте не найдено ни одной функции. Проверьте пути.\n"),
        Branch::Congrats => {
            out.push_str("\nПОЗДРАВАЮ! Все функции из оригинала (по именам) найдены в Rust.\n")
        }
        Branch::Remaining => out.push_str(&format!(
            "\nОсталось переписать: {} функций.\n",
            report.remaining
        )),
    }
    out.push_str(&format!(
        "Не совпавших имен:                 {}\n",
        report.missing_count
    ));
    let pct = if report.total_orig > 0 {
        report.common as f64 / report.total_orig as f64 * 100.0
    } else {
        0.0
    };
    out.push_str(&format!(
        "\nСоотношение совпадений: {} / {} ({:.2}%)\n",
        report.common, report.total_orig, pct
    ));
    if top > 0 {
        for name in report.missing_sorted.iter().take(top) {
            out.push_str(&format!("  missing: {name}\n"));
        }
    }
    out
}

/// Render the JSON object (FIX: this is now the ONLY output in `--json` mode).
///
/// Key order matches the Python dict; `indent=2`, non-ASCII kept as-is
/// (`ensure_ascii=False`). `progress`/`progress_names` are JSON ints (`0`,
/// not `0.0`) exactly when `total_orig == 0`, mirroring Python's `else 0`.
pub fn render_json(report: &CompareReport, top: usize) -> String {
    let missing_sample: Vec<String> = if top > 0 {
        report.missing_sorted.iter().take(top).cloned().collect()
    } else {
        Vec::new()
    };
    let sample_json = if missing_sample.is_empty() {
        "[]".to_string()
    } else {
        // Python indent=2 nests list items two levels deep (4 spaces) and
        // aligns the closing bracket with the key (2 spaces).
        let items: Vec<String> = missing_sample
            .iter()
            .map(|s| format!("    \"{}\"", json_escape(s)))
            .collect();
        format!("[\n{}\n  ]", items.join(",\n"))
    };
    let progress_val = if report.total_orig > 0 {
        py_float(report.progress)
    } else {
        "0".to_string()
    };
    let progress_names_val = if report.total_orig > 0 {
        py_float(report.progress_names)
    } else {
        "0".to_string()
    };
    format!(
        "{{\n  \"original\": {},\n  \"rewritten\": {},\n  \"common\": {},\n  \"common_canon\": {},\n  \"remaining\": {},\n  \"progress\": {},\n  \"progress_names\": {},\n  \"missing_sample\": {}\n}}",
        report.total_orig,
        report.total_rew,
        report.common,
        report.common_canon,
        report.remaining,
        progress_val,
        progress_names_val,
        sample_json,
    )
}

/// Python `float.__repr__` shortest-round-trip rendering for JSON values in
/// the report's value range (progress percentages: plain decimals).
fn py_float(value: f64) -> String {
    if value == value.trunc() && value.abs() < 1e15 {
        format!("{value:.1}")
    } else {
        // Shortest round-trip: Rust's `{}` for f64 is shortest-round-trip.
        format!("{value}")
    }
}

/// JSON string escaping (ensure_ascii=False: keep non-ASCII, escape control
/// chars, quote, backslash).
fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Parse `compare-progress` arguments (Python argparse surface, `--opt value`
/// form; usage errors exit 2).
pub fn parse_args(argv: &[String]) -> ToolResult<(String, String, usize, bool)> {
    let mut original = ORIGINAL_SRC.to_string();
    let mut rewritten = REWRITTEN_SRC.to_string();
    let mut top: usize = 0;
    let mut as_json = false;
    let mut i = 0usize;
    while i < argv.len() {
        let arg = argv[i].as_str();
        match arg {
            "--original" | "--rewritten" | "--top" => {
                let value = argv.get(i + 1).cloned().ok_or_else(|| {
                    ToolError::Usage(format!("option {arg} requires a value"))
                })?;
                match arg {
                    "--original" => original = value,
                    "--rewritten" => rewritten = value,
                    _ => {
                        top = value.parse::<usize>().map_err(|_| {
                            ToolError::Usage(format!("--top: invalid integer '{value}'"))
                        })?;
                    }
                }
                i += 1;
            }
            "--json" => as_json = true,
            other => {
                return Err(ToolError::Usage(format!(
                    "unrecognized argument '{other}' (compare-progress accepts --original/--rewritten/--top/--json)"
                )))
            }
        }
        i += 1;
    }
    Ok((original, rewritten, top, as_json))
}

/// RETRO addendum (user directive 2026-12-15): read the audit queue and count
/// the confirmed statuses. The queue lives at `<rewritten>/../agent-docs/
/// FUNCTION_QUEUE.md` (the `--rewritten` tree's parent holds `agent-docs/`).
/// A table row is `| id | name | status | …`, so the status is the 4th
/// `|`-separated field (index 3 after the leading empty). Returns `None` when
/// the queue is absent/unreadable or carries no status rows, so the text
/// report simply skips the section. Purely additive — the name-based numbers
/// are untouched.
pub fn queue_confirmed_counts(rewritten_arg: &str) -> Option<(usize, usize)> {
    let rewritten = PathBuf::from(rewritten_arg);
    let parent = rewritten.parent()?;
    let queue_path = parent.join("agent-docs").join("FUNCTION_QUEUE.md");
    let content = std::fs::read_to_string(&queue_path).ok()?;
    let mut done = 0usize;
    let mut not_started = 0usize;
    for line in content.lines() {
        if !line.trim_start().starts_with('|') {
            continue;
        }
        let parts: Vec<&str> = line.split('|').map(str::trim).collect();
        if parts.len() < 4 {
            continue;
        }
        match parts[3] {
            "DONE" => done += 1,
            "NOT_STARTED" => not_started += 1,
            _ => {}
        }
    }
    if done == 0 && not_started == 0 {
        return None;
    }
    Some((done, not_started))
}

/// Run the compare-progress gate. Exit 0 on success, 1 on I/O failure.
///
/// Print order mirrors Python: header first (text mode only), then extraction
/// (which may print `Ошибка: Путь ... не найден.`), then the report.
pub fn run_compare_progress(argv: &[String]) -> ToolResult<u8> {
    let (original_arg, rewritten_arg, top, as_json) = parse_args(argv)?;
    if !as_json {
        print_out(HEADER);
    }
    let original = get_functions(&original_arg, false)?;
    let rewritten = get_functions(&rewritten_arg, true)?;
    let report = build_report(&original, &rewritten)?;
    if as_json {
        // FIX: clean JSON-only output (previously the text report leaked in).
        print_out(&render_json(&report, top));
    } else {
        print_out(&render_text_report(&report, top));
        // RETRO addendum (user directive 2026-12-15): surface the queue-
        // confirmed done count beside the name-based heuristic. Additive;
        // skipped when the queue is absent/unreadable or carries no rows.
        if let Some((done, not_started)) = queue_confirmed_counts(&rewritten_arg) {
            let total = done + not_started;
            print_out(&format!(
                "{}\nПодтверждено (FUNCTION_QUEUE.md): DONE={} / NOT_STARTED={} (всего строк: {})\n",
                "-".repeat(40),
                done,
                not_started,
                total
            ));
        }
    }
    Ok(0)
}
