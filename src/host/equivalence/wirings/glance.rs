// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The GLANCE family wirings — the FIRST slice of the
//! ZenGlanceManager.mjs family (the largest uncovered family,
//! 86 DONE ports): the PURE animation-math cluster —
//! easeOutCubic Q1242 + springEase Q1243 (manager_easing) and
//! settling Q1247 + sampleAt Q1248 + calculateDistance Q1249
//! (manager_spring). ALL FIVE ports are PURE — NO legs (the
//! absence IS the witness). The seam-heavy producers
//! (openingVisualDuration Q1244, openingSpring Q1245,
//! softenSettle Q1246) stay for slice 2.
//!
//! FLOAT CONVENTION (the json_f64 house rule): integer-valued
//! f64 results ride as JSON INTEGERS; non-integer results ride
//! full-precision decimals (the IEEE double round-trip); NaN
//! results ride null (the serde_json From<f64> maps NaN to
//! Null). A NaN INPUT rides JSON null — the wire reads it as
//! Option<f64> and maps None to f64::NAN (the trace-side
//! convention of this slice; the host state never fabricates
//! the spring samples — they ride the call).

use serde_json::Value;

use crate::zen::common::spring_ops::SpringProgressSample;
use crate::zen::glance::manager_easing::{ease_out_cubic, spring_ease};
use crate::zen::glance::manager_spring::{
    calculate_distance, opening_spring, opening_visual_duration, sample_at, settling,
    soften_settle, SpringSample,
};

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};

/// The Q1242 ease_out_cubic wiring — the sixth-power ease-out:
/// `1 - Math.pow(1 - t, 6)` — the name says "Cubic" but the
/// OBSERVED exponent is 6 (recorded in the port docs; the name
/// is NOT "fixed"). Result: the float answer (json_f64).
pub(in crate::host::equivalence) fn wire_manager_easing_ease_out_cubic(
    spec: &TraceSpec,
) -> Verdict {
    let t: f64 = serde_json::from_value(spec.call["t"].clone())
        .expect("the ease_out_cubic trace carries the t operand");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(ease_out_cubic(t))),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1243 spring_ease wiring — the spring-sample lookup:
