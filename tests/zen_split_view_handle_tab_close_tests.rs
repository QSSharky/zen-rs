// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B329 (2026-12-19): backs queue Q2815 handleTabClose — original
// ZenViewSplitter.mjs:157-170. Ground truth: probe b329_probe.js 83/83
// (Node host-language reimplementation; cases H1-H8).
#![forbid(unsafe_code)]

use rewritten_rust::zen::split_view::{SplitData, ZenViewSplitter};

fn group(tabs: &[&str]) -> SplitData {
    SplitData {
        group_id: None,
        tabs: tabs.iter().map(|t| t.to_string()).collect(),
        grid_type: "grid".to_string(),
        layout_tree: None,
    }
}

fn splitter(groups: Vec<SplitData>) -> ZenViewSplitter {
    let mut s = ZenViewSplitter::new();
    s.data = groups;
    s
}

// H1: tab in a 2-tab group → group removed (removeTabFromGroup tabs<3
// branch → removeGroup core); _lastOpenedTab untouched.
#[test]
fn handle_tab_close_two_tab_group_removed() {
    let mut s = splitter(vec![group(&["t1", "t2"])]);
    s.handle_tab_close("t1");
    assert!(s.data.is_empty());
    assert_eq!(s.last_opened_tab, None);
}

// H2: tab === _lastOpenedTab → cleared FIRST (:159-161), then removed.
#[test]
fn handle_tab_close_clears_last_opened_tab() {
    let mut s = splitter(vec![group(&["t1", "t2"])]);
    s.last_opened_tab = Some("t2".to_string());
    s.handle_tab_close("t2");
    assert_eq!(s.last_opened_tab, None);
    assert!(s.data.is_empty());
}

// H3: _lastOpenedTab matches but the tab is NOT in _data → the clear
// still happens (order: clear before find), then the early return.
#[test]
fn handle_tab_close_clear_happens_before_find() {
    let mut s = splitter(vec![group(&["t1", "t2"])]);
    s.last_opened_tab = Some("tx".to_string());
    s.handle_tab_close("tx");
    assert_eq!(s.last_opened_tab, None);
    assert_eq!(s.data.len(), 1); // no removal (:163-165)
}

// H4: neither a match nor a member → nothing changes.
#[test]
fn handle_tab_close_unrelated_tab_noop() {
    let mut s = splitter(vec![group(&["t1"])]);
    s.last_opened_tab = Some("other".to_string());
    s.handle_tab_close("tx");
    assert_eq!(s.last_opened_tab, Some("other".to_string()));
    assert_eq!(s.data.len(), 1);
}

// H5: 3-tab group → the splice branch inside remove_tab_from_group
// keeps the group (tabs 3→2).
#[test]
fn handle_tab_close_three_tab_group_kept() {
    let mut s = splitter(vec![group(&["t1", "t2", "t3"])]);
    s.handle_tab_close("t2");
    assert_eq!(s.data.len(), 1);
    assert_eq!(s.data[0].tabs, vec!["t1", "t3"]);
}

// H6: tab in group 1 → the correct groupIndex reaches the port.
#[test]
fn handle_tab_close_second_group() {
    let mut s = splitter(vec![group(&["a", "b"]), group(&["c", "d"])]);
    s.handle_tab_close("d");
    // group 1 (2 tabs <3) removed; group 0 intact.
    assert_eq!(s.data.len(), 1);
    assert_eq!(s.data[0].tabs, vec!["a", "b"]);
}

// H7: empty _data → findIndex -1 → early return.
#[test]
fn handle_tab_close_empty_data_noop() {
    let mut s = splitter(vec![]);
    s.handle_tab_close("t1");
    assert!(s.data.is_empty());
}

// H8: removal keeps the order of the remaining tabs (splice index).
#[test]
fn handle_tab_close_order_preserved() {
    let mut s = splitter(vec![group(&["a", "b", "c", "d"])]);
    s.handle_tab_close("b");
    assert_eq!(s.data[0].tabs, vec!["a", "c", "d"]);
}

// H9: the first matching group wins (findIndex semantics).
#[test]
fn handle_tab_close_first_matching_group_wins() {
    let mut s = splitter(vec![group(&["x", "y"]), group(&["x", "z"])]);
    s.handle_tab_close("x");
    // group 0 (2 tabs) removed; group 1 keeps "x".
    assert_eq!(s.data.len(), 1);
    assert_eq!(s.data[0].tabs, vec!["x", "z"]);
}

// H10: a 4-tab group → splice branch; the group survives with 3 tabs.
#[test]
fn handle_tab_close_four_tab_group_kept() {
    let mut s = splitter(vec![group(&["a", "b", "c", "d"])]);
    s.handle_tab_close("c");
    assert_eq!(s.data.len(), 1);
    assert_eq!(s.data[0].tabs, vec!["a", "b", "d"]);
}
