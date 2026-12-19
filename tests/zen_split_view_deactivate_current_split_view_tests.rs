// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B365 (2026-12-20): backs queue Q2856 deactivateCurrentSplitView
// — original ZenViewSplitter.mjs:1602. Ground truth: probe
// b365_probe.js 20/20 (pins D1-D8). The updateSplitView sibling
// (Q2855) is name-only (the B348 self-citation discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::split_view::{deactivate_current_split_view, ZenViewSplitter};

fn splitter_with(current_view: i64) -> ZenViewSplitter {
    let mut splitter = ZenViewSplitter::new();
    splitter.current_view = current_view;
    splitter
}

#[test]
fn unit_active_state_all_legs() {
    // D1 — the active state: currentView=2 -> SOME effects (all
    // 8 flags true), the state mirror writes -1 (:1616).
    let mut splitter = splitter_with(2);
    let out = deactivate_current_split_view(&mut splitter, false);
    assert!(out.is_some());
    let effects = out.expect("the guard passes for 2");
    assert!(effects.set_tabs_doc_shell_state);
    assert!(effects.reset_container_style);
    assert!(effects.remove_splitters);
    assert!(effects.remove_panel_attribute);
    assert!(effects.remove_tabbox_attribute);
    assert!(effects.toggle_wrapper_display);
    assert!(effects.maybe_disable_opening_tab);
    assert!(effects.split_view_deactivated);
    assert!(!effects.remove_deck_selected);
    assert_eq!(splitter.current_view, -1);
}

#[test]
fn edge_guard_inactive() {
    // D2 — the inactive state: currentView=-1 -> NONE, NO write
    // (the guard :1603-1605 returns before everything).
    let mut splitter = splitter_with(-1);
    let out = deactivate_current_split_view(&mut splitter, false);
    assert!(out.is_none());
    assert_eq!(splitter.current_view, -1);
}

#[test]
fn edge_boundary_zero_passes() {
    // D3 — the boundary: currentView=0 PASSES the guard
    // (0 >= 0 — the guard is `< 0`).
    let mut splitter = splitter_with(0);
    let out = deactivate_current_split_view(&mut splitter, false);
    assert!(out.is_some());
    assert_eq!(splitter.current_view, -1);
}

#[test]
fn edge_guard_repeats() {
    // D4 — the guard repeats: two calls on -1 both NONE, state
    // untouched (no write on the guard path).
    let mut splitter = splitter_with(-1);
    assert!(deactivate_current_split_view(&mut splitter, false).is_none());
    assert!(deactivate_current_split_view(&mut splitter, false).is_none());
    assert_eq!(splitter.current_view, -1);
}

#[test]
fn behavioral_remove_deck_selected_echo() {
    // D5 — removeDeckSelected ECHO: false vs true — every flag
    // and the guard/write identical; only the echoed field
    // differs (the host-facing parameter — the SplitViewActivation
    // `reset` precedent; the live host caller passes true).
    let mut s1 = splitter_with(1);
    let mut s2 = splitter_with(1);
    let mut e1 = deactivate_current_split_view(&mut s1, false).expect("guard passes");
    let e2 = deactivate_current_split_view(&mut s2, true).expect("guard passes");
    assert!(!e1.remove_deck_selected);
    assert!(e2.remove_deck_selected);
    e1.remove_deck_selected = e2.remove_deck_selected;
    assert_eq!(e1, e2);
    assert_eq!(s1.current_view, s2.current_view);
}

#[test]
fn unit_eight_leg_flags() {
    // D6 — the leg count: exactly the 8 DOM-leg flags, all true
    // (the JS legs :1606-1621 — every leg unconditional after
    // the guard).
    let mut splitter = splitter_with(3);
    let effects = deactivate_current_split_view(&mut splitter, false).expect("guard passes for 3");
    let legs = [
        effects.set_tabs_doc_shell_state,
        effects.reset_container_style,
        effects.remove_splitters,
        effects.remove_panel_attribute,
        effects.remove_tabbox_attribute,
        effects.toggle_wrapper_display,
        effects.maybe_disable_opening_tab,
        effects.split_view_deactivated,
    ];
    assert_eq!(legs.len(), 8);
    assert!(legs.iter().all(|&flag| flag));
}

#[test]
fn edge_write_value() {
    // D7 — the write VALUE: currentView=5 -> -1 (the mirror is
    // exactly -1, not 0 — :1616).
    let mut splitter = splitter_with(5);
    let _ = deactivate_current_split_view(&mut splitter, false);
    assert_eq!(splitter.current_view, -1);
}

#[test]
fn purity_deterministic() {
    // D8 — purity: fresh states, identical inputs, identical
    // outputs (x2).
    let run = || {
        let mut splitter = splitter_with(2);
        let out = deactivate_current_split_view(&mut splitter, false);
        (out, splitter.current_view)
    };
    assert_eq!(run(), run());
}
