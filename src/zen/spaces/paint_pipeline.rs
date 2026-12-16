// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust port; no original code copied.

//! Paint-pipeline family of `ZenGradientGenerator.mjs` (B085 cluster
//! Q2450, Q2463, Q2464, Q2465, Q2466, Q2470): the transparency gating
//! (`canBeTransparent`, `isTranslucent`, `paintAlpha`), the exact-composite
//! `paint`, and the two string producers `colorStop`/`paintedStop`. All six
//! originals are straight-line methods with NO DOM/FFI (queue columns
//! dom=no ffi=no); their class-state and pref reads are explicit parameter
//! seams: `#allowTransparencyOnSidebar` (pref `zen.theme.acrylic-sidebar`,
//! default `false`, read at :180), `canBeTransparent` (Q2450 — itself a
//! getter over `isMica` Q2449 and a macos/linux-transparency media query
//! Q2448 easy=no; both resolve to the two bool seams), `this.underlay`
//! (B083 port) and the alpha getters (B082 ports over `layerIntensity`).
//! The string producers embed numbers via JS `Number`->`String`
//! (shortest round-trip; `-0` prints as `0`) and `Number.prototype.toFixed`
//! (ties toward +INFINITY, `-0.004` -> `-0.00`, `-0` -> `0.00`); both
//! semantics are reproduced bit-for-bit and pinned by local host-language
//! probes (Node v24, NOT original-code runs).

use super::color_compositing::{composite_exact, composite_over_underlay};
use super::gradient_alpha::{layer_alpha, translucent_layer_alpha, window_alpha};

/// JS `Number`->`String` for the template-literal interpolations of
/// `colorStop` (probe pins: `String(-0) = "0"` — NO minus; the shortest
/// round-trip rendering matches Rust `Display` on the pipeline domain
/// `[1e-6, 1e21)`: `0.5125`, `0.43562499999999993`, `1`, `0.5`). Outside
/// that domain JS switches to exponential notation (`1e-7` -> `"1e-7"`,
/// `1e21` -> `"1e+21"`) while Rust `Display` stays decimal — recorded as a
/// domain limit, the pipeline never leaves it (channels 0–255-scale,
/// alphas 0–1). `pub(crate)` since B093 (the B091 `js_to_fixed`
/// single-source precedent): the wave-path family
/// (`wave_path::interpolate_wave_path`, Q2511) reuses it for its template
/// literals — the wave domain CAN leave [1e-6, 1e21), so the divergence
/// is pinned in the wave-path tests (probe N2: JS "1e-7" vs Rust
/// "0.0000001") and recorded in FINDINGS B093.
pub(crate) fn js_number_to_string(x: f64) -> String {
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    if x == 0.0 {
        // Both zeros: JS `String(-0)` is `"0"` (probe).
        return "0".to_string();
    }
    format!("{}", x)
}

