// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SPACES family wirings — FOUR slices of `ZenGradientGenerator.mjs`:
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
//! color_to_rgba answers into the typeof-c discriminator seam). The
//! compositing + conversion + converter ports are PURE (every operand
//! rides the call — no seam, no state read), so the seam-free wiring
//! shape applies (the format_relative_time precedent). The
//! composite_exact Q2457 port is DEFERRED: the original is the
//! PRIVATE #compositeExact (the only caller :1636 rides the DOM
//! #paintAlpha path — the oracle route stays closed; a fixture slice
//! may follow).

use crate::host::spaces::ColorFacts;
use crate::zen::spaces::accent_color::{get_native_accent_color, resolve_system_accent_color};
use crate::zen::spaces::color_compositing::{
    blend_colors, composite_over_underlay, contrast_ratio, luminance,
};
use crate::zen::spaces::color_conversions::{
    linear_to_srgb, oklab_to_rgb, rgb_to_oklab, srgb_to_linear, to_gamma, to_linear,
};
use crate::zen::spaces::color_outputs::{hex_to_rgb, hsb_to_rgb};
use crate::zen::spaces::theme_structure::{color_to_rgb, GradientColor, GradientColorValue};

use serde::Deserialize;

use super::{compare_result, json_f64, json_f64_array, merge_details, verdict, TraceSpec, Verdict};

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
}
