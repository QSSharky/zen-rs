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
