// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The UI-MANAGER family wirings — slice 1 of the ZenUIManager
//! family (the spring cluster: `ZenUIManager.mjs` :201-222 /
//! :213-217 / :234-237 / :249-290; the Rust ports live in
//! `common/spring_ops.rs`). The FOUR wire-ports:
//! springProgress (the PURE unit-spring sampler — the FULL
//! sample shape {progress, duration} rides the result; every
//! f64 element rides the json_f64 integral-lexeme
//! normalization — the forced last sample 1 and progress[0] 0
//! serialize as INTEGERS), springVisualDuration (the
//! spring_progress seam — the leg carries the (1000, resolved
//! bounce) pair; the result is the ratio division duration /
//! (sample.duration / 1000)), map (the PURE lerp
//! `from + (to - from) * p` + the clamp branch — the
//! per-property `opacity` flag rides the call as the resolved
//! bool) and animateSpring (the elementAnimate seam — the
//! leg records the params tuple {settle, delay, fill, linear}
//! FIRST, then the sampled map per property, SORTED keys
//! (the deterministic serialization choice — the port's
//! HashMap is last-wins faithful per its doc; the values
//! ride the Rust Display lexical form); the element carrier
//! AnimatedElement is the OPAQUE unit — the forward is
//! witnessed by the seam call, not by value comparison (the
//! port doc records the limitation); the result null — the
//! JS promise rides host-side).
//!
//! The family holds TWENTY DONE ports in SIX Rust files
//! (spring_ops.rs 4 — THIS slice; toast_delegates.rs 2;
//! tabs_toolbar.rs 1; popup_tracking.rs 2; urlbar_delegates.rs
//! 10; ui_text.rs 1) — slice 2 (the urlbar cluster) and
//! slice 3 (the toast + popup-tracking + toolbar + text
//! remainder) follow; the family closes at 20/20.
//!
//! The f64 class (B091 — RECORDED, NOT fixed): the spring
//! math is transcendental (exp/log/cos/sin); the trace
//! generator replicates the JS semantics on python (the
//! double pin) mirroring the port's IEEE choices (`x * x` for
//! `** 2`, the ordered clamp); the harness run is the final
//! arbiter — a ULP delta would be RECORDED as a host
//! divergence and the expected pinned to the RUST value (the
//! B091 discipline — the witness tests pin the Rust values
//! too). The branch discontinuity at zeta = 1 (the probe P8
//! jump of over 2× — bounce 0 vs 4e-10) is NOT traced (the
//! 4e-10 bounce would ride a leg whose Display form the python
//! mirror cannot reproduce exactly — the witness bin pins
//! that quirk).

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::common::spring_ops::{
    animate_spring, map, spring_progress, spring_visual_duration, AnimatedElement,
    SpringProgressSample,
};
use serde_json::Value;
use std::cell::RefCell;

