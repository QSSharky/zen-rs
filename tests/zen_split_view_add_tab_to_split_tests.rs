// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B329 (2026-12-19): backs queue Q2854 addTabToSplit — original
// ZenViewSplitter.mjs:1570-1575. Ground truth: probe b329_probe.js
// 83/83 (cases A1-A7). MODEL: arena sizes are f32 (JS float64) —
// expectations pin the f32 expression results.
#![forbid(unsafe_code)]

use rewritten_rust::zen::split_view::{nodes::Node, ZenViewSplitter};

fn split_with_leaves(sizes: &[f32]) -> (ZenViewSplitter, usize, Vec<usize>) {
    let mut s = ZenViewSplitter::new();
    let p = s.nodes.add_split("row", 100.0);
    let mut kids = Vec::new();
    for (i, &size) in sizes.iter().enumerate() {
        let idx = s.nodes.add_leaf(format!("n{i}"), size);
        s.nodes.add_child(p, idx, false);
        kids.push(idx);
    }
    (s, p, kids)
}

fn tab_of(s: &ZenViewSplitter, idx: usize) -> String {
    match &s.nodes.nodes[idx] {
        Node::Leaf(l) => l.tab.clone().unwrap_or_default(),
        Node::Split(sp) => sp.direction.clone(),
    }
}

fn size_of(s: &ZenViewSplitter, idx: usize) -> f32 {
    s.nodes.nodes[idx].size_in_parent()
}

// A1: 1 child (100) → reduce = 1/2; child 50; leaf (1-0.5)*100 = 50;
// prepend default true → unshift.
#[test]
fn add_tab_to_split_one_child_prepend() {
    let (mut s, p, kids) = split_with_leaves(&[100.0]);
    s.add_tab_to_split("b".into(), p, true);
    assert_eq!(size_of(&s, kids[0]), 50.0);
    let kids_now = s.nodes.nodes[p].children_indices();
    assert_eq!(kids_now.len(), 2);
    assert_eq!(tab_of(&s, kids_now[0]), "b"); // unshift — leaf first
    assert_eq!(size_of(&s, kids_now[0]), 50.0); // (1-0.5)*100
    assert_eq!(s.nodes.nodes[kids_now[0]].parent(), Some(p));
}

// A2: 2 children → reduce = 2/3; each scaled by the f32 expression.
#[test]
fn add_tab_to_split_two_children_reduce_two_thirds() {
    let (mut s, p, kids) = split_with_leaves(&[90.0, 90.0]);
    s.add_tab_to_split("c".into(), p, true);
    let expect = 90.0_f32 * (2.0_f32 / 3.0_f32);
    assert_eq!(size_of(&s, kids[0]), expect);
    assert_eq!(size_of(&s, kids[1]), expect);
    let leaf_size = (1.0_f32 - 2.0_f32 / 3.0_f32) * 100.0_f32;
    let kids_now = s.nodes.nodes[p].children_indices();
    assert_eq!(size_of(&s, kids_now[0]), leaf_size);
}

// A3: 0 children → reduce = 0/1 = 0; the leaf takes 100.
#[test]
fn add_tab_to_split_no_children() {
    let (mut s, p, _) = split_with_leaves(&[]);
    s.add_tab_to_split("a".into(), p, true);
    let kids_now = s.nodes.nodes[p].children_indices();
    assert_eq!(kids_now.len(), 1);
    assert_eq!(size_of(&s, kids_now[0]), 100.0); // (1-0)*100
    assert_eq!(tab_of(&s, kids_now[0]), "a");
}

// A4: prepend=false → the leaf is appended.
#[test]
fn add_tab_to_split_append() {
    let (mut s, p, kids) = split_with_leaves(&[100.0]);
    s.add_tab_to_split("b".into(), p, false);
    assert_eq!(size_of(&s, kids[0]), 50.0);
    let kids_now = s.nodes.nodes[p].children_indices();
    assert_eq!(kids_now, vec![kids[0], kids_now[1]]); // a stays first
    assert_eq!(tab_of(&s, kids_now[1]), "b");
}

// A5: existing children scale BEFORE the leaf — the leaf is NOT scaled.
#[test]
fn add_tab_to_split_leaf_not_scaled() {
    let (mut s, p, _) = split_with_leaves(&[60.0]);
    s.add_tab_to_split("b".into(), p, true);
    let kids_now = s.nodes.nodes[p].children_indices();
    // leaf = (1-0.5)*100 = 50 — NOT 25 (which would be 50*0.5)
    assert_eq!(size_of(&s, kids_now[0]), 50.0);
}

// A6: 3 children → reduce = 3/4; 80*3/4 = 60 exact; leaf 25.
#[test]
fn add_tab_to_split_three_children() {
    let (mut s, p, kids) = split_with_leaves(&[80.0, 80.0, 80.0]);
    s.add_tab_to_split("d".into(), p, true);
    assert_eq!(size_of(&s, kids[0]), 60.0);
    assert_eq!(size_of(&s, kids[1]), 60.0);
    assert_eq!(size_of(&s, kids[2]), 60.0);
    let kids_now = s.nodes.nodes[p].children_indices();
    assert_eq!(size_of(&s, kids_now[0]), 25.0); // (1-0.75)*100
}

// A7: the tab handle rides VERBATIM onto the leaf node.
#[test]
fn add_tab_to_split_tab_verbatim() {
    let (mut s, p, _) = split_with_leaves(&[]);
    s.add_tab_to_split("tab-42".into(), p, true);
    let kids_now = s.nodes.nodes[p].children_indices();
    assert_eq!(tab_of(&s, kids_now[0]), "tab-42");
}

// A8: the existing children keep their ORDER (scaling does not reorder).
#[test]
fn add_tab_to_split_existing_order_kept() {
    let (mut s, p, kids) = split_with_leaves(&[10.0, 20.0, 30.0]);
    s.add_tab_to_split("new".into(), p, false);
    let kids_now = s.nodes.nodes[p].children_indices();
    assert_eq!(kids_now[..3], *kids); // a, b, c keep order
    assert_eq!(tab_of(&s, kids_now[3]), "new");
}

// A9: the new leaf's parent link points at the split node.
#[test]
fn add_tab_to_split_leaf_parent_link() {
    let (mut s, p, _) = split_with_leaves(&[100.0]);
    s.add_tab_to_split("b".into(), p, true);
    let kids_now = s.nodes.nodes[p].children_indices();
    assert_eq!(s.nodes.nodes[kids_now[0]].parent(), Some(p));
    assert_eq!(s.nodes.nodes[kids_now[1]].parent(), Some(p));
}
