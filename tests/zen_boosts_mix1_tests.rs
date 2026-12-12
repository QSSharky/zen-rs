// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::mix1;

fn reference_mix1(a: f64, b: f64, t: f64) -> f64 {
    // Independent test reference for the original `a + (b - a) * t` (GLSL mix1).
    a + (b - a) * t
}

fn same_f64(x: f64, y: f64) -> bool {
    // IEEE-754 comparison tolerant to NaN (NaN != NaN); no panic.
    (x.is_nan() && y.is_nan()) || x == y
}

#[test]
fn unit_interpolation_endpoints_and_midpoint() {
    assert_eq!(mix1(0.0, 10.0, 0.0), 0.0);
    assert_eq!(mix1(0.0, 10.0, 1.0), 10.0);
    assert_eq!(mix1(0.0, 10.0, 0.5), 5.0);
    assert_eq!(mix1(-4.0, 4.0, 0.25), -2.0);
}

#[test]
fn edge_special_floats_no_panic() {
    // NaN/Infinity/overflow propagate through IEEE-754 arithmetic; no panic, no trap.
    let nan = mix1(f64::NAN, 1.0, 0.5);
    assert!(nan.is_nan());
    let inf = mix1(f64::INFINITY, 1.0, 0.5);
    assert!(inf.is_nan() || inf.is_infinite());
    let overflow = mix1(f64::MAX, f64::MAX, 2.0);
    assert!(overflow.is_infinite() || overflow == f64::MAX);
    // Extreme inputs: IEEE-754 result without panic, matching the reference.
    assert!(same_f64(
        mix1(f64::MIN, f64::MIN, -1.0),
        reference_mix1(f64::MIN, f64::MIN, -1.0)
    ));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases: [(f64, f64, f64); 12] = [
        (0.0, 1.0, 0.0),
        (0.0, 1.0, 0.25),
        (0.0, 1.0, 0.5),
        (0.0, 1.0, 1.0),
        (-10.0, 10.0, 0.5),
        (3.5, -2.25, 0.1),
        (1e300, -1e300, 0.5),
        (f64::NAN, 1.0, 0.5),
        (1.0, f64::NAN, 0.5),
        (f64::INFINITY, 1.0, 0.5),
        (1.0, f64::INFINITY, -0.5),
        (f64::MIN, f64::MAX, 0.5),
    ];
    for (a, b, t) in cases {
        assert!(
            same_f64(mix1(a, b, t), reference_mix1(a, b, t)),
            "mismatch for ({a}, {b}, {t})"
        );
    }
}

#[test]
fn security_no_string_surface_no_panic_no_unknown_kind() {
    // f64-only domain: `<script>`, `javascript:`, `; rm -rf /`, `<script>alert(1)</script>`
    // are not representable as inputs (type-level guarantee); no DOM/FFI/command execution;
    // hostile float values (NaN/inf/max/min) produce IEEE-754 results without panic.
    assert!(mix1(f64::NAN, f64::NAN, f64::NAN).is_nan());
    assert!(same_f64(
        mix1(f64::MAX, f64::MIN, f64::MAX),
        reference_mix1(f64::MAX, f64::MIN, f64::MAX)
    ));
    assert_eq!(mix1(1.0, 1.0, 1.0), 1.0);
}
