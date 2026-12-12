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
