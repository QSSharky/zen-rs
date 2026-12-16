// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust port; no original code copied.

//! Theme-structure family of `ZenGradientGenerator.mjs` (B088 cluster
//! Q2480, Q2495, Q2502, Q2489): the workspace-theme spec (`getTheme` :1867
//! — a STATIC method), its primary-colour fixup (`fixTheme` :2302), the
//! primary/middle colour accessor (`getPrimaryColor` :2384) and the
//! dominant-colour resolver (`getMostDominantColor` :1981). B092 adds the
//! queued `getSingleRGBColor` (Q2471 :1741) — the consumer the minimal
//! `GradientColor` schema was reserved for (see below); B094 adds
//! `colorToRGB` (Q2462 :1621 — the seam resolver `getSingleRGBColor`
//! documents). All six are pure over the gradient-colour entry schema.
//! SEAM DESIGN (QUESTIONS.md B088 entry): the entry objects are a
//! 7-field schema at the call site (:2453-2462 — `c`, `isCustom`,
//! `algorithm`, `isPrimary`, `lightness`, `position`, `type`); this batch
//! pins the MINIMAL `GradientColor` { c, is_primary, is_custom } covering
//! what these four functions and the queued `getSingleRGBColor` (Q2471)
//! consume — B095 GREW the schema with `algorithm`/`lightness` (the
//! `getGradient` Q2476 :1778-1779 consumers; `position`/`type` still join
//! when their consumer functions are ported). `getTheme` stays GENERIC over the
//! entry type (`Theme<T>`). JS semantics (`filter` falsy removal, `find`
//! first-truthy, `typeof` string check, default parameters, `Math.floor`
//! middle index) pinned by local host-language probes (Node v24, NOT
//! original-code runs).

use super::paint_pipeline::color_stop;

/// `kDefaultTexture` (`ZenGradientGenerator.mjs:29`) — the `textureType`
/// default of `getTheme`.
pub const K_DEFAULT_TEXTURE: &str = "grain";

/// The `c` field union of a gradient-colour entry: a CSS colour STRING
/// (custom colours — the call site :2454 `c: isCustom ? color : ...` keeps
/// the raw property string) or an RGB TRIPLE (standard colours —
/// `color.match(/\d+/g).map(Number)` at :2454). The `typeof color.c
/// !== "string"` check of `colorToRGB` (:1621, Q2462 — DONE as
/// `color_to_rgb`, B094) is the discriminator: non-string → used as the
/// triple directly.
#[derive(Debug, Clone, PartialEq)]
pub enum GradientColorValue {
    Css(String),
    Rgb([f64; 3]),
}

/// A gradient-colour entry — MINIMAL seam scope (see the module doc):
/// `c` (the colour value), `is_primary` (the `find` predicate of
/// `fixTheme`/`getPrimaryColor`; JS `undefined`/missing ≡ `false` — probe:
/// missing fields are falsy, truthy non-boolean `1` counts as found),
/// `is_custom` (the `getSingleRGBColor` Q2471 discriminator), plus
/// `algorithm`/`lightness` (SCHEMA GROWTH in B095: the `getGradient`
/// Q2476 :1778-1779 state writes read `themedColors[0]?.algorithm ?? ""`
/// and `?.lightness ?? 50` — the fields join the flat entry schema; the
/// JS call site :2453-2462 always provides both, so the Rust fields are
/// non-optional and the `??` defaults fire ONLY on the empty-array case
/// — the ambient-contract pattern of B094 P8).
#[derive(Debug, Clone, PartialEq)]
pub struct GradientColor {
    pub c: GradientColorValue,
    pub is_primary: bool,
    pub is_custom: bool,
    pub algorithm: String,
    pub lightness: f64,
}

