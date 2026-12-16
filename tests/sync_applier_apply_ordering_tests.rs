/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.
//
// P4 RETRO citation backfill (2026-12-16): backs queue Q2940
// applyOrdering — original ZenSpacesSyncApplier.sys.mjs:905-961.
// The +14 branch tests landed in the zen/sync RETRO session
// (FINDINGS «P4: RETRO ... zen/sync», group A); this comment adds
// the R4 citation edge the queue scanner reads (basename + line
// cover + canonical import segment, see audit_functions cited_by).

use rewritten_rust::zen::sync::applier::apply_ordering;
use serde_json::json;

#[test]
fn test_apply_ordering() {
    let (inputs, spaces, _e, _c, _p, failed) = apply_ordering(
        &["s".into()],
        &["f".into()],
        Some(&json!({"spaces":["s","x"],"essentials":{"k":["a","b"]}})),
        &["s".into(), "x".into()],
    );
    assert_eq!(inputs, vec!["s", "f"]);
    assert!(!spaces.is_empty());
    assert!(failed.is_empty());
}

#[test]
fn test_no_layout() {
    let (_i, spaces, _e, changed, propagate, _f) = apply_ordering(&[], &[], None, &["a".into()]);
    assert_eq!(spaces, vec!["a"]);
    assert!(!changed);
    assert!(!propagate);
}

#[test]
fn test_security_inert() {
    let _ = apply_ordering(
        &["<script>alert(1)</script>".into()],
        &["; rm -rf /".into()],
        None,
        &[],
    );
}

// ---- P4 RETRO zen/sync: per-branch tests for apply_ordering (Q2940, size 57) ----
// Host: applier.rs apply_ordering (:1314). Branches enumerated from the
// original ZenSpacesSyncApplier.sys.mjs #applyOrdering (:905-961): the
// spaces+folders children loop, the `!incoming.layout` early return, the
// essentials `length > 1` gate and the spaces `length > 1` + changedOrder +
// equal-length propagate gate. One test per branch.

// Branch: `if (!incoming.layout) return;` -> identity results, empty
// essentials, changed/propagate false, failed empty.
#[test]
fn branch_no_layout_identity() {
    let (inputs, spaces, essentials, changed, propagate, failed) = apply_ordering(
        &["s1".into(), "s2".into()],
        &["f1".into()],
        None,
        &["s1".into(), "s2".into()],
    );
    assert_eq!(inputs, vec!["s1", "s2", "f1"]);
    assert_eq!(spaces, vec!["s1", "s2"]);
    assert!(essentials.is_empty());
    assert!(!changed);
    assert!(!propagate);
    assert!(failed.is_empty());
}

// Branch: the inputs list is `[...incoming.spaces, ...incoming.folders]`
// (spaces first, folders appended).
#[test]
fn branch_inputs_concat_order() {
    let (inputs, _s, _e, _c, _p, _f) =
        apply_ordering(&["s1".into()], &["f1".into(), "f2".into()], None, &[]);
    assert_eq!(inputs, vec!["s1", "f1", "f2"]);
}

// Branch: layout present but no `spaces` key -> the `len > 1` gate fails,
// current order kept, essentials empty (missing key reads as null).
#[test]
fn branch_layout_spaces_missing_key() {
    let (_i, spaces, essentials, changed, propagate, _f) = apply_ordering(
        &[],
        &[],
        Some(&json!({"essentials": {"k": ["a", "b"]}})),
        &["s1".into(), "s2".into()],
    );
    assert_eq!(spaces, vec!["s1", "s2"]);
    assert_eq!(essentials, vec![vec!["a", "b"]]);
    assert!(!changed);
    assert!(!propagate);
}

// Branch: layout `spaces` with a single entry -> gate `length > 1` fails,
// current order kept.
#[test]
fn branch_layout_spaces_single_entry() {
    let (_i, spaces, _e, changed, propagate, _f) = apply_ordering(
        &[],
        &[],
        Some(&json!({"spaces": ["only"]})),
        &["s1".into(), "s2".into()],
    );
    assert_eq!(spaces, vec!["s1", "s2"]);
    assert!(!changed);
    assert!(!propagate);
}

// Branch: layout `spaces` length > 1 with a different order -> reordered
// result, changedOrder true, equal lengths -> propagate true.
#[test]
fn branch_layout_spaces_reorder_propagate() {
    let (_i, spaces, _e, changed, propagate, _f) = apply_ordering(
        &[],
        &[],
        Some(&json!({"spaces": ["x", "s"]})),
        &["s".into(), "x".into()],
    );
    assert_eq!(spaces, vec!["x", "s"]);
    assert!(changed);
    assert!(propagate);
}

