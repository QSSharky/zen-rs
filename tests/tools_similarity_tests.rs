// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

//! Tests for the `--check-function*` surface of `tools::check_duplicates`:
//! `status_target`, `structural_md`, `is_noop_alias_name`, `similar_functions`
//! (tagging DUP/NOOP/SIMILAR, sort order, truncation fix) and `check_function`
//! exit codes.
//!
//! Tagging rules pinned here come from the Python reference:
//!   - exact canonical match stays `[SIMILAR]` (applyOrdering == apply_ordering);
//!   - `[DUP]` only for canonical names the full scan actually reported;
//!   - `[NOOP]` for no-op/unimplemented/domless alias names, plus a synthetic
//!     hit when the INPUT name itself is an alias;
//!   - sort `(tag rank, rel, line, raw)`; over-limit output keeps exact
//!     canonical hits at the front (the approved truncation fix).

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rewritten_rust::tools::check_duplicates::{
    check_function, is_noop_alias_name, similar_functions, status_target, structural_md,
    CheckIndex, Hit,
};
use rewritten_rust::tools::ToolResult;

fn fixture_root(tag: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("rr_tools_sim_{tag}_{nanos}_{n}"));
    assert!(
        std::fs::create_dir_all(dir.join("agent-docs")).is_ok(),
        "fixture root {dir:?}"
    );
    dir
}

fn write_fixture(root: &PathBuf, rel: &str, content: &str) {
    let path = root.join(rel);
    assert!(std::fs::write(&path, content).is_ok(), "write {path:?}");
}

/// Build an index from FUNCTIONS.md bullet content.
fn index_from_functions(tag: &str, md: &str) -> ToolResult<(PathBuf, CheckIndex)> {
    let root = fixture_root(tag);
    write_fixture(&root, "agent-docs/FUNCTIONS.md", md);
    let index = CheckIndex::build(&root)?;
    Ok((root, index))
}

#[test]
fn unit_status_target_extraction() -> ToolResult<()> {
    // Backticked name after the status.
    let t = status_target("- [DONE] `applyOrdering`")?;
    assert_eq!(t, Some(("DONE".to_string(), "applyOrdering".to_string())));
    // Plain simple name.
    let t = status_target("[NOT STARTED] apply_ordering")?;
    assert_eq!(
        t,
        Some(("NOT STARTED".to_string(), "apply_ordering".to_string()))
    );
    // Prose with embedded backticks is NOT a status target.
    let t = status_target("- [DONE] text `name` more")?;
    assert_eq!(t, None);
    // Not a status line at all.
    let t = status_target("just prose")?;
    assert_eq!(t, None);
    // IN PROGRESS status.
    let t = status_target("- [IN PROGRESS] `applyTabs`")?;
    assert_eq!(
        t,
        Some(("IN PROGRESS".to_string(), "applyTabs".to_string()))
    );
    Ok(())
}

#[test]
fn unit_structural_md_detection() -> ToolResult<()> {
    // Table separator rules.
    assert!(structural_md("| --- | --- |")?);
    assert!(structural_md("|---|")?);
    // Dash/asterisk/underscore rules.
    assert!(structural_md("----")?);
    assert!(structural_md("  * * *  ")?);
    assert!(structural_md("___")?);
    // Real content is not structural.
    assert!(!structural_md("apply_ordering")?);
    assert!(!structural_md("- `log`: x")?);
    Ok(())
}

#[test]
fn unit_noop_alias_names() -> ToolResult<()> {
    // Alias patterns match.
    assert!(is_noop_alias_name("noop")?);
    assert!(is_noop_alias_name("apply_ordering_noop")?);
    assert!(is_noop_alias_name("apply_folders_domless")?);
    assert!(is_noop_alias_name("unimplemented_thing")?);
    // Real names do not.
    assert!(!is_noop_alias_name("real_function")?);
    // REAL_APPLY_BASES guard: the 14 real bases are never aliases, even when
    // their canonical form would otherwise look suspicious.
    assert!(!is_noop_alias_name("applyOrdering")?);
    assert!(!is_noop_alias_name("apply_ordering")?);
    assert!(!is_noop_alias_name("apply_relative_order")?);
    Ok(())
}

