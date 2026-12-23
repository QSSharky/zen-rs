// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The CONTENT-HANDLER-CHILD family wirings —
//! src/zen/common/actors/ZenContentHandlerChild.sys.mjs (198
//! lines): the child actor of the link-activation cluster. Slice
//! 1 (INTEGRATION-174): SIX pub ports — the family DONE-tier
//! (modifiersMatch Q0698 / actionForEvent Q0700 /
//! sendClickDataToParent Q0701 / getTargetFromEvent Q0702 /
//! on_mousedown Q0704 / on_keydown Q0706; the THREE NS rows stay
//! layer 5, UNTOUCHED: handleEvent Q0699 — the queue evidence
//! «canonical-name-collision; body-sim=0.34» / checkSecurity
//! Q0703 / on_click Q0705). The ports live in the SHARED core
//! src/zen/common/content_handler.rs (:100/:153/:272/:334/:358/
//! :382 — 400 lines); the parent side (linkData Q0708 —
//! ZenContentHandlerParent.sys.mjs:59) belongs to the PARENT
//! family and stays OUT of this slice.
//!
//! The leg conventions: the pref seam rides
//! get_pref:{index}:{modifiers_pref}:{default} (the index counts
//! the SEAM invocations — find SHORT-CIRCUITS; the "" default is
//! VERBATIM at the call site — the leg ends with the colon); the
//! dispatch seam rides dispatch:{message}:{payload-fields}
//! (RecordLinkClickData — the FOUR f64 fields in the Rust
//! Display form: an integral float prints WITHOUT the .0 tail,
//! -0.0 prints -0; CloseGlance — the single hasFocused bool);
//! modifiers_match + get_target are SEAM-LESS (the legs EMPTY —
//! the typed result IS the surface); the on_mousedown RESULT is
//! the FINAL state {x, y} (the state writes are UNCONDITIONAL —
//! they follow the possibly-early-returning callee).
//!
//! The QUIRKS (RECORDED, not fixed): (1) the pref normalization
//! is trim + lowercase per token BEFORE the accel substitution;
//! (2) the accel substitution reads the HOST param (the JS
//! ACCEL is the platform state — macosx meta / other ctrl);
//! (3) the wanted-set is a SET (a repeated member collapses);
//! (4) the !wanted.size guard is DEAD (split yields >= 1 token
//! — the empty pref fails the MODIFIERS validation instead);
//! (5) the event-key equality is STRICT and BOTH-directions (an
//! event key true OUTSIDE the wanted set fails; a wanted member
//! false in the event fails); (6) find SHORT-CIRCUITS — the
//! seam is called exactly first-match-index + 1 times, or 3
//! times when nothing matches; the TABLE order decides ties
//! (glance before split before little-window); (7) the falsy
//! node FALLS BACK to the originalTarget and the guard applies
//! to the EFFECTIVE node; (8) the area comparison is STRICT >
//! (equal areas keep the node rect); (9) zoom scales all four
//! fields — zoom 0 yields zeros (a negative left gives -0);
//! (10) the :87 unconditional originalTarget read would THROW
//! TypeError on a nullish target (host contract: event.target
//! is an Element — unreachable; the port returns early);
//! (11) the mousedown state writes are UNCONDITIONAL (they
//! follow the callee); (12) the keydown gate is STRICT
//! (case-sensitive: "escape"/"ESCAPE" do NOT fire) and the
//! hasFocused fact rides VERBATIM (the B303 identity precedent
//! — the queue dom=yes flag lies systematically).
//!
//! The witness contract — the FIVE port-phase bins (they ARE
//! the contract table): child 17 (the modifiersMatch P1-P15a +
//! the actionForEvent P11-P15b pins — probe b308 45/45) /
//! get_target 7 (T1-T7) / on_keydown 8 (K1-K8) / on_mousedown 8
//! (D1-D8) / send_click_data 10 (C1-C10) — 50 tests (the
//! b408 probe family). The generator pins the replica against
//! the bins (63 pins) and the emitted cells cross-check it
//! (50 — the observables: result + leg order; TOTAL 113
//! checks).

use crate::zen::common::{
    action_for_event, get_target_from_event, modifiers_match, on_keydown, on_mousedown,
    send_click_data_to_parent, ClickRect, ClickTarget, EventModifiers, MouseDownFacts,
    MouseDownState,
};

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};

use serde_json::Value;

/// The rect fact reader — the trace carries the node/target rect
/// as an object (the four f64 fields) or null; the JSON number
/// may carry the INTEGER lexical form (the json_f64
/// normalization — from_value accepts both).
fn rect_from_value(v: &Value) -> Option<ClickRect> {
    if v.is_null() {
        return None;
    }
    Some(ClickRect {
        left: serde_json::from_value(v["left"].clone())
            .expect("the content_handler_child traces carry the rect left"),
        top: serde_json::from_value(v["top"].clone())
            .expect("the content_handler_child traces carry the rect top"),
        width: serde_json::from_value(v["width"].clone())
            .expect("the content_handler_child traces carry the rect width"),
        height: serde_json::from_value(v["height"].clone())
            .expect("the content_handler_child traces carry the rect height"),
    })
}

