// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

//! Tests for `tools::check_network` — the zero-transmission posture gate.
//!
//! Covers the two scan surfaces (src API patterns, Cargo.toml dependency
//! names), the noise-blanking that keeps comments/strings (and the gate's own
//! pattern constants) from tripping it, the combined scan, the CLI argument
//! parsing, and the built-in self-test. Fixtures are built in temp directories
//! and removed afterwards; nothing under `src/` or `engine/` is touched.
//!
//! The forbidden-pattern fixtures are assembled from `concat!`/`format!`
//! fragments so no literal network API lands in THIS test source either.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rewritten_rust::tools::check_network::{
    parse_args, run_check_network, scan_cargo_toml, scan_network, scan_src_api, NetHit, Plan,
};
use rewritten_rust::tools::ToolResult;

/// Create a unique temp fixture root (with an empty `src/`) and return the
/// `rewritten-rust`-style root the scans expect. The caller removes it when
/// done. An atomic counter + clock keep parallel tests from clashing.
fn fixture_root(tag: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("rr_tools_checknet_{tag}_{nanos}_{n}"));
    assert!(
        std::fs::create_dir_all(dir.join("src")).is_ok(),
        "failed to create fixture root {dir:?}"
    );
    dir
}

/// Write one file under the fixture root, asserting success.
fn write_fixture(root: &PathBuf, rel: &str, content: &str) {
    let path = root.join(rel);
    assert!(
        std::fs::write(&path, content).is_ok(),
        "failed to write fixture file {path:?}"
    );
}

/// Build a forbidden API token from fragments so the literal never appears in
/// this test source (e.g. `net_tok("std", "net")` -> `std::net`).
fn net_tok(left: &str, right: &str) -> String {
    format!("{left}::{right}")
}

