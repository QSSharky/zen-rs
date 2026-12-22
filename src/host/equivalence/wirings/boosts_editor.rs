// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The BOOSTS-EDITOR family wirings — slice 1 of the ZenBoosts
//! family (ZenBoostsEditor.mjs :356-421 / :431-438 / :906-1009 /
//! :1015-1034 / :1043-1092 / :1097-1120 / :1131-1178 / :1149-1152 /
//! :1678-1706 / :1711-1716 — the editor cluster; the Rust ports
//! live in editor_ops.rs). The 10 wire-ports: commonFonts (the
//! VERBATIM 20-row table), resolveFontSlot (the generic-or-
//! installed first match + the last fallback), setDotPos (the
//! pixel/null branches + the !animate last-write guard + the
//! toggle-disable leg — the SetDotPosWritten struct rides the
//! json! build, no serde on the struct), updateDot (the two hsl
//! set_property legs — the ?? 0 default rides the port side),
//! setSecondaryDotPos (the pixel branch + the null-branch
//! radians-as-degrees quirk — RECORDED), updateCircleRadius (the
//! cx width-only quirk — RECORDED — + the arc seam 5-tuple),
//! updateArcFill (the query_selector walk + the path d — the
//! second-None early return mirrors the Rust body; the JS
//! zero-dimension recursion is NOT modeled — the divergence
//! RECORDED), toXY (the local arrow lifted — the stale Q0486
//! cross-reference RECORDED), shuffleBoost (the fetch-first
//! order + the resolve chain DELEGATES to the real
//! resolve_font_slot — the chain-witness precedent b281) and
//! resetBoost (the 4-call order).

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::boosts::editor_ops::{
    common_fonts, reset_boost, resolve_font_slot, set_dot_pos, set_secondary_dot_pos,
    shuffle_boost, to_xy, update_arc_fill, update_circle_radius, update_dot,
};
use serde_json::Value;
use std::cell::RefCell;

/// The rect fact reader — the 4-number array rides (left, top,
/// width, height); the expect-chain keeps the panic-free rule.
fn wire_rect(v: &Value) -> (f64, f64, f64, f64) {
    let arr: Vec<f64> = serde_json::from_value(v.clone()).expect("the rect fact is a number array");
    (
        arr.first().copied().expect("the rect carries the left"),
        arr.get(1).copied().expect("the rect carries the top"),
        arr.get(2).copied().expect("the rect carries the width"),
        arr.get(3).copied().expect("the rect carries the height"),
    )
}

