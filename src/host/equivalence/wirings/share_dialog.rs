// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SHARE-DIALOG family wirings — slice 1 (the SIGNATURE DOMAIN —
//! ELEVEN wire-ports: the Q0442 distance + the Q0441 buildSmoothPath +
//! the Q0443 mouseToSignatureCoords math trio; the Q0436
//! signatureMouseDown + the Q0437 signatureMouseUp + the Q0438
//! signatureMouseMove mouse trio; the Q0440 getSignatureLength +
//! the Q0435 serializeSignature pair; the Q0439 resetSignature; the
//! Q0434 initSignature; and the Q0419 drawSignature — the
//! ReceiveDialog port riding the share_dialog import-path affinity).
//! The Rust ports live in share_dialog.rs (the canonical paths
//! zen::boosts::share_dialog::* — the B245/B290 collision chain: the
//! init/observe names are NOT flat re-exported; this slice wires no
//! colliding name).
//!
//! The leg conventions (the b102-b109 house style — colon-joined,
//! flattened): the composed ports (the mouse trio's coords seam, the
//! reset_signature length seam) carry NO internal legs from the
//! composed seams (the in-family composition precedent); the
//! create_element_ns seam handles ride 7, 8, ... (the wire
//! convention); the rAF/setTimeout deferred bodies RUN (the wire
//! executes the closure — the host model); the listener callback
//! bodies NEVER run (the harness dispatches no events — the
//! registration legs only).
//!
//! The f64 discipline: the call facts decode through the MARKER
//! convention («nan» / «inf» / «-inf» ride as STRING facts — the
//! boosts_manager f64_from_call sibling); the leg position rides the
//! RUST Display form (render_f64_leg — the «-0» class for the reset
//! offset NEGATION is RECORDED, NOT fixed: the JS String(-0) = «0»);
//! the result position rides json_f64 (the integral-float INTEGER
//! lexical form). The NON-FINITE result class stays UNTRACEABLE (the
//! trace format carries no NaN/Infinity — the json_f64 precedent;
//! the classes ride the probe self-checks + the docs).
//!
//! The parse_part seam: the Q0443 port takes the parse function as a
//! HOST-SIDE seam (the spaces.rs «the parseFloat is host-side»
//! precedent) — the wire's closure mirrors the ECMAScript
//! leading-numeric-prefix parse (js_parse_float below); the parse
//! legs witness WHICH viewBox parts the port parses (the
//! destructuring-skip quirk: parts 0/1 never ride a parse leg; a
//! MISSING part rides NO leg — the unwrap_or(NAN) path).
//!
//! The 'static seam closures (the Q0434/Q0439 ports wrap the deferred
//! bodies into «Box<dyn FnOnce() + 'static>») ride the OWNED leg
//! recorder (the Rc<RefCell<Vec<String>>> clone — the non-'static
//! &legs borrow cannot cross the 'static bound).
//!
//! The slice 2 (the FAMILY REMAINDER — EIGHTEEN wire-ports): the
//! pan pair (the Q0430/Q0431 add_event_listener) + the kill observer
//! (the Q0418/Q0424 observe) + the screenshot redraw (the Q0427
//! draw_screenshot) + the receive pair (the Q0421
//! on_boost_info_button_pressed + the Q0420 on_get_pressed) + the
//! pane-button pair (the Q0444/Q0445) + the toggle (the Q0432
//! set_screenshot_hidden) + the pane-style pair (the Q0446
//! update_pane_button_style + the Q0447 describe) + the accessor
//! (the Q0422 boost_data) + the receive init hub (the Q0417 init —
//! aliased receive_init in this file) + the lifecycle sextet (the
//! Q0429 scale + the Q0423 init — aliased lifecycle_init + the
//! Q0425 init_icon + the Q0426 init_captured_site + the Q0428
//! init_screenshot_framing + the Q0433 on_share_pressed — the
//! share_dialog_lifecycle.rs ports). The deferred bodies (the
//! rAF + the setTimeout chains) RUN (the host model — the
//! slice-1 precedent); EVERY seam call rides a leg (the
//! boolean-gate seams TOO — the witness surface covers the full
//! seam set); the composed describe seam carries NO internal legs
//! (the in-family composition precedent).

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::boosts::share_dialog::{
    add_event_listener, boost_data, build_smooth_path, describe, distance, draw_screenshot,
    draw_signature, get_signature_length, init as receive_init, init_signature,
    mouse_to_signature_coords, observe, on_boost_info_button_pressed, on_get_pressed,
    on_left_pane_button_click, on_right_pane_button_click, reset_signature, serialize_signature,
    set_screenshot_hidden, signature_mouse_down, signature_mouse_move, signature_mouse_up,
    update_pane_button_style, DragDispatchDisposition, DragPointerEvent, PanState,
    SerializedSignature, ShareBoostData, ShareBoostEntry, ShareDialogBoost, SignaturePath,
    SignaturePoint, SignatureState,
};
use crate::zen::boosts::share_dialog_lifecycle::{
    init as lifecycle_init, init_captured_site, init_icon, init_screenshot_framing,
    on_share_pressed, scale, FramingDisposition, FramingEvent, ShareRequest,
};
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

// --- the local helpers (the boosts_manager siblings — the private
// helpers ride per-file; the duplication is the file-self-contained
// convention) ---

/// The f64 call-fact decoder — the trace carries the number OR the
/// MARKER string («nan» / «inf» / «-inf»; JSON cannot carry the
/// non-finite values; the -0 class cannot ride a JSON call fact
/// (JSON.stringify(-0) = «0») — documented, NOT traced).
fn f64_from_call(v: Value) -> f64 {
    if let Value::String(s) = &v {
        match s.as_str() {
            "nan" => return f64::NAN,
            "inf" => return f64::INFINITY,
            "-inf" => return f64::NEG_INFINITY,
            _ => {}
        }
    }
    serde_json::from_value(v).expect("the trace carries the f64 (number or marker string)")
}

/// The f64 leg rendering — the Rust Display form (integral floats
/// take the INTEGER lexical form; the «-0» class KEEPS the sign —
/// the JS String(-0) = «0» divergence RECORDED, NOT fixed).
fn render_f64_leg(v: f64) -> String {
    format!("{v}")
}

/// The parseFloat mirror — the ECMAScript leading-numeric-prefix
/// form (the whitespace skip, the optional sign, the decimal body
/// with the optional VALID exponent tail; the empty/invalid prefix
/// rides NaN; the invalid exponent DROPS — the prefix ends before
/// «e»). Clean-room restatement of the LANGUAGE semantics — the
/// parse_part seam host-side contract (the spaces.rs precedent).
fn js_parse_float(s: &str) -> f64 {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\r' | b'\n' | 0x0C | 0x0B) {
        i += 1;
    }
    let start = i;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    let mut digits = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
        digits += 1;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
            digits += 1;
        }
    }
    if digits == 0 {
        return f64::NAN;
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        let mut exp_digits = 0;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
            exp_digits += 1;
        }
        if exp_digits > 0 {
            i = j;
        }
    }
    s[start..i]
        .parse()
        .expect("the validated numeric prefix parses")
}

/// The [x, y] pair reader (the marker-capable members).
fn point_pair(v: &Value) -> (f64, f64) {
    let arr = v.as_array().expect("the trace carries the [x, y] pair");
    let x = arr.first().expect("the pair carries the x member");
    let y = arr.get(1).expect("the pair carries the y member");
    (f64_from_call(x.clone()), f64_from_call(y.clone()))
}

/// The pair-array reader (the points facts).
fn read_pairs(v: &Value) -> Vec<(f64, f64)> {
    v.as_array()
        .expect("the trace carries the [x, y] pair array")
        .iter()
        .map(point_pair)
        .collect()
}

/// The f64-array reader (the lengths facts — marker-capable).
fn read_f64_array(v: &Value) -> Vec<f64> {
    v.as_array()
        .expect("the trace carries the f64 array fact")
        .iter()
        .map(|x| f64_from_call(x.clone()))
        .collect()
}

/// The null-or-handle reader (the current_signature_path fact —
/// null rides None — the B145 convention).
fn option_u64(v: &Value) -> Option<u64> {
    if v.is_null() {
        None
    } else {
        Some(serde_json::from_value(v.clone()).expect("the trace carries the u64 handle or null"))
    }
}

// --- the math trio (Q0442 distance + Q0441 buildSmoothPath +
// Q0443 mouseToSignatureCoords) ---

