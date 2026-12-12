/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::split_view::nodes::{Node, PositionToRoot, ZenViewSplitterNodes};

fn root_row_two() -> (ZenViewSplitterNodes, usize) {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("row", 100.0);
    let a = n.add_leaf("a".to_string(), 50.0);
    let b = n.add_leaf("b".to_string(), 50.0);
    n.set_children(root, vec![a, b]);
    (n, root)
}

// Unit: root position 0,0,0,0; children computed
#[test]
fn test_apply_grid_layout_row_two() {
    let (mut n, root) = root_row_two();
    n.apply_grid_layout(root);
    let rpos = n.nodes[root].position_to_root();
    assert!((rpos.top - 0.0).abs() < 1e-6);
    assert!((rpos.left - 0.0).abs() < 1e-6);
    assert!((rpos.right - 0.0).abs() < 1e-6);
    assert!((rpos.bottom - 0.0).abs() < 1e-6);

    // child a
    let a_pos = n.nodes[1].position_to_root();
    assert!((a_pos.top - 0.0).abs() < 1e-6);
    assert!((a_pos.left - 0.0).abs() < 1e-6);
    assert!((a_pos.right - 50.0).abs() < 1e-6);
    assert!((a_pos.bottom - 0.0).abs() < 1e-6);
    // child b
    let b_pos = n.nodes[2].position_to_root();
    assert!((b_pos.left - 50.0).abs() < 1e-6);
    assert!((b_pos.right - 0.0).abs() < 1e-6);
}

// Unit: column direction updates topOffset
#[test]
fn test_apply_grid_layout_column() {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("column", 100.0);
    let a = n.add_leaf("a".to_string(), 50.0);
    let b = n.add_leaf("b".to_string(), 50.0);
    n.set_children(root, vec![a, b]);
    n.apply_grid_layout(root);
    let a_pos = n.nodes[1].position_to_root();
    assert!((a_pos.bottom - 50.0).abs() < 1e-6);
    let b_pos = n.nodes[2].position_to_root();
    assert!((b_pos.top - 50.0).abs() < 1e-6);
}

// Edge: leaf node no children
#[test]
fn test_apply_grid_layout_leaf() {
    let mut n = ZenViewSplitterNodes::new();
    let leaf = n.add_leaf("x".to_string(), 100.0);
    n.apply_grid_layout(leaf);
    let pos = n.nodes[leaf].position_to_root();
    assert!((pos.left - 0.0).abs() < 1e-6);
}

// Security: out-of-bounds no panic
#[test]
fn test_apply_grid_layout_oob() {
    let mut n = ZenViewSplitterNodes::new();
    n.apply_grid_layout(999); // no panic
}

// Security: inert payload
#[test]
fn test_apply_grid_layout_security_inert() {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("row", 100.0);
    let a = n.add_leaf("<script>alert(1)</script>".to_string(), 50.0);
    let b = n.add_leaf("javascript:alert(1)".to_string(), 50.0);
    n.set_children(root, vec![a, b]);
    n.apply_grid_layout(root); // no execution; no panic
    match &n.nodes[a] {
        Node::Leaf(_) => {}
        _ => panic!(),
    }
}
