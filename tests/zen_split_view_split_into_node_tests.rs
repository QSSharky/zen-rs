// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B329 (2026-12-19): backs queue Q2834 splitIntoNode — original
// ZenViewSplitter.mjs:1078-1109. Ground truth: probe b329_probe.js
// 83/83 (cases I1-I8).
#![forbid(unsafe_code)]

use rewritten_rust::zen::split_view::{nodes::Node, SplitData, ZenViewSplitter};

fn row(s: &mut ZenViewSplitter, size: f32) -> (usize, usize, f32) {
    // row split with one leaf child "a" appended → (parent, a, a_size)
    let p = s.nodes.add_split("row", 100.0);
    let a = s.nodes.add_leaf("a".into(), size);
    s.nodes.add_child(p, a, false);
    (p, a, size)
}

fn dir_of(s: &ZenViewSplitter, idx: usize) -> Option<&str> {
    s.nodes.nodes[idx].direction()
}

// I1: side=left, same direction (row) → reuse parent; sizes split;
// insert at index 0 + splitPosition 0.
#[test]
fn split_into_node_left_same_direction() {
    let mut s = ZenViewSplitter::new();
    let (p, a, _) = row(&mut s, 60.0);
    let ins = s.nodes.add_leaf("b".into(), 0.0);
    s.split_into_node(a, ins, "left", 0.5);
    assert_eq!(s.nodes.nodes[a].size_in_parent(), 30.0); // (1-0.5)*60
    assert_eq!(s.nodes.nodes[ins].size_in_parent(), 30.0); // 60*0.5
    assert_eq!(s.nodes.nodes[p].children_indices(), vec![ins, a]);
    assert_eq!(s.nodes.nodes[ins].parent(), Some(p));
}

// I2: side=top → column vs row parent mismatch → NEW split node;
// addChild unshifts [a], splice(0+0) → [ins, a]; sizes 75/25.
#[test]
fn split_into_node_top_mismatch_new_split() {
    let mut s = ZenViewSplitter::new();
    let (p, a, _) = row(&mut s, 60.0);
    let ins = s.nodes.add_leaf("b".into(), 0.0);
    s.split_into_node(a, ins, "top", 0.25);
    let new_parent = s.nodes.nodes[p].children_indices()[0];
    assert_eq!(dir_of(&s, new_parent), Some("column"));
    assert_eq!(s.nodes.nodes[new_parent].size_in_parent(), 60.0); // at creation
    assert_eq!(s.nodes.nodes[new_parent].children_indices(), vec![ins, a]);
    assert_eq!(s.nodes.nodes[a].size_in_parent(), 75.0); // (1-0.25)*100
    assert_eq!(s.nodes.nodes[ins].size_in_parent(), 25.0); // 100*0.25
    assert_eq!(s.nodes.nodes[new_parent].parent(), Some(p));
}

// I3: side=right → row (match), splitPosition 1 → insert AFTER a.
#[test]
fn split_into_node_right_position_one() {
    let mut s = ZenViewSplitter::new();
    let (p, a, _) = row(&mut s, 60.0);
    let ins = s.nodes.add_leaf("b".into(), 0.0);
    s.split_into_node(a, ins, "right", 0.5);
    assert_eq!(s.nodes.nodes[p].children_indices(), vec![a, ins]);
}

// I4: side=bottom, column parent → match, splitPosition 1.
#[test]
fn split_into_node_bottom_column_match() {
    let mut s = ZenViewSplitter::new();
    let p = s.nodes.add_split("column", 100.0);
    let a = s.nodes.add_leaf("a".into(), 80.0);
    s.nodes.add_child(p, a, false);
    let ins = s.nodes.add_leaf("b".into(), 0.0);
    s.split_into_node(a, ins, "bottom", 0.5);
    assert_eq!(s.nodes.nodes[p].children_indices(), vec![a, ins]);
    assert_eq!(s.nodes.nodes[a].size_in_parent(), 40.0); // (1-0.5)*80
}

// I5: existing siblings — insert at the node's index + splitPosition.
#[test]
fn split_into_node_sibling_index() {
    let mut s = ZenViewSplitter::new();
    let p = s.nodes.add_split("row", 100.0);
    let a = s.nodes.add_leaf("a".into(), 20.0);
    let b = s.nodes.add_leaf("b".into(), 30.0);
    s.nodes.add_child(p, a, false);
    s.nodes.add_child(p, b, false);
    let ins = s.nodes.add_leaf("c".into(), 0.0);
    s.split_into_node(b, ins, "left", 0.5); // index 1 + 0
    assert_eq!(s.nodes.nodes[p].children_indices(), vec![a, ins, b]);
    assert_eq!(s.nodes.nodes[b].size_in_parent(), 15.0); // (1-0.5)*30
}

