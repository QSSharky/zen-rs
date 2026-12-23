// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The WELCOME family wirings — INTEGRATION-126 (the ZenWelcome.mjs
//! family, slice 1 — the DOM/state/navigation cluster: the FOUR thin
//! container getters Q3147/Q3148/Q3149/Q3150 + the state getters
//! Q3151/Q3152 + the navigation pair Q3154/Q3155 + the skip guard
//! Q3185 + the two ambient delegations Q3137/Q3139 + the
//! clearBrowserElements loop Q3136 — TWELVE DONE ports, the
//! thirty-two trace cells) + INTEGRATION-127 (slice 2 — the engines
//! cluster Q3165..Q3170 + createOption Q3143 + the lifecycle trio
//! Q3140/Q3195/Q3197 — TEN DONE ports, the slice-2 cells).
//!
//! The family scout (the entry carries it): the largest UNTOUCHED
//! queue family (26 DONE rows Q3135..Q3199; every larger family is
//! already trace-covered — the js_origin census). The FOUR deferred
//! rows (the b98 stub precedent — «отложено с записью», NO cell
//! rides them): Q3135 fetchAdBlocker + Q3196 unlockWindowSize +
//! Q3199 startZenWelcome (the lib.rs println!-MOCKS — the bodies
//! diverge from the faithful JS; the mock stays untouched, the P4
//! 2026-12-16 user decision) + Q3193 render (the EMPTY body :922 —
//! no Rust port exists; the queue attribution is a NAME COLLISION
//! artifact — it points at wirings/library.rs:789, the ZenLibrary
//! render of ANOTHER family). Q3197 centerWindowOnScreen rides
//! slice 2 (the FAITHFUL port exists — startup.rs:160/222/250; the
//! queue attribution to the lib.rs:78 mock is STALE — the queue is
//! tool-managed, NOT fixed here, recorded only).
//!
//! The leg conventions (the b102-b125 house style — colon-joined,
//! flattened; EVERY seam call rides a leg, and the leg carries what
//! the port ACTUALLY passed — the VERBATIM literal pin):
//! - the DOM lookup rides get_element_by_id:{VERBATIM-id} (the four
//!   getter ids are DISTINCT — the P5b/P5d quirk: the "sidebar"
//!   prefix VARIES per getter, the ids are near-identical but NOT
//!   uniform);
//! - clearBrowserElements rides get_element_by_id:browser ->
//!   get_children:{handle} -> PER CHILD get_element_id:{handle}:
//!   {id} (the ignore-check reads EVERY child id) -> for each
//!   NON-ignored child set_style_display:{handle}:none (the
//!   interleaving is the LOOP order — the legs ride it);
//! - next rides commit:{page}:{content} (the optional commit leg —
//!   ONLY when the page resolved AND the commit seam is callable)
//!   then show:{index}:{direction} (the direction +1 PINNED);
//! - back rides show:{index}:{direction} (the direction -1 PINNED)
//!   ONLY past the INCLUSIVE guard (index <= 0 returns WITHOUT the
//!   show call — the P4d quirk);
//! - getMotion rides read_motion (the zero-argument seam — the
//!   name alone, no value);
//! - parseXUL rides parse_xul_to_fragment:{xul} (the xul string is
//!   DATA forwarded VERBATIM — the leg carries it).
//!
//! The QUIRK class (recorded, NOT fixed):
//! - the back() guard is INCLUSIVE (index 0 ALSO returns — the
//!   pair asymmetry: next has NO guard, P7a);
//! - currentPage: the negative index rides the JS plain-array
//!   property lookup — undefined = None (P1c); out-of-range = None
//!   (P1b); the empty pages = None (P1d);
//! - skip: the Null domain is the ONLY true (Undefined and Addon
//!   both false — the tri-state mirror);
//! - clearBrowserElements: the ignore-list is HOST-PARAM data —
//!   the port pins the guard STRUCTURE, not the contents (the
//!   P6a/P6b param-injection: the SAME list feeds the second
//!   consumer at :402);
//! - content (Q3152): the queue NAME collision (Q0577/Q0640 share
//!   the canonical name `content` — the substantive guards of other
//!   families); this wiring confirms ONLY the ZenWelcome row (the
//!   B134 markup precedent).
//!
//! The witnesses: the EIGHTEEN port-phase test bins (tests/
//! zen_welcome_*.rs — the mirror pins) + the python trace
//! generator (the INDEPENDENT replica of the JS semantics — the
//! expectations; the probe-and-generator cross-check, the b125
//! form). Slice 2 (b127): the engines cluster (Q3165..Q3170) +
//! createOption (Q3143) + the lifecycle trio (Q3140/Q3195/Q3197).
// ================================================================

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::welcome::startup::{
    center_window_on_paint, center_window_on_screen, initialize_zen_welcome, lock_window_size,
    CenterRegistration, CenterResult, InitializeInput, InitializeResult, ScreenMetrics,
    StyleProperty,
};
use crate::zen::welcome::welcome_ops::{
    back, back_button, buttons_container, clear_browser_elements, clone_engine, content,
    content_container, create_option, current_page, get_default_engine, get_engine_by_name,
    get_engines, get_motion, init_specific_engine, next, parse_xul, set_default_engine, skip,
    text_container, AdBlockerState, ClonedEngine, EngineFields, OptionArgs, OptionNode,
    OptionRender,
};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::rc::Rc;

