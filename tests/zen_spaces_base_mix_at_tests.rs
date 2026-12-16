// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `baseMixAt` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1659` (Q2467): the private
// `#baseMixAt(u, v)` overlay geometry — tan = 1/kOverlayReferenceAspect
// (0.625 EXACT), dx=1, dy=0.625, ax=0, ay=0.1875, t = clamp01(projection
// / 1.390625), result = clamp01(t / 0.75). Probe pins
// (/tmp/opencode/b090_probe.js): (0.5,0.1875)→0.4794007490636704,
// (0,1)→0.4868913857677903, (1,0)→0.846441947565543, (0.5,0.5)→
// 0.6666666666666666, (0.1875,0)→0.06741573033707865; NaN→NaN, +Inf→1,
// -Inf→0, (-0,-0)→+0. Expected values pinned by local Node v24
// host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::{
    base_mix_at, K_BASE_GRADIENT_END, K_BASE_GRADIENT_START, K_OVERLAY_REFERENCE_ASPECT,
};

#[test]
fn unit_probe_values() {
    // Probe: the three asymmetric anchors.
    assert_eq!(base_mix_at(0.5, 0.1875), 0.4794007490636704);
    assert_eq!(base_mix_at(0.0, 1.0), 0.4868913857677903);
    assert_eq!(base_mix_at(1.0, 0.0), 0.846441947565543);
}

#[test]
fn endpoints_and_center() {
    // Probe: (0,0)→0 (lower clamp), (1,1)→1 (upper clamp), (0.5,0.5)→2/3.
    assert_eq!(base_mix_at(0.0, 0.0), 0.0);
    assert_eq!(base_mix_at(1.0, 1.0), 1.0);
    assert_eq!(base_mix_at(0.5, 0.5), 0.6666666666666666);
}

#[test]
fn clamp_boundaries() {
    // Probe: (0.1875, 0) — t>0 boundary → 0.06741573033707865; the
    // t>=1 boundary (ax + denom*0.75) → 1; far-out values clamp.
    assert_eq!(base_mix_at(0.1875, 0.0), 0.06741573033707865);
    assert_eq!(base_mix_at(0.1875 + 1.390625 * 0.75, 0.0), 1.0);
    assert_eq!(base_mix_at(100.0, 100.0), 1.0);
    assert_eq!(base_mix_at(-100.0, -100.0), 0.0);
}

#[test]
fn nan_inf_seams() {
    // Probe: NaN u/v → NaN (js_min/js_max poison — Rust f64 min/max
    // would diverge); +Inf → 1; -Inf → 0.
    assert!(base_mix_at(f64::NAN, 0.5).is_nan());
    assert!(base_mix_at(0.5, f64::NAN).is_nan());
    assert_eq!(base_mix_at(f64::INFINITY, 0.0), 1.0);
    assert_eq!(base_mix_at(f64::NEG_INFINITY, 0.0), 0.0);
    // (-0,-0) → +0 (the lower clamp normalises the sign).
    assert_eq!(base_mix_at(-0.0, -0.0), 0.0);
}

#[test]
fn constants_ieee_exactness() {
    // Probe: 16/10 = 1.6; 1/(16/10) === 0.625 EXACTLY; the denominator
    // dx²+dy² = 1 + 0.625² = 1.390625 (never zero — no div-by-zero).
    assert_eq!(K_OVERLAY_REFERENCE_ASPECT, 16.0 / 10.0);
    assert_eq!(1.0 / K_OVERLAY_REFERENCE_ASPECT, 0.625);
    assert_eq!(K_BASE_GRADIENT_START, 0.0);
    assert_eq!(K_BASE_GRADIENT_END, 0.75);
    let denom = 1.0 * 1.0 + 0.625 * 0.625;
    assert_eq!(denom, 1.390625);
}

#[test]
fn monotonicity_family() {
    // Family property: the projection is monotone in BOTH u (dx=1 > 0)
    // and v (dy=0.625 > 0) before the clamps — the clamped result is
    // non-decreasing in each argument on the domain grid.
    let grid = [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0];
    for v in grid {
        let mut prev = f64::NEG_INFINITY;
        for u in grid {
            let got = base_mix_at(u, v);
            assert!(
                got >= prev,
                "non-monotone in u at ({u},{v}): {got} < {prev}"
            );
            prev = got;
        }
    }
    for u in grid {
        let mut prev = f64::NEG_INFINITY;
        for v in grid {
            let got = base_mix_at(u, v);
            assert!(
                got >= prev,
                "non-monotone in v at ({u},{v}): {got} < {prev}"
            );
            prev = got;
        }
    }
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        assert_eq!(base_mix_at(0.5, 0.1875), 0.4794007490636704);
        assert_eq!(base_mix_at(0.0, 0.0), 0.0);
        assert_eq!(base_mix_at(1.0, 1.0), 1.0);
        assert!(base_mix_at(f64::NAN, f64::NAN).is_nan());
    }
}
