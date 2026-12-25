// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SPACES family wirings — EIGHT slices of `ZenGradientGenerator.mjs`:
//! the colour-compositing slice (INTEGRATION-30): luminance Q2472,
//! contrast_ratio Q2474, blend_colors Q2475, composite_over_underlay
//! Q2456; the colour-conversions slice (INTEGRATION-31): the
//! sRGB/linear/Oklab transfer pair to_linear Q2389 + to_gamma Q2390,
//! the 0-255 channel pair srgb_to_linear Q2391 + linear_to_srgb
//! Q2392, and the Oklab round-trip rgb_to_oklab Q2393 + oklab_to_rgb
//! Q2394; the accent slice (INTEGRATION-32): resolve_system_accent_color
//! Q2498 + get_native_accent_color Q2340 — the FIRST ADAPTER-SERVED
//! wirings (the ColorFacts FACT-RESOLVER, src/host/spaces.rs, serves
//! the recorded color_to_rgba answers as the seam closures the ports
//! take); and the colour-outputs + theme-structure slice
//! (INTEGRATION-33): hsb_to_rgb Q2424 + hex_to_rgb Q2485 (the PURE
//! converters — the seam-free shape) + color_to_rgb Q2462 (the
//! SECOND adapter-served wiring — the ColorFacts serves the recorded
//! color_to_rgba answers into the typeof-c discriminator seam); and
//! the media-query slice (INTEGRATION-34): media_query Q2448 +
//! is_mica Q2449 — the THIRD adapter-served wiring (the MediaFacts
//! FACT-RESOLVER serves the recorded matchMedia answers as the seam
//! closure; the is_mica getter ORACLE-routes on the REAL constructor
//! — the #mediaQueries class field (:192) needs the constructor
//! installation, the batch-32 precedent; the private #mediaQuery
//! route stays closed — the custom-query legs are B089 fixtures);
//! and the picker-actions STATE slice (INTEGRATION-35): invalidate
//! Q2497 + editing_workspace_id Q2504 + workspace_being_edited
//! Q2505 + invalidate_gradient_cache Q2513 — the caller-owned
//! field observables (the `FieldFinal` wrapper carries the value
//! EXPLICITLY — null-vs-absent distinguished at the wrapper level)
//! plus the workspace_being_edited `??`-chain LAZINESS witness (the
//! seam-call count: a from_id HIT fires the active seam ZERO
//! times). The HANDLER subset lands with INTEGRATION-36:
//! handle_panel_open Q2510 + handle_panel_close Q2509 +
//! recalculate_dots Q2503 + open_theme_picker_for_workspace Q2506
//! — the ActionRecorder observable sequences + the PanelTimer
//! delays + the P5 falsiness quirk witness. and the theme-values
//! slice (INTEGRATION-37): is_dark_mode Q2402 + color_harmonies
//! Q2403 + themed_colors Q2444 + get_toolbar_modified_base_raw
//! Q2446 + get_toolbar_modified_base Q2447 + underlay Q2455 — the
//! PURE static-value/toolbar/underlay ports (every operand rides
//! the call — the seam-free shape; the JS switch strict-equality
//! and Number->String edges are pinned by the port-phase Node
//! probes, the fixture legs cover the guard, the case, the
//! fall-through, and the opacity renderings). The harmony picker
//! get_color_harmony_type Q2432 (INTEGRATION-38) closes the slice —
//! the quirk-rich inner fn of calculateCompliments (the strict-gate
//! fall-through, the crash-leg fold, the dead analogous
//! reassignment, the -1 arithmetic leg, the identical add/update
//! arms, the fresh floating literal, the comment/code mismatch —
//! the port-phase b393 probes 14/14 pin the quirks; the fixture
//! legs witness them).
//! The compositing + conversion + converter ports are PURE (every operand
//! rides the call — no seam, no state read), so the seam-free wiring
//! shape applies (the format_relative_time precedent). The
//! composite_exact Q2457 port is DEFERRED: the original is the
//! PRIVATE #compositeExact (the only caller :1636 rides the DOM
//! #paintAlpha path — the oracle route stays closed; a fixture slice
//! may follow).

use crate::host::spaces::{
    Action, ActionRecorder, ColorFacts, MediaFacts, NativeAccent, PanelTimer, WorkspaceFacts,
};
use crate::zen::spaces::accent_color::{get_native_accent_color, resolve_system_accent_color};
use crate::zen::spaces::add_swipe;
use crate::zen::spaces::color_compositing::{
    blend_colors, composite_exact, composite_over_underlay, contrast_ratio, luminance,
};
use crate::zen::spaces::color_conversions::{
    linear_to_srgb, oklab_to_rgb, rgb_to_oklab, srgb_to_linear, to_gamma, to_linear,
};
use crate::zen::spaces::color_outputs::{
    get_browser_bg, hex_to_rgb, hsb_to_rgb, title_colors, toolbar_text_styles,
};
use crate::zen::spaces::geometry::{
    get_angle_from_position, get_distance_from_center, get_jsonpos, wrap,
};
use crate::zen::spaces::gradient_alpha::{
    layer_alpha, layer_intensity, mix_in_linear, mix_in_oklab, translucent_layer_alpha,
    window_alpha,
};
use crate::zen::spaces::gradient_generator::{
    add_color_to_custom_list, add_custom_color, browser_background_element,
    calculate_initial_position, cycle_texture, get_accent_color_for_ui, get_color_from_position,
    get_gradient_for_workspace, gradient_signature, handle_dark_mode_change,
    on_texture_handler_mouse_down, on_texture_mouse_move, on_texture_mouse_up,
    on_texture_wrapper_click, on_texture_wrapper_wheel, reset_custom_color_list,
    should_be_dark_mode, toolbar_background_element, CustomColorListItem, GradientCacheCarrier,
    GradientCacheEntry, GradientGenFacts, PaletteStyles, PickerLightnessState, TextureCycleState,
    TextureMovedState, TexturePointerState, TextureWheelState, WorkspaceGradientFacts,
    WorkspaceThemeFacts,
};
use crate::zen::spaces::manager_getters;
use crate::zen::spaces::media_queries::{is_mica, media_query, MediaQueryList};
use crate::zen::spaces::overlay_math::{base_mix_at, mix_base, overlay_layers, solve_overlay_stop};
use crate::zen::spaces::paint_pipeline::{
    can_be_transparent, color_stop, is_translucent, paint, paint_alpha, painted_stop,
};
use crate::zen::spaces::picker_actions::{
    editing_workspace_id, handle_panel_close, handle_panel_open, invalidate,
    invalidate_gradient_cache, open_theme_picker_for_workspace, recalculate_dots,
    workspace_being_edited,
};
use crate::zen::spaces::theme_structure::{
    color_to_rgb, fix_theme, get_most_dominant_color, get_primary_color, get_single_rgbcolor,
    get_theme, GradientColor, GradientColorValue, Theme,
};
use crate::zen::spaces::theme_values::{
    color_harmonies, get_color_harmony_type, get_toolbar_modified_base,
    get_toolbar_modified_base_raw, is_dark_mode, themed_colors, underlay,
};
use crate::zen::spaces::wave_path::{interpolate_wave_path, parse_sine_path, WavePoint};
use crate::zen::spaces::Workspace;

use serde::Deserialize;
use serde_json::Value;

use std::collections::{BTreeMap, HashMap};

use super::{
    compare_legs, compare_result, json_f64, json_f64_array, merge_details, verdict, FieldFinal,
    TraceSpec, Verdict, WorkspaceFact,
};

/// The trace-side shape of ONE gradient-colour entry (the B088
/// minimal schema) — ONLY the fields the color_to_rgb port READS
/// ride the trace: `c` (the Css/Rgb union — untagged: a JSON
/// string deserializes the Css variant, an array the Rgb variant;
/// the typeof-c discriminator of the port) and `is_custom` (the
/// C5 quirk witness — isCustom does NOT branch the port, the
/// default false for legs that omit it; the remaining schema
/// fields — is_primary/algorithm/lightness — the port never
/// reads, the wiring fills them with the neutral defaults).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceColorEntry {
    /// The colour value union (string = Css, array = Rgb).
    c: TraceColorValue,
    /// The isCustom flag (the C5 witness — irrelevant to the port).
    #[serde(default)]
    is_custom: bool,
}

/// The untagged `c` union — the JSON string/array discrimination
/// mirroring the JS `typeof color.c !== "string"` check.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum TraceColorValue {
    /// The CSS colour string (the custom-colour domain).
    Css(String),
    /// The RGB triple (the standard-colour domain).
    Rgb([f64; 3]),
}

/// The luminance wiring (Q2472): the PURE port — the rgb array
/// rides the call, the observable is the result number ONLY (the
/// seam-free shape — the format_relative_time precedent). Integral
/// results take the integer lexical form (json_f64 — the browser
/// record `1` vs the serde_json `1.0`).
pub(in crate::host::equivalence) fn wire_luminance(spec: &TraceSpec) -> Verdict {
    let rgb: [f64; 3] = serde_json::from_value(spec.call["rgb"].clone())
        .expect("the luminance trace carries the rgb array");
    let actual = json_f64(luminance(rgb));
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The contrast_ratio wiring (Q2474): the PURE port over the two
/// rgb arrays riding the call (the Math.max/min NaN semantics are
/// the port's own — the trace carries clean legs).
pub(in crate::host::equivalence) fn wire_contrast_ratio(spec: &TraceSpec) -> Verdict {
    let rgb1: [f64; 3] = serde_json::from_value(spec.call["rgb1"].clone())
        .expect("the contrast_ratio trace carries the rgb1 array");
    let rgb2: [f64; 3] = serde_json::from_value(spec.call["rgb2"].clone())
        .expect("the contrast_ratio trace carries the rgb2 array");
    let actual = json_f64(contrast_ratio(rgb1, rgb2));
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The blend_colors wiring (Q2475): the PURE port — the two rgb
/// arrays + the percentage ride the call; the observable is the
/// rounded channel array (the js_round ties toward +∞ — the JS
/// Math.round semantics the port mirrors).
pub(in crate::host::equivalence) fn wire_blend_colors(spec: &TraceSpec) -> Verdict {
    let rgb1: [f64; 3] = serde_json::from_value(spec.call["rgb1"].clone())
        .expect("the blend_colors trace carries the rgb1 array");
    let rgb2: [f64; 3] = serde_json::from_value(spec.call["rgb2"].clone())
        .expect("the blend_colors trace carries the rgb2 array");
    let percentage: f64 = serde_json::from_value(spec.call["percentage"].clone())
        .expect("the blend_colors trace carries the percentage");
    let actual = json_f64_array(blend_colors(rgb1, rgb2, percentage));
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The composite_over_underlay wiring (Q2456): the PURE port —
/// the state reads resolve at the call sites (the default
/// `alpha = this.layerAlpha` B082 + the `this.underlay` B083 —
/// the P6c precedent: the RESOLVED alpha/underlay ride the call;
/// the probe shadows the prototype accessors with instance data
/// properties). The observable is the rounded channel array.
pub(in crate::host::equivalence) fn wire_composite_over_underlay(spec: &TraceSpec) -> Verdict {
    let rgb: [f64; 3] = serde_json::from_value(spec.call["rgb"].clone())
        .expect("the composite trace carries the rgb array");
    let alpha: f64 = serde_json::from_value(spec.call["alpha"].clone())
        .expect("the composite trace carries the resolved alpha");
    let underlay: [i32; 3] = serde_json::from_value(spec.call["underlay"].clone())
        .expect("the composite trace carries the underlay array");
    let actual = json_f64_array(composite_over_underlay(rgb, alpha, underlay));
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The to_linear wiring (Q2389): the PURE transfer-curve head — the
/// single light channel rides the call, the observable is the result
/// number ONLY (the seam-free shape). Integral results take the
/// integer lexical form (json_f64 — the browser record `1` vs the
/// serde_json `1.0`); the transcendental legs (the 2.4-power branch)
/// ride the trace expected side VERBATIM (oracle discipline).
pub(in crate::host::equivalence) fn wire_to_linear(spec: &TraceSpec) -> Verdict {
    let c: f64 = serde_json::from_value(spec.call["c"].clone())
        .expect("the to_linear trace carries the c operand");
    let actual = json_f64(to_linear(c));
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The to_gamma wiring (Q2390): the PURE inverse transfer — the
/// single channel rides the call. The a=1 tail leg records the f64
/// constant-rounding quirk VERBATIM (0.9999999999999999, NOT 1.0 —
/// the oracle discipline: recorded, not fixed).
pub(in crate::host::equivalence) fn wire_to_gamma(spec: &TraceSpec) -> Verdict {
    let c: f64 = serde_json::from_value(spec.call["c"].clone())
        .expect("the to_gamma trace carries the c operand");
    let actual = json_f64(to_gamma(c));
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The srgb_to_linear wiring (Q2391): the PURE 0-255 channel scale
/// (delegation to_linear(channel/255), NO clamping — out-of-range
/// channels pass through). The channel rides the call.
pub(in crate::host::equivalence) fn wire_srgb_to_linear(spec: &TraceSpec) -> Verdict {
    let channel: f64 = serde_json::from_value(spec.call["channel"].clone())
        .expect("the srgb_to_linear trace carries the channel operand");
    let actual = json_f64(srgb_to_linear(channel));
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The linear_to_srgb wiring (Q2392): the PURE linear-light back to
/// the 0-255 scale (Math.min/max clamp — the port's own NaN/-0/Inf
/// semantics). The channel rides the call; the a=1 quirk cascades
/// VERBATIM (254.99999999999997).
pub(in crate::host::equivalence) fn wire_linear_to_srgb(spec: &TraceSpec) -> Verdict {
    let c: f64 = serde_json::from_value(spec.call["c"].clone())
        .expect("the linear_to_srgb trace carries the c operand");
    let actual = json_f64(linear_to_srgb(c));
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The rgb_to_oklab wiring (Q2393): the PURE 0-255 colour into
/// Oklab (the linear-light LMS cube roots). The colour array rides
/// the call; the observable is the f64 channel array (json_f64_array).
/// The white leg records the f64 matrix/cbrt dust VERBATIM
/// (L=0.9999999934735462, a/b ~1e-8, NOT [1,0,0]).
pub(in crate::host::equivalence) fn wire_rgb_to_oklab(spec: &TraceSpec) -> Verdict {
    let color: [f64; 3] = serde_json::from_value(spec.call["color"].clone())
        .expect("the rgb_to_oklab trace carries the color array");
    let actual = json_f64_array(rgb_to_oklab(color));
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The oklab_to_rgb wiring (Q2394): the PURE Oklab back to the 0-255
/// scale (inverse LMS cubes, then the clamped linear_to_srgb). The
/// lab array rides the call; the observable is the f64 channel array
/// (json_f64_array).
pub(in crate::host::equivalence) fn wire_oklab_to_rgb(spec: &TraceSpec) -> Verdict {
    let color: [f64; 3] = serde_json::from_value(spec.call["color"].clone())
        .expect("the oklab_to_rgb trace carries the color array");
    let actual = json_f64_array(oklab_to_rgb(color));
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The ColorFacts adapter fed from the trace facts (the accent
/// family — the FACT-RESOLVER serving: the recorded oracle
/// answers become the seam closure the port takes; the UNRECORDED
/// name converges to None — the adapter MISS domain, lesson 18).
fn color_facts_from_spec(spec: &TraceSpec) -> ColorFacts {
    let mut facts = ColorFacts::new();
    for (name, rgba) in &spec.facts.color_to_rgba {
        facts.record_rgba(name, *rgba);
    }
    facts
}

/// The resolve_system_accent_color wiring (Q2498): the system
/// accent resolver — the seam receives the colour NAME "AccentColor"
/// VERBATIM (the port literal; the `document` argument is ambient
/// caller-side state — the B082 precedent); the observable is the
/// result triple ONLY. The falsy fallback (`!rgba` → [0,0,0]) lives
/// AT the seam boundary (None = the JS null/undefined — the B093
/// convention).
pub(in crate::host::equivalence) fn wire_resolve_system_accent_color(spec: &TraceSpec) -> Verdict {
    let facts = color_facts_from_spec(spec);
    let actual = json_f64_array(resolve_system_accent_color(&facts.color_to_rgba_seam()));
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The get_native_accent_color wiring (Q2340): the public accent
/// accessor — the cache field rides the call (the trace seeds
/// `cache_initial`; null = the `null` field start — the B089
/// convention), the resolved caller-side facts ride the call (the
/// B083/B085 convention), the color_to_rgba answers ride the facts
/// (the ColorFacts adapter). The observables: the result triple +
/// the FINAL cache state (the cache_final observable — the E2d
/// quirk witness: the cache takes the PRE-dark triple while the
/// result is the dark blend of it).
pub(in crate::host::equivalence) fn wire_get_native_accent_color(spec: &TraceSpec) -> Verdict {
    let facts = color_facts_from_spec(spec);
    let cache_initial: Option<[f64; 3]> =
        serde_json::from_value(spec.call["cache_initial"].clone())
            .expect("the get_native_accent_color trace carries the cache_initial operand");
    let is_dark_mode: bool = serde_json::from_value(spec.call["is_dark_mode"].clone())
        .expect("the get_native_accent_color trace carries the is_dark_mode operand");
    let allow_transparency: bool =
        serde_json::from_value(spec.call["allow_transparency_on_sidebar"].clone())
            .expect("the get_native_accent_color trace carries the allow operand");
    let accent_color_pref: String = serde_json::from_value(spec.call["accent_color_pref"].clone())
        .expect("the get_native_accent_color trace carries the accent_color_pref operand");
    let mut cache = cache_initial;
    let result = get_native_accent_color(
        &mut cache,
        is_dark_mode,
        allow_transparency,
        &accent_color_pref,
        &facts.color_to_rgba_seam(),
    );
    let cache_delta = match spec.expected.cache_final {
        None => None,
        Some(exp) if cache == Some(exp) => None,
        Some(exp) => Some(format!("cache_final: expected {exp:?} got {cache:?}")),
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64_array(result)),
        cache_delta,
    ]))
}

/// The hsb_to_rgb wiring (Q2424): the PURE HSB converter — the
/// three operands ride the call (the method reads NO state: the
/// Object.create oracle route applies); the observable is the
/// rounded channel array. The NEGATIVE-HUE raw-fmod quirk legs
/// ride the trace expected side VERBATIM (the oracle discipline —
/// the raw-hue `x` vs the normalised sector disagree); the
/// NaN-hue seam legs stay UNREPRESENTABLE (the trace format
/// carries no NaN — the format_time precedent; the port pins
/// them).
pub(in crate::host::equivalence) fn wire_hsb_to_rgb(spec: &TraceSpec) -> Verdict {
    let hue: f64 = serde_json::from_value(spec.call["hue"].clone())
        .expect("the hsb_to_rgb trace carries the hue operand");
    let saturation: f64 = serde_json::from_value(spec.call["saturation"].clone())
        .expect("the hsb_to_rgb trace carries the saturation operand");
    let brightness: f64 = serde_json::from_value(spec.call["brightness"].clone())
        .expect("the hsb_to_rgb trace carries the brightness operand");
    let actual = json_f64_array(hsb_to_rgb(hue, saturation, brightness));
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The hex_to_rgb wiring (Q2485): the PURE hex converter — the
/// hex string rides the call VERBATIM (the leading `#` + the
/// case + the length quirks are the port's own; the method reads
/// NO state). The observable is the channel array; the
/// parseInt-inside-components NaN legs stay UNREPRESENTABLE (the
/// trace format carries no NaN; the port pins them).
pub(in crate::host::equivalence) fn wire_hex_to_rgb(spec: &TraceSpec) -> Verdict {
    let hex: String = serde_json::from_value(spec.call["hex"].clone())
        .expect("the hex_to_rgb trace carries the hex operand");
    let actual = json_f64_array(hex_to_rgb(&hex));
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The color_to_rgb wiring (Q2462): the typeof-c discriminator —
/// the SECOND adapter-served wiring (the ColorFacts FACT-RESOLVER
/// serves the recorded color_to_rgba answers into the FFI seam;
/// the Rgb-triple passthrough NEVER consults the seam — the C1
/// witness: an empty facts table + a triple leg proves it). The
/// color entry rides the call (the c union + the is_custom C5
/// witness); the observable is the result triple ONLY (the
/// `document` argument is ambient caller-side state — the B082
/// precedent; the falsy fallback + the truthy-zero C6 quirk live
/// AT the seam boundary / in the result domain).
pub(in crate::host::equivalence) fn wire_color_to_rgb(spec: &TraceSpec) -> Verdict {
    let facts = color_facts_from_spec(spec);
    let entry: TraceColorEntry = serde_json::from_value(spec.call["color"].clone())
        .expect("the color_to_rgb trace carries the color entry");
    let color = GradientColor {
        c: match entry.c {
            TraceColorValue::Css(s) => GradientColorValue::Css(s),
            TraceColorValue::Rgb(rgb) => GradientColorValue::Rgb(rgb),
        },
        is_primary: false,
        is_custom: entry.is_custom,
        algorithm: String::new(),
        lightness: 0.0,
    };
    let actual = json_f64_array(color_to_rgb(&color, &facts.color_to_rgba_seam()));
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The MediaFacts adapter fed from the trace facts (the media-query
/// family — the FACT-RESOLVER serving: the recorded matchMedia
/// answers become the seam closure the ports take; the UNRECORDED
/// query converges to matches: false — the adapter MISS domain,
/// lesson 18; the HIT-witness legs exploit it).
fn media_facts_from_spec(spec: &TraceSpec) -> MediaFacts {
    let mut facts = MediaFacts::new();
    for (query, matches) in &spec.facts.media_matches {
        facts.record_matches(query, *matches);
    }
    facts
}

/// The cache seeding from the trace `cache_initial` operand (the
/// media-cache domain — query -> matches snapshot; null = the empty
/// cache — the B089 null convention). The HashMap mirror of the JS
/// `#mediaQueries` Map (the port's own domain — the JS Map insertion
/// order is unobservable: every consumer only gets/sets).
fn parse_media_cache(cache_initial: &Value) -> HashMap<String, MediaQueryList> {
    let mut cache = HashMap::new();
    if let Some(obj) = cache_initial.as_object() {
        for (query, value) in obj {
            let matches = value
                .as_bool()
                .expect("the media cache entries are bool matches snapshots");
            cache.insert(query.clone(), MediaQueryList { matches });
        }
    }
    cache
}

/// The counting seam wrapper — the E1-type machine-checked witness
/// (INTEGRATION-34): the returned closure delegates to the
/// MediaFacts seam AND bumps the counter the wiring compares
/// against `expected.seam_calls` (the accent slice recorded the
/// counts probe-side only — this makes the HIT/MISS witness
/// mechanical). The counter rides a Cell (interior mutability — an
/// `Fn` closure cannot mutate a captured `&mut`).
fn counting_seam<'a>(
    facts: &'a MediaFacts,
    seam_calls: &'a std::cell::Cell<u32>,
) -> impl Fn(&str) -> MediaQueryList + 'a {
    let seam = facts.match_media_seam();
    move |q: &str| {
        seam_calls.set(seam_calls.get() + 1);
        seam(q)
    }
}

/// The seam-call delta (None = match or not an observable).
fn seam_calls_delta(expected: Option<u32>, actual: u32) -> Option<String> {
    match expected {
        None => None,
        Some(exp) if exp == actual => None,
        Some(exp) => Some(format!("seam_calls: expected {exp} got {actual}")),
    }
}

/// The media-cache-map delta (None = match or not an observable —
/// the query -> matches snapshot compared structurally; the
/// BTreeMap render is deterministic).
fn cache_map_delta(
    expected: Option<&BTreeMap<String, bool>>,
    actual: &BTreeMap<String, bool>,
) -> Option<String> {
    match expected {
        None => None,
        Some(exp) if exp == actual => None,
        Some(exp) => Some(format!("cache_map_final: expected {exp:?} got {actual:?}")),
    }
}

/// The is_mica wiring (Q2449): the THIRD adapter-served wiring —
/// the MediaFacts FACT-RESOLVER serves the recorded matchMedia
/// answers; the cache seeds from the call (null = the empty
/// `#mediaQueries` Map start — the B089 convention); the observable
/// is the extracted matches bool + the seam-call count (the HIT
/// witness: the unrecorded-query MISS domain answers false, so a
/// recorded-true RESULT on a warm cache proves the seam never
/// fired). The VERBATIM query "(-moz-windows-mica)" is the port's
/// own literal (K_MICA_QUERY — an unrecorded VERBATIM would MISS).
pub(in crate::host::equivalence) fn wire_is_mica(spec: &TraceSpec) -> Verdict {
    let facts = media_facts_from_spec(spec);
    let cache_initial: Value = spec
        .call
        .get("cache_initial")
        .cloned()
        .expect("the is_mica trace carries the cache_initial operand");
    let mut cache = parse_media_cache(&cache_initial);
    let seam_calls = std::cell::Cell::new(0u32);
    let actual = is_mica(&mut cache, &counting_seam(&facts, &seam_calls));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(actual)),
        seam_calls_delta(spec.expected.seam_calls, seam_calls.get()),
    ]))
}

/// The media_query wiring (Q2448): the cache wrapper — the query
/// rides the call (the private # route is oracle-closed; the
/// custom-query legs are B089 fixtures: the empty-string query
/// CREATES a list — the `!list` guard tests the LIST, not the
/// query). The observables: the result list (the matches snapshot
/// — the seam-limit shape: the port returns BY VALUE) + the FINAL
/// cache map (the cold-miss INSERT vs the HIT no-change witness) +
/// the seam-call count.
pub(in crate::host::equivalence) fn wire_media_query(spec: &TraceSpec) -> Verdict {
    let facts = media_facts_from_spec(spec);
    let query: String = serde_json::from_value(spec.call["query"].clone())
        .expect("the media_query trace carries the query operand");
    let cache_initial: Value = spec
        .call
        .get("cache_initial")
        .cloned()
        .expect("the media_query trace carries the cache_initial operand");
    let mut cache = parse_media_cache(&cache_initial);
    let seam_calls = std::cell::Cell::new(0u32);
    let list = media_query(&mut cache, &counting_seam(&facts, &seam_calls), &query);
    let actual_map: BTreeMap<String, bool> =
        cache.into_iter().map(|(q, l)| (q, l.matches)).collect();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::json!({ "matches": list.matches }),
        ),
        cache_map_delta(spec.expected.cache_map_final.as_ref(), &actual_map),
        seam_calls_delta(spec.expected.seam_calls, seam_calls.get()),
    ]))
}

/// The WorkspaceFacts adapter fed from the trace facts (the
/// workspace_being_edited family — the FACT-RESOLVER serving: the
/// recorded workspaces + the active workspace become the seam
/// closures; an UNRECORDED id lookup misses (None — the adapter
/// MISS domain, lesson 18 — the fallback leg fires the active seam
/// exactly once, the seam-call witness).
fn workspace_facts_from_spec(spec: &TraceSpec) -> WorkspaceFacts {
    let mut facts = WorkspaceFacts::new();
    for fact in spec.facts.workspaces.values() {
        facts.record_workspace(Workspace {
            uuid: fact.uuid.clone(),
            container_tab_id: fact.container_tab_id,
        });
    }
    if let Some(active) = &spec.facts.active_workspace {
        facts.set_active(Workspace {
            uuid: active.uuid.clone(),
            container_tab_id: active.container_tab_id,
        });
    }
    facts
}

/// The Workspace render (the trace shape: uuid + container_tab_id —
/// the B089 owned-value convention; the JSON object equality is
/// key-order-free — compare_result compares serde_json Values).
fn render_workspace(workspace: &Workspace) -> Value {
    serde_json::json!({
        "uuid": workspace.uuid,
        "container_tab_id": workspace.container_tab_id,
    })
}

/// The field_final delta (None = match or not an observable — the
/// FieldFinal wrapper carries the value EXPLICITLY: the ABSENT
/// field is not an observable, the PRESENT null value IS — the
/// invalidate Q2497 witness). Shared with the glance wirings
/// (slice 3 — the store_original_position mutation observable;
/// the visibility-only change).
pub(super) fn field_final_delta(expected: Option<&FieldFinal>, actual: Value) -> Option<String> {
    match expected {
        None => None,
        Some(exp) if exp.value == actual => None,
        Some(exp) => Some(format!(
            "field_final: expected {:?} got {actual}",
            exp.value
        )),
    }
}

/// The value-map parse from the trace `cache_initial` operand (the
/// invalidate_gradient_cache domain — the bracket-property table;
/// null = the empty map — the B089 null convention). The V = Value
/// instantiation: the cache entries are arbitrary JSON (the port is
/// GENERIC over the value — the B088 Theme<T> precedent).
fn parse_value_map(cache_initial: &Value) -> HashMap<String, Value> {
    let mut map = HashMap::new();
    if let Some(obj) = cache_initial.as_object() {
        for (key, value) in obj {
            map.insert(key.clone(), value.clone());
        }
    }
    map
}

/// The rendered notify uuids (the GradientCacheChanged actions —
/// the seam fires with the VERBATIM uuid arg). An UNRENDERED
/// variant is an authoring gap (the batch-35 wiring fires ONLY the
/// gradient-cache seam — a future handler slice extends this
/// renderer before its wires land; the marker text keeps the delta
/// visible instead of crashing — the harness records, it does not
/// panic).
fn render_notified_uuids(actions: &[Action]) -> Vec<String> {
    actions
        .iter()
        .map(|action| match action {
            Action::GradientCacheChanged { uuid } => uuid.clone(),
            other => format!("unrendered-action:{other:?}"),
        })
        .collect()
}

/// The invalidate wiring (Q2497): the arrow-const callback body —
/// the `#nativeAccentColorCache` field goes NULL (the port takes
/// the caller-owned field as `&mut`; the trace `cache_initial`
/// seeds it — the B089 null convention). The observables: the
/// result (the JS closure returns undefined — the JSON null
/// convention) + the FINAL field state (the field_final wrapper —
/// the PRESENT null IS the witness; DOUBLE invalidation is
/// idempotent — the null-in leg IS the second-invalidation state).
pub(in crate::host::equivalence) fn wire_invalidate(spec: &TraceSpec) -> Verdict {
    let cache_initial: Option<[f64; 3]> = serde_json::from_value(
        spec.call
            .get("cache_initial")
            .cloned()
            .expect("the invalidate trace carries the cache_initial operand"),
    )
    .expect("the invalidate cache_initial is a triple or null");
    let mut cache = cache_initial;
    invalidate(&mut cache);
    let actual = cache.map_or(Value::Null, json_f64_array);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        field_final_delta(spec.expected.field_final.as_ref(), actual),
    ]))
}

/// The editing_workspace_id wiring (Q2504): the PURE projection —
/// the getter returns the `#editingWorkspaceId` field AS-IS (the
/// projection does NOT filter: an empty string passes through;
/// JS falsiness lives at the CONSUMERS — the B092 E-pin
/// convention). The call `initial` seeds the field (null = the
/// field default — the :2402 installation). The observable: the
/// projected value (null = None).
pub(in crate::host::equivalence) fn wire_editing_workspace_id(spec: &TraceSpec) -> Verdict {
    let initial: Option<String> = serde_json::from_value(spec.call["initial"].clone())
        .expect("the editing_workspace_id trace carries the initial operand");
    let actual = editing_workspace_id(&initial).map_or(Value::Null, |id| Value::String(id.clone()));
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The workspace_being_edited wiring (Q2505): the `??`-chain —
/// from_id(hit) wins, ELSE the active fallback (the LAZINESS:
/// `or_else` — a from_id HIT fires the active seam ZERO times;
/// the seam_calls witness is the machine-checked form). The call
/// `initial` seeds the `#editingWorkspaceId` field (null = the
/// :2402 default — the oracle legs route there); the facts ride
/// the WorkspaceFacts domain (the recorded lookup table + the
/// active workspace). The observables: the result (the Workspace
/// render or null) + the seam-call count (HIT = 1, fallback = 2).
pub(in crate::host::equivalence) fn wire_workspace_being_edited(spec: &TraceSpec) -> Verdict {
    let facts = workspace_facts_from_spec(spec);
    let initial: Option<String> = serde_json::from_value(spec.call["initial"].clone())
        .expect("the workspace_being_edited trace carries the initial operand");
    let seam_calls = std::cell::Cell::new(0u32);
    let from_id = facts.from_id_seam();
    let active = facts.active_seam();
    let counting_from_id = |id: Option<&str>| {
        seam_calls.set(seam_calls.get() + 1);
        from_id(id)
    };
    let counting_active = || {
        seam_calls.set(seam_calls.get() + 1);
        active()
    };
    let result = workspace_being_edited(&initial, &counting_from_id, &counting_active);
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            result.map_or(Value::Null, |w| render_workspace(&w)),
        ),
        seam_calls_delta(spec.expected.seam_calls, seam_calls.get()),
    ]))
}

/// The invalidate_gradient_cache wiring (Q2513): the bracket-delete
/// and the unconditional notify (the `?.` element-existence check
/// lives at the SEAM boundary — the caller encodes it; the
/// DIVERGENCE RISK is recorded in the port docs, NOT fixed). The
/// call `uuid` is the VERBATIM arg; `cache_initial` seeds the
/// bracket-property table (null = the empty map). The
/// observables: the result = the recorded notify uuid SEQUENCE
/// (the seam fires with the VERBATIM uuid REGARDLESS of key
/// presence — the I-pin convention) + the field_final = the FINAL
/// cache map (the existing-key REMOVE vs the absent-key no-op
/// witness; the HashMap mirror of the bracket semantics — the
/// port-docs quirk domain).
pub(in crate::host::equivalence) fn wire_invalidate_gradient_cache(spec: &TraceSpec) -> Verdict {
    let uuid: String = serde_json::from_value(spec.call["uuid"].clone())
        .expect("the invalidate_gradient_cache trace carries the uuid operand");
    let cache_initial: Value = spec
        .call
        .get("cache_initial")
        .cloned()
        .expect("the invalidate_gradient_cache trace carries the cache_initial operand");
    let mut cache = parse_value_map(&cache_initial);
    let recorder = ActionRecorder::new();
    invalidate_gradient_cache(
        &mut cache,
        &uuid,
        &recorder.on_gradient_cache_changed_seam(),
    );
    let actual_map: BTreeMap<String, Value> = cache.into_iter().collect();
    let notified = serde_json::json!(render_notified_uuids(&recorder.actions()));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, notified),
        field_final_delta(
            spec.expected.field_final.as_ref(),
            serde_json::json!(actual_map),
        ),
    ]))
}

/// The trace-shape gradient colour (the recalculate_dots call
/// operand — INTEGRATION-36): the port's `GradientColor` in JSON
/// form (the snake_case port domain; the `c` union rides the
/// batch-33 TraceColorValue discrimination — string = Css, array =
/// Rgb). The port struct carries NO serde derives (the lib-crate
/// discipline) — the local entry converts.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceGradientColor {
    /// The colour value union (string = Css, array = Rgb).
    c: TraceColorValue,
    /// The isPrimary flag (the find-predicate domain — missing
    /// counts as false; the trace provides it EXPLICITLY).
    is_primary: bool,
    /// The isCustom flag (the getSingleRGBColor discriminator).
    is_custom: bool,
    /// The algorithm literal (the B095 schema-growth field).
    algorithm: String,
    /// The lightness number (the B095 schema-growth field).
    lightness: f64,
}

impl TraceGradientColor {
    /// The port-domain conversion.
    fn to_port(&self) -> GradientColor {
        GradientColor {
            c: match &self.c {
                TraceColorValue::Css(s) => GradientColorValue::Css(s.clone()),
                TraceColorValue::Rgb(t) => GradientColorValue::Rgb(*t),
            },
            is_primary: self.is_primary,
            is_custom: self.is_custom,
            algorithm: self.algorithm.clone(),
            lightness: self.lightness,
        }
    }
}

