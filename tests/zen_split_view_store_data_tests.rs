// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B329 (2026-12-19): backs queue Q2881 storeDataForSessionStore
// (ZenViewSplitter.mjs:2451-2478) + Q2882 serializeNode
// (ZenViewSplitter.mjs:2452-2467). Ground truth: probe b329_probe.js
// 83/83 (cases St1-St7). Wire keys VERBATIM via serde (the sync-model
// camelCase precedent).
#![forbid(unsafe_code)]

use rewritten_rust::zen::split_view::{
    SerializedGroup, SerializedNode, SplitData, ZenViewSplitter,
};

fn splitter_with(data: Vec<SplitData>) -> ZenViewSplitter {
    let mut s = ZenViewSplitter::new();
    s.data = data;
    s
}

fn group(
    group_id: Option<&str>,
    grid_type: &str,
    layout_tree: Option<usize>,
    tabs: &[&str],
) -> SplitData {
    SplitData {
        group_id: group_id.map(|g| g.to_string()),
        tabs: tabs.iter().map(|t| t.to_string()).collect(),
        grid_type: grid_type.to_string(),
        layout_tree,
    }
}

// St1: splitter root with two leaf children — the full wire shape.
#[test]
fn store_data_splitter_root_two_leaves() {
    let mut s = ZenViewSplitter::new();
    let root = s.nodes.add_split("row", 100.0);
    let a = s.nodes.add_leaf("a".into(), 50.0);
    let b = s.nodes.add_leaf("b".into(), 50.0);
    s.nodes.add_child(root, a, false);
    s.nodes.add_child(root, b, false);
    s.data
        .push(group(Some("g0"), "grid", Some(root), &["a", "b"]));
    let out = s.store_data_for_session_store();
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].group_id.as_deref(), Some("g0"));
    assert_eq!(out[0].grid_type, "grid");
    assert_eq!(out[0].tabs, vec!["a", "b"]);
    assert_eq!(
        out[0].layout_tree,
        SerializedNode::Splitter {
            direction: "row".into(),
            size_in_parent: 100.0,
            children: vec![
                SerializedNode::Leaf {
                    tab_id: "a".into(),
                    size_in_parent: 50.0
                },
                SerializedNode::Leaf {
                    tab_id: "b".into(),
                    size_in_parent: 50.0
                },
            ],
        }
    );
}

// St2: leaf root — the leaf branch (:2453-2458).
#[test]
fn store_data_leaf_root() {
    let mut s = ZenViewSplitter::new();
    let solo = s.nodes.add_leaf("solo".into(), 100.0);
    s.data
        .push(group(Some("g1"), "vsep", Some(solo), &["solo"]));
    let out = s.store_data_for_session_store();
    assert_eq!(
        out[0].layout_tree,
        SerializedNode::Leaf {
            tab_id: "solo".into(),
            size_in_parent: 100.0
        }
    );
}

// St3: nested splitter — recursion through children (:2464).
#[test]
fn store_data_nested_splitter() {
    let mut s = ZenViewSplitter::new();
    let root = s.nodes.add_split("column", 100.0);
    let inner = s.nodes.add_split("row", 50.0);
    let x = s.nodes.add_leaf("x".into(), 50.0);
    let y = s.nodes.add_leaf("y".into(), 50.0);
    let z = s.nodes.add_leaf("z".into(), 50.0);
    s.nodes.add_child(inner, x, false);
    s.nodes.add_child(inner, y, false);
    s.nodes.add_child(root, inner, false);
    s.nodes.add_child(root, z, false);
    s.data.push(group(Some("g2"), "grid", Some(root), &[]));
    let out = s.store_data_for_session_store();
    let (root_dir, root_kids) = match &out[0].layout_tree {
        SerializedNode::Splitter {
            direction,
            children,
            ..
        } => (direction.as_str(), children),
        other => panic!("expected splitter, got {other:?}"),
    };
    assert_eq!(root_dir, "column");
    assert_eq!(root_kids.len(), 2);
    assert_eq!(
        root_kids[0],
        SerializedNode::Splitter {
            direction: "row".into(),
            size_in_parent: 50.0,
            children: vec![
                SerializedNode::Leaf {
                    tab_id: "x".into(),
                    size_in_parent: 50.0
                },
                SerializedNode::Leaf {
                    tab_id: "y".into(),
                    size_in_parent: 50.0
                },
            ],
        }
    );
    assert_eq!(
        root_kids[1],
        SerializedNode::Leaf {
            tab_id: "z".into(),
            size_in_parent: 50.0
        }
    );
}

