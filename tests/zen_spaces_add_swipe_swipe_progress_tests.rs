// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `swipeProgress(gestureAmount)` —
// `src/zen/spaces/ZenSpaceAddSwipe.mjs:162-191`
// (Q2575): the gesture-to-progress computer (the swipe-add
// family). Pins from probe b322_probe.js (57/57 — Node v24
// host-language reimplementation).
use rewritten_rust::zen::spaces::add_swipe::swipe_progress;
use std::cell::RefCell;

fn is_neg_zero(f: f64) -> bool {
    f == 0.0 && f.is_sign_negative()
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_left_rubber_literal() {
    // SP1: left side (libraryOnRight=false), gesture=0.4 —
    // translation=-0.4, delta=-0.5 — the lower rubber branch —
    // the probe literal (tolerance 1e-12).
    let seen = RefCell::new(Vec::<f64>::new());
    swipe_progress(
        0.4,
        false,
        |_: f64, _: f64, _: f64| -0.03625384938440362_f64,
        |v: f64| seen.borrow_mut().push(v),
    );
    assert!((seen.borrow()[0] - (-0.03625384938440362_f64)).abs() < 1e-12);
}

#[test]
fn unit_right_else_exact() {
    // SP2: right side, gesture=0.4 — delta=0.5 — the else branch
    // (the raw delta, EXACT).
    let seen = RefCell::new(Vec::<f64>::new());
    swipe_progress(
        0.4,
        true,
        |_: f64, _: f64, _: f64| 0.0,
        |v: f64| seen.borrow_mut().push(v),
    );
    assert_eq!(seen.borrow()[0], 0.5_f64);
}

#[test]
fn unit_upper_rubber_literal() {
    // SP3: right side, gesture=1.6 — delta=2 — the upper rubber
    // branch (1 + rb(1, ...)) — the probe literal.
    let seen = RefCell::new(Vec::<f64>::new());
    swipe_progress(
        1.6,
        true,
        |_: f64, _: f64, _: f64| 0.065935990792872_f64,
        |v: f64| seen.borrow_mut().push(v),
    );
    assert!((seen.borrow()[0] - 1.065935990792872_f64).abs() < 1e-12);
}

#[test]
fn unit_neg_zero_delta_passthrough() {
    // SP4: gesture=0 left — translation=-0, delta=-0 — `-0 < 0` is
    // false — the else passthrough keeps the -0 (Object.is).
    let seen = RefCell::new(Vec::<f64>::new());
    swipe_progress(
        0.0,
        false,
        |_: f64, _: f64, _: f64| 99.0,
        |v: f64| seen.borrow_mut().push(v),
    );
    assert!(is_neg_zero(seen.borrow()[0]));
}

#[test]
fn unit_nan_rides_else() {
    // SP5: NaN gesture — both comparisons false — the else branch
    // — the setter receives NaN.
    let seen = RefCell::new(Vec::<f64>::new());
    swipe_progress(
        f64::NAN,
        true,
        |_: f64, _: f64, _: f64| 0.0,
        |v: f64| seen.borrow_mut().push(v),
    );
    assert!(seen.borrow()[0].is_nan());
}

#[test]
fn unit_boundary_one_is_else() {
    // SP6: delta=1 (gesture=0.8 right) — NOT `> 1` — the else
    // branch — exactly 1.
    let seen = RefCell::new(Vec::<f64>::new());
    swipe_progress(
        0.8,
        true,
        |_: f64, _: f64, _: f64| 99.0,
        |v: f64| seen.borrow_mut().push(v),
    );
    assert_eq!(seen.borrow()[0], 1.0_f64);
}

#[test]
fn unit_constants_verbatim() {
    // The rubber seam receives the VERBATIM constants (0.2, 0.08)
    // and the delta argument (SP1 chain: delta=-0.5).
    let args = RefCell::new(Vec::<(f64, f64, f64)>::new());
    swipe_progress(
        0.4,
        false,
        |o: f64, d: f64, c: f64| {
            args.borrow_mut().push((o, d, c));
            0.0
        },
        |_: f64| {},
    );
    let captured = args.borrow();
    assert_eq!(captured.len(), 1);
    assert_eq!(captured[0], (-0.5_f64, 0.2_f64, 0.08_f64));
}

#[test]
fn unit_purity_x1000() {
    // SP7: the computer is PURE — 1000 identical runs.
    for _ in 0..1000 {
        let seen = RefCell::new(Vec::<f64>::new());
        swipe_progress(
            0.8,
            true,
            |_: f64, _: f64, _: f64| 99.0,
            |v: f64| seen.borrow_mut().push(v),
        );
        assert_eq!(seen.borrow()[0], 1.0_f64);
    }
}
