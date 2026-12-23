// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The MIGRATION-UTILS family wirings — INTEGRATION-158 slice 1 (the
//! ZenMigrationUtils.sys.mjs arc-readers cluster — the EIGHT DONE
//! ports: arcProfileId Q1960 + arcSpaceTitle Q1961 + arcSpaceIcon
//! Q1962 + arcColor Q1963 + arcSpaceTheme Q1964 + colorBrightness
//! Q1966 + spaceThemeFromArc Q1967 + clamp Q1968 — the pure
//! data-mapping cluster of the Arc migration module; the JS original
//! :112-117 / :119-124 / :126-137 / :144-158 / :168-219 / :221-223 /
//! :230-255 / :231). The prefix «migration_utils» rides the
//! Zen-STIPPED snake (the pinned_tab_manager / session_manager /
//! window_sync precedent — NO collision: the folders.rs family is
//! the ZenFolders plural, a different module).
//!
//! The ZERO-LEG convention: the WHOLE cluster is PURE (no DOM, no
//! FFI, no host state — every input is plain data on an injected
//! carrier); the traces ride «legs»: [] everywhere.
//!
//! The carrier notes (the trace inputs ride the JS-observable shapes):
//! arcProfileId — the JS 3-level marker shape
//! «marker?.custom?._0?.directoryBasename» (the doc :104-117 — Arc
//! writes { default: {} } for the main profile and
//! { custom: { _0: { directoryBasename } } } for the others); the
//! Rust carrier COLLAPSES the _0 slot (the observationally-identical
//! position — the ArcProfileMarker doc); the wire maps the JS shape
//! into the carrier. arcSpaceTheme — the DYNAMIC theme tree rides
//! serde_json::Value (the B390 pair decision — the visit fallback
//! walks arbitrary nesting). spaceThemeFromArc — the
//! «min_space_opacity» constant is HOST-EXTRACTED (kMinSpaceOpacity
//! :43 — AppConstants.platform === «macosx» ? 0.3 : 0.25 — the FFI
//! platform leg; the traces ride 0.25 / 0.3 per the platform).
//!
//! The clamp port (Q1968) — the INLINE arrow function inside
//! spaceThemeFromArc (JS :231 — «(value, min, max) => Math.min(max,
//! Math.max(min, value))»); the port cell observes the clamp legs
//! through space_theme_from_arc (the overflow direction rides the
//! bin's P15 — intensity 2.0 -> 0.8, noise 5 -> 0.9375; the
//! UNDERFLOW cells are HAND-DERIVED from the VERBATIM formula —
//! intensity -1 -> 0.25, noise -3 -> 0 — the bins cover the overflow
//! direction only).
//!
//! The NON-REPRESENTABLE cases (the pin tables ride them; the traces
//! do NOT): the NaN channels + the ±Inf clamps of arcColor (the
//! JSON number domain is finite), the usize::MAX index of
//! arcSpaceTitle (2^64 overflows the JSON integer), the lone-
//! surrogate code points of arcSpaceIcon (the Rust String cannot
//! hold them — the RECORDED representation limit). The color-
//! brightness NaN divergence (the Rust f64::max ignores NaN -> 0;
//! the JS Math.max propagates -> NaN) is RECORDED in the port doc +
//! the bin's security test.
//!
//! The result encodings mirror the RUST result structs (the b157
//! event_result_json / edit_result_json precedent): ArcThemeResult
//! {colors, intensity, noise, overlay} (the keys identical in JS and
//! Rust); ArcSpaceTheme {kind, gradient_colors, opacity, texture,
//! texture_type} (the JS type/gradientColors/textureType ride
//! kind/gradient_colors/texture_type — the Rust keyword); the entry
//! {c, is_custom, algorithm, is_primary, lightness, kind}. The u8
//! brightness rides the INT; the [f64;3] channels + the f64 fields
//! ride the FLOAT (255.0 not 255).
//!
//! The double-pin (the generator b158_gen_traces.py): the python
//! replica of the JS semantics against the INDEPENDENT witness-bin
//! tables (tests/zen_migration_arc_* + color_brightness +
//! space_theme_from_arc — 1132 checks: the 8 port pins + the
//! brightness domain grid 256x4 = 1024 against the bin's exact-
//! rational oracle (40v + 51) / 102); the emitted cells cross-check
//! the replica against the bin-sourced expected.

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::migration::{
    arc_color, arc_profile_id, arc_space_icon, arc_space_theme, arc_space_title, color_brightness,
    space_theme_from_arc, ArcColor, ArcCustomInfo, ArcCustomProfile, ArcIconType, ArcProfileMarker,
    ArcSpace, ArcSpaceIconSource, ArcSpaceTheme, ArcThemeResult,
};
use serde_json::{json, Value};

