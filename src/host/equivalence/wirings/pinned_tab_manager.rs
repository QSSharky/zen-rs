// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The PINNED-TAB-MANAGER family wirings — INTEGRATION-156 (slice 1:
//! the ZenPinnedTabManager.mjs B234 handler cluster — the SIX DONE
//! ports Q2991/Q2998/Q3025/Q3027/Q3028/Q3032, 24 trace cells; the
//! family spans 19 DONE rows — the rest ride slice 2 (b157)).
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
//! the b156 entry, NOT traces. Slice 2 (b157) rides the manager
//! free functions (log / maxEssentialTabs / getTabState /
//! mouseOver / mouseOut / expandedSidebarMode) + the listener
//! (Q2988) + the events pair (Q2996/Q3007).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::tabs::pinned_tab_handlers::{
    drag_indicator, on_tab_click, on_tab_icon_changed, on_tab_label_changed,
    remove_tab_containers_dragover_class, reset_pin_changed_url,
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
