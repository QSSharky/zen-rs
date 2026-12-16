// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `softenSettle(progress)` —
// `src/zen/glance/ZenGlanceManager.mjs:938` (Q1246, MEDIUM s38): the
// settle-replay softener (stretch 2.2 / overshoot 0.5 / blend 0.35).
// Pins from probe b109_probe.js P4/P5/P8 (Node v24 host-language
// reimplementation with the full algorithm; NOT original-code runs).
use rewritten_rust::zen::glance::{sample_at, settling, soften_settle};

/// The P5 synthetic spring (arrival=2 at the 1.2 overshoot).
fn spring5() -> Vec<f64> {
    vec![0.0, 0.3, 1.2, 1.05, 0.97, 1.0]
}

#[test]
fn edge_early_return_no_arrival() {
    // P4a/P4b/P4c: findIndex −1 (no value ≥ 1) → early return —
    // empty, single, and all-below arrays pass through. (The
    // explicit `Vec::<f64>` on the expected side: the dev-dependency
    // serde_json makes the bare `vec![]` comparison ambiguous.)
    assert_eq!(soften_settle(vec![]), Vec::<f64>::new());
    assert_eq!(soften_settle(vec![0.5]), vec![0.5]);
    assert_eq!(soften_settle(vec![0.3, 0.2]), vec![0.3, 0.2]);
}

#[test]
fn edge_early_return_boundary_arrivals() {
    // P4d: arrival == last (1 >= 1) → early return. P4e: arrival == 0
    // (the first value already ≥ 1) → early return.
    assert_eq!(soften_settle(vec![0.5, 1.0]), vec![0.5, 1.0]);
    assert_eq!(soften_settle(vec![2.0, 0.5, 1.0]), vec![2.0, 0.5, 1.0]);
}

#[test]
fn unit_full_run_exact() {
    // P5a: the EXACT probe-pinned output for the synthetic spring
    // (arrival=2, blend=1 — the floor; the full positions+sample+
    // overshoot pipeline; IEEE-identical arithmetic).
    assert_eq!(
        soften_settle(spring5()),
        vec![
            0.0,
            0.8400000000000001,
            1.039059931372766,
            1.0020753363841268,
            0.9790116795300867,
            1.0
        ]
    );
}

#[test]
fn unit_full_run_no_overshoot_values() {
    // P5d: the no-overshoot spring (values below 1 until arrival=3):
    // the overshoot BRANCH never taken (value > 1 false everywhere
    // before the final pin) — the exact probe-pinned array.
    assert_eq!(
        soften_settle(vec![0.0, 0.5, 0.9, 1.0, 1.0]),
        vec![0.0, 0.6, 0.9499543540359867, 1.0, 1.0]
    );
}

#[test]
fn unit_invariants_last_one_and_length() {
    // P5b: the final sample is pinned to exactly 1; the length is
    // preserved (the softening never resamples the count).
    let out = soften_settle(spring5());
    assert_eq!(out.len(), spring5().len());
    assert_eq!(out[out.len() - 1], 1.0);
    // The overshoot is SOFTENED: the raw 1.2 overshoot (0.2 above)
    // becomes ≈ 1.039 (0.039 above — smaller, probe P5a).
    assert!(out[2] > 1.0 && out[2] < 1.2);
}

#[test]
fn edge_nan_value_skipped_by_findindex() {
    // P8d: NaN >= 1 is FALSE — findIndex skips the NaN sample;
    // arrival lands on the last index → the early return passes
    // the array through verbatim (NaN preserved).
    let out = soften_settle(vec![0.0, f64::NAN, 1.0]);
    assert_eq!(out.len(), 3);
    assert!(out[1].is_nan());
    assert_eq!(out[2], 1.0);
    // A NaN BEFORE a real arrival → the softening runs; the NaN
    // sample flows through the else branch (value > 1 false).
    let out2 = soften_settle(vec![f64::NAN, 0.5, 1.2, 1.0, 0.98, 1.0]);
    assert_eq!(out2.len(), 6);
    assert!(out2[0].is_nan() || out2[0] == 0.0);
}

#[test]
fn purity_repeated_calls_identical() {
    // P8a: 200 repeated calls — identical results.
    for _ in 0..200 {
        assert_eq!(soften_settle(spring5()), soften_settle(spring5()));
    }
}

#[test]
fn security_no_surface() {
    // The domain is Vec<f64> only: no injection surface; hostile
    // values (NaN/Inf) produce the documented arithmetic without
    // panic. Inf ≥ 1 IS true — arrival lands on the Inf sample.
    let out = soften_settle(vec![0.0, 0.5, f64::INFINITY, 1.0]);
    assert_eq!(out.len(), 4);
    // The early return for arrival == last:
    assert_eq!(
        soften_settle(vec![f64::INFINITY, 1.0]),
        vec![f64::INFINITY, 1.0]
    );
    // Sanity: the family helpers agree with the probe pins.
    assert_eq!(settling(4.0, 4.0, 1.4), 0.5);
    assert_eq!(sample_at(&[0.0, 10.0], 0.5), 5.0);
}