#[test]
fn unit_similar_functions_tagging() -> ToolResult<()> {
    // Fixture: one real name and one no-op alias with a shared prefix.
    let (root, index) =
        index_from_functions("tags", "- `applyOrdering`: x\n- `apply_ordering_noop`: y\n")?;

    let hits = similar_functions("apply_ordering", &index, 20)?;
    // Exact canonical match -> SIMILAR (never DUP by itself).
    let exact: Vec<&Hit> = hits
        .iter()
        .filter(|h| h.other_can == "apply_ordering")
        .collect();
    assert_eq!(exact.len(), 1);
    assert_eq!(exact[0].tag, "SIMILAR");
    assert!(exact[0].reason.starts_with("similar name score="));
    // The alias occurrence -> NOOP.
    let noop: Vec<&Hit> = hits.iter().filter(|h| h.tag == "NOOP").collect();
    assert_eq!(noop.len(), 1);
    assert_eq!(noop[0].other_can, "apply_ordering_noop");
    // Sort: NOOP (rank 1) before SIMILAR (rank 2).
    assert_eq!(hits[0].tag, "NOOP");
    assert_eq!(hits[1].tag, "SIMILAR");

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn unit_similar_functions_dup_tag_and_sort() -> ToolResult<()> {
    // Two bullets with the same canonical -> the full scan reports a
    // function-duplicate at line 2; the check-function path must tag that
    // occurrence DUP and sort it first (rank 0).
    let (root, index) =
        index_from_functions("duptag", "- `applyOrdering`: x\n- `apply_ordering`: y\n")?;
    assert_eq!(index.dups.len(), 1, "fixture must contain one duplicate");

    let hits = similar_functions("apply_ordering", &index, 20)?;
    assert!(!hits.is_empty());
    assert_eq!(hits[0].tag, "DUP", "DUP sorts before SIMILAR");
    assert_eq!(hits[0].line, 2);
    assert_eq!(
        hits[0].reason,
        "actual repeated canonical name reported by full scan"
    );
    // The first occurrence (not in dup_keys) stays SIMILAR.
    assert_eq!(hits[1].tag, "SIMILAR");
    assert_eq!(hits[1].line, 1);

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn unit_similar_functions_synthetic_noop_input() -> ToolResult<()> {
    // Input name is itself an alias and nothing in the index matches it
    // closely -> exactly one synthetic NOOP hit (rel empty, line 0, kind
    // "input").
    let (root, index) = index_from_functions("synth", "- `real_function`: x\n")?;
    let hits = similar_functions("some_noop_alias", &index, 20)?;
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].tag, "NOOP");
    assert_eq!(hits[0].rel, "");
    assert_eq!(hits[0].line, 0);
    assert_eq!(hits[0].kind, "input");
    assert_eq!(
        hits[0].reason,
        "no-op alias name; use one real base function"
    );

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn unit_similar_functions_truncation_keeps_exact_first() -> ToolResult<()> {
    // Approved truncation fix: with limit=1 and several hits, the EXACT
    // canonical hit must survive (stable-partition to the front before
    // truncate). Fixture: one exact match + two prefix-similar names.
    let (root, index) = index_from_functions(
        "trunc",
        "- `apply_ordering`: x\n- `apply_ordering_core`: y\n- `apply_ordering_extra`: z\n",
    )?;
    let hits = similar_functions("apply_ordering", &index, 1)?;
    assert_eq!(hits.len(), 1);
    assert_eq!(
        hits[0].other_can, "apply_ordering",
        "exact canonical hit must survive the 20-cap truncation"
    );

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn unit_check_function_exit_codes() -> ToolResult<()> {
    // Clean name (only SIMILAR hits) -> exit 0.
    let (root, index) = index_from_functions("exit0", "- `applyOrdering`: x\n")?;
    let code = check_function("apply_ordering", &index)?;
    assert_eq!(code, 0);

    let _ = std::fs::remove_dir_all(&root);

    // Alias name (synthetic NOOP hit) -> exit 1.
    let (root, index) = index_from_functions("exit1", "- `real_function`: x\n")?;
    let code = check_function("some_noop_alias", &index)?;
    assert_eq!(code, 1);

    let _ = std::fs::remove_dir_all(&root);

    // Duplicate in the tree (DUP hit) -> exit 1.
    let (root, index) =
        index_from_functions("exit1b", "- `applyOrdering`: x\n- `apply_ordering`: y\n")?;
    let code = check_function("apply_ordering", &index)?;
    assert_eq!(code, 1);

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn unit_similar_functions_empty_canonical() -> ToolResult<()> {
    // Empty canonical input -> no hits (Python early return).
    let (root, index) = index_from_functions("emptycan", "- `x`: y\n")?;
    let hits = similar_functions("", &index, 20)?;
    assert!(hits.is_empty());
    let hits = similar_functions("(", &index, 20)?;
    assert!(hits.is_empty(), "canonical of '(' truncates to empty");
    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn security_inert_payloads_do_not_panic() -> ToolResult<()> {
    // Inert labelled payloads as function names and file content.
    let payloads = [
        "; rm -rf /",
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "`$(whoami)`",
        "../../../etc/passwd",
    ];
    let (root, index) = index_from_functions(
        "payloads",
        "- `; rm -rf /`: x\n- `<script>alert(1)</script>`: y\n- `javascript:alert(1)`: z\n",
    )?;
    for p in payloads {
        let _ = similar_functions(p, &index, 20)?;
        let _ = is_noop_alias_name(p)?;
        let _ = status_target(&format!("- [DONE] `{p}`"))?;
    }
    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}
