// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updateBoostSizeOverride(browser,
// sizeOverride, disable = false)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:93` (Q0529 — size 9):
// the f64 TRUTHINESS + isFinite + !==1||disable guard + the
// setZoom leg. Citation: ZenBoostsManager.sys.mjs:93 — the queue
// row Q0529 (own line, exact, no range). Pins from probe
// b241_probe.js P3 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::update_boost_size_override;
use std::cell::RefCell;

fn run_ubso(order: &RefCell<Vec<String>>, browser: u64, size: f64, disable: bool) {
    update_boost_size_override(browser, size, disable, |handle, value| {
        order
            .borrow_mut()
            .push(format!("setZoom:{handle}:{}", value));
    });
}

// The INDEPENDENT reference: the JS outcome table from the probe
// P3 matrix (the expectations come from the Node host-language
// semantics — NOT a Rust re-derivation of the port predicate).
fn js_set_zoom_expected(size: f64, disable: bool) -> bool {
    // JS: size && isFinite(size) && (size !== 1 || disable) —
    // enumerated per the probe matrix (the falsy family 0/-0/NaN;
    // the non-finite family ±Infinity; the 1.0×disable pair; the
    // ordinary values).
    if size.is_nan() {
        return false; // JS NaN — falsy.
    }
    if size == 0.0 {
        return false; // JS 0 / -0 — falsy.
    }
    if !size.is_finite() {
        return false; // JS ±Infinity — isFinite false.
    }
    size != 1.0 || disable
}

#[test]
fn unit_reference_matrix() {
    // The port outcome equals the independent JS-table reference
    // across the f64 matrix.
    let cases: [(f64, bool); 9] = [
        (0.0, false),
        (-0.0, false),
        (f64::NAN, false),
        (f64::INFINITY, false),
        (f64::NEG_INFINITY, false),
        (1.0, false),
        (1.0, true),
        (2.5, false),
        (0.5, false),
    ];
    for (size, disable) in cases {
        let port = RefCell::new(Vec::new());
        run_ubso(&port, 7, size, disable);
        let expected = js_set_zoom_expected(size, disable);
        assert_eq!(
            port.borrow().len(),
            if expected { 1 } else { 0 },
            "size={size} disable={disable}"
        );
        if expected {
            assert_eq!(port.borrow()[0], format!("setZoom:7:{size}"));
        }
    }
}

#[test]
fn falsy_zero_family() {
    // The falsy-zero family: 0.0 / -0.0 / NaN — NO setZoom (the
    // JS truthiness mirror; probe P3 falsy witnesses).
    for size in [0.0_f64, -0.0, f64::NAN] {
        let order = RefCell::new(Vec::new());
        run_ubso(&order, 7, size, false);
        assert_eq!(order.borrow().len(), 0, "size={size}");
    }
}

#[test]
fn non_finite_family() {
    // The non-finite family: ±Infinity — NO setZoom (the
    // explicit isFinite leg; probe P3 inf witnesses).
    for size in [f64::INFINITY, f64::NEG_INFINITY] {
        let order = RefCell::new(Vec::new());
        run_ubso(&order, 7, size, false);
        assert_eq!(order.borrow().len(), 0, "size={size}");
    }
}

#[test]
fn one_without_disable_skips() {
    // 1.0 WITHOUT disable — the (x !== 1 || disable) comparison
    // skips (probe P3 one-nodefault witness).
    let order = RefCell::new(Vec::new());
    run_ubso(&order, 7, 1.0, false);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn one_with_disable_sets() {
    // 1.0 WITH disable — the setZoom leg fires (probe P3
    // one-disable witness — the Display «1»).
    let order = RefCell::new(Vec::new());
    run_ubso(&order, 7, 1.0, true);
    assert_eq!(*order.borrow(), vec!["setZoom:7:1".to_string()]);
}

#[test]
fn ordinary_values_set() {
    // The ordinary values (2.5 / 0.5 / -2.5) — setZoom fires
    // with the verbatim f64 Display (probe P3 witnesses).
    let order = RefCell::new(Vec::new());
    run_ubso(&order, 3, 2.5, false);
    assert_eq!(*order.borrow(), vec!["setZoom:3:2.5".to_string()]);
    let order2 = RefCell::new(Vec::new());
    run_ubso(&order2, 3, 0.5, false);
    assert_eq!(*order2.borrow(), vec!["setZoom:3:0.5".to_string()]);
    let order3 = RefCell::new(Vec::new());
    run_ubso(&order3, 3, -2.5, false);
    assert_eq!(*order3.borrow(), vec!["setZoom:3:-2.5".to_string()]);
}

#[test]
fn set_zoom_args_order() {
    // The setZoom leg carries (browser, size) in the JS argument
    // order — the handle FIRST, the size SECOND.
    let order = RefCell::new(Vec::new());
    run_ubso(&order, 42, 3.5, false);
    assert_eq!(order.borrow()[0], "setZoom:42:3.5");
}

#[test]
fn literal_leg_counts() {
    // The counts: guard 0; setZoom 1.
    let guard = RefCell::new(Vec::new());
    run_ubso(&guard, 1, 1.0, false);
    assert_eq!(guard.borrow().len(), 0);
    let set = RefCell::new(Vec::new());
    run_ubso(&set, 1, 2.0, false);
    assert_eq!(set.borrow().len(), 1);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the guard arms stable (no drift).
    for i in 0..1000u64 {
        let size = if i % 4 == 0 {
            0.0
        } else if i % 4 == 1 {
            f64::NAN
        } else if i % 4 == 2 {
            1.0
        } else {
            2.5
        };
        let disable = i % 5 == 0;
        let order = RefCell::new(Vec::new());
        run_ubso(&order, i, size, disable);
        let expected = js_set_zoom_expected(size, disable);
        assert_eq!(
            order.borrow().len(),
            if expected { 1 } else { 0 },
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX browser + the 1e300 size (the full-decimal
    // Display — lesson 7) — the extremes flow verbatim.
    let order = RefCell::new(Vec::new());
    run_ubso(&order, u64::MAX, 1e300, false);
    assert_eq!(
        *order.borrow(),
        vec![format!("setZoom:{}:{}", u64::MAX, 1e300)]
    );
}
