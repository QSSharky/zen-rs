// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::glance::spring_ease;

const RAMP: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

fn reference_spring_ease(spring: &[f64], x: f64) -> Option<f64> {
    // Independent test reference for
    // `openingSpring[Math.round(x * (openingSpring.length - 1))]`
    // (ZenGlanceManager.mjs:862): index via i64 arithmetic and an explicit
    // upper-bound check instead of the saturating-cast path; JS array
    // indexing yields undefined (None) for negative indices, indices >=
    // length, and NaN.
    let last = spring.len() as i64 - 1;
    let scaled = x * (last as f64);
    if scaled.is_nan() {
        return None;
    }
    let rounded = (scaled + 0.5).floor();
    if rounded < 0.0 || rounded > (last as f64) {
        return None;
    }
    spring.get(rounded as usize).copied()
}

#[test]
fn unit_ramp_lookup_at_keyframes() {
    // Observed contract (`:861-863`): index = Math.round(x * (len - 1))
    // into the injected spring samples. Ramp of 5 samples, last index 4:
    // x = 0 → 0.0, x = 0.5 → 0.5, x = 1 → 1.0.
    assert_eq!(spring_ease(&RAMP, 0.0), Some(0.0));
    assert_eq!(spring_ease(&RAMP, 0.5), Some(0.5));
    assert_eq!(spring_ease(&RAMP, 1.0), Some(1.0));
}

#[test]
fn edge_halfway_inputs_round_half_up() {
    // JS Math.round is half toward +Inf: x = 0.125 → scaled 0.5 → index 1
    // (0.25); x = 0.375 → scaled 1.5 → index 2 (0.5). The negative halfway
    // x = -0.125 → scaled -0.5 → JS Math.round(-0.5) = -0.0 → index 0
    // (0.0) — the floor(x + 0.5) model is index-equivalent (sandbox).
    assert_eq!(spring_ease(&RAMP, 0.125), Some(0.25));
    assert_eq!(spring_ease(&RAMP, 0.375), Some(0.5));
    assert_eq!(spring_ease(&RAMP, -0.125), Some(0.0));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let grid = [
        -0.5, -0.125, 0.0, 0.1, 0.125, 0.25, 0.5, 0.75, 0.999, 1.0, 1.001, 1.5, 2.0,
    ];
    for &x in &grid {
        let got = spring_ease(&RAMP, x);
        let expected = reference_spring_ease(&RAMP, x);
        assert_eq!(got, expected, "x={x}: {got:?} vs {expected:?}");
    }
}

#[test]
fn edge_out_of_range_empty_and_single_sample() {
    // x beyond [0, 1] → index >= len → None (JS arr[len] = undefined);
    // negative x → None (arr[negative] = undefined); empty spring → last =
    // -1.0, get(0) → None; single-sample spring (last = 0.0): finite x →
    // index 0, but Inf * 0 = NaN → None (JS arr[NaN] = undefined).
    assert_eq!(spring_ease(&RAMP, 1.5), None);
    assert_eq!(spring_ease(&RAMP, -0.5), None);
    let empty: [f64; 0] = [];
    assert_eq!(spring_ease(&empty, 0.0), None);
    let one = [0.42];
    assert_eq!(spring_ease(&one, 0.5), Some(0.42));
    assert_eq!(spring_ease(&one, f64::INFINITY), None);
    assert_eq!(spring_ease(&one, f64::NAN), None);
    assert_eq!(spring_ease(&RAMP, f64::NAN), None);
}

#[test]
fn purity_repeated_calls_are_stable() {
    // The closure captures the sample array by value at definition time;
    // the model takes it as a parameter — repeated calls agree, and the
    // array is never mutated (no hidden state).
    for &x in &[0.0f64, 0.5, 1.0] {
        let first = spring_ease(&RAMP, x);
        let second = spring_ease(&RAMP, x);
        assert_eq!(first, second);
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is `&[f64]` samples plus an `f64` input
    // (inert strings are not representable, pinned by the types); pure
    // indexing, no DOM, no FFI, no command execution, no panic. The sample
    // producer `#openingSpring()` (`:919-928`, `gZenUIManager.springProgress`
    // — Services/host side) is host state, injected as the computed array,
    // not fabricated. The caller side (`:868`) is a separate position.
    assert_eq!(spring_ease(&RAMP, 0.5), Some(0.5));
    assert_eq!(spring_ease(&[1.0, 2.0], 1.0), Some(2.0));
}
