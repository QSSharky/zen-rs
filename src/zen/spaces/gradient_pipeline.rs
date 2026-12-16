// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust port; no original code copied.

//! Gradient-pipeline family of `ZenGradientGenerator.mjs` (B095 cluster
//! Q2476): the main gradient builder (`getGradient` :1776 — a PUBLIC
//! method; the `forEach`/`map` lambda :1802 — Q2478 — closes by THIS port,
//! B079 mechanism: lambda-body tests belong to the covering method).
//! The pipeline composes ONLY DONE functions: `themed_colors` (identity),
//! `get_browser_bg`/`get_toolbar_modified_base` (the :1782 lambda body —
//! B082), `get_single_rgbcolor` (B092), `color_to_rgb` (B094),
//! `color_stop`/`mix_base`/`overlay_layers` (B083–B091 chain) and the
//! clamp pair `js_min`/`js_max` (B090, pub(crate) since B095 — the B091
//! single-source precedent).

use super::color_outputs::get_browser_bg;
use super::overlay_math::{
    js_max, js_min, mix_base, overlay_layers, K_BASE_GRADIENT_END, K_BASE_GRADIENT_START,
    K_GRADIENT_STOPS,
};
use super::paint_pipeline::{color_stop, js_number_to_string};
use super::theme_structure::{
    color_to_rgb, get_single_rgbcolor, GradientColor, GradientColorValue,
};
use super::theme_values::{get_toolbar_modified_base, themed_colors};

/// `kCustomGradientAngle` (`ZenGradientGenerator.mjs:27`) — the custom
/// gradient angle; the template `${kCustomGradientAngle}` prints `-30`
/// (probe G10 pin).
pub const K_CUSTOM_GRADIENT_ANGLE: f64 = -30.0;

/// The template-literal mirror of `${getSingleRGBColor(color, forToolbar)}`
/// (:1804) — JS `String(value)`: a string passes through verbatim; an
/// ARRAY comma-joins its `String()`-ed elements (probe G11 pin:
/// `[1,2,3]` → `"1,2,3"` — the custom branch can reach the array variant
/// because the ambient call site normally gives custom colours string `c`
/// (:2454 `c: isCustom ? color : ...`) but the minimal `GradientColor`
/// schema allows `Rgb` + `is_custom` — B094 C5 pinned that combination).
/// The G9 pin proves the SINGLE branch returns the raw value (array
/// included — NOT stringified there); only the :1804 template stringifies.
fn template_color_value(value: &GradientColorValue) -> String {
    match value {
        GradientColorValue::Css(s) => s.clone(),
        GradientColorValue::Rgb(rgb) => rgb
            .iter()
            .map(|v| js_number_to_string(*v))
            .collect::<Vec<String>>()
            .join(","),
    }
}

