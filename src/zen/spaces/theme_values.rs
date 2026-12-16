// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust port; no original code copied.

//! Theme state and static-value family of `ZenGradientGenerator.mjs`
//! (B083 cluster Q2402, Q2403, Q2444, Q2446, Q2447, Q2455): the dark-mode
//! decision, the static colour-harmony table, the shallow theme-colour
//! copy, the toolbar base colour pair and the underlay constants. All six
//! originals are class getters/methods whose bodies touch NO DOM directly;
//! every DOM/pref dependency is an explicit parameter seam (documented
//! per function, GOAL.md §3.2). JS builtin semantics (`switch` strict
//! equality incl. `-0` matching `case 0`, template-literal Number→String)
//! pinned by local host-language probes (Node v24, NOT original-code runs).
//!
//! CANON-COLLISION RECIPE (B079 `store_path` precedent): `is_dark_mode`
//! already exists in `zen::boosts::editor_ops` (a DIFFERENT original,
//! `ZenBoostsEditor.mjs:66`, Q0441/Q1637). This port is therefore NOT
//! flat-re-exported through `spaces/mod.rs` (a flat re-export would make
//! the `zen/mod.rs` glob pair ambiguous, +1 warning vs the pinned 119
//! baseline); its canonical path is the module-qualified
//! `zen::spaces::theme_values::is_dark_mode`.

/// One colour-harmony entry of the static `colorHarmonies` table — the
/// original object literals `{ type, angles }` (`ZenGradientGenerator.mjs`
/// harmony rows). The `type` key is a Rust keyword-adjacent name; the field
/// is named `harmony_type` (data verbatim, name adapted).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColorHarmony {
    /// The harmony kind, verbatim from the original literals
    /// (`"complementary"` … `"floating"`).
    pub harmony_type: &'static str,
    /// Hue offsets in degrees (empty for `"floating"`).
    pub angles: &'static [i32],
}

/// `isDarkMode` (`ZenGradientGenerator.mjs:346`, Q2402): the dark-mode
/// decision. The original reads three class members — `this.isPrivateWindow`
/// (getter Q341, DOM/FFI — seam `is_private_window`), `this.windowSchemeType`
/// (XPCOM lazy pref `zen.view.window.scheme`, observed default `2`,
/// `ZenGradientGenerator.mjs:269`–`:274` — seam `window_scheme_type` as
/// `f64`: JS `switch` uses strict equality on numbers, so `-0` matches
/// `case 0` and `NaN`/strings/`null` match no case; the seam domain is the
/// pref's numeric values), and `this.#mediaQuery("(prefers-color-scheme:
/// dark)").matches` (private `matchMedia` wrapper Q2448 easy=no — seam
/// `prefers_dark_matches`). Guard first (private window → dark, regardless
/// of the rest), then `case 0` → dark, `case 1` → light, the EMPTY
/// `default:` arm FALLS THROUGH to the media-query line (probe-pinned:
/// `2`, `0.5`, `NaN`, `±Inf`, `"0"`, `null` all take the seam value).
pub fn is_dark_mode(
    is_private_window: bool,
    window_scheme_type: f64,
    prefers_dark_matches: bool,
) -> bool {
    if is_private_window {
        return true;
    }
    // JS `switch`: strict equality — `-0.0 == 0.0` holds (case 0 matches);
    // NaN matches neither case.
    if window_scheme_type == 0.0 {
        return true;
    }
    if window_scheme_type == 1.0 {
        return false;
    }
    // Empty `default:` arm falls through to the media-query line.
    prefers_dark_matches
}

/// `colorHarmonies` (`ZenGradientGenerator.mjs:360`, Q2403): the static
/// harmony table — six entries, data verbatim. The original getter builds
/// a FRESH array of fresh object literals on every call (probe: fresh per
/// call); the port returns a fresh `Vec` of value entries referencing the
/// static literals (same observable semantics: independent per call,
/// equal data).
pub fn color_harmonies() -> Vec<ColorHarmony> {
    vec![
        ColorHarmony {
            harmony_type: "complementary",
            angles: &[180],
        },
        ColorHarmony {
            harmony_type: "singleAnalogous",
            angles: &[310],
        },
        ColorHarmony {
            harmony_type: "splitComplementary",
            angles: &[150, 210],
        },
        ColorHarmony {
            harmony_type: "analogous",
            angles: &[50, 310],
        },
        ColorHarmony {
            harmony_type: "triadic",
            angles: &[120, 240],
        },
        ColorHarmony {
            harmony_type: "floating",
            angles: &[],
        },
    ]
}

