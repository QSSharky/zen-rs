/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::split_view::{filter_split_tabs, ZenViewSplitter};

// Unit: split_tabs creates data with grid default
#[test]
fn test_split_tabs_default_grid() {
    let mut s = ZenViewSplitter::new();
    let d = s.split_tabs(vec!["a".into(), "b".into()], None, 0).unwrap();
    assert_eq!(d.grid_type, "grid");
    assert_eq!(d.tabs, vec!["a", "b"]);
    assert_eq!(s.data.len(), 1);
}

// Unit: explicit grid type
#[test]
fn test_split_tabs_vsep() {
    let mut s = ZenViewSplitter::new();
    let d = s
        .split_tabs(vec!["a".into(), "b".into()], Some("vsep".into()), 0)
        .unwrap();
    assert_eq!(d.grid_type, "vsep");
}

// Edge: <2 tabs returns None
#[test]
fn test_split_tabs_too_few() {
    let mut s = ZenViewSplitter::new();
    assert!(s.split_tabs(vec!["a".into()], None, 0).is_none());
    assert!(s.split_tabs(vec![], None, 0).is_none());
    // duplicates reduce to 1
    assert!(s
        .split_tabs(vec!["a".into(), "a".into()], None, 0)
        .is_none());
}

// Edge: can_split false
#[test]
fn test_split_tabs_can_split_false() {
    let mut s = ZenViewSplitter::new();
    s.can_split = false;
    assert!(s
        .split_tabs(vec!["a".into(), "b".into()], None, 0)
        .is_none());
}

// Unit filter_split_tabs
#[test]
fn test_filter_split_tabs() {
    let out = filter_split_tabs(
        vec![
            "a".into(),
            "".into(),
            "a".into(),
            "zen-empty-tab".into(),
            "b".into(),
        ],
        8,
    );
    assert_eq!(out, vec!["a", "b"]);
}

// Edge max_tabs cap
#[test]
fn test_filter_split_tabs_max() {
    let out = filter_split_tabs(vec!["1".into(), "2".into(), "3".into()], 2);
    assert_eq!(out, vec!["1", "2"]);
}

// Security inert payloads
#[test]
fn test_split_tabs_security_inert() {
    let mut s = ZenViewSplitter::new();
    let d = s
        .split_tabs(
            vec![
                "<script>alert(1)</script>".into(),
                "javascript:alert(1)".into(),
            ],
            None,
            0,
        )
        .unwrap();
    assert_eq!(d.tabs.len(), 2); // no execution
                                 // NUL inert
    let _ = s.split_tabs(vec!["a\0".into(), "b".into()], None, 0);
}

// ---- P4 RETRO split-view: per-branch tests for splitTabs ----
// Host: src/zen/split_view/mod.rs split_tabs (:154) + filter_split_tabs
// (:227). Branches from ZenViewSplitter.mjs splitTabs (:1461-1565); the
// DOM/glance/container/event branches are omitted in the clean-room core.

// Branch: `Math.max(0, initialIndex)` — a negative index clamps to 0 and
// the split still happens.
#[test]
fn branch_split_tabs_negative_index_clamped() {
    let mut s = ZenViewSplitter::new();
    let d = s
        .split_tabs(vec!["a".into(), "b".into()], None, -5)
        .unwrap();
    assert_eq!(d.tabs, vec!["a", "b"]);
    assert_eq!(s.data.len(), 1);
}

// Branch: explicit "hsep" grid type -> column layout tree.
#[test]
fn branch_split_tabs_hsep_explicit() {
    let mut s = ZenViewSplitter::new();
    let d = s
        .split_tabs(
            vec!["a".into(), "b".into(), "c".into()],
            Some("hsep".into()),
            0,
        )
        .unwrap();
    assert_eq!(d.grid_type, "hsep");
    let root = d.layout_tree.expect("layout tree");
    match &s.nodes.nodes[root] {
        rewritten_rust::zen::split_view::nodes::Node::Split(sp) => {
            assert_eq!(sp.direction, "column");
        }
        _ => panic!("expected split root"),
    }
}

// Branch: `tabs.length < 2` gate AFTER filtering — three tabs, one
// duplicate, reduce to exactly 2 and pass.
#[test]
fn branch_split_tabs_exactly_two_after_filter() {
    let mut s = ZenViewSplitter::new();
    let d = s
        .split_tabs(vec!["a".into(), "a".into(), "b".into()], None, 0)
        .unwrap();
    assert_eq!(d.tabs, vec!["a", "b"]);
}

// Branch: the MAX_TABS cap applies inside filter_split_tabs — five
// distinct tabs, cap 4, only the first four survive.
#[test]
fn branch_split_tabs_max_tabs_cap_via_filter() {
    let mut s = ZenViewSplitter::new();
    s.max_tabs = 4;
    let d = s
        .split_tabs(
            vec!["1".into(), "2".into(), "3".into(), "4".into(), "5".into()],
            None,
            0,
        )
        .unwrap();
    assert_eq!(d.tabs, vec!["1", "2", "3", "4"]);
}

// Branch: `grid ??= "grid"` default with an even count > 2 -> the grid
// branch builds paired column nodes (row_width 50 for 4 tabs).
#[test]
fn branch_split_tabs_grid_default_paired_columns() {
    let mut s = ZenViewSplitter::new();
    let d = s
        .split_tabs(
            vec!["a".into(), "b".into(), "c".into(), "d".into()],
            None,
            0,
        )
        .unwrap();
    let root = d.layout_tree.expect("layout tree");
    let rewritten_rust::zen::split_view::nodes::Node::Split(sp) = &s.nodes.nodes[root] else {
        panic!("expected split root");
    };
    assert_eq!(sp.direction, "row");
    assert_eq!(sp.children.len(), 2);
    for &col in &sp.children {
        let rewritten_rust::zen::split_view::nodes::Node::Split(column) = &s.nodes.nodes[col]
        else {
            panic!("expected column child");
        };
        assert_eq!(column.direction, "column");
        assert_eq!(column.children.len(), 2);
    }
}
