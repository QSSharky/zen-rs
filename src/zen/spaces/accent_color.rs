// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust port; no original code copied.

//! Native-accent-colour family of `ZenGradientGenerator.mjs` (B093
//! cluster Q2498): the system accent resolver (`resolveSystemAccentColor`
//! :2332); B097 adds `getNativeAccentColor` (Q2499 :2340 — the
//! `#nativeAccentColorCache` + `Services.prefs.getStringPref` layer that
//! CONSUMES this resolver).

use super::color_compositing::blend_colors;
use super::color_outputs::hex_to_rgb;
use super::theme_values::get_toolbar_modified_base_raw;

/// `resolveSystemAccentColor` (`ZenGradientGenerator.mjs:2332`, Q2498) —
/// the private `#resolveSystemAccentColor()`:
/// `const rgba = InspectorUtils.colorToRGBA("AccentColor", document);
/// if (!rgba) { return [0, 0, 0]; } return [rgba.r, rgba.g, rgba.b];`.
/// Probe pins (/tmp/opencode/b093_probe.js R1–R4): Some → the triple
/// passthrough ([10,20,30] — the seam receives the colour NAME
/// "AccentColor" verbatim); falsy (null/undefined — R2/R3) → [0,0,0]; a
/// TRUTHY zero-channel object {r:0,g:0,b:0} (R4) → [0,0,0] via the
/// object path (output-indistinguishable from the fallback — documented,
/// NOT a second branch). SEAM: `color_to_rgba` ←
/// `InspectorUtils.colorToRGBA` (the FFI — queue row dom=yes): takes the
/// colour NAME (the JS first argument, "AccentColor" verbatim) and
/// returns `Option<[f64; 3]>` — None ≡ the JS falsy null/undefined (the
/// `!rgba` check lives AT the seam boundary); the `document` argument is
/// ambient caller-side state (B082 getBrowserBg precedent). Channel type
/// [f64; 3] — the B092 `to_rgb` seam convention (the Q2462 colorToRGB
/// family). NO CLAMP (passthrough — any channel values round-trip
/// verbatim; the negative-channel pin lives in the tests).
pub fn resolve_system_accent_color(color_to_rgba: &dyn Fn(&str) -> Option<[f64; 3]>) -> [f64; 3] {
    // JS: const rgba = InspectorUtils.colorToRGBA("AccentColor", document);
    //     if (!rgba) { return [0, 0, 0]; }
    //     return [rgba.r, rgba.g, rgba.b];
    // The `!rgba` falsy check lives AT the seam boundary (None ≡
    // falsy null/undefined), so the mirror collapses to `unwrap_or`
    // (clippy manual_unwrap_or fix; the JS if/else shape is documented
    // above — `unwrap_or` is NOT the forbidden `unwrap`: total, no
    // panic path).
    color_to_rgba("AccentColor").unwrap_or([0.0, 0.0, 0.0])
}

