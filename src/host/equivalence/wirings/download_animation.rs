// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The DOWNLOAD-ANIMATION family wirings — INTEGRATION-188
//! (the FIVE DONE queue rows over the ONE port file
//! ZenDownloadAnimation.mjs: createArcAnimationSequence Q1013
//! :280-349 + easeInOutQuad Q1014 :292-294 + cleanArcAnimation
//! Q1015 :356-358 + cleanBoxAnimationState Q1019 :506-513 +
//! cleanBoxAnimation Q1020 :515-527 — download_animation.rs
//! :241 + :30 + :51 + :121 + :159).
//!
//! The EASING cell is pure arithmetic (the ternary branch shape —
//! the branches AGREE at the boundary 0.5; the in-file function
//! captures NOTHING — the free-function model; the JSON number
//! shape carries FINITE witnesses only — the NaN/Inf branch
//! semantics stay witness-only). The ARC chain walks the
//! steps+1 = 61 INCLUSIVE keyframes (the VERBATIM consts
//! ARC_STEPS 60 / SCALE_END 0.45); the f64 float dust rides the
//! witness rows (the >1 pre-fade opacity, the 2.220446049250313e-16
//! final opacity, the 0.44999999999999996 final scale — RECORDED
//! NOT fixed); the DOWN domain carries the RECORDED libm atan2
//! last-ulp divergence (the trace pins the RUST value per the
//! house convention). clean_arc_animation is the pure seam
//! delegation (the WHOLE body element.remove() — NO witness bin,
//! the b153 precedent; the wire mirrors the one-line body; the
//! opaque carrier is NOT fabricated DOM). The BOX-PAIR mirrors
//! the class-private field triple (#boxAnimationElement /
//! #boxAnimationTimeoutId / #isBoxAnimationRunning — the B171
//! leading-# convention DROPPED) as the caller-owned
//! BoxAnimationState carrier (the written-state convention): the
//! state reset is the ORDER pin (the element null UNCONDITIONAL —
//! the gated timeout clear — the flag false); QUIRK S5 (recorded
//! NOT fixed): the JS truthy gate skips the id 0 (falsy) while
//! the Rust Option gate FIRES on Some(0) — host-contract-only
//! (the absent handle maps to None). clean_box_animation: the &&
//! short-circuit (the nullish element skips the is-connected DOM
//! read TOO), the try/catch with the VERBATIM console.error
//! template interpolated AT the port (QUIRK C10 recorded NOT
//! fixed: the second console arg — redundant with the
//! interpolation — rides host-side), the UNCONDITIONAL sibling
//! :526 wired to the REAL clean_box_animation_state port (the I1
//! integration pin — the same-batch side-effectful sibling → the
//! BARE dispatch seam, the B410/B411 precedent). Witness: the
//! FOUR family bins zen_downloads_{ease_in_out_quad,
//! clean_box_animation_state,clean_box_animation,
//! arc_animation_sequence}_tests (34 tests — the bins ARE the
//! contract table; the NaN/Inf/zero-domain/stateless probes stay
//! witness-only).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::downloads::{
    clean_arc_animation, clean_box_animation, clean_box_animation_state,
    create_arc_animation_sequence, ease_in_out_quad, ArcAnimationElement, BoxAnimationElement,
    BoxAnimationState,
};
use serde_json::Value;
use std::cell::RefCell;

/// The file-local bool reader (the house f_* pattern).
fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .expect("the download_animation trace carries the bool field")
}

/// The file-local numeric reader (the house f_* pattern).
fn f_f64(call: &Value, key: &str) -> f64 {
    call[key]
        .as_f64()
        .expect("the download_animation trace carries the numeric field")
}

/// The file-local optional-string reader (null OR absent -> None —
/// the house f_* pattern).
fn f_opt_str(call: &Value, key: &str) -> Option<String> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(value) => Some(
            value
                .as_str()
                .expect("the download_animation trace carries the optional string")
                .to_string(),
        ),
    }
}

/// The file-local optional-u64 reader (null OR absent -> None —
/// the absent timeout handle; the house f_* pattern).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(value) => Some(
            value
                .as_u64()
                .expect("the download_animation trace carries the optional timeout id"),
        ),
    }
}

/// The file-local row-index reader (the arc-chain witness rows).
fn f_rows(call: &Value, key: &str) -> Vec<usize> {
    call[key]
        .as_array()
        .expect("the download_animation trace carries the row-index array")
        .iter()
        .map(|row| {
            row.as_u64()
                .expect("every row index is an integer")
                .try_into()
                .expect("every row index fits usize")
        })
        .collect()
}

/// The post-state render of the box carrier (the element leg —
/// the unit carrier has NO identity: the observable is the
/// presence; the timeout leg rides the id or null; the flag leg).
fn render_state(state: &BoxAnimationState) -> Value {
    serde_json::json!({
        "element": state.element.is_some(),
        "timeout_id": state.timeout_id,
        "is_running": state.is_running,
    })
}

// ================================================================
// The easing cell (Q1014 — pure arithmetic)
// ================================================================

