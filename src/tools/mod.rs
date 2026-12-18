// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
//! Shared foundations for the verification tooling, ported from the Python
//! gate scripts: `compare_progress.py` (repo root), `scripts/check_duplicates.py`
//! and `scripts/audit_functions.py` (under `rewritten-rust/`).
//!
//! This module keeps the pieces the three tools share: the two distinct
//! canonical-name normalizers (they are NOT the same function — see
//! [`canonical_name`] vs [`canonical`]), Python-compatible text decoding
//! (`errors='ignore'` and `utf-8-sig` + `errors='replace'`), Python
//! `str.splitlines()` semantics, the `difflib.SequenceMatcher(None, a, b).ratio()`
//! equivalent, project-root discovery, and the CLI dispatcher.
//!
//! Behavior contract: every ported tool preserves its Python CLI surface,
//! stdout/stderr layout, `[DUP]`/`[SIMILAR]`/`[NOOP]` tags, status vocabulary
//! (`DONE`/`NOT_STARTED`/`IN PROGRESS`), exit codes (0 success, 1 duplicates /
//! assertion failure, 2 self-test or usage failure), and `Total duplicates: N`.
//! `DONE` remains a canonical-name match, never an equivalence proof.

pub mod audit_functions;
pub mod check_duplicates;
pub mod check_network;
pub mod compare_progress;
pub mod pipeline;

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use regex::Regex;

/// Failure mode of a tool run. Carried to exit codes by the dispatcher;
/// nothing in the tooling panics by design.
#[derive(Debug)]
pub enum ToolError {
    /// Filesystem read/write failure.
    Io(std::io::Error),
    /// A ported regex pattern failed to compile (static constants; unreachable
    /// in practice, modeled anyway so no code path can give up silently).
    Regex(String),
    /// Consistency assertion failed (mirrors the Python `assert` in
    /// `audit_functions.main`; exit code 1, like an uncaught Python assert).
    Assert(String),
    /// JSON serialization failure.
    Json(String),
    /// Command-line usage error (exit code 2).
    Usage(String),
}

impl fmt::Display for ToolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ToolError::Io(e) => write!(f, "io error: {e}"),
            ToolError::Regex(p) => write!(f, "regex compile failed: {p}"),
            ToolError::Assert(m) => write!(f, "assertion failed: {m}"),
            ToolError::Json(m) => write!(f, "json error: {m}"),
            ToolError::Usage(m) => write!(f, "usage error: {m}"),
        }
    }
}

impl std::error::Error for ToolError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ToolError::Io(e) => Some(e),
            _ => None,
        }
    }
}

/// Result alias used across the tooling modules.
pub type ToolResult<T> = Result<T, ToolError>;

/// Compile a pattern once per process and hand out a shared reference.
///
/// `OnceLock` keeps the ported tools at Python-`re`-style compile caching
/// without any dependency; the `Option` models a compile failure so callers
/// propagate it with `?` instead of giving up.
pub(crate) fn cached_regex(
    cache: &'static OnceLock<Option<Regex>>,
    pattern: &'static str,
) -> ToolResult<&'static Regex> {
    let compiled = cache.get_or_init(|| Regex::new(pattern).ok());
    compiled
        .as_ref()
        .ok_or_else(|| ToolError::Regex(pattern.to_string()))
}