/// The Q0442 distance wiring — the Euclidean norm (the IEEE hypot —
/// the host-divergence class recorded, NOT traced). Pure (no legs).
pub(in crate::host::equivalence) fn wire_share_dialog_distance(spec: &TraceSpec) -> Verdict {
    let a = point_pair(&spec.call["a"]);
    let b = point_pair(&spec.call["b"]);
    let result = distance(a, b);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(result)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0441 buildSmoothPath wiring — the M head + the
/// Q-midpoint loop + the L tail; the SINGLE-point input carries NO
/// L tail (the port's rest.last() guard — the JS
/// «points.length < 2» guard AGREES); the EMPTY input rides the
/// ERROR CHANNEL (None → result null — the JS dereference THROWS).
pub(in crate::host::equivalence) fn wire_share_dialog_build_smooth_path(
    spec: &TraceSpec,
) -> Verdict {
    let points = read_pairs(&spec.call["points"]);
    let result = build_smooth_path(&points);
    let rendered = match result {
        Some(s) => Value::String(s),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0443 mouseToSignatureCoords wiring — the viewBox
/// DESTRUCTURING QUIRK (parts 0/1 SKIP — the parse legs witness
/// WHICH parts the port parses); the MISSING part rides NO leg (the
/// unwrap_or(NAN) path); the parse_part seam mirrors the
/// leading-numeric-prefix parse. The non-finite RESULT class stays
/// UNTRACEABLE (the probe self-checks witness it).
pub(in crate::host::equivalence) fn wire_share_dialog_mouse_to_signature_coords(
    spec: &TraceSpec,
) -> Verdict {
    let view_box: String = serde_json::from_value(spec.call["view_box"].clone())
        .expect("the mouse_to_signature_coords trace carries the view_box fact");
    let client_x = f64_from_call(spec.call["client_x"].clone());
    let client_y = f64_from_call(spec.call["client_y"].clone());
    let rect_left = f64_from_call(spec.call["rect_left"].clone());
    let rect_top = f64_from_call(spec.call["rect_top"].clone());
    let rect_width = f64_from_call(spec.call["rect_width"].clone());
    let rect_height = f64_from_call(spec.call["rect_height"].clone());
    let legs = RefCell::new(Vec::<String>::new());
    let result = mouse_to_signature_coords(
        client_x,
        client_y,
        rect_left,
        rect_top,
        rect_width,
        rect_height,
        &view_box,
        |part: &str| {
            legs.borrow_mut().push(format!("parse:{part}"));
            js_parse_float(part)
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            Value::Array(vec![json_f64(result.0), json_f64(result.1)]),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the mouse trio (Q0436 signatureMouseDown + Q0437
// signatureMouseUp + Q0438 signatureMouseMove) ---

/// The Q0436 signatureMouseDown wiring — the guard FIRST (SILENT);
/// the coords seam COMPOSES the real Q0443 port (NO parse legs —
/// the in-family composition); the SIX-leg path block in source
/// order; the path handle rides 7 (the create seam convention); the
/// NaN-coords class rides the MARKER facts (the zero rect width —
/// the result legs carry the RUST Display «NaN»).
pub(in crate::host::equivalence) fn wire_share_dialog_signature_mouse_down(
    spec: &TraceSpec,
) -> Verdict {
    let is_removing_signature: bool =
        serde_json::from_value(spec.call["is_removing_signature"].clone())
            .expect("the signature_mouse_down trace carries the removing flag");
    let svg: u64 = serde_json::from_value(spec.call["svg"].clone())
        .expect("the signature_mouse_down trace carries the svg handle");
    let view_box: String = serde_json::from_value(spec.call["view_box"].clone())
        .expect("the signature_mouse_down trace carries the view_box fact");
    let client_x = f64_from_call(spec.call["client_x"].clone());
    let client_y = f64_from_call(spec.call["client_y"].clone());
    let rect_left = f64_from_call(spec.call["rect_left"].clone());
    let rect_top = f64_from_call(spec.call["rect_top"].clone());
    let rect_width = f64_from_call(spec.call["rect_width"].clone());
    let rect_height = f64_from_call(spec.call["rect_height"].clone());
    let legs = RefCell::new(Vec::<String>::new());
    let handle = Cell::new(7u64);
    signature_mouse_down(
        is_removing_signature,
        svg,
        move || {
            mouse_to_signature_coords(
                client_x,
                client_y,
                rect_left,
                rect_top,
                rect_width,
                rect_height,
                &view_box,
                |part: &str| js_parse_float(part),
            )
        },
        |pts: &[(f64, f64)]| {
            let (x, y) = pts
                .first()
                .expect("the set_points seam carries the single coords entry");
            legs.borrow_mut().push(format!(
                "set_points:{}:{}",
                render_f64_leg(*x),
                render_f64_leg(*y)
            ));
        },
        |ns: &str, tag: &str| -> u64 {
            legs.borrow_mut()
                .push(format!("create_element_ns:{ns}:{tag}"));
            let h = handle.get();
            handle.set(h + 1);
            h
        },
        |h: u64, attr: &str, value: &str| {
            legs.borrow_mut()
                .push(format!("set_attribute:{h}:{attr}:{value}"));
        },
        |parent: u64, child: u64| {
            legs.borrow_mut()
                .push(format!("append_child:{parent}:{child}"));
        },
        |h: u64| {
            legs.borrow_mut()
                .push(format!("set_current_signature_path:{h}"));
        },
        |v: bool| {
            legs.borrow_mut().push(format!("set_has_signature:{v}"));
        },
        || {
            legs.borrow_mut()
                .push("update_pane_button_style".to_string());
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0437 signatureMouseUp wiring — the UNCONDITIONAL state
/// reset; the wire renders the POST-state legs (the B251
/// written-state convention — the pre-state facts build the carrier
/// state, the port resets it, the legs render what the port WROTE).
/// NOTE: the Rust doc-comment Q-tag at the port says «Q0436» — the
/// QUEUE canon (Q0437) rules; the doc typo RECORDED, NOT fixed.
pub(in crate::host::equivalence) fn wire_share_dialog_signature_mouse_up(
    spec: &TraceSpec,
) -> Verdict {
    let current_signature_path = option_u64(&spec.call["current_signature_path"]);
    let points_count: usize = serde_json::from_value(spec.call["points_count"].clone())
        .expect("the signature_mouse_up trace carries the points count");
    let mut state = SignatureState {
        current_signature_path: current_signature_path.map(|_| SignaturePath),
        points: vec![SignaturePoint; points_count],
    };
    signature_mouse_up(&mut state);
    let observed = vec![
        format!(
            "current_signature_path:{}",
            if state.current_signature_path.is_none() {
                "null"
            } else {
                "path"
            }
        ),
        format!("points:{}", state.points.len()),
    ];
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0438 signatureMouseMove wiring — the disjunctive guard
/// (null path OR removing — SILENT); the INNER guard: no last OR
/// distance > 2 STRICT (the == 2 threshold boundary → NO push —
/// traced); the distance + buildSmoothPath ride the DONE ports
/// DIRECT (same-module composition — NO legs from them); the coords
/// seam COMPOSES the real Q0443 (NO parse legs).
pub(in crate::host::equivalence) fn wire_share_dialog_signature_mouse_move(
    spec: &TraceSpec,
) -> Verdict {
    let current_signature_path = option_u64(&spec.call["current_signature_path"]);
    let is_removing_signature: bool =
        serde_json::from_value(spec.call["is_removing_signature"].clone())
            .expect("the signature_mouse_move trace carries the removing flag");
    let points = read_pairs(&spec.call["points"]);
    let view_box: String = serde_json::from_value(spec.call["view_box"].clone())
        .expect("the signature_mouse_move trace carries the view_box fact");
    let client_x = f64_from_call(spec.call["client_x"].clone());
    let client_y = f64_from_call(spec.call["client_y"].clone());
    let rect_left = f64_from_call(spec.call["rect_left"].clone());
    let rect_top = f64_from_call(spec.call["rect_top"].clone());
    let rect_width = f64_from_call(spec.call["rect_width"].clone());
    let rect_height = f64_from_call(spec.call["rect_height"].clone());
    let legs = RefCell::new(Vec::<String>::new());
    let mut points = points;
    signature_mouse_move(
        current_signature_path,
        is_removing_signature,
        &mut points,
        move || {
            mouse_to_signature_coords(
                client_x,
                client_y,
                rect_left,
                rect_top,
                rect_width,
                rect_height,
                &view_box,
                |part: &str| js_parse_float(part),
            )
        },
        |h: u64, attr: &str, value: &str| {
            legs.borrow_mut()
                .push(format!("set_attribute:{h}:{attr}:{value}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the length/serialize pair (Q0440 getSignatureLength +
// Q0435 serializeSignature) ---

/// The Q0440 getSignatureLength wiring — the fold SEED 0 (the
/// negatives clamped by the js_max seed); the NaN-poisoning max
/// (the NaN length class stays UNTRACEABLE); the js_round tail
/// (ties round UP — the 2.5 → 3 and 1.5 → 2 forms traced); the
/// get_total_length legs witness the NodeList order.
pub(in crate::host::equivalence) fn wire_share_dialog_get_signature_length(
    spec: &TraceSpec,
) -> Verdict {
    let path_count: usize = serde_json::from_value(spec.call["path_count"].clone())
        .expect("the get_signature_length trace carries the path count");
    let lengths = read_f64_array(&spec.call["lengths"]);
    let legs = RefCell::new(Vec::<String>::new());
    let lengths = RefCell::new(lengths);
    let result = get_signature_length(path_count, |i: usize| {
        legs.borrow_mut().push(format!("get_total_length:{i}"));
        *lengths
            .borrow()
            .get(i)
            .expect("the get_total_length seam answers within the lengths table")
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0435 serializeSignature wiring — the TWO guards (hasSignature
/// FIRST — SILENT; the empty paths SECOND — after the filter(Boolean)
/// drop of null AND the empty string — both traced); the viewBox read
/// AFTER the second guard; the null viewBox shape RIDES (getAttribute
/// returns null — NEVER fabricated — traced).
pub(in crate::host::equivalence) fn wire_share_dialog_serialize_signature(
    spec: &TraceSpec,
) -> Verdict {
    let has_signature: bool = serde_json::from_value(spec.call["has_signature"].clone())
        .expect("the serialize_signature trace carries the has-signature flag");
    let svg: u64 = serde_json::from_value(spec.call["svg"].clone())
        .expect("the serialize_signature trace carries the svg handle");
    let d_attributes: Vec<Option<String>> = spec.call["d_attributes"]
        .as_array()
        .expect("the serialize_signature trace carries the d-attributes array")
        .iter()
        .map(|v| {
            serde_json::from_value(v.clone())
                .expect("the d-attributes entries ride the string-or-null shape")
        })
        .collect();
    let view_box: Option<String> = serde_json::from_value(spec.call["view_box"].clone())
        .expect("the serialize_signature trace carries the view_box fact or null");
    let legs = RefCell::new(Vec::<String>::new());
    let result = serialize_signature(
        has_signature,
        svg,
        |h: u64| {
            legs.borrow_mut().push(format!("get_path_attributes:{h}"));
            d_attributes.clone()
        },
        |h: u64| {
            legs.borrow_mut().push(format!("get_view_box:{h}"));
            view_box.clone()
        },
    );
    let observed = legs.borrow().clone();
    let rendered = match result {
        Some(sig) => json!({ "view_box": sig.view_box, "paths": sig.paths }),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the reset (Q0439 resetSignature) ---

/// The Q0439 resetSignature wiring — the GUARD (SILENT); the length
/// leg COMPOSES the real Q0440 (NO internal legs — the fold rides
/// the traced lengths table); the TWO CSS literals VERBATIM; the
/// offset NEGATION rides the RUST to_string model («-0» for the
/// zero length — the JS String(-0) = «0» divergence RECORDED, NOT
/// fixed — traced); the removing-flag write BEFORE the setTimeout;
/// the deferred callback SEVEN legs RUN (the wire executes the
/// closure — the host model). The 'static closures ride the OWNED
/// leg recorder (the Rc clone — the port wraps the deferred body).
pub(in crate::host::equivalence) fn wire_share_dialog_reset_signature(spec: &TraceSpec) -> Verdict {
    let is_removing_signature: bool =
        serde_json::from_value(spec.call["is_removing_signature"].clone())
            .expect("the reset_signature trace carries the removing flag");
    let svg: u64 = serde_json::from_value(spec.call["svg"].clone())
        .expect("the reset_signature trace carries the svg handle");
    let lengths = read_f64_array(&spec.call["lengths"]);
    let legs_rc: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    reset_signature(
        is_removing_signature,
        svg,
        move || {
            get_signature_length(lengths.len(), |i: usize| {
                *lengths
                    .get(i)
                    .expect("the composed fold indexes within the lengths table")
            })
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, prop: &str, value: String| {
                legs.borrow_mut()
                    .push(format!("set_style_property:{h}:{prop}:{value}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, cls: &str| {
                legs.borrow_mut().push(format!("class_list_add:{h}:{cls}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |v: bool| {
                legs.borrow_mut()
                    .push(format!("set_is_removing_signature:{v}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |cb: Box<dyn FnOnce()>, delay: f64| {
                legs.borrow_mut()
                    .push(format!("set_timeout:{}", render_f64_leg(delay)));
                cb();
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64| {
                legs.borrow_mut().push(format!("replace_children:{h}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move || {
                legs.borrow_mut().push("set_points_empty".to_string());
            }
        },
        {
            let legs = legs_rc.clone();
            move || {
                legs.borrow_mut()
                    .push("set_current_signature_path_null".to_string());
            }
        },
        {
            let legs = legs_rc.clone();
            move || {
                legs.borrow_mut()
                    .push("set_has_signature_false".to_string());
            }
        },
        {
            let legs = legs_rc.clone();
            move || {
                legs.borrow_mut()
                    .push("set_is_removing_signature_reset".to_string());
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, cls: &str| {
                legs.borrow_mut()
                    .push(format!("class_list_remove:{h}:{cls}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move || {
                legs.borrow_mut()
                    .push("update_pane_button_style".to_string());
            }
        },
    );
    let observed = legs_rc.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the init (Q0434 initSignature) ---

/// The Q0434 initSignature wiring — the THREE registrations (mouseup
/// rides DOC; mousedown/mousemove ride SVG); the listener callback
/// bodies NEVER run (the harness dispatches no events — the
/// registration legs only); the rAF schedule leg PRECEDES the
/// callback body (the wire RUNS the closure — the host model); the
/// viewBox template «0 0 w h» VERBATIM (the port-side format!). The
/// 'static closures ride the OWNED leg recorder (the Rc clone — the
/// port wraps the rAF body).
pub(in crate::host::equivalence) fn wire_share_dialog_init_signature(spec: &TraceSpec) -> Verdict {
    let svg: u64 = serde_json::from_value(spec.call["svg"].clone())
        .expect("the init_signature trace carries the svg handle");
    let doc: u64 = serde_json::from_value(spec.call["doc"].clone())
        .expect("the init_signature trace carries the doc handle");
    let rect_width = f64_from_call(spec.call["rect_width"].clone());
    let rect_height = f64_from_call(spec.call["rect_height"].clone());
    let legs_rc: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    init_signature(
        svg,
        doc,
        || {},
        |_event: u64| {},
        |_event: u64| {},
        {
            let legs = legs_rc.clone();
            move |doc_handle: u64, event: &str, _cb: Box<dyn FnOnce()>| {
                legs.borrow_mut()
                    .push(format!("add_doc_mouseup_listener:{doc_handle}:{event}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |svg_handle: u64, event: &str, _cb: Box<dyn FnOnce(u64)>| {
                legs.borrow_mut()
                    .push(format!("add_svg_mouse_listener:{svg_handle}:{event}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |cb: Box<dyn FnOnce()>| {
                legs.borrow_mut()
                    .push("request_animation_frame".to_string());
                cb();
            }
        },
        {
            let legs = legs_rc.clone();
            move |_handle: u64| {
                legs.borrow_mut()
                    .push(format!("get_bounding_client_rect:{_handle}"));
                (rect_width, rect_height)
            }
        },
        {
            let legs = legs_rc.clone();
            move |handle: u64, value: &str| {
                legs.borrow_mut()
                    .push(format!("set_viewbox_attribute:{handle}:{value}"));
            }
        },
    );
    let observed = legs_rc.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the redrawer (Q0419 drawSignature — the ReceiveDialog port
// riding the share_dialog import-path affinity) ---

/// The Q0419 drawSignature wiring — the «viewBox» attribute FIRST
/// (the null coercion: the DOM ToString of null → the «null»
/// STRING — traced); the per-path SIX-leg block in source order (the
/// empty-paths class → the viewBox leg ONLY — traced); the path
/// handles ride 7, 8, ... (the create seam convention).
pub(in crate::host::equivalence) fn wire_share_dialog_draw_signature(spec: &TraceSpec) -> Verdict {
    let svg: u64 = serde_json::from_value(spec.call["svg"].clone())
        .expect("the draw_signature trace carries the svg handle");
    let view_box: Option<String> = serde_json::from_value(spec.call["view_box"].clone())
        .expect("the draw_signature trace carries the view_box fact or null");
    let paths: Vec<String> = spec.call["paths"]
        .as_array()
        .expect("the draw_signature trace carries the paths array")
        .iter()
        .map(|v| {
            serde_json::from_value(v.clone()).expect("the paths entries ride the string shape")
        })
        .collect();
    let signature = SerializedSignature { view_box, paths };
    let legs = RefCell::new(Vec::<String>::new());
    let handle = Cell::new(7u64);
    draw_signature(
        &signature,
        svg,
        |ns: &str, tag: &str| -> u64 {
            legs.borrow_mut()
                .push(format!("create_element_ns:{ns}:{tag}"));
            let h = handle.get();
            handle.set(h + 1);
            h
        },
        |h: u64, attr: &str, value: &str| {
            legs.borrow_mut()
                .push(format!("set_attribute:{h}:{attr}:{value}"));
        },
        |parent: u64, child: u64| {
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
// --- the pan pair (Q0430/Q0431 add_event_listener) + the kill
// observer (Q0418/Q0424 observe) ---

/// The Q0430/Q0431 add_event_listener wiring — the drag-pan block:
/// the mousedown primary-button anchor (the button !== 0 guard
/// SILENT — the ignored disposition) + the mousemove pan (the
/// !drag guard SILENT; the delta-times-scale translations + the
/// re-anchor). The RESULT rides the WRITTEN state (the B251
/// convention — the disposition + the post-state view/drag).
pub(in crate::host::equivalence) fn wire_share_dialog_add_event_listener(
    spec: &TraceSpec,
) -> Verdict {
    let view = point_pair(&spec.call["view"]);
    let drag = if spec.call["drag"].is_null() {
        None
    } else {
        Some(point_pair(&spec.call["drag"]))
    };
    let scale = f64_from_call(spec.call["scale"].clone());
    let event_value = &spec.call["event"];
    let event_type: String = serde_json::from_value(event_value["type"].clone())
        .expect("the add_event_listener trace carries the event type");
    let event = if event_type == "mousedown" {
        DragPointerEvent::MouseDown {
            button: serde_json::from_value(event_value["button"].clone())
                .expect("the mousedown event carries the button state"),
            client_x: f64_from_call(event_value["client_x"].clone()),
            client_y: f64_from_call(event_value["client_y"].clone()),
        }
    } else {
        DragPointerEvent::MouseMove {
            client_x: f64_from_call(event_value["client_x"].clone()),
            client_y: f64_from_call(event_value["client_y"].clone()),
        }
    };
    let mut state = PanState {
        view_x: view.0,
        view_y: view.1,
        drag,
    };
    let disposition = add_event_listener(&mut state, event, scale);
    let disposition_text = match disposition {
        DragDispatchDisposition::Proceed => "proceed",
        DragDispatchDisposition::Ignored => "ignored",
    };
    let drag_out = match state.drag {
        Some((x, y)) => json!([json_f64(x), json_f64(y)]),
        None => Value::Null,
    };
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        json!({
            "disposition": disposition_text,
            "view": [json_f64(state.view_x), json_f64(state.view_y)],
            "drag": drag_out,
        }),
    )]))
}

/// The Q0418/Q0424 observe wiring — the STRICT topic equality (the
/// case-differing topic does NOT match); the dead subject parameter
/// (the wire passes 0 — the B226 signature-fidelity carry); the
/// win_close leg rides the match ONLY.
pub(in crate::host::equivalence) fn wire_share_dialog_observe(spec: &TraceSpec) -> Verdict {
    let topic: String = serde_json::from_value(spec.call["topic"].clone())
        .expect("the observe trace carries the topic");
    let legs = RefCell::new(Vec::<String>::new());
    observe(0, &topic, {
        let legs = &legs;
        move || {
            legs.borrow_mut().push("win_close".to_string());
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the screenshot redraw (Q0427 draw_screenshot) ---

/// The Q0427 draw_screenshot wiring — the disjunctive guard
/// (SILENT — the None result, NO legs); the cover-scale math (the
/// port-side NaN-poisoning max/min); the per-axis clamp; the
/// clearRect-before-drawImage ORDER (the leg witness); the WRITTEN
/// translations return (the B251 convention — the None guard path).
pub(in crate::host::equivalence) fn wire_share_dialog_draw_screenshot(spec: &TraceSpec) -> Verdict {
    let canvas_present: bool = serde_json::from_value(spec.call["canvas_present"].clone())
        .expect("the draw_screenshot trace carries the canvas-presence flag");
    let snapshot_present: bool = serde_json::from_value(spec.call["snapshot_present"].clone())
        .expect("the draw_screenshot trace carries the snapshot-presence flag");
    let canvas_width = f64_from_call(spec.call["canvas_width"].clone());
    let canvas_height = f64_from_call(spec.call["canvas_height"].clone());
    let snapshot_width = f64_from_call(spec.call["snapshot_width"].clone());
    let snapshot_height = f64_from_call(spec.call["snapshot_height"].clone());
    let view_x = f64_from_call(spec.call["view_x"].clone());
    let view_y = f64_from_call(spec.call["view_y"].clone());
    let view_zoom = f64_from_call(spec.call["view_zoom"].clone());
    let legs = RefCell::new(Vec::<String>::new());
    let result = draw_screenshot(
        canvas_present,
        snapshot_present,
        canvas_width,
        canvas_height,
        snapshot_width,
        snapshot_height,
        view_x,
        view_y,
        view_zoom,
        {
            let legs = &legs;
            move |x: f64, y: f64, w: f64, h: f64| {
                legs.borrow_mut().push(format!(
                    "clear_rect:{}:{}:{}:{}",
                    render_f64_leg(x),
                    render_f64_leg(y),
                    render_f64_leg(w),
                    render_f64_leg(h)
                ));
            }
        },
        {
            let legs = &legs;
            move |x: f64, y: f64, w: f64, h: f64| {
                legs.borrow_mut().push(format!(
                    "draw_image:{}:{}:{}:{}",
                    render_f64_leg(x),
                    render_f64_leg(y),
                    render_f64_leg(w),
                    render_f64_leg(h)
                ));
            }
        },
    );
    let observed = legs.borrow().clone();
    let rendered = match result {
        Some((x, y)) => json!([json_f64(x), json_f64(y)]),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the receive pair (Q0421 on_boost_info + Q0420 on_get) + the
// pane-button pair (Q0444/Q0445) + the toggle (Q0432) ---

/// The Q0421 on_boost_info_button_pressed wiring — the SINGLE
/// openPopup leg (the literals VERBATIM; the 4/0 offset ORDER — the
/// B253 sibling mirror 0/4); the handles flow.
pub(in crate::host::equivalence) fn wire_share_dialog_on_boost_info_button_pressed(
    spec: &TraceSpec,
) -> Verdict {
    let anchor: u64 = serde_json::from_value(spec.call["anchor"].clone())
        .expect("the on_boost_info trace carries the anchor handle");
    let event_handle: u64 = serde_json::from_value(spec.call["event_handle"].clone())
        .expect("the on_boost_info trace carries the event handle");
    let legs = RefCell::new(Vec::<String>::new());
    on_boost_info_button_pressed(anchor, event_handle, {
        let legs = &legs;
        move |a: u64, placement: &str, x: i32, y: i32, flag1: bool, flag2: bool, event: u64| {
            legs.borrow_mut().push(format!(
                "open_popup:{a}:{placement}:{x}:{y}:{flag1}:{flag2}:{event}"
            ));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0420 on_get_pressed wiring — the falsy-boost guard with the
/// EARLY return (the create leg alone); the conversion BEFORE the
/// assignment (the order witness); the save/active/toast/args legs.
pub(in crate::host::equivalence) fn wire_share_dialog_on_get_pressed(spec: &TraceSpec) -> Verdict {
    let domain: String = serde_json::from_value(spec.call["domain"].clone())
        .expect("the on_get trace carries the domain");
    let boost_name: String = serde_json::from_value(spec.call["boost_name"].clone())
        .expect("the on_get trace carries the boost name");
    let boost_data: u64 = serde_json::from_value(spec.call["boost_data"].clone())
        .expect("the on_get trace carries the boost-data handle");
    let created = option_u64(&spec.call["created"]);
    let converted: u64 = serde_json::from_value(spec.call["converted"].clone())
        .expect("the on_get trace carries the converted handle");
    let legs = RefCell::new(Vec::<String>::new());
    on_get_pressed(
        &domain,
        &boost_name,
        boost_data,
        {
            let legs = &legs;
            move |d: &str| -> Option<u64> {
                legs.borrow_mut().push(format!("create_new_boost:{d}"));
                created
            }
        },
        {
            let legs = &legs;
            move |data: u64, name: &str| -> u64 {
                legs.borrow_mut()
                    .push(format!("boost_data_from_shared:{data}:{name}"));
                converted
            }
        },
        {
            let legs = &legs;
            move |boost: u64, data: u64| {
                legs.borrow_mut()
                    .push(format!("assign_boost_data:{boost}:{data}"));
            }
        },
        {
            let legs = &legs;
            move |boost: u64| {
                legs.borrow_mut()
                    .push(format!("save_boost_to_store:{boost}"));
            }
        },
        {
            let legs = &legs;
            move |d: &str, boost: u64| {
                legs.borrow_mut()
                    .push(format!("make_boost_active_for_domain:{d}:{boost}"));
            }
        },
        {
            let legs = &legs;
            move |id: &str| {
                legs.borrow_mut().push(format!("show_toast:{id}"));
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut().push("set_args_added".to_string());
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0445 on_right_pane_button_click wiring — the pane-flip
/// guard with the EARLY return (the openPopup literals VERBATIM —
/// «after_end» + 0/4); the flipped path: the conditional reset +
/// the unconditional style update.
pub(in crate::host::equivalence) fn wire_share_dialog_on_right_pane_button_click(
    spec: &TraceSpec,
) -> Verdict {
    let is_pane_flipped: bool = serde_json::from_value(spec.call["is_pane_flipped"].clone())
        .expect("the right-pane trace carries the flip flag");
    let has_signature: bool = serde_json::from_value(spec.call["has_signature"].clone())
        .expect("the right-pane trace carries the signature flag");
    let anchor: u64 = serde_json::from_value(spec.call["anchor"].clone())
        .expect("the right-pane trace carries the anchor handle");
    let legs = RefCell::new(Vec::<String>::new());
    on_right_pane_button_click(
        is_pane_flipped,
        has_signature,
        anchor,
        {
            let legs = &legs;
            move |a: u64, placement: &str, x: i32, y: i32| {
                legs.borrow_mut()
                    .push(format!("open_popup:{a}:{placement}:{x}:{y}"));
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut().push("reset_signature".to_string());
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut()
                    .push("update_pane_button_style".to_string());
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0444 on_left_pane_button_click wiring — the FLIP toggle
/// (port-side); the setAttribute VALUE = the NEW state; the style
/// update LAST; the WRITTEN-state return (the B251 convention).
pub(in crate::host::equivalence) fn wire_share_dialog_on_left_pane_button_click(
    spec: &TraceSpec,
) -> Verdict {
    let is_pane_flipped: bool = serde_json::from_value(spec.call["is_pane_flipped"].clone())
        .expect("the left-pane trace carries the flip flag");
    let pane: u64 = serde_json::from_value(spec.call["pane"].clone())
        .expect("the left-pane trace carries the pane handle");
    let legs = RefCell::new(Vec::<String>::new());
    let next = on_left_pane_button_click(
        is_pane_flipped,
        pane,
        {
            let legs = &legs;
            move |h: u64, attr: &str, value: bool| {
                legs.borrow_mut()
                    .push(format!("set_attribute:{h}:{attr}:{value}"));
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut()
                    .push("update_pane_button_style".to_string());
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(next)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0432 set_screenshot_hidden wiring — the THREE legs in
/// source order (the field write; the toggle attribute BOOL; the
/// checked attribute String-coercion — the «true»/«false» strings).
pub(in crate::host::equivalence) fn wire_share_dialog_set_screenshot_hidden(
    spec: &TraceSpec,
) -> Verdict {
    let hidden: bool = serde_json::from_value(spec.call["hidden"].clone())
        .expect("the set_screenshot_hidden trace carries the hidden flag");
    let card: u64 = serde_json::from_value(spec.call["card"].clone())
        .expect("the set_screenshot_hidden trace carries the card handle");
    let checkbox: u64 = serde_json::from_value(spec.call["checkbox"].clone())
        .expect("the set_screenshot_hidden trace carries the checkbox handle");
    let legs = RefCell::new(Vec::<String>::new());
    set_screenshot_hidden(
        hidden,
        card,
        checkbox,
        {
            let legs = &legs;
            move |v: bool| {
                legs.borrow_mut().push(format!("set_hide_screenshot:{v}"));
            }
        },
        {
            let legs = &legs;
            move |h: u64, attr: &str, v: bool| {
                legs.borrow_mut()
                    .push(format!("toggle_attribute:{h}:{attr}:{v}"));
            }
        },
        {
            let legs = &legs;
            move |h: u64, attr: &str, value: &str| {
                legs.borrow_mut()
                    .push(format!("set_attribute:{h}:{attr}:{value}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the pane-style pair (Q0446 update_pane_button_style +
// Q0447 describe) ---

/// The Q0447 describe wiring — the TWO legs (the «icon» attribute
/// name lives INSIDE the lambda — port-side); NO truthiness gate
/// (the empty strings flow VERBATIM).
pub(in crate::host::equivalence) fn wire_share_dialog_describe(spec: &TraceSpec) -> Verdict {
    let button: u64 = serde_json::from_value(spec.call["button"].clone())
        .expect("the describe trace carries the button handle");
    let icon: String = serde_json::from_value(spec.call["icon"].clone())
        .expect("the describe trace carries the icon");
    let l10n_id: String = serde_json::from_value(spec.call["l10n_id"].clone())
        .expect("the describe trace carries the l10n id");
    let legs = RefCell::new(Vec::<String>::new());
    describe(
        button,
        &icon,
        &l10n_id,
        {
            let legs = &legs;
            move |h: u64, attr: &str, value: &str| {
                legs.borrow_mut()
                    .push(format!("set_attribute:{h}:{attr}:{value}"));
            }
        },
        {
            let legs = &legs;
            move |h: u64, id: &str| {
                legs.borrow_mut()
                    .push(format!("set_l10n_attributes:{h}:{id}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0446 update_pane_button_style wiring — the removeAttribute
/// FIRST; the not-flipped branch (describe ×2 + the EARLY return);
/// the flipped branch (the right-remove describe + the hasSignature
/// conditional — the disabled-write LAST in the else). The describe
/// seam COMPOSES the real Q0447 (NO internal legs — the in-family
/// composition precedent).
pub(in crate::host::equivalence) fn wire_share_dialog_update_pane_button_style(
    spec: &TraceSpec,
) -> Verdict {
    let left: u64 = serde_json::from_value(spec.call["left"].clone())
        .expect("the pane-style trace carries the left handle");
    let right: u64 = serde_json::from_value(spec.call["right"].clone())
        .expect("the pane-style trace carries the right handle");
    let is_pane_flipped: bool = serde_json::from_value(spec.call["is_pane_flipped"].clone())
        .expect("the pane-style trace carries the flip flag");
    let has_signature: bool = serde_json::from_value(spec.call["has_signature"].clone())
        .expect("the pane-style trace carries the signature flag");
    let legs = RefCell::new(Vec::<String>::new());
    update_pane_button_style(
        left,
        right,
        is_pane_flipped,
        has_signature,
        {
            let legs = &legs;
            move |h: u64, attr: &str| {
                legs.borrow_mut()
                    .push(format!("remove_attribute:{h}:{attr}"));
            }
        },
        {
            let legs = &legs;
            move |h: u64, attr: &str, value: &str| {
                legs.borrow_mut()
                    .push(format!("set_attribute:{h}:{attr}:{value}"));
            }
        },
        {
            let legs = &legs;
            move |button: u64, icon: &str, l10n_id: &str| {
                legs.borrow_mut()
                    .push(format!("describe:{button}:{icon}:{l10n_id}"));
                describe(
                    button,
                    icon,
                    l10n_id,
                    |_h: u64, _attr: &str, _value: &str| {},
                    |_h: u64, _id: &str| {},
                );
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the accessor (Q0422 boost_data) ---

/// The Q0422 boost_data wiring — the pure accessor chain (the
/// carrier shape; the result rides the observed boost_name member).
pub(in crate::host::equivalence) fn wire_share_dialog_boost_data(spec: &TraceSpec) -> Verdict {
    let id: String = serde_json::from_value(spec.call["id"].clone())
        .expect("the boost_data trace carries the id");
    let domain: String = serde_json::from_value(spec.call["domain"].clone())
        .expect("the boost_data trace carries the domain");
    let boost_name: String = serde_json::from_value(spec.call["boost_name"].clone())
        .expect("the boost_data trace carries the boost name");
    let boost = ShareDialogBoost {
        id,
        domain,
        boost_entry: ShareBoostEntry {
            boost_data: ShareBoostData { boost_name },
        },
    };
    let data = boost_data(&boost);
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        json!({ "boost_name": data.boost_name }),
    )]))
}

// --- the receive init hub (Q0417 init — the canonical name NOT
// flat re-exported; the wire aliases it receive_init) ---

/// The Q0417 receive init wiring — the wiring hub: the cancel quad
/// (the get_button seam answers the fixture handle 3 — the button
/// NAME literal rides port-side); the TWO registrations; the text
/// writes; the favicon regex gate (the port-side prefix match — the
/// wire feeds the raw icon fact); the l10n; the author TRUTHY
/// branch; the preview regex gate; the signature TRUTHY delegate.
const RECEIVE_INIT_CANCEL_HANDLE: u64 = 3;

pub(in crate::host::equivalence) fn wire_share_dialog_receive_init(spec: &TraceSpec) -> Verdict {
    let domain: String = serde_json::from_value(spec.call["domain"].clone())
        .expect("the receive-init trace carries the domain");
    let boost_name: String = serde_json::from_value(spec.call["boost_name"].clone())
        .expect("the receive-init trace carries the boost name");
    let preview: Option<String> = serde_json::from_value(spec.call["preview"].clone())
        .expect("the receive-init trace carries the preview fact or null");
    let signature = option_u64(&spec.call["signature"]);
    let icon: Option<String> = serde_json::from_value(spec.call["icon"].clone())
        .expect("the receive-init trace carries the icon fact or null");
    let author: String = serde_json::from_value(spec.call["author"].clone())
        .expect("the receive-init trace carries the author");
    let doc_el: u64 = serde_json::from_value(spec.call["doc_el"].clone())
        .expect("the receive-init trace carries the doc handle");
    let info_button_el: u64 = serde_json::from_value(spec.call["info_button_el"].clone())
        .expect("the receive-init trace carries the info-button handle");
    let domain_el: u64 = serde_json::from_value(spec.call["domain_el"].clone())
        .expect("the receive-init trace carries the domain-el handle");
    let name_el: u64 = serde_json::from_value(spec.call["name_el"].clone())
        .expect("the receive-init trace carries the name-el handle");
    let favicon_el: u64 = serde_json::from_value(spec.call["favicon_el"].clone())
        .expect("the receive-init trace carries the favicon-el handle");
    let screenshot_favicon_el: u64 =
        serde_json::from_value(spec.call["screenshot_favicon_el"].clone())
            .expect("the receive-init trace carries the screenshot-favicon-el handle");
    let info_panel_p_el: u64 = serde_json::from_value(spec.call["info_panel_p_el"].clone())
        .expect("the receive-init trace carries the info-panel-p handle");
    let author_name_el: u64 = serde_json::from_value(spec.call["author_name_el"].clone())
        .expect("the receive-init trace carries the author-name-el handle");
    let author_el: u64 = serde_json::from_value(spec.call["author_el"].clone())
        .expect("the receive-init trace carries the author-el handle");
    let screenshot_image_el: u64 = serde_json::from_value(spec.call["screenshot_image_el"].clone())
        .expect("the receive-init trace carries the screenshot-image-el handle");
    let card_el: u64 = serde_json::from_value(spec.call["card_el"].clone())
        .expect("the receive-init trace carries the card-el handle");
    let legs_rc: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    receive_init(
        &domain,
        &boost_name,
        preview.as_deref(),
        signature,
        icon.as_deref(),
        &author,
        doc_el,
        info_button_el,
        domain_el,
        name_el,
        favicon_el,
        screenshot_favicon_el,
        info_panel_p_el,
        author_name_el,
        author_el,
        screenshot_image_el,
        card_el,
        {
            let legs = legs_rc.clone();
            move |name: &str| -> u64 {
                legs.borrow_mut().push(format!("get_button:{name}"));
                RECEIVE_INIT_CANCEL_HANDLE
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, cls: &str| {
                legs.borrow_mut().push(format!("class_list_add:{h}:{cls}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, order: &str| {
                legs.borrow_mut()
                    .push(format!("set_style_order:{h}:{order}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, prop: &str, value: &str, priority: &str| {
                legs.borrow_mut()
                    .push(format!("set_style_property:{h}:{prop}:{value}:{priority}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, event: &str| {
                legs.borrow_mut()
                    .push(format!("add_event_listener:{h}:{event}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, value: &str| {
                legs.borrow_mut()
                    .push(format!("set_text_content:{h}:{value}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, value: &str| {
                legs.borrow_mut().push(format!("set_src:{h}:{value}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, domain_arg: &str| {
                legs.borrow_mut()
                    .push(format!("l10n_set_args:{h}:{domain_arg}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, v: bool| {
                legs.borrow_mut().push(format!("set_hidden:{h}:{v}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, attr: &str, value: &str| {
                legs.borrow_mut()
                    .push(format!("set_attribute:{h}:{attr}:{value}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |sig: u64| {
                legs.borrow_mut().push(format!("draw_signature:{sig}"));
            }
        },
    );
    let observed = legs_rc.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the lifecycle sextet (the share_dialog_lifecycle.rs ports) ---

/// The Q0429 scale wiring — the canvas ratio (the pure division —
/// the clientWidth 0 class rides ±Infinity/NaN — UNTRACEABLE
/// results witnessed as probe self-checks).
pub(in crate::host::equivalence) fn wire_share_dialog_lifecycle_scale(spec: &TraceSpec) -> Verdict {
    let canvas_width = f64_from_call(spec.call["canvas_width"].clone());
    let client_width = f64_from_call(spec.call["client_width"].clone());
    let result = scale(canvas_width, client_width);
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        json_f64(result),
    )]))
}

/// The Q0423 lifecycle init wiring — the cancel triple (the get_button
/// seam answers the fixture handle 3); the FIVE registrations; the
/// TWO value writes; the pref READ (the seam leg witnesses the
/// VERBATIM key + the empty default); the heart decode (the nullish
/// element SILENT — NO leg); the FOUR call legs IN ORDER (the rAF
/// deferred body RUNS — the host model); the is_window_private gate
/// (the seam leg TOO — every seam call rides a leg); the private
/// hidden write. The 'static rAF closure rides the OWNED leg
/// recorder (the Rc clone).
const LIFECYCLE_INIT_CANCEL_HANDLE: u64 = 3;

pub(in crate::host::equivalence) fn wire_share_dialog_lifecycle_init(spec: &TraceSpec) -> Verdict {
    let boost_name: String = serde_json::from_value(spec.call["boost_name"].clone())
        .expect("the lifecycle-init trace carries the boost name");
    let doc_el: u64 = serde_json::from_value(spec.call["doc_el"].clone())
        .expect("the lifecycle-init trace carries the doc handle");
    let pane_left_el: u64 = serde_json::from_value(spec.call["pane_left_el"].clone())
        .expect("the lifecycle-init trace carries the pane-left handle");
    let pane_right_el: u64 = serde_json::from_value(spec.call["pane_right_el"].clone())
        .expect("the lifecycle-init trace carries the pane-right handle");
    let info_button_el: u64 = serde_json::from_value(spec.call["info_button_el"].clone())
        .expect("the lifecycle-init trace carries the info-button handle");
    let hide_screenshot_el: u64 = serde_json::from_value(spec.call["hide_screenshot_el"].clone())
        .expect("the lifecycle-init trace carries the hide-screenshot handle");
    let name_el: u64 = serde_json::from_value(spec.call["name_el"].clone())
        .expect("the lifecycle-init trace carries the name-el handle");
    let author_name_el: u64 = serde_json::from_value(spec.call["author_name_el"].clone())
        .expect("the lifecycle-init trace carries the author-name-el handle");
    let heart_img_el = option_u64(&spec.call["heart_img_el"]);
    let opener_win_el: u64 = serde_json::from_value(spec.call["opener_win_el"].clone())
        .expect("the lifecycle-init trace carries the opener-win handle");
    let pref_value: String = serde_json::from_value(spec.call["pref_value"].clone())
        .expect("the lifecycle-init trace carries the pref value");
    let is_private: bool = serde_json::from_value(spec.call["is_private"].clone())
        .expect("the lifecycle-init trace carries the private flag");
    let legs_rc: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    lifecycle_init(
        &boost_name,
        doc_el,
        pane_left_el,
        pane_right_el,
        info_button_el,
        hide_screenshot_el,
        name_el,
        author_name_el,
        heart_img_el,
        opener_win_el,
        {
            let legs = legs_rc.clone();
            move |name: &str| -> u64 {
                legs.borrow_mut().push(format!("get_button:{name}"));
                LIFECYCLE_INIT_CANCEL_HANDLE
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, cls: &str| {
                legs.borrow_mut().push(format!("class_list_add:{h}:{cls}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, order: &str| {
                legs.borrow_mut()
                    .push(format!("set_style_order:{h}:{order}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, prop: &str, value: &str, priority: &str| {
                legs.borrow_mut()
                    .push(format!("set_style_property:{h}:{prop}:{value}:{priority}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, event: &str| {
                legs.borrow_mut()
                    .push(format!("add_event_listener:{h}:{event}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, value: &str| {
                legs.borrow_mut().push(format!("set_value:{h}:{value}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |key: &str, default: &str| -> String {
                legs.borrow_mut()
                    .push(format!("get_string_pref:{key}:{default}"));
                pref_value.clone()
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64| {
                legs.borrow_mut().push(format!("decode_image:{h}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move || {
                legs.borrow_mut().push("init_icon".to_string());
            }
        },
        {
            let legs = legs_rc.clone();
            move || {
                legs.borrow_mut().push("init_signature".to_string());
            }
        },
        {
            let legs = legs_rc.clone();
            move || {
                legs.borrow_mut()
                    .push("update_pane_button_style".to_string());
            }
        },
        {
            let legs = legs_rc.clone();
            move |cb: Box<dyn FnOnce()>| {
                legs.borrow_mut()
                    .push("request_animation_frame".to_string());
                cb();
            }
        },
        {
            let legs = legs_rc.clone();
            move || {
                legs.borrow_mut().push("init_captured_site".to_string());
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64| -> bool {
                legs.borrow_mut().push(format!("is_window_private:{h}"));
                is_private
            }
        },
        {
            let legs = legs_rc.clone();
            move |v: bool| {
                legs.borrow_mut().push(format!("set_screenshot_hidden:{v}"));
            }
        },
    );
    let observed = legs_rc.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0425 init_icon wiring — the nested fallback template (the
/// port-side ?? NULLISH semantics — the EMPTY spec SURVIVES); the
/// pageUri gate (the nullish URI skips the await — NO seam leg);
/// the favicon seam (the leg witnesses the ICON_SIZE 128 argument);
/// the caught value travels AS DATA (the log_error leg); the
/// win.closed gate on the src writes; the iconDataUrl WRITTEN-state
/// return.
pub(in crate::host::equivalence) fn wire_share_dialog_lifecycle_init_icon(
    spec: &TraceSpec,
) -> Verdict {
    let page_uri_spec: Option<String> = serde_json::from_value(spec.call["page_uri_spec"].clone())
        .expect("the init-icon trace carries the page-uri spec fact or null");
    let domain: String = serde_json::from_value(spec.call["domain"].clone())
        .expect("the init-icon trace carries the domain");
    let outcome_kind: String = serde_json::from_value(spec.call["favicon_outcome"]["kind"].clone())
        .expect("the init-icon trace carries the favicon outcome kind");
    let outcome_spec: Option<String> =
        serde_json::from_value(spec.call["favicon_outcome"]["spec"].clone())
            .expect("the init-icon trace carries the favicon spec fact or null");
    let outcome_ex: Option<String> =
        serde_json::from_value(spec.call["favicon_outcome"]["ex"].clone())
            .expect("the init-icon trace carries the favicon caught-value fact or null");
    let win_closed: bool = serde_json::from_value(spec.call["win_closed"].clone())
        .expect("the init-icon trace carries the win-closed flag");
    let favicon_el: u64 = serde_json::from_value(spec.call["favicon_el"].clone())
        .expect("the init-icon trace carries the favicon-el handle");
    let screenshot_favicon_el: u64 =
        serde_json::from_value(spec.call["screenshot_favicon_el"].clone())
            .expect("the init-icon trace carries the screenshot-favicon-el handle");
    let favicon_outcome = if outcome_kind == "ok_some" {
        Ok(Some(
            outcome_spec.expect("the ok_some outcome carries the spec"),
        ))
    } else if outcome_kind == "ok_none" {
        Ok(None)
    } else {
        Err(outcome_ex.expect("the err outcome carries the caught value"))
    };
    let legs = RefCell::new(Vec::<String>::new());
    let result = init_icon(
        page_uri_spec.as_deref(),
        &domain,
        {
            let legs = &legs;
            move |size: i64| -> Result<Option<String>, String> {
                legs.borrow_mut()
                    .push(format!("get_favicon_for_page:{size}"));
                favicon_outcome.clone()
            }
        },
        win_closed,
        favicon_el,
        screenshot_favicon_el,
        {
            let legs = &legs;
            move |h: u64, value: &str| {
                legs.borrow_mut().push(format!("set_src:{h}:{value}"));
            }
        },
        {
            let legs = &legs;
            move |msg: &str, ex: String| {
                legs.borrow_mut().push(format!("log_error:{msg}:{ex}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    let rendered = match result {
        Some(spec) => Value::String(spec),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0426 init_captured_site wiring — the disjunctive guard
/// (SILENT — the None result, NO legs); the dpr || 1 falsy
/// semantics (the 0/NaN/nullish → 1 class TRACED via the marker
/// facts); the dimension writes; the drawSnapshot seam (the leg
/// witnesses the window-global handle + the scale); the Err path
/// (the log_error leg + the RETURN); the success legs IN ORDER;
/// the snapshot WRITTEN-state return.
pub(in crate::host::equivalence) fn wire_share_dialog_lifecycle_init_captured_site(
    spec: &TraceSpec,
) -> Verdict {
    let canvas_el = option_u64(&spec.call["canvas_el"]);
    let window_global = option_u64(&spec.call["window_global"]);
    let device_pixel_ratio = if spec.call["device_pixel_ratio"].is_null() {
        None
    } else {
        Some(f64_from_call(spec.call["device_pixel_ratio"].clone()))
    };
    let canvas_client_width = f64_from_call(spec.call["canvas_client_width"].clone());
    let canvas_client_height = f64_from_call(spec.call["canvas_client_height"].clone());
    let win_el: u64 = serde_json::from_value(spec.call["win_el"].clone())
        .expect("the init-captured-site trace carries the win handle");
    let snap_kind: String = serde_json::from_value(spec.call["snapshot_outcome"]["kind"].clone())
        .expect("the init-captured-site trace carries the snapshot outcome kind");
    let snap_outcome = if snap_kind == "ok" {
        Ok(
            serde_json::from_value(spec.call["snapshot_outcome"]["handle"].clone())
                .expect("the ok snapshot outcome carries the handle"),
        )
    } else {
        Err(
            serde_json::from_value(spec.call["snapshot_outcome"]["ex"].clone())
                .expect("the err snapshot outcome carries the caught value"),
        )
    };
    let legs = RefCell::new(Vec::<String>::new());
    let result = init_captured_site(
        canvas_el,
        window_global,
        device_pixel_ratio,
        canvas_client_width,
        canvas_client_height,
        win_el,
        {
            let legs = &legs;
            move |h: u64, w: f64| {
                legs.borrow_mut()
                    .push(format!("set_canvas_width:{h}:{}", render_f64_leg(w)));
            }
        },
        {
            let legs = &legs;
            move |h: u64, h_dim: f64| {
                legs.borrow_mut()
                    .push(format!("set_canvas_height:{h}:{}", render_f64_leg(h_dim)));
            }
        },
        {
            let legs = &legs;
            move |wg: u64,
                  _first: Option<u64>,
                  snapshot_scale: f64,
                  _bg: &str|
                  -> Result<u64, String> {
                legs.borrow_mut().push(format!(
                    "draw_snapshot:{}:{}",
                    wg,
                    render_f64_leg(snapshot_scale)
                ));
                snap_outcome.clone()
            }
        },
        {
            let legs = &legs;
            move |msg: &str, ex: String| {
                legs.borrow_mut().push(format!("log_error:{msg}:{ex}"));
            }
        },
        {
            let legs = &legs;
            move |h: u64, event: &str| {
                legs.borrow_mut()
                    .push(format!("add_event_listener:{h}:{event}"));
            }
        },
        {
            let legs = &legs;
            move |v: bool| {
                legs.borrow_mut().push(format!("set_has_screenshot:{v}"));
            }
        },
        {
            let legs = &legs;
            move |z: f64, x: f64, y: f64| {
                legs.borrow_mut().push(format!(
                    "set_view:{}:{}:{}",
                    render_f64_leg(z),
                    render_f64_leg(x),
                    render_f64_leg(y)
                ));
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut().push("draw_screenshot".to_string());
            }
        },
        {
            let legs = &legs;
            move |canvas: u64| {
                legs.borrow_mut()
                    .push(format!("init_screenshot_framing:{canvas}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    let rendered = match result {
        Some(handle) => Value::from(handle),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0428 init_screenshot_framing wiring — the wheel/mouseup
/// handler transitions (the PURE port — NO legs); the disposition
/// + the WRITTEN view triple ride the result (the B251 convention).
pub(in crate::host::equivalence) fn wire_share_dialog_lifecycle_init_screenshot_framing(
    spec: &TraceSpec,
) -> Verdict {
    let event_value = &spec.call["event"];
    let event_type: String = serde_json::from_value(event_value["type"].clone())
        .expect("the framing trace carries the event type");
    let event = if event_type == "mouseup" {
        FramingEvent::MouseUp
    } else {
        FramingEvent::Wheel {
            ctrl_key: serde_json::from_value(event_value["ctrl_key"].clone())
                .expect("the wheel event carries the ctrl key"),
            meta_key: serde_json::from_value(event_value["meta_key"].clone())
                .expect("the wheel event carries the meta key"),
            delta_mode: serde_json::from_value(event_value["delta_mode"].clone())
                .expect("the wheel event carries the delta mode"),
            delta_x: f64_from_call(event_value["delta_x"].clone()),
            delta_y: f64_from_call(event_value["delta_y"].clone()),
            client_x: f64_from_call(event_value["client_x"].clone()),
            client_y: f64_from_call(event_value["client_y"].clone()),
        }
    };
    let view_zoom = f64_from_call(spec.call["view_zoom"].clone());
    let view_x = f64_from_call(spec.call["view_x"].clone());
    let view_y = f64_from_call(spec.call["view_y"].clone());
    let canvas_width = f64_from_call(spec.call["canvas_width"].clone());
    let client_width = f64_from_call(spec.call["client_width"].clone());
    let rect_left = f64_from_call(spec.call["rect_left"].clone());
    let rect_top = f64_from_call(spec.call["rect_top"].clone());
    let outcome = init_screenshot_framing(
        event,
        view_zoom,
        view_x,
        view_y,
        canvas_width,
        client_width,
        rect_left,
        rect_top,
    );
    let disposition_text = match outcome.disposition {
        FramingDisposition::Slide => "slide",
        FramingDisposition::Zoomed => "zoomed",
        FramingDisposition::Unchanged => "unchanged",
        FramingDisposition::DragCleared => "drag_cleared",
    };
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        json!({
            "disposition": disposition_text,
            "view": [
                json_f64(outcome.view_zoom),
                json_f64(outcome.view_x),
                json_f64(outcome.view_y),
            ],
        }),
    )]))
}

/// The Q0433 on_share_pressed wiring — the isSharing guard; the
/// sync legs; the payload build (the conditional members witnessed
/// via the seams — the serialize_signature leg + the to_data_url
/// leg + the find_or_create_share name-option leg); the await
/// outcome (Ok: the pref write + the clipboard + the pulse chain
/// with the DEFERRED BODY RUNNING — the host model; Err: the catch
/// legs — the get_button seam runs AGAIN — the FnMut re-call). The
/// 'static closures (the set_attribute + the set_timeout_close +
/// the win_close) ride the OWNED leg recorder (the Rc clone).
const SHARE_ACCEPT_HANDLE: u64 = 4;
const SHARE_PREVIEW_FIXTURE: &str = "data:image/jpeg(fixture)";

pub(in crate::host::equivalence) fn wire_share_dialog_lifecycle_on_share_pressed(
    spec: &TraceSpec,
) -> Verdict {
    let is_sharing: bool = serde_json::from_value(spec.call["is_sharing"].clone())
        .expect("the on-share trace carries the is-sharing flag");
    let name_input_el: u64 = serde_json::from_value(spec.call["name_input_el"].clone())
        .expect("the on-share trace carries the name-input handle");
    let author_input_el: u64 = serde_json::from_value(spec.call["author_input_el"].clone())
        .expect("the on-share trace carries the author-input handle");
    let animation_el: u64 = serde_json::from_value(spec.call["animation_el"].clone())
        .expect("the on-share trace carries the animation handle");
    let canvas_el: u64 = serde_json::from_value(spec.call["canvas_el"].clone())
        .expect("the on-share trace carries the canvas handle");
    let opener_win_el: u64 = serde_json::from_value(spec.call["opener_win_el"].clone())
        .expect("the on-share trace carries the opener-win handle");
    let boost_domain: String = serde_json::from_value(spec.call["boost_domain"].clone())
        .expect("the on-share trace carries the boost domain");
    let boost_data_name: String = serde_json::from_value(spec.call["boost_data_name"].clone())
        .expect("the on-share trace carries the boost-data name");
    let name_input_value: String = serde_json::from_value(spec.call["name_input_value"].clone())
        .expect("the on-share trace carries the name-input value");
    let author_input_value: String =
        serde_json::from_value(spec.call["author_input_value"].clone())
            .expect("the on-share trace carries the author-input value");
    let icon_data_url: Option<String> = serde_json::from_value(spec.call["icon_data_url"].clone())
        .expect("the on-share trace carries the icon-data-url fact or null");
    let has_screenshot: bool = serde_json::from_value(spec.call["has_screenshot"].clone())
        .expect("the on-share trace carries the has-screenshot flag");
    let hide_screenshot: bool = serde_json::from_value(spec.call["hide_screenshot"].clone())
        .expect("the on-share trace carries the hide-screenshot flag");
    let elapsed_ms = f64_from_call(spec.call["elapsed_ms"].clone());
    let serialize_outcome = option_u64(&spec.call["serialize_outcome"]);
    let find_kind: String = serde_json::from_value(spec.call["find_outcome"]["kind"].clone())
        .expect("the on-share trace carries the find outcome kind");
    let find_outcome = if find_kind == "ok" {
        Ok(
            serde_json::from_value(spec.call["find_outcome"]["handle"].clone())
                .expect("the ok find outcome carries the share handle"),
        )
    } else {
        Err(
            serde_json::from_value(spec.call["find_outcome"]["ex"].clone())
                .expect("the err find outcome carries the caught value"),
        )
    };
    let legs_rc: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    on_share_pressed(
        is_sharing,
        name_input_el,
        author_input_el,
        animation_el,
        canvas_el,
        opener_win_el,
        &boost_domain,
        &boost_data_name,
        &name_input_value,
        &author_input_value,
        icon_data_url.as_deref(),
        has_screenshot,
        hide_screenshot,
        elapsed_ms,
        {
            let legs = legs_rc.clone();
            move |name: &str| -> u64 {
                legs.borrow_mut().push(format!("get_button:{name}"));
                SHARE_ACCEPT_HANDLE
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, v: bool| {
                legs.borrow_mut()
                    .push(format!("set_button_disabled:{h}:{v}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64| {
                legs.borrow_mut().push(format!("blur:{h}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, attr: &str, value: &str| {
                legs.borrow_mut()
                    .push(format!("set_attribute:{h}:{attr}:{value}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, attr: &str| {
                legs.borrow_mut()
                    .push(format!("remove_attribute:{h}:{attr}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |key: &str, value: &str| {
                legs.borrow_mut()
                    .push(format!("set_string_pref:{key}:{value}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |share: u64| {
                legs.borrow_mut().push(format!("clipboard_copy:{share}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move || -> Option<u64> {
                match &serialize_outcome {
                    Some(h) => legs.borrow_mut().push(format!("serialize_signature:{h}")),
                    None => legs
                        .borrow_mut()
                        .push("serialize_signature:null".to_string()),
                }
                serialize_outcome
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, format: &str, quality: f64| -> String {
                legs.borrow_mut().push(format!(
                    "to_data_url:{h}:{format}:{}",
                    render_f64_leg(quality)
                ));
                SHARE_PREVIEW_FIXTURE.to_string()
            }
        },
        {
            let legs = legs_rc.clone();
            move |_request: &ShareRequest, name_option: Option<&str>| -> Result<u64, String> {
                match name_option {
                    Some(author) => legs
                        .borrow_mut()
                        .push(format!("find_or_create_share:{author}")),
                    None => legs
                        .borrow_mut()
                        .push("find_or_create_share:undefined".to_string()),
                }
                find_outcome.clone()
            }
        },
        {
            let legs = legs_rc.clone();
            move |v: bool| {
                legs.borrow_mut().push(format!("set_is_sharing:{v}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |cb: Box<dyn FnOnce()>, delay: f64| {
                legs.borrow_mut()
                    .push(format!("set_timeout:{}", render_f64_leg(delay)));
                cb();
            }
        },
        {
            let legs = legs_rc.clone();
            move |cb: Box<dyn FnOnce()>, delay: f64| {
                legs.borrow_mut()
                    .push(format!("set_timeout_close:{}", render_f64_leg(delay)));
                cb();
            }
        },
        {
            let legs = legs_rc.clone();
            move || {
                legs.borrow_mut().push("win_close".to_string());
            }
        },
        {
            let legs = legs_rc.clone();
            move |h: u64, ex: String| {
                legs.borrow_mut()
                    .push(format!("show_create_error:{h}:{ex}"));
            }
        },
    );
    let observed = legs_rc.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