/// The GradientColor render (the Action::CreateDot observable —
/// the snake_case port domain; the `c` union: string = Css, array =
/// Rgb — the batch-33 discrimination mirrored; the lightness rides
/// json_f64 — the integer lexical form).
fn render_gradient_color(color: &GradientColor) -> Value {
    let c = match &color.c {
        GradientColorValue::Css(s) => Value::String(s.clone()),
        GradientColorValue::Rgb(t) => json_f64_array(*t),
    };
    serde_json::json!({
        "c": c,
        "is_primary": color.is_primary,
        "is_custom": color.is_custom,
        "algorithm": color.algorithm,
        "lightness": json_f64(color.lightness),
    })
}

/// The recorded-sequence render (the ActionRecorder observable —
/// the action ORDER + the VERBATIM args; INTEGRATION-36): every
/// wired variant maps to its action name + args. The batch-35
/// GradientCacheChanged leg keeps its own single-seam renderer
/// (the notify uuids); this full renderer serves the HANDLER
/// wires (a future family extends the match before its wires
/// land — the marker text keeps the delta visible instead of
/// crashing).
fn render_actions(actions: &[Action]) -> Vec<Value> {
    actions
        .iter()
        .map(|action| match action {
            Action::CreateDot {
                color,
                from_workspace,
            } => serde_json::json!({
                "action": "create_dot",
                "color": render_gradient_color(color),
                "from_workspace": from_workspace,
            }),
            Action::InitThemePicker => serde_json::json!({
                "action": "init_theme_picker"
            }),
            Action::UninitThemePicker => serde_json::json!({
                "action": "uninit_theme_picker"
            }),
            Action::UpdateCurrentWorkspaceOpen => serde_json::json!({
                "action": "update_current_workspace_open"
            }),
            Action::UpdateCurrentWorkspace { skip_save } => serde_json::json!({
                "action": "update_current_workspace",
                "skip_save": skip_save,
            }),
            Action::PanelSetAttribute { name, value } => serde_json::json!({
                "action": "panel_set_attribute",
                "name": name,
                "value": value,
            }),
            Action::PanelRemoveAttribute { name } => serde_json::json!({
                "action": "panel_remove_attribute",
                "name": name,
            }),
            Action::OpenPopup { position } => serde_json::json!({
                "action": "open_popup",
                "position": position,
            }),
            Action::WorkspaceChanged { workspace } => serde_json::json!({
                "action": "workspace_changed",
                "workspace": render_workspace(workspace),
            }),
            Action::GradientCacheChanged { uuid } => serde_json::json!({
                "action": "gradient_cache_changed",
                "uuid": uuid,
            }),
        })
        .collect()
}

/// The delays delta (None = match or not an observable — the
/// PanelTimer domain; the adapter truncates the f64 delay to u64
/// — the trace delays are integers, the comparison rides the
/// integer lexical form via json_f64).
fn delays_delta(expected: Option<&[f64]>, actual: &[u64]) -> Option<String> {
    match expected {
        None => None,
        Some(exp)
            if exp.len() == actual.len()
                && exp
                    .iter()
                    .zip(actual)
                    .all(|(e, a)| json_f64(*e) == serde_json::json!(*a)) =>
        {
            None
        }
        Some(exp) => Some(format!("delays: expected {exp:?} got {actual:?}")),
    }
}

/// The recalculate_dots wiring (Q2503): the dot-list rebuild loop —
/// `for (const color of colors) { this.createDot(color, true); }`
/// — the call rides the colours (the port-domain form; the port
/// PASSES them through unchanged — the shape is irrelevant to the
/// loop), the observable is the recorded CreateDot SEQUENCE (the
/// call-count + the ORDER + the VERBATIM `true` second argument —
/// the B089 pin convention; the empty array → zero actions). The
/// JS `for..of` THROWS on null/undefined (the recorded DIVERGENCE —
/// the Rust slice seam collapses those to `&[]`; out of domain).
pub(in crate::host::equivalence) fn wire_recalculate_dots(spec: &TraceSpec) -> Verdict {
    let colors: Vec<TraceGradientColor> = serde_json::from_value(spec.call["colors"].clone())
        .expect("the recalculate_dots trace carries the colors operand");
    let recorder = ActionRecorder::new();
    recalculate_dots(
        &colors
            .iter()
            .map(TraceGradientColor::to_port)
            .collect::<Vec<_>>(),
        &recorder.create_dot_seam(),
    );
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        serde_json::json!(render_actions(&recorder.actions())),
    )]))
}

/// The handle_panel_open wiring (Q2510): `initThemePicker()`
/// SYNCHRONOUSLY FIRST, then the timer registers with the VERBATIM
/// delay 200 (K_PANEL_OPEN_DELAY_MS); `updateCurrentWorkspace` does
/// NOT fire synchronously — only when the timer fires (the firing
/// is caller-side — the port-docs contract). The observables: the
/// recorded sequence ([init_theme_picker] ONLY — the deferred
/// seam stays silent) + the recorded delays.
pub(in crate::host::equivalence) fn wire_handle_panel_open(spec: &TraceSpec) -> Verdict {
    let recorder = ActionRecorder::new();
    let timer = PanelTimer::new();
    handle_panel_open(
        &recorder.init_theme_picker_seam(),
        &recorder.update_open_seam(),
        &timer.set_timeout_seam(),
    );
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::json!(render_actions(&recorder.actions())),
        ),
        delays_delta(spec.expected.delays.as_deref(), &timer.scheduled()),
    ]))
}

/// The handle_panel_close wiring (Q2509): the updated-truthy leg
/// (`updateCurrentWorkspace(false)` — the `false` literal VERBATIM
/// through the seam ARGS), the UNCONDITIONAL uninitThemePicker
/// (second statement), then the JS-TRUTHINESS block on the
/// editing-workspace id (null/"" falsy — the block SKIPPED and the
/// field NOT overwritten — the P5 quirk; any non-empty string
/// TRUTHY — the P10 whitespace pin): the null-write →
/// setAttribute("hidepopovertail", "true") → getActiveWorkspace →
/// onWorkspaceChange sequence. The call `updated` seeds the
/// dynamic prop, `initial` seeds the caller-owned field. The
/// observables: the recorded sequence (the ORDER + the VERBATIM
/// literals) + the field_final (the P5 witness: "" SURVIVES — a
/// naive is_some() would overwrite it) + the seam-call witness
/// rides the sequence (the active seam fires INSIDE the block —
/// its absence proves the skip).
pub(in crate::host::equivalence) fn wire_handle_panel_close(spec: &TraceSpec) -> Verdict {
    let updated: bool = serde_json::from_value(spec.call["updated"].clone())
        .expect("the handle_panel_close trace carries the updated operand");
    let initial: Option<String> = serde_json::from_value(spec.call["initial"].clone())
        .expect("the handle_panel_close trace carries the initial operand");
    let facts = workspace_facts_from_spec(spec);
    let mut editing_workspace_id = initial;
    let recorder = ActionRecorder::new();
    handle_panel_close(
        updated,
        &mut editing_workspace_id,
        &recorder.update_bool_seam(),
        &recorder.uninit_theme_picker_seam(),
        &recorder.panel_set_attribute_seam(),
        &facts.active_direct_seam(),
        &recorder.on_workspace_change_seam(),
    );
    let actual_field = editing_workspace_id.map_or(Value::Null, Value::String);
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::json!(render_actions(&recorder.actions())),
        ),
        field_final_delta(spec.expected.field_final.as_ref(), actual_field),
    ]))
}

/// The open_theme_picker_for_workspace wiring (Q2506): the state
/// write takes the uuid VERBATIM (the P1 "w-1" leg; the P7 empty
/// uuid NOT filtered — Some("")), then the call ORDER state →
/// change → removeAttribute → openPopup (the P5 pin); the position
/// literal "bottomleft topleft" passes through the seam ARGS
/// verbatim. The Workspace value rides the call (the uuid + the
/// container_tab_id — the P8 ambient contract keeps the uuid a
/// string: the Rust `Workspace.uuid: String` cannot represent the
/// JS null, the write is always Some). The observables: the
/// recorded sequence + the field_final (the written uuid).
pub(in crate::host::equivalence) fn wire_open_theme_picker_for_workspace(
    spec: &TraceSpec,
) -> Verdict {
    // The WorkspaceFact reuse: the trace shape IS the port's
    // Workspace in JSON form (uuid + container_tab_id — the
    // identical domain; the call operand rides the same struct the
    // facts domain uses).
    let fact: WorkspaceFact = serde_json::from_value(spec.call["workspace"].clone())
        .expect("the open_theme_picker_for_workspace trace carries the workspace operand");
    let workspace = Workspace {
        uuid: fact.uuid,
        container_tab_id: fact.container_tab_id,
    };
    let mut editing_workspace_id = None;
    let recorder = ActionRecorder::new();
    open_theme_picker_for_workspace(
        &mut editing_workspace_id,
        &workspace,
        &recorder.on_workspace_change_seam(),
        &recorder.panel_remove_attribute_seam(),
        &recorder.open_popup_seam(),
    );
    let actual_field = editing_workspace_id.map_or(Value::Null, Value::String);
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::json!(render_actions(&recorder.actions())),
        ),
        field_final_delta(spec.expected.field_final.as_ref(), actual_field),
    ]))
}

/// The is_dark_mode wiring (Q2402): the dark-mode decision — the
/// three seam parameters (is_private_window, window_scheme_type,
/// prefers_dark_matches) ride the call, the result is the bool.
/// The JS switch strict-equality edges (-0 matches case 0, NaN
/// matches no case) are pinned by the port-phase Node probes (the
/// JSON trace carries no NaN — the format_time precedent); the
/// fixture legs cover the private guard + case-0 + case-1 + the
/// default fall-through (match + no-match).
pub(in crate::host::equivalence) fn wire_is_dark_mode(spec: &TraceSpec) -> Verdict {
    let is_private_window: bool = serde_json::from_value(spec.call["is_private_window"].clone())
        .expect("the is_dark_mode trace carries the is_private_window operand");
    let window_scheme_type: f64 = serde_json::from_value(spec.call["window_scheme_type"].clone())
        .expect("the is_dark_mode trace carries the window_scheme_type operand");
    let prefers_dark_matches: bool =
        serde_json::from_value(spec.call["prefers_dark_matches"].clone())
            .expect("the is_dark_mode trace carries the prefers_dark_matches operand");
    let actual = is_dark_mode(is_private_window, window_scheme_type, prefers_dark_matches);
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        serde_json::json!(actual),
    )]))
}

/// The color_harmonies wiring (Q2403): the static harmony table —
/// no operands, the result is the six-entry table. The render
/// mirrors the port domain (harmony_type + angles; the original
/// `type` key is the keyword-adjacent-name adaptation, data
/// verbatim).
pub(in crate::host::equivalence) fn wire_color_harmonies(spec: &TraceSpec) -> Verdict {
    let harmonies = color_harmonies();
    let rendered: Vec<Value> = harmonies
        .iter()
        .map(|h| {
            let angles = Value::Array(h.angles.iter().map(|&a| Value::from(a)).collect());
            serde_json::json!({
                "harmony_type": h.harmony_type,
                "angles": angles,
            })
        })
        .collect();
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        Value::Array(rendered),
    )]))
}

/// The themed_colors wiring (Q2444): the shallow copy — the
/// generic port instantiates T with i32 for the trace (the copy
/// observable is type-agnostic; the element-SHARING pointer
/// identity is NOT JSON-representable — the fixture pins the
/// copied ARRAY, the documented JS `[...colors]` semantics).
pub(in crate::host::equivalence) fn wire_themed_colors(spec: &TraceSpec) -> Verdict {
    let colors: Vec<i32> = serde_json::from_value(spec.call["colors"].clone())
        .expect("the themed_colors trace carries the colors operand");
    let copied: Vec<&i32> = themed_colors(&colors);
    let rendered: Vec<Value> = copied.into_iter().map(|x| Value::from(*x)).collect();
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        Value::Array(rendered),
    )]))
}

/// The get_toolbar_modified_base_raw wiring (Q2446): the
/// [r, g, b, opacity] array — the two bool seams ride the call,
/// the result renders via json_f64 element-wise (the integer-
/// valued doubles take the integer lexical form: 23 -> 23, 1 -> 1;
/// 0.6 stays fractional — the json_f64_array shape widened to four).
pub(in crate::host::equivalence) fn wire_toolbar_modified_base_raw(spec: &TraceSpec) -> Verdict {
    let allow_transparency: bool =
        serde_json::from_value(spec.call["allow_transparency_on_sidebar"].clone())
            .expect("the toolbar_raw trace carries the allow_transparency_on_sidebar operand");
    let is_dark: bool = serde_json::from_value(spec.call["is_dark_mode"].clone())
        .expect("the toolbar_raw trace carries the is_dark_mode operand");
    let base = get_toolbar_modified_base_raw(allow_transparency, is_dark);
    let actual = Value::Array(base.iter().copied().map(json_f64).collect());
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The get_toolbar_modified_base wiring (Q2447): the CSS string
/// `rgba(r, g, b, opacity)` — the JS Number->String rendering
/// (integer-valued doubles WITHOUT a fraction: 1 -> "1", 0.6 ->
/// "0.6"; the Rust f64 Display matches for the whole value set).
pub(in crate::host::equivalence) fn wire_toolbar_modified_base(spec: &TraceSpec) -> Verdict {
    let allow_transparency: bool =
        serde_json::from_value(spec.call["allow_transparency_on_sidebar"].clone())
            .expect("the toolbar trace carries the allow_transparency_on_sidebar operand");
    let is_dark: bool = serde_json::from_value(spec.call["is_dark_mode"].clone())
        .expect("the toolbar trace carries the is_dark_mode operand");
    let s = get_toolbar_modified_base(allow_transparency, is_dark);
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        Value::String(s),
    )]))
}

/// The underlay wiring (Q2455): the frozen dark/light backdrop
/// constant — the is_dark_mode bool rides the call, the result is
/// the [i32; 3] array (the original returns the Object.freeze-d
/// constant itself; the port returns the value — the observable
/// data is identical, no mutation can ever alias).
pub(in crate::host::equivalence) fn wire_underlay(spec: &TraceSpec) -> Verdict {
    let is_dark: bool = serde_json::from_value(spec.call["is_dark_mode"].clone())
        .expect("the underlay trace carries the is_dark_mode operand");
    let u = underlay(is_dark);
    let actual = Value::Array(u.iter().map(|&x| Value::from(x)).collect());
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The get_color_harmony_type wiring (Q2432): the color-harmony
/// picker — the INNER fn of calculateCompliments (the JS closure
/// captured useHarmony/action + this.colorHarmonies; the port takes
/// every dependency as a parameter seam — num_dots is the caller's
/// `dots.length ± 1` arithmetic, dots_len the minimal
/// observable-reads carrier). All operands ride the call; the
/// result renders the Option<ColorHarmony> — Some -> the
/// {harmony_type, angles} object (the keyword-adjacent-name
/// adaptation, data verbatim), None -> null (the JS null leg + the
/// find-undefined legs + the crash-leg fold: the JS `harmony.type`
/// on the undefined find-result THROWS, the port answers None — the
/// A1 B386 fold precedent). The quirk legs (the strict-gate
/// fall-through, the -1 arithmetic, the dead analogous
/// reassignment, the identical add/update arms, the fresh floating
/// literal, the comment/code mismatch) are pinned by the
/// port-phase Node probes (b393 14/14); the inner fn is NOT
/// probe-reachable from the browser (a closure inside
/// calculateCompliments) — the FIXTURE route (the color_to_rgb /
/// media_query precedent for the private/unreachable dependencies).
pub(in crate::host::equivalence) fn wire_get_color_harmony_type(spec: &TraceSpec) -> Verdict {
    let num_dots: i64 = serde_json::from_value(spec.call["num_dots"].clone())
        .expect("the harmony_type trace carries the num_dots operand");
    let dots_len: usize = serde_json::from_value(spec.call["dots_len"].clone())
        .expect("the harmony_type trace carries the dots_len operand");
    let use_harmony: String = serde_json::from_value(spec.call["use_harmony"].clone())
        .expect("the harmony_type trace carries the use_harmony operand");
    let action: String = serde_json::from_value(spec.call["action"].clone())
        .expect("the harmony_type trace carries the action operand");
    let actual = match get_color_harmony_type(num_dots, dots_len, &use_harmony, &action) {
        Some(harmony) => {
            let angles = Value::Array(harmony.angles.iter().map(|&a| Value::from(a)).collect());
            serde_json::json!({
                "harmony_type": harmony.harmony_type,
                "angles": angles,
            })
        }
        None => Value::Null,
    };
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

// --- The SPACES family — ADD-SWIPE slice (INTEGRATION-58): the
// --- ZenSpaceAddSwipe.mjs family — the TWELVE DONE ports of the
// --- queue (Q2565 easeInOut + Q2567 tabsOnRight + Q2568 progress +
// --- Q2569 libraryOnRight + Q2571 swipeReset + Q2572 startSwipe +
// --- Q2573 endSwipe + Q2574 rubberBand + Q2575 swipeProgress +
// --- Q2576 onSwipeAnimationEnd + Q2577 afterSwipeAction +
// --- Q2583 destroyElement; the NOT_STARTED rows Q2566/Q2570/
// --- Q2578-Q2582 stay layer 5). The TWIN rows Q1349 libraryOnRight
// --- (ZenLibrary.mjs:304) + Q1369 rubberBand (ZenLibrary.mjs:705)
// --- are attribution-only (the VERBATIM-IDENTICAL bodies — the
// --- port-module FUTURE-NOTE; the DUP gate forbids a re-port) —
// --- NO separate traces (the B321 Q1555 shared-port precedent).
// --- The port module is NOT glob-re-exported (the name collision —
// --- lesson 79) — the FULL path zen::spaces::add_swipe::* is
// --- reached. The state-writing ports (startSwipe/afterSwipeAction)
// --- carry the state leg — the TOTAL transition pinned after the
// --- seam legs (the B177 D1 pure-transition vocabulary); the
// --- in-leg state visibility (AF2a) lives in probe b322. ---

/// The Q2565 easeInOut wiring — the PURE cosine curve: the clamp
/// `min(max(x, 0), 1)` THEN `-(cos(PI*x) - 1)/2`. The signed-zero
/// exit (x=0 answers NEGATIVE zero — probe EI1a) rides the
/// json_f64 normalization (the trace format carries no -0 — the
/// integer-lexical form); the NaN exit (EI3) is UNREPRESENTABLE
/// (the format_time precedent — the probe pins it unit-side).
/// PURE.
pub(in crate::host::equivalence) fn wire_add_swipe_ease_in_out(spec: &TraceSpec) -> Verdict {
    let x: f64 = serde_json::from_value(spec.call["x"].clone())
        .expect("the add_swipe_ease_in_out traces carry the x operand");
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        json_f64(add_swipe::ease_in_out(x)),
    )]))
}

/// The Q2567 tabsOnRight wiring — the PURE getter pass-through
/// (the bare `gZenVerticalTabsManager._prefsRightSide` read —
/// probe TB1). The TWIN Q1349 (ZenLibrary.mjs:304) shares the
/// VERBATIM body — attribution-only, no separate trace. PURE.
pub(in crate::host::equivalence) fn wire_add_swipe_tabs_on_right(spec: &TraceSpec) -> Verdict {
    let prefs_right_side: bool = serde_json::from_value(spec.call["prefs_right_side"].clone())
        .expect("the add_swipe_tabs_on_right traces carry the manager fact");
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        serde_json::json!(add_swipe::tabs_on_right(prefs_right_side)),
    )]))
}

/// The Q2568 progress wiring — the PURE getter pass-through (the
/// bare `#progressVal` read — probe PR1: NO clamp here, the clamp
/// lives in easeInOut). PURE.
pub(in crate::host::equivalence) fn wire_add_swipe_progress(spec: &TraceSpec) -> Verdict {
    let progress_val: f64 = serde_json::from_value(spec.call["progress_val"].clone())
        .expect("the add_swipe_progress traces carry the progress fact");
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        json_f64(add_swipe::progress(progress_val)),
    )]))
}

/// The Q2569 libraryOnRight wiring — the PURE delegation getter
/// pass-through (the `lazy.ZenLibrary.libraryOnRight` static-chain
/// read resolved host-side — probe LR1). The TWIN Q1349
/// (ZenLibrary.mjs:304) shares the VERBATIM body. PURE.
pub(in crate::host::equivalence) fn wire_add_swipe_library_on_right(spec: &TraceSpec) -> Verdict {
    let library_on_right: bool = serde_json::from_value(spec.call["library_on_right"].clone())
        .expect("the add_swipe_library_on_right traces carry the library fact");
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        serde_json::json!(add_swipe::library_on_right(library_on_right)),
    )]))
}

/// The Q2574 rubberBand wiring — the PURE damper: the ZERO guard
/// (`offset === 0 || dimension === 0` — the literal 0; negative
/// zero rides the guard — probe RB1) THEN the damped formula. The
/// DEFAULT constant rides as the trace null (None → 0.55 EXACTLY
/// equals the explicit — probe RB2a); the sign leg is the EXACT
/// negation (RB3a); the saturation rb(1e6, 100, 0.55) answers
/// EXACTLY 100 (exp underflow — RB6a); the NaN passthrough (RB5)
/// is UNREPRESENTABLE (the probe pins it unit-side). The TWIN
/// Q1369 (ZenLibrary.mjs:705) shares the VERBATIM body. PURE.
pub(in crate::host::equivalence) fn wire_add_swipe_rubber_band(spec: &TraceSpec) -> Verdict {
    let offset: f64 = serde_json::from_value(spec.call["offset"].clone())
        .expect("the add_swipe_rubber_band traces carry the offset operand");
    let dimension: f64 = serde_json::from_value(spec.call["dimension"].clone())
        .expect("the add_swipe_rubber_band traces carry the dimension operand");
    let constant: Option<f64> = serde_json::from_value(spec.call["constant"].clone())
        .expect("the add_swipe_rubber_band traces carry the constant member");
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        json_f64(add_swipe::rubber_band(offset, dimension, constant)),
    )]))
}