// ================================================================
// the fact-read helpers (the call-riding fact convention — the
// facts:{} stays EMPTY; EVERY fact rides the call free-JSON; the
// helper NAMES ride the existing wirings modules — the cp counter
// takes the unique names per file; f_u64 / f_f64 are the template
// duplicates — the pinned_tab_manager / selector_ops precedents)
// ================================================================

fn f_u64(call: &Value, key: &str) -> u64 {
    call[key]
        .as_u64()
        .unwrap_or_else(|| panic!("the trace carries the u64 fact {key}"))
}

fn f_f64(call: &Value, key: &str) -> f64 {
    call[key]
        .as_f64()
        .unwrap_or_else(|| panic!("the trace carries the f64 fact {key}"))
}

/// The ArcProfileMarker read (the JS 3-level shape — the
/// custom._0.directoryBasename chain; the carrier collapses the _0
/// slot: a missing/null/non-object _0 rides custom None — the
/// observationally-identical position; the non-string basename
/// rides the None leg — the typeof guard pinned by the carrier).
fn f_marker(call: &Value) -> ArcProfileMarker {
    let custom = call["marker"]
        .get("custom")
        .and_then(|custom| custom.get("_0"))
        .filter(|slot| slot.is_object())
        .map(|slot| ArcCustomProfile {
            directory_basename: slot
                .get("directoryBasename")
                .and_then(Value::as_str)
                .map(str::to_string),
        });
    ArcProfileMarker { custom }
}

/// The ArcSpace read for the title port (the title Option<String> —
/// null/absent/non-string ride None — the typeof guard pinned by
/// the carrier; the id is the required string).
fn f_title_space(call: &Value) -> ArcSpace {
    let space = &call["space"];
    ArcSpace {
        title: space
            .get("title")
            .and_then(Value::as_str)
            .map(str::to_string),
        id: space["id"]
            .as_str()
            .expect("the trace carries the id string")
            .to_string(),
    }
}

/// The ArcSpaceIconSource read (the customInfo?.iconType chain —
/// the missing links ride None; the emoji_v2 Option<String> + the
/// emoji Option<i64> — the Number.isInteger guard pinned by the
/// carrier: a fractional emoji rides None).
fn f_icon_source(call: &Value) -> ArcSpaceIconSource {
    let custom_info = call["space"]
        .get("customInfo")
        .filter(|v| v.is_object())
        .map(|custom_info| ArcCustomInfo {
            icon_type: custom_info
                .get("iconType")
                .filter(|v| v.is_object())
                .map(|icon_type| ArcIconType {
                    emoji_v2: icon_type
                        .get("emoji_v2")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                    emoji: icon_type.get("emoji").and_then(Value::as_i64),
                }),
        });
    ArcSpaceIconSource { custom_info }
}

/// The ArcColor carrier read (null OR absent -> None — the
/// !color guard mirror; the channels Option<f64> — the typeof guard
/// pinned by the carrier: a non-number channel rides None; the
/// alpha Option<f64> — the absent alpha skips the <= 0 check).
fn f_color_carrier(call: &Value) -> Option<ArcColor> {
    let color = call["color"].as_object()?;
    Some(ArcColor {
        red: color.get("red").and_then(Value::as_f64),
        green: color.get("green").and_then(Value::as_f64),
        blue: color.get("blue").and_then(Value::as_f64),
        alpha: color.get("alpha").and_then(Value::as_f64),
    })
}

