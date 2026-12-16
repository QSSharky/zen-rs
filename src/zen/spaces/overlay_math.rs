// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust port; no original code copied.

//! Overlay-math family of `ZenGradientGenerator.mjs` (B090 cluster
//! Q2467, Q2469): the base-mix position resolver (`baseMixAt` :1659 —
//! pure overlay geometry) and the overlay-stop solver (`solveOverlayStop`
//! :1710 — alpha resolution + un-composite of the painted target over the
//! underlay). Both feed `overlayLayers` (:1678, Q2468 — queued, medium)
//! together with `painted_stop` (DONE, paint_pipeline). SEAM DESIGN
//! (QUESTIONS.md B090 entry): `solve_overlay_stop` calls the DONE-ported
//! `paint` (paint_pipeline) and `mix_in_linear` (gradient_alpha) with the
//! same flat seam fan-out (for_toolbar / allow_transparency_on_sidebar /
//! can_be_transparent / layer_intensity / underlay — the `paint`
//! convention); `base_mix_at` is pure. JS `Math.min/max` semantics
//! (NaN poisons; the ±0 tie rules) pinned by local host-language probes
//! (Node v24, `/tmp/opencode/b090_probe.js` + `b090_probe2.js`, NOT
//! original-code runs): `Math.max(0,-0) = +0`, `Math.max(-0,0) = +0`,
//! `Math.max(-0,-0) = -0`; `Math.min(0,-0) = -0`, `Math.min(-0,0) = -0`;
//! NaN propagates through both (Rust `f64::min/max` would diverge —
//! they return the non-NaN operand).

use super::gradient_alpha::mix_in_linear;
use super::paint_pipeline::paint;

/// `kOverlayReferenceAspect` (`ZenGradientGenerator.mjs:24`) — `16 / 10`.
pub const K_OVERLAY_REFERENCE_ASPECT: f64 = 16.0 / 10.0;

/// `kBaseGradientStart` (`ZenGradientGenerator.mjs:17`) — `0`.
pub const K_BASE_GRADIENT_START: f64 = 0.0;

/// `kBaseGradientEnd` (`ZenGradientGenerator.mjs:18`) — `0.75`.
pub const K_BASE_GRADIENT_END: f64 = 0.75;

/// `kOverlayMaxAlpha` (`ZenGradientGenerator.mjs:21`) — `0.9`.
pub const K_OVERLAY_MAX_ALPHA: f64 = 0.9;

/// JS `Math.max` (probe-pinned edge table): NaN poisons the result;
/// zero ties — `+0` unless BOTH are `-0` (`Math.max(0,-0) = +0`,
/// `Math.max(-0,0) = +0`, `Math.max(-0,-0) = -0`); non-zero ties are
/// identical values (first argument). Rust `f64::max` diverges on NaN
/// (returns the non-NaN operand) and its ±0 tie is unspecified.
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a < b {
        b
    } else if a > b {
        a
    } else if a == 0.0 && b == 0.0 {
        if a.is_sign_negative() && b.is_sign_negative() {
            -0.0
        } else {
            0.0
        }
    } else {
        a
    }
}

/// JS `Math.min` (probe-pinned edge table): NaN poisons; zero ties —
/// `-0` unless BOTH are `+0` (`Math.min(0,-0) = -0`,
/// `Math.min(-0,0) = -0`); non-zero ties are identical values.
fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a > b {
        b
    } else if a < b {
        a
    } else if a == 0.0 && b == 0.0 {
        if a.is_sign_positive() && b.is_sign_positive() {
            0.0
        } else {
            -0.0
        }
    } else {
        a
    }
}

/// `baseMixAt` (`ZenGradientGenerator.mjs:1659`, Q2467) — the private
/// `#baseMixAt(u, v)` overlay geometry: `tan = 1 / kOverlayReferenceAspect`
/// (probe: `1/(16/10) === 0.625` EXACTLY in IEEE), `dx = min(1, 1/tan) = 1`,
/// `dy = min(1, tan) = 0.625`, `ax = 0.5 - dx/2 = 0`, `ay = 0.5 - dy/2 =
/// 0.1875`, `t = clamp01(((u-ax)*dx + (v-ay)*dy) / (dx²+dy²))` (denominator
/// `1.390625` — never zero), then `clamp01((t - kBaseGradientStart) /
/// (kBaseGradientEnd - kBaseGradientStart))` = `clamp01(t / 0.75)`. Probe
/// pins: (0,0)→0, (1,1)→1, (0.5,0.1875)→0.4794007490636704, (0,1)→
/// 0.4868913857677903, (1,0)→0.846441947565543, (0.5,0.5)→0.6666666666666666,
/// (0.1875,0)→0.06741573033707865; NaN u/v → NaN (js_min/js_max poison);
/// +Inf → 1, -Inf → 0; (-0,-0) → +0 (the clamp normalises). The original
/// is a private method over the class constants — the port is PURE over
/// the exported constants (no state).
pub fn base_mix_at(u: f64, v: f64) -> f64 {
    let tan = 1.0 / K_OVERLAY_REFERENCE_ASPECT;
    let dx = js_min(1.0, 1.0 / tan);
    let dy = js_min(1.0, tan);
    let ax = 0.5 - dx / 2.0;
    let ay = 0.5 - dy / 2.0;
    let t_raw = ((u - ax) * dx + (v - ay) * dy) / (dx * dx + dy * dy);
    // JS: Math.min(1, Math.max(0, t_raw)) — NaN propagates (probe).
    let t = js_min(1.0, js_max(0.0, t_raw));
    // JS: Math.min(1, Math.max(0, (t - start) / (end - start))).
    js_min(
        1.0,
        js_max(
            0.0,
            (t - K_BASE_GRADIENT_START) / (K_BASE_GRADIENT_END - K_BASE_GRADIENT_START),
        ),
    )
}

