// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
#![forbid(unsafe_code)]
//! The `check-network` gate: enforces the "zero transmission by construction"
//! network posture recorded in `agent-docs/GOAL.md` §8 (decision 2026-12-15).
//!
//! The ported product never opens a socket or pulls an HTTP client: every
//! network dependency is a host seam (`impl Fn`/`FnMut` parameters the host
//! injects), and an unwrapped seam is no transmission. This gate is the hard,
//! machine-checked form of that rule. It scans two surfaces:
//!
//! 1. `src/**/*.rs` — direct network/transmission APIs that would bypass the
//!    seam layer: the `std::net` / `tokio::net` modules, HTTP-client crate
//!    paths (`reqwest::`, `hyper::`, ...), and the bare TCP/UDP socket types
//!    (`TcpStream`, `UdpSocket`, `TcpListener`). Comments and string literals
//!    are blanked first (the `strip_net_noise` pass), so documenting a seam in
//!    prose or naming a pattern in this file's own constants cannot trip it —
//!    only real code can.
//! 2. `Cargo.toml` — HTTP-client crate names in the dependency tables
//!    (`[dependencies]`, `[dev-dependencies]`, `[build-dependencies]`, both
//!    the `name = ...` and the `[dependencies.name]` sub-table forms). This is
//!    the primary "no HTTP client in dependencies" enforcement; the `src` scan
//!    is defence-in-depth for the always-available `std::net`/`tokio::net`.
//!
//! Scope limits (honest): `engine/` (Glean / crash-reporter / update-URL) is
//! OUT of mandate — its network decision is deferred to the engine rewrite
//! (GOAL §8), so it is NOT scanned. The original `src/` JS tree is likewise
//! not scanned (this is a gate on the Rust port). Only DIRECT dependencies in
//! `rewritten-rust/Cargo.toml` are checked (the tooling never shells out to
//! `cargo tree`, so the transitive graph stays `cargo deny`'s domain).
//!
//! Output contract (mirrors `check_duplicates`):
//! - stdout: one `[NET] {rel}:{line}: {kind}: {detail}` line per violation
//!   (`kind` is `api` or `dep`; `detail` lists the matched pattern names or the
//!   offending crate name);
//! - stderr: `Total network violations: {n}`;
//! - exit codes: 0 clean, 1 violations found, 2 usage/self-test failure.
//!
//! CLI: `check-network [--self-test] [--root PATH] [ROOT]`. `--root` points at
//! the `rewritten-rust` directory (the same root `check-duplicates` takes);
//! with no `--root` it is discovered by walk-up from the executable with a cwd
//! fallback. This gate is the LAST step of `verify-all` (see `pipeline`).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use regex::Regex;

use super::check_duplicates::resolve_path_arg;
use super::{
    list_dir_level, print_err, print_out, read_file_bytes, resolve_rewritten_rust_root, ToolError,
    ToolResult,
};

/// Comment/string noise pattern — a local copy of `check_duplicates`'
/// `RUST_NOISE_RE` (line comments, block comments, `"..."` string literals).
/// Duplicated deliberately rather than coupled across tool modules: the two
/// gates stay independently compilable, and the copy is small and stable. It
/// is NOT a duplicate-function hazard (`check_duplicates` flags repeated
/// `fn` names WITHIN one file only; this file's helpers have distinct names).
///
/// Written as an ESCAPED string, not a raw `r#"..."#`: this file is itself
/// scanned by the gate, and a raw string whose value contains unescaped `"`
/// (the `"(?:\\.|[^"\\])*"` arm) deranges the very stripper it defines — the
/// matcher swallows a following line's string literal. Escaping every inner
/// quote as `\"` lets `\\.` consume them, so this definition is blanked
/// cleanly and the gate never trips on its own patterns.
const NET_NOISE_RE: &str = "(?s)//[^\\n]*|/\\*.*?\\*/|\"(?:\\\\.|[^\"\\\\])*\"";

/// Direct network/transmission API patterns scanned in `src/**/*.rs` code
/// (after noise-blanking). Each entry is `(display-name, regex)`. The regexes
/// are anchored on word boundaries / `::` so prose and unrelated identifiers
/// cannot match; every pattern is verified to have ZERO hits on the current
/// tree (the gate passes clean by construction).
const NETWORK_API_PATTERNS: [(&str, &str); 12] = [
    ("std::net", r"\bstd::net\b"),
    ("tokio::net", r"\btokio::net\b"),
    ("reqwest", r"\breqwest::"),
    ("hyper", r"\bhyper::"),
    ("ureq", r"\bureq::"),
    ("surf", r"\bsurf::"),
    ("isahc", r"\bisahc::"),
    ("attohttpc", r"\battohttpc::"),
    ("curl", r"\bcurl(?::|_sys::)"),
    ("TcpStream", r"\bTcpStream\b"),
    ("UdpSocket", r"\bUdpSocket\b"),
    ("TcpListener", r"\bTcpListener\b"),
];

