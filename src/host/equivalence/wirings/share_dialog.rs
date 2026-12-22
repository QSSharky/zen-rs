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

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::boosts::share_dialog::{
    build_smooth_path, distance, draw_signature, get_signature_length, init_signature,
    mouse_to_signature_coords, reset_signature, serialize_signature, signature_mouse_down,
    signature_mouse_move, signature_mouse_up, SerializedSignature, SignaturePath, SignaturePoint,
    SignatureState,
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
