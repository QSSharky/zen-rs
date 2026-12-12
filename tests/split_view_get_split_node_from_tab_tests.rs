/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::split_view::nodes::{Node, ZenViewSplitterNodes};

// Unit test: finds leaf by tab
#[test]
fn test_get_split_node_from_tab_found() {
    let mut nodes = ZenViewSplitterNodes::new();
    let _root = nodes.add_split("row", 100.0);
    let leaf = nodes.add_leaf("tab1".to_string(), 50.0);
    assert_eq!(nodes.get_split_node_from_tab("tab1"), Some(leaf));
}

// Unit test: returns None for missing tab
#[test]
fn test_get_split_node_from_tab_missing() {
    let mut nodes = ZenViewSplitterNodes::new();
    nodes.add_leaf("tab1".to_string(), 50.0);
    assert_eq!(nodes.get_split_node_from_tab("nope"), None);
}

// Unit test: empty nodes returns None
#[test]
fn test_get_split_node_from_tab_empty() {
    let nodes = ZenViewSplitterNodes::new();
    assert_eq!(nodes.get_split_node_from_tab("tab1"), None);
}

// Unit test: split nodes are not matched (JS `_tabToSplitNode` stores leaf nodes)
#[test]
fn test_get_split_node_from_tab_ignores_split() {
    let mut nodes = ZenViewSplitterNodes::new();
    let root = nodes.add_split("row", 100.0);
    let _leaf = nodes.add_leaf("tab1".to_string(), 50.0);
    // searching for empty string should not match split's `tab: None`
    assert_eq!(nodes.get_split_node_from_tab(""), None);
    // ensure root isn't returned
    if let Node::Split(_) = nodes.nodes[root] {
    } else {
        panic!("expected split");
    }
}

// Edge test: first matching leaf wins
#[test]
fn test_get_split_node_from_tab_first_match() {
    let mut nodes = ZenViewSplitterNodes::new();
    let _root = nodes.add_split("row", 100.0);
    let a = nodes.add_leaf("dup".to_string(), 50.0);
    let _b = nodes.add_leaf("dup".to_string(), 50.0);
    assert_eq!(nodes.get_split_node_from_tab("dup"), Some(a));
}

// Security test: inert payload, no panic
#[test]
fn test_get_split_node_from_tab_security_inert_payload() {
    let mut nodes = ZenViewSplitterNodes::new();
    nodes.add_leaf("<script>alert(1)</script>".to_string(), 50.0);
    // inert payload: no execution, just string compare
    assert!(nodes
        .get_split_node_from_tab("<script>alert(1)</script>")
        .is_some());
    assert_eq!(nodes.get_split_node_from_tab("javascript:alert(1)"), None);
}

// Security test: no panic on weird inputs
#[test]
fn test_get_split_node_from_tab_security_no_panic() {
    let mut nodes = ZenViewSplitterNodes::new();
    nodes.add_leaf(String::new(), 0.0);
    assert_eq!(nodes.get_split_node_from_tab(""), Some(0));
    assert_eq!(nodes.get_split_node_from_tab("\0"), None);
    assert_eq!(nodes.get_split_node_from_tab("\u{FFFD}"), None);
}
