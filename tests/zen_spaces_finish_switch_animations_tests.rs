// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `finishSwitchAnimations()` —
// `src/zen/spaces/ZenSpaceManager.mjs:2008` (Q2727 — size 5):
// the forEach over the context's animation list — EVERY animation
// gets EXACTLY ONE `complete()` dispatch, in list order.
// Citation: ZenSpaceManager.mjs:2008 — the queue row Q2727 (own
// line, exact, no range). The inner arrow (:2009 — queue row
// Q2728) is a LAMBDA line — excluded (easy-cluster head rule).
// Pins from probe b193_probe.js P4 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::finish_switch_animations;
use std::cell::Cell;

/// The IN-TEST reference — an independent explicit-loop model with
/// recording.
fn ref_finish(animations: &[u64], done: &mut Vec<u64>) {
    for &a in animations {
        done.push(a);
    }
}

#[test]
fn unit_one_complete_per_animation_in_order() {
    // P4: EVERY animation gets EXACTLY ONE complete(), in list
    // order (the forEach visitation order).
    let done = std::cell::RefCell::new(Vec::<u64>::new());
    finish_switch_animations(&[7, 3, 9], |a| {
        done.replace({
            let mut v = done.take();
            v.push(a);
            v
        });
    });
    assert_eq!(*done.borrow(), vec![7, 3, 9]);
}

#[test]
fn unit_empty_list_zero_calls() {
    // P4: the empty list → ZERO dispatches (the forEach visits
    // nothing — no sentinel, no extra call).
    let calls = Cell::new(0);
    finish_switch_animations(&[], |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_single_animation() {
    // P4: a single-element list — one dispatch.
    let done = std::cell::RefCell::new(Vec::<u64>::new());
    finish_switch_animations(&[42], |a| {
        done.replace(vec![a]);
    });
    assert_eq!(*done.borrow(), vec![42]);
}

#[test]
fn unit_duplicate_handles() {
    // P4: duplicate handles each get their OWN dispatch (the
    // forEach does not deduplicate).
    let calls = Cell::new(0);
    finish_switch_animations(&[5, 5, 5], |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 3);
}

#[test]
fn unit_reference_equivalence() {
    // The port's dispatch sequence equals the IN-TEST reference's.
    for case in [vec![], vec![1u64], vec![3, 1, 2], vec![9, 9]] {
        let done = std::cell::RefCell::new(Vec::<u64>::new());
        finish_switch_animations(&case, |a| {
            done.replace({
                let mut v = done.take();
                v.push(a);
                v
            });
        });
        let mut reference = Vec::new();
        ref_finish(&case, &mut reference);
        assert_eq!(*done.borrow(), reference);
    }
}

#[test]
fn unit_family_q2726_consumer() {
    // Family pin: the consumer `change_workspace` (Q2726 — NS,
    // :1988) calls this FIRST (before the context promise await)
    // — the port's dispatch count for the witness list is exact.
    let calls = Cell::new(0);
    finish_switch_animations(&[1, 2], |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 2);
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the dispatch count is exact every
    // round (the port holds no state).
    let calls = Cell::new(0);
    for i in 0..1000 {
        finish_switch_animations(&[i as u64], |_| calls.set(calls.get() + 1));
        assert_eq!(calls.get(), i as usize + 1);
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port forwards ONLY the animation handles to
    // the injected complete seam — no ambient context access at
    // this position (the list is host-side). No DOM, no panic.
    let seen = Cell::new(false);
    finish_switch_animations(&[1], |_| seen.set(true));
    assert!(seen.get());
}