/// HTTP-client crate names denied in the `Cargo.toml` dependency tables.
/// Matched case-insensitively on the exact crate key (hyphen/underscore
/// variants of `curl-sys` are listed explicitly).
const HTTP_CLIENT_CRATES: [&str; 10] = [
    "reqwest",
    "hyper",
    "ureq",
    "surf",
    "isahc",
    "attohttpc",
    "curl",
    "curl-sys",
    "curl_sys",
    "httpc",
];

/// One violation: `kind` (`api` | `dep`), the matched `detail`, the root-
/// relative `rel` path, and the 1-based `line`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetHit {
    pub kind: &'static str,
    pub detail: String,
    pub rel: String,
    pub line: usize,
}

struct NetRegexes {
    api: Vec<(&'static str, Regex)>,
}

fn net_regexes() -> ToolResult<&'static NetRegexes> {
    static CACHE: OnceLock<Result<NetRegexes, String>> = OnceLock::new();
    let built = CACHE.get_or_init(|| {
        let mut api = Vec::with_capacity(NETWORK_API_PATTERNS.len());
        for (name, pat) in NETWORK_API_PATTERNS {
            api.push((name, Regex::new(pat).map_err(|e| e.to_string())?));
        }
        Ok(NetRegexes { api })
    });
    built.as_ref().map_err(|m| ToolError::Regex(m.clone()))
}

/// Blank out comments and string literals (every matched char becomes a space,
/// `\n` is preserved so line numbers stay exact). Local twin of
/// `check_duplicates::strip_rust_noise`; see the `NET_NOISE_RE` note.
fn strip_net_noise(content: &str) -> ToolResult<String> {
    let rx = Regex::new(NET_NOISE_RE).map_err(|e| ToolError::Regex(e.to_string()))?;
    let out = rx.replace_all(content, |caps: &regex::Captures| {
        caps[0]
            .chars()
            .map(|c| if c == '\n' { '\n' } else { ' ' })
            .collect::<String>()
    });
    Ok(out.into_owned())
}

/// Recursively collect every `*.rs` file under `dir` (directory read errors are
/// swallowed, matching `os.walk(onerror=None)`); the caller sorts for a
/// deterministic scan order.
fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let (files, dirs) = match list_dir_level(dir) {
        Ok(v) => v,
        Err(_) => return,
    };
    for f in &files {
        if f.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(f.clone());
        }
    }
    for d in &dirs {
        collect_rs_files(d, out);
    }
}

/// Scan `src/**/*.rs` for direct network/transmission APIs. Comments and
/// string literals are blanked first, so only real code can trip a pattern.
pub fn scan_src_api(root: &Path) -> ToolResult<Vec<NetHit>> {
    let src = root.join("src");
    if !src.is_dir() {
        return Ok(Vec::new());
    }
    let rx = net_regexes()?;
    let mut rs_files = Vec::new();
    collect_rs_files(&src, &mut rs_files);
    rs_files.sort();
    let mut hits = Vec::new();
    for f in &rs_files {
        let bytes = match read_file_bytes(f) {
            Ok(b) => b,
            Err(_) => continue,
        };
        let content = String::from_utf8_lossy(&bytes);
        let stripped = strip_net_noise(&content)?;
        let rel = f
            .strip_prefix(root)
            .unwrap_or(f)
            .to_string_lossy()
            .into_owned();
        for (i, line) in stripped.lines().enumerate() {
            let mut matched: Vec<&'static str> = Vec::new();
            for (name, pat) in &rx.api {
                if pat.is_match(line) {
                    matched.push(name);
                }
            }
            if !matched.is_empty() {
                hits.push(NetHit {
                    kind: "api",
                    detail: matched.join(", "),
                    rel: rel.clone(),
                    line: i + 1,
                });
            }
        }
    }
    Ok(hits)
}

/// Whether a Cargo.toml section header names a dependency table.
fn is_dep_section(sec: &str) -> bool {
    matches!(
        sec,
        "dependencies" | "dev-dependencies" | "build-dependencies"
    )
}

