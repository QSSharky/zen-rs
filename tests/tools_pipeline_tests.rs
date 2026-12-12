// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

//! Integration tests for `tools::pipeline::run_pipeline` — the unified
//! `verify-all` gate (compare-progress -> audit-functions -> check-duplicates,
//! fail-fast).
//!
//! The fixture is a minimal repo tree: one original JS function, one rewritten
//! Rust function with the same canonical name, and a pre-existing (minimal)
//! `FUNCTION_QUEUE.md` — the audit reads the old queue before regenerating it.
//! All writes stay inside the temp fixture; the real `src/`, `engine/`, and
//! `agent-docs/` are never touched.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rewritten_rust::tools::pipeline::run_pipeline;
use rewritten_rust::tools::ToolResult;

fn fixture_root(tag: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("rr_tools_pipeline_{tag}_{nanos}_{n}"));
    // The audit requires the queue file to exist (it reads the old bytes
    // before regenerating); the agent-docs dir must exist for the write.
    assert!(
        std::fs::create_dir_all(dir.join("rewritten-rust").join("agent-docs")).is_ok(),
        "fixture root {dir:?}"
    );
    dir
}

fn write_fixture(root: &PathBuf, rel: &str, content: &str) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        assert!(std::fs::create_dir_all(parent).is_ok(), "create {parent:?}");
    }
    assert!(std::fs::write(&path, content).is_ok(), "write {path:?}");
}

/// Minimal pre-existing queue: the audit parses it for intro/section
/// preservation; any valid markdown works.
const MINIMAL_QUEUE: &str = "# Function queue\n\n(intro placeholder)\n";

#[test]
fn unit_pipeline_usage_errors() {
    // Unknown argument -> usage error (dispatcher exits 2).
    let argv: Vec<String> = ["--bogus".to_string()].into();
    assert!(run_pipeline(&argv).is_err());
    // `--root` without a value -> usage error.
    let argv: Vec<String> = ["--root".to_string()].into();
    assert!(run_pipeline(&argv).is_err());
    // No positional arguments accepted.
    let argv: Vec<String> = ["extra".to_string()].into();
    assert!(run_pipeline(&argv).is_err());
}

#[test]
fn unit_pipeline_clean_fixture_passes() -> ToolResult<()> {
    // Fixture: original `applyOrdering` (JS) + rewritten `apply_ordering`
    // (Rust) -> canonical match -> progress 100%, audit assertions hold,
    // duplicate gate clean -> pipeline exit 0.
    let root = fixture_root("clean");
    write_fixture(&root, "src/app.mjs", "function applyOrdering() {}\n");
    write_fixture(
        &root,
        "rewritten-rust/src/lib.rs",
        "pub fn apply_ordering() {}\n",
    );
    write_fixture(
        &root,
        "rewritten-rust/agent-docs/FUNCTION_QUEUE.md",
        MINIMAL_QUEUE,
    );

    let argv: Vec<String> = ["--root".to_string(), root.to_string_lossy().into_owned()].to_vec();
    let code = run_pipeline(&argv)?;
    assert_eq!(code, 0, "clean fixture must pass all three gates");

    // The audit step must have regenerated the queue (write happened).
    let queue = root
        .join("rewritten-rust")
        .join("agent-docs")
        .join("FUNCTION_QUEUE.md");
    let bytes = std::fs::read(&queue);
    assert!(bytes.is_ok(), "queue regenerated");
    if let Ok(content) = bytes {
        let text = String::from_utf8_lossy(&content);
        // The checkpoint marker is part of the regenerated queue contract.
        assert!(
            text.contains("FQ-audit-2026-12-07"),
            "regenerated queue carries the checkpoint"
        );
        // The original intro is preserved (section-preservation semantics).
        assert!(text.contains("# Function queue"), "intro preserved");
    }

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn unit_pipeline_fails_when_duplicate_gate_fails() -> ToolResult<()> {
    // Fail-fast contract: the LAST gate (check-duplicates) returning 1 ends
    // the pipeline with 1. Fixture: two identical bullets in FUNCTIONS.md ->
    // one function-duplicate.
    let root = fixture_root("dupfail");
    write_fixture(&root, "src/app.mjs", "function applyOrdering() {}\n");
    write_fixture(
        &root,
        "rewritten-rust/src/lib.rs",
        "pub fn apply_ordering() {}\n",
    );
    write_fixture(
        &root,
        "rewritten-rust/agent-docs/FUNCTION_QUEUE.md",
        MINIMAL_QUEUE,
    );
    write_fixture(
        &root,
        "rewritten-rust/agent-docs/FUNCTIONS.md",
        "- `applyOrdering`: x\n- `apply_ordering`: y\n",
    );

    let argv: Vec<String> = ["--root".to_string(), root.to_string_lossy().into_owned()].to_vec();
    let code = run_pipeline(&argv)?;
    assert_eq!(code, 1, "duplicate gate failure must propagate exit 1");

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn security_inert_payloads_do_not_panic() -> ToolResult<()> {
    // Inert labelled payloads as fixture content through the whole pipeline.
    let root = fixture_root("payloads");
    write_fixture(
        &root,
        "src/app.mjs",
        "function evilFn() { return \"<script>alert(1)</script>\"; } // ; rm -rf /\n",
    );
    write_fixture(
        &root,
        "rewritten-rust/src/lib.rs",
        "pub fn evil_fn() -> u32 { 1 }\n",
    );
    write_fixture(
        &root,
        "rewritten-rust/agent-docs/FUNCTION_QUEUE.md",
        MINIMAL_QUEUE,
    );
    write_fixture(
        &root,
        "rewritten-rust/agent-docs/FUNCTIONS.md",
        "- `javascript:alert(1)`: x\n- `../../../etc/passwd`: y\n",
    );

    let argv: Vec<String> = ["--root".to_string(), root.to_string_lossy().into_owned()].to_vec();
    // Whatever the gates decide, the pipeline must not panic.
    let _code = run_pipeline(&argv)?;

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}