/// The Q1014 ease_in_out_quad wiring — the ternary branch shape
/// (:292-294): the FIRST branch 2 * t * t, the SECOND branch
/// -1 + (4 - 2 * t) * t; the branches AGREE at 0.5 (continuous —
/// observation, pinned). NO legs, NO range guard (the original is
/// total on f64 — none added).
pub(in crate::host::equivalence) fn wire_download_animation_ease_in_out_quad(
    spec: &TraceSpec,
) -> Verdict {
    let t = f_f64(&spec.call, "t");
    let eased = ease_in_out_quad(t);
    let result = serde_json::Number::from_f64(eased)
        .map(Value::Number)
        .expect("the easing witness row is finite (JSON-number shape)");
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// The arc-side cells (Q1015 delegation / Q1013 keyframe chain)
// ================================================================

/// The Q1015 clean_arc_animation wiring — the pure seam delegation
/// (:356-358): the WHOLE body is element.remove() — the remove
/// seam fires EXACTLY ONCE; NO return (null); the opaque carrier
/// is NOT fabricated DOM. NO witness bin (the b153 precedent —
/// the wire mirrors the one-line body VERBATIM).
pub(in crate::host::equivalence) fn wire_download_animation_clean_arc_animation(
    spec: &TraceSpec,
) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    clean_arc_animation(&ArcAnimationElement, |_element| {
        legs.borrow_mut().push("remove".to_string());
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1013 create_arc_animation_sequence wiring — the 61-entry
/// INCLUSIVE keyframe chain (:280-349): the wire builds the chain
/// from the call fields and renders the length + the witness rows
/// the trace pins (the f64 float dust rides the rows RECORDED NOT
/// fixed; the DOWN domain carries the libm atan2 last-ulp
/// divergence — the RUST value pins). NO legs (the pure builder).
pub(in crate::host::equivalence) fn wire_download_animation_create_arc_animation_sequence(
    spec: &TraceSpec,
) -> Verdict {
    let distance_x = f_f64(&spec.call, "distance_x");
    let distance_y = f_f64(&spec.call, "distance_y");
    let arc_height = f_f64(&spec.call, "arc_height");
    let should_arc_downward = f_bool(&spec.call, "should_arc_downward");
    let opacity_rows = f_rows(&spec.call, "opacity_rows");
    let transform_rows = f_rows(&spec.call, "transform_rows");
    let sequence =
        create_arc_animation_sequence(distance_x, distance_y, arc_height, should_arc_downward);
    let mut opacity_map = serde_json::Map::new();
    for row in &opacity_rows {
        let value = serde_json::Number::from_f64(
            *sequence
                .opacity
                .get(*row)
                .expect("the trace row index is within the chain"),
        )
        .map(Value::Number)
        .expect("the opacity witness row is finite (JSON-number shape)");
        opacity_map.insert(row.to_string(), value);
    }
    let mut transform_map = serde_json::Map::new();
    for row in &transform_rows {
        transform_map.insert(
            row.to_string(),
            Value::String(
                sequence
                    .transform
                    .get(*row)
                    .expect("the trace row index is within the chain")
                    .clone(),
            ),
        );
    }
    let result = serde_json::json!({
        "length": sequence.offset.len(),
        "opacity_rows": opacity_map,
        "transform_rows": transform_map,
    });
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// The box-side cells (Q1019 state reset / Q1020 guarded removal)
// ================================================================

/// The Q1019 clean_box_animation_state wiring — the ORDER pin
/// (:506-513): the element null UNCONDITIONAL — the gated timeout
/// clear (the truthy gate: None -> 0 calls) — the flag false. The
/// clear_timeout DOM-timer FFI rides the seam; the leg renders the
/// EXACT carrier id. QUIRK S5 (recorded NOT fixed): the JS truthy
/// gate skips the id 0 (falsy) while the Rust Option gate fires
/// on Some(0) — host-contract-only.
pub(in crate::host::equivalence) fn wire_download_animation_clean_box_animation_state(
    spec: &TraceSpec,
) -> Verdict {
    let has_element = f_bool(&spec.call, "has_element");
    let timeout_id = f_opt_u64(&spec.call, "timeout_id");
    let is_running = f_bool(&spec.call, "is_running");
    let mut state = BoxAnimationState {
        element: has_element.then_some(BoxAnimationElement),
        timeout_id,
        is_running,
    };
    let legs = RefCell::new(Vec::<String>::new());
    clean_box_animation_state(&mut state, |id| {
        legs.borrow_mut().push(format!("clear-timeout:{id}"));
    });
    let observed = legs.borrow().clone();
    let result = render_state(&state);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1020 clean_box_animation wiring — the && short-circuit
/// (:516: the nullish element skips the is-connected read TOO),
/// the try/catch (the VERBATIM console.error template
/// interpolated AT the port — QUIRK C10 recorded NOT fixed: the
/// second console arg rides host-side) and the UNCONDITIONAL
/// sibling :526 wired to the REAL clean_box_animation_state port
/// (the I1 integration pin — the leg order: the log PRECEDES the
/// sibling — C7).
pub(in crate::host::equivalence) fn wire_download_animation_clean_box_animation(
    spec: &TraceSpec,
) -> Verdict {
    let has_element = f_bool(&spec.call, "has_element");
    let timeout_id = f_opt_u64(&spec.call, "timeout_id");
    let is_running = f_bool(&spec.call, "is_running");
    let is_connected = f_bool(&spec.call, "is_connected");
    let remove_error = f_opt_str(&spec.call, "remove_error");
    let mut state = BoxAnimationState {
        element: has_element.then_some(BoxAnimationElement),
        timeout_id,
        is_running,
    };
    let legs = RefCell::new(Vec::<String>::new());
    clean_box_animation(
        &mut state,
        |_element| {
            legs.borrow_mut().push("is-connected".to_string());
            is_connected
        },
        |_element| {
            legs.borrow_mut().push("remove".to_string());
            match &remove_error {
                None => Ok(()),
                Some(error) => Err(error.clone()),
            }
        },
        |message| {
            legs.borrow_mut().push(format!("console-error:{message}"));
        },
        |sibling_state| {
            clean_box_animation_state(sibling_state, |id| {
                legs.borrow_mut().push(format!("clear-timeout:{id}"));
            });
        },
    );
    let observed = legs.borrow().clone();
    let result = render_state(&state);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
