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
//! `ZenBoostsEditor.mjs:66`, Q0449). This port is therefore NOT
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

/// `getColorHarmonyType` (`ZenGradientGenerator.mjs:1019-1063`,
/// Q2432 — size 45): the color-harmony picker — the INNER fn of
/// `calculateCompliments` (Q2431 s126 dom=yes — complex, LEFT to a
/// later batch; the inner-fn closure captured `useHarmony`/`action`
/// params + `this.colorHarmonies`). PURE logic (the static harmony
/// table + the captured params — the dom/ffi=no queue flags HOLD,
/// verified by body triage). DOMAIN (RECORDED — QUESTIONS B393):
/// (1) the table rides the DONE sibling DIRECT CALL `color_harmonies`
/// (Q2403 — the static getter; the JS captures `this.colorHarmonies`
/// at `:1012` — a fresh-equal table per call either way — the B360
/// direct-call precedent); (2) `dots_len: usize` — the MINIMAL
/// observable-reads carrier (the fn reads ONLY `dots.length !== 0` at
/// `:1026` — the dot objects carry DOM elements; UNREPRESENTABLE and
/// UNNEEDED); (3) `num_dots: i64` (the house i64 count domain — the
/// caller computes `dots.length ± 1`); (4) the return rides
/// `Option<ColorHarmony>` (the JS `null` leg + the `find` undefined
/// legs). QUIRKS (probe b393_probe.js 14/14 — Node host-language
/// reimplementation): (1) the gate-1 `useHarmony !== ""` STRICT gate
/// plus the selected-harmony if-chain (remove/add/update; an UNKNOWN
/// action FALLS THROUGH to gate 2 — probes P1-P7); (2) the CRASH LEG
/// (`:1049` `harmony.type` on the undefined find-result THROWS
/// TypeError — the A1 B386 fold precedent: the port answers `None`
/// for the no-match remove leg — probe P12); (3) the DEAD-LEG quirk
/// (the `analogous` + `numDots === 1` reassignment at `:1050-1052` is
/// UNREACHABLE with the static table — find-by-angle-count returns
/// the FIRST match: complementary for 1, splitComplementary for 2 —
/// `analogous` NEVER first — probes P10/P11; the MIRROR keeps the
/// fold); (4) the add/update arms are IDENTICAL (`:1058-1061` — two
/// same-body arms kept as in the original — probe P8/P9); (5) the
/// `-1` leg (`:1028` floating selected -> `angles.length - 1 = -1` ->
/// NO find match — probe P6; the i64 arithmetic avoids the usize
/// underflow); (6) the floating literal (`:1031`) is a FRESH object
/// (data-equal to the table entry — probe P5); (7) the comment/code
/// MISMATCH (`:1049` comment «2 dots left» vs the code `numDots === 1`
/// — RECORDED, NOT fixed). The `type` key maps to the `harmony_type`
/// field (the Q2403 keyword-adjacent-name adaptation — data verbatim).
#[must_use]
pub fn get_color_harmony_type(
    num_dots: i64,
    dots_len: usize,
    use_harmony: &str,
    action: &str,
) -> Option<ColorHarmony> {
    // JS :1012 — const colorHarmonies = this.colorHarmonies; — the
    //     DONE Q2403 port direct call (the static table).
    let harmonies = color_harmonies();
    // JS :1020 — if (useHarmony !== "") — the STRICT gate ("" = absent;
    //     the clippy comparison_to_empty house lesson — `is_empty()` is
    //     the identical domain: the ONLY empty string is "").
    if !use_harmony.is_empty() {
        // JS :1021-1024 — const selectedHarmony = colorHarmonies.find(
        //     harmony => harmony.type === useHarmony);
        let selected_harmony = harmonies.iter().find(|h| h.harmony_type == use_harmony);
        // JS :1026 — if (selectedHarmony) { — the inner if-chain; an
        //     UNKNOWN action falls through to gate 2 (the JS structure).
        if let Some(selected) = selected_harmony {
            // The MATCH GUARDS carry the JS nested-if structure (the
            // clippy collapsible_if house lesson — B391).
            match action {
                // JS :1027-1030 — if (action === "remove") { if
                //     (dots.length !== 0) { return
                //     colorHarmonies.find(harmony => harmony.angles.length
                //     === selectedHarmony.angles.length - 1); } } — the
                //     -1 leg (the i64 arithmetic avoids the usize
                //     underflow; NO match for -1).
                "remove" if dots_len != 0 => {
                    let target = selected.angles.len() as i64 - 1;
                    return harmonies
                        .iter()
                        .find(|h| h.angles.len() as i64 == target)
                        .copied();
                }
                // JS :1031 — return { type: "floating", angles: [] }; —
                //     the FRESH literal (data-equal to the table entry).
                "remove" => {
                    return Some(ColorHarmony {
                        harmony_type: "floating",
                        angles: &[],
                    });
                }
                // JS :1034-1039 — if (action === "add") { return
                //     colorHarmonies.find(harmony => harmony.angles.length
                //     === selectedHarmony.angles.length + 1); }
                "add" => {
                    let target = selected.angles.len() as i64 + 1;
                    return harmonies
                        .iter()
                        .find(|h| h.angles.len() as i64 == target)
                        .copied();
                }
                // JS :1040-1042 — if (action === "update") { return
                //     selectedHarmony; }
                "update" => return Some(*selected),
                // The unknown action — the inner ifs all fail; the
                //     fall-through to gate 2.
                _ => {}
            }
        }
    }
    // JS :1047-1057 — if (action === "remove") { let harmony =
    //     colorHarmonies.find(h => h.angles.length === numDots); ...
    //     return harmony; } — gate 2.
    if action == "remove" {
        let mut harmony = harmonies
            .iter()
            .find(|h| h.angles.len() as i64 == num_dots)
            .copied();
        // JS :1050-1052 — if (harmony.type === "analogous" && numDots
        //     === 1) { harmony = colorHarmonies.find(h => h.type ===
        //     "singleAnalogous"); } — the CRASH LEG (harmony.type on
        //     the undefined find-result THROWS — the A1 B386 fold:
        //     None stays None) + the DEAD-LEG quirk (find-first-match
        //     never returns analogous with the static table) + the
        //     comment/code MISMATCH («2 dots left» vs numDots === 1 —
        //     RECORDED). The MIRROR keeps the fold.
        harmony = harmony.and_then(|h| {
            if h.harmony_type == "analogous" && num_dots == 1 {
                harmonies
                    .iter()
                    .find(|x| x.harmony_type == "singleAnalogous")
                    .copied()
            } else {
                Some(h)
            }
        });
        return harmony;
    }
    // JS :1058-1060 — if (action === "add") { return colorHarmonies.
    //     find(h => h.angles.length + 1 === numDots); }
    if action == "add" {
        return harmonies
            .iter()
            .find(|h| h.angles.len() as i64 + 1 == num_dots)
            .copied();
    }
    // JS :1061 — if (action === "update") { return colorHarmonies.
    //     find(h => h.angles.length + 1 === numDots); } — the
    //     IDENTICAL arm (the same find as add — kept as in the
    //     original).
    if action == "update" {
        return harmonies
            .iter()
            .find(|h| h.angles.len() as i64 + 1 == num_dots)
            .copied();
    }
    // JS :1062 — return null;
    None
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
