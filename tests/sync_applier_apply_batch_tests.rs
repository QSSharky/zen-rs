/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::{
    record_kind_from_str, Cleartext, Record, ZenSpacesSyncApplier,
};
use serde_json::json;

fn rec(id: &str, kind: &str, data: serde_json::Value) -> Record {
    Record {
        id: id.to_string(),
        deleted: false,
        cleartext: Some(Cleartext {
            kind: kind.to_string(),
            data,
        }),
    }
}

// Unit: apply_batch returns failed ids; no win in core -> empty; no panic.
#[tokio::test]
async fn test_apply_batch_empty() {
    let applier = ZenSpacesSyncApplier::new();
    let failed = applier.apply_batch(vec![]).await;
    assert!(failed.is_empty());
}

// Unit: categorize containers/spaces/tabs/folders/splits/layout
#[test]
fn test_categorize_incoming_kinds() {
    let records = vec![
        rec("c1", "container", json!({})),
        rec("s1", "space", json!({})),
        rec("t1", "tab", json!({"pinned": true})),
        rec("f1", "folder", json!({})),
        rec("sp1", "split", json!({})),
        rec("layout", "layout", json!({})),
    ];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert_eq!(incoming.containers.len(), 1);
    assert_eq!(incoming.spaces.len(), 1);
    assert_eq!(incoming.tabs.len(), 1);
    assert_eq!(incoming.folders.len(), 1);
    assert_eq!(incoming.splits.len(), 1);
    assert!(incoming.layout.is_some());
    assert_eq!(handled.len(), 6);
}

// Behavioral equivalence: unknown kind left untouched and unacknowledged.
#[test]
fn test_categorize_unknown_kind_skipped() {
    let records = vec![rec("x", "newKind", json!({}))];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert!(incoming.tabs.is_empty());
    assert!(handled.is_empty());
}

// Behavioral equivalence: pinned===false && !syncNormalTabs skipped.
#[test]
fn test_categorize_pinned_false_skipped() {
    let records = vec![rec("t", "tab", json!({"pinned": false}))];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert!(incoming.tabs.is_empty());
    assert!(handled.is_empty());
    // with syncNormalTabs true, not skipped
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, true);
    assert_eq!(incoming.tabs.len(), 1);
    assert!(handled.contains("t"));
}

// Behavioral equivalence: deleted tombstones; layout tombstone not pushed; handled.
#[test]
fn test_categorize_deleted() {
    let records = vec![
        Record {
            id: "t1".to_string(),
            deleted: true,
            cleartext: None,
        },
        Record {
            id: "layout".to_string(),
            deleted: true,
            cleartext: None,
        },
    ];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert_eq!(incoming.deleted.len(), 1); // layout not pushed
    assert!(handled.contains("t1"));
    assert!(handled.contains("layout"));
}

// Edge: empty id skipped; no cleartext skipped; null data skipped.
#[test]
fn test_categorize_edge_skips() {
    let records = vec![
        Record {
            id: "".to_string(),
            deleted: false,
            cleartext: Some(Cleartext {
                kind: "tab".into(),
                data: json!({}),
            }),
        },
        Record {
            id: "t".to_string(),
            deleted: false,
            cleartext: None,
        },
        rec("t2", "tab", json!(null)),
    ];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, true);
    assert!(incoming.tabs.is_empty());
    assert!(handled.is_empty());
}

// Security: inert payloads labeled; no panic; no command exec; no bounds/overflow.
#[test]
fn test_categorize_security_inert_payloads() {
    let records = vec![
        rec(
            "<script>alert(1)</script>",
            "tab",
            json!({"pinned": true, "url": "javascript:alert(1)"}),
        ),
        rec("id\0nul", "space", json!({"name": "; rm -rf /"})),
    ];
    let (incoming, _handled) = ZenSpacesSyncApplier::categorize_incoming(&records, true);
    // strings are data only; no execution; no panic
    assert_eq!(incoming.tabs.len(), 1);
    assert_eq!(incoming.spaces.len(), 1);
}

// Unit: record_kind_from_str
#[test]
fn test_record_kind_from_str() {
    assert!(record_kind_from_str("container").is_some());
    assert!(record_kind_from_str("space").is_some());
    assert!(record_kind_from_str("tab").is_some());
    assert!(record_kind_from_str("folder").is_some());
    assert!(record_kind_from_str("split").is_some());
    assert!(record_kind_from_str("layout").is_some());
    assert!(record_kind_from_str("unknown").is_none());
    assert!(record_kind_from_str("").is_none());
}

