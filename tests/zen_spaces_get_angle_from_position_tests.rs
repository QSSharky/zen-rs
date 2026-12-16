// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getAngleFromPosition` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1065` (Q2433): nested helper
// `Math.atan2(deltaY, deltaX) * (180 / Math.PI)` then `(angle + 360) % 360`.
// Rust `%` = JS `%` (fmod, sign of the dividend); `180 / Math.PI` the same
// IEEE division. Probe pins: cardinals 0/90/180/270, (2,1) →
// 26.565051177077976, (4,−14) → 285.94539590092285, (0,0) → 0,
// (Inf,0) → 0, (1e308,1) → 0 (absorption), NaN → NaN. atan2 ulp-divergence
// between V8 and glibc possible (B081 rule) — pins verify the tested set.
// Expected values pinned by local Node v24 host-language probes; NOT
// original-code runs.
use rewritten_rust::zen::spaces::get_angle_from_position;

const ORIGIN: [f64; 2] = [0.0, 0.0];

#[test]
fn unit_anchors_cardinals() {
    // Probe pins: the four cardinals (exact after the +360/%360 wrap).
    assert_eq!(get_angle_from_position([1.0, 0.0], ORIGIN), 0.0);
    assert_eq!(get_angle_from_position([0.0, 1.0], ORIGIN), 90.0);
    assert_eq!(get_angle_from_position([-1.0, 0.0], ORIGIN), 180.0);
    assert_eq!(get_angle_from_position([0.0, -1.0], ORIGIN), 270.0);
}

#[test]
fn quadrants_and_probe_pins() {
    // Probe: (1,1) → 45; (-1,-1) → 225.
    assert_eq!(get_angle_from_position([1.0, 1.0], ORIGIN), 45.0);
    assert_eq!(get_angle_from_position([-1.0, -1.0], ORIGIN), 225.0);
    // Probe: (2,1) → 26.565051177077976 (the atan2·(180/π) rendering).
    assert_eq!(
        get_angle_from_position([2.0, 1.0], ORIGIN),
        26.565051177077976
    );
    // Probe: centre (1,2), position (5,-12) → delta (4,-14) →
    // 285.94539590092285.
    assert_eq!(
        get_angle_from_position([5.0, -12.0], [1.0, 2.0]),
        285.94539590092285
    );
}

#[test]
fn origin_collapse_and_absorption() {
    // Probe: atan2(0, 0) = 0 → (0+360)%360 = 0.
    assert_eq!(get_angle_from_position(ORIGIN, ORIGIN), 0.0);
    // Probe: atan2(0, +Inf) = 0 → 0.
    assert_eq!(get_angle_from_position([f64::INFINITY, 0.0], ORIGIN), 0.0);
    // Probe: a tiny angle (5.7e-307 deg) is ABSORBED by +360 (ulp(360)
    // swamps it) and %360 returns 0.
    assert_eq!(get_angle_from_position([1e308, 1.0], ORIGIN), 0.0);
}

#[test]
fn range_and_nan() {
    // NaN delta → NaN (atan2 propagates; the % keeps NaN).
    assert!(get_angle_from_position([f64::NAN, 0.0], ORIGIN).is_nan());
    assert!(get_angle_from_position([0.0, f64::NAN], ORIGIN).is_nan());
    // The result lies in [0, 360) over a grid (angle+360 ∈ [180, 540] for
    // atan2 ∈ [-180, 180]).
    for x in [-2.0, -1.0, -0.5, 0.0, 0.5, 1.0, 2.0] {
        for y in [-2.0, -1.0, 0.0, 1.0, 2.0] {
            let r = get_angle_from_position([x, y], ORIGIN);
            assert!((0.0..360.0).contains(&r), "r={r}");
        }
    }
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        assert_eq!(
            get_angle_from_position([2.0, 1.0], ORIGIN).to_bits(),
            26.565051177077976_f64.to_bits()
        );
    }
}

#[test]
fn family_translation_invariance() {
    // The angle depends ONLY on the deltas: shifting BOTH points by the
    // same offset leaves the result bit-identical (probe: centre (1,2)
    // with position (5,-12) equals centre (0,0) with (4,-14) — the deltas
    // (4,-14) are exactly representable both ways).
    let a = get_angle_from_position([5.0, -12.0], [1.0, 2.0]);
    let b = get_angle_from_position([4.0, -14.0], ORIGIN);
    assert_eq!(a.to_bits(), b.to_bits());
    assert_eq!(a, 285.94539590092285);
}

#[test]
fn family_full_rotation_coverage() {
    // Every octant renders within its expected band (the +360/%360 wrap
    // maps atan2's [-180, 180] onto [0, 360)).
    let q1 = get_angle_from_position([1.0, 1.0], ORIGIN);
    let q2 = get_angle_from_position([-1.0, 1.0], ORIGIN);
    let q3 = get_angle_from_position([-1.0, -1.0], ORIGIN);
    let q4 = get_angle_from_position([1.0, -1.0], ORIGIN);
    assert!(q1 > 0.0 && q1 < 90.0);
    assert!(q2 > 90.0 && q2 < 180.0);
    assert!(q3 > 180.0 && q3 < 270.0);
    assert!(q4 > 270.0 && q4 < 360.0);
}