/// The workspace-theme spec returned by `getTheme` (:1867): JS
/// `{ type, gradientColors, opacity, texture, textureType }` (probe key
/// order: type, gradientColors, opacity, texture, textureType). GENERIC
/// over the entry type `T` — the call site (:2438-2464) builds entries
/// with the full 7-field schema, so the struct must not constrain `T`.
/// Field seams: `kind` ← JS `type` (`type` is a Rust keyword; the value
/// is always the literal "gradient" from `get_theme`); `texture` is `f64`
/// (JS number — fractional values occur: `(rotation * 180) / Math.PI + 90`
/// at :615, `Math.round(x * 16) / 16` at :623); `texture_type` is
/// `&'static str` (every value in the original is a literal: "grain" via
/// `kDefaultTexture` :29/:177/:628).
#[derive(Debug, Clone, PartialEq)]
pub struct Theme<T> {
    pub kind: &'static str,
    pub gradient_colors: Vec<T>,
    pub opacity: f64,
    pub texture: f64,
    pub texture_type: &'static str,
}

/// `getTheme` (`ZenGradientGenerator.mjs:1867`, Q2480) — a STATIC method:
/// `{ type: "gradient", gradientColors: colors ? colors.filter(color =>
/// color) : [], opacity, texture, textureType }`. JS default parameters
/// (probe: `getTheme()` → opacity 0.5, texture 0, textureType "grain";
/// the defaults apply ONLY for `undefined`) — Rust callers pass the
/// arguments explicitly (`K_DEFAULT_TEXTURE` exported; opacity/texture
/// defaults 0.5/0.0 documented here). SEAMS: `colors` is a by-value
/// `Vec<Option<T>>` — `None` ≡ JS `undefined`/`null` entries, removed by
/// the truthiness filter (probe: `[c, undefined, c]` and `[c, null, c]`
/// both → `[c, c]`); JS `null` vs `undefined` as the ARRAY itself
/// collapses (probe: `getTheme(null)` ≡ `getTheme()` — both render an
/// empty `gradientColors`), so the caller passes an empty vec. DIVERGENCE
/// recorded (probe): the JS filter also drops falsy SCALARS (`0`, `""`) —
/// out of domain (entries are objects; the call site pre-filters nulls at
/// :2464 `.filter(color => Boolean(color))`); `Some(0)`-style entries do
/// not exist. The filter is `flatten()` over the Options.
pub fn get_theme<T>(
    colors: Vec<Option<T>>,
    opacity: f64,
    texture: f64,
    texture_type: &'static str,
) -> Theme<T> {
    Theme {
        kind: "gradient",
        gradient_colors: colors.into_iter().flatten().collect(),
        opacity,
        texture,
        texture_type,
    }
}

/// `fixTheme` (`ZenGradientGenerator.mjs:2302`, Q2495): if NO entry has a
/// truthy `isPrimary` AND the array is non-empty, set `gradientColors[0]
/// .isPrimary = true`; returns the same (mutated) theme object (probe:
/// `fixTheme(t) === t`). SEAMS: `&mut Theme<GradientColor>` in/out mirrors
/// the in-place mutation + `return theme`; CONCRETE type (JS duck-typing
/// on `gradientColors[].isPrimary` — a generic `T` cannot express the
/// field). PROBE PINS (mirrored): no primary → `[true, false]`; existing
/// primary ANYWHERE (even later: `[C(a), C(b, true), C(c, true)]` →
/// `[false, true, true]` — `find` hits, `[0]` UNTOUCHED); empty array →
/// no crash, unchanged (the `length` truthiness guard — the Rust
/// `!is_empty()` prevents the `[0]` index); missing/false `is_primary` →
/// falsy → `[0]` set. The guard order mirrors JS `!find(...) && length`
/// (short-circuit: empty arrays never reach `[0]`).
pub fn fix_theme(theme: &mut Theme<GradientColor>) -> &mut Theme<GradientColor> {
    if !theme.gradient_colors.iter().any(|color| color.is_primary)
        && !theme.gradient_colors.is_empty()
    {
        theme.gradient_colors[0].is_primary = true;
    }
    theme
}

