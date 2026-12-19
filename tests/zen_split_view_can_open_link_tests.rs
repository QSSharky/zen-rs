// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B329 (2026-12-19): backs queue Q2888 canOpenLinkInSplitView —
// original ZenViewSplitter.mjs:2567-2580. Ground truth: probe
// b329_probe.js 83/83 (cases C1-C8). MAX_TABS = 4 VERBATIM (:87).
#![forbid(unsafe_code)]

use rewritten_rust::zen::split_view::{SplitData, ZenViewSplitter};

fn splitter(can_split: bool, current_view: i64, groups: Vec<Vec<&str>>) -> ZenViewSplitter {
    let mut s = ZenViewSplitter::new();
    s.can_split = can_split;
    s.current_view = current_view;
    s.data = groups
        .into_iter()
        .map(|tabs| SplitData {
            group_id: None,
            tabs: tabs.iter().map(|t| t.to_string()).collect(),
            grid_type: "grid".to_string(),
            layout_tree: None,
        })
        .collect();
    s
}

// C1: canSplit=false → false (even with an open view).
#[test]
fn can_open_link_gate_can_split() {
    let s = splitter(false, -1, vec![]);
    assert!(!s.can_open_link_in_split_view());
}

// C2: currentView=-1 → true (no active view).
#[test]
fn can_open_link_no_active_view() {
    let s = splitter(true, -1, vec![]);
    assert!(s.can_open_link_in_split_view());
}

// C3: active view with 2 tabs (< 4) → true.
#[test]
fn can_open_link_under_max() {
    let s = splitter(true, 0, vec![vec!["a", "b"]]);
    assert!(s.can_open_link_in_split_view());
}

// C4: active view with 4 tabs (>= MAX_TABS) → false.
#[test]
fn can_open_link_at_max() {
    let s = splitter(true, 0, vec![vec!["a", "b", "c", "d"]]);
    assert!(!s.can_open_link_in_split_view());
}

// C5: currentView out of bounds → _data[5] undefined → false.
#[test]
fn can_open_link_out_of_bounds() {
    let s = splitter(true, 5, vec![vec!["a"]]);
    assert!(!s.can_open_link_in_split_view());
}

// C6: empty group (0 tabs < 4) → true.
#[test]
fn can_open_link_empty_group() {
    let s = splitter(true, 0, vec![vec![]]);
    assert!(s.can_open_link_in_split_view());
}

// C7: the SECOND group full → false (index into _data by currentView).
#[test]
fn can_open_link_second_group_full() {
    let s = splitter(true, 1, vec![vec!["a"], vec!["a", "b", "c", "d"]]);
    assert!(!s.can_open_link_in_split_view());
}

// C8: currentView < 0 is NOT only -1 (e.g. -2 → true).
#[test]
fn can_open_link_negative_any() {
    let s = splitter(true, -2, vec![vec!["a", "b", "c", "d"]]);
    assert!(s.can_open_link_in_split_view());
}

// C9: the second group under max, first full → true (index picks g1).
#[test]
fn can_open_link_second_group_ok() {
    let s = splitter(true, 1, vec![vec!["a", "b", "c", "d"], vec!["x", "y"]]);
    assert!(s.can_open_link_in_split_view());
}

// C10: custom max_tabs=3 — 3 tabs hit the cap → false.
#[test]
fn can_open_link_custom_max_tabs() {
    let mut s = splitter(true, 0, vec![vec!["a", "b", "c"]]);
    s.max_tabs = 3;
    assert!(!s.can_open_link_in_split_view());
    s.data[0].tabs.pop();
    assert!(s.can_open_link_in_split_view());
}
