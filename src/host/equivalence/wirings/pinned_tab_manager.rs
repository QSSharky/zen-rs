// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The PINNED-TAB-MANAGER family wirings — INTEGRATION-156 (slice 1:
//! the ZenPinnedTabManager.mjs B234 handler cluster — the SIX DONE
//! ports Q2991/Q2998/Q3025/Q3027/Q3028/Q3032, 24 trace cells) +
//! INTEGRATION-157 (slice 2: the manager free functions + the
//! listener + the events pair — the NINE DONE ports Q2990/Q2995/
//! Q2997/Q3003/Q3004/Q3029/Q2988/Q2996/Q3007, 42 trace cells). The
//! family spans 19 DONE rows — slice 2 CLOSES it: 15 wired + the
//! 4 deferred stub rows WITH RECORD (the b98 precedent).
//!
//! The leg conventions (the b234 bin reference_* ground truth —
//! colon-joined, flattened; EVERY seam call rides a leg): the
//! dispatch leg «dispatch:{tab}:{EVENT}» — the CustomEvent name
//! (the VERBATIM «ZenTabIconChanged» / «ZenTabLabelChanged» ride
//! the port side through the seam; the bubbles/detail construction
//! is host-side); the attribute legs «hasAttr:{tab}:{KEY}» /
//! «removeAttr:{tab}:{KEY}» / «removeProp:{tab}:{KEY}»; the
//! delegation legs «setIcon:{tab}:{url|null}» (the Q2992 seam —
//! the null url renders the literal «null») and
//! «closeTabShortcut:{event}:{tab}:{pref}» (the Q3010 seam — the
//! options object flattened to the closeIfPending bool); the pref
//! leg «getBoolPref:{KEY}» (the VERBATIM key
//! «zen.pinned-tab-manager.wheel-close-if-pending»); the indicator
//! legs «removeIndicator:{el}» / «createElement:{tag}» /
//! «setId:{el}:{ID}» / «appendChild:{el}».
//!
//! The result encodings: the five void ports ride null; the
//! dragIndicator getter (Q3028) rides the element handle (u64 —
//! the cached element returns UNCHANGED with zero legs, the fresh
//! ladder returns the new handle).
//!
//! The host-side facts (documented, no legs): the `url = null`
//! default of onTabIconChanged; the `hideIndicator = true` default
//! of removeTabContainersDragoverClass + the `_dragIndicator =
//! null` state reset; the async Promise wrapper of _onTabClick
//! (the B224 sync-port convention); the `e.target?.closest("tab")`
//! optional-chain read of _onTabClick (the tab Option input).
//!
//! The DEFERRED rows WITH RECORD (the b98 stub precedent): Q2992
//! setEssentialTabIcon (the println! stub), Q3005 resetPinnedTab
//! (the observer.emit stub), Q3006 replacePinnedUrlWithCurrent
//! (the println! stub), Q3030 canEssentialBeAdded (the placeholder
//! container_tab_id + the attribute-source divergence) — they ride
//! the b156 entry, NOT traces.
//!
//! The SLICE-2 leg conventions (the b157 bins + the b198/b234 probe
//! ground truth): the log payload rides the emitted-ARRAY result
//! (the «emit» leg — EXACTLY once per call; the guard-off rides
//! null + zero legs — the window_sync_log precedent); the
//! getTabState order legs «get» -> «parse» (the probe P3
//! get-before-parse witness); the mouse legs «accel:{event}» /
//! «sublabel:{tab}:false» (the VERBATIM false literal — the probe
//! P5 witness) over the hovered post-state (null = the field
//! deleted); the attribute leg «getAttribute:{KEY}» (the VERBATIM
//! key «zen-sidebar-expanded» — the probe P6 strict-comparison
//! domain); the listener rides the POST list (order + duplicates
//! preserved — the empty handler NOT filtered); the events pair is
//! PURE DATA — the result object mirrors the Rust result structs
//! (7 bools / 11 fields), legs empty.

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::tabs::pinned_tab_events::{
    edit_pinned_url, on_pinned_tab_event, EditPinnedTab, EditPinnedUrlInput, EditPinnedUrlResult,
    PinnedTabEventInput, PinnedTabEventResult,
};
use crate::zen::tabs::pinned_tab_handlers::{
    drag_indicator, on_tab_click, on_tab_icon_changed, on_tab_label_changed,
    remove_tab_containers_dragover_class, reset_pin_changed_url,
};
use crate::zen::tabs::pinned_tab_listener::{add_pinned_tab_listener, PinnedTabListener};
// `log` (Q2990) is NOT flat re-exported at the zen:: level (the
// pgo_training collision — the B121/B172 precedent); the canonical
// module path rides the import.
use crate::zen::tabs::pinned_tab_manager::{
    expanded_sidebar_mode, get_tab_state, log, max_essential_tabs, on_reset_pin_button_mouse_out,
    on_reset_pin_button_mouse_over,
};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

