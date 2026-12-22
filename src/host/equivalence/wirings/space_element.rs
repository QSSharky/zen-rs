// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SPACE-ELEMENT family wirings — INTEGRATION-120 (the
//! ZenSpace.mjs family, slice 1 — the event-guard/attribute-getter/
//! overflow/static-markup cluster: the SIXTEEN DONE ports of
//! `zen::spaces::space_element`, 39 trace cells; the addEventListener
//! family pin — ONE dispatch port covers the FOUR coherent
//! registration sites Q2526/Q2527/Q2528/Q2530, the boosts
//! share_dialog precedent).
//!
//! The leg conventions (the b102-b119 house style — colon-joined,
//! flattened; EVERY seam call rides a leg, and the leg carries what
//! the port ACTUALLY passed — the VERBATIM literal pin): the
//! attribute probes ride has_attribute:{name} — the names VERBATIM
//! and HYPHEN-FREE («active», «haspinnedtabs», «collapsedpinnedtabs»
//! — the port owns the spelling); set_active rides set_attribute:
//! active:true / remove_attribute:active and THEN the update_overflow
//! leg — the overflow notifier fires UNCONDITIONALLY on BOTH legs
//! (the :346 quirk); update_overflow rides the scrollbox guard (an
//! absent scrollbox leads to ZERO legs, the :358-360 early return)
//! and the branch leg dispatch_event:overflow /
//! dispatch_event:underflow; dispatch_event_from_scrollbox rides
//! dispatch_custom_event:{type}:true — the trailing TRUE pins the
//! EMPTY options object (the `new CustomEvent(type, {})` quirk — the
//! :369 record); the field reads ride read_scrollbox_overflowing /
//! read_element_id (the B122 name-after-field convention); the
//! queries ride query_selector:{selector} — the selectors VERBATIM
//! («#tabs-newtab-button» WITH the hash,
//! «.zen-workspace-scroll-to-tab» WITH the dot);
//! scroll_to_tab_button: the ??= SHORT-CIRCUITS on a non-nullish
//! cache (the query leg NEVER fires); a NULLISH cache re-queries —
//! and a NULL result stays nullish (the QUIRK — the next call
//! re-queries too); handle_event rides
//! delegate_tab_container_event:{event} ONLY under the active guard
//! (the inactive leg delegates NOTHING); follow_own_overflow rides
//! follow ONLY under the STRICT target-identity guard;
//! tab_pin_callback rides check_pins_existence (one leg, always).
//!
//! The result encodings (data contracts — FIXED by the b120 probe
//! witness): the pure constants ride their VALUE (the markup
//! template — 232 chars VERBATIM; the inherited-attributes pair
//! list); add_event_listener rides the VERBATIM Rust-variant name of
//! SpaceEventEffect («None», «StopPropagation»,
//! «StopPropagationAndChangeIcon», «StopPropagationAndTogglePins»,
//! «TabPinCallback»); the void ports lead to null; the getter ports
//! lead to bool / string / Option<u64> (null = absent).
//!
//! The f64 discipline: this slice carries NO f64 operand (the ports
//! are strings + bools + u64 handles) — no MARKER decode needed.
//!
//! The leading-# convention (B171): #updateOverflow /
//! #dispatchEventFromScrollbox / #scrollToTabButton /
//! #followOwnOverflow lead to the bare port names.
//!
//! The queue layer-5 NOT_STARTED positions stay UNTOUCHED (the
//! collapsed get/set rows Q2519/Q2520 and the nsZenWorkspace
//! connectedCallback Q2525 and the follow lambda Q2546 — the
//! QUESTIONS B128 deferrals; slice 1 = b120).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::spaces::space_element::{
    active, add_event_listener, dispatch_event_from_scrollbox, follow_own_overflow, handle_event,
    has_collapsed_pinned_tabs, has_pinned_tabs, inherited_attributes, move_tab_to_button_markup,
    new_tab_button, overflows, scroll_to_tab_button, set_active, tab_pin_callback, update_overflow,
    workspace_uuid, SpaceCustomEvent, SpaceEventEffect, SpaceEventSite,
};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// ================================================================
// the fact-read helpers (the call-riding fact convention — the
// facts:{} stays EMPTY; EVERY fact rides the call free-JSON; the
// helper NAMES ride the existing wirings modules — the cp counter
// takes the unique names)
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