/// The click-target fact reader — the resolved triple {href,
/// node, principal} (the host-resolved shape; href/principal are
/// the opaque u64 handles — the B408 ports never read them).
fn click_target_from_value(v: &Value) -> ClickTarget {
    ClickTarget {
        href: serde_json::from_value(v["href"].clone())
            .expect("the content_handler_child traces carry the href handle"),
        node: rect_from_value(&v["node"]),
        principal: serde_json::from_value(v["principal"].clone())
            .expect("the content_handler_child traces carry the principal handle"),
    }
}

/// The event-modifiers fact reader — the four event-key bools
/// (the closed MODIFIERS vocabulary).
fn event_from_value(v: &Value) -> EventModifiers {
    EventModifiers {
        ctrl_key: serde_json::from_value(v["ctrl_key"].clone())
            .expect("the content_handler_child traces carry the ctrl_key fact"),
        alt_key: serde_json::from_value(v["alt_key"].clone())
            .expect("the content_handler_child traces carry the alt_key fact"),
        shift_key: serde_json::from_value(v["shift_key"].clone())
            .expect("the content_handler_child traces carry the shift_key fact"),
        meta_key: serde_json::from_value(v["meta_key"].clone())
            .expect("the content_handler_child traces carry the meta_key fact"),
    }
}

