/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::split_view::{activate_split_view, SplitData, ZenViewSplitter};

// ---- P4 RETRO split-view: per-branch tests for activateSplitView ----
// Host: src/zen/split_view/mod.rs activate_split_view (:273, free function
// over &mut ZenViewSplitter). Branches enumerated from ZenViewSplitter.mjs
// activateSplitView (:1630-1670): old/new view transitions, the
// deactivate guard `oldView >= 0 && oldView !== newView`, the reset flag,
// applyGridToTabs marking and the layoutTree Some/None split. DOM/event
// branches (tabBrowserPanel attributes, pendingTabs, events) are omitted
// in the clean-room core.

fn with_two_groups() -> (ZenViewSplitter, SplitData, SplitData) {
    let mut s = ZenViewSplitter::new();
    let g0 = SplitData {
        group_id: None,
        tabs: vec!["a".to_string(), "b".to_string()],
        grid_type: "grid".to_string(),
        layout_tree: None,
    };
    let g1 = SplitData {
        group_id: None,
        tabs: vec!["c".to_string(), "d".to_string()],
        grid_type: "vsep".to_string(),
        layout_tree: None,
    };
    s.data.push(g0.clone());
    s.data.push(g1.clone());
    (s, g0, g1)
}

// Branch: activating a known group sets current_view to its index.
#[test]
fn branch_activate_new_view_sets_current() {
    let (mut s, g0, _g1) = with_two_groups();
    let act = activate_split_view(&mut s, &g0, false);
    assert_eq!(act.new_view, 0);
    assert_eq!(s.current_view, 0);
}

// Branch: an unknown SplitData (not in _data) -> indexOf -1; current_view
// becomes -1 without the deactivate flag.
#[test]
fn branch_activate_unknown_data_sets_minus_one() {
    let (mut s, _g0, _g1) = with_two_groups();
    let unknown = SplitData {
        group_id: None,
        tabs: vec!["zz".to_string()],
        grid_type: "grid".to_string(),
        layout_tree: None,
    };
    let act = activate_split_view(&mut s, &unknown, false);
    assert_eq!(act.old_view, -1);
    assert_eq!(act.new_view, -1);
    assert!(!act.deactivate_current_split_view);
    assert_eq!(s.current_view, -1);
}

// Branch: switching from one active view to another -> the deactivate
// guard fires (old >= 0 && old != new).
#[test]
fn branch_activate_deactivate_when_switching() {
    let (mut s, g0, g1) = with_two_groups();
    activate_split_view(&mut s, &g0, false);
    let act = activate_split_view(&mut s, &g1, false);
    assert_eq!(act.old_view, 0);
    assert_eq!(act.new_view, 1);
    assert!(act.deactivate_current_split_view);
    assert_eq!(s.current_view, 1);
}

// Branch: re-activating the SAME view -> no deactivate (old == new).
#[test]
fn branch_activate_no_deactivate_same_view() {
    let (mut s, g0, _g1) = with_two_groups();
    activate_split_view(&mut s, &g0, false);
    let act = activate_split_view(&mut s, &g0, false);
    assert!(!act.deactivate_current_split_view);
    assert_eq!(s.current_view, 0);
}

// Branch: first activation (old == -1) -> no deactivate.
#[test]
fn branch_activate_no_deactivate_first() {
    let (mut s, g0, _g1) = with_two_groups();
    let act = activate_split_view(&mut s, &g0, false);
    assert_eq!(act.old_view, -1);
    assert!(!act.deactivate_current_split_view);
}

// Branch: applyGridToTabs marks every non-empty group tab.
#[test]
fn branch_activate_marks_tabs() {
    let (mut s, g0, _g1) = with_two_groups();
    activate_split_view(&mut s, &g0, false);
    assert!(s.split_view_tabs.contains("a"));
    assert!(s.split_view_tabs.contains("b"));
    assert!(!s.split_view_tabs.contains("c"));
}

// Branch: layoutTree Some -> apply_grid_layout runs and child positions
// are computed.
#[test]
fn branch_activate_layout_tree_some_applies() {
    let mut s = ZenViewSplitter::new();
    let root = s.nodes.add_split("row", 100.0);
    let a = s.nodes.add_leaf("a".to_string(), 50.0);
    let b = s.nodes.add_leaf("b".to_string(), 50.0);
    s.nodes.set_children(root, vec![a, b]);
    let g = SplitData {
        group_id: None,
        tabs: vec!["a".to_string(), "b".to_string()],
        grid_type: "grid".to_string(),
        layout_tree: Some(root),
    };
    s.data.push(g.clone());
    let act = activate_split_view(&mut s, &g, false);
    assert!(act.apply_grid_layout);
    let bpos = s.nodes.nodes[b].position_to_root();
    assert!((bpos.left - 50.0).abs() < 1e-6);
}

// Branch: layoutTree None -> apply_grid_layout stays false, no positions
// computed, no panic.
#[test]
fn branch_activate_layout_tree_none_skips() {
    let (mut s, g0, _g1) = with_two_groups();
    let act = activate_split_view(&mut s, &g0, false);
    assert!(!act.apply_grid_layout);
}

// Branch: the reset flag passes through to the reported effects.
#[test]
fn branch_activate_reset_flag_passthrough() {
    let (mut s, g0, _g1) = with_two_groups();
    let act = activate_split_view(&mut s, &g0, true);
    assert!(act.reset);
    assert!(act.remove_splitters);
    let act2 = activate_split_view(&mut s, &g0, false);
    assert!(!act2.reset);
    assert!(!act2.remove_splitters);
}

// Branch (clean-room core pin): the DOM-side effect report fields are
// constant true; nothing DOM is fabricated.
#[test]
fn branch_activate_constants_pin() {
    let (mut s, g0, _g1) = with_two_groups();
    let act = activate_split_view(&mut s, &g0, false);
    assert!(act.set_tabs_doc_shell_state);
    assert!(act.toggle_wrapper_display);
    assert!(act.split_view_activated);
    // sanity: the node tree stays untouched for a None layout tree
    assert_eq!(s.nodes.nodes.len(), 0);
}
