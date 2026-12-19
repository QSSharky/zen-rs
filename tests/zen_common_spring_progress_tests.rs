// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `springProgress()` —
// `src/zen/common/modules/ZenUIManager.mjs:249-290` (Q0792, s42): the
// unit-spring sampler (pure math, no DOM/FFI). Pins from probe
// b307_probe.js (38/38 — Node v24 host-language reimplementation;
// NOT original-code runs). Tolerances: duration 1e-6 absolute, progress
// spot values 1e-12 absolute — the libm transcendental family (exp/log/
// sqrt/cos/sin) may differ from the V8 host by a few ULP (B091 class);
// the IEEE-exact parts (clamp, bisection counter, ceil, the forced last
// sample, the first sample) pin EXACTLY.
use rewritten_rust::zen::common::spring_progress;

/// Approximate equality for the pinned JS vectors (1e-6 absolute).
fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// Approximate equality for progress spot values (1e-12 absolute).
fn approx_tight(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-12
}

#[test]
fn unit_crit_duration_and_len() {
    // P1: (1000, 0) — zeta = 1 → the critical bisection branch.
    // JS ground truth: duration = 1267.8318547266251; samples = 153 →
    // progress length 154 (the INCLUSIVE loop :272 + the forced last).
    let r = spring_progress(1000.0, 0.0);
    assert!(approx(r.duration, 1267.8318547266251), "dur={}", r.duration);
    assert_eq!(r.progress.len(), 154, "len={}", r.progress.len());
}

#[test]
fn unit_crit_endpoints_and_spots() {
    // P1/P9: the endpoints are IEEE-exact in both branches; the first
    // four steps and the penultimate value pin the critical formula
    // `1 - decay * (1 + omega * t)` (:285) against the JS vector.
    let r = spring_progress(1000.0, 0.0);
    assert_eq!(r.progress[0], 0.0, "first must be EXACTLY 0");
    assert_eq!(r.progress[r.progress.len() - 1], 1.0, "last forced 1");
    let pins = [
        0.0009144676988865896f64,
        0.0035541414338078336,
        0.007770867590165209,
        0.013425963487740722,
    ];
    for (i, want) in pins.iter().enumerate() {
        assert!(
            approx_tight(r.progress[i + 1], *want),
            "p[{}] = {} want {}",
            i + 1,
            r.progress[i + 1],
            want
        );
    }
    assert!(
        approx_tight(r.progress[r.progress.len() - 2], 0.989615892126955),
        "penultimate = {}",
        r.progress[r.progress.len() - 2]
    );
}

#[test]
fn unit_under_damped_overshoot_upward() {
    // P2: (1000, 0.5) — zeta = 0.5 → the underdamped branch. JS truth:
    // duration = 1549.2259457709906; len 187; the overshoot is UPWARD
    // (> 1) — the negative undershoot region lies OUTSIDE the settle
    // window (probe P2c — the direction quirk).
    let r = spring_progress(1000.0, 0.5);
    assert!(approx(r.duration, 1549.2259457709906), "dur={}", r.duration);
    assert_eq!(r.progress.len(), 187, "len={}", r.progress.len());
    assert_eq!(r.progress[0], 0.0);
    assert_eq!(r.progress[r.progress.len() - 1], 1.0);
    let max = r
        .progress
        .iter()
        .fold(f64::NEG_INFINITY, |acc, v| acc.max(*v));
    assert!(max > 1.0, "overshoot must exceed 1, max={}", max);
    // The first step pins the underdamped formula (:278-283).
    assert!(
        approx_tight(r.progress[1], 0.0009371556913573276),
        "p1 = {}",
        r.progress[1]
    );
    assert!(
        approx_tight(r.progress[r.progress.len() - 2], 0.9798908471597021),
        "penultimate = {}",
        r.progress[r.progress.len() - 2]
    );
}

#[test]
fn unit_floor_clamp_identical_to_critical() {
    // P4: bounce = -0.5 → zeta = 1 - (-0.5) = 1.5 → min(1, 1.5) = 1 — the
    // ceiling clamp makes it BIT-IDENTICAL to bounce = 0 (IEEE-exact
    // subtraction: both zetas are exactly 1.0 — no libm in the path).
    let neg = spring_progress(1000.0, -0.5);
    let crit = spring_progress(1000.0, 0.0);
    assert_eq!(neg.duration, crit.duration);
    assert_eq!(neg.progress, crit.progress);
}