fn f_str(call: &Value, key: &str) -> String {
    call[key]
        .as_str()
        .unwrap_or_else(|| panic!("the trace carries the string fact {key}"))
        .to_string()
}

/// The Option<u64> read (null OR absent leads to None — the Q2544
/// cached-field mirror: the ??= treats undefined AND null alike).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_u64()
                .unwrap_or_else(|| panic!("the trace carries the optional u64 {key}")),
        ),
    }
}

/// The string-keyed fact map (absent key leads to the EMPTY map —
/// the mirror default model; the answer-table keys ride as the JSON
/// STRINGS — the JS object-key coercion mirror).
fn map_of<T: serde::de::DeserializeOwned>(call: &Value, key: &str) -> HashMap<String, T> {
    match call.get(key) {
        None => HashMap::new(),
        Some(v) => serde_json::from_value(v.clone())
            .unwrap_or_else(|_| panic!("the trace carries the fact map {key}")),
    }
}

// ================================================================
// the wire functions (the 16 ports — the trace-family order)
// ================================================================

/// The Q2523 moveTabToButtonMarkup wiring — a PURE constant: the
/// VERBATIM template (232 chars) rides as the result; NO legs.
pub(in crate::host::equivalence) fn wire_space_element_move_tab_to_button_markup(
    spec: &TraceSpec,
) -> Verdict {
    let answer = move_tab_to_button_markup();
    let answer_json = Value::String(answer.to_string());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2524 inheritedAttributes wiring — a PURE constant: the ONE
/// pair {".zen-workspace-tabs-section": "zen-workspace-id=id"} rides
/// as the array-of-pairs result; NO legs.
pub(in crate::host::equivalence) fn wire_space_element_inherited_attributes(
    spec: &TraceSpec,
) -> Verdict {
    let answer = inherited_attributes();
    let answer_json = Value::Array(
        answer
            .into_iter()
            .map(|(selector, mapping)| {
                Value::Array(vec![
                    Value::String(selector.to_string()),
                    Value::String(mapping.to_string()),
                ])
            })
            .collect(),
    );
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2526/Q2527/Q2528/Q2530 addEventListener wiring — the FOUR
/// registration sites in ONE dispatch (the family pin): the site
/// discriminates the guard, the has_pinned_tabs fact (plus the
/// button / target_pinned variant data) decides the effect; the
/// effect rides the VERBATIM Rust-variant name; NO legs (the port
/// is PURE — the DOM effects are the host's at event time).
pub(in crate::host::equivalence) fn wire_space_element_add_event_listener(
    spec: &TraceSpec,
) -> Verdict {
    let site = f_str(&spec.call, "site");
    let has_pinned_tabs = f_bool(&spec.call, "has_pinned_tabs");
    let event_site = match site.as_str() {
        "indicator_name_dblclick" => SpaceEventSite::IndicatorNameDblclick,
        "indicator_icon_dblclick" => SpaceEventSite::IndicatorIconDblclick,
        "indicator_click" => SpaceEventSite::IndicatorClick {
            button: f_u64(&spec.call, "button") as u32,
        },
        "tab_close" => SpaceEventSite::TabClose {
            target_pinned: f_bool(&spec.call, "target_pinned"),
        },
        other => panic!("the trace carries the event-site fact {other}"),
    };
    let effect = add_event_listener(event_site, has_pinned_tabs);
    let answer_json = Value::String(match effect {
        SpaceEventEffect::None => "None".to_string(),
        SpaceEventEffect::StopPropagation => "StopPropagation".to_string(),
        SpaceEventEffect::StopPropagationAndChangeIcon => {
            "StopPropagationAndChangeIcon".to_string()
        }
        SpaceEventEffect::StopPropagationAndTogglePins => {
            "StopPropagationAndTogglePins".to_string()
        }
        SpaceEventEffect::TabPinCallback => "TabPinCallback".to_string(),
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2529 tabPinCallback wiring — the shared arrow callback fires
/// the pins-existence check: ONE leg, always; the result is null.
pub(in crate::host::equivalence) fn wire_space_element_tab_pin_callback(
    spec: &TraceSpec,
) -> Verdict {
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    tab_pin_callback({
        let l = legs.clone();
        move || {
            l.borrow_mut().push("check_pins_existence".to_string());
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2531 get active() wiring — the attribute probe: the leg
/// carries the name the port ACTUALLY passed («active» VERBATIM —
/// a wrong literal mismatches); the result is the probe bool.
pub(in crate::host::equivalence) fn wire_space_element_active(spec: &TraceSpec) -> Verdict {
    let attribute_present = f_bool(&spec.call, "attribute_present");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = active({
        let l = legs.clone();
        move |name: &str| {
            l.borrow_mut().push(format!("has_attribute:{name}"));
            attribute_present
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2532 set active(value) wiring — the truthy leg WRITES the
/// attribute («active»/«true»), the falsy leg REMOVES it; then the
/// overflow notifier fires UNCONDITIONALLY on BOTH legs (the :346
/// quirk — the leg ORDER pins it); the result is null.
pub(in crate::host::equivalence) fn wire_space_element_set_active(spec: &TraceSpec) -> Verdict {
    let value = f_bool(&spec.call, "value");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    set_active(
        value,
        {
            let l = legs.clone();
            move |name: &str, attr_value: &str| {
                l.borrow_mut()
                    .push(format!("set_attribute:{name}:{attr_value}"));
            }
        },
        {
            let l = legs.clone();
            move |name: &str| {
                l.borrow_mut().push(format!("remove_attribute:{name}"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("update_overflow".to_string());
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2533 get hasPinnedTabs() wiring — the attribute probe
/// («haspinnedtabs» — the HYPHEN-FREE spelling; the leg carries the
/// name the port passed); the result is the probe bool.
pub(in crate::host::equivalence) fn wire_space_element_has_pinned_tabs(
    spec: &TraceSpec,
) -> Verdict {
    let attribute_present = f_bool(&spec.call, "attribute_present");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = has_pinned_tabs({
        let l = legs.clone();
        move |name: &str| {
            l.borrow_mut().push(format!("has_attribute:{name}"));
            attribute_present
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2534 get hasCollapsedPinnedTabs() wiring — the attribute
/// probe («collapsedpinnedtabs» — the no-hyphen spelling); the
/// result is the probe bool.
pub(in crate::host::equivalence) fn wire_space_element_has_collapsed_pinned_tabs(
    spec: &TraceSpec,
) -> Verdict {
    let attribute_present = f_bool(&spec.call, "attribute_present");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = has_collapsed_pinned_tabs({
        let l = legs.clone();
        move |name: &str| {
            l.borrow_mut().push(format!("has_attribute:{name}"));
            attribute_present
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
/// The Q2535 #updateOverflow() wiring — the MISSING-scrollbox guard
/// (an absent scrollbox leads to ZERO legs, the :358-360 early
/// return) + the branch leg on the overflows fact: the dispatch
/// callback receives the VERBATIM event type ("overflow" /
/// "underflow") and the leg carries it.
pub(in crate::host::equivalence) fn wire_space_element_update_overflow(
    spec: &TraceSpec,
) -> Verdict {
    let has_scrollbox = f_bool(&spec.call, "has_scrollbox");
    let overflows = f_bool(&spec.call, "overflows");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    update_overflow(has_scrollbox, overflows, {
        let l = legs.clone();
        move |event_type: &str| {
            l.borrow_mut().push(format!("dispatch_event:{event_type}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2536 #dispatchEventFromScrollbox(type) wiring — the
/// scrollbox CustomEvent dispatch; the type passes through and the
/// leg pins the EMPTY options object as the trailing ":true" (the
/// `new CustomEvent(type, {})` quirk — the :369 record).
pub(in crate::host::equivalence) fn wire_space_element_dispatch_event_from_scrollbox(
    spec: &TraceSpec,
) -> Verdict {
    let event_type = f_str(&spec.call, "event_type");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    dispatch_event_from_scrollbox(&event_type, {
        let l = legs.clone();
        move |event: SpaceCustomEvent| {
            let empty = if event.options_empty { "true" } else { "false" };
            l.borrow_mut().push(format!(
                "dispatch_custom_event:{}:{empty}",
                event.event_type
            ));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2537 get overflows() wiring — the scrollbox field read
/// passthrough; the leg is the READ (the B122 name-after-field
/// convention); the result is the raw bool.
pub(in crate::host::equivalence) fn wire_space_element_overflows(spec: &TraceSpec) -> Verdict {
    let overflowing = f_bool(&spec.call, "overflowing");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = overflows({
        let l = legs.clone();
        move || {
            l.borrow_mut()
                .push("read_scrollbox_overflowing".to_string());
            overflowing
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2538 handleEvent(event) wiring — the active guard + the
/// tab-container delegation; the leg carries the event handle and
/// fires ONLY under the guard (the inactive leg delegates NOTHING);
/// the result is null.
pub(in crate::host::equivalence) fn wire_space_element_handle_event(spec: &TraceSpec) -> Verdict {
    let event = f_u64(&spec.call, "event");
    let is_active = f_bool(&spec.call, "is_active");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    handle_event(event, is_active, {
        let l = legs.clone();
        move |e: u64| {
            l.borrow_mut()
                .push(format!("delegate_tab_container_event:{e}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2539 get workspaceUuid() wiring — the RAW id passthrough
/// (NO guard — the empty id passes through, the :382-384 quirk);
/// the leg is the READ; the result is the string.
pub(in crate::host::equivalence) fn wire_space_element_workspace_uuid(spec: &TraceSpec) -> Verdict {
    let element_id = f_str(&spec.call, "element_id");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = workspace_uuid({
        let l = legs.clone();
        move || {
            l.borrow_mut().push("read_element_id".to_string());
            element_id.clone()
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2543 get newTabButton() wiring — the id-selector query; the
/// selector rides VERBATIM in the leg («#tabs-newtab-button» WITH
/// the hash); the result is Option<u64> (null = absent).
pub(in crate::host::equivalence) fn wire_space_element_new_tab_button(spec: &TraceSpec) -> Verdict {
    let query_answers = map_of::<u64>(&spec.call, "query_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = new_tab_button({
        let l = legs.clone();
        move |selector: &str| {
            l.borrow_mut().push(format!("query_selector:{selector}"));
            query_answers.get(selector).copied()
        }
    });
    let observed = legs.borrow().clone();
    let answer_json = match answer {
        Some(handle) => Value::Number(handle.into()),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2544 get #scrollToTabButton() wiring — the ??= memoization:
/// a non-nullish cache SHORT-CIRCUITS (the query leg NEVER fires —
/// zero legs, the cached value rides out); a nullish cache (null OR
/// absent in the trace) re-queries — and a NULL query result stays
/// nullish, so the NEXT call re-queries too (the QUIRK — the
/// requery_null cell pins it).
pub(in crate::host::equivalence) fn wire_space_element_scroll_to_tab_button(
    spec: &TraceSpec,
) -> Verdict {
    let cached = f_opt_u64(&spec.call, "cached");
    let query_answers = map_of::<u64>(&spec.call, "query_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = scroll_to_tab_button(cached, {
        let l = legs.clone();
        move |selector: &str| {
            l.borrow_mut().push(format!("query_selector:{selector}"));
            query_answers.get(selector).copied()
        }
    });
    let observed = legs.borrow().clone();
    let answer_json = match answer {
        Some(handle) => Value::Number(handle.into()),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2547 followOwnOverflow(event) wiring — the STRICT
/// target-identity guard (event.target === this.scrollbox) wrapping
/// the follow effect; the leg fires ONLY under the identity match;
/// the result is null.
pub(in crate::host::equivalence) fn wire_space_element_follow_own_overflow(
    spec: &TraceSpec,
) -> Verdict {
    let event_target = f_u64(&spec.call, "event_target");
    let scrollbox = f_u64(&spec.call, "scrollbox");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    follow_own_overflow(event_target, scrollbox, {
        let l = legs.clone();
        move || {
            l.borrow_mut().push("follow".to_string());
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