/// `spring[Math.round(x * (spring.length - 1))]` — the samples
/// are the INJECTED host state (they ride the call, never
/// fabricated); Math.round = floor(x + 0.5) (Math.round(-0.5) =
/// -0.0 — index-equivalent to 0); an out-of-range or NaN index
/// yields undefined — the port models None (null); the empty
/// spring gives length - 1 = -1 WITHOUT a usize underflow.
/// Result: the sample or null.
pub(in crate::host::equivalence) fn wire_manager_easing_spring_ease(spec: &TraceSpec) -> Verdict {
    let spring: Vec<f64> = serde_json::from_value(spec.call["spring"].clone())
        .expect("the spring_ease trace carries the spring samples");
    // The NaN x rides JSON null (the trace-side convention).
    let x: f64 = serde_json::from_value::<Option<f64>>(spec.call["x"].clone())
        .expect("the spring_ease trace carries the x operand (null = NaN)")
        .unwrap_or(f64::NAN);
    let answer_json = match spring_ease(&spring, x) {
        Some(sample) => json_f64(sample),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1247 settling wiring — the smoothstep settle-softening:
/// t^2(3 − 2t) over the ramp [arrival − blend, arrival + blend];
/// t = min(1, max(0, (position − (arrival − blend)) / (2 *
/// blend))) — the captured arrival/blend become parameters (the
/// in-file arrow-function model). JS Math.min/max PROPAGATE NaN
/// while Rust clamp would PANIC — the port's explicit NaN guard
/// keeps the JS semantics. A NaN position rides JSON null.
/// Result: the float answer (NaN rides null).
pub(in crate::host::equivalence) fn wire_manager_spring_settling(spec: &TraceSpec) -> Verdict {
    let position: f64 = serde_json::from_value::<Option<f64>>(spec.call["position"].clone())
        .expect("the settling trace carries the position (null = NaN)")
        .unwrap_or(f64::NAN);
    let arrival: f64 = serde_json::from_value(spec.call["arrival"].clone())
        .expect("the settling trace carries the arrival");
    let blend: f64 = serde_json::from_value(spec.call["blend"].clone())
        .expect("the settling trace carries the blend");
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json_f64(settling(position, arrival, blend)),
        ),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1248 sample_at wiring — the linear interpolation with
/// the JS indexing semantics: values[low] + (values[high] −
/// values[low]) * (index − low); low = floor(index); high =
/// min(length − 1, low + 1); an out-of-range or NaN index yields
/// undefined — the arithmetic consumer turns it into NaN (the
/// js_index guard). A NaN index rides JSON null. Result: the
/// float answer (NaN rides null).
pub(in crate::host::equivalence) fn wire_manager_spring_sample_at(spec: &TraceSpec) -> Verdict {
    let values: Vec<f64> = serde_json::from_value(spec.call["values"].clone())
        .expect("the sample_at trace carries the values table");
    let index: f64 = serde_json::from_value::<Option<f64>>(spec.call["index"].clone())
        .expect("the sample_at trace carries the index (null = NaN)")
        .unwrap_or(f64::NAN);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(sample_at(&values, index))),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1249 calculate_distance wiring — the Euclidean distance:
/// sqrt(dx^2 + dy^2); the position objects carry {x, y, width,
/// height} at the caller but ONLY .x/.y are read here (the
/// parameters decompose to scalars — the hash2/px-py
/// convention). Math.sqrt is correctly rounded per ECMA-262 —
/// the Rust sqrt matches bit-for-bit for the pinned domain.
/// Result: the float answer.
pub(in crate::host::equivalence) fn wire_manager_spring_calculate_distance(
    spec: &TraceSpec,
) -> Verdict {
    let start_x: f64 = serde_json::from_value(spec.call["start_x"].clone())
        .expect("the calculate_distance trace carries the start x");
    let start_y: f64 = serde_json::from_value(spec.call["start_y"].clone())
        .expect("the calculate_distance trace carries the start y");
    let end_x: f64 = serde_json::from_value(spec.call["end_x"].clone())
        .expect("the calculate_distance trace carries the end x");
    let end_y: f64 = serde_json::from_value(spec.call["end_y"].clone())
        .expect("the calculate_distance trace carries the end y");
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json_f64(calculate_distance(start_x, start_y, end_x, end_y)),
        ),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1244 opening_visual_duration wiring — the private
/// getter over the ALREADY ported springVisualDuration seam
/// (Q0791): the springProgress closure is called ONCE with
/// (1000, 0.2) — the VERBATIM GLANCE_OPEN_BOUNCE; the leg
/// records the call (name:duration:bounce — the Rust Display
/// float form); the result is the RATIO arithmetic
/// (duration / (sample duration / 1000) — the dyadic fixture
/// durations keep it EXACT). Legs: the seam call.
pub(in crate::host::equivalence) fn wire_manager_spring_opening_visual_duration(
    spec: &TraceSpec,
) -> Verdict {
    let glance_animation_duration: f64 =
        serde_json::from_value(spec.call["glance_animation_duration"].clone())
            .expect("the opening_visual_duration trace carries the animation duration");
    let sample_duration: f64 = serde_json::from_value(spec.call["sample_duration"].clone())
        .expect("the opening_visual_duration trace carries the sample duration");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = opening_visual_duration(glance_animation_duration, |d, b| {
        legs.borrow_mut().push(format!("spring_progress:{d}:{b}"));
        SpringProgressSample {
            duration: sample_duration,
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1245 opening_spring wiring — the private method over
/// the springProgress seam: the closure is called TWICE per
/// invocation (the P7a sequence — (1000, 0.2) FIRST inside
/// the openingVisualDuration getter, (ovd, 0.2) SECOND
/// direct); the legs record BOTH calls in order; the first
/// sample's progress is IGNORED (the duration-only adapter
/// consumes .duration); the result render carries the
/// softened progress + the passthrough duration.
pub(in crate::host::equivalence) fn wire_manager_spring_opening_spring(
    spec: &TraceSpec,
) -> Verdict {
    let glance_animation_duration: f64 =
        serde_json::from_value(spec.call["glance_animation_duration"].clone())
            .expect("the opening_spring trace carries the animation duration");
    let first_progress: Vec<f64> = serde_json::from_value(spec.call["first_progress"].clone())
        .expect("the opening_spring trace carries the first sample progress");
    let first_duration: f64 = serde_json::from_value(spec.call["first_duration"].clone())
        .expect("the opening_spring trace carries the first sample duration");
    let second_progress: Vec<f64> = serde_json::from_value(spec.call["second_progress"].clone())
        .expect("the opening_spring trace carries the second sample progress");
    let second_duration: f64 = serde_json::from_value(spec.call["second_duration"].clone())
        .expect("the opening_spring trace carries the second sample duration");
    let counter = std::cell::RefCell::new(0usize);
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = opening_spring(glance_animation_duration, |d, b| {
        let idx = *counter.borrow();
        *counter.borrow_mut() += 1;
        legs.borrow_mut().push(format!("spring_progress:{d}:{b}"));
        let (progress, duration) = if idx == 0 {
            (&first_progress, first_duration)
        } else {
            (&second_progress, second_duration)
        };
        SpringSample {
            progress: progress.clone(),
            duration,
        }
    });
    let observed = legs.borrow().clone();
    let answer_json = serde_json::json!({
        "progress": answer.progress.iter().map(|&v| json_f64(v)).collect::<Vec<Value>>(),
        "duration": json_f64(answer.duration),
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1246 soften_settle wiring — the settle replay: PURE
/// (NO legs — the absence IS the witness); the samples ride
/// the call (injected host state); the expected side for the
/// full-run cells is the step-by-step mirror (lesson 39);
/// the result render: the json_f64 array (the last element
/// FORCED to 1).
pub(in crate::host::equivalence) fn wire_manager_spring_soften_settle(spec: &TraceSpec) -> Verdict {
    let progress: Vec<f64> = serde_json::from_value(spec.call["progress"].clone())
        .expect("the soften_settle trace carries the progress samples");
    let answer = soften_settle(progress);
    let rendered = Value::Array(answer.iter().map(|&v| json_f64(v)).collect::<Vec<Value>>());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}
