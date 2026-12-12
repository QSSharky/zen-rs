// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::to_xy;

/// Independent reference for the local `toXY` arrow
/// (ZenBoostsEditor.mjs:1149-1152): the observed formula re-derived with
/// named intermediates — degrees→radians via `(deg - 90) * PI / 180`,
/// then polar→cartesian around the captured `(cx, cy)` (explicit
/// parameters here, per the unit's closure-capture modeling).
fn reference_to_xy(deg: f64, ra: f64, cx: f64, cy: f64) -> (f64, f64) {
    let pi = std::f64::consts::PI;
    let radians = (deg - 90.0) * pi / 180.0;
    let x = cx + ra * radians.cos();
    let y = cy + ra * radians.sin();
    (x, y)
}

#[test]
fn unit_ninety_degrees_is_pure_x_offset() {
    // deg=90 → rad=0 → cos=1, sin=0 exactly: (cx + ra, cy).
    assert_eq!(to_xy(90.0, 2.5, 10.0, 20.0), (12.5, 20.0));
}

#[test]
fn unit_known_angles_with_tolerance() {
    // deg=0 → rad=-π/2: cos ≈ 0, sin ≈ -1 (IEEE libm values are not
    // exact at π/2; tolerance comparison, no original run).
    let (x, y) = to_xy(0.0, 1.0, 0.0, 0.0);
    assert!(x.abs() < 1e-12, "cos(-π/2) ≈ 0, got {x}");
    assert!((y + 1.0).abs() < 1e-12, "sin(-π/2) ≈ -1, got {y}");
    // deg=270 → rad=π: cos ≈ -1, sin ≈ 0.
    let (x2, y2) = to_xy(270.0, 1.0, 0.0, 0.0);
    assert!((x2 + 1.0).abs() < 1e-12, "cos(π) ≈ -1, got {x2}");
    assert!(y2.abs() < 1e-12, "sin(π) ≈ 0, got {y2}");
}

#[test]
fn edge_zero_radius_is_center() {
    // ra=0 → (cx, cy) exactly for nonzero cx/cy (0 * f = ±0; cx ± 0 = cx).
    assert_eq!(to_xy(123.0, 0.0, 10.0, -20.0), (10.0, -20.0));
}

#[test]
fn edge_negative_and_wrapped_degrees() {
    // deg=-90 → rad=-π: cos ≈ -1, sin ≈ 0; deg=450 → rad=2π: cos ≈ 1.
    let (x, y) = to_xy(-90.0, 1.0, 0.0, 0.0);
    assert!((x + 1.0).abs() < 1e-12, "cos(-π) ≈ -1, got {x}");
    assert!(y.abs() < 1e-12, "sin(-π) ≈ 0, got {y}");
    let (x2, y2) = to_xy(450.0, 1.0, 0.0, 0.0);
    assert!((x2 - 1.0).abs() < 1e-12, "cos(2π) ≈ 1, got {x2}");
    assert!(y2.abs() < 1e-12, "sin(2π) ≈ 0, got {y2}");
}

#[test]
fn behavioral_matches_independent_reference() {
    // Bit-exact parity with the independently derived reference over
    // the observed arc-dot domain (same operation order → same IEEE
    // results; JS Math.cos/sin vs Rust f64::cos/sin equivalence is
    // recorded as inference, not claimed from an original run).
    let cases = [
        (0.0, 1.0, 0.0, 0.0),
        (45.0, 2.5, 100.0, -50.0),
        (90.0, 0.0, 7.0, 7.0),
        (180.0, 3.0, -10.0, 20.0),
        (270.0, 1.5, 0.0, 0.0),
        (-45.0, 2.0, 5.0, 5.0),
        (720.0, 1.0, -1.0, -1.0),
    ];
    for (deg, ra, cx, cy) in cases {
        assert_eq!(
            to_xy(deg, ra, cx, cy),
            reference_to_xy(deg, ra, cx, cy),
            "deg={deg} ra={ra} cx={cx} cy={cy}"
        );
    }
}

#[test]
fn security_nonfinite_and_extreme_inputs_do_not_panic() {
    // IEEE f64 arithmetic traps on no input; the unit has no execution
    // surface (pure arithmetic). NaN/Infinity propagate as inert numeric
    // data (JS would print "NaN"/"Infinity" in template contexts —
    // divergence recorded in the unit doc, out of the pixel domain).
    let extreme = [
        (f64::MAX, 1.0, 0.0, 0.0),
        (f64::MIN, 1.0, 0.0, 0.0),
        (f64::NAN, 1.0, 0.0, 0.0),
        (f64::INFINITY, 1.0, 0.0, 0.0),
        (90.0, f64::NAN, 0.0, 0.0),
        (90.0, f64::INFINITY, 0.0, 0.0),
    ];
    for (deg, ra, cx, cy) in extreme {
        let unit = to_xy(deg, ra, cx, cy);
        let reference = reference_to_xy(deg, ra, cx, cy);
        // Bitwise comparison handles NaN payloads and ±0 exactly.
        assert_eq!(unit.0.to_bits(), reference.0.to_bits(), "x parity");
        assert_eq!(unit.1.to_bits(), reference.1.to_bits(), "y parity");
    }
    // Explicit propagation check: NaN input yields NaN output as data.
    let (x, y) = to_xy(f64::NAN, 1.0, 0.0, 0.0);
    assert!(x.is_nan() && y.is_nan(), "NaN propagates as inert data");
}
