/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::model::ZenSpacesSyncModel;

// ---- P4 RETRO zen/sync: per-branch tests for the ZenModel twin of
// computeChangedIDs (queue Q2978). Host: zen/model.rs :69.
// The twin is fully drivable through the public API (add_projection,
// mark_uploaded, note_applied). Two original branches stay unreachable and
// are pinned instead:
//   - `!sidebar_ready()` early return: the mock sidebar_ready() is always
//     true (noted in FINDINGS).
//   - the tombstone loop (`!current.contains_key(id)`): the public API
//     keeps the invariant uploaded subset-of current, so the branch never
//     fires (noted in FINDINGS).

fn m() -> ZenSpacesSyncModel {
    ZenSpacesSyncModel::new()
}

// Baseline: a fresh model has no changes.
#[test]
fn test_compute_changed_empty() {
    assert!(m().compute_changed_ids().is_empty());
}

// Branch: a projected id without an uploaded match -> changed, stamp 0.
#[test]
fn branch_changed_new_projection() {
    let mut model = m();
    model.add_projection("id1".to_string(), "data1".to_string());
    let changes = model.compute_changed_ids();
    assert_eq!(changes.get("id1"), Some(&0));
    assert_eq!(changes.len(), 1);
}

// Branch: uploaded digest equals the current one -> no change.
#[test]
fn branch_changed_uploaded_match() {
    let mut model = m();
    model.add_projection("id1".to_string(), "data1".to_string());
    model.mark_uploaded(vec!["id1".to_string()]);
    assert!(model.compute_changed_ids().is_empty());
}

// Branch: the projection data diverges after upload -> changed again.
#[test]
fn branch_changed_data_diverged() {
    let mut model = m();
    model.add_projection("id1".to_string(), "data1".to_string());
    model.mark_uploaded(vec!["id1".to_string()]);
    model.add_projection("id1".to_string(), "data2".to_string());
    assert_eq!(model.compute_changed_ids().get("id1"), Some(&0));
}

// Branch: a matching applied stamp suppresses the change.
#[test]
fn branch_changed_stamp_suppresses() {
    let mut model = m();
    model.add_projection("id1".to_string(), "data1".to_string());
    model.mark_uploaded(vec!["id1".to_string()]);
    model.add_projection("id1".to_string(), "data2".to_string());
    // note_applied without cleartext removes the upload and stamps the id;
    // the stamp equals applied_stamp_now() (0), so the change is silenced.
    model.note_applied("id1", None);
    assert!(model.compute_changed_ids().is_empty());
}

// Branch: mixed batch -> only the non-uploaded id changes.
#[test]
fn branch_changed_mixed_batch() {
    let mut model = m();
    model.add_projection("a".to_string(), "da".to_string());
    model.add_projection("b".to_string(), "db".to_string());
    model.mark_uploaded(vec!["a".to_string()]);
    let changes = model.compute_changed_ids();
    assert_eq!(changes.len(), 1);
    assert!(changes.contains_key("b"));
    assert!(!changes.contains_key("a"));
}

// Branch (unreachable-branch pin): mark_uploaded with an unknown id is a
// remove-no-op; the tombstone loop can never gain such an id through the
// public API, so it never appears among changed ids.
#[test]
fn branch_changed_tombstone_unreachable_pin() {
    let mut model = m();
    model.add_projection("id1".to_string(), "data1".to_string());
    model.mark_uploaded(vec!["ghost".to_string()]);
    let changes = model.compute_changed_ids();
    assert!(!changes.contains_key("ghost"));
    assert!(changes.contains_key("id1"));
}

// Baseline: every change carries the frozen stamp value 0.
#[test]
fn test_changed_stamp_value_zero() {
    let mut model = m();
    model.add_projection("a".to_string(), "da".to_string());
    model.add_projection("b".to_string(), "db".to_string());
    for stamp in model.compute_changed_ids().values() {
        assert_eq!(*stamp, 0);
    }
}

// Security inert payloads: no panics on hostile ids and data.
#[test]
fn test_security_inert() {
    let mut model = m();
    model.add_projection(
        "<script>alert(1)</script>".to_string(),
        "; rm -rf /".to_string(),
    );
    model.mark_uploaded(vec!["a\0b".to_string()]);
    let _ = model.compute_changed_ids();
}
