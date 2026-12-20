// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `shortcut_switch_to` —
// zen/spaces/manager_getters.rs (B404); original
// src/zen/spaces/ZenSpaceManager.mjs:3441-3449 (Q2777). Pins from
// probe b404_probe.js 78/78 (SS1-SS7; Node v24 host-language
// reimplementation; NOT original-code runs). The bounds guard
// `index >= workspaces.length || index < 0` → early return; the
// switch leg passes workspaces[index] with an EMPTY options tail
// (this call site has no ...args) — the result discarded. QUIRK
// (recorded in the port doc, NOT tested — i64 has no NaN): a JS NaN
// index passes BOTH comparisons → changeWorkspace(undefined);
// UNREACHABLE from the shortcut source.
use rewritten_rust::zen::spaces::shortcut_switch_to;
use std::cell::RefCell;

fn ws_list() -> Vec<&'static str> {
    vec!["w0", "w1", "w2"]
}

#[test]
fn unit_in_range_middle() {
    // SS1: index in range → change receives workspaces[index] — the
    // EXACT element — with an EMPTY options tail (no ...args here).
    let workspaces = ws_list();
    let seen = RefCell::new(Vec::<String>::new());
    let opts_len = RefCell::new(usize::MAX);
    shortcut_switch_to(1, &workspaces, |ws, opts| {
        seen.borrow_mut().push((*ws).to_string());
        *opts_len.borrow_mut() = opts.len();
    });
    assert_eq!(*seen.borrow(), vec!["w1".to_string()]);
    assert_eq!(*opts_len.borrow(), 0);
}

#[test]
fn unit_index_at_length_no_call() {
    // SS2: index === length → the guard rejects, NO change call.
    let workspaces = ws_list();
    let calls = RefCell::new(0);
    shortcut_switch_to(3, &workspaces, |_, _| {
        *calls.borrow_mut() += 1;
    });
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn unit_negative_index_no_call() {
    // SS3: index < 0 → the guard rejects, NO change call.
    let workspaces = ws_list();
    let calls = RefCell::new(0);
    shortcut_switch_to(-1, &workspaces, |_, _| {
        *calls.borrow_mut() += 1;
    });
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn unit_empty_list_no_call() {
    // SS4: the empty workspaces list → 0 >= 0 → NO change call.
    let workspaces: Vec<&str> = Vec::new();
    let calls = RefCell::new(0);
    shortcut_switch_to(0, &workspaces, |_, _| {
        *calls.borrow_mut() += 1;
    });
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn unit_last_index() {
    // SS5: the last valid index → the LAST element.
    let workspaces = ws_list();
    let seen = RefCell::new(Vec::<String>::new());
    shortcut_switch_to(2, &workspaces, |ws, _| {
        seen.borrow_mut().push((*ws).to_string());
    });
    assert_eq!(*seen.borrow(), vec!["w2".to_string()]);
}

#[test]
fn unit_out_of_bounds_high_no_call() {
    // The high leg of the guard: index far beyond the length →
    // NO change call (the port models i64 — the JS NaN quirk is
    // unreachable and recorded in the port doc).
    let workspaces = ws_list();
    let calls = RefCell::new(0);
    shortcut_switch_to(99, &workspaces, |_, _| {
        *calls.borrow_mut() += 1;
    });
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn behavioral_negative_leg_checked_first_no_panic() {
    // The house guard pattern (manager_getters.rs:1822 precedent):
    // the NEGATIVE leg is checked FIRST so the `as usize` cast is
    // clippy-safe — index=-5 with a 3-element list: no call, no
    // panic (the cast would be huge if evaluated, but it is not).
    let workspaces = ws_list();
    let calls = RefCell::new(0);
    shortcut_switch_to(-5, &workspaces, |_, _| {
        *calls.borrow_mut() += 1;
    });
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn behavioral_single_element_boundaries() {
    // The 1-element list: index 0 calls, index 1 rejects (the
    // length boundary), index -1 rejects (the negative boundary).
    let workspaces = vec!["only"];
    let seen = RefCell::new(Vec::<String>::new());
    shortcut_switch_to(0, &workspaces, |ws, _| {
        seen.borrow_mut().push((*ws).to_string());
    });
    shortcut_switch_to(1, &workspaces, |_, _| panic!("index 1 must be rejected"));
    shortcut_switch_to(-1, &workspaces, |_, _| panic!("index -1 must be rejected"));
    assert_eq!(*seen.borrow(), vec!["only".to_string()]);
}