// ---- P4 RETRO zen/sync: per-branch tests for apply_batch (Q2918, size 127) ----
// Hosts: applier.rs apply_batch (:23, async clean-room core) and its pure
// mirror categorize_incoming (:97). Branches enumerated from the original
// ZenSpacesSyncApplier.sys.mjs applyBatch (:71-197). One test per
// match/if-else branch; skipped branches must stay unacknowledged.

// Branch: empty record id -> continue, untouched and unacknowledged.
#[test]
fn branch_empty_id_skipped() {
    let records = vec![Record {
        id: String::new(),
        deleted: false,
        cleartext: Some(Cleartext {
            kind: "tab".to_string(),
            data: json!({"pinned": true}),
        }),
    }];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert!(incoming.tabs.is_empty());
    assert!(handled.is_empty());
}

// Branch: deleted tombstone with a non-layout id -> deleted bucket + handled.
#[test]
fn branch_deleted_non_layout_tombstone() {
    let records = vec![Record {
        id: "t9".to_string(),
        deleted: true,
        cleartext: None,
    }];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert_eq!(incoming.deleted.len(), 1);
    assert_eq!(incoming.deleted[0].0, "t9");
    assert!(handled.contains("t9"));
}

// Branch: deleted record whose id IS LAYOUT_RECORD_ID -> not pushed to the
// deleted bucket, but still handled (acknowledged).
#[test]
fn branch_deleted_layout_id_handled_not_pushed() {
    let records = vec![Record {
        id: "layout".to_string(),
        deleted: true,
        cleartext: None,
    }];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert!(incoming.deleted.is_empty());
    assert!(handled.contains("layout"));
}

// Branch: missing cleartext -> continue, unacknowledged.
#[test]
fn branch_no_cleartext_skipped() {
    let records = vec![Record {
        id: "t1".to_string(),
        deleted: false,
        cleartext: None,
    }];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert!(incoming.tabs.is_empty());
    assert!(handled.is_empty());
}

// Branch: cleartext present but data null -> continue, unacknowledged.
#[test]
fn branch_null_data_skipped() {
    let records = vec![rec("t2", "tab", json!(null))];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert!(incoming.tabs.is_empty());
    assert!(handled.is_empty());
}

// Branch: data.pinned === false with the normal-tabs option off -> left
// untouched AND unacknowledged (same treatment as an unknown kind).
#[test]
fn branch_pinned_false_sync_off_unacknowledged() {
    let records = vec![rec("t", "tab", json!({"pinned": false}))];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert!(incoming.tabs.is_empty());
    assert!(handled.is_empty());
}

// Branch: data.pinned === false with the option on -> classified normally.
#[test]
fn branch_pinned_false_sync_on_classified() {
    let records = vec![rec("t", "tab", json!({"pinned": false}))];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, true);
    assert_eq!(incoming.tabs.len(), 1);
    assert!(handled.contains("t"));
}

// Branch: the gate is `=== false` only; pinned true classifies even with
// the option off.
#[test]
fn branch_pinned_true_classified_sync_off() {
    let records = vec![rec("t", "tab", json!({"pinned": true}))];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert_eq!(incoming.tabs.len(), 1);
    assert!(handled.contains("t"));
}

// Branch: pinned key absent (undefined !== false) -> classified.
#[test]
fn branch_pinned_absent_classified() {
    let records = vec![rec("t", "tab", json!({}))];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert_eq!(incoming.tabs.len(), 1);
    assert!(handled.contains("t"));
}

// Switch arm: kind container -> containers bucket + handled.
#[test]
fn branch_kind_container() {
    let records = vec![rec("c1", "container", json!({"name": "Work"}))];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert_eq!(incoming.containers.len(), 1);
    assert!(handled.contains("c1"));
}

// Switch arm: kind space -> spaces bucket + handled.
#[test]
fn branch_kind_space() {
    let records = vec![rec("s1", "space", json!({"uuid": "u1"}))];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert_eq!(incoming.spaces.len(), 1);
    assert!(handled.contains("s1"));
}

// Switch arm: kind tab -> tabs bucket + handled.
#[test]
fn branch_kind_tab() {
    let records = vec![rec("t1", "tab", json!({"pinned": true}))];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert_eq!(incoming.tabs.len(), 1);
    assert!(handled.contains("t1"));
}

