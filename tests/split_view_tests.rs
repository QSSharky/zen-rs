/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::split_view::nodes::{Node, ZenViewSplitterNodes};
use rewritten_rust::zen::split_view::{SplitData, ZenViewSplitter};

// Unit test: calculate_layout_tree vsep
#[test]
fn test_calculate_layout_tree_vsep() {
    let mut splitter = ZenViewSplitter::new();
    let tabs = vec!["a".to_string(), "b".to_string()];
    let root = splitter.calculate_layout_tree(tabs, "vsep");
    assert!(root.is_some());
    let root_idx = root.unwrap();
    match &splitter.nodes.nodes[root_idx] {
        Node::Split(s) => {
            assert_eq!(s.direction, "row");
            assert_eq!(s.children.len(), 2);
        }
        _ => panic!("expected split"),
    }
}

// Unit test: calculate_layout_tree hsep
#[test]
fn test_calculate_layout_tree_hsep() {
    let mut splitter = ZenViewSplitter::new();
    let tabs = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    let root = splitter.calculate_layout_tree(tabs, "hsep");
    assert!(root.is_some());
    let root_idx = root.unwrap();
    match &splitter.nodes.nodes[root_idx] {
        Node::Split(s) => {
            assert_eq!(s.direction, "column");
            assert_eq!(s.children.len(), 3);
        }
        _ => panic!("expected split"),
    }
}

// Unit test: calculate_layout_tree grid
#[test]
fn test_calculate_layout_tree_grid() {
    let mut splitter = ZenViewSplitter::new();
    let tabs = vec![
        "a".to_string(),
        "b".to_string(),
        "c".to_string(),
        "d".to_string(),
    ];
    let root = splitter.calculate_layout_tree(tabs, "grid");
    assert!(root.is_some());
    let root_idx = root.unwrap();
    match &splitter.nodes.nodes[root_idx] {
        Node::Split(s) => {
            assert_eq!(s.direction, "row");
            assert_eq!(s.children.len(), 2); // 2 columns
        }
        _ => panic!("expected split"),
    }
}

// Edge test: grid with 2 tabs uses vsep branch
#[test]
fn test_calculate_layout_tree_grid_2_tabs() {
    let mut splitter = ZenViewSplitter::new();
    let tabs = vec!["a".to_string(), "b".to_string()];
    let root = splitter.calculate_layout_tree(tabs, "grid");
    assert!(root.is_some());
    let root_idx = root.unwrap();
    match &splitter.nodes.nodes[root_idx] {
        Node::Split(s) => {
            assert_eq!(s.direction, "row");
            assert_eq!(s.children.len(), 2);
        }
        _ => panic!("expected split"),
    }
}

// Edge test: grid with odd number of tabs
#[test]
fn test_calculate_layout_tree_grid_odd() {
    let mut splitter = ZenViewSplitter::new();
    let tabs = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    let root = splitter.calculate_layout_tree(tabs, "grid");
    assert!(root.is_some());
    let root_idx = root.unwrap();
    match &splitter.nodes.nodes[root_idx] {
        Node::Split(s) => {
            assert_eq!(s.children.len(), 2); // 1 column + 1 leaf
        }
        _ => panic!("expected split"),
    }
}

// Edge test: unknown grid type returns None
#[test]
fn test_calculate_layout_tree_unknown() {
    let mut splitter = ZenViewSplitter::new();
    let tabs = vec!["a".to_string()];
    let root = splitter.calculate_layout_tree(tabs, "unknown");
    assert!(root.is_none());
}

// Security test: no panic on empty tabs
#[test]
fn test_calculate_layout_tree_empty_tabs() {
    let mut splitter = ZenViewSplitter::new();
    let tabs = vec![];
    let root = splitter.calculate_layout_tree(tabs, "vsep");
    assert!(root.is_some());
    let root = splitter.calculate_layout_tree(vec![], "hsep");
    assert!(root.is_some());
    let root = splitter.calculate_layout_tree(vec![], "grid");
    assert!(root.is_some());
}

// Unit test: create_empty_split right
#[test]
fn test_create_empty_split_right() {
    let mut splitter = ZenViewSplitter::new();
    splitter.selected_tab = Some("tab1".to_string());
    splitter.empty_tab = Some("empty".to_string());
    splitter.create_empty_split("right");
    assert_eq!(splitter.data.len(), 1);
    let data = &splitter.data[0];
    assert_eq!(data.grid_type, "vsep");
    assert_eq!(data.tabs, vec!["tab1".to_string(), "empty".to_string()]);
}

// Unit test: create_empty_split left
#[test]
fn test_create_empty_split_left() {
    let mut splitter = ZenViewSplitter::new();
    splitter.selected_tab = Some("tab1".to_string());
    splitter.empty_tab = Some("empty".to_string());
    splitter.create_empty_split("left");
    assert_eq!(splitter.data.len(), 1);
    let data = &splitter.data[0];
    assert_eq!(data.grid_type, "vsep");
    assert_eq!(data.tabs, vec!["empty".to_string(), "tab1".to_string()]);
}