// I6: PARENTLESS root → the viewData branch replaces the owning
// group's layoutTree (:1094-1095).
#[test]
fn split_into_node_root_viewdata_branch() {
    let mut s = ZenViewSplitter::new();
    let root = s.nodes.add_split("row", 100.0);
    let a = s.nodes.add_leaf("a".into(), 100.0);
    s.nodes.add_child(root, a, false);
    s.data.push(SplitData {
        group_id: Some("g0".into()),
        tabs: vec![],
        grid_type: "grid".into(),
        layout_tree: Some(root),
    });
    let ins = s.nodes.add_leaf("b".into(), 0.0);
    s.split_into_node(root, ins, "left", 0.5);
    let new_tree = s.data[0].layout_tree.expect("layout tree replaced");
    assert_ne!(new_tree, root);
    assert_eq!(dir_of(&s, new_tree), Some("row"));
    assert_eq!(s.nodes.nodes[new_tree].size_in_parent(), 100.0);
    // addChild unshifts root → [root]; splice(0+0, ins) → [ins, root]
    assert_eq!(s.nodes.nodes[new_tree].children_indices(), vec![ins, root]);
}

// I7: the new split inherits the old parent link.
#[test]
fn split_into_node_new_parent_link() {
    let mut s = ZenViewSplitter::new();
    let (p, a, _) = row(&mut s, 60.0);
    let ins = s.nodes.add_leaf("b".into(), 0.0);
    s.split_into_node(a, ins, "top", 0.5);
    let new_parent = s.nodes.nodes[p].children_indices()[0];
    assert_eq!(s.nodes.nodes[new_parent].parent(), Some(p));
    assert_eq!(dir_of(&s, new_parent), Some("column"));
}

// I8: left with two preceding siblings — insert before the node at
// its index (2 + 0).
#[test]
fn split_into_node_left_with_siblings() {
    let mut s = ZenViewSplitter::new();
    let p = s.nodes.add_split("row", 100.0);
    let x0 = s.nodes.add_leaf("a".into(), 10.0);
    let x1 = s.nodes.add_leaf("b".into(), 20.0);
    let x2 = s.nodes.add_leaf("c".into(), 30.0);
    s.nodes.add_child(p, x0, false);
    s.nodes.add_child(p, x1, false);
    s.nodes.add_child(p, x2, false);
    let ins = s.nodes.add_leaf("d".into(), 0.0);
    s.split_into_node(x2, ins, "left", 0.5);
    assert_eq!(s.nodes.nodes[p].children_indices(), vec![x0, x1, ins, x2]);
}

// QUIRK 2: a parent WITHOUT direction (leaf parent — pathological; in
// the JS original `node.parent._children.indexOf` on a leaf THROWS a
// TypeError since a leaf has no `_children`) takes the NEW-split
// branch (`?.direction` undefined is-not-equal splitDirection). The port skips
// the children-replacement gracefully (a leaf has no children vec);
// the new split is still created and takes the node (addChild
// re-parents it). Unreachable in a real tree (children live on splits).
#[test]
fn split_into_node_leaf_parent_takes_new_branch() {
    let mut s = ZenViewSplitter::new();
    let leaf_parent = s.nodes.add_leaf("p".into(), 100.0);
    let a = s.nodes.add_leaf("a".into(), 60.0);
    s.nodes.nodes[a].set_parent(Some(leaf_parent));
    let ins = s.nodes.add_leaf("b".into(), 0.0);
    s.split_into_node(a, ins, "left", 0.5);
    let new_parent = s.nodes.nodes[a].parent().expect("node re-parented");
    assert_ne!(new_parent, leaf_parent);
    assert_eq!(dir_of(&s, new_parent), Some("row"));
    assert_eq!(s.nodes.nodes[new_parent].parent(), Some(leaf_parent));
    assert_eq!(s.nodes.nodes[new_parent].children_indices(), vec![ins, a]);
}

// sizeOfInsertedNode = 0 → the node keeps its size, the insert gets 0.
#[test]
fn split_into_node_zero_insert_size() {
    let mut s = ZenViewSplitter::new();
    let (p, a, _) = row(&mut s, 60.0);
    let ins = s.nodes.add_leaf("b".into(), 0.0);
    s.split_into_node(a, ins, "left", 0.0);
    assert_eq!(s.nodes.nodes[a].size_in_parent(), 60.0); // (1-0)*60
    assert_eq!(s.nodes.nodes[ins].size_in_parent(), 0.0); // 60*0
    let _ = p;
}