/// The string fact read (the panic form — the trace carries it).
fn f_str(call: &Value, key: &str) -> String {
    call.get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("the trace carries the string fact {key}"))
        .to_string()
}

fn f_u64(call: &Value, key: &str) -> u64 {
    call[key]
        .as_u64()
        .unwrap_or_else(|| panic!("the trace carries the u64 fact {key}"))
}

fn f_i32(call: &Value, key: &str) -> i32 {
    call[key]
        .as_i64()
        .and_then(|v| i32::try_from(v).ok())
        .unwrap_or_else(|| panic!("the trace carries the i32 fact {key}"))
}

fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .unwrap_or_else(|| panic!("the trace carries the bool fact {key}"))
}

/// The u64-array fact read (the pages / children form).
fn f_u64_array(call: &Value, key: &str) -> Vec<u64> {
    call[key]
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the u64 array {key}"))
        .iter()
        .map(|v| {
            v.as_u64()
                .unwrap_or_else(|| panic!("the trace {key} array carries u64"))
        })
        .collect()
}

/// The string-array fact read (the ignore-list form).
fn f_str_array(call: &Value, key: &str) -> Vec<String> {
    call[key]
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the string array {key}"))
        .iter()
        .map(|v| {
            v.as_str()
                .unwrap_or_else(|| panic!("the trace {key} array carries strings"))
                .to_string()
        })
        .collect()
}

// ================================================================
// the wire functions (the 12 ports — the trace-family order)
// ================================================================