// Unit test: create_empty_split top
#[test]
fn test_create_empty_split_top() {
    let mut splitter = ZenViewSplitter::new();
    splitter.selected_tab = Some("tab1".to_string());
    splitter.empty_tab = Some("empty".to_string());
    splitter.create_empty_split("top");
    assert_eq!(splitter.data[0].grid_type, "hsep");
    assert_eq!(
        splitter.data[0].tabs,
        vec!["empty".to_string(), "tab1".to_string()]
    );
}

// Unit test: create_empty_split bottom
#[test]
fn test_create_empty_split_bottom() {
    let mut splitter = ZenViewSplitter::new();
    splitter.selected_tab = Some("tab1".to_string());
    splitter.empty_tab = Some("empty".to_string());
    splitter.create_empty_split("bottom");
    assert_eq!(splitter.data[0].grid_type, "hsep");
    assert_eq!(
        splitter.data[0].tabs,
        vec!["tab1".to_string(), "empty".to_string()]
    );
}

// Security test: can_split false prevents split
#[test]
fn test_create_empty_split_can_split_false() {
    let mut splitter = ZenViewSplitter::new();
    splitter.can_split = false;
    splitter.create_empty_split("right");
    assert!(splitter.data.is_empty());
}

// Unit test: ZenViewSplitterNodes add_leaf / add_split / parent
#[test]
fn test_nodes_parent_tracking() {
    let mut nodes = ZenViewSplitterNodes::new();
    let parent = nodes.add_split("row", 100.0);
    let child = nodes.add_leaf("tab".to_string(), 50.0);
    nodes.add_child(parent, child, false);
    match &nodes.nodes[child] {
        Node::Leaf(l) => assert_eq!(l.parent, Some(parent)),
        _ => panic!("expected leaf"),
    }
}

// Security test: no panic on out-of-bounds
#[test]
fn test_nodes_out_of_bounds() {
    let mut nodes = ZenViewSplitterNodes::new();
    nodes.set_children(999, vec![]); // shouldn't panic
    nodes.add_child(999, 0, false); // shouldn't panic
    nodes.add_child(0, 999, false); // shouldn't panic
    assert_eq!(nodes.height_in_parent(999), 100.0);
    assert_eq!(nodes.width_in_parent(999), 100.0);
}

// ---- P4 RETRO split-view: per-branch tests for calculateLayoutTree ----
// Host: src/zen/split_view/mod.rs calculate_layout_tree (:73). Branches
// from ZenViewSplitter.mjs calculateLayoutTree (:1672-1704): the
// `vsep || (grid && len==2)` row branch, the `hsep` column branch, the
// `grid` paired-column branch with odd leftover, and the unknown-type
// undefined (None) return.

// Branch: grid with a SINGLE tab — the pair loop never runs and the odd
// leftover adds one leaf with the full row_width (100/ceil(1/2)=100).
#[test]
fn branch_calculate_layout_tree_grid_single_tab() {
    let mut splitter = ZenViewSplitter::new();
    let root = splitter
        .calculate_layout_tree(vec!["a".to_string()], "grid")
        .expect("root");
    let Node::Split(sp) = &splitter.nodes.nodes[root] else {
        panic!("expected split root");
    };
    assert_eq!(sp.direction, "row");
    assert_eq!(sp.children.len(), 1);
    let Node::Leaf(leaf) = &splitter.nodes.nodes[sp.children[0]] else {
        panic!("expected leftover leaf");
    };
    assert_eq!(leaf.tab.as_deref(), Some("a"));
    assert!((leaf.size_in_parent - 100.0).abs() < 1e-6);
}

// Branch: vsep row children each get 100/tabs.length (50 for two tabs).
#[test]
fn branch_calculate_layout_tree_vsep_child_sizes() {
    let mut splitter = ZenViewSplitter::new();
    let root = splitter
        .calculate_layout_tree(vec!["a".to_string(), "b".to_string()], "vsep")
        .expect("root");
    let Node::Split(sp) = &splitter.nodes.nodes[root] else {
        panic!("expected split root");
    };
    assert_eq!(sp.children.len(), 2);
    for &child in &sp.children {
        let Node::Leaf(leaf) = &splitter.nodes.nodes[child] else {
            panic!("expected leaf");
        };
        assert!((leaf.size_in_parent - 50.0).abs() < 1e-6);
    }
}