/// The [f64;3] triple read from a bare value (the colors-array
/// element mirror; the f_rgb key-read delegates).
fn f_rgb_from_value(value: &Value) -> [f64; 3] {
    let arr = value
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the color triple"));
    [
        arr[0]
            .as_f64()
            .unwrap_or_else(|| panic!("the trace carries the triple channel 0")),
        arr[1]
            .as_f64()
            .unwrap_or_else(|| panic!("the trace carries the triple channel 1")),
        arr[2]
            .as_f64()
            .unwrap_or_else(|| panic!("the trace carries the triple channel 2")),
    ]
}

/// The [f64;3] triple read (the rgb fact — the key-read mirror of
/// f_rgb_from_value).
fn f_rgb(call: &Value, key: &str) -> [f64; 3] {
    f_rgb_from_value(&call[key])
}

/// The spaceThemeFromArc / clamp argument bundle (the colors
/// triples + the intensity/noise Option<f64> — null OR absent ride
/// None — the === null mirror; the overlay Option<String>; the
/// min_space_opacity HOST-EXTRACTED platform constant — 0.25 /
/// 0.3 macosx). The alias keeps the wire signature simple (the
/// type_complexity lint).
type ThemeArgs = (Vec<[f64; 3]>, Option<f64>, Option<f64>, Option<String>, f64);

fn f_theme_args(call: &Value) -> ThemeArgs {
    let colors = call["colors"]
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the colors array"))
        .iter()
        .map(f_rgb_from_value)
        .collect();
    (
        colors,
        call["intensity"].as_f64(),
        call["noise"].as_f64(),
        call["overlay"].as_str().map(str::to_string),
        f_f64(call, "min_space_opacity"),
    )
}

// ================================================================
// the result encoders (the Rust-struct mirrors — the b157
// event_result_json / edit_result_json precedent)
// ================================================================

/// The arcSpaceTheme result encoder — the {colors, intensity,
/// noise, overlay} shape (the keys identical in JS and Rust; the
/// null legs ride null).
fn theme_result_json(r: &ArcThemeResult) -> Value {
    json!({
        "colors": r.colors.iter().map(|c| json!([c[0], c[1], c[2]])).collect::<Vec<_>>(),
        "intensity": r.intensity,
        "noise": r.noise,
        "overlay": r.overlay,
    })
}

/// The spaceThemeFromArc result encoder — the ArcSpaceTheme shape
/// {kind, gradient_colors, opacity, texture, texture_type} (the JS
/// type/gradientColors/textureType ride the Rust field names — the
/// Rust keyword); the entry {c, is_custom, algorithm, is_primary,
/// lightness, kind}.
fn space_theme_json(t: &ArcSpaceTheme) -> Value {
    json!({
        "kind": t.kind,
        "gradient_colors": t.gradient_colors.iter().map(|e| json!({
            "c": [e.c[0], e.c[1], e.c[2]],
            "is_custom": e.is_custom,
            "algorithm": e.algorithm,
            "is_primary": e.is_primary,
            "lightness": e.lightness,
            "kind": e.kind,
        })).collect::<Vec<_>>(),
        "opacity": t.opacity,
        "texture": t.texture,
        "texture_type": t.texture_type,
    })
}

// ================================================================
// the eight slice-1 wire functions (the pure ports — zero legs)
// ================================================================

