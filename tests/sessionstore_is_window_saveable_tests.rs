// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `is_window_saveable` — zen_session_manager.rs.
// `src/zen/sessionstore/ZenSessionManager.sys.mjs:585` (Q2077): the
// saveability predicate of the save flow — three flag negations plus
// the `!!spaces?.length` leg. Probe b353_probe.js W1-W10. The
// consumer saveState (name-only — the B348 lesson) filters the
// window list with it before the collect chain runs.
use rewritten_rust::zen::sessionstore::zen_session_manager::{
    is_window_saveable, WindowSaveableProbe,
};

fn probe(is_popup: bool, is_taskbar: bool, unsynced: bool, spaces_len: Option<usize>) -> bool {
    is_window_saveable(&WindowSaveableProbe {
        is_popup,
        is_taskbar_tab: is_taskbar,
        is_zen_unsynced: unsynced,
        spaces_len,
    })
}

#[test]
fn unit_all_flags_false_spaces_nonempty() {
    // W1 — the happy path: every flag false + spaces length 1.
    assert!(probe(false, false, false, Some(1)));
}

#[test]
fn unit_flag_legs_reject() {
    // W2/W3/W4 — each flag true rejects (the AND chain, legs :587-589).
    assert!(!probe(true, false, false, Some(1)));
    assert!(!probe(false, true, false, Some(1)));
    assert!(!probe(false, false, true, Some(1)));
}

#[test]
fn edge_spaces_length_zero_rejects() {
    // W5 — Some(0): the double negation turns length 0 into false
    // ("Still starting up or already tearing down", :590 comment).
    assert!(!probe(false, false, false, Some(0)));
}

#[test]
fn edge_spaces_nullish_rejects() {
    // W6/W7 — None is the `?.` nullish short-circuit: undefined
    // length, !!undefined false.
    assert!(!probe(false, false, false, None));
}

#[test]
fn behavioral_spaces_three_passes() {
    // W8 — a non-empty space list passes the last leg.
    assert!(probe(false, false, false, Some(3)));
}

#[test]
fn purity_repeated_reads() {
    // W9 — the predicate is pure: identical reads, identical answers.
    assert_eq!([probe(false, false, false, Some(2)); 3], [true, true, true]);
}

#[test]
fn edge_all_flags_true_no_spaces() {
    // W10 — short-circuit: the FIRST flag decides; the spaces leg is
    // never observed (result stable false).
    assert!(!probe(true, true, true, None));
}

#[test]
fn family_zero_control_minimal_probe() {
    // G7-analog — the minimal all-false probe with a nullish space
    // list: false (the zero control of the family).
    assert!(!probe(false, false, false, None));
}