// ================================================================
// the fact-read helpers (the call-riding fact convention — the
// facts:{} stays EMPTY; EVERY fact rides the call free-JSON; the
// helper NAMES ride the existing wirings modules — the cp counter
// takes the unique names per file)
// ================================================================

fn f_u64(call: &Value, key: &str) -> u64 {
    call[key]
        .as_u64()
        .unwrap_or_else(|| panic!("the trace carries the u64 fact {key}"))
}

fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .unwrap_or_else(|| panic!("the trace carries the bool fact {key}"))
}

/// The Option<u64> read (null OR absent -> None — the optional-chain
/// mirror: the broken chain rides None).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_u64()
                .unwrap_or_else(|| panic!("the trace carries the optional u64 {key}")),
        ),
    }
}

/// The Option<String> read (null OR absent -> None — the `url = null`
/// default mirror; the EMPTY string is NOT filtered — it rides the
/// Some("") leg).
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

/// The required-string read (the message/raw_state/action/handler
/// facts — the EMPTY string is NOT filtered; the sibling f_opt_str
/// keeps the None case for the optional facts).
fn f_str(call: &Value, key: &str) -> String {
    call[key]
        .as_str()
        .unwrap_or_else(|| panic!("the trace carries the string {key}"))
        .to_string()
}

/// The string-array read (the initial_handlers fact — the JSON
/// array; the EMPTY handler rides the EMPTY STRING, never absent).
fn f_str_array(call: &Value, key: &str) -> Vec<String> {
    call[key]
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the string array {key}"))
        .iter()
        .map(|v| {
            v.as_str()
                .unwrap_or_else(|| panic!("the trace carries the array-of-string {key}"))
                .to_string()
        })
        .collect()
}

/// The optional EditPinnedTab read (null OR absent -> None — the
/// `tab = undefined` argument mirror; the nested fields ride the
/// f_bool/f_opt_str mirrors).
fn f_opt_edit_tab(call: &Value, key: &str) -> Option<EditPinnedTab> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(EditPinnedTab {
            pinned: f_bool(v, "pinned"),
            pinned_initial_state_url: f_opt_str(v, "pinned_initial_state_url"),
            linked_browser_spec: f_opt_str(v, "linked_browser_spec"),
            zen_static_icon: f_opt_str(v, "zen_static_icon"),
        }),
    }
}

/// The _onPinnedTabEvent result encoder — the result-object mirror
/// (the 7 bools; the PURE-DATA port carries no legs).
fn event_result_json(r: &PinnedTabEventResult) -> Value {
    serde_json::json!({
        "enabled_guard_returned": r.enabled_guard_returned,
        "click_listener_assigned": r.click_listener_assigned,
        "click_listener_added": r.click_listener_added,
        "click_listener_removed": r.click_listener_removed,
        "click_listener_deleted": r.click_listener_deleted,
        "reset_pin_changed_url_called": r.reset_pin_changed_url_called,
        "warned_unhandled_event": r.warned_unhandled_event,
    })
}

