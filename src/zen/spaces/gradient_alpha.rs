// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust port; no original code copied.

//! Alpha-compositing and colour-mixing family of `ZenGradientGenerator.mjs`
//! (B082 cluster Q2451–Q2454, Q2458, Q2461) — the second easy port-cluster
//! after B081's `color_conversions` head-of-file family. The three
//! layer-alpha getters interpolate the file's published opacity constants
//! by `layerIntensity ** 2`; `layerIntensity` clamps the current opacity
//! into the `[min, max]` range behind the JS falsy-range guard; the two
//! mixes lerp in sRGB-linear and Oklab space through the B081 ported
//! conversions. Constants are the original file's `kMin*`/`kMax*` values
//! (`ZenGradientGenerator.mjs:7`–`:11`); JS builtin semantics (`**` vs
//! exact square, `Math.min/max` NaN propagation, falsy `-0`/`NaN` ranges)
//! pinned by local host-language probes (Node v24, NOT original-code runs).

use super::color_conversions::{linear_to_srgb, oklab_to_rgb, rgb_to_oklab, srgb_to_linear};

const K_MIN_LAYER_ALPHA: f64 = 0.2;
const K_MAX_LAYER_ALPHA: f64 = 0.88;
const K_MIN_TRANSLUCENT_LAYER_ALPHA: f64 = 0.85;
const K_MIN_WINDOW_ALPHA: f64 = 0.35;
const K_MAX_WINDOW_ALPHA: f64 = 1.0;

/// `layerIntensity` (`ZenGradientGenerator.mjs:1511`, Q2451): the clamped
/// normalised opacity driving every alpha getter. The original reads
/// `this.currentOpacity` (class field, default `0.5`) and the DOM-driven
/// lazy values `lazy.MAX_OPACITY`/`lazy.MIN_OPACITY` — `parseFloat` of the
/// `#PanelUI-zen-gradient-generator-opacity` input's `.max`/`.min`
/// (`ZenGradientGenerator.mjs:142`, `ZenGradientGenerator.mjs:148`); the
/// clean-room port takes all three as explicit parameters (documented
/// seams, GOAL.md §3.2). `range = max - min`; the JS falsy guard `!range`
/// catches `0`, `-0` AND `NaN` (probe: `layerIntensity(0.5, NaN, 0) == 1`);
/// otherwise `(current - min) / range` clamped by `Math.max(0, ·)` then
/// `Math.min(1, ·)` — NaN propagates through both (Rust `f64::max/min`
/// would diverge), `-0` normalises to `+0` at the lower edge, a NEGATIVE
/// range still divides (probe: `layerIntensity(0.5, 0, 1) == 0.5`).
pub fn layer_intensity(current_opacity: f64, max_opacity: f64, min_opacity: f64) -> f64 {
    let range = max_opacity - min_opacity;
    // JS `if (!range)`: falsy covers 0, -0 and NaN (`-0.0 == 0.0` holds).
    if range == 0.0 || range.is_nan() {
        return 1.0;
    }
    let x = (current_opacity - min_opacity) / range;
    // JS `Math.max(0, x)`: NaN propagates; -0 normalises to +0.
    let floored = if x.is_nan() {
        x
    } else if x <= 0.0 {
        0.0
    } else {
        x
    };
    // JS `Math.min(1, v)`: NaN propagates; >= 1 (incl. +Infinity) → 1.
    if floored.is_nan() {
        floored
    } else if floored >= 1.0 {
        1.0
    } else {
        floored
    }
}

/// `layerAlpha` (`ZenGradientGenerator.mjs:1523`, Q2452): alpha of the
/// colour layer over the underlay — `0.2 + (0.88 - 0.2) * li ** 2`. The
/// original is a class getter reading `this.layerIntensity`; the port takes
/// it as a parameter (documented seam). Probe-pinned constant rounding:
/// `0.88 - 0.2` is `0.67999999999999994`, NOT `0.68`, so `layerAlpha(1)`
/// is `0.87999999999999989`, NOT `0.88`. `li ** 2` via `f64::powf(2.0)`:
/// probe confirmed V8 `x ** 2 === x * x === Math.pow(x, 2)` on the whole
/// grid (incl. `0.1 ** 2 == 0.010000000000000002`, `1e-300 ** 2` underflows
/// to `0`, `(-Inf) ** 2 == +Inf`); glibc `pow` is correctly rounded, so the
/// square matches the exact IEEE product. NaN and ±Infinity pass through
/// (`±Inf ** 2` → `+Inf`, result `+Inf`).
pub fn layer_alpha(layer_intensity: f64) -> f64 {
    K_MIN_LAYER_ALPHA + (K_MAX_LAYER_ALPHA - K_MIN_LAYER_ALPHA) * layer_intensity.powf(2.0)
}

