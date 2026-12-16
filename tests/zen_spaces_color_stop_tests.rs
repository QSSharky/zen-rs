// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `colorStop` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1645` (Q2466): private
// `#colorStop(rgb, forToolbar = false, alphaScale = 1)` — the ROUNDED
// over-composite (B084) at the pipeline alpha, then a CSS string with
// JS Number->String interpolation (shortest round-trip; `-0` prints `0`).
// Probe pins: `rgb(59, 59, 59)` / `rgba(59, 59, 59, 0.5)` /
// `rgba(112, 112, 112, 0.5125)` / `rgba(112, 112, 112,
// 0.43562499999999993)` / `rgba(115, 115, 115, 1)` / `rgba(88, 88, 88,
// 0.175)`. Expected values pinned by local Node v24 host-language probes;
// NOT original-code runs.
use rewritten_rust::zen::spaces::color_stop;

const DARK: [i32; 3] = [19, 19, 19];

#[test]
fn unit_anchors() {
    // Probe: non-translucent, alphaScale=1 → rgb() WITHOUT alpha.
    assert_eq!(
        color_stop([128.0, 128.0, 128.0], false, false, false, 0.5, 1.0, DARK),
        "rgb(59, 59, 59)"
    );
    // Probe: non-translucent, alphaScale=0.5 → rgba() with the scale
    // itself (Number->String "0.5", NOT fixed-width).
    assert_eq!(
        color_stop([128.0, 128.0, 128.0], false, false, false, 0.5, 0.5, DARK),
        "rgba(59, 59, 59, 0.5)"
    );
}

#[test]
fn translucent_branch() {
    // Probe: translucent li=0.5 sc=1 → alpha = windowAlpha(0.5) = 0.5125.
    assert_eq!(
        color_stop([128.0, 128.0, 128.0], false, false, true, 0.5, 1.0, DARK),
        "rgba(112, 112, 112, 0.5125)"
    );
    // Probe: sc=0.85 → the FULL shortest round-trip rendering of the
    // product (0.43562499999999993 — not 0.4356!).
    assert_eq!(
        color_stop([128.0, 128.0, 128.0], false, false, true, 0.5, 0.85, DARK),
        "rgba(112, 112, 112, 0.43562499999999993)"
    );
}

#[test]
fn toolbar_surface_pins() {
    // Probe: toolbar translucent li=1 sc=1 → tla(1)=0.88 → 115;
    // windowAlpha(1)=1 → "1" (Number->String, NOT "1.0").
    assert_eq!(
        color_stop([128.0, 128.0, 128.0], true, true, false, 1.0, 1.0, DARK),
        "rgba(115, 115, 115, 1)"
    );
    // Probe: toolbar li=0 sc=0.5 → tla(0)=0.85 → 88; wa(0)·0.5=0.175.
    assert_eq!(
        color_stop([100.0, 100.0, 100.0], true, true, false, 0.0, 0.5, DARK),
        "rgba(88, 88, 88, 0.175)"
    );
}

#[test]
fn alpha_scale_strict_equality() {
    // `alphaScale === 1` is STRICT: 0.9999999 takes the rgba branch.
    let s = color_stop(
        [128.0, 128.0, 128.0],
        false,
        false,
        false,
        0.5,
        0.9999999,
        DARK,
    );
    assert!(s.starts_with("rgba(59, 59, 59, "));
    // NEGATIVE ZERO scale: `-0 === 1` false → rgba branch; JS
    // String(-0) = "0" (probe) — NOT "-0".
    let z = color_stop([128.0, 128.0, 128.0], false, false, false, 0.5, -0.0, DARK);
    assert_eq!(z, "rgba(59, 59, 59, 0)");
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        assert_eq!(
            color_stop([128.0, 128.0, 128.0], false, false, false, 0.5, 1.0, DARK),
            "rgb(59, 59, 59)"
        );
        assert_eq!(
            color_stop([128.0, 128.0, 128.0], false, false, true, 0.5, 1.0, DARK),
            "rgba(112, 112, 112, 0.5125)"
        );
    }
}

#[test]
fn edge_nan_inf_scale() {
    // NaN scale: non-translucent `NaN === 1` false → rgba branch,
    // String(NaN) = "NaN" (probe).
    let nan = color_stop(
        [128.0, 128.0, 128.0],
        false,
        false,
        false,
        0.5,
        f64::NAN,
        DARK,
    );
    assert_eq!(nan, "rgba(59, 59, 59, NaN)");
    // Translucent: wa·NaN = NaN → "NaN" in the alpha slot.
    let nan_t = color_stop(
        [128.0, 128.0, 128.0],
        false,
        false,
        true,
        0.5,
        f64::NAN,
        DARK,
    );
    assert!(nan_t.ends_with(", NaN)"));
}

#[test]
fn family_rounded_channels_and_negative_zero() {
    // The channel slots carry the ROUNDED composite (B084): 59.33 → 59,
    // never "59.33".
    let s = color_stop([128.0, 128.0, 128.0], false, false, false, 0.5, 1.0, DARK);
    assert!(!s.contains('.'));
    // A rounded-to-negative-zero channel prints "0" (JS String(-0)):
    // channel -0.4 at alpha 0.5 over a zero underlay → -0.2 → -0.
    let z = color_stop([-0.4, -0.4, -0.4], false, false, false, 1.0, 1.0, [0, 0, 0]);
    assert_eq!(z, "rgb(0, 0, 0)");
}
