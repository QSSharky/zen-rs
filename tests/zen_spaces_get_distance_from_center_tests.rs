// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getDistanceFromCenter` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1072` (Q2434): nested helper
// `Math.sqrt(deltaX * deltaX + deltaY * deltaY)` — plain Euclidean
// distance; sqrt is IEEE-correctly-rounded in both hosts (bit-identical).
// Probe pins: (3,4) → 5, (-3,-4) → 5, (4,-14) → 14.560219778561036 (via
// centre (1,2)), (0.1,0.2) → 0.223606797749979, NaN → NaN, (1e200,1) →
// Infinity (square overflow). Expected values pinned by local Node v24
// host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::get_distance_from_center;

const ORIGIN: [f64; 2] = [0.0, 0.0];

#[test]
fn unit_anchors() {
    // Probe: the 3-4-5 triangle.
    assert_eq!(get_distance_from_center([3.0, 4.0], ORIGIN), 5.0);
    // Zero delta → 0 exactly.
    assert_eq!(get_distance_from_center(ORIGIN, ORIGIN), 0.0);
}

#[test]
fn pythagorean_family() {
    // Sign-invariant Pythagorean triples (exact in f64).
    assert_eq!(get_distance_from_center([-3.0, -4.0], ORIGIN), 5.0);
    assert_eq!(get_distance_from_center([6.0, 8.0], ORIGIN), 10.0);
    assert_eq!(get_distance_from_center([5.0, 12.0], ORIGIN), 13.0);
    assert_eq!(get_distance_from_center([8.0, 15.0], ORIGIN), 17.0);
}

#[test]
fn probe_pin_offset_centre() {
    // Probe: centre (1,2), position (5,-12) → delta (4,-14) →
    // 14.560219778561036.
    assert_eq!(
        get_distance_from_center([5.0, -12.0], [1.0, 2.0]),
        14.560219778561036
    );
    // Probe: (0.1, 0.2) → 0.223606797749979 (the binary-artefact
    // rendering of sqrt(0.01 + 0.04)).
    assert_eq!(
        get_distance_from_center([0.1, 0.2], ORIGIN),
        0.223606797749979
    );
}

#[test]
fn symmetry_domain() {
    // d(p, c) == d(c, p): the deltas swap sign, the squares are identical
    // → bit-identical results over a grid.
    let pairs: [([f64; 2], [f64; 2]); 4] = [
        ([3.0, 4.0], [1.0, 1.0]),
        ([-5.0, 2.0], [0.5, -1.5]),
        ([100.0, -100.0], ORIGIN),
        ([0.1, 0.2], [-0.3, 0.4]),
    ];
    for (p, c) in pairs {
        let forward = get_distance_from_center(p, c);
        let backward = get_distance_from_center(c, p);
        assert_eq!(forward.to_bits(), backward.to_bits());
        assert!(forward >= 0.0);
    }
}

#[test]
fn edge_nan_inf_overflow() {
    // NaN delta → NaN.
    assert!(get_distance_from_center([f64::NAN, 0.0], ORIGIN).is_nan());
    // +Inf delta → Infinity (sqrt(Inf) = Inf).
    assert_eq!(
        get_distance_from_center([f64::INFINITY, 0.0], ORIGIN),
        f64::INFINITY
    );
    // Probe: (1e200, 1) → the square overflows to +Inf → Infinity.
    assert_eq!(
        get_distance_from_center([1e200, 1.0], ORIGIN),
        f64::INFINITY
    );
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        assert_eq!(
            get_distance_from_center([3.0, 4.0], ORIGIN).to_bits(),
            5.0_f64.to_bits()
        );
        assert_eq!(
            get_distance_from_center([0.1, 0.2], ORIGIN).to_bits(),
            0.223606797749979_f64.to_bits()
        );
    }
}

#[test]
fn family_translation_invariance() {
    // The distance depends ONLY on the deltas: shifting BOTH points by
    // the same offset leaves the result bit-identical (probe: centre (1,2)
    // with (5,-12) equals centre (0,0) with (4,-14)).
    let a = get_distance_from_center([5.0, -12.0], [1.0, 2.0]);
    let b = get_distance_from_center([4.0, -14.0], ORIGIN);
    assert_eq!(a.to_bits(), b.to_bits());
    // And the offset pair equals the direct (4,-14) rendering.
    assert_eq!(a, 14.560219778561036);
}
