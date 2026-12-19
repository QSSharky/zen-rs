// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `static swipeAnimationEnd()` —
// `src/zen/library/ZenLibrary.mjs:779-782` (Q1372 — size 4):
// the cancel-animation completion hook. Citation:
// ZenLibrary.mjs:779 — the queue row Q1372 (own line, exact,
// no range). Pins from probe b323_probe.js (54/54 — Node v24
// host-language reimplementation).
use rewritten_rust::zen::library::zen_library::swipe_animation_end;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_handle_verbatim() {
    // SE1: the leg receives the handle VERBATIM.
    let seen = RefCell::new(Vec::<u64>::new());
    swipe_animation_end(7, |h: u64| seen.borrow_mut().push(h));
    assert_eq!(seen.borrow().as_slice(), [7]);
}

#[test]
fn unit_zero_handle_fires() {
    // SE2: THE QUIRK — NO guard: handle 0 ALSO fires (the JS
    // would proceed to the method call; the port mirrors
    // unconditional — panic! FORBIDDEN).
    let fired = RefCell::new(0usize);
    swipe_animation_end(0, |_: u64| *fired.borrow_mut() += 1);
    assert_eq!(*fired.borrow(), 1);
}

#[test]
fn unit_max_handle_fires() {
    // SE2 chain: u64::MAX fires (the domain is total).
    let fired = RefCell::new(0usize);
    swipe_animation_end(u64::MAX, |_: u64| *fired.borrow_mut() += 1);
    assert_eq!(*fired.borrow(), 1);
}

#[test]
fn unit_leg_once_per_call() {
    // SE1 chain: EXACTLY once per call.
    let fired = RefCell::new(0usize);
    swipe_animation_end(3, |_: u64| *fired.borrow_mut() += 1);
    assert_eq!(*fired.borrow(), 1);
}

#[test]
fn unit_repeat_calls() {
    // SE1 chain: two calls — two fires.
    let fired = RefCell::new(0usize);
    swipe_animation_end(3, |_: u64| *fired.borrow_mut() += 1);
    swipe_animation_end(3, |_: u64| *fired.borrow_mut() += 1);
    assert_eq!(*fired.borrow(), 2);
}

#[test]
fn unit_handle_passthrough_mid() {
    // SE1 chain: a mid-domain handle passes through.
    let seen = RefCell::new(Vec::<u64>::new());
    swipe_animation_end(123456789, |h: u64| seen.borrow_mut().push(h));
    assert_eq!(seen.borrow().as_slice(), [123456789]);
}

#[test]
fn unit_purity_x1000() {
    // SE3: the hook is PURE — 1000 runs.
    for _ in 0..1000 {
        let fired = RefCell::new(0usize);
        swipe_animation_end(3, |_: u64| *fired.borrow_mut() += 1);
        assert_eq!(*fired.borrow(), 1);
    }
}