/// The Q0463 commonFonts wiring — the VERBATIM 20-row table;
/// PURE (no seams — the observable is the full table).
pub(in crate::host::equivalence) fn wire_boosts_editor_common_fonts(spec: &TraceSpec) -> Verdict {
    let actual = serde_json::to_value(common_fonts()).expect("the font table serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0464 resolveFontSlot wiring — the FIRST candidate that
/// is a generic label or installed wins; the fallback is the
/// slot last (None = the JS undefined). PURE.
pub(in crate::host::equivalence) fn wire_boosts_editor_resolve_font_slot(
    spec: &TraceSpec,
) -> Verdict {
    let slot: Vec<String> = serde_json::from_value(spec.call["slot"].clone())
        .expect("the resolve trace carries the slot list");
    let installed: Vec<String> = serde_json::from_value(spec.call["installed"].clone())
        .expect("the resolve trace carries the installed list");
    let slot_refs: Vec<&str> = slot.iter().map(String::as_str).collect();
    let installed_refs: Vec<&str> = installed.iter().map(String::as_str).collect();
    let answer = resolve_font_slot(&slot_refs, &installed_refs);
    let actual = serde_json::to_value(answer).expect("the resolve answer serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0497 toXY wiring — the polar-to-cartesian helper with
/// the -90 degree offset (the local arrow lifted to a free
/// function; the doc-comment Q0486 cross-reference is STALE —
/// RECORDED). PURE.
pub(in crate::host::equivalence) fn wire_boosts_editor_to_xy(spec: &TraceSpec) -> Verdict {
    let deg: f64 =
        serde_json::from_value(spec.call["deg"].clone()).expect("the to_xy trace carries the deg");
    let ra: f64 =
        serde_json::from_value(spec.call["ra"].clone()).expect("the to_xy trace carries the ra");
    let cx: f64 =
        serde_json::from_value(spec.call["cx"].clone()).expect("the to_xy trace carries the cx");
    let cy: f64 =
        serde_json::from_value(spec.call["cy"].clone()).expect("the to_xy trace carries the cy");
    let (x, y) = to_xy(deg, ra, cx, cy);
    let actual = Value::Array(vec![json_f64(x), json_f64(y)]);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0493 updateDot wiring — the two hsl set_property legs
/// (the primary at 55% lightness, the secondary angle + delta
/// at 20%); the ?? 0 default rides the port side (unwrap_or).
/// VOID — the observables are the two legs.
pub(in crate::host::equivalence) fn wire_boosts_editor_update_dot(spec: &TraceSpec) -> Verdict {
    let dot_distance: f64 = serde_json::from_value(spec.call["dot_distance"].clone())
        .expect("the update_dot trace carries the dot_distance");
    let dot_angle_deg: f64 = serde_json::from_value(spec.call["dot_angle_deg"].clone())
        .expect("the update_dot trace carries the dot_angle_deg");
    let secondary_delta: Option<f64> = serde_json::from_value(spec.call["secondary_delta"].clone())
        .expect("the update_dot trace carries the secondary_delta");
    let dot: u64 = serde_json::from_value(spec.call["dot"].clone())
        .expect("the update_dot trace carries the dot handle");
    let dot_sec: u64 = serde_json::from_value(spec.call["dot_sec"].clone())
        .expect("the update_dot trace carries the dot_sec handle");
    let legs = RefCell::new(Vec::<String>::new());
    update_dot(
        dot_distance,
        dot_angle_deg,
        secondary_delta,
        dot,
        dot_sec,
        |handle, prop, value| {
            legs.borrow_mut()
                .push(format!("set_property:{handle}:{prop}:{value}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0495 updateCircleRadius wiring — the padding 50 + the
/// cx width-only quirk (NO left addition — RECORDED) + the
/// width/height px legs + the arc seam 5-tuple leg. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_update_circle_radius(
    spec: &TraceSpec,
) -> Verdict {
    let dot_distance: f64 = serde_json::from_value(spec.call["dot_distance"].clone())
        .expect("the update_circle trace carries the dot_distance");
    let dot_angle_deg: f64 = serde_json::from_value(spec.call["dot_angle_deg"].clone())
        .expect("the update_circle trace carries the dot_angle_deg");
    let secondary_delta: Option<f64> = serde_json::from_value(spec.call["secondary_delta"].clone())
        .expect("the update_circle trace carries the secondary_delta");
    let rect = wire_rect(&spec.call["rect"]);
    let circle: u64 = serde_json::from_value(spec.call["circle"].clone())
        .expect("the update_circle trace carries the circle handle");
    let legs = RefCell::new(Vec::<String>::new());
    update_circle_radius(
        dot_distance,
        dot_angle_deg,
        secondary_delta,
        || 0,
        |_gradient| rect,
        || circle,
        |handle, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{handle}:{attr}:{value}"));
        },
        |handle, prop, value| {
            legs.borrow_mut()
                .push(format!("set_property:{handle}:{prop}:{value}"));
        },
        |cx, cy, radius, color1, color2| {
            legs.borrow_mut().push(format!(
                "update_arc_fill:{cx}:{cy}:{radius}:{color1}:{color2}"
            ));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0494 setSecondaryDotPos wiring — the pixel branch
/// (the atan2 from the center + the cos/sin placement) and the
/// null branch (the center + the CURRENT delta RIDES AS-IS —
/// the radians-as-degrees quirk — RECORDED); the delta_new
/// wrap with the negative lift; the result is the
/// (delta_new, pos_x, pos_y) triple.
pub(in crate::host::equivalence) fn wire_boosts_editor_set_secondary_dot_pos(
    spec: &TraceSpec,
) -> Verdict {
    let pixel_x: Option<f64> = serde_json::from_value(spec.call["pixel_x"].clone())
        .expect("the set_secondary trace carries the pixel_x");
    let pixel_y: Option<f64> = serde_json::from_value(spec.call["pixel_y"].clone())
        .expect("the set_secondary trace carries the pixel_y");
    let dot_distance: f64 = serde_json::from_value(spec.call["dot_distance"].clone())
        .expect("the set_secondary trace carries the dot_distance");
    let primary_angle: f64 = serde_json::from_value(spec.call["primary_angle"].clone())
        .expect("the set_secondary trace carries the primary_angle");
    let delta: f64 = serde_json::from_value(spec.call["delta"].clone())
        .expect("the set_secondary trace carries the delta");
    let rect = wire_rect(&spec.call["rect"]);
    let dot_sec: u64 = serde_json::from_value(spec.call["dot_sec"].clone())
        .expect("the set_secondary trace carries the dot_sec handle");
    let legs = RefCell::new(Vec::<String>::new());
    let (delta_new, pos_x, pos_y) = set_secondary_dot_pos(
        pixel_x,
        pixel_y,
        dot_distance,
        primary_angle,
        delta,
        || 0,
        || dot_sec,
        |_gradient| rect,
        |handle, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{handle}:{attr}:{value}"));
        },
        |handle, prop, value| {
            legs.borrow_mut()
                .push(format!("set_property:{handle}:{prop}:{value}"));
        },
        || {
            legs.borrow_mut()
                .push("follow:update_button_toggle_visuals".to_string())
        },
        || legs.borrow_mut().push("follow:update_dot".to_string()),
        || {
            legs.borrow_mut()
                .push("follow:update_circle_radius".to_string())
        },
        || {
            legs.borrow_mut()
                .push("follow:update_current_boost".to_string())
        },
    );
    let observed = legs.borrow().clone();
    let actual = Value::Array(vec![json_f64(delta_new), json_f64(pos_x), json_f64(pos_y)]);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0496 updateArcFill wiring — the svg handle guard (the
/// None triggers the init + the re-query; the SECOND None
/// RETURNS — the Rust early return; the JS zero-dimension
/// recursion is NOT modeled — the divergence RECORDED) + the
/// query_selector walk + the path d (the port formats the
/// numbers — the Display form rides the leg strings). VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_update_arc_fill(
    spec: &TraceSpec,
) -> Verdict {
    let cx: f64 = serde_json::from_value(spec.call["cx"].clone())
        .expect("the update_arc trace carries the cx");
    let cy: f64 = serde_json::from_value(spec.call["cy"].clone())
        .expect("the update_arc trace carries the cy");
    let radius: f64 = serde_json::from_value(spec.call["radius"].clone())
        .expect("the update_arc trace carries the radius");
    let color1: String = serde_json::from_value(spec.call["color1"].clone())
        .expect("the update_arc trace carries the color1");
    let color2: String = serde_json::from_value(spec.call["color2"].clone())
        .expect("the update_arc trace carries the color2");
    let angle1: f64 = serde_json::from_value(spec.call["angle1"].clone())
        .expect("the update_arc trace carries the angle1");
    let delta: f64 = serde_json::from_value(spec.call["delta"].clone())
        .expect("the update_arc trace carries the delta");
    let dist: f64 = serde_json::from_value(spec.call["dist"].clone())
        .expect("the update_arc trace carries the dist");
    let svg: u64 = serde_json::from_value(spec.call["svg"].clone())
        .expect("the update_arc trace carries the svg handle");
    let grad: u64 = serde_json::from_value(spec.call["grad"].clone())
        .expect("the update_arc trace carries the grad handle");
    let stop1: u64 = serde_json::from_value(spec.call["stop1"].clone())
        .expect("the update_arc trace carries the stop1 handle");
    let stop2: u64 = serde_json::from_value(spec.call["stop2"].clone())
        .expect("the update_arc trace carries the stop2 handle");
    let arc_fill: u64 = serde_json::from_value(spec.call["arc_fill"].clone())
        .expect("the update_arc trace carries the arc_fill handle");
    let legs = RefCell::new(Vec::<String>::new());
    update_arc_fill(
        cx,
        cy,
        radius,
        &color1,
        &color2,
        angle1,
        delta,
        dist,
        move || Some(svg),
        || {},
        |handle, selector| {
            legs.borrow_mut()
                .push(format!("query_selector:{handle}:{selector}"));
            match selector {
                "#arc-gradient" => grad,
                "#ag-stop1" => stop1,
                "#ag-stop2" => stop2,
                ".arc-fill" => arc_fill,
                _ => 0,
            }
        },
        |handle, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{handle}:{attr}:{value}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0492 setDotPos wiring — the !animate last-write guard
/// (the nDistance > 15 test with the null-to-0 defaults; the
/// write rides the RAW pixel values) + the pixel branch (the
/// center + the clamp + the atan2 + the +100 degree wrap + the
/// secondary rotation + the toggle-disable leg when the color
/// boost is off) + the null branch (the center, the literal 0,
/// the autoTheme None) + the 6 DOM legs + the 4 follow-ups.
/// The SetDotPosWritten struct rides the json! build (no serde
/// on the struct — the json_f64 normalization).
pub(in crate::host::equivalence) fn wire_boosts_editor_set_dot_pos(spec: &TraceSpec) -> Verdict {
    let pixel_x: Option<f64> = serde_json::from_value(spec.call["pixel_x"].clone())
        .expect("the set_dot trace carries the pixel_x");
    let pixel_y: Option<f64> = serde_json::from_value(spec.call["pixel_y"].clone())
        .expect("the set_dot trace carries the pixel_y");
    let animate: bool = serde_json::from_value(spec.call["animate"].clone())
        .expect("the set_dot trace carries the animate flag");
    let enable_color_boost: bool = serde_json::from_value(spec.call["enable_color_boost"].clone())
        .expect("the set_dot trace carries the enable_color_boost flag");
    let delta: f64 = serde_json::from_value(spec.call["delta"].clone())
        .expect("the set_dot trace carries the delta");
    let last_x: Option<f64> = serde_json::from_value(spec.call["last_x"].clone())
        .expect("the set_dot trace carries the last_x");
    let last_y: Option<f64> = serde_json::from_value(spec.call["last_y"].clone())
        .expect("the set_dot trace carries the last_y");
    let rect = wire_rect(&spec.call["rect"]);
    let dot: u64 = serde_json::from_value(spec.call["dot"].clone())
        .expect("the set_dot trace carries the dot handle");
    let dot_sec: u64 = serde_json::from_value(spec.call["dot_sec"].clone())
        .expect("the set_dot trace carries the dot_sec handle");
    let legs = RefCell::new(Vec::<String>::new());
    let written = set_dot_pos(
        pixel_x,
        pixel_y,
        animate,
        enable_color_boost,
        delta,
        last_x,
        last_y,
        || 0,
        || dot,
        || dot_sec,
        |_gradient| rect,
        |handle, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{handle}:{attr}:{value}"));
        },
        |handle, prop, value| {
            legs.borrow_mut()
                .push(format!("set_property:{handle}:{prop}:{value}"));
        },
        |flag| legs.borrow_mut().push(format!("on_toggle_disable:{flag}")),
        || {
            legs.borrow_mut()
                .push("follow:update_button_toggle_visuals".to_string())
        },
        || legs.borrow_mut().push("follow:update_dot".to_string()),
        || {
            legs.borrow_mut()
                .push("follow:update_circle_radius".to_string())
        },
        || {
            legs.borrow_mut()
                .push("follow:update_current_boost".to_string())
        },
    );
    let observed = legs.borrow().clone();
    let last_leg = match written.last_dot_set_pos {
        Some((px, py)) => Value::Array(vec![
            px.map(json_f64).unwrap_or(Value::Null),
            py.map(json_f64).unwrap_or(Value::Null),
        ]),
        None => Value::Null,
    };
    let actual = serde_json::json!({
        "dot_angle_deg": json_f64(written.dot_angle_deg),
        "dot_distance": json_f64(written.dot_distance),
        "dot_pos": Value::Array(vec![
            json_f64(written.dot_pos.0),
            json_f64(written.dot_pos.1),
        ]),
        "secondary_dot_pos": Value::Array(vec![
            json_f64(written.secondary_dot_pos.0),
            json_f64(written.secondary_dot_pos.1),
        ]),
        "auto_theme": written.auto_theme,
        "last_dot_set_pos": last_leg,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0517 shuffleBoost wiring — the fetch-first order (the
/// installed list feeds the resolve) + the resolve chain
/// DELEGATES to the real resolve_font_slot (the signature
/// matches exactly — the chain-witness precedent b281) + the
/// strict > 0.5 smart invert + the rounded dot position + the
/// setDotPos(true) seam leg. The ShuffleBoostWritten struct
/// rides the json! build (no serde — the json_f64
/// normalization).
pub(in crate::host::equivalence) fn wire_boosts_editor_shuffle_boost(spec: &TraceSpec) -> Verdict {
    #[derive(serde::Deserialize)]
    struct WireRands {
        smart: f64,
        brightness: f64,
        contrast: f64,
        saturation: f64,
        delta: f64,
        dot_x: f64,
        dot_y: f64,
    }
    let font_slot: Vec<String> = serde_json::from_value(spec.call["font_slot"].clone())
        .expect("the shuffle trace carries the font_slot");
    let rands: WireRands = serde_json::from_value(spec.call["rands"].clone())
        .expect("the shuffle trace carries the rands");
    let installed: Vec<String> = serde_json::from_value(spec.call["installed"].clone())
        .expect("the shuffle trace carries the installed list");
    let rect = wire_rect(&spec.call["rect"]);
    let font_slot_refs: Vec<&str> = font_slot.iter().map(String::as_str).collect();
    let legs = RefCell::new(Vec::<String>::new());
    let written = shuffle_boost(
        &font_slot_refs,
        rands.smart,
        rands.brightness,
        rands.contrast,
        rands.saturation,
        rands.delta,
        rands.dot_x,
        rands.dot_y,
        || {
            legs.borrow_mut().push("fetch_font_list".to_string());
            installed.clone()
        },
        |slot_refs, installed_refs| -> Option<String> {
            legs.borrow_mut().push(format!(
                "resolve_font_slot:{}:{}",
                slot_refs.join(","),
                installed_refs.join(",")
            ));
            resolve_font_slot(slot_refs, installed_refs)
        },
        || 0,
        |_gradient| rect,
        |dot_x, dot_y, dot_animate| {
            legs.borrow_mut()
                .push(format!("set_dot_pos:{dot_x}:{dot_y}:{dot_animate}"));
        },
        || {
            legs.borrow_mut()
                .push("follow:update_current_boost".to_string())
        },
        || {
            legs.borrow_mut()
                .push("follow:update_all_visuals".to_string())
        },
    );
    let observed = legs.borrow().clone();
    let actual = serde_json::json!({
        "font_family": written.font_family,
        "smart_invert": written.smart_invert,
        "auto_theme": written.auto_theme,
        "brightness": json_f64(written.brightness),
        "contrast": json_f64(written.contrast),
        "saturation": json_f64(written.saturation),
        "secondary_dot_angle_deg_delta": json_f64(written.secondary_dot_angle_deg_delta),
        "change_was_made": written.change_was_made,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0518 resetBoost wiring — the 4-call order (the
/// getEmptyBoostData, the setCurrentBoostData(handle), the
/// updateCurrentBoost, the updateAllVisuals). VOID — the
/// observable is the 4-leg order.
pub(in crate::host::equivalence) fn wire_boosts_editor_reset_boost(spec: &TraceSpec) -> Verdict {
    let handle: u64 = serde_json::from_value(spec.call["handle"].clone())
        .expect("the reset trace carries the handle");
    let legs = RefCell::new(Vec::<String>::new());
    reset_boost(
        || {
            legs.borrow_mut().push("get_empty_boost_data".to_string());
            handle
        },
        |data| {
            legs.borrow_mut()
                .push(format!("set_current_boost_data:{data}"))
        },
        || legs.borrow_mut().push("update_current_boost".to_string()),
        || legs.borrow_mut().push("update_all_visuals".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
