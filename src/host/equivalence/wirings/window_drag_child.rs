// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The WINDOW-DRAG CHILD family wirings — INTEGRATION-192
//! (the TWO real DONE queue rows over
//! ZenWindowDragChild.sys.mjs: screenPoint Q3202 :92-98 +
//! isSelectableText Q3210 :264-270 — child.rs :185/:211, the
//! B358 actor pair).
//!
//! SCOPE NOTE (recorded, NOT a gap): the family's other THREE
//! DONE rows — handleEvent Q3200 / dragRegionHeight Q3201 /
//! reset Q3206 — point at the SCAFFOLDING mock methods
//! (child.rs :29/:39/:146) which the B178 precedent keeps
//! UNTOUCHED; the mocks are NOT faithful to the JS (handle_event
//! lacks the isTrusted guard :64-66; drag_region_height lacks
//! the [0, 100] clamp :88; reset lacks the gesture-listener leg
//! :207 whose owners Q3207/Q3208 are NOT_STARTED). The b358
//! precedent already excluded the sibling Q3205 onMouseUp the
//! same way (FINDINGS B358) — the three rows stay an
//! intentional remainder of this batch.
//!
//! The SCREEN-POINT cell: the dpr (host-extracted
//! contentWindow.devicePixelRatio) scales the raw event
//! coordinates, and each axis rounds with the JS Math.round
//! semantics — floor(x + 0.5), NOT the Rust half-away-from-zero
//! (QUIRK recorded NOT fixed: at -0.5 the JS answers -0 and the
//! i64 carrier hides it to 0). The SELECTABLE-TEXT cell: the
//! JS short-circuit — with NO parent the seam NEVER runs (zero
//! calls); Some(0) is a REAL handle (the port never confuses it
//! with None); the user-select comparison is STRICT against the
//! VERBATIM lowercase "none" (case-sensitive). Witness: the
//! TWO family bins zen_window_drag_screen_point_tests (P1-P10)
//! and zen_window_drag_is_selectable_text_tests (I1-I10) — the
//! bins ARE the contract table; the purity/reference probes stay
//! witness-only.

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::window_drag::{is_selectable_text, screen_point};
use serde_json::Value;
use std::cell::RefCell;

/// The file-local f64 reader (the dpr + coordinate fields; the
/// house f_* pattern — a module-private DUPLICATE of the home
/// name, not a new unique).
fn f_f64(call: &Value, key: &str) -> f64 {
    call[key]
        .as_f64()
        .expect("the window-drag trace carries the f64 field")
}

/// The file-local optional-u64 reader (null OR absent -> None —
/// the parent handle slot; the house f_* pattern — a
/// module-private DUPLICATE of the home name).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(value) => Some(
            value
                .as_u64()
                .expect("the window-drag trace carries the u64 field"),
        ),
    }
}

/// The file-local string reader (the seam's user-select answer;
/// the house f_* pattern — a module-private DUPLICATE of the
/// home name).
fn f_str(call: &Value, key: &str) -> String {
    call[key]
        .as_str()
        .expect("the window-drag trace carries the string field")
        .to_string()
}

// ================================================================
// The screen-point cell (Q3202)
// ================================================================

/// The Q3202 screen_point wiring — the dpr-scaled rounded screen
/// point (:92-98): both axes ride the floor(x + 0.5) JS rounding
/// leg; the port is PURE (the legs stay empty); the i64 carrier
/// hides the JS signed zero.
pub(in crate::host::equivalence) fn wire_window_drag_screen_point(spec: &TraceSpec) -> Verdict {
    let dpr = f_f64(&spec.call, "dpr");
    let screen_x = f_f64(&spec.call, "screen_x");
    let screen_y = f_f64(&spec.call, "screen_y");
    let out = screen_point(dpr, screen_x, screen_y);
    let result = serde_json::json!({
        "screen_x": out.screen_x,
        "screen_y": out.screen_y,
    });
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ================================================================
// The selectable-text cell (Q3210)
// ================================================================

/// The Q3210 is_selectable_text wiring — the short-circuit
/// predicate (:264-270): the parent handle rides (None -> the
/// seam NEVER runs, zero calls; Some(0) is a REAL handle); the
/// seam answer rides the trace fixture (user_select) and the
/// handle witness rides the legs (seam:handle).
pub(in crate::host::equivalence) fn wire_window_drag_is_selectable_text(
    spec: &TraceSpec,
) -> Verdict {
    let parent = f_opt_u64(&spec.call, "parent");
    let user_select = f_str(&spec.call, "user_select");
    let legs = RefCell::new(Vec::<String>::new());
    let selectable = is_selectable_text(parent, |handle| {
        legs.borrow_mut().push(format!("seam:{handle}"));
        user_select.clone()
    });
    let observed = legs.borrow().clone();
    let seam_calls = observed.len() as u64;
    let result = serde_json::json!({
        "selectable": selectable,
        "seam_calls": seam_calls,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