// Branch: hsep column children each get 100/3 for three tabs.
#[test]
fn branch_calculate_layout_tree_hsep_child_sizes() {
    let mut splitter = ZenViewSplitter::new();
    let root = splitter
        .calculate_layout_tree(
            vec!["a".to_string(), "b".to_string(), "c".to_string()],
            "hsep",
        )
        .expect("root");
    let Node::Split(sp) = &splitter.nodes.nodes[root] else {
        panic!("expected split root");
    };
    assert_eq!(sp.children.len(), 3);
    for &child in &sp.children {
        let Node::Leaf(leaf) = &splitter.nodes.nodes[child] else {
            panic!("expected leaf");
        };
        assert!((leaf.size_in_parent - 100.0 / 3.0).abs() < 1e-4);
    }
}

// Branch: grid with four tabs — two paired column nodes, each with two
// 50%-leaves; no odd leftover.
#[test]
fn branch_calculate_layout_tree_grid_pairs_structure() {
    let mut splitter = ZenViewSplitter::new();
    let root = splitter
        .calculate_layout_tree(
            vec![
                "a".to_string(),
                "b".to_string(),
                "c".to_string(),
                "d".to_string(),
            ],
            "grid",
        )
        .expect("root");
    let Node::Split(sp) = &splitter.nodes.nodes[root] else {
        panic!("expected split root");
    };
    assert_eq!(sp.children.len(), 2);
    for &col in &sp.children {
        let Node::Split(column) = &splitter.nodes.nodes[col] else {
            panic!("expected column");
        };
        assert_eq!(column.direction, "column");
        assert_eq!(column.children.len(), 2);
        for &leaf_idx in &column.children {
            let Node::Leaf(leaf) = &splitter.nodes.nodes[leaf_idx] else {
                panic!("expected leaf");
            };
            assert!((leaf.size_in_parent - 50.0).abs() < 1e-6);
        }
    }
}

// ---- P4 RETRO split-view: per-branch tests for createEmptySplit ----
// Host: src/zen/split_view/mod.rs create_empty_split (:45). Branches from
// ZenViewSplitter.mjs createEmptySplit (:2607-2693): the canSplit guard,
// the top/bottom->hsep vs else vsep ternary, the topOrLeft tab-order
// ternary. The clean-room core stops before activateSplitView/DOM/setTimeout.

// Branch: selected/empty tabs are None -> both fall back to the default
// empty string (unwrap_or_default); the split is still created.
#[test]
fn branch_create_empty_split_default_tabs_none() {
    let mut splitter = ZenViewSplitter::new();
    splitter.create_empty_split("right");
    assert_eq!(splitter.data.len(), 1);
    assert_eq!(splitter.data[0].tabs, vec![String::new(), String::new()]);
    assert_eq!(splitter.data[0].grid_type, "vsep");
}

// Branch: side "left" maps to vsep (not top/bottom).
#[test]
fn branch_create_empty_split_left_is_vsep() {
    let mut splitter = ZenViewSplitter::new();
    splitter.selected_tab = Some("t".to_string());
    splitter.empty_tab = Some("e".to_string());
    splitter.create_empty_split("left");
    assert_eq!(splitter.data[0].grid_type, "vsep");
}

// Branch: side "top" maps to hsep.
#[test]
fn branch_create_empty_split_top_is_hsep() {
    let mut splitter = ZenViewSplitter::new();
    splitter.selected_tab = Some("t".to_string());
    splitter.empty_tab = Some("e".to_string());
    splitter.create_empty_split("top");
    assert_eq!(splitter.data[0].grid_type, "hsep");
}

// Branch: topOrLeft true (top/left) -> [empty, selected] order.
#[test]
fn branch_create_empty_split_top_or_left_order() {
    let mut splitter = ZenViewSplitter::new();
    splitter.selected_tab = Some("t".to_string());
    splitter.empty_tab = Some("e".to_string());
    splitter.create_empty_split("left");
    assert_eq!(
        splitter.data[0].tabs,
        vec!["e".to_string(), "t".to_string()]
    );
}

// Branch: topOrLeft false (right/bottom) -> [selected, empty] order.
#[test]
fn branch_create_empty_split_right_or_bottom_order() {
    let mut splitter = ZenViewSplitter::new();
    splitter.selected_tab = Some("t".to_string());
    splitter.empty_tab = Some("e".to_string());
    splitter.create_empty_split("bottom");
    assert_eq!(
        splitter.data[0].tabs,
        vec!["t".to_string(), "e".to_string()]
    );
}

// Branch (clean-room core pin): the core does NOT activate the split —
// current_view stays -1 — and repeated calls each push one group.
#[test]
fn branch_create_empty_split_no_activate_pin() {
    let mut splitter = ZenViewSplitter::new();
    splitter.selected_tab = Some("t".to_string());
    splitter.empty_tab = Some("e".to_string());
    splitter.create_empty_split("right");
    splitter.create_empty_split("right");
    assert_eq!(splitter.current_view, -1);
    assert_eq!(splitter.data.len(), 2);
    assert!(splitter.data[0].layout_tree.is_some());
}
