// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `sampleAt(values, index)` —
// `src/zen/glance/ZenGlanceManager.mjs:961` (Q1248): the linear
// interpolation with the JS indexing semantics (undefined → NaN in
// arithmetic). Pins from probe b109_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::sample_at;

fn reference_sample_at(values: &[f64], index: f64) -> f64 {
    // Independent test reference: lerp between floor(index) and
    // floor(index)+1 (high clamped to len−1); out-of-range/NaN index
    // → undefined → NaN.
    let len = values.len() as f64;
    let low = index.floor();
    let get = |i: f64| -> f64 {
        if i.is_nan() || i < 0.0 || i >= len {
            f64::NAN
        } else {
            values[i as usize]
        }
    };
    let v_low = get(low);
    let high = (len - 1.0).min(low + 1.0);
    let v_high = get(high);
    v_low + (v_high - v_low) * (index - low)
}

#[test]
fn unit_midpoint_lerp() {
    // P2a: halfway between values[0] and values[1] → 5.
    assert_eq!(sample_at(&[0.0, 10.0], 0.5), 5.0);
}

#[test]
fn unit_exact_and_clamped_high() {
    // P2b: the exact index → values[1] = 10 (the frac term vanishes).
    assert_eq!(sample_at(&[0.0, 10.0], 1.0), 10.0);
    // P2c: low=1, high clamps to len−1=1 → values[1] + 0 = 10.
    assert_eq!(sample_at(&[0.0, 10.0], 1.5), 10.0);
}

#[test]
fn unit_segment_lerp() {
    // P2d: segment 1→2 at quarter: 5 + (10−5)·0.25 = 6.25.
    assert_eq!(sample_at(&[0.0, 5.0, 10.0], 1.25), 6.25);
}

#[test]
fn edge_out_of_range_is_nan() {
    // P2e/P2f: values[2] (len 2) → undefined → NaN; negative index
    // → undefined → NaN.
    assert!(sample_at(&[0.0, 10.0], 2.0).is_nan());
    assert!(sample_at(&[0.0, 10.0], -1.0).is_nan());
    // Huge index → out of range → NaN.
    assert!(sample_at(&[0.0, 10.0], 1e300).is_nan());
}

#[test]
fn edge_nan_index_and_negative_zero() {
    // P2g: floor(NaN) = NaN → values[NaN] = undefined → NaN.
    assert!(sample_at(&[0.0, 10.0], f64::NAN).is_nan());
    // −0.0 behaves as 0 (JS arr[−0] = arr[0]) → 0.
    assert_eq!(sample_at(&[0.0, 10.0], -0.0), 0.0);
}

#[test]
fn edge_equivalence_reference() {
    // The independent-reference sweep over the in-range domain.
    let values = [0.0_f64, 5.0, 10.0, 15.0, 20.0];
    for k in 0..400 {
        let index = (k as f64) * 0.0125; // 0.00 .. 4.9875
        let got = sample_at(&values, index);
        let want = reference_sample_at(&values, index);
        assert!(
            (got - want).abs() < 1e-12 || (got.is_nan() && want.is_nan()),
            "mismatch i={index}"
        );
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results (the unit is stateless).
    let values = [0.0_f64, 1.0, 2.0];
    for k in 0..1000 {
        let i = (k as f64) * 0.002;
        assert_eq!(sample_at(&values, i), sample_at(&values, i));
    }
}

#[test]
fn security_no_surface() {
    // The domain is &[f64] + f64: no injection surface at the type
    // level; hostile indices are inert floats (the NaN mirror keeps
    // the arithmetic total — no panic, no UB).
    let values = [1.0_f64, 2.0];
    assert!(sample_at(&values, f64::NAN).is_nan());
    assert!(sample_at(&[], 0.5).is_nan()); // len 0 → high = min(−1, …) = −1 → undefined
    assert_eq!(sample_at(&values, 0.0), 1.0);
}