/// Python `str.splitlines()`: splits on `\n`, `\r`, `\r\n`, `\v` (0x0B),
/// `\f` (0x0C), `\x1c`-`\x1e`, `\x85` (NEL), `\u2028` (LS), `\u2029` (PS).
///
/// `"a\n".splitlines()` -> `["a"]` (no trailing empty piece);
/// `"".splitlines()` -> `[]`; `"\n\n"` -> `["", ""]`.
pub fn py_splitlines(s: &str) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    let mut start = 0usize;
    let mut after_cr = false;
    for (i, c) in s.char_indices() {
        if after_cr {
            after_cr = false;
            if c == '\n' {
                // The `\n` of a `\r\n` pair belongs to the same break.
                start = i + c.len_utf8();
                continue;
            }
        }
        let is_break = matches!(
            c,
            '\n' | '\r'
                | '\u{b}'
                | '\u{c}'
                | '\u{1c}'
                | '\u{1d}'
                | '\u{1e}'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        );
        if is_break {
            out.push(&s[start..i]);
            start = i + c.len_utf8();
            after_cr = c == '\r';
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

/// Decode like Python `open(..., encoding='utf-8', errors='ignore')`:
/// invalid byte sequences are dropped (not replaced).
pub fn decode_utf8_ignore(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        match std::str::from_utf8(&bytes[i..]) {
            Ok(s) => {
                out.push_str(s);
                break;
            }
            Err(e) => {
                let valid = e.valid_up_to();
                if valid > 0 {
                    // The valid prefix is guaranteed decodable.
                    if let Ok(prefix) = std::str::from_utf8(&bytes[i..i + valid]) {
                        out.push_str(prefix);
                    }
                }
                match e.error_len() {
                    // Malformed subsequence: skip exactly the invalid span.
                    Some(skip) => i += valid + skip,
                    // Unexpected end of data: Python drops the trailing bytes.
                    None => break,
                }
            }
        }
    }
    out
}

/// Decode like Python `open(..., encoding='utf-8-sig', errors='replace')`:
/// strip a leading BOM, then replace invalid sequences with U+FFFD.
pub fn decode_utf8_sig_replace(bytes: &[u8]) -> String {
    let body = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    String::from_utf8_lossy(body).into_owned()
}

static RE_LOWER_UPPER: OnceLock<Option<Regex>> = OnceLock::new();
static RE_CAPS_PAIR: OnceLock<Option<Regex>> = OnceLock::new();
static RE_NON_ALNUM: OnceLock<Option<Regex>> = OnceLock::new();
static RE_NON_ALNUM_PLUS: OnceLock<Option<Regex>> = OnceLock::new();

/// Normalize a name the way `compare_progress.canonical_name` does:
/// camelCase boundary `_` insertion, every non-alphanumeric `_`, lowercase,
/// trim `_`. Used by the queue and audit (`DONE` = canonical-name match).
///
/// Note: this is NOT the same function as [`canonical`] (check_duplicates has
/// its own normalizer with an extra capitals rule and backtick/paren handling).
/// Both are preserved as-is; merging them would change behavior.
pub fn canonical_name(name: &str) -> ToolResult<String> {
    let re1 = cached_regex(&RE_LOWER_UPPER, r"([a-z0-9])([A-Z])")?;
    let re2 = cached_regex(&RE_NON_ALNUM, r"[^a-zA-Z0-9_]")?;
    let s = re1.replace_all(name, "${1}_${2}");
    let s = re2.replace_all(&s, "_");
    Ok(s.to_lowercase().trim_matches('_').to_string())
}

/// Normalize a name the way `check_duplicates.canonical` does: strip
/// whitespace/backticks, cut at `(`, drop remaining backticks, insert `_` at
/// camelCase AND consecutive-capitals boundaries, non-alphanumeric runs `_`
/// (collapsed), lowercase, trim `_`.
pub fn canonical(name: &str) -> ToolResult<String> {
    let trimmed = python_trim(python_trim(name).trim_matches('`'));
    let head = trimmed.split('(').next().unwrap_or("");
    let head_no_ticks = head.replace('`', "");
    let s = python_trim(&head_no_ticks);
    let re1 = cached_regex(&RE_LOWER_UPPER, r"([a-z0-9])([A-Z])")?;
    let re2 = cached_regex(&RE_CAPS_PAIR, r"([A-Z]+)([A-Z][a-z])")?;
    let re3 = cached_regex(&RE_NON_ALNUM_PLUS, r"[^a-zA-Z0-9_]+")?;
    let s = re1.replace_all(s, "${1}_${2}");
    let s = re2.replace_all(&s, "${1}_${2}");
    let s = re3.replace_all(&s, "_");
    Ok(s.to_lowercase().trim_matches('_').to_string())
}

/// Python `str.strip()` equivalent (Unicode whitespace both sides).
fn python_trim(s: &str) -> &str {
    s.trim()
}

/// `difflib.SequenceMatcher(None, a, b).ratio()` equivalent:
/// `2 * M / (len(a) + len(b))`, where `M` is the total size of the matching
/// blocks found by the queue-based longest-matching-block recursion. Empty
/// vs empty yields 1.0 (Python's zero-division guard).
///
/// The autojunk heuristic is ported too: for `len(b) >= 200` characters that
/// occur more than `len(b) // 100` times in `b` are excluded from match
/// extension. For the canonical names used here (< 200 chars) it is inert;
/// the heuristic is kept for fidelity on pathological inputs.
pub fn seq_ratio(a: &str, b: &str) -> f64 {
    seq_ratio_core(a, b, true)
}

/// `difflib.SequenceMatcher(None, a, b, autojunk=False).ratio()` equivalent:
/// identical to [`seq_ratio`] minus the autojunk heuristic. Body similarity
/// (the audit_functions confirmation cascade) compares long token-normalized
/// strings, where autojunk (>= 200 chars, frequent elements excluded) would
/// discard the whitespace-heavy token soup and collapse genuine matches —
/// observed during the B060+ confirmation pilot (true ports scoring ~0.01 on
/// long bodies). [`seq_ratio`] keeps autojunk for name-level difflib
/// fidelity; `check_duplicates` compares short canonical names, where the
/// heuristic is inert either way.
pub fn seq_ratio_nojunk(a: &str, b: &str) -> f64 {
    seq_ratio_core(a, b, false)
}

fn seq_ratio_core(a: &str, b: &str, autojunk: bool) -> f64 {
    let ac: Vec<char> = a.chars().collect();
    let bc: Vec<char> = b.chars().collect();
    if ac.is_empty() && bc.is_empty() {
        return 1.0;
    }
    let mut b2j: std::collections::HashMap<char, Vec<usize>> = std::collections::HashMap::new();
    for (i, &c) in bc.iter().enumerate() {
        b2j.entry(c).or_default().push(i);
    }
    let mut bjunk: std::collections::HashSet<char> = std::collections::HashSet::new();
    if autojunk && bc.len() >= 200 {
        let threshold = bc.len() / 100;
        for (c, idxs) in &b2j {
            if idxs.len() > threshold {
                bjunk.insert(*c);
            }
        }
    }
    let matches = total_match_len(&ac, &bc, &b2j, &bjunk);
    let denom = (ac.len() + bc.len()) as f64;
    if denom == 0.0 {
        1.0
    } else {
        2.0 * matches as f64 / denom
    }
}

/// Queue-based recursion over `find_longest_match`, summing block sizes.
/// The adjacency-merge cleanup of CPython `get_matching_blocks` does not
/// change the sum, so it is not modeled.
fn total_match_len(
    a: &[char],
    b: &[char],
    b2j: &std::collections::HashMap<char, Vec<usize>>,
    bjunk: &std::collections::HashSet<char>,
) -> usize {
    let mut queue: Vec<(usize, usize, usize, usize)> = vec![(0, a.len(), 0, b.len())];
    let mut total = 0usize;
    while let Some((alo, ahi, blo, bhi)) = queue.pop() {
        let (besti, bestj, bestsize) = find_longest_match(a, b, b2j, bjunk, alo, ahi, blo, bhi);
        if bestsize > 0 {
            total += bestsize;
            if alo < besti && blo < bestj {
                queue.push((alo, besti, blo, bestj));
            }
            if besti + bestsize < ahi && bestj + bestsize < bhi {
                queue.push((besti + bestsize, ahi, bestj + bestsize, bhi));
            }
        }
    }
    total
}

/// CPython `SequenceMatcher.find_longest_match` (the DP + junk-aware
/// extension loops), with the same iteration order so tie-breaking matches.
// Faithful port of the CPython method: `a`, `b`, `b2j`, `bjunk` are the
// Python `self` attributes and the four bounds are the method arguments, so
// 8 arguments are intentional. The DP row index `i` intentionally indexes
// `a` AND feeds the `i + 1 - k` match-position arithmetic, so the range
// loop stays numeric (a value iterator would not carry `i` for the math).
#[allow(clippy::too_many_arguments)]
#[allow(clippy::needless_range_loop)]
fn find_longest_match(
    a: &[char],
    b: &[char],
    b2j: &std::collections::HashMap<char, Vec<usize>>,
    bjunk: &std::collections::HashSet<char>,
    alo: usize,
    ahi: usize,
    blo: usize,
    bhi: usize,
) -> (usize, usize, usize) {
    let mut besti = alo;
    let mut bestj = blo;
    let mut bestsize = 0usize;
    // Two-buffer emulation of CPython's fresh-per-row `j2len` dict, exact
    // down to the read semantics: row `i` reads `buf_a` (= the previous
    // row's map, zeros for keys it did not write) and writes `buf_b`
    // (guaranteed all-zero at row start); after the row the buffers swap
    // and the now-scratch buffer is zeroed exactly at the previous row's
    // keys (`zero_list`). Same iteration order (rows of `a`, then that
    // character's `b2j` positions ascending) and the same integer
    // arithmetic as the dict port, so results are bit-identical (pinned by
    // the `seq_ratio_tests` golden values); Vec indexing removes the per-row
    // HashMap allocation + insert/get churn that dominated multi-KB
    // token-string comparisons (user decision 2026-12-16: speed pass).
    let mut buf_a: Vec<usize> = vec![0; bhi];
    let mut buf_b: Vec<usize> = vec![0; bhi];
    let mut written: Vec<usize> = Vec::new();
    let mut zero_list: Vec<usize> = Vec::new();
    for i in alo..ahi {
        written.clear();
        if let Some(indices) = b2j.get(&a[i]) {
            for &j in indices {
                if j < blo {
                    continue;
                }
                if j >= bhi {
                    break;
                }
                // `j == 0` mirrors Python's `j2len.get(-1) -> None -> 0`.
                let prev = if j == 0 { 0 } else { buf_a[j - 1] };
                let k = prev + 1;
                buf_b[j] = k;
                written.push(j);
                if k > bestsize {
                    // Python `i - k + 1` is exact integer arithmetic. In Rust
                    // evaluate as `i + 1 - k` to avoid usize underflow: the
                    // match spans rows `i-k+1..=i` inside the scanned window,
                    // so `k <= i+1` and `k <= j+1` always hold (start >= alo/blo
                    // >= 0). Byte-identical result to Python's ordering.
                    besti = i + 1 - k;
                    bestj = j + 1 - k;
                    bestsize = k;
                }
            }
        }
        std::mem::swap(&mut buf_a, &mut buf_b);
        // `buf_b` now holds the previous row's map; zero exactly its keys
        // so the next row's scratch starts empty (fresh-dict semantics).
        for &j in &zero_list {
            buf_b[j] = 0;
        }
        std::mem::swap(&mut zero_list, &mut written);
    }
    // Extend backwards while characters agree and the b-side is not junk.
    while besti > alo
        && bestj > blo
        && !bjunk.contains(&b[bestj - 1])
        && a[besti - 1] == b[bestj - 1]
    {
        besti -= 1;
        bestj -= 1;
        bestsize += 1;
    }
    // Extend forwards.
    while besti + bestsize < ahi
        && bestj + bestsize < bhi
        && !bjunk.contains(&b[bestj + bestsize])
        && a[besti + bestsize] == b[bestj + bestsize]
    {
        bestsize += 1;
    }
    (besti, bestj, bestsize)
}

/// Locate the `rewritten-rust` directory from the executable location
/// (`<repo>/rewritten-rust/target/{debug,release}/<exe>`); the Python tools
/// resolved their root from the script location, so this mirrors that
/// cwd-independence. Falls back to `None` (callers decide).
pub fn find_rewritten_rust_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let mut dir = exe.parent()?;
    for _ in 0..8 {
        dir = dir.parent()?;
        if dir.join("Cargo.toml").is_file() && dir.join("agent-docs").is_dir() {
            return Some(dir.to_path_buf());
        }
    }
    None
}

