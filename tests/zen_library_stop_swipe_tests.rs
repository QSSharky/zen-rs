// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `static stopSwipe(direction)` —
// `src/zen/library/ZenLibrary.mjs:759-774` (Q1371 — size 15):
// the swipe-stop hook. Citation: ZenLibrary.mjs:759 — the
// queue row Q1371 (own line, exact, no range). Pins from probe
// b377_probe.js (38/38 — Node v24 host-language
// reimplementation). The #shouldUnfreezeSwipe state rides
// `&mut bool` (the keep_open_while precedent).
use rewritten_rust::zen::library::library_ops::stop_swipe;
use std::cell::RefCell;

// --- >= 7 tests ---------------------------------------------------------

#[test]
fn unit_dir1_no_flip_target0() {
    // W1: libraryOnRight false + direction 1 — NO flip: target
    // Math.max(-1, 0) = 0.
    let target = RefCell::new(f64::NAN);
    let mut unfreeze = true;
    {
        let target = &target;
        stop_swipe(
            5,
            false,
            1.0,
            |t| *target.borrow_mut() = t,
            |_| {},
            &mut unfreeze,
            || true,
        );
    }
    assert_eq!(*target.borrow(), 0.0);
}

#[test]
fn unit_dirneg1_target1() {
    // W2: libraryOnRight false + direction -1 — target
    // Math.max(1, 0) = 1.
    let target = RefCell::new(f64::NAN);
    let mut unfreeze = true;
    {
        let target = &target;
        stop_swipe(
            5,
            false,
            -1.0,
            |t| *target.borrow_mut() = t,
            |_| {},
            &mut unfreeze,
            || true,
        );
    }
    assert_eq!(*target.borrow(), 1.0);
}

#[test]
fn unit_flip_dir1_target1() {
    // W3: libraryOnRight true + direction 1 — flip: target
    // Math.max(1, 0) = 1.
    let target = RefCell::new(f64::NAN);
    let mut unfreeze = true;
    {
        let target = &target;
        stop_swipe(
            5,
            true,
            1.0,
            |t| *target.borrow_mut() = t,
            |_| {},
            &mut unfreeze,
            || true,
        );
    }
    assert_eq!(*target.borrow(), 1.0);
}

#[test]
fn unit_flip_dirneg1_target0() {
    // W4: libraryOnRight true + direction -1 — flip: target
    // Math.max(-1, 0) = 0.
    let target = RefCell::new(f64::NAN);
    let mut unfreeze = true;
    {
        let target = &target;
        stop_swipe(
            5,
            true,
            -1.0,
            |t| *target.borrow_mut() = t,
            |_| {},
            &mut unfreeze,
            || true,
        );
    }
    assert_eq!(*target.borrow(), 0.0);
}

#[test]
fn unit_handle_rides() {
    // W5: end_swipe_action receives the instance handle
    // VERBATIM (the swipe_animation_end precedent).
    let seen = RefCell::new(0u64);
    let mut unfreeze = true;
    {
        let seen = &seen;
        stop_swipe(
            77,
            false,
            1.0,
            |_| {},
            |h| *seen.borrow_mut() = h,
            &mut unfreeze,
            || true,
        );
    }
    assert_eq!(*seen.borrow(), 77);
}

#[test]
fn unit_unfreeze_false() {
    // W6: the #shouldUnfreezeSwipe write — EXACTLY false.
    let mut unfreeze = true;
    stop_swipe(5, false, 1.0, |_| {}, |_| {}, &mut unfreeze, || true);
    assert!(!unfreeze);
}

#[test]
fn unit_returns_is_open() {
    // W7: the return rides get_is_open (true AND false).
    let mut unfreeze = true;
    let out_true = stop_swipe(5, false, 1.0, |_| {}, |_| {}, &mut unfreeze, || true);
    let mut unfreeze2 = true;
    let out_false = stop_swipe(5, false, 1.0, |_| {}, |_| {}, &mut unfreeze2, || false);
    assert!(out_true);
    assert!(!out_false);
}

#[test]
fn unit_order() {
    // W8: order — animate → end → set → get (JS statement
    // order; the get_is_open read is LAST).
    let order: RefCell<Vec<usize>> = RefCell::new(Vec::new());
    let mut unfreeze = true;
    {
        let order = &order;
        stop_swipe(
            5,
            false,
            1.0,
            |_| order.borrow_mut().push(1),
            |_| order.borrow_mut().push(2),
            &mut unfreeze,
            || {
                order.borrow_mut().push(4);
                true
            },
        );
    }
    // The set leg (3) has no observable seam — the write
    // itself is W6's witness; the order pins animate(1) →
    // end(2) → get(4).
    assert_eq!(*order.borrow(), vec![1, 2, 4]);
}

#[test]
fn unit_clamp() {
    // W9: Math.max clamp — direction 5 → max(-5, 0) = 0;
    // direction -5 → 5 (the target never goes below 0).
    let t1 = RefCell::new(f64::NAN);
    let t2 = RefCell::new(f64::NAN);
    let mut unfreeze = true;
    {
        let t1 = &t1;
        let t2 = &t2;
        stop_swipe(
            5,
            false,
            5.0,
            |t| *t1.borrow_mut() = t,
            |_| {},
            &mut unfreeze,
            || true,
        );
        stop_swipe(
            5,
            false,
            -5.0,
            |t| *t2.borrow_mut() = t,
            |_| {},
            &mut unfreeze,
            || true,
        );
    }
    assert_eq!((*t1.borrow(), *t2.borrow()), (0.0, 5.0));
}

#[test]
fn unit_zero_direction_target0() {
    // W9 chain: direction 0 — target Math.max(-0, 0) = 0 (the
    // -0/+0 domain: Rust f64::max(-0.0, 0.0) — the recorded
    // NaN/-0 quirk lives OUTSIDE the realistic ±1/0 domain).
    let target = RefCell::new(f64::NAN);
    let mut unfreeze = true;
    {
        let target = &target;
        stop_swipe(
            5,
            false,
            0.0,
            |t| *target.borrow_mut() = t,
            |_| {},
            &mut unfreeze,
            || true,
        );
    }
    assert_eq!(*target.borrow(), 0.0);
}