/// The editPinnedUrl result encoder — the 11-field object mirror
/// (the set_pinned_url nests the url + image pair; null = None).
fn edit_result_json(r: &EditPinnedUrlResult) -> Value {
    serde_json::json!({
        "guard_missing_tab": r.guard_missing_tab,
        "guard_not_pinned": r.guard_not_pinned,
        "l10n_format_values_called": r.l10n_format_values_called,
        "initial_url": r.initial_url,
        "prompt_prefill": r.prompt_prefill,
        "prompt_cancelled": r.prompt_cancelled,
        "fixup_input": r.fixup_input,
        "toast": r.toast,
        "skipped_unchanged": r.skipped_unchanged,
        "set_pinned_url": match &r.set_pinned_url {
            None => Value::Null,
            Some(call) => serde_json::json!({ "url": call.url, "image": call.image }),
        },
        "reset_tab_to_stored_state_called": r.reset_tab_to_stored_state_called,
    })
}

/// The Q2991 onTabIconChanged wiring — the dispatchEvent leg FIRST
/// (:104-111: the VERBATIM «ZenTabIconChanged» name through the
/// seam), then the «zen-essential» guard -> the setEssentialTabIcon
/// Q2992 delegation (the url flows VERBATIM; the null url renders
/// the literal «null» in the leg).
pub(in crate::host::equivalence) fn wire_pinned_tab_manager_on_tab_icon_changed(
    spec: &TraceSpec,
) -> Verdict {
    let tab = f_u64(&spec.call, "tab");
    let url = f_opt_str(&spec.call, "url");
    let has_attr = f_bool(&spec.call, "has_attr");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    on_tab_icon_changed(
        tab,
        url.clone(),
        {
            let l = legs.clone();
            move |t: u64, name: &str| {
                l.borrow_mut().push(format!("dispatch:{t}:{name}"));
            }
        },
        {
            let l = legs.clone();
            move |t: u64, key: &str| {
                l.borrow_mut().push(format!("hasAttr:{t}:{key}"));
                has_attr
            }
        },
        {
            let l = legs.clone();
            move |t: u64, u: Option<String>| {
                l.borrow_mut().push(format!(
                    "setIcon:{t}:{}",
                    u.unwrap_or_else(|| "null".to_string())
                ));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2998 _onTabClick wiring — the `button === 1 && tab` guard
/// (:171-180: the STRICT numeric equality + the element TRUTHINESS)
/// -> the VERBATIM pref-key leg -> the AWAIT onCloseTabShortcut Q3010
/// delegation (the options object flattened to the closeIfPending
/// bool; the async Promise wrapper is host-side — B224).
pub(in crate::host::equivalence) fn wire_pinned_tab_manager_on_tab_click(
    spec: &TraceSpec,
) -> Verdict {
    let event = f_u64(&spec.call, "event");
    let button = f_u64(&spec.call, "button");
    let tab = f_opt_u64(&spec.call, "tab");
    let pref_value = f_bool(&spec.call, "pref_value");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    on_tab_click(
        event,
        button,
        tab,
        {
            let l = legs.clone();
            move |key: &str| {
                l.borrow_mut().push(format!("getBoolPref:{key}"));
                pref_value
            }
        },
        {
            let l = legs.clone();
            move |e: u64, t: u64, p: bool| {
                l.borrow_mut().push(format!(
                    "closeTabShortcut:{e}:{t}:{}",
                    if p { "true" } else { "false" }
                ));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3025 resetPinChangedUrl wiring — the «zen-pinned-changed»
/// guard (:988-995: early return) -> the removeAttribute x2 +
/// removeProperty trio (the VERBATIM literals ride the port side;
/// the legs mirror the b234 bin order).
pub(in crate::host::equivalence) fn wire_pinned_tab_manager_reset_pin_changed_url(
    spec: &TraceSpec,
) -> Verdict {
    let tab = f_u64(&spec.call, "tab");
    let has_attr = f_bool(&spec.call, "has_attr");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    reset_pin_changed_url(
        tab,
        {
            let l = legs.clone();
            move |t: u64, key: &str| {
                l.borrow_mut().push(format!("hasAttr:{t}:{key}"));
                has_attr
            }
        },
        {
            let l = legs.clone();
            move |t: u64, key: &str| {
                l.borrow_mut().push(format!("removeAttr:{t}:{key}"));
            }
        },
        {
            let l = legs.clone();
            move |t: u64, key: &str| {
                l.borrow_mut().push(format!("removeProp:{t}:{key}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3027 removeTabContainersDragoverClass wiring — the
/// dragIndicator remove leg FIRST (:1025-1031: the Q3028 getter
/// result — host-resolved), then the hideIndicator guard -> the
/// optional-chain removeAttribute(«open») arm (None = the chain
/// short-circuits). The `_dragIndicator = null` state reset is
/// host-side (the port carries no state — documented).
pub(in crate::host::equivalence) fn wire_pinned_tab_manager_remove_tab_containers_dragover_class(
    spec: &TraceSpec,
) -> Verdict {
    let hide_indicator = f_bool(&spec.call, "hide_indicator");
    let drag_indicator_handle = f_u64(&spec.call, "drag_indicator");
    let active_workspace_indicator = f_opt_u64(&spec.call, "active_workspace_indicator");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    remove_tab_containers_dragover_class(
        hide_indicator,
        drag_indicator_handle,
        active_workspace_indicator,
        {
            let l = legs.clone();
            move |el: u64| {
                l.borrow_mut().push(format!("removeIndicator:{el}"));
            }
        },
        {
            let l = legs.clone();
            move |el: u64, key: &str| {
                l.borrow_mut().push(format!("removeAttr:{el}:{key}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3028 dragIndicator getter wiring — the lazy-init ladder
/// (:1033-1040: the TRUTHINESS guard — an element is never falsy,
/// the exact Option mirror). The cached element returns UNCHANGED
/// with ZERO legs; the fresh ladder runs createElement(«div») +
/// setId(«zen-drag-indicator») + appendChild (the VERBATIM literals
/// ride the port side; the gNavToolbox parent is host-side). The
/// result rides the element handle (u64).
pub(in crate::host::equivalence) fn wire_pinned_tab_manager_drag_indicator(
    spec: &TraceSpec,
) -> Verdict {
    let existing = f_opt_u64(&spec.call, "existing");
    let fresh_element = f_u64(&spec.call, "fresh_element");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = drag_indicator(
        existing,
        {
            let l = legs.clone();
            move |tag: &str| {
                l.borrow_mut().push(format!("createElement:{tag}"));
                fresh_element
            }
        },
        {
            let l = legs.clone();
            move |el: u64, id: &str| {
                l.borrow_mut().push(format!("setId:{el}:{id}"));
            }
        },
        {
            let l = legs.clone();
            move |el: u64| {
                l.borrow_mut().push(format!("appendChild:{el}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3032 onTabLabelChanged wiring — the SINGLE dispatchEvent leg
/// (:1196-1200: the VERBATIM «ZenTabLabelChanged» name — DISTINCT
/// from the icon event; the CustomEvent construction host-side).
pub(in crate::host::equivalence) fn wire_pinned_tab_manager_on_tab_label_changed(
    spec: &TraceSpec,
) -> Verdict {
    let tab = f_u64(&spec.call, "tab");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    on_tab_label_changed(tab, {
        let l = legs.clone();
        move |t: u64, name: &str| {
            l.borrow_mut().push(format!("dispatch:{t}:{name}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ================================================================
// INTEGRATION-157 (slice 2) — the manager free functions + the
// listener + the events pair (the NINE ports; the family CLOSES)
// ================================================================

/// The Q2990 log wiring — the _canLog guard (:97-102): the guard
/// OFF rides SILENCE (the null result + the zero legs — the
/// window_sync_log precedent); the guard ON fires the «emit» leg
/// EXACTLY once with the VERBATIM prefix («[ZenPinnedTabManager] »
/// — the trailing space included) + the message (the B195 shape
/// precedent). The payload rides the emitted-ARRAY result.
pub(in crate::host::equivalence) fn wire_pinned_tab_manager_log(spec: &TraceSpec) -> Verdict {
    let can_log = f_bool(&spec.call, "can_log");
    let message = f_str(&spec.call, "message");
    let payloads: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    log(can_log, &message, {
        let l = payloads.clone();
        move |payload: String| {
            l.borrow_mut().push(payload);
        }
    });
    let observed = payloads.borrow().clone();
    let result = if observed.is_empty() {
        Value::Null
    } else {
        Value::Array(
            observed
                .iter()
                .map(|payload| Value::from(payload.clone()))
                .collect(),
        )
    };
    let legs: Vec<String> = if observed.is_empty() {
        Vec::new()
    } else {
        vec!["emit".to_string()]
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2995 maxEssentialTabs wiring — the PURE lazy-pref
/// passthrough (:139-141: the pref name + the default 12 are
/// host-side — defineLazyPreferenceGetter; the port carries the
/// value; zero legs).
pub(in crate::host::equivalence) fn wire_pinned_tab_manager_max_essential_tabs(
    spec: &TraceSpec,
) -> Verdict {
    let lazy_value = spec.call["lazy_value"]
        .as_i64()
        .and_then(|value| i32::try_from(value).ok())
        .expect("the trace carries the i32-range lazy_value");
    let answer = max_essential_tabs(lazy_value);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2997 getTabState wiring — the SessionStore read FIRST, then
/// the JSON.parse seam (:167-169: the probe P3 get-before-parse
/// order witness — the legs «get» -> «parse»); the decoded shape is
/// the host's choice (the trace rides the IDENTITY decode — the raw
/// string).
pub(in crate::host::equivalence) fn wire_pinned_tab_manager_get_tab_state(
    spec: &TraceSpec,
) -> Verdict {
    let tab = f_u64(&spec.call, "tab");
    let raw_state = f_str(&spec.call, "raw_state");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = get_tab_state(
        tab,
        {
            let l = legs.clone();
            let raw = raw_state.clone();
            move |_t: u64| {
                l.borrow_mut().push("get".to_string());
                raw
            }
        },
        {
            let l = legs.clone();
            move |raw: String| {
                l.borrow_mut().push("parse".to_string());
                raw
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3003 mouseOver wiring — the hovered-field set FIRST
/// (:213-216: the probe P4 witness — the field holds the tab at
/// accel time), then the accel leg with the EVENT handle (NOT the
/// tab — the two handles stay distinct). The result rides the
/// hovered post-state.
pub(in crate::host::equivalence) fn wire_pinned_tab_manager_on_reset_pin_button_mouse_over(
    spec: &TraceSpec,
) -> Verdict {
    let mut hovered = f_opt_u64(&spec.call, "initial_hovered");
    let tab = f_u64(&spec.call, "tab");
    let event = f_u64(&spec.call, "event");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    on_reset_pin_button_mouse_over(&mut hovered, tab, event, {
        let l = legs.clone();
        move |e: u64| {
            l.borrow_mut().push(format!("accel:{e}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(hovered)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3004 mouseOut wiring — the sublabel leg FIRST with the
/// VERBATIM false literal (:218-221: the probe P5 witness — the
/// hovered field STILL holds the tab at sublabel time), then the
/// field delete (the None post-state — the JS `delete` semantics).
pub(in crate::host::equivalence) fn wire_pinned_tab_manager_on_reset_pin_button_mouse_out(
    spec: &TraceSpec,
) -> Verdict {
    let mut hovered = f_opt_u64(&spec.call, "initial_hovered");
    let tab = f_u64(&spec.call, "tab");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    on_reset_pin_button_mouse_out(&mut hovered, tab, {
        let l = legs.clone();
        move |t: u64, b: bool| {
            l.borrow_mut()
                .push(format!("sublabel:{t}:{}", if b { "true" } else { "false" }));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(hovered)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q3029 expandedSidebarMode wiring — the getAttribute leg with
/// the VERBATIM key (:1042-1046) + the STRICT === «true» comparison
/// IN the port (the probe P6: null / «TRUE» / «false» -> false; only
/// the exact string «true» -> true).
pub(in crate::host::equivalence) fn wire_pinned_tab_manager_expanded_sidebar_mode(
    spec: &TraceSpec,
) -> Verdict {
    let attr_value = f_opt_str(&spec.call, "attr_value");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = expanded_sidebar_mode({
        let l = legs.clone();
        let attr = attr_value;
        move |key: &str| {
            l.borrow_mut().push(format!("getAttribute:{key}"));
            attr
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2988 addPinnedTabListener wiring — the push (:61-63: the
/// order AND duplicates preserved — the bin's order witness; the
/// EMPTY handler NOT filtered — the bin's edge). The result rides
/// the POST list (the handler labels).
pub(in crate::host::equivalence) fn wire_pinned_tab_manager_add_pinned_tab_listener(
    spec: &TraceSpec,
) -> Verdict {
    let initial = f_str_array(&spec.call, "initial_handlers");
    let handler = f_str(&spec.call, "handler");
    let mut listeners: Vec<PinnedTabListener> = initial
        .into_iter()
        .map(|handler| PinnedTabListener { handler })
        .collect();
    add_pinned_tab_listener(&mut listeners, handler);
    let result = Value::Array(
        listeners
            .iter()
            .map(|listener| Value::from(listener.handler.clone()))
            .collect(),
    );
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2996 _onPinnedTabEvent wiring — the PURE-DATA port: the
/// enabled guard precedes the switch (:143-165: TabPinned attach;
/// TabUnpinned guarded detach + the UNGUARDED resetPinChangedUrl;
/// default warn — the case-SENSITIVE arms, the bin's contract
/// witness; the stale [Fall through] comment NOT reproduced). The
/// result object mirrors the 7 bools; legs empty.
pub(in crate::host::equivalence) fn wire_pinned_tab_manager_on_pinned_tab_event(
    spec: &TraceSpec,
) -> Verdict {
    let input = PinnedTabEventInput {
        enabled: f_bool(&spec.call, "enabled"),
        action: f_str(&spec.call, "action"),
        tab_click_listener: f_bool(&spec.call, "tab_click_listener"),
    };
    let answer = on_pinned_tab_event(&input);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, event_result_json(&answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q3007 editPinnedUrl wiring — the PURE-DATA port: the ??=
/// fallback -> the pinned guard -> the initial-url || chain -> the
/// l10n flag -> the prefill -> the prompt guard -> the trim -> the
/// fixup guard -> the invalid toast -> the unchanged skip -> the
/// image chain (the empty static icon falls to the favicon) -> the
/// sync + reset + edited toast (:246-294). The l10n resolved values
/// are host-side inputs (the VERBATIM ids ride as constants — the
/// result records the call flag only). The result object mirrors the
/// 11 fields; legs empty.
pub(in crate::host::equivalence) fn wire_pinned_tab_manager_edit_pinned_url(
    spec: &TraceSpec,
) -> Verdict {
    let input = EditPinnedUrlInput {
        tab: f_opt_edit_tab(&spec.call, "tab"),
        context_tab: f_opt_edit_tab(&spec.call, "context_tab"),
        l10n_title: "zen-pinned-tab-edit-url-title".to_string(),
        l10n_label: "zen-pinned-tab-edit-url-label".to_string(),
        prompt_edited_value: f_opt_str(&spec.call, "prompt_edited_value"),
        prompt_confirmed: f_bool(&spec.call, "prompt_confirmed"),
        fixup_preferred_uri_spec: f_opt_str(&spec.call, "fixup_preferred_uri_spec"),
        cached_favicon: f_opt_str(&spec.call, "cached_favicon"),
    };
    let answer = edit_pinned_url(&input);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, edit_result_json(&answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}