/// `themedColors` (`ZenGradientGenerator.mjs:1463`, Q2444):
/// `return [...colors]` — a SHALLOW copy: a fresh array, elements SHARED
/// with the input (probe: `out[i] === src[i]`, input unchanged). The
/// elements are polymorphic at the observed call site (`getGradient`
/// `:1777`–`:1779` reads `.algorithm`/`.lightness` off them, while
/// `#getSingleRGBColor` treats them as RGB arrays) — the port stays
/// type-agnostic and mirrors the reference sharing with borrowed items.
pub fn themed_colors<T>(colors: &[T]) -> Vec<&T> {
    colors.iter().collect()
}

/// `getToolbarModifiedBaseRaw` (`ZenGradientGenerator.mjs:1478`, Q2446):
/// the toolbar base colour as `[r, g, b, opacity]` —
/// `[23, 23, 26, opacity]` in dark mode, `[240, 240, 244, opacity]`
/// otherwise; `opacity = 0.6` when `#allowTransparencyOnSidebar` (XPCOM
/// bool pref, `ZenGradientGenerator.mjs:180` — seam) else `1`. The
/// original reads `this.isDarkMode` (Q2402 — the cluster's own port fills
/// this seam at call sites). Elements are JS numbers; the port uses `f64`
/// so the template-literal consumer renders them exactly as JS Number→String.
pub fn get_toolbar_modified_base_raw(
    allow_transparency_on_sidebar: bool,
    is_dark_mode: bool,
) -> [f64; 4] {
    let opacity = if allow_transparency_on_sidebar {
        0.6
    } else {
        1.0
    };
    if is_dark_mode {
        [23.0, 23.0, 26.0, opacity]
    } else {
        [240.0, 240.0, 244.0, opacity]
    }
}

/// `getToolbarModifiedBase` (`ZenGradientGenerator.mjs:1483`, Q2447): the
/// CSS string `rgba(r, g, b, opacity)` built from
/// `getToolbarModifiedBaseRaw` via template literals. JS Number→String
/// renders integer-valued doubles WITHOUT a fraction (`1` → `"1"`, NOT
/// `"1.0"`; probe-pinned) — Rust `f64` `Display` matches that rendering
/// for the whole value set (`23`/`26`/`240`/`244`/`1`/`0.6`).
pub fn get_toolbar_modified_base(
    allow_transparency_on_sidebar: bool,
    is_dark_mode: bool,
) -> String {
    let base_color = get_toolbar_modified_base_raw(allow_transparency_on_sidebar, is_dark_mode);
    format!(
        "rgba({}, {}, {}, {})",
        base_color[0], base_color[1], base_color[2], base_color[3]
    )
}

/// The underlay constants (`ZenGradientGenerator.mjs:25`–`:26`,
/// `Object.freeze`d) — the dark/light backdrop values.
const K_DARK_UNDERLAY: [i32; 3] = [19, 19, 19];
const K_LIGHT_UNDERLAY: [i32; 3] = [255, 255, 255];

/// `underlay` (`ZenGradientGenerator.mjs:1545`, Q2455): the frozen
/// constant selected by `this.isDarkMode` (Q2402 seam — the cluster's own
/// port fills it at call sites). The original RETURNS the frozen constant
/// itself (same reference every call); the port returns the value — the
/// observable data is identical because the original array is
/// `Object.freeze`d (no mutation can ever alias).
pub fn underlay(is_dark_mode: bool) -> [i32; 3] {
    if is_dark_mode {
        K_DARK_UNDERLAY
    } else {
        K_LIGHT_UNDERLAY
    }
}