// Branch: reordered but identical order -> changedOrder false, propagate
// false even though the gate passed.
#[test]
fn branch_layout_spaces_same_order_no_propagate() {
    let (_i, spaces, _e, changed, propagate, _f) = apply_ordering(
        &[],
        &[],
        Some(&json!({"spaces": ["s", "x"]})),
        &["s".into(), "x".into()],
    );
    assert_eq!(spaces, vec!["s", "x"]);
    assert!(!changed);
    assert!(!propagate);
}

// Branch: unknown uuids in `data.spaces` are filtered out (JS `filter(Boolean)`
// via the byUuid map) -> ordered shorter than current; changedOrder false
// here (prefix equal) and the equal-length gate would fail anyway.
#[test]
fn branch_layout_spaces_unknown_filtered() {
    let (_i, spaces, _e, changed, propagate, _f) = apply_ordering(
        &[],
        &[],
        Some(&json!({"spaces": ["s", "zz", "x"]})),
        &["s".into(), "x".into()],
    );
    assert_eq!(spaces, vec!["s", "x"]);
    assert!(!changed);
    assert!(!propagate);
}

// Branch (Rust quirk pin): duplicate uuids in `data.spaces` are DEDUPED by
// ordered_space_uuids (JS `map+filter(Boolean)` would keep both copies);
// recorded here at the apply_ordering level, details in FINDINGS.
#[test]
fn branch_layout_spaces_duplicate_dedup() {
    let (_i, spaces, _e, _c, _p, _f) = apply_ordering(
        &[],
        &[],
        Some(&json!({"spaces": ["s", "s", "x"]})),
        &["s".into(), "x".into()],
    );
    assert_eq!(spaces, vec!["s", "x"]);
}

// Branch: `essentials` entry with an array longer than 1 is ordered.
#[test]
fn branch_essentials_len_gt1_included() {
    let (_i, _s, essentials, _c, _p, _f) = apply_ordering(
        &[],
        &[],
        Some(&json!({"essentials": {"g1": ["a", "b", "c"]}})),
        &[],
    );
    assert_eq!(essentials, vec![vec!["a", "b", "c"]]);
}

// Branch: essentials arrays of length 1 (or 0) are skipped (`length > 1`).
#[test]
fn branch_essentials_len_le1_excluded() {
    let (_i, _s, essentials, _c, _p, _f) = apply_ordering(
        &[],
        &[],
        Some(&json!({"essentials": {"g1": ["a"], "g2": []}})),
        &[],
    );
    assert!(essentials.is_empty());
}

// Branch: a non-array essentials value is skipped (JS `Array.isArray`).
#[test]
fn branch_essentials_non_array_excluded() {
    let (_i, _s, essentials, _c, _p, _f) = apply_ordering(
        &[],
        &[],
        Some(&json!({"essentials": {"g1": "not-array", "g2": 42}})),
        &[],
    );
    assert!(essentials.is_empty());
}

// Branch: several essentials groups each longer than 1 keep all lists.
#[test]
fn branch_essentials_multiple_keys() {
    let (_i, _s, essentials, _c, _p, _f) = apply_ordering(
        &[],
        &[],
        Some(&json!({"essentials": {"g1": ["a", "b"], "g2": ["c", "d"], "g3": ["e"]}})),
        &[],
    );
    assert_eq!(essentials.len(), 2);
    assert!(essentials.contains(&vec!["a".to_string(), "b".to_string()]));
    assert!(essentials.contains(&vec!["c".to_string(), "d".to_string()]));
}

// Branch: layout data that is not an object -> `get("spaces")`/`get("essentials")`
// read as missing; current order kept, essentials empty, no propagation.
#[test]
fn branch_layout_non_object_data() {
    let (_i, spaces, essentials, changed, propagate, _f) =
        apply_ordering(&[], &[], Some(&json!("plain-string")), &["s1".into()]);
    assert_eq!(spaces, vec!["s1"]);
    assert!(essentials.is_empty());
    assert!(!changed);
    assert!(!propagate);
}

// Branch (clean-room pin): the ported core has no DOM/window, so `failed`
// stays empty for every input shape (original: `fail(record, e)` on throw).
#[test]
fn branch_failed_always_empty_clean_room() {
    let (_i, _s, _e, _c, _p, failed) = apply_ordering(
        &["<script>alert(1)</script>".into()],
        &["; rm -rf /".into()],
        Some(&json!({"spaces": ["a", "b"], "essentials": {"k": ["x", "y"]}})),
        &["a".into()],
    );
    assert!(failed.is_empty());
}
