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

use super::color_conversions::{oklab_to_rgb, rgb_to_oklab};
use super::geometry::wrap;
use super::gradient_alpha::mix_in_linear;
use super::paint_pipeline::{js_to_fixed, paint, painted_stop};

/// `kOverlayReferenceAspect` (`ZenGradientGenerator.mjs:24`) — `16 / 10`.
pub const K_OVERLAY_REFERENCE_ASPECT: f64 = 16.0 / 10.0;

/// `kBaseGradientStart` (`ZenGradientGenerator.mjs:17`) — `0`.
pub const K_BASE_GRADIENT_START: f64 = 0.0;

/// `kBaseGradientEnd` (`ZenGradientGenerator.mjs:18`) — `0.75`.
pub const K_BASE_GRADIENT_END: f64 = 0.75;

/// `kOverlayMaxAlpha` (`ZenGradientGenerator.mjs:21`) — `0.9`.
pub const K_OVERLAY_MAX_ALPHA: f64 = 0.9;

/// `kGradientStops` (`ZenGradientGenerator.mjs:14`) — `12`: the stop count
/// of the base gradient AND of each overlay strip (the strip loop runs
/// `j = 1 .. kGradientStops-1` = 11 painted stops + 1 transparent stop).
pub const K_GRADIENT_STOPS: usize = 12;

/// `kGradientChroma` (`ZenGradientGenerator.mjs:15`) — `0`: the chroma
/// blend weight in `mixBase`. Probe quirk: with `0` the vivid chroma is
/// CANCELLED (`(vivid-v) * 0`), so the output degenerates to the plain
/// LAB lerp — but the whole hue/chroma machinery still runs and NaN can
/// leak through the `NaN * 0` path.
pub const K_GRADIENT_CHROMA: f64 = 0.0;

/// `kGradientHueEase` (`ZenGradientGenerator.mjs:16`) — `0`: the hue-ease
/// weight in `mixBase` (`eased = t + (smooth - t) * 0`). Same degeneracy
/// as `K_GRADIENT_CHROMA`: the smoothstep runs but cannot move the output
/// (finite inputs), only NaN paths leak.
pub const K_GRADIENT_HUE_EASE: f64 = 0.0;

/// `kOverlayStart` (`ZenGradientGenerator.mjs:19`) — `0`: the strip stop
/// range start (position fraction).
pub const K_OVERLAY_START: f64 = 0.0;

/// `kOverlayEnd` (`ZenGradientGenerator.mjs:20`) — `1`: the strip stop
/// range end (position fraction).
pub const K_OVERLAY_END: f64 = 1.0;

/// `kOverlayStrips` (`ZenGradientGenerator.mjs:22`) — `64`: the number of
/// overlay background layers (strips), each `calc(i * width)` wide.
pub const K_OVERLAY_STRIPS: usize = 64;

/// `kOverlayAngle` (`ZenGradientGenerator.mjs:23`) — `180`: the
/// `linear-gradient` angle (degrees) of every strip.
pub const K_OVERLAY_ANGLE: i32 = 180;

