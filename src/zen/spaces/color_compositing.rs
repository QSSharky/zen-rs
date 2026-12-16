// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust port; no original code copied.

//! Colour-compositing and relative-luminance family of
//! `ZenGradientGenerator.mjs` (B084 cluster Q2456, Q2457, Q2472, Q2474,
//! Q2475): the over-underlay composite pair, the percentage blend and the
//! WCAG relative-luminance/contrast maths. All five originals are
//! straight-line methods with NO DOM/FFI (queue columns dom=no ffi=no);
//! their class-state reads are explicit parameter seams:
//! `compositeOverUnderlay`'s default `alpha = this.layerAlpha` (B082 port)
//! and `this.underlay` (B083 port) resolve at call sites. JS builtin
//! semantics (`Math.round` ties toward +∞ with `-0` results, `Math.max/
//! min` NaN propagation, threshold `<=` inclusivity) pinned by local
//! host-language probes (Node v24, NOT original-code runs).

/// JS `Math.round` semantics (probe-pinned): NaN → NaN; ±Infinity →
/// itself; ±0 → itself (sign preserved); otherwise ties round toward
/// +∞ (`2.5` → `3`, `-2.5` → `-2`), and a result in `[-0.5, 0)` for a
/// negative input is NEGATIVE zero (`-0.5` → `-0`, `-0.4` → `-0`).
/// Rust `f64::round` diverges (ties away from zero: `-2.5` → `-3`), so
/// the helper mirrors the JS result bit-for-bit. Shared crate-wide
/// (`pub(crate)`) — the geometry module (B086 `get_jsonpos`) reuses it.
pub(crate) fn js_round(x: f64) -> f64 {
    if x.is_nan() {
        return x;
    }
    if x == 0.0 {
        return x;
    }
    if x.is_infinite() {
        return x;
    }
    let r = (x + 0.5).floor();
    if r == 0.0 && x < 0.0 {
        return -0.0;
    }
    r
}

/// `luminance` (`ZenGradientGenerator.mjs:1749`, Q2472): the WCAG
/// relative luminance of `[r, g, b]` (0–255 channels). Each channel is
/// divided by 255, then — per the original comment — the Wikipedia
/// relative-luminance recipe: `v <= 0.03928 ? v / 12.92 : ((v + 0.055)
/// / 1.055) ** 2.4` (threshold INCLUSIVE; note the WCAG-legacy 0.03928,
/// NOT the sRGB-spec 0.04045 of the B081 conversions), weighted sum
/// `a0 * 0.2126 + a1 * 0.7152 + a2 * 0.0722` (left-associative, as the
/// original expression). Probe pins: black → `0`, white → EXACTLY `1`
/// (the weighted constants sum to 1.0 in f64), pure red/green/blue →
/// their coefficient exactly; negative channels take the linear branch
/// (negative contribution); NaN → NaN; +Infinity → +Infinity.
pub fn luminance(rgb: [f64; 3]) -> f64 {
    let a = rgb.map(|v| {
        let v = v / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    a[0] * 0.2126 + a[1] * 0.7152 + a[2] * 0.0722
}

/// `contrastRatio` (`ZenGradientGenerator.mjs:1759`, Q2474): the WCAG
/// contrast ratio `(brightest + 0.05) / (darkest + 0.05)` over the two
/// luminances. `Math.max`/`Math.min` NaN-propagate (probe: NaN in either
/// input → NaN) — Rust `f64::max/min` would ignore NaN, so the JS
/// semantics are spelled out. Probe pins: white/black → EXACTLY `21`;
/// equal luminances → `1` (identical numerator/denominator). The ±0 tie
/// of `Math.max(-0, +0) = +0` is UNOBSERVABLE here (`-0 + 0.05 == +0 +
/// 0.05`); recorded, not divergent.
pub fn contrast_ratio(rgb1: [f64; 3], rgb2: [f64; 3]) -> f64 {
    let lum1 = luminance(rgb1);
    let lum2 = luminance(rgb2);
    let brightest = if lum1.is_nan() || lum2.is_nan() {
        f64::NAN
    } else if lum1 >= lum2 {
        lum1
    } else {
        lum2
    };
    let darkest = if lum1.is_nan() || lum2.is_nan() {
        f64::NAN
    } else if lum1 <= lum2 {
        lum1
    } else {
        lum2
    };
    (brightest + 0.05) / (darkest + 0.05)
}

/// `blendColors` (`ZenGradientGenerator.mjs:1767`, Q2475): the per-channel
/// percentage blend — `p = percentage / 100` is the weight of `rgb1`
/// (`p = 0` yields `rgb2`, `p = 1` yields `rgb1`; probe pins both
/// endpoints), each channel `Math.round(rgb1[i] * p + rgb2[i] * (1 - p))`.
/// The rounding goes through `js_round` (probe: `0.5` ties → `1`, `2.5` →
/// `3`, negative half-ties toward +∞: `-127.5` → `-127`); a NaN
/// percentage poisons all three channels.
pub fn blend_colors(rgb1: [f64; 3], rgb2: [f64; 3], percentage: f64) -> [f64; 3] {
    let p = percentage / 100.0;
    [
        js_round(rgb1[0] * p + rgb2[0] * (1.0 - p)),
        js_round(rgb1[1] * p + rgb2[1] * (1.0 - p)),
        js_round(rgb1[2] * p + rgb2[2] * (1.0 - p)),
    ]
}

/// `compositeOverUnderlay` (`ZenGradientGenerator.mjs:1551`, Q2456): the
/// ROUNDED over-composite — per channel `Math.round(channel * alpha +
/// underlay[i] * (1 - alpha))` (probe: α=0 → underlay exactly, α=1 → the
/// channel, `73.5` → `74`). Seams: the original's default
/// `alpha = this.layerAlpha` (B082 port over class state) and
/// `this.underlay` (B083 port) resolve at call sites — the port takes the
/// resolved values. The original `.map` iterates the actual array length
/// (an over-long rgb would read `underlay[i]` → undefined → NaN); the
/// port models the 3-channel convention with a fixed array.
pub fn composite_over_underlay(rgb: [f64; 3], alpha: f64, underlay: [i32; 3]) -> [f64; 3] {
    [
        js_round(rgb[0] * alpha + underlay[0] as f64 * (1.0 - alpha)),
        js_round(rgb[1] * alpha + underlay[1] as f64 * (1.0 - alpha)),
        js_round(rgb[2] * alpha + underlay[2] as f64 * (1.0 - alpha)),
    ]
}

/// `compositeExact` (`ZenGradientGenerator.mjs:1558`, Q2457): the SAME
/// lerp WITHOUT the rounding (private `#compositeExact` in the original —
/// the queue captured the name; the port is a public free function).
/// Feeds `#paint` (Q2464-family): probe pins `73.5`/`67.6`/`46.25`
/// exact values and NaN-alpha poisoning.
pub fn composite_exact(rgb: [f64; 3], alpha: f64, underlay: [i32; 3]) -> [f64; 3] {
    [
        rgb[0] * alpha + underlay[0] as f64 * (1.0 - alpha),
        rgb[1] * alpha + underlay[1] as f64 * (1.0 - alpha),
        rgb[2] * alpha + underlay[2] as f64 * (1.0 - alpha),
    ]
}