/// `getGradient` (`ZenGradientGenerator.mjs:1776`, Q2476) — the public
/// `getGradient(colors, forToolbar = false)`: the theme → CSS-gradient
/// builder. Probe pins (/tmp/opencode/b095_probe.js G1–G16 over the
/// b090–b092-verified primitive chain; Node v24 host-language
/// reimplementation; NOT original-code runs):
/// - STATE WRITES fire FIRST, before every branch (:1778-1779): the
///   `??`-defaults read `themedColors[0]` PRE-SORT (G15: FIRST/11, not
///   the sorted FIRST-entry); empty input still writes ""/50 (G1).
/// - EMPTY (:1781-1797): `forToolbar ? getToolbarModifiedBase() :
///   getBrowserBg()` — G2–G5 browser-bg variants (#e9e9e9/#131313/
///   rgba(0, 0, 0, 0.4)/rgba(255, 255, 255, 0.4) linux/transparent),
///   G6 toolbar routing.
/// - SINGLE (:1798-1800): `getSingleRGBColor(entry)` verbatim — G7
///   "rgb(90, 134, 178)" (= the b092 P3 pin), G8 custom string, G9
///   QUIRK: a custom ARRAY `c` returns the raw triple (NOT stringified).
/// - CUSTOM (:1801-1807): any `isCustom` → `linear-gradient(-30deg,
///   {stop} {position}%, ...)` with positions `(index/(len-1))*100`
///   (G10 0/100; G12 4-entry 0/33.33333333333333/66.66666666666666/
///   100); G11 QUIRK: the :1804 template `String()`-ifies an array stop
///   to its comma-joined form ("1,2,3 0%").
/// - BASE (:1808-1841): STABLE sort primary-first ((b.isPrimary?1:0)-
///   (a.isPrimary?1:0)); rgbs via `color_to_rgb`; 12 stops
///   (`kGradientStops`), position `i/11`, mix t clamped
///   `min(1, max(0, position/0.75))` — G16 t=1 saturation (stops 9/10/
///   11 equal rgb(2, 2, 227)); via = `rgbs[2]` — undefined at len==2 →
///   the JS mixBase default null ≡ `None` (`rgbs.get(2).copied()`);
///   base-layer template verbatim; overlay PREPENDS only when
///   `rgbs.len() > 2` (G13 len==2 → 1 layer; G14 len==3 → 65 = 64
///   strips + base LAST); `layers.join(", ")`. G13 pins the full len==2
///   string (12 stops) bit-exact.
///
/// SEAMS/STATE: the caller-owned instance state passes as `&mut` params
/// (the B092 `invalidate_gradient_cache` / B094 `open_theme_picker_for_
/// workspace` precedent): `use_algo` ← `this.useAlgo` (field :174,
/// default ""), `current_lightness` ← `this.#currentLightness` (field
/// :178, default 50 — the JS `?? 50`); the config fan-out (for_toolbar /
/// allow_transparency_on_sidebar / can_be_transparent / is_dark_mode /
/// platform / layer_intensity / underlay — the DONE conventions);
/// `color_to_rgba` ← `InspectorUtils.colorToRGBA` (the B093/B094 seam
/// shape — `color_to_rgb` wires it into the `to_rgb` closure of
/// `get_single_rgbcolor`, the B094-documented composition). The 11-arg
/// fan-out uses `#[allow(clippy::too_many_arguments)]` (the
/// `solve_overlay_stop` 8-arg precedent, zen/about/update_ops.rs:154).
/// RETURN: `GradientColorValue` — the B088 union DOUBLES as the
/// polymorphic return carrier: every string branch is `Css`, the G9
/// raw-array passthrough is `Rgb` (JS `getGradient` returns string|array
/// — the union mirrors exactly; a `String`-only return would LOSE the
/// array variant).
#[allow(clippy::too_many_arguments)]
pub fn get_gradient(
    colors: &[GradientColor],
    for_toolbar: bool,
    use_algo: &mut String,
    current_lightness: &mut f64,
    allow_transparency_on_sidebar: bool,
    can_be_transparent: bool,
    is_dark_mode: bool,
    platform: &str,
    layer_intensity: f64,
    underlay: [i32; 3],
    color_to_rgba: &dyn Fn(&str) -> Option<[f64; 3]>,
) -> GradientColorValue {
    // JS: const themedColors = this.themedColors(colors);
    let themed = themed_colors(colors);
    // JS: this.useAlgo = themedColors[0]?.algorithm ?? "";
    *use_algo = themed
        .first()
        .map(|c| c.algorithm.clone())
        .unwrap_or_default();
    // JS: this.#currentLightness = themedColors[0]?.lightness ?? 50;
    *current_lightness = themed.first().map(|c| c.lightness).unwrap_or(50.0);
    // The B094-documented wiring: color_to_rgb + the FFI seam fill the
    // `to_rgb` closure of get_single_rgbcolor (both call sites below).
    let to_rgb = |c: &GradientColor| color_to_rgb(c, color_to_rgba);
    // JS: if (themedColors.length === 0) {
    //       const getBrowserBg = () => { ... :1782-1796 ... };
    //       return forToolbar ? this.getToolbarModifiedBase() : getBrowserBg();
    //     }
    if themed.is_empty() {
        return if for_toolbar {
            GradientColorValue::Css(get_toolbar_modified_base(
                allow_transparency_on_sidebar,
                is_dark_mode,
            ))
        } else {
            GradientColorValue::Css(
                get_browser_bg(can_be_transparent, is_dark_mode, platform).to_string(),
            )
        };
    }
    // JS: } else if (themedColors.length === 1) {
    //       return this.#getSingleRGBColor(themedColors[0], forToolbar);
    //     }
    if themed.len() == 1 {
        return get_single_rgbcolor(
            themed[0],
            for_toolbar,
            &to_rgb,
            allow_transparency_on_sidebar,
            can_be_transparent,
            layer_intensity,
            underlay,
        );
    }
    // JS: if (themedColors.find(color => color.isCustom)) {
    if themed.iter().any(|c| c.is_custom) {
        // JS: const stops = themedColors.map((color, index) => {
        //       const position = (index / (themedColors.length - 1)) * 100;
        //       return `${this.#getSingleRGBColor(color, forToolbar)} ${position}%`;
        //     });
        let stops: Vec<String> = themed
            .iter()
            .enumerate()
            .map(|(index, color)| {
                let position = (index as f64 / (themed.len() as f64 - 1.0)) * 100.0;
                let value = get_single_rgbcolor(
                    color,
                    for_toolbar,
                    &to_rgb,
                    allow_transparency_on_sidebar,
                    can_be_transparent,
                    layer_intensity,
                    underlay,
                );
                format!(
                    "{} {}%",
                    template_color_value(&value),
                    js_number_to_string(position)
                )
            })
            .collect();
        // JS: return `linear-gradient(${kCustomGradientAngle}deg, ${stops.join(", ")})`;
        return GradientColorValue::Css(format!(
            "linear-gradient({}deg, {})",
            K_CUSTOM_GRADIENT_ANGLE,
            stops.join(", ")
        ));
    }
    // JS: const ordered = [...themedColors].sort((a, b) =>
    //       (b.isPrimary ? 1 : 0) - (a.isPrimary ? 1 : 0));
    // — the spread copies the reference vec; Rust sort_by is STABLE
    //   (JS Array.prototype.sort is stable, ES2019+).
    let mut ordered: Vec<&GradientColor> = themed.clone();
    ordered.sort_by(|a, b| {
        // JS: (b.isPrimary ? 1 : 0) - (a.isPrimary ? 1 : 0) — the numeric
        // comparator takes values exactly {-1, 0, 1} → Ordering maps
        // one-to-one (primary FIRST, stable).
        i32::from(b.is_primary).cmp(&i32::from(a.is_primary))
    });
    // JS: const rgbs = ordered.map(color => this.#colorToRGB(color));
    let rgbs: Vec<[f64; 3]> = ordered
        .iter()
        .map(|c| color_to_rgb(c, color_to_rgba))
        .collect();
    // JS: const baseStops = [];
    //     for (let i = 0; i < kGradientStops; i++) { ... }
    let mut base_stops: Vec<String> = Vec::with_capacity(K_GRADIENT_STOPS);
    for i in 0..K_GRADIENT_STOPS {
        // JS: const position = i / (kGradientStops - 1);
        let position = i as f64 / (K_GRADIENT_STOPS as f64 - 1.0);
        // JS: Math.min(1, Math.max(0, (position - kBaseGradientStart) /
        //       (kBaseGradientEnd - kBaseGradientStart)))
        let t = js_min(
            1.0,
            js_max(
                0.0,
                (position - K_BASE_GRADIENT_START) / (K_BASE_GRADIENT_END - K_BASE_GRADIENT_START),
            ),
        );
        // JS: const color = this.#colorStop(
        //       this.#mixBase(rgbs[0], rgbs[1], t, rgbs[2]), forToolbar);
        // — via = rgbs[2]: at len==2 it is `undefined` → the JS mixBase
        //   default `via = null` ≡ Rust `None` (rgbs.get(2).copied());
        //   alphaScale stays the JS default 1 (the B092 convention).
        let mixed = mix_base(rgbs[0], rgbs[1], t, rgbs.get(2).copied());
        let color = color_stop(
            mixed,
            for_toolbar,
            allow_transparency_on_sidebar,
            can_be_transparent,
            layer_intensity,
            1.0,
            underlay,
        );
        // JS: baseStops.push(`${color} calc(var(--zen-gradient-base-start)
        //       + ${position} * var(--zen-gradient-base-span))`);
        base_stops.push(format!(
            "{} calc(var(--zen-gradient-base-start) + {} * var(--zen-gradient-base-span))",
            color,
            js_number_to_string(position)
        ));
    }
    // JS: const layers = [`linear-gradient(var(--zen-gradient-base-angle),
    //       ${baseStops.join(", ")}) 0 0 / 100% 100% no-repeat`];
    let base_layer = format!(
        "linear-gradient(var(--zen-gradient-base-angle), {}) 0 0 / 100% 100% no-repeat",
        base_stops.join(", ")
    );
    // JS: if (rgbs.length > 2) {
    //       layers.unshift(...this.#overlayLayers(rgbs, forToolbar));
    //     }
    // — overlayLayers reads ONLY rgbs[0..2] (the B091 fixed-3 mirror is
    //   faithful for longer arrays); unshift PREPENDS the strips — the
    //   base layer stays LAST (G14 pin).
    let layers = if rgbs.len() > 2 {
        let mut with_overlay = overlay_layers(
            [rgbs[0], rgbs[1], rgbs[2]],
            for_toolbar,
            allow_transparency_on_sidebar,
            can_be_transparent,
            layer_intensity,
            underlay,
        );
        with_overlay.push(base_layer);
        with_overlay
    } else {
        vec![base_layer]
    };
    // JS: return layers.join(", ");
    GradientColorValue::Css(layers.join(", "))
}