/// The Q2571 swipeReset wiring — the GUARDED reset: the STRICT
/// `!= 0` getter read gates the pair (a NON-zero progress writes
/// the setter — value exactly +0 — THEN fires the in-family
/// afterSwipeAction leg; probe SR1/SR2). Negative zero does NOT
/// fire (`-0 != 0` is false — probe SR3a); the NaN fire (SR4a) is
/// UNREPRESENTABLE. Result null (the JS void).
pub(in crate::host::equivalence) fn wire_add_swipe_swipe_reset(spec: &TraceSpec) -> Verdict {
    let progress_val: f64 = serde_json::from_value(spec.call["progress_val"].clone())
        .expect("the add_swipe_swipe_reset traces carry the progress fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    add_swipe::swipe_reset(
        progress_val,
        |value| {
            legs.borrow_mut().push(format!("set_progress:{value}"));
        },
        || {
            legs.borrow_mut().push(String::from("after_swipe_action"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2572 startSwipe wiring — the FOUR operations in order:
/// the addElement DOM leg + the setter write (+0) + the STATE
/// write + the hideNextSpaceChild DOM leg (probe SS1). The port
/// has NO dedup (SS2a — the addElement internal guard is
/// host-side); the state leg pins the TOTAL transition (ongoing
/// true after). Result null (the JS void).
pub(in crate::host::equivalence) fn wire_add_swipe_start_swipe(spec: &TraceSpec) -> Verdict {
    let swipe_ongoing: bool = serde_json::from_value(spec.call["swipe_ongoing"].clone())
        .expect("the add_swipe_start_swipe traces carry the swipe_ongoing state");
    let mut ongoing = swipe_ongoing;
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    add_swipe::start_swipe(
        || {
            legs.borrow_mut().push(String::from("add_element"));
        },
        |value| {
            legs.borrow_mut().push(format!("set_progress:{value}"));
        },
        &mut ongoing,
        || {
            legs.borrow_mut()
                .push(String::from("hide_next_space_child"));
        },
    );
    legs.borrow_mut().push(format!("swipe_ongoing:{ongoing}"));
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2573 endSwipe wiring — the TWO legs in order: the setter
/// write (+0) THEN the gZenWorkspaces.openWorkspaceCreation
/// global-manager leg (probe ES1a order; ES2 the +0 value). NO
/// guard. Result null (the JS void).
pub(in crate::host::equivalence) fn wire_add_swipe_end_swipe(spec: &TraceSpec) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    add_swipe::end_swipe(
        |value| {
            legs.borrow_mut().push(format!("set_progress:{value}"));
        },
        || {
            legs.borrow_mut()
                .push(String::from("open_workspace_creation"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2575 swipeProgress wiring — the gesture computer: the
/// translation sign flip (the libraryOnRight getter read — the
/// host-extracted bool) + the VERBATIM SUCCESS_THRESHOLD 0.8
/// division + the THREE-branch damping (the in-family rubberBand
/// rides as the seam — the wire calls the REAL port function and
/// logs the forwarded arguments; the VERBATIM DAMPING_DIMENSION
/// 0.2 / RUBBER_BAND_CONSTANT 0.08) + the setter write (probe
/// SP1-SP7). Negative zero takes the ELSE branch (`-0 < 0` is
/// false — probe SP4a; the leg carries the Rust Display "-0"
/// form); the delta=1 boundary is the ELSE branch (SP6a); the NaN
/// rider (SP5a) is UNREPRESENTABLE. Result null (the JS void).
pub(in crate::host::equivalence) fn wire_add_swipe_swipe_progress(spec: &TraceSpec) -> Verdict {
    let gesture_amount: f64 = serde_json::from_value(spec.call["gesture_amount"].clone())
        .expect("the add_swipe_swipe_progress traces carry the gesture operand");
    let library_on_right: bool = serde_json::from_value(spec.call["library_on_right"].clone())
        .expect("the add_swipe_swipe_progress traces carry the library fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    add_swipe::swipe_progress(
        gesture_amount,
        library_on_right,
        |offset, dimension, constant| {
            legs.borrow_mut()
                .push(format!("rubber_band:{offset}:{dimension}:{constant}"));
            add_swipe::rubber_band(offset, dimension, Some(constant))
        },
        |value| {
            legs.borrow_mut().push(format!("set_progress:{value}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2576 onSwipeAnimationEnd wiring — the TWO legs in order:
/// the setter write (+0) THEN the in-family afterSwipeAction leg
/// (probe OE1a order; OE2a the every-call chain). NO guard.
/// Result null (the JS void).
pub(in crate::host::equivalence) fn wire_add_swipe_on_swipe_animation_end(
    spec: &TraceSpec,
) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    add_swipe::on_swipe_animation_end(
        |value| {
            legs.borrow_mut().push(format!("set_progress:{value}"));
        },
        || {
            legs.borrow_mut().push(String::from("after_swipe_action"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2577 afterSwipeAction wiring — the ONGOING guard (the
/// `!swipeOngoing` early return — probe AF1a: the guard skips ALL
/// legs) + the STATE write (the port-internal `&mut bool` — the
/// write lands BEFORE the legs; the in-leg visibility AF2a lives
/// in probe b322) + the destroyElement and restoreNextSpaceChild
/// legs (probe AF3). The state leg pins the TOTAL transition.
/// Result null (the JS void).
pub(in crate::host::equivalence) fn wire_add_swipe_after_swipe_action(spec: &TraceSpec) -> Verdict {
    let swipe_ongoing: bool = serde_json::from_value(spec.call["swipe_ongoing"].clone())
        .expect("the add_swipe_after_swipe_action traces carry the swipe_ongoing state");
    let mut ongoing = swipe_ongoing;
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    add_swipe::after_swipe_action(
        &mut ongoing,
        || {
            legs.borrow_mut().push(String::from("destroy_element"));
        },
        || {
            legs.borrow_mut()
                .push(String::from("restore_next_space_child"));
        },
    );
    legs.borrow_mut().push(format!("swipe_ongoing:{ongoing}"));
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2583 destroyElement wiring — the TWO UNCONDITIONAL remove
/// legs (the handles ride VERBATIM — probe DE2a: the 0 handle
/// passes through unguarded) THEN the FOUR nullify writes (probe
/// DE1a order; DE3a the exactly-once each). Result null (the JS
/// void).
pub(in crate::host::equivalence) fn wire_add_swipe_destroy_element(spec: &TraceSpec) -> Verdict {
    let element: u64 = serde_json::from_value(spec.call["element"].clone())
        .expect("the add_swipe_destroy_element traces carry the element handle");
    let background_gradient: u64 = serde_json::from_value(spec.call["background_gradient"].clone())
        .expect("the add_swipe_destroy_element traces carry the gradient handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    add_swipe::destroy_element(
        element,
        background_gradient,
        |handle| {
            legs.borrow_mut().push(format!("element_remove:{handle}"));
        },
        |handle| {
            legs.borrow_mut().push(format!("gradient_remove:{handle}"));
        },
        || {
            legs.borrow_mut().push(String::from("nullify_element"));
        },
        || {
            legs.borrow_mut()
                .push(String::from("nullify_progress_badge"));
        },
        || {
            legs.borrow_mut().push(String::from("nullify_progress_arc"));
        },
        || {
            legs.borrow_mut()
                .push(String::from("nullify_background_gradient"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES family — MANAGER-GETTERS slice 1 (INTEGRATION-59):
// --- the ZenSpaceManager.mjs accessor cluster (the B118 core —
// --- the tabbox children getters, the essentials animation gate,
// --- the container-id chain and the essentials-section delegation:
// --- Q2643 tabboxChildren + Q2644 tabboxChildrenWithoutEmpty +
// --- Q2645 shouldAnimateEssentials + Q2650 spaceContainerId +
// --- Q2651 getCurrentSpaceContainerId + Q2653
// --- getCurrentEssentialsContainer). The family tail (the state
// --- getters, the workspace lookups, the lifecycle &
// --- session-restore ports of manager_getters.rs) stays for the
// --- LATER slices of the family. The port module path is
// --- zen::spaces::manager_getters::* (the canonical name COLLIDES
// --- with the zen::library glob — lesson 79; the log port carries
// --- the B121 handle_event precedent). ---

/// The Q2643 tabboxChildren wiring — the OPTIONAL-CHAINING
/// fallback: a null/undefined strip yields undefined children and
/// the `|| []` turns it into the EMPTY array (probe P1a/P1b); an
/// EMPTY children collection is still an object (truthy) —
/// Array.from of it is [] (P1d); the normal path copies the strip
/// children as a plain array. Result: the array (the elements ride
/// VERBATIM). PURE (the carrier is the host-extracted table).
pub(in crate::host::equivalence) fn wire_manager_getters_tabbox_children(
    spec: &TraceSpec,
) -> Verdict {
    let strip_children: Option<Vec<u64>> =
        match &spec.call["strip_children"] {
            Value::Null => None,
            other => Some(serde_json::from_value(other.clone()).expect(
                "the manager_getters_tabbox_children traces carry the strip children table",
            )),
        };
    let answer = match &strip_children {
        Some(children) => manager_getters::tabbox_children(Some(children.as_slice())),
        None => manager_getters::tabbox_children(None),
    };
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        serde_json::json!(answer),
    )]))
}

/// The Q2644 tabboxChildrenWithoutEmpty wiring — the strip
/// children FILTERED by the VERBATIM "zen-empty-tab" attribute (the
/// attribute-name literal lives IN the port — the seam receives it,
/// the B115 selector-template precedent; the leg carries the
/// forwarded name — the VERBATIM pin). The input IS the Q2643
/// getter's output (the family chain — probe P7a); the filter
/// semantics: removal WITHOUT reordering (probe P2a-P2d).
pub(in crate::host::equivalence) fn wire_manager_getters_tabbox_children_without_empty(
    spec: &TraceSpec,
) -> Verdict {
    let children: Vec<u64> = serde_json::from_value(spec.call["children"].clone()).expect(
        "the manager_getters_tabbox_children_without_empty traces carry the children table",
    );
    let attribute_hits: Vec<u64> = serde_json::from_value(spec.call["attribute_hits"].clone())
        .expect(
            "the manager_getters_tabbox_children_without_empty traces carry the attribute hits",
        );
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::tabbox_children_without_empty(&children, |handle, name| {
        legs.borrow_mut()
            .push(format!("child_has_attribute:{handle}:{name}"));
        attribute_hits.contains(&handle)
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2645 shouldAnimateEssentials wiring — the `||` gate: the
/// bool pref OR the !!truthiness of creatingWorkspaceId (null/""
/// falsy → 0, a uuid handle → non-zero — probe P3c/P3d); the ||
/// SHORT-CIRCUITS (P3e — the second operand never read when the
/// pref is true; the short-circuit rides the host-extracted facts —
/// the result alone pins the cells). PURE.
pub(in crate::host::equivalence) fn wire_manager_getters_should_animate_essentials(
    spec: &TraceSpec,
) -> Verdict {
    let container_specific_essentials: bool =
        serde_json::from_value(spec.call["container_specific_essentials"].clone())
            .expect("the manager_getters_should_animate_essentials traces carry the pref fact");
    let creating_workspace_id: u64 =
        serde_json::from_value(spec.call["creating_workspace_id"].clone())
            .expect("the manager_getters_should_animate_essentials traces carry the workspace id");
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        serde_json::json!(manager_getters::should_animate_essentials(
            container_specific_essentials,
            creating_workspace_id,
        )),
    )]))
}

/// The Q2650 spaceContainerId wiring — the TYPE GUARD is the body:
/// a null/undefined workspace (optional chaining), a missing field,
/// or a NON-number containerTabId (e.g. the string "5" — probe
/// P4d; the Option carrier folds them onto None) all yield 0; a
/// number yields ITSELF — including 0 (P4e: 0 is a number — the
/// fallback path and the value path coincide). PURE.
pub(in crate::host::equivalence) fn wire_manager_getters_space_container_id(
    spec: &TraceSpec,
) -> Verdict {
    let container_tab_id: Option<u64> = match &spec.call["container_tab_id"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the manager_getters_space_container_id traces carry the container tab id"),
        ),
    };
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        serde_json::json!(manager_getters::space_container_id(container_tab_id)),
    )]))
}

/// The Q2651 getCurrentSpaceContainerId wiring — the delegation
/// chain: the cache lookup (workspace or null — seam A) feeds the
/// field read (seam B — fires ONLY when the workspace is present;
/// the and_then SKIP is the leg witness) and the Q2650 port closes
/// the chain (the composition is the function's entire body —
/// probe P5a/P5b/P5c). Result: the u64 container id.
pub(in crate::host::equivalence) fn wire_manager_getters_get_current_space_container_id(
    spec: &TraceSpec,
) -> Verdict {
    let active_workspace: Option<u64> = match &spec.call["active_workspace"] {
        Value::Null => None,
        other => Some(serde_json::from_value(other.clone()).expect(
            "the manager_getters_get_current_space_container_id traces carry the active workspace",
        )),
    };
    let container_tab_id: Option<u64> = match &spec.call["container_tab_id"] {
        Value::Null => None,
        other => Some(serde_json::from_value(other.clone()).expect(
            "the manager_getters_get_current_space_container_id traces carry the container tab id",
        )),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::get_current_space_container_id(
        || {
            legs.borrow_mut()
                .push(String::from("get_active_workspace_from_cache"));
            active_workspace
        },
        |workspace| {
            legs.borrow_mut()
                .push(format!("workspace_container_tab_id:{workspace}"));
            container_tab_id
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2653 getCurrentEssentialsContainer wiring — the delegation
/// chain over the Q2651 port (which chains Q2650): the section
/// lookup seam receives the resolved container id (the leg carries
/// it) and its answer passes through unchanged (getEssentialsSection
/// CREATES a missing element — the result is NEVER null — probe
/// P6c); the wire instantiates the generic R as the u64 handle (the
/// host picks the representation). Result: the section answer.
pub(in crate::host::equivalence) fn wire_manager_getters_get_current_essentials_container(
    spec: &TraceSpec,
) -> Verdict {
    let active_workspace: Option<u64> = match &spec.call["active_workspace"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the manager_getters_get_current_essentials_container traces carry the active workspace"),
        ),
    };
    let container_tab_id: Option<u64> = match &spec.call["container_tab_id"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the manager_getters_get_current_essentials_container traces carry the container tab id"),
        ),
    };
    let section_answer: u64 = serde_json::from_value(spec.call["section_answer"].clone()).expect(
        "the manager_getters_get_current_essentials_container traces carry the section answer",
    );
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::get_current_essentials_container(
        || {
            legs.borrow_mut()
                .push(String::from("get_active_workspace_from_cache"));
            active_workspace
        },
        |workspace| {
            legs.borrow_mut()
                .push(format!("workspace_container_tab_id:{workspace}"));
            container_tab_id
        },
        |id| {
            legs.borrow_mut()
                .push(format!("get_essentials_section:{id}"));
            section_answer
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES family — MANAGER-GETTERS slice 2 (INTEGRATION-60):
// --- the B119/B122 state-getter cluster of the ZenSpaceManager.mjs
// --- family — Q2676 privateWindowOrDisabled + Q2672
// --- isChangingWorkspace + Q2675 currentWindowIsSyncing + Q2677
// --- workspaceEnabled + Q2640 pinnedTabsContainer + Q2647
// --- workspaceElement. The slices 3+ stay for the family tail
// --- (session-restore / navigation / workspace-lookups / element
// --- creation). ---

/// The Q2676 privateWindowOrDisabled wiring — the
/// negated-disjunction gate `!shouldHaveWorkspaces ||
/// !currentWindowIsSyncing` (De Morgan-equivalent to !(a && b) —
/// probe P6e); the truth table has EXACTLY ONE false cell (both
/// operands good — probe P6c). The facts are host-extracted
/// (the getter chains resolve host-side). PURE.
pub(in crate::host::equivalence) fn wire_manager_getters_private_window_or_disabled(
    spec: &TraceSpec,
) -> Verdict {
    let should_have_workspaces: bool =
        serde_json::from_value(spec.call["should_have_workspaces"].clone())
            .expect("the manager_getters_private_window_or_disabled traces carry the feature fact");
    let current_window_is_syncing: bool =
        serde_json::from_value(spec.call["current_window_is_syncing"].clone())
            .expect("the manager_getters_private_window_or_disabled traces carry the syncing fact");
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        serde_json::json!(manager_getters::private_window_or_disabled(
            should_have_workspaces,
            current_window_is_syncing,
        )),
    )]))
}

/// The Q2672 isChangingWorkspace wiring — the raw field read
/// pass-through: the getter performs NO validation and NO caching
/// (the write side owns the semantics — probe P4a-P4c). The
/// field-read seam fires bare (the leg witness). Result: the bool.
pub(in crate::host::equivalence) fn wire_manager_getters_is_changing_workspace(
    spec: &TraceSpec,
) -> Verdict {
    let read_answer: bool = serde_json::from_value(spec.call["read_answer"].clone())
        .expect("the manager_getters_is_changing_workspace traces carry the field answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::is_changing_workspace(|| {
        legs.borrow_mut()
            .push(String::from("read_in_changing_workspace"));
        read_answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2675 currentWindowIsSyncing wiring — the triple
/// conjunction: NOT the «zen-unsynced-window» attribute (the
/// literal VERBATIM — the leg carries the forwarded name) AND
/// the startup flag STRICTLY different from «unsynced» (the
/// undefined flag passes — probe P5e; the case-strict «Unsynced»
/// passes — probe P5g) AND NOT private (probe P5d — each leg
/// blocks alone). The && short-circuits at the FIRST leg
/// (probe P5a — the later reads never matter). Result: the bool.
pub(in crate::host::equivalence) fn wire_manager_getters_current_window_is_syncing(
    spec: &TraceSpec,
) -> Verdict {
    let has_attribute_answer: bool = serde_json::from_value(
        spec.call["has_attribute_answer"].clone(),
    )
    .expect("the manager_getters_current_window_is_syncing traces carry the attribute answer");
    let startup_sync_flag: Option<String> = match &spec.call["startup_sync_flag"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the manager_getters_current_window_is_syncing traces carry the sync flag"),
        ),
    };
    let is_private_window: bool = serde_json::from_value(spec.call["is_private_window"].clone())
        .expect("the manager_getters_current_window_is_syncing traces carry the privacy fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::current_window_is_syncing(
        |name| {
            legs.borrow_mut().push(format!("has_attribute:{name}"));
            has_attribute_answer
        },
        startup_sync_flag.as_deref(),
        is_private_window,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2677 workspaceEnabled wiring — the double conjunction
/// `shouldHaveWorkspaces && !window.closed` (probe P6a-P6d — a
/// disabled feature OR a closed window blocks; the feature fact
/// is SHARED with privateWindowOrDisabled — probe P7c). PURE.
pub(in crate::host::equivalence) fn wire_manager_getters_workspace_enabled(
    spec: &TraceSpec,
) -> Verdict {
    let should_have_workspaces: bool =
        serde_json::from_value(spec.call["should_have_workspaces"].clone())
            .expect("the manager_getters_workspace_enabled traces carry the feature fact");
    let window_closed: bool = serde_json::from_value(spec.call["window_closed"].clone())
        .expect("the manager_getters_workspace_enabled traces carry the window fact");
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        serde_json::json!(manager_getters::workspace_enabled(
            should_have_workspaces,
            window_closed,
        )),
    )]))
}

/// The Q2640 pinnedTabsContainer wiring — the gated fallback:
/// when workspaces are DISABLED or the strip is UNINITIALIZED the
/// `||` gate short-circuits (probe P1f) into the
/// getElementById leg with the VERBATIM hyphenated id
/// «pinned-tabs-container» (probe P1e — the leg carries it);
/// otherwise the active workspace element's container rides the
/// optional chain (undefined without an active element — probe
/// P1d → null; NO leg on the active path). Result: the handle or
/// null.
pub(in crate::host::equivalence) fn wire_manager_getters_pinned_tabs_container(
    spec: &TraceSpec,
) -> Verdict {
    let workspace_enabled: bool = serde_json::from_value(spec.call["workspace_enabled"].clone())
        .expect("the manager_getters_pinned_tabs_container traces carry the enabled fact");
    let has_initialized_tabs_strip: bool =
        serde_json::from_value(spec.call["has_initialized_tabs_strip"].clone())
            .expect("the manager_getters_pinned_tabs_container traces carry the strip fact");
    let element_answer: Option<u64> =
        match &spec.call["element_answer"] {
            Value::Null => None,
            other => Some(serde_json::from_value(other.clone()).expect(
                "the manager_getters_pinned_tabs_container traces carry the element answer",
            )),
        };
    let active_pinned_tabs_container: Option<u64> =
        match &spec.call["active_pinned_tabs_container"] {
            Value::Null => None,
            other => Some(serde_json::from_value(other.clone()).expect(
                "the manager_getters_pinned_tabs_container traces carry the active container",
            )),
        };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::pinned_tabs_container(
        workspace_enabled,
        has_initialized_tabs_strip,
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            element_answer
        },
        active_pinned_tabs_container,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2647 workspaceElement wiring — the TYPEOF guard: a string
/// id passes through to the DOM read (probe P2a/P2b); a non-string
/// input contributes its .uuid (the `?.` chain — undefined
/// possible — probe P2c/P2d); the resolved undefined reaches the
/// seam as the null argument (the host maps it — the leg carries
/// the literal «null»). The carrier is the FLAT pair
/// (workspace_id_is_string + workspace_id) — the wire re-builds
/// the WorkspaceIdInput enum (the port module is read-only).
/// Result: the handle or null.
pub(in crate::host::equivalence) fn wire_manager_getters_workspace_element(
    spec: &TraceSpec,
) -> Verdict {
    let is_string: bool = serde_json::from_value(spec.call["workspace_id_is_string"].clone())
        .expect("the manager_getters_workspace_element traces carry the id-kind fact");
    let id_value: Option<String> = serde_json::from_value(spec.call["workspace_id"].clone())
        .expect("the manager_getters_workspace_element traces carry the id value");
    let workspace_id = if is_string {
        crate::zen::spaces::WorkspaceIdInput::Id(
            id_value.expect("the string-kind workspace element traces carry the id value"),
        )
    } else {
        crate::zen::spaces::WorkspaceIdInput::ObjectUuid(id_value)
    };
    let element_answer: Option<u64> = match &spec.call["element_answer"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the manager_getters_workspace_element traces carry the element answer"),
        ),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::workspace_element(workspace_id, |resolved| {
        legs.borrow_mut().push(match &resolved {
            Some(id) => format!("get_element_by_id:{id}"),
            None => String::from("get_element_by_id:null"),
        });
        element_answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES family — MANAGER-GETTERS slice 3 (INTEGRATION-61):
// --- the session-restore cluster of the ZenSpaceManager.mjs
// --- family — Q2658 canCollectSessionRestoreFragments + Q2659
// --- beginSessionRestoreFragments + Q2660 getSessionRestoreFragment
// --- + Q2662 sessionRestoreContainer + Q2663 sessionRestoreAnchor.
// --- Q2661 flushSessionRestoreFragments is NOT_STARTED in the
// --- queue — NO port exists; the queue is tool-managed and never
// --- flipped in integration, so the function stays outside the
// --- slice. The slices 4+ stay for the family tail (navigation /
// --- workspace-lookups / element creation). ---

/// The Q2658 canCollectSessionRestoreFragments wiring — the
/// collection gate `this._hasInitializedTabsStrip &&
/// !!this.activeWorkspaceElement?.tabsContainer`: the &&
/// SHORT-CIRCUITS (probe P2b — the container is never consulted
/// when the strip is uninitialized); the !! truthiness maps the
/// optional-chained container (null/undefined → falsy, element →
/// truthy — probe P2c) onto Option<u64>. PURE (the carrier is the
/// host-extracted facts).
pub(in crate::host::equivalence) fn wire_manager_getters_can_collect_session_restore_fragments(
    spec: &TraceSpec,
) -> Verdict {
    let has_initialized_tabs_strip: bool =
        serde_json::from_value(spec.call["has_initialized_tabs_strip"].clone())
            .expect("the can_collect_session_restore_fragments traces carry the strip fact");
    let active_workspace_tabs_container: Option<u64> =
        match &spec.call["active_workspace_tabs_container"] {
            Value::Null => None,
            other => Some(
                serde_json::from_value(other.clone())
                    .expect("the can_collect_session_restore_fragments traces carry the container"),
            ),
        };
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        serde_json::json!(manager_getters::can_collect_session_restore_fragments(
            has_initialized_tabs_strip,
            active_workspace_tabs_container,
        )),
    )]))
}

/// The Q2659 beginSessionRestoreFragments wiring — the fragments-map
/// reset: EACH call creates a FRESH Map (probe P3b — no reuse; the
/// previous map is discarded); the write is the seam's identity (the
/// Map itself is host state) — the leg fires bare. The JS method
/// returns undefined → the wire compares null (the swipe_reset void
/// precedent). Result: null.
pub(in crate::host::equivalence) fn wire_manager_getters_begin_session_restore_fragments(
    spec: &TraceSpec,
) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::begin_session_restore_fragments(|| {
        legs.borrow_mut().push(String::from("set_fragments_map"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2660 getSessionRestoreFragment wiring — the fragment cache:
/// the container resolved upstream (the Q2662 answer — the family
/// chain); the Map get seam answers Some = present / None = miss (a
/// fragment object is ALWAYS truthy — the falsy leg equals the
/// miss, probe P3d); the HIT returns the cached fragment with NO create
/// and NO set (probe P3b/P3c — the absent legs are the witness; the
/// created-fragment carrier 0 is NEVER read on this path); the MISS
/// creates + caches + returns (probe P3a — the legs carry the
/// handles). Result: the fragment handle.
pub(in crate::host::equivalence) fn wire_manager_getters_get_session_restore_fragment(
    spec: &TraceSpec,
) -> Verdict {
    let container: u64 = serde_json::from_value(spec.call["container"].clone())
        .expect("the get_session_restore_fragment traces carry the container handle");
    let get_fragment_answer: Option<u64> = match &spec.call["get_fragment_answer"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the get_session_restore_fragment traces carry the get answer"),
        ),
    };
    let created_fragment: u64 = serde_json::from_value(spec.call["created_fragment"].clone())
        .expect("the get_session_restore_fragment traces carry the created fragment");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::get_session_restore_fragment(
        container,
        |handle| {
            legs.borrow_mut().push(format!("get_fragment:{handle}"));
            get_fragment_answer
        },
        || {
            legs.borrow_mut()
                .push(String::from("create_document_fragment"));
            created_fragment
        },
        |handle, fragment| {
            legs.borrow_mut()
                .push(format!("set_fragment:{handle}:{fragment}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The local containers-pair shape of the Q2662 wiring carrier —
/// the port struct carries NO Deserialize derive (the port module
/// is read-only); the wire parses this pair and rebuilds the
/// struct (missing keys are an ERROR — the fixture typo guard).
#[derive(serde::Deserialize)]
struct ContainersPair {
    pinned_tabs_container: Option<u64>,
    tabs_container: Option<u64>,
}

/// The Q2662 sessionRestoreContainer wiring — the section resolver:
/// the ESSENTIAL gate FIRST (getEssentialsSection(userContextId) —
/// the RAW Option passes through, undefined leg included; the gate
/// short-circuits the whole element path — probe II1c); otherwise
/// the workspace element lookup (the leg carries the forwarded
/// workspace string or the literal «null») with the MISSING-or-
/// FALSY fallback (the JS checks ONLY tabsContainer — the pinned
/// container never matters there) onto the active element; the
/// pinned flag selects pinnedTabsContainer vs tabsContainer. QUIRK
/// (probe II9): a null active element THROWS in the JS — the port
/// returns None (TOTAL). Result: the container handle or null.
pub(in crate::host::equivalence) fn wire_manager_getters_session_restore_container(
    spec: &TraceSpec,
) -> Verdict {
    let tab_data = manager_getters::SessionTabData {
        zen_essential: serde_json::from_value(spec.call["zen_essential"].clone())
            .expect("the session_restore_container traces carry the essential fact"),
        user_context_id: match &spec.call["user_context_id"] {
            Value::Null => None,
            other => Some(
                serde_json::from_value(other.clone())
                    .expect("the session_restore_container traces carry the user context id"),
            ),
        },
        zen_workspace: match &spec.call["zen_workspace"] {
            Value::Null => None,
            other => Some(
                serde_json::from_value(other.clone())
                    .expect("the session_restore_container traces carry the workspace"),
            ),
        },
        pinned: serde_json::from_value(spec.call["pinned"].clone())
            .expect("the session_restore_container traces carry the pinned fact"),
    };
    let essentials_answer: Option<u64> = match &spec.call["essentials_answer"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the session_restore_container traces carry the essentials answer"),
        ),
    };
    let parse_containers = |key: &str| -> Option<manager_getters::SpaceContainers> {
        match &spec.call[key] {
            Value::Null => None,
            other => {
                // The port struct carries NO Deserialize derive (the
                // port module is read-only) — the wire parses the
                // local pair shape (missing keys are an ERROR — the
                // fixture typo guard) and rebuilds the struct.
                let pair: ContainersPair = serde_json::from_value(other.clone())
                    .expect("the session_restore_container traces carry the containers pair");
                Some(manager_getters::SpaceContainers {
                    pinned_tabs_container: pair.pinned_tabs_container,
                    tabs_container: pair.tabs_container,
                })
            }
        }
    };
    let workspace_containers_answer = parse_containers("workspace_containers");
    let active_containers_answer = parse_containers("active_containers");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::session_restore_container(
        &tab_data,
        |ucid| {
            legs.borrow_mut().push(match ucid {
                Some(id) => format!("get_essentials_section:{id}"),
                None => String::from("get_essentials_section:null"),
            });
            essentials_answer
        },
        |workspace| {
            legs.borrow_mut().push(match workspace {
                Some(ws) => format!("workspace_containers:{ws}"),
                None => String::from("workspace_containers:null"),
            });
            workspace_containers_answer
        },
        || {
            legs.borrow_mut().push(String::from("active_containers"));
            active_containers_answer
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2663 sessionRestoreAnchor wiring — the insertion anchor:
/// the ESSENTIALS container gets NULL (the class-list leg carries
/// the forwarded handle AND the VERBATIM «zen-essentials-container»
/// name — the literal pin, the B115 selector-template precedent;
/// essentials are shared between spaces — probe P4a; the firstChild
/// leg NEVER fires); every other section gets the firstChild (probe
/// P4c — undefined → null for a fresh container). Result: the
/// anchor handle or null.
pub(in crate::host::equivalence) fn wire_manager_getters_session_restore_anchor(
    spec: &TraceSpec,
) -> Verdict {
    let container: u64 = serde_json::from_value(spec.call["container"].clone())
        .expect("the session_restore_anchor traces carry the container handle");
    let class_list_contains_answer: bool =
        serde_json::from_value(spec.call["class_list_contains_answer"].clone())
            .expect("the session_restore_anchor traces carry the class-list answer");
    let first_child_answer: Option<u64> = match &spec.call["first_child_answer"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the session_restore_anchor traces carry the firstChild answer"),
        ),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::session_restore_anchor(
        container,
        |handle, name| {
            legs.borrow_mut()
                .push(format!("class_list_contains:{handle}:{name}"));
            class_list_contains_answer
        },
        |handle| {
            legs.borrow_mut().push(format!("first_child:{handle}"));
            first_child_answer
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES family — MANAGER-GETTERS slice 4 (INTEGRATION-62):
// --- the navigation/lifecycle cluster of the ZenSpaceManager.mjs
// --- family — Q2657 getFolderRoot + Q2664 initializeWorkspace-
// --- Navigation + Q2666 _hoveringSidebar + Q2633 observerFunction
// --- + Q2635 log + Q2638 initializeEmptyTab. The slices 5+ stay
// --- for the family tail (workspace-lookups / element creation /
// --- the remaining ports). ---

/// The Q2657 getFolderRoot wiring — the folder-group chain walk:
/// `let root = tab?.group; while (root?.group) { root = root?.group; }
/// return root || tab;`. The group seam answers from the RECORDED
/// table (an UNRECORDED key converges to None — the adapter MISS
/// domain, the Map.get undefined semantics — the library_sections
/// precedent; the fixture records every queried handle); the leg
/// carries the queried handle (the sequence pins the walk). The
/// result: the root handle (the tab ITSELF when no group — the
/// falsy-root fallback leg).
pub(in crate::host::equivalence) fn wire_manager_getters_get_folder_root(
    spec: &TraceSpec,
) -> Verdict {
    let tab: u64 = serde_json::from_value(spec.call["tab"].clone())
        .expect("the get_folder_root traces carry the tab handle");
    let groups: std::collections::BTreeMap<String, Option<u64>> =
        serde_json::from_value(spec.call["groups"].clone())
            .expect("the get_folder_root traces carry the groups table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::get_folder_root(tab, |handle| {
        legs.borrow_mut().push(format!("group_of:{handle}"));
        groups.get(&handle.to_string()).and_then(|answer| *answer)
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2664 initializeWorkspaceNavigation wiring — the navigation
/// bootstrap sequencer: TWO legs in FIXED order (probe P4a —
/// setupAppCommandHandlers then setupSidebarHandlers); exactly two
/// legs per call, NO guards (P4b). The method returns undefined →
/// the wire compares null (the swipe_reset void precedent).
/// Result: null.
pub(in crate::host::equivalence) fn wire_manager_getters_initialize_workspace_navigation(
    spec: &TraceSpec,
) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::initialize_workspace_navigation(
        || {
            legs.borrow_mut()
                .push(String::from("setup_app_command_handlers"));
        },
        || {
            legs.borrow_mut()
                .push(String::from("setup_sidebar_handlers"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2666 _hoveringSidebar wiring — the sidebar hover probe:
/// `gNavToolbox.hasAttribute("zen-has-implicit-hover")`. The
/// attribute-name literal is VERBATIM and lives IN the port — the
/// seam receives it and the leg carries the forwarded name (the
/// B115/B118 literal precedent); the read is a pure boolean
/// (probe P5a/P5b). Result: the bool.
pub(in crate::host::equivalence) fn wire_manager_getters_hovering_sidebar(
    spec: &TraceSpec,
) -> Verdict {
    let has_attribute_answer: bool =
        serde_json::from_value(spec.call["has_attribute_answer"].clone())
            .expect("the hovering_sidebar traces carry the attribute answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::_hovering_sidebar(|name| {
        legs.borrow_mut().push(format!("has_attribute:{name}"));
        has_attribute_answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2633 observerFunction wiring — the bookmarks-update
/// closure (registered for the «workspace-bookmarks-updated»
/// observer topic — the registration rides host-side): the THREE
/// steps in EXACT order — delete the cache, re-initialize the
/// bookmarks, invalidate the containers (probe P1a/P1b); the
/// async/await models as the sequential chain (the host owns the
/// await). The closure returns undefined → null (void precedent).
/// Result: null.
pub(in crate::host::equivalence) fn wire_manager_getters_observer_function(
    spec: &TraceSpec,
) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::observer_function(
        || {
            legs.borrow_mut()
                .push(String::from("delete_bookmarks_cache"));
        },
        || {
            legs.borrow_mut()
                .push(String::from("initialize_workspace_bookmarks"));
        },
        || {
            legs.borrow_mut()
                .push(String::from("invalidate_bookmark_containers"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2635 log wiring — the debug logger: the #canDebug guard;
/// when enabled, console.debug fires with the VERBATIM prefix
/// «[gZenWorkspaces]:» (trailing colon) followed by the SPREAD
/// args in order (probe P2a-P2e: disabled → SILENCE — the absent
/// leg is the witness; empty args → prefix only). The console is
/// the host seam — the leg carries the joined payload (the «|»
/// separator is the fixture convention — no «|» inside the
/// fixture args). The method returns undefined → null. Result:
/// null.
pub(in crate::host::equivalence) fn wire_manager_getters_log(spec: &TraceSpec) -> Verdict {
    let can_debug: bool = serde_json::from_value(spec.call["can_debug"].clone())
        .expect("the manager_getters_log traces carry the debug fact");
    let args: Vec<String> = serde_json::from_value(spec.call["args"].clone())
        .expect("the manager_getters_log traces carry the args table");
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::log(can_debug, &arg_refs, |payload| {
        legs.borrow_mut()
            .push(format!("console_debug:{}", payload.join("|")));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The local empty-tab candidate shape of the Q2638 wiring
/// carrier — the port struct carries NO Deserialize derive (the
/// port module is read-only); the wire parses the local pair and
/// rebuilds the struct (missing keys are an ERROR — the fixture
/// typo guard).
#[derive(serde::Deserialize)]
struct EmptyTabCandidatePair {
    id: u64,
    has_zen_empty_tab: bool,
    pinned: bool,
}

/// The Q2638 initializeEmptyTab wiring — the scan for an existing
/// session-store empty tab: the «zen-empty-tab» attribute gate +
/// the !pinned gate (the && SHORT-CIRCUIT — a tab WITHOUT the
/// attribute is NEVER consulted for pinned, probe I6) + the
/// VERBATIM log «Found existing empty tab from session store!» +
/// the FIRST match WINS (the loop RETURNS — the tabs after it are
/// NOT visited, probe I7b); the CREATION fallback passes the url
/// «about:blank» + the six VERBATIM options (the port BUILDS the
/// object — the leg carries the url AND all six option values in
/// port-build order — the B115/B118 literal precedent; the
/// creation path does NOT log — probe I3b). The result: the
/// CHOSEN tab identity (the found tab's id OR the addTrustedTab
/// answer — both legs assign this._emptyTab host-side; the
/// B386 data-first convention).
pub(in crate::host::equivalence) fn wire_manager_getters_initialize_empty_tab(
    spec: &TraceSpec,
) -> Verdict {
    let pairs: Vec<EmptyTabCandidatePair> = serde_json::from_value(spec.call["tabs"].clone())
        .expect("the initialize_empty_tab traces carry the tabs table");
    let tabs: Vec<manager_getters::EmptyTabCandidate> = pairs
        .into_iter()
        .map(|pair| manager_getters::EmptyTabCandidate {
            id: pair.id,
            has_zen_empty_tab: pair.has_zen_empty_tab,
            pinned: pair.pinned,
        })
        .collect();
    let created_tab: u64 = serde_json::from_value(spec.call["created_tab"].clone())
        .expect("the initialize_empty_tab traces carry the created tab answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::initialize_empty_tab(
        &tabs,
        |message| {
            legs.borrow_mut().push(format!("log:{message}"));
        },
        |url, options| {
            legs.borrow_mut().push(format!(
                "add_trusted_tab:{url}:{}:{}:{}:{}:{}:{}",
                options.in_background,
                options.user_context_id,
                options.for_zen_empty_tab,
                options.skip_animation,
                options.skip_background_notify,
                options.bulk_ordered_open,
            ));
            created_tab
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES family — MANAGER-GETTERS slice 5 (INTEGRATION-63):
// --- the workspace-lookups + active-workspace + icon cluster of
// --- the ZenSpaceManager.mjs family (the Q2679-Q2704 run) — Q2679
// --- getWorkspaceFromId + Q2680 resolveWorkspaceFromCLIString +
// --- Q2681 getWorkspaces + Q2682 getWorkspacesForSessionStore +
// --- Q2701 isWorkspaceActive + Q2702 getActiveWorkspace + Q2703
// --- workspaceHasIcon + Q2704 getWorkspaceIcon. The slices 6+ stay
// --- for the family tail (lifecycle / containers / the remaining
// --- ports). ---

/// The workspace pair shape of the slice-5 wiring carriers — the
/// port structs carry NO serde derives (the port module is
/// read-only); the wire parses/serializes the local pairs (missing
/// keys are an ERROR — the fixture typo guard).
#[derive(serde::Deserialize, serde::Serialize)]
struct WorkspacePair {
    uuid: String,
    container_tab_id: usize,
}

/// The CLI-candidate pair shape of the Q2680 wiring carrier (the
/// WorkspacePair precedent — read-only port module).
#[derive(serde::Deserialize, serde::Serialize)]
struct CliCandidatePair {
    uuid: String,
    name: Option<String>,
}

/// The session-store row shape of the Q2682 wiring carrier
/// (Serialize-only — the OUTPUT side; the input rows ride the
/// WorkspacePair).
#[derive(serde::Serialize)]
struct SessionStoreRowPair {
    uuid: String,
    container_tab_id: usize,
    has_collapsed_pinned_tabs: Option<bool>,
}

/// The Q2679 getWorkspaceFromId wiring — the lookup by uuid: the
/// loader seam (getWorkspaces) fires ONCE inside the try/catch (the
/// leg witness); the find predicate is STRICT === equality (probe
/// P3c — case-sensitive); the no-match leg yields undefined
/// (Array.find) and the catch leg yields null — both falsy, folded
/// into None (probe P3b/P3d/P3e). Result: the workspace pair or
/// null.
pub(in crate::host::equivalence) fn wire_manager_getters_get_workspace_from_id(
    spec: &TraceSpec,
) -> Verdict {
    let id: String = serde_json::from_value(spec.call["id"].clone())
        .expect("the get_workspace_from_id traces carry the id");
    let load_throws: bool = serde_json::from_value(spec.call["load_throws"].clone())
        .expect("the get_workspace_from_id traces carry the thrown-state fact");
    let pairs: Vec<WorkspacePair> = serde_json::from_value(spec.call["workspaces"].clone())
        .expect("the get_workspace_from_id traces carry the workspaces table");
    let workspaces: Vec<crate::zen::spaces::Workspace> = pairs
        .into_iter()
        .map(|pair| crate::zen::spaces::Workspace {
            uuid: pair.uuid,
            container_tab_id: pair.container_tab_id,
        })
        .collect();
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::get_workspace_from_id(&id, || {
        legs.borrow_mut().push(String::from("load_workspaces"));
        if load_throws {
            Err(())
        } else {
            Ok(workspaces)
        }
    });
    let observed = legs.borrow().clone();
    let answer_json = answer.map(|workspace| WorkspacePair {
        uuid: workspace.uuid,
        container_tab_id: workspace.container_tab_id,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer_json)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2680 resolveWorkspaceFromCLIString wiring — the CLI-string
/// resolution: the falsy-value guard (for a string the ONLY falsy
/// value is «» — probe P4a; the loader NEVER fires); then inside
/// try/catch the loader with the lieToMe flag PASSED THROUGH (probe
/// P4h — the leg carries it) and the TWO-LEG find: uuid STRICT (P4b)
/// OR name case-folded BOTH sides (P4c/P4d; a uuid-less name falls
/// to the uuid leg — P4e); the no-match «|| null» and the catch leg
/// fold into None (P4f/P4g). Result: the candidate pair or null.
pub(in crate::host::equivalence) fn wire_manager_getters_resolve_workspace_from_clistring(
    spec: &TraceSpec,
) -> Verdict {
    let value: String = serde_json::from_value(spec.call["value"].clone())
        .expect("the resolve_workspace_from_clistring traces carry the value");
    let lie_to_me: bool = serde_json::from_value(spec.call["lie_to_me"].clone())
        .expect("the resolve_workspace_from_clistring traces carry the lieToMe fact");
    let load_throws: bool = serde_json::from_value(spec.call["load_throws"].clone())
        .expect("the resolve_workspace_from_clistring traces carry the thrown-state fact");
    let pairs: Vec<CliCandidatePair> = serde_json::from_value(spec.call["candidates"].clone())
        .expect("the resolve_workspace_from_clistring traces carry the candidates table");
    let candidates: Vec<manager_getters::CliWorkspaceCandidate> = pairs
        .into_iter()
        .map(|pair| manager_getters::CliWorkspaceCandidate {
            uuid: pair.uuid,
            name: pair.name,
        })
        .collect();
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::resolve_workspace_from_clistring(&value, lie_to_me, |lie| {
        legs.borrow_mut().push(format!("load_workspaces:{lie}"));
        if load_throws {
            Err(())
        } else {
            Ok(candidates)
        }
    });
    let observed = legs.borrow().clone();
    let answer_json = answer.map(|candidate| CliCandidatePair {
        uuid: candidate.uuid,
        name: candidate.name,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer_json)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2681 getWorkspaces wiring — the cache accessor: lieToMe
/// true → the ZenSessionStore import + getClonedSpaces() (the seam
/// — the leg fires; the import URL is host-side); false → the
/// spread copy [...this._workspaceCache] — the port's own to_vec
/// (NO leg — the copy is the port's substance). Result: the
/// workspace table.
pub(in crate::host::equivalence) fn wire_manager_getters_get_workspaces(
    spec: &TraceSpec,
) -> Verdict {
    let lie_to_me: bool = serde_json::from_value(spec.call["lie_to_me"].clone())
        .expect("the get_workspaces traces carry the lieToMe fact");
    let to_workspace = |pair: WorkspacePair| crate::zen::spaces::Workspace {
        uuid: pair.uuid,
        container_tab_id: pair.container_tab_id,
    };
    let cloned: Vec<crate::zen::spaces::Workspace> =
        serde_json::from_value::<Vec<WorkspacePair>>(spec.call["cloned_spaces"].clone())
            .expect("the get_workspaces traces carry the cloned spaces table")
            .into_iter()
            .map(to_workspace)
            .collect();
    let cache: Vec<crate::zen::spaces::Workspace> =
        serde_json::from_value::<Vec<WorkspacePair>>(spec.call["workspace_cache"].clone())
            .expect("the get_workspaces traces carry the workspace cache table")
            .into_iter()
            .map(to_workspace)
            .collect();
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::get_workspaces(
        lie_to_me,
        || {
            legs.borrow_mut().push(String::from("get_cloned_spaces"));
            cloned
        },
        &cache,
    );
    let observed = legs.borrow().clone();
    let answer_json: Vec<WorkspacePair> = answer
        .into_iter()
        .map(|workspace| WorkspacePair {
            uuid: workspace.uuid,
            container_tab_id: workspace.container_tab_id,
        })
        .collect();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer_json)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2682 getWorkspacesForSessionStore wiring — the
/// session-store serialization: the loader seam fires ONCE (the
/// getWorkspaces delegation — the leg witness); per space the
/// SPREAD COPY (the original untouched — probe P5f) + the element
/// lookup by uuid (the leg carries it) + WHEN the element exists
/// the hasCollapsedPinnedTabs augmentation (the Q2534 getter fact —
/// probe P6d; None = the property stays ABSENT — probe P5a/P5b);
/// iteration ORDER preserved (P5d); an empty cache yields []
/// (P5e). Result: the row table.
pub(in crate::host::equivalence) fn wire_manager_getters_get_workspaces_for_session_store(
    spec: &TraceSpec,
) -> Verdict {
    let workspaces: Vec<crate::zen::spaces::Workspace> =
        serde_json::from_value::<Vec<WorkspacePair>>(spec.call["spaces"].clone())
            .expect("the get_workspaces_for_session_store traces carry the spaces table")
            .into_iter()
            .map(|pair| crate::zen::spaces::Workspace {
                uuid: pair.uuid,
                container_tab_id: pair.container_tab_id,
            })
            .collect();
    let collapsed_flags: std::collections::BTreeMap<String, Option<bool>> =
        serde_json::from_value(spec.call["collapsed_flags"].clone())
            .expect("the get_workspaces_for_session_store traces carry the flags table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::get_workspaces_for_session_store(
        || {
            legs.borrow_mut().push(String::from("load_spaces"));
            workspaces
        },
        |uuid| {
            legs.borrow_mut()
                .push(format!("element_collapsed_flag:{uuid}"));
            collapsed_flags.get(uuid).copied().flatten()
        },
    );
    let observed = legs.borrow().clone();
    let answer_json: Vec<SessionStoreRowPair> = answer
        .into_iter()
        .map(|row| SessionStoreRowPair {
            uuid: row.uuid,
            container_tab_id: row.container_tab_id,
            has_collapsed_pinned_tabs: row.has_collapsed_pinned_tabs,
        })
        .collect();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer_json)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2701 isWorkspaceActive wiring — the STRICT uuid comparison
/// `workspace.uuid === this.activeWorkspace`: the undefined uuid
/// fails the comparison (is_some_and — the None leg answers FALSE
/// without reading the field). PURE. Result: the bool.
pub(in crate::host::equivalence) fn wire_manager_getters_is_workspace_active(
    spec: &TraceSpec,
) -> Verdict {
    let workspace_uuid: Option<String> = match &spec.call["workspace_uuid"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the is_workspace_active traces carry the workspace uuid"),
        ),
    };
    let active_workspace: String = serde_json::from_value(spec.call["active_workspace"].clone())
        .expect("the is_workspace_active traces carry the active workspace");
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        serde_json::json!(manager_getters::is_workspace_active(
            workspace_uuid.as_deref(),
            &active_workspace,
        )),
    )]))
}

/// The Q2702 getActiveWorkspace wiring — the PURE delegation to the
/// Q2678 cache lookup: the answer passes through unchanged (the
/// undefined/null cache answers included — probe P2); the leg
/// carries the single fire. Result: the handle or null.
pub(in crate::host::equivalence) fn wire_manager_getters_get_active_workspace(
    spec: &TraceSpec,
) -> Verdict {
    let cache_answer: Option<u64> = match &spec.call["cache_answer"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the get_active_workspace traces carry the cache answer"),
        ),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::get_active_workspace(|| {
        legs.borrow_mut()
            .push(String::from("get_active_workspace_from_cache"));
        cache_answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2703 workspaceHasIcon wiring — the icon-presence predicate
/// `workspace.icon && workspace.icon !== ""`: the undefined icon
/// falsy → the && SHORT-CIRCUITS; the empty string truthy BUT the
/// second operand fails (the empty string means NO icon). PURE.
/// Result: the bool.
pub(in crate::host::equivalence) fn wire_manager_getters_workspace_has_icon(
    spec: &TraceSpec,
) -> Verdict {
    let icon: Option<String> = match &spec.call["icon"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the workspace_has_icon traces carry the icon"),
        ),
    };
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        serde_json::json!(manager_getters::workspace_has_icon(icon.as_deref())),
    )]))
}

/// The Q2704 getWorkspaceIcon wiring — the icon getter: the Q2703
/// gate first (a present non-empty icon rides AS-IS — the grapheme
/// seam NEVER fires); otherwise the FIRST-GRAPHEME leg (the seam —
/// the leg carries the workspace name; it answers None when the
/// leg throws) and the CATCH leg Array.from(name)[0]?.toUpperCase()
/// — the first CODE POINT (Rust chars(); the «?.» yields None on
/// the empty name). Probes IV1-IV12. Result: the icon string or
/// null.
pub(in crate::host::equivalence) fn wire_manager_getters_get_workspace_icon(
    spec: &TraceSpec,
) -> Verdict {
    let icon: Option<String> = match &spec.call["icon"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the get_workspace_icon traces carry the icon"),
        ),
    };
    let name: String = serde_json::from_value(spec.call["name"].clone())
        .expect("the get_workspace_icon traces carry the workspace name");
    let grapheme_answer: Option<String> = match &spec.call["grapheme_answer"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the get_workspace_icon traces carry the grapheme answer"),
        ),
    };
    let workspace = crate::zen::spaces::WorkspaceIconInput {
        icon: icon.clone(),
        name: name.clone(),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::get_workspace_icon(&workspace, |workspace_name| {
        legs.borrow_mut()
            .push(format!("grapheme_segment_upper:{workspace_name}"));
        grapheme_answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES family — MANAGER-GETTERS slice 6 (INTEGRATION-64):
// --- the window-gates + animations cluster of the ZenSpaceManager.
// --- mjs family — Q2705 shouldShowContainers + Q2674
// --- isPrivateWindow + Q2691 shouldCloseWindow + Q2727
// --- finishSwitchAnimations + Q2729 _cancelSwipeAnimation. The
// --- slices 7+ stay for the family tail (lifecycle / containers /
// --- the remaining ports). ---

/// The Q2705 shouldShowContainers wiring — the containers gate:
/// the Q2675 sync-state getter AND the pref
/// «privacy.userContext.ui.enabled» (the key VERBATIM and lives IN
/// the port — the seam receives it and the leg carries the
/// forwarded key — the B115/B118 literal precedent); the &&
/// SHORT-CIRCUITS (a not-syncing window NEVER reads the pref).
/// Result: the bool.
pub(in crate::host::equivalence) fn wire_manager_getters_should_show_containers(
    spec: &TraceSpec,
) -> Verdict {
    let current_window_is_syncing: bool =
        serde_json::from_value(spec.call["current_window_is_syncing"].clone())
            .expect("the should_show_containers traces carry the sync fact");
    let pref_answer: bool = serde_json::from_value(spec.call["pref_answer"].clone())
        .expect("the should_show_containers traces carry the pref answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::should_show_containers(current_window_is_syncing, |key| {
        legs.borrow_mut().push(format!("get_bool_pref:{key}"));
        pref_answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2674 isPrivateWindow wiring — the FFI delegation:
/// PrivateBrowsingUtils.isWindowPrivate(window) — EXACTLY ONE call
/// per invocation; the answer passes through unchanged (probe P1 —
/// the bare leg fires; the window argument is host-side). Result:
/// the bool.
pub(in crate::host::equivalence) fn wire_manager_getters_is_private_window(
    spec: &TraceSpec,
) -> Verdict {
    let is_window_private_answer: bool =
        serde_json::from_value(spec.call["is_window_private_answer"].clone())
            .expect("the is_private_window traces carry the FFI answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::is_private_window(|| {
        legs.borrow_mut().push(String::from("is_window_private"));
        is_window_private_answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2691 shouldCloseWindow wiring — the THREE-leg disjunction
/// `!window.toolbar.visible || getBoolPref("browser.tabs."
/// "closeWindowWithLastTab") || (privateWindowOrDisabled &&
/// !isPrivateWindow)`: SHORT-CIRCUIT left-to-right (probe P5 — a
/// true leg blocks the rest: the pref is NEVER read when the
/// toolbar is hidden (ZERO reads); the compound leg is never built
/// when the pref is true); the pref key VERBATIM — the leg carries
/// it. Result: the bool.
pub(in crate::host::equivalence) fn wire_manager_getters_should_close_window(
    spec: &TraceSpec,
) -> Verdict {
    let window_toolbar_visible: bool =
        serde_json::from_value(spec.call["window_toolbar_visible"].clone())
            .expect("the should_close_window traces carry the toolbar fact");
    let pref_answer: bool = serde_json::from_value(spec.call["pref_answer"].clone())
        .expect("the should_close_window traces carry the pref answer");
    let private_window_or_disabled: bool =
        serde_json::from_value(spec.call["private_window_or_disabled"].clone())
            .expect("the should_close_window traces carry the pwo fact");
    let is_private_window: bool = serde_json::from_value(spec.call["is_private_window"].clone())
        .expect("the should_close_window traces carry the privacy fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::should_close_window(
        window_toolbar_visible,
        |key| {
            legs.borrow_mut().push(format!("get_bool_pref:{key}"));
            pref_answer
        },
        private_window_or_disabled,
        is_private_window,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2727 finishSwitchAnimations wiring — the forEach:
/// complete() per animation IN ORDER (the leg sequence pins the
/// walk); an empty list yields ZERO legs. The method returns
/// undefined → null (void precedent). Result: null.
pub(in crate::host::equivalence) fn wire_manager_getters_finish_switch_animations(
    spec: &TraceSpec,
) -> Verdict {
    let animations: Vec<u64> = serde_json::from_value(spec.call["animations"].clone())
        .expect("the finish_switch_animations traces carry the animations table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::finish_switch_animations(&animations, |handle| {
        legs.borrow_mut().push(format!("complete:{handle}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2729 _cancelSwipeAnimation wiring — the ONE dispatch:
/// `#animateTabs(getActiveWorkspaceFromCache(), true)` — the
/// active-workspace handle (the Q2678 chain — None = no cached
/// workspace, probe P2) + the VERBATIM cancel-direction literal
/// `true` (the ONLY argument — unconditional; the leg carries the
/// handle (or «null») AND the literal). NO return (the JS
/// statement). Result: null.
pub(in crate::host::equivalence) fn wire_manager_getters_cancel_swipe_animation(
    spec: &TraceSpec,
) -> Verdict {
    let cache_answer: Option<u64> = match &spec.call["cache_answer"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the cancel_swipe_animation traces carry the cache answer"),
        ),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::_cancel_swipe_animation(
        || {
            legs.borrow_mut()
                .push(String::from("get_active_workspace_from_cache"));
            cache_answer
        },
        |handle, direction| {
            legs.borrow_mut().push(match handle {
                Some(value) => format!("animate_tabs:{value}:{direction}"),
                None => format!("animate_tabs:null:{direction}"),
            });
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES family — MANAGER-GETTERS slice 6b (INTEGRATION-65):
// --- the lifecycle-entry + tab-move cluster of the
// --- ZenSpaceManager.mjs family — Q2724 changeWorkspaceWithID +
// --- Q2718 settleAdoptedTabs + Q2719 moveTabToWorkspace + Q2744
// --- _shouldChangeToTab + Q2735 setAnimatingBackground. The
// --- slices 7+ stay for the family tail (containers / the
// --- remaining ports). ---

/// The Q2724 changeWorkspaceWithId wiring — the TWO-LEG chain:
/// the lookup leg (getWorkspaceFromId — the leg carries the id)
/// then the switch leg (changeWorkspace — the answer passes
/// through — R generic; the `get_current_essentials_container<R>`
/// precedent). The variadic TAIL: forwarded as-is — the leg
/// carries the workspace value (or «null» — the id-not-found
/// case, probe P3: the value FLOWS THROUGH UNCHANGED) AND the
/// args form («(empty)» or the joined handles — the recorded call
/// sites pass no args). `async`/`await` models as the sequential
/// chain — the seam is synchronous (the `observer_function`
/// precedent). Result: the switch answer.
pub(in crate::host::equivalence) fn wire_manager_getters_change_workspace_with_id(
    spec: &TraceSpec,
) -> Verdict {
    let workspace_id: String = serde_json::from_value(spec.call["workspace_id"].clone())
        .expect("the change_workspace_with_id traces carry the workspace id");
    let args: Vec<u64> = serde_json::from_value(spec.call["args"].clone())
        .expect("the change_workspace_with_id traces carry the args tail");
    let lookup_answer: Option<u64> = match &spec.call["lookup_answer"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the change_workspace_with_id traces carry the lookup answer"),
        ),
    };
    let switch_answer: String = serde_json::from_value(spec.call["switch_answer"].clone())
        .expect("the change_workspace_with_id traces carry the switch answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::change_workspace_with_id(
        &workspace_id,
        &args,
        |id| {
            legs.borrow_mut()
                .push(format!("get_workspace_from_id:{id}"));
            lookup_answer
        },
        |workspace, tail| {
            let value = match workspace {
                Some(handle) => handle.to_string(),
                None => String::from("null"),
            };
            let args_form = if tail.is_empty() {
                String::from("(empty)")
            } else {
                format!(
                    "({})",
                    tail.iter()
                        .map(|handle| handle.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                )
            };
            legs.borrow_mut()
                .push(format!("change_workspace:{value}:{args_form}"));
            switch_answer.clone()
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2718 settleAdoptedTabs wiring — the snapshot-then-RESET
/// body: the field reset happens BEFORE the loop (mem::take — the
/// exact one-step model; the iteration runs over the SNAPSHOT: a
/// field mutation during the loop does NOT extend it — probe P2
/// witness). Per pair `(tab, spaceId)`: the predicate
/// `tab.isConnected && !tab.closing` — TWO host-side reads with
/// the SHORT-CIRCUIT in the port (the disconnected tab NEVER
/// reads `closing` — probe P2); the settleable pair delegates to
/// the adopt seam with the spaceId PASSED THROUGH unchanged (the
/// «aSpaceId = null» default at :1822 — probe P2; the leg
/// carries «null»). NO return (D2 — the JS statement). Result:
/// null.
pub(in crate::host::equivalence) fn wire_manager_getters_settle_adopted_tabs(
    spec: &TraceSpec,
) -> Verdict {
    let mut adopted: Vec<(u64, Option<String>)> =
        serde_json::from_value(spec.call["adopted"].clone())
            .expect("the settle_adopted_tabs traces carry the adopted pairs table");
    let connected: std::collections::BTreeMap<u64, bool> =
        serde_json::from_value::<Vec<(u64, bool)>>(spec.call["connected"].clone())
            .expect("the settle_adopted_tabs traces carry the connected table")
            .into_iter()
            .collect();
    let closing: std::collections::BTreeMap<u64, bool> =
        serde_json::from_value::<Vec<(u64, bool)>>(spec.call["closing"].clone())
            .expect("the settle_adopted_tabs traces carry the closing table")
            .into_iter()
            .collect();
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::settle_adopted_tabs(
        &mut adopted,
        |tab| {
            legs.borrow_mut().push(format!("is_connected:{tab}"));
            connected.get(&tab).copied().unwrap_or(false)
        },
        |tab| {
            legs.borrow_mut().push(format!("is_closing:{tab}"));
            closing.get(&tab).copied().unwrap_or(false)
        },
        |tab, space_id| {
            legs.borrow_mut().push(format!(
                "adopt_tab_into_space:{tab}:{}",
                space_id.as_deref().unwrap_or("null")
            ));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2719 moveTabToWorkspace wiring — the PURE delegation with
/// the single-element wrap: the seam receives EXACTLY `[tab]`
/// (length 1 — probe P3 witness; the leg carries the array
/// contents AND the id VERBATIM); the answer passes through (the
/// R generic — the Q2724 precedent; the callee Q2720 returns
/// `true` at :1911, but the port models NO assumption). Result:
/// the pass-through answer.
pub(in crate::host::equivalence) fn wire_manager_getters_move_tab_to_workspace(
    spec: &TraceSpec,
) -> Verdict {
    let tab: u64 = serde_json::from_value(spec.call["tab"].clone())
        .expect("the move_tab_to_workspace traces carry the tab handle");
    let workspace_id: String = serde_json::from_value(spec.call["workspace_id"].clone())
        .expect("the move_tab_to_workspace traces carry the workspace id");
    let answer: bool = serde_json::from_value(spec.call["answer"].clone())
        .expect("the move_tab_to_workspace traces carry the pass-through answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let observed_answer = manager_getters::move_tab_to_workspace(tab, &workspace_id, |tabs, id| {
        legs.borrow_mut().push(format!(
            "move_tabs_to_workspace:[{}]:{id}",
            tabs.iter()
                .map(|handle| handle.to_string())
                .collect::<Vec<_>>()
                .join(",")
        ));
        answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(observed_answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2744 _shouldChangeToTab wiring — the tab-change gate
/// `!(aTab?.pinned && aTab?.hasAttribute("pending")) &&
/// !aTab?.closing`: the optional chains resolve HOST-side (an
/// absent tab makes every leg falsy — documented wiring), so the
/// port carries the boolean core: the `&&` SHORT-CIRCUIT (pinned
/// falsy → the attribute seam NEVER runs — probe P1 witness) +
/// the VERBATIM attribute name `pending` in the seam call. PURE.
/// Result: the bool.
pub(in crate::host::equivalence) fn wire_manager_getters_should_change_to_tab(
    spec: &TraceSpec,
) -> Verdict {
    let pinned: bool = serde_json::from_value(spec.call["pinned"].clone())
        .expect("the should_change_to_tab traces carry the pinned fact");
    let closing: bool = serde_json::from_value(spec.call["closing"].clone())
        .expect("the should_change_to_tab traces carry the closing fact");
    let attribute_answer: bool = serde_json::from_value(spec.call["attribute_answer"].clone())
        .expect("the should_change_to_tab traces carry the attribute answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::_should_change_to_tab(pinned, closing, |name| {
        legs.borrow_mut().push(format!("has_attribute:{name}"));
        attribute_answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2735 setAnimatingBackground wiring — the flag setter: the
/// for-walk over the three elements (the JS list:
/// browserBackgroundElement / toolbarBackgroundElement /
/// gNavToolbox — host-side getters; the handles represent them)
/// gives EVERY element ONE `toggleAttribute` dispatch with the
/// SHARED value; the attribute literal «animating-background»
/// VERBATIM (the leg carries element + literal + value — the
/// sequence pins the walk). NO return (D2). Result: null.
pub(in crate::host::equivalence) fn wire_manager_getters_set_animating_background(
    spec: &TraceSpec,
) -> Verdict {
    let animating: bool = serde_json::from_value(spec.call["animating"].clone())
        .expect("the set_animating_background traces carry the animating fact");
    let elements: Vec<u64> = serde_json::from_value(spec.call["elements"].clone())
        .expect("the set_animating_background traces carry the elements table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::set_animating_background(animating, &elements, |element, name, value| {
        legs.borrow_mut()
            .push(format!("toggle_attribute:{element}:{name}:{value}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES family — MANAGER-GETTERS slice 7 (INTEGRATION-66):
// --- the tab-behaviour gates cluster of the ZenSpaceManager.mjs
// --- family — Q2751 fixCtrlTabBehavior + Q2694
// --- handleTabBeforeRemove + Q2764 changeToEmptyTab + Q2770
// --- findTabToBlur. The slices 8+ stay for the family tail
// --- (containers / the remaining ports). ---

/// The Q2751 fixCtrlTabBehavior wiring — the ctrl-tab fixer:
/// the ambient ctrlTab module's TWO FFI legs — `ctrlTab.uninit()`
/// FIRST, `ctrlTab.readPref()` SECOND (probe P4 witness: the leg
/// sequence pins the walk; the source comment «Intentionally keep
/// it as async!» marks the ASYNCNESS as the call-site wrapper's
/// business — the legs themselves are plain synchronous calls).
/// The legs fire bare (the module is ambient). NO return (D2).
/// Result: null.
pub(in crate::host::equivalence) fn wire_manager_getters_fix_ctrl_tab_behavior(
    spec: &TraceSpec,
) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::fix_ctrl_tab_behavior(
        || {
            legs.borrow_mut().push(String::from("uninit"));
        },
        || {
            legs.borrow_mut().push(String::from("read_pref"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2694 handleTabBeforeRemove wiring — the before-remove
/// tab handler: the guard `!workspaceEnabled || !_isClosingWindow`
/// — when it trips the early return fires and the getElementById
/// and doCommand seams NEVER run (probe P1 witness); the
/// VERBATIM id «cmd_closeWindow» lives in the port (the leg
/// carries the forwarded id); the null-chain edge becomes the
/// Option guard (None → doCommand skipped — the host
/// guarantees presence; documented wiring; no panic). NO return
/// (D2). Result: null.
pub(in crate::host::equivalence) fn wire_manager_getters_handle_tab_before_remove(
    spec: &TraceSpec,
) -> Verdict {
    let workspace_enabled: bool = serde_json::from_value(spec.call["workspace_enabled"].clone())
        .expect("the handle_tab_before_remove traces carry the enabled fact");
    let is_closing_window: bool = serde_json::from_value(spec.call["is_closing_window"].clone())
        .expect("the handle_tab_before_remove traces carry the window fact");
    let element_answer: Option<u64> = match &spec.call["element_answer"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the handle_tab_before_remove traces carry the element answer"),
        ),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::handle_tab_before_remove(
        workspace_enabled,
        is_closing_window,
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            element_answer
        },
        |element| {
            legs.borrow_mut().push(format!("do_command:{element}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2764 changeToEmptyTab wiring — the empty-tab flag
/// setter: the read `selectedTab.hasAttribute("zen-empty-tab")`
/// (the VERBATIM literal — the leg carries it) answers isEmpty;
/// BOTH writes carry the SHARED value (the literal «zen-
/// has-empty-tab» VERBATIM x2 — the legs carry it; the read →
/// sidebar-toggle → documentElement-set ORDER pins the walk); NO
/// short-circuit — all three legs fire. NO return (D2). Result:
/// null.
pub(in crate::host::equivalence) fn wire_manager_getters_change_to_empty_tab(
    spec: &TraceSpec,
) -> Verdict {
    let attribute_answer: bool = serde_json::from_value(spec.call["attribute_answer"].clone())
        .expect("the change_to_empty_tab traces carry the attribute answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::change_to_empty_tab(
        |name| {
            legs.borrow_mut().push(format!("has_attribute:{name}"));
            attribute_answer
        },
        |name, value| {
            legs.borrow_mut()
                .push(format!("toggle_sidebar_attribute:{name}:{value}"));
        },
        |name, value| {
            legs.borrow_mut()
                .push(format!("set_document_element_attribute:{name}:{value}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2770 findTabToBlur wiring — the blur-target finder: the
/// chain `(!tab || !shouldChange(tab) || !tabs.includes(tab)) &&
/// emptyTab` — the || SHORT-CIRCUITS at the first truthy leg (the
/// absent tab alone satisfies it — ZERO legs); the falsy right
/// operand keeps the ORIGINAL tab; the answer is the empty tab
/// (Some) or the original tab. Result: the handle or null.
pub(in crate::host::equivalence) fn wire_manager_getters_find_tab_to_blur(
    spec: &TraceSpec,
) -> Verdict {
    let tab: Option<u64> = match &spec.call["tab"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the find_tab_to_blur traces carry the tab handle"),
        ),
    };
    let should_change_answer: bool =
        serde_json::from_value(spec.call["should_change_answer"].clone())
            .expect("the find_tab_to_blur traces carry the should_change answer");
    let tabs_contains_answer: bool =
        serde_json::from_value(spec.call["tabs_contains_answer"].clone())
            .expect("the find_tab_to_blur traces carry the tabs_contains answer");
    let empty_tab: Option<u64> = match &spec.call["empty_tab"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the find_tab_to_blur traces carry the empty tab handle"),
        ),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::find_tab_to_blur(
        tab,
        |handle| {
            legs.borrow_mut().push(format!("should_change:{handle}"));
            should_change_answer
        },
        |handle| {
            legs.borrow_mut().push(format!("tabs_contains:{handle}"));
            tabs_contains_answer
        },
        empty_tab,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES family — MANAGER-GETTERS slice 8 (INTEGRATION-67):
// --- the containers cluster of the ZenSpaceManager.mjs family —
// --- Q2784 pinnedTabCount + Q2757 updateAllTabsContainers + Q2740
// --- _fixIndicatorsNames + Q2758 allPinnedContainers. The slices
// --- 9+ stay for the family tail (the remaining ports). ---

/// The Q2784 pinnedTabCount wiring — the container children
/// getter: `pinnedTabsContainer.children.length - 1` — the
/// children length is the host-side read (the container resolves
/// host-side); the port carries the `- 1` arithmetic: the JS
/// NUMBER domain keeps the negative edge (length 0 → -1 — probe
/// P3; NOT usize — the i64 output models the JS number). PURE —
/// zero legs. Result: the i64 count.
pub(in crate::host::equivalence) fn wire_manager_getters_pinned_tab_count(
    spec: &TraceSpec,
) -> Verdict {
    let children_length: usize = serde_json::from_value(spec.call["children_length"].clone())
        .expect("the pinned_tab_count traces carry the children length");
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        serde_json::json!(manager_getters::pinned_tab_count(children_length)),
    )]))
}

/// The Q2757 updateAllTabsContainers wiring — the resize
/// dispatch: `onPinnedTabsResize(#allPinnedContainers().map(c =>
/// ({ target: c })), forAnimation)` — the #allPinnedContainers
/// read AND the per-container `{ target }` wrappers resolve
/// HOST-side (the port receives the resolved slice — the leg
/// carries the bracket form AND the animation flag). NO return
/// (D2). Result: null.
pub(in crate::host::equivalence) fn wire_manager_getters_update_all_tabs_containers(
    spec: &TraceSpec,
) -> Verdict {
    let containers: Vec<u64> = serde_json::from_value(spec.call["containers"].clone())
        .expect("the update_all_tabs_containers traces carry the containers table");
    let for_animation: bool = serde_json::from_value(spec.call["for_animation"].clone())
        .expect("the update_all_tabs_containers traces carry the animation fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::update_all_tabs_containers(&containers, for_animation, |slice, animation| {
        legs.borrow_mut().push(format!(
            "on_pinned_tabs_resize:[{}]:{animation}",
            slice
                .iter()
                .map(|handle| handle.to_string())
                .collect::<Vec<_>>()
                .join(",")
        ));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2740 _fixIndicatorsNames wiring — the indicator refresh:
/// per workspace the element seam (the Q2647 family — the leg
/// carries the uuid) then the `?.` indicator read (and_then —
/// SHORT-CIRCUITS on None: the indicator seam NEVER runs for an
/// absent element — probe P2/P3); the UPDATE is UNCONDITIONAL
/// (probe P13 — the leg carries the uuid AND the indicator or
/// «null»). NO return (D2). Result: null.
pub(in crate::host::equivalence) fn wire_manager_getters_fix_indicators_names(
    spec: &TraceSpec,
) -> Verdict {
    let pairs: Vec<WorkspacePair> = serde_json::from_value(spec.call["workspaces"].clone())
        .expect("the fix_indicators_names traces carry the workspaces table");
    let workspaces: Vec<crate::zen::spaces::Workspace> = pairs
        .into_iter()
        .map(|pair| crate::zen::spaces::Workspace {
            uuid: pair.uuid,
            container_tab_id: pair.container_tab_id,
        })
        .collect();
    let element_answers: std::collections::BTreeMap<String, Option<u64>> =
        serde_json::from_value(spec.call["element_answers"].clone())
            .expect("the fix_indicators_names traces carry the element table");
    let indicator_answers: std::collections::BTreeMap<u64, Option<u64>> =
        serde_json::from_value::<Vec<(u64, Option<u64>)>>(spec.call["indicator_answers"].clone())
            .expect("the fix_indicators_names traces carry the indicator table")
            .into_iter()
            .collect();
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::_fix_indicators_names(
        &workspaces,
        |uuid| {
            legs.borrow_mut().push(format!("workspace_element:{uuid}"));
            element_answers.get(uuid).copied().flatten()
        },
        |element| {
            legs.borrow_mut().push(format!("indicator_of:{element}"));
            indicator_answers.get(&element).copied().flatten()
        },
        |workspace, indicator| {
            legs.borrow_mut().push(format!(
                "update_workspace_indicator:{}:{}",
                workspace.uuid,
                indicator
                    .map(|handle| handle.to_string())
                    .unwrap_or_else(|| String::from("null"))
            ));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2758 allPinnedContainers wiring — the container
/// collector: per workspace the element seam (the leg carries the
/// uuid) then the `?.` pinnedTabsContainer read (and_then —
/// SHORT-CIRCUITS on None — probe P2); the TRUTHINESS skip (an
/// absent container is NOT pushed); the EMPTY list yields the
/// UNCONDITIONAL fallback — the field value rides VERBATIM
/// (null INCLUDED — probe P6/P7). Result: the container table.
pub(in crate::host::equivalence) fn wire_manager_getters_all_pinned_containers(
    spec: &TraceSpec,
) -> Verdict {
    let pairs: Vec<WorkspacePair> = serde_json::from_value(spec.call["workspaces"].clone())
        .expect("the all_pinned_containers traces carry the workspaces table");
    let workspaces: Vec<crate::zen::spaces::Workspace> = pairs
        .into_iter()
        .map(|pair| crate::zen::spaces::Workspace {
            uuid: pair.uuid,
            container_tab_id: pair.container_tab_id,
        })
        .collect();
    let element_answers: std::collections::BTreeMap<String, Option<u64>> =
        serde_json::from_value(spec.call["element_answers"].clone())
            .expect("the all_pinned_containers traces carry the element table");
    let container_answers: std::collections::BTreeMap<u64, Option<u64>> =
        serde_json::from_value::<Vec<(u64, Option<u64>)>>(spec.call["container_answers"].clone())
            .expect("the all_pinned_containers traces carry the container table")
            .into_iter()
            .collect();
    let pinned_tabs_container: Option<u64> = match &spec.call["pinned_tabs_container"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the all_pinned_containers traces carry the fallback handle"),
        ),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::all_pinned_containers(
        &workspaces,
        |uuid| {
            legs.borrow_mut().push(format!("workspace_element:{uuid}"));
            element_answers.get(uuid).copied().flatten()
        },
        |element| {
            legs.borrow_mut()
                .push(format!("pinned_tabs_container_of:{element}"));
            container_answers.get(&element).copied().flatten()
        },
        pinned_tabs_container,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES family — MANAGER-GETTERS slice 9 (INTEGRATION-68):
// --- the lifecycle cluster of the ZenSpaceManager.mjs family —
// --- Q2714 deleteWorkspaceOwnedTabs + Q2715 unloadWorkspace +
// --- Q2716 unloadAllOtherWorkspaces + Q2699 saveWorkspace. The
// --- slices 10+ stay for the family tail (the remaining ports). ---

/// The Q2714 deleteWorkspaceOwnedTabs wiring — the owned-tab
/// remover: per tab the VERBATIM attribute chain (the get / has
/// legs carry the tab handle AND the VERBATIM attribute name —
/// the && short-circuit per operand pins the leg sequence — the
/// P2/P4 witnesses); the remove seam fires EXACTLY ONCE,
/// UNCONDITIONALLY — the empty filtered list still rides (the
/// bracket form; the options literal closeWindowWithLastTab:
/// false lives HOST-side — probe P1b). NO return (D2). Result:
/// null.
pub(in crate::host::equivalence) fn wire_manager_getters_delete_workspace_owned_tabs(
    spec: &TraceSpec,
) -> Verdict {
    let tabs: Vec<u64> = serde_json::from_value(spec.call["all_stored_tabs"].clone())
        .expect("the delete_workspace_owned_tabs traces carry the tab table");
    let workspace_id: String = serde_json::from_value(spec.call["workspace_id"].clone())
        .expect("the delete_workspace_owned_tabs traces carry the workspace id");
    let ws_answers: std::collections::BTreeMap<u64, Option<String>> =
        serde_json::from_value(spec.call["ws_answers"].clone())
            .expect("the delete_workspace_owned_tabs traces carry the workspace answer table");
    let attr_answers: std::collections::BTreeMap<(u64, String), bool> =
        serde_json::from_value::<Vec<(u64, String, bool)>>(spec.call["attr_answers"].clone())
            .expect("the delete_workspace_owned_tabs traces carry the attribute table")
            .into_iter()
            .map(|(tab, name, value)| ((tab, name), value))
            .collect();
    let group_answers: std::collections::BTreeMap<u64, bool> =
        serde_json::from_value::<Vec<(u64, bool)>>(spec.call["group_answers"].clone())
            .expect("the delete_workspace_owned_tabs traces carry the group table")
            .into_iter()
            .collect();
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::delete_workspace_owned_tabs(
        &tabs,
        &workspace_id,
        |tab, name| {
            legs.borrow_mut()
                .push(format!("get_attribute:{tab}:{name}"));
            ws_answers.get(&tab).cloned().flatten()
        },
        |tab, name| {
            legs.borrow_mut()
                .push(format!("has_attribute:{tab}:{name}"));
            *attr_answers
                .get(&(tab, name.to_string()))
                .expect("the attribute table covers every read the port makes")
        },
        |tab| {
            legs.borrow_mut().push(format!("has_group:{tab}"));
            *group_answers
                .get(&tab)
                .expect("the group table covers every read the port makes")
        },
        |slice| {
            legs.borrow_mut().push(format!(
                "remove_tabs:[{}]",
                slice
                    .iter()
                    .map(|handle| handle.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2715 unloadWorkspace wiring — the workspace-tab unloader:
/// the MIRROR «===» filter over the 3 negative VERBATIM attributes
/// (the leg order pins the &&-chain — W6); the EARLY return on an
/// empty filtered list (W4 — the ABSENCE of the log and FFI legs
/// IS the witness); the log delegation rides the Q2635 log port
/// (the console leg carries the payload joined by «|» — the
/// can_debug gate lives IN the port); the explicitUnloadTabs leg
/// carries the bracket form of the survivor slice. NO return (D2).
/// Result: null.
pub(in crate::host::equivalence) fn wire_manager_getters_unload_workspace(
    spec: &TraceSpec,
) -> Verdict {
    let tabs: Vec<u64> = serde_json::from_value(spec.call["all_stored_tabs"].clone())
        .expect("the unload_workspace traces carry the tab table");
    let workspace_id: String = serde_json::from_value(spec.call["workspace_id"].clone())
        .expect("the unload_workspace traces carry the workspace id");
    let ws_answers: std::collections::BTreeMap<u64, Option<String>> =
        serde_json::from_value(spec.call["ws_answers"].clone())
            .expect("the unload_workspace traces carry the workspace answer table");
    let attr_answers: std::collections::BTreeMap<(u64, String), bool> =
        serde_json::from_value::<Vec<(u64, String, bool)>>(spec.call["attr_answers"].clone())
            .expect("the unload_workspace traces carry the attribute table")
            .into_iter()
            .map(|(tab, name, value)| ((tab, name), value))
            .collect();
    let can_debug: bool = serde_json::from_value(spec.call["can_debug"].clone())
        .expect("the unload_workspace traces carry the debug fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::unload_workspace(
        &tabs,
        &workspace_id,
        |tab, name| {
            legs.borrow_mut()
                .push(format!("get_attribute:{tab}:{name}"));
            ws_answers.get(&tab).cloned().flatten()
        },
        |tab, name| {
            legs.borrow_mut()
                .push(format!("has_attribute:{tab}:{name}"));
            *attr_answers
                .get(&(tab, name.to_string()))
                .expect("the attribute table covers every read the port makes")
        },
        |slice| {
            legs.borrow_mut().push(format!(
                "explicit_unload_tabs:[{}]",
                slice
                    .iter()
                    .map(|handle| handle.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        },
        can_debug,
        |payload| {
            legs.borrow_mut()
                .push(format!("console_debug:{}", payload.join("|")));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2716 unloadAllOtherWorkspaces wiring — the OTHER-workspaces
/// unloader: the MIRROR «!==» filter (the attribute-less tab PASSES
/// — probe O1; the leg order pins the &&-chain — O6); the FFI call
/// is UNCONDITIONAL — the empty list still rides (O3 — the W4
/// contrast: the leg IS the witness); NO log leg. NO return (D2).
/// Result: null.
pub(in crate::host::equivalence) fn wire_manager_getters_unload_all_other_workspaces(
    spec: &TraceSpec,
) -> Verdict {
    let tabs: Vec<u64> = serde_json::from_value(spec.call["all_stored_tabs"].clone())
        .expect("the unload_all_other_workspaces traces carry the tab table");
    let workspace_id: String = serde_json::from_value(spec.call["workspace_id"].clone())
        .expect("the unload_all_other_workspaces traces carry the workspace id");
    let ws_answers: std::collections::BTreeMap<u64, Option<String>> =
        serde_json::from_value(spec.call["ws_answers"].clone())
            .expect("the unload_all_other_workspaces traces carry the workspace answer table");
    let attr_answers: std::collections::BTreeMap<(u64, String), bool> =
        serde_json::from_value::<Vec<(u64, String, bool)>>(spec.call["attr_answers"].clone())
            .expect("the unload_all_other_workspaces traces carry the attribute table")
            .into_iter()
            .map(|(tab, name, value)| ((tab, name), value))
            .collect();
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::unload_all_other_workspaces(
        &tabs,
        &workspace_id,
        |tab, name| {
            legs.borrow_mut()
                .push(format!("get_attribute:{tab}:{name}"));
            ws_answers.get(&tab).cloned().flatten()
        },
        |tab, name| {
            legs.borrow_mut()
                .push(format!("has_attribute:{tab}:{name}"));
            *attr_answers
                .get(&(tab, name.to_string()))
                .expect("the attribute table covers every read the port makes")
        },
        |slice| {
            legs.borrow_mut().push(format!(
                "explicit_unload_tabs:[{}]",
                slice
                    .iter()
                    .map(|handle| handle.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The local workspace-cache entry pair — the Q2699 save_workspace
/// carrier (the B380/B383 precedent: the entry is OPAQUE to the
/// port; the wire picks the concrete u64 instantiation — the
/// fixture typo guard: a missing key is an ERROR).
#[derive(serde::Deserialize)]
struct WorkspaceEntryPair {
    uuid: String,
    entry: u64,
}

/// The Q2699 saveWorkspace wiring — the workspace-cache save with
/// insert-position options: the GUARD-FIRST leg (private → NO
/// mutation, NO propagate — P1; the ABSENT propagate leg IS the
/// witness); the falsy gate on the insert ids (None AND the empty
/// string both model absent — P7); the FOUR-branch priority
/// (REPLACE-in-place FIRST, then insert-BEFORE, then insert-AFTER
/// at after+1, then push — P6/P9/P12). The observables: the result
/// (null — the port is void) + the FINAL caller-owned cache (the
/// field_final wrapper — the invalidate Q2497 precedent; the value
/// shape: the [[uuid, entry], ...] pair list) + the propagate leg
/// (fires exactly once, only when the guard passed — P10). Result:
/// null.
pub(in crate::host::equivalence) fn wire_manager_getters_save_workspace(
    spec: &TraceSpec,
) -> Verdict {
    let workspace_data: WorkspaceEntryPair =
        serde_json::from_value(spec.call["workspace_data"].clone())
            .expect("the save_workspace traces carry the workspace data pair");
    let insert_after_id: Option<String> =
        serde_json::from_value(spec.call["insert_after_id"].clone())
            .expect("the save_workspace traces carry the insert-after id (null = absent)");
    let insert_before_id: Option<String> =
        serde_json::from_value(spec.call["insert_before_id"].clone())
            .expect("the save_workspace traces carry the insert-before id (null = absent)");
    let private_window_or_disabled: bool =
        serde_json::from_value(spec.call["private_window_or_disabled"].clone())
            .expect("the save_workspace traces carry the private guard fact");
    let mut workspaces: Vec<(String, u64)> =
        serde_json::from_value(spec.call["workspaces"].clone())
            .expect("the save_workspace traces carry the workspace cache");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::save_workspace(
        (workspace_data.uuid, workspace_data.entry),
        insert_after_id.as_deref(),
        insert_before_id.as_deref(),
        private_window_or_disabled,
        &mut workspaces,
        || {
            legs.borrow_mut()
                .push(String::from("propagate_workspace_data"));
        },
    );
    let actual = Value::Array(
        workspaces
            .iter()
            .map(|(uuid, entry)| serde_json::json!([uuid, entry]))
            .collect(),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        field_final_delta(spec.expected.field_final.as_ref(), actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES family — MANAGER-GETTERS slice 10 (INTEGRATION-69):
// --- the element-generation cluster of the ZenSpaceManager.mjs
// --- family — Q2654 createWorkspaceElement + Q2655
// --- createWorkspaceTabsSection + Q2689 handleInitialTab. The
// --- slices 11+ stay for the family tail (the remaining ports). ---

/// The Q2654 createWorkspaceElement wiring — the workspace
/// element creation: the create_xul_element leg carries the
/// VERBATIM tag (probe P1a); the set_id leg carries the wrapper
/// handle AND the uuid; the set_active leg fires ONLY under the
/// STRICT comparison (P1b — on a mismatch or a null active the
/// attribute stays ABSENT, NOT false — P1c/P1d; the «» === «»
/// pair IS a match — P1e). The wire mints the wrapper handle
/// (42 — the fixture pins it). Result: the wrapper handle.
pub(in crate::host::equivalence) fn wire_manager_getters_create_workspace_element(
    spec: &TraceSpec,
) -> Verdict {
    let workspace_uuid: String = serde_json::from_value(spec.call["workspace_uuid"].clone())
        .expect("the create_workspace_element traces carry the workspace uuid");
    let active_workspace: Option<String> = serde_json::from_value(
        spec.call["active_workspace"].clone(),
    )
    .expect("the create_workspace_element traces carry the active workspace (null = absent)");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::create_workspace_element(
        &workspace_uuid,
        active_workspace.as_deref(),
        |tag| {
            legs.borrow_mut().push(format!("create_xul_element:{tag}"));
            42
        },
        |wrapper, uuid| {
            legs.borrow_mut().push(format!("set_id:{wrapper}:{uuid}"));
        },
        |wrapper| {
            legs.borrow_mut().push(format!("set_active:{wrapper}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2655 createWorkspaceTabsSection wiring — the tabs-section
/// creation: the delegated element creation (the P6a id/active
/// legs apply); the get_arrowscrollbox leg carries the VERBATIM
/// selector WITHOUT the hash (P2b — contrast the Q2543
/// querySelector); the append_child leg carries the box AND the
/// wrapper; the organize_tabs leg carries the uuid, the wrapper
/// AND the bracket tab form (the NULL tabs ride the DEFAULT []
/// — P2c); the check_pins_existence leg closes the P2a order.
/// The wire mints the wrapper handle (42) and the box handle
/// (31). NO return (D2). Result: null.
pub(in crate::host::equivalence) fn wire_manager_getters_create_workspace_tabs_section(
    spec: &TraceSpec,
) -> Verdict {
    let workspace_uuid: String = serde_json::from_value(spec.call["workspace_uuid"].clone())
        .expect("the create_workspace_tabs_section traces carry the workspace uuid");
    let active_workspace: Option<String> = serde_json::from_value(
        spec.call["active_workspace"].clone(),
    )
    .expect("the create_workspace_tabs_section traces carry the active workspace (null = absent)");
    let tabs: Option<Vec<u64>> = serde_json::from_value(spec.call["tabs"].clone()).expect(
        "the create_workspace_tabs_section traces carry the tabs table (null = the default)",
    );
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::create_workspace_tabs_section(
        &workspace_uuid,
        active_workspace.as_deref(),
        tabs.as_deref(),
        |tag| {
            legs.borrow_mut().push(format!("create_xul_element:{tag}"));
            42
        },
        |wrapper, uuid| {
            legs.borrow_mut().push(format!("set_id:{wrapper}:{uuid}"));
        },
        |wrapper| {
            legs.borrow_mut().push(format!("set_active:{wrapper}"));
        },
        |selector| {
            legs.borrow_mut()
                .push(format!("get_arrowscrollbox:{selector}"));
            31
        },
        |box_handle, wrapper| {
            legs.borrow_mut()
                .push(format!("append_child:{box_handle}:{wrapper}"));
        },
        |uuid, wrapper, tab_slice| {
            legs.borrow_mut().push(format!(
                "organize_tabs:{uuid}:{wrapper}:{}",
                if tab_slice.is_empty() {
                    String::from("[]")
                } else {
                    format!(
                        "[{}]",
                        tab_slice
                            .iter()
                            .map(|handle| handle.to_string())
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                }
            ));
        },
        |wrapper| {
            legs.borrow_mut()
                .push(format!("check_pins_existence:{wrapper}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2689 handleInitialTab wiring — the initial-tab marking:
/// the DISJUNCTION guard (testingEnabled || !workspaceEnabled →
/// the early return — the ABSENCE of every store leg IS the
/// witness — P5a/P5b); the isEmpty leg fires the mark + the
/// store (P5c); the else leg fires the store + the property
/// write — the leg carries the FALSY value as-is (the P5d/P5e
/// quirk — the field receives the falsy value). NO return (D2).
/// Result: null.
pub(in crate::host::equivalence) fn wire_manager_getters_handle_initial_tab(
    spec: &TraceSpec,
) -> Verdict {
    let tab: u64 = serde_json::from_value(spec.call["tab"].clone())
        .expect("the handle_initial_tab traces carry the tab handle");
    let is_empty: bool = serde_json::from_value(spec.call["is_empty"].clone())
        .expect("the handle_initial_tab traces carry the empty fact");
    let testing_enabled: bool = serde_json::from_value(spec.call["testing_enabled"].clone())
        .expect("the handle_initial_tab traces carry the testing fact");
    let workspace_enabled: bool = serde_json::from_value(spec.call["workspace_enabled"].clone())
        .expect("the handle_initial_tab traces carry the workspace fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::handle_initial_tab(
        tab,
        is_empty,
        testing_enabled,
        workspace_enabled,
        |handle| {
            legs.borrow_mut()
                .push(format!("mark_for_replacement:{handle}"));
        },
        |handle| {
            legs.borrow_mut()
                .push(format!("set_tab_to_remove_for_empty:{handle}"));
        },
        |handle| {
            legs.borrow_mut().push(format!("set_initial_tab:{handle}"));
        },
        |handle, value| {
            legs.borrow_mut()
                .push(format!("set_very_possibly_empty:{handle}:{value}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES family — MANAGER-GETTERS slice 11 (INTEGRATION-70):
// --- the tab-visibility cluster of the ZenSpaceManager.mjs family —
// --- Q2747 _shouldShowTab + Q2745 shouldShowTabInCurrentWorkspace +
// --- Q2710 unpinnedTabsInWorkspace + Q2780 tabsInContainers. The
// --- slices 12+ stay for the family tail (the remaining ports). ---

/// The _shouldShowTab call-fact carrier — the Q2747/Q2745 shared
/// call shape (the two ports take the SAME table; the wire-local
/// struct keeps the fixture typo guard — a missing key is an
/// ERROR, the WorkspacePair precedent).
#[derive(serde::Deserialize)]
struct ShouldShowTabCallFacts {
    tab: u64,
    workspace_uuid: String,
    container_id: Option<String>,
    is_essential: bool,
    tab_workspace_id: Option<String>,
    tab_context_id: Option<String>,
    is_glance_tab: bool,
    is_closing: bool,
    container_specific_essentials: bool,
    container_tab_ids: Vec<i64>,
}

/// The Q2747 _shouldShowTab wiring — the tab-visibility decision:
/// the ONLY seam is move_tab_to_workspace (the DATA-FIRST leg
/// carries the tab handle AND the uuid — the absence of the leg
/// IS the no-seam witness, probe P11/P12); every other input is
/// host-extracted (the DOM reads ride host-side). Result: the
/// bool decision.
pub(in crate::host::equivalence) fn wire_manager_getters_should_show_tab(
    spec: &TraceSpec,
) -> Verdict {
    let facts: ShouldShowTabCallFacts = serde_json::from_value(spec.call.clone())
        .expect("the _should_show_tab traces carry the call fact table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::_should_show_tab(
        facts.tab,
        &facts.workspace_uuid,
        facts.container_id.as_deref(),
        facts.is_essential,
        facts.tab_workspace_id.as_deref(),
        facts.tab_context_id.as_deref(),
        facts.is_glance_tab,
        facts.is_closing,
        facts.container_specific_essentials,
        &facts.container_tab_ids,
        |handle, uuid| {
            legs.borrow_mut()
                .push(format!("move_tab_to_workspace:{handle}:{uuid}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2745 shouldShowTabInCurrentWorkspace wiring — the async
/// wrapper: the cache current-workspace read is host-side (the
/// facts arrive as uuid/containerId); the DIRECT delegate call
/// into _shouldShowTab — the wire shape is the Q2747 twin (the
/// same fact table, the same single seam). Result: the bool
/// decision.
pub(in crate::host::equivalence) fn wire_manager_getters_should_show_tab_in_current_workspace(
    spec: &TraceSpec,
) -> Verdict {
    let facts: ShouldShowTabCallFacts = serde_json::from_value(spec.call.clone())
        .expect("the should_show_tab_in_current_workspace traces carry the call fact table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::should_show_tab_in_current_workspace(
        facts.tab,
        &facts.workspace_uuid,
        facts.container_id.as_deref(),
        facts.is_essential,
        facts.tab_workspace_id.as_deref(),
        facts.tab_context_id.as_deref(),
        facts.is_glance_tab,
        facts.is_closing,
        facts.container_specific_essentials,
        &facts.container_tab_ids,
        |handle, uuid| {
            legs.borrow_mut()
                .push(format!("move_tab_to_workspace:{handle}:{uuid}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The workspace-tab fact pair — the Q2710/Q2780 carrier (the
/// WorkspaceTabFacts port struct carries NO Deserialize derive —
/// the port module is read-only; the wire parses the local pair
/// and rebuilds the struct — a missing key is an ERROR, the
/// fixture typo guard).
#[derive(serde::Deserialize)]
struct TabFactsPair {
    id: u64,
    zen_workspace_id: Option<String>,
    visible: bool,
    pinned: bool,
}

/// The fact-pair → port-facts conversion (the TabFactsPair
/// carrier — the b67 Workspace rebuild precedent).
fn tab_facts_pair_to_port(pair: &TabFactsPair) -> manager_getters::WorkspaceTabFacts {
    manager_getters::WorkspaceTabFacts {
        id: pair.id,
        zen_workspace_id: pair.zen_workspace_id.clone(),
        visible: pair.visible,
        pinned: pair.pinned,
    }
}

/// The space-container pair — the Q2710 carrier (the
/// SpaceContainers port struct rebuild — the TabFactsPair
/// precedent).
#[derive(serde::Deserialize)]
struct SpaceContainersPair {
    pinned_tabs_container: Option<u64>,
    tabs_container: Option<u64>,
}

/// The Q2710 unpinnedTabsInWorkspace wiring — the source
/// selection: the workspace_containers leg carries the workspace
/// id; the PRESENT element rides the containers seam — the leg
/// carries the bracket handle form (PINNED FIRST — V1a; a null
/// handle rides VERBATIM); the ABSENT element rides the bare
/// all_stored_tabs leg. The THREE-predicate filter is the
/// port's own logic. Result: the survivor id table.
pub(in crate::host::equivalence) fn wire_manager_getters_unpinned_tabs_in_workspace(
    spec: &TraceSpec,
) -> Verdict {
    let workspace_id: String = serde_json::from_value(spec.call["workspace_id"].clone())
        .expect("the unpinned_tabs_in_workspace traces carry the workspace id");
    let containers: Option<SpaceContainersPair> =
        serde_json::from_value(spec.call["containers"].clone())
            .expect("the unpinned_tabs_in_workspace traces carry the containers pair (null = the element absent)");
    let container_facts: Vec<TabFactsPair> =
        serde_json::from_value(spec.call["container_facts"].clone())
            .expect("the unpinned_tabs_in_workspace traces carry the container fact table");
    let all_stored_facts: Vec<TabFactsPair> =
        serde_json::from_value(spec.call["all_stored_facts"].clone())
            .expect("the unpinned_tabs_in_workspace traces carry the all-stored fact table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::unpinned_tabs_in_workspace(
        &workspace_id,
        |id| {
            legs.borrow_mut().push(format!("workspace_containers:{id}"));
            containers
                .as_ref()
                .map(|pair| manager_getters::SpaceContainers {
                    pinned_tabs_container: pair.pinned_tabs_container,
                    tabs_container: pair.tabs_container,
                })
        },
        |handles| {
            legs.borrow_mut().push(format!(
                "tabs_in_containers:[{}]",
                handles
                    .iter()
                    .map(|handle| match handle {
                        Some(handle) => handle.to_string(),
                        None => String::from("null"),
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            ));
            container_facts.iter().map(tab_facts_pair_to_port).collect()
        },
        || {
            legs.borrow_mut().push(String::from("all_stored_tabs"));
            all_stored_facts
                .iter()
                .map(tab_facts_pair_to_port)
                .collect()
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The containers-child pair — the Q2780 carrier (the
/// TabsInContainersChild port struct rebuild — the TabFactsPair
/// precedent).
#[derive(serde::Deserialize)]
struct TabsInContainersChildPair {
    element: TabFactsPair,
    is_tab: bool,
    is_tab_group: bool,
    group_tabs: Vec<TabFactsPair>,
}

/// The Q2780 tabsInContainers wiring — the container-major
/// nested walk: the push_tab_and_glance leg carries the pushed
/// fact id per call (the group walk has NO isTab re-check — TC2;
/// the leg sequence pins it); the result carries the full
/// collected fact table. Result: the fact table.
pub(in crate::host::equivalence) fn wire_manager_getters_tabs_in_containers(
    spec: &TraceSpec,
) -> Verdict {
    let containers: Vec<Vec<TabsInContainersChildPair>> =
        serde_json::from_value(spec.call["containers"].clone())
            .expect("the tabs_in_containers traces carry the containers table");
    let children: Vec<Vec<manager_getters::TabsInContainersChild>> = containers
        .iter()
        .map(|container| {
            container
                .iter()
                .map(|child| manager_getters::TabsInContainersChild {
                    element: tab_facts_pair_to_port(&child.element),
                    is_tab: child.is_tab,
                    is_tab_group: child.is_tab_group,
                    group_tabs: child
                        .group_tabs
                        .iter()
                        .map(tab_facts_pair_to_port)
                        .collect(),
                })
                .collect()
        })
        .collect();
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::tabs_in_containers(&children, |acc, fact| {
        legs.borrow_mut()
            .push(format!("push_tab_and_glance:{}", fact.id));
        acc.push(manager_getters::WorkspaceTabFacts {
            id: fact.id,
            zen_workspace_id: fact.zen_workspace_id.clone(),
            visible: fact.visible,
            pinned: fact.pinned,
        });
    });
    let observed = legs.borrow().clone();
    let actual = Value::Array(
        answer
            .iter()
            .map(|fact| {
                serde_json::json!({
                    "id": fact.id,
                    "zen_workspace_id": fact.zen_workspace_id,
                    "visible": fact.visible,
                    "pinned": fact.pinned,
                })
            })
            .collect(),
    );
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES family — MANAGER-GETTERS slice 12 (INTEGRATION-71):
// --- the workspace-switching cluster of the ZenSpaceManager.mjs
// --- family — Q2726 changeWorkspace + Q2725
// --- changeWorkspaceFromCommandLine + Q2777 shortcutSwitchTo +
// --- Q2771 changeWorkspaceShortcut + Q2786 switchIfNeeded. The
// --- slices 13+ stay for the family tail (the remaining ports). ---

/// The workspace-change options pair — the Q2726/Q2725/Q2771/Q2777
/// carrier (the WorkspacePair precedent — the port module is
/// read-only; a missing key is an ERROR — the fixture typo guard).
#[derive(serde::Deserialize)]
struct ChangeOptionsPair {
    on_init: bool,
    always_change: bool,
    while_scrolling: bool,
}

/// The options bracket form of the switch seams — one option =
/// [on_init,always_change,while_scrolling]; several options join
/// with «;»; the empty tail rides «[]» (the Q2724 args-form
/// precedent — the VERBATIM call-site shapes).
fn workspace_change_options_form(options: &[manager_getters::WorkspaceChangeOptions]) -> String {
    if options.is_empty() {
        return String::from("[]");
    }
    options
        .iter()
        .map(|option| {
            format!(
                "[{},{},{}]",
                option.on_init, option.always_change, option.while_scrolling
            )
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// The Q2726 changeWorkspace wiring — the workspace switcher: the
/// DISABLED gate returns the input UNCHANGED with ZERO seam legs
/// (CW1 — the absence IS the witness); the enabled leg fires the
/// animation legs FIRST (finishSwitchAnimations — the Q2727 port),
/// then the inChangingWorkspace pair (EXACTLY TWO — CW8), then the
/// log/perform/update chain; a perform rejection SKIPS the update
/// leg (CW3); an update rejection fires the log_error leg after it
/// (CW4); the log_error leg carries the VERBATIM message; the
/// variadic slice passes THROUGH as-is (CW6); the answer is the
/// input passthrough (CW2/CW5). Result: the workspace pair or null.
pub(in crate::host::equivalence) fn wire_manager_getters_change_workspace(
    spec: &TraceSpec,
) -> Verdict {
    let workspace: Option<WorkspacePair> = match &spec.call["workspace"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the change_workspace traces carry the workspace pair"),
        ),
    };
    let workspace_enabled: bool = serde_json::from_value(spec.call["workspace_enabled"].clone())
        .expect("the change_workspace traces carry the enabled fact");
    let args: Vec<ChangeOptionsPair> = serde_json::from_value(spec.call["args"].clone())
        .expect("the change_workspace traces carry the args tail");
    let animations: Vec<u64> = serde_json::from_value(spec.call["animations"].clone())
        .expect("the change_workspace traces carry the animation table");
    let perform_throws: bool = serde_json::from_value(spec.call["perform_throws"].clone())
        .expect("the change_workspace traces carry the perform-state fact");
    let perform_error: String = serde_json::from_value(spec.call["perform_error"].clone())
        .expect("the change_workspace traces carry the perform error");
    let update_throws: bool = serde_json::from_value(spec.call["update_throws"].clone())
        .expect("the change_workspace traces carry the update-state fact");
    let update_error: String = serde_json::from_value(spec.call["update_error"].clone())
        .expect("the change_workspace traces carry the update error");
    let workspace_port = workspace
        .as_ref()
        .map(|pair| crate::zen::spaces::Workspace {
            uuid: pair.uuid.clone(),
            container_tab_id: pair.container_tab_id,
        });
    let args_port: Vec<manager_getters::WorkspaceChangeOptions> = args
        .iter()
        .map(|pair| manager_getters::WorkspaceChangeOptions {
            on_init: pair.on_init,
            always_change: pair.always_change,
            while_scrolling: pair.while_scrolling,
        })
        .collect();
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::change_workspace(
        workspace_port,
        workspace_enabled,
        &args_port,
        &animations,
        |handle| {
            legs.borrow_mut()
                .push(format!("complete_animation:{handle}"));
        },
        |value| {
            legs.borrow_mut()
                .push(format!("set_in_changing_workspace:{value}"));
        },
        |message, uuid| {
            legs.borrow_mut()
                .push(format!("log:{message}|{}", uuid.unwrap_or("null")));
        },
        |candidate, options| {
            let value = match candidate {
                Some(workspace) => workspace.uuid.as_str(),
                None => "null",
            };
            legs.borrow_mut().push(format!(
                "perform_workspace_change:{value}:{}",
                workspace_change_options_form(options)
            ));
            if perform_throws {
                Err(perform_error.clone())
            } else {
                Ok(())
            }
        },
        || {
            legs.borrow_mut()
                .push(String::from("update_workspaces_change_context_menu"));
            if update_throws {
                Err(update_error.clone())
            } else {
                Ok(())
            }
        },
        |message, error| {
            legs.borrow_mut()
                .push(format!("log_error:{message}|{error}"));
        },
    );
    let observed = legs.borrow().clone();
    let answer_json = answer.map(|workspace| WorkspacePair {
        uuid: workspace.uuid,
        container_tab_id: workspace.container_tab_id,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer_json)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2725 changeWorkspaceFromCommandLine wiring — the CLI
/// switcher: the resolve seam is MULTI-CALL (the leg sequence ×2
/// pins it — the second call fires ONLY when early is null, the ??
/// short-circuit); the movedEarly leg fires set_active_workspace +
/// the change_workspace leg with the VERBATIM {alwaysChange:true}
/// options form (CLI1/CLI6); the else-if leg fires
/// change_workspace_with_id ONLY via the re-resolve path with a
/// differing uuid (CLI3); the null gate leaves ZERO switch legs
/// (CLI4 — the absence IS the witness). NO return (D2). Result:
/// null.
pub(in crate::host::equivalence) fn wire_manager_getters_change_workspace_from_command_line(
    spec: &TraceSpec,
) -> Verdict {
    let workspace_match: String = serde_json::from_value(spec.call["workspace_match"].clone())
        .expect("the change_workspace_from_command_line traces carry the match string");
    let active_workspace: String = serde_json::from_value(spec.call["active_workspace"].clone())
        .expect("the change_workspace_from_command_line traces carry the active workspace");
    let early: Option<CliCandidatePair> = match &spec.call["early"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the change_workspace_from_command_line traces carry the early candidate"),
        ),
    };
    let late: Option<CliCandidatePair> = match &spec.call["late"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the change_workspace_from_command_line traces carry the late candidate"),
        ),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let resolve_calls = std::cell::RefCell::new(0usize);
    manager_getters::change_workspace_from_command_line(
        &workspace_match,
        &active_workspace,
        |match_string| {
            legs.borrow_mut()
                .push(format!("resolve_workspace_from_clistring:{match_string}"));
            let call_index = *resolve_calls.borrow();
            *resolve_calls.borrow_mut() += 1;
            let pair = if call_index == 0 {
                early.as_ref()
            } else {
                late.as_ref()
            };
            pair.map(|candidate| manager_getters::CliWorkspaceCandidate {
                uuid: candidate.uuid.clone(),
                name: candidate.name.clone(),
            })
        },
        |uuid| {
            legs.borrow_mut()
                .push(format!("set_active_workspace:{uuid}"));
        },
        |candidate, options| {
            let value = match candidate.as_ref() {
                Some(candidate) => candidate.uuid.as_str(),
                None => "null",
            };
            legs.borrow_mut().push(format!(
                "change_workspace:{value}:{}",
                workspace_change_options_form(options)
            ));
        },
        |uuid| {
            legs.borrow_mut()
                .push(format!("change_workspace_with_id:{uuid}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2777 shortcutSwitchTo wiring — the keyboard switcher: the
/// bounds guard (the negative leg FIRST — the house clippy-safe
/// order) leaves ZERO legs on the early return (SS2/SS3 — the
/// absence IS the witness); the switch leg carries the exact pair
/// uuid AND the «(empty)» tail form (SS1/SS5 — the NO-tail call
/// site). NO return (D2 — SS7: the result discarded on BOTH legs).
/// Result: null.
pub(in crate::host::equivalence) fn wire_manager_getters_shortcut_switch_to(
    spec: &TraceSpec,
) -> Verdict {
    let index: i64 = serde_json::from_value(spec.call["index"].clone())
        .expect("the shortcut_switch_to traces carry the index");
    let pairs: Vec<WorkspacePair> = serde_json::from_value(spec.call["workspaces"].clone())
        .expect("the shortcut_switch_to traces carry the workspaces table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::shortcut_switch_to(index, &pairs, |pair, _options| {
        legs.borrow_mut()
            .push(format!("change_workspace:{}:(empty)", pair.uuid));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2771 changeWorkspaceShortcut wiring — the shortcut math:
/// the ghost active uuid collapses to -1 (CS9); the WRAP leg keeps
/// the JS % sign quirk (a negative wrap → «null», CS10); the len-0
/// leg → «null» (CS11); the CLAMP leg (wrap disabled OR
/// disableWrap — the && gate) lands on len-1 (CS2/CS3); the
/// options form pins the {whileScrolling} input passthrough; the
/// answer PASSES THROUGH (the switch_answer fixture). Result: the
/// switch answer.
pub(in crate::host::equivalence) fn wire_manager_getters_change_workspace_shortcut(
    spec: &TraceSpec,
) -> Verdict {
    let offset: i64 = serde_json::from_value(spec.call["offset"].clone())
        .expect("the change_workspace_shortcut traces carry the offset");
    let while_scrolling: bool = serde_json::from_value(spec.call["while_scrolling"].clone())
        .expect("the change_workspace_shortcut traces carry the scrolling fact");
    let disable_wrap: bool = serde_json::from_value(spec.call["disable_wrap"].clone())
        .expect("the change_workspace_shortcut traces carry the disable fact");
    let pairs: Vec<WorkspacePair> = serde_json::from_value(spec.call["workspaces"].clone())
        .expect("the change_workspace_shortcut traces carry the workspaces table");
    let active_workspace_id: Option<String> = match &spec.call["active_workspace_id"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the change_workspace_shortcut traces carry the active uuid"),
        ),
    };
    let should_wrap: bool =
        serde_json::from_value(spec.call["should_wrap_around_navigation"].clone())
            .expect("the change_workspace_shortcut traces carry the wrap fact");
    let switch_answer: String = serde_json::from_value(spec.call["switch_answer"].clone())
        .expect("the change_workspace_shortcut traces carry the switch answer");
    let workspaces: Vec<crate::zen::spaces::Workspace> = pairs
        .iter()
        .map(|pair| crate::zen::spaces::Workspace {
            uuid: pair.uuid.clone(),
            container_tab_id: pair.container_tab_id,
        })
        .collect();
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::change_workspace_shortcut(
        offset,
        while_scrolling,
        disable_wrap,
        &workspaces,
        active_workspace_id.as_deref(),
        should_wrap,
        |candidate, options| {
            let value = match candidate {
                Some(workspace) => workspace.uuid.as_str(),
                None => "null",
            };
            legs.borrow_mut().push(format!(
                "change_workspace:{value}:{}",
                workspace_change_options_form(options)
            ));
            switch_answer.clone()
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2786 switchIfNeeded wiring — the browser-switch wrapper:
/// the resolve leg carries the browser handle; the switch leg
/// carries the tab (or «null» — the NULL forwards AS-IS, SI6: the
/// guard lives inside switchTabIfNeeded, NOT here); the answer is
/// DISCARDED (SI7). NO return (D2). Result: null.
pub(in crate::host::equivalence) fn wire_manager_getters_switch_if_needed(
    spec: &TraceSpec,
) -> Verdict {
    let browser: u64 = serde_json::from_value(spec.call["browser"].clone())
        .expect("the switch_if_needed traces carry the browser handle");
    let tab: Option<u64> = match &spec.call["tab"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the switch_if_needed traces carry the tab answer"),
        ),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::switch_if_needed(
        browser,
        |handle| {
            legs.borrow_mut()
                .push(format!("get_tab_for_browser:{handle}"));
            tab
        },
        |resolved| {
            let value = match resolved {
                Some(handle) => handle.to_string(),
                None => String::from("null"),
            };
            legs.borrow_mut()
                .push(format!("switch_tab_if_needed:{value}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES family — MANAGER-GETTERS slice 13 (INTEGRATION-72):
// --- the tab-level cluster of the ZenSpaceManager.mjs family —
// --- Q2732 fixTabPositions + Q2733 recurseFolder (the NESTED
// --- arrow) + Q2746 onBeforeTabSelect + Q2783 allUsedBrowsers
// --- (the getter). The slices 14+ stay for the family tail (the
// --- remaining ports). ---

/// The tab-position input pair — the Q2732 carrier (the
/// TabPositionInput port struct rebuild — the WorkspacePair
/// precedent; a missing key is an ERROR — the fixture typo guard).
#[derive(serde::Deserialize)]
struct TabPositionInputPair {
    id: u64,
    group_chain: Vec<u64>,
    zen_empty_tab: bool,
}

/// The tab-select facts pair — the Q2746 carrier (the
/// TabSelectFacts port struct rebuild — the TabPositionInputPair
/// precedent).
#[derive(serde::Deserialize)]
struct TabSelectFactsPair {
    handle: u64,
    zen_workspace_id: Option<String>,
    has_zen_empty_tab: bool,
    has_zen_essential: bool,
}

/// The Q2732 fixTabPositions wiring — the tab-position fixer: the
/// tabContainer presence gate fires the BARE invalidate leg FIRST
/// (FP1/FP2); the counters span the whole loop; the group
/// assignments flow in BEFORE the tab's own _pPos (FP8); the
/// empty-tab tabs skip the pPos assignment (FP4/FP5 — the p_pos
/// null); the mixed multi-tab order pins the group assignment
/// order (FP10). Result: the outcome object (tabs + groups).
pub(in crate::host::equivalence) fn wire_manager_getters_fix_tab_positions(
    spec: &TraceSpec,
) -> Verdict {
    let pairs: Vec<TabPositionInputPair> = serde_json::from_value(spec.call["tabs"].clone())
        .expect("the fix_tab_positions traces carry the tab table");
    let has_tab_container: bool = serde_json::from_value(spec.call["has_tab_container"].clone())
        .expect("the fix_tab_positions traces carry the container fact");
    let tabs: Vec<manager_getters::TabPositionInput> = pairs
        .iter()
        .map(|pair| manager_getters::TabPositionInput {
            id: pair.id,
            group_chain: pair.group_chain.clone(),
            zen_empty_tab: pair.zen_empty_tab,
        })
        .collect();
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::fix_tab_positions(&tabs, has_tab_container, || {
        legs.borrow_mut()
            .push(String::from("invalidate_cached_tabs"));
    });
    let observed = legs.borrow().clone();
    let answer_json = serde_json::json!({
        "tabs": answer.tabs.iter().map(|row| serde_json::json!({
            "tab_id": row.tab_id,
            "index": row.index,
            "p_pos": row.p_pos,
        })).collect::<Vec<Value>>(),
        "groups": answer.groups.iter().map(|row| serde_json::json!({
            "group_id": row.group_id,
            "p_pos": row.p_pos,
        })).collect::<Vec<Value>>(),
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2733 recurseFolder wiring — the NESTED arrow of the
/// position fixer, modelled with the host-flattened chain: the
/// REVERSE walk (outermost FIRST — RF1); the first-encounter
/// wins (RF2); the continuation state rides the call (RF3). The
/// mutated state is the fixture's own (the wire owns it — the
/// assignments carry the counter progression). NO legs (pure
/// read). Result: the assignments array.
pub(in crate::host::equivalence) fn wire_manager_getters_recurse_folder(
    spec: &TraceSpec,
) -> Verdict {
    let chain: Vec<u64> = serde_json::from_value(spec.call["chain"].clone())
        .expect("the recurse_folder traces carry the chain");
    let mut used_groups: Vec<u64> = serde_json::from_value(spec.call["used_groups"].clone())
        .expect("the recurse_folder traces carry the used-groups table");
    let mut p_pos: i64 = serde_json::from_value(spec.call["p_pos"].clone())
        .expect("the recurse_folder traces carry the pPos counter");
    let assignments = manager_getters::recurse_folder(&chain, &mut used_groups, &mut p_pos);
    let answer_json = serde_json::json!(assignments
        .iter()
        .map(|row| serde_json::json!({
            "group_id": row.group_id,
            "p_pos": row.p_pos,
        }))
        .collect::<Vec<Value>>());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2746 onBeforeTabSelect wiring — the pre-selection guard:
/// the #inChangingWorkspace || !aTab gate → false (BS1/BS2); the
/// «» space value is FALSY (BS4 — QUIRK); the strict comparison
/// (BS5) + the two attribute exclusions (BS6/BS7) leave ZERO legs
/// (the absence IS the witness); the happy path fires the triple
/// in the JS order: the glance leg (the tab handle), the remember
/// leg (the space AND the glance answer) and the switch leg (the
/// EXACT space string — BS8/BS9/BS10). Result: the bool decision.
pub(in crate::host::equivalence) fn wire_manager_getters_on_before_tab_select(
    spec: &TraceSpec,
) -> Verdict {
    let in_changing_workspace: bool =
        serde_json::from_value(spec.call["in_changing_workspace"].clone())
            .expect("the on_before_tab_select traces carry the changing fact");
    let tab: Option<TabSelectFactsPair> = match &spec.call["a_tab"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the on_before_tab_select traces carry the tab facts"),
        ),
    };
    let active_workspace: String = serde_json::from_value(spec.call["active_workspace"].clone())
        .expect("the on_before_tab_select traces carry the active workspace");
    let glance_answer: u64 = serde_json::from_value(spec.call["glance_answer"].clone())
        .expect("the on_before_tab_select traces carry the glance answer");
    let tab_port = tab.as_ref().map(|pair| manager_getters::TabSelectFacts {
        handle: pair.handle,
        zen_workspace_id: pair.zen_workspace_id.clone(),
        has_zen_empty_tab: pair.has_zen_empty_tab,
        has_zen_essential: pair.has_zen_essential,
    });
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::on_before_tab_select(
        in_changing_workspace,
        tab_port.as_ref(),
        &active_workspace,
        |handle| {
            legs.borrow_mut()
                .push(format!("get_tab_or_glance_parent:{handle}"));
            glance_answer
        },
        |space, glance| {
            legs.borrow_mut()
                .push(format!("remember_last_selected:{space}:{glance}"));
        },
        |space| {
            legs.borrow_mut()
                .push(format!("change_workspace_with_id:{space}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2783 allUsedBrowsers wiring — the getter: the
/// NOT-initialized gate rides the gBrowser.browsers table AS-IS
/// (the port clones — AB1); the initialized leg collects the
/// TRUTHY linkedBrowser values (the falsy gate — AB3; the source
/// ORDER preserved — AB4). NO legs (pure read). Result: the
/// browsers array.
pub(in crate::host::equivalence) fn wire_manager_getters_all_used_browsers(
    spec: &TraceSpec,
) -> Verdict {
    let has_initialized: bool =
        serde_json::from_value(spec.call["has_initialized_tabs_strip"].clone())
            .expect("the all_used_browsers traces carry the initialized fact");
    let browsers: Vec<u64> = serde_json::from_value(spec.call["g_browser_browsers"].clone())
        .expect("the all_used_browsers traces carry the gBrowser.browsers table");
    let stored: Vec<Option<u64>> = serde_json::from_value(spec.call["all_stored_tabs"].clone())
        .expect("the all_used_browsers traces carry the stored-tab table");
    let answer = manager_getters::all_used_browsers(has_initialized, &browsers, &stored);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

// --- The SPACES family — MANAGER-GETTERS slice 14 (INTEGRATION-73):
// --- the order/context cluster of the ZenSpaceManager.mjs family —
// --- Q2768 contextShareWorkspace + Q2708 reorderWorkspace +
// --- Q2775 getContextIdIfNeeded (PURE) + Q2785
// --- reorganizeTabsAfterWelcome. The slice 15 stays for the family
// --- tail (the bookmarks/preparation ports). ---

/// The Q2768 contextShareWorkspace wiring — the context-menu share
/// action: the `||` TRUTHINESS fallback (None AND the empty string
/// fall back to the active workspace; a TRUTHY id wins INCLUDING
/// the «0» string — the JS falsiness quirk); the share seam
/// receives the RESOLVED id. Result: null (void port); legs: the
/// share leg carries the resolved id.
pub(in crate::host::equivalence) fn wire_manager_getters_context_share_workspace(
    spec: &TraceSpec,
) -> Verdict {
    let context_menu_workspace_id: Option<String> =
        serde_json::from_value(spec.call["context_menu_workspace_id"].clone())
            .expect("the context_share_workspace traces carry the context-menu id");
    let active_workspace: String = serde_json::from_value(spec.call["active_workspace"].clone())
        .expect("the context_share_workspace traces carry the active workspace");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::context_share_workspace(
        context_menu_workspace_id,
        &active_workspace,
        |resolved| {
            legs.borrow_mut().push(format!("share_space:{resolved}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2775 getContextIdIfNeeded wiring — the addTab context-id
/// resolver: PURE (NO legs — the absence IS the witness); the four
/// gates + the unique-match force block; the result rides the
/// TRIPLE [userContextId, bool, workspaceId|null] (the JSON array —
/// the JS destructure shape at Tabbrowser.sys.mjs:4065). Result:
/// the triple.
pub(in crate::host::equivalence) fn wire_manager_getters_get_context_id_if_needed(
    spec: &TraceSpec,
) -> Verdict {
    let user_context_id: Option<i64> = serde_json::from_value(spec.call["user_context_id"].clone())
        .expect("the get_context_id_if_needed traces carry the user_context_id");
    let from_external: bool = serde_json::from_value(spec.call["from_external"].clone())
        .expect("the get_context_id_if_needed traces carry the from_external");
    let is_addon: bool = serde_json::from_value(spec.call["is_addon_principal"].clone())
        .expect("the get_context_id_if_needed traces carry the addon principal fact");
    let workspace_enabled: bool = serde_json::from_value(spec.call["workspace_enabled"].clone())
        .expect("the get_context_id_if_needed traces carry the workspace_enabled fact");
    let should_force: bool =
        serde_json::from_value(spec.call["should_force_container_tabs"].clone())
            .expect("the get_context_id_if_needed traces carry the should_force fact");
    let workspaces: Vec<(String, i64)> = serde_json::from_value(spec.call["workspaces"].clone())
        .expect("the get_context_id_if_needed traces carry the workspaces table");
    let active_uuid: Option<String> =
        serde_json::from_value(spec.call["active_workspace_uuid"].clone())
            .expect("the get_context_id_if_needed traces carry the active uuid");
    let active_ctid: Option<i64> =
        serde_json::from_value(spec.call["active_container_tab_id"].clone())
            .expect("the get_context_id_if_needed traces carry the active container tab id");
    let answer = manager_getters::get_context_id_if_needed(
        user_context_id,
        from_external,
        is_addon,
        workspace_enabled,
        should_force,
        &workspaces,
        active_uuid.as_deref(),
        active_ctid,
    );
    let answer_json = serde_json::json!([answer.0, answer.1, answer.2]);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2708 reorderWorkspace wiring — the workspace-cache reorder:
/// the GUARD-FIRST leg (the private flag returns with NO mutation,
/// NO propagate — P1); the find-by-uuid COLLAPSE + the bounds check
/// against the ORIGINAL length + the splice-move; the ORDER-CHANGED
/// guard (a no-op move skips BOTH the cache write and the propagate
/// — P7/P9); the propagate fires EXACTLY ONCE, AFTER the mutation
/// (P10/P12). Result: null (void port — the JS async method returns
/// undefined); the field_final = the FINAL workspace uuid order
/// (the caller-owned cache IS the observed field); legs: the
/// propagate leg (bare).
pub(in crate::host::equivalence) fn wire_manager_getters_reorder_workspace(
    spec: &TraceSpec,
) -> Verdict {
    let id: String = serde_json::from_value(spec.call["id"].clone())
        .expect("the reorder_workspace traces carry the id");
    let new_position: i64 = serde_json::from_value(spec.call["new_position"].clone())
        .expect("the reorder_workspace traces carry the new_position");
    let private_window_or_disabled: bool =
        serde_json::from_value(spec.call["private_window_or_disabled"].clone())
            .expect("the reorder_workspace traces carry the private flag");
    let mut workspaces: Vec<(String, Value)> =
        serde_json::from_value(spec.call["workspaces_initial"].clone())
            .expect("the reorder_workspace traces carry the workspaces table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::reorder_workspace(
        &id,
        new_position,
        private_window_or_disabled,
        &mut workspaces,
        || {
            legs.borrow_mut()
                .push(String::from("propagate_workspace_data"));
        },
    );
    let observed = legs.borrow().clone();
    let final_order: Vec<&str> = workspaces.iter().map(|(uuid, _)| uuid.as_str()).collect();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
        field_final_delta(
            spec.expected.field_final.as_ref(),
            serde_json::json!(final_order),
        ),
    ]))
}

/// The Q2785 reorganizeTabsAfterWelcome wiring — the post-welcome
/// reorganizer: the isTab FILTER runs per child BEFORE the move (the
/// non-tab children NEVER move — the P5 witness; the filter precedes
/// the move — no shifting); every moved tab receives the SAME
/// active workspace. Result: null (void port); legs: one move leg
/// per moved tab, in slice order.
pub(in crate::host::equivalence) fn wire_manager_getters_reorganize_tabs_after_welcome(
    spec: &TraceSpec,
) -> Verdict {
    let children: Vec<u64> = serde_json::from_value(spec.call["children"].clone())
        .expect("the reorganize_tabs_after_welcome traces carry the children table");
    let non_tabs: Vec<u64> = serde_json::from_value(spec.call["non_tabs"].clone())
        .expect("the reorganize_tabs_after_welcome traces carry the non-tabs table");
    let active_workspace: u64 = serde_json::from_value(spec.call["active_workspace"].clone())
        .expect("the reorganize_tabs_after_welcome traces carry the active workspace");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::reorganize_tabs_after_welcome(
        &children,
        |child| !non_tabs.contains(&child),
        active_workspace,
        |child, workspace| {
            legs.borrow_mut()
                .push(format!("move_tab_to_workspace:{child}:{workspace}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- The SPACES family — MANAGER-GETTERS slice 15 (INTEGRATION-74):
// --- the family tail of the ZenSpaceManager.mjs family — Q2778
// --- isBookmarkInAnotherWorkspace (PURE) + Q2683
// --- initializeWorkspaceBookmarks + Q2721 prepareNewWorkspace.
// --- The family CLOSES after this slice (11/11 ports). ---

/// The tab-move candidate pair — the Q2721 carrier (the
/// TabMoveCandidate port struct rebuild — the TabPositionInputPair
/// precedent; a missing key is an ERROR — the fixture typo guard).
#[derive(serde::Deserialize)]
struct TabMoveCandidatePair {
    id: u64,
    has_workspace_id: bool,
    pinned: bool,
    zen_essential: bool,
}

/// The Q2778 isBookmarkInAnotherWorkspace wiring — the
/// bookmark-workspace membership check: PURE (NO legs — the
/// absence IS the witness); the two flags (the active membership
/// CANCELS the other one); None NEVER matches a string guid; a
/// nullish active is never equal. Result: the bool answer.
pub(in crate::host::equivalence) fn wire_manager_getters_is_bookmark_in_another_workspace(
    spec: &TraceSpec,
) -> Verdict {
    let bookmark_guid: Option<String> = serde_json::from_value(spec.call["bookmark_guid"].clone())
        .expect("the is_bookmark traces carry the bookmark guid");
    let active_workspace_uuid: Option<String> =
        serde_json::from_value(spec.call["active_workspace_uuid"].clone())
            .expect("the is_bookmark traces carry the active workspace uuid");
    let entries: Vec<(String, Vec<String>)> = serde_json::from_value(spec.call["entries"].clone())
        .expect("the is_bookmark traces carry the entries table");
    let answer = manager_getters::is_bookmark_in_another_workspace(
        bookmark_guid.as_deref(),
        active_workspace_uuid.as_deref(),
        &entries,
    );
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2683 initializeWorkspaceBookmarks wiring — the
/// bookmarks-cache initializer: the GATE ORDER (the private flag
/// WINS even when a cache is present — III7/III7a; the
/// cache-presence leg does NOT touch the seams — III2b); the
/// fetch legs fire in ARGUMENT order (the guid seam FIRST, the
/// timestamp seam SECOND — III4a/b); the timestamp is a raw
/// passthrough (0 stays 0 — III8). Result: the outcome render
/// (the outcome carries WHAT was written); legs: the fetch seams.
pub(in crate::host::equivalence) fn wire_manager_getters_initialize_workspace_bookmarks(
    spec: &TraceSpec,
) -> Verdict {
    let private_window_or_disabled: bool =
        serde_json::from_value(spec.call["private_window_or_disabled"].clone())
            .expect("the initialize_workspace_bookmarks traces carry the private flag");
    let cached: bool = serde_json::from_value(spec.call["cached"].clone())
        .expect("the initialize_workspace_bookmarks traces carry the cache fact");
    let entries: Vec<(String, Vec<String>)> =
        serde_json::from_value(spec.call["bookmarks"].clone())
            .expect("the initialize_workspace_bookmarks traces carry the bookmarks table");
    let ts: i64 = serde_json::from_value(spec.call["last_change_timestamp"].clone())
        .expect("the initialize_workspace_bookmarks traces carry the timestamp");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manager_getters::initialize_workspace_bookmarks(
        private_window_or_disabled,
        cached,
        || {
            legs.borrow_mut().push(String::from("get_bookmark_guids"));
            entries.clone()
        },
        || {
            legs.borrow_mut()
                .push(String::from("get_last_change_timestamp"));
            ts
        },
    );
    let observed = legs.borrow().clone();
    let answer_json = match answer {
        manager_getters::BookmarksInitOutcome::PrivateWindowEmpty => {
            serde_json::json!({"outcome": "private_window_empty"})
        }
        manager_getters::BookmarksInitOutcome::AlreadyCached => {
            serde_json::json!({"outcome": "already_cached"})
        }
        manager_getters::BookmarksInitOutcome::Fetched(cache) => serde_json::json!({
            "outcome": "fetched",
            "bookmarks": cache.bookmarks.iter().map(|(uuid, guids)| serde_json::json!([uuid, guids])).collect::<Vec<Value>>(),
            "last_change_timestamp": cache.last_change_timestamp,
        }),
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2721 prepareNewWorkspace wiring — the new-workspace tab
/// mover: the THREE-predicate gate (!has_workspace_id && !pinned
/// && !zen_essential — the && chain); each qualifier MOVES via
/// the move leg (the space uuid VERBATIM — VI8) and COUNTS; the
/// tabCount === 0 leg (EXACTLY zero, NOT <=) fires the bare
/// select_empty_tab leg (VI7/VI10). Result: null (the JS
/// statement — NO return).
pub(in crate::host::equivalence) fn wire_manager_getters_prepare_new_workspace(
    spec: &TraceSpec,
) -> Verdict {
    let space_uuid: String = serde_json::from_value(spec.call["space_uuid"].clone())
        .expect("the prepare_new_workspace traces carry the space uuid");
    let pairs: Vec<TabMoveCandidatePair> = serde_json::from_value(spec.call["tabs"].clone())
        .expect("the prepare_new_workspace traces carry the tabs table");
    let tabs: Vec<manager_getters::TabMoveCandidate> = pairs
        .iter()
        .map(|pair| manager_getters::TabMoveCandidate {
            id: pair.id,
            has_workspace_id: pair.has_workspace_id,
            pinned: pair.pinned,
            zen_essential: pair.zen_essential,
        })
        .collect();
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    manager_getters::prepare_new_workspace(
        &space_uuid,
        &tabs,
        |child, space| {
            legs.borrow_mut()
                .push(format!("move_tab_to_workspace:{child}:{space}"));
        },
        || {
            legs.borrow_mut().push(String::from("select_empty_tab"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ---------------------------------------------------------------------------
// The SPACES family — GRADIENT-GENERATOR texture slice (INTEGRATION-146):
// the ZenGradientGenerator.mjs texture cluster — Q2411
// onTextureWrapperClick + Q2412 onTextureWrapperWheel + Q2413
// cycleTexture + Q2414 onTextureHandlerMouseDown + Q2415
// onTextureMouseMove + Q2416 onTextureMouseUp
// (gradient_generator.rs; JS :552-643). The cluster cohesion: the
// click/wheel handlers DISPATCH the cycle hub (the in-cluster edge —
// the step 1 VERBATIM / the Math.sign ±1 conversion); the hub rotates
// the K_TEXTURES table (the NOT-FOUND -1 quirk; the JS % keeps the
// DIVIDEND sign; the out-of-range read answers UNDEFINED — the
// Option<String> write) + the none-reset to 0 / the falsy fill with
// kGrainDefault 10/16 + the TWO ALWAYS-firing legs (haptic FIRST,
// workspace SECOND); the mouse trio: the DOWN handler registers the
// document listeners ("mousemove" FIRST, "mouseup" SECOND — the
// VERBATIM literals), the UP handler removes them (the symmetric
// add/remove edge), the MOVE handler is the payload BETWEEN them
// (the ANGLE pipeline — Math.atan2 y-FIRST, the degrees conversion,
// the negative wrap, the /360 normalisation, the 16-button js_round
// quantisation, the top-button wrap === 1 -> 0, the none-type gate;
// the CHANGE legs fire UPDATE FIRST, HAPTIC SECOND — the REVERSE
// order of the hub). The state carriers are PURE transitions (the
// incoming slot NOT mutated — the B177 D1 vocabulary); the clock
// Date.now() is an INPUT (the B110 precedent); the bound-identity
// members (_onTextureMouseMove/_onTextureMouseUp — the bind lines
// :596-597 / the nulling :641-642) and the wrapper getElementById /
// windowUtils reads are HOST-SIDE (the B037 member-selection /
// split_view B308 precedents). The leading-`#` private convention is
// DROPPED (the B171 precedent). Leg tags: cycle_texture:{step} (the
// step rides VERBATIM — the fixture values carry NO parens and NO
// commas), the bare prevent_default / play_haptic_feedback /
// update_current_workspace, and the
// add_document_listener:{event} / remove_document_listener:{event}
// pairs. The NaN/Infinity INPUTS stay unrepresentable in the trace
// format (the json_f64 / format_time precedent) — the witness
// binaries pin the IEEE quirks (CY6/MM6). ---

/// The Q2411 onTextureWrapperClick wiring (:552-558): the
/// drag-suppression guard — the target identity comparison is
/// HOST-RESOLVED (the port carries the resolved bool) — guard-true
/// writes texture_moved = false (the TOTAL flip — the witness probes
/// CK1/CK2/CK4/CK6) and RETURNS (the cycle leg NEVER fires);
/// guard-false dispatches the in-cluster hub cycle(1) — the step
/// VERBATIM (the leg cycle_texture:1 — the witness probes
/// CK3/CK5/CK7) and the member stays UNTOUCHED. The result is the
/// state record {texture_moved}.
pub(in crate::host::equivalence) fn wire_on_texture_wrapper_click(spec: &TraceSpec) -> Verdict {
    let texture_moved: bool = serde_json::from_value(spec.call["texture_moved"].clone())
        .expect("the click traces carry the texture_moved member");
    let target_is_texture_handler: bool =
        serde_json::from_value(spec.call["target_is_texture_handler"].clone())
            .expect("the click traces carry the target_is_texture_handler operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let next = on_texture_wrapper_click(
        TextureMovedState { texture_moved },
        target_is_texture_handler,
        |step| legs.borrow_mut().push(format!("cycle_texture:{step}")),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::json!({"texture_moved": next.texture_moved}),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2412 onTextureWrapperWheel wiring (:561-577): the
/// trackpad-swipe wheel handler — the idle-reset window (the
/// STRICT > 200 — the witness probe WH8), the last-event write on
/// EVERY call (WH10), the delta accumulation ((delta ?? 0) +
/// deltaX — WH2),
/// the TWO-part guard (the BOTH-STRICT < 40 / < 350 — WH3/WH4/WH7/
/// WH9) with the early return (the delta WRITTEN, the cycle silent),
/// then the hub dispatch cycle(sign(delta)) — the ±1 conversion
/// (WH5/WH6 — the leg cycle_texture:{±1}) + the delta reset + the
/// last-cycle write. The clock Date.now() is an INPUT (the B110
/// precedent — f64 milliseconds, IEEE semantics). The result is the
/// state record {last_texture_wheel_event, texture_wheel_delta,
/// last_texture_cycle} — the Option null rides the JS undefined
/// member.
pub(in crate::host::equivalence) fn wire_on_texture_wrapper_wheel(spec: &TraceSpec) -> Verdict {
    let last_texture_wheel_event: Option<f64> =
        serde_json::from_value(spec.call["last_texture_wheel_event"].clone())
            .expect("the wheel traces carry the last_texture_wheel_event member");
    let texture_wheel_delta: Option<f64> =
        serde_json::from_value(spec.call["texture_wheel_delta"].clone())
            .expect("the wheel traces carry the texture_wheel_delta member");
    let last_texture_cycle: Option<f64> =
        serde_json::from_value(spec.call["last_texture_cycle"].clone())
            .expect("the wheel traces carry the last_texture_cycle member");
    let now_ms: f64 = serde_json::from_value(spec.call["now_ms"].clone())
        .expect("the wheel traces carry the now_ms clock input");
    let delta_x: f64 = serde_json::from_value(spec.call["delta_x"].clone())
        .expect("the wheel traces carry the delta_x operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let next = on_texture_wrapper_wheel(
        TextureWheelState {
            last_texture_wheel_event,
            texture_wheel_delta,
            last_texture_cycle,
        },
        now_ms,
        delta_x,
        |step| legs.borrow_mut().push(format!("cycle_texture:{step}")),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::json!({
                "last_texture_wheel_event": next.last_texture_wheel_event.map(json_f64),
                "texture_wheel_delta": next.texture_wheel_delta.map(json_f64),
                "last_texture_cycle": next.last_texture_cycle.map(json_f64),
            }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2413 cycleTexture wiring (:579-591): the texture hub — the
/// table rotation (the K_TEXTURES NOT-FOUND answer -1 — the quirk
/// CY3; the wraparound (index + step + len) % len with the JS %
/// keeping the DIVIDEND sign — CY4; the out-of-range read answers
/// UNDEFINED — the Option write, CY9), the none-reset to 0 (CY2/CY8
/// — the read of the JUST-WRITTEN member), the falsy fill with
/// kGrainDefault 10/16 (0/-0/NaN falsy — CY5/CY6; truthy keeps —
/// CY1/CY7), then the TWO ALWAYS-firing legs (haptic FIRST,
/// workspace SECOND — CY10). The result is the state record
/// {current_texture_type, current_texture}.
pub(in crate::host::equivalence) fn wire_cycle_texture(spec: &TraceSpec) -> Verdict {
    let step: i64 = serde_json::from_value(spec.call["step"].clone())
        .expect("the cycle traces carry the step operand");
    let current_texture_type: Option<String> =
        serde_json::from_value(spec.call["current_texture_type"].clone())
            .expect("the cycle traces carry the current_texture_type member");
    let current_texture: f64 = serde_json::from_value(spec.call["current_texture"].clone())
        .expect("the cycle traces carry the current_texture member");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let next = cycle_texture(
        step,
        TextureCycleState {
            current_texture_type,
            current_texture,
        },
        || legs.borrow_mut().push(String::from("play_haptic_feedback")),
        || {
            legs.borrow_mut()
                .push(String::from("update_current_workspace"))
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::json!({
                "current_texture_type": next.current_texture_type,
                "current_texture": json_f64(next.current_texture),
            }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2414 onTextureHandlerMouseDown wiring (:593-600): the
/// texture-handler press-down registrar — the texture_moved = false
/// reset (the TOTAL flip — the witness probes MD1/MD4), the
/// preventDefault leg, then the TWO VERBATIM document-listener
/// registrations ("mousemove" FIRST, "mouseup" SECOND — MD2/MD3).
/// The bind lines :596-597 are HOST-SIDE (the bound-identity members
/// — the port carries no function values). The result is the state
/// record {texture_moved}.
pub(in crate::host::equivalence) fn wire_on_texture_handler_mouse_down(
    spec: &TraceSpec,
) -> Verdict {
    let texture_moved: bool = serde_json::from_value(spec.call["texture_moved"].clone())
        .expect("the mouse_down traces carry the texture_moved member");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let next = on_texture_handler_mouse_down(
        TextureMovedState { texture_moved },
        || legs.borrow_mut().push(String::from("prevent_default")),
        |event| {
            legs.borrow_mut()
                .push(format!("add_document_listener:{event}"))
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::json!({"texture_moved": next.texture_moved}),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2415 onTextureMouseMove wiring (:602-635): the
/// texture-pointer move — the texture_moved = true write on EVERY
/// call (MM11), the preventDefault leg, then the ANGLE pipeline (the
/// wrapper query + bounds read HOST-SIDE — the DOMRect 4-tuple rides
/// the call; Math.atan2 y-FIRST, the degrees conversion
/// (rotation * 180) / PI + 90, the negative wrap += 360 — MM3, the
/// /360 normalisation, the 16-button js_round quantisation, the
/// top-button wrap === 1 -> 0 — MM5/MM7, the none-type gate
/// (> 0 && "none" -> kDefaultTexture — MM4/MM8) and the CHANGE legs
/// (previousTexture !== currentTexture — the NaN !== NaN TRUE fires
/// MM6; UPDATE FIRST, HAPTIC SECOND — the REVERSE order of the hub —
/// MM1). The result is the state record {texture_moved,
/// current_texture, current_texture_type}.
pub(in crate::host::equivalence) fn wire_on_texture_mouse_move(spec: &TraceSpec) -> Verdict {
    let texture_moved: bool = serde_json::from_value(spec.call["texture_moved"].clone())
        .expect("the mouse_move traces carry the texture_moved member");
    let current_texture: f64 = serde_json::from_value(spec.call["current_texture"].clone())
        .expect("the mouse_move traces carry the current_texture member");
    let current_texture_type: Option<String> =
        serde_json::from_value(spec.call["current_texture_type"].clone())
            .expect("the mouse_move traces carry the current_texture_type member");
    let client_x: f64 = serde_json::from_value(spec.call["client_x"].clone())
        .expect("the mouse_move traces carry the client_x operand");
    let client_y: f64 = serde_json::from_value(spec.call["client_y"].clone())
        .expect("the mouse_move traces carry the client_y operand");
    let wrapper_rect: (f64, f64, f64, f64) =
        serde_json::from_value(spec.call["wrapper_rect"].clone())
            .expect("the mouse_move traces carry the wrapper_rect operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let next = on_texture_mouse_move(
        TexturePointerState {
            texture_moved,
            current_texture,
            current_texture_type,
        },
        client_x,
        client_y,
        wrapper_rect,
        || legs.borrow_mut().push(String::from("prevent_default")),
        || {
            legs.borrow_mut()
                .push(String::from("update_current_workspace"))
        },
        || legs.borrow_mut().push(String::from("play_haptic_feedback")),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::json!({
                "texture_moved": next.texture_moved,
                "current_texture": json_f64(next.current_texture),
                "current_texture_type": next.current_texture_type,
            }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2416 onTextureMouseUp wiring (:637-643): the
/// texture-pointer press-up unregistrar — the preventDefault leg
/// FIRST, then the TWO VERBATIM document-listener REMOVALS
/// ("mousemove" FIRST, "mouseup" SECOND — the witness probes
/// MU1/MU2 — the symmetric add/remove edge). NO port-side state at
/// all (the pure leg runner — the setup_observers void-seam
/// precedent) — the result null. The bound-identity nulling
/// :641-642 is HOST-SIDE.
pub(in crate::host::equivalence) fn wire_on_texture_mouse_up(spec: &TraceSpec) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    on_texture_mouse_up(
        || legs.borrow_mut().push(String::from("prevent_default")),
        |event| {
            legs.borrow_mut()
                .push(format!("remove_document_listener:{event}"))
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ---------------------------------------------------------------------------
// The SPACES family — GRADIENT-GENERATOR color-list slice (INTEGRATION-147):
// the ZenGradientGenerator.mjs custom-color-list trio — Q2427
// addColorToCustomList + Q2428 addCustomColor + Q2500
// resetCustomColorList (gradient_generator.rs; JS :877-899 / :901-945 /
// :2364-2366). The trio cohesion: the ADD-side item registrar pushes
// the MODELLED carrier (the XUL-fragment parse + the data-color /
// label / dot writes + the command bind ride the carrier FIELDS —
// remove_command_requested); the INPUT-normalizer — the async
// addCustomColor body carries NO await (the promise resolves
// immediately; the port IS the whole observable: the empty-input
// guard, the opacity hex-append on the STRICT < 1 domain with the JS
// round + padStart(2, "0") + toUpperCase lexing, the #-prefix add on
// the 3-to-6 ASCII-hex regex) + the DOM side effects ride the result
// FLAGS (the input clear / the opacity reset / the dot prepend / the
// workspace update); the RESET-side is the innerHTML clear — the
// VERBATIM empty string on the seam (the set_inner_html leg — the
// boosts_editor / selector_ops precedent). The customColorInput /
// getElementById / panel / customColorList reads are HOST-SIDE; the
// leading-`#` private convention is DROPPED (the B171 precedent).
// Leg tags: set_inner_html:{handle}:{html} (the html rides VERBATIM —
// the empty cell ends with the bare colon). The NaN/Infinity INPUTS
// stay unrepresentable in the trace format (the json_f64 precedent) —
// the witness binaries pin the IEEE quirks (the is_finite-guard
// divergence — the NEG_INFINITY domain; the -0.001 rounds-to-"00"
// cell). ---

/// The Q2427 addColorToCustomList wiring (:877-899): the pure list
/// push — the carrier starts from the recorded initial list and the
/// port APPENDS the modelled item {color, remove_command_requested:
/// true} (the XUL parse + the data-color / label / dot writes + the
/// command bind are MODELLED — the carrier IS the observable). NO
/// legs (the appendChild rides the carrier mutation). The result is
/// the FINAL list (the order + the duplicates preserved — the
/// witness probes unit_appends / unit_preserves_order).
pub(in crate::host::equivalence) fn wire_add_color_to_custom_list(spec: &TraceSpec) -> Verdict {
    let initial_raw: Vec<serde_json::Value> =
        serde_json::from_value(spec.call["initial_list"].clone())
            .expect("the add_color_to_custom_list traces carry the initial_list member");
    let color: String = serde_json::from_value(spec.call["color"].clone())
        .expect("the add_color_to_custom_list traces carry the color operand");
    let mut list: Vec<CustomColorListItem> = initial_raw
        .iter()
        .map(|item| CustomColorListItem {
            color: item["color"]
                .as_str()
                .expect("the initial_list members carry the color")
                .to_string(),
            remove_command_requested: item["remove_command_requested"]
                .as_bool()
                .expect("the initial_list members carry the remove_command_requested flag"),
        })
        .collect();
    add_color_to_custom_list(&mut list, color);
    let observed: Vec<serde_json::Value> = list
        .iter()
        .map(|item| {
            serde_json::json!({
                "color": item.color,
                "remove_command_requested": item.remove_command_requested,
            })
        })
        .collect();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::Value::Array(observed)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2428 addCustomColor wiring (:901-945): the pure input
/// normalizer — the async body carries NO await (the promise resolves
/// immediately; the port IS the whole observable). The empty-input
/// guard answers null (the falsy domain — the witness probe
/// unit_empty_color_returns_none); the opacity hex-append fires
/// STRICT < 1 on the 7-length hash color (the JS round +
/// padStart(2, "0") + toUpperCase domain — the "-FF" / "00" cells);
/// the #-prefix add rides the 3-to-6 ASCII-hex regex. NO legs (the
/// dot prepend / the input clear / the opacity reset / the workspace
/// update ride the result FLAGS — the port-side model). The result
/// is the record {color, color_prefix_added, opacity_appended,
/// custom_color_input_cleared, opacity_reset, update_current_workspace,
/// dot_prepend} or null.
pub(in crate::host::equivalence) fn wire_add_custom_color(spec: &TraceSpec) -> Verdict {
    let color: String = serde_json::from_value(spec.call["color"].clone())
        .expect("the add_custom_color traces carry the color operand");
    let color_opacity: Option<f64> = serde_json::from_value(spec.call["color_opacity"].clone())
        .expect("the add_custom_color traces carry the color_opacity operand");
    let observed = add_custom_color(&color, color_opacity).map(|value| {
        serde_json::json!({
            "color": value.color,
            "color_prefix_added": value.color_prefix_added,
            "opacity_appended": value.opacity_appended,
            "custom_color_input_cleared": value.custom_color_input_cleared,
            "opacity_reset": value.opacity_reset,
            "update_current_workspace": value.update_current_workspace,
            "dot_prepend": value.dot_prepend,
        })
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed.unwrap_or(Value::Null)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2500 resetCustomColorList wiring (:2364-2366): the innerHTML
/// clear — the list handle is HOST-RESOLVED (the port carries the
/// u64; the witness probes unit_list_handle_flows — 0 / 42 / u64::MAX
/// flow unchanged); the seam receives the VERBATIM empty string and
/// nothing else (the probe unit_empty_html_verbatim — P4 of the b204
/// probe). NO port-side state (the pure leg runner — the
/// on_texture_mouse_up void-seam precedent). The result null (the JS
/// undefined).
pub(in crate::host::equivalence) fn wire_reset_custom_color_list(spec: &TraceSpec) -> Verdict {
    let custom_color_list: u64 = serde_json::from_value(spec.call["custom_color_list"].clone())
        .expect("the reset_custom_color_list traces carry the custom_color_list handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    reset_custom_color_list(custom_color_list, |handle, html| {
        legs.borrow_mut()
            .push(format!("set_inner_html:{handle}:{html}"))
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ---------------------------------------------------------------------------
// The SPACES family — GRADIENT-GENERATOR dark-mode slice (INTEGRATION-148):
// the ZenGradientGenerator.mjs dark-mode pair — Q2397
// handleDarkModeChange + Q2479 shouldBeDarkMode (gradient_generator.rs;
// JS :285-289 / :1844-1865). The pair cohesion: the CHANGE handler —
// the #nativeAccentColorCache = null reset is HOST-SIDE field state
// (documented); the port carries the TWO-LEG order (update FIRST,
// notify SECOND — the witness probe P3 of the b204 bin) + the
// VERBATIM observer topic "zen-theme-change" (the null subject rides
// the house "null" vocabulary — the boosts_editor precedent); the
// DECISION — the use-system-colors pref EARLY-RETURN (probe C1), the
// transparent/composited background choice (C2/C3 — the composite leg
// fires DIRECTLY: the one-arg alpha default over layer_intensity +
// the underlay getter), the dark-mode-bias text blend (the `|| 0`
// falsy-collapse over the parseFloat prefix domain — C4/C6/C7) + the
// STRICT darkContrast > lightContrast (C5 — equal contrasts false).
// The DONE legs of the decision fire DIRECTLY (NO seam legs); the
// isDarkMode getter composes HOST-SIDE (isPrivateWindow /
// windowSchemeType / media). Leading-`#` DROPPED (the B171
// precedent). Leg tags: the bare update_current_workspace +
// notify_observers:null:{topic}. ---

/// The Q2397 handleDarkModeChange wiring (:285-289): the dark-mode
/// change handler — the TWO-LEG order (update FIRST, notify SECOND —
/// the witness probe P3) + the VERBATIM observer topic
/// "zen-theme-change" (the null subject rides the house "null"
/// vocabulary — the boosts_editor precedent). VOID — the result
/// null; the cache reset is HOST-SIDE field state.
pub(in crate::host::equivalence) fn wire_handle_dark_mode_change(spec: &TraceSpec) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    handle_dark_mode_change(
        || {
            legs.borrow_mut()
                .push(String::from("update_current_workspace"))
        },
        |topic| {
            legs.borrow_mut()
                .push(format!("notify_observers:null:{topic}"))
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2479 shouldBeDarkMode wiring (:1844-1865): the dark-mode
/// decision for a dominant accent — the use-system-colors pref
/// EARLY-RETURN (probe C1), the transparent/composited background
/// (C2/C3), the bias text blend with the `|| 0` falsy-collapse
/// (C4/C6/C7) + the STRICT darkContrast > lightContrast (C5). The
/// DONE legs fire DIRECTLY (NO seam legs) — the result is the bool.
pub(in crate::host::equivalence) fn wire_should_be_dark_mode(spec: &TraceSpec) -> Verdict {
    let accent_color: [f64; 3] = serde_json::from_value(spec.call["accent_color"].clone())
        .expect("the should_be_dark_mode traces carry the accent_color operand");
    let use_system_colors: bool = serde_json::from_value(spec.call["use_system_colors"].clone())
        .expect("the should_be_dark_mode traces carry the use_system_colors operand");
    let is_dark_mode: bool = serde_json::from_value(spec.call["is_dark_mode"].clone())
        .expect("the should_be_dark_mode traces carry the is_dark_mode operand");
    let can_be_transparent: bool = serde_json::from_value(spec.call["can_be_transparent"].clone())
        .expect("the should_be_dark_mode traces carry the can_be_transparent operand");
    let dark_mode_bias: String = serde_json::from_value(spec.call["dark_mode_bias"].clone())
        .expect("the should_be_dark_mode traces carry the dark_mode_bias operand");
    let layer_intensity: f64 = serde_json::from_value(spec.call["layer_intensity"].clone())
        .expect("the should_be_dark_mode traces carry the layer_intensity operand");
    let observed = should_be_dark_mode(
        accent_color,
        use_system_colors,
        is_dark_mode,
        can_be_transparent,
        &dark_mode_bias,
        layer_intensity,
    );
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(observed)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

// ---------------------------------------------------------------------------
// The SPACES family — GRADIENT-GENERATOR elements slice (INTEGRATION-149):
// the ZenGradientGenerator.mjs elements pair — Q2490
// browserBackgroundElement + Q2491 toolbarBackgroundElement
// (gradient_generator.rs; JS :1990-1992 / :1994-1996). The pair
// cohesion: the EXACT MIRROR — the lazy-module resolution is
// HOST-SIDE (the seam IS the resolved element handle — the B201
// check_permit_unload forwarding shape; the witness probes P1/P2 —
// the two lazy names are DISTINCT, the shapes coincide); the port
// forwards the handle UNCHANGED — NO validation (0 rides as-is, no
// falsy quirk; u64::MAX passes cleanly — the security pin). The
// bare leg name rides the lazy read — the snake form of the JS
// property (the "permit_unload" precedent); the leg list is the
// EXACTLY-ONCE evidence (compare_legs is list-strict: one call in —
// one lazy read out, no caching, no duplication). ---

/// The Q2490 browserBackgroundElement wiring (:1990-1992): the
/// browser-background lazy getter — the `lazy` module resolution is
/// HOST-SIDE (the seam IS the resolved element handle — the B201
/// check_permit_unload forwarding shape; witness probe P1). The port
/// forwards the handle unchanged. The bare leg
/// "browser_background_element" rides the lazy read (the snake form
/// of the JS property — the "permit_unload" precedent); the leg
/// list is the EXACTLY-ONCE evidence.
pub(in crate::host::equivalence) fn wire_browser_background_element(spec: &TraceSpec) -> Verdict {
    let element_handle: u64 = serde_json::from_value(spec.call["element_handle"].clone())
        .expect("the browser_background_element traces carry the element_handle operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = browser_background_element(|| {
        legs.borrow_mut()
            .push(String::from("browser_background_element"));
        element_handle
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2491 toolbarBackgroundElement wiring (:1994-1996): the
/// toolbar-background lazy getter — the EXACT MIRROR of the browser
/// leg (witness probe P2: the two lazy names are DISTINCT; the
/// shapes coincide). The port forwards the handle unchanged; the
/// bare leg "toolbar_background_element" rides the lazy read.
pub(in crate::host::equivalence) fn wire_toolbar_background_element(spec: &TraceSpec) -> Verdict {
    let element_handle: u64 = serde_json::from_value(spec.call["element_handle"].clone())
        .expect("the toolbar_background_element traces carry the element_handle operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = toolbar_background_element(|| {
        legs.borrow_mut()
            .push(String::from("toolbar_background_element"));
        element_handle
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ---------------------------------------------------------------------------
// The SPACES family — GRADIENT-GENERATOR geometry slice (INTEGRATION-150):
// the ZenGradientGenerator.mjs geometry pair — Q2422
// calculateInitialPosition + Q2423 getColorFromPosition
// (gradient_generator.rs; JS :738-758 / :759-804). The pair cohesion:
// the INVERSE geometry over the picker circle — the POSITION mapper over
// the HARD-CODED 364-rect (padding 0 — the `:739-740` comment: called
// before the picker is rendered; the literals VERBATIM) with the DONE
// rgb_to_hsl anchor and the /100 saturation QUIRK (the anchor's s is
// ALREADY [0, 1] — the dot lands within 1% of the radius); the POSITION
// inverse over the adjusted rect (padding 30 + dotHalfSize 29 — the
// input shift) with the -0.2 distance fudge, the STRICT angle wrap
// (< 0 → +360; exactly +180 stays), the EXPLICIT_* type gates over the
// DONE hsb_to_rgb / hsl_to_rgb anchors and the #currentLightness member
// write. The querySelector + getBoundsWithoutFlushing pair is HOST-SIDE
// (the selector literal resolves to the DOMRect 4-tuple input — the
// split_view B308 precedent; the left/top elements UNREAD). The DONE
// legs fire DIRECTLY (NO seam legs); both answers are tuples — the
// written state FIRST (the object-literal key order x FIRST). ---

/// The Q2422 calculateInitialPosition wiring (:738-758): the initial
/// dot-position mapper — PURE (the DONE rgb_to_hsl anchor fires
/// internally; NO seams); the /100 saturation QUIRK rides VERBATIM;
/// the answer is the (x, y) tuple — x FIRST (the object-literal order).
pub(in crate::host::equivalence) fn wire_calculate_initial_position(spec: &TraceSpec) -> Verdict {
    let color: [u8; 3] = serde_json::from_value(spec.call["color"].clone())
        .expect("the calculate_initial_position traces carry the color operand");
    let (x, y) = calculate_initial_position(color);
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::json!({ "x": json_f64(x), "y": json_f64(y) }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2423 getColorFromPosition wiring (:759-804): the position →
/// colour inverse — the rect rides as the DOMRect 4-tuple input
/// (HOST-SIDE resolution; the left/top elements UNREAD); the state
/// carrier rides the manual mapping (NO Deserialize — the
/// CustomColorListItem precedent); the answer is the (state, colour)
/// tuple — the written state FIRST. The -0 member collapse rides the
/// json_f64 lexeme (the -0 witness stays at the bin — GC1).
pub(in crate::host::equivalence) fn wire_get_color_from_position(spec: &TraceSpec) -> Verdict {
    let initial_lightness: f64 =
        serde_json::from_value(spec.call["state_initial"]["current_lightness"].clone())
            .expect("the get_color_from_position traces carry the state_initial operand");
    let x: f64 = serde_json::from_value(spec.call["x"].clone())
        .expect("the get_color_from_position traces carry the x operand");
    let y: f64 = serde_json::from_value(spec.call["y"].clone())
        .expect("the get_color_from_position traces carry the y operand");
    let color_type: Option<String> = serde_json::from_value(spec.call["color_type"].clone())
        .expect("the get_color_from_position traces carry the color_type operand");
    let gradient_rect: (f64, f64, f64, f64) =
        serde_json::from_value(spec.call["gradient_rect"].clone())
            .expect("the get_color_from_position traces carry the gradient_rect operand");
    let (next, color) = get_color_from_position(
        PickerLightnessState {
            current_lightness: initial_lightness,
        },
        x,
        y,
        color_type.as_deref(),
        gradient_rect,
    );
    let result = serde_json::json!({
        "state": { "current_lightness": json_f64(next.current_lightness) },
        "color": color.map(json_f64),
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

// ---------------------------------------------------------------------------
// The SPACES family — GRADIENT-GENERATOR workspace-gradient slice
// (INTEGRATION-151): the ZenGradientGenerator.mjs workspace-gradient pair
// — Q2514 gradientSignature + Q2515 getGradientForWorkspace
// (gradient_generator.rs; JS :2550-2557 / :2559-2615). The pair cohesion:
// the SIGNATURE feeds the CACHE — the [theme, isDarkMode, accent-or-null]
// triple (the theme rides as the OPAQUE host serialization — the key
// order is the host's; the accent leg fires ONLY when colors is empty —
// the laziness witness rides the leg list) keys the per-workspace
// gradients-cache entry. The ORCHESTRATOR: the cache-hit check (the
// signature equality + the JS-truthiness of the stored gradient), the
// state save/set/restore around the computation (the currentOpacity /
// #currentLightness / useAlgo triple), the dominant/native-accent
// fallback, the explicit dark-mode decision, the palette assembly and
// the cache write. The querySelector-side theme facts ride the call
// (the uuid + the theme 6-tuple — the raw_json is the host
// serialization for the signature); the color_to_rgba answers ride the
// FACTS (the ColorFacts adapter — the hex pref path never consults the
// seam). The DONE legs fire DIRECTLY; the carrier state rides the
// manual mapping (NO Deserialize — the CustomColorListItem precedent);
// the accent-cache observable rides the LEG list (the null-vs-warmed
// witness — the cache_final observable stays unambiguous). ---

/// The trace-side workspace-theme color entry (the FULL GradientColor
/// schema — the Q2515 port reads c/is_primary through the dominant
/// path; the algorithm/lightness fields ride for the get_gradient
/// domain — the flag=false cells never read them).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceWorkspaceColor {
    c: TraceColorValue,
    #[serde(default)]
    is_primary: bool,
    #[serde(default)]
    is_custom: bool,
    #[serde(default)]
    algorithm: String,
    #[serde(default)]
    lightness: f64,
}

/// The trace-side theme facts (the `theme ?? {}` collapse: an ABSENT
/// theme == the empty colors + the "{}" raw_json — the probe D10
/// domain).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceWorkspaceTheme {
    #[serde(default)]
    gradient_colors: Vec<TraceWorkspaceColor>,
    opacity: Option<f64>,
    lightness: Option<f64>,
    texture: Option<f64>,
    texture_type: Option<String>,
    raw_json: String,
}

/// The trace-side workspace operand (the uuid + the optional theme).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceWorkspaceArg {
    uuid: String,
    theme: Option<TraceWorkspaceTheme>,
}

/// The trace-side generator-facts operand (the resolved caller-side
/// facts — the B083/B085 convention; the color_to_rgba answers ride
/// the FACTS section — the ColorFacts adapter).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceGenFactsArg {
    is_dark_mode: bool,
    is_legacy_version: bool,
    can_be_transparent: bool,
    layer_intensity: f64,
    allow_transparency_on_sidebar: bool,
    platform: String,
    dark_mode_bias: String,
    use_system_colors: bool,
    accent_color_pref: String,
}

/// The trace-side palette object (the spread of the toolbar text
/// styles + the zen primary color).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TracePaletteArg {
    toolbox_textcolor: String,
    zen_primary_color: String,
}

/// The trace-side cache-seed entry (the gradients_cache member shape —
/// the gradient union rides Option<TraceColorValue>: null/None = the
/// ABSENT gradient, the string = Css, the array = Rgb).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceCacheSeed {
    signature: String,
    gradient: Option<TraceColorValue>,
    toolbar_gradient: Option<TraceColorValue>,
    grain: f64,
    grain_texture: String,
    is_dark_mode: bool,
    is_explicit_mode: bool,
    primary_color: String,
    palette_styles: TracePaletteArg,
}

/// The trace-side carrier state (the GradientCacheCarrier fields —
/// the cache seeds + the three saved members + the accent cache).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceStateInitial {
    current_opacity: f64,
    current_lightness: f64,
    use_algo: String,
    native_accent_cache: Option<[f64; 3]>,
    #[serde(default)]
    gradients_cache: BTreeMap<String, TraceCacheSeed>,
}

/// The trace-union → port-union mapping (the Css/Rgb discrimination).
fn map_trace_gradient(v: &Option<TraceColorValue>) -> Option<GradientColorValue> {
    v.as_ref().map(|u| match u {
        TraceColorValue::Css(s) => GradientColorValue::Css(s.clone()),
        TraceColorValue::Rgb(rgb) => GradientColorValue::Rgb(*rgb),
    })
}

/// The port-union → trace-JSON mapping (the untagged shape: null /
/// the Css string / the Rgb array — the json_f64 elements).
fn gradient_value_json(v: &Option<GradientColorValue>) -> Value {
    match v {
        None => Value::Null,
        Some(GradientColorValue::Css(s)) => Value::String(s.clone()),
        Some(GradientColorValue::Rgb(rgb)) => json_f64_array(*rgb),
    }
}

/// The cache-seed → port-entry mapping (the manual mapping — the
/// GradientCacheEntry carries no Deserialize).
fn map_cache_seed(seed: &TraceCacheSeed) -> GradientCacheEntry {
    GradientCacheEntry {
        signature: seed.signature.clone(),
        gradient: map_trace_gradient(&seed.gradient),
        toolbar_gradient: map_trace_gradient(&seed.toolbar_gradient),
        grain: seed.grain,
        grain_texture: seed.grain_texture.clone(),
        is_dark_mode: seed.is_dark_mode,
        is_explicit_mode: seed.is_explicit_mode,
        primary_color: seed.primary_color.clone(),
        palette_styles: PaletteStyles {
            toolbox_textcolor: seed.palette_styles.toolbox_textcolor.clone(),
            zen_primary_color: seed.palette_styles.zen_primary_color.clone(),
        },
    }
}

/// The Q2514 gradient_signature wiring (:2550-2557): the signature
/// string builder — the theme rides as the OPAQUE host serialization
/// (the port passes it THROUGH verbatim — the key order is the host's,
/// probe T6); colors_len carries the `?? []` nullish collapse; the
/// accent triple rides the call HOST-RESOLVED (the resolver closure
/// serves it — the laziness witness rides the leg list: the accent
/// leg fires EXACTLY when colors is empty — probe T1/T2). The result
/// is the JSON-stringify array (NO separator spaces — the probe
/// T1-T7 strings are the real V8 output).
pub(in crate::host::equivalence) fn wire_gradient_signature(spec: &TraceSpec) -> Verdict {
    let theme_json: String = serde_json::from_value(spec.call["theme_json"].clone())
        .expect("the gradient_signature traces carry the theme_json operand");
    let colors_len: usize = serde_json::from_value(spec.call["colors_len"].clone())
        .expect("the gradient_signature traces carry the colors_len operand");
    let is_dark_mode: bool = serde_json::from_value(spec.call["is_dark_mode"].clone())
        .expect("the gradient_signature traces carry the is_dark_mode operand");
    let native_accent: [f64; 3] = serde_json::from_value(spec.call["native_accent"].clone())
        .expect("the gradient_signature traces carry the native_accent operand");
    let accent_calls = std::cell::Cell::new(0usize);
    let resolver = || {
        accent_calls.set(accent_calls.get() + 1);
        native_accent
    };
    let result = gradient_signature(&theme_json, colors_len, is_dark_mode, &resolver);
    let legs = vec![format!("accent_calls:{}", accent_calls.get())];
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2515 get_gradient_for_workspace wiring (:2559-2615): the
/// per-workspace gradient cache orchestrator — the workspace facts
/// (uuid + theme 6-tuple), the get_gradient flag, the generator facts
/// and the carrier state all ride the call (the manual mapping — the
/// CustomColorListItem precedent); the color_to_rgba answers ride the
/// FACTS (the ColorFacts adapter — the hex pref path never consults
/// the seam). The observables: the cache-entry JSON (the gradient
/// union untagged — null / the Css string / the Rgb array) + the LEG
/// list: the accent-cache state (the null-vs-warmed witness), the
/// cache path (cache_hit:{uuid} — the early return; cache_write:{uuid}
/// — the entry write) and the restore triple (the write path — the
/// post-call carrier values pin the rollback). The flag=true RECOMPUTE
/// cells stay deferred to the get_gradient batch (Q2476 — the pipeline
/// values are not representable until that port is traced); the
/// flag=true HIT cell rides the truthy-gradient seed.
pub(in crate::host::equivalence) fn wire_get_gradient_for_workspace(spec: &TraceSpec) -> Verdict {
    let ws: TraceWorkspaceArg = serde_json::from_value(spec.call["workspace"].clone())
        .expect("the get_gradient_for_workspace traces carry the workspace operand");
    let get_gradient_flag: bool = serde_json::from_value(spec.call["get_gradient_flag"].clone())
        .expect("the get_gradient_for_workspace traces carry the get_gradient_flag operand");
    let gen_arg: TraceGenFactsArg = serde_json::from_value(spec.call["gen"].clone())
        .expect("the get_gradient_for_workspace traces carry the gen operand");
    let state_arg: TraceStateInitial = serde_json::from_value(spec.call["state_initial"].clone())
        .expect("the get_gradient_for_workspace traces carry the state_initial operand");
    let facts = color_facts_from_spec(spec);
    let colors: Vec<GradientColor> = ws.theme.as_ref().map_or_else(Vec::new, |t| {
        t.gradient_colors
            .iter()
            .map(|c| GradientColor {
                c: match &c.c {
                    TraceColorValue::Css(s) => GradientColorValue::Css(s.clone()),
                    TraceColorValue::Rgb(rgb) => GradientColorValue::Rgb(*rgb),
                },
                is_primary: c.is_primary,
                is_custom: c.is_custom,
                algorithm: c.algorithm.clone(),
                lightness: c.lightness,
            })
            .collect()
    });
    let seam = facts.color_to_rgba_seam();
    let gen = GradientGenFacts {
        is_dark_mode: gen_arg.is_dark_mode,
        is_legacy_version: gen_arg.is_legacy_version,
        can_be_transparent: gen_arg.can_be_transparent,
        layer_intensity: gen_arg.layer_intensity,
        allow_transparency_on_sidebar: gen_arg.allow_transparency_on_sidebar,
        platform: &gen_arg.platform,
        dark_mode_bias: &gen_arg.dark_mode_bias,
        use_system_colors: gen_arg.use_system_colors,
        accent_color_pref: &gen_arg.accent_color_pref,
        color_to_rgba: &seam,
    };
    let mut state = GradientCacheCarrier {
        gradients_cache: state_arg
            .gradients_cache
            .iter()
            .map(|(k, seed)| (k.clone(), map_cache_seed(seed)))
            .collect(),
        current_opacity: state_arg.current_opacity,
        current_lightness: state_arg.current_lightness,
        use_algo: state_arg.use_algo.clone(),
        native_accent_cache: state_arg.native_accent_cache,
    };
    let theme_facts = ws.theme.as_ref().map(|t| WorkspaceThemeFacts {
        gradient_colors: &colors,
        opacity: t.opacity,
        lightness: t.lightness,
        texture: t.texture,
        texture_type: t.texture_type.as_deref(),
        raw_json: &t.raw_json,
    });
    let ws_facts = WorkspaceGradientFacts {
        uuid: &ws.uuid,
        theme: theme_facts.as_ref(),
    };
    let entry = get_gradient_for_workspace(&ws_facts, get_gradient_flag, &gen, &mut state);
    // The leg list: the accent-cache state FIRST (the signature/dominant
    // legs fire before the cache decision), then the cache path, then
    // the restore triple (the write path only — the hit path returns
    // BEFORE the save/set/restore).
    let mut legs = Vec::new();
    legs.push(match state.native_accent_cache {
        None => String::from("accent_cache:null"),
        Some([r, g, b]) => format!("accent_cache:[{r}, {g}, {b}]"),
    });
    let hit = match state_arg.gradients_cache.get(&ws.uuid) {
        None => false,
        Some(seed) => state.gradients_cache.get(&ws.uuid) == Some(&map_cache_seed(seed)),
    };
    if hit {
        legs.push(format!("cache_hit:{}", ws.uuid));
    } else {
        legs.push(format!("cache_write:{}", ws.uuid));
        legs.push(format!("restore_opacity:{}", state.current_opacity));
        legs.push(format!("restore_lightness:{}", state.current_lightness));
        legs.push(format!("restore_algo:{}", state.use_algo));
    }
    let result = serde_json::json!({
        "signature": entry.signature,
        "gradient": gradient_value_json(&entry.gradient),
        "toolbar_gradient": gradient_value_json(&entry.toolbar_gradient),
        "grain": json_f64(entry.grain),
        "grain_texture": entry.grain_texture,
        "is_dark_mode": entry.is_dark_mode,
        "is_explicit_mode": entry.is_explicit_mode,
        "primary_color": entry.primary_color,
        "palette_styles": {
            "toolbox_textcolor": entry.palette_styles.toolbox_textcolor,
            "zen_primary_color": entry.palette_styles.zen_primary_color,
        },
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ---------------------------------------------------------------------------
// The SPACES family — GRADIENT-GENERATOR accent slice (INTEGRATION-152):
// the ZenGradientGenerator.mjs accent port — Q2486 getAccentColorForUI
// (gradient_generator.rs; JS :1949-1964). THE FAMILY FINALE — the 18th
// and last witness bin (18/18). The slice signature: the PARAM-vs-GETTER
// split — the param isDarkMode short-circuits BEFORE the getter (probe
// A1); the grayscale gh-15142 early return rides instance=true WITHOUT
// consulting the getter (probe A2); the target-lightness split 0.42 /
// 0.62 pins the getter (probes A3/A4 — the SAME param, different
// outputs); the saturation cap min(1, s + 0.3) rides the pure-red cell
// (probe A5); the NEGATIVE hue branch ((g - b) / d % 6 — the JS % sign
// follows the DIVIDEND) wraps through hue_to_rgb (probe A6); the
// near-black cell pins the js_round edge (probe A7); the inert bytes
// ride the dark early return (probe A8 — the witness security pin).
// The port is PURE (the rgbToHsl / hslToRgb / hueToRgb calls are
// internal computations — the leg list is EMPTY, the should_be_dark_mode
// precedent). The instance_is_dark_mode operand is the this.isDarkMode
// getter resolved HOST-SIDE (the b148 getter precedent). ---

/// The Q2486 get_accent_color_for_ui wiring (:1949-1964): the UI accent
/// adjuster — the dark early return (the param), the grayscale gh-15142
/// early return, the saturation cap, the NEGATIVE-hue wrap and the
/// js_round edge all ride the call operands; the target-lightness split
/// (0.42 light / 0.62 instance-dark) pins the param-vs-getter
/// distinction. The leg list is EMPTY — the port is PURE (the internal
/// color conversions are computations, not host observables).
pub(in crate::host::equivalence) fn wire_get_accent_color_for_ui(spec: &TraceSpec) -> Verdict {
    let accent_color: [u8; 3] = serde_json::from_value(spec.call["accent_color"].clone())
        .expect("the get_accent_color_for_ui traces carry the accent_color operand");
    let is_dark_mode: bool = serde_json::from_value(spec.call["is_dark_mode"].clone())
        .expect("the get_accent_color_for_ui traces carry the is_dark_mode operand");
    let instance_is_dark_mode: bool =
        serde_json::from_value(spec.call["instance_is_dark_mode"].clone())
            .expect("the get_accent_color_for_ui traces carry the instance_is_dark_mode operand");
    let result = get_accent_color_for_ui(accent_color, is_dark_mode, instance_is_dark_mode);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

// ---------------------------------------------------------------------------
// The SPACES family — GRADIENT-ALPHA / COMPOSITING / PAINT-PIPELINE slice
// (INTEGRATION-183): the spaces-theme cluster slice 1 — SEVENTEEN pub
// free-function ports of the ZenGradientGenerator.mjs gradient core
// (gradient_alpha.rs Q2451-Q2454/Q2458/Q2461, color_compositing.rs
// Q2457, overlay_math.rs Q2459/Q2467-Q2469, paint_pipeline.rs
// Q2450/Q2463-Q2466/Q2470). Every port is PURE (the whole operand
// fan-out rides the call — the should_be_dark_mode precedent); the leg
// lists are EMPTY. The slice signature: the li=1 layer_alpha quirk
// (0.88-0.2 lands ONE ULP BELOW 0.88 — the cell pins the double, NOT
// the decimal), the t=0/t=1 transfer-curve round-trips
// (254.99999999999997 the to_gamma(1) tail), the js_to_fixed tie pins
// (200.125 EXACT tie rounds UP, 100.005 binary-below rounds DOWN), the
// via-arc degeneracy (kGradientHueEase=0 cannot move the output), the
// SEAM_A 64-strip overlay array (the width round(up, ...) token
// verbatim) and the Number->String vs toFixed rendering split
// (colorStop shortest round-trip, paintedStop fixed-width). ---

/// The Q2450 can_be_transparent wiring (:1501-1509): the mica/media
/// seam OR — the truth table's four cells ride the call operands. The
/// leg list is EMPTY — the port is PURE.
pub(in crate::host::equivalence) fn wire_can_be_transparent(spec: &TraceSpec) -> Verdict {
    let is_mica: bool = serde_json::from_value(spec.call["is_mica"].clone())
        .expect("the can_be_transparent traces carry the is_mica operand");
    let macos_or_linux_transparency: bool =
        serde_json::from_value(spec.call["macos_or_linux_transparency"].clone())
            .expect("the can_be_transparent traces carry the macos_or_linux_transparency operand");
    let actual = can_be_transparent(is_mica, macos_or_linux_transparency);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(actual)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2463 is_translucent wiring (:1629-1633): the toolbar branch
/// reads the acrylic-sidebar pref and IGNORES can_be_transparent; the
/// window branch rides can_be_transparent and ignores the pref. Four
/// seam cells witness the split. The leg list is EMPTY — PURE.
pub(in crate::host::equivalence) fn wire_is_translucent(spec: &TraceSpec) -> Verdict {
    let for_toolbar: bool = serde_json::from_value(spec.call["for_toolbar"].clone())
        .expect("the is_translucent traces carry the for_toolbar operand");
    let allow_transparency_on_sidebar: bool =
        serde_json::from_value(spec.call["allow_transparency_on_sidebar"].clone())
            .expect("the is_translucent traces carry the allow_transparency_on_sidebar operand");
    let can_be_transparent: bool = serde_json::from_value(spec.call["can_be_transparent"].clone())
        .expect("the is_translucent traces carry the can_be_transparent operand");
    let actual = is_translucent(
        for_toolbar,
        allow_transparency_on_sidebar,
        can_be_transparent,
    );
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(actual)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2451 layer_intensity wiring (:1511-1521): the clamp domain and
/// the JS falsy-range guard (!range catches 0, -0 AND NaN) ride the
/// call operands; the shifted-range cell pins the float dust of
/// (0.3-0.2)/(0.8-0.2). The leg list is EMPTY — PURE.
pub(in crate::host::equivalence) fn wire_layer_intensity(spec: &TraceSpec) -> Verdict {
    let current_opacity: f64 = serde_json::from_value(spec.call["current_opacity"].clone())
        .expect("the layer_intensity traces carry the current_opacity operand");
    let max_opacity: f64 = serde_json::from_value(spec.call["max_opacity"].clone())
        .expect("the layer_intensity traces carry the max_opacity operand");
    let min_opacity: f64 = serde_json::from_value(spec.call["min_opacity"].clone())
        .expect("the layer_intensity traces carry the min_opacity operand");
    let actual = layer_intensity(current_opacity, max_opacity, min_opacity);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(actual)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2452 layer_alpha wiring (:1523-1529): the
/// 0.2 + (0.88 - 0.2) * li ** 2 lerp. The li=1 cell pins the QUIRK
/// double 0.87999999999999989 — ONE ULP BELOW 0.88 (0.88-0.2 is
/// 0.67999999999999994), NOT the decimal. The leg list is EMPTY — PURE.
pub(in crate::host::equivalence) fn wire_layer_alpha(spec: &TraceSpec) -> Verdict {
    let layer_intensity: f64 = serde_json::from_value(spec.call["layer_intensity"].clone())
        .expect("the layer_alpha traces carry the layer_intensity operand");
    let actual = layer_alpha(layer_intensity);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(actual)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2453 translucent_layer_alpha wiring (:1530-1536): the
/// 0.85 + (0.88 - 0.85) * li ** 2 lerp. UNLIKE layer_alpha(1), the li=1
/// sum lands EXACTLY on 0.88; the li=0.9 cell pins the sibling CROSSING
/// point (translucent < window below li=1). The leg list is EMPTY — PURE.
pub(in crate::host::equivalence) fn wire_translucent_layer_alpha(spec: &TraceSpec) -> Verdict {
    let layer_intensity: f64 = serde_json::from_value(spec.call["layer_intensity"].clone())
        .expect("the translucent_layer_alpha traces carry the layer_intensity operand");
    let actual = translucent_layer_alpha(layer_intensity);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(actual)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2454 window_alpha wiring (:1538-1544): the
/// 0.35 + (1 - 0.35) * li ** 2 lerp. The li=1 sum is EXACTLY 1.0 (the
/// fully translucent window); the li=0 floor rides 0.35 in its
/// 17-digit display. The leg list is EMPTY — PURE.
pub(in crate::host::equivalence) fn wire_window_alpha(spec: &TraceSpec) -> Verdict {
    let layer_intensity: f64 = serde_json::from_value(spec.call["layer_intensity"].clone())
        .expect("the window_alpha traces carry the layer_intensity operand");
    let actual = window_alpha(layer_intensity);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(actual)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2457 composite_exact wiring (:1558-1561): the UNROUNDED lerp
/// over the underlay — the fractional cell pins 67.6 (the rounded
/// sibling would print 68). The port is the PRIVATE #compositeExact
/// made public (the queue captured the name); this hand-fixture slice
/// is its FIRST wire. The leg list is EMPTY — PURE.
pub(in crate::host::equivalence) fn wire_composite_exact(spec: &TraceSpec) -> Verdict {
    let rgb: [f64; 3] = serde_json::from_value(spec.call["rgb"].clone())
        .expect("the composite_exact traces carry the rgb operand");
    let alpha: f64 = serde_json::from_value(spec.call["alpha"].clone())
        .expect("the composite_exact traces carry the alpha operand");
    let underlay: [i32; 3] = serde_json::from_value(spec.call["underlay"].clone())
        .expect("the composite_exact traces carry the underlay operand");
    let actual = json_f64_array(composite_exact(rgb, alpha, underlay));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2458 mix_in_linear wiring (:1563-1569): the linear-light lerp
/// through the B081 transfer curves. The t=1 white cell pins
/// 254.99999999999997 — the to_gamma(1) tail, NOT 255 — and t=0 is NOT
/// the identity; the ulp-asymmetry cell pins the 114.01513132183159/56
/// pair. The leg list is EMPTY — PURE.
pub(in crate::host::equivalence) fn wire_mix_in_linear(spec: &TraceSpec) -> Verdict {
    let rgb1: [f64; 3] = serde_json::from_value(spec.call["rgb1"].clone())
        .expect("the mix_in_linear traces carry the rgb1 operand");
    let rgb2: [f64; 3] = serde_json::from_value(spec.call["rgb2"].clone())
        .expect("the mix_in_linear traces carry the rgb2 operand");
    let t: f64 = serde_json::from_value(spec.call["t"].clone())
        .expect("the mix_in_linear traces carry the t operand");
    let actual = json_f64_array(mix_in_linear(rgb1, rgb2, t));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2461 mix_in_oklab wiring (:1615-1619): the Oklab lerp — the
/// matrix BINDS the channels (the red/blue midpoint keeps a nonzero
/// middle channel 83.033274600884283); the white t=1 cell pins the B081
/// round-trip asymmetry triple. The leg list is EMPTY — PURE.
pub(in crate::host::equivalence) fn wire_mix_in_oklab(spec: &TraceSpec) -> Verdict {
    let rgb1: [f64; 3] = serde_json::from_value(spec.call["rgb1"].clone())
        .expect("the mix_in_oklab traces carry the rgb1 operand");
    let rgb2: [f64; 3] = serde_json::from_value(spec.call["rgb2"].clone())
        .expect("the mix_in_oklab traces carry the rgb2 operand");
    let t: f64 = serde_json::from_value(spec.call["t"].clone())
        .expect("the mix_in_oklab traces carry the t operand");
    let actual = json_f64_array(mix_in_oklab(rgb1, rgb2, t));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2459 mix_base wiring (:1571-1613): the LAB base mix with the
/// via-arc machinery. With the SHIPPED 0 weights (kGradientHueEase /
/// kGradientChroma) the output DEGENERATES to the plain LAB lerp — the
/// via cell runs the mechanism and pins the degeneracy; the t=0 cell
/// pins the B081 round-trip (80 → 79.99999607377151). The leg list is
/// EMPTY — PURE.
pub(in crate::host::equivalence) fn wire_mix_base(spec: &TraceSpec) -> Verdict {
    let rgb1: [f64; 3] = serde_json::from_value(spec.call["rgb1"].clone())
        .expect("the mix_base traces carry the rgb1 operand");
    let rgb2: [f64; 3] = serde_json::from_value(spec.call["rgb2"].clone())
        .expect("the mix_base traces carry the rgb2 operand");
    let t: f64 = serde_json::from_value(spec.call["t"].clone())
        .expect("the mix_base traces carry the t operand");
    let via: Option<[f64; 3]> = serde_json::from_value(spec.call["via"].clone())
        .expect("the mix_base traces carry the via operand");
    let actual = json_f64_array(mix_base(rgb1, rgb2, t, via));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2467 base_mix_at wiring (:1659-1676): the ramp through the
/// 0.625-tan overlay geometry (the 16:10 reference aspect); the probe
/// vector and the corner/centre cells pin the projection. The leg list
/// is EMPTY — PURE.
pub(in crate::host::equivalence) fn wire_base_mix_at(spec: &TraceSpec) -> Verdict {
    let u: f64 = serde_json::from_value(spec.call["u"].clone())
        .expect("the base_mix_at traces carry the u operand");
    let v: f64 = serde_json::from_value(spec.call["v"].clone())
        .expect("the base_mix_at traces carry the v operand");
    let actual = json_f64(base_mix_at(u, v));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2469 solve_overlay_stop wiring (:1710-1731): the alpha
/// resolution + un-composite over the painted pair. The SEAM_A V1 cell
/// pins the (color triple, 0.45) pair; the t=1 cell keeps the 0.9 init;
/// the li=0 and translucent seams pin the paint fan-out. The result is
/// the {color, alpha} OBJECT. The leg list is EMPTY — PURE.
pub(in crate::host::equivalence) fn wire_solve_overlay_stop(spec: &TraceSpec) -> Verdict {
    let base: [f64; 3] = serde_json::from_value(spec.call["base"].clone())
        .expect("the solve_overlay_stop traces carry the base operand");
    let overlay: [f64; 3] = serde_json::from_value(spec.call["overlay"].clone())
        .expect("the solve_overlay_stop traces carry the overlay operand");
    let t: f64 = serde_json::from_value(spec.call["t"].clone())
        .expect("the solve_overlay_stop traces carry the t operand");
    let for_toolbar: bool = serde_json::from_value(spec.call["for_toolbar"].clone())
        .expect("the solve_overlay_stop traces carry the for_toolbar operand");
    let allow_transparency_on_sidebar: bool = serde_json::from_value(
        spec.call["allow_transparency_on_sidebar"].clone(),
    )
    .expect("the solve_overlay_stop traces carry the allow_transparency_on_sidebar operand");
    let can_be_transparent: bool = serde_json::from_value(spec.call["can_be_transparent"].clone())
        .expect("the solve_overlay_stop traces carry the can_be_transparent operand");
    let layer_intensity: f64 = serde_json::from_value(spec.call["layer_intensity"].clone())
        .expect("the solve_overlay_stop traces carry the layer_intensity operand");
    let underlay: [i32; 3] = serde_json::from_value(spec.call["underlay"].clone())
        .expect("the solve_overlay_stop traces carry the underlay operand");
    let (color, alpha) = solve_overlay_stop(
        base,
        overlay,
        t,
        for_toolbar,
        allow_transparency_on_sidebar,
        can_be_transparent,
        layer_intensity,
        underlay,
    );
    let actual = serde_json::json!({
        "color": json_f64_array(color),
        "alpha": json_f64(alpha),
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2464 paint wiring (:1635-1637): compositeExact at the
/// paintAlpha selection over the underlay. The opaque li=1 cell pins
/// 114.91999999999999 (the 0.8799999999999999 alpha over the dark
/// underlay); the toolbar li=1 cell pins the clean 114.92 (alpha 0.88
/// EXACT). The leg list is EMPTY — PURE.
pub(in crate::host::equivalence) fn wire_paint(spec: &TraceSpec) -> Verdict {
    let rgb: [f64; 3] = serde_json::from_value(spec.call["rgb"].clone())
        .expect("the paint traces carry the rgb operand");
    let for_toolbar: bool = serde_json::from_value(spec.call["for_toolbar"].clone())
        .expect("the paint traces carry the for_toolbar operand");
    let allow_transparency_on_sidebar: bool =
        serde_json::from_value(spec.call["allow_transparency_on_sidebar"].clone())
            .expect("the paint traces carry the allow_transparency_on_sidebar operand");
    let can_be_transparent: bool = serde_json::from_value(spec.call["can_be_transparent"].clone())
        .expect("the paint traces carry the can_be_transparent operand");
    let layer_intensity: f64 = serde_json::from_value(spec.call["layer_intensity"].clone())
        .expect("the paint traces carry the layer_intensity operand");
    let underlay: [i32; 3] = serde_json::from_value(spec.call["underlay"].clone())
        .expect("the paint traces carry the underlay operand");
    let actual = json_f64_array(paint(
        rgb,
        for_toolbar,
        allow_transparency_on_sidebar,
        can_be_transparent,
        layer_intensity,
        underlay,
    ));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2465 paint_alpha wiring (:1639-1643): the translucent-vs-opaque
/// alpha selection — the toolbar pref BEATS canBeTransparent on the
/// toolbar surface (the (T,F,T) cell pins the ignore). The leg list is
/// EMPTY — PURE.
pub(in crate::host::equivalence) fn wire_paint_alpha(spec: &TraceSpec) -> Verdict {
    let for_toolbar: bool = serde_json::from_value(spec.call["for_toolbar"].clone())
        .expect("the paint_alpha traces carry the for_toolbar operand");
    let allow_transparency_on_sidebar: bool =
        serde_json::from_value(spec.call["allow_transparency_on_sidebar"].clone())
            .expect("the paint_alpha traces carry the allow_transparency_on_sidebar operand");
    let can_be_transparent: bool = serde_json::from_value(spec.call["can_be_transparent"].clone())
        .expect("the paint_alpha traces carry the can_be_transparent operand");
    let layer_intensity: f64 = serde_json::from_value(spec.call["layer_intensity"].clone())
        .expect("the paint_alpha traces carry the layer_intensity operand");
    let actual = paint_alpha(
        for_toolbar,
        allow_transparency_on_sidebar,
        can_be_transparent,
        layer_intensity,
    );
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(actual)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2466 color_stop wiring (:1645-1657): the ROUNDED over-composite
/// as a CSS string — rgb() ONLY at the STRICT alphaScale===1; the
/// translucent branch scales the alpha slot by windowAlpha; the
/// Number->String rendering rides the full shortest round-trip
/// (0.43562499999999993). The leg list is EMPTY — PURE.
pub(in crate::host::equivalence) fn wire_color_stop(spec: &TraceSpec) -> Verdict {
    let rgb: [f64; 3] = serde_json::from_value(spec.call["rgb"].clone())
        .expect("the color_stop traces carry the rgb operand");
    let for_toolbar: bool = serde_json::from_value(spec.call["for_toolbar"].clone())
        .expect("the color_stop traces carry the for_toolbar operand");
    let allow_transparency_on_sidebar: bool =
        serde_json::from_value(spec.call["allow_transparency_on_sidebar"].clone())
            .expect("the color_stop traces carry the allow_transparency_on_sidebar operand");
    let can_be_transparent: bool = serde_json::from_value(spec.call["can_be_transparent"].clone())
        .expect("the color_stop traces carry the can_be_transparent operand");
    let layer_intensity: f64 = serde_json::from_value(spec.call["layer_intensity"].clone())
        .expect("the color_stop traces carry the layer_intensity operand");
    let alpha_scale: f64 = serde_json::from_value(spec.call["alpha_scale"].clone())
        .expect("the color_stop traces carry the alpha_scale operand");
    let underlay: [i32; 3] = serde_json::from_value(spec.call["underlay"].clone())
        .expect("the color_stop traces carry the underlay operand");
    let actual = color_stop(
        rgb,
        for_toolbar,
        allow_transparency_on_sidebar,
        can_be_transparent,
        layer_intensity,
        alpha_scale,
        underlay,
    );
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(actual)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2470 painted_stop wiring (:1733-1741): the FIXED-WIDTH
/// toFixed(2)/toFixed(4) rendering — 200.125 IS an exact tie (rounds UP
/// toward +Inf), 100.005 is binary-BELOW (rounds DOWN), 0.25625 is NOT
/// an exact tie (rounds DOWN through toFixed(4)). The leg list is EMPTY
/// — PURE.
pub(in crate::host::equivalence) fn wire_painted_stop(spec: &TraceSpec) -> Verdict {
    let rgb: [f64; 3] = serde_json::from_value(spec.call["rgb"].clone())
        .expect("the painted_stop traces carry the rgb operand");
    let alpha: f64 = serde_json::from_value(spec.call["alpha"].clone())
        .expect("the painted_stop traces carry the alpha operand");
    let for_toolbar: bool = serde_json::from_value(spec.call["for_toolbar"].clone())
        .expect("the painted_stop traces carry the for_toolbar operand");
    let allow_transparency_on_sidebar: bool =
        serde_json::from_value(spec.call["allow_transparency_on_sidebar"].clone())
            .expect("the painted_stop traces carry the allow_transparency_on_sidebar operand");
    let can_be_transparent: bool = serde_json::from_value(spec.call["can_be_transparent"].clone())
        .expect("the painted_stop traces carry the can_be_transparent operand");
    let layer_intensity: f64 = serde_json::from_value(spec.call["layer_intensity"].clone())
        .expect("the painted_stop traces carry the layer_intensity operand");
    let actual = painted_stop(
        rgb,
        alpha,
        for_toolbar,
        allow_transparency_on_sidebar,
        can_be_transparent,
        layer_intensity,
    );
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(actual)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2468 overlay_layers wiring (:1678-1708): the 64-strip
/// linear-gradient array — the width round(up, var(--zen-gradient-width)
/// / 64, 1px) token VERBATIM and the 9.1...100.0 position tokens; the
/// SEAM_A cell carries the FULL LAYER0/LAYER63 strings. The leg list is
/// EMPTY — PURE.
pub(in crate::host::equivalence) fn wire_overlay_layers(spec: &TraceSpec) -> Verdict {
    let rgbs: [[f64; 3]; 3] = serde_json::from_value(spec.call["rgbs"].clone())
        .expect("the overlay_layers traces carry the rgbs operand");
    let for_toolbar: bool = serde_json::from_value(spec.call["for_toolbar"].clone())
        .expect("the overlay_layers traces carry the for_toolbar operand");
    let allow_transparency_on_sidebar: bool =
        serde_json::from_value(spec.call["allow_transparency_on_sidebar"].clone())
            .expect("the overlay_layers traces carry the allow_transparency_on_sidebar operand");
    let can_be_transparent: bool = serde_json::from_value(spec.call["can_be_transparent"].clone())
        .expect("the overlay_layers traces carry the can_be_transparent operand");
    let layer_intensity: f64 = serde_json::from_value(spec.call["layer_intensity"].clone())
        .expect("the overlay_layers traces carry the layer_intensity operand");
    let underlay: [i32; 3] = serde_json::from_value(spec.call["underlay"].clone())
        .expect("the overlay_layers traces carry the underlay operand");
    let layers = overlay_layers(
        rgbs,
        for_toolbar,
        allow_transparency_on_sidebar,
        can_be_transparent,
        layer_intensity,
        underlay,
    );
    let actual = Value::Array(layers.into_iter().map(Value::String).collect());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

// ================================================================
// INTEGRATION-184 -- spaces-theme cluster slice 2a: the geometry /
// wave_path / theme_structure / color_outputs ports (Q2425/Q2433/
// Q2434/Q2460/Q2395/Q2511/Q2480/Q2495/Q2502/Q2489/Q2471/Q2487/
// Q2488/Q2477). The hsl/rgb/hue triad (Q2419/Q2420/Q2421) stays
// DEFERRED: the originals are MODULE-PRIVATE fns (gradient_generator.rs
// :51/:77/:100) -- a wire call would require editing src/zen/ (the
// forbidden lib-crate surface); the zen_gradient_generator_* bins
// cover them.
// ================================================================

/// The trace-side wave-point decode (the parseSinePath JS object shape
/// -- {type, x, y} for M/L, {type, x1..y2, x, y} for C; the type tag
/// drives the WavePoint variant). The trace format carries NO NaN --
/// the grammar-NaN legs (Number("1.2.3")) stay in the bins (the
/// format_time precedent).
/// The wave-point type tag (the SVG-path-command domain: M / C / L —
/// the serde mirror rides the VERBATIM single-letter tags; the
/// expect boundary replaces the fallback panic arm).
#[derive(serde::Deserialize)]
enum WavePointTag {
    M,
    C,
    L,
}

fn wave_point_from_value(v: &Value) -> WavePoint {
    let tag: WavePointTag = serde_json::from_value(
        v.get("type")
            .cloned()
            .expect("the wave-point trace object carries the type tag"),
    )
    .expect("the wave-point trace carries a known type tag");
    let num = |key: &str| {
        v.get(key)
            .and_then(Value::as_f64)
            .expect("the wave-point trace carries the coordinate")
    };
    match tag {
        WavePointTag::M => WavePoint::M {
            x: num("x"),
            y: num("y"),
        },
        WavePointTag::C => WavePoint::C {
            x1: num("x1"),
            y1: num("y1"),
            x2: num("x2"),
            y2: num("y2"),
            x: num("x"),
            y: num("y"),
        },
        WavePointTag::L => WavePoint::L {
            x: num("x"),
            y: num("y"),
        },
    }
}

/// The wave-point render (the JS object shape back -- the type tag +
/// the variant's coordinates; the json_f64 lexing convention).
fn render_wave_point(p: &WavePoint) -> Value {
    match p {
        WavePoint::M { x, y } => {
            serde_json::json!({ "type": "M", "x": json_f64(*x), "y": json_f64(*y) })
        }
        WavePoint::C {
            x1,
            y1,
            x2,
            y2,
            x,
            y,
        } => serde_json::json!({
            "type": "C",
            "x1": json_f64(*x1),
            "y1": json_f64(*y1),
            "x2": json_f64(*x2),
            "y2": json_f64(*y2),
            "x": json_f64(*x),
            "y": json_f64(*y),
        }),
        WavePoint::L { x, y } => {
            serde_json::json!({ "type": "L", "x": json_f64(*x), "y": json_f64(*y) })
        }
    }
}

/// The GradientColorValue render (the Css/Rgb union -- the string /
/// array shape of the trace's untagged c union).
fn render_gradient_value(v: &GradientColorValue) -> Value {
    match v {
        GradientColorValue::Css(s) => Value::String(s.clone()),
        GradientColorValue::Rgb(rgb) => json_f64_array(*rgb),
    }
}

/// The flat trace entry -> the port GradientColor (the
/// TraceWorkspaceColor schema -- the B088-family flat entry; the c
/// union discrimination mirrors the get_gradient_for_workspace wiring).
fn gradient_from_trace_entry(c: &TraceWorkspaceColor) -> GradientColor {
    GradientColor {
        c: match &c.c {
            TraceColorValue::Css(s) => GradientColorValue::Css(s.clone()),
            TraceColorValue::Rgb(rgb) => GradientColorValue::Rgb(*rgb),
        },
        is_primary: c.is_primary,
        is_custom: c.is_custom,
        algorithm: c.algorithm.clone(),
        lightness: c.lightness,
    }
}

/// The Theme render (the Rust field names -- kind/gradient_colors/
/// opacity/texture/texture_type; the migration_utils spaceThemeJson
/// precedent: the JS type/gradientColors/textureType ride the Rust
/// keywords).
fn render_theme(theme: &Theme<GradientColor>) -> Value {
    serde_json::json!({
        "kind": theme.kind,
        "gradient_colors": theme
            .gradient_colors
            .iter()
            .map(render_gradient_color)
            .collect::<Vec<_>>(),
        "opacity": json_f64(theme.opacity),
        "texture": json_f64(theme.texture),
        "texture_type": theme.texture_type,
    })
}

/// The trace-side theme CALL shape (the fix_theme mutable domain --
/// `kind` is the port's OUTPUT constant ("gradient" -- getTheme :1873;
/// fixTheme never touches it), the wire fills it).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceThemeArg {
    gradient_colors: Vec<TraceWorkspaceColor>,
    opacity: f64,
    texture: f64,
    texture_type: String,
}

/// The `&'static str` texture-type decode: the port's signature demands
/// a 'static literal (every value in the original is a literal -- the
/// kTextures domain ["none", "grain", "sand", "denim", "tweed"],
/// gradient_generator.rs:281); an OUT-OF-DOMAIN trace value panics (the
/// trace-domain violation -- the house about.rs precedent).
fn texture_type_static(value: &str) -> &'static str {
    ["none", "grain", "sand", "denim", "tweed"]
        .iter()
        .copied()
        .find(|&known| known == value)
        .expect("the theme traces carry a kTextures literal")
}

/// The getJSONPos wiring (Q2425, geometry.rs:31): the pointer-position
/// JSON -- Math.round (the B084 js_round ties) + the JSON.stringify
/// number/null rules. The result rides as a STRING (the port's own
/// serialisation -- the NaN/null leg IS representable: the port renders
/// null itself). PURE -- zero legs.
pub(in crate::host::equivalence) fn wire_get_jsonpos(spec: &TraceSpec) -> Verdict {
    let x: f64 = serde_json::from_value(spec.call["x"].clone())
        .expect("the get_jsonpos traces carry the x operand");
    let y: f64 = serde_json::from_value(spec.call["y"].clone())
        .expect("the get_jsonpos traces carry the y operand");
    let actual = Value::String(get_jsonpos(x, y));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The getAngleFromPosition wiring (Q2433, geometry.rs:63): the
/// atan2-based pointer angle in degrees with the (angle + 360) % 360
/// normalization. The NaN-position leg stays in the bins (the trace
/// format carries no NaN). PURE.
pub(in crate::host::equivalence) fn wire_get_angle_from_position(spec: &TraceSpec) -> Verdict {
    let position: [f64; 2] = serde_json::from_value(spec.call["position"].clone())
        .expect("the get_angle_from_position traces carry the position operand");
    let center_position: [f64; 2] = serde_json::from_value(spec.call["center_position"].clone())
        .expect("the get_angle_from_position traces carry the center_position operand");
    let actual = json_f64(get_angle_from_position(position, center_position));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The getDistanceFromCenter wiring (Q2434, geometry.rs:77): the
/// Euclidean sqrt(dx^2 + dy^2). The NaN/overflow legs stay in the bins.
/// PURE.
pub(in crate::host::equivalence) fn wire_get_distance_from_center(spec: &TraceSpec) -> Verdict {
    let position: [f64; 2] = serde_json::from_value(spec.call["position"].clone())
        .expect("the get_distance_from_center traces carry the position operand");
    let center_position: [f64; 2] = serde_json::from_value(spec.call["center_position"].clone())
        .expect("the get_distance_from_center traces carry the center_position operand");
    let actual = json_f64(get_distance_from_center(position, center_position));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The wrap wiring (Q2460, geometry.rs:99): the radian wrap into
/// (-PI, PI] via the 2PI subtraction loops. The NaN pass-through leg
/// stays in the bins. PURE.
pub(in crate::host::equivalence) fn wire_wrap(spec: &TraceSpec) -> Verdict {
    let angle: f64 = serde_json::from_value(spec.call["angle"].clone())
        .expect("the wrap traces carry the angle operand");
    let actual = json_f64(wrap(angle));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The parseSinePath wiring (Q2395, wave_path.rs:206): the SVG path
/// string -> the Vec<WavePoint> (the M/C/L discriminants). The result
/// rides the JS object shape ({type, x, y} / {type, x1..y}); the
/// grammar-NaN legs stay in the bins -- the trace format carries no
/// NaN. PURE.
pub(in crate::host::equivalence) fn wire_parse_sine_path(spec: &TraceSpec) -> Verdict {
    let path_str: String = serde_json::from_value(spec.call["path_str"].clone())
        .expect("the parse_sine_path traces carry the path_str operand");
    let points = parse_sine_path(&path_str);
    let actual = Value::Array(points.iter().map(render_wave_point).collect());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The interpolateWavePath wiring (Q2511, wave_path.rs:88): the
/// line/sine path blend at progress t -- the M/C Y-blend around 27.3,
/// the L raw-y QUIRK, the inclusive 0.001/0.999 thresholds, the final
/// trim. The result rides as a STRING (the template-literal shape --
/// the NaN-progress leak leg stays in the bins). The exponential-
/// notation domain limit (JS "1e-7" vs Rust "0.0000001" -- FINDINGS
/// B093) is documented at the helper; the cells stay in the agreement
/// domain. PURE.
pub(in crate::host::equivalence) fn wire_interpolate_wave_path(spec: &TraceSpec) -> Verdict {
    let line_path: String = serde_json::from_value(spec.call["line_path"].clone())
        .expect("the interpolate_wave_path traces carry the line_path operand");
    let sine_path: String = serde_json::from_value(spec.call["sine_path"].clone())
        .expect("the interpolate_wave_path traces carry the sine_path operand");
    let sine_points: Vec<Value> = serde_json::from_value(spec.call["sine_points"].clone())
        .expect("the interpolate_wave_path traces carry the sine_points operand");
    let progress: f64 = serde_json::from_value(spec.call["progress"].clone())
        .expect("the interpolate_wave_path traces carry the progress operand");
    let points: Vec<WavePoint> = sine_points.iter().map(wave_point_from_value).collect();
    let actual = Value::String(interpolate_wave_path(
        &line_path, &sine_path, &points, progress,
    ));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The getTheme wiring (Q2480, theme_structure.rs:104): the
/// workspace-theme spec -- the truthiness filter over the Option
/// entries (the None entry = the undefined/null equivalent) + the
/// parameter passthrough. The T=GradientColor instantiation; the
/// result rides the Rust field names (the migration_utils
/// precedent). The texture_type decodes into
/// the 'static kTextures literal domain. PURE.
pub(in crate::host::equivalence) fn wire_get_theme(spec: &TraceSpec) -> Verdict {
    let colors: Vec<Option<TraceWorkspaceColor>> =
        serde_json::from_value(spec.call["colors"].clone())
            .expect("the get_theme traces carry the colors operand");
    let opacity: f64 = serde_json::from_value(spec.call["opacity"].clone())
        .expect("the get_theme traces carry the opacity operand");
    let texture: f64 = serde_json::from_value(spec.call["texture"].clone())
        .expect("the get_theme traces carry the texture operand");
    let texture_type: String = serde_json::from_value(spec.call["texture_type"].clone())
        .expect("the get_theme traces carry the texture_type operand");
    let theme = get_theme(
        colors
            .into_iter()
            .map(|c| c.map(|c| gradient_from_trace_entry(&c)))
            .collect(),
        opacity,
        texture,
        texture_type_static(&texture_type),
    );
    let actual = render_theme(&theme);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The fixTheme wiring (Q2495, theme_structure.rs:132): the in-place
/// primary repair -- &mut Theme in/out mirrors the JS mutation + the
/// `return theme` identity. The CALL carries the mutable domain (kind
/// is the output constant); the observable is the mutated theme. PURE
/// (the mutation is the port's own state -- no seam).
pub(in crate::host::equivalence) fn wire_fix_theme(spec: &TraceSpec) -> Verdict {
    let theme_arg: TraceThemeArg = serde_json::from_value(spec.call["theme"].clone())
        .expect("the fix_theme traces carry the theme operand");
    let mut theme = Theme {
        kind: "gradient",
        gradient_colors: theme_arg
            .gradient_colors
            .iter()
            .map(gradient_from_trace_entry)
            .collect(),
        opacity: theme_arg.opacity,
        texture: theme_arg.texture,
        texture_type: texture_type_static(&theme_arg.texture_type),
    };
    fix_theme(&mut theme);
    let actual = render_theme(&theme);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The getPrimaryColor wiring (Q2502, theme_structure.rs:151): the
/// first truthy isPrimary entry's c; the empty array -> undefined; else
/// the MIDDLE entry (floor len/2). The result rides the c union
/// (string/array) or null. PURE.
pub(in crate::host::equivalence) fn wire_get_primary_color(spec: &TraceSpec) -> Verdict {
    let colors: Vec<TraceWorkspaceColor> = serde_json::from_value(spec.call["colors"].clone())
        .expect("the get_primary_color traces carry the colors operand");
    let gradient_colors: Vec<GradientColor> =
        colors.iter().map(gradient_from_trace_entry).collect();
    let actual = match get_primary_color(&gradient_colors) {
        Some(value) => render_gradient_value(value),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The getMostDominantColor wiring (Q2489, theme_structure.rs:176): the
/// primary c; the STRING (Css) c is REPLACED by the native accent --
/// the SEAM rides the NativeAccent host adapter (the fresh-cache
/// resolver chain over the recorded color_to_rgba facts; the cache
/// layer itself is pinned by the native_accent family, NOT re-derived
/// here); the ARRAY (Rgb) c passes through. The empty palette -> null.
pub(in crate::host::equivalence) fn wire_get_most_dominant_color(spec: &TraceSpec) -> Verdict {
    let colors: Vec<TraceWorkspaceColor> = serde_json::from_value(spec.call["colors"].clone())
        .expect("the get_most_dominant_color traces carry the colors operand");
    let accent_color_pref: String = serde_json::from_value(spec.call["accent_color_pref"].clone())
        .expect("the get_most_dominant_color traces carry the accent_color_pref operand");
    let is_dark_mode: bool = serde_json::from_value(spec.call["is_dark_mode"].clone())
        .expect("the get_most_dominant_color traces carry the is_dark_mode operand");
    let allow_transparency_on_sidebar: bool = serde_json::from_value(
        spec.call["allow_transparency_on_sidebar"].clone(),
    )
    .expect("the get_most_dominant_color traces carry the allow_transparency_on_sidebar operand");
    let facts = color_facts_from_spec(spec);
    let native = NativeAccent::new(
        &accent_color_pref,
        is_dark_mode,
        allow_transparency_on_sidebar,
        facts,
    );
    let gradient_colors: Vec<GradientColor> =
        colors.iter().map(gradient_from_trace_entry).collect();
    let actual = match get_most_dominant_color(&gradient_colors, &native.native_accent_seam()) {
        Some(rgb) => json_f64_array(rgb),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The getSingleRGBColor wiring (Q2471, theme_structure.rs:208): the
/// isCustom passthrough (the c rides AS-IS) vs the colorStop(to_rgb)
/// path -- the to_rgb SEAM rides the ColorFacts adapter (the DONE
/// color_to_rgb Q2462 over the recorded color_to_rgba facts; the
/// unrecorded name -> the [0,0,0] fallback). The result rides the c
/// union (the non-custom path always yields Css). PURE + the facts
/// seam.
pub(in crate::host::equivalence) fn wire_get_single_rgbcolor(spec: &TraceSpec) -> Verdict {
    let entry: TraceWorkspaceColor = serde_json::from_value(spec.call["color"].clone())
        .expect("the get_single_rgbcolor traces carry the color operand");
    let color = gradient_from_trace_entry(&entry);
    let for_toolbar: bool = serde_json::from_value(spec.call["for_toolbar"].clone())
        .expect("the get_single_rgbcolor traces carry the for_toolbar operand");
    let allow_transparency_on_sidebar: bool = serde_json::from_value(
        spec.call["allow_transparency_on_sidebar"].clone(),
    )
    .expect("the get_single_rgbcolor traces carry the allow_transparency_on_sidebar operand");
    let can_be_transparent: bool = serde_json::from_value(spec.call["can_be_transparent"].clone())
        .expect("the get_single_rgbcolor traces carry the can_be_transparent operand");
    let layer_intensity: f64 = serde_json::from_value(spec.call["layer_intensity"].clone())
        .expect("the get_single_rgbcolor traces carry the layer_intensity operand");
    let underlay: [i32; 3] = serde_json::from_value(spec.call["underlay"].clone())
        .expect("the get_single_rgbcolor traces carry the underlay operand");
    let facts = color_facts_from_spec(spec);
    let actual = render_gradient_value(&get_single_rgbcolor(
        &color,
        for_toolbar,
        &facts.to_rgb_seam(),
        allow_transparency_on_sidebar,
        can_be_transparent,
        layer_intensity,
        underlay,
    ));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The titleColors wiring (Q2487, color_outputs.rs:206): the accent
/// tinted toward black (light) and white (dark) via the B084
/// blend_colors at kTextTint * 100 (exactly 12.0 -- the K_TEXT_TINT
/// doc). The result rides the {light, dark} object. PURE.
pub(in crate::host::equivalence) fn wire_title_colors(spec: &TraceSpec) -> Verdict {
    let accent_color: [f64; 3] = serde_json::from_value(spec.call["accent_color"].clone())
        .expect("the title_colors traces carry the accent_color operand");
    let titles = title_colors(accent_color);
    let actual = serde_json::json!({
        "light": json_f64_array(titles.light),
        "dark": json_f64_array(titles.dark),
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The toolbarTextStyles wiring (Q2488, color_outputs.rs:240): the
/// SELECTED titleColors half inside the rgba template at kTextOpacity
/// 0.9 -- the Rust seam COLLAPSES the --toolbox-textcolor style MAP to
/// the value string (the port's documented seam). PURE.
pub(in crate::host::equivalence) fn wire_toolbar_text_styles(spec: &TraceSpec) -> Verdict {
    let accent_color: [f64; 3] = serde_json::from_value(spec.call["accent_color"].clone())
        .expect("the toolbar_text_styles traces carry the accent_color operand");
    let is_dark_mode: bool = serde_json::from_value(spec.call["is_dark_mode"].clone())
        .expect("the toolbar_text_styles traces carry the is_dark_mode operand");
    let actual = Value::String(toolbar_text_styles(accent_color, is_dark_mode));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The getBrowserBg wiring (Q2477, color_outputs.rs:270): the named
/// arrow inside the gradient/base decision -- the VERBATIM background
/// strings; the platform compare is CASE-SENSITIVE (=== "linux"). The
/// seam parameters stand in for the closure captures (the
/// canBeTransparent/isDarkMode class getters, AppConstants.platform).
/// PURE.
pub(in crate::host::equivalence) fn wire_get_browser_bg(spec: &TraceSpec) -> Verdict {
    let can_be_transparent: bool = serde_json::from_value(spec.call["can_be_transparent"].clone())
        .expect("the get_browser_bg traces carry the can_be_transparent operand");
    let is_dark_mode: bool = serde_json::from_value(spec.call["is_dark_mode"].clone())
        .expect("the get_browser_bg traces carry the is_dark_mode operand");
    let platform: String = serde_json::from_value(spec.call["platform"].clone())
        .expect("the get_browser_bg traces carry the platform operand");
    let actual =
        Value::String(get_browser_bg(can_be_transparent, is_dark_mode, &platform).to_string());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

#[cfg(test)]
mod tests {
    use crate::host::equivalence::{run_spec, TraceSpec, Verdict};

    #[test]
    fn engine_spaces_match_verdict() {
        // The white luminance leg (EXACTLY 1 — the probe record;
        // the f64-vs-int lexing witness).
        let raw = serde_json::json!({
            "scenario": "inline_spaces",
            "port": "luminance",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"rgb": [255, 255, 255]},
            "expected": {"result": 1}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_spaces_divergence_verdict() {
        // The blend endpoint leg with the WRONG expected (the
        // JS tie 127.5 → 128 vs the truncated 127) — the engine
        // RECORDS the delta (it does not fail the run).
        let raw = serde_json::json!({
            "scenario": "inline_spaces_div",
            "port": "blend_colors",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"rgb1": [0, 0, 0], "rgb2": [255, 255, 255], "percentage": 50},
            "expected": {"result": [127, 127, 127]}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        let detail = match run_spec(&spec) {
            Verdict::Divergence { detail } => detail,
            other => format!("{other:?}"),
        };
        assert!(detail.contains("result: expected"), "the delta: {detail}");
    }

    #[test]
    fn engine_spaces_conversions_match_verdict() {
        // The to_gamma one-leg (Q2390): the f64 constant-rounding
        // quirk 0.9999999999999999 RECORDED VERBATIM (NOT 1.0 —
        // the oracle discipline). The lexeme also witnesses the
        // float_roundtrip serde_json feature: the lossy default
        // parser rounded this exact lexeme UP to 1.0 and faked a
        // divergence (the INTEGRATION-31 finding).
        let raw = serde_json::json!({
            "scenario": "inline_spaces_conv",
            "port": "to_gamma",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"c": 1},
            "expected": {"result": 0.9999999999999999}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_spaces_conversions_divergence_verdict() {
        // The rgb_to_oklab black leg with the WRONG expected
        // ([1,0,0] instead of the record [0,0,0]) — the engine
        // RECORDS the delta (it does not fail the run).
        let raw = serde_json::json!({
            "scenario": "inline_spaces_conv_div",
            "port": "rgb_to_oklab",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"color": [0, 0, 0]},
            "expected": {"result": [1, 0, 0]}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        let detail = match run_spec(&spec) {
            Verdict::Divergence { detail } => detail,
            other => format!("{other:?}"),
        };
        assert!(detail.contains("result: expected"), "the delta: {detail}");
    }

    #[test]
    fn engine_spaces_accent_match_verdict() {
        // The resolve_system_accent_color fixture leg (the B093 R1
        // pin shape): the Some-answer passthrough — the seam
        // receives the NAME "AccentColor" VERBATIM; the ColorFacts
        // adapter serves the recorded answer (the FACT-RESOLVER
        // pattern — INTEGRATION-32).
        let raw = serde_json::json!({
            "scenario": "inline_spaces_accent",
            "port": "resolve_system_accent_color",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {"color_to_rgba": {"AccentColor": [10, 20, 30]}},
            "call": {},
            "expected": {"result": [10, 20, 30]}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_spaces_accent_cache_divergence_verdict() {
        // The get_native_accent_color hex leg with the WRONG
        // cache_final — the engine RECORDS the cache delta (the
        // cache_final observable — the E2d witness shape; it does
        // not fail the run).
        let raw = serde_json::json!({
            "scenario": "inline_spaces_accent_div",
            "port": "get_native_accent_color",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {
                "cache_initial": null,
                "is_dark_mode": false,
                "allow_transparency_on_sidebar": false,
                "accent_color_pref": "#ff8800"
            },
            "expected": {"result": [255, 136, 0], "cache_final": [1, 2, 3]}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        let detail = match run_spec(&spec) {
            Verdict::Divergence { detail } => detail,
            other => format!("{other:?}"),
        };
        assert!(
            detail.contains("cache_final: expected"),
            "the delta: {detail}"
        );
    }

    #[test]
    fn engine_spaces_color_outputs_match_verdict() {
        // The hsb_to_rgb negative-hue leg (the B087 RAW-fmod quirk:
        // (-90, 1, 1) -> [-382, 0, 255] — the raw-hue `x` = -1.5
        // with NO clamp while the sector normalises; the pin rides
        // the trace VERBATIM — the wiring witnesses the parse +
        // the pure call shape).
        let raw = serde_json::json!({
            "scenario": "inline_spaces_color_outputs",
            "port": "hsb_to_rgb",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"hue": -90, "saturation": 1, "brightness": 1},
            "expected": {"result": [-382, 0, 255]}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_spaces_color_to_rgb_divergence_verdict() {
        // The color_to_rgb falsy leg (the B094 C3 pin shape) with
        // the WRONG expected — the engine RECORDS the delta (it
        // does not fail the run). The ColorFacts adapter serves
        // the recorded null (the falsy seam boundary).
        let raw = serde_json::json!({
            "scenario": "inline_spaces_color_to_rgb_div",
            "port": "color_to_rgb",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {"color_to_rgba": {"MissingColor": null}},
            "call": {"color": {"c": "MissingColor", "is_custom": false}},
            "expected": {"result": [1, 2, 3]}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        let detail = match run_spec(&spec) {
            Verdict::Divergence { detail } => detail,
            other => format!("{other:?}"),
        };
        assert!(detail.contains("result: expected"), "the delta: {detail}");
    }

    #[test]
    fn engine_spaces_media_match_verdict() {
        // The is_mica cache-HIT leg shape (the B097/W1 precedent —
        // the MISS-witness): the warm cache carries the recorded
        // true while the facts table is EMPTY — had the port fired
        // the seam, the adapter MISS domain would answer false; the
        // recorded true result + the zero seam-call count witness
        // the HIT (the E1-type machine-checked shape —
        // INTEGRATION-34).
        let raw = serde_json::json!({
            "scenario": "inline_spaces_media",
            "port": "is_mica",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"cache_initial": {"(-moz-windows-mica)": true}},
            "expected": {"result": true, "seam_calls": 0}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_spaces_media_seam_calls_divergence_verdict() {
        // The media_query cold-miss leg with the WRONG seam_calls
        // — the engine RECORDS the delta (the E1-type witness is
        // machine-checked; it does not fail the run).
        let raw = serde_json::json!({
            "scenario": "inline_spaces_media_div",
            "port": "media_query",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {"media_matches": {"(-moz-windows-mica)": true}},
            "call": {
                "query": "(-moz-windows-mica)",
                "cache_initial": null
            },
            "expected": {
                "result": {"matches": true},
                "cache_map_final": {"(-moz-windows-mica)": true},
                "seam_calls": 9
            }
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        let detail = match run_spec(&spec) {
            Verdict::Divergence { detail } => detail,
            other => format!("{other:?}"),
        };
        assert!(
            detail.contains("seam_calls: expected"),
            "the delta: {detail}"
        );
    }

    #[test]
    fn engine_spaces_picker_wbe_hit_lazy_verdict() {
        // The workspace_being_edited HIT-lazy leg shape (the B092
        // W1 precedent — the LAZINESS witness): the from_id HIT
        // fires the active seam ZERO times (the `or_else` short-
        // circuit) — the recorded seam_calls 1 pins it
        // mechanically (a fallback firing would answer 2).
        let raw = serde_json::json!({
            "scenario": "inline_spaces_picker_wbe",
            "port": "workspace_being_edited",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {
                "workspaces": {
                    "uuid-1": {"uuid": "uuid-1", "container_tab_id": 7}
                }
            },
            "call": {"initial": "uuid-1"},
            "expected": {
                "result": {"uuid": "uuid-1", "container_tab_id": 7},
                "seam_calls": 1
            }
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_spaces_picker_field_final_divergence_verdict() {
        // The invalidate leg with the WRONG field_final — the
        // engine RECORDS the delta (the wrapper distinguishes the
        // PRESENT null value from the ABSENT field; a wrong
        // expected triple is a divergence, not a crash).
        let raw = serde_json::json!({
            "scenario": "inline_spaces_picker_div",
            "port": "invalidate",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"cache_initial": [255.0, 0.0, 0.0]},
            "expected": {"result": null, "field_final": {"value": [1.0, 2.0, 3.0]}}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        let detail = match run_spec(&spec) {
            Verdict::Divergence { detail } => detail,
            other => format!("{other:?}"),
        };
        assert!(
            detail.contains("field_final: expected"),
            "the delta: {detail}"
        );
    }

    #[test]
    fn engine_spaces_handler_open_sequence_verdict() {
        // The handle_panel_open leg shape (the Q2510 pin): the
        // init seam fires SYNCHRONOUSLY, the timer registers the
        // VERBATIM 200 delay, the update seam stays SILENT (the
        // deferred firing is caller-side — the recorded sequence
        // proves it mechanically).
        let raw = serde_json::json!({
            "scenario": "inline_spaces_handler_open",
            "port": "handle_panel_open",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {},
            "expected": {
                "result": [{"action": "init_theme_picker"}],
                "delays": [200.0]
            }
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_spaces_handler_close_falsy_quirk_verdict() {
        // The handle_panel_close P5 quirk witness: the "" id is
        // JS-FALSY — the block SKIPS and the field SURVIVES (a
        // naive is_some() would overwrite it); the recorded
        // sequence carries ONLY the unconditional uninit.
        let raw = serde_json::json!({
            "scenario": "inline_spaces_handler_close_p5",
            "port": "handle_panel_close",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"updated": false, "initial": ""},
            "expected": {
                "result": [{"action": "uninit_theme_picker"}],
                "field_final": {"value": ""}
            }
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_spaces_theme_is_dark_mode_guard_verdict() {
        // The is_dark_mode guard leg (the Q2402 pin): the private
        // window returns dark REGARDLESS of the scheme/media seams
        // (the :347 guard wins over the switch + the fall-through).
        let raw = serde_json::json!({
            "scenario": "inline_spaces_theme_is_dark_guard",
            "port": "is_dark_mode",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"is_private_window": true, "window_scheme_type": 2, "prefers_dark_matches": false},
            "expected": {"result": true}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_spaces_theme_toolbar_raw_dark_verdict() {
        // The toolbar raw leg (the Q2446 pin): dark + transparency
        // -> [23, 23, 26, 0.6] — the integer channels take the
        // integer lexical form, 0.6 stays fractional.
        let raw = serde_json::json!({
            "scenario": "inline_spaces_theme_toolbar_raw_dark",
            "port": "get_toolbar_modified_base_raw",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"allow_transparency_on_sidebar": true, "is_dark_mode": true},
            "expected": {"result": [23, 23, 26, 0.6]}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_spaces_harmony_gate1_remove_verdict() {
        // The gate-1 remove leg (the Q2432 witness): complementary
        // selected ([180] — 1 angle) -> the find target is
        // angles.length - 1 = 0 -> the FIRST zero-angle entry is
        // floating (the :1028-1031 find-by-minus-one semantics).
        let raw = serde_json::json!({
            "scenario": "inline_spaces_harmony_gate1_remove",
            "port": "get_color_harmony_type",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"num_dots": 2, "dots_len": 2, "use_harmony": "complementary", "action": "remove"},
            "expected": {"result": {"harmony_type": "floating", "angles": []}}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }

    #[test]
    fn engine_spaces_harmony_dead_leg_verdict() {
        // The dead-leg witness (the Q2432 quirk 3): gate-2 remove
        // with numDots=1 — the find-first-match returns
        // complementary (the FIRST one-angle entry), so the
        // analogous reassignment at :1051-1052 is UNREACHABLE with
        // the static table (analogous sits fourth, two angles).
        let raw = serde_json::json!({
            "scenario": "inline_spaces_harmony_dead_leg",
            "port": "get_color_harmony_type",
            "source": "hand-fixture",
            "js_origin": "inline witness",
            "facts": {},
            "call": {"num_dots": 1, "dots_len": 1, "use_harmony": "", "action": "remove"},
            "expected": {"result": {"harmony_type": "complementary", "angles": [180]}}
        });
        let spec: TraceSpec = serde_json::from_value(raw).expect("the inline spec parses");
        assert_eq!(run_spec(&spec), Verdict::Match);
    }
}
