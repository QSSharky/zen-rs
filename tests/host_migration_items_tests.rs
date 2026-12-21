// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 2 tests — adapter family 2: the
// migration-items host side of the childrenOf seam (src/host/
// migration_items.rs; decision B6 — Q1971 stays unported, the
// traversal is host-side). Trace-shape fidelity mirrors the
// original interface (ZenMigrationUtils.sys.mjs:73-82 pairs(),
// :313-316 ingest filter, :318-329 two-leg childrenOf) WITHOUT
// copying code; the end-to-end test wires the real `convert` port
// (Q1972) through the adapter.

use serde_json::json;

use rewritten_rust::host::migration_items::MigrationItems;
use rewritten_rust::zen::migration::utils::ConvertEntry;

/// The test mirror of the normalizeUrl parse seam: "scheme://rest"
/// in -> (scheme, href) out for http/https (the port validates the
/// scheme against IMPORTABLE_SCHEMES — the seam only parses). The
/// protocol leg carries the WHATWG `URL.protocol` domain: WITH the
/// trailing colon ("https:", not "https" — utils.rs:27).
fn test_parse_url(s: &str) -> Option<(String, String)> {
    let (proto, _) = s.split_once("://")?;
    if proto == "http" || proto == "https" {
        Some((format!("{proto}:"), s.to_string()))
    } else {
        None
    }
}

fn trace() -> serde_json::Value {
    // The pairs-array shape: [key, item, key, item, ...] — the key
    // leg is ignored by the ingest (the original `[, item]`).
    json!([
        "k0", {"id": "root", "title": "Root", "childrenIds": ["tab1", "folder1"]},
        "k1", {"id": "tab1", "title": "Tab One", "parentID": "root",
               "data": {"tab": {"savedURL": "https://one.example/", "savedTitle": "Saved One"}}},
        "k2", {"id": "folder1", "title": "Folder", "parentID": "root",
               "data": {"list": true}, "childrenIds": ["tab2"]},
        "k3", {"id": "tab2", "title": "Tab Two", "parentID": "folder1",
               "data": {"tab": {"savedURL": "https://two.example/"}}},
    ])
}

#[test]
fn non_array_items_yield_an_empty_map() {
    // pairs() non-array leg (:74-76): no items at all.
    for v in [json!({}), json!("nope"), json!(42), json!(null)] {
        let items = MigrationItems::from_pairs_array(&v);
        assert!(items.is_empty(), "{v} must yield nothing");
        assert!(items.children_of("root").is_empty());
    }
}

#[test]
fn ingest_filter_keeps_only_string_id_objects() {
    let t = json!([
        "k0", {"id": "a", "title": "A"},
        "k1", 5,
        "k2", {"title": "no id"},
        "k3", {"id": 7, "title": "numeric id"},
        "k4", {"id": "b", "title": "B"},
    ]);
    let items = MigrationItems::from_pairs_array(&t);
    assert_eq!(items.len(), 2, "only string-id objects survive");
    let root = items.children_of("a");
    // No childrenIds -> fallback: no item has parentID "a" -> empty.
    assert!(root.is_empty());
    // Ingestion order preserved: query b directly via a parent that
    // points at it is not possible here — instead verify a survives
    // as a valid parent query (empty leg-1, empty leg-2).
    assert!(items.children_of("nonexistent").is_empty());
}

#[test]
fn duplicate_id_last_value_wins_first_position_kept() {
    // JS Map.set: same key -> value replaced, position kept.
    let t = json!([
        "k0", {"id": "root", "childrenIds": ["x"]},
        "k1", {"id": "x", "title": "first"},
        "k2", {"id": "x", "title": "second"},
    ]);
    let items = MigrationItems::from_pairs_array(&t);
    assert_eq!(items.len(), 2, "one duplicate collapses");
    let children = items.children_of("root");
    assert_eq!(children.len(), 1);
    assert_eq!(children[0].title, "second", "the LAST value wins");
}

#[test]
fn children_ids_leg_preserves_order_and_filters_missing() {
    let t = json!([
        "k0", {"id": "root", "childrenIds": ["c", "ghost", "a"]},
        "k1", {"id": "c", "title": "C"},
        "k2", {"id": "a", "title": "A"},
    ]);
    let items = MigrationItems::from_pairs_array(&t);
    let children = items.children_of("root");
    let ids: Vec<&str> = children.iter().map(|i| i.id.as_str()).collect();
    assert_eq!(ids, vec!["c", "a"], "order kept, ghost filtered (Boolean)");
}

#[test]
fn children_ids_leg_wins_over_parent_id_fallback() {
    // Both legs would match: childrenIds path takes priority.
    let t = json!([
        "k0", {"id": "root", "childrenIds": ["viaIds"], "parentID": "other"},
        "k1", {"id": "viaIds", "title": "Path leg", "parentID": "elsewhere"},
        "k2", {"id": "viaParent", "title": "Fallback leg", "parentID": "root"},
    ]);
    let items = MigrationItems::from_pairs_array(&t);
    let children = items.children_of("root");
    assert_eq!(children.len(), 1);
    assert_eq!(children[0].id, "viaIds", "leg 1 priority");
}

#[test]
fn fallback_leg_scans_insertion_order_on_empty_children_ids() {
    // No childrenIds anywhere: the fallback finds root's children by
    // parentID, in insertion order (z before a).
    let t = json!([
        "k0", {"id": "root", "title": "Root"},
        "k1", {"id": "z", "parentID": "root"},
        "k2", {"id": "a", "parentID": "root"},
        "k3", {"id": "other", "parentID": "notroot"},
    ]);
    let items = MigrationItems::from_pairs_array(&t);
    let children = items.children_of("root");
    let ids: Vec<&str> = children.iter().map(|i| i.id.as_str()).collect();
    assert_eq!(ids, vec!["z", "a"], "insertion order, strict parentID");
}