/// Locate the repository root (parent of `rewritten-rust`).
pub fn find_repo_root() -> Option<PathBuf> {
    find_rewritten_rust_dir().and_then(|rr| rr.parent().map(|p| p.to_path_buf()))
}

/// Resolve the `rewritten-rust` root for a standalone tool run: discovery
/// first, then the current directory as fallback.
pub fn resolve_rewritten_rust_root() -> ToolResult<PathBuf> {
    if let Some(p) = find_rewritten_rust_dir() {
        return Ok(p);
    }
    let cwd = std::env::current_dir().map_err(ToolError::Io)?;
    if cwd.join("Cargo.toml").is_file() && cwd.join("agent-docs").is_dir() {
        return Ok(cwd);
    }
    Err(ToolError::Usage(
        "cannot locate rewritten-rust root; pass --root PATH".to_string(),
    ))
}

/// Resolve the repository root for `audit-functions`.
pub fn resolve_repo_root() -> ToolResult<PathBuf> {
    if let Some(p) = find_repo_root() {
        return Ok(p);
    }
    let cwd = std::env::current_dir().map_err(ToolError::Io)?;
    if cwd.join("rewritten-rust").is_dir() {
        return Ok(cwd);
    }
    Err(ToolError::Usage(
        "cannot locate repo root; run from the repo root or pass --root PATH".to_string(),
    ))
}

