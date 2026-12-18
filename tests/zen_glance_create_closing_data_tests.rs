// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#createClosingDataFromOriginalPosition
// (originalPosition)` — `src/zen/glance/ZenGlanceManager.mjs:1338`
// (Q1264 — size 15 — PURE f64, no legs): the `parseFloat(x) || 0`
// TRUTHINESS mirror (the host performs the JS-faithful parseFloat;
// the port mirrors || 0 — 0/-0/NaN falsy → 0) + the clientX =
// left - width/2 / clientY = top - height/2 arithmetic + the
// return tuple (clientX, clientY, width, height — the JS field
// order). Citation: ZenGlanceManager.mjs:1338 — the queue row
// Q1264 (own line, exact, no range). Pins from probe b225_probe.js
// P4 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::glance::create_closing_data_from_original_position;

/// The IN-TEST reference — the || 0 mirror + the f64 arithmetic
/// (mirrors the probe: falsy 0/-0/NaN → 0; clientX = left - width/2;
/// clientY = top - height/2).
fn ref_ccd(top: f64, left: f64, width: f64, height: f64) -> (f64, f64, f64, f64) {
    let top = if top.is_nan() || top == 0.0 { 0.0 } else { top };
    let left = if left.is_nan() || left == 0.0 {
        0.0
    } else {
        left
    };
    let width = if width.is_nan() || width == 0.0 {
        0.0
    } else {
        width
    };
    let height = if height.is_nan() || height == 0.0 {
        0.0
    } else {
        height
    };
    (left - width / 2.0, top - height / 2.0, width, height)
}

#[test]
fn unit_reference_normal() {
    // P4: the reference normal path matches the harness.
    let result = create_closing_data_from_original_position(10.0, 3.0, 7.0, 4.0);
    assert_eq!(result, ref_ccd(10.0, 3.0, 7.0, 4.0));
}

#[test]
fn arithmetic_pins() {
    // P4: the arithmetic pins — 10 - 4/2 = 8 (clientY); 3 - 7/2 =
    // -0.5 (clientX); the raw dims flow through (7, 4).
    let result = create_closing_data_from_original_position(10.0, 3.0, 7.0, 4.0);
    assert_eq!(result, (-0.5, 8.0, 7.0, 4.0));
}

#[test]
fn truthiness_nan_zero() {
    // P4: the NaN corner (the parseFloat failure — the host passes
    // NaN) — all four → 0 (the || 0 mirror); the arithmetic
    // collapses to 0:0.
    let result = create_closing_data_from_original_position(f64::NAN, f64::NAN, f64::NAN, f64::NAN);
    assert_eq!(result, (0.0, 0.0, 0.0, 0.0));
}

#[test]
fn truthiness_zero_falsy() {
    // P4: the zero corner — 0 is falsy → 0 (the || 0 mirror; the
    // B218 truthiness lesson).
    let result = create_closing_data_from_original_position(0.0, 0.0, 0.0, 0.0);
    assert_eq!(result, (0.0, 0.0, 0.0, 0.0));
}

#[test]
fn truthiness_neg_zero() {
    // P4: the -0 corner — -0 is falsy → +0 (the || 0 mirror; Rust
    // -0.0 == 0.0 → the branch fires).
    let result = create_closing_data_from_original_position(-0.0, -0.0, -0.0, -0.0);
    assert_eq!(result.0, 0.0);
    assert!(result.0.is_sign_positive());
}

#[test]
fn truthiness_mixed() {
    // P4: the mixed corner — only width NaN → 0; the rest pass:
    // clientX = 4 - 0/2 = 4; clientY = 6 - 2/2 = 5.
    let result = create_closing_data_from_original_position(6.0, 4.0, f64::NAN, 2.0);
    assert_eq!(result, (4.0, 5.0, 0.0, 2.0));
}

#[test]
fn field_order_tuple() {
    // P4: the return tuple carries the JS object field order —
    // (clientX, clientY, width, height); clientX comes FIRST (the
    // left-based value).
    let result = create_closing_data_from_original_position(100.0, 200.0, 40.0, 20.0);
    // clientX = 200 - 40/2 = 180; clientY = 100 - 20/2 = 90.
    assert_eq!(result.0, 180.0);
    assert_eq!(result.1, 90.0);
    assert_eq!(result.2, 40.0);
    assert_eq!(result.3, 20.0);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arithmetic stable (equal dims i →
    // [i/2, i/2, i, i] for i > 0; the 0 corner → 0:0).
    for i in 0..1000u64 {
        let fi = i as f64;
        let result = create_closing_data_from_original_position(fi, fi, fi, fi);
        assert_eq!(result, ref_ccd(fi, fi, fi, fi), "iteration {i}");
        if i > 0 {
            assert_eq!(result.0, fi / 2.0, "iteration {i}");
        }
    }
}

#[test]
fn security_extremes() {
    // Large exact values (1e10 — representable binary; Display the
    // full decimal form).
    let result = create_closing_data_from_original_position(2e10, 1e10, 3e10, 4e10);
    // clientX = 1e10 - 3e10/2 = -0.5e10; clientY = 2e10 - 4e10/2 = 0.
    assert_eq!(result.0, -5e9);
    assert_eq!(result.1, 0.0);
    // The infinity corner (the host maps unparseable to NaN — inf
    // is NOT falsy in JS: inf || 0 → inf).
    let inf = create_closing_data_from_original_position(f64::INFINITY, 1.0, 2.0, 2.0);
    assert!(inf.1.is_infinite());
    assert!(inf.1.is_sign_positive());
}
