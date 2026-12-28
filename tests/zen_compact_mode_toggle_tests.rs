// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `toggle()` —
// `src/zen/compact-mode/ZenCompactMode.mjs:590-594` (Q0979 — size 5,
// easy): the compact-mode flip. Carrier domain: the preference READ
// rides an injected `bool` (the getter Q0958 host side — the
// `document.documentElement` attribute); the setter WRITE rides
// `impl FnOnce(bool)` (Q0960 is standing-deferred — dom=yes; its
// guards are NOT this port's concern). The return is the JS
// ASSIGNMENT-EXPRESSION value — the ASSIGNED `!preference` — NOT
// necessarily the post-set state (the setter may refuse: library-open
// / shouldBeCompact coercion / spam guard — recorded, NOT fixed).
// The JS `&&` on `_ignoreNextHover` may yield a falsy NON-bool (the
// left operand) — the port domain is the total `bool` (the B011
// carrier convention). Pins from probe b271_probe.js T1-T8 (Node
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::compact_mode::compact_state::{toggle, ToggleOutcome};
use std::cell::RefCell;

// T1: ENABLING path — old preference false + ignoreHover true:
// _ignoreNextHover = true && !false = true; the setter receives
// !false = true; the return (assignment-expression value) = true.
#[test]
fn t1_enable_path_flag_true_setter_true_return_true() {
    let captured = RefCell::new(Vec::new());
    let out: ToggleOutcome = toggle(true, false, |v| captured.borrow_mut().push(v));
    assert_eq!(out.ignore_next_hover, true);
    assert_eq!(out.assigned_preference, true);
    assert_eq!(*captured.borrow(), vec![true]);
}

// T2: DISABLING path — old preference true + ignoreHover true:
// _ignoreNextHover = true && !true = FALSE (the original comment:
// «Only ignore the next hover when we are enabling compact mode»);
// the setter receives false; the return = false.
#[test]
fn t2_disable_path_flag_false_only_enabling_ignores() {
    let captured = RefCell::new(Vec::new());
    let out = toggle(true, true, |v| captured.borrow_mut().push(v));
    assert_eq!(out.ignore_next_hover, false);
    assert_eq!(out.assigned_preference, false);
    assert_eq!(*captured.borrow(), vec![false]);
}

// T3: ignoreHover false + old false: the flag false (the && left
// operand is false); the setter true; the return true.
#[test]
fn t3_no_ignore_old_false() {
    let captured = RefCell::new(Vec::new());
    let out = toggle(false, false, |v| captured.borrow_mut().push(v));
    assert_eq!(out.ignore_next_hover, false);
    assert_eq!(out.assigned_preference, true);
    assert_eq!(*captured.borrow(), vec![true]);
}

// T4: ignoreHover false + old true: the flag false; the setter
// false; the return false.
#[test]
fn t4_no_ignore_old_true() {
    let captured = RefCell::new(Vec::new());
    let out = toggle(false, true, |v| captured.borrow_mut().push(v));
    assert_eq!(out.ignore_next_hover, false);
    assert_eq!(out.assigned_preference, false);
    assert_eq!(*captured.borrow(), vec![false]);
}

// T5: the assigned value is INDEPENDENT of ignore_hover — the
// assignment expression does not read the parameter (pin: both
// ignoreHover values yield the same assigned for each old state).
#[test]
fn t5_assigned_independent_of_ignore_hover() {
    for old in [false, true] {
        let a = toggle(true, old, |_| {});
        let b = toggle(false, old, |_| {});
        assert_eq!(a.assigned_preference, b.assigned_preference);
        assert_eq!(a.assigned_preference, !old);
    }
}

// T6: the setter seam receives EXACTLY !preference — the full
// combination table (the value pin).
#[test]
fn t6_setter_receives_not_preference() {
    for old in [false, true] {
        for ignore in [false, true] {
            let captured = RefCell::new(Vec::new());
            toggle(ignore, old, |v| captured.borrow_mut().push(v));
            assert_eq!(*captured.borrow(), vec![!old]);
        }
    }
}

// T7: the REFUSING setter (a no-op — the Q0960 guards may refuse:
// library-open / shouldBeCompact coercion / spam guard) does NOT
// change the return — the assignment-expression value is the
// ASSIGNED !preference regardless (the divergence quirk — pinned).
#[test]
fn t7_refusing_setter_return_unchanged() {
    let out = toggle(true, false, |_| {});
    assert_eq!(out.assigned_preference, true);
    let out2 = toggle(true, true, |_| {});
    assert_eq!(out2.assigned_preference, false);
}

// T8: the flag reads the OLD preference — a stateful setter that
// flips the state does NOT feed the flag computation (the &&
// operand is taken BEFORE the assignment).
#[test]
fn t8_flag_reads_old_preference_not_post_set() {
    let state = RefCell::new(false);
    let out = toggle(true, false, |v| *state.borrow_mut() = v);
    assert_eq!(out.ignore_next_hover, true); // from the OLD false
    assert_eq!(*state.borrow(), true); // the setter applied
    let state2 = RefCell::new(true);
    let out2 = toggle(true, true, |v| *state2.borrow_mut() = v);
    assert_eq!(out2.ignore_next_hover, false); // from the OLD true
    assert_eq!(*state2.borrow(), false);
}
