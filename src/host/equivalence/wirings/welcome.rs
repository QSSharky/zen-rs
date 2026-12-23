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
//! thirty-two trace cells).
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

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::welcome::welcome_ops::{
    back, back_button, buttons_container, clear_browser_elements, content, content_container,
    current_page, get_motion, next, parse_xul, skip, text_container, AdBlockerState,
};
use serde_json::Value;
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
