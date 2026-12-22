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
//!
//! INTEGRATION-103 slice 2 extends this file with the
//! button/observer/utility cluster (16 wires): isDarkMode (the
//! carrier leaf), linkedBrowser (the ?? carrier), zenBoostsParent
//! (the literal forwarder), the button presses (inspector/close —
//! the zero-arg closure shapes RECORDED; picker/zap/focus — the
//! query literals + the opener focus), killOtherEditorInstances +
//! disableAllPickers (the null-subject notifies), the picker
//! observer guard pair, the two visual updaters (the trim logic +
//! the query strings), openAdvancedColorOptions (the three
//! literals) and insertCode (the falsy normalization).
//!
//! INTEGRATION-104 slice 3 extends this file with the
//! lifecycle/toggles/persistence cluster (16 wires): appendCode
//! (the falsy normalization + the content branch),
//! onCodeEditorChange (the write bundle), onShareBoostPressed +
//! saveBoost (the three-state guards), onPickerPickedCallback +
//! onUpdatePickerObserver (the picker dispatch), onUpdateZapValue
//! (the counts loop), onBoostCasePressed + onToggleDisable +
//! onToggleInvert (the written-pair tuples), updateCurrentBoost +
//! deleteBoost (the store orders), onSaveBoostClick +
//! onLoadBoostClick (the async guards), handleClose (the uninit +
//! disable frame) and loadBoost (the six-step orchestrator).
//!
//! INTEGRATION-105 slice 4 extends this file with the
//! color-theme + visuals cluster (16 wires): updateColorScheme
//! (the ternary x the ready guard), onUpdateZapButtonVisual
//! (the mode loop), initColorPicker + uninitColorPicker (the
//! binds mirror), onMouseMove + onMouseDown + onMouseUp (the
//! drag trio), onBoostSizePressed (the cycle),
//! onColorOptionChange (the carrier bundle),
//! onThemePickerClick (the magic/dot branches), initArcSVG
//! (the tree build), updateCaseButtonVisuals +
//! updateSizeButtonVisuals + updateButtonToggleVisuals +
//! updateColorControlSliderVisuals (the visual quartet) and
//! updateAllVisuals (the ten-follow-up capstone).

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::boosts::editor_ops::{
    add_picker_observer, append_code, common_fonts, delete_boost, disable_all_pickers,
    fetch_font_list, handle_close, init_arc_svg, init_color_picker, init_fonts, insert_code,
    is_dark_mode, kill_other_editor_instances, linked_browser, load_boost, observe,
    on_boost_case_pressed, on_boost_size_pressed, on_close_pressed, on_code_back_button_pressed,
    on_code_button_pressed, on_code_editor_change, on_color_option_change, on_focus_button_pressed,
    on_font_button_click, on_font_change, on_font_dropdown_select, on_inspector_button_pressed,
    on_load_boost_click, on_mouse_down, on_mouse_move, on_mouse_up, on_picker_button_pressed,
    on_picker_picked_callback, on_save_boost_click, on_share_boost_pressed, on_theme_picker_click,
    on_toggle_disable, on_toggle_invert, on_update_code_button_visual,
    on_update_picker_button_visual, on_update_picker_observer, on_update_zap_button_visual,
    on_update_zap_value, on_zap_button_pressed, open_advanced_color_options,
    remove_picker_observer, reset_boost, resolve_font_slot, save_boost, set_dot_pos,
    set_secondary_dot_pos, shuffle_boost, to_xy, uninit, uninit_color_picker, update_all_visuals,
    update_arc_fill, update_button_toggle_visuals, update_case_button_visuals,
    update_circle_radius, update_color_control_slider_visuals, update_color_scheme,
    update_current_boost, update_dot, update_font_button_visuals, update_size_button_visuals,
    window_import_animation, zen_boosts_parent, FontClickEvent, ImportAnimKeyframes,
    OpenerThemePicker,
};
use crate::zen::boosts::manager_ops::get_empty_boost_entry;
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

// --- INTEGRATION-103 slice 2: the button/observer/utility
// cluster (16 wires; the ZenBoostsEditor.mjs button pair, the
// observer guards, the visual updaters and the code utilities) ---