/// `getNativeAccentColor` (`ZenGradientGenerator.mjs:2340`, Q2499) —
/// the public accent accessor: the `#nativeAccentColorCache` layer
/// (field :194, `null` start — the B089 `invalidate` clears it) over the
/// `Services.prefs.getStringPref("zen.theme.accent-color")` branch: the
/// `"AccentColor"` sentinel blends the system accent
/// (`resolve_system_accent_color` — B093, the seam receives the NAME
/// verbatim) with `getToolbarModifiedBaseRaw().slice(0, 3)` (B083 — the
/// opacity element is sliced OFF) at p=80 (dark) / 50 (light); ANY
/// other pref value is a hex string → `hex_to_rgb` (B087). The cached
/// triple then takes the dark path `blend_colors(rgb, [0,0,0], 40)`
/// (B084 — p is the weight of rgb1) or the light `[...rgb]` fresh-copy
/// spread. Probe pins (/tmp/opencode/b097_probe.js E1–E5/W1/N1 over the
/// b083/b084/b087/b093-verified chain; Node v24 host-language
/// reimplementation; NOT original-code runs):
/// - E1/E1d/E4: a cache HIT skips ALL computation (0 seam calls); E4
///   QUIRK-GUARD: `[0,0,0]` is a JS ARRAY → TRUTHY → the hit path (the
///   `!rgb` falsy check catches ONLY null — a zero-filter would
///   diverge); the light hit returns a FRESH equal array (the spread
///   copy — `[f64; 3]` Copy value semantics mirror it).
/// - E2/E2d: the AccentColor branch — resolve seam (NAME "AccentColor"
///   verbatim) + base-raw slice(0,3) + blend p=80/50; the cache is
///   WRITTEN with the PRE-dark triple (E2d cache=[165,85,45], output
///   [66,34,18] = the dark blend p=40 of the CACHED value).
/// - E2a: `allow_transparency_on_sidebar` does NOT touch the accent —
///   the opacity element is sliced OFF before the blend (rgb-equal).
/// - E3/W1: the hex branch — `hex_to_rgb` verbatim (hex=1, resolve=0);
///   the SECOND call hits the cache (W1 freshButEqual).
/// - E5: the resolve falsy seam (None ≡ the B093 R2/R3 pins) → [0,0,0]
///   inside the AccentColor blend.
///
/// SEAMS: `native_accent_color_cache` ← the caller-owned
/// `#nativeAccentColorCache` field (`&mut Option<[f64; 3]>` — the B089
/// invalidate convention; null ≡ None); `is_dark_mode` /
/// `allow_transparency_on_sidebar` ← the resolved class getters (the
/// B083/B085 caller-side convention); `accent_color_pref` ←
/// `Services.prefs.getStringPref("zen.theme.accent-color")` — the
/// RESOLVED value (the B085/B083 pref convention; the pref-NAME
/// literal AND the `addObserver` :2317 wiring live caller-side — the
/// B089 invalidate doc); `color_to_rgba` ← `InspectorUtils.colorToRGBA` (the
/// B093 seam shape — wired into `resolve_system_accent_color`).
pub fn get_native_accent_color(
    native_accent_color_cache: &mut Option<[f64; 3]>,
    is_dark_mode: bool,
    allow_transparency_on_sidebar: bool,
    accent_color_pref: &str,
    color_to_rgba: &dyn Fn(&str) -> Option<[f64; 3]>,
) -> [f64; 3] {
    // JS: let rgb = this.#nativeAccentColorCache;
    //     if (!rgb) { ... }
    let rgb = match *native_accent_color_cache {
        Some(cached) => cached,
        None => {
            // JS: const accentColor = Services.prefs.getStringPref(
            //       "zen.theme.accent-color");
            //     if (accentColor === "AccentColor") {
            let computed = if accent_color_pref == "AccentColor" {
                // JS: rgb = this.blendColors(
                //       this.#resolveSystemAccentColor(),
                //       this.getToolbarModifiedBaseRaw().slice(0, 3),
                //       this.isDarkMode ? 80 : 50);
                let base_raw =
                    get_toolbar_modified_base_raw(allow_transparency_on_sidebar, is_dark_mode);
                blend_colors(
                    resolve_system_accent_color(color_to_rgba),
                    [base_raw[0], base_raw[1], base_raw[2]],
                    if is_dark_mode { 80.0 } else { 50.0 },
                )
            } else {
                // JS: rgb = this.hexToRgb(accentColor);
                hex_to_rgb(accent_color_pref)
            };
            // JS: this.#nativeAccentColorCache = rgb;
            *native_accent_color_cache = Some(computed);
            computed
        }
    };
    // JS: if (this.isDarkMode) {
    //       return this.blendColors(rgb, [0, 0, 0], 40);
    //     }
    if is_dark_mode {
        return blend_colors(rgb, [0.0, 0.0, 0.0], 40.0);
    }
    // JS: return [...rgb]; — the spread copy (a FRESH array per call;
    // `[f64; 3]` Copy value semantics mirror the observable).
    rgb
}