/// JS `Number.prototype.toFixed(f)` (probe-verified against V8 on 21 values
/// × f ∈ {2, 4}, zero mismatches with the exact-rational algorithm below):
/// NaN → `"NaN"`; ±Infinity → `"±Infinity"`; the spec step `if x < 0, s =
/// "-"` uses JS comparison, so NEGATIVE ZERO KEEPS NO SIGN (`(-0).toFixed(2)`
/// = `"0.00"`) while `(-0.004).toFixed(2)` = `"-0.00"` (sign kept, magnitude
/// rounds to zero). Rounding picks the integer `n` minimising `|n/10^f − x|`
/// with ties toward the LARGER `n` (toward +∞): `0.125` → `0.13`, `0.625` →
/// `0.63` (Rust `{:.2}` would give `0.62` — round-half-even DIVERGES),
/// `-0.5` → `-1`, `2.5` → `3`; binary-representation artefacts follow the
/// exact value (`2.675` → `2.67`, `8.005` → `8.01`, `1.005` → `1.00`).
/// Carries into the integer part (`0.99999999` → `1.00`, `255.995` →
/// `256.00`). `f` is the spec-legal range (JS throws RangeError outside
/// 0–100); the exact path is bounded by `f ≤ 38` (u128 power) and the
/// call sites pass 2 and 4.
///
/// The exact algorithm: decompose `|x| = m · 2^e` from the bits, then
/// `x · 10^f = p/q` with `p = m · 10^f` (· `2^e` when `e ≥ 0`) and
/// `q = 2^−e`; `n = floor((2p + q) / (2q))` in exact integer arithmetic —
/// the +½ with ties-up. A guard (`|x| < 5·10^−(f+1)` → zero digits) is
/// sound because NO double lies strictly between the true threshold and its
/// nearest double. Domain: `|x| < 1e21` exact decimal; at/above it JS
/// switches to exponential form (`(1e21).toFixed(2)` = `"1e+21"`, `f`
/// ignored) — mirrored via Rust `{:e}` (same shortest-round-trip mantissa)
/// plus the `+` sign JS prints for positive exponents.
pub(crate) fn js_to_fixed(x: f64, f: usize) -> String {
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    let (sign, a) = if x < 0.0 { ("-", -x) } else { ("", x) };
    let pow10_f = 10f64.powi(f as i32);
    if a < 0.5 / pow10_f {
        // a · 10^f < 0.5 → zero fractional digits.
        let dot = if f > 0 {
            format!(".{}", "0".repeat(f))
        } else {
            String::new()
        };
        return format!("{}0{}", sign, dot);
    }
    if a >= 1e21 {
        // JS exponential form for |x| ≥ 1e21 (probe pins).
        let e = format!("{:e}", a);
        return format!("{}{}", sign, e.replacen('e', "e+", 1));
    }
    // Exact decomposition a = m · 2^e (a ≥ 5e-5 here, so never subnormal
    // and −e ≤ 67; p, q, 2p+q all fit u128 — domain bound |x| < 1e21).
    let bits = a.to_bits();
    let exp_field = ((bits >> 52) & 0x7FF) as i32;
    let mant = bits & ((1u64 << 52) - 1);
    let (m, e): (u128, i32) = if exp_field == 0 {
        (mant as u128, -1074)
    } else {
        (mant as u128 + (1u128 << 52), exp_field - 1075)
    };
    let pow10 = 10u128.pow(f as u32);
    let (p, q): (u128, u128) = if e >= 0 {
        (m * pow10 * (1u128 << e), 1)
    } else {
        (m * pow10, 1u128 << (-e))
    };
    // n = floor((2p + q) / (2q)) — exact, ties toward the larger n.
    let n = (2 * p + q) / (2 * q);
    let int_part = n / pow10;
    if f == 0 {
        format!("{}{}", sign, int_part)
    } else {
        format!("{}{}.{:0width$}", sign, int_part, n % pow10, width = f)
    }
}

/// `canBeTransparent` (`ZenGradientGenerator.mjs:1501`, Q2450): the getter
/// `isMica || mediaQuery('(-moz-platform: macos) or ((-moz-platform: linux)
/// and -moz-pref("zen.widget.linux.transparency"))').matches`. Seams:
/// `is_mica` (the Q2449 getter — `#mediaQuery` DOM, easy=no) and
/// `macos_or_linux_transparency` (the media-query match). Short-circuit:
/// `is_mica = true` yields `true` regardless of the second seam (same `||`
/// semantics as the original).
pub fn can_be_transparent(is_mica: bool, macos_or_linux_transparency: bool) -> bool {
    is_mica || macos_or_linux_transparency
}

/// `isTranslucent` (`ZenGradientGenerator.mjs:1629`, Q2463): private
/// `#isTranslucent(forToolbar = false)` — `forToolbar ?
/// #allowTransparencyOnSidebar : this.canBeTransparent`. Seams: the
/// `zen.theme.acrylic-sidebar` pref (default `false`, :180) and the
/// resolved `can_be_transparent` (Q2450 port).
pub fn is_translucent(
    for_toolbar: bool,
    allow_transparency_on_sidebar: bool,
    can_be_transparent: bool,
) -> bool {
    if for_toolbar {
        allow_transparency_on_sidebar
    } else {
        can_be_transparent
    }
}

/// `paintAlpha` (`ZenGradientGenerator.mjs:1639`, Q2465): private
/// `#paintAlpha(forToolbar = false)` — `#isTranslucent(forToolbar) ?
/// this.translucentLayerAlpha : this.layerAlpha` (B082 getters over
/// `layerIntensity`). The seam is the resolved `layer_intensity`; the B082
/// formulas are `0.85 + 0.03·li²` (translucent) and `0.2 + 0.68·li²`
/// (probe pins: li=0.5 → 0.8574999999999999 / 0.37, li=1 → 0.88 /
/// 0.8799999999999999, li=0 → 0.85 / 0.2).
pub fn paint_alpha(
    for_toolbar: bool,
    allow_transparency_on_sidebar: bool,
    can_be_transparent: bool,
    layer_intensity: f64,
) -> f64 {
    if is_translucent(
        for_toolbar,
        allow_transparency_on_sidebar,
        can_be_transparent,
    ) {
        translucent_layer_alpha(layer_intensity)
    } else {
        layer_alpha(layer_intensity)
    }
}