#[test]
fn flags_std_net_and_bare_socket_type_in_code() -> ToolResult<()> {
    let root = fixture_root("stdnet");
    let std_net = net_tok("std", "net");
    // A real `use` of the socket module plus a bare socket type in code.
    write_fixture(
        &root,
        "src/violation.rs",
        &format!("use {std_net}::TcpStream;\nlet _s = TcpStream::connect(\"x\");\n"),
    );

    let hits = scan_src_api(&root)?;
    assert!(!hits.is_empty(), "code violation produced no hit");
    let joined = hits
        .iter()
        .map(|h| h.detail.as_str())
        .collect::<Vec<_>>()
        .join("|");
    assert!(
        joined.contains("std::net"),
        "std::net not flagged: {joined}"
    );
    assert!(
        joined.contains("TcpStream"),
        "TcpStream not flagged: {joined}"
    );
    assert!(
        hits.iter().all(|h| h.kind == "api"),
        "src scan must only emit api hits"
    );
    assert_eq!(hits[0].rel, "src/violation.rs");
    assert_eq!(hits[0].line, 1);

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn ignores_comment_and_string_mentions() -> ToolResult<()> {
    let root = fixture_root("mentions");
    let std_net = net_tok("std", "net");
    // The same token in a line comment, a block comment, and a string literal
    // must NOT trip the gate (noise-blanking removes them).
    write_fixture(
        &root,
        "src/prose.rs",
        &format!(
            "// docs mention {std_net}::TcpStream in prose\n\
             /* and in a block comment: {std_net} */\n\
             let _s = \"{std_net}::TcpStream\";\n\
             let _x = 42;\n"
        ),
    );

    let hits = scan_src_api(&root)?;
    assert!(
        hits.is_empty(),
        "comment/string mentions must not be flagged: {hits:?}"
    );

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn flags_tokio_net_and_udp_socket() -> ToolResult<()> {
    let root = fixture_root("tokionet");
    let tokio_net = net_tok("tokio", "net");
    write_fixture(
        &root,
        "src/async_violation.rs",
        &format!("async fn go() {{\n    let _u = {tokio_net}::UdpSocket::bind(\"a\").await;\n}}\n"),
    );

    let hits = scan_src_api(&root)?;
    let joined = hits
        .iter()
        .map(|h| h.detail.as_str())
        .collect::<Vec<_>>()
        .join("|");
    assert!(
        joined.contains("tokio::net"),
        "tokio::net not flagged: {joined}"
    );
    assert!(
        joined.contains("UdpSocket"),
        "UdpSocket not flagged: {joined}"
    );

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn flags_http_client_crate_path_in_code() -> ToolResult<()> {
    let root = fixture_root("reqwest");
    write_fixture(
        &root,
        "src/client.rs",
        "let _r = reqwest::get(\"http://example.com\");\n",
    );

    let hits = scan_src_api(&root)?;
    let joined = hits
        .iter()
        .map(|h| h.detail.as_str())
        .collect::<Vec<_>>()
        .join("|");
    assert!(
        joined.contains("reqwest"),
        "reqwest:: crate path not flagged: {joined}"
    );

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn cargo_flags_http_client_dependency() -> ToolResult<()> {
    let root = fixture_root("cargo-dep");
    write_fixture(
        &root,
        "Cargo.toml",
        "[package]\nname = \"x\"\nversion = \"0.1.0\"\n\n[dependencies]\nserde = \"1.0\"\nreqwest = \"1.0\"\n",
    );

    let hits = scan_cargo_toml(&root)?;
    let details: Vec<&str> = hits.iter().map(|h| h.detail.as_str()).collect();
    assert_eq!(details, vec!["reqwest"], "expected only reqwest flagged");
    assert!(
        hits.iter().all(|h| h.kind == "dep"),
        "cargo hits must be dep"
    );
    assert_eq!(hits[0].rel, "Cargo.toml");

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn cargo_flags_subtable_dependency_form() -> ToolResult<()> {
    let root = fixture_root("cargo-subtable");
    // The `[dependencies.NAME]` sub-table form must be caught too.
    write_fixture(
        &root,
        "Cargo.toml",
        "[package]\nname = \"x\"\nversion = \"0.1.0\"\n\n[dependencies.hyper]\nversion = \"1.0\"\nfeatures = [\"client\"]\n",
    );

    let hits = scan_cargo_toml(&root)?;
    let details: Vec<&str> = hits.iter().map(|h| h.detail.as_str()).collect();
    assert_eq!(details, vec!["hyper"], "sub-table hyper must be flagged");

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn cargo_ignores_commented_and_clean_dependencies() -> ToolResult<()> {
    let root = fixture_root("cargo-clean");
    write_fixture(
        &root,
        "Cargo.toml",
        "[package]\nname = \"x\"\nversion = \"0.1.0\"\n\n[dependencies]\nserde = \"1.0\"\ntokio = \"1.0\"\n\n# reqwest = \"1.0\" (commented out)\n",
    );

    let hits = scan_cargo_toml(&root)?;
    assert!(
        hits.is_empty(),
        "clean + commented deps must not be flagged: {hits:?}"
    );

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn scan_network_combines_src_and_cargo() -> ToolResult<()> {
    let root = fixture_root("combined");
    let std_net = net_tok("std", "net");
    write_fixture(&root, "src/x.rs", &format!("use {std_net}::TcpListener;\n"));
    write_fixture(&root, "Cargo.toml", "[dependencies]\nureq = \"2.0\"\n");

    let hits = scan_network(&root)?;
    let api: Vec<&NetHit> = hits.iter().filter(|h| h.kind == "api").collect();
    let dep: Vec<&NetHit> = hits.iter().filter(|h| h.kind == "dep").collect();
    assert!(!api.is_empty(), "combined scan missing api hit");
    assert_eq!(dep.len(), 1, "combined scan missing/extra dep hit");
    assert_eq!(dep[0].detail, "ureq");

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn clean_tree_yields_zero_hits() -> ToolResult<()> {
    let root = fixture_root("clean");
    write_fixture(
        &root,
        "src/lib.rs",
        "pub fn add(a: u32, b: u32) -> u32 { a + b }\n",
    );
    write_fixture(&root, "Cargo.toml", "[dependencies]\nserde = \"1.0\"\n");

    let hits = scan_network(&root)?;
    assert!(hits.is_empty(), "clean tree must yield zero hits: {hits:?}");

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn self_test_exits_zero() -> ToolResult<()> {
    // The built-in self-test plants violations in its own temp tree and must
    // confirm detection (exit 0). It never touches the real project.
    let code = run_check_network(&["--self-test".to_string()])?;
    assert_eq!(code, 0, "check-network --self-test must pass");
    Ok(())
}

#[test]
fn parse_args_modes() -> ToolResult<()> {
    // --self-test selects the self-test.
    let (plan, root) = parse_args(&["--self-test".to_string()])?;
    assert_eq!(plan, Plan::SelfTest);
    assert_eq!(root, None);

    // --root PATH is an extension flag; the rest is a positional scan root.
    let (plan, root) = parse_args(&["--root".to_string(), "/tmp/x".to_string()])?;
    assert_eq!(plan, Plan::Scan(None));
    assert_eq!(root.as_deref(), Some("/tmp/x"));

    // A bare positional (non `-`-prefixed) becomes the scan root.
    let (plan, root) = parse_args(&["some/root".to_string()])?;
    assert_eq!(plan, Plan::Scan(Some("some/root".to_string())));
    assert_eq!(root, None);

    // A `-`-prefixed positional is NOT treated as a root.
    let (plan, root) = parse_args(&["--weird".to_string()])?;
    assert_eq!(plan, Plan::Scan(None));
    assert_eq!(root, None);
    Ok(())
}
