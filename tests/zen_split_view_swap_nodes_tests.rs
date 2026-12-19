// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B329 (2026-12-19): backs queue Q2833 swapNodes — original
// ZenViewSplitter.mjs:1060-1071. Ground truth: probe b329_probe.js
// 83/83 (cases S1-S7).
#![forbid(unsafe_code)]

use rewritten_rust::zen::split_view::ZenViewSplitter;

/// Row split with `n` leaf children appended (order preserved).
fn row_with_leaves(sizes: &[f32]) -> (ZenViewSplitter, usize, Vec<usize>) {
    let mut s = ZenViewSplitter::new();
    let p = s.nodes.add_split("row", 100.0);
    let mut kids = Vec::new();
    for (i, &size) in sizes.iter().enumerate() {
        let tab = format!("n{i}");
        let idx = s.nodes.add_leaf(tab, size);
        s.nodes.add_child(p, idx, false); // append — order intuitive
        kids.push(idx);
    }
    (s, p, kids)
}

fn ids(s: &ZenViewSplitter, parent: usize) -> Vec<String> {
    s.nodes.nodes[parent]
        .children_indices()
        .iter()
        .map(|&c| match &s.nodes.nodes[c] {
            rewritten_rust::zen::split_view::nodes::Node::Leaf(l) => {
                l.tab.clone().unwrap_or_default()
            }
            rewritten_rust::zen::split_view::nodes::Node::Split(sp) => sp.direction.clone(),
        })
        .collect()
}

// S1: two leaves, same parent — sizes AND positions swap.
#[test]
fn swap_nodes_same_parent_sizes_and_positions() {
    let (mut s, p, kids) = row_with_leaves(&[30.0, 70.0]);
    s.swap_nodes(kids[0], kids[1]);
    assert_eq!(s.nodes.nodes[kids[0]].size_in_parent(), 70.0);
    assert_eq!(s.nodes.nodes[kids[1]].size_in_parent(), 30.0);
    assert_eq!(ids(&s, p), vec!["n1", "n0"]);
    assert_eq!(s.nodes.nodes[kids[0]].parent(), Some(p));
    assert_eq!(s.nodes.nodes[kids[1]].parent(), Some(p));
}

// S2: different parents — the parent fields swap, positions follow.
#[test]
fn swap_nodes_different_parents() {
    let mut s = ZenViewSplitter::new();
    let pa = s.nodes.add_split("row", 100.0);
    let pb = s.nodes.add_split("column", 100.0);
    let a = s.nodes.add_leaf("a".into(), 50.0);
    let b = s.nodes.add_leaf("b".into(), 50.0);
    s.nodes.add_child(pa, a, false);
    s.nodes.add_child(pb, b, false);
    s.swap_nodes(a, b);
    assert_eq!(s.nodes.nodes[a].parent(), Some(pb));
    assert_eq!(s.nodes.nodes[b].parent(), Some(pa));
    assert_eq!(ids(&s, pa), vec!["b"]);
    assert_eq!(ids(&s, pb), vec!["a"]);
}

// S3: non-adjacent swap (0-2 of 3) — the sequential-assign quirk:
// [x,y,z] → children[0]=z → [z,y,z] → children[2]=x → [z,y,x].
#[test]
fn swap_nodes_non_adjacent_quirk() {
    let (mut s, p, kids) = row_with_leaves(&[10.0, 20.0, 30.0]);
    s.swap_nodes(kids[0], kids[2]);
    assert_eq!(ids(&s, p), vec!["n2", "n1", "n0"]);
}

// S4: equal sizes — the size swap is a no-op, positions still swap.
#[test]
fn swap_nodes_equal_sizes() {
    let (mut s, p, kids) = row_with_leaves(&[50.0, 50.0]);
    s.swap_nodes(kids[0], kids[1]);
    assert_eq!(s.nodes.nodes[kids[0]].size_in_parent(), 50.0);
    assert_eq!(s.nodes.nodes[kids[1]].size_in_parent(), 50.0);
    assert_eq!(ids(&s, p), vec!["n1", "n0"]);
}

// S5: three children — the middle stays.
#[test]
fn swap_nodes_middle_stays() {
    let (mut s, p, kids) = row_with_leaves(&[1.0, 2.0, 3.0]);
    s.swap_nodes(kids[0], kids[2]);
    assert_eq!(ids(&s, p), vec!["n2", "n1", "n0"]);
    // sizes follow their nodes (the size swap is per-NODE, not per-slot)
    assert_eq!(s.nodes.nodes[kids[0]].size_in_parent(), 3.0);
    assert_eq!(s.nodes.nodes[kids[2]].size_in_parent(), 1.0);
}

// S6: split nodes as participants — direction fields are untouched.
#[test]
fn swap_nodes_split_participants_direction_kept() {
    let mut s = ZenViewSplitter::new();
    let p = s.nodes.add_split("row", 100.0);
    let s1 = s.nodes.add_split("column", 40.0);
    let s2 = s.nodes.add_split("row", 60.0);
    s.nodes.add_child(p, s1, false);
    s.nodes.add_child(p, s2, false);
    s.swap_nodes(s1, s2);
    assert_eq!(s.nodes.nodes[s1].direction(), Some("column"));
    assert_eq!(s.nodes.nodes[s2].direction(), Some("row"));
    assert_eq!(ids(&s, p), vec!["row", "column"]); // [s2, s1]
}

// S7: adjacent middle+last swap — [q1,q2,q3] → [q1,q3,q2].
#[test]
fn swap_nodes_adjacent() {
    let (mut s, p, kids) = row_with_leaves(&[1.0, 2.0, 3.0]);
    s.swap_nodes(kids[1], kids[2]);
    assert_eq!(ids(&s, p), vec!["n0", "n2", "n1"]);
}

// S8: same-parent 3-element — the final vec is consistent (set_children
// ran once for the shared parent; all parent links point at it).
#[test]
fn swap_nodes_shared_parent_links_consistent() {
    let (mut s, p, kids) = row_with_leaves(&[5.0, 6.0, 7.0]);
    s.swap_nodes(kids[0], kids[2]);
    for &k in &kids {
        assert_eq!(s.nodes.nodes[k].parent(), Some(p));
    }
    assert_eq!(ids(&s, p), vec!["n2", "n1", "n0"]);
}

// S9: cross-parent swap — each node's parent is the OTHER's old parent.
#[test]
fn swap_nodes_cross_parent_final_state() {
    let mut s = ZenViewSplitter::new();
    let pa = s.nodes.add_split("row", 100.0);
    let pb = s.nodes.add_split("row", 100.0);
    let a = s.nodes.add_leaf("a".into(), 10.0);
    let b = s.nodes.add_leaf("b".into(), 90.0);
    s.nodes.add_child(pa, a, false);
    s.nodes.add_child(pb, b, false);
    s.swap_nodes(a, b);
    // sizes swapped too (the _swapField("sizeInParent") leg)
    assert_eq!(s.nodes.nodes[a].size_in_parent(), 90.0);
    assert_eq!(s.nodes.nodes[b].size_in_parent(), 10.0);
    assert_eq!(s.nodes.nodes[a].parent(), Some(pb));
    assert_eq!(s.nodes.nodes[b].parent(), Some(pa));
    assert_eq!(s.nodes.nodes[pa].children_indices(), vec![b]);
    assert_eq!(s.nodes.nodes[pb].children_indices(), vec![a]);
}
