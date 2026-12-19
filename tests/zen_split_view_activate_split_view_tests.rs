// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// P4 RETRO citation backfill (2026-12-16): backs queue Q2857
// activateSplitView — original ZenViewSplitter.mjs:1630-1670.
// The +10 branch tests were created by the split-view RETRO
// session (FINDINGS «P4: RETRO ... split-view»); this comment
// adds the R4 citation edge the queue scanner reads.
#![forbid(unsafe_code)]

use rewritten_rust::zen::split_view::{
    activate_split_view, SplitData, SplitViewActivation, ZenViewSplitter,
};

fn split_data(tab: &str) -> SplitData {
    SplitData {
        group_id: None,
        tabs: vec![tab.into(), format!("{tab}-b")],
        grid_type: "grid".into(),
        layout_tree: None,
    }
}

fn reference_activate_split_view(old_view: i64, new_view: i64, reset: bool) -> SplitViewActivation {
    SplitViewActivation {
        old_view,
        new_view,
        reset,
        deactivate_current_split_view: old_view >= 0 && old_view != new_view,
        remove_splitters: reset,
        apply_grid_layout: false,
        set_tabs_doc_shell_state: true,
        toggle_wrapper_display: true,
        split_view_activated: true,
    }
}

#[test]
fn unit_sets_current_view_and_marks_tabs() {
    let mut splitter = ZenViewSplitter::new();
    let data = split_data("a");
    splitter.data.push(data.clone());
    let activation = activate_split_view(&mut splitter, &data, false);
    assert_eq!(splitter.current_view, 0);
    assert!(splitter.split_view_tabs.contains("a"));
    assert!(splitter.split_view_tabs.contains("a-b"));
    assert_eq!(activation.new_view, 0);
}

#[test]
fn unit_unknown_split_data_new_view_minus_one() {
    let mut splitter = ZenViewSplitter::new();
    let data = split_data("a");
    let activation = activate_split_view(&mut splitter, &data, false);
    assert_eq!(splitter.current_view, -1);
    assert_eq!(activation.new_view, -1);
}

#[test]
fn edge_deactivates_old_view_when_different() {
    let mut splitter = ZenViewSplitter::new();
    let a = split_data("a");
    let b = split_data("b");
    splitter.data = vec![a.clone(), b.clone()];
    splitter.current_view = 0;
    let activation = activate_split_view(&mut splitter, &b, false);
    assert!(activation.deactivate_current_split_view);
    assert_eq!(splitter.current_view, 1);
    assert_eq!(activation.old_view, 0);
    assert_eq!(activation.new_view, 1);
}

#[test]
fn edge_same_view_does_not_deactivate() {
    let mut splitter = ZenViewSplitter::new();
    let a = split_data("a");
    splitter.data.push(a.clone());
    splitter.current_view = 0;
    let activation = activate_split_view(&mut splitter, &a, false);
    assert!(!activation.deactivate_current_split_view);
    assert_eq!(splitter.current_view, 0);
}

#[test]
fn edge_reset_requests_remove_splitters_no_dom() {
    let mut splitter = ZenViewSplitter::new();
    let data = split_data("a");
    let activation = activate_split_view(&mut splitter, &data, true);
    assert!(activation.reset);
    assert!(activation.remove_splitters);
    assert!(activation.set_tabs_doc_shell_state);
    assert!(activation.toggle_wrapper_display);
    assert!(activation.split_view_activated);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    for old_view in [-1, 0, 1, i64::MAX] {
        for new_view in [-1, 0, 1] {
            for reset in [false, true] {
                let mut splitter = ZenViewSplitter::new();
                splitter.current_view = old_view;
                let data = split_data("a");
                if new_view == 1 {
                    splitter.data.push(split_data("dummy"));
                }
                if new_view >= 0 {
                    splitter.data.push(data.clone());
                }
                let actual_new_view = if new_view >= 0 { new_view } else { -1 };
                let expected = reference_activate_split_view(old_view, actual_new_view, reset);
                let activation = activate_split_view(&mut splitter, &data, reset);
                assert_eq!(
                    activation.deactivate_current_split_view,
                    expected.deactivate_current_split_view,
                    "old={old_view} requested_new={new_view} actual_new={} reset={reset}",
                    activation.new_view
                );
                assert_eq!(activation.reset, expected.reset);
                assert_eq!(activation.remove_splitters, expected.remove_splitters);
                assert_eq!(
                    activation.set_tabs_doc_shell_state,
                    expected.set_tabs_doc_shell_state
                );
                assert_eq!(
                    activation.toggle_wrapper_display,
                    expected.toggle_wrapper_display
                );
                assert_eq!(
                    activation.split_view_activated,
                    expected.split_view_activated
                );
            }
        }
    }
}

#[test]
fn security_inert_payloads_no_unsafe_no_unknown_kind() {
    // Inert `<script>`, `javascript:`, command-like tab ids are data only; no DOM/FFI/command execution.
    let mut splitter = ZenViewSplitter::new();
    let data = SplitData {
        group_id: None,
        tabs: vec!["<script>alert(1)</script>".into(), "; rm -rf /".into()],
        grid_type: "<script>".into(),
        layout_tree: None,
    };
    let activation = activate_split_view(&mut splitter, &data, true);
    assert!(activation.split_view_activated);
    assert!(splitter
        .split_view_tabs
        .contains("<script>alert(1)</script>"));
}
