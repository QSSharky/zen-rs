// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `hsbToRgb` —
// `src/zen/spaces/ZenGradientGenerator.mjs:806` (Q2424): HSB → 8-bit RGB
// via the six-entry sector table + `Math.round(v * 255)` (B084 js_round).
// Probe pins: cardinals [255,0,0]/[0,255,0]/[0,0,255]; midpoints
// [255,255,0]/[0,255,255]/[255,0,255]; NEGATIVE-HUE quirk (x uses the RAW
// hue, sector the normalised one): (-90,1,1) → [-382,0,255], (-30,1,1) →
// [255,0,-127]; no clamp: (0,2,1) → [255,-255,-255], (0,1,2) → [510,0,0],
// (0,255,255) → [65025,-16516350,-16516350]; ties: 127.5 → 128; NaN/±Inf
// hue → seam [NaN;3] (JS THROWS TypeError — documented). Expected values
// pinned by local Node v24 host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::hsb_to_rgb;

#[test]
fn unit_anchors_cardinals() {
    // Probe: the three primaries + the 360 wrap.
    assert_eq!(hsb_to_rgb(0.0, 1.0, 1.0), [255.0, 0.0, 0.0]);
    assert_eq!(hsb_to_rgb(120.0, 1.0, 1.0), [0.0, 255.0, 0.0]);
    assert_eq!(hsb_to_rgb(240.0, 1.0, 1.0), [0.0, 0.0, 255.0]);
    // Probe: (360, 1, 1) → [255, 0, 0] (normalised hue 0).
    assert_eq!(hsb_to_rgb(360.0, 1.0, 1.0), [255.0, 0.0, 0.0]);
}

#[test]
fn sector_midpoints_and_boundaries() {
    // Probe: the six-entry sector table at the 60° boundaries.
    assert_eq!(hsb_to_rgb(60.0, 1.0, 1.0), [255.0, 255.0, 0.0]);
    assert_eq!(hsb_to_rgb(180.0, 1.0, 1.0), [0.0, 255.0, 255.0]);
    assert_eq!(hsb_to_rgb(300.0, 1.0, 1.0), [255.0, 0.0, 255.0]);
    // Probe: (30, 1, 1) → [255, 128, 0] (127.5 tie → 128); (90, 1, 1) →
    // [128, 255, 0]; (59.999, 1, 1) → [255, 255, 0] (sector 0).
    assert_eq!(hsb_to_rgb(30.0, 1.0, 1.0), [255.0, 128.0, 0.0]);
    assert_eq!(hsb_to_rgb(90.0, 1.0, 1.0), [128.0, 255.0, 0.0]);
    assert_eq!(hsb_to_rgb(59.999, 1.0, 1.0), [255.0, 255.0, 0.0]);
}

#[test]
fn negative_hue_quirk() {
    // Probe: x uses the RAW hue ((hue/60) % 2 keeps the fmod sign) while
    // sector uses the normalised one — (-90, 1, 1): x = -1.5 → r = -1.5 →
    // -382.5 → tie toward +∞ → -382.
    assert_eq!(hsb_to_rgb(-90.0, 1.0, 1.0), [-382.0, 0.0, 255.0]);
    // Probe: (-30, 1, 1): sector 5 table [c, 0, x], x = -0.5 → b = -127.5
    // → -127 (tie toward +∞).
    assert_eq!(hsb_to_rgb(-30.0, 1.0, 1.0), [255.0, 0.0, -127.0]);
    // Probe: (-450, 1, 1): sector from -90 → 270 → 4; x from raw -7.5 % 2
    // = -1.5 → -382 again.
    assert_eq!(hsb_to_rgb(-450.0, 1.0, 1.0), [-382.0, 0.0, 255.0]);
    // Probe: (-0, 1, 1) → [255, 0, 0] (the -0 hue normalises to sector 0;
    // first component is +255, NOT -0).
    assert_eq!(hsb_to_rgb(-0.0, 1.0, 1.0), [255.0, 0.0, 0.0]);
}