/// `getPrimaryColor` (`ZenGradientGenerator.mjs:2384`, Q2502): the first
/// entry with truthy `isPrimary` → its `.c`; empty array → `undefined`;
/// otherwise the MIDDLE entry `colors[Math.floor(colors.length / 2)]` →
/// its `.c` (probe middle indices: len 1→0, 2→1, 3→1, 4→2, 5→2 — integer
/// division = floor for integer lengths; primary WINS over middle:
/// `[C(a, true), C(b), C(c)]` → "a"). SEAMS: the return BORROWS
/// (`Option<&GradientColorValue>` — `None` ≡ JS `undefined`; no clone, the
/// reference points into the input slice); `is_primary` truthiness: JS
/// `undefined`/missing ≡ `false`, truthy non-boolean counts (probe:
/// `isPrimary: 1` found — boolean seam assumes boolean-like values).
pub fn get_primary_color(colors: &[GradientColor]) -> Option<&GradientColorValue> {
    if let Some(primary) = colors.iter().find(|color| color.is_primary) {
        return Some(&primary.c);
    }
    if colors.is_empty() {
        return None;
    }
    // Get the middle color — Math.floor(len / 2) with integer len.
    let middle = colors.len() / 2;
    Some(&colors[middle].c)
}

/// `getMostDominantColor` (`ZenGradientGenerator.mjs:1981`, Q2489): the
/// primary colour; when it is a STRING (custom colour) the NATIVE accent
/// colour is returned instead (probe: string primary/middle → native stub;
/// array primary/middle → the array unchanged; empty → `undefined`
/// passthrough — `typeof undefined !== "string"`). SEAMS:
/// `getNativeAccentColor` (Q2499 — DONE as `get_native_accent_color` in
/// accent_color.rs, B097) is a resolver
/// `&dyn Fn() -> [f64; 3]`: BOTH original paths return RGB triples (dark:
/// `blendColors(rgb, [0,0,0], 40)` at :2359; light: `[...rgb]` at :2361),
/// so the resolver never yields a string; the result `Option<[f64; 3]>`
/// (`None` ≡ `undefined`) NEVER carries `Css` — a string `.c` is always
/// replaced by the native triple. The caller wires
/// `get_native_accent_color` (DONE B097) into the resolver.
pub fn get_most_dominant_color(
    all_colors: &[GradientColor],
    native_accent: &dyn Fn() -> [f64; 3],
) -> Option<[f64; 3]> {
    match get_primary_color(all_colors) {
        None => None,
        Some(GradientColorValue::Css(_)) => Some(native_accent()),
        Some(GradientColorValue::Rgb(rgb)) => Some(*rgb),
    }
}