/// The Q0449 isDarkMode wiring — the carrier leaf read (the
/// chain openerWindow.gZenThemePicker is host-side); PURE.
pub(in crate::host::equivalence) fn wire_boosts_editor_is_dark_mode(spec: &TraceSpec) -> Verdict {
    let is_dark: bool = serde_json::from_value(spec.call["is_dark_mode"].clone())
        .expect("the is_dark_mode trace carries the leaf");
    let actual = serde_json::to_value(is_dark_mode(&OpenerThemePicker {
        is_dark_mode: is_dark,
    }))
    .expect("the leaf bool serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0451 linkedBrowser wiring — the ?? carrier: null is the
/// ONLY fall-through, falsy-but-non-nullish ("") is KEPT (the
/// probe P4/P5 semantics); the generic carrier rides String;
/// PURE.
pub(in crate::host::equivalence) fn wire_boosts_editor_linked_browser(spec: &TraceSpec) -> Verdict {
    let editor_browser: Option<String> =
        serde_json::from_value(spec.call["editor_browser"].clone())
            .expect("the linked_browser trace carries the editor fact");
    let selected_browser: String = serde_json::from_value(spec.call["selected_browser"].clone())
        .expect("the linked_browser trace carries the selected fact");
    let answer = linked_browser(editor_browser, selected_browser);
    let actual = serde_json::to_value(answer).expect("the browser carrier serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0450 zenBoostsParent wiring — the VERBATIM actor name
/// rides the port constant; the handle forwards unchanged (the
/// leg witnesses the literal).
pub(in crate::host::equivalence) fn wire_boosts_editor_zen_boosts_parent(
    spec: &TraceSpec,
) -> Verdict {
    let actor: u64 = serde_json::from_value(spec.call["actor"].clone())
        .expect("the zen_boosts_parent trace carries the handle");
    let legs = RefCell::new(Vec::<String>::new());
    let answer = zen_boosts_parent(|name| {
        legs.borrow_mut().push(format!("get_actor:{name}"));
        actor
    });
    let observed = legs.borrow().clone();
    let actual = serde_json::to_value(answer).expect("the handle serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0475 onInspectorButtonPressed wiring — the zero-arg
/// closure shape (the JS literal "ZenBoost:OpenInspector" lives
/// caller-side — the port-phase decision — RECORDED); the leg
/// witnesses the seam firing. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_inspector_button_pressed(
    spec: &TraceSpec,
) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    on_inspector_button_pressed(|| legs.borrow_mut().push("send_query".to_string()));
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0513 onClosePressed wiring — the zero-arg closure shape
/// (the close target lives caller-side — RECORDED); the leg
/// witnesses the seam firing. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_close_pressed(
    spec: &TraceSpec,
) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    on_close_pressed(|| legs.borrow_mut().push("close_window".to_string()));
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0472 onPickerButtonPressed wiring — the query WITHOUT
/// payload + the opener focus (the observed order); async-no-await
/// — the synchronous body is the observable. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_picker_button_pressed(
    spec: &TraceSpec,
) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    on_picker_button_pressed(
        |name| legs.borrow_mut().push(format!("send_query:{name}")),
        || legs.borrow_mut().push("focus_opener_window".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0470 onZapButtonPressed wiring — the payload { mode:
/// "zap" } (the port-owned literal); the leg FLATTENS the
/// single-field payload (the house convention); async-no-await —
/// RECORDED. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_zap_button_pressed(
    spec: &TraceSpec,
) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    on_zap_button_pressed(
        |name, payload| {
            legs.borrow_mut()
                .push(format!("send_query:{name}:{}", payload.mode));
        },
        || legs.borrow_mut().push("focus_opener_window".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0471 onFocusButtonPressed wiring — the button-pair
/// sibling (the payload { mode: "focus" }). VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_focus_button_pressed(
    spec: &TraceSpec,
) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    on_focus_button_pressed(
        |name, payload| {
            legs.borrow_mut()
                .push(format!("send_query:{name}:{}", payload.mode));
        },
        || legs.borrow_mut().push("focus_opener_window".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0455 killOtherEditorInstances wiring — the subject is
/// the literal NULL (the leg rides "null" — the house
/// vocabulary); the topic VERBATIM. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_kill_other_editor_instances(
    spec: &TraceSpec,
) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    kill_other_editor_instances(|subject, topic| {
        let subject_str = match subject {
            Some(s) => s.to_string(),
            None => "null".to_string(),
        };
        legs.borrow_mut()
            .push(format!("notify_observers:{subject_str}:{topic}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0474 disableAllPickers wiring — the TWO notify legs in
/// the statement order (zap BEFORE picker); the subject null;
/// the topics VERBATIM. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_disable_all_pickers(
    spec: &TraceSpec,
) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    disable_all_pickers(|subject, topic| {
        let subject_str = match subject {
            Some(s) => s.to_string(),
            None => "null".to_string(),
        };
        legs.borrow_mut()
            .push(format!("notify_observers:{subject_str}:{topic}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0478 addPickerObserver wiring — the idempotence guard
/// (added=true — SILENT); the topic VERBATIM; the flag write is
/// the injected seam. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_add_picker_observer(
    spec: &TraceSpec,
) -> Verdict {
    let added: bool = serde_json::from_value(spec.call["added"].clone())
        .expect("the add_observer trace carries the flag");
    let legs = RefCell::new(Vec::<String>::new());
    add_picker_observer(
        added,
        |topic| legs.borrow_mut().push(format!("add_observer:{topic}")),
        || legs.borrow_mut().push("mark_added".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0479 removePickerObserver wiring — the MIRROR guard
/// (added=false — SILENT); the same VERBATIM topic. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_remove_picker_observer(
    spec: &TraceSpec,
) -> Verdict {
    let added: bool = serde_json::from_value(spec.call["added"].clone())
        .expect("the remove_observer trace carries the flag");
    let legs = RefCell::new(Vec::<String>::new());
    remove_picker_observer(
        added,
        |topic| legs.borrow_mut().push(format!("remove_observer:{topic}")),
        || legs.borrow_mut().push("mark_removed".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0462 onUpdateCodeButtonVisual wiring — the SYNC form
/// (NO await); the TRIM + emptiness logic IS port-side (None /
/// empty / whitespace-only — false). VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_update_code_button_visual(
    spec: &TraceSpec,
) -> Verdict {
    let button: u64 = serde_json::from_value(spec.call["button"].clone())
        .expect("the code-visual trace carries the button handle");
    let custom_css: Option<String> = serde_json::from_value(spec.call["custom_css"].clone())
        .expect("the code-visual trace carries the css fact");
    let legs = RefCell::new(Vec::<String>::new());
    on_update_code_button_visual(
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            button
        },
        custom_css.as_deref(),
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

/// The Q0477 onUpdatePickerButtonVisual wiring — the THREE legs
/// get, query, set (the await completes host-side); the
/// "true"/"false" STRINGS. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_update_picker_button_visual(
    spec: &TraceSpec,
) -> Verdict {
    let button: u64 = serde_json::from_value(spec.call["button"].clone())
        .expect("the picker-visual trace carries the button handle");
    let query_result: bool = serde_json::from_value(spec.call["query_result"].clone())
        .expect("the picker-visual trace carries the query answer");
    let legs = RefCell::new(Vec::<String>::new());
    on_update_picker_button_visual(
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            button
        },
        |_| {
            legs.borrow_mut()
                .push("send_query:ZenBoost:SelectorPickerModeEnabled".to_string());
            query_result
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

/// The Q0490 openAdvancedColorOptions wiring — the THREE
/// VERBATIM literals (the panel id, the anchor, the offsets
/// 0/2); the event target is the injected handle. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_open_advanced_color_options(
    spec: &TraceSpec,
) -> Verdict {
    let target: u64 = serde_json::from_value(spec.call["target"].clone())
        .expect("the advanced-color trace carries the target");
    let panel: u64 = serde_json::from_value(spec.call["panel"].clone())
        .expect("the advanced-color trace carries the panel");
    let legs = RefCell::new(Vec::<String>::new());
    open_advanced_color_options(
        target,
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            panel
        },
        |p, t, anchor, x, y| {
            legs.borrow_mut()
                .push(format!("open_popup:{p}:{t}:{anchor}:{x}:{y}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0459 insertCode wiring — the FALSY normalization IS
/// port-side (null/empty — ""; the whitespace string is TRUTHY —
/// kept); the THREE-leg order. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_insert_code(spec: &TraceSpec) -> Verdict {
    let code: Option<String> = serde_json::from_value(spec.call["code"].clone())
        .expect("the insert_code trace carries the code fact");
    let cursor: u64 = serde_json::from_value(spec.call["cursor"].clone())
        .expect("the insert_code trace carries the cursor");
    let legs = RefCell::new(Vec::<String>::new());
    insert_code(
        code.as_deref(),
        || {
            legs.borrow_mut().push("get_cursor".to_string());
            cursor
        },
        |c, cur| legs.borrow_mut().push(format!("replace_range:{c}:{cur}")),
        || legs.borrow_mut().push("focus".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- INTEGRATION-104 slice 3: the lifecycle/toggles/
// persistence cluster (16 wires; the toggles pair, the cycle
// handler, the persistence guards and the close/load/save
// orchestrators) ---

/// The Q0460 appendCode wiring — the FALSY normalization IS
/// port-side (null/empty — ""; the whitespace string is TRUTHY);
/// the TWO reads in order (lineCount FIRST, getText SECOND); the
/// ch = 0 constant; the STRICT empty-content branch; the "\n"
/// prefix template VERBATIM (the raw newlines ride the leg); the
/// focus leg LAST. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_append_code(spec: &TraceSpec) -> Verdict {
    let code: Option<String> = serde_json::from_value(spec.call["code"].clone())
        .expect("the append_code trace carries the code fact");
    let line: u64 = serde_json::from_value(spec.call["line"].clone())
        .expect("the append_code trace carries the line");
    let content: String = serde_json::from_value(spec.call["content"].clone())
        .expect("the append_code trace carries the content");
    let legs = RefCell::new(Vec::<String>::new());
    append_code(
        code.as_deref(),
        || {
            legs.borrow_mut().push("line_count".to_string());
            line
        },
        || {
            legs.borrow_mut().push("get_text".to_string());
            content.clone()
        },
        |c, l, ch| {
            legs.borrow_mut()
                .push(format!("replace_range:{c}:{l}:{ch}"))
        },
        || legs.borrow_mut().push("focus".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0461 onCodeEditorChange wiring — the getText read; the
/// TWO member writes bundle into the BoostDataWrite seam (the
/// written struct rides the leg — no serde on the struct); the
/// visual + the current legs (the observed order). VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_code_editor_change(
    spec: &TraceSpec,
) -> Verdict {
    let text: String = serde_json::from_value(spec.call["text"].clone())
        .expect("the code-editor-change trace carries the text");
    let legs = RefCell::new(Vec::<String>::new());
    on_code_editor_change(
        || {
            legs.borrow_mut().push("get_text".to_string());
            text.clone()
        },
        |write| {
            legs.borrow_mut().push(format!(
                "apply_boost_data_write:{}:{}",
                write.custom_css, write.change_was_made
            ));
        },
        || {
            legs.borrow_mut()
                .push("update_code_button_visual".to_string())
        },
        || legs.borrow_mut().push("update_current_boost".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0468 onShareBoostPressed wiring — the THREE-state guard
/// (None / Some(false) — the toast + return); the save leg; the
/// load with the RAW members (None rides "null"); the ?? browser
/// (the fallback seam runs ONLY on None); the share leg. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_share_boost_pressed(
    spec: &TraceSpec,
) -> Verdict {
    let change_state: Option<bool> = serde_json::from_value(spec.call["change_state"].clone())
        .expect("the share trace carries the change state");
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the share trace carries the domain");
    let id: Option<String> =
        serde_json::from_value(spec.call["id"].clone()).expect("the share trace carries the id");
    let browser: Option<u64> = serde_json::from_value(spec.call["browser"].clone())
        .expect("the share trace carries the browser");
    let boost_handle: u64 = serde_json::from_value(spec.call["boost_handle"].clone())
        .expect("the share trace carries the boost handle");
    let fallback_handle: u64 = serde_json::from_value(spec.call["fallback_handle"].clone())
        .expect("the share trace carries the fallback handle");
    let legs = RefCell::new(Vec::<String>::new());
    on_share_boost_pressed(
        change_state,
        domain.as_deref(),
        id.as_deref(),
        browser,
        |l10n| legs.borrow_mut().push(format!("show_toast:{l10n}")),
        || legs.borrow_mut().push("save_boost".to_string()),
        |dom, bid| {
            let dom_s = dom.unwrap_or("null");
            let bid_s = bid.unwrap_or("null");
            legs.borrow_mut()
                .push(format!("load_boost_from_store:{dom_s}:{bid_s}"));
            boost_handle
        },
        || {
            legs.borrow_mut()
                .push("resolve_browser_fallback".to_string());
            fallback_handle
        },
        |boost, br| legs.borrow_mut().push(format!("share_boost:{boost}:{br}")),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0473 onPickerPickedCallback wiring — the THREE-leg order
/// (disable → append → remove); the template VERBATIM port-side
/// (the raw newlines ride the leg). VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_picker_picked_callback(
    spec: &TraceSpec,
) -> Verdict {
    let css_selector: String = serde_json::from_value(spec.call["css_selector"].clone())
        .expect("the picker-callback trace carries the selector");
    let legs = RefCell::new(Vec::<String>::new());
    on_picker_picked_callback(
        &css_selector,
        || legs.borrow_mut().push("disable_all_pickers".to_string()),
        |code| legs.borrow_mut().push(format!("append_code:{code}")),
        || legs.borrow_mut().push("remove_picker_observer".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0480 onUpdatePickerObserver wiring — the FALSY guard
/// (None — the early return; the empty string falls through both
/// == branches — silent); the onenable/ondisable pair; NO final
/// else. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_update_picker_observer(
    spec: &TraceSpec,
) -> Verdict {
    let data: Option<String> = serde_json::from_value(spec.call["data"].clone())
        .expect("the observer-dispatch trace carries the data");
    let legs = RefCell::new(Vec::<String>::new());
    on_update_picker_observer(
        data.as_deref(),
        || legs.borrow_mut().push("add_picker_observer".to_string()),
        || legs.borrow_mut().push("remove_picker_observer".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0481 onUpdateZapValue wiring — the ?? 0 default rides
/// the port side; the loop order («zap» FIRST, «focus» SECOND);
/// per mode the TWO gets (the handles map is the trace fact), the
/// textContent truthiness (0 — the empty segment), the hideicon
/// STRINGS. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_update_zap_value(
    spec: &TraceSpec,
) -> Verdict {
    let zap_len: usize = serde_json::from_value(spec.call["zap_len"].clone())
        .expect("the zap-value trace carries the zap length");
    let focus_len: Option<usize> = serde_json::from_value(spec.call["focus_len"].clone())
        .expect("the zap-value trace carries the focus length");
    let handles: std::collections::BTreeMap<String, u64> =
        serde_json::from_value(spec.call["handles"].clone())
            .expect("the zap-value trace carries the handles map");
    let legs = RefCell::new(Vec::<String>::new());
    on_update_zap_value(
        zap_len,
        focus_len,
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            *handles
                .get(id)
                .expect("the handles map covers the queried id")
        },
        |handle, text| {
            legs.borrow_mut()
                .push(format!("set_text_content:{handle}:{text}"))
        },
        |handle, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{handle}:{attr}:{value}"))
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0487 onBoostCasePressed wiring — the FOUR-WAY == cycle
/// (case-SENSITIVE — the else-default); the changeWasMade=true
/// UNCONDITIONAL; the written pair rides the TUPLE return (the
/// json! shape — no serde on the tuple). VOID result — the
/// observable is the pair + the legs.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_boost_case_pressed(
    spec: &TraceSpec,
) -> Verdict {
    let text_case_override: String =
        serde_json::from_value(spec.call["text_case_override"].clone())
            .expect("the case-cycle trace carries the override");
    let legs = RefCell::new(Vec::<String>::new());
    let (next_case, changed) = on_boost_case_pressed(
        &text_case_override,
        || {
            legs.borrow_mut()
                .push("update_case_button_visuals".to_string())
        },
        || legs.borrow_mut().push("update_current_boost".to_string()),
    );
    let observed = legs.borrow().clone();
    let actual = serde_json::to_value((next_case, changed)).expect("the written pair serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0499 onToggleDisable wiring — the negation IS port-side
/// logic; the DEFAULT userAction=true (None — the write;
/// Some(false) — the member KEEPS its value); the written pair
/// rides the TUPLE return.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_toggle_disable(
    spec: &TraceSpec,
) -> Verdict {
    let enable_color_boost: bool = serde_json::from_value(spec.call["enable_color_boost"].clone())
        .expect("the toggle-disable trace carries the flag");
    let change_was_made: bool = serde_json::from_value(spec.call["change_was_made"].clone())
        .expect("the toggle-disable trace carries the member");
    let user_action: Option<bool> = serde_json::from_value(spec.call["user_action"].clone())
        .expect("the toggle-disable trace carries the action");
    let legs = RefCell::new(Vec::<String>::new());
    let (next_flag, next_change) = on_toggle_disable(
        enable_color_boost,
        change_was_made,
        user_action,
        || {
            legs.borrow_mut()
                .push("update_button_toggle_visuals".to_string())
        },
        || legs.borrow_mut().push("update_current_boost".to_string()),
    );
    let observed = legs.borrow().clone();
    let actual =
        serde_json::to_value((next_flag, next_change)).expect("the written pair serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0500 onToggleInvert wiring — the SIBLING (the field
/// smartInvert) — the SAME shape; the written pair rides the
/// TUPLE return.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_toggle_invert(
    spec: &TraceSpec,
) -> Verdict {
    let smart_invert: bool = serde_json::from_value(spec.call["smart_invert"].clone())
        .expect("the toggle-invert trace carries the flag");
    let change_was_made: bool = serde_json::from_value(spec.call["change_was_made"].clone())
        .expect("the toggle-invert trace carries the member");
    let user_action: Option<bool> = serde_json::from_value(spec.call["user_action"].clone())
        .expect("the toggle-invert trace carries the action");
    let legs = RefCell::new(Vec::<String>::new());
    let (next_flag, next_change) = on_toggle_invert(
        smart_invert,
        change_was_made,
        user_action,
        || {
            legs.borrow_mut()
                .push("update_button_toggle_visuals".to_string())
        },
        || legs.borrow_mut().push("update_current_boost".to_string()),
    );
    let observed = legs.borrow().clone();
    let actual =
        serde_json::to_value((next_flag, next_change)).expect("the written pair serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0509 updateCurrentBoost wiring — the THREE-leg order
/// (load → the member write → the commit); the SAME handle flows
/// from leg one. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_update_current_boost(
    spec: &TraceSpec,
) -> Verdict {
    let domain: String = serde_json::from_value(spec.call["domain"].clone())
        .expect("the update-current trace carries the domain");
    let boost_id: String = serde_json::from_value(spec.call["boost_id"].clone())
        .expect("the update-current trace carries the id");
    let boost_data: u64 = serde_json::from_value(spec.call["boost_data"].clone())
        .expect("the update-current trace carries the data handle");
    let boost_handle: u64 = serde_json::from_value(spec.call["boost_handle"].clone())
        .expect("the update-current trace carries the boost handle");
    let legs = RefCell::new(Vec::<String>::new());
    update_current_boost(
        &domain,
        &boost_id,
        boost_data,
        |dom, bid| {
            legs.borrow_mut()
                .push(format!("load_boost_from_store:{dom}:{bid}"));
            boost_handle
        },
        |boost, data| {
            legs.borrow_mut()
                .push(format!("write_boost_data:{boost}:{data}"))
        },
        |boost| legs.borrow_mut().push(format!("update_boost:{boost}")),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0510 deleteBoost wiring — the FOUR-leg order (load →
/// delete → clear → close); the loaded handle flows through.
/// VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_delete_boost(spec: &TraceSpec) -> Verdict {
    let domain: String = serde_json::from_value(spec.call["domain"].clone())
        .expect("the delete trace carries the domain");
    let boost_id: String = serde_json::from_value(spec.call["boost_id"].clone())
        .expect("the delete trace carries the id");
    let boost_handle: u64 = serde_json::from_value(spec.call["boost_handle"].clone())
        .expect("the delete trace carries the boost handle");
    let legs = RefCell::new(Vec::<String>::new());
    delete_boost(
        &domain,
        &boost_id,
        |dom, bid| {
            legs.borrow_mut()
                .push(format!("load_boost_from_store:{dom}:{bid}"));
            boost_handle
        },
        |boost| legs.borrow_mut().push(format!("delete_boost:{boost}")),
        || {
            legs.borrow_mut()
                .push("clear_current_boost_data".to_string())
        },
        || legs.borrow_mut().push("close_editor_window".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0514 onSaveBoostClick wiring — the exportBoost await is
/// host-side (falsy — false); the truthy guard; the l10n id
/// VERBATIM port-side. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_save_boost_click(
    spec: &TraceSpec,
) -> Verdict {
    let export_success: bool = serde_json::from_value(spec.call["export_success"].clone())
        .expect("the save-click trace carries the outcome");
    let legs = RefCell::new(Vec::<String>::new());
    on_save_boost_click(export_success, |l10n| {
        legs.borrow_mut().push(format!("show_toast:{l10n}"))
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0515 onLoadBoostClick wiring — the importBoost await is
/// host-side (falsy — None); the TRUTHY guard (None — SILENT —
/// zero legs); the THREE-leg order. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_load_boost_click(
    spec: &TraceSpec,
) -> Verdict {
    let imported_data: Option<u64> = serde_json::from_value(spec.call["imported_data"].clone())
        .expect("the load-click trace carries the import fact");
    let legs = RefCell::new(Vec::<String>::new());
    on_load_boost_click(
        imported_data,
        |data| {
            legs.borrow_mut()
                .push(format!("set_current_boost_data:{data}"))
        },
        || legs.borrow_mut().push("update_all_visuals".to_string()),
        || {
            legs.borrow_mut()
                .push("window_import_animation".to_string())
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0519 handleClose wiring — uninit FIRST always; the
/// THREE-state guard (Some(true) — the save; Some(false) — the
/// load + delete with the RAW members; None — NEITHER path, the
/// quirk); disableAllPickers LAST always. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_handle_close(spec: &TraceSpec) -> Verdict {
    let change_state: Option<bool> = serde_json::from_value(spec.call["change_state"].clone())
        .expect("the close trace carries the change state");
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the close trace carries the domain");
    let id: Option<String> =
        serde_json::from_value(spec.call["id"].clone()).expect("the close trace carries the id");
    let boost_handle: u64 = serde_json::from_value(spec.call["boost_handle"].clone())
        .expect("the close trace carries the boost handle");
    let legs = RefCell::new(Vec::<String>::new());
    handle_close(
        change_state,
        domain.as_deref(),
        id.as_deref(),
        || legs.borrow_mut().push("uninit".to_string()),
        || legs.borrow_mut().push("save_boost".to_string()),
        |dom, bid| {
            let dom_s = dom.unwrap_or("null");
            let bid_s = bid.unwrap_or("null");
            legs.borrow_mut()
                .push(format!("load_boost_from_store:{dom_s}:{bid_s}"));
            boost_handle
        },
        |boost| legs.borrow_mut().push(format!("delete_boost:{boost}")),
        || legs.borrow_mut().push("disable_all_pickers".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0520 loadBoost wiring — the SIX-step order (load → set
/// data → set info → save → init → visuals); the domain rides
/// RAW (None — "null"); the triple resolves host-side (the id is
/// the RESOLVED UUID). VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_load_boost(spec: &TraceSpec) -> Verdict {
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the load trace carries the domain");
    let triple: (u64, u64, String) = serde_json::from_value(spec.call["triple"].clone())
        .expect("the load trace carries the resolved triple");
    let (handle, data, bid_str) = triple;
    let legs = RefCell::new(Vec::<String>::new());
    load_boost(
        domain.as_deref(),
        |dom| {
            let dom_s = dom.unwrap_or("null");
            legs.borrow_mut().push(format!("load_active_boost:{dom_s}"));
            (handle, data, bid_str.clone())
        },
        |data| {
            legs.borrow_mut()
                .push(format!("set_current_boost_data:{data}"))
        },
        |dom, bid| {
            let dom_s = dom.unwrap_or("null");
            legs.borrow_mut()
                .push(format!("set_boost_info:{dom_s}:{bid}"));
        },
        |handle| {
            legs.borrow_mut()
                .push(format!("save_boost_to_store:{handle}"))
        },
        || legs.borrow_mut().push("init_code_editor".to_string()),
        || legs.borrow_mut().push("update_all_visuals".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0522 saveBoost wiring — the THREE-state guard (None /
/// Some(false) — return); the load with the RAW members; the
/// write-back leg BEFORE the save leg; the SAME handle flows.
/// VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_save_boost(spec: &TraceSpec) -> Verdict {
    let change_state: Option<bool> = serde_json::from_value(spec.call["change_state"].clone())
        .expect("the save trace carries the change state");
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the save trace carries the domain");
    let id: Option<String> =
        serde_json::from_value(spec.call["id"].clone()).expect("the save trace carries the id");
    let boost_handle: u64 = serde_json::from_value(spec.call["boost_handle"].clone())
        .expect("the save trace carries the boost handle");
    let legs = RefCell::new(Vec::<String>::new());
    save_boost(
        change_state,
        domain.as_deref(),
        id.as_deref(),
        |dom, bid| {
            let dom_s = dom.unwrap_or("null");
            let bid_s = bid.unwrap_or("null");
            legs.borrow_mut()
                .push(format!("load_boost_from_store:{dom_s}:{bid_s}"));
            boost_handle
        },
        |boost| legs.borrow_mut().push(format!("set_boost_data:{boost}")),
        |boost| {
            legs.borrow_mut()
                .push(format!("save_boost_to_store:{boost}"))
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- B105: the slice-4 color-theme + visuals cluster (16 wires)
// --- (INTEGRATION-105 — the third ZenBoosts extension of this
// --- file; the leg conventions ride the b104 house style: the
// --- bare-id get_element_by_id legs, the zero-arg seams ride
// --- BARE names, the carrier bundle mirrors the BoostDataWrite
// --- precedent).

/// The Q0457 updateColorScheme wiring — the ternary x the
/// ready guard (the colorScheme leg FIRST + UNCONDITIONAL; the
/// editor block CONDITIONAL — the container id VERBATIM + the
/// iframe chain handle + the «theme-» concat visible in the
/// class leg). VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_update_color_scheme(
    spec: &TraceSpec,
) -> Verdict {
    let is_dark_mode: bool = serde_json::from_value(spec.call["is_dark_mode"].clone())
        .expect("the color-scheme trace carries the dark-mode flag");
    let code_editor_ready: bool = serde_json::from_value(spec.call["code_editor_ready"].clone())
        .expect("the color-scheme trace carries the ready flag");
    let container: u64 = serde_json::from_value(spec.call["container"].clone())
        .expect("the color-scheme trace carries the container handle");
    let editor_el: u64 = serde_json::from_value(spec.call["editor_el"].clone())
        .expect("the color-scheme trace carries the editor handle");
    let legs = RefCell::new(Vec::<String>::new());
    update_color_scheme(
        is_dark_mode,
        code_editor_ready,
        |scheme| {
            legs.borrow_mut().push(format!("set_color_scheme:{scheme}"));
        },
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            container
        },
        |_handle| {
            legs.borrow_mut()
                .push("query_iframe_document_element".to_string());
            editor_el
        },
        |handle, class| {
            legs.borrow_mut()
                .push(format!("set_class_name:{handle}:{class}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0476 onUpdateZapButtonVisual wiring — the mode loop
/// («zap» FIRST, «focus» SECOND — the port-side literal); per
/// mode the get (the handles map is the trace fact), the TWO
/// sendQuery legs (the awaits host-side — the topics + the
/// mode payloads flow), the enabled || any truthiness (the
/// «true»/«false» STRINGS). VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_update_zap_button_visual(
    spec: &TraceSpec,
) -> Verdict {
    let enabled_zap: bool = serde_json::from_value(spec.call["enabled_zap"].clone())
        .expect("the zap-visual trace carries the enabled zap flag");
    let any_zap: bool = serde_json::from_value(spec.call["any_zap"].clone())
        .expect("the zap-visual trace carries the any zap flag");
    let enabled_focus: bool = serde_json::from_value(spec.call["enabled_focus"].clone())
        .expect("the zap-visual trace carries the enabled focus flag");
    let any_focus: bool = serde_json::from_value(spec.call["any_focus"].clone())
        .expect("the zap-visual trace carries the any focus flag");
    let handles: std::collections::BTreeMap<String, u64> =
        serde_json::from_value(spec.call["handles"].clone())
            .expect("the zap-visual trace carries the handles map");
    let legs = RefCell::new(Vec::<String>::new());
    on_update_zap_button_visual(
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            *handles
                .get(id)
                .expect("the handles map covers the queried id")
        },
        |topic, mode| {
            legs.borrow_mut().push(format!("send_query:{topic}:{mode}"));
            match (topic, mode) {
                ("ZenBoost:ZapModeEnabled", "zap") => enabled_zap,
                ("ZenBoost:ZapModeAny", "zap") => any_zap,
                ("ZenBoost:ZapModeEnabled", "focus") => enabled_focus,
                ("ZenBoost:ZapModeAny", "focus") => any_focus,
                _ => false,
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

/// The Q0482 initColorPicker wiring — the FOUR bind legs FIRST
/// in source order; the FOUR registrations with the TWO targets
/// kept apart (the doc + the themePicker handles ride the trace
/// facts); the WRITTEN-STATE return (the four handles).
pub(in crate::host::equivalence) fn wire_boosts_editor_init_color_picker(
    spec: &TraceSpec,
) -> Verdict {
    let doc: u64 = serde_json::from_value(spec.call["doc"].clone())
        .expect("the init-picker trace carries the doc handle");
    let theme_picker: u64 = serde_json::from_value(spec.call["theme_picker"].clone())
        .expect("the init-picker trace carries the theme-picker handle");
    let binds: std::collections::BTreeMap<String, u64> =
        serde_json::from_value(spec.call["binds"].clone())
            .expect("the init-picker trace carries the binds map");
    let bind_mouse_move: u64 = *binds
        .get("mouse_move")
        .expect("the binds map covers the mouse-move bind");
    let bind_mouse_up: u64 = *binds
        .get("mouse_up")
        .expect("the binds map covers the mouse-up bind");
    let bind_mouse_down: u64 = *binds
        .get("mouse_down")
        .expect("the binds map covers the mouse-down bind");
    let bind_theme_picker_click: u64 = *binds
        .get("theme_picker_click")
        .expect("the binds map covers the theme-picker-click bind");
    let legs = RefCell::new(Vec::<String>::new());
    let written = init_color_picker(
        doc,
        theme_picker,
        || {
            legs.borrow_mut()
                .push(format!("bind_mouse_move:{bind_mouse_move}"));
            bind_mouse_move
        },
        || {
            legs.borrow_mut()
                .push(format!("bind_mouse_up:{bind_mouse_up}"));
            bind_mouse_up
        },
        || {
            legs.borrow_mut()
                .push(format!("bind_mouse_down:{bind_mouse_down}"));
            bind_mouse_down
        },
        || {
            legs.borrow_mut()
                .push(format!("bind_theme_picker_click:{bind_theme_picker_click}"));
            bind_theme_picker_click
        },
        |target, event, handle| {
            legs.borrow_mut()
                .push(format!("add_listener:{target}:{event}:{handle}"));
        },
    );
    let observed = legs.borrow().clone();
    let actual = Value::Array(vec![
        Value::from(written.0),
        Value::from(written.1),
        Value::from(written.2),
        Value::from(written.3),
    ]);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0483 uninitColorPicker wiring — the MIRROR of the init
/// sibling: the FOUR removal legs in the init registration
/// order; the FOUR null-writes AFTER in a DIFFERENT order
/// (themePickerClick FIRST). VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_uninit_color_picker(
    spec: &TraceSpec,
) -> Verdict {
    let doc: u64 = serde_json::from_value(spec.call["doc"].clone())
        .expect("the uninit-picker trace carries the doc handle");
    let theme_picker: u64 = serde_json::from_value(spec.call["theme_picker"].clone())
        .expect("the uninit-picker trace carries the theme-picker handle");
    let mouse_move: u64 = serde_json::from_value(spec.call["mouse_move"].clone())
        .expect("the uninit-picker trace carries the mouse-move handle");
    let mouse_up: u64 = serde_json::from_value(spec.call["mouse_up"].clone())
        .expect("the uninit-picker trace carries the mouse-up handle");
    let mouse_down: u64 = serde_json::from_value(spec.call["mouse_down"].clone())
        .expect("the uninit-picker trace carries the mouse-down handle");
    let theme_picker_click: u64 = serde_json::from_value(spec.call["theme_picker_click"].clone())
        .expect("the uninit-picker trace carries the theme-picker-click handle");
    let legs = RefCell::new(Vec::<String>::new());
    uninit_color_picker(
        doc,
        theme_picker,
        mouse_move,
        mouse_up,
        mouse_down,
        theme_picker_click,
        |target, event, handle| {
            legs.borrow_mut()
                .push(format!("remove_listener:{target}:{event}:{handle}"));
        },
        || {
            legs.borrow_mut()
                .push("null_theme_picker_click".to_string())
        },
        || legs.borrow_mut().push("null_mouse_move".to_string()),
        || legs.borrow_mut().push("null_mouse_up".to_string()),
        || legs.borrow_mut().push("null_mouse_down".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0484 onMouseMove wiring — the minDragDistance guard
/// (the STRICT > boundary — dist == 4 SILENT); the FOUR legs in
/// order; the dragTarget branch (secondary — setSecondaryDotPos)
/// ELSE-IF target.id (magic-theme — NEITHER dot leg; otherwise
/// setDotPos with the false flag). VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_mouse_move(spec: &TraceSpec) -> Verdict {
    let client_x: f64 = serde_json::from_value(spec.call["client_x"].clone())
        .expect("the mouse-move trace carries the client x");
    let client_y: f64 = serde_json::from_value(spec.call["client_y"].clone())
        .expect("the mouse-move trace carries the client y");
    let mouse_down_x: f64 = serde_json::from_value(spec.call["mouse_down_x"].clone())
        .expect("the mouse-move trace carries the mouse-down x");
    let mouse_down_y: f64 = serde_json::from_value(spec.call["mouse_down_y"].clone())
        .expect("the mouse-move trace carries the mouse-down y");
    let is_mouse_down: bool = serde_json::from_value(spec.call["is_mouse_down"].clone())
        .expect("the mouse-move trace carries the mouse-down flag");
    let drag_target: String = serde_json::from_value(spec.call["drag_target"].clone())
        .expect("the mouse-move trace carries the drag target");
    let target_id: String = serde_json::from_value(spec.call["target_id"].clone())
        .expect("the mouse-move trace carries the target id");
    let legs = RefCell::new(Vec::<String>::new());
    on_mouse_move(
        client_x,
        client_y,
        mouse_down_x,
        mouse_down_y,
        is_mouse_down,
        &drag_target,
        &target_id,
        |flag| legs.borrow_mut().push(format!("set_was_dragging:{flag}")),
        || legs.borrow_mut().push("prevent_default".to_string()),
        |flag| legs.borrow_mut().push(format!("set_change_made:{flag}")),
        || {
            legs.borrow_mut()
                .push("update_button_toggle_visuals".to_string())
        },
        |x, y| {
            legs.borrow_mut()
                .push(format!("set_secondary_dot_pos:{x}:{y}"));
        },
        |x, y, flag| {
            legs.borrow_mut()
                .push(format!("set_dot_pos:{x}:{y}:{flag}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0485 onMouseDown wiring — the RIGHT-button guard
/// (=== 2 — SILENT); the THREE field writes in source order.
/// VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_mouse_down(spec: &TraceSpec) -> Verdict {
    let button: u16 = serde_json::from_value(spec.call["button"].clone())
        .expect("the mouse-down trace carries the button");
    let client_x: f64 = serde_json::from_value(spec.call["client_x"].clone())
        .expect("the mouse-down trace carries the client x");
    let client_y: f64 = serde_json::from_value(spec.call["client_y"].clone())
        .expect("the mouse-down trace carries the client y");
    let target_id: String = serde_json::from_value(spec.call["target_id"].clone())
        .expect("the mouse-down trace carries the target id");
    let legs = RefCell::new(Vec::<String>::new());
    on_mouse_down(
        button,
        client_x,
        client_y,
        &target_id,
        |x, y| {
            legs.borrow_mut()
                .push(format!("set_mouse_down_position:{x}:{y}"));
        },
        |flag| legs.borrow_mut().push(format!("set_is_mouse_down:{flag}")),
        |id| legs.borrow_mut().push(format!("set_drag_target:{id}")),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0486 onMouseUp wiring — the MIRROR guard (=== 2 —
/// SILENT); the TWO field writes in source order. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_mouse_up(spec: &TraceSpec) -> Verdict {
    let button: u16 = serde_json::from_value(spec.call["button"].clone())
        .expect("the mouse-up trace carries the button");
    let legs = RefCell::new(Vec::<String>::new());
    on_mouse_up(
        button,
        |flag| legs.borrow_mut().push(format!("set_is_mouse_down:{flag}")),
        |flag| legs.borrow_mut().push(format!("set_was_dragging:{flag}")),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0488 onBoostSizePressed wiring — the FIVE-way cycle
/// (EXACT f64 equality); the 0.9 arm carries the OVERRIDE call
/// (the value AFTER the assignment — 1, NOT the old 0.9); the
/// TWO trailing legs; the written-state return (the json_f64
/// form — the whole floats as integers).
pub(in crate::host::equivalence) fn wire_boosts_editor_on_boost_size_pressed(
    spec: &TraceSpec,
) -> Verdict {
    let size_override: f64 = serde_json::from_value(spec.call["size_override"].clone())
        .expect("the size-pressed trace carries the size override");
    let linked_browser: u64 = serde_json::from_value(spec.call["linked_browser"].clone())
        .expect("the size-pressed trace carries the browser handle");
    let legs = RefCell::new(Vec::<String>::new());
    let final_size = on_boost_size_pressed(
        size_override,
        linked_browser,
        |browser, value, flag| {
            legs.borrow_mut().push(format!(
                "update_boost_size_override:{browser}:{value}:{flag}"
            ));
        },
        || {
            legs.borrow_mut()
                .push("update_size_button_visuals".to_string())
        },
        || legs.borrow_mut().push("update_current_boost".to_string()),
    );
    let observed = legs.borrow().clone();
    let actual = json_f64(final_size);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0489 onColorOptionChange wiring — the THREE get+read
/// legs keep source order (the bare-id legs; the handles map
/// routes the value reads); the ColorOptionWrite carrier bundle
/// (the BoostDataWrite precedent); the updateCurrentBoost TAIL.
/// VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_on_color_option_change(
    spec: &TraceSpec,
) -> Verdict {
    let contrast: String = serde_json::from_value(spec.call["contrast"].clone())
        .expect("the color-option trace carries the contrast");
    let brightness: String = serde_json::from_value(spec.call["brightness"].clone())
        .expect("the color-option trace carries the brightness");
    let saturation: String = serde_json::from_value(spec.call["saturation"].clone())
        .expect("the color-option trace carries the saturation");
    let handles: std::collections::BTreeMap<String, u64> =
        serde_json::from_value(spec.call["handles"].clone())
            .expect("the color-option trace carries the handles map");
    let contrast_handle: u64 = *handles
        .get("zen-boost-color-contrast")
        .expect("the handles map covers the contrast slider");
    let brightness_handle: u64 = *handles
        .get("zen-boost-color-brightness")
        .expect("the handles map covers the brightness slider");
    let saturation_handle: u64 = *handles
        .get("zen-boost-color-saturation")
        .expect("the handles map covers the saturation slider");
    let legs = RefCell::new(Vec::<String>::new());
    on_color_option_change(
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            match id {
                "zen-boost-color-contrast" => contrast_handle,
                "zen-boost-color-brightness" => brightness_handle,
                "zen-boost-color-saturation" => saturation_handle,
                _ => 0,
            }
        },
        |handle| {
            legs.borrow_mut().push(format!("get_value:{handle}"));
            if handle == contrast_handle {
                contrast.clone()
            } else if handle == brightness_handle {
                brightness.clone()
            } else {
                saturation.clone()
            }
        },
        |write| {
            legs.borrow_mut().push(format!(
                "apply_color_option_write:{}:{}:{}",
                write.contrast, write.brightness, write.saturation
            ));
        },
        || legs.borrow_mut().push("update_current_boost".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0491 onThemePickerClick wiring — preventDefault FIRST;
/// the magic branch (the autoTheme negation + updateCurrentBoost)
/// ELSE-IF the dragTarget branch (the setDotPos with the
/// !wasDragging flag — mutual exclusivity); the toggle visuals
/// LAST; the written triple (the json! shape — no serde on the
/// tuple).
pub(in crate::host::equivalence) fn wire_boosts_editor_on_theme_picker_click(
    spec: &TraceSpec,
) -> Verdict {
    let target_id: String = serde_json::from_value(spec.call["target_id"].clone())
        .expect("the theme-click trace carries the target id");
    let drag_target: String = serde_json::from_value(spec.call["drag_target"].clone())
        .expect("the theme-click trace carries the drag target");
    let auto_theme: bool = serde_json::from_value(spec.call["auto_theme"].clone())
        .expect("the theme-click trace carries the auto-theme flag");
    let client_x: f64 = serde_json::from_value(spec.call["client_x"].clone())
        .expect("the theme-click trace carries the client x");
    let client_y: f64 = serde_json::from_value(spec.call["client_y"].clone())
        .expect("the theme-click trace carries the client y");
    let was_dragging: bool = serde_json::from_value(spec.call["was_dragging"].clone())
        .expect("the theme-click trace carries the was-dragging flag");
    let legs = RefCell::new(Vec::<String>::new());
    let written = on_theme_picker_click(
        &target_id,
        &drag_target,
        auto_theme,
        client_x,
        client_y,
        was_dragging,
        || legs.borrow_mut().push("prevent_default".to_string()),
        || legs.borrow_mut().push("update_current_boost".to_string()),
        |x, y, flag| {
            legs.borrow_mut()
                .push(format!("set_dot_pos:{x}:{y}:{flag}"));
        },
        || {
            legs.borrow_mut()
                .push("update_button_toggle_visuals".to_string())
        },
    );
    let observed = legs.borrow().clone();
    let actual = serde_json::to_value(written).expect("the written triple serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0498 initArcSVG wiring — the container query leg FIRST;
/// the zero-dimension guard (the port-owned logic); the tree
/// build (the element handles ride the trace list — the create
/// legs carry the tag); the cssText VERBATIM; the container
/// position BEFORE the final append. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_init_arc_svg(spec: &TraceSpec) -> Verdict {
    let client_width: u64 = serde_json::from_value(spec.call["client_width"].clone())
        .expect("the arc-svg trace carries the client width");
    let client_height: u64 = serde_json::from_value(spec.call["client_height"].clone())
        .expect("the arc-svg trace carries the client height");
    let container: u64 = serde_json::from_value(spec.call["container"].clone())
        .expect("the arc-svg trace carries the container handle");
    let element_handles: Vec<u64> = serde_json::from_value(spec.call["element_handles"].clone())
        .expect("the arc-svg trace carries the element handles");
    let legs = RefCell::new(Vec::<String>::new());
    let mut idx = 0usize;
    init_arc_svg(
        client_width,
        client_height,
        || {
            legs.borrow_mut().push("query_container".to_string());
            container
        },
        |_ns, tag| {
            let handle = *element_handles
                .get(idx)
                .expect("the element-handles list covers the create calls");
            idx += 1;
            legs.borrow_mut()
                .push(format!("create_element_ns:{handle}:{tag}"));
            handle
        },
        |handle, class| {
            legs.borrow_mut()
                .push(format!("class_add:{handle}:{class}"));
        },
        |handle, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{handle}:{attr}:{value}"));
        },
        |handle, prop, value| {
            legs.borrow_mut()
                .push(format!("set_style:{handle}:{prop}:{value}"));
        },
        |parent, child| {
            legs.borrow_mut()
                .push(format!("append_child:{parent}:{child}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0501 updateCaseButtonVisuals wiring — the TWO gets
/// FIRST (the bare-id legs; the handle map rides the trace
/// facts); the case-mode write (the raw value passthrough); the
/// switch arms + the else-default. VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_update_case_button_visuals(
    spec: &TraceSpec,
) -> Verdict {
    let text_case_override: String =
        serde_json::from_value(spec.call["text_case_override"].clone())
            .expect("the case-visuals trace carries the case override");
    let case_button: u64 = serde_json::from_value(spec.call["case_button"].clone())
        .expect("the case-visuals trace carries the case button handle");
    let case_text: u64 = serde_json::from_value(spec.call["case_text"].clone())
        .expect("the case-visuals trace carries the case text handle");
    let legs = RefCell::new(Vec::<String>::new());
    update_case_button_visuals(
        &text_case_override,
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            match id {
                "zen-boost-case" => case_button,
                "zen-boost-case-text" => case_text,
                _ => 0,
            }
        },
        |handle, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{handle}:{attr}:{value}"));
        },
        |handle, value| {
            legs.borrow_mut()
                .push(format!("set_style_display:{handle}:{value}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0502 updateSizeButtonVisuals wiring — the THREE gets
/// FIRST; the FIVE arms (EXACT f64 equality — NO default — the
/// fall-through quirk); the UNCONDITIONAL tail (the port
/// formats the percent — the leg rides the formatted string).
/// VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_update_size_button_visuals(
    spec: &TraceSpec,
) -> Verdict {
    let size_override: f64 = serde_json::from_value(spec.call["size_override"].clone())
        .expect("the size-visuals trace carries the size override");
    let size_button: u64 = serde_json::from_value(spec.call["size_button"].clone())
        .expect("the size-visuals trace carries the size button handle");
    let size_text: u64 = serde_json::from_value(spec.call["size_text"].clone())
        .expect("the size-visuals trace carries the size text handle");
    let size_value: u64 = serde_json::from_value(spec.call["size_value"].clone())
        .expect("the size-visuals trace carries the size value handle");
    let legs = RefCell::new(Vec::<String>::new());
    update_size_button_visuals(
        size_override,
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            match id {
                "zen-boost-size" => size_button,
                "zen-boost-size-text" => size_text,
                "zen-boost-size-value" => size_value,
                _ => 0,
            }
        },
        |handle, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{handle}:{attr}:{value}"));
        },
        |handle, value| {
            legs.borrow_mut()
                .push(format!("set_style_display:{handle}:{value}"));
        },
        |handle, value| {
            legs.borrow_mut().push(format!("set_html:{handle}:{value}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0503 updateButtonToggleVisuals wiring — the THREE gets
/// FIRST (the handles do NOT follow get order); the FOUR blocks
/// in source order (the THIRD INVERTED — !enable ADDs the
/// transparent class); the gradient block the disjunction.
/// VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_update_button_toggle_visuals(
    spec: &TraceSpec,
) -> Verdict {
    let auto_theme: bool = serde_json::from_value(spec.call["auto_theme"].clone())
        .expect("the toggle-visuals trace carries the auto-theme flag");
    let smart_invert: bool = serde_json::from_value(spec.call["smart_invert"].clone())
        .expect("the toggle-visuals trace carries the smart-invert flag");
    let enable_color_boost: bool = serde_json::from_value(spec.call["enable_color_boost"].clone())
        .expect("the toggle-visuals trace carries the enable flag");
    let invert: u64 = serde_json::from_value(spec.call["invert"].clone())
        .expect("the toggle-visuals trace carries the invert handle");
    let disable: u64 = serde_json::from_value(spec.call["disable"].clone())
        .expect("the toggle-visuals trace carries the disable handle");
    let magic_theme: u64 = serde_json::from_value(spec.call["magic_theme"].clone())
        .expect("the toggle-visuals trace carries the magic-theme handle");
    let gradient: u64 = serde_json::from_value(spec.call["gradient"].clone())
        .expect("the toggle-visuals trace carries the gradient handle");
    let legs = RefCell::new(Vec::<String>::new());
    update_button_toggle_visuals(
        auto_theme,
        smart_invert,
        enable_color_boost,
        gradient,
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            match id {
                "zen-boost-invert" => invert,
                "zen-boost-disable" => disable,
                "zen-boost-magic-theme" => magic_theme,
                _ => 0,
            }
        },
        |handle, class| {
            legs.borrow_mut()
                .push(format!("add_class:{handle}:{class}"));
        },
        |handle, class| {
            legs.borrow_mut()
                .push(format!("remove_class:{handle}:{class}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0504 updateColorControlSliderVisuals wiring — the
/// MIRROR of the color-option sibling: the THREE gets FIRST
/// (the bare-id legs), then the THREE .value writes (each field
/// flows to ITS OWN slider — the pairing witness). NO tail.
/// VOID.
pub(in crate::host::equivalence) fn wire_boosts_editor_update_color_control_slider_visuals(
    spec: &TraceSpec,
) -> Verdict {
    let contrast: String = serde_json::from_value(spec.call["contrast"].clone())
        .expect("the slider-visuals trace carries the contrast");
    let brightness: String = serde_json::from_value(spec.call["brightness"].clone())
        .expect("the slider-visuals trace carries the brightness");
    let saturation: String = serde_json::from_value(spec.call["saturation"].clone())
        .expect("the slider-visuals trace carries the saturation");
    let contrast_handle: u64 = serde_json::from_value(spec.call["contrast_handle"].clone())
        .expect("the slider-visuals trace carries the contrast handle");
    let brightness_handle: u64 = serde_json::from_value(spec.call["brightness_handle"].clone())
        .expect("the slider-visuals trace carries the brightness handle");
    let saturation_handle: u64 = serde_json::from_value(spec.call["saturation_handle"].clone())
        .expect("the slider-visuals trace carries the saturation handle");
    let legs = RefCell::new(Vec::<String>::new());
    update_color_control_slider_visuals(
        contrast,
        brightness,
        saturation,
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            match id {
                "zen-boost-color-contrast" => contrast_handle,
                "zen-boost-color-brightness" => brightness_handle,
                "zen-boost-color-saturation" => saturation_handle,
                _ => 0,
            }
        },
        |handle, value| {
            legs.borrow_mut()
                .push(format!("set_value:{handle}:{value}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0521 updateAllVisuals wiring — the seam CALL (the typed
/// no-op value — the getEmptyBoostEntry DONE port feeds it); the
/// editor text sync; the name text; the queries + the rect; the
/// falsy size guard; the normalization; the px legs (the port
/// formats — the leg rides the formatted string); the SECONDARY
/// raw; the TEN follow-ups IN ORDER; the written triple (the
/// json_f64 form).
pub(in crate::host::equivalence) fn wire_boosts_editor_update_all_visuals(
    spec: &TraceSpec,
) -> Verdict {
    let custom_css: String = serde_json::from_value(spec.call["custom_css"].clone())
        .expect("the all-visuals trace carries the custom css");
    let boost_name: String = serde_json::from_value(spec.call["boost_name"].clone())
        .expect("the all-visuals trace carries the boost name");
    let size_override: f64 = serde_json::from_value(spec.call["size_override"].clone())
        .expect("the all-visuals trace carries the size override");
    let dot_x: f64 = serde_json::from_value(spec.call["dot_x"].clone())
        .expect("the all-visuals trace carries the dot x");
    let dot_y: f64 = serde_json::from_value(spec.call["dot_y"].clone())
        .expect("the all-visuals trace carries the dot y");
    let dot_sec_x: f64 = serde_json::from_value(spec.call["dot_sec_x"].clone())
        .expect("the all-visuals trace carries the secondary dot x");
    let dot_sec_y: f64 = serde_json::from_value(spec.call["dot_sec_y"].clone())
        .expect("the all-visuals trace carries the secondary dot y");
    let editor_text: String = serde_json::from_value(spec.call["editor_text"].clone())
        .expect("the all-visuals trace carries the editor text");
    let rect = wire_rect(&spec.call["rect"]);
    let name_el: u64 = serde_json::from_value(spec.call["name_el"].clone())
        .expect("the all-visuals trace carries the name handle");
    let dot: u64 = serde_json::from_value(spec.call["dot"].clone())
        .expect("the all-visuals trace carries the dot handle");
    let dot_sec: u64 = serde_json::from_value(spec.call["dot_sec"].clone())
        .expect("the all-visuals trace carries the secondary dot handle");
    let gradient: u64 = serde_json::from_value(spec.call["gradient"].clone())
        .expect("the all-visuals trace carries the gradient handle");
    let legs = RefCell::new(Vec::<String>::new());
    let written = update_all_visuals(
        &custom_css,
        &boost_name,
        size_override,
        dot_x,
        dot_y,
        dot_sec_x,
        dot_sec_y,
        || {
            legs.borrow_mut().push("get_empty_boost_entry".to_string());
            get_empty_boost_entry()
        },
        || {
            legs.borrow_mut().push("editor_get_text".to_string());
            editor_text.clone()
        },
        |text| legs.borrow_mut().push(format!("editor_set_text:{text}")),
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            name_el
        },
        |handle, text| {
            legs.borrow_mut()
                .push(format!("set_text_content:{handle}:{text}"));
        },
        || {
            legs.borrow_mut().push("query_dot_primary".to_string());
            dot
        },
        || {
            legs.borrow_mut().push("query_dot_secondary".to_string());
            dot_sec
        },
        || {
            legs.borrow_mut().push("query_gradient".to_string());
            gradient
        },
        |gradient| {
            legs.borrow_mut()
                .push(format!("get_bounding_rect:{gradient}"));
            rect
        },
        |handle, prop, value| {
            legs.borrow_mut()
                .push(format!("set_property:{handle}:{prop}:{value}"));
        },
        || {
            legs.borrow_mut()
                .push("update_font_button_visuals".to_string())
        },
        || {
            legs.borrow_mut()
                .push("update_case_button_visuals".to_string())
        },
        || {
            legs.borrow_mut()
                .push("update_size_button_visuals".to_string())
        },
        || {
            legs.borrow_mut()
                .push("update_color_control_slider_visuals".to_string())
        },
        || {
            legs.borrow_mut()
                .push("update_button_toggle_visuals".to_string())
        },
        || legs.borrow_mut().push("update_dot".to_string()),
        || legs.borrow_mut().push("update_circle_radius".to_string()),
        || legs.borrow_mut().push("on_update_zap_value".to_string()),
        || {
            legs.borrow_mut()
                .push("on_update_zap_button_visual".to_string())
        },
        || {
            legs.borrow_mut()
                .push("on_update_code_button_visual".to_string())
        },
    );
    let observed = legs.borrow().clone();
    let actual = Value::Array(vec![
        json_f64(written.0),
        json_f64(written.1),
        json_f64(written.2),
    ]);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the editor remainder slice (INTEGRATION-106 — 11 wires:
// --- Q0453 uninit + Q0456 observe + the font cluster + the
// --- code-button pair + Q0516 windowImportAnimation; Q0511
// --- onNameTextClick stays DEFERRED — the boxed popupshown
// --- callback, the pointer record).

thread_local! {
    /// The on_code_button_pressed leg log — the 'static seams
    /// (get_element_by_id / resize_to / move_to / set_style_display)
    /// forbid reference capture — the thread-scoped cell rides it
    /// (the library_sections DL_ACT_LOG precedent).
    static BE_CODEBTN_LOG: std::cell::RefCell<Vec<String>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// The on_code_back_button_pressed leg log — the same
    /// boxed-seam shape (resize_to / move_to carry 'static).
    static BE_CODEBACK_LOG: std::cell::RefCell<Vec<String>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// The window_import_animation leg log — the 'static seams
    /// (remove_element / append_child / animate /
    /// on_animations_finished) ride the thread-scoped cell.
    static BE_ANIM_LOG: std::cell::RefCell<Vec<String>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// The Q0453 uninit wiring — the TWO DONE sisters FIRST in source
/// order (the chain-witness legs); then the SIX OBSERVERS topics
/// in the port-side const order (the legs witness the TWO-argument
/// FFI call-shape per topic — the self-handle rides ALL 6).
pub(in crate::host::equivalence) fn wire_boosts_editor_uninit(spec: &TraceSpec) -> Verdict {
    let self_handle: u64 = serde_json::from_value(spec.call["self_handle"].clone())
        .expect("the uninit trace carries the self handle");
    let legs = RefCell::new(Vec::<String>::new());
    uninit(
        self_handle,
        || legs.borrow_mut().push("uninit_color_picker".to_string()),
        || legs.borrow_mut().push("remove_picker_observer".to_string()),
        |handle, topic| {
            legs.borrow_mut()
                .push(format!("remove_observer:{handle}:{topic}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0456 observe wiring — the topic dispatcher; the branches
/// ride the JS delegate names (the ABSENT data «null»); the
/// zap-list-update arm carries the WRITE signal (the result bool).
pub(in crate::host::equivalence) fn wire_boosts_editor_observe(spec: &TraceSpec) -> Verdict {
    let subject: u64 = serde_json::from_value(spec.call["subject"].clone())
        .expect("the observe trace carries the subject handle");
    let topic: String = serde_json::from_value(spec.call["topic"].clone())
        .expect("the observe trace carries the topic");
    let data: Option<String> = serde_json::from_value(spec.call["data"].clone())
        .expect("the observe trace carries the data fact");
    let legs = RefCell::new(Vec::<String>::new());
    let made = observe(
        subject,
        &topic,
        data.as_deref(),
        || {
            legs.borrow_mut()
                .push("on_update_zap_button_visual".to_string())
        },
        |branch_data| {
            let seg = branch_data.unwrap_or("null");
            legs.borrow_mut()
                .push("on_update_picker_button_visual".to_string());
            legs.borrow_mut()
                .push(format!("on_update_picker_observer:{seg}"));
        },
        |branch_data| {
            let seg = branch_data.unwrap_or("null");
            legs.borrow_mut()
                .push(format!("on_picker_picked_callback:{seg}"));
        },
        || legs.borrow_mut().push("on_update_zap_value".to_string()),
        || legs.borrow_mut().push("close_editor_window".to_string()),
        || legs.borrow_mut().push("update_color_scheme".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(made)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0465 initFonts wiring — the delegate seams ride the JS
/// names (the common_fonts data TRUNCATED by the trace slot_count
/// — the cell-lightness modeling choice; the real table is TWENTY
/// slots); the create_element handles ride the counter-indexed
/// call list; the resolve seam answers from the call list (the
/// None coerces «undefined» port-side).
pub(in crate::host::equivalence) fn wire_boosts_editor_init_fonts(spec: &TraceSpec) -> Verdict {
    let slot_count: usize = serde_json::from_value(spec.call["slot_count"].clone())
        .expect("the init-fonts trace carries the slot count");
    let fonts: Vec<String> = serde_json::from_value(spec.call["fonts"].clone())
        .expect("the init-fonts trace carries the font list");
    let resolved_fonts: Vec<Option<String>> =
        serde_json::from_value(spec.call["resolved_fonts"].clone())
            .expect("the init-fonts trace carries the resolved-fonts list");
    let custom_fonts_pref: bool = serde_json::from_value(spec.call["custom_fonts_pref"].clone())
        .expect("the init-fonts trace carries the pref answer");
    let created_handles: Vec<u64> = serde_json::from_value(spec.call["created_handles"].clone())
        .expect("the init-fonts trace carries the created-handles list");
    let elements: std::collections::BTreeMap<String, u64> =
        serde_json::from_value(spec.call["elements"].clone())
            .expect("the init-fonts trace carries the element map");
    let query_answer: u64 = serde_json::from_value(spec.call["query_answer"].clone())
        .expect("the init-fonts trace carries the query answer");
    let grid = *elements
        .get("zen-boost-font-grid")
        .expect("the element map covers the font grid");
    let select = *elements
        .get("zen-boost-font-select")
        .expect("the element map covers the font select");
    let toolbar = *elements
        .get("zen-boost-font-toolbar")
        .expect("the element map covers the font toolbar");
    let legs = RefCell::new(Vec::<String>::new());
    let create_index = RefCell::new(0usize);
    let resolve_index = RefCell::new(0usize);
    init_fonts(
        || {
            legs.borrow_mut().push("common_fonts".to_string());
            common_fonts().into_iter().take(slot_count).collect()
        },
        || {
            legs.borrow_mut().push("fetch_font_list".to_string());
            fonts.clone()
        },
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            match id {
                "zen-boost-font-grid" => grid,
                "zen-boost-font-select" => select,
                "zen-boost-font-toolbar" => toolbar,
                _ => 0,
            }
        },
        |tag| {
            legs.borrow_mut().push(format!("create_element:{tag}"));
            let idx = *create_index.borrow();
            let handle = *created_handles
                .get(idx)
                .expect("the created-handles list covers every create_element call");
            create_index.replace(idx + 1);
            handle
        },
        |handle, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{handle}:{attr}:{value}"));
        },
        |handle, first, second| {
            legs.borrow_mut()
                .push(format!("add_class:{handle}:{first}:{second}"));
        },
        |handle, family| {
            legs.borrow_mut()
                .push(format!("set_style_font_family:{handle}:{family}"));
        },
        |handle, html| {
            legs.borrow_mut()
                .push(format!("set_inner_html:{handle}:{html}"));
        },
        |handle, title| {
            legs.borrow_mut()
                .push(format!("set_title:{handle}:{title}"));
        },
        |handle, event| {
            legs.borrow_mut()
                .push(format!("add_event_listener:{handle}:{event}"));
        },
        |parent, child| {
            legs.borrow_mut()
                .push(format!("append_child:{parent}:{child}"));
        },
        |key, default| {
            legs.borrow_mut()
                .push(format!("get_bool_pref:{key}:{default}"));
            custom_fonts_pref
        },
        |handle, hidden| {
            legs.borrow_mut()
                .push(format!("set_hidden:{handle}:{hidden}"));
        },
        |selector| {
            legs.borrow_mut().push(format!("query_selector:{selector}"));
            query_answer
        },
        |handle, value| {
            legs.borrow_mut()
                .push(format!("set_value:{handle}:{value}"));
        },
        |handle, label| {
            legs.borrow_mut()
                .push(format!("set_label:{handle}:{label}"));
        },
        |_slot, _fonts| {
            legs.borrow_mut().push("resolve_font_slot".to_string());
            let idx = *resolve_index.borrow();
            let resolved = resolved_fonts
                .get(idx)
                .expect("the resolved-fonts list covers every slot iteration")
                .clone();
            resolve_index.replace(idx + 1);
            resolved
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0466 fetchFontList wiring — the contract id literal rides
/// the port side (the leg witnesses it — the semicolon + the
/// trailing 1); the resolved list forwards from the call fact.
pub(in crate::host::equivalence) fn wire_boosts_editor_fetch_font_list(
    spec: &TraceSpec,
) -> Verdict {
    let enumerator_handle: u64 = serde_json::from_value(spec.call["enumerator_handle"].clone())
        .expect("the fetch-font-list trace carries the enumerator handle");
    let fonts: Vec<String> = serde_json::from_value(spec.call["fonts"].clone())
        .expect("the fetch-font-list trace carries the font list");
    let legs = RefCell::new(Vec::<String>::new());
    let actual = fetch_font_list(
        |id| {
            legs.borrow_mut().push(format!("create_enumerator:{id}"));
            enumerator_handle
        },
        |handle| {
            legs.borrow_mut().push(format!("enumerate_fonts:{handle}"));
            fonts.clone()
        },
    );
    let observed = legs.borrow().clone();
    let actual_value = serde_json::to_value(actual).expect("the font list serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual_value),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0467 onCodeButtonPressed wiring — the rAF body executes
/// SYNCHRONOUSLY (the harness order-witness — the C5 precedent);
/// the 'static seams ride the thread-scoped log cell (the
/// library_sections DL_ACT_LOG precedent — reference capture is
/// forbidden by the 'static bounds).
pub(in crate::host::equivalence) fn wire_boosts_editor_on_code_button_pressed(
    spec: &TraceSpec,
) -> Verdict {
    let code_editor_width: f64 = serde_json::from_value(spec.call["code_editor_width"].clone())
        .expect("the code-button trace carries the code width");
    let boost_editor_width: f64 = serde_json::from_value(spec.call["boost_editor_width"].clone())
        .expect("the code-button trace carries the boost width");
    let opener_screen_x: f64 = serde_json::from_value(spec.call["opener_screen_x"].clone())
        .expect("the code-button trace carries the opener screen X");
    let opener_outer_width: f64 = serde_json::from_value(spec.call["opener_outer_width"].clone())
        .expect("the code-button trace carries the opener outer width");
    let editor_screen_x: f64 = serde_json::from_value(spec.call["editor_screen_x"].clone())
        .expect("the code-button trace carries the editor screen X");
    let editor_screen_y: f64 = serde_json::from_value(spec.call["editor_screen_y"].clone())
        .expect("the code-button trace carries the editor screen Y");
    let editor_outer_height: f64 = serde_json::from_value(spec.call["editor_outer_height"].clone())
        .expect("the code-button trace carries the editor outer height");
    let editor_attribute: Option<String> =
        serde_json::from_value(spec.call["editor_attribute"].clone())
            .expect("the code-button trace carries the editor attribute");
    let elements: std::collections::BTreeMap<String, u64> =
        serde_json::from_value(spec.call["elements"].clone())
            .expect("the code-button trace carries the element map");
    let win = *elements
        .get("zenBoostWindow")
        .expect("the element map covers the window");
    let editor_root = *elements
        .get("zen-boost-editor-root")
        .expect("the element map covers the editor root");
    let code_root = *elements
        .get("zen-boost-code-editor-root")
        .expect("the element map covers the code root");
    BE_CODEBTN_LOG.with(|log| log.borrow_mut().clear());
    on_code_button_pressed(
        code_editor_width,
        boost_editor_width,
        opener_screen_x,
        opener_outer_width,
        editor_screen_x,
        editor_screen_y,
        editor_outer_height,
        move |id| {
            BE_CODEBTN_LOG.with(|log| log.borrow_mut().push(format!("get_element_by_id:{id}")));
            match id {
                "zenBoostWindow" => win,
                "zen-boost-editor-root" => editor_root,
                "zen-boost-code-editor-root" => code_root,
                _ => 0,
            }
        },
        |handle, attr| {
            BE_CODEBTN_LOG.with(|log| {
                log.borrow_mut()
                    .push(format!("get_attribute:{handle}:{attr}"));
            });
            editor_attribute.clone()
        },
        |handle, attr, value| {
            BE_CODEBTN_LOG.with(|log| {
                log.borrow_mut()
                    .push(format!("set_attribute:{handle}:{attr}:{value}"));
            });
        },
        |boxed| {
            BE_CODEBTN_LOG.with(|log| {
                log.borrow_mut().push("request_animation_frame".to_string());
            });
            boxed();
        },
        |width, height| {
            BE_CODEBTN_LOG.with(|log| {
                log.borrow_mut().push(format!("resize_to:{width}:{height}"));
            });
        },
        |x, y| {
            BE_CODEBTN_LOG.with(|log| {
                log.borrow_mut().push(format!("move_to:{x}:{y}"));
            });
        },
        |handle, display| {
            BE_CODEBTN_LOG.with(|log| {
                log.borrow_mut()
                    .push(format!("set_style_display:{handle}:{display}"));
            });
        },
    );
    let observed = BE_CODEBTN_LOG.with(|log| log.borrow().clone());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0469 onCodeBackButtonPressed wiring — the MIRROR: the
/// display legs ride SYNCHRONOUSLY before the deferred leg; the
/// promiseDocumentFlushed box executes SYNCHRONOUSLY; the
/// disableAllPickers TAIL; the thread-scoped log cell (the same
/// boxed-seam form).
pub(in crate::host::equivalence) fn wire_boosts_editor_on_code_back_button_pressed(
    spec: &TraceSpec,
) -> Verdict {
    let code_editor_width: f64 = serde_json::from_value(spec.call["code_editor_width"].clone())
        .expect("the back-button trace carries the code width");
    let boost_editor_width: f64 = serde_json::from_value(spec.call["boost_editor_width"].clone())
        .expect("the back-button trace carries the boost width");
    let opener_screen_x: f64 = serde_json::from_value(spec.call["opener_screen_x"].clone())
        .expect("the back-button trace carries the opener screen X");
    let opener_outer_width: f64 = serde_json::from_value(spec.call["opener_outer_width"].clone())
        .expect("the back-button trace carries the opener outer width");
    let editor_screen_x: f64 = serde_json::from_value(spec.call["editor_screen_x"].clone())
        .expect("the back-button trace carries the editor screen X");
    let editor_screen_y: f64 = serde_json::from_value(spec.call["editor_screen_y"].clone())
        .expect("the back-button trace carries the editor screen Y");
    let editor_outer_height: f64 = serde_json::from_value(spec.call["editor_outer_height"].clone())
        .expect("the back-button trace carries the editor outer height");
    let editor_attribute: Option<String> =
        serde_json::from_value(spec.call["editor_attribute"].clone())
            .expect("the back-button trace carries the editor attribute");
    let elements: std::collections::BTreeMap<String, u64> =
        serde_json::from_value(spec.call["elements"].clone())
            .expect("the back-button trace carries the element map");
    let win = *elements
        .get("zenBoostWindow")
        .expect("the element map covers the window");
    let editor_root = *elements
        .get("zen-boost-editor-root")
        .expect("the element map covers the editor root");
    let code_root = *elements
        .get("zen-boost-code-editor-root")
        .expect("the element map covers the code root");
    BE_CODEBACK_LOG.with(|log| log.borrow_mut().clear());
    on_code_back_button_pressed(
        code_editor_width,
        boost_editor_width,
        opener_screen_x,
        opener_outer_width,
        editor_screen_x,
        editor_screen_y,
        editor_outer_height,
        move |id| {
            BE_CODEBACK_LOG.with(|log| log.borrow_mut().push(format!("get_element_by_id:{id}")));
            match id {
                "zenBoostWindow" => win,
                "zen-boost-editor-root" => editor_root,
                "zen-boost-code-editor-root" => code_root,
                _ => 0,
            }
        },
        |handle, attr| {
            BE_CODEBACK_LOG.with(|log| {
                log.borrow_mut()
                    .push(format!("get_attribute:{handle}:{attr}"));
            });
            editor_attribute.clone()
        },
        |handle, attr, value| {
            BE_CODEBACK_LOG.with(|log| {
                log.borrow_mut()
                    .push(format!("set_attribute:{handle}:{attr}:{value}"));
            });
        },
        |handle, display| {
            BE_CODEBACK_LOG.with(|log| {
                log.borrow_mut()
                    .push(format!("set_style_display:{handle}:{display}"));
            });
        },
        |boxed| {
            BE_CODEBACK_LOG.with(|log| {
                log.borrow_mut()
                    .push("promise_document_flushed".to_string());
            });
            boxed();
        },
        |width, height| {
            BE_CODEBACK_LOG.with(|log| {
                log.borrow_mut().push(format!("resize_to:{width}:{height}"));
            });
        },
        |x, y| {
            BE_CODEBACK_LOG.with(|log| {
                log.borrow_mut().push(format!("move_to:{x}:{y}"));
            });
        },
        || {
            BE_CODEBACK_LOG.with(|log| {
                log.borrow_mut().push("disable_all_pickers".to_string());
            });
        },
    );
    let observed = BE_CODEBACK_LOG.with(|log| log.borrow().clone());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0505 onFontButtonClick wiring — the ?? empty-string
/// coercion rides the port side (the leg witnesses the delegate).
pub(in crate::host::equivalence) fn wire_boosts_editor_on_font_button_click(
    spec: &TraceSpec,
) -> Verdict {
    let font_data: Option<String> = serde_json::from_value(spec.call["font_data"].clone())
        .expect("the font-click trace carries the font-data fact");
    let legs = RefCell::new(Vec::<String>::new());
    on_font_button_click(
        &FontClickEvent,
        |_event| {
            legs.borrow_mut().push("get_font_data".to_string());
            font_data.clone()
        },
        |font| {
            legs.borrow_mut().push(format!("on_font_change:{font}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0506 onFontDropdownSelect wiring — the PURE delegation
/// (the select extraction host-side).
pub(in crate::host::equivalence) fn wire_boosts_editor_on_font_dropdown_select(
    spec: &TraceSpec,
) -> Verdict {
    let select_value: String = serde_json::from_value(spec.call["select_value"].clone())
        .expect("the font-dropdown trace carries the select value");
    let legs = RefCell::new(Vec::<String>::new());
    on_font_dropdown_select(&select_value, |font| {
        legs.borrow_mut().push(format!("on_font_change:{font}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0507 onFontChange wiring — the clear-branch vs the
/// set-branch (the result pair carries the next family + the
/// UNCONDITIONAL write signal).
pub(in crate::host::equivalence) fn wire_boosts_editor_on_font_change(spec: &TraceSpec) -> Verdict {
    let font_family: String = serde_json::from_value(spec.call["font_family"].clone())
        .expect("the font-change trace carries the family");
    let font: String = serde_json::from_value(spec.call["font"].clone())
        .expect("the font-change trace carries the font");
    let legs = RefCell::new(Vec::<String>::new());
    let (next, made) = on_font_change(
        &font_family,
        &font,
        || {
            legs.borrow_mut()
                .push("update_font_button_visuals".to_string())
        },
        || legs.borrow_mut().push("update_current_boost".to_string()),
    );
    let observed = legs.borrow().clone();
    let actual = serde_json::to_value((next, made)).expect("the pair serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0508 updateFontButtonVisuals wiring — the TWO-DOMAIN
/// refresh; the font-data map answers the per-child read (the
/// ABSENT key rides None — the loose-== trap); the option-values
/// map answers the per-option read (the FIRST match breaks — a
/// later equal-value option is NEVER read).
pub(in crate::host::equivalence) fn wire_boosts_editor_update_font_button_visuals(
    spec: &TraceSpec,
) -> Verdict {
    let font_family: String = serde_json::from_value(spec.call["font_family"].clone())
        .expect("the font-visuals trace carries the family");
    let button_handles: Vec<u64> = serde_json::from_value(spec.call["button_handles"].clone())
        .expect("the font-visuals trace carries the button handles");
    let font_data: std::collections::BTreeMap<String, Option<String>> =
        serde_json::from_value(spec.call["font_data"].clone())
            .expect("the font-visuals trace carries the font-data map");
    let option_handles: Vec<u64> = serde_json::from_value(spec.call["option_handles"].clone())
        .expect("the font-visuals trace carries the option handles");
    let option_values: std::collections::BTreeMap<String, String> =
        serde_json::from_value(spec.call["option_values"].clone())
            .expect("the font-visuals trace carries the option-values map");
    let elements: std::collections::BTreeMap<String, u64> =
        serde_json::from_value(spec.call["elements"].clone())
            .expect("the font-visuals trace carries the element map");
    let grid = *elements
        .get("zen-boost-font-grid")
        .expect("the element map covers the font grid");
    let select = *elements
        .get("zen-boost-font-select")
        .expect("the element map covers the font select");
    let legs = RefCell::new(Vec::<String>::new());
    update_font_button_visuals(
        &font_family,
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            match id {
                "zen-boost-font-grid" => grid,
                "zen-boost-font-select" => select,
                _ => 0,
            }
        },
        |handle| {
            legs.borrow_mut().push(format!("get_children:{handle}"));
            button_handles.clone()
        },
        |handle, attr| {
            legs.borrow_mut()
                .push(format!("get_attribute:{handle}:{attr}"));
            font_data.get(&handle.to_string()).cloned().flatten()
        },
        |handle, class| {
            legs.borrow_mut()
                .push(format!("add_class:{handle}:{class}"));
        },
        |handle, class| {
            legs.borrow_mut()
                .push(format!("remove_class:{handle}:{class}"));
        },
        |handle| {
            legs.borrow_mut().push(format!("get_options:{handle}"));
            option_handles.clone()
        },
        |handle| {
            legs.borrow_mut().push(format!("get_option_value:{handle}"));
            option_values
                .get(&handle.to_string())
                .cloned()
                .expect("the option-values map covers the option")
        },
        |handle, value| {
            legs.borrow_mut()
                .push(format!("set_select_value:{handle}:{value}"));
        },
        |handle, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{handle}:{attr}:{value}"));
        },
        |handle, attr| {
            legs.borrow_mut()
                .push(format!("remove_attribute:{handle}:{attr}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0516 windowImportAnimation wiring — the falsy-wrapper
/// guard; the rAF body executes SYNCHRONOUSLY; the EAGER
/// reduce_motion rides the call fact (the B268 read-timing
/// divergence — RECORDED); the animate digest legs (the variant,
/// the keyframe fields, the options — the Rust Display form;
/// the ABSENT delay key rides «none»); the then-box fires
/// SYNCHRONOUSLY (the promise NOT modeled — the B205/B257
/// precedent); the 'static seams ride the thread-scoped log cell.
pub(in crate::host::equivalence) fn wire_boosts_editor_window_import_animation(
    spec: &TraceSpec,
) -> Verdict {
    let wrapper_handle: u64 = serde_json::from_value(spec.call["wrapper_handle"].clone())
        .expect("the import-animation trace carries the wrapper handle");
    let element_handles: Vec<u64> = serde_json::from_value(spec.call["element_handles"].clone())
        .expect("the import-animation trace carries the element handles");
    let anim_handles: Vec<u64> = serde_json::from_value(spec.call["anim_handles"].clone())
        .expect("the import-animation trace carries the anim handles");
    let reduce_motion: bool = serde_json::from_value(spec.call["reduce_motion"].clone())
        .expect("the import-animation trace carries the reduce-motion fact");
    BE_ANIM_LOG.with(|log| log.borrow_mut().clear());
    let create_index = RefCell::new(0usize);
    let anim_index = RefCell::new(0usize);
    window_import_animation(
        move || {
            BE_ANIM_LOG.with(|log| log.borrow_mut().push("query_window_wrapper".to_string()));
            wrapper_handle
        },
        |tag| {
            BE_ANIM_LOG.with(|log| log.borrow_mut().push(format!("create_element:{tag}")));
            let idx = *create_index.borrow();
            let handle = *element_handles
                .get(idx)
                .expect("the element-handles list covers every create_element call");
            create_index.replace(idx + 1);
            handle
        },
        |handle, id| {
            BE_ANIM_LOG.with(|log| {
                log.borrow_mut()
                    .push(format!("set_element_id:{handle}:{id}"));
            });
        },
        reduce_motion,
        |handle| {
            BE_ANIM_LOG.with(|log| {
                log.borrow_mut().push(format!("remove_element:{handle}"));
            });
        },
        |parent, child| {
            BE_ANIM_LOG.with(|log| {
                log.borrow_mut()
                    .push(format!("append_child:{parent}:{child}"));
            });
        },
        move |handle, keyframes, options| {
            let digest = match &keyframes {
                ImportAnimKeyframes::Glint { top, opacity } => {
                    format!("glint:{}:{}:{}:{}", top.0, top.1, opacity.0, opacity.1)
                }
                ImportAnimKeyframes::Border { background_top } => {
                    format!("border:{}:{}", background_top.0, background_top.1)
                }
                ImportAnimKeyframes::Shadow { opacity } => {
                    format!("shadow:{}:{}:{}", opacity.0, opacity.1, opacity.2)
                }
            };
            let delay = match options.delay {
                Some(value) => value.to_string(),
                None => "none".to_string(),
            };
            BE_ANIM_LOG.with(|log| {
                log.borrow_mut().push(format!(
                    "animate:{handle}:{digest}:{}:{}:{}:{}",
                    options.duration, delay, options.fill, options.easing
                ));
            });
            let idx = *anim_index.borrow();
            anim_index.replace(idx + 1);
            *anim_handles
                .get(idx)
                .expect("the anim-handles list covers every animate call")
        },
        |boxed| {
            BE_ANIM_LOG.with(|log| {
                log.borrow_mut().push("request_animation_frame".to_string());
            });
            boxed();
        },
        |handles, boxed| {
            let joined = handles
                .iter()
                .map(|handle| handle.to_string())
                .collect::<Vec<_>>()
                .join(":");
            BE_ANIM_LOG.with(|log| {
                log.borrow_mut()
                    .push(format!("on_animations_finished:{joined}"));
            });
            boxed();
        },
    );
    let observed = BE_ANIM_LOG.with(|log| log.borrow().clone());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