#[test]
fn wrap_absorption_and_huge_inputs() {
    // Probe: (450, 1, 1) → [128, 255, 0]: sector from 90, x from raw 450
    // (7.5 % 2 = 1.5 → x = 0.5 → 127.5 → 128).
    assert_eq!(hsb_to_rgb(450.0, 1.0, 1.0), [128.0, 255.0, 0.0]);
    // Probe: (-1e-16, 1, 1) → [255, 0, 0]: 360 - 1e-16 ABSORBS to 360.0
    // (ulp(360) ≈ 5.7e-14 swamps 1e-16) → 360 % 360 = 0.
    assert_eq!(hsb_to_rgb(-1e-16, 1.0, 1.0), [255.0, 0.0, 0.0]);
    // Probe: (1e308, 1, 1) → [0, 0, 255]: fmod results IEEE-deterministic
    // (identical bits in V8 and Rust).
    assert_eq!(hsb_to_rgb(1e308, 1.0, 1.0), [0.0, 0.0, 255.0]);
    // Probe: (0, 255, 255) → [65025, -16516350, -16516350]: c = 65025,
    // m = 255 - 65025 = -64770, NO clamping anywhere.
    assert_eq!(
        hsb_to_rgb(0.0, 255.0, 255.0),
        [65025.0, -16516350.0, -16516350.0]
    );
}

#[test]
fn ties_zero_and_small_values() {
    // Probe: (0, 0.5, 0.5) → [128, 64, 64]: 0.5·255 = 127.5 ties toward
    // +∞ → 128; 0.25·255 = 63.75 → 64.
    assert_eq!(hsb_to_rgb(0.0, 0.5, 0.5), [128.0, 64.0, 64.0]);
    // Probe: (1, 1, 1) → [255, 4, 0]: x = 1/60 → 4.25 → 4.
    assert_eq!(hsb_to_rgb(1.0, 1.0, 1.0), [255.0, 4.0, 0.0]);
    // Probe: (0, 0, 0) → [0, 0, 0]; (0, 1, 0) → [0, 0, 0] (c = 0, m = 0).
    assert_eq!(hsb_to_rgb(0.0, 0.0, 0.0), [0.0, 0.0, 0.0]);
    assert_eq!(hsb_to_rgb(0.0, 1.0, 0.0), [0.0, 0.0, 0.0]);
    // Probe: (255, 0, 0) → [0, 0, 0] (saturation 0 → greyscale m = 0).
    assert_eq!(hsb_to_rgb(255.0, 0.0, 0.0), [0.0, 0.0, 0.0]);
    // Probe: (60, 0.5, 0.8) → [204, 204, 102].
    assert_eq!(hsb_to_rgb(60.0, 0.5, 0.8), [204.0, 204.0, 102.0]);
}

#[test]
fn nan_seam_and_nan_channels() {
    // SEAM (QUESTIONS.md B087): JS computes sector NaN → table[NaN] =
    // undefined → destructuring THROWS TypeError (probe). Rust cannot
    // throw → [NaN; 3].
    let seam = hsb_to_rgb(f64::NAN, 1.0, 1.0);
    assert!(seam.iter().all(|v| v.is_nan()));
    assert!(hsb_to_rgb(f64::INFINITY, 1.0, 1.0)
        .iter()
        .all(|v| v.is_nan()));
    assert!(hsb_to_rgb(f64::NEG_INFINITY, 1.0, 1.0)
        .iter()
        .all(|v| v.is_nan()));
    // NaN saturation/brightness do NOT throw in JS (sector stays valid):
    // probe (0, NaN, 1) → [NaN, NaN, NaN] — IEEE mirrors.
    assert!(hsb_to_rgb(0.0, f64::NAN, 1.0).iter().all(|v| v.is_nan()));
    assert!(hsb_to_rgb(0.0, 1.0, f64::NAN).iter().all(|v| v.is_nan()));
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        assert_eq!(hsb_to_rgb(0.0, 1.0, 1.0), [255.0, 0.0, 0.0]);
        assert_eq!(hsb_to_rgb(-90.0, 1.0, 1.0), [-382.0, 0.0, 255.0]);
        assert_eq!(hsb_to_rgb(0.0, 0.5, 0.5), [128.0, 64.0, 64.0]);
    }
    // The result components are integer-valued for finite inputs.
    let out = hsb_to_rgb(123.456, 0.7, 0.9);
    assert!(out.iter().all(|v| v.fract() == 0.0));
}