/// `getSingleRGBColor` (`ZenGradientGenerator.mjs:1741`, Q2471) — the
/// private `#getSingleRGBColor(color, forToolbar = false)`: custom
/// colours are painted EXACTLY as picked (probe P1/P2: `color.c`
/// passthrough — both the Css string and the Rgb triple), otherwise
/// `colorStop(colorToRGB(color), forToolbar)` with the `alphaScale = 1`
/// default (probe P3–P7). SEAMS: `to_rgb` ← `#colorToRGB` (:1621, Q2462 —
/// DONE as `color_to_rgb` in B094 — THIS module; the caller wires
/// `color_to_rgb` + the `InspectorUtils.colorToRGBA` FFI seam into the
/// `to_rgb` closure); the color_stop fan-out (for_toolbar /
/// allow_transparency_on_sidebar / can_be_transparent / layer_intensity /
/// underlay — the DONE convention); `alpha_scale = 1.0` INLINE (the JS
/// default argument — the non-translucent branch prints `rgb(...)` only
/// at exactly 1, probe P3 vs the P5 translucent `rgba(...)`). NO-CLAMP
/// quirk (probe P6/P7): out-of-range triples pass through
/// composite+round verbatim (`rgb(266, 2, 2)`, `rgb(-42, 2, 2)`). The
/// return reuses `GradientColorValue` (the B088 union): the passthrough
/// mirrors `color.c` as-is, the computed variant is always `Css`.
/// NAME: the Rust fn is `get_single_rgbcolor` — the AUDIT canonical form
/// (`canonical_name`, tools/mod.rs:184 — no acronym rule: the RGB run
/// stays glued; the `get_svgurl` precedent), NOT the human-split
/// `get_single_rgb_color`.
pub fn get_single_rgbcolor(
    color: &GradientColor,
    for_toolbar: bool,
    to_rgb: &dyn Fn(&GradientColor) -> [f64; 3],
    allow_transparency_on_sidebar: bool,
    can_be_transparent: bool,
    layer_intensity: f64,
    underlay: [i32; 3],
) -> GradientColorValue {
    // JS: if (color.isCustom) { return color.c; }
    if color.is_custom {
        return color.c.clone();
    }
    // JS: return this.#colorStop(this.#colorToRGB(color), forToolbar);
    // — alphaScale default 1 (the DONE color_stop convention).
    GradientColorValue::Css(color_stop(
        to_rgb(color),
        for_toolbar,
        allow_transparency_on_sidebar,
        can_be_transparent,
        layer_intensity,
        1.0,
        underlay,
    ))
}

/// `colorToRGB` (`ZenGradientGenerator.mjs:1621`, Q2462) — the private
/// `#colorToRGB(color)`: `if (typeof color.c !== "string") { return
/// color.c; }` — the RAW triple passthrough (the `GradientColorValue::Rgb`
/// variant IS the non-string branch; probe C1: the seam is NEVER called
/// for triples); else `InspectorUtils.colorToRGBA(color.c, document)` →
/// `rgba ? [rgba.r, rgba.g, rgba.b] : [0, 0, 0]` (probe C2: the seam hit
/// passes the c STRING verbatim — C4; C3: falsy → the [0,0,0] fallback).
/// QUIRK (probe C5, documented NOT fixed): `isCustom` is IRRELEVANT here
/// — the `typeof c` check is the ONLY branch (a custom Css colour still
/// goes through the FFI seam; contrast `get_single_rgbcolor`'s isCustom
/// passthrough which fires BEFORE colorToRGB is ever reached).
/// SEAMS: `color_to_rgba` ← `InspectorUtils.colorToRGBA` (the FFI — the
/// B093 `resolve_system_accent_color` seam shape: takes the colour string
/// verbatim, `Option<[f64; 3]>` — None ≡ the JS falsy null/undefined, the
/// `rgba ?` check lives AT the seam boundary; the `document` argument is
/// ambient caller-side state — the B082 precedent). This function FILLS
/// the `to_rgb` seam documented on `get_single_rgbcolor` (Q2471): the
/// caller wires `&|color| color_to_rgb(color, &ffi_seam)` into it.
/// CHANNELS: [f64; 3] passthrough, NO clamp (the B092 family convention —
/// out-of-range values round-trip verbatim; probe C6: a truthy zero
/// result takes the object path → [0,0,0], output-indistinguishable from
/// the fallback — NOT a second branch).
pub fn color_to_rgb(
    color: &GradientColor,
    color_to_rgba: &dyn Fn(&str) -> Option<[f64; 3]>,
) -> [f64; 3] {
    // JS: if (typeof color.c !== "string") { return color.c; }
    match &color.c {
        // The non-string branch — the raw triple, verbatim.
        GradientColorValue::Rgb(rgb) => *rgb,
        // JS: const rgba = InspectorUtils.colorToRGBA(color.c, document);
        //     return rgba ? [rgba.r, rgba.g, rgba.b] : [0, 0, 0];
        GradientColorValue::Css(s) => color_to_rgba(s).unwrap_or([0.0, 0.0, 0.0]),
    }
}
