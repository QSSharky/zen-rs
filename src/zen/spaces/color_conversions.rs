// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust port; no original code copied.

//! sRGB ↔ linear ↔ Oklab colour conversions — the head-of-file family of
//! `ZenGradientGenerator.mjs` consumed by the gradient-interpolation code
//! (B081 cluster Q2389–Q2394). The transfer-curve pair, the 0–255 channel
//! pair and the Oklab round-trip; all six are pure, branch-light f64 math.
//! Constants are published sRGB/Oklab spec values; JS builtin semantics
//! (sign/max/min/cbrt/`**`) pinned by local host-language probes (Node v24,
//! NOT original-code runs).

/// JavaScript `Math.sign` semantics (probe): NaN stays NaN, ±0 keeps its
/// sign — Rust's `f64::signum` diverges at zero (`signum(0.0) == 1.0`) —
/// non-zero finite/infinite values map to ±1 (probe: `sign(±Inf) == ±1`).
fn js_sign(c: f64) -> f64 {
    if c.is_nan() || c == 0.0 {
        c
    } else {
        c.signum()
    }
}

/// `toLinear` (`ZenGradientGenerator.mjs:43`, Q2389): one light channel —
/// the absolute value picks the sRGB transfer branch at 0.04045 (linear
/// segment `a/12.92`, otherwise the 2.4-power curve), then the original
/// sign is re-applied. Power path via `f64::powf`.
pub fn to_linear(c: f64) -> f64 {
    let a = c.abs();
    let branch = if a <= 0.04045 {
        a / 12.92
    } else {
        ((a + 0.055) / 1.055).powf(2.4)
    };
    js_sign(c) * branch
}

/// `toGamma` (`ZenGradientGenerator.mjs:50`, Q2390): inverse transfer —
/// threshold 0.0031308, linear segment `a*12.92`, otherwise the tail
/// `1.055*a^(1/2.4) - 0.055`. Probe quirk: that tail evaluates to
/// 0.9999999999999999 at a=1 (f64 rounding of the constants), NOT 1.0.
pub fn to_gamma(c: f64) -> f64 {
    let a = c.abs();
    let branch = if a <= 0.0031308 {
        a * 12.92
    } else {
        1.055 * a.powf(1.0 / 2.4) - 0.055
    };
    js_sign(c) * branch
}

/// `srgbToLinear` (`ZenGradientGenerator.mjs:57`, Q2391): the 0–255 channel
/// scale into linear light — pure delegation `toLinear(channel/255)`. NO
/// clamping: out-of-range channels pass through (probe: 500 → 4.729985877470223).
pub fn srgb_to_linear(channel: f64) -> f64 {
    to_linear(channel / 255.0)
}

/// `linearToSrgb` (`ZenGradientGenerator.mjs:61`, Q2392): linear light back
/// to the 0–255 channel scale — `Math.min(255, Math.max(0, toGamma(c)*255))`.
/// Probe-pinned JS max/min semantics: NaN propagates (Rust's `f64::clamp`
/// would diverge — `f64::max` returns the non-NaN operand), -0 normalises to
/// +0 at the lower edge (probe: `max(0,-0) == +0`), +Infinity clamps to 255.
pub fn linear_to_srgb(c: f64) -> f64 {
    let v = to_gamma(c) * 255.0;
    let floored = if v.is_nan() {
        v
    } else if v <= 0.0 {
        0.0
    } else {
        v
    };
    if floored.is_nan() {
        floored
    } else if floored >= 255.0 {
        255.0
    } else {
        floored
    }
}

/// `rgbToOklab` (`ZenGradientGenerator.mjs:65`, Q2393): a 0–255 colour into
/// Oklab via the linear-light LMS cube roots (published Oklab matrix — spec
/// constants). Straight line: zero branches. NaN propagates through
/// `srgb_to_linear`/`cbrt`; negative channels give a negative LMS sum
/// (negative `cbrt` is valid — probe: `cbrt(-8) == -2`); no panic.
pub fn rgb_to_oklab(color: [f64; 3]) -> [f64; 3] {
    let lr = srgb_to_linear(color[0]);
    let lg = srgb_to_linear(color[1]);
    let lb = srgb_to_linear(color[2]);
    let l = (0.4122214708 * lr + 0.5363325363 * lg + 0.0514459929 * lb).cbrt();
    let m = (0.2119034982 * lr + 0.6806995451 * lg + 0.1073969566 * lb).cbrt();
    let s = (0.0883024619 * lr + 0.2817188376 * lg + 0.6299787005 * lb).cbrt();
    [
        0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
    ]
}

/// `oklabToRgb` (`ZenGradientGenerator.mjs:88`, Q2394): Oklab back to the
/// 0–255 channel scale (inverse LMS cubes, then the clamped `linear_to_srgb`
/// per channel). Straight line: zero branches. `x ** 3` is `f64::powf(x, 3.0)`
/// (negative base with integer exponent exact — probe: `(-2)**3 == -8`);
/// +Infinity lab input makes the LMS matrix produce Inf−Inf → NaN channels
/// (IEEE determinism — identical op order as the engine).
pub fn oklab_to_rgb(color: [f64; 3]) -> [f64; 3] {
    let lab_l = color[0];
    let lab_a = color[1];
    let lab_b = color[2];
    let l = (lab_l + 0.3963377774 * lab_a + 0.2158037573 * lab_b).powf(3.0);
    let m = (lab_l - 0.1055613458 * lab_a - 0.0638541728 * lab_b).powf(3.0);
    let s = (lab_l - 0.0894841775 * lab_a - 1.291485548 * lab_b).powf(3.0);
    let lr = 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s;
    let lg = -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s;
    let lb = -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s;
    [linear_to_srgb(lr), linear_to_srgb(lg), linear_to_srgb(lb)]
}
