// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `followOwnOverflow` (the overflow
// listener closure) — `src/zen/spaces/ZenSpace.mjs:451` (Q2547):
// the target-identity guard around the follow effect. Pins from
// probe b124_probe.js P6/P7/P8 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::follow_own_overflow;

const SCROLLBOX: u64 = 77;

#[test]
fn unit_same_target_fires_follow() {
    // P6a: === identity — the follow effect runs.
    let fired = std::cell::Cell::new(false);
    follow_own_overflow(SCROLLBOX, SCROLLBOX, || fired.set(true));
    assert!(fired.get());
}

#[test]
fn unit_foreign_target_silence() {
    // P6b: a foreign target — the guard is silent (the listener
    // is registered on the scrollbox but guards re-dispatched
    // events, :457-460 host-side).
    let fired = std::cell::Cell::new(false);
    follow_own_overflow(1, SCROLLBOX, || fired.set(true));
    assert!(!fired.get());
}

#[test]
fn unit_zero_identity() {
    // The guard compares handle VALUES: 0 vs 0 fires, 0 vs the
    // scrollbox does not (no coercion games — === strictness).
    let fired = std::cell::Cell::new(false);
    follow_own_overflow(0, SCROLLBOX, || fired.set(true));
    assert!(!fired.get());
    follow_own_overflow(0, 0, || fired.set(true));
    assert!(fired.get());
}

#[test]
fn unit_follow_fires_exactly_once() {
    // EXACTLY one follow per matching event (no double-fire).
    let calls = std::cell::Cell::new(0_usize);
    follow_own_overflow(SCROLLBOX, SCROLLBOX, || calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:452-454): strict
    // equality on the handles gates the follow.
    let reference = |target: u64, scrollbox: u64| target == scrollbox;
    for target in [0_u64, 1, SCROLLBOX, u64::MAX] {
        let fired = std::cell::Cell::new(false);
        follow_own_overflow(target, SCROLLBOX, || fired.set(true));
        assert_eq!(fired.get(), reference(target, SCROLLBOX), "target={target}");
    }
}

#[test]
fn family_link_q2546_seam() {
    // The follow seam IS the Q2546 lambda-tail
    // (`follow = () => this.#watchSelectedTab()`, :450): modeled
    // here as a plain effect; the guard is the ONLY logic in
    // this row.
    let followed = std::cell::Cell::new(false);
    let watch_selected_tab = || followed.set(true);
    follow_own_overflow(SCROLLBOX, SCROLLBOX, watch_selected_tab);
    assert!(followed.get());
}

#[test]
fn family_literals_link_q2535() {
    // P7b: the listener targets are the Q2535/Q2536 literals
    // ("overflow"/"underflow", :457-460 host-side) — the guard
    // sees only the event TARGET, the literal routing stays in
    // update_overflow.
    let log = std::cell::RefCell::new(Vec::new());
    use rewritten_rust::zen::spaces::update_overflow;
    update_overflow(true, true, |t| log.borrow_mut().push(t.to_string()));
    let fired = std::cell::Cell::new(false);
    follow_own_overflow(SCROLLBOX, SCROLLBOX, || fired.set(true));
    assert_eq!(*log.borrow(), vec!["overflow".to_string()]);
    assert!(fired.get());
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the guard outcome follows the handle identity
    // deterministically.
    for i in 0..1000 {
        let target = if i % 2 == 0 {
            SCROLLBOX
        } else {
            1000 + i as u64
        };
        let fired = std::cell::Cell::new(false);
        follow_own_overflow(target, SCROLLBOX, || fired.set(true));
        assert_eq!(fired.get(), i % 2 == 0, "i={i}");
    }
}

#[test]
fn security_no_surface() {
    // Handles are inert u64s; the guard is a pure equality test —
    // no interpretation surface (extreme handles included).
    for target in [u64::MAX, u64::MIN, SCROLLBOX] {
        let fired = std::cell::Cell::new(false);
        follow_own_overflow(target, SCROLLBOX, || fired.set(true));
        assert_eq!(fired.get(), target == SCROLLBOX);
    }
}
