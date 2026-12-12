// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::distance;

fn reference_distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    // Independent test reference for `Math.hypot(a.x - b.x, a.y - b.y)`
    // (ZenBoostShareDialog.mjs:479-481), re-derived via sqrt of squared sums
    // (a different mechanism than hypot; equal for the moderate finite
    // vectors asserted below).
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    (dx * dx + dy * dy).sqrt()
}

#[test]
fn unit_pythagorean_and_self_distance() {
    assert_eq!(distance((0.0, 0.0), (3.0, 4.0)), 5.0);
    assert_eq!(distance((3.0, 4.0), (0.0, 0.0)), 5.0);
    // A point is zero-distance from itself.
    assert_eq!(distance((2.5, -7.0), (2.5, -7.0)), 0.0);
    // Axis-aligned.
    assert_eq!(distance((0.0, 0.0), (0.0, 10.0)), 10.0);
}

#[test]
fn edge_signs_and_f64_fractions() {
    // Negative coordinates: subtraction handles signs, result non-negative.
    assert_eq!(distance((-1.0, -1.0), (0.0, 0.0)), (2.0_f64).sqrt());
    assert_eq!(distance((0.0, 0.0), (-1.0, -1.0)), (2.0_f64).sqrt());
    // Fractional pixel coordinates.
    let d = distance((0.5, 0.5), (1.5, 1.5));
    assert!((d - (2.0_f64).sqrt()).abs() < 1e-12);
    assert!(d.is_finite() && d >= 0.0);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Moderate vectors where sqrt-of-squares and hypot are both exact enough.
    let points = [
        (0.0, 0.0),
        (3.0, 4.0),
        (-3.0, 4.0),
        (3.0, -4.0),
        (-5.0, -12.0),
        (8.0, 15.0),
        (1.25, -2.5),
    ];
    for (i, a) in points.iter().enumerate() {
        for b in points.iter().skip(i) {
            let got = distance(*a, *b);
            let want = reference_distance(*a, *b);
            assert!((got - want).abs() < 1e-12, "mismatch {a:?} {b:?}");
            // Symmetry: distance(a, b) == distance(b, a).
            assert_eq!(distance(*b, *a), got);
        }
    }
}

#[test]
fn security_extreme_inputs_are_panic_free_and_documented() {
    // Inert payloads are not representable (f64-pair domain, type-level
    // guarantee); hostile extremes are plain numbers: no panic, IEEE results.
    // Probed Rust behavior (recorded; JS Math.hypot spec prescribes the same
    // special cases — inference, original NOT run): infinity dominates NaN.
    assert!(distance((f64::INFINITY, 0.0), (0.0, 0.0)).is_infinite());
    assert!(distance((0.0, f64::NEG_INFINITY), (1.0, 1.0)).is_infinite());
    assert!(distance((f64::NAN, 0.0), (0.0, 0.0)).is_nan());
    assert!(distance((0.0, 0.0), (f64::NAN, 3.0)).is_nan());
    // Max-magnitude coordinate difference overflows to +inf (IEEE, no panic).
    assert!(distance((f64::MAX, 0.0), (-f64::MAX, 0.0)).is_infinite());
    // Result is never negative for finite inputs.
    assert!(distance((-1e300, 2e300), (1e300, -2e300)).is_finite());
}