/// Print a line to stdout (Python `print`), tolerating a closed pipe.
pub fn print_out(line: &str) {
    let stdout = std::io::stdout();
    let mut handle = stdout.lock();
    write_line_tolerant(&mut handle, line);
}

/// Write `line` + `\n` to `w`, dropping any write error. `println!` PANICS on a
/// broken pipe (EPIPE — e.g. `prog | head` exits early), aborting with exit
/// 101; the `print_out` contract (and its doc comment) is to TOLERATE a closed
/// pipe, so the write error is deliberately ignored here. Regression pin:
/// `tools_fixes_tests::print_out_tolerates_closed_pipe`.
fn write_line_tolerant<W: std::io::Write>(w: &mut W, line: &str) {
    let _ = writeln!(w, "{line}");
}

/// Print a line to stderr (Python `print(..., file=sys.stderr)`).
pub fn print_err(line: &str) {
    eprintln!("{line}");
}

/// CLI dispatcher for the `rewritten-rust` binary.
///
/// Subcommands mirror the Python gates (plus `check-network`, the additive
/// network-posture gate with no Python counterpart):
/// - `check-duplicates [--self-test | --check-functions NAMES | --check-function NAME] [--root PATH] [ROOT]`
/// - `check-network [--self-test] [--root PATH] [ROOT]`
/// - `audit-functions [--root PATH]`
/// - `compare-progress [--original PATH] [--rewritten PATH] [--top N] [--json]`
/// - `verify-all [--root PATH]` — the unified single-pass pipeline.
pub fn cli_main() -> u8 {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match cli_main_with(argv) {
        Ok(code) => code,
        Err(e) => {
            print_err(&e.to_string());
            match e {
                ToolError::Usage(_) => 2,
                _ => 1,
            }
        }
    }
}