/// The Q3147 textContainer wiring — the sidebar-content container
/// getter (the ONE-expression delegation `document.getElementById
/// ("zen-welcome-page-sidebar-content")` — the VERBATIM id rides
/// the leg; the handle flows back UNCHANGED — the port never
/// fabricates, P2b).
pub(in crate::host::equivalence) fn wire_welcome_text_container(spec: &TraceSpec) -> Verdict {
    let handle = f_u64(&spec.call, "handle");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = text_container({
        let l = legs.clone();
        move |id: &str| {
            l.borrow_mut().push(format!("get_element_by_id:{}", id));
            handle
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3148 contentContainer wiring — the content container
/// getter (the id "zen-welcome-page-content" — NO "sidebar" prefix,
/// the P5b quirk: the ids are near-identical but DISTINCT).
pub(in crate::host::equivalence) fn wire_welcome_content_container(spec: &TraceSpec) -> Verdict {
    let handle = f_u64(&spec.call, "handle");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = content_container({
        let l = legs.clone();
        move |id: &str| {
            l.borrow_mut().push(format!("get_element_by_id:{}", id));
            handle
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3149 buttonsContainer wiring — the sidebar-buttons container
/// getter (the id "zen-welcome-page-sidebar-buttons" — the "sidebar"
/// prefix PRESENT here, P5b).
pub(in crate::host::equivalence) fn wire_welcome_buttons_container(spec: &TraceSpec) -> Verdict {
    let handle = f_u64(&spec.call, "handle");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = buttons_container({
        let l = legs.clone();
        move |id: &str| {
            l.borrow_mut().push(format!("get_element_by_id:{}", id));
            handle
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3150 backButton wiring — the back-button getter (the id
/// "zen-welcome-back" — NO "page-" infix, the shortest id of the
/// family, P5b; the consumer: the init() click listener :275).
pub(in crate::host::equivalence) fn wire_welcome_back_button(spec: &TraceSpec) -> Verdict {
    let handle = f_u64(&spec.call, "handle");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = back_button({
        let l = legs.clone();
        move |id: &str| {
            l.borrow_mut().push(format!("get_element_by_id:{}", id));
            handle
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3151 currentPage wiring — the current-page getter (the
/// ONE-expression lookup `this.pages[this.index]` — the fields are
/// host state passed as DATA). The JS array semantics PINNED: the
/// negative index rides the plain property lookup — undefined =
/// None (P1c); out-of-range = None (P1b); the empty pages = None
/// (P1d). No seam — the pure array read.
pub(in crate::host::equivalence) fn wire_welcome_current_page(spec: &TraceSpec) -> Verdict {
    let pages = f_u64_array(&spec.call, "pages");
    let index = f_i32(&spec.call, "index");
    let result = current_page(&pages, index);
    let observed = legs_empty();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            match result {
                Some(handle) => Value::from(handle),
                None => Value::Null,
            },
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3152 content wiring — the content-field getter (the
/// ONE-expression pass-through `return this.content` — the field is
/// host state, the handle flows back UNCHANGED, P2a; opaque data,
/// P2b). The queue NAME collision (Q0577/Q0640) — this wiring
/// confirms ONLY the ZenWelcome row (the B134 markup precedent).
pub(in crate::host::equivalence) fn wire_welcome_content(spec: &TraceSpec) -> Verdict {
    let content_field = f_u64(&spec.call, "content_field");
    let result = content(content_field);
    let observed = legs_empty();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3154 next wiring — the page ADVANCE (TWO effects in the
/// FIXED order, P3a/P3d): (1) the OPTIONAL commit — `this.currentPage
/// ?.commit?.(this.content)` — the double optional chain: the
/// resolved page AND the callable commit seam — when EITHER is
/// absent the commit is SKIPPED (P3b/P3c) but the flow CONTINUES;
/// (2) `this.show(this.index + 1, 1)` — the show seam with the
/// direction +1 PINNED (P3e). NO guard in next (the back() guard is
/// the pair asymmetry, P7a).
pub(in crate::host::equivalence) fn wire_welcome_next(spec: &TraceSpec) -> Verdict {
    let pages = f_u64_array(&spec.call, "pages");
    let index = f_i32(&spec.call, "index");
    let content_field = f_u64(&spec.call, "content_field");
    let commit_enabled = f_bool(&spec.call, "commit");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let commit_closure = {
        let l = legs.clone();
        move |page: u64, content: u64| {
            l.borrow_mut().push(format!("commit:{}:{}", page, content));
        }
    };
    next(
        &pages,
        index,
        content_field,
        if commit_enabled {
            Some(&commit_closure)
        } else {
            None
        },
        {
            let l = legs.clone();
            move |new_index: i32, direction: i32| {
                l.borrow_mut()
                    .push(format!("show:{}:{}", new_index, direction));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3155 back wiring — the page BACK (the GUARD `this.index
/// <= 0` returns WITHOUT the show call — the INCLUSIVE guard quirk
/// P4d: index 0 ALSO returns, not just negative; otherwise
/// `this.show(this.index - 1, -1)` — the direction -1 PINNED, P4e).
pub(in crate::host::equivalence) fn wire_welcome_back(spec: &TraceSpec) -> Verdict {
    let index = f_i32(&spec.call, "index");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    back(index, {
        let l = legs.clone();
        move |new_index: i32, direction: i32| {
            l.borrow_mut()
                .push(format!("show:{}:{}", new_index, direction));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3185 skip wiring — the block-ads card skip guard (the
/// tri-state mirror: the Null domain is the ONLY true — `undefined`
/// and the addon both false; the cached-getter guard `:44`).
pub(in crate::host::equivalence) fn wire_welcome_skip(spec: &TraceSpec) -> Verdict {
    let state = match f_str(&spec.call, "ad_blocker").as_str() {
        "undefined" => AdBlockerState::Undefined,
        "null" => AdBlockerState::Null,
        "addon" => AdBlockerState::Addon,
        other => panic!("the trace ad_blocker is one of undefined/null/addon (got {other})"),
    };
    let result = skip(state);
    let observed = legs_empty();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3137 getMotion wiring — the motion-object getter (the
/// ONE-expression delegation `return gZenUIManager.motion` — the
/// ambient property read is the seam; the handle flows back
/// UNCHANGED, P2b; the zero-argument seam rides the name-alone leg
/// read_motion). The consumer: the animate delegation (:74 — Q3138
/// DEFERRED).
pub(in crate::host::equivalence) fn wire_welcome_get_motion(spec: &TraceSpec) -> Verdict {
    let handle = f_u64(&spec.call, "motion_handle");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = get_motion({
        let l = legs.clone();
        move || {
            l.borrow_mut().push("read_motion".to_string());
            handle
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3139 parseXUL wiring — the XUL parser wrapper (the
/// ONE-expression delegation `window.MozXULElement.parseXULTo
/// Fragment(xul)` — the ambient FFI is the seam; the xul string is
/// DATA forwarded VERBATIM (P5b — never interpreted in-port); the
/// fragment handle flows back; the consumer at :103 feeds
/// appendChild — P6d).
pub(in crate::host::equivalence) fn wire_welcome_parse_xul(spec: &TraceSpec) -> Verdict {
    let xul = f_str(&spec.call, "xul");
    let fragment_handle = f_u64(&spec.call, "fragment_handle");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = parse_xul(xul.clone(), {
        let l = legs.clone();
        move |passed: String| {
            l.borrow_mut()
                .push(format!("parse_xul_to_fragment:{}", passed));
            fragment_handle
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3136 clearBrowserElements wiring — the browser-elements
/// clear (the LOOP over `document.getElementById("browser")`
/// children — the VERBATIM "browser" id, P1a — with the
/// skip-guard `kZenElementsToIgnore.includes(element.id)` ->
/// continue, P1b, then `element.style.display = "none"` — the
/// VERBATIM literal, P1d). The ignore-list is HOST-PARAM data —
/// the port pins the guard STRUCTURE, not the contents (the
/// P6a/P6b param-injection: the SAME list feeds the second
/// consumer at :402). The empty edges: empty children -> only the
/// lookup (P1e); empty ignore-list -> ALL hidden (P1f). The stub
/// METHOD in welcome lib.rs (:63 — the println mock) is NOT
/// touched (the B128 default; the free-fn mirror rides).
pub(in crate::host::equivalence) fn wire_welcome_clear_browser_elements(
    spec: &TraceSpec,
) -> Verdict {
    let browser = f_u64(&spec.call, "browser_handle");
    let children: Vec<(u64, String)> = spec.call["children"]
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the children array"))
        .iter()
        .map(|c| {
            let handle = c
                .get("handle")
                .and_then(Value::as_u64)
                .unwrap_or_else(|| panic!("the trace children carry the handle"));
            let id = c
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_else(|| panic!("the trace children carry the id"))
                .to_string();
            (handle, id)
        })
        .collect();
    let ignore_list = f_str_array(&spec.call, "ignore_list");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let child_handles: Vec<u64> = children.iter().map(|(h, _)| *h).collect();
    clear_browser_elements(
        {
            let l = legs.clone();
            move |id: &str| {
                l.borrow_mut().push(format!("get_element_by_id:{}", id));
                browser
            }
        },
        {
            let l = legs.clone();
            move |_browser: u64| {
                l.borrow_mut().push(format!("get_children:{}", _browser));
                child_handles.clone()
            }
        },
        {
            let l = legs.clone();
            move |handle: u64| {
                let id = children
                    .iter()
                    .find(|(h, _)| *h == handle)
                    .map(|(_, id)| id.clone())
                    .unwrap_or_else(|| panic!("the trace children table carries the handle"));
                l.borrow_mut()
                    .push(format!("get_element_id:{}:{}", handle, id));
                id
            }
        },
        &ignore_list,
        {
            let l = legs.clone();
            move |handle: u64, value: String| {
                l.borrow_mut()
                    .push(format!("set_style_display:{}:{}", handle, value));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The empty-leg form (the seam-free ports — the observable is the
/// result alone; the legs compare against the empty table — the
/// b114 zero-leg precedent).
fn legs_empty() -> Vec<String> {
    Vec::new()
}

// ================================================================
// the SLICE 2 helpers (the engines cluster + createOption + the
// lifecycle trio — INTEGRATION-127)
// ================================================================

/// The (handle, name) engine-pair array read (the get_engines /
/// get_engine_by_name / get_default_engine call form — the B138
/// pages-slice precedent: the host state rides as DATA).
fn f_engine_pairs(call: &Value, key: &str) -> Vec<(u64, String)> {
    call[key]
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the engine array {key}"))
        .iter()
        .map(|pair| {
            let arr = pair
                .as_array()
                .unwrap_or_else(|| panic!("the trace {key} rows are [handle, name] pairs"));
            let handle = arr[0]
                .as_u64()
                .unwrap_or_else(|| panic!("the trace {key} row handle is a u64"));
            let name = arr[1]
                .as_str()
                .unwrap_or_else(|| panic!("the trace {key} row name is a string"))
                .to_string();
            (handle, name)
        })
        .collect()
}

/// The f64 fact read (the lockWindowSize / screen-metrics form).
fn f_f64(call: &Value, key: &str) -> f64 {
    call[key]
        .as_f64()
        .unwrap_or_else(|| panic!("the trace carries the f64 fact {key}"))
}

/// The Option<String> read (null OR absent -> None — the _name /
/// l10n / text mirrors; the host supplies the facts).
fn f_opt_str(call: &Value, key: &str) -> Option<String> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_str()
                .unwrap_or_else(|| panic!("the trace carries the optional string {key}"))
                .to_string(),
        ),
    }
}

/// The Option<bool> read (null OR absent -> None — the checked
/// mirror; the !!-coercion input).
fn f_opt_bool(call: &Value, key: &str) -> Option<bool> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_bool()
                .unwrap_or_else(|| panic!("the trace carries the optional bool {key}")),
        ),
    }
}

/// The Option<u64> read (null OR absent -> None — the extra
/// mirror; the B238 u64 precedent).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_u64()
                .unwrap_or_else(|| panic!("the trace carries the optional u64 {key}")),
        ),
    }
}

/// The u64-array read with the EMPTY-allowed form (the fail_on
/// list — the empty table is a VALID scenario, not a miss).
fn f_u64_array_or_empty(call: &Value, key: &str) -> Vec<u64> {
    match call.get(key) {
        None | Some(Value::Null) => Vec::new(),
        Some(v) => v
            .as_array()
            .unwrap_or_else(|| panic!("the trace carries the u64 array {key}"))
            .iter()
            .map(|x| {
                x.as_u64()
                    .unwrap_or_else(|| panic!("the trace {key} array carries u64"))
            })
            .collect(),
    }
}

/// The EngineFields carrier from the call's `fields` object (the
/// clone_engine input — every field OPTIONAL: null/absent -> None,
/// the undefined-domain mirror).
fn engine_fields_from_value(v: &Value) -> EngineFields {
    EngineFields {
        name: v.get("name").and_then(Value::as_str).map(String::from),
        alias: v.get("alias").and_then(Value::as_str).map(String::from),
        icon_uri: v.get("icon_uri").and_then(Value::as_str).map(String::from),
        hidden: v.get("hidden").and_then(Value::as_bool),
    }
}

/// The ClonedEngine carrier from the call's `cloned` object (the
/// set_default_engine input — the four loop keys + the
/// original_engine back-reference handle).
fn cloned_from_value(v: &Value) -> ClonedEngine {
    ClonedEngine {
        name: v.get("name").and_then(Value::as_str).map(String::from),
        alias: v.get("alias").and_then(Value::as_str).map(String::from),
        icon_uri: v.get("icon_uri").and_then(Value::as_str).map(String::from),
        hidden: v.get("hidden").and_then(Value::as_bool),
        original_engine: v
            .get("original_engine")
            .and_then(Value::as_u64)
            .unwrap_or_else(|| panic!("the trace cloned object carries original_engine")),
    }
}

/// The ClonedEngine -> Value (the snake_case field names; the
/// Option fields ride null — the undefined-domain mirror).
fn cloned_to_value(c: &ClonedEngine) -> Value {
    json!({
        "name": c.name,
        "alias": c.alias,
        "icon_uri": c.icon_uri,
        "hidden": c.hidden,
        "original_engine": c.original_engine,
    })
}

/// The OptionNode tree -> Value (the recursion — the Element /
/// Extra / Text three-form; the attrs ride the INSERTION-order
/// pair array — the JSON object order is NOT guaranteed).
fn option_node_to_value(n: &OptionNode) -> Value {
    match n {
        OptionNode::Element {
            tag,
            attrs,
            children,
        } => json!({
            "element": {
                "tag": tag,
                "attrs": attrs.iter().map(|(name, value)| json!([name, value])).collect::<Vec<_>>(),
                "children": children.iter().map(option_node_to_value).collect::<Vec<_>>(),
            }
        }),
        OptionNode::Extra(handle) => json!({ "extra": handle }),
        OptionNode::Text(text) => json!({ "text": text }),
    }
}

/// The OptionRender -> Value (the node tree + the checked
/// sibling-field form — the B344 disabled precedent).
fn option_render_to_value(r: &OptionRender) -> Value {
    json!({
        "node": option_node_to_value(&r.node),
        "checked": r.checked,
    })
}

/// The InitializeResult -> Value (the eight-field form).
fn initialize_result_to_value(r: &InitializeResult) -> Value {
    json!({
        "stage_attribute_set": r.stage_attribute_set,
        "errored_missing_browser": r.errored_missing_browser,
        "fragment_parsed": r.fragment_parsed,
        "fragment_appended": r.fragment_appended,
        "errored_missing_video": r.errored_missing_video,
        "video_play_called": r.video_play_called,
        "play_rejection_swallowed": r.play_rejection_swallowed,
        "ftl_inserted": r.ftl_inserted,
    })
}

/// The StyleProperty array -> Value (the name/value/priority
/// rows — the setProperty call order).
fn style_properties_to_value(props: &[StyleProperty]) -> Value {
    Value::Array(
        props
            .iter()
            .map(|p| {
                json!({
                    "name": p.name,
                    "value": p.value,
                    "priority": p.priority,
                })
            })
            .collect(),
    )
}

/// The CenterRegistration + CenterResult -> Value (the registration
/// record + the handler outcome — the MozAfterPaint listener form).
fn center_to_value(reg: &CenterRegistration, r: &CenterResult) -> Value {
    json!({
        "registration": {
            "event": reg.event,
            "once": reg.once,
        },
        "width": json_f64(r.width),
        "height": json_f64(r.height),
        "resize_called": r.resize_called,
        "focus_called": r.focus_called,
        "rollup_all_popups_called": r.rollup_all_popups_called,
        "moved_to": [json_f64(r.moved_to.0), json_f64(r.moved_to.1)],
        "size_lock": style_properties_to_value(&r.size_lock),
    })
}

/// The ScreenMetrics from the call's `screen` object.
fn screen_from_value(v: &Value) -> ScreenMetrics {
    ScreenMetrics {
        avail_width: v
            .get("avail_width")
            .and_then(Value::as_f64)
            .unwrap_or_else(|| panic!("the trace screen carries avail_width")),
        avail_height: v
            .get("avail_height")
            .and_then(Value::as_f64)
            .unwrap_or_else(|| panic!("the trace screen carries avail_height")),
        avail_left: v
            .get("avail_left")
            .and_then(Value::as_f64)
            .unwrap_or_else(|| panic!("the trace screen carries avail_left")),
        avail_top: v
            .get("avail_top")
            .and_then(Value::as_f64)
            .unwrap_or_else(|| panic!("the trace screen carries avail_top")),
    }
}

// ================================================================
// the SLICE 2 wire functions (the 10 ports — the trace-family
// order: engines cluster, createOption, lifecycle trio)
// ================================================================

/// The Q3165 getEngines wiring — the engine-list reader (the
/// filter EXCLUDING the names containing the VERBATIM literals
/// "wikipedia" OR "ebay" — substring match, CASE-INSENSITIVE
/// (toLowerCase FIRST); the order PRESERVED (P1e); the empty list
/// -> empty result (P1f); the "wikipeia" typo KEPT (P1d); the
/// "amazon-wikipedia-search" substring EXCLUDED (P1c)). The
/// handles are opaque — the name is the ONLY inspected domain
/// (P5b). The UNICODE caveat (P6d): the pinned domain is ASCII.
pub(in crate::host::equivalence) fn wire_welcome_get_engines(spec: &TraceSpec) -> Verdict {
    let engines = f_engine_pairs(&spec.call, "engines");
    let result = get_engines(&engines);
    let observed = legs_empty();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            Value::Array(result.iter().map(|h| Value::from(*h)).collect()),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3166 initSpecificEngine wiring — the engine initialiser
/// (the LOOP with the PER-ENGINE try/catch isolation P2b: the
/// clone seam Result — Ok -> the push seam; Err -> the log_error
/// seam (the exception travels AS DATA — P5c) and the loop
/// CONTINUES; the empty input -> no effects P2d). The clone seam
/// legs ride clone:{handle}; the push seam rides push:{cloned};
/// the error seam rides log_error:{message}. The cloned handle
/// convention: handle * 10 + 1 (the deterministic wire form — the
/// trace pins it).
pub(in crate::host::equivalence) fn wire_welcome_init_specific_engine(spec: &TraceSpec) -> Verdict {
    let engines = f_u64_array(&spec.call, "engines");
    let fail_on = f_u64_array_or_empty(&spec.call, "fail_on");
    let error_message = f_str(&spec.call, "error_message");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    init_specific_engine(
        &engines,
        {
            let l = legs.clone();
            let fail = fail_on.clone();
            let msg = error_message.clone();
            move |handle: u64| -> Result<u64, String> {
                l.borrow_mut().push(format!("clone:{}", handle));
                if fail.contains(&handle) {
                    Err(msg.clone())
                } else {
                    Ok(handle * 10 + 1)
                }
            }
        },
        {
            let l = legs.clone();
            move |cloned: u64| {
                l.borrow_mut().push(format!("push:{}", cloned));
            }
        },
        {
            let l = legs.clone();
            move |message: String| {
                l.borrow_mut().push(format!("log_error:{}", message));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3167 getEngineByName wiring — the exact-name reader (the
/// find with EXACT case-SENSITIVE equality — "google" does NOT
/// find "Google" P3b; "wiki" does NOT substring-match P3c; FIRST
/// match wins P3d; no match -> None P3e). The FAMILY CONTRAST
/// (P6a): the sibling get_engines is substring + case-INSENSITIVE.
pub(in crate::host::equivalence) fn wire_welcome_get_engine_by_name(spec: &TraceSpec) -> Verdict {
    let engines = f_engine_pairs(&spec.call, "engines");
    let a_name = f_str(&spec.call, "a_name");
    let result = get_engine_by_name(&engines, &a_name);
    let observed = legs_empty();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            match result {
                Some(handle) => Value::from(handle),
                None => Value::Null,
            },
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3168 _cloneEngine wiring — the field-copy clone (the
/// loop over the FOUR VERBATIM keys ["name", "alias", "_iconURI",
/// "hidden"] assigns each to the fresh empty object; then
/// clonedObj.originalEngine = aEngine — the BACK-REFERENCE
/// identity). The QUIRKS (probe b330 C1-C8): extra source fields
/// are NEVER copied (C2); a missing source field still CREATES
/// the key with undefined (C4/C7 — the Option::None mirror);
/// hidden copied WITHOUT coercion (C1); the four loop keys FIRST,
/// originalEngine LAST (C8). The leading-_ private convention
/// DROPPED (B171 — the wire key icon_uri mirrors _iconURI).
pub(in crate::host::equivalence) fn wire_welcome_clone_engine(spec: &TraceSpec) -> Verdict {
    let engine = f_u64(&spec.call, "engine_handle");
    let fields = engine_fields_from_value(&spec.call["fields"]);
    let result = clone_engine(engine, &fields);
    let observed = legs_empty();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, cloned_to_value(&result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3169 getDefaultEngine wiring — the ASYNC host-resolved
/// form (the await lazy.SearchService.getDefault() leg is
/// host-side — the seam carries the resolved default object's
/// _name field; None = the _name field missing/undefined — D3).
/// The QUIRK (:519): the field read is engineName._name — NOT
/// .name (D3); the lookup rides the DONE sibling get_engine_by_name
/// (EXACT case-sensitive — D4: "google" does NOT find "Google").
pub(in crate::host::equivalence) fn wire_welcome_get_default_engine(spec: &TraceSpec) -> Verdict {
    let engines = f_engine_pairs(&spec.call, "engines");
    let default_engine_name = f_opt_str(&spec.call, "default_engine_name");
    let result = get_default_engine(&engines, default_engine_name.as_deref());
    let observed = legs_empty();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            match result {
                Some(handle) => Value::from(handle),
                None => Value::Null,
            },
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3170 setDefaultEngine wiring — the ASYNC host-resolved
/// form (the await + the CHANGE_REASON.USER enum member are
/// host-side). The QUIRK (:524): the argument is
/// engine.originalEngine — the ORIGINAL handle (the clone_engine
/// back-reference), NOT the clone itself (probe E1); an engine
/// NOT produced by clone_engine carries no originalEngine — the
/// host maps the missing field to handle 0 (the falsy convention,
/// E4). The seam is called EXACTLY ONCE (E3 — the leg count pins
/// it). The leg: set_default:{original_engine}.
pub(in crate::host::equivalence) fn wire_welcome_set_default_engine(spec: &TraceSpec) -> Verdict {
    let cloned = cloned_from_value(&spec.call["cloned"]);
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    set_default_engine(&cloned, {
        let l = legs.clone();
        move |handle: u64| {
            l.borrow_mut().push(format!("set_default:{}", handle));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3143 createOption wiring — the welcome-page option
/// builder (the label tree: the label (class VERBATIM + the for
/// attr) with the children IN APPEND ORDER [input, radio-span,
/// (extra), label-span]). The legs: (1) the input PROPS
/// type/id/name (reflected attrs; the assignment ORDER is the
/// mirror) + the checked PROP (the dirty flag — the sibling
/// field, the B344 disabled precedent; the !!-coercion None ->
/// false — CO2/CO3); (2) the radio span (class VERBATIM "zen-
/// welcome-option-radio no-squircles"); (3) the extra child ONLY
/// when TRUTHY (the opaque handle — CO4/CO5); (4) the label span
/// (class VERBATIM "zen-welcome-option-label") with the l10n leg
/// (the data-l10n-id attr — setAttributes SETS exactly that
/// attribute) when l10n is TRUTHY (the EMPTY string is FALSY —
/// the B344 FC6 family, CO7), else the textContent leg (the None
/// -> empty QUIRK, CO9). The id rides BOTH the label for-attr AND
/// the input id-prop (CO1/CO2). Probe b414 CO1-CO10.
pub(in crate::host::equivalence) fn wire_welcome_create_option(spec: &TraceSpec) -> Verdict {
    let id = f_str(&spec.call, "id");
    let group = f_str(&spec.call, "group");
    let checked = f_opt_bool(&spec.call, "checked");
    let l10n = f_opt_str(&spec.call, "l10n");
    let text = f_opt_str(&spec.call, "text");
    let extra = f_opt_u64(&spec.call, "extra");
    let args = OptionArgs {
        id: &id,
        group: &group,
        checked,
        l10n: l10n.as_deref(),
        text: text.as_deref(),
        extra,
    };
    let result = create_option(&args);
    let observed = legs_empty();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, option_render_to_value(&result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3140 initializeZenWelcome wiring — the stage attribute
/// (always first), the XUL fragment parse+append into #browser
/// (the receiver-before-argument evaluation order: a null browser
/// throws BEFORE parseXUL runs), the video play with the empty
/// catch, the three FTL insertions (the VERBATIM paths). The
/// TypeError legs are RECORDED as data (JS has no catch — the
/// error is unhandled there; recorded here, not fixed).
pub(in crate::host::equivalence) fn wire_welcome_initialize_zen_welcome(
    spec: &TraceSpec,
) -> Verdict {
    let input = InitializeInput {
        browser_present: f_bool(&spec.call, "browser_present"),
        video_present: f_bool(&spec.call, "video_present"),
        video_play_rejects: f_bool(&spec.call, "video_play_rejects"),
    };
    let result = initialize_zen_welcome(&input);
    let observed = legs_empty();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, initialize_result_to_value(&result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3195 lockWindowSize wiring — the four setProperty calls
/// (min/max-width from width, min/max-height from height, all
/// "important"; the `${value}px` template-literal
/// stringification). The lib.rs MOCK passed width for all four
/// (the fidelity bug recorded in FINDINGS — the mock stays
/// untouched; the FAITHFUL startup.rs port rides the traces).
pub(in crate::host::equivalence) fn wire_welcome_lock_window_size(spec: &TraceSpec) -> Verdict {
    let width = f_f64(&spec.call, "width");
    let height = f_f64(&spec.call, "height");
    let result = lock_window_size(width, height);
    let observed = legs_empty();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, style_properties_to_value(&result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3197 centerWindowOnScreen wiring — the one-shot
/// MozAfterPaint listener registration (the center_window_on_screen
/// record) + the handler body run (center_window_on_paint — the
/// Math.min clamp, resizeTo, focus, the XPCOM rollup, the
/// centered moveTo, the lockWindowSize outcome). The queue
/// attribution to the lib.rs:78 mock is STALE (the faithful port
/// is startup.rs:160/222 — recorded, the queue is tool-managed).
/// The NaN-screen leg is UNTRACEABLE (the trace format carries no
/// NaN — the js_min pin rides the port-phase tests; documented,
/// NO cell rides it).
pub(in crate::host::equivalence) fn wire_welcome_center_window_on_screen(
    spec: &TraceSpec,
) -> Verdict {
    let registration = center_window_on_screen();
    let screen = screen_from_value(&spec.call["screen"]);
    let result = center_window_on_paint(&screen);
    let observed = legs_empty();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            center_to_value(&registration, &result),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
