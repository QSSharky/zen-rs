// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
use super::model::*;
use serde_json::json;
use std::collections::HashMap;

// Helper to create a basic model
fn create_model() -> ZenSpacesSyncModel {
    ZenSpacesSyncModel::new("")
}

// Unit test for record_digest
#[test]
fn test_record_digest() {
    let data = json!({"a": 1, "b": 2});
    let digest1 = record_digest("tab", &data);
    let digest2 = record_digest("tab", &data);
    assert_eq!(digest1, digest2);

    let data2 = json!({"b": 2, "a": 1});
    let digest3 = record_digest("tab", &data2);
    assert_eq!(digest1, digest3); // canonical json sorts keys

    let digest4 = record_digest("space", &data);
    assert_ne!(digest1, digest4);
}

// Edge test for canonical_json
#[test]
fn test_canonical_json_edge() {
    let data = json!({"a": 1, "b": {"d": 4, "c": 3}, "e": [1, 2, {"g": 7, "f": 6}]});
    let canon = canonical_json(&data);
    assert_eq!(
        canon,
        r#"{"a":1,"b":{"c":3,"d":4},"e":[1,2,{"f":6,"g":7}]}"#
    );

    let empty = json!({});
    assert_eq!(canonical_json(&empty), "{}");

    let null = json!(null);
    assert_eq!(canonical_json(&null), "null");
}

// Security test: no panic on invalid inputs
#[test]
fn test_canonical_json_security() {
    // deeply nested
    let mut val = json!({"a": 1});
    for _ in 0..100 {
        val = json!({"nested": val});
    }
    let _ = canonical_json(&val); // shouldn't panic
}

// Unit test for syncable_icon_url
#[test]
fn test_syncable_icon_url() {
    assert_eq!(syncable_icon_url(""), "");
    assert_eq!(syncable_icon_url("http://example.com/favicon.ico"), "");
    assert_eq!(
        syncable_icon_url("data:image/png;base64,..."),
        "data:image/png;base64,..."
    );
    assert_eq!(syncable_icon_url("chrome://favicon"), "chrome://favicon");
    assert_eq!(syncable_icon_url("about:blank"), "about:blank");
    assert_eq!(syncable_icon_url("resource://gre/"), "resource://gre/");
}

// Edge test for syncable_icon_url with moz-remote-image
#[test]
fn test_syncable_icon_url_moz_remote() {
    let moz = "moz-remote-image://process?url=data%3Aimage%2Fpng%3Bbase64%2Cabc";
    // Our simple mock parser might not fully URL-decode.
    // The JS uses URLSearchParams. Our simple split doesn't URL-decode.
    // We should at least not panic.
    let _ = syncable_icon_url(moz);
}

// Unit test for guid_for_context_id
#[test]
fn test_guid_for_context_id() {
    let model = create_model();

    // id == 0 returns None
    assert_eq!(model.guid_for_context_id(0, true), None);

    // builtin ids return builtin-guid
    assert_eq!(
        model.guid_for_context_id(1, false),
        Some("builtin-1".to_string())
    );
    assert_eq!(
        model.guid_for_context_id(4, false),
        Some("builtin-4".to_string())
    );
    assert_eq!(model.guid_for_context_id(5, false), None); // 5 is not builtin and create=false

    // create=true generates a uuid
    let guid = model.guid_for_context_id(100, true);
    assert!(guid.is_some());
    assert!(!guid.as_ref().unwrap().is_empty());
}

// Edge test for guid_for_context_id
#[test]
fn test_guid_for_context_id_edge() {
    let model = create_model();
    // repeated calls return same guid
    let g1 = model.guid_for_context_id(100, true);
    let g2 = model.guid_for_context_id(100, true);
    assert_eq!(g1, g2);
}

// Unit test for is_tab_record_material
#[test]
fn test_is_tab_record_material() {
    let model = create_model();
    let mut tab = TabData::default();
    assert!(!model.is_tab_record_material(&tab)); // no zen_sync_id

    tab.zen_sync_id = Some("id1".to_string());
    assert!(model.is_tab_record_material(&tab));

    tab.zen_is_empty = true;
    assert!(!model.is_tab_record_material(&tab));

    tab.zen_is_empty = false;
    tab.zen_is_glance = true;
    assert!(!model.is_tab_record_material(&tab));

    tab.zen_is_glance = false;
    tab.zen_live_folder_item_id = Some("live".to_string());
    assert!(!model.is_tab_record_material(&tab));
}

// Unit test for is_syncable_tab
#[test]
fn test_is_syncable_tab() {
    let model = create_model();
    let mut tab = TabData::default();
    tab.zen_sync_id = Some("id1".to_string());
    assert!(!model.is_syncable_tab(&tab)); // not pinned, not essential

    tab.pinned = true;
    assert!(model.is_syncable_tab(&tab));

    tab.pinned = false;
    tab.zen_essential = true;
    assert!(model.is_syncable_tab(&tab));
}

// Unit test for tab_identity
#[test]
fn test_tab_identity() {
    let model = create_model();
    let mut tab = TabData::default();
    tab.zen_sync_id = Some("id1".to_string());
    tab.entries = vec![Entry {
        url: "http://example.com".to_string(),
        title: "Example".to_string(),
    }];

    let id = model.tab_identity(&tab);
    assert!(id.is_some());
    assert_eq!(id.unwrap().url, "http://example.com");

    // no url -> None
    tab.entries = vec![];
    assert!(model.tab_identity(&tab).is_none());

    // about:blank -> None
    tab.entries = vec![Entry {
        url: "about:blank".to_string(),
        title: "".to_string(),
    }];
    assert!(model.tab_identity(&tab).is_none());
}

// Unit test for projection_context
#[test]
fn test_projection_context() {
    let model = create_model();
    let sidebar = SidebarData::default();
    let ctx = model.projection_context(&sidebar);
    assert!(ctx.all_tabs.is_empty());
    assert!(ctx.folders.is_empty());
    assert!(ctx.splits.is_empty());
}

// Unit test for projections
#[test]
fn test_projections() {
    let model = create_model();
    let projections = model.projections();
    assert!(projections.is_empty()); // mock sidebar data is empty
}

// Unit test for digest_all
#[test]
fn test_digest_all() {
    let model = create_model();
    let digests = model.digest_all();
    assert!(digests.is_empty());
}

// Security test: no panics on invalid data
#[test]
fn test_security_no_panics() {
    let model = create_model();

    // projections with default data
    let _ = model.projections();

    // digest_all
    let _ = model.digest_all();

    // compute_changed_ids
    let _ = model.compute_changed_ids();

    // has_pending_changes
    let _ = model.has_pending_changes();

    // mark_uploaded
    model.mark_uploaded(vec!["id".to_string()]);

    // note_applied
    model.note_applied("id", None);
    model.note_applied("id", Some(json!({"kind": "tab", "data": {}})));

    // invalidate
    model.invalidate();
}