/// `solveOverlayStop` (`ZenGradientGenerator.mjs:1710`, Q2469) — the
/// private `#solveOverlayStop(base, overlay, t, forToolbar = false)`:
/// `under = #paint(base)`, `target = #paint(#mixInLinear(base, overlay,
/// t * kOverlayMaxAlpha))`, then the per-channel alpha resolution
/// (`v < u && u > 0` → `max(alpha, (u-v)/u)`; `v > u && u < 255` →
/// `max(alpha, (v-u)/(255-u))`; the guards prevent division by zero),
/// `alpha = min(1, alpha)`, and the un-composite
/// `color = min(255, max(0, (v - under*(1-alpha)) / alpha))`. Probe pins
/// (fake-seam formula block + real-chain vectors, `b090_probe.js` /
/// `b090_probe2.js`): alpha=1 path → color clamped target; alpha<init
/// path keeps `t*0.9` (case2: 0.9); ratio>1 clamps to 1 (case3); u=0 and
/// u=255 guards (case4: 0.45, case5: 0.9); t=0 with equal colours →
/// 0/0 = NaN color (case6 — OUT OF DOMAIN: the call site `overlayLayers`
/// uses `t = j/(kGradientStops-1)`, j ≥ 1 → t ≥ 1/11); NaN channel →
/// branch skipped, color NaN (case7); t=-0 → alpha -0, color NaN (case8,
/// IEEE 0/-0 = NaN); t=2 → alpha min(1, 1.8) = 1 (case9). SEAMS: the
/// flat `paint` fan-out (for_toolbar / allow_transparency_on_sidebar /
/// can_be_transparent / layer_intensity / underlay — the DONE `paint`
/// convention); `.map` iterates the fixed 3-channel convention (the
/// original maps the painted triple — always 3).
#[allow(clippy::too_many_arguments)] // paint fan-out mirror (precedent: zen/about/update_ops.rs:154)
pub fn solve_overlay_stop(
    base: [f64; 3],
    overlay: [f64; 3],
    t: f64,
    for_toolbar: bool,
    allow_transparency_on_sidebar: bool,
    can_be_transparent: bool,
    layer_intensity: f64,
    underlay: [i32; 3],
) -> ([f64; 3], f64) {
    let under = paint(
        base,
        for_toolbar,
        allow_transparency_on_sidebar,
        can_be_transparent,
        layer_intensity,
        underlay,
    );
    let mixed = mix_in_linear(base, overlay, t * K_OVERLAY_MAX_ALPHA);
    let target = paint(
        mixed,
        for_toolbar,
        allow_transparency_on_sidebar,
        can_be_transparent,
        layer_intensity,
        underlay,
    );
    let mut alpha = t * K_OVERLAY_MAX_ALPHA;
    for channel in 0..3 {
        let u = under[channel];
        let v = target[channel];
        // JS strict comparisons: NaN fails BOTH (`v < u` false, `v > u`
        // false — probe case7: the branch is SKIPPED).
        if v < u && u > 0.0 {
            alpha = js_max(alpha, (u - v) / u);
        } else if v > u && u < 255.0 {
            alpha = js_max(alpha, (v - u) / (255.0 - u));
        }
    }
    let alpha = js_min(1.0, alpha);
    let mut color = [0.0; 3];
    for channel in 0..3 {
        // Division by alpha: alpha=0 → ±Inf/NaN (IEEE, probe case6/8);
        // negative alpha flips the sign (out of domain — t ≥ 0 at the
        // call site).
        let x = (target[channel] - under[channel] * (1.0 - alpha)) / alpha;
        color[channel] = js_min(255.0, js_max(0.0, x));
    }
    (color, alpha)
}