// Switch arm: kind folder -> folders bucket + handled.
#[test]
fn branch_kind_folder() {
    let records = vec![rec("f1", "folder", json!({"name": "F"}))];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert_eq!(incoming.folders.len(), 1);
    assert!(handled.contains("f1"));
}

// Switch arm: kind split -> splits bucket + handled.
#[test]
fn branch_kind_split() {
    let records = vec![rec("sp1", "split", json!({"tabs": ["a", "b"]}))];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert_eq!(incoming.splits.len(), 1);
    assert!(handled.contains("sp1"));
}

// Switch arm: kind layout -> single layout slot + handled.
#[test]
fn branch_kind_layout() {
    let records = vec![rec("l1", "layout", json!({"spaces": ["u1"]}))];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert!(incoming.layout.is_some());
    assert_eq!(incoming.layout.as_ref().unwrap().id, "l1");
    assert!(handled.contains("l1"));
}

// Switch default arm: unknown kind (newer client) -> untouched,
// unacknowledged, in no bucket.
#[test]
fn branch_kind_unknown_unacknowledged() {
    let records = vec![rec("x1", "brandNewKind", json!({}))];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert!(incoming.containers.is_empty());
    assert!(incoming.spaces.is_empty());
    assert!(incoming.tabs.is_empty());
    assert!(incoming.folders.is_empty());
    assert!(incoming.splits.is_empty());
    assert!(incoming.layout.is_none());
    assert!(handled.is_empty());
}

// Branch: the layout slot is an assignment (`incoming.layout = entry`), so
// with two layout records the LAST one wins; both stay handled.
#[test]
fn branch_layout_last_wins() {
    let records = vec![
        rec("l1", "layout", json!({"v": 1})),
        rec("l2", "layout", json!({"v": 2})),
    ];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert_eq!(incoming.layout.as_ref().unwrap().id, "l2");
    assert!(handled.contains("l1"));
    assert!(handled.contains("l2"));
}

// Branch: records of one kind keep their relative order inside the bucket.
#[test]
fn branch_bucket_order_preserved() {
    let records = vec![
        rec("t1", "tab", json!({"pinned": true})),
        rec("t2", "tab", json!({"pinned": true})),
        rec("t3", "tab", json!({"pinned": true})),
    ];
    let (incoming, _handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    let ids: Vec<&str> = incoming.tabs.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, vec!["t1", "t2", "t3"]);
}

// Branch: mixed batch -> handled holds exactly the classified and deleted
// ids; every skip branch (empty id, pinned-off, unknown kind) stays out.
#[test]
fn branch_handled_mixed_batch() {
    let records = vec![
        rec("ok", "tab", json!({"pinned": true})),
        Record {
            id: String::new(),
            deleted: false,
            cleartext: Some(Cleartext {
                kind: "tab".to_string(),
                data: json!({}),
            }),
        },
        Record {
            id: "del".to_string(),
            deleted: true,
            cleartext: None,
        },
        rec("unk", "futureKind", json!({})),
        rec("norm", "tab", json!({"pinned": false})),
    ];
    let (incoming, handled) = ZenSpacesSyncApplier::categorize_incoming(&records, false);
    assert_eq!(incoming.tabs.len(), 1);
    assert_eq!(incoming.deleted.len(), 1);
    let mut ids: Vec<&str> = handled.iter().map(|s| s.as_str()).collect();
    ids.sort();
    assert_eq!(ids, vec!["del", "ok"]);
}

// Branch (async host): the clean-room apply_batch core has no window, so the
// failed list stays empty even for a mixed classified batch (original would
// fail every entry when firstSyncedWindow is missing).
#[tokio::test]
async fn branch_apply_batch_async_empty_failed() {
    let applier = ZenSpacesSyncApplier::new();
    let failed = applier
        .apply_batch(vec![
            rec("t1", "tab", json!({"pinned": true})),
            rec("s1", "space", json!({})),
        ])
        .await;
    assert!(failed.is_empty());
}

// Branch (async host): tombstones alone also produce an empty failed list
// in the clean-room core (deletion routing is window-side, not ported).
#[tokio::test]
async fn branch_apply_batch_async_tombstones_empty_failed() {
    let applier = ZenSpacesSyncApplier::new();
    let failed = applier
        .apply_batch(vec![Record {
            id: "gone".to_string(),
            deleted: true,
            cleartext: None,
        }])
        .await;
    assert!(failed.is_empty());
}