/// The Q0792 springProgress wiring — the PURE unit-spring
/// sampler (:249-290): the FULL sample {progress, duration}
/// rides the result (the json_f64 normalization per element —
/// the forced last sample and progress[0] are INTEGERS); the
/// damping clamp + the zeta=1 branch discontinuity + the 60-
/// iteration bisection + the 120Hz floor all ride the port
/// (the QUIRKS class — the port doc records them); the
/// result is the sample object.
pub(in crate::host::equivalence) fn wire_ui_manager_spring_progress(spec: &TraceSpec) -> Verdict {
    let duration: f64 = serde_json::from_value(spec.call["duration"].clone())
        .expect("the spring_progress trace carries the duration");
    let bounce: f64 = serde_json::from_value(spec.call["bounce"].clone())
        .expect("the spring_progress trace carries the bounce");
    let full = spring_progress(duration, bounce);
    let actual = serde_json::json!({
        "progress": full.progress.iter().map(|v| json_f64(*v)).collect::<Vec<Value>>(),
        "duration": json_f64(full.duration),
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0791 springVisualDuration wiring — the visual-duration
/// ratio (:234-237): the spring_progress seam leg carries the
/// (1000, resolved-bounce) pair (the JS default bounce = 0 —
/// the None rides the port-side unwrap_or); the result is
/// duration / (sample.duration / 1000) — the single division
/// (IEEE-exact — the generator's python mirror is
/// bit-identical).
pub(in crate::host::equivalence) fn wire_ui_manager_spring_visual_duration(
    spec: &TraceSpec,
) -> Verdict {
    let duration: f64 = serde_json::from_value(spec.call["duration"].clone())
        .expect("the spring_visual_duration trace carries the duration");
    let bounce: Option<f64> = serde_json::from_value(spec.call["bounce"].clone())
        .expect("the spring_visual_duration trace carries the bounce");
    let answer: f64 = serde_json::from_value(spec.call["spring_progress_answer"].clone())
        .expect("the spring_visual_duration trace carries the sample answer");
    let legs = RefCell::new(Vec::<String>::new());
    let result = spring_visual_duration(duration, bounce, |d, b| {
        legs.borrow_mut()
            .push(format!("spring_progress:{}:{}", d, b));
        SpringProgressSample { duration: answer }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0790 map wiring — the PURE progress-sample lerp
/// (:213-217 — the arrow NESTED inside animateSpring, lifted
/// as the free function): value = from + (to - from) * p
/// (VERBATIM) -> the clamp branch (the flag `property ===
/// "opacity"` resolved host-side; the clamp bounds 0/1 are
/// VERBATIM — they do NOT scale with from/to — RECORDED).
/// The arithmetic is IEEE-exact (the python mirror is
/// bit-identical).
pub(in crate::host::equivalence) fn wire_ui_manager_map(spec: &TraceSpec) -> Verdict {
    let p: f64 = serde_json::from_value(spec.call["p"].clone())
        .expect("the map trace carries the progress sample");
    let from: f64 = serde_json::from_value(spec.call["from"].clone())
        .expect("the map trace carries the from value");
    let to: f64 = serde_json::from_value(spec.call["to"].clone())
        .expect("the map trace carries the to value");
    let clamp: bool = serde_json::from_value(spec.call["clamp"].clone())
        .expect("the map trace carries the clamp flag");
    let result = map(p, from, to, clamp);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(result)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0789 animateSpring wiring — the spring animation
/// sampler (:201-222): the INTERNAL delegation to the DONE
/// spring_progress port (the settle leg rides the elementAnimate
/// seam call); the keyframes pairs ride the call as
/// [property, [from, to]] lists (the host-extracted shape —
/// the JS object maps to the port's HashMap last-wins
/// faithful); the clamp flag per property (`opacity` —
/// VERBATIM); the elementAnimate seam (Q0788 NOT_STARTED —
/// the closure-injection precedent) records the params tuple
/// FIRST ({settle, delay, fill, easing "linear" — the easing
/// literal VERBATIM, fixed by the call site}) then the
/// sampled map per property, SORTED keys (the deterministic
/// serialization — the HashMap iteration order is NOT
/// observable); the AnimatedElement carrier is the OPAQUE
/// unit (no identity rides the leg — the port doc records
/// the limitation); the result null (the JS promise rides
/// host-side — the B366 settle precedent).
pub(in crate::host::equivalence) fn wire_ui_manager_animate_spring(spec: &TraceSpec) -> Verdict {
    let keyframes: Vec<(String, (f64, f64))> =
        serde_json::from_value(spec.call["keyframes"].clone())
            .expect("the animate_spring trace carries the keyframes");
    let duration: f64 = serde_json::from_value(spec.call["duration"].clone())
        .expect("the animate_spring trace carries the duration");
    let bounce: f64 = serde_json::from_value(spec.call["bounce"].clone())
        .expect("the animate_spring trace carries the bounce");
    let delay: f64 = serde_json::from_value(spec.call["delay"].clone())
        .expect("the animate_spring trace carries the delay");
    let fill: String = serde_json::from_value(spec.call["fill"].clone())
        .expect("the animate_spring trace carries the fill");
    let legs = RefCell::new(Vec::<String>::new());
    animate_spring(
        AnimatedElement,
        &keyframes,
        duration,
        bounce,
        delay,
        &fill,
        |_element, sampled, params| {
            let mut keys: Vec<&String> = sampled.keys().collect();
            keys.sort();
            let mut parts = vec![format!(
                "element_animate:{}:{}:{}:{}",
                params.duration, params.delay, params.fill, params.easing
            )];
            for key in keys {
                let values = sampled[key]
                    .iter()
                    .map(|value| value.to_string())
                    .collect::<Vec<String>>()
                    .join(",");
                parts.push(format!("{key}:{values}"));
            }
            legs.borrow_mut().push(parts.join(":"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