fn cli_main_with(argv: Vec<String>) -> ToolResult<u8> {
    let Some(cmd) = argv.first() else {
        return Err(ToolError::Usage(USAGE.to_string()));
    };
    let rest = &argv[1..];
    match cmd.as_str() {
        "check-duplicates" => check_duplicates::run_check_duplicates(rest),
        "check-network" => check_network::run_check_network(rest),
        "audit-functions" => audit_functions::run_audit_functions(rest),
        "compare-progress" => compare_progress::run_compare_progress(rest),
        "verify-all" => pipeline::run_pipeline(rest),
        "--help" | "-h" | "help" => {
            print_out(USAGE);
            Ok(0)
        }
        other => Err(ToolError::Usage(format!(
            "unknown subcommand `{other}`\n{USAGE}"
        ))),
    }
}

/// Usage text (stderr on usage errors, stdout on `help`).
pub const USAGE: &str = "\
rewritten-rust <subcommand> [options]
  check-duplicates [--self-test | --check-functions N1,N2,... | --check-function NAME] [--root PATH] [ROOT]
  check-network [--self-test] [--root PATH] [ROOT]
  audit-functions [--root PATH]
  compare-progress [--original PATH] [--rewritten PATH] [--top N] [--json]
  verify-all [--root PATH]   (unified pipeline: compare-progress, audit/queue regeneration, check-duplicates, check-network)