/// The Q1960 arcProfileId wiring — the marker?.custom?._0?
/// .directoryBasename read with the typeof-string && truthy gate
/// (:112-117); the non-empty directory wins, everything else is
/// the observed default «Default» (:54).
pub(in crate::host::equivalence) fn wire_migration_utils_arc_profile_id(
    spec: &TraceSpec,
) -> Verdict {
    let marker = f_marker(&spec.call);
    let answer = arc_profile_id(&marker);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1961 arcSpaceTitle wiring — the trimmed-title-first ladder
/// (:119-124): the non-empty trimmed title wins; else the id
/// branch (the VERBATIM «thebrowser.company.defaultPersonalSpaceID»
/// -> «Personal», the rest -> «Space {index + 1}»).
pub(in crate::host::equivalence) fn wire_migration_utils_arc_space_title(
    spec: &TraceSpec,
) -> Verdict {
    let space = f_title_space(&spec.call);
    let index = f_u64(&spec.call, "index") as usize;
    let answer = arc_space_title(&space, index);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1962 arcSpaceIcon wiring — the emoji_v2-first ladder
/// (:126-137): the non-empty emoji_v2 string wins; else the
/// Number.isInteger emoji -> String.fromCodePoint (the RangeError
/// catch -> undefined — the 0..=0x10FFFF range + the lone-surrogate
/// representation limit); the missing chain -> undefined.
pub(in crate::host::equivalence) fn wire_migration_utils_arc_space_icon(
    spec: &TraceSpec,
) -> Verdict {
    let space = f_icon_source(&spec.call);
    let answer = arc_space_icon(&space);
    let result = match answer {
        Some(icon) => Value::from(icon),
        None => Value::Null,
    };
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1963 arcColor wiring — the channels-every typeof gate +
/// the alpha <= 0 null (:144-158); the clamp [0,1] * 255 round per
/// channel (the f64 clamp is comparison-based — the NaN passes
/// through; the ±Inf legs ride the pin tables, NOT the traces).
pub(in crate::host::equivalence) fn wire_migration_utils_arc_color(spec: &TraceSpec) -> Verdict {
    let carrier = f_color_carrier(&spec.call);
    let answer = arc_color(carrier.as_ref());
    let result = match answer {
        Some(rgb) => json!([rgb[0], rgb[1], rgb[2]]),
        None => Value::Null,
    };
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1966 colorBrightness wiring — the brightest channel scaled
/// (:221-223 — Math.round((Math.max(r, g, b) / 255) * 100); the
/// Rust +0.5-floor mirrors the half-up round on the finite domain;
/// the NaN divergence is RECORDED — the f64::max ignores NaN).
pub(in crate::host::equivalence) fn wire_migration_utils_color_brightness(
    spec: &TraceSpec,
) -> Verdict {
    let rgb = f_rgb(&spec.call, "rgb");
    let answer = color_brightness(rgb);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1964 arcSpaceTheme wiring — the 8-hop ?.-chain + the style
/// gate + the blended branches + the visit fallback (:168-219); the
/// DYNAMIC theme tree rides the Value (the B390 pair decision); the
/// seen-Set dedup + the cap 3 + the modifiers typeof gates + the
/// overlay «in» map check.
pub(in crate::host::equivalence) fn wire_migration_utils_arc_space_theme(
    spec: &TraceSpec,
) -> Verdict {
    let space = spec.call["space"].clone();
    let answer = arc_space_theme(&space);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, theme_result_json(&answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1967 spaceThemeFromArc wiring — the Arc-theme-to-Zen-theme
/// mapper (:230-255): the shared lightness (colors[0]; the
/// empty-colors crash-leg folds to 0), the entry map (index-0
/// primary), the opacity null-leg HARDCODED 0.5, the clamp legs,
/// the texture cap 15/16, the textureType ?? leg («grain»).
pub(in crate::host::equivalence) fn wire_migration_utils_space_theme_from_arc(
    spec: &TraceSpec,
) -> Verdict {
    let (colors, intensity, noise, overlay, min_space_opacity) = f_theme_args(&spec.call);
    let answer = space_theme_from_arc(
        &colors,
        intensity,
        noise,
        overlay.as_deref(),
        min_space_opacity,
    );
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, space_theme_json(&answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1968 clamp wiring — the INLINE clamp arrow of
/// spaceThemeFromArc (JS :231 — Math.min(max, Math.max(min,
/// value))); the port cell observes the clamp legs through
/// space_theme_from_arc (the overflow direction — the bin's P15;
/// the underflow direction — HAND-DERIVED from the VERBATIM
/// formula).
pub(in crate::host::equivalence) fn wire_migration_utils_clamp(spec: &TraceSpec) -> Verdict {
    let (colors, intensity, noise, overlay, min_space_opacity) = f_theme_args(&spec.call);
    let answer = space_theme_from_arc(
        &colors,
        intensity,
        noise,
        overlay.as_deref(),
        min_space_opacity,
    );
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, space_theme_json(&answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}