// St4: empty _data → [].
#[test]
fn store_data_empty() {
    let s = splitter_with(vec![]);
    assert!(s.store_data_for_session_store().is_empty());
}

// St5: multiple groups preserve order.
#[test]
fn store_data_multi_group_order() {
    let mut s = ZenViewSplitter::new();
    let l0 = s.nodes.add_leaf("a".into(), 100.0);
    let l1 = s.nodes.add_leaf("b".into(), 100.0);
    s.data.push(group(Some("g0"), "grid", Some(l0), &["a"]));
    s.data.push(group(Some("g1"), "vsep", Some(l1), &["b"]));
    let out = s.store_data_for_session_store();
    assert_eq!(out[0].group_id.as_deref(), Some("g0"));
    assert_eq!(out[1].group_id.as_deref(), Some("g1"));
}

// St6: splitter with 0 children → children [].
#[test]
fn store_data_empty_children() {
    let mut s = ZenViewSplitter::new();
    let root = s.nodes.add_split("row", 100.0);
    s.data.push(group(Some("g3"), "grid", Some(root), &[]));
    let out = s.store_data_for_session_store();
    match &out[0].layout_tree {
        SerializedNode::Splitter { children, .. } => assert!(children.is_empty()),
        other => panic!("expected splitter, got {other:?}"),
    }
}

// St7: group_id None (createEmptySplit groups — JS undefined) — the
// serde skip drops the key from the wire; the struct keeps None.
#[test]
fn store_data_group_id_none_wire_skip() {
    let mut s = ZenViewSplitter::new();
    let solo = s.nodes.add_leaf("a".into(), 100.0);
    s.data.push(group(None, "grid", Some(solo), &["a"]));
    let out = s.store_data_for_session_store();
    assert_eq!(out[0].group_id, None);
    let json = serde_json::to_value(&out[0]).expect("serialize");
    assert!(json.get("groupId").is_none(), "undefined groupId must drop");
    assert_eq!(json.get("gridType").and_then(|v| v.as_str()), Some("grid"));
    assert_eq!(
        json.get("tabs").and_then(|v| v.as_array()).map(|a| a.len()),
        Some(1)
    );
}

// St8: wire keys VERBATIM (type/tabId/sizeInParent/direction/children/
// groupId/gridType/layoutTree/tabs — the sync-model camelCase precedent).
#[test]
fn store_data_wire_keys_verbatim() {
    let mut s = ZenViewSplitter::new();
    let root = s.nodes.add_split("row", 100.0);
    let a = s.nodes.add_leaf("a".into(), 50.0);
    s.nodes.add_child(root, a, false);
    s.data.push(group(Some("g0"), "grid", Some(root), &["a"]));
    let out = s.store_data_for_session_store();
    let json = serde_json::to_value(&out[0]).expect("serialize");
    let tree = json.get("layoutTree").expect("layoutTree key");
    assert_eq!(tree.get("type").and_then(|v| v.as_str()), Some("splitter"));
    assert_eq!(tree.get("direction").and_then(|v| v.as_str()), Some("row"));
    assert_eq!(
        tree.get("sizeInParent").and_then(|v| v.as_f64()),
        Some(100.0)
    );
    let children = tree
        .get("children")
        .and_then(|v| v.as_array())
        .expect("children");
    assert_eq!(
        children[0].get("type").and_then(|v| v.as_str()),
        Some("leaf")
    );
    assert_eq!(children[0].get("tabId").and_then(|v| v.as_str()), Some("a"));
    assert!(tree.get("sizeInParent").is_some());
    assert_eq!(json.get("groupId").and_then(|v| v.as_str()), Some("g0"));
}

// St9: tabs ride as ids (the Rust model stores ids — the JS
// `.map(tab => tab.id)` is a clone).
#[test]
fn store_data_tabs_are_ids() {
    let mut s = ZenViewSplitter::new();
    let l = s.nodes.add_leaf("t1".into(), 100.0);
    s.data
        .push(group(Some("g"), "grid", Some(l), &["t1", "t2"]));
    let out = s.store_data_for_session_store();
    assert_eq!(out[0].tabs, vec!["t1", "t2"]);
}

// St10: SerializedGroup/SerializedNode are Clone + Debug (carrier use).
#[test]
fn store_data_types_clone_debug() {
    let g = SerializedGroup {
        group_id: Some("g".into()),
        grid_type: "grid".into(),
        layout_tree: SerializedNode::Leaf {
            tab_id: "t".into(),
            size_in_parent: 1.0,
        },
        tabs: vec!["t".into()],
    };
    let cloned = g.clone();
    assert_eq!(cloned, g);
    assert!(format!("{g:?}").contains("SerializedGroup"));
}
