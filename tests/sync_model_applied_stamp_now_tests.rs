// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#appliedStampNow()` —
// `src/zen/sync/ZenSpacesSyncModel.sys.mjs:173` (Q2947 — size 8):
// the projection-generation read + the skew-window reset (the Map
// clear + the gen write). Citation: ZenSpacesSyncModel.sys.mjs:173 —
// the queue row Q2947 (own line, exact, no range). Pins from probe
// b333_probe.js A1-A5 (Node host-language reimplementation; NOT
// original-code runs). IN-CLUSTER: the stamp pair (the currentStamp
// delegation rides the seam — the companion bin
// sync_model_current_stamp_tests.rs witnesses the delegate shape).
use rewritten_rust::zen::sync::model::applied_stamp_now;
use std::cell::RefCell;
use std::rc::Rc;

struct Recorder {
    stamp: u64,
    clear_calls: u32,
    stamp_calls: u32,
}

// The seams share ONE RefCell recorder (lesson 80: independent
// capture legs — the two FnOnce closures borrow the shared recorder).
fn run(rec: &Rc<RefCell<Recorder>>, gen: &mut u64) -> u64 {
    let r1 = Rc::clone(rec);
    let r2 = Rc::clone(rec);
    applied_stamp_now(
        move || {
            let mut r = r1.borrow_mut();
            r.stamp_calls += 1;
            r.stamp
        },
        gen,
        move || {
            let mut r = r2.borrow_mut();
            r.clear_calls += 1;
        },
    )
}

fn rec(stamp: u64) -> Rc<RefCell<Recorder>> {
    Rc::new(RefCell::new(Recorder {
        stamp,
        clear_calls: 0,
        stamp_calls: 0,
    }))
}

// A1: equal stamp → NO clear, gen untouched, the stamp returns.
#[test]
fn stamp_equal_no_reset() {
    let r = rec(5);
    let mut gen = 5u64;
    assert_eq!(run(&r, &mut gen), 5);
    let b = r.borrow();
    assert_eq!(b.clear_calls, 0); // the leg witness
    assert_eq!(gen, 5);
}

// A2: skew → the clear fires + the gen writes + the stamp returns.
#[test]
fn stamp_skew_resets() {
    let r = rec(7);
    let mut gen = 5u64;
    assert_eq!(run(&r, &mut gen), 7);
    assert_eq!(r.borrow().clear_calls, 1);
    assert_eq!(gen, 7); // the gen written to the stamp (:177)
}

// A3: the second call with the same stamp → silent (the gen already
// updated — the skew window closed).
#[test]
fn stamp_second_call_silent() {
    let r = rec(7);
    let mut gen = 5u64;
    run(&r, &mut gen);
    let out = run(&r, &mut gen);
    assert_eq!(out, 7);
    assert_eq!(r.borrow().clear_calls, 1); // only the first call cleared
    assert_eq!(gen, 7);
}

// A4: the stamp resolver fires EXACTLY ONCE per call.
#[test]
fn stamp_resolver_once() {
    let r = rec(3);
    let mut gen = 0u64;
    run(&r, &mut gen);
    assert_eq!(r.borrow().stamp_calls, 1);
}

// A5: the gen lifecycle across calls (0 → 5 → 5 → 7): two resets.
#[test]
fn stamp_gen_lifecycle() {
    let r5 = rec(5);
    let mut gen = 0u64;
    assert_eq!(run(&r5, &mut gen), 5);
    assert_eq!(run(&r5, &mut gen), 5); // equal — silent
    let r7 = rec(7);
    assert_eq!(run(&r7, &mut gen), 7);
    assert_eq!(gen, 7);
    assert_eq!(r5.borrow().clear_calls, 1);
    assert_eq!(r7.borrow().clear_calls, 1);
}

// A6: the zero-gen start with stamp 0 → equal (0 !== 0 is false —
// NO reset on the very first call).
#[test]
fn stamp_zero_gen_equal() {
    let r = rec(0);
    let mut gen = 0u64;
    assert_eq!(run(&r, &mut gen), 0);
    assert_eq!(r.borrow().clear_calls, 0);
    assert_eq!(gen, 0);
}

// A7: the large stamp rides VERBATIM (u64 domain).
#[test]
fn stamp_large_value() {
    let r = rec(u64::MAX);
    let mut gen = 1u64;
    assert_eq!(run(&r, &mut gen), u64::MAX);
    assert_eq!(gen, u64::MAX);
    assert_eq!(r.borrow().clear_calls, 1);
}
