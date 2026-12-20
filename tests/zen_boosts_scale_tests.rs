// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `scale` — `src/zen/boosts/ZenBoostShareDialog
// .mjs:224` (Q0429 — size -1, the NESTED ratio closure inside
// initScreenshotFraming): the canvas-to-CSS pixel ratio `canvas.width /
// canvas.clientWidth`. The closure reads the LIVE dimensions per call;
// the port models the SNAPSHOT ratio (the host passes the dimensions at
// the call site). Pins from probe b402_probe.mjs S1-S6.
use rewritten_rust::zen::boosts::scale;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы чистоты.
#[path = "common/mod.rs"]
mod harness;
use harness::purity_x1000;

fn run_scale(canvas_width: f64, client_width: f64) -> f64 {
    scale(canvas_width, client_width)
}

#[test]
fn unit_ratio_basic() {
    // S1: the plain 2× ratio (canvas 100 / client 50).
    assert_eq!(run_scale(100.0, 50.0), 2.0);
}

#[test]
fn unit_dpr_style_ratio() {
    // S6 family: the devicePixelRatio-style ratio (200 / 100 = 2).
    assert_eq!(run_scale(200.0, 100.0), 2.0);
}

#[test]
fn edge_client_width_zero_infinity() {
    // S2 QUIRK (recorded, not fixed): clientWidth 0 with a non-zero
    // width → +Infinity — the JS NUMBER division, f64-identical.
    assert_eq!(run_scale(100.0, 0.0), f64::INFINITY);
}

#[test]
fn edge_zero_over_zero_nan() {
    // S3 QUIRK (recorded, not fixed): 0/0 → NaN — the JS number
    // division semantics preserved.
    assert!(run_scale(0.0, 0.0).is_nan());
}

#[test]
fn edge_negative_width_sign_passes() {
    // S4: the sign passes through the division.
    assert_eq!(run_scale(-100.0, 50.0), -2.0);
}

#[test]
fn edge_negative_client_sign_passes() {
    // S4 sibling: the negative client width yields the negative ratio.
    assert_eq!(run_scale(100.0, -50.0), -2.0);
}

#[test]
fn edge_zero_width_positive_client() {
    // 0/50 = 0 — the zero numerator over a positive denominator.
    assert_eq!(run_scale(0.0, 50.0), 0.0);
}

#[test]
fn behavioral_snapshot_ratio_semantics() {
    // S5/S6: the port models the SNAPSHOT ratio — the host passes the
    // dimensions as they are at the call site; two call sites with
    // different live dimensions yield different ratios (the closure's
    // live re-read is a host timing detail — the arithmetic is
    // PORT-SIDE).
    assert_eq!(run_scale(100.0, 50.0), 2.0);
    assert_eq!(run_scale(200.0, 50.0), 4.0);
}

#[test]
fn purity_1000_calls() {
    // The pure division — identical across 1000 calls.
    let first = purity_x1000(|| run_scale(300.0, 150.0));
    assert_eq!(first, 2.0);
}
