// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SPACES family wirings — THREE slices of `ZenGradientGenerator.mjs`:
//! the colour-compositing slice (INTEGRATION-30): luminance Q2472,
//! contrast_ratio Q2474, blend_colors Q2475, composite_over_underlay
//! Q2456; the colour-conversions slice (INTEGRATION-31): the
//! sRGB/linear/Oklab transfer pair to_linear Q2389 + to_gamma Q2390,
//! the 0-255 channel pair srgb_to_linear Q2391 + linear_to_srgb
//! Q2392, and the Oklab round-trip rgb_to_oklab Q2393 + oklab_to_rgb
//! Q2394; and the accent slice (INTEGRATION-32): resolve_system_accent_color
//! Q2498 + get_native_accent_color Q2340 — the FIRST ADAPTER-SERVED
//! wirings (the ColorFacts FACT-RESOLVER, src/host/spaces.rs, serves
//! the recorded color_to_rgba answers as the seam closures the ports
//! take). The compositing + conversion ports are PURE (every operand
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

use super::{compare_result, json_f64, json_f64_array, merge_details, verdict, TraceSpec, Verdict};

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
}