#[test]
fn unit_ceil_clamp_ieee_ulp_gap() {
    // P7a: bounce = 0.95 → zeta = 1 - 0.95 = 0.05000000000000004 (IEEE —
    // NOT exactly 0.05: the floor does NOT bite); bounce = 0.96 →
    // zeta = max(0.05, 0.04) = 0.05 EXACTLY (the floor bites). The one
    // -ULP zeta gap amplifies into a visible duration gap (probe P7a:
    // 2.5e-12 — the ULP-class B091 family; faithful, NOT fixed).
    let a = spring_progress(1000.0, 0.95);
    let b = spring_progress(1000.0, 0.96);
    let gap = (a.duration - b.duration).abs();
    assert!(
        gap > 0.0,
        "ULP gap must be visible: a={} b={}",
        a.duration,
        b.duration
    );
    assert!(gap < 1e-9, "gap too large: {}", gap);
}

#[test]
fn unit_branch_discontinuity_at_zeta_one() {
    // P8: the underdamped seconds formula DIVERGES to +∞ as zeta → 1
    // from below (sqrt(1 - zeta^2) → 0 → log → -∞), while the critical
    // bisection is deterministic. JS truth: bounce=0 → 1267.8ms vs
    // bounce=4e-10 → 2879.8ms — a >2× jump at the branch boundary
    // (faithful — NOT fixed; the test pins the DISCONTINUITY).
    let crit = spring_progress(1000.0, 0.0);
    let near = spring_progress(1000.0, 4e-10);
    assert!(
        near.duration > crit.duration * 2.0,
        "crit={} near={}",
        crit.duration,
        near.duration
    );
}

#[test]
fn unit_half_duration_scales() {
    // P5: (500, 0.3) — omega doubles → the span roughly halves. JS
    // truth: duration = 625.5017790021601; len = 77 (samples 76);
    // endpoints exact.
    let r = spring_progress(500.0, 0.3);
    assert!(approx(r.duration, 625.5017790021601), "dur={}", r.duration);
    assert!(r.duration < 1000.0);
    assert_eq!(r.progress.len(), 77, "len={}", r.progress.len());
    assert_eq!(r.progress[0], 0.0);
    assert_eq!(r.progress[r.progress.len() - 1], 1.0);
}

#[test]
fn unit_samples_floor_twelve() {
    // P6: duration = 1ms → omega ~5236 → seconds ~0.00127 →
    // ceil(0.152) = 1 < 12 → the floor 12 (:271) — len 13.
    let r = spring_progress(1.0, 0.0);
    assert_eq!(r.progress.len(), 13, "len={}", r.progress.len());
    assert_eq!(r.progress[0], 0.0);
    assert_eq!(r.progress[r.progress.len() - 1], 1.0);
}

#[test]
fn unit_zero_duration_nan_samples() {
    // P12: duration = 0 → omega = +∞ → seconds = 0 → samples 12 (floor);
    // decay = exp(-1 * inf * 0) = exp(NaN) = NaN (IEEE: inf * 0 = NaN) →
    // EVERY sample NaN except the FORCED last one; duration = 0. No
    // panic path (the guard skips nothing here — idx 12 is in range).
    let r = spring_progress(0.0, 0.0);
    assert_eq!(r.duration, 0.0, "dur={}", r.duration);
    assert_eq!(r.progress.len(), 13);
    assert_eq!(r.progress[12], 1.0);
    for (i, v) in r.progress.iter().enumerate().take(12) {
        assert!(v.is_nan(), "p[{}] = {} must be NaN", i, v);
    }
}

#[test]
fn unit_nan_bounce_takes_critical_branch() {
    // P13: bounce = NaN → zeta = NaN survives both clamps → the
    // `zeta < 1` test is FALSE → the CRITICAL branch — the bisection is
    // zeta-free, so the duration is BIT-IDENTICAL to bounce = 0; the
    // decay is NaN → every sample NaN except the forced last.
    let r = spring_progress(1000.0, f64::NAN);
    let crit = spring_progress(1000.0, 0.0);
    assert_eq!(r.duration, crit.duration, "bisection must be zeta-free");
    assert_eq!(r.progress.len(), 154);
    assert_eq!(r.progress[153], 1.0);
    for (i, v) in r.progress.iter().enumerate().take(153) {
        assert!(v.is_nan(), "p[{}] = {} must be NaN", i, v);
    }
}

#[test]
fn unit_purity_x1000() {
    // P10: the sampler is PURE — 1000 identical invocations of
    // (1000, 0.5) produce bit-identical vectors (f64 == on non-NaN
    // values is exact; no NaN in this domain).
    let first = spring_progress(1000.0, 0.5);
    for _ in 0..999 {
        let again = spring_progress(1000.0, 0.5);
        assert_eq!(again.duration, first.duration);
        assert_eq!(again.progress, first.progress);
    }
}
