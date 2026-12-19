// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B365 (2026-12-20): backs queue Q2855 updateSplitView —
// original ZenViewSplitter.mjs:1581. Ground truth: probe
// b365_probe.js 20/20 (pins U1-U7, W1-W3). The
// deactivateCurrentSplitView sibling (Q2856) is name-only
// (the B348 self-citation discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::split_view::{
    deactivate_current_split_view, update_split_view, SplitData, ZenViewSplitter,
};

fn group(tab: &str) -> SplitData {
    SplitData {
        group_id: None,
        tabs: vec![tab.into()],
        grid_type: "grid".into(),
        layout_tree: None,
    }
}

fn splitter_with(current_view: i64, groups: &[&str]) -> ZenViewSplitter {
    let mut splitter = ZenViewSplitter::new();
    splitter.current_view = current_view;
    splitter.data = groups.iter().map(|tab| group(tab)).collect();
    splitter
}

#[test]
fn behavioral_find_from_none() {
    // U1 — the find + old=-1: the FINAL branch — activation
    // (oldView=-1, newView=0, the internal deactivate flag
    // FALSE — old < 0), disabledTabRearrangeView=true,
    // deactivation NONE; the state mirrors to 0.
    let mut splitter = splitter_with(-1, &["t0", "t1", "t2"]);
    let out = update_split_view(&mut splitter, "t0");
    assert!(out.deactivation.is_none());
    assert!(out.disabled_tab_rearrange_view);
    let activation = out.activation.expect("the final branch activates");
    assert_eq!(activation.old_view, -1);
    assert_eq!(activation.new_view, 0);
    assert!(!activation.deactivate_current_split_view);
    assert_eq!(splitter.current_view, 0);
}

#[test]
fn behavioral_drop_branch() {
    // U2 — not found + old>=0: branch 2 — deactivation SOME
    // (all flags true; removeDeckSelected FALSE — the JS
    // no-argument call default, :1602), disabledTabRearrangeView
    // false, activation NONE; the state mirror writes -1 (via
    // the delegated deactivate, :1616).
    let mut splitter = splitter_with(1, &["t0", "t1", "t2"]);
    let out = update_split_view(&mut splitter, "missing");
    let deactivation = out.deactivation.expect("branch 2 deactivates");
    assert!(deactivation.set_tabs_doc_shell_state);
    assert!(deactivation.reset_container_style);
    assert!(deactivation.remove_splitters);
    assert!(deactivation.remove_panel_attribute);
    assert!(deactivation.remove_tabbox_attribute);
    assert!(deactivation.toggle_wrapper_display);
    assert!(deactivation.maybe_disable_opening_tab);
    assert!(deactivation.split_view_deactivated);
    assert!(!deactivation.remove_deck_selected);
    assert!(!out.disabled_tab_rearrange_view);
    assert!(out.activation.is_none());
    assert_eq!(splitter.current_view, -1);
}

#[test]
fn edge_empty_noop() {
    // U3 — not found + old=-1: branch 1 — the EMPTY no-op
    // (everything NONE/false), state untouched.
    let mut splitter = splitter_with(-1, &["t0", "t1", "t2"]);
    let out = update_split_view(&mut splitter, "missing");
    assert!(out.deactivation.is_none());
    assert!(!out.disabled_tab_rearrange_view);
    assert!(out.activation.is_none());
    assert_eq!(splitter.current_view, -1);
}

#[test]
fn behavioral_same_view_reactivation() {
    // U4 — QUIRK same-view re-activation: old=1, tab found in
    // the group 1 -> the FINAL branch (branch 1 demands old <
    // 0): activation old=1 new=1, the internal deactivate flag
    // FALSE (old === new); the state stays 1.
    let mut splitter = splitter_with(1, &["t0", "t1", "t2"]);
    let out = update_split_view(&mut splitter, "t1");
    assert!(out.disabled_tab_rearrange_view);
    let activation = out.activation.expect("the final branch activates");
    assert_eq!(activation.old_view, 1);
    assert_eq!(activation.new_view, 1);
    assert!(!activation.deactivate_current_split_view);
    assert_eq!(splitter.current_view, 1);
}

#[test]
fn behavioral_view_switch() {
    // U5 — the view switch: old=0, tab found in group 2 -> the
    // FINAL branch: activation old=0 new=2, the internal
    // deactivate flag TRUE (old !== new); the state mirrors to 2.
    let mut splitter = splitter_with(0, &["t0", "t1", "t2"]);
    let out = update_split_view(&mut splitter, "t2");
    let activation = out.activation.expect("the final branch activates");
    assert_eq!(activation.old_view, 0);
    assert_eq!(activation.new_view, 2);
    assert!(activation.deactivate_current_split_view);
    assert_eq!(splitter.current_view, 2);
}

#[test]
fn behavioral_first_match() {
    // U6 — the FIRST match: the tab lives in groups 0 AND 2 ->
    // newView = 0 (findIndex semantics, :1583).
    let mut splitter = splitter_with(-1, &["x", "y", "x"]);
    let out = update_split_view(&mut splitter, "x");
    let activation = out.activation.expect("the final branch activates");
    assert_eq!(activation.new_view, 0);
}

#[test]
fn purity_deterministic() {
    // U7 — purity: the U3 case x2 identical (deep equal).
    let run = || {
        let mut splitter = splitter_with(-1, &["t0", "t1", "t2"]);
        (
            update_split_view(&mut splitter, "missing"),
            splitter.current_view,
        )
    };
    assert_eq!(run(), run());
}

#[test]
fn behavioral_delegation_equivalence() {
    // W1 — family independence: the update branch-2 delegation
    // matches the standalone deactivate on parallel states
    // (the NO-argument call: removeDeckSelected false — the JS
    // default).
    let mut s1 = splitter_with(2, &["t0"]);
    let alone = deactivate_current_split_view(&mut s1, false);
    let mut s2 = splitter_with(2, &["t0"]);
    let via_update = update_split_view(&mut s2, "missing");
    assert_eq!(via_update.deactivation, alone);
}

#[test]
fn purity_family() {
    // W2 — family purity: the whole family x2 identical on fresh
    // states (deep equal).
    let run = || {
        let mut a = splitter_with(1, &["t0"]);
        let mut b = splitter_with(-1, &["t0"]);
        let mut c = splitter_with(0, &["t0", "t1"]);
        (
            update_split_view(&mut a, "missing"),
            update_split_view(&mut b, "missing"),
            update_split_view(&mut c, "t1"),
        )
    };
    assert_eq!(run(), run());
}

#[test]
fn behavioral_state_handoff() {
    // W3 — the state hand-off: branch 2 writes -1 (via the
    // deactivation), then a follow-up update with the tab still
    // missing hits branch 1 (old=-1) — the EMPTY no-op. The
    // branch-2 write feeds the branch-1 guard.
    let mut splitter = splitter_with(1, &["t0", "t1", "t2"]);
    let first = update_split_view(&mut splitter, "missing");
    assert!(first.deactivation.is_some());
    let second = update_split_view(&mut splitter, "missing");
    assert!(second.deactivation.is_none());
    assert!(!second.disabled_tab_rearrange_view);
    assert!(second.activation.is_none());
    assert_eq!(splitter.current_view, -1);
}