/// `translucentLayerAlpha` (`ZenGradientGenerator.mjs:1530`, Q2453): the
/// translucent-window variant — `0.85 + (0.88 - 0.85) * li ** 2`. Probe
/// quirk: `0.88 - 0.85` is `0.030000000000000027`, and at `li = 1` the sum
/// lands EXACTLY on `0.88` (unlike `layer_alpha(1)`). Same square/NaN/Inf
/// semantics as `layer_alpha`.
pub fn translucent_layer_alpha(layer_intensity: f64) -> f64 {
    K_MIN_TRANSLUCENT_LAYER_ALPHA
        + (K_MAX_LAYER_ALPHA - K_MIN_TRANSLUCENT_LAYER_ALPHA) * layer_intensity.powf(2.0)
}

/// `windowAlpha` (`ZenGradientGenerator.mjs:1538`, Q2454): alpha used where
/// the window itself shows through — `0.35 + (1 - 0.35) * li ** 2`. Probe:
/// `1 - 0.35` is `0.65000000000000002`; at `li = 1` the sum is exactly
/// `1.0`. Same square/NaN/Inf semantics as `layer_alpha`.
pub fn window_alpha(layer_intensity: f64) -> f64 {
    K_MIN_WINDOW_ALPHA + (K_MAX_WINDOW_ALPHA - K_MIN_WINDOW_ALPHA) * layer_intensity.powf(2.0)
}

/// `mixInLinear` (`ZenGradientGenerator.mjs:1563`, Q2458): per-channel lerp
/// in sRGB-LIGHT space through the B081 conversions —
/// `linearToSrgb(srgbToLinear(v1) + (srgbToLinear(v2) - srgbToLinear(v1)) * t)`
/// per channel, channels 0–255. The B081 round-trip quirks propagate:
/// `t = 1` white→white gives `254.99999999999997` (the `to_gamma(1)` tail),
/// `t = 0` is NOT the identity for every channel (probe: `255 → 254.99999999999997`,
/// `50 → 50.000000000000007`, while `64`/`128` round-trip exactly), and the
/// lerp is not bitwise symmetric (`t = 0.25` vs `t = 0.75` differ by 1 ulp
/// on the `114.01513132183159`/`...56` channel). NaN channels propagate
/// per-channel; an Infinity channel yields `Inf - Inf` → NaN; negative
/// channels floor to `0` at the `linear_to_srgb` clamp; `t` outside `[0,1]`
/// extrapolates then clamps (`t = 2` white pair → `255` triple).
pub fn mix_in_linear(rgb1: [f64; 3], rgb2: [f64; 3], t: f64) -> [f64; 3] {
    [
        linear_to_srgb(
            srgb_to_linear(rgb1[0]) + (srgb_to_linear(rgb2[0]) - srgb_to_linear(rgb1[0])) * t,
        ),
        linear_to_srgb(
            srgb_to_linear(rgb1[1]) + (srgb_to_linear(rgb2[1]) - srgb_to_linear(rgb1[1])) * t,
        ),
        linear_to_srgb(
            srgb_to_linear(rgb1[2]) + (srgb_to_linear(rgb2[2]) - srgb_to_linear(rgb1[2])) * t,
        ),
    ]
}

/// `mixInOklab` (`ZenGradientGenerator.mjs:1615`, Q2461): per-channel lerp
/// in OKLAB space — `oklabToRgb(rgbToOklab(rgb1) + (rgbToOklab(rgb2) -
/// rgbToOklab(rgb1)) * t)` — composed from the B081 conversions. Unlike
/// `mix_in_linear` the channels are NOT independent (the Oklab matrix mixes
/// them): probe `mixInOklab([255,0,0], [0,0,255], 0.5)` gives a NONZERO
/// middle channel (`83.033274600884283`). The B081 white round-trip
/// asymmetry shows at `t = 1`: `[255.0, 254.99999779033007,
/// 254.99997071162727]`; `t = 0` is not the identity (probe: `100 →
/// 100.00000712924714`), while the pure-red pair at `t = 0` IS exact
/// (`[255.0, 0, 0]`). NaN/Infinity in ANY channel poison ALL THREE results
/// (the LMS matrix turns `Inf` into `Inf - Inf` → NaN); negative channels
/// give a negative LMS sum (valid negative cbrt) and floor per channel;
/// `t = 2` extrapolates then clamps to the `255` triple.
pub fn mix_in_oklab(rgb1: [f64; 3], rgb2: [f64; 3], t: f64) -> [f64; 3] {
    let lab1 = rgb_to_oklab(rgb1);
    let lab2 = rgb_to_oklab(rgb2);
    oklab_to_rgb([
        lab1[0] + (lab2[0] - lab1[0]) * t,
        lab1[1] + (lab2[1] - lab1[1]) * t,
        lab1[2] + (lab2[2] - lab1[2]) * t,
    ])
}
