/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::model::{Projection, ZenSpacesSyncModel};

// ---- P4 RETRO zen/sync: per-branch tests for the ZenModel twin of
// hasPendingChanges (queue Q2979). Host: zen/model.rs :97.
// Same reachability notes as the compute_changed_ids file: the
// `!sidebar_ready()` early return and the tombstone loop are unreachable
// through the public API (mock sidebar is always ready; uploaded stays a
// subset of current), pinned instead of tested.

fn m() -> ZenSpacesSyncModel {
    ZenSpacesSyncModel::new()
}

// Baseline: a fresh model has no pending changes.
#[test]
fn test_pending_empty_false() {
    assert!(!m().has_pending_changes());
}

// Branch: a projected id without an uploaded match -> true.
#[test]
fn branch_pending_new_projection_true() {
    let mut model = m();
    model.add_projection("id1".to_string(), "data1".to_string());
    assert!(model.has_pending_changes());
}

// Branch: everything uploaded -> false.
#[test]
fn branch_pending_all_uploaded_false() {
    let mut model = m();
    model.add_projection("a".to_string(), "da".to_string());
    model.add_projection("b".to_string(), "db".to_string());
    model.mark_uploaded(vec!["a".to_string(), "b".to_string()]);
    assert!(!model.has_pending_changes());
}

// Branch: diverged data without a stamp -> true.
#[test]
fn branch_pending_data_diverged_true() {
    let mut model = m();
    model.add_projection("id1".to_string(), "data1".to_string());
    model.mark_uploaded(vec!["id1".to_string()]);
    model.add_projection("id1".to_string(), "data2".to_string());
    assert!(model.has_pending_changes());
}

// Branch: a matching applied stamp suppresses the pending change.
#[test]
fn branch_pending_stamp_suppressed_false() {
    let mut model = m();
    model.add_projection("id1".to_string(), "data1".to_string());
    model.mark_uploaded(vec!["id1".to_string()]);
    model.add_projection("id1".to_string(), "data2".to_string());
    model.note_applied("id1", None);
    assert!(!model.has_pending_changes());
}

// Branch: mixed batch -> a single diverged id flips the whole flag.
#[test]
fn branch_pending_mixed_true() {
    let mut model = m();
    model.add_projection("a".to_string(), "da".to_string());
    model.add_projection("b".to_string(), "db".to_string());
    model.mark_uploaded(vec!["a".to_string(), "b".to_string()]);
    model.add_projection("b".to_string(), "db2".to_string());
    assert!(model.has_pending_changes());
}

// Branch (unreachable-branch pin): unknown ids never become tombstones
// through the public API, so they never create a pending change.
#[test]
fn branch_pending_tombstone_unreachable_pin() {
    let mut model = m();
    model.mark_uploaded(vec!["ghost".to_string()]);
    assert!(!model.has_pending_changes());
}

// Security inert payloads: no panics on hostile ids and data.
#[test]
fn test_security_inert() {
    let mut model = m();
    model.add_projection("javascript:alert(1)".to_string(), "".to_string());
    model.mark_uploaded(vec!["<script>".to_string()]);
    model.note_applied(
        "a\0b",
        Some(Projection {
            kind: "tab".to_string(),
            data: "{}".to_string(),
        }),
    );
    let _ = model.has_pending_changes();
}