/// For a `[dependencies.NAME]` / `[dev-dependencies.NAME]` /
/// `[build-dependencies.NAME]` sub-table header, the crate `NAME`; else None.
fn dep_subtable_crate(sec: &str) -> Option<String> {
    for prefix in ["dependencies.", "dev-dependencies.", "build-dependencies."] {
        if let Some(rest) = sec.strip_prefix(prefix) {
            let name = rest.trim();
            if !name.is_empty() {
                return Some(name.trim_matches(|c| c == '"' || c == '\'').to_string());
            }
        }
    }
    None
}

/// The crate key of a `name = ...` line (text before the first `=`, trimmed and
/// de-quoted); None when the line has no `=`.
fn dep_key_name(line: &str) -> Option<String> {
    let (key, _) = line.split_once('=')?;
    let key = key.trim();
    if key.is_empty() {
        return None;
    }
    Some(key.trim_matches(|c| c == '"' || c == '\'').to_string())
}

/// Whether a crate name is a denied HTTP client (case-insensitive; the
/// `curl-sys`/`curl_sys` variants are matched as listed).
fn is_http_client_crate(name: &str) -> bool {
    let lower = name.to_lowercase();
    HTTP_CLIENT_CRATES.iter().any(|c| *c == lower)
}

/// Scan `Cargo.toml` dependency tables for denied HTTP-client crate names.
pub fn scan_cargo_toml(root: &Path) -> ToolResult<Vec<NetHit>> {
    let cargo_path = root.join("Cargo.toml");
    if !cargo_path.is_file() {
        return Ok(Vec::new());
    }
    let bytes = read_file_bytes(&cargo_path)?;
    let content = String::from_utf8_lossy(&bytes);
    let rel = "Cargo.toml".to_string();
    let mut hits = Vec::new();
    let mut in_dep_section = false;
    for (i, raw) in content.lines().enumerate() {
        let lineno = i + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[') {
            let inner = trimmed
                .trim_start_matches(['['])
                .trim_end_matches(']')
                .trim_end_matches(']')
                .trim();
            in_dep_section = is_dep_section(inner);
            if let Some(crate_name) = dep_subtable_crate(inner) {
                if is_http_client_crate(&crate_name) {
                    hits.push(NetHit {
                        kind: "dep",
                        detail: crate_name,
                        rel: rel.clone(),
                        line: lineno,
                    });
                }
            }
            continue;
        }
        if in_dep_section {
            if let Some(name) = dep_key_name(trimmed) {
                if is_http_client_crate(&name) {
                    hits.push(NetHit {
                        kind: "dep",
                        detail: name,
                        rel: rel.clone(),
                        line: lineno,
                    });
                }
            }
        }
    }
    Ok(hits)
}

/// Run both scans over `root` (the `rewritten-rust` directory) and return the
/// combined, deterministic hit list (src hits sorted by path/line, then Cargo
/// hits by line).
pub fn scan_network(root: &Path) -> ToolResult<Vec<NetHit>> {
    let mut hits = scan_src_api(root)?;
    hits.extend(scan_cargo_toml(root)?);
    Ok(hits)
}

/// Parse arguments: `--root PATH` is consumed anywhere; `--self-test` as the
/// only positional argument selects the self-test; otherwise a full scan with
/// an optional positional root.
pub fn parse_args(argv: &[String]) -> ToolResult<(Plan, Option<String>)> {
    let mut root_override: Option<String> = None;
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
            other => {
                positional.push(other.to_string());
                i += 1;
            }
        }
    }
    let plan = if positional == ["--self-test"] {
        Plan::SelfTest
    } else {
        Plan::Scan(positional.first().filter(|a| !a.starts_with('-')).cloned())
    };
    Ok((plan, root_override))
}

/// Gate plan.
#[derive(Debug, PartialEq, Eq)]
pub enum Plan {
    /// `--self-test`.
    SelfTest,
    /// Full scan; optional positional root (non `-`-prefixed only).
    Scan(Option<String>),
}

/// Removes the self-test temp tree on every exit path (Drop cannot fail).
struct NetTempGuard(PathBuf);