/// `paint` (`ZenGradientGenerator.mjs:1635`, Q2464): private `#paint(rgb,
/// forToolbar = false)` — `#compositeExact(rgb, #paintAlpha(forToolbar))`;
/// `#compositeExact` also reads `this.underlay` (B083 port), so the
/// resolved underlay is the last seam. NOT a no-op alias: it wires the
/// alpha-selection pipeline (probe: non-translucent li=1 → alpha
/// 0.8799999999999999 over the dark underlay; translucent li=0.5 →
/// 0.8574999999999999).
pub fn paint(
    rgb: [f64; 3],
    for_toolbar: bool,
    allow_transparency_on_sidebar: bool,
    can_be_transparent: bool,
    layer_intensity: f64,
    underlay: [i32; 3],
) -> [f64; 3] {
    composite_exact(
        rgb,
        paint_alpha(
            for_toolbar,
            allow_transparency_on_sidebar,
            can_be_transparent,
            layer_intensity,
        ),
        underlay,
    )
}

/// `colorStop` (`ZenGradientGenerator.mjs:1645`, Q2466): private
/// `#colorStop(rgb, forToolbar = false, alphaScale = 1)` — the ROUNDED
/// over-composite (B084 `compositeOverUnderlay`) at the pipeline alpha,
/// then a CSS string: translucent → `rgba(r, g, b, windowAlpha·alphaScale)`
/// (probe: li=0.5 sc=1 → `rgba(112, 112, 112, 0.5125)`, sc=0.85 →
/// `rgba(112, 112, 112, 0.43562499999999993)` — the full shortest
/// round-trip); non-translucent → `rgb(r, g, b)` when `alphaScale === 1`
/// (STRICT equality; probe: `rgb(59, 59, 59)`) else `rgba(r, g, b,
/// alphaScale)` (probe: `rgba(59, 59, 59, 0.5)` — Number→String, NOT
/// fixed-width). The default `alphaScale = 1` resolves at call sites.
pub fn color_stop(
    rgb: [f64; 3],
    for_toolbar: bool,
    allow_transparency_on_sidebar: bool,
    can_be_transparent: bool,
    layer_intensity: f64,
    alpha_scale: f64,
    underlay: [i32; 3],
) -> String {
    let [r, g, b] = composite_over_underlay(
        rgb,
        paint_alpha(
            for_toolbar,
            allow_transparency_on_sidebar,
            can_be_transparent,
            layer_intensity,
        ),
        underlay,
    );
    if is_translucent(
        for_toolbar,
        allow_transparency_on_sidebar,
        can_be_transparent,
    ) {
        let alpha = window_alpha(layer_intensity) * alpha_scale;
        format!(
            "rgba({}, {}, {}, {})",
            js_number_to_string(r),
            js_number_to_string(g),
            js_number_to_string(b),
            js_number_to_string(alpha)
        )
    } else if alpha_scale == 1.0 {
        format!(
            "rgb({}, {}, {})",
            js_number_to_string(r),
            js_number_to_string(g),
            js_number_to_string(b)
        )
    } else {
        format!(
            "rgba({}, {}, {}, {})",
            js_number_to_string(r),
            js_number_to_string(g),
            js_number_to_string(b),
            js_number_to_string(alpha_scale)
        )
    }
}

/// `paintedStop` (`ZenGradientGenerator.mjs:1733`, Q2470): private
/// `#paintedStop(rgb, alpha, forToolbar)` — channels rendered with
/// `toFixed(2)`, the alpha `windowAlpha·alpha` when translucent else
/// `alpha` itself, all through `toFixed(4)` (probe pins: translucent
/// li=0.5 alpha=0.5 → `rgba(73.50, 73.50, 73.50, 0.2562)` — 0.25625 is
/// NOT an exact binary tie, it rounds DOWN; `200.125` IS → `200.13`;
/// `100.005` → `100.00`).
pub fn painted_stop(
    rgb: [f64; 3],
    alpha: f64,
    for_toolbar: bool,
    allow_transparency_on_sidebar: bool,
    can_be_transparent: bool,
    layer_intensity: f64,
) -> String {
    let r = js_to_fixed(rgb[0], 2);
    let g = js_to_fixed(rgb[1], 2);
    let b = js_to_fixed(rgb[2], 2);
    let value = if is_translucent(
        for_toolbar,
        allow_transparency_on_sidebar,
        can_be_transparent,
    ) {
        window_alpha(layer_intensity) * alpha
    } else {
        alpha
    };
    format!("rgba({}, {}, {}, {})", r, g, b, js_to_fixed(value, 4))
}
