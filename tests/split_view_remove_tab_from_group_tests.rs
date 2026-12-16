/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::split_view::ZenViewSplitter;

fn s() -> ZenViewSplitter {
    let mut s = ZenViewSplitter::new();
    s.split_tabs(vec!["a".into(), "b".into(), "c".into()], None, 0);
    s
}

// Unit: find group when None
#[test]
fn test_remove_tab_find_group() {
    let mut s = s();
    s.remove_tab_from_group("a", None);
    assert!(!s.data[0].tabs.contains(&"a".to_string()));
}

// Unit: explicit group index
#[test]
fn test_remove_tab_explicit() {
    let mut s = s();
    s.remove_tab_from_group("a", Some(0));
    assert_eq!(s.data[0].tabs, vec!["b", "c"]);
}

// Behavioral: len<3 removes group (original `group.tabs.length < 3`)
#[test]
fn test_remove_tab_removes_group() {
    let mut s = ZenViewSplitter::new();
    s.split_tabs(vec!["a".into(), "b".into()], None, 0);
    s.remove_tab_from_group("a", Some(0));
    assert!(s.data.is_empty());
}

// Edge: missing tab no-op
#[test]
fn test_remove_tab_missing() {
    let mut s = s();
    s.remove_tab_from_group("nope", None);
    assert_eq!(s.data[0].tabs.len(), 3);
}

// Security: oob no panic; inert payload
#[test]
fn test_remove_tab_security() {
    let mut s = s();
    s.remove_tab_from_group("<script>alert(1)</script>", Some(999)); // no panic
    s.remove_tab_from_group("a\0", Some(usize::MAX)); // no panic
    assert_eq!(s.data[0].tabs.len(), 3);
}

// ---- P4 RETRO split-view: per-branch tests for removeTabFromGroup ----
// Host: src/zen/split_view/mod.rs remove_tab_from_group (:182). Branches
// enumerated from ZenViewSplitter.mjs removeTabFromGroup (:214-265) plus the
// clean-room Rust guards; the DOM-side branches (resetTabState/ungroupTab/
// gBrowser.selectedTab) are omitted in the core.

// Branch: explicit group_index beyond the data length -> early return,
// even when the tab exists in an earlier group.
#[test]
fn branch_remove_tab_group_index_oob_isolated() {
    let mut s = s();
    s.remove_tab_from_group("a", Some(999));
    assert_eq!(s.data.len(), 1);
    assert_eq!(s.data[0].tabs, vec!["a", "b", "c"]);
}

// Branch: explicit group index that does not contain the tab -> the
// tab_index lookup fails, nothing changes (no fallback search).
#[test]
fn branch_remove_tab_explicit_group_tab_mismatch() {
    let mut s = ZenViewSplitter::new();
    s.split_tabs(vec!["a".into(), "b".into()], None, 0);
    s.split_tabs(vec!["c".into(), "d".into()], None, 0);
    s.remove_tab_from_group("a", Some(1));
    assert_eq!(s.data.len(), 2);
    assert_eq!(s.data[0].tabs, vec!["a", "b"]);
    assert_eq!(s.data[1].tabs, vec!["c", "d"]);
}

// Branch: group_index None -> the findIndex search locates the SECOND group.
#[test]
fn branch_remove_tab_find_in_second_group() {
    let mut s = ZenViewSplitter::new();
    s.split_tabs(vec!["a".into(), "b".into()], None, 0);
    s.split_tabs(vec!["c".into(), "d".into()], None, 0);
    s.remove_tab_from_group("c", None);
    assert_eq!(s.data.len(), 1);
    assert_eq!(s.data[0].tabs, vec!["a", "b"]);
}

// Branch: `group.tabs.length >= 3` -> splice only; the group survives.
#[test]
fn branch_remove_tab_splice_branch_three_tabs() {
    let mut s = s();
    s.remove_tab_from_group("b", None);
    assert_eq!(s.data.len(), 1);
    assert_eq!(s.data[0].tabs, vec!["a", "c"]);
}

// Branch: shrink path (len<3 -> remove_group) with current_view == group
// index -> deactivateCurrentSplitView mirror resets to -1.
#[test]
fn branch_remove_tab_shrink_current_view_match() {
    let mut s = ZenViewSplitter::new();
    s.split_tabs(vec!["a".into(), "b".into()], None, 0);
    s.current_view = 0;
    s.remove_tab_from_group("a", None);
    assert_eq!(s.current_view, -1);
}

// Branch: shrink of an EARLIER group while current_view points above it ->
// current_view decrements by one.
#[test]
fn branch_remove_tab_shrink_current_view_above() {
    let mut s = ZenViewSplitter::new();
    s.split_tabs(vec!["a".into(), "b".into()], None, 0);
    s.split_tabs(vec!["c".into(), "d".into()], None, 0);
    s.current_view = 1;
    s.remove_tab_from_group("a", None); // group 0 shrinks; view points above
    assert_eq!(s.data.len(), 1);
    assert_eq!(s.current_view, 0);
}

// Branch: shrink of a LATER group while current_view points below it ->
// current_view untouched.
#[test]
fn branch_remove_tab_shrink_current_view_below() {
    let mut s = ZenViewSplitter::new();
    s.split_tabs(vec!["a".into(), "b".into()], None, 0);
    s.split_tabs(vec!["c".into(), "d".into()], None, 0);
    s.current_view = 0;
    s.remove_tab_from_group("c", None);
    assert_eq!(s.data.len(), 1);
    assert_eq!(s.current_view, 0);
}