/// JS `Math.max` (probe-pinned edge table): NaN poisons the result;
/// zero ties — `+0` unless BOTH are `-0` (`Math.max(0,-0) = +0`,
/// `Math.max(-0,0) = +0`, `Math.max(-0,-0) = -0`); non-zero ties are
/// identical values (first argument). Rust `f64::max` diverges on NaN
/// (returns the non-NaN operand) and its ±0 tie is unspecified.
/// `pub(crate)` since B095 (the B091 `js_to_fixed` single-source
/// precedent): `gradient_pipeline::get_gradient` (Q2476 :1819-1826)
/// reuses the clamp pair instead of a private copy.
pub(crate) fn js_max(a: f64, b: f64) -> f64 {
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
/// `pub(crate)` since B095 (the B091 `js_to_fixed` single-source
/// precedent): `gradient_pipeline::get_gradient` (Q2476 :1819-1826)
/// reuses the clamp pair instead of a private copy.
pub(crate) fn js_min(a: f64, b: f64) -> f64 {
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

/// `mixBase` (`ZenGradientGenerator.mjs:1571`, Q2459) — the Oklab mix with
/// the hue-arc machinery: `plain` = per-channel LAB lerp; `c1/c2` =
/// `Math.hypot` chromas; `h1/h2` = `Math.atan2` hues; `dh = wrap(h2-h1)`
/// (the private `:1583` wrap lambda — the DONE `wrap` (Q2460,
/// geometry.rs:99) is the SAME mechanism, reused); the optional `via`
/// colour (`via = null` default → `Option::None`) may flip `dh` by ±2π
/// when it lies OFF the short arc (`Math.sign(dh || 1)` — falsy `dh`
/// (0, -0, NaN) maps to +1, probe-pinned); `smooth = t*t*(3-2t)` smoothstep
/// eases the hue by `kGradientHueEase`; zero-chroma endpoints (`c < 1e-4`)
/// follow the OTHER endpoint's hue; `vivid` = [plainL, chroma·cos(hue),
/// chroma·sin(hue)]; the return blends `plain` toward `vivid` by
/// `kGradientChroma`. DEGENERACY (probe-pinned, b091_probe.js): BOTH
/// weights are `0` in the shipped constants — `kGradientHueEase = 0`
/// freezes `eased = t` and `kGradientChroma = 0` cancels the chroma
/// `(vivid-v) * 0` — so for FINITE inputs the output is bit-identical to
/// the plain LAB lerp through `oklab_to_rgb` (probe: M1 ≡ M13
/// `mixInOklab`; M5/M6/M11/M12 with via = yellow/zero/green/NaN ≡ M2 —
/// the via arc machinery runs but cannot move the output). NaN LEAKS:
/// `NaN * 0 = NaN` poisons the blend (probe: NaN rgb1/rgb2/t → all-NaN
/// triple); +Inf rgb1 → LMS `Inf − Inf` → NaN (the `oklab_to_rgb` quirk,
/// Q2394). Probe vectors: M1 [255,80,0]→[0,40,120] t=0.5 →
/// [132.47852015178182, 77.90366097434452, 97.13679824171768]; M8 t=2 →
/// [0, 0, 133.62568595544587] (extrapolation clamps two channels to 0);
/// M9 t=-0 → [255, 79.99999607377151, 0] (the B081 round-trip quirk:
/// `to_gamma(1)`-style tail — NOT the exact input). SEAM: `via` is
/// `Option<[f64; 3]>` (JS `via = null` default; the call site
/// `overlayLayers` passes `rgbs[2]`).
pub fn mix_base(rgb1: [f64; 3], rgb2: [f64; 3], t: f64, via: Option<[f64; 3]>) -> [f64; 3] {
    let lab1 = rgb_to_oklab(rgb1);
    let lab2 = rgb_to_oklab(rgb2);
    // JS: lab1.map((v, i) => v + (lab2[i] - v) * t) — exact op order.
    let mut plain = [0.0; 3];
    for i in 0..3 {
        plain[i] = lab1[i] + (lab2[i] - lab1[i]) * t;
    }
    let c1 = lab1[1].hypot(lab1[2]);
    let c2 = lab2[1].hypot(lab2[2]);
    let h1 = lab1[2].atan2(lab1[1]);
    let h2 = lab2[2].atan2(lab2[1]);
    let mut dh = wrap(h2 - h1);
    // JS: via && rgbToOklab(via) — null/None skips; a NaN via triple gives
    // NaN chroma → `NaN > 1e-4` false → skipped (probe M12).
    if let Some(via_rgb) = via {
        let lab_via = rgb_to_oklab(via_rgb);
        if lab_via[1].hypot(lab_via[2]) > 1e-4 {
            let to_via = wrap(lab_via[2].atan2(lab_via[1]) - h1);
            // JS ternary on the SIGN of dh (NaN >= 0 is false → else arm).
            let on_short_arc = if dh >= 0.0 {
                to_via >= 0.0 && to_via <= dh
            } else {
                to_via <= 0.0 && to_via >= dh
            };
            if !on_short_arc {
                // JS Math.sign(dh || 1): falsy dh (0, -0, NaN) → +1;
                // negative dh → -1 (dh -= -1*2π == dh += 2π).
                let s = if dh.is_nan() || dh == 0.0 || dh > 0.0 {
                    1.0
                } else {
                    -1.0
                };
                dh -= s * 2.0 * std::f64::consts::PI;
            }
        }
    }
    // JS: smooth = t * t * (3 - 2 * t); eased = t + (smooth - t) * kGradientHueEase.
    let smooth = t * t * (3.0 - 2.0 * t);
    let eased = t + (smooth - t) * K_GRADIENT_HUE_EASE;
    // JS ternary chain: NaN chroma fails `< 1e-4` → falls through (probe M7).
    let hue = if c1 < 1e-4 {
        h2
    } else if c2 < 1e-4 {
        h1
    } else {
        h1 + dh * eased
    };
    let chroma = c1 + (c2 - c1) * t;
    let vivid = [plain[0], chroma * hue.cos(), chroma * hue.sin()];
    // JS: plain.map((v, i) => v + (vivid[i] - v) * kGradientChroma) —
    // with the shipped 0 weight this is plain ± 0 (NaN leaks when vivid
    // is NaN — probe M7/M14/M15/M16).
    let mut final_lab = [0.0; 3];
    for i in 0..3 {
        final_lab[i] = plain[i] + (vivid[i] - plain[i]) * K_GRADIENT_CHROMA;
    }
    oklab_to_rgb(final_lab)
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

/// `overlayLayers` (`ZenGradientGenerator.mjs:1678`, Q2468) — the private
/// `#overlayLayers(rgbs, forToolbar = false)`: builds the `kOverlayStrips`
/// (64) CSS `linear-gradient` strips laid over the base gradient. Per
/// strip `i`: `u = (i + 0.5) / 64` (strip centre); stop 0 is
/// `transparent 0%` (`kOverlayStart * 100` → `0` prints as `0`, probe);
/// then `j = 1 .. 11` (`kGradientStops - 1`): `t = j / 11`,
/// `v = kOverlayStart + t * (kOverlayEnd - kOverlayStart)` = `t`, the
/// base colour is `mixBase(rgbs[0], rgbs[1], baseMixAt(u, v), rgbs[2])`
/// (DONE Q2459 + Q2467), the stop is
/// `paintedStop(solveOverlayStop(base, rgbs[2], t), ...) + " " +
/// (v * 100).toFixed(1) + "%"` (DONE painted_stop + B090 solver); the
/// layer string is
/// `linear-gradient(180deg, <stops>) calc(i * <width>) 0 / <width> 100%
/// no-repeat` with `width = round(up, var(--zen-gradient-width) / 64,
/// 1px)` — CSS template strings VERBATIM (probe-pinned LAYER0/LAYER63).
/// Position tokens (probe): 9.1, 18.2, 27.3, 36.4, 45.5, 54.5, 63.6,
/// 72.7, 81.8, 90.9, 100.0. SEAM: the flat paint fan-out (the original
/// reads class state — layerAlpha/underlay/windowAlpha — the DONE
/// convention); `rgbs` = [[f64; 3]; 3] (the call site `getGradient`
/// :1839 passes start/end/via triples, `rgbs.length > 2` guard lives in
/// the COVERING method, queued separately). NaN rgbs → `rgba(NaN, NaN,
/// NaN, <alpha>)` stops (probe: js_to_fixed NaN → "NaN", the alpha stays
/// finite — the NaN channels only poison the COLOR, not the alpha
/// resolution: both strict comparisons fail).
pub fn overlay_layers(
    rgbs: [[f64; 3]; 3],
    for_toolbar: bool,
    allow_transparency_on_sidebar: bool,
    can_be_transparent: bool,
    layer_intensity: f64,
    underlay: [i32; 3],
) -> Vec<String> {
    let mut layers: Vec<String> = Vec::with_capacity(K_OVERLAY_STRIPS);
    // JS template: `round(up, var(--zen-gradient-width) / ${kOverlayStrips}, 1px)`.
    let width = format!(
        "round(up, var(--zen-gradient-width) / {}, 1px)",
        K_OVERLAY_STRIPS
    );
    for i in 0..K_OVERLAY_STRIPS {
        let u = (i as f64 + 0.5) / K_OVERLAY_STRIPS as f64;
        // JS: [`transparent ${kOverlayStart * 100}%`] — 0*100 = 0 → "0".
        let mut stops: Vec<String> = vec![format!("transparent {}%", K_OVERLAY_START * 100.0)];
        for j in 1..K_GRADIENT_STOPS {
            let t = j as f64 / (K_GRADIENT_STOPS - 1) as f64;
            let v = K_OVERLAY_START + t * (K_OVERLAY_END - K_OVERLAY_START);
            let base = mix_base(rgbs[0], rgbs[1], base_mix_at(u, v), Some(rgbs[2]));
            let (color, alpha) = solve_overlay_stop(
                base,
                rgbs[2],
                t,
                for_toolbar,
                allow_transparency_on_sidebar,
                can_be_transparent,
                layer_intensity,
                underlay,
            );
            let stop = painted_stop(
                color,
                alpha,
                for_toolbar,
                allow_transparency_on_sidebar,
                can_be_transparent,
                layer_intensity,
            );
            // JS: `${paintedStop(...)} ${(v * 100).toFixed(1)}%`.
            stops.push(format!("{} {}%", stop, js_to_fixed(v * 100.0, 1)));
        }
        // JS: `linear-gradient(${kOverlayAngle}deg, ${stops.join(", ")})
        // calc(${i} * ${width}) 0 / ${width} 100% no-repeat` — verbatim.
        layers.push(format!(
            "linear-gradient({}deg, {}) calc({} * {}) 0 / {} 100% no-repeat",
            K_OVERLAY_ANGLE,
            stops.join(", "),
            i,
            width,
            width
        ));
    }
    layers
}
