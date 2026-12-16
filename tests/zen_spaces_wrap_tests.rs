// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `wrap` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1583` (Q2460): the arrow helper
// folding an angle into `(−π, π]` by REPEATED `∓ 2π` (the loop IS the
// semantics; strict comparisons keep ±π exact). `2 * Math.PI` = Rust
// `2.0 * PI` = 6.283185307179586; every step IEEE-deterministic → the
// iteration is bit-identical to V8. Probe pins: 0→0, π→π, −π→−π, 2π→0,
// 3π→π, 10→−2.5663706143591725, 100→−0.5309649148734152, 1000→
// 0.9735361584480913, NaN→NaN, π+1e-15→−3.1415926535897922. TERMINATION
// (faithful, NOT tested): |angle| ≥ 2^55 stalls the loop (ulp ≥ 2π makes
// the subtraction a no-op) — BOTH hosts hang; the original applies wrap
// to radian differences only. Expected values pinned by local Node v24
// host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::wrap;

const PI: f64 = std::f64::consts::PI;

#[test]
fn unit_anchors() {
    // Probe: 0 → 0.
    assert_eq!(wrap(0.0), 0.0);
    // Probe: the boundaries are KEPT EXACT (strict > / < comparisons).
    assert_eq!(wrap(PI).to_bits(), PI.to_bits());
    assert_eq!(wrap(-PI).to_bits(), (-PI).to_bits());
}

#[test]
fn multiples_of_two_pi() {
    // Probe: 2π → 0; 3π → π; -3π → -π; 4π → 0.
    assert_eq!(wrap(2.0 * PI), 0.0);
    assert_eq!(wrap(3.0 * PI).to_bits(), PI.to_bits());
    assert_eq!(wrap(-3.0 * PI).to_bits(), (-PI).to_bits());
    assert_eq!(wrap(4.0 * PI), 0.0);
}

#[test]
fn probe_pin_values() {
    // Probe pins (repeated-subtraction renderings).
    assert_eq!(wrap(10.0), -2.5663706143591725);
    assert_eq!(wrap(-10.0), 2.5663706143591725);
    assert_eq!(wrap(100.0), -0.5309649148734152);
    assert_eq!(wrap(1000.0), 0.9735361584480913);
    assert_eq!(wrap(3.2), -3.083185307179586);
    assert_eq!(wrap(-3.2), 3.083185307179586);
}

#[test]
fn boundary_neighbourhoods() {
    // Probe: π + 1e-15 > π → one subtraction → -3.1415926535897922;
    // -π - 1e-15 < -π → one addition → 3.1415926535897922.
    assert_eq!(wrap(PI + 1e-15), -3.1415926535897922);
    assert_eq!(wrap(-PI - 1e-15), 3.1415926535897922);
    // Just INSIDE the boundary: no iteration, identity.
    assert_eq!(wrap(PI - 1e-15).to_bits(), (PI - 1e-15).to_bits());
    assert_eq!(wrap(-PI + 1e-15).to_bits(), (-PI + 1e-15).to_bits());
}

#[test]
fn nan_passes_through() {
    // Probe: NaN — both comparisons false → returned unchanged.
    assert!(wrap(f64::NAN).is_nan());
}

#[test]
fn purity_and_idempotence() {
    // The result lies in [-π, π] → a second wrap is the identity
    // (probe-consistent over the pin set).
    let pins = [
        0.0,
        2.0 * PI,
        3.0 * PI,
        10.0,
        -10.0,
        100.0,
        1000.0,
        3.2,
        -3.2,
    ];
    for x in pins {
        let once = wrap(x);
        let twice = wrap(once);
        assert_eq!(once.to_bits(), twice.to_bits());
        assert!((-PI..=PI).contains(&once));
    }
}

#[test]
fn family_domain_bounds() {
    // Over a moderate grid (well inside the termination regime) every
    // result satisfies -π ≤ r ≤ π.
    for i in -50..50 {
        let x = i as f64 * 0.13;
        let r = wrap(x);
        assert!((-PI..=PI).contains(&r), "x={x} r={r}");
    }
    // Sign symmetry: wrap(-x) == -wrap(x) for the positive-side pins
    // (the loop is symmetric under negation).
    assert_eq!(wrap(10.0), -wrap(-10.0));
    assert_eq!(wrap(3.2), -wrap(-3.2));
}