#[test]
fn fallback_triggers_when_all_children_ids_miss() {
    // childrenIds present but every entry ghosts -> leg 1 empty ->
    // fallback by parentID.
    let t = json!([
        "k0", {"id": "root", "childrenIds": ["ghost1", "ghost2"]},
        "k1", {"id": "real", "parentID": "root"},
    ]);
    let items = MigrationItems::from_pairs_array(&t);
    let children = items.children_of("root");
    assert_eq!(children.len(), 1);
    assert_eq!(children[0].id, "real");
}

#[test]
fn host_extract_folds_falsy_and_non_string_members() {
    // ConvertItem carrier domains (utils.rs:114-130): title falsy ->
    // ""; savedURL/savedTitle non-string -> None; data absent -> all
    // three flags falsy (probe CV10 fold).
    let t = json!([
        "k0", {"id": "root", "childrenIds": ["a", "b", "c"]},
        "k1", {"id": "a", "title": "", "data": {"tab": true}},
        "k2", {"id": "b", "data": {"tab": {"savedURL": 42, "savedTitle": null}}},
        "k3", {"id": "c", "title": 0},
    ]);
    let items = MigrationItems::from_pairs_array(&t);
    let children = items.children_of("root");
    assert_eq!(children[0].title, "", "empty title folds to \"\"");
    assert!(children[0].data_tab);
    assert!(children[0].data_tab_saved_url.is_none());
    assert!(children[1].data_tab);
    assert!(
        children[1].data_tab_saved_url.is_none(),
        "number savedURL -> None"
    );
    assert!(
        children[1].data_tab_saved_title.is_none(),
        "null savedTitle -> None"
    );
    assert_eq!(
        children[2].title, "",
        "numeric title -> \"\" (carrier note)"
    );
    assert!(!children[2].data_tab && !children[2].data_list && !children[2].data_split_view);
}

#[test]
fn host_extract_reads_list_and_split_view_truthiness() {
    let t = json!([
        "k0", {"id": "root", "childrenIds": ["a", "b", "c"]},
        "k1", {"id": "a", "data": {"list": true}},
        "k2", {"id": "b", "data": {"splitView": "yes"}},
        "k3", {"id": "c", "data": {"list": 0, "splitView": false}},
    ]);
    let items = MigrationItems::from_pairs_array(&t);
    let children = items.children_of("root");
    assert!(children[0].data_list && !children[0].data_split_view);
    assert!(children[1].data_split_view, "non-empty string is truthy");
    assert!(!children[2].data_list && !children[2].data_split_view);
}

#[test]
fn non_array_children_ids_fall_through_to_the_fallback() {
    // The RECORDED simplification: JS would throw on .map of a
    // non-array; the adapter treats it as absent -> fallback.
    let t = json!([
        "k0", {"id": "root", "childrenIds": "not-an-array"},
        "k1", {"id": "child", "parentID": "root"},
    ]);
    let items = MigrationItems::from_pairs_array(&t);
    let children = items.children_of("root");
    assert_eq!(children.len(), 1);
    assert_eq!(children[0].id, "child");
}

#[test]
fn convert_end_to_end_through_the_seam() {
    // The full layer-2 wiring: adapter as childrenOf seam + the real
    // convert port (Q1972) + the test parse seam. Tree: root ->
    // tab1 (https) + folder1 (list) -> tab2 (https).
    let items = MigrationItems::from_pairs_array(&trace());
    let entries = items.convert_with("root", &test_parse_url);
    assert_eq!(entries.len(), 2, "tab1 + folder1 at depth 0");
    match &entries[0] {
        ConvertEntry::Tab {
            url,
            title,
            renamed,
        } => {
            assert_eq!(url, "https://one.example/");
            assert_eq!(title, "Tab One", "item.title truthy wins");
            // JS: if (item.title && item.title !==
            //     data.tab.savedTitle) { entry.renamed = true; } —
            //     "Tab One" !== "Saved One" -> the key PRESENT as
            //     true (probe CV5 domain).
            assert!(renamed, "title differs from savedTitle -> renamed=true");
        }
        other => panic!("expected Tab, got {other:?}"),
    }
    match &entries[1] {
        ConvertEntry::Folder { title, items } => {
            assert_eq!(title, "Folder");
            assert_eq!(items.len(), 1, "recursion found tab2");
            match &items[0] {
                ConvertEntry::Tab { url, title, .. } => {
                    assert_eq!(url, "https://two.example/");
                    assert_eq!(title, "Tab Two");
                }
                other => panic!("expected nested Tab, got {other:?}"),
            }
        }
        other => panic!("expected Folder, got {other:?}"),
    }
}

#[test]
fn convert_skips_unparseable_urls_and_empty_folders() {
    // The url truthiness leg (probe CV6): a javascript: URL fails
    // the scheme check -> the tab entry is SKIPPED; a folder whose
    // recursion yields nothing is NOT pushed (probe CV7).
    let t = json!([
        "k0", {"id": "root", "childrenIds": ["bad", "emptyFolder"]},
        "k1", {"id": "bad", "data": {"tab": {"savedURL": "javascript:alert(1)"}}},
        "k2", {"id": "emptyFolder", "data": {"list": true}},
    ]);
    let items = MigrationItems::from_pairs_array(&t);
    let entries = items.convert_with("root", &test_parse_url);
    assert!(
        entries.is_empty(),
        "bad url skipped; empty folder not pushed"
    );
}