impl Drop for NetTempGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The self-test: build a throwaway project containing one violation per
/// surface (a `std::net`/`TcpStream`/`reqwest::` API hit in `src`, a denied
/// `reqwest` dependency in `Cargo.toml`) plus a clean `src` file, then assert
/// the scanner flags exactly the violations and leaves the clean file alone.
/// Fixtures carry no `fn` definitions, so nothing leaks into the audit/compare
/// function extraction. Returns 0 when every assertion holds, else 2.
fn self_test() -> ToolResult<u8> {
    let dir = std::env::temp_dir().join(format!("check-net-selftest-{}", uuid::Uuid::new_v4()));
    let _guard = NetTempGuard(dir.clone());
    let root = dir.join("rewritten-rust");
    let src = root.join("src");
    std::fs::create_dir_all(&src).map_err(ToolError::Io)?;

    // Violation fixture: three distinct API patterns on three lines.
    let violation = "use std::net::TcpStream;\n\
                     let _s = TcpStream::connect(\"127.0.0.1:80\");\n\
                     let _r = reqwest::get(\"http://example.com\");\n";
    // Clean fixture: no network API in code, and a comment/string mentioning
    // one (must NOT trip: noise-blanking removes them). No `fn` definition
    // either, so nothing leaks into the audit/compare function extraction.
    let clean = "// docs mention std::net::TcpStream and reqwest:: in prose\n\
                 /* and in a block comment */\n\
                 let _s = \"std::net::TcpStream\";\n\
                 let _x = 42;\n";
    std::fs::write(src.join("violation.rs"), violation).map_err(ToolError::Io)?;
    std::fs::write(src.join("clean.rs"), clean).map_err(ToolError::Io)?;

    let cargo = "[package]\n\
                 name = \"selftest\"\n\
                 version = \"0.1.0\"\n\
                 \n\
                 [dependencies]\n\
                 serde = \"1.0\"\n\
                 reqwest = \"1.0\"\n\
                 \n\
                 [dev-dependencies]\n\
                 # a commented-out denial must not count:\n\
                 # ureq = \"2.0\"\n";
    std::fs::write(root.join("Cargo.toml"), cargo).map_err(ToolError::Io)?;

    let hits = scan_network(&root)?;
    let api_hits: Vec<&NetHit> = hits.iter().filter(|h| h.kind == "api").collect();
    let dep_hits: Vec<&NetHit> = hits.iter().filter(|h| h.kind == "dep").collect();

    let mut ok = true;
    // 1. violation.rs must produce API hits for all three patterns.
    let viol_api: Vec<&NetHit> = api_hits
        .iter()
        .filter(|h| h.rel.ends_with("violation.rs"))
        .copied()
        .collect();
    if viol_api.is_empty() {
        ok = false;
        print_err("self-test: violation.rs produced no api hit");
    }
    let joined = viol_api
        .iter()
        .map(|h| h.detail.as_str())
        .collect::<Vec<_>>()
        .join("|");
    for needle in ["std::net", "TcpStream", "reqwest"] {
        if !joined.contains(needle) {
            ok = false;
            print_err(&format!(
                "self-test: api detail missing `{needle}` (got `{joined}`)"
            ));
        }
    }
    // 2. clean.rs must produce NO api hit (comment/string mentions blanked).
    if api_hits.iter().any(|h| h.rel.ends_with("clean.rs")) {
        ok = false;
        print_err("self-test: clean.rs produced a spurious api hit");
    }
    // 3. Cargo.toml must flag exactly `reqwest` (the live dependency); the
    //    commented-out `ureq` and the clean `serde` must not appear.
    let dep_detail: Vec<&str> = dep_hits.iter().map(|h| h.detail.as_str()).collect();
    if dep_detail != vec!["reqwest"] {
        ok = false;
        print_err(&format!(
            "self-test: dep hits expected [reqwest], got {dep_detail:?}"
        ));
    }
    Ok(if ok { 0 } else { 2 })
}

/// Run the check-network gate (dispatcher entry). Exit codes: 0 clean, 1
/// violations found, 2 self-test failure (usage errors exit 2 via the
/// dispatcher).
pub fn run_check_network(argv: &[String]) -> ToolResult<u8> {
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
        Plan::Scan(root_arg) => {
            let root = match root_override.as_deref().or(root_arg.as_deref()) {
                Some(r) => resolve_path_arg(r),
                None => resolve_rewritten_rust_root()?,
            };
            let hits = scan_network(&root)?;
            for h in &hits {
                print_out(&format!(
                    "[NET] {}:{}: {}: {}",
                    h.rel, h.line, h.kind, h.detail
                ));
            }
            print_err(&format!("Total network violations: {}", hits.len()));
            Ok(if hits.is_empty() { 0 } else { 1 })
        }
    }
}
