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

// ---- P4 RETRO split-view: per-branch tests for applyGridLayout ----
// Host: src/zen/split_view/nodes.rs ZenViewSplitterNodes::apply_grid_layout
// (:181). Branches from ZenViewSplitter.mjs applyGridLayout (:1769-1819):
// the missing-positionToRoot default, the leaf early return, the per-child
// positionToRoot computation, the column-vs-row offset accumulation and
// the clean-room out-of-bounds child guard (JS has no such guard).

// Branch: nested split inside a row root — the child column gets scaled
// ratios and its leaves stack inside the child's band.
#[test]
fn branch_apply_grid_layout_nested_split() {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("row", 100.0);
    let column = n.add_split("column", 50.0);
    let x = n.add_leaf("x".to_string(), 50.0);
    let y = n.add_leaf("y".to_string(), 50.0);
    n.set_children(column, vec![x, y]);
    n.set_children(root, vec![column]);
    n.apply_grid_layout(root);
    // column occupies the left half of the root
    let cpos = n.nodes[column].position_to_root();
    assert!((cpos.left - 0.0).abs() < 1e-6);
    assert!((cpos.right - 50.0).abs() < 1e-6);
    // x: full height of the band (ratio 1 vertically, 0.5 horizontally)
    let xpos = n.nodes[x].position_to_root();
    assert!((xpos.top - 0.0).abs() < 1e-6);
    assert!((xpos.right - 50.0).abs() < 1e-6);
    assert!((xpos.bottom - 50.0).abs() < 1e-6);
    // y stacks below x inside the same band
    let ypos = n.nodes[y].position_to_root();
    assert!((ypos.top - 50.0).abs() < 1e-6);
    assert!((ypos.bottom - 0.0).abs() < 1e-6);
}

// Branch (clean-room guard): a child index beyond the node vector is
// skipped (JS would throw; the Rust core `continue`s).
#[test]
fn branch_apply_grid_layout_child_oob_skipped() {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("row", 100.0);
    let a = n.add_leaf("a".to_string(), 50.0);
    n.set_children(root, vec![a]);
    if let Node::Split(sp) = &mut n.nodes[root] {
        sp.children.push(999); // corrupted tree; only the guard can save it
    }
    n.apply_grid_layout(root); // no panic
    let apos = n.nodes[a].position_to_root();
    assert!((apos.left - 0.0).abs() < 1e-6);
}

// Branch: a root with a preset non-zero position scales the root-to-node
// ratios ((100 - right - left)/100).
#[test]
fn branch_apply_grid_layout_root_preset_position() {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("row", 100.0);
    let a = n.add_leaf("a".to_string(), 50.0);
    let b = n.add_leaf("b".to_string(), 50.0);
    n.set_children(root, vec![a, b]);
    n.nodes[root].set_position_to_root(PositionToRoot {
        top: 0.0,
        bottom: 0.0,
        left: 20.0,
        right: 20.0,
    });
    n.apply_grid_layout(root);
    // width ratio = (100-20-20)/100 = 0.6; child a: width 50 -> right 50
    let apos = n.nodes[a].position_to_root();
    assert!((apos.left - 20.0).abs() < 1e-6);
    assert!((apos.right - 50.0).abs() < 1e-6);
    let bpos = n.nodes[b].position_to_root();
    assert!((bpos.left - 50.0).abs() < 1e-6);
}

// Branch: calling the layout twice is stable — the all-zero position
// default re-initializes identically and children recompute the same way.
#[test]
fn branch_apply_grid_layout_idempotent() {
    let (mut n, root) = root_row_two();
    n.apply_grid_layout(root);
    let first = n.nodes[2].position_to_root();
    n.apply_grid_layout(root);
    let second = n.nodes[2].position_to_root();
    assert!((first.left - second.left).abs() < 1e-6);
    assert!((first.right - second.right).abs() < 1e-6);
}

// Branch: column root nesting — the inner column child keeps the full
// width and its leaves stack vertically with ratio-1 bands.
#[test]
fn branch_apply_grid_layout_column_nested() {
    let mut n = ZenViewSplitterNodes::new();
    let root = n.add_split("column", 100.0);
    let inner = n.add_split("column", 100.0);
    let x = n.add_leaf("x".to_string(), 50.0);
    let y = n.add_leaf("y".to_string(), 50.0);
    n.set_children(inner, vec![x, y]);
    n.set_children(root, vec![inner]);
    n.apply_grid_layout(root);
    let inner_pos = n.nodes[inner].position_to_root();
    assert!((inner_pos.left - 0.0).abs() < 1e-6);
    assert!((inner_pos.right - 0.0).abs() < 1e-6);
    let ypos = n.nodes[y].position_to_root();
    assert!((ypos.top - 50.0).abs() < 1e-6);
    assert!((ypos.bottom - 0.0).abs() < 1e-6);
}
