// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SPACES family wirings — the colour-compositing slice of
//! `ZenGradientGenerator.mjs` (INTEGRATION-30): luminance Q2472,
//! contrast_ratio Q2474, blend_colors Q2475, composite_over_underlay
//! Q2456 — the PURE ports (the state reads alpha/underlay ride the
//! call — the P6c/B082/B083 call-site resolution), so the seam-free
//! wiring shape applies (the format_relative_time precedent). The
//! composite_exact Q2457 port is DEFERRED: the original is the
//! PRIVATE #compositeExact (the only caller :1636 rides the DOM
//! #paintAlpha path — the oracle route stays closed; a fixture
//! slice may follow).

use crate::zen::spaces::color_compositing::{
    blend_colors, composite_over_underlay, contrast_ratio, luminance,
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
}