exit codes: 0 ok / 1 duplicates or assertion failure / 2 usage or self-test failure";

/// Read a file's bytes; used by every scan path.
pub fn read_file_bytes(path: &Path) -> ToolResult<Vec<u8>> {
    std::fs::read(path).map_err(ToolError::Io)
}

/// One directory level with `os.walk` semantics: returns `(files, dirs)`,
/// each sorted by full path (callers prune/descend deterministically).
///
/// Classification mirrors Python `os.walk(followlinks=False)`: a REAL directory
/// goes to `dirs`; everything else (regular files, plus symlinks that point at
/// files or are broken) goes to `files`. Symlinks are NEVER descended into:
/// `os.walk` lists a symlink-to-dir in `dirnames` but does not walk it, and no
/// consumer of this walker needs to, so a symlink-to-dir is dropped from BOTH
/// lists here. (Previously `metadata` followed the link and the walker
/// descended into it — diverging from Python and risking an infinite loop on a
/// symlink cycle.) `metadata` is consulted ONLY to classify a symlink's target,
/// never to descend.
pub fn list_dir_level(dir: &Path) -> ToolResult<(Vec<PathBuf>, Vec<PathBuf>)> {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut dirs: Vec<PathBuf> = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(ToolError::Io)? {
        let entry = entry.map_err(ToolError::Io)?;
        let path = entry.path();
        let file_type = entry.file_type().map_err(ToolError::Io)?;
        if file_type.is_symlink() {
            // Symlink: never descend. Classify the target via `metadata`
            // (follows the link) WITHOUT pushing it onto the walk stack.
            match std::fs::metadata(&path) {
                Ok(m) if m.is_dir() => continue, // symlink-to-dir: drop
                _ => files.push(path),           // symlink-to-file / broken: treat as file
            }
        } else if file_type.is_dir() {
            dirs.push(path);
        } else {
            files.push(path);
        }
    }
    dirs.sort();
    files.sort();
    Ok((files, dirs))
}

/// Python `repr`-style list rendering for the `cp_invisible=[...]` audit line.
pub fn py_list_repr(items: &[String]) -> String {
    if items.is_empty() {
        return "[]".to_string();
    }
    let quoted: Vec<String> = items.iter().map(|s| format!("'{s}'")).collect();
    format!("[{}]", quoted.join(", "))
}

#[cfg(test)]
mod seq_ratio_tests;
#[cfg(test)]
mod tools_fixes_tests;
