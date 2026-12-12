// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

//! Tests for `tools::check_duplicates::CheckIndex::build` — the single-scan
//! index shared by the full scan and `--check-function*`.
//!
//! Covers the BULLET_RE anchoring regression fixed in B026-T (Python uses
//! `re.match`, implicitly anchored at the line start; the Rust `regex` crate
//! searches from any position, so the pattern needed an explicit `^`), the
//! duplicate-detection behaviour that must survive the fix, edge cases, and
//! inert security payloads. Fixtures are built in temp directories and removed
//! afterwards; nothing under `src/` or `engine/` is touched.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rewritten_rust::tools::check_duplicates::CheckIndex;
use rewritten_rust::tools::ToolResult;

/// Create a unique temp fixture root and return its path. The caller removes
/// it when done. Uses an atomic counter + clock so parallel tests never clash.
fn fixture_root(tag: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("rr_tools_checkdup_{tag}_{nanos}_{n}"));
    assert!(
        std::fs::create_dir_all(dir.join("agent-docs")).is_ok(),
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

#[test]
fn regression_midline_prose_does_not_create_bullet_occurrence() -> ToolResult<()> {
    // Regression (B026-T): the unanchored bullet pattern matched the MID-LINE
    // `+ `log`` inside prose ("... packing + `log` (B017)."), reading `+` as a
    // bullet char. That produced a phantom occurrence whose canonical (`log`,
    // via the `split("(")[0]` truncation) collided with the real bullet
    // ``- `log(message, dump)` `` two lines later and flagged a spurious
    // `function-duplicate` (observed in production: FUNCTIONS.md:341 vs :336).
    // Python's `re.match` is anchored at the line start, so the anchored port
    // must NOT match mid-line prose.
    let root = fixture_root("prose");
    write_fixture(
        &root,
        "agent-docs/FUNCTIONS.md",
        "Clean-room `accent` packing + `log` (B017).\n- `log(message, dump)` (+ `PGO_LOG_PREFIX`)\n",
    );

    let index = CheckIndex::build(&root)?;

    // The phantom must be gone: no duplicates at all.
    assert!(
        index.dups.is_empty(),
        "spurious duplicates found: {:?}",
        index.dups
    );
    // Exactly one occurrence for `log` — the real bullet on line 2 — and the
    // prose line contributes nothing.
    let log_occ: Vec<_> = index
        .occurrences
        .iter()
        .filter(|o| o.can == "log")
        .collect();
    assert_eq!(log_occ.len(), 1, "expected exactly one `log` occurrence");
    assert_eq!(log_occ[0].line, 2);
    assert_eq!(log_occ[0].kind, "md-bullet");
    assert_eq!(log_occ[0].rel, "agent-docs/FUNCTIONS.md");

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn unit_real_bullets_still_detected_and_duplicated() -> ToolResult<()> {
    // The anchoring fix must not weaken detection: a real `- `x`` bullet and a
    // real `+ `x`` bullet (plus-bullet char, still anchored at line start) both
    // match, and two bullets with the same canonical name are a duplicate.
    let root = fixture_root("real");
    write_fixture(
        &root,
        "agent-docs/FUNCTIONS.md",
        "- `applyOrdering`: x\n+ `apply_ordering`: y\n",
    );

    let index = CheckIndex::build(&root)?;

    // Both bullets are real occurrences with the same canonical name.
    let applies: Vec<_> = index
        .occurrences
        .iter()
        .filter(|o| o.can == "apply_ordering")
        .collect();
    assert_eq!(applies.len(), 2, "expected two real bullet occurrences");
    // And the second one is flagged, matching the Python reference behaviour.
    assert_eq!(index.dups.len(), 1, "expected exactly one duplicate");
    assert_eq!(index.dups[0].kind, "function-duplicate");
    assert_eq!(index.dups[0].can, "apply_ordering");
    assert_eq!(index.dups[0].line, 2);

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn unit_bullet_requires_backtick_after_marker() -> ToolResult<()> {
    // `re.match(r"\s*[-*+]\s+`([^`]+)`", ...)` requires a backtick IMMEDIATELY
    // after the marker + spaces. `- text + `foo` more` must NOT match (the
    // backtick is mid-line), and a bare `- text` bullet must not either.
    let root = fixture_root("backtick");
    write_fixture(
        &root,
        "agent-docs/FUNCTIONS.md",
        "- text + `foo` more\n- bare text line\n",
    );

    let index = CheckIndex::build(&root)?;
    let bullets: Vec<_> = index
        .occurrences
        .iter()
        .filter(|o| o.kind == "md-bullet")
        .collect();
    assert!(
        bullets.is_empty(),
        "expected no md-bullet occurrences, got {bullets:?}"
    );
    assert!(index.dups.is_empty());

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn unit_findings_heading_duplicate_still_detected() -> ToolResult<()> {
    // Heading detection (HEADING_RE carries its own `^...$`) must be unaffected
    // by the bullet fix: two headings with the same canonical name duplicate.
    let root = fixture_root("heading");
    write_fixture(
        &root,
        "agent-docs/FINDINGS.md",
        "## `applyOrdering`\nx\n## apply_ordering\ny\n",
    );

    let index = CheckIndex::build(&root)?;
    let heading_dups: Vec<_> = index
        .dups
        .iter()
        .filter(|d| d.kind == "heading-duplicate")
        .collect();
    assert_eq!(heading_dups.len(), 1, "expected one heading duplicate");
    assert_eq!(heading_dups[0].can, "apply_ordering");
    assert_eq!(heading_dups[0].line, 3);

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn edge_benign_names_not_flagged() -> ToolResult<()> {
    // BENIGN_NAMES (new/default/init/render/trim_url/get_markup/
    // builtin_id_for_guid) are exempt from function-duplicate detection.
    let root = fixture_root("benign");
    write_fixture(
        &root,
        "agent-docs/FUNCTIONS.md",
        "- `new`: a\n- `new`: b\n- `render`: c\n- `render`: d\n",
    );

    let index = CheckIndex::build(&root)?;
    let func_dups: Vec<_> = index
        .dups
        .iter()
        .filter(|d| d.kind == "function-duplicate")
        .collect();
    assert!(
        func_dups.is_empty(),
        "benign names must not duplicate, got {func_dups:?}"
    );
    // Occurrences are still recorded (the exemption is duplicate-only).
    assert!(index.occurrences.iter().any(|o| o.can == "new"));

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn security_inert_payloads_do_not_panic() -> ToolResult<()> {
    // Inert labelled payloads as file content; the scanner only reads bytes and
    // matches regexes. No panic, no unsafe, no command execution, no traversal
    // beyond the fixture root (paths are joined under it, never executed).
    let root = fixture_root("payloads");
    write_fixture(
        &root,
        "agent-docs/FUNCTIONS.md",
        "- `; rm -rf /`: x\n- `<script>alert(1)</script>`: y\n- `javascript:alert(1)`: z\n\
         Clean-room `$(whoami)` packing + `| cat /etc/passwd |` (B026-T).\n",
    );
    write_fixture(
        &root,
        "agent-docs/FINDINGS.md",
        "## `../../../etc/passwd`\nx\n",
    );

    let index = CheckIndex::build(&root)?;
    // Whatever it finds, it must not panic and ratios/kinds stay sane.
    for occ in &index.occurrences {
        assert!(!occ.can.is_empty() || occ.kind != "md-bullet");
    }
    for dup in &index.dups {
        assert!(!dup.can.is_empty() || dup.kind != "function-duplicate");
    }

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}