/// The Q0698 modifiersMatch wiring (:43-54): the modifier-set
/// predicate — the pref normalization (trim + lowercase per
/// token BEFORE the accel substitution), the SET dedup, the
/// DEAD size guard (the empty pref fails the MODIFIERS
/// validation instead), the STRICT two-direction equality over
/// the closed vocabulary. The accel substitution reads the HOST
/// param (the JS ACCEL is the platform state — macosx meta /
/// other ctrl — the trace carries it as DATA). SEAM-LESS — the
/// legs EMPTY (the bool result IS the surface).
pub(in crate::host::equivalence) fn wire_content_handler_child_modifiers_match(
    spec: &TraceSpec,
) -> Verdict {
    let event = event_from_value(&spec.call["event"]);
    let pref: String = serde_json::from_value(spec.call["pref"].clone())
        .expect("the content_handler_child traces carry the pref operand");
    let accel: String = serde_json::from_value(spec.call["accel"].clone())
        .expect("the content_handler_child traces carry the accel operand");
    let result = modifiers_match(&event, &pref, &accel);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0700 actionForEvent wiring (:67-74): the link-action
/// lookup — the find SHORT-CIRCUITS over the VERBATIM
/// LINK_ACTIONS table (the THREE entries: OpenGlance /
/// OpenSplit / OpenLittleWindow with their modifiersPref
/// names); the seam mirrors getStringPref(modifiersPref, "") —
/// the "" default is VERBATIM at the call site (the leg ends
/// with the colon). The TABLE order decides ties (glance before
/// split before little-window). No match -> the JS undefined ->
/// the Rust None. The returned record mirrors the JS action
/// object as the (message, modifiersPref) pair (the JSON array).
pub(in crate::host::equivalence) fn wire_content_handler_child_action_for_event(
    spec: &TraceSpec,
) -> Verdict {
    let event = event_from_value(&spec.call["event"]);
    let accel: String = serde_json::from_value(spec.call["accel"].clone())
        .expect("the content_handler_child traces carry the accel operand");
    let prefs: std::collections::HashMap<String, String> =
        serde_json::from_value(spec.call["prefs"].clone())
            .expect("the content_handler_child traces carry the prefs map");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let seam = |pref_name: &str, default: &str| -> String {
        let idx = legs.borrow().len();
        legs.borrow_mut()
            .push(format!("get_pref:{idx}:{pref_name}:{default}"));
        prefs
            .get(pref_name)
            .cloned()
            .unwrap_or_else(|| default.to_string())
    };
    let result = action_for_event(&event, &accel, seam);
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0701 sendClickDataToParent wiring (:76-102): the link-
/// click record — the falsy-node fallback to the originalTarget
/// (the guard applies to the EFFECTIVE node), the STRICT > area
/// comparison (equal areas keep the node rect), the zoom
/// scaling of all four fields (zoom 0 yields zeros — a negative
/// left gives -0; the leg carries the Rust Display form). The
/// message name rides VERBATIM. QUIRK (10): the :87
/// unconditional originalTarget read would THROW TypeError on a
/// nullish target (the host contract — unreachable; the port
/// returns early — RECORDED). The unit answer -> the JSON null;
/// the observable = the dispatch legs.
pub(in crate::host::equivalence) fn wire_content_handler_child_send_click_data(
    spec: &TraceSpec,
) -> Verdict {
    let node = rect_from_value(&spec.call["node"]);
    let target = rect_from_value(&spec.call["target"]);
    let zoom: f64 = serde_json::from_value(spec.call["zoom"].clone())
        .expect("the content_handler_child traces carry the zoom fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    send_click_data_to_parent(node, target, zoom, |msg, payload| {
        legs.borrow_mut().push(format!(
            "dispatch:{msg}:{}:{}:{}:{}",
            payload.client_x, payload.client_y, payload.width, payload.height
        ));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0702 getTargetFromEvent wiring (:110-118): the REPACK —
/// the host-resolved triple {href, node, principal} arrives as
/// DATA (the BrowserUtils import is opaque) and the port
/// repacks it into a fresh object (the link_data Q0708
/// precedent — destructure/repack without reading members).
/// href/principal ride as the opaque u64 handles (the boundaries
/// 0 / u64::MAX ride unchanged). SEAM-LESS — the legs EMPTY
/// (the typed result IS the surface). The JS array-destructuring
/// quirks (a short resolved array leaves node/principal
/// undefined; extra elements are ignored) are host-side and
/// unrepresentable in the fixed struct — RECORDED.
pub(in crate::host::equivalence) fn wire_content_handler_child_get_target(
    spec: &TraceSpec,
) -> Verdict {
    let input = click_target_from_value(&spec.call);
    let out = get_target_from_event(input);
    let result = serde_json::json!({
        "href": out.href,
        "node": out.node.map(|r| serde_json::json!({
            "left": json_f64(r.left),
            "top": json_f64(r.top),
            "width": json_f64(r.width),
            "height": json_f64(r.height),
        })),
        "principal": out.principal,
    });
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0704 on_mousedown wiring (:141-152): the mousedown
/// link-record handler — the resolved triple is destructured
/// for node ONLY (href/principal are IGNORED), the record
/// delegates to the same-module ports (get_target_from_event
/// Q0702 + send_click_data_to_parent Q0701 — the B406 toggle
/// precedent), and the state writes are UNCONDITIONAL (they
/// follow the possibly-early-returning callee — QUIRK 11; the
/// record fires REGARDLESS of the glance activation). The
/// RESULT is the FINAL state {x, y} (the json_f64 normalization
/// — the integral floats take the INTEGER lexical form); the
/// legs = the dispatch records.
pub(in crate::host::equivalence) fn wire_content_handler_child_on_mousedown(
    spec: &TraceSpec,
) -> Verdict {
    let resolved = click_target_from_value(&spec.call["resolved"]);
    let target = rect_from_value(&spec.call["target"]);
    let client_x: f64 = serde_json::from_value(spec.call["client_x"].clone())
        .expect("the content_handler_child traces carry the client_x fact");
    let client_y: f64 = serde_json::from_value(spec.call["client_y"].clone())
        .expect("the content_handler_child traces carry the client_y fact");
    let zoom: f64 = serde_json::from_value(spec.call["zoom"].clone())
        .expect("the content_handler_child traces carry the zoom fact");
    let state_x: Option<f64> = serde_json::from_value(spec.call["state_x"].clone())
        .expect("the content_handler_child traces carry the state_x fact");
    let state_y: Option<f64> = serde_json::from_value(spec.call["state_y"].clone())
        .expect("the content_handler_child traces carry the state_y fact");
    let mut state = MouseDownState {
        x: state_x,
        y: state_y,
    };
    let facts = MouseDownFacts {
        resolved,
        target,
        client_x,
        client_y,
        zoom,
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    on_mousedown(facts, &mut state, |msg, payload| {
        legs.borrow_mut().push(format!(
            "dispatch:{msg}:{}:{}:{}:{}",
            payload.client_x, payload.client_y, payload.width, payload.height
        ));
    });
    let result = serde_json::json!({
        "x": state.x.map(json_f64),
        "y": state.y.map(json_f64),
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0706 on_keydown wiring (:188-197): the Escape
/// glance-close handler — the gate defaultPrevented || key !==
/// "Escape" is STRICT (case-sensitive: "escape"/"ESCAPE" do NOT
/// fire); the hasFocused fact rides VERBATIM (the host-extracted
/// activeElement !== body identity answer — the B303 precedent;
/// the queue dom=yes flag lies systematically). The message name
/// rides VERBATIM. The unit answer -> the JSON null; the
/// observable = the dispatch legs.
pub(in crate::host::equivalence) fn wire_content_handler_child_on_keydown(
    spec: &TraceSpec,
) -> Verdict {
    let default_prevented: bool = serde_json::from_value(spec.call["default_prevented"].clone())
        .expect("the content_handler_child traces carry the default_prevented fact");
    let key: String = serde_json::from_value(spec.call["key"].clone())
        .expect("the content_handler_child traces carry the key operand");
    let has_focused: bool = serde_json::from_value(spec.call["has_focused"].clone())
        .expect("the content_handler_child traces carry the has_focused fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    on_keydown(default_prevented, &key, has_focused, |msg, payload| {
        legs.borrow_mut()
            .push(format!("dispatch:{msg}:{}", payload.has_focused));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
